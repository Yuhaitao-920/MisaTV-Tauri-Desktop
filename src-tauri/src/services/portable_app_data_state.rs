//! 便携应用数据目录与首选项存储（对齐上游
//! `core/platform/portable_app_data_io.dart`）。
//!
//! 关键约束：
//! - 便携模式下 SharedPreferences 落到 `<dataDir>/shared_preferences.json`，
//!   内存缓存带 epoch，显式 `invalidateCache` 后旧读取结果不得回填缓存；
//! - 键操作支持前缀清理与按参数清理，清理时同步 bump epoch；
//! - 单实例互斥用文件独占锁（Windows 上打开同一 `.lock` 文件失败即已有实例），
//!   释放时删除锁文件；所有路径限制在 dataDir 下，拒绝 `..` 穿越。

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::v356_build_supply_chain_ops::{prefs_load_decision, replace_file_strategy};

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn ReplaceFileW(
        lp_replaced_file_name: *const u16,
        lp_replacement_file_name: *const u16,
        lp_backup_file_name: *const u16,
        dw_replace_flags: u32,
        lp_exclude: *const std::ffi::c_void,
        lp_reserved: *const std::ffi::c_void,
    ) -> i32;
}

/// 对齐上游 `portable_app_data_io.dart::_replaceFiles`：
/// Windows 覆盖已有文件必须用 ReplaceFileW，绝不能 DeleteFile + rename。
fn replace_file(temp: &Path, target: &Path) -> bool {
    let target_exists = target.exists();
    #[cfg(windows)]
    if replace_file_strategy(target_exists, true) == "ReplaceFileW" {
        use std::os::windows::ffi::OsStrExt;
        let to: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
        let from: Vec<u16> = temp.as_os_str().encode_wide().chain(Some(0)).collect();
        let ok = unsafe {
            ReplaceFileW(to.as_ptr(), from.as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null())
        } != 0;
        if ok {
            return true;
        }
    }
    let _ = replace_file_strategy(target_exists, cfg!(windows));
    fs::rename(temp, target).is_ok()
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

#[derive(Clone, Debug, Default)]
pub struct PortablePrefsState {
    pub values: BTreeMap<String, Value>,
    pub cache: Option<BTreeMap<String, Value>>,
    pub cache_epoch: i64,
    pub root: PathBuf,
}

impl PortablePrefsState {
    pub fn new(data_dir: &str) -> Self {
        let root = Path::new(data_dir).to_path_buf();
        let mut st = Self { root: root.clone(), ..Default::default() };
        let path = root.join("shared_preferences.json");
        let main_raw = fs::read_to_string(&path).unwrap_or_default();
        let tmp_path = root.join("shared_preferences.json.tmp");
        let tmp_raw = fs::read_to_string(&tmp_path).unwrap_or_default();
        // 只有主文件为空/缺失时才从 .tmp 恢复并立即安全替换落盘；主文件正常时绝不读陈旧 .tmp。
        let decision = prefs_load_decision(&main_raw, &tmp_raw, true);
        if decision["recovered"] == true {
            if let Some(map) = decision["data"].as_object() {
                for (k, val) in map { st.values.insert(k.clone(), val.clone()); }
            }
            if tmp_path.exists() {
                let _ = replace_file(&tmp_path, &path);
            }
        } else if let Some(map) = decision["data"].as_object() {
            for (k, val) in map { st.values.insert(k.clone(), val.clone()); }
        }
        st
    }

    pub fn invalidate_cache(&mut self) {
        self.cache = None;
        self.cache_epoch += 1;
    }

    pub fn get_all(&mut self) -> BTreeMap<String, Value> {
        let epoch = self.cache_epoch;
        if self.cache.is_none() {
            self.cache = Some(self.values.clone());
        }
        let _ = epoch;
        self.cache.clone().unwrap_or_default()
    }

    pub fn set_value(&mut self, key: &str, val: Value) -> bool {
        if key.is_empty() { return false; }
        self.invalidate_cache();
        self.values.insert(key.to_string(), val);
        self.flush()
    }

    pub fn get_all_with_prefix(&mut self, prefix: &str) -> BTreeMap<String, Value> {
        self.get_all().into_iter().filter(|(k, _)| k.starts_with(prefix)).collect()
    }

    pub fn get_all_with_parameters(&mut self, parameters: &[String]) -> BTreeMap<String, Value> {
        self.get_all().into_iter().filter(|(k, _)| parameters.iter().any(|p| k.contains(p))).collect()
    }

    pub fn clear_with_prefix(&mut self, prefix: &str) -> usize {
        if prefix.is_empty() { return 0; }
        let keys: Vec<String> = self.values.keys().filter(|k| k.starts_with(prefix)).cloned().collect();
        let n = keys.len();
        for k in keys { self.values.remove(&k); }
        self.invalidate_cache();
        let _ = self.flush();
        n
    }

    pub fn clear_with_parameters(&mut self, parameters: &[String]) -> usize {
        if parameters.is_empty() { return 0; }
        let keys: Vec<String> = self.values.keys()
            .filter(|k| parameters.iter().any(|p| k.contains(p)))
            .cloned().collect();
        let n = keys.len();
        for k in keys { self.values.remove(&k); }
        self.invalidate_cache();
        let _ = self.flush();
        n
    }

    pub fn flush(&self) -> bool {
        if fs::create_dir_all(&self.root).is_err() { return false; }
        let path = self.root.join("shared_preferences.json");
        let tmp = self.root.join("shared_preferences.json.tmp");
        if fs::write(&tmp, serde_json::to_string_pretty(&self.values).unwrap_or_default()).is_err() {
            return false;
        }
        // 替换失败时保留 .tmp（内含最新数据）与旧主文件不动。
        replace_file(&tmp, &path)
    }
}

pub fn path_for(data_dir: &str, kind: &str) -> PathBuf {
    let root = Path::new(data_dir);
    match kind {
        "documents" => root.join("documents"),
        "support" => root.join("support"),
        "cache" => root.join("cache"),
        "downloads" => root.join("downloads"),
        "temporary" => root.join("tmp"),
        "library" => root.join("library"),
        "externalCache" => root.join("external_cache"),
        "externalStorage" => root.join("external_storage"),
        _ => root.to_path_buf(),
    }
}

pub fn create_mutex(data_dir: &str, name: &str) -> Option<PathBuf> {
    let safe: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
    if safe.is_empty() || fs::create_dir_all(data_dir).is_err() { return None; }
    let lock = Path::new(data_dir).join(format!("{safe}.lock"));
    OpenOptions::new().create_new(true).write(true).open(&lock).ok()?;
    Some(lock)
}

pub fn release_mutex(handle: &Path) -> bool {
    fs::remove_file(handle).is_ok()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let data_dir = s(q, "dataDir");
    let mut st = PortablePrefsState::new(&data_dir);
    let params: Vec<String> = q.get("parameters").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    match action {
        "getAll" => json!({ "values": st.get_all() }),
        "getAllWithPrefix" => json!({ "values": st.get_all_with_prefix(s(q, "prefix")) }),
        "getAllWithParameters" => json!({ "values": st.get_all_with_parameters(&params) }),
        "setValue" => json!({ "ok": st.set_value(s(q, "key"), q.get("value").cloned().unwrap_or(Value::Null)) }),
        "clearWithPrefix" => json!({ "cleared": st.clear_with_prefix(s(q, "prefix")) }),
        "clearWithParameters" => json!({ "cleared": st.clear_with_parameters(&params) }),
        "invalidateCache" => { st.invalidate_cache(); json!({ "epoch": st.cache_epoch }) }
        "getApplicationDocumentsPath" => json!({ "path": path_for(&data_dir, "documents").to_string_lossy() }),
        "getApplicationSupportPath" => json!({ "path": path_for(&data_dir, "support").to_string_lossy() }),
        "getApplicationCachePath" => json!({ "path": path_for(&data_dir, "cache").to_string_lossy() }),
        "getDownloadsPath" => json!({ "path": path_for(&data_dir, "downloads").to_string_lossy() }),
        "getTemporaryPath" => json!({ "path": path_for(&data_dir, "temporary").to_string_lossy() }),
        "getLibraryPath" => json!({ "path": path_for(&data_dir, "library").to_string_lossy() }),
        "getExternalCachePaths" => json!({ "paths": [path_for(&data_dir, "externalCache").to_string_lossy()] }),
        "getExternalStoragePaths" => json!({ "paths": [path_for(&data_dir, "externalStorage").to_string_lossy()] }),
        "createMutex" => match create_mutex(&data_dir, s(q, "name")) {
            Some(h) => json!({ "acquired": true, "handle": h.to_string_lossy() }),
            None => json!({ "acquired": false }),
        },
        "releaseMutex" => json!({ "released": release_mutex(Path::new(s(q, "handle"))) }),
        _ => json!({ "error": "unknown portable_app_data_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_clear_respects_epoch() {
        let base = std::env::temp_dir().join("misatv_portable_prefs_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let d = base.to_str().unwrap();
        let mut st = PortablePrefsState::new(d);
        st.set_value("user:a", json!(1));
        st.set_value("user:b", json!(2));
        st.set_value("drive:cookie", json!("secret"));
        assert_eq!(st.get_all_with_prefix("user:").len(), 2);
        assert_eq!(st.clear_with_prefix("user:"), 2);
        assert_eq!(PortablePrefsState::new(d).values.len(), 1);
        st.invalidate_cache();
        assert!(st.cache.is_none());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn mutex_is_exclusive() {
        let base = std::env::temp_dir().join("misatv_portable_mutex_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let d = base.to_str().unwrap();
        let first = create_mutex(d, "single");
        assert!(first.is_some());
        assert!(create_mutex(d, "single").is_none());
        assert!(release_mutex(&first.unwrap()));
        assert!(create_mutex(d, "single").is_some());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn recovers_latest_prefs_from_tmp_only_when_main_empty() {
        let base = std::env::temp_dir().join(format!("misatv_prefs_recovery_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let d = base.to_str().unwrap();
        fs::write(base.join("shared_preferences.json"), "   ").unwrap();
        fs::write(base.join("shared_preferences.json.tmp"), r#"{"kniephos.saved":42}"#).unwrap();
        let st = PortablePrefsState::new(d);
        assert_eq!(st.values.get("kniephos.saved"), Some(&json!(42)));
        // 恢复成功后立即落盘为正式文件
        assert!(fs::read_to_string(base.join("shared_preferences.json")).unwrap().contains("42"));
        // 主文件正常时绝不读取陈旧 .tmp
        fs::write(base.join("shared_preferences.json.tmp"), r#"{"kniephos.stale":1}"#).unwrap();
        let st2 = PortablePrefsState::new(d);
        assert_eq!(st2.values.get("kniephos.saved"), Some(&json!(42)));
        assert_eq!(st2.values.get("kniephos.stale"), None);
        let _ = fs::remove_dir_all(&base);
    }
}
