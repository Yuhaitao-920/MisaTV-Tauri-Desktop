//! 字幕时间偏移文件导出（对齐上游 `services/player/subtitle_offset_files.dart`）。
//!
//! 把本地 SRT / VTT / ASS 字幕按当前作品的时间偏移（秒）重写时间轴，
//! 落盘到受控下载目录，供外部播放器或离线保存使用。只读取用户显式选择的文件，
//! 不做网络请求，也不修改原文件。

use std::fs;
use std::path::Path;

use tauri::AppHandle;

use super::download::downloads_dir;

pub fn shift_time_ms(ms: i64, shift_seconds: f64) -> i64 {
    let delta = (shift_seconds * 1000.0).round() as i64;
    (ms + delta).max(0)
}

fn parse_clock_to_ms(raw: &str) -> Option<i64> {
    let s = raw.trim().replace(',', ".");
    let mut parts = s.split(':');
    let h: i64 = parts.next()?.trim().parse().ok()?;
    let m: i64 = parts.next()?.trim().parse().ok()?;
    let sec: f64 = parts.next()?.trim().parse().ok()?;
    if m < 0 || m >= 60 || sec < 0.0 || sec >= 60.0 {
        return None;
    }
    Some((((h * 60 + m) * 60) as f64 * 1000.0 + sec * 1000.0).round() as i64)
}

fn format_srt_ms(ms: i64, use_comma: bool) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1000;
    let milli = ms % 1000;
    let sep = if use_comma { ',' } else { '.' };
    format!("{h:02}:{m:02}:{s:02}{sep}{milli:03}")
}

fn format_ass_ms(ms: i64) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1000;
    let cs = (ms % 1000) / 10;
    format!("{h}:{m:02}:{s:02}.{cs:02}")
}

/// 重写 SRT / VTT / ASS 时间轴；其他格式直接拒绝。
pub fn shift_subtitle_text(text: &str, shift_seconds: f64) -> Result<String, String> {
    if !shift_seconds.is_finite() || shift_seconds.abs() > 86_400.0 {
        return Err("时间偏移必须在 ±86400 秒之间".to_string());
    }
    let text = text.trim_start_matches('\u{feff}');
    let is_ass = text.lines().any(|l| l.starts_with("[Script Info]"));
    let is_vtt = text.lines().next().map(|l| l.trim() == "WEBVTT").unwrap_or(false);
    if !is_ass && !is_vtt && !text.contains("-->") {
        return Err("不是受支持的 SRT / VTT / ASS 字幕文件".to_string());
    }
    let mut out = String::with_capacity(text.len() + 64);
    let mut shifted = 0usize;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        let newline = &line[trimmed.len()..];
        if is_ass {
            if let Some(rest) = trimmed.strip_prefix("Dialogue:") {
                // Dialogue: Marked,Start,End,Style,Name,MarginL,MarginR,MarginV,Effect,Text
                let mut parts = rest.splitn(3, ',');
                let prefix = parts.next().unwrap_or("");
                let start = parts.next().unwrap_or("");
                let tail = parts.next().unwrap_or("");
                let (end, rest) = tail.split_once(',').unwrap_or((tail, ""));
                if let (Some(a), Some(b)) = (parse_clock_to_ms(start), parse_clock_to_ms(end)) {
                    let na = shift_time_ms(a, shift_seconds);
                    let nb = shift_time_ms(b, shift_seconds).max(na);
                    out.push_str(&format!(
                        "Dialogue:{prefix},{},{},{rest}",
                        format_ass_ms(na),
                        format_ass_ms(nb),
                    ));
                    out.push_str(newline);
                    shifted += 1;
                    continue;
                }
            }
        } else if let Some((left, right)) = trimmed.split_once("-->") {
            let mut r_parts = right.trim().split_whitespace();
            let end = r_parts.next().unwrap_or("");
            let extra = r_parts.collect::<Vec<_>>().join(" ");
            if let (Some(a), Some(b)) = (parse_clock_to_ms(left), parse_clock_to_ms(end)) {
                let na = shift_time_ms(a, shift_seconds);
                let nb = shift_time_ms(b, shift_seconds).max(na);
                let use_comma = !is_vtt;
                out.push_str(&format!(
                    "{} --> {}{}",
                    format_srt_ms(na, use_comma),
                    format_srt_ms(nb, use_comma),
                    if extra.is_empty() { String::new() } else { format!(" {extra}") }
                ));
                out.push_str(newline);
                shifted += 1;
                continue;
            }
        }
        out.push_str(line);
    }
    if shifted == 0 {
        return Err("没有找到可偏移的字幕时间轴".to_string());
    }
    Ok(out)
}

fn safe_stem(s: &str) -> String {
    let out: String = s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    if out.is_empty() { "subtitle".to_string() } else { out }
}

/// 读取本地字幕文件，按偏移重写后保存到下载目录，返回新文件路径。
pub fn export_shifted(app: &AppHandle, path: &str, shift_seconds: f64) -> Result<String, String> {
    let src = Path::new(path);
    if !src.is_file() {
        return Err("字幕文件不存在".to_string());
    }
    let bytes = fs::read(src).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    export_shifted_content(app, src.file_name().and_then(|s| s.to_str()).unwrap_or("subtitle.srt"), &text, shift_seconds)
}

/// 直接接收前端读取的字幕文本与文件名（免文件路径权限），按偏移重写并落盘。
pub fn export_shifted_content(
    app: &AppHandle,
    file_name: &str,
    text: &str,
    shift_seconds: f64,
) -> Result<String, String> {
    let shifted = shift_subtitle_text(text, shift_seconds)?;
    let src = Path::new(file_name);
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("srt").to_ascii_lowercase();
    if !matches!(ext.as_str(), "srt" | "vtt" | "ass" | "ssa") {
        return Err("仅支持 SRT / VTT / ASS 字幕文件".to_string());
    }
    let stem = safe_stem(src.file_stem().and_then(|s| s.to_str()).unwrap_or("subtitle"));
    let dir = downloads_dir(app)?;
    let mut target = dir.join(format!("{stem}_shift.{}", ext));
    let mut i = 1;
    while target.exists() {
        target = dir.join(format!("{stem}_shift_{i}.{}", ext));
        i += 1;
    }
    fs::write(&target, shifted).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().into_owned())
}

/// 供诊断展示：偏移秒数的简要说明。
pub fn describe_shift(shift_seconds: f64) -> String {
    if shift_seconds.abs() < 0.001 {
        "无偏移".to_string()
    } else {
        format!("{:+.2}s", shift_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifts_srt_timestamps() {
        let srt = "1\r\n00:00:01,250 --> 00:00:04,000\r\n你好\r\n";
        let out = shift_subtitle_text(srt, 1.75).unwrap();
        assert!(out.contains("00:00:03,000 --> 00:00:05,750"), "{out}");
        assert!(out.contains("你好"));
    }

    #[test]
    fn shifts_vtt_and_clamps_negative() {
        let vtt = "WEBVTT\n\n00:00:02.000 --> 00:00:05.000 align:start\nHi\n";
        let out = shift_subtitle_text(vtt, -3.5).unwrap();
        assert!(out.contains("00:00:00.000 --> 00:00:01.500 align:start"), "{out}");
    }

    #[test]
    fn shifts_ass_dialogue() {
        let ass = "[Script Info]\nScriptType: v4.00+\n\n[Events]\nDialogue: 0,0:00:01.00,0:00:03.50,Default,,0,0,0,,测试\n";
        let out = shift_subtitle_text(ass, 2.25).unwrap();
        assert!(out.contains("0:00:03.25,0:00:05.75,Default,,0,0,0,,测试"), "{out}");
    }

    #[test]
    fn rejects_non_subtitle() {
        assert!(shift_subtitle_text("hello world\n", 1.0).is_err());
    }
}
