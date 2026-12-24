//! 老板键绑定与隐藏/恢复状态（对齐上游
//! `services/boss_key/boss_key_service.dart`）。
//!
//! 关键约束：
//! - 只有用户显式选择的组合才注册，空串直接释放旧热键（不替用户决定）；
//! - 沉浸观影模式下按键不做任何事；
//! - 按下时暂停播放并把窗口收进托盘，再按一次恢复原形态（全屏回全屏、小窗回小窗）；
//! - 连发节流 300ms，防止一次按键重复触发隐藏/恢复抖动。

use serde_json::{json, Value};

pub const PRESS_THROTTLE_MS: i64 = 300;

#[derive(Clone, Debug, Default)]
pub struct BossKeyState {
    pub active_boss_key: String,
    pub hidden: bool,
    pub paused_by_boss: bool,
    pub saved_shape: String,
    pub busy: bool,
    pub last_press_ms: i64,
    pub last_hotkey_error: String,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn normalize_boss_key(raw: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for p in raw.split('+').map(str::trim).filter(|s| !s.is_empty()) {
        let lower = p.to_ascii_lowercase();
        let norm = match lower.as_str() {
            "ctrl" | "control" => "Ctrl",
            "alt" => "Alt",
            "shift" => "Shift",
            "meta" | "win" | "super" => "Meta",
            "esc" | "escape" => "Escape",
            "space" => "Space",
            _ => {
                if lower.len() == 1 && lower.chars().next().map(|c| c.is_ascii_alphanumeric()).unwrap_or(false) {
                    &p.to_ascii_uppercase()
                } else {
                    &lower
                }
            }
        };
        if !parts.iter().any(|x| x == norm) { parts.push(norm.to_string()); }
    }
    parts.join("+")
}

pub fn is_boss_key_set(value: &str) -> bool {
    !value.trim().is_empty()
}

pub fn boss_key_label(value: &str) -> String {
    if value.is_empty() { "未设置".into() } else { value.to_string() }
}

impl BossKeyState {
    pub fn new() -> Self {
        Self { saved_shape: "normal".into(), ..Default::default() }
    }

    pub fn apply_boss_key(&mut self, raw: &str) -> bool {
        let value = normalize_boss_key(raw);
        self.active_boss_key = value.clone();
        self.last_hotkey_error.clear();
        if !is_boss_key_set(&value) {
            return true;
        }
        let tokens: Vec<&str> = value.split('+').collect();
        let modifier = tokens.len() > 1 && tokens[..tokens.len() - 1].iter()
            .any(|m| matches!(*m, "Ctrl" | "Alt" | "Shift" | "Meta"));
        let key = tokens.last().copied().unwrap_or("");
        if !modifier || key.is_empty() || key == "Ctrl" || key == "Alt" || key == "Shift" || key == "Meta" {
            self.last_hotkey_error = format!("不支持的组合：{}", boss_key_label(&value));
            return false;
        }
        true
    }

    pub fn unbind_player(&mut self) {
        self.paused_by_boss = false;
        self.hidden = false;
        self.saved_shape = "normal".into();
    }

    pub fn on_pressed(&mut self, q: &Value, now_ms: i64) -> Value {
        if q.get("immersiveMode").and_then(Value::as_bool).unwrap_or(false) {
            return json!({ "action": "ignored", "reason": "immersiveMode" });
        }
        if now_ms - self.last_press_ms < PRESS_THROTTLE_MS {
            return json!({ "action": "ignored", "reason": "throttled" });
        }
        self.last_press_ms = now_ms;
        if !self.hidden {
            self.saved_shape = if s(q, "windowShape").is_empty() { "normal" } else { s(q, "windowShape") }.to_string();
            self.hidden = true;
            self.paused_by_boss = q.get("playing").and_then(Value::as_bool).unwrap_or(false);
            json!({ "action": "hide", "paused": self.paused_by_boss, "savedShape": self.saved_shape })
        } else {
            let shape = self.saved_shape.clone();
            self.hidden = false;
            let resume = self.paused_by_boss;
            self.paused_by_boss = false;
            json!({ "action": "restore", "shape": shape, "resumePlayback": resume })
        }
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = BossKeyState::new();
    match action {
        "normalizeBossKey" => json!({ "key": normalize_boss_key(s(q, "raw")) }),
        "applyBossKey" => json!({ "ok": st.apply_boss_key(s(q, "raw")), "activeBossKey": st.active_boss_key, "error": st.last_hotkey_error }),
        "unbindPlayer" => { st.unbind_player(); json!({ "ok": true }) }
        "onPressed" => st.on_pressed(q, q.get("nowMs").and_then(Value::as_i64).unwrap_or(0)),
        "state" => json!({
            "activeBossKey": st.active_boss_key,
            "hidden": st.hidden,
            "savedShape": st.saved_shape,
            "pausedByBoss": st.paused_by_boss,
        }),
        _ => json!({ "error": "unknown boss_key_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_key_releases_without_error() {
        let mut st = BossKeyState::new();
        st.apply_boss_key("Ctrl+Alt+B");
        assert!(st.apply_boss_key(""));
        assert_eq!(st.active_boss_key, "");
        assert_eq!(st.last_hotkey_error, "");
        assert!(!st.apply_boss_key("B"));
        assert!(st.last_hotkey_error.contains("不支持"));
    }

    #[test]
    fn hide_restores_fullscreen_shape_and_throttles() {
        let mut st = BossKeyState::new();
        let a = st.on_pressed(&json!({"windowShape":"fullscreen","playing":true}), 1000);
        assert_eq!(a["action"], "hide");
        assert_eq!(a["paused"], true);
        assert_eq!(st.on_pressed(&json!({}), 1100)["reason"], "throttled");
        let b = st.on_pressed(&json!({}), 2000);
        assert_eq!(b["action"], "restore");
        assert_eq!(b["shape"], "fullscreen");
        assert_eq!(b["resumePlayback"], true);
    }
}
