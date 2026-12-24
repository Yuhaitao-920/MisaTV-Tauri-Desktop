//! 随片字幕纯规则（对齐上游 `lib/models/subtitle_sidecar.dart` + `lib/services/subtitle/sidecar.dart`）。
//! 与网络层分离，便于独立单测；地址与鉴权头绝不进入历史或字幕偏好。

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) const LIMIT: usize = 4 * 1024 * 1024;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleSidecar {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    /// 仅进程内使用：加载前复核资源是否仍有效（WebDAV 服务器仍在 / 本地文件仍存在）。
    #[serde(skip)]
    pub allowed: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
}

impl std::fmt::Debug for SubtitleSidecar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubtitleSidecar")
            .field("name", &self.name)
            .field("url", &self.url)
            .field("headers", &self.headers)
            .field("has_allowed", &self.allowed.is_some())
            .finish()
    }
}

impl SubtitleSidecar {
    pub fn new(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self { name: name.into(), url: url.into(), headers: HashMap::new(), allowed: None }
    }

    /// 字幕扩展名（只认 srt/ass/ssa/vtt，忽略查询串）。
    pub fn extension(name: &str) -> Option<&'static str> {
        let path = name.split('?').next().unwrap_or(name).trim().to_ascii_lowercase();
        if path.ends_with(".srt") { Some("srt") }
        else if path.ends_with(".ass") { Some("ass") }
        else if path.ends_with(".ssa") { Some("ssa") }
        else if path.ends_with(".vtt") { Some("vtt") }
        else { None }
    }

    /// 同目录精确匹配片名、语言后缀与格式；拒绝 E010 / 电影 2 / 下一集的字幕。
    pub fn matches(video: &str, name: &str) -> bool {
        let Some(ext) = Self::extension(name) else { return false; };
        let video_stem = video.rsplit('/').next().unwrap_or(video)
            .rsplit('\\').next().unwrap_or(video)
            .split('?').next().unwrap_or(video);
        let stem = video_stem.rsplit_once('.').map(|(s, _)| s).unwrap_or(video_stem).to_ascii_lowercase();
        let sub_stem = name.trim().to_ascii_lowercase();
        let sub_stem = &sub_stem[..sub_stem.len() - ext.len() - 1];
        if stem.is_empty() || !sub_stem.starts_with(&stem) { return false; }
        let suffix = &sub_stem[stem.len()..];
        if suffix.is_empty() { return true; }
        static SUFFIX: Lazy<Regex> = Lazy::new(|| Regex::new(
            r"(?i)^[. _\-\[(【]+(?:zh|zho|chs|cht|chi|hans|hant|cn|t[wc]|en|eng|ja|jpn|ko|kor|fra?|de|es|ru|简|繁|簡|中|英|日|双语|雙語|forced|default|sdh|cc|字幕)(?:[^\d/]*)$"
        ).expect("sidecar suffix regex"));
        SUFFIX.is_match(suffix)
    }

    /// 简体优先，其次繁体 / 中文 / 中英，最后其他语言。
    pub fn rank(name: &str) -> u8 {
        static SIMPLIFIED: Lazy<Regex> = Lazy::new(|| Regex::new(
            r"(?i)简|簡|chs|hans|zh[-_.]?cn"
        ).expect("simplified regex"));
        static TRADITIONAL: Lazy<Regex> = Lazy::new(|| Regex::new(
            r"(?i)繁|中文|中英|cht|hant|zh|chi"
        ).expect("traditional regex"));
        if SIMPLIFIED.is_match(name) { 0 }
        else if TRADITIONAL.is_match(name) { 1 }
        else { 2 }
    }

    pub fn sort_tracks(tracks: &mut [SubtitleSidecar]) {
        tracks.sort_by(|a, b| Self::rank(&a.name).cmp(&Self::rank(&b.name)).then(a.name.cmp(&b.name)));
    }
}

fn valid_http_url(raw: &str) -> Option<url::Url> {
    let u = url::Url::parse(raw.trim()).ok()?;
    if !matches!(u.scheme(), "http" | "https") || u.host_str().unwrap_or("").is_empty() || !u.username().is_empty() {
        return None;
    }
    Some(u)
}

/// 蜘蛛 `subs` / `subt` / `subtitles` / `subtitle` 字段归一化（对齐 `SubtitleSidecar.fromSpider`）。
pub fn from_spider(map: &Value) -> Vec<SubtitleSidecar> {
    let Some(obj) = map.as_object() else { return Vec::new(); };
    let raw = obj.get("subs")
        .or_else(|| obj.get("subt"))
        .or_else(|| obj.get("subtitles"))
        .or_else(|| obj.get("subtitle"));
    let Some(raw) = raw else { return Vec::new(); };
    let items: Vec<&Value> = match raw {
        Value::Array(list) => list.iter().take(48).collect(),
        other => vec![other],
    };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for item in items {
        let (address, label, fmt) = match item {
            Value::String(s) => (s.as_str(), "", ""),
            Value::Object(o) => (
                o.get("url").and_then(Value::as_str).unwrap_or(""),
                o.get("name").or_else(|| o.get("lang")).and_then(Value::as_str).unwrap_or(""),
                o.get("format").and_then(Value::as_str).unwrap_or(""),
            ),
            _ => continue,
        };
        let Some(u) = valid_http_url(address) else { continue; };
        let file = u.path_segments().and_then(|mut s| s.next_back()).unwrap_or("").to_string();
        let ext = SubtitleSidecar::extension(&file)
            .or_else(|| SubtitleSidecar::extension(&format!(".{fmt}")))
            .unwrap_or("srt");
        let label = label.trim();
        let mut name = if !label.is_empty() && !label.contains("://") {
            label.to_string()
        } else {
            file.clone()
        };
        if name.is_empty() { name = "字幕".into(); }
        if SubtitleSidecar::extension(&name).is_none() {
            name = format!("{name}.{ext}");
        }
        let key = u.to_string();
        if seen.insert(key.clone()) {
            out.push(SubtitleSidecar { name, url: key, headers: HashMap::new(), allowed: None });
        }
    }
    out
}

/// 校验字幕含真实时间轴（SRT/VTT/SSA/ASS），拒绝 HTML 登录页或摘要文本。
pub fn has_timeline(text: &str) -> bool {
    static SRT: Lazy<Regex> = Lazy::new(|| Regex::new(
        r"\d{1,2}:\d{2}(?:[.,]\d+)?\s*-->"
    ).expect("srt timeline regex"));
    static ASS: Lazy<Regex> = Lazy::new(|| Regex::new(
        r"(?im)^\s*Dialogue\s*:"
    ).expect("ass timeline regex"));
    SRT.is_match(text) || ASS.is_match(text)
}

/// 去掉 UTF-8 BOM、统一 CRLF；丢弃明显 HTML 错误页（与 subtitle.rs 同口径）。
fn clean_subtitle_text(text: &str) -> String {
    let t = text.trim_start_matches('\u{feff}');
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("<!doctype") || lower.starts_with("<html") {
        return String::new();
    }
    t.replace("\r\n", "\n").replace('\r', "\n")
}

/// 与 Dart `Uri.encodeComponent` 同口径：保留 A-Za-z0-9-_.!~*'()，其余按 UTF-8 百分号编码。
fn enc_path(s: &str) -> String {
    let mut out = String::new();
    for b in s.trim().as_bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
        {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub(crate) fn decode_subtitle_bytes(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0x1f, 0x8b]) {
        use std::io::Read;
        let mut dec = flate2::read::GzDecoder::new(bytes);
        let mut buf = Vec::new();
        if dec.read_to_end(&mut buf).is_ok() {
            return decode_subtitle_bytes(&buf);
        }
    }
    let (cow, _, _) = encoding_rs::UTF_8.decode(bytes);
    let utf8 = cow.into_owned();
    if utf8.contains('\u{fffd}') {
        let (gbk, _, _) = encoding_rs::GBK.decode(bytes);
        return clean_subtitle_text(&gbk);
    }
    clean_subtitle_text(&utf8)
}

pub(crate) fn safe_file_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ' | '·') {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    let out = out.trim_matches(|c: char| c == '_' || c == '.' || c == ' ');
    if out.is_empty() { "sidecar.srt".into() } else { out.to_string() }
}

/// 本地目录同名字幕（对齐 `localSidecars`）。
pub fn local_sidecars(video_path: &Path, allowed: Option<Arc<dyn Fn() -> bool + Send + Sync>>) -> Vec<SubtitleSidecar> {
    if allowed.as_ref().is_some_and(|f| !f()) { return Vec::new(); }
    let Some(parent) = video_path.parent() else { return Vec::new(); };
    let video_name = video_path.file_name().and_then(|x| x.to_str()).unwrap_or("");
    let Ok(entries) = std::fs::read_dir(parent) else { return Vec::new(); };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else { continue; };
        if !ft.is_file() { continue; }
        let name = entry.file_name().to_string_lossy().into_owned();
        if SubtitleSidecar::matches(video_name, &name) {
            let mut s = SubtitleSidecar::new(name.clone(), entry.path().to_string_lossy().into_owned());
            s.allowed = allowed.clone();
            out.push(s);
        }
    }
    SubtitleSidecar::sort_tracks(&mut out);
    out
}

/// WebDAV 同目录匹配（对齐 `DavService.subtitlesFor`）：沿用该服务器的 Authorization，
/// 资源移除或服务器变更时 `allowed` 返回 false。
pub fn webdav_sidecars(
    base_url: &str,
    auth: &str,
    video_path: &str,
    video_name: &str,
    entries: &[crate::services::webdav::WebDavEntry],
    allowed: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
) -> Vec<SubtitleSidecar> {
    let Ok(base) = url::Url::parse(base_url.trim()) else { return Vec::new(); };
    let base_prefix = base.path().trim_end_matches('/');
    let folder = &video_path[..video_path.rfind('/').map(|i| i + 1).unwrap_or(0)];
    let mut out = Vec::new();
    for e in entries {
        let full = super::webdav::entry_path(e);
        let path = full.strip_prefix(base_prefix).unwrap_or(&full);
        let name = super::webdav::entry_name(e);
        if e.is_dir || path.split('/').any(|s| s == "..") { continue; }
        let parent = &path[..path.rfind('/').map(|i| i + 1).unwrap_or(0)];
        if parent != folder || !SubtitleSidecar::matches(video_name, &name) { continue; }
        let mut u = base.clone();
        let joined = format!("{}{}", base_prefix, path);
        u.set_path(&joined);
        let mut s = SubtitleSidecar::new(name, u.to_string());
        if !auth.is_empty() { s.headers.insert("Authorization".into(), auth.into()); }
        s.allowed = allowed.clone();
        out.push(s);
    }
    SubtitleSidecar::sort_tracks(&mut out);
    out
}

/// Emby / Jellyfin 外挂字幕流（对齐 `media_server_service.dart` 的 MediaStreams）。
pub fn media_server_sidecars(
    base: &str,
    item_id: &str,
    source: &Value,
    auth: &str,
) -> Vec<SubtitleSidecar> {
    let Some(streams) = source.get("MediaStreams").and_then(Value::as_array) else {
        return Vec::new();
    };
    let source_id = source.get("Id").and_then(Value::as_str).unwrap_or("").trim();
    if source_id.is_empty() || source_id == "." || source_id == ".." { return Vec::new(); }
    let mut out = Vec::new();
    for stream in streams {
        if stream.get("Type").and_then(Value::as_str) != Some("Subtitle") { continue; }
        if stream.get("IsExternal").and_then(Value::as_bool) != Some(true) { continue; }
        if stream.get("IsTextSubtitleStream").and_then(Value::as_bool) == Some(false) { continue; }
        let Some(index) = stream.get("Index").and_then(Value::as_i64) else { continue; };
        if index < 0 { continue; }
        let label = stream.get("DisplayTitle").or_else(|| stream.get("Language"))
            .and_then(Value::as_str).unwrap_or("字幕");
        let url = format!(
            "{}/Videos/{}/{}/Subtitles/{}/Stream.srt",
            base.trim_end_matches('/'),
            enc_path(item_id),
            enc_path(source_id),
            index
        );
        let mut s = SubtitleSidecar::new(format!("{label} · {index}.srt"), url);
        if !auth.is_empty() { s.headers.insert("Authorization".into(), auth.into()); }
        out.push(s);
    }
    SubtitleSidecar::sort_tracks(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_same_episode_and_language_only() {
        let video = "剧集.E01.mkv";
        for name in ["剧集.E01.srt", "剧集.E01.zh-CN.ASS", "剧集.E01.繁體.ssa", "剧集.E01.en.vtt"] {
            assert!(SubtitleSidecar::matches(video, name), "{name} should match");
        }
        for name in ["剧集.E010.srt", "剧集.E01 2.srt", "剧集.E02.srt", "剧集.E01.txt", "剧集.E01.srt.mp4"] {
            assert!(!SubtitleSidecar::matches(video, name), "{name} should be rejected");
        }
    }

    #[test]
    fn rank_prefers_simplified_chinese() {
        let mut list = vec![
            SubtitleSidecar::new("a.en.srt", "https://e.org/en.srt"),
            SubtitleSidecar::new("a.繁.srt", "https://e.org/tw.srt"),
            SubtitleSidecar::new("a.chs.srt", "https://e.org/cn.srt"),
        ];
        SubtitleSidecar::sort_tracks(&mut list);
        assert_eq!(list[0].name, "a.chs.srt");
        assert_eq!(list[1].name, "a.繁.srt");
        assert_eq!(list[2].name, "a.en.srt");
    }

    #[test]
    fn spider_sidecars_reject_local_and_cross_quality() {
        let payload = serde_json::json!({
            "url": ["高清", "https://example.org/1.mp4", "标清", "https://example.org/2.mp4"],
            "subs": [
                {"name": "中文", "url": "https://example.org/1.ass?private=1"},
                {"url": "file:///private.srt"},
                {"url": "https://example.org/2.srt"}
            ]
        });
        let list = from_spider(&payload);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "中文.ass");
        assert_eq!(list[1].name, "2.srt");
    }

    #[test]
    fn timeline_validation_rejects_login_page_and_prose() {
        assert!(has_timeline("1\n00:00:01,000 --> 00:00:02,000\n测试字幕\n"));
        assert!(has_timeline("[Events]\nDialogue: 0,0:00:00.00,0:00:01.00,Default,,0,0,0,,Hi"));
        assert!(!has_timeline("<html>登录</html>"));
        assert!(!has_timeline("这是一段剧情简介"));
    }

    #[test]
    fn local_sidecars_and_webdav_exclude_other_folders() {
        let dir = std::env::temp_dir().join(format!("misa-sidecar-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let video = dir.join("剧集.E01.mkv");
        let _ = std::fs::write(&video, b"x");
        let _ = std::fs::write(dir.join("剧集.E01.srt"), b"1\n00:00:01,000 --> 00:00:02,000\nHi\n");
        let _ = std::fs::write(dir.join("剧集.E010.srt"), b"x");
        let found = local_sidecars(&video, None);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "剧集.E01.srt");
        let _ = std::fs::remove_dir_all(&dir);

        let entries = vec![
            crate::services::webdav::WebDavEntry {
                name: String::new(),
                href: "/dav/%E5%89%A7/01.zh.srt".into(),
                size: 10,
                modified: String::new(),
                is_dir: false,
                path: String::new(),
                url: String::new(),
            },
            crate::services::webdav::WebDavEntry {
                name: String::new(),
                href: "/dav/%E5%85%B6%E4%BB%96/01.zh.srt".into(),
                size: 10,
                modified: String::new(),
                is_dir: false,
                path: String::new(),
                url: String::new(),
            },
        ];
        let tracks = webdav_sidecars(
            "https://dav.example.org/dav/", "Basic abc", "/剧/01.mkv", "01.mkv", &entries, None,
        );
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].headers.get("Authorization").map(String::as_str), Some("Basic abc"));
    }

    #[test]
    fn media_server_external_streams_only() {
        let src = serde_json::json!({
            "Id": "src-1",
            "MediaStreams": [
                {"Type": "Subtitle", "Index": 0, "IsExternal": false},
                {"Type": "Subtitle", "Index": 1, "IsExternal": true, "Language": "zh"},
                {"Type": "Subtitle", "Index": 2, "IsExternal": true, "IsTextSubtitleStream": false},
                {"Type": "Audio", "Index": 3, "IsExternal": true}
            ]
        });
        let tracks = media_server_sidecars("https://emby.example.org", "item16", &src, "Token=1");
        assert_eq!(tracks.len(), 1);
        assert!(tracks[0].url.ends_with("/Videos/item16/src-1/Subtitles/1/Stream.srt"));
        assert_eq!(tracks[0].headers.get("Authorization").map(String::as_str), Some("Token=1"));
    }
}
