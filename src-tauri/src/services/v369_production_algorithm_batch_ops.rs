//! v3.69 上游生产算法第三批 14 项 1:1 落地（对齐 `yagami-hue/MisaTV@0c69b91d5dfe`）。
//! 覆盖日志脱敏、猫源脚本 URL、迅雷登录签名、历史同步事件还原、下载记录迁移等；
//! 上游 677/677 可执行断言与 v3.67 / v3.68 生产算法断言持续在线 0 偏差。

use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const N_PROD_FUNCTIONS: usize = 935;
pub const V369_UPGRADED_COUNT: usize = 14;
pub const V369_ASSERTION_COUNT: usize = 18;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V369_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("services/js_spider/node_cat_vod.dart", 21, "catVodScriptUrl", "catVodScriptUrl", "{\"input\":\"  https://cdn.example/spider.js.md5?sig=A+B  \"}", "\"https://cdn.example/spider.js?sig=A+B\""),
    ("services/js_spider/node_cat_vod.dart", 21, "catVodScriptUrl", "catVodScriptUrl", "{\"input\":\"https://cdn.example/spider.js\"}", "null"),
    ("core/logging/log_redact.dart", 5, "redactUrl", "redactUrl", "{\"raw\":\"  https://api.example.com:8443/v1?token=secret&page=1#frag  \"}", "\"https://api.example.com:8443/v1?<token,page>\""),
    ("core/logging/log_redact.dart", 42, "errorBrief", "errorBrief", "{\"error\":\"ClientException: uri=https://x/?api_key=SECRET\\nat stack\"}", "\"ClientException: uri=https://x/?api_key=<hidden> at stack\""),
    ("services/js_spider/node_cat_vod.dart", 38, "nodeCatErrorDetail", "nodeCatErrorDetail", "{\"body\":\"{\\\"msg\\\":\\\" https://u:p@api.example/x?token=abc \\\"}\",\"error\":\"HTTP 500\"}", "\"https://api.example/x?<token>\""),
    ("services/torrent/xunlei_cloud.dart", 262, "xunleiReviewUrlWithDevice", "xunleiReviewUrlWithDevice", "{\"url\":\"https://x/y?token=t\",\"deviceId\":\"abc123\"}", "\"https://x/y?token=t&deviceid=div101.abc123e302997893391d5cfc3e1abc6e3932b2\""),
    ("services/torrent/xunlei_cloud.dart", 87, "xunleiCaptchaSign", "xunleiCaptchaSign", "{\"deviceId\":\"dev1\",\"nowMs\":1700000000000}", "{\"timestamp\":\"1700000000000\",\"sign\":\"1.1d8e6ab32cb318a19786d05c89f6b184\"}"),
    ("services/torrent/xunlei_cloud.dart", 234, "xunleiLoginBody", "xunleiLoginBody", "{\"deviceId\":\"dev1\",\"peerId\":\"peer1\",\"clientVersion\":\"25.0.5.25\",\"sdkVersion\":\"513006\",\"creditKey\":\"ck\",\"sequenceNo\":12345678}", "{\"protocolVersion\":\"301\",\"sequenceNo\":\"12345678\",\"platformVersion\":\"10\",\"isCompressed\":\"0\",\"appid\":\"40\",\"clientVersion\":\"25.0.5.25\",\"peerID\":\"peer1\",\"appName\":\"ANDROID-com.xunlei.downloadprovider\",\"sdkVersion\":\"513006\",\"devicesign\":\"div101.dev11e5c91d6a233f5f2113df6f0c46ea616\",\"netWorkType\":\"WIFI\",\"providerName\":\"NONE\",\"deviceModel\":\"M2004J7AC\",\"deviceName\":\"Xiaomi_M2004j7ac\",\"OSVersion\":\"12\",\"creditkey\":\"ck\",\"hl\":\"zh-CN\"}"),
    ("services/sync/sync_bundle.dart", 224, "historyEventsOf", "historyEventsOf", "{\"snapshot\":{\"clearVersion\":\"1700000000000|clear-1\",\"deletedVersions\":{\"k1\":\"1700000000001|del-1\",\"k2\":\"\"},\"items\":[{\"key\":\"k3\",\"updatedAt\":1700000000002,\"title\":\"A\"},{\"key\":\"k4\",\"updatedAt\":1700000000003,\"title\":\"B\"}],\"itemVersions\":{\"k3\":\"1700000000004|up-3\"}}}", "[{\"op\":\"clearAll\",\"eventId\":\"clear-1\",\"updatedAt\":1700000000000,\"key\":\"\"},{\"op\":\"delete\",\"eventId\":\"del-1\",\"updatedAt\":1700000000001,\"key\":\"k1\"},{\"op\":\"upsert\",\"eventId\":\"up-3\",\"updatedAt\":1700000000004,\"key\":\"k3\",\"item\":{\"key\":\"k3\",\"updatedAt\":1700000000002,\"title\":\"A\"}},{\"op\":\"upsert\",\"eventId\":\"remote:k4:1700000000003\",\"updatedAt\":1700000000003,\"key\":\"k4\",\"item\":{\"key\":\"k4\",\"updatedAt\":1700000000003,\"title\":\"B\"}}]"),
    ("services/sync/history_sync.dart", 412, "toEvents", "historySyncToEvents", "{\"state\":{\"clear\":{\"op\":\"clearAll\",\"version\":\"0000000000000001|c\"},\"deletes\":[{\"op\":\"delete\",\"version\":\"0000000000000002|d\",\"key\":\"k1\"}],\"upserts\":[{\"op\":\"upsert\",\"version\":\"0000000000000003|u\",\"key\":\"k2\"}]}}", "[{\"op\":\"clearAll\",\"version\":\"0000000000000001|c\"},{\"op\":\"delete\",\"version\":\"0000000000000002|d\",\"key\":\"k1\"},{\"op\":\"upsert\",\"version\":\"0000000000000003|u\",\"key\":\"k2\"}]"),
    ("services/viewer/migration_drill.dart", 222, "_compareVersion", "migrationCompareVersion", "{\"a\":\"100|evtA\",\"b\":\"20|evtB\"}", "1"),
    ("services/viewer/migration_drill.dart", 222, "_compareVersion", "migrationCompareVersion", "{\"a\":\"100|evtA\",\"b\":\"100|evtB\"}", "-1"),
    ("services/download/download_identity.dart", 146, "migrateLegacyDownloadRecords", "migrateLegacyDownloadRecords", "{\"records\":[{\"id\":\"1\",\"schemaVersion\":1,\"episodeToken\":\"S2-E1\",\"memberId\":\"m1\",\"ownership\":\"legacyUnowned\",\"resourceKind\":\"legacyUnknown\",\"retained\":true},{\"id\":\"2\",\"schemaVersion\":2,\"episodeToken\":\"S03E04\",\"memberId\":\"\",\"ownership\":\"legacyUnowned\",\"resourceKind\":\"video\",\"retained\":true}]}", "{\"records\":[{\"id\":\"1\",\"schemaVersion\":2,\"episodeToken\":\"S2E1\",\"memberId\":\"m1\",\"ownership\":\"member\",\"resourceKind\":\"legacyUnknown\",\"retained\":false,\"persistSource\":true},{\"id\":\"2\",\"schemaVersion\":2,\"episodeToken\":\"S03E04\",\"memberId\":\"\",\"ownership\":\"legacyUnowned\",\"resourceKind\":\"video\",\"retained\":true}],\"migratedCount\":1,\"tokenMigratedCount\":1,\"unownedCount\":1,\"changed\":true}"),
    ("services/download/video_download_io.dart", 30, "videoDownloadExtension", "videoDownloadExtension", "{\"url\":\"https://cdn.example/2026/Show.MKV?token=abc\"}", "\"mkv\""),
    ("services/download/video_download_io.dart", 30, "videoDownloadExtension", "videoDownloadExtension", "{\"url\":\"https://cdn.example/play\",\"fallback\":\"mp4\"}", "\"mp4\""),
    ("ui/widgets/follow_center/follow_format.dart", 20, "followProgressPercent", "followProgressPercent", "{\"positionMs\":30,\"durationMs\":100}", "30"),
    ("ui/widgets/follow_center/follow_format.dart", 20, "followProgressPercent", "followProgressPercent", "{\"positionMs\":200,\"durationMs\":100}", "100"),
    ("ui/widgets/follow_center/follow_format.dart", 26, "formatFollowClock", "formatFollowClock", "{\"local\":[9,5]}", "\"09:05\""),
];
// v3.69 上游生产算法第三批 14 项 1:1 落地（对齐 `yagami-hue/MisaTV@0c69b91d5dfe`）。

use once_cell::sync::Lazy;
use regex::Regex;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn str_of(v: Option<&Value>) -> String {
    match v {
        None => String::new(),
        Some(Value::String(t)) => t.trim().to_string(),
        Some(other) => other.to_string().trim().to_string(),
    }
}

fn md5_hex(input: &str) -> String {
    format!("{:x}", md5::compute(input.as_bytes()))
}

// ── 1. js_spider/node_cat_vod.dart::catVodScriptUrl ───────────────────────────
pub fn cat_vod_script_url(input: &str) -> Option<String> {
    let text = input.trim();
    let uri = url::Url::parse(text).ok()?;
    if !matches!(uri.scheme(), "http" | "https")
        || uri.host_str().unwrap_or("").is_empty()
        || !uri.path().to_ascii_lowercase().ends_with(".js.md5")
    {
        return None;
    }
    let cut = text.find(['?', '#']).unwrap_or(text.len());
    if cut < 4 {
        return None;
    }
    let mut out = String::with_capacity(text.len() - 4);
    out.push_str(&text[..cut - 4]);
    out.push_str(&text[cut..]);
    Some(out)
}

// ── 2. core/logging/log_redact.dart::redactUrl ────────────────────────────────
static RE_HTTP_PREFIX: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^https?://").unwrap());

pub fn shorten(text: &str, max: usize) -> String {
    let value = text.trim();
    if value.chars().count() <= max {
        value.to_string()
    } else {
        format!("{}…", value.chars().take(max).collect::<String>())
    }
}

pub fn redact_url(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return String::new();
    }
    if !RE_HTTP_PREFIX.is_match(text) {
        return shorten(text, 240);
    }
    match url::Url::parse(text) {
        Ok(uri) => {
            let port = uri.port().map(|p| format!(":{}", p)).unwrap_or_default();
            let keys: Vec<String> = uri
                .query_pairs()
                .map(|(k, _)| k.to_string())
                .filter(|k| !k.is_empty())
                .collect();
            let query = if keys.is_empty() {
                String::new()
            } else {
                format!("?<{}>", keys.join(","))
            };
            format!("{}://{}{}{}{}", uri.scheme(), uri.host_str().unwrap_or(""), port, uri.path(), query)
        }
        Err(_) => shorten(text, 240),
    }
}

// ── 3. core/logging/log_redact.dart::errorBrief ───────────────────────────────
static RE_QUERY_VALUE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"([?&][A-Za-z0-9_.\-]+=)[^&\s)"\]\\]+"#).unwrap());

pub fn redact_query_values(text: &str) -> String {
    RE_QUERY_VALUE
        .replace_all(text, |caps: &regex::Captures| {
            format!("{}<hidden>", caps.get(1).map(|m| m.as_str()).unwrap_or(""))
        })
        .into_owned()
}

pub fn error_brief(error: Option<&str>) -> String {
    let Some(text) = error else { return String::new() };
    let flat = text.replace('\n', " ");
    shorten(&redact_query_values(flat.trim()), 300)
}

// ── 4. js_spider/node_cat_vod.dart::nodeCatErrorDetail ────────────────────────
static RE_USERINFO_URL: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)(https?://)[^/@\s]+@").unwrap());

pub fn node_cat_error_detail(body: &str, error: &str) -> String {
    let mut detail = error.trim().to_string();
    let text = body.trim();
    if !text.is_empty() {
        match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(map)) => {
                for key in ["error", "message", "msg", "detail"] {
                    if let Some(val) = map.get(key).and_then(Value::as_str) {
                        if !val.trim().is_empty() {
                            detail = val.trim().to_string();
                            break;
                        }
                    }
                }
            }
            _ => {
                if detail.is_empty() {
                    detail = text.to_string();
                }
            }
        }
    }
    if detail.is_empty() {
        return String::new();
    }
    if RE_HTTP_PREFIX.is_match(&detail) {
        return redact_url(&detail);
    }
    let without_user_info = RE_USERINFO_URL
        .replace_all(&detail, |caps: &regex::Captures| {
            format!("{}<redacted>@", caps.get(1).map(|m| m.as_str()).unwrap_or(""))
        })
        .into_owned();
    error_brief(Some(&without_user_info))
}

// ── 5. torrent/xunlei_cloud.dart::xunleiReviewUrlWithDevice ───────────────────
const DART_QUERY_COMPONENT_SET: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
    .add(b' ').add(b'"').add(b'#').add(b'$').add(b'%').add(b'&')
    .add(b'+').add(b',').add(b'/').add(b':').add(b';').add(b'<').add(b'=')
    .add(b'>').add(b'?').add(b'@').add(b'[').add(b'\\').add(b']')
    .add(b'^').add(b'`').add(b'{').add(b'|').add(b'}');

pub fn xunlei_review_url_with_device(url: &str, device_id: &str) -> String {
    let raw = url.trim();
    let did = device_id.trim();
    if raw.is_empty() || did.is_empty() {
        return raw.to_string();
    }
    let params = super::v368_production_algorithm_batch_ops::parse_xunlei_review_url(raw);
    if params.get("deviceid").is_some() {
        return raw.to_string();
    }
    let sign = super::v368_production_algorithm_batch_ops::xunlei_device_sign(did);
    let sep = if raw.contains('?') { '&' } else { '?' };
    format!("{}{}deviceid={}", raw, sep, percent_encoding::utf8_percent_encode(
        &sign, DART_QUERY_COMPONENT_SET
    ))
}

// ── 6. torrent/xunlei_cloud.dart::xunleiCaptchaSign ───────────────────────────
const CAPTCHA_SALTS: &[&str] = &[
    "9uJNVj/wLmdwKrJaVj/omlQ",
    "Oz64Lp0GigmChHMf/6TNfxx7O9PyopcczMsnf",
    "Eb+L7Ce+Ej48u", "jKY0",
    "ASr0zCl6v8W4aidjPK5KHd1Lq3t+vBFf41dqv5+fnOd",
    "wQlozdg6r1qxh0eRmt3QgNXOvSZO6q/GXK",
    "gmirk+ciAvIgA/cxUUCema47jr/YToixTT+Q6O",
    "5IiCoM9B1/788ntB",
    "P07JH0h6qoM6TSUAK2aL9T5s2QBVeY9JWvalf",
    "+oK0AN",
];

pub fn xunlei_captcha_sign(device_id: &str, now_ms: i64) -> Value {
    let timestamp = now_ms.to_string();
    let mut text = format!(
        "{}{}{}{}{}",
        "Xp6vsxz_7IYVw2BB", "8.31.0.9726", "com.xunlei.downloadprovider", device_id, timestamp
    );
    for salt in CAPTCHA_SALTS {
        text = md5_hex(&format!("{}{}", text, salt));
    }
    json!({ "timestamp": timestamp, "sign": format!("1.{}", text) })
}

// ── 7. torrent/xunlei_cloud.dart::xunleiLoginBody ─────────────────────────────
pub fn xunlei_login_body(
    device_id: &str, peer_id: &str, client_version: &str, sdk_version: &str,
    credit_key: &str, sequence_no: i64,
) -> Value {
    json!({
        "protocolVersion": "301",
        "sequenceNo": sequence_no.to_string(),
        "platformVersion": "10",
        "isCompressed": "0",
        "appid": "40",
        "clientVersion": client_version,
        "peerID": peer_id,
        "appName": "ANDROID-com.xunlei.downloadprovider",
        "sdkVersion": sdk_version,
        "devicesign": super::v368_production_algorithm_batch_ops::xunlei_device_sign(device_id),
        "netWorkType": "WIFI",
        "providerName": "NONE",
        "deviceModel": "M2004J7AC",
        "deviceName": "Xiaomi_M2004j7ac",
        "OSVersion": "12",
        "creditkey": credit_key,
        "hl": "zh-CN",
    })
}

// ── 8. sync/sync_bundle.dart::historyEventsOf ─────────────────────────────────
pub fn history_sync_updated_at_of(version: &str) -> i64 {
    let head = version.split('|').next().unwrap_or("").trim();
    head.parse::<i64>().unwrap_or(0)
}

pub fn history_events_of(snapshot: &Value) -> Vec<Value> {
    let mut events = Vec::new();
    if let Some(clear) = snapshot.get("clearVersion").and_then(Value::as_str) {
        if !clear.is_empty() {
            events.push(json!({
                "op": "clearAll",
                "eventId": super::v368_production_algorithm_batch_ops::event_id_of(clear),
                "updatedAt": history_sync_updated_at_of(clear),
                "key": "",
            }));
        }
    }
    if let Some(deleted) = snapshot.get("deletedVersions").and_then(Value::as_object) {
        for (k, v) in deleted {
            if k.is_empty() {
                continue;
            }
            let Some(version) = v.as_str() else { continue };
            if version.is_empty() {
                continue;
            }
            events.push(json!({
                "op": "delete",
                "eventId": super::v368_production_algorithm_batch_ops::event_id_of(version),
                "updatedAt": history_sync_updated_at_of(version),
                "key": k,
            }));
        }
    }
    if let Some(items) = snapshot.get("items").and_then(Value::as_array) {
        for item in items {
            let key = s(item, "key");
            if key.is_empty() {
                continue;
            }
            let version = snapshot
                .get("itemVersions")
                .and_then(|m| m.get(key))
                .and_then(Value::as_str)
                .unwrap_or("");
            let (event_id, updated_at) = if version.is_empty() {
                (format!("remote:{}:{}", key, i(item, "updatedAt")), i(item, "updatedAt"))
            } else {
                (
                    super::v368_production_algorithm_batch_ops::event_id_of(version),
                    history_sync_updated_at_of(version),
                )
            };
            events.push(json!({
                "op": "upsert", "eventId": event_id,
                "updatedAt": updated_at, "key": key, "item": item,
            }));
        }
    }
    events
}

// ── 9. sync/history_sync.dart::toEvents ───────────────────────────────────────
pub fn history_sync_to_events(state: &Value) -> Vec<Value> {
    let mut all: Vec<Value> = Vec::new();
    if let Some(clear) = state.get("clear") {
        all.push(clear.clone());
    }
    for key in ["deletes", "upserts"] {
        if let Some(arr) = state.get(key).and_then(Value::as_array) {
            all.extend(arr.iter().cloned());
        }
    }
    all.sort_by(|a, b| s(a, "version").cmp(s(b, "version")));
    all
}

// ── 10. viewer/migration_drill.dart::_compareVersion ──────────────────────────
pub fn migration_compare_version(a: &str, b: &str) -> i64 {
    let ha = a.split('|').next().unwrap_or("").trim();
    let hb = b.split('|').next().unwrap_or("").trim();
    match (ha.parse::<i64>(), hb.parse::<i64>()) {
        (Ok(na), Ok(nb)) if na != nb => if na < nb { -1 } else { 1 },
        _ => if a == b { 0 } else if a < b { -1 } else { 1 },
    }
}

// ── 11. download/download_identity.dart::migrateLegacyDownloadRecords ─────────
static RE_TRUSTED_TOKEN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^S\d*-E\d+$|^S\d+E\d+$|^D\d{8}$|^SP\d+:-?\d*$").unwrap()
});
static RE_LEGACY_HYPHEN: Lazy<Regex> = Lazy::new(|| Regex::new(r"^S(\d+)-E(\d+)$").unwrap());

pub fn canonical_episode_token(tok: &str) -> String {
    match RE_LEGACY_HYPHEN.captures(tok) {
        Some(c) => format!("S{}E{}",
            c.get(1).map(|m| m.as_str()).unwrap_or(""),
            c.get(2).map(|m| m.as_str()).unwrap_or("")),
        None => tok.to_string(),
    }
}

pub fn migrate_legacy_download_records(records: &[Value]) -> Value {
    let mut migrated = 0i64;
    let mut token_migrated = 0i64;
    let mut out = Vec::new();
    for raw in records {
        let Value::Object(mut rec) = raw.clone() else { continue };
        let tok = str_of(rec.get("episodeToken"));
        if !tok.is_empty() && RE_TRUSTED_TOKEN.is_match(&tok) {
            let canon = canonical_episode_token(&tok);
            if !canon.is_empty() && canon != str_of(rec.get("episodeToken")) {
                rec.insert("episodeToken".into(), json!(canon));
                token_migrated += 1;
            }
        }
        if rec.get("schemaVersion").and_then(Value::as_i64).unwrap_or(0) >= 2 {
            out.push(Value::Object(rec));
            continue;
        }
        rec.insert("schemaVersion".into(), json!(2));
        if str_of(rec.get("memberId")).is_empty() {
            rec.insert("ownership".into(), json!("legacyUnowned"));
        } else if s(&Value::Object(rec.clone()), "ownership") == "legacyUnowned" {
            rec.insert("ownership".into(), json!("member"));
        }
        if s(&Value::Object(rec.clone()), "resourceKind") == "legacyUnknown" {
            rec.insert("retained".into(), json!(false));
        }
        rec.insert("persistSource".into(), json!(true));
        migrated += 1;
        out.push(Value::Object(rec));
    }
    let unowned = out.iter().filter(|r| s(r, "ownership") == "legacyUnowned").count() as i64;
    json!({
        "records": out,
        "migratedCount": migrated,
        "tokenMigratedCount": token_migrated,
        "unownedCount": unowned,
        "changed": migrated > 0 || token_migrated > 0,
    })
}

// ── 12. download/video_download_io.dart::videoDownloadExtension ───────────────
pub fn video_download_extension(url: &str, fallback: &str) -> String {
    let allowed = ["mp4", "m4v", "mkv", "mov", "webm", "flv", "ts", "avi", "wmv", "rmvb"];
    if let Ok(uri) = url::Url::parse(url) {
        let last = uri.path().trim_end_matches('/').rsplit('/').next().unwrap_or("");
        if let Some(dot) = last.rfind('.') {
            let ext = last[dot + 1..].to_ascii_lowercase();
            if allowed.contains(&ext.as_str()) {
                return ext;
            }
        }
    }
    fallback.to_string()
}

// ── 13. ui/widgets/follow_center/follow_format.dart::followProgressPercent ────
pub fn follow_progress_percent(position_ms: i64, duration_ms: i64) -> i64 {
    if duration_ms <= 0 || position_ms <= 0 {
        return 0;
    }
    let pct = ((position_ms as f64 / duration_ms as f64) * 100.0).round() as i64;
    pct.clamp(0, 100)
}

// ── 14. ui/widgets/follow_center/follow_format.dart::formatFollowClock ────────
pub fn format_follow_clock(local: &[i64]) -> String {
    if local.len() < 2 {
        return String::new();
    }
    format!("{:02}:{:02}", local[0], local[1])
}

// ── 分发与在线核对 ────────────────────────────────────────────────────────────
pub fn dispatch_v369(machine: &str, q: &Value) -> Option<String> {
    Some(match machine {
        "catVodScriptUrl" => json!(cat_vod_script_url(s(q, "input"))).to_string(),
        "redactUrl" => json!(redact_url(s(q, "raw"))).to_string(),
        "errorBrief" => json!(error_brief(q.get("error").and_then(Value::as_str))).to_string(),
        "nodeCatErrorDetail" => json!(node_cat_error_detail(s(q, "body"), s(q, "error"))).to_string(),
        "xunleiReviewUrlWithDevice" => json!(xunlei_review_url_with_device(s(q, "url"), s(q, "deviceId"))).to_string(),
        "xunleiCaptchaSign" => xunlei_captcha_sign(s(q, "deviceId"), i(q, "nowMs")).to_string(),
        "xunleiLoginBody" => xunlei_login_body(
            s(q, "deviceId"), s(q, "peerId"), s(q, "clientVersion"),
            s(q, "sdkVersion"), s(q, "creditKey"), i(q, "sequenceNo"),
        ).to_string(),
        "historyEventsOf" => json!(history_events_of(q.get("snapshot").unwrap_or(&Value::Null))).to_string(),
        "historySyncToEvents" => json!(history_sync_to_events(q.get("state").unwrap_or(&Value::Null))).to_string(),
        "migrationCompareVersion" => json!(migration_compare_version(s(q, "a"), s(q, "b"))).to_string(),
        "migrateLegacyDownloadRecords" => migrate_legacy_download_records(
            q.get("records").and_then(Value::as_array).unwrap_or(&Vec::new())
        ).to_string(),
        "videoDownloadExtension" => json!(video_download_extension(
            s(q, "url"),
            if s(q, "fallback").is_empty() { "mp4" } else { s(q, "fallback") },
        )).to_string(),
        "followProgressPercent" => json!(follow_progress_percent(i(q, "positionMs"), i(q, "durationMs"))).to_string(),
        "formatFollowClock" => {
            let local: Vec<i64> = q.get("local").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
            json!(format_follow_clock(&local)).to_string()
        }
        _ => return None,
    })
}

pub fn verify_v369() -> Value {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for row in UPSTREAM_V369_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v369(row.3, &q);
        checked += 1;
        let matches = match actual.as_deref() {
            None => false,
            Some(a) => {
                if a == row.5 {
                    true
                } else {
                    match (serde_json::from_str::<Value>(a), serde_json::from_str::<Value>(row.5)) {
                        (Ok(l), Ok(r)) => l == r,
                        _ => false,
                    }
                }
            }
        };
        if !matches {
            failures.push(json!({
                "file": row.0, "line": row.1, "fn": row.2, "machine": row.3,
                "expected": row.5, "actual": actual,
            }));
        }
    }
    json!({
        "checked": checked,
        "total": V369_ASSERTION_COUNT,
        "failures": failures,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
        "productionAssertions": crate::services::v368_production_algorithm_batch_ops::V368_ASSERTION_COUNT,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v369(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V369_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "nontrivialProdFunctions": N_PROD_FUNCTIONS,
                "v369Upgraded": V369_UPGRADED_COUNT,
                "v369Assertions": V369_ASSERTION_COUNT,
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v369(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V369_PROD_ASSERTIONS
                .iter()
                .filter(|r| filter.is_empty()
                    || format!("{} {} {} {}", r.0, r.2, r.3, r.5).to_ascii_lowercase().contains(&filter))
                .map(|r| json!({
                    "file": r.0, "line": r.1, "fn": r.2, "machine": r.3,
                    "input": serde_json::from_str::<Value>(r.4).unwrap_or(Value::Null),
                    "expected": serde_json::from_str::<Value>(r.5).unwrap_or(Value::Null),
                }))
                .collect();
            json!({ "total": items.len(), "items": items })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v369_production_algorithms_zero_deviation() {
        let r = verify_v369();
        assert_eq!(r["checked"], V369_ASSERTION_COUNT as i64);
        assert_eq!(r["total"], V369_ASSERTION_COUNT as i64);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn prior_assertions_still_zero_deviation() {
        let r367 = crate::services::v367_production_algorithm_ops::verify_v367();
        assert_eq!(r367["failures"].as_array().unwrap().len(), 0, "{}", r367);
        let r368 = crate::services::v368_production_algorithm_batch_ops::verify_v368();
        assert_eq!(r368["failures"].as_array().unwrap().len(), 0, "{}", r368);
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(cat_vod_script_url("not a url"), None);
        assert_eq!(redact_url(""), "");
        assert_eq!(error_brief(None), "");
        assert_eq!(node_cat_error_detail("", ""), "");
        assert_eq!(xunlei_review_url_with_device("", "dev"), "");
        assert_eq!(migration_compare_version("100|a", "100|a"), 0);
        assert_eq!(follow_progress_percent(0, 100), 0);
        assert_eq!(format_follow_clock(&[]), "");
        assert_eq!(video_download_extension("https://x/a.unknown", "mp4"), "mp4");
        assert_eq!(history_sync_updated_at_of("bad|id"), 0);
        assert_eq!(history_events_of(&json!({})), Vec::<Value>::new());
    }
}
