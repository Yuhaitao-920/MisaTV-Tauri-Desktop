//! 孤立下载文件 / 记录文件安全删除守卫（对齐上游 `download_storage_guard.dart`）。
//!
//! - `evaluate_orphan_delete_decision`：未登记文件、遗留 `.part` 的删除判定；
//! - `delete_record_file`：守卫通过后删除前二次探测（目录/链接/真实路径），
//!   只删目标与其 `.part`，绝不递归兄弟文件，返回实际回收字节；
//! - `delete_orphan_file`：只删单个孤立路径，受控根 + 占用 + 共享 + 保护集合校验。

use std::collections::HashSet;

use serde_json::{json, Value};

use super::download_file_ops as ops;
use super::download_scope::{self, DeleteDecision, DeleteOutcome, DownloadPathSnapshot, DownloadRecordView};

fn snapshot_of(path: &str) -> Option<DownloadPathSnapshot> {
    let info = ops::inspect_download_path(path);
    if !info.exists {
        return None;
    }
    Some(DownloadPathSnapshot {
        normalized_path: info.path,
        exists: info.exists,
        is_directory: info.is_directory,
        is_link: info.is_link,
        real_path: info.real_path,
        size: info.size,
        modified_ms: info.modified_ms,
    })
}

fn fold(path: &str) -> String {
    let p = download_scope::normalize_path(path);
    if cfg!(windows) { p.to_lowercase() } else { p }
}

fn block(reason: &str, message: &str, path: &str) -> DeleteDecision {
    DeleteDecision {
        allowed: false,
        reason: reason.into(),
        message: message.into(),
        normalized_path: path.into(),
    }
}

/// 纯函数：孤立路径（无下载记录）的删除判定。
pub fn evaluate_orphan_delete_decision(
    path: &str,
    all_records: &[DownloadRecordView],
    managed_roots: &[String],
    in_use_paths: &HashSet<String>,
    shared_paths: &HashSet<String>,
    protected_paths: &HashSet<String>,
    snapshot: Option<&DownloadPathSnapshot>,
) -> DeleteDecision {
    let raw = path.trim();
    if raw.is_empty() {
        return block("emptyPath", "文件路径为空", "");
    }
    let normalized = download_scope::normalize_path(raw);
    if managed_roots.is_empty() {
        return block("outsideManagedRoot", "没有可用的受控下载目录，拒绝删除", &normalized);
    }
    if !managed_roots.iter().any(|r| download_scope::is_path_inside_root(r, &normalized)) {
        return block("outsideManagedRoot", "文件不在受控下载目录内，拒绝删除", &normalized);
    }
    let folded = fold(&normalized);
    if in_use_paths.iter().any(|p| fold(p) == folded) {
        return block("inUse", "该文件正在播放中，无法删除", &normalized);
    }
    if shared_paths.iter().any(|p| fold(p) == folded) {
        return block("sharedReference", "该文件被其他任务或成员共享引用，拒绝删除", &normalized);
    }
    if protected_paths.iter().any(|p| fold(p) == folded) {
        return block("protectedPath", "受保护路径，拒绝删除", &normalized);
    }
    if all_records.iter().any(|r| fold(&r.file_path) == folded) {
        return block("recordMissing", "该文件仍被下载记录引用，不是孤立文件", &normalized);
    }
    let Some(snap) = snapshot else {
        return block("missing", "文件不存在，无需删除", &normalized);
    };
    if !snap.exists {
        return block("missing", "文件不存在，无需删除", &normalized);
    }
    if snap.is_directory {
        return block("notAFile", "目标是目录而不是下载文件，拒绝删除", &normalized);
    }
    if snap.is_link || (!snap.real_path.is_empty() && fold(&snap.real_path) != folded) {
        return block("symlinkOrJunction", "文件是符号链接或目录联接，拒绝删除", &normalized);
    }
    DeleteDecision {
        allowed: true,
        reason: "none".into(),
        message: String::new(),
        normalized_path: normalized,
    }
}

/// 删除前二次探测：防止 check 与 delete 之间路径被换成链接/目录或内容被替换。
fn recheck(path: &str, normalized: &str) -> Result<u64, DeleteOutcome> {
    let info = ops::inspect_download_path(path);
    let folded = fold(normalized);
    let fail = |reason: &str, message: &str| {
        Err(DeleteOutcome {
            allowed: false,
            deleted: false,
            reclaimed_bytes: 0,
            reason: reason.into(),
            message: message.into(),
        })
    };
    if !info.exists {
        return fail("missing", "文件不存在，无需删除");
    }
    if info.is_directory {
        return fail("notAFile", "目标是目录而不是下载文件，拒绝删除");
    }
    if info.is_link || (!info.real_path.is_empty() && fold(&info.real_path) != folded) {
        return fail("symlinkOrJunction", "文件是符号链接或目录联接，拒绝删除");
    }
    Ok(info.size)
}

fn safe_delete_part(path: &str) {
    let part = format!("{path}.part");
    let info = ops::inspect_download_path(&part);
    if info.exists && !info.is_directory && !info.is_link
        && (info.real_path.is_empty() || fold(&info.real_path) == fold(&part))
    {
        let _ = ops::delete_file_if_exists(&part);
    }
}

/// 按记录守卫删除文件（含同任务 `.part`），返回实际回收字节。
pub fn delete_record_file(
    record: &DownloadRecordView,
    all_records: &[DownloadRecordView],
    managed_roots: &[String],
    in_use_paths: &HashSet<String>,
    shared_paths: &HashSet<String>,
    allow_unowned: bool,
    allow_retained: bool,
) -> DeleteOutcome {
    let snap = snapshot_of(&record.file_path);
    let decision = download_scope::evaluate_delete_decision(
        record,
        all_records,
        managed_roots,
        in_use_paths,
        shared_paths,
        allow_unowned,
        allow_retained,
        snap.as_ref(),
    );
    if !decision.allowed {
        return DeleteOutcome {
            allowed: false,
            deleted: false,
            reclaimed_bytes: 0,
            reason: decision.reason,
            message: decision.message,
        };
    }
    let size = match recheck(&record.file_path, &decision.normalized_path) {
        Ok(s) => s,
        Err(outcome) => return outcome,
    };
    let deleted = ops::delete_file_if_exists(&decision.normalized_path);
    if deleted {
        safe_delete_part(&decision.normalized_path);
    }
    DeleteOutcome {
        allowed: true,
        deleted,
        reclaimed_bytes: if deleted { size } else { 0 },
        reason: "none".into(),
        message: if deleted { String::new() } else { "文件删除失败或已不存在".into() },
    }
}

/// 删除单个孤立文件，绝不碰兄弟文件。
pub fn delete_orphan_file(
    path: &str,
    all_records: &[DownloadRecordView],
    managed_roots: &[String],
    in_use_paths: &HashSet<String>,
    shared_paths: &HashSet<String>,
    protected_paths: &HashSet<String>,
) -> DeleteOutcome {
    let snap = snapshot_of(path);
    let decision = evaluate_orphan_delete_decision(
        path, all_records, managed_roots, in_use_paths, shared_paths, protected_paths, snap.as_ref(),
    );
    if !decision.allowed {
        return DeleteOutcome {
            allowed: false,
            deleted: false,
            reclaimed_bytes: 0,
            reason: decision.reason,
            message: decision.message,
        };
    }
    let size = match recheck(path, &decision.normalized_path) {
        Ok(s) => s,
        Err(outcome) => return outcome,
    };
    let deleted = ops::delete_file_if_exists(&decision.normalized_path);
    DeleteOutcome {
        allowed: true,
        deleted,
        reclaimed_bytes: if deleted { size } else { 0 },
        reason: "none".into(),
        message: if deleted { String::new() } else { "文件删除失败或已不存在".into() },
    }
}

fn records_from(q: &Value) -> Vec<DownloadRecordView> {
    q.get("allRecords")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
        .unwrap_or_default()
}

fn set_from(q: &Value, key: &str) -> HashSet<String> {
    q.get(key)
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(Value::as_str).map(|s| s.to_string()).collect())
        .unwrap_or_default()
}

fn roots_from(q: &Value) -> Vec<String> {
    q.get("managedRoots")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(Value::as_str).map(|s| s.to_string()).collect())
        .unwrap_or_default()
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    let roots = roots_from(q);
    let records = records_from(q);
    let in_use = set_from(q, "inUsePaths");
    let shared = set_from(q, "sharedPaths");
    let protected = set_from(q, "protectedPaths");
    match action {
        "checkOrphan" | "deleteOrphanFile" => {
            let path = q.get("path").and_then(Value::as_str).unwrap_or("");
            let snap = snapshot_of(path);
            let decision = evaluate_orphan_delete_decision(
                path, &records, &roots, &in_use, &shared, &protected, snap.as_ref(),
            );
            if action == "checkOrphan" {
                return json!(decision);
            }
            if !decision.allowed {
                return json!(DeleteOutcome {
                    allowed: false, deleted: false, reclaimed_bytes: 0,
                    reason: decision.reason, message: decision.message,
                });
            }
            json!(delete_orphan_file(path, &records, &roots, &in_use, &shared, &protected))
        }
        "deleteRecordFile" => {
            let Ok(record) = serde_json::from_value::<DownloadRecordView>(
                q.get("record").unwrap_or(&Value::Null).clone(),
            ) else {
                return json!(DeleteOutcome {
                    allowed: false, deleted: false, reclaimed_bytes: 0,
                    reason: "recordMissing".into(), message: "下载记录无效".into(),
                });
            };
            json!(delete_record_file(
                &record, &records, &roots, &in_use, &shared,
                q.get("allowUnowned").and_then(Value::as_bool).unwrap_or(false),
                q.get("allowRetained").and_then(Value::as_bool).unwrap_or(false),
            ))
        }
        _ => json!({ "error": "unknown download_storage_guard action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(path: &str) -> DownloadRecordView {
        DownloadRecordView {
            id: "t1".into(), title: "测试".into(), file_path: path.into(),
            estimated_bytes: 100, resource_kind: "offlineCopy".into(),
            ownership: "member".into(), member_id: "m1".into(),
            retained: false, scope_kind: String::new(), subscription_id: String::new(),
            media_scope_id: String::new(),
        }
    }

    #[test]
    fn rejects_empty_path_and_outside_root() {
        let d = evaluate_orphan_delete_decision("  ", &[], &["C:/app/downloads".into()],
            &HashSet::new(), &HashSet::new(), &HashSet::new(), None);
        assert_eq!(d.reason, "emptyPath");
        let d = evaluate_orphan_delete_decision("C:/elsewhere/a.mp4", &[], &["C:/app/downloads".into()],
            &HashSet::new(), &HashSet::new(), &HashSet::new(), None);
        assert_eq!(d.reason, "outsideManagedRoot");
    }

    #[test]
    fn rejects_recorded_in_use_shared_and_protected() {
        let roots = vec!["C:/app/downloads".into()];
        let target = "C:/app/downloads/a.mp4";
        let snap = DownloadPathSnapshot {
            normalized_path: download_scope::normalize_path(target),
            exists: true, is_directory: false, is_link: false, real_path: String::new(),
            size: 42, modified_ms: 1,
        };
        let mut in_use = HashSet::new();
        in_use.insert(target.to_string());
        assert_eq!(evaluate_orphan_delete_decision(target, &[], &roots, &in_use, &HashSet::new(), &HashSet::new(), Some(&snap)).reason, "inUse");
        let mut shared = HashSet::new();
        shared.insert(target.to_string());
        assert_eq!(evaluate_orphan_delete_decision(target, &[], &roots, &HashSet::new(), &shared, &HashSet::new(), Some(&snap)).reason, "sharedReference");
        let mut protected = HashSet::new();
        protected.insert(target.to_string());
        assert_eq!(evaluate_orphan_delete_decision(target, &[], &roots, &HashSet::new(), &HashSet::new(), &protected, Some(&snap)).reason, "protectedPath");
        assert_eq!(evaluate_orphan_delete_decision(target, &[rec(target)], &roots, &HashSet::new(), &HashSet::new(), &HashSet::new(), Some(&snap)).reason, "recordMissing");
    }

    #[test]
    fn allows_verified_orphan_and_rejects_symlink() {
        let roots = vec!["C:/app/downloads".into()];
        let target = "C:/app/downloads/orphan.part";
        let ok_snap = DownloadPathSnapshot {
            normalized_path: download_scope::normalize_path(target),
            exists: true, is_directory: false, is_link: false, real_path: String::new(),
            size: 7, modified_ms: 1,
        };
        let d = evaluate_orphan_delete_decision(target, &[], &roots, &HashSet::new(), &HashSet::new(), &HashSet::new(), Some(&ok_snap));
        assert!(d.allowed);
        let link_snap = DownloadPathSnapshot {
            normalized_path: ok_snap.normalized_path.clone(),
            is_link: true, real_path: "C:/elsewhere/secret.mp4".into(), ..ok_snap
        };
        assert_eq!(evaluate_orphan_delete_decision(target, &[], &roots, &HashSet::new(), &HashSet::new(), &HashSet::new(), Some(&link_snap)).reason, "symlinkOrJunction");
    }
}
