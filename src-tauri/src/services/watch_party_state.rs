//! 一起看房间权威状态机（对齐上游 `services/party/watch_party.dart`）。
//!
//! 关键约束：
//! - 房主上报完整状态（进度 + 播放/暂停），观众跟随；观众的暂停/拖动带 doSeek，
//!   观众的播放/取消播放与心跳不带 doSeek，房主忽略；
//! - 服务层保活 13 秒阈值（官方服务器约 13 秒不上报 State 会移出房间）；
//! - 手动同步进度 10 秒限频；远端状态递增序号防止重复应用旧 doSeek；
//! - 聊天最多保留 200 条；房间只同步「进度 + 片名」，不共享网盘直链/登录态。

use std::collections::BTreeSet;

use serde_json::{json, Value};

pub const SYNC_COOLDOWN_MS: i64 = 10_000;
pub const HEARTBEAT_TIMEOUT_MS: i64 = 13_000;
pub const CHAT_LIMIT: usize = 200;

#[derive(Clone, Debug, Default)]
pub struct WatchPartyState {
    pub hosting: bool,
    pub joined: bool,
    pub room_code: String,
    pub host_name: String,
    pub members: BTreeSet<String>,
    pub chats: Vec<Value>,
    pub remote: Option<Value>,
    pub remote_at_ms: i64,
    pub remote_state_seq: i64,
    pub current_file_name: String,
    pub sync_position: f64,
    pub sync_seq: i64,
    pub last_sync_at_ms: i64,
    pub last_publish_at_ms: i64,
    pub kicked_reason: String,
    pub room_closed_reason: String,
    pub last_error: String,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

impl WatchPartyState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_host(&self) -> bool {
        self.hosting
    }

    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    pub fn start_host(&mut self, q: &Value, now_ms: i64) -> Value {
        self.hosting = true;
        self.joined = false;
        self.room_code = s(q, "roomCode").to_string();
        self.host_name = s(q, "deviceName").to_string();
        self.members.clear();
        self.members.insert(self.host_name.clone());
        self.kicked_reason.clear();
        self.room_closed_reason.clear();
        self.last_publish_at_ms = now_ms;
        json!({ "hosting": true, "roomCode": self.room_code, "hostName": self.host_name })
    }

    pub fn join_room(&mut self, q: &Value, now_ms: i64) -> Value {
        self.hosting = false;
        self.joined = true;
        self.room_code = s(q, "roomCode").to_string();
        self.host_name = s(q, "hostName").to_string();
        self.members.clear();
        self.last_publish_at_ms = now_ms;
        json!({ "joined": true, "roomCode": self.room_code })
    }

    pub fn publish_active(&mut self, q: &Value, now_ms: i64) -> Value {
        // 房主上报完整状态；观众主动播放/心跳不带 doSeek
        let do_seek = self.hosting || b(q, "doSeek");
        let position = f(q, "position");
        let paused = b(q, "paused");
        self.last_publish_at_ms = now_ms;
        if !s(q, "fileName").is_empty() {
            self.current_file_name = s(q, "fileName").to_string();
        }
        json!({
            "doSeek": do_seek,
            "position": position,
            "paused": paused,
            "fileName": self.current_file_name,
            "hostAuthoritative": self.hosting,
        })
    }

    pub fn publish_passive(&mut self, q: &Value, now_ms: i64) -> Value {
        // 观众暂停/拖动带 doSeek；观众的播放/取消播放不带
        let do_seek = b(q, "paused") || b(q, "seek");
        let mut cmd = self.publish_active(q, now_ms);
        cmd["doSeek"] = json!(do_seek);
        cmd
    }

    pub fn needs_heartbeat(&self, now_ms: i64, player_publishing: bool) -> bool {
        if player_publishing || (!self.hosting && !self.joined) {
            return false;
        }
        now_ms - self.last_publish_at_ms >= HEARTBEAT_TIMEOUT_MS / 2
    }

    pub fn request_sync(&mut self, position: f64, now_ms: i64) -> Value {
        if self.last_sync_at_ms > 0 && now_ms - self.last_sync_at_ms < SYNC_COOLDOWN_MS {
            return json!({ "sent": false, "reason": "cooldown" });
        }
        self.last_sync_at_ms = now_ms;
        self.sync_position = position;
        self.sync_seq += 1;
        json!({ "sent": true, "syncSeq": self.sync_seq, "position": position })
    }

    pub fn send_chat(&mut self, q: &Value, now_ms: i64) -> Value {
        let text = s(q, "text").trim();
        if text.is_empty() { return json!({ "sent": false, "reason": "empty" }); }
        self.chats.push(json!({
            "from": s(q, "from"),
            "text": text,
            "atMs": now_ms,
            "system": b(q, "system"),
        }));
        while self.chats.len() > CHAT_LIMIT { self.chats.remove(0); }
        json!({ "sent": true, "count": self.chats.len() })
    }

    pub fn on_remote_state(&mut self, q: &Value, now_ms: i64) -> Value {
        self.remote = Some(q.clone());
        self.remote_at_ms = now_ms;
        self.remote_state_seq += 1;
        if !s(q, "fileName").is_empty() {
            self.current_file_name = s(q, "fileName").to_string();
        }
        let do_seek = b(q, "doSeek");
        // 房主忽略观众非 doSeek 的播放/心跳
        let apply = !self.hosting || do_seek || self.remote_state_seq == 1;
        json!({ "seq": self.remote_state_seq, "apply": apply, "doSeek": do_seek })
    }

    pub fn on_roster(&mut self, names: &[String]) {
        self.members = names.iter().filter(|n| !n.trim().is_empty()).cloned().collect();
    }

    pub fn dispose(&mut self, reason: &str) {
        self.hosting = false;
        self.joined = false;
        self.members.clear();
        self.room_code.clear();
        if !reason.is_empty() {
            self.room_closed_reason = reason.to_string();
        }
    }

    pub fn state_json(&self) -> Value {
        json!({
            "hosting": self.hosting,
            "joined": self.joined,
            "roomCode": self.room_code,
            "hostName": self.host_name,
            "memberCount": self.member_count(),
            "members": self.members.iter().collect::<Vec<_>>(),
            "chatCount": self.chats.len(),
            "remoteStateSeq": self.remote_state_seq,
            "currentFileName": self.current_file_name,
            "syncSeq": self.sync_seq,
            "syncPosition": self.sync_position,
            "kickedReason": self.kicked_reason,
            "roomClosedReason": self.room_closed_reason,
        })
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = WatchPartyState::new();
    let now = i(q, "nowMs");
    match action {
        "startHost" => st.start_host(q, now),
        "joinRoom" => st.join_room(q, now),
        "publishActive" => st.publish_active(q, now),
        "publishPassive" => st.publish_passive(q, now),
        "needsHeartbeat" => json!({ "needed": st.needs_heartbeat(now, b(q, "playerPublishing")) }),
        "requestSync" => st.request_sync(f(q, "position"), now),
        "sendChat" => st.send_chat(q, now),
        "onRemoteState" => st.on_remote_state(q, now),
        "onRoster" => {
            let names: Vec<String> = q.get("names").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            st.on_roster(&names);
            st.state_json()
        }
        "dispose" => { st.dispose(s(q, "reason")); st.state_json() }
        "state" => st.state_json(),
        _ => json!({ "error": "unknown watch_party_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_authoritative_and_viewer_seek_rules() {
        let mut st = WatchPartyState::new();
        st.start_host(&json!({"roomCode":"R1","deviceName":"TV"}), 1000);
        assert_eq!(st.publish_active(&json!({"position":12.5,"paused":false}), 2000)["doSeek"], true);
        st.join_room(&json!({"roomCode":"R1"}), 3000);
        assert_eq!(st.publish_passive(&json!({"paused":true}), 4000)["doSeek"], true);
        assert_eq!(st.publish_passive(&json!({"paused":false}), 5000)["doSeek"], false);
    }

    #[test]
    fn sync_cooldown_and_heartbeat() {
        let mut st = WatchPartyState::new();
        st.start_host(&json!({"roomCode":"R1","deviceName":"TV"}), 1000);
        assert_eq!(st.request_sync(10.0, 2000)["sent"], true);
        assert_eq!(st.request_sync(20.0, 5000)["sent"], false);
        assert_eq!(st.request_sync(20.0, 12_001)["sent"], true);
        assert_eq!(st.needs_heartbeat(6000, false), false);
        assert_eq!(st.needs_heartbeat(8000, false), true);
        assert_eq!(st.needs_heartbeat(8000, true), false);
    }
}
