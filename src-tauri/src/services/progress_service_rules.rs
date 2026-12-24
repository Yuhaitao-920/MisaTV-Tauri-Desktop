//! 观看进度待处理队列重放与脱敏隔离（对齐上游 `services/viewer/progress_service.dart`）。
//!
//! - 主窗口不可用时绝不重放；
//! - `acknowledge=false` 模拟「已应用但未确认即崩溃」，队列保留，重启再次重放；
//! - 损坏/永久无效项进入脱敏隔离区，只留 sha256 前 16 位引用与字段数，不复制原始值；
//! - 冲突缺号重试有界，超过上限进入隔离区，不阻塞其他会话。

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const DEFAULT_MAX_CONFLICT_RETRIES: i64 = 3;

/// 上游 `hashOf`：非空字符串取 sha256 前 16 位；空串返回空串。
pub fn hash_of(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let digest = Sha256::digest(value.as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// 上游 `_sanitizedQuarantine`：只保留脱敏引用，绝不原样拷贝 id / sessionId / 请求头。
pub fn sanitized_quarantine(raw: &Value, reason: &str) -> Value {
    let id = raw.get("id").and_then(Value::as_str).unwrap_or("");
    let sid = raw.get("sessionId").and_then(Value::as_str).unwrap_or("");
    let field_count = raw.as_object().map(|o| o.len()).unwrap_or(0);
    json!({
        "quarantined": true,
        "reason": reason,
        "idRef": hash_of(id),
        "sessionRef": hash_of(sid),
        "fieldCount": field_count,
    })
}

/// 上游 `retryOrExhaust`：有界重试；耗尽时返回 false 并写入脱敏隔离区。
pub fn retry_or_exhaust(
    retry_attempts: &mut BTreeMap<String, i64>,
    quarantined: &mut Vec<Value>,
    raw: &Value,
    idempotency_id: &str,
    reason: &str,
    max_retries: i64,
) -> bool {
    let attempts = retry_attempts.get(idempotency_id).copied().unwrap_or(0) + 1;
    if attempts < max_retries.max(1) {
        retry_attempts.insert(idempotency_id.to_string(), attempts);
        return true;
    }
    retry_attempts.remove(idempotency_id);
    quarantined.push(sanitized_quarantine(raw, reason));
    false
}

/// 上游 `replayPendingQueue` 的纯决策口径。
///
/// 输入：`pendingQueue`, `retryAttempts`, `quarantined`, `bindings`（按 sessionId 索引的最小绑定），
/// `mainWindowAvailable`, `acknowledge`, `maxConflictRetries`。
pub fn replay_pending_queue(q: &Value) -> Value {
    let pending: Vec<Value> = q.get("pendingQueue").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut retry_attempts: BTreeMap<String, i64> = q
        .get("retryAttempts")
        .and_then(Value::as_object)
        .map(|m| m.iter().filter_map(|(k, v)| v.as_i64().map(|n| (k.clone(), n))).collect())
        .unwrap_or_default();
    let mut quarantined: Vec<Value> = q.get("quarantined").and_then(Value::as_array).cloned().unwrap_or_default();
    let max_retries = q.get("maxConflictRetries").and_then(Value::as_i64).unwrap_or(DEFAULT_MAX_CONFLICT_RETRIES);
    let main_available = q.get("mainWindowAvailable").and_then(Value::as_bool).unwrap_or(true);
    let acknowledge = q.get("acknowledge").and_then(Value::as_bool).unwrap_or(true);
    let bindings = q.get("bindings").and_then(Value::as_object).cloned().unwrap_or_default();

    if !main_available {
        return json!({
            "ran": false, "accepted": 0, "ignored": 0, "conflicts": 0, "quarantined": 0,
            "decisions": [], "pendingAfter": pending.len(),
            "retryAttempts": Value::Object(retry_attempts.into_iter().map(|(k, v)| (k, json!(v))).collect()),
            "quarantinedItems": quarantined,
        });
    }

    let mut decisions: Vec<Value> = Vec::new();
    let mut pending_after: Vec<Value> = Vec::new();
    let mut accepted = 0usize;
    let mut ignored = 0usize;
    let mut conflicts = 0usize;
    let mut quarantine_added = 0usize;

    for raw in pending {
        let idempotency = raw.get("idempotencyId").and_then(Value::as_str).unwrap_or("").to_string();
        let session_id = raw.get("sessionId").and_then(Value::as_str).unwrap_or("").to_string();
        let Some(bound) = bindings.get(&session_id) else {
            conflicts += 1;
            decisions.push(json!({
                "idempotencyId": idempotency, "sessionId": session_id,
                "outcome": "conflict", "reason": "unknownSession",
            }));
            if retry_or_exhaust(&mut retry_attempts, &mut quarantined, &raw, &idempotency, "unknownSession", max_retries) {
                if !acknowledge { pending_after.push(raw); }
            } else {
                quarantine_added += 1;
            }
            continue;
        };
        let fields = ["viewerId", "target", "clearEpoch", "recordGeneration"];
        let mismatch = fields.iter().any(|k| raw.get(k) != bound.get(k));
        if mismatch {
            conflicts += 1;
            quarantined.push(sanitized_quarantine(&raw, "eventBindingMismatch"));
            quarantine_added += 1;
            decisions.push(json!({
                "idempotencyId": idempotency, "sessionId": session_id,
                "outcome": "conflict", "reason": "sessionBindingMismatch",
            }));
            continue;
        }
        if bound.get("isEphemeral").and_then(Value::as_bool).unwrap_or(false) {
            ignored += 1;
            decisions.push(json!({
                "idempotencyId": idempotency, "sessionId": session_id,
                "outcome": "ignored", "reason": "ephemeralSession",
            }));
            continue;
        }
        accepted += 1;
        decisions.push(json!({
            "idempotencyId": idempotency, "sessionId": session_id,
            "outcome": "accepted", "reason": "applied",
        }));
        if !acknowledge {
            pending_after.push(raw);
        }
    }
    json!({
        "ran": true,
        "accepted": accepted,
        "ignored": ignored,
        "conflicts": conflicts,
        "quarantined": quarantine_added,
        "decisions": decisions,
        "pendingAfter": pending_after.len(),
        "pendingItems": pending_after,
        "retryAttempts": Value::Object(retry_attempts.into_iter().map(|(k, v)| (k, json!(v))).collect()),
        "quarantinedItems": quarantined,
    })
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("replay") {
        "hashOf" => json!({ "hash": hash_of(q.get("value").and_then(Value::as_str).unwrap_or("")) }),
        "sanitizedQuarantine" => json!({
            "entry": sanitized_quarantine(q.get("raw").unwrap_or(&Value::Null), q.get("reason").and_then(Value::as_str).unwrap_or("invalidPayload")),
        }),
        _ => replay_pending_queue(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_quarantine_never_leak_secrets() {
        assert_eq!(hash_of("").len(), 0);
        assert_eq!(hash_of("abc").len(), 16);
        let q = sanitized_quarantine(&json!({"id": "secret-id", "sessionId": "secret-sid", "headers": {"Cookie": "a=b"}}), "invalidPayload");
        assert_eq!(q["reason"], "invalidPayload");
        assert_eq!(q["fieldCount"], 3);
        assert!(!q.to_string().contains("secret-id"));
        assert!(!q.to_string().contains("Cookie"));
    }

    #[test]
    fn replay_preserves_queue_without_ack_and_bounds_retries() {
        let q = json!({
            "mainWindowAvailable": false,
            "pendingQueue": [{"idempotencyId": "e1", "sessionId": "s1"}]
        });
        assert_eq!(replay_pending_queue(&q)["ran"], false);
        assert_eq!(replay_pending_queue(&q)["pendingAfter"], 1);

        let mut attempts = BTreeMap::new();
        let mut quarantine = Vec::new();
        assert!(retry_or_exhaust(&mut attempts, &mut quarantine, &json!({"id": "x"}), "e1", "unknownSession", 2));
        assert!(!retry_or_exhaust(&mut attempts, &mut quarantine, &json!({"id": "x"}), "e1", "unknownSession", 2));
        assert_eq!(quarantine.len(), 1);

        let replay = json!({
            "mainWindowAvailable": true, "acknowledge": false,
            "bindings": { "s1": {"viewerId": "m1", "target": "w1", "clearEpoch": 0, "recordGeneration": 1, "isEphemeral": false} },
            "pendingQueue": [{
                "idempotencyId": "e2", "sessionId": "s1", "viewerId": "m1",
                "target": "w1", "clearEpoch": 0, "recordGeneration": 1, "positionMs": 1000
            }]
        });
        let r = replay_pending_queue(&replay);
        assert_eq!(r["accepted"], 1);
        assert_eq!(r["pendingAfter"], 1);
    }
}
