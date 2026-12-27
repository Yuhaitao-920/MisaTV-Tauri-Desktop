//! 蜘蛛 `ext` 加固（对齐上游 `lib/services/drive/drive_ext.dart`）。
//!
//! - `alist_login_origin`：仅当 AList 订阅数组里所有 `server` 指向同一个 http(s) origin
//!   （跳过 `type == "global"` 的订阅级设置，且不允许 userinfo）时，才允许 Windows 的
//!   AList 登录桥使用该 origin。
//! - `enrich_spider_ext`：把已登录网盘 Cookie 按 provider 名并进对象的 `ext`；
//!   把 `Cloud-drive` 相对路径归一为当前中继 `/file/` 地址；把哔哩系写死的
//!   `127.0.0.1:9978/file/TVBox/bili_cookie.txt` 重写到真实中继端口，源未写 `cookie`
//!   且本机有 bili token 时补上该地址。空 ext / 非 JSON 对象一律原样返回。

use serde_json::{json, Value};
use std::collections::BTreeMap;

/// 对齐 Dart `Uri.tryParse(server)?.origin`：scheme/host 归一化并省略默认端口。
fn http_origin(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    let (scheme, rest) = if lower.starts_with("https://") {
        ("https", &trimmed[8..])
    } else if lower.starts_with("http://") {
        ("http", &trimmed[7..])
    } else {
        return None;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let ipv6 = authority.starts_with('[');
    let (host_raw, port_raw) = if ipv6 {
        let inner = &authority[1..];
        let end = inner.find(']')?;
        let host = &inner[..end];
        let tail = &inner[end + 1..];
        let port: Option<&str> = if tail.is_empty() { None } else { Some(tail.strip_prefix(':')?) };
        (host, port)
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (authority, None),
        }
    };
    if host_raw.is_empty() {
        return None;
    }
    if let Some(p) = port_raw {
        if !p.is_empty() && !p.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
    }
    let default_port = (scheme == "https" && port_raw == Some("443"))
        || (scheme == "http" && port_raw == Some("80"));
    let port_suffix = if default_port {
        String::new()
    } else {
        port_raw.filter(|p| !p.is_empty()).map(|p| format!(":{p}")).unwrap_or_default()
    };
    let host_out = if ipv6 {
        format!("[{host_raw}]")
    } else {
        host_raw.to_ascii_lowercase()
    };
    Some(format!("{scheme}://{host_out}{port_suffix}"))
}

/// 返回唯一可用于 AList 登录桥的 origin；任何非法/多 origin 都返回 None。
pub fn alist_login_origin(ext: &str) -> Option<String> {
    let v: Value = serde_json::from_str(ext.trim()).ok()?;
    let list = v.as_array()?;
    let mut origin: Option<String> = None;
    for entry in list {
        if entry.get("type").and_then(|x| x.as_str()) == Some("global") {
            continue;
        }
        let server = entry.get("server").and_then(|x| x.as_str())?;
        let current = http_origin(server)?;
        if let Some(ref prev) = origin {
            if prev != &current {
                return None;
            }
        }
        origin = Some(current);
    }
    origin
}

/// 把 `http://127.0.0.1:<任意端口>/file/...` 对齐到当前中继端口。
pub fn relay_file_url(raw: &str, relay_base: &str) -> Option<String> {
    let base = relay_base.trim_end_matches('/');
    let lower = raw.to_lowercase();
    let tail_start = lower.find("/file/")?;
    let host_part = &lower[..tail_start];
    if !(host_part.starts_with("http://127.0.0.1:")
        || host_part.starts_with("http://localhost:")
        || host_part.starts_with("https://127.0.0.1:")
        || host_part.starts_with("https://localhost:"))
    {
        return None;
    }
    let port = host_part.rsplit(':').next().unwrap_or("");
    if port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(format!("{base}{}", &raw[tail_start..]))
}

/// `Cloud-drive: "tvfan/Cloud-drive.txt"` → `{relay}/file/tvfan/Cloud-drive.txt`。
pub fn normalize_cloud_drive(obj: &mut serde_json::Map<String, Value>, relay_base: &str) -> bool {
    let raw = obj
        .get("Cloud-drive")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if raw.is_empty() || raw.to_lowercase().starts_with("http") || relay_base.trim().is_empty() {
        return false;
    }
    let rel = raw
        .trim_start_matches("./")
        .trim_start_matches("../")
        .trim_start_matches('/')
        .trim_start_matches('\\')
        .to_string();
    if rel.is_empty() {
        return false;
    }
    obj.insert(
        "Cloud-drive".into(),
        Value::String(format!("{}/file/{rel}", relay_base.trim_end_matches('/'))),
    );
    true
}

/// 哔哩系 `cookie` 文件地址重写/补全。
pub fn ensure_bili_cookie_url(
    obj: &mut serde_json::Map<String, Value>,
    tokens: &BTreeMap<String, String>,
    relay_base: &str,
) -> bool {
    if relay_base.trim().is_empty() {
        return false;
    }
    let file_url = format!("{}/file/TVBox/bili_cookie.txt", relay_base.trim_end_matches('/'));
    let raw = obj
        .get("cookie")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if raw.is_empty() {
        if tokens.get("bili").map(|s| s.trim().is_empty()).unwrap_or(true) {
            return false;
        }
        obj.insert("cookie".into(), Value::String(file_url));
        return true;
    }
    match relay_file_url(&raw, relay_base) {
        Some(rewritten) if rewritten != raw => {
            obj.insert("cookie".into(), Value::String(rewritten));
            true
        }
        _ => false,
    }
}

/// 合并已登录网盘凭据并归一化路径；返回最终 ext 字符串。
pub fn enrich_spider_ext(
    ext: &str,
    tokens: &BTreeMap<String, String>,
    relay_base: &str,
) -> String {
    let trimmed = ext.trim();
    if trimmed.is_empty() {
        return ext.to_string();
    }
    let Ok(Value::Object(mut obj)) = serde_json::from_str::<Value>(trimmed) else {
        return ext.to_string();
    };
    let mut changed = false;
    for (k, v) in tokens {
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        obj.insert(k.clone(), Value::String(val.to_string()));
        changed = true;
    }
    if normalize_cloud_drive(&mut obj, relay_base) {
        changed = true;
    }
    if ensure_bili_cookie_url(&mut obj, tokens, relay_base) {
        changed = true;
    }
    if !changed {
        return ext.to_string();
    }
    serde_json::to_string(&Value::Object(obj)).unwrap_or_else(|_| ext.to_string())
}

pub fn inspect(ext: &str) -> Value {
    json!({
        "alistLoginOrigin": alist_login_origin(ext),
        "hasAlistLoginBridge": alist_login_origin(ext).is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alist_origin_requires_single_origin_and_skips_global() {
        let ext = r#"[{"type":"global","server":"http://other.test"},{"server":"https://alist.test:5246/"}]"#;
        assert_eq!(alist_login_origin(ext).as_deref(), Some("https://alist.test:5246"));
        assert_eq!(
            alist_login_origin(r#"[{"server":"https://a.test"},{"server":"https://b.test"}]"#),
            None
        );
        assert_eq!(alist_login_origin(r#"[{"server":"https://u:p@a.test"}]"#), None);
        assert_eq!(alist_login_origin("not json"), None);
        // 上游 drive_ext_test.dart::alistLoginOrigin：默认端口与省略端口归一化为同一 origin
        assert_eq!(
            alist_login_origin(
                r#"[{"type":"global","syncWatch":true},{"server":"https://alist.example/library"},{"server":"https://alist.example:443/series"}]"#
            ).as_deref(),
            Some("https://alist.example")
        );
    }

    #[test]
    fn enrich_merges_tokens_and_normalizes_cloud_drive() {
        let mut tokens = BTreeMap::new();
        tokens.insert("quark".into(), "ck=a".into());
        let out = enrich_spider_ext(
            r#"{"Cloud-drive":"tvfan/Cloud-drive.txt"}"#,
            &tokens,
            "http://127.0.0.1:9978",
        );
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["quark"], "ck=a");
        assert_eq!(v["Cloud-drive"], "http://127.0.0.1:9978/file/tvfan/Cloud-drive.txt");
    }

    #[test]
    fn enrich_rewrites_bili_cookie_file_to_real_relay_port() {
        let tokens = BTreeMap::new();
        let out = enrich_spider_ext(
            r#"{"cookie":"http://127.0.0.1:9978/file/TVBox/bili_cookie.txt"}"#,
            &tokens,
            "http://127.0.0.1:12345",
        );
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["cookie"], "http://127.0.0.1:12345/file/TVBox/bili_cookie.txt");
        let mut tokens2 = BTreeMap::new();
        tokens2.insert("bili".into(), "SESSDATA=x".into());
        let out2 = enrich_spider_ext("{}", &tokens2, "http://127.0.0.1:12345");
        let v2: Value = serde_json::from_str(&out2).unwrap();
        assert_eq!(v2["cookie"], "http://127.0.0.1:12345/file/TVBox/bili_cookie.txt");
    }

    #[test]
    fn non_object_ext_unchanged() {
        let mut tokens = BTreeMap::new();
        tokens.insert("quark".into(), "ck=a".into());
        assert_eq!(enrich_spider_ext("https://example.com/a.js", &tokens, "http://127.0.0.1:9978"), "https://example.com/a.js");
    }
}
