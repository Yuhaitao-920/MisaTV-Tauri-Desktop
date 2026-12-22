use serde::{Deserialize, Serialize};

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
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavConfig {
    pub url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
}

fn decode_path(href: &str) -> String {
    let name = href.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    percent_decode(name)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(a), Some(b)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(a * 16 + b); i += 3; continue;
            }
        }
        out.push(bytes[i]); i += 1;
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

/// 条目的远端路径与文件名（href 逐段 percent-decode，供随片字幕同目录匹配）。
pub fn entry_path(entry: &WebDavEntry) -> String {
    let raw = entry.href.trim();
    let decoded = raw.split('/').map(percent_decode).collect::<Vec<_>>().join("/");
    if decoded.starts_with('/') { decoded } else { format!("/{decoded}") }
}

pub fn entry_name(entry: &WebDavEntry) -> String {
    let name = entry.name.trim();
    if !name.is_empty() && !name.contains('/') {
        return percent_decode(name);
    }
    entry_path(entry).rsplit('/').next().unwrap_or("").to_string()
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
        format!("/{}", trimmed)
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
    let base = config.url.trim_end_matches('/');
    format!("{}{}", base, normalize_remote_path(path))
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
    let resp = req.body(text.to_string()).send().await.map_err(|e| format!("WebDAV 写入失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("WebDAV 写入失败: HTTP {}", resp.status()));
    }
    Ok(())
}

/// WebDAV PROPFIND 列出目录。
pub async fn list(config: &WebDavConfig, path: Option<&str>) -> Result<Vec<WebDavEntry>, String> {
    let base = config.url.trim_end_matches('/');
    let target = match path {
        Some(p) if !p.is_empty() => format!("{}/{}", base, p.trim_start_matches('/')),
        _ => format!("{}/", base),
    };
    let mut req = client()?.request(reqwest::Method::from_bytes(b"PROPFIND").unwrap(), &target);
    req = req.header("Depth", "1").header("Content-Type", "application/xml");
    if !config.username.is_empty() {
        req = req.basic_auth(&config.username, Some(&config.password));
    }
    let body = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:"><d:prop><d:displayname/><d:resourcetype/><d:getcontentlength/><d:getlastmodified/></d:prop></d:propfind>"#;
    let resp = req.body(body).send().await.map_err(|e| format!("WebDAV 请求失败: {e}"))?;
    let text = resp.text().await.map_err(|e| e.to_string())?;
    parse_propfind(&text)
}

fn parse_propfind(xml: &str) -> Result<Vec<WebDavEntry>, String> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut entries = Vec::new();
    let mut current: Option<WebDavEntry> = None;
    let mut in_href = false;
    let mut in_size = false;
    let mut in_modified = false;
    let mut in_collection = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"d:response" | b"response" => current = Some(WebDavEntry {
                    name: String::new(), href: String::new(), is_dir: false, size: 0, modified: String::new(),
                }),
                b"d:href" | b"href" => in_href = true,
                b"d:getcontentlength" | b"getcontentlength" => in_size = true,
                b"d:getlastmodified" | b"getlastmodified" => in_modified = true,
                b"d:collection" | b"collection" => in_collection = true,
                _ => {}
            },
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"d:response" | b"response" => {
                    if let Some(mut ent) = current.take() {
                        if ent.name.is_empty() { ent.name = decode_path(&ent.href); }
                        if !ent.href.is_empty() { entries.push(ent); }
                    }
                }
                b"d:href" | b"href" => in_href = false,
                b"d:getcontentlength" | b"getcontentlength" => in_size = false,
                b"d:getlastmodified" | b"getlastmodified" => in_modified = false,
                b"d:collection" | b"collection" => in_collection = false,
                _ => {}
            },
            Ok(Event::Text(e)) => {
                let t = e.unescape().unwrap_or_default().into_owned();
                if in_href { if let Some(c) = current.as_mut() { c.href = t; } }
                else if in_size { if let Some(c) = current.as_mut() { c.size = t.parse().unwrap_or(0); } }
                else if in_modified { if let Some(c) = current.as_mut() { c.modified = t; } }
                else if in_collection { if let Some(c) = current.as_mut() { c.is_dir = true; } }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(entries)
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
    fn abs_url_joins_base_and_path() {
        let cfg = WebDavConfig {
            url: "https://dav.test/remote.php/dav/".into(),
            username: String::new(),
            password: String::new(),
        };
        assert_eq!(
            abs_url(&cfg, "/MisaTV/sync.json"),
            "https://dav.test/remote.php/dav/MisaTV/sync.json"
        );
    }
}
