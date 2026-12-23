//! 下载中心 / 缓存保留 / 连播预取的本地设置（对齐上游 `services/download/download_settings.dart`）。
//!
//! 默认关闭高流量预取；仅 Wi-Fi 默认开启；空间/流量上限为 0 时仍要求可判断。
use serde::{Deserialize, Serialize};

pub const DEFAULT_SPACE_LIMIT_MB: i64 = 512;
pub const DEFAULT_TRAFFIC_LIMIT_MB: i64 = 200;
pub const DEFAULT_ESTIMATED_SEGMENT_BYTES: i64 = 4 * 1024 * 1024;
pub const DEFAULT_CACHE_QUOTA_MB: i64 = 1024;
pub const MB: i64 = 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PrefetchMode {
    Off,
    Next,
    NextTwo,
}

impl Default for PrefetchMode {
    fn default() -> Self {
        Self::Off
    }
}

impl PrefetchMode {
    pub fn from_wire(raw: &str) -> Self {
        match raw.trim() {
            "next" => Self::Next,
            "nextTwo" => Self::NextTwo,
            _ => Self::Off,
        }
    }

    pub fn wire(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Next => "next",
            Self::NextTwo => "nextTwo",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "关闭",
            Self::Next => "预取下一集",
            Self::NextTwo => "预取后两集",
        }
    }

    pub fn max_episodes(self) -> usize {
        match self {
            Self::Off => 0,
            Self::Next => 1,
            Self::NextTwo => 2,
        }
    }

    pub fn enabled(self) -> bool {
        self != Self::Off
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrefetchSettings {
    #[serde(default)]
    pub mode: PrefetchMode,
    #[serde(default = "default_true")]
    pub wifi_only: bool,
    #[serde(default = "default_space_limit_mb")]
    pub space_limit_mb: i64,
    #[serde(default = "default_traffic_limit_mb")]
    pub traffic_limit_mb: i64,
    #[serde(default = "default_estimated_segment_bytes")]
    pub estimated_segment_bytes: i64,
}

fn default_true() -> bool {
    true
}
fn default_space_limit_mb() -> i64 {
    DEFAULT_SPACE_LIMIT_MB
}
fn default_traffic_limit_mb() -> i64 {
    DEFAULT_TRAFFIC_LIMIT_MB
}
fn default_estimated_segment_bytes() -> i64 {
    DEFAULT_ESTIMATED_SEGMENT_BYTES
}
fn default_cache_quota_mb() -> i64 {
    DEFAULT_CACHE_QUOTA_MB
}

impl Default for PrefetchSettings {
    fn default() -> Self {
        Self {
            mode: PrefetchMode::Off,
            wifi_only: true,
            space_limit_mb: DEFAULT_SPACE_LIMIT_MB,
            traffic_limit_mb: DEFAULT_TRAFFIC_LIMIT_MB,
            estimated_segment_bytes: DEFAULT_ESTIMATED_SEGMENT_BYTES,
        }
    }
}

impl PrefetchSettings {
    pub fn migrated(legacy_preload_next: bool) -> Self {
        Self {
            mode: if legacy_preload_next {
                PrefetchMode::Next
            } else {
                PrefetchMode::Off
            },
            ..Self::default()
        }
    }

    pub fn from_json(value: &serde_json::Value) -> Self {
        let obj = value.as_object();
        let get = |key: &str| obj.and_then(|m| m.get(key));
        let int_val = |key: &str, fallback: i64, min: i64, max: i64| -> i64 {
            let raw = match get(key) {
                Some(serde_json::Value::Number(n)) => n.as_i64().or_else(|| n.as_u64().map(|u| u.min(i64::MAX as u64) as i64)),
                Some(serde_json::Value::String(s)) => s.trim().parse::<i64>().ok(),
                _ => None,
            };
            raw.map(|v| v.clamp(min, max)).unwrap_or(fallback)
        };
        let mode = get("mode")
            .and_then(|v| v.as_str())
            .map(PrefetchMode::from_wire)
            .unwrap_or_default();
        let wifi_only = get("wifiOnly").and_then(|v| v.as_bool()).unwrap_or(true);
        Self {
            mode,
            wifi_only,
            space_limit_mb: int_val("spaceLimitMb", DEFAULT_SPACE_LIMIT_MB, 0, 1 << 30),
            traffic_limit_mb: int_val("trafficLimitMb", DEFAULT_TRAFFIC_LIMIT_MB, 0, 1 << 30),
            estimated_segment_bytes: int_val(
                "estimatedSegmentBytes",
                DEFAULT_ESTIMATED_SEGMENT_BYTES,
                64 * 1024,
                512 * 1024 * 1024,
            ),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadSettings {
    #[serde(default)]
    pub prefetch: PrefetchSettings,
    #[serde(default)]
    pub auto_clean_watched: bool,
    #[serde(default = "default_cache_quota_mb")]
    pub cache_quota_mb: i64,
}

impl Default for DownloadSettings {
    fn default() -> Self {
        Self {
            prefetch: PrefetchSettings::default(),
            auto_clean_watched: false,
            cache_quota_mb: DEFAULT_CACHE_QUOTA_MB,
        }
    }
}

impl DownloadSettings {
    pub fn migrated(legacy_preload_next: bool) -> Self {
        Self {
            prefetch: PrefetchSettings::migrated(legacy_preload_next),
            ..Self::default()
        }
    }

    pub fn from_json(value: &serde_json::Value) -> Self {
        let obj = value.as_object();
        let quota = obj.and_then(|m| m.get("cacheQuotaMb"));
        let quota = match quota {
            Some(serde_json::Value::Number(n)) => n.as_i64().map(|v| v.clamp(0, 1 << 30)),
            Some(serde_json::Value::String(s)) => s.trim().parse::<i64>().ok().map(|v| v.clamp(0, 1 << 30)),
            _ => None,
        }
        .unwrap_or(DEFAULT_CACHE_QUOTA_MB);
        Self {
            prefetch: obj
                .and_then(|m| m.get("prefetch"))
                .and_then(|v| v.as_object().map(|_| PrefetchSettings::from_json(v)))
                .unwrap_or_default(),
            auto_clean_watched: obj
                .and_then(|m| m.get("autoCleanWatched"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            cache_quota_mb: quota,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrefetchBudgetDecision {
    pub allowed: bool,
    pub episodes: usize,
    pub reason: &'static str,
}

/// 预取预算门禁：默认关闭、仅 Wi-Fi/有线、空间与流量上限必须可判断。
pub fn prefetch_budget(
    settings: &PrefetchSettings,
    network_kind: &str,
    free_disk_bytes: Option<i64>,
    session_bytes: Option<i64>,
) -> PrefetchBudgetDecision {
    if !settings.mode.enabled() {
        return PrefetchBudgetDecision { allowed: false, episodes: 0, reason: "预取已关闭" };
    }
    if settings.wifi_only && network_kind != "wifi" && network_kind != "ethernet" {
        return PrefetchBudgetDecision { allowed: false, episodes: 0, reason: "仅 Wi-Fi / 有线网络允许预取" };
    }
    let episodes = settings.mode.max_episodes();
    let needed = (episodes as i64).saturating_mul(settings.estimated_segment_bytes);
    if settings.space_limit_mb > 0 && needed > settings.space_limit_mb.saturating_mul(MB) {
        return PrefetchBudgetDecision { allowed: false, episodes: 0, reason: "预取空间预算不足" };
    }
    // 上限为 0 表示不限制，但仍要求磁盘空间可判断且足够。
    let Some(free) = free_disk_bytes else {
        return PrefetchBudgetDecision { allowed: false, episodes: 0, reason: "无法判断磁盘可用空间" };
    };
    if free < needed {
        return PrefetchBudgetDecision { allowed: false, episodes: 0, reason: "磁盘可用空间不足" };
    }
    if settings.traffic_limit_mb > 0 {
        let used = session_bytes.unwrap_or(0).max(0);
        let remaining = settings.traffic_limit_mb.saturating_mul(MB).saturating_sub(used);
        if needed > remaining {
            return PrefetchBudgetDecision { allowed: false, episodes: 0, reason: "预取流量预算不足" };
        }
    } else if session_bytes.is_none() {
        return PrefetchBudgetDecision { allowed: false, episodes: 0, reason: "无法判断流量用量" };
    }
    PrefetchBudgetDecision { allowed: true, episodes, reason: "" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_off_and_migrates_legacy() {
        assert_eq!(PrefetchSettings::default().mode, PrefetchMode::Off);
        assert_eq!(PrefetchSettings::migrated(false).mode, PrefetchMode::Off);
        assert_eq!(PrefetchSettings::migrated(true).mode, PrefetchMode::Next);
        assert!(PrefetchSettings::migrated(true).wifi_only);
    }

    #[test]
    fn json_parsing_clamps_ranges() {
        let v = serde_json::json!({
            "mode": "nextTwo", "wifiOnly": false, "spaceLimitMb": -4,
            "trafficLimitMb": 999999999999i64, "estimatedSegmentBytes": 10
        });
        let p = PrefetchSettings::from_json(&v);
        assert_eq!(p.mode, PrefetchMode::NextTwo);
        assert!(!p.wifi_only);
        assert_eq!(p.space_limit_mb, 0);
        assert_eq!(p.traffic_limit_mb, 1 << 30);
        assert_eq!(p.estimated_segment_bytes, 64 * 1024);
    }

    #[test]
    fn budget_requires_wifi_and_known_space() {
        let mut p = PrefetchSettings::migrated(true);
        assert!(!prefetch_budget(&p, "mobile", Some(1 << 30), Some(0)).allowed);
        assert!(prefetch_budget(&p, "wifi", Some(1 << 30), Some(0)).allowed);
        assert!(!prefetch_budget(&p, "wifi", None, Some(0)).allowed);
        p.space_limit_mb = 0;
        assert!(!prefetch_budget(&p, "wifi", None, Some(0)).allowed);
        assert!(prefetch_budget(&p, "wifi", Some(1 << 30), Some(0)).allowed);
        p.traffic_limit_mb = 0;
        assert!(!prefetch_budget(&p, "wifi", Some(1 << 30), None).allowed);
        assert!(prefetch_budget(&p, "wifi", Some(1 << 30), Some(0)).allowed);
    }
}
