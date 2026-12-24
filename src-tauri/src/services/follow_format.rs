//! 追剧中心格式化助手（对齐上游 `lib/ui/widgets/follow_center/follow_format.dart`
//! 与 `services/follow_center/follow_calendar.dart`）。

use serde_json::{json, Value};

const WEEKDAYS: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

pub fn format_duration(milliseconds: i64) -> String {
    if milliseconds <= 0 {
        return "00:00".into();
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

pub fn progress_percent(position_ms: i64, duration_ms: i64) -> i64 {
    if duration_ms <= 0 || position_ms <= 0 {
        return 0;
    }
    let pct = ((position_ms as f64 / duration_ms as f64) * 100.0).round() as i64;
    pct.clamp(0, 100)
}

/// 把带时区偏移的毫秒时间戳拆成本地 civil 日期与时间。
pub fn local_parts(epoch_ms: i64, tz_offset_minutes: i64) -> (i64, u32, u32, u32, u32, u32, u32) {
    let local_sec = epoch_ms.div_euclid(1000) + tz_offset_minutes * 60;
    let days = local_sec.div_euclid(86400);
    let rem = local_sec.rem_euclid(86400);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    let weekday = ((days + 3).rem_euclid(7) + 1) as u32;
    (
        y,
        m,
        d,
        weekday,
        (rem / 3600) as u32,
        ((rem / 60) % 60) as u32,
        (rem % 60) as u32,
    )
}

pub fn format_clock(epoch_ms: i64, tz_offset_minutes: i64) -> String {
    let (_, _, _, _, h, m, _) = local_parts(epoch_ms, tz_offset_minutes);
    format!("{h:02}:{m:02}")
}

pub fn format_month_day(epoch_ms: i64, tz_offset_minutes: i64) -> String {
    let (_, _, month, _, _, _, _) = local_parts(epoch_ms, tz_offset_minutes);
    let (_, _, day, _, _, _, _) = local_parts(epoch_ms, tz_offset_minutes);
    format!("{month}月{day}日")
}

pub fn format_weekday(epoch_ms: i64, tz_offset_minutes: i64) -> &'static str {
    let (_, _, _, weekday, _, _, _) = local_parts(epoch_ms, tz_offset_minutes);
    WEEKDAYS[(weekday - 1) as usize]
}

pub fn format_day_title(epoch_ms: i64, tz_offset_minutes: i64) -> String {
    format!(
        "{} {}",
        format_month_day(epoch_ms, tz_offset_minutes),
        format_weekday(epoch_ms, tz_offset_minutes)
    )
}

pub fn format_week_range(start_ms: i64, end_ms: i64, tz_offset_minutes: i64) -> String {
    let s = local_parts(start_ms, tz_offset_minutes);
    let e = local_parts(end_ms, tz_offset_minutes);
    if s.0 != e.0 {
        format!("{}年{}月{}日 – {}年{}月{}日", s.0, s.1, s.2, e.0, e.1, e.2)
    } else {
        format!("{}月{}日 – {}月{}日", s.1, s.2, e.1, e.2)
    }
}

pub fn day_key(epoch_ms: i64, tz_offset_minutes: i64) -> i64 {
    let (y, m, d, _, _, _, _) = local_parts(epoch_ms, tz_offset_minutes);
    y * 10000 + m as i64 * 100 + d as i64
}

pub fn handle(q: &Value) -> Value {
    let ms = q.get("epochMs").and_then(Value::as_i64).unwrap_or(0);
    let tz = q.get("tzOffsetMinutes").and_then(Value::as_i64).unwrap_or(0);
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "duration" => json!(format_duration(ms)),
        "progressPercent" => json!(progress_percent(
            ms,
            q.get("durationMs").and_then(Value::as_i64).unwrap_or(0)
        )),
        "clock" => json!(format_clock(ms, tz)),
        "dayTitle" => json!(format_day_title(ms, tz)),
        "weekRange" => json!(format_week_range(
            ms,
            q.get("endMs").and_then(Value::as_i64).unwrap_or(ms),
            tz
        )),
        "dayKey" => json!(day_key(ms, tz)),
        _ => json!({ "error": "unknown follow_format action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_and_percent() {
        assert_eq!(format_duration(0), "00:00");
        assert_eq!(format_duration(65_000), "01:05");
        assert_eq!(format_duration(3_661_000), "1:01:01");
        assert_eq!(progress_percent(50, 100), 50);
        assert_eq!(progress_percent(200, 100), 100);
        assert_eq!(progress_percent(-1, 100), 0);
        assert_eq!(progress_percent(50, 0), 0);
    }

    #[test]
    fn local_date_and_weekday() {
        // 1970-01-01 00:00 UTC 是周四
        assert_eq!(format_day_title(0, 0), "1月1日 周四");
        assert_eq!(format_clock(0, 0), "00:00");
        assert_eq!(day_key(0, 0), 19700101);
        assert_eq!(format_day_title(0, 480), "1月1日 周四"); // 08:00 同日
    }

    #[test]
    fn week_range_year_boundary() {
        let a = 1704067200000; // 2024-01-01 UTC
        let b = 1706745600000; // 2024-02-01 UTC
        assert_eq!(format_week_range(a, b, 0), "1月1日 – 2月1日");
        let c = 1735689600000; // 2025-01-01 UTC
        assert!(format_week_range(a, c, 0).starts_with("2024年1月1日 – 2025年"));
    }
}
