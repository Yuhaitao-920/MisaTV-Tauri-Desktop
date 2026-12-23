//! TV 助手导航意图与敏感确认层守卫。
//! 对齐上游 `lib/services/tv_assist_host/tv_assist_navigation_intent.dart`
//! 与 `tv_assist_local_confirm_guard.dart`。
//!
//! 只向当前焦点所在页面派发手机导航，不经过系统键盘或全局快捷键。
//! 导入、直播、EPG、字幕、播放推送以及任何本机确认框打开时置位 blocked，
//! 手机的方向、确认、返回与连发按键都不得穿透，必须由电视遥控器操作。

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

pub const MIN_DISPATCH_INTERVAL_MS: u64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TvAssistDirection {
    Left,
    Right,
    Up,
    Down,
}

impl TvAssistDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TvAssistIntent {
    Back,
    Confirm,
    Left,
    Right,
    Up,
    Down,
}

impl TvAssistIntent {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "back" => Some(Self::Back),
            "confirm" | "enter" => Some(Self::Confirm),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "up" => Some(Self::Up),
            "down" => Some(Self::Down),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Back => "back",
            Self::Confirm => "confirm",
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
        }
    }

    /// 返回是页面级操作，不模拟 Esc，以免触发退出应用。
    pub fn key_hint(self) -> Option<&'static str> {
        match self {
            Self::Back => None,
            Self::Confirm => Some("Enter"),
            Self::Left => Some("ArrowLeft"),
            Self::Right => Some("ArrowRight"),
            Self::Up => Some("ArrowUp"),
            Self::Down => Some("ArrowDown"),
        }
    }
}

#[derive(Debug, Default)]
pub struct TvAssistGuard {
    blocked: AtomicBool,
    last_dispatch_ms: AtomicU64,
}

impl TvAssistGuard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_blocked(&self, blocked: bool) {
        self.blocked.store(blocked, Ordering::SeqCst);
    }

    pub fn blocked(&self) -> bool {
        self.blocked.load(Ordering::SeqCst)
    }

    pub fn reset(&self) {
        self.blocked.store(false, Ordering::SeqCst);
        self.last_dispatch_ms.store(0, Ordering::SeqCst);
    }

    /// 派发手机导航；本地确认守卫打开时全部拒绝。
    pub fn dispatch(&self, _intent: TvAssistIntent, now_ms: u64) -> (bool, &'static str) {
        if self.blocked() {
            return (false, "localConfirmBlocked");
        }
        let last = self.last_dispatch_ms.load(Ordering::SeqCst);
        if now_ms.saturating_sub(last) < MIN_DISPATCH_INTERVAL_MS {
            return (false, "rapidRepeat");
        }
        self.last_dispatch_ms.store(now_ms, Ordering::SeqCst);
        (true, "dispatched")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_does_not_emit_escape() {
        assert_eq!(TvAssistIntent::Back.key_hint(), None);
        assert_eq!(TvAssistIntent::Confirm.key_hint(), Some("Enter"));
        assert_eq!(TvAssistIntent::parse("UP"), Some(TvAssistIntent::Up));
        assert_eq!(TvAssistIntent::parse("esc"), None);
    }

    #[test]
    fn blocked_guard_rejects_every_intent() {
        let guard = TvAssistGuard::new();
        guard.set_blocked(true);
        assert_eq!(guard.dispatch(TvAssistIntent::Back, 1000).1, "localConfirmBlocked");
        assert_eq!(guard.dispatch(TvAssistIntent::Confirm, 2000).0, false);
        guard.set_blocked(false);
        assert_eq!(guard.dispatch(TvAssistIntent::Confirm, 3000).1, "dispatched");
    }

    #[test]
    fn throttles_rapid_repeat() {
        let guard = TvAssistGuard::new();
        assert!(guard.dispatch(TvAssistIntent::Left, 1000).0);
        assert_eq!(guard.dispatch(TvAssistIntent::Left, 1050).1, "rapidRepeat");
        assert!(guard.dispatch(TvAssistIntent::Left, 1180).0);
    }

    #[test]
    fn reset_clears_block_and_throttle() {
        let guard = TvAssistGuard::new();
        guard.set_blocked(true);
        guard.dispatch(TvAssistIntent::Down, 1000);
        guard.reset();
        assert!(!guard.blocked());
        assert!(guard.dispatch(TvAssistIntent::Down, 1010).0);
    }
}
