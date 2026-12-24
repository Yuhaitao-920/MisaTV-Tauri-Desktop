//! 字幕偏移副本文件命名与路径规则（对齐上游 `services/player/subtitle_offset_files.dart`）。
//!
//! - 只写应用支持目录下的偏移副本，绝不改写源字幕；
//! - 无痕会话的偏移副本写系统临时目录 `misatv_incognito`，文件名不含原字幕名，
//!   由调用方在切轨/切集/退出时清理；
//! - 扩展名按原字幕归一：`.ass` / `.ssa` → `ass`、`.vtt` → `vtt`、其余 → `srt`。

use std::path::Path;

use serde_json::{json, Value};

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

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let seq = q.get("seq").and_then(Value::as_i64).unwrap_or(0);
    let offset_ms = q.get("offsetMs").and_then(Value::as_i64).unwrap_or(0);
    let ts_us = q.get("timestampUs").and_then(Value::as_i64).unwrap_or(0);
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "extension" => json!({ "ext": extension_of(s("originalName")) }),
        "ephemeralFileName" => json!({ "name": ephemeral_file_name(s("originalName"), seq, ts_us) }),
        "offsetCopyPath" => json!({ "relativePath": offset_copy_relative_path(s("originalName"), offset_ms, seq) }),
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
