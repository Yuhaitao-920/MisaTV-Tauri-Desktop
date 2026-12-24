//! 本地文件/目录选择结果与文本读写（对齐上游
//! `services/file_dialog_service_io.dart`）。
//!
//! 关键约束：
//! - `.json` 配置只接受 UTF-8 合法 JSON；字幕/文本支持 UTF-8 优先、GBK 回退；
//! - 保存文本走同目录 `.part` 临时文件 + 原子改名，绝不半截覆盖原文件；
//! - 拒绝空路径、目录路径、符号链接/联接与空扩展名白名单之外的选择结果；
//! - 选择结果去重并保持用户选择顺序，供导入/订阅/蜘蛛入口消费。

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

const TEXT_EXTENSIONS: &[&str] = &["json", "txt", "srt", "vtt", "ass", "m3u", "m3u8", "py", "js"];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn ext_of(path: &str) -> String {
    Path::new(path).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

pub fn normalize_picks(paths: &[String], allowed_ext: Option<&[&str]>, directories: bool) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for raw in paths {
        let p = raw.trim();
        if p.is_empty() || !seen.insert(p.to_string()) { continue; }
        let path = Path::new(p);
        if directories {
            if !path.is_dir() || fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
                continue;
            }
        } else {
            if !path.is_file() || fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
                continue;
            }
            if let Some(allowed) = allowed_ext {
                if !allowed.contains(&ext_of(p).as_str()) { continue; }
            }
        }
        out.push(p.to_string());
    }
    out
}

pub fn read_text(path: &str) -> Result<Value, String> {
    if path.trim().is_empty() { return Err("文件路径为空".into()); }
    let p = Path::new(path);
    if !p.is_file() { return Err(format!("文件不存在：{path}")); }
    if fs::symlink_metadata(p).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
        return Err("拒绝读取符号链接/联接".into());
    }
    let bytes = fs::read(p).map_err(|e| e.to_string())?;
    if bytes.len() > 32 * 1024 * 1024 { return Err("文件超过 32MB 上限".into()); }
    let (cow, encoding, had_errors) = encoding_rs::UTF_8.decode(&bytes);
    let text = if !had_errors && encoding == encoding_rs::UTF_8 {
        cow.into_owned()
    } else {
        encoding_rs::GBK.decode(&bytes).0.into_owned()
    };
    Ok(json!({ "path": path, "text": text, "bytes": bytes.len() }))
}

pub fn save_text(path: &str, text: &str) -> Result<Value, String> {
    if path.trim().is_empty() { return Err("文件路径为空".into()); }
    let p = Path::new(path);
    if p.is_dir() { return Err("目标是目录，拒绝写入".into()); }
    if p.file_name().is_none() { return Err("文件路径缺少文件名".into()); }
    if fs::symlink_metadata(p).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
        return Err("拒绝写入符号链接/联接".into());
    }
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = format!("{path}.part");
    fs::write(&tmp, text.as_bytes()).map_err(|e| e.to_string())?;
    if let Err(e) = fs::rename(&tmp, p) {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(json!({ "path": path, "bytes": text.len(), "saved": true }))
}

pub fn pick_json_config(paths: &[String]) -> Result<Value, String> {
    let picked = normalize_picks(paths, Some(&["json"]), false);
    let first = picked.into_iter().next().ok_or_else(|| "没有选择 .json 配置文件".to_string())?;
    let content = read_text(&first)?;
    let text = content["text"].as_str().unwrap_or("");
    serde_json::from_str::<Value>(text).map_err(|e| format!("JSON 配置无效：{e}"))?;
    Ok(json!({ "path": first, "text": text }))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let paths: Vec<String> = q.get("paths").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let result = match action {
        "pickFiles" => Ok(json!({ "paths": normalize_picks(&paths, None, false) })),
        "pickFile" => Ok(json!({ "path": normalize_picks(&paths, None, false).into_iter().next() })),
        "pickDirectory" => Ok(json!({ "paths": normalize_picks(&paths, None, true) })),
        "pickJsonConfig" => pick_json_config(&paths),
        "readText" => read_text(s(q, "path")),
        "saveText" => save_text(s(q, "path"), s(q, "text")),
        "validateJson" => serde_json::from_str::<Value>(s(q, "text"))
            .map(|_| json!({ "valid": true }))
            .map_err(|e| format!("JSON 无效：{e}")),
        _ => Err("unknown file_dialog_io action".into()),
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
    fn read_save_text_and_gbk_fallback() {
        let base = std::env::temp_dir().join("misatv_file_dialog_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let p = base.join("sub.srt");
        assert_eq!(save_text(p.to_str().unwrap(), "1\n00:00:01,000 --> 00:00:02,000\n你好\n").is_ok(), true);
        assert!(read_text(p.to_str().unwrap()).unwrap()["text"].as_str().unwrap().contains("你好"));
        let gbk = base.join("gbk.txt");
        let (encoded, _, _) = encoding_rs::GBK.encode("中文GBK");
        fs::write(&gbk, &encoded).unwrap();
        assert_eq!(read_text(gbk.to_str().unwrap()).unwrap()["text"], "中文GBK");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn picks_filter_extensions_and_dedup() {
        let base = std::env::temp_dir().join("misatv_file_dialog_picks");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let a = base.join("a.json");
        let b = base.join("b.py");
        fs::write(&a, "{}").unwrap();
        fs::write(&b, "pass").unwrap();
        let s = |p: &Path| p.to_string_lossy().into_owned();
        let picked = normalize_picks(&[s(&a), s(&a), s(&b)], Some(&["json"]), false);
        assert_eq!(picked.len(), 1);
        assert_eq!(pick_json_config(&[s(&a)]).is_ok(), true);
        assert_eq!(pick_json_config(&[s(&b)]).is_err(), true);
        let _ = fs::remove_dir_all(&base);
    }
}
