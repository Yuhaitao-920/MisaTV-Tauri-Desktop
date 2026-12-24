//! 安全 ZIP / TAR.GZ 解压（对齐上游 `lib/core/platform/archive_extract.dart`）。
//!
//! 不依赖系统 `tar.exe` / 7-Zip：ZIP 用 `zip` crate，TAR.GZ 用 `flate2` +
//! 标准 512 字节 TAR 头。所有条目都做 zip-slip 防护：拒绝绝对路径、盘符、
//! `..` 越界与符号链接/设备节点，只在受控目标目录内写普通文件与目录。

use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// 把条目名解析为受控目标目录内的安全路径；非法返回 `None`。
pub fn safe_join(target_dir: &Path, entry_name: &str) -> Option<PathBuf> {
    let name = entry_name.replace('\\', "/");
    if name.is_empty() || name.starts_with('/') || name.contains('\0') {
        return None;
    }
    if name.len() > 1 && name.as_bytes().get(1) == Some(&b':') {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    for part in name.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            if parts.pop().is_none() {
                return None;
            }
        } else {
            parts.push(part.to_string());
        }
    }
    let mut out = target_dir.to_path_buf();
    for part in parts {
        out.push(part);
    }
    if !out.starts_with(target_dir) {
        return None;
    }
    Some(out)
}

fn write_entry(target_dir: &Path, entry_name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let dest = safe_join(target_dir, entry_name).ok_or("unsafe archive entry path")?;
    if entry_name.replace('\\', "/").ends_with('/') {
        fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        return Ok(dest);
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&dest, bytes).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub fn extract_zip(zip_path: &Path, target_dir: &Path) -> Result<usize, String> {
    fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;
    let file = fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut count = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        write_entry(target_dir, &name, &bytes)?;
        count += 1;
    }
    Ok(count)
}

fn octal(field: &[u8]) -> Option<u64> {
    let s = std::str::from_utf8(field).ok()?.trim_matches(|c| c == '\0' || c == ' ');
    if s.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(s, 8).ok()
}

/// 解析标准 512 字节 TAR 块（不使用外部 tar crate）。
pub fn extract_tar_gz(tar_gz_path: &Path, target_dir: &Path) -> Result<usize, String> {
    fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;
    let compressed = fs::read(tar_gz_path).map_err(|e| e.to_string())?;
    let mut decoder = flate2::read::GzDecoder::new(compressed.as_slice());
    let mut tar = Vec::new();
    decoder.read_to_end(&mut tar).map_err(|e| e.to_string())?;
    let mut count = 0usize;
    let mut pos = 0usize;
    while pos + 512 <= tar.len() {
        let header = &tar[pos..pos + 512];
        if header.iter().all(|&b| b == 0) {
            break;
        }
        let name_raw = std::str::from_utf8(&header[..100]).unwrap_or("").trim_matches('\0');
        let prefix_raw = std::str::from_utf8(&header[345..500]).unwrap_or("").trim_matches('\0');
        let entry_name = if prefix_raw.is_empty() {
            name_raw.to_string()
        } else {
            format!("{prefix_raw}/{name_raw}")
        };
        let typeflag = header[156];
        let size = octal(&header[124..136]).ok_or("invalid tar size")? as usize;
        pos += 512;
        if pos + size > tar.len() {
            return Err("truncated tar archive".into());
        }
        // 拒绝符号链接 / 硬链接 / 设备节点，只写普通文件与目录。
        match typeflag {
            b'0' | b'\0' => {
                write_entry(target_dir, &entry_name, &tar[pos..pos + size])?;
                count += 1;
            }
            b'5' => {
                write_entry(target_dir, &entry_name, &[])?;
                count += 1;
            }
            b'x' | b'g' | b'L' | b'K' => {}
            _ => return Err(format!("unsupported tar entry type: {}", typeflag as char)),
        }
        pos += (size + 511) / 512 * 512;
    }
    Ok(count)
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    if action == "safeJoin" {
        let base = PathBuf::from(q.get("targetDir").and_then(Value::as_str).unwrap_or("."));
        let entry = q.get("entryName").and_then(Value::as_str).unwrap_or("");
        return match safe_join(&base, entry) {
            Some(p) => json!({ "ok": true, "path": p.to_string_lossy().to_string() }),
            None => json!({ "ok": false, "error": "unsafe archive entry path" }),
        };
    }
    let src = PathBuf::from(q.get("archivePath").and_then(Value::as_str).unwrap_or(""));
    let dest = PathBuf::from(q.get("targetDir").and_then(Value::as_str).unwrap_or(""));
    let result = match action {
        "extractZip" => extract_zip(&src, &dest),
        "extractTarGz" => extract_tar_gz(&src, &dest),
        _ => return json!({ "error": "unknown archive_extract action" }),
    };
    match result {
        Ok(count) => json!({ "ok": true, "extracted": count }),
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_join_blocks_slip() {
        let base = Path::new("C:/tmp/out");
        assert_eq!(safe_join(base, "a/b.txt"), Some(PathBuf::from("C:/tmp/out/a/b.txt")));
        assert_eq!(safe_join(base, "a/../b.txt"), Some(PathBuf::from("C:/tmp/out/b.txt")));
        assert_eq!(safe_join(base, "../escape.txt"), None);
        assert_eq!(safe_join(base, "/absolute.txt"), None);
        assert_eq!(safe_join(base, "C:/windows/x.txt"), None);
        assert_eq!(safe_join(base, "a\\..\\..\\x.txt"), None);
    }

    #[test]
    fn octal_tar_field() {
        assert_eq!(octal(b"0000644\0"), Some(0o644));
        assert_eq!(octal(b"        "), Some(0));
        assert_eq!(octal(b"not-octal"), None);
    }
}
