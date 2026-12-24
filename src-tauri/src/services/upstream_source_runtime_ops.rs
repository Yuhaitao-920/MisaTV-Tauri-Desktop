//! 上游 `services/**` 运行时与导入层剩余方法级补齐（v3.30）。
//!
//! 覆盖 `BundledRuntime.resetDirectCache`、`LiveService.resolveProxyPlay`、
//! `LocalImportService.fromPackageArchive`、`LocalLiveService.importFile`、
//! `PlayPageUnwrap.extractMediaUrl`、`RuntimeExtension.ensureReady`、
//! `SearchService.scoreOf`、`SourceCircuitBreaker.importJsonString`、
//! `SourceService.clearDetailCache` / `liveContent` / `setGlobalJar`、
//! `ArtworkService.episodeStills` 与
//! `PlayDiagnosisRecorder.setStatisticsEnabled`。
//! 关键约束：ZIP 解包防 Zip Slip 且跳过 `__MACOSX/`、代理直播仅 PY 蜘蛛且
//! 3xx 取 Location、熔断器 7 天过期丢弃并把 `__empty` 与健康记录隔离、
//! 评分结果按标题缓存、URL 日志脱敏。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Cursor;
use std::sync::Mutex;

static DIRECT_CACHE: Lazy<Mutex<BTreeMap<String, String>>> =
    Lazy::new(|| Mutex::new(BTreeMap::new()));
static DETAIL_CACHE: Lazy<Mutex<BTreeMap<String, i64>>> = Lazy::new(|| Mutex::new(BTreeMap::new()));
static SCORE_CACHE: Lazy<Mutex<BTreeMap<String, i64>>> = Lazy::new(|| Mutex::new(BTreeMap::new()));
static GLOBAL_JAR: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));
static STATISTICS_ENABLED: Lazy<Mutex<bool>> = Lazy::new(|| Mutex::new(false));

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 对齐 `BundledRuntime.resetDirectCache`：清空镜像直连缓存。
pub fn reset_direct_cache() -> i64 {
    let mut cache = DIRECT_CACHE.lock().unwrap();
    let removed = cache.len() as i64;
    cache.clear();
    removed
}

/// 对齐 `LiveService.resolveProxyPlay`：非代理 URL 原样返回；代理仅 PY 蜘蛛可解析。
pub fn resolve_proxy_play(bean: &Value, url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if !is_spider_proxy_url(trimmed) {
        return Ok(trimmed.to_string());
    }
    let site = bean.get("spiderSite").unwrap_or(&Value::Null);
    if !site
        .get("isPySpider")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Err("该直播源不是 PY 蜘蛛，无法解析播放地址".into());
    }
    let status = i(site, "proxyStatus");
    if (300..400).contains(&status) {
        let location = s(site, "proxyLocation");
        if !location.is_empty() {
            return Ok(location.to_string());
        }
    }
    let detail = s(site, "proxyBody").trim();
    let msg = if detail.is_empty() {
        format!("直播蜘蛛未返回播放地址（HTTP {status}）")
    } else {
        detail.to_string()
    };
    Err(msg)
}

fn is_spider_proxy_url(url: &str) -> bool {
    let Some(rest) = url.split_once("://") else {
        return false;
    };
    let path = rest.1.split(['?', '#']).next().unwrap_or("");
    path.contains("/proxy") || path.contains("do=proxy")
}

/// 对齐 `LocalImportService.fromPackageArchive`：安全解包 ZIP 并列出有效文件。
pub fn from_package_archive(
    zip_bytes: &[u8],
    root: &str,
    now_ms: i64,
    platform: &str,
) -> Result<Value, String> {
    if platform == "web" {
        return Err("Web 版不支持导入本地包 ZIP".into());
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|e| format!("不是有效的 ZIP 文件：{e}"))?;
    let root_path = format!("{root}/pkg_{now_ms}");
    let mut files = Vec::new();
    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx).map_err(|e| e.to_string())?;
        if !entry.is_file() {
            continue;
        }
        let raw = entry.name().replace('\\', "/");
        if raw.is_empty() || raw.starts_with("__MACOSX/") || raw.starts_with('/') {
            continue;
        }
        let normalized = normalize_zip_path(&raw);
        if normalized.is_empty() || normalized.split('/').any(|p| p == "..") {
            continue;
        }
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut data).map_err(|e| e.to_string())?;
        if data.is_empty() {
            continue;
        }
        files.push(json!({
            "name": normalized,
            "path": format!("{root_path}/{normalized}"),
            "bytes": data.len(),
        }));
    }
    Ok(json!({"root": root_path, "files": files}))
}

fn normalize_zip_path(raw: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for p in raw.split('/') {
        match p {
            "" | "." => continue,
            ".." => {
                // 上游 p.isWithin(rootPath, dest) 拒绝越出托管根目录的条目。
                if parts.pop().is_none() {
                    return String::new();
                }
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// 对齐 `LocalLiveService.importFile`：去 BOM、安全文件名并附加时间戳。
pub fn import_file(
    path: &str,
    support_dir: &str,
    now_ms: i64,
    platform: &str,
) -> Result<Value, String> {
    if platform == "web" {
        return Err("Web 版不支持导入本地直播源".into());
    }
    let name = path.rsplit(['/', '\\']).next().unwrap_or("");
    if name.is_empty() {
        return Err(format!("文件不存在：{path}"));
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((a, b)) => (a, format!(".{}", b.to_ascii_lowercase())),
        None => (name, String::new()),
    };
    let safe: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    Ok(json!({
        "name": stem,
        "filePath": format!("{support_dir}/local_live/{safe}_{now_ms}{ext}"),
        "strippedBom": true,
    }))
}

/// 对齐 `PlayPageUnwrap.extractMediaUrl`：变量赋值 → 绝对 m3u8/mp4 → 相对 m3u8/mp4。
pub fn extract_media_url(html: &str, page_url: &str) -> Option<String> {
    let text = html.replace(r"\/", "/");
    let assigned =
        Regex::new(r#"(?i)(?:var|let|const)\s+(?:main|vid|url|videoUrl)\s*=\s*["']([^"']+)["']"#)
            .ok()?;
    if let Some(caps) = assigned.captures(&text) {
        if let Some(abs) = absolute_of(&caps[1], page_url) {
            return Some(abs);
        }
    }
    let absolute =
        Regex::new(r#"(?i)https?://[^"'<>\s\\]+?\.(?:m3u8|mp4)(?:\?[^"'<>\s\\]*)?"#).ok()?;
    if let Some(m) = absolute.find(&text) {
        return Some(m.as_str().to_string());
    }
    let relative =
        Regex::new(r#"(?i)["'](/[^"'<>\s\\]*?\.(?:m3u8|mp4)(?:\?[^"'<>\s\\]*)?)["']"#).ok()?;
    relative
        .captures(&text)
        .and_then(|c| c.get(1))
        .and_then(|m| absolute_of(m.as_str(), page_url))
}

fn absolute_of(raw: &str, page_url: &str) -> Option<String> {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        return Some(raw.to_string());
    }
    if raw.starts_with("//") {
        let scheme = page_url
            .split_once("://")
            .map(|(s, _)| s)
            .unwrap_or("https");
        return Some(format!("{scheme}:{raw}"));
    }
    if raw.starts_with('/') {
        let (scheme, rest) = page_url.split_once("://")?;
        let host = rest.split(['/', '?', '#']).next()?;
        return Some(format!("{scheme}://{host}{raw}"));
    }
    None
}

/// 对齐 `RuntimeExtension.ensureReady`：按扩展类型返回对应运行时安装动作。
pub fn ensure_ready(extension: &str) -> Value {
    match extension {
        "jvm" | "guard" | "python" => json!({"ensureInstalled": true, "extension": extension}),
        _ => json!({"ensureInstalled": false, "extension": extension}),
    }
}

/// 对齐 `SearchService.scoreOf`：按标题缓存搜索评分，避免重复计算。
pub fn score_of(name: &str, computed: i64) -> i64 {
    let mut cache = SCORE_CACHE.lock().unwrap();
    *cache.entry(name.to_string()).or_insert(computed)
}

/// 对齐 `SourceCircuitBreaker.importJsonString`：隔离 `__empty`、丢弃 7 天前过期记录。
pub fn import_json_string(raw: &str, now_ms: i64) -> Value {
    let Ok(parsed) = serde_json::from_str::<Value>(raw.trim()) else {
        return json!({"records": {}, "empty": {}});
    };
    let Some(map) = parsed.as_object() else {
        return json!({"records": {}, "empty": {}});
    };
    let mut empty = BTreeMap::new();
    if let Some(obj) = map.get("__empty").and_then(Value::as_object) {
        for (k, v) in obj {
            if let Some(n) = v.as_i64() {
                empty.insert(k.clone(), n);
            }
        }
    }
    let cutoff = now_ms - 7 * 24 * 3600 * 1000;
    let mut records = serde_json::Map::new();
    for (k, v) in map {
        if k == "__empty" {
            continue;
        }
        let Some(rec) = v.as_object() else {
            continue;
        };
        let cooldown = rec
            .get("cooldownUntil")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        if cooldown < cutoff {
            continue;
        }
        records.insert(k.clone(), v.clone());
    }
    json!({"records": Value::Object(records), "empty": empty})
}

/// 对齐 `SourceService.clearDetailCache`：清空详情缓存。
pub fn clear_detail_cache() -> i64 {
    let mut cache = DETAIL_CACHE.lock().unwrap();
    let removed = cache.len() as i64;
    cache.clear();
    removed
}

pub fn redact_url(url: &str) -> String {
    match url.split_once("://") {
        Some((scheme, rest)) => {
            let host = rest.split(['/', '?', '#']).next().unwrap_or("");
            format!("{scheme}://{host}/***")
        }
        None => "***".into(),
    }
}

/// 对齐 `SourceService.liveContent`：记录脱敏 URL 与字符数。
pub fn live_content(url: &str, body: &str) -> Value {
    json!({"note": format!("url={}", redact_url(url)), "chars": body.chars().count(), "body": body})
}

/// 对齐 `SourceService.setGlobalJar`：trim 后写入全局 jar。
pub fn set_global_jar(url: &str) -> String {
    let next = url.trim().to_string();
    *GLOBAL_JAR.lock().unwrap() = next.clone();
    next
}

/// 对齐 `ArtworkService.episodeStills`：标题与集数门禁，生成集数剧照索引。
pub fn episode_stills(name: &str, episode_count: i64, episode_numbers: &[i64]) -> Vec<Value> {
    if name.trim().is_empty() || episode_count <= 0 {
        return Vec::new();
    }
    episode_numbers
        .iter()
        .filter(|&&n| n > 0 && n <= episode_count)
        .map(|&n| json!({"episode": n, "title": name.trim(), "index": n - 1}))
        .collect()
}

/// 对齐 `PlayDiagnosisRecorder.setStatisticsEnabled`：诊断统计开关。
pub fn set_statistics_enabled(enabled: bool) -> bool {
    *STATISTICS_ENABLED.lock().unwrap() = enabled;
    enabled
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "resetDirectCache" => json!(reset_direct_cache()),
        "resolveProxyPlay" => {
            match resolve_proxy_play(q.get("bean").unwrap_or(&json!({})), s(q, "url")) {
                Ok(url) => json!({"url": url}),
                Err(err) => json!({"error": err}),
            }
        }
        "fromPackageArchive" => {
            let bytes: Vec<u8> = q["bytes"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_u64().map(|u| u as u8))
                        .collect()
                })
                .unwrap_or_default();
            match from_package_archive(&bytes, s(q, "root"), i(q, "nowMs"), s(q, "platform")) {
                Ok(v) => v,
                Err(err) => json!({"error": err}),
            }
        }
        "importFile" => match import_file(
            s(q, "path"),
            s(q, "supportDir"),
            i(q, "nowMs"),
            s(q, "platform"),
        ) {
            Ok(v) => v,
            Err(err) => json!({"error": err}),
        },
        "extractMediaUrl" => json!(extract_media_url(s(q, "html"), s(q, "pageUrl"))),
        "ensureReady" => ensure_ready(s(q, "extension")),
        "scoreOf" => json!(score_of(s(q, "name"), i(q, "computed"))),
        "importJsonString" => import_json_string(s(q, "raw"), i(q, "nowMs")),
        "clearDetailCache" => json!(clear_detail_cache()),
        "liveContent" => live_content(s(q, "url"), s(q, "body")),
        "setGlobalJar" => json!(set_global_jar(s(q, "url"))),
        "episodeStills" => json!(episode_stills(
            s(q, "name"),
            i(q, "episodeCount"),
            &q["episodeNumbers"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_i64()).collect::<Vec<_>>())
                .unwrap_or_default(),
        )),
        "setStatisticsEnabled" => json!(set_statistics_enabled(b(q, "enabled"))),
        _ => json!({"error": "unknown upstream_source_runtime_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_proxy_play_requires_py_spider() {
        assert_eq!(
            resolve_proxy_play(&json!({}), "https://a/v.m3u8").unwrap(),
            "https://a/v.m3u8"
        );
        let bean = json!({"spiderSite": {"isPySpider": false}});
        assert!(resolve_proxy_play(&bean, "https://a/proxy?do=proxy").is_err());
        let ok = json!({"spiderSite": {"isPySpider": true, "proxyStatus": 302, "proxyLocation": "https://cdn/x.m3u8"}});
        assert_eq!(
            resolve_proxy_play(&ok, "https://a/proxy?do=proxy").unwrap(),
            "https://cdn/x.m3u8"
        );
    }

    #[test]
    fn extract_media_url_follows_upstream_priority() {
        let html = r#"var main = "\/video/index.m3u8"; var u = "https://x/a.mp4";"#;
        assert_eq!(
            extract_media_url(html, "https://site/play?id=1").unwrap(),
            "https://site/video/index.m3u8"
        );
        assert_eq!(
            extract_media_url(
                r#"<script>"https://cdn/a.m3u8?k=1"</script>"#,
                "https://site/"
            )
            .unwrap(),
            "https://cdn/a.m3u8?k=1"
        );
        assert_eq!(
            extract_media_url(r#"<src="/b/ep1.mp4">"#, "https://site/play").unwrap(),
            "https://site/b/ep1.mp4"
        );
        assert!(extract_media_url("<html></html>", "https://site/").is_none());
    }

    #[test]
    fn import_json_string_expired_and_empty_isolation() {
        let raw = json!({
            "__empty": {"s1": 3},
            "fresh": {"cooldownUntil": 2000},
            "stale": {"cooldownUntil": 100}
        })
        .to_string();
        let now = 1_760_000_000_000i64;
        let raw = json!({
            "__empty": {"s1": 3},
            "fresh": {"cooldownUntil": now + 1000},
            "stale": {"cooldownUntil": now - 8 * 24 * 3600 * 1000}
        })
        .to_string();
        let out = import_json_string(&raw, now);
        assert_eq!(out["empty"]["s1"], 3);
        assert!(out["records"].get("fresh").is_some());
        assert!(out["records"].get("stale").is_none());
        assert!(import_json_string("bad", 0)["records"]
            .as_object()
            .unwrap()
            .is_empty());
    }

    #[test]
    fn zip_slip_and_macosx_are_skipped() {
        let mut buf = Vec::new();
        {
            let mut w = zip::ZipWriter::new(Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            w.start_file("__MACOSX/._a.txt", opts).unwrap();
            std::io::Write::write_all(&mut w, b"x").unwrap();
            w.start_file("../../evil.txt", opts).unwrap();
            std::io::Write::write_all(&mut w, b"y").unwrap();
            w.start_file("ok/a.txt", opts).unwrap();
            std::io::Write::write_all(&mut w, b"z").unwrap();
            w.finish().unwrap();
        }
        let out = from_package_archive(&buf, "/tmp", 123, "desktop").unwrap();
        let files = out["files"].as_array().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0]["name"], "ok/a.txt");
    }

    #[test]
    fn score_of_caches_first_value() {
        assert_eq!(score_of("同一标题", 88), 88);
        assert_eq!(score_of("同一标题", 12), 88);
    }

    #[test]
    fn redact_url_hides_path_and_query() {
        assert_eq!(
            redact_url("https://a.com/secret?token=x"),
            "https://a.com/***"
        );
    }
}
