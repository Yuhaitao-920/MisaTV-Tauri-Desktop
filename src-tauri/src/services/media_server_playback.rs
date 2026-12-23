//! Jellyfin / Emby 续播计划与「本次播放」结束归属（移植上游
//! `services/media/media_server_playback.dart`）。
//!
//! 边界：
//! - 只读 `media:<serverId>|<itemId>` 键的历史，不写 A 的历史；
//! - 远端已看 / 冲突 / 进度未知时返回 `choose`，由用户选择；
//! - 播放结束只认本次开始之后写入的条目，绝不把旧历史当作本次观看结果；
//! - 切集后按实际 itemId 归属，不沿用最初选中的条目。

use serde_json::{json, Value};

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn i64_of(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn bool_of(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn media_server_history_key(server_id: &str, item_id: &str) -> String {
    format!("media:{server_id}|{item_id}")
}

/// 读取指定服务器条目的本机历史；没有或时长未知返回 None。
pub fn local_progress_of(history: &[Value], server_id: &str, item_id: &str) -> Option<Value> {
    let key = media_server_history_key(server_id, item_id);
    for item in history {
        if s(item, "key") != key {
            continue;
        }
        let duration_ms = i64_of(item, "durationMs");
        if duration_ms <= 0 {
            return None;
        }
        let position_ms = i64_of(item, "positionMs");
        return Some(json!({
            "itemId": item_id,
            "positionMs": position_ms,
            "durationMs": duration_ms,
            "played": position_ms.saturating_mul(100) >= duration_ms.saturating_mul(95),
            "updatedAtMs": i64_of(item, "updatedAt"),
        }));
    }
    None
}

/// 把同步比较结果落实为起播位置；冲突/未知/远端已看都要求用户选择。
pub fn plan_media_server_resume(decision: &Value, local: Option<&Value>) -> Value {
    let remote = decision.get("remote").cloned().unwrap_or(Value::Null);
    let action = s(decision, "action");
    let reason = s(decision, "reason");
    let local_position = local.map(|l| i64_of(l, "positionMs")).unwrap_or(0);
    let has_local_progress = local.is_some_and(|l| {
        i64_of(l, "positionMs") > 0 && !bool_of(l, "played")
    });

    let build = |act: &str, pos: i64, why: &str| -> Value {
        json!({
            "action": act,
            "positionMs": pos,
            "needsChoice": act == "choose",
            "local": local.cloned().unwrap_or(Value::Null),
            "remote": remote.clone(),
            "reason": why,
        })
    };

    match action.as_str() {
        "none" | "push" => {
            if has_local_progress {
                build("useLocal", local_position, &reason)
            } else {
                build("fromStart", 0, &reason)
            }
        }
        "pull" => {
            if remote.is_null() {
                build("fromStart", 0, "远端没有可用进度")
            } else if bool_of(&remote, "played") {
                build(
                    "choose",
                    local_position,
                    "远端已看完，请选择从头播放还是使用本地进度",
                )
            } else if i64_of(&remote, "positionMs") <= 0 {
                build("fromStart", 0, "远端进度为 0")
            } else {
                build("useRemote", i64_of(&remote, "positionMs"), &reason)
            }
        }
        _ => build("choose", local_position, &reason),
    }
}

/// 找出本次播放开始之后写入、且属于本次可选条目的最新历史。
/// 旧历史（开始前写入）返回 None：页面返回不等于用户已看完。
pub fn resolve_media_server_playback_outcome(
    history: &[Value],
    server_id: &str,
    item_ids: &[String],
    started_at_ms: i64,
    episode_labels: &Value,
    current_item_id: Option<&str>,
) -> Option<Value> {
    if item_ids.is_empty() || server_id.is_empty() {
        return None;
    }
    let prefix = format!("media:{server_id}|");
    let mut best: Option<Value> = None;
    for item in history {
        let key = s(item, "key");
        if !key.starts_with(&prefix) {
            continue;
        }
        let item_id = &key[prefix.len()..];
        if !item_ids.iter().any(|id| id == item_id) {
            continue;
        }
        if let Some(cur) = current_item_id {
            if !cur.is_empty() && item_id != cur {
                continue;
            }
        }
        let updated_at = i64_of(item, "updatedAt");
        if updated_at <= started_at_ms {
            continue;
        }
        let duration_ms = i64_of(item, "durationMs");
        if duration_ms <= 0 {
            continue;
        }
        let expected_label = episode_labels.get(item_id).and_then(Value::as_str).unwrap_or("");
        let ep_name = s(item, "episodeName");
        if !expected_label.is_empty() && !ep_name.is_empty() && ep_name != expected_label {
            continue;
        }
        let best_at = best.as_ref().map(|b| i64_of(b, "updatedAtMs")).unwrap_or(i64::MIN);
        if best.is_some() && updated_at < best_at {
            continue;
        }
        let position_ms = i64_of(item, "positionMs");
        best = Some(json!({
            "itemId": item_id,
            "positionMs": position_ms,
            "durationMs": duration_ms,
            "played": position_ms.saturating_mul(100) >= duration_ms.saturating_mul(95),
            "updatedAtMs": updated_at,
        }));
    }
    best
}

/// 从前端 JSON 参数落实续播计划。
pub fn plan_from_json(v: &Value) -> Value {
    let local = v.get("local").filter(|x| !x.is_null());
    plan_media_server_resume(
        v.get("decision").unwrap_or(&Value::Null),
        local,
    )
}

/// 从前端 JSON 参数解析本次播放归属。
pub fn outcome_from_json(v: &Value) -> Option<Value> {
    let history = v
        .get("history")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let item_ids: Vec<String> = v
        .get("itemIds")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let current = v
        .get("currentItemId")
        .and_then(Value::as_str)
        .filter(|x| !x.is_empty());
    resolve_media_server_playback_outcome(
        &history,
        &s(v, "serverId"),
        &item_ids,
        i64_of(v, "startedAtMs"),
        v.get("episodeLabels").unwrap_or(&Value::Null),
        current,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hist(key: &str, pos: i64, dur: i64, at: i64, ep: &str) -> Value {
        json!({
            "key": key, "positionMs": pos, "durationMs": dur,
            "updatedAt": at, "episodeName": ep,
        })
    }

    #[test]
    fn history_key_and_local_progress() {
        assert_eq!(media_server_history_key("s1", "i9"), "media:s1|i9");
        let h = vec![
            hist("media:s1|i9", 960_000, 1_000_000, 500, "第3集"),
            hist("media:s1|i8", 100_000, 1_000_000, 600, "第2集"),
        ];
        let p = local_progress_of(&h, "s1", "i9").unwrap();
        assert_eq!(p["positionMs"], 960_000);
        assert_eq!(p["played"], true);
        assert!(local_progress_of(&h, "s1", "missing").is_none());
    }

    #[test]
    fn none_and_push_use_local_when_unfinished() {
        let local = json!({"positionMs": 300_000, "played": false});
        for action in ["none", "push"] {
            let r = plan_media_server_resume(&json!({"action": action, "reason": "ok"}), Some(&local));
            assert_eq!(r["action"], "useLocal");
            assert_eq!(r["positionMs"], 300_000);
        }
        let r = plan_media_server_resume(&json!({"action": "none", "reason": "ok"}), None);
        assert_eq!(r["action"], "fromStart");
    }

    #[test]
    fn pull_remote_played_requires_choice() {
        let d = json!({"action": "pull", "reason": "remote newer",
            "remote": {"positionMs": 800000, "played": true}});
        let r = plan_media_server_resume(&d, None);
        assert_eq!(r["action"], "choose");
        assert_eq!(r["needsChoice"], true);
    }

    #[test]
    fn pull_remote_zero_or_missing_from_start() {
        let d = json!({"action": "pull", "reason": "x", "remote": {"positionMs": 0, "played": false}});
        assert_eq!(plan_media_server_resume(&d, None)["action"], "fromStart");
        assert_eq!(plan_media_server_resume(&json!({"action": "pull"}), None)["action"], "fromStart");
    }

    #[test]
    fn pull_uses_remote_when_valid() {
        let d = json!({"action": "pull", "reason": "remote newer",
            "remote": {"positionMs": 420000, "played": false}});
        let r = plan_media_server_resume(&d, None);
        assert_eq!(r["action"], "useRemote");
        assert_eq!(r["positionMs"], 420_000);
    }

    #[test]
    fn outcome_only_accepts_this_session_writes() {
        let h = vec![
            hist("media:s1|i1", 500_000, 1_000_000, 100, "第1集"),
            hist("media:s1|i2", 300_000, 1_000_000, 1000, "第2集"),
            hist("media:s1|i3", 960_000, 1_000_000, 1200, "第3集"),
            hist("media:s1|i2", 700_000, 1_000_000, 1500, "第1集"),
        ];
        let ids = vec!["i1".into(), "i2".into(), "i3".into()];
        let labels = json!({"i2": "第2集", "i3": "第3集"});
        let r = resolve_media_server_playback_outcome(&h, "s1", &ids, 500, &labels, None).unwrap();
        assert_eq!(r["itemId"], "i3");
        assert_eq!(r["updatedAtMs"], 1200);
        assert_eq!(r["played"], true);
        // 切集后只回写当前 itemId，且 episodeName 不符的历史被拒。
        let only_i2 = resolve_media_server_playback_outcome(&h, "s1", &ids, 500, &labels, Some("i2")).unwrap();
        assert_eq!(only_i2["itemId"], "i2");
        assert_eq!(only_i2["positionMs"], 300_000);
        assert!(resolve_media_server_playback_outcome(&h, "s1", &ids, 2000, &labels, None).is_none());
    }
}
