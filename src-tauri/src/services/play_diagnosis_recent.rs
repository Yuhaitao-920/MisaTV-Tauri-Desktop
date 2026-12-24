//! 播放诊断预览与分成员最近尝试 / 请求统计。
//! 对齐上游 `lib/services/diagnostics/play_diagnosis.dart` 的
//! `RecentAttemptSample` / `RecentRequestSample` / `recentAttempts` /
//! `recentRequests` / `recentStats` / `lineQuality` / `clear`：
//! - 仅保存枚举、相对耗时与安全引用（lineKey / sourceKey），不保存任何媒体直链或 Cookie；
//! - 按 memberKey 隔离，儿童档案不泄漏其他成员样本；
//! - 统计口径与上游一致：success / failed / cancelled、平均取链/初始化/起播耗时、
//!   缓冲事件与总时长、按 kind/platform/kernel/startKind/source/line 分组。

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use serde_json::{json, Value};

const MAX_SAMPLES: usize = 120;

fn store() -> &'static Mutex<BTreeMap<String, Vec<Value>>> {
    static STORE: OnceLock<Mutex<BTreeMap<String, Vec<Value>>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn s<'a>(v: Option<&'a Value>, key: &str) -> &'a str {
    v.and_then(|x| x.get(key)).and_then(Value::as_str).unwrap_or("")
}

fn i(v: Option<&Value>, key: &str) -> i64 {
    v.and_then(|x| x.get(key)).and_then(Value::as_i64).unwrap_or(0)
}

fn opt_i64(v: Option<&Value>, key: &str) -> Option<i64> {
    v.and_then(|x| x.get(key)).and_then(|n| n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)))
}

fn b(v: Option<&Value>, key: &str) -> bool {
    v.and_then(|x| x.get(key)).and_then(Value::as_bool).unwrap_or(false)
}

fn member_key(q: &Value) -> String {
    let raw = s(q.get("memberKey"), "memberKey");
    if raw.is_empty() { "default".to_string() } else { raw.to_string() }
}

fn outcome_of(v: &str) -> &'static str {
    match v {
        "success" | "ok" => "success",
        "failed" | "error" => "failed",
        "inProgress" | "in_progress" => "inProgress",
        _ => "cancelled",
    }
}

/// 归一化一次已结束线路尝试（不包含任何 URL、标题或凭据）。
pub fn normalize_attempt(raw: &Value) -> Value {
    let outcome = outcome_of(s(Some(raw), "outcome"));
    let line_key = s(Some(raw), "lineKey").trim().to_string();
    let source_key = s(Some(raw), "sourceKey").trim().to_string();
    json!({
        "kind": s(Some(raw), "kind"),
        "platform": s(Some(raw), "platform"),
        "kernel": s(Some(raw), "kernel"),
        "startKind": s(Some(raw), "startKind"),
        "outcome": outcome,
        "failure": s(Some(raw), "failure"),
        "linkMs": opt_i64(Some(raw), "linkMs"),
        "initMs": opt_i64(Some(raw), "initMs"),
        "startupMs": opt_i64(Some(raw), "startupMs"),
        "bufferingCount": i(Some(raw), "bufferingCount").max(0),
        "bufferingTotalMs": i(Some(raw), "bufferingTotalMs").max(0),
        "bufferingObserved": b(Some(raw), "bufferingObserved")
            || i(Some(raw), "bufferingCount").max(0) > 0,
        "lineKey": if line_key.is_empty() { Value::Null } else { json!(line_key) },
        "sourceKey": if source_key.is_empty() { Value::Null } else { json!(source_key) },
    })
}

pub fn normalize_request(raw: &Value) -> Value {
    json!({
        "kind": s(Some(raw), "kind"),
        "platform": s(Some(raw), "platform"),
        "kernel": s(Some(raw), "kernel"),
        "startKind": s(Some(raw), "startKind"),
        "outcome": outcome_of(s(Some(raw), "outcome")),
        "failure": s(Some(raw), "failure"),
        "startupMs": opt_i64(Some(raw), "startupMs"),
    })
}

fn push_sample(kind: &str, member: &str, sample: Value) -> usize {
    let mut map = store().lock().unwrap_or_else(|e| e.into_inner());
    let bucket = map.entry(format!("{kind}:{member}")).or_default();
    bucket.push(sample);
    if bucket.len() > MAX_SAMPLES {
        let drop = bucket.len() - MAX_SAMPLES;
        bucket.drain(..drop);
    }
    bucket.len()
}

pub fn record_attempt(member: &str, raw: &Value) -> usize {
    push_sample("attempt", member, normalize_attempt(raw))
}

pub fn record_request(member: &str, raw: &Value) -> usize {
    push_sample("request", member, normalize_request(raw))
}

fn samples(kind: &str, member: &str) -> Vec<Value> {
    store()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&format!("{kind}:{member}"))
        .cloned()
        .unwrap_or_default()
}

pub fn recent_attempts(member: &str) -> Vec<Value> {
    samples("attempt", member)
}

pub fn recent_requests(member: &str) -> Vec<Value> {
    samples("request", member)
}

fn group_stats(counts: &BTreeMap<String, [i64; 4]>) -> Value {
    let mut out = serde_json::Map::new();
    for (k, c) in counts {
        out.insert(k.clone(), json!({
            "samples": c[0],
            "success": c[1],
            "failed": c[2],
            "cancelled": c[3],
        }));
    }
    Value::Object(out)
}

fn add_bucket(counts: &mut BTreeMap<String, [i64; 4]>, key: &str, outcome: &str) {
    let e = counts.entry(key.to_string()).or_insert([0, 0, 0, 0]);
    e[0] += 1;
    match outcome {
        "success" => e[1] += 1,
        "failed" => e[2] += 1,
        _ => e[3] += 1,
    }
}

fn avg(sum: i64, count: i64) -> Value {
    if count <= 0 { Value::Null } else { json!((sum as f64 / count as f64).round() as i64) }
}

/// 与上游 `RecentLineStats` / `LineQualitySummary` 对齐的分组统计。
pub fn recent_stats(member: &str) -> Value {
    let list = recent_attempts(member);
    let requests = recent_requests(member);
    let mut success = 0i64;
    let mut failed = 0i64;
    let mut cancelled = 0i64;
    let mut link_sum = 0i64;
    let mut link_count = 0i64;
    let mut init_sum = 0i64;
    let mut init_count = 0i64;
    let mut startup_sum = 0i64;
    let mut startup_count = 0i64;
    let mut buffering_events = 0i64;
    let mut buffering_ms = 0i64;
    let mut by_kind: BTreeMap<String, [i64; 4]> = BTreeMap::new();
    let mut by_platform: BTreeMap<String, [i64; 4]> = BTreeMap::new();
    let mut by_kernel: BTreeMap<String, [i64; 4]> = BTreeMap::new();
    let mut by_start_kind: BTreeMap<String, [i64; 4]> = BTreeMap::new();
    let mut by_source: BTreeMap<String, [i64; 4]> = BTreeMap::new();
    let mut line_buckets: BTreeMap<String, Vec<Value>> = BTreeMap::new();

    for item in &list {
        let outcome = s(Some(item), "outcome");
        match outcome {
            "success" => success += 1,
            "failed" => failed += 1,
            _ => cancelled += 1,
        }
        if let Some(ms) = opt_i64(Some(item), "linkMs") { link_sum += ms; link_count += 1; }
        if let Some(ms) = opt_i64(Some(item), "initMs") { init_sum += ms; init_count += 1; }
        if let Some(ms) = opt_i64(Some(item), "startupMs") { startup_sum += ms; startup_count += 1; }
        buffering_events += i(Some(item), "bufferingCount");
        buffering_ms += i(Some(item), "bufferingTotalMs");
        add_bucket(&mut by_kind, s(Some(item), "kind"), outcome);
        add_bucket(&mut by_platform, s(Some(item), "platform"), outcome);
        add_bucket(&mut by_kernel, s(Some(item), "kernel"), outcome);
        add_bucket(&mut by_start_kind, s(Some(item), "startKind"), outcome);
        if let Some(src) = item.get("sourceKey").and_then(Value::as_str) {
            if !src.is_empty() { add_bucket(&mut by_source, src, outcome); }
        }
        if let Some(line) = item.get("lineKey").and_then(Value::as_str) {
            if !line.is_empty() {
                line_buckets.entry(line.to_string()).or_default().push(item.clone());
            }
        }
    }
    let mut by_line = serde_json::Map::new();
    for (line, items) in &line_buckets {
        by_line.insert(line.clone(), line_quality_from_items(line, &items, &list));
    }
    let total = list.len() as i64;
    json!({
        "memberKey": member,
        "samples": total,
        "success": success,
        "failed": failed,
        "cancelled": cancelled,
        "successRate": if total > 0 { (success as f64 / total as f64).round() as i64 } else { 0 },
        "avgLinkMs": avg(link_sum, link_count),
        "avgInitMs": avg(init_sum, init_count),
        "avgStartupMs": avg(startup_sum, startup_count),
        "bufferingEvents": buffering_events,
        "bufferingTotalMs": buffering_ms,
        "requestSamples": requests.len(),
        "byKind": group_stats(&by_kind),
        "byPlatform": group_stats(&by_platform),
        "byKernel": group_stats(&by_kernel),
        "byStartKind": group_stats(&by_start_kind),
        "bySource": group_stats(&by_source),
        "byLine": Value::Object(by_line),
    })
}

fn line_quality_from_items(line_key: &str, items: &[Value], all: &[Value]) -> Value {
    let mut success = 0i64;
    let mut failed = 0i64;
    let mut cancelled = 0i64;
    let mut startup_sum = 0i64;
    let mut startup_count = 0i64;
    let mut buffering_events = 0i64;
    let mut buffering_ms = 0i64;
    let mut last_failure = String::new();
    for item in items {
        match s(Some(item), "outcome") {
            "success" => success += 1,
            "failed" => { failed += 1; last_failure = s(Some(item), "failure").to_string(); }
            _ => cancelled += 1,
        }
        if let Some(ms) = opt_i64(Some(item), "startupMs") { startup_sum += ms; startup_count += 1; }
        buffering_events += i(Some(item), "bufferingCount");
        buffering_ms += i(Some(item), "bufferingTotalMs");
    }
    let samples = items.len() as i64;
    let share = if all.is_empty() { 0.0 } else { samples as f64 / all.len() as f64 };
    json!({
        "lineKey": line_key,
        "samples": samples,
        "success": success,
        "failed": failed,
        "cancelled": cancelled,
        "successRate": if samples > 0 { (success as f64 / samples as f64 * 100.0).round() as i64 } else { 0 },
        "sharePercent": (share * 100.0).round() as i64,
        "avgStartupMs": avg(startup_sum, startup_count),
        "bufferingEvents": buffering_events,
        "bufferingTotalMs": buffering_ms,
        "lastFailure": last_failure,
    })
}

pub fn line_quality(member: &str, line_key: &str) -> Option<Value> {
    let list = recent_attempts(member);
    let items: Vec<Value> = list
        .iter()
        .filter(|it| it.get("lineKey").and_then(Value::as_str).unwrap_or("") == line_key)
        .cloned()
        .collect();
    if items.is_empty() { None } else { Some(line_quality_from_items(line_key, &items, &list)) }
}

/// 清空指定成员或全部样本的当前报告与近期统计。
pub fn clear(member: Option<&str>) -> usize {
    let mut map = store().lock().unwrap_or_else(|e| e.into_inner());
    let removed = match member {
        None => {
            let n = map.values().map(|v| v.len()).sum();
            map.clear();
            n
        }
        Some(m) => {
            let key = if m.trim().is_empty() { "default" } else { m.trim() };
            map.remove(&format!("attempt:{key}")).map(|v| v.len()).unwrap_or(0)
                + map.remove(&format!("request:{key}")).map(|v| v.len()).unwrap_or(0)
        }
    };
    removed
}

pub fn preview(q: &Value) -> Value {
    let member = member_key(q);
    let stats = recent_stats(&member);
    let advice = super::play_diagnosis_rules::diagnose_lines(q);
    json!({
        "memberKey": member,
        "recentAttempts": recent_attempts(&member),
        "recentRequests": recent_requests(&member),
        "recentStats": stats,
        "advice": advice,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(Some(q), "action");
    match action {
        "recordAttempt" => json!({ "stored": record_attempt(&member_key(q), q) }),
        "recordRequest" => json!({ "stored": record_request(&member_key(q), q) }),
        "recentAttempts" => json!({ "attempts": recent_attempts(&member_key(q)) }),
        "recentRequests" => json!({ "requests": recent_requests(&member_key(q)) }),
        "recentStats" => recent_stats(&member_key(q)),
        "lineQuality" => {
            let line = s(Some(q), "lineKey").to_string();
            match line_quality(&member_key(q), &line) {
                Some(v) => v,
                None => Value::Null,
            }
        }
        "clear" => match q.get("memberKey") {
            Some(Value::Null) | None => json!({ "cleared": clear(None) }),
            Some(_) => json!({ "cleared": clear(Some(&member_key(q))) }),
        },
        "preview" => preview(q),
        _ => json!({ "error": "unknown play_diagnosis_recent action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_attempt_and_tracks_stats() {
        let raw = json!({"kind": "vod", "platform": "windows", "kernel": "mpv",
            "startKind": "direct", "outcome": "success", "linkMs": 120, "initMs": 300,
            "startupMs": 420, "bufferingCount": 1, "bufferingTotalMs": 800,
            "lineKey": "line-a", "sourceKey": "src-a"});
        let n = normalize_attempt(&raw);
        assert_eq!(n["outcome"], "success");
        assert_eq!(n["bufferingObserved"], true);
        let member = "test_diag_stats";
        clear(Some(member));
        record_attempt(member, &raw);
        record_attempt(member, &json!({"outcome": "failed", "failure": "timeout", "lineKey": "line-a"}));
        let st = recent_stats(member);
        assert_eq!(st["samples"], 2);
        assert_eq!(st["success"], 1);
        assert_eq!(st["failed"], 1);
        assert_eq!(st["avgLinkMs"], 120);
        assert_eq!(st["byLine"]["line-a"]["successRate"], 50);
        assert!(line_quality(member, "line-a").is_some());
        assert_eq!(clear(Some(member)), 2);
        assert!(recent_attempts(member).is_empty());
    }

    #[test]
    fn member_isolation_and_caps() {
        let a = "test_diag_a";
        let b = "test_diag_b";
        clear(Some(a));
        clear(Some(b));
        record_attempt(a, &json!({"outcome": "success"}));
        assert!(recent_attempts(b).is_empty());
        for _ in 0..(MAX_SAMPLES + 5) {
            record_attempt(a, &json!({"outcome": "cancelled"}));
        }
        assert_eq!(recent_attempts(a).len(), MAX_SAMPLES);
        clear(Some(a));
    }
}
