//! v3.35 上游 UI 功能入口与文案规则集中落地（纯决策，无 IO）。
//! 对照上游 `lib/ui/pages/settings/source_widgets.dart`、`settings/dialogs.dart`、
//! `settings_page.dart`、`ui/pages/downloads_page.dart`、`ui/pages/player/assistant_part.dart`、
//! `ui/pages/player/playback_part.dart`、`ui/immersive/settings/group_appearance.dart`、
//! `ui/widgets/follow_center/*`、`ui/widgets/watch_party_panel.dart` 等。

use serde_json::{json, Value};

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn i(v: &Value, key: &str, fallback: i64) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(fallback)
}

fn b(v: &Value, key: &str, fallback: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(fallback)
}

const SITE_EXT_TEMPLATE: &str = "{\n  \"siteUrl\": \"https://example.com\"\n}";
const HIKER_EXT_TEMPLATE: &str = "{\n  \"url\": \"https://example.com\",\n  \"list\": \".video-list li\",\n  \"name\": \".title\",\n  \"pic\": \"img@src\",\n  \"urlKey\": \"a@href\"\n}";

/// 上游 `_validateExt`：仅当以 `{` 或 `[` 开头时强制 JSON 合法，否则原样传给蜘蛛。
pub fn validate_ext(raw: &str) -> (Option<String>, String) {
    let text = raw.trim();
    if text.is_empty() {
        return (None, String::new());
    }
    if !text.starts_with('{') && !text.starts_with('[') {
        return (None, "非 JSON 内容会原样传给蜘蛛".to_string());
    }
    match serde_json::from_str::<Value>(text) {
        Ok(_) => (None, "JSON 合法".to_string()),
        Err(e) => (Some(format!("ext 不是合法 JSON：{e}")), String::new()),
    }
}

/// 上游 `_save`：api 必填、type 可解析则覆盖、timeout 限制 5..60、ext 合法、其余字段 trim。
pub fn normalize_site_edit(q: &Value) -> Value {
    let name = s(q, "name");
    let api = s(q, "api");
    let raw_type = s(q, "type");
    let raw_timeout = s(q, "timeout");
    let ext = s(q, "ext");
    let jar = s(q, "jar");
    let play_url = s(q, "playUrl");
    let click = s(q, "click");
    let style = s(q, "style");
    let (ext_error, ext_hint) = validate_ext(&ext);
    let mut errors: Vec<String> = Vec::new();
    if api.is_empty() {
        errors.push("地址不能为空".to_string());
    }
    if let Some(e) = ext_error {
        errors.push(e);
    }
    let site_type = raw_type.parse::<i32>().ok();
    let timeout = raw_timeout
        .parse::<i64>()
        .ok()
        .map(|v| v.clamp(5, 60));
    json!({
        "ok": errors.is_empty(),
        "errors": errors,
        "extHint": ext_hint,
        "site": {
            "name": name,
            "api": api,
            "type": site_type,
            "timeout": timeout,
            "jar": jar,
            "playUrl": play_url,
            "click": click,
            "style": style,
            "ext": ext,
        }
    })
}

/// 上游 video_download_dialog：只接受 https:// 或 magnet:?xt=urn:btih:。
pub fn parse_download_input(raw: &str) -> Result<&'static str, String> {
    let t = raw.trim();
    if t.starts_with("https://") {
        return Ok("https");
    }
    if t.to_lowercase().starts_with("magnet:?xt=urn:btih:") {
        return Ok("magnet");
    }
    Err("请输入 https:// 链接或 magnet:?xt=urn:btih: 磁力链接".to_string())
}

/// 上游 TMDB 凭据口径：v3 为 32 位十六进制 api_key，v4 为 eyJ 开头的读访问令牌；两者都填时优先 v4。
pub fn tmdb_credential(v3: &str, v4: &str) -> Value {
    let v3 = v3.trim();
    let v4 = v4.trim();
    let v3_ok = v3.len() == 32 && v3.chars().all(|c| c.is_ascii_hexdigit());
    let v4_ok = v4.starts_with("eyJ") && v4.len() > 30;
    let (kind, filled, label) = if v4_ok {
        ("v4", true, "TMDB v4 读访问令牌")
    } else if v3_ok {
        ("v3", true, "TMDB v3 API 密钥")
    } else {
        ("none", false, "TMDB 未配置")
    };
    json!({
        "kind": kind, "filled": filled, "label": label,
        "v3Valid": v3_ok, "v4Valid": v4_ok,
        "v3Hint": "32 位十六进制，请求时作为 api_key 参数",
        "v4Hint": "eyJ 开头的长串，请求时放在 Authorization 头",
        "testTitle": "流浪地球（2019）",
    })
}

/// 上游 group_appearance.dart 主题色 5 档。
pub fn accent_options(index: i64) -> Value {
    let names = ["抹茶绿", "雾蓝", "暖橙", "薰衣草", "莓红"];
    let colors = ["#8fbf8f", "#79a8d6", "#df9a62", "#b396d8", "#d97b8b"];
    let idx = index.clamp(0, 4) as usize;
    json!({
        "options": names.iter().enumerate().map(|(i, n)| json!({"value": i, "label": n, "color": colors[i]})).collect::<Vec<_>>(),
        "selected": idx,
        "label": names[idx],
        "color": colors[idx],
        "hint": "强调色，影响焦点描边与选中态",
    })
}

/// 上游设置页数据清理与备份动作。
pub fn backup_data_action(action: &str) -> Value {
    let known = [
        "exportSettingsBackup", "importSettingsBackup", "exportSkipSegments",
        "restoreAll", "clearWatchHistory", "clearFavorites", "clearSearchHistory",
    ];
    let labels = [
        "导出设置备份", "导入设置备份", "导出片头片尾",
        "全部恢复", "清空观看历史", "清空收藏", "清空搜索历史",
    ];
    let idx = known.iter().position(|k| *k == action);
    json!({
        "ok": idx.is_some(),
        "action": action,
        "label": idx.map(|i| labels[i]).unwrap_or(""),
        "mergeHint": "合并 JSON 记录；同键以导入文件为准",
        "confirmRequired": matches!(action, "restoreAll" | "clearWatchHistory" | "clearFavorites" | "clearSearchHistory"),
    })
}

/// 上游 follow_calendar_view：周导航及三类统计口径。
pub fn follow_calendar_nav(q: &Value) -> Value {
    let offset = i(q, "weekOffset", 0);
    let watched = b(q, "watched", false);
    json!({
        "weekOffset": offset,
        "prevLabel": "上周", "nextLabel": "下周",
        "todayLabel": "今日更新", "unwatchedLabel": "更新未看", "expectedLabel": "今日预计",
        "progressLabel": if watched { "标为已看" } else { "标为未看" },
        "canWatchTo": "可看至",
    })
}

/// 上游 follow_center 多选、分组与剧集面板动作。
pub fn follow_bulk_action(action: &str, count: usize) -> Value {
    let known = [
        "searchWorks", "openWatchlist", "newGroup", "renameGroup", "moveTo",
        "selectAll", "markWatched", "markUnwatched", "removeFromGroup",
        "closeEpisodesPanel", "closeMovePanel", "closePrefsPanel",
    ];
    let labels = [
        "搜索作品", "片单", "新建分组", "重命名", "移动到…", "全选当前",
        "标为已看", "标为未看", "移出分组", "关闭剧集面板", "关闭移动面板", "关闭偏好面板",
    ];
    let idx = known.iter().position(|k| *k == action);
    json!({
        "ok": idx.is_some(),
        "action": action,
        "label": idx.map(|k| labels[k]).unwrap_or(""),
        "count": count,
        "groupHint": "只移出自定义分组，追剧状态不变",
        "episodeHint": "特别篇不计入正片进度与更新；身份待确认的剧集不会自动续看",
    })
}

/// 上游 downloads_page 批量动作与速度显示。
pub fn download_bulk_action(action: &str, down_bps: u64, up_bps: u64) -> Value {
    let known = ["pauseAll", "resumeAll", "clearFinished", "addTask"];
    let labels = ["全部暂停", "全部继续", "清空已结束", "添加任务"];
    let idx = known.iter().position(|k| *k == action);
    json!({
        "ok": idx.is_some(),
        "action": action,
        "label": idx.map(|i| labels[i]).unwrap_or(""),
        "inputHint": "https://… 或 magnet:?xt=urn:btih:…",
        "downSpeed": format_bps(down_bps),
        "upSpeed": format_bps(up_bps),
    })
}

fn format_bps(bps: u64) -> String {
    let units = ["B/s", "KB/s", "MB/s", "GB/s"];
    let mut v = bps as f64;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{v:.0} {}", units[i])
    } else {
        format!("{v:.1} {}", units[i])
    }
}

/// 上游 player assistant / playback_part 动作。
pub fn player_action(action: &str, delta_seconds: i64) -> Value {
    let known = [
        "renameBookmark", "confirmJump", "closeIntro", "lockGesture", "unlockGesture",
        "incognito", "seekBack10", "seekForward10", "pauseIntro", "confirmResume",
        "playWithMpv", "refreshStream", "openEpisodeWeb", "showPlayDetail",
        "btPlay", "copyMagnet", "relatedRecommendations",
    ];
    let labels = [
        "书签改名", "仍要跳转", "关闭简介", "已锁定", "锁定手势",
        "无痕播放", "减少 10 秒", "增加 10 秒", "暂停时显示简介", "确认续播",
        "用 MPV 播放", "刷新（重新取流）", "打开本集网页", "播放详情显示",
        "BT 播放", "复制磁力", "相关推荐",
    ];
    let idx = known.iter().position(|k| *k == action);
    json!({
        "ok": idx.is_some(),
        "action": action,
        "label": idx.map(|i| labels[i]).unwrap_or(""),
        "deltaSeconds": if action == "seekBack10" { -10 } else if action == "seekForward10" { 10 } else { delta_seconds },
        "bookmarkWarning": "时间轴可能不同：书签记录的片长与当前版本差异明显，跳转位置可能不准确，是否仍要跳转？",
        "incognitoHint": "无痕会话不保存视频书签",
        "lockedLabel": "已锁定",
    })
}

/// 上游 search_page / live_player_page / subtitle_menu 等入口文案。
pub fn entry_label(domain: &str) -> Value {
    let map: &[(&str, &[&str])] = &[
        ("search", &["显示全部清晰度", "选择搜索源", "全部源", "查看搜索语法", "没有可用的搜索源", "当前站点不支持搜索"]),
        ("livePlayer", &["全屏（Enter）", "切换频道", "按键提示", "选择线路"]),
        ("subtitle", &["精确毫秒，如 500 或 -250", "按这个词检索"]),
        ("update", &["取消下载", "稍后提醒"]),
        ("fonts", &["打开 BOOTH", "鸣谢 AI", "全部为 SIL Open Font License 1.1 字体，可免费商用。"]),
        ("family", &["新建档案", "档案列表", "儿童许可", "开启过滤"]),
        ("tvAssist", &["允许连接", "结束连接", "取消申请"]),
        ("watchParty", &["向房主要 MisaTV-XXXXXX", "发条消息…"]),
        ("history", &["重置筛选", "移除此记录"]),
        ("favorites", &["我的片单", "管理收藏", "清空收藏"]),
        ("livePage", &["导出 TXT（分组,#genre#）"]),
        ("sync", &["开始同步"]),
        ("mediaLibrary", &["清除搜索", "用户 ID（可选）", "重命名作品", "取消关联", "增量扫描", "疑似移动（需确认后才迁移历史与纠错）", "确认移动", "手动纠错", "拆分到独立作品", "清空索引与纠错"]),
        ("drive", &["清除 UC TV 授权？", "用于非会员 UC 原画", "粘贴迅雷 refresh_token"]),
        ("runtime", &["删除 Kazumi 规则", "删除 Yaozhi MPV 扩展？", "JVM 取数进程", "全部恢复", "审计进度", "频道数"]),
        ("home", &["登录 AList", "最近在看", "页码"]),
    ];
    let labels = map.iter().find(|(k, _)| *k == domain).map(|(_, v)| *v).unwrap_or(&[]);
    json!({"domain": domain, "ok": !labels.is_empty(), "labels": labels})
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action.as_str() {
        "validateExt" => {
            let (err, hint) = validate_ext(&s(q, "ext"));
            json!({"ok": err.is_none(), "error": err, "hint": hint})
        }
        "extTemplate" => {
            let kind = s(q, "template");
            json!({"template": if kind == "hiker" { HIKER_EXT_TEMPLATE } else { SITE_EXT_TEMPLATE }})
        }
        "normalizeSiteEdit" => normalize_site_edit(q),
        "parseDownloadInput" => match parse_download_input(&s(q, "input")) {
            Ok(kind) => json!({"ok": true, "kind": kind}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        "tmdbCredential" => tmdb_credential(&s(q, "v3"), &s(q, "v4")),
        "accentOptions" => accent_options(i(q, "index", 0)),
        "backupDataAction" => backup_data_action(&s(q, "target")),
        "followCalendarNav" => follow_calendar_nav(q),
        "followBulkAction" => follow_bulk_action(&s(q, "target"), q.get("count").and_then(Value::as_u64).unwrap_or(0) as usize),
        "downloadBulkAction" => download_bulk_action(&s(q, "target"), q.get("downBps").and_then(Value::as_u64).unwrap_or(0), q.get("upBps").and_then(Value::as_u64).unwrap_or(0)),
        "playerAction" => player_action(&s(q, "target"), i(q, "deltaSeconds", 0)),
        "entryLabel" => entry_label(&s(q, "domain")),
        _ => json!({"ok": false, "error": format!("unknown v335_ui_parity_ops action: {action}")}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ext_validation_upstream_rule() {
        assert_eq!(validate_ext(""), (None, String::new()));
        assert_eq!(validate_ext("encrypted-blob").1, "非 JSON 内容会原样传给蜘蛛");
        assert_eq!(validate_ext("{\"siteUrl\":\"https://a.com\"}").1, "JSON 合法");
        assert!(validate_ext("{broken").0.is_some());
        assert_eq!(validate_ext("[1,2]").1, "JSON 合法");
    }

    #[test]
    fn ext_templates_match_upstream() {
        assert_eq!(SITE_EXT_TEMPLATE, "{\n  \"siteUrl\": \"https://example.com\"\n}");
        assert!(HIKER_EXT_TEMPLATE.contains("\"urlKey\": \"a@href\""));
        assert_eq!(handle(&json!({"action":"extTemplate","template":"hiker"}))["template"], HIKER_EXT_TEMPLATE);
    }

    #[test]
    fn site_edit_normalization() {
        let r = normalize_site_edit(&json!({"api":"https://a.com","type":"3","timeout":"999","ext":"{bad"}));
        assert_eq!(r["ok"], false);
        assert_eq!(r["site"]["timeout"], 60);
        assert_eq!(r["site"]["type"], 3);
        let r = normalize_site_edit(&json!({"api":"csp_NewDouBanGuard","timeout":"1","ext":"{}"}));
        assert_eq!(r["ok"], true);
        assert_eq!(r["site"]["timeout"], 5);
    }

    #[test]
    fn download_input_validation() {
        assert_eq!(parse_download_input("https://a.com/b.mp4").ok(), Some("https"));
        assert_eq!(parse_download_input("MAGNET:?XT=URN:BTIH:abc").ok(), Some("magnet"));
        assert!(parse_download_input("http://a.com").is_err());
    }

    #[test]
    fn tmdb_credential_prefers_v4() {
        let v3 = "0123456789abcdef0123456789abcdef";
        assert_eq!(tmdb_credential(v3, "")["kind"], "v3");
        assert_eq!(tmdb_credential(v3, "eyJhbGciOiJIUzI1NiJ9.abcdefghijklmnop")["kind"], "v4");
        assert_eq!(tmdb_credential("short", "short")["label"], "TMDB 未配置");
    }

    #[test]
    fn accent_and_backup_actions() {
        assert_eq!(accent_options(3)["label"], "薰衣草");
        assert_eq!(accent_options(4)["label"], "莓红");
        assert_eq!(backup_data_action("exportSettingsBackup")["label"], "导出设置备份");
        assert_eq!(backup_data_action("clearFavorites")["confirmRequired"], true);
    }

    #[test]
    fn follow_download_player_entries() {
        assert_eq!(follow_calendar_nav(&json!({}))["todayLabel"], "今日更新");
        assert_eq!(follow_bulk_action("selectAll", 3)["label"], "全选当前");
        assert_eq!(download_bulk_action("pauseAll", 2 * 1024 * 1024, 1024)["downSpeed"], "2.0 MB/s");
        assert_eq!(player_action("seekBack10", 0)["deltaSeconds"], -10);
        assert_eq!(player_action("seekForward10", 0)["deltaSeconds"], 10);
        assert_eq!(player_action("renameBookmark", 0)["label"], "书签改名");
        assert_eq!(entry_label("livePlayer")["labels"][0], "全屏（Enter）");
    }
}
