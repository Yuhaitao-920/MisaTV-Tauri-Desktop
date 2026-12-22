//! 视频下载服务（对齐上游 video_download_manager.dart 的核心契约）。
//!
//! - 临时文件 `<id>.part` + HTTP Range 断点续传：暂停/失败后再次开始可接着下。
//! - 任务状态：queued / downloading / paused / cancelled / completed / failed。
//! - 失败码：network / http / diskFull / other（对齐上游 DownloadFailureCode.wire）。
//! - 进度通过 Tauri 事件 `download-progress` 推送给前端，前端据此写 downloadRecords。
//!
//! 说明：上游用分片并发 + SHA256/ETag 校验 + 存储守卫；桌面端为契约对齐的轻量实现，
//! 单流 Range 续传，文件落在受控的 app_data/downloads 目录，不做 HLS 分片重组。

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use futures::StreamExt;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

/// 任务控制标志：0=运行，1=暂停，2=取消。前端 pause/cancel 时写入，后台任务每个分片检查。
static TASKS: OnceLock<Mutex<HashMap<String, Arc<AtomicU8>>>> = OnceLock::new();
fn tasks() -> &'static Mutex<HashMap<String, Arc<AtomicU8>>> {
    TASKS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 复用的 HTTP 客户端，避免每个任务重复建连接池。
static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
fn client() -> &'static reqwest::Client {
    CLIENT.get_or_init(|| {
        crate::services::proxy::client_builder()
            .timeout(Duration::from_secs(600))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

/// 推送到前端的进度事件（字段 camelCase，对齐 TS DownloadProgressEvent）。
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub id: String,
    pub status: String,
    pub received_bytes: u64,
    pub total_bytes: u64,
    pub progress: f64,
    pub failure_code: String,
    pub path: String,
    pub title: String,
}

fn report(
    app: &AppHandle,
    id: &str,
    title: &str,
    status: &str,
    code: &str,
    received: u64,
    total: u64,
    path: &str,
) {
    let progress = if total > 0 {
        (received as f64 / total as f64).min(1.0)
    } else {
        0.0
    };
    let payload = DownloadProgress {
        id: id.to_string(),
        status: status.to_string(),
        received_bytes: received,
        total_bytes: total,
        progress,
        failure_code: code.to_string(),
        path: path.to_string(),
        title: title.to_string(),
    };
    let _ = app.emit("download-progress", payload);
}

/// 下载根目录：app_data/downloads。始终在受控目录内，杜绝任意路径写入。
pub fn downloads_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("downloads");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// 把 id/title 压成安全文件名片段（下载文件名只用 id，title 仅用于显示）。
fn safe_name(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// 从 URL 推断扩展名，非法/缺失时默认 mp4。
fn ext_from_url(url: &str) -> String {
    let path = url.split('?').next().unwrap_or(url);
    let name = path.rsplit('/').next().unwrap_or("");
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    if (3..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
        ext
    } else {
        "mp4".to_string()
    }
}

/// 设控制标志。返回是否存在该任务。
pub fn control(id: &str, flag: u8) -> bool {
    match tasks().lock().unwrap().get(id) {
        Some(f) => {
            f.store(flag, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

/// 启动或续传一个下载任务。id 由前端生成，需稳定（同一任务复用同一 id 才能续传）。
pub async fn start(
    app: AppHandle,
    id: String,
    url: String,
    title: String,
    headers: HashMap<String, String>,
) -> Result<(), String> {
    // 直播 / HLS 清单不支持离线下载（对齐上游 DownloadFailureCode.unsupportedLive）。
    // 清单是文本索引而非媒体本身，直接下载只会得到一个几 KB 的坏文件。
    if url
        .split('?')
        .next()
        .unwrap_or(&url)
        .to_ascii_lowercase()
        .ends_with(".m3u8")
    {
        report(&app, &id, &title, "failed", "unsupportedLive", 0, 0, "");
        return Err("直播 / HLS 流不支持离线下载".to_string());
    }

    // 同一 id 已有任务在跑：先按取消处理，避免两个任务写同一个 .part。
    control(&id, 2);
    tokio::time::sleep(Duration::from_millis(60)).await;

    let flag = Arc::new(AtomicU8::new(0));
    tasks().lock().unwrap().insert(id.clone(), flag.clone());

    let dir = downloads_dir(&app)?;
    let key = safe_name(&id);
    let part = dir.join(format!("{}.part", key));
    let final_path = dir.join(format!("{}.{}", key, ext_from_url(&url)));
    let part_str = part.to_string_lossy().into_owned();
    let final_str = final_path.to_string_lossy().into_owned();

    // 断点续传：已有 .part 就带 Range 从断点继续。
    let existing = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    let mut req = client().get(&url);
    for (k, v) in &headers {
        req = req.header(k.as_str(), v.as_str());
    }
    if existing > 0 {
        req = req.header("Range", format!("bytes={}-", existing));
    }

    let resp = match req.send().await {
        Ok(r) => r,
        Err(e) => {
            report(
                &app, &id, &title, "failed", "network", existing, 0, &part_str,
            );
            tasks().lock().unwrap().remove(&id);
            return Err(e.to_string());
        }
    };
    let status = resp.status();
    if !status.is_success() && status != reqwest::StatusCode::PARTIAL_CONTENT {
        let code = status.as_u16().to_string();
        report(&app, &id, &title, "failed", "http", existing, 0, &part_str);
        tasks().lock().unwrap().remove(&id);
        return Err(format!("HTTP {}", code));
    }

    let is_partial = status == reqwest::StatusCode::PARTIAL_CONTENT;
    let content_len = resp.content_length().unwrap_or(0);
    let total = if is_partial {
        existing + content_len
    } else {
        content_len
    };
    let received_start = if is_partial { existing } else { 0 };

    let mut file = if is_partial && existing > 0 {
        OpenOptions::new().append(true).open(&part)
    } else {
        File::create(&part)
    }
    .map_err(|e| {
        report(&app, &id, &title, "failed", "diskFull", 0, 0, &part_str);
        tasks().lock().unwrap().remove(&id);
        e.to_string()
    })?;

    report(
        &app,
        &id,
        &title,
        "downloading",
        "",
        received_start,
        total,
        &part_str,
    );

    let mut received = received_start;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let ctrl = flag.load(Ordering::Relaxed);
        if ctrl != 0 {
            drop(file);
            let (st, code) = if ctrl == 2 {
                ("cancelled", "cancelled")
            } else {
                ("paused", "paused")
            };
            report(&app, &id, &title, st, code, received, total, &part_str);
            tasks().lock().unwrap().remove(&id);
            return Ok(());
        }
        match chunk {
            Ok(bytes) => {
                if let Err(e) = file.write_all(&bytes) {
                    drop(file);
                    report(
                        &app, &id, &title, "failed", "diskFull", received, total, &part_str,
                    );
                    tasks().lock().unwrap().remove(&id);
                    return Err(e.to_string());
                }
                received += bytes.len() as u64;
                report(
                    &app,
                    &id,
                    &title,
                    "downloading",
                    "",
                    received,
                    total,
                    &part_str,
                );
            }
            Err(e) => {
                drop(file);
                report(
                    &app, &id, &title, "failed", "network", received, total, &part_str,
                );
                tasks().lock().unwrap().remove(&id);
                return Err(e.to_string());
            }
        }
    }
    drop(file);

    // 完成：.part -> 最终文件。目标已存在先删，避免 rename 在 Windows 上失败。
    if final_path.exists() {
        let _ = fs::remove_file(&final_path);
    }
    if let Err(e) = fs::rename(&part, &final_path) {
        report(
            &app, &id, &title, "failed", "other", received, total, &part_str,
        );
        tasks().lock().unwrap().remove(&id);
        return Err(e.to_string());
    }
    report(
        &app,
        &id,
        &title,
        "completed",
        "",
        received,
        total,
        &final_str,
    );
    tasks().lock().unwrap().remove(&id);
    Ok(())
}

/// 删除某任务的 .part 与已完成文件，仅限受控下载目录内。
pub fn remove(app: &AppHandle, id: String) -> Result<(), String> {
    // 先请求取消，避免写文件中删不掉。
    control(&id, 2);
    let dir = downloads_dir(app)?;
    let key = safe_name(&id);
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == format!("{}.part", key) || name.starts_with(&format!("{}.", key)) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    tasks().lock().unwrap().remove(&id);
    Ok(())
}

/// 本机局域网 IP（供手机协助面板展示）。UdpSocket connect 不会真正发包，只让内核选出口网卡。
pub fn local_ip() -> String {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok();
    if let Some(s) = socket {
        if s.connect("223.5.5.5:80").is_ok() {
            if let Ok(addr) = s.local_addr() {
                if !addr.ip().is_unspecified() {
                    return addr.ip().to_string();
                }
            }
        }
    }
    "127.0.0.1".to_string()
}
