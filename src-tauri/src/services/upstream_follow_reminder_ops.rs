//! 上游 `follow_center` / `follow_reminders` / `fonts` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `FollowCatalog.episodeByToken` / `withStale`、`FollowWatchMark.fromCatalog`、
//! `FollowScopedStore.loadWatchRecords`、`FollowNotificationPayload.tryFromNotificationId`、
//! `FollowReminderState.subscriptionsFor` 与 `HeroFontService.addWithMirrors`。
//! 关键约束：剧集按 episodes→specials→untrusted 顺序查找、stale 复制保留全部字段、
//! 明确 watched 覆盖进度、unwatched 仅当不早于最新进度时清零、通知 ID 严格按
//! JSON 或 NUL 分段解析、GitHub 字体链接前置 gh-proxy 镜像。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

/// 对齐 `FollowCatalog.episodeByToken`：按正片/特典/不可信顺序查找。
pub fn episode_by_token<'a>(catalog: &'a Value, token: &str) -> Option<&'a Value> {
    let clean = token.trim();
    for group in ["episodes", "specials", "untrusted"] {
        if let Some(list) = catalog.get(group).and_then(Value::as_array) {
            if let Some(ep) = list.iter().find(|e| s(e, "token") == clean) {
                return Some(ep);
            }
        }
    }
    None
}

/// 对齐 `FollowCatalog.withStale`：只将 stale 置 true，其余字段保留。
pub fn with_stale(catalog: &Value) -> Value {
    let mut next = catalog.clone();
    next["stale"] = json!(true);
    next
}

/// 对齐 `FollowWatchMark.fromCatalog`：显式 watched 胜出，否则取最新 inProgress。
pub fn from_catalog(episode: &Value, marks: &[Value]) -> Value {
    let mut watched: Option<bool> = None;
    let mut position_ms = 0;
    let mut duration_ms = 0;
    let mut last_played_at_ms = 0;
    let mut latest = -1i64;

    for mark in marks {
        match s(mark, "status") {
            "watched" => watched = Some(true),
            "unwatched" => {
                if watched.is_none() {
                    watched = Some(false);
                }
            }
            "inProgress" => {
                if watched.is_none() {
                    watched = Some(false);
                }
                let updated = i(mark, "updatedAtMs");
                if updated >= latest {
                    latest = updated;
                    position_ms = i(mark, "positionMs");
                    duration_ms = i(mark, "durationMs");
                    last_played_at_ms = updated;
                }
            }
            _ => {}
        }
    }

    let watched_marks: Vec<&Value> = marks
        .iter()
        .filter(|m| s(m, "status") == "watched")
        .collect();
    if !watched_marks.is_empty() {
        watched = Some(true);
        let rec = watched_marks
            .iter()
            .max_by_key(|m| i(m, "updatedAtMs"))
            .copied()
            .unwrap();
        let rec_duration = i(rec, "durationMs");
        if rec_duration > 0 {
            duration_ms = rec_duration;
            position_ms = rec_duration;
        }
        if i(rec, "updatedAtMs") > 0 {
            last_played_at_ms = i(rec, "updatedAtMs");
        }
    } else {
        let unwatched_marks: Vec<&Value> = marks
            .iter()
            .filter(|m| s(m, "status") == "unwatched")
            .collect();
        if !unwatched_marks.is_empty() {
            let rec = unwatched_marks
                .iter()
                .max_by_key(|m| i(m, "updatedAtMs"))
                .copied()
                .unwrap();
            if latest <= i(rec, "updatedAtMs") {
                watched = Some(false);
                position_ms = 0;
            }
        }
    }

    json!({
        "id": s(episode, "token"),
        "label": s(episode, "label"),
        "order": i(episode, "order"),
        "regular": episode.get("regular").cloned().unwrap_or(json!(true)),
        "trusted": episode.get("trusted").cloned().unwrap_or(json!(false)),
        "available": episode.get("available").cloned().unwrap_or(json!(true)),
        "watched": watched,
        "positionMs": position_ms,
        "durationMs": duration_ms,
        "lastPlayedAtMs": last_played_at_ms,
        "scheduledAt": episode.get("scheduledAt").cloned().unwrap_or(Value::Null),
        "estimated": episode.get("estimated").cloned().unwrap_or(json!(false)),
    })
}

/// 对齐 `FollowScopedStore.loadWatchRecords`：按 viewer 作用域读取并解析 watch doc。
pub fn load_watch_records(scoped_raw: &str) -> Value {
    let entries = serde_json::from_str::<Value>(scoped_raw)
        .ok()
        .and_then(|v| v.get("entries").cloned())
        .unwrap_or_else(|| json!({}));
    entries
}

/// 对齐 `FollowNotificationPayload.tryFromNotificationId`：JSON 或 NUL 分段两种格式。
pub fn try_from_notification_id(raw: &str) -> Value {
    let value = raw.trim();
    if value.is_empty() {
        return Value::Null;
    }
    if value.starts_with('{') {
        return serde_json::from_str::<Value>(value)
            .ok()
            .unwrap_or(Value::Null);
    }
    let parts: Vec<&str> = value.split('\u{0000}').collect();
    if parts.len() < 3 {
        return Value::Null;
    }
    let scope = parts[0];
    let work_id = parts[1];
    let token = parts[2..].join("\u{0000}");
    if scope.is_empty() || work_id.is_empty() || token.is_empty() {
        return Value::Null;
    }
    let normalized = normalize_follow_episode_id(work_id, &token);
    json!({
        "scope": scope,
        "workId": work_id,
        "episodeToken": normalized,
        "reminderKey": value,
    })
}

fn normalize_follow_episode_id(work_id: &str, token: &str) -> String {
    if token.starts_with(work_id) {
        token.to_string()
    } else {
        format!("{work_id}::{token}")
    }
}

/// 对齐 `FollowReminderState.subscriptionsFor`：按订阅时间、workId 稳定排序。
pub fn subscriptions_for(subscriptions: &[Value], scope: &str) -> Vec<Value> {
    let mut list: Vec<Value> = subscriptions
        .iter()
        .filter(|s| s.get("scope").and_then(Value::as_str) == Some(scope))
        .cloned()
        .collect();
    list.sort_by(|a, b| {
        let by_time = i(a, "subscribedAt").cmp(&i(b, "subscribedAt"));
        if by_time != std::cmp::Ordering::Equal {
            by_time
        } else {
            s(a, "workId").cmp(s(b, "workId"))
        }
    });
    list
}

/// 对齐 `HeroFontService.addWithMirrors`：GitHub 字体源前置 gh-proxy 镜像。
pub fn add_with_mirrors(urls: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for raw in urls {
        let url = raw.trim();
        if url.is_empty() {
            continue;
        }
        let github = url.starts_with("https://github.com/")
            || url.starts_with("http://github.com/")
            || url.starts_with("https://raw.githubusercontent.com/");
        if github {
            out.push(format!("https://gh-proxy.com/{url}"));
        }
        out.push(url.to_string());
    }
    out
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "episodeByToken" => json!(episode_by_token(
            q.get("catalog").unwrap_or(&json!({})),
            s(q, "token"),
        )),
        "withStale" => with_stale(q.get("catalog").unwrap_or(&json!({}))),
        "fromCatalog" => from_catalog(
            q.get("episode").unwrap_or(&json!({})),
            q["marks"].as_array().map(|a| a.as_slice()).unwrap_or(&[]),
        ),
        "loadWatchRecords" => load_watch_records(s(q, "scopedRaw")),
        "tryFromNotificationId" => try_from_notification_id(s(q, "raw")),
        "subscriptionsFor" => json!(subscriptions_for(
            q["subscriptions"]
                .as_array()
                .map(|a| a.as_slice())
                .unwrap_or_default(),
            s(q, "scope"),
        )),
        "addWithMirrors" => json!(add_with_mirrors(
            &q["urls"]
                .as_array()
                .map(|a| a
                    .iter()
                    .map(|x| x.as_str().unwrap_or("").to_string())
                    .collect::<Vec<String>>())
                .unwrap_or_default(),
        )),
        _ => json!({"error": "unknown upstream_follow_reminder_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn episode_by_token_searches_all_groups_in_order() {
        let cat = json!({
            "episodes": [{"token": "e1"}],
            "specials": [{"token": "s1"}],
            "untrusted": [{"token": "u1"}]
        });
        assert_eq!(episode_by_token(&cat, " s1 ").unwrap()["token"], "s1");
        assert_eq!(episode_by_token(&cat, "u1").unwrap()["token"], "u1");
        assert!(episode_by_token(&cat, "none").is_none());
    }

    #[test]
    fn from_catalog_prefers_explicit_watched() {
        let ep = json!({"token": "w1::1", "label": "第1集", "order": 1});
        let marks = vec![
            json!({"status": "inProgress", "positionMs": 1200, "durationMs": 3000, "updatedAtMs": 200}),
            json!({"status": "watched", "durationMs": 3000, "updatedAtMs": 100}),
        ];
        let out = from_catalog(&ep, &marks);
        assert_eq!(out["watched"], true);
        assert_eq!(out["positionMs"], 3000);
        assert_eq!(out["lastPlayedAtMs"], 100);
    }

    #[test]
    fn from_catalog_unwatched_clears_older_progress() {
        let ep = json!({"token": "w1::2"});
        let marks = vec![
            json!({"status": "inProgress", "positionMs": 500, "durationMs": 3000, "updatedAtMs": 100}),
            json!({"status": "unwatched", "updatedAtMs": 200}),
        ];
        let out = from_catalog(&ep, &marks);
        assert_eq!(out["watched"], false);
        assert_eq!(out["positionMs"], 0);
    }

    #[test]
    fn notification_id_parses_nul_and_json() {
        let out = try_from_notification_id("follow\u{0000}w1\u{0000}e1");
        assert_eq!(out["scope"], "follow");
        assert_eq!(out["episodeToken"], "w1::e1");
        assert_eq!(try_from_notification_id("{\"scope\":\"s\"}")["scope"], "s");
        assert!(try_from_notification_id("too\u{0000}few").is_null());
    }

    #[test]
    fn mirrors_only_for_github_and_sorted_subscriptions() {
        let urls = vec![
            "https://github.com/a/font.ttf".into(),
            "https://cdn.example/f.ttf".into(),
            "".into(),
        ];
        assert_eq!(
            add_with_mirrors(&urls),
            vec![
                "https://gh-proxy.com/https://github.com/a/font.ttf",
                "https://github.com/a/font.ttf",
                "https://cdn.example/f.ttf",
            ]
        );
        let subs = vec![
            json!({"scope": "a", "workId": "w2", "subscribedAt": 1}),
            json!({"scope": "a", "workId": "w1", "subscribedAt": 1}),
            json!({"scope": "b", "workId": "w9", "subscribedAt": 0}),
        ];
        let out = subscriptions_for(&subs, "a");
        assert_eq!(out.len(), 2);
        assert_eq!(out[0]["workId"], "w1");
    }
}
