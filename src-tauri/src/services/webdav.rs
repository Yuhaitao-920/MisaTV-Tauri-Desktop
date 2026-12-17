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

/// WebDAV PROPFIND 列出目录。
pub async fn list(config: &WebDavConfig, path: Option<&str>) -> Result<Vec<WebDavEntry>, String> {
    let base = config.url.trim_end_matches('/');
    let target = match path {
        Some(p) if !p.is_empty() => format!("{}/{}", base, p.trim_start_matches('/')),
        _ => format!("{}/", base),
    };
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?;
    let mut req = client.request(reqwest::Method::from_bytes(b"PROPFIND").unwrap(), &target);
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
