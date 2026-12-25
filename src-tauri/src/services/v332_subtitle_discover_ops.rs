//! 对齐上游 `services/subtitle/archive.dart`、`normalize_query.dart`、`subtitle_from_bytes.dart`、
//! `subtitle_models.dart`、`subtitlecat_provider.dart`、`services/discover/discover_service.dart`。
//! 归档同步解包、垃圾字幕关键词过滤、字幕字节解码与候选选择、provider 枚举、
//! SubtitleCat 相关性判定与豆瓣影评解析。

use flate2::read::GzDecoder;
use regex::Regex;
use serde_json::{json, Value};
use std::io::Read;

use super::subtitle_archive_kind::{detect_archive_kind, ArchiveKind};
use super::subtitle_text::decode_bytes;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
fn arr(v: &Value, key: &str) -> Vec<Value> {
    v.get(key).and_then(Value::as_array).cloned().unwrap_or_default()
}

/// 对齐 `extractArchiveEntries`：ZIP / GZ 同步解包，RAR/7Z/BZ2 抛「需要异步解包」。
pub fn extract_archive_entries(bytes: &[u8]) -> Result<Vec<Value>, String> {
    let Some(kind) = detect_archive_kind(bytes) else {
        return Ok(Vec::new());
    };
    if kind.needs_koni() {
        return Err(format!("{} 压缩包需要异步解包，请用 extractArchiveEntriesAsync", kind.label()));
    }
    match kind {
        ArchiveKind::Zip => {
            let cursor = std::io::Cursor::new(bytes);
            let mut archive = match zip::ZipArchive::new(cursor) {
                Ok(a) => a,
                Err(_) => return Ok(Vec::new()),
            };
            let mut out = Vec::new();
            for idx in 0..archive.len() {
                let Ok(mut entry) = archive.by_index(idx) else { continue };
                if entry.is_dir() { continue; }
                let mut data = Vec::new();
                if entry.read_to_end(&mut data).is_err() { continue; }
                out.push(json!({"name": entry.name().to_string(), "bytes": data}));
            }
            Ok(out)
        }
        ArchiveKind::Gz => {
            let mut decoder = GzDecoder::new(bytes);
            let mut data = Vec::new();
            if decoder.read_to_end(&mut data).is_err() {
                return Ok(Vec::new());
            }
            let name = super::subtitle_archive_kind::gz_name(bytes).unwrap_or_else(|| "subtitle.srt".into());
            Ok(vec![json!({"name": name, "bytes": data})])
        }
        _ => Ok(Vec::new()),
    }
}

/// 对齐 `isJunkSubtitleKeyword`：残片括号、纯季集号、画质/音轨/标签剥离后不足 2 字符判垃圾。
pub fn is_junk_subtitle_keyword(keyword: &str) -> bool {
    let k = keyword.trim();
    if k.is_empty() { return true; }
    static BRACKETS: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"[\[\]【】()（）]").unwrap()
    });
    static SEASON_ONLY: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)^[Ss]\d{1,3}([Ee]\d{1,3})?$").unwrap()
    });
    static SE_EP: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)[Ss]\d{1,3}[Ee]\d{1,3}").unwrap()
    });
    static E_EP: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)\b[Ee]\d{1,3}\b").unwrap()
    });
    static QUALITY: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)(8k|4k|2160[pi]?|1080[pi]?|720[pi]?|576[pi]?|480[pi]?|web[-_.]?dl|web[-_.]?rip|blu[-_.]?ray|remux|bdrip|bdmv|hdtv|hdr10\+?|hdr|sdr|dolby|x\.?264|x\.?265|h\.?264|h\.?265|hevc|avc|10bit|8bit|aac|ac3|eac3|ddp?|dts|truehd|atmos|flac|opus|60fps|50fps|hq|hd|fhd|uhd|sd)").unwrap()
    });
    static NON_EP_NUM: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)(\d+(\.\d+)?\s*[GgMm][Bb]|\d{3,4}[pPiI]|\d+\s*[Bb]it|\d+\.\d+|\d+\s*[Ff][Pp][Ss])|(dts|truehd|atmos|dd\+?|eac3|ac3|aac|flac|opus)[-_.a-z0-9]*").unwrap()
    });
    static LABEL: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)(臻彩|真彩|原画|高码率|臻享|蓝光|超清|高清|标清|抢鲜|抢先|杜比视界|杜比|视界|HDR10?\+?|SDR|国语版|粤语版|中字版|未删减|完整版|加长版|修复版|修復版|国配|台配|国粤|英字|双语|中字)").unwrap()
    });
    static SEP: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"[\s._\-·/&+,:;|]+").unwrap()
    });
    static DIGIT_SEP: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"[\d\s._\-·/&+,:;|]+").unwrap()
    });
    if BRACKETS.is_match(k) || SEASON_ONLY.is_match(k) {
        return true;
    }
    let stripped = SEP.replace_all(
        &LABEL.replace_all(
            &NON_EP_NUM.replace_all(
                &QUALITY.replace_all(&E_EP.replace_all(&SE_EP.replace_all(k, " "), " "), " "),
                " "),
            " "),
        " ").to_string();
    if stripped == k { return false; }
    DIGIT_SEP.replace_all(&stripped, "").chars().count() < 2
}

fn ext_of(name: &str) -> String {
    name.rsplit('.').next().filter(|e| e.len() <= 6 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .map(|e| e.to_lowercase()).unwrap_or_default()
}

/// 对齐 `subtitleFromBytesAsync`：单字幕直接解码；归档解包后按字幕扩展名选候选。
pub fn subtitle_from_bytes_async(bytes: &[u8], file_name: &str, pick_first: bool) -> Result<Value, String> {
    let Some(kind) = detect_archive_kind(bytes) else {
        let text = decode_bytes(bytes);
        if text.trim().is_empty() {
            return Err("字幕内容为空或无法解码".into());
        }
        let single = json!({"name": file_name, "format": ext_of(file_name), "text": text});
        return Ok(json!({"file": single, "choices": [single]}));
    };
    let entries = extract_archive_entries(bytes)?;
    if entries.is_empty() {
        return Err(format!("{} 压缩包解压失败或包内无文件", kind.label()));
    }
    let mut choices = Vec::new();
    for entry in &entries {
        let name = s(entry, "name");
        let data: Vec<u8> = entry.get("bytes").and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect())
            .unwrap_or_default();
        let format = ext_of(name);
        if !matches!(format.as_str(), "srt" | "vtt" | "ass" | "ssa") {
            continue;
        }
        choices.push(json!({"name": name, "format": format, "text": decode_bytes(&data)}));
        if pick_first && !choices.is_empty() {
            break;
        }
    }
    if choices.is_empty() {
        return Err(format!("压缩包内未找到字幕文件（共 {} 个条目）", entries.len()));
    }
    Ok(json!({"file": choices[0], "choices": choices}))
}

/// 对齐 `subtitleProviderFromId` 与 `SubtitleProviderTypeX`。
pub fn subtitle_provider_from_id(id: Option<&str>) -> Option<&'static str> {
    match id.unwrap_or("").trim().to_lowercase().as_str() {
        "assrt" => Some("assrt"),
        "subtitlecat" => Some("subtitlecat"),
        _ => None,
    }
}

pub fn subtitle_provider_display_name(id: &str) -> &'static str {
    match subtitle_provider_from_id(Some(id)) {
        Some("assrt") => "assrt（伪射手，需 token）",
        Some("subtitlecat") => "SubtitleCat（免 token）",
        _ => "",
    }
}

fn norm_text(s: &str) -> String {
    s.to_lowercase().chars()
        .filter(|c| c.is_ascii_digit() || c.is_ascii_lowercase() || ('\u{4e00}'..='\u{9fff}').contains(c))
        .collect()
}

/// 对齐 `catRelevant`：归一化后关键词长度 ≥2 且命中结果名。
pub fn cat_relevant(name: &str, keywords: &[String]) -> bool {
    let n = norm_text(name);
    if n.is_empty() { return false; }
    keywords.iter().any(|k| {
        let kk = norm_text(k);
        kk.chars().count() >= 2 && n.contains(&kk)
    })
}

fn one_line(raw: &str, max_chars: usize) -> String {
    let clean = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    clean.chars().take(max_chars).collect()
}

/// 对齐 `parseDoubanReviews`：去重 + 评分/有用数/评论数归一。
pub fn parse_douban_reviews(root: &Value) -> Vec<Value> {
    let Some(rows) = root.get("reviews").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for raw in rows {
        if !raw.is_object() { continue; }
        let id = s(raw, "id").trim().to_string();
        let title = s(raw, "title").trim().to_string();
        if id.is_empty() || title.is_empty() || !seen.insert(id.clone()) { continue; }
        let rating = raw.get("rating").and_then(Value::as_object)
            .and_then(|m| m.get("value"))
            .map(|v| v.as_f64().or_else(|| v.as_i64().map(|x| x as f64)).unwrap_or(0.0));
        let author = raw.get("user").and_then(Value::as_object)
            .map(|u| u.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string()).unwrap_or_default();
        let as_i64 = |k: &str| raw.get(k).and_then(Value::as_i64).unwrap_or(0);
        out.push(json!({
            "id": id,
            "title": title,
            "abstract": one_line(s(raw, "abstract"), 220),
            "rating": rating,
            "useful": as_i64("useful_count"),
            "comments": as_i64("comments_count"),
            "author": author,
            "date": s(raw, "create_time").trim(),
        }));
    }
    out
}

fn as_bytes(q: &Value, key: &str) -> Vec<u8> {
    q.get(key).and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect())
        .unwrap_or_default()
}

pub fn handle(q: &Value) -> Value {
    let keywords: Vec<String> = arr(q, "keywords").iter().filter_map(Value::as_str).map(str::to_string).collect();
    match s(q, "action") {
        "extractArchiveEntries" => match extract_archive_entries(&as_bytes(q, "bytes")) {
            Ok(entries) => json!({"entries": entries}),
            Err(err) => json!({"error": err}),
        },
        "isJunkSubtitleKeyword" => json!({"junk": is_junk_subtitle_keyword(s(q, "keyword"))}),
        "subtitleFromBytesAsync" => match subtitle_from_bytes_async(&as_bytes(q, "bytes"), s(q, "fileName"), !q.get("pickFirst").and_then(Value::as_bool).map(|x| !x).unwrap_or(false)) {
            Ok(v) => v,
            Err(err) => json!({"error": err}),
        },
        "subtitleProviderFromId" => json!({"provider": subtitle_provider_from_id(q.get("id").and_then(Value::as_str))}),
        "subtitleProviderDisplayName" => json!({"displayName": subtitle_provider_display_name(s(q, "id"))}),
        "catRelevant" => json!({"relevant": cat_relevant(s(q, "name"), &keywords)}),
        "parseDoubanReviews" => json!({"reviews": parse_douban_reviews(q)}),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            for (name, data) in entries {
                w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
                w.write_all(data).unwrap();
            }
            w.finish().unwrap();
        }
        buf.into_inner()
    }

    #[test]
    fn junk_subtitle_keywords() {
        assert!(is_junk_subtitle_keyword(""));
        assert!(is_junk_subtitle_keyword("【L"));
        assert!(is_junk_subtitle_keyword("S01E02"));
        assert!(!is_junk_subtitle_keyword("Movie.2026.1080p.BluRay.x264"));
        assert!(is_junk_subtitle_keyword("1080p.BluRay.x264"));
        assert!(!is_junk_subtitle_keyword("1917"));
        assert!(!is_junk_subtitle_keyword("奥德赛"));
    }

    #[test]
    fn archive_and_subtitle_from_bytes() {
        let srt = b"1\n00:00:01,000 --> 00:00:02,000\nHello\n\n";
        let zipped = zip_bytes(&[("readme.txt", b"ignore"), ("movie.srt", srt)]);
        let entries = extract_archive_entries(&zipped).unwrap();
        assert_eq!(entries.len(), 2);
        let picked = subtitle_from_bytes_async(&zipped, "", true).unwrap();
        assert_eq!(picked["file"]["name"], "movie.srt");
        assert_eq!(picked["file"]["format"], "srt");
        assert!(subtitle_from_bytes_async(b"Rar!\x1a\x07\x00", "", true).is_err());
        assert_eq!(subtitle_provider_from_id(Some("SUBTITLECAT")), Some("subtitlecat"));
        assert_eq!(subtitle_provider_from_id(Some("other")), None);
    }

    #[test]
    fn cat_relevance_and_douban_reviews() {
        assert!(cat_relevant("奥德赛 2026 中字", &["奥德赛".into()]));
        assert!(!cat_relevant("Other", &["a".into()]));
        let root = json!({"reviews": [
            {"id": "r1", "title": "好看", "abstract": "  很\n棒  ", "rating": {"value": 8.5}, "useful_count": 12,
             "comments_count": 3, "user": {"name": "甲"}, "create_time": "2026-01-01"},
            {"id": "r1", "title": "重复"},
            {"id": "", "title": "无 id"}
        ]});
        let reviews = parse_douban_reviews(&root);
        assert_eq!(reviews.len(), 1);
        assert_eq!(reviews[0]["abstract"], "很 棒");
        assert_eq!(f(&reviews[0], "rating"), 8.5);
    }
}
