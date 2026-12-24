//! 播放助手偏好与观看记录状态（对齐上游
//! `services/player/player_assistant_prefs.dart`）。
//!
//! 关键约束：
//! - 字幕偏移限制 ±60000ms，无痕模式不落盘；删除墓碑时间点晚于更新时间时偏移为 0；
//! - 手动标记已看在无痕模式下拒绝；进度记录只在可信身份下生效；
//! - 书签按 workKey + episodeKey 查询，精确为空时回退同基础集键（跨剪辑版本可见），按位置升序；
//! - 快捷键重绑定显式处理冲突：冲突动作退回默认键或交换键，绝不双绑同一 keyId。

use std::collections::BTreeMap;

use serde_json::{json, Value};

const DEFAULT_KEY_IDS: &[(&str, i64)] = &[
    ("playPause", 32),
    ("seekBack", 37),
    ("seekForward", 39),
    ("volumeDown", 40),
    ("volumeUp", 38),
    ("fullscreen", 113),
    ("subtitleOffset", 79),
    ("bossKey", 27),
];

#[derive(Clone, Debug, Default)]
pub struct AssistantDoc {
    pub offsets: BTreeMap<String, i64>,
    pub updated_at: BTreeMap<String, i64>,
    pub deleted: BTreeMap<String, i64>,
    pub watched: BTreeMap<String, Value>,
    pub bookmarks: Vec<Value>,
    pub shortcuts: BTreeMap<String, i64>,
    pub raw: String,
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

pub fn episode_base_key(episode_key: &str) -> String {
    episode_key.split('@').next().unwrap_or(episode_key).trim().to_string()
}

impl AssistantDoc {
    pub fn new() -> Self {
        let mut shortcuts = BTreeMap::new();
        for (k, v) in DEFAULT_KEY_IDS {
            shortcuts.insert((*k).to_string(), *v);
        }
        Self { shortcuts, ..Default::default() }
    }

    pub fn snapshot_raw(&self) -> String {
        if !self.raw.is_empty() { self.raw.clone() } else { self.to_json().to_string() }
    }

    pub fn restore_raw(&mut self, raw: &str) -> bool {
        if raw.trim().is_empty() {
            self.raw.clear();
            return true;
        }
        let Ok(v) = serde_json::from_str::<Value>(raw) else { return false; };
        self.from_json(&v);
        self.raw = raw.to_string();
        true
    }

    pub fn from_json(&mut self, v: &Value) {
        for (k, val) in v.get("offsets").and_then(Value::as_object).into_iter().flatten() {
            self.offsets.insert(k.clone(), val.as_i64().unwrap_or(0));
        }
        for (k, val) in v.get("updatedAt").and_then(Value::as_object).into_iter().flatten() {
            self.updated_at.insert(k.clone(), val.as_i64().unwrap_or(0));
        }
        for (k, val) in v.get("deleted").and_then(Value::as_object).into_iter().flatten() {
            self.deleted.insert(k.clone(), val.as_i64().unwrap_or(0));
        }
        for (k, val) in v.get("watched").and_then(Value::as_object).into_iter().flatten() {
            self.watched.insert(k.clone(), val.clone());
        }
        self.bookmarks = v.get("bookmarks").and_then(Value::as_array).cloned().unwrap_or_default();
        for (k, val) in v.get("shortcuts").and_then(Value::as_object).into_iter().flatten() {
            if let Some(n) = val.as_i64() { self.shortcuts.insert(k.clone(), n); }
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "offsets": self.offsets,
            "updatedAt": self.updated_at,
            "deleted": self.deleted,
            "watched": self.watched,
            "bookmarks": self.bookmarks,
            "shortcuts": self.shortcuts,
        })
    }

    pub fn offset_ms_for(&self, key: &str, now_ms: i64) -> i64 {
        if let Some(&tomb) = self.deleted.get(key) {
            if self.updated_at.get(key).copied().unwrap_or(0) <= tomb {
                return 0;
            }
        }
        let _ = now_ms;
        self.offsets.get(key).copied().unwrap_or(0)
    }

    pub fn set_offset(&mut self, key: &str, offset_ms: i64, incognito: bool, now_ms: i64) -> bool {
        if incognito || key.is_empty() { return false; }
        let clamped = offset_ms.clamp(-60000, 60000);
        self.deleted.remove(key);
        self.offsets.insert(key.to_string(), clamped);
        self.updated_at.insert(key.to_string(), now_ms);
        true
    }

    pub fn mark_unknown(&mut self, key: &str, now_ms: i64) {
        self.deleted.insert(key.to_string(), now_ms);
    }

    pub fn record_progress(&mut self, q: &Value, now_ms: i64) -> bool {
        let key = s(q, "key");
        if key.is_empty() || b(q, "incognito") || !b(q, "trustedIdentity") { return false; }
        let duration = i(q, "durationMs").max(0);
        let position = i(q, "positionMs").max(0);
        let inc = b(q, "increment");
        let prev = self.watched.get(key).map(|v| i(v, "positionMs")).unwrap_or(0);
        let next = if inc { prev + position } else { position };
        let status = if duration > 0 && next >= duration.saturating_sub(2000) {
            "watched"
        } else {
            "inProgress"
        };
        self.watched.insert(key.to_string(), json!({
            "positionMs": next,
            "durationMs": duration,
            "status": status,
            "updatedAtMs": now_ms,
        }));
        true
    }

    pub fn mark_watched_manual(&mut self, key: &str, duration_ms: i64, incognito: bool, now_ms: i64) -> bool {
        if key.is_empty() || incognito { return false; }
        self.watched.insert(key.to_string(), json!({
            "positionMs": duration_ms.max(0),
            "durationMs": duration_ms.max(0),
            "status": "watched",
            "updatedAtMs": now_ms,
        }));
        true
    }

    pub fn save_all(&mut self, entries: &Value, now_ms: i64) -> bool {
        let Some(map) = entries.as_object() else { return false; };
        let deleted = self.deleted.clone();
        self.watched.clear();
        for (k, v) in map {
            let mut item = v.clone();
            if let Some(obj) = item.as_object_mut() {
                obj.insert("updatedAtMs".into(), json!(now_ms));
            }
            self.watched.insert(k.clone(), item);
        }
        self.deleted = deleted;
        true
    }

    pub fn load_all(&self) -> Value {
        json!({ "entries": self.watched, "bookmarks": self.bookmarks })
    }

    pub fn for_episode(&self, work_key: &str, episode_key: &str) -> Vec<Value> {
        let all: Vec<&Value> = self.bookmarks.iter()
            .filter(|v| s(v, "workKey") == work_key)
            .collect();
        let mut list: Vec<Value> = all.iter()
            .copied()
            .filter(|v| s(v, "episodeKey") == episode_key)
            .cloned()
            .collect();
        if list.is_empty() {
            let base = episode_base_key(episode_key);
            list = all.iter()
                .copied()
                .filter(|v| episode_base_key(s(v, "episodeKey")) == base)
                .cloned()
                .collect();
        }
        list.sort_by_key(|v| i(v, "positionMs"));
        list
    }

    pub fn remember_bookmark(&mut self, q: &Value) -> bool {
        let work_key = s(q, "workKey");
        let episode_key = s(q, "episodeKey");
        if work_key.is_empty() || episode_key.is_empty() || b(q, "incognito") { return false; }
        let position = i(q, "positionMs").max(0);
        if let Some(existing) = self.bookmarks.iter_mut().find(|v| {
            s(v, "workKey") == work_key && s(v, "episodeKey") == episode_key
        }) {
            if let Some(obj) = existing.as_object_mut() {
                obj.insert("positionMs".into(), json!(position));
                obj.insert("note".into(), json!(s(q, "note")));
            }
        } else {
            self.bookmarks.push(json!({
                "workKey": work_key,
                "episodeKey": episode_key,
                "positionMs": position,
                "note": s(q, "note"),
            }));
        }
        true
    }

    pub fn conflict_of(&self, id: &str, key_id: i64) -> Option<String> {
        if key_id <= 0 { return None; }
        self.shortcuts.iter().find(|(k, v)| k.as_str() != id && **v == key_id)
            .map(|(k, _)| k.clone())
    }

    pub fn rebind(&mut self, id: &str, key_id: i64, swap: Option<i64>) -> bool {
        if key_id <= 0 || !self.shortcuts.contains_key(id) { return false; }
        let previous = *self.shortcuts.get(id).unwrap_or(&0);
        let conflict = self.conflict_of(id, key_id);
        self.shortcuts.insert(id.to_string(), key_id);
        if let Some(other) = conflict {
            let default_key = DEFAULT_KEY_IDS.iter().find(|(k, _)| *k == other.as_str()).map(|(_, v)| *v).unwrap_or(previous);
            let mut fallback = swap.unwrap_or(default_key);
            if fallback == key_id { fallback = previous; }
            if fallback == key_id { fallback = default_key; }
            self.shortcuts.insert(other, fallback);
        }
        true
    }

    pub fn restore_defaults(&mut self) {
        self.shortcuts.clear();
        for (k, v) in DEFAULT_KEY_IDS {
            self.shortcuts.insert((*k).to_string(), *v);
        }
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut doc = AssistantDoc::new();
    if let Some(init) = q.get("document").and_then(Value::as_object) {
        doc.from_json(&Value::Object(init.clone()));
    }
    let now = i(q, "nowMs");
    match action {
        "offsetMsFor" => json!({ "offsetMs": doc.offset_ms_for(s(q, "key"), now) }),
        "setOffset" => json!({ "ok": doc.set_offset(s(q, "key"), i(q, "offsetMs"), b(q, "incognito"), now) }),
        "markUnknown" => { doc.mark_unknown(s(q, "key"), now); doc.to_json() }
        "recordProgress" => json!({ "ok": doc.record_progress(q, now) }),
        "markWatchedManual" => json!({
            "ok": doc.mark_watched_manual(s(q, "key"), i(q, "durationMs"), b(q, "incognito"), now)
        }),
        "saveAll" => json!({ "ok": doc.save_all(q.get("entries").unwrap_or(&json!({})), now) }),
        "loadAll" => doc.load_all(),
        "forEpisode" => json!({ "bookmarks": doc.for_episode(s(q, "workKey"), s(q, "episodeKey")) }),
        "remember" => json!({ "ok": doc.remember_bookmark(q) }),
        "conflictOf" => json!({ "conflict": doc.conflict_of(s(q, "id"), i(q, "keyId")) }),
        "rebind" => json!({ "ok": doc.rebind(s(q, "id"), i(q, "keyId"), q.get("swap").and_then(Value::as_i64)) }),
        "restoreDefaults" => { doc.restore_defaults(); doc.to_json() }
        "snapshotRaw" => json!({ "raw": doc.snapshot_raw() }),
        "restoreRaw" => json!({ "ok": doc.restore_raw(s(q, "raw")) }),
        "toJson" => doc.to_json(),
        _ => json!({ "error": "unknown player_assistant_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_clamped_and_tombstoned() {
        let mut d = AssistantDoc::new();
        assert!(d.set_offset("k", 999999, false, 100));
        assert_eq!(d.offset_ms_for("k", 100), 60000);
        d.mark_unknown("k", 200);
        assert_eq!(d.offset_ms_for("k", 200), 0);
        assert!(!d.set_offset("k", 1000, true, 300));
    }

    #[test]
    fn shortcut_rebind_resolves_conflict() {
        let mut d = AssistantDoc::new();
        assert_eq!(d.conflict_of("playPause", 113), Some("fullscreen".into()));
        assert!(d.rebind("playPause", 113, None));
        assert_eq!(d.shortcuts["playPause"], 113);
        assert_eq!(d.shortcuts["fullscreen"], 32);
    }

    #[test]
    fn bookmarks_fallback_to_base_episode() {
        let mut d = AssistantDoc::new();
        d.remember_bookmark(&json!({"workKey":"w","episodeKey":"e1@v2","positionMs":5000}));
        assert_eq!(d.for_episode("w", "e1@v3").len(), 1);
    }
}
