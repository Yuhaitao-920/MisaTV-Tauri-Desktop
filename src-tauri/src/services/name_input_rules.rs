//! 导入目标命名校验（对齐 `lib/ui/widgets/name_input_dialog.dart`）。
//!
//! PY / JS / 本地直播 TXT·M3U / 站点移动四类弹窗共用同一套语义：
//! 选择已有订阅（profileId 非空）则沿用其名称；选择「创建新订阅」时名称不能为空，
//! 且初始选中项必须是实际存在的订阅 id，否则回落「创建新订阅」。

use serde_json::{json, Value};

pub const NEW_PROFILE_SENTINEL: &str = "__new__";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn initial_selection(q: &Value) -> Value {
    let profiles = q.get("profiles").and_then(Value::as_array).cloned().unwrap_or_default();
    let initial = s(q, "initialProfileId");
    let exists = profiles.iter().any(|p| s(p, "id") == initial && !initial.is_empty());
    json!({
        "selected": if exists { initial.to_string() } else { NEW_PROFILE_SENTINEL.to_string() },
        "suggestedName": s(q, "suggestedName"),
        "fileCount": q.get("fileCount").and_then(Value::as_i64).unwrap_or(0),
    })
}

pub fn submit_target(q: &Value) -> Value {
    let selected = s(q, "selected");
    let profiles = q.get("profiles").and_then(Value::as_array).cloned().unwrap_or_default();
    if selected == NEW_PROFILE_SENTINEL {
        let name = s(q, "name").trim();
        if name.is_empty() {
            return json!({ "ok": false, "error": "请输入新订阅名称" });
        }
        return json!({ "ok": true, "profileId": Value::Null, "name": name, "action": "createAndImport" });
    }
    let target = profiles.iter().find(|p| s(p, "id") == selected);
    match target {
        Some(p) => json!({ "ok": true, "profileId": s(p, "id"), "name": s(p, "name"), "action": "import" }),
        None => json!({ "ok": false, "error": "请选择要导入的订阅" }),
    }
}

/// 本地直播导入的合并提示：同名单同地址就地合并，避免多份文件散成多条线路。
pub fn live_import_summary(q: &Value) -> Value {
    let count = q.get("fileCount").and_then(Value::as_i64).unwrap_or(0);
    let label = s(q, "scriptLabel");
    let warning = if label == "JS" {
        "仅导入可信的独立 QuickJS 蜘蛛。加载站点时会运行脚本，Node 服务包请使用 .js.md5 订阅地址。"
    } else {
        ""
    };
    json!({ "hint": format!("已选择 {count} 个 {label} 源。"), "warning": warning })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "submitTarget",
    };
    match action {
        "initialSelection" => initial_selection(q),
        "liveImportSummary" => live_import_summary(q),
        _ => submit_target(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_vs_existing_profile() {
        let profiles = json!([{ "id": "p1", "name": "默认" }]);
        let q = json!({ "profiles": profiles, "initialProfileId": "missing", "suggestedName": "本地源" });
        assert_eq!(initial_selection(&q)["selected"], "__new__");
        assert_eq!(submit_target(&json!({ "selected": "__new__", "name": "  ", "profiles": profiles }))["error"], "请输入新订阅名称");
        assert_eq!(submit_target(&json!({ "selected": "__new__", "name": "本地源", "profiles": profiles }))["name"], "本地源");
        assert_eq!(submit_target(&json!({ "selected": "p1", "profiles": profiles }))["name"], "默认");
        assert_eq!(submit_target(&json!({ "selected": "bad", "profiles": profiles }))["error"], "请选择要导入的订阅");
    }

    #[test]
    fn js_warning_shown() {
        let r = live_import_summary(&json!({ "fileCount": 3, "scriptLabel": "JS" }));
        assert!(r["warning"].as_str().unwrap().contains("QuickJS"));
    }
}
