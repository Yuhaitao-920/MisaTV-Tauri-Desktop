//! 追剧分组名归一化、重名检测与追剧时长/日历格式化
//! （对齐上游 `services/follow_center/follow_book.dart` 与 `ui/widgets/follow_center/follow_format.dart`）。

use serde_json::{json, Value};

pub fn normalize_follow_group_name(raw: &str) -> String {
    raw.trim().split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn follow_group_name_key(raw: &str) -> String {
    normalize_follow_group_name(raw).to_lowercase()
}

/// 分组名校验：非空、长度 ≤ 40、不含路径分隔符与控制字符。
pub fn validate_follow_group_name(raw: &str) -> Result<String, String> {
    let name = normalize_follow_group_name(raw);
    if name.is_empty() {
        return Err("分组名称不能为空".to_string());
    }
    if name.chars().count() > 40 {
        return Err("分组名称不能超过 40 个字符".to_string());
    }
    if name.contains(['/', '\\', '\0']) || name.chars().any(|c| c.is_control()) {
        return Err("分组名称不能包含路径分隔符或控制字符".to_string());
    }
    Ok(name)
}

/// 毫秒 → `mm:ss` / `h:mm:ss`。
pub fn format_follow_duration(milliseconds: i64) -> String {
    if milliseconds <= 0 {
        return "00:00".to_string();
    }
    let total = milliseconds / 1000;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

pub fn follow_progress_percent(position_ms: i64, duration_ms: i64) -> i64 {
    if duration_ms <= 0 || position_ms <= 0 {
        return 0;
    }
    ((position_ms as f64 / duration_ms as f64) * 100.0)
        .round()
        .clamp(0.0, 100.0) as i64
}

pub fn format_follow_clock(hour: u32, minute: u32) -> String {
    format!("{hour:02}:{minute:02}")
}

pub fn follow_day_key(year: i32, month: u32, day: u32) -> i32 {
    year * 10000 + month as i32 * 100 + day as i32
}

pub fn handle(args: &Value) -> Value {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("");
    let raw = args.get("raw").and_then(Value::as_str).unwrap_or("");
    match action {
        "normalize" => json!({ "name": normalize_follow_group_name(raw) }),
        "key" => json!({ "key": follow_group_name_key(raw) }),
        "validate" => match validate_follow_group_name(raw) {
            Ok(name) => json!({ "ok": true, "name": name, "error": "" }),
            Err(err) => json!({ "ok": false, "name": "", "error": err }),
        },
        "duration" => json!({
            "label": format_follow_duration(args.get("ms").and_then(Value::as_i64).unwrap_or(0))
        }),
        "progressPercent" => json!({
            "percent": follow_progress_percent(
                args.get("positionMs").and_then(Value::as_i64).unwrap_or(0),
                args.get("durationMs").and_then(Value::as_i64).unwrap_or(0),
            )
        }),
        "dayKey" => json!({
            "key": follow_day_key(
                args.get("year").and_then(Value::as_i64).unwrap_or(0) as i32,
                args.get("month").and_then(Value::as_u64).unwrap_or(0) as u32,
                args.get("day").and_then(Value::as_u64).unwrap_or(0) as u32,
            )
        }),
        _ => json!({ "clock": format_follow_clock(0, 0) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_validates_group_names() {
        assert_eq!(normalize_follow_group_name("  美剧  \t  追更  "), "美剧 追更");
        assert_eq!(follow_group_name_key("美剧 追更"), "美剧 追更");
        assert_eq!(follow_group_name_key("ABC"), "abc");
        assert!(validate_follow_group_name("  " ).is_err());
        assert!(validate_follow_group_name("a/b").is_err());
        assert_eq!(validate_follow_group_name(" 追更 ").unwrap(), "追更");
    }

    #[test]
    fn formats_duration_and_progress() {
        assert_eq!(format_follow_duration(0), "00:00");
        assert_eq!(format_follow_duration(95_000), "01:35");
        assert_eq!(format_follow_duration(3_661_000), "1:01:01");
        assert_eq!(follow_progress_percent(30, 100), 30);
        assert_eq!(follow_progress_percent(200, 100), 100);
        assert_eq!(follow_progress_percent(10, 0), 0);
        assert_eq!(follow_day_key(2026, 12, 24), 20261224);
    }
}
