//! 本机/私有主机判定与代理分流（对齐上游 `core/net/proxy_runtime_io.dart`）。
//!
//! WebDAV（NAS / OpenList）、Emby 这类目标通常只在局域网可达；用户开启 Clash
//! 的系统代理后，把 `192.168.x.x` 也发给代理会直接超时。这里统一按私有网段直连，
//! 并生成 reqwest 可用的 `NO_PROXY` 串。

use serde_json::{json, Value};

pub const NO_PROXY_BASE: &str = "localhost,127.0.0.1,::1";

/// reqwest `NoProxy::from_string` 可直接使用的旁路清单，补齐上游私有网段与后缀。
pub fn no_proxy_string() -> String {
    format!(
        "{NO_PROXY_BASE},10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,169.254.0.0/16,.local,.lan,.home.arpa"
    )
}

pub fn is_local_host(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    h.is_empty()
        || h == "localhost"
        || h == "127.0.0.1"
        || h == "::1"
        || h == "0.0.0.0"
}

/// 局域网 / 私有地址：不应丢进远程代理。
pub fn is_private_host(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    if is_local_host(&h) {
        return true;
    }
    if h.ends_with(".local") || h.ends_with(".lan") || h.ends_with(".home.arpa") {
        return true;
    }
    // 单段主机名（nas / router）：只可能来自本机 hosts 或局域网 mDNS。
    if !h.contains('.') {
        return true;
    }
    let parts: Vec<&str> = h.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    let Ok(a) = parts[0].parse::<u8>() else {
        return false;
    };
    let Ok(b) = parts[1].parse::<u8>() else {
        return false;
    };
    parts[2].parse::<u8>().is_ok()
        && parts[3].parse::<u8>().is_ok()
        && (a == 10
            || a == 127
            || (a == 192 && b == 168)
            || (a == 172 && (16..=31).contains(&b))
            || (a == 169 && b == 254))
}

/// 对齐上游 `proxyFor`：私有主机或代理关闭时返回 DIRECT。
pub fn proxy_for(enabled: bool, host: &str, bridge_port: u16) -> String {
    if !enabled || is_private_host(host) {
        "DIRECT".to_string()
    } else {
        format!("PROXY 127.0.0.1:{bridge_port}")
    }
}

pub fn handle(args: &Value) -> Value {
    let host = args.get("host").and_then(Value::as_str).unwrap_or("");
    let enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    let port = args.get("bridgePort").and_then(Value::as_u64).unwrap_or(7890) as u16;
    json!({
        "local": is_local_host(host),
        "private": is_private_host(host),
        "proxyFor": proxy_for(enabled, host, port),
        "noProxy": no_proxy_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_private_and_local_hosts() {
        assert!(is_local_host("localhost"));
        assert!(is_local_host("::1"));
        assert!(is_private_host("192.168.1.10"));
        assert!(is_private_host("10.0.0.5"));
        assert!(is_private_host("172.16.2.3"));
        assert!(is_private_host("172.32.0.1") == false);
        assert!(is_private_host("169.254.1.1"));
        assert!(is_private_host("nas.local"));
        assert!(is_private_host("router"));
        assert!(!is_private_host("example.com"));
        assert!(!is_private_host("8.8.8.8"));
    }

    #[test]
    fn proxy_for_bypasses_lan() {
        assert_eq!(proxy_for(true, "192.168.1.10", 7890), "DIRECT");
        assert_eq!(proxy_for(false, "example.com", 7890), "DIRECT");
        assert_eq!(proxy_for(true, "example.com", 7890), "PROXY 127.0.0.1:7890");
        assert!(no_proxy_string().contains("192.168.0.0/16"));
    }
}
