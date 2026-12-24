//! 字幕包缓存键安全文件名与多候选选择门禁（对齐上游
//! `services/subtitle/subtitle_package_store_io.dart` + `subtitle_from_bytes.dart`）。
//!
//! - 缓存目录 `<support>/subtitles/cache`：与当前字幕 `current-*.srt` 分开，清当前字幕不误删缓存；
//! - 键可能含 `|`、`/`、空格，统一替换为 `_` 后加 `.json`；
//! - 归档解出多条字幕时，若 `pickFirst == false` 必须让用户选择（上游实测自动打分挑错 SDH 的场景）；
//! - 只有一条时直接用它，不多一步点击。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn file_name_of(key: &str) -> String {
    let safe: String = key.chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .collect();
    format!("{safe}.json")
}

pub fn cache_path(support_dir: &str, key: &str) -> String {
    let sep = if support_dir.contains('\\') { '\\' } else { '/' };
    format!("{support_dir}{sep}subtitles{sep}cache{sep}{}", file_name_of(key))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "fileName" => json!({ "name": file_name_of(s(q, "key")) }),
        "cachePath" => json!({ "path": cache_path(s(q, "supportDir"), s(q, "key")) }),
        "pickChoices" => {
            let choices = q.get("choices").and_then(Value::as_array).cloned().unwrap_or_default();
            let pick_first = q.get("pickFirst").and_then(Value::as_bool).unwrap_or(true);
            let mode = if choices.is_empty() {
                "empty"
            } else if !pick_first && choices.len() > 1 {
                "choose"
            } else {
                "auto"
            };
            json!({
                "mode": mode,
                "needUserChoice": mode == "choose",
                "count": choices.len(),
                "selected": if mode == "auto" { choices.first().cloned() } else { None },
                "error": if mode == "empty" { "包内字幕解码为空" } else { "" },
            })
        }
        _ => json!({ "error": "unknown subtitle_package_cache action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_cache_filename() {
        assert_eq!(file_name_of("a|b/c d@e"), "a_b_c_d_e.json");
        assert!(file_name_of("").ends_with(".json"));
        assert!(cache_path("C:\\App", "k|1").contains("subtitles\\cache\\k_1.json"));
    }

    #[test]
    fn multiple_choices_require_user_when_pick_first_false() {
        let choices = json!([{"name":"zh.srt"},{"name":"eng.srt"},{"name":"SDH.srt"}]);
        let r = handle(&json!({ "action": "pickChoices", "choices": choices, "pickFirst": false }));
        assert_eq!(r["needUserChoice"], true);
        assert_eq!(r["selected"], Value::Null);
        let r = handle(&json!({ "action": "pickChoices", "choices": choices, "pickFirst": true }));
        assert_eq!(r["needUserChoice"], false);
        assert_eq!(r["selected"]["name"], "zh.srt");
        let r = handle(&json!({ "action": "pickChoices", "choices": [{"name":"only.srt"}], "pickFirst": false }));
        assert_eq!(r["mode"], "auto");
    }
}
