//! 独立成员授权与观看进度合并内核（对齐上游 viewer/progress_merge.dart）。
//!
//! 关键约束：
//! - 会话归属在打开时绑定到成员；合并只看会话绑定的授权代次，不读取当前界面活动成员。
//! - 进度按序号推进，允许用户回拖；绝不按设备时钟、绝不取最大播放位置。
//! - 删除单条提升目标代次并使旧会话写入失效；明确重新播放（replay）才允许重建。
//! - 清空提升成员清空代次，旧队列与旧同步包不能复活旧数据。
//! - 待处理事件只含必要标识与进度，不含原始地址、请求头或令牌。

use std::collections::{HashMap, VecDeque};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SessionMode {
    #[default]
    Normal,
    Temporary,
    Incognito,
}

impl SessionMode {
    pub fn is_ephemeral(self) -> bool {
        self != Self::Normal
    }
    pub fn parse(raw: &str) -> Self {
        match raw {
            "temporary" => Self::Temporary,
            "incognito" => Self::Incognito,
            _ => Self::Normal,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Temporary => "temporary",
            Self::Incognito => "incognito",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Grant {
    pub authorized: bool,
    pub epoch: u64,
    /// 不透明凭据引用；绝不保存凭据原文。
    pub credential_ref: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthorizationRegistry {
    pub grants: HashMap<String, Grant>,
}

impl AuthorizationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn authorize(&mut self, viewer_id: &str, credential_ref: &str) -> Result<u64, String> {
        if credential_ref.trim().is_empty() {
            return Err("credentialRef 不能为空".to_string());
        }
        let prev = self.grants.get(viewer_id).map(|g| g.epoch).unwrap_or(0);
        let epoch = prev.saturating_add(1);
        self.grants.insert(
            viewer_id.to_string(),
            Grant {
                authorized: true,
                epoch,
                credential_ref: credential_ref.to_string(),
            },
        );
        Ok(epoch)
    }

    pub fn revoke(&mut self, viewer_id: &str) -> u64 {
        let prev = self.grants.get(viewer_id).map(|g| g.epoch).unwrap_or(0);
        let epoch = prev.saturating_add(1);
        let cred = self
            .grants
            .get(viewer_id)
            .map(|g| g.credential_ref.clone())
            .unwrap_or_default();
        self.grants.insert(
            viewer_id.to_string(),
            Grant {
                authorized: false,
                epoch,
                credential_ref: cred,
            },
        );
        epoch
    }

    pub fn is_authorized(&self, viewer_id: &str) -> bool {
        self.grants.get(viewer_id).map(|g| g.authorized).unwrap_or(false)
    }

    pub fn epoch_of(&self, viewer_id: &str) -> u64 {
        self.grants.get(viewer_id).map(|g| g.epoch).unwrap_or(0)
    }

    pub fn is_session_valid(&self, session: &PlaybackSession) -> bool {
        self.is_authorized(&session.viewer_id)
            && self.epoch_of(&session.viewer_id) == session.grant_epoch
    }

    pub fn credential_ref_of(&self, viewer_id: &str) -> Option<String> {
        self.grants.get(viewer_id).map(|g| g.credential_ref.clone())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlaybackSession {
    pub viewer_id: String,
    pub grant_epoch: u64,
    pub mode: SessionMode,
    /// 打开会话时的代次（删除/清空后旧会话失效）。
    pub generation: u64,
    pub sequence: u64,
    /// 明确重新播放才允许重建已删除条目。
    pub replay: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgressEntry {
    pub key: String,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub sequence: u64,
    pub generation: u64,
    pub updated_at_ms: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PendingProgressEvent {
    pub viewer_id: String,
    pub key: String,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub sequence: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgressMergeEngine {
    pub auth: AuthorizationRegistry,
    pub entries: HashMap<String, ProgressEntry>,
    pub deleted: HashMap<String, u64>,
    pub generation: u64,
    pub clear_generation: u64,
    pub pending: VecDeque<PendingProgressEvent>,
    #[serde(default = "default_max_pending")]
    pub max_pending: usize,
}

fn default_max_pending() -> usize {
    200
}

impl ProgressMergeEngine {
    pub fn new() -> Self {
        Self {
            max_pending: 200,
            ..Self::default()
        }
    }

    pub fn open_session(
        &self,
        viewer_id: &str,
        mode: SessionMode,
        sequence: u64,
        replay: bool,
    ) -> PlaybackSession {
        PlaybackSession {
            viewer_id: viewer_id.to_string(),
            grant_epoch: self.auth.epoch_of(viewer_id),
            mode,
            generation: self.generation,
            sequence,
            replay,
        }
    }

    /// 按序号推进写入；允许回拖；不按设备时钟取最大播放位置。
    pub fn apply(
        &mut self,
        session: &PlaybackSession,
        key: &str,
        position_ms: i64,
        duration_ms: i64,
        now_ms: i64,
    ) -> bool {
        if session.mode.is_ephemeral() || !self.auth.is_session_valid(session) {
            return false;
        }
        if session.generation < self.clear_generation {
            return false;
        }
        if let Some(&deleted_gen) = self.deleted.get(key) {
            if deleted_gen > session.generation && !session.replay {
                return false;
            }
        }
        if let Some(existing) = self.entries.get(key) {
            // 按序号推进，旧会话/乱序事件不得覆盖新进度；允许同一会话内回拖。
            if session.sequence < existing.sequence || existing.generation > session.generation {
                return false;
            }
            if session.sequence == existing.sequence && position_ms > existing.position_ms {
                // 同序号不允许「取最大」，只保留先到达值。
                return false;
            }
        }
        let pos = position_ms.max(0);
        let dur = duration_ms.max(0);
        self.entries.insert(
            key.to_string(),
            ProgressEntry {
                key: key.to_string(),
                position_ms: pos,
                duration_ms: dur,
                sequence: session.sequence,
                generation: session.generation,
                updated_at_ms: now_ms,
            },
        );
        self.push_pending(PendingProgressEvent {
            viewer_id: session.viewer_id.clone(),
            key: key.to_string(),
            position_ms: pos,
            duration_ms: dur,
            sequence: session.sequence,
        });
        true
    }

    fn push_pending(&mut self, ev: PendingProgressEvent) {
        let cap = self.max_pending.max(1);
        self.pending.push_back(ev);
        while self.pending.len() > cap {
            self.pending.pop_front();
        }
    }

    pub fn take_pending(&mut self, limit: usize) -> Vec<PendingProgressEvent> {
        let n = limit.min(self.pending.len());
        self.pending.drain(..n).collect()
    }

    pub fn delete(&mut self, key: &str) {
        self.generation = self.generation.saturating_add(1);
        self.entries.remove(key);
        self.deleted.insert(key.to_string(), self.generation);
    }

    pub fn clear(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.clear_generation = self.generation;
        self.entries.clear();
        self.deleted.clear();
        self.pending.clear();
    }

    pub fn position_of(&self, key: &str) -> Option<i64> {
        self.entries.get(key).map(|e| e.position_ms)
    }
}

/// 上游 services/viewer/progress_merge.dart 同步包因果字段归一化：
/// `writerSessionId` / `sessionLastSeq` / `appliedEventIds` / `exportedAtMs` /
/// `lastClearedAtMs` / `deletedBySessionId` / `deletionToken` / `explicitReplayOf`。
/// 写入端时钟（exportedAtMs / updatedAtMs）只作审计展示，绝不参与合并裁决。
pub fn sync_payload_decision(payload: &serde_json::Value) -> serde_json::Value {
    use serde_json::{json, Value};
    let strv = |k: &str| payload.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let intv = |k: &str| payload.get(k).and_then(Value::as_i64).unwrap_or(0);
    let writer_session_id = strv("writerSessionId");
    let deleted_by_session_id = strv("deletedBySessionId");
    let target_key = strv("targetKey");
    let exported_at_ms = intv("exportedAtMs");
    let last_cleared_at_ms = intv("lastClearedAtMs").max(0);
    let updated_at_ms = intv("updatedAtMs");
    let record_generation = intv("recordGeneration").max(0);
    let deleted_at_ms = intv("deletedAtMs").max(0);
    let clear_epoch = intv("clearEpoch").max(0);
    let explicit_replay_of = strv("explicitReplayOf");

    let session_last_seq = payload.get("sessionLastSeq").and_then(Value::as_i64)
        .or_else(|| payload.get("sessionLastSeq").and_then(Value::as_object)
            .and_then(|m| m.get(&writer_session_id)).and_then(Value::as_i64))
        .unwrap_or(0);
    let applied_event_ids: Vec<String> = payload.get("appliedEventIds")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let event_id = strv("eventId");
    let duplicate = !event_id.is_empty() && applied_event_ids.iter().any(|x| x == &event_id);

    // 上游 RecordTombstone.token：显式 deletionToken 优先，否则对 6 元组做稳定 sha256。
    let deletion_token = {
        let explicit = strv("deletionToken");
        if !explicit.is_empty() {
            explicit
        } else {
            let canonical = json!([
                "tomb", target_key, record_generation, deleted_at_ms, deleted_by_session_id, clear_epoch
            ]).to_string();
            format!("tomb-{}", &super::viewer_identity::sha256_hex(&canonical)[..24])
        }
    };
    let stale_clear = last_cleared_at_ms > 0 && deleted_at_ms > 0 && deleted_at_ms < last_cleared_at_ms;

    let (eligible, reason) = if writer_session_id.is_empty() {
        (false, "missingWriterSessionId")
    } else if duplicate {
        (false, "duplicateAppliedEvent")
    } else if stale_clear {
        (false, "beforeLastClearedAtMs")
    } else if !explicit_replay_of.is_empty() && explicit_replay_of != deletion_token {
        (false, "replayTokenMismatch")
    } else {
        (true, "ok")
    };
    json!({
        "eligible": eligible,
        "reason": reason,
        "writerSessionId": writer_session_id,
        "deletedBySessionId": deleted_by_session_id,
        "deletionToken": deletion_token,
        "explicitReplayOf": explicit_replay_of,
        "sessionLastSeq": session_last_seq,
        "appliedEventIds": applied_event_ids,
        "exportedAtMs": exported_at_ms,
        "updatedAtMs": updated_at_ms,
        "lastClearedAtMs": last_cleared_at_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorization_epoch_guards_session() {
        let mut engine = ProgressMergeEngine::new();
        let e1 = engine.auth.authorize("m1", "ref-1").unwrap();
        let s = engine.open_session("m1", SessionMode::Normal, 1, false);
        assert_eq!(s.grant_epoch, e1);
        assert!(engine.auth.is_session_valid(&s));
        engine.auth.revoke("m1");
        assert!(!engine.auth.is_session_valid(&s));
        assert!(!engine.apply(&s, "k", 100, 1000, 10));
        assert!(engine.auth.authorize("m1", "ref-2").unwrap() > e1);
    }

    #[test]
    fn progress_advances_by_sequence_and_allows_rewind() {
        let mut engine = ProgressMergeEngine::new();
        engine.auth.authorize("m1", "ref").unwrap();
        let s1 = engine.open_session("m1", SessionMode::Normal, 1, false);
        assert!(engine.apply(&s1, "k", 5000, 10000, 100));
        let s2 = engine.open_session("m1", SessionMode::Normal, 2, false);
        assert!(engine.apply(&s2, "k", 2000, 10000, 200));
        assert_eq!(engine.position_of("k"), Some(2000));
        // 旧序号不可覆盖
        assert!(!engine.apply(&s1, "k", 9000, 10000, 300));
        assert_eq!(engine.position_of("k"), Some(2000));
        // 同序号不允许取最大
        let s2b = engine.open_session("m1", SessionMode::Normal, 2, false);
        assert!(!engine.apply(&s2b, "k", 9000, 10000, 400));
        assert_eq!(engine.position_of("k"), Some(2000));
        // 待处理事件不含 URL / token
        let ev = engine.take_pending(10);
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0].sequence, 1);
        assert_eq!(ev[1].sequence, 2);
    }

    #[test]
    fn delete_and_clear_invalidate_old_sessions() {
        let mut engine = ProgressMergeEngine::new();
        engine.auth.authorize("m1", "ref").unwrap();
        let old = engine.open_session("m1", SessionMode::Normal, 1, false);
        assert!(engine.apply(&old, "k", 100, 1000, 10));
        engine.delete("k");
        assert!(!engine.apply(&old, "k", 900, 1000, 20));
        let fresh = engine.open_session("m1", SessionMode::Normal, 2, true);
        assert!(engine.apply(&fresh, "k", 100, 1000, 30));
        engine.clear();
        assert!(engine.entries.is_empty());
        assert!(!engine.apply(&fresh, "k", 200, 1000, 40));
        assert!(engine.pending.is_empty());
    }

    #[test]
    fn ephemeral_sessions_never_write() {
        let mut engine = ProgressMergeEngine::new();
        engine.auth.authorize("m1", "ref").unwrap();
        let inc = engine.open_session("m1", SessionMode::Incognito, 1, false);
        assert!(!engine.apply(&inc, "k", 100, 1000, 10));
        assert!(engine.entries.is_empty());
    }

    #[test]
    fn sync_payload_causal_fields() {
        use serde_json::json;
        let base = json!({
            "eventId": "e1", "writerSessionId": "ses-1", "targetKey": "k",
            "recordGeneration": 2, "deletedAtMs": 500, "deletedBySessionId": "ses-2",
            "clearEpoch": 1, "exportedAtMs": 999, "updatedAtMs": 500,
            "sessionLastSeq": 7, "appliedEventIds": ["e0"],
        });
        let ok = sync_payload_decision(&base);
        assert_eq!(ok["eligible"], true);
        assert_eq!(ok["sessionLastSeq"], 7);
        assert_eq!(ok["exportedAtMs"], 999);
        let token = ok["deletionToken"].as_str().unwrap().to_string();
        assert!(token.starts_with("tomb-"));
        assert_eq!(token.len(), 29);
        // 相同输入 token 稳定
        assert_eq!(sync_payload_decision(&base)["deletionToken"], token);
        // 重复事件幂等
        let mut dup = base.clone();
        dup["appliedEventIds"] = json!(["e0", "e1"]);
        assert_eq!(sync_payload_decision(&dup)["reason"], "duplicateAppliedEvent");
        // 明确重播需引用正确墓碑 token
        let mut replay = base.clone();
        replay["explicitReplayOf"] = json!("tomb-wrong");
        assert_eq!(sync_payload_decision(&replay)["reason"], "replayTokenMismatch");
        replay["explicitReplayOf"] = json!(token);
        assert_eq!(sync_payload_decision(&replay)["eligible"], true);
        // 早于上次清空的墓碑被拒绝
        let mut stale = base.clone();
        stale["lastClearedAtMs"] = json!(600);
        assert_eq!(sync_payload_decision(&stale)["reason"], "beforeLastClearedAtMs");
    }
}
