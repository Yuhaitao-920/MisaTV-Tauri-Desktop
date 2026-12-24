//! 对齐上游 `ui/widgets/offline_download/prefetch_controls.dart`：
//! 预取模式选择、Wi-Fi 门禁、空间/流量限额滑块与下载策略控件。
use serde_json::{json, Value};

use super::prefetch_settings::{
    DownloadSettings, PrefetchMode, PrefetchSettings,
};

pub const PREFETCH_NOTE: &str = "Windows 上预存单码率 HLS 清单和首片，或视频直链、同一网盘代理的开头（最多 4 MB），不代表整集可离线观看。不会为预取触发登录、付费、网页嗅探或外部应用。";
pub const AUTO_CLEAN_NOTE: &str = "保留项、外部原片、未完成任务和共享引用不受自动清理影响。";
pub const AUTO_CLEAN_SUBTITLE: &str = "默认关闭；开启后仅清理符合条件、未被保留/共享/占用的托管可清理内容";

pub fn limit_label(value_mb: i64, zero_means_unlimited: bool) -> String {
    if zero_means_unlimited && value_mb == 0 {
        "不限制".to_string()
    } else {
        format!("{value_mb} MB")
    }
}

pub fn prefetch_controls(settings: &PrefetchSettings) -> Value {
    let enabled = settings.mode.enabled();
    let modes: Vec<Value> = [PrefetchMode::Off, PrefetchMode::Next, PrefetchMode::NextTwo]
        .iter()
        .map(|m| json!({
            "wire": m.wire(),
            "label": m.label(),
            "selected": settings.mode == *m,
        }))
        .collect();
    json!({
        "modes": modes,
        "note": PREFETCH_NOTE,
        "wifiOnly": settings.wifi_only,
        "wifiOnlyEnabled": enabled,
        "wifiOnly_title": "仅 Wi-Fi 预取",
        "wifiOnly_subtitle": "网络类型未知或移动网络时不启动",
        "spaceLimit": {
            "title": "空间上限",
            "valueLabel": limit_label(settings.space_limit_mb, true),
            "value": settings.space_limit_mb.clamp(64, 4096),
            "min": 64,
            "max": 4096,
            "divisions": 63,
            "enabled": enabled,
        },
        "trafficLimit": {
            "title": "流量上限",
            "valueLabel": limit_label(settings.traffic_limit_mb, true),
            "value": settings.traffic_limit_mb.clamp(16, 2048),
            "min": 16,
            "max": 2048,
            "divisions": 127,
            "enabled": enabled,
        },
    })
}

pub fn download_policy_controls(settings: &DownloadSettings) -> Value {
    json!({
        "autoCleanWatched": settings.auto_clean_watched,
        "autoCleanTitle": "看完自动清理托管缓存",
        "autoCleanSubtitle": AUTO_CLEAN_SUBTITLE,
        "cacheQuota": {
            "title": "流式缓存配额",
            "valueLabel": limit_label(settings.cache_quota_mb, false),
            "value": settings.cache_quota_mb.clamp(64, 8192),
            "min": 64,
            "max": 8192,
            "divisions": 127,
            "enabled": true,
        },
        "note": AUTO_CLEAN_NOTE,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("prefetch");
    match action {
        "downloadPolicy" => {
            let settings: DownloadSettings = serde_json::from_value(q.clone())
                .unwrap_or_default();
            download_policy_controls(&settings)
        }
        "limitLabel" => json!({
            "label": limit_label(
                q.get("valueMb").and_then(Value::as_i64).unwrap_or(0),
                q.get("zeroMeansUnlimited").and_then(Value::as_bool).unwrap_or(true),
            )
        }),
        _ => {
            let settings: PrefetchSettings = serde_json::from_value(q.clone())
                .unwrap_or_default();
            prefetch_controls(&settings)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_prefetch_is_off_and_limits_disabled() {
        let r = prefetch_controls(&PrefetchSettings::default());
        assert_eq!(r["wifiOnlyEnabled"], false);
        assert_eq!(r["spaceLimit"]["enabled"], false);
        assert_eq!(r["spaceLimit"]["valueLabel"], "512 MB");
        assert_eq!(r["trafficLimit"]["min"], 16);
        assert_eq!(r["modes"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn enabled_prefetch_unlocks_wifi_and_sliders() {
        let s = PrefetchSettings {
            mode: PrefetchMode::NextTwo,
            wifi_only: true,
            space_limit_mb: 512,
            traffic_limit_mb: 128,
            ..PrefetchSettings::default()
        };
        let r = prefetch_controls(&s);
        assert_eq!(r["wifiOnlyEnabled"], true);
        assert_eq!(r["spaceLimit"]["valueLabel"], "512 MB");
        assert_eq!(r["trafficLimit"]["valueLabel"], "128 MB");
        assert_eq!(r["modes"][2]["selected"], true);
    }

    #[test]
    fn download_policy_defaults_to_no_auto_clean() {
        let r = download_policy_controls(&DownloadSettings::default());
        assert_eq!(r["autoCleanWatched"], false);
        assert_eq!(r["cacheQuota"]["min"], 64);
        assert_eq!(r["cacheQuota"]["max"], 8192);
        assert!(r["note"].as_str().unwrap().contains("保留项"));
    }
}
