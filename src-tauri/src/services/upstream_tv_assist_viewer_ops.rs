//! 上游 `tv_assist` / `viewer` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `TvAssistService.revokeSession` / `setActionHandler`、
//! `TvAssistLocalConfirmGuard.resetForTest`、`TvAssistSessionHost.debugResetForTest`、
//! `HistoryTargetInfo.addAll`、`LegacySyncResourcePolicy.readByLegacyClient` /
//! `writeByLegacyClient`、`LocalStoreSnapshotAdapter.toLocalStoreSnapshot` 与
//! `MigrationDrill.failCandidate`。
//! 关键约束：TV 助手撤销幂等且保留等待扫码态、旧客户端仅可读写白名单资源、
//! 迁移快照按 order+legacyKey 稳定排序且墓碑版本保留、失败演练不改活跃库。

use serde_json::{json, Value};

pub const LEGACY_WRITABLE_RESOURCES: &[&str] = &[
    "history",
    "favorites",
    "searchHistory",
    "skipSegments",
    "subtitleChoices",
];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 对齐 `TvAssistService.revokeSession`：off 或空等待态幂等，否则撤销会话。
pub fn revoke_session(state: &Value, reason: &str) -> Value {
    let phase = s(state, "phase");
    if phase == "off" {
        return state.clone();
    }
    let waiting_clean = phase == "waitingScan"
        && !state.get("entryExpiresAt").is_some()
        && state.get("session").is_none()
        && state.get("pending").is_none();
    if waiting_clean {
        return state.clone();
    }
    let mut next = state.clone();
    next["phase"] = json!("off");
    next["reason"] = json!(if reason.is_empty() {
        "endedByTv"
    } else {
        reason
    });
    next["session"] = Value::Null;
    next["pending"] = Value::Null;
    next
}

/// 对齐 `TvAssistService.setActionHandler`：安装动作处理器。
pub fn set_action_handler(installed: bool) -> Value {
    json!({"handlerInstalled": installed})
}

/// 对齐 `TvAssistLocalConfirmGuard.resetForTest`：仅清阻塞标记。
pub fn reset_for_test() -> Value {
    json!({"blocked": false})
}

/// 对齐 `TvAssistSessionHost.debugResetForTest`：复位全部会话与确认状态。
pub fn debug_reset_for_test() -> Value {
    json!({
        "disposed": false,
        "starting": false,
        "stopWhenStarted": false,
        "sensitiveOpen": false,
        "previewing": false,
        "error": "",
        "memberIdAtStart": "",
        "profileIdAtStart": "",
        "activeOperationBinding": null,
        "activeConfirmDismiss": null,
        "confirmInvalidated": false,
        "activeImportRequestId": "",
        "epgGuardTarget": null,
        "pendingEpgTarget": null,
        "pushStartWaitMs": 4000,
        "localConfirmGuard": reset_for_test(),
    })
}

/// 对齐 `HistoryTargetInfo.addAll`：校验必填字段，按 endedAtMs/activeMs 保留最新记录。
pub fn add_all(by_id: &mut serde_json::Map<String, Value>, raw: &[Value]) -> i64 {
    let mut added = 0;
    for item in raw {
        let Some(map) = item.as_object() else {
            continue;
        };
        let field = |k: &str| map.get(k).cloned().unwrap_or(Value::Null);
        let id = field("id");
        let id = id.as_str().unwrap_or("");
        let member_id = field("memberId");
        let member_id = member_id.as_str().unwrap_or("");
        let work_id = field("workId");
        let work_id = work_id.as_str().unwrap_or("");
        let num = |k: &str| map.get(k).and_then(Value::as_i64).unwrap_or(0);
        let active_ms = num("activeMs");
        let started_at_ms = num("startedAtMs");
        let ended_at_ms = num("endedAtMs");
        if id.is_empty()
            || member_id.is_empty()
            || work_id.is_empty()
            || active_ms <= 0
            || started_at_ms <= 0
            || ended_at_ms < started_at_ms
        {
            continue;
        }
        match by_id.get(id) {
            None => {
                by_id.insert(id.to_string(), item.clone());
                added += 1;
            }
            Some(old) => {
                let old_ended = i(old, "endedAtMs");
                let old_active = i(old, "activeMs");
                if ended_at_ms > old_ended || (ended_at_ms == old_ended && active_ms > old_active) {
                    by_id.insert(id.to_string(), item.clone());
                    added += 1;
                }
            }
        }
    }
    added
}

fn is_legacy_writable_resource(resource: &str) -> bool {
    LEGACY_WRITABLE_RESOURCES.contains(&resource)
}

pub fn read_by_legacy_client(resources: &Value, resource: &str) -> Value {
    if !is_legacy_writable_resource(resource) {
        return Value::Null;
    }
    resources.get(resource).cloned().unwrap_or(Value::Null)
}

pub fn write_by_legacy_client(
    resources: &mut serde_json::Map<String, Value>,
    resource: &str,
    content: &str,
) -> bool {
    if !is_legacy_writable_resource(resource) {
        return false;
    }
    resources.insert(resource.to_string(), json!(content));
    true
}

/// 对齐 `LocalStoreSnapshotAdapter.toLocalStoreSnapshot`：分类排序并构建墓碑与 clearVersion。
pub fn to_local_store_snapshot(data: &Value) -> Value {
    let mut history = Vec::new();
    let mut favorites = Vec::new();
    let mut search_items: Vec<(i64, String)> = Vec::new();
    let mut skip_segments = serde_json::Map::new();
    let mut subtitle_choices = serde_json::Map::new();
    let mut records: Vec<&Value> = data["records"]
        .as_array()
        .map(|a| a.iter().filter(|r| r.is_object()).collect())
        .unwrap_or_default();
    records.sort_by(|a, b| {
        let order = i(a, "order").cmp(&i(b, "order"));
        if order != std::cmp::Ordering::Equal {
            order
        } else {
            s(a, "legacyKey").cmp(s(b, "legacyKey"))
        }
    });
    for record in records {
        let key = s(record, "legacyKey");
        let payload = record.get("payload").cloned().unwrap_or_else(|| json!({}));
        let (category, parts) = parse_legacy_key(&key);
        match category {
            "history" => history.push(payload),
            "favorite" => favorites.push(payload),
            "search" => search_items.push((i(&payload, "index"), s(&payload, "value").to_string())),
            "skip" => {
                if let Some(part) = parts.first() {
                    skip_segments.insert(part.clone(), payload);
                }
            }
            "subtitle" => {
                if parts.len() >= 2 {
                    let entry = subtitle_choices
                        .entry(parts[0].clone())
                        .or_insert_with(|| json!({}));
                    entry[&parts[1]] = json!(s(&payload, "choice"));
                }
            }
            _ => {}
        }
    }
    search_items.sort_by(|a, b| a.0.cmp(&b.0));
    let search_history: Vec<Value> = search_items
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(_, v)| json!(v))
        .collect();
    let mut deleted = serde_json::Map::new();
    let mut tombstones: Vec<&Value> = data["tombstones"]
        .as_array()
        .map(|a| a.iter().filter(|t| t.is_object()).collect())
        .unwrap_or_default();
    tombstones.sort_by(|a, b| {
        let order = i(a, "order").cmp(&i(b, "order"));
        if order != std::cmp::Ordering::Equal {
            order
        } else {
            s(a, "legacyKey").cmp(s(b, "legacyKey"))
        }
    });
    for tomb in tombstones {
        let (_, parts) = parse_legacy_key(&s(tomb, "legacyKey"));
        let Some(key) = parts.first() else {
            continue;
        };
        let version = s(tomb, "version");
        let value = if version.is_empty() {
            let stamp = i(tomb, "deletedAtMs");
            format!("{:016}|legacy", stamp).into()
        } else {
            json!(version)
        };
        deleted.insert(key.clone(), value);
    }
    let mut history_tombstones = json!({"deleted": Value::Object(deleted)});
    let clear_version = s(data, "clearVersion");
    if !clear_version.is_empty() {
        history_tombstones["clear"] = json!(clear_version);
    }
    json!({
        "history": history,
        "favorites": favorites,
        "searchHistory": search_history,
        "skipSegments": Value::Object(skip_segments),
        "subtitleChoices": Value::Object(subtitle_choices),
        "historyTombstones": history_tombstones,
    })
}

fn parse_legacy_key(key: &str) -> (&'static str, Vec<String>) {
    let parts: Vec<String> = key.split('|').map(|p| p.to_string()).collect();
    let category = match parts.first().map(|s| s.as_str()) {
        Some("history") => "history",
        Some("favorite") => "favorite",
        Some("search") => "search",
        Some("skip") => "skip",
        Some("subtitle") => "subtitle",
        _ => "unknown",
    };
    (category, parts.into_iter().skip(1).collect())
}

/// 对齐 `MigrationDrill.failCandidate`：失败演练保持 activeAfter = activeBefore。
pub fn fail_candidate(
    reason: &str,
    point: &str,
    active_before: &Value,
    bytes: i64,
    elapsed_ms: i64,
    source_digest: &str,
    live_count: i64,
    tombstone_count: i64,
    quarantined_count: i64,
) -> Value {
    json!({
        "ok": false,
        "reason": reason,
        "failurePoint": point,
        "activeBefore": active_before,
        "activeAfter": active_before,
        "bytes": bytes,
        "elapsedMs": elapsed_ms,
        "sourceDigest": source_digest,
        "recordCount": live_count,
        "tombstoneCount": tombstone_count,
        "createdRecords": 0,
        "eventKeys": [],
        "quarantinedCount": quarantined_count,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "revokeSession" => revoke_session(
            q.get("state").unwrap_or(&json!({})),
            if q.get("reason").is_some() {
                s(q, "reason")
            } else {
                "endedByTv"
            },
        ),
        "setActionHandler" => set_action_handler(b(q, "installed")),
        "resetForTest" => reset_for_test(),
        "debugResetForTest" => debug_reset_for_test(),
        "addAll" => {
            let mut by_id = q["byId"].as_object().cloned().unwrap_or_default();
            let added = add_all(
                &mut by_id,
                q["raw"].as_array().map(|a| a.as_slice()).unwrap_or(&[]),
            );
            json!({"byId": Value::Object(by_id), "added": added})
        }
        "readByLegacyClient" => {
            read_by_legacy_client(q.get("resources").unwrap_or(&json!({})), s(q, "resource"))
        }
        "writeByLegacyClient" => {
            let mut resources = q["resources"].as_object().cloned().unwrap_or_default();
            let ok = write_by_legacy_client(&mut resources, s(q, "resource"), s(q, "content"));
            json!({"ok": ok, "resources": Value::Object(resources)})
        }
        "toLocalStoreSnapshot" => to_local_store_snapshot(q.get("data").unwrap_or(&json!({}))),
        "failCandidate" => fail_candidate(
            s(q, "reason"),
            s(q, "point"),
            q.get("activeBefore").unwrap_or(&json!({})),
            i(q, "bytes"),
            i(q, "elapsedMs"),
            s(q, "sourceDigest"),
            i(q, "liveCount"),
            i(q, "tombstoneCount"),
            i(q, "quarantinedCount"),
        ),
        _ => json!({"error": "unknown upstream_tv_assist_viewer_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revoke_session_is_idempotent_on_off() {
        let off = json!({"phase": "off"});
        assert_eq!(revoke_session(&off, "endedByTv"), off);
        let waiting = json!({"phase": "waitingScan"});
        assert_eq!(revoke_session(&waiting, "endedByTv"), waiting);
        let active = json!({"phase": "paired", "session": {"id": "s1"}});
        let out = revoke_session(&active, "user");
        assert_eq!(out["phase"], "off");
        assert_eq!(out["reason"], "user");
        assert!(out["session"].is_null());
    }

    #[test]
    fn legacy_guard_restricts_resources() {
        let mut resources = serde_json::Map::new();
        assert!(!write_by_legacy_client(
            &mut resources,
            "viewerIdentity",
            "x"
        ));
        assert!(write_by_legacy_client(&mut resources, "history", "h1"));
        assert_eq!(
            read_by_legacy_client(&Value::Object(resources), "history"),
            json!("h1")
        );
        assert!(read_by_legacy_client(&json!({"viewerIdentity": "x"}), "viewerIdentity").is_null());
    }

    #[test]
    fn history_targets_keep_latest_ended_or_active() {
        let mut by_id = serde_json::Map::new();
        let raw = vec![
            json!({"id": "t1", "memberId": "m", "workId": "w", "activeMs": 100, "startedAtMs": 10, "endedAtMs": 110}),
            json!({"id": "t1", "memberId": "m", "workId": "w", "activeMs": 200, "startedAtMs": 10, "endedAtMs": 110}),
            json!({"id": "bad", "memberId": "m", "workId": "w", "activeMs": 0, "startedAtMs": 10, "endedAtMs": 20}),
        ];
        assert_eq!(add_all(&mut by_id, &raw), 2);
        assert_eq!(by_id["t1"]["activeMs"], 200);
        assert!(by_id.get("bad").is_none());
    }

    #[test]
    fn snapshot_sorts_search_and_keeps_tombstones() {
        let data = json!({
            "records": [
                {"order": 2, "legacyKey": "search|1", "payload": {"index": 1, "value": "B"}},
                {"order": 1, "legacyKey": "search|0", "payload": {"index": 0, "value": "A"}},
                {"order": 3, "legacyKey": "subtitle|w1|e1", "payload": {"choice": "zh"}},
                {"order": 4, "legacyKey": "history|h1", "payload": {"id": "h1"}}
            ],
            "tombstones": [{"order": 1, "legacyKey": "history|h2", "version": "v9"}],
            "clearVersion": "cv1"
        });
        let out = to_local_store_snapshot(&data);
        assert_eq!(out["searchHistory"], json!(["A", "B"]));
        assert_eq!(out["subtitleChoices"]["w1"]["e1"], "zh");
        assert_eq!(out["historyTombstones"]["deleted"]["h2"], "v9");
        assert_eq!(out["historyTombstones"]["clear"], "cv1");
    }

    #[test]
    fn fail_candidate_never_changes_active() {
        let active = json!({"version": 42});
        let out = fail_candidate("bad", "write", &active, 10, 1, "sha", 3, 1, 0);
        assert_eq!(out["activeBefore"], active);
        assert_eq!(out["activeAfter"], active);
        assert_eq!(out["createdRecords"], 0);
    }
}
