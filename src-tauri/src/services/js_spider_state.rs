//! JS 蜘蛛 worker 池与 CAT 直链状态（对齐上游
//! `services/js_spider/js_spider.dart`）。
//!
//! 关键约束：
//! - worker 数限制 1..=8，缩小池时先取消空闲 worker，不中断正在执行的取数；
//! - `restartCat` 使 CAT 会话代次 +1，旧代次的直链/缓存一律失效；
//! - `catDirectUrl` 只接受 http(s) 直链，拒绝 file/javascript/data 等非媒体协议；
//! - 搜索/详情/分类请求按代次与参数缓存，重启后清空。

use std::collections::BTreeMap;

use serde_json::{json, Value};

#[derive(Clone, Debug, Default)]
pub struct JsSpiderState {
    pub worker_count: usize,
    pub busy_workers: usize,
    pub cat_generation: i64,
    pub cat_direct_urls: BTreeMap<String, String>,
    pub cache: BTreeMap<String, Value>,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

impl JsSpiderState {
    pub fn new() -> Self {
        Self { worker_count: 2, cat_generation: 1, ..Default::default() }
    }

    pub fn set_worker_count(&mut self, count: usize) -> usize {
        let clamped = count.clamp(1, 8);
        self.worker_count = clamped;
        // 不主动杀掉 busy_workers，等待自然完成后收缩
        clamped
    }

    pub fn restart_cat(&mut self) -> i64 {
        self.cat_generation += 1;
        self.cat_direct_urls.clear();
        self.cache.clear();
        self.cat_generation
    }

    pub fn remember_cat_direct_url(&mut self, key: &str, url: &str) -> bool {
        let u = url.trim();
        if key.is_empty() || !(u.starts_with("https://") || u.starts_with("http://")) {
            return false;
        }
        self.cat_direct_urls.insert(key.to_string(), u.to_string());
        true
    }

    pub fn cat_direct_url(&self, key: &str, generation: i64) -> Option<String> {
        if generation != self.cat_generation { return None; }
        self.cat_direct_urls.get(key).cloned()
    }

    pub fn cache_key(&self, kind: &str, params: &Value) -> String {
        format!("g{}:{}:{}", self.cat_generation, kind, serde_json::to_string(params).unwrap_or_default())
    }

    pub fn cached(&self, kind: &str, params: &Value) -> Option<Value> {
        self.cache.get(&self.cache_key(kind, params)).cloned()
    }

    pub fn put_cache(&mut self, kind: &str, params: &Value, value: Value) {
        self.cache.insert(self.cache_key(kind, params), value);
    }

    pub fn acquire_worker(&mut self) -> bool {
        if self.busy_workers >= self.worker_count { return false; }
        self.busy_workers += 1;
        true
    }

    pub fn release_worker(&mut self) {
        self.busy_workers = self.busy_workers.saturating_sub(1);
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = JsSpiderState::new();
    match action {
        "setWorkerCount" => json!({ "workerCount": st.set_worker_count(q.get("count").and_then(Value::as_u64).unwrap_or(2) as usize) }),
        "restartCat" => json!({ "generation": st.restart_cat() }),
        "rememberCatDirectUrl" => json!({ "ok": st.remember_cat_direct_url(s(q, "key"), s(q, "url")) }),
        "catDirectUrl" => json!({ "url": st.cat_direct_url(s(q, "key"), q.get("generation").and_then(Value::as_i64).unwrap_or(1)) }),
        "cached" => json!({ "value": st.cached(s(q, "kind"), q.get("params").unwrap_or(&json!({}))) }),
        "putCache" => { st.put_cache(s(q, "kind"), q.get("params").unwrap_or(&json!({})), q.get("value").cloned().unwrap_or(Value::Null)); json!({ "ok": true }) }
        "acquireWorker" => json!({ "acquired": st.acquire_worker() }),
        "releaseWorker" => { st.release_worker(); json!({ "busyWorkers": st.busy_workers }) },
        "state" => json!({ "workerCount": st.worker_count, "busyWorkers": st.busy_workers, "generation": st.cat_generation, "cacheSize": st.cache.len() }),
        _ => json!({ "error": "unknown js_spider_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_invalidates_old_direct_urls_and_cache() {
        let mut st = JsSpiderState::new();
        assert!(st.remember_cat_direct_url("k", "https://example.com/v.mp4"));
        assert!(!st.remember_cat_direct_url("bad", "javascript:alert(1)"));
        st.put_cache("search", &json!({"kw":"a"}), json!([1]));
        assert_eq!(st.cat_direct_url("k", 1), Some("https://example.com/v.mp4".into()));
        assert_eq!(st.restart_cat(), 2);
        assert_eq!(st.cat_direct_url("k", 1), None);
        assert_eq!(st.cached("search", &json!({"kw":"a"})), None);
    }

    #[test]
    fn worker_pool_never_exceeds_limit() {
        let mut st = JsSpiderState::new();
        assert_eq!(st.set_worker_count(99), 8);
        for _ in 0..8 { assert!(st.acquire_worker()); }
        assert!(!st.acquire_worker());
        st.release_worker();
        assert!(st.acquire_worker());
    }
}
