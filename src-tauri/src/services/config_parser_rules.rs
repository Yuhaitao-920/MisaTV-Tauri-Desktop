//! 对齐上游 `lib/services/config_parser.dart` + `models/site_config.dart` 的纯决策：
//! `decodeCbcPayload` / `decodePayload` / `parseHeaderRules` / `headerRuleForUrl` /
//! `parseCollection`。
//!
//! CBC 订阅格式为 `$#<ascii-key>#$<ciphertext><13-byte-iv>` 的 hex 串，
//! key 与 iv 右侧以 `'0'` 补齐到 16 字节，AES-128-CBC + PKCS#7 解密；
//! 格式、块长、padding 或输出任一不符即返回原文，绝不把损坏数据当配置。

use base64::Engine;
use serde_json::{json, Value};

const SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4, 0x72, 0xc0,
    0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71, 0xd8, 0x31, 0x15,
    0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2, 0xeb, 0x27, 0xb2, 0x75,
    0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84,
    0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf,
    0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8,
    0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2,
    0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73,
    0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb,
    0xe0, 0x32, 0x3a, 0x0a, 0x49, 0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79,
    0xe7, 0xc8, 0x37, 0x6d, 0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08,
    0xba, 0x78, 0x25, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a,
    0x70, 0x3e, 0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e,
    0xe1, 0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
    0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16,
];

fn inv_sbox() -> [u8; 256] {
    let mut inv = [0u8; 256];
    for (i, &v) in SBOX.iter().enumerate() {
        inv[v as usize] = i as u8;
    }
    inv
}

fn expand_key(key: &[u8; 16]) -> [u8; 176] {
    let mut w = [0u8; 176];
    w[..16].copy_from_slice(key);
    let rcon = [0x01u8, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];
    for i in 4..44 {
        let mut t = [w[(i - 1) * 4], w[(i - 1) * 4 + 1], w[(i - 1) * 4 + 2], w[(i - 1) * 4 + 3]];
        if i % 4 == 0 {
            t = [SBOX[t[1] as usize] ^ rcon[i / 4 - 1], SBOX[t[2] as usize], SBOX[t[3] as usize], SBOX[t[0] as usize]];
        }
        for j in 0..4 {
            w[i * 4 + j] = w[(i - 4) * 4 + j] ^ t[j];
        }
    }
    w
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    p
}

fn aes128_decrypt_block(block: &[u8; 16], rk: &[u8; 176]) -> [u8; 16] {
    let inv = inv_sbox();
    // state 按列主序存放：state[r + 4*c] = block[c*4 + r]
    let mut s = [0u8; 16];
    for r in 0..4 {
        for c in 0..4 {
            s[r + 4 * c] = block[c * 4 + r] ^ rk[160 + r + 4 * c];
        }
    }
    for round in (1..10).rev() {
        // InvShiftRows
        let mut t = [0u8; 16];
        for r in 0..4 {
            for c in 0..4 {
                t[r + 4 * c] = s[r + 4 * ((c + 4 - r) % 4)];
            }
        }
        // InvSubBytes + AddRoundKey
        let off = round * 16;
        for i in 0..16 {
            t[i] = inv[t[i] as usize] ^ rk[off + i];
        }
        // InvMixColumns
        for c in 0..4 {
            let i = 4 * c;
            let (a0, a1, a2, a3) = (t[i], t[i + 1], t[i + 2], t[i + 3]);
            s[i] = gf_mul(a0, 14) ^ gf_mul(a1, 11) ^ gf_mul(a2, 13) ^ gf_mul(a3, 9);
            s[i + 1] = gf_mul(a0, 9) ^ gf_mul(a1, 14) ^ gf_mul(a2, 11) ^ gf_mul(a3, 13);
            s[i + 2] = gf_mul(a0, 13) ^ gf_mul(a1, 9) ^ gf_mul(a2, 14) ^ gf_mul(a3, 11);
            s[i + 3] = gf_mul(a0, 11) ^ gf_mul(a1, 13) ^ gf_mul(a2, 9) ^ gf_mul(a3, 14);
        }
    }
    // 最后一轮 InvShiftRows + InvSubBytes + AddRoundKey(0)
    let mut t = [0u8; 16];
    for r in 0..4 {
        for c in 0..4 {
            t[r + 4 * c] = s[r + 4 * ((c + 4 - r) % 4)];
        }
    }
    for i in 0..16 {
        t[i] = inv[t[i] as usize] ^ rk[i];
    }
    // 转回行主序
    let mut out = [0u8; 16];
    for r in 0..4 {
        for c in 0..4 {
            out[c * 4 + r] = t[r + 4 * c];
        }
    }
    out
}

fn aes128_cbc_decrypt(cipher: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> Vec<u8> {
    let rk = expand_key(key);
    let mut out = Vec::with_capacity(cipher.len());
    let mut prev = *iv;
    for chunk in cipher.chunks_exact(16) {
        let mut block = [0u8; 16];
        block.copy_from_slice(chunk);
        let plain = aes128_decrypt_block(&block, &rk);
        for i in 0..16 {
            out.push(plain[i] ^ prev[i]);
        }
        prev = block;
    }
    out
}

fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

fn hex_bytes(s: &str) -> Option<Vec<u8>> {
    let b = s.as_bytes();
    if b.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 2);
    for pair in b.chunks_exact(2) {
        out.push((hex_val(pair[0])? << 4) | hex_val(pair[1])?);
    }
    Some(out)
}

/// 对齐 `decodeCbcPayload`：失败时返回原文，不把损坏数据当配置。
pub fn decode_cbc_payload(body: &str) -> String {
    let compact: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() < 64 || compact.len() % 2 != 0 || !compact.bytes().all(|b| hex_val(b).is_some()) {
        return body.to_string();
    }
    let Some(bytes) = hex_bytes(&compact) else {
        return body.to_string();
    };
    if bytes.len() < 42 || bytes[0] != 0x24 || bytes[1] != 0x23 {
        return body.to_string();
    }
    let mut sep = None;
    for i in 2..bytes.len().saturating_sub(1) {
        if bytes[i] == 0x23 && bytes[i + 1] == 0x24 {
            sep = Some(i);
            break;
        }
    }
    let Some(sep) = sep else {
        return body.to_string();
    };
    let key_bytes = &bytes[2..sep];
    let payload = &bytes[sep + 2..];
    if key_bytes.is_empty() || key_bytes.len() > 16 || !key_bytes.iter().all(|&b| (0x21..=0x7e).contains(&b)) {
        return body.to_string();
    }
    if payload.len() < 16 + 13 {
        return body.to_string();
    }
    let cipher = &payload[..payload.len() - 13];
    let iv_tail = &payload[payload.len() - 13..];
    if cipher.is_empty() || cipher.len() % 16 != 0 {
        return body.to_string();
    }
    let mut key = [b'0'; 16];
    key[..key_bytes.len()].copy_from_slice(key_bytes);
    let mut iv = [b'0'; 16];
    iv[..13].copy_from_slice(iv_tail);
    let plain = aes128_cbc_decrypt(cipher, &key, &iv);
    let pad = *plain.last().unwrap_or(&0) as usize;
    if pad < 1 || pad > 16 || pad > plain.len() || !plain[plain.len() - pad..].iter().all(|&b| b as usize == pad) {
        return body.to_string();
    }
    let text = String::from_utf8_lossy(&plain[..plain.len() - pad]).trim().to_string();
    if text.starts_with('{') || text.starts_with('[') {
        return text;
    }
    body.to_string()
}

fn decode_embedded_base64(body: &str) -> String {
    if body.is_empty() {
        return body.to_string();
    }
    // 从尾部找长度 >=64 的连续 base64 段（JPEG 尾部追加配置的场景）。
    let bytes = body.as_bytes();
    let mut i = 0;
    let mut candidates: Vec<(usize, usize)> = Vec::new();
    while i < bytes.len() {
        if bytes[i].is_ascii_alphanumeric() || bytes[i] == b'+' || bytes[i] == b'/' || bytes[i] == b'=' {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'+' || bytes[i] == b'/' || bytes[i] == b'=')
            {
                i += 1;
            }
            if i - start >= 64 {
                candidates.push((start, i));
            }
        } else {
            i += 1;
        }
    }
    for (start, end) in candidates.into_iter().rev() {
        let mut text = &body[start..end];
        while text.len() % 4 != 0 && !text.is_empty() {
            text = &text[..text.len() - 1];
        }
        if let Ok(raw) = base64::engine::general_purpose::STANDARD.decode(text) {
            let decoded = String::from_utf8_lossy(&raw);
            if decoded.contains('{') && (decoded.contains("\"sites\"") || decoded.contains("\"urls\"")) {
                return decoded.into_owned();
            }
        }
    }
    body.to_string()
}

pub fn decode_payload(body: &str) -> String {
    let embedded = decode_embedded_base64(body);
    if embedded != body {
        return embedded;
    }
    let cbc = decode_cbc_payload(body);
    if cbc != body {
        return cbc;
    }
    let trimmed: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    if trimmed.len() >= 16 && trimmed.len() % 4 == 0 {
        if let Ok(raw) = base64::engine::general_purpose::STANDARD.decode(&trimmed) {
            let decoded = String::from_utf8_lossy(&raw).trim().to_string();
            if decoded.starts_with('{') || decoded.starts_with('[') {
                return decoded;
            }
        }
    }
    body.to_string()
}

/// 根部 `headers`：兼容 `[{host, header}]` 与单个 `{host, header}`，按 host 小写去重。
pub fn parse_header_rules(raw: Option<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let items: Vec<&Value> = match raw {
        Some(Value::Array(arr)) => arr.iter().collect(),
        Some(v) => vec![v],
        None => Vec::new(),
    };
    for item in items {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let host = obj.get("host").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let header_map = obj
            .get("header")
            .or_else(|| obj.get("headers"))
            .and_then(Value::as_object);
        let header: serde_json::Map<String, Value> = header_map
            .map(|m| {
                m.iter()
                    .filter(|(_, v)| !v.is_null() && !v.to_string().trim().is_empty())
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if host.is_empty() || header.is_empty() {
            continue;
        }
        if out.iter().any(|e| {
            e.get("host").and_then(Value::as_str).unwrap_or("").eq_ignore_ascii_case(&host)
        }) {
            continue;
        }
        out.push(json!({ "host": host, "header": header }));
    }
    out
}

/// 找出 URL host 命中的根部请求头规则（精确或子域）。
pub fn header_rule_for_url(url: &str, rules: &[Value]) -> Option<Value> {
    let host = reqwest::Url::parse(url).ok()?.host_str()?.trim().to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }
    rules.iter().find(|r| {
        let pattern = r.get("host").and_then(Value::as_str).unwrap_or("").trim().to_ascii_lowercase();
        !pattern.is_empty() && (host == pattern || host.ends_with(&format!(".{pattern}")))
    }).cloned()
}

/// 多仓形态识别：`[...]` / `{urls:[...]}` / `{data:{urls}}` / `{urls:{名称:地址}}`。
pub fn parse_collection(text: &str) -> Option<Vec<Value>> {
    let trimmed = text.trim();
    let is_array = trimmed.starts_with('[');
    let json_text = if is_array {
        trimmed.to_string()
    } else {
        super::json_utils::trim_json_object(text)
    };
    if json_text.is_empty() {
        return None;
    }
    let decoded = if is_array {
        serde_json::from_str::<Value>(&json_text)
            .or_else(|_| serde_json::from_str::<Value>(&super::json_utils::repair_json_full(&json_text)))
            .ok()?
    } else {
        super::json_utils::parse_json_lenient(&json_text).ok()?
    };
    let raw = match decoded {
        Value::Array(arr) => Value::Array(arr),
        Value::Object(root) => {
            let mut found = root.get("urls").cloned();
            if found.is_none() {
                for k in ["data", "config"] {
                    if let Some(w) = root.get(k).and_then(Value::as_object) {
                        if w.contains_key("urls") {
                            found = w.get("urls").cloned();
                            break;
                        }
                    }
                }
            }
            found?
        }
        _ => return None,
    };
    match raw {
        Value::Array(arr) => Some(arr.into_iter().filter(|v| v.is_object()).collect()),
        Value::Object(map) => Some(
            map.into_iter()
                .map(|(name, url)| json!({ "name": name, "url": url }))
                .collect(),
        ),
        _ => None,
    }
}

pub fn handle(args: &Value) -> Value {
    let text = args.get("text").and_then(Value::as_str).unwrap_or("");
    match args.get("action").and_then(Value::as_str).unwrap_or("decode") {
        "cbc" => json!({ "text": decode_cbc_payload(text) }),
        "embedded" => json!({ "text": decode_embedded_base64(text) }),
        "headers" => json!({ "rules": parse_header_rules(args.get("raw")) }),
        "headerForUrl" => json!({
            "rule": header_rule_for_url(
                args.get("url").and_then(Value::as_str).unwrap_or(""),
                args.get("rules").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]),
            )
        }),
        "collection" => json!({ "entries": parse_collection(text) }),
        _ => json!({ "text": decode_payload(text) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes128_cbc_matches_nist_sp800_38a() {
        let key = hex_bytes("2b7e151628aed2a6abf7158809cf4f3c").unwrap();
        let iv = hex_bytes("000102030405060708090a0b0c0d0e0f").unwrap();
        let cipher = hex_bytes(
            "7649abac8119b246cee98e9b12e9197d5086cb9b507219ee95db113a917678b2\
             73bed6b8e3c1743b7116e69e222295163ff1caa1681fac09120eca307586e1a7",
        )
        .unwrap();
        let mut k = [0u8; 16];
        let mut v = [0u8; 16];
        k.copy_from_slice(&key);
        v.copy_from_slice(&iv);
        let plain = aes128_cbc_decrypt(&cipher, &k, &v);
        let expected = hex_bytes(
            "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e51\
             30c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710",
        )
        .unwrap();
        assert_eq!(plain, expected);
    }

    #[test]
    fn cbc_payload_bad_format_returns_original() {
        assert_eq!(decode_cbc_payload("not-hex"), "not-hex");
        assert_eq!(decode_cbc_payload("243a2333"), "243a2333");
    }

    #[test]
    fn parse_header_rules_dedupes_and_matches_subdomain() {
        let raw = json!([
            {"host": "Example.COM", "header": {"User-Agent": "Demo"}},
            {"host": "example.com", "header": {"Cookie": "ignored"}},
            {"host": "", "header": {"A": "B"}}
        ]);
        let rules = parse_header_rules(Some(&raw));
        assert_eq!(rules.len(), 1);
        let hit = header_rule_for_url("https://cdn.example.com/a.m3u8", &rules).unwrap();
        assert_eq!(hit["header"]["User-Agent"], "Demo");
    }

    #[test]
    fn parse_collection_handles_map_and_wrapper() {
        let c = parse_collection(r#"{"data":{"urls":{"仓A":"https://a","仓B":"https://b"}}}"#).unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c[0]["name"], "仓A");
        let c = parse_collection(r#"[{"name":"单仓","url":"https://a"}]"#).unwrap();
        assert_eq!(c.len(), 1);
    }
}
