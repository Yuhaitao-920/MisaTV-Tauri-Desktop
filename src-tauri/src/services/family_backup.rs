//! 对齐上游 `ui/widgets/family_profiles/family_backup_picker.dart` 与
//! `family_member_backup_preview.dart`：家庭成员备份选择、静默导入门禁与预览。
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn is_default(m: &Value) -> bool {
    m.get("isDefault").and_then(Value::as_bool).unwrap_or(false)
}

fn short_id(id: &str) -> String {
    let chars: Vec<char> = id.chars().collect();
    if chars.len() <= 4 {
        id.to_string()
    } else {
        chars[chars.len() - 4..].iter().collect()
    }
}

fn member_by_id<'a>(members: &'a [Value], id: &str) -> Option<&'a Value> {
    members.iter().find(|m| s(m, "id") == id)
}

pub fn blocked_reason(members: &[Value], importing: bool, legacy: bool, source_id: &str) -> String {
    if members.is_empty() {
        return "没有可用档案，无法继续。".to_string();
    }
    if !importing {
        return String::new();
    }
    if legacy {
        return if members.iter().any(is_default) {
            String::new()
        } else {
            "旧版备份只能恢复到默认档案，但当前没有默认档案，已阻止导入。".to_string()
        };
    }
    if source_id.trim().is_empty() {
        return "备份未携带可识别的档案标识（未配对），已阻止静默导入。".to_string();
    }
    if member_by_id(members, source_id).is_none() {
        return format!(
            "备份来自未知档案（标识 #{}），与当前档案不匹配，已阻止导入。",
            short_id(source_id)
        );
    }
    String::new()
}

pub fn limits_line(member: &Value, rating_max: i64) -> String {
    let rating = if member.get("maxRating").and_then(Value::as_i64).unwrap_or(0) >= rating_max {
        "分级不限".to_string()
    } else {
        format!("分级 ≤{}", member.get("maxRating").and_then(Value::as_i64).unwrap_or(0))
    };
    let search = if member.get("allowSearch").and_then(Value::as_bool).unwrap_or(false) {
        "可搜索"
    } else {
        "搜索关闭"
    };
    let downloads = if member.get("allowDownloads").and_then(Value::as_bool).unwrap_or(false) {
        "可下载"
    } else {
        "下载关闭"
    };
    format!("{rating} · {search} · {downloads}")
}

pub fn picker(q: &Value) -> Value {
    let members = q.get("members").and_then(Value::as_array).cloned().unwrap_or_default();
    let importing = q.get("importing").and_then(Value::as_bool).unwrap_or(false);
    let legacy = q.get("legacy").and_then(Value::as_bool).unwrap_or(false);
    let source_id = s(q, "sourceMemberId");
    let pending = q.get("pending").and_then(Value::as_bool).unwrap_or(false);
    let rating_max = q.get("familyRatingMax").and_then(Value::as_i64).unwrap_or(18);
    let blocked = blocked_reason(&members, importing, legacy, &source_id);

    let visible: Vec<&Value> = if importing && legacy {
        members.iter().filter(|m| is_default(m)).collect()
    } else {
        members.iter().collect()
    };

    let mut selected_id = s(q, "selectedId").to_string();
    if selected_id.is_empty() && importing && !legacy && !source_id.is_empty()
        && member_by_id(&members, &source_id).is_some()
    {
        selected_id = source_id.to_string();
    }
    if !selected_id.is_empty() && !visible.iter().any(|m| s(m, "id") == selected_id) {
        selected_id.clear();
    }

    let rows: Vec<Value> = visible
        .iter()
        .map(|m| {
            let id = s(m, "id");
            let selectable = blocked.is_empty()
                && (!importing
                    || (legacy && is_default(m))
                    || (!legacy && id == source_id));
            json!({
                "id": id,
                "name": s(m, "name"),
                "shortId": short_id(&id),
                "isDefault": is_default(m),
                "limitsLine": limits_line(m, rating_max),
                "selectable": selectable,
                "selected": id == selected_id,
            })
        })
        .collect();

    json!({
        "importing": importing,
        "legacy": legacy,
        "blockedReason": blocked,
        "rows": rows,
        "selectedId": selected_id,
        "confirmEnabled": !selected_id.is_empty() && !pending && blocked.is_empty(),
    })
}

pub fn confirm_status(q: &Value) -> Value {
    let importing = q.get("importing").and_then(Value::as_bool).unwrap_or(false);
    let ok = q.get("ok").and_then(Value::as_bool).unwrap_or(false);
    json!({
        "ok": ok,
        "message": if ok {
            if importing {
                "已提交给主程序；恢复结果以主程序校验与写入为准。"
            } else {
                "已提交给主程序；导出结果以主程序写入为准。"
            }
        } else if importing {
            "未恢复：已取消或未通过校验。"
        } else {
            "未导出：已取消或未通过校验。"
        },
    })
}

pub fn preview(q: &Value) -> Value {
    let importing = q.get("importing").and_then(Value::as_bool).unwrap_or(false);
    let pending = q.get("pending").and_then(Value::as_bool).unwrap_or(false);
    let legacy_bundle = q.get("legacyProgressBundle").and_then(Value::as_bool).unwrap_or(false);
    let categories = q.get("categories").and_then(Value::as_array).cloned().unwrap_or_default();
    let notes = q.get("notes").and_then(Value::as_array).cloned().unwrap_or_default();
    json!({
        "title": if importing { "恢复成员个人备份" } else { "导出成员个人备份" },
        "memberId": s(q, "memberId"),
        "confirmLabel": if importing { "确认恢复到此成员" } else { "导出该成员备份" },
        "legacyWarning": if legacy_bundle {
            "这是旧版进度同步包，只含进度与同步数据，不是完整个人备份；收藏、历史、逐集状态与书签需使用完整备份。"
        } else { "" },
        "categories": categories,
        "notes": notes,
        "confirmEnabled": !pending,
        "footnote": "真实文件读写、覆盖范围、失败回滚与恢复后的刷新均由主程序执行；本界面只提交已校验的字段集合。",
    })
}

/// 上游 `member_backup.dart::MemberBackupOptions` 的序列化契约。
/// `reminderSettings` 只允许嵌套 Map（与上游 `_safeNested` 一致），
/// `statsStartAtMs` 必须是整数，坏值回退缺省而不是让整包导入失败。
pub fn backup_options_from_json(root: &Value) -> Value {
    let include_reminders = root.get("includeReminders").and_then(Value::as_bool).unwrap_or(false);
    let reminder_settings = match root.get("reminderSettings") {
        Some(Value::Object(m)) => Some(Value::Object(m.clone())),
        _ => None,
    };
    let stats_start_at_ms = root.get("statsStartAtMs").and_then(Value::as_i64);
    let list_of = |key: &str| -> Vec<Value> {
        root.get(key)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter(|x| x.is_object()).cloned().collect())
            .unwrap_or_default()
    };
    let deleted_history = list_of("deletedHistory");
    let episode_states = list_of("episodeStates");
    json!({
        "includeReminders": include_reminders,
        "reminderSettings": reminder_settings,
        "statsStartAtMs": stats_start_at_ms,
        "hasStatsStart": stats_start_at_ms.is_some(),
        "deletedHistory": deleted_history,
        "episodeStates": episode_states,
    })
}

pub fn backup_options_to_json(options: &Value) -> Value {
    let mut out = serde_json::Map::new();
    out.insert("includeReminders".into(), json!(options.get("includeReminders").and_then(Value::as_bool).unwrap_or(false)));
    if let Some(settings) = options.get("reminderSettings").and_then(Value::as_object) {
        out.insert("reminderSettings".into(), Value::Object(settings.clone()));
    }
    if let Some(ms) = options.get("statsStartAtMs").and_then(Value::as_i64) {
        out.insert("statsStartAtMs".into(), json!(ms));
    }
    out.insert("deletedHistory".into(), options.get("deletedHistory").cloned().unwrap_or_else(|| json!([])));
    out.insert("episodeStates".into(), options.get("episodeStates").cloned().unwrap_or_else(|| json!([])));
    Value::Object(out)
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("picker") {
        "confirmStatus" => confirm_status(q),
        "preview" => preview(q),
        "backupOptionsFromJson" => json!(backup_options_from_json(q.get("json").unwrap_or(&Value::Null))),
        "backupOptionsToJson" => json!(backup_options_to_json(q.get("options").unwrap_or(&Value::Null))),
        "limitsLine" => json!({ "line": limits_line(q.get("member").unwrap_or(&json!({})), q.get("familyRatingMax").and_then(Value::as_i64).unwrap_or(18)) }),
        _ => picker(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_silent_import_without_member_id() {
        let members = json!([{"id": "m1", "name": "甲", "isDefault": true}]);
        let arr = members.as_array().unwrap();
        assert!(blocked_reason(arr, true, false, "").contains("未配对"));
        assert!(blocked_reason(arr, true, false, "m2").contains("未知档案"));
        assert_eq!(blocked_reason(arr, true, false, "m1"), "");
        assert_eq!(blocked_reason(arr, false, false, ""), "");
    }

    #[test]
    fn legacy_requires_default_member_and_no_preselect() {
        let q = json!({
            "members": [{"id": "m1", "name": "甲", "isDefault": false}],
            "importing": true, "legacy": true
        });
        let r = picker(&q);
        assert!(r["blockedReason"].as_str().unwrap().contains("没有默认档案"));
        assert_eq!(r["confirmEnabled"], false);
        let q2 = json!({
            "members": [{"id": "m1", "name": "甲", "isDefault": true}, {"id": "m2", "name": "乙", "isDefault": false}],
            "importing": true, "legacy": true
        });
        let r2 = picker(&q2);
        assert_eq!(r2["rows"].as_array().unwrap().len(), 1);
        assert_eq!(r2["selectedId"], "");
    }

    #[test]
    fn paired_import_preselects_source_and_limits_line() {
        let r = picker(&json!({
            "members": [{"id": "m1", "name": "甲", "maxRating": 18, "allowSearch": true, "allowDownloads": false}],
            "importing": true, "sourceMemberId": "m1"
        }));
        assert_eq!(r["selectedId"], "m1");
        assert_eq!(r["confirmEnabled"], true);
        assert_eq!(r["rows"][0]["limitsLine"], "分级不限 · 可搜索 · 下载关闭");
    }

    #[test]
    fn preview_and_confirm_status_match_upstream() {
        let p = preview(&json!({"importing": true, "legacyProgressBundle": true, "memberId": "m1"}));
        assert_eq!(p["title"], "恢复成员个人备份");
        assert!(p["legacyWarning"].as_str().unwrap().contains("不是完整个人备份"));
        assert_eq!(confirm_status(&json!({"importing": true, "ok": true}))["message"],
            "已提交给主程序；恢复结果以主程序校验与写入为准。");
    }

    #[test]
    fn backup_options_roundtrip_and_validate_nested() {
        let raw = json!({
            "includeReminders": true,
            "reminderSettings": {"leadMin": 10},
            "statsStartAtMs": 1700000000000_i64,
            "deletedHistory": [{"key": "h1"}],
            "episodeStates": [{"key": "e1"}]
        });
        let opts = backup_options_from_json(&raw);
        assert_eq!(opts["includeReminders"], true);
        assert_eq!(opts["reminderSettings"]["leadMin"], 10);
        assert_eq!(opts["hasStatsStart"], true);
        assert_eq!(opts["deletedHistory"].as_array().unwrap().len(), 1);
        assert_eq!(opts["episodeStates"].as_array().unwrap().len(), 1);
        let out = backup_options_to_json(&opts);
        assert_eq!(out["statsStartAtMs"], 1700000000000_i64);
        let bad = backup_options_from_json(&json!({"reminderSettings": "not-a-map", "statsStartAtMs": "bad"}));
        assert!(bad["reminderSettings"].is_null());
        assert!(bad["statsStartAtMs"].is_null());
        assert_eq!(bad["hasStatsStart"], false);
    }
}
