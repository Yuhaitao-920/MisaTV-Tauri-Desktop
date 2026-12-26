//! 视频下载服务（对齐上游 video_download_manager.dart + video_download_io.dart）。
//!
//! - 直连：临时文件 `<id>.part` + HTTP Range 断点续传，校验 ETag/Last-Modified，
//!   网络抖动自动重试最多 3 次，按 `cacheLimitMb` 做存储守卫并淘汰最旧完成文件；
//! - HLS 点播：交给 `hls_download`（主清单选码率、直播拒绝、清单指纹分片续传、
//!   AES-128 解密、SHA256 校验）；
//! - 任务状态：queued / downloading / paused / cancelled / completed / failed；
//! - 失败码：network / http / diskFull / unsupportedLive / unsupportedFormat /
//!   incomplete / verificationFailed / other（对齐上游 DownloadFailureCode.wire）。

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

use crate::state::StateStore;

use super::hls_download;

/// 任务控制标志：0=运行，1=暂停，2=取消。前端 pause/cancel 时写入，后台任务每个分片检查。
static TASKS: OnceLock<Mutex<HashMap<String, Arc<AtomicU8>>>> = OnceLock::new();
fn tasks() -> &'static Mutex<HashMap<String, Arc<AtomicU8>>> {
    TASKS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 复用的 HTTP 客户端，避免每个任务重复建连接池。
static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
pub(crate) fn client() -> &'static reqwest::Client {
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
    #[serde(default)]
    pub stage: String,
    #[serde(default)]
    pub sha256: String,
    /// 上游 `VideoDownloadProgress.hlsFingerprint`：源站清单变化时用于安全丢弃旧 .part。
    #[serde(default)]
    pub hls_fingerprint: String,
}

pub(crate) fn report(
    app: &AppHandle,
    id: &str,
    title: &str,
    status: &str,
    code: &str,
    received: u64,
    total: u64,
    path: &str,
) {
    report_stage_fingerprint(app, id, title, status, code, received, total, path, "", "", "");
}

pub(crate) fn report_stage(
    app: &AppHandle,
    id: &str,
    title: &str,
    status: &str,
    code: &str,
    received: u64,
    total: u64,
    path: &str,
    stage: &str,
    sha256: &str,
) {
    report_stage_fingerprint(app, id, title, status, code, received, total, path, stage, sha256, "");
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn report_stage_fingerprint(
    app: &AppHandle,
    id: &str,
    title: &str,
    status: &str,
    code: &str,
    received: u64,
    total: u64,
    path: &str,
    stage: &str,
    sha256: &str,
    hls_fingerprint: &str,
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
        stage: stage.to_string(),
        sha256: sha256.to_string(),
        hls_fingerprint: hls_fingerprint.to_string(),
    };
    let _ = app.emit("download-progress", payload);
}

/// 应用数据根目录（由 lib.rs setup 注入，供无 AppHandle 的后台服务复用）。
static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub fn configure_data_dir(dir: &std::path::Path) {
    let _ = DATA_DIR.set(dir.to_path_buf());
}

pub fn downloads_dir_str() -> String {
    let base = DATA_DIR
        .get()
        .cloned()
        .or_else(|| std::env::var("APPDATA").ok().map(|p| PathBuf::from(p).join("com.misatv.rust")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("downloads").to_string_lossy().into_owned()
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
pub(crate) fn safe_name(s: &str) -> String {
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
pub(crate) fn ext_from_url(url: &str) -> String {
    let path = url.split('?').next().unwrap_or(url);
    let name = path.rsplit('/').next().unwrap_or("");
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    if matches!(ext.as_str(), "mp4" | "m4v" | "mkv" | "mov" | "webm" | "flv" | "ts" | "avi" | "wmv" | "rmvb") {
        ext
    } else {
        "mp4".to_string()
    }
}

fn url_is_hls(url: &str) -> bool {
    url.split('?')
        .next()
        .unwrap_or(url)
        .to_ascii_lowercase()
        .ends_with(".m3u8")
}

fn cache_limit_mb(app: &AppHandle) -> i64 {
    app.try_state::<StateStore>()
        .map(|s| s.snapshot().settings.cache_limit_mb)
        .unwrap_or(1024)
        .clamp(64, 8192) as i64
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PartMeta {
    etag: String,
    last_modified: String,
    url: String,
    #[serde(default)]
    expected_total: u64,
}

fn meta_path(dir: &PathBuf, key: &str) -> PathBuf {
    dir.join(format!("{key}.part.json"))
}

fn load_meta(dir: &PathBuf, key: &str) -> Option<PartMeta> {
    serde_json::from_str(&fs::read_to_string(meta_path(dir, key)).ok()?).ok()
}

fn save_meta(dir: &PathBuf, key: &str, meta: &PartMeta) {
    if let Ok(text) = serde_json::to_string(meta) {
        let _ = fs::write(meta_path(dir, key), text);
    }
}

fn clear_meta(dir: &PathBuf, key: &str) {
    let _ = fs::remove_file(meta_path(dir, key));
}

/// 存储守卫：按 `cacheLimitMb` 淘汰下载目录里最旧的已完成文件（对齐上游
/// `download_storage_guard.dart`），不碰当前任务的 `.part` 和其他任务文件。
fn enforce_storage_guard(app: &AppHandle, dir: &PathBuf, key: &str, needed: u64) -> Result<(), String> {
    let limit = (cache_limit_mb(app) as u64) * 1024 * 1024;
    let own_part = format!("{key}.part");
    let mut entries: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
    let mut total = 0u64;
    if let Ok(read) = fs::read_dir(dir) {
        for entry in read.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == own_part || name.ends_with(".hls.json") || name.ends_with(".part.json") {
                continue;
            }
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    let size = meta.len();
                    total = total.saturating_add(size);
                    entries.push((entry.path(), size, meta.modified().unwrap_or(std::time::UNIX_EPOCH)));
                }
            }
        }
    }
    if total.saturating_add(needed) <= limit {
        return Ok(());
    }
    entries.sort_by_key(|(_, _, modified)| *modified);
    for (path, size, _) in entries {
        if total.saturating_add(needed) <= limit {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(size);
        }
    }
    if total.saturating_add(needed) > limit {
        return Err("downloads directory exceeded cache limit".to_string());
    }
    Ok(())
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

/// 清理任务标志（HLS 后台任务结束或失败时调用）。
pub fn finish(id: &str) {
    tasks().lock().unwrap().remove(id);
}

/// 启动或续传一个下载任务。id 由前端生成，需稳定（同一任务复用同一 id 才能续传）。
pub async fn start(
    app: AppHandle,
    id: String,
    url: String,
    title: String,
    headers: HashMap<String, String>,
) -> Result<(), String> {
    // 同一 id 已有任务在跑：先按取消处理，避免两个任务写同一个 .part。
    control(&id, 2);
    tokio::time::sleep(Duration::from_millis(60)).await;

    let flag = Arc::new(AtomicU8::new(0));
    tasks().lock().unwrap().insert(id.clone(), flag.clone());

    let dir = downloads_dir(&app)?;
    let key = safe_name(&id);

    // HLS 点播清单：在后台 tokio 任务里跑分片下载，命令立即返回，进度由事件驱动。
    if url_is_hls(&url) {
        let app_bg = app.clone();
        let (id_bg, title_bg, headers_bg, flag_bg) = (id.clone(), title.clone(), headers.clone(), flag.clone());
        tokio::spawn(async move {
            if let Err(e) = hls_download::download_hls(
                app_bg, id_bg, url, title_bg, headers_bg, flag_bg, dir, key,
            ).await {
                let _ = e; // 失败原因已通过 download-progress 事件上报
            }
        });
        return Ok(());
    }

    let part = dir.join(format!("{key}.part"));
    let final_path = dir.join(format!("{key}.{}", ext_from_url(&url)));
    let part_str = part.to_string_lossy().into_owned();
    let final_str = final_path.to_string_lossy().into_owned();

    // 断点续传：已有 .part 就带 Range 从断点继续；服务端验证器变了则安全重下。
    let mut existing = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if existing > 0 {
        if let Some(meta) = load_meta(&dir, &key) {
            if meta.url != url {
                existing = 0;
                let _ = fs::remove_file(&part);
                clear_meta(&dir, &key);
            }
        } else {
            // 旧版无 meta 的 .part 无法证明同源，安全重下。
            existing = 0;
            let _ = fs::remove_file(&part);
        }
    }

    let mut last_err = String::new();
    for attempt in 0..=3u32 {
        if flag.load(Ordering::Relaxed) != 0 {
            finish(&id);
            return Ok(());
        }
        let mut req = client().get(&url);
        for (k, v) in &headers {
            req = req.header(k.as_str(), v.as_str());
        }
        let range_requested = existing > 0;
        if range_requested {
            req = req.header("Range", format!("bytes={existing}-"));
            if let Some(meta) = load_meta(&dir, &key) {
                let validator = if !meta.etag.is_empty() {
                    meta.etag.clone()
                } else {
                    meta.last_modified.clone()
                };
                if !validator.is_empty() {
                    req = req.header("If-Range", validator);
                }
            }
        }
        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => {
                last_err = e.to_string();
                if attempt < 3 {
                    tokio::time::sleep(Duration::from_millis(400 * (attempt as u64 + 1))).await;
                    existing = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                    continue;
                }
                report(&app, &id, &title, "failed", "network", existing, 0, &part_str);
                finish(&id);
                return Err(last_err);
            }
        };
        let status = resp.status().as_u16();
        let etag = resp.headers().get("etag").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let last_modified = resp.headers().get("last-modified").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let content_range = resp.headers().get("content-range").and_then(|v| v.to_str().ok()).map(str::to_string);
        let (stored_total, stored_etag, stored_last_modified) = load_meta(&dir, &key)
            .map(|m| (m.expected_total, m.etag, m.last_modified))
            .unwrap_or((0, String::new(), String::new()));
        // 对齐上游 download_resume.dart：206 严格核对起点/区间/总长/版本；
        // 忽略 Range 的 200 重写而非拼接；416 仅在本地长度等于总长时完成。
        let decision = super::download_resume::decide_download_response(
            status,
            content_range.as_deref(),
            resp.content_length().map(|v| v as i64).unwrap_or(-1),
            existing,
            stored_total,
            &stored_etag,
            &stored_last_modified,
            &etag,
            &last_modified,
            range_requested,
        );
        match decision.action {
            super::download_resume::ResumeAction::RestartFresh => {
                existing = 0;
                let _ = fs::remove_file(&part);
                clear_meta(&dir, &key);
                if attempt < 3 {
                    continue;
                }
                let code = decision.failure_code.as_str().to_string();
                report(&app, &id, &title, "failed", &code, 0, 0, &part_str);
                finish(&id);
                return Err(format!("download restart failed: {}", decision.reason));
            }
            super::download_resume::ResumeAction::Fail => {
                let code = decision.failure_code.as_str().to_string();
                report(&app, &id, &title, "failed", &code, existing, 0, &part_str);
                finish(&id);
                return Err(format!("HTTP {status}"));
            }
            super::download_resume::ResumeAction::CompleteAlready
            | super::download_resume::ResumeAction::Append
            | super::download_resume::ResumeAction::WriteFromZero => {}
        }
        let total = decision.expected_total;
        let received_start = decision.append_from;
        if decision.action == super::download_resume::ResumeAction::WriteFromZero && existing > 0 {
            let _ = fs::remove_file(&part);
            existing = 0;
        }
        if decision.action == super::download_resume::ResumeAction::CompleteAlready {
            let final_check = super::download_resume::check_final_length(existing, existing, total);
            if !final_check.ok {
                let code = final_check.failure_code.as_str().to_string();
                report(&app, &id, &title, "failed", &code, existing, total, &part_str);
                finish(&id);
                return Err(format!("download incomplete: {}", code));
            }
            if final_path.exists() {
                let _ = fs::remove_file(&final_path);
            }
            if let Err(e) = fs::rename(&part, &final_path) {
                report(&app, &id, &title, "failed", "other", existing, total, &part_str);
                finish(&id);
                return Err(e.to_string());
            }
            clear_meta(&dir, &key);
            report(&app, &id, &title, "completed", "", existing, total, &final_str);
            finish(&id);
            return Ok(());
        }
        if let Err(e) = enforce_storage_guard(&app, &dir, &key, total.saturating_sub(received_start)) {
            report(&app, &id, &title, "failed", "diskFull", received_start, total, &part_str);
            finish(&id);
            return Err(e);
        }
        let mut file = match if decision.action == super::download_resume::ResumeAction::Append && existing > 0 {
            OpenOptions::new().append(true).open(&part)
        } else {
            File::create(&part)
        } {
            Ok(f) => f,
            Err(e) => {
                report(&app, &id, &title, "failed", "diskFull", 0, 0, &part_str);
                finish(&id);
                return Err(e.to_string());
            }
        };
        let meta = PartMeta {
            etag: decision.etag.clone(),
            last_modified: decision.last_modified.clone(),
            url: url.clone(),
            expected_total: total,
        };
        save_meta(&dir, &key, &meta);

        report(&app, &id, &title, "downloading", "", received_start, total, &part_str);
        let mut received = received_start;
        let mut stream = resp.bytes_stream();
        let mut network_error: Option<String> = None;
        while let Some(chunk) = stream.next().await {
            let ctrl = flag.load(Ordering::Relaxed);
            if ctrl != 0 {
                drop(file);
                let (st, code) = if ctrl == 2 { ("cancelled", "cancelled") } else { ("paused", "paused") };
                report(&app, &id, &title, st, code, received, total, &part_str);
                finish(&id);
                return Ok(());
            }
            match chunk {
                Ok(bytes) => {
                    if let Err(e) = file.write_all(&bytes) {
                        drop(file);
                        report(&app, &id, &title, "failed", "diskFull", received, total, &part_str);
                        finish(&id);
                        return Err(e.to_string());
                    }
                    received += bytes.len() as u64;
                    report(&app, &id, &title, "downloading", "", received, total, &part_str);
                }
                Err(e) => {
                    network_error = Some(e.to_string());
                    break;
                }
            }
        }
        let _ = file.flush();
        drop(file);
        if let Some(err) = network_error {
            last_err = err;
            if attempt < 3 {
                tokio::time::sleep(Duration::from_millis(400 * (attempt as u64 + 1))).await;
                existing = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                continue;
            }
            report(&app, &id, &title, "failed", "network", received, total, &part_str);
            finish(&id);
            return Err(last_err);
        }

        // 完成前做最终长度核对：未知长度 / 截短 / 超长都不能误报成功。
        let final_check = super::download_resume::check_final_length(received, total, decision.expected_total);
        if !final_check.ok {
            let code = final_check.failure_code.as_str().to_string();
            report(&app, &id, &title, "failed", &code, received, total, &part_str);
            finish(&id);
            return Err(format!("download incomplete: {code}"));
        }
        // 完成：.part -> 最终文件。目标已存在先删，避免 rename 在 Windows 上失败。
        if final_path.exists() {
            let _ = fs::remove_file(&final_path);
        }
        if let Err(e) = fs::rename(&part, &final_path) {
            report(&app, &id, &title, "failed", "other", received, total, &part_str);
            finish(&id);
            return Err(e.to_string());
        }
        clear_meta(&dir, &key);
        report(&app, &id, &title, "completed", "", received, total, &final_str);
        finish(&id);
        return Ok(());
    }
    finish(&id);
    Err(last_err)
}

/// 删除某任务的 .part、HLS 续传状态与已完成文件，仅限受控下载目录内。
/// 对齐上游 `download_storage_guard.dart`：先做路径快照（链接/联接/目录/越界/占用）
/// 与共享引用守卫，再执行删除，任何失败都保留可重试状态。
pub fn remove(app: &AppHandle, id: String) -> Result<(), String> {
    control(&id, 2);
    let dir = downloads_dir(app)?;
    let key = safe_name(&id);
    let suffixes = ["", ".part", ".part.json", ".hls.json", ".ts", ".mp4", ".m4v", ".mkv", ".mov", ".webm", ".flv", ".avi", ".wmv", ".rmvb"];
    let root = dir.to_string_lossy().into_owned();
    let roots = vec![root];
    let mut candidates: Vec<(PathBuf, super::download_scope::DownloadPathSnapshot)> = Vec::new();
    for suffix in suffixes {
        let p = dir.join(format!("{key}{suffix}"));
        let sym = match fs::symlink_metadata(&p) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_link = sym.file_type().is_symlink();
        let meta = fs::metadata(&p).ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified_ms = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let real_path = if is_link {
            fs::canonicalize(&p)
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_default()
        } else {
            String::new()
        };
        let normalized = super::download_scope::normalize_path(&p.to_string_lossy());
        let snap = super::download_scope::DownloadPathSnapshot {
            normalized_path: normalized.clone(),
            exists: true,
            is_directory: is_dir,
            is_link,
            real_path,
            size,
            modified_ms,
        };
        let record = super::download_scope::DownloadRecordView {
            id: id.clone(),
            title: String::new(),
            file_path: normalized.clone(),
            estimated_bytes: size,
            resource_kind: "offlineCopy".into(),
            ownership: "member".into(),
            member_id: String::new(),
            retained: false,
            scope_kind: String::new(),
            subscription_id: String::new(),
            media_scope_id: String::new(),
        };
        let decision = super::download_scope::evaluate_delete_decision(
            &record,
            &[],
            &roots,
            &std::collections::HashSet::new(),
            &std::collections::HashSet::new(),
            false,
            false,
            Some(&snap),
        );
        if !decision.allowed {
            return Err(if decision.message.is_empty() {
                "该文件不允许删除".into()
            } else {
                decision.message
            });
        }
        // 播放占用守卫（对齐上游 playback/playback_in_use.dart）：
        // 正在播放的下载文件不允许删除，避免 mpv 句柄失效与播放中断。
        if super::playback_in_use::is_in_use(&normalized) {
            return Err("该文件正在播放中，无法删除".into());
        }
        candidates.push((p, snap));
    }
    for (p, _) in candidates {
        let _ = fs::remove_file(p);
    }
    finish(&id);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_name_strips_unsafe_chars() {
        assert_eq!(safe_name("dl-abc_1.2"), "dl-abc_1.2");
        assert_eq!(safe_name("中文/../evil"), "___.._evil");
    }

    #[test]
    fn ext_from_url_recognizes_media_types() {
        assert_eq!(ext_from_url("https://a.com/video.mkv?token=1"), "mkv");
        assert_eq!(ext_from_url("https://a.com/stream?id=1"), "mp4");
        assert_eq!(ext_from_url("https://a.com/seg.ts?x=1"), "ts");
    }

    #[test]
    fn hls_detection_ignores_query() {
        assert!(url_is_hls("https://a.com/index.m3u8?token=xyz"));
        assert!(!url_is_hls("https://a.com/video.mp4?next=.m3u8"));
    }
}
