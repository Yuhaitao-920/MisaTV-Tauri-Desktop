//! 应用内更新包下载（对齐上游 `services/update/update_download_io.dart` +
//! `core/net/github_proxy.dart`）。
//!
//! 支持 `.part` 断点续传、Content-Range 严格校验、expectedSize 与 SHA-256 校验、
//! gh-proxy 加速与直连兜底，以及最终原子改名。取消/校验失败不会破坏已有下载块。

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use reqwest::header::{CONTENT_RANGE, RANGE};
use sha2::{Digest, Sha256};

const MAX_UPDATE_BYTES: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Debug, Default)]
pub struct UpdateDownloadRequest {
    pub url: String,
    pub file_name: String,
    pub expected_size: Option<u64>,
    pub sha256: Option<String>,
}

#[derive(Clone, Debug)]
pub struct UpdateDownloadOutcome {
    pub path: PathBuf,
    pub resumed: bool,
    pub bytes_written: u64,
    pub total_size: u64,
    pub sha256: String,
    pub used_url: String,
}

/// 对齐上游 `ghProxyUrl`：仅对 GitHub 域名加 `https://gh-proxy.com/` 前缀。
pub fn gh_proxy_url(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return String::new();
    }
    let host = text
        .split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("")
        .split('@')
        .last()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    const GITHUB_HOSTS: &[&str] = &[
        "github.com",
        "www.github.com",
        "api.github.com",
        "raw.githubusercontent.com",
        "objects.githubusercontent.com",
        "avatars.githubusercontent.com",
    ];
    if !GITHUB_HOSTS.contains(&host.as_str()) || text.starts_with("https://gh-proxy.com/") {
        return text.to_string();
    }
    format!("https://gh-proxy.com/{text}")
}

/// 对齐上游 `ghProxyCandidates`：gh-proxy 优先、直连兜底。
pub fn gh_proxy_candidates(raw: &str) -> Vec<String> {
    let text = raw.trim();
    if text.is_empty() {
        return Vec::new();
    }
    let proxied = gh_proxy_url(text);
    if proxied == text {
        vec![text.to_string()]
    } else {
        vec![proxied, text.to_string()]
    }
}

/// 文件名白名单与 HTTPS 约束（对齐上游 `_safeName`）。
pub fn validate_update_target(url: &str, file_name: &str) -> Result<String, String> {
    if !url.trim().starts_with("https://") {
        return Err("只允许从 HTTPS 下载更新包".to_string());
    }
    let safe: String = file_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if !safe.to_ascii_lowercase().ends_with(".msi") {
        return Err("更新包文件名必须是 .msi".to_string());
    }
    Ok(safe)
}

/// 纯规则：206 响应的 Content-Range 必须严格从断点开始。
pub fn verify_partial_range(content_range: &str, expected_offset: u64) -> bool {
    let Some(rest) = content_range.trim().strip_prefix("bytes ") else {
        return false;
    };
    let Some(range) = rest.split('/').next() else {
        return false;
    };
    let Some(start) = range.split('-').next() else {
        return false;
    };
    start.trim().parse::<u64>().ok() == Some(expected_offset)
}

pub fn parse_hex_sha256(raw: &str) -> Option<[u8; 32]> {
    let s = raw.trim();
    if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, chunk) in s.as_bytes().chunks_exact(2).enumerate() {
        let hi = (chunk[0] as char).to_digit(16)? as u8;
        let lo = (chunk[1] as char).to_digit(16)? as u8;
        out[i] = (hi << 4) | lo;
    }
    Some(out)
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex_encode(&hasher.finalize()))
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// 对齐上游 `UpdateDownloader._validFile`：大小与 SHA-256 均通过才复用已落盘文件。
pub fn valid_existing_file(
    path: &Path,
    expected_size: Option<u64>,
    sha256_hex: Option<&str>,
) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let size = meta.len();
    if size == 0 || expected_size.is_some_and(|expected| expected > 0 && size != expected) {
        return false;
    }
    let Some(expected) = sha256_hex.map(str::trim).filter(|s| !s.is_empty()) else {
        return true;
    };
    let Some(expected_bytes) = parse_hex_sha256(expected) else {
        return false;
    };
    sha256_file(path)
        .ok()
        .and_then(|actual| parse_hex_sha256(&actual))
        == Some(expected_bytes)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TransferRangeDecision {
    Append,
    CompleteFrom416,
    Restart,
    Fail(&'static str),
}

/// 对齐上游 `_transfer`：416 视为断点已完整，206 必须严格从 `bytes $existing-` 开始。
pub fn transfer_range_decision(
    status: u16,
    content_range: &str,
    existing: u64,
) -> TransferRangeDecision {
    if status == 416 && existing > 0 {
        return TransferRangeDecision::CompleteFrom416;
    }
    if status == 206 {
        return if verify_partial_range(content_range, existing) {
            if existing > 0 {
                TransferRangeDecision::Append
            } else {
                TransferRangeDecision::Restart
            }
        } else if existing > 0 {
            TransferRangeDecision::Restart
        } else {
            TransferRangeDecision::Fail("更新包分段起点错误")
        };
    }
    if status == 200 {
        return TransferRangeDecision::Restart;
    }
    TransferRangeDecision::Fail("下载失败 HTTP")
}

/// 对齐上游 `downloadTo`：同线路坏断点清掉重试一次，逐镜像切换，最终原子改名。
pub async fn download_to(
    req: &UpdateDownloadRequest,
    dir: &Path,
    urls: &[String],
    reuse_verified_target: bool,
) -> Result<UpdateDownloadOutcome, String> {
    let safe = validate_update_target(&req.url, &req.file_name)?;
    let expected_hash = match req.sha256.as_deref().map(str::trim) {
        Some(s) if !s.is_empty() => Some(parse_hex_sha256(s).ok_or("SHA-256 格式不合法")?),
        _ => None,
    };
    if let Some(size) = req.expected_size {
        if size > MAX_UPDATE_BYTES {
            return Err("更新包超过 1GB 上限".to_string());
        }
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let target = dir.join(&safe);
    let part = dir.join(format!("{safe}.part"));
    if reuse_verified_target && valid_existing_file(&target, req.expected_size, req.sha256.as_deref()) {
        let total_size = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
        let sha256 = sha256_file(&target)?;
        return Ok(UpdateDownloadOutcome {
            path: target,
            resumed: false,
            bytes_written: total_size,
            total_size,
            sha256,
            used_url: urls.first().cloned().unwrap_or_default(),
        });
    }
    let mut existing = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if existing > MAX_UPDATE_BYTES
        || req.expected_size.is_some_and(|expected| expected > 0 && existing >= expected)
    {
        let _ = std::fs::remove_file(&part);
        existing = 0;
    }
    let mut resumed = false;
    let mut bytes_written = 0u64;
    let mut used_url = String::new();
    let mut last_error = "没有可用下载地址".to_string();
    let candidates = if urls.is_empty() {
        gh_proxy_candidates(&req.url)
    } else {
        urls.to_vec()
    };

    for candidate in candidates {
        for attempt in 0..2 {
            if attempt == 1 {
                // 部分镜像拒绝 Range 或返回错误的分段：清掉坏断点，同线路从头重试一次。
                let _ = std::fs::remove_file(&part);
                existing = 0;
            }
            let client = match super::proxy::client_builder().build() {
                Ok(c) => c,
                Err(e) => {
                    last_error = e.to_string();
                    break;
                }
            };
            let mut builder = client.get(&candidate);
            if existing > 0 {
                builder = builder.header(RANGE, format!("bytes={existing}-"));
            }
            let mut resp = match builder.send().await {
                Ok(r) => r,
                Err(e) => {
                    last_error = e.to_string();
                    continue;
                }
            };
            let status = resp.status().as_u16();
            let cr = resp
                .headers()
                .get(CONTENT_RANGE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            match transfer_range_decision(status, &cr, existing) {
                TransferRangeDecision::CompleteFrom416 => {
                    used_url = candidate.clone();
                    resumed = true;
                    break;
                }
                TransferRangeDecision::Fail(reason) => {
                    last_error = reason.to_string();
                    if attempt == 0 {
                        continue;
                    }
                    break;
                }
                TransferRangeDecision::Restart => {
                    let _ = std::fs::remove_file(&part);
                    existing = 0;
                    resumed = false;
                }
                TransferRangeDecision::Append => {
                    resumed = true;
                }
            }

            let append = resumed && existing > 0;
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(append)
                .truncate(!append)
                .open(&part)
                .map_err(|e| e.to_string())?;
            if append {
                file.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
            }
            let mut total = existing;
            let mut written = 0u64;
            let mut stream = resp.bytes_stream();
            let mut failed = false;
            while let Some(chunk) = futures::StreamExt::next(&mut stream).await {
                let bytes = match chunk {
                    Ok(b) => b,
                    Err(e) => {
                        last_error = e.to_string();
                        failed = true;
                        break;
                    }
                };
                total += bytes.len() as u64;
                written += bytes.len() as u64;
                if total > MAX_UPDATE_BYTES
                    || req.expected_size.is_some_and(|expected| total > expected)
                {
                    let _ = std::fs::remove_file(&part);
                    return Err("更新包大小超过预期，已丢弃损坏的分块".to_string());
                }
                if let Err(e) = file.write_all(&bytes) {
                    last_error = e.to_string();
                    failed = true;
                    break;
                }
            }
            let _ = file.flush();
            drop(file);
            if failed {
                continue;
            }
            if !valid_existing_file(&part, req.expected_size, req.sha256.as_deref()) {
                let _ = std::fs::remove_file(&part);
                last_error = "安装包大小或 SHA-256 校验失败，请重试".to_string();
                existing = 0;
                continue;
            }
            bytes_written = written;
            used_url = candidate.clone();
            break;
        }
        if !used_url.is_empty() {
            break;
        }
    }

    if used_url.is_empty() {
        return Err(format!("更新包下载失败：{last_error}"));
    }
    if !part.is_file() {
        return Err("更新包下载失败：未生成文件".to_string());
    }
    let total_size = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if total_size == 0 {
        return Err("更新包为空".to_string());
    }
    if let Some(expected) = req.expected_size {
        if total_size != expected {
            return Err(format!("更新包大小不符：期望 {expected}，实际 {total_size}"));
        }
    }
    let digest = sha256_file(&part)?;
    if let Some(expected) = expected_hash {
        if parse_hex_sha256(&digest) != Some(expected) {
            let _ = std::fs::remove_file(&part);
            return Err("更新包 SHA-256 校验失败，已删除损坏文件".to_string());
        }
    }
    if target.exists() {
        let _ = std::fs::remove_file(&target);
    }
    std::fs::rename(&part, &target).map_err(|e| e.to_string())?;
    Ok(UpdateDownloadOutcome {
        path: target,
        resumed,
        bytes_written,
        total_size,
        sha256: digest,
        used_url,
    })
}

/// 断点续传下载并校验；调用方负责前端 progress 事件。
pub async fn download(
    req: &UpdateDownloadRequest,
    dir: &Path,
) -> Result<UpdateDownloadOutcome, String> {
    download_to(req, dir, &gh_proxy_candidates(&req.url), false).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_proxy_candidates_follow_upstream() {
        assert_eq!(
            gh_proxy_url("https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/download/v3.10/a.msi"),
            "https://gh-proxy.com/https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/download/v3.10/a.msi"
        );
        assert_eq!(gh_proxy_url("https://example.com/a.msi"), "https://example.com/a.msi");
        assert_eq!(gh_proxy_candidates("https://github.com/a/b").len(), 2);
        assert_eq!(gh_proxy_candidates("https://example.com/a").len(), 1);
    }

    #[test]
    fn range_and_hash_validation() {
        assert!(verify_partial_range("bytes 1024-2047/4096", 1024));
        assert!(!verify_partial_range("bytes 0-1023/4096", 1024));
        assert!(!verify_partial_range("invalid", 0));
        assert!(parse_hex_sha256(&"a".repeat(64)).is_some());
        assert!(parse_hex_sha256("not-hex").is_none());
        assert_eq!(hex_encode(&[0xab, 0x0f]), "ab0f");
        assert_eq!(validate_update_target("https://x/a.msi", "a/../b.msi"), Ok("a_.._b.msi".into()));
        assert!(validate_update_target("http://x/a.msi", "a.msi").is_err());
    }

    #[test]
    fn upstream_8cbbe638_transfer_decisions() {
        assert_eq!(transfer_range_decision(416, "", 120), TransferRangeDecision::CompleteFrom416);
        assert_eq!(transfer_range_decision(206, "bytes 120-999/1000", 120), TransferRangeDecision::Append);
        assert_eq!(transfer_range_decision(206, "bytes 0-999/1000", 0), TransferRangeDecision::Restart);
        assert_eq!(transfer_range_decision(206, "bytes 0-999/1000", 120), TransferRangeDecision::Restart);
        assert_eq!(transfer_range_decision(200, "", 120), TransferRangeDecision::Restart);
        assert_eq!(transfer_range_decision(500, "", 120), TransferRangeDecision::Fail("下载失败 HTTP"));
        assert_eq!(verify_partial_range("bytes 120-", 120), true);
    }
}
