//! TV 助手播放推送起播回报状态机（对齐上游 `services/playback/tv_assist_action_router.dart`）。
//!
//! - 手机提交后服务回 `pending`（`pushStatus = received`）；
//! - 电视本机确认并交给播放器打开时回执只到 `accepted`（`pushStatus = opening`），不报已起播；
//! - 播放器真正起播时 `reportPushStarted` → 回执 `applied`（`started = true`）；
//! - 打开/起播失败时 `reportPushFailed` → 回执 `rejected`（`pushStatus = failed`，带脱敏 failureCode）；
//! - `requestId` 为空时作用于最近一次等待起播的推送；同一 requestId 重复登记复用同一等待。

use serde_json::{json, Value};

pub const PUSH_RECEIVED: &str = "received";
pub const PUSH_OPENING: &str = "opening";
pub const PUSH_STARTED: &str = "started";
pub const PUSH_FAILED: &str = "failed";

pub const RESULT_PENDING: &str = "pending";
pub const RESULT_ACCEPTED: &str = "accepted";
pub const RESULT_APPLIED: &str = "applied";
pub const RESULT_REJECTED: &str = "rejected";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn array(q: &Value, key: &str) -> Vec<Value> {
    q.get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn resolve_wait<'a>(waits: &'a [Value], active: &str, explicit: &str) -> Option<&'a Value> {
    let explicit = explicit.trim();
    if !explicit.is_empty() {
        return waits.iter().find(|w| s(w, "requestId") == explicit);
    }
    if !active.is_empty() {
        if let Some(w) = waits.iter().find(|w| s(w, "requestId") == active) {
            return Some(w);
        }
    }
    waits.last()
}

fn default_signal() -> Value {
    json!({ "started": false, "failureCode": "", "message": "" })
}

/// 把 pushStatus 映射为手机端可见回执。
pub fn receipt_for_push_status(status: &str, failure_code: &str) -> Value {
    let (result, ok, started) = match status {
        PUSH_STARTED => (RESULT_APPLIED, true, true),
        PUSH_FAILED => (RESULT_REJECTED, false, false),
        PUSH_OPENING => (RESULT_ACCEPTED, true, false),
        _ => (RESULT_PENDING, true, false),
    };
    json!({
        "result": result,
        "ok": ok,
        "started": started,
        "pushStatus": status,
        "failureCode": if status == PUSH_FAILED { failure_code } else { "" },
    })
}

/// 纯函数推进等待队列，返回 `{ ok, waits, activeRequestId, signal, receipt }`。
pub fn advance(q: &Value) -> Value {
    let action = s(q, "action");
    let mut waits = array(q, "waits");
    let mut active = s(q, "activeRequestId").to_string();
    let request_id = s(q, "requestId").trim().to_string();
    let mut receipt = Value::Null;

    match action {
        "beginPushWait" => {
            if request_id.is_empty() {
                return json!({
                    "ok": false,
                    "waits": waits,
                    "activeRequestId": active,
                    "signal": { "started": false, "failureCode": "invalidRequest", "message": "" },
                    "receipt": receipt_for_push_status(PUSH_FAILED, "invalidRequest"),
                });
            }
            let exists = waits.iter().any(|w| s(w, "requestId") == request_id);
            if !exists {
                waits.push(json!({ "requestId": request_id, "status": PUSH_RECEIVED, "failureCode": "" }));
            }
            active = request_id;
            receipt = receipt_for_push_status(PUSH_RECEIVED, "");
        }
        "acceptPush" => {
            if let Some(pos) = waits.iter().position(|w| s(w, "requestId") == request_id) {
                waits[pos]["status"] = json!(PUSH_OPENING);
                receipt = receipt_for_push_status(PUSH_OPENING, "");
            }
        }
        "endPushWait" => {
            waits.retain(|w| s(w, "requestId") != request_id);
            if active == request_id {
                active = waits.last().map(|w| s(w, "requestId").to_string()).unwrap_or_default();
            }
            receipt = receipt_for_push_status(PUSH_OPENING, "");
        }
        "reportPushStarted" => {
            let hit = resolve_wait(&waits, &active, &request_id)
                .and_then(|w| w.get("requestId"))
                .and_then(Value::as_str)
                .map(str::to_string);
            if let Some(key) = hit {
                if let Some(pos) = waits.iter().position(|w| s(w, "requestId") == key) {
                    waits[pos]["status"] = json!(PUSH_STARTED);
                    receipt = receipt_for_push_status(PUSH_STARTED, "");
                }
            } else {
                return json!({
                    "ok": false,
                    "waits": waits,
                    "activeRequestId": active,
                    "signal": default_signal(),
                    "receipt": Value::Null,
                });
            }
        }
        "reportPushFailed" => {
            let code = if s(q, "code").is_empty() { "playerFailed" } else { s(q, "code") };
            let hit = resolve_wait(&waits, &active, &request_id)
                .and_then(|w| w.get("requestId"))
                .and_then(Value::as_str)
                .map(str::to_string);
            if let Some(key) = hit {
                if let Some(pos) = waits.iter().position(|w| s(w, "requestId") == key) {
                    waits[pos]["status"] = json!(PUSH_FAILED);
                    waits[pos]["failureCode"] = json!(code);
                    receipt = receipt_for_push_status(PUSH_FAILED, code);
                }
            } else {
                return json!({
                    "ok": false,
                    "waits": waits,
                    "activeRequestId": active,
                    "signal": default_signal(),
                    "receipt": Value::Null,
                });
            }
        }
        _ => {
            return json!({ "ok": false, "error": "unknown action", "waits": waits, "activeRequestId": active });
        }
    }
    let final_signal = if receipt.get("result").and_then(Value::as_str) == Some(RESULT_APPLIED) {
        json!({ "started": true, "failureCode": "", "message": "" })
    } else if receipt.get("result").and_then(Value::as_str) == Some(RESULT_REJECTED) {
        json!({
            "started": false,
            "failureCode": receipt.get("failureCode").and_then(Value::as_str).unwrap_or(""),
            "message": s(q, "message"),
        })
    } else {
        default_signal()
    };
    json!({
        "ok": true,
        "waits": waits,
        "activeRequestId": active,
        "signal": final_signal,
        "receipt": receipt,
    })
}

pub fn handle(q: &Value) -> Value {
    advance(q)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn begin_accept_start_lifecycle() {
        let state = advance(&json!({ "action": "beginPushWait", "requestId": "r1" }));
        assert_eq!(state["ok"], true);
        assert_eq!(state["receipt"]["pushStatus"], PUSH_RECEIVED);
        assert_eq!(state["receipt"]["result"], RESULT_PENDING);
        let accepted = advance(&json!({
            "action": "acceptPush", "requestId": "r1", "waits": state["waits"], "activeRequestId": "r1"
        }));
        assert_eq!(accepted["receipt"]["result"], RESULT_ACCEPTED);
        assert_eq!(accepted["receipt"]["started"], false);
        let started = advance(&json!({
            "action": "reportPushStarted", "waits": accepted["waits"], "activeRequestId": "r1"
        }));
        assert_eq!(started["receipt"]["result"], RESULT_APPLIED);
        assert_eq!(started["signal"]["started"], true);
    }

    #[test]
    fn duplicate_begin_reuses_wait_and_failed_uses_active() {
        let state = advance(&json!({ "action": "beginPushWait", "requestId": "r1" }));
        let dup = advance(&json!({
            "action": "beginPushWait", "requestId": "r1", "waits": state["waits"], "activeRequestId": "r1"
        }));
        assert_eq!(dup["waits"].as_array().unwrap().len(), 1);
        let failed = advance(&json!({
            "action": "reportPushFailed", "code": "openFailed",
            "waits": dup["waits"], "activeRequestId": "r1"
        }));
        assert_eq!(failed["receipt"]["result"], RESULT_REJECTED);
        assert_eq!(failed["receipt"]["failureCode"], "openFailed");
    }

    #[test]
    fn empty_request_id_rejects_begin_and_end_resets_active() {
        let empty = advance(&json!({ "action": "beginPushWait", "requestId": "" }));
        assert_eq!(empty["ok"], false);
        assert_eq!(empty["signal"]["failureCode"], "invalidRequest");
        let state = advance(&json!({ "action": "beginPushWait", "requestId": "r2" }));
        let ended = advance(&json!({
            "action": "endPushWait", "requestId": "r2",
            "waits": state["waits"], "activeRequestId": "r2"
        }));
        assert_eq!(ended["activeRequestId"], "");
        assert_eq!(ended["waits"].as_array().unwrap().len(), 0);
    }
}
