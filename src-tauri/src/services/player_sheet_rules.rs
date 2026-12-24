//! 播放面板统一行与开关几何（对齐上游 `lib/ui/pages/player/player_sheet.dart` 1.7.3+22 改动）。
//!
//! - 图标固定 22 / 26 宽度，文字与图标同列对齐；
//! - 单一开关与普通菜单项共享图标、文本、点击范围和焦点，不再拆成独立 `SwitchListTile` 焦点节点；
//! - 箭头 / 开关共用最小 60px 列，书签等多按钮行按内容宽度展开。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn tile_geometry(tv: bool, has_trailing: bool, multi_button: bool) -> Value {
    let icon = if tv { 26 } else { 22 };
    json!({
        "iconWidth": icon,
        "gap": 16,
        "trailingMinWidth": if has_trailing && !multi_button { 60 } else { 0 },
        "trailingCentered": has_trailing && !multi_button,
    })
}

pub fn switch_tile_spec(q: &Value) -> Value {
    let value = q.get("value").and_then(Value::as_bool).unwrap_or(false);
    let title = s(q, "title");
    let subtitle = s(q, "subtitle");
    let leading = s(q, "leading");
    json!({
        "sharedFocus": true,
        "separateSwitchFocus": false,
        "leading": leading,
        "title": title,
        "subtitle": subtitle,
        "value": value,
        "accessibilityLabel": if subtitle.is_empty() { title.to_string() } else { format!("{title}：{subtitle}") },
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "tileGeometry" => tile_geometry(
            q.get("tv").and_then(Value::as_bool).unwrap_or(false),
            q.get("hasTrailing").and_then(Value::as_bool).unwrap_or(false),
            q.get("multiButton").and_then(Value::as_bool).unwrap_or(false),
        ),
        "switchTile" => switch_tile_spec(q),
        "danmakuTileSubtitle" => {
            let danmaku = q.get("danmaku").and_then(Value::as_bool).unwrap_or(false);
            let phone = q.get("phone").and_then(Value::as_bool).unwrap_or(false);
            let status = s(q, "status");
            json!({
                "subtitle": if danmaku && !phone {
                    format!("{status} · 搜索弹幕与显示设置")
                } else {
                    status.to_string()
                }
            })
        }
        "saveChromeHint" => {
            let saved = q.get("saved").and_then(Value::as_bool).unwrap_or(true);
            json!({
                "toast": if saved { "" } else { "按钮设置未能保存，本次播放仍然生效" },
                "appliedLocally": true,
            })
        }
        _ => json!({ "error": "unknown player_sheet_rules action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_aligns_icons_and_trailing() {
        assert_eq!(tile_geometry(false, true, false)["iconWidth"], 22);
        assert_eq!(tile_geometry(true, true, false)["iconWidth"], 26);
        assert_eq!(tile_geometry(false, true, false)["trailingMinWidth"], 60);
        assert_eq!(tile_geometry(false, true, true)["trailingMinWidth"], 0);
    }

    #[test]
    fn switch_tile_shares_focus_and_danmaku_hint() {
        let s = switch_tile_spec(&json!({ "title": "显示弹幕", "subtitle": "自动匹配", "value": true, "leading": "subtitles" }));
        assert_eq!(s["sharedFocus"], true);
        assert_eq!(s["separateSwitchFocus"], false);
        assert_eq!(handle(&json!({ "action": "danmakuTileSubtitle", "danmaku": true, "phone": false, "status": "弹幕开" }))["subtitle"], "弹幕开 · 搜索弹幕与显示设置");
        assert_eq!(handle(&json!({ "action": "saveChromeHint", "saved": false }))["toast"], "按钮设置未能保存，本次播放仍然生效");
    }
}
