//! 离线副本播放守卫与边播缓存身份（对齐上游 playback/offline_playback_hooks.dart
//! 与 playback/cache_download_identity.dart）。
//!
//! - 离线副本打开前必须校验记录存在、成员归属、订阅范围、离线校验完成状态。
//! - 来源刷新严格检查成员/订阅范围是否变化，拒绝按旧身份刷新。
//! - 边播缓存转离线副本时用 `cache|<key>` 作为稳定作品身份，单集身份为 kMovieEpisodeToken。

use serde::{Deserialize, Serialize};

use super::player_assistant::K_MOVIE_EPISODE_TOKEN;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OfflinePlaybackStatus {
    #[default]
    Ok,
    MissingMedia,
    NeedsPermission,
    SourceUnavailable,
    Canceled,
}

impl OfflinePlaybackStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::MissingMedia => "missingMedia",
            Self::NeedsPermission => "needsPermission",
            Self::SourceUnavailable => "sourceUnavailable",
            Self::Canceled => "canceled",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfflineOpenResult {
    pub status: OfflinePlaybackStatus,
    pub message: String,
    pub local_path: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfflineRecordView {
    pub id: String,
    pub member_id: String,
    pub subscription_id: String,
    pub file_path: String,
    pub exists: bool,
    pub offline_playable: bool,
    pub title: String,
    pub source_key: String,
    pub vod_id: String,
    pub version_id: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfflineOpenRequest {
    pub resource_ref: String,
    pub member_id: String,
    pub subscription_id: String,
    pub family_restricted: bool,
    pub start_position_ms: i64,
}

/// 对齐上游 `_openOffline` 的守卫顺序。
pub fn evaluate_offline_open(
    record: Option<&OfflineRecordView>,
    request: &OfflineOpenRequest,
) -> OfflineOpenResult {
    let Some(rec) = record else {
        return OfflineOpenResult {
            status: OfflinePlaybackStatus::MissingMedia,
            message: "离线副本记录不存在".to_string(),
            local_path: String::new(),
        };
    };
    if !rec.member_id.is_empty() && rec.member_id != request.member_id {
        return OfflineOpenResult {
            status: OfflinePlaybackStatus::NeedsPermission,
            message: "离线副本不属于当前成员".to_string(),
            local_path: String::new(),
        };
    }
    if rec.member_id.is_empty() && request.family_restricted {
        return OfflineOpenResult {
            status: OfflinePlaybackStatus::NeedsPermission,
            message: "未归属旧任务不能由儿童档案打开".to_string(),
            local_path: String::new(),
        };
    }
    if !rec.subscription_id.is_empty()
        && rec.subscription_id != "default"
        && !request.subscription_id.is_empty()
        && rec.subscription_id != request.subscription_id
    {
        return OfflineOpenResult {
            status: OfflinePlaybackStatus::NeedsPermission,
            message: "离线副本不属于当前订阅范围".to_string(),
            local_path: String::new(),
        };
    }
    if !rec.offline_playable || !rec.exists || rec.file_path.trim().is_empty() {
        return OfflineOpenResult {
            status: OfflinePlaybackStatus::MissingMedia,
            message: "离线副本尚未校验完成或文件不存在".to_string(),
            local_path: String::new(),
        };
    }
    OfflineOpenResult {
        status: OfflinePlaybackStatus::Ok,
        message: String::new(),
        local_path: rec.file_path.clone(),
    }
}

/// 对齐上游 `_refreshSource`：拒绝按旧成员/旧订阅刷新来源。
pub fn evaluate_source_refresh(
    request_member_id: &str,
    active_member_id: &str,
    request_subscription_id: &str,
    active_subscription_id: &str,
    work_id: &str,
) -> Result<(String, String), (&'static str, &'static str)> {
    if !request_member_id.is_empty() && request_member_id != active_member_id {
        return Err(("needsPermission", "成员已变化，拒绝按旧身份刷新"));
    }
    if !request_subscription_id.is_empty()
        && request_subscription_id != "default"
        && request_subscription_id != active_subscription_id
    {
        return Err(("needsPermission", "订阅范围已变化，拒绝按旧订阅刷新"));
    }
    let parts = work_id.split('|').collect::<Vec<_>>();
    if parts.len() < 2 {
        return Err(("invalidWorkId", "作品标识缺少来源或作品 ID"));
    }
    Ok((parts[parts.len() - 2].to_string(), parts[parts.len() - 1].to_string()))
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheDownloadIdentity {
    pub member_id: String,
    pub scope_kind: String,
    pub subscription_id: String,
    pub work_id: String,
    pub episode_token: String,
    pub source_key: String,
    pub vod_id: String,
    pub provider: String,
}

/// 对齐上游 `cacheEntryDownloadIdentity`：key 是 URL 摘要，没有订阅上下文，
/// 用 `cache|<key>` 稳定作品身份 + kMovieEpisodeToken 作为单集身份。
pub fn cache_entry_download_identity(
    member_id: &str,
    subscription_id: &str,
    cache_key: &str,
) -> CacheDownloadIdentity {
    let key = cache_key.trim();
    let profile = if subscription_id.trim().is_empty() {
        "default"
    } else {
        subscription_id.trim()
    };
    CacheDownloadIdentity {
        member_id: member_id.trim().to_string(),
        scope_kind: "subscription".to_string(),
        subscription_id: profile.to_string(),
        work_id: format!("cache|{}", key),
        episode_token: K_MOVIE_EPISODE_TOKEN.to_string(),
        source_key: "cache".to_string(),
        vod_id: key.to_string(),
        provider: "cache".to_string(),
    }
}

pub fn cache_entry_download_title(cache_key: &str) -> String {
    let short: String = cache_key.chars().take(8).collect();
    format!("缓存-{}", short)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_open_guards() {
        let rec = OfflineRecordView {
            id: "d1".into(),
            member_id: "m1".into(),
            file_path: "C:\\videos\\a.mp4".into(),
            exists: true,
            offline_playable: true,
            ..Default::default()
        };
        let req = OfflineOpenRequest {
            resource_ref: "d1".into(),
            member_id: "m2".into(),
            ..Default::default()
        };
        assert_eq!(evaluate_offline_open(None, &req).status, OfflinePlaybackStatus::MissingMedia);
        assert_eq!(evaluate_offline_open(Some(&rec), &req).status, OfflinePlaybackStatus::NeedsPermission);
        let ok_req = OfflineOpenRequest {
            member_id: "m1".into(),
            ..req
        };
        let ok = evaluate_offline_open(Some(&rec), &ok_req);
        assert_eq!(ok.status, OfflinePlaybackStatus::Ok);
        assert_eq!(ok.local_path, "C:\\videos\\a.mp4");
        let unready = OfflineRecordView { offline_playable: false, ..rec };
        assert_eq!(evaluate_offline_open(Some(&unready), &ok_req).status, OfflinePlaybackStatus::MissingMedia);
    }

    #[test]
    fn source_refresh_checks_scope_and_work_id() {
        assert_eq!(
            evaluate_source_refresh("m1", "m2", "", "", "src|vod"),
            Err(("needsPermission", "成员已变化，拒绝按旧身份刷新"))
        );
        assert_eq!(
            evaluate_source_refresh("m1", "m1", "sub2", "sub1", "src|vod"),
            Err(("needsPermission", "订阅范围已变化，拒绝按旧订阅刷新"))
        );
        assert_eq!(evaluate_source_refresh("m1", "m1", "default", "sub1", "src|vod").unwrap(), ("src".into(), "vod".into()));
        assert!(evaluate_source_refresh("m1", "m1", "", "", "bad").is_err());
    }

    #[test]
    fn cache_download_identity_is_stable() {
        let id = cache_entry_download_identity("m1", "", "abcdef123456");
        assert_eq!(id.work_id, "cache|abcdef123456");
        assert_eq!(id.episode_token, K_MOVIE_EPISODE_TOKEN);
        assert_eq!(id.subscription_id, "default");
        assert_eq!(cache_entry_download_title("abcdef123456"), "缓存-abcdef12");
    }
}
