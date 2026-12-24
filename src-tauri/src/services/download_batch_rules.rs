//! 对齐上游 `services/download/video_download_manager.dart` 纯决策：
//! 批量入队结果统计、续传原因门禁、重验结果与已看保留 / 保护路径判定。
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn batch_result(items: &[Value]) -> Value {
    let mut added = 0i64;
    let mut duplicates = 0i64;
    let mut failed = 0i64;
    for it in items {
        if b(it, "created") { added += 1; }
        if b(it, "duplicate") { duplicates += 1; }
        if !(s(it, "error").is_empty()) { failed += 1; }
    }
    json!({
        "items": items,
        "added": added,
        "duplicates": duplicates,
        "failed": failed,
        "total": items.len(),
    })
}

/// 对齐 resume / retry / reauthorize：completed/queued/正在准备/无权限记录拒绝重启。
pub fn resume_allowed(record: &Value, has_active_task: bool, preparing: bool, access_rejection: &str) -> Value {
    let status = s(record, "status");
    let reason = if has_active_task {
        "alreadyRunning"
    } else if preparing {
        "preparing"
    } else if status == "completed" {
        "completed"
    } else if status == "queued" {
        "queued"
    } else if !access_rejection.is_empty() {
        "permissionDenied"
    } else {
        "resume"
    };
    json!({ "allowed": reason == "resume", "reason": reason })
}

pub fn reauthorize_reason() -> &'static str {
    "expired"
}

pub fn verification_from_json(raw: &Value) -> Option<Value> {
    let id = s(raw, "recordId");
    if id.is_empty() || !raw.get("sizeBytes").map(|v| v.is_i64()).unwrap_or(false) {
        return None;
    }
    let reason = if s(raw, "reason").is_empty() { "none" } else { s(raw, "reason") };
    Some(json!({
        "recordId": id,
        "ok": b(raw, "ok"),
        "reason": reason,
        "message": s(raw, "message"),
        "sizeBytes": i(raw, "sizeBytes").max(0),
    }))
}

/// 托管目录内路径判定：拒绝 .. 越界与兄弟同名前缀目录。
pub fn path_within_managed_root(path: &str, root: &str) -> bool {
    let p = std::path::Path::new(path);
    let r = std::path::Path::new(root);
    if p.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return false;
    }
    let norm_p = p.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_lowercase();
    let norm_r = r.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_lowercase();
    if norm_r.is_empty() {
        return false;
    }
    norm_p == norm_r || norm_p.starts_with(&format!("{norm_r}/"))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let empty = Vec::new();
    match action {
        "batchResult" => {
            let items = q.get("items").and_then(Value::as_array).unwrap_or(&empty);
            batch_result(items)
        }
        "resumeAllowed" => resume_allowed(
            q.get("record").unwrap_or(&Value::Null),
            b(q, "hasActiveTask"),
            b(q, "preparing"),
            s(q, "accessRejection"),
        ),
        "reauthorizeReason" => json!({ "reason": reauthorize_reason() }),
        "verification" => match verification_from_json(q.get("record").unwrap_or(&Value::Null)) {
            Some(v) => json!({ "ok": true, "verification": v }),
            None => json!({ "ok": false, "error": "重验记录字段非法" }),
        },
        "pathWithinManagedRoot" => json!({
            "within": path_within_managed_root(s(q, "path"), s(q, "root"))
        }),
        _ => json!({ "error": "unknown download_batch_rules action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_counts() {
        let r = batch_result(&[
            json!({ "created": true, "error": "" }),
            json!({ "duplicate": true, "error": "" }),
            json!({ "error": "解析失败" }),
        ]);
        assert_eq!(r["added"], 1);
        assert_eq!(r["duplicates"], 1);
        assert_eq!(r["failed"], 1);
    }

    #[test]
    fn resume_guards() {
        assert_eq!(resume_allowed(&json!({ "status": "completed" }), false, false, "")["reason"], "completed");
        assert_eq!(resume_allowed(&json!({ "status": "paused" }), true, false, "")["reason"], "alreadyRunning");
        assert_eq!(resume_allowed(&json!({ "status": "failed" }), false, false, "无权限")["reason"], "permissionDenied");
        assert_eq!(resume_allowed(&json!({ "status": "failed" }), false, false, "")["allowed"], true);
    }

    #[test]
    fn managed_root_rejects_sibling_and_traversal() {
        assert!(path_within_managed_root("D:/MisaTV/downloads/a.mkv", "D:/MisaTV/downloads"));
        assert!(!path_within_managed_root("D:/MisaTV/downloads2/a.mkv", "D:/MisaTV/downloads"));
        assert!(!path_within_managed_root("D:/MisaTV/downloads/../a.mkv", "D:/MisaTV/downloads"));
    }

    #[test]
    fn verification_parses() {
        assert!(verification_from_json(&json!({ "recordId": "r1", "ok": false, "reason": "missing", "message": "文件缺失", "sizeBytes": 0 })).is_some());
        assert!(verification_from_json(&json!({ "recordId": "r1" })).is_none());
    }
}
