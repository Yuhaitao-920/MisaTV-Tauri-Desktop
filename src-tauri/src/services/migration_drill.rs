//! 对齐上游 `services/viewer/migration_drill.dart`：旧端个人数据可信迁移演练。
//! 指针/提交标记/恢复副本链式判定，绝不静默覆盖已提交的新数据。
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

pub fn parse_legacy_record(raw: &Value) -> Option<Value> {
    let key = s(raw, "legacyKey");
    let name = s(raw, "name");
    if key.is_empty() || !raw.get("name").map(|v| v.is_string()).unwrap_or(false) {
        return None;
    }
    for field in ["updatedAtMs", "positionMs", "durationMs"] {
        if !raw.get(field).map(|v| v.is_i64()).unwrap_or(false) {
            return None;
        }
    }
    if let Some(ver) = raw.get("version") {
        if !ver.is_null() && !ver.is_string() {
            return None;
        }
    }
    if let Some(order) = raw.get("order") {
        if !order.is_i64() {
            return None;
        }
    }
    if let Some(payload) = raw.get("payload") {
        if !payload.is_object() && !payload.is_null() {
            return None;
        }
    }
    Some(json!({
        "legacyKey": key,
        "name": name,
        "updatedAtMs": i(raw, "updatedAtMs"),
        "positionMs": i(raw, "positionMs"),
        "durationMs": i(raw, "durationMs"),
        "version": s(raw, "version"),
        "order": i(raw, "order"),
        "payload": raw.get("payload").cloned().unwrap_or(Value::Null),
    }))
}

pub fn parse_legacy_tombstone(raw: &Value) -> Option<Value> {
    let key = s(raw, "legacyKey");
    if key.is_empty() || !raw.get("deletedAtMs").map(|v| v.is_i64()).unwrap_or(false) {
        return None;
    }
    if let Some(ver) = raw.get("version") {
        if !ver.is_null() && !ver.is_string() {
            return None;
        }
    }
    if let Some(order) = raw.get("order") {
        if !order.is_i64() {
            return None;
        }
    }
    Some(json!({
        "legacyKey": key,
        "deletedAtMs": i(raw, "deletedAtMs"),
        "version": s(raw, "version"),
        "order": i(raw, "order"),
    }))
}

/// 完整版本串优先（同毫秒不同事件也能比较），其次时间，其次旧端顺序。
pub fn newer_candidate(a: &Value, b: &Value, a_is_tombstone: bool, b_is_tombstone: bool) -> bool {
    let av = s(a, "version");
    let bv = s(b, "version");
    if !av.is_empty() && !bv.is_empty() && av != bv {
        return av > bv;
    }
    let at = if a_is_tombstone { i(a, "deletedAtMs") } else { i(a, "updatedAtMs") };
    let bt = if b_is_tombstone { i(b, "deletedAtMs") } else { i(b, "updatedAtMs") };
    if at != bt {
        return at > bt;
    }
    if a_is_tombstone != b_is_tombstone {
        return a_is_tombstone; // 同时间删除优先
    }
    i(a, "order") > i(b, "order")
}

/// 合并旧端记录与墓碑；删除/清空时间与记录更新时间相同视为证据不足，隔离待确认。
pub fn merge_candidates(records: &[Value], tombstones: &[Value]) -> Value {
    let mut recs = BTreeMap::<String, Value>::new();
    let mut del = BTreeMap::<String, Value>::new();
    for r in records.iter().filter_map(parse_legacy_record) {
        recs.insert(s(&r, "legacyKey").into(), r);
    }
    for t in tombstones.iter().filter_map(parse_legacy_tombstone) {
        del.insert(s(&t, "legacyKey").into(), t);
    }
    let keys: BTreeSet<String> = recs.keys().chain(del.keys()).cloned().collect();
    let mut kept = BTreeMap::new();
    let mut deleted = BTreeMap::new();
    let mut quarantined = Vec::new();
    for key in keys {
        match (recs.get(&key), del.get(&key)) {
            (Some(r), Some(t)) => {
                let rec_time = i(r, "updatedAtMs");
                let del_time = i(t, "deletedAtMs");
                if rec_time == del_time && s(r, "version") == s(t, "version") {
                    quarantined.push(r.clone());
                } else if newer_candidate(t, r, true, false) {
                    deleted.insert(key.clone(), t.clone());
                } else {
                    kept.insert(key.clone(), r.clone());
                }
            }
            (Some(r), None) => { kept.insert(key.clone(), r.clone()); }
            (None, Some(t)) => { deleted.insert(key.clone(), t.clone()); }
            (None, None) => {}
        }
    }
    json!({
        "records": kept.into_values().collect::<Vec<_>>(),
        "tombstones": deleted.into_values().collect::<Vec<_>>(),
        "quarantinedRecords": quarantined,
    })
}

/// 对齐 `TrustedReadSource` + `MigrationFailurePoint` 的组合判定。
pub fn trusted_read(
    has_new_data: bool,
    pointer_valid: bool,
    commit_marker_valid: bool,
    commit_intent_present: bool,
    recovery_copy_valid: bool,
    legacy_valid: bool,
) -> Value {
    let (source, read_only, paused, can_retry, failure_point, reason) =
        if has_new_data && commit_marker_valid && !pointer_valid {
            ("none", true, true, false, "pointerDamagedAfterCommit", "已提交新数据，指针损坏时不回读旧键")
        } else if has_new_data {
            ("generation", false, false, false, "none", "已有有效新数据，忽略旧源变化")
        } else if pointer_valid && recovery_copy_valid {
            ("recoveryCopy", true, true, false, "activeAndRecoveryCorrupted", "主文件与恢复副本均需校验")
        } else if !pointer_valid && recovery_copy_valid {
            ("recoveryCopy", true, true, false, "crashAfterPointerSwitch", "主文件损坏，使用同代恢复副本只读验证")
        } else if commit_intent_present && !commit_marker_valid && pointer_valid {
            ("legacy", true, true, true, "crashBeforePointerSwitch", "已写指针但未提交，不启用未确认候选")
        } else if commit_intent_present && !commit_marker_valid {
            ("recoveryMode", true, true, true, "commitMarkerWriteFailed", "指针切换前提交意图存在但缺少提交证据")
        } else if legacy_valid {
            ("legacy", false, false, true, "none", "旧源有效，可执行迁移演练")
        } else {
            ("none", true, true, true, "readError", "无可信数据源")
        };
    json!({
        "source": source,
        "readOnly": read_only,
        "memberWritesPaused": paused,
        "canRetry": can_retry,
        "failurePoint": failure_point,
        "reason": reason,
        "sourceChangedIgnored": has_new_data,
    })
}

/// 上游 `migration_drill.dart` 的清除版本判定：`clearAtMs` + `clearScopePrefix`
/// 与 `syncVersion` 字符串版本。旧键只有在清除时间之后更新、且不在清除作用域内才保留。
pub fn parse_clear_policy(map: &Value) -> Value {
    let clear_at_ms = map.get("clearAtMs").and_then(Value::as_i64);
    let clear_scope = map
        .get("clearScopePrefix")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let sync_version = map
        .get("syncVersion")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    json!({
        "clearAtMs": clear_at_ms,
        "clearScopePrefix": clear_scope,
        "syncVersion": sync_version,
    })
}

pub fn legacy_key_cleared(policy: &Value, legacy_key: &str, updated_at_ms: i64) -> bool {
    let Some(clear_at) = policy.get("clearAtMs").and_then(Value::as_i64) else {
        return false;
    };
    let prefix = policy.get("clearScopePrefix").and_then(Value::as_str).unwrap_or("");
    updated_at_ms <= clear_at && (prefix.is_empty() || legacy_key.starts_with(prefix))
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "parseClearPolicy" => parse_clear_policy(q.get("map").unwrap_or(&Value::Null)),
        "legacyKeyCleared" => json!({ "cleared": legacy_key_cleared(
            q.get("policy").unwrap_or(&Value::Null),
            s(q, "legacyKey"),
            q.get("updatedAtMs").and_then(Value::as_i64).unwrap_or(0),
        ) }),
        "parseLegacyRecord" => match parse_legacy_record(q.get("record").unwrap_or(&Value::Null)) {
            Some(v) => json!({ "ok": true, "record": v }),
            None => json!({ "ok": false, "error": "旧记录字段非法" }),
        },
        "mergeCandidates" => {
            let empty = Vec::new();
            let records = q.get("records").and_then(Value::as_array).unwrap_or(&empty);
            let tombs = q.get("tombstones").and_then(Value::as_array).unwrap_or(&empty);
            merge_candidates(records, tombs)
        }
        "trustedRead" => trusted_read(
            b(q, "hasNewData"),
            b(q, "pointerValid"),
            b(q, "commitMarkerValid"),
            b(q, "commitIntentPresent"),
            b(q, "recoveryCopyValid"),
            b(q, "legacyValid"),
        ),
        _ => json!({ "error": "unknown migration_drill action" }),
    }
}

fn b(q: &Value, key: &str) -> bool {
    q.get(key).and_then(Value::as_bool).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_legacy_parsing() {
        assert!(parse_legacy_record(&json!({ "legacyKey": "k", "name": "A", "updatedAtMs": 1, "positionMs": 0, "durationMs": 100 })).is_some());
        assert!(parse_legacy_record(&json!({ "legacyKey": "", "name": "A", "updatedAtMs": 1, "positionMs": 0, "durationMs": 100 })).is_none());
        assert!(parse_legacy_record(&json!({ "legacyKey": "k", "name": "A", "updatedAtMs": 1, "positionMs": 0, "durationMs": 100, "version": 7 })).is_none());
        assert!(parse_legacy_tombstone(&json!({ "legacyKey": "k", "deletedAtMs": 1 })).is_some());
        assert!(parse_legacy_tombstone(&json!({ "legacyKey": "k" })).is_none());
    }

    #[test]
    fn equal_time_tombstone_quarantines_record() {
        let rec = json!({ "legacyKey": "k", "name": "A", "updatedAtMs": 500, "positionMs": 10, "durationMs": 100, "version": "500|d:1" });
        let tomb = json!({ "legacyKey": "k", "deletedAtMs": 500, "version": "500|d:1" });
        let out = merge_candidates(&[rec.clone()], &[tomb]);
        assert_eq!(out["records"].as_array().unwrap().len(), 0);
        assert_eq!(out["quarantinedRecords"].as_array().unwrap().len(), 1);
        assert_eq!(out["quarantinedRecords"][0]["legacyKey"], "k");
    }

    #[test]
    fn version_breaks_tie() {
        let older = json!({ "legacyKey": "k", "name": "A", "updatedAtMs": 500, "positionMs": 10, "durationMs": 100, "version": "500|d:1" });
        let newer = json!({ "legacyKey": "k", "name": "A", "updatedAtMs": 500, "positionMs": 20, "durationMs": 100, "version": "500|d:2" });
        assert!(newer_candidate(&newer, &older, false, false));
        let out = merge_candidates(&[older, newer], &[]);
        assert_eq!(out["records"][0]["positionMs"], 20);
    }

    #[test]
    fn committed_new_data_never_rolls_back() {
        let out = trusted_read(true, false, true, true, true, true);
        assert_eq!(out["source"], "none");
        assert_eq!(out["failurePoint"], "pointerDamagedAfterCommit");
        assert_eq!(out["memberWritesPaused"], true);
        assert_eq!(trusted_read(false, false, false, true, true, false)["source"], "recoveryCopy");
        assert_eq!(trusted_read(false, true, false, true, false, true)["failurePoint"], "crashBeforePointerSwitch");
    }

    #[test]
    fn clear_policy_scopes_legacy_keys() {
        let policy = parse_clear_policy(&json!({"clearAtMs": 1000, "clearScopePrefix": "ls:[\"fav\"", "syncVersion": "v2"}));
        assert_eq!(policy["syncVersion"], "v2");
        assert_eq!(policy["clearAtMs"], 1000);
        assert!(legacy_key_cleared(&policy, "ls:[\"fav\",\"a\"]", 900));
        assert!(!legacy_key_cleared(&policy, "ls:[\"hist\",\"a\"]", 900));
        assert!(!legacy_key_cleared(&policy, "ls:[\"fav\",\"a\"]", 1001));
    }
}
