//! 对齐上游 `lib/services/playback/tv_assist_action_router.dart` 播放推送起播回报约定。
//!
//! 四态（payload.pushStatus）：
//! - `received`：手机提交，电视等待本机确认（响应 result=pending）
//! - `opening`：电视已确认并交给播放器打开，尚未起播（回执 result=accepted）
//! - `started`：播放器真正起播（回执 result=applied, ok=true）
//! - `failed`：打开/起播失败（回执 result=rejected, ok=false，脱敏 failureCode）
//!
//! 本模块做纯状态机，等待表由调用方持有（JSON 传入/返回），便于单测与桌面端复用。

use serde_json::{json, Map, Value};

pub const RECEIVED: &str = "received";
pub const OPENING: &str = "opening";
pub const STARTED: &str = "started";
pub const FAILED: &str = "failed";

fn wait_entry(status: &str, failure_code: &str, message: &str) -> Value {
    json!({ "status": status, "failureCode": failure_code, "message": message })
}

/// 登记等待：同一 requestId 重复登记复用同一等待，不重复执行。
pub fn begin_push_wait(waits: &Map<String, Value>, active_id: &str, request_id: &str) -> Value {
    let key = request_id.trim();
    if key.is_empty() {
        return json!({
            "waits": waits,
            "activeId": active_id,
            "signal": wait_entry(FAILED, "invalidRequest", ""),
            "created": false,
        });
    }
    let mut next = waits.clone();
    let created = !next.contains_key(key);
    if created {
        next.insert(key.to_string(), wait_entry(RECEIVED, "", ""));
    }
    json!({
        "waits": next,
        "activeId": key,
        "signal": next.get(key).cloned().unwrap_or(Value::Null),
        "created": created,
    })
}

/// 电视确认并交给播放器打开：仅 `received` 可推进到 `opening`。
pub fn mark_opening(waits: &Map<String, Value>, active_id: &str, request_id: &str) -> Value {
    let key = resolve_key(waits, active_id, Some(request_id));
    let mut next = waits.clone();
    let Some(k) = key else {
        return json!({ "waits": next, "activeId": active_id, "hit": false, "status": Value::Null });
    };
    let entry = next.get(&k).cloned().unwrap_or(Value::Null);
    if entry.get("status").and_then(Value::as_str) == Some(RECEIVED) {
        next.insert(k.clone(), wait_entry(OPENING, "", ""));
    }
    let status = next.get(&k).and_then(|e| e.get("status")).cloned().unwrap_or(Value::Null);
    json!({ "waits": next, "activeId": active_id, "hit": true, "status": status })
}

/// 播放器上报起播/失败；空 requestId 作用于最近一次等待起播的推送。
/// 已结束（started/failed）的等待不重复覆盖。
pub fn report_push_signal(
    waits: &Map<String, Value>,
    active_id: &str,
    request_id: Option<&str>,
    started: bool,
    failure_code: &str,
    message: &str,
) -> Value {
    let key = resolve_key(waits, active_id, request_id);
    let mut next = waits.clone();
    let Some(k) = key else {
        return json!({ "waits": next, "activeId": active_id, "hit": false, "signal": Value::Null });
    };
    let current = next.get(&k).and_then(|e| e.get("status")).and_then(Value::as_str).unwrap_or("");
    if current == STARTED || current == FAILED {
        return json!({
            "waits": next,
            "activeId": active_id,
            "hit": true,
            "signal": next.get(&k).cloned().unwrap_or(Value::Null),
        });
    }
    let updated = if started {
        wait_entry(STARTED, "", "")
    } else {
        wait_entry(FAILED, if failure_code.is_empty() { "playerFailed" } else { failure_code }, message)
    };
    next.insert(k.clone(), updated.clone());
    let next_active = if active_id == k {
        next.keys().last().cloned().unwrap_or_default()
    } else {
        active_id.to_string()
    };
    json!({ "waits": next, "activeId": next_active, "hit": true, "signal": updated })
}

fn resolve_key(waits: &Map<String, Value>, active_id: &str, request_id: Option<&str>) -> Option<String> {
    let explicit = request_id.unwrap_or("").trim();
    if !explicit.is_empty() {
        return waits.contains_key(explicit).then(|| explicit.to_string());
    }
    if !active_id.is_empty() && waits.contains_key(active_id) {
        return Some(active_id.to_string());
    }
    waits.keys().last().cloned()
}

/// 根据回执状态生成桌面端展示文案（不含地址/标题/令牌）。
pub fn receipt_text(status: &str, failure_code: &str) -> String {
    match status {
        RECEIVED => "已接收，等待电视确认".into(),
        OPENING => "已接收，正在打开播放器".into(),
        STARTED => "已开始播放".into(),
        FAILED => match failure_code {
            "openFailed" => "打开失败".into(),
            "timeout" => "起播超时".into(),
            "invalidRequest" => "请求无效".into(),
            _ => "播放失败".into(),
        },
        _ => "状态未知".into(),
    }
}

pub fn handle(args: &Value) -> Value {
    let waits = args
        .get("waits")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let active_id = args.get("activeId").and_then(Value::as_str).unwrap_or("");
    let request_id = args.get("requestId").and_then(Value::as_str);
    match args.get("action").and_then(Value::as_str).unwrap_or("begin") {
        "opening" => mark_opening(&waits, active_id, request_id.unwrap_or("")),
        "started" => report_push_signal(&waits, active_id, request_id, true, "", ""),
        "failed" => report_push_signal(
            &waits,
            active_id,
            request_id,
            false,
            args.get("failureCode").and_then(Value::as_str).unwrap_or(""),
            args.get("message").and_then(Value::as_str).unwrap_or(""),
        ),
        "text" => json!({
            "text": receipt_text(
                args.get("status").and_then(Value::as_str).unwrap_or(""),
                args.get("failureCode").and_then(Value::as_str).unwrap_or(""),
            )
        }),
        _ => begin_push_wait(&waits, active_id, request_id.unwrap_or("")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_state_lifecycle() {
        let mut waits = Map::new();
        let r = begin_push_wait(&waits, "", "req-1");
        assert_eq!(r["created"], true);
        waits = r["waits"].as_object().unwrap().clone();
        assert_eq!(waits["req-1"]["status"], RECEIVED);
        // 重复登记复用同一等待
        let r = begin_push_wait(&waits, "req-1", "req-1");
        assert_eq!(r["created"], false);
        waits = r["waits"].as_object().unwrap().clone();
        let r = mark_opening(&waits, "req-1", "");
        assert_eq!(r["status"], OPENING);
        waits = r["waits"].as_object().unwrap().clone();
        let r = report_push_signal(&waits, "req-1", None, true, "", "");
        assert_eq!(r["signal"]["status"], STARTED);
        // 已起播后再报失败不覆盖
        waits = r["waits"].as_object().unwrap().clone();
        let r = report_push_signal(&waits, "req-1", None, false, "openFailed", "");
        assert_eq!(r["signal"]["status"], STARTED);
    }

    #[test]
    fn invalid_request_returns_failed_signal() {
        let r = begin_push_wait(&Map::new(), "", "  ");
        assert_eq!(r["signal"]["failureCode"], "invalidRequest");
    }

    #[test]
    fn receipt_texts_are_redacted() {
        assert_eq!(receipt_text(OPENING, ""), "已接收，正在打开播放器");
        assert_eq!(receipt_text(FAILED, "timeout"), "起播超时");
        assert_eq!(receipt_text(FAILED, "https://secret"), "播放失败");
    }
}
