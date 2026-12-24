//! 上游 `services/download/video_download_manager.dart` 聚合层生命周期与清理守卫（v3.25）。
//!
//! 关键约束：
//! - 启动恢复时 downloading/queued 一律转为 paused + interrupted，不自动续传；
//! - 子窗口合并只添加未知 id，同 id 以内存为准，不打断正在下载的任务；
//! - 旧的无归属任务须显式认领，儿童与跨成员操作一律拒绝；
//! - 转换缓存副本登记必须校验成员身份、路径在托管根目录内、非目录/非链接、
//!   文件大小与 SHA-256 一致，任何一项不符即删除刚转换的目标文件；
//! - 保留项、外部原片、在播/占用、共享文件、路径快照不符的任务不会被删除；
//! - 完播清理默认关闭；同剧同集存在多个版本且未指定版本时全部不删；
//! - 待复核清理在重启后重新核对身份、权限、保留标记、校验状态与占用后才执行。

use std::collections::{BTreeMap, HashSet};

use serde_json::{json, Value};

use super::download_identity::canonical_episode_token;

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
fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[])
}
fn is_md5_hex(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit())
}

fn outcome(allowed: bool, deleted: bool, reclaimed: i64, reason: &str, message: &str) -> Value {
    json!({ "allowed": allowed, "deleted": deleted, "reclaimedBytes": reclaimed, "reason": reason, "message": message })
}

/// 对齐 `loadIfNeeded`：收尾未完成状态，绝不自动启动下载。
pub fn recover_records(records: &[Value]) -> (Vec<Value>, bool) {
    let mut changed = false;
    let mut out = Vec::with_capacity(records.len());
    for raw in records {
        let mut r = raw.clone();
        match s(&r, "status") {
            "downloading" => {
                r["status"] = json!("paused");
                r["interrupted"] = json!(true);
                r["stage"] = json!("已暂停（上次未完成）");
                changed = true;
            }
            "queued" => {
                r["status"] = json!("paused");
                r["interrupted"] = json!(true);
                r["stage"] = json!("已暂停（上次排队未开始）");
                changed = true;
            }
            _ => {}
        }
        out.push(r);
    }
    out.sort_by(|a, b| i(b, "createdAt").cmp(&i(a, "createdAt")));
    (out, changed)
}

/// 对齐 `mergeFromStore`：同 id 以内存为准，只并入未知记录。
pub fn merge_from_store(memory: &[Value], persisted: &[Value]) -> (Vec<Value>, bool) {
    let known: HashSet<String> = memory.iter().map(|r| s(r, "id").to_string()).collect();
    let mut out = memory.to_vec();
    let mut added = false;
    for raw in persisted {
        let id = s(raw, "id");
        if id.is_empty() || known.contains(id) {
            continue;
        }
        let mut r = raw.clone();
        if matches!(s(&r, "status"), "downloading" | "queued") {
            let stage = if s(&r, "status") == "downloading" {
                "已暂停（上次未完成）"
            } else {
                "已暂停（上次排队未开始）"
            };
            r["status"] = json!("paused");
            r["interrupted"] = json!(true);
            r["stage"] = json!(stage);
        }
        out.push(r);
        added = true;
    }
    if added {
        out.sort_by(|a, b| i(b, "createdAt").cmp(&i(a, "createdAt")));
    }
    (out, added)
}

/// 对齐 `_actorRejection`：当前档案变化、操作者不一致、无归属未认领、儿童权限拒绝。
pub fn actor_rejection(
    current_member: Option<&str>,
    acting_member: Option<&str>,
    record_member: &str,
    legacy_unowned: bool,
    allow_unowned: bool,
    permission_allowed: bool,
) -> (&'static str, &'static str) {
    if let Some(cur) = current_member {
        if cur.is_empty() {
            return ("memberChanged", "无法确认当前档案，已拒绝操作");
        }
        if let Some(actor) = acting_member {
            if !actor.is_empty() && cur != actor {
                return ("memberChanged", "当前档案已切换，已拒绝操作");
            }
        }
    }
    if legacy_unowned {
        if !allow_unowned {
            return ("unowned", "旧任务没有成员归属，请先认领后再操作");
        }
        if !permission_allowed {
            return ("permissionDenied", "当前档案没有下载或访问该内容的许可");
        }
    } else if !permission_allowed && current_member.is_some() && current_member != Some(record_member) {
        return ("notOwned", "该任务不属于当前档案");
    }
    ("none", "")
}

/// 对齐 `claimLegacy`：只认领 `legacyUnowned`，儿童与跨成员操作拒绝。
pub fn claim_legacy(
    records: &mut [Value],
    id: &str,
    member_id: &str,
    acting_member: Option<&str>,
    is_child: bool,
    current_member: Option<&str>,
    now_ms: i64,
) -> bool {
    let member = member_id.trim();
    if member.is_empty() || is_child {
        return false;
    }
    if let Some(actor) = acting_member {
        if !actor.trim().is_empty() && actor.trim() != member {
            return false;
        }
    }
    if current_member.is_some() && current_member != Some(member) {
        return false;
    }
    if let Some(r) = records.iter_mut().find(|r| s(r, "id") == id) {
        if s(r, "ownership") != "legacyUnowned" {
            return false;
        }
        r["ownership"] = json!("member");
        r["memberId"] = json!(member);
        r["updatedAt"] = json!(now_ms);
        return true;
    }
    false
}

pub fn set_retained(records: &mut [Value], id: &str, retained: bool, now_ms: i64) -> bool {
    if let Some(r) = records.iter_mut().find(|r| s(r, "id") == id) {
        if b(r, "retained") == retained {
            return true;
        }
        r["retained"] = json!(retained);
        r["updatedAt"] = json!(now_ms);
        return true;
    }
    false
}

/// 对齐 `registerConvertedCacheCopyVerified` 的安全判定（真实文件探测由调用方传入快照）。
pub fn verify_converted_cache_copy(
    identity: &Value,
    target: &str,
    snapshot: &Value,
    expected_bytes: i64,
    expected_sha256: &str,
    root: &str,
    current_member: Option<&str>,
) -> Result<(), &'static str> {
    let member = s(identity, "memberId");
    if member.is_empty() || s(identity, "validationError") != "" {
        return Err("invalidIdentity");
    }
    if current_member.is_some() && current_member != Some(member) {
        return Err("memberChanged");
    }
    if !b(identity, "permissionAllowed") {
        return Err("permissionDenied");
    }
    let t = target.trim();
    if root.trim().is_empty() || t.is_empty() || !path_inside_root(root, t) {
        return Err("outsideRoot");
    }
    if !b(snapshot, "exists") || b(snapshot, "isDirectory") || b(snapshot, "isLink") {
        return Err("unsafePath");
    }
    let real = s(snapshot, "realPath");
    if !real.is_empty() && !path_inside_root(root, real) {
        return Err("outsideRoot");
    }
    if i(snapshot, "size") != expected_bytes {
        return Err("sizeMismatch");
    }
    let actual = s(snapshot, "sha256").to_lowercase();
    if !is_md5_hex(&actual) && actual.len() != 64 {
        return Err("sha256Missing");
    }
    if actual != expected_sha256.trim().to_lowercase() {
        return Err("sha256Mismatch");
    }
    Ok(())
}

/// 规范化路径前缀判定：拒绝同名前缀兄弟目录与 `..` 越界。
pub fn path_inside_root(root: &str, path: &str) -> bool {
    let r = root.trim().replace('\\', "/").trim_end_matches('/').to_lowercase();
    let p = path.trim().replace('\\', "/").to_lowercase();
    if r.is_empty() || p.is_empty() || p.contains("..") {
        return false;
    }
    p == r || p.starts_with(&format!("{r}/"))
}

/// 对齐 `verifyForOfflinePlayback`：所有权、资源类型、完整性校验逐级门禁。
pub fn verify_for_offline_playback(
    record: &Value,
    member_id: &str,
    current_member: Option<&str>,
    snapshot: &Value,
) -> Value {
    if record.is_null() {
        return json!({ "status": "missingMedia", "message": "下载任务不存在" });
    }
    if s(record, "ownership") != "member" || s(record, "memberId") != member_id
        || (current_member.is_some() && current_member != Some(member_id))
    {
        return json!({ "status": "needsPermission", "message": "当前档案无权播放该离线副本" });
    }
    if s(record, "resourceKind") != "offlineCopy" {
        return json!({ "status": "sourceUnavailable", "message": "该资源不是托管离线副本" });
    }
    if s(record, "status") != "completed" || s(record, "verification") != "verified" {
        let path = s(record, "filePath");
        if path.is_empty() || !b(snapshot, "exists") {
            return json!({ "status": "missingMedia", "message": "本地文件已缺失（可能被移动或删除），请重新下载" });
        }
        return json!({ "status": "corrupted", "message": "文件尚未通过完整性校验，请修复或重新下载" });
    }
    if !b(snapshot, "exists") || b(snapshot, "isLink") || b(snapshot, "isDirectory") {
        let status = if !b(snapshot, "exists") { "missingMedia" } else { "corrupted" };
        return json!({ "status": status, "message": "本地文件校验失败" });
    }
    let expected = s(record, "contentSha256");
    if !expected.is_empty() && !s(snapshot, "sha256").eq_ignore_ascii_case(&expected) {
        return json!({ "status": "corrupted", "message": "文件内容与校验摘要不一致" });
    }
    json!({ "status": "opened", "message": "" })
}

/// 对齐 `previewScopeClear` 的条目判定：外部原片、保留、占用、共享、路径快照不符全部不可操作。
pub fn scope_item_decision(
    record: &Value,
    snapshot: &Value,
    active: bool,
    shared_paths: &[String],
    root: &str,
    delete_files: bool,
) -> Value {
    let mut reason = "none";
    let mut message = "";
    let mut estimated = 0i64;
    let kind = s(record, "resourceKind");
    if kind == "externalOriginal" {
        reason = "externalOriginal";
        message = "外部原片不属于下载缓存，不会被删除";
    } else if kind != "offlineCopy" && kind != "legacyUnknown" {
        reason = "notManagedCopy";
        message = "该资源不是托管离线副本，不能作为下载文件清理";
    }
    if reason == "none" && b(record, "retained") {
        reason = "protectedRetained";
        message = "该下载已设为保留，请先取消保留再清理";
    }
    if reason == "none" && (active || s(record, "status") == "downloading") {
        reason = "inUse";
        message = "任务正在下载，请先暂停或取消";
    }
    let path = s(record, "filePath").trim().to_string();
    if reason == "none" && delete_files {
        let in_root = !path.is_empty() && path_inside_root(root, &path);
        let shared = shared_paths.iter().any(|sp| sp == &path);
        if !in_root || shared {
            reason = "sharedOrOutside";
            message = "文件路径不在托管目录或被共享引用，已跳过";
        } else if !b(snapshot, "exists") {
            reason = "missing";
            message = "文件已不存在，仅移除记录";
        } else if b(snapshot, "isLink") || b(snapshot, "isDirectory") {
            reason = "unsafePath";
            message = "路径为链接或目录，已跳过";
        } else if !s(snapshot, "sha256").is_empty()
            && !s(record, "contentSha256").is_empty()
            && !s(snapshot, "sha256").eq_ignore_ascii_case(s(record, "contentSha256"))
        {
            reason = "fileChanged";
            message = "文件内容已变化，已跳过";
        } else {
            estimated = i(snapshot, "size").max(0);
        }
    }
    json!({
        "recordId": s(record, "id"),
        "title": s(record, "title"),
        "actionable": reason == "none",
        "skipReason": reason,
        "skipMessage": message,
        "estimatedBytes": estimated,
    })
}

/// 对齐 `scope.matchesRecord`：成员、儿童、作用域类型、订阅与媒体作用域同时匹配。
pub fn scope_matches_record(scope: &Value, record: &Value) -> bool {
    if s(record, "ownership") == "legacyUnowned" {
        return false;
    }
    if s(record, "memberId") != s(scope, "memberId") {
        return false;
    }
    let kind = s(scope, "scopeKind");
    if !kind.is_empty() && s(record, "scopeKind") != kind {
        return false;
    }
    let sub = s(scope, "subscriptionId");
    if !sub.is_empty() && s(record, "subscriptionId") != sub {
        return false;
    }
    let media = s(scope, "mediaScopeId");
    if !media.is_empty() && s(record, "mediaScopeId") != media {
        return false;
    }
    true
}

/// 对齐 `cleanWatchedForMember` 的版本歧义守卫：同剧同集多版本且未指定版本时全部不删。
pub fn watched_candidates(records: &[Value], q: &Value) -> Result<Vec<Value>, &'static str> {
    let member = s(q, "memberId");
    let work = s(q, "workId");
    let token = canonical_episode_token(s(q, "episodeToken"));
    let matched: Vec<Value> = records.iter().filter(|r| {
        s(r, "ownership") == "member"
            && s(r, "memberId") == member
            && s(r, "workId") == work
            && canonical_episode_token(s(r, "episodeToken")) == token
            && (s(q, "scopeKind").is_empty() || s(r, "scopeKind") == s(q, "scopeKind"))
            && (s(q, "subscriptionId").is_empty() || s(r, "subscriptionId") == s(q, "subscriptionId"))
            && (s(q, "mediaScopeId").is_empty() || s(r, "mediaScopeId") == s(q, "mediaScopeId"))
    }).cloned().collect();
    let version = s(q, "versionId").trim().to_string();
    if !version.is_empty() {
        return Ok(matched.into_iter().filter(|r| s(r, "versionId").trim() == version).collect());
    }
    let versions: HashSet<String> = matched.iter().map(|r| s(r, "versionId").trim().to_string()).collect();
    if versions.len() > 1 {
        return Err("ambiguousTarget");
    }
    Ok(matched)
}

/// 对齐 `retryPendingWatchedCleanups` 的身份复核：变化即移除登记，不按旧登记删文件。
pub fn watched_hold_identity_matches(hold: &Value, record: &Value) -> bool {
    s(record, "ownership") == "member"
        && s(record, "memberId") == s(hold, "memberId")
        && s(record, "workId") == s(hold, "workId")
        && canonical_episode_token(s(record, "episodeToken")) == s(hold, "episodeToken")
        && s(record, "versionId").trim() == s(hold, "versionId").trim()
}

#[derive(Clone, Debug, Default)]
pub struct DownloadLifecycle {
    pub records: Vec<Value>,
    pub watched_holds: BTreeMap<String, Value>,
    pub reclaimed_bytes: i64,
    pub loaded: bool,
}

impl DownloadLifecycle {
    pub fn load_if_needed(&mut self, persisted: &[Value]) -> bool {
        if self.loaded {
            return false;
        }
        let (recovered, changed) = recover_records(persisted);
        self.records = recovered;
        self.loaded = true;
        changed
    }

    pub fn remove_with_result(&mut self, q: &Value) -> Value {
        let id = s(q, "id");
        let Some(record) = self.records.iter().find(|r| s(r, "id") == id).cloned() else {
            return outcome(false, false, 0, "missing", "任务不存在");
        };
        let current = q.get("currentMemberId").and_then(Value::as_str);
        let actor = q.get("actingMemberId").and_then(Value::as_str);
        let (reason, message) = actor_rejection(
            current, actor, s(&record, "memberId"),
            s(&record, "ownership") == "legacyUnowned",
            b(q, "allowUnowned"), b(q, "permissionAllowed"),
        );
        if reason != "none" {
            return outcome(false, false, 0, reason, message);
        }
        if b(&record, "retained") && !b(q, "allowRetained") {
            return outcome(false, false, 0, "protectedRetained", "该下载已设为保留，请先取消保留再清理");
        }
        if b(q, "active") {
            return outcome(false, false, 0, "inUse", "任务仍在写入，未能安全停止，请稍后重试");
        }
        let mut delete_file = b(q, "deleteFile");
        let mut reclaimed = 0i64;
        if delete_file {
            let snap = q.get("snapshot").unwrap_or(&Value::Null);
            let root = s(q, "root");
            let shared: Vec<String> = arr(q, "sharedPaths").iter().filter_map(Value::as_str).map(str::to_string).collect();
            let item = scope_item_decision(&record, snap, false, &shared, root, true);
            if !b(&item, "actionable") {
                return outcome(false, false, 0, s(&item, "skipReason"), s(&item, "skipMessage"));
            }
            reclaimed = i(&item, "estimatedBytes");
            delete_file = true;
        }
        self.records.retain(|r| s(r, "id") != id);
        self.watched_holds.remove(id);
        self.reclaimed_bytes += reclaimed;
        outcome(true, delete_file, reclaimed, "none", "")
    }

    pub fn repair_record(&mut self, q: &Value) -> Value {
        let id = s(q, "id");
        let Some(record) = self.records.iter().find(|r| s(r, "id") == id).cloned() else {
            return outcome(false, false, 0, "missing", "任务不存在");
        };
        let current = q.get("currentMemberId").and_then(Value::as_str);
        let (reason, message) = actor_rejection(
            current, q.get("actingMemberId").and_then(Value::as_str), s(&record, "memberId"),
            s(&record, "ownership") == "legacyUnowned", false, b(q, "permissionAllowed"),
        );
        if reason != "none" {
            return outcome(false, false, 0, reason, message);
        }
        if b(q, "active") {
            return outcome(false, false, 0, "inUse", "任务正在下载，请先暂停或取消");
        }
        if let Some(r) = self.records.iter_mut().find(|r| s(r, "id") == id) {
            r["status"] = json!("paused");
            r["pausedByUser"] = json!(false);
            r["interrupted"] = json!(false);
            r["receivedBytes"] = json!(0);
            r["totalBytes"] = json!(0);
            r["verification"] = json!("unverified");
            r["contentSha256"] = json!("");
            r["verifiedAt"] = json!(0);
            r["verifiedBytes"] = json!(0);
            r["failureCode"] = json!("none");
            r["error"] = json!("");
            r["stage"] = json!("准备重新下载");
            r["updatedAt"] = json!(i(q, "nowMs"));
            if b(r, "hls") {
                r["filePath"] = json!("");
            } else {
                r["filePath"] = json!(s(q, "allocatedPath"));
            }
        }
        outcome(true, false, 0, "none", "")
    }

    pub fn preview_scope_clear(&self, q: &Value) -> Value {
        let scope = q.get("scope").unwrap_or(&Value::Null);
        let current = q.get("currentMemberId").and_then(Value::as_str);
        let actor = q.get("actingMemberId").and_then(Value::as_str);
        let member = s(scope, "memberId");
        let mut reject_reason = "none";
        if member.is_empty() {
            reject_reason = "notOwned";
        } else if let Some(actor_id) = actor {
            if !actor_id.is_empty() && actor_id != member {
                reject_reason = "memberChanged";
            }
        }
        if reject_reason == "none" && current.is_some() && current != Some(member) {
            reject_reason = "memberChanged";
        }
        if reject_reason == "none" && q.get("permissionAllowed").and_then(Value::as_bool) == Some(false) {
            reject_reason = "permissionDenied";
        }
        if reject_reason != "none" {
            return json!({ "scope": scope, "rejected": true, "rejectReason": reject_reason, "items": [] });
        }
        let mut items = Vec::new();
        let mut other_member = 0usize;
        let mut unowned = 0usize;
        let delete_files = b(q, "deleteFiles");
        let root = s(q, "root");
        let shared: Vec<String> = arr(q, "sharedPaths").iter().filter_map(Value::as_str).map(str::to_string).collect();
        let snapshots = q.get("snapshots").and_then(Value::as_object);
        for record in &self.records {
            let rid = s(record, "id");
            if s(record, "ownership") == "legacyUnowned" {
                unowned += 1;
                continue;
            }
            if !scope_matches_record(scope, record) {
                if s(record, "ownership") == "member" {
                    other_member += 1;
                }
                continue;
            }
            let snap = snapshots.and_then(|m| m.get(rid)).cloned().unwrap_or(json!({}));
            items.push(scope_item_decision(record, &snap, b(q, "active"), &shared, root, delete_files));
        }
        json!({
            "scope": scope, "deleteFiles": delete_files, "rejected": false,
            "items": items, "otherMemberCount": other_member, "unownedCount": unowned,
        })
    }

    pub fn execute_scope_clear(&mut self, plan: &Value, q: &Value) -> Value {
        if b(plan, "rejected") {
            return json!({ "rejected": true, "rejectReason": s(plan, "rejectReason"), "outcomes": [], "reclaimedBytes": 0 });
        }
        let scope = plan.get("scope").unwrap_or(&Value::Null);
        let current = q.get("currentMemberId").and_then(Value::as_str);
        let actor = q.get("actingMemberId").and_then(Value::as_str);
        let member = s(scope, "memberId");
        let reject = |reason: &str, message: &str| json!({
            "rejected": true, "rejectReason": reason, "rejectMessage": message, "outcomes": [], "reclaimedBytes": 0,
        });
        if member.is_empty() {
            return reject("notOwned", "缺少有效的档案作用域");
        }
        if let Some(a) = actor {
            if !a.is_empty() && a != member {
                return reject("memberChanged", "确认期间档案已切换，已拒绝本次清理请求");
            }
        }
        if current.is_some() && current != Some(member) {
            return reject("memberChanged", "确认期间档案已切换，已拒绝本次清理请求");
        }
        if q.get("permissionAllowed").and_then(Value::as_bool) == Some(false) {
            return reject("permissionDenied", "当前档案没有清理下载的许可，已拒绝本次清理请求");
        }
        let mut outcomes = Vec::new();
        let mut reclaimed = 0i64;
        for item in arr(plan, "items") {
            let rid = s(item, "recordId");
            if !b(item, "actionable") {
                outcomes.push(json!({ "recordId": rid, "reason": s(item, "skipReason"), "message": s(item, "skipMessage") }));
                continue;
            }
            let Some(record) = self.records.iter().find(|r| s(r, "id") == rid).cloned() else {
                outcomes.push(json!({ "recordId": rid, "reason": "recordMissing", "message": "记录已不存在，无需清理" }));
                continue;
            };
            if !scope_matches_record(scope, &record) {
                outcomes.push(json!({ "recordId": rid, "reason": "notOwned", "message": "该任务不属于当前档案作用域，已跳过" }));
                continue;
            }
            if s(&record, "resourceKind") == "externalOriginal" {
                outcomes.push(json!({ "recordId": rid, "reason": "externalOriginal", "message": "外部原片不属于下载缓存，不会被删除" }));
                continue;
            }
            if b(plan, "deleteFiles") {
                let snap = q.get("snapshots").and_then(|m| m.get(rid)).cloned().unwrap_or(json!({}));
                let shared: Vec<String> = arr(q, "sharedPaths").iter().filter_map(Value::as_str).map(str::to_string).collect();
                let check = scope_item_decision(&record, &snap, false, &shared, s(q, "root"), true);
                if !b(&check, "actionable") {
                    outcomes.push(json!({ "recordId": rid, "reason": s(&check, "skipReason"), "message": s(&check, "skipMessage") }));
                    continue;
                }
                reclaimed += i(&check, "estimatedBytes");
            }
            self.records.retain(|r| s(r, "id") != rid);
            self.watched_holds.remove(rid);
            outcomes.push(json!({ "recordId": rid, "reason": "none", "message": "" }));
        }
        self.reclaimed_bytes += reclaimed;
        json!({ "rejected": false, "outcomes": outcomes, "reclaimedBytes": reclaimed })
    }

    pub fn retry_pending_watched_cleanups(&mut self, q: &Value) -> Value {
        let member = s(q, "memberId");
        let current = q.get("currentMemberId").and_then(Value::as_str);
        let actor = q.get("actingMemberId").and_then(Value::as_str);
        let skipped = |reason: &str| json!({ "enabled": true, "skippedReason": reason, "holds": self.pending_watched_cleanups(Some(member)) });
        if !b(q, "autoCleanWatched") {
            return json!({ "enabled": false, "skippedReason": "disabled", "holds": self.pending_watched_cleanups(Some(member)) });
        }
        if let Some(a) = actor {
            if !a.is_empty() && a != member {
                return skipped("memberChanged");
            }
        }
        if current.is_some() && current != Some(member) {
            return skipped("memberChanged");
        }
        if q.get("permissionAllowed").and_then(Value::as_bool) == Some(false) {
            return skipped("permissionDenied");
        }
        let filter = s(q, "recordId");
        let mut outcomes = Vec::new();
        let mut reclaimed = 0i64;
        let holds: Vec<(String, Value)> = self.watched_holds.iter()
            .filter(|(_, h)| s(h, "memberId") == member && (filter.is_empty() || s(h, "recordId") == filter))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for (key, hold) in holds {
            let rid = s(&hold, "recordId");
            let Some(record) = self.records.iter().find(|r| s(r, "id") == rid).cloned() else {
                self.watched_holds.remove(&key);
                outcomes.push(json!({ "recordId": rid, "reason": "recordMissing" }));
                continue;
            };
            if !watched_hold_identity_matches(&hold, &record) || b(&record, "retained") {
                self.watched_holds.remove(&key);
                outcomes.push(json!({ "recordId": rid, "reason": "fileChanged" }));
                continue;
            }
            if s(&record, "verification") != "verified" {
                outcomes.push(json!({ "recordId": rid, "reason": "unverified" }));
                continue;
            }
            let snap = q.get("snapshots").and_then(|m| m.get(rid)).cloned().unwrap_or(json!({}));
            let shared: Vec<String> = arr(q, "sharedPaths").iter().filter_map(Value::as_str).map(str::to_string).collect();
            let check = scope_item_decision(&record, &snap, false, &shared, s(q, "root"), true);
            if !b(&check, "actionable") {
                outcomes.push(json!({ "recordId": rid, "reason": s(&check, "skipReason") }));
                continue;
            }
            reclaimed += i(&check, "estimatedBytes");
            self.records.retain(|r| s(r, "id") != rid);
            self.watched_holds.remove(&key);
            outcomes.push(json!({ "recordId": rid, "reason": "none" }));
        }
        self.reclaimed_bytes += reclaimed;
        json!({ "enabled": true, "outcomes": outcomes, "reclaimedBytes": reclaimed, "holds": self.pending_watched_cleanups(Some(member)) })
    }

    pub fn pending_watched_cleanups(&self, member: Option<&str>) -> Vec<Value> {
        let m = member.unwrap_or("");
        self.watched_holds.values()
            .filter(|h| m.is_empty() || s(h, "memberId") == m)
            .cloned()
            .collect()
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "recoverRecords" => {
            let persisted = q.get("records").and_then(Value::as_array).cloned().unwrap_or_default();
            let (records, changed) = recover_records(&persisted);
            json!({ "records": records, "changed": changed })
        }
        "mergeFromStore" => {
            let memory = q.get("memory").and_then(Value::as_array).cloned().unwrap_or_default();
            let persisted = q.get("persisted").and_then(Value::as_array).cloned().unwrap_or_default();
            let (records, added) = merge_from_store(&memory, &persisted);
            json!({ "records": records, "added": added })
        }
        "actorRejection" => {
            let (reason, message) = actor_rejection(
                q.get("currentMemberId").and_then(Value::as_str),
                q.get("actingMemberId").and_then(Value::as_str),
                s(q, "recordMemberId"),
                b(q, "legacyUnowned"), b(q, "allowUnowned"), b(q, "permissionAllowed"),
            );
            json!({ "reason": reason, "message": message })
        }
        "verifyConvertedCacheCopy" => {
            match verify_converted_cache_copy(
                q.get("identity").unwrap_or(&Value::Null), s(q, "targetPath"),
                q.get("snapshot").unwrap_or(&Value::Null), i(q, "bytes"), s(q, "sha256"),
                s(q, "root"), q.get("currentMemberId").and_then(Value::as_str),
            ) {
                Ok(()) => json!({ "ok": true }),
                Err(e) => json!({ "ok": false, "reason": e }),
            }
        }
        "pathInsideRoot" => json!({ "inside": path_inside_root(s(q, "root"), s(q, "path")) }),
        "verifyForOfflinePlayback" => verify_for_offline_playback(
            q.get("record").unwrap_or(&Value::Null), s(q, "memberId"),
            q.get("currentMemberId").and_then(Value::as_str), q.get("snapshot").unwrap_or(&Value::Null),
        ),
        "scopeItemDecision" => scope_item_decision(
            q.get("record").unwrap_or(&Value::Null), q.get("snapshot").unwrap_or(&Value::Null),
            b(q, "active"), &[], s(q, "root"), b(q, "deleteFiles"),
        ),
        "watchedCandidates" => match watched_candidates(
            q.get("records").and_then(Value::as_array).unwrap_or(&Vec::new()), q,
        ) {
            Ok(list) => json!({ "candidates": list }),
            Err(e) => json!({ "error": e, "candidates": [] }),
        },
        "watchedHoldIdentityMatches" => json!({
            "matches": watched_hold_identity_matches(
                q.get("hold").unwrap_or(&Value::Null), q.get("record").unwrap_or(&Value::Null),
            )
        }),
        "previewScopeClear" | "executeScopeClear" | "removeWithResult" | "repairRecord"
        | "retryPendingWatchedCleanups" => {
            // 有状态动作由传入 records/watchedHolds 构造快照实例，返回变更后状态。
            let mut life = DownloadLifecycle {
                records: q.get("records").and_then(Value::as_array).cloned().unwrap_or_default(),
                watched_holds: q.get("watchedHolds").and_then(Value::as_object)
                    .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                    .unwrap_or_default(),
                reclaimed_bytes: i(q, "reclaimedBytes"),
                loaded: true,
            };
            let result = match action {
                "previewScopeClear" => life.preview_scope_clear(q),
                "executeScopeClear" => life.execute_scope_clear(q.get("plan").unwrap_or(&Value::Null), q),
                "removeWithResult" => life.remove_with_result(q),
                "repairRecord" => life.repair_record(q),
                _ => life.retry_pending_watched_cleanups(q),
            };
            json!({
                "result": result, "records": life.records,
                "watchedHolds": life.watched_holds, "reclaimedBytes": life.reclaimed_bytes,
            })
        }
        _ => json!({ "error": "unknown video_download_lifecycle action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recover_and_merge_never_auto_start() {
        let persisted = vec![
            json!({"id":"a","status":"downloading","createdAt":10}),
            json!({"id":"b","status":"queued","createdAt":20}),
            json!({"id":"c","status":"completed","createdAt":30}),
        ];
        let (recovered, changed) = recover_records(&persisted);
        assert!(changed);
        assert_eq!(recovered.len(), 3);
        assert!(recovered.iter().all(|r| s(r, "status") != "downloading" && s(r, "status") != "queued"));
        assert_eq!(s(&recovered[0], "id"), "c");
        let memory = vec![json!({"id":"c","status":"paused","createdAt":30,"receivedBytes":55})];
        let (merged, added) = merge_from_store(&memory, &recovered);
        assert!(added);
        assert_eq!(merged.len(), 3);
        assert_eq!(i(&merged.iter().find(|r| s(r, "id") == "c").unwrap(), "receivedBytes"), 55);
    }

    #[test]
    fn claim_legacy_and_actor_guards() {
        let mut records = vec![json!({
            "id":"a","ownership":"legacyUnowned","memberId":"","retained":false,
        })];
        assert!(!claim_legacy(&mut records, "a", "u1", None, true, Some("u1"), 100));
        assert!(!claim_legacy(&mut records, "a", "u1", Some("u2"), false, Some("u1"), 100));
        assert!(claim_legacy(&mut records, "a", "u1", None, false, Some("u1"), 100));
        assert_eq!(s(&records[0], "ownership"), "member");
        assert!(!claim_legacy(&mut records, "a", "u1", None, false, Some("u1"), 100));
        assert_eq!(actor_rejection(Some("u1"), Some("u2"), "u1", false, false, true).0, "memberChanged");
    }

    #[test]
    fn converted_copy_and_offline_playback() {
        let identity = json!({"memberId":"u1","validationError":"","permissionAllowed":true});
        let snap = json!({"exists":true,"size":123,"sha256":"a".repeat(64),"realPath":"D:/dl/a.mp4"});
        assert!(verify_converted_cache_copy(&identity, "D:/dl/a.mp4", &snap, 123, &"a".repeat(64), "D:/dl", Some("u1")).is_ok());
        assert_eq!(verify_converted_cache_copy(&identity, "D:/dl2/a.mp4", &snap, 123, &"a".repeat(64), "D:/dl", Some("u1")), Err("outsideRoot"));
        assert_eq!(verify_converted_cache_copy(&identity, "D:/dl/a.mp4", &snap, 124, &"a".repeat(64), "D:/dl", Some("u1")), Err("sizeMismatch"));
        assert_eq!(verify_converted_cache_copy(&identity, "D:/dl/a.mp4", &snap, 123, &"b".repeat(64), "D:/dl", Some("u1")), Err("sha256Mismatch"));
        let rec = json!({
            "ownership":"member","memberId":"u1","resourceKind":"offlineCopy",
            "status":"completed","verification":"verified","contentSha256":"a".repeat(64)
        });
        assert_eq!(verify_for_offline_playback(&rec, "u1", Some("u1"), &snap)["status"], "opened");
        assert_eq!(verify_for_offline_playback(&rec, "u2", Some("u1"), &snap)["status"], "needsPermission");
    }

    #[test]
    fn scope_clear_and_watched_version_ambiguity() {
        let records = vec![
            json!({"id":"r1","memberId":"u1","ownership":"member","resourceKind":"offlineCopy","filePath":"D:/dl/1.mp4","contentSha256":"a".repeat(64),"retained":false,"workId":"w1","episodeToken":"S1-E1","versionId":"v1","verification":"verified","scopeKind":"subscription","subscriptionId":"sub1","createdAt":1}),
            json!({"id":"r2","memberId":"u1","ownership":"member","resourceKind":"offlineCopy","filePath":"D:/dl/2.mp4","contentSha256":"b".repeat(64),"retained":true,"workId":"w1","episodeToken":"S1-E1","versionId":"v2","verification":"verified","createdAt":2}),
        ];
        let q = json!({"memberId":"u1","workId":"w1","episodeToken":"S1-E1"});
        assert_eq!(watched_candidates(&records, &q), Err("ambiguousTarget"));
        assert_eq!(watched_candidates(&records, &json!({"memberId":"u1","workId":"w1","episodeToken":"S1-E1","versionId":"v2"})).unwrap().len(), 1);
        let scope = json!({"memberId":"u1","scopeKind":"subscription","subscriptionId":"sub1"});
        let mut life = DownloadLifecycle { records: records.clone(), ..Default::default() };
        let plan = life.preview_scope_clear(&json!({
            "scope": scope, "deleteFiles": true, "root": "D:/dl", "permissionAllowed": true,
            "snapshots": {"r1": {"exists": true, "size": 99, "sha256": "a".repeat(64)}},
        }));
        assert_eq!(plan["items"].as_array().unwrap().len(), 1);
        assert_eq!(plan["items"][0]["actionable"], true);
        let cleared = life.execute_scope_clear(&plan, &json!({
            "root": "D:/dl", "permissionAllowed": true,
            "snapshots": {"r1": {"exists": true, "size": 99, "sha256": "a".repeat(64)}},
        }));
        assert_eq!(cleared["reclaimedBytes"], 99);
        assert_eq!(life.records.len(), 1);
    }

    #[test]
    fn watched_hold_rechecks_identity() {
        let hold = json!({"recordId":"r1","memberId":"u1","workId":"w1","episodeToken":"S1E1","versionId":"v1"});
        let rec = json!({"ownership":"member","memberId":"u1","workId":"w1","episodeToken":"S2-E1","versionId":"v1"});
        assert!(!watched_hold_identity_matches(&hold, &rec));
        let rec_ok = json!({"ownership":"member","memberId":"u1","workId":"w1","episodeToken":"S1-E1","versionId":"v1"});
        assert!(watched_hold_identity_matches(&hold, &rec_ok));
        let mut life = DownloadLifecycle {
            records: vec![rec_ok.clone()],
            watched_holds: BTreeMap::from([("r1".into(), hold)]),
            ..Default::default()
        };
        let out = life.retry_pending_watched_cleanups(&json!({"memberId":"u1","autoCleanWatched":true,"permissionAllowed":true}));
        assert_eq!(out["skippedReason"], Value::Null);
        assert!(life.watched_holds.is_empty());
    }
}
