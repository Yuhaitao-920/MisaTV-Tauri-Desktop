//! 对齐上游 `services/follow_center/follow_book.dart`：严格追剧账本校验与分组操作。
//! 损坏数据抛错而不是静默回退空账本，防止覆盖用户数据。
use serde_json::{json, Value};

pub fn normalize_group_name(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn group_name_key(raw: &str) -> String {
    normalize_group_name(raw).to_lowercase()
}

pub fn parse_status(value: &str) -> Option<&'static str> {
    match value {
        "watching" => Some("watching"),
        "want" => Some("want"),
        "completed" => Some("completed"),
        "dropped" => Some("dropped"),
        _ => None,
    }
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn obj(v: &Value, key: &str) -> Value {
    v.get(key).filter(|x| x.is_object()).cloned().unwrap_or_else(|| json!({}))
}

fn int_map(v: &Value, key: &str) -> Result<std::collections::BTreeMap<String, i64>, String> {
    let mut out = std::collections::BTreeMap::new();
    if let Some(raw) = v.get(key) {
        let map = raw.as_object().ok_or_else(|| format!("{key} 必须是对象"))?;
        for (k, val) in map {
            out.insert(k.clone(), val.as_i64().ok_or_else(|| format!("{key}.{k} 必须是整数"))?);
        }
    }
    Ok(out)
}

/// 严格校验追剧账本 JSON；返回规范化后的账本或明确错误。
pub fn validate_book(root: &Value) -> Result<Value, String> {
    let root = root.as_object().ok_or("追剧账本根节点必须是对象")?;
    let root_val = Value::Object(root.clone());
    if let Some(version) = root.get("version") {
        let v = version.as_i64().ok_or("version 必须是整数")?;
        if v != 1 {
            return Err(format!("不支持的数据版本: {v}"));
        }
    }
    let prefs = obj(&root_val, "prefs");
    if !prefs.is_null() && !prefs.get("autoMarkWatched").map(|v| v.is_boolean()).unwrap_or(true) {
        return Err("prefs.autoMarkWatched 必须是布尔值".into());
    }
    if !prefs.get("autoArchiveEnded").map(|v| v.is_boolean()).unwrap_or(true) {
        return Err("prefs.autoArchiveEnded 必须是布尔值".into());
    }

    let groups_raw = obj(&root_val, "groups");
    let mut groups = std::collections::BTreeMap::<String, Value>::new();
    let mut seen_names = std::collections::BTreeMap::<String, String>::new();
    for (id, g) in groups_raw.as_object().unwrap_or(&serde_json::Map::new()) {
        let name = s(g, "name").trim().to_string();
        if name.is_empty() {
            return Err(format!("分组 {id} 名称不能为空"));
        }
        if i(g, "createdAt") <= 0 || i(g, "updatedAt") <= 0 {
            return Err(format!("分组 {id} 时间戳非法"));
        }
        let key = group_name_key(&name);
        if let Some(existing) = seen_names.get(&key) {
            return Err(format!("分组名称重复: {name}（与 {existing} 冲突）"));
        }
        seen_names.insert(key, id.clone());
        groups.insert(id.clone(), json!({ "id": id, "name": name, "createdAt": i(g, "createdAt"), "updatedAt": i(g, "updatedAt") }));
    }

    let deleted_groups = int_map(&root_val, "deletedGroups")?;
    let deleted_works = int_map(&root_val, "deletedWorks")?;
    for (id, deleted_at) in &deleted_groups {
        if let Some(g) = groups.get(id) {
            if i(g, "updatedAt") <= *deleted_at {
                return Err(format!("分组 {id} 同时存在于分组表与删除记录"));
            }
        }
    }

    let works_raw = obj(&root_val, "works");
    let mut works = std::collections::BTreeMap::<String, Value>::new();
    for (id, w) in works_raw.as_object().unwrap_or(&serde_json::Map::new()) {
        let status = s(w, "status");
        if parse_status(status).is_none() {
            return Err(format!("作品 {id} 状态非法: {status}"));
        }
        let group_id = s(w, "groupId");
        if !group_id.is_empty() && !groups.contains_key(group_id) {
            return Err(format!("作品 {id} 指向不存在的分组 {group_id}"));
        }
        if let Some(deleted_at) = deleted_works.get(id) {
            if i(w, "updatedAt") <= *deleted_at {
                return Err(format!("作品 {id} 同时存在有效记录与删除墓碑"));
            }
        }
        works.insert(id.clone(), w.clone());
    }

    let events_raw = root_val.get("events").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut events = Vec::new();
    for e in events_raw {
        let work_id = s(&e, "workId");
        let episode_id = s(&e, "episodeId");
        if work_id.is_empty() || episode_id.is_empty() {
            return Err("更新事件缺少作品或剧集身份".into());
        }
        events.push(json!({
            "key": format!("{work_id}\u{0}{episode_id}"),
            "workId": work_id,
            "episodeId": episode_id,
            "detectedAt": i(&e, "detectedAt"),
            "scheduledAt": e.get("scheduledAt").and_then(Value::as_i64),
            "estimated": e.get("estimated").and_then(Value::as_bool).unwrap_or(false),
        }));
    }

    Ok(json!({
        "version": 1,
        "prefs": {
            "autoMarkWatched": prefs.get("autoMarkWatched").and_then(Value::as_bool).unwrap_or(true),
            "autoArchiveEnded": prefs.get("autoArchiveEnded").and_then(Value::as_bool).unwrap_or(false),
            "updatedAt": i(&prefs, "updatedAt"),
        },
        "groups": groups,
        "works": works,
        "deletedGroups": deleted_groups,
        "deletedWorks": deleted_works,
        "baselines": obj(&root_val, "baselines"),
        "events": events,
    }))
}

pub fn empty_book() -> Value {
    json!({
        "version": 1,
        "prefs": { "autoMarkWatched": true, "autoArchiveEnded": false, "updatedAt": 0 },
        "groups": {}, "works": {}, "deletedGroups": {}, "deletedWorks": {},
        "baselines": {}, "events": [],
    })
}

pub fn create_group(book: &Value, id: &str, name: &str, now: i64) -> Result<Value, String> {
    let mut out = book.clone();
    let normalized = normalize_group_name(name);
    if id.is_empty() || normalized.is_empty() {
        return Err("分组 ID 与名称不能为空".into());
    }
    if normalized.chars().count() > 24 {
        return Err("分组名称不能超过 24 字".into());
    }
    {
        let groups = out["groups"].as_object().ok_or("分组表损坏")?;
        if groups.contains_key(id) {
            return Err("分组 ID 已存在".into());
        }
        let key = group_name_key(&normalized);
        if groups.values().any(|g| group_name_key(s(g, "name")) == key) {
            return Err("分组名称重复".into());
        }
    }
    if out["deletedGroups"].get(id).is_some() {
        return Err("分组标识已存在".into());
    }
    out["groups"][id] = json!({ "id": id, "name": normalized, "createdAt": now, "updatedAt": now });
    Ok(out)
}

pub fn rename_group(book: &Value, id: &str, name: &str, now: i64) -> Result<Value, String> {
    let mut out = book.clone();
    let normalized = normalize_group_name(name);
    if normalized.is_empty() || normalized.chars().count() > 24 {
        return Err("分组名称需为 1～24 字".into());
    }
    let key = group_name_key(&normalized);
    let groups = out["groups"].as_object().ok_or("分组表损坏")?;
    let current = groups.get(id).ok_or("分组不存在")?;
    if i(current, "updatedAt") > now {
        return Err("时钟回拨，拒绝写入".into());
    }
    if groups.iter().any(|(k, g)| k != id && group_name_key(s(g, "name")) == key) {
        return Err("分组名称重复".into());
    }
    let g = out["groups"][id].as_object_mut().ok_or("分组损坏")?;
    g.insert("name".into(), json!(normalized));
    g.insert("updatedAt".into(), json!(now));
    Ok(out)
}

pub fn delete_group(book: &Value, id: &str, now: i64) -> Result<Value, String> {
    let mut out = book.clone();
    let groups = out["groups"].as_object_mut().ok_or("分组表损坏")?;
    let g = groups.remove(id).ok_or("分组不存在")?;
    let stamp = i(&g, "updatedAt").max(now);
    out["deletedGroups"][id] = json!(stamp);
    if let Some(works) = out["works"].as_object_mut() {
        for w in works.values_mut() {
            if s(w, "groupId") == id {
                w["groupId"] = json!("");
                w["updatedAt"] = json!(stamp);
            }
        }
    }
    Ok(out)
}

/// 上游 `explicitStatusFor(workId)`：作品显式状态（无记录返回 None）。
pub fn explicit_status_for(book: &Value, work_id: &str) -> Option<String> {
    let work = book.get("works")?.get(work_id)?;
    let status = s(work, "status");
    if status.is_empty() { None } else { Some(status.to_string()) }
}

/// 上游 `groupIdFor(workId)`：作品的自定义分组 id（未分组返回 None）。
pub fn group_id_for(book: &Value, work_id: &str) -> Option<String> {
    let work = book.get("works")?.get(work_id)?;
    let gid = s(work, "groupId");
    if gid.is_empty() { None } else { Some(gid.to_string()) }
}

/// 上游 `hasBaseline(workId)`：作品是否已建立基线。
pub fn has_baseline(book: &Value, work_id: &str) -> bool {
    let Some(baseline) = book.get("baselines").and_then(Value::as_object).and_then(|m| m.get(work_id)) else {
        return false;
    };
    match baseline.get("known") {
        Some(Value::Array(list)) => !list.is_empty(),
        Some(Value::Object(map)) => !map.is_empty(),
        _ => baseline.as_array().map(|a| !a.is_empty()).unwrap_or(false),
    }
}

/// 上游 `updateEventFor(workId, episodeId)`：按作品/剧集查找可信更新事件。
pub fn update_event_for<'a>(book: &'a Value, work_id: &str, episode_id: &str) -> Option<&'a Value> {
    let events = book.get("events")?.as_array()?;
    events.iter().find(|e| s(e, "workId") == work_id && s(e, "episodeId") == episode_id)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let book = q.get("book").cloned().unwrap_or_else(empty_book);
    let now = i(q, "nowMs");
    match action {
        "validate" => match validate_book(&book) {
            Ok(clean) => json!({ "ok": true, "book": clean }),
            Err(e) => json!({ "ok": false, "error": e }),
        },
        "createGroup" => match create_group(&book, s(q, "id"), s(q, "name"), now) {
            Ok(b) => json!({ "ok": true, "book": b }),
            Err(e) => json!({ "ok": false, "error": e }),
        },
        "renameGroup" => match rename_group(&book, s(q, "id"), s(q, "name"), now) {
            Ok(b) => json!({ "ok": true, "book": b }),
            Err(e) => json!({ "ok": false, "error": e }),
        },
        "deleteGroup" => match delete_group(&book, s(q, "id"), now) {
            Ok(b) => json!({ "ok": true, "book": b, "worksKept": true }),
            Err(e) => json!({ "ok": false, "error": e }),
        },
        "normalizeGroupName" => json!({ "name": normalize_group_name(s(q, "name")), "key": group_name_key(s(q, "name")) }),
        "parseStatus" => json!({ "status": parse_status(s(q, "status")) }),
        "explicitStatus" => json!({ "status": explicit_status_for(&book, s(q, "workId")) }),
        "groupId" => json!({ "groupId": group_id_for(&book, s(q, "workId")) }),
        "hasBaseline" => json!({ "value": has_baseline(&book, s(q, "workId")) }),
        "updateEvent" => json!({ "event": update_event_for(&book, s(q, "workId"), s(q, "episodeId")) }),
        _ => json!({ "error": "unknown follow_book action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_book_validates() {
        let b = empty_book();
        assert!(validate_book(&b).is_ok());
    }

    #[test]
    fn group_name_normalization() {
        assert_eq!(normalize_group_name("  我的\t追剧   "), "我的 追剧");
        assert_eq!(group_name_key("  A  B "), "a b");
    }

    #[test]
    fn strict_validation_rejects_corruption() {
        let bad = json!({ "version": "1" });
        assert!(validate_book(&bad).unwrap_err().contains("整数"));
        let bad = json!({ "groups": { "g1": { "name": "A", "createdAt": 1, "updatedAt": 1 }, "g2": { "name": " a ", "createdAt": 1, "updatedAt": 1 } } });
        assert!(validate_book(&bad).unwrap_err().contains("重复"));
        let bad = json!({ "groups": { "g1": { "name": "A", "createdAt": 1, "updatedAt": 1 } }, "deletedGroups": { "g1": 2 } });
        assert!(validate_book(&bad).unwrap_err().contains("同时存在"));
        let bad = json!({ "works": { "w1": { "status": "bogus", "updatedAt": 1 } } });
        assert!(validate_book(&bad).unwrap_err().contains("状态非法"));
    }

    #[test]
    fn group_lifecycle_and_tombstone() {
        let b = create_group(&empty_book(), "g1", "  美剧  ", 100).unwrap();
        assert_eq!(b["groups"]["g1"]["name"], "美剧");
        assert!(create_group(&b, "g2", "美剧", 101).is_err());
        let b = rename_group(&b, "g1", "日剧", 110).unwrap();
        assert_eq!(b["groups"]["g1"]["name"], "日剧");
        let b = delete_group(&b, "g1", 120).unwrap();
        assert_eq!(b["deletedGroups"]["g1"], 120);
        assert!(validate_book(&b).is_ok());
        assert!(create_group(&b, "g1", "日剧", 121).is_err());
        assert!(create_group(&b, "g3", "日剧", 121).is_ok());
    }

    #[test]
    fn status_parse() {
        assert_eq!(parse_status("want"), Some("want"));
        assert_eq!(parse_status("dropped"), Some("dropped"));
        assert_eq!(parse_status("unknown"), None);
    }

    #[test]
    fn explicit_status_group_baseline_and_update_event() {
        let b = json!({
            "works": { "w1": { "status": "watching", "groupId": "g1", "updatedAt": 1 } },
            "baselines": { "w1": { "known": ["S-E1"] } },
            "events": [{ "workId": "w1", "episodeId": "S-E2", "detectedAt": 100 }]
        });
        assert_eq!(explicit_status_for(&b, "w1"), Some("watching".into()));
        assert_eq!(group_id_for(&b, "w1"), Some("g1".into()));
        assert_eq!(group_id_for(&b, "w2"), None);
        assert!(has_baseline(&b, "w1"));
        assert!(!has_baseline(&b, "w2"));
        assert_eq!(update_event_for(&b, "w1", "S-E2").unwrap()["detectedAt"], 100);
        assert!(update_event_for(&b, "w1", "S-E9").is_none());
    }
}
