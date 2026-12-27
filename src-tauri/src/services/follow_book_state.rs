//! 追剧账本分组、状态、基线与更新事件（对齐上游
//! `services/follow_center/follow_book.dart`）。
//!
//! 关键约束：
//! - 时间戳单调递增（严格大于所有相关旧时间戳），避免乱序回写覆盖新状态；
//! - 分组不存在时拒绝设置，空集基线不覆盖已有基线；基线只增不减；
//! - `forgetWork` 写删除墓碑并清掉同作品更新事件，后续迟到的事件按墓碑时间过滤；
//! - 更新事件按 `(workId, episodeId)` 去重并按键排序，供 04C 提醒消费。

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

#[derive(Clone, Debug, Default)]
pub struct FollowBookState {
    pub groups: BTreeMap<String, Value>,
    pub entries: BTreeMap<String, Value>,
    pub baselines: BTreeMap<String, Value>,
    pub deleted_works: BTreeMap<String, i64>,
    pub deleted_groups: BTreeMap<String, i64>,
    pub events: BTreeMap<String, Value>,
    pub preferences: Value,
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

/// 对齐上游 `follow_book.dart::_nextStamp`：仅当 `stamp <= value` 时才加 1，
/// 否则直接取请求时间戳；统一时间戳口径后 undo/restoreGroup 才能按墓碑恢复成员。
fn next_stamp(base: i64, others: &[i64]) -> i64 {
    let mut stamp = base.max(0);
    for &value in others {
        if stamp <= value {
            stamp = value + 1;
        }
    }
    stamp
}

fn event_key(work_id: &str, episode_id: &str) -> String {
    format!("{work_id}\u{1f}{episode_id}")
}

impl FollowBookState {
    pub fn new() -> Self {
        Self {
            preferences: json!({ "autoMarkWatched": false, "autoArchiveEnded": false, "updatedAt": -1 }),
            ..Default::default()
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "groups": self.groups,
            "entries": self.entries,
            "baselines": self.baselines,
            "deletedWorks": self.deleted_works,
            "deletedGroups": self.deleted_groups,
            "events": self.events.values().collect::<Vec<_>>(),
            "preferences": self.preferences,
        })
    }

    pub fn try_parse(v: &Value) -> Self {
        let mut st = Self::new();
        if let Some(m) = v.get("groups").and_then(Value::as_object) {
            for (k, val) in m { st.groups.insert(k.clone(), val.clone()); }
        }
        if let Some(m) = v.get("entries").and_then(Value::as_object) {
            for (k, val) in m { st.entries.insert(k.clone(), val.clone()); }
        }
        if let Some(m) = v.get("baselines").and_then(Value::as_object) {
            for (k, val) in m { st.baselines.insert(k.clone(), val.clone()); }
        }
        if let Some(m) = v.get("deletedWorks").and_then(Value::as_object) {
            for (k, val) in m {
                if let Some(n) = val.as_i64() { st.deleted_works.insert(k.clone(), n); }
            }
        }
        if let Some(m) = v.get("deletedGroups").and_then(Value::as_object) {
            for (k, val) in m {
                if let Some(n) = val.as_i64() { st.deleted_groups.insert(k.clone(), n); }
            }
        }
        if let Some(arr) = v.get("events").and_then(Value::as_array) {
            for ev in arr {
                let k = event_key(s(ev, "workId"), s(ev, "episodeId"));
                st.events.insert(k, ev.clone());
            }
        }
        if let Some(p) = v.get("preferences") {
            st.preferences = p.clone();
        }
        st
    }

    pub fn group_by_id(&self, group_id: &str) -> Value {
        self.groups.get(group_id).cloned().unwrap_or(Value::Null)
    }

    pub fn group_id_for(&self, work_id: &str) -> Option<String> {
        let entry = self.entries.get(work_id)?;
        let gid = s(entry, "groupId");
        if gid.is_empty() { None } else { Some(gid.to_string()) }
    }

    pub fn explicit_status_for(&self, work_id: &str) -> Option<String> {
        let entry = self.entries.get(work_id)?;
        let status = s(entry, "status");
        if status.is_empty() { None } else { Some(status.to_string()) }
    }

    pub fn create_group(&mut self, group_id: &str, name: &str, at: i64) -> Result<Value, String> {
        let id = group_id.trim();
        if id.is_empty() { return Err("分组 ID 不能为空".into()); }
        let stamp = next_stamp(at, &[i(&self.preferences, "updatedAt")]);
        let group = json!({ "groupId": id, "name": name, "updatedAt": stamp });
        self.groups.insert(id.to_string(), group.clone());
        self.preferences["updatedAt"] = json!(stamp);
        Ok(group)
    }

    pub fn restore_group(&mut self, group_id: &str, at: i64) -> bool {
        if let Some(g) = self.groups.get_mut(group_id) {
            let stamp = next_stamp(at, &[i(g, "deletedAt"), i(g, "updatedAt")]);
            g.as_object_mut().map(|m| {
                m.remove("deletedAt");
                m.insert("updatedAt".into(), json!(stamp));
            });
            true
        } else {
            false
        }
    }

    /// 对齐 `FollowBook.deleteGroup`：仅删分组与成员关系，作品状态/基线/事件全部保留；
    /// 写分组删除墓碑，防止旧快照合并在已删分组上复活。
    pub fn delete_group(&mut self, group_id: &str, at: i64) -> bool {
        let Some(existing) = self.groups.get(group_id).cloned() else {
            return false;
        };
        let tomb = self.deleted_groups.get(group_id).copied().unwrap_or(-1);
        let stamp = next_stamp(at, &[i(&existing, "updatedAt"), tomb]);
        self.groups.remove(group_id);
        self.deleted_groups.insert(group_id.to_string(), stamp);
        let ids: Vec<String> = self.entries.keys().cloned().collect();
        for id in ids {
            let entry = self.entries.get(&id).cloned().unwrap_or(Value::Null);
            if s(&entry, "groupId") == group_id {
                let mut next = entry;
                if let Some(obj) = next.as_object_mut() {
                    let old_stamp = obj.get("groupUpdatedAt")
                        .and_then(Value::as_i64)
                        .unwrap_or(-1);
                    obj.remove("groupId");
                    obj.insert("groupUpdatedAt".into(), json!(next_stamp(stamp, &[old_stamp])));
                }
                self.entries.insert(id, next);
            }
        }
        true
    }

    /// 对齐 `FollowBook.restoreGroup`：以晚于墓碑的时间戳复活同 id 分组，
    /// 只恢复删除后未移动且未改组的成员关系。
    pub fn restore_group_full(
        &mut self,
        group_id: &str,
        name: &str,
        created_at: i64,
        work_ids: &[String],
        at: i64,
    ) -> Result<bool, String> {
        let clean_id = group_id.trim();
        if clean_id.is_empty() || clean_id != group_id {
            return Err("分组标识不能为空".into());
        }
        if self.groups.contains_key(clean_id) {
            return Err("分组已存在".into());
        }
        let name = crate::services::follow_group_rules::validate_follow_group_name(name)?;
        let tomb = self.deleted_groups.get(clean_id).copied().unwrap_or(-1);
        let stamp = next_stamp(at, &[tomb]);
        let created = if created_at > 0 && created_at <= stamp { created_at } else { stamp };
        self.groups.insert(
            clean_id.to_string(),
            json!({ "groupId": clean_id, "name": name, "createdAt": created, "updatedAt": stamp }),
        );
        self.deleted_groups.remove(clean_id);
        for raw_id in work_ids {
            let work_id = raw_id.trim();
            if work_id.is_empty() { continue; }
            let entry = self.entries.get(work_id).cloned().unwrap_or(json!({}));
            if !s(&entry, "groupId").is_empty() || i(&entry, "groupUpdatedAt") > tomb {
                continue;
            }
            let work_tomb = self.deleted_works.get(work_id).copied().unwrap_or(-1);
            if work_tomb >= stamp {
                continue;
            }
            let group_stamp = next_stamp(stamp, &[i(&entry, "groupUpdatedAt"), work_tomb]);
            let mut next = entry;
            if let Some(obj) = next.as_object_mut() {
                obj.insert("groupId".into(), json!(clean_id));
                obj.insert("groupUpdatedAt".into(), json!(group_stamp));
            }
            self.entries.insert(work_id.to_string(), next);
        }
        Ok(true)
    }

    pub fn set_work_status(&mut self, work_id: &str, status: Option<&str>, at: i64) -> bool {
        let id = work_id.trim();
        if id.is_empty() { return false; }
        let entry = self.entries.get(id).cloned().unwrap_or(json!({}));
        let old_status = entry.get("status").and_then(Value::as_str).unwrap_or("");
        let old_stamp = i(&entry, "statusUpdatedAt") - i64::from(!entry.get("statusUpdatedAt").is_some());
        if old_status == status.unwrap_or("") && old_stamp >= 0 {
            return false;
        }
        let stamp = next_stamp(at, &[old_stamp, self.deleted_works.get(id).copied().unwrap_or(-1)]);
        let mut next = entry;
        if let Some(obj) = next.as_object_mut() {
            match status {
                Some(v) => { obj.insert("status".into(), json!(v)); }
                None => { obj.remove("status"); }
            }
            obj.insert("statusUpdatedAt".into(), json!(stamp));
        }
        self.entries.insert(id.to_string(), next);
        true
    }

    pub fn set_work_group(&mut self, work_id: &str, group_id: Option<&str>, at: i64) -> Result<bool, String> {
        let id = work_id.trim();
        if id.is_empty() { return Err("作品 ID 不能为空".into()); }
        if let Some(gid) = group_id {
            if !self.groups.contains_key(gid) { return Err("分组不存在".into()); }
        }
        let entry = self.entries.get(id).cloned().unwrap_or(json!({}));
        let old_group = entry.get("groupId").and_then(Value::as_str).unwrap_or("");
        let old_stamp = i(&entry, "groupUpdatedAt") - i64::from(!entry.get("groupUpdatedAt").is_some());
        if old_group == group_id.unwrap_or("") && old_stamp >= 0 {
            return Ok(false);
        }
        let stamp = next_stamp(at, &[old_stamp, self.deleted_works.get(id).copied().unwrap_or(-1)]);
        let mut next = entry;
        if let Some(obj) = next.as_object_mut() {
            match group_id {
                Some(v) => { obj.insert("groupId".into(), json!(v)); }
                None => { obj.remove("groupId"); }
            }
            obj.insert("groupUpdatedAt".into(), json!(stamp));
        }
        self.entries.insert(id.to_string(), next);
        Ok(true)
    }

    pub fn assign_works_to_group(&mut self, work_ids: &[String], group_id: Option<&str>, at: i64) -> Result<i64, String> {
        if let Some(gid) = group_id {
            if !self.groups.contains_key(gid) { return Err("分组不存在".into()); }
        }
        let mut changed = 0i64;
        for id in work_ids.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<BTreeSet<_>>() {
            if self.set_work_group(id, group_id, at)? { changed += 1; }
        }
        Ok(changed)
    }

    pub fn set_works_status(&mut self, work_ids: &[String], status: Option<&str>, at: i64) -> i64 {
        let mut changed = 0i64;
        for id in work_ids.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<BTreeSet<_>>() {
            if self.set_work_status(id, status, at) { changed += 1; }
        }
        changed
    }

    pub fn baseline_for(&self, work_id: &str) -> BTreeSet<String> {
        self.baselines.get(work_id)
            .and_then(|v| v.get("known"))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default()
    }

    pub fn update_baseline(&mut self, work_id: &str, next_known: &[String], at: i64) -> bool {
        let id = work_id.trim();
        if id.is_empty() { return false; }
        let cleaned: BTreeSet<String> = next_known.iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if cleaned.is_empty() { return false; }
        let mut merged = self.baseline_for(id);
        merged.extend(cleaned);
        if merged == self.baseline_for(id) { return false; }
        let old_stamp = self.baselines.get(id).map(|v| i(v, "updatedAt")).unwrap_or(-1);
        let stamp = next_stamp(at, &[old_stamp, self.deleted_works.get(id).copied().unwrap_or(-1)]);
        self.baselines.insert(id.to_string(), json!({
            "workId": id,
            "known": merged.into_iter().collect::<Vec<_>>(),
            "updatedAt": stamp,
        }));
        true
    }

    pub fn forget_work(&mut self, work_id: &str, at: i64) -> bool {
        let id = work_id.trim();
        if id.is_empty() { return false; }
        let entry = self.entries.get(id);
        let baseline = self.baselines.get(id);
        let stamp = next_stamp(at, &[
            entry.map(|e| i(e, "statusUpdatedAt")).unwrap_or(-1),
            entry.map(|e| i(e, "groupUpdatedAt")).unwrap_or(-1),
            baseline.map(|b| i(b, "updatedAt")).unwrap_or(-1),
            self.deleted_works.get(id).copied().unwrap_or(-1),
        ]);
        self.deleted_works.insert(id.to_string(), stamp);
        self.entries.remove(id);
        self.baselines.remove(id);
        self.events.retain(|_, ev| s(ev, "workId") != id || i(ev, "detectedAt") < stamp);
        true
    }

    pub fn record_update_events(&mut self, events: &[Value]) -> i64 {
        let mut changed = 0i64;
        for ev in events {
            let work_id = s(ev, "workId");
            let episode_id = s(ev, "episodeId");
            let detected = i(ev, "detectedAt");
            if work_id.trim().is_empty() || episode_id.trim().is_empty() || detected < 0 {
                continue;
            }
            let key = event_key(work_id, episode_id);
            if self.events.contains_key(&key) { continue; }
            if self.deleted_works.get(work_id).copied().unwrap_or(i64::MAX) >= detected {
                continue;
            }
            self.events.insert(key, ev.clone());
            changed += 1;
        }
        changed
    }

    pub fn update_event_for(&self, work_id: &str, episode_id: &str) -> Value {
        self.events.get(&event_key(work_id, episode_id)).cloned().unwrap_or(Value::Null)
    }

    pub fn with_preferences(&mut self, auto_mark_watched: Option<bool>, auto_archive_ended: Option<bool>, at: i64) -> bool {
        let next_mark = auto_mark_watched.unwrap_or_else(|| b(&self.preferences, "autoMarkWatched"));
        let next_archive = auto_archive_ended.unwrap_or_else(|| b(&self.preferences, "autoArchiveEnded"));
        if next_mark == b(&self.preferences, "autoMarkWatched")
            && next_archive == b(&self.preferences, "autoArchiveEnded")
        {
            return false;
        }
        let stamp = next_stamp(at, &[i(&self.preferences, "updatedAt")]);
        self.preferences = json!({
            "autoMarkWatched": next_mark,
            "autoArchiveEnded": next_archive,
            "updatedAt": stamp,
        });
        true
    }

    pub fn sorted_events(&self) -> Vec<Value> {
        let mut out: Vec<Value> = self.events.values().cloned().collect();
        out.sort_by_key(|v| (i(v, "detectedAt"), s(v, "workId").to_string(), s(v, "episodeId").to_string()));
        out
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = FollowBookState::try_parse(q.get("document").unwrap_or(&json!({})));
    let at = i(q, "at");
    let ids: Vec<String> = q.get("workIds").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    match action {
        "groupById" => st.group_by_id(s(q, "groupId")),
        "createGroup" => st.create_group(s(q, "groupId"), s(q, "name"), at).unwrap_or_else(|e| json!({ "error": e })),
        "restoreGroup" => json!({ "restored": st.restore_group(s(q, "groupId"), at) }),
        "deleteGroup" => json!({ "deleted": st.delete_group(s(q, "groupId"), at) }),
        "restoreGroupFull" => {
            let ids: Vec<String> = q.get("workIds").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            st.restore_group_full(
                s(q, "groupId"), s(q, "name"),
                q.get("createdAt").and_then(Value::as_i64).unwrap_or(0),
                &ids, at,
            ).map(|restored| json!({ "restored": restored }))
             .unwrap_or_else(|e| json!({ "error": e }))
        }
        "setWorkStatus" => json!({ "changed": st.set_work_status(s(q, "workId"), q.get("status").and_then(Value::as_str), at) }),
        "setWorksStatus" => json!({ "changed": st.set_works_status(&ids, q.get("status").and_then(Value::as_str), at) }),
        "setWorkGroup" => st.set_work_group(s(q, "workId"), q.get("groupId").and_then(Value::as_str), at)
            .map(|changed| json!({ "changed": changed })).unwrap_or_else(|e| json!({ "error": e })),
        "assignWorksToGroup" => st.assign_works_to_group(&ids, q.get("groupId").and_then(Value::as_str), at)
            .map(|changed| json!({ "changed": changed })).unwrap_or_else(|e| json!({ "error": e })),
        "baselineFor" => json!({ "known": st.baseline_for(s(q, "workId")).into_iter().collect::<Vec<_>>() }),
        "updateBaseline" => json!({ "changed": st.update_baseline(s(q, "workId"), &ids, at) }),
        "forgetWork" => json!({ "forgotten": st.forget_work(s(q, "workId"), at) }),
        "recordUpdateEvents" => json!({
            "changed": st.record_update_events(q.get("events").and_then(Value::as_array).unwrap_or(&Vec::new()))
        }),
        "updateEventFor" => st.update_event_for(s(q, "workId"), s(q, "episodeId")),
        "withPreferences" => json!({
            "changed": st.with_preferences(q.get("autoMarkWatched").and_then(Value::as_bool), q.get("autoArchiveEnded").and_then(Value::as_bool), at)
        }),
        "toJson" => st.to_json(),
        "tryParse" => FollowBookState::try_parse(q.get("document").unwrap_or(q)).to_json(),
        _ => json!({ "error": "unknown follow_book_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_validation_and_monotonic_stamp() {
        let mut st = FollowBookState::new();
        assert!(st.create_group("g1", "追更", 100).is_ok());
        assert!(st.set_work_group("w1", Some("missing"), 100).is_err());
        assert_eq!(st.set_work_group("w1", Some("g1"), 100), Ok(true));
        // 对齐上游 `_nextStamp`：请求时间戳已经大于所有旧时间戳时直接取请求值。
        assert_eq!(st.entries["w1"]["groupUpdatedAt"], 100);
        assert_eq!(st.set_work_group("w1", Some("g1"), 50), Ok(false));
    }

    #[test]
    fn delete_group_keeps_work_status_and_undo_restores_members() {
        let mut st = FollowBookState::new();
        assert!(st.create_group("g1", "周末", 100).is_ok());
        assert_eq!(st.set_work_group("w1", Some("g1"), 110), Ok(true));
        assert!(st.set_work_status("w1", Some("watching"), 120));
        assert!(st.update_baseline("w1", &["e1".into()], 130));
        let snapshot = st.to_json();
        assert!(st.delete_group("g1", 140));
        assert_eq!(st.group_id_for("w1"), None);
        assert_eq!(st.explicit_status_for("w1"), Some("watching".into()));
        assert_eq!(st.baseline_for("w1").len(), 1);
        let mut undone = FollowBookState::try_parse(&snapshot);
        assert_eq!(undone.group_id_for("w1").as_deref(), Some("g1"));
        // 墓碑晚于删除时刻的复活（上游 undo 旧快照路径）
        assert_eq!(st.restore_group_full("g1", "周末", 100, &["w1".into()], 150), Ok(true));
        assert_eq!(st.group_id_for("w1").as_deref(), Some("g1"));
    }

    #[test]
    fn forget_filters_late_events_and_baseline_only_grows() {
        let mut st = FollowBookState::new();
        assert!(st.update_baseline("w1", &["e1".into()], 100));
        assert!(!st.update_baseline("w1", &[], 200));
        assert!(st.update_baseline("w1", &["e1".into(), "e2".into()], 200));
        assert_eq!(st.baseline_for("w1").len(), 2);
        st.record_update_events(&[json!({"workId":"w1","episodeId":"e3","detectedAt":50})]);
        assert!(st.forget_work("w1", 300));
        assert!(st.baseline_for("w1").is_empty());
        assert_eq!(st.record_update_events(&[json!({"workId":"w1","episodeId":"e3","detectedAt":100})]), 0);
    }
}
