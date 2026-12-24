//! 一起看房间播放地址分片分发（对齐上游 `services/party/party_media.dart`）。
//!
//! - Syncplay `Set.file.name` 会被官方服务器截断到 250 字符，现走聊天分片通道
//!   （单条 150 字符上限，前缀 `m:<index>/<total>:`）；
//! - 载荷为 base64url 无填充 JSON，总长上限 8000，超过放弃自动分发；
//! - **绝不包含 Cookie / Authorization**：网盘直链绑定房主登录态，不能发到公网房间；
//! - 只分发原始直链，不能是 `127.0.0.1:9978/play?...` 本机中继地址。

use base64::Engine;
use serde_json::{json, Value};

pub const PREFIX: &str = "MISAURL1:";
pub const MAX_ENCODED_LENGTH: usize = 900;
pub const CHAT_MESSAGE_LIMIT: usize = 150;
pub const CHUNK_COMMAND: &str = "m:";
pub const PAYLOAD_LIMIT: usize = 8000;

const BLOCKED_HEADERS: &[&str] = &["cookie", "authorization", "proxy-authorization", "set-cookie"];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn sanitize_headers(raw: &Value) -> Value {
    let mut out = serde_json::Map::new();
    if let Some(map) = raw.as_object() {
        for (k, v) in map {
            if BLOCKED_HEADERS.contains(&k.to_lowercase().as_str()) {
                continue;
            }
            out.insert(k.clone(), v.clone());
        }
    }
    Value::Object(out)
}

pub fn is_relay_url(url: &str) -> bool {
    let lower = url.trim().to_lowercase();
    lower.starts_with("http://127.0.0.1:") || lower.starts_with("http://localhost:")
        || lower.starts_with("http://[::1]:")
}

pub fn normalize_media(raw: &Value) -> Value {
    json!({
        "u": s(raw, "url"),
        "h": sanitize_headers(raw.get("headers").unwrap_or(&json!({}))),
        "t": s(raw, "title"),
        "e": s(raw, "episodeName"),
        "f": s(raw, "flag"),
        "p": raw.get("positionMs").and_then(Value::as_i64).unwrap_or(0).max(0),
    })
}

pub fn media_from_json(raw: &Value) -> Value {
    json!({
        "url": s(raw, "u"),
        "headers": sanitize_headers(raw.get("h").unwrap_or(&json!({}))),
        "title": s(raw, "t"),
        "episodeName": s(raw, "e"),
        "flag": s(raw, "f"),
        "positionMs": raw.get("p").and_then(Value::as_i64).unwrap_or(0).max(0),
    })
}

pub fn encode_payload(media: &Value) -> Option<String> {
    let normalized = normalize_media(media);
    if s(&normalized, "u").trim().is_empty() || is_relay_url(s(&normalized, "u")) {
        return None;
    }
    let json_text = serde_json::to_string(&normalized).ok()?;
    Some(
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(json_text.as_bytes()),
    )
}

pub fn decode_payload(payload: &str) -> Option<Value> {
    if payload.is_empty() {
        return None;
    }
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .ok()?;
    let raw: Value = serde_json::from_slice(&bytes).ok()?;
    let media = media_from_json(&raw);
    if s(&media, "url").trim().is_empty() {
        return None;
    }
    Some(media)
}

/// 兼容旧版 `Set.file.name` 通道；超长返回 None。
pub fn encode_name(media: &Value) -> Option<String> {
    let encoded = format!("{PREFIX}{}", encode_payload(media)?);
    if encoded.len() > MAX_ENCODED_LENGTH { None } else { Some(encoded) }
}

pub fn decode_name(name: &str) -> Option<Value> {
    decode_payload(name.strip_prefix(PREFIX)?)
}

/// 把播放地址切成控制消息（不含 `@misa:` 前缀，由服务层补上）。
pub fn build_party_media_commands(media: &Value, max_message_length: usize) -> Vec<String> {
    let payload = match encode_payload(media) {
        Some(p) if p.len() <= PAYLOAD_LIMIT => p,
        _ => return Vec::new(),
    };
    const CHAT_PREFIX: &str = "@misa:";
    let mut digits = 1usize;
    let mut chunk_size = 0usize;
    let mut total = 0usize;
    for _ in 0..4 {
        let overhead = CHAT_PREFIX.len() + CHUNK_COMMAND.len() + digits * 2 + 2;
        if max_message_length <= overhead {
            return Vec::new();
        }
        chunk_size = max_message_length - overhead;
        total = (payload.len() + chunk_size - 1) / chunk_size;
        let next_digits = total.to_string().len();
        if next_digits == digits {
            break;
        }
        digits = next_digits;
    }
    let bytes: Vec<char> = payload.chars().collect();
    (0..total)
        .map(|i| {
            let start = i * chunk_size;
            let end = (start + chunk_size).min(bytes.len());
            let chunk: String = bytes[start..end].iter().collect();
            format!("{CHUNK_COMMAND}{}/{total}:{chunk}", i + 1)
        })
        .collect()
}

pub fn parse_party_media_command(command: &str) -> Option<Value> {
    let rest = command.strip_prefix(CHUNK_COMMAND)?;
    let sep = rest.find(':')?;
    let head = &rest[..sep];
    let slash = head.find('/')?;
    let index = head[..slash].parse::<i64>().ok()?;
    let total = head[slash + 1..].parse::<i64>().ok()?;
    let data = &rest[sep + 1..];
    if index < 1 || total < 1 || index > total || data.is_empty() {
        return None;
    }
    Some(json!({"index": index, "total": total, "data": data}))
}

/// 分片重组状态机（纯函数）：收齐时返回解码后的媒体，否则返回 Null。
pub fn assembler_add(chunks: &[Value], chunk: &Value) -> Value {
    let index = chunk.get("index").and_then(Value::as_i64).unwrap_or(0);
    let total = chunk.get("total").and_then(Value::as_i64).unwrap_or(0);
    let data = s(chunk, "data");
    if total < 1 || index < 1 || index > total || data.is_empty() {
        return json!({"keep": chunks, "ready": false, "media": Value::Null});
    }
    let mut total_kept = 0i64;
    let mut map = serde_json::Map::new();
    let new_round = chunks.is_empty()
        || chunks.iter().any(|c| c.get("total").and_then(Value::as_i64).unwrap_or(0) != total)
        || (index == 1 && !chunks.is_empty());
    if !new_round {
        for c in chunks {
            let t = c.get("total").and_then(Value::as_i64).unwrap_or(0);
            let i = c.get("index").and_then(Value::as_i64).unwrap_or(0);
            if t == total && i >= 1 && i <= total {
                total_kept = t;
                map.insert(i.to_string(), json!(s(c, "data")));
            }
        }
    } else {
        total_kept = total;
    }
    map.insert(index.to_string(), json!(data));
    let ready = map.len() == total as usize;
    if ready {
        let mut buf = String::new();
        for i in 1..=total {
            buf.push_str(map.get(&i.to_string()).and_then(Value::as_str).unwrap_or(""));
        }
        return json!({
            "keep": [],
            "ready": true,
            "media": decode_payload(&buf),
        });
    }
    let kept: Vec<Value> = map.iter().map(|(i, d)| json!({"index": i.parse::<i64>().unwrap_or(0), "total": total_kept, "data": d})).collect();
    json!({"keep": kept, "ready": false, "media": Value::Null})
}

pub fn handle(q: &Value) -> Value {
    let media = q.get("media").unwrap_or(q);
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "sanitizeHeaders" => sanitize_headers(q.get("headers").unwrap_or(&json!({}))),
        "encodePayload" => json!({ "payload": encode_payload(media) }),
        "decodePayload" => json!({ "media": decode_payload(s(q, "payload")) }),
        "encodeName" => json!({ "name": encode_name(media) }),
        "decodeName" => json!({ "media": decode_name(s(q, "name")) }),
        "buildCommands" => json!({
            "commands": build_party_media_commands(
                media,
                q.get("maxMessageLength").and_then(Value::as_u64).unwrap_or(CHAT_MESSAGE_LIMIT as u64) as usize,
            )
        }),
        "parseCommand" => json!({ "chunk": parse_party_media_command(s(q, "command")) }),
        "assemblerAdd" => {
            let chunks = q.get("chunks").and_then(Value::as_array).cloned().unwrap_or_default();
            assembler_add(&chunks, q.get("chunk").unwrap_or(&json!({})))
        }
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_headers_blocks_credentials_and_relay() {
        let media = json!({
            "url": "https://cdn/a.m3u8",
            "headers": {"Referer": "https://a.com/", "Cookie": "BDUSS=secret", "Authorization": "Bearer x"}
        });
        let p = encode_payload(&media).unwrap();
        let decoded = decode_payload(&p).unwrap();
        assert_eq!(decoded["headers"].as_object().unwrap().len(), 1);
        assert_eq!(decoded["headers"]["Referer"], "https://a.com/");
        assert!(encode_payload(&json!({"url": "http://127.0.0.1:9978/play?x=1"})).is_none());
    }

    #[test]
    fn chunk_roundtrip_and_assembler() {
        let url = format!("https://cdn.example.com/{}?token=abc", "a".repeat(120));
        let media = json!({"url": url, "headers": {"Referer": "https://cdn.example.com/"}, "title": "测试"});
        let cmds = build_party_media_commands(&media, CHAT_MESSAGE_LIMIT);
        assert!(cmds.len() >= 2);
        let mut state = json!({"keep": [], "ready": false, "media": Value::Null});
        for cmd in &cmds {
            let chunk = parse_party_media_command(cmd).unwrap();
            let kept = state["keep"].as_array().unwrap().clone();
            state = assembler_add(&kept, &chunk);
        }
        assert_eq!(state["ready"], true);
        assert_eq!(state["media"]["url"], url);
    }

    #[test]
    fn legacy_name_roundtrip_and_validation() {
        let media = json!({"url": "https://a.com/x.m3u8"});
        let encoded = encode_name(&media).unwrap();
        assert!(encoded.starts_with(PREFIX));
        assert_eq!(decode_name(&encoded).unwrap()["url"], "https://a.com/x.m3u8");
        assert_eq!(parse_party_media_command("m:0/2:aa"), None);
        assert_eq!(parse_party_media_command("m:2/1:aa"), None);
    }
}
