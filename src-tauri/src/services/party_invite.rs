//! 一起看加密邀请码（对齐上游 `services/party/party_invite.dart` +
//! `services/party/syncplay_endpoint.dart`）。
//!
//! 格式：`MISAPARTY1.` + base64url_no_pad(version(1) + IV(16) +
//! AES-256-CBC/PKCS7 密文 + HMAC-SHA256 前 12 字节)。
//!
//! 安全边界与上游一致：密钥随客户端分发，只防止普通用户手改/窥视，
//! 不承载任何机密信息。密钥由固定字符串 SHA256 派生，因此与上游邀请码互通。

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};

const PREFIX: &str = "MISAPARTY1.";
const VERSION: u8 = 1;
const IV_LEN: usize = 16;
const TAG_LEN: usize = 12;
const BLOCK: usize = 16;
const MAX_ROOM: usize = 64;
const MAX_ENDPOINT: usize = 255;

static IV_SEED: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyInvite {
    pub end_point: String,
    pub room: String,
}

fn enc_key() -> [u8; 32] {
    Sha256::digest(b"kniephos.party.invite.v1.enc").into()
}

fn mac_key() -> [u8; 32] {
    Sha256::digest(b"kniephos.party.invite.v1.mac").into()
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut h = Sha256::new();
    h.update(ipad);
    h.update(data);
    let inner = h.finalize();
    let mut h = Sha256::new();
    h.update(opad);
    h.update(inner);
    h.finalize().into()
}

/// 解析 `host:port`（支持 `[::1]:8996` 形式的 IPv6），返回规范化 label。
pub fn parse_sync_play_endpoint(input: &str) -> Option<String> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    let (host, port_text) = if let Some(rest) = text.strip_prefix('[') {
        let close = rest.find(']')?;
        let host = format!("[{}]", &rest[..close]);
        let after = &rest[close + 1..];
        let port_text = after.strip_prefix(':')?;
        (host, port_text.trim())
    } else {
        let colon = text.rfind(':')?;
        (text[..colon].trim().to_string(), text[colon + 1..].trim())
    };
    if host.is_empty() || port_text.is_empty() {
        return None;
    }
    let port: u32 = port_text.parse().ok()?;
    if port == 0 || port > 65535 {
        return None;
    }
    Some(format!("{}:{}", host, port))
}

/// 生成邀请码。端点或房间为空/非法时返回空串。
pub fn create_party_invite(end_point: &str, room: &str) -> String {
    let server = end_point.trim();
    let room_name = room.trim();
    if server.is_empty()
        || room_name.is_empty()
        || server.len() > MAX_ENDPOINT
        || room_name.len() > MAX_ROOM
    {
        return String::new();
    }
    if parse_sync_play_endpoint(server).is_none() {
        return String::new();
    }
    let payload = match serde_json::json!({ "s": server, "r": room_name }).to_string() {
        p => p.into_bytes(),
    };
    let iv = random_iv();
    let padded = pkcs7_pad(&payload, BLOCK);
    let key = enc_key();
    let mut encrypted = Vec::with_capacity(padded.len());
    for chunk in padded.chunks_exact(BLOCK) {
        let mut block = [0u8; BLOCK];
        block.copy_from_slice(chunk);
        let mut out = [0u8; BLOCK];
        aes256_encrypt_block(&block, &key, &mut out);
        encrypted.extend_from_slice(&out);
    }

    let mut body = Vec::with_capacity(1 + IV_LEN + encrypted.len());
    body.push(VERSION);
    body.extend_from_slice(&iv);
    body.extend_from_slice(&encrypted);
    let tag = hmac_sha256(&mac_key(), &body);
    body.extend_from_slice(&tag[..TAG_LEN]);
    format!("{}{}", PREFIX, URL_SAFE_NO_PAD.encode(body))
}

/// 解析邀请码；格式、版本、HMAC、填充或端点任一不符都返回 None。
pub fn parse_party_invite(input: &str) -> Option<PartyInvite> {
    let text: String = input
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let encoded = text.strip_prefix(PREFIX)?;
    if encoded.is_empty() {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(encoded).ok()?;
    if bytes.len() < 1 + IV_LEN + BLOCK + TAG_LEN {
        return None;
    }
    if bytes[0] != VERSION {
        return None;
    }
    let split = bytes.len() - TAG_LEN;
    let body = &bytes[..split];
    let tag = &bytes[split..];
    let expected = hmac_sha256(&mac_key(), body);
    let mut matched = true;
    for i in 0..TAG_LEN {
        if tag[i] != expected[i] {
            matched = false;
        }
    }
    if !matched {
        return None;
    }
    let iv = &body[1..1 + IV_LEN];
    let encrypted = &body[1 + IV_LEN..];
    if encrypted.is_empty() || encrypted.len() % BLOCK != 0 {
        return None;
    }
    let key = enc_key();
    let mut decrypted = Vec::with_capacity(encrypted.len());
    for chunk in encrypted.chunks_exact(BLOCK) {
        let mut block = [0u8; BLOCK];
        block.copy_from_slice(chunk);
        let mut out = [0u8; BLOCK];
        aes256_decrypt_block(&block, &key, &mut out);
        decrypted.extend_from_slice(&out);
    }
    let plain = pkcs7_unpad(&decrypted, BLOCK)?;
    let value: serde_json::Value = serde_json::from_slice(plain).ok()?;
    let server = value.get("s")?.as_str()?;
    let room = value.get("r")?.as_str()?.trim();
    if room.is_empty() || room.len() > MAX_ROOM || server.len() > MAX_ENDPOINT {
        return None;
    }
    let endpoint = parse_sync_play_endpoint(server)?;
    Some(PartyInvite {
        end_point: endpoint,
        room: room.to_string(),
    })
}

fn random_iv() -> [u8; IV_LEN] {
    let seq = IV_SEED.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut seed = [0u8; 24];
    seed[..8].copy_from_slice(&nanos.to_le_bytes());
    seed[8..16].copy_from_slice(&(std::process::id() as u64).to_le_bytes());
    seed[16..24].copy_from_slice(&seq.to_le_bytes());
    let digest = Sha256::digest(seed);
    let mut iv = [0u8; IV_LEN];
    iv.copy_from_slice(&digest[..IV_LEN]);
    iv
}

fn pkcs7_pad(data: &[u8], block: usize) -> Vec<u8> {
    let pad = block - (data.len() % block);
    let mut out = Vec::with_capacity(data.len() + pad);
    out.extend_from_slice(data);
    out.resize(data.len() + pad, pad as u8);
    out
}

fn pkcs7_unpad(data: &[u8], block: usize) -> Option<&[u8]> {
    let pad = *data.last()? as usize;
    if pad < 1 || pad > block || pad > data.len() {
        return None;
    }
    if data[data.len() - pad..].iter().any(|&b| b as usize != pad) {
        return None;
    }
    Some(&data[..data.len() - pad])
}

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

const INV_SBOX: [u8; 256] = [
    0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
    0x7c, 0xe3, 0x39, 0x82, 0x9b, 0x2f, 0xff, 0x87, 0x34, 0x8e, 0x43, 0x44, 0xc4, 0xde, 0xe9, 0xcb,
    0x54, 0x7b, 0x94, 0x32, 0xa6, 0xc2, 0x23, 0x3d, 0xee, 0x4c, 0x95, 0x0b, 0x42, 0xfa, 0xc3, 0x4e,
    0x08, 0x2e, 0xa1, 0x66, 0x28, 0xd9, 0x24, 0xb2, 0x76, 0x5b, 0xa2, 0x49, 0x6d, 0x8b, 0xd1, 0x25,
    0x72, 0xf8, 0xf6, 0x64, 0x86, 0x68, 0x98, 0x16, 0xd4, 0xa4, 0x5c, 0xcc, 0x5d, 0x65, 0xb6, 0x92,
    0x6c, 0x70, 0x48, 0x50, 0xfd, 0xed, 0xb9, 0xda, 0x5e, 0x15, 0x46, 0x57, 0xa7, 0x8d, 0x9d, 0x84,
    0x90, 0xd8, 0xab, 0x00, 0x8c, 0xbc, 0xd3, 0x0a, 0xf7, 0xe4, 0x58, 0x05, 0xb8, 0xb3, 0x45, 0x06,
    0xd0, 0x2c, 0x1e, 0x8f, 0xca, 0x3f, 0x0f, 0x02, 0xc1, 0xaf, 0xbd, 0x03, 0x01, 0x13, 0x8a, 0x6b,
    0x3a, 0x91, 0x11, 0x41, 0x4f, 0x67, 0xdc, 0xea, 0x97, 0xf2, 0xcf, 0xce, 0xf0, 0xb4, 0xe6, 0x73,
    0x96, 0xac, 0x74, 0x22, 0xe7, 0xad, 0x35, 0x85, 0xe2, 0xf9, 0x37, 0xe8, 0x1c, 0x75, 0xdf, 0x6e,
    0x47, 0xf1, 0x1a, 0x71, 0x1d, 0x29, 0xc5, 0x89, 0x6f, 0xb7, 0x62, 0x0e, 0xaa, 0x18, 0xbe, 0x1b,
    0xfc, 0x56, 0x3e, 0x4b, 0xc6, 0xd2, 0x79, 0x20, 0x9a, 0xdb, 0xc0, 0xfe, 0x78, 0xcd, 0x5a, 0xf4,
    0x1f, 0xdd, 0xa8, 0x33, 0x88, 0x07, 0xc7, 0x31, 0xb1, 0x12, 0x10, 0x59, 0x27, 0x80, 0xec, 0x5f,
    0x60, 0x51, 0x7f, 0xa9, 0x19, 0xb5, 0x4a, 0x0d, 0x2d, 0xe5, 0x7a, 0x9f, 0x93, 0xc9, 0x9c, 0xef,
    0xa0, 0xe0, 0x3b, 0x4d, 0xae, 0x2a, 0xf5, 0xb0, 0xc8, 0xeb, 0xbb, 0x3c, 0x83, 0x53, 0x99, 0x61,
    0x17, 0x2b, 0x04, 0x7e, 0xba, 0x77, 0xd6, 0x26, 0xe1, 0x69, 0x14, 0x63, 0x55, 0x21, 0x0c, 0x7d,
];

const RCON: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

fn gf_mul(a: u8, b: u8) -> u8 {
    let mut p = 0u8;
    let mut a = a;
    let mut b = b;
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

fn expand_key256(key: &[u8; 32]) -> [[u8; 16]; 15] {
    let mut w = [0u8; 240];
    w[..32].copy_from_slice(key);
    let mut bytes_generated = 32usize;
    let mut rcon_index = 1usize;
    while bytes_generated < 240 {
        let mut temp = [0u8; 4];
        temp.copy_from_slice(&w[bytes_generated - 4..bytes_generated]);
        if bytes_generated % 32 == 0 {
            temp = [
                SBOX[temp[1] as usize] ^ RCON[rcon_index],
                SBOX[temp[2] as usize],
                SBOX[temp[3] as usize],
                SBOX[temp[0] as usize],
            ];
            rcon_index += 1;
        } else if bytes_generated % 32 == 16 {
            temp = [SBOX[temp[0] as usize], SBOX[temp[1] as usize], SBOX[temp[2] as usize], SBOX[temp[3] as usize]];
        }
        for i in 0..4 {
            w[bytes_generated] = w[bytes_generated - 32] ^ temp[i];
            bytes_generated += 1;
        }
    }
    let mut rk = [[0u8; 16]; 15];
    for r in 0..15 {
        rk[r].copy_from_slice(&w[r * 16..(r + 1) * 16]);
    }
    rk
}

fn add_round_key(state: &mut [u8; 16], key: &[u8; 16]) {
    for i in 0..16 {
        state[i] ^= key[i];
    }
}

fn sub_bytes(state: &mut [u8; 16], box_: &[u8; 256]) {
    for b in state.iter_mut() {
        *b = box_[*b as usize];
    }
}

fn shift_rows(state: &mut [u8; 16]) {
    // 列主序：第 r 行第 c 列 = state[c * 4 + r]
    let s = *state;
    for r in 1..4 {
        for c in 0..4 {
            state[c * 4 + r] = s[((c + r) % 4) * 4 + r];
        }
    }
}

fn inv_shift_rows(state: &mut [u8; 16]) {
    let s = *state;
    for r in 1..4 {
        for c in 0..4 {
            state[((c + r) % 4) * 4 + r] = s[c * 4 + r];
        }
    }
}

fn mix_columns(state: &mut [u8; 16]) {
    for c in 0..4 {
        let i = c * 4;
        let (a0, a1, a2, a3) = (state[i], state[i + 1], state[i + 2], state[i + 3]);
        state[i] = gf_mul(a0, 2) ^ gf_mul(a1, 3) ^ a2 ^ a3;
        state[i + 1] = a0 ^ gf_mul(a1, 2) ^ gf_mul(a2, 3) ^ a3;
        state[i + 2] = a0 ^ a1 ^ gf_mul(a2, 2) ^ gf_mul(a3, 3);
        state[i + 3] = gf_mul(a0, 3) ^ a1 ^ a2 ^ gf_mul(a3, 2);
    }
}

fn inv_mix_columns(state: &mut [u8; 16]) {
    for c in 0..4 {
        let i = c * 4;
        let (a0, a1, a2, a3) = (state[i], state[i + 1], state[i + 2], state[i + 3]);
        state[i] = gf_mul(a0, 14) ^ gf_mul(a1, 11) ^ gf_mul(a2, 13) ^ gf_mul(a3, 9);
        state[i + 1] = gf_mul(a0, 9) ^ gf_mul(a1, 14) ^ gf_mul(a2, 11) ^ gf_mul(a3, 13);
        state[i + 2] = gf_mul(a0, 13) ^ gf_mul(a1, 9) ^ gf_mul(a2, 14) ^ gf_mul(a3, 11);
        state[i + 3] = gf_mul(a0, 11) ^ gf_mul(a1, 13) ^ gf_mul(a2, 9) ^ gf_mul(a3, 14);
    }
}

fn aes256_encrypt_block(input: &[u8; 16], key: &[u8; 32], out: &mut [u8; 16]) {
    let rk = expand_key256(key);
    let mut state = *input;
    add_round_key(&mut state, &rk[0]);
    for round in 1..14 {
        sub_bytes(&mut state, &SBOX);
        shift_rows(&mut state);
        mix_columns(&mut state);
        add_round_key(&mut state, &rk[round]);
    }
    sub_bytes(&mut state, &SBOX);
    shift_rows(&mut state);
    add_round_key(&mut state, &rk[14]);
    *out = state;
}

fn aes256_decrypt_block(input: &[u8; 16], key: &[u8; 32], out: &mut [u8; 16]) {
    let rk = expand_key256(key);
    let mut state = *input;
    add_round_key(&mut state, &rk[14]);
    for round in (1..14).rev() {
        inv_shift_rows(&mut state);
        sub_bytes(&mut state, &INV_SBOX);
        add_round_key(&mut state, &rk[round]);
        inv_mix_columns(&mut state);
    }
    inv_shift_rows(&mut state);
    sub_bytes(&mut state, &INV_SBOX);
    add_round_key(&mut state, &rk[0]);
    *out = state;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_parses_ipv4_and_ipv6() {
        assert_eq!(parse_sync_play_endpoint(" syncplay.pl:8996 "), Some("syncplay.pl:8996".into()));
        assert_eq!(parse_sync_play_endpoint("[::1]:8996"), Some("[::1]:8996".into()));
        assert_eq!(parse_sync_play_endpoint("syncplay.pl"), None);
        assert_eq!(parse_sync_play_endpoint("host:70000"), None);
    }

    #[test]
    fn aes256_matches_fips197_vector() {
        // FIPS-197 Appendix C.3 AES-256 ECB single block
        let key: [u8; 32] = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
            0x1c, 0x1d, 0x1e, 0x1f,
        ];
        let plain: [u8; 16] = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        let expected: [u8; 16] = [
            0x8e, 0xa2, 0xb7, 0xca, 0x51, 0x67, 0x45, 0xbf, 0xea, 0xfc, 0x49, 0x90, 0x4b, 0x49,
            0x60, 0x89,
        ];
        let mut cipher = [0u8; 16];
        aes256_encrypt_block(&plain, &key, &mut cipher);
        assert_eq!(cipher, expected);
        let mut back = [0u8; 16];
        aes256_decrypt_block(&cipher, &key, &mut back);
        assert_eq!(back, plain);
    }

    #[test]
    fn invite_roundtrip_and_tamper_rejection() {
        let code = create_party_invite("syncplay.pl:8996", "我的房间");
        assert!(code.starts_with(PREFIX));
        let parsed = parse_party_invite(&code).expect("valid invite");
        assert_eq!(parsed.end_point, "syncplay.pl:8996");
        assert_eq!(parsed.room, "我的房间");

        let mut bad = code.clone();
        let last = bad.pop().unwrap();
        bad.push(if last == 'A' { 'B' } else { 'A' });
        assert!(parse_party_invite(&bad).is_none());
        assert!(parse_party_invite("MISAPARTY1.not-base64").is_none());
        assert_eq!(create_party_invite("bad", "room"), "");
    }
}
