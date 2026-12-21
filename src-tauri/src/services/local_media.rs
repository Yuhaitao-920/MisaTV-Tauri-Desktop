//! 本地媒体库扫描（对齐上游 `services/media/local_media_service_io.dart`）。
//! 只扫描用户显式添加的目录，不移动/转码文件；播放走本地路径交给 mpv。

use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalMediaFile {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified_ms: i64,
    pub subtitle: String,
}

/// 与上游 `isLocalVideoFile` 同口径的常见视频容器扩展名。
pub const VIDEO_EXTENSIONS: [&str; 14] = [
    "mp4", "m4v", "mkv", "avi", "mov", "webm", "ts", "m2ts", "flv", "rmvb", "wmv", "mpg",
    "mpeg", "iso",
];

pub fn is_video_file(path: &str) -> bool {
    let lower = path.trim().to_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    VIDEO_EXTENSIONS.contains(&ext)
}

pub fn scan(dirs: Vec<String>, limit: usize) -> Vec<LocalMediaFile> {
    let mut out = Vec::new();
    for dir in dirs {
        if out.len() >= limit {
            break;
        }
        let path = std::path::Path::new(dir.trim());
        if !path.is_dir() {
            continue;
        }
        let mut stack = vec![path.to_path_buf()];
        while let Some(folder) = stack.pop() {
            let entries = match std::fs::read_dir(&folder) {
                Ok(e) => e,
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                if out.len() >= limit {
                    break;
                }
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
                let lower = name.to_lowercase();
                if lower.contains("@eadir") || lower.contains(".#") {
                    continue;
                }
                if !is_video_file(name) {
                    continue;
                }
                let meta = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);
                let subtitle = p
                    .parent()
                    .and_then(|x| x.file_name())
                    .and_then(|x| x.to_str())
                    .unwrap_or("")
                    .to_string();
                out.push(LocalMediaFile {
                    path: p.to_string_lossy().to_string(),
                    name: name.to_string(),
                    size: meta.len(),
                    modified_ms: modified,
                    subtitle,
                });
            }
        }
    }
    out.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_filter_matches_upstream() {
        assert!(is_video_file("Movie.MKV"));
        assert!(is_video_file("剧集/movie.ts"));
        assert!(!is_video_file("movie.txt"));
        assert!(!is_video_file("movie.mp4.part"));
    }
}
