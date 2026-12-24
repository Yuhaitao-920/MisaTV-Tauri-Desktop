//! 沉浸式 / 大屏布局指标与设计令牌（对齐上游 `lib/ui/immersive/immersive_metrics.dart`
//! 与 `immersive_tokens.dart`）。
//!
//! 桌面 Windows 端 `_isAndroid = false`、`kMisaTv = false`，因此 `short` 恒为 false；
//! 断点只由窗口尺寸决定，结果用于同步沉浸式页面的 CSS 变量与焦点反馈。

use serde_json::{json, Value};

fn clamp(v: f64, min: f64, max: f64) -> f64 {
    v.max(min).min(max)
}

pub fn metrics(width: f64, height: f64, top_padding: f64, side_padding: f64) -> Value {
    let compact = width < 720.0;
    let short = false; // 桌面 Windows 不受安卓矮屏规则影响
    let chrome_compact = compact || short || width < 1120.0;
    let use_rail = !compact && !short && width >= 900.0;
    let tv_narrow_short = false; // 桌面无 TV 版豁免
    let short_hero = short || tv_narrow_short;
    let top_bar_height = if compact {
        top_padding + (44.0 + 48.0) // 桌面非安卓
    } else if short {
        top_padding + 64.0
    } else {
        78.0
    };
    let content_top = if use_rail {
        top_padding + 28.0
    } else if compact || short {
        top_bar_height + 8.0
    } else {
        98.0
    };
    let gutter = (if compact { 14.0 } else if short { 24.0 } else { 56.0 }) + side_padding;
    let chrome_gutter = (if compact { 14.0 } else if short { 20.0 } else { 28.0 }) + side_padding;
    let wide_gutter = (if compact { 14.0 } else if short { 24.0 } else { 64.0 }) + side_padding;
    let hero_height = if compact && !short {
        height * 0.48
    } else if short_hero {
        clamp(height - content_top, 180.0, 420.0)
    } else if use_rail {
        clamp(height * 0.60, 320.0, 740.0)
    } else {
        clamp(height * 0.76, 420.0, 820.0)
    };
    let hero_title_scale = if compact {
        0.46
    } else if short_hero {
        0.52
    } else {
        clamp(hero_height / 580.0, 0.56, 1.0)
    };
    let shelf_card_width = if compact { 112.0 } else if short { 124.0 } else { 168.0 };
    let landscape_card_width = if compact { 224.0 } else if short { 248.0 } else { 296.0 };
    let live_tile_width = if compact {
        width - gutter * 2.0
    } else if short {
        200.0
    } else {
        232.0
    };
    json!({
        "compact": compact,
        "short": short,
        "chromeCompact": chrome_compact,
        "useRail": use_rail,
        "topPadding": top_padding,
        "railCollapsedWidth": 76.0,
        "railExpandedWidth": 232.0,
        "railSafeLeft": side_padding,
        "contentLeft": if use_rail { 76.0 + side_padding } else { 0.0 },
        "gutter": gutter,
        "chromeGutter": chrome_gutter,
        "wideGutter": wide_gutter,
        "topBarHeight": top_bar_height,
        "contentTop": content_top,
        "heroInset": if use_rail { gutter } else if compact { 14.0 } else if short_hero { 32.0 } else { 64.0 },
        "heroBottom": if compact { 20.0 } else if short_hero || height < 640.0 { 26.0 } else { 40.0 },
        "heroHeight": hero_height,
        "heroTitleScale": hero_title_scale,
        "shelfCardWidth": shelf_card_width,
        "shelfHeight": shelf_card_width * 1.5 + 94.0,
        "landscapeCardWidth": landscape_card_width,
        "landscapeShelfHeight": landscape_card_width * 9.0 / 16.0 + 44.0,
        "posterMaxExtent": if compact { 110.0 } else if short { 128.0 } else { 210.0 },
        "cardExtent": if compact { 270.0 } else if short { 250.0 } else { 400.0 },
        "categoryCardExtent": if compact { 280.0 } else if short { 260.0 } else { 410.0 },
        "liveTileWidth": live_tile_width,
        "heroTitleSize": if compact { 30.0 } else if short_hero { 40.0 } else { 58.0 },
        "detailTitleSize": if compact { Some(28.0) } else if short_hero { Some(32.0) } else { None::<f64> },
    })
}

pub fn tokens() -> Value {
    json!({
        "colors": {
            "canvas": "#101216",
            "surface1": "#191C22",
            "surface2": "#252932",
            "stroke": "rgba(255,255,255,0.10)",
            "strokeStrong": "rgba(255,255,255,0.22)",
            "scrimBottom": "rgba(0,0,0,0.92)",
            "heroScrimLeft": "rgba(16,18,22,0.95)",
            "focusGlowAlpha": 0.42,
        },
        "font": {
            "display": 58, "h1": 40, "h2": 28, "h3": 22,
            "body": 16, "label": 15, "caption": 13,
        },
        "radius": {
            "card": 8, "wideCard": 10, "button": 8, "sheet": 16, "pill": 999,
        },
        "space": { "4": 4, "8": 8, "12": 12, "16": 16, "24": 24, "32": 32, "48": 48 },
        "focus": {
            "scaleCard": 1.08, "scaleButton": 1.035, "scaleChip": 1.025,
            "ringWidth": 3, "focusDurationMs": 145, "blurRadius": 30, "shadowOffsetY": 12,
        },
    })
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "metrics" => metrics(
            q.get("width").and_then(Value::as_f64).unwrap_or(1280.0),
            q.get("height").and_then(Value::as_f64).unwrap_or(720.0),
            q.get("topPadding").and_then(Value::as_f64).unwrap_or(0.0),
            q.get("sidePadding").and_then(Value::as_f64).unwrap_or(0.0),
        ),
        "tokens" => tokens(),
        _ => json!({ "error": "unknown immersive_metrics action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_breakpoints() {
        let wide = metrics(1280.0, 720.0, 0.0, 0.0);
        assert_eq!(wide["useRail"], true);
        assert_eq!(wide["compact"], false);
        assert_eq!(wide["gutter"], 56.0);
        assert_eq!(wide["contentLeft"], 76.0);
        let narrow = metrics(640.0, 480.0, 0.0, 0.0);
        assert_eq!(narrow["compact"], true);
        assert_eq!(narrow["useRail"], false);
        assert_eq!(narrow["gutter"], 14.0);
        assert_eq!(narrow["heroHeight"], 480.0 * 0.48);
    }

    #[test]
    fn tokens_match_upstream() {
        let t = tokens();
        assert_eq!(t["colors"]["canvas"], "#101216");
        assert_eq!(t["focus"]["scaleCard"], 1.08);
        assert_eq!(t["radius"]["sheet"], 16);
    }
}
