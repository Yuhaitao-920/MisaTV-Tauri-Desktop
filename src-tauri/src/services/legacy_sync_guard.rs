//! 旧端同步包（v2）兼容守卫
//! （对齐上游 `lib/services/viewer/legacy_sync_guard.dart`）。
//!
//! 目的：
//! - 新成员同步包与旧端可写的 v2 资源分开：旧端只能读写 `sync.json`，
//!   成员包位于 `members/<pairingId>/<viewerId>.json`，旧端写回不会覆盖成员数据；
//! - 两台设备即使都有 `viewer-default`，没有显式配对也不自动合并；
//! - 远端未知成员保留待处理，等待预览映射；
//! - 旧包缺少可靠删除版本时，与本地墓碑冲突的条目隔离待确认。

use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const LEGACY_RESOURCE: &str = "sync.json";

pub fn safe_segment(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 80 || s == "." || s == ".." {
        return None;
    }
    if s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-')) {
        Some(s.to_string())
    } else {
        None
    }
}

pub fn member_resource(pairing_id: &str, viewer_id: &str) -> Option<String> {
    Some(format!(
        "members/{}/{}.json",
        safe_segment(pairing_id)?,
        safe_segment(viewer_id)?
    ))
}

pub fn is_legacy_writable_resource(resource: &str) -> bool {
    resource.trim() == LEGACY_RESOURCE
}

/// 显式设备成员配对（绝不按 ID 文本相等自动认亲）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerPairing {
    pub pairing_id: String,
    pub local_device_id: String,
    pub local_viewer_id: String,
    pub remote_device_id: String,
    pub remote_viewer_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingResolution {
    pub paired: bool,
    #[serde(default)]
    pub local_viewer_id: String,
    #[serde(default)]
    pub pairing_id: String,
    pub pending_unknown: bool,
}

impl Default for PairingResolution {
    fn default() -> Self {
        Self {
            paired: false,
            local_viewer_id: String::new(),
            pairing_id: String::new(),
            pending_unknown: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ViewerPairingRegistry {
    pairings: Vec<ViewerPairing>,
}

impl ViewerPairingRegistry {
    pub fn new(pairings: Vec<ViewerPairing>) -> Self {
        Self { pairings }
    }

    pub fn add_pairing(&mut self, pairing: ViewerPairing) {
        self.pairings.push(pairing);
    }

    pub fn resolve_incoming(
        &self,
        local_device_id: &str,
        remote_device_id: &str,
        remote_viewer_id: &str,
    ) -> PairingResolution {
        for p in &self.pairings {
            if p.local_device_id == local_device_id
                && p.remote_device_id == remote_device_id
                && p.remote_viewer_id == remote_viewer_id
            {
                return PairingResolution {
                    paired: true,
                    local_viewer_id: p.local_viewer_id.clone(),
                    pairing_id: p.pairing_id.clone(),
                    pending_unknown: false,
                };
            }
        }
        PairingResolution::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LegacyConflictReason {
    MissingDeleteVersion,
    VersionNotNewerThanTombstone,
    MissingItemVersionForClear,
    NotNewerThanClearVersion,
    ConflictsWithOwnTombstone,
    ConflictsWithOwnClear,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyIntakeResult {
    pub accepted_keys: Vec<String>,
    pub quarantined_keys: Vec<String>,
    pub conflict_reasons: HashMap<String, LegacyConflictReason>,
}

/// 同步版本号比较：`<16位毫秒>|<eventId>` 字典序，与 sync_bundle::version_of 一致。
pub fn compare_version(a: &str, b: &str) -> Ordering {
    let x = a.trim();
    let y = b.trim();
    match (x.split_once('|'), y.split_once('|')) {
        (Some((xm, xe)), Some((ym, ye))) => xm.cmp(ym).then_with(|| xe.cmp(ye)),
        _ => x.cmp(y),
    }
}

/// 旧 v2 包历史条目入场：逐条检查归属版本、单条删除与全量清空版本；
/// 与本地墓碑 / 清空版本或包内自身删除 / 清空冲突且证据不足的条目隔离待确认。
pub fn intake_legacy_v2_history(
    keys: &[String],
    item_versions: &HashMap<String, String>,
    deleted_versions: &HashMap<String, String>,
    clear_version: Option<&str>,
    local_deleted_versions: &HashMap<String, String>,
    local_clear_version: Option<&str>,
) -> LegacyIntakeResult {
    let mut result = LegacyIntakeResult::default();
    let local_clear = local_clear_version.map(str::trim).filter(|s| !s.is_empty());
    let own_clear = clear_version.map(str::trim).filter(|s| !s.is_empty());
    for key in keys {
        let version = item_versions.get(key).map(|s| s.trim()).filter(|s| !s.is_empty());
        let own_tombstone = deleted_versions.get(key).map(|s| s.trim()).filter(|s| !s.is_empty());
        if let Some(tomb) = own_tombstone {
            match version {
                None => {
                    quarantine(&mut result, key, LegacyConflictReason::MissingDeleteVersion);
                    continue;
                }
                Some(v) if compare_version(v, tomb) != Ordering::Greater => {
                    quarantine(&mut result, key, LegacyConflictReason::ConflictsWithOwnTombstone);
                    continue;
                }
                _ => {}
            }
        }
        if let Some(clear) = own_clear {
            match version {
                None => {
                    quarantine(&mut result, key, LegacyConflictReason::MissingDeleteVersion);
                    continue;
                }
                Some(v) if compare_version(v, clear) != Ordering::Greater => {
                    quarantine(&mut result, key, LegacyConflictReason::ConflictsWithOwnClear);
                    continue;
                }
                _ => {}
            }
        }
        if let Some(tomb) = local_deleted_versions.get(key).map(|s| s.trim()).filter(|s| !s.is_empty()) {
            match version {
                None => {
                    quarantine(&mut result, key, LegacyConflictReason::MissingDeleteVersion);
                    continue;
                }
                Some(v) if compare_version(v, tomb) != Ordering::Greater => {
                    quarantine(&mut result, key, LegacyConflictReason::VersionNotNewerThanTombstone);
                    continue;
                }
                _ => {}
            }
        }
        if let Some(clear) = local_clear {
            match version {
                None => {
                    quarantine(&mut result, key, LegacyConflictReason::MissingItemVersionForClear);
                    continue;
                }
                Some(v) if compare_version(v, clear) != Ordering::Greater => {
                    quarantine(&mut result, key, LegacyConflictReason::NotNewerThanClearVersion);
                    continue;
                }
                _ => {}
            }
        }
        result.accepted_keys.push(key.clone());
    }
    result
}

fn quarantine(
    result: &mut LegacyIntakeResult,
    key: &str,
    reason: LegacyConflictReason,
) {
    result.quarantined_keys.push(key.to_string());
    result.conflict_reasons.insert(key.to_string(), reason);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_paths_separate_legacy_and_members() {
        assert!(is_legacy_writable_resource("sync.json"));
        assert!(!is_legacy_writable_resource("members/p1/viewer-default.json"));
        assert_eq!(
            member_resource("pair-1", "viewer-default").unwrap(),
            "members/pair-1/viewer-default.json"
        );
        assert_eq!(member_resource("../escape", "viewer"), None);
    }

    #[test]
    fn pairing_requires_explicit_registration() {
        let reg = ViewerPairingRegistry::new(vec![ViewerPairing {
            pairing_id: "p1".into(),
            local_device_id: "devA".into(),
            local_viewer_id: "local-1".into(),
            remote_device_id: "devB".into(),
            remote_viewer_id: "viewer-default".into(),
        }]);
        assert!(!reg.resolve_incoming("devA", "devC", "viewer-default").paired);
        let ok = reg.resolve_incoming("devA", "devB", "viewer-default");
        assert!(ok.paired);
        assert_eq!(ok.local_viewer_id, "local-1");
        assert_eq!(ok.pairing_id, "p1");
    }

    #[test]
    fn quarantines_items_conflicting_with_tombstones_and_clear() {
        let mut item_versions = HashMap::new();
        item_versions.insert("h1".into(), "0000000000000001|a".into());
        item_versions.insert("h2".into(), "0000000000000001|b".into());
        item_versions.insert("h3".into(), "".into());
        let mut local_deleted = HashMap::new();
        local_deleted.insert("h1".into(), "0000000000000002|del".into());
        let res = intake_legacy_v2_history(
            &["h1".into(), "h2".into(), "h3".into()],
            &item_versions,
            &HashMap::new(),
            None,
            &local_deleted,
            Some("0000000000000003|clear"),
        );
        assert_eq!(res.accepted_keys, Vec::<String>::new());
        assert_eq!(res.conflict_reasons["h1"], LegacyConflictReason::VersionNotNewerThanTombstone);
        assert_eq!(res.conflict_reasons["h2"], LegacyConflictReason::NotNewerThanClearVersion);
        assert_eq!(res.conflict_reasons["h3"], LegacyConflictReason::MissingItemVersionForClear);
    }
}
