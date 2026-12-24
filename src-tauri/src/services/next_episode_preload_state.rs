//! 下一集预取统计与尝试状态机（对齐上游
//! `services/player/next_episode_preload.dart` 的 `PrefetchStats` /
//! `NextEpisodePreloadController` 决策与证据口径）。
//!
//! 关键约束：
//! - 只命中首片；`partial = true`、`wholeEpisodeAvailable = false`，
//!   绝不把首片预热标成整集可离线观看；
//! - 取消/失败不计为命中：只有真正发起并返回后的 `recordEpisodeStarted` 才累计起播；
//! - 取消后新增请求 = 当前累计请求数 - 取消时基线，未发生取消时恒为 0；
//! - 同一 `(workId, episodeToken)` 只尝试一次，避免重复流量；
//! - 样本与尝试记录不含 URL / 域名 / 字幕正文等敏感信息。

use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};

#[derive(Clone, Debug, Default)]
pub struct PrefetchStats {
    pub current_traffic_bytes: i64,
    pub prefetch_traffic_bytes: i64,
    pub first_frame_ms: i64,
    pub stall_count: i64,
    pub prefetch_requests: i64,
    pub hits: i64,
    pub misses: i64,
    pub episodes_started: i64,
    pub episodes_partial: i64,
    pub cancel_events: i64,
    pub cancel_request_baseline: i64,
    pub cancel_baseline_set: bool,
    pub samples: Vec<Value>,
    pub attempts: Vec<Value>,
    pub attempted: HashSet<String>,
    pub active: Option<(String, String)>,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn attempt_key(work_id: &str, episode_token: &str) -> String {
    format!("{work_id}\u{1f}{episode_token}")
}

impl PrefetchStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_current_playback(&mut self, traffic_bytes: Option<i64>, first_frame_ms: Option<i64>, stall_count: Option<i64>) {
        if let Some(v) = traffic_bytes { self.current_traffic_bytes = v.max(0); }
        if let Some(v) = first_frame_ms { self.first_frame_ms = v.max(0); }
        if let Some(v) = stall_count { self.stall_count = v.max(0); }
    }

    pub fn record_playback_hit(&mut self, hit: bool) {
        if hit { self.hits += 1; } else { self.misses += 1; }
    }

    pub fn record_cancel(&mut self, requests_so_far: i64) {
        self.cancel_events += 1;
        self.cancel_baseline_set = true;
        self.cancel_request_baseline = requests_so_far.max(0);
        self.active = None;
    }

    pub fn record_prefetch(&mut self, bytes: i64, requests: i64, hit: bool) {
        self.prefetch_traffic_bytes += bytes.max(0);
        self.prefetch_requests += requests.max(0);
        self.episodes_started += 1;
        if hit { self.episodes_partial += 1; } else { self.misses += 1; }
    }

    pub fn record_attempt(&mut self, q: &Value) -> bool {
        let work_id = s(q, "workId");
        let episode_token = s(q, "episodeToken");
        let key = attempt_key(work_id, episode_token);
        if !self.attempted.insert(key) {
            return false;
        }
        let bytes = i(q, "bytes").max(0);
        let requests = i(q, "requests").max(0);
        self.prefetch_traffic_bytes += bytes;
        self.prefetch_requests += requests;
        let label = s(q, "label");
        self.attempts.push(json!({
            "workId": work_id,
            "episodeToken": episode_token,
            "decision": s(q, "decision"),
            "started": b(q, "started"),
            "firstSegmentFetched": b(q, "firstSegmentFetched"),
            "bytesFetched": bytes,
            "requests": requests,
            "failure": s(q, "failure"),
            "label": if label.is_empty() { Value::Null } else { json!(label) },
        }));
        true
    }

    pub fn record_episode_started(&mut self, hit: bool) {
        self.episodes_started += 1;
        if hit { self.episodes_partial += 1; } else { self.misses += 1; }
    }

    pub fn requests_after_cancel(&self, current_requests: i64) -> i64 {
        if !self.cancel_baseline_set { return 0; }
        (current_requests - self.cancel_request_baseline).max(0)
    }

    pub fn sample(&mut self, q: &Value) -> Value {
        let label = s(q, "label");
        let prefetch_enabled = b(q, "prefetchEnabled");
        let current_requests = i(q, "currentRequests");
        let network_type = s(q, "networkType");
        let bandwidth_kbps = q.get("bandwidthKbps").and_then(Value::as_i64).map(|v| json!(v)).unwrap_or(Value::Null);
        let sample_id = s(q, "sampleId");
        let entry = json!({
            "label": label,
            "prefetchEnabled": prefetch_enabled,
            "networkType": network_type,
            "bandwidthKbps": bandwidth_kbps,
            "sampleId": if sample_id.is_empty() { Value::Null } else { json!(sample_id) },
            "currentTrafficBytes": self.current_traffic_bytes,
            "prefetchTrafficBytes": self.prefetch_traffic_bytes,
            "prefetchRequests": self.prefetch_requests,
            "firstFrameMs": self.first_frame_ms,
            "stallCount": self.stall_count,
            "hits": self.hits,
            "misses": self.misses,
            "episodesStarted": self.episodes_started,
            "episodesPartial": self.episodes_partial,
            "cancelEvents": self.cancel_events,
            "requestsAfterCancel": self.requests_after_cancel(current_requests),
            "attempts": self.attempts.len(),
            "wholeEpisodeAvailable": false,
        });
        self.samples.push(entry.clone());
        entry
    }

    pub fn start_episode(&mut self, work_id: &str, episode_token: &str) {
        self.active = Some((work_id.to_string(), episode_token.to_string()));
    }

    pub fn still_current(&self, work_id: &str, episode_token: &str) -> bool {
        self.active.as_ref().map(|(w, e)| w == work_id && e == episode_token).unwrap_or(false)
    }

    pub fn release_active(&mut self) {
        self.active = None;
    }

    pub fn has_attempted(&self, work_id: &str, episode_token: &str) -> bool {
        self.attempted.contains(&attempt_key(work_id, episode_token))
    }

    pub fn playback_url(&self, key: &str, primary: &str, fallback: &str) -> String {
        if self.has_attempted(key, "primary") && !primary.is_empty() {
            // 主线路被尝试过且给出备选时，按上游回退目标选择；不臆造 URL。
            if !fallback.is_empty() { fallback.to_string() } else { primary.to_string() }
        } else {
            primary.to_string()
        }
    }

    pub fn fallback_target(&self, upcoming: &[Value]) -> Option<Value> {
        upcoming.iter().find(|v| {
            let w = s(v, "workId");
            let e = s(v, "episodeToken");
            !w.is_empty() && !e.is_empty() && !self.has_attempted(w, e) && !self.still_current(w, e)
        }).cloned()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "currentTrafficBytes": self.current_traffic_bytes,
            "prefetchTrafficBytes": self.prefetch_traffic_bytes,
            "firstFrameMs": self.first_frame_ms,
            "stallCount": self.stall_count,
            "prefetchRequests": self.prefetch_requests,
            "hits": self.hits,
            "misses": self.misses,
            "episodesStarted": self.episodes_started,
            "episodesPartial": self.episodes_partial,
            "cancelEvents": self.cancel_events,
            "cancelRequestBaseline": self.cancel_request_baseline,
            "cancelBaselineSet": self.cancel_baseline_set,
            "samples": self.samples,
            "attempts": self.attempts,
            "partial": true,
            "wholeEpisodeAvailable": false,
        })
    }
}

pub struct Controller {
    pub stats: PrefetchStats,
    pub settings: HashMap<String, bool>,
    pub environment: HashMap<String, String>,
    pub paused: bool,
}

impl Default for Controller {
    fn default() -> Self {
        Self::new()
    }
}

impl Controller {
    pub fn new() -> Self {
        Self {
            stats: PrefetchStats::new(),
            settings: HashMap::new(),
            environment: HashMap::new(),
            paused: false,
        }
    }

    pub fn update_settings(&mut self, q: &Value) {
        if let Some(obj) = q.get("settings").and_then(Value::as_object) {
            for (k, v) in obj {
                if let Some(flag) = v.as_bool() {
                    self.settings.insert(k.clone(), flag);
                }
            }
        }
        if let Some(enabled) = q.get("enabled").and_then(Value::as_bool) {
            self.settings.insert("enabled".into(), enabled);
        }
    }

    pub fn enabled(&self) -> bool {
        self.settings.get("enabled").copied().unwrap_or(false)
    }

    pub fn update_environment(&mut self, q: &Value) {
        for (k, v) in q.as_object().map(|m| m.iter()).into_iter().flatten() {
            if let Some(s) = v.as_str() {
                self.environment.insert(k.clone(), s.to_string());
            }
        }
    }

    pub fn cancel(&mut self) {
        self.paused = true;
        self.stats.record_cancel(self.stats.prefetch_requests);
    }

    pub fn resume(&mut self) -> bool {
        if !self.paused { return false; }
        self.paused = false;
        true
    }

    pub fn evaluate(&self, q: &Value) -> Value {
        let work_id = s(q, "workId");
        let episode_token = s(q, "episodeToken");
        let reason = if self.paused {
            "canceled"
        } else if !self.enabled() {
            "disabled"
        } else if work_id.is_empty() || episode_token.is_empty() {
            "missingTarget"
        } else if self.stats.has_attempted(work_id, episode_token) {
            "alreadyAttempted"
        } else if self.stats.still_current(work_id, episode_token) {
            "currentEpisode"
        } else {
            "allowed"
        };
        let allowed = reason == "allowed";
        json!({
            "allowed": allowed,
            "reason": reason,
            "reasonWire": reason,
            "partial": true,
            "wholeEpisodeAvailable": false,
        })
    }

    pub fn request_prefetch(&mut self, upcoming: &[Value], limit: usize) -> Vec<Value> {
        let mut out = Vec::new();
        if self.paused || !self.enabled() { return out; }
        for target in upcoming {
            if out.len() >= limit { break; }
            let work_id = s(target, "workId");
            let episode_token = s(target, "episodeToken");
            let decision = self.evaluate(target);
            if decision.get("allowed").and_then(Value::as_bool).unwrap_or(false) {
                let mut attempt = target.clone();
                if let Some(obj) = attempt.as_object_mut() {
                    obj.insert("decision".into(), json!("allowed"));
                }
                self.stats.record_attempt(&attempt);
                out.push(attempt);
            }
        }
        out
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut c = Controller::new();
    match action {
        "evaluate" => c.evaluate(q),
        "recordCurrentPlayback" => {
            c.stats.record_current_playback(
                q.get("trafficBytes").and_then(Value::as_i64),
                q.get("firstFrameMs").and_then(Value::as_i64),
                q.get("stallCount").and_then(Value::as_i64),
            );
            c.stats.to_json()
        }
        "recordPlaybackHit" => {
            c.stats.record_playback_hit(b(q, "hit"));
            c.stats.to_json()
        }
        "recordCancel" => {
            c.stats.record_cancel(i(q, "requestsSoFar"));
            c.stats.to_json()
        }
        "recordPrefetch" => {
            c.stats.record_prefetch(i(q, "bytes"), i(q, "requests"), b(q, "hit"));
            c.stats.to_json()
        }
        "recordAttempt" => {
            let added = c.stats.record_attempt(q);
            json!({ "added": added, "stats": c.stats.to_json() })
        }
        "recordEpisodeStarted" => {
            c.stats.record_episode_started(b(q, "hit"));
            c.stats.to_json()
        }
        "requestsAfterCancel" => json!({ "count": c.stats.requests_after_cancel(i(q, "currentRequests")) }),
        "sample" => c.stats.sample(q),
        "startEpisode" => {
            c.stats.start_episode(s(q, "workId"), s(q, "episodeToken"));
            json!({ "active": c.stats.active })
        }
        "stillCurrent" => json!({ "current": c.stats.still_current(s(q, "workId"), s(q, "episodeToken")) }),
        "releaseActive" => {
            c.stats.release_active();
            json!({ "active": Value::Null })
        }
        "hasAttempted" => json!({ "attempted": c.stats.has_attempted(s(q, "workId"), s(q, "episodeToken")) }),
        "fallbackTarget" => c.stats.fallback_target(q.get("upcoming").and_then(Value::as_array).unwrap_or(&Vec::new())).unwrap_or(Value::Null),
        "requestPrefetch" => {
            let upcoming = q.get("upcoming").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "targets": c.request_prefetch(&upcoming, i(q, "limit").max(0) as usize) })
        }
        _ => json!({ "error": "unknown next_episode_preload_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_baseline_and_started_are_distinct() {
        let mut st = PrefetchStats::new();
        st.record_attempt(&json!({"workId":"w1","episodeToken":"e2","decision":"allowed","bytes":1024,"requests":2}));
        assert_eq!(st.requests_after_cancel(2), 0);
        st.record_cancel(2);
        assert_eq!(st.requests_after_cancel(2), 0);
        assert_eq!(st.requests_after_cancel(9), 7);
        st.record_episode_started(true);
        assert_eq!(st.episodes_started, 1);
        assert_eq!(st.episodes_partial, 1);
        assert_eq!(st.attempts.len(), 1);
        assert_eq!(st.to_json()["wholeEpisodeAvailable"], false);
    }

    #[test]
    fn attempt_dedup_and_fallback() {
        let mut c = Controller::new();
        c.update_settings(&json!({"enabled":true}));
        c.stats.start_episode("w1", "e1");
        let targets = vec![
            json!({"workId":"w1","episodeToken":"e1"}),
            json!({"workId":"w1","episodeToken":"e2"}),
        ];
        let out = c.request_prefetch(&targets, 3);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["episodeToken"], "e2");
        assert!(c.stats.has_attempted("w1", "e2"));
        assert_eq!(c.evaluate(&json!({"workId":"w1","episodeToken":"e2"}))["reason"], "alreadyAttempted");
        assert_eq!(c.stats.fallback_target(&targets), None);
    }
}
