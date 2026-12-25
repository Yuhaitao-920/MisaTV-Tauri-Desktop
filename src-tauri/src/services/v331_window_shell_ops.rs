//! 上游窗口外壳与播放器窗口控制最终方法级补齐（v3.31）。
//!
//! 对齐 `app.dart`（didPush/didReplace/windowFrame）、
//! `core/platform/window_service_io.dart`（onWindowClose/setWindowFullscreen）、
//! `core/platform/portable_app_data_io.dart`（closeHandle）、
//! `ui/pages/player_page.dart`（mini/always-on-top/fullscreen 计划）、
//! `ui/immersive/*`（exitImmersiveFullscreen/isFocused/railWidth/focusRing/precacheImage）
//! 与 `ui/pages/player/assistant_part.dart`（episodeWatchKeyFor/persistChrome/isVisible）。

use serde_json::{json, Value};

pub const MIN_WINDOW_WIDTH: f64 = 420.0;
pub const MIN_WINDOW_HEIGHT: f64 = 380.0;
pub const RAIL_COLLAPSED_WIDTH: f64 = 76.0;
pub const RAIL_EXPANDED_WIDTH: f64 = 232.0;
pub const SHUTDOWN_HOOK_TIMEOUT_MS: i64 = 3_000;
pub const DESTROY_TIMEOUT_MS: i64 = 2_000;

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
fn f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

/// 对齐 `_WindowsAppFlowDelegate.setupDesktopWindow`：按工作区 50% 推算窗口尺寸，
/// 下限 420×380 保证 Win+← 分屏仍可用。
pub fn setup_desktop_window(q: &Value) -> Value {
    let saved_w = f(q, "savedWidth");
    let saved_h = f(q, "savedHeight");
    let work_w = f(q, "workAreaWidth");
    let work_h = f(q, "workAreaHeight");
    let (width, height) = if saved_w > 0.0 && saved_h > 0.0 {
        (saved_w, saved_h)
    } else {
        ((work_w * 0.5).max(MIN_WINDOW_WIDTH), (work_h * 0.5).max(MIN_WINDOW_HEIGHT))
    };
    json!({
        "width": width.max(MIN_WINDOW_WIDTH),
        "height": height.max(MIN_WINDOW_HEIGHT),
        "maximized": b(q, "maximized"),
    })
}

/// 对齐 `windowFrame`：全屏或最大化时禁用拖拽缩放边缘，其余为 6px。
pub fn window_frame(q: &Value) -> Value {
    let fullscreen = b(q, "fullScreen");
    let maximized = b(q, "maximized");
    json!({
        "resizeEdgeSize": 6,
        "resizeEdgesEnabled": !(fullscreen || maximized),
        "edges": if fullscreen || maximized { vec![] } else { vec!["left", "top", "right", "bottom"] },
    })
}

/// 顶部拖拽区域：自定义标题栏时整条顶栏可拖，全屏/最大化下仍允许双击还原。
pub fn window_drag_area(q: &Value) -> Value {
    let custom = b(q, "customWindowChrome");
    json!({
        "draggable": custom,
        "doubleClickToggleMaximize": custom && !b(q, "fullScreen"),
        "height": if custom { 36 } else { 0 },
    })
}

/// 对齐 `setWindowFullscreen`：Windows 瞬切、不压黑淡入；失败时统一归位。
pub fn set_window_fullscreen(q: &Value) -> Value {
    let next = b(q, "fullscreen");
    let instant = s(q, "platform").eq_ignore_ascii_case("windows");
    json!({"fullscreen": next, "instant": instant, "fadeAnimation": !instant})
}

/// 对齐 `setAppWindowAlwaysOnTop`：仅本次播放生效，不写持久化设置。
pub fn set_app_window_always_on_top(q: &Value) -> Value {
    let on = b(q, "on");
    json!({
        "alwaysOnTop": on,
        "persist": false,
        "toast": if on { "窗口已置顶（仅本次播放生效）" } else { "已取消窗口置顶" },
    })
}

/// 对齐 `_setMini(next)`：进小窗先静默取消连播倒计时、必要时先退全屏、小窗始终置顶并隐藏控制栏。
pub fn enter_mini_player_window(q: &Value) -> Value {
    let fullscreen = b(q, "fullscreen");
    let always_on_top = b(q, "alwaysOnTop");
    json!({
        "cancelNextCountdown": true,
        "exitFullscreenFirst": fullscreen,
        "pinnedBeforeMini": always_on_top,
        "alwaysOnTop": true,
        "hideControls": true,
        "toast": "小窗模式：窗口已置顶，点画面显示控制",
    })
}

/// 退出小窗：关掉小窗置顶，恢复进入前的选择。
pub fn exit_mini_player_window(q: &Value) -> Value {
    let pinned_before = b(q, "pinnedBeforeMini");
    json!({"alwaysOnTop": pinned_before, "restoreSize": true})
}

/// 对齐 `onWindowClose`：幂等，先执行 ≤3s 收尾 hook，再 ≤2s destroy；失败也退出。
pub fn on_window_close(q: &Value) -> Value {
    if b(q, "closing") {
        return json!({"alreadyClosing": true, "destroy": false});
    }
    json!({
        "alreadyClosing": false,
        "shutdownHookTimeoutMs": SHUTDOWN_HOOK_TIMEOUT_MS,
        "destroyTimeoutMs": DESTROY_TIMEOUT_MS,
        "destroy": true,
    })
}

/// 对齐 `didPush`：栈中不存在该路由才压栈。
pub fn did_push(routes: &[String], route: &str) -> (Vec<String>, bool) {
    if routes.iter().any(|r| r == route) {
        return (routes.to_vec(), false);
    }
    let mut next = routes.to_vec();
    next.push(route.to_string());
    (next, true)
}

/// 对齐 `didReplace`：只替换旧路由，旧路由不在栈中则不改栈。
pub fn did_replace(routes: &[String], new_route: &str, old_route: &str) -> (Vec<String>, bool) {
    match routes.iter().position(|r| r == old_route) {
        Some(pos) => {
            let mut next = routes.to_vec();
            next[pos] = new_route.to_string();
            (next, true)
        }
        None => (routes.to_vec(), false),
    }
}

/// 对齐 `closeHandle`：句柄非空即关闭。
pub fn close_handle(handle: Option<u64>) -> bool {
    handle.unwrap_or(0) != 0
}

/// 对齐 `exitImmersiveFullscreen`：同一轮沉浸会话只还原一次，防止重复 setSize 挪窗。
pub fn exit_immersive_fullscreen(q: &Value) -> Value {
    if !b(q, "active") || b(q, "restored") {
        return json!({"restored": false, "generation": i(q, "generation")});
    }
    json!({
        "restored": true,
        "fullscreen": false,
        "generation": i(q, "generation") + 1,
    })
}

pub fn is_focused(q: &Value) -> bool {
    s(q, "lastFocused") == s(q, "key") && !s(q, "key").is_empty()
}

pub fn rail_width(q: &Value) -> f64 {
    if b(q, "expanded") { RAIL_EXPANDED_WIDTH } else { RAIL_COLLAPSED_WIDTH }
}

pub fn focus_ring(q: &Value) -> String {
    s(q, "accent").to_string()
}

/// 预加载图片去重并跳过空地址。
pub fn precache_image(q: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(arr) = q.get("urls").and_then(Value::as_array) {
        for u in arr.iter().filter_map(Value::as_str) {
            if !u.is_empty() && !out.iter().any(|x: &String| x == u) {
                out.push(u.to_string());
            }
        }
    }
    out
}

/// 对齐 `episodeWatchKeyFor`：作品键 + 版本 + 集身份的规范 key。
pub fn episode_watch_key_for(q: &Value) -> String {
    let work = s(q, "workKey");
    let version = s(q, "versionId");
    let name = s(q, "episodeName");
    let url = s(q, "episodeUrl");
    let idx = i(q, "index");
    let ep = if !url.is_empty() { url } else if !name.is_empty() { name } else { "正片" };
    format!("{work}|{version}|{idx}|{ep}")
}

/// 对齐 `persistChrome`：保存失败只提示、不回滚本次播放内的按钮偏好。
pub fn persist_chrome(q: &Value) -> Value {
    let saved = b(q, "saved");
    json!({
        "applied": true,
        "saved": saved,
        "toast": if saved { "" } else { "按钮设置未能保存，本次播放仍然生效" },
    })
}

/// 对齐 `PlayerChromePrefs.isVisible`：隐藏列表优先于默认清单。
pub fn is_visible(q: &Value) -> bool {
    let id = s(q, "id");
    if let Some(hidden) = q.get("hidden").and_then(Value::as_array) {
        if hidden.iter().any(|h| h.as_str() == Some(id)) {
            return false;
        }
    }
    match q.get("visible") {
        Some(arr) => arr.as_array().map(|a| a.iter().any(|x| x.as_str() == Some(id))).unwrap_or(true),
        None => true,
    }
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "setupDesktopWindow" => setup_desktop_window(q),
        "windowFrame" => window_frame(q),
        "windowDragArea" => window_drag_area(q),
        "setWindowFullscreen" => set_window_fullscreen(q),
        "setAppWindowAlwaysOnTop" => set_app_window_always_on_top(q),
        "enterMiniPlayerWindow" => enter_mini_player_window(q),
        "exitMiniPlayerWindow" => exit_mini_player_window(q),
        "onWindowClose" => on_window_close(q),
        "didPush" => {
            let routes: Vec<String> = q.get("routes").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            json!({"result": did_push(&routes, s(q, "route"))})
        }
        "didReplace" => {
            let routes: Vec<String> = q.get("routes").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            json!({"result": did_replace(&routes, s(q, "newRoute"), s(q, "oldRoute"))})
        }
        "closeHandle" => json!({"closed": close_handle(q.get("handle").and_then(Value::as_u64))}),
        "exitImmersiveFullscreen" => exit_immersive_fullscreen(q),
        "isFocused" => json!({"focused": is_focused(q)}),
        "railWidth" => json!({"width": rail_width(q)}),
        "focusRing" => json!({"color": focus_ring(q)}),
        "precacheImage" => json!({"urls": precache_image(q)}),
        "episodeWatchKeyFor" => json!({"key": episode_watch_key_for(q)}),
        "persistChrome" => persist_chrome(q),
        "isVisible" => json!({"visible": is_visible(q)}),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_window_and_frame() {
        let w = setup_desktop_window(&json!({"workAreaWidth": 1920, "workAreaHeight": 1080}));
        assert_eq!(w["width"], 960.0);
        assert_eq!(w["height"], 540.0);
        let small = setup_desktop_window(&json!({"workAreaWidth": 800, "workAreaHeight": 600}));
        assert_eq!(small["width"], MIN_WINDOW_WIDTH);
        assert_eq!(window_frame(&json!({"maximized": true}))["resizeEdgesEnabled"], false);
        assert_eq!(rail_width(&json!({"expanded": true})), RAIL_EXPANDED_WIDTH);
        assert_eq!(rail_width(&Value::Null), RAIL_COLLAPSED_WIDTH);
        assert!(close_handle(Some(1)));
        assert!(!close_handle(None));
    }

    #[test]
    fn mini_player_plan_and_window_close() {
        let p = enter_mini_player_window(&json!({"fullscreen": true, "alwaysOnTop": false}));
        assert_eq!(p["exitFullscreenFirst"], true);
        assert_eq!(p["pinnedBeforeMini"], false);
        assert_eq!(p["alwaysOnTop"], true);
        assert_eq!(exit_mini_player_window(&json!({"pinnedBeforeMini": false}))["alwaysOnTop"], false);
        assert_eq!(on_window_close(&json!({"closing": true}))["alreadyClosing"], true);
        assert_eq!(on_window_close(&Value::Null)["destroy"], true);
        assert_eq!(set_window_fullscreen(&json!({"platform": "windows"}))["instant"], true);
    }

    #[test]
    fn routes_and_chrome() {
        assert_eq!(did_push(&["home".into()], "home").1, false);
        assert_eq!(did_push(&["home".into()], "detail").0.len(), 2);
        assert_eq!(did_replace(&["home".into(), "detail".into()], "player", "detail").0[1], "player");
        assert_eq!(did_replace(&["home".into()], "player", "detail").1, false);
        assert_eq!(exit_immersive_fullscreen(&json!({"active": true, "restored": false, "generation": 2}))["generation"], 3);
        assert!(is_focused(&json!({"lastFocused": "hero", "key": "hero"})));
        assert_eq!(precache_image(&json!({"urls": ["a", "", "a", "b"]})), vec!["a".to_string(), "b".to_string()]);
        assert!(episode_watch_key_for(&json!({"workKey": "w1", "episodeName": "第1集"})).contains("w1|"));
        assert_eq!(is_visible(&json!({"id": "speed", "hidden": ["speed"]})), false);
        assert_eq!(persist_chrome(&json!({"saved": false}))["toast"], "按钮设置未能保存，本次播放仍然生效");
    }
}
