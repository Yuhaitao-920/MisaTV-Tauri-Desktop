//! 字幕压缩包识别与解压，对齐上游 `lib/services/subtitle/archive.dart`
//! （ZIP / GZ / RAR / 7Z / BZ2 五类魔数、GZ FNAME、64MB 单条目上限、中文错误）。
//!
//! ZIP / GZ 由 `subtitle.rs` 内置的 `zip` / `flate2` 处理；RAR / 7Z / BZ2
//! 在本模块探测 Windows 上实际可用的外部解压器（7-Zip / WinRAR / bsdtar），
//! 解压到系统临时目录后只挑字幕文本条目；不可用时给出明确中文原因，
//! 不再出现「下载内容不是可识别的字幕文件」这种误导性报错。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_ENTRY_BYTES: u64 = 64 << 20;
static SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    Gz,
    Rar,
    SevenZip,
    Bz2,
}

impl ArchiveKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Zip => "ZIP",
            Self::Gz => "GZ",
            Self::Rar => "RAR",
            Self::SevenZip => "7Z",
            Self::Bz2 => "BZ2",
        }
    }

    pub fn needs_external(self) -> bool {
        !matches!(self, Self::Zip | Self::Gz)
    }
}

/// 魔数识别（允许短字节数组，非归档返回 None）。
pub fn detect_archive_kind(bytes: &[u8]) -> Option<ArchiveKind> {
    if bytes.len() < 2 {
        return None;
    }
    if bytes.len() >= 4 && bytes[..4] == [0x52, 0x61, 0x72, 0x21] {
        return Some(ArchiveKind::Rar);
    }
    if bytes[0] == 0x50 && bytes[1] == 0x4b {
        return Some(ArchiveKind::Zip);
    }
    if bytes[0] == 0x1f && bytes[1] == 0x8b {
        return Some(ArchiveKind::Gz);
    }
    if bytes.len() >= 6 && bytes[..6] == [0x37, 0x7a, 0xbc, 0xaf, 0x27, 0x1c] {
        return Some(ArchiveKind::SevenZip);
    }
    if bytes.len() >= 3 && bytes[..3] == [0x42, 0x5a, 0x68] {
        return Some(ArchiveKind::Bz2);
    }
    None
}

/// gzip 头 FNAME 字段（FLG bit3；偏移 10 起，0 结尾）。
pub fn gz_name(buf: &[u8]) -> Option<String> {
    if buf.len() < 11 || (buf[3] & 0x08) == 0 {
        return None;
    }
    let mut end = 10;
    while end < buf.len() && buf[end] != 0 {
        end += 1;
    }
    if end <= 10 {
        return None;
    }
    let raw = String::from_utf8_lossy(&buf[10..end]);
    let name = raw.replace('\\', "/").rsplit('/').next().unwrap_or("").to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// 字幕扩展名白名单（与上游 `pick_entry.dart::_extScore` 一致）。
fn is_subtitle_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".srt", ".ass", ".ssa", ".vtt", ".sub"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

fn is_noise_entry(name: &str) -> bool {
    let p = name.replace('\\', "/");
    let lower = p.to_ascii_lowercase();
    if p.trim().is_empty() || p.ends_with('/') {
        return true;
    }
    if lower.contains("__macosx/") {
        return true;
    }
    let base = lower.rsplit('/').next().unwrap_or("");
    if base.starts_with('.') {
        return true;
    }
    matches!(
        base,
        "readme.txt" | "readme.md" | "readme" | "nfo" | "sfv" | "md5" | "url" | "ini" | ".ds_store"
    ) || base.ends_with(".nfo")
        || base.ends_with(".sfv")
        || base.ends_with(".md5")
        || base.ends_with(".url")
        || base.ends_with(".ini")
}

struct ExternalTool {
    program: PathBuf,
    kind: ToolKind,
}

#[derive(Clone, Copy)]
enum ToolKind {
    SevenZip,
    Unrar,
    Bsdtar,
}

fn program_candidates(names: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for name in names {
        out.push(PathBuf::from(name));
        if cfg!(windows) {
            for dir in [
                r"C:\Program Files\7-Zip",
                r"C:\Program Files (x86)\7-Zip",
                r"C:\Program Files\WinRAR",
                r"C:\Program Files (x86)\WinRAR",
                r"C:\Windows\System32",
            ] {
                out.push(PathBuf::from(dir).join(name));
            }
        }
    }
    out
}

fn find_tool(kind: ToolKind) -> Option<ExternalTool> {
    let names: &[&str] = match kind {
        ToolKind::SevenZip => &["7z.exe", "7z", "7za.exe", "7za"],
        ToolKind::Unrar => &["UnRAR.exe", "unrar"],
        ToolKind::Bsdtar => &["tar.exe", "tar"],
    };
    for candidate in program_candidates(names) {
        if let Ok(out) = Command::new(&candidate).arg("--help").output() {
            if out.status.success() || !out.stderr.is_empty() || !out.stdout.is_empty() {
                return Some(ExternalTool { program: candidate, kind });
            }
        }
    }
    None
}

fn short_err(e: impl std::fmt::Display) -> String {
    let text = e.to_string().split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= 120 {
        text
    } else {
        format!("{}…", text.chars().take(120).collect::<String>())
    }
}

fn collect_subtitle_files(dir: &Path, depth: usize, out: &mut Vec<(String, String)>) {
    if depth > 4 || out.len() >= 12 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        let Ok(meta) = fs::metadata(&path) else { continue };
        if meta.is_dir() {
            collect_subtitle_files(&path, depth + 1, out);
            continue;
        }
        if meta.len() > MAX_ENTRY_BYTES || meta.len() < 32 {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if is_noise_entry(&name) || !is_subtitle_file(&name) {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else { continue };
        let text = String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string();
        if text.trim().is_empty() {
            continue;
        }
        out.push((name, text));
        if out.len() >= 12 {
            break;
        }
    }
}

/// 用外部工具解出 RAR / 7Z / BZ2 内的字幕文本条目。
///
/// 返回 `(条目名, 文本)` 列表；没有可用解压器或解压失败时返回可操作的中文错误。
pub fn extract_external_archive(
    name_hint: &str,
    bytes: &[u8],
) -> Result<Vec<(String, String)>, String> {
    let kind = detect_archive_kind(bytes)
        .ok_or_else(|| "不是可识别的字幕压缩包".to_string())?;
    if !kind.needs_external() {
        return Err(format!("{} 由内置解压器处理", kind.label()));
    }
    let tool = if kind == ArchiveKind::Rar {
        find_tool(ToolKind::SevenZip)
            .or_else(|| find_tool(ToolKind::Unrar))
            .or_else(|| find_tool(ToolKind::Bsdtar))
    } else {
        find_tool(ToolKind::SevenZip).or_else(|| find_tool(ToolKind::Bsdtar))
    };
    let Some(tool) = tool else {
        return Err(format!(
            "{} 字幕包需要本机安装 7-Zip / WinRAR 才能解压（当前未检测到解压器），请安装后重试或手动解压字幕文件",
            kind.label()
        ));
    };

    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let id = format!("misatv_sub_{}_{}", std::process::id(), seq);
    let work = std::env::temp_dir().join(&id);
    let out_dir = work.join("out");
    let _ = fs::create_dir_all(&out_dir);
    let ext = match kind {
        ArchiveKind::Rar => "rar",
        ArchiveKind::SevenZip => "7z",
        ArchiveKind::Bz2 => "bz2",
        _ => "bin",
    };
    let archive_path = work.join(format!("package.{ext}"));
    let result = (|| -> Result<Vec<(String, String)>, String> {
        fs::write(&archive_path, bytes)
            .map_err(|e| format!("写入临时字幕包失败：{}", short_err(e)))?;
        let status = match tool.kind {
            ToolKind::SevenZip => Command::new(&tool.program)
                .args(["x", "-y", "-p-", "-o"])
                .arg(&out_dir)
                .arg(&archive_path)
                .status(),
            ToolKind::Unrar => Command::new(&tool.program)
                .args(["x", "-y", "-p-"])
                .arg(&archive_path)
                .arg(&out_dir)
                .status(),
            ToolKind::Bsdtar => Command::new(&tool.program)
                .args(["-xf"])
                .arg(&archive_path)
                .arg("-C")
                .arg(&out_dir)
                .status(),
        }
        .map_err(|e| format!("{} 解压调用失败：{}", kind.label(), short_err(e)))?;
        if !status.success() {
            return Err(format!(
                "{} 字幕包解压失败（含密码或文件损坏）：{}",
                kind.label(),
                name_hint
            ));
        }
        let mut out = Vec::new();
        collect_subtitle_files(&out_dir, 0, &mut out);
        if out.is_empty() {
            return Err(format!("{} 压缩包内未找到可用字幕文件", kind.label()));
        }
        Ok(out)
    })();
    let _ = fs::remove_dir_all(&work);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_all_five_archive_kinds() {
        assert_eq!(detect_archive_kind(b"PK\x03\x04rest"), Some(ArchiveKind::Zip));
        assert_eq!(detect_archive_kind(b"\x1f\x8b\x08"), Some(ArchiveKind::Gz));
        assert_eq!(detect_archive_kind(b"Rar!\x1a\x07"), Some(ArchiveKind::Rar));
        assert_eq!(detect_archive_kind(b"7z\xbc\xaf\x27\x1c"), Some(ArchiveKind::SevenZip));
        assert_eq!(detect_archive_kind(b"BZh9..."), Some(ArchiveKind::Bz2));
        assert_eq!(detect_archive_kind(b"plain text"), None);
        assert_eq!(detect_archive_kind(b"P"), None);
    }

    #[test]
    fn gz_name_reads_fname() {
        let mut buf = vec![0x1f, 0x8b, 0x08, 0x08, 0, 0, 0, 0, 0, 0];
        buf.extend_from_slice(b"dir/a.zh.srt\0");
        assert_eq!(gz_name(&buf).as_deref(), Some("a.zh.srt"));
        assert_eq!(gz_name(&[0x1f, 0x8b, 0x08, 0x00]), None);
    }

    #[test]
    fn noise_entries_are_filtered() {
        assert!(is_noise_entry("__MACOSX/._a.srt"));
        assert!(is_noise_entry("readme.txt"));
        assert!(is_noise_entry("a.nfo"));
        assert!(!is_noise_entry("sub/人性本兽.chs.srt"));
        assert!(is_subtitle_file("a.ASS"));
        assert!(!is_subtitle_file("a.mp4"));
    }
}
