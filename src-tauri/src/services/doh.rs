//! DNS over HTTPS（对齐上游 `core/net/doh_client_io.dart` 与 `artwork/tmdb_network.dart`）。
//!
//! 部分源站 / TMDB 域名在国内网络下被 DNS 污染到保留地址或 Facebook 网段，
//! 系统 DNS 拿不到真实 A 记录，表现为「订阅不像 JSON」或「握手超时」。
//! 本模块用上游同款三个国内可用 DoH JSON 接口按序查询真实 A 记录，
//! 并通过 reqwest 的静态域名解析让 TLS SNI 与证书校验仍使用原主机名。
//!
//! 默认关闭；用户在「设置 → 网络 → DoH 防 DNS 污染」开启后，出站取文本请求
//! 会优先使用 DoH 解析结果；手动代理开启时域名由代理远端解析，DoH 自动跳过。

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, OnceLock,
    },
    time::Duration,
};

use serde::Serialize;

/// 国内可用的 DoH JSON 接口，按序尝试（对齐上游 `_dohServers`）。
pub const DOH_SERVERS: &[&str] = &[
    "https://doh.pub/dns-query",
    "https://dns.alidns.com/resolve",
    "https://1.12.12.12/dns-query",
];

static ENABLED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DohDiagnosis {
    pub host: String,
    pub enabled: bool,
    pub system_addresses: Vec<String>,
    pub doh_address: Option<String>,
    pub poisoned_system: bool,
    pub message: String,
}

fn default_client() -> reqwest::ClientBuilder {
    crate::services::proxy::client_builder()
}

/// 疑似被污染 / 明显不可用的地址（对齐上游 `looksLikePoisonedAddress`）。
pub fn looks_like_poisoned_address(address: &str) -> bool {
    let ip = address.trim().to_lowercase();
    if ip.is_empty() {
        return false;
    }
    if ip == "0.0.0.0" || ip == "::" || ip == "::1" {
        return true;
    }
    if ip.starts_with("127.") || ip.starts_with("10.") {
        return true;
    }
    if ip.starts_with("192.168.") || ip.starts_with("169.254.") {
        return true;
    }
    if ip.starts_with("198.18.") || ip.starts_with("198.19.") {
        return true;
    }
    // Facebook 网段：GB 级 DNS 污染的典型返回。
    if ip.starts_with("157.240.") || ip.starts_with("31.13.") {
        return true;
    }
    if ip.starts_with("69.63.") || ip.starts_with("2a03:2880:") {
        return true;
    }
    false
}

/// 给用户看的一句话诊断（对齐上游 `describeTmdbDns`）。
pub fn describe_tmdb_dns(addresses: &[String], proxy_active: bool) -> String {
    if proxy_active {
        return "当前已走代理，域名由代理远端解析。".into();
    }
    let usable: Vec<&String> = addresses
        .iter()
        .filter(|a| !looks_like_poisoned_address(a))
        .collect();
    if addresses.is_empty() {
        return "解析不到 api.themoviedb.org 的任何地址：当前网络 DNS 有问题，改用代理即可绕过。".into();
    }
    if usable.is_empty() {
        let head = addresses
            .iter()
            .take(2)
            .cloned()
            .collect::<Vec<_>>()
            .join("、");
        return format!(
            "当前网络把 api.themoviedb.org 解析到 {head}（Facebook/保留地址，典型 DNS 污染），直连必然超时。请在 Clash / v2rayN 打开「系统代理」后到 设置 → 网络 → 网络代理 开启「跟随系统代理」，或直接填写手动代理端口。"
        );
    }
    let head = usable
        .iter()
        .take(2)
        .map(|a| a.as_str())
        .collect::<Vec<_>>()
        .join("、");
    format!("解析到 {head}，域名本身没被污染；若仍超时请检查代理是否在运行。")
}

/// 从 DoH JSON 响应中提取首个可用的 A 记录（type == 1）。
pub fn parse_doh_json(body: &str) -> Option<Ipv4Addr> {
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    let answers = value.get("Answer")?.as_array()?;
    for answer in answers {
        if answer.get("type").and_then(|t| t.as_i64()) != Some(1) {
            continue;
        }
        let data = answer.get("data")?.as_str()?.trim();
        if data.is_empty() || looks_like_poisoned_address(data) {
            continue;
        }
        if let Ok(ip) = data.parse::<Ipv4Addr>() {
            return Some(ip);
        }
    }
    None
}

struct Resolver {
    cache: Mutex<HashMap<String, Option<Ipv4Addr>>>,
}

impl Resolver {
    fn get() -> &'static Resolver {
        static INSTANCE: OnceLock<Resolver> = OnceLock::new();
        INSTANCE.get_or_init(|| Resolver {
            cache: Mutex::new(HashMap::new()),
        })
    }

    fn clear(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.clear();
        }
    }

    fn cached_len(&self) -> usize {
        self.cache.lock().map(|c| c.len()).unwrap_or(0)
    }

    async fn resolve_host(&self, host: &str) -> Option<Ipv4Addr> {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        if host.is_empty() || host == "localhost" {
            return None;
        }
        if let Ok(ip) = host.parse::<Ipv4Addr>() {
            return Some(ip);
        }
        if let Ok(cache) = self.cache.lock() {
            if let Some(hit) = cache.get(&host) {
                return *hit;
            }
        }
        let mut found = None;
        for server in DOH_SERVERS {
            let url = format!("{server}?name={}&type=A", host.replace(' ', "%20"));
            let result = tokio::time::timeout(Duration::from_secs(6), async {
                let client = default_client()
                    .timeout(Duration::from_secs(6))
                    .build()
                    .ok()?;
                let resp = client
                    .get(&url)
                    .header("Accept", "application/dns-json")
                    .send()
                    .await
                    .ok()?;
                if !resp.status().is_success() {
                    return None;
                }
                let text = resp.text().await.ok()?;
                parse_doh_json(&text)
            })
            .await
            .ok()
            .flatten();
            if let Some(ip) = result {
                found = Some(ip);
                break;
            }
        }
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(host, found);
        }
        found
    }
}

/// 直接使用上游三端点解析（供订阅下载的 DoH 兜底，不受用户开关限制）。
pub async fn resolve_host_direct(host: &str) -> Option<Ipv4Addr> {
    Resolver::get().resolve_host(host).await
}

/// 应用设置中的 DoH 开关；代理生效时自动忽略 DoH（域名由代理远端解析）。
pub fn apply_from_settings(settings: &crate::models::AppSettings) {
    let proxy_active = crate::services::proxy::effective().is_some();
    let next = settings.doh_enabled && !proxy_active;
    if ENABLED.swap(next, Ordering::Relaxed) != next {
        Resolver::get().clear();
    }
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// 为指定 host 构造 reqwest 客户端：DoH 命中时把域名静态解析到真实 IP，
/// 同时保留原主机名的 TLS SNI 与证书校验。
pub fn client_for_host(host: &str) -> reqwest::ClientBuilder {
    let mut builder = default_client();
    if !enabled() || crate::services::proxy::effective().is_some() {
        return builder;
    }
    // 同步缓存命中几乎是零开销；冷启动首次解析在后台预热，避免阻塞主线程。
    if let Some(ip) = Resolver::get()
        .cache
        .lock()
        .ok()
        .and_then(|c| c.get(&host.to_ascii_lowercase()).copied().flatten())
    {
        builder = builder.resolve(host, SocketAddr::new(IpAddr::V4(ip), 0));
    }
    builder
}

/// 异步取文本（用于 fetch_text / 订阅导入等）：必要时先 DoH 解析再发请求。
pub async fn get_text(url: &str, user_agent: &str) -> Result<String, String> {
    get_text_with_headers(url, user_agent, &[]).await
}

/// 带自定义头取文本（用于豆瓣封面补全：移动端 UA + Referer）。
pub async fn get_text_with_headers(
    url: &str,
    user_agent: &str,
    headers: &[(&str, &str)],
) -> Result<String, String> {
    let parsed = url::Url::parse(url).map_err(|e| e.to_string())?;
    let host = parsed.host_str().unwrap_or("").to_string();
    let mut builder = if enabled() && crate::services::proxy::effective().is_none() {
        let ip = Resolver::get().resolve_host(&host).await;
        let mut b = default_client();
        if let Some(ip) = ip {
            b = b.resolve(&host, SocketAddr::new(IpAddr::V4(ip), 0));
        }
        b
    } else {
        default_client()
    };
    builder = builder.user_agent(user_agent).timeout(Duration::from_secs(20));
    let client = builder.build().map_err(|e| e.to_string())?;
    let mut req = client.get(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.text().await.map_err(|e| e.to_string())
}

/// 诊断指定域名：系统解析 vs DoH 解析 + 污染判定 + 给用户的建议文案。
pub async fn diagnose(host: &str) -> DohDiagnosis {
    let host = host.trim().to_string();
    let proxy_active = crate::services::proxy::effective().is_some();
    let lookup_host = host.clone();
    let system_addresses = tokio::task::spawn_blocking(move || {
        use std::net::ToSocketAddrs;
        (lookup_host.as_str(), 443u16)
            .to_socket_addrs()
            .map(|addrs| {
                addrs
                    .map(|a| a.ip().to_string())
                    .take(6)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    })
    .await
    .unwrap_or_default();
    let poisoned_system = system_addresses
        .iter()
        .any(|a| looks_like_poisoned_address(a));
    let doh_address = if !host.is_empty() && !proxy_active {
        Resolver::get()
            .resolve_host(&host)
            .await
            .map(|ip| ip.to_string())
    } else {
        None
    };
    let message = if host.contains("themoviedb.org") || host.contains("tmdb") {
        describe_tmdb_dns(&system_addresses, proxy_active)
    } else if proxy_active {
        "当前已走代理，域名由代理远端解析。".into()
    } else if poisoned_system {
        format!(
            "系统解析到 {}（疑似污染地址）；DoH {}。",
            system_addresses.join("、"),
            doh_address
                .as_deref()
                .map(|ip| format!("解析到 {ip}"))
                .unwrap_or_else(|| "未能解析".into())
        )
    } else {
        format!("系统解析到 {}，未发现明显污染。", system_addresses.join("、"))
    };
    DohDiagnosis {
        host,
        enabled: enabled(),
        system_addresses,
        doh_address,
        poisoned_system,
        message,
    }
}

pub fn status() -> serde_json::Value {
    serde_json::json!({
        "enabled": enabled(),
        "servers": DOH_SERVERS,
        "cached": Resolver::get().cached_len(),
        "proxyActive": crate::services::proxy::effective().is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_poisoned_addresses() {
        for addr in [
            "0.0.0.0",
            "127.0.0.1",
            "10.1.2.3",
            "192.168.1.1",
            "169.254.1.1",
            "198.18.0.1",
            "157.240.22.35",
            "69.63.187.12",
            "2a03:2880::1",
            "31.13.65.36",
        ] {
            assert!(looks_like_poisoned_address(addr), "{addr} 应判为污染/保留");
        }
        for addr in ["13.224.10.1", "1.1.1.1", "223.5.5.5", ""] {
            assert!(!looks_like_poisoned_address(addr), "{addr} 不应判为污染");
        }
    }

    #[test]
    fn parses_doh_json_answers() {
        let body = r#"{"Status":0,"Answer":[{"name":"api.themoviedb.org","type":1,"TTL":299,"data":"157.240.22.35"},{"name":"api.themoviedb.org","type":1,"TTL":299,"data":"13.224.10.1"}]}"#;
        assert_eq!(parse_doh_json(body), Some("13.224.10.1".parse().unwrap()));
        let only_poisoned = r#"{"Status":0,"Answer":[{"type":1,"data":"157.240.22.35"},{"type":5,"data":"foo.example."}]}"#;
        assert_eq!(parse_doh_json(only_poisoned), None);
        assert_eq!(parse_doh_json("not json"), None);
    }

    #[test]
    fn describes_tmdb_dns_states() {
        assert!(describe_tmdb_dns(&[], false).contains("解析不到"));
        assert!(describe_tmdb_dns(&["157.240.22.35".into()], false).contains("DNS 污染"));
        assert!(describe_tmdb_dns(&["157.240.22.35".into()], true).contains("已走代理"));
        assert!(describe_tmdb_dns(&["13.224.10.1".into()], false).contains("没被污染"));
    }
}
