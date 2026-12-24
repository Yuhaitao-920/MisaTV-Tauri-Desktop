//! 成员进度合并、世代与历史增量应用决策（对齐上游
//! `services/viewer/progress_merge.dart` 与
//! `services/viewer/history_progress_applier.dart`）。
//!
//! 关键约束：
//! - 版本 `HistorySyncVersion(updatedAt, eventId)` 字典序比较，删除/清空墓碑优先，
//!   事件版本不晚于墓碑时绝不复活记录；
//! - `generationOf` 取记录与墓碑的最大 recordGeneration，会话世代不匹配拒绝写入；
//! - 删除后未明确重播（explicitReplay）不授予写入权；
//! - 旧整表快照按 LWW 合并，以较新版本为准，绝不整表覆盖主窗口更新值；
//! - 导出/导入只含授权代次，不含凭据或会话密钥。

use std::collections::BTreeMap;

use serde_json::{json, Value};

#[derive(Clone, Debug, Default)]
pub struct ProgressMergeState {
    pub records: BTreeMap<String, Value>,
    pub tombstones: BTreeMap<String, Value>,
    pub clear_version: Option<Value>,
    pub grants: BTreeMap<String, Value>,
    pub writer_sessions: BTreeMap<String, String>,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

pub fn version_of(updated_at: i64, event_id: &str) -> Value {
    json!({ "updatedAt": updated_at, "eventId": event_id })
}

pub fn compare_version(a: &Value, b: &Value) -> i32 {
    let at_a = i(a, "updatedAt");
    let at_b = i(b, "updatedAt");
    if at_a != at_b { return if at_a > at_b { 1 } else { -1 }; }
    let id_a = s(a, "eventId");
    let id_b = s(b, "eventId");
    if id_a == id_b { 0 } else if id_a > id_b { 1 } else { -1 }
}

impl ProgressMergeState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn copy_with(&self) -> Self {
        self.clone()
    }

    pub fn try_from_json(v: &Value) -> Self {
        let mut st = Self::new();
        for (k, val) in v.get("records").and_then(Value::as_object).into_iter().flatten() {
            st.records.insert(k.clone(), val.clone());
        }
        for (k, val) in v.get("tombstones").and_then(Value::as_object).into_iter().flatten() {
            st.tombstones.insert(k.clone(), val.clone());
        }
        st.clear_version = v.get("clearVersion").filter(|x| !x.is_null()).cloned();
        for (k, val) in v.get("grants").and_then(Value::as_object).into_iter().flatten() {
            st.grants.insert(k.clone(), val.clone());
        }
        for (k, val) in v.get("writerSessions").and_then(Value::as_object).into_iter().flatten() {
            if let Some(x) = val.as_str() { st.writer_sessions.insert(k.clone(), x.to_string()); }
        }
        st
    }

    pub fn to_json(&self) -> Value {
        json!({
            "records": self.records,
            "tombstones": self.tombstones,
            "clearVersion": self.clear_version,
            "grants": self.grants,
            "writerSessions": self.writer_sessions,
        })
    }

    pub fn generation_of(&self, key: &str) -> i64 {
        self.records.get(key).map(|r| i(r, "recordGeneration")).unwrap_or(0)
            .max(self.tombstones.get(key).map(|r| i(r, "recordGeneration")).unwrap_or(0))
    }

    pub fn grant(&mut self, key: &str, session_id: &str, member_id: &str, authorized: bool) {
        self.grants.insert(member_id.to_string(), json!({
            "authorized": authorized,
            "epoch": i(self.grants.get(member_id).unwrap_or(&json!({})), "epoch") + 1,
            "credentialRef": "",
        }));
        if authorized {
            self.writer_sessions.insert(key.to_string(), session_id.to_string());
        }
    }

    pub fn export_state(&self) -> Value {
        json!({ "grants": self.grants })
    }

    pub fn import_state(&mut self, raw: &Value) -> bool {
        let Some(map) = raw.get("grants").and_then(Value::as_object) else { return false; };
        self.grants.clear();
        for (k, v) in map {
            let Some(obj) = v.as_object() else { continue; };
            self.grants.insert(k.clone(), json!({
                "authorized": obj.get("authorized").and_then(Value::as_bool).unwrap_or(false),
                "epoch": obj.get("epoch").and_then(Value::as_i64).unwrap_or(0),
                "credentialRef": "",
            }));
        }
        true
    }

    /// 增量应用一条进度事件：返回决策与（可能更新的）状态。
    pub fn apply_event(&mut self, q: &Value) -> Value {
        let key = s(q, "targetKey");
        let event_id = s(q, "idempotencyId");
        let updated_at = i(q, "updatedAtMs");
        let session_gen = i(q, "sessionGeneration");
        let explicit_replay = q.get("explicitReplay").and_then(Value::as_bool).unwrap_or(false);
        let version = version_of(updated_at, &format!("event:{event_id}"));
        let decision = |outcome: &str, reason: &str| json!({
            "idempotencyId": event_id,
            "sessionId": s(q, "sessionId"),
            "outcome": outcome,
            "reason": reason,
        });

        // 清空墓碑或单条墓碑优先，事件不晚于墓碑绝不复活
        if let Some(clear) = &self.clear_version {
            if compare_version(&version, clear) <= 0 {
                return decision("ignored", "cleared");
            }
        }
        if let Some(tomb) = self.tombstones.get(key) {
            let tv = version_of(i(tomb, "updatedAt"), s(tomb, "eventId"));
            if compare_version(&version, &tv) <= 0 {
                return decision("ignored", "deleted");
            }
        }
        if session_gen != self.generation_of(&key) {
            return decision("ignored", "staleGeneration");
        }
        if !self.records.contains_key(key) && self.tombstones.contains_key(key) && !explicit_replay {
            self.writer_sessions.remove(key);
            return decision("ignored", "replayNotAuthorized");
        }
        let old = self.records.get(key).cloned().unwrap_or(json!({}));
        let old_version = version_of(i(&old, "updatedAt"), s(&old, "eventId"));
        if compare_version(&version, &old_version) <= 0 {
            return decision("ignored", "olderOrDuplicate");
        }
        let position = i(q, "positionMs").max(0);
        let duration = i(q, "durationMs").max(0);
        let keep_limit = i(q, "keepLimit").max(1) as usize;
        let mut next = old.clone();
        if let Some(obj) = next.as_object_mut() {
            obj.insert("updatedAt".into(), json!(updated_at));
            obj.insert("eventId".into(), json!(format!("event:{event_id}")));
            obj.insert("recordGeneration".into(), json!(session_gen + 1));
            obj.insert("positionMs".into(), json!(position));
            obj.insert("durationMs".into(), json!(duration));
            obj.insert("played".into(), json!(i(q, "played").eq(&1) || s(q, "played") == "true"
                || (duration > 0 && position >= duration.saturating_sub(2000))));
        }
        self.records.insert(key.to_string(), next);
        self.writer_sessions.insert(key.to_string(), s(q, "sessionId").to_string());
        while self.records.len() > keep_limit {
            let oldest = self.records.iter()
                .min_by_key(|(_, v)| (i(v, "updatedAt"), s(v, "eventId").to_string()))
                .map(|(k, _)| k.clone());
            match oldest { Some(k) => { self.records.remove(&k); }, None => break }
        }
        decision("accepted", "applied")
    }

    pub fn decisions_of(&self, events: &[Value]) -> Vec<Value> {
        let mut st = self.clone();
        events.iter().map(|e| st.apply_event(e)).collect()
    }

    pub fn undo_of(&self, key: &str) -> Value {
        let Some(rec) = self.records.get(key) else {
            return json!({ "undone": false, "reason": "missing" });
        };
        let v = version_of(i(rec, "updatedAt"), s(rec, "eventId"));
        self.tombstones.get(key).cloned().unwrap_or_else(|| json!({
            "undone": false,
            "reason": "noTombstone",
            "version": v,
        }))
    }

    pub fn clear(&mut self, version: &Value) {
        self.clear_version = Some(version.clone());
        self.records.clear();
        self.writer_sessions.clear();
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = ProgressMergeState::try_from_json(q.get("state").unwrap_or(&json!({})));
    match action {
        "versionOf" => version_of(i(q, "updatedAt"), s(q, "eventId")),
        "compareVersion" => json!({ "cmp": compare_version(q.get("a").unwrap_or(&json!({})), q.get("b").unwrap_or(&json!({}))) }),
        "generationOf" => json!({ "generation": st.generation_of(s(q, "targetKey")) }),
        "applyEvent" => json!({ "decision": st.apply_event(q), "state": st.to_json() }),
        "decisionsOf" => json!({ "decisions": st.decisions_of(q.get("events").and_then(Value::as_array).unwrap_or(&Vec::new())) }),
        "undoOf" => st.undo_of(s(q, "targetKey")),
        "exportState" => st.export_state(),
        "importState" => json!({ "ok": st.import_state(q.get("raw").unwrap_or(&json!({}))) }),
        "clear" => { st.clear(&version_of(i(q, "updatedAt"), s(q, "eventId"))); st.to_json() }
        "copyWith" => st.copy_with().to_json(),
        "toJson" => st.to_json(),
        "tryFromJson" => ProgressMergeState::try_from_json(q.get("state").unwrap_or(q)).to_json(),
        _ => json!({ "error": "unknown viewer_progress_merge_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tombstone_beats_late_event_and_generation_guard() {
        let mut st = ProgressMergeState::new();
        st.apply_event(&json!({"targetKey":"t1","idempotencyId":"e1","updatedAtMs":100,"sessionGeneration":0,"positionMs":1000}));
        assert_eq!(st.generation_of("t1"), 1);
        st.tombstones.insert("t1".into(), version_of(500, "event:del"));
        assert_eq!(st.generation_of("t1"), 1);
        let late = st.apply_event(&json!({"targetKey":"t1","idempotencyId":"e2","updatedAtMs":400,"sessionGeneration":1,"positionMs":2000}));
        assert_eq!(late["reason"], "deleted");
        let newer = st.apply_event(&json!({"targetKey":"t1","idempotencyId":"e3","updatedAtMs":600,"sessionGeneration":1,"positionMs":3000,"explicitReplay":true}));
        assert_eq!(newer["outcome"], "accepted");
    }

    #[test]
    fn lww_and_export_import() {
        let mut st = ProgressMergeState::new();
        st.grant("t1", "s1", "m1", true);
        let exported = st.export_state();
        let mut other = ProgressMergeState::new();
        assert!(other.import_state(&exported));
        assert_eq!(other.grants["m1"]["authorized"], true);
        assert_eq!(compare_version(&version_of(100, "a"), &version_of(100, "b")), -1);
    }
}
