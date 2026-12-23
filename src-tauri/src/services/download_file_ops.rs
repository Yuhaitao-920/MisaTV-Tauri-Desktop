//! 下载模块的本地文件操作（对齐上游 `services/download/download_file_ops_io.dart`）。
//!
//! 删除前先检查路径归属/链接/真实路径，绝不跟随符号链接或目录联接删除目标；
//! 查询磁盘可用空间时向上找到同一卷最近的现存父目录。
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadFsInfo {
    pub path: String,
    pub exists: bool,
    pub is_directory: bool,
    /// 本身是符号链接或目录联接（或解析后真实路径与规范路径不一致）。
    pub is_link: bool,
    pub real_path: String,
    pub size: u64,
    pub modified_ms: u64,
}

impl Default for DownloadFsInfo {
    fn default() -> Self {
        Self {
            path: String::new(),
            exists: false,
            is_directory: false,
            is_link: false,
            real_path: String::new(),
            size: 0,
            modified_ms: 0,
        }
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    let fold = |p: &Path| -> String {
        let mut s = p.to_string_lossy().replace('\\', "/");
        // Windows canonicalize 会返回 `\\?\C:\...` 长路径前缀，比较前先剥掉。
        #[cfg(windows)]
        {
            if s.starts_with("//?/") || s.starts_with("//./") {
                s = s[4..].to_string();
            }
            s = s.to_ascii_lowercase();
        }
        s
    };
    fold(a) == fold(b)
}

fn normalize_path(path: &str) -> PathBuf {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return PathBuf::new();
    }
    let p = PathBuf::from(trimmed);
    if p.is_absolute() {
        p
    } else {
        std::env::current_dir().map(|c| c.join(&p)).unwrap_or(p)
    }
}

/// 检查单个路径的文件系统信息（不跟随链接）。
pub fn inspect_download_path(path: &str) -> DownloadFsInfo {
    let normalized = normalize_path(path);
    if normalized.as_os_str().is_empty() {
        return DownloadFsInfo::default();
    }
    let meta = match std::fs::symlink_metadata(&normalized) {
        Ok(m) => m,
        Err(_) => return DownloadFsInfo {
            path: normalized.to_string_lossy().into_owned(),
            ..Default::default()
        },
    };
    let is_link_meta = meta.file_type().is_symlink();
    let is_dir = meta.file_type().is_dir();
    let real = std::fs::canonicalize(&normalized).unwrap_or_else(|_| normalized.clone());
    // Windows 目录联接可能表现为普通目录，但解析后的真实路径会不同。
    let is_link = is_link_meta || !same_path(&normalized, &real);
    let modified_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    DownloadFsInfo {
        path: normalized.to_string_lossy().into_owned(),
        exists: true,
        is_directory: is_dir,
        is_link,
        real_path: real.to_string_lossy().into_owned(),
        size: if is_dir { 0 } else { meta.len() },
        modified_ms,
    }
}

pub fn download_file_exists(path: &str) -> bool {
    !path.trim().is_empty() && Path::new(path.trim()).is_file()
}

pub fn download_file_length(path: &str) -> u64 {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return 0;
    }
    std::fs::metadata(trimmed).map(|m| m.len()).unwrap_or(0)
}

pub fn sha256_of_file(path: &str) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).map_err(|e| e.to_string())?;
    Ok(format!("{:x}", hasher.finalize()))
}

/// 删除普通文件（不跟随链接删除目标；只删链接本身或文件本身）。
pub fn delete_file_if_exists(path: &str) -> bool {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return false;
    }
    let meta = match std::fs::symlink_metadata(trimmed) {
        Ok(m) => m,
        Err(_) => return false,
    };
    if meta.file_type().is_dir() {
        return false;
    }
    std::fs::remove_file(trimmed).is_ok()
}

/// 原子写入 UTF-8 文本（先写 `.tmp` 再改名）；失败返回 false。
pub fn write_download_text(path: &str, content: &str) -> bool {
    let target = Path::new(path.trim());
    if target.as_os_str().is_empty() {
        return false;
    }
    if let Some(parent) = target.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    let tmp = PathBuf::from(format!("{path}.tmp"));
    if std::fs::write(&tmp, content.as_bytes()).is_err() {
        return false;
    }
    if target.exists() {
        let _ = std::fs::remove_file(target);
    }
    std::fs::rename(&tmp, target).is_ok()
}

pub fn read_download_text(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    std::fs::read_to_string(trimmed).unwrap_or_default()
}

/// 复制文件（用于缓存转离线时保留原条目直到校验通过）。
pub fn copy_file_verified(from: &str, to: &str) -> bool {
    let src = Path::new(from.trim());
    let dst = Path::new(to.trim());
    if !src.is_file() || dst.as_os_str().is_empty() {
        return false;
    }
    if let Some(parent) = dst.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    std::fs::copy(src, dst).is_ok()
}

/// 首次播放时缓存目录可能尚未创建，查询同一卷上最近的现存父目录。
#[cfg(windows)]
pub fn free_disk_bytes(dir: &str) -> Option<u64> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let mut folder = std::fs::canonicalize(dir.trim()).unwrap_or_else(|_| normalize_path(dir));
    while !folder.exists() {
        if !folder.pop() {
            return None;
        }
    }
    let wide: Vec<u16> = OsStr::new(&folder).encode_wide().chain(Some(0)).collect();
    let mut available = 0u64;
    // SAFETY: `wide` is NUL-terminated and `available` is a valid out-pointer.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            windows::core::PCWSTR(wide.as_ptr()),
            Some(&mut available as *mut u64),
            None,
            None,
        )
    };
    if ok.is_ok() { Some(available) } else { None }
}

#[cfg(not(windows))]
pub fn free_disk_bytes(_dir: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspect_nonexistent_returns_default() {
        let info = inspect_download_path("C:/__misatv_nonexistent__/a.mp4");
        assert!(!info.exists);
        assert_eq!(info.size, 0);
        assert!(!info.is_link);
    }

    #[test]
    fn text_write_read_and_delete() {
        let dir = std::env::temp_dir().join("misatv_dl_ops_test");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("a.txt");
        let s = p.to_string_lossy().into_owned();
        assert!(write_download_text(&s, "hello"));
        assert_eq!(read_download_text(&s), "hello");
        let info = inspect_download_path(&s);
        assert!(info.exists);
        assert_eq!(info.size, 5);
        assert!(!info.is_link);
        assert!(delete_file_if_exists(&s));
        assert!(!download_file_exists(&s));
        let _ = std::fs::remove_dir(&dir);
    }
}
