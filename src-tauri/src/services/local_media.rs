//! 本地媒体库扫描（对齐上游 `services/media/local_media_service_io.dart` +
//! `media_library_service.dart` 文件夹分组与随片字幕）。
//! 只扫描用户显式添加的目录，不移动/转码文件；播放走本地路径交给 mpv。

use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalMediaFile {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified_ms: i64,
    /// 所在文件夹名（供上游风格按文件夹分组展示）。
    #[serde(default)]
    pub folder: String,
    /// 同目录精确匹配的随片字幕文件名（按简体优先排序）。
    #[serde(default)]
    pub sidecars: Vec<String>,
    /// 是否已从同目录连播列表移出（对齐 upstream excludedFromPlaylist）。
    #[serde(default)]
    pub excluded: bool,
    #[serde(default)]
    pub subtitle: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalFolderGroup {
    pub folder: String,
    pub root_key: String,
    pub files: Vec<LocalMediaFile>,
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

/// 归一化文件夹键（Windows 反斜杠统一为 '/'，供分组与播放列表比较）。
pub fn folder_of(path: &str) -> String {
    let unix = path.replace('\\', "/");
    unix.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default()
}

pub fn folder_name(path: &str) -> String {
    let unix = path.replace('\\', "/");
    unix.rsplit('/').next().unwrap_or("").to_string()
}

pub fn file_name(path: &str) -> String {
    folder_name(path)
}

/// 自然排序：片段2 排在 片段10 前（对齐上游 compareNatural）。
pub fn compare_natural(a: &str, b: &str) -> std::cmp::Ordering {
    let x = a.to_lowercase();
    let y = b.to_lowercase();
    let mut ai = x.char_indices().peekable();
    let mut bi = y.char_indices().peekable();
    loop {
        match (ai.peek().copied(), bi.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some((ia, ca)), Some((ib, cb))) => {
                if ca.is_ascii_digit() && cb.is_ascii_digit() {
                    let na = x[ia..].chars().take_while(char::is_ascii_digit).collect::<String>();
                    let nb = y[ib..].chars().take_while(char::is_ascii_digit).collect::<String>();
                    let ord = na.trim_start_matches('0').len().cmp(&nb.trim_start_matches('0').len())
                        .then_with(|| na.cmp(&nb));
                    if ord != std::cmp::Ordering::Equal { return ord; }
                    for _ in 0..na.len() { ai.next(); }
                    for _ in 0..nb.len() { bi.next(); }
                } else {
                    let ord = ca.cmp(&cb);
                    if ord != std::cmp::Ordering::Equal { return ord; }
                    ai.next(); bi.next();
                }
            }
        }
    }
}

pub fn scan(dirs: Vec<String>, limit: usize) -> Vec<LocalMediaFile> {
    scan_with_excluded(dirs, limit, &HashSet::new())
}

pub fn scan_with_excluded(dirs: Vec<String>, limit: usize, excluded: &HashSet<String>) -> Vec<LocalMediaFile> {
    let mut out = Vec::new();
    for dir in dirs {
        if out.len() >= limit { break; }
        let path = std::path::Path::new(dir.trim());
        if !path.is_dir() { continue; }
        let mut stack = vec![path.to_path_buf()];
        while let Some(folder) = stack.pop() {
            let entries = match std::fs::read_dir(&folder) {
                Ok(e) => e,
                Err(_) => continue,
            };
            let mut sub_names = Vec::new();
            let mut video_entries = Vec::new();
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
                let lower = name.to_lowercase();
                if lower.contains("@eadir") || lower.contains(".#") { continue; }
                if super::subtitle_sidecar_rules::SubtitleSidecar::extension(name).is_some() {
                    sub_names.push(name.to_string());
                } else if is_video_file(name) {
                    video_entries.push(entry);
                }
            }
            for entry in video_entries {
                if out.len() >= limit { break; }
                let p = entry.path();
                let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string();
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
                let path_str = p.to_string_lossy().to_string();
                let folder = folder_of(&path_str);
                let mut sidecars: Vec<super::subtitle_sidecar_rules::SubtitleSidecar> = sub_names.iter()
                    .filter(|sub| super::subtitle_sidecar_rules::SubtitleSidecar::matches(&name, sub))
                    .map(|sub| super::subtitle_sidecar_rules::SubtitleSidecar::new(sub.clone(), ""))
                    .collect();
                super::subtitle_sidecar_rules::SubtitleSidecar::sort_tracks(&mut sidecars);
                out.push(LocalMediaFile {
                    path: path_str.clone(),
                    name: name.clone(),
                    size: meta.len(),
                    modified_ms: modified,
                    folder: folder_name(&folder),
                    sidecars: sidecars.into_iter().map(|s| s.name).collect(),
                    excluded: excluded.contains(&path_str),
                    subtitle: folder_name(&folder),
                });
            }
        }
    }
    out.sort_by(|a, b| compare_natural(&a.folder, &b.folder)
        .then_with(|| compare_natural(&a.name, &b.name)));
    out
}

/// 按 (rootKey, folder) 分组，组内按自然文件名排序（对齐 upstream MediaLibraryController.folders）。
pub fn group_folders(files: &[LocalMediaFile]) -> Vec<LocalFolderGroup> {
    let mut groups: HashMap<(String, String), Vec<LocalMediaFile>> = HashMap::new();
    for f in files {
        let key = (folder_of(&f.path), f.folder.clone());
        groups.entry(key).or_default().push(f.clone());
    }
    let mut out: Vec<LocalFolderGroup> = groups.into_iter().map(|((root, name), mut list)| {
        list.sort_by(|a, b| compare_natural(&a.name, &b.name));
        LocalFolderGroup { folder: name, root_key: root, files: list }
    }).collect();
    out.sort_by(|a, b| compare_natural(&a.root_key, &b.root_key));
    out
}

/// 同文件夹连播列表：自然文件名排序、排除已移出播放列表的条目。
pub fn playlist_for<'a>(files: &'a [LocalMediaFile], selected: &'a LocalMediaFile) -> Vec<&'a LocalMediaFile> {
    if selected.excluded { return vec![selected]; }
    let root = folder_of(&selected.path);
    let mut list: Vec<&'a LocalMediaFile> = files.iter()
        .filter(|f| folder_of(&f.path) == root && !f.excluded)
        .collect();
    list.sort_by(|a, b| compare_natural(&a.name, &b.name));
    list
}

/// 加入 / 移出同目录连播列表（对齐 upstream togglePlaylist）。
pub fn toggle_excluded(excluded: &[String], path: &str) -> Vec<String> {
    let mut set: HashSet<String> = excluded.iter().cloned().collect();
    if !set.remove(path) {
        set.insert(path.to_string());
    }
    let mut out: Vec<String> = set.into_iter().collect();
    out.sort();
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

    #[test]
    fn natural_order_and_folder_grouping() {
        assert_eq!(compare_natural("片段2.mp4", "片段10.mp4"), std::cmp::Ordering::Less);
        let mk = |folder: &str, name: &str| LocalMediaFile {
            path: format!("D:\\Movies\\{folder}\\{name}"),
            name: name.into(), size: 1, modified_ms: 0,
            folder: folder.into(), sidecars: vec![], excluded: false, subtitle: folder.into(),
        };
        let files = vec![
            mk("Season 1", "片段10.mp4"),
            mk("Season 1", "片段2.mp4"),
            mk("Other", "电影.mkv"),
        ];
        let groups = group_folders(&files);
        assert_eq!(groups.len(), 2);
        let s1 = groups.iter().find(|g| g.folder == "Season 1").unwrap();
        assert_eq!(s1.files[0].name, "片段2.mp4");
        let list = playlist_for(&files, &files[1]);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn toggle_excluded_updates_folder_playlist() {
        let excluded = toggle_excluded(&[], "D:\\a\\b.mp4");
        assert_eq!(excluded, vec!["D:\\a\\b.mp4"]);
        assert!(toggle_excluded(&excluded, "D:\\a\\b.mp4").is_empty());
    }
}
