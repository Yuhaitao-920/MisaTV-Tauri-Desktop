//! 上游 `state/app_state.dart` 运行时 / 源审计 / 网盘 / 局域网操作（v3.27）。
//!
//! 覆盖审计清单中 AppState 的运行时就绪、源健康、独立播放绑定、猫源凭据导入、
//! 迅雷登录、WebDAV 移除与局域网同步服务器生命周期方法。

use std::collections::{BTreeMap, HashSet};

use serde_json::{json, Value};

use super::app_state_aggregation as agg;
use super::play_page_unwrap;
use super::search_health;
use super::xunlei_cloud_auth;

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

/// 对齐 `AppState._refreshableProviders`：只有这五个网盘支持会话探测刷新。
pub const REFRESHABLE_PROVIDERS: &[&str] = &["quark", "uc", "baidu", "115", "bili"];

/// 对齐 `AppState.isOptionalDriveProvider`。
pub fn is_optional_drive_provider(provider: &str) -> bool {
    provider == "bili"
}

/// 对齐 `AppState.refreshDriveSession`：非白名单 provider 直接忽略。
pub fn refresh_drive_session(provider: &str) -> bool {
    REFRESHABLE_PROVIDERS.contains(&provider)
}

/// 对齐 `AppState._catSourceId`：`nodecat://<id>/spider/...` 提取猫源 id。
pub fn cat_source_id(api: &str) -> Option<String> {
    let trimmed = api.trim();
    let rest = trimmed.strip_prefix("nodecat://")?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").trim();
    if host.is_empty() { None } else { Some(host.to_string()) }
}

/// 对齐 `AppState.debugSetConfig`：允许直接替换（含清空）当前 SiteConfig。
pub fn debug_set_config(next: Option<&Value>) -> Value {
    match next {
        Some(v) if !v.is_null() => v.clone(),
        _ => Value::Null,
    }
}

/// 对齐 `AppState.refreshJarReady`：就绪状态未变时不触发全局同步与报告刷新。
pub fn refresh_jar_ready(prev: Value, ready: Value) -> Value {
    let changed = prev != ready;
    json!({
        "jarReady": ready,
        "changed": changed,
        "syncGlobalJar": changed,
        "refreshReports": changed,
    })
}

/// 对齐 `AppState.resetSourceHealth` / `resetSourceHealthOf`。
pub fn reset_source_health(breaker: &Value, health_key: Option<&str>) -> Value {
    let mut next = obj(breaker);
    match health_key {
        Some(key) if !key.is_empty() => {
            next.remove(key);
        }
        _ => next.clear(),
    }
    Value::Object(next)
}

pub fn reset_source_health_of(breaker: &Value, site: &Value) -> Value {
    let key = search_health::health_key_of(s(site, "key"), s(site, "api"));
    reset_source_health(breaker, Some(&key))
}

/// 对齐 `AppState.auditSources`：并发 4 worker，结果按站点顺序流式回填，重入直接忽略。
pub fn audit_sources_start(already_auditing: bool, sites: &[Value]) -> Value {
    if already_auditing || sites.is_empty() {
        return json!({"started": false, "auditTotal": 0, "workers": 0, "results": []});
    }
    json!({
        "started": true,
        "auditingSources": true,
        "auditDone": 0,
        "auditTotal": sites.len(),
        "workers": sites.len().min(4),
        "results": vec![Value::Null; sites.len()],
    })
}

pub fn audit_sources_step(results: &[Value], index: usize, health: Value) -> Value {
    let mut next = results.to_vec();
    if index < next.len() {
        next[index] = health;
    }
    let done = next.iter().filter(|v| !v.is_null()).count();
    json!({"results": next, "auditDone": done})
}

pub fn audit_sources_finalize(results: &[Value]) -> Value {
    let filtered: Vec<Value> = results.iter().filter(|v| !v.is_null()).cloned().collect();
    json!({"auditingSources": false, "auditResults": filtered, "report": agg::audit_report_text(&filtered)})
}

/// 对齐 `AppState.prepareStandalonePlaybackBinding`：独立窗口会话 ID 与显式重放授权。
pub fn prepare_standalone_playback_binding(
    now_us: i64,
    seq: i64,
    owner: &str,
    detail: &Value,
    site: Option<&Value>,
) -> Option<Value> {
    if owner.trim().is_empty() || s(detail, "id").is_empty() {
        return None;
    }
    let session_id = format!("win-{now_us}-{}", seq + 1);
    let history_key = format!("{}|{}", s(detail, "sourceKey"), s(detail, "id"));
    Some(json!({
        "sessionId": session_id,
        "viewerId": owner,
        "sequence": seq + 1,
        "session": {
            "sessionId": session_id,
            "viewerId": owner,
            "historyKey": history_key,
            "siteKey": site.map(|v| s(v, "key")).unwrap_or(""),
            "explicitReplay": true,
            "authorizationRef": "ui",
        },
    }))
}

/// 对齐 `AppState.unwrapPlayPage`：云播 HTML 解包，只取首个媒体地址。
pub fn unwrap_play_page(play: &Value) -> Value {
    let raw = s(play, "url");
    if !play_page_unwrap::needs_unwrap(raw) {
        return play.clone();
    }
    let extracted = play_page_unwrap::extract_media_from_html(s(play, "html"));
    let mut next = obj(play);
    if let Some(first) = extracted.first() {
        next.insert("url".to_string(), json!(first));
        next.insert("unwrapped".to_string(), json!(true));
    }
    next.insert("candidates".to_string(), json!(extracted));
    Value::Object(next)
}

/// 对齐 `AppState.startBackgroundTasks`：自动刷新到期订阅 + 预热 jar 站点。
pub fn start_background_tasks(auto_refresh_due: bool, warm_jar_sites: &[Value]) -> Value {
    json!({"autoRefreshDue": auto_refresh_due, "warmJarSites": warm_jar_sites.len()})
}

/// 对齐 `AppState.importCatCookies`：仅当 cookie 与现有不同才写，单条失败不影响其它。
pub fn import_cat_cookies(cookies: &BTreeMap<String, String>, drive_accounts: &BTreeMap<String, Value>, on_error: &mut Vec<String>) -> Vec<Value> {
    let mut writes = Vec::new();
    for (provider, value) in cookies {
        let current = drive_accounts.get(provider).map(|v| s(v, "cookie").trim().to_string()).unwrap_or_default();
        if current == value.trim() || value.trim().is_empty() {
            continue;
        }
        if value.contains('\u{0000}') {
            on_error.push(format!("invalid cookie for {provider}"));
            continue;
        }
        writes.push(json!({"provider": provider, "cookie": value}));
    }
    writes
}

/// 对齐 `AppState.syncCatCookiesOnStart`：只填补空账号，已登录账号不被猫源覆盖。
pub fn sync_cat_cookies_on_start(sites: &[Value], cookies_by_cat: &BTreeMap<String, BTreeMap<String, String>>, drive_accounts: &BTreeMap<String, Value>) -> Vec<Value> {
    let mut writes = Vec::new();
    let mut seen_providers = HashSet::new();
    for site in sites {
        let Some(cat_id) = cat_source_id(s(site, "api")) else { continue };
        let Some(cookies) = cookies_by_cat.get(&cat_id) else { continue };
        for (provider, value) in cookies {
            if !seen_providers.insert(provider.clone()) {
                continue;
            }
            let current = drive_accounts.get(provider).map(|v| s(v, "cookie").trim().to_string()).unwrap_or_default();
            if !current.is_empty() || value.trim().is_empty() {
                continue;
            }
            writes.push(json!({"provider": provider, "cookie": value, "catId": cat_id}));
        }
    }
    writes
}

/// 对齐 `AppState.removeDriveAccount`：移除账号、清会话、登出迅雷、导出猫源。
pub fn remove_drive_account(drive_accounts: &BTreeMap<String, Value>, provider: &str, xunlei_logged_in: bool) -> Value {
    let mut next = drive_accounts.clone();
    next.remove(provider);
    let logout_xunlei = provider == "thunder" && xunlei_logged_in;
    json!({
        "driveAccounts": Value::Object(next.into_iter().collect()),
        "clearPlaySession": provider,
        "exportToCatSources": true,
        "logoutXunlei": logout_xunlei,
    })
}

/// 对齐 `AppState.sendXunleiSms` / `completeXunleiSmsLogin` / `loginXunleiWithRefreshToken`。
pub fn send_xunlei_sms(mobile: &str, q: &Value) -> Value {
    let mut req = obj(q);
    req.insert("phoneNumber".to_string(), json!(mobile.trim()));
    xunlei_cloud_auth::handle(&json!({"action": "sendSms", "phoneNumber": mobile.trim()}))
        .get("url").cloned().unwrap_or_else(|| {
            let _ = req;
            json!(xunlei_cloud_auth::XUNLEI_SEND_SMS_URL)
        })
}

pub fn complete_xunlei_sms_login(mobile: &str, code: &str, credit_key: &str, sms_token: &str, q: &Value) -> Value {
    let mut req = obj(q);
    req.insert("phoneNumber".to_string(), json!(mobile.trim()));
    req.insert("verifyCode".to_string(), json!(code.trim()));
    if !credit_key.is_empty() { req.insert("creditKey".to_string(), json!(credit_key)); }
    if !sms_token.is_empty() { req.insert("smsToken".to_string(), json!(sms_token)); }
    xunlei_cloud_auth::login_request("sms", &Value::Object(req))
}

pub fn login_xunlei_with_refresh_token(refresh_token: &str, q: &Value) -> Result<Value, &'static str> {
    if refresh_token.trim().is_empty() {
        return Err("emptyRefreshToken");
    }
    let mut req = obj(q);
    req.insert("refreshToken".to_string(), json!(refresh_token.trim()));
    Ok(xunlei_cloud_auth::login_request("refreshToken", &Value::Object(req)))
}

pub fn set_xunlei_enabled(enabled: bool) -> Value {
    json!({"enabled": enabled, "persist": true})
}

/// 对齐 `AppState.removeDavServer`：从 WebDAV 服务列表移除。
pub fn remove_dav_server(servers: &[Value], id: &str) -> Vec<Value> {
    servers.iter().filter(|v| s(v, "id") != id).cloned().collect()
}

/// 对齐 `AppState.startLanSyncServer` / `stopLanSyncServer` / `lanSyncAddresses`。
pub fn start_lan_sync_server(port: i64, discovery_ready: bool) -> Value {
    json!({
        "port": port,
        "lanServerRunning": true,
        "localPort": port,
        "discoveryListening": discovery_ready,
        "discoveryWarning": !discovery_ready,
    })
}

pub fn stop_lan_sync_server(watch_party_hosting: bool) -> Value {
    json!({
        "leaveWatchParty": watch_party_hosting,
        "lanServerRunning": false,
        "closeDiscovery": true,
    })
}

pub fn lan_sync_addresses(addresses: &[String]) -> Vec<String> {
    addresses.iter()
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty() && !a.starts_with("127.") && a != "::1")
        .collect()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "debugSetConfig" => json!({"config": debug_set_config(q.get("config"))}),
        "refreshJarReady" => refresh_jar_ready(
            q.get("previous").cloned().unwrap_or(Value::Bool(false)), json!(b(q, "ready"))),
        "isOptionalDriveProvider" => json!({"optional": is_optional_drive_provider(s(q, "provider"))}),
        "refreshDriveSession" => json!({"accepted": refresh_drive_session(s(q, "provider"))}),
        "resetSourceHealth" => json!({"breaker": reset_source_health(q.get("breaker").unwrap_or(&Value::Null), q.get("healthKey").and_then(Value::as_str))}),
        "resetSourceHealthOf" => json!({"breaker": reset_source_health_of(q.get("breaker").unwrap_or(&Value::Null), q.get("site").unwrap_or(&Value::Null))}),
        "auditSourcesStart" => audit_sources_start(b(q, "auditingSources"), arr(q, "sites")),
        "auditSourcesStep" => audit_sources_step(arr(q, "results"), i(q, "index") as usize, q.get("health").cloned().unwrap_or(Value::Null)),
        "auditSourcesFinalize" => audit_sources_finalize(arr(q, "results")),
        "prepareStandalonePlaybackBinding" => match prepare_standalone_playback_binding(
            i(q, "nowUs"), i(q, "seq"), s(q, "viewerId"),
            q.get("detail").unwrap_or(&Value::Null), q.get("site")) {
            Some(v) => json!({"ok": true, "binding": v}),
            None => json!({"ok": false}),
        },
        "unwrapPlayPage" => unwrap_play_page(q.get("play").unwrap_or(&Value::Null)),
        "startBackgroundTasks" => start_background_tasks(b(q, "autoRefreshDue"), arr(q, "warmJarSites")),
        "importCatCookies" => {
            let mut cookies = BTreeMap::new();
            if let Some(obj) = q.get("cookies").and_then(Value::as_object) {
                for (k, v) in obj {
                    if let Some(text) = v.as_str() { cookies.insert(k.clone(), text.to_string()); }
                }
            }
            let mut accounts = BTreeMap::new();
            if let Some(obj) = q.get("driveAccounts").and_then(Value::as_object) {
                for (k, v) in obj { accounts.insert(k.clone(), v.clone()); }
            }
            let mut errs = Vec::new();
            json!({"writes": import_cat_cookies(&cookies, &accounts, &mut errs), "errors": errs})
        }
        "syncCatCookiesOnStart" => {
            let mut by_cat: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
            if let Some(obj) = q.get("cookiesByCat").and_then(Value::as_object) {
                for (cat, v) in obj {
                    let mut m = BTreeMap::new();
                    if let Some(inner) = v.as_object() {
                        for (p, c) in inner {
                            if let Some(text) = c.as_str() { m.insert(p.clone(), text.to_string()); }
                        }
                    }
                    by_cat.insert(cat.clone(), m);
                }
            }
            let mut accounts = BTreeMap::new();
            if let Some(obj) = q.get("driveAccounts").and_then(Value::as_object) {
                for (k, v) in obj { accounts.insert(k.clone(), v.clone()); }
            }
            json!({"writes": sync_cat_cookies_on_start(arr(q, "sites"), &by_cat, &accounts)})
        }
        "removeDriveAccount" => {
            let mut accounts = BTreeMap::new();
            if let Some(obj) = q.get("driveAccounts").and_then(Value::as_object) {
                for (k, v) in obj { accounts.insert(k.clone(), v.clone()); }
            }
            remove_drive_account(&accounts, s(q, "provider"), b(q, "xunleiLoggedIn"))
        }
        "sendXunleiSms" => send_xunlei_sms(s(q, "mobile"), q),
        "completeXunleiSmsLogin" => complete_xunlei_sms_login(s(q, "mobile"), s(q, "code"), s(q, "creditKey"), s(q, "smsToken"), q),
        "loginXunleiWithRefreshToken" => match login_xunlei_with_refresh_token(s(q, "refreshToken"), q) {
            Ok(v) => json!({"ok": true, "request": v}),
            Err(e) => json!({"ok": false, "reason": e}),
        },
        "setXunleiEnabled" => set_xunlei_enabled(b(q, "enabled")),
        "removeDavServer" => json!({"servers": remove_dav_server(arr(q, "servers"), s(q, "id"))}),
        "startLanSyncServer" => start_lan_sync_server(i(q, "port"), b(q, "discoveryReady")),
        "stopLanSyncServer" => stop_lan_sync_server(b(q, "watchPartyHosting")),
        "lanSyncAddresses" => json!({"addresses": lan_sync_addresses(
            &arr(q, "addresses").iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect::<Vec<_>>())}),
        _ => json!({"ok": false, "reason": "unknownAction", "action": action}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drive_provider_and_cat_source_rules() {
        assert!(is_optional_drive_provider("bili"));
        assert!(!is_optional_drive_provider("quark"));
        assert!(refresh_drive_session("115"));
        assert!(!refresh_drive_session("thunder"));
        assert_eq!(cat_source_id("nodecat://cat123/spider/x"), Some("cat123".to_string()));
        assert_eq!(cat_source_id("https://example.com"), None);
    }

    #[test]
    fn jar_ready_and_health_reset_only_change_when_needed() {
        let r = refresh_jar_ready(json!(false), json!(false));
        assert_eq!(r["changed"], false);
        let r2 = refresh_jar_ready(json!(false), json!(true));
        assert_eq!(r2["syncGlobalJar"], true);
        let breaker = json!({"k1": 3, "k2": 1});
        assert_eq!(reset_source_health(&breaker, Some("k1")), json!({"k2": 1}));
        assert_eq!(reset_source_health(&breaker, None), json!({}));
        let site = json!({"key": "s1", "api": "https://a.test"});
        assert_eq!(reset_source_health_of(&breaker, &site), json!({"k1": 3, "k2": 1}));
    }

    #[test]
    fn audit_worker_state_machine_keeps_site_order() {
        let sites = vec![json!({"key":"a"}), json!({"key":"b"}), json!({"key":"c"})];
        let state = audit_sources_start(false, &sites);
        assert_eq!(state["workers"], 3);
        assert!(audit_sources_start(true, &sites)["started"] == false);
        let results = vec![Value::Null; 3];
        let s1 = audit_sources_step(&results, 2, json!({"ok": true, "key": "c"}));
        assert_eq!(s1["auditDone"], 1);
        let s2 = audit_sources_step(arr(&s1, "results"), 0, json!({"ok": true, "key": "a"}));
        assert_eq!(s2["auditDone"], 2);
        let final_state = audit_sources_finalize(arr(&s2, "results"));
        assert_eq!(arr(&final_state, "auditResults").len(), 2);
        assert_eq!(s(&arr(&final_state, "auditResults")[0], "key"), "a");
    }

    #[test]
    fn standalone_binding_and_lan_server_lifecycle() {
        let detail = json!({"sourceKey":"s1","id":"v1"});
        let binding = prepare_standalone_playback_binding(123456, 7, "m1", &detail, Some(&json!({"key":"s1"}))).unwrap();
        assert_eq!(binding["sessionId"], "win-123456-8");
        assert_eq!(binding["session"]["historyKey"], "s1|v1");
        assert_eq!(binding["session"]["explicitReplay"], true);
        assert_eq!(binding["session"]["authorizationRef"], "ui");
        let started = start_lan_sync_server(9978, false);
        assert_eq!(started["port"], 9978);
        assert_eq!(started["discoveryWarning"], true);
        let stopped = stop_lan_sync_server(true);
        assert_eq!(stopped["leaveWatchParty"], true);
        assert_eq!(stopped["closeDiscovery"], true);
        assert_eq!(lan_sync_addresses(&["127.0.0.1".to_string(), "192.168.1.5".to_string()]), vec!["192.168.1.5".to_string()]);
    }

    #[test]
    fn cat_cookies_only_fill_blank_accounts_and_xunlei_requires_token() {
        let mut cookies = BTreeMap::new();
        cookies.insert("quark".to_string(), "ck=1".to_string());
        let mut accounts = BTreeMap::new();
        accounts.insert("quark".to_string(), json!({"cookie":"ck=old"}));
        let mut errs = Vec::new();
        assert_eq!(import_cat_cookies(&cookies, &accounts, &mut errs).len(), 1);
        accounts.insert("quark".to_string(), json!({"cookie":"ck=1"}));
        assert_eq!(import_cat_cookies(&cookies, &accounts, &mut errs).len(), 0);
        assert!(login_xunlei_with_refresh_token("", &json!({})).is_err());
        assert!(login_xunlei_with_refresh_token("rt", &json!({})).is_ok());
    }
}
