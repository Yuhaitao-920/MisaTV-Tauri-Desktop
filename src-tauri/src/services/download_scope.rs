//! 托管下载文件的安全删除守卫与作用域清理预览
//! （对齐上游 `lib/services/download/download_storage_guard.dart` + `download_scope.dart`）。
//!
//! 规则：
//! - 清缓存只动流式缓存条目；移除任务只清记录或该任务自己的托管文件；
//! - 任何外部原片、越界路径、同名前缀目录、符号链接/目录联接、共享文件、
//!   正在播放的文件、保留项、成员不匹配的任务都不能成为删除目标；
//! - 作用域以发起成员为准，预览给出数量、预计字节与逐项跳过原因，
//!   执行时重新比对文件快照，变化则拒绝删除该文件；
//! - 回收字节只计实际删除成功的文件。

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeleteBlockReason {
    None,
    EmptyPath,
    ExternalOriginal,
    NotManagedCopy,
    Unowned,
    OutsideManagedRoot,
    NotAFile,
    SymlinkOrJunction,
    InUse,
    SharedReference,
    Missing,
    ProtectedRetained,
    NotCompleted,
    AmbiguousTarget,
    NotOwned,
    MemberChanged,
    PermissionDenied,
    FileChanged,
    TaskStopFailed,
    ProtectedPath,
    RecordMissing,
    Other,
}

impl DeleteBlockReason {
    pub fn as_wire(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::EmptyPath => "emptyPath",
            Self::ExternalOriginal => "externalOriginal",
            Self::NotManagedCopy => "notManagedCopy",
            Self::Unowned => "unowned",
            Self::OutsideManagedRoot => "outsideManagedRoot",
            Self::NotAFile => "notAFile",
            Self::SymlinkOrJunction => "symlinkOrJunction",
            Self::InUse => "inUse",
            Self::SharedReference => "sharedReference",
            Self::Missing => "missing",
            Self::ProtectedRetained => "protectedRetained",
            Self::NotCompleted => "notCompleted",
            Self::AmbiguousTarget => "ambiguousTarget",
            Self::NotOwned => "notOwned",
            Self::MemberChanged => "memberChanged",
            Self::PermissionDenied => "permissionDenied",
            Self::FileChanged => "fileChanged",
            Self::TaskStopFailed => "taskStopFailed",
            Self::ProtectedPath => "protectedPath",
            Self::RecordMissing => "recordMissing",
            Self::Other => "other",
        }
    }

    pub fn zh_label(self) -> &'static str {
        match self {
            Self::ProtectedRetained => "保留项",
            Self::InUse => "正在播放/占用",
            Self::SharedReference => "共享引用",
            Self::ExternalOriginal => "外部原片",
            Self::NotManagedCopy => "非托管副本",
            Self::Missing => "文件缺失",
            Self::OutsideManagedRoot => "路径不安全",
            Self::SymlinkOrJunction => "链接/联接",
            Self::FileChanged => "文件变化",
            Self::Unowned => "未归属旧任务",
            Self::NotOwned => "非本成员任务",
            Self::NotAFile => "非普通文件",
            Self::NotCompleted => "尚未完成",
            Self::EmptyPath => "无关联文件",
            Self::ProtectedPath => "受保护路径",
            Self::PermissionDenied => "权限不足",
            Self::RecordMissing => "记录缺失",
            Self::Other => "其他",
            Self::None => "",
            Self::AmbiguousTarget => "目标不明确",
            Self::MemberChanged => "成员变更",
            Self::TaskStopFailed => "任务停止失败",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadPathSnapshot {
    pub normalized_path: String,
    pub exists: bool,
    #[serde(default)]
    pub is_directory: bool,
    #[serde(default)]
    pub is_link: bool,
    #[serde(default)]
    pub real_path: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub modified_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteDecision {
    pub allowed: bool,
    pub reason: String,
    pub message: String,
    pub normalized_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOutcome {
    pub allowed: bool,
    pub deleted: bool,
    pub reclaimed_bytes: u64,
    pub reason: String,
    pub message: String,
}

/// 上游 `DownloadDeleteOutcome` / `DownloadCleanupSummary` 的 JSON 口径：
/// `removedRecord` / `deletedFile` / `removedRecords` / `deletedFiles` /
/// `cacheReclaimedBytes` / `activeTask`。
/// `skipped = !removedRecord && !deletedFile && !retryable`。
pub fn delete_outcome_view(outcome: &DeleteOutcome, retryable: bool) -> serde_json::Value {
    let removed_record = outcome.allowed;
    let deleted_file = outcome.deleted;
    serde_json::json!({
        "allowed": outcome.allowed,
        "removedRecord": removed_record,
        "deletedFile": deleted_file,
        "reclaimedBytes": outcome.reclaimed_bytes,
        "skipped": !removed_record && !deleted_file && !retryable,
        "reason": outcome.reason,
        "message": outcome.message,
    })
}

pub fn cleanup_summary(active_task: bool, outcomes: &[serde_json::Value]) -> serde_json::Value {
    let removed_records = outcomes.iter().filter(|o| o.get("removedRecord").and_then(serde_json::Value::as_bool).unwrap_or(false)).count();
    let deleted_files = outcomes.iter().filter(|o| o.get("deletedFile").and_then(serde_json::Value::as_bool).unwrap_or(false)).count();
    let cache_reclaimed_bytes: u64 = outcomes
        .iter()
        .map(|o| o.get("reclaimedBytes").and_then(serde_json::Value::as_u64).unwrap_or(0))
        .sum();
    serde_json::json!({
        "activeTask": active_task,
        "removedRecords": removed_records,
        "deletedFiles": deleted_files,
        "cacheReclaimedBytes": cache_reclaimed_bytes,
    })
}

/// 删除判定所需的记录视图（与 `download.rs` 的任务元数据解耦，便于单测）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRecordView {
    pub id: String,
    pub title: String,
    pub file_path: String,
    #[serde(default)]
    pub estimated_bytes: u64,
    /// offlineCopy / legacyUnknown / externalOriginal
    #[serde(default = "default_resource_kind")]
    pub resource_kind: String,
    /// member / legacyUnowned
    #[serde(default = "default_ownership")]
    pub ownership: String,
    #[serde(default)]
    pub member_id: String,
    #[serde(default)]
    pub retained: bool,
    #[serde(default)]
    pub scope_kind: String,
    #[serde(default)]
    pub subscription_id: String,
    #[serde(default)]
    pub media_scope_id: String,
}

fn default_resource_kind() -> String {
    "offlineCopy".into()
}
fn default_ownership() -> String {
    "member".into()
}

impl DownloadRecordView {
    pub fn is_unowned(&self) -> bool {
        self.ownership == "legacyUnowned"
    }

    pub fn is_managed(&self) -> bool {
        matches!(self.resource_kind.as_str(), "offlineCopy" | "legacyUnknown")
    }
}

/// 规范化路径（不解析链接）：统一斜杠、去 `.` / `..`、保留盘符与 UNC 根。
pub fn normalize_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let replaced = trimmed.replace('\\', "/");
    let (prefix, rest) = if let Some(stripped) = replaced.strip_prefix("//") {
        let mut parts = stripped.splitn(2, '/');
        let host = parts.next().unwrap_or("");
        let tail = parts.next().unwrap_or("");
        (format!("//{host}/"), tail.to_string())
    } else if replaced.len() >= 2
        && replaced.as_bytes()[1] == b':'
        && replaced.as_bytes()[0].is_ascii_alphabetic()
    {
        let tail = replaced[2..].trim_start_matches('/').to_string();
        (format!("{}/", &replaced[..2]), tail)
    } else if replaced.starts_with('/') {
        ("/".to_string(), replaced.trim_start_matches('/').to_string())
    } else {
        (String::new(), replaced)
    };
    let mut stack: Vec<&str> = Vec::new();
    for seg in rest.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            other => stack.push(other),
        }
    }
    let mut out = prefix;
    out.push_str(&stack.join("/"));
    out
}

fn fold_case(s: &str) -> String {
    s.to_lowercase()
}

fn norm_with(path: &str) -> String {
    normalize_path(path)
}

/// [target] 是否等于或位于 [root] 之内（拒绝同名前缀兄弟目录与 `..` 越界）。
pub fn is_path_inside_root(root: &str, target: &str) -> bool {
    let r = fold_case(&norm_with(root));
    let t = fold_case(&norm_with(target));
    if r.is_empty() || t.is_empty() {
        return false;
    }
    if r == t {
        return true;
    }
    let prefix = if r.ends_with('/') { r.clone() } else { format!("{r}/") };
    t.starts_with(&prefix)
}

fn block(reason: DeleteBlockReason, message: &str, path: &str) -> DeleteDecision {
    DeleteDecision {
        allowed: false,
        reason: reason.as_wire().into(),
        message: message.into(),
        normalized_path: path.into(),
    }
}

/// 纯函数：根据记录、托管根、占用集合与文件快照判断能否删除。
#[allow(clippy::too_many_arguments)]
pub fn evaluate_delete_decision(
    record: &DownloadRecordView,
    all_records: &[DownloadRecordView],
    managed_roots: &[String],
    in_use_paths: &HashSet<String>,
    shared_paths: &HashSet<String>,
    allow_unowned: bool,
    allow_retained: bool,
    snapshot: Option<&DownloadPathSnapshot>,
) -> DeleteDecision {
    if record.resource_kind == "externalOriginal" {
        return block(DeleteBlockReason::ExternalOriginal, "外部原片不属于下载缓存，不会被删除", "");
    }
    if !record.is_managed() {
        return block(
            DeleteBlockReason::NotManagedCopy,
            "该资源不是托管离线副本，不能作为下载文件删除",
            "",
        );
    }
    if record.is_unowned() && !allow_unowned {
        return block(
            DeleteBlockReason::Unowned,
            "旧任务没有成员归属，请先认领或由有权用户明确确认后再删除",
            "",
        );
    }
    if record.retained && !allow_retained {
        return block(
            DeleteBlockReason::ProtectedRetained,
            "该下载已设为保留，请先取消保留再清理",
            "",
        );
    }
    let raw = record.file_path.trim();
    if raw.is_empty() {
        return block(DeleteBlockReason::EmptyPath, "任务没有关联的本地文件", "");
    }
    let normalized = normalize_path(raw);
    if managed_roots.is_empty() {
        return block(
            DeleteBlockReason::OutsideManagedRoot,
            "没有可用的受控下载目录，拒绝删除",
            &normalized,
        );
    }
    if !managed_roots.iter().any(|r| is_path_inside_root(r, &normalized)) {
        return block(
            DeleteBlockReason::OutsideManagedRoot,
            "文件不在受控下载目录内，拒绝删除",
            &normalized,
        );
    }
    if let Some(info) = snapshot {
        if !info.exists {
            return block(DeleteBlockReason::Missing, "文件不存在，无需删除", &normalized);
        }
        if info.is_directory {
            return block(DeleteBlockReason::NotAFile, "目标是目录而不是下载文件，拒绝删除", &normalized);
        }
        if info.is_link
            || (!info.real_path.is_empty()
                && fold_case(&normalize_path(&info.real_path)) != fold_case(&normalized))
        {
            return block(
                DeleteBlockReason::SymlinkOrJunction,
                "文件是符号链接或目录联接，拒绝删除",
                &normalized,
            );
        }
        if !info.real_path.is_empty()
            && !managed_roots
                .iter()
                .any(|r| is_path_inside_root(r, &info.real_path))
        {
            return block(
                DeleteBlockReason::OutsideManagedRoot,
                "链接指向受控下载目录之外，拒绝删除",
                &normalized,
            );
        }
    }
    let lower_target = fold_case(&normalized);
    if in_use_paths.iter().any(|p| fold_case(&normalize_path(p)) == lower_target) {
        return block(DeleteBlockReason::InUse, "文件正在播放或被占用，暂不删除", &normalized);
    }
    if shared_paths.iter().any(|p| fold_case(&normalize_path(p)) == lower_target) {
        return block(
            DeleteBlockReason::SharedReference,
            "文件被其他任务或共享引用，不能单独删除",
            &normalized,
        );
    }
    for other in all_records {
        if other.id == record.id || other.file_path.trim().is_empty() {
            continue;
        }
        if fold_case(&normalize_path(&other.file_path)) == lower_target {
            return block(
                DeleteBlockReason::SharedReference,
                "文件被其他下载任务引用，不能单独删除",
                &normalized,
            );
        }
    }
    DeleteDecision {
        allowed: true,
        reason: DeleteBlockReason::None.as_wire().into(),
        message: String::new(),
        normalized_path: normalized,
    }
}

/// 清理作用域：当前档案成员 + 可选来源范围过滤。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadScope {
    pub member_id: String,
    #[serde(default)]
    pub is_child: bool,
    #[serde(default)]
    pub scope_kind: String,
    #[serde(default)]
    pub subscription_id: String,
    #[serde(default)]
    pub media_scope_id: String,
}

impl DownloadScope {
    pub fn matches_record(&self, record: &DownloadRecordView) -> bool {
        if record.ownership != "member" || record.member_id != self.member_id {
            return false;
        }
        if !self.scope_kind.trim().is_empty() && record.scope_kind != self.scope_kind.trim() {
            return false;
        }
        if !self.subscription_id.trim().is_empty()
            && record.subscription_id != self.subscription_id.trim()
        {
            return false;
        }
        if !self.media_scope_id.trim().is_empty()
            && record.media_scope_id != self.media_scope_id.trim()
        {
            return false;
        }
        true
    }

    pub fn label(&self) -> String {
        if self.scope_kind.trim().is_empty() {
            return "本档案全部下载".into();
        }
        let mut parts = vec![self.scope_kind.trim().to_string()];
        if !self.subscription_id.trim().is_empty() {
            parts.push(self.subscription_id.trim().to_string());
        }
        if !self.media_scope_id.trim().is_empty() {
            parts.push(self.media_scope_id.trim().to_string());
        }
        parts.join(" / ")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScopePlanItem {
    pub record_id: String,
    pub title: String,
    pub file_path: String,
    pub estimated_bytes: u64,
    pub skip_reason: String,
    pub skip_message: String,
    pub will_delete_file: bool,
    pub actionable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScopePlan {
    pub scope_label: String,
    pub delete_files: bool,
    pub items: Vec<ScopePlanItem>,
    pub actionable_count: usize,
    pub estimated_bytes: u64,
    pub other_member_count: usize,
    pub unowned_count: usize,
    pub skip_summary: HashMap<String, usize>,
    pub skip_summary_text: String,
}

/// 生成作用域清理预览（执行之前必须重新校验文件快照）。
#[allow(clippy::too_many_arguments)]
pub fn build_scope_plan(
    scope: &DownloadScope,
    all_records: &[DownloadRecordView],
    managed_roots: &[String],
    in_use_paths: &HashSet<String>,
    shared_paths: &HashSet<String>,
    snapshots: &HashMap<String, DownloadPathSnapshot>,
    delete_files: bool,
) -> ScopePlan {
    let mut items = Vec::new();
    let mut skip_summary: HashMap<String, usize> = HashMap::new();
    let mut other_member_count = 0usize;
    let mut unowned_count = 0usize;
    let mut actionable_count = 0usize;
    let mut estimated_bytes = 0u64;

    for rec in all_records {
        if rec.is_unowned() && !delete_files {
            unowned_count += 1;
        }
        if !scope.matches_record(rec) {
            if rec.ownership == "member" && rec.member_id != scope.member_id {
                other_member_count += 1;
            }
            continue;
        }
        let decision = if delete_files {
            evaluate_delete_decision(
                rec,
                all_records,
                managed_roots,
                in_use_paths,
                shared_paths,
                false,
                false,
                snapshots.get(&rec.id),
            )
        } else {
            DeleteDecision {
                allowed: true,
                reason: DeleteBlockReason::None.as_wire().into(),
                message: String::new(),
                normalized_path: normalize_path(&rec.file_path),
            }
        };
        let actionable = decision.allowed;
        if actionable {
            actionable_count += 1;
            if delete_files {
                let bytes = snapshots
                    .get(&rec.id)
                    .map(|s| s.size)
                    .unwrap_or(rec.estimated_bytes);
                estimated_bytes = estimated_bytes.saturating_add(bytes);
            }
        } else {
            *skip_summary.entry(decision.reason.clone()).or_insert(0) += 1;
        }
        items.push(ScopePlanItem {
            record_id: rec.id.clone(),
            title: rec.title.clone(),
            file_path: rec.file_path.clone(),
            estimated_bytes: rec.estimated_bytes,
            skip_reason: decision.reason,
            skip_message: decision.message,
            will_delete_file: delete_files && actionable,
            actionable,
        });
    }

    let mut parts = Vec::new();
    for (reason, count) in &skip_summary {
        if *count > 0 {
            let label = match reason.as_str() {
                "protectedRetained" => "保留项",
                "inUse" => "正在播放/占用",
                "sharedReference" => "共享引用",
                "externalOriginal" => "外部原片",
                "notManagedCopy" => "非托管副本",
                "missing" => "文件缺失",
                "outsideManagedRoot" => "路径不安全",
                "symlinkOrJunction" => "链接/联接",
                "fileChanged" => "文件变化",
                _ => "其他",
            };
            parts.push(format!("{label} {count} 个"));
        }
    }
    if unowned_count > 0 {
        parts.push(format!("未归属旧任务 {unowned_count} 个"));
    }
    if other_member_count > 0 {
        parts.push(format!("其他档案 {other_member_count} 个"));
    }

    ScopePlan {
        scope_label: scope.label(),
        delete_files,
        items,
        actionable_count,
        estimated_bytes,
        other_member_count,
        unowned_count,
        skip_summary,
        skip_summary_text: parts.join("、"),
    }
}

/// 快照是否仍与预览一致（执行前调用，变化则拒绝）。
pub fn snapshot_matches(expected: Option<&DownloadPathSnapshot>, actual: &DownloadPathSnapshot) -> bool {
    match expected {
        None => true,
        Some(e) => {
            e.normalized_path == actual.normalized_path
                && e.exists == actual.exists
                && e.size == actual.size
                && e.modified_ms == actual.modified_ms
                && e.is_link == actual.is_link
                && e.is_directory == actual.is_directory
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(id: &str, path: &str, member: &str) -> DownloadRecordView {
        DownloadRecordView {
            id: id.into(),
            title: format!("影片 {id}"),
            file_path: path.into(),
            estimated_bytes: 4096,
            resource_kind: "offlineCopy".into(),
            ownership: "member".into(),
            member_id: member.into(),
            retained: false,
            scope_kind: "subscription".into(),
            subscription_id: "sub1".into(),
            media_scope_id: String::new(),
        }
    }

    #[test]
    fn path_inside_root_rejects_prefix_sibling_and_traversal() {
        let root = "C:/AppData/downloads".to_string();
        assert!(is_path_inside_root(&root, r"C:\AppData\downloads\a.mp4"));
        assert!(is_path_inside_root(&root, "C:/AppData/downloads"));
        assert!(!is_path_inside_root(&root, "C:/AppData/downloads2/a.mp4"));
        assert!(!is_path_inside_root(&root, "C:/AppData/downloads/../a.mp4"));
        assert_eq!(normalize_path("C:/AppData/downloads/../a.mp4"), "C:/AppData/a.mp4");
    }

    #[test]
    fn blocks_external_original_retained_symlink_and_shared() {
        let roots = vec!["C:/AppData/downloads".into()];
        let mut r = rec("1", "C:/AppData/downloads/a.mp4", "m1");
        let all = vec![r.clone()];
        assert!(evaluate_delete_decision(&r, &all, &roots, &HashSet::new(), &HashSet::new(), false, false, None).allowed);

        r.resource_kind = "externalOriginal".into();
        assert_eq!(evaluate_delete_decision(&r, &all, &roots, &HashSet::new(), &HashSet::new(), false, false, None).reason, "externalOriginal");

        r.resource_kind = "offlineCopy".into();
        r.retained = true;
        assert_eq!(evaluate_delete_decision(&r, &all, &roots, &HashSet::new(), &HashSet::new(), false, false, None).reason, "protectedRetained");

        r.retained = false;
        let snap = DownloadPathSnapshot { normalized_path: r.file_path.clone(), exists: true, is_link: true, ..Default::default() };
        assert_eq!(evaluate_delete_decision(&r, &all, &roots, &HashSet::new(), &HashSet::new(), false, false, Some(&snap)).reason, "symlinkOrJunction");

        let in_use: HashSet<String> = [r.file_path.clone()].into_iter().collect();
        assert_eq!(evaluate_delete_decision(&r, &all, &roots, &in_use, &HashSet::new(), false, false, None).reason, "inUse");

        let other = rec("2", "C:/AppData/downloads/a.mp4", "m1");
        assert_eq!(evaluate_delete_decision(&r, &[r.clone(), other], &roots, &HashSet::new(), &HashSet::new(), false, false, None).reason, "sharedReference");
    }

    #[test]
    fn scope_plan_is_member_isolated_and_summarizes_skips() {
        let roots = vec!["C:/AppData/downloads".into()];
        let mut r1 = rec("1", "C:/AppData/downloads/1.mp4", "m1");
        r1.retained = true;
        let r2 = rec("2", "C:/AppData/downloads/2.mp4", "m1");
        let r3 = rec("3", "C:/AppData/downloads/3.mp4", "m2");
        let all = vec![r1, r2, r3];
        let scope = DownloadScope { member_id: "m1".into(), scope_kind: "subscription".into(), subscription_id: "sub1".into(), ..Default::default() };
        let snap = DownloadPathSnapshot { normalized_path: "C:/AppData/downloads/2.mp4".into(), exists: true, size: 8192, modified_ms: 1, ..Default::default() };
        let snaps: HashMap<String, DownloadPathSnapshot> = [("2".into(), snap)].into_iter().collect();
        let plan = build_scope_plan(&scope, &all, &roots, &HashSet::new(), &HashSet::new(), &snaps, true);
        assert_eq!(plan.actionable_count, 1);
        assert_eq!(plan.estimated_bytes, 8192);
        assert_eq!(plan.other_member_count, 1);
        assert_eq!(plan.skip_summary.get("protectedRetained"), Some(&1));
        assert!(plan.skip_summary_text.contains("保留项 1 个"));
    }

    #[test]
    fn snapshot_change_is_detected() {
        let a = DownloadPathSnapshot { normalized_path: "C:/a.mp4".into(), exists: true, size: 100, modified_ms: 1, ..Default::default() };
        let b = DownloadPathSnapshot { size: 200, ..a.clone() };
        assert!(snapshot_matches(Some(&a), &a));
        assert!(!snapshot_matches(Some(&a), &b));
        assert!(snapshot_matches(None, &b));
    }

    #[test]
    fn delete_outcome_and_cleanup_summary_match_upstream() {
        let ok = DeleteOutcome { allowed: true, deleted: true, reclaimed_bytes: 1024, reason: String::new(), message: String::new() };
        let blocked = DeleteOutcome { allowed: false, deleted: false, reclaimed_bytes: 0, reason: "protectedRetained".into(), message: "保留".into() };
        let views = vec![delete_outcome_view(&ok, false), delete_outcome_view(&blocked, false)];
        assert_eq!(views[0]["removedRecord"], true);
        assert_eq!(views[0]["deletedFile"], true);
        assert_eq!(views[1]["skipped"], true);
        let sum = cleanup_summary(true, &views);
        assert_eq!(sum["activeTask"], true);
        assert_eq!(sum["removedRecords"], 1);
        assert_eq!(sum["deletedFiles"], 1);
        assert_eq!(sum["cacheReclaimedBytes"], 1024);
    }
}
