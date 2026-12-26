//! 追剧后台提醒调度与首次开启基线（对齐上游
//! `services/follow_reminders/follow_reminder_scheduler.dart` + `follow_reminder_engine.dart`）。
//!
//! - 每 5 分钟检查一次，主窗口运行；独立播放器窗口不重复调度；
//! - 切档后先取消旧范围通知，即使新成员关闭提醒也不留旧通知；
//! - 等待网络期间切档/换成员，丢弃旧结果并取消本范围；
//! - 首次开启提醒时把现有可信事件记为基线，避免历史更新轰炸用户。

use serde_json::{json, Value};

pub const INTERVAL_MS: i64 = 5 * 60 * 1000;
/// 上游 `follow_reminder_store.dart::keyBase`。
pub const FOLLOW_REMINDERS_KEY: &str = super::upstream_contract_keys::FOLLOW_REMINDERS_KEY;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn bf(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 调度门控：返回是否执行本轮检查与原因。
pub fn scheduler_decision(q: &Value) -> Value {
    let running = bf(q, "running");
    let secondary = bf(q, "secondaryWindow");
    let enabled = bf(q, "enabled");
    let scope_changed = !s(q, "lastScope").is_empty() && s(q, "lastScope") != s(q, "scope");
    let waiting_network = !s(q, "scopeBeforeNetwork").is_empty();
    let stale_after_network = waiting_network
        && (s(q, "scopeBeforeNetwork") != s(q, "scope")
            || (!s(q, "viewerBeforeNetwork").is_empty()
                && s(q, "viewerBeforeNetwork") != s(q, "viewerId")));
    let resumed = bf(q, "lifecycleResumed");
    let cancel_old_scope = if scope_changed {
        Some(s(q, "lastScope").to_string())
    } else {
        None
    };
    if running || secondary {
        return json!({
            "run": false, "cancelScope": cancel_old_scope,
            "reason": if secondary { "secondaryWindow" } else { "alreadyRunning" },
        });
    }
    if stale_after_network {
        return json!({
            "run": false,
            "cancelScope": Some(s(q, "scope").to_string()),
            "reason": "scopeChangedDuringNetwork",
        });
    }
    if !enabled && !resumed {
        return json!({
            "run": false, "cancelScope": cancel_old_scope, "reason": "disabled",
        });
    }
    json!({
        "run": true,
        "cancelScope": cancel_old_scope,
        "reason": if resumed { "lifecycleResumed" } else { "interval" },
        "intervalMs": INTERVAL_MS,
        "storeKey": FOLLOW_REMINDERS_KEY,
    })
}

/// 首次开启范围提醒：把当前全部可信事件写进 knownEvents（不投递）。
pub fn enable_scope_baseline(q: &Value) -> Value {
    let scope = s(q, "scope");
    let now_ms = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    let mut known: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
    if let Some(obj) = q.get("knownEvents").and_then(Value::as_object) {
        for (k, v) in obj {
            if let Some(n) = v.as_i64() {
                known.insert(k.clone(), n);
            }
        }
    }
    let events = q.get("updateEvents").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut added = 0usize;
    for ev in &events {
        let token = s(ev, "episodeToken");
        if token.is_empty() || bf(ev, "untrusted") {
            continue;
        }
        let key = format!("{scope}|{}|{}|{token}", s(ev, "workId"), s(ev, "episodeId"));
        if !known.contains_key(&key) {
            known.insert(key, now_ms);
            added += 1;
        }
    }
    let baseline_initialized = bf(q, "baselineInitialized");
    json!({
        "enabled": true,
        "baselineInitialized": true,
        "addedBaseline": added,
        "alreadyInitialized": baseline_initialized,
        "knownEvents": Value::Object(known.into_iter().map(|(k, v)| (k, json!(v))).collect()),
    })
}

/// 上游 `FollowReminderEngine.disableScope`：仅关闭该范围的提醒开关。
pub fn disable_scope(q: &Value) -> Value {
    json!({
        "scope": s(q, "scope"),
        "enabled": false,
        "quietHours": q.get("quietHours").cloned().unwrap_or(Value::Null),
        "baselineInitialized": bf(q, "baselineInitialized"),
    })
}

/// 上游 `FollowReminderEngine.setQuietHours`：免打扰时段只作用于指定范围。
pub fn set_quiet_hours(q: &Value) -> Value {
    json!({
        "scope": s(q, "scope"),
        "enabled": bf(q, "enabled"),
        "quietHours": q.get("quietHours").cloned().unwrap_or(Value::Null),
        "baselineInitialized": bf(q, "baselineInitialized"),
    })
}

/// 上游 `FollowReminderEngine.recordKnownEventsForScope`：
/// 记录范围内所有可信更新事件为已见（不投递），用于首次开启基线。
pub fn record_known_events_for_scope(q: &Value) -> Value {
    let scope = s(q, "scope");
    let now_ms = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    let mut known: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
    if let Some(obj) = q.get("knownEvents").and_then(Value::as_object) {
        for (k, v) in obj {
            if let Some(n) = v.as_i64() {
                known.insert(k.clone(), n);
            }
        }
    }
    let events = q.get("updateEvents").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut added = 0usize;
    for ev in &events {
        let work_id = s(ev, "workId");
        let episode_id = s(ev, "episodeId");
        let token = super::follow_catalog::normalize_follow_episode_id(work_id, &episode_id);
        if token.is_empty() || super::follow_catalog::parse_follow_episode_token(&token)["trusted"] != true {
            continue;
        }
        let key = format!("{scope}|{work_id}|{token}");
        if !known.contains_key(&key) {
            known.insert(key, now_ms);
            added += 1;
        }
    }
    json!({
        "scope": scope,
        "added": added,
        "knownEvents": Value::Object(known.into_iter().map(|(k, v)| (k, json!(v))).collect()),
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "decision" => scheduler_decision(q),
        "enableScope" => enable_scope_baseline(q),
        "disableScope" => disable_scope(q),
        "setQuietHours" => set_quiet_hours(q),
        "recordKnownEvents" => record_known_events_for_scope(q),
        _ => json!({ "error": "unknown follow_reminder_scheduler action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn secondary_window_and_running_never_schedule() {
        let r = handle(&json!({"action": "decision", "secondaryWindow": true, "enabled": true}));
        assert_eq!(r["run"], false);
        assert_eq!(r["reason"], "secondaryWindow");
        let r2 = handle(&json!({"action": "decision", "running": true, "enabled": true}));
        assert_eq!(r2["run"], false);
    }

    #[test]
    fn scope_switch_cancels_old_scope() {
        let r = handle(&json!({"action": "decision", "lastScope": "a", "scope": "b", "enabled": false}));
        assert_eq!(r["cancelScope"], "a");
        assert_eq!(r["run"], false);
    }

    #[test]
    fn network_stale_scope_drops_result() {
        let r = handle(&json!({
            "action": "decision", "scope": "b", "scopeBeforeNetwork": "a",
            "viewerId": "m1", "viewerBeforeNetwork": "m1", "enabled": true
        }));
        assert_eq!(r["run"], false);
        assert_eq!(r["reason"], "scopeChangedDuringNetwork");
        assert_eq!(r["cancelScope"], "b");
    }

    #[test]
    fn first_enable_records_baseline_without_delivery() {
        let r = handle(&json!({
            "action": "enableScope", "scope": "favorites", "nowMs": 1000,
            "updateEvents": [
                {"workId": "w1", "episodeId": "e1", "episodeToken": "S1E1", "trusted": true},
                {"workId": "w1", "episodeId": "e2", "episodeToken": "S1E2", "untrusted": true}
            ]
        }));
        assert_eq!(r["addedBaseline"], 1);
        assert_eq!(r["baselineInitialized"], true);
    }

    #[test]
    fn disable_scope_quiet_hours_and_trusted_event_recording() {
        assert_eq!(handle(&json!({"action": "disableScope", "scope": "favorites"}))["enabled"], false);
        let q = json!({"action": "setQuietHours", "scope": "favorites", "quietHours": {"start": 23, "end": 7}});
        assert_eq!(handle(&q)["quietHours"]["start"], 23);
        let r = handle(&json!({
            "action": "recordKnownEvents", "scope": "favorites", "nowMs": 5000,
            "updateEvents": [
                {"workId": "w1", "episodeId": "S1E1"},
                {"workId": "w1", "episodeId": "未知集"}
            ]
        }));
        assert_eq!(r["added"], 1);
        assert_eq!(r["knownEvents"]["favorites|w1|S1E1"], 5000);
    }
}
