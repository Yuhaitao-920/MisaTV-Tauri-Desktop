//! Yaozhi MPV 扩展按需下载与安装（对齐上游 `services/mpv_extension_io.dart`）。
//!
//! 从 `Yaozhil/mpv-Yaozhi` 最新 Release 选取最大的 7z / zip 整合包，
//! 支持 gh-proxy 镜像与直连兜底，使用 7zr.exe 解压到应用数据目录，
//! 成功后原子替换旧目录并回写 `settings.mpvExtInstalled`。
//! 所有出站请求走 `services::proxy::client_builder()`，与上游代理运行时一致。

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use serde_json::Value;
use tauri::{Emitter, Manager};

const RELEASE_API: &str = "https://api.github.com/repos/Yaozhil/mpv-Yaozhi/releases/latest";
const SEVEN_ZR: &str = "https://www.7-zip.org/a/7zr.exe";

#[derive(Clone, Debug, serde::Serialize)]
pub struct MpvExtStatus {
    pub installed: bool,
    pub exe: Option<String>,
    pub tag: String,
    pub root: String,
}

/// 上游 `needsMpvRelay` 1:1 委托：自建片单与本地 JVM/中继取流须保活。
pub fn needs_mpv_relay(url: &str, playlist: bool, relay_port: u16) -> bool {
    super::v371_upstream_sync_ops::needs_mpv_relay(url, playlist, relay_port)
}

/// 上游 `MpvExtension.open` 启动失败文案与 `ProcessJob.adopt` 判定 1:1 委托。
pub fn startup_message(startup: &str) -> Option<String> {
    super::v372_upstream_remaining_ops::mpv_startup_message_delegate(startup)
}

pub fn process_job_adopt(is_windows: bool, pid: i64, is_runtime: bool, needs_relay: bool) -> bool {
    super::v372_upstream_remaining_ops::process_job_adopt_delegate(is_windows, pid, is_runtime, needs_relay)
}

pub fn root_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("mpv-yaozhi");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// 在安装目录里查找可执行主程序（排除 experimental 实验内核）。
pub fn find_executable(root: &Path) -> Option<PathBuf> {
    for rel in [
        "mpv.exe",
        "Yaoplayer.exe",
        "core-builds/current/Yaoplayer.exe",
    ] {
        let p = root.join(rel);
        if p.is_file() {
            return Some(p);
        }
    }
    fn walk(dir: &Path) -> Option<PathBuf> {
        let entries = fs::read_dir(dir).ok()?;
        for entry in entries.flatten() {
            let path = entry.path();
            let ty = entry.file_type().ok()?;
            if ty.is_dir() {
                if let Some(found) = walk(&path) {
                    return Some(found);
                }
            } else if ty.is_file() {
                let name = path.file_name()?.to_string_lossy().to_lowercase();
                if name != "mpv.exe" && name != "yaoplayer.exe" {
                    continue;
                }
                let lower = path.to_string_lossy().to_lowercase().replace('\\', "/");
                if lower.contains("/portable_config/experimental/") {
                    continue;
                }
                return Some(path);
            }
        }
        None
    }
    walk(root)
}

pub fn status(app: &tauri::AppHandle) -> MpvExtStatus {
    let root = root_dir(app).unwrap_or_default();
    let exe = find_executable(&root);
    let mut tag = String::new();
    if let Ok(raw) = fs::read_to_string(root.join("meta.json")) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            tag = v.get("tag").and_then(|x| x.as_str()).unwrap_or("").to_string();
        }
    }
    MpvExtStatus {
        installed: exe.is_some(),
        exe: exe.map(|p| p.to_string_lossy().to_string()),
        tag,
        root: root.to_string_lossy().to_string(),
    }
}

fn emit(app: &tauri::AppHandle, phase: &str, received: u64, total: u64) {
    let _ = app.emit(
        "mpv-ext-progress",
        serde_json::json!({ "phase": phase, "received": received, "total": total }),
    );
}

fn http_client() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())
}

fn mirror_candidates(url: &str) -> Vec<String> {
    vec![
        format!("https://ghfast.top/{url}"),
        format!("https://gh-proxy.com/{url}"),
        url.to_string(),
    ]
}

/// 从 Release JSON 中挑最大的 7z / zip 资产（对齐上游 `_pickAsset`）。
pub fn pick_asset(release: &Value) -> Option<(String, String, u64)> {
    let assets = release.get("assets")?.as_array()?;
    let mut best: Option<(String, String, u64)> = None;
    for a in assets {
        let name = a.get("name")?.as_str()?.to_string();
        let lower = name.to_lowercase();
        if !(lower.ends_with(".7z") || lower.ends_with(".zip")) {
            continue;
        }
        let url = a.get("browser_download_url")?.as_str()?.to_string();
        let size = a.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        if best.as_ref().map(|(_, _, s)| size >= *s).unwrap_or(true) {
            best = Some((name, url, size));
        }
    }
    best
}

async fn download_to(client: &reqwest::Client, url: &str, dest: &Path, app: &tauri::AppHandle) -> Result<u64, String> {
    let mut last_err = String::new();
    for mirror in mirror_candidates(url) {
        emit(app, "download", 0, 0);
        match client.get(&mirror).send().await {
            Ok(mut resp) => {
                if !resp.status().is_success() {
                    last_err = format!("HTTP {}", resp.status());
                    continue;
                }
                let total = resp.content_length().unwrap_or(0);
                let mut file = match fs::File::create(dest) {
                    Ok(f) => f,
                    Err(e) => {
                        last_err = e.to_string();
                        continue;
                    }
                };
                let mut received = 0u64;
                let mut ok = true;
                loop {
                    match resp.chunk().await {
                        Ok(Some(chunk)) => {
                            if let Err(e) = file.write_all(&chunk) {
                                last_err = e.to_string();
                                ok = false;
                                break;
                            }
                            received += chunk.len() as u64;
                            if received % (4 * 1024 * 1024) < (256 * 1024) {
                                emit(app, "download", received, total);
                            }
                        }
                        Ok(None) => break,
                        Err(e) => {
                            last_err = e.to_string();
                            ok = false;
                            break;
                        }
                    }
                }
                drop(file);
                if ok && (total == 0 || received == total) {
                    emit(app, "download", received, total.max(received));
                    return Ok(received);
                }
                let _ = fs::remove_file(dest);
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(format!("下载失败（所有线路）：{last_err}"))
}

async fn ensure_7zr(client: &reqwest::Client, root: &Path) -> Result<PathBuf, String> {
    // 优先系统 7z / 7zr，其次使用随扩展目录保存的 7zr.exe。
    for exe in ["7zr.exe", "7z.exe", "7z"] {
        if let Ok(out) = Command::new(exe).arg("-version").output() {
            if out.status.success() {
                return Ok(PathBuf::from(exe));
            }
        }
    }
    let tools = root.join("tools");
    fs::create_dir_all(&tools).map_err(|e| e.to_string())?;
    let target = tools.join("7zr.exe");
    if target.is_file() && fs::metadata(&target).map(|m| m.len() > 100_000).unwrap_or(false) {
        return Ok(target);
    }
    let mut resp = client.get(SEVEN_ZR).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("下载 7zr.exe 失败：HTTP {}", resp.status()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    fs::write(&target, &bytes).map_err(|e| e.to_string())?;
    Ok(target)
}

fn extract(archive: &Path, dest: &Path, tool: &Path) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    let out = Command::new(tool)
        .arg("x")
        .arg("-y")
        .arg(format!("-o{}", dest.display()))
        .arg(archive)
        .output()
        .map_err(|e| format!("启动解压工具失败: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "解压失败: {}",
            String::from_utf8_lossy(&out.stdout).trim().chars().take(300).collect::<String>()
        ));
    }
    Ok(())
}

/// 下载并安装最新 Yaozhi MPV 扩展。 staging → app 原子替换，失败不破坏已装版本。
pub async fn install(app: &tauri::AppHandle) -> Result<MpvExtStatus, String> {
    let root = root_dir(app)?;
    let client = http_client()?;
    emit(app, "release", 0, 0);
    let mut release: Option<Value> = None;
    for mirror in mirror_candidates(RELEASE_API) {
        if let Ok(resp) = client.get(&mirror).send().await {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<Value>().await {
                    release = Some(v);
                    break;
                }
            }
        }
    }
    let release = release.ok_or_else(|| "获取 mpv-Yaozhi 版本信息失败".to_string())?;
    let (name, asset_url, expected_size) =
        pick_asset(&release).ok_or_else(|| "未找到可下载的整合包".to_string())?;
    let tag = release
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let staging = root.join("staging");
    let backup = root.join("backup");
    let _ = fs::remove_dir_all(&staging);
    let _ = fs::remove_dir_all(&backup);
    let stage_dl = staging.join("download");
    let stage_app = staging.join("app");
    fs::create_dir_all(&stage_dl).map_err(|e| e.to_string())?;
    fs::create_dir_all(&stage_app).map_err(|e| e.to_string())?;
    let archive = stage_dl.join(&name);

    let downloaded = download_to(&client, &asset_url, &archive, app).await?;
    if expected_size > 0 && downloaded != expected_size {
        let _ = fs::remove_dir_all(&staging);
        return Err(format!("整合包大小不符：{downloaded} / {expected_size}"));
    }
    emit(app, "extract", downloaded, downloaded);
    let tool = ensure_7zr(&client, &root).await?;
    if let Err(e) = extract(&archive, &stage_app, &tool) {
        let _ = fs::remove_dir_all(&staging);
        return Err(e);
    }
    let exe = find_executable(&stage_app)
        .ok_or_else(|| "解压完成但未找到 mpv.exe / Yaoplayer.exe".to_string())?;
    let meta = serde_json::json!({ "tag": tag, "exe": exe.file_name().unwrap_or_default().to_string_lossy(), "asset": name });
    fs::write(stage_app.join("meta.json"), serde_json::to_vec_pretty(&meta).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;

    let current = root.join("app");
    if current.exists() {
        fs::rename(&current, &backup).map_err(|e| e.to_string())?;
    }
    if let Err(e) = fs::rename(&stage_app, &current) {
        if backup.exists() {
            let _ = fs::rename(&backup, &current);
        }
        let _ = fs::remove_dir_all(&staging);
        return Err(e.to_string());
    }
    let _ = fs::remove_dir_all(&backup);
    let _ = fs::remove_dir_all(&staging);
    emit(app, "done", downloaded, downloaded);
    Ok(status(app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_largest_archive() {
        let release = serde_json::json!({
            "assets": [
                { "name": "Yaoplayer-1.1.7-2.exe", "size": 459588602, "browser_download_url": "https://x/exe" },
                { "name": "Yaoplayer-1.1.7-2.7z", "size": 348256276, "browser_download_url": "https://x/7z" },
                { "name": "readme.txt", "size": 999999999, "browser_download_url": "https://x/txt" }
            ]
        });
        let (name, url, size) = pick_asset(&release).unwrap();
        assert_eq!(name, "Yaoplayer-1.1.7-2.7z");
        assert_eq!(url, "https://x/7z");
        assert_eq!(size, 348256276);
        assert!(pick_asset(&serde_json::json!({"assets": []})).is_none());
    }

    #[test]
    fn mirrors_order() {
        let m = mirror_candidates("https://github.com/a/b");
        assert_eq!(m.len(), 3);
        assert_eq!(m[0], "https://ghfast.top/https://github.com/a/b");
        assert_eq!(m[2], "https://github.com/a/b");
    }
}
