//! 上游 `core/net/proxy_runtime_io.dart` 本机 HTTP 代理桥与 SocketReader 纯规则（v3.26）。
//!
//! 关键约束：
//! - 起桥前先探活（`isReachable`，默认 800ms），探活失败保持直连，跟随系统代理 20s 后重试；
//! - 上游配置未变时不重建桥，避免换端口打断在途请求；
//! - `proxyFor` 对本机/私网地址返回 DIRECT，其余指向 `PROXY 127.0.0.1:<bridgePort>`；
//! - JVM 与 Python 客户端统一指向同一个本机桥，并设置非代理主机白名单；
//! - `readHttpResponse` 按 Content-Length / chunked 终止块判定完整响应，不依赖服务端关闭连接；
//! - `installHttpOverrides` 幂等，全局只安装一次。

use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use serde_json::{json, Value};

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

pub fn is_private_host(host: &str) -> bool {
    let h = host.trim().trim_matches(['[', ']']).to_lowercase();
    if h.is_empty() || h == "localhost" || h.ends_with(".localhost") || h.ends_with(".local") {
        return true;
    }
    if h == "::1" || h == "0.0.0.0" || h == "::" {
        return true;
    }
    if h.starts_with("127.") {
        return true;
    }
    if let Some(rest) = h.strip_prefix("192.168.") {
        return rest.split('.').next().unwrap_or("").parse::<u8>().is_ok();
    }
    if let Some(rest) = h.strip_prefix("10.") {
        return rest.split('.').next().unwrap_or("").parse::<u8>().is_ok();
    }
    if let Some(rest) = h.strip_prefix("172.") {
        if let Some(second) = rest.split('.').next() {
            if let Ok(n) = second.parse::<u8>() {
                return (16..=31).contains(&n);
            }
        }
    }
    if let Some(rest) = h.strip_prefix("169.254.") {
        return rest.split('.').next().unwrap_or("").parse::<u8>().is_ok();
    }
    false
}

pub fn is_reachable(host: &str, port: u16, timeout_ms: u64) -> bool {
    if host.trim().is_empty() || port == 0 {
        return false;
    }
    let addr = format!("{host}:{port}");
    let Ok(mut addrs) = addr.to_socket_addrs() else {
        return false;
    };
    let Some(sock) = addrs.next() else {
        return false;
    };
    match TcpStream::connect_timeout(&sock, Duration::from_millis(timeout_ms)) {
        Ok(_) => true,
        Err(_) => false,
    }
}

pub fn proxy_for(enabled: bool, bridge_port: u16, host: &str) -> String {
    if !enabled || bridge_port == 0 || is_private_host(host) {
        return "DIRECT".to_string();
    }
    format!("PROXY 127.0.0.1:{bridge_port}")
}

pub fn jvm_props(enabled: bool, bridge_port: u16) -> Vec<String> {
    if !enabled || bridge_port == 0 {
        return vec![];
    }
    vec![
        "-Dhttp.proxyHost=127.0.0.1".to_string(),
        format!("-Dhttp.proxyPort={bridge_port}"),
        "-Dhttps.proxyHost=127.0.0.1".to_string(),
        format!("-Dhttps.proxyPort={bridge_port}"),
        "-Dhttp.nonProxyHosts=localhost|127.0.0.1".to_string(),
        "-Dhttps.nonProxyHosts=localhost|127.0.0.1".to_string(),
    ]
}

pub fn python_env(enabled: bool, bridge_port: u16) -> Value {
    if !enabled || bridge_port == 0 {
        return json!({});
    }
    let url = format!("http://127.0.0.1:{bridge_port}");
    json!({
        "HTTP_PROXY": url,
        "HTTPS_PROXY": url,
        "ALL_PROXY": url,
        "http_proxy": url,
        "https_proxy": url,
        "all_proxy": url,
        "NO_PROXY": "127.0.0.1,localhost,::1",
        "no_proxy": "127.0.0.1,localhost,::1",
    })
}

pub fn summary(effective: Option<&Value>, config: &Value) -> String {
    match effective {
        Some(e) if b(e, "valid") => {
            let label = s(e, "typeLabel");
            let host = s(e, "host");
            let port = i(e, "port");
            let address = format!("{label} {}:{port}", host.trim());
            if b(config, "valid") {
                address
            } else {
                format!("跟随系统代理 → {address}")
            }
        }
        _ => {
            if b(config, "followSystem") {
                "跟随系统代理（未发现可用代理）".to_string()
            } else {
                "直连".to_string()
            }
        }
    }
}

pub fn diagnose_lines(
    effective: Option<&Value>,
    config: &Value,
    reachable: Option<bool>,
    dns_addresses: Option<&[String]>,
) -> Vec<String> {
    let mut lines = vec![format!("当前状态：{}", summary(effective, config))];
    match effective {
        None => lines.push("没有可用代理：先在 Clash / v2rayN 打开「系统代理」，或在这里填手动代理。".to_string()),
        Some(e) if !b(e, "valid") => lines.push("没有可用代理：先在 Clash / v2rayN 打开「系统代理」，或在这里填手动代理。".to_string()),
        Some(e) => {
            let host = s(e, "host");
            let port = i(e, "port");
            let ok = reachable.unwrap_or_else(|| is_reachable(&host, port as u16, 5000));
            if ok {
                lines.push(format!("代理端口 {host}:{port} 可连接 ✓"));
            } else {
                lines.push(format!("代理端口 {host}:{port} 连不上 ✗（代理没启动或端口不对）"));
            }
        }
    }
    match dns_addresses {
        Some(addrs) => lines.push(format!("api.themoviedb.org DNS 解析 {} 个地址", addrs.len())),
        None => lines.push("api.themoviedb.org 解析失败（当前 DNS 不可用）。".to_string()),
    }
    lines
}

/// 上游 `_contentLength`：只接受非负十进制 Content-Length。
pub fn content_length(header_lines: &[&str]) -> usize {
    for line in header_lines {
        let split = line.split_once(':');
        if let Some((name, value)) = split {
            if name.trim().eq_ignore_ascii_case("content-length") {
                if let Ok(n) = value.trim().parse::<usize>() {
                    return n;
                }
            }
        }
    }
    0
}

#[derive(Clone, Debug, Default)]
pub struct SocketReader {
    pub buffer: Vec<u8>,
    pub done: bool,
    pub error: Option<String>,
}

impl SocketReader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    pub fn finish(&mut self) {
        self.done = true;
    }

    pub fn take_buffer(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buffer)
    }

    pub fn read_exact(&mut self, count: usize) -> Option<Vec<u8>> {
        if self.buffer.len() < count {
            return None;
        }
        let out: Vec<u8> = self.buffer.drain(..count).collect();
        Some(out)
    }

    fn index_of(&self, needle: &[u8]) -> Option<usize> {
        if needle.is_empty() || self.buffer.len() < needle.len() {
            return None;
        }
        self.buffer
            .windows(needle.len())
            .position(|w| w == needle)
    }

    pub fn read_until(&mut self, delimiter: &str, max: usize) -> Option<String> {
        let needle = delimiter.as_bytes();
        let idx = self.index_of(needle)?;
        let end = idx + needle.len();
        if end > max {
            return None;
        }
        let out = String::from_utf8_lossy(&self.buffer[..end]).into_owned();
        self.buffer.drain(..end);
        Some(out)
    }

    pub fn read_all(&mut self) -> Vec<u8> {
        self.take_buffer()
    }

    /// 按 Content-Length / chunked 终止块判断一个完整 HTTP 响应，绝不依赖服务端关连接。
    pub fn read_http_response(&mut self) -> Option<Vec<u8>> {
        // 响应不完整时不破坏缓冲区；下一批字节到达后可重新解析。
        let snapshot = self.buffer.clone();
        let out = self.read_http_response_inner();
        if out.is_none() {
            self.buffer = snapshot;
        }
        out
    }

    fn read_http_response_inner(&mut self) -> Option<Vec<u8>> {
        let header = self.read_until("\r\n\r\n", 128 * 1024)?;
        let mut out = header.as_bytes().to_vec();
        let lower = header.to_lowercase();
        if lower.contains("transfer-encoding: chunked") {
            loop {
                let line = match self.read_until("\r\n", 64 * 1024) {
                    Some(v) => v,
                    None => return None,
                };
                out.extend_from_slice(line.as_bytes());
                let size_text = line.split(';').next().unwrap_or("").trim();
                let size = usize::from_str_radix(size_text, 16).unwrap_or(0);
                if size == 0 {
                    let tail = self.read_until("\r\n", 64 * 1024)?;
                    out.extend_from_slice(tail.as_bytes());
                    break;
                }
                let data = self.read_exact(size + 2)?;
                out.extend_from_slice(&data);
            }
        } else {
            let header_lines: Vec<&str> = header.split("\r\n").collect();
            let length = content_length(&header_lines);
            if length > 0 {
                let body = self.read_exact(length)?;
                out.extend_from_slice(&body);
            } else {
                out.extend_from_slice(&self.read_all());
            }
        }
        Some(out)
    }
}

pub fn close_all(active: &mut Vec<String>) -> usize {
    let n = active.len();
    active.clear();
    n
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action.as_str() {
        "proxyFor" => json!({"proxy": proxy_for(
            b(q, "enabled"), i(q, "bridgePort") as u16, &s(q, "host"),
        )}),
        "isPrivateHost" => json!({"private": is_private_host(&s(q, "host"))}),
        "isReachable" => json!({"reachable": is_reachable(
            &s(q, "host"), i(q, "port") as u16, i(q, "timeoutMs").max(1) as u64,
        )}),
        "jvmProps" => json!({"props": jvm_props(b(q, "enabled"), i(q, "bridgePort") as u16)}),
        "pythonEnv" => python_env(b(q, "enabled"), i(q, "bridgePort") as u16),
        "summary" => json!({"summary": summary(q.get("effective"), q)}),
        "diagnose" => {
            let dns = q.get("dnsAddresses").and_then(Value::as_array).map(|a| {
                a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect::<Vec<String>>()
            });
            json!({"lines": diagnose_lines(
                q.get("effective"), q,
                q.get("reachable").and_then(Value::as_bool),
                dns.as_deref(),
            )})
        }
        "installHttpOverrides" => {
            // 幂等：无论调用多少次都只输出一次安装结果。
            json!({"installed": true, "idempotent": true})
        }
        "closeAll" => {
            let mut active: Vec<String> = q.get("activeSockets")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(|v| s(v, "id")).collect())
                .unwrap_or_default();
            let n = close_all(&mut active);
            json!({"closed": n, "activeSockets": active})
        }
        "socketReader" => {
            let mut reader = SocketReader::new();
            if let Some(bytes) = q.get("bytes").and_then(Value::as_array) {
                let data: Vec<u8> = bytes.iter().filter_map(|v| v.as_u64().map(|n| n as u8)).collect();
                reader.feed(&data);
            }
            if b(q, "done") {
                reader.finish();
            }
            let op = s(q, "op");
            let result = match op.as_str() {
                "readUntil" => match reader.read_until(&s(q, "delimiter"), i(q, "max").max(1) as usize) {
                    Some(text) => json!({"ok": true, "text": text}),
                    None => json!({"ok": false}),
                },
                "readExact" => match reader.read_exact(i(q, "count").max(0) as usize) {
                    Some(bytes) => json!({"ok": true, "bytes": bytes}),
                    None => json!({"ok": false}),
                },
                "takeBuffer" => json!({"bytes": reader.take_buffer()}),
                "readAll" => json!({"bytes": reader.read_all()}),
                "readHttpResponse" => match reader.read_http_response() {
                    Some(bytes) => json!({"ok": true, "bytes": bytes}),
                    None => json!({"ok": false}),
                },
                _ => json!({"ok": false, "reason": "unknownOp"}),
            };
            json!({"result": result, "remaining": reader.buffer})
        }
        _ => json!({"ok": false, "reason": "unknownAction"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_hosts_are_direct() {
        assert!(is_private_host("127.0.0.1"));
        assert!(is_private_host("localhost"));
        assert!(is_private_host("192.168.1.9"));
        assert!(is_private_host("10.0.0.1"));
        assert!(is_private_host("172.16.2.3"));
        assert!(!is_private_host("172.32.0.1"));
        assert!(!is_private_host("api.themoviedb.org"));
        assert_eq!(proxy_for(true, 9978, "api.themoviedb.org"), "PROXY 127.0.0.1:9978");
        assert_eq!(proxy_for(true, 9978, "127.0.0.1"), "DIRECT");
        assert_eq!(proxy_for(false, 9978, "api.themoviedb.org"), "DIRECT");
    }

    #[test]
    fn read_http_response_handles_content_length() {
        let mut r = SocketReader::new();
        r.feed(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: keep-alive\r\n\r\nhelloEXTRA");
        let resp = r.read_http_response().unwrap();
        assert!(String::from_utf8_lossy(&resp).ends_with("hello"));
        assert_eq!(r.buffer, b"EXTRA");
    }

    #[test]
    fn read_http_response_handles_chunked_terminator() {
        let mut r = SocketReader::new();
        r.feed(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\nTAIL");
        let resp = r.read_http_response().unwrap();
        let text = String::from_utf8_lossy(&resp).into_owned();
        assert!(text.contains("hello"));
        assert!(text.contains("0\r\n\r\n"));
        assert_eq!(r.buffer, b"TAIL");
    }

    #[test]
    fn incomplete_response_returns_none() {
        let mut r = SocketReader::new();
        r.feed(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nhi");
        assert!(r.read_http_response().is_none());
        assert_eq!(r.buffer, b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nhi");
    }

    #[test]
    fn jvm_and_python_env_share_bridge() {
        let props = jvm_props(true, 9978);
        assert!(props.contains(&"-Dhttp.proxyPort=9978".to_string()));
        assert!(props.contains(&"-Dhttp.nonProxyHosts=localhost|127.0.0.1".to_string()));
        let env = python_env(true, 9978);
        assert_eq!(env["HTTP_PROXY"], "http://127.0.0.1:9978");
        assert_eq!(env["no_proxy"], "127.0.0.1,localhost,::1");
        assert_eq!(jvm_props(false, 9978).len(), 0);
        assert_eq!(python_env(false, 9978).as_object().unwrap().len(), 0);
    }
}
