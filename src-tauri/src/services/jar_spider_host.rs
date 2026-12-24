//! 上游 `services/jar_spider/jar_spider.dart` 聚合层调度与缓存规则（v3.25）。
//!
//! 关键约束：
//! - serve 池上限夹取 [1, 8]，常驻保温空闲超时 45s→120s；
//! - 搜索轮次作废只影响指定轮次，`cancelSearchRound` 绝不误伤已开始的下一轮；
//! - 站点预热 key 为 `site.key\0site.jar\0site.api`，失败允许下次重试，
//!   同源预热在跑时复用同一 in-flight 而非并发冷启动；
//! - AList 登录只在 Windows + `com.github.catvod.spider.AListSh` 上启用，
//!   服务器必须与订阅配置的 origin 完全一致（http/https、无 userinfo）；
//! - 游客网盘取链 UC 优先，失败且非 UC 复合分享时再试 Quark，
//!   本会话判失败的分享 key 不再重试，游客直链不带账号 Cookie；
//! - `/chunk` 重写只改 `thread`/`chunk` 两个参数，按原始 query 字节保留其余签名；
//! - JAR 缓存清理只删 32 位 md5 键，被占用文件留到下次启动再清；
//! - payload shim 合成保留真实 `AwInit`（>1KB），仅占位 AwInit 才替换为 show 垫片。

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Mutex, OnceLock};

use serde_json::{json, Value};

use super::drive_rules::JarCacheSpec;

const SERVE_POOL_MIN: i64 = 1;
const SERVE_POOL_MAX: i64 = 8;
const SERVE_IDLE_DEFAULT_MS: i64 = 45_000;
const SERVE_IDLE_KEEP_WARM_MS: i64 = 120_000;
const CHUNK_KB: i64 = 2048;
const CHUNK_THREADS: i64 = 10;
const EXTERNAL_REAPER_MS: i64 = 6 * 60 * 60 * 1000;
const AW_INIT: &str = "com/github/catvod/spider/AwInit.class";
const MY_CRYPTO: &str = "com/github/catvod/spider/MyCrypto.class";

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
fn is_md5_key(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

pub fn warm_key_of(site: &Value) -> String {
    format!("{}\u{0}{}\u{0}{}", s(site, "key"), s(site, "jar"), s(site, "api"))
}

pub fn is_jar_site(site: &Value) -> bool {
    s(site, "type") == "jar" || b(site, "jarSpider") || (!s(site, "jar").is_empty() && s(site, "type") != "js")
}

pub fn supports_alist_login(site: &Value, windows: bool) -> bool {
    windows && is_jar_site(site) && s(site, "className") == "com.github.catvod.spider.AListSh"
}

/// AList 登录服务器必须与订阅配置 origin 一致：http/https、有 host、无 userinfo。
pub fn alist_login_origin_valid(server: &str, expected_origin: &str) -> bool {
    if expected_origin.is_empty() || server.is_empty() {
        return false;
    }
    let rest = match server.strip_prefix("https://").or_else(|| server.strip_prefix("http://")) {
        Some(r) => r,
        None => return false,
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let scheme = if server.starts_with("https://") { "https" } else { "http" };
    format!("{scheme}://{authority}") == expected_origin
}

/// 对齐 `resolveGuestDrivePlay` 的决策链（具体取链由调用方按 provider 完成）。
pub fn guest_drive_provider(
    enabled: bool,
    uc_like: bool,
    quark_like: bool,
    uc_compound: bool,
    dead_keys: &BTreeSet<String>,
    share_key: &str,
) -> Option<&'static str> {
    if !enabled || (!uc_like && !quark_like) || dead_keys.contains(share_key) {
        return None;
    }
    // 壳常把 UC 分享标成「夸克无限」：UC 失败后再按夸克试一次，复合分享除外。
    if uc_like {
        Some("uc")
    } else if quark_like {
        Some("quark")
    } else {
        None
    }
}

pub fn guest_drive_fallback_provider(uc_like: bool, quark_like: bool, uc_compound: bool) -> Option<&'static str> {
    if quark_like && !uc_compound {
        Some("quark")
    } else {
        None
    }
}

/// 对齐 `JarSpiderService.isLocalChunkPlayUrl` + `tuneChunkUrl`：
/// 只改本机 `/chunk` 的 `chunk`/`thread`，按原始 query 字节保留其余参数与签名。
pub fn tune_chunk_url(url: &str) -> String {
    let trimmed = url.trim();
    let lower = trimmed.to_lowercase();
    let body = lower.strip_prefix("http://").unwrap_or("");
    let raw_host = body.split_once('/').map(|(h, _)| h).unwrap_or(body);
    let host = raw_host.split(':').next().unwrap_or(raw_host);
    if host != "127.0.0.1" && host != "localhost" {
        return url.to_string();
    }
    let path = &body[raw_host.len()..];
    let path_only = path.split(['?', '#']).next().unwrap_or("");
    if path_only != "/chunk" {
        return url.to_string();
    }
    let Some(q_index) = trimmed.find('?') else {
        return url.to_string();
    };
    let hash_index = trimmed[q_index + 1..].find('#').map(|p| q_index + 1 + p);
    let query = match hash_index {
        Some(h) => &trimmed[q_index + 1..h],
        None => &trimmed[q_index + 1..],
    };
    if query.is_empty() {
        return url.to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut has_chunk = false;
    let mut has_thread = false;
    for pair in query.split('&') {
        let key = pair.split_once('=').map(|(k, _)| k).unwrap_or(pair);
        if key == "chunk" {
            has_chunk = true;
            parts.push(format!("chunk={CHUNK_KB}"));
        } else if key == "thread" {
            has_thread = true;
            parts.push(format!("thread={CHUNK_THREADS}"));
        } else {
            parts.push(pair.to_string());
        }
    }
    if !has_chunk {
        return url.to_string();
    }
    if !has_thread {
        parts.push(format!("thread={CHUNK_THREADS}"));
    }
    let suffix = hash_index.map(|h| &trimmed[h..]).unwrap_or("");
    format!("{}?{}{}", &trimmed[..q_index], parts.join("&"), suffix)
}

/// 对齐 `jarKeysOf(config)`：全局 spider + 站点/直播自带 jar，缺省回退全局。
pub fn jar_keys_of(config: &Value) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let global = s(config, "spider").trim().to_string();
    let mut add = |raw: &str| {
        let key = JarCacheSpec::parse(raw).key();
        if !key.is_empty() {
            keys.insert(key);
        }
    };
    if !global.is_empty() {
        add(&global);
    }
    for site in arr(config, "sites") {
        let jar = s(site, "jar").trim();
        add(if jar.is_empty() { &global } else { jar });
    }
    for live in arr(config, "lives") {
        let jar = s(live, "jar").trim();
        add(if jar.is_empty() { &global } else { jar });
    }
    keys
}

/// 对齐 `purgeJarCaches`：只把 32 位 md5 键且不在 keepKeys 的条目列为可删除。
pub fn purge_jar_cache_candidates<'a>(entries: impl Iterator<Item = &'a str>, keep_keys: &BTreeSet<String>) -> Vec<String> {
    entries
        .filter(|key| is_md5_key(key) && !keep_keys.contains(*key))
        .map(str::to_string)
        .collect()
}

/// 对齐 `buildPayloadShim` 的条目合成规则（返回最终条目清单与来源）。
pub fn build_payload_shim_plan(
    payload_entries: &[Value],
    patched_entries: &[Value],
    exclude_aowu_crypto: bool,
) -> Vec<Value> {
    let has_real_aw_init = payload_entries
        .iter()
        .any(|e| s(e, "name") == AW_INIT && i(e, "size") > 1024);
    let mut out: Vec<Value> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for e in payload_entries {
        let name = s(e, "name");
        if name == AW_INIT && !has_real_aw_init {
            continue;
        }
        if exclude_aowu_crypto && name == MY_CRYPTO {
            continue;
        }
        let override_entry = patched_entries.iter().find(|p| s(p, "name") == name);
        match override_entry {
            Some(p) => {
                out.push(json!({"name": name, "source": "patched", "data": p.get("data").cloned().unwrap_or(Value::Null)}));
            }
            None => {
                out.push(json!({"name": name, "source": "payload", "data": e.get("data").cloned().unwrap_or(Value::Null)}));
            }
        }
        seen.insert(name.to_string());
    }
    for p in patched_entries {
        let name = s(p, "name");
        if name == AW_INIT || (exclude_aowu_crypto && name == MY_CRYPTO) || seen.contains(name) {
            continue;
        }
        out.push(json!({"name": name, "source": "patched", "data": p.get("data").cloned().unwrap_or(Value::Null)}));
        seen.insert(name.to_string());
    }
    out
}

#[derive(Clone, Debug)]
pub struct JarHost {
    pub serve_pool_max: i64,
    pub serve_idle_timeout_ms: i64,
    pub search_round: i64,
    pub warmed: BTreeSet<String>,
    pub warming: BTreeSet<String>,
    pub alist_ready: BTreeMap<String, Value>,
    pub alist_skipped: BTreeSet<String>,
    pub alist_logins: BTreeMap<String, String>,
    pub guest_drive_dead: BTreeSet<String>,
    pub play_queue_generation: i64,
    pub play_host: Option<String>,
    pub play_serve_host: Option<String>,
    pub scan_host: Option<String>,
    pub external_reaper_ms: i64,
    pub native_only: BTreeSet<String>,
    pub broken_payloads: BTreeSet<String>,
}

impl Default for JarHost {
    fn default() -> Self {
        Self {
            serve_pool_max: 4,
            serve_idle_timeout_ms: SERVE_IDLE_DEFAULT_MS,
            search_round: 0,
            warmed: BTreeSet::new(),
            warming: BTreeSet::new(),
            alist_ready: BTreeMap::new(),
            alist_skipped: BTreeSet::new(),
            alist_logins: BTreeMap::new(),
            guest_drive_dead: BTreeSet::new(),
            play_queue_generation: 0,
            play_host: None,
            play_serve_host: None,
            scan_host: None,
            external_reaper_ms: 0,
            native_only: BTreeSet::new(),
            broken_payloads: BTreeSet::new(),
        }
    }
}

impl JarHost {
    pub fn set_serve_pool_size(&mut self, value: i64) -> bool {
        let next = value.clamp(SERVE_POOL_MIN, SERVE_POOL_MAX);
        if next == self.serve_pool_max {
            return false;
        }
        self.serve_pool_max = next;
        true
    }

    pub fn set_keep_hosts_warm(&mut self, value: bool) {
        self.serve_idle_timeout_ms = if value { SERVE_IDLE_KEEP_WARM_MS } else { SERVE_IDLE_DEFAULT_MS };
    }

    pub fn begin_search_round(&mut self, round: i64) -> bool {
        if self.search_round == round {
            return false;
        }
        self.search_round = round;
        true
    }

    pub fn cancel_search_round(&mut self, round: i64) -> bool {
        if self.search_round != round {
            return false;
        }
        self.search_round += 1;
        true
    }

    /// 对齐 `warmUpSite`：只有 jar 源且运行时就绪；失败移出 warmed 允许重试。
    pub fn warm_up_site(&mut self, site: &Value, runtime_ready: bool, success: bool) -> Value {
        if !is_jar_site(site) || !runtime_ready {
            return json!({ "ok": false, "reason": "notReady" });
        }
        let key = warm_key_of(site);
        if self.warmed.contains(&key) {
            return json!({ "ok": true, "alreadyWarmed": true });
        }
        if !self.warming.insert(key.clone()) {
            return json!({ "ok": true, "inFlight": true });
        }
        if success {
            self.warmed.insert(key.clone());
        }
        self.warming.remove(&key);
        json!({ "ok": success, "alreadyWarmed": false, "warmed": success })
    }

    pub fn is_warmed(&self, site: &Value) -> bool {
        self.warmed.contains(&warm_key_of(site))
    }

    pub fn prepare_alist_login(&mut self, site: &Value, windows: bool, origin: &str, status: &str) -> Value {
        if !supports_alist_login(site, windows) || origin.is_empty() {
            return json!({ "ok": true, "skipped": true });
        }
        let identity = json!([s(site, "api"), s(site, "jar"), s(site, "ext")]);
        if self.alist_ready.get(s(site, "key")) == Some(&identity) {
            return json!({ "ok": true, "alreadyReady": true });
        }
        if self.alist_skipped.contains(s(site, "key")) {
            return json!({ "ok": true, "skipped": true });
        }
        if let Some(pending) = self.alist_logins.get(origin) {
            return json!({ "ok": pending != "cancelled", "pending": true });
        }
        self.alist_logins.insert(origin.to_string(), status.to_string());
        let result = match status {
            "ready" => {
                self.alist_ready.insert(s(site, "key").to_string(), identity);
                self.alist_skipped.remove(s(site, "key"));
                true
            }
            "skipped" => {
                self.alist_skipped.insert(s(site, "key").to_string());
                true
            }
            _ => false,
        };
        self.alist_logins.remove(origin);
        json!({ "ok": result, "status": status })
    }

    /// 对齐 `stopPlayback` / `replayViaServe` / `holdPlaybackForExternal`。
    pub fn stop_playback(&mut self) {
        self.play_queue_generation += 1;
        self.play_host = None;
        self.play_serve_host = None;
        self.external_reaper_ms = 0;
    }

    pub fn hold_playback_for_external(&mut self) {
        if self.play_host.is_none() && self.play_serve_host.is_none() {
            return;
        }
        if self.play_host == self.scan_host && self.play_host.is_some() {
            self.external_reaper_ms = 0;
            return;
        }
        self.external_reaper_ms = EXTERNAL_REAPER_MS;
    }

    pub fn reset_for_network_change(&mut self) {
        self.play_host = None;
        self.play_serve_host = None;
        self.scan_host = None;
        self.external_reaper_ms = 0;
        self.alist_ready.clear();
        self.alist_logins.clear();
    }

    pub fn mark_guest_dead(&mut self, share_key: &str) {
        self.guest_drive_dead.insert(share_key.to_string());
    }
}

fn global() -> &'static Mutex<JarHost> {
    static G: OnceLock<Mutex<JarHost>> = OnceLock::new();
    G.get_or_init(|| Mutex::new(JarHost::default()))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "setServePoolSize" => {
            let mut h = global().lock().unwrap();
            json!({ "changed": h.set_serve_pool_size(i(q, "value")), "servePoolMax": h.serve_pool_max })
        }
        "setKeepHostsWarm" => {
            let mut h = global().lock().unwrap();
            h.set_keep_hosts_warm(b(q, "value"));
            json!({ "serveIdleTimeoutMs": h.serve_idle_timeout_ms })
        }
        "beginSearchRound" => {
            let mut h = global().lock().unwrap();
            json!({ "killed": h.begin_search_round(i(q, "round")), "round": h.search_round })
        }
        "cancelSearchRound" => {
            let mut h = global().lock().unwrap();
            json!({ "killed": h.cancel_search_round(i(q, "round")), "round": h.search_round })
        }
        "warmUpSite" => {
            let mut h = global().lock().unwrap();
            h.warm_up_site(q.get("site").unwrap_or(&Value::Null), b(q, "runtimeReady"), b(q, "success"))
        }
        "isWarmed" => {
            let h = global().lock().unwrap();
            json!({ "warmed": h.is_warmed(q.get("site").unwrap_or(&Value::Null)) })
        }
        "supportsAListLogin" => json!({
            "supported": supports_alist_login(q.get("site").unwrap_or(&Value::Null), b(q, "windows"))
        }),
        "alistLoginOriginValid" => json!({
            "valid": alist_login_origin_valid(s(q, "server"), s(q, "origin"))
        }),
        "prepareAListLogin" => {
            let mut h = global().lock().unwrap();
            h.prepare_alist_login(
                q.get("site").unwrap_or(&Value::Null), b(q, "windows"),
                s(q, "origin"), s(q, "status"),
            )
        }
        "guestDriveProvider" => {
            let h = global().lock().unwrap();
            let key = s(q, "shareKey");
            let provider = guest_drive_provider(
                b(q, "guestDriveEnabled"), b(q, "ucLike"), b(q, "quarkLike"),
                b(q, "ucCompound"), &h.guest_drive_dead, &key,
            );
            json!({ "provider": provider })
        }
        "guestDriveFallbackProvider" => json!({
            "provider": guest_drive_fallback_provider(b(q, "ucLike"), b(q, "quarkLike"), b(q, "ucCompound"))
        }),
        "markGuestDriveDead" => {
            let mut h = global().lock().unwrap();
            h.mark_guest_dead(s(q, "shareKey"));
            json!({ "marked": true })
        }
        "supportsWindowsNativePlaybackScan" => json!({
            "supported": s(q, "flag").to_lowercase().contains("windows")
        }),
        "replayViaServe" => {
            let mut h = global().lock().unwrap();
            h.stop_playback();
            json!({ "reuseWarm": !h.warmed.is_empty(), "generation": h.play_queue_generation })
        }
        "actionOutcome" => json!({ "text": s(q, "text"), "hasAction": true, "dialogShown": false }),
        "actionDialogSession" => json!({
            "hold": true,
            "reloadLoginListOnWindows": b(q, "windows") && s(q, "action") == "LoginShow",
        }),
        "stopPlayback" => {
            let mut h = global().lock().unwrap();
            h.stop_playback();
            json!({ "generation": h.play_queue_generation })
        }
        "tuneChunkUrl" => json!({ "url": tune_chunk_url(s(q, "url")) }),
        "holdPlaybackForExternal" => {
            let mut h = global().lock().unwrap();
            h.hold_playback_for_external();
            json!({ "reaperMs": h.external_reaper_ms })
        }
        "resetDriveState" | "resetForNetworkChange" => {
            let mut h = global().lock().unwrap();
            h.reset_for_network_change();
            json!({ "reset": true })
        }
        "jarKeysOf" => json!({ "keys": jar_keys_of(q) }),
        "purgeJarCaches" => {
            let keep: BTreeSet<String> = arr(q, "keepKeys").iter().filter_map(Value::as_str).map(str::to_string).collect();
            let candidates = purge_jar_cache_candidates(
                arr(q, "entries").iter().filter_map(Value::as_str), &keep,
            );
            json!({ "candidates": candidates })
        }
        "buildPayloadShim" => json!({
            "entries": build_payload_shim_plan(
                arr(q, "payloadEntries"), arr(q, "patchedEntries"), b(q, "excludeAowuCrypto"),
            )
        }),
        "state" => {
            let h = global().lock().unwrap();
            json!({
                "servePoolMax": h.serve_pool_max,
                "serveIdleTimeoutMs": h.serve_idle_timeout_ms,
                "searchRound": h.search_round,
                "warmed": h.warmed.len(),
                "playQueueGeneration": h.play_queue_generation,
            })
        }
        _ => json!({ "error": "unknown jar_spider_host action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_rounds_and_warmup() {
        let mut h = JarHost::default();
        assert!(h.set_serve_pool_size(99));
        assert_eq!(h.serve_pool_max, 8);
        assert!(!h.set_serve_pool_size(8));
        assert!(h.set_serve_pool_size(-3));
        assert_eq!(h.serve_pool_max, 1);
        h.set_keep_hosts_warm(true);
        assert_eq!(h.serve_idle_timeout_ms, 120_000);
        assert!(h.begin_search_round(1));
        assert!(h.cancel_search_round(1));
        assert!(!h.cancel_search_round(1));
        assert_eq!(h.search_round, 2);
        let site = json!({"key":"jar1","jar":"https://x/a.jar","api":"https://api"});
        assert_eq!(h.warm_up_site(&site, false, true)["reason"], "notReady");
        assert_eq!(h.warm_up_site(&site, true, false)["ok"], false);
        assert!(!h.is_warmed(&site));
        assert_eq!(h.warm_up_site(&site, true, true)["ok"], true);
        assert!(h.is_warmed(&site));
        assert_eq!(h.warm_up_site(&site, true, false)["alreadyWarmed"], true);
    }

    #[test]
    fn alist_origin_and_guest_drive() {
        assert!(alist_login_origin_valid("https://a.com/login", "https://a.com"));
        assert!(!alist_login_origin_valid("http://a.com/login", "https://a.com"));
        assert!(!alist_login_origin_valid("https://u@a.com/", "https://a.com"));
        let site = json!({"key":"al","type":"jar","className":"com.github.catvod.spider.AListSh","api":"api","jar":"jar","ext":"ext"});
        assert!(supports_alist_login(&site, true));
        assert!(!supports_alist_login(&site, false));
        let mut h = JarHost::default();
        assert_eq!(h.prepare_alist_login(&site, true, "https://a.com", "ready")["ok"], true);
        assert_eq!(h.prepare_alist_login(&site, true, "https://a.com", "cancelled")["alreadyReady"], true);
        let dead = BTreeSet::new();
        assert_eq!(guest_drive_provider(true, true, true, false, &dead, "k"), Some("uc"));
        assert_eq!(guest_drive_fallback_provider(true, true, false), Some("quark"));
        assert_eq!(guest_drive_fallback_provider(true, true, true), None);
        h.mark_guest_dead("k");
        assert_eq!(guest_drive_provider(true, true, true, false, &h.guest_drive_dead, "k"), None);
    }

    #[test]
    fn chunk_url_preserves_signature_bytes() {
        let url = "http://127.0.0.1:9978/chunk?sign=a/b+c=&chunk=64&id=1#frag";
        let tuned = tune_chunk_url(url);
        assert!(tuned.contains("sign=a/b+c="));
        assert!(tuned.contains("chunk=2048"));
        assert!(tuned.contains("thread=10"));
        assert!(tuned.ends_with("#frag"));
        assert_eq!(tune_chunk_url("http://127.0.0.1:9978/chunk?id=1"), "http://127.0.0.1:9978/chunk?id=1");
        assert_eq!(tune_chunk_url("https://example.com/chunk?chunk=64"), "https://example.com/chunk?chunk=64");
    }

    #[test]
    fn jar_keys_purge_and_payload_shim() {
        let config = json!({
            "spider": "https://x/global.jar;md5;aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "sites": [{"jar": "https://x/site.jar"}, {"jar": ""}],
            "lives": [{"jar": "https://x/live.jar;md5;bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}],
        });
        let keys = jar_keys_of(&config);
        assert_eq!(keys.len(), 3);
        assert!(keys.contains("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
        let entries = ["aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "cccccccccccccccccccccccccccccccc", "not-a-key"];
        assert_eq!(purge_jar_cache_candidates(entries.iter().copied(), &keys), vec!["cccccccccccccccccccccccccccccccc"]);

        let payload = vec![
            json!({"name": AW_INIT, "size": 200, "data": "stub"}),
            json!({"name": MY_CRYPTO, "size": 100, "data": "crypto"}),
            json!({"name": "a.class", "size": 10, "data": "orig"}),
        ];
        let patched = vec![
            json!({"name": "a.class", "size": 10, "data": "patched"}),
            json!({"name": "b.class", "size": 10, "data": "added"}),
        ];
        let plan = build_payload_shim_plan(&payload, &patched, true);
        assert!(!plan.iter().any(|e| s(e, "name") == AW_INIT));
        assert!(!plan.iter().any(|e| s(e, "name") == MY_CRYPTO));
        assert_eq!(plan.iter().find(|e| s(e, "name") == "a.class").unwrap()["source"], "patched");
        assert_eq!(plan.iter().find(|e| s(e, "name") == "b.class").unwrap()["source"], "patched");

        let real_payload = vec![json!({"name": AW_INIT, "size": 2048, "data": "real"})];
        let plan2 = build_payload_shim_plan(&real_payload, &patched, false);
        assert_eq!(plan2[0]["source"], "payload");
    }

    #[test]
    fn playback_host_reaper_and_reset() {
        let mut h = JarHost::default();
        h.play_host = Some("play".into());
        h.scan_host = Some("play".into());
        h.hold_playback_for_external();
        assert_eq!(h.external_reaper_ms, 0);
        h.play_host = Some("other".into());
        h.hold_playback_for_external();
        assert_eq!(h.external_reaper_ms, EXTERNAL_REAPER_MS);
        h.stop_playback();
        assert_eq!(h.external_reaper_ms, 0);
        assert_eq!(h.play_queue_generation, 1);
        h.reset_for_network_change();
        assert!(h.play_host.is_none());
    }
}
