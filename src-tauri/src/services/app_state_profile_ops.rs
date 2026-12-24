//! 上游 `state/app_state.dart` 档案 / 订阅 / 直播 / 站点 / 导入操作（v3.27）。
//!
//! 覆盖审计清单中 AppState 的档案与配置编辑方法，全部以纯决策函数实现：
//! 传入当前快照 + 输入，返回应写入的状态与布尔/计数结果，便于桌面端复用与单测。

use std::collections::{BTreeMap, HashSet};

use serde_json::{json, Value};

use super::app_state_aggregation as agg;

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

/// 上游 `parseJsonLenient`：容忍尾逗号与 BOM，拒绝非对象根。
fn parse_lenient(raw: &str) -> Option<Value> {
    let trimmed = raw.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return None;
    }
    serde_json::from_str(trimmed).ok().or_else(|| {
        let compact = trimmed
            .replace(",\n", "\n")
            .replace(",\r\n", "\r\n")
            .replace(",}", "}")
            .replace(",]", "]");
        serde_json::from_str(&compact).ok()
    })
}

fn pretty_json(v: &Value) -> Option<String> {
    serde_json::to_string_pretty(v).ok()
}

fn profile_by_id<'a>(profiles: &'a [Value], id: &str) -> Option<&'a Value> {
    if id.is_empty() {
        return None;
    }
    profiles.iter().find(|p| s(p, "id") == id)
}

fn is_http_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn normalize_profile_url_key(url: &str) -> String {
    url.trim().trim_end_matches('/').to_lowercase()
}

fn is_live_only(profile: &Value) -> bool {
    b(profile, "liveOnly") || (i(profile, "siteCount") == 0 && i(profile, "liveCount") > 0)
}

fn raw_site_index(sites: &[Value], key: &str) -> i64 {
    for (idx, item) in sites.iter().enumerate() {
        if s(item, "key") == key {
            return idx as i64;
        }
    }
    -1
}

fn raw_live_index(lives: &[Value], key: &str) -> i64 {
    for (idx, item) in lives.iter().enumerate() {
        if agg::raw_live_key_of(item, idx) == key {
            return idx as i64;
        }
    }
    -1
}

fn lives_field(root: &serde_json::Map<String, Value>) -> String {
    if root.get("lives").map(|v| v.is_array()).unwrap_or(false) {
        "lives".to_string()
    } else if root.get("live").map(|v| v.is_array()).unwrap_or(false) {
        "live".to_string()
    } else {
        "lives".to_string()
    }
}

fn without_deleted_sites(sites: &[Value], tombstones: &HashSet<String>) -> Vec<Value> {
    sites.iter().filter(|v| !tombstones.contains(s(v, "key"))).cloned().collect()
}

fn pick_active_profile(profiles: &[Value], wanted: &str) -> Option<String> {
    if let Some(p) = profile_by_id(profiles, wanted) {
        if !is_live_only(p) {
            return Some(s(p, "id").to_string());
        }
    }
    profiles
        .iter()
        .find(|p| !is_live_only(p))
        .map(|p| s(p, "id").to_string())
}

/// 对齐 `AppState.addLivesToProfile`：把本地线路并入指定档案的 `lives`/`live` 原始 JSON。
pub fn add_lives_to_profile(
    profile: &Value,
    entries: &[Value],
    jar_ready: bool,
) -> Result<Value, &'static str> {
    if entries.is_empty() {
        return Err("emptyEntries");
    }
    let mut root = obj(profile.get("rawJson").and_then(Value::as_str).map(parse_lenient).unwrap_or(None).as_ref().unwrap_or(&Value::Null));
    if root.is_empty() {
        return Err("invalidRawJson");
    }
    let field = lives_field(&root);
    let mut lives = match root.get(&field) {
        Some(Value::Array(a)) => a.clone(),
        Some(Value::Null) | None => Vec::new(),
        _ => return Err("invalidLivesField"),
    };
    let mut keys = HashSet::new();
    for entry in entries {
        let target = {
            let url = s(entry, "url");
            if !url.trim().is_empty() { url } else { s(entry, "api") }
        };
        if target.trim().is_empty() {
            continue;
        }
        let key = agg::raw_live_key_of(entry, 0);
        keys.insert(key.clone());
        let idx = raw_live_index(&lives, &key);
        if idx >= 0 {
            let mut merged = obj(&lives[idx as usize]);
            for (k, v) in obj(entry) {
                merged.insert(k, v);
            }
            lives[idx as usize] = Value::Object(merged);
        } else {
            lives.push(entry.clone());
        }
    }
    if keys.is_empty() {
        return Err("noValidKeys");
    }
    root.insert(field, Value::Array(lives));
    let raw_json = pretty_json(&Value::Object(root)).ok_or("encodeFailed")?;
    Ok(json!({
        "rawJson": raw_json,
        "keys": keys.into_iter().collect::<Vec<_>>(),
        "jarReady": jar_ready,
    }))
}

/// 对齐 `AppState.addSitesToProfile`：按站点 key 合并写入订阅原文，保留墓碑并更新 addedSiteKeys。
pub fn add_sites_to_profile(
    profile: &Value,
    entries: &[Value],
    jar_ready: bool,
) -> Result<Value, &'static str> {
    if entries.is_empty() {
        return Err("emptyEntries");
    }
    let mut root = obj(profile.get("rawJson").and_then(Value::as_str).map(parse_lenient).unwrap_or(None).as_ref().unwrap_or(&Value::Null));
    if root.is_empty() {
        return Err("invalidRawJson");
    }
    let mut sites = match root.get("sites") {
        Some(Value::Array(a)) => a.clone(),
        Some(Value::Null) | None => Vec::new(),
        _ => return Err("invalidSitesField"),
    };
    let mut keys = HashSet::new();
    for entry in entries {
        let key = s(entry, "key").trim().to_string();
        if key.is_empty() {
            continue;
        }
        keys.insert(key.clone());
        let idx = raw_site_index(&sites, &key);
        if idx >= 0 {
            let mut merged = obj(&sites[idx as usize]);
            for (k, v) in obj(entry) {
                merged.insert(k, v);
            }
            sites[idx as usize] = Value::Object(merged);
        } else {
            sites.push(entry.clone());
        }
    }
    if keys.is_empty() {
        return Err("noValidKeys");
    }
    root.insert("sites".to_string(), Value::Array(sites));
    let raw_json = pretty_json(&Value::Object(root)).ok_or("encodeFailed")?;
    let tombstone_set: HashSet<String> = arr(profile, "deletedSiteKeys")
        .iter()
        .filter_map(|v| v.as_str().map(|x| x.to_string()))
        .collect();
    let tombstones: Vec<String> = tombstone_set.difference(&keys).cloned().collect();
    let mut added: HashSet<String> = arr(profile, "addedSiteKeys")
        .iter()
        .filter_map(|v| v.as_str().map(|x| x.to_string()))
        .collect();
    added.extend(keys.iter().cloned());
    let _ = without_deleted_sites(&[], &tombstone_set);
    Ok(json!({
        "rawJson": raw_json,
        "deletedSiteKeys": tombstones,
        "addedSiteKeys": added.into_iter().collect::<Vec<_>>(),
        "keys": keys.into_iter().collect::<Vec<_>>(),
        "jarReady": jar_ready,
    }))
}

/// 对齐 `AppState.addLocalSites`：无活动档案时返回 false。
pub fn add_local_sites(profiles: &[Value], active_profile_id: &str, entries: &[Value], jar_ready: bool) -> Value {
    let Some(profile) = profile_by_id(profiles, active_profile_id) else {
        return json!({"ok": false, "reason": "noActiveProfile"});
    };
    match add_sites_to_profile(profile, entries, jar_ready) {
        Ok(v) => json!({"ok": true, "profileId": active_profile_id, "patch": v}),
        Err(reason) => json!({"ok": false, "reason": reason}),
    }
}

/// 对齐 `AppState.addLocalLive` / `AppState.upsertLocalLive`。
pub fn upsert_local_live(local_lives: &[Value], bean: &Value, activate: bool, match_name: bool) -> Value {
    let new_key = agg::live_key_of(bean);
    let next: Vec<Value> = local_lives
        .iter()
        .filter(|e| {
            let key_differs = agg::live_key_of(e) != new_key;
            if match_name {
                key_differs && s(e, "name") != s(bean, "name")
            } else {
                key_differs
            }
        })
        .cloned()
        .chain(std::iter::once(bean.clone()))
        .collect();
    json!({
        "localLives": next,
        "activeLiveKey": if activate { new_key } else { String::new() },
        "activate": activate,
    })
}

/// 对齐 `AppState.addLocalMediaDir` / `removeLocalMediaDir`。
pub fn local_media_dirs(dirs: &[String], dir: &str, add: bool) -> Vec<String> {
    let trimmed = dir.trim();
    if trimmed.is_empty() {
        return dirs.to_vec();
    }
    let mut out: Vec<String> = dirs.iter().filter(|d| d.as_str() != trimmed).cloned().collect();
    if add {
        out.push(trimmed.to_string());
    }
    out
}

/// 对齐 `AppState.mergeAddedLives`：刷新订阅时把新地址中丢失的本地线路按 addedKeys 回填。
pub fn merge_added_lives(raw_json: &str, existing: Option<&Value>, added_keys: &[String]) -> String {
    let Some(existing) = existing else { return raw_json.to_string() };
    if added_keys.is_empty() {
        return raw_json.to_string();
    }
    let (Some(new_root), Some(old_root)) = (parse_lenient(raw_json), parse_lenient(s(existing, "rawJson"))) else {
        return raw_json.to_string();
    };
    let Some(new_map) = new_root.as_object() else { return raw_json.to_string() };
    let Some(old_map) = old_root.as_object() else { return raw_json.to_string() };
    let field = lives_field(new_map);
    let mut lives = match new_map.get(&field) {
        Some(Value::Array(a)) => a.clone(),
        Some(Value::Null) | None => Vec::new(),
        _ => return raw_json.to_string(),
    };
    let old_lives = old_map.get("lives").or_else(|| old_map.get("live")).and_then(Value::as_array);
    let Some(old_lives) = old_lives else { return raw_json.to_string() };
    let added: HashSet<&str> = added_keys.iter().map(|k| k.as_str()).collect();
    let mut local_by_key: BTreeMap<String, Value> = BTreeMap::new();
    for (idx, item) in old_lives.iter().enumerate() {
        let key = agg::raw_live_key_of(item, idx);
        if key == "|" || !added.contains(key.as_str()) {
            continue;
        }
        local_by_key.insert(key, item.clone());
    }
    if local_by_key.is_empty() {
        return raw_json.to_string();
    }
    let mut changed = false;
    for (key, value) in local_by_key {
        let idx = raw_live_index(&lives, &key);
        if idx >= 0 {
            if lives[idx as usize] != value {
                lives[idx as usize] = value;
                changed = true;
            }
        } else {
            lives.push(value);
            changed = true;
        }
    }
    if !changed {
        return raw_json.to_string();
    }
    let mut root = new_map.clone();
    root.insert(field, Value::Array(lives));
    pretty_json(&Value::Object(root)).unwrap_or_else(|| raw_json.to_string())
}

/// 对齐 `AppState.updateLiveSource`：订阅直播保留原始 url/api 字段，删除空 epg/timeZone/ua。
pub fn update_live_source(
    index: usize,
    bean: &Value,
    subscription_live_count: usize,
    local_lives: &[Value],
    raw_profile: Option<&Value>,
    active_live_key: &str,
) -> Value {
    let subscription = index < subscription_live_count;
    let bean_key = agg::live_key_of(bean);
    if !subscription {
        let Some(local_index) = index.checked_sub(subscription_live_count) else {
            return json!({"ok": false, "reason": "outOfRange"});
        };
        if local_index >= local_lives.len() {
            return json!({"ok": false, "reason": "outOfRange"});
        }
        let old_key = agg::live_key_of(&local_lives[local_index]);
        let mut next = local_lives.to_vec();
        next[local_index] = bean.clone();
        return json!({
            "ok": true,
            "localLives": next,
            "activeLiveKey": if active_live_key == old_key { bean_key } else { active_live_key.to_string() },
        });
    }
    let Some(profile) = raw_profile else { return json!({"ok": false, "reason": "noProfile"}) };
    let Some(root) = parse_lenient(s(profile, "rawJson")) else {
        return json!({"ok": false, "reason": "invalidRawJson"});
    };
    let Some(root) = root.as_object() else { return json!({"ok": false, "reason": "invalidRawJson"}) };
    let field = lives_field(root);
    let Some(lives) = root.get(&field).and_then(Value::as_array) else {
        return json!({"ok": false, "reason": "noLives"});
    };
    let old_key = s(profile, "oldLiveKey");
    let idx = raw_live_index(lives, old_key);
    if idx < 0 {
        return json!({"ok": false, "reason": "rawLiveNotFound"});
    }
    let mut entry = obj(&lives[idx as usize]);
    entry.insert("name".to_string(), json!(s(bean, "name")));
    let raw_type = s(bean, "type").trim();
    let parsed_type = raw_type.parse::<i64>().unwrap_or(0);
    entry.insert("type".to_string(), if parsed_type != 0 { json!(parsed_type) } else if raw_type.is_empty() { json!(0) } else { json!(raw_type) });
    let url_is_empty = entry.get("url").and_then(Value::as_str).unwrap_or("").trim().is_empty();
    if !url_is_empty || !entry.contains_key("api") {
        entry.insert("url".to_string(), json!(s(bean, "url")));
    } else {
        entry.insert("api".to_string(), json!(s(bean, "url")));
    }
    for key in ["epg", "timeZone", "ua"] {
        let v = s(bean, key).trim().to_string();
        if v.is_empty() {
            entry.remove(key);
        } else {
            entry.insert(key.to_string(), json!(v));
        }
    }
    let mut next_lives = lives.clone();
    next_lives[idx as usize] = Value::Object(entry);
    let mut next_root = root.clone();
    next_root.insert(field, Value::Array(next_lives));
    let Some(raw_json) = pretty_json(&Value::Object(next_root)) else {
        return json!({"ok": false, "reason": "encodeFailed"});
    };
    let was_added = arr(profile, "addedLiveKeys").iter().any(|v| v.as_str() == Some(old_key));
    json!({
        "ok": true,
        "rawJson": raw_json,
        "markRestored": [bean_key.clone()],
        "removeAdded": [old_key],
        "markAdded": if was_added { vec![bean_key.clone()] } else { vec![] },
        "activeLiveKey": if active_live_key == old_key { bean_key } else { active_live_key.to_string() },
    })
}

/// 对齐 `AppState.removeLiveSource`：本地线路直接删除，订阅线路按墓碑删除。
pub fn remove_live_source(
    index: usize,
    subscription_live_count: usize,
    local_lives: &[Value],
    raw_profile: Option<&Value>,
    active_live_key: &str,
) -> Value {
    let subscription = index < subscription_live_count;
    if !subscription {
        let Some(local_index) = index.checked_sub(subscription_live_count) else {
            return json!({"ok": false, "reason": "outOfRange"});
        };
        if local_index >= local_lives.len() {
            return json!({"ok": false, "reason": "outOfRange"});
        }
        let removed_key = agg::live_key_of(&local_lives[local_index]);
        let next: Vec<Value> = local_lives.iter().enumerate().filter(|(i, _)| *i != local_index).map(|(_, v)| v.clone()).collect();
        let fallback = next.first().map(agg::live_key_of).unwrap_or_default();
        return json!({
            "ok": true,
            "localLives": next,
            "activeLiveKey": if active_live_key == removed_key { fallback } else { active_live_key.to_string() },
        });
    }
    let Some(profile) = raw_profile else { return json!({"ok": false, "reason": "noProfile"}) };
    let Some(root) = parse_lenient(s(profile, "rawJson")) else {
        return json!({"ok": false, "reason": "invalidRawJson"});
    };
    let Some(root) = root.as_object() else { return json!({"ok": false, "reason": "invalidRawJson"}) };
    let field = lives_field(root);
    let Some(lives) = root.get(&field).and_then(Value::as_array) else {
        return json!({"ok": false, "reason": "noLives"});
    };
    let key = s(profile, "removedLiveKey");
    if raw_live_index(lives, key) < 0 {
        return json!({"ok": false, "reason": "tombstoneOnly"});
    }
    let mut next_lives: Vec<Value> = lives.iter().enumerate().filter(|(i, v)| agg::raw_live_key_of(v, *i) != key).map(|(_, v)| v.clone()).collect();
    let mut next_root = root.clone();
    next_root.insert(field, Value::Array(next_lives.clone()));
    let Some(raw_json) = pretty_json(&Value::Object(next_root)) else {
        return json!({"ok": false, "reason": "encodeFailed"});
    };
    next_lives.extend(arr(profile, "localLives").iter().cloned());
    json!({
        "ok": true,
        "rawJson": raw_json,
        "markDeleted": [key],
        "activeLiveKey": if active_live_key == key { next_lives.first().map(agg::live_key_of).unwrap_or_default() } else { active_live_key.to_string() },
    })
}

/// 对齐 `AppState.setSiteSearchable`：写入 `searchable: 1/0`，不存在 key 时返回 false。
pub fn set_site_searchable(profile: &Value, key: &str, searchable: bool) -> Result<String, &'static str> {
    if key.trim().is_empty() {
        return Err("emptyKey");
    }
    let mut root = obj(profile.get("rawJson").and_then(Value::as_str).map(parse_lenient).unwrap_or(None).as_ref().unwrap_or(&Value::Null));
    if root.is_empty() {
        return Err("invalidRawJson");
    }
    let mut sites = match root.get("sites") {
        Some(Value::Array(a)) => a.clone(),
        _ => return Err("noSites"),
    };
    let idx = raw_site_index(&sites, key);
    if idx < 0 {
        return Err("siteNotFound");
    }
    let mut entry = obj(&sites[idx as usize]);
    entry.insert("searchable".to_string(), json!(if searchable { 1 } else { 0 }));
    sites[idx as usize] = Value::Object(entry);
    root.insert("sites".to_string(), Value::Array(sites));
    pretty_json(&Value::Object(root)).ok_or("encodeFailed")
}

/// 对齐 `AppState.moveSitesToProfile`：先写目标成功，再删当前源；否则返回 0 不丢站点。
pub fn move_sites_to_profile(
    source_profile: &Value,
    target_profile: &Value,
    keys: &[String],
    jar_ready: bool,
) -> Value {
    let targets: HashSet<String> = keys.iter().map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect();
    if targets.is_empty() || s(source_profile, "id") == s(target_profile, "id") {
        return json!({"moved": 0, "reason": "invalidTarget"});
    }
    let Some(root) = source_profile.get("rawJson").and_then(Value::as_str).map(parse_lenient) else {
        return json!({"moved": 0, "reason": "invalidRawJson"});
    };
    let Some(sites) = root.as_ref().and_then(|r| r.get("sites")).and_then(Value::as_array) else {
        return json!({"moved": 0, "reason": "noSites"});
    };
    let entries: Vec<Value> = sites.iter().filter(|v| targets.contains(s(v, "key"))).cloned().collect();
    if entries.is_empty() {
        return json!({"moved": 0, "reason": "noMatchingSites"});
    }
    match add_sites_to_profile(target_profile, &entries, jar_ready) {
        Ok(patch) => json!({"moved": entries.len(), "targetPatch": patch, "removeKeys": entries.iter().map(|e| s(e, "key")).collect::<Vec<_>>()}),
        Err(reason) => json!({"moved": 0, "reason": reason}),
    }
}

/// 对齐 `AppState.importFromJson` / `importFromLocalText` / `importFromUrl` 的入口校验。
pub fn import_text_decision(text: &str, name: Option<&str>, empty_hint: &str) -> Result<Value, &'static str> {
    if text.trim().is_empty() {
        let _ = empty_hint;
        return Err("emptyText");
    }
    let custom = name.map(|n| !n.trim().is_empty()).unwrap_or(false);
    Ok(json!({
        "text": text,
        "url": "",
        "name": if custom { name.unwrap().trim() } else { "本地配置" },
        "nameIsCustom": custom,
    }))
}

/// 对齐 `AppState.refreshProfile`：无 http(s) 地址、非 TVBox 配置一律拒绝且不写 profiles。
pub fn refresh_profile_decision(
    profile: &Value,
    override_url: Option<&str>,
    activate: bool,
    clear_local_edits: bool,
    payload: Option<&Value>,
) -> Result<Value, &'static str> {
    let url: String = override_url.map(|u| u.trim().to_string()).filter(|u| !u.is_empty()).unwrap_or_else(|| s(profile, "url").trim().to_string());
    if !is_http_url(&url) {
        return Err("noRefreshableUrl");
    }
    let Some(payload) = payload else { return Ok(json!({"needsFetch": true, "url": url, "activate": activate, "clearLocalEdits": clear_local_edits})) };
    let body = s(payload, "body");
    let is_cat_md5 = agg::cat_js_md5_target(&url).is_some();
    let looks_live = body.contains("\"lives\"") || body.contains("\"live\"");
    if !is_cat_md5 && !body.contains('{') && !body.contains('[') {
        return Err("notTvBoxConfig");
    }
    Ok(json!({
        "needsFetch": false,
        "url": url,
        "baseUrl": s(payload, "baseUrl"),
        "body": if !is_cat_md5 && looks_live && !body.contains('{') {
            json!({"lives": [{"name": s(profile, "name"), "api": url, "type": 0}]}).to_string()
        } else { body.to_string() },
        "name": s(profile, "name"),
        "replaceProfileId": s(profile, "id"),
        "activate": activate,
        "requireContent": true,
        "clearLocalEdits": clear_local_edits,
        "catJsMd5": is_cat_md5,
    }))
}

/// 对齐 `AppState.restoreProfileSnapshot`：原订阅不存在则拒绝回滚。
pub fn restore_profile_snapshot(profile: Option<&Value>, snapshot: &Value) -> Result<Value, &'static str> {
    let Some(profile) = profile else { return Err("profileMissing") };
    let url = s(snapshot, "url").trim().to_string();
    let base_url = s(snapshot, "baseUrl").trim().to_string();
    Ok(json!({
        "text": s(snapshot, "rawJson"),
        "url": if url.is_empty() { s(profile, "url") } else { &url },
        "baseUrl": if base_url.is_empty() { s(profile, "baseUrl") } else { &base_url },
        "name": s(profile, "name"),
        "replaceProfileId": s(profile, "id"),
    }))
}

/// 对齐 `AppState.updateProfile`：名称变更 + 地址校验 + URL 去重 + 纯直播回落。
pub fn update_profile(
    profiles: &[Value],
    id: &str,
    name: Option<&str>,
    url: Option<&str>,
    activate: bool,
) -> Result<Value, &'static str> {
    let Some(profile) = profile_by_id(profiles, id) else { return Err("profileMissing") };
    let next_name = name.unwrap_or("").trim().to_string();
    let rename = !next_name.is_empty() && next_name != s(profile, "name");
    let next_url = url.unwrap_or("").trim().to_string();
    if next_url.is_empty() || next_url == s(profile, "url").trim() {
        return Ok(json!({"rename": rename, "newName": next_name, "refresh": Value::Null}));
    }
    if !is_http_url(&next_url) {
        return Err("invalidUrlScheme");
    }
    if b(profile, "isDepotChild") {
        return Err("depotChildUrlImmutable");
    }
    let key = normalize_profile_url_key(&next_url);
    for other in profiles {
        if s(other, "id") == id {
            continue;
        }
        let other_url = s(other, "url").trim();
        if !other_url.is_empty() && normalize_profile_url_key(other_url) == key {
            return Err("duplicateUrl");
        }
    }
    Ok(json!({
        "rename": rename,
        "newName": next_name,
        "refresh": {
            "id": id,
            "activate": activate,
            "overrideUrl": next_url,
            "clearLocalEdits": true,
        },
        "wasActiveVod": profiles.iter().any(|p| s(p, "id") == id),
    }))
}

/// 对齐 `AppState.renameProfile`：空名不写，未变不写。
pub fn rename_profile(profiles: &[Value], id: &str, name: &str, now_ms: i64) -> Option<Vec<Value>> {
    let next = name.trim();
    if next.is_empty() {
        return None;
    }
    let mut changed = false;
    let out: Vec<Value> = profiles
        .iter()
        .map(|p| {
            if s(p, "id") != id || s(p, "name") == next {
                return p.clone();
            }
            changed = true;
            let mut q = obj(p);
            q.insert("name".to_string(), json!(next));
            q.insert("nameUpdatedAt".to_string(), json!(now_ms));
            Value::Object(q)
        })
        .collect();
    if changed { Some(out) } else { None }
}

/// 对齐 `AppState.removeProfile` / `AppState.removeDepot` 的活动档案重选。
pub fn remove_profiles(
    profiles: &[Value],
    removed_ids: &[String],
    active_profile_id: &str,
    active_live_profile_id: &str,
) -> Value {
    let remove: HashSet<&str> = removed_ids.iter().map(|x| x.as_str()).collect();
    let next: Vec<Value> = profiles.iter().filter(|p| !remove.contains(s(p, "id"))).cloned().collect();
    let was_active = remove.contains(active_profile_id);
    let was_live = remove.contains(active_live_profile_id);
    let next_active = if was_active { pick_active_profile(&next, "") } else { Some(active_profile_id.to_string()) };
    let next_live = if was_live {
        next.iter().find(|p| !s(p, "url").is_empty() && is_live_only(p)).map(|p| s(p, "id").to_string())
    } else {
        Some(active_live_profile_id.to_string())
    };
    json!({"profiles": next, "activeProfileId": next_active, "activeLiveProfileId": next_live, "purgeUnusedJars": was_active || was_live})
}

/// 对齐 `AppState.refreshDepot`：本地多仓无地址 / 集合为空拒绝刷新。
pub fn refresh_depot_decision(depots: &[Value], depot_id: &str, active_profile: Option<&Value>, entries: Option<&Vec<Value>>) -> Result<Value, &'static str> {
    let Some(group) = depots.iter().find(|g| s(g, "id") == depot_id) else { return Err("depotMissing") };
    let url = s(group, "url");
    if url.trim().is_empty() {
        return Err("localDepotNoUrl");
    }
    let Some(entries) = entries else { return Ok(json!({"needsFetch": true, "url": url, "name": s(group, "name")})) };
    if entries.is_empty() {
        return Err("emptyCollection");
    }
    let prefer_active = active_profile.map(|p| s(p, "depotId") == depot_id).unwrap_or(false);
    Ok(json!({
        "entries": entries,
        "url": url,
        "name": s(group, "name"),
        "activate": prefer_active,
        "preferredChildUrl": if prefer_active { active_profile.map(|p| s(p, "url")).unwrap_or("") } else { "" },
        "existingDepotId": depot_id,
    }))
}

/// 对齐 `AppState.importKazumiRules` / `removeKazumiRule`：仅合法规则并入，按 key 去重。
pub fn kazumi_rules_after_import(existing: &[Value], incoming: &[Value]) -> Value {
    let mut map: BTreeMap<String, Value> = BTreeMap::new();
    for rule in existing {
        map.insert(s(rule, "key").to_string(), rule.clone());
    }
    let before = map.len();
    for rule in incoming {
        if b(rule, "valid") {
            map.insert(s(rule, "key").to_string(), rule.clone());
        }
    }
    let list: Vec<Value> = map.into_values().collect();
    json!({"rules": list, "added": list.len() as i64 - before as i64})
}

pub fn kazumi_rules_after_remove(existing: &[Value], key: &str) -> Vec<Value> {
    existing.iter().filter(|r| s(r, "key") != key).cloned().collect()
}

/// 对齐 `AppState.removeFavorite`：按 key 过滤收藏。
pub fn remove_favorite(favorites: &[Value], key: &str) -> Vec<Value> {
    favorites.iter().filter(|f| s(f, "key") != key).cloned().collect()
}

/// 对齐 `AppState.clearProfileHistory`：清空档案历史。
pub fn clear_profile_history(history: &[Value]) -> Vec<Value> {
    let _ = history;
    Vec::new()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "addLivesToProfile" => match add_lives_to_profile(q.get("profile").unwrap_or(&Value::Null), arr(q, "entries"), b(q, "jarReady")) {
            Ok(v) => json!({"ok": true, "result": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "addSitesToProfile" => match add_sites_to_profile(q.get("profile").unwrap_or(&Value::Null), arr(q, "entries"), b(q, "jarReady")) {
            Ok(v) => json!({"ok": true, "result": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "addLocalSites" => add_local_sites(arr(q, "profiles"), s(q, "activeProfileId"), arr(q, "entries"), b(q, "jarReady")),
        "upsertLocalLive" => upsert_local_live(arr(q, "localLives"), q.get("bean").unwrap_or(&Value::Null), b(q, "activate"), b(q, "matchName")),
        "addLocalLive" => upsert_local_live(arr(q, "localLives"), q.get("bean").unwrap_or(&Value::Null), b(q, "activate"), false),
        "localMediaDir" => json!({"dirs": local_media_dirs(
            &arr(q, "dirs").iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect::<Vec<_>>(),
            s(q, "dir"), b(q, "add"))}),
        "mergeAddedLives" => json!({"rawJson": merge_added_lives(
            s(q, "rawJson"), q.get("existing"),
            &arr(q, "addedKeys").iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect::<Vec<_>>())}),
        "updateLiveSource" => update_live_source(
            i(q, "index") as usize, q.get("bean").unwrap_or(&Value::Null), i(q, "subscriptionLiveCount") as usize,
            arr(q, "localLives"), q.get("profile"), s(q, "activeLiveKey")),
        "removeLiveSource" => remove_live_source(
            i(q, "index") as usize, i(q, "subscriptionLiveCount") as usize,
            arr(q, "localLives"), q.get("profile"), s(q, "activeLiveKey")),
        "setSiteSearchable" => match set_site_searchable(q.get("profile").unwrap_or(&Value::Null), s(q, "key"), b(q, "searchable")) {
            Ok(raw_json) => json!({"ok": true, "rawJson": raw_json}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "moveSitesToProfile" => move_sites_to_profile(
            q.get("sourceProfile").unwrap_or(&Value::Null), q.get("targetProfile").unwrap_or(&Value::Null),
            &arr(q, "keys").iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect::<Vec<_>>(),
            b(q, "jarReady")),
        "importFromJson" => match import_text_decision(s(q, "text"), q.get("name").and_then(Value::as_str), "请粘贴配置 JSON") {
            Ok(v) => json!({"ok": true, "result": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "importFromLocalText" => match import_text_decision(s(q, "text"), q.get("name").and_then(Value::as_str), "本地配置文件为空") {
            Ok(v) => json!({"ok": true, "result": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "importFromUrl" => match import_text_decision(s(q, "body"), q.get("name").and_then(Value::as_str), "订阅内容为空") {
            Ok(mut v) => {
                if let Some(o) = v.as_object_mut() {
                    o.insert("url".to_string(), json!(s(q, "url")));
                    o.insert("baseUrl".to_string(), json!(s(q, "baseUrl")));
                }
                json!({"ok": true, "result": v})
            }
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "previewImportFromUrl" => match agg::preview_import_text(s(q, "body"), q.get("name").and_then(Value::as_str)) {
            Ok(v) => json!({"ok": true, "preview": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "refreshProfile" => match refresh_profile_decision(
            q.get("profile").unwrap_or(&Value::Null), q.get("overrideUrl").and_then(Value::as_str),
            b(q, "activate"), b(q, "clearLocalEdits"), q.get("payload")) {
            Ok(v) => json!({"ok": true, "decision": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "restoreProfileSnapshot" => match restore_profile_snapshot(q.get("profile"), q.get("snapshot").unwrap_or(&Value::Null)) {
            Ok(v) => json!({"ok": true, "decision": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "updateProfile" => match update_profile(
            arr(q, "profiles"), s(q, "id"), q.get("name").and_then(Value::as_str),
            q.get("url").and_then(Value::as_str), b(q, "activate")) {
            Ok(v) => json!({"ok": true, "decision": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "renameProfile" => json!({"profiles": rename_profile(arr(q, "profiles"), s(q, "id"), s(q, "name"), i(q, "nowMs"))}),
        "removeProfile" | "removeDepot" => remove_profiles(
            arr(q, "profiles"), &arr(q, "ids").iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect::<Vec<_>>(),
            s(q, "activeProfileId"), s(q, "activeLiveProfileId")),
        "refreshDepot" => match refresh_depot_decision(
            arr(q, "depots"), s(q, "depotId"), q.get("activeProfile"), q.get("entries").and_then(Value::as_array)) {
            Ok(v) => json!({"ok": true, "decision": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "importKazumiRules" => kazumi_rules_after_import(arr(q, "existing"), arr(q, "incoming")),
        "removeKazumiRule" => json!({"rules": kazumi_rules_after_remove(arr(q, "existing"), s(q, "key"))}),
        "removeFavorite" => json!({"favorites": remove_favorite(arr(q, "favorites"), s(q, "key"))}),
        "clearProfileHistory" => json!({"history": clear_profile_history(arr(q, "history"))}),
        _ => json!({"ok": false, "reason": "unknownAction", "action": action}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_sites_and_lives_merge_without_duplicates() {
        let profile = json!({"rawJson": r#"{"sites":[{"key":"a","name":"A"}],"lives":[{"name":"L1","api":"http://x"}]}"#});
        let added = add_sites_to_profile(&profile, &[json!({"key":"a","name":"A2"}), json!({"key":"b","name":"B"})], true).unwrap();
        let root = parse_lenient(s(&added, "rawJson")).unwrap();
        assert_eq!(arr(&root, "sites").len(), 2);
        assert_eq!(s(&arr(&root, "sites")[0], "name"), "A2");
        let lives = add_lives_to_profile(&profile, &[json!({"name":"L1","url":"http://x"}), json!({"name":"L2","url":"http://y"})], true).unwrap();
        let lroot = parse_lenient(s(&lives, "rawJson")).unwrap();
        assert_eq!(arr(&lroot, "lives").len(), 2);
    }

    #[test]
    fn merge_added_lives_restores_missing_local_lines() {
        let existing = json!({"rawJson": r#"{"lives":[{"name":"本地","url":"http://local"}]}"#});
        let merged = merge_added_lives(r#"{"lives":[{"name":"订阅","url":"http://sub"}]}"#, Some(&existing), &["本地|http://local".to_string()]);
        let root = parse_lenient(&merged).unwrap();
        assert_eq!(arr(&root, "lives").len(), 2);
        assert_eq!(merge_added_lives(r#"{"lives":[]}"#, None, &["x".to_string()]), r#"{"lives":[]}"#);
    }

    #[test]
    fn update_live_source_preserves_api_field_and_clears_empty_ua() {
        let profile = json!({
            "rawJson": r#"{"lives":[{"name":"旧","api":"http://a","epg":"e","ua":"U"}]}"#,
            "oldLiveKey": "旧|http://a",
            "addedLiveKeys": ["旧|http://a"],
        });
        let out = update_live_source(0, &json!({"name":"新","url":"http://b","type":"0","epg":"","ua":"","timeZone":""}), 1, &[], Some(&profile), "旧|http://a");
        assert_eq!(out["ok"], true);
        let root = parse_lenient(s(&out, "rawJson")).unwrap();
        let entry = &arr(&root, "lives")[0];
        assert_eq!(s(entry, "api"), "http://b");
        assert!(entry.get("url").is_none());
        assert!(entry.get("epg").is_none());
        assert!(entry.get("ua").is_none());
        assert_eq!(out["activeLiveKey"], "新|http://b");
        assert_eq!(arr(&out, "markAdded")[0], "新|http://b");
    }

    #[test]
    fn profile_guards_reject_invalid_updates_and_keep_active() {
        let profiles = vec![
            json!({"id":"p1","name":"一","url":"https://a.test/sub","siteCount":2}),
            json!({"id":"p2","name":"二","url":"https://b.test/sub","siteCount":1}),
        ];
        assert_eq!(update_profile(&profiles, "p1", None, Some("ftp://bad"), true), Err("invalidUrlScheme"));
        assert_eq!(update_profile(&profiles, "p1", None, Some("https://B.test/sub/"), true), Err("duplicateUrl"));
        assert_eq!(update_profile(&profiles, "p1", Some("新一"), Some("https://c.test/sub"), true).unwrap()["rename"], true);
        let removed = remove_profiles(&profiles, &["p1".to_string()], "p1", "");
        assert_eq!(removed["activeProfileId"], "p2");
        assert_eq!(removed["purgeUnusedJars"], true);
    }

    #[test]
    fn move_and_kazumi_and_searchable_rules() {
        let src = json!({"id":"p1","rawJson":r#"{"sites":[{"key":"a"},{"key":"b"}]}"#});
        let dst = json!({"id":"p2","rawJson":r#"{"sites":[]}"#});
        let moved = move_sites_to_profile(&src, &dst, &["a".to_string(), " ".to_string()], true);
        assert_eq!(moved["moved"], 1);
        assert_eq!(moved["removeKeys"][0], "a");
        assert_eq!(set_site_searchable(&src, "missing", true), Err("siteNotFound"));
        let patched = set_site_searchable(&src, "a", false).unwrap();
        assert_eq!(arr(&parse_lenient(&patched).unwrap(), "sites")[0]["searchable"], 0);
        let rules = kazumi_rules_after_import(&[json!({"key":"k","valid":true})], &[json!({"key":"k","valid":true}), json!({"key":"bad","valid":false})]);
        assert_eq!(rules["added"], 0);
        assert_eq!(kazumi_rules_after_remove(arr(&rules, "rules"), "k").len(), 0);
    }
}
