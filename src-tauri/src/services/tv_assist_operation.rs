//! TV 助手待确认操作与回执状态机（对齐上游
//! `services/tv_assist/tv_assist_service_io.dart` 的审批/过期/回执/撤销口径）。
//!
//! 关键约束：
//! - 同一 `requestId` 只产生一份最终回执；手机重复提交返回同一份回执；
//! - 过期操作返回 `expired` + `expired`，上下文变化/会话结束返回 `invalidated`；
//! - 异步播放推送在 `accepted` 后可由播放器反馈更新为 `applied` / `rejected`，
//!   只更新当前会话已有回执，绝不新建回执或触碰待确认槽位；
//! - 回执不含字幕正文、Cookie、令牌或完整 IP，`onlyKeys` 可白名单裁剪。

use std::collections::BTreeMap;

use serde_json::{json, Value};

#[derive(Clone, Debug)]
pub struct PendingOperation {
    pub request_id: String,
    pub action: String,
    pub session_id: String,
    pub context: String,
    pub expires_at_ms: i64,
    pub retryable: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TvAssistOperationState {
    pub phase: String,
    pub session_id: String,
    pub member_id: String,
    pub context: String,
    pub context_version: i64,
    pub pending_request_id: String,
    pub pending_switch: bool,
    pub pending_operation: Option<PendingOperation>,
    pub receipts: BTreeMap<String, Value>,
    pub events: Vec<Value>,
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

impl TvAssistOperationState {
    pub fn new() -> Self {
        Self { phase: "off".into(), ..Default::default() }
    }

    fn event(&mut self, ty: &str, request_id: &str, action: &str, result: &str, reason: &str) {
        self.events.push(json!({
            "type": ty,
            "requestId": request_id,
            "action": action,
            "result": result,
            "reason": reason,
        }));
        if self.events.len() > 200 {
            self.events.remove(0);
        }
    }

    pub fn is_switch_request(&self, request_id: &str) -> bool {
        !self.pending_request_id.is_empty()
            && self.pending_request_id == request_id
            && self.pending_switch
    }

    pub fn notify_context_changed(&mut self, context: &str, member_id: &str, now_ms: i64) -> Value {
        let changed = self.context != context || self.member_id != member_id;
        if changed { self.context_version += 1; }
        self.context = context.to_string();
        self.member_id = member_id.to_string();
        if changed {
            self.invalidate_pending_operation("contextChanged", "", now_ms);
        }
        json!({ "changed": changed, "context": self.context, "memberId": self.member_id })
    }

    pub fn check_expiry(&mut self, now_ms: i64) -> bool {
        if self.phase == "off" || self.phase == "ended" { return false; }
        let expired = self.pending_operation.as_ref()
            .map(|op| now_ms >= op.expires_at_ms)
            .unwrap_or(false);
        if expired {
            self.approve_operation("", now_ms, false);
        }
        expired
    }

    pub fn submit_from_phone(&mut self, q: &Value, now_ms: i64) -> Value {
        let request_id = s(q, "requestId");
        if request_id.is_empty() {
            return json!({ "ok": false, "result": "rejected", "reason": "missingRequestId" });
        }
        if let Some(existing) = self.receipts.get(request_id) {
            return existing.clone();
        }
        if self.phase != "connected" {
            return json!({ "ok": false, "result": "rejected", "reason": "notConnected", "requestId": request_id });
        }
        let action = s(q, "action");
        let needs_confirm = b(q, "requiresConfirmation") || matches!(action, "play" | "open" | "switch");
        if needs_confirm {
            if self.pending_operation.is_some() {
                return json!({ "ok": false, "result": "rejected", "reason": "pendingOperation", "requestId": request_id });
            }
            let timeout_ms = i(q, "timeoutMs").max(1000);
            self.pending_operation = Some(PendingOperation {
                request_id: request_id.into(),
                action: action.into(),
                session_id: self.session_id.clone(),
                context: self.context.clone(),
                expires_at_ms: now_ms.saturating_add(timeout_ms),
                retryable: b(q, "retryable"),
            });
            let receipt = json!({
                "requestId": request_id,
                "action": action,
                "ok": false,
                "result": "pending",
                "reason": "none",
                "message": "等待电视确认",
            "contextVersion": self.context_version,
            });
            self.receipts.insert(request_id.into(), receipt.clone());
            return receipt;
        }
        self.finalize_operation(request_id, action, true, "applied", "none", "", false, json!({}))
    }

    fn finalize_operation(
        &mut self,
        request_id: &str,
        action: &str,
        ok: bool,
        result: &str,
        reason: &str,
        message: &str,
        retryable: bool,
        payload: Value,
    ) -> Value {
        let receipt = json!({
            "requestId": request_id,
            "action": action,
            "ok": ok,
            "result": result,
            "reason": reason,
            "message": message,
            "retryable": retryable,
            "payload": payload,
        });
        self.receipts.insert(request_id.to_string(), receipt.clone());
        self.pending_operation = None;
        self.event("operation", request_id, action, result, reason);
        receipt
    }

    pub fn approve_operation(&mut self, request_id: &str, now_ms: i64, session_alive: bool) -> Value {
        let Some(op) = self.pending_operation.clone() else {
            return json!({ "ok": false, "result": "rejected", "reason": "noPendingOperation" });
        };
        if !request_id.is_empty() && op.request_id != request_id {
            return json!({ "ok": false, "result": "rejected", "reason": "requestIdMismatch" });
        }
        let expired = now_ms >= op.expires_at_ms;
        let context_valid = op.session_id == self.session_id && op.context == self.context;
        if expired {
            return self.finalize_operation(&op.request_id, &op.action, false, "expired", "expired", "等待电视确认已超时，操作已失效", false, json!({}));
        }
        if !session_alive || !context_valid {
            return self.finalize_operation(&op.request_id, &op.action, false, "invalidated", "unauthorized", "连接已结束或上下文已变化，操作已失效", false, json!({}));
        }
        self.finalize_operation(&op.request_id, &op.action, true, "accepted", "none", "", false, json!({}))
    }

    pub fn reject_operation(&mut self, request_id: &str, message: &str) -> Value {
        let Some(op) = self.pending_operation.clone() else {
            return json!({ "ok": false, "result": "rejected", "reason": "noPendingOperation" });
        };
        if op.request_id != request_id {
            return json!({ "ok": false, "result": "rejected", "reason": "requestIdMismatch" });
        }
        self.finalize_operation(
            &op.request_id,
            &op.action,
            false,
            "rejected",
            "unauthorized",
            if message.is_empty() { "电视已拒绝该操作" } else { message },
            false,
            json!({}),
        )
    }

    pub fn invalidate_pending_operation(&mut self, reason: &str, message: &str, _now_ms: i64) -> bool {
        if self.phase == "off" {
            return false;
        }
        let Some(op) = self.pending_operation.clone() else {
            return false;
        };
        self.finalize_operation(
            &op.request_id,
            &op.action,
            false,
            "invalidated",
            "expired",
            if message.is_empty() { "上下文已变化，待确认操作已失效" } else { message },
            false,
            json!({ "reason": reason }),
        );
        true
    }

    pub fn operation_receipt(&self, request_id: &str) -> Value {
        self.receipts.get(request_id).cloned().unwrap_or(Value::Null)
    }

    pub fn update_operation_receipt(&mut self, q: &Value) -> bool {
        let request_id = s(q, "requestId");
        if self.phase == "off" || self.phase == "ended" {
            return false;
        }
        let Some(existing) = self.receipts.get(request_id).cloned() else {
            return false;
        };
        let result = s(q, "result");
        if !matches!(result, "applied" | "rejected") {
            return false;
        }
        let ok = result == "applied";
        let reason = s(q, "reason");
        let message = s(q, "message");
        let mut updated = existing;
        let receipt_version = updated.get("contextVersion").and_then(Value::as_i64).unwrap_or(0);
        if receipt_version != self.context_version { return false; }
        let action = updated.get("action").and_then(Value::as_str).unwrap_or("").to_string();
        if let Some(obj) = updated.as_object_mut() {
            obj.insert("ok".into(), json!(ok));
            obj.insert("result".into(), json!(result));
            obj.insert("reason".into(), json!(reason));
            obj.insert("message".into(), json!(message));
            obj.insert("retryable".into(), json!(b(q, "retryable")));
            obj.insert("payload".into(), q.get("payload").cloned().unwrap_or(json!({})));
            obj.insert("contextVersion".into(), json!(self.context_version));
        }
        self.receipts.insert(request_id.to_string(), updated);
        self.event("operation", &request_id, &action, result, &reason);
        true
    }

    pub fn command_params(&self, allowed: &[&str]) -> Value {
        only_keys(&json!({
            "phase": self.phase,
            "sessionId": self.session_id,
            "memberId": self.member_id,
            "context": self.context,
            "pendingRequestId": self.pending_request_id,
            "pendingSwitch": self.pending_switch,
        }), allowed)
    }
}

pub fn only_keys(src: &Value, allowed: &[&str]) -> Value {
    let mut out = serde_json::Map::new();
    if let Some(obj) = src.as_object() {
        for k in allowed {
            if let Some(v) = obj.get(*k) {
                out.insert((*k).to_string(), v.clone());
            }
        }
    }
    Value::Object(out)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = TvAssistOperationState::new();
    if let Some(init) = q.get("state").and_then(Value::as_object) {
        st.phase = s(&Value::Object(init.clone()), "phase").to_string();
        st.session_id = s(&Value::Object(init.clone()), "sessionId").to_string();
        st.member_id = s(&Value::Object(init.clone()), "memberId").to_string();
        st.context = s(&Value::Object(init.clone()), "context").to_string();
    }
    let now_ms = i(q, "nowMs");
    match action {
        "submitFromPhone" => st.submit_from_phone(q, now_ms),
        "approveOperation" => st.approve_operation(s(q, "requestId"), now_ms, b(q, "sessionAlive")),
        "rejectOperation" => st.reject_operation(s(q, "requestId"), s(q, "message")),
        "invalidatePendingOperation" => json!({
            "invalidated": st.invalidate_pending_operation(s(q, "reason"), s(q, "message"), now_ms)
        }),
        "checkExpiry" => json!({ "expired": st.check_expiry(now_ms) }),
        "operationReceipt" => st.operation_receipt(s(q, "requestId")),
        "updateOperationReceipt" => json!({ "updated": st.update_operation_receipt(q) }),
        "notifyContextChanged" => st.notify_context_changed(s(q, "context"), s(q, "memberId"), now_ms),
        "isSwitchRequest" => json!({ "switch": st.is_switch_request(s(q, "requestId")) }),
        "onlyKeys" => {
            let allowed: Vec<&str> = q.get("allowed").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            only_keys(q.get("payload").unwrap_or(&json!({})), &allowed)
        }
        "commandParams" => {
            let allowed: Vec<&str> = q.get("allowed").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_else(|| vec!["phase", "sessionId", "memberId", "context"]);
            st.command_params(&allowed)
        }
        _ => json!({ "error": "unknown tv_assist_operation action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connected() -> TvAssistOperationState {
        TvAssistOperationState {
            phase: "connected".into(),
            session_id: "s1".into(),
            member_id: "m1".into(),
            context: "home".into(),
            ..Default::default()
        }
    }

    #[test]
    fn pending_expires_and_receipt_is_stable() {
        let mut st = connected();
        let p = st.submit_from_phone(&json!({"requestId":"r1","action":"play","requiresConfirmation":true,"timeoutMs":5000}), 1000);
        assert_eq!(p["result"], "pending");
        assert_eq!(st.approve_operation("r1", 7000, true)["result"], "expired");
        assert_eq!(st.operation_receipt("r1")["result"], "expired");
        assert_eq!(st.submit_from_phone(&json!({"requestId":"r1","action":"play"}), 8000)["result"], "expired");
    }

    #[test]
    fn accepted_receipt_can_be_updated_only_in_session() {
        let mut st = connected();
        st.submit_from_phone(&json!({"requestId":"r2","action":"play","requiresConfirmation":true}), 1000);
        assert_eq!(st.approve_operation("r2", 1500, true)["result"], "accepted");
        assert!(st.update_operation_receipt(&json!({"requestId":"r2","result":"applied"})));
        assert_eq!(st.operation_receipt("r2")["result"], "applied");
        assert!(!st.update_operation_receipt(&json!({"requestId":"unknown","result":"applied"})));
        st.notify_context_changed("away", "m1", 200);
        assert!(!st.update_operation_receipt(&json!({"requestId":"r2","result":"rejected"})));
    }
}
