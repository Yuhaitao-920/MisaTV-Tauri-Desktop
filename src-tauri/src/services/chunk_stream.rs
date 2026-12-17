//! 本机取流地址优化，1:1 对齐上游 services/jar_spider/jar_spider.dart：
//! - `tuneChunkUrl`：加固壳写死的 thread/chunk 会被服务端夹小，改写成实测最优值；
//! - `warmUpLocalPlayUrl`：壳内 Java 取流服务首次访问要先完成一次上游取链再登记会话，
//!   否则播放器并发探针会踩竞态，表现为「一直加载中」。

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// 服务端把 thread 夹到 1..10，直接给上限（上游 _chunkThreads）。
const CHUNK_THREADS: &str = "10";
/// 分片大小 KB：实测 2MB 最快（上游 _chunkKb）。
const CHUNK_KB: &str = "2048";

/// 是否是壳内自带取流服务的本机 `/chunk` 地址（上游 isLocalChunkPlayUrl）。
pub fn is_local_chunk_play_url(url: &str) -> bool {
    let trimmed = url.trim();
    if !trimmed.to_ascii_lowercase().starts_with("http://") {
        return false;
    }
    let rest = &trimmed[7..];
    let authority_end = rest
        .find(|c| c == '/' || c == '?' || c == '#')
        .unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host = authority.split(':').next().unwrap_or("");
    if !host.eq_ignore_ascii_case("127.0.0.1") && !host.eq_ignore_ascii_case("localhost") {
        return false;
    }
    let path_end = rest[authority_end..]
        .find(|c| c == '?' || c == '#')
        .map(|i| authority_end + i)
        .unwrap_or(rest.len());
    rest[authority_end..path_end] == *"/chunk"
}

/// 把壳给的 `/chunk` 地址按实测最优的 thread/chunk 重写（上游 tuneChunkUrl）。
/// 只改这两个参数，其余（id、签名等）按原始字节保留，避免破坏壳的验签。
pub fn tune_chunk_url(url: &str) -> String {
    if !is_local_chunk_play_url(url) {
        return url.to_string();
    }
    let trimmed = url.trim();
    let q_index = match trimmed.find('?') {
        Some(i) => i,
        None => return url.to_string(),
    };
    let hash_index = trimmed[q_index + 1..]
        .find('#')
        .map(|i| q_index + 1 + i);
    let query_end = hash_index.unwrap_or(trimmed.len());
    let query = &trimmed[q_index + 1..query_end];
    if query.is_empty() {
        return url.to_string();
    }
    let mut parts: Vec<String> = query.split('&').map(|s| s.to_string()).collect();
    let mut has_chunk = false;
    let mut has_thread = false;
    for part in parts.iter_mut() {
        let key = part.split('=').next().unwrap_or("");
        if key == "chunk" {
            has_chunk = true;
            *part = format!("chunk={CHUNK_KB}");
        } else if key == "thread" {
            has_thread = true;
            *part = format!("thread={CHUNK_THREADS}");
        }
    }
    // 没有 chunk 参数说明不是这套壳的 /chunk 形态，不动。
    if !has_chunk {
        return url.to_string();
    }
    if !has_thread {
        parts.push(format!("thread={CHUNK_THREADS}"));
    }
    let suffix = hash_index.map(|i| &trimmed[i..]).unwrap_or("");
    format!("{}?{}{}", &trimmed[..q_index], parts.join("&"), suffix)
}

/// 解析本机 URL 的 host / port / 请求目标（含 query）。
fn parse_local_target(url: &str) -> Option<(String, u16, String)> {
    let trimmed = url.trim();
    let rest = trimmed.strip_prefix("http://")?;
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().ok()?),
        None => (authority.to_string(), 80),
    };
    let path = if authority_end < rest.len() { &rest[authority_end..] } else { "/" };
    Some((host, port, path.to_string()))
}

/// 壳的响应会带两条相同的 Content-Length，reqwest 会直接抛错，
/// 所以按上游用裸 TCP 手写 Range 探针，只看状态行。
pub fn warm_up_local_play_url(url: &str) -> bool {
    if !is_local_chunk_play_url(url) {
        return true;
    }
    let (host, port, target) = match parse_local_target(url) {
        Some(v) => v,
        None => return false,
    };
    let result = (|| -> std::io::Result<bool> {
        let mut stream = TcpStream::connect_timeout(
            &format!("{host}:{port}").parse().map_err(|_| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid address")
            })?,
            Duration::from_secs(8),
        )?;
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        stream.set_write_timeout(Some(Duration::from_secs(8)))?;
        let request = format!(
            "GET {target} HTTP/1.1\r\nHost: {host}:{port}\r\nUser-Agent: MisaTV\r\nAccept: */*\r\nAccept-Encoding: identity\r\nRange: bytes=0-1023\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes())?;
        stream.flush()?;
        let mut buf = [0u8; 4096];
        let read = stream.read(&mut buf)?;
        let head = String::from_utf8_lossy(&buf[..read]);
        let status = head
            .lines()
            .next()
            .and_then(|line| {
                let mut it = line.split_whitespace();
                it.next()?;
                it.next()?.parse::<u16>().ok()
            })
            .unwrap_or(0);
        Ok(status > 0 && status < 400)
    })();
    match result {
        Ok(ok) => {
            log::info!("/chunk 预热{}", if ok { "成功" } else { "失败" });
            ok
        }
        Err(e) => {
            log::warn!("/chunk 预热失败: {e}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunes_chunk_url_preserving_signature() {
        let url = "http://127.0.0.1:19979/chunk?id=abc&sign=a/b+c=&thread=32&chunk=64";
        assert_eq!(
            tune_chunk_url(url),
            "http://127.0.0.1:19979/chunk?id=abc&sign=a/b+c=&thread=10&chunk=2048"
        );
    }

    #[test]
    fn leaves_remote_and_non_chunk_urls_untouched() {
        let remote = "https://example.com/chunk?thread=32&chunk=64";
        assert_eq!(tune_chunk_url(remote), remote);
        let proxy = "http://127.0.0.1:9978/proxy?do=pan&thread=32";
        assert_eq!(tune_chunk_url(proxy), proxy);
    }

    #[test]
    fn detects_local_chunk_url() {
        assert!(is_local_chunk_play_url(
            "http://127.0.0.1:19979/chunk?id=abc"
        ));
        assert!(is_local_chunk_play_url("http://localhost/chunk?id=abc"));
        assert!(!is_local_chunk_play_url("http://127.0.0.1:9978/proxy?do=pan"));
    }
}
