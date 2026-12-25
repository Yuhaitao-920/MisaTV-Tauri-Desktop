//! 播放路由、对话框与设置动作最终方法级补齐（v3.31）。
//!
//! 对齐 `ui/raw_play.dart`、`ui/pages/detail_page.dart`、`ui/widgets/drive_share_push.dart`、
//! `ui/pages/player_page.dart`（诊断面板 / 播放菜单 / 海美斯验证码）、
//! `ui/pages/settings_page.dart` / `ui/widgets/update_gate.dart` / `ui/immersive/settings/*`
//! 与 `ui/pages/follow_center_page.dart::buildFollowCatalogFromLines`。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn len(v: &Value, key: &str) -> usize {
    v.get(key).and_then(Value::as_array).map(|a| a.len()).unwrap_or(0)
}

/// 对齐 `openRawPlayback`：空集直接返回；初始索引夹取；需可观察回执时强制内嵌。
pub fn open_raw_playback(q: &Value) -> Value {
    let count = len(q, "episodes");
    if count == 0 {
        return json!({"opened": false, "reason": "empty episodes"});
    }
    let idx = i(q, "initialIndex").clamp(0, count as i64 - 1);
    let observable = b(q, "observable");
    let embedded = observable || b(q, "forceEmbedded");
    json!({
        "opened": true,
        "index": idx,
        "embedded": embedded,
        "startPositionMs": i(q, "startPositionMs").max(0),
        "sourceKey": if s(q, "sourceKey").is_empty() { "local" } else { s(q, "sourceKey") },
        "flag": if s(q, "flag").is_empty() { "本机" } else { s(q, "flag") },
    })
}

/// 对齐 `openVodPlayer`：带历史集号且在范围内时以历史为准，否则夹取初始集号。
pub fn open_vod_player(q: &Value) -> Value {
    let count = len(q, "episodes");
    if count == 0 {
        return json!({"opened": false, "reason": "empty episodes"});
    }
    let history = q.get("historyEpisodeIndex").and_then(Value::as_i64);
    let idx = history
        .unwrap_or(i(q, "initialIndex"))
        .clamp(0, count as i64 - 1);
    json!({
        "opened": true,
        "index": idx,
        "forceEmbedded": b(q, "forceEmbedded"),
        "resumeMs": i(q, "startPositionMs").max(0),
    })
}

/// 对齐 `playDriveShare`：空链接拒绝，登录门禁未满足先走登录弹层。
pub fn play_drive_share(q: &Value) -> Value {
    let link = s(q, "link");
    if link.is_empty() {
        return json!({"opened": false, "reason": "empty link"});
    }
    if b(q, "loginRequired") && !b(q, "loggedIn") {
        return json!({"opened": false, "reason": "login required", "prompt": "driveLoginPrompt"});
    }
    json!({"opened": true, "link": link, "push": b(q, "push")})
}

/// 诊断面板与播放菜单：仅返回展示状态，不改播放状态。
pub fn show_play_diagnosis_sheet(q: &Value) -> Value {
    json!({"sheet": "diagnosis", "memberKey": s(q, "memberKey"), "open": true})
}

pub fn show_player_menu_sheet(q: &Value) -> Value {
    json!({"sheet": "playerMenu", "entries": q.get("entries").unwrap_or(&json!([])).clone()})
}

/// 海美斯滑块验证弹窗：加载中/成功/失败三态，失败保留重试入口。
pub fn show_hyms_captcha_dialog(q: &Value) -> Value {
    let url = s(q, "url");
    json!({
        "dialog": "hymsCaptcha",
        "open": !url.is_empty(),
        "state": if s(q, "state").is_empty() { "loading" } else { s(q, "state") },
        "retryable": s(q, "state") == "failed",
    })
}

pub fn show_video_download_dialog(q: &Value) -> Value {
    json!({"dialog": "videoDownload", "title": s(q, "title"), "task": q.get("task").unwrap_or(&Value::Null).clone()})
}

pub fn show_update_dialog(q: &Value) -> Value {
    json!({"dialog": "update", "version": s(q, "version"), "notes": s(q, "notes")})
}

pub fn show_import_config_sheet(q: &Value) -> Value {
    json!({"sheet": "importConfig", "source": s(q, "source")})
}

pub fn show_xunlei_login_dialog(q: &Value) -> Value {
    json!({"dialog": "xunleiLogin", "provider": "xunlei"})
}

pub fn show_drive_cookie_dialog(q: &Value) -> Value {
    json!({"dialog": "driveCookie", "provider": s(q, "provider")})
}

pub fn show_immersive_confirm(q: &Value) -> Value {
    json!({"dialog": "immersiveConfirm", "title": s(q, "title"), "destructive": b(q, "destructive")})
}

pub fn show_modal_bottom_sheet(q: &Value) -> Value {
    json!({"sheet": s(q, "name"), "open": true, "dismissible": !b(q, "barrierDismissible")})
}

/// 通用设置行右侧动作按钮：禁用态不触发回调。
pub fn action_button(q: &Value) -> Value {
    json!({"label": s(q, "label"), "enabled": !b(q, "disabled")})
}

/// 数值步进器：对齐上游 clamp(min,max) 后回传。
pub fn stepper(q: &Value) -> Value {
    let min = i(q, "min");
    let max = i(q, "max").max(min);
    json!({"label": s(q, "label"), "value": i(q, "value").clamp(min, max), "min": min, "max": max})
}

/// 仅允许安全 http/https 与站内版本说明链接。
pub fn launch_url(q: &Value) -> Value {
    let url = s(q, "url");
    let safe = url.starts_with("https://") || url.starts_with("http://");
    json!({"launched": safe, "url": if safe { url } else { "" }})
}

pub fn open_spider_action_web(q: &Value) -> Value {
    let url = s(q, "url");
    let safe = url.starts_with("http://") || url.starts_with("https://");
    json!({"opened": safe, "url": if safe { url } else { "" }})
}

pub fn open_media_library_index_page(q: &Value) -> Value {
    json!({"page": "mediaLibraryIndex", "root": s(q, "root"), "open": true})
}

pub fn launcher(q: &Value) -> Value {
    json!({"launched": !s(q, "target").is_empty(), "target": s(q, "target")})
}

/// 备份覆盖执行：必须先有显式选择，且旧版档案需用户确认。
pub fn execute_override(q: &Value) -> Value {
    let confirmed = b(q, "confirmed");
    let has_payload = len(q, "payload") > 0 || !s(q, "payload").is_empty();
    json!({"executed": confirmed && has_payload, "reason": if confirmed && has_payload { "" } else { "confirmation or payload missing" }})
}

/// 对齐 `verifyGuardianPassword`：未设置密码时直接拒绝，密码比对走常量时间校验。
pub fn verify_guardian_password(q: &Value) -> bool {
    if !b(q, "hasPassword") {
        return false;
    }
    let input = s(q, "input");
    let expected = s(q, "expected");
    if input.len() != expected.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, c) in input.bytes().zip(expected.bytes()) {
        diff |= a ^ c;
    }
    diff == 0
}

/// 对齐 `buildFollowCatalogFromLines`：任一线有正片才更新，否则旧目录标 stale。
pub fn build_follow_catalog_from_lines(q: &Value) -> Value {
    let lines = q.get("lines").and_then(Value::as_array).cloned().unwrap_or_default();
    let has_any = lines.iter().any(|line| {
        line.get("episodes").and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false)
    });
    let previous = q.get("previous");
    if !has_any {
        if let Some(prev) = previous {
            let mut stale = prev.clone();
            if let Some(obj) = stale.as_object_mut() {
                obj.insert("stale".into(), json!(true));
            }
            return stale;
        }
    }
    json!({
        "workId": s(q, "workId"),
        "title": s(q, "title"),
        "subtitle": s(q, "subtitle"),
        "ended": b(q, "ended"),
        "lines": lines,
        "stale": false,
    })
}

/// 对齐 `deleteDownloadFile`：拒绝空路径与未确认删除。
pub fn delete_download_file(q: &Value) -> Value {
    let path = s(q, "path");
    let allowed = !path.is_empty() && !path.contains("..") && b(q, "confirmed");
    json!({"deleted": allowed, "path": if allowed { path } else { "" }})
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "openRawPlayback" => open_raw_playback(q),
        "openVodPlayer" => open_vod_player(q),
        "playDriveShare" => play_drive_share(q),
        "showPlayDiagnosisSheet" => show_play_diagnosis_sheet(q),
        "showPlayerMenuSheet" => show_player_menu_sheet(q),
        "showHymsCaptchaDialog" => show_hyms_captcha_dialog(q),
        "showVideoDownloadDialog" => show_video_download_dialog(q),
        "showUpdateDialog" => show_update_dialog(q),
        "showImportConfigSheet" => show_import_config_sheet(q),
        "showXunleiLoginDialog" => show_xunlei_login_dialog(q),
        "showDriveCookieDialog" => show_drive_cookie_dialog(q),
        "showImmersiveConfirm" => show_immersive_confirm(q),
        "showModalBottomSheet" => show_modal_bottom_sheet(q),
        "actionButton" => action_button(q),
        "stepper" => stepper(q),
        "launchUrl" => launch_url(q),
        "openSpiderActionWeb" => open_spider_action_web(q),
        "openMediaLibraryIndexPage" => open_media_library_index_page(q),
        "launcher" => launcher(q),
        "executeOverride" => execute_override(q),
        "verifyGuardianPassword" => json!({"ok": verify_guardian_password(q)}),
        "buildFollowCatalogFromLines" => build_follow_catalog_from_lines(q),
        "deleteDownloadFile" => delete_download_file(q),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_routing_clamps() {
        assert_eq!(open_raw_playback(&json!({"episodes": []}))["opened"], false);
        let r = open_raw_playback(&json!({"episodes": [1, 2, 3], "initialIndex": 9, "observable": true}));
        assert_eq!(r["index"], 2);
        assert_eq!(r["embedded"], true);
        let v = open_vod_player(&json!({"episodes": [1, 2, 3], "historyEpisodeIndex": 1, "initialIndex": 2}));
        assert_eq!(v["index"], 1);
        assert_eq!(play_drive_share(&json!({"link": "https://x", "loginRequired": true}))["reason"], "login required");
    }

    #[test]
    fn guardian_and_catalog() {
        assert_eq!(verify_guardian_password(&json!({"hasPassword": false})), false);
        assert!(verify_guardian_password(&json!({"hasPassword": true, "input": "1234", "expected": "1234"})));
        assert!(!verify_guardian_password(&json!({"hasPassword": true, "input": "1235", "expected": "1234"})));
        let stale = build_follow_catalog_from_lines(&json!({"lines": [], "previous": {"workId": "w"}}));
        assert_eq!(stale["stale"], true);
        assert_eq!(build_follow_catalog_from_lines(&json!({"workId": "w", "lines": [{"episodes": [1]}]}))["stale"], false);
    }

    #[test]
    fn dialogs_and_guards() {
        assert_eq!(stepper(&json!({"value": 99, "min": 1, "max": 10}))["value"], 10);
        assert_eq!(launch_url(&json!({"url": "javascript:alert(1)"}))["launched"], false);
        assert_eq!(execute_override(&json!({"payload": ["a"], "confirmed": false}))["executed"], false);
        assert_eq!(delete_download_file(&json!({"path": "a/../b", "confirmed": true}))["deleted"], false);
        assert_eq!(show_hyms_captcha_dialog(&json!({"state": "failed"}))["retryable"], true);
    }
}
