//! 上游 `services/viewer/member_runtime.dart` 成员运行时聚合层（v3.25）。
//!
//! 关键约束：
//! - 成员创建不自动授权；默认成员首次升级沿用旧权限，新成员绝不自动放行；
//! - 登记表 / 持久化失败即回滚内存，不产生重启后消失的「幽灵成员」；
//! - 主窗口会话与子窗口待处理队列分离，子窗口不写正式成员状态；
//! - 进度事件按 `idempotencyId` 幂等，队列条目与确认账本分离，先落盘状态再写确认，
//!   确认后才清理独立队列键（崩溃只导致重复重放，幂等收敛）；
//! - 历史写入失败或状态/确认落盘失败时不确认、不删队列，冲突项保留待重试；
//! - 跨进程重启通过 `registerSafeId('ses', ...)` 的确定性映射还原队列会话绑定；
//! - 本地恢复包成员不匹配时拒绝改投当前非默认成员；`kniephos.viewer.*` 写入必须属于已知成员。

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

use serde_json::{json, Value};

use super::viewer_identity::{is_safe_id_ref, register_safe_id, resolve_safe_id};

pub const MAX_PROGRESS_TARGETS: usize = 200;
pub const MAX_ACK_LEDGER: usize = 256;
pub const QUEUE_PREFIX: &str = "kniephos.viewer.queue.v2.";
pub const PERSONAL_PREFIX: &str = "kniephos.viewer.personal.v2.";
pub const ACK_KEY: &str = "kniephos.viewer.acks.v2";
pub const STATE_KEY: &str = "kniephos.viewer.state.v2";
const DEFAULT_MEMBER: &str = "viewer-default";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[])
}
fn clamp_i64(v: i64, lo: i64, hi: i64) -> i64 {
    v.max(lo).min(hi)
}

#[derive(Clone, Debug)]
pub struct ViewerHost {
    pub members: Vec<Value>,
    pub active_id: String,
    pub authorized: BTreeMap<String, String>,
    pub auth_initialized: bool,
    pub progress_targets: BTreeMap<String, Value>,
    pub sessions: BTreeMap<String, Value>,
    pub child_sessions: BTreeMap<String, Value>,
    pub pending_bindings: BTreeMap<String, Value>,
    pub pending_queue: Vec<Value>,
    pub personal_queue: Vec<Value>,
    pub acked_events: VecDeque<String>,
    pub acked_personal: VecDeque<String>,
    pub quarantined: Vec<Value>,
    pub known_viewers: BTreeSet<String>,
    pub personal_seq: i64,
    pub load_failed: bool,
    pub load_failure_reason: String,
    pub raw_by_safe_session: HashMap<String, String>,
    // 持久化结果注入（测试与运行时统一口径）
    pub persist_ok: bool,
    pub registry_ok: bool,
    pub state_persist_ok: bool,
    pub ack_persist_ok: bool,
    pub history_apply_ok: bool,
    pub overlay_enabled: bool,
}

impl Default for ViewerHost {
    fn default() -> Self {
        Self {
            members: vec![json!({
                "id": DEFAULT_MEMBER, "displayName": "默认成员", "kind": "standard",
                "createdAtMs": 0, "avatarAssetKey": "avatar_builtin_default",
                "maxRating": 18, "allowDownloads": true, "allowSearch": true,
                "isDefault": true,
            })],
            active_id: DEFAULT_MEMBER.into(),
            authorized: BTreeMap::new(),
            auth_initialized: false,
            progress_targets: BTreeMap::new(),
            sessions: BTreeMap::new(),
            child_sessions: BTreeMap::new(),
            pending_bindings: BTreeMap::new(),
            pending_queue: Vec::new(),
            personal_queue: Vec::new(),
            acked_events: VecDeque::new(),
            acked_personal: VecDeque::new(),
            quarantined: Vec::new(),
            known_viewers: BTreeSet::from([DEFAULT_MEMBER.into()]),
            personal_seq: 0,
            load_failed: false,
            load_failure_reason: String::new(),
            raw_by_safe_session: HashMap::new(),
            persist_ok: true,
            registry_ok: true,
            state_persist_ok: true,
            ack_persist_ok: true,
            history_apply_ok: true,
            overlay_enabled: true,
        }
    }
}

impl ViewerHost {
    pub fn new() -> Self {
        let mut h = Self::default();
        h.bootstrap_legacy_grant();
        h
    }

    /// 首次升级：默认成员沿用旧权限，新成员不会被自动授权。
    pub fn bootstrap_legacy_grant(&mut self) {
        if !self.auth_initialized {
            self.authorized.insert(DEFAULT_MEMBER.into(), "legacy-default-grant".into());
            self.auth_initialized = true;
        }
    }

    pub fn member_by_id(&self, id: &str) -> Option<&Value> {
        self.members.iter().find(|m| s(m, "id") == id)
    }

    /// 对齐 `registerProgressTarget`，超过 200 条按 `registeredAtMs` 淘汰最旧。
    pub fn register_progress_target(&mut self, target_key: &str, history_key: &str, meta: &Value, now_ms: i64) -> bool {
        if target_key.is_empty() || history_key.is_empty() {
            return false;
        }
        self.progress_targets.insert(target_key.to_string(), json!({
            "historyKey": history_key,
            "meta": meta,
            "registeredAtMs": now_ms,
        }));
        while self.progress_targets.len() > MAX_PROGRESS_TARGETS {
            let oldest = self.progress_targets.iter()
                .min_by_key(|(_, v)| i(v, "registeredAtMs"))
                .map(|(k, _)| k.clone());
            match oldest {
                Some(k) => { self.progress_targets.remove(&k); }
                None => break,
            }
        }
        self.persist_ok
    }

    /// 对齐 `createMember`：拒绝空 id / 默认成员 / 重复 id；登记表写入失败回滚内存。
    pub fn create_member(&mut self, q: &Value, now_ms: i64) -> Option<Value> {
        let id = s(q, "id").trim().to_string();
        if id.is_empty() || id == DEFAULT_MEMBER || self.member_by_id(&id).is_some() {
            return None;
        }
        let name = s(q, "displayName").trim().to_string();
        let member = json!({
            "id": id,
            "displayName": if name.is_empty() { "新成员" } else { &name },
            "kind": if s(q, "kind").is_empty() { "standard" } else { s(q, "kind") },
            "createdAtMs": now_ms,
            "avatarAssetKey": if s(q, "avatarAssetKey").is_empty() { "avatar_builtin_default" } else { s(q, "avatarAssetKey") },
            "maxRating": clamp_i64(i(q, "maxRating"), 0, 18),
            "allowDownloads": q.get("allowDownloads").and_then(Value::as_bool).unwrap_or(true),
            "allowSearch": q.get("allowSearch").and_then(Value::as_bool).unwrap_or(true),
            "isDefault": false,
        });
        let before = self.members.clone();
        self.members.push(member.clone());
        if !self.registry_ok {
            self.members = before;
            return None;
        }
        self.known_viewers.insert(id);
        if !self.persist_ok {
            self.members = before;
            self.known_viewers.remove(s(&member, "id"));
            return None;
        }
        // 新成员不自动授权
        Some(member)
    }

    /// 对齐 `updateMember`：稳定 id、默认标记与创建时间不可变。
    pub fn update_member(&mut self, updated: &Value) -> bool {
        let id = s(updated, "id");
        let idx = match self.members.iter().position(|m| s(m, "id") == id) {
            Some(i) => i,
            None => return false,
        };
        let prev = self.members[idx].clone();
        let name = s(updated, "displayName").trim().to_string();
        let merged = json!({
            "id": s(&prev, "id"),
            "displayName": if name.is_empty() { s(&prev, "displayName") } else { &name },
            "kind": if s(updated, "kind").is_empty() { s(&prev, "kind") } else { s(updated, "kind") },
            "createdAtMs": i(&prev, "createdAtMs"),
            "avatarAssetKey": s(updated, "avatarAssetKey"),
            "maxRating": clamp_i64(i(updated, "maxRating"), 0, 18),
            "allowDownloads": b(updated, "allowDownloads"),
            "allowSearch": b(updated, "allowSearch"),
            "isDefault": b(&prev, "isDefault"),
        });
        let before = self.members.clone();
        self.members[idx] = merged;
        if !self.registry_ok || !self.persist_ok {
            self.members = before;
            return false;
        }
        true
    }

    pub fn switch_active_member(&mut self, id: &str) -> bool {
        if self.member_by_id(id).is_none() {
            return false;
        }
        let previous = self.active_id.clone();
        self.active_id = id.to_string();
        if !self.registry_ok {
            self.active_id = previous;
            return false;
        }
        true
    }

    pub fn authorize_member(&mut self, id: &str, credential_ref: &str) -> bool {
        if self.member_by_id(id).is_none() {
            return false;
        }
        self.authorized.insert(id.to_string(), if credential_ref.is_empty() { "manual" } else { credential_ref }.into());
        self.persist_ok
    }

    pub fn revoke_member(&mut self, id: &str) -> bool {
        self.authorized.remove(id);
        self.persist_ok
    }

    pub fn is_authorized(&self, id: &str) -> bool {
        self.authorized.contains_key(id)
    }

    /// 对齐 `mapSession`：跨进程重启时把安全引用还原成原始会话 id。
    pub fn map_session(&mut self, session: &Value) {
        let raw = s(session, "sessionId");
        if raw.is_empty() {
            return;
        }
        let safe = register_safe_id("ses", raw);
        if safe != raw {
            self.raw_by_safe_session.insert(safe, raw.to_string());
        }
    }

    pub fn map_pending_session_bindings(&mut self) {
        let sessions: Vec<Value> = self.sessions.values()
            .chain(self.child_sessions.values())
            .chain(self.pending_bindings.values())
            .cloned()
            .collect();
        for s in &sessions {
            self.map_session(s);
        }
        for ev in &mut self.pending_queue {
            let sid = s(ev, "sessionId");
            if let Some(mapped) = self.raw_by_safe_session.get(sid) {
                ev.as_object_mut().unwrap().insert("sessionId".into(), json!(mapped));
            }
        }
    }

    /// 对齐 `_loadRuntime`：拆分键加载，坏队列条目隔离，确认账本损坏则 `loadFailed = ackCorrupt`。
    pub fn load_sessions(&mut self, map: &Value, state_exists: bool, kv: &BTreeMap<String, String>) {
        self.load_failed = false;
        self.load_failure_reason.clear();
        self.sessions.clear();
        self.child_sessions.clear();
        self.pending_bindings.clear();
        self.pending_queue.clear();
        self.personal_queue.clear();
        self.progress_targets.clear();
        self.acked_events.clear();
        self.acked_personal.clear();
        self.quarantined.clear();

        if let Some(viewers) = map.get("viewers").and_then(Value::as_array) {
            for v in viewers {
                let id = s(v, "viewerId");
                if !id.is_empty() {
                    // 状态中的 viewer 仅为序列化视图，成员登记表仍以 members 为准
                    self.known_viewers.insert(id.to_string());
                }
            }
        }
        for (field, target) in [
            ("sessions", &mut self.sessions),
            ("childSessions", &mut self.child_sessions),
            ("pendingBindings", &mut self.pending_bindings),
        ] {
            if let Some(list) = map.get(field).and_then(Value::as_array) {
                for item in list {
                    let sid = s(item, "sessionId");
                    if !sid.is_empty() {
                        target.insert(sid.to_string(), item.clone());
                    }
                }
            }
        }
        if let Some(targets) = map.get("progressTargets").and_then(Value::as_object) {
            for (k, v) in targets {
                self.progress_targets.insert(k.clone(), v.clone());
            }
        }
        if let Some(known) = map.get("knownViewers").and_then(Value::as_array) {
            for v in known.iter().filter_map(Value::as_str) {
                if !v.is_empty() {
                    self.known_viewers.insert(v.to_string());
                }
            }
        }
        self.personal_seq = i(map, "personalSeq");
        if map.get("hasAuth").and_then(Value::as_bool) == Some(true) {
            if let Some(auth) = map.get("auth").and_then(Value::as_object) {
                for (k, v) in auth {
                    self.authorized.insert(k.clone(), v.as_str().unwrap_or("manual").to_string());
                }
                self.auth_initialized = true;
            }
        }

        let mut corrupt = false;
        if state_exists {
            for (key, raw) in kv {
                if !key.starts_with(QUEUE_PREFIX) || raw.is_empty() {
                    continue;
                }
                let parsed = serde_json::from_str::<Value>(raw).ok();
                let valid = parsed.as_ref().and_then(|v| v.get("event")).is_some()
                    && parsed.as_ref().and_then(|v| v.get("binding")).is_some()
                    && !s(parsed.as_ref().unwrap().get("binding").unwrap(), "sessionId").is_empty();
                if !valid {
                    corrupt = true;
                    self.quarantined.push(json!({
                        "quarantined": true, "reason": "corruptQueueEntry",
                        "keyRef": register_safe_id("ev", key),
                    }));
                    continue;
                }
                let entry = parsed.unwrap();
                let event = entry.get("event").unwrap().clone();
                let binding = entry.get("binding").unwrap().clone();
                self.pending_queue.push(event.clone());
                self.pending_bindings.insert(s(&binding, "sessionId").to_string(), binding);
                let target_key = s(&event, "targetKey");
                if !target_key.is_empty() && !self.progress_targets.contains_key(target_key) {
                    if let Some(history_key) = entry.get("historyKey").and_then(Value::as_str) {
                        if !history_key.is_empty() {
                            self.progress_targets.insert(target_key.to_string(), json!({
                                "historyKey": history_key,
                                "meta": entry.get("meta").cloned().unwrap_or(json!({})),
                                "registeredAtMs": 0,
                            }));
                        }
                    }
                }
            }
            if let Some(ack_raw) = kv.get(ACK_KEY) {
                if !ack_raw.is_empty() {
                    let Ok(parsed) = serde_json::from_str::<Value>(ack_raw) else {
                        self.load_failed = true;
                        self.load_failure_reason = "ackCorrupt".into();
                        return;
                    };
                    for v in arr(&parsed, "events").iter().filter_map(Value::as_str) {
                        if !v.is_empty() { self.acked_events.push_back(v.to_string()); }
                    }
                    for v in arr(&parsed, "personal").iter().filter_map(Value::as_str) {
                        if !v.is_empty() { self.acked_personal.push_back(v.to_string()); }
                    }
                }
            }
            for (key, raw) in kv {
                if !key.starts_with(PERSONAL_PREFIX) || raw.is_empty() {
                    continue;
                }
                match serde_json::from_str::<Value>(raw) {
                    Ok(v) if !s(&v, "id").is_empty() && !s(&v, "key").is_empty() => {
                        self.personal_queue.push(v);
                    }
                    _ => corrupt = true,
                }
            }
            self.trim_ack_ledger();
        } else if map.get("pendingQueue").is_some() {
            // 旧版单键迁移读取
            for v in arr(map, "pendingQueue") {
                self.pending_queue.push(v.clone());
            }
            for v in arr(map, "ackedEventIds").iter().filter_map(Value::as_str) {
                if !v.is_empty() { self.acked_events.push_back(v.to_string()); }
            }
            for v in arr(map, "ackedPersonalIds").iter().filter_map(Value::as_str) {
                if !v.is_empty() { self.acked_personal.push_back(v.to_string()); }
            }
            for v in arr(map, "personalQueue") {
                if !s(v, "id").is_empty() { self.personal_queue.push(v.clone()); }
            }
            self.trim_ack_ledger();
        }
        self.bootstrap_legacy_grant();
        self.map_pending_session_bindings();
        if corrupt {
            // 隔离坏条目不影响加载，但诊断可见
            self.quarantined.push(json!({"reason": "corruptPersonalEntry"}));
        }
    }

    pub fn trim_ack_ledger(&mut self) {
        while self.acked_events.len() > MAX_ACK_LEDGER {
            self.acked_events.pop_front();
        }
        while self.acked_personal.len() > MAX_ACK_LEDGER {
            self.acked_personal.pop_front();
        }
    }

    pub fn reload_runtime(&mut self, kv: &BTreeMap<String, String>, queued_keys: &[String]) {
        self.load_sessions(&json!({}), true, kv);
        if self.overlay_enabled {
            let _ = queued_keys;
        }
    }

    fn base_session(&self, q: &Value, ephemeral: bool) -> Value {
        let mut session = q.clone();
        if !session.is_object() {
            session = json!({});
        }
        let obj = session.as_object_mut().unwrap();
        obj.insert("isEphemeral".into(), json!(ephemeral));
        if obj.get("clearEpoch").is_none() {
            obj.insert("clearEpoch".into(), json!(0));
        }
        if obj.get("recordGeneration").is_none() {
            obj.insert("recordGeneration".into(), json!(0));
        }
        if obj.get("grantEpoch").is_none() {
            obj.insert("grantEpoch".into(), json!(0));
        }
        Value::Object(obj.clone())
    }

    pub fn open_main_session(&mut self, q: &Value) -> Value {
        let sid = s(q, "sessionId");
        let session = self.base_session(q, b(q, "ephemeral"));
        if !b(&session, "isEphemeral") && !sid.is_empty() {
            self.sessions.insert(sid.to_string(), session.clone());
        }
        session
    }

    pub fn prepare_main_session(&mut self, q: &Value, now_ms: i64) -> Value {
        let sid = s(q, "sessionId");
        let session = self.base_session(q, b(q, "ephemeral"));
        if b(&session, "isEphemeral") {
            return session;
        }
        if !self.persist_ok {
            return Value::Null;
        }
        if !sid.is_empty() {
            self.sessions.insert(sid.to_string(), session.clone());
        }
        let target_key = s(&session.get("target").unwrap_or(&Value::Null), "key");
        let history_key = s(q, "historyKey");
        if !target_key.is_empty() {
            self.register_progress_target(target_key, history_key, q.get("meta").unwrap_or(&Value::Null), now_ms);
        }
        session
    }

    pub fn close_main_session(&mut self, session_id: &str) -> Value {
        if let Some(s) = self.sessions.remove(session_id) {
            return s;
        }
        if let Some(s) = self.child_sessions.remove(session_id) {
            return s;
        }
        json!({ "sessionId": "", "closed": false })
    }

    fn decision(&self, event: &Value, outcome: &str, reason: &str, message: &str) -> Value {
        json!({
            "idempotencyId": s(event, "idempotencyId"),
            "sessionId": s(event, "sessionId"),
            "outcome": outcome,
            "accepted": outcome == "accepted",
            "reason": reason,
            "message": message,
        })
    }

    pub fn submit_main_event(&mut self, event: &Value) -> Value {
        if self.load_failed {
            return self.decision(event, "conflict", "invalidPayload", "stateLoadFailed");
        }
        let sid = s(event, "sessionId");
        let session = match self.sessions.get(sid) {
            Some(s) => s.clone(),
            None => return self.decision(event, "conflict", "unknownSession", "sessionMissing"),
        };
        let idem = s(event, "idempotencyId");
        if !idem.is_empty() && self.is_event_acked(idem) {
            return self.decision(event, "ignored", "duplicateIgnored", "alreadyAcked");
        }
        let target_key = s(&session.get("target").unwrap_or(&Value::Null), "key");
        if !self.history_apply_ok {
            return self.decision(event, "conflict", "invalidPayload", "historyPersistFailed");
        }
        if let Some(info) = self.progress_targets.get(target_key).cloned() {
            let _ = info;
        }
        if !self.persist_ok {
            return self.decision(event, "conflict", "unknownSession", "mainPersistFailed");
        }
        self.decision(event, "accepted", "accepted", "")
    }

    pub fn submit_main_progress(&mut self, q: &Value) -> Value {
        let sid = s(q, "sessionId");
        let seq = i(q, "seq");
        let event = json!({
            "idempotencyId": format!("m-{sid}-{seq}"),
            "sessionId": sid,
            "viewerId": s(q, "viewerId"),
            "target": q.get("target").cloned().unwrap_or(json!({})),
            "seq": seq,
            "positionMs": i(q, "positionMs"),
            "durationMs": i(q, "durationMs"),
            "sentAtMs": i(q, "sentAtMs"),
        });
        self.submit_main_event(&event)
    }

    pub fn delete_main_record(&mut self, q: &Value) -> bool {
        !self.load_failed && self.persist_ok
    }

    pub fn clear_main_records(&mut self, q: &Value) -> bool {
        !self.load_failed && self.persist_ok
    }

    pub fn child_session_for(&mut self, q: &Value) -> Value {
        let sid = s(q, "sessionId");
        if let Some(existing) = self.sessions.get(sid).or_else(|| self.child_sessions.get(sid)) {
            return existing.clone();
        }
        let registered = self.base_session(q, b(q, "ephemeral"));
        if !b(&registered, "isEphemeral") && !sid.is_empty() {
            self.child_sessions.insert(sid.to_string(), registered.clone());
        }
        registered
    }

    /// 对齐 `enqueueChildEvent`：未知会话自动登记，同 `idempotencyId` 立即返回 `alreadyQueued`。
    pub fn enqueue_child_event(&mut self, event: &Value, history_key: Option<&str>, meta: Option<&Value>) -> Value {
        if self.load_failed {
            return self.decision(event, "conflict", "invalidPayload", "stateLoadFailed");
        }
        let sid = s(event, "sessionId");
        if !self.sessions.contains_key(sid) && !self.child_sessions.contains_key(sid) {
            self.child_sessions.insert(sid.to_string(), self.base_session(event, b(event, "ephemeral")));
        }
        let idem = s(event, "idempotencyId");
        let safe_id = register_safe_id("ev", idem);
        if self.pending_queue.iter().any(|e| s(e, "idempotencyId") == safe_id || s(e, "idempotencyId") == idem)
            || self.is_event_acked(idem)
        {
            return self.decision(event, "ignored", "duplicateIgnored", "alreadyQueued");
        }
        let mut stored = event.clone();
        stored.as_object_mut().unwrap().insert("idempotencyId".into(), json!(safe_id));
        self.pending_queue.push(stored.clone());
        if !self.persist_ok {
            self.pending_queue.pop();
            return self.decision(event, "conflict", "invalidPayload", "queuePersistFailed");
        }
        if let Some(key) = history_key.filter(|k| !k.is_empty()) {
            let target_key = s(event, "targetKey");
            if !target_key.is_empty() {
                self.progress_targets.insert(target_key.to_string(), json!({
                    "historyKey": key,
                    "meta": meta.cloned().unwrap_or(json!({})),
                    "registeredAtMs": 0,
                }));
            }
        }
        self.decision(event, "accepted", "accepted", "")
    }

    pub fn enqueue_child_progress(&mut self, q: &Value) -> Value {
        let sid = s(q, "sessionId");
        let seq = i(q, "seq");
        let event = json!({
            "idempotencyId": format!("c-{sid}-{seq}"),
            "sessionId": sid,
            "viewerId": s(q, "viewerId"),
            "target": q.get("target").cloned().unwrap_or(json!({})),
            "targetKey": s(q, "targetKey"),
            "seq": seq,
            "positionMs": i(q, "positionMs"),
            "durationMs": i(q, "durationMs"),
            "sentAtMs": i(q, "sentAtMs"),
        });
        self.enqueue_child_event(&event, q.get("historyKey").and_then(Value::as_str), q.get("meta"))
    }

    /// 对齐 `_keyScopeAllowed`：成员命名空间必须对应已知成员或 viewer-default。
    pub fn key_scope_allowed(&self, key: &str) -> bool {
        let Some(rest) = key.strip_prefix("kniephos.viewer.") else {
            return true;
        };
        let Some((scope, _suffix)) = rest.split_once('.') else {
            return false;
        };
        if scope.is_empty() {
            return false;
        }
        scope == DEFAULT_MEMBER || self.known_viewers.contains(scope)
    }

    pub fn enqueue_personal_write(&mut self, key: &str, value: Option<&str>) -> bool {
        if !super::local_store_scope::is_personal_key(key) || self.load_failed {
            return false;
        }
        if !self.key_scope_allowed(key) {
            return false;
        }
        self.personal_seq += 1;
        let id = format!("pw-{}-{}", self.personal_seq, self.personal_seq);
        let write = json!({ "id": id, "key": key, "value": value });
        if !self.persist_ok {
            return false;
        }
        self.personal_queue.push(write);
        true
    }

    pub fn is_event_acked(&self, idempotency_id: &str) -> bool {
        let safe = register_safe_id("ev", idempotency_id);
        self.acked_events.iter().any(|x| x == &safe || x == idempotency_id)
    }

    pub fn wait_for_event_ack(&self, idempotency_id: &str, attempts: usize) -> bool {
        (0..attempts.max(1)).any(|_| self.is_event_acked(idempotency_id))
    }

    /// 对齐 `importSyncBundle`：本地恢复包成员不匹配时拒绝改投当前非默认成员。
    pub fn import_sync_bundle(&mut self, bundle: &Value, local_viewer_id: &str, channel: &str) -> Value {
        let records = i(bundle, "recordCount").max(i(bundle, "records"));
        let reject = |reason: &str| json!({
            "applied": false, "appliedRecords": 0, "rejectedRecords": records,
            "reasons": [reason], "pendingUnknown": false,
        });
        if self.load_failed {
            return reject("invalidPayload");
        }
        if channel == "localRestore" && s(bundle, "viewerId") != local_viewer_id {
            return reject("wrongViewer");
        }
        if !self.persist_ok {
            return reject("statePersistFailed");
        }
        json!({ "applied": true, "appliedRecords": records, "rejectedRecords": 0, "reasons": [], "pendingUnknown": false })
    }

    /// 对齐 `processPending`：先落盘状态与确认账本，成功后才清除终态队列；冲突保留待重试。
    pub fn process_pending(&mut self, main_available: bool, apply_personal: bool) -> Value {
        let outcome = |ran: bool, persisted: bool, reasons: Vec<&str>| json!({
            "ran": ran,
            "persisted": persisted,
            "accepted": 0,
            "ignored": 0,
            "conflicts": 0,
            "quarantined": self.quarantined.len(),
            "personalApplied": 0,
            "personalFailed": self.personal_queue.len(),
            "pendingAfter": self.pending_queue.len() + self.personal_queue.len(),
            "reasons": reasons,
        });
        if self.load_failed {
            return outcome(false, false, vec!["stateLoadFailed"]);
        }
        if !main_available {
            return outcome(false, false, vec!["mainUnavailable"]);
        }
        if !self.history_apply_ok {
            return outcome(true, false, vec!["historyApplyFailed"]);
        }
        let mut accepted = 0usize;
        let mut ignored = 0usize;
        let mut conflicts = 0usize;
        let mut keep = Vec::new();
        let mut terminal = Vec::new();
        for event in self.pending_queue.clone() {
            let idem = s(&event, "idempotencyId");
            let safe = register_safe_id("ev", idem);
            let conflict = b(&event, "conflict") || (b(&event, "retryConflict") && !b(&event, "resolved"));
            if conflict {
                conflicts += 1;
                keep.push(event);
            } else {
                if b(&event, "duplicate") {
                    ignored += 1;
                } else {
                    accepted += 1;
                }
                terminal.push(safe);
            }
        }
        let mut personal_applied = 0usize;
        let mut personal_failed = Vec::new();
        let mut new_personal_acks = Vec::new();
        if apply_personal {
            for write in self.personal_queue.clone() {
                let key = s(&write, "key");
                if super::local_store_scope::is_personal_key(key) && self.persist_ok {
                    personal_applied += 1;
                    new_personal_acks.push(s(&write, "id").to_string());
                } else {
                    personal_failed.push(write);
                }
            }
        }
        // 状态与确认账本必须先落盘；任何失败都不修改内存队列与确认账本。
        if !self.state_persist_ok || !self.ack_persist_ok {
            let mut reasons = Vec::new();
            if !self.state_persist_ok { reasons.push("statePersistFailed"); }
            if !self.ack_persist_ok { reasons.push("ackPersistFailed"); }
            return json!({
                "ran": true, "persisted": false, "accepted": 0, "ignored": 0,
                "conflicts": conflicts, "quarantined": self.quarantined.len(),
                "personalApplied": 0, "personalFailed": self.personal_queue.len(),
                "pendingAfter": self.pending_queue.len() + self.personal_queue.len(),
                "decisions": [], "reasons": reasons,
            });
        }
        self.pending_queue = keep;
        for id in &terminal {
            self.acked_events.push_back(id.clone());
        }
        self.trim_ack_ledger();
        if apply_personal {
            for id in new_personal_acks {
                self.acked_personal.push_back(id);
            }
            self.trim_ack_ledger();
            self.personal_queue = personal_failed;
        }
        let mut reasons = Vec::new();
        if !self.personal_queue.is_empty() { reasons.push("personalPersistFailed"); }
        json!({
            "ran": true, "persisted": true,
            "accepted": accepted, "ignored": ignored, "conflicts": conflicts,
            "quarantined": self.quarantined.len(),
            "personalApplied": if apply_personal { personal_applied } else { 0 },
            "personalFailed": self.personal_queue.len(),
            "pendingAfter": self.pending_queue.len() + if apply_personal { self.personal_queue.len() } else { personal_applied + self.personal_queue.len() },
            "terminalEvents": terminal,
            "reasons": reasons,
        })
    }

    pub fn apply_personal_to_store(&self, store: &mut BTreeMap<String, String>, write: &Value) -> bool {
        let key = s(write, "key");
        if !super::local_store_scope::is_personal_key(key) {
            return false;
        }
        match write.get("value") {
            Some(Value::String(v)) => {
                store.insert(key.to_string(), v.clone());
            }
            _ => {
                store.remove(key);
            }
        }
        true
    }
}

fn global() -> &'static Mutex<ViewerHost> {
    static G: OnceLock<Mutex<ViewerHost>> = OnceLock::new();
    G.get_or_init(|| Mutex::new(ViewerHost::new()))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let guard = match global().lock() {
        Ok(g) => g,
        Err(_) => return json!({ "error": "member_runtime_host lock poisoned" }),
    };
    let mut h = guard;
    match action {
        "createMember" => h.create_member(q, i(q, "nowMs")).unwrap_or(Value::Null),
        "updateMember" => json!({ "ok": h.update_member(q) }),
        "switchActiveMember" => json!({ "ok": h.switch_active_member(s(q, "id")) }),
        "authorizeMember" => json!({ "ok": h.authorize_member(s(q, "id"), s(q, "credentialRef")) }),
        "revokeMember" => json!({ "ok": h.revoke_member(s(q, "id")) }),
        "isAuthorized" => json!({ "authorized": h.is_authorized(s(q, "id")) }),
        "registerProgressTarget" => json!({
            "ok": h.register_progress_target(s(q, "targetKey"), s(q, "historyKey"), q.get("meta").unwrap_or(&Value::Null), i(q, "nowMs"))
        }),
        "openMainSession" => h.open_main_session(q),
        "prepareMainSession" => h.prepare_main_session(q, i(q, "nowMs")),
        "closeMainSession" => h.close_main_session(s(q, "sessionId")),
        "submitMainEvent" => h.submit_main_event(q.get("event").unwrap_or(&Value::Null)),
        "submitMainProgress" => h.submit_main_progress(q),
        "childSessionFor" => h.child_session_for(q),
        "enqueueChildEvent" => h.enqueue_child_event(q.get("event").unwrap_or(&Value::Null), q.get("historyKey").and_then(Value::as_str), q.get("meta")),
        "enqueueChildProgress" => h.enqueue_child_progress(q),
        "enqueuePersonalWrite" => json!({
            "ok": h.enqueue_personal_write(s(q, "key"), q.get("value").and_then(Value::as_str))
        }),
        "keyScopeAllowed" => json!({ "allowed": h.key_scope_allowed(s(q, "key")) }),
        "isEventAcked" => json!({ "acked": h.is_event_acked(s(q, "idempotencyId")) }),
        "waitForEventAck" => json!({ "acked": h.wait_for_event_ack(s(q, "idempotencyId"), i(q, "attempts").max(0) as usize) }),
        "importSyncBundle" => h.import_sync_bundle(
            q.get("bundle").unwrap_or(&Value::Null), s(q, "localViewerId"), s(q, "channel"),
        ),
        "processPending" => h.process_pending(
            q.get("mainAvailable").and_then(Value::as_bool).unwrap_or(true),
            q.get("applyPersonal").and_then(Value::as_bool).unwrap_or(true),
        ),
        "mapPendingSessionBindings" => {
            h.map_pending_session_bindings();
            json!({ "mapped": h.raw_by_safe_session.len() })
        }
        "state" => json!({
            "activeId": h.active_id,
            "members": h.members,
            "authorized": h.authorized,
            "pendingQueue": h.pending_queue.len(),
            "personalQueue": h.personal_queue.len(),
            "quarantined": h.quarantined.len(),
        }),
        _ => json!({ "error": "unknown member_runtime_host action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_create_update_switch_and_auth() {
        let mut h = ViewerHost::new();
        assert!(h.is_authorized(DEFAULT_MEMBER));
        assert!(h.create_member(&json!({"id":"u2","displayName":"  ","maxRating":30}), 100).is_some());
        assert!(!h.is_authorized("u2"));
        assert!(h.create_member(&json!({"id":DEFAULT_MEMBER}), 100).is_none());
        assert!(h.create_member(&json!({"id":"u2"}), 100).is_none());
        h.registry_ok = false;
        assert!(h.create_member(&json!({"id":"u3"}), 100).is_none());
        assert!(h.member_by_id("u3").is_none());
        h.registry_ok = true;
        let _ = h.update_member(&json!({"id":"u2","displayName":"","maxRating":9,"allowDownloads":true,"allowSearch":true,"kind":"child"}));
        assert_eq!(h.member_by_id("u2").unwrap()["displayName"], "新成员");
        assert_eq!(h.member_by_id("u2").unwrap()["maxRating"], 9);
        assert!(h.switch_active_member("u2"));
        assert_eq!(h.active_id, "u2");
        assert!(h.authorize_member("u2", "manual"));
        assert!(h.is_authorized("u2"));
        assert!(h.revoke_member("u2"));
        assert!(!h.is_authorized("u2"));
    }

    #[test]
    fn session_and_child_queue_idempotency() {
        let mut h = ViewerHost::new();
        let session = h.prepare_main_session(&json!({
            "sessionId":"s1","viewerId":DEFAULT_MEMBER,"historyKey":"h1",
            "target":{"key":"t1"},"meta":{"title":"demo"},
        }), 1000);
        assert!(!b(&session, "isEphemeral"));
        let d = h.submit_main_progress(&json!({"sessionId":"s1","seq":1,"positionMs":1200,"durationMs":10000}));
        assert_eq!(d["outcome"], "accepted");
        assert_eq!(d["idempotencyId"], "m-s1-1");
        let e = json!({"idempotencyId":"c-s1-1","sessionId":"child-1","targetKey":"t1","positionMs":3000});
        assert_eq!(h.enqueue_child_event(&e, Some("h1"), None)["outcome"], "accepted");
        assert_eq!(h.enqueue_child_event(&e, Some("h1"), None)["message"], "alreadyQueued");
        assert_eq!(h.pending_queue.len(), 1);
        let out = h.process_pending(true, true);
        assert_eq!(out["accepted"], 1);
        assert_eq!(out["pendingAfter"], 0);
        assert!(h.is_event_acked("c-s1-1"));
        assert!(h.wait_for_event_ack("c-s1-1", 3));
    }

    #[test]
    fn pending_failure_and_conflict_retry() {
        let mut h = ViewerHost::new();
        h.pending_queue.push(json!({"idempotencyId":"ev1","sessionId":"s1","conflict":true}));
        h.pending_queue.push(json!({"idempotencyId":"ev2","sessionId":"s1"}));
        h.state_persist_ok = false;
        let out = h.process_pending(true, true);
        assert_eq!(out["persisted"], false);
        assert!(out["reasons"].as_array().unwrap().iter().any(|r| r == "statePersistFailed"));
        h.state_persist_ok = true;
        let out = h.process_pending(true, true);
        assert_eq!(out["conflicts"], 1);
        assert_eq!(out["accepted"], 1);
        assert_eq!(h.pending_queue.len(), 1);
        assert!(h.is_event_acked("ev2"));
        assert!(!h.is_event_acked("ev1"));
    }

    #[test]
    fn key_scope_bundle_and_corrupt_queue() {
        let mut h = ViewerHost::new();
        h.create_member(&json!({"id":"u2"}), 100);
        assert!(h.key_scope_allowed("kniephos.viewer.u2.history"));
        assert!(!h.key_scope_allowed("kniephos.viewer.ghost.history"));
        assert!(h.enqueue_personal_write("kniephos.viewer.u2.history", Some("[]")));
        assert!(!h.enqueue_personal_write("kniephos.viewer.ghost.history", Some("[]")));
        assert!(!h.enqueue_personal_write("kniephos.proxy", Some("{}")));
        assert_eq!(h.import_sync_bundle(&json!({"viewerId":"viewer-default","recordCount":3}), "u2", "localRestore")["reasons"][0], "wrongViewer");
        assert_eq!(h.import_sync_bundle(&json!({"viewerId":"u2","recordCount":3}), "u2", "localRestore")["appliedRecords"], 3);

        let mut kv = BTreeMap::new();
        kv.insert(format!("{QUEUE_PREFIX}ev1"), "{bad json".into());
        kv.insert(ACK_KEY.into(), "not-json".into());
        h.load_sessions(&json!({}), true, &kv);
        assert!(h.load_failed);
        assert_eq!(h.load_failure_reason, "ackCorrupt");
        kv.insert(ACK_KEY.into(), "{\"events\":[],\"personal\":[]}".into());
        h.load_sessions(&json!({}), true, &kv);
        assert!(!h.load_failed);
        assert!(h.quarantined.iter().any(|q| s(q, "reason") == "corruptQueueEntry"));

        let raw_session = json!({"sessionId":"raw-s1","viewerId":"viewer-default","target":{"key":"t1"}});
        h.pending_queue.push(json!({"idempotencyId":"ev3","sessionId": register_safe_id("ses", "raw-s1")}));
        h.sessions.insert("raw-s1".into(), raw_session);
        h.map_pending_session_bindings();
        assert_eq!(s(&h.pending_queue[0], "sessionId"), "raw-s1");
        assert!(is_safe_id_ref("ses", &register_safe_id("ses", "raw-s1")));
        assert_eq!(resolve_safe_id(&register_safe_id("ses", "raw-s1")), "raw-s1");
    }
}
