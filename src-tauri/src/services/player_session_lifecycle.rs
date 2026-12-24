//! 上游 `ui/pages/player_page.dart` 会话与页面生命周期契约（v3.28）。
//!
//! 覆盖 `PlayerSession.isHistoryPlaceholder` / `persistentEpisodeIndex`、
//! `_PlayerPageState.initState` / `didChangeDependencies` / `didChangeAppLifecycleState`。
//! 以纯决策函数 + 有状态 `PlayerSessionLifecycle` 落地，避免依赖 Flutter Widget 树。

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
/// 对齐 `PlayerSession.isHistoryPlaceholder`：
/// `loadFullDetail != null && identical(playlist, episodes)`。
pub fn is_history_placeholder(load_full_detail_present: bool, playlist_identical: bool) -> bool {
    load_full_detail_present && playlist_identical
}

/// 对齐 `PlayerSession.persistentEpisodeIndex`：
/// 仅当播放列表仍是同一对象时保留历史集序号，否则用新列表下标。
pub fn persistent_episode_index(
    playlist_identical: bool,
    history_episode_index: Option<i64>,
    index: i64,
) -> i64 {
    if playlist_identical {
        history_episode_index.unwrap_or(index)
    } else {
        index
    }
}

/// 对齐 `initState` 首屏 3 秒自动收起控制栏：
/// 条件 `mounted && !playing && controls`；独立计时器，不借用 `_hideTimer` / `_chromeAutoHide`。
pub fn initial_chrome_hide_decision(
    mounted: bool,
    playing: bool,
    controls: bool,
) -> Option<Value> {
    if mounted && !playing && controls {
        Some(json!({
            "controls": false,
            "cursorVisible": false,
            "releaseChromeFocus": true,
            "usesHideTimer": false,
            "usesChromeAutoHide": false,
        }))
    } else {
        None
    }
}

/// 对齐 `initState` 中的平台监听与观察者注册清单。
pub fn init_registration(is_desktop: bool, mpv_installed: bool, mpv_probe_failed: bool) -> Value {
    json!({
        "observers": ["widgetsBinding", "tvAssistActionRouter", "tvAssistActionRouterMedia"],
        "callbacks": ["nextCountdown.onElapsed", "nextCountdown.onTick", "chromeFocus", "progressFocus"],
        "nativeFullScreenListener": is_desktop,
        "isPlayingSomethingPostFrame": true,
        "mpvReady": mpv_installed && !mpv_probe_failed,
        "mpvProbeErrorSwallowed": mpv_probe_failed,
    })
}

/// 对齐 `didChangeAppLifecycleState`：
/// 可见性、缓冲监视、非 resumed 结束长按倍速。
pub fn lifecycle_state_decision(
    state: &str,
    controller_present: bool,
    holding_rate: bool,
) -> Value {
    let resumed = state == "resumed";
    let visible = resumed || state == "inactive";
    json!({
        "lifecycle": state,
        "playbackVisible": visible,
        "watchBuffer": controller_present,
        "endHoldRate": !resumed && holding_rate,
    })
}

/// 对齐 `didChangeDependencies` 中已打开时的缓冲参数热更新：
/// 当前播放器立刻跟随设置页改动，不必等下一集起播。
pub fn hot_buffer_decision(
    opened: bool,
    settings_min: i64,
    settings_max: i64,
    last_min: i64,
    last_max: i64,
    controller_present: bool,
) -> Value {
    if !opened {
        return json!({"applyBufferRange": false, "mode": "firstOpen"});
    }
    let changed = settings_min != last_min || settings_max != last_max;
    json!({
        "applyBufferRange": changed && controller_present,
        "bufferMinSec": if changed { settings_min } else { last_min },
        "bufferMaxSec": if changed { settings_max } else { last_max },
        "changed": changed,
        "mode": "hotUpdate",
    })
}

/// 对齐方向变化时的手机手势锁解除：避免把用户困在锁定状态。
pub fn orientation_gesture_decision(
    last_orientation: Option<&str>,
    orientation: &str,
    gesture_locked: bool,
) -> Value {
    let changed = last_orientation.is_some() && last_orientation != Some(orientation);
    let unlock = changed && gesture_locked;
    json!({
        "orientation": orientation,
        "gestureLocked": !unlock && gesture_locked,
        "controls": if unlock { true } else { false },
        "unlock": unlock,
    })
}

/// 对齐首次 `didChangeDependencies` 的会话绑定与起播准备。
///
/// 关键约束：
/// - 已受权限限制的档案立即停播退出，不展示上一档案画面/标题。
/// - 全局无痕只增强本次播放的 `_ephemeral`，播放器单独开关仍可关闭。
/// - 一起看自动打开的共享媒体消费首播，避免重复取链。
/// - 音量 clamp 到 `[0,1]`，仅大于 `0.001` 时记录 `_lastVolume`。
/// - TV 包无条件请求横屏，不看 autoLandscape 设置。
pub fn first_open_binding(q: &Value) -> Value {
    let settings = q.get("playerSettings").unwrap_or(&Value::Null);
    let danmaku = q.get("danmakuSettings").unwrap_or(&Value::Null);
    let assistant = q.get("assistantPrefs").unwrap_or(&Value::Null);
    let shared = q.get("watchParty").unwrap_or(&Value::Null);
    let initial_play = q.get("initialPlay").unwrap_or(&Value::Null);

    let restricted = b(q, "permissionRestricted");
    let raw_volume = f(settings, "volume");
    let volume = raw_volume.clamp(0.0, 1.0);
    let last_volume = if volume > 0.001 { volume } else { f(q, "lastVolume") };
    let mobile_landscape = b(q, "isMobile")
        && (b(q, "kMisaTv") || b(settings, "autoLandscape"));
    let ephemeral = b(q, "ephemeral") || b(settings, "incognito");
    let shared_url = s(shared, "sharedMediaUrl");
    let shared_consumed = !b(shared, "hosting")
        && !shared_url.is_empty()
        && s(initial_play, "url") == shared_url;

    json!({
        "stopAndExit": restricted,
        "opened": !restricted,
        "viewerId": if s(q, "sessionViewerId").is_empty() { s(q, "activeViewerId") } else { s(q, "sessionViewerId") },
        "profileId": s(q, "activeProfileId"),
        "bindDownloadSettings": !restricted,
        "bindPermissionWatch": !restricted,
        "bindAssistSettings": !restricted,
        "bindAppPermissionChanged": !restricted,
        "assistantPrefsLoaded": !restricted,
        "shortcuts": s(assistant, "shortcuts"),
        "chromePrefs": s(assistant, "chromePrefs"),
        "countdownTotalSeconds": i(assistant, "countdownSeconds"),
        "partyMediaAppliedSeq": if shared_consumed { i(shared, "sharedMediaSeq") } else { i(q, "partyMediaAppliedSeq") },
        "partyActionAppliedSeq": i(shared, "remoteStateSeq"),
        "partyBound": !restricted,
        "ephemeral": ephemeral,
        "viewingTracker": !restricted && !ephemeral,
        "bufferMinSec": i(settings, "bufferMinSec"),
        "bufferMaxSec": i(settings, "bufferMaxSec"),
        "immersiveMode": b(settings, "immersiveMode"),
        "progressFocusTvSemantics": b(q, "tvSemantics"),
        "mobileLandscape": mobile_landscape,
        "immersiveSticky": mobile_landscape,
        "landscapeUiApplied": mobile_landscape,
        "androidDeviceSync": b(q, "isAndroid") && !restricted,
        "bossKeyBound": !restricted,
        "rate": f(q, "initialSeriesRate"),
        "fit": s(q, "normalizedFit"),
        "volume": volume,
        "lastVolume": last_volume,
        "danmakuEnabled": b(danmaku, "enabled"),
        "detailsVisible": b(settings, "overlayVisible"),
        "startDetailsTimer": b(settings, "overlayVisible"),
        "postFrameOpenEpisode": !restricted,
        "postFrameHydrateDetail": !restricted,
    })
}

/// 有状态生命周期聚合器，保存首开标记、方向、缓冲参数与可见性。
#[derive(Clone, Debug)]
pub struct PlayerSessionLifecycle {
    pub opened: bool,
    pub last_orientation: Option<String>,
    pub gesture_locked: bool,
    pub controls: bool,
    pub last_applied_buffer_min: i64,
    pub last_applied_buffer_max: i64,
    pub playback_visible: bool,
    pub holding_rate: bool,
    pub mpv_ready: bool,
    pub is_playing_something: bool,
}

impl Default for PlayerSessionLifecycle {
    fn default() -> Self {
        Self {
            opened: false,
            last_orientation: None,
            gesture_locked: false,
            controls: true,
            last_applied_buffer_min: 0,
            last_applied_buffer_max: 0,
            playback_visible: true,
            holding_rate: false,
            mpv_ready: false,
            is_playing_something: false,
        }
    }
}

impl PlayerSessionLifecycle {
    pub fn init_state(&mut self, q: &Value) -> Value {
        let reg = init_registration(
            b(q, "isDesktop"),
            b(q, "mpvInstalled"),
            b(q, "mpvProbeFailed"),
        );
        self.mpv_ready = reg["mpvReady"].as_bool().unwrap_or(false);
        self.is_playing_something = true;
        let hide = initial_chrome_hide_decision(true, b(q, "playing"), self.controls);
        if let Some(h) = &hide {
            self.controls = false;
        }
        json!({
            "registration": reg,
            "initialChromeHide": hide,
            "controls": self.controls,
        })
    }

    pub fn did_change_dependencies(&mut self, q: &Value) -> Value {
        let orientation = s(q, "orientation");
        let orient = orientation_gesture_decision(
            self.last_orientation.as_deref(),
            orientation,
            self.gesture_locked,
        );
        self.last_orientation = Some(orientation.to_string());
        self.gesture_locked = orient["gestureLocked"].as_bool().unwrap_or(false);
        if orient["unlock"].as_bool().unwrap_or(false) {
            self.controls = true;
        }

        let settings = q.get("playerSettings").unwrap_or(&Value::Null);
        let hot = hot_buffer_decision(
            self.opened,
            i(settings, "bufferMinSec"),
            i(settings, "bufferMaxSec"),
            self.last_applied_buffer_min,
            self.last_applied_buffer_max,
            b(q, "controllerPresent"),
        );
        if self.opened {
            if hot["changed"].as_bool().unwrap_or(false) {
                self.last_applied_buffer_min = i(settings, "bufferMinSec");
                self.last_applied_buffer_max = i(settings, "bufferMaxSec");
            }
            return json!({
                "orientation": orient,
                "buffer": hot,
                "firstOpen": false,
            });
        }

        let binding = first_open_binding(q);
        if binding["stopAndExit"].as_bool().unwrap_or(false) {
            self.controls = false;
            return json!({"orientation": orient, "buffer": hot, "firstOpen": true, "binding": binding});
        }
        self.opened = true;
        self.last_applied_buffer_min = i(settings, "bufferMinSec");
        self.last_applied_buffer_max = i(settings, "bufferMaxSec");
        json!({
            "orientation": orient,
            "buffer": hot,
            "firstOpen": true,
            "binding": binding,
        })
    }

    pub fn did_change_app_lifecycle_state(&mut self, q: &Value) -> Value {
        let state = s(q, "state");
        let d = lifecycle_state_decision(state, b(q, "controllerPresent"), self.holding_rate);
        self.playback_visible = d["playbackVisible"].as_bool().unwrap_or(false);
        if d["endHoldRate"].as_bool().unwrap_or(false) {
            self.holding_rate = false;
        }
        d
    }
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "isHistoryPlaceholder" => json!(is_history_placeholder(
            b(q, "loadFullDetailPresent"),
            b(q, "playlistIdentical")
        )),
        "persistentEpisodeIndex" => json!(persistent_episode_index(
            b(q, "playlistIdentical"),
            q.get("historyEpisodeIndex").and_then(Value::as_i64),
            i(q, "index")
        )),
        "initRegistration" => init_registration(b(q, "isDesktop"), b(q, "mpvInstalled"), b(q, "mpvProbeFailed")),
        "initialChromeHideDecision" => json!(initial_chrome_hide_decision(
            b(q, "mounted"),
            b(q, "playing"),
            b(q, "controls")
        )),
        "lifecycleStateDecision" => lifecycle_state_decision(s(q, "state"), b(q, "controllerPresent"), b(q, "holdingRate")),
        "hotBufferDecision" => hot_buffer_decision(
            b(q, "opened"),
            i(q, "settingsMin"),
            i(q, "settingsMax"),
            i(q, "lastMin"),
            i(q, "lastMax"),
            b(q, "controllerPresent"),
        ),
        "orientationGestureDecision" => orientation_gesture_decision(
            q.get("lastOrientation").and_then(Value::as_str),
            s(q, "orientation"),
            b(q, "gestureLocked"),
        ),
        "firstOpenBinding" => first_open_binding(q),
        "stateful" => {
            let mut state = PlayerSessionLifecycle {
                opened: b(q, "opened"),
                last_orientation: q.get("lastOrientation").and_then(Value::as_str).map(|x| x.to_string()),
                gesture_locked: b(q, "gestureLocked"),
                controls: b(q, "controls"),
                last_applied_buffer_min: i(q, "lastAppliedBufferMin"),
                last_applied_buffer_max: i(q, "lastAppliedBufferMax"),
                playback_visible: b(q, "playbackVisible"),
                holding_rate: b(q, "holdingRate"),
                mpv_ready: b(q, "mpvReady"),
                is_playing_something: b(q, "isPlayingSomething"),
            };
            let out = match s(q, "op") {
                "initState" => state.init_state(q),
                "didChangeDependencies" => state.did_change_dependencies(q),
                "didChangeAppLifecycleState" => state.did_change_app_lifecycle_state(q),
                _ => json!({"ok": false, "reason": "unknownOp"}),
            };
            json!({
                "result": out,
                "state": {
                    "opened": state.opened,
                    "lastOrientation": state.last_orientation,
                    "gestureLocked": state.gesture_locked,
                    "controls": state.controls,
                    "lastAppliedBufferMin": state.last_applied_buffer_min,
                    "lastAppliedBufferMax": state.last_applied_buffer_max,
                    "playbackVisible": state.playback_visible,
                    "holdingRate": state.holding_rate,
                    "mpvReady": state.mpv_ready,
                    "isPlayingSomething": state.is_playing_something,
                }
            })
        }
        _ => json!({"ok": false, "reason": "unknownAction"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_placeholder_and_persistent_index() {
        assert!(is_history_placeholder(true, true));
        assert!(!is_history_placeholder(false, true));
        assert!(!is_history_placeholder(true, false));
        assert_eq!(persistent_episode_index(true, Some(7), 0), 7);
        assert_eq!(persistent_episode_index(true, None, 3), 3);
        assert_eq!(persistent_episode_index(false, Some(7), 0), 0);
    }

    #[test]
    fn init_registration_and_chrome_hide() {
        let reg = init_registration(true, true, false);
        assert_eq!(reg["nativeFullScreenListener"], true);
        assert_eq!(reg["mpvReady"], true);
        assert_eq!(reg["isPlayingSomethingPostFrame"], true);
        let failed = init_registration(false, true, true);
        assert_eq!(failed["nativeFullScreenListener"], false);
        assert_eq!(failed["mpvReady"], false);
        assert_eq!(failed["mpvProbeErrorSwallowed"], true);
        let hide = initial_chrome_hide_decision(true, false, true).unwrap();
        assert_eq!(hide["controls"], false);
        assert_eq!(hide["cursorVisible"], false);
        assert_eq!(hide["usesHideTimer"], false);
        assert!(initial_chrome_hide_decision(true, true, true).is_none());
        assert!(initial_chrome_hide_decision(false, false, true).is_none());
    }

    #[test]
    fn lifecycle_and_buffer_hot_update() {
        let d = lifecycle_state_decision("paused", true, true);
        assert_eq!(d["playbackVisible"], false);
        assert_eq!(d["endHoldRate"], true);
        assert_eq!(d["watchBuffer"], true);
        let inactive = lifecycle_state_decision("inactive", false, false);
        assert_eq!(inactive["playbackVisible"], true);
        let hot = hot_buffer_decision(true, 5, 30, 2, 20, true);
        assert_eq!(hot["applyBufferRange"], true);
        assert_eq!(hot["bufferMinSec"], 5);
        let same = hot_buffer_decision(true, 5, 30, 5, 30, true);
        assert_eq!(same["applyBufferRange"], false);
        assert_eq!(same["mode"], "hotUpdate");
        assert_eq!(hot_buffer_decision(false, 5, 30, 5, 30, true)["mode"], "firstOpen");
    }

    #[test]
    fn orientation_unlock_and_first_open_binding_rules() {
        let unlocked = orientation_gesture_decision(Some("portrait"), "landscape", true);
        assert_eq!(unlocked["unlock"], true);
        assert_eq!(unlocked["gestureLocked"], false);
        assert_eq!(unlocked["controls"], true);
        assert_eq!(orientation_gesture_decision(None, "landscape", true)["unlock"], false);
        assert_eq!(orientation_gesture_decision(Some("portrait"), "landscape", false)["unlock"], false);

        let q = json!({
            "orientation": "landscape",
            "activeViewerId": "v1",
            "activeProfileId": "p1",
            "isMobile": true,
            "kMisaTv": true,
            "sessionViewerId": "",
            "ephemeral": false,
            "playerSettings": {"volume": 1.5, "incognito": true, "overlayVisible": true, "bufferMinSec": 3, "bufferMaxSec": 25},
            "danmakuSettings": {"enabled": true},
            "assistantPrefs": {"countdownSeconds": 8},
            "watchParty": {"hosting": false, "sharedMediaUrl": "https://a/b.m3u8", "sharedMediaSeq": 41, "remoteStateSeq": 9},
            "initialPlay": {"url": "https://a/b.m3u8"},
            "normalizedFit": "contain",
            "initialSeriesRate": 1.25,
        });
        let b = first_open_binding(&q);
        assert_eq!(b["stopAndExit"], false);
        assert_eq!(b["viewerId"], "v1");
        assert_eq!(b["ephemeral"], true);
        assert_eq!(b["viewingTracker"], false);
        assert_eq!(b["mobileLandscape"], true);
        assert_eq!(b["partyMediaAppliedSeq"], 41);
        assert_eq!(b["partyActionAppliedSeq"], 9);
        assert_eq!(b["volume"], 1.0);
        assert_eq!(b["lastVolume"], 1.0);
        assert_eq!(b["startDetailsTimer"], true);

        let restricted = json!({"permissionRestricted": true});
        assert_eq!(first_open_binding(&restricted)["stopAndExit"], true);
    }

    #[test]
    fn stateful_lifecycle_sequence() {
        let mut st = PlayerSessionLifecycle::default();
        let init = st.init_state(&json!({"isDesktop": true, "mpvInstalled": true, "playing": false}));
        assert_eq!(init["initialChromeHide"]["controls"], false);
        assert_eq!(st.controls, false);
        assert_eq!(st.is_playing_something, true);

        let dep = st.did_change_dependencies(&json!({
            "orientation": "landscape",
            "gestureLocked": true,
            "playerSettings": {"bufferMinSec": 4, "bufferMaxSec": 18, "incognito": false},
            "activeViewerId": "v1",
            "controllerPresent": true,
        }));
        assert_eq!(dep["firstOpen"], true);
        assert_eq!(st.opened, true);
        assert_eq!(st.last_applied_buffer_min, 4);
        assert_eq!(st.gesture_locked, false);
        // 首屏控制栏仍保持收起；只有方向变化且手势锁定时才解锁并展开。
        assert_eq!(st.controls, false);

        st.gesture_locked = true;
        let rotate = st.did_change_dependencies(&json!({
            "orientation": "portrait",
            "playerSettings": {"bufferMinSec": 4, "bufferMaxSec": 18},
            "controllerPresent": true,
        }));
        assert_eq!(rotate["orientation"]["unlock"], true);
        assert_eq!(st.controls, true);
        assert_eq!(st.gesture_locked, false);

        let hot = st.did_change_dependencies(&json!({
            "orientation": "portrait",
            "playerSettings": {"bufferMinSec": 6, "bufferMaxSec": 22},
            "controllerPresent": true,
        }));
        assert_eq!(hot["firstOpen"], false);
        assert_eq!(hot["buffer"]["applyBufferRange"], true);
        assert_eq!(st.last_applied_buffer_max, 22);

        st.holding_rate = true;
        let lc = st.did_change_app_lifecycle_state(&json!({"state": "paused", "controllerPresent": true}));
        assert_eq!(lc["endHoldRate"], true);
        assert_eq!(st.holding_rate, false);
        assert_eq!(st.playback_visible, false);
    }
}
