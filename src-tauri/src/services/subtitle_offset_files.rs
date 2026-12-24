//! 字幕偏移副本文件命名与路径规则（对齐上游 `services/player/subtitle_offset_files.dart`）。
//!
//! - 只写应用支持目录下的偏移副本，绝不改写源字幕；
//! - 无痕会话的偏移副本写系统临时目录 `misatv_incognito`，文件名不含原字幕名，
//!   由调用方在切轨/切集/退出时清理；
//! - 扩展名按原字幕归一：`.ass` / `.ssa` → `ass`、`.vtt` → `vtt`、其余 → `srt`。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::subtitle_shift::shift_subtitle_text;

pub fn extension_of(original_name: &str) -> &'static str {
    let lower = original_name.to_lowercase();
    if lower.ends_with(".ass") || lower.ends_with(".ssa") {
        "ass"
    } else if lower.ends_with(".vtt") {
        "vtt"
    } else {
        "srt"
    }
}

/// 无痕副本文件名：`sub-<microsecondsSinceEpoch>-<seq>.<ext>`，不含原字幕名。
pub fn ephemeral_file_name(original_name: &str, seq: i64, ts_us: i64) -> String {
    format!("sub-{ts_us}-{seq}.{}", extension_of(original_name))
}

/// 正式偏移副本相对路径（相对 `<support>`）：`subtitles/offset/<name>`。
pub fn offset_copy_relative_path(original_name: &str, offset_ms: i64, seq: i64) -> String {
    let base = if original_name.trim().is_empty() {
        "subtitle.srt"
    } else {
        original_name
    };
    let stem = match Path::new(base).file_stem().and_then(|s| s.to_str()) {
        Some(s) if !s.is_empty() => s,
        _ => "subtitle",
    };
    let ext = extension_of(base);
    let safe_stem: String = stem
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .collect();
    format!("subtitles/offset/{safe_stem}.{offset_ms}.{seq}.{ext}")
}

/// 读取源字幕文本（绝不改写）；UTF-8 优先，失败时按 GBK 回退。
pub fn read_subtitle_text(path: &str) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("读取字幕失败: {e}"))?;
    if let Ok(text) = std::str::from_utf8(&bytes) {
        return Ok(text.trim_start_matches('\u{feff}').to_string());
    }
    let (cow, _, had_errors) = encoding_rs::GBK.decode(&bytes);
    if had_errors {
        return Err("字幕编码无法识别（既非 UTF-8 也非 GBK）".into());
    }
    Ok(cow.into_owned())
}

/// 写出正式偏移副本到 `<support>/subtitles/offset/<name>`，绝不改写源字幕。
pub fn write_shifted(
    support_dir: &str,
    text: &str,
    offset_ms: i64,
    original_name: &str,
    seq: i64,
) -> Result<String, String> {
    let shifted = shift_subtitle_text(text, offset_ms, None);
    let rel = offset_copy_relative_path(original_name, offset_ms, seq);
    let target = Path::new(support_dir).join(rel);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建偏移副本目录失败: {e}"))?;
    }
    fs::write(&target, shifted.as_bytes()).map_err(|e| format!("写出偏移副本失败: {e}"))?;
    Ok(target.to_string_lossy().into_owned())
}

/// 无痕会话偏移副本：写系统临时目录 `misatv_incognito`，文件名不含原字幕名。
pub fn write_ephemeral(
    text: &str,
    offset_ms: i64,
    original_name: &str,
    seq: i64,
    ts_us: i64,
) -> Result<String, String> {
    let shifted = shift_subtitle_text(text, offset_ms, None);
    let dir = std::env::temp_dir().join("misatv_incognito");
    fs::create_dir_all(&dir).map_err(|e| format!("创建临时目录失败: {e}"))?;
    let target: PathBuf = dir.join(ephemeral_file_name(original_name, seq, ts_us));
    fs::write(&target, shifted.as_bytes()).map_err(|e| format!("写出无痕字幕副本失败: {e}"))?;
    Ok(target.to_string_lossy().into_owned())
}

/// 清理切轨 / 切集 / 退出时不再需要的无痕临时副本（只删给定路径，不递归）。
pub fn cleanup_ephemeral(paths: &[String]) -> usize {
    let tmp_root = std::env::temp_dir().join("misatv_incognito");
    let mut removed = 0usize;
    for p in paths {
        let path = Path::new(p);
        if path.parent() == Some(tmp_root.as_path())
            && path.file_name().and_then(|n| n.to_str()).map(|n| n.starts_with("sub-")).unwrap_or(false)
            && fs::remove_file(path).is_ok()
        {
            removed += 1;
        }
    }
    removed
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let seq = q.get("seq").and_then(Value::as_i64).unwrap_or(0);
    let offset_ms = q.get("offsetMs").and_then(Value::as_i64).unwrap_or(0);
    let ts_us = q.get("timestampUs").and_then(Value::as_i64).unwrap_or(0);
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "extension" => json!({ "ext": extension_of(s("originalName")) }),
        "ephemeralFileName" => json!({ "name": ephemeral_file_name(s("originalName"), seq, ts_us) }),
        "offsetCopyPath" => json!({ "relativePath": offset_copy_relative_path(s("originalName"), offset_ms, seq) }),
        "readSubtitleText" => match read_subtitle_text(s("path")) {
            Ok(text) => json!({ "ok": true, "text": text }),
            Err(e) => json!({ "ok": false, "message": e }),
        },
        "writeShifted" => match write_shifted(s("supportDir"), s("text"), offset_ms, s("originalName"), seq) {
            Ok(path) => json!({ "ok": true, "path": path }),
            Err(e) => json!({ "ok": false, "message": e }),
        },
        "writeEphemeral" => match write_ephemeral(s("text"), offset_ms, s("originalName"), seq, ts_us) {
            Ok(path) => json!({ "ok": true, "path": path }),
            Err(e) => json!({ "ok": false, "message": e }),
        },
        "cleanupEphemeral" => {
            let paths: Vec<String> = q.get("paths").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(|s| s.to_string()).collect())
                .unwrap_or_default();
            json!({ "removed": cleanup_ephemeral(&paths) })
        }
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_and_ephemeral_name() {
        assert_eq!(extension_of("a.ass"), "ass");
        assert_eq!(extension_of("a.SSA"), "ass");
        assert_eq!(extension_of("a.VTT"), "vtt");
        assert_eq!(extension_of("a.srt"), "srt");
        assert_eq!(extension_of("a.mkv"), "srt");
        assert_eq!(ephemeral_file_name("保密字幕.srt", 3, 123456), "sub-123456-3.srt");
        assert!(!ephemeral_file_name("保密字幕.srt", 3, 123456).contains("保密"));
    }

    #[test]
    fn offset_copy_never_overwrites_source() {
        let p = offset_copy_relative_path("My Show 第01集.srt", -1500, 2);
        assert!(p.starts_with("subtitles/offset/"));
        assert!(p.contains("-1500.2.srt"));
        assert_eq!(offset_copy_relative_path("", 0, 1), "subtitles/offset/subtitle.0.1.srt");
    }
}
