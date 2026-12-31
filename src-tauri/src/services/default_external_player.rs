//! 默认外部播放器统一决策（对齐上游 `lib/ui/default_external_player.dart`）。
//!
//! 所有播放入口（详情 / 历史 / 收藏 / raw_play）必须走同一判定，
//! 避免设置里选了外部播放器却只在详情页生效；外部播放器接手后
//! 不再进入内置播放器，也不重复写观看历史。

use serde_json::{json, Value};

pub const BUILTIN: &str = "builtin";
pub const MPV: &str = "mpv";
pub const CUSTOM: &str = "custom";

pub fn normalize_default_player(setting: &str) -> &'static str {
    let s = setting.trim().to_ascii_lowercase();
    match s.as_str() {
        "libmpv" | "builtin" | "internal" | "" => BUILTIN,
        "mpv" | "yaozhi_mpv" | "yaozhi-mpv" => MPV,
        "custom" | "third_party" | "external" => CUSTOM,
        _ => {
            if s.contains("mpv") {
                MPV
            } else if s.is_empty() {
                BUILTIN
            } else {
                CUSTOM
            }
        }
    }
}

/// 统一决策：返回 `{"useExternal": bool, "reason": ..., "startSeconds": ..., "needsWarmup": ...}`。
pub fn decide(q: &Value) -> Value {
    let setting = q.get("setting").and_then(Value::as_str).unwrap_or("");
    let normalized = normalize_default_player(setting);
    let incognito = q.get("incognito").and_then(Value::as_bool).unwrap_or(false);
    let ephemeral = q.get("ephemeral").and_then(Value::as_bool).unwrap_or(false);
    // 对齐上游 8cbbe638：全局无痕与临时会话一致，不套用跳过片头片尾、不写历史。
    let private = ephemeral || incognito;
    if normalized == BUILTIN {
        return decision(false, "builtin", "设置为内置播放器，跳过外部播放器", 0, false, private);
    }
    let playable = q.get("playable").and_then(Value::as_bool).unwrap_or(false);
    let parse = q.get("parse").and_then(Value::as_i64).unwrap_or(0);
    let url = q.get("url").and_then(Value::as_str).unwrap_or("");
    if !playable || parse != 0 || super::play_page_unwrap::looks_like_image_media_url(url) {
        return decision(false, "unparsedPlay", "未解析的播放页需要内置页面的嗅探/交互", 0, false, private);
    }
    let server_media = q.get("serverMedia").and_then(Value::as_bool).unwrap_or(false);
    let has_headers = q
        .get("headers")
        .and_then(Value::as_object)
        .map(|m| !m.is_empty())
        .unwrap_or(false);
    if server_media && has_headers {
        return decision(false, "serverMediaHeaders", "媒体服务器取流带请求头，改用内置播放器", 0, false, private);
    }
    let intro_sec = if private {
        0
    } else {
        q.get("introSec").and_then(Value::as_i64).unwrap_or(0).max(0)
    };
    let start_ms = q.get("startMs").and_then(Value::as_i64).unwrap_or(0).max(0);
    let seconds = if start_ms > 0 { start_ms / 1000 } else { intro_sec };
    let needs_warmup = url.contains("/chunk") && url.contains("127.0.0.1");
    let mpv = normalized == MPV;
    let custom_path = q.get("customPath").and_then(Value::as_str).unwrap_or("").trim();
    let seek_args = if mpv {
        super::external_players::external_seek_args("mpv", seconds)
    } else if !custom_path.is_empty() {
        let kind = super::external_players::external_player_kind(custom_path);
        super::external_players::external_seek_args(&kind, seconds)
    } else {
        Vec::new()
    };
    // 对支持指定起播位置的播放器，续播时只交当前集，避免定位参数影响后续集。
    let multi_episode = q.get("episodeCount").and_then(Value::as_i64).unwrap_or(1) >= 2;
    let has_playlist = q.get("hasPlaylist").and_then(Value::as_bool).unwrap_or(multi_episode)
        && !(start_ms > 0 && (mpv || !seek_args.is_empty()))
        && multi_episode
        && !server_media
        && !has_headers;
    let legacy_direct_url = q.get("legacyDirectUrl").and_then(Value::as_bool).unwrap_or(false);
    let raw_url_for_history = if legacy_direct_url {
        ""
    } else {
        q.get("rawUrl").and_then(Value::as_str).unwrap_or(url)
    };

    let mut out = if mpv {
        let exe = q.get("mpvExe").and_then(Value::as_str).unwrap_or("").trim();
        if exe.is_empty() {
            decision(false, "mpvMissing", "Yaozhi MPV 未安装，已改用内置播放器", 0, false, private)
        } else {
            decision(true, "mpv", "MPV 已拉起", seconds, needs_warmup, private)
        }
    } else {
        if custom_path.is_empty() {
            return decision(false, "customMissing", "默认第三方播放器路径为空，回退内置播放器", 0, false, private);
        }
        let custom_exists = q
            .get("customExists")
            .and_then(Value::as_bool)
            .unwrap_or_else(|| std::path::Path::new(custom_path).exists());
        if !custom_exists {
            decision(false, "customNotFound", "默认第三方播放器文件不存在，已改用内置播放器", 0, false, private)
        } else {
            decision(true, "custom", "自定义播放器启动指令已发出", seconds, needs_warmup, private)
        }
    };
    out["private"] = json!(private);
    out["ephemeral"] = json!(ephemeral);
    out["hasPlaylist"] = json!(has_playlist);
    out["seekArgs"] = json!(seek_args);
    out["rawUrlForHistory"] = json!(raw_url_for_history);
    out["initialFromEpisode"] = json!(q.get("initialFromEpisode").and_then(Value::as_bool).unwrap_or(false));
    out
}

fn decision(use_external: bool, reason: &str, message: &str, start_seconds: i64, needs_warmup: bool, private: bool) -> Value {
    json!({
        "useExternal": use_external,
        "reason": reason,
        "message": message,
        "startSeconds": start_seconds,
        "needsWarmup": needs_warmup,
        "recordHistory": use_external && !private,
        "playBuiltin": !use_external,
    })
}

/// 对齐上游 `openVodPlayer`：观众房间内强制内嵌，非内嵌时按默认播放器判定。
pub fn should_use_external(q: &Value) -> bool {
    if q.get("forceEmbedded").and_then(Value::as_bool).unwrap_or(false) {
        return false;
    }
    if q.get("watchPartyAudience").and_then(Value::as_bool).unwrap_or(false) {
        return false;
    }
    let setting = q.get("setting").and_then(Value::as_str).unwrap_or("");
    let active = q.get("active").and_then(Value::as_bool).unwrap_or(true);
    active && !q.get("attempted").and_then(Value::as_bool).unwrap_or(false)
        && normalize_default_player(setting) != BUILTIN
}

/// 上游 `DefaultExternalPlayer.open` MPV 失败回退文案 1:1 委托。
pub fn fallback_message(q: &Value) -> Value {
    super::v372_upstream_remaining_ops::default_player_fallback_message_delegate(q)
}

/// 上游 `restoreHistoryPlaybackHeaders`、`useExternalPlaylist`、启动目标选择 1:1 委托。
pub fn restore_history_headers(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::restore_history_headers_delegate(q)
}
pub fn external_playlist_decision(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::external_playlist_decision_delegate(q)
}
pub fn external_destination(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::dispatch_v374("defaultExternalDestination", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

/// 上游 `boundQuarkUrl / supportsPlaybackScanLine` 1:1 委托。
pub fn bound_quark_url_decision(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("boundQuarkUrlDecision", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn playback_scan_line(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("supportsPlaybackScanLine", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "boundQuarkUrlDecision" => bound_quark_url_decision(q),
        "playbackScanLine" => playback_scan_line(q),
        "restoreHistoryPlaybackHeaders" => restore_history_headers(q),
        "useExternalPlaylistV374" => external_playlist_decision(q),
        "defaultExternalDestination" => external_destination(q),
        "normalize" => json!(normalize_default_player(q.get("setting").and_then(Value::as_str).unwrap_or(""))),
        "shouldUseExternal" => json!({ "useExternal": should_use_external(q) }),
        "decide" => decide(q),
        "fallbackMessage" => fallback_message(q),
        _ => json!({ "error": "unknown default_external_player action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_variants() {
        assert_eq!(normalize_default_player("libmpv"), BUILTIN);
        assert_eq!(normalize_default_player("mpv"), MPV);
        assert_eq!(normalize_default_player("custom"), CUSTOM);
        assert_eq!(normalize_default_player("PotPlayer"), CUSTOM);
    }

    #[test]
    fn never_bypass_builtin_for_unparsed_or_headers() {
        let mut q = json!({"setting": "custom", "customPath": "C:\\PotPlayer.exe", "customExists": true});
        assert_eq!(decide(&q)["reason"], "unparsedPlay");
        q["playable"] = json!(true);
        q["serverMedia"] = json!(true);
        q["headers"] = json!({"Authorization": "Bearer x"});
        assert_eq!(decide(&q)["reason"], "serverMediaHeaders");
    }

    #[test]
    fn warmup_and_incognito_intro() {
        let q = json!({
            "setting": "mpv", "mpvExe": "C:\\mpv.exe", "playable": true,
            "url": "http://127.0.0.1:9978/chunk?id=1", "introSec": 90, "incognito": true
        });
        let d = decide(&q);
        assert_eq!(d["needsWarmup"], true);
        assert_eq!(d["startSeconds"], 0);
        assert_eq!(d["playBuiltin"], false);
    }

    #[test]
    fn upstream_8cbbe638_resume_external_contract() {
        let q = json!({
            "setting": "mpv", "mpvExe": "C:\\mpv.exe", "playable": true,
            "url": "https://cdn.example.com/v.m3u8", "rawUrl": "https://site.example/play/1",
            "startMs": 125000, "introSec": 90, "episodeCount": 12
        });
        let d = decide(&q);
        assert_eq!(d["useExternal"], true);
        assert_eq!(d["startSeconds"], 125);
        assert_eq!(d["hasPlaylist"], false, "续播时只交当前集");
        assert_eq!(d["seekArgs"], json!(["--start=125"]));
        assert_eq!(d["rawUrlForHistory"], "https://site.example/play/1");
        assert_eq!(d["recordHistory"], true);

        let mut ep = q.clone();
        ep["ephemeral"] = json!(true);
        ep["legacyDirectUrl"] = json!(true);
        let d2 = decide(&ep);
        assert_eq!(d2["private"], true);
        assert_eq!(d2["recordHistory"], false);
        assert_eq!(d2["rawUrlForHistory"], "");
        assert_eq!(d2["startSeconds"], 125, "显式 startMs 不受无痕影响，只跳过片头");

        assert!(!should_use_external(&json!({"setting": "mpv", "forceEmbedded": true})));
        assert!(!should_use_external(&json!({"setting": "mpv", "watchPartyAudience": true})));
        assert!(should_use_external(&json!({"setting": "mpv"})));
        assert!(!should_use_external(&json!({"setting": "builtin"})));
    }
}
