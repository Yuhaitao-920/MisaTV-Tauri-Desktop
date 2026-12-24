//! 蜘蛛播放结果归一化（对齐上游 `lib/services/play_result_parser.dart`）。
//!
//! 把 JS/PY 蜘蛛 `playerContent` / `play` 的返回（JSON 文本或裸地址）归一化为
//! `PlayResult`，处理网页播放页、多清晰度列表、内联/显式请求头、磁力/电驴、
//! `video://` 嗅探与 `proxy://` 本地代理路由，并把占位视频挡在播放器之外。

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::app_http_rules::normalize_host_url;
use super::play_page_unwrap::looks_like_image_media_url;
use super::subtitle_sidecar_rules::{from_spider, SubtitleSidecar};
use super::text_utils::{split_url_headers, split_url_headers_clean};
use super::vod_contract::{is_likely_video_page, is_playable_media_url};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayResult {
    pub url: String,
    #[serde(default)]
    pub flag: String,
    #[serde(default)]
    pub parse: i64,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality_label: Option<String>,
    #[serde(default)]
    pub sidecars: Vec<SubtitleSidecar>,
    #[serde(default)]
    pub alternatives: Vec<PlayResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_link: Option<String>,
}

impl PlayResult {
    fn err(flag: &str, message: impl Into<String>) -> Self {
        Self { flag: flag.to_string(), message: message.into(), ..Self::default() }
    }

    pub fn playable(&self) -> bool {
        !self.url.trim().is_empty() && self.parse == 0 && self.external_link.is_none()
    }
}

fn try_decode(text: &str) -> Option<Value> {
    let t = text.trim();
    if !(t.starts_with('{') || t.starts_with('[')) {
        return None;
    }
    serde_json::from_str(t).ok()
}

/// JSON 字符串字段取值时不能直接用 `Value::to_string()`（会给字符串加引号）。
fn as_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn page_hint(flag: &str, raw: &str) -> PlayResult {
    PlayResult {
        url: normalize_host_url(&split_url_headers_clean(raw)),
        parse: 1,
        flag: flag.to_string(),
        message: "该线路是网页播放页，正在尝试解析".into(),
        ..PlayResult::default()
    }
}

fn variant_name(value: Option<&Value>) -> String {
    let name = match value {
        None => String::new(),
        Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.trim().to_string(),
        Some(v) => v.to_string().trim().to_string(),
    };
    if name.len() > 30 || name.chars().any(|c| matches!(c, '/' | '?' | '=' | '&' | ':' | '\0'..='\x1f')) {
        return String::new();
    }
    name
}

fn header_map_from(explicit: Option<&Value>, headers: &mut HashMap<String, String>) {
    match explicit {
        Some(Value::Object(map)) => {
            for (k, v) in map {
                if !v.is_null() {
                    headers.insert(k.to_string(), as_text(v));
                }
            }
        }
        Some(Value::String(s)) if !s.trim().is_empty() => {
            if let Some(Value::Object(map)) = try_decode(s) {
                for (k, v) in map {
                    if !v.is_null() {
                        headers.insert(k.clone(), as_text(&v));
                    }
                }
            }
        }
        _ => {}
    }
}

fn inline_headers(raw: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Value::Object(map) = split_url_headers(raw) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                out.insert(k, s.to_string());
            }
        }
    }
    out
}

fn normalize_address(url: &str, flag: &str, parse: i64, msg: &str, map: &Value) -> PlayResult {
    if url.trim().is_empty() {
        return PlayResult::err(
            flag,
            if msg.is_empty() { "蜘蛛没有返回播放地址" } else { msg },
        );
    }
    let plain = split_url_headers_clean(url);
    let lower = plain.to_ascii_lowercase();
    if lower.starts_with("magnet:") || lower.starts_with("ed2k://") {
        // 磁力/电驴不是直链，但也不能当占位视频丢掉：交给上层内置 BT 引擎播放。
        return PlayResult {
            flag: flag.to_string(),
            message: if msg.is_empty() { "磁力/电驴链接由内置 BT 引擎播放" } else { msg }.into(),
            external_link: Some(plain),
            ..PlayResult::default()
        };
    }
    let mut headers = inline_headers(url);
    header_map_from(map.get("header").or_else(|| map.get("headers")), &mut headers);
    let bt = headers.iter().map(|(k, v)| (k.clone(), v.clone())).collect();

    if lower.starts_with("video://") {
        return PlayResult {
            parse: 1,
            flag: flag.to_string(),
            headers: bt,
            message: if msg.is_empty() { "该地址需要网页嗅探，内置播放器暂不支持" } else { msg }.into(),
            ..PlayResult::default()
        };
    }
    if lower.starts_with("proxy://") {
        return PlayResult {
            flag: flag.to_string(),
            headers: bt,
            message: if msg.is_empty() { "该源需要蜘蛛本地代理路由" } else { msg }.into(),
            ..PlayResult::default()
        };
    }
    if parse != 0 {
        // 解析目标必须是蜘蛛返回的页面地址，headers 要一并保留给网页嗅探带源内 UA/Referer。
        return PlayResult {
            url: normalize_host_url(&plain),
            parse,
            flag: flag.to_string(),
            headers: bt,
            message: if msg.is_empty() { format!("该资源需要 VIP/第三方解析（{parse}）") } else { msg.to_string() },
            ..PlayResult::default()
        };
    }
    let clean = normalize_host_url(&plain);
    if is_likely_video_page(&clean) {
        return PlayResult {
            url: clean,
            parse: 1,
            flag: flag.to_string(),
            headers: bt,
            message: if msg.is_empty() { "该线路是网页播放页，正在尝试解析" } else { msg }.into(),
            ..PlayResult::default()
        };
    }
    if !is_playable_media_url(&clean) {
        return PlayResult {
            parse: 1,
            flag: flag.to_string(),
            headers: bt,
            message: if msg.is_empty() {
                "蜘蛛返回的地址不是可播放直链（可能是选集参数或占位视频）"
            } else {
                msg
            }
            .into(),
            ..PlayResult::default()
        };
    }
    let quality = variant_name(map.get("resolutionName").or_else(|| map.get("quality")));
    PlayResult {
        url: clean,
        flag: flag.to_string(),
        headers: bt,
        message: msg.to_string(),
        quality_label: if quality.is_empty() { None } else { Some(quality) },
        sidecars: from_spider(map),
        ..PlayResult::default()
    }
}

pub fn normalize_spider_play(text: &str, flag: &str) -> PlayResult {
    let t = text.trim();
    if t.is_empty() {
        return PlayResult::err(flag, "蜘蛛没有返回播放地址");
    }
    let Some(decoded) = try_decode(t) else {
        if is_likely_video_page(t) {
            return page_hint(flag, t);
        }
        if is_playable_media_url(t) {
            return direct_play(t, flag);
        }
        return PlayResult::err(flag, "蜘蛛返回了无法识别的播放信息");
    };
    if let Some(obj) = decoded.as_object() {
        if obj.contains_key("__error") {
            let reason = obj.get("__error").map(as_text).unwrap_or_default();
            return PlayResult::err(flag, format!("蜘蛛返回错误：{reason}"));
        }
    }
    if let Some(list) = decoded.as_array() {
        let has_map = list.iter().any(Value::is_object);
        let has_media = list.iter().any(|v| v.as_str().map(is_playable_media_url).unwrap_or(false));
        if has_map || has_media {
            return normalize_spider_play(&json!({"url": list}).to_string(), flag);
        }
        for item in list {
            let url = item.as_str().unwrap_or("").trim();
            if is_likely_video_page(url) {
                return page_hint(flag, url);
            }
            if is_playable_media_url(url) {
                return direct_play(url, flag);
            }
        }
        return PlayResult::err(flag, "蜘蛛没有返回可播放地址");
    }
    if let Some(s) = decoded.as_str() {
        if is_likely_video_page(s) {
            return page_hint(flag, s);
        }
        if is_playable_media_url(s) {
            return direct_play(s, flag);
        }
        return PlayResult::err(flag, "蜘蛛返回了无法识别的播放信息");
    }
    let Some(map) = decoded.as_object() else {
        return PlayResult::err(flag, "蜘蛛返回了无法识别的播放信息");
    };
    let parse = map
        .get("parse")
        .map(|v| match v {
            Value::Null => 0,
            Value::String(s) => s.trim().parse::<i64>().unwrap_or(0),
            Value::Number(n) => n.as_i64().unwrap_or(0),
            _ => 0,
        })
        .unwrap_or(0);
    let msg = map.get("msg").map(as_text).unwrap_or_default().trim().to_string();

    if let Some(raw_url) = map.get("url").and_then(Value::as_array) {
        // TVBox 多清晰度常用 [名称, 地址, 名称, 地址]，请求头在外层。
        let mut choices: BTreeMap<String, PlayResult> = BTreeMap::new();
        let mut pending_label = String::new();
        for item in raw_url {
            let candidate = if let Some(obj) = item.as_object() {
                obj.get("url").map(as_text).unwrap_or_default().trim().to_string()
            } else {
                item.as_str().unwrap_or("").trim().to_string()
            };
            if !is_playable_media_url(&candidate) {
                pending_label = if item.is_string() { variant_name(Some(item)) } else { String::new() };
                continue;
            }
            let pending_value = Value::String(pending_label.clone());
            let label = if let Some(obj) = item.as_object() {
                variant_name(
                    obj.get("resolutionName")
                        .or_else(|| obj.get("name"))
                        .or_else(|| obj.get("quality"))
                        .or_else(|| obj.get("label"))
                        .or_else(|| Some(&pending_value)),
                )
            } else {
                variant_name(Some(&pending_value))
            };
            pending_label.clear();
            let mut item_map = map.clone();
            if let Some(obj) = item.as_object() {
                let header = obj
                    .get("header")
                    .or_else(|| obj.get("headers"))
                    .or_else(|| map.get("header"))
                    .or_else(|| map.get("headers"));
                if let Some(h) = header {
                    item_map.insert("header".into(), h.clone());
                }
            }
            let result = normalize_address(&candidate, flag, 0, &msg, &Value::Object(item_map));
            if !result.playable() || looks_like_image_media_url(&result.url) {
                continue;
            }
            choices.entry(result.url.clone()).or_insert(PlayResult {
                quality_label: if label.is_empty() { None } else { Some(label) },
                ..result
            });
        }
        if let Some((_, first)) = choices.iter().next() {
            let mut out = first.clone();
            out.alternatives = choices.values().skip(1).cloned().collect();
            return out;
        }
        return PlayResult::err(
            flag,
            if msg.is_empty() { "蜘蛛没有返回可播放地址".to_string() } else { msg.to_string() },
        );
    }
    let raw_url = map.get("url").map(as_text).unwrap_or_default().trim().to_string();
    normalize_address(&raw_url, flag, parse, &msg, &Value::Object(map.clone()))
}

pub fn direct_play(raw: &str, flag: &str) -> PlayResult {
    PlayResult {
        url: normalize_host_url(&split_url_headers_clean(raw)),
        flag: flag.to_string(),
        headers: inline_headers(raw).into_iter().collect(),
        ..PlayResult::default()
    }
}

pub fn handle(q: &Value) -> Value {
    let text = q.get("text").and_then(Value::as_str).unwrap_or("");
    let flag = q.get("flag").and_then(Value::as_str).unwrap_or("");
    let result = match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "directPlay" => direct_play(text, flag),
        _ => normalize_spider_play(text, flag),
    };
    serde_json::to_value(result).unwrap_or_else(|_| json!({"url": "", "flag": flag}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_url_and_inline_headers() {
        let r = normalize_spider_play(
            "https://a.b/v.mp4@User-Agent=Misatv@Referer=https://a.b/",
            "线路1",
        );
        assert_eq!(r.url, "https://a.b/v.mp4");
        assert_eq!(r.flag, "线路1");
        assert_eq!(r.headers.get("User-Agent").map(String::as_str), Some("Misatv"));
        assert!(r.playable());
    }

    #[test]
    fn spider_error_and_bare_media() {
        let r = normalize_spider_play(r#"{"__error":"spider down"}"#, "f");
        assert_eq!(r.url, "");
        assert!(r.message.contains("spider down"));
        let r2 = normalize_spider_play("https://a.b/x.m3u8", "f");
        assert_eq!(r2.url, "https://a.b/x.m3u8");
        assert_eq!(r2.parse, 0);
    }

    #[test]
    fn magnet_and_proxy_and_video_scheme() {
        let r = normalize_spider_play(r#"{"url":"magnet:?xt=urn:btih:ABC"}"#, "f");
        assert_eq!(r.url, "");
        assert_eq!(r.external_link.as_deref(), Some("magnet:?xt=urn:btih:ABC"));
        let p = normalize_spider_play(r#"{"url":"proxy://x","parse":0}"#, "f");
        assert_eq!(p.url, "");
        assert!(p.message.contains("代理"));
        let v = normalize_spider_play(r#"{"url":"video://x","parse":0}"#, "f");
        assert_eq!(v.parse, 1);
    }

    #[test]
    fn multi_quality_choices_and_image_reject() {
        let payload = json!({
            "url": ["高清", "https://a.b/1.mp4", "标清", "https://a.b/2.mp4", "https://a.b/p.jpg"],
            "header": {"Referer": "https://a.b/"}
        });
        let r = normalize_spider_play(&payload.to_string(), "f");
        assert_eq!(r.url, "https://a.b/1.mp4");
        assert_eq!(r.quality_label.as_deref(), Some("高清"));
        assert_eq!(r.alternatives.len(), 1);
        assert_eq!(r.alternatives[0].url, "https://a.b/2.mp4");
        assert_eq!(r.headers.get("Referer").map(String::as_str), Some("https://a.b/"));
    }

    #[test]
    fn video_page_and_placeholder_rejected() {
        let r = normalize_spider_play(r#"{"url":"https://v.qq.com/x/cover/abc.html","parse":0}"#, "f");
        assert_eq!(r.parse, 1);
        assert_eq!(r.url, "https://v.qq.com/x/cover/abc.html");
        let r2 = normalize_spider_play(r#"{"url":"https://a.b/error.mp4","parse":0}"#, "f");
        assert_eq!(r2.url, "");
        assert_eq!(r2.parse, 1);
        let r3 = normalize_spider_play(r#"{"url":"https://a.b/?id=1&parse=1","parse":2}"#, "f");
        assert_eq!(r3.parse, 2);
        assert!(r3.headers.is_empty());
    }

    #[test]
    fn array_of_strings_and_unicode_host() {
        let r = normalize_spider_play(r#"["https://a.b/x.m3u8"]"#, "f");
        assert_eq!(r.url, "https://a.b/x.m3u8");
        let r2 = normalize_spider_play("https://影视仓.com/a.mp4", "f");
        assert_eq!(r2.url, "https://xn--5mqx81b535a.com/a.mp4");
    }
}
