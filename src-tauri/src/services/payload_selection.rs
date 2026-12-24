//! 加固壳 payload 候选选择（对齐上游 `services/jar_spider/payload_selection.dart`）。
//!
//! 同一 jar key 下常缓存多个聚合包：`*` 默认记录很可能不含目标 Wex 壳类，
//! 绝不能无条件当候选；只有精确记录（`index[className]`）可无条件收，`*`
//! 必须在目标类已知且确实包含时才放行。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn bf(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn judge_payload_entry(
    entry_kind: &str,
    file_exists: bool,
    contains_wanted: bool,
    wanted_known: bool,
) -> (&'static str, &'static str) {
    if !file_exists {
        return ("missing-file", "");
    }
    if entry_kind == "exact" {
        return ("exact-record", "");
    }
    if !wanted_known {
        return ("star-no-target", "");
    }
    if !contains_wanted {
        return ("star-lacks-target", "");
    }
    ("star-has-target", "")
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "judgeEntry" => {
            let (reason, _) = judge_payload_entry(
                s(q, "entryKind"),
                bf(q, "fileExists"),
                bf(q, "containsWanted"),
                bf(q, "wantedKnown"),
            );
            json!({ "accept": reason != "missing-file" && reason != "star-lacks-target", "reason": reason })
        }
        "select" => {
            // candidates: [{name, entryKind, fileExists, containsWanted, trusted}]
            let wanted_known = bf(q, "wantedKnown");
            let items = q
                .get("candidates")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut accepted: Vec<Value> = Vec::new();
            let mut rejected: Vec<String> = Vec::new();
            for item in items {
                let (reason, _) = judge_payload_entry(
                    s(&item, "entryKind"),
                    bf(&item, "fileExists"),
                    bf(&item, "containsWanted"),
                    wanted_known,
                );
                if reason == "missing-file" || reason == "star-lacks-target" {
                    rejected.push(format!("{}:{reason}", s(&item, "name")));
                    continue;
                }
                let mut row = item.clone();
                row["reason"] = json!(reason);
                row["priority"] = json!(if reason == "exact-record" { 0 } else { 1 });
                accepted.push(row);
            }
            accepted.sort_by(|a, b| {
                i64f(a, "priority")
                    .cmp(&i64f(b, "priority"))
                    .then_with(|| s(a, "name").cmp(s(b, "name")))
            });
            let chosen = accepted.first().cloned().unwrap_or(Value::Null);
            json!({ "accepted": accepted, "rejected": rejected, "chosen": chosen })
        }
        _ => json!({ "error": "unknown payload_selection action", "action": action }),
    }
}

fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn star_without_target_is_rejected() {
        let r = handle(&json!({
            "action": "judgeEntry", "entryKind": "star",
            "fileExists": true, "containsWanted": false, "wantedKnown": true
        }));
        assert_eq!(r["accept"], false);
        assert_eq!(r["reason"], "star-lacks-target");
    }

    #[test]
    fn exact_record_preferred_over_star_with_target() {
        let r = handle(&json!({
            "action": "select", "wantedKnown": true,
            "candidates": [
                {"name": "star.jar", "entryKind": "star", "fileExists": true, "containsWanted": true},
                {"name": "exact.jar", "entryKind": "exact", "fileExists": true, "containsWanted": false}
            ]
        }));
        assert_eq!(r["chosen"]["name"], "exact.jar");
        assert_eq!(r["accepted"].as_array().unwrap().len(), 2);
    }
}
