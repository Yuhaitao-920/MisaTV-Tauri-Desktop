//! 播放器控制栏按钮偏好（对齐上游 `player_assistant_prefs.dart` 1.7.3+22 的 pinned 分组）。
//!
//! - `playbackControl` = refresh / volume，`menuOnly` = diagnosis / settings；
//! - 用户主动开启的工具写入 `pinned`，窄窗仍保留；关闭时同时移除 pinned；
//! - 设置入口永不被隐藏；旧配置无 pinned 时沿用自动折叠；
//! - 分组：内容工具 / 播放控制 / 仅在「更多」显示。

use serde_json::{json, Value};

const ORDER: &[&str] = &[
    "episodes", "lines", "danmaku", "subtitles", "audio", "skip",
    "details", "diagnosis", "settings", "speed", "refresh", "volume",
];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn is_action(id: &str) -> bool {
    ORDER.contains(&id)
}

pub fn is_playback_control(id: &str) -> bool {
    matches!(id, "refresh" | "volume")
}

pub fn is_menu_only(id: &str) -> bool {
    matches!(id, "diagnosis" | "settings")
}

pub fn effective_order(order: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for id in order {
        if is_action(id) && !out.iter().any(|x| x == id) {
            out.push(id.clone());
        }
    }
    for id in ORDER {
        let id = (*id).to_string();
        if !out.contains(&id) { out.push(id); }
    }
    out
}

fn str_array(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| {
        a.iter().filter_map(Value::as_str)
            .filter(|x| is_action(x))
            .map(|x| x.to_string()).collect()
    }).unwrap_or_default()
}

pub fn set_visible(prefs: &Value, id: &str, visible: bool) -> Value {
    if id == "settings" || !is_action(id) {
        return prefs.clone();
    }
    let mut hidden: Vec<String> = str_array(prefs.get("hidden"))
        .into_iter().filter(|x| x != id && x != "settings").collect();
    let mut pinned: Vec<String> = str_array(prefs.get("pinned"))
        .into_iter().filter(|x| x != id).collect();
    if visible {
        if !is_playback_control(id) && !is_menu_only(id) {
            pinned.push(id.to_string());
        }
    } else {
        hidden.push(id.to_string());
    }
    json!({ "order": effective_order(&str_array(prefs.get("order"))), "hidden": hidden, "pinned": pinned })
}

/// 载入旧配置：补 effectiveOrder、过滤非法 hidden、按 hidden 过滤 pinned。
pub fn load(prefs: &Value) -> Value {
    let order = effective_order(&str_array(prefs.get("order")));
    let hidden: Vec<String> = str_array(prefs.get("hidden"))
        .into_iter().filter(|x| x != "settings").collect();
    let pinned: Vec<String> = str_array(prefs.get("pinned"))
        .into_iter().filter(|x| !hidden.contains(x) && !is_playback_control(x) && !is_menu_only(x)).collect();
    json!({ "order": order, "hidden": hidden, "pinned": pinned })
}

/// 对齐 `showChromeSettings` 的分组与可见性判定。
pub fn action_row_state(prefs: &Value, id: &str, available: bool, bar: &[String], mobile: bool) -> Value {
    let hidden = str_array(prefs.get("hidden"));
    let pinned = str_array(prefs.get("pinned"));
    let group = if is_playback_control(id) {
        "播放控制"
    } else if is_menu_only(id) {
        "仅在「更多」显示"
    } else {
        "内容工具"
    };
    let visible = !hidden.contains(&id.to_string());
    let shown = visible && available
        && (is_playback_control(id) || is_menu_only(id) || bar.iter().any(|x| x == id)
            || (mobile && id == "skip") || pinned.contains(&id.to_string()));
    let hint = if !available {
        "当前内容不可用"
    } else if id == "settings" {
        "始终保留"
    } else if pinned.contains(&id.to_string()) {
        "已固定，窄窗也显示"
    } else if is_menu_only(id) {
        "仅在「更多」菜单显示"
    } else {
        ""
    };
    json!({ "id": id, "group": group, "visible": visible, "shown": shown, "hint": hint, "pinned": pinned.contains(&id.to_string()) })
}

/// 上游 `_PlayerPageState._onPointerMove` 与 mdkDash 诊断判定 1:1 委托。
pub fn chrome_pointer_v374(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::chrome_pointer_decision_delegate(q)
}
pub fn mdk_dash_v374(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::mdk_dash_decision_delegate(q)
}

/// 上游 `_TransferSectionState.build`、`_PlayerPageState` 采样闭包与 `_unevenCadence` 1:1 委托。
pub fn transfer_section_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("transferSectionText", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn transfer_sample_valid(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("transferSampleValid", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn uneven_cadence_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("unevenCadence", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "transferSectionV375" => transfer_section_v375(q),
        "transferSampleValid" => transfer_sample_valid(q),
        "unevenCadenceV375" => uneven_cadence_v375(q),
        "chromePointerDecision" => chrome_pointer_v374(q),
        "mdkDashDecision" => mdk_dash_v374(q),
        "setVisible" => set_visible(q.get("prefs").unwrap_or(&Value::Null), s(q, "id"), q.get("visible").and_then(Value::as_bool).unwrap_or(false)),
        "load" => load(q.get("prefs").unwrap_or(q)),
        "effectiveOrder" => json!({ "order": effective_order(&str_array(q.get("order"))) }),
        "actionRow" => {
            let bar = str_array(q.get("bar"));
            action_row_state(q.get("prefs").unwrap_or(&Value::Null), s(q, "id"),
                q.get("available").and_then(Value::as_bool).unwrap_or(true),
                &bar, q.get("mobile").and_then(Value::as_bool).unwrap_or(false))
        }
        "groups" => {
            let order = effective_order(&str_array(q.get("order")));
            json!({
                "内容工具": order.iter().filter(|x| !is_playback_control(x) && !is_menu_only(x)).collect::<Vec<_>>(),
                "播放控制": order.iter().filter(|x| is_playback_control(x)).collect::<Vec<_>>(),
                "仅在「更多」显示": order.iter().filter(|x| is_menu_only(x)).collect::<Vec<_>>(),
            })
        }
        _ => json!({ "error": "unknown player_chrome_prefs action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_visible_updates_pinned_and_protects_settings() {
        let base = load(&json!({ "order": ORDER, "hidden": [], "pinned": [] }));
        let on = set_visible(&base, "danmaku", true);
        assert_eq!(on["pinned"], json!(["danmaku"]));
        let off = set_visible(&on, "danmaku", false);
        assert_eq!(off["hidden"], json!(["danmaku"]));
        assert_eq!(off["pinned"], json!([]));
        assert_eq!(set_visible(&base, "settings", false), base);
        let pv = set_visible(&base, "volume", true);
        assert_eq!(pv["pinned"], json!([]));
    }

    #[test]
    fn load_filters_legacy_hidden_and_pinned() {
        let p = load(&json!({
            "order": ["danmaku", "settings"],
            "hidden": ["settings", "bogus", "lines"],
            "pinned": ["lines", "volume", "danmaku"]
        }));
        assert_eq!(p["hidden"], json!(["lines"]));
        assert_eq!(p["pinned"], json!(["danmaku"]));
        assert_eq!(p["order"].as_array().unwrap().len(), ORDER.len());
    }

    #[test]
    fn narrow_window_keeps_pinned_tool() {
        let p = load(&json!({ "pinned": ["danmaku"] }));
        let r = action_row_state(&p, "danmaku", true, &[], false);
        assert_eq!(r["shown"], true);
        assert_eq!(r["group"], "内容工具");
        assert_eq!(action_row_state(&p, "settings", true, &[], false)["shown"], true);
        assert_eq!(action_row_state(&p, "lines", true, &[], false)["shown"], false);
    }
}
