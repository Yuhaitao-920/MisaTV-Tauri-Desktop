//! 桌面端 mpv.exe 按需下载。
//!
//! 安装包不再内置 123MB 的 mpv.exe（它几乎不可压缩，是包体最大的单一来源）。
//! 首次点播放时从 GitHub Release 下载到可写数据目录，带多镜像回退与进度事件。
//! 下载用 .part 临时文件 + 原子改名，失败不破坏已有文件。

#![cfg(desktop)]

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Runtime};

#[path = "../../../src/services/download_mirrors.rs"]
mod download_mirrors;
#[path = "../../../src/services/runtime_fetch.rs"]
mod runtime_fetch;

/// 精确字节数，与 CI 下载步骤校验一致（mpv v0.42.0）。
const MPV_SIZE: u64 = 123_703_808;
const RELEASE_TAG: &str = "runtime-v1";
const FILE_NAME: &str = "mpv.exe";

/// 串行化下载，避免首页多个播放请求同时触发多路下载。
static DOWNLOAD_LOCK: Mutex<()> = Mutex::new(());

fn asset_url() -> String {
    format!(
        "https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/download/{RELEASE_TAG}/{FILE_NAME}"
    )
}

/// 镜像优先、直连兜底（与 CI stage 脚本同一组镜像）。
fn mirror_urls() -> Vec<String> {
    let direct = asset_url();
    vec![
        format!("https://ghfast.top/{direct}"),
        format!("https://gh-proxy.com/{direct}"),
        direct,
    ]
}

fn emit<R: Runtime>(app: &AppHandle<R>, phase: &str, percent: u32, message: &str) {
    let _ = app.emit(
        "runtime://download",
        serde_json::json!({
            "component": "mpv",
            "phase": phase,
            "percent": percent,
            "message": message,
        }),
    );
}

/// 确保 mpv.exe 就绪；返回可执行文件路径。
pub fn ensure_mpv<R: Runtime>(app: &AppHandle<R>, dir: &Path) -> Result<PathBuf, String> {
    let target = dir.join(FILE_NAME);
    if let Ok(meta) = std::fs::metadata(&target) {
        if meta.len() == MPV_SIZE {
            return Ok(target);
        }
    }

    let _guard = DOWNLOAD_LOCK.lock().map_err(|_| "下载锁被占用".to_string())?;
    // 拿锁后再查一次，避免等待期间已被其它线程下载完成。
    if let Ok(meta) = std::fs::metadata(&target) {
        if meta.len() == MPV_SIZE {
            return Ok(target);
        }
    }

    let _ = std::fs::create_dir_all(dir);
    emit(app, "start", 0, "正在下载播放器组件（约 118 MB）…");

    let mut last_err = String::new();
    let part = PathBuf::from(format!("{}.part", target.display()));
    for url in download_mirrors::rank_with_fallback(mirror_urls()) {
        match download(&url, &part, app) {
            Ok(()) => {
                if target.exists() {
                    let _ = std::fs::remove_file(&target);
                }
                std::fs::rename(&part, &target)
                    .map_err(|e| format!("mpv.exe 落盘失败: {e}"))?;
                emit(app, "done", 100, "播放器组件已就绪");
                return Ok(target);
            }
            Err(e) => {
                last_err = e;
                let _ = std::fs::remove_file(&part);
            }
        }
    }

    emit(app, "error", 0, "播放器组件下载失败");
    Err(format!("mpv.exe 下载失败（已尝试全部镜像）: {last_err}"))
}

fn download<R: Runtime>(url: &str, part: &Path, app: &AppHandle<R>) -> Result<(), String> {
    // 对齐上游 core/net/runtime_fetch.dart：响应头/静默超时 + 同地址重试 + 日志。
    let client = runtime_fetch::new_client()?;
    let mut last_pct: u32 = 0;
    runtime_fetch::download_to_file(
        &client,
        url,
        part,
        "MpvFetch",
        Some(MPV_SIZE),
        MPV_SIZE,
        |written, total| {
            let total = total.max(1);
            let pct = ((written * 100) / total).min(100) as u32;
            if pct >= last_pct + 5 {
                last_pct = pct;
                emit(
                    app,
                    "progress",
                    pct,
                    &format!(
                        "已下载 {} / {} MB",
                        written / 1_048_576,
                        total / 1_048_576
                    ),
                );
            }
        },
    )
    .map(|_| ())
}
