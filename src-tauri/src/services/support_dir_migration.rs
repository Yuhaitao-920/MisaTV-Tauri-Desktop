//! 旧版应用数据目录迁移（对齐上游 `services/support_dir_migration_io.dart`）。
//!
//! 改名 MisaTV 后 Windows 应用数据目录（`%APPDATA%\<company>\<product>`）随版本信息改变。
//! 首次启动时把旧的 `com.kniephos\Kniephos` 整体搬到新目录（含订阅、网盘登录态与
//! 已下载运行时），只搬一次：新目录已有内容时不动（回滚旧版或二次启动都安全）。
//! WebView2 会话目录按 exe 文件名生成，一并搬走，免去重新扫码登录。

use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};

const MARKER: &str = ".migrated-from-kniephos";
const PREFS: &str = "shared_preferences.json";

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    pub migrated: bool,
    pub mode: String,
    pub webview_migrated: bool,
    pub reason: String,
}

/// 启动时自动迁移；旧目录不存在时零开销立即返回。
pub fn migrate_on_startup(app_data_dir: &Path) -> MigrationReport {
    let exe = std::env::current_exe().ok();
    migrate_legacy(app_data_dir, exe.as_deref())
}

pub fn migrate_legacy(app_data_dir: &Path, current_exe: Option<&Path>) -> MigrationReport {
    let mut report = MigrationReport {
        mode: "skipped".into(),
        reason: "no-legacy".into(),
        ..Default::default()
    };
    if cfg!(windows) {
        if let Some(app_data) = std::env::var_os("APPDATA") {
            let legacy = PathBuf::from(app_data).join("com.kniephos").join("Kniephos");
            if legacy.is_dir() {
                report = migrate_dir(&legacy, app_data_dir);
            }
        }
    }
    if let Some(exe) = current_exe {
        if let Some(parent) = exe.parent() {
            let legacy_webview = parent.join("kniephos.exe.WebView2");
            let target_webview = PathBuf::from(format!("{}.WebView2", exe.to_string_lossy()));
            if legacy_webview.is_dir() && !target_webview.exists() {
                if fs::rename(&legacy_webview, &target_webview).is_ok() {
                    report.webview_migrated = true;
                }
            }
        }
    }
    report
}

fn migrate_dir(legacy: &Path, target: &Path) -> MigrationReport {
    let mut report = MigrationReport {
        mode: "skipped".into(),
        reason: String::new(),
        ..Default::default()
    };
    let marker = target.join(MARKER);
    let mut ready = false;
    if target.exists() {
        if is_dir_empty(target) {
            let _ = fs::remove_dir(target);
        } else if marker.exists() {
            ready = true;
            let _ = fs::remove_dir_all(legacy);
        }
    }
    if ready {
        report.reason = "already-migrated".into();
        return report;
    }
    if let Some(parent) = target.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match fs::rename(legacy, target) {
        Ok(()) => {
            let _ = fs::write(marker, "renamed");
            report.migrated = true;
            report.mode = "renamed".into();
            report.reason = "ok".into();
        }
        Err(_) => {
            // 目录被占用（旧版残留进程 / 杀毒扫描）或跨盘时退化为逐文件复制；
            // 被打断时目标目录非空但没有标记文件，下次启动还能继续补拷。
            copy_directory(legacy, target);
            let _ = fs::write(marker, "copied");
            let _ = fs::remove_dir_all(legacy);
            report.migrated = true;
            report.mode = "copied".into();
            report.reason = "ok".into();
        }
    }
    report
}

fn is_dir_empty(path: &Path) -> bool {
    fs::read_dir(path)
        .map(|mut it| it.next().is_none())
        .unwrap_or(false)
}

fn copy_directory(from: &Path, to: &Path) {
    if fs::create_dir_all(to).is_err() {
        return;
    }
    // 偏好文件最小、最重要，优先复制，哪怕大目录复制被打断也不丢订阅与登录态。
    let prefs = from.join(PREFS);
    if prefs.is_file() {
        let _ = fs::copy(&prefs, to.join(PREFS));
    }
    let entries = match fs::read_dir(from) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name == PREFS {
            continue;
        }
        let src = entry.path();
        let dst = to.join(&name);
        let meta = match fs::symlink_metadata(&src) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            copy_directory(&src, &dst);
        } else if meta.is_file() {
            let _ = fs::copy(&src, &dst);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_legacy_once_and_keeps_marker() {
        let base = std::env::temp_dir().join(format!("misatv-migrate-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let legacy = base.join("legacy");
        let target = base.join("target");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join(PREFS), "{\"sub\":\"ok\"}").unwrap();
        fs::create_dir_all(legacy.join("cache")).unwrap();
        fs::write(legacy.join("cache").join("a.bin"), "data").unwrap();

        let r = migrate_dir(&legacy, &target);
        assert!(r.migrated);
        assert_eq!(fs::read_to_string(target.join(PREFS)).unwrap(), "{\"sub\":\"ok\"}");
        assert_eq!(fs::read_to_string(target.join("cache").join("a.bin")).unwrap(), "data");
        assert!(target.join(MARKER).exists());

        // 二次运行（回滚旧版）：新目录已有内容与标记，不覆盖。
        fs::write(target.join(PREFS), "new").unwrap();
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join(PREFS), "old").unwrap();
        let r2 = migrate_dir(&legacy, &target);
        assert!(!r2.migrated);
        assert_eq!(r2.reason, "already-migrated");
        assert_eq!(fs::read_to_string(target.join(PREFS)).unwrap(), "new");
        let _ = fs::remove_dir_all(&base);
    }
}
