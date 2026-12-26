//! 边播缓存按成员 / 设备作用域清理、配额压缩与离线副本转换。
//! 对齐上游 `services/relay/stream_cache_io.dart` 的
//! `previewMemberClear` / `clearMemberEntries` / `compressMemberToQuota` /
//! `previewDeviceClear` / `clearDeviceEntries` / `compressDeviceToQuota` /
//! `convertToOffline` / `migrateLegacyMetadata`，复用 `cache_scope.rs` 纯规则。

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use super::{cache_scope, stream_cache};

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn size(v: &Value) -> i64 {
    i(v, "sizeBytes").max(0)
}

fn is_candidate(entry: &Value, member_id: &str, device_level: bool, _is_child: bool, include_retained: bool) -> bool {
    let owner = s(entry, "owner");
    if b(entry, "pinned") { return false; }
    if b(entry, "retained") && !include_retained { return false; }
    if b(entry, "ownerUncertain") { return false; }
    if b(entry, "hasLocalCopy") { return false; }
    // 成员级仅清理明确归属自己的条目；共享条目、归属不确定与其他成员条目一律不动。
    if !device_level && owner != member_id { return false; }
    true
}

pub fn preview(member_id: &str, device_level: bool, is_child: bool, include_retained: bool) -> Value {
    let entries = stream_cache::scoped_entries();
    cache_scope::scope_preview(&entries, member_id, device_level, is_child, include_retained)
}

/// 按预览快照逐条清理；任何条目在预览后发生变化（切档/改保留/内容变化）都跳过。
pub fn clear_scope(
    member_id: &str,
    device_level: bool,
    is_child: bool,
    include_retained: bool,
    expectations: Option<&HashMap<String, Value>>,
) -> Value {
    let entries = stream_cache::scoped_entries();
    let mut matched_entries = 0i64;
    let mut matched_bytes = 0i64;
    let mut cleared_entries = 0i64;
    let mut reclaimed_bytes = 0i64;
    let mut skipped_entries = 0i64;
    let mut untouched_other = 0i64;
    let mut items = Vec::new();
    let total_bytes: i64 = entries.iter().map(size).sum();

    for entry in &entries {
        let key = s(entry, "key");
        let bytes = size(entry);
        if !is_candidate(entry, member_id, device_level, is_child, include_retained) {
            if !device_level && !s(entry, "owner").is_empty() && s(entry, "owner") != member_id {
                untouched_other += 1;
            }
            continue;
        }
        matched_entries += 1;
        matched_bytes += bytes;
        let expected = expectations.and_then(|m| m.get(key)).cloned()
            .unwrap_or_else(|| cache_scope::expectation_from_entry(entry));
        let outcome = cache_scope::clear_outcome(entry, &expected, b(entry, "hasLocalCopy"));
        let deleted = if outcome == "cleared" {
            let reclaimed = stream_cache::remove_by_key(key, include_retained);
            reclaimed > 0
        } else {
            false
        };
        if deleted {
            cleared_entries += 1;
            reclaimed_bytes += bytes;
        } else {
            skipped_entries += 1;
        }
        items.push(json!({
            "key": key,
            "owner": s(entry, "owner"),
            "sizeBytes": bytes,
            "deleted": deleted,
            "reclaimedBytes": if deleted { bytes } else { 0 },
            "reason": outcome,
        }));
    }

    json!({
        "memberId": member_id,
        "isChild": is_child,
        "deviceLevel": device_level,
        "rejected": false,
        "rejectReason": "",
        "rejectMessage": "",
        "matchedEntries": matched_entries,
        "matchedBytes": matched_bytes,
        "clearedEntries": cleared_entries,
        "reclaimedBytes": reclaimed_bytes,
        "skippedEntries": skipped_entries,
        "untouchedOtherEntries": untouched_other,
        "remainingBytes": (total_bytes - reclaimed_bytes).max(0),
        "items": items,
    })
}

/// 按作用域配额淘汰最久未用的非保护条目，返回实际回收字节。
pub fn compress_scope(
    member_id: &str,
    device_level: bool,
    is_child: bool,
    quota_bytes: i64,
) -> Value {
    let entries = stream_cache::scoped_entries();
    let scope_bytes: i64 = entries
        .iter()
        .filter(|e| is_candidate(e, member_id, device_level, is_child, false))
        .map(|e| size(e))
        .sum();
    let quota = quota_bytes.max(0);
    let mut candidates: Vec<&Value> = if scope_bytes > quota {
        entries.iter().filter(|e| is_candidate(e, member_id, device_level, is_child, false)).collect()
    } else {
        Vec::new()
    };
    candidates.sort_by_key(|e| i(e, "lastUsedAtMs"));
    let mut remaining = scope_bytes;
    let mut evicted = 0i64;
    let mut reclaimed = 0i64;
    let mut skipped_protected = 0i64;
    for entry in candidates {
        if remaining <= quota { break; }
        let key = s(entry, "key");
        let bytes = size(entry);
        if stream_cache::remove_by_key(key, false) > 0 {
            evicted += 1;
            reclaimed += bytes;
            remaining -= bytes;
        } else {
            skipped_protected += 1;
        }
    }
    let total_bytes: i64 = entries.iter().map(size).sum();
    json!({
        "memberId": member_id,
        "isChild": is_child,
        "deviceLevel": device_level,
        "rejected": false,
        "rejectReason": "",
        "rejectMessage": "",
        "evictedEntries": evicted,
        "reclaimedBytes": reclaimed,
        "limitBytes": quota,
        "remainingBytes": (total_bytes - reclaimed).max(0),
        "memberRemainingBytes": (remaining).max(0),
        "excessRemainingBytes": (remaining - quota).max(0),
        "skippedProtectedEntries": skipped_protected,
    })
}

/// 仅完整、允许保留、确认为整部资源且封装正确的条目可转离线副本。
/// 上游 `stream_cache_io.dart` 的 `notConvertibleReason`：不可转离线时给出精确原因。
pub fn not_convertible_reason(entry: &Value) -> String {
    if !b(entry, "owned") {
        "条目归属无法确认（旧版本路径归属记录），不能转为离线副本".into()
    } else if !b(entry, "complete") || s(entry, "sha256").is_empty() {
        "缓存条目不完整或缺少校验信息".into()
    } else if !b(entry, "wholeResource") {
        "仅完整视频资源可转离线（首片/分片不可转整集）".into()
    } else if !b(entry, "convertible") {
        "封装类型不支持转为离线影片".into()
    } else {
        String::new()
    }
}

pub fn convert_to_offline(key: &str, target_path: &str) -> Value {
    if !stream_cache::is_valid_key(key) {
        return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "invalidKey", "message": "缓存 key 非法" });
    }
    let entries = stream_cache::scoped_entries();
    let Some(entry) = entries.iter().find(|e| s(e, "key") == key) else {
        return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "missing", "message": "缓存条目不存在" });
    };
    if !b(entry, "convertible") {
        let reason = not_convertible_reason(entry);
        return json!({
            "ok": false, "bytes": 0, "sha256": "", "failure": "notConvertible",
            "notConvertibleReason": reason,
            "message": if reason.is_empty() { "该缓存不允许转为离线副本" } else { &reason },
        });
    }
    let Some(src) = stream_cache::entry_file(key) else {
        return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "missingFile", "message": "缓存文件已丢失" });
    };
    let target = Path::new(target_path);
    if target.is_dir() || target.parent().and_then(|p| p.file_name()).is_none() {
        return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "invalidTarget", "message": "离线副本目标路径非法" });
    }
    let Some(parent) = target.parent() else {
        return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "invalidTarget", "message": "离线副本目标路径非法" });
    };
    if let Err(e) = fs::create_dir_all(parent) {
        return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "io", "message": format!("创建离线目录失败: {e}") });
    }
    let tmp = target.with_extension("part");
    let bytes = match fs::copy(&src, &tmp) {
        Ok(n) => n,
        Err(e) => return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "io", "message": format!("复制失败: {e}") }),
    };
    let sha = match hash_file(&tmp) {
        Ok(v) => v,
        Err(e) => { let _ = fs::remove_file(&tmp); return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "io", "message": e }); }
    };
    if bytes as i64 != size(entry) || sha != s(entry, "sha256") {
        let _ = fs::remove_file(&tmp);
        return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "checksumMismatch", "message": "离线副本校验不一致" });
    }
    if fs::rename(&tmp, target).is_err() {
        let _ = fs::remove_file(&tmp);
        return json!({ "ok": false, "bytes": 0, "sha256": "", "failure": "io", "message": "离线副本落盘失败" });
    }
    let final_path = target.to_string_lossy().into_owned();
    stream_cache::set_local_copy(key, &final_path);
    json!({ "ok": true, "bytes": bytes, "sha256": sha, "failure": "", "message": "", "localCopy": final_path })
}

fn hash_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    Ok(stream_cache::sha256_hex(&bytes))
}

fn rejection(member: &str, device_level: bool, is_child: bool, code: &str, message: &str) -> Value {
    json!({
        "memberId": member,
        "isChild": is_child,
        "deviceLevel": device_level,
        "rejected": true,
        "rejectReason": code,
        "rejectMessage": message,
        "matchedEntries": 0,
        "matchedBytes": 0,
        "clearedEntries": 0,
        "reclaimedBytes": 0,
        "skippedEntries": 0,
        "untouchedOtherEntries": 0,
        "remainingBytes": 0,
        "items": [],
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let member = s(q, "memberId").trim().to_string();
    let device_level = b(q, "deviceLevel");
    let is_child = b(q, "isChild");
    let expectations: Option<HashMap<String, Value>> = q.get("expectations").and_then(Value::as_object)
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
    match action {
        "preview" => preview(&member, device_level, is_child, b(q, "includeRetained")),
        "clearScope" => {
            if is_child && device_level {
                return rejection(&member, device_level, is_child, "childNotAllowed", "儿童档案不能执行设备级缓存清理");
            }
            if member.is_empty() || member.contains('\\') || member.contains('/') {
                return rejection(&member, device_level, is_child, "memberRequired", "缺少当前档案，未执行清理");
            }
            clear_scope(&member, device_level, is_child, b(q, "includeRetained"), expectations.as_ref())
        }
        "compressScope" => {
            if is_child && device_level {
                return rejection(&member, device_level, is_child, "childNotAllowed", "儿童档案不能执行设备级缓存压缩");
            }
            if member.is_empty() || member.contains('\\') || member.contains('/') {
                return rejection(&member, device_level, is_child, "memberRequired", "缺少当前档案，未执行清理");
            }
            compress_scope(&member, device_level, is_child, i(q, "quotaBytes"))
        }
        "migrateLegacy" => json!({ "changed": stream_cache::migrate_legacy_metadata() }),
        _ => json!({ "error": "unknown stream_cache_scope action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &str, owner: &str, bytes: i64) -> Value {
        json!({"key": key, "owner": owner, "sizeBytes": bytes, "sha256": "abc",
            "retained": false, "pinned": false, "ownerUncertain": false,
            "hasLocalCopy": false, "lastUsedAtMs": 1})
    }

    #[test]
    fn child_cannot_clear_shared_entries() {
        let e = vec![entry("a", "", 100), entry("b", "child1", 200), entry("c", "adult", 300)];
        let p = cache_scope::scope_preview(&e, "child1", false, true, false);
        assert_eq!(p["candidateEntries"], 1);
        assert_eq!(p["candidateBytes"], 200);
        assert_eq!(p["otherMemberEntries"], 1);
    }

    #[test]
    fn device_level_includes_all_members() {
        let e = vec![entry("a", "m1", 100), entry("b", "m2", 200)];
        let p = cache_scope::scope_preview(&e, "m1", true, false, false);
        assert_eq!(p["candidateEntries"], 2);
        assert_eq!(p["candidateBytes"], 300);
    }

    #[test]
    fn not_convertible_reason_follows_upstream_priority() {
        assert!(not_convertible_reason(&json!({"owned": false})).contains("归属无法确认"));
        assert!(not_convertible_reason(&json!({"owned": true, "complete": false})).contains("不完整"));
        assert!(not_convertible_reason(&json!({"owned": true, "complete": true, "sha256": "abc", "wholeResource": false})).contains("仅完整视频资源"));
        assert!(not_convertible_reason(&json!({"owned": true, "complete": true, "sha256": "abc", "wholeResource": true, "convertible": false})).contains("封装类型"));
        assert_eq!(not_convertible_reason(&json!({"owned": true, "complete": true, "sha256": "abc", "wholeResource": true, "convertible": true})), "");
    }
}
