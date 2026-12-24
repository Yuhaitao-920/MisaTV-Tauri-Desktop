//! 对齐上游 `services/live/live_ua_policy.dart`：用户自定义直播 UA 策略。
//! 优先级：命中接口规则 > 订阅自带 ua > 全局默认 UA；规则靠前者优先，
//! 正则写错退化为包含匹配，不丢规则。
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

static RE_REGEX_META: Lazy<Regex> = Lazy::new(|| Regex::new(r"[*()\[\]\\|^$+?]").unwrap());

fn as_str<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn live_header_value(headers: &Value, name: &str) -> String {
    headers
        .as_object()
        .and_then(|m| {
            m.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
        })
        .and_then(|(_, v)| v.as_str())
        .unwrap_or("")
        .to_string()
}

pub fn with_live_header(headers: &Value, value: &str) -> Value {
    let mut out = serde_json::Map::new();
    if let Some(m) = headers.as_object() {
        for (k, v) in m {
            if !k.eq_ignore_ascii_case("user-agent") {
                out.insert(k.clone(), v.clone());
            }
        }
    }
    out.insert("User-Agent".into(), json!(value));
    Value::Object(out)
}

fn rule_matches(pattern: &str, ua: &str, lower_url: &str) -> bool {
    if ua.trim().is_empty() {
        return false;
    }
    if !RE_REGEX_META.is_match(pattern) {
        return lower_url.contains(&pattern.to_ascii_lowercase());
    }
    match Regex::new(&format!("(?i){pattern}")) {
        Ok(re) => re.is_match(lower_url),
        Err(_) => lower_url.contains(&pattern.to_ascii_lowercase()),
    }
}

pub fn match_rule(url: &str, policy: &Value) -> Option<String> {
    if url.is_empty() {
        return None;
    }
    let lower = url.to_ascii_lowercase();
    let rules = policy.get("rules").and_then(Value::as_array)?;
    for rule in rules {
        let pattern = as_str(rule, "pattern").trim();
        let ua = as_str(rule, "ua").trim();
        if pattern.is_empty() || ua.is_empty() {
            continue;
        }
        if rule_matches(pattern, ua, &lower) {
            return Some(ua.to_string());
        }
    }
    None
}

pub fn resolve(url: &str, subscription_ua: &str, policy: &Value) -> String {
    if let Some(hit) = match_rule(url, policy) {
        if !hit.is_empty() {
            return hit;
        }
    }
    let sub = subscription_ua.trim();
    if !sub.is_empty() {
        return sub.to_string();
    }
    as_str(policy, "defaultUa").trim().to_string()
}

pub fn resolve_live_stream_ua(url: &str, current_ua: &str, policy: &Value) -> String {
    match_rule(url, policy).unwrap_or_else(|| resolve(url, current_ua, policy))
}

pub fn apply_live_stream_ua(headers: &Value, url: &str, policy: &Value) -> Value {
    let current = live_header_value(headers, "user-agent");
    let ua = resolve_live_stream_ua(url, &current, policy);
    if ua.is_empty() {
        headers.clone()
    } else {
        with_live_header(headers, &ua)
    }
}

/// 宽容解析：字段缺失 / 类型不对退回默认值，同一 pattern 只保留第一条。
pub fn parse_policy(q: &Value) -> Value {
    let raw_default = as_str(q, "defaultUa");
    let raw_default = if raw_default.is_empty() { as_str(q, "ua") } else { raw_default };
    let default_ua = raw_default.trim().to_string();
    let mut rules: Vec<Value> = Vec::new();
    if let Some(items) = q.get("rules").and_then(Value::as_array) {
        for item in items {
            if !item.is_object() {
                continue;
            }
            let raw_pattern = as_str(item, "pattern");
            let raw_pattern = if raw_pattern.is_empty() { as_str(item, "host") } else { raw_pattern };
            let pattern = raw_pattern.trim().to_string();
            let ua = as_str(item, "ua").trim().to_string();
            if pattern.is_empty() || ua.is_empty() {
                continue;
            }
            let dup = rules.iter().any(|r| {
                as_str(r, "pattern").eq_ignore_ascii_case(&pattern)
            });
            if dup {
                continue;
            }
            rules.push(json!({ "pattern": pattern, "ua": ua }));
        }
    }
    json!({ "defaultUa": default_ua, "rules": rules, "ruleCount": rules.len() })
}

pub fn parse_policy_string(text: &str) -> Value {
    if text.trim().is_empty() {
        return json!({ "defaultUa": "", "rules": [], "ruleCount": 0 });
    }
    match serde_json::from_str::<Value>(text) {
        Ok(v) if v.is_object() => parse_policy(&v),
        _ => json!({ "defaultUa": "", "rules": [], "ruleCount": 0 }),
    }
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("resolve");
    let policy_val = q.get("policy").cloned().unwrap_or_else(|| {
        match q.get("policyJson").and_then(Value::as_str) {
            Some(s) => parse_policy_string(s),
            None => json!({ "defaultUa": "", "rules": [] }),
        }
    });
    let policy = parse_policy(&policy_val);
    let url = as_str(q, "url");
    match action {
        "parse" => policy,
        "matchRule" => json!({ "ua": match_rule(url, &policy) }),
        "apply" => apply_live_stream_ua(
            q.get("headers").unwrap_or(&json!({})),
            url,
            &policy,
        ),
        "liveHeaderValue" => json!({
            "value": live_header_value(q.get("headers").unwrap_or(&json!({})), as_str(q, "name"))
        }),
        "withLiveHeader" => with_live_header(
            q.get("headers").unwrap_or(&json!({})),
            as_str(q, "value"),
        ),
        _ => json!({
            "ua": resolve_live_stream_ua(url, as_str(q, "subscriptionUa"), &policy),
            "ruleUa": match_rule(url, &policy),
            "policy": policy,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_beats_subscription_beats_default() {
        let p = parse_policy(&json!({
            "defaultUa": "GlobalUA",
            "rules": [{"pattern": "live.ottiptv.cc", "ua": "OttUA"}]
        }));
        assert_eq!(resolve("https://live.ottiptv.cc/a.m3u8", "SubUA", &p), "OttUA");
        assert_eq!(resolve("https://other.cc/a.m3u8", "SubUA", &p), "SubUA");
        assert_eq!(resolve("https://other.cc/a.m3u8", "", &p), "GlobalUA");
    }

    #[test]
    fn invalid_regex_falls_back_to_contains() {
        let p = parse_policy(&json!({
            "rules": [{"pattern": "[unclosed", "ua": "FallbackUA"}]
        }));
        assert_eq!(match_rule("https://a.cc/[unclosed/x", &p), Some("FallbackUA".into()));
    }

    #[test]
    fn parse_dedupes_first_wins_and_ignores_bad() {
        let p = parse_policy_string(r#"{"defaultUa":" D ","rules":[
            {"pattern":"Host","ua":"First"},
            {"pattern":"host","ua":"Second"},
            {"pattern":"","ua":"Ignored"}
        ]}"#);
        assert_eq!(p["ruleCount"], 1);
        assert_eq!(p["rules"][0]["ua"], "First");
        assert_eq!(p["defaultUa"], "D");
        assert_eq!(parse_policy_string("{bad"), json!({"defaultUa":"","rules":[],"ruleCount":0}));
    }

    #[test]
    fn apply_replaces_case_variants_without_losing_other_headers() {
        let h = json!({"user-agent": "Old", "Referer": "https://a/"});
        let p = parse_policy(&json!({"rules": [{"pattern": "a.cc", "ua": "New"}]}));
        let out = apply_live_stream_ua(&h, "https://a.cc/1.m3u8", &p);
        assert_eq!(out["User-Agent"], "New");
        assert_eq!(out["Referer"], "https://a/");
        assert!(out.get("user-agent").is_none());
    }
}
