//! 上游 `ui/**` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `FocusMemory.syncKeys`、`_ImmersiveHomePageState.queueFocus` / `queueRow`、
//! `TvChoiceItem.currentLabel`、`ImmersiveTokens.focusShadow`、
//! `_LivePlayerPageState.cancelStale`、`_MediaLibraryPageState.stillAuthorized`、
//! `AndroidVideoDisplay.popAndClose`、`_PerformanceLog.sampleTexture`、
//! `TimelinePreviewHooks.chapterMarks` / `createSourceFor`、
//! `SpiderDialogView.buildDialog`、`_FollowCenterState.addChip` 与
//! `FollowUi.updateShouldNotify`。
//! 关键约束：焦点记忆只同步有效键且有 fallback、横屏返回布局按刘海方向计算
//! turns、性能纹理采样受时钟/控制器/无痕/统计开关多重门禁且 250ms 超时、
//! 授权校验要求成员/服务器/对象身份/本地权限同时成立。

use serde_json::{json, Value};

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

/// 对齐 `lib/ui/immersive/focus_memory.dart::FocusMemory`：
/// 维护有效 key 集合与最后聚焦项，列表变化时安全退回 fallback 而不是乱塞焦点。
#[derive(Clone, Debug, Default)]
pub struct FocusMemory {
    valid_keys: std::collections::BTreeSet<String>,
    last_focused: Option<String>,
}

impl FocusMemory {
    pub fn new() -> Self { Self::default() }

    pub fn last_focused(&self) -> Option<&str> {
        self.last_focused.as_deref()
    }
    pub fn length(&self) -> usize { self.valid_keys.len() }
    pub fn has(&self, key: &str) -> bool { self.valid_keys.contains(key) }

    /// 同步当前列表的 key 集合，返回被移除的 key 供调用方释放 FocusNode。
    pub fn sync(&mut self, keys: &[String], fallback: Option<&str>) -> Vec<String> {
        let next: std::collections::BTreeSet<String> = keys.iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .collect();
        let removed: Vec<String> = self.valid_keys.difference(&next).cloned().collect();
        self.valid_keys = next;
        if let Some(prev) = self.last_focused.clone() {
            if !self.valid_keys.contains(&prev) {
                self.last_focused = fallback
                    .map(str::trim)
                    .filter(|fb| !fb.is_empty() && self.valid_keys.contains(*fb))
                    .map(str::to_string);
            }
        }
        removed
    }

    pub fn remember(&mut self, key: &str) {
        if key.is_empty() || !self.valid_keys.contains(key) { return; }
        self.last_focused = Some(key.to_string());
    }

    pub fn restore_target(&self, fallback: Option<&str>) -> Option<String> {
        if let Some(last) = &self.last_focused {
            if self.valid_keys.contains(last) { return Some(last.clone()); }
        }
        fallback
            .map(str::trim)
            .filter(|fb| self.valid_keys.contains(*fb))
            .map(str::to_string)
    }

    pub fn clear(&mut self) {
        self.valid_keys.clear();
        self.last_focused = None;
    }
}

/// 对齐 `FocusMemory.syncKeys`：过滤空键、去重并保留 fallback。
pub fn sync_keys(keys: &[String], fallback: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    for key in keys {
        let k = key.trim();
        if !k.is_empty() && !out.iter().any(|x| x == k) {
            out.push(k.to_string());
        }
    }
    if let Some(fb) = fallback {
        let fb = fb.trim();
        if !fb.is_empty() && !out.iter().any(|x| x == fb) {
            out.push(fb.to_string());
        }
    }
    out
}

/// 对齐 `_ImmersiveHomePageState.queueFocus`：按 shelf+index 生成稳定焦点节点键。
pub fn queue_focus(shelf: &str, index: i64) -> String {
    format!("focus::{shelf}::{index}")
}

/// 对齐 `_ImmersiveHomePageState.queueRow`：split 且左键按下时把焦点交还详情区。
pub fn queue_row(split: bool, key_event_down: bool, arrow_left: bool) -> Value {
    let handled = split && key_event_down && arrow_left;
    json!({"handled": handled, "focusTarget": if handled { "detailsFocus" } else { "none" }})
}

/// 对齐 `TvChoiceItem.currentLabel`：按当前值查找选项文案。
pub fn current_label(current: &str, options: &[Value]) -> String {
    options
        .iter()
        .find(|o| s(o, "value") == current)
        .map(|o| s(o, "label").to_string())
        .unwrap_or_default()
}

/// 对齐 `ImmersiveTokens.focusShadow`：焦点光晕参数。
pub fn focus_shadow(accent: &str) -> Value {
    json!({"color": accent, "blurRadius": 30, "offset": {"dx": 0, "dy": 12}})
}

/// 对齐 `_LivePlayerPageState.cancelStale`：结束播放尝试与诊断请求。
pub fn cancel_stale(diag_active: bool, diag_req: Option<&str>) -> Value {
    json!({
        "attemptEnded": diag_active,
        "requestEnded": diag_req.is_some(),
        "outcome": "cancelled",
        "failure": "cancelled",
    })
}

/// 对齐 `_MediaLibraryPageState.stillAuthorized`：成员/服务器/身份/权限四重校验。
pub fn still_authorized(
    mounted: bool,
    member_id: &str,
    active_viewer_id: &str,
    server_id: &str,
    active_server_id: &str,
    same_server_identity: bool,
    allowed: bool,
) -> bool {
    mounted
        && !member_id.is_empty()
        && member_id == active_viewer_id
        && !server_id.is_empty()
        && server_id == active_server_id
        && same_server_identity
        && allowed
}

/// 对齐 `AndroidVideoDisplay.popAndClose`：横屏返回布局按刘海方向估计 turns。
pub fn pop_and_close(
    portrait: Option<&Value>,
    landscape: bool,
    view_padding_left: i64,
    view_padding_right: i64,
) -> Value {
    if let Some(portrait) = portrait.filter(|_| landscape) {
        let turns = if view_padding_right > view_padding_left {
            1
        } else {
            -1
        };
        return json!({
            "pop": false,
            "returnLayout": {
                "portrait": portrait,
                "entryRotation": portrait.get("entryRotation").cloned().unwrap_or(Value::Null),
                "turns": turns,
            },
            "syncRotation": true,
        });
    }
    json!({"pop": true, "syncRotation": false})
}

/// 对齐 `_PerformanceLog.sampleTexture`：多重门禁后采样 Windows 渲染统计。
pub fn sample_texture(
    unavailable: bool,
    reading: bool,
    clock_running: bool,
    incognito: bool,
    statistics_enabled: bool,
    initialized: bool,
    same_controller: bool,
    same_log: bool,
    visible: bool,
    playing: bool,
    buffering: bool,
    timed_out: bool,
    stats: Option<Value>,
) -> Value {
    let gate = unavailable
        || reading
        || !clock_running
        || incognito
        || !statistics_enabled
        || !initialized;
    if gate {
        return json!({"sampled": false, "unavailable": unavailable});
    }
    let unavailable = timed_out;
    if timed_out
        || !clock_running
        || !same_controller
        || !same_log
        || incognito
        || !statistics_enabled
    {
        return json!({"sampled": false, "unavailable": unavailable});
    }
    let Some(stats) = stats else {
        return json!({"sampled": false, "unavailable": unavailable});
    };
    json!({
        "sampled": true,
        "unavailable": false,
        "stats": stats,
        "keepPrevious": visible && playing && !buffering,
    })
}

/// 对齐 `TimelinePreviewHooks.chapterMarks`：debug 钩子优先，否则空列表。
pub fn chapter_marks(debug: Option<&[Value]>) -> Vec<Value> {
    debug.map(|a| a.to_vec()).unwrap_or_default()
}

/// 对齐 `TimelinePreviewHooks.createSourceFor`：debug 工厂优先，否则默认源。
pub fn create_source_for(
    session_key: &str,
    duration_ms: i64,
    local_video_path: Option<&str>,
    factory: Option<Value>,
) -> Value {
    if let Some(factory) = factory {
        return factory;
    }
    json!({
        "sessionKey": session_key,
        "durationMs": duration_ms,
        "localVideoPath": local_video_path,
        "kind": "default",
    })
}

/// 对齐 `SpiderDialogView.buildDialog`：取消按钮与关闭回调受 cancelable 约束。
pub fn build_dialog(event: &Value, node_texts: &Value) -> Value {
    let cancelable = b(event, "cancelable");
    json!({
        "eventId": s(event, "id"),
        "onClose": format!("cancel({})", s(event, "id")),
        "showCloseButton": cancelable,
        "nodeTexts": node_texts,
    })
}

/// 对齐 `_FollowCenterState.addChip`：标签带分类计数，选中态切换变体。
pub fn add_chip(
    key: &str,
    label: &str,
    category_key: &str,
    count: i64,
    effective_category: &str,
) -> Value {
    json!({
        "key": key,
        "label": format!("{label} {count}"),
        "variant": if effective_category == category_key { "tabSelected" } else { "tab" },
        "dense": true,
        "onPressed": format!("selectCategory({category_key})"),
    })
}

/// 对齐 `FollowUi.updateShouldNotify`：仅亮度、TV 模式、窄屏变化才通知重建。
pub fn update_should_notify(
    old_brightness: &str,
    brightness: &str,
    old_tv: bool,
    tv: bool,
    old_narrow: bool,
    narrow: bool,
) -> bool {
    old_brightness != brightness || old_tv != tv || old_narrow != narrow
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "syncKeys" => json!(sync_keys(
            &q["keys"]
                .as_array()
                .map(|a| a
                    .iter()
                    .map(|x| x.as_str().unwrap_or("").to_string())
                    .collect::<Vec<String>>())
                .unwrap_or_default(),
            q.get("fallback").and_then(Value::as_str),
        )),
        "queueFocus" => json!(queue_focus(s(q, "shelf"), i(q, "index"))),
        "queueRow" => queue_row(b(q, "split"), b(q, "keyEventDown"), b(q, "arrowLeft")),
        "currentLabel" => json!(current_label(
            s(q, "current"),
            q["options"].as_array().map(|a| a.as_slice()).unwrap_or(&[]),
        )),
        "focusShadow" => focus_shadow(s(q, "accent")),
        "cancelStale" => cancel_stale(b(q, "diagActive"), q.get("diagReq").and_then(Value::as_str)),
        "stillAuthorized" => json!(still_authorized(
            b(q, "mounted"),
            s(q, "memberId"),
            s(q, "activeViewerId"),
            s(q, "serverId"),
            s(q, "activeServerId"),
            b(q, "sameServerIdentity"),
            b(q, "allowed"),
        )),
        "popAndClose" => pop_and_close(
            q.get("portrait"),
            b(q, "landscape"),
            i(q, "viewPaddingLeft"),
            i(q, "viewPaddingRight"),
        ),
        "sampleTexture" => sample_texture(
            b(q, "unavailable"),
            b(q, "reading"),
            b(q, "clockRunning"),
            b(q, "incognito"),
            b(q, "statisticsEnabled"),
            b(q, "initialized"),
            b(q, "sameController"),
            b(q, "sameLog"),
            b(q, "visible"),
            b(q, "playing"),
            b(q, "buffering"),
            b(q, "timedOut"),
            q.get("stats").cloned(),
        ),
        "chapterMarks" => json!(chapter_marks(Some(
            q["debug"]
                .as_array()
                .map(|a| a.as_slice())
                .unwrap_or_default()
        ))),
        "createSourceFor" => create_source_for(
            s(q, "sessionKey"),
            i(q, "durationMs"),
            q.get("localVideoPath").and_then(Value::as_str),
            q.get("factory").cloned(),
        ),
        "buildDialog" => build_dialog(
            q.get("event").unwrap_or(&json!({})),
            q.get("nodeTexts").unwrap_or(&json!({})),
        ),
        "addChip" => add_chip(
            s(q, "key"),
            s(q, "label"),
            s(q, "categoryKey"),
            i(q, "count"),
            s(q, "effectiveCategory"),
        ),
        "updateShouldNotify" => json!(update_should_notify(
            s(q, "oldBrightness"),
            s(q, "brightness"),
            b(q, "oldTv"),
            b(q, "tv"),
            b(q, "oldNarrow"),
            b(q, "narrow"),
        )),
        _ => json!({"error": "unknown upstream_immersive_ui_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_keys_filters_and_dedups() {
        let keys = vec!["a".into(), "".into(), "a".into(), " b ".into()];
        assert_eq!(
            sync_keys(&keys, Some("fallback")),
            vec!["a", "b", "fallback"]
        );
    }

    #[test]
    fn still_authorized_requires_every_condition() {
        let base = (true, "m1", "m1", "s1", "s1", true, true);
        assert!(still_authorized(
            *&base.0, base.1, base.2, base.3, base.4, base.5, base.6
        ));
        assert!(!still_authorized(
            false, base.1, base.2, base.3, base.4, base.5, base.6
        ));
        assert!(!still_authorized(
            base.0, "m2", base.2, base.3, base.4, base.5, base.6
        ));
        assert!(!still_authorized(
            base.0, base.1, base.2, base.3, "s2", base.5, base.6
        ));
        assert!(!still_authorized(
            base.0, base.1, base.2, base.3, base.4, false, base.6
        ));
        assert!(!still_authorized(
            base.0, base.1, base.2, base.3, base.4, base.5, false
        ));
    }

    #[test]
    fn pop_and_close_uses_padding_for_turns() {
        let portrait = json!({"w": 1080, "h": 1920, "entryRotation": 90});
        let out = pop_and_close(Some(&portrait), true, 0, 44);
        assert_eq!(out["pop"], false);
        assert_eq!(out["returnLayout"]["turns"], 1);
        assert_eq!(pop_and_close(Some(&portrait), false, 0, 44)["pop"], true);
        assert_eq!(pop_and_close(None, true, 0, 44)["pop"], true);
    }

    #[test]
    fn sample_texture_respects_gates_and_timeout() {
        let stats = Some(json!({"frames": 100}));
        assert_eq!(
            sample_texture(
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                stats.clone()
            )["sampled"],
            false
        );
        assert_eq!(
            sample_texture(
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                stats.clone()
            )["sampled"],
            false
        );
        assert_eq!(
            sample_texture(
                false,
                false,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                stats.clone()
            )["unavailable"],
            true
        );
        let ok = sample_texture(
            false, false, true, false, true, true, true, true, true, true, false, false, stats,
        );
        assert_eq!(ok["sampled"], true);
        assert_eq!(ok["keepPrevious"], true);
    }

    #[test]
    fn chips_dialog_label_and_notify() {
        let chip = add_chip("k", "收藏", "fav", 7, "fav");
        assert_eq!(chip["label"], "收藏 7");
        assert_eq!(chip["variant"], "tabSelected");
        let dialog = build_dialog(&json!({"id": "e1", "cancelable": false}), &json!({}));
        assert_eq!(dialog["showCloseButton"], false);
        assert_eq!(
            current_label(
                "b",
                &[
                    json!({"value": "a", "label": "A"}),
                    json!({"value": "b", "label": "B"})
                ]
            ),
            "B"
        );
        assert!(!update_should_notify(
            "dark", "dark", false, false, false, false
        ));
        assert!(update_should_notify(
            "dark", "light", false, false, false, false
        ));
        assert_eq!(queue_row(true, true, true)["handled"], true);
        assert_eq!(queue_focus("shelf", 3), "focus::shelf::3");
    }

    #[test]
    fn focus_memory_restores_and_falls_back_safely() {
        let mut m = FocusMemory::new();
        let strs = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        m.sync(&strs(&["a", "b", "c"]), None);
        m.remember("b");
        assert_eq!(m.last_focused(), Some("b"));
        assert_eq!(m.restore_target(None).as_deref(), Some("b"));
        m.remember("ghost");
        assert_eq!(m.last_focused(), Some("b"));
        m.sync(&strs(&["a", "b"]), Some("a"));
        assert_eq!(m.last_focused(), Some("b"));
        m.sync(&strs(&["a"]), Some("a"));
        assert_eq!(m.last_focused(), Some("a"));
        assert_eq!(m.restore_target(None).as_deref(), Some("a"));
        assert_eq!(m.restore_target(Some("zzz")).as_deref(), Some("a"));
        m.sync(&strs(&["a", "b"]), None);
        m.remember("b");
        assert_eq!(m.restore_target(Some("a")).as_deref(), Some("b"));
        m.clear();
        assert_eq!(m.restore_target(None), None);
    }
}
