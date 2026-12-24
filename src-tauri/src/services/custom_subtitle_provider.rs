//! 用户自定义字幕 API 解析与候选展开（对齐上游 `services/subtitle/custom_provider.dart`）。
//!
//! - 配置每行一个：`名称@https://example.com/sub?title={title}&ep={episode}`；
//! - 占位符：`{title}` `{year}` `{season}` `{episode}` `{rawName}`；
//! - 接口可返回 JSON 候选列表（顶层数组或 `data/results/subtitles/list/items` 下）或直接返回字幕文件；
//! - 默认标签取主机名（去 `www.`），同地址去重，空行 / `#` 注释 / 非法地址忽略。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Map, Value};
use url::Url;

use super::subtitle_archive_kind::detect_archive_kind;
use super::subtitle_query::{extract_ep, normalize_title};

static RE_SCHEME: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^[a-z][a-z0-9+.\-]*://").unwrap());
static RE_HTTPS: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^https?://").unwrap());
static RE_SUBTITLE_CONTENT: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:^|\n)(?:\d{1,2}:\d{2}:\d{2}[,.]\d{2,3}\s*-->|[\[<]?(?:script info|webvtt)\b|dialogue:)").unwrap()
});

pub const ALLOWED_FORMATS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub", "txt", "zip", "gz"];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn has_scheme(s: &str) -> bool {
    RE_SCHEME.is_match(s)
}

fn probe_template(template: &str) -> String {
    template
        .replace("{title}", "x")
        .replace("{rawName}", "x")
        .replace("{year}", "2024")
        .replace("{season}", "1")
        .replace("{episode}", "1")
}

fn valid_template(template: &str) -> bool {
    if !RE_HTTPS.is_match(template) {
        return false;
    }
    Url::parse(&probe_template(template))
        .map(|u| !u.host_str().unwrap_or("").is_empty())
        .unwrap_or(false)
}

fn host_label(template: &str) -> String {
    Url::parse(&probe_template(template))
        .map(|u| u.host_str().unwrap_or("").trim_start_matches("www.").to_string())
        .unwrap_or_default()
}

fn percent_encode_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        let c = *b;
        if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'~') {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{c:02X}"));
        }
    }
    out
}

/// 解析多行配置；返回 `{ id, name, urlTemplate }` 数组。
pub fn parse_custom_subtitle_apis(text: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in text.split(|c| c == '\n' || c == '\r') {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let at = line.rfind('@');
        let mut name = String::new();
        let mut template = line.to_string();
        if let Some(pos) = at {
            if pos > 0 {
                let tail = line[pos + 1..].trim();
                if has_scheme(tail) {
                    name = line[..pos].trim().to_string();
                    template = tail.to_string();
                }
            }
        }
        if !valid_template(&template) {
            continue;
        }
        let key = template.trim().to_string();
        if !seen.insert(key.clone()) {
            continue;
        }
        let label = if name.is_empty() { host_label(&key) } else { name };
        let label = if label.is_empty() { "自定义字幕".to_string() } else { label };
        out.push(json!({
            "id": format!("custom:{}", out.len()),
            "name": label,
            "urlTemplate": key,
        }));
    }
    out
}

/// 用查询条件展开 URL 模板。
pub fn custom_subtitle_url(template: &str, raw_name: &str, title: &str, year: &str, season: &str, episode: &str) -> String {
    let raw = raw_name.trim();
    let source = if !title.trim().is_empty() { title.trim() } else { raw };
    let norm = normalize_title(source);
    let ep = if !episode.trim().is_empty() {
        episode.trim().to_string()
    } else {
        extract_ep(if !raw.is_empty() { raw } else { source })
    };
    template
        .replace("{title}", &percent_encode_component(&norm))
        .replace("{rawName}", &percent_encode_component(if raw.is_empty() { source } else { raw }))
        .replace("{year}", year)
        .replace("{season}", season)
        .replace("{episode}", &ep)
}

fn text_field(item: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(v) = item.get(*k) {
            match v {
                Value::String(s) if !s.trim().is_empty() => return s.trim().to_string(),
                Value::Number(n) => return n.to_string(),
                _ => {}
            }
        }
    }
    String::new()
}

fn absolute_url(base: &str, raw: &str) -> String {
    if Url::parse(raw).map(|u| u.scheme().is_empty() == false).unwrap_or(false) {
        return raw.to_string();
    }
    Url::parse(base).and_then(|u| u.join(raw)).map(|u| u.to_string()).unwrap_or_default()
}

pub fn format_of_url(url: &str) -> String {
    let path = Url::parse(url).map(|u| u.path().to_string()).unwrap_or_else(|_| url.to_string());
    let dot = match path.rfind('.') {
        Some(d) if d + 1 < path.len() => d,
        _ => return "srt".to_string(),
    };
    let ext = path[dot + 1..].to_lowercase();
    if ALLOWED_FORMATS.contains(&ext.as_str()) { ext } else { "srt".to_string() }
}

pub fn looks_like_subtitle(bytes: &[u8], text: &str) -> bool {
    if detect_archive_kind(bytes).is_some() {
        return true;
    }
    let lower = text.trim().to_lowercase();
    if lower.starts_with("<!doctype") || lower.starts_with("<html") {
        return false;
    }
    RE_SUBTITLE_CONTENT.is_match(text.trim()) || text.contains("-->")
}

fn items_of(raw: &Value) -> Vec<Value> {
    match raw {
        Value::Array(arr) => arr.clone(),
        Value::Object(_) => {
            let url_keys = ["url", "downloadUrl", "download_url", "link"];
            if url_keys.iter().any(|k| !text_field(raw, &[*k]).is_empty()) {
                return vec![raw.clone()];
            }
            for key in ["data", "results", "subtitles", "list", "items"] {
                if let Some(v) = raw.get(key) {
                    match v {
                        Value::Array(_) => return items_of(v),
                        Value::Object(_) => {
                            let nested = items_of(v);
                            if !nested.is_empty() {
                                return nested;
                            }
                        }
                        _ => {}
                    }
                }
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// 从 JSON 响应提取候选列表。
pub fn candidates_from_json(raw: &Value, api: &Value, base_url: &str, episode_hint: &str) -> Vec<Value> {
    let api_id = s(api, "id");
    let api_name = s(api, "name");
    let mut out = Vec::new();
    for item in items_of(raw) {
        let url = text_field(&item, &["url", "downloadUrl", "download_url", "link", "file", "src"]);
        if url.is_empty() {
            continue;
        }
        let absolute = absolute_url(base_url, &url);
        if absolute.is_empty() {
            continue;
        }
        let title = text_field(&item, &["title", "name", "label"]);
        let language = text_field(&item, &["language", "lang", "languageName"]);
        let format = text_field(&item, &["format", "ext", "extension", "type"]);
        let id = text_field(&item, &["id", "subId", "sub_id"]);
        let subname = text_field(&item, &["subname", "videoName", "video_name"]);
        let detail = text_field(&item, &["detail", "desc", "description"]);
        let video_name = text_field(&item, &["videoName", "video_name", "subname"]);
        let fmt = if format.is_empty() { format_of_url(&absolute) } else { format.to_lowercase() };
        let mut obj = Map::new();
        obj.insert("providerId".into(), json!(api_id));
        obj.insert("providerName".into(), json!(api_name));
        obj.insert("id".into(), json!(if id.is_empty() { absolute.clone() } else { id }));
        obj.insert("title".into(), json!(if title.is_empty() { api_name.to_string() } else { title }));
        obj.insert("language".into(), json!(if language.is_empty() { "自动".to_string() } else { language }));
        obj.insert("format".into(), json!(fmt));
        obj.insert("downloadUrl".into(), json!(absolute));
        obj.insert("subname".into(), json!(subname));
        obj.insert("detail".into(), json!(detail));
        obj.insert("videoName".into(), json!(video_name));
        obj.insert("episodeHint".into(), json!(episode_hint));
        out.push(Value::Object(obj));
    }
    out
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "parseApis" => json!({ "apis": parse_custom_subtitle_apis(s("text")) }),
        "buildUrl" => json!({
            "url": custom_subtitle_url(
                s("template"), s("rawName"), s("title"), s("year"), s("season"), s("episode")
            )
        }),
        "candidatesFromJson" => json!({
            "candidates": candidates_from_json(
                q.get("json").unwrap_or(&Value::Null),
                q.get("api").unwrap_or(&json!({})),
                s("baseUrl"),
                s("episodeHint"),
            )
        }),
        "looksLikeSubtitle" => {
            let bytes: Vec<u8> = q.get("bytes").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect())
                .unwrap_or_default();
            json!({ "ok": looks_like_subtitle(&bytes, s("text")) })
        }
        "formatOfUrl" => json!({ "format": format_of_url(s("url")) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_apis_dedupe_and_label() {
        let txt = "# comment\n\n字幕源@https://sub.example.com/api?title={title}&ep={episode}\nhttps://sub.example.com/api?title={title}&ep={episode}\nnot-a-url\nhttps://a.org/x";
        let apis = parse_custom_subtitle_apis(txt);
        assert_eq!(apis.len(), 2);
        assert_eq!(apis[0]["name"], "字幕源");
        assert_eq!(apis[1]["name"], "a.org");
    }

    #[test]
    fn url_template_and_candidates() {
        let url = custom_subtitle_url("https://s.io/q?t={title}&e={episode}&y={year}", "繁花.2023.第11集.1080p", "", "", "", "");
        assert!(url.contains("t=%E7%B9%81%E8%8A%B1"));
        assert!(url.contains("e=11"));
        let raw = json!({"data": {"list": [{"url": "/dl/1.srt", "title": "简中", "lang": "zh"}]}});
        let c = candidates_from_json(&raw, &json!({"id": "custom:0", "name": "源"}), "https://s.io/q", "11");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0]["downloadUrl"], "https://s.io/dl/1.srt");
        assert_eq!(c[0]["format"], "srt");
    }

    #[test]
    fn subtitle_detection() {
        assert!(looks_like_subtitle(b"", "1\n00:00:01,000 --> 00:00:02,000\nhi"));
        assert!(looks_like_subtitle(b"PK\x03\x04", ""));
        assert!(!looks_like_subtitle(b"", "<html>not found</html>"));
        assert_eq!(format_of_url("https://a.com/x.ASS?t=1"), "ass");
    }
}
