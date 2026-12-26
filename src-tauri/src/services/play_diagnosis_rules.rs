//! 播放诊断与最近线路统计（对齐 `lib/ui/widgets/play_diagnosis_panel.dart`）。
//!
//! 把播放日志按线路分组，统计成功率 / 平均起播耗时 / 最近失败原因，
//! 供播放器「播放诊断」面板与「最近线路统计」弹窗展示。

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// 按线路 key 聚合故障次数与最新原因，成功会清空该线路连续失败计数。
pub fn diagnose_lines(q: &Value) -> Value {
    let events = q.get("events").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut groups: BTreeMap<String, Value> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for ev in events {
        let key = s(&ev, "lineKey").to_string();
        if key.is_empty() {
            continue;
        }
        if !groups.contains_key(&key) {
            order.push(key.clone());
            groups.insert(key.clone(), json!({
                "lineKey": key,
                "name": s(&ev, "name"),
                "total": 0,
                "success": 0,
                "failure": 0,
                "consecutiveFailures": 0,
                "avgStartMs": 0,
                "totalStartMs": 0,
                "lastReason": "",
                "lastAtMs": 0,
            }));
        }
        let g = groups.get_mut(&key).unwrap();
        let total = g["total"].as_i64().unwrap_or(0) + 1;
        let at = i(&ev, "atMs");
        g["total"] = json!(total);
        g["lastAtMs"] = json!(at.max(g["lastAtMs"].as_i64().unwrap_or(0)));
        if s(&ev, "ok") == "1" || b_true(&ev, "ok") {
            let success = g["success"].as_i64().unwrap_or(0) + 1;
            let sum = g["totalStartMs"].as_i64().unwrap_or(0) + i(&ev, "startMs").max(0);
            g["success"] = json!(success);
            g["totalStartMs"] = json!(sum);
            g["avgStartMs"] = json!(sum / success);
            g["consecutiveFailures"] = json!(0);
            g["lastReason"] = json!("");
        } else {
            let failure = g["failure"].as_i64().unwrap_or(0) + 1;
            let streak = g["consecutiveFailures"].as_i64().unwrap_or(0) + 1;
            g["failure"] = json!(failure);
            g["consecutiveFailures"] = json!(streak);
            g["lastReason"] = json!(s(&ev, "reason"));
        }
    }
    let mut out: Vec<Value> = order.iter().filter_map(|k| groups.get(k).cloned()).collect();
    let sort_by = s(q, "sortBy");
    if sort_by == "failures" {
        out.sort_by(|a, b| b["failure"].as_i64().unwrap_or(0).cmp(&a["failure"].as_i64().unwrap_or(0)));
    } else {
        out.sort_by(|a, b| b["lastAtMs"].as_i64().unwrap_or(0).cmp(&a["lastAtMs"].as_i64().unwrap_or(0)));
    }
    let limit = i(q, "limit");
    if limit > 0 && out.len() > limit as usize {
        out.truncate(limit as usize);
    }
    json!({ "lines": out, "count": out.len() })
}

fn b_true(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 故障归类：网络不可达 / 超时 / 解析失败 / 无做种 / 其他。
pub fn classify_reason(q: &Value) -> Value {
    let reason = s(q, "reason").to_ascii_lowercase();
    let kind = if reason.contains("timeout") || reason.contains("超时") {
        "timeout"
    } else if reason.contains("seed") || reason.contains("做种") || reason.contains("stall") {
        "noSeeder"
    } else if reason.contains("dns") || reason.contains("connect") || reason.contains("网络") || reason.contains("socket") {
        "network"
    } else if reason.contains("parse") || reason.contains("json") || reason.contains("xml") || reason.contains("解析") {
        "parse"
    } else {
        "other"
    };
    json!({ "kind": kind, "reason": s(q, "reason") })
}

/// 上游 `PlayDiagnosisService._stableKey`：sha256 前 16 位的匿名稳定键。
pub fn stable_key(prefix: &str, raw: &str) -> String {
    let digest = Sha256::digest(raw.as_bytes());
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("{prefix}-{hex}")
}

pub fn stable_line_key(line_identity: &str) -> String {
    stable_key("ln", line_identity)
}

pub fn stable_source_key(source_identity: &str) -> String {
    stable_key("src", source_identity)
}

/// 上游 `markStageStart / markStageEnd / markStageUnknown` 的纯阶段状态判定。
///
/// 已完成/失败的阶段不再回退；`startUs` 只写一次；`unknown` 只把未结束阶段置为 unknown。
pub fn mark_stage(stages: &mut BTreeMap<String, Value>, stage: &str, action: &str, now_us: i64, failed: bool) -> bool {
    let entry = stages
        .entry(stage.to_string())
        .or_insert_with(|| json!({ "state": "pending", "startUs": Value::Null, "endUs": Value::Null }));
    let state = entry.get("state").and_then(Value::as_str).unwrap_or("pending");
    if state == "completed" || state == "failed" {
        return false;
    }
    match action {
        "start" => {
            if entry.get("startUs").map(|v| v.is_null()).unwrap_or(true) {
                entry["startUs"] = json!(now_us);
            }
            entry["state"] = json!("running");
        }
        "end" => {
            if entry.get("startUs").map(|v| v.is_null()).unwrap_or(true) {
                entry["startUs"] = json!(now_us);
            }
            entry["endUs"] = json!(now_us);
            entry["state"] = json!(if failed { "failed" } else { "completed" });
        }
        "unknown" => {
            entry["state"] = json!("unknown");
        }
        _ => return false,
    }
    true
}

/// 上游 `isRequestOpen`：迟到调用只作用于未关闭、未归档、未冻结且进行中的请求。
pub fn is_request_open(request: &Value) -> bool {
    !(request.get("closed").and_then(Value::as_bool).unwrap_or(false)
        || request.get("archived").and_then(Value::as_bool).unwrap_or(false)
        || request.get("startupFrozen").and_then(Value::as_bool).unwrap_or(false)
        || s(request, "outcome") == "success"
        || s(request, "outcome") == "failed")
}

/// 上游 `activeRequestIdFor`：同成员只保留最新进行中请求。
pub fn active_request_id_for(active_by_member: &BTreeMap<String, i64>, member_key: &str) -> Option<i64> {
    active_by_member.get(member_key).copied()
}

/// 上游 `services/diagnostics/play_diagnosis.dart` 的统计快照与建议码。
#[derive(Debug, Clone, Default)]
pub struct DiagnosisCounters {
    pub request_success: i64,
    pub request_failed: i64,
    pub request_cancelled: i64,
    pub playback_interrupted: i64,
    pub observed_playback_samples: i64,
    pub unobserved_playback_samples: i64,
    pub suggestions: Vec<String>,
}

impl DiagnosisCounters {
    pub fn request_denominator(&self) -> i64 {
        self.request_success + self.request_failed
    }

    pub fn request_success_rate(&self) -> Option<f64> {
        let denom = self.request_denominator();
        if denom == 0 { None } else { Some(self.request_success as f64 / denom as f64) }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "requestSuccess": self.request_success,
            "requestFailed": self.request_failed,
            "requestCancelled": self.request_cancelled,
            "playbackInterrupted": self.playback_interrupted,
            "observedPlaybackSamples": self.observed_playback_samples,
            "unobservedPlaybackSamples": self.unobserved_playback_samples,
            "requestSuccessRate": self.request_success_rate(),
            "suggestions": self.suggestions,
        })
    }
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "diagnoseLines",
    };
    match action {
        "classifyReason" => classify_reason(q),
        "stableLineKey" => json!({ "key": stable_line_key(s(q, "lineIdentity")) }),
        "stableSourceKey" => json!({ "key": stable_source_key(s(q, "sourceIdentity")) }),
        "isRequestOpen" => json!({ "open": is_request_open(q.get("request").unwrap_or(q)) }),
        "markStage" => {
            let mut stages: BTreeMap<String, Value> = q
                .get("stages")
                .and_then(Value::as_object)
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default();
            let changed = mark_stage(
                &mut stages,
                s(q, "stage"),
                s(q, "stageAction"),
                i(q, "nowUs"),
                q.get("failed").and_then(Value::as_bool).unwrap_or(false),
            );
            json!({ "changed": changed, "stages": Value::Object(stages.into_iter().collect()) })
        }
        _ => diagnose_lines(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_and_resets_streak() {
        let q = json!({ "events": [
            { "lineKey": "a", "name": "A", "ok": false, "reason": "timeout", "startMs": 100, "atMs": 1 },
            { "lineKey": "a", "name": "A", "ok": false, "reason": "timeout", "startMs": 100, "atMs": 2 },
            { "lineKey": "a", "name": "A", "ok": true, "startMs": 400, "atMs": 3 },
            { "lineKey": "b", "name": "B", "ok": false, "reason": "no seeder", "startMs": 50, "atMs": 4 }
        ], "sortBy": "failures" });
        let r = diagnose_lines(&q);
        assert_eq!(r["count"], 2);
        assert_eq!(r["lines"][0]["lineKey"], "a");
        assert_eq!(r["lines"][0]["failure"], 2);
        assert_eq!(r["lines"][0]["consecutiveFailures"], 0);
        assert_eq!(r["lines"][0]["avgStartMs"], 400);
        assert_eq!(classify_reason(&json!({ "reason": "Connect timeout" }))["kind"], "timeout");
        assert_eq!(classify_reason(&json!({ "reason": "no seeder" }))["kind"], "noSeeder");
    }

    #[test]
    fn stable_keys_and_terminal_stage_guard() {
        assert!(stable_line_key("http://a.b/1.m3u8").starts_with("ln-"));
        assert_eq!(stable_line_key("x").len(), 19);
        assert!(stable_source_key("site|vod").starts_with("src-"));
        assert!(is_request_open(&json!({"outcome": "inProgress", "closed": false})));
        assert!(!is_request_open(&json!({"outcome": "inProgress", "startupFrozen": true})));
        let mut stages = BTreeMap::new();
        assert!(mark_stage(&mut stages, "parse", "start", 100, false));
        assert!(mark_stage(&mut stages, "parse", "end", 200, false));
        assert!(!mark_stage(&mut stages, "parse", "start", 300, false));
        assert_eq!(stages["parse"]["state"], "completed");
    }

    #[test]
    fn diagnosis_counters_emit_upstream_stat_keys() {
        let c = DiagnosisCounters {
            request_success: 9, request_failed: 1, request_cancelled: 2,
            playback_interrupted: 3, observed_playback_samples: 40,
            unobserved_playback_samples: 5, suggestions: vec!["switchLine".into()],
        };
        assert_eq!(c.request_denominator(), 10);
        assert_eq!(c.request_success_rate(), Some(0.9));
        let v = c.to_json();
        assert_eq!(v["requestSuccess"], 9);
        assert_eq!(v["playbackInterrupted"], 3);
        assert_eq!(v["observedPlaybackSamples"], 40);
        assert_eq!(v["suggestions"][0], "switchLine");
        assert_eq!(DiagnosisCounters::default().request_success_rate(), None);
    }
}
