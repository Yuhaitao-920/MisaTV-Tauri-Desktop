//! 对齐上游 `services/viewer/progress_merge.dart`、`services/viewer/history_progress_applier.dart`、
//! `services/sync/sync_bundle.dart`、`services/viewer/migration_drill.dart`、`services/viewer/member_runtime.dart`。
//! 成员进度事件校验、会话绑定、幂等合并、批量按 (sessionId, seq) 排序、墓碑与清空代次、
//! 历史进度落地与 LWW 快照合并、同步包事件展开、规范化 JSON 与内存 KV 契约。

use serde_json::{json, Map, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn arr(v: &Value, key: &str) -> Vec<Value> {
    v.get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}
fn obj(v: &Value, key: &str) -> Value {
    v.get(key).cloned().unwrap_or_else(|| json!({}))
}

/// 对齐 `validateProgressEvent`：按上游字段顺序校验，返回首个非法字段名。
pub fn validate_progress_event(event: &Value) -> Option<&'static str> {
    if s(event, "idempotencyId").trim().is_empty() {
        return Some("idempotencyId");
    }
    if s(event, "sessionId").trim().is_empty() {
        return Some("sessionId");
    }
    if i(event, "seq") < 1 {
        return Some("seq");
    }
    if i(event, "clearEpoch") < 0 {
        return Some("clearEpoch");
    }
    if i(event, "recordGeneration") < 0 {
        return Some("recordGeneration");
    }
    if i(event, "positionMs") < 0 {
        return Some("positionMs");
    }
    if i(event, "durationMs") < 0 {
        return Some("durationMs");
    }
    None
}

fn decision(event: &Value, outcome: &str, reason: &str, message: &str) -> Value {
    json!({
        "eventId": s(event, "idempotencyId"),
        "seq": i(event, "seq"),
        "outcome": outcome,
        "reason": reason,
        "message": message,
    })
}

fn merge_result(state: &Value, event: &Value, outcome: &str, reason: &str, message: &str) -> Value {
    json!({"state": state, "decision": decision(event, outcome, reason, message)})
}

fn state_records(state: &Value) -> Map<String, Value> {
    state
        .get("records")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}
fn state_tombstones(state: &Value) -> Map<String, Value> {
    state
        .get("tombstones")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}
fn state_writers(state: &Value) -> Map<String, Value> {
    state
        .get("writerSessions")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}
fn state_applied(state: &Value) -> Vec<String> {
    arr(state, "appliedEventIds")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}
fn state_session_last_seq(state: &Value) -> Map<String, Value> {
    state
        .get("sessionLastSeq")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

fn generation_of(state: &Value, target: &Value) -> i64 {
    let key = s(target, "key");
    if let Some(tomb) = state_tombstones(state).get(key) {
        return i(tomb, "recordGeneration");
    }
    if let Some(rec) = state_records(state).get(key) {
        return i(rec, "recordGeneration");
    }
    i(state, "generation")
}

fn with_state_fields(state: &Value, records: Map<String, Value>, tombstones: Map<String, Value>,
                     writers: Map<String, Value>, applied: Vec<String>, session_last_seq: Map<String, Value>) -> Value {
    let mut next = state.clone();
    if !next.is_object() {
        next = json!({});
    }
    let m = next.as_object_mut().unwrap();
    m.insert("records".into(), Value::Object(records));
    m.insert("tombstones".into(), Value::Object(tombstones));
    m.insert("writerSessions".into(), Value::Object(writers));
    m.insert("appliedEventIds".into(), Value::Array(applied.into_iter().map(Value::String).collect()));
    m.insert("sessionLastSeq".into(), Value::Object(session_last_seq));
    next
}

/// 对齐 `openSessionState`：同成员、非无痕、代次一致才授予写入权；
/// 删除后未明确重新播放时不授予写入权以避免旧数据复活。
pub fn open_session_state(state: &Value, session: &Value) -> Value {
    if s(state, "viewerId") != s(session, "viewerId") {
        return state.clone();
    }
    if b(&obj(session, "mode"), "isEphemeral") {
        return state.clone();
    }
    let target = obj(session, "target");
    let target_key = s(&target, "key").to_string();
    let current_generation = generation_of(state, &target);
    if i(session, "recordGeneration") != current_generation {
        return state.clone();
    }
    let tombstones = state_tombstones(state);
    let records = state_records(state);
    let mut writers = state_writers(state);
    if !records.contains_key(target_key.as_str()) && tombstones.contains_key(target_key.as_str()) && !b(session, "explicitReplay") {
        writers.remove(target_key.as_str());
        return with_state_fields(state, records, tombstones, writers,
                                 state_applied(state), state_session_last_seq(state));
    }
    writers.insert(target_key, Value::String(s(session, "sessionId").to_string()));
    with_state_fields(state, records, tombstones, writers,
                      state_applied(state), state_session_last_seq(state))
}

/// 对齐 `applyProgressEvent`：完整事件校验 → 会话绑定 → 成员归属 → 幂等 → 授权 → 代次 → 记录合并。
pub fn apply_progress_event(state: &Value, session: &Value, event: &Value, auth: &Value) -> Value {
    if let Some(invalid) = validate_progress_event(event) {
        return merge_result(state, event, "ignored", "invalidPayload", &format!("字段非法：{invalid}"));
    }
    if s(event, "sessionId") != s(session, "sessionId") {
        return merge_result(state, event, "conflict", "sessionBindingMismatch", "事件会话与打开时会话不一致");
    }
    if s(event, "viewerId") != s(session, "viewerId") || s(state, "viewerId") != s(session, "viewerId") {
        return merge_result(state, event, "ignored", "wrongViewer", "事件/会话归属成员与目标状态不一致");
    }
    let target = obj(session, "target");
    if obj(event, "target") != target {
        return merge_result(state, event, "conflict", "sessionBindingMismatch", "事件目标与打开时目标不一致");
    }
    if i(event, "clearEpoch") != i(session, "clearEpoch")
        || i(event, "recordGeneration") != i(session, "recordGeneration")
    {
        return merge_result(state, event, "conflict", "sessionBindingMismatch", "事件代次与会话打开时绑定不一致");
    }
    if b(&obj(session, "mode"), "isEphemeral") {
        return merge_result(state, event, "ignored", "ephemeralNotPersisted", "");
    }
    let event_id = s(event, "idempotencyId");
    if state_applied(state).iter().any(|x| x == event_id) {
        return merge_result(state, event, "ignored", "duplicateIgnored", "");
    }
    let viewer_id = s(session, "viewerId");
    let grants = auth.get("grants").and_then(Value::as_object).cloned().unwrap_or_default();
    let epochs = auth.get("epochs").and_then(Value::as_object).cloned().unwrap_or_default();
    let authorized = grants.get(viewer_id).and_then(Value::as_bool).unwrap_or(false);
    let auth_epoch = epochs.get(viewer_id).and_then(Value::as_i64).unwrap_or(0);
    if !authorized {
        let reason = if auth_epoch != i(session, "grantEpoch") { "sessionRevoked" } else { "unauthorized" };
        return merge_result(state, event, "ignored", reason, "");
    }
    if auth_epoch != i(session, "grantEpoch") {
        return merge_result(state, event, "ignored", "sessionRevoked", "");
    }
    if i(event, "clearEpoch") < i(state, "clearEpoch") {
        return merge_result(state, event, "ignored", "clearedStaleEpoch", "");
    }
    if i(event, "clearEpoch") > i(state, "clearEpoch") {
        return merge_result(state, event, "conflict", "futureClearEpoch", "");
    }
    let target_key = s(&target, "key").to_string();
    let current_generation = generation_of(state, &target);
    let records = state_records(state);
    let tombstones = state_tombstones(state);
    let writers = state_writers(state);
    if i(event, "recordGeneration") < current_generation {
        let blocked_by_delete = !records.contains_key(target_key.as_str()) && tombstones.contains_key(target_key.as_str());
        let reason = if blocked_by_delete { "deletedTombstoneBlock" } else { "staleGeneration" };
        return merge_result(state, event, "conflict", reason, "");
    }
    if i(event, "recordGeneration") > current_generation {
        return merge_result(state, event, "conflict", "futureGeneration", "");
    }
    let writer = writers.get(target_key.as_str()).and_then(Value::as_str).unwrap_or("");
    if !writer.is_empty() && writer != s(event, "sessionId") {
        return merge_result(state, event, "conflict", "writerSessionMismatch", "");
    }
    let mut applied = state_applied(state);
    applied.push(event_id.to_string());
    let mut last_seq = state_session_last_seq(state);
    last_seq.insert(s(event, "sessionId").to_string(), json!(i(event, "seq")));
    let position = i(event, "positionMs");
    let duration = i(event, "durationMs");
    let mut record = obj(event, "record");
    if !record.is_object() {
        record = json!({});
    }
    let r = record.as_object_mut().unwrap();
    r.insert("targetKey".into(), Value::String(target_key.clone()));
    r.insert("positionMs".into(), json!(position));
    r.insert("durationMs".into(), json!(duration));
    r.insert("recordGeneration".into(), json!(i(event, "recordGeneration")));
    r.insert("clearEpoch".into(), json!(i(event, "clearEpoch")));
    r.insert("updatedAtMs".into(), json!(i(event, "updatedAtMs")));
    let mut records = records;
    records.insert(target_key, record);
    let next = with_state_fields(state, records, tombstones, writers, applied, last_seq);
    merge_result(&next, event, "applied", "accepted", "")
}

/// 对齐 `applyProgressBatch`：先按 (sessionId, seq) 升序，再串行折叠状态。
pub fn apply_progress_batch(state: &Value, session: &Value, events: &[Value], auth: &Value) -> Vec<Value> {
    let mut ordered = events.to_vec();
    ordered.sort_by(|a, b| {
        s(a, "sessionId").cmp(s(b, "sessionId")).then(i(a, "seq").cmp(&i(b, "seq")))
    });
    let mut current = state.clone();
    let mut out = Vec::with_capacity(ordered.len());
    for event in &ordered {
        let result = apply_progress_event(&current, session, event, auth);
        current = result.get("state").cloned().unwrap_or(current);
        out.push(result);
    }
    out
}

/// 对齐 `deleteProgressRecordState`：提升目标代次并写墓碑，移除记录与写入权。
pub fn delete_progress_record_state(state: &Value, target: &Value, deleted_by_session_id: &str,
                                    deleted_at_ms: Option<i64>) -> Value {
    let target_key = s(target, "key").to_string();
    let next_generation = generation_of(state, target) + 1;
    let mut records = state_records(state);
    records.remove(target_key.as_str());
    let mut tombstones = state_tombstones(state);
    tombstones.insert(target_key.clone(), json!({
        "targetKey": target_key,
        "recordGeneration": next_generation,
        "deletedAtMs": deleted_at_ms.unwrap_or(0),
        "deletedBySessionId": deleted_by_session_id,
        "clearEpoch": i(state, "clearEpoch"),
    }));
    let mut writers = state_writers(state);
    writers.remove(target_key.as_str());
    with_state_fields(state, records, tombstones, writers,
                      state_applied(state), state_session_last_seq(state))
}

/// 对齐 `clearViewerState`：提升清空代次，清空记录/墓碑/写入权/序号。
pub fn clear_viewer_state(state: &Value, cleared_at_ms: Option<i64>) -> Value {
    let mut next = state.clone();
    let m = next.as_object_mut().unwrap();
    m.insert("clearEpoch".into(), json!(i(state, "clearEpoch") + 1));
    m.insert("lastClearedAtMs".into(), json!(cleared_at_ms.unwrap_or(i(state, "lastClearedAtMs"))));
    m.insert("records".into(), json!({}));
    m.insert("tombstones".into(), json!({}));
    m.insert("writerSessions".into(), json!({}));
    m.insert("sessionLastSeq".into(), json!({}));
    next
}

/// 对齐 `exportViewerBundle`：导出成员同步包（记录与墓碑按值列表）。
pub fn export_viewer_bundle(state: &Value, exported_at_ms: i64) -> Value {
    let records: Vec<Value> = state_records(state).values().cloned().collect();
    let tombstones: Vec<Value> = state_tombstones(state).values().cloned().collect();
    json!({
        "viewerId": s(state, "viewerId"),
        "clearEpoch": i(state, "clearEpoch"),
        "exportedAtMs": exported_at_ms,
        "lastClearedAtMs": i(state, "lastClearedAtMs"),
        "records": records,
        "tombstones": tombstones,
    })
}

fn version_of(updated_at: i64, event_id: &str) -> String {
    format!("{updated_at}|{event_id}")
}

fn version_updated_at_of(version: &str) -> i64 {
    let sep = version.find('|').unwrap_or(0);
    version[..sep].parse::<i64>().unwrap_or(0)
}

fn version_event_id_of(version: &str) -> String {
    match version.find('|') {
        Some(sep) => {
            let tail = version[sep + 1..].trim();
            if tail.is_empty() { format!("remote:{version}") } else { tail.to_string() }
        }
        None => format!("remote:{version}"),
    }
}

fn version_compare(a: &str, b: &str) -> i32 {
    let au = version_updated_at_of(a);
    let bu = version_updated_at_of(b);
    if au != bu { return if au < bu { -1 } else { 1 }; }
    let ae = version_event_id_of(a);
    let be = version_event_id_of(b);
    if ae == be { 0 } else if ae < be { -1 } else { 1 }
}

fn history_tomb_for(tombstones: &Value, key: &str) -> Option<String> {
    tombstones
        .get("deletedVersions")
        .and_then(Value::as_object)
        .and_then(|m| m.get(key))
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn history_version_blocked(tombstones: &Value, key: &str, version: &str) -> bool {
    if let Some(tomb) = history_tomb_for(tombstones, key) {
        if version_compare(version, &tomb) <= 0 { return true; }
    }
    if let Some(clear) = tombstones.get("clearVersion").and_then(Value::as_str) {
        if version_compare(version, clear) <= 0 { return true; }
    }
    false
}

fn history_key_of(item: &Value, target: &Value) -> String {
    let fk = s(item, "key");
    if !fk.is_empty() { return fk.to_string(); }
    s(target, "historyKey").to_string()
}

/// 对齐 `applyProgressToHistory`（纯决策版）：返回应写入的有限历史条目列表（受墓碑/清空版本保护）。
pub fn apply_progress_to_history(input: &Value) -> Value {
    let items = arr(input, "history");
    let tombstones = obj(input, "tombstones");
    let target = obj(input, "target");
    let full_item = obj(input, "fullItem");
    let history_key = history_key_of(&full_item, &target);
    if history_key.is_empty() {
        return json!({"changed": false, "items": items});
    }
    let position = i(input, "positionMs");
    let duration = i(input, "durationMs");
    let updated_at = i(input, "updatedAtMs");
    let version = version_of(updated_at, &format!("event:{}", s(input, "eventId")));
    if history_version_blocked(&tombstones, &history_key, &version) {
        return json!({"changed": false, "items": items});
    }
    let meta = obj(&target, "meta");
    let index = items.iter().position(|x| s(x, "key") == history_key);
    let next = if full_item.is_object() && !s(&full_item, "key").is_empty() {
        full_item
    } else if let Some(idx) = index {
        let mut item = items[idx].clone();
        let m = item.as_object_mut().unwrap();
        if let Some(v) = meta.get("flag").and_then(Value::as_str) {
            m.insert("flag".into(), Value::String(v.to_string()));
        }
        if let Some(v) = meta.get("episodeName").and_then(Value::as_str) {
            m.insert("episodeName".into(), Value::String(v.to_string()));
        }
        if let Some(v) = meta.get("episodeIndex").and_then(Value::as_str).and_then(|x| x.parse::<i64>().ok()) {
            m.insert("episodeIndex".into(), json!(v));
        }
        m.insert("positionMs".into(), json!(position));
        m.insert("durationMs".into(), json!(duration));
        m.insert("updatedAt".into(), json!(updated_at));
        item
    } else {
        let sep = history_key.find('|');
        let source_key = match sep { Some(p) => &history_key[..p], None => history_key.as_str() };
        let vod_id = match sep { Some(p) => &history_key[p + 1..], None => "" };
        let meta_str = |k: &str, dft: &str| meta.get(k).and_then(Value::as_str).unwrap_or(dft).to_string();
        json!({
            "key": history_key,
            "name": meta_str("name", source_key),
            "updatedAt": updated_at,
            "sourceKey": source_key,
            "sourceName": meta_str("sourceName", ""),
            "vodId": vod_id,
            "detailRequestId": meta_str("detailRequestId", ""),
            "remarks": meta_str("remarks", ""),
            "flag": meta_str("flag", ""),
            "episodeName": meta_str("episodeName", ""),
            "episodeIndex": meta.get("episodeIndex").and_then(Value::as_str).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
            "positionMs": position,
            "durationMs": duration,
        })
    };
    let mut out = items;
    match index {
        Some(idx) => out[idx] = next,
        None => out.push(next),
    }
    sort_and_limit_history(&mut out, i(input, "keepLimit"));
    json!({"changed": true, "items": out})
}

fn sort_and_limit_history(items: &mut Vec<Value>, keep_limit: i64) {
    let limit = if keep_limit > 0 { keep_limit as usize } else { 200 };
    items.sort_by(|a, b| i(b, "updatedAt").cmp(&i(a, "updatedAt")));
    if items.len() > limit {
        items.truncate(limit);
    }
}

/// 对齐 `updateHistoryProgressInStore`：按条目键原地更新，校验 expectedEpisodeToken 与墓碑。
pub fn update_history_progress_in_store(input: &Value) -> Value {
    let mut items = arr(input, "history");
    let history_key = s(input, "historyKey");
    let Some(index) = items.iter().position(|x| s(x, "key") == history_key) else {
        return json!({"changed": false, "items": items});
    };
    if let Some(expected) = input.get("expectedEpisodeToken").and_then(Value::as_str) {
        let old = &items[index];
        let token = format!("{}|{}|{}", s(old, "flag"), s(old, "episodeName"), i(old, "episodeIndex"));
        if token != expected {
            return json!({"changed": false, "items": items});
        }
    }
    let tombstones = obj(input, "tombstones");
    let version = version_of(i(input, "updatedAtMs"), &format!("event:{}", s(input, "eventId")));
    if history_version_blocked(&tombstones, history_key, &version) {
        return json!({"changed": false, "items": items});
    }
    let item = items[index].as_object_mut().unwrap();
    item.insert("positionMs".into(), json!(i(input, "positionMs")));
    item.insert("durationMs".into(), json!(i(input, "durationMs")));
    item.insert("updatedAt".into(), json!(i(input, "updatedAtMs")));
    sort_and_limit_history(&mut items, i(input, "keepLimit"));
    json!({"changed": true, "items": items})
}

/// 对齐 `mergeHistorySnapshotForViewer`：子窗口快照按 LWW 合并，不做「缺项即删除」。
pub fn merge_history_snapshot_for_viewer(input: &Value) -> Value {
    let incoming = match input.get("snapshotJson").and_then(Value::as_str) {
        Some(txt) => match serde_json::from_str::<Value>(txt) {
            Ok(Value::Array(a)) => a,
            _ => return json!({"changed": false, "items": arr(input, "history")}),
        },
        None => return json!({"changed": false, "items": arr(input, "history")}),
    };
    let current = arr(input, "history");
    let tombstones = obj(input, "tombstones");
    let mut events = Vec::new();
    for item in incoming.into_iter().filter(|x| x.is_object() && !s(x, "key").is_empty()) {
        let updated_at = i(&item, "updatedAt");
        let key = s(&item, "key").to_string();
        events.push(json!({
            "op": "upsert",
            "eventId": format!("child:{key}:{updated_at}"),
            "updatedAt": updated_at,
            "key": key,
            "item": item,
        }));
    }
    json!(merge_history(&current, &events, &tombstones, i(input, "keepLimit")))
}

/// 对齐 `mergeHistory`：LWW 合并历史条目与墓碑，按 keepLimit 截断。
pub fn merge_history(current: &[Value], incoming: &[Value], tombstones: &Value, keep_limit: i64) -> Value {
    let mut by_key: Map<String, Value> = Map::new();
    let mut versions: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for item in current.iter().chain(
        incoming.iter().filter(|e| s(e, "op") == "upsert").filter_map(|e| e.get("item"))
    ) {
        if !item.is_object() || s(item, "key").is_empty() { continue; }
        let key = s(item, "key").to_string();
        let version = format!("{}|remote:{}:{}", i(item, "updatedAt"), key, i(item, "updatedAt"));
        let replace = match by_key.get(&key) {
            None => true,
            Some(old) => {
                let old_v = versions.get(&key).cloned().unwrap_or_default();
                let cmp = version_updated_at_of(&version).cmp(&version_updated_at_of(&old_v))
                    .then(version_event_id_of(&version).cmp(&version_event_id_of(&old_v)));
                if cmp == std::cmp::Ordering::Greater {
                    true
                } else {
                    let _ = old;
                    false
                }
            }
        };
        if replace {
            by_key.insert(key.clone(), item.clone());
            versions.insert(key, version);
        }
    }
    let mut items: Vec<Value> = by_key.into_values().collect();
    sort_and_limit_history(&mut items, keep_limit);
    json!({"items": items, "itemVersions": versions, "deletedVersions": tombstones.get("deletedVersions").cloned().unwrap_or_else(|| json!({})), "clearVersion": tombstones.get("clearVersion").cloned()})
}

/// 对齐 `historyEventsOf`：把 clearVersion / deletedVersions / items 展开为有序同步事件。
pub fn history_events_of(snapshot: &Value) -> Vec<Value> {
    let mut events = Vec::new();
    if let Some(clear) = snapshot.get("clearVersion").and_then(Value::as_str) {
        if !clear.is_empty() {
            events.push(json!({
                "op": "clearAll",
                "eventId": version_event_id_of(clear),
                "updatedAt": version_updated_at_of(clear),
            }));
        }
    }
    if let Some(deleted) = snapshot.get("deletedVersions").and_then(Value::as_object) {
        for (key, ver) in deleted {
            let v = ver.as_str().unwrap_or("");
            if key.is_empty() || v.is_empty() { continue; }
            events.push(json!({
                "op": "delete",
                "eventId": version_event_id_of(v),
                "updatedAt": version_updated_at_of(v),
                "key": key,
            }));
        }
    }
    let versions = snapshot.get("itemVersions").and_then(Value::as_object).cloned().unwrap_or_default();
    for item in arr(snapshot, "items") {
        let key = s(&item, "key");
        if key.is_empty() { continue; }
        let ver = versions.get(key).and_then(Value::as_str).unwrap_or("");
        let event_id = if ver.is_empty() { format!("remote:{key}:{}", i(&item, "updatedAt")) } else { version_event_id_of(ver) };
        let updated_at = if ver.is_empty() { i(&item, "updatedAt") } else { version_updated_at_of(ver) };
        events.push(json!({
            "op": "upsert",
            "eventId": event_id,
            "updatedAt": updated_at,
            "key": key,
            "item": item,
        }));
    }
    events
}

/// 对齐 `canonicalJson`：键升序、无空白，用于迁移演练的字节级一致性比较。
pub fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let mut out = String::from("{");
            for (idx, key) in keys.into_iter().enumerate() {
                if idx > 0 { out.push(','); }
                out.push_str(&serde_json::to_string(key).unwrap_or_else(|_| "\"\"".into()));
                out.push(':');
                out.push_str(&canonical_json(&m[key]));
            }
            out.push('}');
            out
        }
        Value::Array(a) => {
            let parts: Vec<String> = a.iter().map(canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        other => serde_json::to_string(other).unwrap_or_else(|_| "null".into()),
    }
}

/// 对齐 `memoryViewerKv` 的进程内 KV 契约（快照与按 key 读写）。
pub fn memory_viewer_kv(q: &Value) -> Value {
    match s(q, "action") {
        "get" => json!({"value": obj(q, "store").get(s(q, "key")).cloned()}),
        "set" => {
            let mut store = obj(q, "store");
            if let Some(m) = store.as_object_mut() {
                m.insert(s(q, "key").to_string(), q.get("value").cloned().unwrap_or(Value::Null));
            }
            json!({"store": store})
        }
        "remove" => {
            let mut store = obj(q, "store");
            if let Some(m) = store.as_object_mut() {
                m.remove(s(q, "key"));
            }
            json!({"store": store})
        }
        _ => json!({"store": obj(q, "store")}),
    }
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "validateProgressEvent" => json!({"invalid": validate_progress_event(q)}),
        "openSessionState" => open_session_state(&obj(q, "state"), &obj(q, "session")),
        "applyProgressEvent" => apply_progress_event(&obj(q, "state"), &obj(q, "session"), &obj(q, "event"), &obj(q, "auth")),
        "applyProgressBatch" => json!({"results": apply_progress_batch(&obj(q, "state"), &obj(q, "session"), &arr(q, "events"), &obj(q, "auth"))}),
        "deleteProgressRecordState" => delete_progress_record_state(&obj(q, "state"), &obj(q, "target"), s(q, "deletedBySessionId"), q.get("deletedAtMs").and_then(Value::as_i64)),
        "clearViewerState" => clear_viewer_state(&obj(q, "state"), q.get("clearedAtMs").and_then(Value::as_i64)),
        "exportViewerBundle" => export_viewer_bundle(&obj(q, "state"), i(q, "exportedAtMs")),
        "applyProgressToHistory" => apply_progress_to_history(q),
        "updateHistoryProgressInStore" => update_history_progress_in_store(q),
        "mergeHistorySnapshotForViewer" => merge_history_snapshot_for_viewer(q),
        "historyEventsOf" => json!({"events": history_events_of(q)}),
        "canonicalJson" => json!({"json": canonical_json(&q.get("value").cloned().unwrap_or(Value::Null))}),
        "memoryViewerKv" => memory_viewer_kv(q),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Value {
        json!({
            "sessionId": "s1", "viewerId": "v1", "clearEpoch": 0, "recordGeneration": 0, "grantEpoch": 1,
            "mode": {"isEphemeral": false}, "explicitReplay": false,
            "target": {"key": "site|vod", "sourceKey": "site", "vodId": "vod"}
        })
    }
    fn state() -> Value {
        json!({"viewerId": "v1", "clearEpoch": 0, "generation": 0, "records": {}, "tombstones": {},
               "writerSessions": {}, "appliedEventIds": [], "sessionLastSeq": {}, "lastClearedAtMs": 0})
    }
    fn auth() -> Value { json!({"grants": {"v1": true}, "epochs": {"v1": 1}}) }
    fn event(id: &str, seq: i64) -> Value {
        json!({"idempotencyId": id, "sessionId": "s1", "viewerId": "v1", "seq": seq,
               "clearEpoch": 0, "recordGeneration": 0, "positionMs": 12000, "durationMs": 60000,
               "updatedAtMs": 1000, "target": {"key": "site|vod", "sourceKey": "site", "vodId": "vod"}})
    }

    #[test]
    fn validate_and_apply_progress_event_and_batch() {
        assert_eq!(validate_progress_event(&json!({"idempotencyId": ""})), Some("idempotencyId"));
        assert_eq!(validate_progress_event(&event("e1", 1)), None);
        let st = open_session_state(&state(), &session());
        assert_eq!(st["writerSessions"]["site|vod"], "s1");
        let r = apply_progress_event(&st, &session(), &event("e1", 1), &auth());
        assert_eq!(r["decision"]["outcome"], "applied");
        assert_eq!(r["state"]["records"]["site|vod"]["positionMs"], 12000);
        let dup = apply_progress_event(&r["state"], &session(), &event("e1", 1), &auth());
        assert_eq!(dup["decision"]["reason"], "duplicateIgnored");
        let batch = apply_progress_batch(&st, &session(), &[event("e2", 2), event("e1", 1)], &auth());
        assert_eq!(batch[0]["decision"]["eventId"], "e1");
        assert_eq!(batch[1]["decision"]["eventId"], "e2");
    }

    #[test]
    fn delete_tombstone_and_clear_epoch_guard() {
        let st = open_session_state(&state(), &session());
        let st = apply_progress_event(&st, &session(), &event("e1", 1), &auth())["state"].clone();
        let deleted = delete_progress_record_state(&st, &obj(&session(), "target"), "s1", Some(2000));
        assert_eq!(deleted["tombstones"]["site|vod"]["recordGeneration"], 1);
        assert!(deleted["writerSessions"].get("site|vod").is_none());
        let blocked = apply_progress_event(&deleted, &session(), &event("e2", 2), &auth());
        assert_eq!(blocked["decision"]["reason"], "deletedTombstoneBlock");
        let cleared = clear_viewer_state(&st, Some(3000));
        assert_eq!(cleared["clearEpoch"], 1);
        assert_eq!(cleared["records"], json!({}));
    }

    #[test]
    fn history_apply_update_snapshot_and_events() {
        let applied = apply_progress_to_history(&json!({
            "history": [], "tombstones": {}, "positionMs": 5000, "durationMs": 60000,
            "updatedAtMs": 1000, "eventId": "e1", "keepLimit": 200,
            "target": {"historyKey": "site|vod", "meta": {"name": "影片", "sourceName": "站点"}}
        }));
        assert_eq!(applied["changed"], true);
        assert_eq!(applied["items"][0]["key"], "site|vod");
        let updated = update_history_progress_in_store(&json!({
            "history": applied["items"], "tombstones": {}, "historyKey": "site|vod",
            "positionMs": 9000, "durationMs": 60000, "updatedAtMs": 2000, "eventId": "e2", "keepLimit": 200
        }));
        assert_eq!(updated["items"][0]["positionMs"], 9000);
        let snapshot = json!({"clearVersion": "", "deletedVersions": {}, "items": applied["items"]});
        assert_eq!(history_events_of(&snapshot).len(), 1);
        assert_eq!(merge_history_snapshot_for_viewer(&json!({
            "history": [], "snapshotJson": applied["items"].to_string(), "keepLimit": 200
        }))["items"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn canonical_json_sorts_keys_and_memory_kv_roundtrips() {
        assert_eq!(canonical_json(&json!({"b": 1, "a": [2, {"d": 4, "c": 3}]})),
                   "{\"a\":[2,{\"c\":3,\"d\":4}],\"b\":1}");
        let kv = memory_viewer_kv(&json!({"action": "set", "store": {}, "key": "k", "value": 7}));
        assert_eq!(memory_viewer_kv(&json!({"action": "get", "store": kv["store"], "key": "k"}))["value"], 7);
        assert_eq!(export_viewer_bundle(&state(), 42)["exportedAtMs"], 42);
    }
}
