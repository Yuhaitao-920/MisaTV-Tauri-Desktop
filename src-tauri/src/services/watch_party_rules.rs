//! 一起看房间权威状态机（对齐上游 `lib/services/party/watch_party.dart`）。
//!
//! Syncplay 协议本身没有角色之分，本层在上报策略上区分房主与观众：
//!   · 房主上报完整状态（进度 + 播放/暂停），观众跟随；
//!   · 观众的暂停/拖动带 doSeek 上报，房主会跟随；
//!   · 观众的播放/取消播放与日常心跳不带 doSeek，房主忽略。
//! 资源不共享：房间只同步「进度 + 片名」，观众必须自己也有可播的同一部片。

use serde_json::{json, Value};

/// 官方服务器约 13 秒不上报 State 就会移出客户端，空闲时由服务层保活顶上。
pub const HEARTBEAT_MS: i64 = 13_000;
/// 全房间手动同步进度限频。
pub const SYNC_COOLDOWN_MS: i64 = 10_000;
/// 房间聊天 / 系统消息上限。
pub const CHAT_LIMIT: usize = 200;

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// 上报策略：房主完整状态；观众仅暂停/拖动带 doSeek；心跳不带 doSeek。
pub fn publish_decision(q: &Value) -> Value {
    let is_host = b(q, "isHost");
    let paused = b(q, "paused");
    let do_seek = b(q, "doSeek");
    let heartbeat = b(q, "heartbeat");
    let report = if is_host {
        true
    } else {
        !heartbeat && (paused || do_seek)
    };
    let send_do_seek = if is_host { do_seek } else { !heartbeat && (paused || do_seek) };
    json!({
        "report": report,
        "doSeek": send_do_seek,
        "paused": paused,
        "position": f(q, "position"),
        "heartbeatDue": i(q, "sincePublishMs") >= HEARTBEAT_MS,
    })
}

/// 远端状态外推到「现在」；暂停时直接返回状态位置。
pub fn remote_position_now(q: &Value) -> Value {
    let pos = f(q, "position");
    if b(q, "paused") {
        return json!({ "position": pos });
    }
    let elapsed = i(q, "elapsedMs").max(0) as f64 / 1000.0;
    json!({ "position": pos + elapsed })
}

/// 同一条远端状态只消费一次（聊天、成员变动也会触发监听，不设序号会重复应用 doSeek）。
pub fn remote_state_apply(q: &Value) -> Value {
    let seq = i(q, "seq");
    let last = i(q, "lastSeq");
    let fresh = seq > last;
    json!({
        "apply": fresh,
        "lastSeq": if fresh { seq } else { last },
        "reason": if fresh { "newState" } else { "duplicate" },
    })
}

/// 手动同步进度限频（10 秒）。
pub fn sync_gate(q: &Value) -> Value {
    let since = i(q, "sinceSyncMs");
    let allowed = since < 0 || since >= SYNC_COOLDOWN_MS;
    json!({ "allowed": allowed, "position": f(q, "position"), "cooldownMs": SYNC_COOLDOWN_MS })
}

/// 邀请码缓存：邀请码带随机 IV，每生成一次都不同，面板频繁重建时必须按 endpoint|room 缓存。
pub fn invite_code(q: &Value) -> Value {
    let key = format!("{}|{}", s(q, "endPoint"), s(q, "room"));
    let cached_key = s(q, "cachedKey");
    if key == cached_key && !s(q, "cachedCode").is_empty() {
        return json!({ "generate": false, "code": s(q, "cachedCode"), "cacheKey": key });
    }
    json!({ "generate": true, "code": "", "cacheKey": key })
}

pub fn truncate_chats(q: &Value) -> Value {
    let chats = q.get("chats").and_then(Value::as_array).cloned().unwrap_or_default();
    let keep: Vec<Value> = if chats.len() > CHAT_LIMIT {
        chats[chats.len() - CHAT_LIMIT..].to_vec()
    } else {
        chats
    };
    json!({ "chats": keep, "count": keep.len(), "limit": CHAT_LIMIT })
}

/// 上游 `generateRoomName`：`MisaTV-` + 6 位无歧义字母数字（避开 0/O/1/I/L）。
pub fn generate_room_name(seed: u64) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut x = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut code = String::with_capacity(6);
    for _ in 0..6 {
        // xorshift64*
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        let v = x.wrapping_mul(0x2545_f491_4f6c_dd1d);
        code.push(ALPHABET[(v % ALPHABET.len() as u64) as usize] as char);
    }
    format!("MisaTV-{code}")
}

pub fn room_name_now() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    generate_room_name(nanos ^ SEQ.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x517c_c1b7_2722_0a95))
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "publishDecision",
    };
    match action {
        "remotePositionNow" => remote_position_now(q),
        "remoteStateApply" => remote_state_apply(q),
        "syncGate" => sync_gate(q),
        "inviteCode" => invite_code(q),
        "truncateChats" => truncate_chats(q),
        "generateRoomName" => json!({ "room": room_name_now() }),
        _ => publish_decision(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_authority_and_audience_doseek() {
        let host = publish_decision(&json!({ "isHost": true, "paused": false, "doSeek": false, "heartbeat": true, "sincePublishMs": 14_000 }));
        assert_eq!(host["report"], true);
        assert_eq!(host["heartbeatDue"], true);
        let audience_hb = publish_decision(&json!({ "isHost": false, "paused": false, "heartbeat": true }));
        assert_eq!(audience_hb["report"], false);
        assert_eq!(audience_hb["doSeek"], false);
        let audience_pause = publish_decision(&json!({ "isHost": false, "paused": true }));
        assert_eq!(audience_pause["report"], true);
        assert_eq!(audience_pause["doSeek"], true);
        let audience_play = publish_decision(&json!({ "isHost": false, "paused": false }));
        assert_eq!(audience_play["report"], false);
    }

    #[test]
    fn seq_cooldown_invite_and_chat_cap() {
        assert_eq!(remote_state_apply(&json!({ "seq": 3, "lastSeq": 3 }))["apply"], false);
        assert_eq!(remote_state_apply(&json!({ "seq": 4, "lastSeq": 3 }))["apply"], true);
        assert_eq!(sync_gate(&json!({ "sinceSyncMs": 9_000 }))["allowed"], false);
        assert_eq!(sync_gate(&json!({ "sinceSyncMs": 10_001 }))["allowed"], true);
        let inv = invite_code(&json!({ "endPoint": "syncplay.example", "room": "r1", "cachedKey": "syncplay.example|r1", "cachedCode": "MISAPARTY1.x" }));
        assert_eq!(inv["generate"], false);
        assert_eq!(inv["code"], "MISAPARTY1.x");
        let chats: Vec<Value> = (0..205).map(|n| json!({ "id": n })).collect();
        let r = truncate_chats(&json!({ "chats": chats }));
        assert_eq!(r["count"], 200);
        assert_eq!(r["chats"][0]["id"], 5);
        assert_eq!(remote_position_now(&json!({ "position": 10.0, "paused": false, "elapsedMs": 2500 }))["position"], 12.5);
    }

    #[test]
    fn room_name_uses_unambiguous_alphabet() {
        let room = generate_room_name(42);
        assert!(room.starts_with("MisaTV-"));
        assert_eq!(room.len(), 6 + 7);
        assert!(room[7..].chars().all(|c| "ABCDEFGHJKLMNPQRSTUVWXYZ23456789".contains(c)));
        assert_ne!(generate_room_name(42), generate_room_name(43));
    }
}
