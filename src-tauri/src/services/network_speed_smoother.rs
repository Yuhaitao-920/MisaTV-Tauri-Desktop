//! 播放器详情实时网速平滑器（对齐上游 `services/player/network_speed_smoother.dart`）。
//!
//! - 7 次采样滑动窗口，前 3 次不展示，开局取窗口最低值避开关键帧尖峰；
//! - 超过 1Gbps 的采样钳到上限；相对中位数 >4 倍且差值 >50Mbps 视为尖峰，改用中位数；
//! - 指数平滑上升 alpha=0.22、下降 alpha=0.45；0 或负值重置状态。

use serde_json::{json, Value};

const WINDOW: usize = 7;
const MIN_SAMPLES: usize = 3;
const MAX_BITS: i64 = 1_000_000_000;
const OUTLIER_RATIO: i64 = 4;
const OUTLIER_DELTA: i64 = 50_000_000;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

/// 返回新的平滑值；`samples` 为最近至多 7 次采样，`value` 为上一次平滑值。
pub fn smooth(samples: &[i64], prev_value: i64) -> i64 {
    if samples.is_empty() {
        return 0;
    }
    let last = *samples.last().unwrap_or(&0);
    if last <= 0 {
        return 0;
    }
    let mut window: Vec<i64> = samples
        .iter()
        .rev()
        .take(WINDOW)
        .map(|x| (*x).clamp(0, MAX_BITS))
        .collect();
    window.reverse();
    if window.len() < MIN_SAMPLES {
        return 0;
    }
    let mut sorted = window.clone();
    sorted.sort_unstable();
    let median = sorted[sorted.len() / 2];
    let mut target = *window.last().unwrap_or(&0);
    if target > median.saturating_mul(OUTLIER_RATIO)
        && target.saturating_sub(median) > OUTLIER_DELTA
    {
        target = median;
    }
    if prev_value <= 0 {
        return sorted[0];
    }
    let alpha = if target > prev_value { 0.22 } else { 0.45 };
    (prev_value as f64 + (target - prev_value) as f64 * alpha).round() as i64
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "reset" => json!({ "value": 0, "samples": [] }),
        "add" => {
            let mut samples: Vec<i64> = q
                .get("samples")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_i64).map(|x| x.clamp(0, MAX_BITS)).collect())
                .unwrap_or_default();
            let prev = i64f(q, "value");
            let bits = i64f(q, "bits");
            if bits <= 0 {
                samples.clear();
                return json!({ "value": 0, "samples": samples });
            }
            samples.push(bits.clamp(0, MAX_BITS));
            if samples.len() > WINDOW {
                samples.drain(..samples.len() - WINDOW);
            }
            let value = smooth(&samples, prev);
            json!({ "value": value, "samples": samples })
        }
        "smooth" => {
            let samples: Vec<i64> = q
                .get("samples")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_i64).collect())
                .unwrap_or_default();
            json!({ "value": smooth(&samples, i64f(q, "value")) })
        }
        _ => json!({ "error": "unknown network_speed_smoother action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn first_screen_uses_minimum_and_clamps_spike() {
        let r = handle(&json!({"action": "add", "samples": [1_000_000, 2_000_000], "bits": 900_000_000}));
        // 第 3 次采样起展示，开局取窗口最小值
        assert_eq!(r["value"], 1_000_000);
        let r2 = handle(&json!({"action": "add", "samples": [1_000_000i64, 2_000_000, 9_000_000_000i64], "bits": 3_000_000}));
        // 前两次不展示；第 3 次开局取窗口最小值，9Gbps 采样被钳到 1Gbps
        assert_eq!(r2["value"], 1_000_000);
        assert_eq!(r2["samples"][2], 1_000_000_000);
    }

    #[test]
    fn outlier_replaced_by_median_and_zero_resets() {
        let samples = vec![10_000_000, 10_000_000, 10_000_000, 10_000_000, 10_000_000, 10_000_000, 900_000_000];
        assert_eq!(smooth(&samples, 10_000_000), 10_000_000);
        assert_eq!(smooth(&[], 10_000_000), 0);
        assert_eq!(smooth(&[0], 10_000_000), 0);
    }
}
