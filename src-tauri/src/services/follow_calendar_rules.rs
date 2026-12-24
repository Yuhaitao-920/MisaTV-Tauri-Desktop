//! 追剧中心周历规则（对齐上游 `services/follow_center/follow_calendar.dart`）。
//!
//! - 只接受可信正片（regular && trusted && 非空 id），同集跨线路合并可用/已看/首个可信日期；
//! - 排期桶分「已上线 / 预计 / 待上线」，检测事件按**本地检测日**单列，绝不伪造播出日期；
//! - 无可用排期的工作归入「暂无排期」（unscheduledWorks），只报未看可信集数，不猜日期；
//! - 周历按本地周一到周日 + weekOffset 计算，dayFor 用 `yyyyMMdd` 键定位。

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::follow_format::local_parts;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn bf(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 本地 civil 日期 → `yyyyMMdd`。
pub fn day_key(y: i64, m: u32, d: u32) -> i64 {
    y * 10000 + m as i64 * 100 + d as i64
}

/// 由 epoch_ms + 时区偏移取本地日期键与当天 00:00 的 epoch_ms。
pub fn local_day(epoch_ms: i64, tz_offset_minutes: i64) -> (i64, i64) {
    let (y, m, d, _, _, _, _) = local_parts(epoch_ms, tz_offset_minutes);
    let key = day_key(y, m, d);
    let local_ms = epoch_ms + tz_offset_minutes * 60_000;
    let day_start_local = local_ms.div_euclid(86_400_000) * 86_400_000;
    (key, day_start_local - tz_offset_minutes * 60_000)
}

/// 给日期键加天数（纯 civil 运算，避免平台时区库差异）。
pub fn add_days(y: i64, m: u32, d: u32, days: i64) -> (i64, u32, u32) {
    let days_from_civil = |yy: i64, mm: u32, dd: u32| -> i64 {
        let y = yy - if mm <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = if mm > 2 { mm - 3 } else { mm + 9 } as i64;
        let doy = (153 * mp + 2) / 5 + dd as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    };
    let civil_from_days = |z: i64| -> (i64, u32, u32) {
        let z = z + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = (z - era * 146097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
        (if m <= 2 { y + 1 } else { y }, m, d)
    };
    civil_from_days(days_from_civil(y, m, d) + days)
}

pub fn bucket_label(bucket: &str) -> &'static str {
    match bucket {
        "available" => "已上线",
        "estimated" => "预计",
        "upcoming" => "待上线",
        _ => "",
    }
}

/// 同集跨线路去重：合并 available、watched 证据与首个可信日期。
fn dedupe_trusted_regular(episodes: &[Value]) -> Vec<Value> {
    let mut groups: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for ep in episodes {
        if !bf(ep, "regular") || !bf(ep, "trusted") {
            continue;
        }
        let id = s(ep, "id").trim().to_string();
        if id.is_empty() {
            continue;
        }
        groups.entry(id).or_default().push(ep.clone());
    }
    let mut out = Vec::new();
    for (id, group) in groups {
        if group.len() == 1 {
            out.push(group[0].clone());
            continue;
        }
        let first = &group[0];
        let available = group.iter().any(|e| bf(e, "available"));
        let watched = if group.iter().any(|e| bf(e, "watched")) {
            Some(true)
        } else if group.iter().any(|e| e.get("watched").and_then(Value::as_bool) == Some(false)) {
            Some(false)
        } else {
            None
        };
        let with_date = group
            .iter()
            .find(|e| i64f(e, "scheduledAt") > 0)
            .unwrap_or(first);
        let mut merged = first.clone();
        merged["id"] = json!(id);
        merged["available"] = json!(available);
        match watched {
            Some(w) => {
                merged["watched"] = json!(w);
            }
            None => {
                merged.as_object_mut().map(|m| m.remove("watched"));
            }
        }
        merged["scheduledAt"] = with_date["scheduledAt"].clone();
        merged["estimated"] = with_date["estimated"].clone();
        out.push(merged);
    }
    out
}

fn entry_cmp(a: &Value, b: &Value) -> std::cmp::Ordering {
    let t = i64f(a, "scheduledLocalMs")
        .cmp(&i64f(b, "scheduledLocalMs"))
        .then_with(|| s(a, "workTitle").cmp(s(b, "workTitle")));
    if t != std::cmp::Ordering::Equal {
        return t;
    }
    let oa = a.get("order").and_then(Value::as_i64);
    let ob = b.get("order").and_then(Value::as_i64);
    match (oa, ob) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
    .then_with(|| s(a, "episodeId").cmp(s(b, "episodeId")))
    .then_with(|| s(a, "workId").cmp(s(b, "workId")))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "bucketLabel" => json!({ "label": bucket_label(s(q, "bucket")) }),
        "dayFor" => {
            let (y, m, d, wd, _, _, _) = local_parts(i64f(q, "dateMs"), i64f(q, "tzOffsetMinutes"));
            let key = day_key(y, m, d);
            let days = q.get("days").and_then(Value::as_array).cloned().unwrap_or_default();
            let found = days.iter().find(|day| i64f(day, "dayKey") == key).cloned();
            json!({ "dayKey": key, "weekdayIndex": wd.saturating_sub(1), "day": found })
        }
        "build" => {
            let now_ms = i64f(q, "nowMs");
            let tz = i64f(q, "tzOffsetMinutes");
            let week_offset = i64f(q, "weekOffset");
            let (today_key, today_start) = local_day(now_ms, tz);
            let (ty, tm, td, twd, _, _, _) = local_parts(today_start, tz);
            let monday_delta = -((twd as i64) - 1) + week_offset * 7;
            let (sy, sm, sd) = add_days(ty, tm, td, monday_delta);
            let (ey, em, ed) = add_days(sy, sm, sd, 6);
            let (_, week_start_ms) = local_day(
                // 构造 weekStart 00:00 UTC 近似值后再减去时区偏移
                (sy * 400 * 365 + sm as i64 * 31 + sd as i64) * 86_400_000,
                0,
            );
            let _ = week_start_ms;
            // 用 civil 天数差直接算本地午夜的 epoch_ms（不依赖本地时区 DB）
            let days_from_civil = |yy: i64, mm: u32, dd: u32| -> i64 {
                let y = yy - if mm <= 2 { 1 } else { 0 };
                let era = if y >= 0 { y } else { y - 399 } / 400;
                let yoe = y - era * 400;
                let mp = if mm > 2 { mm - 3 } else { mm + 9 } as i64;
                let doy = (153 * mp + 2) / 5 + dd as i64 - 1;
                let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
                era * 146097 + doe - 719468
            };
            let week_start_ms = (days_from_civil(sy, sm, sd) * 86_400_000) - tz * 60_000;
            let week_end_exclusive_ms = week_start_ms + 7 * 86_400_000;

            let book = q.get("book").unwrap_or(&Value::Null);
            let update_events = book
                .get("updateEvents")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let event_for = |work_id: &str, ep_id: &str| -> bool {
                update_events.iter().any(|e| {
                    s(e, "workId") == work_id && s(e, "episodeId") == ep_id
                })
            };

            let mut by_day: BTreeMap<i64, Vec<Value>> = BTreeMap::new();
            let mut unscheduled = Vec::new();
            let works = q.get("works").and_then(Value::as_array).cloned().unwrap_or_default();
            for work in &works {
                let work_id = s(work, "id");
                let work_title = s(work, "title");
                let episodes = work
                    .get("episodes")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let trusted = dedupe_trusted_regular(&episodes);
                if trusted.is_empty() {
                    unscheduled.push(json!({
                        "workId": work_id, "title": work_title,
                        "hasTrustedEpisodes": false,
                        "undatedTotalCount": 0, "undatedUnwatchedCount": 0,
                    }));
                    continue;
                }
                let mut undated_total = 0;
                let mut undated_unwatched = 0;
                for ep in trusted {
                    let sched = i64f(&ep, "scheduledAt");
                    let ep_id = s(&ep, "id");
                    if sched <= 0 {
                        undated_total += 1;
                        if !bf(&ep, "watched") {
                            undated_unwatched += 1;
                        }
                        continue;
                    }
                    let (dk, _) = local_day(sched, tz);
                    let bucket = if bf(&ep, "available") {
                        "available"
                    } else if bf(&ep, "estimated") {
                        "estimated"
                    } else {
                        "upcoming"
                    };
                    let mut entry = ep.clone();
                    entry["scheduledLocalMs"] = json!(sched + tz * 60_000);
                    entry["dayKey"] = json!(dk);
                    entry["bucket"] = json!(bucket);
                    entry["bucketLabel"] = json!(bucket_label(bucket));
                    entry["workId"] = json!(work_id);
                    entry["workTitle"] = json!(work_title);
                    entry["episodeId"] = json!(ep_id);
                    entry["isNew"] = json!(event_for(work_id, &ep_id));
                    entry["watched"] = json!(bf(&ep, "watched"));
                    by_day.entry(dk).or_default().push(entry);
                }
                if undated_total > 0 && undated_unwatched > 0 {
                    unscheduled.push(json!({
                        "workId": work_id, "title": work_title,
                        "hasTrustedEpisodes": true,
                        "undatedTotalCount": undated_total,
                        "undatedUnwatchedCount": undated_unwatched,
                    }));
                }
            }
            for list in by_day.values_mut() {
                list.sort_by(entry_cmp);
            }
            let mut detected_by_day: BTreeMap<i64, Vec<Value>> = BTreeMap::new();
            for ev in &update_events {
                let detected = i64f(ev, "detectedAt");
                if detected <= 0 {
                    continue;
                }
                let (dk, _) = local_day(detected, tz);
                detected_by_day.entry(dk).or_default().push(ev.clone());
            }
            let mut days_out = Vec::new();
            let mut week_entries = Vec::new();
            let mut detected_week = Vec::new();
            for i in 0..7 {
                let (yy, mm, dd) = add_days(sy, sm, sd, i);
                let dk = day_key(yy, mm, dd);
                let entries = by_day.get(&dk).cloned().unwrap_or_default();
                let detected = detected_by_day.get(&dk).cloned().unwrap_or_default();
                week_entries.extend(entries.iter().cloned());
                detected_week.extend(detected.iter().cloned());
                days_out.push(json!({
                    "dayKey": dk, "entries": entries, "detectedEvents": detected,
                }));
            }
            let today_entries = by_day.remove(&today_key).unwrap_or_default();
            let today_updates: Vec<Value> = today_entries
                .iter()
                .filter(|e| s(e, "bucket") == "available")
                .cloned()
                .collect();
            let today_unwatched: Vec<Value> = today_updates
                .iter()
                .filter(|e| !bf(e, "watched"))
                .cloned()
                .collect();
            let today_estimated: Vec<Value> = today_entries
                .iter()
                .filter(|e| s(e, "bucket") != "available")
                .cloned()
                .collect();
            let new_events: Vec<Value> = update_events
                .iter()
                .filter(|e| {
                    let effective = {
                        let sc = i64f(e, "scheduledAt");
                        if sc > 0 { sc } else { i64f(e, "detectedAt") }
                    };
                    effective >= week_start_ms && effective < week_end_exclusive_ms
                })
                .cloned()
                .collect();
            json!({
                "weekStartDayKey": day_key(sy, sm, sd),
                "weekEndDayKey": day_key(ey, em, ed),
                "weekOffset": week_offset,
                "days": days_out,
                "todayEntries": today_entries,
                "todayUpdates": today_updates,
                "todayUnwatched": today_unwatched,
                "todayEstimated": today_estimated,
                "weekEntries": week_entries,
                "unscheduledWorks": unscheduled,
                "newEventsThisWeek": new_events,
                "detectedEventsThisWeek": detected_week,
            })
        }
        _ => json!({ "error": "unknown follow_calendar_rules action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn schedule_buckets_and_detection_separate() {
        // 2026-12-24 10:00 +08:00（周四），±1h 仍属同一本地日
        let now_ms = 1798077600000i64;
        let q = json!({
            "action": "build", "nowMs": now_ms, "tzOffsetMinutes": 480, "weekOffset": 0,
            "works": [{
                "id": "w1", "title": "测试剧",
                "episodes": [
                    {"id": "e1", "regular": true, "trusted": true, "available": true, "watched": false, "scheduledAt": now_ms - 3600000, "estimated": false},
                    {"id": "e2", "regular": true, "trusted": true, "available": false, "watched": false, "scheduledAt": now_ms + 3600000, "estimated": true},
                    {"id": "e3", "regular": true, "trusted": true, "available": false, "watched": false, "scheduledAt": 0, "estimated": false}
                ]
            }],
            "book": {"updateEvents": [{"workId": "w1", "episodeId": "e1", "detectedAt": now_ms - 3600000, "scheduledAt": now_ms - 3600000}]}
        });
        let r = handle(&q);
        assert_eq!(r["todayUpdates"].as_array().unwrap().len(), 1);
        assert_eq!(r["todayUpdates"][0]["bucket"], "available");
        assert_eq!(r["todayEstimated"].as_array().unwrap().len(), 1);
        assert_eq!(r["todayEstimated"][0]["bucket"], "estimated");
        assert_eq!(r["unscheduledWorks"][0]["undatedUnwatchedCount"], 1);
        assert_eq!(r["newEventsThisWeek"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn dedupe_regular_across_lines_merges_availability() {
        let eps = json!([
            {"id": "e1", "regular": true, "trusted": true, "available": false, "watched": false, "scheduledAt": 0},
            {"id": "e1", "regular": true, "trusted": true, "available": true, "watched": true, "scheduledAt": 12345}
        ]);
        let out = dedupe_trusted_regular(eps.as_array().unwrap());
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["available"], true);
        assert_eq!(out[0]["watched"], true);
        assert_eq!(out[0]["scheduledAt"], 12345);
    }

    #[test]
    fn day_key_and_add_days() {
        assert_eq!(day_key(2026, 12, 24), 20261224);
        assert_eq!(add_days(2026, 12, 31, 1), (2027, 1, 1));
        assert_eq!(bucket_label("upcoming"), "待上线");
    }
}
