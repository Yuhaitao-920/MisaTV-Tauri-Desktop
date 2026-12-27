//! 对齐上游 `ui/widgets/sleep_timer_sheet.dart`：6 档预设、播完当前视频、
//! 关闭、活动说明与播放器顶栏徽章。纯决策，不持有播放器。
use serde_json::{json, Value};

pub const PRESETS_MINUTES: [i64; 6] = [15, 30, 45, 60, 90, 120];

pub fn preset_label(minutes: i64) -> String {
    if minutes < 60 {
        return format!("{minutes} 分钟");
    }
    let hours = minutes / 60;
    let rest = minutes % 60;
    if rest == 0 {
        format!("{hours} 小时")
    } else {
        format!("{hours} 小时 {rest} 分")
    }
}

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

fn active(state: &Value) -> bool {
    state
        .get("mode")
        .and_then(Value::as_str)
        .map(|m| !m.is_empty())
        .unwrap_or(false)
}

fn remaining_ms(state: &Value, now_ms: i64) -> Option<i64> {
    let deadline = state.get("deadlineMs").and_then(Value::as_i64)?;
    Some((deadline - now_ms).max(0))
}

pub fn active_label(state: &Value, now_ms: i64) -> String {
    if !active(state) {
        return "到点自动暂停播放，适合躺着看片时使用。".to_string();
    }
    if state.get("mode").and_then(Value::as_str) == Some("endOfVideo") {
        return "当前设置：播完这一集后暂停，不会自动连播。".to_string();
    }
    match remaining_ms(state, now_ms) {
        Some(rem) => format!("剩余 {}，到点自动暂停。", format_duration(rem)),
        None => "定时器已启用。".to_string(),
    }
}

pub fn badge(state: &Value, now_ms: i64) -> String {
    if !active(state) {
        return String::new();
    }
    if state.get("mode").and_then(Value::as_str) == Some("endOfVideo") {
        return "本集播完".to_string();
    }
    match remaining_ms(state, now_ms) {
        Some(rem) => format!("剩余 {}", format_duration(rem)),
        None => String::new(),
    }
}

pub fn sheet(q: &Value) -> Value {
    let empty = json!({});
    let current = q.get("current").unwrap_or(&empty);
    let now_ms = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    let presets: Vec<Value> = PRESETS_MINUTES
        .iter()
        .map(|m| json!({ "minutes": m, "durationMs": m * 60_000, "label": preset_label(*m) }))
        .collect();
    json!({
        "title": "睡眠定时",
        "active": active(current),
        "description": active_label(current, now_ms),
        "badge": badge(current, now_ms),
        "remainingMs": remaining_ms(current, now_ms),
        "showCancel": active(current),
        "presets": presets,
        "endOfVideoLabel": "播完当前视频后暂停（不连播）",
        "endOfVideoNote": "「播完当前视频」会跳过自动连播，等你自己决定看下一集。",
        "cancelLabel": "关闭",
    })
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("sheet") {
        "v368Badge" => json!({ "badge": super::v368_production_algorithm_batch_ops::sleep_timer_badge(
            q.get("state").unwrap_or(&json!({})),
            q.get("nowMs").and_then(Value::as_i64).unwrap_or(0),
        ) }),
        "badge" => json!({ "badge": badge(q.get("current").unwrap_or(&json!({})), q.get("nowMs").and_then(Value::as_i64).unwrap_or(0)) }),
        "activeLabel" => json!({ "label": active_label(q.get("current").unwrap_or(&json!({})), q.get("nowMs").and_then(Value::as_i64).unwrap_or(0)) }),
        "presetLabel" => json!({ "label": preset_label(q.get("minutes").and_then(Value::as_i64).unwrap_or(0)) }),
        _ => sheet(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_match_upstream() {
        assert_eq!(PRESETS_MINUTES, [15, 30, 45, 60, 90, 120]);
        assert_eq!(preset_label(45), "45 分钟");
        assert_eq!(preset_label(60), "1 小时");
        assert_eq!(preset_label(90), "1 小时 30 分");
        assert_eq!(preset_label(120), "2 小时");
    }

    #[test]
    fn badge_and_active_label() {
        let off = json!({"mode": null, "deadlineMs": null});
        assert_eq!(badge(&off, 0), "");
        let d = json!({"mode": "duration", "deadlineMs": 1_770_000});
        assert_eq!(badge(&d, 0), "剩余 29:30");
        assert!(active_label(&d, 0).contains("29:30"));
        let eov = json!({"mode": "endOfVideo", "deadlineMs": null});
        assert_eq!(badge(&eov, 999), "本集播完");
        assert!(active_label(&eov, 0).contains("不会自动连播"));
    }

    #[test]
    fn sheet_contains_six_presets_and_cancel_when_active() {
        let r = sheet(&json!({"current": {"mode": "duration", "deadlineMs": 600_000}, "nowMs": 0}));
        assert_eq!(r["presets"].as_array().unwrap().len(), 6);
        assert_eq!(r["showCancel"], true);
        assert_eq!(r["badge"], "剩余 10:00");
    }
}
