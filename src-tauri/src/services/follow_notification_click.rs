//! 追剧系统通知点击路由与权限复核（对齐上游
//! `services/follow_reminders/follow_notification_click_router.dart` +
//! `follow_reminder_models.dart::FollowNotificationPayload`）。
//!
//! Windows 托盘同时存在多条通知时无法可靠判断点击的是哪一条：使用 `__multiple__`
//! 哨兵打开追剧提醒列表，绝不按最后一条通知猜集数。点击载荷必须先复核当前作用域、
//! 通知权限、提醒总开关、订阅状态与剧集身份可信度，再允许跳转。

use serde::{Deserialize, Serialize};

use super::follow_catalog::{normalize_follow_episode_id, parse_follow_episode_token};
use super::system_notification::MULTIPLE_ID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowNotificationPayload {
    pub scope: String,
    pub work_id: String,
    pub episode_token: String,
    pub reminder_key: String,
    pub version_id: Option<String>,
}

/// 解析系统通知 id：兼容 `{v:1,...}` JSON 载荷与 `scope\0workId\0episodeToken` 业务键。
pub fn parse_notification_id(raw: &str) -> Option<FollowNotificationPayload> {
    let value = raw.trim();
    if value.is_empty() {
        return None;
    }
    if value.starts_with('{') {
        let parsed: serde_json::Value = serde_json::from_str(value).ok()?;
        let obj = parsed.as_object()?;
        let str_field = |k: &str| -> Option<String> {
            obj.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        let scope = str_field("scope")?;
        let work_id = str_field("workId")?;
        let token = str_field("episodeToken")?;
        return Some(FollowNotificationPayload {
            scope,
            work_id: work_id.clone(),
            episode_token: normalize_follow_episode_id(&work_id, &token),
            reminder_key: str_field("reminderKey").unwrap_or_else(|| value.to_string()),
            version_id: str_field("versionId"),
        });
    }
    let parts: Vec<&str> = value.split('\u{0}').collect();
    if parts.len() < 3 {
        return None;
    }
    let scope = parts[0].trim();
    let work_id = parts[1].trim();
    let token = parts[2..].join("\u{0}");
    if scope.is_empty() || work_id.is_empty() || token.trim().is_empty() {
        return None;
    }
    Some(FollowNotificationPayload {
        scope: scope.to_string(),
        work_id: work_id.to_string(),
        episode_token: normalize_follow_episode_id(work_id, &token),
        reminder_key: value.to_string(),
        version_id: None,
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowClickCheck {
    pub allowed: bool,
    pub reason: String,
    pub message: String,
    /// 多条通知歧义时为 true：只打开追剧提醒列表，不猜具体剧集。
    pub open_follow_list: bool,
    pub payload: Option<FollowNotificationPayload>,
}

impl FollowClickCheck {
    fn denied(reason: &str, message: &str) -> Self {
        Self {
            allowed: false,
            reason: reason.to_string(),
            message: message.to_string(),
            open_follow_list: false,
            payload: None,
        }
    }
}

/// 对齐 `FollowReminderEngine.checkClick` 的逐级复核顺序。
pub fn check_click(
    payload: &FollowNotificationPayload,
    active_scope: &str,
    permission_granted: bool,
    reminder_enabled: bool,
    subscribed: bool,
    family_allows: bool,
) -> FollowClickCheck {
    if payload.scope != active_scope {
        return FollowClickCheck::denied("scopeMismatch", "已切换档案，无法打开该提醒");
    }
    if !permission_granted {
        return FollowClickCheck::denied("permissionRevoked", "通知权限已关闭，未打开提醒");
    }
    if !reminder_enabled {
        return FollowClickCheck::denied("disabled", "本地提醒已关闭");
    }
    if !subscribed {
        return FollowClickCheck::denied("unsubscribed", "该作品已退订更新提醒");
    }
    if !family_allows {
        return FollowClickCheck::denied("familyDenied", "当前档案已无权查看该作品");
    }
    let token = parse_follow_episode_token(&payload.episode_token);
    if token.get("trusted").and_then(serde_json::Value::as_bool) != Some(true) {
        return FollowClickCheck::denied("untrustedEpisode", "提醒中的剧集身份无法确认");
    }
    FollowClickCheck {
        allowed: true,
        reason: "ok".to_string(),
        message: String::new(),
        open_follow_list: false,
        payload: Some(payload.clone()),
    }
}

/// 通知点击总入口：先处理 `__multiple__`，再按通知 id 解析并复核。
pub fn handle_notification_click(
    raw: &str,
    active_scope: &str,
    permission_granted: bool,
    reminder_enabled: bool,
    is_subscribed: &dyn Fn(&str) -> bool,
    family_allows: &dyn Fn(&str, &str) -> bool,
) -> FollowClickCheck {
    if raw.trim() == MULTIPLE_ID {
        return FollowClickCheck {
            allowed: true,
            reason: "multiple".to_string(),
            message: String::new(),
            open_follow_list: true,
            payload: None,
        };
    }
    let Some(payload) = parse_notification_id(raw) else {
        // 桌面提醒沿用 `workId|signature` 去重键，不含单集身份：
        // 只打开追剧中心，绝不按最后一条通知猜集数（与 __multiple__ 同口径）。
        if raw.contains('|') {
            return FollowClickCheck {
                allowed: true,
                reason: "legacyKey".to_string(),
                message: String::new(),
                open_follow_list: true,
                payload: None,
            };
        }
        return FollowClickCheck::denied("invalidPayload", "通知点击载荷无法解析，已忽略");
    };
    let subscribed = is_subscribed(&payload.work_id);
    let parts: Vec<&str> = payload.work_id.split('|').collect();
    let (source_key, vod_id) = if parts.len() >= 2 {
        (parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        ("", "")
    };
    let family_ok = family_allows(source_key, vod_id);
    check_click(
        &payload,
        active_scope,
        permission_granted,
        reminder_enabled,
        subscribed,
        family_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_and_nul_payloads() {
        let json = r#"{"v":1,"scope":"default","workId":"src|vod","episodeToken":"S1E17","reminderKey":"k1"}"#;
        let a = parse_notification_id(json).unwrap();
        assert_eq!(a.episode_token, "S1E17");
        assert_eq!(a.reminder_key, "k1");
        let b = parse_notification_id("default\0src|vod\0S1E18").unwrap();
        assert_eq!(b.scope, "default");
        assert_eq!(b.work_id, "src|vod");
        assert_eq!(b.episode_token, "S1E18");
        assert!(parse_notification_id("bad").is_none());
    }

    #[test]
    fn click_check_rejects_stale_or_revoked_state() {
        let p = parse_notification_id("s1\0src|vod\0S1E17").unwrap();
        let yes = |_: &str| true;
        let allow = |_: &str, _: &str| true;
        assert_eq!(check_click(&p, "s2", true, true, true, true).reason, "scopeMismatch");
        assert_eq!(check_click(&p, "s1", false, true, true, true).reason, "permissionRevoked");
        assert_eq!(check_click(&p, "s1", true, false, true, true).reason, "disabled");
        assert_eq!(check_click(&p, "s1", true, true, false, true).reason, "unsubscribed");
        assert_eq!(check_click(&p, "s1", true, true, true, false).reason, "familyDenied");
        assert!(check_click(&p, "s1", true, true, true, true).allowed);
        assert_eq!(
            handle_notification_click(MULTIPLE_ID, "s1", true, true, &yes, &allow).reason,
            "multiple"
        );
        assert_eq!(
            handle_notification_click("s1\0src|vod\0未知集", "s1", true, true, &yes, &allow).reason,
            "untrustedEpisode"
        );
        let legacy = handle_notification_click("src|vod|sig", "s1", true, true, &yes, &allow);
        assert!(legacy.allowed && legacy.open_follow_list && legacy.reason == "legacyKey");
        assert!(!handle_notification_click("garbage", "s1", true, true, &yes, &allow).allowed);
    }
}
