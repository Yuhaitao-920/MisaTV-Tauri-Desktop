//! 对齐上游 `core/platform/portable_app_data_io.dart`：Windows 便携数据目录与单实例锁。
//! 严禁删除已存在的目标目录；只在安全条件下整体改名，否则走「偏好文件优先」逐文件合并。
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const PORTABLE_DATA_DIR_NAME: &str = "userdata";
pub const PREFS_FILE_NAME: &str = "shared_preferences.json";
pub const MIGRATED_MARKER: &str = ".migrated-portable";

pub fn portable_dir_for_exe(exe: &str) -> PathBuf {
    Path::new(exe)
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(PORTABLE_DATA_DIR_NAME)
}

/// 可写探针：创建目录、写 `.write-test`、删除探针文件。
pub fn writable_probe(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write-test");
    if std::fs::write(&probe, b"ok").is_err() {
        return false;
    }
    std::fs::remove_file(&probe).is_ok()
}

/// 迁移决策：绝不删除已存在的目标目录。
pub fn migration_plan(
    from_exists: bool,
    to_exists: bool,
    from_has_prefs: bool,
    to_has_prefs: bool,
    to_empty: bool,
) -> &'static str {
    if !from_exists {
        return "none";
    }
    if !to_exists {
        return "rename";
    }
    if !to_has_prefs && !from_has_prefs && to_empty {
        return "renameIfEmpty";
    }
    "copyMerge"
}

/// 单实例命名互斥体名：对齐上游 `PortablePrefsStore._mutexName`
/// `Local\MisaTV.PortablePrefs.<sha256(rootIdentity)>`；Windows 上 rootIdentity 小写。
pub fn mutex_name_for_dir(dir: &str) -> String {
    let normalized = if cfg!(windows) {
        dir.trim().to_lowercase()
    } else {
        dir.trim().to_string()
    };
    let digest = super::viewer_identity::sha256_hex(&normalized);
    format!("Local\\MisaTV.PortablePrefs.{digest}")
}

pub fn path_provider_map(root: &str) -> Value {
    json!({
        "support": root,
        "cache": Path::new(root).join("cache").to_string_lossy().to_string(),
        "prefs": Path::new(root).join(PREFS_FILE_NAME).to_string_lossy().to_string(),
    })
}

/// 原子替换前置判定：目标存在且备份路径可用才允许 ReplaceFile。
pub fn atomic_replace_allowed(target_exists: bool, backup_path: &str) -> bool {
    target_exists && !backup_path.trim().is_empty()
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "portableDir" => json!({ "dir": portable_dir_for_exe(q.get("exe").and_then(Value::as_str).unwrap_or("")).to_string_lossy() }),
        "writableProbe" => {
            let dir = q.get("dir").and_then(Value::as_str).unwrap_or("");
            json!({ "writable": if dir.is_empty() { false } else { writable_probe(Path::new(dir)) } })
        }
        "migrationPlan" => json!({
            "plan": migration_plan(
                q.get("fromExists").and_then(Value::as_bool).unwrap_or(false),
                q.get("toExists").and_then(Value::as_bool).unwrap_or(false),
                q.get("fromHasPrefs").and_then(Value::as_bool).unwrap_or(false),
                q.get("toHasPrefs").and_then(Value::as_bool).unwrap_or(false),
                q.get("toEmpty").and_then(Value::as_bool).unwrap_or(false),
            )
        }),
        "mutexName" => json!({ "name": mutex_name_for_dir(q.get("dir").and_then(Value::as_str).unwrap_or("")) }),
        "pathMap" => path_provider_map(q.get("dir").and_then(Value::as_str).unwrap_or("")),
        "atomicReplace" => json!({
            "allowed": atomic_replace_allowed(
                q.get("targetExists").and_then(Value::as_bool).unwrap_or(false),
                q.get("backupPath").and_then(Value::as_str).unwrap_or(""),
            )
        }),
        _ => json!({ "error": "unknown portable_app_data action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_dir_from_exe() {
        assert_eq!(portable_dir_for_exe("C:\\Apps\\MisaTV\\MisaTV.exe"), PathBuf::from("C:\\Apps\\MisaTV\\userdata"));
    }

    #[test]
    fn probe_writable_temp_dir() {
        let dir = std::env::temp_dir().join(format!("misatv_portable_test_{}", std::process::id()));
        assert!(writable_probe(&dir));
        assert!(!dir.join(".write-test").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn migration_never_deletes_existing_target() {
        assert_eq!(migration_plan(false, true, false, false, true), "none");
        assert_eq!(migration_plan(true, false, false, false, true), "rename");
        assert_eq!(migration_plan(true, true, false, false, true), "renameIfEmpty");
        assert_eq!(migration_plan(true, true, true, false, true), "copyMerge");
        assert_eq!(migration_plan(true, true, false, true, false), "copyMerge");
    }

    #[test]
    fn mutex_name_stable_and_scoped() {
        let a = mutex_name_for_dir("C:\\Apps\\MisaTV\\userdata");
        assert_eq!(a, mutex_name_for_dir("c:\\apps\\misatv\\USERDATA"));
        assert_ne!(a, mutex_name_for_dir("C:\\Apps\\Other\\userdata"));
        assert!(a.starts_with("Local\\MisaTV.PortablePrefs."));
        assert_eq!(a.len(), "Local\\MisaTV.PortablePrefs.".len() + 64);
    }
}
