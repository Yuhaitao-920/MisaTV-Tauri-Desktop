//! 上游 `state/app_state.dart` 成员 / 追剧账本 / 历史 / 设置操作（v3.27）。
//!
//! 覆盖审计清单中 AppState 的成员、家庭可见性、FollowBook、观看事件、
//! 外部历史合并与播放器偏好设置方法，全部以纯决策函数与状态机落地。

use std::collections::{BTreeMap, HashSet};

use serde_json::{json, Value};

use super::app_state_aggregation as agg;
use super::history_progress_applier as hist;
use super::skip_segments;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[])
}
fn obj(v: &Value) -> serde_json::Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

/// 对齐 `AppState.workKeyForVod`：`sourceKey|id`。
pub fn work_key_for_vod(item: &Value) -> String {
    format!("{}|{}", s(item, "sourceKey"), s(item, "id"))
}

/// 对齐 `AppState.familyAllowsFavorite`：收藏项转 VodItem 后走 `familyAllowsVod(..., surface: 'favorite')`。
pub fn family_allows_favorite(allowance: &Value, item: &Value) -> bool {
    let vod = json!({
        "id": s(item, "vodId"),
        "name": s(item, "name"),
        "pic": s(item, "pic"),
        "remarks": s(item, "remarks"),
        "year": s(item, "year"),
        "type": s(item, "type"),
        "sourceKey": s(item, "sourceKey"),
        "sourceName": s(item, "sourceName"),
    });
    agg::family_allows_vod(allowance, &vod, "favorite")
}

/// 对齐 `AppState.setDeviceName`：trim + 最多 32 字符。
pub fn set_device_name(sync_settings: &Value, value: &str) -> Value {
    let name = value.trim();
    let clipped = if name.chars().count() > 32 {
        name.chars().take(32).collect::<String>()
    } else {
        name.to_string()
    };
    let mut next = obj(sync_settings);
    next.insert("deviceName".to_string(), json!(clipped));
    Value::Object(next)
}

/// 对齐 `AppState.setRememberedWindowSize`：拒绝非法尺寸。
pub fn set_remembered_window_size(size: &Value) -> Result<Value, &'static str> {
    if size.is_null() {
        return Ok(Value::Null);
    }
    let width = i(size, "width");
    let height = i(size, "height");
    if width < 320 || height < 240 || width > 16384 || height > 16384 {
        return Err("invalidWindowSize");
    }
    Ok(json!({"width": width, "height": height}))
}

/// 对齐 `AppState.createViewerMember`：默认成员、ID/昵称校验、儿童默认保守权限。
pub fn create_viewer_member(runtime: Option<&Value>, input: &Value) -> Option<Value> {
    let runtime = runtime?;
    if !b(runtime, "available") {
        return None;
    }
    let id = s(input, "id").trim();
    let display = s(input, "displayName").trim();
    if id.is_empty() || display.is_empty() {
        return None;
    }
    let kind = s(input, "kind");
    let child = kind == "child";
    let max_rating = i(input, "maxRating");
    let allow_downloads = b(input, "allowDownloads") && !child;
    let allow_search = b(input, "allowSearch");
    Some(json!({
        "id": id,
        "displayName": display,
        "kind": if child { "child" } else { "standard" },
        "avatarAssetKey": if s(input, "avatarAssetKey").is_empty() { "avatar_builtin_default" } else { s(input, "avatarAssetKey") },
        "maxRating": if max_rating <= 0 { 18 } else { max_rating.min(18) },
        "allowDownloads": allow_downloads,
        "allowSearch": allow_search,
    }))
}

/// 对齐 `AppState.updateViewerMember`：记录 ID 必须存在且不可降级为匿名。
pub fn update_viewer_member(runtime: Option<&Value>, record: &Value) -> bool {
    let Some(runtime) = runtime else { return false };
    if !b(runtime, "available") || s(record, "id").trim().is_empty() || s(record, "displayName").trim().is_empty() {
        return false;
    }
    runtime.get("members").and_then(Value::as_array)
        .map(|m| m.iter().any(|v| s(v, "id") == s(record, "id")))
        .unwrap_or(false)
}

/// 对齐 `AppState.switchViewerMember`：切档即让进行中的收藏/追更检查失效，切回原档案也不复活旧结果。
pub fn switch_viewer_member(runtime: Option<&Value>, id: &str, favorite_check_gen: i64) -> Option<Value> {
    let runtime = runtime?;
    if !b(runtime, "available") || id.trim().is_empty() {
        return None;
    }
    let exists = runtime.get("members").and_then(Value::as_array)
        .map(|m| m.iter().any(|v| s(v, "id") == id))
        .unwrap_or(false);
    if !exists {
        return None;
    }
    Some(json!({
        "activeViewerId": id,
        "favoriteCheckGen": favorite_check_gen + 1,
        "favoriteChecking": false,
        "reloadUserData": true,
    }))
}

/// 对齐 `AppState.importViewerSyncBundle`：只有 applied 才触发 reloadUserDataFromStore。
pub fn import_viewer_sync_bundle(outcome: &Value, local_viewer_id: &str) -> Value {
    let applied = b(outcome, "applied");
    json!({
        "applied": applied,
        "localViewerId": local_viewer_id,
        "reloadUserData": applied,
    })
}

/// 对齐 `AppState.handleChildWindowSync`：先同步子窗口事件，再重载用户数据。
pub fn handle_child_window_sync(pending_events: usize, reload_keys: &[String]) -> Value {
    json!({
        "syncChildViewerEvents": pending_events,
        "reloadUserDataFromStore": true,
        "reloadKeys": reload_keys,
    })
}

/// 对齐 `AppState.reloadUserDataFromStore`：落盘快照重新装载后的派生设置。
pub fn reload_user_data_from_store(store: &Value) -> Value {
    let mut favorites = arr(store, "favorites").to_vec();
    favorites.sort_by(|a, b| i(b, "createdAt").cmp(&i(a, "createdAt")));
    let mut history = arr(store, "history").to_vec();
    history.sort_by(|a, b| i(b, "updatedAt").cmp(&i(a, "updatedAt")));
    let player = store.get("playerSettings").cloned().unwrap_or_else(|| json!({}));
    json!({
        "favorites": favorites,
        "history": history,
        "historyTombstones": store.get("historyTombstones").cloned().unwrap_or_else(|| json!({})),
        "searchHistory": arr(store, "searchHistory"),
        "playerSettings": player,
        "jsWorkerCount": if b(&player, "jsWorkerPool") { 3 } else { 1 },
        "keepSpiderHosts": b(&player, "keepSpiderHosts"),
        "servePoolSize": i(&player, "spiderPoolSize").clamp(1, 8),
        "skipSegments": store.get("skipSegments").cloned().unwrap_or_else(|| json!({})),
        "subtitleChoices": store.get("subtitleChoices").cloned().unwrap_or_else(|| json!({})),
        "driveAccounts": store.get("driveAccounts").cloned().unwrap_or_else(|| json!({})),
        "assrtToken": s(store, "assrtToken"),
        "customSubtitleApis": arr(store, "customSubtitleApis"),
        "liveUaPolicy": store.get("liveUaPolicy").cloned().unwrap_or_else(|| json!({})),
        "danmakuSettings": store.get("danmakuSettings").cloned().unwrap_or_else(|| json!({})),
        "contentFilter": store.get("contentFilter").cloned().unwrap_or_else(|| json!({})),
    })
}

/// 对齐 `_loadFollowBookFor`：坏文档隔离、`markCorrupt` 时仅读不写墓碑。
pub fn load_follow_book_for(viewer: &str, subscription_id: &str, raw: Option<&str>, mark_corrupt: bool) -> Value {
    let empty = json!({"viewerId": viewer, "subscriptionId": subscription_id, "works": [], "corrupt": false});
    let Some(raw) = raw else { return empty.clone() };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return empty;
    }
    match serde_json::from_str::<Value>(trimmed) {
        Ok(v) if v.is_object() => {
            let mut o = obj(&v);
            o.insert("viewerId".to_string(), json!(viewer));
            o.insert("subscriptionId".to_string(), json!(subscription_id));
            o.insert("corrupt".to_string(), json!(false));
            Value::Object(o)
        }
        _ => json!({"viewerId": viewer, "subscriptionId": subscription_id, "works": [], "corrupt": mark_corrupt}),
    }
}

/// 对齐 `AppState.persistFollowBook`：追剧账本损坏时拒绝任何落盘。
pub fn persist_follow_book(corrupt: bool, active_profile_id: &str, book: &Value) -> Result<Value, &'static str> {
    if corrupt {
        return Err("followBookCorrupt");
    }
    if active_profile_id.trim().is_empty() {
        return Err("noActiveProfile");
    }
    Ok(json!({
        "profileId": active_profile_id,
        "payload": serde_json::to_string(book).unwrap_or_else(|_| "{}".to_string()),
    }))
}

/// 对齐 `AppState.loadViewingEventsForViewer`：只返回该成员的事件。
pub fn load_viewing_events_for_viewer(events: &[Value], viewer: &str) -> Vec<Value> {
    let mut out: Vec<Value> = events.iter().filter(|e| s(e, "viewerId") == viewer).cloned().collect();
    out.sort_by(|a, b| i(a, "at").cmp(&i(b, "at")).then_with(|| s(a, "key").cmp(s(b, "key"))));
    out
}

/// 对齐 `AppState.recordViewingEvents`：成员作用域校验 + 按 key 去重追加。
pub fn record_viewing_events(existing: &[Value], viewer: &str, events: &[Value]) -> Value {
    let mut seen: HashSet<String> = existing.iter().filter(|e| s(e, "viewerId") == viewer).map(|e| s(e, "key").to_string()).collect();
    let mut out: Vec<Value> = existing.to_vec();
    let mut accepted = 0usize;
    for event in events {
        if s(event, "viewerId") != viewer || s(event, "key").is_empty() {
            continue;
        }
        if seen.insert(s(event, "key").to_string()) {
            out.push(event.clone());
            accepted += 1;
        }
    }
    json!({"events": out, "accepted": accepted, "ok": true})
}

/// 对齐 `AppState.applyFollowWatchedChanges`：三态写入，成员切换或任一写入失败整体回滚。
pub fn apply_follow_watched_changes(
    work_id: &str,
    changes: &BTreeMap<String, Option<bool>>,
    owner: &str,
    current_viewer: &str,
    existing: &BTreeMap<String, i64>,
    persisted_ok: bool,
) -> Value {
    let prefix = format!("{work_id}|");
    let mut updates = BTreeMap::new();
    let mut changed = false;
    for (key, state) in changes {
        if !key.starts_with(&prefix) {
            continue;
        }
        changed = true;
        match state {
            Some(true) => {
                updates.insert(key.clone(), json!({"watched": true, "durationMs": existing.get(key).copied().unwrap_or(0)}));
            }
            Some(false) => {
                updates.insert(key.clone(), json!({"watched": false, "durationMs": existing.get(key).copied().unwrap_or(0)}));
            }
            None => {
                updates.insert(key.clone(), json!({"watched": null, "durationMs": 0}));
            }
        }
    }
    if changed && (!persisted_ok || owner != current_viewer) {
        return json!({"ok": false, "rolledBack": true, "updates": {}});
    }
    json!({"ok": true, "rolledBack": false, "updates": updates})
}

/// 对齐 `AppState.addSearchKeyword`：trim、去重、最多 30 条。
pub fn add_search_keyword(history: &[String], keyword: &str) -> Vec<String> {
    let k = keyword.trim();
    if k.is_empty() {
        return history.to_vec();
    }
    let mut out = vec![k.to_string()];
    for item in history {
        if item != k {
            out.push(item.clone());
        }
    }
    out.truncate(30);
    out
}

/// 对齐 `AppState.mergeExternalHistory`：墓碑与 clearVersion 优先，keepLimit 截断。
pub fn merge_external_history(current: &[Value], incoming: &[Value], tombstones: &Value, keep_limit: usize) -> Value {
    let merged = hist::merge_history_snapshot(&json!({
        "current": current,
        "incoming": incoming,
        "tombstones": tombstones,
        "keepLimit": keep_limit,
    }));
    let items = arr(&merged, "items");
    let mut accepted = 0usize;
    for item in incoming {
        let key = s(item, "key");
        if !key.is_empty() && items.iter().any(|v| s(v, "key") == key && i(v, "updatedAt") == i(item, "updatedAt")) {
            accepted += 1;
        }
    }
    json!({"items": items, "accepted": accepted})
}

/// 对齐 `AppState.syncHistoryAfterFlow`：未配置 WebDAV 服务器跳过，同步失败不影响播放结束。
pub fn sync_history_after_flow(dav_server_id: &str, sync_ok: bool) -> Value {
    if dav_server_id.trim().is_empty() {
        return json!({"attempted": false, "synced": false});
    }
    json!({"attempted": true, "synced": sync_ok})
}

/// 对齐 `AppState.setPlayerSettings`：缓存收缩 / JS 池 / 保温 / 磁力目录变更的联动决策。
pub fn set_player_settings(prev: &Value, next: &Value) -> Value {
    let shrink_cache = i(next, "streamCacheMb") < i(prev, "streamCacheMb");
    let js_pool_changed = b(next, "jsWorkerPool") != b(prev, "jsWorkerPool");
    let keep_hosts_changed = b(next, "keepSpiderHosts") != b(prev, "keepSpiderHosts");
    let magnet_dir_changed = s(next, "magnetDownloadDir") != s(prev, "magnetDownloadDir");
    json!({
        "settings": next,
        "trimStreamCache": shrink_cache,
        "jsWorkerCount": if js_pool_changed { if b(next, "jsWorkerPool") { 3 } else { 1 } } else { -1 },
        "setKeepHostsWarm": keep_hosts_changed && b(next, "keepSpiderHosts"),
        "setServePoolSize": keep_hosts_changed,
        "setMagnetDownloadDir": magnet_dir_changed,
    })
}

/// 对齐 `AppState.setCustomExternalPlayers`：经 setPlayerSettings 统一落盘。
pub fn set_custom_external_players(prev: &Value, entries: &[Value]) -> Value {
    let mut next = obj(prev);
    next.insert("externalPlayers".to_string(), json!(entries));
    set_player_settings(prev, &Value::Object(next))
}

/// 对齐 `AppState.setPreloadEnabled`：快捷开关不覆盖已有用户网络限制，非默认成员不写 playerSettings。
pub fn set_preload_enabled(
    settings: &Value,
    existing_raw_meta: Option<&str>,
    default_member: bool,
    value: bool,
) -> Value {
    let mut prefetch = obj(settings.get("prefetch").unwrap_or(&Value::Null));
    let enabled = prefetch.get("enabled").and_then(Value::as_bool).unwrap_or(false);
    let mode = prefetch.get("mode").and_then(Value::as_str).unwrap_or("").to_string();
    prefetch.insert("mode".to_string(), json!(if value {
        if enabled && !mode.is_empty() { mode.as_str() } else { "next" }
    } else { "off" }));
    prefetch.insert("enabled".to_string(), json!(value));
    // 已有旧设置时沿用 wifiOnly，首次启用快捷开关默认不限网络。
    if existing_raw_meta.is_none() {
        prefetch.insert("wifiOnly".to_string(), json!(false));
    }
    let mut updated = obj(settings);
    updated.insert("prefetch".to_string(), Value::Object(prefetch));
    json!({
        "settings": Value::Object(updated),
        "updatePlayerSettings": default_member,
        "preloadNext": value,
    })
}

/// 对齐 `AppState.skipFor`：按 resource 取最近一次保存的跳过设置。
pub fn skip_for(skip_segments_store: &Value, resource: &str, episode: &str) -> Value {
    skip_segments::handle(&json!({
        "action": "resolve",
        "store": skip_segments_store,
        "resource": resource,
        "episode": episode,
    }))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "workKeyForVod" => json!({"key": work_key_for_vod(q.get("item").unwrap_or(&Value::Null))}),
        "familyAllowsFavorite" => json!({"allowed": family_allows_favorite(q.get("allowance").unwrap_or(&Value::Null), q.get("item").unwrap_or(&Value::Null))}),
        "refreshFamilyVisibility" => json!({"allowanceRawCache": null}),
        "setDeviceName" => json!({"syncSettings": set_device_name(q.get("syncSettings").unwrap_or(&Value::Null), s(q, "value"))}),
        "setRememberedWindowSize" => match set_remembered_window_size(q.get("size").unwrap_or(&Value::Null)) {
            Ok(v) => json!({"ok": true, "size": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "createViewerMember" => json!({"member": create_viewer_member(q.get("runtime"), q.get("input").unwrap_or(q))}),
        "updateViewerMember" => json!({"ok": update_viewer_member(q.get("runtime"), q.get("record").unwrap_or(&Value::Null))}),
        "switchViewerMember" => match switch_viewer_member(q.get("runtime"), s(q, "id"), i(q, "favoriteCheckGen")) {
            Some(v) => json!({"ok": true, "state": v}),
            None => json!({"ok": false}),
        },
        "importViewerSyncBundle" => import_viewer_sync_bundle(q.get("outcome").unwrap_or(&Value::Null), s(q, "localViewerId")),
        "handleChildWindowSync" => handle_child_window_sync(i(q, "pendingEvents") as usize, &arr(q, "reloadKeys").iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect::<Vec<_>>()),
        "reloadUserDataFromStore" => reload_user_data_from_store(q.get("store").unwrap_or(&Value::Null)),
        "loadFollowBook" => load_follow_book_for(
            s(q, "viewerId"), s(q, "subscriptionId"),
            q.get("raw").and_then(Value::as_str), false),
        "followBookForSession" => load_follow_book_for(
            s(q, "viewerId"), s(q, "subscriptionId"),
            q.get("raw").and_then(Value::as_str), false),
        "persistFollowBook" => match persist_follow_book(b(q, "corrupt"), s(q, "activeProfileId"), q.get("book").unwrap_or(&Value::Null)) {
            Ok(v) => json!({"ok": true, "write": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "loadViewingEventsForViewer" => json!({"events": load_viewing_events_for_viewer(arr(q, "events"), s(q, "viewerId"))}),
        "recordViewingEvents" => record_viewing_events(arr(q, "events"), s(q, "viewerId"), arr(q, "incoming")),
        "applyFollowWatchedChanges" => {
            let mut changes = BTreeMap::new();
            if let Some(obj) = q.get("changes").and_then(Value::as_object) {
                for (k, v) in obj {
                    changes.insert(k.clone(), match v {
                        Value::Bool(true) => Some(true),
                        Value::Bool(false) => Some(false),
                        _ => None,
                    });
                }
            }
            let mut existing = BTreeMap::new();
            if let Some(obj) = q.get("existing").and_then(Value::as_object) {
                for (k, v) in obj {
                    existing.insert(k.clone(), i(v, "durationMs"));
                }
            }
            apply_follow_watched_changes(
                s(q, "workId"), &changes, s(q, "owner"), s(q, "currentViewer"),
                &existing, b(q, "persistedOk"))
        }
        "addSearchKeyword" => json!({"searchHistory": add_search_keyword(
            &arr(q, "searchHistory").iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect::<Vec<_>>(), s(q, "keyword"))}),
        "mergeExternalHistory" => merge_external_history(
            arr(q, "current"), arr(q, "incoming"),
            q.get("tombstones").unwrap_or(&Value::Null), i(q, "keepLimit").max(1) as usize),
        "syncHistoryAfterFlow" => sync_history_after_flow(s(q, "davServerId"), b(q, "syncOk")),
        "setPlayerSettings" => set_player_settings(q.get("previous").unwrap_or(&Value::Null), q.get("settings").unwrap_or(&Value::Null)),
        "setCustomExternalPlayers" => set_custom_external_players(q.get("previous").unwrap_or(&Value::Null), arr(q, "entries")),
        "setPreloadEnabled" => set_preload_enabled(
            q.get("settings").unwrap_or(&Value::Null), q.get("existingRawMeta").and_then(Value::as_str),
            b(q, "defaultMember"), b(q, "value")),
        "setContentFilter" | "setDanmakuSettings" | "setLiveUaPolicy" | "setXunleiEnabled" => {
            let key = match action {
                "setContentFilter" => "contentFilter",
                "setDanmakuSettings" => "danmakuSettings",
                "setLiveUaPolicy" => "liveUaPolicy",
                _ => "xunleiEnabled",
            };
            json!({"key": key, "value": q.get("settings").unwrap_or(q.get("value").unwrap_or(&Value::Null)), "persist": true})
        }
        "skipFor" => skip_for(q.get("store").unwrap_or(&Value::Null), s(q, "resource"), s(q, "episode")),
        _ => json!({"ok": false, "reason": "unknownAction", "action": action}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorite_family_and_work_key_follow_upstream() {
        let allowance = json!({"favorite": {"minRating": 13}});
        let item = json!({"vodId":"v1","sourceKey":"site","name":"片","year":"2024"});
        assert!(family_allows_favorite(&allowance, &item));
        assert_eq!(work_key_for_vod(&json!({"sourceKey":"site","id":"v1"})), "site|v1");
    }

    #[test]
    fn viewer_switch_invalidates_checks_and_device_name_clips() {
        let rt = json!({"available": true, "members": [{"id":"m1"}]});
        let st = switch_viewer_member(Some(&rt), "m1", 3).unwrap();
        assert_eq!(st["favoriteCheckGen"], 4);
        assert_eq!(st["favoriteChecking"], false);
        assert!(switch_viewer_member(Some(&rt), "unknown", 3).is_none());
        let sync = set_device_name(&json!({"deviceName":"旧"}), "  ");
        assert_eq!(s(&sync, "deviceName"), "");
        assert_eq!(s(&set_device_name(&sync, &"a".repeat(50)), "deviceName").chars().count(), 32);
    }

    #[test]
    fn follow_watched_rolls_back_on_member_switch_or_failed_persist() {
        let mut changes = BTreeMap::new();
        changes.insert("w1|ep1".to_string(), Some(true));
        let existing = BTreeMap::new();
        assert_eq!(apply_follow_watched_changes("w1", &changes, "m1", "m2", &existing, true)["rolledBack"], true);
        assert_eq!(apply_follow_watched_changes("w1", &changes, "m1", "m1", &existing, false)["rolledBack"], true);
        let ok = apply_follow_watched_changes("w1", &changes, "m1", "m1", &existing, true);
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["updates"]["w1|ep1"]["watched"], true);
    }

    #[test]
    fn history_merge_respects_tombstones_and_search_history_caps() {
        let cur = vec![json!({"key":"a","updatedAt":10}), json!({"key":"b","updatedAt":20})];
        let inc = vec![json!({"key":"b","updatedAt":30}), json!({"key":"c","updatedAt":40})];
        let merged = merge_external_history(&cur, &inc, &json!({}), 200);
        assert_eq!(merged["accepted"], 2);
        assert_eq!(arr(&merged, "items").len(), 3);
        assert_eq!(arr(&merged, "items").iter().find(|v| s(v, "key") == "b").map(|v| i(v, "updatedAt")), Some(30));
        let tombstoned = merge_external_history(&cur, &inc, &json!({"deletedVersions": {"b": "100|del"}}), 200);
        assert!(arr(&tombstoned, "items").iter().all(|v| s(v, "key") != "b"));
        let mut kw = Vec::new();
        for n in 0..35 {
            kw = add_search_keyword(&kw, &format!("k{n}"));
        }
        assert_eq!(kw.len(), 30);
        assert_eq!(kw[0], "k34");
    }

    #[test]
    fn player_settings_and_preload_do_not_overwrite_existing_wifi_only() {
        let prev = json!({"streamCacheMb": 200, "jsWorkerPool": false, "keepSpiderHosts": false, "magnetDownloadDir": "d1"});
        let next = json!({"streamCacheMb": 100, "jsWorkerPool": true, "keepSpiderHosts": true, "magnetDownloadDir": "d2"});
        let d = set_player_settings(&prev, &next);
        assert_eq!(d["trimStreamCache"], true);
        assert_eq!(d["jsWorkerCount"], 3);
        assert_eq!(d["setMagnetDownloadDir"], true);
        let fresh = set_preload_enabled(&json!({"prefetch": {"enabled": false, "mode": "off"}}), None, true, true);
        assert_eq!(fresh["settings"]["prefetch"]["mode"], "next");
        assert_eq!(fresh["settings"]["prefetch"]["wifiOnly"], false);
        assert_eq!(fresh["updatePlayerSettings"], true);
        let existing = set_preload_enabled(&json!({"prefetch": {"enabled": true, "mode": "next", "wifiOnly": true}}), Some("{}"), false, false);
        assert_eq!(existing["settings"]["prefetch"]["wifiOnly"], true);
        assert_eq!(existing["updatePlayerSettings"], false);
    }
}
