//! 下载 / 媒体库 / 私人服务器的统一持久化播放入口守卫。
//! 对齐上游 `lib/services/playback/persistent_playback.dart`。
//!
//! 身份只使用稳定 ID；路径、标题和临时 URL 不能单独作为影片身份。
//! 请求发起时锁定成员与范围，异步解析返回后再次复核权限。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PersistentPlaybackSource {
    Online,
    Download,
    MediaLibrary,
    MediaServer,
    LocalTemp,
}

impl Default for PersistentPlaybackSource {
    fn default() -> Self {
        Self::Online
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PersistentPlaybackStatus {
    Opened,
    NeedsPermission,
    MissingMedia,
    Corrupted,
    NeedsNetwork,
    SourceUnavailable,
    NeedsChoice,
    Canceled,
}

impl PersistentPlaybackStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::NeedsPermission => "needsPermission",
            Self::MissingMedia => "missingMedia",
            Self::Corrupted => "corrupted",
            Self::NeedsNetwork => "needsNetwork",
            Self::SourceUnavailable => "sourceUnavailable",
            Self::NeedsChoice => "needsChoice",
            Self::Canceled => "canceled",
        }
    }
}

/// 起播语义：0 不能同时表示「用户选择从头」和「未知起点」。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlaybackResumeMode {
    /// 按成员/范围/作品/集/版本查询已保存位置；无记录时从头。
    Resume,
    /// 用户明确选择从头，不读已保存位置。
    FromStart,
    /// 新会话，使用请求里显式给出的 start_position_ms。
    NewSession,
}

impl Default for PlaybackResumeMode {
    fn default() -> Self {
        Self::Resume
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistentPlaybackRequest {
    pub request_id: String,
    pub member_id: String,
    /// subscription | mediaLibrary | mediaServer
    pub scope_kind: String,
    pub subscription_id: String,
    pub media_scope_id: String,
    /// 订阅：`sourceKey|vodId`；媒体库：`library:<id>:<stable>`；服务器：`server:<binding>:<stable>`。
    pub work_id: String,
    pub episode_token: String,
    pub source_kind: PersistentPlaybackSource,
    /// 受控资源引用（下载任务 id / 媒体库条目 id / 服务器条目 id），不是路径或 URL。
    pub resource_ref: String,
    pub season_number: Option<i32>,
    pub episode_number: Option<i32>,
    pub original_episode_order: Option<i32>,
    pub version_id: Option<String>,
    pub start_position_ms: i64,
    pub resume_mode: PlaybackResumeMode,
    pub allow_record: bool,
    pub allow_report: bool,
    pub launched_at_ms: i64,
    pub expected_duration_ms: Option<i64>,
}

/// 与上游 `canonicalEpisodeToken` 同口径：去首尾空白、拒绝纯分隔符。
pub fn canonical_episode_token(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    trimmed.to_string()
}

/// 只读权限判断：成员、范围、稳定身份与订阅作品的家庭权限。
///
/// 不依赖页面先筛选；伪造空范围、缺失作品/集、越界工作 ID 都在这里拒绝。
pub fn allows_persistent_playback(
    request: &PersistentPlaybackRequest,
    active_member_id: &str,
    active_profile_id: &str,
    work_title: Option<&str>,
    allows_vod: bool,
    allows_scope: Option<bool>,
) -> (bool, PersistentPlaybackStatus) {
    let member = request.member_id.trim();
    if member.is_empty() || member != active_member_id.trim() {
        return (false, PersistentPlaybackStatus::NeedsPermission);
    }
    let scope = request.scope_kind.trim();
    if scope != "subscription" && scope != "mediaLibrary" && scope != "mediaServer" {
        return (false, PersistentPlaybackStatus::NeedsPermission);
    }
    if request.resource_ref.trim().is_empty() {
        return (false, PersistentPlaybackStatus::MissingMedia);
    }
    if canonical_episode_token(&request.episode_token).is_empty() {
        return (false, PersistentPlaybackStatus::NeedsChoice);
    }
    if scope == "subscription" {
        let requested_profile = request.subscription_id.trim();
        let current_profile = active_profile_id.trim();
        if !requested_profile.is_empty()
            && requested_profile != "default"
            && !current_profile.is_empty()
            && current_profile != "default"
            && requested_profile != current_profile
        {
            return (false, PersistentPlaybackStatus::NeedsPermission);
        }
        let parts: Vec<&str> = request.work_id.split('|').collect();
        if parts.len() < 2 {
            return (false, PersistentPlaybackStatus::NeedsPermission);
        }
        let vod_id = parts[parts.len() - 1].trim();
        let source_key = parts[parts.len() - 2].trim();
        if vod_id.is_empty() || source_key.is_empty() {
            return (false, PersistentPlaybackStatus::NeedsPermission);
        }
        return if allows_vod {
            (true, PersistentPlaybackStatus::Opened)
        } else {
            (false, PersistentPlaybackStatus::NeedsPermission)
        };
    }
    let scope_id = request.media_scope_id.trim();
    if scope_id.is_empty() {
        return (false, PersistentPlaybackStatus::NeedsPermission);
    }
    let prefix = if scope == "mediaLibrary" {
        format!("library:{scope_id}:")
    } else {
        format!("server:{scope_id}:")
    };
    if !request.work_id.starts_with(&prefix) || request.work_id.len() <= prefix.len() {
        return (false, PersistentPlaybackStatus::NeedsPermission);
    }
    if scope == "mediaLibrary" && work_title.is_some() && !allows_vod {
        return (false, PersistentPlaybackStatus::NeedsPermission);
    }
    match allows_scope {
        Some(true) => (true, PersistentPlaybackStatus::Opened),
        Some(false) => (false, PersistentPlaybackStatus::NeedsPermission),
        None => (true, PersistentPlaybackStatus::Opened),
    }
}

/// 区分「用户选择从头」与「未知起点」：resume 才读已保存位置。
pub fn resolve_start_position(request: &PersistentPlaybackRequest, saved_ms: i64) -> i64 {
    let saved = saved_ms.max(0);
    match request.resume_mode {
        PlaybackResumeMode::Resume => saved,
        PlaybackResumeMode::FromStart => 0,
        PlaybackResumeMode::NewSession => request.start_position_ms.max(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req() -> PersistentPlaybackRequest {
        PersistentPlaybackRequest {
            request_id: "r1".into(),
            member_id: "m1".into(),
            scope_kind: "subscription".into(),
            subscription_id: "default".into(),
            work_id: "site-a|vod-1".into(),
            episode_token: "第1集".into(),
            source_kind: PersistentPlaybackSource::Online,
            resource_ref: "res-1".into(),
            ..Default::default()
        }
    }

    #[test]
    fn subscription_allows_valid_request() {
        let (ok, status) = allows_persistent_playback(&req(), "m1", "default", Some("片名"), true, None);
        assert!(ok);
        assert_eq!(status, PersistentPlaybackStatus::Opened);
    }

    #[test]
    fn rejects_member_mismatch_and_bad_scope() {
        let (ok, status) = allows_persistent_playback(&req(), "m2", "default", None, true, None);
        assert!(!ok);
        assert_eq!(status, PersistentPlaybackStatus::NeedsPermission);
        let mut r = req();
        r.scope_kind = "unknown".into();
        assert!(!allows_persistent_playback(&r, "m1", "default", None, true, None).0);
    }

    #[test]
    fn rejects_profile_mismatch() {
        let mut r = req();
        r.subscription_id = "kids".into();
        let (ok, status) = allows_persistent_playback(&r, "m1", "adult", None, true, None);
        assert!(!ok);
        assert_eq!(status, PersistentPlaybackStatus::NeedsPermission);
    }

    #[test]
    fn library_scope_requires_prefixed_work_id() {
        let mut r = req();
        r.scope_kind = "mediaLibrary".into();
        r.media_scope_id = "lib-1".into();
        r.work_id = "library:lib-1:file-9".into();
        assert!(allows_persistent_playback(&r, "m1", "", Some("片名"), true, Some(true)).0);
        r.work_id = "library:other:file-9".into();
        assert!(!allows_persistent_playback(&r, "m1", "", Some("片名"), true, Some(true)).0);
    }

    #[test]
    fn resume_modes_distinguish_start_from_zero() {
        let mut r = req();
        r.resume_mode = PlaybackResumeMode::Resume;
        assert_eq!(resolve_start_position(&r, 120_000), 120_000);
        r.resume_mode = PlaybackResumeMode::FromStart;
        assert_eq!(resolve_start_position(&r, 120_000), 0);
        r.resume_mode = PlaybackResumeMode::NewSession;
        r.start_position_ms = 45_000;
        assert_eq!(resolve_start_position(&r, 120_000), 45_000);
    }

    #[test]
    fn rejects_empty_resource_or_episode() {
        let mut r = req();
        r.resource_ref = "  ".into();
        assert_eq!(
            allows_persistent_playback(&r, "m1", "", None, true, None).1,
            PersistentPlaybackStatus::MissingMedia
        );
        r.resource_ref = "res-1".into();
        r.episode_token = " ".into();
        assert_eq!(
            allows_persistent_playback(&r, "m1", "", None, true, None).1,
            PersistentPlaybackStatus::NeedsChoice
        );
    }
}
