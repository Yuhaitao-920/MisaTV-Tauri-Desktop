//! TV 助手手机协助会话宿主（对齐上游
//! `services/tv_assist_host/tv_assist_session_host.dart`）。
//!
//! 关键约束：
//! - 比配对页面更长寿命：已连接时退出面板不停止会话，未配对完成时退出面板立即停止；
//! - 当前成员/档案/页面上下文每次动作重判，敏感本机确认层打开时拒绝所有手机按键；
//! - 本地预览/确认绑定会话与档案，换机、断开、超时、切档后操作绑定失效；
//! - 档案切换、网络变化、应用退出、启动未完成即退出都会释放会话与端口。

use serde_json::{json, Value};

#[derive(Clone, Debug, Default)]
pub struct HostBinding {
    pub session_id: String,
    pub member_id: String,
    pub profile_id: String,
    pub context_id: String,
}

#[derive(Clone, Debug, Default)]
pub struct TvAssistSessionHost {
    pub phase: String,
    pub revision: i64,
    pub starting: bool,
    pub stop_when_started: bool,
    pub panel_open: bool,
    pub sensitive_open: bool,
    pub previewing: bool,
    pub presenting_operation: bool,
    pub presented_operation_id: String,
    pub error: String,
    pub member_id_at_start: String,
    pub profile_id_at_start: String,
    pub active_binding: Option<HostBinding>,
    pub pending_request_id: String,
    pub disposed: bool,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

impl TvAssistSessionHost {
    pub fn new() -> Self {
        Self { phase: "off".into(), ..Default::default() }
    }

    pub fn is_connected(&self) -> bool {
        self.phase == "connected" && !self.disposed
    }

    fn bump(&mut self) {
        self.revision += 1;
    }

    pub fn open_panel(&mut self, q: &Value) -> Value {
        if self.disposed { return json!({ "ok": false, "reason": "disposed" }); }
        self.panel_open = true;
        self.stop_when_started = false;
        if self.phase == "off" || self.phase == "ended" {
            self.starting = true;
            self.phase = "starting".into();
            self.member_id_at_start = s(q, "memberId").to_string();
            self.profile_id_at_start = s(q, "profileId").to_string();
        }
        self.bump();
        json!({ "ok": true, "starting": self.starting, "revision": self.revision })
    }

    pub fn close_panel(&mut self) -> Value {
        self.panel_open = false;
        if self.starting || self.phase == "pairing" {
            // 配对尚未完成时退出面板立即停止
            self.stop_when_started = true;
            self.phase = "off".into();
            self.starting = false;
            self.active_binding = None;
        }
        // 已连接保留监听，由顶层状态条一键结束
        self.bump();
        json!({ "panelOpen": false, "phase": self.phase, "revision": self.revision })
    }

    pub fn cancel_pairing(&mut self) -> Value {
        self.starting = false;
        self.stop_when_started = false;
        self.active_binding = None;
        self.pending_request_id.clear();
        if self.phase != "connected" {
            self.phase = "off".into();
        }
        self.bump();
        json!({ "phase": self.phase, "revision": self.revision })
    }

    pub fn refresh_pairing(&mut self, q: &Value) -> Value {
        if self.disposed || (self.starting && self.stop_when_started) {
            return json!({ "ok": false, "reason": "stopping" });
        }
        if self.phase == "off" || self.phase == "ended" {
            return self.open_panel(q);
        }
        self.bump();
        json!({ "ok": true, "phase": self.phase, "revision": self.revision })
    }

    pub fn still_valid(&self, binding: &HostBinding, q: &Value) -> bool {
        self.is_connected()
            && !self.sensitive_open
            && binding.session_id == s(q, "sessionId")
            && binding.member_id == s(q, "memberId")
            && binding.profile_id == s(q, "profileId")
            && binding.context_id == s(q, "contextId")
    }

    pub fn bind_operation(&mut self, q: &Value) -> Value {
        let binding = HostBinding {
            session_id: s(q, "sessionId").to_string(),
            member_id: s(q, "memberId").to_string(),
            profile_id: s(q, "profileId").to_string(),
            context_id: s(q, "contextId").to_string(),
        };
        let valid = self.is_connected() && !self.sensitive_open;
        if valid {
            self.active_binding = Some(binding);
            self.presenting_operation = true;
            self.presented_operation_id = s(q, "operationId").to_string();
            self.bump();
        }
        json!({ "bound": valid, "revision": self.revision })
    }

    pub fn on_context_changed(&mut self, q: &Value) -> Value {
        let member_changed = !self.member_id_at_start.is_empty()
            && s(q, "memberId") != self.member_id_at_start;
        let profile_changed = !self.profile_id_at_start.is_empty()
            && s(q, "profileId") != self.profile_id_at_start;
        if member_changed || profile_changed || b(q, "networkChanged") {
            self.active_binding = None;
            self.presenting_operation = false;
            self.presented_operation_id.clear();
            self.phase = "off".into();
            self.starting = false;
            self.pending_request_id.clear();
            self.bump();
        }
        json!({ "released": member_changed || profile_changed || b(q, "networkChanged"), "revision": self.revision })
    }

    pub fn shutdown(&mut self) -> Value {
        self.phase = "off".into();
        self.starting = false;
        self.stop_when_started = false;
        self.panel_open = false;
        self.active_binding = None;
        self.pending_request_id.clear();
        self.disposed = true;
        self.bump();
        json!({ "phase": "off", "revision": self.revision })
    }
}

/// 上游 `TvAssistSessionHost._showOperationReceipt` 1:1 委托。
pub fn show_operation_receipt(q: &Value) -> String {
    super::v373_private_algorithm_ops::show_operation_receipt_delegate(q)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut host = TvAssistSessionHost::new();
    if let Some(init) = q.get("state").and_then(Value::as_object) {
        host.phase = s(&Value::Object(init.clone()), "phase").to_string();
        host.starting = b(&Value::Object(init.clone()), "starting");
        host.panel_open = b(&Value::Object(init.clone()), "panelOpen");
        host.sensitive_open = b(&Value::Object(init.clone()), "sensitiveOpen");
        host.disposed = b(&Value::Object(init.clone()), "disposed");
        host.member_id_at_start = s(&Value::Object(init.clone()), "memberIdAtStart").to_string();
        host.profile_id_at_start = s(&Value::Object(init.clone()), "profileIdAtStart").to_string();
    }
    match action {
        "showOperationReceipt" => json!({ "toast": show_operation_receipt(q) }),
        "applySubtitleDecision" => super::v373_private_algorithm_ops::apply_subtitle_decision_delegate(q),
        "openPanel" => host.open_panel(q),
        "closePanel" => host.close_panel(),
        "cancelPairing" => host.cancel_pairing(),
        "refreshPairing" => host.refresh_pairing(q),
        "bindOperation" => host.bind_operation(q),
        "stillValid" => json!({ "valid": host.active_binding.as_ref().map(|b| host.still_valid(b, q)).unwrap_or(false) }),
        "onContextChanged" => host.on_context_changed(q),
        "shutdown" => host.shutdown(),
        "state" => json!({
            "phase": host.phase,
            "isConnected": host.is_connected(),
            "panelOpen": host.panel_open,
            "revision": host.revision,
        }),
        _ => json!({ "error": "unknown tv_assist_session_host action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_panel_keeps_connected_session() {
        let mut h = TvAssistSessionHost::new();
        h.open_panel(&json!({"memberId":"m1","profileId":"p1"}));
        h.phase = "connected".into();
        h.starting = false;
        h.close_panel();
        assert_eq!(h.phase, "connected");
        assert!(h.is_connected());
        h.shutdown();
        assert!(!h.is_connected());
    }

    #[test]
    fn closing_unfinished_pairing_stops_session() {
        let mut h = TvAssistSessionHost::new();
        h.open_panel(&json!({"memberId":"m1","profileId":"p1"}));
        h.close_panel();
        assert_eq!(h.phase, "off");
        assert!(h.stop_when_started);
    }
}
