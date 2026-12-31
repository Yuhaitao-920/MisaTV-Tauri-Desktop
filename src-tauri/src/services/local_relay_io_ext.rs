//! 本地回环 relay 的播放目标、Range 夹取与会话清理
//! （对齐上游 `services/relay/local_relay_io.dart`）。
//!
//! 关键约束：
//! - `clampRange` 只处理单区间 `bytes=<start>-<end|*>`，无法解析或多区间原样透传（不猜）；
//!   首段 8MB、其余 32MB，已知总长时绝不越界请求；
//! - 僵尸目标 TTL 到期即解除，用户主动重播可 `revivePlayTarget`；上限 64 条；
//! - 游客直链 `ng=1` 绝不写 `ck` provider Cookie；内联 URL 超过 3500 字符改用 `p` 句柄；
//! - 活跃 `/play` 会话按 id 登记与取消，`clearPlaySession` 按 provider 清理 Cookie 会话。

use std::collections::BTreeMap;

use serde_json::{json, Value};

pub const MAX_UPSTREAM_RANGE_BYTES: i64 = 32 * 1024 * 1024;
pub const FIRST_UPSTREAM_RANGE_BYTES: i64 = 8 * 1024 * 1024;
pub const PLAY_URL_INLINE_MAX: usize = 3500;
pub const DEAD_TARGET_TTL_MS: i64 = 120_000;
pub const DEAD_TARGET_LIMIT: usize = 64;

#[derive(Clone, Debug, Default)]
pub struct RelayExtState {
    pub dead_targets: BTreeMap<String, i64>,
    pub play_targets: BTreeMap<String, String>,
    pub play_headers: BTreeMap<String, String>,
    pub cookie_jar: BTreeMap<String, String>,
    pub play_sessions: BTreeMap<i64, String>,
    pub session_seq: i64,
    pub base_url: String,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

pub fn clamp_range(range: Option<&str>, total_length: Option<i64>) -> Option<String> {
    let raw = range?;
    let trimmed = raw.trim();
    if trimmed.is_empty() { return Some(raw.to_string()); }
    let lower = trimmed.to_ascii_lowercase();
    let body = lower.strip_prefix("bytes=")?.trim();
    if body.contains(',') || body.starts_with('-') { return Some(raw.to_string()); }
    let (start_s, end_s) = body.split_once('-')?;
    let start: i64 = start_s.trim().parse().ok()?;
    if start < 0 { return Some(raw.to_string()); }
    let span = if start == 0 { FIRST_UPSTREAM_RANGE_BYTES } else { MAX_UPSTREAM_RANGE_BYTES };
    let mut max_end = start.saturating_add(span).saturating_sub(1);
    if let Some(total) = total_length {
        if total > 0 && max_end >= total {
            max_end = total - 1;
        }
    }
    if max_end < start { return Some(raw.to_string()); }
    let end_text = end_s.trim();
    if end_text.is_empty() {
        return Some(format!("bytes={start}-{max_end}"));
    }
    let end: i64 = end_text.parse().ok()?;
    if end < start { return Some(raw.to_string()); }
    if end <= max_end { return Some(raw.to_string()); }
    Some(format!("bytes={start}-{max_end}"))
}

impl RelayExtState {
    pub fn new(port: u16) -> Self {
        Self {
            base_url: format!("http://127.0.0.1:{port}/"),
            ..Default::default()
        }
    }

    pub fn is_relay_url(&self, url: &str) -> bool {
        let u = url.trim();
        !self.base_url.is_empty() && u.starts_with(&self.base_url)
            || u.starts_with("http://127.0.0.1:9978/")
    }

    pub fn mark_dead(&mut self, url: &str, now_ms: i64) {
        let key = url.trim();
        if key.is_empty() { return; }
        self.dead_targets.insert(key.to_string(), now_ms.saturating_add(DEAD_TARGET_TTL_MS));
        while self.dead_targets.len() > DEAD_TARGET_LIMIT {
            let oldest = self.dead_targets.keys().next().cloned();
            match oldest { Some(k) => { self.dead_targets.remove(&k); }, None => break }
        }
    }

    pub fn is_dead_play_target(&mut self, url: &str, now_ms: i64) -> bool {
        let key = url.trim();
        let Some(expiry) = self.dead_targets.get(key).copied() else { return false; };
        if expiry <= now_ms {
            self.dead_targets.remove(key);
            false
        } else {
            true
        }
    }

    pub fn revive_play_target(&mut self, url: &str) -> bool {
        let key = url.trim();
        if key.is_empty() { return false; }
        self.dead_targets.remove(key).is_some()
    }

    /// 对齐上游 `LocalRelay._handlePlay`：直播清单反复刷新，不能被新增分片挤出地址表。
    pub fn re_touch_live_token(&mut self, url: &str, token: &str) {
        if token.is_empty() || !self.play_targets.contains_key(token) {
            return;
        }
        self.play_targets.remove(token);
        self.play_targets.insert(token.to_string(), url.to_string());
    }

    pub fn remember_play_target(&mut self, url: &str) -> String {
        let token = format!("pt{}", self.play_targets.len() + 1);
        self.play_targets.insert(token.clone(), url.to_string());
        token
    }

    pub fn remember_play_headers(&mut self, headers: &BTreeMap<String, String>) -> String {
        if headers.is_empty() { return String::new(); }
        let token = format!("hk{}", self.play_headers.len() + 1);
        self.play_headers.insert(token.clone(), serde_json::to_string(headers).unwrap_or_default());
        token
    }

    pub fn play_url(&mut self, q: &Value) -> String {
        let url = s(q, "url");
        if url.is_empty() || self.is_relay_url(url) { return url.to_string(); }
        let mut params: Vec<(String, String)> = Vec::new();
        let encoded = percent_encode_component(url);
        if encoded.len() > PLAY_URL_INLINE_MAX {
            params.push(("p".into(), self.remember_play_target(url)));
        } else {
            params.push(("url".into(), url.to_string()));
        }
        if b(q, "hls") { params.push(("hls".into(), "1".into())); }
        let headers: BTreeMap<String, String> = q.get("headers").and_then(Value::as_object)
            .map(|m| m.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
            .unwrap_or_default();
        let hk = self.remember_play_headers(&headers);
        if !hk.is_empty() { params.push(("hk".into(), hk)); }
        // 游客（免登录）直链不能带账号 Cookie：只打 ng 标记，绝不写 ck。
        if b(q, "guest") {
            params.push(("ng".into(), "1".into()));
        } else {
            let provider = s(q, "provider");
            if !provider.is_empty() {
                params.push(("ck".into(), provider.to_string()));
                self.cookie_jar.insert(provider.to_string(), s(q, "cookie").to_string());
            }
        }
        let query = params.iter().map(|(k, v)| format!("{}={}", percent_encode_component(k), percent_encode_component(v)))
            .collect::<Vec<_>>().join("&");
        format!("{}play?{query}", self.base_url)
    }

    pub fn register_play_session(&mut self, url: &str) -> i64 {
        self.session_seq += 1;
        self.play_sessions.insert(self.session_seq, url.to_string());
        self.session_seq
    }

    pub fn release_play_session(&mut self, id: i64) -> bool {
        self.play_sessions.remove(&id).is_some()
    }

    pub fn release_play_sessions(&mut self) -> usize {
        let n = self.play_sessions.len();
        self.play_sessions.clear();
        n
    }

    pub fn clear_play_session(&mut self, provider: Option<&str>) -> usize {
        match provider {
            None | Some("") => {
                let n = self.cookie_jar.len();
                self.cookie_jar.clear();
                n
            }
            Some(p) => usize::from(self.cookie_jar.remove(p).is_some()),
        }
    }

    pub fn stop(&mut self) {
        self.play_sessions.clear();
        self.play_headers.clear();
        self.play_targets.clear();
        self.cookie_jar.clear();
        self.base_url.clear();
    }
}

pub const BILI_READ_BYTES: i64 = 8 * 1024 * 1024;
pub const BILI_FIRST_READ_BYTES: i64 = 1024 * 1024;

/// 对齐上游 `LocalRelay._biliRange`（8cbbe638）：B 站长 MP4 先取小块，
/// 允许内核立刻另开尾部请求读 moov；对下游仍返回完整请求的区间。
pub fn bili_range_of(range: Option<&str>, total: Option<i64>) -> Option<String> {
    let raw = range.unwrap_or("bytes=0-");
    let body = raw.trim().strip_prefix("bytes=")?.trim();
    let (start_s, end_s) = body.split_once('-')?;
    let start: i64 = start_s.parse().ok()?;
    if start < 0 {
        return None;
    }
    let end = if end_s.is_empty() {
        None
    } else {
        let e: i64 = end_s.parse().ok()?;
        if e < start {
            return None;
        }
        Some(e)
    };
    let span = if start == 0 {
        BILI_FIRST_READ_BYTES
    } else {
        BILI_READ_BYTES
    };
    let mut last = start.saturating_add(span).saturating_sub(1);
    if let Some(t) = total {
        if t > 0 {
            last = last.min(t - 1);
        }
    }
    if let Some(e) = end {
        last = last.min(e);
    }
    if last >= start {
        Some(format!("bytes={start}-{last}"))
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelayResumeDecision {
    NextPiece,
    Retry,
    Done,
}

/// 对齐上游 `_pumpPlayBody::finish` 与 `joinedLength`：分片拼接时不把第一块长度当影片总长。
pub fn joined_length_resume(
    written: i64,
    piece_end: i64,
    expected: i64,
    joined_length: Option<i64>,
    error: bool,
    retried: bool,
) -> RelayResumeDecision {
    let next_piece = joined_length.is_some() && !error && written == piece_end;
    if written < expected && (next_piece || !retried) {
        if next_piece {
            RelayResumeDecision::NextPiece
        } else {
            RelayResumeDecision::Retry
        }
    } else {
        RelayResumeDecision::Done
    }
}

/// 对齐上游 `LocalRelay._handle` liveOnly 分支：直播独立中继只接受登记过的 /play 请求。
pub fn live_only_allow_request(
    path: &str,
    method: &str,
    params: &BTreeMap<String, String>,
    known_token: bool,
) -> bool {
    if path != "/play" || (method != "GET" && method != "HEAD") {
        return false;
    }
    if !known_token || params.get("ng").map(String::as_str) != Some("1") {
        return false;
    }
    const ALLOWED: &[&str] = &["p", "ng", "hk", "hls", "nocache"];
    !params.keys().any(|k| !ALLOWED.contains(&k.as_str()))
}

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn percent_encode_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for byte in s.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~!*'()".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// 上游 `LocalRelay._headersFromQuery / _rewriteMpd / _noteSeekProbe` 与下载缓存可见性 1:1 委托。
pub fn headers_from_query(q: &Value) -> Value {
    super::v373_private_algorithm_ops::headers_from_query_delegate(q)
}
pub fn rewrite_mpd(q: &Value) -> String {
    super::v373_private_algorithm_ops::rewrite_mpd_delegate(q)
}
pub fn note_seek_probe(q: &Value) -> Value {
    super::v373_private_algorithm_ops::note_seek_probe_delegate(q)
}
pub fn visible_cache_entries(q: &Value) -> Value {
    super::v373_private_algorithm_ops::visible_cache_entries_delegate(q)
}

/// 上游 `LocalRelay.externalPlaybackUrl / _videoRange / _canResumeMedia`、
/// `_HttpRangeBuffer.tryServe`、`RelayAccessPolicy.isBiliMp4`、`PlayMediaObservation` 1:1 委托。
pub fn external_playback_url_v374(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::external_playback_url_delegate(q)
}
pub fn bili_video_range(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::video_range_delegate(q)
}
pub fn bili_can_resume(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::can_resume_delegate(q)
}
pub fn bili_mp4_detected(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::is_bili_mp4_delegate(q)
}
pub fn range_serve(v: &Value) -> Value {
    super::v374_upstream_range_sync_ops::dispatch_v374("rangeServePlan", v)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn play_media_observation(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::media_observation_delegate(q)
}

/// 上游 `_rememberPlayHeaders / _headersFromQuery / clearPlaySession / vodTransfer` 1:1 委托。
pub fn remember_play_headers_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("rememberPlayHeaders", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn play_header_decision_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("playHeaderDecision", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn play_account_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("playAccount", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn vod_transfer_snapshot(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("vodTransferSnapshot", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn vod_transfer_mode_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("vodTransferMode", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = RelayExtState::new(i(q, "port").max(0) as u16);
    let now = i(q, "nowMs");
    match action {
        "rememberPlayHeadersV375" => remember_play_headers_v375(q),
        "playHeaderDecisionV375" => play_header_decision_v375(q),
        "playAccountV375" => play_account_v375(q),
        "vodTransferSnapshot" => vod_transfer_snapshot(q),
        "vodTransferModeV375" => vod_transfer_mode_v375(q),
        "externalPlaybackUrlV374" => external_playback_url_v374(q),
        "biliVideoRange" => bili_video_range(q),
        "biliCanResume" => bili_can_resume(q),
        "biliMp4Detected" => bili_mp4_detected(q),
        "rangeServe" => range_serve(q),
        "playMediaObservation" => play_media_observation(q),
        "headersFromQuery" => headers_from_query(q),
        "rewriteMpd" => json!({ "text": rewrite_mpd(q) }),
        "noteSeekProbe" => note_seek_probe(q),
        "visibleCacheEntries" => visible_cache_entries(q),
        "clampRange" => json!({ "range": clamp_range(q.get("range").and_then(Value::as_str), q.get("totalLength").and_then(Value::as_i64)) }),
        "isRelayUrl" => json!({ "relay": st.is_relay_url(s(q, "url")) }),
        "markDead" => { st.mark_dead(s(q, "url"), now); json!({ "dead": true }) }
        "isDeadPlayTarget" => json!({ "dead": st.is_dead_play_target(s(q, "url"), now) }),
        "revivePlayTarget" => json!({ "revived": st.revive_play_target(s(q, "url")) }),
        "playUrl" => json!({ "url": st.play_url(q) }),
        "registerPlaySession" => json!({ "id": st.register_play_session(s(q, "url")) }),
        "releasePlaySession" => json!({ "released": st.release_play_session(i(q, "id")) }),
        "releasePlaySessions" => json!({ "released": st.release_play_sessions() }),
        "clearPlaySession" => json!({ "cleared": st.clear_play_session(q.get("provider").and_then(Value::as_str)) }),
        "stop" => { st.stop(); json!({ "stopped": true }) }
        "biliRange" => json!({ "range": bili_range_of(q.get("range").and_then(Value::as_str), q.get("total").and_then(Value::as_i64)) }),
        "liveOnlyAllowRequest" => {
            let mut params = BTreeMap::new();
            if let Some(obj) = q.get("params").and_then(Value::as_object) {
                for (k, v) in obj {
                    if let Some(sv) = v.as_str() {
                        params.insert(k.clone(), sv.to_string());
                    }
                }
            }
            json!({ "allowed": live_only_allow_request(s(q, "path"), s(q, "method"), &params, b(q, "knownToken")) })
        }
        _ => json!({ "error": "unknown local_relay_io_ext action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_open_and_bounded_ranges() {
        assert_eq!(clamp_range(Some("bytes=0-"), None), Some("bytes=0-8388607".into()));
        assert_eq!(clamp_range(Some("bytes=0-999999999"), Some(1000)), Some("bytes=0-999".into()));
        assert_eq!(clamp_range(Some("bytes=10000000-999999999"), None), Some("bytes=10000000-43554431".into()));
        assert_eq!(clamp_range(Some("bytes=0-100,200-300"), None), Some("bytes=0-100,200-300".into()));
        assert_eq!(clamp_range(Some("bytes=-500"), None), Some("bytes=-500".into()));
        assert_eq!(clamp_range(None, None), None);
    }

    #[test]
    fn guest_play_url_never_includes_ck_and_dead_target_revives() {
        let mut st = RelayExtState::new(9978);
        let url = st.play_url(&json!({
            "url": "https://example.com/video.mp4",
            "guest": true,
            "provider": "baidu",
            "cookie": "secret"
        }));
        assert!(url.contains("ng=1"));
        assert!(!url.contains("ck="));
        assert!(!url.contains("secret"));
        st.mark_dead("https://example.com/video.mp4", 1000);
        assert!(st.is_dead_play_target("https://example.com/video.mp4", 1500));
        assert!(st.is_dead_play_target("https://example.com/video.mp4", 2000));
        assert!(!st.is_dead_play_target("https://example.com/video.mp4", 122000));
        st.mark_dead("https://example.com/video.mp4", 3000);
        assert!(st.revive_play_target("https://example.com/video.mp4"));
    }

    #[test]
    fn upstream_8cbbe638_live_only_relay_and_bili_range() {
        assert_eq!(bili_range_of(Some("bytes=0-"), None), Some("bytes=0-1048575".into()));
        assert_eq!(bili_range_of(Some("bytes=1048576-"), Some(5000000)), Some("bytes=1048576-4999999".into()));
        assert_eq!(bili_range_of(Some("bytes=2000000-"), Some(5000000)), Some("bytes=2000000-4999999".into()));
        assert_eq!(bili_range_of(Some("bytes=10-5"), None), None);
        assert_eq!(joined_length_resume(1048576, 1048576, 5000000, Some(5000000), false, false), RelayResumeDecision::NextPiece);
        assert_eq!(joined_length_resume(100, 1048576, 5000000, Some(5000000), false, false), RelayResumeDecision::Retry);
        assert_eq!(joined_length_resume(100, 1048576, 5000000, Some(5000000), false, true), RelayResumeDecision::Done);
        let mut params = BTreeMap::new();
        params.insert("p".into(), "tok".into());
        params.insert("ng".into(), "1".into());
        assert!(live_only_allow_request("/play", "GET", &params, true));
        assert!(!live_only_allow_request("/file", "GET", &params, true));
        assert!(!live_only_allow_request("/play", "POST", &params, true));
        assert!(!live_only_allow_request("/play", "GET", &params, false));
        params.insert("url".into(), "http://evil/".into());
        assert!(!live_only_allow_request("/play", "GET", &params, true));
        let mut st = RelayExtState::new(9978);
        let tok = st.remember_play_target("http://video.example.org/a.m3u8");
        st.re_touch_live_token("http://video.example.org/a.m3u8", &tok);
        assert_eq!(st.play_targets.get(&tok).map(String::as_str), Some("http://video.example.org/a.m3u8"));
    }
}
