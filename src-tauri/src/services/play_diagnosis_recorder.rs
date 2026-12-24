//! 上游 `services/diagnostics/play_diagnosis.dart` 播放诊断记录器状态机（v3.26）。
//!
//! 关键约束：
//! - 起播结果冻结后，播放中缓冲/中断与起播结果分开结算；起播成功不再被中断改写；
//! - 缓冲统计排除起播等待、用户暂停、拖动与退出；
//! - 一次线路尝试只结束一次，迟到/旧代次 token 回调被忽略；
//! - 吞吐只接受 `measured` 且 >0 的实测值，共享计数器不得归属当前线路；
//! - 媒体标称码率单独记录，绝不作为吞吐展示；
//! - 无痕会话不进入复制缓存，预览只输出固定提示；
//! - 预览文本只来自白名单字段 JSON，不含任何自由文本。

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

pub const STAGES: &[&str] = &[
    "detail", "link", "resolve", "relay", "init", "firstFrame", "buffering", "switchLine", "retry", "exit",
];

pub fn now_us() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros() as i64
}

pub fn ms_between(start_us: i64, end_us: i64) -> i64 {
    (end_us - start_us) / 1000
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn ni(v: &Value, k: &str) -> Option<i64> {
    v.get(k).and_then(Value::as_i64)
}

fn nf(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

fn obj<'a>(v: &'a Value, k: &str) -> &'a Value {
    v.get(k).unwrap_or(&Value::Null)
}

fn set_str(v: &mut Value, k: &str, val: &str) {
    v[k] = Value::String(val.to_string());
}

fn set_bool(v: &mut Value, k: &str, val: bool) {
    v[k] = Value::Bool(val);
}

fn set_i64(v: &mut Value, k: &str, val: Option<i64>) {
    v[k] = match val {
        Some(n) => json!(n),
        None => Value::Null,
    };
}

pub fn fresh_stages() -> Value {
    let mut map = serde_json::Map::new();
    for stage in STAGES {
        map.insert(
            (*stage).to_string(),
            json!({"state": "notReached", "startUs": null, "endUs": null}),
        );
    }
    Value::Object(map)
}

pub fn new_request(id: i64, member_key: &str, ephemeral: bool, start_us: i64) -> Value {
    json!({
        "id": id,
        "memberKey": member_key,
        "ephemeral": ephemeral,
        "startUs": start_us,
        "closed": false,
        "archived": false,
        "startupFrozen": false,
        "startupOutcome": "inProgress",
        "startupElapsedMs": null,
        "outcome": "inProgress",
        "failure": "none",
        "playing": false,
        "playbackObserved": false,
        "playbackInterruption": "none",
        "firstFrameAvailability": "unknown",
        "bufferingStartUs": null,
        "bufferingCount": 0,
        "bufferingTotalMs": 0,
        "mediaBitrateBps": null,
        "performance": null,
        "renderStats": null,
        "sourceFps": null,
        "displayRefreshHz": null,
        "attempts": [],
        "stages": fresh_stages(),
    })
}

pub fn new_attempt(token: &str, now_us_val: i64) -> Value {
    json!({
        "token": token,
        "outcome": "inProgress",
        "failure": "none",
        "ended": false,
        "endUs": null,
        "stages": fresh_stages(),
        "bufferingStartUs": null,
        "bufferingCount": 0,
        "bufferingTotalMs": 0,
        "throughput": "notMeasured",
        "throughputBytesPerSecond": null,
        "mediaBitrateBps": null,
        "startedUs": now_us_val,
    })
}

fn attempt_index(request: &Value, token: &str) -> Option<usize> {
    obj(request, "attempts")
        .as_array()?
        .iter()
        .position(|a| s(a, "token") == token)
}

pub fn mark_stage(
    request: &mut Value,
    token: &str,
    stage: &str,
    action: &str,
    now_us_val: i64,
    failed: bool,
) -> bool {
    let Some(idx) = attempt_index(request, token) else {
        return false;
    };
    let Some(timing) = request["attempts"][idx]["stages"].get_mut(stage) else {
        return false;
    };
    match action {
        "start" => {
            if timing["startUs"].is_null() {
                timing["startUs"] = json!(now_us_val);
                timing["state"] = json!("inProgress");
            }
        }
        "end" => {
            if timing["startUs"].is_null() {
                timing["startUs"] = json!(now_us_val);
            }
            if timing["endUs"].is_null() {
                timing["endUs"] = json!(now_us_val);
                timing["state"] = json!(if failed { "failed" } else { "completed" });
            }
        }
        "unknown" => {
            if timing["startUs"].is_null() && timing["endUs"].is_null() {
                set_str(timing, "state", "unknown");
            }
        }
        _ => return false,
    }
    if request["stages"].get(stage).is_some() {
        let shared = &mut request["stages"][stage];
        match action {
            "start" => {
                if shared["startUs"].is_null() {
                    shared["startUs"] = json!(now_us_val);
                    set_str(shared, "state", "inProgress");
                }
            }
            "end" => {
                if shared["startUs"].is_null() {
                    shared["startUs"] = json!(now_us_val);
                }
                if shared["endUs"].is_null() {
                    shared["endUs"] = json!(now_us_val);
                    set_str(shared, "state", if failed { "failed" } else { "completed" });
                }
            }
            "unknown" => {
                if shared["startUs"].is_null() && shared["endUs"].is_null() {
                    set_str(shared, "state", "unknown");
                }
            }
            _ => {}
        }
    }
    true
}

pub fn set_relay_throughput(
    request: &mut Value,
    token: &str,
    availability: &str,
    bytes_per_second: Option<i64>,
) -> bool {
    let Some(idx) = attempt_index(request, token) else {
        return false;
    };
    let effective = if availability == "measured" && bytes_per_second.unwrap_or(0) <= 0 {
        "unattributedSharedCounter"
    } else {
        availability
    };
    let bps = if effective == "measured" {
        bytes_per_second.filter(|v| *v > 0)
    } else {
        None
    };
    request["attempts"][idx]["throughput"] = json!(effective);
    request["attempts"][idx]["throughputBytesPerSecond"] = match bps {
        Some(v) => json!(v),
        None => Value::Null,
    };
    true
}

pub fn set_media_bitrate(request: &mut Value, bps: Option<i64>) {
    let valid = bps.filter(|v| *v > 0);
    request["mediaBitrateBps"] = match valid {
        Some(v) => json!(v),
        None => Value::Null,
    };
    if let Some(attempts) = request["attempts"].as_array_mut() {
        if let Some(last) = attempts.last_mut() {
            last["mediaBitrateBps"] = match valid {
                Some(v) => json!(v),
                None => Value::Null,
            };
        }
    }
}

pub fn record_performance(request: &mut Value, sample: &Value) -> bool {
    if b(request, "ephemeral") || !b(request, "playing") {
        return false;
    }
    if b(sample, "notable") || obj(request, "performance").get("notable").and_then(Value::as_bool) != Some(true) {
        request["performance"] = sample.clone();
    }
    true
}

pub fn record_windows_render(request: &mut Value, stats: &Value) -> bool {
    if b(request, "ephemeral") || !b(request, "playing") {
        return false;
    }
    request["renderStats"] = stats.clone();
    true
}

pub fn set_playback_rates(request: &mut Value, source_fps: Option<f64>, display_refresh_hz: f64) -> bool {
    if b(request, "ephemeral") || !b(request, "playing") {
        return false;
    }
    let valid = |rate: f64| rate.is_finite() && rate > 0.0;
    request["sourceFps"] = match source_fps.filter(|v| valid(*v)) {
        Some(v) => json!(v),
        None => Value::Null,
    };
    request["displayRefreshHz"] = if valid(display_refresh_hz) {
        json!(display_refresh_hz)
    } else {
        Value::Null
    };
    true
}

pub fn mark_first_frame(request: &mut Value, token: &str, now_us_val: i64) -> bool {
    let Some(idx) = attempt_index(request, token) else {
        return false;
    };
    if s(&request["attempts"][idx]["stages"]["firstFrame"], "state") == "completed" {
        return false;
    }
    let record = &mut request["attempts"][idx]["stages"]["firstFrame"];
    if record["startUs"].is_null() {
        record["startUs"] = json!(now_us_val);
    }
    record["endUs"] = json!(now_us_val);
    set_str(record, "state", "completed");
    let shared = &mut request["stages"]["firstFrame"];
    if shared["startUs"].is_null() {
        shared["startUs"] = json!(now_us_val);
    }
    shared["endUs"] = json!(now_us_val);
    set_str(shared, "state", "completed");
    set_str(request, "firstFrameAvailability", "observed");
    true
}

pub fn mark_first_frame_unavailable(request: &mut Value, token: &str) -> bool {
    let Some(idx) = attempt_index(request, token) else {
        return false;
    };
    if s(&request["attempts"][idx]["stages"]["firstFrame"], "state") == "completed" {
        return false;
    }
    set_str(&mut request["attempts"][idx]["stages"]["firstFrame"], "state", "unknown");
    set_str(&mut request["stages"]["firstFrame"], "state", "unknown");
    if s(request, "firstFrameAvailability") != "observed" {
        set_str(request, "firstFrameAvailability", "noRealEvent");
    }
    true
}

/// 冻结起播结果与起播耗时；成功后可继续观测播放中缓冲、中断与退出。
pub fn freeze_startup(request: &mut Value, success: bool, now_us_val: i64) -> bool {
    if b(request, "startupFrozen") {
        return false;
    }
    set_bool(request, "startupFrozen", true);
    request["startupElapsedMs"] = json!(ms_between(i(request, "startUs"), now_us_val).max(0));
    if success {
        set_str(request, "startupOutcome", "success");
        set_str(request, "outcome", "success");
        set_str(request, "failure", "none");
        set_bool(request, "playing", true);
    } else {
        set_str(request, "startupOutcome", "failed");
    }
    true
}

pub fn note_playback_failure(request: &mut Value, failure: &str, now_us_val: i64) -> bool {
    if b(request, "closed") || !b(request, "startupFrozen") || s(request, "startupOutcome") != "success" {
        return false;
    }
    set_bool(request, "playing", false);
    if s(request, "playbackInterruption") == "none" {
        set_str(request, "playbackInterruption", if failure == "none" { "playbackError" } else { failure });
    }
    set_bool(request, "playbackObserved", true);
    close_request(request, true, now_us_val);
    true
}

pub fn mark_buffering_start(
    request: &mut Value,
    now_us_val: i64,
    user_paused: bool,
    seeking: bool,
    exiting: bool,
    started: bool,
) -> bool {
    if b(request, "closed") || !b(request, "startupFrozen") || s(request, "startupOutcome") != "success" {
        return false;
    }
    if !started || user_paused || seeking || exiting || !request["bufferingStartUs"].is_null() {
        return false;
    }
    request["bufferingStartUs"] = json!(now_us_val);
    if let Some(attempts) = request["attempts"].as_array_mut() {
        if let Some(last) = attempts.last_mut() {
            if last["bufferingStartUs"].is_null() {
                last["bufferingStartUs"] = json!(now_us_val);
            }
        }
    }
    true
}

pub fn mark_buffering_end(request: &mut Value, now_us_val: i64) -> bool {
    if b(request, "closed") {
        return false;
    }
    if let Some(start) = ni(request, "bufferingStartUs") {
        let delta = ms_between(start, now_us_val).max(0);
        request["bufferingCount"] = json!(i(request, "bufferingCount") + 1);
        request["bufferingTotalMs"] = json!(i(request, "bufferingTotalMs") + delta);
        request["bufferingStartUs"] = Value::Null;
    }
    if let Some(attempts) = request["attempts"].as_array_mut() {
        if let Some(last) = attempts.last_mut() {
            if let Some(start) = ni(last, "bufferingStartUs") {
                let delta = ms_between(start, now_us_val).max(0);
                last["bufferingCount"] = json!(i(last, "bufferingCount") + 1);
                last["bufferingTotalMs"] = json!(i(last, "bufferingTotalMs") + delta);
                last["bufferingStartUs"] = Value::Null;
            }
        }
    }
    true
}

/// 结束一次线路尝试；一次尝试只结束一次，迟到/旧代次回调直接忽略。
pub fn end_attempt(
    request: &mut Value,
    token: &str,
    outcome: &str,
    failure: &str,
    now_us_val: i64,
) -> bool {
    let Some(idx) = attempt_index(request, token) else {
        return false;
    };
    if s(&request["attempts"][idx], "outcome") != "inProgress" {
        return false;
    }
    let attempt = &mut request["attempts"][idx];
    let normalized_failure = if failure.is_empty() { "none" } else { failure };
    set_str(attempt, "outcome", outcome);
    set_str(
        attempt,
        "failure",
        if outcome == "failed" {
            if normalized_failure == "none" { "unknown" } else { normalized_failure }
        } else {
            "none"
        },
    );
    set_bool(attempt, "ended", true);
    attempt["endUs"] = json!(now_us_val);
    if let Some(start) = ni(attempt, "bufferingStartUs") {
        let delta = ms_between(start, now_us_val).max(0);
        attempt["bufferingTotalMs"] = json!(i(attempt, "bufferingTotalMs") + delta);
        attempt["bufferingCount"] = json!(i(attempt, "bufferingCount") + 1);
        attempt["bufferingStartUs"] = Value::Null;
    }
    if outcome == "failed" {
        let keys: Vec<String> = attempt["stages"]
            .as_object()
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        for key in keys {
            if s(&attempt["stages"][&key], "state") == "failed" {
                if attempt["stages"][&key]["startUs"].is_null() {
                    attempt["stages"][&key]["startUs"] = json!(now_us_val);
                }
                if attempt["stages"][&key]["endUs"].is_null() {
                    attempt["stages"][&key]["endUs"] = json!(now_us_val);
                }
            }
        }
    }
    true
}

pub fn close_request(request: &mut Value, on_exit: bool, now_us_val: i64) {
    if on_exit {
        if let Some(start) = ni(request, "bufferingStartUs") {
            let delta = ms_between(start, now_us_val).max(0);
            request["bufferingTotalMs"] = json!(i(request, "bufferingTotalMs") + delta);
            request["bufferingCount"] = json!(i(request, "bufferingCount") + 1);
            request["bufferingStartUs"] = Value::Null;
        }
        set_str(&mut request["stages"]["exit"], "state", "completed");
        if request["stages"]["exit"]["startUs"].is_null() {
            request["stages"]["exit"]["startUs"] = json!(now_us_val);
        }
        request["stages"]["exit"]["endUs"] = json!(now_us_val);
    }
    set_bool(request, "closed", true);
    set_bool(request, "archived", true);
    set_bool(request, "playing", false);
}

pub fn end_request(
    request: &mut Value,
    outcome_opt: Option<&str>,
    failure: &str,
    now_us_val: i64,
) -> bool {
    if b(request, "closed") || b(request, "archived") {
        return false;
    }
    let attempts_len = obj(request, "attempts").as_array().map(Vec::len).unwrap_or(0);
    let inferred = if b(request, "startupFrozen") && s(request, "startupOutcome") == "success" {
        "success"
    } else if obj(request, "attempts")
        .as_array()
        .map(|a| a.iter().any(|x| s(x, "outcome") == "success"))
        .unwrap_or(false)
    {
        "success"
    } else if attempts_len > 0
        && obj(request, "attempts")
            .as_array()
            .map(|a| a.iter().all(|x| s(x, "outcome") == "cancelled"))
            .unwrap_or(false)
    {
        "cancelled"
    } else {
        "failed"
    };
    let outcome = outcome_opt.unwrap_or(inferred);
    let normalized_failure = if failure.is_empty() { "none" } else { failure };
    if outcome == "success" {
        if let Some(last) = obj(request, "attempts").as_array().and_then(|a| a.last()) {
            if s(last, "outcome") == "inProgress" {
                let token = s(last, "token");
                end_attempt(request, &token, "success", "none", now_us_val);
            }
        }
        freeze_startup(request, true, now_us_val);
        close_request(request, false, now_us_val);
        return true;
    }
    if let Some(last) = obj(request, "attempts").as_array().and_then(|a| a.last()) {
        if s(last, "outcome") == "inProgress" {
            let token = s(last, "token");
            let end_outcome = if outcome == "cancelled" { "cancelled" } else { "failed" };
            let code_failure = if outcome == "cancelled" {
                "cancelled"
            } else if normalized_failure == "none" {
                "unknown"
            } else {
                normalized_failure
            };
            end_attempt(request, &token, end_outcome, code_failure, now_us_val);
        }
    }
    if !b(request, "startupFrozen") {
        set_bool(request, "startupFrozen", true);
        set_str(request, "startupOutcome", outcome);
        request["startupElapsedMs"] = json!(ms_between(i(request, "startUs"), now_us_val).max(0));
    }
    set_str(request, "outcome", outcome);
    set_str(
        request,
        "failure",
        if outcome == "failed" {
            if normalized_failure == "none" { "unknown" } else { normalized_failure }
        } else {
            "none"
        },
    );
    set_bool(request, "playing", false);
    set_bool(request, "playbackObserved", false);
    close_request(request, false, now_us_val);
    true
}

pub fn close_playback(request: &mut Value, interruption: &str, now_us_val: i64) -> bool {
    if b(request, "closed") || b(request, "archived") {
        return false;
    }
    if !b(request, "startupFrozen") || s(request, "startupOutcome") != "success" {
        end_request(request, Some("cancelled"), "none", now_us_val);
        return true;
    }
    if interruption != "none" && s(request, "playbackInterruption") == "none" {
        set_str(request, "playbackInterruption", interruption);
    }
    set_bool(request, "playing", false);
    set_bool(request, "playbackObserved", true);
    close_request(request, true, now_us_val);
    true
}

pub fn build_preview(report: &Value) -> Value {
    if b(report, "ephemeral") {
        return json!({
            "schema": "play-diagnosis/v1",
            "ephemeral": true,
            "recorded": false,
            "message": "incognitoSessionNotRecorded",
        });
    }
    let mut out = serde_json::Map::new();
    for key in [
        "schema", "requestId", "outcome", "startupOutcome", "startupElapsedMs", "failure",
        "playbackInterruption", "firstFrameAvailability", "bufferingCount", "bufferingTotalMs",
        "sourceFps", "displayRefreshHz", "stages", "attempts",
    ] {
        if let Some(v) = report.get(key) {
            out.insert(key.to_string(), v.clone());
        }
    }
    Value::Object(out)
}

pub fn media_bitrate_text(attempt: &Value) -> String {
    let bps = ni(attempt, "mediaBitrateBps").unwrap_or(0);
    if bps <= 0 {
        return "未能测量".to_string();
    }
    format!("媒体标称 {} kb/s", bps / 1000)
}

pub struct DiagnosisRecorder {
    pub requests: BTreeMap<String, Value>,
    pub recent_by_member: BTreeMap<String, Vec<Value>>,
}

impl Default for DiagnosisRecorder {
    fn default() -> Self {
        Self::new()
    }
}

impl DiagnosisRecorder {
    pub fn new() -> Self {
        Self {
            requests: BTreeMap::new(),
            recent_by_member: BTreeMap::new(),
        }
    }

    fn req_mut(&mut self, id: i64) -> Option<&mut Value> {
        self.requests.get_mut(&id.to_string())
    }

    pub fn run(&mut self, q: &Value) -> Value {
        let action = s(q, "action");
        let now = ni(q, "nowUs").unwrap_or_else(now_us);
        let id = i(q, "requestId");
        match action.as_str() {
            "beginRequest" => {
                let member = s(q, "memberKey");
                let ephemeral = b(q, "ephemeral");
                let rec = new_request(id, &member, ephemeral, now);
                self.requests.insert(id.to_string(), rec.clone());
                rec
            }
            "beginAttempt" => {
                let token = s(q, "token");
                if let Some(req) = self.req_mut(id) {
                    req["attempts"]
                        .as_array_mut()
                        .map(|a| a.push(new_attempt(&token, now)));
                    req.clone()
                } else {
                    json!({"ok": false, "reason": "requestNotFound"})
                }
            }
            "markStage" | "markStageUnknown" => {
                let token = s(q, "token");
                let stage = s(q, "stage");
                let raw_stage_action = s(q, "stageAction");
                let stage_action = if action == "markStageUnknown" {
                    "unknown".to_string()
                } else if raw_stage_action.is_empty() {
                    "end".to_string()
                } else {
                    raw_stage_action
                };
                let failed = b(q, "failed");
                match self.req_mut(id) {
                    Some(req) => json!({"ok": mark_stage(req, &token, &stage, &stage_action, now, failed)}),
                    None => json!({"ok": false}),
                }
            }
            "setRelayThroughput" => match self.req_mut(id) {
                Some(req) => json!({"ok": set_relay_throughput(
                    req, &s(q, "token"), &s(q, "availability"), ni(q, "bytesPerSecond"),
                )}),
                None => json!({"ok": false}),
            },
            "setMediaBitrate" => match self.req_mut(id) {
                Some(req) => {
                    set_media_bitrate(req, ni(q, "bps"));
                    json!({"ok": true})
                }
                None => json!({"ok": false}),
            },
            "recordPerformance" => match self.req_mut(id) {
                Some(req) => json!({"ok": record_performance(req, obj(q, "sample"))}),
                None => json!({"ok": false}),
            },
            "recordWindowsRender" => match self.req_mut(id) {
                Some(req) => json!({"ok": record_windows_render(req, obj(q, "stats"))}),
                None => json!({"ok": false}),
            },
            "setPlaybackRates" => match self.req_mut(id) {
                Some(req) => {
                    let hz = nf(q, "displayRefreshHz").unwrap_or(0.0);
                    json!({"ok": set_playback_rates(req, nf(q, "sourceFps"), hz)})
                }
                None => json!({"ok": false}),
            },
            "markFirstFrame" => match self.req_mut(id) {
                Some(req) => json!({"ok": mark_first_frame(req, &s(q, "token"), now)}),
                None => json!({"ok": false}),
            },
            "markFirstFrameUnavailable" => match self.req_mut(id) {
                Some(req) => json!({"ok": mark_first_frame_unavailable(req, &s(q, "token"))}),
                None => json!({"ok": false}),
            },
            "freezeStartup" => match self.req_mut(id) {
                Some(req) => {
                    let ok = freeze_startup(req, q.get("success").and_then(Value::as_bool).unwrap_or(true), now);
                    json!({"ok": ok})
                }
                None => json!({"ok": false}),
            },
            "notePlaybackFailure" => match self.req_mut(id) {
                Some(req) => {
                    let failure = s(q, "failure");
                    let ok = note_playback_failure(req, if failure.is_empty() { "playbackError" } else { &failure }, now);
                    json!({"ok": ok})
                }
                None => json!({"ok": false}),
            },
            "markBufferingStart" => match self.req_mut(id) {
                Some(req) => {
                    let ok = mark_buffering_start(
                        req, now, b(q, "userPaused"), b(q, "seeking"), b(q, "exiting"),
                        q.get("started").and_then(Value::as_bool).unwrap_or(true),
                    );
                    json!({"ok": ok})
                }
                None => json!({"ok": false}),
            },
            "markBufferingEnd" => match self.req_mut(id) {
                Some(req) => json!({"ok": mark_buffering_end(req, now)}),
                None => json!({"ok": false}),
            },
            "endAttempt" => match self.req_mut(id) {
                Some(req) => {
                    let failure = s(q, "failure");
                    let ok = end_attempt(req, &s(q, "token"), &s(q, "outcome"), &failure, now);
                    json!({"ok": ok})
                }
                None => json!({"ok": false}),
            },
            "endRequest" => match self.req_mut(id) {
                Some(req) => {
                    let failure = s(q, "failure");
                    let ok = end_request(req, q.get("outcome").and_then(Value::as_str), &failure, now);
                    json!({"ok": ok})
                }
                None => json!({"ok": false}),
            },
            "closePlayback" => match self.req_mut(id) {
                Some(req) => {
                    let interruption = s(q, "interruption");
                    let ok = close_playback(req, &interruption, now);
                    json!({"ok": ok})
                }
                None => json!({"ok": false}),
            },
            "reportForMember" => {
                let member = s(q, "memberKey");
                let archived: Vec<Value> = self
                    .requests
                    .values()
                    .filter(|r| s(r, "memberKey") == member && b(r, "archived"))
                    .cloned()
                    .collect();
                json!({"memberKey": member, "reports": archived})
            }
            "clearRecent" => {
                let member = s(q, "memberKey");
                if member.is_empty() {
                    self.recent_by_member.clear();
                } else {
                    self.recent_by_member.remove(&member);
                }
                json!({"ok": true})
            }
            "buildPreview" => build_preview(obj(q, "report")),
            "mediaBitrateText" => json!({"text": media_bitrate_text(obj(q, "attempt"))}),
            "getRequest" => match self.requests.get(&id.to_string()) {
                Some(r) => r.clone(),
                None => Value::Null,
            },
            _ => json!({"ok": false, "reason": "unknownAction"}),
        }
    }
}

pub fn handle(q: &Value) -> Value {
    let mut rec = DiagnosisRecorder::new();
    if let Some(map) = q.get("requests").and_then(Value::as_object) {
        for (k, v) in map {
            rec.requests.insert(k.clone(), v.clone());
        }
    }
    let out = rec.run(q);
    if let Some(state) = q.get("returnState").and_then(Value::as_bool) {
        if state {
            return json!({"result": out, "requests": rec.requests});
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffering_excludes_pause_seek_and_exit() {
        let mut r = DiagnosisRecorder::new();
        r.run(&json!({"action": "beginRequest", "requestId": 1, "memberKey": "m1", "nowUs": 1_000_000}));
        r.run(&json!({"action": "beginAttempt", "requestId": 1, "token": "t1", "nowUs": 1_000_000}));
        r.run(&json!({"action": "freezeStartup", "requestId": 1, "success": true, "nowUs": 5_000_000}));
        assert_eq!(r.run(&json!({"action": "markBufferingStart", "requestId": 1, "userPaused": true, "nowUs": 5_000_000}))["ok"], false);
        assert_eq!(r.run(&json!({"action": "markBufferingStart", "requestId": 1, "seeking": true, "nowUs": 5_000_000}))["ok"], false);
        assert_eq!(r.run(&json!({"action": "markBufferingStart", "requestId": 1, "nowUs": 6_000_000}))["ok"], true);
        assert_eq!(r.run(&json!({"action": "markBufferingStart", "requestId": 1, "nowUs": 7_000_000}))["ok"], false);
        r.run(&json!({"action": "markBufferingEnd", "requestId": 1, "nowUs": 8_500_000}));
        let req = r.requests.get("1").unwrap();
        assert_eq!(i(req, "bufferingCount"), 1);
        assert_eq!(i(req, "bufferingTotalMs"), 2500);
        assert_eq!(i(req, "startupElapsedMs"), 4000);
    }

    #[test]
    fn playback_failure_keeps_successful_startup() {
        let mut r = DiagnosisRecorder::new();
        r.run(&json!({"action": "beginRequest", "requestId": 2, "memberKey": "m1", "nowUs": 0}));
        r.run(&json!({"action": "freezeStartup", "requestId": 2, "success": true, "nowUs": 900}));
        r.run(&json!({"action": "notePlaybackFailure", "requestId": 2, "failure": "formatError", "nowUs": 1200}));
        let req = r.requests.get("2").unwrap();
        assert_eq!(s(req, "startupOutcome"), "success");
        assert_eq!(s(req, "playbackInterruption"), "formatError");
        assert_eq!(b(req, "closed"), true);
        assert_eq!(b(req, "playing"), false);
    }

    #[test]
    fn late_attempt_and_duplicate_end_are_ignored() {
        let mut r = DiagnosisRecorder::new();
        r.run(&json!({"action": "beginRequest", "requestId": 3, "memberKey": "m1", "nowUs": 0}));
        r.run(&json!({"action": "beginAttempt", "requestId": 3, "token": "old", "nowUs": 0}));
        r.run(&json!({"action": "beginAttempt", "requestId": 3, "token": "new", "nowUs": 10}));
        assert_eq!(r.run(&json!({"action": "endAttempt", "requestId": 3, "token": "old", "outcome": "failed", "nowUs": 20}))["ok"], true);
        assert_eq!(r.run(&json!({"action": "endAttempt", "requestId": 3, "token": "old", "outcome": "success", "nowUs": 30}))["ok"], false);
        assert_eq!(r.run(&json!({"action": "endAttempt", "requestId": 3, "token": "ghost", "outcome": "failed", "nowUs": 30}))["ok"], false);
        let req = r.requests.get("3").unwrap();
        assert_eq!(req["attempts"][0]["failure"], "unknown");
    }

    #[test]
    fn throughput_and_bitrate_are_separate() {
        let mut req = new_request(4, "m1", false, 0);
        req["attempts"] = json!([new_attempt("t1", 0)]);
        set_relay_throughput(&mut req, "t1", "measured", Some(0));
        assert_eq!(s(&req["attempts"][0], "throughput"), "unattributedSharedCounter");
        assert!(req["attempts"][0]["throughputBytesPerSecond"].is_null());
        set_relay_throughput(&mut req, "t1", "measured", Some(2_000_000));
        set_media_bitrate(&mut req, Some(4_000_000));
        assert_eq!(media_bitrate_text(&req["attempts"][0]), "媒体标称 4000 kb/s");
        assert_eq!(i(&req["attempts"][0], "throughputBytesPerSecond"), 2_000_000);
    }

    #[test]
    fn ephemeral_preview_never_leaks_report() {
        let report = json!({"ephemeral": true, "requestId": 9, "outcome": "success", "stages": {}});
        let prev = build_preview(&report);
        assert_eq!(prev["ephemeral"], true);
        assert_eq!(prev["recorded"], false);
        assert_eq!(s(&prev, "message"), "incognitoSessionNotRecorded");
        assert!(prev.get("stages").is_none());
    }
}
