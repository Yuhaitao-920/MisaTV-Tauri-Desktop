//! 上游 `services/download/video_download_manager.dart` 剩余 8 项方法（v3.29）。
//!
//! 覆盖 `resetReclaimedBytes`、`ensureWatchedCleanupsLoaded`、`enqueueBatch`、
//! `remainingDiskBytes`、`deleteManagedCopy`、`verifyCompletedFiles`、
//! `resumePendingWatchedCleanupsOnRestart`、`notifyListeners`。
//! 关键约束：稳定身份 + canonicalEpisodeToken 去重、成员作用域隔离、
//! 单飞重验（identical 守卫）、托管副本删除门禁与删除后记录复位、持久化后清终态队列。

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::download_identity::{canonical_episode_token, validate_request_identity};
use super::video_download_lifecycle::actor_rejection;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

/// 对齐 `_memberRejection`：发起成员必须非空、与当前档案一致且有下载许可。
pub fn member_rejection(
    member_id: &str,
    current_member: Option<&str>,
    permission_allowed: Option<bool>,
) -> Option<&'static str> {
    let member = member_id.trim();
    if member.is_empty() {
        return Some("缺少发起成员");
    }
    if let Some(cur) = current_member {
        if cur != member {
            return Some("当前档案已切换，已拒绝为其他成员执行操作");
        }
    }
    if let Some(allowed) = permission_allowed {
        if !allowed {
            return Some("当前档案没有下载或访问该内容的许可");
        }
    }
    None
}

/// 对齐 `enqueueBatch` 的 7 段身份键（canonical token 归一化）。
pub fn identity_key(identity: &Value) -> String {
    let token = canonical_episode_token(s(identity, "episodeToken"));
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        s(identity, "memberId"),
        s(identity, "scopeKind"),
        s(identity, "subscriptionId"),
        s(identity, "mediaScopeId"),
        s(identity, "workId"),
        token,
        s(identity, "versionId")
    )
}

/// 对齐 `deleteManagedCopy` 删除成功后记录复位字段（不删记录本身）。
pub fn reset_record_after_copy_delete(record: &mut Value, now: i64) {
    let obj = match record.as_object_mut() {
        Some(o) => o,
        None => return,
    };
    obj.insert("status".into(), json!("paused"));
    obj.insert("pausedByUser".into(), json!(true));
    obj.insert("stage".into(), json!("本地副本已删除"));
    obj.insert("filePath".into(), json!(""));
    obj.insert("receivedBytes".into(), json!(0));
    obj.insert("totalBytes".into(), json!(0));
    obj.insert("completedSegments".into(), json!(0));
    obj.insert("totalSegments".into(), json!(0));
    obj.insert("verification".into(), json!("unverified"));
    obj.insert("contentSha256".into(), json!(""));
    obj.insert("verifiedAt".into(), json!(0));
    obj.insert("verifiedBytes".into(), json!(0));
    obj.insert("failureCode".into(), json!("none"));
    obj.insert("error".into(), json!(""));
    obj.insert("updatedAt".into(), json!(now));
}

/// 对齐 `remainingDiskBytes`：注入的空间探测优先，否则按下载目录探测。
pub fn remaining_disk_bytes(
    download_dir: &str,
    provider_bytes: Option<i64>,
    disk_bytes: Option<i64>,
) -> Option<i64> {
    if let Some(v) = provider_bytes {
        return Some(v);
    }
    if download_dir.trim().is_empty() {
        return None;
    }
    disk_bytes
}

/// 对齐 `HlsEpisodeCounters`/`VideoDownloadManager` 重验 stamp 计算。
pub fn verified_stamp(path: &str, size: i64, modified_ms: i64) -> String {
    format!("{path}|{size}|{modified_ms}")
}

#[derive(Clone, Debug, Default)]
pub struct VideoDownloadManagerOps {
    pub reclaimed_bytes: i64,
    pub loaded: bool,
    pub watched_holds_loaded: bool,
    pub disposed: bool,
    pub verifying: bool,
    pub verifying_generation: i64,
    pub records: Vec<Value>,
    pub watched_holds: BTreeMap<String, Value>,
    pub active_tasks: Vec<String>,
    pub preparing: Vec<String>,
    pub verified_stamps: BTreeMap<String, String>,
    pub notify_count: i64,
    pub save_count: i64,
    pub pump_count: i64,
}

impl VideoDownloadManagerOps {
    pub fn load_if_needed(&mut self, persisted: &[Value]) {
        if self.loaded {
            return;
        }
        self.records = persisted.to_vec();
        self.loaded = true;
    }

    fn notify_listeners(&mut self) {
        if self.disposed {
            return;
        }
        self.notify_count += 1;
    }

    fn save_now(&mut self) {
        self.save_count += 1;
    }

    fn save_soon(&mut self) {
        self.save_count += 1;
    }

    fn pump_queue(&mut self) {
        self.pump_count += 1;
    }

    pub fn reset_reclaimed_bytes(&mut self) -> i64 {
        self.reclaimed_bytes = 0;
        self.reclaimed_bytes
    }

    pub fn ensure_watched_cleanups_loaded(&mut self) -> bool {
        let was = self.watched_holds_loaded;
        self.watched_holds_loaded = true;
        !was
    }

    /// 对齐 `VideoDownloadManager.enqueueBatch`。
    pub fn enqueue_batch(&mut self, q: &Value) -> Value {
        let items = q
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut results = Vec::with_capacity(items.len());
        if b(q, "kIsWeb") || b(q, "isWeb") {
            for _ in &items {
                results.push(json!({
                    "created": false, "duplicate": false, "error": "浏览器版不支持下载视频，请使用桌面版"
                }));
            }
            return batch_result(&results);
        }
        let persisted = q
            .get("persistedRecords")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        self.load_if_needed(&persisted);
        let download_dir = s(q, "videoDownloadDir");
        let source_refresh = b(q, "sourceRefresh");
        let current_member = q.get("currentMemberId").and_then(Value::as_str);
        let permission_allowed = q.get("permissionAllowed").and_then(Value::as_bool);
        let mut changed = false;
        for item in &items {
            let Some(identity) = item.get("identity") else {
                results.push(json!({
                    "created": false, "duplicate": false, "error": "缺少稳定身份，无法加入批量下载"
                }));
                continue;
            };
            if let Err(invalid) = validate_request_identity(identity) {
                results.push(json!({
                    "created": false, "duplicate": false, "error": invalid
                }));
                continue;
            }
            if download_dir.trim().is_empty() {
                results.push(json!({
                    "created": false, "duplicate": false,
                    "error": "还没有可用的下载目录（边播缓存未启用）"
                }));
                continue;
            }
            if s(item, "url").trim().is_empty() && !source_refresh {
                results.push(json!({
                    "created": false, "duplicate": false,
                    "error": "缺少下载地址，且没有来源刷新适配器"
                }));
                continue;
            }
            if let Some(rejection) =
                member_rejection(s(identity, "memberId"), current_member, permission_allowed)
            {
                results.push(json!({
                    "created": false, "duplicate": false, "error": rejection
                }));
                continue;
            }
            let key = identity_key(identity);
            let existing = self
                .records
                .iter()
                .find(|r| s(r, "identityKey") == key)
                .cloned();
            if let Some(existing) = existing {
                results.push(json!({
                    "record": existing, "created": false, "duplicate": true, "error": ""
                }));
                continue;
            }
            let id = format!("dl-{}", self.records.len() + 1);
            let item_url = s(item, "url");
            let item_source_url = s(item, "sourceUrl");
            let record = json!({
                "id": id,
                "identityKey": key,
                "title": s(item, "title"),
                "url": item_url,
                "sourceUrl": if item_source_url.trim().is_empty() { item_url } else { item_source_url },
                "headers": item.get("headers").cloned().unwrap_or_else(|| json!({})),
                "provider": s(item, "provider"),
                "hls": b(item, "hls"),
                "identity": identity,
                "memberId": s(identity, "memberId"),
                "resourceKind": if s(item, "resourceKind").is_empty() { "offlineCopy" } else { s(item, "resourceKind") },
                "retained": b(item, "retained"),
                "status": "queued",
                "queued": true,
                "stage": "排队中",
                "filePath": "",
                "updatedAt": now_ms(),
            });
            self.records.insert(0, record.clone());
            results.push(json!({
                "record": record, "created": true, "duplicate": false, "error": ""
            }));
            changed = true;
        }
        if changed {
            self.notify_listeners();
            self.save_soon();
            self.pump_queue();
        }
        batch_result(&results)
    }

    /// 对齐 `VideoDownloadManager.deleteManagedCopy`：权限/占用/托管门禁 + 删除后记录复位。
    pub fn delete_managed_copy(&mut self, q: &Value) -> Value {
        let persisted = q
            .get("persistedRecords")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        self.load_if_needed(&persisted);
        self.ensure_watched_cleanups_loaded();
        let id = s(q, "id");
        let Some(record) = self.records.iter().find(|r| s(r, "id") == id).cloned() else {
            return delete_outcome(false, false, 0, "missing", "任务不存在");
        };
        let current = q.get("currentMemberId").and_then(Value::as_str);
        let actor = q.get("actingMemberId").and_then(Value::as_str);
        let (reason, message) = actor_rejection(
            current,
            actor,
            s(&record, "memberId"),
            s(&record, "ownership") == "legacyUnowned",
            b(q, "allowUnowned"),
            b(q, "permissionAllowed"),
        );
        if reason != "none" {
            return delete_outcome(false, false, 0, reason, message);
        }
        if self.active_tasks.iter().any(|x| x == id) || self.preparing.iter().any(|x| x == id) {
            return delete_outcome(false, false, 0, "inUse", "任务正在下载，请先暂停或取消");
        }
        let outcome = self.delete_record_file(&record, q);
        if b(&outcome, "deleted") {
            if let Some(target) = self.records.iter_mut().find(|r| s(r, "id") == id) {
                reset_record_after_copy_delete(target, now_ms());
            }
            self.verified_stamps.remove(id);
            self.notify_listeners();
            self.save_now();
        }
        outcome
    }

    /// `deleteRecordFile` 的服务层门禁：托管根目录 + 路径与快照 + 共享引用。
    fn delete_record_file(&mut self, record: &Value, q: &Value) -> Value {
        let id = s(record, "id");
        let path = s(record, "filePath").trim().to_string();
        if path.is_empty() {
            return delete_outcome(false, false, 0, "emptyPath", "任务没有关联的本地文件");
        }
        let roots: Vec<String> = q
            .get("managedRoots")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let normalized = path.replace('\\', "/").to_lowercase();
        if roots.is_empty()
            || !roots.iter().any(|r| {
                let root = r.replace('\\', "/").trim_end_matches('/').to_lowercase();
                normalized.starts_with(&format!("{root}/"))
            })
        {
            return delete_outcome(
                false,
                false,
                0,
                "outsideManagedRoot",
                "文件不在受控下载目录内，拒绝删除",
            );
        }
        let snapshots = q
            .get("snapshots")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let snap = snapshots
            .iter()
            .find(|x| s(x, "path") == path)
            .unwrap_or(&Value::Null);
        if !b(snap, "exists") {
            return delete_outcome(false, false, 0, "missing", "文件不存在，无需删除");
        }
        if b(snap, "isDirectory") {
            return delete_outcome(
                false,
                false,
                0,
                "notAFile",
                "目标是目录而不是下载文件，拒绝删除",
            );
        }
        if b(snap, "isLink") {
            return delete_outcome(
                false,
                false,
                0,
                "symlinkOrJunction",
                "文件是符号链接或目录联接，拒绝删除",
            );
        }
        let shared: Vec<String> = q
            .get("sharedPaths")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let in_use: Vec<String> = q
            .get("inUsePaths")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let lower = normalized.clone();
        if in_use
            .iter()
            .any(|p| p.replace('\\', "/").to_lowercase() == lower)
        {
            return delete_outcome(false, false, 0, "inUse", "文件正在播放或被占用，暂不删除");
        }
        if shared
            .iter()
            .any(|p| p.replace('\\', "/").to_lowercase() == lower)
            || self.records.iter().any(|r| {
                s(r, "id") != id
                    && !s(r, "filePath").is_empty()
                    && s(r, "filePath").replace('\\', "/").to_lowercase() == lower
            })
        {
            return delete_outcome(
                false,
                false,
                0,
                "sharedReference",
                "文件被其他下载任务引用，不能单独删除",
            );
        }
        let reclaimed = i(snap, "size").max(0);
        self.reclaimed_bytes += reclaimed;
        delete_outcome(true, true, reclaimed, "none", "")
    }

    /// 对齐 `verifyCompletedFiles` + `_doVerifyCompletedFiles` 单飞与 stamp 跳过。
    pub fn verify_completed_files(&mut self, q: &Value) -> Value {
        if self.verifying {
            return json!({
                "reusedPending": true,
                "started": false,
                "generation": self.verifying_generation,
                "verifications": [],
            });
        }
        let persisted = q
            .get("persistedRecords")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        self.load_if_needed(&persisted);
        if self.verifying {
            return json!({
                "reusedPending": true,
                "started": false,
                "generation": self.verifying_generation,
                "verifications": [],
            });
        }
        let force = b(q, "force");
        self.verifying = true;
        self.verifying_generation += 1;
        let gen = self.verifying_generation;
        let verifications = self.do_verify_completed_files(force, q);
        self.verifying = false;
        json!({
            "reusedPending": false,
            "started": true,
            "generation": gen,
            "verifications": verifications,
        })
    }

    fn do_verify_completed_files(&mut self, force: bool, q: &Value) -> Vec<Value> {
        let snapshots = q
            .get("snapshots")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let snapshot = self.records.clone();
        let mut results = Vec::new();
        let mut changed = false;
        for record in snapshot {
            if s(&record, "status") != "completed"
                || s(&record, "verification") != "verified"
                || s(&record, "filePath").trim().is_empty()
            {
                continue;
            }
            let id = s(&record, "id");
            let path = s(&record, "filePath");
            let info = snapshots
                .iter()
                .find(|x| s(x, "path") == path)
                .unwrap_or(&Value::Null);
            let size = i(info, "size");
            let modified = i(info, "modifiedMs");
            let stamp = verified_stamp(path, if b(info, "exists") { size } else { -1 }, modified);
            if !force && self.verified_stamps.get(id).map(|x| x.as_str()) == Some(stamp.as_str()) {
                continue;
            }
            let ok = b(info, "exists")
                && !b(info, "isDirectory")
                && !b(info, "isLink")
                && b(info, "insideRoot")
                && (!info.get("sizeBytes").map(|v| v.is_i64()).unwrap_or(false)
                    || size == i(&record, "totalBytes"));
            let reason = if ok {
                "none"
            } else {
                if !b(info, "exists") {
                    "missing"
                } else {
                    "verificationFailed"
                }
            };
            let message = if ok { "" } else { "本地副本校验失败" };
            results.push(json!({
                "recordId": id,
                "ok": ok,
                "reason": reason,
                "message": message,
                "sizeBytes": if b(info, "exists") { size.max(0) } else { 0 },
            }));
            if ok {
                self.verified_stamps.insert(id.to_string(), stamp);
                continue;
            }
            if let Some(target) = self.records.iter_mut().find(|r| s(r, "id") == id) {
                let obj = match target.as_object_mut() {
                    Some(o) => o,
                    None => continue,
                };
                obj.insert("status".into(), json!("failed"));
                obj.insert("verification".into(), json!("failed"));
                obj.insert("failureCode".into(), json!("verificationFailed"));
                obj.insert("error".into(), json!(message));
                obj.insert("stage".into(), json!("校验失败"));
                obj.insert("updatedAt".into(), json!(now_ms()));
            }
            self.verified_stamps.remove(id);
            changed = true;
        }
        if self.disposed {
            return results;
        }
        if changed {
            self.notify_listeners();
            self.save_now();
        }
        results
    }

    /// 对齐 `resumePendingWatchedCleanupsOnRestart` + `retryPendingWatchedCleanups`。
    pub fn resume_pending_watched_cleanups_on_restart(&mut self, q: &Value) -> Value {
        let persisted = q
            .get("persistedRecords")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        self.load_if_needed(&persisted);
        self.ensure_watched_cleanups_loaded();
        let member_id = s(q, "memberId");
        let is_child = b(q, "isChild");
        let current = q.get("currentMemberId").and_then(Value::as_str);
        let actor = q.get("actingMemberId").and_then(Value::as_str);
        let pending: Vec<Value> = self
            .watched_holds
            .values()
            .filter(|h| s(h, "memberId") == member_id)
            .cloned()
            .collect();
        if !b(q, "autoCleanWatched") {
            return json!({
                "memberId": member_id, "enabled": false, "skippedReason": "disabled",
                "isChild": is_child, "holds": pending, "reclaimedBytes": 0,
            });
        }
        if (actor.is_some_and(|a| !a.is_empty() && a != member_id))
            || matches!(current, Some(c) if c != member_id)
        {
            return json!({
                "memberId": member_id, "enabled": true, "skippedReason": "memberChanged",
                "isChild": is_child, "holds": pending, "reclaimedBytes": 0,
            });
        }
        if let Some(allowed) = q.get("permissionAllowed").and_then(Value::as_bool) {
            if !allowed {
                return json!({
                    "memberId": member_id, "enabled": true, "skippedReason": "permissionDenied",
                    "isChild": is_child, "holds": pending, "reclaimedBytes": 0,
                });
            }
        }
        let filter_id = s(q, "recordId");
        let mut reclaimed = 0i64;
        let mut deleted_records = 0i64;
        let mut deleted_files = 0i64;
        let mut remaining = Vec::new();
        for hold in pending {
            let id = s(&hold, "recordId");
            if !filter_id.is_empty() && id != filter_id {
                continue;
            }
            let record = self.records.iter().find(|r| s(r, "id") == id);
            let outcome = match record {
                Some(rec) => self.delete_managed_copy(&json!({
                    "id": id,
                    "currentMemberId": member_id,
                    "actingMemberId": actor,
                    "permissionAllowed": true,
                    "allowUnowned": false,
                    "managedRoots": q.get("managedRoots").cloned().unwrap_or(Value::Null),
                    "snapshots": q.get("snapshots").cloned().unwrap_or(Value::Null),
                    "sharedPaths": q.get("sharedPaths").cloned().unwrap_or(Value::Null),
                    "inUsePaths": q.get("inUsePaths").cloned().unwrap_or(Value::Null),
                })),
                None => delete_outcome(false, false, 0, "missing", "任务不存在"),
            };
            if b(&outcome, "deleted") {
                reclaimed += i(&outcome, "reclaimedBytes");
                deleted_records += 1;
                if b(&outcome, "fileDeleted") {
                    deleted_files += 1;
                }
                self.watched_holds.remove(id);
            } else {
                remaining.push(hold);
            }
        }
        json!({
            "memberId": member_id,
            "enabled": true,
            "skippedReason": "",
            "isChild": is_child,
            "holds": remaining,
            "reclaimedBytes": reclaimed,
            "deletedRecords": deleted_records,
            "deletedFiles": deleted_files,
        })
    }
}

pub fn batch_result(items: &[Value]) -> Value {
    let mut added = 0i64;
    let mut duplicates = 0i64;
    let mut failed = 0i64;
    for it in items {
        if b(it, "created") {
            added += 1;
        }
        if b(it, "duplicate") {
            duplicates += 1;
        }
        if !s(it, "error").is_empty() {
            failed += 1;
        }
    }
    json!({
        "items": items, "added": added, "duplicates": duplicates,
        "failed": failed, "total": items.len(),
    })
}

pub fn delete_outcome(
    allowed: bool,
    deleted: bool,
    reclaimed: i64,
    reason: &str,
    message: &str,
) -> Value {
    json!({
        "allowed": allowed,
        "deleted": deleted,
        "fileDeleted": deleted,
        "reclaimedBytes": reclaimed,
        "reason": reason,
        "message": message,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let persisted = q
        .get("persistedRecords")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut mgr = VideoDownloadManagerOps {
        reclaimed_bytes: i(q, "reclaimedBytes"),
        disposed: b(q, "disposed"),
        loaded: b(q, "loaded"),
        watched_holds_loaded: b(q, "watchedHoldsLoaded"),
        active_tasks: q
            .get("activeTasks")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        preparing: q
            .get("preparing")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        watched_holds: q
            .get("watchedHolds")
            .and_then(Value::as_object)
            .map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default(),
        verified_stamps: q
            .get("verifiedStamps")
            .and_then(Value::as_object)
            .map(|o| {
                o.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect()
            })
            .unwrap_or_default(),
        ..VideoDownloadManagerOps::default()
    };
    let result = match action {
        "resetReclaimedBytes" => json!({ "reclaimedBytes": mgr.reset_reclaimed_bytes() }),
        "ensureWatchedCleanupsLoaded" => {
            json!({ "loadedNew": mgr.ensure_watched_cleanups_loaded() })
        }
        "enqueueBatch" => mgr.enqueue_batch(q),
        "remainingDiskBytes" => json!({ "bytes": remaining_disk_bytes(
            s(q, "videoDownloadDir"),
            q.get("providerBytes").and_then(Value::as_i64),
            q.get("diskBytes").and_then(Value::as_i64),
        ) }),
        "deleteManagedCopy" => mgr.delete_managed_copy(q),
        "verifyCompletedFiles" => mgr.verify_completed_files(q),
        "resumePendingWatchedCleanupsOnRestart" => {
            mgr.resume_pending_watched_cleanups_on_restart(q)
        }
        "notifyListeners" => {
            let before = mgr.notify_count;
            mgr.notify_listeners();
            json!({ "notified": !mgr.disposed, "count": mgr.notify_count.max(before) })
        }
        "memberRejection" => json!({ "error": member_rejection(
            s(q, "memberId"),
            q.get("currentMemberId").and_then(Value::as_str),
            q.get("permissionAllowed").and_then(Value::as_bool),
        ) }),
        "identityKey" => json!({ "key": identity_key(q.get("identity").unwrap_or(&Value::Null)) }),
        _ => json!({ "error": "unknown video_download_manager_ops action", "action": action }),
    };
    let mut out = result;
    if let Some(obj) = out.as_object_mut() {
        obj.insert("reclaimedBytesTotal".into(), json!(mgr.reclaimed_bytes));
        obj.insert("notifyCount".into(), json!(mgr.notify_count));
        obj.insert("saveCount".into(), json!(mgr.save_count));
        obj.insert("pumpCount".into(), json!(mgr.pump_count));
        obj.insert("loaded".into(), json!(mgr.loaded));
    }
    let _ = persisted;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(member: &str, work: &str, token: &str) -> Value {
        json!({
            "memberId": member, "scopeKind": "subscription",
            "subscriptionId": "sub-1", "mediaScopeId": "",
            "workId": work, "episodeToken": token, "versionId": "",
        })
    }

    #[test]
    fn reset_reclaimed_and_notify_respect_disposed() {
        let mut m = VideoDownloadManagerOps {
            reclaimed_bytes: 512,
            ..Default::default()
        };
        assert_eq!(m.reset_reclaimed_bytes(), 0);
        m.notify_listeners();
        assert_eq!(m.notify_count, 1);
        m.disposed = true;
        m.notify_listeners();
        assert_eq!(m.notify_count, 1);
    }

    #[test]
    fn enqueue_batch_validates_and_dedupes_by_canonical_token() {
        let mut m = VideoDownloadManagerOps::default();
        let id = identity("m1", "src|vod1", "S1-E1");
        let q = json!({
            "videoDownloadDir": "C:/downloads",
            "items": [
                {"title": "A", "url": "https://a/1.m3u8", "identity": id},
                {"title": "A dup", "url": "https://a/2.m3u8", "identity": identity("m1", "src|vod1", "S1E1")},
                {"title": "B", "url": "", "identity": identity("m1", "src|vod1", "S1-E2")},
                {"title": "C", "url": "https://c", "identity": identity("m1", "src|vod1", "IDX1")},
            ]
        });
        let r = m.enqueue_batch(&q);
        assert_eq!(r["added"], 1);
        assert_eq!(r["duplicates"], 1);
        assert_eq!(r["failed"], 2);
        assert_eq!(m.notify_count, 1);
        assert_eq!(m.pump_count, 1);
    }

    #[test]
    fn remaining_disk_bytes_provider_first_then_dir() {
        assert_eq!(remaining_disk_bytes("", Some(42), Some(99)), Some(42));
        assert_eq!(remaining_disk_bytes("C:/dl", None, Some(99)), Some(99));
        assert_eq!(remaining_disk_bytes("", None, Some(99)), None);
    }

    #[test]
    fn delete_managed_copy_blocks_in_use_and_resets_record() {
        let mut m = VideoDownloadManagerOps {
            loaded: true,
            watched_holds_loaded: true,
            records: vec![json!({
                "id": "dl-1", "memberId": "m1", "status": "completed",
                "filePath": "C:/dl/a.mp4", "totalBytes": 100,
                "verification": "verified", "contentSha256": "abc",
            })],
            active_tasks: vec!["dl-1".into()],
            ..Default::default()
        };
        let q = json!({"id": "dl-1", "currentMemberId": "m1", "permissionAllowed": true});
        assert_eq!(m.delete_managed_copy(&q)["reason"], "inUse");
        m.active_tasks.clear();
        let q = json!({
            "id": "dl-1", "currentMemberId": "m1", "permissionAllowed": true,
            "managedRoots": ["C:/dl"],
            "snapshots": [{"path": "C:/dl/a.mp4", "exists": true, "size": 100, "modifiedMs": 7}],
        });
        let r = m.delete_managed_copy(&q);
        assert_eq!(r["deleted"], true);
        assert_eq!(r["reclaimedBytes"], 100);
        assert_eq!(m.records[0]["status"], "paused");
        assert_eq!(m.records[0]["stage"], "本地副本已删除");
        assert_eq!(m.records[0]["filePath"], "");
        assert_eq!(m.records[0]["verification"], "unverified");
    }

    #[test]
    fn verify_completed_files_skips_unchanged_stamp_unless_forced() {
        let mut m = VideoDownloadManagerOps {
            loaded: true,
            records: vec![json!({
                "id": "dl-1", "status": "completed", "verification": "verified",
                "filePath": "C:/dl/a.mp4", "totalBytes": 100,
            })],
            ..Default::default()
        };
        let q = json!({
            "snapshots": [{"path": "C:/dl/a.mp4", "exists": true, "size": 100, "modifiedMs": 7, "insideRoot": true}]
        });
        assert_eq!(
            m.verify_completed_files(&q)["verifications"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            m.verify_completed_files(&q)["verifications"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
        assert_eq!(
            m.verify_completed_files(&json!({"force": true, "snapshots": q["snapshots"]}))
                ["verifications"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn watched_cleanup_restart_respects_disabled_and_member_change() {
        let mut m = VideoDownloadManagerOps {
            loaded: true,
            watched_holds_loaded: true,
            watched_holds: BTreeMap::from([(
                "dl-1".into(),
                json!({"recordId": "dl-1", "memberId": "m1"}),
            )]),
            ..Default::default()
        };
        let q = json!({"memberId": "m1", "currentMemberId": "m1", "autoCleanWatched": false});
        assert_eq!(
            m.resume_pending_watched_cleanups_on_restart(&q)["skippedReason"],
            "disabled"
        );
        let q = json!({"memberId": "m1", "currentMemberId": "m2", "autoCleanWatched": true});
        assert_eq!(
            m.resume_pending_watched_cleanups_on_restart(&q)["skippedReason"],
            "memberChanged"
        );
    }
}
