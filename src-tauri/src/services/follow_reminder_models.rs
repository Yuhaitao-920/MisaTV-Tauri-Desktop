//! 对齐上游 `services/follow_reminders/follow_reminder_models.dart`：提醒作用域、静默时段与去重。
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn b(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(default)
}

pub fn quiet_hours_from_json(raw: &Value) -> Value {
    json!({
        "enabled": b(raw, "enabled", false),
        "startMinute": i(raw, "startMinute").clamp(0, 1439) as i64,
        "endMinute": i(raw, "endMinute").clamp(0, 1439) as i64,
    })
}

pub fn default_quiet_hours() -> Value {
    json!({ "enabled": false, "startMinute": 1380, "endMinute": 420 })
}

pub fn quiet_hours_contains(quiet: &Value, minute_of_day: i64) -> bool {
    if !b(quiet, "enabled", false) {
        return false;
    }
    let start = i(quiet, "startMinute");
    let end = i(quiet, "endMinute");
    if start == end {
        return false;
    }
    let m = minute_of_day.clamp(0, 1439);
    if start < end {
        m >= start && m < end
    } else {
        m >= start || m < end
    }
}

pub fn scope_settings_from_json(raw: &Value) -> Value {
    let q = raw.get("quietHours").unwrap_or(&Value::Null);
    json!({
        "enabled": b(raw, "enabled", false),
        "quietHours": quiet_hours_from_json(q),
        "baselineInitialized": b(raw, "baselineInitialized", false),
    })
}

pub fn default_scope_settings() -> Value {
    json!({ "enabled": false, "quietHours": default_quiet_hours(), "baselineInitialized": false })
}

pub fn subscription_key(scope: &str, work_id: &str) -> String {
    format!("{scope}\u{0}{work_id}")
}

pub fn reminder_key(scope: &str, work_id: &str, episode_token: &str) -> String {
    format!("{scope}\u{0}{work_id}\u{0}{episode_token}")
}

pub fn subscription_matches_token(sub: &Value, token: &str) -> bool {
    let tokens = match sub.get("episodeTokens").and_then(Value::as_array) {
        Some(arr) => arr,
        None => return true,
    };
    if tokens.is_empty() {
        return true;
    }
    tokens.iter().any(|v| v.as_str() == Some(token))
}

pub fn subscription_from_json(raw: &Value) -> Option<Value> {
    let scope = s(raw, "scope");
    let work_id = s(raw, "workId");
    if scope.is_empty() || work_id.is_empty() {
        return None;
    }
    let mut tokens: Vec<String> = raw
        .get("episodeTokens")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    tokens.sort();
    tokens.dedup();
    Some(json!({
        "key": subscription_key(scope, work_id),
        "scope": scope,
        "workId": work_id,
        "subscribedAt": i(raw, "subscribedAt"),
        "workTitle": s(raw, "workTitle"),
        "episodeTokens": tokens,
    }))
}

pub fn state_from_json(raw: &Value) -> Value {
    let mut scopes = BTreeMap::new();
    if let Some(obj) = raw.get("scopes").and_then(Value::as_object) {
        for (k, v) in obj {
            scopes.insert(k.clone(), scope_settings_from_json(v));
        }
    }
    let mut subscriptions = BTreeMap::new();
    if let Some(obj) = raw.get("subscriptions").and_then(Value::as_object) {
        for (k, v) in obj {
            if let Some(sub) = subscription_from_json(v) {
                subscriptions.insert(k.clone(), sub);
            }
        }
    }
    let read_int_map = |key: &str| -> BTreeMap<String, i64> {
        let mut out = BTreeMap::new();
        if let Some(obj) = raw.get(key).and_then(Value::as_object) {
            for (k, v) in obj {
                if let Some(n) = v.as_i64() {
                    if n >= 0 {
                        out.insert(k.clone(), n);
                    }
                }
            }
        }
        out
    };
    json!({
        "version": 1,
        "scopes": scopes,
        "subscriptions": subscriptions,
        "delivered": read_int_map("delivered"),
        "knownEvents": read_int_map("knownEvents"),
    })
}

/// 审核一条新剧集事件是否应该投递本地提醒。
pub fn delivery_decision(
    state: &Value,
    scope: &str,
    work_id: &str,
    episode_token: &str,
    detected_at: i64,
    minute_of_day: i64,
) -> Value {
    let sub_key = subscription_key(scope, work_id);
    let key = reminder_key(scope, work_id, episode_token);
    let scopes = state.get("scopes").unwrap_or(&Value::Null);
    let settings = scopes.get(scope).cloned().unwrap_or_else(default_scope_settings);
    let delivered = state.get("delivered").and_then(Value::as_object);
    let known = state.get("knownEvents").and_then(Value::as_object);

    let reason = if !b(&settings, "enabled", false) {
        "disabled"
    } else if delivered.map(|m| m.contains_key(&key)).unwrap_or(false) {
        "delivered"
    } else if known.map(|m| m.contains_key(&key)).unwrap_or(false) {
        "baseline"
    } else if !b(&settings, "baselineInitialized", false) {
        "baseline"
    } else if quiet_hours_contains(settings.get("quietHours").unwrap_or(&Value::Null), minute_of_day) {
        "quietHours"
    } else {
        let sub = state
            .get("subscriptions")
            .and_then(Value::as_object)
            .and_then(|m| m.get(&sub_key));
        match sub {
            Some(s) if subscription_matches_token(s, episode_token) => "deliver",
            _ => "notSubscribed",
        }
    };
    json!({
        "decision": reason,
        "shouldDeliver": reason == "deliver",
        "reminderKey": key,
        "detectedAt": detected_at,
    })
}

/// 儿童模式通知不暴露片名与集数。
pub fn redact_notification(title: &str, body: &str, kids_mode: bool) -> Value {
    if kids_mode {
        json!({ "title": "追剧更新", "body": "有新的剧集更新", "kidsMode": true })
    } else {
        json!({ "title": title, "body": body, "kidsMode": false })
    }
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "quietHoursContains" => json!({
            "contained": quiet_hours_contains(q.get("quietHours").unwrap_or(&Value::Null), i(q, "minuteOfDay"))
        }),
        "stateFromJson" => state_from_json(q.get("state").unwrap_or(&Value::Null)),
        "deliveryDecision" => delivery_decision(
            q.get("state").unwrap_or(&Value::Null),
            s(q, "scope"),
            s(q, "workId"),
            s(q, "episodeToken"),
            i(q, "detectedAt"),
            i(q, "minuteOfDay"),
        ),
        "redactNotification" => redact_notification(s(q, "title"), s(q, "body"), b(q, "kidsMode", false)),
        "reminderKey" => json!({ "key": reminder_key(s(q, "scope"), s(q, "workId"), s(q, "episodeToken")) }),
        _ => json!({ "error": "unknown follow_reminder_models action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_hours_cross_midnight() {
        let q = json!({ "enabled": true, "startMinute": 1380, "endMinute": 420 });
        assert!(quiet_hours_contains(&q, 1400));
        assert!(quiet_hours_contains(&q, 60));
        assert!(!quiet_hours_contains(&q, 720));
        assert!(!quiet_hours_contains(&json!({ "enabled": true, "startMinute": 60, "endMinute": 60 }), 60));
    }

    #[test]
    fn state_defaults_disabled_and_scoped() {
        let st = state_from_json(&json!({}));
        assert_eq!(delivery_decision(&st, "s", "w", "S01E01", 1, 720)["decision"], "disabled");
    }

    #[test]
    fn delivery_respects_baseline_dedupe_and_quiet() {
        let mut st = state_from_json(&json!({
            "scopes": { "s": { "enabled": true, "baselineInitialized": true, "quietHours": { "enabled": true, "startMinute": 1380, "endMinute": 420 } } },
            "subscriptions": { "s\u{0}w": { "scope": "s", "workId": "w", "subscribedAt": 10, "episodeTokens": ["S01E01"] } }
        }));
        assert_eq!(delivery_decision(&st, "s", "w", "S01E01", 100, 720)["decision"], "deliver");
        assert_eq!(delivery_decision(&st, "s", "w", "S01E01", 100, 60)["decision"], "quietHours");
        assert_eq!(delivery_decision(&st, "s", "w", "S01E02", 100, 720)["decision"], "notSubscribed");
        st["delivered"][reminder_key("s", "w", "S01E01")] = json!(200);
        assert_eq!(delivery_decision(&st, "s", "w", "S01E01", 100, 720)["decision"], "delivered");
    }

    #[test]
    fn kids_redaction() {
        assert_eq!(redact_notification("成人片名", "第3集", true)["title"], "追剧更新");
        assert_eq!(redact_notification("普通片名", "第3集", false)["title"], "普通片名");
    }
}
