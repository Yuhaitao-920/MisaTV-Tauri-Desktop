//! 首页数据本地缓存。
//!
//! 加固壳首页需要并发加载几十甚至上百个蜘蛛站点，单个站点网络耗时可达数十秒，
//! 整批要一两分钟。若每次冷启动都从头加载，用户会长时间停在加载态。这里把
//! 加载成功的结果写入应用私有目录，冷启动先读缓存渲染，后台再静默刷新。
//! 缓存只在启用站点的 key 集合未变化时命中，避免订阅变更后展示过期数据。

use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::models::VodList;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HomeCacheFile {
    /// 保存时刻的 Unix 秒，仅用于日志与排障，不作为失效条件。
    saved_at: u64,
    /// 保存时的启用站点 key（已排序），用于判断订阅是否变化。
    site_keys: Vec<String>,
    list: VodList,
}

fn cache_file(dir: &Path) -> std::path::PathBuf {
    dir.join("cache").join("home.json")
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// 读取缓存。仅当启用站点集合与缓存时一致且缓存非空时命中。
pub fn load(dir: &Path, site_keys: &[String]) -> Option<VodList> {
    let text = fs::read_to_string(cache_file(dir)).ok()?;
    let cache: HomeCacheFile = serde_json::from_str(&text).ok()?;
    if cache.site_keys != site_keys {
        log::info!("首页缓存站点集合已变化，忽略缓存");
        return None;
    }
    if cache.list.list.is_empty() {
        return None;
    }
    log::info!(
        "首页缓存命中: {} 条数据, 保存于 {} 秒前",
        cache.list.list.len(),
        now_secs().saturating_sub(cache.saved_at)
    );
    Some(cache.list)
}

/// 返回当前缓存距上次保存的秒数；无缓存或站点集合变化时返回 None。
/// 前端据此决定是否需要后台刷新：缓存足够新时直接跳过，避免每次冷启动
/// 都重复并发抓全部站点、把 WebView 拖卡。
pub fn age_secs(dir: &Path, site_keys: &[String]) -> Option<u64> {
    let text = fs::read_to_string(cache_file(dir)).ok()?;
    let cache: HomeCacheFile = serde_json::from_str(&text).ok()?;
    if cache.site_keys != site_keys {
        return None;
    }
    Some(now_secs().saturating_sub(cache.saved_at))
}

/// 保存首页加载结果。
pub fn save(dir: &Path, site_keys: &[String], list: &VodList) {
    if list.list.is_empty() {
        return;
    }
    let file = cache_file(dir);
    if let Some(parent) = file.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            log::warn!("创建首页缓存目录失败: {e}");
            return;
        }
    }
    let cache = HomeCacheFile {
        saved_at: now_secs(),
        site_keys: site_keys.to_vec(),
        list: list.clone(),
    };
    match serde_json::to_vec(&cache) {
        Ok(bytes) => {
            if let Err(e) = fs::write(&file, bytes) {
                log::warn!("写入首页缓存失败: {e}");
            } else {
                log::info!("首页缓存已保存: {} 条数据", list.list.len());
            }
        }
        Err(e) => log::warn!("序列化首页缓存失败: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_file_uses_app_data_dir() {
        let p = cache_file(Path::new("/data/user/0/com.misatv.rust"));
        assert_eq!(
            p,
            Path::new("/data/user/0/com.misatv.rust/cache/home.json")
        );
    }
}
