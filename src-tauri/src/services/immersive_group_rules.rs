//! TV 沉浸设置项与分组焦点规则（对齐 `lib/ui/immersive/immersive_settings_widgets.dart`）。
//!
//! TvItem 分为 switch / choice / step / text / action / info 六类；分组列表要求
//! 相邻可聚焦项保持统一行高与焦点顺序，隐藏项不参与焦点计数。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn item_kind(q: &Value) -> Value {
    let raw = s(q, "type");
    let kind = match raw {
        "switch" | "bool" => "switch",
        "choice" | "select" => "choice",
        "step" | "slider" => "step",
        "text" | "input" => "text",
        "action" | "button" => "action",
        "info" | "label" => "info",
        _ => "action",
    };
    let focusable = kind != "info" && !b(q, "disabled");
    json!({ "kind": kind, "focusable": focusable, "title": s(q, "title"), "subtitle": s(q, "subtitle") })
}

/// 计算分组的焦点项与当前选中条目；隐藏或禁用项跳过。
pub fn group_focus(q: &Value) -> Value {
    let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut focusable: Vec<(usize, String)> = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        if b(item, "hidden") || b(item, "disabled") {
            continue;
        }
        let k = item_kind(item);
        if k["focusable"] == true {
            focusable.push((idx, s(item, "id").to_string()));
        }
    }
    let current = s(q, "currentId");
    let position = focusable.iter().position(|(_, id)| id == &current);
    json!({
        "count": focusable.len(),
        "ids": focusable.iter().map(|(_, id)| id.as_str()).collect::<Vec<_>>(),
        "selectedIndex": position,
        "nextId": position.and_then(|p| focusable.get((p + 1) % focusable.len().max(1)).map(|(_, id)| id.as_str())),
    })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "groupFocus",
    };
    match action {
        "itemKind" => item_kind(q),
        _ => group_focus(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_types_and_focus_skip_hidden() {
        assert_eq!(item_kind(&json!({ "type": "bool" }))["kind"], "switch");
        assert_eq!(item_kind(&json!({ "type": "info" }))["focusable"], false);
        assert_eq!(item_kind(&json!({ "type": "switch", "disabled": true }))["focusable"], false);
        let q = json!({ "currentId": "b", "items": [
            { "id": "a", "type": "switch" },
            { "id": "x", "type": "info" },
            { "id": "h", "type": "action", "hidden": true },
            { "id": "b", "type": "choice" },
            { "id": "c", "type": "step" }
        ]});
        let r = group_focus(&q);
        assert_eq!(r["count"], 3);
        assert_eq!(r["ids"], json!(["a", "b", "c"]));
        assert_eq!(r["selectedIndex"], 1);
        assert_eq!(r["nextId"], "c");
    }
}
