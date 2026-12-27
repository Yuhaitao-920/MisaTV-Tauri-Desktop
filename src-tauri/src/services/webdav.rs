//! WebDAV 只读直连（对齐上游 `models/dav.dart` + `services/webdav/dav.dart` + `dav_service.dart`）。
//!
//! - 与旧版 Win-Box 同口径：PROPFIND 列目录 + GET 取流，不做上传/转存。
//! - 路径逐段 percent-encode；按 XML localName 兼容 `d:` / `D:` / `dav:` 前缀。
//! - 优先取 `propstat` 中状态 200 的 `prop`；剥离基址路径，让 UI 与再次请求都用基址相对路径。
//! - 同时保留同步用的 `get_text` / `put_text` / `list` 接口。

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const PROPFIND_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:"><d:prop><d:displayname/><d:getcontentlength/><d:getlastmodified/><d:resourcetype/><d:getcontenttype/></d:prop></d:propfind>"#;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavEntry {
    pub name: String,
    pub href: String,
    pub is_dir: bool,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub modified: String,
    /// 基址相对路径（URL 解码后，以 `/` 开头）。
    #[serde(default)]
    pub path: String,
    /// 绝对直链（播放时包成 `/play?url=…&dav=id` 中继）。
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavBrowseResult {
    pub path: String,
    pub entries: Vec<WebDavEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavConfig {
    pub url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    /// 服务器 id（用于中继注入 Basic 认证；同步配置可省略）。
    #[serde(default)]
    pub id: String,
}

/// 归一服务器基址：去空白与尾斜杠。
pub fn normalize_dav_base(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

/// 逐段 percent-encode（Dart `Uri.encodeComponent` 口径：unreserved + `!~*'()` 不编码）。
pub fn percent_encode_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.trim().as_bytes() {
        let safe = b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'~' | b'!' | b'*' | b'\'' | b'(' | b')');
        if safe {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(a), Some(b)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(a * 16 + b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// 基址 + 服务器路径 → 可请求的绝对 URL（逐段编码，中文/空格文件名安全）。
pub fn dav_join(base: &str, path: &str) -> String {
    let b = normalize_dav_base(base);
    let segments: Vec<String> = path
        .trim()
        .split('/')
        .map(|s| percent_encode_segment(s))
        .filter(|s| !s.is_empty())
        .collect();
    if segments.is_empty() {
        b
    } else {
        format!("{}/{}", b, segments.join("/"))
    }
}

/// Basic 认证头值（无用户名则空串）。
pub fn dav_basic_auth(username: &str, password: &str) -> String {
    let u = username.trim();
    if u.is_empty() {
        return String::new();
    }
    let raw = format!("{u}:{password}");
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(raw.as_bytes())
    )
}

/// 对齐 `lib/services/webdav/dav_service.dart::DavService.authHeader`：
/// 服务器不存在返回空串，否则由用户名/密码生成 Basic 头。
pub fn dav_auth_header(server: Option<&Value>) -> String {
    let Some(s) = server else { return String::new() };
    dav_basic_auth(
        s.get("username").and_then(Value::as_str).unwrap_or(""),
        s.get("password").and_then(Value::as_str).unwrap_or(""),
    )
}

/// 服务器基址自带的路径（如 `/dav`；无则空串）。
pub fn dav_base_path(base: &str) -> String {
    let b = normalize_dav_base(base);
    let path = match b.find("://") {
        Some(idx) => {
            let rest = &b[idx + 3..];
            match rest.find('/') {
                Some(p) => &rest[p..],
                None => return String::new(),
            }
        }
        None => return String::new(),
    };
    let trimmed = path.trim_end_matches('/');
    if trimmed == "/" || trimmed.is_empty() {
        String::new()
    } else {
        trimmed.to_string()
    }
}

/// 从服务器绝对路径剥离基址路径（`/dav/movie/a.mp4` → `/movie/a.mp4`）。
pub fn strip_dav_base(path: &str, base_path: &str) -> String {
    if base_path.is_empty() {
        return path.to_string();
    }
    if path == base_path {
        return "/".to_string();
    }
    if let Some(rest) = path.strip_prefix(&format!("{base_path}/")) {
        return format!("/{rest}");
    }
    path.to_string()
}

/// href → 服务器上的解码路径（相对基址，含前导 `/`）；解析失败返回空串。
pub fn href_to_path(href: &str, base: &str) -> String {
    let b = normalize_dav_base(base);
    let base_path = dav_base_path(&b);
    let h = href.trim();
    let raw_path = if h.to_ascii_lowercase().starts_with("http://")
        || h.to_ascii_lowercase().starts_with("https://")
    {
        let without_scheme = h.split_once("://").map(|(_, r)| r).unwrap_or(h);
        match without_scheme.find('/') {
            Some(idx) => &without_scheme[idx..],
            None => "/",
        }
    } else if h.starts_with('/') {
        h
    } else if !base_path.is_empty() {
        // 部分 NAS 返回不带前导斜杠的相对 href。
        return format!("/{}", percent_decode(h));
    } else {
        return format!("/{}", percent_decode(h));
    };
    let no_query = raw_path.split('?').next().unwrap_or(raw_path);
    let no_frag = no_query.split('#').next().unwrap_or(no_query);
    let decoded = percent_decode(no_frag);
    let with_slash = if decoded.starts_with('/') {
        decoded
    } else {
        format!("/{decoded}")
    };
    strip_dav_base(&with_slash, &base_path)
}

/// 把 WebDAV 直链包成「经本地 `/play` 中继并注入 Authorization」的形式。
pub fn wrap_dav_play_url(relay_base: &str, url: &str, server_id: &str) -> String {
    let base = normalize_dav_base(relay_base);
    if base.is_empty() || server_id.trim().is_empty() {
        return url.to_string();
    }
    format!(
        "{}/?url={}&dav={}",
        base,
        percent_encode_segment(url),
        percent_encode_segment(server_id.trim())
    )
}

/// 该文件名是否适合内置播放器直接播（mkv/avi 交外部播放器）。
pub fn is_dav_inline_playable(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    [".mp4", ".m4v", ".webm", ".ts", ".m3u8", ".flv"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

/// 该文件名是否像视频（列表图标 / 排序提示用）。
pub fn looks_video(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    [
        ".mp4", ".m4v", ".mkv", ".avi", ".mov", ".webm", ".ts", ".m2ts", ".flv", ".rmvb", ".wmv",
        ".mpg", ".mpeg", ".m3u8",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
}

/// 上级目录（`/a/b` → `/a`；`/a` 与 `/` → `/`）。
pub fn dav_parent_path(path: &str) -> String {
    let s = if path.trim().is_empty() {
        "/"
    } else {
        path.trim().trim_end_matches('/')
    };
    if s.is_empty() {
        return "/".to_string();
    }
    match s.rfind('/') {
        Some(i) if i > 0 => s[..i].to_string(),
        _ => "/".to_string(),
    }
}

/// 文件大小上屏（`1.2 GB` / `340 MB`）。
pub fn dav_size_label(size: i64) -> String {
    if size <= 0 {
        return String::new();
    }
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = size as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let text = if value >= 100.0 || unit == 0 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.1}")
    };
    format!("{} {}", text, UNITS[unit])
}

/// 条目的远端路径与文件名（兼容旧同步调用）。
pub fn entry_path(entry: &WebDavEntry) -> String {
    if !entry.path.is_empty() {
        return entry.path.clone();
    }
    let raw = entry.href.trim();
    let decoded = raw.split('/').map(percent_decode).collect::<Vec<_>>().join("/");
    if decoded.starts_with('/') {
        decoded
    } else {
        format!("/{decoded}")
    }
}

pub fn entry_name(entry: &WebDavEntry) -> String {
    let name = entry.name.trim();
    if !name.is_empty() && !name.contains('/') {
        return percent_decode(name);
    }
    entry_path(entry)
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string()
}

/// 归一化远端路径：补前导 `/`、去尾部 `/`（对齐上游 SyncSettings.normalizeRemotePath）。
pub fn normalize_remote_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return "/MisaTV/sync.json".into();
    }
    let with_slash = if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        format!("/{trimmed}")
    };
    with_slash.trim_end_matches('/').to_string()
}

fn client() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(30))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())
}

fn abs_url(config: &WebDavConfig, path: &str) -> String {
    dav_join(&config.url, &normalize_remote_path(path))
}

/// WebDAV GET 读取文本文件；404 返回 Ok(None)（对齐上游 DavService.getText）。
pub async fn get_text(config: &WebDavConfig, path: &str) -> Result<Option<String>, String> {
    let url = abs_url(config, path);
    let mut req = client()?.get(&url);
    if !config.username.is_empty() {
        req = req.basic_auth(&config.username, Some(&config.password));
    }
    let resp = req.send().await.map_err(|e| format!("WebDAV 读取失败: {e}"))?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !resp.status().is_success() {
        return Err(format!("WebDAV 读取失败: HTTP {}", resp.status()));
    }
    Ok(Some(resp.text().await.map_err(|e| e.to_string())?))
}

/// WebDAV PUT 写入文本文件（对齐上游 DavService.putText）。
pub async fn put_text(config: &WebDavConfig, path: &str, text: &str) -> Result<(), String> {
    let url = abs_url(config, path);
    let mut req = client()?
        .put(&url)
        .header("Content-Type", "application/json; charset=utf-8");
    if !config.username.is_empty() {
        req = req.basic_auth(&config.username, Some(&config.password));
    }
    let resp = req
        .body(text.to_string())
        .send()
        .await
        .map_err(|e| format!("WebDAV 写入失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("WebDAV 写入失败: HTTP {}", resp.status()));
    }
    Ok(())
}

/// WebDAV PROPFIND 列出目录（保留旧同步入口，按基址相对路径补齐字段）。
pub async fn list(config: &WebDavConfig, path: Option<&str>) -> Result<Vec<WebDavEntry>, String> {
    Ok(browse(config, path).await?.entries)
}

/// 只读浏览（对齐上游 `DavService.browse`）：过滤自身、目录优先、按名称排序。
pub async fn browse(
    config: &WebDavConfig,
    path: Option<&str>,
) -> Result<WebDavBrowseResult, String> {
    let base = normalize_dav_base(&config.url);
    let rel = match path {
        Some(p) if !p.is_empty() && p.trim() != "/" => format!("/{}", p.trim().trim_matches('/')),
        _ => "/".to_string(),
    };
    let target = dav_join(&base, &rel);
    let mut req = client()?
        .request(reqwest::Method::from_bytes(b"PROPFIND").unwrap(), &target)
        .header("Depth", "1")
        .header("Content-Type", "application/xml; charset=utf-8");
    if !config.username.trim().is_empty() {
        req = req.basic_auth(&config.username, Some(&config.password));
    }
    let resp = req
        .body(PROPFIND_BODY.to_string())
        .send()
        .await
        .map_err(|e| format!("WebDAV 请求失败: {e}"))?;
    let status = resp.status().as_u16();
    if status == 401 {
        return Err("认证失败（HTTP 401）：请检查用户名与密码".to_string());
    }
    if status != 207 && status != 200 {
        return Err(format!(
            "服务器返回 HTTP {status}（WebDAV 需返回 207 Multi-Status；请确认地址指向 /dav）"
        ));
    }
    let text = resp.text().await.map_err(|e| e.to_string())?;
    let raw = parse_propfind(&text, &base);
    if raw.is_empty() {
        return Err("未解析到目录内容（可能是地址不对，或需要用户名/密码）".to_string());
    }
    let want = href_to_path(&target, &base);
    let base_path = dav_base_path(&base);
    let self_path = strip_dav_base(&want, &base_path)
        .trim_end_matches('/')
        .to_string();
    let current = if self_path.is_empty() {
        "/".to_string()
    } else {
        self_path
    };
    let mut entries = Vec::new();
    for mut item in raw {
        let decoded = href_to_path(&item.href, &base);
        if decoded.is_empty() {
            continue;
        }
        let rel = strip_dav_base(&decoded, &base_path);
        let norm = rel.trim_end_matches('/').to_string();
        let norm = if norm.is_empty() {
            "/".to_string()
        } else {
            norm
        };
        if norm == current {
            continue;
        }
        let fallback = norm.rsplit('/').next().unwrap_or("").to_string();
        if item.name.trim().is_empty() {
            item.name = fallback;
        }
        if item.name.trim().is_empty() {
            continue;
        }
        if item.url.is_empty() {
            item.url = resolve_href_url(&item.href, &base);
        }
        item.path = norm;
        entries.push(item);
    }
    entries.sort_by(|a, b| {
        if a.is_dir != b.is_dir {
            return if a.is_dir {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            };
        }
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    Ok(WebDavBrowseResult {
        path: current,
        entries,
    })
}

fn resolve_href_url(href: &str, base: &str) -> String {
    let h = href.trim();
    if h.to_ascii_lowercase().starts_with("http://") || h.to_ascii_lowercase().starts_with("https://") {
        return h.to_string();
    }
    let b = normalize_dav_base(base);
    if h.starts_with('/') {
        let (scheme, rest) = match b.split_once("://") {
            Some(v) => v,
            None => return h.to_string(),
        };
        let authority = rest.split('/').next().unwrap_or(rest);
        return format!("{scheme}://{authority}{h}");
    }
    // PROPFIND 的 href 本身已经是百分号编码形式，不能再编码一次。
    format!("{}/{}", b, h.trim_start_matches('/'))
}

// ---------- 极小 XML 树（只需处理 PROPFIND，按 localName 兼容各种前缀） ----------

#[derive(Debug, Clone)]
struct XmlNode {
    name: String,
    text: String,
    children: Vec<XmlNode>,
}

impl XmlNode {
    fn child(&self, local: &str) -> Option<&XmlNode> {
        self.children.iter().find(|c| c.name == local)
    }

    fn text_trimmed(&self) -> String {
        self.text.trim().to_string()
    }
}

fn local_name(raw: &[u8]) -> String {
    let s = String::from_utf8_lossy(raw);
    let name = s.rsplit_once(':').map(|(_, n)| n).unwrap_or(&s);
    name.to_ascii_lowercase()
}

fn parse_xml_tree(xml: &str) -> Option<XmlNode> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                stack.push(XmlNode {
                    name: local_name(e.name().as_ref()),
                    text: String::new(),
                    children: Vec::new(),
                });
            }
            Ok(Event::Empty(e)) => {
                let node = XmlNode {
                    name: local_name(e.name().as_ref()),
                    text: String::new(),
                    children: Vec::new(),
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else if root.is_none() {
                    root = Some(node);
                }
            }
            Ok(Event::Text(e)) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&e.unescape().unwrap_or_default());
                }
            }
            Ok(Event::CData(e)) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&String::from_utf8_lossy(e.as_ref()));
                }
            }
            Ok(Event::End(_)) => {
                let finished = stack.pop();
                if let Some(node) = finished {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(node);
                    } else {
                        root = Some(node);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    root
}

/// 解析 `<D:multistatus>`（按 localName 兼容 `d:`/`D:`/`dav:`，取 propstat 200 的 prop）。
pub fn parse_propfind(xml_text: &str, base: &str) -> Vec<WebDavEntry> {
    let Some(root) = parse_xml_tree(xml_text.trim()) else {
        return Vec::new();
    };
    if root.name != "multistatus" {
        return Vec::new();
    }
    let mut out = Vec::new();
    for response in &root.children {
        if response.name != "response" {
            continue;
        }
        let href = response.child("href").map(|n| n.text_trimmed()).unwrap_or_default();
        if href.is_empty() {
            continue;
        }
        let prop = response
            .children
            .iter()
            .filter(|c| c.name == "propstat")
            .filter_map(|ps| {
                let status = ps.child("status").map(|n| n.text_trimmed()).unwrap_or_default();
                ps.child("prop").map(|p| (status.contains("200"), p))
            })
            .min_by_key(|(ok, _)| !*ok)
            .map(|(_, p)| p);
        let Some(prop) = prop else { continue };
        let is_dir = prop
            .child("resourcetype")
            .map(|rt| rt.children.iter().any(|c| c.name == "collection"))
            .unwrap_or(false);
        let size = prop
            .child("getcontentlength")
            .map(|n| n.text_trimmed().parse::<i64>().unwrap_or(0))
            .unwrap_or(0)
            .max(0);
        let display_name = prop
            .child("displayname")
            .map(|n| n.text_trimmed())
            .unwrap_or_default();
        let mtime = prop
            .child("getlastmodified")
            .map(|n| n.text_trimmed())
            .unwrap_or_default();
        out.push(WebDavEntry {
            name: display_name,
            href: href.clone(),
            is_dir,
            size,
            modified: mtime.clone(),
            path: href_to_path(&href, base),
            url: resolve_href_url(&href, base),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_path_adds_leading_slash_and_trims_tail() {
        assert_eq!(normalize_remote_path("MisaTV/sync.json/"), "/MisaTV/sync.json");
        assert_eq!(normalize_remote_path("/MisaTV/sync.json"), "/MisaTV/sync.json");
        assert_eq!(normalize_remote_path("  "), "/MisaTV/sync.json");
    }

    #[test]
    fn dav_join_encodes_segments() {
        let base = "https://dav.test/remote.php/dav/";
        assert_eq!(
            dav_join(base, "/我的 视频/a+b.mp4"),
            "https://dav.test/remote.php/dav/%E6%88%91%E7%9A%84%20%E8%A7%86%E9%A2%91/a%2Bb.mp4"
        );
        assert_eq!(
            dav_join(base, "/"),
            "https://dav.test/remote.php/dav"
        );
    }

    #[test]
    fn base_path_and_href_strip() {
        let base = "https://dav.test:5244/dav";
        assert_eq!(dav_base_path(base), "/dav");
        assert_eq!(
            href_to_path("/dav/%E7%94%B5%E5%BD%B1/a.mp4", base),
            "/电影/a.mp4"
        );
        assert_eq!(
            href_to_path("https://dav.test:5244/dav/movie/a.mp4", base),
            "/movie/a.mp4"
        );
        assert_eq!(strip_dav_base("/dav/movie/a.mp4", "/dav"), "/movie/a.mp4");
        assert_eq!(strip_dav_base("/dav", "/dav"), "/");
    }

    #[test]
    fn basic_auth_and_wrap() {
        assert_eq!(dav_basic_auth("", "pwd"), "");
        assert_eq!(dav_basic_auth("user", "pwd"), "Basic dXNlcjpwd2Q=");
        assert_eq!(
            wrap_dav_play_url("http://127.0.0.1:9978", "https://dav.test/a.mp4", "dav1"),
            "http://127.0.0.1:9978/?url=https%3A%2F%2Fdav.test%2Fa.mp4&dav=dav1"
        );
    }

    #[test]
    fn inline_and_size_rules() {
        assert!(is_dav_inline_playable("A.MP4"));
        assert!(is_dav_inline_playable("a.m3u8"));
        assert!(!is_dav_inline_playable("a.mkv"));
        assert!(looks_video("A.mkv"));
        assert_eq!(dav_parent_path("/a/b"), "/a");
        assert_eq!(dav_parent_path("/a"), "/");
        assert_eq!(dav_size_label(1_610_612_736), "1.5 GB");
    }

    #[test]
    fn parse_propfind_uses_localnames_and_propstat_200() {
        let xml = r#"<?xml version="1.0"?>
<D:multistatus xmlns:D="DAV:">
  <D:response>
    <D:href>/dav/</D:href>
    <D:propstat><D:status>HTTP/1.1 404 Not Found</D:status><D:prop><D:getcontentlength>bad</D:getcontentlength></D:prop></D:propstat>
    <D:propstat><D:status>HTTP/1.1 200 OK</D:status><D:prop><D:resourcetype><D:collection/></D:resourcetype><D:displayname>root</D:displayname></D:prop></D:propstat>
  </D:response>
  <dav:response xmlns:dav="DAV:">
    <dav:href>/dav/%E7%94%B5%E5%BD%B1/a.mp4</dav:href>
    <dav:propstat><dav:status>HTTP/1.1 200 OK</dav:status><dav:prop>
      <dav:displayname>a.mp4</dav:displayname><dav:getcontentlength>12345</dav:getcontentlength>
      <dav:getlastmodified>Mon, 01 Jan 2026 00:00:00 GMT</dav:getlastmodified>
    </dav:prop></dav:propstat>
  </dav:response>
</D:multistatus>"#;
        let rows = parse_propfind(xml, "https://dav.test:5244/dav");
        assert_eq!(rows.len(), 2);
        assert!(rows[0].is_dir);
        assert_eq!(rows[0].path, "/");
        assert_eq!(rows[1].name, "a.mp4");
        assert_eq!(rows[1].size, 12345);
        assert_eq!(rows[1].path, "/电影/a.mp4");
        assert_eq!(rows[1].url, "https://dav.test:5244/dav/%E7%94%B5%E5%BD%B1/a.mp4");
    }
}
