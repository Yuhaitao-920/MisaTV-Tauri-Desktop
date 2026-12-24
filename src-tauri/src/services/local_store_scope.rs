//! 上游 `services/local_store.dart` 聚合层键作用域与读写规则（v3.25）。
//!
//! 关键约束：
//! - 成员个人数据键严格限定在 `personalKeyBases` 与 `kniephos.viewer.<id>.<suffix>`，
//!   默认成员沿用旧键，不复制默认成员数据给新成员；
//! - 子窗口个人数据写入重定向到独立队列，并在队列清空前保留本窗口乐观覆盖；
//! - FollowBook 按订阅分槽，旧文档损坏时拒绝覆盖，绝不把损坏内容当作空 book 写回；
//! - 历史墓碑坏数据一律回落空墓碑，不阻塞历史加载；
//! - 备份恢复失败回滚不经过 debugWriteHook，尽力恢复导入前数据；
//! - 凭据类键落盘前经 `credential_vault` 加密，读取失败回落空值；
//! - 直播线路记忆只存 URL 的 sha256 摘要，不落盘临时凭据。

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::credential_vault::{protect, unprotect};
use super::viewer_identity::sha256_hex;

pub const K_PROFILES: &str = "kniephos.profiles";
pub const K_PROFILE_HISTORY: &str = "kniephos.profileHistory";
pub const K_KAZUMI_RULES: &str = "kniephos.kazumiRules";
pub const K_ACTIVE_PROFILE: &str = "kniephos.activeProfile";
pub const K_ACTIVE_SITE: &str = "kniephos.activeSite";
pub const K_ACTIVE_LIVE: &str = "kniephos.activeLive";
pub const K_ACTIVE_LIVE_PROFILE: &str = "kniephos.activeLiveProfile";
pub const K_THEME_MODE: &str = "kniephos.themeMode";
pub const K_ACCENT_INDEX: &str = "kniephos.accentIndex";
pub const K_NAV_BAR_SIZE: &str = "kniephos.navBarSize";
pub const K_NAV_BAR_POSITION: &str = "kniephos.navBarPosition";
pub const K_NAV_BAR_AUTO_HIDE: &str = "kniephos.navBarAutoHide";
pub const K_HOME_COLUMNS: &str = "kniephos.homeColumns";
pub const K_HOME_BROWSE_MODE: &str = "kniephos.homeBrowseMode";
pub const K_LIVE_LAYOUT_MODE: &str = "kniephos.liveLayoutMode";
pub const K_LIVE_FAVORITES: &str = "kniephos.liveFavorites";
pub const K_SHOW_MOVIE_QUOTES: &str = "kniephos.showMovieQuotes";
pub const K_FLOW_RECEIVE_ENABLED: &str = "kniephos.flowReceiveEnabled";
pub const K_FAVORITES: &str = "kniephos.favorites";
pub const K_HISTORY: &str = "kniephos.history";
pub const K_HISTORY_TOMBSTONES: &str = "kniephos.historyTombstones";
pub const K_SOURCE_SPEED: &str = "kniephos.sourceSpeed";
pub const K_SOURCE_HEALTH: &str = "kniephos.sourceHealth";
pub const K_SEARCH_HISTORY: &str = "kniephos.searchHistory";
pub const K_PLAYER_SETTINGS: &str = "kniephos.playerSettings";
pub const K_VIDEO_DOWNLOADS: &str = "kniephos.videoDownloads";
pub const K_DRIVE_ACCOUNTS: &str = "kniephos.driveAccounts";
pub const K_XUNLEI_ACCOUNT: &str = "kniephos.xunleiAccount";
pub const K_LOCAL_LIVES: &str = "kniephos.localLives";
pub const K_ASSRT_TOKEN: &str = "kniephos.assrtToken";
pub const K_CUSTOM_SUBTITLE_APIS: &str = "kniephos.customSubtitleApis";
pub const K_LIVE_UA_POLICY: &str = "kniephos.liveUaPolicy";
pub const K_DANMAKU_SETTINGS: &str = "kniephos.danmakuSettings";
pub const K_CONTENT_FILTER: &str = "kniephos.contentFilter";
pub const K_MOVIE_QUOTES: &str = "kniephos.movieQuotes";
pub const K_ARTWORK_CACHE: &str = "kniephos.artworkCache";
pub const K_EULA_ACCEPTED: &str = "kniephos.eulaAccepted";
pub const K_SKIP_SEGMENTS: &str = "kniephos.skipSegments";
pub const K_SUBTITLE_CHOICE: &str = "kniephos.subtitleChoice";
pub const K_ASSOCIATIONS: &str = "kniephos.associations";
pub const K_PLAYBACK_ASSISTANT_PREFS: &str = "kniephos.playbackAssistantPrefs";
pub const K_EPISODE_WATCH_STATES: &str = "kniephos.episodeWatchStates";
pub const K_FOLLOW_BOOKS: &str = "kniephos.followBooks";
pub const K_VIEWING_EVENTS: &str = "kniephos.viewingEvents";
pub const K_FOLLOW_CATALOGS: &str = "kniephos.followCatalogs";
pub const K_PER_SERIES_SPEED: &str = "kniephos.perSeriesSpeed";
pub const K_VIDEO_BOOKMARKS: &str = "kniephos.videoBookmarks";
pub const K_PLAYER_SHORTCUTS: &str = "kniephos.playerShortcuts";
pub const K_PLAYER_CHROME_PREFS: &str = "kniephos.playerChromePrefs";
pub const K_SUBTITLE_OFFSET: &str = "kniephos.subtitleOffset";
pub const K_DAV_SERVERS: &str = "kniephos.davServers";
pub const K_PROXY: &str = "kniephos.proxy";
pub const K_WINDOW_SIZE: &str = "kniephos.windowSize";
pub const K_SYNC_SETTINGS: &str = "kniephos.syncSettings";
pub const K_MEDIA_SERVERS: &str = "kniephos.mediaServers";
pub const K_LOCAL_MEDIA_DIRS: &str = "kniephos.localMediaDirs";

pub const PERSONAL_KEY_BASES: &[&str] = &[
    K_FAVORITES, K_HISTORY, K_HISTORY_TOMBSTONES, K_SEARCH_HISTORY, K_SKIP_SEGMENTS,
    K_SUBTITLE_CHOICE, K_ASSOCIATIONS, K_PLAYBACK_ASSISTANT_PREFS, K_EPISODE_WATCH_STATES,
    K_FOLLOW_BOOKS, K_VIEWING_EVENTS, K_FOLLOW_CATALOGS, K_PER_SERIES_SPEED,
    K_VIDEO_BOOKMARKS, K_PLAYER_SHORTCUTS, K_PLAYER_CHROME_PREFS, K_SUBTITLE_OFFSET,
];

const VIEWER_PREFIX: &str = "kniephos.viewer.";
const DEFAULT_VIEWER: &str = "viewer-default";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn suffix_of_base(base: &str) -> &str {
    base.split_once('.').map(|(_, rest)| rest).unwrap_or(base)
}

/// 对齐 `LocalStore.isPersonalKey`：仅业务个人数据键进入成员隔离 / 子窗口队列。
pub fn is_personal_key(key: &str) -> bool {
    if PERSONAL_KEY_BASES.contains(&key) {
        return true;
    }
    let Some(rest) = key.strip_prefix(VIEWER_PREFIX) else {
        return false;
    };
    let Some((_scope, suffix)) = rest.split_once('.') else {
        return false;
    };
    if suffix.is_empty() {
        return false;
    }
    PERSONAL_KEY_BASES.iter().any(|base| suffix_of_base(base) == suffix)
}

/// 对齐 `LocalStore.scopedKeyForViewer`：默认成员沿用旧键，其他成员使用独立命名空间。
pub fn scoped_key_for_viewer(base: &str, viewer: &str) -> String {
    if viewer.trim().is_empty() || viewer == DEFAULT_VIEWER {
        return base.to_string();
    }
    format!("{VIEWER_PREFIX}{}.{}", viewer.trim(), suffix_of_base(base))
}

pub fn scoped_key(base: &str, viewer_scope: Option<&str>) -> String {
    match viewer_scope {
        None => base.to_string(),
        Some(s) if s.trim().is_empty() || s.trim() == DEFAULT_VIEWER => base.to_string(),
        Some(s) => format!("{VIEWER_PREFIX}{}.{}", s.trim(), suffix_of_base(base)),
    }
}

/// 子窗口乐观覆盖：队列里仍存在的 key 保留乐观值，已确认落盘的 key 清除覆盖回到磁盘值。
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PersonalOverlay {
    pending: BTreeMap<String, Option<String>>,
}

impl PersonalOverlay {
    pub fn remember(&mut self, key: &str, value: Option<String>) {
        self.pending.insert(key.to_string(), value);
    }

    pub fn sync(&mut self, queued_keys: &[String]) {
        let queued: std::collections::HashSet<&str> = queued_keys.iter().map(|k| k.as_str()).collect();
        self.pending.retain(|k, _| queued.contains(k.as_str()));
    }

    pub fn read(&self, key: &str, disk: Option<&str>) -> Option<String> {
        if let Some(v) = self.pending.get(key) {
            return v.clone();
        }
        disk.map(str::to_string)
    }
}

/// 主窗口落盘守卫：非个人键拒绝，写入可经 hook 拦截模拟失败。
pub fn write_personal_raw(
    store: &mut BTreeMap<String, String>,
    key: &str,
    value: Option<&str>,
    hook_fail: bool,
) -> bool {
    if !is_personal_key(key) {
        return false;
    }
    if hook_fail {
        return false;
    }
    match value {
        Some(v) => {
            store.insert(key.to_string(), v.to_string());
        }
        None => {
            store.remove(key);
        }
    }
    true
}

/// 对齐 `LocalStore.readFollowBookRaw`：按订阅分槽；解析失败返回 null，绝不把损坏文档当空 book。
pub fn read_follow_book_raw(doc: Option<&str>, subscription_id: &str) -> Option<String> {
    if subscription_id.is_empty() {
        return None;
    }
    let raw = doc?;
    if raw.is_empty() {
        return None;
    }
    let parsed: Value = serde_json::from_str(raw).ok()?;
    let obj = parsed.as_object()?;
    obj.get(subscription_id)
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

/// 对齐 `LocalStore.writeFollowBookRaw`：旧文档不是合法对象时返回 false 且保持原样。
pub fn write_follow_book_raw(
    doc: Option<&str>,
    subscription_id: &str,
    value: &str,
) -> Option<String> {
    if subscription_id.is_empty() {
        return None;
    }
    let mut map = BTreeMap::new();
    if let Some(raw) = doc {
        if !raw.trim().is_empty() {
            let parsed: Value = serde_json::from_str(raw).ok()?;
            let obj = parsed.as_object()?;
            for (k, v) in obj {
                map.insert(k.clone(), v.clone());
            }
        }
    }
    map.insert(subscription_id.to_string(), Value::String(value.to_string()));
    serde_json::to_string(&map).ok()
}

/// 对齐 `HistoryTombstones` 解析：`{ deleted: {key: version}, clear: version? }`，坏数据回落空墓碑。
pub fn load_history_tombstones(raw: Option<&str>) -> Value {
    let empty = json!({ "deleted": {}, "clear": null, "empty": true });
    let Some(text) = raw else { return empty };
    if text.trim().is_empty() {
        return empty;
    }
    let Ok(parsed) = serde_json::from_str::<Value>(text) else {
        return empty;
    };
    let Some(obj) = parsed.as_object() else {
        return empty;
    };
    let mut deleted = BTreeMap::new();
    if let Some(raw_deleted) = obj.get("deleted").and_then(Value::as_object) {
        for (k, v) in raw_deleted {
            let version = v.as_str().unwrap_or("").trim();
            if !k.is_empty() && !version.is_empty() {
                deleted.insert(k.clone(), Value::String(version.to_string()));
            }
        }
    }
    let clear = obj
        .get("clear")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let is_empty = deleted.is_empty() && clear.is_empty();
    json!({
        "deleted": Value::Object(deleted.into_iter().collect()),
        "clear": if clear.is_empty() { Value::Null } else { Value::String(clear) },
        "empty": is_empty,
    })
}

pub fn save_history_tombstones(tombstones: &Value) -> Option<String> {
    let deleted = tombstones.get("deleted").and_then(Value::as_object);
    let clear = tombstones.get("clear").and_then(Value::as_str).unwrap_or("").trim();
    let has_deleted = deleted.map(|d| !d.is_empty()).unwrap_or(false);
    if !has_deleted && clear.is_empty() {
        return None;
    }
    let mut obj = serde_json::Map::new();
    obj.insert("deleted".into(), Value::Object(deleted.cloned().unwrap_or_default()));
    if !clear.is_empty() {
        obj.insert("clear".into(), json!(clear));
    }
    serde_json::to_string(&Value::Object(obj)).ok()
}

/// 备份恢复失败回滚：按显式键列表抓取原始值与恢复，不经过 debugWriteHook。
pub fn snapshot_keys(store: &BTreeMap<String, String>, keys: &[String]) -> BTreeMap<String, Option<String>> {
    keys.iter().map(|k| (k.clone(), store.get(k).cloned())).collect()
}

pub fn restore_snapshot(
    store: &mut BTreeMap<String, String>,
    snapshot: &BTreeMap<String, Option<String>>,
    keys: &[String],
) -> bool {
    for key in keys {
        match snapshot.get(key) {
            Some(Some(v)) => {
                store.insert(key.clone(), v.clone());
            }
            Some(None) => {
                store.remove(key);
            }
            None => return false,
        }
    }
    true
}

/// 对齐 `_lineKey`：只存 `sha256(JSON([name, api, url, tvgId, channelName]))`，不写临时凭据。
pub fn live_line_key(bean: &Value, channel: &Value) -> String {
    let id = json!([
        s(bean, "name"), s(bean, "api"), s(bean, "url"),
        s(channel, "tvgId"), s(channel, "name"),
    ]);
    let encoded = serde_json::to_string(&id).unwrap_or_default();
    format!("kniephos.liveLine.{}", sha256_hex(&encoded))
}

pub fn preferred_line_url(
    store: &BTreeMap<String, String>,
    bean: &Value,
    channel: &Value,
    fallback_url: &str,
) -> String {
    let key = live_line_key(bean, channel);
    let hash = store.get(&key).map(|s| s.as_str()).unwrap_or("");
    if hash.is_empty() {
        return fallback_url.to_string();
    }
    let lines = channel.get("lines").and_then(Value::as_array);
    if let Some(list) = lines {
        for line in list {
            let url = s(line, "url");
            if !url.is_empty() && sha256_hex(url) == hash {
                return url.to_string();
            }
        }
    }
    fallback_url.to_string()
}

pub fn remember_line(store: &mut BTreeMap<String, String>, bean: &Value, channel: &Value, line: &Value) -> bool {
    let key = live_line_key(bean, channel);
    let hash = sha256_hex(s(line, "url"));
    if store.get(&key).map(|s| s.as_str()) == Some(hash.as_str()) {
        return false;
    }
    store.insert(key, hash);
    true
}

pub fn load_window_size(raw: Option<&str>) -> Option<(f64, f64)> {
    let lowered = raw?.trim().to_lowercase();
    let parts: Vec<&str> = lowered.split('x').collect();
    if parts.len() != 2 {
        return None;
    }
    let w = parts[0].trim().parse::<f64>().ok()?;
    let h = parts[1].trim().parse::<f64>().ok()?;
    if w <= 0.0 || h <= 0.0 || !w.is_finite() || !h.is_finite() {
        return None;
    }
    Some((w, h))
}

pub fn save_window_size(size: Option<(f64, f64)>) -> Option<String> {
    size.map(|(w, h)| format!("{}x{}", w.round() as i64, h.round() as i64))
}

/// 通用 JSON 列表/对象宽容解码：坏数据回落默认值，绝不抛错打断 UI。
pub fn decode_json_or<T: serde::de::DeserializeOwned>(raw: Option<&str>, default: T) -> T {
    match raw {
        Some(text) if !text.trim().is_empty() => serde_json::from_str(text).unwrap_or(default),
        _ => default,
    }
}

/// 凭据保护写入/读取（对齐 `CredentialVault.protect/unprotect` 的调用点）。
pub fn protect_secret(text: &str) -> String {
    protect(text)
}

pub fn unprotect_secret(stored: &str) -> Option<String> {
    if stored.is_empty() {
        return Some(String::new());
    }
    unprotect(stored)
}

pub fn set_source_health_json(store: &mut BTreeMap<String, String>, json_text: &str) {
    if json_text.trim().is_empty() {
        store.remove(K_SOURCE_HEALTH);
    } else {
        store.insert(K_SOURCE_HEALTH.to_string(), json_text.to_string());
    }
}

pub fn drop_legacy_source_speed(store: &mut BTreeMap<String, String>) -> bool {
    store.remove(K_SOURCE_SPEED).is_some()
}

pub fn load_local_media_dirs(raw: Option<&str>) -> Vec<String> {
    decode_json_or::<Vec<Value>>(raw, vec![])
        .iter()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let key = s(q, "key");
    let viewer = s(q, "viewer");
    match action {
        "isPersonalKey" => json!({ "personal": is_personal_key(key) }),
        "scopedKeyForViewer" => json!({ "key": scoped_key_for_viewer(key, viewer) }),
        "scopedKey" => json!({ "key": scoped_key(key, q.get("viewerScope").and_then(Value::as_str)) }),
        "syncPersonalOverlay" => {
            let mut overlay: PersonalOverlay = serde_json::from_value(
                q.get("overlay").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            let queued: Vec<String> = q.get("queuedKeys").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            overlay.sync(&queued);
            json!({ "overlay": overlay })
        }
        "writePersonalRaw" => {
            let mut store: BTreeMap<String, String> = serde_json::from_value(
                q.get("store").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            let ok = write_personal_raw(
                &mut store, key, q.get("value").and_then(Value::as_str), b(q, "hookFail"),
            );
            json!({ "ok": ok, "store": store })
        }
        "readFollowBookRaw" => json!({
            "book": read_follow_book_raw(q.get("doc").and_then(Value::as_str), s(q, "subscriptionId"))
        }),
        "writeFollowBookRaw" => json!({
            "doc": write_follow_book_raw(
                q.get("doc").and_then(Value::as_str),
                s(q, "subscriptionId"),
                s(q, "value"),
            )
        }),
        "loadHistoryTombstones" => load_history_tombstones(q.get("raw").and_then(Value::as_str)),
        "saveHistoryTombstones" => json!({
            "raw": save_history_tombstones(q.get("tombstones").unwrap_or(&Value::Null))
        }),
        "snapshotKeys" => {
            let store: BTreeMap<String, String> = serde_json::from_value(
                q.get("store").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            let keys: Vec<String> = q.get("keys").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            json!({ "snapshot": snapshot_keys(&store, &keys) })
        }
        "restoreSnapshot" => {
            let mut store: BTreeMap<String, String> = serde_json::from_value(
                q.get("store").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            let snapshot: BTreeMap<String, Option<String>> = serde_json::from_value(
                q.get("snapshot").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            let keys: Vec<String> = q.get("keys").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            let ok = restore_snapshot(&mut store, &snapshot, &keys);
            json!({ "ok": ok, "store": store })
        }
        "liveLineKey" => json!({
            "key": live_line_key(q.get("bean").unwrap_or(&Value::Null), q.get("channel").unwrap_or(&Value::Null))
        }),
        "preferredLine" => {
            let store: BTreeMap<String, String> = serde_json::from_value(
                q.get("store").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            json!({ "url": preferred_line_url(
                &store, q.get("bean").unwrap_or(&Value::Null),
                q.get("channel").unwrap_or(&Value::Null), s(q, "fallback"),
            ) })
        }
        "rememberLine" => {
            let mut store: BTreeMap<String, String> = serde_json::from_value(
                q.get("store").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            let changed = remember_line(
                &mut store, q.get("bean").unwrap_or(&Value::Null),
                q.get("channel").unwrap_or(&Value::Null), q.get("line").unwrap_or(&Value::Null),
            );
            json!({ "changed": changed, "store": store })
        }
        "loadWindowSize" => match load_window_size(q.get("raw").and_then(Value::as_str)) {
            Some((w, h)) => json!({ "width": w, "height": h }),
            None => Value::Null,
        },
        "saveWindowSize" => json!({ "raw": save_window_size(
            if b(q, "none") { None } else {
                q.get("width").and_then(Value::as_f64).zip(q.get("height").and_then(Value::as_f64))
            }
        ) }),
        "protectSecret" => json!({ "stored": protect_secret(s(q, "text")) }),
        "unprotectSecret" => json!({ "text": unprotect_secret(s(q, "stored")) }),
        "setSourceHealthJson" => {
            let mut store: BTreeMap<String, String> = serde_json::from_value(
                q.get("store").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            set_source_health_json(&mut store, s(q, "json"));
            json!({ "store": store })
        }
        "dropLegacySourceSpeed" => {
            let mut store: BTreeMap<String, String> = serde_json::from_value(
                q.get("store").cloned().unwrap_or(json!({})),
            ).unwrap_or_default();
            json!({ "dropped": drop_legacy_source_speed(&mut store), "store": store })
        }
        "loadLocalMediaDirs" => json!({ "dirs": load_local_media_dirs(q.get("raw").and_then(Value::as_str)) }),
        _ => json!({ "error": "unknown local_store_scope action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_key_and_scoping() {
        assert!(is_personal_key(K_HISTORY));
        assert!(is_personal_key("kniephos.viewer.u2.history"));
        assert!(!is_personal_key("kniephos.viewer.u2.proxy"));
        assert!(!is_personal_key("kniephos.viewer.u2"));
        assert_eq!(scoped_key_for_viewer(K_HISTORY, "viewer-default"), K_HISTORY);
        assert_eq!(scoped_key_for_viewer(K_HISTORY, "u2"), "kniephos.viewer.u2.history");
        assert_eq!(scoped_key(K_FAVORITES, None), K_FAVORITES);
        assert_eq!(scoped_key(K_FAVORITES, Some("u3")), "kniephos.viewer.u3.favorites");
    }

    #[test]
    fn overlay_and_personal_write_guard() {
        let mut overlay = PersonalOverlay::default();
        overlay.remember("kniephos.history", Some("[]".into()));
        assert_eq!(overlay.read("kniephos.history", None).unwrap(), "[]");
        overlay.sync(&[]);
        assert_eq!(overlay.read("kniephos.history", Some("[\"old\"]")), Some("[\"old\"]".into()));
        let mut store = BTreeMap::new();
        assert!(!write_personal_raw(&mut store, K_PROXY, Some("{}"), false));
        assert!(write_personal_raw(&mut store, K_HISTORY, Some("[]"), false));
        assert!(!write_personal_raw(&mut store, K_HISTORY, Some("[\"x\"]"), true));
        assert_eq!(store.get(K_HISTORY).unwrap(), "[]");
    }

    #[test]
    fn follow_book_slot_and_corrupt_guard() {
        assert_eq!(read_follow_book_raw(Some("{bad"), "s1"), None);
        assert_eq!(write_follow_book_raw(Some("{bad"), "s1", "v"), None);
        let doc = write_follow_book_raw(None, "s1", "book1").unwrap();
        let doc = write_follow_book_raw(Some(&doc), "s2", "book2").unwrap();
        assert_eq!(read_follow_book_raw(Some(&doc), "s1").unwrap(), "book1");
        assert_eq!(read_follow_book_raw(Some(&doc), "s2").unwrap(), "book2");
    }

    #[test]
    fn tombstones_and_snapshot_rollback() {
        assert_eq!(load_history_tombstones(Some("{bad"))["empty"], true);
        let saved = save_history_tombstones(&json!({
            "deleted": {"a|b": "2026-12-24T00:00:00Z"}, "clear": null,
        })).unwrap();
        let parsed = load_history_tombstones(Some(&saved));
        assert_eq!(parsed["deleted"]["a|b"], "2026-12-24T00:00:00Z");
        assert_eq!(save_history_tombstones(&json!({"deleted": {}, "clear": null})), None);
        let mut store = BTreeMap::new();
        store.insert(K_HISTORY.into(), "[\"old\"]".into());
        let snap = snapshot_keys(&store, &[K_HISTORY.into(), K_FAVORITES.into()]);
        store.insert(K_HISTORY.into(), "[\"new\"]".into());
        store.insert(K_FAVORITES.into(), "[\"temp\"]".into());
        assert!(restore_snapshot(&mut store, &snap, &[K_HISTORY.into(), K_FAVORITES.into()]));
        assert_eq!(store.get(K_HISTORY).unwrap(), "[\"old\"]");
        assert!(!store.contains_key(K_FAVORITES));
    }

    #[test]
    fn live_line_hash_window_size_and_secret() {
        let bean = json!({"name":"CCTV","api":"a","url":"http://x/1"});
        let ch = json!({"tvgId":"c1","name":"CCTV1","lines":[{"url":"http://x/l1"},{"url":"http://x/l2"}]});
        let key = live_line_key(&bean, &ch);
        assert!(key.starts_with("kniephos.liveLine."));
        let mut store = BTreeMap::new();
        assert!(remember_line(&mut store, &bean, &ch, &ch["lines"][1]));
        assert_eq!(preferred_line_url(&store, &bean, &ch, "http://fallback"), "http://x/l2");
        assert!(!remember_line(&mut store, &bean, &ch, &ch["lines"][1]));
        assert_eq!(load_window_size(Some("1280x720")), Some((1280.0, 720.0)));
        assert_eq!(save_window_size(Some((1280.4, 720.6))).unwrap(), "1280x721");
        let stored = protect_secret("my-secret");
        assert_eq!(unprotect_secret(&stored).unwrap(), "my-secret");
        assert_eq!(load_local_media_dirs(Some("[\" D:/v \",\"\"]")), vec!["D:/v".to_string()]);
    }
}
