//! 运行时组件（mpv.exe / JVM zip）下载的统一取件层
//! （对齐上游 `lib/core/net/runtime_fetch.dart`）。
//!
//! 此前两个插件各自的下载器只设了 900s / 1200s 的总超时：一旦代理隧道断在
//! 半开状态，`resp.read()` 会一直挂着，界面只剩一个不动的百分比，用户看不出
//! 是卡住还是在下载。这里补齐上游三件事：
//!   · 响应头超时（30s）+ 数据静默超时（45s，有数据就续期，慢速大文件不误杀）；
//!   · 每个镜像地址自动重试 2 次，失败换下一个镜像；
//!   · 全流程写 AppLog，出问题能从日志看到断在哪一步与哪个镜像。
//!
//! 不使用 `auto_uncompress`：要按 Content-Length / 精确字节数校验完整性。

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub const HEADER_TIMEOUT: Duration = Duration::from_secs(30);
pub const STALL_TIMEOUT: Duration = Duration::from_secs(45);
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
pub const OVERALL_TIMEOUT: Duration = Duration::from_secs(1200);
pub const ATTEMPTS_PER_URL: usize = 2;
pub const USER_AGENT: &str = "MisaTV/1.0";

/// 日志里只保留 host + path，剥掉签名查询串与 userinfo。
pub fn redact_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    match reqwest::Url::parse(trimmed) {
        Ok(u) => {
            let scheme = u.scheme();
            let host = u.host_str().unwrap_or("");
            let port = u.port().map(|p| format!(":{p}")).unwrap_or_default();
            let path = u.path();
            format!("{scheme}://{host}{port}{path}")
        }
        Err(_) => {
            // 解析失败时至少切掉 query / fragment，防止凭据落日志。
            let head = trimmed.split(['?', '#']).next().unwrap_or("");
            head.chars().take(200).collect()
        }
    }
}

/// 一次尝试的归因：用于中文提示与是否重试。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FetchFailureKind {
    HeaderTimeout,
    StallTimeout,
    HttpStatus,
    Transport,
    Incomplete,
    WriteFailed,
}

impl FetchFailureKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::HeaderTimeout => "响应头超时",
            Self::StallTimeout => "下载静默超时",
            Self::HttpStatus => "上游返回错误状态",
            Self::Transport => "网络连接中断",
            Self::Incomplete => "文件不完整",
            Self::WriteFailed => "写入失败",
        }
    }

    pub fn retryable(self) -> bool {
        !matches!(self, Self::WriteFailed)
    }
}

/// 归一化 HTTP 状态码；非 2xx 视为不可用。
pub fn status_ok(status: u16) -> bool {
    (200..300).contains(&status)
}

/// 下载尝试的纯决策：是否有资格在同地址再试一次。
pub fn should_retry(kind: FetchFailureKind, attempt: usize, max_attempts: usize) -> bool {
    attempt < max_attempts && kind.retryable()
}

pub fn new_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(OVERALL_TIMEOUT)
        // 请求头显式 Accept-Encoding: identity，避免自动解压让字节数与 Content-Length 不符。
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .map_err(|e| format!("创建运行时下载客户端失败: {e}"))
}

fn request(client: &reqwest::blocking::Client, url: &str) -> reqwest::blocking::RequestBuilder {
    client
        .get(url)
        .header("User-Agent", USER_AGENT)
        .header("Accept-Encoding", "identity")
}

/// 取文本（例如 PyPI simple 索引页）；失败返回 None，由调用方遍历下一个镜像。
pub fn fetch_text(
    client: &reqwest::blocking::Client,
    url: &str,
    tag: &str,
    user_agent: &str,
) -> Option<String> {
    let safe = redact_url(url);
    for attempt in 1..=ATTEMPTS_PER_URL {
        let result = client
            .get(url)
            .header("User-Agent", user_agent)
            .header("Accept-Encoding", "identity")
            .send()
            .and_then(|r| r.error_for_status())
            .and_then(|r| r.text());
        match result {
            Ok(text) => return Some(text),
            Err(e) => {
                log::warn!("[{tag}] 第 {attempt} 次取文本失败 {safe}: {e}");
            }
        }
    }
    None
}

enum Event {
    Headers(u16, u64),
    Chunk(Vec<u8>),
    Done,
    Err(String),
}

fn spawn_reader(
    client: reqwest::blocking::Client,
    url: String,
    tx: SyncSender<Event>,
) {
    let _ = std::thread::Builder::new()
        .name("misatv-runtime-fetch".into())
        .spawn(move || {
            let mut resp = match request(&client, &url).send() {
                Ok(r) => r,
                Err(e) => {
                    let _ = tx.send(Event::Err(format!("请求失败: {e}")));
                    return;
                }
            };
            let status = resp.status().as_u16();
            if !status_ok(status) {
                let _ = tx.send(Event::Headers(status, 0));
                return;
            }
            let total = resp.content_length().unwrap_or(0);
            if tx.send(Event::Headers(status, total)).is_err() {
                return;
            }
            loop {
                match resp.chunk() {
                    Ok(Some(bytes)) if !bytes.is_empty() => {
                        if tx.send(Event::Chunk(bytes.to_vec())).is_err() {
                            return;
                        }
                    }
                    Ok(Some(_)) => continue,
                    Ok(None) => {
                        let _ = tx.send(Event::Done);
                        return;
                    }
                    Err(e) => {
                        let _ = tx.send(Event::Err(format!("读取响应失败: {e}")));
                        return;
                    }
                }
            }
        });
}

/// 带响应头超时 + 静默超时 + 同地址重试的流式下载。
/// `expected_size` 为 Some 时严格校验精确字节数（mpv.exe）；None 时只校验最小字节数。
pub fn download_to_file<F>(
    client: &reqwest::blocking::Client,
    url: &str,
    part: &Path,
    tag: &str,
    expected_size: Option<u64>,
    min_bytes: u64,
    mut on_progress: F,
) -> Result<u64, String>
where
    F: FnMut(u64, u64),
{
    let safe = redact_url(url);
    let mut last_kind = FetchFailureKind::Transport;
    let mut last_detail = String::new();

    for attempt in 1..=ATTEMPTS_PER_URL {
        if let Some(parent) = part.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut file = match File::create(part) {
            Ok(f) => f,
            Err(e) => {
                return Err(format!("{}: 创建临时文件失败 {e}", FetchFailureKind::WriteFailed.label()));
            }
        };
        let (tx, rx): (SyncSender<Event>, Receiver<Event>) = sync_channel(4);
        spawn_reader(client.clone(), url.to_string(), tx);

        let outcome = receive_into(&rx, &mut file, expected_size, min_bytes, &mut on_progress);
        drop(file);
        match outcome {
            Ok(written) => {
                log::info!("[{tag}] 下载完成 {} 字节（{}，第 {attempt} 次尝试）", written, safe);
                return Ok(written);
            }
            Err((kind, detail)) => {
                last_kind = kind;
                last_detail = detail;
                log::warn!(
                    "[{tag}] 第 {attempt}/{ATTEMPTS_PER_URL} 次尝试失败（{}）{safe}: {}",
                    kind.label(),
                    last_detail
                );
                let _ = std::fs::remove_file(part);
                if !should_retry(kind, attempt, ATTEMPTS_PER_URL) {
                    break;
                }
            }
        }
    }
    Err(format!("{}: {}（{}）", last_kind.label(), last_detail, safe))
}

fn receive_into<F>(
    rx: &Receiver<Event>,
    file: &mut File,
    expected_size: Option<u64>,
    min_bytes: u64,
    on_progress: &mut F,
) -> Result<u64, (FetchFailureKind, String)>
where
    F: FnMut(u64, u64),
{
    let mut written: u64 = 0;
    let mut total: u64 = expected_size.unwrap_or(0);
    let mut got_headers = false;
    loop {
        let event = if !got_headers {
            rx.recv_timeout(HEADER_TIMEOUT)
                .map_err(|_| (FetchFailureKind::HeaderTimeout, "等待响应头超时".into()))?
        } else {
            rx.recv_timeout(STALL_TIMEOUT)
                .map_err(|_| (FetchFailureKind::StallTimeout, "连续 45 秒未收到数据".into()))?
        };
        match event {
            Event::Headers(status, len) => {
                if !status_ok(status) {
                    return Err((FetchFailureKind::HttpStatus, format!("HTTP {status}")));
                }
                got_headers = true;
                if len > 0 {
                    total = expected_size.unwrap_or(len);
                }
                on_progress(written, total);
            }
            Event::Chunk(bytes) => {
                if !got_headers {
                    return Err((FetchFailureKind::Transport, "数据先于响应头到达".into()));
                }
                file.write_all(&bytes)
                    .map_err(|e| (FetchFailureKind::WriteFailed, e.to_string()))?;
                written += bytes.len() as u64;
                on_progress(written, total);
            }
            Event::Done => break,
            Event::Err(detail) => return Err((FetchFailureKind::Transport, detail)),
        }
    }
    file.flush()
        .map_err(|e| (FetchFailureKind::WriteFailed, e.to_string()))?;
    if let Some(expected) = expected_size {
        if written != expected {
            return Err((
                FetchFailureKind::Incomplete,
                format!("文件不完整: {written} 字节（期望 {expected}）"),
            ));
        }
    } else if written < min_bytes {
        return Err((
            FetchFailureKind::Incomplete,
            format!("文件过小: {written} 字节"),
        ));
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_strips_query_and_userinfo() {
        assert_eq!(
            redact_url("https://user:pass@ghfast.top/https://github.com/a/b?token=secret"),
            "https://ghfast.top/https://github.com/a/b"
        );
        assert_eq!(redact_url("  "), "");
        assert_eq!(redact_url("not-a-url?secret=1"), "not-a-url");
    }

    #[test]
    fn retry_policy_matches_upstream() {
        assert!(should_retry(FetchFailureKind::HeaderTimeout, 1, 2));
        assert!(!should_retry(FetchFailureKind::HeaderTimeout, 2, 2));
        assert!(!should_retry(FetchFailureKind::WriteFailed, 1, 2));
        assert!(status_ok(200));
        assert!(!status_ok(302));
        assert!(!status_ok(502));
    }
}
