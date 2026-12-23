//! DEX 字符串常量预修补（对齐上游 `lib/services/jar_spider/dex_big_string.dart`）。
//!
//! DEX 的 `string_data_item` 没有长度上限，而 class 文件常量池的
//! `CONSTANT_Utf8` 硬上限是 65535 字节。dex2jar 遇到超限常量会抛出
//! `UTF8 string too large` 并把常量池已损坏的 class 写进产物，导致同一份 jar
//! 下所有源一起挂掉。
//!
//! 做法：原地把超限的 `string_data_item` 数据区换成短占位符，尾部填 0；
//! **文件大小、起始偏移、uleb128 字节宽度全部不变**，因此不需要重排任何表项；
//! 改完重算 signature(SHA-1) 与 checksum(Adler-32)。完整内容写入二进制 sidecar，
//! dex2jar 转换完成后交给 `BigStrRepair` 用 StringBuilder 分片拼回。
//! 纯逻辑、无 IO，便于独立自检。

pub const K_DEX_UTF8_LIMIT: usize = 65535;
pub const K_DEX_BIG_STRING_PREFIX: &str = "__KNIEPHOS_BIGSTR_";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DexBigStringHit {
    pub placeholder: String,
    pub value: String,
    pub utf16_size: u32,
}

#[derive(Clone, Debug)]
pub struct DexBigStringPatch {
    pub bytes: Vec<u8>,
    pub hits: Vec<DexBigStringHit>,
}

impl DexBigStringPatch {
    pub fn patched(&self) -> bool {
        !self.hits.is_empty()
    }
}

/// 判断是不是可修补的 DEX（magic = "dex\n"，头部完整）。
pub fn is_dex_patchable(dex: &[u8]) -> bool {
    if dex.len() < 0x70 {
        return false;
    }
    dex[0] == b'd' && dex[1] == b'e' && dex[2] == b'x' && dex[3] == b'\n'
}

fn is_little_endian(dex: &[u8]) -> bool {
    dex[0x28] == 0x12 && dex[0x29] == 0x34 && dex[0x2a] == 0x56 && dex[0x2b] == 0x78
}

fn u32_at(b: &[u8], at: usize, little: bool) -> Option<u32> {
    let s = b.get(at..at.checked_add(4)?)?;
    let arr = [s[0], s[1], s[2], s[3]];
    Some(if little {
        u32::from_le_bytes(arr)
    } else {
        u32::from_be_bytes(arr)
    })
}

fn write_u32_at(b: &mut [u8], at: usize, value: u32, little: bool) {
    let arr = if little {
        value.to_le_bytes()
    } else {
        value.to_be_bytes()
    };
    if let Some(s) = b.get_mut(at..at + 4) {
        s.copy_from_slice(&arr);
    }
}

struct Uleb {
    value: u32,
    next: usize,
    width: usize,
}

fn read_uleb(b: &[u8], offset: usize) -> Option<Uleb> {
    let mut result: u32 = 0;
    let mut shift = 0u32;
    let mut o = offset;
    loop {
        if o >= b.len() || shift > 28 {
            return None;
        }
        let byte = b[o];
        o += 1;
        result |= ((byte & 0x7f) as u32) << shift;
        if byte & 0x80 == 0 {
            break;
        }
        shift += 7;
    }
    Some(Uleb {
        value: result,
        next: o,
        width: o - offset,
    })
}

/// 按固定宽度写回 uleb128（允许非最短形式，解析器只看 continuation 位）。
pub fn write_uleb_padded(b: &mut [u8], at: usize, width: usize, value: u32) {
    let mut v = value;
    for i in 0..width {
        let mut byte = (v & 0x7f) as u8;
        v >>= 7;
        if i != width - 1 {
            byte |= 0x80;
        }
        if let Some(slot) = b.get_mut(at + i) {
            *slot = byte;
        }
    }
}

fn find_nul(b: &[u8], from: usize) -> Option<usize> {
    (from..b.len()).find(|&i| b[i] == 0)
}

/// MUTF-8 解码：BMP 外字符在 DEX 里是两个 3 字节代理项，按码元逐个还原。
pub fn decode_mutf8(b: &[u8], start: usize, end: usize) -> String {
    let mut units: Vec<u16> = Vec::new();
    let mut i = start;
    while i < end {
        let c = b[i];
        if c < 0x80 {
            units.push(c as u16);
            i += 1;
        } else if c & 0xe0 == 0xc0 && i + 1 < end {
            units.push((((c & 0x1f) as u16) << 6) | ((b[i + 1] & 0x3f) as u16));
            i += 2;
        } else if c & 0xf0 == 0xe0 && i + 2 < end {
            units.push(
                (((c & 0x0f) as u16) << 12)
                    | (((b[i + 1] & 0x3f) as u16) << 6)
                    | ((b[i + 2] & 0x3f) as u16),
            );
            i += 3;
        } else {
            units.push(0xfffd);
            i += 1;
        }
    }
    String::from_utf16_lossy(&units)
}

/// 修补 DEX 内所有超过 65535 字节的 UTF8 字符串常量。
pub fn patch_dex_big_strings(dex: &[u8], start_index: usize) -> DexBigStringPatch {
    if !is_dex_patchable(dex) {
        return DexBigStringPatch {
            bytes: dex.to_vec(),
            hits: Vec::new(),
        };
    }
    let little = is_little_endian(dex);
    let (Some(size), Some(off)) = (u32_at(dex, 0x38, little), u32_at(dex, 0x3c, little)) else {
        return DexBigStringPatch {
            bytes: dex.to_vec(),
            hits: Vec::new(),
        };
    };
    let size = size as usize;
    let off = off as usize;
    if size == 0 || off == 0 || off.saturating_add(size.saturating_mul(4)) > dex.len() {
        return DexBigStringPatch {
            bytes: dex.to_vec(),
            hits: Vec::new(),
        };
    }

    let mut out = dex.to_vec();
    let mut hits = Vec::new();
    let mut seq = start_index;
    for i in 0..size {
        let Some(data_off) = u32_at(&out, off + i * 4, little) else {
            continue;
        };
        let data_off = data_off as usize;
        if data_off == 0 || data_off >= out.len() {
            continue;
        }
        let Some(uleb) = read_uleb(&out, data_off) else {
            continue;
        };
        let body_off = uleb.next;
        let Some(end) = find_nul(&out, body_off) else {
            continue;
        };
        let byte_len = end - body_off;
        if byte_len <= K_DEX_UTF8_LIMIT {
            continue;
        }
        let placeholder = format!("{K_DEX_BIG_STRING_PREFIX}{seq}_");
        seq += 1;
        if placeholder.len() >= byte_len {
            continue;
        }
        let full = decode_mutf8(&out, body_off, end);
        write_uleb_padded(&mut out, data_off, uleb.width, placeholder.len() as u32);
        out[body_off..body_off + placeholder.len()].copy_from_slice(placeholder.as_bytes());
        for slot in out[body_off + placeholder.len()..=end].iter_mut() {
            *slot = 0;
        }
        hits.push(DexBigStringHit {
            placeholder,
            value: full,
            utf16_size: uleb.value,
        });
    }
    if hits.is_empty() {
        return DexBigStringPatch {
            bytes: dex.to_vec(),
            hits,
        };
    }
    refresh_signature(&mut out, little);
    DexBigStringPatch { bytes: out, hits }
}

/// sidecar 编码：占位符与完整串都按 UTF-16 码元写（MUTF-8 与 UTF-8 对 U+0000 / 代理对不同）。
pub fn encode_big_string_sidecar(hits: &[DexBigStringHit]) -> Vec<u8> {
    let mut size = 4usize;
    for h in hits {
        size += 4 + h.placeholder.len() * 2 + 4 + h.value.len() * 2;
    }
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(&(hits.len() as u32).to_le_bytes());
    for h in hits {
        write_chars(&mut out, &h.placeholder);
        write_chars(&mut out, &h.value);
    }
    out
}

fn write_chars(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.encode_utf16().count() as u32).to_le_bytes());
    for unit in s.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [
        0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = data.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5a82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for i in 0..5 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

pub fn adler32(b: &[u8], start: usize, end: usize) -> u32 {
    const MOD: u32 = 65521;
    let mut a = 1u32;
    let mut s = 0u32;
    let mut i = start;
    while i < end {
        let chunk = (end - i).min(5552);
        for k in 0..chunk {
            a += b[i + k] as u32;
            s += a;
        }
        a %= MOD;
        s %= MOD;
        i += chunk;
    }
    (s << 16) | a
}

/// 重算 DEX 的 signature（offset 32 起的 SHA-1）与 checksum（offset 12 起的 Adler-32）。
fn refresh_signature(b: &mut [u8], little: bool) {
    let file_size = u32_at(b, 0x20, little).unwrap_or(0) as usize;
    let end = if file_size > 0 && file_size <= b.len() {
        file_size
    } else {
        b.len()
    };
    if end <= 32 {
        return;
    }
    let sig = sha1(&b[32..end]);
    b[12..32].copy_from_slice(&sig);
    let sum = adler32(b, 12, end);
    write_u32_at(b, 8, sum, little);
}

/// 判断 dex2jar 的失败是否就是「超限字符串常量」这一类。
pub fn looks_like_oversized_string_failure(message: &str) -> bool {
    message.contains("UTF8 string too large")
        || message.contains("Unknown constant tag")
        || message.contains("ClassFormatError")
}

pub fn mentions_placeholder(message: &str) -> bool {
    message.contains(K_DEX_BIG_STRING_PREFIX)
}

pub fn describe_big_string_hits(hits: &[DexBigStringHit]) -> String {
    if hits.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = hits
        .iter()
        .map(|h| format!("{} 字符 → 占位符 {}", h.utf16_size, h.placeholder))
        .collect();
    format!("DEX 超限字符串常量 {} 个（{}）", hits.len(), parts.join("；"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_dex() -> Vec<u8> {
        let mut dex = vec![0u8; 0x100];
        dex[0..4].copy_from_slice(b"dex\n");
        dex[4..8].copy_from_slice(b"035\0");
        dex[0x28..0x2c].copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);
        let file_size = dex.len() as u32;
        dex[0x20..0x24].copy_from_slice(&file_size.to_le_bytes());
        dex
    }

    #[test]
    fn patches_oversized_string_and_keeps_size_and_uleb_width() {
        let mut dex = make_dex();
        // 1 个 string_id 指向 dataOff=0x80
        dex[0x38..0x3c].copy_from_slice(&1u32.to_le_bytes());
        dex[0x3c..0x40].copy_from_slice(&0x60u32.to_le_bytes());
        dex[0x60..0x64].copy_from_slice(&0x80u32.to_le_bytes());
        // 70000 字节的 uleb128 需要 3 字节
        let len = 70_000u32;
        dex[0x80] = (len & 0x7f) as u8 | 0x80;
        dex[0x81] = ((len >> 7) & 0x7f) as u8 | 0x80;
        dex[0x82] = ((len >> 14) & 0x7f) as u8;
        dex.resize(0x83 + 70_000 + 1, 0);
        for b in dex[0x83..0x83 + 70_000].iter_mut() {
            *b = b'a';
        }
        let file_size = dex.len() as u32;
        dex[0x20..0x24].copy_from_slice(&file_size.to_le_bytes());
        let patch = patch_dex_big_strings(&dex, 0);
        assert_eq!(patch.hits.len(), 1);
        assert_eq!(patch.bytes.len(), dex.len());
        assert_eq!(patch.bytes[0x80] & 0x80, 0x80);
        assert_eq!(patch.bytes[0x81] & 0x80, 0x80);
        assert_eq!(patch.bytes[0x82] & 0x80, 0);
        assert!(String::from_utf8_lossy(&patch.bytes[0x83..0x83 + K_DEX_BIG_STRING_PREFIX.len()])
            .starts_with(K_DEX_BIG_STRING_PREFIX));
        assert_eq!(patch.bytes[0x83 + 70_000], 0);
        let sidecar = encode_big_string_sidecar(&patch.hits);
        assert_eq!(u32::from_le_bytes(sidecar[0..4].try_into().unwrap()), 1);
        assert_eq!(adler32(&patch.bytes, 12, patch.bytes.len()), u32::from_le_bytes(patch.bytes[8..12].try_into().unwrap()));
    }

    #[test]
    fn small_string_is_untouched() {
        let mut dex = make_dex();
        dex[0x38..0x3c].copy_from_slice(&1u32.to_le_bytes());
        dex[0x3c..0x40].copy_from_slice(&0x60u32.to_le_bytes());
        dex[0x60..0x64].copy_from_slice(&0x80u32.to_le_bytes());
        dex[0x80] = 3;
        dex[0x81..0x84].copy_from_slice(b"abc");
        let patch = patch_dex_big_strings(&dex, 0);
        assert!(!patch.patched());
        assert_eq!(patch.bytes, dex);
    }
}
