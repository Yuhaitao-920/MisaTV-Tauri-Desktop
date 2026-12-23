//! 正在播放的本地资源占用守卫（对齐上游 `services/playback/playback_in_use.dart`
//! + `playback_in_use_storage.dart`）。
//!
//! 下载删除守卫通过本模块拒绝删除正在播放的文件：
//! · 同进程用引用计数（多次播放同一文件不误释放）；
//! · 额外写一份 owner 文件供其它进程/窗口读取；
//! · 播放器保存进度时顺续期，异常退出后最多 2 分钟自动失效。

use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

const TTL_MS: u64 = 120_000;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct OwnerRecord {
    owner: String,
    updated_at: u64,
    paths: Vec<String>,
}

static COUNTS: OnceLock<Mutex<HashMap<String, u32>>> = OnceLock::new();
static OWNER: OnceLock<String> = OnceLock::new();
static OWNER_FILE: OnceLock<Mutex<PathBuf>> = OnceLock::new();

fn counts() -> &'static Mutex<HashMap<String, u32>> {
    COUNTS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn owner_file() -> &'static Mutex<PathBuf> {
    OWNER_FILE.get_or_init(|| Mutex::new(PathBuf::new()))
}

fn owner_id() -> &'static str {
    OWNER.get_or_init(|| {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_micros() as u64)
            .unwrap_or(0);
        format!("w{}-{}", now, std::process::id())
    })
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 规范化路径键：统一斜杠，Windows 下大小写不敏感。
pub fn normalize_path(path: &str) -> String {
    let mut key = path.trim().replace('\\', "/");
    while key.starts_with("//") {
        key.remove(0);
    }
    if cfg!(windows) {
        key = key.to_lowercase();
    }
    key
}

/// 由 Tauri setup 指定 owner 文件路径（通常是 app_data_dir/playback_in_use.json）。
pub fn configure(path: &Path) {
    *owner_file().lock().unwrap_or_else(|e| e.into_inner()) = path.to_path_buf();
    persist();
}

fn read_owner_record() -> Option<OwnerRecord> {
    let path = owner_file().lock().unwrap_or_else(|e| e.into_inner()).clone();
    if path.as_os_str().is_empty() {
        return None;
    }
    let text = fs::read_to_string(path).ok()?;
    let rec: OwnerRecord = serde_json::from_str(&text).ok()?;
    if now_ms().saturating_sub(rec.updated_at) > TTL_MS {
        return None;
    }
    Some(rec)
}

fn persist() {
    let path = owner_file().lock().unwrap_or_else(|e| e.into_inner()).clone();
    if path.as_os_str().is_empty() {
        return;
    }
    let map = counts().lock().unwrap_or_else(|e| e.into_inner());
    let rec = OwnerRecord {
        owner: owner_id().to_string(),
        updated_at: now_ms(),
        paths: map.keys().cloned().collect(),
    };
    drop(map);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string(&rec) {
        let _ = fs::write(path, text);
    }
}

/// 记录开始播放一个本地路径（引用计数 +1）。
pub fn add(path: &str) {
    let key = normalize_path(path);
    if key.is_empty() {
        return;
    }
    {
        let mut map = counts().lock().unwrap_or_else(|e| e.into_inner());
        *map.entry(key).or_insert(0) += 1;
    }
    persist();
}

/// 记录播放结束（引用计数 -1，归零后移除）。
pub fn remove(path: &str) {
    let key = normalize_path(path);
    if key.is_empty() {
        return;
    }
    {
        let mut map = counts().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = map.get_mut(&key) {
            if *n <= 1 {
                map.remove(&key);
            } else {
                *n -= 1;
            }
        }
    }
    persist();
}

/// 播放中续期 owner 文件，避免长时间播放被 2 分钟 TTL 误判为空闲。
pub fn touch() {
    if counts().lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
        return;
    }
    persist();
}

/// 当前所有被占用的路径（含同进程与 owner 文件；过期自动忽略）。
pub fn paths() -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for k in counts().lock().unwrap_or_else(|e| e.into_inner()).keys() {
        set.insert(k.clone());
    }
    if let Some(rec) = read_owner_record() {
        for p in rec.paths {
            set.insert(normalize_path(&p));
        }
    }
    set.into_iter().collect()
}

/// 某路径是否正在播放（下载删除守卫）。
pub fn is_in_use(path: &str) -> bool {
    let key = normalize_path(path);
    if key.is_empty() {
        return false;
    }
    if counts().lock().unwrap_or_else(|e| e.into_inner()).contains_key(&key) {
        return true;
    }
    read_owner_record()
        .map(|rec| rec.paths.iter().any(|p| normalize_path(p) == key))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_unifies_separators_and_case() {
        assert_eq!(normalize_path("C:\\Videos\\A.MP4"), normalize_path("c:/videos/a.mp4"));
    }

    #[test]
    fn refcount_and_ttl_guard() {
        configure(&std::env::temp_dir().join(format!("misatv-playback-in-use-test-{}.json", std::process::id())));
        let p = "D:/media/test.mp4";
        add(p);
        add(p);
        assert!(is_in_use(p));
        remove(p);
        assert!(is_in_use(p));
        remove(p);
        assert!(!is_in_use(p));
        assert!(!paths().contains(&normalize_path(p)));
    }
}
