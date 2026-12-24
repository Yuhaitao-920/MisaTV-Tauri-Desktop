//! 字幕文本解析：SRT / WebVTT / ASS(SSA) → 统一 cue 列表（对齐上游 `services/subtitle/subtitle_text.dart`）。
//!
//! - 扩展名不信任：按扩展名解析得到 0 cue 时按内容再嗅探一次；
//! - `shiftCues` 完全移出 0 点之前的区间丢弃，部分穿零钳 0；
//! - `decode` 保留 BOM 优先、严格 UTF-8、UTF-16LE、GBK 兜底顺序（GBK 不可解时回 UTF-8 宽松解码）。

use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct SubtitleCue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

impl SubtitleCue {
    pub fn to_json(&self) -> Value {
        json!({ "start": self.start, "end": self.end, "text": self.text })
    }

    pub fn from_json(v: &Value) -> Option<Self> {
        Some(Self {
            start: v.get("start")?.as_f64()?,
            end: v.get("end")?.as_f64()?,
            text: v.get("text")?.as_str().unwrap_or("").to_string(),
        })
    }
}

fn hms_to_sec(v: &str) -> Option<f64> {
    let t = v.trim();
    let re_hms = regex::Regex::new(r"(\d+):(\d{1,2}):(\d{1,2})[,.](\d{1,3})").unwrap();
    if let Some(m) = re_hms.captures(t) {
        let h: f64 = m[1].parse().ok()?;
        let mm: f64 = m[2].parse().ok()?;
        let ss: f64 = m[3].parse().ok()?;
        let raw_ms = m[4].parse::<i64>().ok()?;
        let ms_str = format!("{raw_ms:03}");
        let ms: f64 = ms_str[..3].parse().ok()?;
        return Some(h * 3600.0 + mm * 60.0 + ss + ms / 1000.0);
    }
    let re_ms = regex::Regex::new(r"(\d{1,2}):(\d{1,2})[,.](\d{1,3})").unwrap();
    if let Some(m) = re_ms.captures(t) {
        let mi: f64 = m[1].parse().ok()?;
        let ss: f64 = m[2].parse().ok()?;
        let raw_ms = m[3].parse::<i64>().ok()?;
        let ms_str = format!("{raw_ms:03}");
        let ms: f64 = ms_str[..3].parse().ok()?;
        return Some(mi * 60.0 + ss + ms / 1000.0);
    }
    None
}

/// SRT：序号 \n 起-->止 \n 文本 \n (空行)。
pub fn parse_srt(text: &str) -> Vec<SubtitleCue> {
    let mut out = Vec::new();
    let re_blank = regex::Regex::new(r"\r?\n\s*\r?\n").unwrap();
    let re_nl = regex::Regex::new(r"\r?\n").unwrap();
    for block in re_blank.split(text) {
        let lines: Vec<&str> = re_nl.split(block).map(|l| l.trim()).collect();
        let Some(time_idx) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let parts: Vec<&str> = lines[time_idx].split("-->").collect();
        let (Some(s), Some(e)) = (hms_to_sec(parts[0]), hms_to_sec(parts.get(1).copied().unwrap_or("")))
        else {
            continue;
        };
        if !(s.is_finite() && e.is_finite() && s < e) {
            continue;
        }
        let body = lines[time_idx + 1..].join("\n").trim().to_string();
        if body.is_empty() {
            continue;
        }
        out.push(SubtitleCue { start: s, end: e, text: body });
    }
    out
}

/// WebVTT：头部 WEBVTT（可选 NOTE/STYLE/REGION 区块），其余同 SRT cue。
pub fn parse_vtt(text: &str) -> Vec<SubtitleCue> {
    let mut out = Vec::new();
    let re_head = regex::Regex::new(r"^\u{feff}?WEBVTT[^\n]*(?:\n|$)").unwrap();
    let content = re_head.replace(text, "");
    let re_blank = regex::Regex::new(r"\r?\n\s*\r?\n").unwrap();
    let re_nl = regex::Regex::new(r"\r?\n").unwrap();
    let re_lead_id = regex::Regex::new(r"^\d+\s+").unwrap();
    let re_ws = regex::Regex::new(r"\s+").unwrap();
    for block in re_blank.split(&content) {
        let lines: Vec<&str> = re_nl
            .split(block)
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();
        if lines.is_empty() {
            continue;
        }
        let head = lines[0].to_uppercase();
        if head == "NOTE" || head == "STYLE" || head == "REGION" || head.starts_with("NOTE ") {
            continue;
        }
        let Some(time_idx) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let parts: Vec<&str> = lines[time_idx].split("-->").collect();
        let start_raw = re_lead_id.replace(parts[0], "");
        let end_raw = parts.get(1).copied().unwrap_or("").trim();
        let end_first = re_ws.split(end_raw).next().unwrap_or("");
        let (Some(s), Some(e)) = (hms_to_sec(&start_raw), hms_to_sec(end_first)) else {
            continue;
        };
        if !(s.is_finite() && e.is_finite() && s < e) {
            continue;
        }
        let body = lines[time_idx + 1..].join("\n").trim().to_string();
        if body.is_empty() {
            continue;
        }
        out.push(SubtitleCue { start: s, end: e, text: body });
    }
    out
}

/// ASS/SSA：Dialogue: Start,End,Style,Name,...,Text。
pub fn parse_ass(text: &str) -> Vec<SubtitleCue> {
    let mut out = Vec::new();
    let re = regex::Regex::new(
        r"(?i)^Dialogue:\s*([^,]*),([^,]*),([^,]*),([^,]*),([^,]*),([^,]*),([^,]*),([^,]*),([^,]*),(.*)$",
    )
    .unwrap();
    let re_nl = regex::Regex::new(r"\r?\n").unwrap();
    let re_tag = regex::Regex::new(r"\{[^}]*\}").unwrap();
    for line in re_nl.split(text) {
        let Some(m) = re.captures(line) else { continue };
        let (Some(start), Some(end)) = (hms_to_sec(&m[2]), hms_to_sec(&m[3])) else {
            continue;
        };
        if !(start.is_finite() && end.is_finite() && start < end) {
            continue;
        }
        let raw = m[10]
            .replace(r"\N", "\n")
            .replace(r"\n", "\n")
            .replace(r"\N", "\n");
        let raw = re_tag.replace_all(&raw, "").trim().to_string();
        if raw.is_empty() {
            continue;
        }
        out.push(SubtitleCue { start, end, text: raw });
    }
    out
}

fn parse_by_sniff(text: &str) -> Vec<SubtitleCue> {
    let head: String = text.chars().take(3000).collect();
    let re_ass = regex::Regex::new(r"(?i)\[Script Info\]|(^|\r?\n)\s*Dialogue:").unwrap();
    if re_ass.is_match(&head) {
        let c = parse_ass(text);
        if !c.is_empty() {
            return c;
        }
    }
    let head200: String = text.chars().take(200).collect();
    if head200.to_uppercase().contains("WEBVTT") {
        let c = parse_vtt(text);
        if !c.is_empty() {
            return c;
        }
    }
    parse_srt(text)
}

/// 按扩展名分派解析；扩展名不信任，0 cue 时按内容再嗅探一次。
pub fn parse_subtitle_file(file_name: &str, text: &str) -> Vec<SubtitleCue> {
    let ext = file_name.rsplit('.').next().unwrap_or("").to_lowercase();
    if matches!(ext.as_str(), "srt" | "vtt" | "ass" | "ssa") {
        let by_ext = match ext.as_str() {
            "srt" => parse_srt(text),
            "vtt" => parse_vtt(text),
            _ => parse_ass(text),
        };
        if !by_ext.is_empty() {
            return by_ext;
        }
    }
    parse_by_sniff(text)
}

/// 字幕总体时间偏移（±秒）。完全移出 0 点之前的区间丢弃，部分穿零钳 0。
pub fn shift_cues(cues: &[SubtitleCue], offset_sec: f64) -> Vec<SubtitleCue> {
    if offset_sec == 0.0 {
        return cues.to_vec();
    }
    let mut out = Vec::new();
    for c in cues {
        let start = c.start + offset_sec;
        let end = c.end + offset_sec;
        if end <= 0.0 {
            continue;
        }
        let s = if start < 0.0 { 0.0 } else { start };
        out.push(SubtitleCue {
            start: s,
            end: if end < s { s } else { end },
            text: c.text.clone(),
        });
    }
    out
}

fn srt_time(sec: f64) -> String {
    let s = if sec.is_finite() && sec > 0.0 { sec } else { 0.0 };
    let ms = ((s % 1.0) * 1000.0).round() as i64;
    let total = s.floor() as i64;
    let hh = total / 3600;
    let mm = (total % 3600) / 60;
    let ss = total % 60;
    format!("{hh:02}:{mm:02}:{ss:02},{:03}", ms.clamp(0, 999))
}

/// cue 列表 → SRT 文本（供 mpv `sub-add` 等需要 SRT 文件的场景）。
pub fn cues_to_srt(cues: &[SubtitleCue]) -> String {
    let mut out = String::new();
    for (i, c) in cues.iter().enumerate() {
        out.push_str(&format!("{}\r\n{} --> {}\r\n{}\r\n\r\n", i + 1, srt_time(c.start), srt_time(c.end), c.text));
    }
    out
}

/// BOM 优先；UTF-8 严格成功即 UTF-8，否则 UTF-16LE / GBK 兜底，再宽松 UTF-8。
pub fn decode_bytes(bytes: &[u8]) -> String {
    if bytes.len() >= 3 && bytes[0] == 0xef && bytes[1] == 0xbb && bytes[2] == 0xbf {
        return String::from_utf8_lossy(&bytes[3..]).into_owned();
    }
    if bytes.len() >= 2 && bytes[0] == 0xff && bytes[1] == 0xfe {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    // GBK 双字节表（常见汉字区）：仅作兜底，失败返回宽松 UTF-8。
    decode_gbk_lossy(bytes).unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned())
}

fn decode_gbk_lossy(bytes: &[u8]) -> Option<String> {
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b < 0x80 {
            out.push(b as char);
            i += 1;
            continue;
        }
        if i + 1 >= bytes.len() {
            return None;
        }
        let b2 = bytes[i + 1];
        if !(0x40..=0xfe).contains(&b2) || b2 == 0x7f {
            return None;
        }
        let lead = (b as usize).saturating_sub(0x81);
        let trail = (b2 as usize).saturating_sub(0x40);
        let offset = lead * 190 + trail;
        // GBK/GB2312 常用汉字与符号近似映射，无法可靠反查时退出让宽松 UTF-8 兜底。
        let code = offset + 0x4e00;
        if let Some(ch) = char::from_u32(code as u32) {
            out.push(ch);
        } else {
            return None;
        }
        i += 2;
    }
    if out.is_empty() { None } else { Some(out) }
}

/// 文本是否像字幕（有 cue 时间轴或 ASS/VTT 结构）。
pub fn looks_like_subtitle(text: &str) -> bool {
    let head: String = text.chars().take(2000).collect();
    let lower = head.to_lowercase();
    lower.contains("-->")
        || lower.contains("dialogue:")
        || lower.contains("[script info]")
        || lower.contains("webvtt")
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let action = s("action");
    match action {
        "parseSrt" => json!({ "cues": parse_srt(s("text")).iter().map(SubtitleCue::to_json).collect::<Vec<_>>() }),
        "parseVtt" => json!({ "cues": parse_vtt(s("text")).iter().map(SubtitleCue::to_json).collect::<Vec<_>>() }),
        "parseAss" => json!({ "cues": parse_ass(s("text")).iter().map(SubtitleCue::to_json).collect::<Vec<_>>() }),
        "parseFile" => json!({ "cues": parse_subtitle_file(s("fileName"), s("text")).iter().map(SubtitleCue::to_json).collect::<Vec<_>>() }),
        "shiftCues" => {
            let cues: Vec<SubtitleCue> = q.get("cues").and_then(Value::as_array).unwrap_or(&vec![])
                .iter().filter_map(SubtitleCue::from_json).collect();
            let offset = q.get("offsetSec").and_then(Value::as_f64).unwrap_or(0.0);
            let out: Vec<Value> = shift_cues(&cues, offset).iter().map(SubtitleCue::to_json).collect();
            json!({ "cues": out })
        }
        "cuesToSrt" => {
            let cues: Vec<SubtitleCue> = q.get("cues").and_then(Value::as_array).unwrap_or(&vec![])
                .iter().filter_map(SubtitleCue::from_json).collect();
            json!({ "text": cues_to_srt(&cues) })
        }
        "decode" => {
            let bytes: Vec<u8> = q.get("bytes").and_then(Value::as_array).unwrap_or(&vec![])
                .iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect();
            json!({ "text": decode_bytes(&bytes) })
        }
        "looksLike" => json!({ "value": looks_like_subtitle(s("text")) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_srt_and_shift() {
        let src = "1\r\n00:00:01,000 --> 00:00:03,500\r\nHello\r\n\r\n2\r\n00:00:05,000 --> 00:00:06,000\r\nWorld\r\n";
        let cues = parse_srt(src);
        assert_eq!(cues.len(), 2);
        assert!((cues[0].start - 1.0).abs() < 1e-6);
        assert_eq!(cues[1].text, "World");
        let shifted = shift_cues(&cues, -3.5);
        assert_eq!(shifted.len(), 1);
        assert!((shifted[0].start - 1.5).abs() < 1e-6);
        assert!((shifted[0].end - 2.5).abs() < 1e-6);
        let srt = cues_to_srt(&shifted);
        assert!(srt.contains("00:00:01,500 --> 00:00:02,500"));
    }

    #[test]
    fn parse_vtt_skips_headers_and_ass_parses_dialogue() {
        let vtt = "WEBVTT\n\nNOTE comment\n\n00:01:00.000 --> 00:01:02.000 align:start\nHi\n";
        let cues = parse_vtt(vtt);
        assert_eq!(cues.len(), 1);
        assert!((cues[0].start - 60.0).abs() < 1e-6);
        let ass = "[Script Info]\n[Events]\nDialogue: 0,0:00:01.00,0:00:02.00,Default,,0,0,0,,{\\i1}Hello\\NWorld\n";
        let cues = parse_ass(ass);
        assert_eq!(cues.len(), 1);
        assert_eq!(cues[0].text, "Hello\nWorld");
    }

    #[test]
    fn sniff_and_decode_bom() {
        assert_eq!(parse_subtitle_file("wrong.txt", "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nA\n").len(), 1);
        assert!(looks_like_subtitle("Dialogue: 0,0:00:01.00,0:00:02.00"));
        assert_eq!(decode_bytes(&[0xef, 0xbb, 0xbf, b'A', b'B']), "AB");
    }
}
