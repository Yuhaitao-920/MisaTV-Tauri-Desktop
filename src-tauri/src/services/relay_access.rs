//! 本机中继的访问控制与 SSRF 防护（纯逻辑，便于单测）：
//! 对齐上游 `lib/services/relay/relay_access.dart` + `relay_origin.dart`。
//!
//! 中继监听 127.0.0.1，但「本机」不等于「可信」：任意网页的 JS 都能向 127.0.0.1 发请求，
//! DNS rebinding 还能绕过 Origin == Host 判断。浏览器发起的请求必须带本进程随机访问令牌，
//! 且不允许借中继访问回环 / 内网 / 链路本地地址。
//! 原生播放器（mpv / FFmpeg / 壳内 JVM）不带 Origin / Sec-Fetch-*，不受令牌限制，
//! 也不会被私网规则误伤（局域网 WebDAV / NAS 仍可正常播放）。

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::OnceLock;

static RELAY_TOKEN: OnceLock<String> = OnceLock::new();

/// 本进程随机访问令牌（前缀相同但每次启动都不同）。
pub fn access_token() -> &'static str {
    RELAY_TOKEN.get_or_init(|| {
        let rs = RandomState::new();
        let mut a = rs.build_hasher();
        a.write_u64(std::process::id() as u64);
        a.write_u64(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0));
        let mut b = RandomState::new().build_hasher();
        b.write_u64(a.finish());
        format!("{:016x}{:016x}", a.finish(), b.finish())
    })
}

/// 是否是浏览器发起的请求：浏览器会带上 `Origin` 或 `Sec-Fetch-*`。
pub fn is_browser_request(origin: Option<&str>, sec_fetch_site: Option<&str>, sec_fetch_mode: Option<&str>) -> bool {
    [origin, sec_fetch_site, sec_fetch_mode]
        .iter()
        .any(|v| v.map(|s| !s.trim().is_empty()).unwrap_or(false))
}

/// 播放器请求本机中继时，去掉会触发「浏览器请求」判定的头。
pub fn without_browser_headers(headers: &std::collections::HashMap<String, String>) -> std::collections::HashMap<String, String> {
    headers.iter()
        .filter(|(k, _)| {
            let lower = k.to_ascii_lowercase();
            lower != "origin" && !lower.starts_with("sec-fetch-")
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// 常量时间比较令牌，避免通过响应时间逐字符猜出令牌。
pub fn token_matches(expected: &str, provided: Option<&str>) -> bool {
    let want = expected.trim();
    let got = provided.unwrap_or("").trim();
    if want.is_empty() || got.len() != want.len() {
        return false;
    }
    let diff = want.bytes().zip(got.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b));
    diff == 0
}

/// 目标地址是否指向本机 / 内网 / 链路本地（含 IPv4 简写与 IPv4-mapped IPv6）。
pub fn is_private_target(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url.trim()) else { return false };
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return false;
    }
    is_private_host(parsed.host_str().unwrap_or(""))
}

pub fn is_private_host(raw_host: &str) -> bool {
    let mut host = raw_host.trim().to_ascii_lowercase();
    if host.is_empty() {
        return true;
    }
    if host.starts_with('[') && host.ends_with(']') {
        host = host[1..host.len() - 1].to_string();
    }
    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".home.arpa")
    {
        return true;
    }
    if host.contains(':') {
        return is_private_ipv6(&host);
    }
    parse_ipv4(&host).is_some_and(is_private_ipv4)
}

fn is_private_ipv6(host: &str) -> bool {
    let addr = host.split('%').next().unwrap_or(host);
    if addr == "::" || addr == "::1" {
        return true;
    }
    if let Some(last_colon) = addr.rfind(':') {
        if addr[..last_colon].ends_with("::ffff") {
            if let Some(mapped) = parse_ipv4(&addr[last_colon + 1..]) {
                if is_private_ipv4(mapped) {
                    return true;
                }
            }
        }
    }
    let first = addr.split(':').next().unwrap_or("");
    if first.is_empty() {
        return true;
    }
    if first.starts_with("fc") || first.starts_with("fd") {
        return true;
    }
    if first.len() >= 3 && first.starts_with("fe") && matches!(first.as_bytes()[2], b'8' | b'9' | b'a' | b'b') {
        return true;
    }
    false
}

/// 兼容浏览器的 IPv4 写法：`127.0.0.1`、`127.1`、`2130706433`。
fn parse_ipv4(host: &str) -> Option<u32> {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    let mut nums = Vec::with_capacity(parts.len());
    for part in parts {
        if part.is_empty() || part.len() > 10 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        nums.push(part.parse::<u32>().ok()?);
    }
    let max_last = match nums.len() {
        1 => 0xFFFF_FFFF,
        2 => 0x00FF_FFFF,
        3 => 0x0000_FFFF,
        _ => 0x0000_00FF,
    };
    for n in &nums[..nums.len() - 1] {
        if *n > 0xFF {
            return None;
        }
    }
    if *nums.last().unwrap() > max_last {
        return None;
    }
    match nums.len() {
        1 => Some(nums[0]),
        2 => Some((nums[0] << 24) | nums[1]),
        3 => Some((nums[0] << 24) | (nums[1] << 16) | nums[2]),
        _ => Some((nums[0] << 24) | (nums[1] << 16) | (nums[2] << 8) | nums[3]),
    }
}

fn is_private_ipv4(value: u32) -> bool {
    let a = (value >> 24) & 0xFF;
    let b = (value >> 16) & 0xFF;
    if a == 0 || a == 10 || a == 127 {
        return true;
    }
    if a == 169 && b == 254 {
        return true;
    }
    if a == 172 && (16..=31).contains(&b) {
        return true;
    }
    if a == 192 && b == 168 {
        return true;
    }
    if a == 100 && (64..=127).contains(&b) {
        return true;
    }
    if a == 198 && (b == 18 || b == 19) {
        return true;
    }
    a >= 224
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayOriginVerdict {
    Allow,
    CrossSiteDenied,
    CrossSiteMedia,
}

/// 上游 `RelayAccessPolicy._isLocalProxyFile / isLocalProxyMp4 / isLocalProxyMkv` 1:1 委托。
pub fn is_local_proxy_file(url: &str, extension: &str) -> bool {
    super::v371_upstream_sync_ops::is_local_proxy_file(url, extension)
}

pub fn is_local_proxy_mp4(url: &str) -> bool {
    is_local_proxy_file(url, ".mp4")
}

pub fn is_local_proxy_mkv(url: &str) -> bool {
    is_local_proxy_file(url, ".mkv")
}

pub fn is_media_path(path: &str) -> bool {
    let p = path.split('?').next().unwrap_or(path);
    super::upstream_contract_keys::RELAY_CORS_MEDIA_PATHS.contains(&p) || p.starts_with("/bt/")
}

/// 取 `Origin` 头的 scheme://host[:port] 小写形式；`null` 表示不存在或不可解析。
pub fn normalize_origin(origin: Option<&str>) -> Option<String> {
    let raw = origin?.trim();
    if raw.is_empty() {
        return None;
    }
    let parsed = url::Url::parse(raw).ok()?;
    let host = parsed.host_str()?;
    if host.is_empty() || !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let port = parsed.port_or_known_default().unwrap_or(80);
    Some(format!("{}://{}:{}", parsed.scheme(), host.to_ascii_lowercase(), port))
}

/// `Host` 头（如 `127.0.0.1:9978`）归一成与 [normalize_origin] 同形的字符串。
pub fn normalize_host(host: Option<&str>) -> Option<String> {
    let raw = host?.trim();
    if raw.is_empty() {
        return None;
    }
    let parsed = url::Url::parse(&format!("http://{raw}")).ok()?;
    let h = parsed.host_str()?;
    if h.is_empty() {
        return None;
    }
    let port = parsed.port().unwrap_or(80);
    Some(format!("http://{}:{}", h.to_ascii_lowercase(), port))
}

/// 判定一次请求的跨站身份（对齐上游 RelayOriginPolicy.evaluate）。
pub fn evaluate_origin(path: &str, origin: Option<&str>, host: Option<&str>, sec_fetch_site: Option<&str>) -> RelayOriginVerdict {
    let Some(self_origin) = normalize_origin(origin) else {
        // 完全没有 Origin：原生客户端；`Origin: null` 视作跨站但按路由分级。
        if origin.map(|s| s.trim().is_empty()).unwrap_or(true) {
            return RelayOriginVerdict::Allow;
        }
        return if is_media_path(path) { RelayOriginVerdict::CrossSiteMedia } else { RelayOriginVerdict::CrossSiteDenied };
    };
    if let Some(expected) = normalize_host(host) {
        if self_origin == expected {
            return RelayOriginVerdict::Allow;
        }
    }
    let cross_site = sec_fetch_site.map(|s| s.trim().eq_ignore_ascii_case("cross-site")).unwrap_or(false);
    if cross_site {
        return if is_media_path(path) { RelayOriginVerdict::CrossSiteMedia } else { RelayOriginVerdict::CrossSiteDenied };
    }
    if is_media_path(path) { RelayOriginVerdict::CrossSiteMedia } else { RelayOriginVerdict::CrossSiteDenied }
}

#[cfg(test)]
mod tests_relay_access {
    use super::*;

    #[test]
    fn detects_browser_requests() {
        assert!(!is_browser_request(None, None, None));
        assert!(is_browser_request(Some("https://evil.example"), None, None));
        assert!(is_browser_request(None, Some("cross-site"), None));
        assert!(is_browser_request(None, None, Some("no-cors")));
    }

    #[test]
    fn strips_browser_headers() {
        let mut h = std::collections::HashMap::new();
        h.insert("Origin".into(), "https://evil.example".into());
        h.insert("Sec-Fetch-Site".into(), "cross-site".into());
        h.insert("User-Agent".into(), "mpv".into());
        let clean = without_browser_headers(&h);
        assert_eq!(clean.len(), 1);
        assert_eq!(clean.get("User-Agent").map(String::as_str), Some("mpv"));
    }

    #[test]
    fn token_matches_constant_time() {
        let t = access_token();
        assert!(token_matches(t, Some(t)));
        assert!(!token_matches(t, Some("wrong")));
        assert!(!token_matches(t, None));
        assert!(!token_matches("", Some("")));
    }

    #[test]
    fn detects_private_hosts() {
        for h in ["localhost", "127.0.0.1", "127.1", "2130706433", "10.0.0.1", "192.168.1.1",
                  "172.16.0.1", "169.254.169.254", "100.64.0.1", "::1", "::ffff:127.0.0.1", "fc00::1", "fe80::1"] {
            assert!(is_private_host(h), "should be private: {h}");
        }
        for h in ["example.com", "8.8.8.8", "1.1.1.1", "172.32.0.1"] {
            assert!(!is_private_host(h), "should be public: {h}");
        }
    }

    #[test]
    fn detects_private_target_url() {
        assert!(is_private_target("http://127.0.0.1:8080/a"));
        assert!(is_private_target("https://[::1]/a"));
        assert!(!is_private_target("https://example.com/a.m3u8"));
        assert!(!is_private_target("file:///C:/a"));
    }

    #[test]
    fn evaluates_origin() {
        assert_eq!(evaluate_origin("/", None, None, None), RelayOriginVerdict::Allow);
        assert_eq!(evaluate_origin("/", Some("http://127.0.0.1:9978"), Some("127.0.0.1:9978"), None), RelayOriginVerdict::Allow);
        assert_eq!(evaluate_origin("/play", Some("https://evil.example"), Some("127.0.0.1:9978"), Some("cross-site")), RelayOriginVerdict::CrossSiteMedia);
        assert_eq!(evaluate_origin("/proxy", Some("https://evil.example"), Some("127.0.0.1:9978"), Some("cross-site")), RelayOriginVerdict::CrossSiteDenied);
        assert_eq!(evaluate_origin("/proxy", Some("null"), Some("127.0.0.1:9978"), None), RelayOriginVerdict::CrossSiteDenied);
    }
}
