//! 网盘手动 Cookie / Token 输入清洗与校验（对齐上游 `services/drive/drive_cookie_input.dart`）。
//!
//! - 支持原始 Cookie 串、`Cookie:` 请求头、cURL 复制的 `-H 'Cookie: ...'`、每行 `a=b` 与 `Set-Cookie`；
//! - 剔除 Path / Domain / Expires 等属性，同名后者覆盖；
//! - 115 必须同时具备 UID + CID + SEID 三件套；其它盘按任一登录态字段粗筛；
//! - 迅雷 / 光雅走 Token 模式，仅要求非空。

use std::collections::HashSet;

use serde_json::{json, Value};

pub const AUTH_COOKIE_NAMES: &[(&str, &[&str])] = &[
    ("quark", &["__puus", "__pus", "__puuk", "__pusd"]),
    ("uc", &["PUVID", "__puus", "__pus", "drive_uc"]),
    ("baidu", &["BDUSS"]),
    ("115", &["UID", "CID", "SEID"]),
    ("bili", &["SESSDATA"]),
];

pub const COOKIE_DOMAINS: &[(&str, &str)] = &[
    ("quark", "pan.quark.cn"),
    ("uc", "drive.uc.cn"),
    ("baidu", "pan.baidu.com"),
    ("115", "115.com"),
    ("bili", "bilibili.com"),
    ("thunder", "pan.xunlei.com"),
    ("guangya", "guangyapan.com"),
];

const REQUIRED_COOKIE_NAMES: &[(&str, &[&str])] = &[("115", &["UID", "CID", "SEID"])];

const COOKIE_ATTRIBUTES: &[&str] = &[
    "path", "domain", "expires", "max-age", "secure", "httponly", "samesite", "priority", "partitioned",
];

pub fn is_token_drive_provider(provider: &str) -> bool {
    provider == "thunder" || provider == "guangya"
}

pub fn cookie_domain(provider: &str) -> &'static str {
    COOKIE_DOMAINS.iter().find(|(k, _)| *k == provider).map(|(_, v)| *v).unwrap_or("")
}

pub fn normalize_drive_token_input(raw: &str) -> String {
    let mut value = raw.trim().to_string();
    for _ in 0..2 {
        if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            value = value[1..value.len() - 1].trim().to_string();
        }
        if value.to_lowercase().starts_with("bearer ") {
            value = value[7..].trim().to_string();
        }
    }
    if value.starts_with('{') && value.ends_with('}') {
        if let Ok(json) = serde_json::from_str::<Value>(&value) {
            for key in ["refresh_token", "refreshToken", "access_token", "accessToken", "token"] {
                if let Some(s) = json.get(key).and_then(Value::as_str) {
                    if !s.trim().is_empty() {
                        return s.trim().to_string();
                    }
                }
            }
        }
    }
    value
}

pub fn normalize_drive_cookie_input(raw: &str) -> String {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return String::new();
    }
    let prefix = text.to_lowercase().find("cookie:");
    if let Some(p) = prefix {
        text = text[p + 7..].to_string();
    }
    // cURL 里 Cookie 值后面通常跟着引号，取到引号之前即可。
    if let Some(q) = text.find(['\'', '"']) {
        text = text[..q].to_string();
    }
    text = text.replace("\\\r\n", " ").replace("\\\n", " ").replace('\r', "\n");
    let mut jar = std::collections::BTreeMap::<String, String>::new();
    for part in text.split(|c| c == ';' || c == '\n') {
        let seg = part.trim();
        if seg.is_empty() {
            continue;
        }
        let eq = match seg.find('=') {
            Some(i) if i > 0 => i,
            _ => continue,
        };
        let name = seg[..eq].trim();
        let value = seg[eq + 1..].trim();
        if name.is_empty() || value.is_empty() || name.contains(['=', ';', ' ', '\t']) {
            continue;
        }
        if COOKIE_ATTRIBUTES.contains(&name.to_lowercase().as_str()) {
            continue;
        }
        jar.insert(name.to_string(), value.to_string());
    }
    jar.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ")
}

pub fn drive_cookie_names(cookie: &str) -> HashSet<String> {
    let mut names = HashSet::new();
    for part in cookie.split(';') {
        let seg = part.trim();
        if let Some(eq) = seg.find('=') {
            if eq > 0 {
                names.insert(seg[..eq].trim().to_string());
            }
        }
    }
    names
}

pub fn drive_cookie_has_auth(provider: &str, cookie: &str) -> bool {
    if is_token_drive_provider(provider) {
        return !cookie.trim().is_empty();
    }
    let required = AUTH_COOKIE_NAMES.iter().find(|(k, _)| *k == provider).map(|(_, v)| *v).unwrap_or(&[]);
    if required.is_empty() {
        return !cookie.trim().is_empty();
    }
    let names = drive_cookie_names(cookie);
    required.iter().any(|n| names.contains(*n))
}

pub fn drive_cookie_is_complete(provider: &str, cookie: &str) -> bool {
    if is_token_drive_provider(provider) {
        return !cookie.trim().is_empty();
    }
    if !drive_cookie_has_auth(provider, cookie) {
        return false;
    }
    let required = REQUIRED_COOKIE_NAMES.iter().find(|(k, _)| *k == provider).map(|(_, v)| *v).unwrap_or(&[]);
    if required.is_empty() {
        return true;
    }
    let names = drive_cookie_names(cookie);
    required.iter().all(|n| names.contains(*n))
}

pub fn drive_cookie_missing_hint(provider: &str) -> String {
    if is_token_drive_provider(provider) {
        return "Token 为空".to_string();
    }
    let names = AUTH_COOKIE_NAMES.iter().find(|(k, _)| *k == provider).map(|(_, v)| *v).unwrap_or(&[]);
    if names.is_empty() {
        return "Cookie 为空".to_string();
    }
    let required = REQUIRED_COOKIE_NAMES.iter().find(|(k, _)| *k == provider).map(|(_, v)| *v).unwrap_or(&[]);
    if required.len() > 1 {
        format!(
            "Cookie 里没有找到完整的登录态字段（需要同时包含 {}），请确认复制的是已登录状态下的完整 Cookie",
            required.join(" / ")
        )
    } else {
        format!(
            "Cookie 里没有找到登录态字段（{}），请确认复制的是已登录状态下的完整 Cookie",
            names.join(" / ")
        )
    }
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let provider = s("provider");
    let cookie = s("cookie");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "normalizeCookie" => json!({ "cookie": normalize_drive_cookie_input(s("raw")) }),
        "normalizeToken" => json!({ "token": normalize_drive_token_input(s("raw")) }),
        "cookieDomain" => json!({ "domain": cookie_domain(&provider) }),
        "hasAuth" => json!({ "ok": drive_cookie_has_auth(&provider, &cookie) }),
        "isComplete" => json!({ "ok": drive_cookie_is_complete(&provider, &cookie) }),
        "missingHint" => json!({ "hint": drive_cookie_missing_hint(&provider) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curl_cookie_normalization() {
        let raw = r#"-H 'Cookie: BDUSS=abc; Path=/; HttpOnly; BDUSS=def'"#;
        assert_eq!(normalize_drive_cookie_input(raw), "BDUSS=def");
        assert_eq!(normalize_drive_cookie_input("a=1\nb=2"), "a=1; b=2");
        assert_eq!(cookie_domain("quark"), "pan.quark.cn");
    }

    #[test]
    fn token_variants() {
        assert_eq!(normalize_drive_token_input("  Bearer \"tok123\" "), "tok123");
        assert_eq!(normalize_drive_token_input(r#"{"refresh_token":"r1","access_token":"a1"}"#), "r1");
        assert!(is_token_drive_provider("thunder"));
        assert_eq!(normalize_drive_token_input("  "), "");
    }

    #[test]
    fn auth_and_completeness() {
        assert!(drive_cookie_has_auth("quark", "__puus=1"));
        assert!(!drive_cookie_has_auth("quark", "other=1"));
        assert!(!drive_cookie_is_complete("115", "UID=1"));
        assert!(drive_cookie_is_complete("115", "UID=1; CID=2; SEID=3"));
        assert!(drive_cookie_missing_hint("115").contains("UID / CID / SEID"));
        assert!(drive_cookie_is_complete("thunder", "any-token"));
        assert_eq!(drive_cookie_missing_hint("thunder"), "Token 为空");
    }
}
