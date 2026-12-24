//! 对齐上游 `services/config_parser.dart` 补充规则：超时限幅、导入报告、多仓形态与订阅正文判定。
use serde_json::{json, Value};

pub const DEFAULT_SITE_TIMEOUT: i64 = 15;
pub const SITE_TIMEOUT_MIN: i64 = 5;
pub const SITE_TIMEOUT_MAX: i64 = 60;
pub const LIVE_TIMEOUT_MIN: i64 = 5;
pub const LIVE_TIMEOUT_MAX: i64 = 30;

pub fn clamp_site_timeout(v: i64) -> i64 {
    if v <= 0 { DEFAULT_SITE_TIMEOUT }
    else if v < SITE_TIMEOUT_MIN { SITE_TIMEOUT_MIN }
    else if v > SITE_TIMEOUT_MAX { SITE_TIMEOUT_MAX }
    else { v }
}

pub fn clamp_live_timeout(v: i64) -> i64 {
    if v <= 0 { DEFAULT_SITE_TIMEOUT }
    else if v < LIVE_TIMEOUT_MIN { LIVE_TIMEOUT_MIN }
    else if v > LIVE_TIMEOUT_MAX { LIVE_TIMEOUT_MAX }
    else { v }
}

pub fn looks_like_subscribe_json(text: &str) -> bool {
    let t = text.trim();
    if !t.starts_with('{') {
        return false;
    }
    let head: String = t.chars().take(4096).collect();
    let re = regex::Regex::new(r#""(sites|lives|live|urls|spider|parses|wallpaper|danmaku)"\s*:"#).unwrap();
    re.is_match(&head)
}

pub fn looks_like_json_body(body: &str) -> bool {
    let head = body.trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n']);
    head.starts_with('{') || head.starts_with('[')
}

pub fn build_import_report(items: &[Value]) -> Value {
    let mut ok = 0i64;
    let mut skipped = 0i64;
    let mut degraded = 0i64;
    for it in items {
        match it.get("status").and_then(Value::as_str).unwrap_or("") {
            "OK" => ok += 1,
            "SKIP" => skipped += 1,
            _ => degraded += 1,
        }
    }
    json!({
        "total": items.len(),
        "ok": ok,
        "skipped": skipped,
        "degraded": degraded,
        "allOk": degraded == 0 && skipped == 0,
    })
}

fn str_field(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn add_entry(out: &mut Vec<Value>, element: &Value, fallback_name: &str) {
    let (mut name, mut url) = (fallback_name.to_string(), String::new());
    if element.is_object() {
        let n = str_field(element, "name");
        if !n.is_empty() {
            name = n;
        }
        url = str_field(element, "url");
        if url.is_empty() {
            url = str_field(element, "api");
        }
    } else if let Some(s) = element.as_str() {
        url = s.trim().to_string();
    }
    if !url.is_empty() {
        out.push(json!({ "name": name.trim(), "url": url }));
    }
}

/// 多仓形态：顶层数组、`urls` 数组/映射、`data`/`config` 包装、与空 `sites` 并存。
pub fn parse_collection(root: &Value) -> Option<Vec<Value>> {
    let raw = if root.is_array() {
        root.clone()
    } else if root.is_object() {
        let mut candidate = root.get("urls").cloned();
        if candidate.is_none() || (!candidate.as_ref().unwrap().is_array() && !candidate.as_ref().unwrap().is_object()) {
            for key in ["data", "config"] {
                if let Some(wrapper) = root.get(key) {
                    if let Some(urls) = wrapper.get("urls") {
                        if urls.is_array() || urls.is_object() {
                            candidate = Some(urls.clone());
                            break;
                        }
                    }
                }
            }
        }
        candidate?
    } else {
        return None;
    };
    let mut out = Vec::new();
    if let Some(arr) = raw.as_array() {
        for e in arr {
            add_entry(&mut out, e, "");
        }
    } else if let Some(map) = raw.as_object() {
        for (k, v) in map {
            add_entry(&mut out, v, k);
        }
    } else {
        return None;
    }
    if out.is_empty() { None } else { Some(out) }
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "clampSiteTimeout" => json!({ "timeout": clamp_site_timeout(q.get("timeout").and_then(Value::as_i64).unwrap_or(0)) }),
        "clampLiveTimeout" => json!({ "timeout": clamp_live_timeout(q.get("timeout").and_then(Value::as_i64).unwrap_or(0)) }),
        "looksLikeSubscribeJson" => json!({ "ok": looks_like_subscribe_json(q.get("text").and_then(Value::as_str).unwrap_or("")) }),
        "looksLikeJsonBody" => json!({ "ok": looks_like_json_body(q.get("body").and_then(Value::as_str).unwrap_or("")) }),
        "buildImportReport" => {
            let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            build_import_report(&items)
        }
        "parseCollection" => match q.get("json").and_then(parse_collection) {
            Some(entries) => json!({ "ok": true, "entries": entries }),
            None => json!({ "ok": false, "entries": [] }),
        },
        _ => json!({ "error": "unknown config_parser_rules_ex action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeouts_clamped() {
        assert_eq!(clamp_site_timeout(0), 15);
        assert_eq!(clamp_site_timeout(1), 5);
        assert_eq!(clamp_site_timeout(120), 60);
        assert_eq!(clamp_live_timeout(120), 30);
        assert_eq!(clamp_live_timeout(12), 12);
    }

    #[test]
    fn subscribe_json_detection() {
        assert!(looks_like_subscribe_json(r#"{"sites":[]}"#));
        assert!(!looks_like_subscribe_json(r#"{"foo":1}"#));
        assert!(looks_like_json_body(" \u{feff}\n[1,2]"));
        assert!(!looks_like_json_body("<!doctype html>"));
    }

    #[test]
    fn import_report_counts() {
        let r = build_import_report(&[json!({ "status": "OK" }), json!({ "status": "SKIP" }), json!({ "status": "DEGRADED" })]);
        assert_eq!(r["total"], 3);
        assert_eq!(r["ok"], 1);
        assert_eq!(r["skipped"], 1);
        assert_eq!(r["degraded"], 1);
        assert_eq!(r["allOk"], false);
    }

    #[test]
    fn collection_all_shapes() {
        let a = parse_collection(&json!([{ "name": "A", "url": "https://a" }])).unwrap();
        assert_eq!(a[0]["name"], "A");
        let b = parse_collection(&json!({ "urls": [{ "api": "https://b" }], "sites": [] })).unwrap();
        assert_eq!(b[0]["url"], "https://b");
        let c = parse_collection(&json!({ "data": { "urls": { "丙": "https://c" } } })).unwrap();
        assert_eq!(c[0]["name"], "丙");
        assert_eq!(c[0]["url"], "https://c");
        assert!(parse_collection(&json!({ "sites": [] })).is_none());
    }
}
