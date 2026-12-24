//! 手机遥控动作路由与推送起播回报（对齐上游
//! `services/playback/tv_assist_action_router.dart`）。
//!
//! 关键约束：
//! - 手机只提交候选；按注册顺序从后往前匹配（顶层播放器优先），未命中返回 unavailable；
//! - 字幕候选与当前播放器媒体上下文绑定，本机确认后再次核对，避免应用到已切换的剧集；
//! - 推送回执四态：received → opening(accepted) → started(applied) / failed(rejected)；
//!   `reportPushStarted` / `reportPushFailed` 不传 requestId 时作用于最近一次等待起播的推送；
//! - 失败信号只含脱敏 failureCode，不含地址或标题。

use std::collections::BTreeMap;

use serde_json::{json, Value};

pub const PUSH_RECEIVED: &str = "received";
pub const PUSH_OPENING: &str = "opening";
pub const PUSH_STARTED: &str = "started";
pub const PUSH_FAILED: &str = "failed";

#[derive(Clone, Debug, Default)]
pub struct PushWait {
    pub request_id: String,
    pub context_id: String,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct ActionRouter {
    pub targets: Vec<Value>,
    pub media_targets: Vec<Value>,
    pub push_waits: BTreeMap<String, PushWait>,
    pub active_push_request_id: String,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

impl ActionRouter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, target: Value) {
        let id = s(&target, "id");
        self.targets.retain(|t| s(t, "id") != id || id.is_empty());
        self.targets.push(target);
    }

    pub fn unregister(&mut self, id: &str) -> bool {
        let before = self.targets.len();
        self.targets.retain(|t| s(t, "id") != id);
        before != self.targets.len()
    }

    pub fn register_media(&mut self, target: Value) {
        let id = s(&target, "id");
        self.media_targets.retain(|t| s(t, "id") != id || id.is_empty());
        self.media_targets.push(target);
    }

    pub fn unregister_media(&mut self, id: &str) -> bool {
        let before = self.media_targets.len();
        self.media_targets.retain(|t| s(t, "id") != id);
        before != self.media_targets.len()
    }

    pub fn media_target(&self) -> Option<&Value> {
        self.media_targets.last()
    }

    pub fn can_handle(&self, action: &str) -> bool {
        self.targets.iter().rev().any(|t| {
            t.get("actions").and_then(Value::as_array)
                .map(|a| a.iter().any(|x| x.as_str() == Some(action)))
                .unwrap_or(false)
        })
    }

    pub fn dispatch(&self, action: &str, q: &Value) -> Value {
        for target in self.targets.iter().rev() {
            let supported = target.get("actions").and_then(Value::as_array)
                .map(|a| a.iter().any(|x| x.as_str() == Some(action)))
                .unwrap_or(false);
            if supported {
                return json!({
                    "handled": true,
                    "targetId": s(target, "id"),
                    "action": action,
                    "payload": q.get("payload").cloned().unwrap_or(Value::Null),
                });
            }
        }
        json!({ "handled": false, "reason": "unavailable", "action": action })
    }

    pub fn assist_apply_subtitle(&self, q: &Value) -> Value {
        let context_id = s(q, "contextId");
        let Some(media) = self.media_target() else {
            return json!({ "ok": false, "reason": "noMediaTarget" });
        };
        if !b(media, "assistCanAcceptSubtitle") {
            return json!({ "ok": false, "reason": "subtitleUnsupported" });
        }
        if s(media, "assistMediaContextId") != context_id {
            return json!({ "ok": false, "reason": "contextChanged" });
        }
        let name = s(q, "name");
        let content = s(q, "content");
        if name.is_empty() || content.is_empty() {
            return json!({ "ok": false, "reason": "emptySubtitle" });
        }
        json!({
            "ok": true,
            "targetId": s(media, "id"),
            "name": name,
            "bytes": content.len(),
        })
    }

    pub fn begin_push_wait(&mut self, request_id: &str, context_id: &str) -> Value {
        if request_id.is_empty() { return json!({ "ok": false, "reason": "missingRequestId" }); }
        self.active_push_request_id = request_id.to_string();
        self.push_waits.insert(request_id.to_string(), PushWait {
            request_id: request_id.to_string(),
            context_id: context_id.to_string(),
            status: PUSH_OPENING.into(),
        });
        json!({ "requestId": request_id, "pushStatus": PUSH_OPENING, "result": "accepted" })
    }

    pub fn end_push_wait(&mut self, request_id: &str) -> bool {
        if self.active_push_request_id == request_id {
            self.active_push_request_id.clear();
        }
        self.push_waits.remove(request_id).is_some()
    }

    pub fn report_push_started(&mut self, request_id: &str) -> Value {
        let id = if request_id.is_empty() { self.active_push_request_id.clone() } else { request_id.to_string() };
        if let Some(wait) = self.push_waits.get_mut(&id) {
            wait.status = PUSH_STARTED.into();
            self.active_push_request_id.clear();
            json!({ "requestId": id, "pushStatus": PUSH_STARTED, "result": "applied", "ok": true })
        } else {
            json!({ "requestId": id, "pushStatus": PUSH_FAILED, "result": "rejected", "ok": false, "failureCode": "unknownPush" })
        }
    }

    pub fn report_push_failed(&mut self, request_id: &str, failure_code: &str) -> Value {
        let id = if request_id.is_empty() { self.active_push_request_id.clone() } else { request_id.to_string() };
        let code = if failure_code.is_empty() { "playerFailed" } else { failure_code };
        if let Some(wait) = self.push_waits.remove(&id) {
            if self.active_push_request_id == wait.request_id {
                self.active_push_request_id.clear();
            }
        }
        json!({
            "requestId": id,
            "pushStatus": PUSH_FAILED,
            "result": "rejected",
            "ok": false,
            "failureCode": code,
        })
    }

    pub fn clear_for_test(&mut self) {
        self.targets.clear();
        self.media_targets.clear();
        self.push_waits.clear();
        self.active_push_request_id.clear();
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut router = ActionRouter::new();
    let id = s(q, "requestId");
    match action {
        "register" => { router.register(q.get("target").cloned().unwrap_or(q.clone())); json!({ "ok": true }) }
        "unregister" => json!({ "removed": router.unregister(s(q, "id")) }),
        "registerMedia" => { router.register_media(q.get("target").cloned().unwrap_or(q.clone())); json!({ "ok": true }) }
        "unregisterMedia" => json!({ "removed": router.unregister_media(s(q, "id")) }),
        "canHandle" => json!({ "canHandle": router.can_handle(s(q, "actionName")) }),
        "dispatch" => router.dispatch(s(q, "actionName"), q),
        "assistApplySubtitle" => router.assist_apply_subtitle(q),
        "beginPushWait" => router.begin_push_wait(&id, s(q, "contextId")),
        "endPushWait" => json!({ "ended": router.end_push_wait(&id) }),
        "reportPushStarted" => router.report_push_started(&id),
        "reportPushFailed" => router.report_push_failed(&id, s(q, "failureCode")),
        "clearForTest" => { router.clear_for_test(); json!({ "cleared": true }) }
        _ => json!({ "error": "unknown tv_assist_action_router action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_registration_priority() {
        let mut r = ActionRouter::new();
        r.register(json!({"id":"page","actions":["pause"]}));
        r.register(json!({"id":"player","actions":["pause","seek"]}));
        assert_eq!(r.dispatch("pause", &json!({}))["targetId"], "player");
        assert_eq!(r.dispatch("unknown", &json!({}))["reason"], "unavailable");
    }

    #[test]
    fn subtitle_context_guard_and_push_signal() {
        let mut r = ActionRouter::new();
        r.register_media(json!({"id":"m1","assistMediaContextId":"ctx1","assistCanAcceptSubtitle":true}));
        assert_eq!(r.assist_apply_subtitle(&json!({"contextId":"ctx2","name":"a.srt","content":"1"}))["reason"], "contextChanged");
        assert_eq!(r.assist_apply_subtitle(&json!({"contextId":"ctx1","name":"a.srt","content":"1"}))["ok"], true);
        r.begin_push_wait("r1", "ctx1");
        assert_eq!(r.report_push_started("")["result"], "applied");
        assert_eq!(r.report_push_failed("r2", "openFailed")["failureCode"], "openFailed");
    }
}
