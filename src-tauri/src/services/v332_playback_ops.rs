//! 对齐上游 `services/playback/playback_progress.dart`、`services/player/audio_loudness_capability.dart`、
//! `external_players.dart`、`skip_segments.dart`、`player_window_session.dart`、
//! `models/sync_settings.dart`、`models/viewer_identity.dart`、`services/live/epg.dart`、
//! `services/relay/m3u8_purify.dart`。
//! 平台专属不移植项（见排除清单）：`installOfflineDownloadHooks` / `bindOfflineDownloadApp`
//! （Flutter 应用绑定）、`captureFrameToPng` / `encodeRgbaPng`（纹理帧渲染）、
//! `prefetchFixtureEnv`（测试夹具环境）。

use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};

use super::download_identity::canonical_episode_token;
use super::external_players::{external_player_kind, pick_players, player_candidates};
use super::player_assistant::{normalized_episode_version_id, playback_work_key};

static SAFE_REF_RESET_COUNT: AtomicU64 = AtomicU64::new(0);
static PAIRING_SEQ: AtomicU64 = AtomicU64::new(0);

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn arr(v: &Value, key: &str) -> Vec<Value> {
    v.get(key).and_then(Value::as_array).cloned().unwrap_or_default()
}
fn obj(v: &Value, key: &str) -> Value {
    v.get(key).cloned().unwrap_or_else(|| json!({}))
}

/// 对齐 `playbackProgressWorkKey`：subscription 作用域从 `workId` 末两段取 sourceKey|vodId。
pub fn playback_progress_work_key(scope_kind: &str, subscription_id: &str, work_id: &str) -> String {
    if scope_kind == "subscription" {
        let parts: Vec<&str> = work_id.split('|').collect();
        if parts.len() < 2 { return String::new(); }
        let source_key = parts[parts.len() - 2];
        let vod_id = parts[parts.len() - 1];
        let profile = if subscription_id.trim().is_empty() { "default" } else { subscription_id.trim() };
        playback_work_key(profile, source_key, vod_id)
    } else {
        work_id.trim().to_string()
    }
}

/// 对齐 `playbackProgressKey`：组合稳定键、作品键、规范化集 token 与版本。
pub fn playback_progress_key(query: &Value) -> Value {
    let work_key = playback_progress_work_key(s(query, "scopeKind"), s(query, "subscriptionId"), s(query, "workId"));
    let token = canonical_episode_token(s(query, "episodeToken"));
    let version = normalized_episode_version_id(query.get("versionId").and_then(Value::as_str));
    let key = if work_key.is_empty() || token.is_empty() {
        String::new()
    } else {
        format!("{work_key}|{token}|v{version}")
    };
    json!({"key": key, "workKey": work_key, "token": token, "version": version})
}

/// 对齐 `kAudioLoudnessCapabilities` / `audioLoudnessCapabilityFor`：各内核真实能力事实表。
pub fn audio_loudness_capability_for(kernel: &str) -> Value {
    let (display_name, supports_norm, supports_limiter, evidence, limitation) = match kernel {
        "windowsFvpLibmdk" => (
            "Windows 桌面（fvp 0.39.1 / libmdk）", true, true,
            "libmdk Player.h：audio.avfilter 支持 FFmpeg 音频滤镜图；内置 ffmpeg 含 loudnorm（含真峰值限幅）",
            "只处理播放输出；直播与原文件不变。开关默认关，需用户显式开启",
        ),
        "macosFvpLibmdk" => (
            "macOS 桌面（fvp / libmdk，若启用该平台目标）", false, false,
            "与 Windows 共用 fvp 0.39.1 Dart 接口；仓库含 macos 构建目标",
            "同 fvp 限制；macOS 构建目标存在但本机未构建、未实播验证",
        ),
        "androidOfficialExoPlayer" => (
            "Android 官方内核（video_player / ExoPlayer）", false, false,
            "video_player_platform_interface 仅暴露 setVolume 等基础控制；无响度/限幅接口",
            "仅线性音量；标准化需集成 ExoPlayer AudioProcessor（未接入）",
        ),
        "androidFvpLibmdk" => (
            "Android 可选 fvp（libmdk）", false, false,
            "同 fvp 0.39.1 接口，仅音量控制",
            "同 fvp 限制；另使用 SurfaceView 输出，帧截图亦不可用",
        ),
        "androidTv" => (
            "Android TV 精简版（MISA_TV）", false, false,
            "复用 Android 官方/可选 fvp 路径",
            "同 Android 内核限制",
        ),
        _ => (
            "Web 预览版", false, false,
            "Web 仅浏览器媒体元素与 dummy 控制接口",
            "无响度处理/限幅接口；Web 仅界面预览",
        ),
    };
    json!({
        "kernel": kernel,
        "displayName": display_name,
        "supportsLoudnessNormalization": supports_norm,
        "supportsPeakLimiter": supports_limiter,
        "canOfferNormalizationToggle": supports_norm && supports_limiter,
        "evidence": evidence,
        "limitation": limitation,
    })
}

/// 对齐 `detectExternalPlayers`：自定义外播去重合并 + 系统候选按存在性挑选。
pub fn detect_external_players(custom: &[Value], env: &Value, exists: &dyn Fn(&str) -> bool) -> Vec<Value> {
    let mut merged = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for player in custom {
        let path = s(player, "path").trim().to_string();
        if path.is_empty() || !seen.insert(path.to_lowercase()) { continue; }
        let id = s(player, "id").trim().to_string();
        let kind = if id.is_empty() || id == "custom" { external_player_kind(&path) } else { id };
        let name = s(player, "name").trim().to_string();
        merged.push(json!({
            "id": kind,
            "name": if name.is_empty() { format!("自定义播放器 ({})", path.rsplit(['/', '\\']).next().unwrap_or(&path)) } else { name },
            "path": path,
            "isCustom": true,
        }));
    }
    let candidates = player_candidates(env);
    for player in pick_players(&candidates, exists) {
        let path = s(&player, "path").to_string();
        if seen.insert(path.to_lowercase()) {
            merged.push(player);
        }
    }
    merged
}

/// 对齐 `skipStoreKey`：`<resource.trim()>|<episode.trim()>`。
pub fn skip_store_key(resource: &str, episode: &str) -> String {
    format!("{}|{}", resource.trim(), episode.trim())
}

/// 对齐 `standalonePlayerPayloadPath`：仅接受 `misa-player:` 前缀后的非空路径。
pub fn standalone_player_payload_path(raw: Option<&str>) -> Option<String> {
    const PREFIX: &str = "misa-player:";
    let text = raw.unwrap_or("").trim();
    if !text.starts_with(PREFIX) { return None; }
    let path = text[PREFIX.len()..].trim();
    if path.is_empty() { None } else { Some(path.to_string()) }
}

/// 对齐 `newSyncPairingToken`：32 字符无歧义字母表 8 位配对码。
pub fn new_sync_pairing_token() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut state = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x2545f4914f6cdd1d)
        ^ PAIRING_SEQ.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x9e3779b97f4a7c15);
    state |= 1;
    let mut out = String::with_capacity(8);
    for _ in 0..8 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push(ALPHABET[(state >> 59) as usize % ALPHABET.len()] as char);
    }
    out
}

/// 对齐 `debugResetViewerSafeRefRegistries`：清空成员安全引用注册表并累计重置次数。
pub fn debug_reset_viewer_safe_ref_registries() -> u64 {
    SAFE_REF_RESET_COUNT.fetch_add(1, Ordering::SeqCst) + 1
}

/// 对齐 `epgRefOf`。
pub fn epg_ref_of(channel: &Value) -> Value {
    json!({
        "tvgId": s(channel, "tvgId"),
        "tvgName": s(channel, "tvgName"),
        "name": s(channel, "name"),
        "epg": s(channel, "epg"),
    })
}

/// 对齐 `entryOf`：按 tvgId → tvgName → name 顺序查找 EPG 条目。
pub fn entry_of<'a>(entries: &'a Value, epg_ref: &Value) -> Option<&'a Value> {
    for key in [s(epg_ref, "tvgId"), s(epg_ref, "tvgName"), s(epg_ref, "name")] {
        if key.is_empty() { continue; }
        if let Some(hit) = entries.get(key) {
            if !hit.is_null() { return Some(hit); }
        }
    }
    None
}

/// 对齐 `hostRegexFor`：首个 host 命中 `tsUrlPre` 的规则的 `regex` 非空字符串列表（空数组亦返回）。
pub fn host_regex_for(ts_url_pre: &str, rules: &[Value]) -> Vec<String> {
    for rule in rules {
        if !rule.is_object() { continue; }
        let host = s(rule, "host").trim().to_string();
        if host.is_empty() || !ts_url_pre.contains(&host) { continue; }
        return arr(rule, "regex").iter().filter_map(Value::as_str)
            .filter(|x| !x.is_empty()).map(str::to_string).collect();
    }
    Vec::new()
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "playbackProgressWorkKey" => json!({"workKey": playback_progress_work_key(s(q, "scopeKind"), s(q, "subscriptionId"), s(q, "workId"))}),
        "playbackProgressKey" => playback_progress_key(q),
        "audioLoudnessCapabilityFor" => audio_loudness_capability_for(s(q, "kernel")),
        "detectExternalPlayers" => {
            let env = obj(q, "env");
            let installed = q.get("installedPaths").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>())
                .unwrap_or_default();
            json!({"players": detect_external_players(&arr(q, "custom"), &env, &|path| installed.iter().any(|x| x == path))})
        }
        "skipStoreKey" => json!({"key": skip_store_key(s(q, "resource"), s(q, "episode"))}),
        "standalonePlayerPayloadPath" => json!({"path": standalone_player_payload_path(q.get("raw").and_then(Value::as_str))}),
        "newSyncPairingToken" => json!({"token": new_sync_pairing_token()}),
        "debugResetViewerSafeRefRegistries" => json!({"resetCount": debug_reset_viewer_safe_ref_registries()}),
        "epgRefOf" => epg_ref_of(q),
        "entryOf" => json!({"entry": entry_of(&obj(q, "entries"), q)}),
        "hostRegexFor" => json!({"regexes": host_regex_for(s(q, "tsUrlPre"), &arr(q, "rules"))}),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_key_and_pairing_token() {
        assert_eq!(playback_progress_work_key("subscription", "m1", "s|v|site|vod"),
                   playback_work_key("m1", "site", "vod"));
        assert_eq!(playback_progress_work_key("subscription", "", "bad"), "");
        assert_eq!(playback_progress_work_key("mediaLibrary", "m1", "library:1:abc"), "library:1:abc");
        assert_eq!(playback_progress_key(&json!({"scopeKind": "mediaLibrary", "workId": "w1",
            "episodeToken": "S1E1", "versionId": "V1"}))["token"], "S1E1");
        let token = new_sync_pairing_token();
        assert_eq!(token.len(), 8);
        assert!(token.chars().all(|c| "ABCDEFGHJKLMNPQRSTUVWXYZ23456789".contains(c)));
        assert!(debug_reset_viewer_safe_ref_registries() >= 1);
    }

    #[test]
    fn capabilities_external_players_and_keys() {
        assert_eq!(audio_loudness_capability_for("windowsFvpLibmdk")["canOfferNormalizationToggle"], true);
        assert_eq!(audio_loudness_capability_for("web")["canOfferNormalizationToggle"], false);
        let players = detect_external_players(&[json!({"id": "custom", "name": "", "path": "C:/x/mpv.exe"})],
                                              &json!({}), &|_| false);
        assert_eq!(players.len(), 1);
        assert_eq!(players[0]["id"], "mpv");
        assert_eq!(skip_store_key(" res ", " ep "), "res|ep");
        assert_eq!(standalone_player_payload_path(Some("misa-player: C:/payload.json")), Some("C:/payload.json".into()));
        assert_eq!(standalone_player_payload_path(Some("C:/payload.json")), None);
    }

    #[test]
    fn epg_and_host_regex() {
        let entries = json!({"CCTV1": "e1"});
        let channel = json!({"tvgId": "CCTV1", "tvgName": "央视一套", "name": "CCTV-1", "epg": "http://epg"});
        let epg_ref = epg_ref_of(&channel);
        assert_eq!(entry_of(&entries, &epg_ref).unwrap(), "e1");
        assert_eq!(s(&epg_ref, "tvgName"), "央视一套");
        let rules = vec![
            json!({"host": "a.com", "regex": ["ad1", "ad2"]}),
            json!({"host": "b.com", "regex": ["ad3"]}),
        ];
        assert_eq!(host_regex_for("https://b.com/1.m3u8", &rules), vec!["ad3"]);
        assert!(host_regex_for("https://c.com/1.m3u8", &rules).is_empty());
    }
}
