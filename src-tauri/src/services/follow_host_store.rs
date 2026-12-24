//! 追剧中心作用域绑定存储与原子批量观看变更（对齐上游 `lib/services/follow_center/follow_host_store.dart`）。
//!
//! 写入必须锁定发起时捕获的 `viewerId|profileId`，防止写入途中切换成员导致
//! A 的状态泄漏到 B；观看文档一次计算、一次写回，失败不留半批。

use serde_json::{json, Map, Value};

use super::download_identity::is_trusted_episode_token;
use super::follow_catalog::parse_follow_episode_token;

pub fn parse_follow_scope(scope: &str) -> (String, String) {
    match scope.find('|') {
        Some(i) => (scope[..i].to_string(), scope[i + 1..].to_string()),
        None => (scope.to_string(), String::new()),
    }
}

pub fn follow_scope_string(viewer: &str, profile_id: Option<&str>) -> String {
    format!("{}|{}", viewer, profile_id.unwrap_or(""))
}

/// 读取某个成员 + 订阅槽位的 FollowBook JSON；文档损坏返回 `None`，
/// 调用方必须保留原始文本并停止回写。
pub fn load_book(raw_doc: Option<&str>, profile_id: &str) -> Option<Value> {
    let raw = raw_doc.unwrap_or("").trim();
    if raw.is_empty() {
        return Some(json!({ "groups": [], "items": [] }));
    }
    let doc: Value = serde_json::from_str(raw).ok()?;
    let obj = doc.as_object()?;
    let payload_raw = obj.get(profile_id)?.as_str().unwrap_or("").trim();
    if payload_raw.is_empty() {
        return Some(json!({ "groups": [], "items": [] }));
    }
    serde_json::from_str(payload_raw).ok()
}

/// 只把 book 写入捕获的 `profileId` 槽位，其余槽位原样保留；原文档损坏返回 `Err`。
pub fn save_book(raw_doc: Option<&str>, profile_id: &str, book: &Value) -> Result<String, String> {
    let mut doc = Map::new();
    let raw = raw_doc.unwrap_or("").trim();
    if !raw.is_empty() {
        let parsed: Value = serde_json::from_str(raw).map_err(|_| "follow book doc corrupt")?;
        let obj = parsed.as_object().ok_or("follow book doc corrupt")?;
        doc = obj.clone();
    }
    let encoded = serde_json::to_string(book).map_err(|e| e.to_string())?;
    doc.insert(profile_id.to_string(), json!(encoded));
    serde_json::to_string(&Value::Object(doc)).map_err(|e| e.to_string())
}

/// 仅提取某个作品的工作记录，转换为 FollowWatchMark 列表。
pub fn watch_marks_for(watch_doc: Option<&str>, work_id: &str) -> Vec<Value> {
    let entries = match parse_watch_doc(watch_doc) {
        Some(v) => v.0,
        None => return Vec::new(),
    };
    let prefix = format!("{work_id}|");
    entries
        .values()
        .filter(|rec| {
            rec.get("key")
                .and_then(Value::as_str)
                .unwrap_or("")
                .starts_with(&prefix)
        })
        .cloned()
        .collect()
}

/// 把短 token 或旧完整键（`workId|S1E17|vunknown`）归一到同一引用。
pub fn resolve_follow_episode_ref(work_id: &str, raw_id: &str) -> (String, String, String, bool) {
    let value = raw_id.trim();
    let prefix = format!("{work_id}|");
    if let Some(rest) = value.strip_prefix(&prefix) {
        let (token, version) = match rest.rfind("|v") {
            Some(i) => (rest[..i].trim(), rest[i + 2..].trim()),
            None => (rest.trim(), "unknown"),
        };
        return (
            work_id.to_string(),
            token.to_string(),
            if version.is_empty() { "unknown".into() } else { version.to_string() },
            true,
        );
    }
    (work_id.to_string(), value.to_string(), "unknown".into(), false)
}

/// 原子批量应用 watched(true) / unwatched(false) / unknown(null) 变更。
/// 返回写回文档字符串；无有效变更时返回 `Ok(None)` 表示不写盘。
pub fn apply_watch_changes(
    watch_doc: Option<&str>,
    work_id: &str,
    changes: &Map<String, Value>,
    now_ms: i64,
) -> Result<Option<String>, String> {
    if changes.is_empty() {
        return Ok(None);
    }
    let (mut entries, mut deleted) = parse_watch_doc(watch_doc).unwrap_or_default();
    let mut changed = false;
    for (raw_key, value) in changes {
        let (_, token, version, _) = resolve_follow_episode_ref(work_id, raw_key);
        if token.is_empty() || !is_trusted_episode_token(&token) {
            continue;
        }
        let parsed = parse_follow_episode_token(&token);
        if !parsed["trusted"].as_bool().unwrap_or(false) {
            continue;
        }
        let state_key = format!("{work_id}|{token}|v{version}");
        let previous_stamp = entries
            .get(&state_key)
            .and_then(|r| r.get("updatedAtMs").and_then(Value::as_i64))
            .unwrap_or(0);
        let stamp = now_ms.max(previous_stamp + 1);
        let duration = entries
            .get(&state_key)
            .and_then(|r| r.get("durationMs").and_then(Value::as_i64))
            .unwrap_or(0);
        let (status, position_ms, manual_unwatched_at_ms) = match value {
            Value::Bool(true) => ("watched", duration, 0),
            Value::Bool(false) => ("unwatched", 0, stamp),
            _ => ("unknown", 0, 0),
        };
        let mut rec = json!({
            "key": state_key,
            "status": status,
            "positionMs": position_ms,
            "durationMs": duration,
            "updatedAtMs": stamp,
            "evidence": "manual",
        });
        if manual_unwatched_at_ms > 0 {
            rec["manualUnwatchedAtMs"] = json!(manual_unwatched_at_ms);
        }
        entries.insert(state_key.clone(), rec);
        deleted.remove(&state_key);
        changed = true;
    }
    if !changed {
        return Ok(None);
    }
    let mut sorted: Vec<(String, Value)> = entries.into_iter().collect();
    sorted.sort_by(|a, b| {
        let ta = a.1.get("updatedAtMs").and_then(Value::as_i64).unwrap_or(0);
        let tb = b.1.get("updatedAtMs").and_then(Value::as_i64).unwrap_or(0);
        tb.cmp(&ta).then_with(|| a.0.cmp(&b.0))
    });
    let mut trimmed = Map::new();
    for (key, rec) in sorted.into_iter().take(400) {
        trimmed.insert(key, rec);
    }
    let mut out = json!({ "version": 2, "entries": Value::Object(trimmed) });
    if !deleted.is_empty() {
        out["deleted"] = Value::Object(deleted);
    }
    serde_json::to_string(&out).map(Some).map_err(|e| e.to_string())
}

fn parse_watch_doc(raw: Option<&str>) -> Option<(Map<String, Value>, Map<String, Value>)> {
    let text = raw.unwrap_or("").trim();
    if text.is_empty() {
        return Some((Map::new(), Map::new()));
    }
    let doc: Value = serde_json::from_str(text).ok()?;
    let obj = doc.as_object()?;
    let mut entries = Map::new();
    if let Some(raw_entries) = obj.get("entries").and_then(Value::as_object) {
        for (key, value) in raw_entries {
            if let Some(rec) = value.as_object() {
                let mut rec = rec.clone();
                if !rec.contains_key("key") {
                    rec.insert("key".into(), json!(key));
                }
                if rec.get("key").and_then(Value::as_str).unwrap_or("").is_empty() {
                    rec.insert("key".into(), json!(key));
                }
                let effective_key = rec
                    .get("key")
                    .and_then(Value::as_str)
                    .unwrap_or(key)
                    .to_string();
                entries.insert(effective_key, Value::Object(rec));
            }
        }
    }
    let mut deleted = Map::new();
    if let Some(raw_deleted) = obj.get("deleted").and_then(Value::as_object) {
        for (k, v) in raw_deleted {
            if let Some(ts) = v.as_i64() {
                if ts >= 0 {
                    deleted.insert(k.clone(), json!(ts));
                }
            }
        }
    }
    Some((entries, deleted))
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "parseScope" => {
            let (viewer, profile) = parse_follow_scope(q.get("scope").and_then(Value::as_str).unwrap_or(""));
            json!({ "viewerId": viewer, "profileId": profile, "scope": format!("{viewer}|{profile}") })
        }
        "scopeString" => json!(follow_scope_string(
            q.get("viewerId").and_then(Value::as_str).unwrap_or(""),
            q.get("profileId").and_then(Value::as_str),
        )),
        "loadBook" => match load_book(
            q.get("rawDoc").and_then(Value::as_str),
            q.get("profileId").and_then(Value::as_str).unwrap_or(""),
        ) {
            Some(v) => json!({ "ok": true, "book": v }),
            None => json!({ "ok": false, "book": Value::Null }),
        },
        "saveBook" => {
            let book = q.get("book").unwrap_or(&Value::Null);
            match save_book(
                q.get("rawDoc").and_then(Value::as_str),
                q.get("profileId").and_then(Value::as_str).unwrap_or(""),
                book,
            ) {
                Ok(encoded) => json!({ "ok": true, "rawDoc": encoded }),
                Err(e) => json!({ "ok": false, "error": e }),
            }
        }
        "watchMarksFor" => json!(watch_marks_for(
            q.get("rawDoc").and_then(Value::as_str),
            q.get("workId").and_then(Value::as_str).unwrap_or(""),
        )),
        "applyWatchChanges" => {
            let empty = Map::new();
            let changes = q.get("changes").and_then(Value::as_object).unwrap_or(&empty);
            match apply_watch_changes(
                q.get("rawDoc").and_then(Value::as_str),
                q.get("workId").and_then(Value::as_str).unwrap_or(""),
                changes,
                q.get("nowMs").and_then(Value::as_i64).unwrap_or(0),
            ) {
                Ok(Some(encoded)) => json!({ "ok": true, "changed": true, "rawDoc": encoded }),
                Ok(None) => json!({ "ok": true, "changed": false, "rawDoc": Value::Null }),
                Err(e) => json!({ "ok": false, "error": e }),
            }
        }
        _ => json!({ "error": "unknown follow_host_store action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_parse_and_roundtrip() {
        assert_eq!(parse_follow_scope("v1|p2"), ("v1".into(), "p2".into()));
        assert_eq!(parse_follow_scope("v1"), ("v1".into(), "".into()));
        assert_eq!(follow_scope_string("v1", Some("p2")), "v1|p2");
    }

    #[test]
    fn save_book_keeps_other_profiles() {
        let initial = r#"{"p1":"{\"groups\":[\"A\"]}"}"#;
        let out = save_book(Some(initial), "p2", &json!({"groups": ["B"]})).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["p1"], "{\"groups\":[\"A\"]}");
        assert_eq!(load_book(Some(&out), "p2").unwrap()["groups"][0], "B");
        assert!(save_book(Some("corrupt"), "p2", &json!({})).is_err());
    }

    #[test]
    fn apply_watch_changes_trusted_only_and_monotonic() {
        let mut changes = Map::new();
        changes.insert("S1E2".into(), json!(true));
        changes.insert("IDX3".into(), json!(false));
        let out = apply_watch_changes(None, "site|1", &changes, 1000).unwrap().unwrap();
        let doc: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(doc["entries"].as_object().unwrap().len(), 1);
        let rec = &doc["entries"]["site|1|S1E2|vunknown"];
        assert_eq!(rec["status"], "watched");
        assert_eq!(rec["evidence"], "manual");
        assert_eq!(rec["updatedAtMs"], 1000);

        let mut changes2 = Map::new();
        changes2.insert("site|1|S1E2|vunknown".into(), json!(false));
        let out2 = apply_watch_changes(Some(&out), "site|1", &changes2, 500).unwrap().unwrap();
        let doc2: Value = serde_json::from_str(&out2).unwrap();
        assert_eq!(doc2["entries"]["site|1|S1E2|vunknown"]["status"], "unwatched");
        assert_eq!(doc2["entries"]["site|1|S1E2|vunknown"]["updatedAtMs"], 1001);
        assert_eq!(doc2["entries"]["site|1|S1E2|vunknown"]["manualUnwatchedAtMs"], 1001);
    }

    #[test]
    fn watch_marks_for_work_prefix() {
        let doc = r#"{"version":2,"entries":{"site|1|S1E2|vunknown":{"key":"site|1|S1E2|vunknown","status":"watched"},"site|2|S1E1|vunknown":{"key":"site|2|S1E1|vunknown","status":"unknown"}}}"#;
        assert_eq!(watch_marks_for(Some(doc), "site|1").len(), 1);
    }
}
