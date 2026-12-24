//! 蜘蛛调试会话状态机（对齐上游 `services/spider_debug/spider_debug_service.dart`）。
//!
//! 用途：对某个接口跑一次 home / search / detail / play，看到原始返回、耗时与
//! 期间发出的请求。关键设计：
//! · 每次 run 递增 generation，旧请求的回调直接丢弃；
//! · 独立 deadline 终结超时会话，而不是裸等；
//! · 一次只允许一个进行中的请求（busy 检查）；
//! · 会话有 TTL 与数量上限，进程退出即失效，不落盘任何脚本内容；
//! · 请求记录有条数上限，避免撑爆响应体。

use serde::Serialize;
use std::{collections::HashMap, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};

const DEFAULT_TTL_MS: u64 = 15 * 60 * 1000;
const MAX_SESSIONS: usize = 8;
const MAX_REQUESTS: usize = 200;
const MAX_RESULT_CHARS: usize = 16_384;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SpiderDebugStateKind {
    Idle,
    Loading,
    Running,
    Done,
    Error,
    Cancelled,
    TimedOut,
}

impl SpiderDebugStateKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Loading => "loading",
            Self::Running => "running",
            Self::Done => "done",
            Self::Error => "error",
            Self::Cancelled => "cancelled",
            Self::TimedOut => "timedout",
        }
    }

    pub fn is_busy(self) -> bool {
        matches!(self, Self::Loading | Self::Running)
    }
}

#[derive(Clone, Debug)]
pub struct SpiderDebugSession {
    pub id: String,
    pub method: String,
    pub generation: u64,
    pub created_at_ms: u64,
    pub deadline_ms: u64,
    pub ttl_ms: u64,
    pub state: SpiderDebugStateKind,
    pub result: String,
    pub elapsed_ms: u64,
    pub requests: Vec<String>,
}

impl SpiderDebugSession {
    /// 上游 `SpiderDebugSession.isExpired`：进行中会话不会因 TTL 被清理。
    pub fn expired(&self, now_ms: u64) -> bool {
        !self.state.is_busy() && now_ms.saturating_sub(self.created_at_ms) > self.ttl_ms
    }
}

/// 上游 `spiderDebugStateLabel`：调试面板展示文案。
pub fn spider_debug_state_label(state: SpiderDebugStateKind) -> &'static str {
    match state {
        SpiderDebugStateKind::Idle => "待运行",
        SpiderDebugStateKind::Loading => "准备中",
        SpiderDebugStateKind::Running => "运行中",
        SpiderDebugStateKind::Done => "已完成",
        SpiderDebugStateKind::Error => "失败",
        SpiderDebugStateKind::Cancelled => "已取消",
        SpiderDebugStateKind::TimedOut => "已超时",
    }
}

/// 上游 `encodeSpiderDebugResponse`：快照序列化为 JSON 字符串。
pub fn encode_spider_debug_response(snapshot: &SpiderDebugSnapshot) -> String {
    serde_json::to_string(snapshot).unwrap_or_default()
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiderDebugSnapshot {
    pub session: String,
    pub state: String,
    pub result: String,
    pub elapsed_ms: u64,
    pub requests: Vec<String>,
    pub method: String,
}

#[derive(Default)]
pub struct SpiderDebugManager {
    sessions: HashMap<String, SpiderDebugSession>,
    sequence: u64,
    generation: u64,
    active: Option<String>,
}

/// Tauri 托管状态包装。
#[derive(Default)]
pub struct SpiderDebugState(pub Mutex<SpiderDebugManager>);

impl SpiderDebugState {
    pub fn lock(&self) -> std::sync::MutexGuard<'_, SpiderDebugManager> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl SpiderDebugManager {
    pub fn sweep(&mut self, now_ms: u64) {
        self.sessions.retain(|_, s| !s.expired(now_ms));
        for s in self.sessions.values_mut() {
            if s.state.is_busy() && now_ms >= s.deadline_ms {
                s.state = SpiderDebugStateKind::TimedOut;
                s.elapsed_ms = s.deadline_ms.saturating_sub(s.created_at_ms);
                if self.active.as_deref() == Some(s.id.as_str()) {
                    self.active = None;
                }
            }
        }
        if self.active.as_deref().and_then(|id| self.sessions.get(id)).map(|s| s.state.is_busy()) != Some(true) {
            self.active = None;
        }
    }

    /// 开启新会话；已有进行中会话时返回 None（busy 保护）。
    pub fn start(&mut self, method: &str, timeout_ms: u64, now_ms: u64) -> Option<(String, u64)> {
        self.sweep(now_ms);
        if self.active.is_some() {
            return None;
        }
        if self.sessions.len() >= MAX_SESSIONS {
            if let Some(oldest) = self
                .sessions
                .iter()
                .filter(|(_, s)| !s.state.is_busy())
                .min_by_key(|(_, s)| s.created_at_ms)
                .map(|(k, _)| k.clone())
            {
                self.sessions.remove(&oldest);
            } else {
                return None;
            }
        }
        self.sequence += 1;
        self.generation += 1;
        let id = format!("dbg-{}-{}", now_ms, self.sequence);
        self.sessions.insert(
            id.clone(),
            SpiderDebugSession {
                id: id.clone(),
                method: method.to_string(),
                generation: self.generation,
                created_at_ms: now_ms,
                deadline_ms: now_ms.saturating_add(timeout_ms),
                ttl_ms: DEFAULT_TTL_MS,
                state: SpiderDebugStateKind::Loading,
                result: String::new(),
                elapsed_ms: 0,
                requests: Vec::new(),
            },
        );
        self.active = Some(id.clone());
        Some((id, self.generation))
    }

    pub fn set_state(
        &mut self,
        session_id: &str,
        generation: u64,
        state: SpiderDebugStateKind,
        result: String,
        elapsed_ms: u64,
        now_ms: u64,
    ) {
        self.sweep(now_ms);
        if let Some(s) = self.sessions.get_mut(session_id) {
            if s.generation != generation || !s.state.is_busy() {
                return; // 旧请求回调直接丢弃，一次尝试只结束一次
            }
            s.state = state;
            s.result = truncate(&result, MAX_RESULT_CHARS);
            s.elapsed_ms = elapsed_ms;
        }
        if self.active.as_deref() == Some(session_id) {
            self.active = None;
        }
    }

    pub fn record_request(&mut self, session_id: &str, generation: u64, request: String, now_ms: u64) {
        self.sweep(now_ms);
        if let Some(s) = self.sessions.get_mut(session_id) {
            if s.generation != generation || !s.state.is_busy() {
                return;
            }
            if s.requests.len() < MAX_REQUESTS {
                s.requests.push(truncate(&request, 1024));
            }
        }
    }

    pub fn cancel(&mut self, session_id: &str, now_ms: u64) -> bool {
        self.sweep(now_ms);
        let ok = if let Some(s) = self.sessions.get_mut(session_id) {
            if s.state.is_busy() {
                s.state = SpiderDebugStateKind::Cancelled;
                s.elapsed_ms = now_ms.saturating_sub(s.created_at_ms);
                true
            } else {
                false
            }
        } else {
            false
        };
        if self.active.as_deref() == Some(session_id) {
            self.active = None;
        }
        ok
    }

    pub fn snapshot(&mut self, session_id: &str, now_ms: u64) -> Option<SpiderDebugSnapshot> {
        self.sweep(now_ms);
        self.sessions.get(session_id).map(|s| SpiderDebugSnapshot {
            session: s.id.clone(),
            state: s.state.as_str().into(),
            result: s.result.clone(),
            elapsed_ms: s.elapsed_ms,
            requests: s.requests.clone(),
            method: s.method.clone(),
        })
    }
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    text.chars().take(max).collect::<String>() + "\n…(已截断)"
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_generation_and_cancel_rules() {
        let mut m = SpiderDebugManager::default();
        let (id, gen) = m.start("home", 5000, 1000).unwrap();
        assert!(m.start("search", 5000, 1001).is_none());
        m.record_request(&id, gen, "https://example.com/a".into(), 1002);
        m.record_request(&id, gen - 1, "https://example.com/stale".into(), 1002);
        let snap = m.snapshot(&id, 1003).unwrap();
        assert_eq!(snap.state, "loading");
        assert_eq!(snap.requests, vec!["https://example.com/a".to_string()]);
        // 旧 generation 回调不能结束会话
        m.set_state(&id, gen - 1, SpiderDebugStateKind::Error, "stale".into(), 1, 1004);
        assert_eq!(m.snapshot(&id, 1005).unwrap().state, "loading");
        // 超时由 sweep 终结
        m.sweep(7000);
        assert_eq!(m.snapshot(&id, 7000).unwrap().state, "timedout");
        assert!(m.start("detail", 5000, 7001).is_some());
    }

    #[test]
    fn busy_session_not_expired_and_snapshot_encodes() {
        let mut m = SpiderDebugManager::default();
        let (id, _) = m.start("home", 600_000, 1000).unwrap();
        assert!(!m.sessions[&id].expired(1_000_000));
        let snap = m.snapshot(&id, 1001).unwrap();
        assert_eq!(spider_debug_state_label(SpiderDebugStateKind::Loading), "准备中");
        assert!(encode_spider_debug_response(&snap).contains("loading"));
    }
}
