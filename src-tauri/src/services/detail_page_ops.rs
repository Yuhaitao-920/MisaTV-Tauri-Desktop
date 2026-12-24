//! 上游 `ui/pages/detail_page.dart` 剩余 5 项方法（v3.29）。
//!
//! 覆盖 `_DetailPageState.removeGate` / `completeDismissed` / `closeDialog` /
//! `openFolder` 与 `_EpisodeGridState.didUpdateWidget`。
//! 关键约束：门禁仅匹配自身 gate 才清理、提示计时器先取消、对话框 pop 幂等、
//! 目录跳转需要所属站点否则 toast、剧集分页按 50 项一页并 clamp 到有效页。

use serde_json::{json, Value};

pub const EPISODE_PAGE_SIZE: i64 = 50;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 对齐 `_DetailPageState.removeGate` 的门禁清理决策。
pub fn remove_gate_decision(
    play_gate: Option<&str>,
    gate: &str,
    mounted: bool,
    hint_timer_active: bool,
) -> Value {
    let clear = mounted && play_gate == Some(gate);
    json!({
        "cancelHintTimer": hint_timer_active,
        "clearGate": clear,
        "playGate": if clear { Value::Null } else { json!(play_gate) },
        "gateCancel": if clear { Value::Null } else { Value::Null },
        "gateConfirm": if clear { Value::Null } else { Value::Null },
        "gateSwitchSource": if clear { Value::Null } else { Value::Null },
    })
}

/// 对齐 `completeDismissed`：只 complete 一次。
pub fn complete_dismissed(already_completed: bool) -> bool {
    !already_completed
}

/// 对齐 `closeDialog`：dialogClosed 守卫 + mounted 时 rootNavigator.pop()。
pub fn close_dialog_decision(already_closed: bool, mounted: bool) -> (bool, bool) {
    if already_closed {
        (true, false)
    } else {
        (true, mounted)
    }
}

/// 对齐 `openFolder`：无站点拒绝并 toast，否则进入 ImmersiveCategoryPage。
pub fn open_folder_decision(site: Option<&Value>, folder: &Value) -> Value {
    let Some(target) = site.filter(|v| !v.is_null() && !s(v, "id").is_empty()) else {
        return json!({
            "opened": false,
            "toast": "找不到该目录所属的站点",
            "route": Value::Null,
        });
    };
    json!({
        "opened": true,
        "toast": "",
        "route": {
            "page": "ImmersiveCategoryPage",
            "site": target,
            "sortClass": { "id": s(folder, "id"), "name": s(folder, "name") },
        },
    })
}

/// 对齐 `_EpisodeGridState.didUpdateWidget` 的分页换算与 clamp。
pub fn episode_grid_page_after_update(
    old_episodes_len: i64,
    old_current_index: Option<i64>,
    episodes_len: i64,
    current_index: Option<i64>,
    page_size: i64,
    current_page: i64,
) -> i64 {
    let size = if page_size > 0 {
        page_size
    } else {
        EPISODE_PAGE_SIZE
    };
    let page_count = if episodes_len <= 0 {
        1
    } else {
        (episodes_len + size - 1) / size
    };
    let mut page = if old_episodes_len != episodes_len {
        (current_index.unwrap_or(0).max(0)) / size
    } else if current_index.is_some() && current_index != old_current_index {
        current_index.unwrap() / size
    } else {
        current_page
    };
    if page >= page_count {
        page = page_count - 1;
    }
    if page < 0 {
        page = 0;
    }
    page
}

#[derive(Clone, Debug, Default)]
pub struct DetailPageOps {
    pub mounted: bool,
    pub play_gate: Option<String>,
    pub hint_timer_active: bool,
    pub dialog_closed: bool,
    pub dismissed_completed: bool,
    pub site: Option<Value>,
    pub episodes_len: i64,
    pub current_index: Option<i64>,
    pub page: i64,
    pub toast: String,
    pub route: Option<Value>,
}

impl DetailPageOps {
    pub fn remove_gate(&mut self, gate: &str) -> Value {
        let r = remove_gate_decision(
            self.play_gate.as_deref(),
            gate,
            self.mounted,
            self.hint_timer_active,
        );
        self.hint_timer_active = false;
        if b(&r, "clearGate") {
            self.play_gate = None;
        }
        r
    }

    pub fn complete_dismissed(&mut self) -> bool {
        let newly = complete_dismissed(self.dismissed_completed);
        self.dismissed_completed = true;
        newly
    }

    pub fn close_dialog(&mut self) -> bool {
        let (closed, pop) = close_dialog_decision(self.dialog_closed, self.mounted);
        self.dialog_closed = closed;
        pop
    }

    pub fn open_folder(&mut self, folder: &Value) -> Value {
        let r = open_folder_decision(self.site.as_ref(), folder);
        self.toast = s(&r, "toast").to_string();
        self.route = r
            .get("route")
            .and_then(|v| v.as_object())
            .map(|_| r["route"].clone());
        r
    }

    pub fn episode_grid_did_update_widget(
        &mut self,
        old_episodes_len: i64,
        old_current_index: Option<i64>,
        episodes_len: i64,
        current_index: Option<i64>,
    ) -> i64 {
        self.page = episode_grid_page_after_update(
            old_episodes_len,
            old_current_index,
            episodes_len,
            current_index,
            EPISODE_PAGE_SIZE,
            self.page,
        );
        self.page
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut state = DetailPageOps {
        mounted: b(q, "mounted"),
        play_gate: q
            .get("playGate")
            .and_then(Value::as_str)
            .map(str::to_string),
        hint_timer_active: b(q, "hintTimerActive"),
        dialog_closed: b(q, "dialogClosed"),
        dismissed_completed: b(q, "dismissedCompleted"),
        site: q.get("site").cloned(),
        episodes_len: i(q, "episodesLen"),
        current_index: q.get("currentIndex").and_then(Value::as_i64),
        page: i(q, "page"),
        ..DetailPageOps::default()
    };
    let result = match action {
        "removeGate" => state.remove_gate(s(q, "gate")),
        "completeDismissed" => json!({ "newlyCompleted": state.complete_dismissed() }),
        "closeDialog" => {
            let pop = state.close_dialog();
            json!({ "dialogClosed": state.dialog_closed, "pop": pop })
        }
        "openFolder" => state.open_folder(q.get("folder").unwrap_or(&Value::Null)),
        "episodeGridDidUpdateWidget" => {
            let old = q.get("oldWidget").unwrap_or(&Value::Null);
            let page = state.episode_grid_did_update_widget(
                i(old, "episodesLen"),
                old.get("currentIndex").and_then(Value::as_i64),
                i(q, "episodesLen"),
                q.get("currentIndex").and_then(Value::as_i64),
            );
            json!({ "page": page })
        }
        _ => json!({ "error": "unknown detail_page_ops action", "action": action }),
    };
    let mut out = result;
    if let Some(obj) = out.as_object_mut() {
        obj.insert("playGate".into(), json!(state.play_gate));
        obj.insert("dialogClosed".into(), json!(state.dialog_closed));
        obj.insert(
            "dismissedCompleted".into(),
            json!(state.dismissed_completed),
        );
        obj.insert("page".into(), json!(state.page));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_gate_only_clears_matching_gate() {
        let mut s = DetailPageOps {
            mounted: true,
            play_gate: Some("g1".into()),
            hint_timer_active: true,
            ..Default::default()
        };
        let r = s.remove_gate("g2");
        assert_eq!(r["cancelHintTimer"], true);
        assert_eq!(r["clearGate"], false);
        assert_eq!(s.play_gate.as_deref(), Some("g1"));
        let r = s.remove_gate("g1");
        assert_eq!(r["clearGate"], true);
        assert!(s.play_gate.is_none());
    }

    #[test]
    fn dismissed_and_dialog_are_idempotent() {
        let mut s = DetailPageOps {
            mounted: true,
            ..Default::default()
        };
        assert_eq!(s.complete_dismissed(), true);
        assert_eq!(s.complete_dismissed(), false);
        assert_eq!(s.close_dialog(), true);
        assert_eq!(s.close_dialog(), false);
    }

    #[test]
    fn open_folder_needs_site_and_builds_sort_class() {
        let mut s = DetailPageOps::default();
        let folder = json!({"id": "12", "name": "动作片"});
        assert_eq!(s.open_folder(&folder)["opened"], false);
        assert_eq!(s.toast, "找不到该目录所属的站点");
        s.site = Some(json!({"id": "site-a", "name": "A"}));
        let r = s.open_folder(&folder);
        assert_eq!(r["opened"], true);
        assert_eq!(r["route"]["sortClass"]["id"], "12");
        assert_eq!(r["route"]["sortClass"]["name"], "动作片");
    }

    #[test]
    fn episode_grid_page_clamps_and_follows_index() {
        assert_eq!(
            episode_grid_page_after_update(50, Some(0), 150, Some(0), 50, 0),
            0
        );
        assert_eq!(
            episode_grid_page_after_update(150, Some(0), 150, Some(120), 50, 0),
            2
        );
        assert_eq!(
            episode_grid_page_after_update(150, Some(0), 20, Some(120), 50, 2),
            0
        );
        assert_eq!(episode_grid_page_after_update(0, None, 0, None, 50, 0), 0);
    }
}
