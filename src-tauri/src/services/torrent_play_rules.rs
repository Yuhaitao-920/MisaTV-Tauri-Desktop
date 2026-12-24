//! 磁力播放门控与会话回收（对齐上游 `lib/services/torrent/torrent_play.dart`）。
//!
//! 纯决策层：`magnet → 起任务 → 选片 → 等首段可读 → 交播放器` 中的超时、stall、
//! piece 覆盖、播放出口与会话回收规则；真实 BT 引擎由外部 aria2/代理提供。

use serde_json::{json, Value};

/// 元数据（磁力握手/文件清单）等待上限。
pub const META_TIMEOUT_MS: i64 = 60_000;
/// 起播门控：等文件头落盘的上限与零进度放弃阈值（冷门种子做种少，stall 留足）。
pub const HEAD_GATE_TIMEOUT_MS: i64 = 90_000;
pub const HEAD_GATE_STALL_MS: i64 = 60_000;
/// 播放中单次区间门控。
pub const STREAM_GATE_TIMEOUT_MS: i64 = 1_200_000;
pub const STREAM_GATE_STALL_MS: i64 = 120_000;
/// 会话回收：空闲多久停 / 最多同时保留几个。
pub const IDLE_STOP_MS: i64 = 600_000;
pub const MAX_SESSIONS: usize = 3;

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// 单次门控轮询决策：返回 `allow` / `wait` / `fail`。
///
/// `status` 取 aria2 的 `active` / `complete` / `error`；`piecesReady` 表示
/// `[start,end]` 覆盖的 piece 已在 bitfield 中置位且磁盘文件有足够字节。
pub fn gate_decision(q: &Value) -> Value {
    let status = s(q, "status");
    let phase = s(q, "phase"); // head | stream
    let (timeout, stall) = if phase == "head" {
        (HEAD_GATE_TIMEOUT_MS, HEAD_GATE_STALL_MS)
    } else {
        (STREAM_GATE_TIMEOUT_MS, STREAM_GATE_STALL_MS)
    };
    let timeout = if i(q, "timeoutMs") > 0 { i(q, "timeoutMs") } else { timeout };
    let stall = if i(q, "stallMs") > 0 { i(q, "stallMs") } else { stall };
    let elapsed = i(q, "elapsedMs").max(0);
    let since_progress = i(q, "sinceProgressMs").max(0);

    if s(q, "cancelled") == "1" || status == "error" {
        return json!({ "decision": "fail", "reason": if status == "error" { "btTaskError" } else { "cancelled" } });
    }
    if status == "complete" || (i(q, "piecesReady") == 1 && i(q, "fileHasBytes") == 1) {
        return json!({ "decision": "allow", "reason": "covered" });
    }
    if elapsed > timeout {
        return json!({ "decision": "fail", "reason": "timeout", "timeoutMs": timeout });
    }
    if since_progress > stall {
        return json!({ "decision": "fail", "reason": "stall", "stallMs": stall });
    }
    json!({ "decision": "wait", "pollMs": 400, "timeoutMs": timeout, "stallMs": stall })
}

/// 播放出口分流：inline（mp4/webm 等直接给本机中继）/ external（mkv/hevc 等外部播放器）/ unsupported。
pub fn play_kind(q: &Value) -> Value {
    let ext = s(q, "extension").trim().to_ascii_lowercase();
    let engine = i(q, "engineReady") == 1;
    let external = s(q, "externalPlayer").trim();
    if !engine {
        return json!({ "kind": "unsupported", "reason": "BT 引擎不可用" });
    }
    if matches!(ext.as_str(), "mp4" | "m4v" | "webm" | "mov") {
        return json!({ "kind": "inline", "provider": s(q, "provider") });
    }
    if matches!(ext.as_str(), "mkv" | "avi" | "ts" | "flv" | "wmv" | "rmvb") && !external.is_empty() {
        return json!({ "kind": "external", "player": external, "provider": s(q, "provider") });
    }
    json!({ "kind": "unsupported", "reason": "当前格式无可用播放出口" })
}

/// 会话回收：超过空闲上限或超过 MAX_SESSIONS 时按最近访问 LRU 回收。
pub fn reclaim_sessions(q: &Value) -> Value {
    let now = i(q, "nowMs");
    let limit = i(q, "maxSessions");
    let limit = if limit > 0 { limit as usize } else { MAX_SESSIONS };
    let idle = if i(q, "idleStopMs") > 0 { i(q, "idleStopMs") } else { IDLE_STOP_MS };
    let mut items: Vec<(String, i64)> = q
        .get("sessions")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|v| (s(v, "infoHash").to_string(), i(v, "lastAccessMs")))
                .collect()
        })
        .unwrap_or_default();
    let mut removed: Vec<String> = Vec::new();
    items.retain(|(hash, at)| {
        if now - *at > idle {
            removed.push(hash.clone());
            false
        } else {
            true
        }
    });
    if items.len() > limit {
        items.sort_by_key(|(_, at)| *at);
        let drop_count = items.len() - limit;
        for (hash, _) in items.drain(..drop_count) {
            removed.push(hash);
        }
    }
    let keep: Vec<&str> = items.iter().map(|(h, _)| h.as_str()).collect();
    json!({ "removed": removed, "kept": keep })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "gateDecision",
    };
    match action {
        "playKind" => play_kind(q),
        "reclaimSessions" => reclaim_sessions(q),
        _ => gate_decision(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_gate_timeout_and_stall() {
        let q = json!({ "phase": "head", "status": "active", "elapsedMs": 91_000, "sinceProgressMs": 1000 });
        assert_eq!(gate_decision(&q)["decision"], "fail");
        assert_eq!(gate_decision(&q)["reason"], "timeout");
        let q = json!({ "phase": "head", "status": "active", "elapsedMs": 10_000, "sinceProgressMs": 61_000 });
        assert_eq!(gate_decision(&q)["reason"], "stall");
        let q = json!({ "phase": "head", "status": "active", "elapsedMs": 10_000, "sinceProgressMs": 1000, "piecesReady": 1, "fileHasBytes": 1 });
        assert_eq!(gate_decision(&q)["decision"], "allow");
    }

    #[test]
    fn play_kind_and_reclaim() {
        assert_eq!(play_kind(&json!({ "extension": "MP4", "engineReady": 1, "provider": "BT" }))["kind"], "inline");
        assert_eq!(play_kind(&json!({ "extension": "mkv", "engineReady": 1, "externalPlayer": "mpv" }))["kind"], "external");
        assert_eq!(play_kind(&json!({ "extension": "mkv", "engineReady": 1 }))["kind"], "unsupported");
        let q = json!({ "nowMs": 1_000_000, "sessions": [
            { "infoHash": "a", "lastAccessMs": 100_000 },
            { "infoHash": "b", "lastAccessMs": 900_000 },
            { "infoHash": "c", "lastAccessMs": 950_000 },
            { "infoHash": "d", "lastAccessMs": 990_000 }
        ]});
        let r = reclaim_sessions(&q);
        // a 空闲超时后剩 3 个，正好等于上限，无需再按 LRU 回收。
        assert_eq!(r["removed"], json!(["a"]));
        assert_eq!(r["kept"], json!(["b", "c", "d"]));
        let fresh = json!({ "nowMs": 1_000_000, "sessions": [
            { "infoHash": "a", "lastAccessMs": 900_000 },
            { "infoHash": "b", "lastAccessMs": 950_000 },
            { "infoHash": "c", "lastAccessMs": 980_000 },
            { "infoHash": "d", "lastAccessMs": 990_000 }
        ]});
        let r = reclaim_sessions(&fresh);
        assert_eq!(r["removed"], json!(["a"]));
        assert_eq!(r["kept"], json!(["b", "c", "d"]));
    }
}
