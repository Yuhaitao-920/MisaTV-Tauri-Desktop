//! 私人媒体库扫描与校正状态机（对齐上游
//! `services/media/media_library_service.dart`）。
//!
//! 关键约束：
//! - 播放前检查成员权限与根目录状态：权限撤销/未授权/目录已移除/离线/部分失败均阻止播放；
//! - `cancelScan` 只置取消标记，不立刻清空已扫描索引；
//! - `confirmMove` / `ignoreMove` / `renameWork` / `splitVersion` 生成带成员 ID 的校正记录，
//!   同一移动候选只处理一次；
//! - 设置与索引序列化到 `<dataDir>/media_library/`，切换成员刷新可见性。

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

#[derive(Clone, Debug, Default)]
pub struct MediaLibraryServiceState {
    pub allowed: bool,
    pub blocked_reason: String,
    pub scanning: bool,
    pub cancel_requested: bool,
    pub message: String,
    pub root_states: std::collections::BTreeMap<String, String>,
    pub resolved_moves: BTreeSet<String>,
    pub ignored_moves: BTreeSet<String>,
    pub corrections: Vec<Value>,
    pub entries: Vec<Value>,
    pub settings: Value,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn play_blocked_reason(state: &MediaLibraryServiceState, entry: &Value) -> String {
    if !state.allowed {
        return if state.blocked_reason.is_empty() {
            "当前档案无权访问私人媒体库".into()
        } else {
            state.blocked_reason.clone()
        };
    }
    let root = s(entry, "rootKey");
    match state.root_states.get(root).map(String::as_str).unwrap_or("unknown") {
        "permissionRevoked" => "目录权限已撤销，已停止播放该条目".into(),
        "notAuthorized" => "当前档案无权访问该目录".into(),
        "userRemoved" => "目录已移除，无法播放".into(),
        "unreachable" => "目录离线（移动硬盘或网络盘未连接）".into(),
        "partialFailure" => "目录上次只完成部分扫描，播放前请确认文件仍可读".into(),
        _ => String::new(),
    }
}

impl MediaLibraryServiceState {
    pub fn new() -> Self {
        Self { allowed: true, settings: json!({ "allowChildMembers": false, "roots": [] }), ..Default::default() }
    }

    pub fn load(data_dir: &str) -> Self {
        let base = Path::new(data_dir).join("media_library");
        let mut st = Self::new();
        if let Ok(text) = fs::read_to_string(base.join("index.json")) {
            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                st.entries = v.get("entries").and_then(Value::as_array).cloned().unwrap_or_default();
                st.corrections = v.get("corrections").and_then(Value::as_array).cloned().unwrap_or_default();
                st.ignored_moves = v.get("ignoredMoves").and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
            }
        }
        if let Ok(text) = fs::read_to_string(base.join("settings.json")) {
            if let Ok(v) = serde_json::from_str::<Value>(&text) { st.settings = v; }
        }
        st
    }

    pub fn save_index(&self, data_dir: &str) -> bool {
        let base = Path::new(data_dir).join("media_library");
        if fs::create_dir_all(&base).is_err() { return false; }
        let v = json!({
            "entries": self.entries,
            "corrections": self.corrections,
            "ignoredMoves": self.ignored_moves.iter().collect::<Vec<_>>(),
        });
        fs::write(base.join("index.json"), serde_json::to_string_pretty(&v).unwrap_or_default()).is_ok()
    }

    pub fn save_settings(&self, data_dir: &str) -> bool {
        let base = Path::new(data_dir).join("media_library");
        if fs::create_dir_all(&base).is_err() { return false; }
        fs::write(base.join("settings.json"), serde_json::to_string_pretty(&self.settings).unwrap_or_default()).is_ok()
    }

    pub fn reset_index(&mut self, data_dir: &str) {
        self.entries.clear();
        self.corrections.clear();
        self.resolved_moves.clear();
        self.ignored_moves.clear();
        let _ = self.save_index(data_dir);
    }

    pub fn cancel_scan(&mut self) {
        if !self.scanning { return; }
        self.cancel_requested = true;
        self.message = "正在取消扫描…".into();
    }

    pub fn set_allow_child_members(&mut self, allow: bool, data_dir: &str) -> bool {
        self.settings["allowChildMembers"] = json!(allow);
        self.save_settings(data_dir)
    }

    fn push_correction(&mut self, correction: Value, data_dir: &str) -> bool {
        self.corrections.push(correction);
        self.save_index(data_dir)
    }

    pub fn rename_work(&mut self, work_id: &str, title: &str, year: i64, member_id: &str, data_dir: &str) -> bool {
        if work_id.is_empty() || title.trim().is_empty() || !self.allowed { return false; }
        self.push_correction(json!({
            "type": "renameWork",
            "workId": work_id,
            "title": title.trim(),
            "year": year,
            "memberId": member_id,
        }), data_dir)
    }

    pub fn split_version(&mut self, q: &Value, member_id: &str, data_dir: &str) -> bool {
        let resource = s(q, "resourceRef");
        let title = s(q, "title");
        if resource.is_empty() || !self.allowed { return false; }
        self.push_correction(json!({
            "type": "splitVersion",
            "resourceRef": resource,
            "title": format!("{} ({})", title, s(q, "versionLabel")),
            "year": q.get("year").and_then(Value::as_i64).unwrap_or(0),
            "season": q.get("season").and_then(Value::as_i64).unwrap_or(0),
            "episode": q.get("episode").and_then(Value::as_i64).unwrap_or(0),
            "memberId": member_id,
        }), data_dir)
    }

    pub fn confirm_move(&mut self, q: &Value, member_id: &str, data_dir: &str) -> bool {
        let key = s(q, "key");
        if key.is_empty() || self.resolved_moves.contains(key) || !self.allowed { return false; }
        let ok = self.push_correction(json!({
            "type": "confirmMove",
            "resourceRef": s(q, "newResourceRef"),
            "sourceResourceRef": s(q, "oldResourceRef"),
            "memberId": member_id,
        }), data_dir);
        if ok {
            self.resolved_moves.insert(key.to_string());
        }
        ok
    }

    pub fn ignore_move(&mut self, q: &Value, data_dir: &str) -> bool {
        let key = s(q, "key");
        if key.is_empty() || self.resolved_moves.contains(key) { return false; }
        self.ignored_moves.insert(key.to_string());
        self.resolved_moves.insert(key.to_string());
        self.save_index(data_dir)
    }

    pub fn state_json(&self) -> Value {
        json!({
            "allowed": self.allowed,
            "scanning": self.scanning,
            "cancelRequested": self.cancel_requested,
            "message": self.message,
            "rootStates": self.root_states,
            "resolvedMoves": self.resolved_moves.iter().collect::<Vec<_>>(),
            "ignoredMoves": self.ignored_moves.iter().collect::<Vec<_>>(),
            "correctionCount": self.corrections.len(),
            "entryCount": self.entries.len(),
            "settings": self.settings,
        })
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let data_dir = s(q, "dataDir");
    let mut st = MediaLibraryServiceState::load(&data_dir);
    let member = s(q, "memberId");
    match action {
        "playBlockedReason" => json!({ "reason": play_blocked_reason(&st, q.get("entry").unwrap_or(q)) }),
        "cancelScan" => { st.cancel_scan(); st.state_json() }
        "setMessage" => { st.message = s(q, "message").to_string(); st.state_json() }
        "setAllowChildMembers" => json!({ "ok": st.set_allow_child_members(q.get("allow").and_then(Value::as_bool).unwrap_or(false), &data_dir) }),
        "renameWork" => json!({ "ok": st.rename_work(s(q, "workId"), s(q, "title"), q.get("year").and_then(Value::as_i64).unwrap_or(0), &member, &data_dir) }),
        "splitVersion" => json!({ "ok": st.split_version(q, &member, &data_dir) }),
        "confirmMove" => json!({ "ok": st.confirm_move(q, &member, &data_dir) }),
        "ignoreMove" => json!({ "ok": st.ignore_move(q, &data_dir) }),
        "saveIndex" => json!({ "ok": st.save_index(&data_dir) }),
        "saveSettings" => json!({ "ok": st.save_settings(&data_dir) }),
        "resetIndex" => { st.reset_index(&data_dir); st.state_json() }
        "state" => st.state_json(),
        _ => json!({ "error": "unknown media_library_service_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_state_blocks_playback_and_move_once() {
        let base = std::env::temp_dir().join("misatv_media_lib_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let d = base.to_str().unwrap();
        let mut st = MediaLibraryServiceState::load(d);
        st.root_states.insert("r1".into(), "unreachable".into());
        assert!(play_blocked_reason(&st, &json!({"rootKey":"r1"})).contains("离线"));
        assert_eq!(play_blocked_reason(&st, &json!({"rootKey":"r2"})), "");
        assert!(st.confirm_move(&json!({"key":"m1","oldResourceRef":"a","newResourceRef":"b"}), "m1", d));
        assert!(!st.confirm_move(&json!({"key":"m1","oldResourceRef":"a","newResourceRef":"b"}), "m1", d));
        assert_eq!(MediaLibraryServiceState::load(d).corrections.len(), 1);
        let _ = fs::remove_dir_all(&base);
    }
}
