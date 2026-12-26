//! 直播播放器三层按键分派（对齐上游 `ui/pages/player/live_player_key_map.dart`）。
//!
//! 三层：`panel`（只认返回键关面板）、`chrome`（方向键交回焦点遍历）、`root`（完整快捷键）。
//! `tvSemantics=false` 时不新增任何按键，桌面原有快捷键（数字键 / ↑↓ 音量 / M / Enter / Esc /
//! H·F1）逐条保持原语义；`tvSemantics=true` 时 ↑↓ 换台、OK 呼出频道、菜单呼出聚合面板。

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveKeyLayer {
    Panel,
    Chrome,
    Root,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TvIntent {
    None,
    Up,
    Down,
    Left,
    Right,
    Ok,
    Menu,
    Back,
    PlayPause,
    Stop,
    Next,
    Previous,
    VolumeUp,
    VolumeDown,
    Mute,
}

/// 把 DOM KeyboardEvent 的 `code` / `key` 映射到 TV 语义意图；`tvSemantics` 为假时
/// 只映射桌面原生键（媒体键与音量键直通）。
pub fn tv_intent_of(code: &str, key: &str, tv_semantics: bool) -> TvIntent {
    use TvIntent::*;
    let c = code.trim();
    let k = key.trim();
    match c {
        "ArrowUp" | "Up" => Up,
        "ArrowDown" | "Down" => Down,
        "ArrowLeft" | "Left" => Left,
        "ArrowRight" | "Right" => Right,
        "Enter" | "NumpadEnter" | "OK" | "Select" => Ok,
        "ContextMenu" | "Menu" => Menu,
        "Escape" | "Back" | "GoBack" => Back,
        "MediaPlayPause" => PlayPause,
        "MediaStop" => Stop,
        "MediaTrackNext" => Next,
        "MediaTrackPrevious" => Previous,
        "AudioVolumeUp" | "VolumeUp" => VolumeUp,
        "AudioVolumeDown" | "VolumeDown" => VolumeDown,
        "AudioVolumeMute" | "VolumeMute" => Mute,
        "Space" | "Spacebar" if tv_semantics => Ok,
        _ => {
            if k == "m" || k == "M" {
                Mute
            } else {
                None
            }
        }
    }
}

pub fn tv_digit_of(code: &str, key: &str) -> Option<u32> {
    let c = code.trim();
    let k = key.trim();
    let digit = if let Some(rest) = c.strip_prefix("Digit") {
        rest
    } else if let Some(rest) = c.strip_prefix("Numpad") {
        rest
    } else if k.len() == 1 && k.as_bytes()[0].is_ascii_digit() {
        k
    } else {
        return None;
    };
    if digit.len() == 1 {
        digit.parse::<u32>().ok()
    } else {
        None
    }
}

pub fn live_key_action_of(code: &str, key: &str, tv_semantics: bool, layer: LiveKeyLayer) -> &'static str {
    use LiveKeyLayer as L;
    use TvIntent::*;
    let intent = tv_intent_of(code, key, tv_semantics);
    if layer == L::Panel {
        return if intent == Back { "closePanel" } else { "none" };
    }
    if layer == L::Chrome && matches!(intent, Up | Down | Left | Right) {
        return "none";
    }
    if tv_digit_of(code, key).is_some() {
        return "digit";
    }
    match intent {
        PlayPause => return "togglePlay",
        Stop => return "stop",
        Next => return "channelDown",
        Previous => return "channelUp",
        // 对齐上游 8bce432f：专用音量键与静音键交给系统，避免同时改变系统和播放器音量。
        VolumeUp | VolumeDown | Mute => return "none",
        _ => {}
    }
    match intent {
        Up => return if tv_semantics { "channelUp" } else { "volumeUp" },
        Down => return if tv_semantics { "channelDown" } else { "volumeDown" },
        Left => return if tv_semantics { "volumeDown" } else { "none" },
        Right => return if tv_semantics { "volumeUp" } else { "none" },
        Ok => {
            if tv_semantics {
                return "openChannels";
            }
            return if c_is_enter(code) { "toggleFullscreen" } else { "none" };
        }
        Menu => return if tv_semantics { "openMenu" } else { "none" },
        Back => {
            return if tv_semantics || code == "Escape" {
                "back"
            } else {
                "none"
            };
        }
        _ => {}
    }
    if code == "KeyM" || key == "m" || key == "M" {
        return "toggleMute";
    }
    if code == "KeyH" || code == "F1" || key == "h" || key == "H" {
        return "showHelp";
    }
    "none"
}

fn c_is_enter(code: &str) -> bool {
    code == "Enter" || code == "NumpadEnter"
}

fn layer_of(raw: &str) -> LiveKeyLayer {
    match raw {
        "panel" => LiveKeyLayer::Panel,
        "chrome" => LiveKeyLayer::Chrome,
        _ => LiveKeyLayer::Root,
    }
}

pub fn handle(args: &Value) -> Value {
    let code = args.get("code").and_then(Value::as_str).unwrap_or("");
    let key = args.get("key").and_then(Value::as_str).unwrap_or("");
    let tv = args.get("tvSemantics").and_then(Value::as_bool).unwrap_or(false);
    let layer = layer_of(args.get("layer").and_then(Value::as_str).unwrap_or("root"));
    let digit = tv_digit_of(code, key);
    json!({
        "action": live_key_action_of(code, key, tv, layer),
        "digit": digit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_semantics_keep_original_keys() {
        assert_eq!(live_key_action_of("ArrowUp", "ArrowUp", false, LiveKeyLayer::Root), "volumeUp");
        assert_eq!(live_key_action_of("ArrowDown", "ArrowDown", false, LiveKeyLayer::Root), "volumeDown");
        assert_eq!(live_key_action_of("Enter", "Enter", false, LiveKeyLayer::Root), "toggleFullscreen");
        assert_eq!(live_key_action_of("Escape", "Escape", false, LiveKeyLayer::Root), "back");
        assert_eq!(live_key_action_of("Space", " ", false, LiveKeyLayer::Root), "none");
        assert_eq!(live_key_action_of("Digit3", "3", false, LiveKeyLayer::Root), "digit");
        assert_eq!(live_key_action_of("KeyH", "h", false, LiveKeyLayer::Root), "showHelp");
    }

    #[test]
    fn dedicated_volume_keys_delegate_to_system() {
        for tv in [false, true] {
            for layer in [LiveKeyLayer::Panel, LiveKeyLayer::Chrome, LiveKeyLayer::Root] {
                for code in ["AudioVolumeUp", "AudioVolumeDown", "AudioVolumeMute"] {
                    assert_eq!(live_key_action_of(code, "", tv, layer), "none");
                }
            }
        }
    }

    #[test]
    fn tv_semantics_and_layers() {
        assert_eq!(live_key_action_of("ArrowUp", "ArrowUp", true, LiveKeyLayer::Root), "channelUp");
        assert_eq!(live_key_action_of("Space", " ", true, LiveKeyLayer::Root), "openChannels");
        assert_eq!(live_key_action_of("ArrowUp", "ArrowUp", true, LiveKeyLayer::Chrome), "none");
        assert_eq!(live_key_action_of("ArrowUp", "ArrowUp", true, LiveKeyLayer::Panel), "none");
        assert_eq!(live_key_action_of("GoBack", "Back", true, LiveKeyLayer::Panel), "closePanel");
    }
}
