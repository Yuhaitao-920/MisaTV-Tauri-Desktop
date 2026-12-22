//! 巴士动漫（Dm84）返回的 `hhjx.hhplayer.com/?url=…` 专用解析。
//!
//! 对齐上游 yagami-hue/MisaTV 的 `HhplayerNative`：旧 Dm84 jar 的
//! `/api/parse` 请求已失效，但解析页仍在 `window.__HHJX_BOOTSTRAP__`
//! 里给出 `url/t/key`，按页面自己的 JSON POST（`client_fallback: true`）
//! 重新请求即可拿到真实 m3u8。

use std::collections::HashMap;

use reqwest::header::{HeaderMap, HeaderValue, COOKIE, SET_COOKIE};
use serde_json::{json, Value};

use crate::services::parse_service::{extract_parse_result, is_media_url, ParseResolution};

const API: &str = "https://hhjx.hhplayer.com/api/parse";
const ORIGIN: &str = "https://hhjx.hhplayer.com";
const HOST: &str = "hhjx.hhplayer.com";
const DEFAULT_UA: &str = "Mozilla/5.0 (X11; Linux aarch64) AppleWebKit/537.36 \
    (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

/// 只处理 `hhjx.hhplayer.com` 主机，避免把同名子域/伪装地址带进解析链。
pub fn is_hhplayer_page(url: &str) -> bool {
    reqwest::Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(|h| h.eq_ignore_ascii_case(HOST)))
        .unwrap_or(false)
}

fn header<'a>(headers: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
        .filter(|v| !v.trim().is_empty())
}

/// 从页面里截出 `window.__HHJX_BOOTSTRAP__ = {...};`。
///
/// `failure_html` 之类的字符串字段可能带 `}`，所以按花括号配对截取，
/// 跳过字符串内容与转义字符，不能遇到第一个 `}` 就收尾。
pub fn extract_bootstrap(html: &str) -> Option<Value> {
    let marker = html.find("__HHJX_BOOTSTRAP__")?;
    let start = marker + html[marker..].find('{')?;
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;

    for (offset, ch) in html[start..].char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let raw = &html[start..start + offset + ch.len_utf8()];
                    return serde_json::from_str(raw).ok();
                }
            }
            _ => {}
        }
    }
    None
}

fn upsert_cookie(jar: &mut Vec<(String, String)>, key: String, value: String) {
    if key.is_empty() {
        return;
    }
    if let Some(item) = jar.iter_mut().find(|(k, _)| k == &key) {
        item.1 = value;
    } else {
        jar.push((key, value));
    }
}

fn absorb_cookies(jar: &mut Vec<(String, String)>, raw: &str) {
    for line in raw.split(',') {
        let segment = line.split(';').next().unwrap_or("").trim();
        let Some((key, value)) = segment.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() || key.eq_ignore_ascii_case("expires") {
            continue;
        }
        upsert_cookie(jar, key.to_string(), value.trim().to_string());
    }
}

/// 合并调用方传入的 Cookie 与本次 GET 捕获的 Set-Cookie（同名以新值为准）。
fn session_cookie(existing: Option<&str>, response_headers: &HeaderMap) -> String {
    let mut jar: Vec<(String, String)> = Vec::new();
    if let Some(raw) = existing {
        absorb_cookies(&mut jar, raw);
    }
    for value in response_headers.get_all(SET_COOKIE) {
        if let Ok(raw) = value.to_str() {
            absorb_cookies(&mut jar, raw);
        }
    }
    jar.into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn is_code_200(data: &Value) -> bool {
    match data.get("code") {
        Some(Value::Number(n)) => n.as_i64() == Some(200),
        Some(Value::String(s)) => s.trim() == "200",
        _ => false,
    }
}

/// 请求 hhplayer 解析页并按页面自身的 JSON POST 取真实媒体地址。
pub async fn resolve(
    client: &reqwest::Client,
    page_url: &str,
    headers: &HashMap<String, String>,
) -> Option<ParseResolution> {
    let page = page_url.trim();
    if page.is_empty() || !is_hhplayer_page(page) {
        return None;
    }
    let ua = header(headers, "user-agent").unwrap_or(DEFAULT_UA).to_string();

    let mut page_request = client
        .get(page)
        .timeout(std::time::Duration::from_secs(15))
        .header("User-Agent", &ua)
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8");
    for (key, value) in headers {
        if !key.eq_ignore_ascii_case("cookie") {
            page_request = page_request.header(key, value);
        }
    }
    let page_response = page_request.send().await.ok()?;
    let response_headers = page_response.headers().clone();
    let html = page_response.text().await.ok()?;

    let boot = extract_bootstrap(&html)?;
    log::info!("[parse] hhplayer 命中 bootstrap 解析页");
    let opaque = boot.get("url").and_then(Value::as_str).unwrap_or("").trim();
    let key = boot.get("key").and_then(Value::as_str).unwrap_or("").trim();
    let t = boot.get("t")?;
    if opaque.is_empty() || key.is_empty() {
        log::warn!("[parse] hhplayer bootstrap 缺少 url/key/t");
        return None;
    }

    let cookie = session_cookie(header(headers, "cookie"), &response_headers);
    let mut post = client
        .post(API)
        .timeout(std::time::Duration::from_secs(20))
        .header("Accept", "application/json, text/plain, */*")
        .header("Origin", ORIGIN)
        .header("Referer", page)
        .header("User-Agent", &ua)
        .json(&json!({
            "url": opaque,
            "t": t,
            "key": key,
            "client_fallback": true,
        }));
    if !cookie.is_empty() {
        post = post.header(COOKIE, HeaderValue::from_str(&cookie).ok()?);
    }
    let text = post.send().await.ok()?.text().await.ok()?;
    let data: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => {
            log::warn!("[parse] hhplayer 返回非 JSON");
            return None;
        }
    };
    if !is_code_200(&data) {
        log::warn!(
            "[parse] hhplayer 解析返回异常 code={} msg={}",
            data.get("code").map(|v| v.to_string()).unwrap_or_default(),
            data.get("msg").and_then(Value::as_str).unwrap_or("")
        );
        return None;
    }

    let direct = data.get("url").and_then(Value::as_str).unwrap_or("").trim();
    if is_media_url(direct) {
        log::info!("[parse] hhplayer 原生解析成功");
        return Some(ParseResolution {
            url: direct.to_string(),
            headers: headers.clone(),
            via: "hhplayer:native".into(),
            ..Default::default()
        });
    }
    if let Some(hit) = extract_parse_result(&text) {
        if is_media_url(&hit.url) {
            log::info!("[parse] hhplayer 原生解析成功（结果提取）");
            return Some(ParseResolution {
                headers: headers.clone(),
                via: "hhplayer:native".into(),
                ..hit
            });
        }
    }
    log::warn!("[parse] hhplayer 返回非直链");
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_bootstrap_with_braces_inside_strings() {
        let html = r#"
<script>
window.__HHJX_BOOTSTRAP__={"url":"abc","t":1793601793,"key":"k",
"ts_key":"tk","failure_html":"播放失败，请刷新或稍候再试！{}"};</script>
<script>(() => { const d = window.__HHJX_BOOTSTRAP__; })();</script>
"#;
        let boot = extract_bootstrap(html).expect("应能截取 bootstrap");
        assert_eq!(boot.get("url").and_then(Value::as_str), Some("abc"));
        assert_eq!(boot.get("t").and_then(Value::as_i64), Some(1793601793));
        assert_eq!(boot.get("key").and_then(Value::as_str), Some("k"));
        assert_eq!(
            boot.get("failure_html").and_then(Value::as_str),
            Some("播放失败，请刷新或稍候再试！{}")
        );
    }

    #[test]
    fn returns_none_without_bootstrap() {
        assert!(extract_bootstrap("<html></html>").is_none());
    }

    #[test]
    fn matches_only_hhplayer_host() {
        assert!(is_hhplayer_page("https://hhjx.hhplayer.com/?url=https%3A%2F%2Fv.test%2F1.mp4"));
        assert!(is_hhplayer_page("http://HHJX.HHPLAYER.COM/api/parse"));
        assert!(!is_hhplayer_page("https://evil.test/?next=hhjx.hhplayer.com"));
        assert!(!is_hhplayer_page("not a url"));
    }

    #[test]
    fn captures_session_cookie_from_set_cookie() {
        let mut map = HeaderMap::new();
        map.append(
            SET_COOKIE,
            HeaderValue::from_static("kt=abc; Expires=Wed, 21 Oct 2026 07:28:00 GMT; Path=/"),
        );
        map.append(SET_COOKIE, HeaderValue::from_static("uid=42; Path=/"));
        let cookie = session_cookie(Some("old=1"), &map);
        assert!(cookie.contains("old=1"));
        assert!(cookie.contains("kt=abc"));
        assert!(cookie.contains("uid=42"));
        assert!(!cookie.contains("Expires"));
    }
}
