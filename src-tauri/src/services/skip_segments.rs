//! 播放器「跳过片头 / 片尾」资源级设置（对齐上游 `services/player/skip_segments.dart`）。
//!
//! - 秒数上限 6 小时，非法/负数归 0；
//! - 设置按资源生效：写入时先删掉该资源下所有集的旧记录，只保留当前一条，
//!   两项都为 0 表示清除整个资源的设置，不再继承；
//! - 片尾跳过需时长已知、outro > 1s、出点落在片内且未触发过；
//! - 进度条右键双击窗口 300ms、位置偏差 24px。

use std::collections::BTreeMap;

use serde_json::{json, Value};

pub const SKIP_SEC_MAX: i64 = 6 * 3600;
pub const DOUBLE_TAP_WINDOW_MS: i64 = 300;
pub const DOUBLE_TAP_SLOP: f64 = 24.0;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn bf(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn clamp_skip_seconds(v: &Value) -> i64 {
    let n = v
        .as_i64()
        .or_else(|| v.as_u64().map(|u| u as i64))
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .unwrap_or(0);
    if n <= 0 {
        0
    } else {
        n.min(SKIP_SEC_MAX)
    }
}

pub fn normalize_skip_record(raw: &Value) -> Option<Value> {
    let intro = clamp_skip_seconds(raw.get("intro").unwrap_or(&Value::Null));
    let outro = clamp_skip_seconds(raw.get("outro").unwrap_or(&Value::Null));
    if intro <= 0 && outro <= 0 {
        return None;
    }
    let at = i64f(raw, "at");
    let from = s(raw, "from");
    let mut out = json!({ "intro": intro, "outro": outro, "at": at });
    if !from.is_empty() {
        out["from"] = json!(from);
    }
    Some(out)
}

pub fn store_key(resource: &str, episode: &str) -> String {
    format!("{}|{}", resource.trim(), episode.trim())
}

/// `store` 为 `key -> record`；返回该资源最近一次保存的设置。
pub fn latest_skip_of_resource(store: &BTreeMap<String, Value>, resource: &str) -> Option<(String, Value)> {
    let prefix = format!("{}|", resource.trim());
    if prefix == "|" {
        return None;
    }
    let mut best: Option<(String, Value)> = None;
    for (key, rec) in store {
        if !key.starts_with(&prefix) {
            continue;
        }
        if best.as_ref().map(|(_, b)| i64f(rec, "at") > i64f(b, "at")).unwrap_or(true) {
            best = Some((key[prefix.len()..].to_string(), rec.clone()));
        }
    }
    best
}

pub fn put_resource_skip_record(
    store: &BTreeMap<String, Value>,
    resource: &str,
    episode: &str,
    segment: &Value,
    label: &str,
    now_ms: i64,
) -> BTreeMap<String, Value> {
    let mut out = store.clone();
    let trimmed = resource.trim();
    if trimmed.is_empty() {
        return out;
    }
    let prefix = format!("{trimmed}|");
    out.retain(|k, _| !k.starts_with(&prefix));
    let candidate = json!({
        "intro": segment.get("intro").unwrap_or(&Value::Null),
        "outro": segment.get("outro").unwrap_or(&Value::Null),
        "at": now_ms,
        "from": label,
    });
    if let Some(rec) = normalize_skip_record(&candidate) {
        out.insert(store_key(trimmed, episode), rec);
    }
    out
}

pub fn should_skip_outro(position_ms: i64, duration_ms: i64, outro_sec: i64, fired: bool) -> bool {
    if fired || outro_sec <= 1 || duration_ms <= 0 {
        return false;
    }
    let point = duration_ms - outro_sec * 1000;
    point > 1000 && point < duration_ms && position_ms >= point
}

pub fn is_skip_double_tap(gap_ms: i64, dx: f64, last_dx: f64) -> bool {
    if gap_ms < 0 || gap_ms > DOUBLE_TAP_WINDOW_MS {
        return false;
    }
    (dx - last_dx).abs() <= DOUBLE_TAP_SLOP
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "clampSeconds" => json!({ "seconds": clamp_skip_seconds(q.get("value").unwrap_or(&Value::Null)) }),
        "normalizeRecord" => json!({ "record": normalize_skip_record(q.get("record").unwrap_or(&Value::Null)) }),
        "resolve" => {
            let mut store = BTreeMap::new();
            if let Some(obj) = q.get("store").and_then(Value::as_object) {
                for (k, v) in obj {
                    store.insert(k.clone(), v.clone());
                }
            }
            let resource = s(q, "resource");
            let episode = s(q, "episode").trim().to_string();
            match latest_skip_of_resource(&store, resource) {
                Some((from_ep, rec)) => json!({
                    "intro": i64f(&rec, "intro"),
                    "outro": i64f(&rec, "outro"),
                    "inheritedFrom": if from_ep == episode {
                        String::new()
                    } else if !s(&rec, "from").is_empty() {
                        s(&rec, "from").to_string()
                    } else {
                        from_ep
                    },
                }),
                None => Value::Null,
            }
        }
        "putResource" => {
            let mut store = BTreeMap::new();
            if let Some(obj) = q.get("store").and_then(Value::as_object) {
                for (k, v) in obj {
                    store.insert(k.clone(), v.clone());
                }
            }
            let seg = q.get("segment").unwrap_or(q);
            let out = put_resource_skip_record(
                &store,
                s(q, "resource"),
                s(q, "episode"),
                seg,
                s(q, "label"),
                i64f(q, "nowMs"),
            );
            json!({ "store": Value::Object(out.into_iter().collect()) })
        }
        "shouldSkipOutro" => json!({
            "skip": should_skip_outro(
                i64f(q, "positionMs"), i64f(q, "durationMs"),
                i64f(q, "outroSec"), bf(q, "fired"))
        }),
        "isDoubleTap" => json!({
            "doubleTap": is_skip_double_tap(
                i64f(q, "gapMs"),
                q.get("dx").and_then(Value::as_f64).unwrap_or(0.0),
                q.get("lastDx").and_then(Value::as_f64).unwrap_or(0.0))
        }),
        _ => json!({ "error": "unknown skip_segments action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resource_level_setting_replaces_all_episodes() {
        let store = BTreeMap::from([
            ("r|第1集".to_string(), json!({"intro": 10, "outro": 20, "at": 100})),
            ("r|第2集".to_string(), json!({"intro": 30, "outro": 40, "at": 200})),
        ]);
        let out = put_resource_skip_record(&store, "r", "第3集", &json!({"intro": 60, "outro": 90}), "第3集", 500);
        assert_eq!(out.len(), 1);
        assert_eq!(out["r|第3集"]["intro"], 60);
    }

    #[test]
    fn outro_and_double_tap_gates() {
        assert!(should_skip_outro(599_000, 600_000, 90, false));
        assert!(!should_skip_outro(599_000, 600_000, 90, true));
        assert!(!should_skip_outro(100, 600_000, 90, false));
        assert!(is_skip_double_tap(200, 100.0, 110.0));
        assert!(!is_skip_double_tap(400, 100.0, 110.0));
        assert!(!is_skip_double_tap(200, 100.0, 140.0));
    }

    #[test]
    fn clamp_skip_seconds_bounds() {
        assert_eq!(clamp_skip_seconds(&json!(-5)), 0);
        assert_eq!(clamp_skip_seconds(&json!("999999")), SKIP_SEC_MAX);
    }
}
