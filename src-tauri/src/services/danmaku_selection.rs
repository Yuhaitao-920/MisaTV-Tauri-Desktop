//! 播放器弹幕选择状态机（对齐上游 `lib/ui/pages/player/danmaku_part.dart` 1.7.3+22 改动）。
//!
//! - `_danmakuSeq` 单调自增：保存设置即作废仍在途的自动匹配；播放内容切换作废面板结果；
//! - 手动选择优先于自动匹配，取消 / 空结果 / 搜索失败不改变当前弹幕；
//! - 手机协助加载弹幕只开启当前集显示，不改写电视全局开关；
//! - 无自动匹配结果时给出「更多 → 弹幕 → 搜索弹幕」指引。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn label_of(c: &Value) -> String {
    let title = s(c, "episodeTitle").trim();
    let num = c.get("episodeNumber").and_then(Value::as_i64)
        .or_else(|| c.get("episode").and_then(Value::as_i64));
    match num {
        Some(n) => {
            let label = format!("第{n}集");
            if title.is_empty() || title == n.to_string() || title == label {
                label
            } else {
                let parsed = regex::Regex::new(r"(?i)第\s*(\d{1,4})\s*[集话話期章]|E\s*(\d{1,4})|更新至\s*(\d{1,4})|^\s*(\d{1,4})\s*$")
                    .ok()
                    .and_then(|re| re.captures(title))
                    .and_then(|cap| (1..cap.len()).filter_map(|idx| cap.get(idx))
                        .find_map(|m| m.as_str().parse::<i64>().ok()));
                if parsed == Some(n) { title.to_string() } else { format!("{label} · {title}") }
            }
        }
        None if !title.is_empty() => title.to_string(),
        None => format!("条目 #{}", i(c, "episodeId")),
    }
}

/// 对齐 `_danmakuSummary()`。
pub fn summary(q: &Value) -> Value {
    if !q.get("enabled").and_then(Value::as_bool).unwrap_or(false) {
        return json!({ "text": "弹幕已关闭" });
    }
    let base = q.get("base").and_then(Value::as_str).unwrap_or("");
    if !base.is_empty() {
        return json!({ "text": base });
    }
    let rematch = q.get("rematch").and_then(Value::as_bool).unwrap_or(false);
    if rematch {
        return json!({ "text": "保存后重新自动匹配" });
    }
    let pending = q.get("pending").unwrap_or(&Value::Null);
    let matched = q.get("match").unwrap_or(&Value::Null);
    let candidate = if !pending.is_null() { pending } else { matched };
    let Some(c) = candidate.as_object() else {
        return json!({ "text": "开启后自动匹配，也可手动搜索" });
    };
    let c = Value::Object(c.clone());
    let manual = !pending.is_null() || matched.get("manual").and_then(Value::as_bool).unwrap_or(false);
    let mut parts = vec![
        if manual { "手动选择" } else { "自动匹配" }.to_string(),
        s(&c, "title").to_string(),
        label_of(&c),
    ];
    let source = s(&c, "sourceName");
    if !source.is_empty() { parts.push(source.to_string()); }
    if !pending.is_null() {
        parts.push("保存后应用到本集".to_string());
    } else {
        let available = i(q, "visibleCount");
        let all = i(q, "allCount");
        parts.push(format!("可用 {available} 条"));
        if all > available { parts.push(format!("已屏蔽 {} 条", all - available)); }
    }
    json!({ "text": parts.join(" · ") })
}

/// 对齐 `_showDanmakuPanel` 保存：检查内容切换、自增 seq 作废在途自动匹配、选择应用策略。
pub fn commit(q: &Value) -> Value {
    let open_seq = i(q, "openSeq");
    let index = i(q, "index");
    let result = q.get("result").unwrap_or(&Value::Null);
    if result.is_null() {
        return json!({ "applied": false, "toast": "", "danmakuSeq": i(q, "danmakuSeq"), "action": "cancel" });
    }
    if open_seq != i(q, "currentOpenSeq") || index != i(q, "currentIndex") {
        return json!({
            "applied": false,
            "toast": "播放内容已切换，请重新设置弹幕",
            "danmakuSeq": i(q, "danmakuSeq"),
            "action": "stale",
        });
    }
    let seq = i(q, "danmakuSeq") + 1;
    let enabled = result.get("enabled").and_then(Value::as_bool).unwrap_or(false);
    let live = q.get("live").and_then(Value::as_bool).unwrap_or(false);
    let pending = q.get("pending").unwrap_or(&Value::Null);
    let rematch = q.get("rematch").and_then(Value::as_bool).unwrap_or(false);
    let all_count = i(q, "allCount");
    let action = if !enabled || live {
        "settingsOnly"
    } else if !pending.is_null() {
        "manual"
    } else if rematch || all_count == 0 {
        "auto"
    } else {
        "settingsOnly"
    };
    json!({
        "applied": true,
        "toast": "",
        "danmakuSeq": seq,
        "enabled": enabled,
        "action": action,
        "selection": if action == "manual" { pending.clone() } else { Value::Null },
    })
}

/// 对齐 `_loadDanmaku` / `_applyDanmaku` 的序号与空结果门禁。
pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "summary" => summary(q),
        "commit" => commit(q),
        "loadGuard" => {
            let enabled = q.get("enabled").and_then(Value::as_bool).unwrap_or(false);
            let live = q.get("live").and_then(Value::as_bool).unwrap_or(false);
            let seq = i(q, "seq");
            let current = i(q, "currentSeq");
            let keyword = s(q, "keyword").trim();
            json!({
                "proceed": enabled && !live && seq == current && !keyword.is_empty(),
                "stale": seq != current,
            })
        }
        "emptyToast" => json!({ "text": format!("没有找到「{}」的弹幕，可在更多 → 弹幕 → 搜索弹幕中手动选择", s(q, "keyword")) }),
        "applyManual" => {
            let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            let source = s(q.get("candidate").unwrap_or(&Value::Null), "sourceName");
            json!({
                "enabled": true,
                "count": items.len(),
                "toast": format!("弹幕已加载 {} 条（{source}）", items.len()),
                "danmakuSeq": i(q, "danmakuSeq") + 1,
            })
        }
        "reset" => json!({ "danmakuSeq": i(q, "danmakuSeq") + 1, "enabled": q.get("settingsEnabled").and_then(Value::as_bool).unwrap_or(false), "manual": false, "candidate": Value::Null }),
        _ => json!({ "error": "unknown danmaku_selection action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_distinguishes_manual_and_auto() {
        let c = json!({ "title": "斗破苍穹", "episodeTitle": "第212话", "episodeNumber": 212, "sourceName": "d" });
        let r = summary(&json!({
            "enabled": true, "pending": c, "visibleCount": 100, "allCount": 120
        }));
        assert!(r["text"].as_str().unwrap().starts_with("手动选择 · 斗破苍穹 · 第212话 · d · 保存后应用到本集"));
        assert_eq!(summary(&json!({ "enabled": false }))["text"], "弹幕已关闭");
        assert_eq!(summary(&json!({ "enabled": true }))["text"], "开启后自动匹配，也可手动搜索");
    }

    #[test]
    fn commit_detects_content_switch_and_invalidates_inflight() {
        let r = handle(&json!({ "action": "commit", "openSeq": 1, "index": 2, "currentOpenSeq": 2, "currentIndex": 2, "result": {"enabled": true}, "danmakuSeq": 5 }));
        assert_eq!(r["action"], "stale");
        assert_eq!(r["toast"], "播放内容已切换，请重新设置弹幕");
        let r = handle(&json!({ "action": "commit", "openSeq": 2, "index": 2, "currentOpenSeq": 2, "currentIndex": 2, "result": {"enabled": true}, "danmakuSeq": 5, "live": false, "pending": {"sourceName": "d"}, "allCount": 10 }));
        assert_eq!(r["action"], "manual");
        assert_eq!(r["danmakuSeq"], 6);
    }

    #[test]
    fn load_guard_and_empty_hint() {
        assert_eq!(handle(&json!({ "action": "loadGuard", "enabled": true, "live": false, "seq": 3, "currentSeq": 2, "keyword": "x" }))["proceed"], false);
        assert_eq!(handle(&json!({ "action": "loadGuard", "enabled": true, "live": false, "seq": 3, "currentSeq": 3, "keyword": "x" }))["proceed"], true);
        assert!(handle(&json!({ "action": "emptyToast", "keyword": "某剧" }))["text"].as_str().unwrap().contains("搜索弹幕"));
    }
}
