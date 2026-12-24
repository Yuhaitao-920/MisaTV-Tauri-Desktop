//! 本地媒体根目录安全包含判定与稳定根键（对齐 `services/media/media_library_platform_io.dart`）。
//!
//! - 播放前确认文件仍在原目录内，拒绝 `..` 越界与盘符前缀误判（`C:\a` 不能匹配 `C:\ab`）；
//! - Windows / macOS 路径大小写无关，其它平台大小写敏感；
//! - 根键用 FNV-1a 32 位哈希稳定生成 `dir:xxxxxxxx`，标签取目录名（根目录回退「磁盘根目录」）。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn normalize(path: &str) -> String {
    let mut out = String::new();
    let mut parts: Vec<&str> = Vec::new();
    let normalized = path.replace('\\', "/");
    let mut it = normalized.split('/').peekable();
    let mut drive = String::new();
    if let Some(first) = it.peek().copied() {
        if first.len() == 2 && first.as_bytes()[1] == b':' {
            drive = first.to_string();
            it.next();
        }
    }
    for part in it {
        if part.is_empty() || part == "." { continue; }
        if part == ".." {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    if !drive.is_empty() {
        out.push_str(&drive);
        out.push('/');
    } else if path.starts_with('/') || path.starts_with('\\') {
        out.push('/');
    }
    out.push_str(&parts.join("/"));
    out
}

fn fold(path: &str, case_insensitive: bool) -> String {
    if case_insensitive { path.to_lowercase() } else { path.to_string() }
}

pub fn path_within(root: &str, path: &str, case_insensitive: bool) -> bool {
    let r = normalize(root);
    let p = normalize(path);
    if r.is_empty() || p.is_empty() { return false; }
    let r = fold(&r, case_insensitive);
    let p = fold(&p, case_insensitive);
    if r == p { return true; }
    let prefix = if r.ends_with('/') { r } else { format!("{r}/") };
    p.starts_with(&prefix)
}

pub fn root_key(path: &str, case_insensitive: bool) -> String {
    let stable = fold(&normalize(path), case_insensitive);
    let mut hash: u32 = 0x811c_9dc5;
    for ch in stable.chars() {
        let mut buf = [0u8; 4];
        for b in ch.encode_utf8(&mut buf).as_bytes() {
            hash ^= *b as u32;
            hash = hash.wrapping_mul(0x0100_0193);
        }
    }
    format!("dir:{hash:08x}")
}

pub fn root_label(path: &str) -> String {
    let n = normalize(path);
    let base = n.rsplit('/').next().unwrap_or("").trim();
    if base.is_empty() || base.len() == 2 && base.ends_with(':') {
        "磁盘根目录".to_string()
    } else {
        base.to_string()
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let ci = q.get("caseInsensitive").and_then(Value::as_bool).unwrap_or(true);
    match action {
        "pathWithin" => json!({ "within": path_within(s(q, "root"), s(q, "path"), ci) }),
        "rootKey" => json!({ "key": root_key(s(q, "path"), ci) }),
        "rootLabel" => json!({ "label": root_label(s(q, "path")) }),
        "fileReadable" => {
            let path = s(q, "path");
            json!({ "readable": !path.trim().is_empty() && std::path::Path::new(path).is_file() })
        }
        _ => json!({ "error": "unknown media_library_platform_rules action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_within_prevents_sibling_prefix_escape() {
        assert!(path_within("C:\\Media", "C:\\Media\\a\\b.mp4", true));
        assert!(path_within("C:\\Media", "c:\\media\\A.MP4", true));
        assert!(!path_within("C:\\Media", "C:\\Media2\\b.mp4", true));
        assert!(!path_within("C:\\Media", "C:\\Media\\..\\secret.mp4", true));
        assert!(!path_within("", "C:\\a", true));
    }

    #[test]
    fn stable_root_key_and_label() {
        assert_eq!(root_key("C:\\Media", true), root_key("c:\\media\\", true));
        assert!(root_key("C:\\Media", true).starts_with("dir:"));
        assert_eq!(root_label("C:\\Media"), "Media");
        assert_eq!(root_label("C:\\"), "磁盘根目录");
    }
}
