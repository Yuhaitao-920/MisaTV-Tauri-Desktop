//! 视频下载路径与扩展名分配（对齐 `lib/services/download/video_download_io.dart` 顶部纯函数）。
//!
//! 下载目录复用「边播边缓存」的 `downloads/` 子目录；缓存池 LRU 跳过它，
//! 因而「清空播放缓存」不会误删已下载视频。同名追加 `(2)`，已存在的 `.part`
//! 也算占用，避免新任务续写坏旧半截文件。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn video_download_dir(cache_root: &str) -> String {
    let root = cache_root.trim();
    if root.is_empty() {
        return String::new();
    }
    format!("{root}/downloads")
}

pub fn video_download_extension(url: &str, fallback: &str) -> String {
    let path = url.split('?').next().unwrap_or(url).split('#').next().unwrap_or(url);
    let last = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let ext = last.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    if matches!(ext.as_str(), "mp4" | "m4v" | "mkv" | "mov" | "webm" | "flv" | "ts" | "avi" | "wmv" | "rmvb") {
        ext
    } else {
        fallback.to_string()
    }
}

pub fn download_extension_for_content_type(content_type: &str, fallback: &str) -> String {
    let value = content_type.to_ascii_lowercase();
    let value = value.split(';').next().unwrap_or("").trim().to_string();
    if value.contains("matroska") { "mkv".into() }
    else if value.contains("quicktime") { "mov".into() }
    else if value.contains("webm") { "webm".into() }
    else if value.contains("x-msvideo") || value.contains("avi") { "avi".into() }
    else if value.contains("x-flv") { "flv".into() }
    else if value.contains("mpegurl") || value.contains("mp2t") { fallback.into() }
    else if value.contains("mp4") || value.contains("m4v") { "mp4".into() }
    else { fallback.into() }
}

/// 与上游 `models/video_download.dart::sanitizeDownloadFileName` 1:1 对齐（v3.57 上游测试断言基准）。
pub fn sanitize_file_name(title: &str) -> String {
    super::v357_upstream_test_expectations_ops::sanitize_download_file_name(title)
}

/// 按已占用路径集合分配不覆盖的文件路径；`occupied` 同时包含目标文件与 `.part`。
pub fn allocate_path(dir: &str, title: &str, ext: &str, occupied: &[String]) -> String {
    let root = dir.trim();
    if root.is_empty() {
        return String::new();
    }
    let ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    let ext = if ext.is_empty() { "mp4" } else { ext.as_str() };
    let name = sanitize_file_name(title);
    let sep = if root.contains('\\') { '\\' } else { '/' };
    let mut candidate = format!("{root}{sep}{name}.{ext}");
    let mut index = 2;
    while occupied.iter().any(|p| p == &candidate || p == &format!("{candidate}.part")) {
        candidate = format!("{root}{sep}{name} ({index}).{ext}");
        index += 1;
    }
    candidate
}

/// 扫描下载目录的过滤与排序：跳过隐藏文件，按修改时间倒序，标记 `.part`。
pub fn scan_files(files: &[Value]) -> Value {
    let mut out: Vec<Value> = files
        .iter()
        .filter_map(|v| {
            let path = s(v, "path");
            let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
            if name.is_empty() || name.starts_with('.') {
                return None;
            }
            Some(json!({
                "path": path,
                "size": v.get("size").and_then(Value::as_i64).unwrap_or(0),
                "modifiedMs": v.get("modifiedMs").and_then(Value::as_i64).unwrap_or(0),
                "partial": name.ends_with(".part"),
            }))
        })
        .collect();
    out.sort_by(|a, b| b["modifiedMs"].as_i64().unwrap_or(0).cmp(&a["modifiedMs"].as_i64().unwrap_or(0)));
    json!({ "files": out, "count": out.len() })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "allocatePath",
    };
    match action {
        "videoDownloadDir" => json!({ "dir": video_download_dir(s(q, "cacheRoot")) }),
        "videoDownloadExtension" => json!({
            "extension": video_download_extension(s(q, "url"), s(q, "fallback"))
        }),
        "extensionForContentType" => json!({
            "extension": download_extension_for_content_type(s(q, "contentType"), s(q, "fallback"))
        }),
        "scanFiles" => scan_files(q.get("files").and_then(Value::as_array).unwrap_or(&Vec::new())),
        "videoDownloadStatusFromName" => json!({ "status": super::v367_production_algorithm_ops::video_download_status_from_name(s(q, "name")) }),
        _ => {
            let occupied: Vec<String> = q
                .get("occupied")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            let ext = if s(q, "extension").is_empty() {
                video_download_extension(s(q, "url"), "mp4")
            } else {
                s(q, "extension").to_string()
            };
            json!({ "path": allocate_path(s(q, "dir"), s(q, "title"), &ext, &occupied) })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_and_content_type() {
        assert_eq!(video_download_extension("https://a/b/movie.MKV?token=1", "mp4"), "mkv");
        assert_eq!(video_download_extension("https://a/b/play", "mp4"), "mp4");
        assert_eq!(download_extension_for_content_type("video/x-matroska; codecs=h264", "mp4"), "mkv");
        assert_eq!(download_extension_for_content_type("application/vnd.apple.mpegurl", "mp4"), "mp4");
        assert_eq!(download_extension_for_content_type("video/webm", "mp4"), "webm");
    }

    #[test]
    fn sanitize_file_name_matches_upstream_test_expectations() {
        assert_eq!(sanitize_file_name(" 名侦探柯南/第1集: 测试? "), "名侦探柯南_第1集_ 测试_");
        assert_eq!(sanitize_file_name("name..."), "name");
        assert_eq!(sanitize_file_name(" "), "video");
        assert_eq!(sanitize_file_name("a\u{0}b"), "a_b");
    }

    #[test]
    fn allocate_avoids_existing_part_and_scan_sorts() {
        let p = allocate_path("C:/cache/downloads", "片:名", "mp4", &[
            "C:/cache/downloads/片_名.mp4".into(),
            "C:/cache/downloads/片_名 (2).mp4.part".into(),
        ]);
        assert_eq!(p, "C:/cache/downloads/片_名 (3).mp4");
        assert_eq!(video_download_dir("C:/cache"), "C:/cache/downloads");
        let files = json!([
            { "path": "C:/d/.hidden.mp4", "size": 1, "modifiedMs": 9 },
            { "path": "C:/d/a.mp4", "size": 10, "modifiedMs": 1 },
            { "path": "C:/d/b.mp4.part", "size": 5, "modifiedMs": 5 }
        ]);
        let r = scan_files(files.as_array().unwrap());
        assert_eq!(r["count"], 2);
        assert_eq!(r["files"][0]["path"], "C:/d/b.mp4.part");
        assert_eq!(r["files"][0]["partial"], true);
    }
}
