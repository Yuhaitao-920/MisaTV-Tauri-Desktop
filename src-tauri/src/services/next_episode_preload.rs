//! 下一集首片预热状态机（对齐上游 player/next_episode_preload.dart）。
//!
//! 关键约束：
//! - 播放到 70% 才触发（due）；只预热当前正在服务播放的回环 /chunk 代理，
//!   绝不后台解析任意 JAR 或网盘分享，也不把首片标为整集可离线观看。
//! - 仅允许 http://127.0.0.1(:port) 或 http://localhost(:port) 的 /chunk，
//!   端口 1024..=65535，无 userinfo / fragment，id 参数恰好一个且非空，
//!   当前与下一集同源但 id 不同，签名查询串原样保留。
//! - 只取首片 Range: bytes=0-1023，generation + cancel 防旧回调，最多触发一次。

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkUrlParts {
    pub host: String,
    pub port: u16,
    pub query: String,
    pub id: String,
}

pub fn parse_chunk_url(raw: &str) -> Option<ChunkUrlParts> {
    let s = raw.trim();
    let rest = s.strip_prefix("http://")?;
    if rest.contains('#') || rest.contains('@') || rest.contains(char::is_whitespace) {
        return None;
    }
    let split = rest.find(|c| c == '/' || c == '?').unwrap_or(rest.len());
    let authority = &rest[..split];
    let tail = &rest[split..];
    let (host, port_str) = match authority.rsplit_once(':') {
        Some((h, p)) => (h, p),
        None => (authority, ""),
    };
    if host != "127.0.0.1" && host != "localhost" {
        return None;
    }
    let port = port_str.parse::<u16>().ok()?;
    if port <= 1023 {
        return None;
    }
    let (path, query) = match tail.split_once('?') {
        Some((p, q)) => (p, q),
        None => (tail, ""),
    };
    if path != "/chunk" {
        return None;
    }
    let mut id: Option<String> = None;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if k == "id" {
            if id.is_some() {
                return None;
            }
            let v = v.trim();
            if v.is_empty() {
                return None;
            }
            id = Some(v.to_string());
        }
    }
    Some(ChunkUrlParts {
        host: host.to_string(),
        port,
        query: query.to_string(),
        id: id?,
    })
}

pub fn due(position_ms: i64, duration_ms: i64) -> bool {
    duration_ms > 0 && position_ms >= 0 && position_ms < duration_ms && position_ms * 10 >= duration_ms * 7
}

/// 仅当当前与下一集都是本机 /chunk，且同源、id 不同才允许预热。
pub fn can_warm_chunk(current: Option<&str>, next: &str) -> bool {
    let Some(a) = current.and_then(parse_chunk_url) else {
        return false;
    };
    let Some(b) = parse_chunk_url(next) else {
        return false;
    };
    a.host == b.host && a.port == b.port && a.id != b.id
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WarmupSnapshot {
    pub started: bool,
    pub first_segment_fetched: bool,
    pub bytes_fetched: u64,
    pub requests: u32,
    pub failure: String,
    pub canceled: bool,
    pub attempted: bool,
}

impl WarmupSnapshot {
    pub fn ok(&self) -> bool {
        self.started && self.first_segment_fetched
    }
    pub fn first_segment_only(&self) -> bool {
        true
    }
    pub fn whole_episode_available(&self) -> bool {
        false
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NextEpisodeWarmup {
    generation: u64,
    attempted: bool,
    canceled: bool,
    request_count: u32,
    bytes_fetched: u64,
    first_segment_fetched: bool,
    failure: String,
}

impl NextEpisodeWarmup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.canceled = true;
    }

    pub fn reset(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.attempted = false;
        self.canceled = false;
        self.request_count = 0;
        self.bytes_fetched = 0;
        self.first_segment_fetched = false;
        self.failure.clear();
    }

    /// 返回本次允许预热的 (generation, query)，重复调用返回 None。
    pub fn begin(&mut self, current: Option<&str>, next: &str) -> Option<(u64, String)> {
        if self.attempted || self.canceled {
            return None;
        }
        if !can_warm_chunk(current, next) {
            self.attempted = true;
            self.failure = if current.is_none() {
                "invalidUrl".to_string()
            } else {
                "ineligible".to_string()
            };
            return None;
        }
        self.attempted = true;
        self.started();
        Some((self.generation, parse_chunk_url(next)?.query))
    }

    fn started(&mut self) {
        self.first_segment_fetched = false;
        self.failure.clear();
    }

    pub fn record_request(&mut self, gen: u64) -> bool {
        if gen != self.generation || self.canceled {
            return false;
        }
        self.request_count = self.request_count.saturating_add(1);
        true
    }

    pub fn record_bytes(&mut self, gen: u64, bytes: u64) -> bool {
        if gen != self.generation || self.canceled {
            return false;
        }
        self.bytes_fetched = self.bytes_fetched.saturating_add(bytes.min(1024));
        self.first_segment_fetched = self.bytes_fetched > 0;
        true
    }

    pub fn finish(&mut self, gen: u64, failure: &str) {
        if gen != self.generation || self.canceled {
            return;
        }
        self.failure = failure.to_string();
        if !failure.is_empty() {
            self.first_segment_fetched = false;
        }
    }

    pub fn snapshot(&self) -> WarmupSnapshot {
        WarmupSnapshot {
            started: self.attempted && !self.canceled && self.failure.is_empty(),
            first_segment_fetched: self.first_segment_fetched,
            bytes_fetched: self.bytes_fetched,
            requests: self.request_count,
            failure: self.failure.clone(),
            canceled: self.canceled,
            attempted: self.attempted,
        }
    }
}

/// 构造严格限长的本机 /chunk 首片 HTTP 请求（对齐上游原始 Socket HTTP 写法）。
pub fn chunk_probe_request(host: &str, port: u16, query: &str) -> String {
    format!(
        "GET /chunk?{} HTTP/1.1\r\nHost: {}:{}\r\nUser-Agent: MisaTV\r\nRange: bytes=0-1023\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n",
        query, host, port
    )
}

/// 从原始 HTTP 响应中解析是否 206 + Content-Range: bytes 0-，并返回首片字节数。
pub fn parse_chunk_probe_response(data: &[u8]) -> Option<u64> {
    let text = String::from_utf8_lossy(data);
    let end = text.find("\r\n\r\n")?;
    let head = &text[..end];
    let status = head.lines().next()?.trim();
    if !(status.starts_with("HTTP/1.1 206") || status.starts_with("HTTP/1.0 206")) {
        return None;
    }
    if !head.lines().any(|l| {
        let lower = l.to_ascii_lowercase();
        lower.starts_with("content-range:") && lower.contains("bytes 0-")
    }) {
        return None;
    }
    let body_len = data.len().saturating_sub(end + 4).min(1024);
    if body_len == 0 {
        return None;
    }
    Some(body_len as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_only_after_70_percent() {
        assert!(!due(6900, 10000));
        assert!(due(7000, 10000));
        assert!(!due(10000, 10000));
        assert!(!due(7000, 0));
    }

    #[test]
    fn can_warm_chunk_rejects_non_loopback_or_same_id() {
        let a = "http://127.0.0.1:7890/chunk?id=ep1&sig=abc";
        let b = "http://127.0.0.1:7890/chunk?id=ep2&sig=def";
        assert!(can_warm_chunk(Some(a), b));
        assert!(!can_warm_chunk(Some(a), a));
        assert!(!can_warm_chunk(Some(a), "http://127.0.0.1:7890/chunk?id=ep1&id=ep2"));
        assert!(!can_warm_chunk(Some(a), "https://127.0.0.1:7890/chunk?id=ep2"));
        assert!(!can_warm_chunk(Some(a), "http://127.0.0.1:80/chunk?id=ep2"));
        assert!(!can_warm_chunk(Some(a), "http://127.0.0.1:7891/chunk?id=ep2"));
        assert!(!can_warm_chunk(Some(a), "http://127.0.0.1:7890/other?id=ep2"));
        assert!(!can_warm_chunk(None, b));
    }

    #[test]
    fn state_machine_cancel_and_generation() {
        let a = "http://127.0.0.1:7890/chunk?id=ep1";
        let b = "http://127.0.0.1:7890/chunk?id=ep2";
        let mut sm = NextEpisodeWarmup::new();
        let (gen, query) = sm.begin(Some(a), b).unwrap();
        assert_eq!(query, "id=ep2");
        assert!(sm.record_request(gen));
        assert!(sm.record_bytes(gen, 2048));
        assert_eq!(sm.snapshot().bytes_fetched, 1024);
        assert!(sm.snapshot().ok());
        assert!(sm.begin(Some(a), b).is_none());
        sm.finish(gen, "network");
        assert!(!sm.snapshot().first_segment_fetched);
        sm.reset();
        let (gen2, _) = sm.begin(Some(a), b).unwrap();
        assert_ne!(gen, gen2);
        sm.cancel();
        assert!(!sm.record_request(gen2));
        assert!(sm.snapshot().canceled);
    }

    #[test]
    fn probe_request_and_response_parse() {
        let req = chunk_probe_request("127.0.0.1", 7890, "id=ep2&sig=1");
        assert!(req.starts_with("GET /chunk?id=ep2&sig=1 HTTP/1.1\r\n"));
        assert!(req.contains("Range: bytes=0-1023\r\n"));
        let resp = b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-1023/9999\r\n\r\nhello";
        assert_eq!(parse_chunk_probe_response(resp), Some(5));
        assert_eq!(parse_chunk_probe_response(b"HTTP/1.1 200 OK\r\n\r\nhello"), None);
    }
}
