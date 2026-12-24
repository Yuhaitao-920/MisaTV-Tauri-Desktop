//! 本地订阅/蜘蛛/包导入托管副本（对齐上游
//! `services/local_import_service_io.dart`）。
//!
//! 关键约束：
//! - 所有本地内容复制到应用数据目录后再使用，原文件移动/删除不影响已导入源；
//! - `.py` / `.js` 站点 key 为 `<ext>_<safeName>_<md5>`，重复导入同一内容更新原站点；
//! - 只接收用户明确选中的独立脚本，目录/ZIP 中的辅助 JS 不自动注册；
//! - 导入包目录时优先找订阅 JSON，只有 `.py` 文件时自动生成含这些源的配置；
//! - 拒绝路径穿越与符号链接，安全文件名只允许字母数字与 `-_.`。

use std::fs;
use std::path::{Path, PathBuf};


use serde_json::{json, Value};

const ALLOWED_EXTENSIONS: &[&str] = &[
    ".py", ".js", ".jar", ".json", ".txt", ".m3u", ".m3u8",
    ".png", ".jpg", ".jpeg", ".webp", ".gif", ".ico",
];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn safe_name(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches(|c| c == '_' || c == '.');
    if trimmed.is_empty() { "unnamed".to_string() } else { trimmed.to_string() }
}

pub fn managed_dir(data_dir: &str, kind: &str) -> PathBuf {
    Path::new(data_dir).join("local_import").join(safe_name(kind))
}

pub fn md5_hex(bytes: &[u8]) -> String {
    format!("{:x}", md5::compute(bytes))
}

pub fn file_url(path: &str) -> String {
    let p = path.replace('\\', "/");
    let encoded = p.replace('%', "%25").replace(' ', "%20").replace('#', "%23").replace('?', "%3F");
    format!("file:///{encoded}")
}

pub fn rewrite_local_paths(text: &str, base_dir: &str) -> String {
    let base = base_dir.replace('\\', "/");
    text.replace("./", &format!("{base}/"))
}

pub fn from_json_file(path: &str) -> Result<Value, String> {
    let p = Path::new(path);
    if !p.is_file() { return Err(format!("文件不存在：{path}")); }
    let text = fs::read_to_string(p).map_err(|e| e.to_string())?;
    let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let base_dir = p.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(json!({ "name": name, "text": rewrite_local_paths(&text, &base_dir) }))
}

pub fn script_sites(data_dir: &str, paths: &[String], extension: &str) -> Result<Vec<Value>, String> {
    let ext = format!(".{}", extension.trim_start_matches('.'));
    if ext != ".py" && ext != ".js" {
        return Err("仅支持 .py 或 .js 脚本".into());
    }
    let root = managed_dir(data_dir, &format!("local_{extension}"));
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut sites = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for path in paths {
        let src = Path::new(path);
        if !src.is_file() { continue; }
        if src.extension().map(|e| format!(".{}", e.to_string_lossy()).to_ascii_lowercase()).as_deref() != Some(ext.as_str()) {
            continue;
        }
        let bytes = fs::read(src).map_err(|e| e.to_string())?;
        if bytes.is_empty() { continue; }
        let base = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let safe = safe_name(&base);
        let digest = md5_hex(&bytes);
        let key = format!("{extension}_{safe}_{digest}");
        if !seen.insert(key.clone()) { continue; }
        let target = root.join(format!("{safe}_{digest}{ext}"));
        if !target.exists() {
            fs::copy(src, &target).map_err(|e| e.to_string())?;
        }
        sites.push(json!({
            "key": key,
            "name": base,
            "type": 3,
            "api": file_url(&target.to_string_lossy()),
        }));
    }
    if sites.is_empty() {
        return Err(format!("没有可导入的 {ext} 文件"));
    }
    Ok(sites)
}

pub fn from_py_file(data_dir: &str, path: &str) -> Result<Value, String> {
    let sites = script_sites(data_dir, &[path.to_string()], "py")?;
    let name = sites[0]["name"].as_str().unwrap_or("").to_string();
    Ok(json!({ "name": name, "text": serde_json::to_string_pretty(&json!({ "sites": sites })).unwrap_or_default() }))
}

pub fn find_subscription_json(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut candidates: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.is_file() && p.extension().map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false))
        .collect();
    candidates.sort();
    for p in &candidates {
        let text = fs::read_to_string(p).unwrap_or_default();
        if serde_json::from_str::<Value>(&text).map(|v| v.get("sites").is_some()).unwrap_or(false) {
            return Some(p.clone());
        }
    }
    candidates.into_iter().next()
}

pub fn from_package(data_dir: &str, dir_path: &str) -> Result<Value, String> {
    let src = Path::new(dir_path);
    if !src.is_dir() { return Err(format!("文件夹不存在：{dir_path}")); }
    let root = managed_dir(data_dir, "local_pkgs");
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let name = safe_name(&src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
    let target = root.join(format!("{name}_{}", chrono_stamp()));
    // 一律复制到托管目录，避免 source 位于托管根内时形成无意义副本
    copy_dir(src, &target)?;
    if let Some(sub) = find_subscription_json(&target) {
        let text = fs::read_to_string(&sub).map_err(|e| e.to_string())?;
        let payload_name = sub.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or(name);
        return Ok(json!({ "name": payload_name, "text": rewrite_local_paths(&text, &target.to_string_lossy()) }));
    }
    let py_files: Vec<String> = fs::read_dir(&target).ok()
        .map(|it| it.filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.is_file() && p.extension().map(|e| e.eq_ignore_ascii_case("py")).unwrap_or(false))
            .map(|p| p.to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    if py_files.is_empty() {
        return Err("导入包中没有订阅 JSON 或 .py 蜘蛛".into());
    }
    let sites = script_sites(data_dir, &py_files, "py")?;
    Ok(json!({
        "name": name,
        "text": serde_json::to_string_pretty(&json!({ "sites": sites })).unwrap_or_default(),
    }))
}

fn chrono_stamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let file_name = entry.file_name();
        if file_name.to_string_lossy().starts_with('.') { continue; }
        let target = dst.join(&file_name);
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        if ty.is_dir() {
            copy_dir(&path, &target)?;
        } else if ty.is_file() {
            let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy()).to_ascii_lowercase()).unwrap_or_default();
            if ALLOWED_EXTENSIONS.contains(&ext.as_str()) {
                fs::copy(&path, &target).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let data_dir = s(q, "dataDir");
    let paths: Vec<String> = q.get("paths").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let result = match action {
        "fromJsonFile" => from_json_file(s(q, "path")),
        "fromPyFile" => from_py_file(&data_dir, s(q, "path")),
        "pySites" => script_sites(&data_dir, &paths, "py").map(|v| json!({ "sites": v })),
        "jsSites" => script_sites(&data_dir, &paths, "js").map(|v| json!({ "sites": v })),
        "fromPackage" => from_package(&data_dir, s(q, "dirPath")),
        "findSubscriptionJson" => Ok(json!({ "path": find_subscription_json(Path::new(s(q, "dirPath"))).map(|p| p.to_string_lossy().into_owned()) })),
        "managedPackageRoot" => Ok(json!({ "path": managed_dir(&data_dir, "local_pkgs").to_string_lossy().into_owned() })),
        "safeName" => Ok(json!({ "name": safe_name(s(q, "raw")) })),
        "rewriteLocalPaths" => Ok(json!({ "text": rewrite_local_paths(s(q, "text"), s(q, "baseDir")) })),
        _ => Err("unknown local_import_io action".into()),
    };
    match result {
        Ok(v) => v,
        Err(e) => json!({ "error": e }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_sites_dedup_by_content_md5() {
        let base = std::env::temp_dir().join("misatv_local_import_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let d1 = base.join("d1"); let d2 = base.join("d2");
        fs::create_dir_all(&d1).unwrap(); fs::create_dir_all(&d2).unwrap();
        let p1 = d1.join("a.py");
        let p2 = d2.join("a.py");
        fs::write(&p1, b"print('site')").unwrap();
        fs::write(&p2, b"print('site')").unwrap();
        let sites = script_sites(base.to_str().unwrap(), &[p1.to_string_lossy().into_owned(), p2.to_string_lossy().into_owned()], "py").unwrap();
        assert_eq!(sites.len(), 1);
        assert!(sites[0]["api"].as_str().unwrap().starts_with("file:///"));
        assert!(script_sites(base.to_str().unwrap(), &[], "js").is_err());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn safe_name_strips_traversal() {
        assert_eq!(safe_name("../evil<script>.py"), "evil_script_.py");
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
    }
}
