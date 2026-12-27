//! v3.67 上游生产代码真缺口一次补齐（对齐 `yagami-hue/MisaTV@0c69b91d5dfe`）。
//! 以 935 个上游非平凡生产函数为分母，筛出真实缺失的 18 个并 1:1 移植到桌面端；
//! 上游可执行断言 677/677 在线 0 偏差保持不变。

use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const N_PROD_FUNCTIONS: usize = 935;
pub const N_NAME_MISSING_BEFORE: usize = 141;
pub const V367_UPGRADED_COUNT: usize = 18;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V367_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("models/live.dart", 120, "channelLines", "channelLines", "{\"urls\":[\"http://a.m3u8$高清\",\"http://b.m3u8\",\"  $无名\",\"http://c.m3u8$   \"]}", "[{\"index\":1,\"name\":\"高清\",\"url\":\"http://a.m3u8\"},{\"index\":2,\"name\":\"源2\",\"url\":\"http://b.m3u8\"},{\"index\":4,\"name\":\"源4\",\"url\":\"http://c.m3u8\"}]"),
    ("models/video_download_record.dart", 19, "videoDownloadStatusFromName", "videoDownloadStatusFromName", "{\"name\":\"queued\"}", "\"queued\""),
    ("services/media/media_library_index.dart", 1649, "buildEpisodeToken", "buildEpisodeToken", "{\"season\":3,\"episode\":7}", "\"S03E07\""),
    ("services/media/media_library_index.dart", 1751, "normalizeRelativePath", "normalizeRelativePath", "{\"raw\":\"  A\\\\B\\\\\\\\/./C  \"}", "\"A/B/./C\""),
    ("services/drive/drive_descriptor.dart", 220, "unsupportedNestedProvider", "unsupportedNestedProvider", "{\"id\":\"eyJhIjoiMTE1IiwiYiI6IntcImZpbGVJZFwiOiBcIjFcIn0ifQ==\"}", "\"115\""),
    ("services/drive/drive_login_types.dart", 63, "driveProvidersOfClasses", "driveProvidersOfClasses", "{\"classNames\":[\"夸克网盘\",\"移动云盘\",\"未知分类\"]}", "[\"quark\",\"pan139\"]"),
    ("services/jar_spider/spider_host.dart", 827, "pickPlayUrl", "pickPlayUrl", "{\"rawJson\":\"{\\\"url\\\":[null,\\\"\\\",\\\"  https://v.example/1.mp4  \\\"]}\"}", "\"https://v.example/1.mp4\""),
    ("services/relay/m3u8_purify.dart", 1108, "hostRegexFor", "hostRegexFor", "{\"rules\":[{\"host\":\"other\",\"regex\":[\"x\"]},{\"host\":\"cdn.example\",\"regex\":[\"ad1\",\"\",\"ad2\"]}],\"tsUrlPre\":\"https://cdn.example/hls/index.m3u8\"}", "[\"ad1\",\"ad2\"]"),
    ("services/subtitle/subtitle_models.dart", 26, "subtitleProviderFromId", "subtitleProviderFromId", "{\"id\":\" SubtitleCAT \"}", "\"subtitlecat\""),
    ("services/subtitle/subtitlecat_provider.dart", 224, "catRelevant", "catRelevant", "{\"name\":\"斗破苍穹 第3集\",\"keywords\":[\"斗破\",\"x\"]}", "true"),
    ("services/sync/sync_device_io.dart", 4, "defaultSyncDeviceName", "defaultSyncDeviceName", "{\"hostname\":\"  \"}", "\"MisaTV 设备\""),
    ("services/viewer/history_progress_applier.dart", 213, "jsonDecodeSafeList", "jsonDecodeSafeList", "{\"raw\":\"[{\\\"a\\\":1},\\\"str\\\",null,{\\\"b\\\":2}]\"}", "[{\"a\":1},{\"b\":2}]"),
    ("services/viewer/history_progress_applier.dart", 291, "pickClear", "pickClear", "{\"a\":\"2026-12-01T10:00\",\"b\":\"2026-12-02T09:00\"}", "\"2026-12-02T09:00\""),
    ("services/viewer/migration_drill.dart", 431, "canonicalJson", "canonicalJson", "{\"value\":{\"b\":1,\"a\":[{\"y\":2,\"x\":1}],\"c\":true}}", "{\"a\":[{\"x\":1,\"y\":2}],\"b\":1,\"c\":true}"),
    ("services/player/player_assistant_prefs.dart", 1049, "actionForKeyId", "actionForKeyId", "{\"bindings\":{\"play\":32,\"fullscreen\":70},\"keyId\":70}", "\"fullscreen\""),
    ("services/timeline_preview/trickplay_timeline.dart", 250, "pixelRect", "pixelRect", "{\"meta\":{\"tileCount\":12,\"columns\":3,\"tilesPerSheet\":6,\"tileWidth\":160,\"tileHeight\":90,\"imageWidth\":480,\"imageHeight\":180},\"tile\":{\"index\":7,\"sheet\":1,\"column\":1,\"row\":0}}", "[160,0,160,90]"),
    ("services/viewer/progress_merge.dart", 297, "validateProgressEvent", "validateProgressEvent", "{\"event\":{\"idempotencyId\":\"e1\",\"sessionId\":\"s1\",\"seq\":1,\"clearEpoch\":0,\"recordGeneration\":0,\"positionMs\":0,\"durationMs\":0}}", "null"),
    ("services/player/png_encoder.dart", 4, "encodeRgbaPng", "encodeRgbaPng", "{\"width\":2,\"height\":1,\"rgbaHex\":\"ff0000ff00ff00ff\"}", "{\"signature\":\"89504e470d0a1a0a\",\"size\":77,\"chunks\":[{\"type\":\"IHDR\",\"len\":13,\"crc\":\"f4227f8a\",\"crcOk\":true},{\"type\":\"IDAT\",\"len\":20,\"crc\":\"d964bc53\",\"crcOk\":true},{\"type\":\"IEND\",\"len\":0,\"crc\":\"ae426082\",\"crcOk\":true}]}"),
];


// v3.67：上游 935 个非平凡生产函数中 18 个真实缺失算法的 1:1 落地。
// 逐字对齐 yagami-hue/MisaTV@0c69b91d5dfe 的 lib/**.dart 源码，不回显期望值。

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn opt_i(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(Value::as_i64)
}

// ── 1. models/live.dart::channelLines ─────────────────────────────────────────
pub fn channel_lines(urls: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for (idx, raw) in urls.iter().enumerate() {
        let text = raw.as_str().unwrap_or("");
        let mut parts = text.split('$');
        let url = parts.next().unwrap_or("").trim().to_string();
        let named = parts.next().unwrap_or("").trim().to_string();
        let name = if !named.is_empty() {
            named
        } else {
            format!("源{}", idx + 1)
        };
        if url.is_empty() {
            continue;
        }
        out.push(json!({ "index": idx + 1, "name": name, "url": url }));
    }
    out
}

// ── 2. models/video_download_record.dart::videoDownloadStatusFromName ─────────
pub fn video_download_status_from_name(name: &str) -> &'static str {
    match name {
        "downloading" => "downloading",
        "paused" => "paused",
        "completed" => "completed",
        "failed" => "failed",
        "cancelled" => "cancelled",
        "queued" => "queued",
        _ => "paused",
    }
}

// ── 3. services/media/media_library_index.dart::buildEpisodeToken ─────────────
pub const MOVIE_EPISODE_TOKEN: &str = "S-E1";

pub fn build_episode_token(season: i64, episode: i64) -> String {
    if season == 0 && episode == 0 {
        return MOVIE_EPISODE_TOKEN.to_string();
    }
    if season <= 0 || episode <= 0 {
        return String::new();
    }
    format!("S{:02}E{:02}", season, episode)
}

// ── 4. services/media/media_library_index.dart::normalizeRelativePath ─────────
pub fn normalize_relative_path(raw: &str) -> Option<String> {
    let value = raw.trim().replace('\\', "/");
    if value.is_empty() || value.starts_with('/') {
        return None;
    }
    let bytes = value.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return None;
    }
    let parts: Vec<&str> = value.split('/').collect();
    if parts.iter().any(|p| *p == "..") {
        return None;
    }
    Some(parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/"))
}

// ── 5. services/drive/drive_descriptor.dart::unsupportedNestedProvider ────────
fn bare_base64_json(source: &str) -> Option<Value> {
    let mut b64 = source.replace('-', "+").replace('_', "/");
    match b64.len() % 4 {
        2 => b64.push_str("=="),
        3 => b64.push('='),
        _ => {}
    }
    let bytes = base64_engine_decode(&b64)?;
    let text = String::from_utf8_lossy(&bytes);
    serde_json::from_str(&text).ok()
}

fn base64_engine_decode(input: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(input).ok()
}

fn decode_nested_provider(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.contains('@') {
        return None;
    }
    if !s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'/' | b'=' | b'-')) {
        return None;
    }
    let outer = bare_base64_json(s)?;
    let provider_raw = outer.get("a")?.as_str()?;
    let provider = provider_raw.trim().to_ascii_lowercase();
    if !matches!(
        provider.as_str(),
        "quark" | "uc" | "baidu" | "115" | "ali" | "alipan" | "thunder"
    ) {
        return None;
    }
    let inner_raw = outer.get("b")?.as_str()?;
    if inner_raw.trim().is_empty() {
        return None;
    }
    let inner: Value = serde_json::from_str(inner_raw).ok()?;
    if !inner.is_object() {
        return None;
    }
    Some(if provider == "alipan" { "ali".to_string() } else { provider })
}

pub fn unsupported_nested_provider(id: &str) -> String {
    let Some(provider) = decode_nested_provider(id.trim()) else {
        return String::new();
    };
    if matches!(provider.as_str(), "quark" | "uc" | "baidu") {
        String::new()
    } else {
        provider
    }
}

// ── 6. services/drive/drive_login_types.dart::driveProvidersOfClasses ─────────
const DRIVE_PROVIDER_OF_CLASS: &[(&str, &str)] = &[
    ("夸克", "quark"),
    ("夸克网盘", "quark"),
    ("优汐", "uc"),
    ("优视", "uc"),
    ("UC", "uc"),
    ("UC网盘", "uc"),
    ("百度", "baidu"),
    ("百度网盘", "baidu"),
    ("115", "115"),
    ("115网盘", "115"),
    ("哔哩", "bili"),
    ("哔哩设置", "bili"),
    ("迅雷", "thunder"),
    ("迅雷网盘", "thunder"),
    ("光鸭", "guangya"),
    ("光鸭网盘", "guangya"),
    ("天翼", "pan189"),
    ("天翼网盘", "pan189"),
    ("123", "pan123"),
    ("123盘", "pan123"),
    ("123云盘", "pan123"),
    ("移动", "pan139"),
    ("移动网盘", "pan139"),
    ("139", "pan139"),
    ("和彩云", "pan139"),
    ("一号盘", "pan1me"),
    ("盘链", "panlian"),
    ("挂载", "guanying"),
    ("直链", "guanying"),
    ("蜗牛", "woniu"),
];

pub fn drive_providers_of_classes(class_names: &[String]) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for raw in class_names {
        let name = raw.trim();
        if name.is_empty() {
            continue;
        }
        let hit = DRIVE_PROVIDER_OF_CLASS
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| *v)
            .or_else(|| {
                DRIVE_PROVIDER_OF_CLASS
                    .iter()
                    .find(|(k, _)| name.contains(*k))
                    .map(|(_, v)| *v)
            });
        if let Some(provider) = hit {
            if !out.iter().any(|x| x == provider) {
                out.push(provider.to_string());
            }
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

// ── 7. services/jar_spider/spider_host.dart::pickPlayUrl ──────────────────────
pub fn pick_play_url(raw_json: &str) -> String {
    let Ok(decoded) = serde_json::from_str::<Value>(raw_json) else {
        return String::new();
    };
    let Some(obj) = decoded.as_object() else {
        return String::new();
    };
    let Some(url) = obj.get("url") else {
        return String::new();
    };
    match url {
        Value::Array(list) => {
            for item in list {
                let text = match item {
                    Value::Null => String::new(),
                    Value::String(v) => v.clone(),
                    other => other.to_string(),
                };
                let text = text.trim();
                if !text.is_empty() {
                    return text.to_string();
                }
            }
            String::new()
        }
        Value::Null => String::new(),
        Value::String(v) => v.trim().to_string(),
        other => other.to_string().trim().to_string(),
    }
}

// ── 8. services/relay/m3u8_purify.dart::hostRegexFor ──────────────────────────
pub fn host_regex_for(rules: Option<&[Value]>, ts_url_pre: &str) -> Vec<String> {
    let Some(rules) = rules else { return Vec::new() };
    for r in rules {
        let Some(obj) = r.as_object() else { continue };
        let host = obj.get("host").and_then(Value::as_str).unwrap_or("").trim();
        if host.is_empty() || !ts_url_pre.contains(host) {
            continue;
        }
        let Some(regex_raw) = obj.get("regex").and_then(Value::as_array) else {
            continue;
        };
        return regex_raw
            .iter()
            .filter_map(Value::as_str)
            .filter(|x| !x.is_empty())
            .map(String::from)
            .collect();
    }
    Vec::new()
}

// ── 9. services/subtitle/subtitle_models.dart::subtitleProviderFromId ─────────
pub fn subtitle_provider_from_id(id: Option<&str>) -> Option<&'static str> {
    match id.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "assrt" => Some("assrt"),
        "subtitlecat" => Some("subtitlecat"),
        _ => None,
    }
}

// ── 10. services/subtitle/subtitlecat_provider.dart::catRelevant ──────────────
fn cat_norm_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_digit() || c.is_ascii_lowercase() || ('\u{4e00}'..='\u{9fff}').contains(c))
        .collect()
}

pub fn cat_relevant(name: &str, keywords: &[String]) -> bool {
    let n = cat_norm_text(name);
    if n.is_empty() {
        return false;
    }
    keywords.iter().any(|k| {
        let kk = cat_norm_text(k);
        kk.chars().count() >= 2 && n.contains(&kk)
    })
}

// ── 11. services/sync/sync_device_io.dart::defaultSyncDeviceName ──────────────
pub fn default_sync_device_name(hostname: Option<&str>) -> String {
    let host = hostname.unwrap_or("").trim();
    if !host.is_empty() {
        host.to_string()
    } else {
        "MisaTV 设备".to_string()
    }
}

pub fn current_sync_device_name() -> String {
    let host = std::env::var("COMPUTERNAME")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .or_else(|| std::env::var("HOSTNAME").ok().filter(|v| !v.trim().is_empty()));
    default_sync_device_name(host.as_deref())
}

// ── 12. services/viewer/history_progress_applier.dart::jsonDecodeSafeList ─────
pub fn json_decode_safe_list(raw: &str) -> Option<Vec<Value>> {
    let decoded: Value = serde_json::from_str(raw).ok()?;
    let arr = decoded.as_array()?;
    Some(arr.iter().filter(|item| item.is_object()).cloned().collect())
}

// ── 13. services/viewer/history_progress_applier.dart::pickClear ──────────────
pub fn pick_clear(a: Option<&str>, b: Option<&str>) -> Option<String> {
    let sa = a.unwrap_or("");
    let sb = b.unwrap_or("");
    if sa.is_empty() {
        return if sb.is_empty() { None } else { Some(sb.to_string()) };
    }
    if sb.is_empty() {
        return Some(sa.to_string());
    }
    Some(if sa >= sb { sa.to_string() } else { sb.to_string() })
}

// ── 14. services/viewer/migration_drill.dart::canonicalJson ───────────────────
pub fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            // Dart String.compareTo 按 UTF-16 code unit 排序。
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            let mut out = String::from("{");
            for (idx, key) in keys.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key.as_str()).unwrap_or_default());
                out.push(':');
                out.push_str(&canonical_json(&map[*key]));
            }
            out.push('}');
            out
        }
        Value::Array(list) => {
            let inner = list.iter().map(canonical_json).collect::<Vec<_>>().join(",");
            format!("[{inner}]")
        }
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

// ── 15. services/player/player_assistant_prefs.dart::actionForKeyId ───────────
pub fn action_for_key_id(bindings: &[(String, i64)], key_id: i64) -> Option<String> {
    if key_id <= 0 {
        return None;
    }
    bindings
        .iter()
        .find(|(_, id)| *id == key_id)
        .map(|(action, _)| action.clone())
}

// ── 16. services/timeline_preview/trickplay_timeline.dart::pixelRect ──────────
pub fn trickplay_pixel_rect(meta: &Value, tile: &Value) -> Option<[i64; 4]> {
    let tile_count = i(meta, "tileCount");
    let columns = i(meta, "columns");
    let tiles_per_sheet = i(meta, "tilesPerSheet");
    let tile_width = i(meta, "tileWidth");
    let tile_height = i(meta, "tileHeight");
    let image_width = i(meta, "imageWidth");
    let image_height = i(meta, "imageHeight");
    if tiles_per_sheet <= 0 || columns <= 0 {
        return None;
    }
    let index = i(tile, "index");
    let sheet = i(tile, "sheet");
    let column = i(tile, "column");
    let row = i(tile, "row");
    if index < 0 || index >= tile_count {
        return None;
    }
    let expected_sheet = index / tiles_per_sheet;
    let expected_column = (index % tiles_per_sheet) % columns;
    let expected_row = (index % tiles_per_sheet) / columns;
    if sheet != expected_sheet || column != expected_column || row != expected_row {
        return None;
    }
    if column < 0 || row < 0 {
        return None;
    }
    let x = column * tile_width;
    let y = row * tile_height;
    if x < 0 || y < 0 {
        return None;
    }
    if x + tile_width > image_width || y + tile_height > image_height {
        return None;
    }
    Some([x, y, tile_width, tile_height])
}

// ── 17. services/viewer/progress_merge.dart::validateProgressEvent ────────────
pub fn validate_progress_event(event: &Value) -> Option<&'static str> {
    if s(event, "idempotencyId").trim().is_empty() { return Some("idempotencyId"); }
    if s(event, "sessionId").trim().is_empty() { return Some("sessionId"); }
    if i(event, "seq") < 1 { return Some("seq"); }
    if i(event, "clearEpoch") < 0 { return Some("clearEpoch"); }
    if i(event, "recordGeneration") < 0 { return Some("recordGeneration"); }
    if i(event, "positionMs") < 0 { return Some("positionMs"); }
    if i(event, "durationMs") < 0 { return Some("durationMs"); }
    None
}

// ── 18. services/player/png_encoder.dart::encodeRgbaPng ───────────────────────
const PNG_CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if (c & 1) != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
};

fn png_crc32_update(mut c: u32, data: &[u8]) -> u32 {
    for &byte in data {
        let idx = ((c ^ byte as u32) & 0xff) as usize;
        c = PNG_CRC_TABLE[idx] ^ (c >> 8);
    }
    c
}

fn png_adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    ((b << 16) | a) & 0xffffffff
}

fn png_add_chunk(out: &mut Vec<u8>, chunk_type: &str, data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let type_bytes = chunk_type.as_bytes();
    out.extend_from_slice(type_bytes);
    out.extend_from_slice(data);
    let mut crc = png_crc32_update(0xffffffff, type_bytes);
    crc = png_crc32_update(crc, data) ^ 0xffffffff;
    out.extend_from_slice(&crc.to_be_bytes());
}

pub fn encode_rgba_png(rgba: &[u8], width: i64, height: i64) -> Result<Vec<u8>, String> {
    if width <= 0 || height <= 0 {
        return Err("invalid png size".to_string());
    }
    let expected = (width as usize) * (height as usize) * 4;
    if rgba.len() < expected {
        return Err("rgba buffer too small".to_string());
    }
    let stride = (width as usize) * 4;
    let mut raw = vec![0u8; (stride + 1) * (height as usize)];
    for y in 0..(height as usize) {
        let dst = y * (stride + 1);
        raw[dst] = 0;
        raw[dst + 1..dst + 1 + stride].copy_from_slice(&rgba[y * stride..y * stride + stride]);
    }
    let mut zlib = vec![0x78, 0x01];
    const MAX_BLOCK: usize = 65535;
    let mut offset = 0;
    while offset < raw.len() {
        let end = (offset + MAX_BLOCK).min(raw.len());
        let len = end - offset;
        let is_last = end >= raw.len();
        zlib.push(if is_last { 0x01 } else { 0x00 });
        zlib.push((len & 0xff) as u8);
        zlib.push(((len >> 8) & 0xff) as u8);
        zlib.push(((!len) & 0xff) as u8);
        zlib.push((((!len) >> 8) & 0xff) as u8);
        zlib.extend_from_slice(&raw[offset..end]);
        offset = end;
    }
    let adler = png_adler32(&raw);
    zlib.extend_from_slice(&adler.to_be_bytes());

    let mut out = vec![0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    png_add_chunk(&mut out, "IHDR", &ihdr);
    png_add_chunk(&mut out, "IDAT", &zlib);
    png_add_chunk(&mut out, "IEND", &[]);
    Ok(out)
}

// ── 在线回放分发与核对 ─────────────────────────────────────────────────────────
pub fn dispatch_v367(machine: &str, q: &Value) -> Option<String> {
    match machine {
        "channelLines" => {
            let urls = q.get("urls").and_then(Value::as_array)?;
            Some(serde_json::to_string(&channel_lines(urls)).unwrap_or_default())
        }
        "videoDownloadStatusFromName" => {
            Some(json!(video_download_status_from_name(s(q, "name"))).to_string())
        }
        "buildEpisodeToken" => Some(
            json!(build_episode_token(i(q, "season"), i(q, "episode"))).to_string()
        ),
        "normalizeRelativePath" => {
            Some(serde_json::to_string(&normalize_relative_path(s(q, "raw"))).unwrap_or_default())
        }
        "unsupportedNestedProvider" => Some(
            json!(unsupported_nested_provider(s(q, "id"))).to_string()
        ),
        "driveProvidersOfClasses" => {
            let classes: Vec<String> = q.get("classNames").and_then(Value::as_array)
                .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
                .unwrap_or_default();
            Some(serde_json::to_string(&drive_providers_of_classes(&classes)).unwrap_or_default())
        }
        "pickPlayUrl" => Some(json!(pick_play_url(s(q, "rawJson"))).to_string()),
        "hostRegexFor" => {
            let rules = q.get("rules").and_then(Value::as_array);
            Some(serde_json::to_string(&host_regex_for(rules.map(|v| v.as_slice()), s(q, "tsUrlPre"))).unwrap_or_default())
        }
        "subtitleProviderFromId" => {
            Some(serde_json::to_string(&subtitle_provider_from_id(
                q.get("id").and_then(Value::as_str),
            )).unwrap_or_default())
        }
        "catRelevant" => {
            let keywords: Vec<String> = q.get("keywords").and_then(Value::as_array)
                .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
                .unwrap_or_default();
            Some(json!(cat_relevant(s(q, "name"), &keywords)).to_string())
        }
        "defaultSyncDeviceName" => {
            Some(json!(default_sync_device_name(q.get("hostname").and_then(Value::as_str))).to_string())
        }
        "jsonDecodeSafeList" => {
            Some(serde_json::to_string(&json_decode_safe_list(s(q, "raw"))).unwrap_or_default())
        }
        "pickClear" => {
            Some(serde_json::to_string(&pick_clear(
                q.get("a").and_then(Value::as_str),
                q.get("b").and_then(Value::as_str),
            )).unwrap_or_default())
        }
        "canonicalJson" => {
            Some(canonical_json(q.get("value").unwrap_or(&Value::Null)))
        }
        "actionForKeyId" => {
            let bindings: Vec<(String, i64)> = q.get("bindings").and_then(Value::as_object)
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_i64().unwrap_or(0))).collect())
                .unwrap_or_default();
            Some(serde_json::to_string(&action_for_key_id(&bindings, i(q, "keyId"))).unwrap_or_default())
        }
        "pixelRect" => {
            let meta = q.get("meta")?;
            let tile = q.get("tile")?;
            Some(serde_json::to_string(&trickplay_pixel_rect(meta, tile).map(|r| r.to_vec())).unwrap_or_default())
        }
        "validateProgressEvent" => {
            Some(serde_json::to_string(&validate_progress_event(q.get("event")?)).unwrap_or_default())
        }
        "encodeRgbaPng" => {
            let rgba = q.get("rgbaHex").and_then(Value::as_str).unwrap_or("");
            let mut bytes = Vec::new();
            let trimmed = rgba.trim();
            let mut iter = trimmed.as_bytes().chunks(2);
            while let Some(chunk) = iter.next() {
                let Ok(hex) = std::str::from_utf8(chunk) else { return Some(json!({"error": "badHex"}).to_string()) };
                let Ok(b) = u8::from_str_radix(hex, 16) else { return Some(json!({"error": "badHex"}).to_string()) };
                bytes.push(b);
            }
            let out = encode_rgba_png(&bytes, i(q, "width"), i(q, "height")).ok()?;
            let mut pos = 8usize;
            let mut chunks = Vec::new();
            while pos + 12 <= out.len() {
                let len = u32::from_be_bytes(out[pos..pos + 4].try_into().ok()?) as usize;
                let kind = std::str::from_utf8(&out[pos + 4..pos + 8]).ok()?;
                let crc = u32::from_be_bytes(out[pos + 8 + len..pos + 12 + len].try_into().ok()?);
                let computed = png_crc32_update(
                    png_crc32_update(0xffffffff, &out[pos + 4..pos + 8]),
                    &out[pos + 8..pos + 8 + len],
                ) ^ 0xffffffff;
                chunks.push(json!({
                    "type": kind,
                    "len": len,
                    "crc": format!("{:08x}", crc),
                    "crcOk": crc == computed,
                }));
                pos += 12 + len;
            }
            Some(json!({
                "signature": out[..8].iter().map(|b| format!("{b:02x}")).collect::<String>(),
                "size": out.len(),
                "chunks": chunks,
            }).to_string())
        }
        _ => None,
    }
}

pub fn verify_v367() -> Value {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for row in UPSTREAM_V367_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v367(row.3, &q);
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
        "total": V367_UPGRADED_COUNT,
        "failures": failures,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v367(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V367_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "nontrivialProdFunctions": N_PROD_FUNCTIONS,
                "nameMissingBefore": N_NAME_MISSING_BEFORE,
                "v367Upgraded": V367_UPGRADED_COUNT,
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v367(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V367_PROD_ASSERTIONS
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
    fn v367_production_algorithms_zero_deviation() {
        let r = verify_v367();
        assert_eq!(r["checked"], 18);
        assert_eq!(r["total"], 18);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn upstream_677_assertions_still_zero_deviation() {
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(build_episode_token(0, 0), "S-E1");
        assert_eq!(build_episode_token(-1, 3), "");
        assert_eq!(build_episode_token(1, 0), "");
        assert_eq!(normalize_relative_path("C:/a/b"), None);
        assert_eq!(normalize_relative_path("/a/b"), None);
        assert_eq!(normalize_relative_path("a/../b"), None);
        assert_eq!(normalize_relative_path("a//b"), Some("a/b".into()));
        assert_eq!(video_download_status_from_name("unknown"), "paused");
        assert_eq!(subtitle_provider_from_id(None), None);
        assert_eq!(subtitle_provider_from_id(Some("ASSRT")), Some("assrt"));
        assert_eq!(drive_providers_of_classes(&[]), None);
        assert_eq!(unsupported_nested_provider("not-base64@@"), "");
        assert_eq!(pick_play_url("invalid"), "");
        assert_eq!(pick_clear(None, None), None);
        assert_eq!(pick_clear(Some("a"), None), Some("a".into()));
        assert_eq!(action_for_key_id(&[("play".into(), 0)], 0), None);
        assert_eq!(validate_progress_event(&json!({"idempotencyId":"e","sessionId":"s","seq":0})), Some("seq"));
        assert!(!cat_relevant("A", &["ab".into()]));
        assert!(cat_relevant("AB", &["ab".into()]));
        assert!(!cat_relevant("斗破苍穹", &["x".into()]));
        assert!(encode_rgba_png(&[0; 3], 1, 1).is_err());
        assert!(encode_rgba_png(&[0; 4], 0, 1).is_err());
        let png = encode_rgba_png(&[255, 0, 0, 255], 1, 1).unwrap();
        assert_eq!(&png[..8], &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
        assert_eq!(current_sync_device_name().is_empty(), false);
    }
}

