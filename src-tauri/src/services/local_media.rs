//! 本地媒体库扫描（对齐上游 `services/media/local_media_service_io.dart` +
//! `media_library_service.dart` 文件夹分组与随片字幕）。
//! 只扫描用户显式添加的目录，不移动/转码文件；播放走本地路径交给 mpv。

use std::collections::{HashMap, HashSet};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

/// 根状态（对齐上游 `MediaRootState` / `MediaRootProbe`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaRootStatus {
    pub root_key: String,
    pub path: String,
    /// readable / missing / revoked / notAuthorized / notDirectory
    pub state: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalMediaScanReport {
    pub files: Vec<LocalMediaFile>,
    pub roots: Vec<MediaRootStatus>,
    /// 任一子目录读失败或存在链接越界时置 true，索引器应保留上一索引。
    pub partial_failure: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    /// 授权根目录稳定键（对齐上游 `MediaLibraryIndex` 的 rootKey）。
    #[serde(default)]
    pub root_key: String,
    /// 相对授权根目录的规范路径（统一 '/'），跨根同相对路径绝不共用身份。
    #[serde(default)]
    pub relative_path: String,
    /// 稳定资源引用：`rootKey|relativePath`，用于连播列表移除与纠错精确作用。
    #[serde(default)]
    pub resource_id: String,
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

/// 上游 `LocalDirectoryScanSource._skipDirNames`：系统目录与回收站一律跳过。
pub fn is_skipped_dir(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "@eadir"
            | "#recycle"
            | "$recycle.bin"
            | "system volume information"
            | ".trash"
            | ".trashes"
            | ".git"
            | ".svn"
    ) || lower.starts_with(".#")
}

/// 判断目录项是否为符号链接 / Windows 目录联接（不跟随）。
pub fn is_link_entry(entry: &std::fs::DirEntry) -> bool {
    if let Ok(ft) = entry.file_type() {
        if ft.is_symlink() {
            return true;
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if let Ok(meta) = entry.metadata() {
            return meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0;
        }
    }
    false
}

/// 根状态探测（对齐上游 `probe()`）：在列文件前区分可读 / 不存在 / 权限撤销 / 非目录。
pub fn root_key_of(dir: &str) -> String {
    format!("dir:{}", dir.trim().replace('\\', "/").to_ascii_lowercase())
}

pub fn resource_id_of(root_key: &str, relative_path: &str) -> String {
    format!("{}|{}", root_key, relative_path.replace('\\', "/"))
}

pub fn probe_root(dir: &str) -> MediaRootStatus {
    let path = std::path::Path::new(dir.trim());
    let root_key = root_key_of(dir);
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) => {
            let (state, message) = if e.kind() == std::io::ErrorKind::NotFound {
                ("missing", "目录不存在")
            } else if e.kind() == std::io::ErrorKind::PermissionDenied {
                ("revoked", "目录访问权限被撤销")
            } else {
                ("revoked", "目录不可读")
            };
            return MediaRootStatus { root_key, path: dir.trim().to_string(), state: state.into(), message: message.into() };
        }
    };
    if !meta.is_dir() {
        return MediaRootStatus {
            root_key,
            path: dir.trim().to_string(),
            state: "notDirectory".into(),
            message: "所选路径不是目录".into(),
        };
    }
    match std::fs::read_dir(path) {
        Ok(_) => MediaRootStatus {
            root_key,
            path: dir.trim().to_string(),
            state: "readable".into(),
            message: String::new(),
        },
        Err(_) => MediaRootStatus {
            root_key,
            path: dir.trim().to_string(),
            state: "revoked".into(),
            message: "目录访问权限被撤销".into(),
        },
    }
}

fn is_within(root: &std::path::Path, candidate: &std::path::Path) -> bool {
    candidate.starts_with(root)
}

/// 带根状态、链接守卫与部分失败报告的扫描（对齐 `LocalDirectoryScanSource`）。
pub fn scan_report(dirs: Vec<String>, limit: usize, excluded: &HashSet<String>) -> LocalMediaScanReport {
    let mut out = Vec::new();
    let mut roots = Vec::new();
    let mut partial_failure = false;
    for dir in dirs {
        if out.len() >= limit {
            break;
        }
        let trimmed = dir.trim();
        let status = probe_root(trimmed);
        if status.state != "readable" {
            roots.push(status);
            partial_failure = true;
            continue;
        }
        roots.push(status);
        let path = std::path::Path::new(trimmed);
        let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let mut stack = vec![canonical.clone()];
        while let Some(folder) = stack.pop() {
            // 安全边界：任何越出所选根目录的项一律拒绝，不跟随符号链接 / 目录联接。
            if !is_within(&canonical, &folder) {
                partial_failure = true;
                continue;
            }
            let entries = match std::fs::read_dir(&folder) {
                Ok(e) => e,
                Err(_) => {
                    partial_failure = true;
                    continue;
                }
            };
            let mut sub_names = Vec::new();
            let mut video_entries = Vec::new();
            let mut entries_failed = false;
            for entry in entries {
                let entry = match entry {
                    Ok(e) => e,
                    Err(_) => {
                        entries_failed = true;
                        continue;
                    }
                };
                if is_link_entry(&entry) {
                    continue;
                }
                let p = entry.path();
                let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
                let lower = name.to_ascii_lowercase();
                if lower.contains("@eadir") || is_skipped_dir(name) {
                    continue;
                }
                let ft = match entry.file_type() {
                    Ok(ft) => ft,
                    Err(_) => {
                        entries_failed = true;
                        continue;
                    }
                };
                if ft.is_dir() {
                    stack.push(p);
                    continue;
                }
                if ft.is_file() {
                    if super::subtitle_sidecar_rules::SubtitleSidecar::extension(name).is_some() {
                        sub_names.push(name.to_string());
                    } else if is_video_file(name) {
                        video_entries.push(entry);
                    }
                }
            }
            if entries_failed {
                partial_failure = true;
            }
            for entry in video_entries {
                if out.len() >= limit {
                    break;
                }
                let p = entry.path();
                let canonical_file = match std::fs::canonicalize(&p) {
                    Ok(c) => c,
                    Err(_) => {
                        partial_failure = true;
                        continue;
                    }
                };
                if !is_within(&canonical, &canonical_file) || is_link_entry(&entry) {
                    continue;
                }
                let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string();
                let meta = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => {
                        partial_failure = true;
                        continue;
                    }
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
                // 稳定身份 = 根目录稳定 id + 规范相对路径；绝对路径只留在索引内供宿主解析。
                let root_key = root_key_of(trimmed);
                let relative = canonical_file
                    .strip_prefix(&canonical)
                    .unwrap_or(std::path::Path::new(&name));
                let relative_path = relative.to_string_lossy().replace('\\', "/");
                let resource_id = resource_id_of(&root_key, &relative_path);
                out.push(LocalMediaFile {
                    path: path_str.clone(),
                    name: name.clone(),
                    size: meta.len(),
                    modified_ms: modified,
                    folder: folder_name(&folder),
                    sidecars: sidecars.into_iter().map(|s| s.name).collect(),
                    excluded: excluded.contains(&path_str) || excluded.contains(&resource_id),
                    subtitle: folder_name(&folder),
                    root_key,
                    relative_path,
                    resource_id,
                });
            }
        }
    }
    out.sort_by(|a, b| compare_natural(&a.folder, &b.folder)
        .then_with(|| compare_natural(&a.name, &b.name)));
    LocalMediaScanReport { files: out, roots, partial_failure }
}

pub fn scan(dirs: Vec<String>, limit: usize) -> Vec<LocalMediaFile> {
    scan_report(dirs, limit, &HashSet::new()).files
}

pub fn scan_with_excluded(dirs: Vec<String>, limit: usize, excluded: &HashSet<String>) -> Vec<LocalMediaFile> {
    scan_report(dirs, limit, excluded).files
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
    toggle_excluded_resource(excluded, path, "")
}

/// 按稳定资源引用精确作用；同相对路径的两个授权根不会互相影响。
/// 兼容旧数据里以绝对路径保存的移出记录。
pub fn toggle_excluded_resource(excluded: &[String], path: &str, resource_id: &str) -> Vec<String> {
    let mut set: HashSet<String> = excluded.iter().cloned().collect();
    let key = if !resource_id.trim().is_empty() {
        resource_id.trim().to_string()
    } else {
        path.trim().to_string()
    };
    let mut removed = set.remove(&key);
    if !removed && key != path.trim() {
        removed = set.remove(path.trim());
    }
    if !removed {
        set.insert(key);
    }
    let mut out: Vec<String> = set.into_iter().collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_system_and_recycle_dirs() {
        for name in [
            "@eadir", "#recycle", "$Recycle.Bin", "System Volume Information",
            ".Trash", ".trashes", ".git", ".svn", ".#tmp",
        ] {
            assert!(is_skipped_dir(name), "should skip {name}");
        }
        assert!(!is_skipped_dir("Season 1"));
        assert_eq!(probe_root("Z:\\definitely-missing-misatv-dir").state, "missing");
    }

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
            root_key: "dir:d:\\movies".into(), relative_path: format!("{folder}/{name}"),
            resource_id: format!("dir:d:\\movies|{folder}/{name}"),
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
