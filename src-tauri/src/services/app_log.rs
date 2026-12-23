//! 按天滚动的运行日志（对齐上游 `core/logging/app_log_io.dart` + `log_redact.dart`）。
//!
//! - 目录：`<app_data_dir>/logs`
//! - 文件：`misatv-YYYY-MM-DD.log`，单文件超过 8 MB 自动续号（`misatv-YYYY-MM-DD.1.log`…）
//! - 启动与写入时清理修改时间超过 14 天的日志文件
//! - 网络地址只记录协议/主机/路径与 query 的键名，`?token=...` 的 value 统一遮成 `<hidden>`
//! - errorBrief 限 300 字、堆栈限 24 帧；启动记录数据目录、系统与版本

use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use log::{LevelFilter, Log, Metadata, Record};
use tauri::Manager;

pub const CAP_BYTES: u64 = 8 * 1024 * 1024;
pub const KEEP_DAYS: u64 = 14;
pub const MAX_STACK_FRAMES: usize = 24;
pub const MAX_SHORTEN: usize = 400;
pub const MAX_ERROR_BRIEF: usize = 300;
const SECS_PER_DAY: u64 = 86_400;
const MAX_SEQ: u32 = 99;

struct AppLogger {
    dir: PathBuf,
    /// 当前打开的 (日期, 续号, 文件, 已写字节)。
    current: Mutex<Option<(String, u32, File, u64)>>,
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
    log::info!("===== MisaTV 启动 =====");
    if let Some(parent) = dir.parent() {
        log::info!("数据目录: {}", parent.display());
    }
    log::info!(
        "系统: {} {}",
        std::env::consts::OS,
        std::env::var("OS_VERSION").unwrap_or_else(|_| "Windows".to_string())
    );
    log::info!("版本: {}", env!("CARGO_PKG_VERSION"));
    log::info!("运行日志已启用: {} (保留 {} 天, 单文件上限 8 MB)", dir.display(), KEEP_DAYS);
}

/// 返回日志目录，供导出 / 查看 / 打开目录命令使用。
pub fn log_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|p| p.join("logs"))
}

/// 打开日志所在文件夹（对齐上游 `AppLog.openDirectory()`）。
pub fn open_directory(app: &tauri::AppHandle) -> Result<String, String> {
    let dir = log_dir(app).ok_or_else(|| "无法定位日志目录".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer.exe")
            .arg(&dir)
            .spawn()
            .map_err(|e| format!("无法打开日志目录: {e}"))?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = dir;
    }
    Ok(dir.to_string_lossy().into_owned())
}

/// 截断过长文本（对齐上游 `shorten`）。
pub fn shorten(text: &str, max: usize) -> String {
    let value = text.trim();
    if value.chars().count() <= max {
        return value.to_string();
    }
    let head: String = value.chars().take(max).collect();
    format!("{head}…")
}

/// 把文本里 URL 的 query **值**打码，只留键名。
///
/// 异常字符串常带完整地址（`ClientException ... uri=https://api.themoviedb.org/3/?api_key=…`），
/// 原样进日志和界面提示就等于把 Key 写进磁盘，这里统一遮掉。
/// 对齐 Dart 正则 `([?&][A-Za-z0-9_.\-]+=)[^&\s)"\]]+`。
pub fn redact_query_values(text: &str) -> String {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    while i < len {
        if (bytes[i] == b'?' || bytes[i] == b'&')
            && i + 1 < len
            && is_key_char(bytes[i + 1])
        {
            let mut j = i + 1;
            while j < len && is_key_char(bytes[j]) {
                j += 1;
            }
            if j < len && bytes[j] == b'=' {
                out.push_str(&text[i..j + 1]);
                let mut k = j + 1;
                while k < len && !is_value_stop(bytes[k]) {
                    k += 1;
                }
                if k > j + 1 {
                    out.push_str("<hidden>");
                }
                i = k;
                continue;
            }
        }
        // 按 UTF-8 字符边界推进，避免中文被从中间切开。
        let ch = text[i..].chars().next().unwrap_or('?');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn is_key_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-'
}

fn is_value_stop(b: u8) -> bool {
    b == b'&' || b.is_ascii_whitespace() || b == b'"' || b == b')' || b == b']'
}

/// 只保留 URL 的协议 / 主机 / 端口 / 路径与 query 键名，不写值。
pub fn redact_url(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return String::new();
    }
    let lower = text.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return shorten(text, 240);
    }
    let (scheme, rest) = match text.split_once("://") {
        Some(v) => v,
        None => return shorten(text, 240),
    };
    let (authority_and_path, query) = match rest.split_once('?') {
        Some((a, q)) => (a, Some(q)),
        None => (rest, None),
    };
    let (authority, path) = match authority_and_path.find('/') {
        Some(idx) => (&authority_and_path[..idx], &authority_and_path[idx..]),
        None => (authority_and_path, ""),
    };
    let port = authority.rsplit_once(':').map(|(_, p)| p).unwrap_or("");
    let port = if port.chars().all(|c| c.is_ascii_digit()) && !port.is_empty() {
        format!(":{port}")
    } else {
        String::new()
    };
    let host = authority.rsplit_once(':').map(|(h, _)| h).unwrap_or(authority);
    let keys: Vec<&str> = query
        .map(|q| {
            q.split('&')
                .filter_map(|pair| pair.split_once('=').map(|(k, _)| k))
                .filter(|k| !k.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let q = if keys.is_empty() {
        String::new()
    } else {
        format!("?<{}>", keys.join(","))
    };
    format!("{}://{}{}{}{}", scheme, host, port, path, q)
}

/// 只保留异常类型 + 首行信息 + 脱敏，避免把整段堆栈塞进单行消息。
pub fn error_brief(error: &str) -> String {
    let flat = error.replace('\n', " ");
    shorten(&redact_query_values(flat.trim()), MAX_ERROR_BRIEF)
}

/// 组装单行日志（含毫秒时间戳、级别、tag、脱敏后的消息与错误摘要）。
pub fn format_log_line(
    stamp: &str,
    level: &str,
    tag: &str,
    message: &str,
    error: Option<&str>,
) -> String {
    let body = redact_query_values(&message.replace('\n', " / "));
    let body = limit_frames(&body, MAX_STACK_FRAMES);
    let err = error
        .filter(|e| !e.is_empty())
        .map(|e| format!(" | error={}", error_brief(e)))
        .unwrap_or_default();
    let tag = if tag.is_empty() { "app" } else { tag };
    format!("{stamp} [{level}][{tag}] {body}{err}")
}

/// 限制多行堆栈帧数（对齐上游 `frames.take(24)`）。
fn limit_frames(text: &str, max: usize) -> String {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("");
    let mut out = String::from(first);
    for frame in lines.take(max.saturating_sub(1)) {
        out.push_str("\n    ");
        out.push_str(frame);
    }
    out
}

/// 日志文件名：`misatv-YYYY-MM-DD.log` / `misatv-YYYY-MM-DD.1.log`。
pub fn name_for(day: &str, seq: u32) -> String {
    if seq == 0 {
        format!("misatv-{day}.log")
    } else {
        format!("misatv-{day}.{seq}.log")
    }
}

/// 找当天第一个可继续追加的文件（不存在或不足 8 MB）。
pub fn next_seq(dir: &Path, day: &str) -> u32 {
    for seq in 0..MAX_SEQ {
        let path = dir.join(name_for(day, seq));
        match fs::metadata(&path) {
            Ok(meta) if meta.len() >= CAP_BYTES => continue,
            Ok(_) => return seq,
            Err(_) => return seq,
        }
    }
    MAX_SEQ
}

/// 日志文件名是否属于本应用（含续号 `.1.log`）。
pub fn is_log_file(name: &str) -> bool {
    (name.starts_with("misatv-") || name.starts_with("app-"))
        && name.ends_with(".log")
        && name
            .trim_start_matches("misatv-")
            .trim_start_matches("app-")
            .chars()
            .take(10)
            .all(|c| c.is_ascii_digit() || c == '-')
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
        if !is_log_file(&name) {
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

impl AppLogger {
    fn open_today(&self, guard: &mut Option<(String, u32, File, u64)>, force_next: bool) {
        let ((y, m, d), _) = now_parts();
        let day = format!("{:04}-{:02}-{:02}", y, m, d);
        let same_day = guard.as_ref().map(|(cur, _, _, _)| cur == &day).unwrap_or(false);
        let need_new = !same_day || force_next;
        if !need_new {
            return;
        }
        let seq = if force_next {
            guard.as_ref().map(|(_, s, _, _)| s + 1).unwrap_or(0).min(MAX_SEQ)
        } else {
            next_seq(&self.dir, &day)
        };
        let path = self.dir.join(name_for(&day, seq));
        match OpenOptions::new().create(true).append(true).open(&path) {
            Ok(file) => {
                let bytes = file.metadata().map(|m| m.len()).unwrap_or(0);
                *guard = Some((day, seq, file, bytes));
                cleanup(&self.dir);
            }
            Err(e) => {
                eprintln!("[app_log] 无法写入 {}: {}", path.display(), e);
                *guard = None;
            }
        }
    }
}

impl Log for AppLogger {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        let ((y, m, d), (hh, mm, ss)) = now_parts();
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_millis();
        let stamp = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
            y, m, d, hh, mm, ss, millis
        );
        let level = format!("{:<5}", record.level());
        let line = format_log_line(
            &stamp,
            &level,
            record.target(),
            &record.args().to_string(),
            None,
        );

        let mut guard = match self.current.lock() {
            Ok(v) => v,
            Err(_) => return,
        };
        self.open_today(&mut guard, false);
        if guard
            .as_ref()
            .map(|(_, _, _, bytes)| *bytes >= CAP_BYTES)
            .unwrap_or(false)
        {
            self.open_today(&mut guard, true);
        }
        if let Some((_, _, file, bytes)) = guard.as_mut() {
            let text = format!("{line}\n");
            if writeln!(file, "{line}").is_ok() {
                *bytes = bytes.saturating_add(text.len() as u64);
                let _ = file.flush();
            }
        }
    }

    fn flush(&self) {
        if let Ok(mut guard) = self.current.lock() {
            if let Some((_, _, file, _)) = guard.as_mut() {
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
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_793), (2026, 12, 6));
    }

    #[test]
    fn redacts_query_values_only() {
        let raw = "GET https://api.test/vod?api_key=secret&id=42&token=abc%20def";
        assert_eq!(
            redact_query_values(raw),
            "GET https://api.test/vod?api_key=<hidden>&id=<hidden>&token=<hidden>"
        );
        assert_eq!(redact_query_values("plain中文文本"), "plain中文文本");
    }

    #[test]
    fn redacts_url_to_keys() {
        assert_eq!(
            redact_url("https://api.test:8443/v1/data?api_key=secret&page=1"),
            "https://api.test:8443/v1/data?<api_key,page>"
        );
        assert_eq!(redact_url("not a url"), "not a url");
    }

    #[test]
    fn error_brief_caps_length() {
        let err = "x".repeat(800);
        assert!(error_brief(&err).chars().count() <= MAX_ERROR_BRIEF + 1);
    }

    #[test]
    fn log_names_and_detection() {
        assert_eq!(name_for("2026-12-23", 0), "misatv-2026-12-23.log");
        assert_eq!(name_for("2026-12-23", 2), "misatv-2026-12-23.2.log");
        assert!(is_log_file("misatv-2026-12-23.1.log"));
        assert!(!is_log_file("state.json"));
    }
}
