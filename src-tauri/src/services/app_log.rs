//! 按天滚动的运行日志。
//!
//! - 目录：<app_data_dir>/logs
//! - 文件：misatv-YYYY-MM-DD.log
//! - 策略：启动与写入时清理修改时间超过 7 天的日志文件
//! - 所有 Rust 侧 log::* 输出与关键业务事件都会落盘，便于真机排错

use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use log::{LevelFilter, Log, Metadata, Record};
use tauri::Manager;

const KEEP_DAYS: u64 = 7;
const SECS_PER_DAY: u64 = 86_400;

struct AppLogger {
    dir: PathBuf,
    /// 当前打开的 (日期, 文件)；日期跨天时自动切换文件
    current: Mutex<Option<(String, File)>>,
}

/// 初始化日志系统。应在 tauri setup 中最早调用。
pub fn init(dir: &Path) {
    if let Err(e) = fs::create_dir_all(dir) {
        eprintln!("[app_log] 无法创建日志目录 {}: {}", dir.display(), e);
        return;
    }
    cleanup(dir);
    let logger = AppLogger {
        dir: dir.to_path_buf(),
        current: Mutex::new(None),
    };
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
    log::info!("运行日志已启用: {} (保留 {} 天)", dir.display(), KEEP_DAYS);
}

/// 返回日志目录，供导出命令使用。
pub fn log_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|p| p.join("logs"))
}

/// 删除超过保留期的日志文件。
fn cleanup(dir: &Path) {
    let now = SystemTime::now();
    let entries = match fs::read_dir(dir) {
        Ok(v) => v,
        Err(_) => return,
    };
    let mut removed = 0usize;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("misatv-") || !name.ends_with(".log") {
            continue;
        }
        let stale = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .map(|age| age > Duration::from_secs(KEEP_DAYS * SECS_PER_DAY))
            .unwrap_or(false);
        if stale && fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    if removed > 0 {
        eprintln!("[app_log] 已清理 {} 个过期日志文件", removed);
    }
}

impl Log for AppLogger {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        let ((y, m, d), (hh, mm, ss)) = now_parts();
        let day = format!("{:04}-{:02}-{:02}", y, m, d);

        let mut guard = match self.current.lock() {
            Ok(v) => v,
            Err(_) => return,
        };
        let need_new = guard.as_ref().map(|(cur, _)| cur != &day).unwrap_or(true);
        if need_new {
            let path = self.dir.join(format!("misatv-{}.log", day));
            match OpenOptions::new().create(true).append(true).open(&path) {
                Ok(file) => {
                    *guard = Some((day.clone(), file));
                    cleanup(&self.dir);
                }
                Err(e) => {
                    eprintln!("[app_log] 无法写入 {}: {}", path.display(), e);
                    return;
                }
            }
        }
        if let Some((_, file)) = guard.as_mut() {
            let level = format!("{:<5}", record.level());
            let _ = writeln!(
                file,
                "{:04}-{:02}-{:02} {:02}:{:02}:{:02} [{}] {}",
                y, m, d, hh, mm, ss, level, record.args()
            );
            let _ = file.flush();
        }
    }

    fn flush(&self) {
        if let Ok(mut guard) = self.current.lock() {
            if let Some((_, file)) = guard.as_mut() {
                let _ = file.flush();
            }
        }
    }
}

fn now_parts() -> ((i32, u32, u32), (u32, u32, u32)) {
    // 与 Kotlin 蜘蛛日志（SimpleDateFormat 默认本地时区）保持一致，统一按 UTC+8 输出。
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
        + 8 * 3_600;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    (
        civil_from_days(days),
        (
            (rem / 3_600) as u32,
            ((rem % 3_600) / 60) as u32,
            (rem % 60) as u32,
        ),
    )
}

/// Howard Hinnant 的 civil_from_days 算法：Unix 天数 -> (年, 月, 日)。
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    (
        (y + if month <= 2 { 1 } else { 0 }) as i32,
        month as u32,
        day as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::civil_from_days;

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_793), (2026, 12, 6));
    }
}
