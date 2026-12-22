//! 网页嗅探媒体类型判定，对齐上游 yagami-hue/MisaTV
//! `lib/services/parse/web_media_candidate.dart`。
//!
//! 只根据路径、实际响应 Content-Type 或已加载的 <video> 判断；不把解析页参数里
//! 内嵌的目标地址、blob/data/file 临时地址或单个 HLS/DASH 分片交给播放器。
//! 纯函数、不依赖网络或状态，可独立单测（仅用 std）。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebMediaKind {
    Video,
    Hls,
    Dash,
}

impl WebMediaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            WebMediaKind::Video => "video",
            WebMediaKind::Hls => "hls",
            WebMediaKind::Dash => "dash",
        }
    }
}

fn is_error_video_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("error.mp4") || lower.contains("/mizhicdn/video/error")
}

/// 垃圾资源（广告/海报/统计脚本）判定：对齐上游 isJunkWebResource。
pub fn is_junk_web_resource(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    const JUNK: &[&str] = &[
        "adposter", "advert", "adserver", "/ads/", "/ad_", "banner", "poster",
        "placeholder", "loading", "logo", "sprite", "thumb", "hm.js",
        "google-analytics", "googletagmanager", "doubleclick",
    ];
    JUNK.iter().any(|j| lower.contains(j))
}

/// 单个分片/初始化段/字幕/密钥：不能作为独立播放目标。
fn is_media_fragment(path_lower: &str) -> bool {
    const EXTS: &[&str] = &[".ts", ".m4s", ".mp2t", ".m4a", ".aac", ".key", ".vtt", ".srt"];
    if EXTS.iter().any(|e| path_lower.ends_with(e)) {
        return true;
    }
    let base = path_lower.rsplit('/').next().unwrap_or(path_lower);
    for prefix in ["init", "seg", "segment", "chunk", "frag", "fragment"] {
        if let Some(rest) = base.strip_prefix(prefix) {
            if let Some(stem) = rest.strip_suffix(".mp4") {
                if stem.chars().all(|c| c == '-' || c == '_' || c == '.' || c.is_ascii_digit()) {
                    return true;
                }
            }
        }
    }
    false
}

fn is_playlist_mime(t: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "application/vnd.apple.", "audio/vnd.apple.", "video/vnd.apple.",
        "application/x-", "audio/x-", "video/x-",
        "application/", "audio/", "video/",
    ];
    PREFIXES
        .iter()
        .any(|p| t.strip_prefix(p) == Some("mpegurl"))
}

fn is_video_mime(t: &str) -> bool {
    matches!(t, "video/mp4" | "video/webm" | "video/x-flv" | "video/quicktime" | "video/x-matroska")
}

fn is_video_file(path_lower: &str) -> bool {
    const EXTS: &[&str] = &[".mp4", ".m4v", ".flv", ".mov", ".webm", ".mkv"];
    EXTS.iter().any(|e| path_lower.ends_with(e))
}

/// 拆分 http(s) URL，返回 (authority 小写, path 小写, 是否带 userinfo)。
/// 只取 path（丢弃 query/fragment），避免参数里内嵌的文件名被误判。
fn http_parts(url: &str) -> Option<(String, String, bool)> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))?;
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() {
        return None;
    }
    let path_segment = if authority_end < rest.len() {
        &rest[authority_end..]
    } else {
        ""
    };
    let path = path_segment.split(['?', '#']).next().unwrap_or("");
    Some((authority.to_ascii_lowercase(), path.to_ascii_lowercase(), authority.contains('@')))
}

/// 判定嗅探到的地址属于哪类媒体；无法确认（或应当拒绝）时返回 None。
pub fn classify_web_media(url: &str, mime: &str, loaded_video: bool) -> Option<WebMediaKind> {
    let (host, path, has_userinfo) = http_parts(url)?;
    if has_userinfo {
        return None;
    }
    if is_junk_web_resource(&format!("{}{}", host, path)) || is_error_video_url(url) {
        return None;
    }
    let t = mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();

    // 分片、视频分片 MIME、HTML/JSON/图片一律不是可播目标。
    if is_media_fragment(&path)
        || t == "video/mp2t"
        || t == "video/iso.segment"
        || t == "text/html"
        || t == "application/json"
        || t.starts_with("image/")
    {
        return None;
    }
    if is_playlist_mime(&t) || path.ends_with(".m3u8") {
        return Some(WebMediaKind::Hls);
    }
    if t == "application/dash+xml" || path.ends_with(".mpd") {
        return Some(WebMediaKind::Dash);
    }
    if loaded_video || is_video_mime(&t) || is_video_file(&path) {
        return Some(WebMediaKind::Video);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const STREAM: &str = "https://cdn.test/play/42?token=abc%2B123&poster=1";

    #[test]
    fn extensionless_uses_mime_or_loaded_video() {
        assert_eq!(classify_web_media(STREAM, "", false), None);
        assert_eq!(classify_web_media(STREAM, "application/dash+xml", false), Some(WebMediaKind::Dash));
        for t in [
            "application/vnd.apple.mpegurl; charset=UTF-8",
            "Application/X-MPEGURL",
            "audio/mpegurl",
        ] {
            assert_eq!(classify_web_media(STREAM, t, false), Some(WebMediaKind::Hls), "{}", t);
        }
        assert_eq!(classify_web_media(STREAM, "video/mp4", false), Some(WebMediaKind::Video));
        assert_eq!(classify_web_media(STREAM, "", true), Some(WebMediaKind::Video));
    }

    #[test]
    fn keeps_signed_media_ignores_query_embedded_filename() {
        assert_eq!(classify_web_media("https://cdn.test/a.M3U8?sig=poster#t=3", "", false), Some(WebMediaKind::Hls));
        for ext in ["mp4", "flv", "webm", "mov", "mkv", "m4v"] {
            let url = format!("https://cdn.test/a.{}?sig=1", ext);
            assert_eq!(classify_web_media(&url, "", false), Some(WebMediaKind::Video), "{}", ext);
        }
        // 参数里内嵌文件名不算媒体；.mp4.js 也不是媒体。
        assert_eq!(classify_web_media("https://site.test/jx?url=https://cdn.test/a.m3u8", "", false), None);
        assert_eq!(classify_web_media("https://site.test/x.mp4.js", "", false), None);
    }

    #[test]
    fn rejects_placeholder_ad_error_fragment_and_non_http() {
        for path in [
            "ads/intro.mp4", "adposter.mp4", "error.mp4", "loading.mp4",
            "a.ts", "a.m4s", "init.mp4", "segment-013.mp4", "1.m4a", "sub.vtt",
        ] {
            let url = format!("https://cdn.test/{}?sign=1", path);
            assert_eq!(classify_web_media(&url, "video/mp4", false), None, "{}", path);
        }
        for url in [
            "blob:https://site.test/movie.mp4",
            "data:video/mp4;base64,abc",
            "file:///clip.mp4",
            "/relative.mp4",
            "https:///clip.mp4",
            "http://u:p@cdn.test/a.mp4",
        ] {
            assert_eq!(classify_web_media(url, "", true), None, "{}", url);
        }
        for t in ["text/html", "application/json", "image/png", "video/mp2t"] {
            assert_eq!(classify_web_media("https://cdn.test/a.m3u8", t, false), None, "{}", t);
        }
    }
}
