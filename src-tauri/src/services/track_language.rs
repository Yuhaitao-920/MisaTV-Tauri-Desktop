//! 音轨 / 字幕语言标签归一（对齐上游 `services/player/track_language.dart`）。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn track_language_label(raw: &str) -> String {
    let v = raw.trim().to_lowercase();
    if v.is_empty() || v == "und" || v == "unknown" {
        return String::new();
    }
    let label = if v == "chi" || v == "zho" || v == "chs" || v == "cht" || v.starts_with("zh") {
        "中文"
    } else if v == "eng" || v.starts_with("en") {
        "英语"
    } else if v == "jpn" || v.starts_with("ja") {
        "日语"
    } else if v == "kor" || v.starts_with("ko") {
        "韩语"
    } else if v == "fra" || v == "fre" || v.starts_with("fr") {
        "法语"
    } else if v == "deu" || v == "ger" || v.starts_with("de") {
        "德语"
    } else if v == "spa" || v.starts_with("es") {
        "西班牙语"
    } else if v == "rus" || v.starts_with("ru") {
        "俄语"
    } else if v == "ita" || v.starts_with("it") {
        "意大利语"
    } else if v == "por" || v.starts_with("pt") {
        "葡萄牙语"
    } else if v == "ara" || v.starts_with("ar") {
        "阿拉伯语"
    } else {
        return raw.trim().to_string();
    };
    label.to_string()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "label" => json!({ "label": track_language_label(s(q, "raw")) }),
        "labels" => {
            let raws = q.get("raws").and_then(Value::as_array).cloned().unwrap_or_default();
            let out: Vec<String> = raws
                .iter()
                .map(|v| track_language_label(v.as_str().unwrap_or("")))
                .collect();
            json!({ "labels": out })
        }
        _ => json!({ "error": "unknown track_language action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn iso_codes_to_chinese_labels() {
        assert_eq!(track_language_label("chi"), "中文");
        assert_eq!(track_language_label("zh-Hans"), "中文");
        assert_eq!(track_language_label("jpn"), "日语");
        assert_eq!(track_language_label("und"), "");
        assert_eq!(track_language_label("Cantonese"), "Cantonese");
    }
}
