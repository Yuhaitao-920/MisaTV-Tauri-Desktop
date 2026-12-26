//! 独立播放器窗口会话载荷（对齐上游 `services/player/player_window_session.dart`）。
//!
//! - 启动参数前缀 `misa-player:` 后跟载荷 JSON 文件路径，非该前缀一律返回 None；
//! - 载荷按 `kind` 分点播/直播，绑定打开时的 viewerId / viewerSessionId / versionId，
//!   子窗口晚启动或主窗口切档后仍按打开时归属记录进度；
//! - 首播地址字幕只透传匿名 http/https、无鉴权头、无权限回调的条目，
//!   带服务端鉴权或本地回调的字幕必须由原入口重新解析。

use serde_json::{json, Value};

pub const STANDALONE_ARG_PREFIX: &str = "misa-player:";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn standalone_payload_path(raw: &str) -> Option<String> {
    let text = raw.trim();
    if !text.starts_with(STANDALONE_ARG_PREFIX) {
        return None;
    }
    let path = text[STANDALONE_ARG_PREFIX.len()..].trim();
    if path.is_empty() { None } else { Some(path.to_string()) }
}

/// 只保留匿名直链字幕；`allowed != null` 表示带权限回调，`headers` 非空表示带鉴权头。
pub fn filter_sidecars(sidecars: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for item in sidecars {
        let url = s(item, "url");
        let lower = url.to_lowercase();
        let has_headers = item
            .get("headers")
            .and_then(Value::as_object)
            .map(|m| !m.is_empty())
            .unwrap_or(false);
        let has_allowed = item.get("allowed").is_some() && !item.get("allowed").unwrap().is_null();
        if has_headers || has_allowed || (!lower.starts_with("http://") && !lower.starts_with("https://")) {
            continue;
        }
        out.push(json!({ "name": s(item, "name"), "url": url }));
    }
    out
}

pub fn decode_payload(raw: &str) -> Option<Value> {
    let parsed: Value = serde_json::from_str(raw).ok()?;
    let kind = s(&parsed, "kind");
    let mut session = parsed.get(kind).cloned()?;
    if kind != "vod" && kind != "live" {
        return None;
    }
    // 上游 `PlayerWindowSession.fromJson`：缺省补 `initialGroup: ''`。
    if let Some(obj) = session.as_object_mut() {
        obj.entry("initialGroup".to_string()).or_insert_with(|| json!(""));
    }
    Some(json!({ "kind": kind, "session": session }))
}

pub fn encode_payload(kind: &str, session: &Value) -> String {
    json!({ "kind": kind, kind: session }).to_string()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "payloadPath" => json!({ "path": standalone_payload_path(s(q, "raw")) }),
        "filterSidecars" => {
            let arr = q.get("sidecars").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "subs": filter_sidecars(&arr) })
        }
        "decode" => json!({ "payload": decode_payload(s(q, "raw")) }),
        "encode" => json!({
            "raw": encode_payload(s(q, "kind"), q.get("session").unwrap_or(&Value::Null))
        }),
        "sessionBinding" => {
            let sess = q.get("session").unwrap_or(&Value::Null);
            json!({
                "viewerId": s(sess, "viewerId"),
                "viewerSessionId": s(sess, "viewerSessionId"),
                "versionId": s(sess, "versionId"),
                "initialGroup": s(sess, "initialGroup"),
                "ephemeral": sess.get("ephemeral").and_then(Value::as_bool).unwrap_or(false),
                "loadFullDetail": sess.get("loadFullDetail").and_then(Value::as_bool).unwrap_or(false),
            })
        }
        _ => json!({ "error": "unknown player_window_session action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn arg_prefix_extracts_path_only() {
        assert_eq!(standalone_payload_path("misa-player: C:/tmp/payload.json"), Some("C:/tmp/payload.json".into()));
        assert_eq!(standalone_payload_path("--normal-flag"), None);
        assert_eq!(standalone_payload_path("misa-player:   "), None);
    }

    #[test]
    fn sidecars_strip_protected_entries() {
        let arr = json!([
            {"name": "a.srt", "url": "https://x.test/a.srt"},
            {"name": "b.srt", "url": "https://x.test/b.srt", "headers": {"Cookie": "a=b"}},
            {"name": "c.srt", "url": "https://x.test/c.srt", "allowed": false},
            {"name": "d.srt", "url": "file:///C:/tmp/d.srt"}
        ]);
        let out = filter_sidecars(arr.as_array().unwrap());
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["name"], "a.srt");
    }

    #[test]
    fn payload_kind_roundtrip() {
        let raw = encode_payload("vod", &json!({"viewerId": "m1", "episodeIndex": 2}));
        let decoded = decode_payload(&raw).unwrap();
        assert_eq!(decoded["kind"], "vod");
        assert_eq!(decoded["session"]["viewerId"], "m1");
        assert_eq!(decoded["session"]["initialGroup"], "");
        assert!(decode_payload(r#"{"kind":"other"}"#).is_none());
        let with_group = decode_payload(&encode_payload("vod", &json!({"initialGroup": "分组A"}))).unwrap();
        assert_eq!(with_group["session"]["initialGroup"], "分组A");
    }
}
