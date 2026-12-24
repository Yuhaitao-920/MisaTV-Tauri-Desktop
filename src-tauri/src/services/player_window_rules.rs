//! 独立播放器窗口载荷与会话边界（对齐 `lib/player_window_io.dart` +
//! `core/platform/player_window.dart`）。
//!
//! 子窗口跑在独立引擎里：重建 AppState 与本机中继（9978 被主窗口占用时换临时端口），
//! 只渲染播放器页；个人数据写入只进入待处理队列，确认以主窗口落盘回执为准。

use serde_json::{json, Value};
use std::collections::BTreeSet;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 载荷校验：必须带有效会话 id 与播放目标，否则显示「播放会话已失效」。
pub fn decode_payload(q: &Value) -> Value {
    let session_id = s(q, "sessionId").trim();
    let target = s(q, "playUrl").trim();
    let valid = !session_id.is_empty() && !target.is_empty();
    json!({
        "valid": valid,
        "title": if valid { s(q, "title") } else { "播放会话已失效" },
        "relayPort": q.get("relayPort").and_then(Value::as_i64).unwrap_or(0),
        "reason": if valid { "" } else { "invalidPayload" },
    })
}

/// 独立窗口的中继端口选择：主窗口已占 9978 时自动换临时端口。
pub fn relay_port_choice(q: &Value) -> Value {
    let preferred = q.get("preferredPort").and_then(Value::as_i64).unwrap_or(9978);
    let occupied: BTreeSet<i64> = q
        .get("occupiedPorts")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_i64).collect())
        .unwrap_or_default();
    if !occupied.contains(&preferred) && preferred > 0 {
        return json!({ "port": preferred, "ephemeral": false });
    }
    let mut candidate = preferred.max(9979);
    while occupied.contains(&candidate) {
        candidate += 1;
    }
    json!({ "port": candidate, "ephemeral": true })
}

/// 个人数据写入确认：子窗口入队 ≠ 落盘；只有主窗口回执才确认并清理队列。
pub fn viewer_sync_decision(q: &Value) -> Value {
    let receipt = b(q, "hasReceipt");
    let notifying = b(q, "notified");
    json!({
        "confirmed": receipt,
        "notifyMain": !receipt && !notifying,
        "signal": "viewer-sync",
        "message": if receipt { "已落盘" } else { "已入队，等待主窗口回执" },
    })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "decodePayload",
    };
    match action {
        "relayPortChoice" => relay_port_choice(q),
        "viewerSyncDecision" => viewer_sync_decision(q),
        _ => decode_payload(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_and_port() {
        assert_eq!(decode_payload(&json!({ "sessionId": "s1", "playUrl": "https://a" }))["valid"], true);
        assert_eq!(decode_payload(&json!({ "sessionId": "s1" }))["title"], "播放会话已失效");
        assert_eq!(relay_port_choice(&json!({ "occupiedPorts": [9978] }))["port"], 9979);
        assert_eq!(relay_port_choice(&json!({ "occupiedPorts": [9978, 9979] }))["port"], 9980);
        assert_eq!(relay_port_choice(&json!({}))["ephemeral"], false);
    }

    #[test]
    fn viewer_sync_waits_for_receipt() {
        let q = json!({ "hasReceipt": false, "notified": false });
        assert_eq!(viewer_sync_decision(&q)["notifyMain"], true);
        assert_eq!(viewer_sync_decision(&q)["confirmed"], false);
        assert_eq!(viewer_sync_decision(&json!({ "hasReceipt": true }))["confirmed"], true);
    }
}
