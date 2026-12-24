//! WebDAV 基址归一、路径编码、Basic 认证与 PROPFIND 解析
//! （对齐上游 `services/webdav/dav.dart`）。
//!
//! - 各家 WebDAV 服务 XML 前缀写法不一（`d:` / `D:` / `dav:`），统一按 localName 匹配；
//! - `propstat` 优先取 HTTP 200 的那一份 `prop`，没有 200 时退第一份；
//! - href 可能是绝对 URL 或绝对路径，解析为服务器路径后只 percent-decode 一次。

use base64::Engine;
use serde_json::{json, Value};
use url::Url;

pub const PROPFIND_BODY: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"utf-8\"?>",
    "<d:propfind xmlns:d=\"DAV:\"><d:prop>",
    "<d:displayname/><d:getcontentlength/><d:getlastmodified/><d:resourcetype/><d:getcontenttype/>",
    "</d:prop></d:propfind>"
);

pub fn normalize_dav_base(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

fn encode_segment(seg: &str) -> String {
    let mut out = String::new();
    for b in seg.as_bytes() {
        let c = *b;
        if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'~') {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{c:02X}"));
        }
    }
    out
}

/// 基址 + 服务器路径 → 可请求的绝对 URL（逐段编码，中文/空格文件名安全）。
pub fn dav_join(base: &str, path: &str) -> String {
    let b = normalize_dav_base(base);
    let segs: Vec<String> = if path.trim().is_empty() {
        Vec::new()
    } else {
        path.split('/')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(encode_segment)
            .collect()
    };
    if segs.is_empty() {
        b
    } else {
        format!("{}/{}", b, segs.join("/"))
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

#[derive(Debug, Clone)]
struct Node {
    local: String,
    attrs: Vec<(String, String)>,
    text: String,
    children: Vec<Node>,
    self_closing: bool,
}

fn local_name(tag: &str) -> String {
    let t = tag.trim().trim_start_matches('<').trim_end_matches("/>").trim_end_matches('>');
    let t = t.split_whitespace().next().unwrap_or("");
    t.rsplit(':').next().unwrap_or(t).to_string()
}

fn attr_value(tag: &str, key: &str) -> String {
    let needle = format!("{key}=\"");
    if let Some(pos) = tag.find(&needle) {
        let rest = &tag[pos + needle.len()..];
        if let Some(end) = rest.find('"') {
            return rest[..end].to_string();
        }
    }
    let needle2 = format!("{key}='");
    if let Some(pos) = tag.find(&needle2) {
        let rest = &tag[pos + needle2.len()..];
        if let Some(end) = rest.find('\'') {
            return rest[..end].to_string();
        }
    }
    String::new()
}

fn decode_entities(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn parse_xml_tree(xml: &str) -> Option<Node> {
    let mut stack: Vec<Node> = Vec::new();
    let mut root: Option<Node> = None;
    let mut i = 0;
    let bytes: Vec<char> = xml.chars().collect();
    let n = bytes.len();
    while i < n {
        if bytes[i] == '<' {
            let start = i;
            i += 1;
            while i < n && bytes[i] != '>' {
                i += 1;
            }
            if i >= n {
                return None;
            }
            let tag: String = bytes[start..=i].iter().collect();
            i += 1;
            if tag.starts_with("<?") || tag.starts_with("<!") {
                continue;
            }
            if tag.starts_with("</") {
                let name = local_name(&tag);
                let closed = stack.pop()?;
                if closed.local != name {
                    return None;
                }
                let mut combined = closed.clone();
                combined.text = decode_entities(&combined.text).trim().to_string();
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(combined);
                } else {
                    root = Some(combined);
                }
            } else {
                let self_closing = tag.ends_with("/>");
                let mut node = Node {
                    local: local_name(&tag),
                    attrs: vec![
                        ("id".to_string(), attr_value(&tag, "id")),
                        ("flag".to_string(), attr_value(&tag, "flag")),
                        ("page".to_string(), attr_value(&tag, "page")),
                        ("pagecount".to_string(), attr_value(&tag, "pagecount")),
                        ("pagesize".to_string(), attr_value(&tag, "pagesize")),
                        ("recordcount".to_string(), attr_value(&tag, "recordcount")),
                    ],
                    text: String::new(),
                    children: Vec::new(),
                    self_closing,
                };
                if self_closing {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(node);
                    } else {
                        root = Some(node);
                    }
                } else {
                    stack.push(node);
                }
            }
        } else {
            let start = i;
            while i < n && bytes[i] != '<' {
                i += 1;
            }
            let chunk: String = bytes[start..i].iter().collect();
            if let Some(parent) = stack.last_mut() {
                parent.text.push_str(&chunk);
            }
        }
    }
    root
}

fn child<'a>(node: &'a Node, local: &str) -> Option<&'a Node> {
    node.children.iter().find(|c| c.local.eq_ignore_ascii_case(local))
}

fn inner_text(node: &Node) -> String {
    if node.children.is_empty() {
        node.text.clone()
    } else {
        node.text.clone() + &node.children.iter().map(inner_text).collect::<String>()
    }
}

fn first_prop<'a>(response: &'a Node) -> Option<&'a Node> {
    let mut fallback = None;
    for child in response.children.iter().filter(|c| c.local.eq_ignore_ascii_case("propstat")) {
        if let Some(prop) = child_node(child, "prop") {
            let status = child_node(child, "status")
                .map(inner_text)
                .unwrap_or_default();
            if status.contains("200") {
                return Some(prop);
            }
            if fallback.is_none() {
                fallback = Some(prop);
            }
        }
    }
    fallback
}

fn child_node<'a>(node: &'a Node, local: &str) -> Option<&'a Node> {
    child(node, local)
}

/// 解析 `<D:multistatus>`，结构不符返回空数组（绝不抛）。
pub fn parse_propfind(xml_text: &str) -> Vec<Value> {
    let text = xml_text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    let root = match parse_xml_tree(text) {
        Some(r) => r,
        None => return Vec::new(),
    };
    if !root.local.eq_ignore_ascii_case("multistatus") {
        return Vec::new();
    }
    let mut out = Vec::new();
    for response in root.children.iter().filter(|c| c.local.eq_ignore_ascii_case("response")) {
        let href = child_node(response, "href").map(inner_text).unwrap_or_default();
        if href.is_empty() {
            continue;
        }
        let prop = match first_prop(response) {
            Some(p) => p,
            None => continue,
        };
        let mut is_dir = false;
        if let Some(rt) = child_node(prop, "resourcetype") {
            is_dir = rt.children.iter().any(|c| c.local.eq_ignore_ascii_case("collection"));
        }
        let size = child_node(prop, "getcontentlength")
            .map(inner_text)
            .and_then(|s| s.trim().parse::<i64>().ok())
            .unwrap_or(0)
            .max(0);
        out.push(json!({
            "href": href,
            "displayName": child_node(prop, "displayname").map(inner_text).unwrap_or_default(),
            "isDir": is_dir,
            "size": size,
            "mtime": child_node(prop, "getlastmodified").map(inner_text).unwrap_or_default(),
        }));
    }
    out
}

fn percent_decode_once(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            ) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// href → 服务器上的解码路径（含前导 `/`）；解析失败返回空串。
pub fn href_to_path(href: &str, base: &str) -> String {
    let root = match Url::parse(&format!("{}/", normalize_dav_base(base))) {
        Ok(u) => u,
        Err(_) => return String::new(),
    };
    let uri = match root.join(href.trim()) {
        Ok(u) => u,
        Err(_) => return String::new(),
    };
    let path = percent_decode_once(uri.path());
    if path.is_empty() {
        "/".to_string()
    } else if path.starts_with('/') {
        path
    } else {
        format!("/{path}")
    }
}

/// 服务器基址自带的路径（如 `/dav`；无则空串）。
pub fn dav_base_path(base: &str) -> String {
    let p = match Url::parse(&normalize_dav_base(base)) {
        Ok(u) => u.path().trim_end_matches('/').to_string(),
        Err(_) => return String::new(),
    };
    if p == "/" { String::new() } else { p }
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

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "normalizeBase" => json!({ "base": normalize_dav_base(s("url")) }),
        "join" => json!({ "url": dav_join(s("base"), s("path")) }),
        "basicAuth" => json!({ "header": dav_basic_auth(s("username"), s("password")) }),
        "parsePropfind" => json!({ "entries": parse_propfind(s("xml")) }),
        "hrefToPath" => json!({ "path": href_to_path(s("href"), s("base")) }),
        "basePath" => json!({ "basePath": dav_base_path(s("base")) }),
        "stripBase" => json!({ "path": strip_dav_base(s("path"), s("basePath")) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_and_auth() {
        assert_eq!(normalize_dav_base("  https://dav.example.com/dav/// "), "https://dav.example.com/dav");
        assert_eq!(dav_join("https://dav.example.com/dav/", "/电影/第 1 集.mkv"),
                   "https://dav.example.com/dav/%E7%94%B5%E5%BD%B1/%E7%AC%AC%201%20%E9%9B%86.mkv");
        assert_eq!(dav_join("https://dav.example.com/dav/", "/"), "https://dav.example.com/dav");
        assert!(dav_basic_auth("alice", "p@ss").starts_with("Basic "));
        assert_eq!(dav_basic_auth("", "p@ss"), "");
    }

    #[test]
    fn propfind_prefix_and_propstat_200() {
        let xml = r#"<?xml version="1.0"?>
<D:multistatus xmlns:D="DAV:">
  <D:response>
    <D:href>/dav/movie/</D:href>
    <D:propstat>
      <D:prop><D:resourcetype><D:collection/></D:resourcetype><D:displayname>movie</D:displayname></D:prop>
      <D:status>HTTP/1.1 200 OK</D:status>
    </D:propstat>
  </D:response>
  <D:response>
    <D:href>/dav/movie/%E7%AC%AC1%E9%9B%86.mkv</D:href>
    <D:propstat>
      <D:prop><D:getcontentlength>12345</D:getcontentlength><D:getlastmodified>Mon, 01 Jan 2024</D:getlastmodified></D:prop>
      <D:status>HTTP/1.1 200 OK</D:status>
    </D:propstat>
  </D:response>
</D:multistatus>"#;
        let entries = parse_propfind(xml);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0]["isDir"], true);
        assert_eq!(entries[0]["displayName"], "movie");
        assert_eq!(entries[1]["size"], 12345);
        assert_eq!(entries[1]["mtime"], "Mon, 01 Jan 2024");
        assert_eq!(parse_propfind("<html>broken"), Vec::<Value>::new());
    }

    #[test]
    fn href_and_base_paths() {
        assert_eq!(dav_base_path("https://dav.example.com/dav/"), "/dav");
        assert_eq!(strip_dav_base("/dav/movie/a.mp4", "/dav"), "/movie/a.mp4");
        assert_eq!(strip_dav_base("/dav", "/dav"), "/");
        assert_eq!(href_to_path("/dav/movie/%E7%AC%AC1%E9%9B%86.mkv", "https://dav.example.com/dav"),
                   "/dav/movie/第1集.mkv");
        assert_eq!(href_to_path("https://dav.example.com/dav/a.mp4", "https://dav.example.com/dav"),
                   "/dav/a.mp4");
    }
}
