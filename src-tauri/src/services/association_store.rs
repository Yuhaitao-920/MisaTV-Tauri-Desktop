//! 跨源关联决定持久化：按成员 + 订阅隔离。
//! 对齐上游 `lib/services/matching/association_store.dart`。
//!
//! - 人工拒绝优先：自动建议不能覆盖 rejected / split / confirmed / human 记录；
//! - 拆分保留原始目标键；
//! - 撤销栈有界（20）并随决定一起落盘；
//! - 无痕会话不写入任何持久化输出。

use serde::{Deserialize, Serialize};

pub const MAX_UNDO: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssociationState {
    Candidate,
    Confirmed,
    Rejected,
    Split,
}

impl Default for AssociationState {
    fn default() -> Self {
        Self::Candidate
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssociationEvidence {
    WeakEvidence,
    TrustedMetadata,
    Human,
}

impl Default for AssociationEvidence {
    fn default() -> Self {
        Self::WeakEvidence
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AssociationDecision {
    pub id: String,
    pub member_key: String,
    pub subscription_key: String,
    pub canonical_key: String,
    pub pair_key: String,
    pub site_key: String,
    pub flag: String,
    pub episode_name: String,
    pub source_title: String,
    pub source_site_key: String,
    pub source_flag: String,
    pub source_episode_name: String,
    pub state: AssociationState,
    pub decided_by: AssociationEvidence,
    pub updated_at_ms: i64,
    pub original_target_key: Option<String>,
}

impl AssociationDecision {
    pub fn is_valid(&self) -> bool {
        !self.id.is_empty() && !self.member_key.is_empty() && !self.pair_key.is_empty()
    }

    pub fn with_human(mut self, now_ms: i64) -> Self {
        self.decided_by = AssociationEvidence::Human;
        self.updated_at_ms = now_ms;
        if self.state == AssociationState::Split && self.original_target_key.is_none() {
            self.original_target_key = Some(self.pair_key.clone());
        }
        self
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AssociationStoreData {
    pub decisions: Vec<AssociationDecision>,
    pub undo_stack: Vec<Vec<AssociationDecision>>,
}

/// 规范作品键：含订阅上下文与片名/年份/类型，避免跨订阅聚合。
pub fn canonical_work_key(
    subscription_key: &str,
    name: &str,
    year: &str,
    kind: &str,
) -> String {
    let norm = |v: &str| -> String {
        v.trim()
            .to_lowercase()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect()
    };
    format!(
        "{}|{}|{}|{}",
        subscription_key.trim(),
        norm(name),
        norm(year),
        norm(kind)
    )
}

/// 只取当前成员 + 当前订阅的关联账本。
pub fn book_for(
    data: &AssociationStoreData,
    member_key: &str,
    subscription_key: &str,
) -> Vec<AssociationDecision> {
    data.decisions
        .iter()
        .filter(|d| d.member_key == member_key && d.subscription_key == subscription_key)
        .cloned()
        .collect()
}

/// 人工决定（拒绝/拆分/确认）：推入撤销栈并落盘；无痕不持久化。
pub fn human_decision(
    data: &AssociationStoreData,
    decision: AssociationDecision,
    incognito: bool,
    now_ms: i64,
) -> AssociationStoreData {
    if incognito || !decision.is_valid() {
        return data.clone();
    }
    let next = decision.with_human(now_ms);
    let mut decisions = data.decisions.clone();
    match decisions.iter().position(|e| e.id == next.id) {
        Some(idx) => decisions[idx] = next,
        None => decisions.push(next),
    }
    let mut undo = Vec::with_capacity(MAX_UNDO);
    undo.push(data.decisions.clone());
    undo.extend(data.undo_stack.iter().cloned());
    undo.truncate(MAX_UNDO);
    AssociationStoreData {
        decisions,
        undo_stack: undo,
    }
}

/// 自动建议：人工拒绝/拆分/已人工确认的记录不会被自动覆盖。
pub fn apply_automatic_suggestion(
    data: &AssociationStoreData,
    suggestion: AssociationDecision,
    incognito: bool,
    now_ms: i64,
) -> AssociationStoreData {
    if incognito || !suggestion.is_valid() {
        return data.clone();
    }
    let trusted_candidate = suggestion.decided_by == AssociationEvidence::TrustedMetadata
        && suggestion.state == AssociationState::Candidate;
    let mut decisions = data.decisions.clone();
    if let Some(existing) = decisions.iter_mut().find(|e| e.id == suggestion.id) {
        if existing.decided_by == AssociationEvidence::Human
            || existing.state == AssociationState::Rejected
            || existing.state == AssociationState::Split
            || existing.state == AssociationState::Confirmed
        {
            return data.clone();
        }
        if !trusted_candidate {
            return data.clone();
        }
        existing.state = AssociationState::Candidate;
        existing.decided_by = AssociationEvidence::TrustedMetadata;
        existing.updated_at_ms = now_ms;
    } else {
        if !trusted_candidate {
            return data.clone();
        }
        decisions.push(suggestion);
    }
    // 自动建议不是人工决定：不推入人工撤销栈。
    AssociationStoreData {
        decisions,
        undo_stack: data.undo_stack.clone(),
    }
}

/// 撤销最近一次人工决定。
pub fn undo(data: &AssociationStoreData) -> AssociationStoreData {
    if data.undo_stack.is_empty() {
        return data.clone();
    }
    AssociationStoreData {
        decisions: data.undo_stack[0].clone(),
        undo_stack: data.undo_stack[1..].to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decision(id: &str, state: AssociationState, evidence: AssociationEvidence) -> AssociationDecision {
        AssociationDecision {
            id: id.into(),
            member_key: "m1".into(),
            subscription_key: "profile-a".into(),
            pair_key: "site-x|vod-1|第1集".into(),
            canonical_key: "profile-a|片名||".into(),
            state,
            decided_by: evidence,
            ..Default::default()
        }
    }

    #[test]
    fn canonical_key_normalizes_whitespace_and_case() {
        assert_eq!(
            canonical_work_key("sub", "  The  Matrix ", "1999", "movie"),
            "sub|thematrix|1999|movie"
        );
    }

    #[test]
    fn human_rejection_blocks_automatic_suggestion() {
        let d = decision("a1", AssociationState::Rejected, AssociationEvidence::Human);
        let data = human_decision(&AssociationStoreData::default(), d, false, 1000);
        assert_eq!(data.decisions.len(), 1);
        assert_eq!(data.undo_stack.len(), 1);
        let suggestion = decision("a1", AssociationState::Candidate, AssociationEvidence::TrustedMetadata);
        let after = apply_automatic_suggestion(&data, suggestion, false, 2000);
        assert_eq!(after.decisions[0].state, AssociationState::Rejected);
    }

    #[test]
    fn split_keeps_original_target_key() {
        let d = decision("a2", AssociationState::Split, AssociationEvidence::WeakEvidence);
        let data = human_decision(&AssociationStoreData::default(), d, false, 1234);
        assert_eq!(data.decisions[0].decided_by, AssociationEvidence::Human);
        assert_eq!(
            data.decisions[0].original_target_key.as_deref(),
            Some("site-x|vod-1|第1集")
        );
    }

    #[test]
    fn incognito_is_not_persisted() {
        let d = decision("a3", AssociationState::Confirmed, AssociationEvidence::Human);
        let data = human_decision(&AssociationStoreData::default(), d, true, 1000);
        assert!(data.decisions.is_empty());
        assert!(data.undo_stack.is_empty());
    }

    #[test]
    fn undo_restores_previous_decisions() {
        let d = decision("a4", AssociationState::Rejected, AssociationEvidence::Human);
        let data = human_decision(&AssociationStoreData::default(), d, false, 1000);
        assert_eq!(data.decisions.len(), 1);
        let restored = undo(&data);
        assert!(restored.decisions.is_empty());
        assert!(restored.undo_stack.is_empty());
    }

    #[test]
    fn book_for_isolates_member_and_subscription() {
        let d = decision("a5", AssociationState::Confirmed, AssociationEvidence::Human);
        let data = human_decision(&AssociationStoreData::default(), d, false, 1000);
        assert_eq!(book_for(&data, "m1", "profile-a").len(), 1);
        assert!(book_for(&data, "m2", "profile-a").is_empty());
        assert!(book_for(&data, "m1", "profile-b").is_empty());
    }

    #[test]
    fn undo_stack_bounded() {
        let mut data = AssociationStoreData::default();
        for i in 0..MAX_UNDO + 5 {
            let d = decision(&format!("a{i}"), AssociationState::Rejected, AssociationEvidence::Human);
            data = human_decision(&data, d, false, i as i64);
        }
        assert_eq!(data.undo_stack.len(), MAX_UNDO);
    }
}
