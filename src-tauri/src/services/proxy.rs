//! 全局网络代理（对齐上游 `core/net/proxy_config.dart` / `system_proxy.dart` / `proxy_runtime_io.dart`）。
//!
//! 上游用一个本机 HTTP 代理桥统一承接 Dart HttpClient、JVM 蜘蛛与 Python 蜘蛛，
//! 桥再转给上游 HTTP / SOCKS5（含认证）。本模块等价实现：
//!   · `ProxyConfig` 持久化在 AppSettings，模式为「直连 / 跟随系统 / 手动 HTTP / 手动 SOCKS5」；
//!   · `client_builder()` 是所有出站 reqwest 客户端的统一入口，自动套用代理；
//!   · 手动 SOCKS5 时启动常驻本机 HTTP 桥（`127.0.0.1:<随机端口>`），同时支持
//!     明文 HTTP 与 HTTPS CONNECT 隧道，握手遵循 RFC 1928（含用户名/密码认证）。
//!   · 只绕过本机回环地址，避免把本机中继/封面/局域网服务打进外网代理。

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex, OnceLock},
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};

/// 与上游 `proxy_runtime_io.dart::isPrivateHost` 对齐：本机与私有网段直连，不走外网代理。
fn no_proxy() -> String {
    super::proxy_host_policy::no_proxy_string()
}

fn default_type() -> String {
    "http".into()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxyConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub follow_system: bool,
    #[serde(default = "default_type")]
    #[serde(rename = "type")]
    pub proxy_type: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
}

impl ProxyConfig {
    /// 手动配置是否完整可用（对齐上游 `ProxyConfig.valid`）。
    pub fn valid(&self) -> bool {
        self.enabled && !self.host.trim().is_empty() && self.port > 0
    }

    pub fn is_socks5(&self) -> bool {
        self.proxy_type.eq_ignore_ascii_case("socks5")
    }

    pub fn summary(&self) -> String {
        if self.valid() {
            let kind = if self.is_socks5() { "SOCKS5" } else { "HTTP" };
            let auth = if self.username.trim().is_empty() {
                ""
            } else {
                "（带认证）"
            };
            return format!("{} {}:{}{}", kind, self.host.trim(), self.port, auth);
        }
        if self.follow_system {
            "跟随系统代理".into()
        } else {
            "直连".into()
        }
    }
}

/// 解析 `127.0.0.1:7897` / `http://host:port` / `socks5://host:port` / `PROXY host:port`。
/// 与上游 `SystemProxy.parseProxyUrl` 保持一致：https 混用口按 HTTP CONNECT 处理。
pub fn parse_proxy_url(raw: &str) -> Option<ProxyConfig> {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return None;
    }
    if text.len() >= 6 && text[..6].eq_ignore_ascii_case("proxy ") {
        text = text[6..].trim().to_string();
    }
    let (mut proxy_type, rest) = if let Some(pos) = text.find("://") {
        let scheme = text[..pos].to_ascii_lowercase();
        let kind = if scheme.starts_with("socks") {
            "socks5"
        } else {
            "http"
        };
        (kind.to_string(), text[pos + 3..].to_string())
    } else {
        ("http".to_string(), text)
    };
    let rest = rest.trim().trim_end_matches('/');
    let (auth, host_port) = match rest.rfind('@') {
        Some(at) => (Some(&rest[..at]), &rest[at + 1..]),
        None => (None, rest),
    };
    // 去掉路径部分（如 http://127.0.0.1:7897/）。
    let host_port = host_port.split('/').next().unwrap_or(host_port);
    let (host, port) = if host_port.starts_with('[') {
        let close = host_port.find(']')?;
        let host = &host_port[1..close];
        let tail = host_port[close + 1..].trim_start_matches(':');
        (host.to_string(), tail.parse::<u16>().ok()?)
    } else {
        let (h, p) = host_port.rsplit_once(':')?;
        (h.trim().to_string(), p.parse::<u16>().ok()?)
    };
    if host.is_empty() || port == 0 {
        return None;
    }
    let (username, password) = match auth {
        Some(a) => match a.split_once(':') {
            Some((u, p)) => (u.to_string(), p.to_string()),
            None => (a.to_string(), String::new()),
        },
        None => (String::new(), String::new()),
    };
    if proxy_type != "socks5" {
        proxy_type = "http".into();
    }
    Some(ProxyConfig {
        enabled: true,
        follow_system: false,
        proxy_type,
        host,
        port,
        username,
        password,
    })
}

/// Windows「Internet 选项 → 局域网设置」的 ProxyServer 字符串。
pub fn parse_windows_proxy_server(server: &str) -> Option<ProxyConfig> {
    let text = server.trim();
    if text.is_empty() {
        return None;
    }
    if !text.contains('=') {
        return parse_proxy_url(text);
    }
    let mut map = std::collections::HashMap::new();
    for part in text.split(';') {
        if let Some((k, v)) = part.split_once('=') {
            map.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    for key in ["http", "https"] {
        if let Some(v) = map.get(key) {
            if let Some(c) = parse_proxy_url(v) {
                return Some(c);
            }
        }
    }
    for key in ["socks5", "socks"] {
        if let Some(v) = map.get(key) {
            if let Some(c) = parse_proxy_url(&format!("socks5://{}", v)) {
                return Some(c);
            }
        }
    }
    None
}

/// 系统代理：环境变量优先，其次注册表（对齐上游 `SystemProxy.fromEnvironment` / `fromWindowsSettings`）。
pub fn system_proxy() -> Option<ProxyConfig> {
    for key in [
        "https_proxy",
        "HTTPS_PROXY",
        "all_proxy",
        "ALL_PROXY",
        "http_proxy",
        "HTTP_PROXY",
    ] {
        if let Ok(v) = std::env::var(key) {
            if let Some(c) = parse_proxy_url(&v) {
                return Some(c);
            }
        }
    }
    #[cfg(windows)]
    {
        // 注册表读取失败时保持直连，不让残留开关把全部请求打进死代理。
        if let Ok(out) = std::process::Command::new("reg")
            .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", "ProxyEnable"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            let enabled = text
                .lines()
                .find(|l| l.contains("ProxyEnable"))
                .and_then(|l| l.rsplit_once("0x"))
                .and_then(|(_, v)| u32::from_str_radix(v.trim(), 16).ok())
                .unwrap_or(0);
            if enabled == 1 {
                if let Ok(out) = std::process::Command::new("reg")
                    .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", "ProxyServer"])
                    .output()
                {
                    let text = String::from_utf8_lossy(&out.stdout);
                    if let Some(line) = text.lines().find(|l| l.contains("ProxyServer")) {
                        if let Some((_, val)) = line.split_once("REG_SZ") {
                            return parse_windows_proxy_server(val.trim());
                        }
                    }
                }
            }
        }
    }
    None
}

struct Runtime {
    config: ProxyConfig,
    /// 仅 SOCKS5 上游存在时启动的本机 HTTP 桥端口。
    bridge_port: Option<u16>,
}

static RUNTIME: OnceLock<Mutex<Runtime>> = OnceLock::new();

fn runtime() -> &'static Mutex<Runtime> {
    RUNTIME.get_or_init(|| {
        Mutex::new(Runtime {
            config: ProxyConfig::default(),
            bridge_port: None,
        })
    })
}

/// 从 AppSettings 应用代理（启动时与每次 set_state 调用）。
pub fn apply_from_settings(settings: &crate::models::AppSettings) {
    // 兼容旧字段：networkProxy 从「直连 / 系统代理 / 不使用代理 / 自定义」迁移到结构化配置。
    let legacy = settings.network_proxy.as_str();
    let mut config = settings.proxy.clone();
    if !config.valid() && !config.follow_system {
        match legacy {
            "系统代理" => config.follow_system = true,
            "自定义" => {
                // 旧配置里没有地址/端口，仍按直连处理，等用户填完表单。
            }
            _ => {}
        }
    }
    apply(config);
}

pub fn apply(config: ProxyConfig) {
    let mut rt = runtime().lock().expect("proxy runtime poisoned");
    if rt.config == config {
        return;
    }
    let bridge_port = if config.valid() && config.is_socks5() {
        match start_socks5_bridge(config.clone()) {
            Ok(port) => Some(port),
            Err(e) => {
                log::warn!("SOCKS5 本机代理桥启动失败，回退直连: {e}");
                None
            }
        }
    } else {
        None
    };
    log::info!(
        "代理配置已更新: {} (bridge={:?})",
        config.summary(),
        bridge_port
    );
    rt.config = config;
    rt.bridge_port = bridge_port;
    sync_process_env(&rt);
}

/// 把代理下发到进程环境变量：Python 蜘蛛读 HTTP_PROXY/HTTPS_PROXY，
/// JVM 蜘蛛读 JAVA_TOOL_OPTIONS（含 -Dhttp(s).proxyHost/Port），与上游 ProxyRuntime 一致。
fn sync_process_env(rt: &Runtime) {
    let mut effective_url = None;
    let mut host_port = None;
    let mut auth = None;
    if rt.config.valid() {
        if rt.config.is_socks5() {
            if let Some(port) = rt.bridge_port {
                effective_url = Some(format!("http://127.0.0.1:{port}"));
                host_port = Some(("127.0.0.1".to_string(), port));
            }
        } else {
            effective_url = Some(proxy_url(&rt.config));
            host_port = Some((rt.config.host.trim().to_string(), rt.config.port));
        }
        if !rt.config.username.trim().is_empty() && !rt.config.is_socks5() {
            auth = Some((rt.config.username.trim().to_string(), rt.config.password.clone()));
        }
    } else if rt.config.follow_system {
        if let Some(c) = system_proxy() {
            effective_url = Some(proxy_url(&c));
            host_port = Some((c.host.trim().to_string(), c.port));
            if !c.username.trim().is_empty() {
                auth = Some((c.username.trim().to_string(), c.password));
            }
        }
    }
    for key in ["HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"] {
        match &effective_url {
            Some(u) => std::env::set_var(key, u),
            None => std::env::remove_var(key),
        }
    }
    // JAVA_TOOL_OPTIONS 只维护本模块注入的键，不覆盖用户已有的其他 JVM 选项。
    let mut opts: Vec<String> = std::env::var("JAVA_TOOL_OPTIONS")
        .unwrap_or_default()
        .split_whitespace()
        .filter(|s| {
            !s.starts_with("-Dhttp.proxy")
                && !s.starts_with("-Dhttps.proxy")
                && !s.starts_with("-DsocksProxyHost")
                && !s.starts_with("-DsocksProxyPort")
        })
        .map(str::to_string)
        .collect();
    if let (Some((host, port)), Some(url)) = (host_port, effective_url) {
        if url.starts_with("http://127.0.0.1:") && rt.config.is_socks5() {
            opts.push(format!("-DsocksProxyHost={host}"));
            opts.push(format!("-DsocksProxyPort={port}"));
        } else {
            opts.push(format!("-Dhttp.proxyHost={host}"));
            opts.push(format!("-Dhttp.proxyPort={port}"));
            opts.push(format!("-Dhttps.proxyHost={host}"));
            opts.push(format!("-Dhttps.proxyPort={port}"));
            if let Some((u, p)) = auth {
                opts.push(format!("-Dhttp.proxyUser={u}"));
                opts.push(format!("-Dhttp.proxyPassword={p}"));
                opts.push(format!("-Dhttps.proxyUser={u}"));
                opts.push(format!("-Dhttps.proxyPassword={p}"));
            }
        }
    }
    if opts.is_empty() {
        std::env::remove_var("JAVA_TOOL_OPTIONS");
    } else {
        std::env::set_var("JAVA_TOOL_OPTIONS", opts.join(" "));
    }
}

/// 当前用户配置（不含系统代理解析结果）。
pub fn configured() -> ProxyConfig {
    runtime().lock().expect("proxy runtime poisoned").config.clone()
}

/// SOCKS5 本机桥端口（未启用时为 None）。
pub fn bridge_port() -> Option<u16> {
    runtime().lock().expect("proxy runtime poisoned").bridge_port
}

/// 当前实际生效的上游（手动配置优先，其次系统代理）。
pub fn effective() -> Option<ProxyConfig> {
    let rt = runtime().lock().expect("proxy runtime poisoned");
    let c = &rt.config;
    if c.valid() {
        return Some(c.clone());
    }
    if c.follow_system {
        return system_proxy();
    }
    None
}

/// 统一出站 HTTP 客户端构造器：所有 reqwest 客户端都应经此创建。
pub fn client_builder() -> reqwest::ClientBuilder {
    let mut builder = reqwest::Client::builder();
    let rt = runtime().lock().expect("proxy runtime poisoned");
    let config = if rt.config.valid() {
        Some(rt.config.clone())
    } else if rt.config.follow_system {
        system_proxy()
    } else {
        None
    };
    let bridge_port = rt.bridge_port;
    drop(rt);
    let Some(config) = config else {
        return builder;
    };
    let url = if config.is_socks5() {
        match bridge_port {
            Some(port) => format!("http://127.0.0.1:{port}"),
            None => return builder,
        }
    } else {
        proxy_url(&config)
    };
    let with_auth = |p: reqwest::Proxy| {
        let p = p.no_proxy(reqwest::NoProxy::from_string(&no_proxy()));
        if config.username.trim().is_empty() {
            p
        } else {
            p.basic_auth(config.username.trim(), config.password.as_str())
        }
    };
    let http = reqwest::Proxy::http(&url).map(with_auth);
    let https = reqwest::Proxy::https(&url).map(with_auth);
    if let Ok(p) = http {
        builder = builder.proxy(p);
    }
    if let Ok(p) = https {
        builder = builder.proxy(p);
    }
    builder
}

/// 与 [client_builder] 同口径的阻塞客户端构造器（供本机中继透传订阅代理规则）。
pub fn blocking_client_builder() -> reqwest::blocking::ClientBuilder {
    let mut builder = reqwest::blocking::Client::builder();
    let rt = runtime().lock().expect("proxy runtime poisoned");
    let config = if rt.config.valid() {
        Some(rt.config.clone())
    } else if rt.config.follow_system {
        system_proxy()
    } else {
        None
    };
    let bridge_port = rt.bridge_port;
    drop(rt);
    let Some(config) = config else {
        return builder;
    };
    let url = if config.is_socks5() {
        match bridge_port {
            Some(port) => format!("http://127.0.0.1:{port}"),
            None => return builder,
        }
    } else {
        proxy_url(&config)
    };
    let with_auth = |p: reqwest::Proxy| {
        let p = p.no_proxy(reqwest::NoProxy::from_string(&no_proxy()));
        if config.username.trim().is_empty() {
            p
        } else {
            p.basic_auth(config.username.trim(), config.password.as_str())
        }
    };
    if let Ok(p) = reqwest::Proxy::http(&url).map(with_auth) {
        builder = builder.proxy(p);
    }
    if let Ok(p) = reqwest::Proxy::https(&url).map(with_auth) {
        builder = builder.proxy(p);
    }
    builder
}

/// 构造 HTTP 代理 URL（不含认证，认证由 reqwest basic_auth 注入 Proxy-Authorization）。
pub fn proxy_url(config: &ProxyConfig) -> String {
    let host = config.host.trim();
    if host.contains(':') && !host.starts_with('[') {
        format!("http://[{host}]:{}", config.port)
    } else {
        format!("http://{host}:{}", config.port)
    }
}

// ---------------------------------------------------------------------------
// SOCKS5 本机 HTTP 桥（等价上游 proxy_runtime_io.dart 的 ProxyBridge）
// ---------------------------------------------------------------------------

fn start_socks5_bridge(upstream: ProxyConfig) -> std::io::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    listener.set_nonblocking(false)?;
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(client) = stream else { continue };
            let cfg = upstream.clone();
            let _ = client.set_read_timeout(Some(Duration::from_secs(120)));
            let _ = client.set_write_timeout(Some(Duration::from_secs(120)));
            thread::spawn(move || {
                let _ = handle_bridge_client(client, &cfg);
            });
        }
    });
    Ok(port)
}

fn read_http_request_line(stream: &mut TcpStream) -> std::io::Result<String> {
    let mut buf = Vec::with_capacity(512);
    let mut byte = [0u8; 1];
    loop {
        if buf.len() > 8192 {
            return Err(std::io::Error::other("request line too long"));
        }
        stream.read_exact(&mut byte)?;
        if byte[0] == b'\n' {
            break;
        }
        buf.push(byte[0]);
    }
    let line = String::from_utf8_lossy(&buf).trim_end_matches('\r').to_string();
    Ok(line)
}

/// 解析 HTTP 代理请求的目标主机与端口。
pub fn parse_proxy_target(request_line: &str) -> Option<(String, u16, bool)> {
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_ascii_uppercase();
    let target = parts.next()?;
    if method == "CONNECT" {
        let (host, port) = target.rsplit_once(':')?;
        return Some((host.trim().trim_matches(['[', ']']).to_string(), port.parse().ok()?, true));
    }
    let rest = if target.starts_with("http://") {
        &target[7..]
    } else if target.starts_with("https://") {
        &target[8..]
    } else {
        return None;
    };
    let authority = rest.split('/').next().unwrap_or(rest);
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h.trim().trim_matches(['[', ']']).to_string(), p.parse::<u16>().ok()?),
        None => (authority.trim().to_string(), 80),
    };
    Some((host, port, false))
}

/// SOCKS5 地址字段编码（ATYP = DOMAIN / IPV4 / IPV6）。
pub fn socks5_address(host: &str, port: u16) -> Vec<u8> {
    let mut out = Vec::new();
    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        out.push(0x01);
        out.extend_from_slice(&ip.octets());
    } else if let Ok(ip) = host.parse::<std::net::Ipv6Addr>() {
        out.push(0x04);
        out.extend_from_slice(&ip.octets());
    } else {
        let bytes = host.as_bytes();
        out.push(0x03);
        out.push(bytes.len().min(255) as u8);
        out.extend_from_slice(&bytes[..bytes.len().min(255)]);
    }
    out.extend_from_slice(&port.to_be_bytes());
    out
}

fn connect_socks5(upstream: &ProxyConfig, host: &str, port: u16) -> std::io::Result<TcpStream> {
    let mut s = TcpStream::connect((upstream.host.trim(), upstream.port))?;
    s.set_read_timeout(Some(Duration::from_secs(30)))?;
    s.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut greeting = vec![0x05, 0x01];
    if !upstream.username.is_empty() {
        greeting.push(0x02); // username/password
    } else {
        greeting.push(0x00); // no auth
    }
    s.write_all(&greeting)?;
    let mut resp = [0u8; 2];
    s.read_exact(&mut resp)?;
    if resp[0] != 0x05 {
        return Err(std::io::Error::other("invalid socks5 version"));
    }
    if resp[1] == 0x02 {
        let u = upstream.username.as_bytes();
        let p = upstream.password.as_bytes();
        let mut auth = vec![0x01, u.len().min(255) as u8];
        auth.extend_from_slice(&u[..u.len().min(255)]);
        auth.push(p.len().min(255) as u8);
        auth.extend_from_slice(&p[..p.len().min(255)]);
        s.write_all(&auth)?;
        let mut ar = [0u8; 2];
        s.read_exact(&mut ar)?;
        if ar[1] != 0x00 {
            return Err(std::io::Error::other("socks5 authentication failed"));
        }
    } else if resp[1] != 0x00 {
        return Err(std::io::Error::other("socks5 auth method unacceptable"));
    }
    let mut req = vec![0x05, 0x01, 0x00];
    req.extend_from_slice(&socks5_address(host, port));
    s.write_all(&req)?;
    let mut head = [0u8; 4];
    s.read_exact(&mut head)?;
    if head[0] != 0x05 || head[1] != 0x00 {
        return Err(std::io::Error::other(format!(
            "socks5 connect failed: {}",
            head[1]
        )));
    }
    let addr_len = match head[3] {
        0x01 => 4,
        0x04 => 16,
        0x03 => {
            let mut n = [0u8; 1];
            s.read_exact(&mut n)?;
            n[0] as usize
        }
        _ => return Err(std::io::Error::other("invalid socks5 atyp")),
    };
    let mut discard = vec![0u8; addr_len + 2];
    s.read_exact(&mut discard)?;
    Ok(s)
}

fn handle_bridge_client(mut client: TcpStream, upstream: &ProxyConfig) -> std::io::Result<()> {
    // 读取请求行与全部头部，保留给明文 HTTP 转发。
    let request_line = read_http_request_line(&mut client)?;
    let mut headers = format!("{request_line}\r\n");
    loop {
        let line = read_http_request_line(&mut client)?;
        headers.push_str(&line);
        headers.push_str("\r\n");
        if line.is_empty() {
            break;
        }
    }
    let (host, port, is_connect) =
        parse_proxy_target(&request_line).ok_or_else(|| std::io::Error::other("bad proxy request"))?;
    let mut upstream_stream = connect_socks5(upstream, &host, port)?;
    let _ = upstream_stream.set_read_timeout(Some(Duration::from_secs(120)));
    let _ = upstream_stream.set_write_timeout(Some(Duration::from_secs(120)));
    if is_connect {
        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
    } else {
        upstream_stream.write_all(headers.as_bytes())?;
    }
    let mut a = client.try_clone()?;
    let mut b = upstream_stream.try_clone()?;
    let t1 = thread::spawn(move || std::io::copy(&mut a, &mut b));
    let _ = std::io::copy(&mut client, &mut upstream_stream);
    let _ = t1.join();
    Ok(())
}

/// 供 JVM / Python 蜘蛛子进程使用的代理环境变量与 JVM 参数。
pub fn process_proxy_env() -> Vec<(String, String)> {
    let Some(c) = effective() else {
        return Vec::new();
    };
    let url = if c.is_socks5() {
        let rt = runtime().lock().expect("proxy runtime poisoned");
        match rt.bridge_port {
            Some(port) => format!("http://127.0.0.1:{port}"),
            None => return Vec::new(),
        }
    } else {
        proxy_url(&c)
    };
    vec![
        ("HTTP_PROXY".into(), url.clone()),
        ("HTTPS_PROXY".into(), url.clone()),
        ("http_proxy".into(), url.clone()),
        ("https_proxy".into(), url),
    ]
}

/// 供 JVM 蜘蛛使用的 `-Dhttp.proxyHost` 等参数（对齐上游 ProxyRuntime JVM 注入）。
pub fn jvm_proxy_args() -> Vec<String> {
    let Some(c) = effective() else {
        return Vec::new();
    };
    let (host, port) = if c.is_socks5() {
        let rt = runtime().lock().expect("proxy runtime poisoned");
        match rt.bridge_port {
            Some(port) => ("127.0.0.1".to_string(), port),
            None => return Vec::new(),
        }
    } else {
        (c.host.trim().to_string(), c.port)
    };
    let mut args = vec![
        format!("-Dhttp.proxyHost={host}"),
        format!("-Dhttp.proxyPort={port}"),
        format!("-Dhttps.proxyHost={host}"),
        format!("-Dhttps.proxyPort={port}"),
    ];
    if !c.username.trim().is_empty() {
        args.push(format!("-Dhttp.proxyUser={}", c.username.trim()));
        args.push(format!("-Dhttps.proxyUser={}", c.username.trim()));
        args.push(format!("-Dhttp.proxyPassword={}", c.password));
        args.push(format!("-Dhttps.proxyPassword={}", c.password));
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_proxy_variants() {
        let a = parse_proxy_url("127.0.0.1:7897").unwrap();
        assert_eq!(a.proxy_type, "http");
        assert_eq!(a.host, "127.0.0.1");
        assert_eq!(a.port, 7897);
        assert!(a.valid());

        let b = parse_proxy_url("socks5://user:pwd@10.0.0.5:1080/").unwrap();
        assert_eq!(b.proxy_type, "socks5");
        assert_eq!(b.username, "user");
        assert_eq!(b.password, "pwd");
        assert_eq!(b.host, "10.0.0.5");
        assert_eq!(b.port, 1080);

        let c = parse_proxy_url("PROXY proxy.example.com:8080").unwrap();
        assert_eq!(c.host, "proxy.example.com");
        assert_eq!(c.port, 8080);

        assert!(parse_proxy_url("").is_none());
        assert!(parse_proxy_url("not-a-proxy").is_none());
    }

    #[test]
    fn parse_windows_multi_protocol() {
        let c = parse_windows_proxy_server("http=127.0.0.1:7897;https=127.0.0.1:7897;socks=127.0.0.1:1080").unwrap();
        assert_eq!(c.host, "127.0.0.1");
        assert_eq!(c.port, 7897);
        let s = parse_windows_proxy_server("socks=127.0.0.1:1080").unwrap();
        assert_eq!(s.proxy_type, "socks5");
        assert_eq!(s.port, 1080);
    }

    #[test]
    fn proxy_targets() {
        assert_eq!(
            parse_proxy_target("CONNECT example.com:443 HTTP/1.1"),
            Some(("example.com".into(), 443, true))
        );
        assert_eq!(
            parse_proxy_target("GET http://api.example.com:8080/v1?a=1 HTTP/1.1"),
            Some(("api.example.com".into(), 8080, false))
        );
        assert_eq!(
            parse_proxy_target("GET http://example.com/v1 HTTP/1.1"),
            Some(("example.com".into(), 80, false))
        );
        assert_eq!(parse_proxy_target("GET /local HTTP/1.1"), None);
    }

    #[test]
    fn socks5_address_encoding() {
        assert_eq!(socks5_address("127.0.0.1", 1080), vec![1, 127, 0, 0, 1, 4, 56]);
        let d = socks5_address("example.com", 443);
        assert_eq!(d[0], 3);
        assert_eq!(d[1], 11);
        assert_eq!(&d[2..13], b"example.com");
        assert_eq!(&d[13..15], &443u16.to_be_bytes());
    }

    #[test]
    fn summary_and_url() {
        let c = ProxyConfig {
            enabled: true,
            follow_system: false,
            proxy_type: "socks5".into(),
            host: "127.0.0.1".into(),
            port: 1080,
            username: "u".into(),
            password: "p".into(),
        };
        assert_eq!(c.summary(), "SOCKS5 127.0.0.1:1080（带认证）");
        assert_eq!(proxy_url(&c), "http://127.0.0.1:1080");
        let direct = ProxyConfig::default();
        assert_eq!(direct.summary(), "直连");
    }
}
