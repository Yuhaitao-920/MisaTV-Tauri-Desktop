//! 章节封面时间轴规则（对齐上游 `services/timeline_preview/chapter_timeline.dart`）。
//!
//! - 只为调用方显式声明的有效章节区间生成封面，绝不为无映射时间合成图片；
//! - 区间 `end <= start`、负 start、空字节一律忽略，同一区间重复保留第一条；
//! - 身份为过滤后序号 `chapter:<index>:<startUs>-<endUs>`，重叠章节按输入顺序全部命中；
//! - 输出尺寸超预算时拒绝解码（由调用方降级）。

use serde_json::{json, Value};

pub const MAX_CROP_OUTPUT_DIMENSION: i64 = 1024;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

pub fn create_chapter_loader(chapters: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for ch in chapters {
        let start = i64f(ch, "startUs");
        let end = i64f(ch, "endUs");
        let bytes = ch.get("bytes").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
        if start < 0 || end <= start || bytes == 0 {
            continue;
        }
        let range_key = format!("{start}:{end}");
        if !seen.insert(range_key) {
            continue;
        }
        let index = out.len();
        out.push(json!({
            "identity": format!("chapter:{index}:{start}-{end}"),
            "startUs": start,
            "endUs": end,
            "bytes": bytes,
        }));
    }
    out
}

pub fn tile_identities_for(entries: &[Value], target_us: i64) -> Vec<String> {
    entries
        .iter()
        .filter(|e| target_us >= i64f(e, "startUs") && target_us < i64f(e, "endUs"))
        .map(|e| s(e, "identity").to_string())
        .collect()
}

pub fn load_decision(entries: &[Value], target_us: i64, max_width: i64, max_height: i64) -> Value {
    if max_width <= 0
        || max_height <= 0
        || max_width > MAX_CROP_OUTPUT_DIMENSION
        || max_height > MAX_CROP_OUTPUT_DIMENSION
    {
        return json!({ "identity": "", "allowed": false, "reason": "dimensionOutOfBudget" });
    }
    let matched = entries
        .iter()
        .find(|e| target_us >= i64f(e, "startUs") && target_us < i64f(e, "endUs"));
    match matched {
        Some(e) => json!({ "identity": s(e, "identity"), "allowed": true, "reason": "" }),
        None => json!({ "identity": "", "allowed": false, "reason": "noChapterCover" }),
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "createLoader" => {
            let chapters = q.get("chapters").and_then(Value::as_array).cloned().unwrap_or_default();
            let entries = create_chapter_loader(&chapters);
            json!({ "entries": entries, "count": entries.len() })
        }
        "tileIdentitiesFor" => {
            let chapters = q.get("chapters").and_then(Value::as_array).cloned().unwrap_or_default();
            let entries = create_chapter_loader(&chapters);
            let ids = tile_identities_for(&entries, i64f(q, "targetUs"));
            json!({ "identities": ids })
        }
        "loadDecision" => {
            let chapters = q.get("chapters").and_then(Value::as_array).cloned().unwrap_or_default();
            let entries = create_chapter_loader(&chapters);
            let max_w = q.get("maxWidth").and_then(Value::as_i64).unwrap_or(320);
            let max_h = q.get("maxHeight").and_then(Value::as_i64).unwrap_or(180);
            load_decision(&entries, i64f(q, "targetUs"), max_w, max_h)
        }
        _ => json!({ "error": "unknown chapter_timeline action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn filters_invalid_and_keeps_first_duplicate() {
        let chapters = json!([
            {"startUs": 0, "endUs": 0, "bytes": [1]},
            {"startUs": 100, "endUs": 50, "bytes": [1]},
            {"startUs": 10, "endUs": 20, "bytes": []},
            {"startUs": 1000, "endUs": 2000, "bytes": [1], "tag": "first"},
            {"startUs": 1000, "endUs": 2000, "bytes": [2], "tag": "dup"}
        ]);
        let r = handle(&json!({"action": "createLoader", "chapters": chapters}));
        assert_eq!(r["count"], 1);
        assert_eq!(r["entries"][0]["identity"], "chapter:0:1000-2000");
    }

    #[test]
    fn overlapping_chapters_all_candidates_and_budget_gate() {
        let chapters = json!([
            {"startUs": 0, "endUs": 3000, "bytes": [1]},
            {"startUs": 1000, "endUs": 2000, "bytes": [2]}
        ]);
        let r = handle(&json!({"action": "tileIdentitiesFor", "chapters": chapters, "targetUs": 1500}));
        assert_eq!(r["identities"].as_array().unwrap().len(), 2);
        let bad = handle(&json!({"action": "loadDecision", "chapters": chapters, "targetUs": 1500, "maxWidth": 2048, "maxHeight": 180}));
        assert_eq!(bad["reason"], "dimensionOutOfBudget");
        let none = handle(&json!({"action": "loadDecision", "chapters": chapters, "targetUs": 9999, "maxWidth": 320, "maxHeight": 180}));
        assert_eq!(none["reason"], "noChapterCover");
    }
}
