//! aria2 下载任务管理器（对齐上游 `lib/services/torrent/download_manager.dart`）。
//!
//! - `refresh` 合并 active / waiting / stopped 三路状态并按 gid 去重；
//! - `add` 磁力只下元数据并暂停，等待上层按文件清单 select-file；
//! - `remove_task` 活动任务先 `remove` 再 `removeDownloadResult`，**绝不删除已下载文件**；
//! - `clear_finished` 只清 complete/error/removed 记录，不动正在下载的任务。

use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

use serde_json::{json, Value};
use tokio::sync::Mutex;

use super::aria2_args;
use super::aria2_sidecar as sidecar;

fn refresh_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn int_of(v: Option<&Value>) -> i64 {
    aria2_args::rpc_int(v)
}

fn str_of(v: Option<&Value>) -> String {
    v.and_then(Value::as_str).unwrap_or("").to_string()
}

/// 归一化单条 aria2 状态为前端任务视图。
pub fn normalize_task(raw: &Value) -> Value {
    let gid = str_of(raw.get("gid"));
    let status = str_of(raw.get("status"));
    let total = int_of(raw.get("totalLength"));
    let completed = int_of(raw.get("completedLength"));
    let progress = if total > 0 {
        ((completed as f64 / total as f64) * 10000.0).round() as i64
    } else {
        0
    };
    let name = raw
        .get("files")
        .and_then(Value::as_array)
        .and_then(|files| files.first())
        .and_then(|f| f.get("path"))
        .and_then(Value::as_str)
        .and_then(|p| p.rsplit(['/', '\\']).next())
        .unwrap_or("")
        .to_string();
    json!({
        "gid": gid,
        "name": name,
        "status": status,
        "totalLength": total,
        "completedLength": completed,
        "downloadSpeed": int_of(raw.get("downloadSpeed")),
        "uploadSpeed": int_of(raw.get("uploadSpeed")),
        "connections": int_of(raw.get("connections")),
        "numSeeders": int_of(raw.get("numSeeders")),
        "errorCode": str_of(raw.get("errorCode")),
        "errorMessage": str_of(raw.get("errorMessage")),
        "progressBp": progress,
        "finished": is_finished(&status),
    })
}

pub fn is_finished(status: &str) -> bool {
    matches!(status, "complete" | "error" | "removed")
}

/// 合并三路列表：active 优先，按 gid 去重并保序。
pub fn merge_tasks(active: &[Value], waiting: &[Value], stopped: &[Value]) -> Vec<Value> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for group in [active, waiting, stopped] {
        for raw in group {
            let gid = str_of(raw.get("gid"));
            if gid.is_empty() || !seen.insert(gid) {
                continue;
            }
            out.push(normalize_task(raw));
        }
    }
    out
}

pub fn normalize_global_stat(stat: &Value) -> Value {
    json!({
        "downloadSpeed": int_of(stat.get("downloadSpeed")),
        "uploadSpeed": int_of(stat.get("uploadSpeed")),
        "numActive": int_of(stat.get("numActive")),
        "numWaiting": int_of(stat.get("numWaiting")),
        "numStopped": int_of(stat.get("numStopped")),
    })
}

pub struct ManagerSnapshot {
    pub tasks: Vec<Value>,
    pub stat: Value,
}

pub async fn refresh() -> Result<ManagerSnapshot, String> {
    let _guard = refresh_lock().lock().await;
    let active = sidecar::tell_active().await?;
    let waiting = sidecar::tell_waiting(0, 200).await?;
    let stopped = sidecar::tell_stopped(0, 200).await?;
    let stat = sidecar::global_stat().await.unwrap_or(Value::Null);
    Ok(ManagerSnapshot {
        tasks: merge_tasks(&active, &waiting, &stopped),
        stat: normalize_global_stat(&stat),
    })
}

/// 添加下载任务；磁力默认 `pause-metadata=true` 等待选文件。
pub async fn add(uri: &str, dir: Option<&str>, pause_metadata: bool) -> Result<String, String> {
    let text = uri.trim();
    if text.is_empty() {
        return Err("请填写下载地址或磁力链接".into());
    }
    let mut options = BTreeMap::new();
    if let Some(d) = dir.map(str::trim).filter(|s| !s.is_empty()) {
        options.insert("dir".into(), d.to_string());
    }
    if text.to_ascii_lowercase().starts_with("magnet:") && pause_metadata {
        options.insert("pause-metadata".into(), "true".into());
    }
    let gid = if text.to_ascii_lowercase().starts_with("magnet:") {
        sidecar::add_magnet(text, &options).await?
    } else {
        sidecar::add_download(&[text.to_string()], &options).await?
    };
    Ok(gid)
}

pub async fn pause_task(gid: &str) -> Result<(), String> {
    sidecar::pause(gid).await
}

pub async fn resume_task(gid: &str) -> Result<(), String> {
    sidecar::unpause(gid).await
}

pub async fn remove_task(gid: &str) -> Result<(), String> {
    let _ = sidecar::remove(gid).await;
    let _ = sidecar::remove_download_result(gid).await;
    Ok(())
}

pub async fn clear_finished() -> Result<usize, String> {
    let snap = refresh().await?;
    let mut removed = 0usize;
    for task in snap.tasks {
        if task.get("finished").and_then(Value::as_bool) == Some(true) {
            let gid = str_of(task.get("gid"));
            if sidecar::remove_download_result(&gid).await.is_ok() {
                removed += 1;
            }
        }
    }
    Ok(removed)
}

pub async fn pause_all() -> Result<(), String> {
    sidecar::pause_all().await
}

pub async fn resume_all() -> Result<(), String> {
    sidecar::unpause_all().await
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "mergeTasks" => {
            let arr = |k: &str| q.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
            let tasks = merge_tasks(&arr("active"), &arr("waiting"), &arr("stopped"));
            json!({ "tasks": tasks })
        }
        "globalStat" => normalize_global_stat(q.get("stat").unwrap_or(&Value::Null)),
        "isFinished" => json!({ "finished": is_finished(q.get("status").and_then(Value::as_str).unwrap_or("")) }),
        "normalizeTask" => normalize_task(q.get("task").unwrap_or(q)),
        _ => json!({ "error": "unknown download_manager action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_dedups_by_gid_and_active_wins() {
        let active = vec![json!({"gid":"g1","status":"active","totalLength":"100","completedLength":"50"})];
        let waiting = vec![json!({"gid":"g2","status":"waiting"})];
        let stopped = vec![
            json!({"gid":"g1","status":"complete","totalLength":"100","completedLength":"100"}),
            json!({"gid":"g3","status":"error","errorCode":"1"}),
        ];
        let tasks = merge_tasks(&active, &waiting, &stopped);
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[0]["status"], "active");
        assert_eq!(tasks[0]["progressBp"], 5000);
        assert_eq!(tasks[2]["finished"], true);
    }

    #[test]
    fn finished_states_are_complete_error_removed() {
        assert!(is_finished("complete"));
        assert!(is_finished("error"));
        assert!(is_finished("removed"));
        assert!(!is_finished("active"));
        assert!(!is_finished("paused"));
    }

    #[test]
    fn global_stat_normalizes_string_numbers() {
        let v = normalize_global_stat(&json!({"downloadSpeed":"2048","numActive":2}));
        assert_eq!(v["downloadSpeed"], 2048);
        assert_eq!(v["numActive"], 2);
    }
}
