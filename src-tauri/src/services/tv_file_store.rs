//! TV 应用内导出目录与安全文本读写决策（对齐上游 `services/tv_file_store_io.dart`）。
//!
//! - 导出目录固定为 `<support>/exports`；
//! - 文件名拒绝路径分隔符、`..`、空名与首尾空白，避免写出目录外；
//! - 列表按后缀（大小写无关）过滤并按修改时间倒序（新的在前）；
//! - 读文本失败返回 null，不抛出。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn safe_export_name(name: &str) -> Option<String> {
    let t = name.trim();
    if t.is_empty() || t == "." || t == ".." { return None; }
    if t.contains(['/', '\\', '\0', ':']) || t.contains("..") { return None; }
    Some(t.to_string())
}

pub fn export_path(support_dir: &str, name: &str) -> Option<String> {
    let safe = safe_export_name(name)?;
    if support_dir.trim().is_empty() { return None; }
    let sep = if support_dir.contains('\\') { '\\' } else { '/' };
    Some(format!("{support_dir}{sep}exports{sep}{safe}"))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "exportPath" => {
            let p = export_path(s(q, "supportDir"), s(q, "name"));
            json!({ "path": p, "ok": p.is_some() })
        }
        "listExportFiles" => {
            let suffix = s(q, "suffix").to_lowercase();
            let mut files: Vec<&Value> = q.get("files").and_then(Value::as_array)
                .map(|a| a.iter().filter(|f| {
                    let n = s(f, "name").to_lowercase();
                    !suffix.is_empty() && n.ends_with(&suffix)
                }).collect())
                .unwrap_or_default();
            files.sort_by(|a, b| {
                b.get("modifiedMs").and_then(Value::as_i64).unwrap_or(0)
                    .cmp(&a.get("modifiedMs").and_then(Value::as_i64).unwrap_or(0))
            });
            json!({ "files": files })
        }
        "readOutcome" => match q.get("text").and_then(Value::as_str) {
            Some(text) => json!({ "text": text, "ok": true }),
            None => json!({ "text": Value::Null, "ok": false }),
        },
        _ => json!({ "error": "unknown tv_file_store action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_names() {
        assert_eq!(safe_export_name("report.json"), Some("report.json".into()));
        assert_eq!(safe_export_name("../secret.json"), None);
        assert_eq!(safe_export_name("a\\b.json"), None);
        assert_eq!(safe_export_name("  "), None);
        assert_eq!(export_path("C:\\App", "backup.json"), Some("C:\\App\\exports\\backup.json".into()));
    }

    #[test]
    fn lists_newest_first_by_suffix() {
        let r = handle(&json!({
            "action": "listExportFiles", "suffix": ".JSON",
            "files": [
                {"name":"a.json","modifiedMs":10},
                {"name":"b.txt","modifiedMs":99},
                {"name":"c.JSON","modifiedMs":20}
            ]
        }));
        let arr = r["files"].as_array().unwrap();
        assert_eq!(arr.len(), 2);
        assert_eq!(arr[0]["name"], "c.JSON");
    }
}
