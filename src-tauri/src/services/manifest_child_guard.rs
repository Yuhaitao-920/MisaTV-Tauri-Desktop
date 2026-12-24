//! 对齐上游 `lib/services/relay/local_relay_io.dart`（f633acfa782a）：
//! `_manifestChild` / `_isSameOrigin` / `_isSensitiveHeaderOnRedirect`。
//!
//! 推送直链的凭据仅用于原站；清单跳转、子清单和分片都沿用这一限制，
//! 跨源时移除 Cookie / Authorization 等敏感头，避免把一次性签名凭据发往第三方 CDN。

use serde_json::{json, Value};
use std::collections::BTreeMap;

pub fn is_same_origin(a: &str, b: &str) -> bool {
    let (Ok(ua), Ok(ub)) = (reqwest::Url::parse(a), reqwest::Url::parse(b)) else {
        return false;
    };
    let port = |u: &reqwest::Url| -> Option<u16> {
        u.port().or_else(|| match u.scheme() {
            "http" => Some(80),
            "https" => Some(443),
            _ => None,
        })
    };
    ua.scheme() == ub.scheme()
        && ua.host_str().unwrap_or("") == ub.host_str().unwrap_or("")
        && port(&ua) == port(&ub)
}

/// 跨源重定向时不能继续携带的敏感头（与 Dart 内置策略同口径）。
pub fn is_sensitive_header_on_redirect(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "cookie"
            | "cookie2"
            | "authorization"
            | "proxy-authorization"
            | "www-authenticate"
            | "proxy-authenticate"
    )
}

/// 对齐 `_manifestChild`：为清单里的绝对子链接生成本机中继地址。
pub fn manifest_child_url(
    child: &str,
    headers: &BTreeMap<String, String>,
    guest_origin: Option<&str>,
    token: &str,
) -> String {
    let effective: BTreeMap<String, String> = match guest_origin {
        None => headers.clone(),
        Some(origin) if is_same_origin(origin, child) => headers.clone(),
        Some(_) => headers
            .iter()
            .filter(|(k, _)| !is_sensitive_header_on_redirect(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    };
    let mut q = url::form_urlencoded::Serializer::new(String::new());
    q.append_pair("url", child);
    for (k, v) in &effective {
        let param = match k.to_ascii_lowercase().as_str() {
            "user-agent" => "ua",
            "referer" => "referer",
            "cookie" => "cookie",
            _ => continue,
        };
        q.append_pair(param, v);
    }
    if guest_origin.is_some() {
        q.append_pair("ng", "1");
    }
    q.append_pair("tk", token);
    format!("http://127.0.0.1:9978/?{}", q.finish())
}

pub fn handle(args: &Value) -> Value {
    let child = args.get("child").and_then(Value::as_str).unwrap_or("");
    let guest_origin = args.get("guestOrigin").and_then(Value::as_str);
    let mut headers = BTreeMap::new();
    if let Some(map) = args.get("headers").and_then(Value::as_object) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                headers.insert(k.clone(), s.to_string());
            }
        }
    }
    let token = args.get("token").and_then(Value::as_str).unwrap_or("");
    match args.get("action").and_then(Value::as_str).unwrap_or("child") {
        "sameOrigin" => json!({ "sameOrigin": guest_origin.map(|o| is_same_origin(o, child)).unwrap_or(false) }),
        "sensitive" => json!({ "sensitive": args.get("name").and_then(Value::as_str).map(is_sensitive_header_on_redirect).unwrap_or(false) }),
        _ => json!({ "url": manifest_child_url(child, &headers, guest_origin, token) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_origin_ignores_default_port() {
        assert!(is_same_origin("https://a.example:443/x", "https://a.example/y"));
        assert!(!is_same_origin("https://a.example/x", "http://a.example/y"));
        assert!(!is_same_origin("https://a.example/x", "https://cdn.example/y"));
    }

    #[test]
    fn sensitive_headers_list() {
        assert!(is_sensitive_header_on_redirect("Cookie"));
        assert!(is_sensitive_header_on_redirect("Authorization"));
        assert!(!is_sensitive_header_on_redirect("User-Agent"));
        assert!(!is_sensitive_header_on_redirect("Referer"));
    }

    #[test]
    fn cross_origin_drops_cookie_but_keeps_ua() {
        let mut headers = BTreeMap::new();
        headers.insert("User-Agent".into(), "Demo".into());
        headers.insert("Cookie".into(), "secret=1".into());
        let url = manifest_child_url(
            "https://cdn.example/seg.ts",
            &headers,
            Some("https://origin.example/a.m3u8"),
            "tk1",
        );
        assert!(!url.contains("secret"));
        assert!(url.contains("Demo"));
        assert!(url.contains("ng=1"));
    }

    #[test]
    fn same_origin_keeps_cookie() {
        let mut headers = BTreeMap::new();
        headers.insert("Cookie".into(), "secret=1".into());
        let url = manifest_child_url(
            "https://origin.example/seg.ts",
            &headers,
            Some("https://origin.example/a.m3u8"),
            "tk1",
        );
        assert!(url.contains("secret%3D1") || url.contains("secret=1"));
    }
}
