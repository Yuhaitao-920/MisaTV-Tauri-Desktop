//! 起播预热令牌与首片 / 清单直通（对齐上游 `lib/services/relay/playback_start.dart`）。
//!
//! 只在当前播放器确认切到相同剧集后才注册，绝不按裸 URL 在成员间共享：
//! - 入口地址带一次性 `warm=<token>`，后续分片仍走普通中继地址；
//! - 清单与首片字节一起交给播放器，避免起播时再回源一次；
//! - serve 只接受应用本次发出的精确 URL，且 45 分钟后自动失效；
//! - 清缓存 / 切集 / 退出登录时 detach，令牌不落盘、不进日志。

use std::collections::{hash_map::RandomState, HashMap};
use std::hash::{BuildHasher, Hasher};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const TTL_MS: u64 = 45 * 60 * 1000;
const PREFIX: &str = "__MISATV_WARM_";

#[derive(Clone, Debug)]
pub struct PlaybackStart {
    pub url: String,
    pub playlist: Option<String>,
    pub segment: Option<String>,
    pub bytes: Vec<u8>,
    pub content_type: String,
    manifest: Option<Vec<u8>>,
    created_at_ms: u64,
    token: Option<String>,
    entry: Option<String>,
    part: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarmResponse {
    pub body: Vec<u8>,
    pub content_type: String,
}

static ACTIVE: OnceLock<Mutex<HashMap<String, PlaybackStart>>> = OnceLock::new();

fn active() -> &'static Mutex<HashMap<String, PlaybackStart>> {
    ACTIVE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn random_token() -> String {
    let now = now_ms();
    let mut a = RandomState::new().build_hasher();
    a.write_u64(std::process::id() as u64);
    a.write_u64(now);
    a.write_u64(now.rotate_left(17) ^ 0x9e37_79b9_7f4a_7c15);
    let first = a.finish();
    let mut b = RandomState::new().build_hasher();
    b.write_u64(first);
    b.write_u64(now ^ 0xbf58_476d_1ce4_e5b9);
    format!("{}{}", PREFIX, format!("{:016x}{:016x}", first, b.finish()))
}

impl PlaybackStart {
    pub fn new(
        url: String,
        playlist: Option<String>,
        segment: Option<String>,
        bytes: Vec<u8>,
        content_type: String,
    ) -> Self {
        Self {
            url,
            playlist,
            segment,
            bytes,
            content_type: if content_type.trim().is_empty() {
                "application/octet-stream".to_string()
            } else {
                content_type
            },
            manifest: None,
            created_at_ms: now_ms(),
            token: None,
            entry: None,
            part: None,
        }
    }

    pub fn expired(&self) -> bool {
        now_ms().saturating_sub(self.created_at_ms) > TTL_MS
    }

    /// 生成一次性令牌，改写清单中的首片行，并把会话注册到活跃表。
    pub fn attach(&mut self, relay_url: &str) -> String {
        self.detach();
        let token = random_token();
        let separator = if relay_url.contains('?') { "&" } else { "?" };
        let entry = format!("{relay_url}{separator}warm={token}");
        let mut manifest: Option<Vec<u8>> = None;
        let mut part: Option<String> = None;
        if let (Some(playlist), Some(segment)) = (self.playlist.as_deref(), self.segment.as_deref()) {
            let warm_segment = format!("{segment}{separator}warm={token}");
            let mut lines: Vec<String> = playlist.split('\n').map(|s| s.to_string()).collect();
            if let Some(pos) = lines.iter().position(|l| l.trim_end_matches('\r') == segment) {
                lines[pos] = warm_segment.clone();
                part = Some(warm_segment);
                manifest = Some(format!("{}\n", lines.join("\n")).into_bytes());
            }
        }
        self.manifest = manifest;
        self.token = Some(token.clone());
        self.entry = Some(entry.clone());
        self.part = part;
        active()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(token.clone(), self.clone());
        entry
    }

    pub fn detach(&mut self) {
        if let Some(token) = self.token.take() {
            active().lock().unwrap_or_else(|e| e.into_inner()).remove(&token);
        }
        self.entry = None;
        self.part = None;
    }
}

/// 移除过期会话，避免长时间运行后内存增长。
fn prune() {
    let mut map = active().lock().unwrap_or_else(|e| e.into_inner());
    map.retain(|_, entry| !entry.expired());
}

/// 注册并 attach，返回 `(token, entry_url)` 供调用方记入日志/回传前端。
pub fn start(
    url: String,
    playlist: Option<String>,
    segment: Option<String>,
    bytes: Vec<u8>,
    content_type: String,
    relay_url: &str,
) -> (String, String) {
    prune();
    let mut entry = PlaybackStart::new(url, playlist, segment, bytes, content_type);
    let attached = entry.attach(relay_url);
    (entry.token.unwrap_or_default(), attached)
}

pub fn detach(token: &str) -> bool {
    active()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(token)
        .is_some()
}

pub fn clear() {
    active().lock().unwrap_or_else(|e| e.into_inner()).clear();
}

pub fn contains(token: &str) -> bool {
    prune();
    active().lock().unwrap_or_else(|e| e.into_inner()).contains_key(token)
}

/// 只服务本次发出的精确 entry / part URL；其余请求返回 None 走普通中继。
pub fn serve(request_url: &str, method: &str) -> Option<WarmResponse> {
    if method != "GET" && method != "HEAD" {
        return None;
    }
    let token = split_query(request_url)
        .into_iter()
        .find(|(k, _)| k == "warm")
        .map(|(_, v)| v)?;
    if token.is_empty() || !token.starts_with(PREFIX) {
        return None;
    }
    prune();
    let map = active().lock().unwrap_or_else(|e| e.into_inner());
    let entry = map.get(&token)?;
    let is_entry = request_url == entry.entry.as_deref()?;
    if !is_entry && request_url != entry.part.as_deref()? {
        return None;
    }
    let body = if method == "HEAD" {
        Vec::new()
    } else if is_entry {
        entry.manifest.clone().unwrap_or_else(|| entry.bytes.clone())
    } else {
        entry.bytes.clone()
    };
    let content_type = if is_entry && entry.manifest.is_some() {
        "application/vnd.apple.mpegurl".to_string()
    } else {
        entry.content_type.clone()
    };
    Some(WarmResponse { body, content_type })
}

fn split_query(url: &str) -> Vec<(String, String)> {
    let query = url.split_once('?').map(|(_, q)| q).unwrap_or("");
    query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| match p.split_once('=') {
            Some((k, v)) => (k.to_string(), v.to_string()),
            None => (p.to_string(), String::new()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warm_token_serves_only_exact_entry_and_part() {
        clear();
        let relay = "http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2Findex.m3u8";
        // 清单里的分片行是经中继代理后的地址（rewrite_playlist 口径）。
        let seg = "http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2Fseg0.ts";
        let playlist = format!("#EXTM3U\n#EXT-X-TARGETDURATION:6\n{seg}\n#EXT-X-ENDLIST");
        let (token, entry) = start(
            "https://a.test/index.m3u8".into(),
            Some(playlist),
            Some(seg.into()),
            b"raw".to_vec(),
            "application/vnd.apple.mpegurl".into(),
            relay,
        );
        assert!(token.starts_with(PREFIX));
        let manifest = serve(&entry, "GET").unwrap();
        assert!(manifest.body.windows(seg.len()).any(|w| w == seg.as_bytes()));
        assert!(String::from_utf8_lossy(&manifest.body).contains(&format!("warm={token}")));
        let part = format!("{seg}&warm={token}");
        assert_eq!(serve(&part, "GET").unwrap().body, b"raw");
        assert_eq!(serve(&part, "HEAD").unwrap().body, Vec::<u8>::new());
        assert!(serve("http://127.0.0.1:9978/play?url=https%3A%2F%2Fother", "GET").is_none());
        assert!(detach(&token));
        assert!(serve(&entry, "GET").is_none());
    }
}
