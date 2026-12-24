//! 更新包下载完成后的「打开文件夹 / 显示安装包」操作。
//! 对齐上游 `lib/services/update/update_download_io.dart`：
//! - 桌面端主操作标签为「打开文件夹」，通过系统文件管理器定位安装包；
//! - Windows 使用 `explorer /select,<path>`，不经过 shell、不拼接命令字符串；
//! - 只接受真实存在的常规文件，拒绝目录、链接与空路径；
//! - 不自动执行安装包，不修改系统设置。

use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{json, Value};

pub const DESKTOP_LABEL: &str = "打开文件夹";

pub fn valid_package_file(path: &str) -> Result<String, String> {
    let raw = path.trim();
    if raw.is_empty() {
        return Err("缺少更新包路径".into());
    }
    let p = Path::new(raw);
    if !p.is_absolute() {
        return Err("更新包路径必须是绝对路径".into());
    }
    let meta = std::fs::symlink_metadata(p).map_err(|e| format!("更新包不存在或无法访问: {e}"))?;
    if meta.file_type().is_symlink() {
        return Err("更新包是符号链接，拒绝打开".into());
    }
    if !meta.is_file() {
        return Err("更新包不是常规文件".into());
    }
    Ok(p.to_string_lossy().into_owned())
}

pub fn reveal_download(path: &str) -> Result<(), String> {
    let safe = valid_package_file(path)?;
    #[cfg(target_os = "windows")]
    {
        let arg = format!("/select,{safe}");
        let child = Command::new("explorer")
            .arg(arg)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("打开下载目录失败: {e}"))?;
        let _ = super::process_job::adopt(child.id());
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let child = Command::new("open")
            .arg("-R")
            .arg(&safe)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("打开下载目录失败: {e}"))?;
        let _ = child.id();
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let parent = Path::new(&safe).parent().ok_or_else(|| "无法确定下载目录".to_string())?;
        let child = Command::new("xdg-open")
            .arg(parent)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("打开下载目录失败: {e}"))?;
        let _ = child.id();
        Ok(())
    }
}

pub fn open_downloaded(path: &str, after_permission: bool) -> Value {
    let _ = after_permission;
    match reveal_download(path) {
        Ok(()) => json!({
            "ok": true,
            "label": DESKTOP_LABEL,
            "action": "reveal",
            "path": path.trim(),
            "message": "",
        }),
        Err(e) => json!({
            "ok": false,
            "label": DESKTOP_LABEL,
            "action": "reveal",
            "path": path.trim(),
            "message": e,
        }),
    }
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    let path = q.get("path").and_then(Value::as_str).unwrap_or("");
    let after_permission = q.get("afterPermission").and_then(Value::as_bool).unwrap_or(false);
    match action {
        "openDownloaded" => open_downloaded(path, after_permission),
        "revealDownload" => match reveal_download(path) {
            Ok(()) => json!({ "ok": true, "path": path.trim(), "message": "" }),
            Err(e) => json!({ "ok": false, "path": path.trim(), "message": e }),
        },
        "openDownloadedLabel" => json!({ "label": DESKTOP_LABEL }),
        _ => json!({ "error": "unknown update_reveal action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_relative_paths() {
        assert!(valid_package_file("").is_err());
        assert!(valid_package_file("update.msi").is_err());
        assert_eq!(DESKTOP_LABEL, "打开文件夹");
    }

    #[test]
    fn handle_unknown_action() {
        assert!(handle(&json!({"action": "nope"})).get("error").is_some());
    }
}
