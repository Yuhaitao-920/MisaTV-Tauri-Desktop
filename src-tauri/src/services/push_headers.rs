//! 对齐上游 `lib/services/player/push_headers.dart`（f633acfa782a）。
//!
//! 推送播放直链支持在地址后附带请求头：
//! - Kodi 风格 `https://host/a.m3u8|Referer=https%3A%2F%2Fhost%2F&User-Agent=Demo`
//! - TVBox 风格 `https://host/a.m3u8@User-Agent=Demo Player@Referer=https://host/`
//! - 多行头 `User-Agent: Demo` / `Referer：https://host/`
//!
//! 仅在明确分隔符之后拆请求头；URL 里的 `+`、百分号转义与重复参数原样保留。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeMap;

static HEADER_ALIASES: &[(&str, &str)] = &[
    ("referer", "Referer"),
    ("referrer", "Referer"),
    ("user-agent", "User-Agent"),
    ("ua", "User-Agent"),
    ("origin", "Origin"),
    ("cookie", "Cookie"),
    ("authorization", "Authorization"),
    ("accept", "Accept"),
];

static LINE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^([a-zA-Z][\w-]*)\s*[:：]\s*(.*)$").unwrap());
static INLINE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)@(referer|referrer|user-agent|ua|origin|cookie|authorization|accept)=").unwrap()
});
static START_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^https?://[^/?#\s|@]+").unwrap());
static CONTROL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\x00-\x1f\x7f]").unwrap());
static WHITESPACE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s").unwrap());

fn canonical_header(name: &str) -> Option<&'static str> {
    HEADER_ALIASES
        .iter()
        .find(|(alias, _)| *alias == name.trim().to_ascii_lowercase())
        .map(|(_, canonical)| *canonical)
}

fn put_header(headers: &mut BTreeMap<String, String>, raw_name: &str, value: &str) -> bool {
    let Some(key) = canonical_header(raw_name) else {
        return false;
    };
    let v = value.trim();
    if headers.contains_key(key) || v.is_empty() || CONTROL_RE.is_match(v) {
        return false;
    }
    if key == "Referer" || key == "Origin" {
        let Ok(uri) = reqwest::Url::parse(v) else {
            return false;
        };
        if !matches!(uri.scheme(), "http" | "https")
            || uri.host_str().unwrap_or("").is_empty()
            || !uri.username().is_empty()
            || uri.password().is_some()
            || v.contains(char::is_whitespace)
            || v.contains('\\')
        {
            return false;
        }
    }
    headers.insert(key.to_string(), v.to_string());
    true
}

/// 解码 Kodi 管道后的表单值；与 Dart `Uri.decodeQueryComponent` 同口径（`+` → 空格）。
fn decode_query_component(raw: &str) -> Option<String> {
    let mut out = Vec::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' => {
                if i + 2 >= bytes.len() {
                    return None;
                }
                let hi = (bytes[i + 1] as char).to_digit(16)?;
                let lo = (bytes[i + 2] as char).to_digit(16)?;
                out.push(((hi << 4) | lo) as u8);
                i += 3;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

/// 对齐 `splitPushHeaders`：成功时返回 `(text, headers)`；格式非法返回 `None`；
/// 没有请求头时返回 `(input, {})`。
pub fn split_push_headers(input: &str) -> Option<(String, BTreeMap<String, String>)> {
    let mut headers = BTreeMap::new();
    let lines: Vec<&str> = input.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let first = lines.first().unwrap_or(&"").trim();
    let start = START_RE.find(first)?;
    let mut link = first.to_string();

    let tail_from = pipe_search_start(first, start.end());
    if let Some(rel_pipe) = first[tail_from..].find('|') {
        let pipe = tail_from + rel_pipe;
        link = first[..pipe].to_string();
        for pair in first[pipe + 1..].split(|c| c == '&' || c == '|') {
            let Some(eq) = pair.find('=') else {
                return None;
            };
            if eq == 0 {
                return None;
            }
            let decoded = decode_query_component(&pair[eq + 1..])?;
            if !put_header(&mut headers, &pair[..eq], &decoded) {
                return None;
            }
        }
    } else {
        let tail = &first[tail_from..];
        let matches: Vec<(usize, usize, String)> = INLINE_RE
            .captures_iter(tail)
            .map(|c| {
                let m = c.get(0).unwrap();
                (
                    tail_from + m.start(),
                    tail_from + m.end(),
                    c.get(1).unwrap().as_str().to_string(),
                )
            })
            .collect();
        if !matches.is_empty() {
            link = first[..matches[0].0].to_string();
        }
        for (i, (match_start, value_start, name)) in matches.iter().enumerate() {
            let end = if i + 1 < matches.len() {
                matches[i + 1].0
            } else {
                first.len()
            };
            let value = &first[*value_start..end];
            if !put_header(&mut headers, name, value) || *match_start < tail_from {
                return None;
            }
        }
    }

    let extra: Vec<&str> = lines
        .iter()
        .skip(1)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if headers.is_empty() && !extra.iter().any(|s| LINE_RE.is_match(s)) {
        return Some((input.to_string(), headers));
    }
    for line in extra {
        let Some(caps) = LINE_RE.captures(line) else {
            return None;
        };
        if !put_header(&mut headers, &caps[1], &caps[2]) {
            return None;
        }
    }
    if WHITESPACE_RE.is_match(link.trim()) {
        return None;
    }
    Some((link.trim().to_string(), headers))
}

fn pipe_search_start(first: &str, from: usize) -> usize {
    if from <= first.len() && first.is_char_boundary(from) {
        from
    } else {
        first.len()
    }
}

/// 对齐 `pushedMedia`：已确认的媒体不再走云播 HTML 探测，也不自动附加软件里的网盘账号。
pub fn pushed_media(url: &str, headers: &BTreeMap<String, String>) -> Value {
    let Ok(uri) = reqwest::Url::parse(url) else {
        return json!({ "url": url, "headers": headers, "guest": true, "webMediaKind": "video" });
    };
    let path = uri.path().to_ascii_lowercase();
    let host = uri.host_str().unwrap_or("");
    let local = matches!(host, "localhost" | "127.0.0.1" | "::1" | "[::1]");
    let guest = !local || !headers.is_empty();
    let kind = if path.ends_with(".m3u8") {
        "hls"
    } else if path.ends_with(".mpd") {
        "dash"
    } else {
        "video"
    };
    json!({
        "url": url,
        "headers": headers,
        "guest": guest,
        "webMediaKind": kind,
    })
}

pub fn handle(args: &Value) -> Value {
    match args.get("action").and_then(Value::as_str).unwrap_or("split") {
        "media" => {
            let url = args.get("url").and_then(Value::as_str).unwrap_or("");
            let mut headers = BTreeMap::new();
            if let Some(map) = args.get("headers").and_then(Value::as_object) {
                for (k, v) in map {
                    if let Some(s) = v.as_str() {
                        put_header(&mut headers, k, s);
                    }
                }
            }
            pushed_media(url, &headers)
        }
        _ => {
            let input = args.get("input").and_then(Value::as_str).unwrap_or("");
            match split_push_headers(input) {
                Some((text, headers)) => json!({ "ok": true, "text": text, "headers": headers }),
                None => json!({ "ok": false, "text": input, "headers": {} }),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kodi_pipe_headers_keep_url_signature() {
        let input = "https://cdn.example/a.m3u8?a=1+2&sig=%2Fxyz|Referer=https%3A%2F%2Fsite.example%2F&User-Agent=Demo%20Player";
        let (link, headers) = split_push_headers(input).unwrap();
        assert_eq!(link, "https://cdn.example/a.m3u8?a=1+2&sig=%2Fxyz");
        assert_eq!(headers.get("Referer").map(String::as_str), Some("https://site.example/"));
        assert_eq!(headers.get("User-Agent").map(String::as_str), Some("Demo Player"));
    }

    #[test]
    fn tvbox_inline_headers_allow_spaces() {
        let input = "https://cdn.example/v.mp4@User-Agent=Demo Player@Referer=https://site.example/?a=1";
        let (link, headers) = split_push_headers(input).unwrap();
        assert_eq!(link, "https://cdn.example/v.mp4");
        assert_eq!(headers.get("User-Agent").map(String::as_str), Some("Demo Player"));
        assert_eq!(headers.get("Referer").map(String::as_str), Some("https://site.example/?a=1"));
    }

    #[test]
    fn multiline_headers_and_zh_colon() {
        let input = "https://cdn.example/v.mp4\nUser-Agent: Demo\nReferer：https://site.example/\nAuthorization: Bearer token";
        let (link, headers) = split_push_headers(input).unwrap();
        assert_eq!(link, "https://cdn.example/v.mp4");
        assert_eq!(headers.len(), 3);
        assert_eq!(headers.get("User-Agent").map(String::as_str), Some("Demo"));
        assert_eq!(headers.get("Authorization").map(String::as_str), Some("Bearer token"));
    }

    #[test]
    fn rejects_bad_referer_and_unknown_header() {
        assert!(split_push_headers("https://h/a.m3u8|Referer=javascript:alert(1)").is_none());
        assert!(split_push_headers("https://h/a.m3u8|Referer=https://u:p@h/").is_none());
        assert!(split_push_headers("https://h/a.m3u8|X-Evil=1").is_none());
        assert!(split_push_headers("https://h/a.m3u8|Referer=https://a/&Referer=https://b/").is_none());
    }

    #[test]
    fn plain_link_has_no_headers() {
        let input = "https://cdn.example/a.m3u8?x=1&y=2";
        let (link, headers) = split_push_headers(input).unwrap();
        assert_eq!(link, input);
        assert!(headers.is_empty());
    }

    #[test]
    fn pushed_media_detects_kind_and_guest() {
        let mut headers = BTreeMap::new();
        let r = pushed_media("http://127.0.0.1:9978/a.m3u8", &headers);
        assert_eq!(r["webMediaKind"], "hls");
        assert_eq!(r["guest"], false);
        headers.insert("User-Agent".into(), "Demo".into());
        let r = pushed_media("https://cdn.example/a.mpd", &headers);
        assert_eq!(r["webMediaKind"], "dash");
        assert_eq!(r["guest"], true);
    }
}
