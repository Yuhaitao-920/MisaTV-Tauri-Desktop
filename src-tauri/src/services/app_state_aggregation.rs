//! 上游 `state/app_state.dart` 聚合层规则（v3.25）。
//!
//! 只移植桌面端适用且能落地的聚合决策，不含 Flutter UI / BuildContext 代码：
//! - 站点可用性、豆瓣源识别、默认源选择、直播 key 与本地线路合并、直播请求头规则；
//! - 成员作用域持久性门禁、家庭收藏可见性判定；
//! - 字幕选择（精确命中 / 同资源最近一次 / 200 条 FIFO 上限 / 关闭字幕清除）；
//! - 批量源审计报告文本与健康度重置；
//! - 播放链路预处理（本机中继移除浏览器头、游客直链绝不写账号 Cookie、网盘 provider 归属）；
//! - 订阅导入预览 / 文本 JSON 校验 / `.js.md5` 猫源脚本识别；
//! - 备份构建与恢复（保留删除墓碑并集，恢复后活动档案合法性复核）；
//! - 子窗口队列同步后的重载决策、独立窗口关闭前有限等待、下载设置旧字段迁移。

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::{json, Value};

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

/// 对齐 `AppState.isSiteUsable`：JAR 源可用性取决于 JVM 运行时是否已就绪。
pub fn is_site_usable(site: &Value, jar_ready: bool) -> bool {
    b(site, "supported") || (jar_ready && s(site, "type") == "jar")
        || (jar_ready && s(site, "jarSpider") == "jar")
        || (jar_ready && !s(site, "jar").is_empty() && !b(site, "supported"))
}

pub fn site_by_key<'a>(sites: &'a [Value], key: &str) -> Option<&'a Value> {
    if key.is_empty() {
        return None;
    }
    sites.iter().find(|v| s(v, "key") == key)
}

pub fn is_douban_source_key(sites: &[Value], key: &str) -> bool {
    if key.is_empty() {
        return false;
    }
    site_by_key(sites, key).map(|v| b(v, "douban") || s(v, "type") == "douban").unwrap_or(false)
}

/// 自动选源：CMS/JS/PY 等原生支持源优先（Kazumi 不抢占默认源），其次其它支持源，最后首个可用源。
pub fn fallback_site(sites: &[Value], jar_ready: bool) -> Option<Value> {
    let usable: Vec<&Value> = sites.iter().filter(|s| is_site_usable(s, jar_ready)).collect();
    for v in &usable {
        if b(v, "supported") && !b(v, "kazumi") && s(v, "type") != "kazumi" {
            return Some((*v).clone());
        }
    }
    for s in &usable {
        if b(s, "supported") {
            return Some((*s).clone());
        }
    }
    usable.first().map(|s| (*s).clone())
}

/// 对齐 `AppState.liveKeyOf`：`name|url`。
pub fn live_key_of(bean: &Value) -> String {
    format!("{}|{}", s(bean, "name"), s(bean, "url"))
}

/// 对齐 `AppState.rawLiveKeyOf`：原始 JSON 的 url 为空时回落到 api，空名回落「线路N」。
pub fn raw_live_key_of(item: &Value, index: usize) -> String {
    let item = match item.as_object() {
        Some(o) => o,
        None => return String::new(),
    };
    let raw_url = item.get("url").and_then(Value::as_str).unwrap_or("");
    let url = if raw_url.trim().is_empty() {
        item.get("api").and_then(Value::as_str).unwrap_or("")
    } else {
        raw_url
    };
    let raw_name = item.get("name").and_then(Value::as_str).unwrap_or("");
    let name = if raw_name.trim().is_empty() {
        format!("线路{}", index + 1)
    } else {
        raw_name.to_string()
    };
    format!("{name}|{url}")
}

/// 订阅直播与本地导入直播按 `name|url` 去重合并，订阅在前。
pub fn merge_lives(subscription: &[Value], local: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = subscription.to_vec();
    let mut seen: HashSet<String> = subscription.iter().map(live_key_of).collect();
    for bean in local {
        if seen.insert(live_key_of(bean)) {
            out.push(bean.clone());
        }
    }
    out
}

/// 直播订阅请求头优先于点播订阅，同一 host（小写）只保留第一条。
pub fn live_header_rules(live_headers: &[Value], vod_headers: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for rule in live_headers.iter().chain(vod_headers.iter()) {
        let host = s(rule, "host").to_lowercase();
        if host.is_empty() || seen.insert(host) {
            out.push(rule.clone());
        }
    }
    out
}

/// 对齐 `AppState.allowsPersistentScope`：仅本地媒体库与媒体服务器允许持久作用域，
/// 且必须同时给出稳定资源引用与作用域 id。
pub fn allows_persistent_scope(
    scope_kind: &str,
    media_scope_id: &str,
    resource_ref: &str,
    local_media_dirs: &[String],
    media_servers: &[Value],
) -> bool {
    if resource_ref.trim().is_empty() || media_scope_id.trim().is_empty() {
        return false;
    }
    match scope_kind {
        "mediaLibrary" => !local_media_dirs.is_empty(),
        "mediaServer" => media_servers.iter().any(|srv| {
            s(srv, "id") == media_scope_id && !s(srv, "userId").trim().is_empty()
        }),
        _ => false,
    }
}

/// 家庭收藏可见性：儿童档案只放行 rating 在允许上限内且不在屏蔽源里的条目。
pub fn family_allows_vod(allowance: &Value, item: &Value, surface: &str) -> bool {
    if !b(allowance, "restricted") {
        return true;
    }
    let max_rating = allowance.get("maxRating").and_then(Value::as_i64).unwrap_or(18);
    let rating = item.get("rating").and_then(Value::as_i64).unwrap_or(0);
    if rating > max_rating {
        return false;
    }
    if surface == "favorite" && b(allowance, "blockFavorites") {
        return false;
    }
    let blocked = allowance.get("blockedSources").and_then(Value::as_array);
    if let Some(list) = blocked {
        let key = s(item, "sourceKey");
        if !key.is_empty() && list.iter().any(|v| v.as_str() == Some(key)) {
            return false;
        }
    }
    true
}

/// 对齐 `AppState.playerSubtitleChoiceFor`：精确命中；否则只看同资源 `embedded/off/auto` 模式，
/// 且要求 `|` 恰好位于 resource 长度处（避免资源 ID 自带分隔符误命中）。
pub fn player_subtitle_choice_for(
    choices: &BTreeMap<String, BTreeMap<String, String>>,
    resource: &str,
    episode: &str,
) -> Option<BTreeMap<String, String>> {
    let exact = format!("{resource}|{episode}");
    if let Some(v) = choices.get(&exact) {
        if !v.is_empty() {
            return Some(v.clone());
        }
    }
    let sep = resource.len();
    for (key, choice) in choices.iter().rev() {
        if key.rfind('|').unwrap_or(usize::MAX) != sep || !key.starts_with(resource) {
            continue;
        }
        let mode = choice.get("mode").map(|x| x.as_str()).unwrap_or("");
        if matches!(mode, "embedded" | "off" | "auto") {
            return Some(choice.clone());
        }
    }
    None
}

/// 对齐 `AppState.subtitleChoiceFor`：精确命中；否则沿用同资源最近一次选择。
pub fn subtitle_choice_for(
    choices: &BTreeMap<String, BTreeMap<String, String>>,
    resource: &str,
    episode: &str,
) -> Option<BTreeMap<String, String>> {
    let exact = format!("{resource}|{episode}");
    if let Some(v) = choices.get(&exact) {
        if !v.is_empty() {
            return Some(v.clone());
        }
    }
    let prefix = format!("{resource}|");
    for (key, choice) in choices {
        if key.starts_with(&prefix) && !choice.is_empty() {
            return Some(choice.clone());
        }
    }
    None
}

/// 对齐 `AppState.savePlayerSubtitleChoice`：同键替换后移至末尾，总数超过 200 时淘汰最旧。
pub fn save_player_subtitle_choice(
    choices: &mut BTreeMap<String, BTreeMap<String, String>>,
    order: &mut Vec<String>,
    resource: &str,
    episode: &str,
    choice: BTreeMap<String, String>,
) {
    let key = format!("{resource}|{episode}");
    order.retain(|k| k != &key);
    choices.remove(&key);
    order.push(key.clone());
    choices.insert(key, choice);
    while order.len() > 200 {
        let oldest = order.remove(0);
        choices.remove(&oldest);
    }
}

pub fn clear_subtitle_choice(
    choices: &mut BTreeMap<String, BTreeMap<String, String>>,
    order: &mut Vec<String>,
    resource: &str,
    episode: &str,
) {
    let key = format!("{resource}|{episode}");
    choices.remove(&key);
    order.retain(|k| k != &key);
}

/// 对齐 `AppState.auditReportText`：表头 + 按站点顺序的 `OK/FAIL\tname\tlabel\tms\tmessage`。
pub fn audit_report_text(results: &[Value]) -> String {
    let mut out = String::new();
    out.push_str("MisaTV 源审计\n");
    out.push_str(&format!("共 {} 个源\n", results.len()));
    for h in results {
        let status = if b(h, "ok") { "OK" } else { "FAIL" };
        out.push_str(&format!(
            "{status}\t{}\t{}\t{}ms\t{}\n",
            s(h, "name"),
            s(h, "statusLabel"),
            i(h, "elapsedMs"),
            s(h, "message")
        ));
    }
    out
}

/// 对齐 `AppState.downloadSettingsFor`：默认成员沿用旧 `preloadNext` 字段迁移。
pub fn download_settings_for(raw: Option<&str>, default_member: bool, preload_next: bool) -> Value {
    if let Some(text) = raw {
        if !text.trim().is_empty() {
            if let Ok(v) = serde_json::from_str::<Value>(text) {
                if v.is_object() {
                    return v;
                }
            }
        }
    }
    if default_member && preload_next {
        return json!({
            "prefetch": { "mode": "next", "wifiOnly": false }
        });
    }
    json!({ "prefetch": { "mode": "off", "wifiOnly": false } })
}

/// 对齐 `AppState.buildBackupData`：历史墓碑必须随历史一起备份，防止已删条目复活。
pub fn build_backup_data(input: &Value) -> Value {
    let mut out = input.clone();
    if !out.is_object() {
        out = json!({});
    }
    let obj = out.as_object_mut().unwrap();
    obj.insert("kind".into(), json!("kniephos-backup"));
    obj.insert("historyTombstones".into(), input.get("historyTombstones").cloned().unwrap_or(json!({})));
    obj.insert("followBooks".into(), input.get("followBooks").cloned().unwrap_or(json!("")));
    obj.insert("viewingEvents".into(), input.get("viewingEvents").cloned().unwrap_or(json!("")));
    Value::Object(obj.clone())
}

/// 对齐 `AppState.restoreBackupData` 的档案合并口径：同 id 档案的 `deletedLiveKeys` 取并集，
/// 单份坏档案跳过；活动档案必须落在有效点播档案内，否则回退首个。
pub fn merge_profiles_on_restore(current: &[Value], incoming: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for raw in incoming {
        let id = s(raw, "id").trim().to_string();
        let raw_json = s(raw, "rawJson").trim().to_string();
        if id.is_empty() || raw_json.is_empty() {
            continue;
        }
        let mut profile = raw.clone();
        if let Some(prev) = current.iter().find(|p| s(p, "id") == id) {
            let mut tombstones: Vec<String> = arr(prev, "deletedLiveKeys")
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
            for key in arr(raw, "deletedLiveKeys").iter().filter_map(Value::as_str) {
                if !tombstones.iter().any(|k| k == key) {
                    tombstones.push(key.to_string());
                }
            }
            if !tombstones.is_empty() {
                profile.as_object_mut().unwrap().insert(
                    "deletedLiveKeys".into(),
                    Value::Array(tombstones.into_iter().map(Value::String).collect()),
                );
            }
        }
        out.push(profile);
    }
    out
}

pub fn pick_active_profile(profiles: &[Value], wanted: &str) -> Option<String> {
    let vod: Vec<&Value> = profiles.iter().filter(|p| !b(p, "liveOnly")).collect();
    if vod.iter().any(|p| s(p, "id") == wanted) {
        return Some(wanted.to_string());
    }
    vod.first().map(|p| s(p, "id").to_string()).filter(|x| !x.is_empty())
}

/// 对齐 `AppState.preparePlay`：本机中继地址移除 Origin/Referer 等浏览器头；
/// 游客直链走 `guest=true`（只补 UA，绝不写账号 Cookie）。
pub fn prepare_play(play: &Value, relay_running: bool, is_relay_url: bool) -> Value {
    if !b(play, "playable") || !s(play, "externalLink").is_empty() || !relay_running {
        return play.clone();
    }
    let url = s(play, "url").trim().to_string();
    if !(url.to_lowercase().starts_with("http://") || url.to_lowercase().starts_with("https://")) {
        return play.clone();
    }
    let headers = play.get("headers").and_then(Value::as_object);
    if is_relay_url {
        let stripped: BTreeMap<String, Value> = headers
            .map(|h| {
                h.iter()
                    .filter(|(k, _)| {
                        !matches!(k.to_lowercase().as_str(), "origin" | "referer" | "cookie")
                    })
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let had_browser = headers
            .map(|h| {
                h.keys().any(|k| {
                    matches!(k.to_lowercase().as_str(), "origin" | "referer" | "cookie")
                })
            })
            .unwrap_or(false);
        if had_browser {
            let mut out = play.clone();
            out["headers"] = Value::Object(stripped.into_iter().collect());
            return out;
        }
    }
    let mut out = play.clone();
    out["needsRelay"] = json!(true);
    out["guest"] = json!(b(play, "guest"));
    out
}

pub fn needs_relay_for_play(play: &Value, relay_running: bool) -> bool {
    if !b(play, "playable") || !s(play, "externalLink").is_empty() || !relay_running {
        return false;
    }
    let url = s(play, "url").trim().to_lowercase();
    url.starts_with("http://") || url.starts_with("https://")
}

/// 对齐 `AppState.providerForPlay`：通过 flag 或 URL 特征判定网盘 provider。
pub fn provider_for_play(url: &str, flag: &str) -> &'static str {
    let combined = format!("{flag} {url}").to_lowercase();
    if combined.contains("quark") || combined.contains("夸克") {
        "quark"
    } else if combined.contains("uc") || combined.contains("uc网盘") {
        "uc"
    } else if combined.contains("baidu") || combined.contains("百度") {
        "baidu"
    } else if combined.contains("115") {
        "pan115"
    } else if combined.contains("xunlei") || combined.contains("迅雷") {
        "xunlei"
    } else if combined.contains("bili") || combined.contains("哔哩") {
        "bili"
    } else {
        ""
    }
}

/// 对齐 `AppState.catJsMd5TargetForTest`：`xxx.js.md5[?query]` → 同目录 `xxx.js`。
pub fn cat_js_md5_target(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let hash_pos = trimmed.find(['?', '#']).unwrap_or(trimmed.len());
    let path = &trimmed[..hash_pos];
    let suffix = &trimmed[hash_pos..];
    let base = path.strip_suffix(".js.md5")?;
    if base.is_empty() {
        return None;
    }
    Some(format!("{base}.js{suffix}"))
}

/// 对齐 `AppState.previewImportText` / `commitImportPreview`：只解析校验不落盘。
pub fn preview_import_text(text: &str, name: Option<&str>) -> Result<Value, String> {
    if text.trim().is_empty() {
        return Err("请粘贴配置 JSON".into());
    }
    let parsed: Value = serde_json::from_str(text).map_err(|e| format!("配置 JSON 解析失败: {e}"))?;
    if !parsed.is_object() && !parsed.is_array() {
        return Err("配置 JSON 顶层必须是对象或数组".into());
    }
    let sites = parsed.get("sites").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
    let lives = parsed.get("lives").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
    Ok(json!({
        "text": text,
        "url": "",
        "baseUrl": "",
        "name": name.unwrap_or("本地配置"),
        "nameIsCustom": name.map(|x| !x.trim().is_empty()).unwrap_or(false),
        "sites": sites,
        "lives": lives,
        "valid": true,
    }))
}

/// 对齐 `AppState.syncChildViewerEvents`：有新增/应用时才触发主窗口重载。
pub fn should_reload_after_child_sync(outcome: &Value) -> bool {
    b(outcome, "ran")
        && (i(outcome, "personalApplied") > 0 || i(outcome, "accepted") > 0 || i(outcome, "ignored") > 0)
}

/// 对齐 `AppState.flushSecondaryViewerEvents`：有限等待队列清空。
pub fn flush_secondary_viewer_events(
    poll_states: &[Value],
    timeout_ms: i64,
    poll_interval_ms: i64,
) -> Value {
    let mut elapsed = 0i64;
    for state in poll_states {
        if i(state, "personalQueue") == 0 && i(state, "pendingQueue") == 0 {
            return json!({ "flushed": true, "elapsedMs": elapsed });
        }
        let step = poll_interval_ms.max(0);
        elapsed += step;
        if elapsed >= timeout_ms.max(0) {
            return json!({ "flushed": false, "elapsedMs": elapsed });
        }
    }
    json!({ "flushed": false, "elapsedMs": elapsed })
}

/// 对齐 `AppState.runtimeStatusFor`：py/jar 源返回运行时安装状态，其余返回 null。
pub fn runtime_status_for(site: &Value, py_installed: bool, jar_installed: bool) -> Value {
    let kind = s(site, "type");
    if kind == "py" || b(site, "pySpider") {
        json!(py_installed)
    } else if kind == "jar" || b(site, "jarSpider") || !s(site, "jar").is_empty() {
        json!(jar_installed)
    } else {
        Value::Null
    }
}

/// 批量导入本地站点（同 key 就地更新，保留订阅墓碑语义）。
pub fn merge_added_sites(existing: &[Value], added: &[Value]) -> Vec<Value> {
    let mut out = existing.to_vec();
    let mut index: HashMap<String, usize> = HashMap::new();
    for (idx, site) in out.iter().enumerate() {
        index.insert(s(site, "key").to_string(), idx);
    }
    for site in added {
        let key = s(site, "key").to_string();
        if key.is_empty() {
            continue;
        }
        if let Some(&idx) = index.get(&key) {
            out[idx] = site.clone();
        } else {
            index.insert(key.clone(), out.len());
            out.push(site.clone());
        }
    }
    out
}

pub fn remove_sites(sites: &[Value], keys: &[String]) -> Vec<Value> {
    let set: HashSet<&str> = keys.iter().map(|k| k.as_str()).collect();
    sites.iter().filter(|v| !set.contains(s(v, "key"))).cloned().collect()
}

pub fn parse_window_size(raw: &str) -> Option<(i64, i64)> {
    let lowered = raw.trim().to_lowercase();
    let parts: Vec<&str> = lowered.split('x').collect();
    if parts.len() != 2 {
        return None;
    }
    let w = parts[0].trim().parse::<f64>().ok()?;
    let h = parts[1].trim().parse::<f64>().ok()?;
    if w <= 0.0 || h <= 0.0 || !w.is_finite() || !h.is_finite() {
        return None;
    }
    Some((w.round() as i64, h.round() as i64))
}

/// 命令分发：全部为纯规则，调用方传入完整输入上下文。
pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let sites = arr(q, "sites");
    match action {
        "isSiteUsable" => json!({ "usable": is_site_usable(q, b(q, "jarReady")) }),
        "siteByKey" => json!({ "site": site_by_key(sites, s(q, "key")).cloned().unwrap_or(Value::Null) }),
        "isDoubanSourceKey" => json!({ "douban": is_douban_source_key(sites, s(q, "key")) }),
        "fallbackSite" => json!(fallback_site(sites, b(q, "jarReady"))),
        "liveKeyOf" => json!({ "key": live_key_of(q) }),
        "rawLiveKeyOf" => json!({ "key": raw_live_key_of(q, i(q, "index").max(0) as usize) }),
        "mergeLives" => json!({ "lives": merge_lives(arr(q, "subscription"), arr(q, "localLives")) }),
        "liveHeaderRules" => json!({ "rules": live_header_rules(arr(q, "liveHeaders"), arr(q, "vodHeaders")) }),
        "allowsPersistentScope" => {
            let dirs: Vec<String> = arr(q, "localMediaDirs").iter().filter_map(Value::as_str).map(str::to_string).collect();
            json!({
                "allowed": allows_persistent_scope(
                    s(q, "scopeKind"), s(q, "mediaScopeId"), s(q, "resourceRef"),
                    &dirs, arr(q, "mediaServers"),
                )
            })
        }
        "familyAllowsVod" => json!({
            "allowed": family_allows_vod(
                q.get("allowance").unwrap_or(&Value::Null),
                q.get("item").unwrap_or(&Value::Null),
                s(q, "surface"),
            )
        }),
        "playerSubtitleChoiceFor" => {
            let choices = parse_choices(q.get("subtitleChoices").unwrap_or(&Value::Null));
            json!({ "choice": player_subtitle_choice_for(&choices, s(q, "resource"), s(q, "episode")) })
        }
        "subtitleChoiceFor" => {
            let choices = parse_choices(q.get("subtitleChoices").unwrap_or(&Value::Null));
            json!({ "choice": subtitle_choice_for(&choices, s(q, "resource"), s(q, "episode")) })
        }
        "auditReportText" => json!({ "text": audit_report_text(arr(q, "results")) }),
        "downloadSettingsFor" => download_settings_for(
            q.get("raw").and_then(Value::as_str),
            b(q, "defaultMember"),
            b(q, "preloadNext"),
        ),
        "buildBackupData" => build_backup_data(q.get("data").unwrap_or(&Value::Null)),
        "mergeProfilesOnRestore" => {
            let merged = merge_profiles_on_restore(arr(q, "current"), arr(q, "incoming"));
            json!({
                "profiles": merged,
                "activeProfileId": pick_active_profile(&merged, s(q, "activeProfileId")),
            })
        }
        "preparePlay" => prepare_play(
            q.get("play").unwrap_or(&Value::Null),
            b(q, "relayRunning"),
            b(q, "isRelayUrl"),
        ),
        "needsRelayForPlay" => json!({
            "needsRelay": needs_relay_for_play(q.get("play").unwrap_or(&Value::Null), b(q, "relayRunning"))
        }),
        "providerForPlay" => json!({ "provider": provider_for_play(s(q, "url"), s(q, "flag")) }),
        "catJsMd5TargetForTest" => json!({ "url": cat_js_md5_target(s(q, "url")) }),
        "previewImportText" => match preview_import_text(s(q, "text"), q.get("name").and_then(Value::as_str)) {
            Ok(v) => v,
            Err(e) => json!({ "error": e, "valid": false }),
        },
        "shouldReloadAfterChildSync" => json!({
            "reload": should_reload_after_child_sync(q.get("outcome").unwrap_or(&Value::Null))
        }),
        "flushSecondaryViewerEvents" => flush_secondary_viewer_events(
            arr(q, "pollStates"), i(q, "timeoutMs"), i(q, "pollIntervalMs"),
        ),
        "runtimeStatusFor" => runtime_status_for(
            q.get("site").unwrap_or(&Value::Null),
            b(q, "pyInstalled"),
            b(q, "jarInstalled"),
        ),
        "mergeAddedSites" => json!({ "sites": merge_added_sites(arr(q, "existing"), arr(q, "added")) }),
        "removeSites" => {
            let keys: Vec<String> = arr(q, "keys").iter().filter_map(Value::as_str).map(str::to_string).collect();
            json!({ "sites": remove_sites(arr(q, "sites"), &keys) })
        }
        "parseWindowSize" => match parse_window_size(s(q, "raw")) {
            Some((w, h)) => json!({ "width": w, "height": h }),
            None => Value::Null,
        },
        _ => json!({ "error": "unknown app_state_aggregation action" }),
    }
}

fn parse_choices(v: &Value) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    if let Some(obj) = v.as_object() {
        for (k, val) in obj {
            if let Some(inner) = val.as_object() {
                let entry: BTreeMap<String, String> = inner
                    .iter()
                    .filter_map(|(ik, iv)| iv.as_str().map(|s| (ik.clone(), s.to_string())))
                    .collect();
                out.insert(k.clone(), entry);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_usability_and_fallback() {
        let sites = vec![
            json!({"key":"a","type":"jar","jar":"https://x/a.jar","supported":false}),
            json!({"key":"b","type":"js","supported":true,"kazumi":false}),
            json!({"key":"k","type":"js","supported":true,"kazumi":true}),
        ];
        assert!(!is_site_usable(&sites[0], false));
        assert!(is_site_usable(&sites[0], true));
        assert_eq!(fallback_site(&sites, false).unwrap()["key"], "b");
        assert_eq!(fallback_site(&sites, true).unwrap()["key"], "b");
    }

    #[test]
    fn live_merge_key_and_headers() {
        let sub = vec![json!({"name":"CCTV1","url":"http://a/1.m3u8"})];
        let local = vec![
            json!({"name":"CCTV1","url":"http://a/1.m3u8"}),
            json!({"name":"Local","url":"http://b/2.m3u8"}),
        ];
        assert_eq!(live_key_of(&sub[0]), "CCTV1|http://a/1.m3u8");
        assert_eq!(raw_live_key_of(&json!({"api":"http://x"}), 2), "线路3|http://x");
        assert_eq!(merge_lives(&sub, &local).len(), 2);
        let rules = live_header_rules(
            &[json!({"host":"A.COM","ua":"live"})],
            &[json!({"host":"a.com","ua":"vod"}), json!({"host":"b.com","ua":"vod"})],
        );
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0]["ua"], "live");
    }

    #[test]
    fn subtitle_choice_rules() {
        let mut choices = BTreeMap::new();
        let mut order = Vec::new();
        let mut c = BTreeMap::new();
        c.insert("mode".into(), "embedded".into());
        save_player_subtitle_choice(&mut choices, &mut order, "res|with|bar", "E1", c.clone());
        assert!(player_subtitle_choice_for(&choices, "res|with|bar", "E2").is_some());
        assert!(player_subtitle_choice_for(&choices, "res", "E2").is_none());
        for idx in 0..205 {
            let mut cc = BTreeMap::new();
            cc.insert("mode".into(), "off".into());
            save_player_subtitle_choice(&mut choices, &mut order, "res", &format!("E{idx}"), cc);
        }
        assert_eq!(choices.len(), 200);
        clear_subtitle_choice(&mut choices, &mut order, "res", "E204");
        assert!(!choices.contains_key("res|E204"));
    }

    #[test]
    fn backup_tombstones_and_play_rules() {
        let current = vec![json!({"id":"p1","rawJson":"{}","deletedLiveKeys":["l1"]})];
        let incoming = vec![json!({"id":"p1","rawJson":"{}","deletedLiveKeys":["l2"]})];
        let merged = merge_profiles_on_restore(&current, &incoming);
        assert_eq!(merged[0]["deletedLiveKeys"].as_array().unwrap().len(), 2);
        assert_eq!(pick_active_profile(&merged, "missing").unwrap(), "p1");
        let play = json!({"playable":true,"url":"https://x/v.m3u8","headers":{"Origin":"https://site","Cookie":"a=b"}});
        let prepared = prepare_play(&play, true, true);
        assert!(prepared["headers"].get("Origin").is_none());
        assert!(prepared["headers"].get("Cookie").is_none());
        assert_eq!(cat_js_md5_target("https://a/cat/index.js.md5?x=1").unwrap(), "https://a/cat/index.js?x=1");
        assert_eq!(provider_for_play("https://x", "quark"), "quark");
        assert_eq!(parse_window_size("1280x720"), Some((1280, 720)));
        assert_eq!(parse_window_size("0x720"), None);
    }

    #[test]
    fn scope_family_and_import() {
        assert!(!allows_persistent_scope("mediaServer", "s1", "r1", &[], &[json!({"id":"s1","userId":""})]));
        assert!(allows_persistent_scope("mediaServer", "s1", "r1", &[], &[json!({"id":"s1","userId":"u1"})]));
        assert!(allows_persistent_scope("mediaLibrary", "s1", "r1", &["D:/v".into()], &[]));
        let allowance = json!({"restricted":true,"maxRating":12,"blockedSources":["bad"]});
        assert!(!family_allows_vod(&allowance, &json!({"rating":16}), "favorite"));
        assert!(!family_allows_vod(&allowance, &json!({"rating":6,"sourceKey":"bad"}), "favorite"));
        assert!(family_allows_vod(&allowance, &json!({"rating":6,"sourceKey":"ok"}), "favorite"));
        assert!(preview_import_text("", None).is_err());
        assert_eq!(preview_import_text("{\"sites\":[{\"key\":\"a\"}]}", None).unwrap()["sites"], 1);
        assert!(should_reload_after_child_sync(&json!({"ran":true,"accepted":1})));
        assert!(!should_reload_after_child_sync(&json!({"ran":true,"accepted":0})));
    }
}
