//! 家庭备份档案选择与恢复边界（对齐 `ui/widgets/family_profiles/family_backup_picker.dart`）。
//!
//! 04A 契约：导出选成员、恢复按可信标识；旧版无标识备份只能由用户明确选择
//! 默认档案；未知 / 未配对 / 错成员一律阻断并给出原因，绝不静默套用到默认档案。

use serde_json::{json, Value};

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn member_by_id<'a>(members: &'a [Value], id: &str) -> Option<&'a Value> {
    members.iter().find(|m| s(m, "id") == id)
}

fn default_member<'a>(members: &'a [Value]) -> Option<&'a Value> {
    members.iter().find(|m| b(m, "isDefault"))
}

fn short_id(id: &str) -> String {
    if id.len() <= 4 { id.to_string() } else { id[id.len() - 4..].to_string() }
}

pub fn picker_state(q: &Value) -> Value {
    let members = q.get("members").and_then(Value::as_array).cloned().unwrap_or_default();
    let importing = b(q, "importing");
    let legacy = b(q, "legacy");
    let source = s(q, "sourceMemberId");
    let default_member = default_member(&members);

    let blocked = if members.is_empty() {
        Some("没有可用档案，无法继续。".to_string())
    } else if !importing {
        None
    } else if legacy {
        if default_member.is_none() {
            Some("旧版备份只能恢复到默认档案，但当前没有默认档案，已阻止导入。".to_string())
        } else {
            None
        }
    } else if source.trim().is_empty() {
        Some("备份未携带可识别的档案标识（未配对），已阻止静默导入。".to_string())
    } else if member_by_id(&members, source).is_none() {
        Some(format!("备份来自未知档案（标识 #{}），与当前档案不匹配，已阻止导入。", short_id(source)))
    } else {
        None
    };

    let visible: Vec<Value> = if importing && legacy {
        default_member.cloned().into_iter().collect()
    } else {
        members.clone()
    };
    let selectable: Vec<String> = if blocked.is_some() {
        Vec::new()
    } else {
        visible
            .iter()
            .filter(|m| {
                if !importing {
                    true
                } else if legacy {
                    b(m, "isDefault")
                } else {
                    s(m, "id") == source
                }
            })
            .filter_map(|m| m.get("id").and_then(Value::as_str).map(str::to_string))
            .collect()
    };

    // 旧版备份必须由用户明确点选默认档案，不预选；导入时不预选错成员。
    let selected = if importing && legacy {
        String::new()
    } else if !source.is_empty() && member_by_id(&members, source).is_some() && selectable.contains(&source.to_string()) {
        source.to_string()
    } else {
        String::new()
    };

    json!({
        "blockedReason": blocked,
        "visibleMembers": visible,
        "selectableIds": selectable,
        "selectedId": selected,
        "confirmEnabled": !selected.is_empty() && !b(q, "pending") && blocked.is_none(),
        "shortSourceId": short_id(source),
    })
}

/// 成员限制摘要行。
pub fn limits_line(q: &Value) -> Value {
    let rating = i(q, "maxRating");
    let rating_text = if rating >= 18 { "分级不限".to_string() } else { format!("分级 ≤{rating}") };
    let search = if b(q, "allowSearch") { "可搜索" } else { "搜索关闭" };
    let downloads = if b(q, "allowDownloads") { "可下载" } else { "下载关闭" };
    json!({ "text": format!("{rating_text} · {search} · {downloads}") })
}

/// 确认结果的文案；generation 变化时调用方应丢弃旧回执。
pub fn confirm_result(q: &Value) -> Value {
    let ok = b(q, "ok");
    let importing = b(q, "importing");
    let text = if ok {
        if importing { "已提交给主程序；恢复结果以主程序校验与写入为准。" }
        else { "已提交给主程序；导出结果以主程序写入为准。" }
    } else {
        if importing { "未恢复：已取消或未通过校验。" }
        else { "未导出：已取消或未通过校验。" }
    };
    json!({ "statusError": !ok, "status": text })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "pickerState",
    };
    match action {
        "limitsLine" => limits_line(q),
        "confirmResult" => confirm_result(q),
        _ => picker_state(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn members() -> Value {
        json!([
            { "id": "m1", "isDefault": true, "maxRating": 18, "allowSearch": true, "allowDownloads": true },
            { "id": "m2", "isDefault": false, "maxRating": 12, "allowSearch": false, "allowDownloads": false }
        ])
    }

    #[test]
    fn legacy_requires_explicit_default_and_paired_only_source() {
        let legacy = picker_state(&json!({ "members": members(), "importing": true, "legacy": true, "sourceMemberId": "" }));
        assert_eq!(legacy["selectedId"], "");
        assert_eq!(legacy["selectableIds"], json!(["m1"]));
        assert_eq!(legacy["confirmEnabled"], false);
        let paired = picker_state(&json!({ "members": members(), "importing": true, "legacy": false, "sourceMemberId": "m2" }));
        assert_eq!(paired["selectedId"], "m2");
        assert_eq!(paired["selectableIds"], json!(["m2"]));
        let unknown = picker_state(&json!({ "members": members(), "importing": true, "legacy": false, "sourceMemberId": "zzzz9999" }));
        assert!(unknown["blockedReason"].as_str().unwrap().contains("#9999"));
        assert_eq!(unknown["confirmEnabled"], false);
    }

    #[test]
    fn export_allows_all_and_limits_line() {
        let export = picker_state(&json!({ "members": members(), "importing": false }));
        assert_eq!(export["selectableIds"], json!(["m1", "m2"]));
        assert_eq!(limits_line(&members()[1])["text"], "分级 ≤12 · 搜索关闭 · 下载关闭");
    }
}
