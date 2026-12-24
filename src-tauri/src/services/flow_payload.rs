//! 设备流转载荷规则（对齐上游 `services/lan/flow_payload.dart`）。
//!
//! - 只传已取到播放地址 + 元数据，不传订阅信息、站点凭据或 Cookie 明文；
//! - `headers` 仅保留播放必需的 Referer / UA 一类，且只在局域网内传输；
//! - `replyPort` 是推送方局域网服务端口，对端直接用 `/flow` 请求来源 IP 回传进度，
//!   不把本机地址写进载荷（多网卡时本机地址可能不可达）；
//! - 接收端流转会话为 ephemeral（不写本机历史），进度由 `FlowProgress` 回传。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64))).unwrap_or(0)
}

fn headers_of(v: &Value) -> Value {
    match v.get("headers") {
        Some(Value::Object(map)) => {
            let mut out = serde_json::Map::new();
            for (k, val) in map {
                let text = match val {
                    Value::String(x) => x.clone(),
                    other => other.to_string(),
                };
                out.insert(k.clone(), json!(text));
            }
            Value::Object(out)
        }
        _ => json!({}),
    }
}

pub fn normalize_flow_payload(raw: &Value) -> Value {
    json!({
        "vodName": s(raw, "vodName"),
        "episodeName": s(raw, "episodeName"),
        "episodeIndex": i(raw, "episodeIndex"),
        "url": s(raw, "url"),
        "fromDevice": s(raw, "fromDevice"),
        "flag": s(raw, "flag"),
        "positionMs": i(raw, "positionMs"),
        "headers": headers_of(raw),
        "pic": s(raw, "pic"),
        "sourceName": s(raw, "sourceName"),
        "sourceKey": s(raw, "sourceKey"),
        "vodId": s(raw, "vodId"),
        "sentAtMs": i(raw, "sentAtMs"),
        "replyPort": i(raw, "replyPort"),
    })
}

pub fn flow_flag(payload: &Value) -> String {
    let f = s(payload, "flag").trim();
    if f.is_empty() { "流转".to_string() } else { f.to_string() }
}

/// 从播放器当前状态构造对端可显示的合成详情（只播这一集，但保留选集列表）。
pub fn to_synthetic_detail(payload: &Value, episodes: &[Value]) -> Value {
    let id = if s(payload, "vodId").is_empty() {
        s(payload, "vodName").to_string()
    } else {
        s(payload, "vodId").to_string()
    };
    let flag = flow_flag(payload);
    let mut episodes_map = serde_json::Map::new();
    episodes_map.insert(flag.clone(), json!(episodes));
    json!({
        "id": id,
        "name": s(payload, "vodName"),
        "pic": s(payload, "pic"),
        "flags": [flag],
        "episodes": episodes_map,
        "sourceKey": s(payload, "sourceKey"),
    })
}

pub fn to_play_result(payload: &Value) -> Value {
    json!({
        "url": s(payload, "url"),
        "flag": flow_flag(payload),
        "headers": headers_of(payload),
    })
}

/// 接收方退出播放后的进度回传；推送方历史 key 由 `sourceKey|vodId` 组成。
pub fn normalize_flow_progress(raw: &Value) -> Value {
    json!({
        "vodName": s(raw, "vodName"),
        "episodeName": s(raw, "episodeName"),
        "episodeIndex": i(raw, "episodeIndex"),
        "positionMs": i(raw, "positionMs"),
        "durationMs": i(raw, "durationMs"),
        "sourceKey": s(raw, "sourceKey"),
        "vodId": s(raw, "vodId"),
        "fromDevice": s(raw, "fromDevice"),
        "historyKey": format!("{}|{}", s(raw, "sourceKey"), s(raw, "vodId")),
    })
}

pub fn flow_ack(accepted: bool, message: &str) -> Value {
    json!({ "accepted": accepted, "message": message })
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "normalizePayload" => normalize_flow_payload(q.get("payload").unwrap_or(q)),
        "flowFlag" => json!({ "flag": flow_flag(q.get("payload").unwrap_or(q)) }),
        "toSyntheticDetail" => {
            let episodes = q.get("episodes").and_then(Value::as_array).cloned().unwrap_or_default();
            to_synthetic_detail(q.get("payload").unwrap_or(q), &episodes)
        }
        "toPlayResult" => to_play_result(q.get("payload").unwrap_or(q)),
        "normalizeProgress" => normalize_flow_progress(q.get("progress").unwrap_or(q)),
        "ack" => flow_ack(
            q.get("accepted").and_then(Value::as_bool).unwrap_or(false),
            s(q, "message"),
        ),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_and_synthetic_detail() {
        let p = normalize_flow_payload(&json!({
            "vodName": "繁花", "url": "https://cdn/a.m3u8", "headers": {"Referer": "https://a/"},
            "headersExtra": "ignored", "replyPort": 9978, "positionMs": 12000,
        }));
        assert_eq!(p["headers"].as_object().unwrap().len(), 1);
        assert_eq!(flow_flag(&p), "流转");
        assert_eq!(to_play_result(&p)["flag"], "流转");
        let d = to_synthetic_detail(&p, &[json!({"name": "第1集"})]);
        assert_eq!(d["id"], "繁花");
        assert_eq!(d["episodes"]["流转"][0]["name"], "第1集");
    }

    #[test]
    fn progress_history_key() {
        let prog = normalize_flow_progress(&json!({"sourceKey": "s1", "vodId": "v1", "positionMs": 5000}));
        assert_eq!(prog["historyKey"], "s1|v1");
        assert_eq!(flow_ack(true, "ok")["accepted"], true);
    }
}
