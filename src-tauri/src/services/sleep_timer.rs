//! 睡眠定时器纯状态机（对齐上游 `services/player/sleep_timer.dart`）。
//!
//! 两种模式：固定时长后暂停 / 当前视频播完后暂停（不触发自动连播）。
//! 内核不持有播放器，只做状态与到期判定；到期后自动复位为关闭，避免「暂停了但设置还亮着」。

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SleepTimerMode {
    Duration,
    EndOfVideo,
}

impl SleepTimerMode {
    pub fn as_str(self) -> &'static str {
        match self {
            SleepTimerMode::Duration => "duration",
            SleepTimerMode::EndOfVideo => "endOfVideo",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SleepTimerState {
    pub mode: Option<SleepTimerMode>,
    /// 到期时刻（毫秒时间戳）；仅 Duration 模式有值。
    pub deadline_ms: Option<i64>,
    /// 设定总时长（毫秒），用于算进度。
    pub total_ms: i64,
}

impl SleepTimerState {
    pub const OFF: Self = Self { mode: None, deadline_ms: None, total_ms: 0 };

    pub fn active(&self) -> bool {
        self.mode.is_some()
    }

    pub fn remaining_ms(&self, now_ms: i64) -> Option<i64> {
        let deadline = self.deadline_ms?;
        let left = deadline - now_ms;
        Some(if left <= 0 { 0 } else { left })
    }

    pub fn progress(&self, now_ms: i64) -> Option<f64> {
        if self.deadline_ms.is_none() || self.total_ms <= 0 {
            return None;
        }
        let left = self.remaining_ms(now_ms).unwrap_or(0);
        let p = (self.total_ms - left) as f64 / self.total_ms as f64;
        Some(p.clamp(0.0, 1.0))
    }

    pub fn to_json(&self, now_ms: i64) -> Value {
        json!({
            "mode": self.mode.map(|m| m.as_str()),
            "deadlineMs": self.deadline_ms,
            "totalMs": self.total_ms,
            "active": self.active(),
            "remainingMs": self.remaining_ms(now_ms),
            "progress": self.progress(now_ms),
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SleepTimer {
    pub state: SleepTimerState,
}

impl SleepTimer {
    pub fn new() -> Self {
        Self { state: SleepTimerState::OFF }
    }

    /// 设定固定时长，重复调用覆盖旧设置；duration <= 0 则取消。
    pub fn start_for_duration(&mut self, duration_ms: i64, now_ms: i64) -> bool {
        if duration_ms <= 0 {
            return self.cancel();
        }
        self.state = SleepTimerState {
            mode: Some(SleepTimerMode::Duration),
            deadline_ms: Some(now_ms.saturating_add(duration_ms)),
            total_ms: duration_ms,
        };
        true
    }

    /// 播完当前视频后暂停。
    pub fn start_at_end_of_video(&mut self) -> bool {
        self.state = SleepTimerState { mode: Some(SleepTimerMode::EndOfVideo), ..Default::default() };
        true
    }

    /// 用户手动取消，或到期后自动调用。返回是否发生了状态变化。
    pub fn cancel(&mut self) -> bool {
        if !self.state.active() {
            return false;
        }
        self.state = SleepTimerState::OFF;
        true
    }

    /// 视频播放结束时由播放器调用；返回 true 表示应当暂停且不要连播。
    pub fn handle_video_ended(&mut self) -> bool {
        if self.state.mode != Some(SleepTimerMode::EndOfVideo) {
            return false;
        }
        self.state = SleepTimerState::OFF;
        true
    }

    /// 时钟推进后的到期检查（应用休眠唤醒/窗口重新获得焦点时补一次）。
    pub fn check_expired(&mut self, now_ms: i64) -> bool {
        if self.state.mode != Some(SleepTimerMode::Duration) {
            return false;
        }
        let expired = self.state.remaining_ms(now_ms).unwrap_or(0) <= 0;
        if expired {
            self.state = SleepTimerState::OFF;
        }
        expired
    }

    /// 把剩余时长格式化成 `29:30` / `1:05:00`（向上取整，剩 0.4 秒也显示 1 秒）。
    pub fn format_duration(ms: i64) -> String {
        let total = (ms.max(0) + 999) / 1000;
        let hours = total / 3600;
        let minutes = (total % 3600) / 60;
        let seconds = total % 60;
        if hours > 0 {
            format!("{hours}:{minutes:02}:{seconds:02}")
        } else {
            format!("{minutes:02}:{seconds:02}")
        }
    }
}

pub fn handle(q: &Value) -> Value {
    let mut timer = SleepTimer {
        state: SleepTimerState {
            mode: q.get("mode").and_then(Value::as_str).and_then(|m| match m {
                "duration" => Some(SleepTimerMode::Duration),
                "endOfVideo" => Some(SleepTimerMode::EndOfVideo),
                _ => None,
            }),
            deadline_ms: q.get("deadlineMs").and_then(Value::as_i64),
            total_ms: q.get("totalMs").and_then(Value::as_i64).unwrap_or(0),
        },
    };
    let now_ms = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    let duration_ms = q.get("durationMs").and_then(Value::as_i64).unwrap_or(0);
    let (expired, ended) = match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "startForDuration" => (false, timer.start_for_duration(duration_ms, now_ms)),
        "startAtEndOfVideo" => (false, timer.start_at_end_of_video()),
        "cancel" => (false, timer.cancel()),
        "handleVideoEnded" => {
            let v = timer.handle_video_ended();
            (v, v)
        }
        "checkExpired" => {
            let v = timer.check_expired(now_ms);
            (v, v)
        }
        "state" => (false, false),
        "formatDuration" => return json!({ "text": SleepTimer::format_duration(duration_ms) }),
        _ => return json!({ "error": "unknown action" }),
    };
    json!({
        "expired": expired,
        "changed": ended,
        "state": timer.state.to_json(now_ms),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_countdown_and_expire() {
        let mut t = SleepTimer::new();
        assert!(t.start_for_duration(30_000, 1000));
        assert_eq!(t.state.remaining_ms(5000), Some(26_000));
        assert!(!t.check_expired(30_999));
        assert!(t.check_expired(31_000));
        assert!(!t.state.active());
        assert_eq!(SleepTimer::format_duration(400), "00:01");
        assert_eq!(SleepTimer::format_duration(3_661_000), "1:01:01");
    }

    #[test]
    fn end_of_video_blocks_autoplay() {
        let mut t = SleepTimer::new();
        t.start_at_end_of_video();
        assert_eq!(t.state.mode, Some(SleepTimerMode::EndOfVideo));
        assert!(t.handle_video_ended());
        assert!(!t.state.active());
        assert!(!t.handle_video_ended());
    }
}
