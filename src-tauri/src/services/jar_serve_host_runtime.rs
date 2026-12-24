//! 上游 `services/jar_spider/spider_host.dart` 常驻取流进程协议与超时状态机（v3.26）。
//!
//! 关键约束：
//! - `firstResult` 等待首行输出；扫描二维码在首行结果前出现时，超时放宽到 2 分钟；
//! - `extendFirstResultTimeout` 在首行结果未到且 waiter 未建立时只记扫描标志，不提前建 waiter；
//! - `playAgain` 串行化，超时必须 `killNow()` 丢弃 JVM，避免下一集与在途请求重叠；
//! - 迟到或非当前 `id` 的 `playResult` 事件一律忽略；
//! - `sendUiCommand` 吞掉写入异常（活跃检查与写入之间进程可能已退出）；
//! - `close` 幂等，写 quit 让 JVM 自行退出。

use serde_json::{json, Value};

pub const SCAN_EXTENDED_TIMEOUT_MS: i64 = 120_000;
pub const WRITE_FLUSH_TIMEOUT_MS: i64 = 2_000;

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

#[derive(Clone, Debug)]
pub struct ServeHostRuntime {
    pub alive: bool,
    pub closed: bool,
    pub used_scan_dialog: bool,
    pub scan_requested_before_first_result: bool,
    pub first_result_completed: bool,
    pub first_result_waiter: bool,
    pub first_result_timeout_ms: i64,
    pub playback_seq: i64,
    pub active_playback_request: Option<String>,
    pub playback_waiter: bool,
    pub playback_timeout_ms: i64,
    pub command_writes: u64,
    pub last_command: Option<Value>,
}

impl Default for ServeHostRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl ServeHostRuntime {
    pub fn new() -> Self {
        Self {
            alive: true,
            closed: false,
            used_scan_dialog: false,
            scan_requested_before_first_result: false,
            first_result_completed: false,
            first_result_waiter: false,
            first_result_timeout_ms: 0,
            playback_seq: 0,
            active_playback_request: None,
            playback_waiter: false,
            playback_timeout_ms: 0,
            command_writes: 0,
            last_command: None,
        }
    }

    pub fn from_state(v: &Value) -> Self {
        Self {
            alive: v.get("alive").and_then(Value::as_bool).unwrap_or(true),
            closed: b(v, "closed"),
            used_scan_dialog: b(v, "usedScanDialog"),
            scan_requested_before_first_result: b(v, "scanRequestedBeforeFirstResult"),
            first_result_completed: b(v, "firstResultCompleted"),
            first_result_waiter: b(v, "firstResultWaiter"),
            first_result_timeout_ms: i(v, "firstResultTimeoutMs"),
            playback_seq: i(v, "playbackSeq"),
            active_playback_request: v.get("activePlaybackRequest").and_then(Value::as_str).map(str::to_string),
            playback_waiter: b(v, "playbackWaiter"),
            playback_timeout_ms: i(v, "playbackTimeoutMs"),
            command_writes: i(v, "commandWrites").max(0) as u64,
            last_command: v.get("lastCommand").cloned(),
        }
    }

    pub fn to_state(&self) -> Value {
        json!({
            "alive": self.alive,
            "closed": self.closed,
            "usedScanDialog": self.used_scan_dialog,
            "scanRequestedBeforeFirstResult": self.scan_requested_before_first_result,
            "firstResultCompleted": self.first_result_completed,
            "firstResultWaiter": self.first_result_waiter,
            "firstResultTimeoutMs": self.first_result_timeout_ms,
            "playbackSeq": self.playback_seq,
            "activePlaybackRequest": self.active_playback_request,
            "playbackWaiter": self.playback_waiter,
            "playbackTimeoutMs": self.playback_timeout_ms,
            "commandWrites": self.command_writes,
            "lastCommand": self.last_command,
        })
    }

    pub fn kill_now(&mut self) {
        self.alive = false;
        self.closed = true;
        self.first_result_waiter = false;
        self.playback_waiter = false;
        self.active_playback_request = None;
    }

    fn write_command(&mut self, cmd: Value) -> Result<(), &'static str> {
        if !self.alive {
            return Err("常驻取流进程已关闭");
        }
        self.command_writes += 1;
        self.last_command = Some(cmd);
        Ok(())
    }

    pub fn complete_first_result(&mut self, text: &str) -> bool {
        if self.first_result_completed {
            return false;
        }
        self.first_result_completed = true;
        self.first_result_waiter = false;
        self.first_result_timeout_ms = 0;
        self.last_command = Some(json!({"firstResult": text}));
        true
    }

    /// 返回 `Ok(有效超时毫秒)` 或超时/无输出错误。
    pub fn first_result(&mut self, timeout_ms: i64) -> Result<i64, &'static str> {
        if self.first_result_completed {
            return Ok(0);
        }
        if !self.alive {
            return Err("常驻取流进程无输出（可能已崩溃）");
        }
        self.first_result_waiter = true;
        let effective = if self.scan_requested_before_first_result {
            SCAN_EXTENDED_TIMEOUT_MS
        } else {
            timeout_ms
        };
        self.first_result_timeout_ms = effective;
        Ok(effective)
    }

    pub fn extend_first_result_timeout(&mut self, timeout_ms: i64) -> bool {
        if self.first_result_completed {
            return false;
        }
        if !self.first_result_waiter {
            self.scan_requested_before_first_result = true;
            return true;
        }
        self.first_result_timeout_ms = timeout_ms;
        true
    }

    pub fn fire_first_result_timeout(&mut self) -> &'static str {
        if self.first_result_completed {
            return "已完成";
        }
        self.kill_now();
        "常驻取流进程超时未返回"
    }

    pub fn play_again(&mut self, args: &Value, timeout_ms: i64) -> Result<String, &'static str> {
        if !self.alive {
            return Err("常驻取流进程已关闭");
        }
        self.playback_seq += 1;
        let id = format!("play-{}", self.playback_seq);
        self.active_playback_request = Some(id.clone());
        self.playback_waiter = true;
        self.playback_timeout_ms = timeout_ms;
        self.write_command(json!({"cmd": "playAgain", "id": id, "args": args}))?;
        Ok(id)
    }

    pub fn extend_playback_result_timeout(&mut self, timeout_ms: i64) -> bool {
        if self.active_playback_request.is_none() || !self.playback_waiter {
            return false;
        }
        self.playback_timeout_ms = timeout_ms;
        true
    }

    pub fn fire_playback_result_timeout(&mut self) -> &'static str {
        self.kill_now();
        "常驻取流进程超时未返回"
    }

    pub fn complete_playback_result(&mut self, event: &Value) -> Result<Value, &'static str> {
        let id = s(event, "id");
        let active = self.active_playback_request.clone().unwrap_or_default();
        if id.is_empty() || active != id || !self.playback_waiter {
            return Err("迟到或非当前请求");
        }
        if self.active_playback_request.as_deref() == Some(id.as_str()) {
            self.playback_waiter = false;
            self.playback_timeout_ms = 0;
            self.active_playback_request = None;
        }
        if b(event, "ok") {
            Ok(json!({"data": s(event, "data")}))
        } else {
            Err("播放失败")
        }
    }

    pub fn mark_scan_dialog_used(&mut self) {
        self.used_scan_dialog = true;
    }

    /// 向宿主发一条 UI 命令；活跃检查与写入之间进程可能已退出，吞掉写入异常。
    pub fn send_ui_command(&mut self, command: Value) -> bool {
        let _ = self.write_command(command);
        true
    }

    pub fn close(&mut self) -> bool {
        if self.closed {
            return false;
        }
        self.closed = true;
        self.alive = false;
        self.first_result_waiter = false;
        self.playback_waiter = false;
        self.active_playback_request = None;
        self.last_command = Some(json!({"cmd": "quit"}));
        true
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut host = ServeHostRuntime::from_state(q.get("state").unwrap_or(&Value::Null));
    let result = match action.as_str() {
        "firstResult" => match host.first_result(i(q, "timeoutMs")) {
            Ok(ms) => json!({"ok": true, "effectiveTimeoutMs": ms}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        "extendFirstResultTimeout" => json!({"ok": host.extend_first_result_timeout(i(q, "timeoutMs"))}),
        "completeFirstResult" => json!({"ok": host.complete_first_result(&s(q, "text"))}),
        "fireFirstResultTimeout" => json!({"ok": false, "error": host.fire_first_result_timeout()}),
        "playAgain" => match host.play_again(q.get("args").unwrap_or(&Value::Null), i(q, "timeoutMs")) {
            Ok(id) => json!({"ok": true, "id": id}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        "extendPlaybackResultTimeout" => json!({"ok": host.extend_playback_result_timeout(i(q, "timeoutMs"))}),
        "completePlaybackResult" => match host.complete_playback_result(q.get("event").unwrap_or(&Value::Null)) {
            Ok(v) => json!({"ok": true, "data": v["data"]}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        "firePlaybackResultTimeout" => json!({"ok": false, "error": host.fire_playback_result_timeout()}),
        "markScanDialogUsed" => {
            host.mark_scan_dialog_used();
            json!({"ok": true})
        }
        "sendUiCommand" => json!({"ok": host.send_ui_command(q.get("command").unwrap_or(&Value::Null).clone())}),
        "close" => json!({"ok": host.close()}),
        "killNow" => {
            host.kill_now();
            json!({"ok": true})
        }
        _ => json!({"ok": false, "reason": "unknownAction"}),
    };
    json!({"result": result, "state": host.to_state()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_before_first_result_extends_timeout() {
        let mut h = ServeHostRuntime::new();
        assert_eq!(h.extend_first_result_timeout(60_000), true);
        assert_eq!(h.first_result(15_000).unwrap(), SCAN_EXTENDED_TIMEOUT_MS);
        assert_eq!(h.extend_first_result_timeout(30_000), true);
        assert_eq!(h.first_result_timeout_ms, 30_000);
        assert_eq!(h.fire_first_result_timeout(), "常驻取流进程超时未返回");
        assert_eq!(h.alive, false);
    }

    #[test]
    fn play_again_serializes_and_kills_on_timeout() {
        let mut h = ServeHostRuntime::new();
        let id = h.play_again(&json!(["a", "b"]), 20_000).unwrap();
        assert_eq!(id, "play-1");
        assert_eq!(h.extend_playback_result_timeout(120_000), true);
        assert_eq!(h.playback_timeout_ms, 120_000);
        assert_eq!(h.complete_playback_result(&json!({"id": "play-0", "ok": true, "data": "x"})).is_err(), true);
        assert_eq!(h.fire_playback_result_timeout(), "常驻取流进程超时未返回");
        assert_eq!(h.alive, false);
        assert_eq!(h.play_again(&json!([]), 1000).is_err(), true);
    }

    #[test]
    fn complete_playback_result_accepts_only_active_id() {
        let mut h = ServeHostRuntime::new();
        let id = h.play_again(&json!([]), 10_000).unwrap();
        assert_eq!(h.complete_playback_result(&json!({"id": "wrong", "ok": true, "data": "x"})).is_err(), true);
        let out = h.complete_playback_result(&json!({"id": id, "ok": true, "data": "RESULT"})).unwrap();
        assert_eq!(out["data"], "RESULT");
        assert_eq!(h.active_playback_request, None);
        assert_eq!(h.complete_playback_result(&json!({"id": id, "ok": false, "data": "late"})).is_err(), true);
    }

    #[test]
    fn ui_command_swallows_write_error_and_close_is_idempotent() {
        let mut h = ServeHostRuntime::new();
        h.mark_scan_dialog_used();
        assert_eq!(h.send_ui_command(json!({"cmd": "click"})), true);
        assert_eq!(h.command_writes, 1);
        assert_eq!(h.close(), true);
        assert_eq!(h.close(), false);
        assert_eq!(h.last_command, Some(json!({"cmd": "quit"})));
        assert_eq!(h.used_scan_dialog, true);
    }
}
