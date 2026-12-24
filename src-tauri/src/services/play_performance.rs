//! 播放性能诊断采样（对齐上游 `services/diagnostics/play_performance.dart`）。
//!
//! - 只维护当前窗口的计数与峰值，不保存逐帧记录，也不作为播放失败/自动换线依据；
//! - 回调间隔 ≥500ms、位置不变 ≥800ms、缓冲 ≥500ms 或慢帧 ≥3 次/单帧 ≥50ms 视为 notable；
//! - 正常每 30s 汇总一次，异常提前输出且至少间隔 10s；interrupt 忽略到指定时刻。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn f64f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
fn bf(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn frame_notable(slow_builds: i64, slow_rasters: i64, max_build_us: i64, max_raster_us: i64) -> bool {
    slow_builds >= 3 || slow_rasters >= 3 || max_build_us >= 50_000 || max_raster_us >= 50_000
}

pub fn sample_notable(v: &Value) -> bool {
    i64f(v, "maxCallbackGapMs") >= 500
        || i64f(v, "maxUnchangedPositionMs") >= 800
        || i64f(v, "maxBufferingMs") >= 500
        || frame_notable(
            i64f(v, "flutterSlowBuilds"),
            i64f(v, "flutterSlowRasters"),
            i64f(v, "maxBuildUs"),
            i64f(v, "maxRasterUs"),
        )
}

/// 输入完整状态 + 一条播放回调，返回更新后的状态。
pub fn apply_update(state: &Value, now_ms: i64, position_ms: i64, buffering: bool) -> Value {
    let mut out = state.clone();
    if !out.is_object() {
        out = json!({});
    }
    let ignore_until = i64f(&out, "ignoreUntilMs");
    if now_ms < ignore_until {
        if out.get("sample").is_none() {
            out["sample"] = json!({
                "fromMs": now_ms, "toMs": 0, "playerCallbacks": 0,
                "maxCallbackGapMs": 0, "maxUnchangedPositionMs": 0, "maxBufferingMs": 0,
                "flutterFrames": 0, "flutterSlowBuilds": 0, "flutterSlowRasters": 0,
                "maxBuildUs": 0, "maxRasterUs": 0,
            });
        }
        return out;
    }
    let mut sample = out.get("sample").cloned().unwrap_or_else(|| json!({
        "fromMs": now_ms, "toMs": 0, "playerCallbacks": 0,
        "maxCallbackGapMs": 0, "maxUnchangedPositionMs": 0, "maxBufferingMs": 0,
        "flutterFrames": 0, "flutterSlowBuilds": 0, "flutterSlowRasters": 0,
        "maxBuildUs": 0, "maxRasterUs": 0,
    }));
    let callbacks = i64f(&sample, "playerCallbacks") + 1;
    sample["playerCallbacks"] = json!(callbacks);

    let buffering_since = out.get("bufferingSinceMs").and_then(Value::as_i64);
    let last_callback = out.get("lastCallbackMs").and_then(Value::as_i64);
    let last_position = out.get("lastPositionMs").and_then(Value::as_i64);
    let last_change = out.get("lastChangeMs").and_then(Value::as_i64);

    // 先观察等待（缓冲优先）。
    if let Some(since) = buffering_since {
        let dur = now_ms - since;
        let max_b = i64f(&sample, "maxBufferingMs").max(dur);
        sample["maxBufferingMs"] = json!(max_b);
    } else if let Some(cb) = last_callback {
        let dur = now_ms - cb;
        let max_gap = i64f(&sample, "maxCallbackGapMs").max(dur);
        sample["maxCallbackGapMs"] = json!(max_gap);
    }

    if buffering {
        out["bufferingSinceMs"] = json!(buffering_since.unwrap_or(now_ms));
        out["lastCallbackMs"] = Value::Null;
        out["lastPositionMs"] = Value::Null;
        out["lastChangeMs"] = Value::Null;
        out["sample"] = sample;
        return out;
    }
    let gap = now_ms - last_callback.unwrap_or(now_ms);
    let change_ms = if gap >= 500 || Some(position_ms) != last_position {
        now_ms
    } else {
        last_change.unwrap_or(now_ms)
    };
    if gap < 500 && Some(position_ms) == last_position {
        let unchanged = now_ms - last_change.unwrap_or(now_ms);
        let max_u = i64f(&sample, "maxUnchangedPositionMs").max(unchanged);
        sample["maxUnchangedPositionMs"] = json!(max_u);
    }
    out["bufferingSinceMs"] = Value::Null;
    out["lastCallbackMs"] = json!(now_ms);
    out["lastPositionMs"] = json!(position_ms);
    out["lastChangeMs"] = json!(change_ms);
    out["sample"] = sample;
    out
}

/// 汇总判定：返回 `emit` 与新的空窗口状态。
pub fn take_decision(state: &Value, now_ms: i64, force: bool) -> Value {
    let mut sample = state.get("sample").cloned().unwrap_or(json!({}));
    let callbacks = i64f(&sample, "playerCallbacks");
    let frames = i64f(&sample, "flutterFrames");
    let max_gap = i64f(&sample, "maxCallbackGapMs");
    let max_buffering = i64f(&sample, "maxBufferingMs");
    let empty = callbacks == 0 && frames == 0 && max_gap == 0 && max_buffering == 0;
    if empty {
        return json!({ "emit": false, "sample": Value::Null, "state": state });
    }
    // 结算时补记当前等待。
    if let Some(buffering_since) = state.get("bufferingSinceMs").and_then(Value::as_i64) {
        let d = (now_ms - buffering_since).max(0);
        sample["maxBufferingMs"] = json!(i64f(&sample, "maxBufferingMs").max(d));
    } else if let Some(last_cb) = state.get("lastCallbackMs").and_then(Value::as_i64) {
        let d = (now_ms - last_cb).max(0);
        sample["maxCallbackGapMs"] = json!(i64f(&sample, "maxCallbackGapMs").max(d));
    }
    let notable = sample_notable(&sample);
    let last_alert = state.get("lastAlertMs").and_then(Value::as_i64);
    let alert = notable && last_alert.map(|t| now_ms - t >= 10_000).unwrap_or(true);
    let from = i64f(&sample, "fromMs");
    if !force && !alert && now_ms - from < 30_000 {
        return json!({ "emit": false, "sample": Value::Null, "state": state });
    }
    sample["toMs"] = json!(now_ms);
    let mut next = state.clone();
    if !next.is_object() {
        next = json!({});
    }
    if notable {
        next["lastAlertMs"] = json!(now_ms);
    }
    next["sample"] = json!({
        "fromMs": now_ms, "toMs": 0, "playerCallbacks": 0,
        "maxCallbackGapMs": 0, "maxUnchangedPositionMs": 0, "maxBufferingMs": 0,
        "flutterFrames": 0, "flutterSlowBuilds": 0, "flutterSlowRasters": 0,
        "maxBuildUs": 0, "maxRasterUs": 0,
    });
    next["bufferingSinceMs"] = Value::Null;
    next["lastCallbackMs"] = Value::Null;
    next["lastPositionMs"] = Value::Null;
    next["lastChangeMs"] = Value::Null;
    json!({ "emit": true, "sample": sample, "state": next })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "frameNotable" => json!({
            "notable": frame_notable(
                i64f(q, "slowBuilds"), i64f(q, "slowRasters"),
                i64f(q, "maxBuildUs"), i64f(q, "maxRasterUs"))
        }),
        "update" => {
            let state = q.get("state").unwrap_or(&Value::Null);
            let now = i64f(q, "nowMs");
            let pos = i64f(q, "positionMs");
            let buffering = bf(q, "buffering");
            apply_update(state, now, pos, buffering)
        }
        "frame" => {
            let mut state = q.get("state").cloned().unwrap_or_else(|| json!({}));
            let refresh = f64f(q, "refreshHz");
            let tracking = state.get("lastCallbackMs").and_then(Value::as_i64).is_some();
            if tracking && refresh.is_finite() && refresh > 0.0 {
                let budget_us = 1_000_000.0 / refresh;
                let mut sample = state.get("sample").cloned().unwrap_or_else(|| json!({}));
                let build = i64f(q, "buildUs");
                let raster = i64f(q, "rasterUs");
                sample["flutterFrames"] = json!(i64f(&sample, "flutterFrames") + 1);
                if (build as f64) > budget_us {
                    sample["flutterSlowBuilds"] = json!(i64f(&sample, "flutterSlowBuilds") + 1);
                }
                if (raster as f64) > budget_us {
                    sample["flutterSlowRasters"] = json!(i64f(&sample, "flutterSlowRasters") + 1);
                }
                sample["maxBuildUs"] = json!(i64f(&sample, "maxBuildUs").max(build));
                sample["maxRasterUs"] = json!(i64f(&sample, "maxRasterUs").max(raster));
                state["sample"] = sample;
            }
            state
        }
        "interrupt" => {
            let mut state = q.get("state").cloned().unwrap_or_else(|| json!({}));
            let ignore = i64f(q, "ignoreUntilMs");
            let prev = i64f(&state, "ignoreUntilMs");
            state["ignoreUntilMs"] = json!(prev.max(ignore));
            state["lastCallbackMs"] = Value::Null;
            state["lastPositionMs"] = Value::Null;
            state["lastChangeMs"] = Value::Null;
            state["bufferingSinceMs"] = Value::Null;
            state
        }
        "take" => take_decision(
            q.get("state").unwrap_or(&Value::Null),
            i64f(q, "nowMs"),
            bf(q, "force"),
        ),
        _ => json!({ "error": "unknown play_performance action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detects_callback_gap_and_buffering() {
        let mut st = json!({});
        st = apply_update(&st, 1000, 100, false);
        st = apply_update(&st, 1800, 100, false);
        assert_eq!(st["sample"]["maxCallbackGapMs"], 800);
        // 回调间隔 ≥500ms 会刷新 lastChangeMs，不算「位置停滞」
        assert_eq!(st["sample"]["maxUnchangedPositionMs"], 0);
        st = apply_update(&st, 1900, 100, false);
        assert_eq!(st["sample"]["maxUnchangedPositionMs"], 100);
        let r = take_decision(&st, 2000, false);
        assert_eq!(r["emit"], true);
        assert_eq!(r["sample"]["playerCallbacks"], 3);
    }

    #[test]
    fn interrupt_ignores_until_and_frame_budget() {
        let st = handle(&json!({"action": "interrupt", "state": {}, "ignoreUntilMs": 5000}));
        let st2 = apply_update(&st, 4000, 100, false);
        assert_eq!(st2["sample"]["playerCallbacks"], 0);
        let st3 = apply_update(&st2, 6000, 100, false);
        let st4 = handle(&json!({"action": "frame", "state": st3, "buildUs": 60000, "rasterUs": 1000, "refreshHz": 60.0}));
        assert_eq!(st4["sample"]["flutterSlowBuilds"], 1);
        assert_eq!(frame_notable(0, 0, 60000, 0), true);
    }
}
