//! 弹幕显示偏好与屏蔽词规则（对齐上游 `services/danmaku/danmaku_settings.dart`）。
//!
//! - 接口清单修订号 rev2：旧配置读取时一次性把内置项开关回默认（仅炊烟袅袅开），
//!   用户自定义项保留原状态；非法地址剔除、尾斜杠归一、同地址去重；
//! - 区域比例 0.1..1.0，旧版字符串区域 threeQuarter/half/quarter 一次性迁移；
//! - 一起看聊天浮窗弹幕速度默认 48px/s，钳制 20..200；
//! - 屏蔽词按行/逗号/顿号/分号切分，`/正则/` 不区分大小写，其余按子串包含。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const ENDPOINTS_REV: i64 = 2;
pub const REGION_MIN: f64 = 0.1;
pub const REGION_MAX: f64 = 1.0;

static BLOCK_SPLIT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[\r\n,，、;；]+").unwrap());

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn f64f(v: &Value, key: &str) -> Option<f64> {
    v.get(key)
        .and_then(|x| x.as_f64().or_else(|| x.as_i64().map(|n| n as f64)))
}
fn bf(v: &Value, key: &str) -> Option<bool> {
    match v.get(key) {
        Some(Value::Bool(b)) => Some(*b),
        Some(Value::Number(n)) => Some(n.as_i64().unwrap_or(0) != 0),
        Some(Value::String(t)) => match t.trim().to_lowercase().as_str() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

pub fn legacy_region_ratio(region: &str) -> f64 {
    match region.trim() {
        "threeQuarter" => 0.75,
        "half" => 0.5,
        "quarter" => 0.25,
        _ => 1.0,
    }
}

/// 对齐 `lib/services/danmaku/danmaku_endpoints.dart::normalizeEndpointBase`：
/// 无 scheme 补 https://、去尾斜杠、仅允许 http(s) 且主机为 ASCII 合法字符。
pub fn normalize_endpoint_base(raw: &str) -> String {
    crate::services::v360_upstream_executable_assertions_ops::upstream_normalize_endpoint_base(raw)
}

/// 显示名兜底：host（去 www. 前缀），对齐 `endpointLabel`。
pub fn endpoint_label(raw: &str) -> String {
    let base = normalize_endpoint_base(raw);
    if base.is_empty() {
        return String::new();
    }
    base.split("://")
        .nth(1)
        .unwrap_or("")
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .trim_start_matches("www.")
        .to_string()
}

/// 拼接口路径（base 先归一；path 以 / 开头），对齐 `joinApi`。
pub fn join_api(base: &str, path: &str) -> String {
    format!("{}{}", normalize_endpoint_base(base), path)
}

pub fn normalize_block_words(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for part in BLOCK_SPLIT_RE.split(raw) {
        let word = part.trim();
        if word.is_empty() {
            continue;
        }
        let is_regex = word.len() > 2 && word.starts_with('/') && word.ends_with('/');
        let key = if is_regex { word.to_string() } else { word.to_lowercase() };
        if seen.insert(key) {
            out.push(word.to_string());
        }
    }
    out
}

pub fn is_danmaku_blocked(text: &str, block_words: &[String]) -> bool {
    if block_words.is_empty() || text.is_empty() {
        return false;
    }
    let lower = text.to_lowercase();
    for word in block_words {
        if word.len() > 2 && word.starts_with('/') && word.ends_with('/') {
            let pattern = &word[1..word.len() - 1];
            if let Ok(re) = Regex::new(&format!("(?i){pattern}")) {
                if re.is_match(text) {
                    return true;
                }
            }
            continue;
        }
        if lower.contains(&word.to_lowercase()) {
            return true;
        }
    }
    false
}

pub fn parse_settings(raw: &Value) -> Value {
    let defaults = json!({
        "enabled": false,
        "regionRatio": 1.0,
        "fontSize": 24.0,
        "opacity": 0.85,
        "density": 1.0,
        "speed": 110.0,
        "offset": 0.0,
        "endpointsRev": ENDPOINTS_REV,
        "partyChatSpeed": 48.0,
        "blockWords": [],
    });
    if !raw.is_object() {
        return defaults;
    }
    let rev = raw.get("endpointsRev").and_then(Value::as_i64).unwrap_or(1);
    let mut stored: Vec<Value> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let builtin_defaults = json!([
        {"name": "炊烟袅袅", "url": "https://dm.smone.org/", "enabled": true},
        {"name": "弹幕库", "url": "https://api.danmu.icu/", "enabled": false}
    ]);
    let is_builtin = |url: &str| -> bool {
        builtin_defaults
            .as_array()
            .unwrap()
            .iter()
            .any(|e| s(e, "url").trim_end_matches('/') == url)
    };
    if let Some(list) = raw.get("endpoints").and_then(Value::as_array) {
        for e in list {
            let url = normalize_endpoint_base(s(e, "url"));
            if url.is_empty() || !seen.insert(url.clone()) {
                continue;
            }
            let name = s(e, "name").trim().to_string();
            stored.push(json!({
                "name": if name.is_empty() { "自定义接口".to_string() } else { name },
                "url": url,
                "enabled": bf(e, "enabled").unwrap_or(true),
            }));
        }
    }
    let endpoints: Vec<Value> = if stored.is_empty() {
        builtin_defaults.as_array().unwrap().clone()
    } else if rev < ENDPOINTS_REV {
        // 旧配置：内置项开关回默认，用户自定义项保留原状态。
        let mut merged: Vec<Value> = builtin_defaults.as_array().unwrap().clone();
        for e in stored {
            if !is_builtin(s(&e, "url")) {
                merged.push(e);
            }
        }
        merged
    } else {
        stored
    };
    let region_ratio = match f64f(raw, "regionRatio") {
        Some(v) if v.is_finite() => v.clamp(REGION_MIN, REGION_MAX),
        _ => legacy_region_ratio(s(raw, "region")),
    };
    let party_chat_speed = f64f(raw, "partyChatSpeed")
        .unwrap_or(48.0)
        .clamp(20.0, 200.0);
    let mut block_words = Vec::new();
    if let Some(arr) = raw.get("blockWords").and_then(Value::as_array) {
        let text = arr.iter().map(|v| v.as_str().unwrap_or("")).collect::<Vec<_>>().join("\n");
        block_words = normalize_block_words(&text);
    } else if let Some(text) = raw.get("blockWords").and_then(Value::as_str) {
        block_words = normalize_block_words(text);
    }
    json!({
        "enabled": bf(raw, "enabled").unwrap_or(false),
        "regionRatio": region_ratio,
        "fontSize": f64f(raw, "fontSize").unwrap_or(24.0),
        "opacity": f64f(raw, "opacity").unwrap_or(0.85),
        "density": f64f(raw, "density").unwrap_or(1.0),
        "speed": f64f(raw, "speed").unwrap_or(110.0),
        "offset": f64f(raw, "offset").unwrap_or(0.0),
        "endpoints": endpoints,
        "endpointsRev": ENDPOINTS_REV,
        "partyChatSpeed": party_chat_speed,
        "blockWords": block_words,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "legacyRegionRatio" => json!({ "ratio": legacy_region_ratio(s(q, "region")) }),
        "normalizeEndpointBase" => json!({ "url": normalize_endpoint_base(s(q, "url")) }),
        "endpointLabel" => json!({ "label": endpoint_label(s(q, "url")) }),
        "joinApi" => json!({ "url": join_api(s(q, "base"), s(q, "path")) }),
        "normalizeBlockWords" => json!({ "words": normalize_block_words(s(q, "raw")) }),
        "isBlocked" => {
            let words: Vec<String> = q
                .get("blockWords")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(|x| x.to_string()).collect())
                .unwrap_or_default();
            json!({ "blocked": is_danmaku_blocked(s(q, "text"), &words) })
        }
        "parseSettings" => parse_settings(q.get("settings").unwrap_or(q)),
        _ => json!({ "error": "unknown danmaku_settings_rules action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn legacy_region_migrates_and_party_speed_clamps() {
        let r = parse_settings(&json!({"region": "half", "partyChatSpeed": 999}));
        assert_eq!(r["regionRatio"], 0.5);
        assert_eq!(r["partyChatSpeed"], 200.0);
        assert_eq!(r["endpointsRev"], ENDPOINTS_REV);
    }

    #[test]
    fn rev1_resets_builtin_endpoints_but_keeps_custom() {
        let r = parse_settings(&json!({
            "endpointsRev": 1,
            "endpoints": [
                {"name": "炊烟袅袅", "url": "https://dm.smone.org/", "enabled": false},
                {"name": "我的", "url": "https://my.test/api/", "enabled": false}
            ]
        }));
        let eps = r["endpoints"].as_array().unwrap();
        assert_eq!(eps[0]["enabled"], true);
        assert_eq!(eps[1]["enabled"], false);
    }

    #[test]
    fn endpoint_label_and_join_api_match_upstream() {
        assert_eq!(endpoint_label("https://www.a.test/x"), "a.test");
        assert_eq!(join_api("a.test/", "/api/v2/x"), "https://a.test/api/v2/x");
        assert_eq!(normalize_endpoint_base(" https://a.test/x/// "), "https://a.test/x");
        assert_eq!(normalize_endpoint_base("ftp://a.test"), "");
        assert_eq!(normalize_endpoint_base("不是地址"), "");
    }

    #[test]
    fn block_words_regex_and_substring() {
        let words = normalize_block_words("广告，/^spam\\d+/、广告");
        assert_eq!(words.len(), 2);
        assert!(is_danmaku_blocked("这是一条广告", &words));
        assert!(is_danmaku_blocked("SPAM123 消息", &words));
        assert!(!is_danmaku_blocked("正常弹幕", &words));
    }
}
