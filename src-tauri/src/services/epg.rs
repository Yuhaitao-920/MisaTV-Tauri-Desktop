use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Programme {
    pub channel: String,
    pub title: String,
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub stop: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub category: String,
}

/// 解析 XMLTV EPG：从 URL 拉取 XML 并按频道过滤。
pub async fn fetch(url: &str, channel: Option<&str>) -> Result<Vec<Programme>, String> {
    let client = crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(30))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?;
    let text = client.get(url)
        .header("User-Agent", "Mozilla/5.0")
        .send().await
        .map_err(|e| format!("EPG 拉取失败: {e}"))?
        .text().await
        .map_err(|e| e.to_string())?;
    parse_xmltv(&text, channel)
}

pub fn parse_xmltv(xml: &str, channel: Option<&str>) -> Result<Vec<Programme>, String> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut out = Vec::new();
    let mut cur: Option<Programme> = None;
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(e)) if e.name().as_ref() == b"programme" => {
                if let Some(p) = parse_programme_attrs(&e) {
                    if channel.is_none_or(|c| p.channel.contains(c)) { out.push(p); }
                }
            }
            Ok(Event::Start(e)) if e.name().as_ref() == b"programme" => {
                cur = parse_programme_attrs(&e);
                if let Some(p) = cur.as_mut() { p.channel = p.channel.clone(); }
            }
            Ok(Event::Start(e)) => {
                if cur.is_none() { continue; }
                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                let text = read_text(&mut reader, &name);
                if let Some(p) = cur.as_mut() {
                    match e.name().as_ref() {
                        b"title" => p.title = text,
                        b"desc" => p.desc = text,
                        b"category" => p.category = text,
                        _ => {}
                    }
                }
            }
            Ok(Event::End(e)) if e.name().as_ref() == b"programme" => {
                if let Some(p) = cur.take() {
                    if channel.is_none_or(|c| p.channel.contains(c)) { out.push(p); }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
}

fn parse_programme_attrs(e: &quick_xml::events::BytesStart) -> Option<Programme> {
    let mut channel = String::new();
    let mut start = String::new();
    let mut stop = String::new();
    for a in e.attributes().flatten() {
        match a.key.as_ref() {
            b"channel" => channel = String::from_utf8_lossy(&a.value).into_owned(),
            b"start" => start = String::from_utf8_lossy(&a.value).into_owned(),
            b"stop" => stop = String::from_utf8_lossy(&a.value).into_owned(),
            _ => {}
        }
    }
    if channel.is_empty() { return None; }
    Some(Programme { channel, title: String::new(), start, stop, desc: String::new(), category: String::new() })
}

fn read_text(reader: &mut quick_xml::reader::Reader<&[u8]>, _tag: &str) -> String {
    use quick_xml::events::Event;
    let mut s = String::new();
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(e)) => { s.push_str(&e.unescape().unwrap_or_default()); break; }
            Ok(Event::End(_)) | Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    s
}
