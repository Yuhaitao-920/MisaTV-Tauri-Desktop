//! 对齐上游 `ui/widgets/follow_center/follow_panels.dart`：追剧剧集面板、
//! 移动面板、偏好面板、分组编辑与删除分组的纯决策。
use serde_json::{json, Value};

use super::follow_format::{format_duration, progress_percent};

pub const GROUP_NAME_MAX: usize = 24;

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn i64_of(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn bool_of(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

pub fn episode_row(ep: &Value, q: &Value) -> Value {
    let watched = bool_of(ep, "watched");
    let position = i64_of(ep, "positionMs");
    let duration = i64_of(ep, "durationMs");
    let partial = !watched && duration > 0 && position > 0 && position < duration;
    let untrusted = bool_of(q, "untrusted");
    let special = bool_of(q, "special");
    let has_new = bool_of(q, "hasNewEvent");
    let available = ep.get("available").and_then(Value::as_bool).unwrap_or(true);
    let mut badges: Vec<Value> = Vec::new();
    if special {
        badges.push(json!({"label": "特别篇", "tone": "info"}));
    }
    if untrusted {
        badges.push(json!({"label": "身份待确认", "tone": "warning"}));
    } else if ep.get("order").is_none() {
        badges.push(json!({"label": "顺序未知", "tone": "warning"}));
    }
    if !available {
        badges.push(json!({"label": "不可用", "tone": "muted"}));
        if !ep.get("scheduledAt").is_none() {
            badges.push(json!({
                "label": if bool_of(ep, "estimated") { "预计" } else { "待上线" },
                "tone": if bool_of(ep, "estimated") { "warning" } else { "info" },
            }));
        }
    }
    if has_new {
        badges.push(json!({"label": "上新", "tone": "accent"}));
    }
    let progress_text = if partial {
        Some(format!(
            "看到 {}% · {} / {}",
            progress_percent(position, duration),
            format_duration(position),
            format_duration(duration),
        ))
    } else {
        None
    };
    json!({
        "label": s(ep, "label"),
        "watched": watched,
        "toggleLabel": if watched { "已看" } else { "未看" },
        "semanticLabel": format!("{}：{}，点击标记为{}",
            s(ep, "label"),
            if watched { "已看" } else { "未看" },
            if watched { "未看" } else { "已看" }),
        "partial": partial,
        "progressText": progress_text,
        "badges": badges,
        "canToggle": bool_of(q, "canToggle"),
        "canPlay": bool_of(q, "canPlay"),
    })
}

pub fn move_panel(q: &Value) -> Value {
    let work_ids = q.get("workIds").and_then(Value::as_array).cloned().unwrap_or_default();
    let empty = json!({});
    let summaries = q.get("summaries").unwrap_or(&empty);
    let titles = q.get("workTitles").unwrap_or(&empty);
    let count = work_ids.len();
    let single_title = if count == 1 {
        titles.get(s(&work_ids[0], "id").is_empty().then_some("").unwrap_or(""))
            .or_else(|| titles.get(work_ids[0].as_str().unwrap_or("")))
            .and_then(Value::as_str)
            .map(|t| t.to_string())
            .unwrap_or_else(|| work_ids[0].as_str().unwrap_or("").to_string())
    } else {
        String::new()
    };
    let all_status = |want: &str| {
        count > 0 && work_ids.iter().all(|id| {
            let key = id.as_str().unwrap_or("");
            summaries.get(key).and_then(|s| s.get("explicitStatus")).and_then(Value::as_str)
                == Some(want)
        })
    };
    let all_group = |want: Option<&str>| {
        count > 0 && work_ids.iter().all(|id| {
            let key = id.as_str().unwrap_or("");
            let g = summaries.get(key).and_then(|s| s.get("groupId")).and_then(Value::as_str);
            match want {
                None => g.is_none(),
                Some(w) => g == Some(w),
            }
        })
    };
    let any_grouped = work_ids.iter().any(|id| {
        summaries
            .get(id.as_str().unwrap_or(""))
            .and_then(|s| s.get("groupId"))
            .is_some()
    });
    json!({
        "title": "移动到",
        "subtitle": if count == 1 { single_title } else { format!("已选 {count} 部作品") },
        "statusTitle": "追剧状态",
        "groupTitle": "分组",
        "anyGrouped": any_grouped,
        "allWatching": all_status("watching"),
        "allPaused": all_status("paused"),
        "allCompleted": all_status("completed"),
        "allUngrouped": all_group(None),
        "saving": bool_of(q, "saving"),
    })
}

pub fn prefs_panel(q: &Value) -> Value {
    let saving = bool_of(q, "saving");
    json!({
        "title": "追剧偏好",
        "saving": saving,
        "autoMark": {
            "label": "看完自动标记已看",
            "description": "播放器播完一集时自动记为已看；关闭后只由你手动标记。",
            "value": bool_of(q, "autoMarkWatched"),
            "enabled": !saving,
        },
        "autoArchive": {
            "label": "完结后自动归档",
            "description": "仅当作品有可靠完结标记、正片全部看完且偏好开启时，自动归入「已看完」；已追平但仍在连载不会归档。",
            "value": bool_of(q, "autoArchiveEnded"),
            "enabled": !saving,
        },
        "footnote": "偏好随当前档案与订阅的追剧数据一起保存，并与播放器共用同一份设置。",
    })
}

pub fn validate_group_name(raw: &str, existing: &[String], current: Option<&str>) -> String {
    let name = raw.trim();
    if name.is_empty() {
        return "分组名不能为空".to_string();
    }
    if name.chars().count() > GROUP_NAME_MAX {
        return format!("分组名最多 {GROUP_NAME_MAX} 个字");
    }
    if existing.iter().any(|e| {
        e.eq_ignore_ascii_case(name) && Some(e.as_str()) != current
    }) {
        return "分组名已存在".to_string();
    }
    String::new()
}

pub fn delete_group_panel(group_name: &str) -> Value {
    json!({
        "title": "删除分组",
        "confirmQuestion": format!("确定删除分组「{group_name}」吗？"),
        "notice": "组内作品不会被删除，收藏、历史与观看进度都会保留，作品会回到默认分类。",
        "cancelLabel": "取消",
        "confirmLabel": "删除",
    })
}

/// 上游 `AppState._followWorkForDetail`、`FollowCenterPage._fallbackCatalog`、
/// `FollowCenter._selectAllVisible` 1:1 委托。
pub fn follow_work_for_detail(q: &Value) -> Value {
    super::v373_private_algorithm_ops::follow_work_for_detail_delegate(q)
}
pub fn fallback_catalog(q: &Value) -> Value {
    super::v373_private_algorithm_ops::fallback_catalog_delegate(q)
}
pub fn select_all_visible(q: &Value) -> Value {
    super::v373_private_algorithm_ops::select_all_visible_delegate(q)
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("move") {
        "followWorkForDetail" => follow_work_for_detail(q),
        "fallbackCatalog" => fallback_catalog(q),
        "selectAllVisible" => select_all_visible(q),
        "episodeRow" => episode_row(q.get("episode").unwrap_or(&json!({})), q),
        "prefs" => prefs_panel(q),
        "validateGroupName" => {
            let existing: Vec<String> = q.get("existing")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();
            json!({
                "error": validate_group_name(
                    s(q, "name"), &existing, q.get("current").and_then(Value::as_str)
                )
            })
        }
        "deleteGroup" => delete_group_panel(s(q, "groupName")),
        _ => move_panel(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn episode_row_badges_and_progress() {
        let r = episode_row(
            &json!({"label": "第1集", "watched": false, "positionMs": 600_000, "durationMs": 1_200_000, "available": false, "scheduledAt": 1, "estimated": true}),
            &json!({"untrusted": true, "special": true, "hasNewEvent": true}),
        );
        assert_eq!(r["toggleLabel"], "未看");
        assert_eq!(r["progressText"], "看到 50% · 10:00 / 20:00");
        let labels: Vec<&str> = r["badges"].as_array().unwrap().iter()
            .map(|b| b["label"].as_str().unwrap()).collect();
        assert_eq!(labels, vec!["特别篇", "身份待确认", "不可用", "预计", "上新"]);
    }

    #[test]
    fn move_panel_detects_uniform_status_and_group() {
        let r = handle(&json!({
            "workIds": ["w1", "w2"],
            "workTitles": {"w1": "甲", "w2": "乙"},
            "summaries": {
                "w1": {"explicitStatus": "watching", "groupId": "g1"},
                "w2": {"explicitStatus": "watching", "groupId": "g1"}
            }
        }));
        assert_eq!(r["subtitle"], "已选 2 部作品");
        assert_eq!(r["allWatching"], true);
        assert_eq!(r["allUngrouped"], false);
        assert_eq!(r["anyGrouped"], true);
    }

    #[test]
    fn group_name_validation_and_delete_notice() {
        assert_eq!(validate_group_name("  ", &[], None), "分组名不能为空");
        assert_eq!(validate_group_name("A".repeat(25).as_str(), &[], None), "分组名最多 24 个字");
        assert_eq!(validate_group_name("好友", &["好友".into()], None), "分组名已存在");
        assert_eq!(validate_group_name("好友", &["好友".into()], Some("好友")), "");
        assert!(delete_group_panel("好友")["notice"].as_str().unwrap().contains("不会被删除"));
    }
}
