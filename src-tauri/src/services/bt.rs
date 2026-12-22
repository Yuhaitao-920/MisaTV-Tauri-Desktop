use serde::{Deserialize, Serialize};

/// BT 边下边播取流骨架：解析磁力链接并探测可用的 HTTP Range 代理。
/// 真实 BT 需要 libtorrent/aria2 常驻进程；本项目不内置种子客户端，
/// 因此这里提供统一的取流接口与 Range 探测，供外部代理接入。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BtStream {
    pub url: String,
    #[serde(default)]
    pub proxy: Option<String>,
    #[serde(default)]
    pub supports_range: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BtInfo {
    pub is_magnet: bool,
    #[serde(default)]
    pub info_hash: Option<String>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub trackers: Vec<String>,
}

/// 解析 magnet:?xt=urn:btih:<hash>&dn=<name>&tr=<tracker>
pub fn parse_magnet(uri: &str) -> Result<BtInfo, String> {
    if !uri.starts_with("magnet:") {
        return Err("不是 magnet 链接".to_string());
    }
    let query = uri.split_once('?').map(|(_, q)| q).unwrap_or("");
    let mut info_hash = None;
    let mut display_name = None;
    let mut trackers = Vec::new();
    for pair in query.split('&') {
        let (k, v) = match pair.split_once('=') {
            Some(p) => p,
            None => continue,
        };
        let decoded = percent_decode(v);
        match k {
            "xt" if decoded.starts_with("urn:btih:") => info_hash = Some(decoded[9..].to_string()),
            "dn" => display_name = Some(decoded),
            "tr" => trackers.push(decoded),
            _ => {}
        }
    }
    Ok(BtInfo {
        is_magnet: true,
        info_hash,
        display_name,
        trackers,
    })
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
        if bytes[i] == b'+' { out.push(b' '); i += 1; continue; }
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

/// 探测 HTTP 源是否支持 Range（用于边下边播）。
pub async fn probe_range(url: &str) -> Result<BtStream, String> {
    let client = crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(15))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .head(url)
        .header("Range", "bytes=0-1023")
        .send()
        .await
        .map_err(|e| format!("探测失败: {e}"))?;
    let supports = resp.status().as_u16() == 206
        || resp.headers().get("Accept-Ranges").and_then(|v| v.to_str().ok()).is_some();
    Ok(BtStream {
        url: url.to_string(),
        proxy: None,
        supports_range: supports,
    })
}
