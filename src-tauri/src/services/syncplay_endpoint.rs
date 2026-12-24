//! SyncPlay 公共服务器端点解析（对齐上游 `services/party/syncplay_endpoint.dart`）。
//!
//! 官方端点必须走 STARTTLS，自建服务器由用户自行决定；支持 `[::1]:8996` IPv6 形式。

use serde_json::{json, Value};

pub const DEFAULT_SYNCPLAY_ENDPOINT: &str = "syncplay.pl:8996";

pub const OFFICIAL_ENDPOINTS: &[&str] = &[
    "syncplay.pl:8995",
    DEFAULT_SYNCPLAY_ENDPOINT,
    "syncplay.pl:8997",
    "syncplay.pl:8998",
    "syncplay.pl:8999",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncPlayEndpoint {
    pub host: String,
    pub port: u16,
}

impl SyncPlayEndpoint {
    pub fn is_official(&self) -> bool {
        OFFICIAL_ENDPOINTS.contains(&format!("{}:{}", self.host, self.port).as_str())
            || OFFICIAL_ENDPOINTS.contains(&format!("[{}]:{}", self.host, self.port).as_str())
    }

    pub fn label(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

/// 解析 `host:port`（含 `[::1]:8996`）；非法输入返回 None。
pub fn parse_syncplay_endpoint(input: &str) -> Option<SyncPlayEndpoint> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    let (host, port_text) = if text.starts_with('[') {
        let close = text.find(']')?;
        let host = text[..=close].to_string();
        let rest = &text[close + 1..];
        (host, rest.strip_prefix(':')?)
    } else {
        let colon = text.rfind(':')?;
        (text[..colon].to_string(), &text[colon + 1..])
    };
    let host = host.trim().trim_start_matches('[').trim_end_matches(']').to_string();
    let port_text = port_text.trim();
    if host.is_empty() || port_text.is_empty() {
        return None;
    }
    let port: u16 = port_text.parse().ok()?;
    if port == 0 {
        return None;
    }
    Some(SyncPlayEndpoint { host, port })
}

pub fn handle(args: &Value) -> Value {
    let input = args.get("input").and_then(Value::as_str).unwrap_or("");
    match parse_syncplay_endpoint(input) {
        Some(ep) => json!({
            "host": ep.host,
            "port": ep.port,
            "label": ep.label(),
            "official": ep.is_official(),
            "startTls": ep.is_official(),
        }),
        None => json!({ "host": "", "port": 0, "label": "", "official": false, "startTls": false }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ipv4_ipv6_and_official() {
        let a = parse_syncplay_endpoint("syncplay.pl:8996").unwrap();
        assert_eq!(a.host, "syncplay.pl");
        assert_eq!(a.port, 8996);
        assert!(a.is_official());
        assert_eq!(a.label(), "syncplay.pl:8996");
        let v6 = parse_syncplay_endpoint("[::1]:8996").unwrap();
        assert_eq!(v6.host, "::1");
        assert_eq!(v6.label(), "[::1]:8996");
        assert!(!v6.is_official());
        assert!(parse_syncplay_endpoint("example.com:65536").is_none());
        assert!(parse_syncplay_endpoint("no-port").is_none());
        assert!(parse_syncplay_endpoint("[::1").is_none());
    }
}
