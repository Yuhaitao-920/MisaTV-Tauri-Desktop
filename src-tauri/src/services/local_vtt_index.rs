//! 本地 WebVTT 预览索引解析与图片路径安全规则
//! （对齐上游 `services/timeline_preview/local_vtt_index.dart`）。
//!
//! - 只认同目录单段相对图片条目（jpg/jpeg/png/webp），普通字幕 cue 忽略且不改写；
//! - 严格时间戳 `HH:MM:SS.mmm` 或 `MM:SS.mmm`，分秒 ≤59、小数正好 3 位；
//! - 拒绝绝对路径、盘符、URL scheme、`..`、嵌套路径、NUL 字节与非图片扩展；
//! - `resolveContainedVttImage` 通过注入回调验证真实路径仍直接位于目标目录内（防符号链接逃逸）。

use serde_json::{json, Value};

pub const MAX_INDEX_CUES: usize = 512;

fn digits(text: &str, min: usize, max: usize) -> Option<i64> {
    if text.len() < min || text.len() > max || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<i64>().ok()
}

/// `movie.mp4` -> `movie.vtt`：视频同目录索引文件名。
pub fn vtt_file_name_for_video(video_path: &str) -> String {
    let sep = video_path.rfind(['/', '\\']).unwrap_or(0);
    let file_name = if sep > 0 { &video_path[sep + 1..] } else { video_path };
    if file_name.is_empty() {
        return String::new();
    }
    let stem = match file_name.rfind('.') {
        Some(dot) if dot > 0 => &file_name[..dot],
        _ => file_name,
    };
    if stem.is_empty() || stem == "." || stem == ".." {
        return String::new();
    }
    format!("{stem}.vtt")
}

pub fn is_vtt_image_file_name(name: &str) -> bool {
    let dot = match name.rfind('.') {
        Some(d) if d > 0 => d,
        _ => return false,
    };
    matches!(name[dot + 1..].to_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp")
}

fn first_separator_index(value: &str) -> Option<usize> {
    let slash = value.find('/');
    let backslash = value.find('\\');
    match (slash, backslash) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// 解析相对 WebVTT 图片路径，只接受直接同级单段图片文件名。
pub fn sanitize_vtt_image_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return None;
    }
    if trimmed.starts_with('/') || trimmed.starts_with('\\') {
        return None;
    }
    if let Some(colon) = trimmed.find(':') {
        match first_separator_index(trimmed) {
            None => return None,
            Some(sep) if colon < sep => return None,
            _ => {}
        }
    }
    let normalized = trimmed.replace('\\', "/");
    let mut kept = Vec::new();
    for seg in normalized.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return None;
        }
        kept.push(seg);
    }
    if kept.len() != 1 {
        return None;
    }
    let name = kept[0];
    if !is_vtt_image_file_name(name) {
        return None;
    }
    Some(name.to_string())
}

/// 通过注入回调校验真实解析路径仍直接位于目录内（覆盖符号链接逃逸）。
pub fn resolve_contained_vtt_image<F1, F2, F3, F4>(
    directory_real_path: &str,
    relative_path: &str,
    resolve_real_path: F1,
    parent_real_path: F2,
    same_path: F3,
    join_path: F4,
) -> Option<String>
where
    F1: Fn(&str) -> Option<String>,
    F2: Fn(&str) -> Option<String>,
    F3: Fn(&str, &str) -> bool,
    F4: Fn(&str, &str) -> String,
{
    if directory_real_path.is_empty() || relative_path.is_empty() {
        return None;
    }
    if relative_path.contains('/') || relative_path.contains('\\')
        || relative_path == "." || relative_path == ".."
    {
        return None;
    }
    let joined = join_path(directory_real_path, relative_path);
    let real = resolve_real_path(&joined)?;
    if real.is_empty() {
        return None;
    }
    let parent = parent_real_path(&real)?;
    if parent.is_empty() || !same_path(&parent, directory_real_path) {
        return None;
    }
    Some(real)
}

/// 严格 WebVTT 时间戳：返回微秒。
pub fn parse_vtt_timestamp_us(raw: &str) -> Option<i64> {
    if raw.is_empty() || raw.trim() != raw {
        return None;
    }
    let dot = raw.rfind('.')?;
    let millis = digits(&raw[dot + 1..], 3, 3)?;
    let whole = &raw[..dot];
    let parts: Vec<&str> = whole.split(':').collect();
    let (hours, minutes, seconds) = match parts.len() {
        3 => (digits(parts[0], 2, 6)?, digits(parts[1], 2, 2)?, digits(parts[2], 2, 2)?),
        2 => (0, digits(parts[0], 2, 2)?, digits(parts[1], 2, 2)?),
        _ => return None,
    };
    if minutes > 59 || seconds > 59 {
        return None;
    }
    Some(((hours * 3600 + minutes * 60 + seconds) * 1000 + millis) * 1000)
}

fn valid_cue_settings(settings: &str) -> bool {
    for token in settings.split(|c: char| c == ' ' || c == '\t').filter(|s| !s.is_empty()) {
        let Some(colon) = token.find(':') else { return false; };
        if colon == 0 || colon >= token.len() - 1 {
            return false;
        }
    }
    true
}

/// 解析 `start --> end [settings]`，返回微秒区间；无效或 end <= start 返回 None。
pub fn parse_vtt_timing_line(line: &str) -> Option<(i64, i64)> {
    let arrow = line.find("-->")?;
    if line[arrow + 3..].contains("-->") {
        return None;
    }
    let left = line[..arrow].trim();
    let right = line[arrow + 3..].trim();
    if left.is_empty() || right.is_empty() {
        return None;
    }
    let split = right.find(|c: char| c == ' ' || c == '\t');
    let (end_text, settings) = match split {
        Some(i) => (&right[..i], right[i + 1..].trim()),
        None => (right, ""),
    };
    if !valid_cue_settings(settings) {
        return None;
    }
    let start = parse_vtt_timestamp_us(left)?;
    let end = parse_vtt_timestamp_us(end_text)?;
    if end <= start {
        return None;
    }
    Some((start, end))
}

#[derive(Debug, Clone)]
pub struct VttImageCue {
    pub index: usize,
    pub start_us: i64,
    pub end_us: i64,
    pub image_path: String,
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

impl VttImageCue {
    pub fn identity(&self) -> String {
        format!("vtt:{}:{}-{}", self.index, self.start_us, self.end_us)
    }
}

fn parse_image_payload(payload: &str) -> Option<(String, Option<i64>, Option<i64>, Option<i64>, Option<i64>)> {
    let text = payload.trim();
    if text.is_empty() {
        return None;
    }
    let hash = text.find('#');
    let path_part = match hash {
        Some(h) => &text[..h],
        None => text,
    };
    let name = sanitize_vtt_image_path(path_part)?;
    let hash = match hash {
        Some(h) => h,
        None => return Some((name, None, None, None, None)),
    };
    let fragment = text[hash + 1..].trim();
    let nums = fragment.strip_prefix("xywh=")?;
    let parts: Vec<&str> = nums.split(',').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut vals = Vec::new();
    for p in parts {
        vals.push(p.trim().parse::<i64>().ok()?);
    }
    if vals[2] <= 0 || vals[3] <= 0 {
        return None;
    }
    Some((name, Some(vals[0]), Some(vals[1]), Some(vals[2]), Some(vals[3])))
}

fn is_non_cue_block(first_line: &str) -> bool {
    let t = first_line.trim();
    ["NOTE", "STYLE", "REGION"].iter().any(|kw| {
        t == *kw || t.starts_with(&format!("{kw} ")) || t.starts_with(&format!("{kw}\t"))
    })
}

/// 解析 WebVTT 预览索引；无有效 WEBVTT 头或无接受图片 cue 返回空数组。
pub fn parse_vtt_index(source: &str, max_cues: usize) -> Vec<VttImageCue> {
    if max_cues == 0 {
        return Vec::new();
    }
    let text = source.strip_prefix('\u{feff}').unwrap_or(source)
        .replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let header = match lines.first() {
        Some(h) => *h,
        None => return Vec::new(),
    };
    if !(header == "WEBVTT" || header.starts_with("WEBVTT ") || header.starts_with("WEBVTT\t")) {
        return Vec::new();
    }
    let mut cues = Vec::new();
    let mut i = 1;
    while i < lines.len() && cues.len() < max_cues {
        if lines[i].trim().is_empty() {
            i += 1;
            continue;
        }
        let block_start = i;
        while i < lines.len() && !lines[i].trim().is_empty() {
            i += 1;
        }
        let block = &lines[block_start..i];
        if is_non_cue_block(block[0]) {
            continue;
        }
        let timing_index = match block.iter().position(|l| l.contains("-->")) {
            Some(k) => k,
            None => continue,
        };
        if timing_index + 1 >= block.len() {
            continue;
        }
        let payload_line = block[timing_index + 1].trim();
        if payload_line.is_empty() {
            continue;
        }
        let (start_us, end_us) = match parse_vtt_timing_line(block[timing_index]) {
            Some(v) => v,
            None => continue,
        };
        let (name, x, y, width, height) = match parse_image_payload(payload_line) {
            Some(v) => v,
            None => continue,
        };
        let index = cues.len();
        cues.push(VttImageCue {
            index, start_us, end_us, image_path: name, x, y, width, height,
        });
    }
    cues
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let max_cues = q.get("maxCues").and_then(Value::as_u64).unwrap_or(MAX_INDEX_CUES as u64) as usize;
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "vttFileNameForVideo" => json!({ "name": vtt_file_name_for_video(s("videoPath")) }),
        "sanitizeImagePath" => json!({ "name": sanitize_vtt_image_path(s("path")) }),
        "isImageFileName" => json!({ "ok": is_vtt_image_file_name(s("name")) }),
        "parseTimestamp" => json!({ "us": parse_vtt_timestamp_us(s("raw")) }),
        "parseTimingLine" => match parse_vtt_timing_line(s("line")) {
            Some((a, b)) => json!({ "ok": true, "startUs": a, "endUs": b }),
            None => json!({ "ok": false, "startUs": 0, "endUs": 0 }),
        },
        "parseIndex" => {
            let cues: Vec<Value> = parse_vtt_index(s("source"), max_cues).iter().map(|c| json!({
                "index": c.index,
                "startUs": c.start_us,
                "endUs": c.end_us,
                "imagePath": c.image_path,
                "x": c.x, "y": c.y, "width": c.width, "height": c.height,
                "identity": c.identity(),
            })).collect();
            json!({ "cues": cues })
        }
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_name_and_sanitize() {
        assert_eq!(vtt_file_name_for_video("C:\\videos\\movie.mp4"), "movie.vtt");
        assert_eq!(vtt_file_name_for_video("movie"), "movie.vtt");
        assert_eq!(vtt_file_name_for_video(""), "");
        assert_eq!(sanitize_vtt_image_path("./a.PNG"), Some("a.PNG".into()));
        assert_eq!(sanitize_vtt_image_path("a.jpg#xywh=0,0,160,90"), None);
        assert_eq!(sanitize_vtt_image_path("../a.png"), None);
        assert_eq!(sanitize_vtt_image_path("https://a.com/x.png"), None);
        assert_eq!(sanitize_vtt_image_path("C:\\a.png"), None);
        assert_eq!(sanitize_vtt_image_path("a.txt"), None);
    }

    #[test]
    fn timestamps_and_timing() {
        assert_eq!(parse_vtt_timestamp_us("00:01:02.500"), Some(62_500_000));
        assert_eq!(parse_vtt_timestamp_us("01:02.500"), Some(62_500_000));
        assert_eq!(parse_vtt_timestamp_us("00:60.000"), None);
        assert_eq!(parse_vtt_timestamp_us("1:02.500"), None);
        assert_eq!(parse_vtt_timestamp_us("00:01:02.50"), None);
        assert_eq!(parse_vtt_timing_line("00:00.000 --> 00:02.000 align:start"), Some((0, 2_000_000)));
        assert_eq!(parse_vtt_timing_line("00:02.000 --> 00:01.000"), None);
        assert_eq!(parse_vtt_timing_line("00:00.000 --> 00:01.000 --> 00:02.000"), None);
    }

    #[test]
    fn parse_index_filters_ordinary_cues() {
        let vtt = "\u{feff}WEBVTT\n\nNOTE header\nignore\n\n00:00:00.000 --> 00:00:01.000\nhello.srt\n\n00:00:01.000 --> 00:00:05.000\nframe1.jpg#xywh=0,0,160,90\n\n00:00:05.000 --> 00:00:09.000\n../escape.png\n";
        let cues = parse_vtt_index(vtt, MAX_INDEX_CUES);
        assert_eq!(cues.len(), 1);
        assert_eq!(cues[0].image_path, "frame1.jpg");
        assert_eq!(cues[0].width, Some(160));
        assert_eq!(cues[0].identity(), "vtt:0:1000000-5000000");
    }

    #[test]
    fn contained_image_rejects_parent_escape() {
        let ok = resolve_contained_vtt_image("/v", "a.png",
            |p| Some(p.to_string()), |_| Some("/v".into()),
            |a, b| a.eq_ignore_ascii_case(b), |d, c| format!("{d}/{c}"));
        assert_eq!(ok.as_deref(), Some("/v/a.png"));
        let bad = resolve_contained_vtt_image("/v", "a.png",
            |_| Some("/elsewhere/a.png".into()), |_| Some("/elsewhere".into()),
            |a, b| a.eq_ignore_ascii_case(b), |d, c| format!("{d}/{c}"));
        assert!(bad.is_none());
    }
}
