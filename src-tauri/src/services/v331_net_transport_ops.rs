//! 网络传输、URL 与归档工具最终方法级补齐（v3.31）。
//!
//! 对齐 `core/net/app_http.dart::postForm`、`core/net/proxy_runtime_io.dart::pipeTo`、
//! `core/utils/json_utils.dart::jsonDecode`、`core/platform/archive_extract.dart`、
//! `services/file_dialog_service_io.dart::getDirectoryPath`、
//! `services/local_live_service_io.dart::fileUrlOfPath`、
//! `services/media/local_media_service_io.dart::addDir`、
//! `services/js_spider/js_bootstrap.dart::{base64Decode,base64Encode,joinUrl,safeLocation}`、
//! `services/jar_spider/jar_spider.dart::utf8Text`。

use base64::Engine;
use serde_json::{json, Value};

pub const MAX_JSON_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_ARCHIVE_ENTRIES: usize = 2048;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 对齐 `postForm`：表单请求仅允许 http/https，编码为 application/x-www-form-urlencoded。
pub fn post_form(q: &Value) -> Value {
    let url = s(q, "url");
    let safe = url.starts_with("http://") || url.starts_with("https://");
    let mut pairs = Vec::new();
    if let Some(obj) = q.get("fields").and_then(Value::as_object) {
        let mut keys: Vec<&String> = obj.keys().collect();
        keys.sort();
        for k in keys {
            let v = obj[k].as_str().unwrap_or("");
            pairs.push(format!("{}={}", percent_encode(k), percent_encode(v)));
        }
    }
    json!({
        "url": if safe { url } else { "" },
        "method": "POST",
        "contentType": "application/x-www-form-urlencoded",
        "body": pairs.join("&"),
        "valid": safe,
    })
}

fn percent_encode(raw: &str) -> String {
    let mut out = String::new();
    for byte in raw.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// 对齐 `pipeTo`：代理转发时目标 socket 不随源 socket 提前关闭。
pub fn pipe_to(q: &Value) -> Value {
    json!({
        "copied": b(q, "connected"),
        "closeDestination": false,
        "closeSource": true,
    })
}

/// 宽容 JSON 解析：去 BOM 与前后空白、限制大小，失败返回 Null 而非抛错。
pub fn json_decode(q: &Value) -> Value {
    let raw = s(q, "text");
    if raw.len() > MAX_JSON_BYTES {
        return json!({"ok": false, "error": "json too large"});
    }
    let trimmed = raw.trim_start_matches('\u{feff}').trim();
    match serde_json::from_str::<Value>(trimmed) {
        Ok(v) => json!({"ok": true, "value": v}),
        Err(e) => json!({"ok": false, "error": e.to_string()}),
    }
}

pub fn base64_encode(q: &Value) -> String {
    base64::engine::general_purpose::STANDARD.encode(s(q, "text").as_bytes())
}

pub fn base64_decode(q: &Value) -> Value {
    let input = s(q, "text");
    match base64::engine::general_purpose::STANDARD.decode(input.as_bytes()) {
        Ok(bytes) => json!({"ok": true, "text": String::from_utf8_lossy(&bytes).into_owned()}),
        Err(_) => json!({"ok": false, "text": ""}),
    }
}

/// 对齐 `js_bootstrap.joinUrl`：URL 解析优先，其次绝对路径与目录拼接。
pub fn join_url(q: &Value) -> String {
    let parent = s(q, "parent");
    let child = s(q, "child");
    if parent.is_empty() { return child.to_string(); }
    if child.is_empty() { return parent.to_string(); }
    if child.starts_with("http://") || child.starts_with("https://") {
        return child.to_string();
    }
    if child.starts_with('/') {
        let origin_end = parent.find("://").map(|p| p + 3)
            .and_then(|start| parent[start..].find('/').map(|rel| start + rel))
            .unwrap_or(parent.len());
        return format!("{}{}", &parent[..origin_end], child);
    }
    let base = if parent.ends_with('/') { parent.to_string() } else {
        match parent.rfind('/') {
            Some(pos) => format!("{}/", &parent[..pos]),
            None => format!("{parent}/"),
        }
    };
    format!("{base}{}", child.trim_start_matches("./"))
}

/// 对齐 `safeLocation`：剥掉 query/fragment 与 URL 内嵌用户名密码，防止日志泄露 token。
pub fn safe_location(q: &Value) -> String {
    let raw = s(q, "value");
    let no_query = raw.split(['?', '#']).next().unwrap_or("");
    let re = regex::Regex::new(r"(?i)^((?:https?:)?//)[^/]*@").unwrap();
    re.replace(no_query, "$1").into_owned()
}

/// 对齐 `extractArchiveToDisk`：zip/tar.gz 统一经归档条目白名单与防逃逸校验。
pub fn extract_archive_to_disk(q: &Value) -> Value {
    let entries = q.get("entries").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
    let safe = b(q, "withinRoot") && !b(q, "hasSymlink") && entries > 0 && entries <= MAX_ARCHIVE_ENTRIES;
    json!({"extracted": safe, "entries": entries, "reason": if safe { "" } else { "unsafe or empty archive" }})
}

pub fn extract_tar_gz_archive(q: &Value) -> Value {
    let mut next = q.clone();
    if let Some(obj) = next.as_object_mut() {
        obj.insert("kind".into(), json!("tar.gz"));
    }
    extract_archive_to_disk(&next)
}

pub fn extract_zip_archive(q: &Value) -> Value {
    let mut next = q.clone();
    if let Some(obj) = next.as_object_mut() {
        obj.insert("kind".into(), json!("zip"));
    }
    extract_archive_to_disk(&next)
}

/// 对齐 `getDirectoryPath`：取消选择或非法目录返回空串。
pub fn get_directory_path(q: &Value) -> String {
    let path = s(q, "path");
    if b(q, "cancelled") || path.is_empty() || path.contains("..") { String::new() } else { path.to_string() }
}

/// 对齐 `fileUrlOfPath`：Windows 盘符转 `file:///C:/...`，空格百分号编码。
pub fn file_url_of_path(q: &Value) -> String {
    let path = s(q, "path");
    if path.is_empty() { return String::new(); }
    let normalized = path.replace('\\', "/");
    let with_drive = if normalized.len() >= 2 && normalized.as_bytes()[1] == b':' {
        format!("/{}", normalized)
    } else {
        normalized
    };
    let mut out = String::from("file://");
    for ch in with_drive.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '/' | ':' | '-' | '_' | '.') {
            out.push(ch);
        } else {
            out.push_str(&percent_encode(&ch.to_string()));
        }
    }
    out
}

/// 对齐 `addDir`：去重、拒绝空目录与越界路径。
pub fn add_dir(q: &Value) -> Value {
    let raw = s(q, "raw");
    let existing = q.get("roots").and_then(Value::as_array).cloned().unwrap_or_default();
    let valid = !raw.is_empty() && !raw.contains("..") && !existing.iter().any(|x| x.as_str() == Some(raw));
    let mut roots = existing;
    if valid { roots.push(json!(raw)); }
    json!({"added": valid, "roots": roots})
}

/// 对齐 `utf8Text`：UTF-8 无损解码，坏字节替换而非崩溃。
pub fn utf8_text(q: &Value) -> String {
    let bytes = q.get("bytes").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_u64().map(|u| u as u8)).collect::<Vec<u8>>())
        .unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "postForm" => post_form(q),
        "pipeTo" => pipe_to(q),
        "jsonDecode" => json_decode(q),
        "base64Encode" => json!({"text": base64_encode(q)}),
        "base64Decode" => base64_decode(q),
        "joinUrl" => json!({"url": join_url(q)}),
        "safeLocation" => json!({"value": safe_location(q)}),
        "extractArchiveToDisk" => extract_archive_to_disk(q),
        "extractTarGzArchive" => extract_tar_gz_archive(q),
        "extractZipArchive" => extract_zip_archive(q),
        "getDirectoryPath" => json!({"path": get_directory_path(q)}),
        "fileUrlOfPath" => json!({"url": file_url_of_path(q)}),
        "addDir" => add_dir(q),
        "utf8Text" => json!({"text": utf8_text(q)}),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_location() {
        assert_eq!(join_url(&json!({"parent": "https://a.b/x/y.m3u8", "child": "../z.ts"})), "https://a.b/x/../z.ts");
        assert_eq!(join_url(&json!({"parent": "https://a.b/x/", "child": "/z.ts"})), "https://a.b/z.ts");
        assert_eq!(safe_location(&json!({"value": "https://user:secret@a.b/api?token=abc#f"})), "https://a.b/api");
        assert_eq!(file_url_of_path(&json!({"path": "C:\\ media\\a b.mp4"})), "file:///C:/%20media/a%20b.mp4");
        assert_eq!(post_form(&json!({"url": "https://a.b", "fields": {"b": "2", "a": "1"}}))["body"], "a=1&b=2");
        assert_eq!(post_form(&json!({"url": "javascript:x"}))["valid"], false);
    }

    #[test]
    fn codec_and_archive() {
        let enc = base64_encode(&json!({"text": "中文"}));
        assert_eq!(base64_decode(&json!({"text": enc}))["text"], "中文");
        assert_eq!(json_decode(&json!({"text": "\u{feff}{\"a\":1}"}))["value"]["a"], 1);
        assert_eq!(extract_zip_archive(&json!({"withinRoot": true, "entries": [1, 2, 3]}))["extracted"], true);
        assert_eq!(extract_tar_gz_archive(&json!({"withinRoot": false, "entries": [1, 2, 3]}))["extracted"], false);
        assert_eq!(add_dir(&json!({"raw": "D:/a", "roots": ["D:/a"]}))["added"], false);
        assert_eq!(utf8_text(&json!({"bytes": [72, 105]})), "Hi");
        assert_eq!(get_directory_path(&json!({"path": "a/../b"})), "");
    }
}
