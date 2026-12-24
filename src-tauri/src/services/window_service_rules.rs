//! 桌面窗口生命周期与启动尺寸（对齐 `lib/core/platform/window_service_io.dart`）。
//!
//! - 自绘标题栏仅 Windows 启用；关窗先跑清理 hook（3s），再 destroy（2s），且只跑一次。
//! - 默认窗口尺寸按主屏工作区 50% 等比推算（2K 基准 1280×820），最小 420×380
//!   保证 Win+← 分屏可用；记忆尺寸按当前工作区收一收，避免换小屏后窗口比屏幕大。

use serde_json::{json, Value};

pub const BASE_WIDTH: f64 = 1280.0;
pub const BASE_HEIGHT: f64 = 820.0;
pub const MIN_WIDTH: f64 = 420.0;
pub const MIN_HEIGHT: f64 = 380.0;
pub const MAX_WIDTH: f64 = 1920.0;
pub const SHUTDOWN_HOOK_TIMEOUT_MS: i64 = 3000;
pub const DESTROY_TIMEOUT_MS: i64 = 2000;

fn f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 默认尺寸：工作区宽度 50%，clamp 420..1920；高度按 1280:820 比例，
/// clamp(min(380, work*0.9), work*0.9)。拿不到工作区时回退 1280×820。
pub fn default_window_size(q: &Value) -> Value {
    let work_w = f(q, "workWidth");
    let work_h = f(q, "workHeight");
    if work_w <= 0.0 || work_h <= 0.0 {
        return json!({ "width": BASE_WIDTH as i64, "height": BASE_HEIGHT as i64 });
    }
    let width = (work_w * 0.5).clamp(MIN_WIDTH, MAX_WIDTH);
    let max_h = work_h * 0.9;
    let min_h = MIN_HEIGHT.min(max_h);
    let height = (width * BASE_HEIGHT / BASE_WIDTH).clamp(min_h, max_h);
    json!({ "width": width.round() as i64, "height": height.round() as i64 })
}

/// 启动尺寸：记住过就用记忆值，并按当前工作区收一收。
pub fn startup_window_size(q: &Value) -> Value {
    let remembered_w = f(q, "rememberedWidth");
    let remembered_h = f(q, "rememberedHeight");
    if remembered_w <= 0.0 || remembered_h <= 0.0 {
        return default_window_size(q);
    }
    let work_w = f(q, "workWidth");
    let work_h = f(q, "workHeight");
    if work_w <= 0.0 || work_h <= 0.0 {
        return json!({ "width": remembered_w.round() as i64, "height": remembered_h.round() as i64 });
    }
    let min_w = MIN_WIDTH.min(work_w);
    let min_h = MIN_HEIGHT.min(work_h);
    json!({
        "width": remembered_w.clamp(min_w, work_w).round() as i64,
        "height": remembered_h.clamp(min_h, work_h).round() as i64,
    })
}

pub fn close_decision(q: &Value) -> Value {
    let closing = b(q, "closing");
    if closing {
        return json!({ "runHook": false, "destroy": false, "reason": "alreadyClosing" });
    }
    json!({
        "runHook": b(q, "hasShutdownHook"),
        "destroy": true,
        "hookTimeoutMs": SHUTDOWN_HOOK_TIMEOUT_MS,
        "destroyTimeoutMs": DESTROY_TIMEOUT_MS,
        "customChrome": b(q, "windows"),
    })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "startupWindowSize",
    };
    match action {
        "defaultWindowSize" => default_window_size(q),
        "closeDecision" => close_decision(q),
        _ => startup_window_size(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_scales_with_work_area_and_clamps() {
        let r = default_window_size(&json!({ "workWidth": 2560, "workHeight": 1440 }));
        assert_eq!(r["width"], 1280);
        assert_eq!(r["height"], 820);
        let small = default_window_size(&json!({ "workWidth": 1366, "workHeight": 768 }));
        assert_eq!(small["width"], 683);
        assert_eq!(small["height"], 438);
        let fallback = default_window_size(&json!({}));
        assert_eq!(fallback["width"], 1280);
        let shrink = startup_window_size(&json!({ "rememberedWidth": 1920, "rememberedHeight": 1230, "workWidth": 960, "workHeight": 620 }));
        assert_eq!(shrink["width"], 960);
        assert_eq!(shrink["height"], 620);
    }

    #[test]
    fn close_runs_once() {
        let first = close_decision(&json!({ "closing": false, "hasShutdownHook": true, "windows": true }));
        assert_eq!(first["runHook"], true);
        assert_eq!(first["customChrome"], true);
        assert_eq!(close_decision(&json!({ "closing": true }))["destroy"], false);
    }
}
