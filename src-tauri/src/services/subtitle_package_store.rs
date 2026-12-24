//! 字幕包缓存落盘规则（对齐上游 `services/subtitle/subtitle_package_store_io.dart`）。
//!
//! - 缓存路径固定为 `<support>/subtitles/cache`，与 `current-*.srt` 同一父目录但单独放 `cache/`，
//!   清「当前字幕」时不会顺手删掉缓存；
//! - 缓存键可能含 `|`、`/`、空格，统一转成安全单文件名；
//! - 支持目录未注入时退化到系统临时目录下的 `misatv_subtitle_cache`；
//! - 落盘失败不影响播放（内存缓存仍然有效）。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// 键可能含 `|`、`/`、空格 —— 统一转成安全文件名。
pub fn file_name_of(key: &str) -> String {
    let safe: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .collect();
    format!("{safe}.json")
}

pub fn cache_dir_path(support_dir: &str) -> PathBuf {
    if support_dir.trim().is_empty() {
        std::env::temp_dir().join("misatv_subtitle_cache")
    } else {
        Path::new(support_dir).join("subtitles").join("cache")
    }
}

fn ensure_dir(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)
}

pub fn read_package_cache(support_dir: &str, key: &str) -> Option<String> {
    let path = cache_dir_path(support_dir).join(file_name_of(key));
    fs::read_to_string(path).ok()
}

/// 落盘失败不影响播放：返回 false 由调用方忽略。
pub fn write_package_cache(support_dir: &str, key: &str, content: &str) -> bool {
    let dir = cache_dir_path(support_dir);
    if ensure_dir(&dir).is_err() {
        return false;
    }
    fs::write(dir.join(file_name_of(key)), content).is_ok()
}

/// 清空缓存目录（供「清除字幕缓存」入口调用）。
pub fn clear_package_cache_files(support_dir: &str) -> bool {
    let dir = cache_dir_path(support_dir);
    if !dir.exists() {
        return true;
    }
    fs::remove_dir_all(&dir).is_ok()
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let support = s("supportDir");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "fileNameOf" => json!({ "fileName": file_name_of(s("key")) }),
        "dirPath" => json!({ "dirPath": cache_dir_path(support).to_string_lossy() }),
        "read" => match read_package_cache(support, s("key")) {
            Some(v) => json!({ "ok": true, "content": v }),
            None => json!({ "ok": false, "content": "" }),
        },
        "write" => json!({ "ok": write_package_cache(support, s("key"), s("content")) }),
        "clear" => json!({ "ok": clear_package_cache_files(support) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_name_is_safe() {
        assert_eq!(file_name_of("a|b/c 1"), "a_b_c_1.json");
        assert_eq!(file_name_of(".."), "...json");
        assert!(!file_name_of("../../evil").contains('/'));
    }

    #[test]
    fn cache_roundtrip_and_clear() {
        let dir = std::env::temp_dir().join(format!("misatv_pkg_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let support = dir.to_string_lossy().to_string();
        assert!(cache_dir_path(&support).ends_with("subtitles/cache"));
        assert!(read_package_cache(&support, "k|1").is_none());
        assert!(write_package_cache(&support, "k|1", r#"{"a":1}"#));
        assert_eq!(read_package_cache(&support, "k|1").as_deref(), Some(r#"{"a":1}"#));
        assert!(clear_package_cache_files(&support));
        assert!(read_package_cache(&support, "k|1").is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
