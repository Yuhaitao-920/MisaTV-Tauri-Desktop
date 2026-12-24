//! TV 助手弹幕三步选择（对齐上游 `lib/services/tv_assist/tv_assist_danmaku.dart`）。
//!
//! - 每个播放器仅保留最近一轮选择，手机只能回传批次和序号，不能指定请求地址；
//! - 会话 scope + playback 上下文与批次双重校验，播放内容或连接变化即拒绝；
//! - 标签折叠空白、拦截路径/URL 泄露、120 字截断加省略号；
//! - 只有真正取到弹幕且会话仍有效才 apply 并清空本轮上下文。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

pub fn sanitize_label(value: &str) -> String {
    let clean = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.contains("://") || clean.contains('\\') || clean.starts_with('/') {
        return "未命名".to_string();
    }
    if clean.chars().count() <= 120 {
        clean
    } else {
        let mut head = String::new();
        for (idx, ch) in clean.chars().enumerate() {
            if idx >= 119 { break; }
            head.push(ch);
        }
        format!("{head}…")
    }
}

fn reject(message: &str) -> Value {
    json!({ "executed": false, "done": false, "reason": "targetUnavailable", "message": message })
}

fn title_label(a: &Value) -> String {
    let mut parts = vec![sanitize_label(s(a, "title")), sanitize_label(s(a, "sourceName"))];
    let kind = s(a, "kind");
    if !kind.is_empty() { parts.push(sanitize_label(kind)); }
    let count = i(a, "episodeCount");
    if count > 0 { parts.push(format!("共{count}集")); }
    parts.join(" · ")
}

fn episode_label(c: &Value) -> String {
    let title = s(c, "episodeTitle").trim();
    let num = c.get("episodeNumber").and_then(Value::as_i64)
        .or_else(|| c.get("episode").and_then(Value::as_i64));
    let label = match num {
        Some(n) => {
            let base = format!("第{n}集");
            if title.is_empty() || title == n.to_string() || title == base {
                base
            } else {
                let parsed = regex::Regex::new(r"(?i)第\s*(\d{1,4})\s*[集话話期章]|E\s*(\d{1,4})|更新至\s*(\d{1,4})|^\s*(\d{1,4})\s*$")
                    .ok()
                    .and_then(|re| re.captures(title))
                    .and_then(|cap| (1..cap.len()).filter_map(|idx| cap.get(idx))
                        .find_map(|m| m.as_str().parse::<i64>().ok()));
                if parsed == Some(n) { title.to_string() } else { format!("{base} · {title}") }
            }
        }
        None if !title.is_empty() => title.to_string(),
        None => format!("条目 #{}", i(c, "episodeId")),
    };
    sanitize_label(&label)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    if action == "label" {
        return json!({ "label": sanitize_label(s(q, "value")) });
    }
    let stale = "播放内容或连接已变化，请重新搜索弹幕";
    let valid = q.get("valid").and_then(Value::as_bool).unwrap_or(false);
    let session = q.get("session");
    let Some(sess) = session.and_then(Value::as_object) else { return reject(stale); };
    let session_valid = sess.get("valid").and_then(Value::as_bool).unwrap_or(false);
    if !valid || !session_valid {
        return reject(stale);
    }
    let context = json!({ "scope": sess.get("scope"), "playback": q.get("playback") });
    let params = q.get("params").unwrap_or(&Value::Null);
    let step = s(params, "step");
    let next_batch = i(q, "nextBatch") + 1;

    if step == "search" {
        let titles = q.get("titles").and_then(Value::as_array).cloned().unwrap_or_default();
        if titles.is_empty() {
            return reject("未找到作品，请换个片名或检查电视上的弹幕接口");
        }
        let labels: Vec<String> = titles.iter().map(title_label).collect();
        return json!({
            "executed": true,
            "done": false,
            "context": context,
            "titles": titles,
            "titlesBatch": next_batch,
            "episodesBatch": 0,
            "choices": { "batch": next_batch, "labels": labels },
            "message": "",
        });
    }

    let stored_ctx = q.get("context");
    if stored_ctx != Some(&context) {
        return reject(stale);
    }
    let index = params.get("index").and_then(Value::as_i64).unwrap_or(-1);
    let batch = i(params, "batch");
    if index < 0 {
        return reject(stale);
    }

    if step == "episodes" {
        let titles = q.get("titles").and_then(Value::as_array).cloned().unwrap_or_default();
        if batch != i(q, "titlesBatch") || (index as usize) >= titles.len() {
            return reject(stale);
        }
        let episodes = q.get("episodes").and_then(Value::as_array).cloned().unwrap_or_default();
        if episodes.is_empty() {
            return reject("未找到剧集，请换一个作品或来源");
        }
        let labels: Vec<String> = episodes.iter().map(episode_label).collect();
        return json!({
            "executed": true,
            "done": false,
            "context": context,
            "titles": titles,
            "episodes": episodes,
            "titlesBatch": i(q, "titlesBatch"),
            "episodesBatch": next_batch,
            "choices": { "batch": next_batch, "labels": labels },
            "message": "",
        });
    }

    if step != "apply" || batch != i(q, "episodesBatch") {
        return reject(stale);
    }
    let episodes = q.get("episodes").and_then(Value::as_array).cloned().unwrap_or_default();
    if (index as usize) >= episodes.len() {
        return reject(stale);
    }
    let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    if items.is_empty() {
        return reject("未获取到弹幕，请选择其他剧集或来源");
    }
    let count = items.len();
    json!({
        "executed": true,
        "done": true,
        "clear": true,
        "apply": { "candidate": episodes[index as usize], "items": items },
        "message": format!("电视已为本集加载 {count} 条弹幕"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_blocks_paths_and_truncates() {
        assert_eq!(sanitize_label("  a  b "), "a b");
        assert_eq!(sanitize_label("https://example.com/a"), "未命名");
        assert_eq!(sanitize_label("C:\\secret"), "未命名");
        assert_eq!(sanitize_label("/etc/passwd"), "未命名");
        let long = "字".repeat(200);
        assert_eq!(sanitize_label(&long).chars().count(), 120);
    }

    #[test]
    fn three_step_flow_and_batch_guard() {
        let sess = json!({ "valid": true, "scope": "s1" });
        let ctx = json!({ "scope": "s1", "playback": 3 });
        let titles = vec![json!({ "title": "某剧", "sourceName": "A", "episodeCount": 12 })];
        let s1 = handle(&json!({ "action": "handle", "session": sess, "playback": 3, "valid": true, "nextBatch": 0, "params": {"step":"search"}, "titles": titles }));
        assert_eq!(s1["executed"], true);
        assert_eq!(s1["choices"]["labels"][0], "某剧 · A · 共12集");
        let batch = i(&s1, "titlesBatch");
        let eps = vec![json!({ "episodeTitle": "第5集", "episodeNumber": 5, "episodeId": 55, "sourceName": "A" })];
        let s2 = handle(&json!({
            "action": "handle", "session": sess, "playback": 3, "valid": true,
            "nextBatch": batch, "context": ctx,
            "titles": titles, "titlesBatch": batch,
            "params": {"step":"episodes","batch":batch,"index":0}, "episodes": eps
        }));
        assert_eq!(s2["choices"]["labels"][0], "第5集");
        let s3 = handle(&json!({
            "action": "handle", "session": sess, "playback": 3, "valid": true,
            "nextBatch": i(&s2, "episodesBatch"), "context": ctx,
            "episodes": eps, "episodesBatch": i(&s2, "episodesBatch"),
            "params": {"step":"apply","batch":i(&s2, "episodesBatch"),"index":0},
            "items": [{"text":"hi","time":1}]
        }));
        assert_eq!(s3["done"], true);
        assert_eq!(s3["message"], "电视已为本集加载 1 条弹幕");
        let bad = handle(&json!({
            "action": "handle", "session": sess, "playback": 3, "valid": true,
            "nextBatch": 9, "context": json!({"scope":"s1","playback":99}),
            "params": {"step":"episodes","batch":1,"index":0}
        }));
        assert_eq!(bad["reason"], "targetUnavailable");
    }
}
