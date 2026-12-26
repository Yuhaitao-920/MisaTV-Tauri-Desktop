//! 对齐上游 `services/player/player_assistant_prefs.dart`：剧集观看状态、书签、倍速与字幕偏移。
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn valid_status(status: &str) -> bool {
    matches!(status, "unknown" | "unwatched" | "inProgress" | "watched")
}

/// 上游 services/player/player_assistant_prefs.dart::PlaybackAssistantPrefs：
/// 暂停片头简介、下一集倒计时与进度条时间轴预览的按成员偏好。
pub fn playback_assistant_prefs(raw: &Value) -> Value {
    let countdown_seconds = raw.get("countdownSeconds").and_then(Value::as_i64).unwrap_or(5).clamp(1, 30);
    json!({
        "pauseIntro": raw.get("pauseIntro").and_then(Value::as_bool).unwrap_or(false),
        "pauseIntroDismissed": raw.get("pauseIntroDismissed").and_then(Value::as_bool).unwrap_or(false),
        "countdownEnabled": raw.get("countdownEnabled").and_then(Value::as_bool).unwrap_or(true),
        "countdownSeconds": countdown_seconds,
        "timelinePreview": raw.get("timelinePreview").and_then(Value::as_bool).unwrap_or(true),
        "updatedAtMs": raw.get("updatedAtMs").and_then(Value::as_i64).unwrap_or(0),
    })
}

pub fn watch_record_from_json(raw: &Value) -> Option<Value> {
    let key = s(raw, "key");
    if key.is_empty() || !raw.get("updatedAtMs").map(|v| v.is_i64()).unwrap_or(false) {
        return None;
    }
    let status = s(raw, "status");
    Some(json!({
        "key": key,
        "status": if valid_status(status) { status } else { "unknown" },
        "positionMs": i(raw, "positionMs").max(0),
        "durationMs": i(raw, "durationMs").max(0),
        "updatedAtMs": i(raw, "updatedAtMs"),
        "evidence": s(raw, "evidence"),
        "manualUnwatchedAtMs": i(raw, "manualUnwatchedAtMs").max(0),
    }))
}

/// 对齐 `EpisodeWatchStateStore.statusOf`：不可信身份只返回 unknown；
/// 手工改回未看的时间戳抵抗旧窗口重放的「已看」记录。
pub fn status_of(
    record: Option<&Value>,
    trusted_identity: bool,
    has_manual_unwatched: bool,
) -> &'static str {
    if !trusted_identity {
        return "unknown";
    }
    let Some(rec) = record else {
        return if has_manual_unwatched { "unwatched" } else { "unknown" };
    };
    let manual = i(rec, "manualUnwatchedAtMs");
    let updated = i(rec, "updatedAtMs");
    if has_manual_unwatched && manual >= updated {
        return "unwatched";
    }
    match s(rec, "status") {
        "unwatched" => "unwatched",
        "inProgress" => "inProgress",
        "watched" => "watched",
        _ => "unknown",
    }
}

/// 真实播放进度或完播事件会清掉手工未看标记。
pub fn apply_watch_progress(
    existing: Option<&Value>,
    key: &str,
    status: &str,
    position_ms: i64,
    duration_ms: i64,
    updated_at_ms: i64,
    evidence: &str,
    now_ms: i64,
) -> Value {
    let mut rec = existing.cloned().unwrap_or_else(|| watch_record_from_json(&json!({
        "key": key, "status": "unknown", "positionMs": 0, "durationMs": 0,
        "updatedAtMs": 0, "evidence": "", "manualUnwatchedAtMs": 0,
    })).unwrap());
    if now_ms < i(&rec, "updatedAtMs") || updated_at_ms < i(&rec, "updatedAtMs") {
        return rec; // 迟到事件不覆盖
    }
    let manual = i(&rec, "manualUnwatchedAtMs");
    if manual > 0 && status == "watched" && updated_at_ms < manual {
        return rec; // 手工撤销后，旧完成事件不能复活
    }
    rec["status"] = json!(if valid_status(status) { status } else { "unknown" });
    rec["positionMs"] = json!(position_ms.max(0));
    rec["durationMs"] = json!(duration_ms.max(0));
    rec["updatedAtMs"] = json!(updated_at_ms.max(now_ms));
    rec["evidence"] = json!(evidence);
    rec["manualUnwatchedAtMs"] = json!(0);
    rec
}

pub fn mark_manual_unwatched(existing: Option<&Value>, key: &str, now_ms: i64) -> Value {
    let mut rec = existing.cloned().unwrap_or_else(|| watch_record_from_json(&json!({
        "key": key, "status": "unknown", "positionMs": 0, "durationMs": 0,
        "updatedAtMs": 0, "evidence": "", "manualUnwatchedAtMs": 0,
    })).unwrap());
    if now_ms < i(&rec, "updatedAtMs") {
        rec["updatedAtMs"] = json!(now_ms);
    }
    rec["status"] = json!("unwatched");
    rec["manualUnwatchedAtMs"] = json!(now_ms);
    rec["evidence"] = json!("manual");
    rec
}

pub fn bookmark_from_json(raw: &Value) -> Option<Value> {
    let id = s(raw, "id");
    let work_key = s(raw, "workKey");
    if id.is_empty() || work_key.is_empty() {
        return None;
    }
    let created = i(raw, "createdAtMs");
    Some(json!({
        "id": id,
        "workKey": work_key,
        "episodeKey": s(raw, "episodeKey"),
        "episodeName": s(raw, "episodeName"),
        "positionMs": i(raw, "positionMs").max(0),
        "durationMs": i(raw, "durationMs").max(0),
        "label": s(raw, "label"),
        "createdAtMs": created,
        "updatedAtMs": if i(raw, "updatedAtMs") > 0 { i(raw, "updatedAtMs") } else { created },
    }))
}

pub fn sort_bookmarks(items: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = items.iter().filter_map(bookmark_from_json).collect();
    out.sort_by(|a, b| {
        let by_pos = i(a, "positionMs").cmp(&i(b, "positionMs"));
        if by_pos != std::cmp::Ordering::Equal { by_pos } else { i(a, "createdAtMs").cmp(&i(b, "createdAtMs")) }
    });
    out
}

pub fn clamp_speed(speed: f64) -> f64 {
    if !speed.is_finite() { return 1.0; }
    speed.clamp(0.25, 4.0)
}

pub fn clamp_subtitle_offset_ms(ms: i64) -> i64 {
    ms.clamp(-600_000, 600_000)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let empty = json!({});
    match action {
        "statusOf" => {
            let rec = q.get("record").filter(|v| v.is_object());
            json!({ "status": status_of(
                rec,
                q.get("trustedIdentity").and_then(Value::as_bool).unwrap_or(false),
                q.get("hasManualUnwatched").and_then(Value::as_bool).unwrap_or(false),
            ) })
        }
        "applyProgress" => {
            let rec = watch_record_from_json(q.get("record").unwrap_or(&empty));
            let out = apply_watch_progress(
                rec.as_ref(),
                s(q, "key"),
                s(q, "status"),
                i(q, "positionMs"),
                i(q, "durationMs"),
                i(q, "updatedAtMs"),
                s(q, "evidence"),
                i(q, "nowMs"),
            );
            json!({ "record": out })
        }
        "markManualUnwatched" => {
            let rec = watch_record_from_json(q.get("record").unwrap_or(&empty));
            json!({ "record": mark_manual_unwatched(rec.as_ref(), s(q, "key"), i(q, "nowMs")) })
        }
        "sortBookmarks" => {
            let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "items": sort_bookmarks(&items) })
        }
        "clampSpeed" => json!({ "speed": clamp_speed(q.get("speed").and_then(Value::as_f64).unwrap_or(1.0)) }),
        "clampSubtitleOffset" => json!({ "offsetMs": clamp_subtitle_offset_ms(i(q, "offsetMs")) }),
        "playbackAssistantPrefs" => playback_assistant_prefs(q.get("prefs").unwrap_or(q)),
        _ => json!({ "error": "unknown player_assistant_prefs action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untrusted_identity_is_unknown() {
        let rec = watch_record_from_json(&json!({ "key": "k", "status": "watched", "updatedAtMs": 100 })).unwrap();
        assert_eq!(status_of(Some(&rec), false, false), "unknown");
        assert_eq!(status_of(Some(&rec), true, false), "watched");
    }

    #[test]
    fn manual_unwatched_resists_replay() {
        let rec = mark_manual_unwatched(None, "k", 500);
        let replayed = apply_watch_progress(Some(&rec), "k", "watched", 100, 100, 400, "history", 510);
        assert_eq!(replayed["status"], "unwatched"); // 旧完成事件时间戳更早，保持撤销
        assert_eq!(status_of(Some(&replayed), true, true), "unwatched");
        let fresh = apply_watch_progress(Some(&rec), "k", "inProgress", 100, 1000, 600, "player", 600);
        assert_eq!(fresh["manualUnwatchedAtMs"], 0);
        assert_eq!(fresh["status"], "inProgress");
    }

    #[test]
    fn late_event_ignored() {
        let rec = apply_watch_progress(None, "k", "inProgress", 100, 1000, 500, "player", 500);
        let late = apply_watch_progress(Some(&rec), "k", "watched", 1000, 1000, 400, "history", 510);
        assert_eq!(late["status"], "inProgress");
    }

    #[test]
    fn bookmarks_sorted_and_clamps() {
        let items = vec![
            json!({ "id": "b2", "workKey": "w", "positionMs": 200, "createdAtMs": 2 }),
            json!({ "id": "b1", "workKey": "w", "positionMs": 100, "createdAtMs": 1 }),
            json!({ "id": "bad", "positionMs": 0 }),
        ];
        let sorted = sort_bookmarks(&items);
        assert_eq!(sorted.len(), 2);
        assert_eq!(sorted[0]["id"], "b1");
        assert_eq!(clamp_speed(9.0), 4.0);
        assert_eq!(clamp_subtitle_offset_ms(-999_999), -600_000);
    }

    #[test]
    fn playback_assistant_prefs_defaults_and_clamp() {
        let d = playback_assistant_prefs(&json!({}));
        assert_eq!(d["pauseIntro"], false);
        assert_eq!(d["countdownEnabled"], true);
        assert_eq!(d["countdownSeconds"], 5);
        assert_eq!(d["timelinePreview"], true);
        let c = playback_assistant_prefs(&json!({
            "pauseIntro": true, "pauseIntroDismissed": true,
            "countdownEnabled": false, "countdownSeconds": 99, "updatedAtMs": 123,
        }));
        assert_eq!(c["pauseIntro"], true);
        assert_eq!(c["pauseIntroDismissed"], true);
        assert_eq!(c["countdownEnabled"], false);
        assert_eq!(c["countdownSeconds"], 30);
        assert_eq!(c["updatedAtMs"], 123);
    }
}
