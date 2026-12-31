//! Windows 第三方外部播放器探测与起播参数规则
//! （对齐上游 `services/player/external_players.dart`）。
//!
//! - 按可执行文件名推断 kind（potplayer / vlc / mpv / mpc-hc / custom）；
//! - 候选路径顺序即优先级；用户手动添加的播放器排在自动探测结果前面；
//! - 同路径（大小写不敏感）只保留第一个；
//! - 各播放器「从第 N 秒起播」语法不兼容，未知类型不传参数。

use std::path::Path;

use serde_json::{json, Value};

pub fn external_player_kind(path: &str) -> String {
    let name = path.replace('\\', "/").rsplit('/').next().unwrap_or("").to_lowercase();
    let base = name.strip_suffix(".exe").unwrap_or(&name);
    if base.starts_with("potplayer") {
        "potplayer"
    } else if base == "vlc" {
        "vlc"
    } else if base.starts_with("mpv") {
        "mpv"
    } else if base.starts_with("mpc-hc") || base.starts_with("mpc_hc") {
        "mpc-hc"
    } else {
        "custom"
    }
    .to_string()
}

pub fn external_player_display_name(path: &str) -> String {
    let name = path.replace('\\', "/").rsplit('/').next().unwrap_or("").trim().to_string();
    if name.is_empty() {
        return "播放器".to_string();
    }
    let lower = name.to_lowercase();
    if lower.ends_with(".exe") {
        name[..name.len() - 4].to_string()
    } else {
        name
    }
}

pub fn player_candidates(env: &Value) -> Vec<Value> {
    let get = |k: &str, def: &str| {
        env.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(def).to_string()
    };
    let pf = get("ProgramFiles", r"C:\Program Files");
    let pf86 = get("ProgramFiles(x86)", r"C:\Program Files (x86)");
    let la = env.get("LOCALAPPDATA").and_then(Value::as_str).unwrap_or("").to_string();
    let mut out = Vec::new();
    let mut add = |id: &str, name: &str, path: String| {
        if !path.trim().is_empty() {
            out.push(json!({"id": id, "name": name, "path": path, "isCustom": false}));
        }
    };
    add("potplayer", "PotPlayer", format!("{pf}\\DAUM\\PotPlayer\\PotPlayerMini64.exe"));
    add("potplayer", "PotPlayer", format!("{pf}\\PotPlayer\\PotPlayerMini64.exe"));
    if !la.is_empty() {
        add("potplayer", "PotPlayer", format!("{la}\\Programs\\PotPlayer\\PotPlayerMini64.exe"));
    }
    add("potplayer", "PotPlayer", format!("{pf}\\DAUM\\PotPlayer\\PotPlayerMini.exe"));
    add("vlc", "VLC", format!("{pf}\\VideoLAN\\VLC\\vlc.exe"));
    add("vlc", "VLC", format!("{pf86}\\VideoLAN\\VLC\\vlc.exe"));
    if !la.is_empty() {
        add("vlc", "VLC", format!("{la}\\Programs\\VideoLAN\\VLC\\vlc.exe"));
    }
    add("mpv", "mpv", format!("{pf}\\mpv\\mpv.exe"));
    add("mpv", "mpv.net", format!("{pf}\\mpv.net\\mpvnet.exe"));
    if !la.is_empty() {
        add("mpv", "mpv", format!("{la}\\Programs\\mpv\\mpv.exe"));
    }
    add("mpc-hc", "MPC-HC", format!("{pf}\\K-Lite Codec Pack\\MPC-HC64\\mpc-hc64.exe"));
    add("mpc-hc", "MPC-HC", format!("{pf}\\MPC-HC\\mpc-hc64.exe"));
    add("mpc-hc", "MPC-HC", format!("{pf86}\\K-Lite Codec Pack\\MPC-HC64\\mpc-hc64.exe"));
    out
}

pub fn pick_players(candidates: &[Value], exists: &dyn Fn(&str) -> bool) -> Vec<Value> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for c in candidates {
        let path = c.get("path").and_then(Value::as_str).unwrap_or("");
        if !seen.insert(path.to_lowercase()) {
            continue;
        }
        if exists(path) {
            out.push(c.clone());
        }
    }
    out
}

/// 用户手动添加排在自动探测前，按 `exists` 过滤真实存在的路径。
pub fn detect_players(custom: &[Value], env: &Value, is_windows: bool, exists: &dyn Fn(&str) -> bool) -> Vec<Value> {
    if !is_windows {
        return Vec::new();
    }
    let mut merged = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for player in custom {
        let path = player.get("path").and_then(Value::as_str).unwrap_or("").trim().to_string();
        if path.is_empty() || !seen.insert(path.to_lowercase()) {
            continue;
        }
        let raw_id = player.get("id").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let kind = if raw_id.is_empty() || raw_id == "custom" {
            external_player_kind(&path)
        } else {
            raw_id
        };
        let name = player.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string();
        merged.push(json!({
            "id": kind,
            "name": if name.is_empty() { external_player_display_name(&path) } else { name },
            "path": path,
            "isCustom": true,
        }));
    }
    let installed = pick_players(&player_candidates(env), exists);
    for player in installed {
        let path = player.get("path").and_then(Value::as_str).unwrap_or("");
        if seen.insert(path.to_lowercase()) {
            merged.push(player);
        }
    }
    merged
}

pub fn external_player_exists(path: &str) -> bool {
    if path.trim().is_empty() {
        return false;
    }
    Path::new(path).is_file()
}

/// 「从第 N 秒起播」参数（未知播放器不传）。
pub fn external_seek_args(player_id: &str, seconds: i64) -> Vec<String> {
    let s = seconds.max(0);
    if s <= 0 {
        return Vec::new();
    }
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let sec = s % 60;
    let hhmmss = format!("{h}:{m:02}:{sec:02}");
    match player_id {
        "potplayer" => vec![format!("/seek={hhmmss}")],
        "vlc" => vec![format!("--start-time={s}")],
        "mpv" => vec![format!("--start={s}")],
        _ => Vec::new(),
    }
}

/// 上游 `externalMediaUrl / externalPlaylistRemoteSigned / externalPlayerKind` 1:1 委托。
pub fn external_media_url_v374(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::dispatch_v374("externalMediaUrl", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn remote_signed_playlist(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::dispatch_v374("externalPlaylistRemoteSigned", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn player_kind_v374(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::dispatch_v374("externalPlayerKind", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

/// 上游 `quarkDownload404 / authProviderOf / driveHintFromFlag` 1:1 委托。
pub fn quark_download_404_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("quarkDownload404", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn auth_provider_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("authProviderOf", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn drive_hint_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("driveHintFromFlag", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let env = q.get("env").cloned().unwrap_or(json!({}));
    let custom = q.get("custom").and_then(Value::as_array).cloned().unwrap_or_default();
    let exists = |p: &str| external_player_exists(p);
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "quarkDownload404V375" => quark_download_404_v375(q),
        "authProviderV375" => auth_provider_v375(q),
        "driveHintV375" => drive_hint_v375(q),
        "externalMediaUrlV374" => external_media_url_v374(q),
        "remoteSignedPlaylist" => remote_signed_playlist(q),
        "playerKindV374" => player_kind_v374(q),
        "kind" => json!({ "kind": external_player_kind(s("path")) }),
        "displayName" => json!({ "name": external_player_display_name(s("path")) }),
        "exists" => json!({ "exists": external_player_exists(s("path")) }),
        "candidates" => json!({ "candidates": player_candidates(&env) }),
        "detect" => json!({
            "players": detect_players(
                &custom, &env, q.get("isWindows").and_then(Value::as_bool).unwrap_or(true), &exists
            )
        }),
        "seekArgs" => json!({ "args": external_seek_args(s("playerId"), q.get("seconds").and_then(Value::as_i64).unwrap_or(0)) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_and_display_name() {
        assert_eq!(external_player_kind(r"C:\Program Files\DAUM\PotPlayer\PotPlayerMini64.exe"), "potplayer");
        assert_eq!(external_player_kind("vlc.exe"), "vlc");
        assert_eq!(external_player_kind("mpvnet.exe"), "mpv");
        assert_eq!(external_player_kind("MPC-HC64.exe"), "mpc-hc");
        assert_eq!(external_player_kind("weird.exe"), "custom");
        assert_eq!(external_player_display_name(r"C:\a\VLC.EXE"), "VLC");
    }

    #[test]
    fn candidates_and_dedupe() {
        let env = json!({"ProgramFiles": r"C:\PF", "ProgramFiles(x86)": r"C:\PF86", "LOCALAPPDATA": r"C:\LA"});
        let c = player_candidates(&env);
        assert_eq!(c.len(), 13);
        let picked = pick_players(&c, &|p| p.contains("PotPlayerMini64.exe") || p.contains("vlc.exe"));
        assert_eq!(picked.len(), 6);
    }

    #[test]
    fn custom_first_and_seek_args() {
        let custom = vec![json!({"id": "custom", "name": "", "path": r"D:\tools\MyPlayer.exe"})];
        let env = json!({});
        let players = detect_players(&custom, &env, true, &|_| false);
        assert_eq!(players.len(), 1);
        assert_eq!(players[0]["id"], "custom");
        assert_eq!(players[0]["name"], "MyPlayer");
        assert_eq!(external_seek_args("potplayer", 3661), vec!["/seek=1:01:01"]);
        assert_eq!(external_seek_args("vlc", 90), vec!["--start-time=90"]);
        assert_eq!(external_seek_args("mpv", 90), vec!["--start=90"]);
        assert!(external_seek_args("custom", 90).is_empty());
        assert!(external_seek_args("mpv", 0).is_empty());
        assert!(detect_players(&custom, &env, false, &|_| true).is_empty());
    }
}
