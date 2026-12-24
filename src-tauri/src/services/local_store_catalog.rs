//! 上游 `services/local_store.dart` 持久化键目录与类型化读写规则（v3.26）。
//!
//! 补齐 `local_store_scope.rs` 之外全部 LocalStore 具体读写入口：
//! - 凭据类键（DriveAccounts / XunleiAccount / VideoDownloads / DavServers / MediaServers /
//!   AssrtToken / Proxy）落盘前经 `credential_vault` 加密，读取失败回落空值；
//! - JSON 列表加载严格过滤 `Map` 元素，坏数据回落空列表，不污染下游模型；
//! - 成员作用域键读写区分「当前成员」与「显式成员」，异步任务绑定成员后不受切档影响；
//! - 收藏/历史/墓碑/搜索历史/跳过片段/字幕选择等个人键按成员命名空间隔离；
//! - 旧键清理（`dropLegacySourceSpeed`）、快照抓取与回滚（不经 debugWriteHook）；
//! - 直播线路只存 URL 的 SHA-256 摘要，不落盘临时凭据。

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::credential_vault::{protect, unprotect};
use super::local_store_scope::{
    drop_legacy_source_speed, is_personal_key, load_history_tombstones, load_window_size,
    preferred_line_url, remember_line, save_history_tombstones, save_window_size, scoped_key,
    scoped_key_for_viewer, write_follow_book_raw, write_personal_raw, K_PROFILES,
    K_PROFILE_HISTORY, K_KAZUMI_RULES, K_ACTIVE_PROFILE, K_ACTIVE_SITE, K_ACTIVE_LIVE,
    K_ACTIVE_LIVE_PROFILE, K_THEME_MODE, K_ACCENT_INDEX, K_NAV_BAR_SIZE, K_NAV_BAR_POSITION,
    K_NAV_BAR_AUTO_HIDE, K_HOME_COLUMNS, K_HOME_BROWSE_MODE, K_LIVE_LAYOUT_MODE, K_LIVE_FAVORITES,
    K_SHOW_MOVIE_QUOTES, K_FLOW_RECEIVE_ENABLED, K_FAVORITES, K_HISTORY, K_HISTORY_TOMBSTONES,
    K_SOURCE_HEALTH, K_SEARCH_HISTORY, K_PLAYER_SETTINGS, K_VIDEO_DOWNLOADS,
    K_DRIVE_ACCOUNTS, K_XUNLEI_ACCOUNT, K_LOCAL_LIVES, K_ASSRT_TOKEN, K_CUSTOM_SUBTITLE_APIS,
    K_LIVE_UA_POLICY, K_DANMAKU_SETTINGS, K_CONTENT_FILTER, K_MOVIE_QUOTES, K_ARTWORK_CACHE,
    K_EULA_ACCEPTED, K_SKIP_SEGMENTS, K_SUBTITLE_CHOICE, K_DAV_SERVERS, K_PROXY, K_WINDOW_SIZE,
    K_SYNC_SETTINGS, K_MEDIA_SERVERS, K_LOCAL_MEDIA_DIRS,
};

pub const K_SITE_FAVORITES_PREFIX: &str = "kniephos.siteFavorites.";

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn raw_str(store: &BTreeMap<String, Value>, key: &str) -> Option<String> {
    store.get(key).and_then(Value::as_str).map(str::to_string)
}

fn raw_bool(store: &BTreeMap<String, Value>, key: &str) -> Option<bool> {
    store.get(key).and_then(Value::as_bool)
}

fn raw_i64(store: &BTreeMap<String, Value>, key: &str) -> Option<i64> {
    store.get(key).and_then(Value::as_i64)
}

fn as_text_list(store: &BTreeMap<String, Value>, key: &str) -> Vec<String> {
    match store.get(key) {
        Some(Value::Array(arr)) => arr
            .iter()
            .map(|v| match v {
                Value::String(x) => x.trim().to_string(),
                other => other.to_string(),
            })
            .filter(|v| !v.is_empty())
            .collect(),
        _ => vec![],
    }
}

fn as_obj_list(store: &BTreeMap<String, Value>, key: &str) -> Vec<Value> {
    match store.get(key) {
        Some(Value::Array(arr)) => arr.iter().filter(|v| v.is_object()).cloned().collect(),
        _ => vec![],
    }
}

fn parse_json_array(raw: Option<&str>) -> Vec<Value> {
    let Some(text) = raw else { return vec![] };
    if text.trim().is_empty() {
        return vec![];
    }
    serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter(|v| v.is_object())
        .collect()
}

fn parse_json_obj(raw: Option<&str>) -> Value {
    let Some(text) = raw else { return json!({}) };
    if text.trim().is_empty() {
        return json!({});
    }
    serde_json::from_str::<Value>(text)
        .ok()
        .filter(|v| v.is_object())
        .unwrap_or_else(|| json!({}))
}

fn parse_vault_array(store: &BTreeMap<String, Value>, key: &str) -> Vec<Value> {
    let Some(raw) = raw_str(store, key) else { return vec![] };
    let Some(plain) = unprotect(&raw) else { return vec![] };
    if plain.is_empty() {
        return vec![];
    }
    parse_json_array(Some(&plain))
}

fn do_write_string(
    store: &mut BTreeMap<String, Value>,
    key: &str,
    value: Option<String>,
    hook_fail: bool,
    personal_sink: bool,
    sink_accept: bool,
) -> bool {
    if personal_sink && is_personal_key(key) && !sink_accept {
        return false;
    }
    if hook_fail {
        return false;
    }
    match value {
        Some(v) => {
            store.insert(key.to_string(), Value::String(v));
        }
        None => {
            store.remove(key);
        }
    }
    true
}

/// 值写入：保留 bool/int/数组原类型，字符串写入走 `doWrite` 门禁。
fn put_typed(
    store: &mut BTreeMap<String, Value>,
    key: &str,
    value: Value,
    hook_fail: bool,
) -> bool {
    if hook_fail {
        return false;
    }
    store.insert(key.to_string(), value);
    true
}

pub struct Catalog {
    pub store: BTreeMap<String, Value>,
    pub viewer_scope: Option<String>,
    pub hook_fail: bool,
    pub personal_sink: bool,
    pub sink_accept: bool,
}

impl Catalog {
    pub fn from_q(q: &Value) -> Self {
        let store = q.get("store")
            .and_then(Value::as_object)
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        let viewer_scope = q.get("viewerScope").and_then(Value::as_str).map(str::to_string);
        Self {
            store,
            viewer_scope,
            hook_fail: b(q, "debugWriteHook"),
            personal_sink: b(q, "personalWriteSink"),
            sink_accept: q.get("sinkAccept").and_then(Value::as_bool).unwrap_or(true),
        }
    }

    pub fn key(&self, base: &str) -> String {
        scoped_key(base, self.viewer_scope.as_deref())
    }

    pub fn put_str(&mut self, key: &str, value: String) -> bool {
        do_write_string(&mut self.store, key, Some(value), self.hook_fail, self.personal_sink, self.sink_accept)
    }

    pub fn put_json(&mut self, key: &str, value: Value) -> bool {
        do_write_string(
            &mut self.store,
            key,
            Some(value.to_string()),
            self.hook_fail,
            self.personal_sink,
            self.sink_accept,
        )
    }

    pub fn put_raw(&mut self, key: &str, value: Value) -> bool {
        put_typed(&mut self.store, key, value, self.hook_fail)
    }

    pub fn remove(&mut self, key: &str) -> bool {
        do_write_string(&mut self.store, key, None, self.hook_fail, self.personal_sink, self.sink_accept)
    }

    pub fn put_vault_json(&mut self, key: &str, value: Value) -> bool {
        let plain = value.to_string();
        self.put_str(key, protect(&plain))
    }

    fn put_nullable_key(&mut self, base: &str, val: Option<&str>) -> bool {
        let key = self.key(base);
        match val {
            Some(v) if !v.trim().is_empty() => self.put_str(&key, v.trim().to_string()),
            _ => self.remove(&key),
        }
    }

    pub fn snapshot_keys(&self, keys: &[String]) -> Value {
        let mut out = serde_json::Map::new();
        for key in keys {
            out.insert(key.clone(), self.store.get(key).cloned().unwrap_or(Value::Null));
        }
        Value::Object(out)
    }

    pub fn restore_snapshot(&mut self, snapshot: &Value, keys: &[String]) -> bool {
        // 回滚不经过 debugWriteHook：模拟失败时也必须尽力恢复导入前数据。
        let mut staged = self.store.clone();
        for key in keys {
            match snapshot.get(key) {
                None => return false,
                Some(Value::Null) => {
                    staged.remove(key);
                }
                Some(v) => {
                    staged.insert(key.clone(), v.clone());
                }
            }
        }
        self.store = staged;
        true
    }

    pub fn run(&mut self, q: &Value) -> Value {
        let action = s(q, "action");
        let base = s(q, "base");
        let viewer = s(q, "viewer");
        match action.as_str() {
            "readRawMeta" => json!(raw_str(&self.store, &s(q, "key"))),
            "writeRawMeta" => json!(self.put_str(&s(q, "key"), s(q, "value"))),
            "readRawMetaFresh" => json!(raw_str(&self.store, &s(q, "key"))),
            "rawMetaKeys" => json!(self.store.keys().cloned().collect::<Vec<String>>()),
            "removeRawMeta" => json!(self.remove(&s(q, "key"))),
            "writePersonalRaw" => {
                let key = s(q, "key");
                let val = q.get("value").and_then(Value::as_str);
                let mut string_store: BTreeMap<String, String> = self.store.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect();
                let ok = write_personal_raw(&mut string_store, &key, val, self.hook_fail);
                if ok {
                    if let Some(v) = val {
                        self.store.insert(key, Value::String(v.to_string()));
                    } else {
                        self.store.remove(&key);
                    }
                }
                json!(ok)
            }
            "scopedKey" => json!(self.key(&base)),
            "scopedKeyForViewer" => json!(scoped_key_for_viewer(&base, &viewer)),
            "readScopedString" => json!(raw_str(&self.store, &self.key(&base))),
            "writeScopedString" => json!(self.put_str(&self.key(&base), s(q, "value"))),
            "readScopedStringForViewer" => json!(raw_str(&self.store, &scoped_key_for_viewer(&base, &viewer))),
            "writeScopedStringForViewer" => {
                json!(self.put_str(&scoped_key_for_viewer(&base, &viewer), s(q, "value")))
            }
            "writeScopedStringForViewerOrRemove" => {
                let key = scoped_key_for_viewer(&base, &viewer);
                let val = q.get("value").and_then(Value::as_str);
                json!(match val {
                    Some(v) => self.put_str(&key, v.to_string()),
                    None => self.remove(&key),
                })
            }
            "readFollowBooksDocRaw" => json!(raw_str(&self.store, &self.key("kniephos.followBooks"))),
            "readFollowBooksDocRawForViewer" => {
                json!(raw_str(&self.store, &scoped_key_for_viewer("kniephos.followBooks", &viewer)))
            }
            "writeFollowBooksDocRaw" => {
                json!(self.put_str(&self.key("kniephos.followBooks"), s(q, "value")))
            }
            "writeFollowBookRawForViewer" => {
                let key = scoped_key_for_viewer("kniephos.followBooks", &viewer);
                let doc = raw_str(&self.store, &key);
                match write_follow_book_raw(doc.as_deref(), &s(q, "subscriptionId"), &s(q, "value")) {
                    Some(next) => json!(self.put_str(&key, next)),
                    None => json!(false),
                }
            }
            "readViewingEventsRaw" => json!(raw_str(&self.store, &self.key("kniephos.viewingEvents"))),
            "writeViewingEventsRaw" => {
                json!(self.put_str(&self.key("kniephos.viewingEvents"), s(q, "value")))
            }
            "readViewingEventsRawForViewer" => {
                json!(raw_str(&self.store, &scoped_key_for_viewer("kniephos.viewingEvents", &viewer)))
            }
            "writeViewingEventsRawForViewer" => {
                json!(self.put_str(&scoped_key_for_viewer("kniephos.viewingEvents", &viewer), s(q, "value")))
            }
            "readFollowCatalogsRawForViewer" => {
                json!(raw_str(&self.store, &scoped_key_for_viewer("kniephos.followCatalogs", &viewer)))
            }
            "writeFollowCatalogsRawForViewer" => {
                json!(self.put_str(&scoped_key_for_viewer("kniephos.followCatalogs", &viewer), s(q, "value")))
            }
            "loadFavorites" | "loadFavoritesForViewer" => {
                let key = if action == "loadFavoritesForViewer" {
                    scoped_key_for_viewer(K_FAVORITES, &viewer)
                } else {
                    self.key(K_FAVORITES)
                };
                json!(parse_json_array(raw_str(&self.store, &key).as_deref()))
            }
            "saveFavorites" => {
                json!(self.put_json(&self.key(K_FAVORITES), q.get("items").cloned().unwrap_or_else(|| json!([]))))
            }
            "writeFavoritesForViewer" => json!(self.put_json(
                &scoped_key_for_viewer(K_FAVORITES, &viewer),
                q.get("items").cloned().unwrap_or_else(|| json!([])),
            )),
            "loadHistory" | "loadHistoryForViewer" => {
                let key = if action == "loadHistoryForViewer" {
                    scoped_key_for_viewer(K_HISTORY, &viewer)
                } else {
                    self.key(K_HISTORY)
                };
                json!(parse_json_array(raw_str(&self.store, &key).as_deref()))
            }
            "saveHistory" => {
                json!(self.put_json(&self.key(K_HISTORY), q.get("items").cloned().unwrap_or_else(|| json!([]))))
            }
            "writeHistoryRawForViewer" => json!(self.put_json(
                &scoped_key_for_viewer(K_HISTORY, &viewer),
                q.get("items").cloned().unwrap_or_else(|| json!([])),
            )),
            "loadHistoryTombstones" | "loadHistoryTombstonesForViewer" => {
                let key = if action == "loadHistoryTombstonesForViewer" {
                    scoped_key_for_viewer(K_HISTORY_TOMBSTONES, &viewer)
                } else {
                    self.key(K_HISTORY_TOMBSTONES)
                };
                load_history_tombstones(raw_str(&self.store, &key).as_deref())
            }
            "saveHistoryTombstones" | "writeHistoryTombstonesRawForViewer" => {
                let key = if action == "writeHistoryTombstonesRawForViewer" {
                    scoped_key_for_viewer(K_HISTORY_TOMBSTONES, &viewer)
                } else {
                    self.key(K_HISTORY_TOMBSTONES)
                };
                match save_history_tombstones(q.get("tombstones").unwrap_or(&Value::Null)) {
                    Some(next) => json!(self.put_str(&key, next)),
                    None => json!(self.remove(&key)),
                }
            }
            "loadProfiles" => json!(parse_json_array(raw_str(&self.store, K_PROFILES).as_deref())),
            "saveProfiles" => json!(self.put_json(K_PROFILES, q.get("items").cloned().unwrap_or_else(|| json!([])))),
            "loadProfileHistory" => json!(parse_json_array(raw_str(&self.store, K_PROFILE_HISTORY).as_deref())
                .into_iter()
                .filter(|v| !s(v, "profileId").is_empty() && !s(v, "rawJson").is_empty())
                .collect::<Vec<Value>>()),
            "saveProfileHistory" => json!(self.put_json(K_PROFILE_HISTORY, q.get("items").cloned().unwrap_or_else(|| json!([])))),
            "loadKazumiRules" => json!(parse_json_array(raw_str(&self.store, K_KAZUMI_RULES).as_deref())),
            "saveKazumiRules" => json!(self.put_json(K_KAZUMI_RULES, q.get("items").cloned().unwrap_or_else(|| json!([])))),
            "loadDriveAccounts" => {
                let mut out = serde_json::Map::new();
                for acc in parse_vault_array(&self.store, K_DRIVE_ACCOUNTS) {
                    let provider = s(&acc, "provider");
                    if !provider.is_empty() {
                        out.insert(provider, acc);
                    }
                }
                Value::Object(out)
            }
            "saveDriveAccounts" => {
                let accounts = q.get("accounts").unwrap_or(&Value::Null);
                let list: Vec<Value> = accounts.as_object()
                    .map(|m| m.values().cloned().collect())
                    .unwrap_or_default();
                json!(self.put_vault_json(K_DRIVE_ACCOUNTS, Value::Array(list)))
            }
            "loadXunleiAccount" => {
                let raw = raw_str(&self.store, K_XUNLEI_ACCOUNT).unwrap_or_default();
                let plain = unprotect(&raw).unwrap_or_default();
                parse_json_obj(Some(&plain))
            }
            "saveXunleiAccount" => {
                json!(self.put_str(K_XUNLEI_ACCOUNT, protect(&q.get("account").unwrap_or(&Value::Null).to_string())))
            }
            "clearXunleiAccount" => json!(self.remove(K_XUNLEI_ACCOUNT)),
            "loadLocalLives" => json!(parse_json_array(raw_str(&self.store, K_LOCAL_LIVES).as_deref())),
            "saveLocalLives" => json!(self.put_json(K_LOCAL_LIVES, q.get("items").cloned().unwrap_or_else(|| json!([])))),
            "loadDavServers" => {
                json!(parse_vault_array(&self.store, K_DAV_SERVERS)
                    .into_iter()
                    .filter(|v| !s(v, "id").is_empty() && !s(v, "url").trim().is_empty())
                    .collect::<Vec<Value>>())
            }
            "saveDavServers" => {
                json!(self.put_vault_json(K_DAV_SERVERS, q.get("items").cloned().unwrap_or_else(|| json!([]))))
            }
            "loadMediaServers" => {
                json!(parse_vault_array(&self.store, K_MEDIA_SERVERS)
                    .into_iter()
                    .filter(|v| !s(v, "id").is_empty() && !s(v, "baseUrl").trim().is_empty())
                    .collect::<Vec<Value>>())
            }
            "saveMediaServers" => {
                json!(self.put_vault_json(K_MEDIA_SERVERS, q.get("items").cloned().unwrap_or_else(|| json!([]))))
            }
            "loadVideoDownloadRecords" => {
                let mut list = parse_vault_array(&self.store, K_VIDEO_DOWNLOADS);
                list.sort_by(|a, b| i(b, "createdAt").cmp(&i(a, "createdAt")));
                json!(list)
            }
            "saveVideoDownloadRecords" => {
                json!(self.put_vault_json(K_VIDEO_DOWNLOADS, q.get("items").cloned().unwrap_or_else(|| json!([]))))
            }
            "loadPlayerSettings" => json!(parse_json_obj(raw_str(&self.store, K_PLAYER_SETTINGS).as_deref())),
            "savePlayerSettings" => json!(self.put_json(K_PLAYER_SETTINGS, q.get("settings").unwrap_or(&Value::Null).clone())),
            "loadSyncSettings" => json!(parse_json_obj(raw_str(&self.store, K_SYNC_SETTINGS).as_deref())),
            "saveSyncSettings" => json!(self.put_json(K_SYNC_SETTINGS, q.get("settings").unwrap_or(&Value::Null).clone())),
            "loadLocalMediaDirs" => json!(as_text_list(&self.store, K_LOCAL_MEDIA_DIRS)),
            "saveLocalMediaDirs" => json!(self.put_json(K_LOCAL_MEDIA_DIRS, q.get("items").cloned().unwrap_or_else(|| json!([])))),
            "loadSearchHistory" => {
                json!(parse_json_array(raw_str(&self.store, &self.key(K_SEARCH_HISTORY)).as_deref())
                    .iter()
                    .map(|v| v.as_str().unwrap_or("").to_string())
                    .collect::<Vec<String>>())
            }
            "saveSearchHistory" => json!(self.put_json(&self.key(K_SEARCH_HISTORY), q.get("items").cloned().unwrap_or_else(|| json!([])))),
            "loadSkipSegments" => json!(parse_json_obj(raw_str(&self.store, &self.key(K_SKIP_SEGMENTS)).as_deref())),
            "saveSkipSegments" => json!(self.put_json(&self.key(K_SKIP_SEGMENTS), q.get("records").unwrap_or(&Value::Null).clone())),
            "loadSubtitleChoices" => json!(parse_json_obj(raw_str(&self.store, &self.key(K_SUBTITLE_CHOICE)).as_deref())),
            "saveSubtitleChoices" => json!(self.put_json(&self.key(K_SUBTITLE_CHOICE), q.get("choices").unwrap_or(&Value::Null).clone())),
            "siteFavorites" => json!(as_text_list(&self.store, &format!("{K_SITE_FAVORITES_PREFIX}{}", s(q, "profile")))),
            "saveSiteFavorites" => json!(self.put_json(
                &format!("{K_SITE_FAVORITES_PREFIX}{}", s(q, "profile")),
                q.get("keys").cloned().unwrap_or_else(|| json!([])),
            )),
            "loadLiveFavorites" => json!(as_text_list(&self.store, K_LIVE_FAVORITES)),
            "saveLiveFavorites" => json!(self.put_json(K_LIVE_FAVORITES, q.get("keys").cloned().unwrap_or_else(|| json!([])))),
            "saveDanmakuSettingsJson" => json!(self.put_str(&self.key(K_DANMAKU_SETTINGS), s(q, "json"))),
            "saveContentFilterJson" => json!(self.put_str(&self.key(K_CONTENT_FILTER), s(q, "json"))),
            "saveMovieQuotesCacheJson" => json!(self.put_str(K_MOVIE_QUOTES, s(q, "json"))),
            "saveArtworkCacheJson" => json!(self.put_str(K_ARTWORK_CACHE, s(q, "json"))),
            "setAssrtToken" => json!(self.put_str(K_ASSRT_TOKEN, protect(s(q, "token").trim()))),
            "setCustomSubtitleApis" => json!(self.put_str(K_CUSTOM_SUBTITLE_APIS, s(q, "text").trim().to_string())),
            "saveLiveUaPolicyJson" => json!(self.put_str(K_LIVE_UA_POLICY, s(q, "json"))),
            "setProxyJson" => {
                let text = s(q, "json");
                if text.trim().is_empty() {
                    json!(self.remove(K_PROXY))
                } else {
                    json!(self.put_str(K_PROXY, protect(&text)))
                }
            }
            "setSourceHealthJson" => {
                let text = s(q, "json");
                if text.trim().is_empty() {
                    json!(self.remove(K_SOURCE_HEALTH))
                } else {
                    json!(self.put_str(K_SOURCE_HEALTH, text))
                }
            }
            "dropLegacySourceSpeed" => {
                let mut string_store: BTreeMap<String, String> = self.store.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect();
                let existed = drop_legacy_source_speed(&mut string_store);
                self.store = string_store.into_iter().map(|(k, v)| (k, Value::String(v))).collect();
                json!({"ok": true, "removed": existed})
            }
            "setEulaAccepted" => json!(self.put_raw(K_EULA_ACCEPTED, Value::Bool(b(q, "value")))),
            "setThemeMode" => json!(self.put_str(K_THEME_MODE, s(q, "mode"))),
            "setAccentIndex" => json!(self.put_raw(K_ACCENT_INDEX, json!(i(q, "index")))),
            "setNavBarPosition" => json!(self.put_str(K_NAV_BAR_POSITION, s(q, "value"))),
            "setNavBarSize" => json!(self.put_raw(K_NAV_BAR_SIZE, json!(i(q, "value")))),
            "setNavBarAutoHide" => json!(self.put_raw(K_NAV_BAR_AUTO_HIDE, Value::Bool(b(q, "value")))),
            "setHomeColumns" => json!(self.put_raw(K_HOME_COLUMNS, json!(i(q, "value")))),
            "setHomeBrowseMode" => json!(self.put_raw(K_HOME_BROWSE_MODE, json!(i(q, "value")))),
            "setLiveLayoutMode" => json!(self.put_raw(K_LIVE_LAYOUT_MODE, json!(i(q, "value")))),
            "setShowMovieQuotes" => json!(self.put_raw(K_SHOW_MOVIE_QUOTES, Value::Bool(b(q, "value")))),
            "setFlowReceiveEnabled" => json!(self.put_raw(K_FLOW_RECEIVE_ENABLED, Value::Bool(b(q, "value")))),
            "setActiveProfileId" => json!(self.put_nullable_key(K_ACTIVE_PROFILE, q.get("id").and_then(Value::as_str))),
            "setActiveSiteKey" => json!(self.put_nullable_key(K_ACTIVE_SITE, q.get("key").and_then(Value::as_str))),
            "setActiveLiveProfileId" => json!(self.put_nullable_key(K_ACTIVE_LIVE_PROFILE, q.get("id").and_then(Value::as_str))),
            "setActiveLiveKey" => json!(self.put_nullable_key(K_ACTIVE_LIVE, q.get("key").and_then(Value::as_str))),
            "loadWindowSize" => {
                let raw = raw_str(&self.store, K_WINDOW_SIZE);
                match load_window_size(raw.as_deref()) {
                    Some((w, h)) => json!({"width": w, "height": h}),
                    None => Value::Null,
                }
            }
            "saveWindowSize" => {
                let size = q.get("size").unwrap_or(&Value::Null);
                let parsed = if size.is_null() {
                    None
                } else {
                    let w = size.get("width").and_then(Value::as_f64);
                    let h = size.get("height").and_then(Value::as_f64);
                    match (w, h) {
                        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => Some((w, h)),
                        _ => return json!({"ok": false, "reason": "invalidSize"}),
                    }
                };
                match save_window_size(parsed) {
                    Some(next) => json!(self.put_str(K_WINDOW_SIZE, next)),
                    None => json!(self.remove(K_WINDOW_SIZE)),
                }
            }
            "preferredLine" => {
                let string_store: BTreeMap<String, String> = self.store.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect();
                let url = preferred_line_url(
                    &string_store,
                    q.get("bean").unwrap_or(&Value::Null),
                    q.get("channel").unwrap_or(&Value::Null),
                    &s(q, "fallbackUrl"),
                );
                json!({"url": url, "keys": string_store.keys().cloned().collect::<Vec<String>>()})
            }
            "rememberLine" => {
                let mut string_store: BTreeMap<String, String> = self.store.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect();
                remember_line(
                    &mut string_store,
                    q.get("bean").unwrap_or(&Value::Null),
                    q.get("channel").unwrap_or(&Value::Null),
                    q.get("line").unwrap_or(&Value::Null),
                );
                for (k, v) in string_store {
                    self.store.insert(k, Value::String(v));
                }
                json!({"ok": true})
            }
            "snapshotKeys" => {
                let keys: Vec<String> = q.get("keys")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect())
                    .unwrap_or_default();
                self.snapshot_keys(&keys)
            }
            "restoreSnapshot" => {
                let keys: Vec<String> = q.get("keys")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect())
                    .unwrap_or_default();
                json!(self.restore_snapshot(q.get("snapshot").unwrap_or(&Value::Null), &keys))
            }
            _ => json!({"ok": false, "reason": "unknownAction"}),
        }
    }
}

pub fn handle(q: &Value) -> Value {
    let mut catalog = Catalog::from_q(q);
    let result = catalog.run(q);
    json!({"result": result, "store": catalog.store})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scoped_keys_isolate_viewers() {
        let mut c = Catalog::from_q(&json!({"viewerScope": "viewer-alice"}));
        assert_eq!(c.key(K_FAVORITES), "kniephos.viewer.viewer-alice.favorites");
        c.run(&json!({"action": "saveFavorites", "items": [{"id": "a"}]}));
        let mut bob = Catalog::from_q(&json!({"viewerScope": "viewer-bob", "store": c.store.clone()}));
        assert_eq!(bob.run(&json!({"action": "loadFavorites"})), json!([]));
        let mut default = Catalog::from_q(&json!({"viewerScope": "viewer-default", "store": c.store.clone()}));
        assert_eq!(default.run(&json!({"action": "loadFavorites"})), json!([]));
        assert_eq!(c.run(&json!({"action": "loadFavorites"})), json!([{"id": "a"}]));
    }

    #[test]
    fn credential_keys_are_protected_and_corrupt_data_is_isolated() {
        let mut c = Catalog::from_q(&json!({}));
        c.run(&json!({"action": "saveDavServers", "items": [{"id": "d1", "url": "https://dav.example"}]}));
        assert!(!raw_str(&c.store, K_DAV_SERVERS).unwrap_or_default().contains("dav.example"));
        assert_eq!(c.run(&json!({"action": "loadDavServers"}))[0]["id"], "d1");
        c.store.insert(K_PROFILES.into(), Value::String("NOT JSON".into()));
        assert_eq!(c.run(&json!({"action": "loadProfiles"})), json!([]));
        c.store.insert(K_DRIVE_ACCOUNTS.into(), Value::String("garbage".into()));
        assert_eq!(c.run(&json!({"action": "loadDriveAccounts"})), json!({}));
    }

    #[test]
    fn snapshot_restore_bypasses_debug_write_hook() {
        let mut c = Catalog::from_q(&json!({"store": {K_THEME_MODE: "dark"}}));
        let snap = c.snapshot_keys(&[K_THEME_MODE.to_string()]);
        c.hook_fail = true;
        assert_eq!(c.run(&json!({"action": "setThemeMode", "mode": "light"})), false);
        assert_eq!(c.run(&json!({"action": "restoreSnapshot", "snapshot": snap, "keys": [K_THEME_MODE]})), true);
        assert_eq!(raw_str(&c.store, K_THEME_MODE).as_deref(), Some("dark"));
    }

    #[test]
    fn nullable_keys_remove_on_empty_and_window_size_roundtrip() {
        let mut c = Catalog::from_q(&json!({}));
        c.run(&json!({"action": "setActiveProfileId", "id": "p1"}));
        assert_eq!(raw_str(&c.store, K_ACTIVE_PROFILE).as_deref(), Some("p1"));
        c.run(&json!({"action": "setActiveProfileId", "id": ""}));
        assert!(c.store.get(K_ACTIVE_PROFILE).is_none());
        c.run(&json!({"action": "saveWindowSize", "size": {"width": 1280.4, "height": 800.6}}));
        assert_eq!(raw_str(&c.store, K_WINDOW_SIZE).as_deref(), Some("1280x801"));
        assert_eq!(c.run(&json!({"action": "loadWindowSize"})), json!({"width": 1280.0, "height": 801.0}));
        c.run(&json!({"action": "saveWindowSize", "size": null}));
        assert_eq!(c.run(&json!({"action": "loadWindowSize"})), Value::Null);
    }

    #[test]
    fn personal_sink_and_hook_gate_writes() {
        let mut c = Catalog::from_q(&json!({"viewerScope": "viewer-a", "personalWriteSink": true, "sinkAccept": false}));
        assert_eq!(c.run(&json!({"action": "saveFavorites", "items": [{"id": "x"}]})), false);
        assert!(c.store.is_empty());
        c.sink_accept = true;
        assert_eq!(c.run(&json!({"action": "saveFavorites", "items": [{"id": "x"}]})), true);
        c.hook_fail = true;
        assert_eq!(c.run(&json!({"action": "setThemeMode", "mode": "light"})), false);
    }
}
