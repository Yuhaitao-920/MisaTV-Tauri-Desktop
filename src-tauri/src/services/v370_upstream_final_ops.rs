//! v3.70 上游生产算法最终收口 15 项 1:1 落地（对齐 `yagami-hue/MisaTV@0c69b91d5dfe`）。
//! 覆盖解析服务 URL 打分/请求头提取、迅雷设备号、独立播放器载荷、Kazumi 规则、
//! 导入诊断、EPG 入口、发现页分页与拖动预览取消状态机；
//! 上游 677/677 可执行断言与 v3.67 / v3.68 / v3.69 生产算法断言持续在线 0 偏差。

use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const N_PROD_FUNCTIONS: usize = 935;
pub const V370_UPGRADED_COUNT: usize = 15;
pub const V370_ASSERTION_COUNT: usize = 40;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V370_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("services/parse/parse_service.dart", 4380, "isErrorVideoUrl", "parseServiceIsErrorVideoUrl", "{\"url\":\"https://cdn.example.com/error.MP4?x=1\"}", "true"),
    ("services/parse/parse_service.dart", 4380, "isErrorVideoUrl", "parseServiceIsErrorVideoUrl", "{\"url\":\"https://cdn.example.com/mizhicdn/video/error?id=1\"}", "true"),
    ("services/parse/parse_service.dart", 4380, "isErrorVideoUrl", "parseServiceIsErrorVideoUrl", "{\"url\":\"https://cdn.example.com/v1.m3u8\"}", "false"),
    ("services/parse/parse_service.dart", 4370, "isMediaUrl", "parseServiceIsMediaUrl", "{\"url\":\"  https://cdn.example.com/v.m3u8?token=a  \"}", "true"),
    ("services/parse/parse_service.dart", 4370, "isMediaUrl", "parseServiceIsMediaUrl", "{\"url\":\"https://cdn.example.com/page.html#top\"}", "false"),
    ("services/parse/parse_service.dart", 4370, "isMediaUrl", "parseServiceIsMediaUrl", "{\"url\":\"https://cdn.example.com/error.mp4\"}", "false"),
    ("services/parse/parse_service.dart", 230, "visit", "parseServiceCollectUrls", "{\"root\":{\"url\":\"https://cdn.example.com/v.m3u8\",\"list\":[\"//cdn.example.com/a.mp4\",\"  https://cdn.example.com/p.php?x=1  \",\"https://cdn.example.com/error.mp4\",\"not-a-url\"]}}", "[\"https://cdn.example.com/v.m3u8\",\"https://cdn.example.com/a.mp4\"]"),
    ("services/parse/parse_service.dart", 230, "visit", "parseServiceCollectUrls", "{\"root\":{\"nested\":{\"data\":{\"deep\":[{\"src\":\"https://cdn.example.com/e0.ts\"}]}},\"note\":\"bad <https://x.com/a.mp4>\"}}", "[\"https://cdn.example.com/e0.ts\"]"),
    ("services/parse/parse_service.dart", 269, "visit", "parseServiceExtractHeaders", "{\"root\":{\"a\":{\"headers\":{\"User-Agent\":\"  MisaTV/1  \",\"X-Trace\":\"drop\",\"Referer\":\" https://example.com/ \"}},\"b\":{\"header\":{\"COOKIE\":\"a=1\",\"ua\":\"\"}}}}", "{\"User-Agent\":\"MisaTV/1\",\"Referer\":\"https://example.com/\",\"COOKIE\":\"a=1\"}"),
    ("services/parse/parse_service.dart", 269, "visit", "parseServiceExtractHeaders", "{\"root\":{\"headers\":{\"X-Only\":\"nope\"}}}", "{}"),
    ("services/torrent/xunlei_cloud.dart", 70, "xunleiRandomDeviceId", "xunleiRandomDeviceId", "{\"nibbles\":\"a1b2c3d4e5f60718293a4b5c6d7e8f90\"}", "\"a1b2c3d4e5f60718293a4b5c6d7e8f90\""),
    ("services/torrent/xunlei_cloud.dart", 70, "xunleiRandomDeviceId", "xunleiRandomDeviceId", "{\"nibbles\":\"ABCDEF0123456789abcdef0123456789\"}", "\"abcdef0123456789abcdef0123456789\""),
    ("services/torrent/xunlei_cloud.dart", 70, "xunleiRandomDeviceId", "xunleiRandomDeviceId", "{\"nibbles\":\"abc\"}", "null"),
    ("services/player/player_window_session.dart", 191, "standalonePlayerPayloadPath", "standalonePlayerPayloadPath", "{\"raw\":\"  misa-player:C:\\\\MisaTV\\\\payload.json  \"}", "\"C:\\\\MisaTV\\\\payload.json\""),
    ("services/player/player_window_session.dart", 191, "standalonePlayerPayloadPath", "standalonePlayerPayloadPath", "{\"raw\":\"misa-player:   \"}", "null"),
    ("services/player/player_window_session.dart", 191, "standalonePlayerPayloadPath", "standalonePlayerPayloadPath", "{\"raw\":\"other-prefix:/tmp/payload.json\"}", "null"),
    ("services/media/local_media_service_io.dart", 97, "localMediaPlayUrl", "localMediaPlayUrl", "{\"running\":true,\"baseUrl\":\"http://127.0.0.1:8902\",\"path\":\"D:\\\\Movies\\\\a b&c.mkv\"}", "\"http://127.0.0.1:8902/media?path=D%3A%5CMovies%5Ca%20b%26c.mkv\""),
    ("services/media/local_media_service_io.dart", 97, "localMediaPlayUrl", "localMediaPlayUrl", "{\"running\":false,\"baseUrl\":\"http://127.0.0.1:8902\",\"path\":\"/v.mkv\"}", "\"\""),
    ("services/media/local_media_service_io.dart", 97, "localMediaPlayUrl", "localMediaPlayUrl", "{\"running\":true,\"baseUrl\":\"http://127.0.0.1:8902\",\"path\":\"   \"}", "\"\""),
    ("state/app_state.dart", 5453, "historyFor", "historyFor", "{\"history\":[{\"key\":\"a|1\",\"title\":\"T1\"},{\"key\":\"b|2\",\"title\":\"T2\"},{\"key\":\"a|1\",\"title\":\"T3\"}],\"sourceKey\":\"a\",\"vodId\":\"1\"}", "{\"key\":\"a|1\",\"title\":\"T1\"}"),
    ("state/app_state.dart", 5453, "historyFor", "historyFor", "{\"history\":[{\"key\":\"a|1\",\"title\":\"T1\"}],\"sourceKey\":\"a\",\"vodId\":\"9\"}", "null"),
    ("services/kazumi/kazumi_source.dart", 38, "ruleOf", "kazumiRuleOf", "{\"isKazumi\":true,\"ext\":\"{\\\"api\\\": 5, \\\"name\\\": \\\"Demo Anime\\\", \\\"version\\\": \\\"1.0\\\", \\\"baseURL\\\": \\\"https://example.com\\\", \\\"searchURL\\\": \\\"/s\\\", \\\"searchList\\\": \\\".list\\\"}\"}", "{\"api\":5,\"name\":\"Demo Anime\",\"version\":\"1.0\",\"baseUrl\":\"https://example.com\",\"searchMode\":\"xpath\",\"chapterMode\":\"api\",\"usePost\":false,\"hasSearchApi\":false,\"valid\":true,\"key\":\"kazumi_demo_anime\"}"),
    ("services/kazumi/kazumi_source.dart", 38, "ruleOf", "kazumiRuleOf", "{\"isKazumi\":true,\"ext\":\"{\\\"name\\\": \\\"API !!\\\", \\\"searchApiConfig\\\": {\\\"request\\\": {\\\"method\\\": \\\"post\\\", \\\"url\\\": \\\"https://api.example/s\\\", \\\"query\\\": {\\\"k\\\": \\\"@keyword\\\"}}}}\"}", "{\"api\":0,\"name\":\"API !!\",\"version\":\"\",\"baseUrl\":\"\",\"searchMode\":\"api\",\"chapterMode\":\"api\",\"usePost\":false,\"hasSearchApi\":true,\"valid\":true,\"key\":\"kazumi_api\"}"),
    ("services/kazumi/kazumi_source.dart", 38, "ruleOf", "kazumiRuleOf", "{\"isKazumi\":false,\"ext\":\"{\\\"name\\\":\\\"X\\\"}\"}", "null"),
    ("services/kazumi/kazumi_source.dart", 38, "ruleOf", "kazumiRuleOf", "{\"isKazumi\":true,\"ext\":\"[1,2,3]\"}", "null"),
    ("ui/pages/player/player_sheet.dart", 18, "playerSheetTvSemantics", "playerSheetTvSemantics", "{\"kMisaTv\":true,\"immersiveMode\":false}", "true"),
    ("ui/pages/player/player_sheet.dart", 18, "playerSheetTvSemantics", "playerSheetTvSemantics", "{\"kMisaTv\":false,\"immersiveMode\":true}", "true"),
    ("ui/pages/player/player_sheet.dart", 18, "playerSheetTvSemantics", "playerSheetTvSemantics", "{\"kMisaTv\":false,\"immersiveMode\":false}", "false"),
    ("ui/immersive/settings/group_content.dart", 193, "importReportGroup", "importReportGroup", "{\"items\":[{\"name\":\"a\",\"status\":\"OK\"},{\"name\":\"b\",\"status\":\"SKIP\",\"message\":\"跳过\",\"reason\":\"重复\"},{\"name\":\"c\",\"status\":\"FAIL\",\"message\":\"解析失败\"}]}", "{\"title\":\"导入诊断\",\"items\":[{\"icon\":\"remove_circle_outline\",\"title\":\"b\",\"hint\":\"跳过\",\"value\":\"重复\"},{\"icon\":\"warning_amber_rounded\",\"title\":\"c\",\"hint\":\"解析失败\",\"value\":\"FAIL\"}]}"),
    ("ui/immersive/settings/group_content.dart", 193, "importReportGroup", "importReportGroup", "{\"items\":[{\"name\":\"a\",\"status\":\"OK\"}]}", "null"),
    ("services/live/epg.dart", 371, "entryOf", "epgEntryOf", "{\"ref\":{\"tvgId\":\"cctv1\",\"tvgName\":\"CCTV-1\",\"name\":\"综合\"},\"entries\":{\"CCTV-1\":\"by-name\",\"cctv1\":\"by-id\"}}", "\"by-id\""),
    ("services/live/epg.dart", 371, "entryOf", "epgEntryOf", "{\"ref\":{\"tvgId\":\"\",\"tvgName\":\"CCTV-1\",\"name\":\"综合\"},\"entries\":{\"CCTV-1\":\"by-tvgname\"}}", "\"by-tvgname\""),
    ("services/live/epg.dart", 371, "entryOf", "epgEntryOf", "{\"ref\":{\"tvgId\":\"x\",\"tvgName\":\"y\",\"name\":\"z\"},\"entries\":{}}", "null"),
    ("services/discover/discover_service.dart", 281, "loadCategory", "exploreHasMore", "{\"start\":-5,\"respStart\":0,\"itemsLen\":20,\"total\":100,\"maxTotal\":50}", "true"),
    ("services/discover/discover_service.dart", 281, "loadCategory", "exploreHasMore", "{\"start\":0,\"respStart\":40,\"itemsLen\":10,\"total\":100,\"maxTotal\":50}", "false"),
    ("services/discover/discover_service.dart", 281, "loadCategory", "exploreHasMore", "{\"start\":0,\"respStart\":0,\"itemsLen\":0,\"total\":100,\"maxTotal\":50}", "false"),
    ("services/timeline_preview/timeline_preview_contract.dart", 52, "onCancel", "timelineCancelToken", "{\"ops\":[{\"op\":\"onCancel\",\"cb\":1},{\"op\":\"onCancel\",\"cb\":2},{\"op\":\"cancel\"},{\"op\":\"onCancel\",\"cb\":3},{\"op\":\"cancel\"}]}", "{\"cancelled\":true,\"pending\":[],\"fired\":[1,2,3]}"),
    ("services/timeline_preview/timeline_preview_contract.dart", 52, "onCancel", "timelineCancelToken", "{\"ops\":[{\"op\":\"onCancel\",\"cb\":1}]}", "{\"cancelled\":false,\"pending\":[1],\"fired\":[]}"),
    ("services/timeline_preview/timeline_preview_internals.dart", 43, "settle", "timelineSettle", "{\"completed\":false,\"events\":[{\"value\":\"body\"},{\"value\":\"timeout\"}]}", "{\"completed\":true,\"result\":\"body\"}"),
    ("services/timeline_preview/timeline_preview_internals.dart", 43, "settle", "timelineSettle", "{\"completed\":true,\"events\":[{\"value\":\"cancel\"}]}", "{\"completed\":true,\"result\":null}"),
];
// v3.70 上游生产算法最终收口 15 项 1:1 落地（对齐 `yagami-hue/MisaTV@0c69b91d5dfe`）。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::Map;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn str_of(v: Option<&Value>) -> String {
    match v {
        None => String::new(),
        Some(Value::String(t)) => t.trim().to_string(),
        Some(other) => other.to_string().trim().to_string(),
    }
}

static RE_HTTP: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^https?://").unwrap());
static RE_WS_QUOTE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\s<>']").unwrap());
static RE_MEDIA_EXT: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\.(m3u8|mp4|flv|mkv|mov|m4v|mp2t|ts|m4s)([?#]|$)").unwrap()
});
static RE_PAGE_EXT: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)\.(html?|php|jsp|aspx?)([?#]|$)").unwrap());
static RE_HEADER_KEEP: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)^(cookie|ua|user-agent|referer)$").unwrap());
static RE_NON_ALNUM: Lazy<Regex> = Lazy::new(|| Regex::new(r"[^a-z0-9]+").unwrap());
static RE_UNDERSCORE_EDGE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^_+|_+$").unwrap());

const URL_KEYS: &[&str] = &[
    "url", "playurl", "play_url", "videourl", "video_url", "video", "src", "source",
    "m3u8", "link", "path", "result", "data",
];

const DART_QUERY_COMPONENT_SET: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
    .add(b' ').add(b'"').add(b'#').add(b'$').add(b'%').add(b'&')
    .add(b'+').add(b',').add(b'/').add(b':').add(b';').add(b'<').add(b'=')
    .add(b'>').add(b'?').add(b'@').add(b'[').add(b'\\').add(b']')
    .add(b'^').add(b'`').add(b'{').add(b'|').add(b'}');

// ── 1. services/parse/parse_service.dart::isErrorVideoUrl ──────────────────────
pub fn parse_service_is_error_video_url(url: &str) -> bool {
    let low = url.to_ascii_lowercase();
    low.contains("error.mp4") || low.contains("/mizhicdn/video/error")
}

// ── 2. services/parse/parse_service.dart::isMediaUrl ───────────────────────────
pub fn parse_service_is_media_url(url: &str) -> bool {
    let v = url.trim();
    if v.is_empty() || parse_service_is_error_video_url(v) {
        return false;
    }
    RE_MEDIA_EXT.is_match(v)
}

// ── 3. services/parse/parse_service.dart::_collectUrls.visit ───────────────────
pub fn parse_service_collect_urls(root: &Value) -> Vec<String> {
    fn visit(value: &Value, key: &str, depth: u32, hits: &mut Vec<(String, i64)>) {
        if depth > 6 || value.is_null() {
            return;
        }
        match value {
            Value::String(raw) => {
                let mut t = raw.trim().to_string();
                if t.starts_with("//") {
                    t = format!("https:{}", t);
                }
                if !RE_HTTP.is_match(&t) || RE_WS_QUOTE.is_match(&t)
                    || parse_service_is_error_video_url(&t)
                {
                    return;
                }
                let mut score = 0i64;
                if parse_service_is_media_url(&t) {
                    score += 4;
                }
                if URL_KEYS.contains(&key.to_ascii_lowercase().as_str()) {
                    score += 2;
                }
                if RE_PAGE_EXT.is_match(&t) {
                    score -= 3;
                }
                hits.push((t, score));
            }
            Value::Array(items) => {
                for item in items {
                    visit(item, key, depth + 1, hits);
                }
            }
            Value::Object(map) => {
                for (k, v) in map {
                    visit(v, k, depth + 1, hits);
                }
            }
            _ => {}
        }
    }
    let mut hits = Vec::new();
    visit(root, "", 0, &mut hits);
    // Dart List.sort on small lists (<32) is stable insertion sort; Rust sort_by is stable.
    hits.sort_by(|a, b| b.1.cmp(&a.1));
    hits.into_iter().filter(|h| h.1 >= 0).map(|h| h.0).collect()
}

// ── 4. services/parse/parse_service.dart::_extractHeaders.visit ────────────────
pub fn parse_service_extract_headers(root: &Value) -> Value {
    fn visit(value: &Value, depth: u32, all: &mut Map<String, Value>) {
        if depth > 6 {
            return;
        }
        if let Value::Object(map) = value {
            for (key, item) in map {
                if (key == "header" || key == "headers") && item.is_object() {
                    if let Value::Object(hm) = item {
                        for (hk, hv) in hm {
                            let text = str_of(Some(hv));
                            if !text.is_empty() {
                                all.insert(hk.clone(), json!(text));
                            }
                        }
                    }
                } else {
                    visit(item, depth + 1, all);
                }
            }
        }
    }
    let mut all = Map::new();
    visit(root, 0, &mut all);
    let mut keep = Map::new();
    for (k, v) in all {
        if RE_HEADER_KEEP.is_match(&k) {
            keep.insert(k, v);
        }
    }
    Value::Object(keep)
}

// ── 5. services/torrent/xunlei_cloud.dart::xunleiRandomDeviceId ────────────────
pub fn xunlei_random_device_id(nibbles: &str) -> Option<String> {
    if nibbles.len() != 32 || !nibbles.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(nibbles.to_ascii_lowercase())
}

// ── 6. services/player/player_window_session.dart::standalonePlayerPayloadPath ─
pub fn standalone_player_payload_path(raw: Option<&str>) -> Option<String> {
    let text = raw.unwrap_or("").trim();
    const PREFIX: &str = "misa-player:";
    if !text.starts_with(PREFIX) {
        return None;
    }
    let path = text[PREFIX.len()..].trim();
    if path.is_empty() {
        None
    } else {
        Some(path.to_string())
    }
}

// ── 7. services/media/local_media_service_io.dart::localMediaPlayUrl ───────────
pub fn local_media_play_url(running: bool, base_url: &str, path: &str) -> String {
    if !running || path.trim().is_empty() {
        return String::new();
    }
    format!(
        "{}/media?path={}",
        base_url,
        percent_encoding::utf8_percent_encode(path, DART_QUERY_COMPONENT_SET)
    )
}

// ── 8. state/app_state.dart::historyFor ────────────────────────────────────────
pub fn history_for(history: &Value, source_key: &str, vod_id: &str) -> Option<Value> {
    let key = format!("{}|{}", source_key, vod_id);
    history.as_array()?.iter().find(|h| s(h, "key") == key).cloned()
}

// ── 9-11. services/kazumi/kazumi_source.dart::ruleOf / kazumi_rule.dart ───────
fn kstr(v: Option<&Value>) -> String {
    match v {
        None => String::new(),
        Some(Value::String(t)) => t.trim().to_string(),
        Some(Value::Null) => String::new(),
        Some(other) => other.to_string().trim().to_string(),
    }
}

fn kint(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(0),
        Some(Value::Bool(_)) => 0,
        other => kstr(other).parse::<i64>().unwrap_or(0),
    }
}

fn kazumi_api_request(value: Option<&Value>) -> Option<Value> {
    let map = value?.as_object()?;
    let req = map.get("request")?.as_object()?;
    let url = kstr(req.get("url"));
    if url.is_empty() {
        return None;
    }
    let method = {
        let m = kstr(req.get("method"));
        if m.is_empty() { "GET".to_string() } else { m.to_ascii_uppercase() }
    };
    let mut query = Map::new();
    if let Some(Value::Object(q)) = req.get("query") {
        for (k, item) in q {
            if !item.is_null() {
                query.insert(k.clone(), json!(kstr(Some(item))));
            }
        }
    }
    Some(json!({ "method": method, "url": url, "query": Value::Object(query) }))
}

pub fn kazumi_rule_key(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let slug = RE_UNDERSCORE_EDGE
        .replace_all(&RE_NON_ALNUM.replace_all(&lower, "_"), "")
        .to_string();
    if !slug.is_empty() {
        return format!("kazumi_{}", slug);
    }
    let mut hash: u32 = 0;
    for unit in name.encode_utf16() {
        hash = hash.wrapping_mul(31).wrapping_add(unit as u32) & 0x7fff_ffff;
    }
    format!("kazumi_{:x}", hash)
}

pub fn kazumi_rule_of(is_kazumi: bool, ext: &str) -> Option<Value> {
    if !is_kazumi {
        return None;
    }
    let decoded: Value = serde_json::from_str(ext).ok()?;
    let map = decoded.as_object()?;
    let get = |k: &str| map.get(k);
    let search_mode_raw = kstr(get("searchMode")).to_ascii_lowercase();
    let chapter_mode_raw = kstr(get("chapterMode")).to_ascii_lowercase();
    let search_url = kstr(get("searchURL"));
    let search_list = kstr(get("searchList"));
    let chapter_roads = kstr(get("chapterRoads"));
    let search_api = kazumi_api_request(get("searchApiConfig"));
    let search_mode = if !search_mode_raw.is_empty() {
        search_mode_raw
    } else if !search_url.is_empty() && !search_list.is_empty() {
        "xpath".to_string()
    } else {
        "api".to_string()
    };
    let chapter_mode = if !chapter_mode_raw.is_empty() {
        chapter_mode_raw
    } else if !chapter_roads.is_empty() {
        "xpath".to_string()
    } else {
        "api".to_string()
    };
    let name = kstr(get("name"));
    let valid = !name.is_empty()
        && if search_mode == "api" {
            search_api.is_some()
        } else {
            !search_url.is_empty() && !search_list.is_empty()
        };
    Some(json!({
        "api": kint(get("api")),
        "name": name,
        "version": kstr(get("version")),
        "baseUrl": kstr(get("baseURL")),
        "searchMode": search_mode,
        "chapterMode": chapter_mode,
        "usePost": get("usePost") == Some(&json!(true)),
        "hasSearchApi": search_api.is_some(),
        "valid": valid,
        "key": kazumi_rule_key(&kstr(get("name"))),
    }))
}

// ── 12. ui/pages/player/player_sheet.dart::playerSheetTvSemantics ──────────────
pub fn player_sheet_tv_semantics(k_misa_tv: bool, immersive_mode: bool) -> bool {
    if k_misa_tv { true } else { immersive_mode }
}

// ── 13. ui/immersive/settings/group_content.dart::importReportGroup ────────────
pub fn import_report_group(items: &Value) -> Option<Value> {
    let hits: Vec<&Value> = items.as_array()?
        .iter().filter(|e| s(e, "status") != "OK").collect();
    if hits.is_empty() {
        return None;
    }
    let out: Vec<Value> = hits.iter().map(|e| {
        let status = s(e, "status");
        json!({
            "icon": if status == "SKIP" { "remove_circle_outline" } else { "warning_amber_rounded" },
            "title": s(e, "name"),
            "hint": s(e, "message"),
            "value": e.get("reason").cloned().unwrap_or_else(|| json!(status)),
        })
    }).collect();
    Some(json!({ "title": "导入诊断", "items": out }))
}

// ── 14. services/live/epg.dart::entryOf ────────────────────────────────────────
pub fn epg_entry_of_upstream(r#ref: &Value, entries: &Value) -> Option<Value> {
    for key in [s(r#ref, "tvgId"), s(r#ref, "tvgName"), s(r#ref, "name")] {
        if key.is_empty() {
            continue;
        }
        if let Some(hit) = entries.get(key) {
            return Some(hit.clone());
        }
    }
    None
}

// ── 15. services/discover/discover_service.dart::loadCategory hasMore ──────────
pub fn explore_has_more(start: i64, resp_start: Option<i64>, items_len: i64,
                        total: i64, max_total: i64) -> bool {
    let clamped = start.clamp(0, max_total);
    let rs = resp_start.unwrap_or(clamped);
    let cap = if total > max_total { max_total } else { total };
    items_len > 0 && rs + items_len < cap
}

// ── 16-17. timeline_preview contract / internals 状态机 ────────────────────────
pub fn timeline_cancel_token(ops: &Value) -> Value {
    let mut cancelled = false;
    let mut callbacks: Vec<i64> = Vec::new();
    let mut fired: Vec<i64> = Vec::new();
    if let Some(arr) = ops.as_array() {
        for op in arr {
            match s(op, "op") {
                "onCancel" => {
                    let cb = i(op, "cb");
                    if cancelled {
                        fired.push(cb);
                    } else {
                        callbacks.push(cb);
                    }
                }
                "cancel" => {
                    if !cancelled {
                        cancelled = true;
                        let pending = std::mem::take(&mut callbacks);
                        fired.extend(pending);
                    }
                }
                _ => {}
            }
        }
    }
    json!({ "cancelled": cancelled, "pending": callbacks, "fired": fired })
}

pub fn timeline_settle(completed: bool, events: &Value) -> Value {
    let mut done = completed;
    let mut result = Value::Null;
    if let Some(arr) = events.as_array() {
        for ev in arr {
            if done {
                continue;
            }
            done = true;
            result = ev.get("value").cloned().unwrap_or(Value::Null);
        }
    }
    json!({ "completed": done, "result": result })
}

pub fn dispatch_v370(machine: &str, q: &Value) -> Option<String> {
    Some(match machine {
        "parseServiceIsErrorVideoUrl" => json!(parse_service_is_error_video_url(s(q, "url"))).to_string(),
        "parseServiceIsMediaUrl" => json!(parse_service_is_media_url(s(q, "url"))).to_string(),
        "parseServiceCollectUrls" => {
            json!(parse_service_collect_urls(q.get("root").unwrap_or(&Value::Null))).to_string()
        }
        "parseServiceExtractHeaders" => {
            parse_service_extract_headers(q.get("root").unwrap_or(&Value::Null)).to_string()
        }
        "xunleiRandomDeviceId" => json!(xunlei_random_device_id(s(q, "nibbles"))).to_string(),
        "standalonePlayerPayloadPath" => {
            let raw = q.get("raw").and_then(Value::as_str);
            json!(standalone_player_payload_path(raw)).to_string()
        }
        "localMediaPlayUrl" => json!(local_media_play_url(
            b(q, "running"), s(q, "baseUrl"), s(q, "path")
        )).to_string(),
        "historyFor" => json!(history_for(
            q.get("history").unwrap_or(&Value::Null), s(q, "sourceKey"), s(q, "vodId")
        )).to_string(),
        "kazumiRuleOf" => json!(kazumi_rule_of(
            b(q, "isKazumi"), s(q, "ext")
        )).to_string(),
        "playerSheetTvSemantics" => json!(player_sheet_tv_semantics(
            b(q, "kMisaTv"), b(q, "immersiveMode")
        )).to_string(),
        "importReportGroup" => json!(import_report_group(
            q.get("items").unwrap_or(&Value::Null)
        )).to_string(),
        "epgEntryOf" => json!(epg_entry_of_upstream(
            q.get("ref").unwrap_or(&Value::Null), q.get("entries").unwrap_or(&Value::Null)
        )).to_string(),
        "exploreHasMore" => json!(explore_has_more(
            i(q, "start"), q.get("respStart").and_then(Value::as_i64),
            i(q, "itemsLen"), i(q, "total"), i(q, "maxTotal")
        )).to_string(),
        "timelineCancelToken" => timeline_cancel_token(q.get("ops").unwrap_or(&Value::Null)).to_string(),
        "timelineSettle" => timeline_settle(
            b(q, "completed"), q.get("events").unwrap_or(&Value::Null)
        ).to_string(),
        _ => return None,
    })
}

pub fn verify_v370() -> Value {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for row in UPSTREAM_V370_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v370(row.3, &q);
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
        "total": V370_ASSERTION_COUNT,
        "failures": failures,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
        "productionAssertions": crate::services::v369_production_algorithm_batch_ops::V369_ASSERTION_COUNT,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v370(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V370_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "nontrivialProdFunctions": N_PROD_FUNCTIONS,
                "v370Upgraded": V370_UPGRADED_COUNT,
                "v370Assertions": V370_ASSERTION_COUNT,
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v370(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V370_PROD_ASSERTIONS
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
    fn v370_production_algorithms_zero_deviation() {
        let r = verify_v370();
        assert_eq!(r["checked"], V370_ASSERTION_COUNT as i64);
        assert_eq!(r["total"], V370_ASSERTION_COUNT as i64);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn prior_assertions_still_zero_deviation() {
        let r367 = crate::services::v367_production_algorithm_ops::verify_v367();
        assert_eq!(r367["failures"].as_array().unwrap().len(), 0, "{}", r367);
        let r368 = crate::services::v368_production_algorithm_batch_ops::verify_v368();
        assert_eq!(r368["failures"].as_array().unwrap().len(), 0, "{}", r368);
        let r369 = crate::services::v369_production_algorithm_batch_ops::verify_v369();
        assert_eq!(r369["failures"].as_array().unwrap().len(), 0, "{}", r369);
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(parse_service_is_error_video_url(""), false);
        assert_eq!(parse_service_is_media_url(""), false);
        assert_eq!(parse_service_collect_urls(&json!({})), Vec::<String>::new());
        assert_eq!(parse_service_extract_headers(&json!({})), json!({}));
        assert_eq!(xunlei_random_device_id("short"), None);
        assert_eq!(standalone_player_payload_path(None), None);
        assert_eq!(local_media_play_url(false, "http://127.0.0.1:8902", "/a.mkv"), "");
        assert_eq!(history_for(&json!([]), "a", "1"), None);
        assert_eq!(kazumi_rule_of(false, "{}"), None);
        assert_eq!(player_sheet_tv_semantics(false, false), false);
        assert_eq!(import_report_group(&json!([])), None);
        assert_eq!(explore_has_more(0, None, 0, 100, 50), false);
    }
}
