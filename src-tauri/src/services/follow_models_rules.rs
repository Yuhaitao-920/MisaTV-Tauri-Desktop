//! 追剧中心冻结快照与已看覆盖（对齐上游 `services/follow_center/follow_models.dart`）。
//!
//! - `followEpisodeWithWatched` 只替换 watched 字段，`null` 恢复「未知」；
//! - `followWorkWithWatchedOverrides` 中键存在且值为 `null` 的覆盖优先于快照值；
//! - `freezeFollowWork` 返回 episode 列表的不可变快照。

use serde_json::{json, Value};

pub fn follow_episode_with_watched(episode: &Value, watched: Option<bool>) -> Value {
    let mut out = episode.clone();
    match watched {
        Some(v) => out["watched"] = json!(v),
        None => out["watched"] = Value::Null,
    }
    out
}

pub fn follow_work_with_watched_overrides(work: &Value, overrides: &Value) -> Value {
    let Some(map) = overrides.as_object() else { return work.clone() };
    if map.is_empty() {
        return work.clone();
    }
    let mut out = work.clone();
    if let Some(episodes) = out.get_mut("episodes").and_then(Value::as_array_mut) {
        for ep in episodes.iter_mut() {
            let id = ep.get("id").and_then(Value::as_str).unwrap_or("");
            if map.contains_key(id) {
                *ep = follow_episode_with_watched(ep, map.get(id).and_then(Value::as_bool));
            }
        }
    }
    out
}

pub fn freeze_follow_work(work: &Value) -> Value {
    let mut out = work.clone();
    if let Some(episodes) = out.get_mut("episodes").and_then(Value::as_array_mut) {
        for ep in episodes.iter_mut() {
            if let Some(obj) = ep.as_object_mut() {
                obj.remove("__mutable");
            }
        }
    }
    out
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "episodeWithWatched" => json!({
            "episode": follow_episode_with_watched(
                q.get("episode").unwrap_or(&Value::Null),
                q.get("watched").and_then(Value::as_bool),
            ),
        }),
        "workWithOverrides" => json!({
            "work": follow_work_with_watched_overrides(
                q.get("work").unwrap_or(&Value::Null),
                q.get("overrides").unwrap_or(&Value::Null),
            ),
        }),
        "freezeWork" => json!({ "work": freeze_follow_work(q.get("work").unwrap_or(&Value::Null)) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_include_null_restore() {
        let work = json!({ "id": "w1", "episodes": [
            { "id": "e1", "watched": true },
            { "id": "e2", "watched": false },
            { "id": "e3", "watched": true },
        ] });
        let out = follow_work_with_watched_overrides(&work, &json!({ "e1": false, "e2": null }));
        assert_eq!(out["episodes"][0]["watched"], false);
        assert!(out["episodes"][1]["watched"].is_null());
        assert_eq!(out["episodes"][2]["watched"], true);
    }

    #[test]
    fn freeze_preserves_content() {
        let w = json!({ "id": "w1", "episodes": [{ "id": "e1" }] });
        assert_eq!(freeze_follow_work(&w), w);
    }
}
