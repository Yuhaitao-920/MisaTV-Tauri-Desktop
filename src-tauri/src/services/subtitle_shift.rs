//! 字幕毫秒偏移：对字幕文本生成偏移副本（对齐上游 `services/player/subtitle_shift.dart`）。
//!
//! 只做纯文本变换，不改写源字幕文件；支持 SRT / WebVTT / ASS-SSA。
//! 负偏移导致结束时间 <= 0 的条目会被丢弃，开始时间早于 0 的钳到 0。

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubtitleFormat {
    Srt,
    Vtt,
    Ass,
}

impl SubtitleFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            SubtitleFormat::Srt => "srt",
            SubtitleFormat::Vtt => "vtt",
            SubtitleFormat::Ass => "ass",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "srt" => Some(SubtitleFormat::Srt),
            "vtt" | "webvtt" => Some(SubtitleFormat::Vtt),
            "ass" | "ssa" => Some(SubtitleFormat::Ass),
            _ => None,
        }
    }
}

pub fn detect_subtitle_format(text: &str) -> SubtitleFormat {
    let trimmed = text.trim_start();
    if trimmed.starts_with("WEBVTT") {
        return SubtitleFormat::Vtt;
    }
    let head: String = trimmed.chars().take(4096).collect();
    let re_ass = regex::Regex::new(r"(?m)^Dialogue:").unwrap();
    if head.contains("[Events]") || re_ass.is_match(&head) {
        return SubtitleFormat::Ass;
    }
    if head.contains("-->") {
        return if regex::Regex::new(r"\d{2}:\d{2}\.\d{3}").unwrap().is_match(&head) {
            SubtitleFormat::Vtt
        } else {
            SubtitleFormat::Srt
        };
    }
    SubtitleFormat::Srt
}

pub fn shift_subtitle_text(text: &str, offset_ms: i64, format: Option<SubtitleFormat>) -> String {
    if offset_ms == 0 {
        return text.to_string();
    }
    match format.unwrap_or_else(|| detect_subtitle_format(text)) {
        SubtitleFormat::Ass => shift_ass(text, offset_ms),
        SubtitleFormat::Vtt => shift_cue_blocks(text, offset_ms, true),
        SubtitleFormat::Srt => shift_cue_blocks(text, offset_ms, false),
    }
}

fn parse_cue_time_ms(token: &str) -> Option<i64> {
    let re = regex::Regex::new(r"^(?:(\d{1,3}):)?(\d{1,3}):(\d{2})[,.](\d{3})$").unwrap();
    let m = re.captures(token.trim())?;
    let h: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
    let mi: i64 = m[2].parse().ok()?;
    let s: i64 = m[3].parse().ok()?;
    let ms: i64 = m[4].parse().ok()?;
    Some(((h * 60 + mi) * 60 + s) * 1000 + ms)
}

fn format_cue_time_ms(ms: i64, vtt: bool, sample: &str) -> String {
    let sep = if sample.contains(',') { ',' } else { '.' };
    let value = ms.max(0);
    let h = value / 3_600_000;
    let m = (value / 60_000) % 60;
    let s = (value / 1000) % 60;
    let milli = value % 1000;
    if vtt && sample.split(':').count() == 2 {
        format!("{:02}:{:02}{sep}{:03}", m + h * 60, s, milli)
    } else {
        format!("{h:02}:{m:02}:{s:02}{sep}{milli:03}")
    }
}

fn shift_cue_blocks(text: &str, offset_ms: i64, vtt: bool) -> String {
    let normalized = text.replace("\r\n", "\n");
    let re_arrow = regex::Regex::new(
        r"^(\s*)((?:\d{1,3}:)?\d{1,3}:\d{2}[,.]\d{3})(\s*-->\s*)((?:\d{1,3}:)?\d{1,3}:\d{2}[,.]\d{3})(.*)$",
    )
    .unwrap();
    let re_blocks = regex::Regex::new(r"\n{2,}").unwrap();
    let mut kept: Vec<String> = Vec::new();
    for block in re_blocks.split(&normalized) {
        let mut out: Vec<String> = Vec::new();
        let mut replaced = false;
        let mut dropped = false;
        for line in block.split('\n') {
            let Some(m) = re_arrow.captures(line) else {
                out.push(line.to_string());
                continue;
            };
            if replaced {
                out.push(line.to_string());
                continue;
            }
            let (Some(start), Some(end)) = (parse_cue_time_ms(&m[2]), parse_cue_time_ms(&m[4])) else {
                out.push(line.to_string());
                continue;
            };
            let next_start = start + offset_ms;
            let next_end = end + offset_ms;
            if next_end <= 0 {
                dropped = true;
                replaced = true;
                break;
            }
            let a = format_cue_time_ms(next_start, vtt, &m[2]);
            let b = format_cue_time_ms(next_end, vtt, &m[4]);
            out.push(format!("{}{}{}{}{}", &m[1], a, &m[3], b, &m[5]));
            replaced = true;
        }
        if dropped {
            continue;
        }
        if !out.is_empty() {
            kept.push(out.join("\n"));
        }
    }
    let mut result = kept.join("\n\n");
    if text.ends_with('\n') && !result.ends_with('\n') {
        result.push('\n');
    }
    result
}

fn parse_ass_time_ms(token: &str) -> Option<i64> {
    let re = regex::Regex::new(r"^\s*(\d+):(\d{2}):(\d{2})[.:](\d{2})\s*$").unwrap();
    let m = re.captures(token)?;
    let h: i64 = m[1].parse().ok()?;
    let mi: i64 = m[2].parse().ok()?;
    let s: i64 = m[3].parse().ok()?;
    let cs: i64 = m[4].parse().ok()?;
    Some(((h * 60 + mi) * 60 + s) * 1000 + cs * 10)
}

fn format_ass_time_ms(ms: i64) -> String {
    let value = ms.max(0);
    let total_cs = (value + 5) / 10;
    let cs = total_cs % 100;
    let total_sec = total_cs / 100;
    let s = total_sec % 60;
    let total_min = total_sec / 60;
    let mi = total_min % 60;
    let h = total_min / 60;
    format!("{h}:{mi:02}:{s:02}.{cs:02}")
}

fn shift_ass(text: &str, offset_ms: i64) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let re_nl = regex::Regex::new(r"\r?\n").unwrap();
    let mut in_events = false;
    let mut start_idx = 1usize;
    let mut end_idx = 2usize;
    let mut fields_count = 10usize;
    let mut out: Vec<String> = Vec::new();
    for line in re_nl.split(text) {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_events = trimmed.eq_ignore_ascii_case("[events]");
            out.push(line.to_string());
            continue;
        }
        if in_events && trimmed.to_lowercase().starts_with("format:") {
            let fields: Vec<String> = trimmed[trimmed.find(':').unwrap_or(0) + 1..]
                .split(',')
                .map(|e| e.trim().to_lowercase())
                .collect();
            fields_count = fields.len();
            if let (Some(s), Some(e)) = (
                fields.iter().position(|x| x == "start"),
                fields.iter().position(|x| x == "end"),
            ) {
                start_idx = s;
                end_idx = e;
            }
            out.push(line.to_string());
            continue;
        }
        if in_events && trimmed.starts_with("Dialogue:") {
            let colon = line.find(':').unwrap_or(0);
            let parts: Vec<&str> = line[colon + 1..].split(',').collect();
            if parts.len() >= fields_count && end_idx < parts.len() {
                if let (Some(start), Some(end)) = (
                    parse_ass_time_ms(parts[start_idx]),
                    parse_ass_time_ms(parts[end_idx]),
                ) {
                    let next_start = start + offset_ms;
                    let next_end = end + offset_ms;
                    if next_end <= 0 {
                        continue;
                    }
                    let mut owned: Vec<String> = parts.iter().map(|x| x.to_string()).collect();
                    owned[start_idx] = format_ass_time_ms(next_start);
                    owned[end_idx] = format_ass_time_ms(next_end);
                    out.push(format!("{}{}", &line[..=colon], owned.join(",")));
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    out.join(newline)
}

/// 生成仅用于显示的外挂字幕副本文件名（带偏移值，便于诊断，不含片源地址）。
pub fn shifted_subtitle_file_name(original_name: &str, offset_ms: i64, seq: i64) -> String {
    let re_bad = regex::Regex::new(r#"[\\/:*?"<>|]"#).unwrap();
    let base = re_bad.replace_all(original_name, "_").into_owned();
    let (stem, ext) = match base.rfind('.') {
        Some(dot) if dot > 0 => (&base[..dot], &base[dot..]),
        _ => (base.as_str(), ".srt"),
    };
    let sign = if offset_ms >= 0 { 'p' } else { 'n' };
    format!("{stem}_offset_{sign}{}_{seq}{ext}", offset_ms.abs())
}

/// 把文本编码成 UTF-8 字节（无 BOM）。
pub fn encode_subtitle_utf8(text: &str) -> Vec<u8> {
    text.as_bytes().to_vec()
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let offset_ms = q.get("offsetMs").and_then(Value::as_i64).unwrap_or(0);
    let seq = q.get("seq").and_then(Value::as_i64).unwrap_or(0);
    match s("action") {
        "detectFormat" => json!({ "format": detect_subtitle_format(s("text")).as_str() }),
        "shiftText" => json!({
            "text": shift_subtitle_text(s("text"), offset_ms, q.get("format").and_then(Value::as_str).and_then(SubtitleFormat::from_str)),
        }),
        "shiftedFileName" => json!({ "name": shifted_subtitle_file_name(s("originalName"), offset_ms, seq) }),
        "encodeUtf8" => json!({ "bytes": encode_subtitle_utf8(s("text")) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_formats() {
        assert_eq!(detect_subtitle_format("WEBVTT\n\n00:01.000 --> 00:02.000"), SubtitleFormat::Vtt);
        assert_eq!(detect_subtitle_format("[Events]\nDialogue: 0,0:00:01.00,0:00:02.00"), SubtitleFormat::Ass);
        assert_eq!(detect_subtitle_format("1\n00:00:01,000 --> 00:00:02,000\nHi"), SubtitleFormat::Srt);
    }

    #[test]
    fn shift_srt_and_ass() {
        let srt = "1\n00:00:01,000 --> 00:00:03,000\nHi\n\n2\n00:00:05,000 --> 00:00:06,000\nBye\n";
        let out = shift_subtitle_text(srt, -3500, None);
        assert!(!out.contains("Hello"));
        assert!(out.contains("00:00:01,500 --> 00:00:02,500"));
        assert!(out.contains("Bye"));
        let ass = "[Events]\nFormat: Layer, Start, End, Style, Text\nDialogue: 0,0:00:01.00,0:00:02.00,Default,Hi\n";
        let out = shift_subtitle_text(ass, 1000, None);
        assert!(out.contains("0:00:02.00,0:00:03.00"));
    }

    #[test]
    fn shifted_file_name_and_utf8() {
        assert_eq!(shifted_subtitle_file_name("a:b/中文.srt", 1500, 2), "a_b_中文_offset_p1500_2.srt");
        assert_eq!(encode_subtitle_utf8("字幕"), "字幕".as_bytes());
    }
}
