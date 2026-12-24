//! 播放诊断与最近线路统计（对齐 `lib/ui/widgets/play_diagnosis_panel.dart`）。
//!
//! 把播放日志按线路分组，统计成功率 / 平均起播耗时 / 最近失败原因，
//! 供播放器「播放诊断」面板与「最近线路统计」弹窗展示。

use serde_json::{json, Value};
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

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "diagnoseLines",
    };
    match action {
        "classifyReason" => classify_reason(q),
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
}
