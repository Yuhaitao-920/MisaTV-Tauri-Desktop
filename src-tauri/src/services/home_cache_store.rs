//! 按源分片的首页 stale-while-revalidate 缓存
//! （对齐上游 `services/home_cache.dart` + `services/home_cache_store_io.dart`）。
//!
//! 与 `home_cache.rs` 的整页冷启动缓存互补：每个源按
//! `md5(profileId\0site.key\0site.api\0site.jar)` 独立落盘，网络失败或预算到点时
//! 用 14 天内的陈旧缓存兜底，成功后刷新；单源上限 200 条 / 4MB，最多留 24 个文件、30 天。
//! 所有读写吞异常，缓存坏了绝不影响正常加载。

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::models::{Vod, VodCategory, VodList};

pub const HOME_CACHE_VERSION: i64 = 1;
pub const HOME_CACHE_TTL_MS: i64 = 14 * 24 * 60 * 60 * 1000;
pub const HOME_CACHE_MAX_ENTRIES: usize = 24;
pub const HOME_CACHE_MAX_ITEMS: usize = 200;
pub const HOME_CACHE_MAX_BYTES: usize = 4 << 20;
pub const HOME_CACHE_MAX_AGE_MS: i64 = 30 * 24 * 60 * 60 * 1000;
pub const HOME_CACHE_CLOCK_SKEW_MS: i64 = 24 * 60 * 60 * 1000;

#[derive(Clone, Debug)]
pub struct HomeCacheEntry {
    pub list: VodList,
    pub saved_at_ms: i64,
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

/// 缓存文件名（不含扩展名）：订阅/站点/api/jar 任一变化都会自然换 key。
pub fn home_cache_key(profile_id: &str, key: &str, api: &str, jar: &str) -> String {
    let raw = format!("{profile_id}\u{0}{key}\u{0}{api}\u{0}{jar}");
    let digest = md5::compute(raw.as_bytes());
    format!("{:x}", digest)
}

fn is_safe_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 64
        && key.bytes().all(|b| b.is_ascii_hexdigit())
}

fn cache_dir(app_dir: &Path) -> PathBuf {
    app_dir.join("home_cache")
}

fn cache_file(app_dir: &Path, key: &str) -> PathBuf {
    cache_dir(app_dir).join(format!("{key}.json"))
}

/// 序列化成缓存文本；存未过滤原始条目，内容过滤留给读取后按当前规则执行。
pub fn encode_home_cache(list: &VodList, saved_at_ms: i64) -> String {
    let items: Vec<&Vod> = list.list.iter().take(HOME_CACHE_MAX_ITEMS).collect();
    let payload = json!({
        "v": HOME_CACHE_VERSION,
        "savedAt": saved_at_ms,
        "classes": list.categories,
        "items": items,
        "page": list.page,
        "pagecount": list.page_count,
        "total": list.list.len(),
        "homeFallback": false,
    });
    payload.to_string()
}

/// 解析缓存文本；坏数据 / 版本不符 / 缺时间戳 / 超期 / 时钟回拨一律返回 None。
pub fn decode_home_cache(text: &str, now: i64) -> Option<HomeCacheEntry> {
    let parsed: Value = serde_json::from_str(text).ok()?;
    let obj = parsed.as_object()?;
    if obj.get("v").and_then(Value::as_i64) != Some(HOME_CACHE_VERSION) {
        return None;
    }
    let saved_at = obj.get("savedAt").and_then(Value::as_i64)?;
    if saved_at <= 0 || saved_at > now + HOME_CACHE_CLOCK_SKEW_MS {
        return None;
    }
    if now - saved_at > HOME_CACHE_TTL_MS {
        return None;
    }
    let raw_items = obj.get("items").and_then(Value::as_array)?;
    let items: Vec<Vod> = raw_items
        .iter()
        .take(HOME_CACHE_MAX_ITEMS)
        .filter_map(|v| serde_json::from_value::<Vod>(v.clone()).ok())
        .collect();
    let classes: Vec<VodCategory> = obj
        .get("classes")
        .or_else(|| obj.get("categories"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| serde_json::from_value::<VodCategory>(v.clone()).ok())
                .collect()
        })
        .unwrap_or_default();
    let page = obj.get("page").and_then(Value::as_i64).unwrap_or(1) as i32;
    let page_count = obj
        .get("pagecount")
        .or_else(|| obj.get("pageCount"))
        .and_then(Value::as_i64)
        .unwrap_or(1) as i32;
    Some(HomeCacheEntry {
        list: VodList {
            list: items,
            categories: classes,
            page,
            page_count,
        },
        saved_at_ms: saved_at,
    })
}

/// 纯规则：先删 30 天未写的，再按最后修改时间只保留最新 24 个。
pub fn select_home_cache_prune_targets(files: &[(PathBuf, i64)], now: i64) -> Vec<PathBuf> {
    let mut sorted: Vec<&(PathBuf, i64)> = files
        .iter()
        .filter(|(_, modified)| now - *modified <= HOME_CACHE_MAX_AGE_MS && *modified <= now + HOME_CACHE_CLOCK_SKEW_MS)
        .collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sorted
        .into_iter()
        .skip(HOME_CACHE_MAX_ENTRIES)
        .map(|(p, _)| p.clone())
        .collect()
}

pub fn read(app_dir: &Path, key: &str, now: i64) -> Option<HomeCacheEntry> {
    if !is_safe_key(key) {
        return None;
    }
    let text = std::fs::read_to_string(cache_file(app_dir, key)).ok()?;
    decode_home_cache(&text, now)
}

pub fn write(app_dir: &Path, key: &str, list: &VodList, now: i64) -> bool {
    if !is_safe_key(key) {
        return false;
    }
    let text = encode_home_cache(list, now);
    if text.len() > HOME_CACHE_MAX_BYTES {
        return false;
    }
    let dir = cache_dir(app_dir);
    if std::fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let target = cache_file(app_dir, key);
    let tmp = dir.join(format!("{key}.tmp"));
    if std::fs::write(&tmp, text.as_bytes()).is_err() {
        return false;
    }
    let _ = std::fs::remove_file(&target);
    if std::fs::rename(&tmp, &target).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    prune(app_dir, now);
    true
}

pub fn prune(app_dir: &Path, now: i64) -> usize {
    let dir = cache_dir(app_dir);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return 0;
    };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.to_string_lossy().to_ascii_lowercase().ends_with(".json") {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(now);
        files.push((path, modified));
    }
    let targets = select_home_cache_prune_targets(&files, now);
    let mut removed = 0;
    for path in targets {
        if std::fs::remove_file(path).is_ok() {
            removed += 1;
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_changes_with_profile_and_site_fields() {
        let k1 = home_cache_key("p1", "site", "api", "jar");
        assert_eq!(k1, home_cache_key("p1", "site", "api", "jar"));
        assert_ne!(k1, home_cache_key("p2", "site", "api", "jar"));
        assert_ne!(k1, home_cache_key("p1", "site", "api", "jar2"));
        assert!(is_safe_key(&k1));
    }

    #[test]
    fn encode_decode_respects_version_ttl_and_clock_skew() {
        let list = VodList {
            list: vec![],
            categories: vec![],
            page: 1,
            page_count: 1,
        };
        let text = encode_home_cache(&list, 1_700_000_000_000);
        assert!(decode_home_cache(&text, 1_700_000_000_000 + HOME_CACHE_TTL_MS).is_some());
        assert!(decode_home_cache(&text, 1_700_000_000_000 + HOME_CACHE_TTL_MS + 1).is_none());
        assert!(decode_home_cache(&text, 1_700_000_000_000 - HOME_CACHE_CLOCK_SKEW_MS - 1).is_none());
        assert!(decode_home_cache(&json!({"v": 99, "savedAt": 1_700_000_000_000i64}).to_string(), 1_700_000_000_000).is_none());
    }

    #[test]
    fn prune_keeps_newest_twenty_four_and_drops_old() {
        let now = 2_000_000_000_000i64;
        let files: Vec<(PathBuf, i64)> = (0..30)
            .map(|i| (PathBuf::from(format!("/tmp/{i}.json")), now - i * 1000))
            .collect();
        let targets = select_home_cache_prune_targets(&files, now);
        assert_eq!(targets.len(), 6);
        assert!(targets.iter().all(|p| !p.ends_with("0.json")));
    }
}
