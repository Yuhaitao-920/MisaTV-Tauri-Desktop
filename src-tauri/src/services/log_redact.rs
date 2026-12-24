//! 日志脱敏纯规则（对齐上游 `core/logging/log_redact.dart`）。
//!
//! - URL 只保留协议/主机/端口/路径与查询参数**键名**，不写值；
//! - 异常字符串里的 query 值统一打码成 `<hidden>`，避免把 token / api_key 落盘；
//! - 单行消息长度有界，堆栈与蜘蛛原文先截断再输出。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn usizef(v: &Value, key: &str, default: usize) -> usize {
    v.get(key)
        .and_then(Value::as_u64)
        .map(|u| u as usize)
        .unwrap_or(default)
}

pub fn shorten(text: &str, max: usize) -> String {
    let t = text.trim();
    if max == 0 || t.chars().count() <= max {
        return t.to_string();
    }
    let prefix: String = t.chars().take(max).collect();
    format!("{prefix}…")
}

/// 把文本里 `?k=v` / `&k=v` 的 query 值打码，只留键名。
pub fn redact_query_values(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'?' || bytes[i] == b'&' {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric()
                    || matches!(bytes[j], b'_' | b'.' | b'-'))
            {
                j += 1;
            }
            if j > start && j < bytes.len() && bytes[j] == b'=' {
                let mut k = j + 1;
                while k < bytes.len()
                    && !matches!(bytes[k], b'&' | b' ' | b'"' | b')' | b']' | b'\n' | b'\r')
                {
                    k += 1;
                }
                out.push_str(&text[i..=j]);
                out.push_str("<hidden>");
                i = k;
                continue;
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn redact_url(raw: &str) -> String {
    let t = raw.trim();
    if t.is_empty() {
        return String::new();
    }
    let lower = t.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return shorten(t, 240);
    }
    let after = &t[lower.find("://").unwrap() + 3..];
    let authority = after.split(['/', '?', '#']).next().unwrap_or("");
    let hostport = authority.rsplit('@').next().unwrap_or("");
    let host = hostport.split(':').next().unwrap_or("");
    if host.is_empty() {
        return shorten(t, 240);
    }
    let port = hostport
        .rsplit_once(':')
        .map(|(_, p)| format!(":{p}"))
        .unwrap_or_default();
    let path_start = after.find('/').unwrap_or(after.len());
    let path_end = after[path_start..]
        .find(['?', '#'])
        .map(|p| path_start + p)
        .unwrap_or(after.len());
    let path = &after[path_start..path_end];
    let query = after[path_start..]
        .split_once('?')
        .map(|(_, rest)| rest.split('#').next().unwrap_or(""))
        .unwrap_or("");
    let keys: Vec<&str> = query
        .split('&')
        .filter_map(|pair| pair.split_once('=').map(|(k, _)| k))
        .filter(|k| !k.is_empty())
        .collect();
    let qpart = if keys.is_empty() {
        String::new()
    } else {
        format!("?<{}>", keys.join(","))
    };
    format!("{}{host}{port}{path}{qpart}", &lower[..lower.find("://").unwrap() + 3])
}

pub fn error_brief(err: &str, max: usize) -> String {
    let flat = err.replace('\n', " ");
    shorten(&redact_query_values(&flat.trim()), max)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "redactUrl" => json!({ "url": redact_url(s(q, "url")) }),
        "redactQueryValues" => json!({ "text": redact_query_values(s(q, "text")) }),
        "shorten" => json!({ "text": shorten(s(q, "text"), usizef(q, "max", 400)) }),
        "errorBrief" => json!({ "text": error_brief(s(q, "error"), usizef(q, "max", 300)) }),
        _ => json!({ "error": "unknown log_redact action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn url_keeps_keys_only() {
        assert_eq!(
            redact_url("https://api.example.com:8443/v1?api_key=SECRET&ep=1"),
            "https://api.example.com:8443/v1?<api_key,ep>"
        );
        assert_eq!(redact_url("   "), "");
    }

    #[test]
    fn query_values_hidden_in_error_text() {
        let msg = "ClientException ... uri=https://api.themoviedb.org/3/?api_key=abc123&lang=zh";
        let out = error_brief(msg, 300);
        assert!(!out.contains("abc123"));
        assert!(out.contains("api_key=<hidden>"));
        assert!(out.contains("lang=<hidden>"));
    }

    #[test]
    fn shorten_unicode_safe() {
        assert_eq!(shorten("你好世界", 2), "你好…");
        assert_eq!(shorten("你好", 10), "你好");
    }
}
