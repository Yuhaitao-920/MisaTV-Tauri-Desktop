//! 年度观看统计与会话计时器（对齐上游 `services/viewing_stats/viewing_stats.dart`）。
//!
//! - 只统计实际播放经过的时间（单调时钟）：暂停、缓冲、拖动、闲置与无痕都不产生有效事件；
//! - 倍速按真实时间计，不倍增；按事件携带的 UTC 偏移切本地日期，跨午夜拆分；
//! - 重复事件按 id 去重；不记录播放链接、请求头或凭据。

use std::collections::{BTreeMap, HashSet};

use serde_json::{json, Value};

use super::follow_calendar_format::local_ymd;

const DAY_MS: i64 = 86_400_000;

fn i64_field(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn str_field<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn valid_event(e: &Value, member_id: &str) -> bool {
    str_field(e, "memberId") == member_id
        && i64_field(e, "activeMs") > 0
        && i64_field(e, "startedAtMs") > 0
        && i64_field(e, "endedAtMs") >= i64_field(e, "startedAtMs")
        && i64_field(e, "utcOffsetMinutes").abs() <= 14 * 60
}

/// 按成员、年份汇总；重复事件按 id 去重，无痕与非法记录不计入。
pub fn summarize(events: &[Value], member_id: &str, year: i64, allowed_work_ids: Option<&[String]>) -> Value {
    let mut seen = HashSet::new();
    let mut day_totals: BTreeMap<String, i64> = BTreeMap::new();
    let mut work_totals: BTreeMap<String, i64> = BTreeMap::new();
    let mut total = 0i64;
    let mut counted = 0i64;
    let mut excluded_incognito = 0i64;
    let mut excluded_invalid = 0i64;
    let mut first_at: Option<i64> = None;
    let mut last_at: Option<i64> = None;

    for e in events {
        let id = str_field(e, "id");
        if !seen.insert(id.to_string()) {
            continue;
        }
        if str_field(e, "memberId") != member_id {
            continue;
        }
        if e.get("incognito").and_then(Value::as_bool).unwrap_or(false) {
            excluded_incognito += 1;
            continue;
        }
        if let Some(allowed) = allowed_work_ids {
            if !allowed.iter().any(|x| x == str_field(e, "workId")) {
                continue;
            }
        }
        if !valid_event(e, member_id) {
            excluded_invalid += 1;
            continue;
        }
        counted += 1;
        let started = i64_field(e, "startedAtMs");
        first_at = Some(first_at.map_or(started, |x| x.min(started)));
        last_at = Some(last_at.map_or(started, |x| x.max(started)));

        let offset_ms = i64_field(e, "utcOffsetMinutes") * 60_000;
        let mut cursor = started;
        let mut remaining = i64_field(e, "activeMs");
        while remaining > 0 {
            let local = cursor + offset_ms;
            let day_start = local - local.rem_euclid(DAY_MS);
            let next_local = day_start + DAY_MS;
            let slice = remaining.min(next_local - local);
            let (y, m, d) = local_ymd(day_start, 0);
            let key = format!("{y:04}-{m:02}-{d:02}");
            if y == year {
                total += slice;
                *work_totals.entry(str_field(e, "workId").to_string()).or_insert(0) += slice;
                *day_totals.entry(key).or_insert(0) += slice;
            }
            cursor += slice;
            remaining -= slice;
        }
    }

    let mut works: Vec<(&String, &i64)> = work_totals.iter().collect();
    works.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let days: Vec<Value> = day_totals
        .iter()
        .map(|(k, v)| {
            let p: Vec<&str> = k.split('-').collect();
            json!({
                "year": p[0].parse::<i64>().unwrap_or(0),
                "month": p[1].parse::<i64>().unwrap_or(0),
                "day": p[2].parse::<i64>().unwrap_or(0),
                "activeMs": v,
            })
        })
        .collect();

    json!({
        "memberId": member_id,
        "year": year,
        "totalActiveMs": total,
        "activeDays": days.len(),
        "workCount": works.len(),
        "workTotals": works.iter().map(|(w, ms)| json!({ "workId": w, "activeMs": ms })).collect::<Vec<_>>(),
        "firstEventAtMs": first_at,
        "lastEventAtMs": last_at,
        "countedEvents": counted,
        "excludedIncognito": excluded_incognito,
        "excludedInvalid": excluded_invalid,
        "days": days,
    })
}

/// 事件中出现过的年份（降序），供年份选择。
pub fn years(events: &[Value], member_id: &str, allowed_work_ids: Option<&[String]>) -> Vec<i64> {
    let mut seen = HashSet::new();
    let mut out = std::collections::BTreeSet::new();
    for e in events {
        let id = str_field(e, "id");
        if !seen.insert(id.to_string()) {
            continue;
        }
        if str_field(e, "memberId") != member_id
            || e.get("incognito").and_then(Value::as_bool).unwrap_or(false)
        {
            continue;
        }
        if let Some(allowed) = allowed_work_ids {
            if !allowed.iter().any(|x| x == str_field(e, "workId")) {
                continue;
            }
        }
        if i64_field(e, "activeMs") <= 0 || i64_field(e, "startedAtMs") <= 0 {
            continue;
        }
        let offset_ms = i64_field(e, "utcOffsetMinutes") * 60_000;
        let start_local = i64_field(e, "startedAtMs") + offset_ms;
        let end_local = i64_field(e, "startedAtMs") + i64_field(e, "activeMs") + offset_ms;
        out.insert(local_ymd(start_local - start_local.rem_euclid(DAY_MS), 0).0);
        out.insert(local_ymd(end_local - end_local.rem_euclid(DAY_MS), 0).0);
    }
    out.into_iter().rev().collect()
}

/// 会话计时器：只在 play→pause/buffer/seek/stop 之间累计真实时间。
#[derive(Clone, Debug)]
pub struct ViewingSessionTracker {
    pub member_id: String,
    pub profile_id: String,
    pub work_id: String,
    pub episode_id: Option<String>,
    pub session_id: String,
    pub utc_offset_minutes: i64,
    pub source: String,
    pub event_id_prefix: String,
    pub incognito: bool,
    pub events: Vec<Value>,
    pub running: bool,
    seq: i64,
    segment_start_mono: i64,
    segment_start_wall: i64,
}

impl ViewingSessionTracker {
    pub fn new(member_id: &str, profile_id: &str, work_id: &str, session_id: &str, utc_offset_minutes: i64) -> Self {
        Self {
            member_id: member_id.to_string(),
            profile_id: profile_id.to_string(),
            work_id: work_id.to_string(),
            episode_id: None,
            session_id: session_id.to_string(),
            utc_offset_minutes,
            source: "player".to_string(),
            event_id_prefix: "view".to_string(),
            incognito: false,
            events: Vec::new(),
            running: false,
            seq: 0,
            segment_start_mono: 0,
            segment_start_wall: 0,
        }
    }

    pub fn play(&mut self, mono_ms: i64, wall_ms: i64) {
        if self.running {
            return;
        }
        self.segment_start_mono = mono_ms;
        self.segment_start_wall = wall_ms;
        self.running = true;
    }

    pub fn flush(&mut self, mono_ms: i64, wall_ms: i64) {
        if !self.running {
            return;
        }
        self.running = false;
        let elapsed = mono_ms - self.segment_start_mono;
        if elapsed <= 0 || self.incognito {
            return;
        }
        self.seq += 1;
        let ended = wall_ms.max(self.segment_start_wall);
        self.events.push(json!({
            "id": format!("{}:{}:{}", self.event_id_prefix, self.session_id, self.seq),
            "memberId": self.member_id,
            "profileId": self.profile_id,
            "workId": self.work_id,
            "episodeId": self.episode_id,
            "sessionId": self.session_id,
            "startedAtMs": self.segment_start_wall,
            "endedAtMs": ended,
            "activeMs": elapsed,
            "utcOffsetMinutes": self.utc_offset_minutes,
            "source": self.source,
            "incognito": false,
        }));
    }

    pub fn buffer_start(&mut self, mono_ms: i64, wall_ms: i64) {
        self.flush(mono_ms, wall_ms);
    }

    pub fn buffer_end(&mut self, mono_ms: i64, wall_ms: i64) {
        if !self.running {
            self.play(mono_ms, wall_ms);
        }
    }

    /// 拖动本身不计时，但要把拖动前后的播放切成两段。
    pub fn seek(&mut self, mono_ms: i64, wall_ms: i64) {
        let was_running = self.running;
        self.flush(mono_ms, wall_ms);
        if was_running {
            self.play(mono_ms, wall_ms);
        }
    }

    pub fn set_incognito(&mut self, value: bool, mono_ms: i64, wall_ms: i64) {
        if self.incognito == value {
            return;
        }
        self.flush(mono_ms, wall_ms);
        self.incognito = value;
    }

    pub fn stop(&mut self, mono_ms: i64, wall_ms: i64) -> Vec<Value> {
        self.flush(mono_ms, wall_ms);
        self.events.clone()
    }
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    if action == "summarize" {
        let events: Vec<Value> = q.get("events").and_then(Value::as_array).cloned().unwrap_or_default();
        let member = q.get("memberId").and_then(Value::as_str).unwrap_or("");
        let year = q.get("year").and_then(Value::as_i64).unwrap_or(0);
        let allowed: Option<Vec<String>> = q.get("allowedWorkIds").and_then(Value::as_array).map(|a| {
            a.iter().filter_map(Value::as_str).map(str::to_string).collect()
        });
        return json!({ "summary": summarize(&events, member, year, allowed.as_deref()) });
    }
    if action == "years" {
        let events: Vec<Value> = q.get("events").and_then(Value::as_array).cloned().unwrap_or_default();
        let member = q.get("memberId").and_then(Value::as_str).unwrap_or("");
        let allowed: Option<Vec<String>> = q.get("allowedWorkIds").and_then(Value::as_array).map(|a| {
            a.iter().filter_map(Value::as_str).map(str::to_string).collect()
        });
        return json!({ "years": years(&events, member, allowed.as_deref()) });
    }
    let mut t = ViewingSessionTracker::new(
        q.get("memberId").and_then(Value::as_str).unwrap_or(""),
        q.get("profileId").and_then(Value::as_str).unwrap_or(""),
        q.get("workId").and_then(Value::as_str).unwrap_or(""),
        q.get("sessionId").and_then(Value::as_str).unwrap_or(""),
        q.get("utcOffsetMinutes").and_then(Value::as_i64).unwrap_or(0),
    );
    t.incognito = q.get("incognito").and_then(Value::as_bool).unwrap_or(false);
    let mono = q.get("monoMs").and_then(Value::as_i64).unwrap_or(0);
    let wall = q.get("wallMs").and_then(Value::as_i64).unwrap_or(0);
    match action {
        "play" => t.play(mono, wall),
        "pause" => t.flush(mono, wall),
        "bufferStart" => t.buffer_start(mono, wall),
        "bufferEnd" => t.buffer_end(mono, wall),
        "seek" => t.seek(mono, wall),
        "setIncognito" => t.set_incognito(q.get("value").and_then(Value::as_bool).unwrap_or(false), mono, wall),
        "stop" => { let _ = t.stop(mono, wall); }
        _ => return json!({ "error": "unknown action" }),
    }
    json!({ "running": t.running, "incognito": t.incognito, "events": t.events })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedup_incognito_and_midnight_split() {
        let e = json!({
            "id": "e1", "memberId": "m1", "workId": "w1",
            "startedAtMs": 1766505600000i64, "endedAtMs": 1766505600000i64,
            "activeMs": 7200000i64, "utcOffsetMinutes": 480, "incognito": false
        });
        let events = vec![e.clone(), e, json!({
            "id": "e2", "memberId": "m1", "workId": "w1",
            "startedAtMs": 1766505600000i64, "endedAtMs": 1766505600000i64,
            "activeMs": 1000, "utcOffsetMinutes": 480, "incognito": true
        })];
        let s = summarize(&events, "m1", 2025, None);
        assert_eq!(s["countedEvents"], 1);
        assert_eq!(s["excludedIncognito"], 1);
        assert_eq!(s["totalActiveMs"], 7200000);
        assert_eq!(years(&events, "m1", None), vec![2025]);
    }

    #[test]
    fn session_tracker_splits_on_seek_and_drops_incognito() {
        let mut t = ViewingSessionTracker::new("m1", "p1", "w1", "s1", 480);
        t.play(0, 1000);
        t.seek(1000, 2000);
        t.set_incognito(true, 2000, 3000);
        t.play(2000, 3000);
        t.flush(5000, 6000);
        let ev = t.stop(6000, 7000);
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0]["activeMs"], 1000);
        assert_eq!(ev[1]["activeMs"], 1000);
        assert_eq!(ev[0]["id"], "view:s1:1");
        assert_eq!(ev[1]["id"], "view:s1:2");
    }
}
