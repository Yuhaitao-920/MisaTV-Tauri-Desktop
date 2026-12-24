//! HLS 主/媒体清单解析与指纹（对齐上游 `services/download/hls_playlist.dart`）。
//!
//! - 主清单选 BANDWIDTH 最高的一档（缺则退 AVERAGE-BANDWIDTH）；
//! - 媒体清单解析 MEDIA-SEQUENCE、AES-128 KEY、EXT-X-MAP、BYTERANGE；
//! - 不支持的加密方式（SAMPLE-AES 等）返回明确错误，让上层提示「该线路暂不支持下载」；
//! - 指纹按分片数量、序号、路径（去签名查询串）、BYTERANGE、加密/初始化标记 sha256，
//!   源换清单时指纹不同，下载器必须丢弃旧 `.part` 安全重下。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use url::Url;

static RE_ATTR: Lazy<Regex> = Lazy::new(|| Regex::new(r#"(?:^|[:,])([A-Z0-9-]+)=("[^"]*"|[^,]*)"#).unwrap());

pub fn is_hls_master_playlist(text: &str) -> bool {
    text.contains("#EXT-X-STREAM-INF")
}

pub fn is_hls_live_playlist(text: &str) -> bool {
    !text.contains("#EXT-X-ENDLIST")
}

/// 读取 `#EXT-X-*` 属性（`NAME=value` 或 `NAME="value"`）。
pub fn hls_attribute(line: &str, name: &str) -> String {
    for caps in RE_ATTR.captures_iter(line) {
        if caps.get(1).map(|m| m.as_str()) != Some(name) {
            continue;
        }
        let mut value = caps.get(2).map(|m| m.as_str()).unwrap_or("").trim().to_string();
        if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
            value = value[1..value.len() - 1].to_string();
        }
        return value;
    }
    String::new()
}

/// 相对地址 → 绝对地址（清单里的地址可能是相对路径）。
pub fn resolve_hls_url(base: &str, reference: &str) -> String {
    let value = reference.trim();
    if value.is_empty() {
        return String::new();
    }
    Url::parse(base)
        .and_then(|b| b.join(value))
        .map(|u| u.to_string())
        .unwrap_or_else(|_| value.to_string())
}

/// 选出码率最高的一档；没有主清单信息时返回空串。
pub fn pick_hls_variant(text: &str, base: &str) -> String {
    let normalized = text.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut best = String::new();
    let mut best_bandwidth = -1i64;
    for i in 0..lines.len() {
        let line = lines[i].trim();
        if !line.starts_with("#EXT-X-STREAM-INF") {
            continue;
        }
        let bandwidth = hls_attribute(line, "BANDWIDTH")
            .parse::<i64>()
            .ok()
            .or_else(|| hls_attribute(line, "AVERAGE-BANDWIDTH").parse::<i64>().ok())
            .unwrap_or(0);
        for uri in lines[i + 1..].iter().map(|s| s.trim()) {
            if uri.is_empty() || uri.starts_with('#') {
                continue;
            }
            if bandwidth > best_bandwidth {
                best_bandwidth = bandwidth;
                best = resolve_hls_url(base, uri);
            }
            break;
        }
    }
    best
}

#[derive(Debug, Clone)]
pub struct HlsByteRange {
    pub length: i64,
    pub offset: i64,
}

impl HlsByteRange {
    pub fn value(&self) -> String {
        format!("bytes={}-{}", self.offset, self.offset + self.length - 1)
    }
}

#[derive(Debug, Clone)]
pub struct HlsSegment {
    pub url: String,
    pub sequence: i64,
    pub key_uri: Option<String>,
    pub iv_hex: String,
    pub range: Option<HlsByteRange>,
}

#[derive(Debug, Clone)]
pub struct HlsPlaylist {
    pub segments: Vec<HlsSegment>,
    pub init_uri: Option<String>,
}

/// 解析媒体清单；不支持的加密方式返回 `Err(String)`。
pub fn parse_hls_media_playlist(text: &str, base: &str) -> Result<HlsPlaylist, String> {
    let mut segments = Vec::new();
    let mut sequence = 0i64;
    let mut key_uri: Option<String> = None;
    let mut iv_hex = String::new();
    let mut init_uri: Option<String> = None;
    let mut pending_range: Option<HlsByteRange> = None;
    let mut next_range_offset = 0i64;

    for raw in text.replace("\r\n", "\n").split('\n') {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
            sequence = rest.trim().parse::<i64>().unwrap_or(sequence);
            continue;
        }
        if line.starts_with("#EXT-X-KEY:") {
            let method = hls_attribute(line, "METHOD").to_uppercase();
            if method.is_empty() || method == "NONE" {
                key_uri = None;
                iv_hex.clear();
            } else if method == "AES-128" {
                let uri = hls_attribute(line, "URI");
                key_uri = if uri.is_empty() { None } else { Some(resolve_hls_url(base, &uri)) };
                iv_hex = hls_attribute(line, "IV");
            } else {
                return Err(format!("不支持的 HLS 加密方式：{method}"));
            }
            continue;
        }
        if line.starts_with("#EXT-X-MAP:") {
            let uri = hls_attribute(line, "URI");
            if !uri.is_empty() {
                init_uri = Some(resolve_hls_url(base, &uri));
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXT-X-BYTERANGE:") {
            let parts: Vec<&str> = rest.split('@').collect();
            let length = parts.first().and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(0);
            let offset = if parts.len() > 1 {
                parts[1].trim().parse::<i64>().ok()
            } else {
                None
            };
            if length > 0 {
                pending_range = Some(HlsByteRange {
                    length,
                    offset: offset.unwrap_or(next_range_offset),
                });
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        segments.push(HlsSegment {
            url: resolve_hls_url(base, line),
            sequence,
            key_uri: key_uri.clone(),
            iv_hex: iv_hex.clone(),
            range: pending_range.clone(),
        });
        if let Some(range) = &pending_range {
            next_range_offset = range.offset + range.length;
            pending_range = None;
        }
        sequence += 1;
    }
    Ok(HlsPlaylist { segments, init_uri })
}

fn stable_url_part(url: &str) -> String {
    if let Ok(u) = Url::parse(url) {
        if !u.path().is_empty() {
            return u.path().to_string();
        }
    }
    url.to_string()
}

/// 媒体清单指纹：分片数量、序号、路径、BYTERANGE、加密/初始化标记一致才算同一份。
pub fn hls_playlist_fingerprint(playlist: &HlsPlaylist) -> String {
    let mut buf = String::new();
    let init = playlist.init_uri.as_deref().map(stable_url_part).unwrap_or_default();
    buf.push_str(&format!("init:{init}\n"));
    for seg in &playlist.segments {
        let range = seg.range.as_ref().map(HlsByteRange::value).unwrap_or_default();
        let key = if seg.key_uri.is_some() { 1 } else { 0 };
        buf.push_str(&format!(
            "{}|{}|{range}|{key}|{}\n",
            seg.sequence,
            stable_url_part(&seg.url),
            seg.iv_hex
        ));
    }
    let digest = Sha256::digest(buf.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let text = s("text");
    let base = s("base");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "isMaster" => json!({ "master": is_hls_master_playlist(&text), "live": is_hls_live_playlist(&text) }),
        "attribute" => json!({ "value": hls_attribute(&text, s("name")) }),
        "resolveUrl" => json!({ "url": resolve_hls_url(&base, &s("ref")) }),
        "pickVariant" => json!({ "url": pick_hls_variant(&text, &base) }),
        "parseMedia" => match parse_hls_media_playlist(&text, &base) {
            Ok(p) => {
                let segments: Vec<Value> = p.segments.iter().map(|seg| json!({
                    "url": seg.url,
                    "sequence": seg.sequence,
                    "keyUri": seg.key_uri,
                    "ivHex": seg.iv_hex,
                    "range": seg.range.as_ref().map(|r| r.value()),
                })).collect();
                json!({
                    "ok": true,
                    "segments": segments,
                    "initUri": p.init_uri,
                    "fingerprint": hls_playlist_fingerprint(&p),
                    "error": "",
                })
            }
            Err(e) => json!({ "ok": false, "segments": [], "initUri": Value::Null, "fingerprint": "", "error": e }),
        },
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_variant_and_live() {
        let master = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360\nlow.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=2400000\nhttps://cdn.example.com/high.m3u8\n";
        assert!(is_hls_master_playlist(master));
        assert!(is_hls_live_playlist(master));
        assert_eq!(pick_hls_variant(master, "https://cdn.example.com/master.m3u8"), "https://cdn.example.com/high.m3u8");
        assert!(!is_hls_live_playlist("#EXTM3U\n#EXT-X-ENDLIST\n"));
    }

    #[test]
    fn parse_segments_key_map_byterange_and_fingerprint() {
        let media = concat!(
            "#EXTM3U\n#EXT-X-MEDIA-SEQUENCE:10\n",
            "#EXT-X-MAP:URI=\"init.mp4\"\n",
            "#EXT-X-KEY:METHOD=AES-128,URI=\"key.bin\",IV=0x1234\n",
            "#EXT-X-BYTERANGE:100@0\nseg1.ts\n",
            "#EXT-X-BYTERANGE:200\nseg2.ts\n",
            "#EXT-X-ENDLIST\n"
        );
        let p = parse_hls_media_playlist(media, "https://cdn.example.com/live/index.m3u8").unwrap();
        assert_eq!(p.segments.len(), 2);
        assert_eq!(p.segments[0].sequence, 10);
        assert_eq!(p.segments[0].range.as_ref().unwrap().value(), "bytes=0-99");
        assert_eq!(p.segments[1].range.as_ref().unwrap().value(), "bytes=100-299");
        assert_eq!(p.segments[0].key_uri.as_deref(), Some("https://cdn.example.com/live/key.bin"));
        assert_eq!(p.init_uri.as_deref(), Some("https://cdn.example.com/live/init.mp4"));
        let f1 = hls_playlist_fingerprint(&p);
        let mut p2 = p.clone();
        p2.segments[0].url.push_str("?token=rotated");
        assert_eq!(hls_playlist_fingerprint(&p2), f1);
    }

    #[test]
    fn reject_unsupported_encryption() {
        let s = "#EXTM3U\n#EXT-X-KEY:METHOD=SAMPLE-AES,URI=\"k\"\na.ts\n";
        assert!(parse_hls_media_playlist(s, "https://a.com/i.m3u8").is_err());
        assert_eq!(hls_attribute("#EXT-X-KEY:METHOD=AES-128,URI=\"k.bin\"", "URI"), "k.bin");
    }
}
