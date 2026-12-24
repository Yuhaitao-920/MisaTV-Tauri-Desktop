//! 对齐上游 `core/theme/app_theme.dart` 与 `ui/widgets/follow_center/follow_theme.dart`：
//! 页面边距档位、字体回退栈、明暗 AppTheme 色板与追剧 FollowPalette 色板。
use serde_json::{json, Value};

/// 对齐 AppTheme.pageGutter(width)。
pub fn page_gutter(width: f64) -> f64 {
    if width < 600.0 {
        16.0
    } else if width < 1080.0 {
        24.0
    } else {
        32.0
    }
}

pub const FONT_FALLBACK: [&str; 5] = [
    "Microsoft YaHei UI",
    "Microsoft YaHei",
    "Segoe UI",
    "Segoe UI Emoji",
    "sans-serif",
];

fn rgba(argb: u32) -> String {
    let a = (argb >> 24) & 0xff;
    let r = (argb >> 16) & 0xff;
    let g = (argb >> 8) & 0xff;
    let b = argb & 0xff;
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("rgba({r}, {g}, {b}, {:.3})", a as f64 / 255.0)
    }
}

fn app_palette(dark: bool) -> Value {
    if dark {
        json!({
            "canvas": "#101216", "surface": "#191C22", "onSurface": "#F3F4F6",
            "surfaceVariant": "#0D0F12", "surfaceContainerLow": "#171A20",
            "surfaceContainer": "#1D2027", "surfaceContainerHigh": "#252932",
            "surfaceContainerHighest": "#313641", "outline": "#343842",
            "divider": "#292D35", "scaffold": "#0D0F12",
        })
    } else {
        json!({
            "canvas": "#F5F6F8", "surface": "#FFFFFF", "onSurface": "#171A22",
            "surfaceVariant": "#FFFFFF", "surfaceContainerLow": "#FFFFFF",
            "surfaceContainer": "#F1F3F7", "surfaceContainerHigh": "#E9EDF3",
            "surfaceContainerHighest": "#DFE4EB", "outline": "#DDE0E6",
            "divider": "#E4E7EC", "scaffold": "#FFFFFF",
        })
    }
}

fn follow_palette(dark: bool) -> Value {
    let c = if dark {
        [
            0xFF0F130D, 0xFF171C14, 0xFF1F281C, 0xFF1B2318, 0xFF2B3327,
            0xFF3A4634, 0xFFE9F0E4, 0xFFA7B5A0, 0xFF768271, 0xFF8FBF8F,
            0xFF10160E, 0x298FBF8F, 0xFFF28B82, 0x24F28B82, 0xFFE0A27E,
            0x26E0A27E, 0xFF8FB4E8, 0x247EA6E0, 0x8C000000, 0x66000000,
        ]
    } else {
        [
            0xFFF3F7F0, 0xFFF8FAF6, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFDCE5D6,
            0xFFBCCAB5, 0xFF182015, 0xFF53604D, 0xFF7C8976, 0xFF4F7F52,
            0xFFFFFFFF, 0x1F4F7F52, 0xFFB3261E, 0x1FB3261E, 0xFF9A5B20,
            0x1F9A5B20, 0xFF3D69A3, 0x1F3D69A3, 0x52000000, 0x26000000,
        ]
    };
    let keys = [
        "background", "surface", "surfaceRaised", "inputBackground", "outline",
        "outlineStrong", "text", "textMuted", "textFaint", "accent",
        "onAccent", "accentSoft", "danger", "dangerSoft", "warning",
        "warningSoft", "info", "infoSoft", "scrim", "shadow",
    ];
    let mut out = serde_json::Map::new();
    for (k, v) in keys.iter().zip(c.iter()) {
        out.insert((*k).to_string(), json!(rgba(*v)));
    }
    Value::Object(out)
}

pub fn css_variables(dark: bool) -> String {
    let app = app_palette(dark);
    let follow = follow_palette(dark);
    let mut lines = vec![
        format!("--page-gutter: {}px;", page_gutter(1280.0)),
        format!("--font-body: '{}', '{}', '{}', '{}', sans-serif;",
            FONT_FALLBACK[0], FONT_FALLBACK[1], FONT_FALLBACK[2], FONT_FALLBACK[3]),
    ];
    for (k, v) in app.as_object().unwrap() {
        lines.push(format!("--app-{}: {};", k, v.as_str().unwrap_or("")));
    }
    for (k, v) in follow.as_object().unwrap() {
        lines.push(format!("--follow-{}: {};", k, v.as_str().unwrap_or("")));
    }
    lines.join("\n")
}

pub fn handle(q: &Value) -> Value {
    let dark = q.get("dark").and_then(Value::as_bool).unwrap_or(true);
    match q.get("action").and_then(Value::as_str).unwrap_or("palette") {
        "pageGutter" => json!({ "gutter": page_gutter(q.get("width").and_then(Value::as_f64).unwrap_or(1280.0)) }),
        "cssVariables" => json!({ "css": css_variables(dark) }),
        "follow" => follow_palette(dark),
        _ => json!({
            "dark": dark,
            "gutter": page_gutter(q.get("width").and_then(Value::as_f64).unwrap_or(1280.0)),
            "fontFallback": FONT_FALLBACK,
            "app": app_palette(dark),
            "follow": follow_palette(dark),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gutter_breaks_match_upstream() {
        assert_eq!(page_gutter(599.0), 16.0);
        assert_eq!(page_gutter(600.0), 24.0);
        assert_eq!(page_gutter(1079.0), 24.0);
        assert_eq!(page_gutter(1080.0), 32.0);
    }

    #[test]
    fn follow_palette_alpha_conversion() {
        let dark = follow_palette(true);
        assert_eq!(dark["background"], "#0F130D");
        assert_eq!(dark["accent"], "#8FBF8F");
        assert_eq!(dark["accentSoft"], "rgba(143, 191, 143, 0.161)");
        assert_eq!(follow_palette(false)["danger"], "#B3261E");
    }

    #[test]
    fn css_variables_include_both_palettes() {
        let css = css_variables(true);
        assert!(css.contains("--app-canvas: #101216;"));
        assert!(css.contains("--follow-accent: #8FBF8F;"));
        assert!(css.contains("--page-gutter: 32px;"));
    }
}
