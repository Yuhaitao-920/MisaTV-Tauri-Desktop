//! v3.53 上游 4 个新提交（c9abe8faccce -> 8bce432fdea3，44 文件）全量对照与纯算法 1:1 落地。
//!
//! 覆盖上游 2026-12-25/26 的四次提交：
//! - `6048496` / `e5b4714`：专用音量键与静音键交给系统（`player_key_map.dart` / `live_player_key_map.dart` / `player_key_help.dart`）；
//! - `8cbbe638`：JAR 版本化缓存与 ETag 刷新、直播独立会话 `LiveStreamSession`、
//!   直播独立中继与 B 站 MP4 有界分片、更新包多镜像与 SHA-256 复用、外部播放器续播、订阅刷新 JAR；
//! - `8bce432f`：猫源 `.js.md5` 原始字节校验与 BOM 保留、CatPaw 动态端口与 `/full-config` 回退。
//!
//! 所有判定均为纯函数，直接消费点已同步落地到 `text_utils.rs` / `live_rules.rs` /
//! `live_key_map.rs` / `default_external_player.rs` / `update_download.rs` /
//! `jar_spider_rules.rs` / `local_relay_io_ext.rs` / `src/pages/player.ts`。

use std::collections::BTreeMap;

use once_cell::sync::Lazy;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};

use super::local_relay_io_ext::{bili_range_of, joined_length_resume, live_only_allow_request, RelayResumeDecision};
use super::relay_access::is_private_host;

pub const UPSTREAM_BASE: &str = "c9abe8faccce";
pub const UPSTREAM_HEAD: &str = "8bce432fdea3";
pub const UPSTREAM_HEAD_FULL: &str = "8bce432fdea3";

/// 上游 4 个新提交（按时间顺序）。
pub const COMMITS: &[(&str, &str, &str)] = &[
    ("604849692612", "2026-12-25T16:11:17Z", "fix(player): 将专用音量键和静音键交给系统处理"),
    ("e5b47144aa00", "2026-12-26T01:29:02Z", "Merge pull request #114 from cola-prince/codex/system-volume-keys"),
    ("8cbbe63845cb", "2026-12-26T02:07:39Z", "fix: refresh JARs, improve TV updates and live playback, and restore external resume"),
    ("8bce432fdea3", "2026-12-26T04:52:46Z", "fix(catvod): import .js.md5 bundles that request dynamic ports (#110)"),
];

/// 44 个变更文件及增删行数（上游 compare diff 实测）。
pub const CHANGED_FILES: &[(&str, u32, u32)] = &[
    ("lib/ui/pages/player/live_player_key_map.dart", 2, 4),
    ("lib/ui/pages/player/player_key_map.dart", 2, 4),
    ("lib/ui/widgets/player_key_help.dart", 2, 2),
    ("test/live_player_key_map_test.dart", 15, 4),
    ("test/player_key_map_test.dart", 14, 12),
    ("android/app/src/main/kotlin/com/kniephos/kniephos/MainActivity.kt", 32, 7),
    ("android/app/src/main/kotlin/com/kniephos/kniephos/TvUpdateInstaller.kt", 81, 0),
    ("android/app/src/tv/AndroidManifest.xml", 3, 0),
    ("lib/core/net/proxy_runtime_web.dart", 7, 0),
    ("lib/core/utils/text_utils.dart", 2, 0),
    ("lib/player_window_io.dart", 2, 1),
    ("lib/services/jar_spider/jar_cache_spec.dart", 57, 0),
    ("lib/services/jar_spider/jar_spider.dart", 232, 194),
    ("lib/services/jar_spider/jar_spider_android.dart", 6, 76),
    ("lib/services/jar_spider/jar_spider_web.dart", 5, 0),
    ("lib/services/live/live_stream.dart", 300, 0),
    ("lib/services/live_parser.dart", 6, 3),
    ("lib/services/live_service.dart", 6, 1),
    ("lib/services/player/external_players.dart", 7, 4),
    ("lib/services/player/player_window_session.dart", 6, 0),
    ("lib/services/relay/local_relay_io.dart", 143, 22),
    ("lib/services/relay/local_relay_web.dart", 2, 0),
    ("lib/services/update/update_download_io.dart", 103, 33),
    ("lib/services/update/update_download_web.dart", 1, 0),
    ("lib/state/app_state.dart", 30, 1),
    ("lib/ui/default_external_player.dart", 29, 27),
    ("lib/ui/open_player.dart", 129, 22),
    ("lib/ui/pages/live_player_page.dart", 67, 112),
    ("lib/ui/pages/player_page.dart", 38, 21),
    ("lib/ui/parse_play.dart", 29, 0),
    ("lib/ui/widgets/update_dialog.dart", 17, 3),
    ("test/bili_mp4_relay_test.dart", 171, 0),
    ("test/default_player_resume_test.dart", 315, 0),
    ("test/live_stream_test.dart", 211, 0),
    ("test/player_window_session_test.dart", 4, 0),
    ("test/profile_update_test.dart", 205, 0),
    ("test/tv_update_flow_test.dart", 13, 0),
    ("test/update_download_io_test.dart", 91, 1),
    ("assets/node_runner/catvod_runner.mjs", 41, 10),
    ("docs/DEVELOPMENT.md", 1, 1),
    ("lib/services/js_spider/js_spider_script.dart", 2, 2),
    ("lib/services/js_spider/node_cat_vod.dart", 54, 23),
    ("test/catvod_node_service_test.dart", 115, 0),
    ("test/catvod_node_test.dart", 6, 2),
];

/// 桌面端已落地的直接消费点（与纯算法服务一一对应）。
pub const DESKTOP_CONSUMERS: &[(&str, &str)] = &[
    ("text_utils.rs::is_live_url", "webview://http(s) 直播地址识别"),
    ("live_rules.rs::parse_txt / split_webview_playlist_entries", "网页台 #/path 前端路由不被当作线路分隔"),
    ("live_key_map.rs::live_key_action_of", "专用音量/静音键交给系统（none）"),
    ("src/pages/player.ts::showKeyHelp", "按键帮助「音量键（硬件 / TV）→ 系统音量 / 静音」"),
    ("default_external_player.rs::decide / should_use_external", "外部播放器续播单集、无痕/临时会话与 legacyDirectUrl"),
    ("update_download.rs::download_to / valid_existing_file / transfer_range_decision", "多镜像、坏断点重试、大小+SHA-256 复用"),
    ("jar_spider_rules.rs::is_jar_key / jar_version_key / jar_stamp_read", "版本化 JAR 缓存与 ETag 指针"),
    ("local_relay_io_ext.rs::bili_range_of / joined_length_resume / live_only_allow_request", "B 站 MP4 有界分片与直播独立中继"),
];

static RE_SOCKS5: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)[?&]socks5=((?:\d{1,3}\.){3}\d{1,3}):(\d{1,5})$").unwrap()
});
static RE_MD5_HEX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?:^|[\s=:])([0-9a-fA-F]{32})(?:\s|$)").unwrap()
});
static RE_HTTP_URL: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"^https?://[^\s<>"']+$"#).unwrap()
});

/// 上游 `live_stream.dart::splitLiveProxy`：只剥离末尾 `?socks5=` / `&socks5=`，不重编码签名。
pub fn split_live_proxy(raw: &str) -> Result<(String, Option<(String, u16)>), String> {
    let Some(caps) = RE_SOCKS5.captures(raw) else {
        return Ok((raw.to_string(), None));
    };
    let url = raw[..caps.get(0).unwrap().start()].to_string();
    let host = caps.get(1).unwrap().as_str().to_string();
    let port = caps.get(2).unwrap().as_str().parse::<u16>()
        .map_err(|_| "直播代理地址无效或指向内网".to_string())?;
    if port == 0 || !is_valid_ipv4(&host) || is_private_host(&host) {
        return Err("直播代理地址无效或指向内网".to_string());
    }
    let target = url.split("://").nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("")
        .split('?').next()
        .unwrap_or("")
        .split('@').last()
        .unwrap_or("")
        .split(':').next()
        .unwrap_or("");
    let scheme = url.split("://").next().unwrap_or("").to_ascii_lowercase();
    if target.is_empty() || is_private_host(target) {
        return Err("直播代理地址无效或指向内网".to_string());
    }
    if scheme != "http" && scheme != "https" {
        return Err("此线路需要代理，目前仅支持 HTTP 和 HTTPS 直播代理".to_string());
    }
    Ok((url, Some((host, port))))
}

fn is_valid_ipv4(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| {
        p.len() <= 3 && !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())
            && p.parse::<u8>().is_ok()
    })
}

/// 上游 `text_utils.dart::isLiveUrl`（8cbbe638 新增 webview://http(s)）。
pub fn is_live_url(url: &str) -> bool {
    !url.is_empty()
        && (url.starts_with("http")
            || url.starts_with("webview://http://")
            || url.starts_with("webview://https://")
            || url.starts_with("rtp")
            || url.starts_with("rtsp")
            || url.starts_with("rtmp")
            || url.starts_with("tvbus://"))
}

/// 上游 `LiveStreamSession.prepare` 的 `webview://` 校验。
pub fn webview_page_of(raw: &str) -> Result<String, String> {
    let Some(page) = raw.strip_prefix("webview://") else {
        return Err("网页直播地址无效".to_string());
    };
    let scheme = page.split("://").next().unwrap_or("").to_ascii_lowercase();
    let host = page.split("://").nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("")
        .split('?').next()
        .unwrap_or("")
        .split('#').next()
        .unwrap_or("")
        .split('@').last()
        .unwrap_or("")
        .split(':').next()
        .unwrap_or("");
    if scheme != "http" && scheme != "https" || host.is_empty() {
        return Err("网页直播地址无效".to_string());
    }
    Ok(page.to_string())
}

/// 上游 `LiveStreamSession._known`：已知流格式后缀不触发探测。
pub const KNOWN_LIVE_EXTS: &[&str] = &[
    ".m3u8", ".m3u", ".mpd", ".flv", ".ts", ".mp4", ".mkv", ".avi",
    ".mov", ".m4a", ".mp3", ".aac", ".ism",
];

pub fn known_live_ext(url: &str) -> bool {
    let path = url.split('?').next().unwrap_or("").split('#').next().unwrap_or("").to_ascii_lowercase();
    KNOWN_LIVE_EXTS.iter().any(|ext| path.ends_with(ext))
}

pub fn is_http_url(url: &str) -> bool {
    let scheme = url.split("://").next().unwrap_or("").to_ascii_lowercase();
    let host = url.split("://").nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("")
        .split('?').next()
        .unwrap_or("")
        .split('#').next()
        .unwrap_or("")
        .split('@').last()
        .unwrap_or("")
        .split(':').next()
        .unwrap_or("");
    (scheme == "http" || scheme == "https") && !host.is_empty()
}

/// 上游 `LiveStreamSession._credential`：频道清单提供的第三方代理不应接收账号信息。
pub fn is_credential_header(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().as_str(),
        "cookie" | "cookie2" | "authorization" | "proxy-authorization" | "x-api-key"
    )
}

pub fn is_forward_blocked_header(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().as_str(),
        "host" | "connection" | "content-length" | "transfer-encoding" | "range"
    )
}

/// 上游 `live_stream.dart::_address`：从有界文本中提取播放地址或 JSON 地址。
pub fn live_address_of_text(text: &str) -> Option<String> {
    let s = text.trim();
    if s.is_empty() || s.contains('\x00') {
        return None;
    }
    if s.starts_with('{') {
        if let Ok(obj) = serde_json::from_str::<Value>(s) {
            let data = obj.get("data");
            let candidate = obj.get("url")
                .or_else(|| obj.get("playUrl"))
                .or_else(|| data.and_then(|d| d.get("url")))
                .or(data);
            if let Some(u) = candidate.and_then(Value::as_str) {
                if is_http_url(u) {
                    return Some(u.to_string());
                }
            }
        }
        return None;
    }
    if RE_HTTP_URL.is_match(s) && is_http_url(s) {
        return Some(s.to_string());
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LiveResolveVerdict {
    Found { url: String, hls: bool, drop_credentials: bool },
    Continue { url: String, drop_credentials: bool },
    Error(String),
}

/// 上游 `LiveStreamSession._resolve` 单跳纯判定（最多 4 跳 / 5 秒预算 / 64KB 有界前缀）。
pub fn live_resolve_hop(
    current: &str,
    status: u16,
    content_type: &str,
    location: Option<&str>,
    prefix: &str,
) -> LiveResolveVerdict {
    let drop_credentials = false;
    if status == 404 || status == 410 {
        return LiveResolveVerdict::Error(format!("直播地址已失效（HTTP {status}），请更换线路"));
    }
    let mime = content_type.to_ascii_lowercase();
    if (200..300).contains(&status) {
        if mime.contains("mpegurl") || prefix.trim_start().starts_with("#EXTM3U") {
            return LiveResolveVerdict::Found { url: current.to_string(), hls: true, drop_credentials };
        }
        if mime.starts_with("video/") || mime.starts_with("audio/") {
            return LiveResolveVerdict::Continue { url: current.to_string(), drop_credentials };
        }
        if let Some(addr) = live_address_of_text(prefix) {
            let drop = origin_of(&addr) != origin_of(current);
            return LiveResolveVerdict::Found { url: addr, hls: false, drop_credentials: drop };
        }
        if mime == "application/json" && prefix.trim_start().starts_with('{') {
            return LiveResolveVerdict::Error("直播接口没有返回播放地址，请检查线路是否可用或已限流".to_string());
        }
    }
    if let Some(loc) = location.filter(|s| !s.is_empty()) {
        let next = resolve_relative(current, loc);
        if is_http_url(&next) && next != current {
            let drop = origin_of(&next) != origin_of(current);
            return LiveResolveVerdict::Continue { url: next, drop_credentials: drop };
        }
    }
    LiveResolveVerdict::Continue { url: current.to_string(), drop_credentials }
}

fn origin_of(url: &str) -> String {
    let scheme = url.split("://").next().unwrap_or("").to_ascii_lowercase();
    let rest = url.split("://").nth(1).unwrap_or("");
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    format!("{scheme}://{}", authority.split('@').last().unwrap_or(""))
}

fn resolve_relative(base: &str, loc: &str) -> String {
    if loc.contains("://") {
        return loc.to_string();
    }
    if loc.starts_with("//") {
        let scheme = base.split("://").next().unwrap_or("https");
        return format!("{scheme}:{loc}");
    }
    if loc.starts_with('/') {
        return format!("{}{loc}", origin_of(base));
    }
    let origin = origin_of(base);
    let path = base.split("://").nth(1).unwrap_or("");
    let path_only = path.split(['?', '#']).next().unwrap_or("");
    let dir = path_only.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    format!("{origin}{dir}/{loc}")
}

/// 上游 `live_parser.dart`：含 `webview://` 时只在 `#scheme://` 处分线路。
pub fn split_live_playlist_entries(value: &str) -> Vec<String> {
    if value.contains("webview://") {
        super::live_rules::split_webview_playlist_entries(value)
    } else {
        super::text_utils::split_playlist_entries(value)
    }
}

/// 上游 `LocalRelay._handle` liveOnly 请求白名单（转发到已落地纯函数）。
pub fn live_only_request(params: &BTreeMap<String, String>, path: &str, method: &str, known_token: bool) -> bool {
    live_only_allow_request(path, method, params, known_token)
}

/// 上游 `LocalRelay._biliRange` / `joinedLength`。
pub fn bili_mp4_range(range: Option<&str>, total: Option<i64>) -> Option<String> {
    bili_range_of(range, total)
}

pub fn relay_resume(written: i64, piece_end: i64, expected: i64, joined_length: Option<i64>, error: bool, retried: bool) -> &'static str {
    match joined_length_resume(written, piece_end, expected, joined_length, error, retried) {
        RelayResumeDecision::NextPiece => "nextPiece",
        RelayResumeDecision::Retry => "retry",
        RelayResumeDecision::Done => "done",
    }
}

/// 上游 `jar_cache_spec.dart::JarCacheEntry`：版本键与 ETag 刷新判定。
pub fn jar_version_key(key: &str, revision: &str) -> String {
    super::jar_spider_rules::jar_version_key(key, revision)
}

pub fn jar_key_matches(key: &str) -> bool {
    super::jar_spider_rules::is_jar_key(key)
}

/// 上游 `node_cat_vod.dart::_verifiedScript`：从 `.md5` 文本提取 32 位摘要。
pub fn cat_vod_md5_checksum(text: &str) -> Option<String> {
    RE_MD5_HEX.captures(text.trim())
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_ascii_lowercase())
}

/// 上游 `node_cat_vod.dart::_verifiedScript` 两轮核对决策（保留 BOM，原始字节取 MD5）。
pub fn cat_vod_verify(round: usize, actual_md5: &str, expected_md5: &str) -> &'static str {
    if actual_md5.eq_ignore_ascii_case(expected_md5) {
        "accept"
    } else if round == 0 {
        "recheck"
    } else {
        "reject"
    }
}

/// 上游 `node_cat_vod.dart::loadConfig`：必须先 `_rewriteConfig` 再 `_rewrite` 中继地址。
pub fn cat_vod_config_rewrite_order() -> Vec<&'static str> {
    vec!["jsonDecode", "rewriteConfig", "jsonEncodeWithIndent2", "rewriteRelayUrls"]
}

/// 上游 `assets/node_runner/catvod_runner.mjs` 关键契约。
pub fn catvod_runner_contract() -> Value {
    json!({
        "skipDanmuApiBoot": "1",
        "catServerFactory": "listen override -> 127.0.0.1:<DEV_HTTP_PORT> for primary server, 0 for others",
        "catDartServerPort": 0,
        "waitForServer": "TCP connect only (no /config during startup)",
        "configFallback": ["/config", "/full-config"],
        "env": ["DEV_HTTP_PORT", "DEV_HTTP_HOST", "SKIP_DANMU_API_BOOT"],
    })
}

/// 上游 `player_key_map.dart` / `live_player_key_map.dart`：专用音量与静音键交给系统。
pub fn dedicated_volume_key_action(code: &str) -> Option<&'static str> {
    match code {
        "AudioVolumeUp" | "VolumeUp" | "AudioVolumeDown" | "VolumeDown"
        | "AudioVolumeMute" | "VolumeMute" => Some("none"),
        _ => None,
    }
}

/// 上游 `app_state.dart::_refreshCachedJars`：后台检查最多 3 秒，慢源不挂住订阅刷新。
pub fn profile_jar_refresh(automatic: bool, has_config: bool, live_only_mismatch: bool) -> Value {
    json!({
        "refreshCachedJars": has_config || live_only_mismatch,
        "force": !automatic,
        "timeoutMs": 3000,
        "clearDetailCache": true,
    })
}

/// 上游 `live_player_page.dart::_confirmLiveProxy` 精确文案。
pub const LIVE_PROXY_CONFIRM_TITLE: &str = "使用直播单提供的代理？";
pub const LIVE_PROXY_CONFIRM_CONTENT: &str = "此直播单的部分线路需要通过第三方 SOCKS5 代理播放。代理可看到访问目标及未加密的直播内容。仅在信任该直播单时允许。本次退出播放器后失效。";
pub const KEY_HELP_SYSTEM_VOLUME: &str = "系统音量 / 静音";
pub const IMDB_NO_ADDRESS_ERROR: &str = "直播接口没有返回播放地址，请检查线路是否可用或已限流";

fn s<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "catalog" => json!({
            "upstreamBase": UPSTREAM_BASE,
            "upstreamHead": UPSTREAM_HEAD,
            "commits": COMMITS.len(),
            "changedFiles": CHANGED_FILES.len(),
            "addedLines": CHANGED_FILES.iter().map(|x| x.1).sum::<u32>(),
            "deletedLines": CHANGED_FILES.iter().map(|x| x.2).sum::<u32>(),
            "consumers": DESKTOP_CONSUMERS.len(),
            "dartFiles": 595,
        }),
        "commits" => json!({"commits": COMMITS}),
        "changedFiles" => json!({"files": CHANGED_FILES, "consumers": DESKTOP_CONSUMERS}),
        "splitLiveProxy" => match split_live_proxy(s(q, "raw")) {
            Ok((url, proxy)) => json!({"url": url, "proxy": proxy, "error": null}),
            Err(e) => json!({"url": null, "proxy": null, "error": e}),
        },
        "isLiveUrl" => json!({"value": is_live_url(s(q, "url"))}),
        "webviewPage" => match webview_page_of(s(q, "url")) {
            Ok(page) => json!({"page": page, "error": null}),
            Err(e) => json!({"page": null, "error": e}),
        },
        "knownLiveExt" => json!({"value": known_live_ext(s(q, "url"))}),
        "credentialHeader" => json!({"value": is_credential_header(s(q, "name"))}),
        "addressOfText" => json!({"url": live_address_of_text(s(q, "text"))}),
        "liveResolveHop" => json!(live_resolve_hop(
            s(q, "current"),
            q.get("status").and_then(Value::as_u64).unwrap_or(200) as u16,
            s(q, "contentType"),
            q.get("location").and_then(Value::as_str),
            s(q, "prefix"),
        )),
        "splitLivePlaylistEntries" => json!({"entries": split_live_playlist_entries(s(q, "value"))}),
        "liveOnlyAllowRequest" => {
            let mut params = BTreeMap::new();
            if let Some(obj) = q.get("params").and_then(Value::as_object) {
                for (k, v) in obj {
                    if let Some(sv) = v.as_str() { params.insert(k.clone(), sv.to_string()); }
                }
            }
            json!({"allowed": live_only_request(&params, s(q, "path"), s(q, "method"), q.get("knownToken").and_then(Value::as_bool).unwrap_or(false))})
        }
        "biliRange" => json!({"range": bili_mp4_range(q.get("range").and_then(Value::as_str), q.get("total").and_then(Value::as_i64))}),
        "relayResume" => json!({"decision": relay_resume(
            q.get("written").and_then(Value::as_i64).unwrap_or(0),
            q.get("pieceEnd").and_then(Value::as_i64).unwrap_or(0),
            q.get("expected").and_then(Value::as_i64).unwrap_or(0),
            q.get("joinedLength").and_then(Value::as_i64),
            q.get("error").and_then(Value::as_bool).unwrap_or(false),
            q.get("retried").and_then(Value::as_bool).unwrap_or(false),
        )}),
        "jarVersionKey" => json!({"versionKey": jar_version_key(s(q, "key"), s(q, "revision"))}),
        "jarKeyMatches" => json!({"value": jar_key_matches(s(q, "key"))}),
        "jarStampRead" => json!({"stamp": super::jar_spider_rules::jar_stamp_read(s(q, "content"))}),
        "updateTransfer" => json!(super::update_download::transfer_range_decision(
            q.get("status").and_then(Value::as_u64).unwrap_or(200) as u16,
            s(q, "contentRange"),
            q.get("existing").and_then(Value::as_u64).unwrap_or(0),
        )),
        "externalDecide" => json!(super::default_external_player::decide(q)),
        "externalShouldUse" => json!(super::default_external_player::should_use_external(q)),
        "catVodMd5" => json!({"checksum": cat_vod_md5_checksum(s(q, "text"))}),
        "catVodVerify" => json!({"decision": cat_vod_verify(
            q.get("round").and_then(Value::as_u64).unwrap_or(0) as usize,
            s(q, "actual"), s(q, "expected"),
        )}),
        "catVodConfigRewriteOrder" => json!({"order": cat_vod_config_rewrite_order()}),
        "catvodRunner" => catvod_runner_contract(),
        "volumeKey" => json!({"action": dedicated_volume_key_action(s(q, "code"))}),
        "profileJarRefresh" => json!(profile_jar_refresh(
            q.get("automatic").and_then(Value::as_bool).unwrap_or(true),
            q.get("hasConfig").and_then(Value::as_bool).unwrap_or(true),
            q.get("liveOnlyMismatch").and_then(Value::as_bool).unwrap_or(false),
        )),
        "copy" => json!({
            "liveProxyConfirmTitle": LIVE_PROXY_CONFIRM_TITLE,
            "liveProxyConfirmContent": LIVE_PROXY_CONFIRM_CONTENT,
            "keyHelpSystemVolume": KEY_HELP_SYSTEM_VOLUME,
            "imdbNoAddressError": IMDB_NO_ADDRESS_ERROR,
        }),
        "audit" => json!({
            "version": "3.53.0",
            "upstream": UPSTREAM_HEAD,
            "actions": [
                "catalog", "commits", "changedFiles", "splitLiveProxy", "isLiveUrl", "webviewPage",
                "knownLiveExt", "credentialHeader", "addressOfText", "liveResolveHop",
                "splitLivePlaylistEntries", "liveOnlyAllowRequest", "biliRange", "relayResume",
                "jarVersionKey", "jarKeyMatches", "jarStampRead", "updateTransfer",
                "externalDecide", "externalShouldUse", "catVodMd5", "catVodVerify",
                "catVodConfigRewriteOrder", "catvodRunner", "volumeKey", "profileJarRefresh", "copy"
            ],
            "consumers": DESKTOP_CONSUMERS,
        }),
        _ => json!({"error": "unknown v353_upstream_sync_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_four_upstream_commits() {
        let c = handle(&json!({"action": "catalog"}));
        assert_eq!(c["commits"], 4);
        assert_eq!(c["changedFiles"], 44);
        assert_eq!(c["dartFiles"], 595);
        assert_eq!(c["upstreamHead"], "8bce432fdea3");
    }

    #[test]
    fn split_live_proxy_preserves_signature_and_rejects_private() {
        let raw = "https://example.org/a.m3u8?s=1%2B2&fmt=ts&socks5=8.8.8.8:1234";
        let (url, proxy) = split_live_proxy(raw).unwrap();
        assert_eq!(url, "https://example.org/a.m3u8?s=1%2B2&fmt=ts");
        assert_eq!(proxy, Some(("8.8.8.8".into(), 1234)));
        assert!(split_live_proxy("https://example.org/x@JSBC&socks5=8.8.8.8:1234").is_ok());
        assert!(split_live_proxy("https://example.org/&socks5=127.0.0.1:22").is_err());
        assert!(split_live_proxy("http://192.168.1.5/live&socks5=8.8.8.8:1234").is_err());
        assert!(split_live_proxy("rtsp://example.org/live&socks5=8.8.8.8:1234").is_err());
    }

    #[test]
    fn webview_routes_and_playlist_split() {
        let groups = super::super::live_rules::parse_to_groups(
            "电视台,webview://https://example.org/#/live?id=8#https://backup.example.org/a.m3u8",
        );
        let urls = groups[0]["channels"][0]["urls"].as_array().unwrap();
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[0], "webview://https://example.org/#/live?id=8");
        assert_eq!(webview_page_of(urls[0].as_str().unwrap()).unwrap(), "https://example.org/#/live?id=8");
        assert!(webview_page_of("webview://file:///etc/passwd").is_err());
        assert!(is_live_url("webview://https://example.org/#/live"));
        assert!(!is_live_url("webview://file:///etc/passwd"));
        let entries = split_live_playlist_entries("https://example.org/first.m3u8# webview://https://example.org/#/live");
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn live_resolve_cross_origin_and_errors() {
        let hop = live_resolve_hop(
            "http://a.example/php", 302, "", Some("/get.js?id=1"), "",
        );
        assert_eq!(hop, LiveResolveVerdict::Continue { url: "http://a.example/get.js?id=1".into(), drop_credentials: false });
        let found = live_resolve_hop(
            "http://a.example/get.js?id=1", 200, "application/json", None,
            r#"{"data":{"url":"https://media.example.org/channel.m3u8?token=1%2B2"}}"#,
        );
        assert_eq!(found, LiveResolveVerdict::Found { url: "https://media.example.org/channel.m3u8?token=1%2B2".into(), hls: false, drop_credentials: true });
        assert_eq!(
            live_resolve_hop("http://a.example/missing.php", 404, "", None, ""),
            LiveResolveVerdict::Error("直播地址已失效（HTTP 404），请更换线路".into())
        );
        assert_eq!(
            live_resolve_hop("http://a.example/live", 200, "application/json", None, "{\"message\":\"limited\"}"),
            LiveResolveVerdict::Error(IMDB_NO_ADDRESS_ERROR.into())
        );
        assert_eq!(
            live_resolve_hop("http://a.example/live", 200, "text/plain", None, "#EXTM3U\n#EXT-X-MEDIA-SEQUENCE:8\n"),
            LiveResolveVerdict::Found { url: "http://a.example/live".into(), hls: true, drop_credentials: false }
        );
        assert!(is_credential_header("Cookie"));
        assert!(is_credential_header("Authorization"));
        assert!(!is_credential_header("User-Agent"));
        assert!(is_forward_blocked_header("Range"));
    }

    #[test]
    fn catvod_md5_and_rewrites() {
        assert_eq!(cat_vod_md5_checksum("0123456789abcdef0123456789abcdef"), Some("0123456789abcdef0123456789abcdef".into()));
        assert_eq!(cat_vod_md5_checksum("md5=ABCDEF0123456789ABCDEF0123456789\n"), Some("abcdef0123456789abcdef0123456789".into()));
        assert_eq!(cat_vod_md5_checksum("not a digest"), None);
        assert_eq!(cat_vod_verify(0, "aa", "bb"), "recheck");
        assert_eq!(cat_vod_verify(1, "aa", "bb"), "reject");
        assert_eq!(cat_vod_verify(1, "AA", "aa"), "accept");
        assert_eq!(cat_vod_config_rewrite_order(), vec!["jsonDecode", "rewriteConfig", "jsonEncodeWithIndent2", "rewriteRelayUrls"]);
        assert_eq!(catvod_runner_contract()["skipDanmuApiBoot"], "1");
    }

    #[test]
    fn volume_keys_and_copy() {
        for code in ["AudioVolumeUp", "AudioVolumeDown", "AudioVolumeMute", "VolumeUp", "VolumeDown", "VolumeMute"] {
            assert_eq!(dedicated_volume_key_action(code), Some("none"));
        }
        assert_eq!(dedicated_volume_key_action("MediaPlayPause"), None);
        assert_eq!(KEY_HELP_SYSTEM_VOLUME, "系统音量 / 静音");
        assert_eq!(handle(&json!({"action": "volumeKey", "code": "AudioVolumeUp"}))["action"], "none");
    }

    #[test]
    fn jar_and_relay_delegates() {
        let key = "a".repeat(32);
        let rev = "b".repeat(32);
        assert_eq!(jar_version_key(&key, &rev), format!("{key}.{rev}"));
        assert!(jar_key_matches(&format!("{key}.{rev}")));
        assert_eq!(bili_mp4_range(Some("bytes=0-"), None), Some("bytes=0-1048575".into()));
        assert_eq!(relay_resume(1048576, 1048576, 5000000, Some(5000000), false, false), "nextPiece");
        let mut params = BTreeMap::new();
        params.insert("p".into(), "tok".into());
        params.insert("ng".into(), "1".into());
        assert!(live_only_request(&params, "/play", "GET", true));
        assert!(!live_only_request(&params, "/file", "GET", true));
        assert_eq!(profile_jar_refresh(true, true, false)["timeoutMs"], 3000);
    }
}
