//! 猫源（NodeCatVod）纯决策层（对齐上游 `services/js_spider/node_cat_vod.dart`）。
//!
//! 稳定端口派生、自指回环地址改写、错误脱敏与分区配置压平。端口段 19870–19929
//! 避开取流 JVM 的 19970–19999 与本机中继 9978。

use regex::Regex;
use serde_json::{json, Map, Value};

use super::app_log::{error_brief, redact_url};

const SECTION_KEYS: &[&str] = &["video", "read", "comic", "music", "pan"];
const PASSTHROUGH_KEYS: &[&str] = &[
    "parses", "lives", "live", "spider", "flags", "hosts", "headers", "wallpaper", "danmaku",
    "doh", "ads", "proxy", "rules", "jarCache",
];

/// 按猫源 id 派生稳定端口（UTF-16 codeUnits 与 Dart 一致）。
pub fn cat_vod_stable_port(id: &str) -> u16 {
    let mut hash: u32 = 0;
    for unit in id.encode_utf16() {
        hash = (hash.wrapping_mul(31).wrapping_add(unit as u32)) & 0x7fff_ffff;
    }
    19870 + (hash % 60) as u16
}

/// 把 bundle 返回的自指绝对地址改写成稳定本机中继地址 `<relayBase>/nodecat/<id>`。
pub fn rewrite_cat_vod_loopback_urls(body: &str, relay_base: &str, id: &str, port: u16) -> String {
    let base = relay_base.trim();
    if body.is_empty() || base.is_empty() || port == 0 || id.is_empty() {
        return body.to_string();
    }
    let stable = format!("{base}/nodecat/{id}");
    body.replace(&format!("http://127.0.0.1:{port}"), &stable)
        .replace(&format!("http://localhost:{port}"), &stable)
}

/// 从猫源错误响应里只取可读结论，不把完整 JSON / 堆栈 / 带凭据地址抛给上层。
pub fn node_cat_error_detail(body: &str, error: &str) -> String {
    let mut detail = error.trim().to_string();
    let text = body.trim();
    if !text.is_empty() {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(text) {
            for key in ["error", "message", "msg", "detail"] {
                if let Some(s) = map.get(key).and_then(Value::as_str) {
                    if !s.trim().is_empty() {
                        detail = s.trim().to_string();
                        break;
                    }
                }
            }
        } else if detail.is_empty() {
            detail = text.to_string();
        }
    }
    if detail.is_empty() {
        return String::new();
    }
    let lower = detail.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return redact_url(&detail);
    }
    let re_userinfo = Regex::new(r"(?i)(https?://)[^/@\s]+@").unwrap();
    let without_userinfo = re_userinfo.replace_all(&detail, "${1}<redacted>@");
    error_brief(&without_userinfo)
}

fn add_site(sites: &mut Vec<Value>, seen: &mut std::collections::HashSet<String>, raw: &Value) {
    let Some(map) = raw.as_object() else {
        return;
    };
    let key = map.get("key").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if key.is_empty() || !seen.insert(key) {
        return;
    }
    sites.push(Value::Object(map.clone()));
}

fn add_sites(
    sites: &mut Vec<Value>,
    seen: &mut std::collections::HashSet<String>,
    raw: Option<&Value>,
) {
    if let Some(Value::Array(arr)) = raw {
        for item in arr {
            add_site(sites, seen, item);
        }
    }
}

/// 把 CatVodOpen `/config` 的分区结构压平成 TVBox 订阅配置，并把 `api` 改写成
/// `nodecat://<id>/spider/...`。
pub fn flatten_cat_vod_config(config: &Value, id: &str) -> Value {
    let Some(root) = config.as_object() else {
        return config.clone();
    };
    let mut sites: Vec<Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for section in SECTION_KEYS {
        if let Some(map) = root.get(*section).and_then(Value::as_object) {
            add_sites(&mut sites, &mut seen, map.get("sites"));
        }
    }
    add_sites(&mut sites, &mut seen, root.get("sites"));
    if let Some(wrapper) = root.get("config").and_then(Value::as_object) {
        match wrapper.get("sites") {
            Some(Value::Array(_)) => add_sites(&mut sites, &mut seen, wrapper.get("sites")),
            Some(Value::Object(m)) => add_sites(&mut sites, &mut seen, m.get("list")),
            _ => {}
        }
    }
    let re_absolute =
        Regex::new(r"(?i)^https?://(?:127\.0\.0\.1|localhost):\d+(/spider/.*)$").unwrap();
    for site in &mut sites {
        let Some(map) = site.as_object_mut() else {
            continue;
        };
        let mut api = map
            .get("api")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if let Some(caps) = re_absolute.captures(&api) {
            api = caps.get(1).unwrap().as_str().trim().to_string();
        }
        if api.is_empty() {
            let mut key = map
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if let Some(stripped) = key.strip_prefix("nodejs_") {
                key = stripped.to_string();
            }
            let r#type = map
                .get("type")
                .and_then(Value::as_i64)
                .unwrap_or(3);
            if !key.is_empty() {
                api = format!("/spider/{key}/{type}");
            }
        }
        if api.starts_with("/spider/") {
            api = format!("nodecat://{id}{api}");
        }
        if !api.is_empty() {
            map.insert("api".to_string(), Value::String(api));
        }
        map.entry("type").or_insert(Value::Number(3.into()));
    }
    let mut out = Map::new();
    for key in PASSTHROUGH_KEYS {
        if let Some(v) = root.get(*key) {
            out.insert((*key).to_string(), v.clone());
        }
    }
    out.insert("sites".to_string(), Value::Array(sites));
    Value::Object(out)
}

pub fn handle(args: &Value) -> Value {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "stablePort" => {
            json!({ "port": cat_vod_stable_port(args.get("id").and_then(Value::as_str).unwrap_or("")) })
        }
        "rewriteLoopback" => {
            let body = args.get("body").and_then(Value::as_str).unwrap_or("");
            let base = args.get("relayBase").and_then(Value::as_str).unwrap_or("");
            let id = args.get("id").and_then(Value::as_str).unwrap_or("");
            let port = args.get("port").and_then(Value::as_u64).unwrap_or(0) as u16;
            json!({ "body": rewrite_cat_vod_loopback_urls(body, base, id, port) })
        }
        "errorDetail" => {
            let body = args.get("body").and_then(Value::as_str).unwrap_or("");
            let error = args.get("error").and_then(Value::as_str).unwrap_or("");
            json!({ "detail": node_cat_error_detail(body, error) })
        }
        "flattenConfig" => {
            let config = args.get("config").cloned().unwrap_or(Value::Null);
            let id = args.get("id").and_then(Value::as_str).unwrap_or("");
            json!({ "config": flatten_cat_vod_config(&config, id) })
        }
        _ => json!({ "error": "unknown node cat action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_port_is_deterministic_and_in_range() {
        let p = cat_vod_stable_port("nodejs_douban");
        assert!((19870..=19929).contains(&p));
        assert_eq!(p, cat_vod_stable_port("nodejs_douban"));
        assert_ne!(p, cat_vod_stable_port("other_cat"));
    }

    #[test]
    fn rewrites_loopback_urls() {
        let body = r#"{"pic":"http://127.0.0.1:19880/imageProxy?url=https://x/a.jpg"}"#;
        let out = rewrite_cat_vod_loopback_urls(body, "http://127.0.0.1:9978", "cat1", 19880);
        assert!(out.contains("http://127.0.0.1:9978/nodecat/cat1/imageProxy"));
    }

    #[test]
    fn redacts_error_detail_and_flattens_config() {
        let d = node_cat_error_detail(
            r#"{"error":"https://x.com/a?token=secret"}"#,
            "",
        );
        assert!(!d.contains("secret"));
        assert!(d.contains("<token>"));
        let cfg = json!({
            "video": {"sites": [{"key": "nodejs_douban", "api": "http://127.0.0.1:19880/spider/douban/3"}]},
            "read": {"sites": [{"key": "nodejs_douban", "api": "/spider/douban/3"}]},
            "lives": ["a"]
        });
        let flat = flatten_cat_vod_config(&cfg, "cat1");
        assert_eq!(flat["sites"].as_array().unwrap().len(), 1);
        assert_eq!(flat["sites"][0]["api"], "nodecat://cat1/spider/douban/3");
        assert_eq!(flat["lives"][0], "a");
    }
}
