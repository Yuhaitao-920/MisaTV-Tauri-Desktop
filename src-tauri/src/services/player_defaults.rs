//! 默认播放器规范化与长按倍速标签（对齐上游 `models/user_data.dart`）。
//!
//! 默认播放器只有 `builtin` / `mpv` / `custom:<exe路径>` 三种合法形态；
//! 非法或空自定义路径一律回落 `builtin`，避免外部播放器选择损坏后启动失败。

use serde_json::{json, Value};

pub const DEFAULT_PLAYER_BUILTIN: &str = "builtin";
pub const DEFAULT_PLAYER_MPV: &str = "mpv";
pub const DEFAULT_PLAYER_CUSTOM_PREFIX: &str = "custom:";

pub fn default_custom_player_id(path: &str) -> String {
    format!("{DEFAULT_PLAYER_CUSTOM_PREFIX}{}", path.trim())
}

pub fn default_custom_player_path(id: &str) -> String {
    id.strip_prefix(DEFAULT_PLAYER_CUSTOM_PREFIX)
        .unwrap_or("")
        .trim()
        .to_string()
}

pub fn normalize_default_player(raw: &str) -> String {
    let value = raw.trim();
    if value == DEFAULT_PLAYER_MPV {
        return value.to_string();
    }
    if value.starts_with(DEFAULT_PLAYER_CUSTOM_PREFIX)
        && !default_custom_player_path(value).is_empty()
    {
        return value.to_string();
    }
    DEFAULT_PLAYER_BUILTIN.to_string()
}

/// 长按画面加速的可选倍率，对齐 `models/user_data.dart::kHoldToSpeedRateChoices`。
pub const HOLD_TO_SPEED_RATE_CHOICES: &[f64] = &[0.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];
pub const DEFAULT_HOLD_TO_SPEED_RATE: f64 = 1.5;

/// 坏值/旧值安全回退：只接受档位表内的值，其余回到 1.5。
pub fn normalize_hold_to_speed_rate(raw: f64) -> f64 {
    if !raw.is_finite() {
        return DEFAULT_HOLD_TO_SPEED_RATE;
    }
    for choice in HOLD_TO_SPEED_RATE_CHOICES {
        if (choice - raw).abs() < 0.001 {
            return *choice;
        }
    }
    DEFAULT_HOLD_TO_SPEED_RATE
}

/// 档位展示文案：`关闭` / `1.5×`（去掉多余尾随 0）。
pub fn hold_to_speed_rate_label(rate: f64) -> String {
    if rate <= 0.0 {
        return "关闭".to_string();
    }
    let text = format!("{rate:.2}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    format!("{trimmed}×")
}

pub fn handle(args: &Value) -> Value {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "customId" => json!({
            "id": default_custom_player_id(args.get("path").and_then(Value::as_str).unwrap_or(""))
        }),
        "customPath" => json!({
            "path": default_custom_player_path(args.get("id").and_then(Value::as_str).unwrap_or(""))
        }),
        "holdToSpeedRateLabel" => json!({
            "label": hold_to_speed_rate_label(args.get("rate").and_then(Value::as_f64).unwrap_or(0.0))
        }),
        "normalizeHoldToSpeedRate" => json!({
            "rate": normalize_hold_to_speed_rate(args.get("rate").and_then(Value::as_f64).unwrap_or(0.0))
        }),
        _ => json!({
            "player": normalize_default_player(args.get("raw").and_then(Value::as_str).unwrap_or(""))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_default_player() {
        assert_eq!(normalize_default_player(" mpv "), "mpv");
        let id = default_custom_player_id(r" C:\Program Files\VLC\vlc.exe ");
        assert_eq!(id, "custom:C:\\Program Files\\VLC\\vlc.exe");
        assert_eq!(normalize_default_player(&id), id);
        assert_eq!(default_custom_player_path(&id), r"C:\Program Files\VLC\vlc.exe");
        assert_eq!(normalize_default_player("custom:  "), "builtin");
        assert_eq!(normalize_default_player("unknown"), "builtin");
    }

    #[test]
    fn normalizes_hold_to_speed_rate_choices() {
        assert_eq!(normalize_hold_to_speed_rate(2.5), 2.5);
        assert_eq!(normalize_hold_to_speed_rate(-1.0), 1.5);
        assert_eq!(normalize_hold_to_speed_rate(f64::NAN), 1.5);
        assert_eq!(normalize_hold_to_speed_rate(0.0), 0.0);
        assert_eq!(normalize_hold_to_speed_rate(1.75), 1.75);
    }

    #[test]
    fn formats_hold_to_speed_rate() {
        assert_eq!(hold_to_speed_rate_label(0.0), "关闭");
        assert_eq!(hold_to_speed_rate_label(1.5), "1.5×");
        assert_eq!(hold_to_speed_rate_label(2.0), "2×");
        assert_eq!(hold_to_speed_rate_label(1.25), "1.25×");
    }
}
