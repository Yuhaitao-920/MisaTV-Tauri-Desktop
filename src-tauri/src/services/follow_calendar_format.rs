//! 追剧日历日期与档位格式化（对齐上游 `services/follow_center/follow_calendar.dart`）。

use serde_json::{json, Value};

/// 已上线 / 预计上线 / 待上线三档。
pub fn schedule_bucket(available: bool, estimated: bool) -> &'static str {
    if available {
        "available"
    } else if estimated {
        "estimated"
    } else {
        "upcoming"
    }
}

pub fn bucket_label(bucket: &str) -> &'static str {
    match bucket {
        "available" => "已上线",
        "estimated" => "预计上线",
        "upcoming" => "待上线",
        _ => "待上线",
    }
}

/// `M月D日`（上游按本地日历日期）。
pub fn format_follow_month_day(epoch_ms: i64, utc_offset_minutes: i64) -> String {
    let (y, m, d) = local_ymd(epoch_ms, utc_offset_minutes);
    format!("{m}月{d}日")
}

/// 周一 … 周日。
pub fn format_follow_weekday(epoch_ms: i64, utc_offset_minutes: i64) -> String {
    const LABELS: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
    let days = (epoch_ms + utc_offset_minutes * 60_000).div_euclid(86_400_000);
    // 1970-01-01 是周四（索引 3）。
    let idx = (days + 3).rem_euclid(7) as usize;
    LABELS[idx].to_string()
}

/// 本地日历日键 `YYYY-MM-DD`（按给定 UTC 偏移）。
pub fn day_key(epoch_ms: i64, utc_offset_minutes: i64) -> String {
    let (y, m, d) = local_ymd(epoch_ms, utc_offset_minutes);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn local_ymd(epoch_ms: i64, utc_offset_minutes: i64) -> (i64, i64, i64) {
    const DAY_MS: i64 = 86_400_000;
    let local = epoch_ms + utc_offset_minutes * 60_000;
    let days = local.div_euclid(DAY_MS);
    let rem = local.rem_euclid(DAY_MS);
    // Howard Hinnant civil_from_days
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let _ = rem;
    (y, m, d)
}

pub fn handle(q: &Value) -> Value {
    let epoch_ms = q.get("epochMs").and_then(Value::as_i64).unwrap_or(0);
    let offset = q.get("utcOffsetMinutes").and_then(Value::as_i64).unwrap_or(0);
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "v368WeekRange" => json!({ "text": super::v368_production_algorithm_batch_ops::format_follow_week_range(
            &q.get("start").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect::<Vec<i64>>()).unwrap_or_default(),
            &q.get("end").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect::<Vec<i64>>()).unwrap_or_default(),
        ) }),
        "v368Duration" => json!({ "text": super::v368_production_algorithm_batch_ops::format_follow_duration(
            q.get("ms").and_then(Value::as_i64).unwrap_or(0),
        ) }),
        "formatMonthDay" => json!({ "text": format_follow_month_day(epoch_ms, offset) }),
        "formatWeekday" => json!({ "text": format_follow_weekday(epoch_ms, offset) }),
        "scheduleBucket" => json!({
            "bucket": schedule_bucket(
                q.get("available").and_then(Value::as_bool).unwrap_or(false),
                q.get("estimated").and_then(Value::as_bool).unwrap_or(false),
            ),
        }),
        "bucketLabel" => json!({ "label": bucket_label(q.get("bucket").and_then(Value::as_str).unwrap_or("")) }),
        "dayKey" => json!({ "key": day_key(epoch_ms, offset) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_dates_and_weekday() {
        // 2026-12-24 00:00 UTC+8 = 2026-12-23 16:00 UTC
        let ms = 1798041600 * 1000;
        assert_eq!(format_follow_month_day(ms, 480), "12月24日");
        assert_eq!(format_follow_weekday(ms, 480), "周四");
        assert_eq!(day_key(ms, 480), "2026-12-24");
    }

    #[test]
    fn buckets() {
        assert_eq!(schedule_bucket(true, false), "available");
        assert_eq!(bucket_label(schedule_bucket(false, true)), "预计上线");
        assert_eq!(bucket_label(schedule_bucket(false, false)), "待上线");
    }
}
