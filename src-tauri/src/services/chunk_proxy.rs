//! 本机 /chunk 流净化代理，对齐上游 LocalRelay 的职责：
//! 加固壳的 Java 取流服务在首次访问时会写两条相同的 Content-Length，
//! ExoPlayer 能容忍，但 mpv 的 demuxer 会判成 ErrorUnknownFormat。
//! 这里用裸 TCP 做流式转发（不整体缓冲），只保留一条 Content-Length，
//! 并规范化状态码 / Content-Type / CORS，让 mpv 能正常探测并解码。

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

/// 代理监听端口。resolve_play 会把壳的 /chunk 地址改写成这里的 /raw?url=...
pub const PROXY_PORT: u16 = 19977;

/// 封面图缓存目录，由 setup 时注入；/img 路由共用本代理端口。
static IMG_CACHE_DIR: OnceLock<PathBuf> = OnceLock::new();

/// 注入封面图缓存目录（在 chunk_proxy::start 之前调用）。
pub fn set_img_cache_dir(dir: PathBuf) {
    let _ = IMG_CACHE_DIR.set(dir);
}

/// 把壳的本机 /chunk 地址包成净化代理地址。
pub fn proxy_url(url: &str) -> String {
    let mut enc = url::form_urlencoded::Serializer::new(String::new());
    enc.append_pair("url", url);
    format!("http://127.0.0.1:{PROXY_PORT}/raw?{}", enc.finish())
}

/// 启动本机流净化代理。
pub fn start() {
    std::thread::spawn(|| {
        let server = match TcpListener::bind(("127.0.0.1", PROXY_PORT)) {
            Ok(s) => s,
            Err(e) => {
                log::error!("[chunk-proxy] 无法监听 127.0.0.1:{PROXY_PORT}: {e}");
                return;
            }
        };
        log::info!("[chunk-proxy] 监听 127.0.0.1:{PROXY_PORT}");
        for stream in server.incoming() {
            match stream {
                Ok(client) => {
                    std::thread::spawn(move || handle_client(client));
                }
                Err(e) => log::warn!("[chunk-proxy] accept: {e}"),
            }
        }
    });
}

fn handle_client(mut client: TcpStream) {
    let _ = client.set_read_timeout(Some(Duration::from_secs(120)));
    let _ = client.set_write_timeout(Some(Duration::from_secs(120)));
    let request = match read_head(&mut client) {
        Ok(r) => r,
        Err(_) => return,
    };
    let head = String::from_utf8_lossy(&request);
    let mut lines = head.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let target = parts.next().unwrap_or("");
    let mut req_headers: HashMap<String, String> = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            req_headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    // 只代理 /raw?url=<encoded> 与 /img?u=<encoded>&ref=<referer>；其它路径 404。
    let uri = match url::Url::parse(&format!("http://proxy.local{target}")) {
        Ok(u) => u,
        Err(_) => {
            let _ = client.write_all(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            return;
        }
    };
    if uri.path() == "/img" {
        let (resp_head, body) = if let Some(dir) = IMG_CACHE_DIR.get() {
            super::image_proxy::fetch_image_with_auth(
                uri.query_pairs().find(|(k, _)| k == "u").map(|(_, v)| v.into_owned()).unwrap_or_default().as_str(),
                uri.query_pairs().find(|(k, _)| k == "ref").map(|(_, v)| v.into_owned()).unwrap_or_default().as_str(),
                uri.query_pairs().find(|(k, _)| k == "authk").map(|(_, v)| v.into_owned()).unwrap_or_default().as_str(),
                uri.query_pairs().find(|(k, _)| k == "authv").map(|(_, v)| v.into_owned()).unwrap_or_default().as_str(),
                dir,
            )
        } else {
            (
                "HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                Vec::new(),
            )
        };
        let _ = client.write_all(resp_head.as_bytes());
        let _ = client.write_all(&body);
        let _ = client.flush();
        return;
    }
    if uri.path() != "/raw" {
        let _ = client.write_all(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        return;
    }
    let upstream_url = match uri.query_pairs().find(|(k, _)| k == "url") {
        Some((_, v)) => v.into_owned(),
        None => {
            let _ = client.write_all(
                b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            return;
        }
    };
    let (host, port, path) = match parse_local_target(&upstream_url) {
        Some(v) => v,
        None => {
            let _ = client.write_all(
                b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            return;
        }
    };

    let mut upstream = match TcpStream::connect((host.as_str(), port)) {
        Ok(s) => s,
        Err(e) => {
            log::warn!("[chunk-proxy] 连接壳 {host}:{port} 失败: {e}");
            let _ = client.write_all(
                b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            return;
        }
    };
    let _ = upstream.set_read_timeout(Some(Duration::from_secs(120)));
    let _ = upstream.set_write_timeout(Some(Duration::from_secs(120)));

    // 透传 Range / If-Range / User-Agent / Accept 给壳；其余请求头丢弃，
    // 避免 WebView 的浏览器头被壳当成跨域请求拦掉（对齐上游 withoutBrowserHeaders）。
    let mut forward = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}:{port}\r\nAccept-Encoding: identity\r\nConnection: close\r\n"
    );
    for key in ["range", "if-range", "user-agent", "accept"] {
        if let Some(value) = req_headers.get(key) {
            forward.push_str(&format!("{}: {}\r\n", title_case(key), value));
        }
    }
    forward.push_str("\r\n");
    if let Err(e) = upstream.write_all(forward.as_bytes()) {
        log::warn!("[chunk-proxy] 转发请求失败: {e}");
        return;
    }
    let _ = upstream.flush();

    let raw_head = match read_head(&mut upstream) {
        Ok(h) => h,
        Err(e) => {
            log::warn!("[chunk-proxy] 读壳响应头失败: {e}");
            let _ = client.write_all(
                b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            return;
        }
    };
    let text = String::from_utf8_lossy(&raw_head);
    let sanitized = sanitize_response_head(&text);
    // 记录上游 Range 读盘行为（对齐上游 play_seek_probe.dart）：
    // 按文件总长分桶，识别「只顺序读、从不 seek 到文件尾」的病态模式。
    if let Some(total) = sanitized
        .content_range
        .as_deref()
        .and_then(super::seek_probe::total_from_content_range)
    {
        let start = req_headers
            .get("range")
            .map(|v| super::seek_probe::start_from_range(v))
            .unwrap_or(0);
        super::seek_probe::SeekProbe::global().note_range(start, total);
    }
    log::info!(
        "[chunk-proxy] {} -> {} ({} bytes 响应头, {} 条 CL 去重)",
        target.chars().take(60).collect::<String>(),
        sanitized.status.chars().take(40).collect::<String>(),
        raw_head.len(),
        sanitized.duplicate_content_lengths,
    );
    if let Err(e) = client.write_all(sanitized.head.as_bytes()) {
        log::warn!("[chunk-proxy] 回写响应头失败: {e}");
        return;
    }
    let _ = client.flush();

    // 真正的流式转发：分片读、分片写，整部电影不会进内存。
    let mut buf = [0u8; 64 * 1024];
    loop {
        match upstream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if client.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
            Err(e) => {
                log::debug!("[chunk-proxy] 转发中断: {e}");
                break;
            }
        }
    }
    let _ = client.flush();
}

struct SanitizedHead {
    head: String,
    status: String,
    duplicate_content_lengths: usize,
    content_range: Option<String>,
}

/// 去掉重复的 Content-Length / Transfer-Encoding，补齐 CORS 与 close。
/// mpv 的 HTTP demuxer 遇到两条 Content-Length 会直接判 ErrorUnknownFormat。
fn sanitize_response_head(raw: &str) -> SanitizedHead {
    let mut status = String::new();
    let mut content_type = String::new();
    let mut content_length: Option<String> = None;
    let mut content_range: Option<String> = None;
    let mut accept_ranges: Option<String> = None;
    let mut duplicates = 0usize;

    for line in raw.lines() {
        if status.is_empty() {
            // 只保留版本 + 状态码 + 原因短语，壳有时会重复写状态行。
            let trimmed = line.trim();
            if trimmed.to_ascii_lowercase().starts_with("http/") {
                status = trimmed.to_string();
            }
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("content-length:") {
            if content_length.is_some() {
                duplicates += 1;
                continue;
            }
            content_length = Some(line.trim().to_string());
        } else if lower.starts_with("content-type:") {
            if content_type.is_empty() {
                content_type = line.trim().to_string();
            }
        } else if lower.starts_with("content-range:") {
            if content_range.is_none() {
                content_range = Some(line.trim().to_string());
            }
        } else if lower.starts_with("accept-ranges:") {
            if accept_ranges.is_none() {
                accept_ranges = Some(line.trim().to_string());
            }
        }
        // 丢弃 Transfer-Encoding / Connection / 重复状态行等一切可能导致 mpv 误判的头。
    }

    if status.is_empty() {
        status = "HTTP/1.1 200 OK".to_string();
    }
    if content_type.is_empty() {
        // 壳的 /chunk 返回的是视频字节流；给一个 mpv 能直接探测的通用类型。
        content_type = "Content-Type: application/octet-stream".to_string();
    }
    let mut head = format!("{status}\r\n{content_type}\r\n");
    if let Some(v) = content_length {
        head.push_str(&v);
        head.push_str("\r\n");
    }
    if let Some(ref v) = content_range {
        head.push_str(v);
        head.push_str("\r\n");
    }
    if let Some(v) = accept_ranges {
        head.push_str(&v);
        head.push_str("\r\n");
    } else {
        head.push_str("Accept-Ranges: bytes\r\n");
    }
    head.push_str("Access-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n");
    SanitizedHead {
        head,
        status,
        duplicate_content_lengths: duplicates,
        content_range,
    }
}

/// 读 HTTP 头（到 CRLFCRLF），带上限防止壳写坏响应时无限等待。
fn read_head(stream: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(4096);
    let mut one = [0u8; 1];
    while buf.len() < 32 * 1024 {
        let n = stream.read(&mut one)?;
        if n == 0 {
            break;
        }
        buf.push(one[0]);
        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    Ok(buf)
}

fn parse_local_target(url: &str) -> Option<(String, u16, String)> {
    let rest = url.trim().strip_prefix("http://")?;
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().ok()?),
        None => (authority.to_string(), 80),
    };
    let path = if authority_end < rest.len() {
        rest[authority_end..].to_string()
    } else {
        "/".to_string()
    };
    Some((host, port, path))
}

fn title_case(key: &str) -> String {
    key.split('-')
        .map(|p| {
            let mut c = p.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_wraps_chunk_url() {
        let url = "http://127.0.0.1:19979/chunk?id=abc&sign=a/b+c=";
        let wrapped = proxy_url(url);
        assert!(wrapped.starts_with("http://127.0.0.1:19977/raw?url="));
        assert!(wrapped.contains("id%3Dabc"));
    }

    #[test]
    fn sanitize_drops_duplicate_content_length() {
        let raw = "HTTP/1.1 206 Partial Content\r\nContent-Type: video/mp4\r\nContent-Length: 1024\r\nContent-Length: 1024\r\nContent-Range: bytes 0-1023/9999\r\nTransfer-Encoding: chunked\r\nAccess-Control-Allow-Origin: *\r\n\r\n";
        let out = sanitize_response_head(raw);
        assert_eq!(out.duplicate_content_lengths, 1);
        assert_eq!(out.head.matches("Content-Length:").count(), 1);
        assert!(!out.head.to_ascii_lowercase().contains("transfer-encoding"));
        assert!(out.head.contains("HTTP/1.1 206 Partial Content"));
        assert!(out.head.contains("Content-Range: bytes 0-1023/9999"));
    }

    #[test]
    fn sanitize_adds_defaults() {
        let out = sanitize_response_head("HTTP/1.1 200 OK\r\n\r\n");
        assert!(out.head.contains("application/octet-stream"));
        assert!(out.head.contains("Accept-Ranges: bytes"));
    }
}
