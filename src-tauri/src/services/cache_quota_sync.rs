//! 播放缓存容量与全局设置联动（对齐上游 `lib/ui/pages/video_downloads_page.dart` 1.7.3+22 改动）。
//!
//! - 独立设置页打开时，缓存上限初值取当前成员的 `playerSettings.streamCacheMb`；
//! - 仅当没有外部 manager / settingsStore 注入时，修改缓存上限才同步回全局播放设置；
//! - 上限固定钳制在 128..8192 MB。

use serde_json::{json, Value};

pub const MIN_MB: i64 = 128;
pub const MAX_MB: i64 = 8192;

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

pub fn clamp_quota(mb: i64) -> i64 {
    mb.clamp(MIN_MB, MAX_MB)
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("resolve");
    match action {
        "clamp" => json!({ "quotaMb": clamp_quota(i(q, "quotaMb")) }),
        "initial" => {
            let injected = q.get("settingsStoreInjected").and_then(Value::as_bool).unwrap_or(false);
            let loaded = i(q.get("loaded").unwrap_or(&Value::Null), "cacheQuotaMb");
            let player = i(q.get("playerSettings").unwrap_or(&Value::Null), "streamCacheMb");
            let quota = if injected { loaded } else if player > 0 { player } else { loaded };
            json!({ "cacheQuotaMb": clamp_quota(quota) })
        }
        "resolve" => {
            let manager_injected = q.get("managerInjected").and_then(Value::as_bool).unwrap_or(false);
            let store_injected = q.get("settingsStoreInjected").and_then(Value::as_bool).unwrap_or(false);
            let next = q.get("next").unwrap_or(&Value::Null);
            let current = q.get("current").unwrap_or(&Value::Null);
            let mut quota = clamp_quota(i(next, "cacheQuotaMb"));
            let sync = !manager_injected && !store_injected && quota != i(current, "cacheQuotaMb");
            let mut out = next.clone();
            if let Some(obj) = out.as_object_mut() {
                obj.insert("cacheQuotaMb".into(), json!(quota));
            } else {
                out = json!({ "cacheQuotaMb": quota });
            }
            quota = clamp_quota(quota);
            json!({
                "nextSettings": out,
                "syncPlayerStreamCacheMb": if sync { Some(quota) } else { None },
                "clamped": quota != i(next, "cacheQuotaMb"),
            })
        }
        _ => json!({ "error": "unknown cache_quota_sync action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_and_preserves_player_setting() {
        assert_eq!(clamp_quota(10), 128);
        assert_eq!(clamp_quota(99999), 8192);
        assert_eq!(handle(&json!({ "action": "initial", "loaded": {"cacheQuotaMb": 512}, "playerSettings": {"streamCacheMb": 1024} }))["cacheQuotaMb"], 1024);
        assert_eq!(handle(&json!({ "action": "initial", "settingsStoreInjected": true, "loaded": {"cacheQuotaMb": 512}, "playerSettings": {"streamCacheMb": 1024} }))["cacheQuotaMb"], 512);
    }

    #[test]
    fn sync_only_without_injected_dependencies() {
        let r = handle(&json!({ "action": "resolve", "current": {"cacheQuotaMb": 512}, "next": {"cacheQuotaMb": 10} }));
        assert_eq!(r["syncPlayerStreamCacheMb"], 128);
        assert_eq!(r["clamped"], true);
        let r = handle(&json!({ "action": "resolve", "managerInjected": true, "current": {"cacheQuotaMb": 512}, "next": {"cacheQuotaMb": 1024} }));
        assert_eq!(r["syncPlayerStreamCacheMb"], Value::Null);
    }
}
