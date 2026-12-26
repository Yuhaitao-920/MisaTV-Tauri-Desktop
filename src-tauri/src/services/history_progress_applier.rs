//! 主窗口专用的历史增量应用（对齐上游 `services/viewer/history_progress_applier.dart`）。
//!
//! - 进度事件只带目标/位置/时长；按条目键原地更新，绝不整表覆盖；
//! - 删除/清空墓碑优先：事件版本不晚于墓碑时不复活记录；
//! - 子窗口旧的整表快照按 LWW 合并，绝不覆盖主窗口更新值；
//! - 个人集合旧快照按类型合并：墓碑取最大版本、收藏取较新、搜索历史去重保序。

use serde_json::{json, Value};

const DEFAULT_KEEP_LIMIT: usize = 200;

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn i64_field(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

fn version_of(updated_at_ms: i64, event_id: &str) -> (i64, String) {
    // 与上游 HistorySyncVersion.of 同域：`<updatedAt>|event:<eventId>`。
    (updated_at_ms, format!("{}|event:{}", updated_at_ms, event_id))
}

/// 版本比较：先比时间戳，相同再比事件 ID（与上游 HistorySyncVersion.compare 一致）。
pub fn compare_version(a: &(i64, String), b: &(i64, String)) -> std::cmp::Ordering {
    a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1))
}

fn tombstone_blocks(
    tombstones: &Value,
    history_key: &str,
    version: &(i64, String),
) -> bool {
    if let Some(tomb) = tombstones
        .get("deletedVersions")
        .and_then(Value::as_object)
        .and_then(|m| m.get(history_key))
        .and_then(Value::as_str)
    {
        let tomb_ts = tomb
            .split('|')
            .next()
            .and_then(|x| x.parse::<i64>().ok())
            .unwrap_or(0);
        if compare_version(version, &(tomb_ts, tomb.to_string()))
            != std::cmp::Ordering::Greater
        {
            return true;
        }
    }
    if let Some(clear) = tombstones.get("clearVersion").and_then(Value::as_str) {
        if !clear.is_empty() {
            let clear_ts = clear
                .split('|')
                .next()
                .and_then(|x| x.parse::<i64>().ok())
                .unwrap_or(0);
            if compare_version(version, &(clear_ts, clear.to_string()))
                != std::cmp::Ordering::Greater
            {
                return true;
            }
        }
    }
    false
}

fn sort_and_limit(mut items: Vec<Value>, keep_limit: usize) -> Vec<Value> {
    items.sort_by(|a, b| i64_field(b, "updatedAt").cmp(&i64_field(a, "updatedAt")));
    items.truncate(keep_limit.max(1));
    items
}

fn as_array(v: Option<&Value>) -> Vec<Value> {
    v.and_then(Value::as_array).cloned().unwrap_or_default()
}

/// 把一条进度事件按目标增量写入指定成员的历史。
///
/// 入参：`{ items, tombstones, historyKey, positionMs, durationMs, updatedAtMs,
///          eventId, meta, fullItem, keepLimit }`
/// 返回：`{ items, changed, reason }`；`changed=false` 表示墓碑挡住或键为空。
pub fn apply_progress(input: &Value) -> Value {
    let mut items = as_array(input.get("items"));
    let tombstones = input.get("tombstones").cloned().unwrap_or_else(|| json!({}));
    let full_item = input.get("fullItem").and_then(Value::as_object).cloned();
    let meta = input.get("meta").cloned().unwrap_or_else(|| json!({}));
    let history_key = s(input, "historyKey");
    let history_key = if let Some(full) = &full_item {
        s(&Value::Object(full.clone()), "key")
    } else if history_key.is_empty() {
        s(&meta, "historyKey")
    } else {
        history_key
    };
    if history_key.is_empty() {
        return json!({ "items": items, "changed": false, "reason": "emptyKey" });
    }
    let position_ms = i64_field(input, "positionMs").max(0);
    let duration_ms = i64_field(input, "durationMs").max(0);
    let updated_at_ms = i64_field(input, "updatedAtMs");
    let event_id = s(input, "eventId");
    let keep_limit = input
        .get("keepLimit")
        .and_then(Value::as_u64)
        .unwrap_or(DEFAULT_KEEP_LIMIT as u64) as usize;
    let version = version_of(updated_at_ms, &event_id);

    if tombstone_blocks(&tombstones, &history_key, &version) {
        return json!({ "items": items, "changed": false, "reason": "tombstone" });
    }

    let index = items.iter().position(|e| s(e, "key") == history_key);
    let next = if let Some(full) = full_item {
        Value::Object(full)
    } else if let Some(idx) = index {
        let mut old = items[idx].clone();
        for (field, from) in [
            ("flag", "flag"),
            ("episodeName", "episodeName"),
            ("sourceName", "sourceName"),
            ("detailRequestId", "detailRequestId"),
            ("detailLookupId", "detailLookupId"),
            ("remarks", "remarks"),
        ] {
            let val = s(&meta, from);
            if !val.is_empty() {
                old[field] = json!(val);
            }
        }
        if let Some(ep_idx) = s(&meta, "episodeIndex").parse::<i64>().ok() {
            old["episodeIndex"] = json!(ep_idx);
        }
        old["positionMs"] = json!(position_ms);
        old["durationMs"] = json!(duration_ms);
        old["updatedAt"] = json!(updated_at_ms);
        old
    } else {
        let (source_key, vod_id) = match history_key.split_once('|') {
            Some((a, b)) => (a.to_string(), b.to_string()),
            None => (history_key.clone(), String::new()),
        };
        json!({
            "key": history_key,
            "name": s(&meta, "name"),
            "if name": "",
            "updatedAt": updated_at_ms,
            "sourceKey": source_key,
            "sourceName": s(&meta, "sourceName"),
            "vodId": vod_id,
            "detailRequestId": s(&meta, "detailRequestId"),
            "detailLookupId": s(&meta, "detailLookupId"),
            "remarks": s(&meta, "remarks"),
            "flag": s(&meta, "flag"),
            "episodeName": s(&meta, "episodeName"),
            "episodeIndex": s(&meta, "episodeIndex").parse::<i64>().unwrap_or(0),
            "positionMs": position_ms,
            "durationMs": duration_ms,
        })
    };
    // 移除上面为占位生成的伪字段。
    let mut next = next;
    if let Some(obj) = next.as_object_mut() {
        obj.remove("if name");
    }
    if let Some(idx) = index {
        items[idx] = next;
    } else {
        items.push(next);
    }
    items = sort_and_limit(items, keep_limit);
    json!({ "items": items, "changed": true, "reason": "applied" })
}

/// 按条目键原地更新进度（不整表覆盖、不复活已删除项、可校验期望集令牌）。
pub fn update_progress_in_store(input: &Value) -> Value {
    let items = as_array(input.get("items"));
    let tombstones = input.get("tombstones").cloned().unwrap_or_else(|| json!({}));
    let history_key = s(input, "historyKey");
    let position_ms = i64_field(input, "positionMs").max(0);
    let duration_ms = i64_field(input, "durationMs").max(0);
    let updated_at_ms = i64_field(input, "updatedAtMs");
    let event_id = s(input, "eventId");
    let keep_limit = input
        .get("keepLimit")
        .and_then(Value::as_u64)
        .unwrap_or(DEFAULT_KEEP_LIMIT as u64) as usize;
    let expected_token = input.get("expectedEpisodeToken").and_then(Value::as_str);

    let Some(index) = items.iter().position(|e| s(e, "key") == history_key) else {
        return json!({ "items": items, "changed": false, "reason": "missingKey" });
    };
    if let Some(token) = expected_token {
        let old = &items[index];
        let actual = format!(
            "{}|{}|{}",
            s(old, "flag"),
            s(old, "episodeName"),
            i64_field(old, "episodeIndex")
        );
        if actual != token {
            return json!({ "items": items, "changed": false, "reason": "episodeTokenMismatch" });
        }
    }
    let version = version_of(updated_at_ms, &event_id);
    if tombstone_blocks(&tombstones, &history_key, &version) {
        return json!({ "items": items, "changed": false, "reason": "tombstone" });
    }
    let mut out = items;
    out[index]["positionMs"] = json!(position_ms);
    out[index]["durationMs"] = json!(duration_ms);
    out[index]["updatedAt"] = json!(updated_at_ms);
    let out = sort_and_limit(out, keep_limit);
    json!({ "items": out, "changed": true, "reason": "applied" })
}

/// 子窗口个人历史快照合并：LWW + 墓碑，不做「缺项即删除」。
pub fn merge_history_snapshot(input: &Value) -> Value {
    let current = as_array(input.get("current"));
    let incoming = as_array(input.get("incoming"));
    let tombstones = input.get("tombstones").cloned().unwrap_or_else(|| json!({}));
    let keep_limit = input
        .get("keepLimit")
        .and_then(Value::as_u64)
        .unwrap_or(DEFAULT_KEEP_LIMIT as u64) as usize;
    let mut by_key: std::collections::BTreeMap<String, (i64, String, Value)> = Default::default();
    for item in current {
        let key = s(&item, "key");
        if key.is_empty() {
            continue;
        }
        let ver = (i64_field(&item, "updatedAt"), format!("{}|child:{}:{}", i64_field(&item, "updatedAt"), key, i64_field(&item, "updatedAt")));
        by_key.insert(key.clone(), (ver.0, ver.1, item));
    }
    for item in incoming {
        let key = s(&item, "key");
        if key.is_empty() {
            continue;
        }
        let ver = (i64_field(&item, "updatedAt"), format!("{}|child:{}:{}", i64_field(&item, "updatedAt"), key, i64_field(&item, "updatedAt")));
        let take = match by_key.get(&key) {
            None => true,
            Some((t, e, _)) => compare_version(&ver, &(*t, e.clone())) == std::cmp::Ordering::Greater,
        };
        if take {
            by_key.insert(key.clone(), (ver.0, ver.1, item));
        }
    }
    let merged: Vec<Value> = by_key
        .into_iter()
        .filter(|(k, (t, e, _))| !tombstone_blocks(&tombstones, k, &(*t, e.clone())))
        .map(|(_, (_, _, v))| v)
        .collect();
    json!({ "items": sort_and_limit(merged, keep_limit) })
}

/// 个人集合旧快照合并：墓碑取最大版本，收藏按 key 取较新，搜索历史去重保序。
pub fn merge_personal_snapshot(input: &Value) -> Value {
    let key = s(input, "key");
    let suffix = key.rsplit('.').next().unwrap_or("");
    let current = input.get("current").cloned();
    let incoming = input.get("incoming").cloned();
    match suffix {
        "historyTombstones" => {
            let (Some(c), Some(i)) = (current.as_ref().and_then(Value::as_object), incoming.as_ref().and_then(Value::as_object)) else {
                return json!({ "value": incoming, "merged": true });
            };
            let mut deleted = std::collections::BTreeMap::new();
            if let Some(Value::Object(m)) = c.get("deleted") {
                for (k, v) in m {
                    deleted.insert(k.clone(), v.as_str().unwrap_or("").to_string());
                }
            }
            if let Some(Value::Object(m)) = i.get("deleted") {
                for (k, v) in m {
                    let nv = v.as_str().unwrap_or("").to_string();
                    let old = deleted.get(k).cloned().unwrap_or_default();
                    if nv > old {
                        deleted.insert(k.clone(), nv);
                    }
                }
            }
            let ca = c.get("clear").and_then(Value::as_str).unwrap_or("");
            let ia = i.get("clear").and_then(Value::as_str).unwrap_or("");
            let clear = if ca >= ia { ca } else { ia };
            if deleted.is_empty() && clear.is_empty() {
                return json!({ "value": Value::Null, "merged": true });
            }
            let mut out = serde_json::Map::new();
            out.insert("deleted".into(), Value::Object(deleted.into_iter().map(|(k, v)| (k, json!(v))).collect()));
            if !clear.is_empty() {
                out.insert("clear".into(), json!(clear));
            }
            json!({ "value": Value::Object(out), "merged": true })
        }
        "favorites" => {
            let (Some(c), Some(i)) = (current.as_ref().and_then(Value::as_array), incoming.as_ref().and_then(Value::as_array)) else {
                return json!({ "value": incoming, "merged": true });
            };
            let mut by_key: std::collections::BTreeMap<String, Value> = Default::default();
            for item in c.iter().chain(i.iter()) {
                let k = s(item, "key");
                if k.is_empty() {
                    continue;
                }
                let newer = match by_key.get(&k) {
                    None => true,
                    Some(old) => i64_field(item, "updatedAt") >= i64_field(old, "updatedAt"),
                };
                if newer {
                    by_key.insert(k, item.clone());
                }
            }
            json!({ "value": by_key.into_values().collect::<Vec<_>>(), "merged": true })
        }
        "searchHistory" => {
            let (Some(c), Some(i)) = (current.as_ref().and_then(Value::as_array), incoming.as_ref().and_then(Value::as_array)) else {
                return json!({ "value": incoming, "merged": true });
            };
            let mut out = Vec::new();
            for item in i.iter().chain(c.iter()) {
                if let Some(t) = item.as_str() {
                    if !t.is_empty() && !out.iter().any(|x: &String| x == t) {
                        out.push(t.to_string());
                    }
                }
            }
            json!({ "value": out, "merged": true })
        }
        _ => json!({ "value": incoming, "merged": false }),
    }
}

/// 按成员作用域键解析原始成员 ID（默认键空间归默认成员）。
pub fn viewer_id_from_scoped_key(key: &str) -> Option<String> {
    if key == "kniephos.history"
        || key == "kniephos.historyTombstones"
        || key.starts_with("misatv.viewer.default.")
    {
        return Some("viewer-default".into());
    }
    for prefix in ["kniephos.viewer.", "misatv.viewer."] {
        if let Some(rest) = key.strip_prefix(prefix) {
            let (scope, _) = rest.split_once('.')?;
            if scope.is_empty() {
                return None;
            }
            return Some(if scope == "viewer-default" { "viewer-default".into() } else { scope.into() });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_update_does_not_drop_other_items() {
        let items = json!([
            {"key": "a|1", "name": "A", "updatedAt": 100, "positionMs": 10},
            {"key": "b|2", "name": "B", "updatedAt": 90, "positionMs": 20}
        ]);
        let r = apply_progress(&json!({
            "items": items, "tombstones": {}, "historyKey": "a|1",
            "positionMs": 500, "durationMs": 1000, "updatedAtMs": 200, "eventId": "e1"
        }));
        assert_eq!(r["changed"], true);
        assert_eq!(r["items"].as_array().unwrap().len(), 2);
        assert_eq!(r["items"][0]["positionMs"], 500);
        assert_eq!(r["items"][1]["positionMs"], 20);
    }

    #[test]
    fn tombstone_prevents_resurrection() {
        let r = apply_progress(&json!({
            "items": [],
            "tombstones": {"deletedVersions": {"a|1": "100|event:del"}},
            "historyKey": "a|1", "positionMs": 500, "durationMs": 1000,
            "updatedAtMs": 100, "eventId": "a"
        }));
        assert_eq!(r["changed"], false);
        assert_eq!(r["reason"], "tombstone");
    }

    #[test]
    fn clear_version_blocks_older_events() {
        let r = apply_progress(&json!({
            "items": [], "tombstones": {"clearVersion": "500|event:clear"},
            "historyKey": "x|1", "positionMs": 1, "durationMs": 2,
            "updatedAtMs": 400, "eventId": "old"
        }));
        assert_eq!(r["changed"], false);
    }

    #[test]
    fn expected_episode_token_guard() {
        let items = json!([{"key": "a|1", "flag": "高清", "episodeName": "第1集",
            "episodeIndex": 1, "updatedAt": 10, "positionMs": 0}]);
        let r = update_progress_in_store(&json!({
            "items": items, "tombstones": {}, "historyKey": "a|1",
            "expectedEpisodeToken": "高清|第2集|2", "positionMs": 100,
            "durationMs": 1000, "updatedAtMs": 200, "eventId": "e2"
        }));
        assert_eq!(r["reason"], "episodeTokenMismatch");
        assert_eq!(r["items"][0]["positionMs"], 0);
    }

    #[test]
    fn snapshot_merge_keeps_newer_main_window_item() {
        let r = merge_history_snapshot(&json!({
            "current": [{"key": "a|1", "updatedAt": 300, "positionMs": 900}],
            "incoming": [{"key": "a|1", "updatedAt": 100, "positionMs": 100},
                         {"key": "b|2", "updatedAt": 200, "positionMs": 200}],
            "tombstones": {}
        }));
        assert_eq!(r["items"].as_array().unwrap().len(), 2);
        assert_eq!(r["items"][0]["positionMs"], 900);
    }

    #[test]
    fn personal_favorites_and_search_merge() {
        let fav = merge_personal_snapshot(&json!({
            "key": "misatv.viewer.m1.favorites",
            "current": [{"key": "a", "updatedAt": 100, "name": "old"}],
            "incoming": [{"key": "a", "updatedAt": 200, "name": "new"},
                         {"key": "b", "updatedAt": 50, "name": "b"}]
        }));
        assert_eq!(fav["value"].as_array().unwrap().len(), 2);
        assert_eq!(fav["value"][0]["name"], "new");
        let sh = merge_personal_snapshot(&json!({
            "key": "misatv.viewer.m1.searchHistory",
            "current": ["A", "B"], "incoming": ["B", "C"]
        }));
        assert_eq!(sh["value"], json!(["B", "C", "A"]));
    }

    #[test]
    fn viewer_scope_parsing() {
        assert_eq!(viewer_id_from_scoped_key("misatv.viewer.m7.history").as_deref(), Some("m7"));
        assert_eq!(viewer_id_from_scoped_key("kniephos.history").as_deref(), Some("viewer-default"));
        assert_eq!(viewer_id_from_scoped_key("other.key"), None);
    }
}
