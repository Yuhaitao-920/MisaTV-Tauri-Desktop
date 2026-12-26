//! HLS 点播离线下载（对齐上游 `services/download/hls_playlist.dart` +
//! `services/download/video_download_io.dart::_runHls`）。
//!
//! 只处理已结束的点播清单（`#EXT-X-ENDLIST`）；直播清单直接拒绝，避免把几 KB
//! 的滚动索引当成视频落盘。能力：
//! - 主清单按最高 BANDWIDTH 选码率，相对地址按 RFC 3986 解析；
//! - 清单指纹（分片路径/序号/BYTERANGE/加密/初始化段）驱动分片级断点续传，
//!   源站换清单时丢弃旧 `.part` 安全重下，不混拼两份清单；
//! - `#EXT-X-BYTERANGE` 与 `#EXT-X-MAP`（fMP4 初始化段）；
//! - AES-128 CBC 分片解密（纯 Rust 实现，零新增依赖），IV 支持 `IV=0x...` 或按序号；
//! - 合并完成后校验长度与 SHA256，并删除续传状态文件。

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use sha2::{Digest, Sha256};
use tauri::AppHandle;
use url::Url;

use super::download::{client, finish, report_stage_fingerprint};

const MAX_PLAYLIST_BYTES: u64 = 8 * 1024 * 1024;
const MAX_KEY_BYTES: u64 = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HlsByteRange {
    pub length: u64,
    pub offset: u64,
}

impl HlsByteRange {
    pub fn value(&self) -> String {
        format!("bytes={}-{}", self.offset, self.offset + self.length.saturating_sub(1))
    }
}

#[derive(Clone, Debug)]
pub struct HlsSegment {
    pub url: String,
    pub sequence: u64,
    pub key_uri: Option<String>,
    pub iv_hex: Option<String>,
    pub range: Option<HlsByteRange>,
}

#[derive(Clone, Debug)]
pub struct HlsPlaylist {
    pub segments: Vec<HlsSegment>,
    pub init_uri: Option<String>,
}

/// 读取 `#EXT-X-*` 属性（`NAME=value` 或 `NAME="value"`）。
pub fn hls_attribute(line: &str, name: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let needle = name.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let at_start = i == 0 || bytes[i - 1] == b':' || bytes[i - 1] == b',';
        if at_start && bytes.get(i..i + needle.len()) == Some(needle) && bytes.get(i + needle.len()) == Some(&b'=') {
            let mut p = i + needle.len() + 1;
            if bytes.get(p) == Some(&b'"') {
                p += 1;
                let start = p;
                while p < bytes.len() && bytes[p] != b'"' {
                    p += 1;
                }
                return Some(line[start..p].to_string());
            }
            let start = p;
            while p < bytes.len() && bytes[p] != b',' {
                p += 1;
            }
            return Some(line[start..p].trim().to_string());
        }
        i += 1;
    }
    None
}

/// 相对地址 → 绝对地址（清单里的地址可能是相对路径）。
pub fn resolve_hls_url(base: &str, reference: &str) -> String {
    let value = reference.trim();
    if value.is_empty() {
        return String::new();
    }
    Url::parse(base)
        .ok()
        .and_then(|u| u.join(value).ok())
        .map(|u| u.to_string())
        .unwrap_or_else(|| value.to_string())
}

pub fn is_hls_master_playlist(text: &str) -> bool {
    text.contains("#EXT-X-STREAM-INF")
}

pub fn is_hls_live_playlist(text: &str) -> bool {
    !text.contains("#EXT-X-ENDLIST")
}

/// 选出码率最高的一档（对齐上游 `pickHlsVariant`）。
pub fn pick_hls_variant(text: &str, base: &str) -> Option<String> {
    let normalized = text.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut best: Option<String> = None;
    let mut best_bandwidth: i64 = -1;
    for (i, line) in lines.iter().enumerate() {
        let line = line.trim();
        if !line.starts_with("#EXT-X-STREAM-INF") {
            continue;
        }
        let bandwidth = hls_attribute(line, "BANDWIDTH")
            .or_else(|| hls_attribute(line, "AVERAGE-BANDWIDTH"))
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0);
        for uri in lines.iter().skip(i + 1) {
            let uri = uri.trim();
            if uri.is_empty() || uri.starts_with('#') {
                continue;
            }
            if bandwidth > best_bandwidth {
                best_bandwidth = bandwidth;
                best = Some(resolve_hls_url(base, uri));
            }
            break;
        }
    }
    best
}

/// 解析媒体清单。遇到不支持的加密方式（SAMPLE-AES 等）直接报错。
pub fn parse_hls_media_playlist(text: &str, base: &str) -> Result<HlsPlaylist, String> {
    let mut segments = Vec::new();
    let mut sequence: u64 = 0;
    let mut key_uri: Option<String> = None;
    let mut iv_hex: Option<String> = None;
    let mut init_uri: Option<String> = None;
    let mut pending_range: Option<HlsByteRange> = None;
    let mut next_range_offset: u64 = 0;

    for raw in text.replace("\r\n", "\n").split('\n') {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(v) = line.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
            if let Ok(n) = v.trim().parse::<u64>() {
                sequence = n;
            }
            continue;
        }
        if let Some(header) = line.strip_prefix("#EXT-X-KEY:") {
            let method = hls_attribute(header, "METHOD").unwrap_or_default().to_ascii_uppercase();
            if method.is_empty() || method == "NONE" {
                key_uri = None;
                iv_hex = None;
            } else if method == "AES-128" {
                let uri = hls_attribute(header, "URI").unwrap_or_default();
                key_uri = if uri.is_empty() { None } else { Some(resolve_hls_url(base, &uri)) };
                iv_hex = hls_attribute(header, "IV");
            } else {
                return Err(format!("不支持的 HLS 加密方式：{method}"));
            }
            continue;
        }
        if let Some(header) = line.strip_prefix("#EXT-X-MAP:") {
            let uri = hls_attribute(header, "URI").unwrap_or_default();
            if !uri.is_empty() {
                init_uri = Some(resolve_hls_url(base, &uri));
            }
            continue;
        }
        if let Some(spec) = line.strip_prefix("#EXT-X-BYTERANGE:") {
            let parts: Vec<&str> = spec.split('@').collect();
            let length = parts.first().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(0);
            let offset = if parts.len() > 1 {
                parts[1].trim().parse::<u64>().ok().unwrap_or(next_range_offset)
            } else {
                next_range_offset
            };
            if length > 0 {
                pending_range = Some(HlsByteRange { length, offset });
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
            range: pending_range.take(),
        });
        if let Some(r) = &segments.last().and_then(|s| s.range.as_ref()) {
            next_range_offset = r.offset + r.length;
        }
        sequence = sequence.saturating_add(1);
    }
    Ok(HlsPlaylist { segments, init_uri })
}

fn stable_url_part(url: &str) -> String {
    Url::parse(url)
        .map(|u| if u.path().is_empty() { url.to_string() } else { u.path().to_string() })
        .unwrap_or_else(|_| url.to_string())
}

/// 媒体清单指纹：清单变化时旧分片不可续传（对齐上游 `hlsPlaylistFingerprint`）。
pub fn hls_playlist_fingerprint(playlist: &HlsPlaylist) -> String {
    let mut buf = String::new();
    buf.push_str(&format!(
        "init:{}\n",
        playlist.init_uri.as_deref().map(stable_url_part).unwrap_or_default()
    ));
    for seg in &playlist.segments {
        buf.push_str(&format!(
            "{}|{}|{}|{}|{}\n",
            seg.sequence,
            stable_url_part(&seg.url),
            seg.range.as_ref().map(|r| r.value()).unwrap_or_default(),
            if seg.key_uri.is_some() { "1" } else { "0" },
            seg.iv_hex.as_deref().unwrap_or("")
        ));
    }
    let mut hasher = Sha256::new();
    hasher.update(buf.as_bytes());
    hex_encode(&hasher.finalize())
}

pub fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    let s = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")).unwrap_or(s);
    if s.len() % 2 != 0 { return None; }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(s.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

// ============================================================
// AES-128 CBC 解密（纯 Rust，FIPS-197；仅用于 HLS 标准 AES-128）
// ============================================================

const SBOX: [u8; 256] = [
    0x63,0x7c,0x77,0x7b,0xf2,0x6b,0x6f,0xc5,0x30,0x01,0x67,0x2b,0xfe,0xd7,0xab,0x76,
    0xca,0x82,0xc9,0x7d,0xfa,0x59,0x47,0xf0,0xad,0xd4,0xa2,0xaf,0x9c,0xa4,0x72,0xc0,
    0xb7,0xfd,0x93,0x26,0x36,0x3f,0xf7,0xcc,0x34,0xa5,0xe5,0xf1,0x71,0xd8,0x31,0x15,
    0x04,0xc7,0x23,0xc3,0x18,0x96,0x05,0x9a,0x07,0x12,0x80,0xe2,0xeb,0x27,0xb2,0x75,
    0x09,0x83,0x2c,0x1a,0x1b,0x6e,0x5a,0xa0,0x52,0x3b,0xd6,0xb3,0x29,0xe3,0x2f,0x84,
    0x53,0xd1,0x00,0xed,0x20,0xfc,0xb1,0x5b,0x6a,0xcb,0xbe,0x39,0x4a,0x4c,0x58,0xcf,
    0xd0,0xef,0xaa,0xfb,0x43,0x4d,0x33,0x85,0x45,0xf9,0x02,0x7f,0x50,0x3c,0x9f,0xa8,
    0x51,0xa3,0x40,0x8f,0x92,0x9d,0x38,0xf5,0xbc,0xb6,0xda,0x21,0x10,0xff,0xf3,0xd2,
    0xcd,0x0c,0x13,0xec,0x5f,0x97,0x44,0x17,0xc4,0xa7,0x7e,0x3d,0x64,0x5d,0x19,0x73,
    0x60,0x81,0x4f,0xdc,0x22,0x2a,0x90,0x88,0x46,0xee,0xb8,0x14,0xde,0x5e,0x0b,0xdb,
    0xe0,0x32,0x3a,0x0a,0x49,0x06,0x24,0x5c,0xc2,0xd3,0xac,0x62,0x91,0x95,0xe4,0x79,
    0xe7,0xc8,0x37,0x6d,0x8d,0xd5,0x4e,0xa9,0x6c,0x56,0xf4,0xea,0x65,0x7a,0xae,0x08,
    0xba,0x78,0x25,0x2e,0x1c,0xa6,0xb4,0xc6,0xe8,0xdd,0x74,0x1f,0x4b,0xbd,0x8b,0x8a,
    0x70,0x3e,0xb5,0x66,0x48,0x03,0xf6,0x0e,0x61,0x35,0x57,0xb9,0x86,0xc1,0x1d,0x9e,
    0xe1,0xf8,0x98,0x11,0x69,0xd9,0x8e,0x94,0x9b,0x1e,0x87,0xe9,0xce,0x55,0x28,0xdf,
    0x8c,0xa1,0x89,0x0d,0xbf,0xe6,0x42,0x68,0x41,0x99,0x2d,0x0f,0xb0,0x54,0xbb,0x16,
];

/// AES 逆 S 盒（InvSubBytes）；正向 SBOX 仅用于密钥扩展。
const INV_SBOX: [u8; 256] = [
    0x52,0x09,0x6a,0xd5,0x30,0x36,0xa5,0x38,0xbf,0x40,0xa3,0x9e,0x81,0xf3,0xd7,0xfb,
    0x7c,0xe3,0x39,0x82,0x9b,0x2f,0xff,0x87,0x34,0x8e,0x43,0x44,0xc4,0xde,0xe9,0xcb,
    0x54,0x7b,0x94,0x32,0xa6,0xc2,0x23,0x3d,0xee,0x4c,0x95,0x0b,0x42,0xfa,0xc3,0x4e,
    0x08,0x2e,0xa1,0x66,0x28,0xd9,0x24,0xb2,0x76,0x5b,0xa2,0x49,0x6d,0x8b,0xd1,0x25,
    0x72,0xf8,0xf6,0x64,0x86,0x68,0x98,0x16,0xd4,0xa4,0x5c,0xcc,0x5d,0x65,0xb6,0x92,
    0x6c,0x70,0x48,0x50,0xfd,0xed,0xb9,0xda,0x5e,0x15,0x46,0x57,0xa7,0x8d,0x9d,0x84,
    0x90,0xd8,0xab,0x00,0x8c,0xbc,0xd3,0x0a,0xf7,0xe4,0x58,0x05,0xb8,0xb3,0x45,0x06,
    0xd0,0x2c,0x1e,0x8f,0xca,0x3f,0x0f,0x02,0xc1,0xaf,0xbd,0x03,0x01,0x13,0x8a,0x6b,
    0x3a,0x91,0x11,0x41,0x4f,0x67,0xdc,0xea,0x97,0xf2,0xcf,0xce,0xf0,0xb4,0xe6,0x73,
    0x96,0xac,0x74,0x22,0xe7,0xad,0x35,0x85,0xe2,0xf9,0x37,0xe8,0x1c,0x75,0xdf,0x6e,
    0x47,0xf1,0x1a,0x71,0x1d,0x29,0xc5,0x89,0x6f,0xb7,0x62,0x0e,0xaa,0x18,0xbe,0x1b,
    0xfc,0x56,0x3e,0x4b,0xc6,0xd2,0x79,0x20,0x9a,0xdb,0xc0,0xfe,0x78,0xcd,0x5a,0xf4,
    0x1f,0xdd,0xa8,0x33,0x88,0x07,0xc7,0x31,0xb1,0x12,0x10,0x59,0x27,0x80,0xec,0x5f,
    0x60,0x51,0x7f,0xa9,0x19,0xb5,0x4a,0x0d,0x2d,0xe5,0x7a,0x9f,0x93,0xc9,0x9c,0xef,
    0xa0,0xe0,0x3b,0x4d,0xae,0x2a,0xf5,0xb0,0xc8,0xeb,0xbb,0x3c,0x83,0x53,0x99,0x61,
    0x17,0x2b,0x04,0x7e,0xba,0x77,0xd6,0x26,0xe1,0x69,0x14,0x63,0x55,0x21,0x0c,0x7d,
];

const RCON: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut out = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            out ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    out
}

fn expand_key128(key: &[u8; 16]) -> [[u8; 16]; 11] {
    let mut w = [0u8; 176];
    w[..16].copy_from_slice(key);
    for i in 4..44 {
        let prev = [w[(i - 1) * 4], w[(i - 1) * 4 + 1], w[(i - 1) * 4 + 2], w[(i - 1) * 4 + 3]];
        let t = if i % 4 == 0 {
            let r = RCON[i / 4 - 1];
            [
                SBOX[prev[1] as usize] ^ r,
                SBOX[prev[2] as usize],
                SBOX[prev[3] as usize],
                SBOX[prev[0] as usize],
            ]
        } else {
            prev
        };
        for j in 0..4 {
            w[i * 4 + j] = w[(i - 4) * 4 + j] ^ t[j];
        }
    }
    let mut rk = [[0u8; 16]; 11];
    for r in 0..11 {
        rk[r].copy_from_slice(&w[r * 16..(r + 1) * 16]);
    }
    rk
}

fn add_round_key(state: &mut [u8; 16], rk: &[u8; 16]) {
    for i in 0..16 {
        state[i] ^= rk[i];
    }
}

fn inv_shift_rows(s: &mut [u8; 16]) {
    let t = *s;
    s[1] = t[13]; s[5] = t[1]; s[9] = t[5]; s[13] = t[9];
    s[2] = t[10]; s[6] = t[14]; s[10] = t[2]; s[14] = t[6];
    s[3] = t[7]; s[7] = t[11]; s[11] = t[15]; s[15] = t[3];
}

fn inv_sub_bytes(s: &mut [u8; 16]) {
    for b in s.iter_mut() {
        *b = INV_SBOX[*b as usize];
    }
}

fn inv_mix_columns(s: &mut [u8; 16]) {
    for c in 0..4 {
        let i = c * 4;
        let (a0, a1, a2, a3) = (s[i], s[i + 1], s[i + 2], s[i + 3]);
        s[i] = gf_mul(a0, 14) ^ gf_mul(a1, 11) ^ gf_mul(a2, 13) ^ gf_mul(a3, 9);
        s[i + 1] = gf_mul(a0, 9) ^ gf_mul(a1, 14) ^ gf_mul(a2, 11) ^ gf_mul(a3, 13);
        s[i + 2] = gf_mul(a0, 13) ^ gf_mul(a1, 9) ^ gf_mul(a2, 14) ^ gf_mul(a3, 11);
        s[i + 3] = gf_mul(a0, 11) ^ gf_mul(a1, 13) ^ gf_mul(a2, 9) ^ gf_mul(a3, 14);
    }
}

/// 解密单个 16 字节块（不含填充处理）。
fn aes128_decrypt_block(block: &[u8; 16], rk: &[[u8; 16]; 11]) -> [u8; 16] {
    let mut s = *block;
    add_round_key(&mut s, &rk[10]);
    for round in (1..10).rev() {
        inv_shift_rows(&mut s);
        inv_sub_bytes(&mut s);
        add_round_key(&mut s, &rk[round]);
        inv_mix_columns(&mut s);
    }
    inv_shift_rows(&mut s);
    inv_sub_bytes(&mut s);
    add_round_key(&mut s, &rk[0]);
    s
}

/// AES-128 CBC 解密 + PKCS#7 去填充（HLS `#EXT-X-KEY:METHOD=AES-128`）。
pub fn aes128_cbc_decrypt(data: &[u8], key: &[u8], iv: &[u8; 16]) -> Result<Vec<u8>, String> {
    if key.len() != 16 {
        return Err("AES-128 密钥长度不是 16 字节".to_string());
    }
    if data.is_empty() || data.len() % 16 != 0 {
        return Err("AES-128 分片长度不是 16 字节的整数倍".to_string());
    }
    let mut key16 = [0u8; 16];
    key16.copy_from_slice(key);
    let rk = expand_key128(&key16);
    let mut out = Vec::with_capacity(data.len());
    let mut prev = *iv;
    for chunk in data.chunks_exact(16) {
        let mut block = [0u8; 16];
        block.copy_from_slice(chunk);
        // CBC 解密：先解密文块，再与上一密文块异或（绝不能先异或再解）。
        let plain = aes128_decrypt_block(&block, &rk);
        for i in 0..16 {
            out.push(plain[i] ^ prev[i]);
        }
        prev = block;
    }
    let pad = *out.last().ok_or_else(|| "AES-128 结果为空".to_string())? as usize;
    if pad == 0 || pad > 16 || pad > out.len() {
        return Err("AES-128 填充不合法".to_string());
    }
    let tail = &out[out.len() - pad..];
    if tail.iter().any(|&b| b as usize != pad) {
        return Err("AES-128 填充校验失败".to_string());
    }
    out.truncate(out.len() - pad);
    Ok(out)
}

/// AES-256 密钥扩展（14 轮，FIPS-197）。供海绵源响应体解密复用同一张 SBOX/RCON 表。
fn expand_key256(key: &[u8; 32]) -> [[u8; 16]; 15] {
    let mut w = [0u8; 240];
    w[..32].copy_from_slice(key);
    for i in 8..60 {
        let prev = [w[(i - 1) * 4], w[(i - 1) * 4 + 1], w[(i - 1) * 4 + 2], w[(i - 1) * 4 + 3]];
        let t = if i % 8 == 0 {
            let r = RCON[i / 8 - 1];
            [
                SBOX[prev[1] as usize] ^ r,
                SBOX[prev[2] as usize],
                SBOX[prev[3] as usize],
                SBOX[prev[0] as usize],
            ]
        } else if i % 8 == 4 {
            [
                SBOX[prev[0] as usize],
                SBOX[prev[1] as usize],
                SBOX[prev[2] as usize],
                SBOX[prev[3] as usize],
            ]
        } else {
            prev
        };
        for j in 0..4 {
            w[i * 4 + j] = w[(i - 8) * 4 + j] ^ t[j];
        }
    }
    let mut rk = [[0u8; 16]; 15];
    for r in 0..15 {
        rk[r].copy_from_slice(&w[r * 16..(r + 1) * 16]);
    }
    rk
}

/// AES-256 单块解密（不含填充处理）。
fn aes256_decrypt_block(block: &[u8; 16], rk: &[[u8; 16]; 15]) -> [u8; 16] {
    let mut s = *block;
    add_round_key(&mut s, &rk[14]);
    for round in (1..14).rev() {
        inv_shift_rows(&mut s);
        inv_sub_bytes(&mut s);
        add_round_key(&mut s, &rk[round]);
        inv_mix_columns(&mut s);
    }
    inv_shift_rows(&mut s);
    inv_sub_bytes(&mut s);
    add_round_key(&mut s, &rk[0]);
    s
}

/// AES-256-CBC 解密，不做 PKCS#7 去填充（海绵源响应体首块前缺一个 `{`，
/// 解密后由调用方按 `{...}` 截取，对齐上游 `HymsNative.decryptApiBody`）。
pub fn aes256_cbc_decrypt_raw(data: &[u8], key: &[u8; 32], iv: &[u8; 16]) -> Vec<u8> {
    let rk = expand_key256(key);
    let mut out = Vec::with_capacity(data.len());
    let mut prev = *iv;
    for chunk in data.chunks_exact(16) {
        let mut block = [0u8; 16];
        block.copy_from_slice(chunk);
        let plain = aes256_decrypt_block(&block, &rk);
        for i in 0..16 {
            out.push(plain[i] ^ prev[i]);
        }
        prev = block;
    }
    out
}

fn iv_for(seg: &HlsSegment) -> Result<[u8; 16], String> {
    if let Some(hex) = seg.iv_hex.as_deref() {
        let raw = hex_decode(hex).ok_or_else(|| format!("HLS IV 不是合法十六进制：{hex}"))?;
        if raw.len() != 16 {
            return Err("HLS IV 长度不是 16 字节".to_string());
        }
        let mut iv = [0u8; 16];
        iv.copy_from_slice(&raw);
        return Ok(iv);
    }
    let mut iv = [0u8; 16];
    iv[8..16].copy_from_slice(&seg.sequence.to_be_bytes());
    Ok(iv)
}

// ============================================================
// 续传状态与 HTTP
// ============================================================

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct HlsResume {
    /// 上游 `DownloadResume.hlsFingerprint`，兼容旧版 `fingerprint` 键。
    #[serde(rename = "hlsFingerprint", alias = "fingerprint")]
    fingerprint: String,
    completed_segments: usize,
    completed_bytes: u64,
}

fn resume_path(dir: &Path, key: &str) -> PathBuf {
    dir.join(format!("{key}.hls.json"))
}

fn load_resume(dir: &Path, key: &str) -> Option<HlsResume> {
    let raw = fs::read_to_string(resume_path(dir, key)).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_resume(dir: &Path, key: &str, resume: &HlsResume) {
    if let Ok(text) = serde_json::to_string(resume) {
        let _ = fs::write(resume_path(dir, key), text);
    }
}

fn clear_resume(dir: &Path, key: &str) {
    let _ = fs::remove_file(resume_path(dir, key));
}

fn build_request(url: &str, headers: &HashMap<String, String>) -> reqwest::RequestBuilder {
    let mut req = client().get(url);
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("host")
            || k.eq_ignore_ascii_case("content-length")
            || k.eq_ignore_ascii_case("range")
        {
            continue;
        }
        req = req.header(k.as_str(), v.as_str());
    }
    req
}

async fn fetch_limited(url: &str, headers: &HashMap<String, String>, limit: u64, range: Option<&str>) -> Result<Vec<u8>, String> {
    let mut req = build_request(url, headers);
    if let Some(r) = range {
        req = req.header("Range", r);
    }
    let resp = req.send().await.map_err(|e| format!("network: {e}"))?;
    let status = resp.status();
    if !status.is_success() && status != reqwest::StatusCode::PARTIAL_CONTENT {
        return Err(format!("http: HTTP {}", status.as_u16()));
    }
    use futures::StreamExt;
    let mut stream = resp.bytes_stream();
    let mut out = Vec::new();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| format!("network: {e}"))?;
        if out.len() as u64 + bytes.len() as u64 > limit {
            return Err("响应超过 HLS 下载大小上限".to_string());
        }
        out.extend_from_slice(&bytes);
    }
    Ok(out)
}

async fn fetch_text(url: &str, headers: &HashMap<String, String>) -> Result<String, String> {
    let bytes = fetch_limited(url, headers, MAX_PLAYLIST_BYTES, None).await?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// 运行 HLS 点播下载。由 `download::start` 在后台 tokio 任务中调用。
pub async fn download_hls(
    app: AppHandle,
    id: String,
    url: String,
    title: String,
    headers: HashMap<String, String>,
    flag: Arc<AtomicU8>,
    dir: PathBuf,
    key: String,
) -> Result<(), String> {
    let result = download_hls_inner(app, id.clone(), url, title, headers, flag, dir, key).await;
    finish(&id);
    result
}

async fn download_hls_inner(
    app: AppHandle,
    id: String,
    url: String,
    title: String,
    headers: HashMap<String, String>,
    flag: Arc<AtomicU8>,
    dir: PathBuf,
    key: String,
) -> Result<(), String> {
    let report_err = |code: &str, msg: &str, received: u64, total: u64, part: &str, stage: &str| {
        report_stage_fingerprint(&app, &id, &title, "failed", code, received, total, part, stage, "", "");
        msg.to_string()
    };

    // 1. 拉取主清单或媒体清单。
    let mut media_url = url.clone();
    let mut text = match fetch_text(&media_url, &headers).await {
        Ok(t) => t,
        Err(e) => {
            let code = if e.starts_with("http:") { "http" } else { "network" };
            return Err(report_err(code, &e, 0, 0, "", "读取 HLS 清单"));
        }
    };
    if is_hls_master_playlist(&text) {
        match pick_hls_variant(&text, &media_url) {
            Some(variant) => {
                media_url = variant;
                text = match fetch_text(&media_url, &headers).await {
                    Ok(t) => t,
                    Err(e) => {
                        let code = if e.starts_with("http:") { "http" } else { "network" };
                        return Err(report_err(code, &e, 0, 0, "", "读取码率清单"));
                    }
                };
            }
            None => return Err(report_err("unsupportedFormat", "HLS 主清单里没有可用码率", 0, 0, "", "解析清单")),
        }
    }
    if flag.load(Ordering::Relaxed) != 0 {
        return Ok(());
    }
    if is_hls_live_playlist(&text) {
        return Err(report_err("unsupportedLive", "直播或未结束的 HLS 清单不支持下载", 0, 0, "", "检查清单"));
    }
    let playlist = match parse_hls_media_playlist(&text, &media_url) {
        Ok(p) => p,
        Err(e) => return Err(report_err("unsupportedFormat", &e, 0, 0, "", "解析清单")),
    };
    if playlist.segments.is_empty() {
        return Err(report_err("unsupportedFormat", "HLS 清单里没有分片", 0, 0, "", "解析清单"));
    }
    let total_segments = playlist.segments.len();
    let fingerprint = hls_playlist_fingerprint(&playlist);
    let ext = if playlist.init_uri.is_some() { "mp4" } else { "ts" };
    let part = dir.join(format!("{key}.part"));
    let final_path = dir.join(format!("{key}.{ext}"));
    let part_str = part.to_string_lossy().into_owned();
    let final_str = final_path.to_string_lossy().into_owned();

    // 2. 指纹一致才允许续传，否则丢弃旧 .part 安全重下。
    let mut completed = 0usize;
    let mut received = 0u64;
    if let Some(resume) = load_resume(&dir, &key) {
        if resume.fingerprint == fingerprint && resume.completed_segments <= total_segments {
            let actual = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
            if actual >= resume.completed_bytes {
                if actual > resume.completed_bytes {
                    if let Ok(f) = OpenOptions::new().write(true).open(&part) {
                        let _ = f.set_len(resume.completed_bytes);
                    }
                }
                completed = resume.completed_segments;
                received = resume.completed_bytes;
            }
        }
    }
    if completed == 0 {
        let _ = fs::remove_file(&part);
        clear_resume(&dir, &key);
    }
    let stage = |done: usize| format!("下载分片 {done}/{total_segments}");
    report_stage_fingerprint(&app, &id, &title, "downloading", "", received, 0, &part_str, &stage(completed), "", &fingerprint);

    let mut file = match if completed > 0 {
        OpenOptions::new().append(true).open(&part)
    } else {
        File::create(&part)
    } {
        Ok(f) => f,
        Err(e) => return Err(report_err("diskFull", &e.to_string(), received, 0, &part_str, &stage(completed))),
    };

    // 3. 初始化段（fMP4）。
    if completed == 0 {
        if let Some(init_uri) = playlist.init_uri.as_deref() {
            let init = match fetch_limited(init_uri, &headers, 16 * 1024 * 1024, None).await {
                Ok(b) => b,
                Err(e) => {
                    drop(file);
                    let code = if e.starts_with("http:") { "http" } else { "network" };
                    return Err(report_err(code, &e, received, 0, &part_str, &stage(completed)));
                }
            };
            if let Err(e) = file.write_all(&init).and_then(|_| file.flush()) {
                drop(file);
                return Err(report_err("diskFull", &e.to_string(), received, 0, &part_str, &stage(completed)));
            }
            received += init.len() as u64;
        }
    }
    let mut last_persisted = received;
    let mut keys: HashMap<String, Vec<u8>> = HashMap::new();

    for idx in completed..total_segments {
        let ctrl = flag.load(Ordering::Relaxed);
        if ctrl != 0 {
            drop(file);
            save_resume(&dir, &key, &HlsResume {
                fingerprint: fingerprint.clone(),
                completed_segments: idx,
                completed_bytes: last_persisted,
            });
            let (st, code) = if ctrl == 2 { ("cancelled", "cancelled") } else { ("paused", "paused") };
            report_stage_fingerprint(&app, &id, &title, st, code, last_persisted, 0, &part_str, &stage(idx), "", &fingerprint);
            return Ok(());
        }
        let seg = &playlist.segments[idx];
        let range = seg.range.as_ref().map(|r| r.value());
        let mut data = match fetch_limited(&seg.url, &headers, 64 * 1024 * 1024, range.as_deref()).await {
            Ok(d) => d,
            Err(e) => {
                drop(file);
                let _ = OpenOptions::new().write(true).open(&part).and_then(|f| f.set_len(last_persisted));
                save_resume(&dir, &key, &HlsResume {
                    fingerprint: fingerprint.clone(),
                    completed_segments: idx,
                    completed_bytes: last_persisted,
                });
                let code = if e.starts_with("http:") { "http" } else { "network" };
                return Err(report_err(code, &e, last_persisted, 0, &part_str, &stage(idx)));
            }
        };
        if let Some(key_uri) = seg.key_uri.as_deref() {
            if !keys.contains_key(key_uri) {
                match fetch_limited(key_uri, &headers, MAX_KEY_BYTES, None).await {
                    Ok(k) => { keys.insert(key_uri.to_string(), k); }
                    Err(e) => {
                        drop(file);
                        let _ = OpenOptions::new().write(true).open(&part).and_then(|f| f.set_len(last_persisted));
                        save_resume(&dir, &key, &HlsResume {
                            fingerprint: fingerprint.clone(),
                            completed_segments: idx,
                            completed_bytes: last_persisted,
                        });
                        let code = if e.starts_with("http:") { "http" } else { "network" };
                        return Err(report_err(code, &e, last_persisted, 0, &part_str, &stage(idx)));
                    }
                }
            }
            if let Some(k) = keys.get(key_uri) {
                match iv_for(seg).and_then(|iv| aes128_cbc_decrypt(&data, k, &iv)) {
                    Ok(plain) => data = plain,
                    Err(e) => {
                        drop(file);
                        let _ = OpenOptions::new().write(true).open(&part).and_then(|f| f.set_len(last_persisted));
                        return Err(report_err("other", &e, last_persisted, 0, &part_str, &stage(idx)));
                    }
                }
            }
        }
        if let Err(e) = file.write_all(&data).and_then(|_| file.flush()) {
            drop(file);
            let _ = OpenOptions::new().write(true).open(&part).and_then(|f| f.set_len(last_persisted));
            return Err(report_err("diskFull", &e.to_string(), last_persisted, 0, &part_str, &stage(idx)));
        }
        received += data.len() as u64;
        last_persisted = received;
        let done = idx + 1;
        report_stage_fingerprint(&app, &id, &title, "downloading", "", received, 0, &part_str, &stage(done), "", &fingerprint);
        save_resume(&dir, &key, &HlsResume {
            fingerprint: fingerprint.clone(),
            completed_segments: done,
            completed_bytes: last_persisted,
        });
    }
    drop(file);

    if flag.load(Ordering::Relaxed) != 0 {
        return Ok(());
    }
    if fs::metadata(&part).map(|m| m.len()).unwrap_or(0) != last_persisted {
        return Err(report_err("incomplete", "HLS 合并文件长度异常，可重试续传", last_persisted, 0, &part_str, "校验文件"));
    }
    let digest = {
        use std::io::Read;
        let mut hasher = Sha256::new();
        if let Ok(mut f) = File::open(&part) {
            let mut buf = [0u8; 64 * 1024];
            while let Ok(n) = f.read(&mut buf) {
                if n == 0 { break; }
                hasher.update(&buf[..n]);
            }
        }
        hex_encode(&hasher.finalize())
    };
    clear_resume(&dir, &key);
    if final_path.exists() {
        let _ = fs::remove_file(&final_path);
    }
    if let Err(e) = fs::rename(&part, &final_path) {
        return Err(report_err("other", &e.to_string(), last_persisted, 0, &part_str, "写入目标"));
    }
    report_stage_fingerprint(&app, &id, &title, "completed", "", last_persisted, last_persisted, &final_str, "已完成", &digest, &fingerprint);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hls_attribute_handles_quoted_and_plain() {
        let line = "#EXT-X-STREAM-INF:BANDWIDTH=1280000,CODECS=\"avc1.42E01E,mp4a.40.2\",RESOLUTION=1280x720";
        assert_eq!(hls_attribute(line, "BANDWIDTH").as_deref(), Some("1280000"));
        assert_eq!(hls_attribute(line, "CODECS").as_deref(), Some("avc1.42E01E,mp4a.40.2"));
        assert_eq!(hls_attribute(line, "RESOLUTION").as_deref(), Some("1280x720"));
        assert_eq!(hls_attribute(line, "URI"), None);
    }

    #[test]
    fn master_variant_picks_highest_bandwidth() {
        let text = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=800000\nlow.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=2400000\nhigh.m3u8\n";
        assert_eq!(
            pick_hls_variant(text, "https://example.com/live/index.m3u8").as_deref(),
            Some("https://example.com/live/high.m3u8")
        );
    }

    #[test]
    fn media_playlist_parses_range_key_map_and_fingerprint() {
        let text = "#EXTM3U\n#EXT-X-VERSION:7\n#EXT-X-MEDIA-SEQUENCE:5\n#EXT-X-MAP:URI=\"init.mp4\"\n#EXT-X-KEY:METHOD=AES-128,URI=\"key.bin\",IV=0x000102030405060708090a0b0c0d0e0f\n#EXT-X-BYTERANGE:1000@0\nseg0.m4s\n#EXT-X-BYTERANGE:1200\nseg1.m4s\n#EXT-X-ENDLIST\n";
        let p = parse_hls_media_playlist(text, "https://example.com/v/media.m3u8").unwrap();
        assert_eq!(p.segments.len(), 2);
        assert_eq!(p.segments[0].sequence, 5);
        assert_eq!(p.segments[0].range.as_ref().unwrap().value(), "bytes=0-999");
        assert_eq!(p.segments[1].sequence, 6);
        assert_eq!(p.segments[1].range.as_ref().unwrap().value(), "bytes=1000-2199");
        assert_eq!(p.init_uri.as_deref(), Some("https://example.com/v/init.mp4"));
        assert!(!is_hls_live_playlist(text));
        assert_eq!(hls_playlist_fingerprint(&p).len(), 64);
        let mut p2 = p.clone();
        p2.segments[1].range.as_mut().unwrap().length += 1;
        assert_ne!(hls_playlist_fingerprint(&p), hls_playlist_fingerprint(&p2));
    }

    #[test]
    fn aes128_block_matches_fips197_vector() {
        // FIPS-197 附录 C：AES-128 单块解密标准向量。
        let key: [u8; 16] = [
            0x00,0x01,0x02,0x03,0x04,0x05,0x06,0x07,0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x0e,0x0f,
        ];
        let ct: [u8; 16] = [
            0x69,0xc4,0xe0,0xd8,0x6a,0x7b,0x04,0x30,0xd8,0xcd,0xb7,0x80,0x70,0xb4,0xc5,0x5a,
        ];
        let rk = expand_key128(&key);
        assert_eq!(
            aes128_decrypt_block(&ct, &rk),
            [0x00,0x11,0x22,0x33,0x44,0x55,0x66,0x77,0x88,0x99,0xaa,0xbb,0xcc,0xdd,0xee,0xff]
        );
    }

    #[test]
    fn aes128_cbc_decrypts_standard_pkcs7_vector() {
        // 标准 AES-128-CBC + PKCS#7 向量（.NET AesManaged 生成），覆盖双块链与去填充。
        let key = hex_decode("2b7e151628aed2a6abf7158809cf4f3c").unwrap();
        let iv = hex_decode("000102030405060708090a0b0c0d0e0f").unwrap();
        let ct = hex_decode("2582b0b79739a80945c65dbd2db8e824bb9c38bbe5d694e74a452e23ab76938d").unwrap();
        let mut iv16 = [0u8; 16];
        iv16.copy_from_slice(&iv);
        assert_eq!(
            aes128_cbc_decrypt(&ct, &key, &iv16).unwrap(),
            b"hello hls aes-128 cbc payload!!"
        );
    }

    #[test]
    fn unsupported_encryption_is_rejected() {
        let text = "#EXTM3U\n#EXT-X-KEY:METHOD=SAMPLE-AES,URI=\"k.bin\"\nseg.ts\n#EXT-X-ENDLIST\n";
        assert!(parse_hls_media_playlist(text, "https://example.com/a.m3u8").is_err());
    }
}
