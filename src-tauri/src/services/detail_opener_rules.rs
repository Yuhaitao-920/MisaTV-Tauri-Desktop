//! 详情页打开器注入与分流（对齐上游 `lib/ui/detail_opener.dart`）。
//!
//! - 只有明确标记为豆瓣/推荐型的源才用全源搜索代替详情页；
//! - 不能用 `id == name` 判断：普通源漏返 `vod_id` 时会用片名补 ID，点击会像「没有反应」；
//! - 打开器未安装时给出明确诊断，而不是静默忽略点击。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn should_search_instead_of_detail(item: &Value, is_douban_source: bool) -> bool {
    is_douban_source
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "shouldSearchInsteadOfDetail" => {
            let is_douban = q.get("isDoubanSource").and_then(Value::as_bool).unwrap_or(false);
            json!({ "search": should_search_instead_of_detail(q, is_douban), "reason": if is_douban { "推荐源用全源搜索" } else { "普通源打开详情页" } })
        }
        "open" => {
            let installed = q.get("installed").and_then(Value::as_bool).unwrap_or(false);
            let name = s(q.get("item").unwrap_or(&Value::Null), "name");
            let is_douban = q.get("isDoubanSource").and_then(Value::as_bool).unwrap_or(false);
            if !installed {
                return json!({ "ok": false, "fallback": "log", "diagnostic": format!("[immersive] 详情页打开器未安装，忽略对 {name} 的点击"), "search": false });
            }
            let search = should_search_instead_of_detail(q, is_douban);
            json!({
                "ok": true,
                "search": search,
                "name": name,
                "autoPlay": q.get("autoPlay").and_then(Value::as_bool).unwrap_or(false),
                "fromStart": q.get("fromStart").and_then(Value::as_bool).unwrap_or(false),
                "diagnostic": "",
            })
        }
        _ => json!({ "error": "unknown detail_opener_rules action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_equals_name_never_forces_search() {
        let item = json!({ "id": "某剧", "name": "某剧" });
        assert_eq!(should_search_instead_of_detail(&item, false), false);
        assert_eq!(should_search_instead_of_detail(&item, true), true);
        let r = handle(&json!({ "action": "open", "installed": false, "item": item }));
        assert_eq!(r["ok"], false);
        assert!(r["diagnostic"].as_str().unwrap().contains("详情页打开器未安装"));
    }
}
