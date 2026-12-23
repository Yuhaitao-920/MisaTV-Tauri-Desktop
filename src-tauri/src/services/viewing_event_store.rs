//! 年度观看事件持久化：按成员去重追加，重启重放不增加时长。
//! 对齐上游 `lib/services/viewing/viewing_event_store.dart`。
//!
//! 事件格式与上游 `ViewingEvent` 完全一致；本文件只做存储，不重算汇总。
//! 白名单序列化：绝不写播放地址 / 请求头 / 凭据。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const MAX_EVENTS: usize = 20_000;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ViewingEvent {
    pub id: String,
    pub member_id: String,
    pub profile_id: String,
    pub work_id: String,
    /// 本地兼容字段：年度报告按作品展示标题；仍不含地址/凭据。
    pub work_title: String,
    pub episode_id: Option<String>,
    pub session_id: Option<String>,
    pub started_at_ms: i64,
    pub ended_at_ms: i64,
    pub active_ms: i64,
    pub utc_offset_minutes: i32,
    pub source: String,
    pub incognito: bool,
}

impl ViewingEvent {
    pub fn is_valid(&self) -> bool {
        !self.id.is_empty()
            && !self.member_id.is_empty()
            && !self.work_id.is_empty()
            && self.active_ms > 0
            && self.started_at_ms > 0
            && self.ended_at_ms >= self.started_at_ms
    }

    /// 事件白名单：不写播放地址/请求头/凭据。
    pub fn to_whitelisted_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("id".into(), Value::String(self.id.clone()));
        m.insert("memberId".into(), Value::String(self.member_id.clone()));
        m.insert("profileId".into(), Value::String(self.profile_id.clone()));
        m.insert("workId".into(), Value::String(self.work_id.clone()));
        if !self.work_title.is_empty() {
            m.insert("workTitle".into(), Value::String(self.work_title.clone()));
        }
        if let Some(v) = &self.episode_id {
            if !v.is_empty() {
                m.insert("episodeId".into(), Value::String(v.clone()));
            }
        }
        if let Some(v) = &self.session_id {
            if !v.is_empty() {
                m.insert("sessionId".into(), Value::String(v.clone()));
            }
        }
        m.insert("startedAtMs".into(), Value::from(self.started_at_ms));
        m.insert("endedAtMs".into(), Value::from(self.ended_at_ms));
        m.insert("activeMs".into(), Value::from(self.active_ms));
        m.insert("utcOffsetMinutes".into(), Value::from(self.utc_offset_minutes));
        m.insert(
            "source".into(),
            Value::String(if self.source.is_empty() {
                "player".into()
            } else {
                self.source.clone()
            }),
        );
        m.insert("incognito".into(), Value::Bool(self.incognito));
        Value::Object(m)
    }

    pub fn from_json(v: &Value) -> Option<Self> {
        let obj = v.as_object()?;
        let str_field = |k: &str| -> String {
            obj.get(k).and_then(Value::as_str).unwrap_or("").to_string()
        };
        let opt_field = |k: &str| -> Option<String> {
            let s = str_field(k);
            if s.is_empty() { None } else { Some(s) }
        };
        let num = |k: &str| -> i64 { obj.get(k).and_then(Value::as_i64).unwrap_or(0) };
        let e = Self {
            id: str_field("id"),
            member_id: str_field("memberId"),
            profile_id: str_field("profileId"),
            work_id: str_field("workId"),
            work_title: str_field("workTitle"),
            episode_id: opt_field("episodeId"),
            session_id: opt_field("sessionId"),
            started_at_ms: num("startedAtMs"),
            ended_at_ms: num("endedAtMs"),
            active_ms: num("activeMs"),
            utc_offset_minutes: obj
                .get("utcOffsetMinutes")
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32,
            source: str_field("source"),
            incognito: obj.get("incognito").and_then(Value::as_bool).unwrap_or(false),
        };
        e.is_valid().then_some(e)
    }
}

/// 读取事件列表（容错：非数组/损坏项直接丢弃）。
pub fn load_events(raw: &Value) -> Vec<ViewingEvent> {
    let Some(list) = raw.get("events").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter().filter_map(ViewingEvent::from_json).collect()
}

/// 追加并去重（按事件 id）；同一 id 只接受更新的累计快照，绝不回退。
pub fn append_events(
    existing: &[ViewingEvent],
    incoming: &[Value],
    viewer_id: Option<&str>,
) -> (Vec<ViewingEvent>, bool) {
    let mut by_id: std::collections::HashMap<String, ViewingEvent> = existing
        .iter()
        .filter(|e| viewer_id.map_or(true, |v| e.member_id == v))
        .map(|e| (e.id.clone(), e.clone()))
        .collect();
    let mut changed = false;
    for raw in incoming {
        let Some(event) = ViewingEvent::from_json(raw) else {
            continue;
        };
        if event.id.is_empty() || event.member_id.is_empty() {
            continue;
        }
        if let Some(v) = viewer_id {
            if event.member_id != v {
                continue;
            }
        }
        let replace = match by_id.get(&event.id) {
            None => true,
            Some(old) => {
                event.ended_at_ms > old.ended_at_ms
                    || (event.ended_at_ms == old.ended_at_ms && event.active_ms >= old.active_ms)
            }
        };
        if replace {
            by_id.insert(event.id.clone(), event);
            changed = true;
        }
    }
    if !changed {
        return (existing.to_vec(), false);
    }
    let mut list: Vec<ViewingEvent> = by_id.into_values().collect();
    list.sort_by_key(|e| e.started_at_ms);
    if list.len() > MAX_EVENTS {
        list.drain(..list.len() - MAX_EVENTS);
    }
    (list, true)
}

pub fn to_store_json(events: &[ViewingEvent]) -> Value {
    serde_json::json!({
        "version": 1,
        "events": events.iter().map(ViewingEvent::to_whitelisted_json).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(id: &str, ended: i64, active: i64) -> Value {
        serde_json::json!({
            "id": id, "memberId": "m1", "profileId": "default", "workId": "site|vod",
            "startedAtMs": 1000, "endedAtMs": ended, "activeMs": active,
            "utcOffsetMinutes": 480, "source": "player", "incognito": false,
            "url": "https://secret.example/video.m3u8", "headers": {"Cookie": "token=abc"}
        })
    }

    #[test]
    fn dedupes_same_id_and_never_rolls_back() {
        let (list, changed) = append_events(&[], &[event("e1", 5000, 4000)], Some("m1"));
        assert!(changed);
        assert_eq!(list.len(), 1);
        // 旧快照不得回退
        let (list2, changed2) = append_events(&list, &[event("e1", 3000, 2000)], Some("m1"));
        assert!(!changed2);
        assert_eq!(list2[0].active_ms, 4000);
        // 更新的累计快照生效
        let (list3, changed3) = append_events(&list2, &[event("e1", 9000, 8000)], Some("m1"));
        assert!(changed3);
        assert_eq!(list3[0].ended_at_ms, 9000);
        assert_eq!(list3[0].active_ms, 8000);
    }

    #[test]
    fn whitelist_strips_url_and_headers() {
        let (list, _) = append_events(&[], &[event("e1", 5000, 4000)], None);
        let json = to_store_json(&list).to_string();
        assert!(!json.contains("secret.example"));
        assert!(!json.contains("Cookie"));
        assert!(!json.contains("token=abc"));
    }

    #[test]
    fn enforces_member_binding() {
        let (list, changed) = append_events(&[], &[event("e1", 5000, 4000)], Some("m2"));
        assert!(!changed);
        assert!(list.is_empty());
    }

    #[test]
    fn rejects_invalid_events() {
        let bad = serde_json::json!({"id": "", "memberId": "m1", "workId": "w", "startedAtMs": 100, "endedAtMs": 200, "activeMs": 100});
        assert!(!append_events(&[], &[bad], None).1);
    }

    #[test]
    fn caps_at_max_events() {
        let mut initial = Vec::new();
        for i in 0..MAX_EVENTS + 12 {
            initial.push(ViewingEvent {
                id: format!("e{i}"),
                member_id: "m1".into(),
                work_id: "w".into(),
                started_at_ms: i as i64,
                ended_at_ms: i as i64 + 100,
                active_ms: 100,
                ..Default::default()
            });
        }
        let fresh = serde_json::json!({
            "id": "new", "memberId": "m1", "workId": "w",
            "startedAtMs": 99998, "endedAtMs": 99999, "activeMs": 100,
        });
        let (out, _) = append_events(&initial, &[fresh], None);
        assert_eq!(out.len(), MAX_EVENTS);
        assert_eq!(out.last().unwrap().id, "new");
    }
}
