//! 蜘蛛原生配置对话框视图树与对比度（对齐 `lib/ui/widgets/spider_dialog_view.dart`）。
//!
//! aowu / wex 的配置中心是原生 Android 弹窗，桌面端由 stub 捕获视图树后经事件推过来；
//! 这里把 LinearLayout / TextView / EditText / Button 映射成可渲染节点并判定对比度，
//! 用户操作经宿主回传 `performClick()` / `setText()`。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> u32 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0) as u32
}

/// sRGB 通道线性化 + WCAG 相对亮度。
fn channel_luminance(c: u8) -> f64 {
    let v = c as f64 / 255.0;
    if v <= 0.03928 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

pub fn relative_luminance(rgb: u32) -> f64 {
    let r = ((rgb >> 16) & 0xff) as u8;
    let g = ((rgb >> 8) & 0xff) as u8;
    let b = (rgb & 0xff) as u8;
    0.2126 * channel_luminance(r) + 0.7152 * channel_luminance(g) + 0.0722 * channel_luminance(b)
}

/// alpha 混合前景与背景后计算对比度；低于 4.5 时改用主题 onSurface。
pub fn readable_text_color(fg: u32, bg: u32, alpha: f64) -> (u32, bool) {
    let a = alpha.clamp(0.0, 1.0);
    let blend = |shift: u32| {
        let f = ((fg >> shift) & 0xff) as f64;
        let b = ((bg >> shift) & 0xff) as f64;
        (f * a + b * (1.0 - a)).round() as u32
    };
    let mixed = (blend(16) << 16) | (blend(8) << 8) | blend(0);
    let lf = relative_luminance(mixed);
    let lb = relative_luminance(bg);
    let contrast = if lf > lb { (lf + 0.05) / (lb + 0.05) } else { (lb + 0.05) / (lf + 0.05) };
    if contrast >= 4.5 { (fg, true) } else { (bg, false) }
}

/// 节点视图类型与交互映射。
pub fn node_view(q: &Value) -> Value {
    let kind = s(q, "type");
    let node_type = match kind {
        "EditText" => "textField",
        "Switch" | "CompoundButton" => "switch",
        "TextView" | "Button" | "CheckBox" | "RadioButton" => "text",
        _ => if q.get("children").is_some() { "group" } else { "text" },
    };
    let orientation = if i(q, "orientation") == 0 { "row" } else { "column" };
    let host_action = match node_type {
        "textField" => "input",
        "switch" => "check",
        "group" => "container",
        _ => if b(q, "clickable") { "click" } else { "none" },
    };
    // 上游 models/spider_dialog.dart::SpiderDialogNode：editable / singleLine / gravity / isText。
    let editable = b(q, "editable");
    let single_line = b(q, "singleLine");
    let gravity = i(q, "gravity");
    let is_text = matches!(kind, "TextView" | "Button" | "EditText");
    json!({
        "nodeType": node_type,
        "orientation": orientation,
        "hostAction": host_action,
        "text": s(q, "text"),
        "hint": s(q, "hint"),
        "clickable": b(q, "clickable"),
        "editable": editable,
        "singleLine": single_line,
        "gravity": gravity,
        "isText": is_text,
    })
}

/// 对话框展示决策：事件在到达前已被 dismissed 时跳过，不弹窗。
pub fn dialog_decision(q: &Value) -> Value {
    let dismissed = b(q, "dismissed");
    let cancelable = b(q, "cancelable");
    let title = s(q, "title");
    let fallback_title = if !s(q, "image").is_empty() { "网盘扫码登录" } else { "" };
    json!({
        "show": !dismissed,
        "showCloseButton": cancelable,
        "title": if title.is_empty() { fallback_title } else { title },
        "hasTree": q.get("tree").is_some(),
        "buttonCount": q.get("buttons").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0),
    })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "dialogDecision",
    };
    match action {
        "nodeView" => node_view(q),
        "readableTextColor" => {
            let (color, ok) = readable_text_color(
                i(q, "foreground"),
                i(q, "background"),
                q.get("alpha").and_then(Value::as_f64).unwrap_or(1.0),
            );
            json!({ "color": color, "readable": ok })
        }
        _ => dialog_decision(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wcag_contrast_and_fallback() {
        let (c, ok) = readable_text_color(0x000000, 0xffffff, 1.0);
        assert_eq!(ok, true);
        assert_eq!(c, 0x000000);
        let (c, ok) = readable_text_color(0xeeeeee, 0xffffff, 1.0);
        assert_eq!(ok, false);
        assert_eq!(c, 0xffffff);
    }

    #[test]
    fn node_and_dialog_decisions() {
        assert_eq!(node_view(&json!({ "type": "EditText", "hint": "用户名" }))["hostAction"], "input");
        assert_eq!(node_view(&json!({ "type": "Switch", "clickable": true }))["hostAction"], "check");
        assert_eq!(node_view(&json!({ "orientation": 1, "children": [] }))["nodeType"], "group");
        assert_eq!(dialog_decision(&json!({ "dismissed": true }))["show"], false);
        assert_eq!(dialog_decision(&json!({ "image": "abc", "buttons": [1, 2] }))["title"], "网盘扫码登录");
        assert_eq!(dialog_decision(&json!({ "image": "abc", "buttons": [1, 2] }))["buttonCount"], 2);
    }

    #[test]
    fn node_spider_dialog_fields() {
        let n = node_view(&json!({
            "type": "EditText", "editable": true, "singleLine": true, "gravity": 16
        }));
        assert_eq!(n["editable"], true);
        assert_eq!(n["singleLine"], true);
        assert_eq!(n["gravity"], 16);
        assert_eq!(n["isText"], true);
        assert_eq!(node_view(&json!({ "type": "View" }))["editable"], false);
        assert_eq!(node_view(&json!({ "type": "View" }))["singleLine"], false);
    }
}
