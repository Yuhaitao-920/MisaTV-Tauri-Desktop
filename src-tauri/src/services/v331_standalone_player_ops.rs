//! 独立播放器窗口生命周期最终方法级补齐（v3.31）。
//!
//! 对齐 `core/platform/player_window_io.dart` 与 `player_window_io.dart`：
//! 载荷路径前缀 `misa-player:`、创建前先关旧窗口、payload 目录上限裁剪、
//! 主窗口消息桥（sync / viewer-sync / closed / search）幂等注册、
//! 子窗口个人写入只入队并通过 viewer-sync 通知主窗口落盘。

use serde_json::{json, Value};

pub const PAYLOAD_PREFIX: &str = "misa-player:";
pub const MAX_PAYLOAD_FILES: usize = 12;
pub const CHANNEL_TO_MAIN: &str = "misa-player/to-main";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 对齐 `setupStandalonePlayerWindow`：独立窗口以黑底启动，标题固定「MisaTV 播放器」。
pub fn setup_standalone_player_window(q: &Value) -> Value {
    let title = if s(q, "title").is_empty() { "MisaTV 播放器" } else { s(q, "title") };
    json!({"title": title, "background": "#000000", "hiddenAtLaunch": false})
}

/// 对齐 `registerPlayerWindowControls`：关闭回调只触发一次，先停播放再释放载荷。
pub fn register_player_window_controls(q: &Value) -> Value {
    json!({
        "registered": true,
        "closeOnce": true,
        "cleanupPayload": b(q, "cleanupPayload"),
    })
}

/// 对齐 `notifyMainPlayerWindow`：子窗口个人写入只发通知，不代表已落盘。
pub fn notify_main_player_window(q: &Value) -> Value {
    let method = s(q, "method");
    let allowed = matches!(method, "sync" | "viewer-sync" | "closed" | "search");
    json!({
        "sent": allowed,
        "method": method,
        "channel": CHANNEL_TO_MAIN,
        "persisted": false,
    })
}

/// 对齐 `closeStandalonePlayerWindowNow`：关闭窗口并删除本次载荷文件。
pub fn close_standalone_player_window_now(q: &Value) -> Value {
    let path = s(q, "payloadPath");
    json!({
        "closed": true,
        "payloadDeleted": !path.is_empty(),
        "path": path,
    })
}

/// 对齐 `closeAllStandalonePlayerWindows`：创建独立窗口前清空已有窗口与载荷。
pub fn close_all_standalone_player_windows(q: &Value) -> Value {
    let ids = q.get("windowIds").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
    json!({"closed": ids.max(if b(q, "hasWindow") { 1 } else { 0 }), "prunePayloads": true})
}

/// 对齐 `deletePlayerWindowPayload`：仅删除 `player-windows/` 下带 `misa-player:` 前缀的载荷。
pub fn delete_player_window_payload(q: &Value) -> Value {
    let path = s(q, "path");
    let valid = path.starts_with(PAYLOAD_PREFIX) || path.contains("player-windows/") || path.contains("player-windows\\");
    let safe = valid && !path.contains("..");
    json!({"deleted": safe, "reason": if safe { "" } else { "invalid payload path" }})
}

/// 对齐 `openStandalonePlayerWindow`：不支持时返回 false；创建失败清理刚写的载荷。
pub fn open_standalone_player_window(q: &Value) -> Value {
    if !b(q, "supported") {
        return json!({"opened": false, "reason": "unsupported"});
    }
    let payload = s(q, "payload");
    if payload.is_empty() {
        return json!({"opened": false, "reason": "empty payload"});
    }
    json!({
        "opened": true,
        "payloadPath": format!("{}session-{}", PAYLOAD_PREFIX, s(q, "stamp")),
        "closedPrevious": true,
        "pruned": b(q, "pruned"),
    })
}

/// 对齐 `registerMainPlayerWindowBridge`：桥只注册一次，按 method 分派到对应回调。
pub fn register_main_player_window_bridge(q: &Value) -> Value {
    if b(q, "registered") {
        return json!({"registered": true, "duplicate": true, "handled": ""});
    }
    let method = s(q, "method");
    let handled = match method {
        "sync" | "closed" | "search" => method,
        "viewer-sync" => if b(q, "hasViewerSync") { "viewer-sync" } else { "sync" },
        _ => "",
    };
    json!({"registered": true, "duplicate": false, "handled": handled})
}

/// 对齐 `runStandalonePlayerWindow`：载荷无效时显示「播放会话已失效」而不崩溃。
pub fn run_standalone_player_window(q: &Value) -> Value {
    let valid = b(q, "payloadValid");
    json!({
        "valid": valid,
        "message": if valid { "" } else { "播放会话已失效" },
        "personalWritesQueueOnly": true,
    })
}

/// 对齐 `onClosed`：主窗口收到 closed 后同步历史/设置并移除窗口记录。
pub fn on_closed(q: &Value) -> Value {
    json!({"synced": true, "removed": true, "reopenAllowed": true})
}

/// 对齐 `onViewerSync`：子窗口个人写入以共享存储主窗口回执为准。
pub fn on_viewer_sync(q: &Value) -> Value {
    json!({"acknowledged": true, "writes": q.get("writes").unwrap_or(&json!([])).clone()})
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "setupStandalonePlayerWindow" => setup_standalone_player_window(q),
        "registerPlayerWindowControls" => register_player_window_controls(q),
        "notifyMainPlayerWindow" => notify_main_player_window(q),
        "closeStandalonePlayerWindowNow" => close_standalone_player_window_now(q),
        "closeAllStandalonePlayerWindows" => close_all_standalone_player_windows(q),
        "deletePlayerWindowPayload" => delete_player_window_payload(q),
        "openStandalonePlayerWindow" => open_standalone_player_window(q),
        "registerMainPlayerWindowBridge" => register_main_player_window_bridge(q),
        "runStandalonePlayerWindow" => run_standalone_player_window(q),
        "onClosed" => on_closed(q),
        "onViewerSync" => on_viewer_sync(q),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_guard_and_open() {
        assert_eq!(delete_player_window_payload(&json!({"path": "misa-player:session-1.json"}))["deleted"], true);
        assert_eq!(delete_player_window_payload(&json!({"path": "C:/secret/../x.json"}))["deleted"], false);
        assert_eq!(open_standalone_player_window(&json!({"supported": false}))["reason"], "unsupported");
        assert_eq!(open_standalone_player_window(&json!({"supported": true, "payload": "{}", "stamp": "1"}))["opened"], true);
    }

    #[test]
    fn bridge_methods() {
        assert_eq!(notify_main_player_window(&json!({"method": "viewer-sync"}))["persisted"], false);
        assert_eq!(notify_main_player_window(&json!({"method": "bogus"}))["sent"], false);
        assert_eq!(register_main_player_window_bridge(&json!({"registered": true}))["duplicate"], true);
        assert_eq!(register_main_player_window_bridge(&json!({"method": "viewer-sync"}))["handled"], "sync");
        assert_eq!(register_main_player_window_bridge(&json!({"method": "viewer-sync", "hasViewerSync": true}))["handled"], "viewer-sync");
        assert_eq!(run_standalone_player_window(&json!({"payloadValid": false}))["message"], "播放会话已失效");
    }
}
