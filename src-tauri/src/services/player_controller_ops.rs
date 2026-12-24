//! 上游 `ui/pages/player_page.dart` 控制器退场 / 返回 / 自动搜索清理 / 手动候选契约（v3.28）。
//!
//! 覆盖 `signalWake`、`cleanupSearch`、`addManualChoice`、`retire`、`androidBack`、
//! `_BufferedBarPainter.shouldRepaint` 六个方法，以纯决策与幂等状态机落地。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

/// 对齐 `_PlayerPageState.signalWake`：仅当 wake 未完成才 complete，幂等。
pub fn signal_wake(completed: bool) -> Value {
    json!({"completed": completed || true, "newlyCompleted": !completed})
}

/// 对齐 `_PlayerPageState.cleanupSearch`：
/// 只取消自己这一轮搜索（代际变化时不误伤新轮次），订阅与完成句柄仅在 identical 时清空。
pub fn cleanup_search_decision(
    timer_active: bool,
    search_generation: i64,
    auto_search_sub_is_current: bool,
    auto_search_done_is_current: bool,
    done_completed: bool,
) -> Value {
    json!({
        "cancelTimer": timer_active,
        "cancelRoundGeneration": if search_generation > 0 { Some(search_generation) } else { None },
        "cancelSubscription": true,
        "clearAutoSearchSub": auto_search_sub_is_current,
        "clearAutoSearchDone": auto_search_done_is_current,
        "completeDone": !done_completed,
    })
}

/// 对齐 `_PlayerPageState.addManualChoice` 的候选键与去重规则。
pub fn manual_choice_key(choice: &Value) -> String {
    let item = choice.get("item").unwrap_or(&Value::Null);
    let item_id = item.get("id").and_then(Value::as_str).unwrap_or("");
    format!(
        "{}|{}|{}|{}|{}|{}",
        s(choice, "siteKey"),
        s(choice, "detailId"),
        item_id,
        s(choice, "flag"),
        i(choice, "episodeIndex"),
        b(choice, "fromStartOnly")
    )
}

/// 有状态手动候选集合，追加已存在键时直接返回，保持插入顺序。
#[derive(Clone, Debug, Default)]
pub struct ManualChoices {
    pub keys: Vec<String>,
}

impl ManualChoices {
    pub fn add(&mut self, choice: &Value) -> bool {
        let key = manual_choice_key(choice);
        if self.keys.contains(&key) {
            return false;
        }
        self.keys.push(key);
        true
    }

    pub fn contains(&self, choice: &Value) -> bool {
        self.keys.contains(&manual_choice_key(choice))
    }
}

/// 对齐 `_PlayerPageState.retire`：
/// 安卓走 `releaseAndroidVideo`；其它平台先尝试 1 秒内 pause + setVolume(0)，
/// 无论是否报错都继续 dispose（幂等，重复 retire 不再 dispose）。
pub fn retire_decision(
    is_android: bool,
    initialized: bool,
    pause_timeout_ms: i64,
    pause_error: bool,
    already_retired: bool,
) -> Value {
    if already_retired {
        return json!({
            "action": "none",
            "releasedAndroidVideo": false,
            "pauseAndMute": false,
            "dispose": false,
            "swallowPauseError": false,
            "timeoutMs": pause_timeout_ms,
        });
    }
    if is_android {
        return json!({
            "action": "releaseAndroidVideo",
            "releasedAndroidVideo": true,
            "pauseAndMute": false,
            "dispose": false,
            "swallowPauseError": false,
            "timeoutMs": 0,
        });
    }
    json!({
        "action": "dispose",
        "releasedAndroidVideo": false,
        "pauseAndMute": initialized,
        "dispose": true,
        "swallowPauseError": pause_error,
        "timeoutMs": if pause_timeout_ms > 0 { pause_timeout_ms } else { 1000 },
    })
}

/// 对齐 `androidBack` 的 `PopScope.canPop` 与 `onPopInvokedWithResult`：
/// - `didPop == false`：手机全屏路由请求退出；TV 控制栏获焦时收起控制栏。
/// - `didPop == true`（含系统手势返回）：立即标记退出、作废正在初始化的旧请求、暂停控制器。
pub fn android_back_decision(
    did_pop: bool,
    phone_fullscreen_route: bool,
    k_misa_tv: bool,
    chrome_focus_has_focus: bool,
    controls: bool,
    controller_initialized: bool,
) -> Value {
    let can_pop = !phone_fullscreen_route && (!k_misa_tv || !chrome_focus_has_focus);
    if !did_pop {
        return json!({
            "canPop": can_pop,
            "requestExit": phone_fullscreen_route,
            "toggleControls": k_misa_tv && controls && chrome_focus_has_focus,
            "markExiting": false,
            "invalidateOpenRequest": false,
            "pauseController": false,
        });
    }
    json!({
        "canPop": can_pop,
        "requestExit": false,
        "toggleControls": false,
        "markExiting": true,
        "invalidateOpenRequest": true,
        "pauseController": controller_initialized,
    })
}

/// 对齐 `_BufferedBarPainter.shouldRepaint`。
pub fn should_repaint(
    old_played: f64,
    played: f64,
    old_buffered: f64,
    buffered: f64,
    old_inset: f64,
    inset: f64,
    old_thickness: f64,
    thickness: f64,
) -> bool {
    old_played != played
        || old_buffered != buffered
        || old_inset != inset
        || old_thickness != thickness
}

/// 有状态清理器：持有代际与订阅引用身份，保证 cleanupSearch 幂等且不误伤新轮次。
#[derive(Clone, Debug, Default)]
pub struct AutoSearchCleanup {
    pub timer_active: bool,
    pub search_generation: i64,
    pub sub_token: i64,
    pub auto_search_sub_token: i64,
    pub auto_search_done_token: i64,
    pub done_completed: bool,
}

impl AutoSearchCleanup {
    pub fn cleanup(&mut self) -> Value {
        let decision = cleanup_search_decision(
            self.timer_active,
            self.search_generation,
            self.auto_search_sub_token == self.sub_token,
            self.auto_search_done_token == self.sub_token,
            self.done_completed,
        );
        self.timer_active = false;
        if decision["clearAutoSearchSub"].as_bool().unwrap_or(false) {
            self.auto_search_sub_token = 0;
        }
        if decision["clearAutoSearchDone"].as_bool().unwrap_or(false) {
            self.auto_search_done_token = 0;
        }
        self.done_completed = true;
        decision
    }
}

/// 有状态退场守卫：保存 `_openSeq` 与 retired 标志。
#[derive(Clone, Debug, Default)]
pub struct ControllerRetireGuard {
    pub open_seq: i64,
    pub retired: bool,
    pub android: bool,
}

impl ControllerRetireGuard {
    pub fn invalidate_open_request(&mut self) {
        self.open_seq += 1;
    }

    pub fn retire(&mut self, initialized: bool, pause_error: bool) -> Value {
        let d = retire_decision(self.android, initialized, 1000, pause_error, self.retired);
        if d["dispose"].as_bool().unwrap_or(false) || d["releasedAndroidVideo"].as_bool().unwrap_or(false) {
            self.retired = true;
            self.open_seq += 1;
        }
        d
    }
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "signalWake" => signal_wake(b(q, "completed")),
        "cleanupSearch" => cleanup_search_decision(
            b(q, "timerActive"),
            i(q, "searchGeneration"),
            b(q, "autoSearchSubIsCurrent"),
            b(q, "autoSearchDoneIsCurrent"),
            b(q, "doneCompleted"),
        ),
        "addManualChoice" => {
            let mut choices = ManualChoices {
                keys: q.get("existingKeys")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect())
                    .unwrap_or_default(),
            };
            let choice = q.get("choice").unwrap_or(&Value::Null);
            let added = choices.add(choice);
            json!({"added": added, "key": manual_choice_key(choice), "keys": choices.keys})
        }
        "retire" => retire_decision(
            b(q, "isAndroid"),
            b(q, "initialized"),
            i(q, "pauseTimeoutMs"),
            b(q, "pauseError"),
            b(q, "alreadyRetired"),
        ),
        "androidBack" => android_back_decision(
            b(q, "didPop"),
            b(q, "phoneFullscreenRoute"),
            b(q, "kMisaTv"),
            b(q, "chromeFocusHasFocus"),
            b(q, "controls"),
            b(q, "controllerInitialized"),
        ),
        "shouldRepaint" => json!(should_repaint(
            f(q, "oldPlayed"),
            f(q, "played"),
            f(q, "oldBuffered"),
            f(q, "buffered"),
            f(q, "oldInset"),
            f(q, "inset"),
            f(q, "oldThickness"),
            f(q, "thickness"),
        )),
        "stateful" => {
            let op = s(q, "op");
            if op == "cleanupSearch" {
                let mut cl = AutoSearchCleanup {
                    timer_active: b(q, "timerActive"),
                    search_generation: i(q, "searchGeneration"),
                    sub_token: i(q, "subToken"),
                    auto_search_sub_token: i(q, "autoSearchSubToken"),
                    auto_search_done_token: i(q, "autoSearchDoneToken"),
                    done_completed: b(q, "doneCompleted"),
                };
                let decision = cl.cleanup();
                return json!({
                    "result": decision,
                    "state": {
                        "timerActive": cl.timer_active,
                        "searchGeneration": cl.search_generation,
                        "autoSearchSubToken": cl.auto_search_sub_token,
                        "autoSearchDoneToken": cl.auto_search_done_token,
                        "doneCompleted": cl.done_completed,
                    }
                });
            }
            if op == "retire" {
                let mut guard = ControllerRetireGuard {
                    open_seq: i(q, "openSeq"),
                    retired: b(q, "retired"),
                    android: b(q, "isAndroid"),
                };
                let d = guard.retire(b(q, "initialized"), b(q, "pauseError"));
                return json!({
                    "result": d,
                    "state": {"openSeq": guard.open_seq, "retired": guard.retired}
                });
            }
            if op == "addManualChoice" {
                let mut choices = ManualChoices {
                    keys: q.get("existingKeys")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().filter_map(|v| v.as_str().map(|x| x.to_string())).collect())
                        .unwrap_or_default(),
                };
                let added = choices.add(q.get("choice").unwrap_or(&Value::Null));
                return json!({"added": added, "keys": choices.keys});
            }
            json!({"ok": false, "reason": "unknownOp"})
        }
        _ => json!({"ok": false, "reason": "unknownAction"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_and_manual_choice_dedup() {
        assert_eq!(signal_wake(false)["newlyCompleted"], true);
        assert_eq!(signal_wake(true)["newlyCompleted"], false);
        let mut choices = ManualChoices::default();
        let c = json!({
            "siteKey": "s1", "detailId": "d1", "item": {"id": "i1"},
            "flag": "hd", "episodeIndex": 3, "fromStartOnly": true
        });
        assert_eq!(choices.add(&c), true);
        assert_eq!(choices.add(&c), false);
        assert_eq!(choices.keys.len(), 1);
        assert_eq!(choices.keys[0], "s1|d1|i1|hd|3|true");
        assert_eq!(manual_choice_key(&json!({"siteKey":"s1","detailId":"d1","flag":"hd","episodeIndex":3})), "s1|d1||hd|3|false");
    }

    #[test]
    fn cleanup_search_generation_and_identity_guard() {
        let d = cleanup_search_decision(true, 7, true, false, false);
        assert_eq!(d["cancelTimer"], true);
        assert_eq!(d["cancelRoundGeneration"], 7);
        assert_eq!(d["clearAutoSearchSub"], true);
        assert_eq!(d["clearAutoSearchDone"], false);
        assert_eq!(d["completeDone"], true);
        let stale = cleanup_search_decision(false, 0, false, false, true);
        assert_eq!(stale["cancelRoundGeneration"], Value::Null);
        assert_eq!(stale["cancelTimer"], false);
        assert_eq!(stale["completeDone"], false);
    }

    #[test]
    fn retire_android_and_pause_error_still_dispose() {
        let ad = retire_decision(true, true, 1000, false, false);
        assert_eq!(ad["releasedAndroidVideo"], true);
        assert_eq!(ad["dispose"], false);
        let d = retire_decision(false, true, 1000, true, false);
        assert_eq!(d["pauseAndMute"], true);
        assert_eq!(d["dispose"], true);
        assert_eq!(d["swallowPauseError"], true);
        assert_eq!(d["timeoutMs"], 1000);
        let again = retire_decision(false, true, 1000, false, true);
        assert_eq!(again["dispose"], false);
        assert_eq!(again["action"], "none");
    }

    #[test]
    fn android_back_pop_scope_and_gesture_exit() {
        let tv = android_back_decision(false, false, true, true, true, false);
        assert_eq!(tv["canPop"], false);
        assert_eq!(tv["toggleControls"], true);
        assert_eq!(tv["markExiting"], false);
        let full = android_back_decision(false, true, false, false, true, false);
        assert_eq!(full["canPop"], false);
        assert_eq!(full["requestExit"], true);
        let pop = android_back_decision(true, false, false, false, true, true);
        assert_eq!(pop["canPop"], true);
        assert_eq!(pop["markExiting"], true);
        assert_eq!(pop["invalidateOpenRequest"], true);
        assert_eq!(pop["pauseController"], true);
    }

    #[test]
    fn buffered_bar_repaint_and_stateful_guards() {
        assert!(should_repaint(1.0, 2.0, 1.0, 1.0, 0.0, 0.0, 4.0, 4.0));
        assert!(should_repaint(1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 4.0, 4.0));
        assert!(!should_repaint(1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 4.0, 4.0));

        let mut cleanup = AutoSearchCleanup {
            timer_active: true,
            search_generation: 5,
            sub_token: 10,
            auto_search_sub_token: 10,
            auto_search_done_token: 10,
            done_completed: false,
        };
        let d = cleanup.cleanup();
        assert_eq!(d["cancelRoundGeneration"], 5);
        assert_eq!(cleanup.auto_search_sub_token, 0);
        assert_eq!(cleanup.auto_search_done_token, 0);
        // 代际本身不清零，但订阅引用已清空，重复清理不会误伤新轮次。
        assert_eq!(cleanup.cleanup()["clearAutoSearchSub"], false);
        assert_eq!(cleanup.done_completed, true);

        let mut guard = ControllerRetireGuard { open_seq: 2, retired: false, android: false };
        let r = guard.retire(true, false);
        assert_eq!(r["dispose"], true);
        assert_eq!(guard.open_seq, 3);
        assert_eq!(guard.retired, true);
    }
}
