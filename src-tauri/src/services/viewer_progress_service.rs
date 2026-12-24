//! 成员观看进度会话与事件提交（对齐上游
//! `services/viewer/progress_service.dart`）。
//!
//! 关键约束：
//! - 无痕会话（ephemeral）不写正式成员状态，事件一律 `ignored`；
//! - 子窗口只登记会话绑定元数据，进度增量进入待同步队列而非直接落盘；
//! - 事件按 `idempotencyId` 幂等；删除记录/清空记录要求 actor 与 viewerId 一致且已授权；
//! - 关闭会话时若仍有待处理事件，保留 pendingBinding 等待队列排空；
//! - 导出/导入 bundle 带 schema 与成员作用域，不导出凭据或会话密钥。

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

#[derive(Clone, Debug, Default)]
pub struct ViewerProgressService {
    pub sessions: BTreeMap<String, Value>,
    pub child_sessions: BTreeMap<String, Value>,
    pub pending_bindings: BTreeMap<String, Value>,
    pub pending_queue: Vec<Value>,
    pub processed_ids: BTreeSet<String>,
    pub records: BTreeMap<String, Value>,
    pub tombstones: BTreeMap<String, i64>,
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

fn record_key(viewer_id: &str, target: &str) -> String {
    format!("{viewer_id}\u{1f}{target}")
}

impl ViewerProgressService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state_of(&self, viewer_id: &str) -> Value {
        let records: BTreeMap<&str, &Value> = self.records.iter()
            .filter(|(k, _)| k.starts_with(&format!("{viewer_id}\u{1f}")))
            .map(|(k, v)| (k.as_str(), v))
            .collect();
        json!({ "viewerId": viewer_id, "records": records })
    }

    fn make_session(&self, q: &Value, ephemeral: bool) -> Value {
        let session_id = s(q, "sessionId");
        let viewer_id = s(q, "viewerId");
        let mode = s(q, "mode");
        let effective_ephemeral = ephemeral || mode == "ephemeral" || mode == "incognito";
        json!({
            "sessionId": session_id,
            "viewerId": viewer_id,
            "target": s(q, "target"),
            "mode": mode,
            "explicitReplay": b(q, "explicitReplay"),
            "authorizationRef": s(q, "authorizationRef"),
            "isEphemeral": effective_ephemeral,
            "openedAtMs": i(q, "nowMs"),
        })
    }

    pub fn open_session(&mut self, q: &Value) -> Value {
        let session = self.make_session(q, false);
        self.sessions.insert(s(&session, "sessionId").to_string(), session.clone());
        session
    }

    pub fn register_child_session(&mut self, q: &Value) -> Value {
        let session = self.make_session(q, false);
        self.child_sessions.insert(s(&session, "sessionId").to_string(), session.clone());
        session
    }

    pub fn register_local_viewer(&mut self, viewer_id: &str) -> bool {
        if viewer_id.trim().is_empty() { return false; }
        self.tombstones.entry(viewer_id.to_string()).or_insert(0);
        true
    }

    fn decision(&self, idempotency_id: &str, session_id: &str, outcome: &str, reason: &str) -> Value {
        json!({
            "idempotencyId": idempotency_id,
            "sessionId": session_id,
            "outcome": outcome,
            "reason": reason,
        })
    }

    pub fn submit_event(&mut self, q: &Value) -> Value {
        let session_id = s(q, "sessionId");
        let idem = if s(q, "idempotencyId").is_empty() {
            format!("{session_id}:{}:{}", i(q, "positionMs"), i(q, "atMs"))
        } else {
            s(q, "idempotencyId").to_string()
        };
        let session = self.sessions.get(session_id)
            .or_else(|| self.child_sessions.get(session_id))
            .cloned();
        let Some(session) = session else {
            return self.decision(&idem, &session_id, "ignored", "sessionMissing");
        };
        if b(&session, "isEphemeral") {
            return self.decision(&idem, &session_id, "ignored", "ephemeralNotPersisted");
        }
        if !self.processed_ids.insert(idem.clone()) {
            return self.decision(&idem, &session_id, "ignored", "duplicate");
        }
        let viewer_id = s(&session, "viewerId");
        let target = if s(q, "target").is_empty() { s(&session, "target") } else { s(q, "target") };
        let key = record_key(viewer_id, target);
        let at_ms = i(q, "atMs");
        if self.tombstones.get(viewer_id).copied().unwrap_or(0) >= at_ms {
            return self.decision(&idem, &session_id, "ignored", "viewerCleared");
        }
        let position = i(q, "positionMs").max(0);
        let duration = i(q, "durationMs").max(0);
        let played = b(q, "played");
        let old = self.records.get(&key);
        let old_pos = old.map(|v| i(v, "positionMs")).unwrap_or(0);
        let new_pos = old_pos.max(position);
        let new_played = old.map(|v| b(v, "played")).unwrap_or(false) || played
            || (duration > 0 && new_pos >= duration.saturating_sub(2000));
        self.records.insert(key.clone(), json!({
            "viewerId": viewer_id,
            "target": target,
            "positionMs": new_pos,
            "durationMs": duration,
            "played": new_played,
            "updatedAtMs": at_ms,
        }));
        self.decision(&idem, &session_id, "accepted", "applied")
    }

    pub fn enqueue_child_increment(&mut self, q: &Value) -> Value {
        let session_id = s(q, "sessionId");
        let Some(session) = self.child_sessions.get(session_id).cloned() else {
            return self.decision(s(q, "idempotencyId"), &session_id, "ignored", "childSessionMissing");
        };
        if b(&session, "isEphemeral") {
            return self.decision(s(q, "idempotencyId"), &session_id, "ignored", "ephemeralNotPersisted");
        }
        let idem = s(q, "idempotencyId");
        if self.pending_queue.iter().any(|e| s(e, "idempotencyId") == idem) && !idem.is_empty() {
            return self.decision(idem, &session_id, "ignored", "duplicate");
        }
        self.pending_queue.push(json!({
            "sessionId": session_id,
            "viewerId": s(&session, "viewerId"),
            "target": if s(q, "target").is_empty() { s(&session, "target") } else { s(q, "target") },
            "positionMs": i(q, "positionMs").max(0),
            "durationMs": i(q, "durationMs").max(0),
            "increment": b(q, "increment"),
            "played": b(q, "played"),
            "atMs": i(q, "atMs"),
            "idempotencyId": idem,
        }));
        self.pending_bindings.insert(session_id.to_string(), session.clone());
        self.decision(idem, &session_id, "queued", "childIncrement")
    }

    pub fn drain_pending(&mut self, limit: usize) -> Vec<Value> {
        let batch: Vec<Value> = self.pending_queue.drain(..limit.min(self.pending_queue.len())).collect();
        for ev in &batch {
            let sid = s(ev, "sessionId");
            let has_pending = self.pending_queue.iter().any(|x| s(x, "sessionId") == sid);
            if !has_pending {
                self.pending_bindings.remove(sid);
                self.child_sessions.remove(sid);
            }
            let _ = self.submit_event(ev);
        }
        batch
    }

    pub fn close_session(&mut self, session_id: &str) -> bool {
        let session = self.sessions.remove(session_id)
            .or_else(|| self.child_sessions.remove(session_id));
        let Some(session) = session else { return false; };
        if b(&session, "isEphemeral") { return true; }
        let has_pending = self.pending_queue.iter().any(|raw| s(raw, "sessionId") == session_id);
        if !has_pending {
            self.pending_bindings.remove(session_id);
        }
        true
    }

    pub fn delete_record(&mut self, q: &Value) -> Value {
        let viewer_id = s(q, "viewerId");
        let actor = s(q, "actor");
        if actor != viewer_id || !b(q, "authorized") {
            return json!({ "ok": false, "reason": "unauthorized" });
        }
        let key = record_key(viewer_id, s(q, "target"));
        let removed = self.records.remove(&key).is_some();
        json!({ "ok": removed, "reason": if removed { "deleted" } else { "missing" } })
    }

    pub fn clear_records(&mut self, q: &Value) -> Value {
        let viewer_id = s(q, "viewerId");
        let actor = s(q, "actor");
        if actor != viewer_id || !b(q, "authorized") {
            return json!({ "ok": false, "reason": "unauthorized" });
        }
        let prefix = format!("{viewer_id}\u{1f}");
        let before = self.records.len();
        self.records.retain(|k, _| !k.starts_with(&prefix));
        self.tombstones.insert(viewer_id.to_string(), i(q, "atMs"));
        json!({ "ok": true, "removed": before - self.records.len() })
    }

    pub fn transfer_session(&mut self, q: &Value) -> Value {
        let session_id = s(q, "sessionId");
        let recipient = s(q, "recipient");
        let Some(mut session) = self.sessions.get(session_id).cloned()
            .or_else(|| self.child_sessions.get(session_id).cloned()) else {
            return json!({ "delivered": false, "persisted": false, "reason": "sessionMissing" });
        };
        if b(&session, "isEphemeral") {
            return json!({ "delivered": false, "persisted": false, "reason": "ephemeralNotPersisted" });
        }
        if recipient.is_empty() {
            return json!({ "delivered": false, "persisted": false, "reason": "missingRecipient" });
        }
        session["viewerId"] = json!(recipient);
        session["explicitlyBound"] = json!(b(q, "explicitlyBound"));
        self.sessions.insert(session_id.to_string(), session.clone());
        let mut delivered = false;
        let mut persisted = false;
        let mut reason = "transferred".to_string();
        if let Some(ev) = q.get("event") {
            let mut event = ev.clone();
            if !event.get("sessionId").is_some() { event["sessionId"] = json!(session_id); }
            let d = self.submit_event(&event);
            delivered = true;
            persisted = d.get("outcome").and_then(Value::as_str) == Some("accepted");
            reason = d.get("reason").and_then(Value::as_str).unwrap_or("applied").to_string();
        }
        json!({ "delivered": delivered, "persisted": persisted, "reason": reason, "session": session })
    }

    pub fn export_bundle(&self, viewer_id: &str) -> Value {
        let prefix = format!("{viewer_id}\u{1f}");
        let records: BTreeMap<&str, &Value> = self.records.iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(k, v)| (k.as_str(), v))
            .collect();
        json!({
            "schema": "viewer-progress-bundle-v1",
            "viewerId": viewer_id,
            "records": records,
            "tombstone": self.tombstones.get(viewer_id).copied().unwrap_or(0),
        })
    }

    pub fn import_bundle(&mut self, bundle: &Value, authorized: bool) -> Value {
        let viewer_id = s(bundle, "viewerId");
        if !authorized || viewer_id.is_empty() || s(bundle, "schema") != "viewer-progress-bundle-v1" {
            return json!({ "imported": 0, "reason": "invalidBundle" });
        }
        let tomb = i(bundle, "tombstone");
        let mut imported = 0i64;
        if let Some(records) = bundle.get("records").and_then(Value::as_object) {
            for (k, v) in records {
                if !k.starts_with(&format!("{viewer_id}\u{1f}")) { continue; }
                if i(v, "updatedAtMs") < tomb { continue; }
                if self.tombstones.get(viewer_id).copied().unwrap_or(0) > i(v, "updatedAtMs") { continue; }
                let existing = self.records.get(k);
                if existing.map(|e| i(e, "updatedAtMs")).unwrap_or(-1) <= i(v, "updatedAtMs") {
                    self.records.insert(k.clone(), v.clone());
                    imported += 1;
                }
            }
        }
        json!({ "imported": imported, "viewerId": viewer_id })
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut svc = ViewerProgressService::new();
    if let Some(init) = q.get("document").and_then(Value::as_object) {
        for (k, v) in init.get("records").and_then(Value::as_object).into_iter().flatten() {
            svc.records.insert(k.clone(), v.clone());
        }
        for (k, v) in init.get("tombstones").and_then(Value::as_object).into_iter().flatten() {
            if let Some(n) = v.as_i64() { svc.tombstones.insert(k.clone(), n); }
        }
    }
    match action {
        "openSession" => svc.open_session(q),
        "registerChildSession" => svc.register_child_session(q),
        "registerLocalViewer" => json!({ "ok": svc.register_local_viewer(s(q, "viewerId")) }),
        "submitEvent" => svc.submit_event(q),
        "enqueueChildIncrement" => svc.enqueue_child_increment(q),
        "drainPending" => json!({ "drained": svc.drain_pending(i(q, "limit").max(0) as usize) }),
        "closeSession" => json!({ "closed": svc.close_session(s(q, "sessionId")) }),
        "deleteRecord" => svc.delete_record(q),
        "clearRecords" => svc.clear_records(q),
        "transferSession" => svc.transfer_session(q),
        "stateOf" => svc.state_of(s(q, "viewerId")),
        "exportBundle" => svc.export_bundle(s(q, "viewerId")),
        "importBundle" => svc.import_bundle(q.get("bundle").unwrap_or(&json!({})), b(q, "authorized")),
        _ => json!({ "error": "unknown viewer_progress_service action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ephemeral_session_never_persists_and_idempotency_holds() {
        let mut svc = ViewerProgressService::new();
        let ep = svc.open_session(&json!({"sessionId":"s0","viewerId":"m1","target":"t1","mode":"incognito"}));
        assert_eq!(ep["isEphemeral"], true);
        let d = svc.submit_event(&json!({"sessionId":"s0","idempotencyId":"i0","positionMs":1000}));
        assert_eq!(d["reason"], "ephemeralNotPersisted");
        svc.open_session(&json!({"sessionId":"s1","viewerId":"m1","target":"t1"}));
        assert_eq!(svc.submit_event(&json!({"sessionId":"s1","idempotencyId":"i1","positionMs":1000,"atMs":100}))["outcome"], "accepted");
        assert_eq!(svc.submit_event(&json!({"sessionId":"s1","idempotencyId":"i1","positionMs":9999,"atMs":200}))["reason"], "duplicate");
        assert_eq!(svc.records[&record_key("m1", "t1")]["positionMs"], 1000);
    }

    #[test]
    fn clear_requires_actor_and_bundle_roundtrip() {
        let mut svc = ViewerProgressService::new();
        svc.open_session(&json!({"sessionId":"s1","viewerId":"m1","target":"t1"}));
        svc.submit_event(&json!({"sessionId":"s1","idempotencyId":"i1","positionMs":1000,"atMs":100}));
        assert_eq!(svc.clear_records(&json!({"viewerId":"m1","actor":"m2","authorized":true}))["reason"], "unauthorized");
        let bundle = svc.export_bundle("m1");
        assert_eq!(bundle["records"].as_object().unwrap().len(), 1);
        assert_eq!(svc.clear_records(&json!({"viewerId":"m1","actor":"m1","authorized":true,"atMs":200}))["ok"], true);
        assert_eq!(svc.import_bundle(&bundle, true)["imported"], 0);
    }
}
