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
    if normalized == BUILTIN {
        return decision(false, "builtin", "设置为内置播放器，跳过外部播放器", 0, false, incognito);
    }
    let playable = q.get("playable").and_then(Value::as_bool).unwrap_or(false);
    let parse = q.get("parse").and_then(Value::as_i64).unwrap_or(0);
    if !playable || parse != 0 {
        return decision(false, "unparsedPlay", "未解析的播放页需要内置页面的嗅探/交互", 0, false, incognito);
    }
    let server_media = q.get("serverMedia").and_then(Value::as_bool).unwrap_or(false);
    let has_headers = q
        .get("headers")
        .and_then(Value::as_object)
        .map(|m| !m.is_empty())
        .unwrap_or(false);
    if server_media && has_headers {
        return decision(false, "serverMediaHeaders", "媒体服务器取流带请求头，改用内置播放器", 0, false, incognito);
    }
    let intro_sec = if incognito {
        0
    } else {
        q.get("introSec").and_then(Value::as_i64).unwrap_or(0).max(0)
    };
    let start_ms = q.get("startMs").and_then(Value::as_i64).unwrap_or(0).max(0);
    let seconds = if start_ms > 0 { start_ms / 1000 } else { intro_sec };
    let url = q.get("url").and_then(Value::as_str).unwrap_or("");
    let needs_warmup = url.contains("/chunk") && url.contains("127.0.0.1");

    if normalized == MPV {
        let exe = q.get("mpvExe").and_then(Value::as_str).unwrap_or("").trim();
        if exe.is_empty() {
            return decision(false, "mpvMissing", "Yaozhi MPV 未安装，已改用内置播放器", 0, false, incognito);
        }
        return decision(true, "mpv", "MPV 已拉起", seconds, needs_warmup, incognito);
    }
    let custom_path = q.get("customPath").and_then(Value::as_str).unwrap_or("").trim();
    if custom_path.is_empty() {
        return decision(false, "customMissing", "默认第三方播放器路径为空，回退内置播放器", 0, false, incognito);
    }
    let custom_exists = q
        .get("customExists")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| std::path::Path::new(custom_path).exists());
    if !custom_exists {
        return decision(false, "customNotFound", "默认第三方播放器文件不存在，已改用内置播放器", 0, false, incognito);
    }
    decision(true, "custom", "自定义播放器启动指令已发出", seconds, needs_warmup, incognito)
}

fn decision(use_external: bool, reason: &str, message: &str, start_seconds: i64, needs_warmup: bool, incognito: bool) -> Value {
    json!({
        "useExternal": use_external,
        "reason": reason,
        "message": message,
        "startSeconds": start_seconds,
        "needsWarmup": needs_warmup,
        "recordHistory": use_external && !incognito,
        "playBuiltin": !use_external,
    })
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "normalize" => json!(normalize_default_player(q.get("setting").and_then(Value::as_str).unwrap_or(""))),
        "decide" => decide(q),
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
}
