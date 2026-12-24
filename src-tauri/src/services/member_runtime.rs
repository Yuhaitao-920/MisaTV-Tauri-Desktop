//! 对齐上游 `services/viewer/member_runtime.dart`：成员注册表、个人写队列与确认去重。
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub const DEFAULT_MEMBER_ID: &str = "viewer-default";
pub const MEMBERS_KEY: &str = "viewer/members.json";
pub const RUNTIME_KEY: &str = "viewer/runtime.json";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 成员注册表解析失败绝不静默当空表覆盖，标记 loadFailed 暂停写入。
pub fn bootstrap_members(raw: Option<&str>, raw_runtime: Option<&str>) -> Value {
    let mut members = Vec::new();
    let mut load_failed = false;
    let mut failure_reason = String::new();
    match raw {
        None => {
            members.push(json!({ "id": DEFAULT_MEMBER_ID, "displayName": "默认成员", "kind": "standard" }));
        }
        Some(text) if text.trim().is_empty() => {
            members.push(json!({ "id": DEFAULT_MEMBER_ID, "displayName": "默认成员", "kind": "standard" }));
        }
        Some(text) => match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(map)) => {
                let list = map.get("members").and_then(Value::as_array).cloned().unwrap_or_default();
                let mut seen = BTreeSet::new();
                for m in list {
                    let id = s(&m, "id");
                    let name = s(&m, "displayName");
                    if id.is_empty() || name.is_empty() || !seen.insert(id.to_string()) {
                        load_failed = true;
                        failure_reason = "成员表身份缺失或重复".into();
                        break;
                    }
                    members.push(json!({
                        "id": id,
                        "displayName": name,
                        "kind": if s(&m, "kind") == "child" { "child" } else { "standard" },
                    }));
                }
                if !members.iter().any(|m| s(m, "id") == DEFAULT_MEMBER_ID) {
                    load_failed = true;
                    failure_reason = "成员表缺少默认成员".into();
                }
            }
            _ => {
                load_failed = true;
                failure_reason = "成员表 JSON 损坏".into();
            }
        },
    }
    let mut active_id = DEFAULT_MEMBER_ID.to_string();
    if !load_failed {
        if let Some(text) = raw_runtime {
            if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(text) {
                let runtime_val = Value::Object(map);
                let candidate = s(&runtime_val, "activeId").to_string();
                if members.iter().any(|m| s(m, "id") == candidate) {
                    active_id = candidate;
                }
            }
        }
    }
    json!({
        "members": members,
        "activeId": active_id,
        "loadFailed": load_failed,
        "loadFailureReason": failure_reason,
        "writesPaused": load_failed,
        "viewerScope": if active_id == DEFAULT_MEMBER_ID { Value::Null } else { json!(active_id) },
    })
}

pub fn pending_write_from_json(raw: &Value) -> Option<Value> {
    let event_id = s(raw, "eventId");
    let target = s(raw, "target");
    if event_id.is_empty() || target.is_empty() {
        return None;
    }
    Some(json!({
        "eventId": event_id,
        "target": target,
        "seq": i(raw, "seq"),
        "viewerId": if s(raw, "viewerId").is_empty() { DEFAULT_MEMBER_ID } else { s(raw, "viewerId") },
        "payload": raw.get("payload").cloned().unwrap_or(Value::Null),
    }))
}

/// 个人写队列：loadFailed 时拒绝入队，重复 eventId 幂等跳过，单调序号。
pub fn enqueue_personal_write(
    state: &Value,
    write: &Value,
) -> Value {
    let Some(item) = pending_write_from_json(write) else {
        return json!({ "accepted": false, "reason": "invalidWrite", "state": state });
    };
    if b(state, "loadFailed") {
        return json!({ "accepted": false, "reason": "loadFailed", "state": state });
    }
    let mut out = state.clone();
    let already = out["personalQueue"].as_array()
        .map(|q| q.iter().any(|x| s(x, "eventId") == s(&item, "eventId")))
        .unwrap_or(false);
    if already {
        return json!({ "accepted": false, "reason": "duplicate", "state": out });
    }
    let seq = i(&out, "personalSeq") + 1;
    let mut item = item;
    item["seq"] = json!(seq);
    out["personalSeq"] = json!(seq);
    out["personalQueue"].as_array_mut().map(|q| q.push(item));
    json!({ "accepted": true, "reason": "queued", "state": out })
}

/// 确认回执：主窗口已确认的事件/个人 ID 不再重放。
pub fn apply_ack(state: &Value, event_id: &str, personal_id: &str) -> Value {
    let mut out = state.clone();
    if !event_id.is_empty() {
        let has = out["ackedEventIds"].as_array()
            .map(|a| a.iter().any(|v| v.as_str() == Some(event_id)))
            .unwrap_or(false);
        if !has {
            out["ackedEventIds"].as_array_mut().map(|a| a.push(json!(event_id)));
        }
    }
    if !personal_id.is_empty() {
        let has = out["ackedPersonalIds"].as_array()
            .map(|a| a.iter().any(|v| v.as_str() == Some(personal_id)))
            .unwrap_or(false);
        if !has {
            out["ackedPersonalIds"].as_array_mut().map(|a| a.push(json!(personal_id)));
        }
    }
    if let Some(queue) = out["personalQueue"].as_array_mut() {
        queue.retain(|q| s(q, "eventId") != personal_id && s(q, "eventId") != event_id);
    }
    out
}

pub fn is_acked(state: &Value, event_id: &str) -> bool {
    state["ackedEventIds"].as_array().map(|a| a.iter().any(|v| v.as_str() == Some(event_id))).unwrap_or(false)
        || state["ackedPersonalIds"].as_array().map(|a| a.iter().any(|v| v.as_str() == Some(event_id))).unwrap_or(false)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let state = q.get("state").cloned().unwrap_or_else(|| bootstrap_members(None, None));
    match action {
        "bootstrap" => bootstrap_members(
            q.get("membersRaw").and_then(Value::as_str),
            q.get("runtimeRaw").and_then(Value::as_str),
        ),
        "enqueue" => enqueue_personal_write(&state, q.get("write").unwrap_or(&Value::Null)),
        "ack" => apply_ack(&state, s(q, "eventId"), s(q, "personalId")),
        "isAcked" => json!({ "acked": is_acked(&state, s(q, "eventId")) }),
        _ => json!({ "error": "unknown member_runtime action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_default_and_corrupt() {
        let ok = bootstrap_members(None, None);
        assert_eq!(ok["activeId"], DEFAULT_MEMBER_ID);
        assert_eq!(ok["viewerScope"], Value::Null);
        let corrupt = bootstrap_members(Some("{bad"), None);
        assert_eq!(corrupt["loadFailed"], true);
        assert_eq!(corrupt["writesPaused"], true);
        let missing_default = bootstrap_members(Some(r#"{"members":[{"id":"m1","displayName":"A"}]}"#), None);
        assert_eq!(missing_default["loadFailed"], true);
    }

    #[test]
    fn personal_queue_dedupe_and_ack() {
        let mut st = bootstrap_members(None, None);
        st["personalQueue"] = json!([]);
        st["ackedEventIds"] = json!([]);
        st["ackedPersonalIds"] = json!([]);
        let w = json!({ "eventId": "e1", "target": "history", "payload": { "pos": 100 } });
        let a = enqueue_personal_write(&st, &w);
        assert_eq!(a["accepted"], true);
        let b = enqueue_personal_write(&a["state"], &w);
        assert_eq!(b["accepted"], false);
        assert_eq!(b["reason"], "duplicate");
        let c = apply_ack(&b["state"], "e1", "");
        assert_eq!(c["personalQueue"].as_array().unwrap().len(), 0);
        assert!(is_acked(&c, "e1"));
    }

    #[test]
    fn paused_writes_rejected() {
        let st = bootstrap_members(Some("not-json"), None);
        let r = enqueue_personal_write(&st, &json!({ "eventId": "e1", "target": "history" }));
        assert_eq!(r["reason"], "loadFailed");
    }
}
