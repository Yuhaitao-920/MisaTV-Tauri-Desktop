//! 无痕会话的字幕偏移副本，对齐上游
//! `lib/services/player/subtitle_offset_files.dart::writeEphemeral`。
//!
//! 内核需要真实文件路径才能挂外挂字幕，因此无法完全只存内存；本模块保证：
//!   - 只写系统临时目录 `misatv_incognito`，不写应用支持目录；
//!   - 文件名完全不含原字幕名（`sub-<epoch>-<seq>.<ext>`）；
//!   - 切轨 / 切集 / 退出时可用 `cleanup_ephemeral` 一次清理。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

static SEQ: AtomicU64 = AtomicU64::new(0);

pub fn incognito_dir() -> PathBuf {
    std::env::temp_dir().join("misatv_incognito")
}

fn ext_of(original_name: &str) -> &'static str {
    let lower = original_name.to_ascii_lowercase();
    if lower.ends_with(".ass") || lower.ends_with(".ssa") {
        "ass"
    } else if lower.ends_with(".vtt") {
        "vtt"
    } else {
        "srt"
    }
}

/// 偏移后的显示文件名（供诊断，不含片源地址）。
pub fn shifted_subtitle_file_name(original_name: &str, offset_ms: i64, seq: u64) -> String {
    let base = original_name.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
    let (stem, ext) = match base.rfind('.') {
        Some(pos) if pos > 0 => (base[..pos].to_string(), base[pos..].to_string()),
        _ => (base, ".srt".to_string()),
    };
    let sign = if offset_ms >= 0 { 'p' } else { 'n' };
    format!("{stem}_offset_{sign}{}_{seq}{ext}", offset_ms.abs())
}

/// 写出无痕偏移副本，返回真实文件路径（UTF-8 无 BOM）。
pub fn write_ephemeral(
    text: &str,
    offset_ms: i64,
    original_name: &str,
    seq: u64,
) -> Result<String, String> {
    // 上游 shiftSubtitleText 的入参是毫秒；桌面端 shift_subtitle_text 的入参是秒。
    let shifted = super::subtitle_offset::shift_subtitle_text(text, offset_ms as f64 / 1000.0)?;
    let dir = incognito_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("创建无痕字幕临时目录失败: {e}"))?;
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_micros())
        .unwrap_or(0);
    let file = dir.join(format!("sub-{epoch}-{}.{}", seq.max(1), ext_of(original_name)));
    fs::write(&file, shifted.as_bytes()).map_err(|e| format!("写入无痕字幕副本失败: {e}"))?;
    Ok(file.to_string_lossy().into_owned())
}

pub fn cleanup_in(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else { return 0 };
    let mut removed = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.starts_with("sub-") {
            continue;
        }
        if fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    removed
}

pub fn cleanup_ephemeral() -> usize {
    cleanup_in(&incognito_dir())
}

/// Tauri 命令入参解析：`{ text, offsetMs, originalName, seq }` 或 `{ action: "cleanup" }`。
pub fn handle(args: &Value) -> Value {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("write");
    if action == "cleanup" {
        return json!({ "ok": true, "removed": cleanup_ephemeral() });
    }
    let text = match args.get("text").and_then(Value::as_str) {
        Some(t) => t.to_string(),
        None => match args.get("sourcePath").and_then(Value::as_str) {
            Some(p) => match fs::read_to_string(p) {
                Ok(t) => t.trim_start_matches('\u{feff}').to_string(),
                Err(e) => {
                    return json!({ "ok": false, "message": format!("读取源字幕失败: {e}") })
                }
            },
            None => return json!({ "ok": false, "message": "缺少字幕文本或源路径" }),
        },
    };
    let offset_ms = args.get("offsetMs").and_then(Value::as_i64).unwrap_or(0);
    let original_name = args.get("originalName").and_then(Value::as_str).unwrap_or("subtitle.srt");
    let seq = args
        .get("seq")
        .and_then(Value::as_u64)
        .unwrap_or_else(|| SEQ.fetch_add(1, Ordering::Relaxed) + 1);
    match write_ephemeral(&text, offset_ms, original_name, seq) {
        Ok(path) => json!({
            "ok": true,
            "path": path,
            "displayName": shifted_subtitle_file_name(original_name, offset_ms, seq),
            "ephemeral": true
        }),
        Err(e) => json!({ "ok": false, "message": e }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ephemeral_name_never_contains_original_title() {
        let path = write_ephemeral(
            "00:00:01,000 --> 00:00:02,000\nHello\n",
            500,
            "秘密片名.chs.srt",
            7,
        )
        .unwrap();
        assert!(path.contains("misatv_incognito"));
        assert!(!path.contains("秘密片名"));
        assert!(path.ends_with(".srt"));
        assert!(fs::read_to_string(&path).unwrap().contains("00:00:01,500"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn shifted_display_name_keeps_offset_and_seq() {
        assert_eq!(
            shifted_subtitle_file_name("a/b.srt", -1200, 3),
            "a_b_offset_n1200_3.srt"
        );
    }

    #[test]
    fn cleanup_only_removes_ephemeral_files() {
        let dir = incognito_dir().join("test_scope");
        let _ = fs::create_dir_all(&dir);
        let a = dir.join("sub-1-1.srt");
        let b = dir.join("keep.txt");
        let _ = fs::write(&a, "x");
        let _ = fs::write(&b, "y");
        assert_eq!(cleanup_in(&dir), 1);
        assert!(!a.exists());
        assert!(b.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
