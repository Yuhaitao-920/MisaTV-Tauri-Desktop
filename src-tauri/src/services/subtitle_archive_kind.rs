//! 字幕压缩包魔数识别与条目提取规则（对齐上游 `services/subtitle/archive.dart`）。
//!
//! - 五种格式按魔数识别：RAR (`Rar!`) / ZIP (`PK`) / GZ (`1f 8b`) / 7Z (`37 7a bc af 27 1c`) / BZ2 (`BZh`)；
//! - ZIP / GZ 走同步路径，RAR / 7Z / BZ2 需异步解包（由上层按 `needsKoni` 分流）；
//! - GZIP 单文件条目名优先取头里的 FNAME（FLG bit3，偏移 10 起，0 结尾），缺失用 `subtitle.srt`；
//! - 目录项与空条目剔除，异常字节返回空数组（绝不抛）。

use std::io::Read;

use flate2::read::GzDecoder;
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    Gz,
    Rar,
    SevenZip,
    Bz2,
}

impl ArchiveKind {
    pub fn label(self) -> &'static str {
        match self {
            ArchiveKind::Zip => "ZIP",
            ArchiveKind::Gz => "GZ",
            ArchiveKind::Rar => "RAR",
            ArchiveKind::SevenZip => "7Z",
            ArchiveKind::Bz2 => "BZ2",
        }
    }

    pub fn needs_koni(self) -> bool {
        !matches!(self, ArchiveKind::Zip | ArchiveKind::Gz)
    }
}

pub fn detect_archive_kind(bytes: &[u8]) -> Option<ArchiveKind> {
    if bytes.len() < 2 {
        return None;
    }
    if bytes.len() >= 4 && bytes[0] == 0x52 && bytes[1] == 0x61 && bytes[2] == 0x72 && bytes[3] == 0x21 {
        return Some(ArchiveKind::Rar);
    }
    if bytes[0] == 0x50 && bytes[1] == 0x4b {
        return Some(ArchiveKind::Zip);
    }
    if bytes[0] == 0x1f && bytes[1] == 0x8b {
        return Some(ArchiveKind::Gz);
    }
    if bytes.len() >= 6
        && bytes[0] == 0x37
        && bytes[1] == 0x7a
        && bytes[2] == 0xbc
        && bytes[3] == 0xaf
        && bytes[4] == 0x27
        && bytes[5] == 0x1c
    {
        return Some(ArchiveKind::SevenZip);
    }
    if bytes.len() >= 3 && bytes[0] == 0x42 && bytes[1] == 0x5a && bytes[2] == 0x68 {
        return Some(ArchiveKind::Bz2);
    }
    None
}

/// gzip 头 FNAME 字段（FLG bit3；偏移 10 起，0 结尾），只取最后一段文件名。
pub fn gz_name(buf: &[u8]) -> Option<String> {
    if buf.len() < 11 || (buf[3] & 0x08) == 0 {
        return None;
    }
    let mut end = 10;
    while end < buf.len() && buf[end] != 0 {
        end += 1;
    }
    if end <= 10 {
        return None;
    }
    let raw = String::from_utf8_lossy(&buf[10..end]).replace('\\', "/");
    let last = raw.rsplit('/').next().unwrap_or("").to_string();
    if last.is_empty() { None } else { Some(last) }
}

fn zip_entries(bytes: &[u8]) -> Vec<Value> {
    let mut out = Vec::new();
    let cursor = std::io::Cursor::new(bytes);
    let mut archive = match zip::ZipArchive::new(cursor) {
        Ok(a) => a,
        Err(_) => return out,
    };
    for i in 0..archive.len() {
        let mut f = match archive.by_index(i) {
            Ok(f) => f,
            Err(_) => continue,
        };
        if f.is_dir() || f.name().ends_with('/') {
            continue;
        }
        let mut data = Vec::new();
        if f.read_to_end(&mut data).is_err() || data.is_empty() {
            continue;
        }
        out.push(json!({ "name": f.name(), "bytes": data }));
    }
    out
}

fn gz_entry(bytes: &[u8]) -> Vec<Value> {
    let mut decoder = GzDecoder::new(bytes);
    let mut data = Vec::new();
    if decoder.read_to_end(&mut data).is_err() || data.is_empty() {
        return Vec::new();
    }
    vec![json!({
        "name": gz_name(bytes).unwrap_or_else(|| "subtitle.srt".to_string()),
        "bytes": data,
    })]
}

/// 同步入口只处理 ZIP / GZ；RAR / 7Z / BZ2 返回 `needsAsync: true` 让上层分流。
pub fn extract_sync(bytes: &[u8]) -> Value {
    let kind = match detect_archive_kind(bytes) {
        Some(k) => k,
        None => return json!({ "kind": "", "needsAsync": false, "entries": [] }),
    };
    if kind.needs_koni() {
        return json!({ "kind": kind.label(), "needsAsync": true, "entries": [] });
    }
    let entries = match kind {
        ArchiveKind::Zip => zip_entries(bytes),
        _ => gz_entry(bytes),
    };
    json!({ "kind": kind.label(), "needsAsync": false, "entries": entries })
}

pub fn handle(q: &Value) -> Value {
    let bytes: Vec<u8> = q
        .get("bytes")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect())
        .unwrap_or_default();
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "detect" => match detect_archive_kind(&bytes) {
            Some(k) => json!({ "kind": k.label(), "needsAsync": k.needs_koni() }),
            None => json!({ "kind": "", "needsAsync": false }),
        },
        "gzName" => json!({ "name": gz_name(&bytes) }),
        "extractSync" => extract_sync(&bytes),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_all_magic_numbers() {
        assert_eq!(detect_archive_kind(&[]), None);
        assert_eq!(detect_archive_kind(b"PK"), Some(ArchiveKind::Zip));
        assert_eq!(detect_archive_kind(&[0x1f, 0x8b]), Some(ArchiveKind::Gz));
        assert_eq!(detect_archive_kind(b"Rar!"), Some(ArchiveKind::Rar));
        assert_eq!(detect_archive_kind(&[0x37, 0x7a, 0xbc, 0xaf, 0x27, 0x1c]), Some(ArchiveKind::SevenZip));
        assert_eq!(detect_archive_kind(b"BZh"), Some(ArchiveKind::Bz2));
        assert!(ArchiveKind::Rar.needs_koni());
        assert!(!ArchiveKind::Zip.needs_koni());
    }

    #[test]
    fn gz_fname_and_placeholder() {
        let mut hdr = vec![0x1f, 0x8b, 0x08, 0x08, 0, 0, 0, 0, 0, 0];
        hdr.extend_from_slice(b"C:\\sub\\movie.srt\0");
        assert_eq!(gz_name(&hdr).as_deref(), Some("movie.srt"));
        let no_name = vec![0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0, 0];
        assert_eq!(gz_name(&no_name), None);
        assert_eq!(extract_sync(&no_name)["entries"], json!([]));
    }

    #[test]
    fn rar_needs_async() {
        assert_eq!(extract_sync(b"Rar!")["needsAsync"], true);
    }
}
