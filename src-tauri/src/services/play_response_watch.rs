//! 只在播放器初始化期间观察本机 `/play` 请求的 HTTP 状态
//! （对齐上游 `lib/services/relay/play_response_watch.dart`）。
//!
//! 关键约束：
//! - 请求开始时按 `/play` 的 query 捕获观察者，旧请求迟到不能污染下一次重试；
//! - 只记录状态码，不保存响应体 / 请求头 / Cookie / 令牌；
//! - 观察器由起播入口显式 close，未关闭的超过 10 分钟自动失效。

use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayResponseWatch {
    pub query: String,
    pub status: Option<u16>,
    pub started_at_ms: u64,
}

static ACTIVE: OnceLock<Mutex<Vec<PlayResponseWatch>>> = OnceLock::new();

fn active() -> &'static Mutex<Vec<PlayResponseWatch>> {
    ACTIVE.get_or_init(|| Mutex::new(Vec::new()))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 只接受带 query 的中继入口（`/play` 或 `/`，桌面中继用 `/?url=…`）；返回稳定观察键（query 本身）。
pub fn start(relay_url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(relay_url).ok()?;
    if !matches!(parsed.path(), "/play" | "/")
        || !parsed.query().map(|q| !q.is_empty()).unwrap_or(false)
    {
        return None;
    }
    let query = parsed.query().unwrap_or("").to_string();
    let mut list = active().lock().unwrap_or_else(|e| e.into_inner());
    let now = now_ms();
    list.retain(|w| now.saturating_sub(w.started_at_ms) < 600_000);
    if !list.iter().any(|w| w.query == query) {
        list.push(PlayResponseWatch {
            query: query.clone(),
            status: None,
            started_at_ms: now,
        });
    }
    Some(query)
}

/// 中继收到请求时调用：返回命中的观察键列表（同一 query 的历史重试共用观察）。
pub fn on_request(request_url: &str) -> Vec<String> {
    let parsed = match reqwest::Url::parse(&format!("http://relay.local{request_url}")) {
        Ok(u) => u,
        Err(_) => return Vec::new(),
    };
    if !matches!(parsed.path(), "/play" | "/") {
        return Vec::new();
    }
    let query = parsed.query().unwrap_or("");
    if query.is_empty() {
        return Vec::new();
    }
    let mut list = active().lock().unwrap_or_else(|e| e.into_inner());
    let now = now_ms();
    list.retain(|w| now.saturating_sub(w.started_at_ms) < 600_000);
    list.iter()
        .filter(|w| w.query == query)
        .map(|w| w.query.clone())
        .collect()
}

/// 响应发出时写入状态码；只在观察器仍存活时生效。
pub fn record_status(query: &str, status: u16) {
    let mut list = active().lock().unwrap_or_else(|e| e.into_inner());
    for watch in list.iter_mut() {
        if watch.query == query {
            watch.status = Some(status);
        }
    }
}

pub fn status_of(query: &str) -> Option<u16> {
    let list = active().lock().unwrap_or_else(|e| e.into_inner());
    list.iter()
        .find(|w| w.query == query)
        .and_then(|w| w.status)
}

pub fn close(query: &str) {
    let mut list = active().lock().unwrap_or_else(|e| e.into_inner());
    list.retain(|w| w.query != query);
}

pub fn clear() {
    let mut list = active().lock().unwrap_or_else(|e| e.into_inner());
    list.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_play_with_query_is_watched() {
        clear();
        assert_eq!(start("http://127.0.0.1:9978/play"), None);
        assert_eq!(start("http://127.0.0.1:9978/chunk?k=1"), None);
        let q = start("http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2F1.m3u8").unwrap();
        let hits = on_request("/play?url=https%3A%2F%2Fa.test%2F1.m3u8");
        assert_eq!(hits, vec![q.clone()]);
        record_status(&q, 502);
        assert_eq!(status_of(&q), Some(502));
        close(&q);
        assert_eq!(status_of(&q), None);
        assert!(on_request("/play?url=https%3A%2F%2Fa.test%2F1.m3u8").is_empty());
    }

    #[test]
    fn stale_request_does_not_pollute_retry() {
        clear();
        let q = start("http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2F1.m3u8").unwrap();
        record_status(&q, 502);
        // 重试前关闭旧观察器，迟到响应无法写进新的观察器。
        close(&q);
        assert_eq!(on_request("/play?url=https%3A%2F%2Fa.test%2F1.m3u8"), Vec::<String>::new());
        assert_eq!(status_of(&q), None);
    }
}
