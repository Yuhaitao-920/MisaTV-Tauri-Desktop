//! VIP / 网页解析链：对齐上游 yagami-hue/MisaTV 的 `ParseService`。
//!
//! 顺序：JSON 接口（type 1/2，先 GET 再 POST 表单）→ 网页接口（type 0，
//! 交给网页嗅探）→ 直接嗅探目标地址。整体 45 秒预算，单接口 8 秒超时。

use std::collections::HashMap;
use std::future::Future;
use std::time::{Duration, Instant};

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::ParseConfig;

const URL_ENCODE: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~')
    .remove(b'!')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

const DESKTOP_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
    (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

const MAX_JSON_PARSES: usize = 4;
const MAX_PAGE_PARSES: usize = 2;
const JSON_TIMEOUT: Duration = Duration::from_secs(8);
const TOTAL_BUDGET: Duration = Duration::from_secs(45);

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseResolution {
    pub url: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub via: String,
    /// 嗅探确认的媒体类型（video/hls/dash），无后缀 HLS 也能识别。
    #[serde(default)]
    pub web_media_kind: Option<String>,
}

impl ParseResolution {
    fn with_via(mut self, via: String) -> Self {
        self.via = via;
        self
    }
}

fn is_http(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

/// error.mp4 之类的占位视频不是解析结果。
pub fn is_error_video_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("error.mp4") || lower.contains("/mizhicdn/video/error")
}

/// 对齐上游 `ParseService.isMediaUrl`。
pub fn is_media_url(url: &str) -> bool {
    let value = url.trim();
    if value.is_empty() || is_error_video_url(value) {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    let path = lower.split(['?', '#']).next().unwrap_or(&lower);
    [".m3u8", ".mp4", ".flv", ".mkv", ".mov", ".m4v", ".mp2t", ".ts", ".m4s", ".webm"]
        .iter()
        .any(|ext| path.ends_with(ext))
}

fn is_junk_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    const JUNK: &[&str] = &[
        "adposter", "advert", "adserver", "/ads/", "ad_", "banner", "poster",
        "placeholder", "loading", "logo", "sprite", "thumb", "hm.js",
        "google-analytics", "googletagmanager", "doubleclick",
    ];
    JUNK.iter().any(|j| lower.contains(j))
}

/// 本地中继 `/play?url=` 还原成真实目标。
pub fn unwrap_relay_url(url: &str) -> String {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://127.0.0.1:")
        || lower.starts_with("http://localhost:"))
        || !lower.contains("/play")
    {
        return trimmed.to_string();
    }
    if let Ok(parsed) = reqwest::Url::parse(trimmed) {
        if let Some((_, inner)) = parsed.query_pairs().find(|(k, _)| k == "url") {
            if is_http(&inner) {
                return inner.into_owned();
            }
        }
    }
    trimmed.to_string()
}

/// 对齐上游 `ParseService.buildParseUrl`：{url} 占位、末尾 ?/&// 与 query 拼接。
pub fn build_parse_url(parse_url: &str, target: &str) -> String {
    let base = parse_url.trim();
    let value = target.trim();
    if base.is_empty() || value.is_empty() {
        return String::new();
    }
    if base.contains("{url}") {
        return base.replace("{url}", &utf8_percent_encode(value, URL_ENCODE).to_string());
    }
    if base.ends_with('=') || base.ends_with('?') || base.ends_with('&') || base.ends_with('/') {
        return format!("{base}{value}");
    }
    let sep = if base.contains('?') { '&' } else { '?' };
    format!("{base}{sep}url={}", utf8_percent_encode(value, URL_ENCODE))
}

fn collect_urls(value: &Value, key: &str, depth: usize, hits: &mut Vec<(String, i32)>) {
    if depth > 6 {
        return;
    }
    match value {
        Value::String(raw) => {
            let mut text = raw.trim().to_string();
            if text.starts_with("//") {
                text = format!("https:{text}");
            }
            if !is_http(&text) || is_error_video_url(&text) {
                return;
            }
            if text.chars().any(|c| c.is_whitespace() || c == '<' || c == '>' || c == '\'') {
                return;
            }
            let mut score = 0;
            if is_media_url(&text) {
                score += 4;
            }
            let lower_key = key.to_ascii_lowercase();
            if [
                "url", "playurl", "play_url", "videourl", "video_url", "video",
                "src", "source", "m3u8", "link", "path", "result", "data",
            ]
            .contains(&lower_key.as_str())
            {
                score += 2;
            }
            let lower = text.to_ascii_lowercase();
            let path = lower.split(['?', '#']).next().unwrap_or(&lower);
            if [".html", ".htm", ".php", ".jsp", ".asp", ".aspx"]
                .iter()
                .any(|ext| path.ends_with(ext))
            {
                score -= 3;
            }
            hits.push((text, score));
        }
        Value::Array(arr) => {
            for item in arr {
                collect_urls(item, key, depth + 1, hits);
            }
        }
        Value::Object(map) => {
            for (k, v) in map {
                collect_urls(v, k, depth + 1, hits);
            }
        }
        _ => {}
    }
}

fn collect_headers(value: &Value, depth: usize, out: &mut HashMap<String, String>) {
    if depth > 6 {
        return;
    }
    let Value::Object(map) = value else { return };
    for (key, item) in map {
        let lower = key.to_ascii_lowercase();
        if lower == "header" || lower == "headers" {
            if let Value::Object(headers) = item {
                for (k, v) in headers {
                    let text = match v {
                        Value::String(s) => s.trim().to_string(),
                        Value::Number(n) => n.to_string(),
                        _ => String::new(),
                    };
                    if !text.is_empty() {
                        out.insert(k.clone(), text);
                    }
                }
                continue;
            }
        }
        collect_headers(item, depth + 1, out);
    }
}

/// 解析接口返回：裸地址 / JSON / JSONP，抽取最像媒体地址的 URL 与请求头。
pub fn extract_parse_result(text: &str) -> Option<ParseResolution> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if is_http(trimmed)
        && !trimmed.chars().any(|c| c.is_whitespace() || c == '<' || c == '>')
        && !is_error_video_url(trimmed)
    {
        return Some(ParseResolution {
            url: trimmed.to_string(),
            ..Default::default()
        });
    }

    let decoded: Option<Value> = match serde_json::from_str(trimmed) {
        Ok(v) => Some(v),
        Err(_) => {
            // JSONP: callback({...});
            let start = trimmed.rfind('(')?;
            let end = trimmed.rfind(')')?;
            if end <= start + 1 {
                return None;
            }
            serde_json::from_str(&trimmed[start + 1..end]).ok()
        }
    };
    let root = decoded?;
    let mut hits = Vec::new();
    collect_urls(&root, "", 0, &mut hits);
    hits.sort_by(|a, b| b.1.cmp(&a.1));
    let url = hits.into_iter().find(|(_, score)| *score >= 0)?.0;

    let mut all_headers = HashMap::new();
    collect_headers(&root, 0, &mut all_headers);
    let mut headers = HashMap::new();
    for (k, v) in all_headers {
        let lower = k.to_ascii_lowercase();
        if ["cookie", "ua", "user-agent", "referer"].contains(&lower.as_str()) {
            let key = if lower == "ua" { "User-Agent" } else { &k };
            headers.insert(key.to_string(), v);
        }
    }
    Some(ParseResolution {
        url,
        headers,
        via: String::new(),
        ..Default::default()
    })
}

async fn http_text(
    client: &reqwest::Client,
    url: &str,
    headers: &HashMap<String, String>,
    timeout: Duration,
) -> Result<String, String> {
    let mut request = client
        .get(url)
        .timeout(timeout)
        .header("User-Agent", DESKTOP_UA);
    for (k, v) in headers {
        request = request.header(k, v);
    }
    let response = request.send().await.map_err(|e| e.to_string())?;
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    Ok(match String::from_utf8(bytes.to_vec()) {
        Ok(s) => s,
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    })
}

async fn try_json_parse(parse: &ParseConfig, target: &str) -> Option<ParseResolution> {
    let client = crate::services::proxy::client_builder()
        .timeout(JSON_TIMEOUT)
        .build()
        .ok()?;
    let url = build_parse_url(&parse.url, target);
    if !url.is_empty() {
        if let Ok(text) = http_text(&client, &url, &HashMap::new(), JSON_TIMEOUT).await {
            if let Some(hit) = extract_parse_result(&text) {
                return Some(hit);
            }
        }
    }
    if let Ok(response) = client
        .post(&parse.url)
        .timeout(JSON_TIMEOUT)
        .form(&[("url", target)])
        .send()
        .await
    {
        if let Ok(text) = response.text().await {
            if let Some(hit) = extract_parse_result(&text) {
                return Some(hit);
            }
        }
    }
    None
}

/// 执行完整解析链。`sniff` 由调用方注入：Android 上是 WebView 嗅探插件，
/// 其它平台回落到 HTTP 页面扫描。
pub async fn resolve<F, Fut>(
    parses: &[ParseConfig],
    target: &str,
    headers: &HashMap<String, String>,
    click: &str,
    sniff: F,
) -> Option<ParseResolution>
where
    F: Fn(String, HashMap<String, String>, String) -> Fut,
    Fut: Future<Output = Option<ParseResolution>>,
{
    let url = unwrap_relay_url(target);
    if !is_http(&url) {
        return None;
    }
    if is_media_url(&url) {
        return Some(ParseResolution {
            url,
            via: "already-media".into(),
            ..Default::default()
        });
    }

    // 巴士动漫（Dm84）的 hhjx 页面自带 bootstrap，先用页面自己的 JSON POST
    // 原生解析；成功直接返回，失败再走通用 parses[] / 网页嗅探。
    if super::hhplayer::is_hhplayer_page(&url) {
        if let Ok(client) = crate::services::proxy::client_builder()
            .timeout(Duration::from_secs(20))
            .build()
        {
            if let Some(hit) = super::hhplayer::resolve(&client, &url, headers).await {
                return Some(hit.with_via("hhplayer:native".into()));
            }
        }
    }

    let deadline = Instant::now() + TOTAL_BUDGET;
    let left = || Instant::now() < deadline;
    let list: Vec<&ParseConfig> = parses
        .iter()
        .filter(|p| p.name != "超级解析" && p.parse_type != 4 && is_http(&p.url))
        .collect();

    for parse in list.iter().filter(|p| p.parse_type == 1 || p.parse_type == 2).take(MAX_JSON_PARSES) {
        if !left() {
            break;
        }
        if let Some(hit) = try_json_parse(parse, &url).await {
            return Some(hit.with_via(format!("json:{}", parse.name)));
        }
    }

    for parse in list.iter().filter(|p| p.parse_type == 0).take(MAX_PAGE_PARSES) {
        if !left() {
            break;
        }
        let page = build_parse_url(&parse.url, &url);
        if page.is_empty() {
            continue;
        }
        if let Some(hit) = sniff(page, headers.clone(), click.to_string()).await {
            if !is_error_video_url(&hit.url) {
                return Some(hit.with_via(format!("sniff:{}", parse.name)));
            }
        }
    }

    if left() {
        if let Some(hit) = sniff(url, headers.clone(), click.to_string()).await {
            if !is_error_video_url(&hit.url) {
                return Some(hit.with_via("sniff:direct".into()));
            }
        }
    }
    None
}

/// 无 WebView 时的兜底：直接拉页面 HTML，扫描 m3u8/mp4/flv 并进入一层 iframe。
pub async fn http_sniff(url: &str, headers: &HashMap<String, String>) -> Option<ParseResolution> {
    let client = crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(15))
        .build()
        .ok()?;
    let html = http_text(&client, url, headers, Duration::from_secs(15))
        .await
        .ok()?;
    if let Some(hit) = scan_html(&html, url) {
        return Some(hit);
    }

    let iframe_re = Regex::new(r#"(?i)<iframe[^>]+src=["']([^"']+)["']"#).ok()?;
    for caps in iframe_re.captures_iter(&html) {
        let src = caps.get(1)?.as_str().trim();
        if src.is_empty() {
            continue;
        }
        let absolute = if is_http(src) {
            src.to_string()
        } else if src.starts_with("//") {
            format!("https:{src}")
        } else {
            let base = reqwest::Url::parse(url).ok()?;
            base.join(src).map(|u| u.to_string()).unwrap_or_default()
        };
        if absolute.is_empty() || absolute == url {
            continue;
        }
        let inner = http_text(&client, &absolute, headers, Duration::from_secs(15))
            .await
            .unwrap_or_default();
        if let Some(hit) = scan_html(&inner, &absolute) {
            return Some(hit);
        }
    }
    None
}

fn scan_html(html: &str, base: &str) -> Option<ParseResolution> {
    let re = Regex::new(
        r#"(?i)(?:https?:)?//[^\s"'<>]+?\.(?:m3u8|mp4|flv|m4s|ts)(?:\?[^\s"'<>]*)?"#,
    )
    .ok()?;
    let mut best: Option<(String, i32, super::web_media::WebMediaKind)> = None;
    for mat in re.find_iter(html) {
        let mut url = mat.as_str().to_string();
        if url.starts_with("//") {
            url = format!("https:{url}");
        }
        if is_error_video_url(&url) || is_junk_url(&url) {
            continue;
        }
        // 对齐上游 73f58a9aa6 classifyWebMedia：HTML 嗅探只认播放清单或完整
        // 视频，单个 ts/m4s 分片不能当独立播放目标（否则 mpv 只播几秒的碎片）。
        // 注意这里 mime 来自页面文本、不可信，故只用 path 判定：清单/视频后缀放行，
        // 分片后缀（.ts/.m4s/init/segment…）一律拒绝，与 web_media.rs 口径一致。
        let kind = match super::web_media::classify_web_media(&url, "", false) {
            Some(k) => k,
            None => continue,
        };
        let rank = match kind {
            super::web_media::WebMediaKind::Hls => 3,
            super::web_media::WebMediaKind::Dash => 3,
            super::web_media::WebMediaKind::Video => 2,
        };
        if best.as_ref().map(|(_, r, _)| rank > *r).unwrap_or(true) {
            best = Some((url, rank, kind));
        }
    }
    let (url, _, kind) = best?;
    let _ = base;
    Some(ParseResolution {
        url,
        headers: HashMap::new(),
        via: "http-sniff".into(),
        web_media_kind: Some(kind.as_str().to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_parse_url_like_upstream() {
        assert_eq!(
            build_parse_url("https://p.test/jx/{url}", "https://a.test/x"),
            "https://p.test/jx/https%3A%2F%2Fa.test%2Fx"
        );
        assert_eq!(
            build_parse_url("https://p.test/jx/?", "https://a.test/x"),
            "https://p.test/jx/?https://a.test/x"
        );
        assert_eq!(
            build_parse_url("https://p.test/jx", "https://a.test/x"),
            "https://p.test/jx?url=https%3A%2F%2Fa.test%2Fx"
        );
    }

    #[test]
    fn extracts_best_url_and_headers() {
        let json = r#"{"code":1,"data":{"url":"https://cdn.test/a.m3u8","header":{"User-Agent":"UA","Referer":"https://p.test/","Cookie":"kt=1","Other":"x"}}}"#;
        let hit = extract_parse_result(json).expect("应解析成功");
        assert_eq!(hit.url, "https://cdn.test/a.m3u8");
        assert_eq!(hit.headers.get("User-Agent"), Some(&"UA".to_string()));
        assert_eq!(hit.headers.get("Cookie"), Some(&"kt=1".to_string()));
        assert!(!hit.headers.contains_key("Other"));
    }

    #[test]
    fn unwraps_relay_and_identifies_media() {
        assert_eq!(
            unwrap_relay_url("http://127.0.0.1:17890/play?url=https%3A%2F%2Fv.test%2Fa.m3u8"),
            "https://v.test/a.m3u8"
        );
        assert!(is_media_url("https://v.test/a.m3u8?token=1"));
        assert!(!is_media_url("https://v.test/watch/1.html"));
        assert!(!is_media_url("https://v.test/error.mp4"));
    }

    #[test]
    fn html_sniff_rejects_single_fragments() {
        // 对齐上游 73f58a9aa6：HTML 嗅探时单个分片不能当播放目标。
        let only_fragments = r#"<video><source src="https://cdn.test/seg-013.ts"></video>
            <script>window.u="https://cdn.test/init.mp4"</script>"#;
        assert!(scan_html(only_fragments, "https://p.test/").is_none());
        // 有清单时优先选清单，忽略分片。
        let mixed = r#"<script>"https://cdn.test/seg-013.ts","https://cdn.test/a.m3u8"</script>"#;
        let hit = scan_html(mixed, "https://p.test/").expect("应识别清单");
        assert_eq!(hit.url, "https://cdn.test/a.m3u8");
        // 完整 mp4 仍可识别。
        let mp4 = r#"<video src="https://cdn.test/movie.mp4"></video>"#;
        assert_eq!(scan_html(mp4, "https://p.test/").map(|h| h.url).as_deref(), Some("https://cdn.test/movie.mp4"));
    }
}
