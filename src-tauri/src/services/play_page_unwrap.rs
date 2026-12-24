//! 播放地址图片拦截与云播 HTML 解包（对齐上游 `services/play_page_unwrap.dart`）。
//!
//! - 海报/截图 URL 直接拦下，不让播放器黑屏或原生解码崩溃；
//! - 只有疑似 `/play/`、`/share/`、`/player/`、`/vodplay/` 或无扩展名路径才抓 HTML；
//! - 网盘 CDN 直链按「域名后缀 + 主机前缀」识别，裸域与子域都命中，避免白等 10s 超时；
//! - 夸克/UC/百度 CDN 另参与「跨度限速自动换路」判定，115/阿里/天翼不参与。

use serde_json::{json, Value};

const IMAGE_SUFFIXES: &[&str] = &[
    ".jpg", ".jpeg", ".png", ".webp", ".gif", ".bmp", ".avif", ".svg", ".ico", ".image",
];
const MEDIA_SUFFIXES: &[&str] = &[
    ".m3u8", ".mp4", ".flv", ".mkv", ".ts", ".mpd", ".mov", ".avi", ".webm", ".m4a", ".mp3",
];
const DRIVE_CDN_SUFFIXES: &[&str] = &[
    "quark.cn",
    "uc.cn",
    "baidu.com",
    "pan.baidu.com",
    "115.com",
    "bilibili.com",
    "xunlei.com",
    "alipan.com",
    "aliyundrive.com",
    "189.cn",
    "cloud.189.cn",
];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn split_url(raw: &str) -> (String, String, String) {
    let t = raw.trim();
    let after = match t.split_once("://") {
        Some((scheme, rest)) => (scheme.to_lowercase(), rest.to_string()),
        None => (String::new(), String::new()),
    };
    if after.0.is_empty() {
        return (String::new(), String::new(), String::new());
    }
    let (authority, path_query) = after
        .1
        .split_once('/')
        .map(|(a, p)| (a, format!("/{p}")))
        .unwrap_or((after.1.as_str(), String::new()));
    let (path, query) = path_query
        .split_once('?')
        .map(|(p, q)| (p.to_string(), format!("?{q}")))
        .unwrap_or((path_query, String::new()));
    let host = authority
        .split('@')
        .last()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_lowercase();
    (after.0, host, path.to_lowercase() + query.as_str())
}

pub fn looks_like_image_media_url(raw: &str) -> bool {
    let (_, _, path) = split_url(raw);
    let path = path.split('?').next().unwrap_or("").split('#').next().unwrap_or("");
    !path.is_empty() && IMAGE_SUFFIXES.iter().any(|ext| path.ends_with(ext))
}

pub fn is_drive_cdn_host(host: &str) -> bool {
    let h = host.trim().to_lowercase();
    DRIVE_CDN_SUFFIXES
        .iter()
        .any(|suf| h == *suf || h.ends_with(&format!(".{suf}")))
}

pub fn is_drive_cdn_url(raw: &str) -> bool {
    let (_, host, _) = split_url(raw);
    !host.is_empty() && is_drive_cdn_host(&host)
}

pub fn is_range_throttled_drive_cdn(raw: &str) -> bool {
    let (_, host, _) = split_url(raw);
    host.contains("drive.quark.cn")
        || host.contains("drive.uc.cn")
        || host.contains("pcs.baidu.com")
}

pub fn needs_unwrap(raw: &str) -> bool {
    let (scheme, host, path_lower) = split_url(raw);
    if scheme != "http" && scheme != "https" {
        return false;
    }
    if host == "127.0.0.1" || host == "localhost" || host == "::1" {
        return false;
    }
    if is_drive_cdn_host(&host) {
        return false;
    }
    let path = path_lower.split('?').next().unwrap_or("");
    if MEDIA_SUFFIXES.iter().any(|ext| path.ends_with(ext)) {
        return false;
    }
    if path.contains("/play/")
        || path.contains("/share/")
        || path.contains("/player/")
        || path.contains("/vodplay/")
    {
        return true;
    }
    !path.contains('.')
}

/// 从 HTML 播放/分享页里抽 m3u8/mpd 直链；HTML 实体 `&amp;` 先还原，忽略 JS 模板占位符。
pub fn extract_media_from_html(html: &str) -> Vec<String> {
    let mut out = Vec::new();
    let decoded = html.replace("&amp;", "&").replace("\\/", "/");
    let mut rest = decoded.as_str();
    while let Some(pos) = rest.find("http") {
        let tail = &rest[pos..];
        let end = tail
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '\\'))
            .unwrap_or(tail.len());
        let cand = tail[..end].trim_end_matches(|c: char| matches!(c, ',' | ';' | ')' | '}'));
        let lower = cand.to_lowercase();
        if (lower.contains(".m3u8") || lower.contains(".mpd"))
            && !lower.contains("{")
            && !lower.contains("}")
            && !out.iter().any(|x: &String| x == cand)
        {
            out.push(cand.to_string());
        }
        rest = &tail[end.max(1)..];
    }
    out
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let raw = s(q, "url");
    match action {
        "looksLikeImageMediaUrl" => json!({ "image": looks_like_image_media_url(raw) }),
        "needsUnwrap" => json!({ "needsUnwrap": needs_unwrap(raw) }),
        "isDriveCdnUrl" => json!({ "isDriveCdn": is_drive_cdn_url(raw) }),
        "isRangeThrottledDriveCdn" => {
            json!({ "rangeThrottled": is_range_throttled_drive_cdn(raw) })
        }
        "extractMediaFromHtml" => {
            let urls = extract_media_from_html(s(q, "html"));
            json!({ "urls": urls, "first": urls.first().cloned().unwrap_or_default() })
        }
        _ => json!({ "error": "unknown play_page_unwrap action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn image_url_blocked_and_media_direct_passes() {
        assert!(looks_like_image_media_url("https://img.example.com/poster.jpg?x=1"));
        assert!(!looks_like_image_media_url("https://cdn.example.com/v.m3u8"));
        assert!(!needs_unwrap("https://cdn.example.com/v.m3u8?token=1"));
        assert!(needs_unwrap("https://yun.example.com/play/abc123"));
        assert!(!needs_unwrap("http://127.0.0.1:9978/proxy?url=x"));
    }

    #[test]
    fn drive_cdn_bare_and_subdomain_bypass_unwrap() {
        assert!(is_drive_cdn_url("https://drive.uc.cn/abc/def"));
        assert!(is_drive_cdn_url("https://dl-pc-sz.drive.uc.cn/abc/def"));
        assert!(!needs_unwrap("https://dl-pc-zb.drive.quark.cn/a1b2c3d4"));
        assert!(is_range_throttled_drive_cdn("https://drive.quark.cn/a"));
        assert!(!is_range_throttled_drive_cdn("https://webapi.115.com/a"));
    }

    #[test]
    fn html_m3u8_extraction() {
        let html = r#"<script>var u="https://h.test/live/index.m3u8?a=1&amp;b=2";</script>"#;
        let r = handle(&json!({"action": "extractMediaFromHtml", "html": html}));
        assert_eq!(r["urls"].as_array().unwrap().len(), 1);
        assert!(r["first"].as_str().unwrap().contains("b=2"));
    }
}
