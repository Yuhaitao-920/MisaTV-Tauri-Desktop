use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Syncplay 一起看：本地房间状态。
/// 完整协议需 TCP 长连到 Syncplay 服务器；这里提供房间模型与播放位置计算。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncRoom {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub media: String,
    #[serde(default)]
    pub members: Vec<String>,
    #[serde(default)]
    pub playing: bool,
    #[serde(default)]
    pub position: f64,
    #[serde(default)]
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncCommand {
    pub room: String,
    pub action: String,
    #[serde(default)]
    pub position: f64,
    #[serde(default)]
    pub user: String,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64
}

pub struct SyncState {
    rooms: Mutex<HashMap<String, SyncRoom>>,
}

impl Default for SyncState {
    fn default() -> Self { Self { rooms: Mutex::new(HashMap::new()) } }
}

impl SyncState {
    pub fn create(&self, name: String, media: String, user: String) -> SyncRoom {
        let id = format!("{:x}", now() as u64 ^ (name.len() as u64 * 2654435761));
        let room = SyncRoom {
            id: id.clone(), name, media, members: vec![user], playing: false, position: 0.0, updated_at: now(),
        };
        self.rooms.lock().unwrap().insert(id, room.clone());
        room
    }

    pub fn join(&self, id: &str, user: String) -> Result<SyncRoom, String> {
        let mut rooms = self.rooms.lock().unwrap();
        let room = rooms.get_mut(id).ok_or("房间不存在")?;
        if !room.members.contains(&user) { room.members.push(user); }
        room.updated_at = now();
        Ok(room.clone())
    }

    pub fn command(&self, cmd: SyncCommand) -> Result<SyncRoom, String> {
        let mut rooms = self.rooms.lock().unwrap();
        let room = rooms.get_mut(&cmd.room).ok_or("房间不存在")?;
        match cmd.action.as_str() {
            "play" => room.playing = true,
            "pause" => room.playing = false,
            "seek" => room.position = cmd.position,
            "sync" => room.position = cmd.position,
            _ => {}
        }
        room.updated_at = now();
        Ok(room.clone())
    }

    pub fn list(&self) -> Vec<SyncRoom> {
        let rooms = self.rooms.lock().unwrap();
        let mut all: Vec<SyncRoom> = rooms.values().cloned().collect();
        all.sort_by_key(|r| std::cmp::Reverse(r.updated_at));
        all
    }

    /// 根据房间最后同步时间与播放状态，推算「现在」应处的播放位置。
    pub fn current_position(&self, id: &str) -> Option<f64> {
        let rooms = self.rooms.lock().unwrap();
        let room = rooms.get(id)?;
        if !room.playing { return Some(room.position); }
        let elapsed = (now() - room.updated_at).max(0) as f64;
        Some(room.position + elapsed)
    }
}
