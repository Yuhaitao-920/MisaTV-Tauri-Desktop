//! 媒体服务器进度同步队列决策（对齐上游
//! `services/media/media_server_sync_service.dart` 的 `MediaServerSyncService`
//! 与 `MediaServerSyncDocument`）。
//!
//! 关键约束：
//! - 默认不发送观看数据；仅 allowReport 且非无痕、绑定四元组完全匹配才入队/发送；
//! - 从服务器拉取后写回本地（`origin = pull`）的报告绝不回传服务器；
//! - 与刚拉取的进度一致（位置与已看状态均相同）时跳过回传；
//! - 服务器身份变化、绑定撤销、成员切换、授权撤销时旧队列保留但不发送；
//! - 发送失败保留待重试；队列只保存条目稳定 id、位置、已看与事件 id，不含 apiKey。

use std::collections::BTreeMap;

use serde_json::{json, Value};

#[derive(Clone, Debug, Default)]
pub struct SyncDocument {
    pub bindings: BTreeMap<String, Value>,
    pub queues: BTreeMap<String, Vec<Value>>,
    pub statuses: BTreeMap<String, Value>,
    pub pulled: BTreeMap<String, Value>,
    pub enabled: BTreeMap<String, bool>,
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

fn pulled_key(binding_id: &str, item_id: &str) -> String {
    format!("{binding_id}|{item_id}")
}

impl SyncDocument {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "bindings": self.bindings,
            "queues": self.queues,
            "statuses": self.statuses,
            "pulled": self.pulled,
            "enabled": self.enabled,
        })
    }

    pub fn try_from_json(v: &Value) -> Self {
        let mut doc = Self::new();
        if let Some(m) = v.get("bindings").and_then(Value::as_object) {
            for (k, val) in m { doc.bindings.insert(k.clone(), val.clone()); }
        }
        if let Some(m) = v.get("queues").and_then(Value::as_object) {
            for (k, val) in m {
                doc.queues.insert(k.clone(), val.as_array().cloned().unwrap_or_default());
            }
        }
        if let Some(m) = v.get("statuses").and_then(Value::as_object) {
            for (k, val) in m { doc.statuses.insert(k.clone(), val.clone()); }
        }
        if let Some(m) = v.get("pulled").and_then(Value::as_object) {
            for (k, val) in m { doc.pulled.insert(k.clone(), val.clone()); }
        }
        if let Some(m) = v.get("enabled").and_then(Value::as_object) {
            for (k, val) in m {
                doc.enabled.insert(k.clone(), val.as_bool().unwrap_or(false));
            }
        }
        doc
    }

    pub fn bind(&mut self, binding: &Value) -> Result<Value, String> {
        let member = s(binding, "memberId");
        let server = s(binding, "serverId");
        let user = s(binding, "serverUserId");
        if member.trim().is_empty() || server.trim().is_empty() || user.trim().is_empty() {
            return Err("绑定需要成员、服务器和服务器用户".into());
        }
        let binding_id = if s(binding, "bindingId").is_empty() {
            format!("{member}|{server}|{user}")
        } else {
            s(binding, "bindingId").to_string()
        };
        let mut normalized = binding.clone();
        if let Some(obj) = normalized.as_object_mut() {
            obj.insert("bindingId".into(), json!(binding_id));
        }
        self.bindings.insert(binding_id.to_string(), normalized);
        self.queues.entry(binding_id.to_string()).or_default();
        self.enabled.insert(binding_id.to_string(), false);
        Ok(json!({ "bindingId": binding_id, "enabled": false }))
    }

    pub fn unbind(&mut self, binding_id: &str) -> bool {
        let removed = self.bindings.remove(binding_id).is_some();
        self.queues.remove(binding_id);
        self.enabled.remove(binding_id);
        let prefix = format!("{binding_id}|");
        self.pulled.retain(|k, _| !k.starts_with(&prefix));
        removed
    }

    pub fn set_enabled(&mut self, binding_id: &str, enabled: bool) -> bool {
        if !self.bindings.contains_key(binding_id) { return false; }
        self.enabled.insert(binding_id.to_string(), enabled);
        true
    }

    pub fn is_enabled(&self, binding_id: &str) -> bool {
        self.enabled.get(binding_id).copied().unwrap_or(false)
    }

    pub fn queue_for(&self, binding_id: &str) -> Option<&Vec<Value>> {
        self.bindings.contains_key(binding_id).then(|| self.queues.get(binding_id)).flatten()
    }

    pub fn pending_count(&self, binding_id: &str) -> i64 {
        self.queue_for(binding_id).map(|q| q.len()).unwrap_or(0) as i64
    }

    pub fn status_of(&self, binding_id: &str) -> Value {
        self.statuses.get(binding_id).cloned().unwrap_or_else(|| json!({
            "bindingId": binding_id,
            "lastSent": 0,
            "lastFailed": 0,
            "lastError": "",
            "lastSkippedReason": "",
            "lastAttemptMs": 0,
        }))
    }

    pub fn pulled_for(&self, binding_id: &str, item_id: &str) -> Option<&Value> {
        self.pulled.get(&pulled_key(binding_id, item_id))
    }

    pub fn record_pulled(&mut self, binding_id: &str, item_id: &str, position_ms: i64, played: bool) {
        self.pulled.insert(pulled_key(binding_id, item_id), json!({
            "positionMs": position_ms,
            "played": played,
        }));
    }

    pub fn should_report_progress(&self, binding_id: &str, item_id: &str, position_ms: i64, played: bool) -> bool {
        if !self.is_enabled(binding_id) { return false; }
        match self.pulled_for(binding_id, item_id) {
            Some(v) => !(i(v, "positionMs") == position_ms && b(v, "played") == played),
            None => true,
        }
    }

    pub fn report_local(&mut self, q: &Value) -> Value {
        let binding_id = s(q, "bindingId");
        let item_id = s(q, "itemId");
        let position_ms = i(q, "positionMs").max(0);
        let played = b(q, "played");
        let event_id = s(q, "eventId");
        let origin = s(q, "origin");
        if origin == "pull" {
            return json!({ "queued": false, "reason": "originPull" });
        }
        if !self.bindings.contains_key(binding_id) {
            return json!({ "queued": false, "reason": "bindingMissing" });
        }
        if !self.should_report_progress(&binding_id, item_id, position_ms, played) {
            return json!({ "queued": false, "reason": "sameAsPulled" });
        }
        let queue = self.queues.entry(binding_id.to_string()).or_default();
        if queue.iter().any(|e| !event_id.is_empty() && s(e, "eventId") == event_id) {
            return json!({ "queued": false, "reason": "duplicateEvent" });
        }
        if queue.len() >= 64 {
            return json!({ "queued": false, "reason": "queueFull" });
        }
        queue.push(json!({
            "eventId": event_id,
            "itemId": item_id,
            "positionMs": position_ms,
            "played": played,
        }));
        json!({ "queued": true, "pendingCount": queue.len() })
    }

    pub fn can_continue(&self, q: &Value) -> (bool, String) {
        let binding_id = s(q, "bindingId");
        let allow_report = b(q, "allowReport");
        let incognito = b(q, "incognito");
        if !allow_report || incognito {
            return (false, "无痕模式或未允许上报".into());
        }
        let Some(binding) = self.bindings.get(binding_id) else {
            return (false, "绑定已撤销或账号已切换".into());
        };
        let server_id = s(q, "serverId");
        let user_id = s(q, "serverUserId");
        let member_id = s(q, "memberId");
        if binding.get("serverId").and_then(Value::as_str).unwrap_or("") != server_id
            || binding.get("serverUserId").and_then(Value::as_str).unwrap_or("") != user_id
            || binding.get("memberId").and_then(Value::as_str).unwrap_or("") != member_id
        {
            return (false, "绑定已撤销或账号已切换".into());
        }
        if let Some(expected) = q.get("expectedMemberId").and_then(Value::as_str) {
            if !expected.is_empty() && expected != member_id {
                return (false, "当前成员已切换".into());
            }
        }
        if b(q, "authorizedChanged") {
            return (false, "授权已撤销".into());
        }
        (true, String::new())
    }

    /// 决策一次同步：返回发送清单与状态；不执行网络发送，由上层 client 完成。
    pub fn decide(&mut self, q: &Value, now_ms: i64) -> Value {
        let binding_id = s(q, "bindingId");
        let Some(binding) = self.bindings.get(binding_id).cloned() else {
            return json!({ "sent": 0, "failed": 0, "remaining": 0, "skipped": true, "reason": "绑定已撤销" });
        };
        let queue = self.queues.get(binding_id).cloned().unwrap_or_default();
        if queue.is_empty() {
            return json!({ "sent": 0, "failed": 0, "remaining": 0, "skipped": true, "reason": "队列为空" });
        }
        let mut req = q.clone();
        if !req.get("serverId").is_some() { req["serverId"] = json!(s(&binding, "serverId")); }
        if !req.get("serverUserId").is_some() { req["serverUserId"] = json!(s(&binding, "serverUserId")); }
        if !req.get("memberId").is_some() { req["memberId"] = json!(s(&binding, "memberId")); }
        let (ok, reason) = self.can_continue(&req);
        if !ok {
            self.statuses.insert(binding_id.to_string(), json!({
                "bindingId": binding_id,
                "lastSkippedReason": reason,
                "lastAttemptMs": now_ms,
                "lastSent": 0,
                "lastFailed": 0,
                "lastError": "",
            }));
            return json!({ "sent": 0, "failed": 0, "remaining": queue.len(), "skipped": true, "reason": reason });
        }
        let limit = i(q, "limit").max(1) as usize;
        let batch: Vec<Value> = queue.iter().take(limit).cloned().collect();
        let ack_count = i(q, "acked").max(0) as usize;
        let failed_count = i(q, "failed").max(0) as usize;
        let sent = ack_count.min(batch.len());
        let failed = failed_count.min(batch.len() - sent);
        // 对齐上游 `MediaServerSyncQueue.drain`：只移除已成功上报的条目，
        // 失败条目保留在队列中待重试（不可 drain 掉 failed）。
        let acked_events: Vec<String> = batch.iter().take(sent)
            .map(|e| s(e, "eventId").to_string()).collect();
        if let Some(list) = self.queues.get_mut(binding_id) {
            let mut left = sent;
            list.retain(|e| {
                if left > 0 && (acked_events.contains(&s(e, "eventId").to_string()) || s(e, "eventId").is_empty()) {
                    left -= 1;
                    false
                } else {
                    true
                }
            });
        }
        let remaining = self.pending_count(binding_id);
        self.statuses.insert(binding_id.to_string(), json!({
            "bindingId": binding_id,
            "lastSent": sent,
            "lastFailed": failed,
            "lastAttemptMs": now_ms,
            "lastSkippedReason": "",
            "lastError": if failed > 0 { "部分进度未发送，已保留待重试" } else { "" },
        }));
        json!({
            "sent": sent,
            "failed": failed,
            "remaining": remaining,
            "skipped": false,
            "reason": "",
            "batch": batch,
        })
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut doc = SyncDocument::try_from_json(q.get("document").unwrap_or(&json!({})));
    let now = i(q, "nowMs");
    match action {
        "bind" => doc.bind(q.get("binding").unwrap_or(q)).map_err(|e| e).unwrap_or_else(|e| json!({ "error": e })),
        "unbind" => json!({ "unbound": doc.unbind(s(q, "bindingId")) }),
        "setEnabled" => json!({ "updated": doc.set_enabled(s(q, "bindingId"), b(q, "enabled")) }),
        "isEnabled" => json!({ "enabled": doc.is_enabled(s(q, "bindingId")) }),
        "pendingCount" => json!({ "pendingCount": doc.pending_count(s(q, "bindingId")) }),
        "queueFor" => json!({ "queue": doc.queue_for(s(q, "bindingId")).cloned().unwrap_or_default() }),
        "statusOf" => doc.status_of(s(q, "bindingId")),
        "pulledFor" => doc.pulled_for(s(q, "bindingId"), s(q, "itemId")).cloned().unwrap_or(Value::Null),
        "recordPulled" => {
            doc.record_pulled(s(q, "bindingId"), s(q, "itemId"), i(q, "positionMs"), b(q, "played"));
            doc.to_json()
        }
        "shouldReportProgress" => json!({
            "report": doc.should_report_progress(s(q, "bindingId"), s(q, "itemId"), i(q, "positionMs"), b(q, "played"))
        }),
        "reportLocal" => doc.report_local(q),
        "canContinue" => {
            let (ok, reason) = doc.can_continue(q);
            json!({ "ok": ok, "reason": reason })
        }
        "decide" => {
            let out = doc.decide(q, now);
            json!({ "outcome": out, "document": doc.to_json() })
        }
        "toJson" => doc.to_json(),
        "tryFromJson" => SyncDocument::try_from_json(q.get("document").unwrap_or(q)).to_json(),
        _ => json!({ "error": "unknown media_server_sync_queue action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> SyncDocument {
        let mut d = SyncDocument::new();
        d.bind(&json!({"bindingId":"b1","memberId":"m1","serverId":"s1","serverUserId":"u1"})).unwrap();
        d.set_enabled("b1", true);
        d
    }

    #[test]
    fn pull_origin_never_queues_and_pulled_progress_skips() {
        let mut d = doc();
        let p = d.report_local(&json!({"bindingId":"b1","itemId":"i1","positionMs":1000,"origin":"pull"}));
        assert_eq!(p["queued"], false);
        d.record_pulled("b1", "i1", 1000, false);
        assert_eq!(d.should_report_progress("b1", "i1", 1000, false), false);
        assert_eq!(d.should_report_progress("b1", "i1", 2000, false), true);
    }

    #[test]
    fn decide_blocks_on_member_or_unbind() {
        let mut d = doc();
        d.report_local(&json!({"bindingId":"b1","itemId":"i1","positionMs":1000,"eventId":"e1","origin":"local"}));
        assert_eq!(d.pending_count("b1"), 1);
        let blocked = d.decide(&json!({"bindingId":"b1","allowReport":true,"incognito":false,"expectedMemberId":"other"}), 42);
        assert_eq!(blocked["skipped"], true);
        assert_eq!(d.pending_count("b1"), 1);
        let ok = d.decide(&json!({"bindingId":"b1","allowReport":true,"incognito":false,"acked":1}), 43);
        assert_eq!(ok["sent"], 1);
        assert_eq!(d.pending_count("b1"), 0);
    }
}
