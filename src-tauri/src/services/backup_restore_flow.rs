//! 备份恢复四态流程（对齐上游 `lib/ui/widgets/backup_restore_flow.dart`）。
//!
//! 校验 → 脱敏预览 → 用户确认 → 应用前二次校验 → 执行；
//! 普通设置与沉浸设置共用同一决策，确认按钮不能绕过校验，
//! 恢复失败不得把部分写入当作成功。

use serde_json::{json, Value};

use super::backup_data::normalize_backup;
use super::backup_import_policy::{
    decide_backup_import, prepare_backup_restore_data, BackupImportAction, BackupImportFormat,
};

pub fn result(outcome: &str, message: &str, decision: Option<Value>) -> Value {
    json!({
        "outcome": outcome,
        "message": message,
        "decision": decision,
    })
}

/// 第一阶段：校验原始备份并生成脱敏预览文本（不显示凭据）。
pub fn preview(raw_text: &str) -> Value {
    let normalized = match normalize_backup(raw_text) {
        Ok(n) => n,
        Err(e) => {
            return result("rejected", &format!("导入备份失败：{e}"), None);
        }
    };
    let decision = decide_backup_import(raw_text, false);
    if decision.format == BackupImportFormat::Unknown || decision.has_corrupted() {
        let reason = if decision.has_corrupted() {
            decision
                .categories
                .iter()
                .filter(|c| c.action == BackupImportAction::RejectCorrupted)
                .map(|c| format!("{}({})", c.category, c.reason))
                .collect::<Vec<_>>()
                .join("、")
        } else {
            "未知或无效的备份格式".into()
        };
        return result(
            "rejected",
            &format!("备份校验未通过，未导入：{reason}"),
            Some(decision_json(&decision)),
        );
    }
    let preview_text = format!(
        "{}\n\n将严格按上方逐类结果执行：只有备份中明确提供且经确认的类别会替换或清空；\
缺失或未提供的类别保留本地，不会清空。订阅档案与播放设置如备份提供则按备份恢复，\
未提供则保留本地。\n备份文件里的网盘凭据是明文，请只导入你信任的文件。",
        decision.preview_lines().join("\n")
    );
    json!({
        "outcome": "needsConfirm",
        "message": preview_text,
        "normalized": normalized.native,
        "decision": decision_json(&decision),
    })
}

/// 第二阶段：用户确认后再次校验并生成恢复 payload（不触碰磁盘）。
pub fn confirm(raw_text: &str, confirmed: bool) -> Value {
    if !confirmed {
        return result("cancelled", "已取消导入", None);
    }
    let normalized = match normalize_backup(raw_text) {
        Ok(n) => n,
        Err(e) => {
            return result("rejected", &format!("导入备份失败：{e}"), None);
        }
    };
    let decision = decide_backup_import(raw_text, true);
    if decision.format == BackupImportFormat::Unknown || decision.has_corrupted() {
        return result("rejected", "备份校验未通过，未导入", Some(decision_json(&decision)));
    }
    let payload = prepare_backup_restore_data(&normalized.native, &decision);
    json!({
        "outcome": "ready",
        "message": "设置备份已就绪",
        "payload": payload,
        "decision": decision_json(&decision),
    })
}

fn decision_json(decision: &super::backup_import_policy::BackupImportDecision) -> Value {
    json!({
        "format": decision.format.wire(),
        "hasCorrupted": decision.has_corrupted(),
        "needsConfirmation": decision.needs_confirmation(),
        "previewLines": decision.preview_lines(),
        "categories": decision.categories.iter().map(|c| json!({
            "category": c.category,
            "action": c.action.wire(),
            "reason": c.reason,
            "count": c.imported_value.len(),
        })).collect::<Vec<_>>(),
    })
}

/// 上游 `MemberBackupService._mergeFavorites / _mergeEpisodeStates / _mergeBookmarks` 与
/// `HistoryProgressApplier._mergeEpisodeWatchStates` 1:1 委托。
pub fn merge_favorites(q: &Value) -> Value {
    super::v373_private_algorithm_ops::merge_favorites_delegate(q)
}
pub fn merge_episode_states(q: &Value) -> Value {
    super::v373_private_algorithm_ops::merge_episode_states_delegate(q)
}
pub fn merge_bookmarks(q: &Value) -> Value {
    super::v373_private_algorithm_ops::merge_bookmarks_delegate(q)
}
pub fn merge_episode_watch_states(q: &Value) -> Value {
    super::v373_private_algorithm_ops::merge_episode_watch_states_delegate(q)
}

pub fn handle(q: &Value) -> Value {
    let raw_text = q.get("rawText").and_then(Value::as_str).unwrap_or("");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "mergeFavorites" => merge_favorites(q),
        "mergeEpisodeStates" => merge_episode_states(q),
        "mergeBookmarks" => merge_bookmarks(q),
        "mergeEpisodeWatchStates" => merge_episode_watch_states(q),
        "preview" => preview(raw_text),
        "confirm" => confirm(raw_text, q.get("confirmed").and_then(Value::as_bool).unwrap_or(false)),
        _ => json!({ "error": "unknown backup_restore_flow action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_is_rejected_before_confirm() {
        let p = preview("not a backup");
        assert_eq!(p["outcome"], "rejected");
        assert!(p["message"].as_str().unwrap().contains("导入备份失败"));
    }

    #[test]
    fn cancel_never_prepares_payload() {
        let c = confirm("{}", false);
        assert_eq!(c["outcome"], "cancelled");
        assert!(c.get("payload").is_none());
    }

    #[test]
    fn valid_backup_previews_then_confirms() {
        let raw = r#"{"kind":"kniephos-backup","version":1,"favorites":[{"key":"site|1","name":"A"}]}"#;
        let p = preview(raw);
        assert_eq!(p["outcome"], "needsConfirm");
        assert!(p["message"].as_str().unwrap().contains("收藏"));
        let c = confirm(raw, true);
        assert_eq!(c["outcome"], "ready");
        assert!(c["payload"].get("history").is_none());
    }
}
