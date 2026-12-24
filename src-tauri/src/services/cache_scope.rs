//! 对齐上游 `services/relay/stream_cache_io.dart`：缓存作用域预览、期望值守卫与压缩淘汰。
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

pub fn expectation_from_entry(entry: &Value) -> Value {
    json!({
        "key": s(entry, "key"),
        "sha256": s(entry, "sha256"),
        "sizeBytes": i(entry, "sizeBytes"),
        "retained": b(entry, "retained"),
        "pinned": b(entry, "pinned"),
        "owner": s(entry, "owner"),
        "ownerUncertain": b(entry, "ownerUncertain"),
        "localCopy": s(entry, "localCopy"),
    })
}

pub fn expectation_matches(entry: &Value, expected: &Value) -> bool {
    s(entry, "key") == s(expected, "key")
        && s(entry, "sha256") == s(expected, "sha256")
        && i(entry, "sizeBytes") == i(expected, "sizeBytes")
        && b(entry, "retained") == b(expected, "retained")
        && b(entry, "pinned") == b(expected, "pinned")
        && s(entry, "owner") == s(expected, "owner")
        && b(entry, "ownerUncertain") == b(expected, "ownerUncertain")
        && s(entry, "localCopy") == s(expected, "localCopy")
}

pub fn scope_preview(entries: &[Value], member_id: &str, device_level: bool, is_child: bool, include_retained: bool) -> Value {
    let mut candidate_entries = 0i64;
    let mut candidate_bytes = 0i64;
    let mut retained_skipped = 0i64;
    let mut pinned_skipped = 0i64;
    let mut uncertain_skipped = 0i64;
    let mut shared_entries = 0i64;
    let mut other_member_entries = 0i64;
    let mut total_bytes = 0i64;
    let mut expectations = serde_json::Map::new();
    for e in entries {
        let size = i(e, "sizeBytes").max(0);
        total_bytes += size;
        expectations.insert(s(e, "key").into(), expectation_from_entry(e));
        let owner = s(e, "owner");
        if !device_level {
            // 成员级预览：归属不确定的旧条目、共享条目与其他成员条目一律不动。
            if b(e, "ownerUncertain") {
                uncertain_skipped += 1;
                continue;
            }
            if owner.is_empty() {
                shared_entries += 1;
                continue;
            }
            if owner != member_id {
                other_member_entries += 1;
                continue;
            }
        } else {
            if owner.is_empty() {
                shared_entries += 1;
            } else if owner != member_id {
                other_member_entries += 1;
            }
        }
        if b(e, "pinned") {
            pinned_skipped += 1;
            continue;
        }
        if b(e, "retained") && !include_retained {
            retained_skipped += 1;
            continue;
        }
        if b(e, "ownerUncertain") {
            uncertain_skipped += 1;
            continue;
        }
        candidate_entries += 1;
        candidate_bytes += size;
    }
    let _ = is_child;
    json!({
        "memberId": member_id,
        "deviceLevel": device_level,
        "isChild": is_child,
        "includeRetained": include_retained,
        "candidateEntries": candidate_entries,
        "candidateBytes": candidate_bytes,
        "retainedSkipped": retained_skipped,
        "pinnedSkipped": pinned_skipped,
        "uncertainSkipped": uncertain_skipped,
        "sharedEntries": shared_entries,
        "otherMemberEntries": other_member_entries,
        "totalEntries": entries.len(),
        "totalBytes": total_bytes,
        "expectedEntries": expectations.len(),
        "expectations": expectations,
    })
}

pub fn clear_outcome(entry: &Value, expected: &Value, local_copy_present: bool) -> &'static str {
    if !expectation_matches(entry, expected) {
        "expectationMismatch"
    } else if b(entry, "pinned") {
        "pinned"
    } else if b(entry, "retained") {
        "retained"
    } else if b(entry, "ownerUncertain") {
        "uncertainOwner"
    } else if local_copy_present || !s(entry, "localCopy").is_empty() {
        "localCopyProtected"
    } else {
        "cleared"
    }
}

/// 按最近使用时间淘汰非 pinned / 非 retained 条目，直到不超过配额。
pub fn compress_evictions(entries: &[Value], quota_bytes: i64) -> Vec<String> {
    let mut total: i64 = entries.iter().map(|e| i(e, "sizeBytes").max(0)).sum();
    if total <= quota_bytes {
        return Vec::new();
    }
    let mut candidates: Vec<&Value> = entries
        .iter()
        .filter(|e| !b(e, "pinned") && !b(e, "retained"))
        .collect();
    candidates.sort_by_key(|e| i(e, "lastUsedAtMs"));
    let mut out = Vec::new();
    for e in candidates {
        if total <= quota_bytes {
            break;
        }
        total -= i(e, "sizeBytes").max(0);
        out.push(s(e, "key").to_string());
    }
    out
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let empty = Vec::new();
    let entries = q.get("entries").and_then(Value::as_array).unwrap_or(&empty);
    match action {
        "scopePreview" => scope_preview(
            entries,
            s(q, "memberId"),
            b(q, "deviceLevel"),
            b(q, "isChild"),
            b(q, "includeRetained"),
        ),
        "expectationMatches" => json!({
            "matches": expectation_matches(q.get("entry").unwrap_or(&Value::Null), q.get("expected").unwrap_or(&Value::Null))
        }),
        "clearOutcome" => json!({
            "outcome": clear_outcome(
                q.get("entry").unwrap_or(&Value::Null),
                q.get("expected").unwrap_or(&Value::Null),
                b(q, "localCopyPresent"),
            )
        }),
        "compressEvictions" => json!({
            "keys": compress_evictions(entries, i(q, "quotaBytes"))
        }),
        _ => json!({ "error": "unknown cache_scope action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expectation_guards_all_fields() {
        let e = json!({ "key": "k", "sha256": "abc", "sizeBytes": 100, "retained": false, "pinned": false, "owner": "m1", "ownerUncertain": false, "localCopy": "" });
        let exp = expectation_from_entry(&e);
        assert!(expectation_matches(&e, &exp));
        let mut changed = e.clone();
        changed["sizeBytes"] = json!(101);
        assert!(!expectation_matches(&changed, &exp));
        assert_eq!(clear_outcome(&changed, &exp, false), "expectationMismatch");
    }

    #[test]
    fn preview_skips_pinned_retained_other_member() {
        let entries = vec![
            json!({ "key": "a", "sizeBytes": 10, "owner": "m1" }),
            json!({ "key": "b", "sizeBytes": 20, "owner": "m1", "pinned": true }),
            json!({ "key": "c", "sizeBytes": 30, "owner": "m1", "retained": true }),
            json!({ "key": "d", "sizeBytes": 40, "owner": "m2" }),
            json!({ "key": "e", "sizeBytes": 50, "owner": "", "ownerUncertain": true }),
        ];
        let p = scope_preview(&entries, "m1", false, false, false);
        assert_eq!(p["candidateEntries"], 1);
        assert_eq!(p["candidateBytes"], 10);
        assert_eq!(p["pinnedSkipped"], 1);
        assert_eq!(p["retainedSkipped"], 1);
        assert_eq!(p["otherMemberEntries"], 1);
        assert_eq!(p["uncertainSkipped"], 1);
        assert_eq!(p["totalBytes"], 150);
    }

    #[test]
    fn compress_evicts_lru_protecting_pinned() {
        let entries = vec![
            json!({ "key": "old", "sizeBytes": 60, "lastUsedAtMs": 1 }),
            json!({ "key": "pin", "sizeBytes": 50, "lastUsedAtMs": 2, "pinned": true }),
            json!({ "key": "new", "sizeBytes": 40, "lastUsedAtMs": 3 }),
        ];
        assert_eq!(compress_evictions(&entries, 100), vec!["old"]);
        assert_eq!(compress_evictions(&entries, 200), Vec::<String>::new());
    }
}
