//! 私人媒体服务器（Emby / Jellyfin）受控进度同步
//! （对齐上游 `lib/services/media/media_server_sync.dart`）。
//!
//! 边界：
//! - 默认不发送观看数据；只有用户显式开启且绑定四元组匹配才入队；
//! - 队列按 `bindingId + memberId + serverId + serverUserId` 隔离，
//!   切换用户、撤销授权或换服务器后，旧队列不会被新身份发送；
//! - 重复回执按 `eventId` 幂等；发送失败保留待重试，不静默丢弃；
//! - 只含条目稳定 id、位置、是否已看与事件 id；不保存或发送 apiKey / 请求头 / 临时 URL；
//! - `origin = pull` 的报告是从服务器拉取后写回本地的，绝不再发回服务器。

use std::collections::{HashMap, HashSet};
use serde_json::Value;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaServerBinding {
    pub binding_id: String,
    pub member_id: String,
    pub server_id: String,
    pub server_user_id: String,
    #[serde(default)]
    pub server_user_name: String,
}

impl MediaServerBinding {
    pub fn valid(&self) -> bool {
        !self.binding_id.is_empty()
            && !self.member_id.is_empty()
            && !self.server_id.is_empty()
            && !self.server_user_id.is_empty()
    }

    pub fn matches(&self, member_id: &str, server_id: &str, server_user_id: &str) -> bool {
        self.member_id == member_id
            && self.server_id == server_id
            && self.server_user_id == server_user_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Capability {
    Chapters,
    Trickplay,
    IntroSegments,
    NativeProgress,
    NativeWatched,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeaturePlan {
    pub chapters: bool,
    pub trickplay: bool,
    pub intro_segments: bool,
    pub server_progress: bool,
    pub server_watched: bool,
}

impl FeaturePlan {
    pub fn can_use_server_visuals(&self) -> bool {
        self.chapters || self.trickplay || self.intro_segments
    }

    pub fn can_write_server_progress(&self) -> bool {
        self.server_progress || self.server_watched
    }
}

/// 能力缺失时的回退：播放与本地记录不依赖服务器能力。
pub fn feature_plan(supported: &HashSet<Capability>, user_enabled_sync: bool) -> FeaturePlan {
    FeaturePlan {
        chapters: supported.contains(&Capability::Chapters),
        trickplay: supported.contains(&Capability::Trickplay),
        intro_segments: supported.contains(&Capability::IntroSegments),
        server_progress: user_enabled_sync && supported.contains(&Capability::NativeProgress),
        server_watched: user_enabled_sync && supported.contains(&Capability::NativeWatched),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackReport {
    pub event_id: String,
    pub binding_id: String,
    pub member_id: String,
    pub server_id: String,
    pub server_user_id: String,
    pub item_id: String,
    pub position_ms: i64,
    pub played: bool,
    pub reported_at_ms: i64,
    #[serde(default = "default_origin")]
    pub origin: String,
    /// 本次播放地址（对齐上游 media_server_item_identity.dart）：若存在，
    /// 必须能解析出与 item_id 一致的真实条目，防止代理/改写 URL 写错条目。
    #[serde(default)]
    pub media_url: String,
}

fn default_origin() -> String {
    "local".into()
}

impl PlaybackReport {
    pub fn valid(&self) -> bool {
        !(self.event_id.is_empty()
            || self.binding_id.is_empty()
            || self.member_id.is_empty()
            || self.server_id.is_empty()
            || self.server_user_id.is_empty()
            || self.item_id.is_empty())
    }
}

/// 上游 `MediaServerPulledProgress`：从媒体服务器拉取的进度，`pulledAtMs` 标记本地拉取时间。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaServerPulledProgress {
    #[serde(default)]
    pub binding_id: String,
    #[serde(default)]
    pub item_id: String,
    #[serde(default)]
    pub position_ms: i64,
    #[serde(default)]
    pub played: bool,
    #[serde(default)]
    pub updated_at_ms: i64,
    #[serde(default)]
    pub pulled_at_ms: i64,
}

impl MediaServerPulledProgress {
    pub fn key(&self) -> String {
        format!("{}|{}", self.binding_id, self.item_id)
    }

    pub fn try_from_json(raw: &Value) -> Option<Self> {
        if !raw.is_object() {
            return None;
        }
        let binding_id = raw.get("bindingId").and_then(Value::as_str).unwrap_or("").to_string();
        let item_id = raw.get("itemId").and_then(Value::as_str).unwrap_or("").to_string();
        if binding_id.is_empty() || item_id.is_empty() {
            return None;
        }
        let num = |k: &str| raw.get(k).and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64))).unwrap_or(0);
        Some(Self {
            binding_id,
            item_id,
            position_ms: num("positionMs"),
            played: raw.get("played").and_then(Value::as_bool).unwrap_or(false),
            updated_at_ms: num("updatedAtMs"),
            pulled_at_ms: num("pulledAtMs"),
        })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncOutcome {
    pub sent: usize,
    pub failed: usize,
    pub remaining: usize,
    pub skipped: usize,
}

#[derive(Debug, Default)]
pub struct SyncQueue {
    pending: Vec<PlaybackReport>,
    delivered: HashMap<String, String>,
}

impl SyncQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// 只有显式开启同步、绑定四元组匹配、能力允许且非 pull 来源才入队。
    /// 返回 false 表示跳过（不静默丢弃调用方可据此提示）。
    pub fn enqueue(
        &mut self,
        report: PlaybackReport,
        binding: Option<&MediaServerBinding>,
        enabled: bool,
        capabilities: &HashSet<Capability>,
    ) -> bool {
        if !enabled || !report.valid() || report.origin == "pull" {
            return false;
        }
        let Some(b) = binding else { return false };
        if !b.valid()
            || b.binding_id != report.binding_id
            || !b.matches(&report.member_id, &report.server_id, &report.server_user_id)
        {
            return false;
        }
        let plan = feature_plan(capabilities, enabled);
        if !plan.can_write_server_progress() {
            return false;
        }
        if self.delivered.contains_key(&report.event_id)
            || self.pending.iter().any(|p| p.event_id == report.event_id)
        {
            return false;
        }
        self.pending.push(report);
        true
    }

    /// 提取当前绑定允许发送的待发送队列（切换用户/服务器后旧队列保持不动）。
    pub fn take_for_binding(
        &mut self,
        binding: &MediaServerBinding,
        limit: usize,
    ) -> Vec<PlaybackReport> {
        let mut ready = Vec::new();
        let mut rest = Vec::new();
        for item in self.pending.drain(..) {
            if ready.len() < limit
                && item.binding_id == binding.binding_id
                && binding.matches(&item.member_id, &item.server_id, &item.server_user_id)
                && !self.delivered.contains_key(&item.event_id)
            {
                ready.push(item);
            } else {
                rest.push(item);
            }
        }
        self.pending = rest;
        ready
    }

    /// 按回执标记幂等成功；失败则放回待重试队列。
    pub fn acknowledge(&mut self, sent: &[PlaybackReport], failed: &[PlaybackReport]) -> SyncOutcome {
        for item in sent {
            self.delivered.insert(item.event_id.clone(), item.binding_id.clone());
            self.pending.retain(|p| p.event_id != item.event_id);
        }
        for item in failed {
            if !self.pending.iter().any(|p| p.event_id == item.event_id) {
                self.pending.push(item.clone());
            }
        }
        SyncOutcome {
            sent: sent.len(),
            failed: failed.len(),
            remaining: self.pending.len(),
            skipped: 0,
        }
    }

    pub fn remaining(&self) -> usize {
        self.pending.len()
    }

    pub fn is_delivered(&self, event_id: &str) -> bool {
        self.delivered.contains_key(event_id)
    }
}

/// 上游 `encodeMediaServerProgressBody`：Emby/Jellyfin 进度上报体。
/// `PositionTicks = positionMs * 10000`（100ns 单位）。
pub fn encode_media_server_progress_body(report: &PlaybackReport) -> String {
    serde_json::json!({
        "ItemId": report.item_id,
        "PositionTicks": report.position_ms.saturating_mul(10_000),
        "Played": report.played,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding() -> MediaServerBinding {
        MediaServerBinding {
            binding_id: "b1".into(),
            member_id: "m1".into(),
            server_id: "s1".into(),
            server_user_id: "u1".into(),
            server_user_name: "Alice".into(),
        }
    }

    fn report(event: &str) -> PlaybackReport {
        PlaybackReport {
            event_id: event.into(),
            binding_id: "b1".into(),
            member_id: "m1".into(),
            server_id: "s1".into(),
            server_user_id: "u1".into(),
            item_id: "item-9".into(),
            position_ms: 42_000,
            played: false,
            reported_at_ms: 1_700_000_000_000,
            origin: "local".into(),
            media_url: String::new(),
        }
    }

    #[test]
    fn feature_plan_requires_user_opt_in() {
        let caps: HashSet<Capability> = [
            Capability::Chapters,
            Capability::NativeProgress,
            Capability::NativeWatched,
        ]
        .into_iter()
        .collect();
        let off = feature_plan(&caps, false);
        assert!(off.can_use_server_visuals());
        assert!(!off.can_write_server_progress());
        let on = feature_plan(&caps, true);
        assert!(on.server_progress && on.server_watched);
    }

    #[test]
    fn queue_isolates_binding_and_never_sends_pull() {
        let b = binding();
        let caps: HashSet<Capability> = [Capability::NativeProgress].into_iter().collect();
        let mut q = SyncQueue::new();
        let mut pull = report("pull-1");
        pull.origin = "pull".into();
        assert!(!q.enqueue(pull, Some(&b), true, &caps));
        assert!(q.enqueue(report("e1"), Some(&b), true, &caps));
        assert!(!q.enqueue(report("e1"), Some(&b), true, &caps));

        let other = MediaServerBinding { server_user_id: "u2".into(), ..b.clone() };
        assert!(!q.enqueue(report("e2"), Some(&other), true, &caps));
        assert_eq!(q.take_for_binding(&other, 10).len(), 0);
        assert_eq!(q.take_for_binding(&b, 10).len(), 1);
    }

    #[test]
    fn ack_is_idempotent_and_failure_retries() {
        let b = binding();
        let caps: HashSet<Capability> = [Capability::NativeWatched].into_iter().collect();
        let mut q = SyncQueue::new();
        let e1 = report("e1");
        let e2 = report("e2");
        assert!(q.enqueue(e1.clone(), Some(&b), true, &caps));
        assert!(q.enqueue(e2.clone(), Some(&b), true, &caps));
        let batch = q.take_for_binding(&b, 10);
        let outcome = q.acknowledge(&batch[..1], &batch[1..]);
        assert_eq!((outcome.sent, outcome.failed, outcome.remaining), (1, 1, 1));
        assert!(q.is_delivered("e1"));
        assert!(!q.enqueue(e1, Some(&b), true, &caps));
        let retry = q.take_for_binding(&b, 10);
        assert_eq!(retry.len(), 1);
        assert_eq!(retry[0].event_id, "e2");
    }

    #[test]
    fn progress_body_uses_100ns_ticks() {
        let r = PlaybackReport {
            event_id: "e1".into(),
            binding_id: "b1".into(),
            member_id: "m1".into(),
            server_id: "s1".into(),
            server_user_id: "u1".into(),
            item_id: "item-1".into(),
            position_ms: 12_345,
            played: true,
            reported_at_ms: 0,
            origin: "local".into(),
            media_url: String::new(),
        };
        let body: serde_json::Value = serde_json::from_str(&encode_media_server_progress_body(&r)).unwrap();
        assert_eq!(body["ItemId"], "item-1");
        assert_eq!(body["PositionTicks"], 123_450_000);
        assert_eq!(body["Played"], true);
    }

    #[test]
    fn pulled_progress_requires_binding_and_item_and_reads_pulled_at_ms() {
        let p = MediaServerPulledProgress::try_from_json(&serde_json::json!({
            "bindingId": "b1", "itemId": "i1", "positionMs": 3000,
            "played": true, "updatedAtMs": 100, "pulledAtMs": 200
        })).unwrap();
        assert_eq!(p.key(), "b1|i1");
        assert_eq!(p.pulled_at_ms, 200);
        assert_eq!(serde_json::to_value(&p).unwrap()["pulledAtMs"], 200);
        assert!(MediaServerPulledProgress::try_from_json(&serde_json::json!({"itemId": "i1"})).is_none());
    }
}
