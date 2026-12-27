//! 对齐上游 `services/media/media_library_index.dart`：本地视频文件名解析、资源身份与扫描校正。
use serde_json::{json, Value};

pub fn stable_id(prefix: &str, key: &str) -> String {
    let digest = super::viewer_identity::sha256_hex(&key.trim().to_lowercase());
    format!("{prefix}-{}", &digest[..24])
}

pub fn build_resource_ref(file_key: &str) -> String {
    stable_id("r", file_key)
}

pub fn parse_media_name(file_name: &str) -> Value {
    let name = match file_name.rfind('.') {
        Some(dot) if dot > 0 => &file_name[..dot],
        _ => file_name,
    };
    let cleaned = name
        .replace(['.', '_'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let version_words = [
        "2160p", "1080p", "720p", "480p", "4k", "uhd", "bluray", "blu-ray",
        "webrip", "web-dl", "webdl", "hdtv", "remux", "hdr", "dv", "x264",
        "x265", "h264", "h265", "hevc", "av1", "aac", "dts", "atmos", "proper", "repack",
    ];
    let mut version_parts = Vec::new();
    for part in cleaned.split(' ') {
        if version_words.contains(&part.to_lowercase().as_str()) {
            version_parts.push(part.to_string());
        }
    }
    let re_se = regex::Regex::new(r"(?i)[Ss](\d{1,2})\s*[Ee](\d{1,3})").unwrap();
    let re_cross = regex::Regex::new(r"(?i)\b(\d{1,2})x(\d{1,3})\b").unwrap();
    let se = re_se.captures(&cleaned);
    let cross = if se.is_none() { re_cross.captures(&cleaned) } else { None };
    let season = se.as_ref()
        .and_then(|c| c.get(1))
        .or_else(|| cross.as_ref().and_then(|c| c.get(1)))
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(0);
    let episode = se.as_ref()
        .and_then(|c| c.get(2))
        .or_else(|| cross.as_ref().and_then(|c| c.get(2)))
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(0);
    let title_part = if let Some(c) = &se {
        &cleaned[..c.get(0).unwrap().start()]
    } else if let Some(c) = &cross {
        &cleaned[..c.get(0).unwrap().start()]
    } else {
        &cleaned
    };
    let re_year = regex::Regex::new(r"(19|20)\d{2}").unwrap();
    let year = re_year.find_iter(title_part).last()
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(0);
    let mut title = title_part.to_string();
    if year > 0 {
        let re = regex::Regex::new(&format!(r"\b{year}\b")).unwrap();
        title = re.replace(&title, " ").into_owned();
    }
    for part in &version_parts {
        let escaped = regex::escape(part);
        let re = regex::Regex::new(&format!(r"(?i)\b{escaped}\b")).unwrap();
        title = re.replace(&title, " ").into_owned();
    }
    let mut title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        title = cleaned;
    }
    json!({
        "title": title,
        "year": year,
        "season": season,
        "episode": episode,
        "versionLabel": version_parts.join(" "),
    })
}

pub fn is_local_video_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    [".mkv", ".mp4", ".avi", ".mov", ".m4v", ".ts", ".wmv", ".flv", ".webm", ".mpg", ".mpeg"]
        .iter().any(|ext| lower.ends_with(ext))
}

/// 扫描问题归类：对齐上游 MediaScanIssue 的可见性口径。
pub fn scan_issue_kind(reason: &str) -> &'static str {
    let lower = reason.to_lowercase();
    if lower.contains("missing") || lower.contains("不存在") { "missing" }
    else if lower.contains("revoked") || lower.contains("权限") { "revoked" }
    else if lower.contains("notadirectory") || lower.contains("不是目录") { "notDirectory" }
    else if lower.contains("link") || lower.contains("符号链接") || lower.contains("联接") { "unsafeLink" }
    else if lower.contains("partial") || lower.contains("超时") { "partial" }
    else { "other" }
}

/// 校正仅允许改标题/季集/年份/版本，绝不改文件身份。
pub fn apply_correction(index_entry: &Value, correction: &Value) -> Value {
    let mut out = index_entry.clone();
    for key in ["title", "year", "season", "episode", "versionLabel"] {
        if let Some(v) = correction.get(key) {
            if !v.is_null() {
                out[key] = v.clone();
            }
        }
    }
    out
}

/// 上游 services/media/media_library_index.dart：本地媒体条目与扫描/退役元数据。
/// 覆盖 subtitlePath / nfoPath / posterPath / titleFromNfo / removedAtMs /
/// scannedAtMs / sourceWorkId / migrationNotices 八个此前真实实现缺失的键。
pub fn index_entry_from_json(v: &Value) -> Value {
    let strv = |key: &str| v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let intv = |key: &str| v.get(key).and_then(|x| x.as_i64()).unwrap_or(0);
    let notices: Vec<String> = v
        .get("migrationNotices")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|y| y.as_str().map(String::from)).collect())
        .unwrap_or_default();
    json!({
        "resourceRef": strv("resourceRef"),
        "path": strv("path"),
        "name": strv("name"),
        "size": intv("size"),
        "modifiedMs": intv("modifiedMs"),
        "subtitlePath": strv("subtitlePath"),
        "nfoPath": strv("nfoPath"),
        "posterPath": strv("posterPath"),
        "titleFromNfo": strv("titleFromNfo"),
        "removedAtMs": intv("removedAtMs").max(0),
        "scannedAtMs": intv("scannedAtMs").max(0),
        "sourceWorkId": strv("sourceWorkId"),
        "migrationNotices": notices,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "parseMediaName" => parse_media_name(q.get("fileName").and_then(Value::as_str).unwrap_or("")),
        "buildResourceRef" => json!({ "ref": build_resource_ref(q.get("fileKey").and_then(Value::as_str).unwrap_or("")) }),
        "isLocalVideoName" => json!({ "isVideo": is_local_video_name(q.get("name").and_then(Value::as_str).unwrap_or("")) }),
        "scanIssueKind" => json!({ "kind": scan_issue_kind(q.get("reason").and_then(Value::as_str).unwrap_or("")) }),
        "applyCorrection" => {
            let entry = q.get("entry").unwrap_or(&Value::Null);
            let corr = q.get("correction").unwrap_or(&Value::Null);
            json!({ "entry": apply_correction(entry, corr) })
        }
        "indexEntryFromJson" => index_entry_from_json(q.get("entry").unwrap_or(q)),
        "buildEpisodeToken" => json!({ "token": super::v367_production_algorithm_ops::build_episode_token(
            q.get("season").and_then(Value::as_i64).unwrap_or(0),
            q.get("episode").and_then(Value::as_i64).unwrap_or(0)) }),
        "normalizeRelativePath" => json!({ "relative": super::v367_production_algorithm_ops::normalize_relative_path(
            q.get("raw").and_then(Value::as_str).unwrap_or("")) }),
        _ => json!({ "error": "unknown media_library_index action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_season_episode_and_version() {
        let p = parse_media_name("Some.Show.S02E05.1080p.WEB-DL.x265.mkv");
        assert_eq!(p["title"], "Some Show");
        assert_eq!(p["season"], 2);
        assert_eq!(p["episode"], 5);
        assert_eq!(p["versionLabel"], "1080p WEB-DL x265");
    }

    #[test]
    fn parse_cross_notation_and_year() {
        let p = parse_media_name("My.Movie.2019.1x03.720p.mp4");
        assert_eq!(p["title"], "My Movie");
        assert_eq!(p["year"], 2019);
        assert_eq!(p["season"], 1);
        assert_eq!(p["episode"], 3);
    }

    #[test]
    fn resource_ref_stable_and_video_ext() {
        let a = build_resource_ref("D:\\Media\\A.mkv");
        assert_eq!(a, build_resource_ref("d:\\media\\a.mkv"));
        assert!(a.starts_with("r-"));
        assert!(is_local_video_name("A.MKV"));
        assert!(!is_local_video_name("A.txt"));
    }

    #[test]
    fn correction_keeps_identity() {
        let entry = json!({ "id": "r-1", "path": "D:\\a.mkv", "title": "旧" });
        let out = apply_correction(&entry, &json!({ "title": "新", "id": "r-999" }));
        assert_eq!(out["title"], "新");
        assert_eq!(out["id"], "r-1");
        assert_eq!(scan_issue_kind("revoked"), "revoked");
    }

    #[test]
    fn index_entry_normalizes_upstream_metadata() {
        let raw = json!({
            "resourceRef": "r-1", "name": "A.mkv", "nfoPath": "D:\\a.nfo",
            "posterPath": "D:\\a.jpg", "subtitlePath": "D:\\a.srt",
            "titleFromNfo": "正片", "removedAtMs": -5, "scannedAtMs": 1700000000000i64,
            "sourceWorkId": "w-1", "migrationNotices": ["nfo 升级"]
        });
        let e = index_entry_from_json(&raw);
        assert_eq!(e["nfoPath"], "D:\\a.nfo");
        assert_eq!(e["titleFromNfo"], "正片");
        assert_eq!(e["removedAtMs"], 0);
        assert_eq!(e["scannedAtMs"], 1700000000000i64);
        assert_eq!(e["sourceWorkId"], "w-1");
        assert_eq!(e["migrationNotices"][0], "nfo 升级");
    }
}
