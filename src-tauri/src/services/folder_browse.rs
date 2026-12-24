//! 对齐上游 `ui/pages/folder_page.dart`：网盘型加固源目录逐层下钻决策。
//! 下钻栈、分页竞态序号、受限过滤、返回与打开分流。
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

pub fn site_error(site: Option<&Value>) -> String {
    match site {
        Some(_) => String::new(),
        None => "找不到该目录所属的站点，请重新选择或导入源".to_string(),
    }
}

pub fn open_decision(item: &Value, action_handled: bool) -> Value {
    let is_folder = b(item, "isFolder")
        || s(item, "vodTag").contains("folder")
        || s(item, "folder").eq_ignore_ascii_case("1");
    if is_folder {
        json!({ "kind": "enterFolder", "item": item })
    } else if action_handled {
        json!({ "kind": "spiderAction", "item": item })
    } else {
        json!({ "kind": "detail", "item": item })
    }
}

pub fn back_decision(stack_len: usize) -> Value {
    let can_pop_page = stack_len > 1;
    json!({
        "canPopPage": can_pop_page,
        "action": if can_pop_page { "popStack" } else { "maybePop" },
        "tooltip": if can_pop_page { "返回上一级" } else { "返回" },
    })
}

/// 按 seq 丢弃迟到结果；受限时按 familyAllowsVod 过滤。
pub fn apply_page(q: &Value) -> Value {
    let req_seq = q.get("seq").and_then(Value::as_i64).unwrap_or(0);
    let current_seq = q.get("currentSeq").and_then(Value::as_i64).unwrap_or(0);
    if req_seq != current_seq {
        return json!({ "stale": true, "items": [], "page": 1, "pageCount": 0, "error": "" });
    }
    let error = s(q, "error");
    let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    let restricted = b(q, "restricted") || b(q, "familyRestrictedActive");
    let filtered: Vec<Value> = if restricted {
        items
            .iter()
            .filter(|item| {
                // 对齐 app.familyAllowsVod(item, surface: 'recommend')
                !b(item, "blocked") && !b(item, "adult")
            })
            .cloned()
            .collect()
    } else {
        items
    };
    let requested = q.get("page").and_then(Value::as_i64).unwrap_or(1);
    let result_page = q.get("resultPage").and_then(Value::as_i64).unwrap_or(0);
    json!({
        "stale": false,
        "items": filtered,
        "page": if result_page > 0 { result_page } else { requested.max(1) },
        "pageCount": q.get("pageCount").and_then(Value::as_i64).unwrap_or(0),
        "error": error,
        "loading": false,
    })
}

pub fn enter_folder(stack: &[Value], item: Value) -> Vec<Value> {
    let mut next = stack.to_vec();
    next.push(item);
    next
}

pub fn pop_folder(stack: &[Value]) -> Vec<Value> {
    let mut next = stack.to_vec();
    if next.len() > 1 {
        next.pop();
    }
    next
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("state");
    let stack = q.get("stack").and_then(Value::as_array).cloned().unwrap_or_default();
    match action {
        "siteError" => json!({ "error": site_error(q.get("site")) }),
        "open" => open_decision(q.get("item").unwrap_or(&json!({})), b(q, "actionHandled")),
        "back" => back_decision(stack.len().max(1)),
        "applyPage" => apply_page(q),
        "enterFolder" => {
            let mut next = enter_folder(&stack, q.get("item").cloned().unwrap_or_else(|| json!({})));
            json!({ "stack": next, "current": next.pop().unwrap_or_default(), "page": 1, "pageCount": 0 })
        }
        "popFolder" => {
            let mut next = pop_folder(&stack);
            json!({ "stack": next, "current": next.pop().unwrap_or_default(), "page": 1, "pageCount": 0 })
        }
        _ => {
            let back = back_decision(stack.len().max(1));
            json!({
                "title": s(stack.last().unwrap_or(&json!({})), "name"),
                "depth": stack.len().max(1),
                "backTooltip": back["tooltip"],
                "canPopPage": back["canPopPage"],
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_routes_folder_action_and_detail() {
        assert_eq!(open_decision(&json!({"isFolder": true}), false)["kind"], "enterFolder");
        assert_eq!(open_decision(&json!({"vodTag": "1/folder"}), false)["kind"], "enterFolder");
        assert_eq!(open_decision(&json!({"action": "x"}), true)["kind"], "spiderAction");
        assert_eq!(open_decision(&json!({"vodId": "1"}), false)["kind"], "detail");
    }

    #[test]
    fn stack_pop_never_empties_root() {
        let stack = vec![json!({"name": "根"}), json!({"name": "子"})];
        let r = handle(&json!({"action": "popFolder", "stack": stack}));
        assert_eq!(r["stack"].as_array().unwrap().len(), 1);
        assert_eq!(r["current"]["name"], "根");
        assert_eq!(back_decision(1)["canPopPage"], false);
        assert_eq!(back_decision(2)["tooltip"], "返回上一级");
    }

    #[test]
    fn stale_page_discarded_and_restricted_filtered() {
        let stale = apply_page(&json!({"seq": 1, "currentSeq": 2, "items": [{"name":"a"}]}));
        assert_eq!(stale["stale"], true);
        assert_eq!(stale["items"].as_array().unwrap().len(), 0);
        let ok = apply_page(&json!({
            "seq": 2, "currentSeq": 2, "page": 1, "resultPage": 2, "pageCount": 5,
            "restricted": true,
            "items": [{"name": "正常"}, {"name": "成人", "adult": true}]
        }));
        assert_eq!(ok["page"], 2);
        assert_eq!(ok["items"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn missing_site_error_matches_upstream() {
        assert!(site_error(None).contains("找不到该目录所属的站点"));
        assert_eq!(site_error(Some(&json!({"key": "a"}))), "");
    }
}
