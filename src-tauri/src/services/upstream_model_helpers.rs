//! 上游 `models/**` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `MediaItem.rawImageTag`、`LiveBean.coreOf`、`SourceHealth.withElapsed`、
//! `SyncSettings.ensureDeviceId`、`FavoriteItem.withUpdateCheck`、
//! `SourceRef.toControlledLocalJson` / `tryFromControlledLocalJson`、
//! `TitleAssociation.toAuditJson`、`VodDetail.episodeList` 与
//! `XunleiAccount.fromJsonString`。
//! 关键约束：受控本地序列化仅白名单字段、反序列化严格校验 profileId/
//! legacyRawKey 类型、审计记录不含地址且标记 localOnly、空剧集组回退首个分组、
//! 损坏 JSON 按默认对象处理不影响启动。

use serde_json::{json, Value};

pub const SOURCE_TYPES: &[&str] = &["unknown", "vod", "live", "local", "drive", "mediaServer"];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

/// 对齐 `MediaItem.rawImageTag`：优先 ImageTags.Primary，回退 PrimaryImageTag。
pub fn raw_image_tag(json: &Value) -> String {
    if let Some(tags) = json.get("ImageTags").and_then(Value::as_object) {
        if let Some(primary) = tags.get("Primary") {
            return primary.as_str().unwrap_or("").to_string();
        }
    }
    s(json, "PrimaryImageTag").to_string()
}

/// 对齐 `LiveBean.coreOf`：兼容内嵌对象与 JSON 字符串，其他内容静默忽略。
pub fn core_of(raw: &Value) -> Value {
    match raw {
        Value::Object(_) => raw.clone(),
        Value::String(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Value::Null;
            }
            serde_json::from_str::<Value>(trimmed)
                .ok()
                .filter(|v| v.is_object())
                .unwrap_or(Value::Null)
        }
        _ => Value::Null,
    }
}

/// 对齐 `SourceHealth.withElapsed`：只替换耗时，其它诊断字段原样保留。
pub fn with_elapsed(health: &Value, ms: i64) -> Value {
    let mut next = health.clone();
    next["elapsedMs"] = json!(ms);
    next
}

/// 对齐 `SyncSettings.ensureDeviceId`：空设备号时生成 `dev-<base36时间>-<base36随机>`。
pub fn ensure_device_id(settings: &Value, now_ms: i64, rand_u32: u32) -> Value {
    if !s(settings, "deviceId").trim().is_empty() {
        return settings.clone();
    }
    let mut next = settings.clone();
    next["deviceId"] = json!(format!(
        "dev-{}-{}",
        base36(now_ms),
        base36(rand_u32 as i64)
    ));
    next
}

fn base36(mut n: i64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    while n > 0 {
        out.push(digits[(n % 36) as usize]);
        n /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// 对齐 `FavoriteItem.withUpdateCheck`：保留原字段，仅更新签名与更新提示。
pub fn with_update_check(item: &Value, signature: &str, has_update: bool, note: &str) -> Value {
    let mut next = item.clone();
    next["updateSignature"] = json!(signature);
    next["hasUpdate"] = json!(has_update);
    next["updateNote"] = json!(note);
    next
}

/// 对齐 `SourceRef.toControlledLocalJson`：只写受控白名单字段。
pub fn to_controlled_local_json(source: &Value) -> Value {
    let mut out = serde_json::Map::new();
    if let Some(p) = source.get("profileId").and_then(Value::as_str) {
        out.insert("profileId".into(), json!(p));
    }
    out.insert("siteKey".into(), json!(s(source, "siteKey")));
    out.insert("vodId".into(), json!(s(source, "vodId")));
    out.insert("sourceType".into(), json!(s(source, "sourceType")));
    if let Some(legacy) = source.get("legacyRawKey").and_then(Value::as_str) {
        out.insert("legacyRawKey".into(), json!(legacy));
    }
    Value::Object(out)
}

/// 对齐 `SourceRef.tryFromControlledLocalJson`：严格类型校验，未知 sourceType 归 unknown。
pub fn try_from_controlled_local_json(raw: &Value) -> Value {
    let Some(map) = raw.as_object() else {
        return Value::Null;
    };
    let Some(site) = map.get("siteKey").and_then(Value::as_str) else {
        return Value::Null;
    };
    let Some(vod) = map.get("vodId").and_then(Value::as_str) else {
        return Value::Null;
    };
    if let Some(p) = map.get("profileId") {
        if !p.is_string() {
            return Value::Null;
        }
    }
    if let Some(l) = map.get("legacyRawKey") {
        if !l.is_string() {
            return Value::Null;
        }
    }
    let source_type = map
        .get("sourceType")
        .and_then(Value::as_str)
        .filter(|t| SOURCE_TYPES.contains(t))
        .unwrap_or("unknown");
    let mut out = json!({
        "profileId": map.get("profileId").cloned().unwrap_or(Value::Null),
        "siteKey": site,
        "vodId": vod,
        "sourceType": source_type,
        "legacyRawKey": map.get("legacyRawKey").cloned().unwrap_or(Value::Null),
    });
    out
}

/// 对齐 `TitleAssociation.toAuditJson`：审计事件绝不包含地址或凭据。
pub fn to_audit_json(assoc: &Value) -> Value {
    json!({
        "viewerId": s(assoc, "viewerId"),
        "decision": s(assoc, "decision"),
        "evidence": s(assoc, "evidence"),
        "canonicalTitleId": s(assoc, "canonicalTitleId"),
        "sourceRef": s(assoc, "sourceRef"),
        "episodeKey": s(assoc, "episodeKey"),
        "targetRef": s(assoc, "targetRef"),
        "atMs": i(assoc, "updatedAtMs"),
        "localOnly": true,
        "containsAddress": false,
    })
}

/// 对齐 `VodDetail.episodeList`： flag 精确命中优先，否则回退首个分组，空则空列表。
pub fn episode_list<'a>(episodes: &'a Value, flag: &str, group_order: &[String]) -> &'a [Value] {
    if let Some(by_flag) = episodes.get(flag).and_then(Value::as_array) {
        return by_flag.as_slice();
    }
    for key in group_order {
        if let Some(list) = episodes.get(key).and_then(Value::as_array) {
            return list.as_slice();
        }
    }
    episodes
        .as_object()
        .and_then(|m| m.values().find_map(Value::as_array))
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

/// 对齐 `XunleiAccount.fromJsonString`：空串或坏 JSON 均返回默认对象。
pub fn from_json_string(raw: &str, defaults: &Value) -> Value {
    if raw.trim().is_empty() {
        return defaults.clone();
    }
    match serde_json::from_str::<Value>(raw) {
        Ok(v) if v.is_object() => v,
        _ => defaults.clone(),
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "rawImageTag" => json!(raw_image_tag(q.get("item").unwrap_or(q))),
        "coreOf" => core_of(q.get("raw").unwrap_or(&Value::Null)),
        "withElapsed" => with_elapsed(q.get("health").unwrap_or(&json!({})), i(q, "ms")),
        "ensureDeviceId" => ensure_device_id(
            q.get("settings").unwrap_or(&json!({})),
            i(q, "nowMs"),
            i(q, "randU32") as u32,
        ),
        "withUpdateCheck" => with_update_check(
            q.get("item").unwrap_or(&json!({})),
            s(q, "signature"),
            q.get("hasUpdate").and_then(Value::as_bool).unwrap_or(false),
            s(q, "updateNote"),
        ),
        "toControlledLocalJson" => to_controlled_local_json(q.get("source").unwrap_or(q)),
        "tryFromControlledLocalJson" => try_from_controlled_local_json(q.get("raw").unwrap_or(q)),
        "toAuditJson" => to_audit_json(q.get("association").unwrap_or(q)),
        "episodeList" => json!(episode_list(
            q.get("episodes").unwrap_or(&Value::Null),
            s(q, "flag"),
            &q["groupOrder"]
                .as_array()
                .map(|a| a
                    .iter()
                    .map(|x| x.as_str().unwrap_or("").to_string())
                    .collect::<Vec<_>>())
                .unwrap_or_default(),
        )),
        "fromJsonString" => from_json_string(s(q, "raw"), q.get("defaults").unwrap_or(&json!({}))),
        _ => json!({"error": "unknown upstream_model_helpers action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_image_tag_priority() {
        assert_eq!(
            raw_image_tag(&json!({"ImageTags": {"Primary": "abc"}, "PrimaryImageTag": "def"})),
            "abc"
        );
        assert_eq!(raw_image_tag(&json!({"PrimaryImageTag": "def"})), "def");
        assert_eq!(raw_image_tag(&json!({})), "");
    }

    #[test]
    fn core_of_accepts_object_and_json_string_only() {
        assert_eq!(core_of(&json!({"id": "c1"})), json!({"id": "c1"}));
        assert_eq!(core_of(&json!("{\"id\":\"c2\"}")), json!({"id": "c2"}));
        assert!(core_of(&json!("plain")).is_null());
        assert!(core_of(&json!(123)).is_null());
    }

    #[test]
    fn controlled_local_json_roundtrip_and_type_guard() {
        let src = json!({
            "profileId": "p1", "siteKey": "s1", "vodId": "v1",
            "sourceType": "vod", "legacyRawKey": "old", "secret": "leak"
        });
        let j = to_controlled_local_json(&src);
        assert!(j.get("secret").is_none());
        assert_eq!(try_from_controlled_local_json(&j)["vodId"], "v1");
        let mut bad = j.clone();
        bad["profileId"] = json!(7);
        assert!(try_from_controlled_local_json(&bad).is_null());
        let mut unknown = j;
        unknown["sourceType"] = json!("candidate");
        assert_eq!(
            try_from_controlled_local_json(&unknown)["sourceType"],
            "unknown"
        );
    }

    #[test]
    fn audit_json_never_contains_address() {
        let out = to_audit_json(&json!({"viewerId": "u1", "address": "http://x"}));
        assert_eq!(out["localOnly"], true);
        assert_eq!(out["containsAddress"], false);
        assert!(out.get("address").is_none());
    }

    #[test]
    fn episode_list_falls_back_to_first_group() {
        let eps = json!({"西语": [{"name": "1"}], "正片": [{"name": "2"}, {"name": "3"}]});
        let order = vec!["西语".to_string(), "正片".to_string()];
        assert_eq!(episode_list(&eps, "正片", &order).len(), 2);
        assert_eq!(episode_list(&eps, "missing", &order).len(), 1);
        assert_eq!(episode_list(&json!({}), "any", &order).len(), 0);
    }

    #[test]
    fn from_json_string_and_ensure_device_id() {
        assert_eq!(from_json_string("bad", &json!({"a": 1})), json!({"a": 1}));
        assert_eq!(
            from_json_string("{\"a\":2}", &json!({"a": 1})),
            json!({"a": 2})
        );
        let generated = ensure_device_id(&json!({}), 1_700_000_000_000, 42);
        assert!(s(&generated, "deviceId").starts_with("dev-"));
        assert_eq!(
            ensure_device_id(&json!({"deviceId": "dev-x"}), 1, 2)["deviceId"],
            "dev-x"
        );
    }
}
