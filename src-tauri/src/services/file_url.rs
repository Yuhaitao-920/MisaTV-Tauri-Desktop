//! 本地文件 ↔ `file://` URL 双向转换（对齐上游 `core/utils/file_url.dart`）。
//!
//! TVBox 的本地 Python / JAR 源按 `file://` 前缀识别；统一成
//! `file:///C:/dir/%E5%90%8D%E7%A7%B0.py` 形态，空格与中文做百分号编码。
//! 反向解析在 Windows 下还原盘符与反斜杠，解析失败时宽容回退。

use serde_json::{json, Value};

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b':' | b'/' => {
                out.push(*b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            ) {
                out.push(((h << 4) | l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// 本地绝对路径 → `file:///C:/dir/名称.py`。
pub fn file_url_of(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("file://") {
        return trimmed.to_string();
    }
    let mut unix = trimmed.replace('\\', "/");
    // 规范化多余的 `.` / `..` 段，保留盘符。
    if unix.len() >= 2
        && unix.as_bytes()[1] == b':'
        && unix.as_bytes()[0].is_ascii_alphabetic()
    {
        let prefix = unix[..2].to_string();
        unix = format!("{prefix}{}", normalize_segments(&unix[2..]));
    } else {
        let was_abs = unix.starts_with('/');
        unix = normalize_segments(&unix);
        if was_abs && !unix.starts_with('/') {
            unix.insert(0, '/');
        }
    }
    if !unix.starts_with('/') {
        unix.insert(0, '/');
    }
    format!("file://{}", percent_encode(&unix))
}

fn normalize_segments(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    format!("/{}", parts.join("/"))
}

/// `file://` URL → 本地绝对路径（Windows 下还原 `C:\...`）。
pub fn file_path_of(url: &str) -> String {
    let trimmed = url.trim();
    if !trimmed.starts_with("file://") {
        return url.to_string();
    }
    let raw = percent_decode(&trimmed["file://".len()..]);
    let norm = raw.replace('\\', "/");
    let path = norm.strip_prefix('/').unwrap_or(&norm);
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        path.replace('/', "\\")
    } else {
        path.to_string()
    }
}

pub fn inspect(raw: &str) -> Value {
    if raw.trim().starts_with("file://") {
        json!({ "url": raw, "path": file_path_of(raw) })
    } else {
        json!({ "path": raw, "url": file_url_of(raw) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_path_to_file_url_roundtrip() {
        let url = file_url_of(r"C:\Users\测试\site.py");
        assert_eq!(url, "file:///C:/Users/%E6%B5%8B%E8%AF%95/site.py");
        assert_eq!(file_path_of(&url), r"C:\Users\测试\site.py");
    }

    #[test]
    fn normalize_dot_segments() {
        assert_eq!(file_url_of(r"C:\a\b\..\c.py"), "file:///C:/a/c.py");
    }

    #[test]
    fn non_file_input_unchanged() {
        assert_eq!(file_path_of("https://example.com/a.js"), "https://example.com/a.js");
        assert_eq!(file_url_of(""), "");
    }
}
