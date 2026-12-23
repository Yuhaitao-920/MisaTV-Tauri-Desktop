//! 桌面端 JVM 蜘蛛运行时按需下载。
//!
//! 安装包不再内置 JRE17 + shim/unidbg/dex2jar/maven（约 205MB，占包体另一大头）。
//! 首次加载加固壳站点时从 GitHub Release 下载 runtime-jvm.zip 到可写数据目录，
//! 带多镜像回退、流式落盘、进度事件与解压。下载用 .part + 原子改名，失败不破坏已有文件。

#![cfg(desktop)]

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::desktop_runtime::Paths;

#[path = "../../../src/services/download_mirrors.rs"]
mod download_mirrors;

const RELEASE_TAG: &str = "runtime-v1";
const ZIP_NAME: &str = "runtime-jvm.zip";

/// 串行化下载 + 解压，避免首页并发请求触发多路下载/解压竞争同一目录。
static DOWNLOAD_LOCK: Mutex<()> = Mutex::new(());

fn asset_url() -> String {
    format!(
        "https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/download/{RELEASE_TAG}/{ZIP_NAME}"
    )
}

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
            "component": "jvm",
            "phase": phase,
            "percent": percent,
            "message": message,
        }),
    );
}

/// 运行时是否已就绪：java.exe + 关键 jar 都在数据目录。
fn is_ready(paths: &Paths) -> bool {
    paths.root.join("jre/bin/java.exe").exists()
        && paths.shims.join("spider-host.jar").exists()
        && paths.native.join("unidbg-api-0.9.9.jar").exists()
        && paths.d2j.join("dex-tools-v2.4.jar").exists()
}

/// 确保 JVM 运行时就绪。
pub fn ensure_jvm<R: Runtime>(app: &AppHandle<R>, paths: &Paths) -> Result<(), String> {
    if is_ready(paths) {
        return Ok(());
    }
    let _guard = DOWNLOAD_LOCK.lock().map_err(|_| "下载锁被占用".to_string())?;
    if is_ready(paths) {
        return Ok(());
    }

    // 兼容旧包：随包 jvm 资源若存在，直接释放，不下载。
    if let Ok(res) = app.path().resource_dir() {
        let bases = [res.join("jvm"), res.join("resources").join("jvm")];
        if let Some(base) = bases.iter().find(|p| p.join("jre/bin/java.exe").exists()) {
            log::info!("[JvmFetch] 检测到随包 jvm 资源，直接释放");
            let _ = crate::desktop_runtime::copy_dir_recursive_pub(base, &paths.root);
            if is_ready(paths) {
                return Ok(());
            }
        }
    }

    let _ = std::fs::create_dir_all(&paths.root);
    emit(app, "start", 0, "正在下载加固壳运行时（约 200 MB）…");

    let part = paths.root.join(format!("{ZIP_NAME}.part"));
    let zip_path = paths.root.join(ZIP_NAME);
    let mut last_err = String::new();
    let mut downloaded = false;
    for url in download_mirrors::rank_with_fallback(mirror_urls()) {
        match download(&url, &part, app) {
            Ok(()) => {
                if zip_path.exists() {
                    let _ = std::fs::remove_file(&zip_path);
                }
                if let Err(e) = std::fs::rename(&part, &zip_path) {
                    last_err = format!("runtime zip 落盘失败: {e}");
                    break;
                }
                downloaded = true;
                break;
            }
            Err(e) => {
                last_err = e;
                let _ = std::fs::remove_file(&part);
            }
        }
    }
    if !downloaded {
        emit(app, "error", 0, "加固壳运行时下载失败");
        return Err(format!("runtime-jvm.zip 下载失败（已尝试全部镜像）: {last_err}"));
    }

    emit(app, "progress", 92, "正在解压运行时组件…");
    match unzip(&zip_path, &paths.root) {
        Ok(()) => {
            let _ = std::fs::remove_file(&zip_path);
            if !is_ready(paths) {
                emit(app, "error", 0, "运行时解压不完整");
                return Err("运行时解压后关键文件缺失".to_string());
            }
            emit(app, "done", 100, "加固壳运行时已就绪");
            Ok(())
        }
        Err(e) => {
            emit(app, "error", 0, "运行时解压失败");
            Err(format!("运行时解压失败: {e}"))
        }
    }
}

fn download<R: Runtime>(url: &str, part: &Path, app: &AppHandle<R>) -> Result<(), String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(1200))
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .map_err(|e| e.to_string())?;

    let mut resp = client
        .get(url)
        .header("User-Agent", "MisaTV/1.0")
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("请求失败: {e}"))?;

    let total = resp.content_length().unwrap_or(1).max(1);
    let mut file = std::fs::File::create(part).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 256 * 1024];
    let mut written: u64 = 0;
    let mut last_pct: u32 = 0;
    loop {
        let n = resp.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        written += n as u64;
        // 下载阶段占 0~90%，留 90~100 给解压。
        let pct = (((written * 90) / total) as u32).min(90);
        if pct >= last_pct + 3 {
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
    }
    drop(file);
    if written < 1024 {
        return Err(format!("文件过小: {written} 字节"));
    }
    Ok(())
}

/// 解压 zip 到 root，跳过已存在且大小一致的文件，防路径穿越。
fn unzip(zip_path: &Path, root: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("打开 zip 失败: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let raw = entry.name().to_string();
        // 归一化并拒绝绝对路径 / 上级目录穿越。
        let rel = Path::new(&raw)
            .components()
            .filter_map(|c| match c {
                std::path::Component::Normal(s) => Some(s.to_os_string()),
                std::path::Component::CurDir => Some(std::ffi::OsString::new()),
                _ => None,
            })
            .collect::<PathBuf>();
        if rel.as_os_str().is_empty() {
            continue;
        }
        let out = root.join(rel);
        if entry.is_dir() {
            let _ = std::fs::create_dir_all(&out);
            continue;
        }
        if let Some(parent) = out.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let need = match std::fs::metadata(&out) {
            Ok(m) => m.len() != entry.size(),
            Err(_) => true,
        };
        if !need {
            continue;
        }
        let mut dst = std::fs::File::create(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut dst).map_err(|e| e.to_string())?;
    }
    Ok(())
}
