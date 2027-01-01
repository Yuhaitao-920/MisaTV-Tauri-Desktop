//! 老板键：按上游 boss_key_service.dart 的行为实现。
//!
//! - 默认「未设置」不注册任何全局热键，不替用户占用组合键；
//! - 按下后暂停正在播放的视频并把窗口收进托盘；
//! - 再按一次、点托盘图标或点托盘菜单恢复窗口，并只在之前确实由老板键暂停时继续播放；
//! - 沉浸观影模式下热键仍注册，但不执行动作（与上游一致）。
//! - 退出前释放托盘与热键，避免 Windows 通知区留下幽灵图标。
//!
//! 平台差异：托盘 / 全局热键 / 窗口隐藏恢复都是桌面专属能力，Android 上
//! 整组 no-op（签名保持一致，调用方无需 cfg 分叉）。

use std::{
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(desktop)]
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow,
};
#[cfg(not(desktop))]
use tauri::{AppHandle, PhysicalPosition, PhysicalSize};

#[cfg(desktop)]
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
#[cfg(desktop)]
use tauri_plugin_mpv::MpvExt;

#[cfg(desktop)]
use crate::state::StateStore;

#[cfg(desktop)]
const SHOW_ID: &str = "misatv-boss-show";
#[cfg(desktop)]
const QUIT_ID: &str = "misatv-boss-quit";
#[cfg(desktop)]
const DEBOUNCE_MS: u128 = 600;

/// 老板键运行时状态。用原子量避免全局静默态的竞态。
#[derive(Default)]
pub struct BossKeyState {
    hidden: AtomicBool,
    busy: AtomicBool,
    paused_by_boss: AtomicBool,
    was_fullscreen: AtomicBool,
    was_maximized: AtomicBool,
    was_always_on_top: AtomicBool,
    saved_geometry: Mutex<Option<(PhysicalSize<u32>, PhysicalPosition<i32>)>>,
    last_press_ms: AtomicU64,
    current: Mutex<String>,
}

#[cfg(desktop)]
fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default()
}

/// 只接受上游提供的组合，未知值一律回落为「未设置」。
pub fn normalize(raw: &str) -> String {
    let value = raw.trim().to_lowercase().replace(' ', "");
    if value.is_empty() || value == "off" || value == "未设置" {
        return String::new();
    }
    let normalized = match value.as_str() {
        "ctrl+shift+b" => "Ctrl+Shift+B",
        "ctrl+alt+b" => "Ctrl+Alt+B",
        "ctrl+shift+f" => "Ctrl+Shift+F",
        "alt+q" => "Alt+Q",
        "alt+x" => "Alt+X",
        "alt+z" => "Alt+Z",
        "f12" => "F12",
        _ => return String::new(),
    };
    normalized.to_string()
}

pub fn label(raw: &str) -> String {
    let value = normalize(raw);
    if value.is_empty() {
        "未设置".to_string()
    } else {
        value
    }
}

/// 启动时创建托盘并按持久化设置注册热键。失败只写日志，不影响启动。
#[cfg(desktop)]
pub fn init(app: &AppHandle, value: &str) {
    if let Err(e) = init_tray(app) {
        log::warn!("[boss] 托盘初始化失败（忽略）：{e}");
    }
    if let Err(e) = apply(app, value) {
        log::warn!("[boss] 老板键注册失败（忽略）：{e}");
    }
}

/// Android：无托盘 / 全局热键，启动 no-op。
#[cfg(not(desktop))]
pub fn init(_app: &AppHandle, _value: &str) {}

#[cfg(desktop)]
fn init_tray(app: &AppHandle) -> Result<(), String> {
    let show = MenuItem::new(app, "显示 MisaTV", true, None::<&str>).map_err(|e| e.to_string())?;
    let quit = MenuItem::new(app, "退出 MisaTV", true, None::<&str>).map_err(|e| e.to_string())?;
    let menu = Menu::new(app).map_err(|e| e.to_string())?;
    menu.append(&show).map_err(|e| e.to_string())?;
    menu.append(&quit).map_err(|e| e.to_string())?;

    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| "默认窗口图标不可用".to_string())?;
    let tray: TrayIcon<tauri::Wry> = TrayIconBuilder::new()
        .icon(icon)
        .tooltip("MisaTV")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            SHOW_ID => restore(app),
            QUIT_ID => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                restore(tray.app_handle());
            }
        })
        .build(app)
        .map_err(|e| e.to_string())?;
    // 必须保持持有，否则 Windows 上托盘图标会被立即销毁。
    app.manage(tray);
    Ok(())
}

/// 更换老板键：先释放旧键再注册新键；未设置时不占用任何全局组合。
#[cfg(desktop)]
pub fn apply(app: &AppHandle, raw: &str) -> Result<String, String> {
    let value = normalize(raw);
    let state = app.state::<BossKeyState>();
    let previous = {
        let mut current = state.current.lock().map_err(|e| e.to_string())?;
        std::mem::take(&mut *current)
    };
    if !previous.is_empty() {
        let _ = app.global_shortcut().unregister(previous.as_str());
    }
    if value.is_empty() {
        log::info!("[boss] 老板键未设置（不占用全局热键）");
        return Ok(value);
    }
    app.global_shortcut()
        .register(value.as_str())
        .map_err(|e| format!("{} 注册失败（可能已被其它程序占用）：{}", label(&value), e))?;
    if let Ok(mut current) = state.current.lock() {
        *current = value.clone();
    }
    log::info!("[boss] 老板键已注册：{}", label(&value));
    Ok(value)
}

/// Android：无全局热键，设置原样返回（保存偏好但不占用组合键）。
#[cfg(not(desktop))]
pub fn apply(_app: &AppHandle, raw: &str) -> Result<String, String> {
    let value = normalize(raw);
    log::info!("[boss] Android 无老板键热键，偏好已保存：{}", label(&value));
    Ok(value)
}

/// 全局热键回调：去抖 + 沉浸模式不生效。
#[cfg(desktop)]
pub fn on_hotkey(app: &AppHandle, event_state: ShortcutState) {
    if event_state != ShortcutState::Pressed {
        return;
    }
    let state = app.state::<BossKeyState>();
    let now = now_ms();
    let last = state.last_press_ms.load(Ordering::Relaxed) as u128;
    if now.saturating_sub(last) < DEBOUNCE_MS {
        return;
    }
    state.last_press_ms.store(now as u64, Ordering::Relaxed);

    if app.state::<StateStore>().snapshot().settings.immersive_mode {
        return;
    }
    toggle(app);
}

#[cfg(desktop)]
fn main_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

#[cfg(desktop)]
pub fn toggle(app: &AppHandle) {
    let state = app.state::<BossKeyState>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    let hidden = state.hidden.load(Ordering::SeqCst);
    let result = if hidden {
        restore_inner(app, &state)
    } else {
        hide_inner(app, &state)
    };
    if let Err(e) = result {
        log::warn!("[boss] 切换窗口失败：{e}");
    }
    state.busy.store(false, Ordering::SeqCst);
}

#[cfg(desktop)]
pub fn restore(app: &AppHandle) {
    let state = app.state::<BossKeyState>();
    if !state.hidden.load(Ordering::SeqCst) {
        return;
    }
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Err(e) = restore_inner(app, &state) {
        log::warn!("[boss] 恢复窗口失败：{e}");
    }
    state.busy.store(false, Ordering::SeqCst);
}

#[cfg(desktop)]
fn hide_inner(app: &AppHandle, state: &BossKeyState) -> Result<(), String> {
    // 只有「老板键按下前确实在播放」才记录，避免误恢复用户原本暂停的片子。
    let mut pause_by_boss = false;
    if let Ok(st) = app.mpv().get_state(Default::default()) {
        if !st.paused && !st.path.is_empty() {
            let _ = app.mpv().pause(Default::default());
            pause_by_boss = true;
        }
    }
    state.paused_by_boss.store(pause_by_boss, Ordering::SeqCst);

    if let Some(window) = main_window(app) {
        // 记下隐藏前的窗口形态（全屏 / 最大化 / 小窗尺寸与置顶），还原时按原样恢复，
        // 对齐上游 `hideAppWindowToTray` / `restoreAppWindowFromTray`。
        state
            .was_fullscreen
            .store(window.is_fullscreen().unwrap_or(false), Ordering::SeqCst);
        state
            .was_maximized
            .store(window.is_maximized().unwrap_or(false), Ordering::SeqCst);
        state
            .was_always_on_top
            .store(window.is_always_on_top().unwrap_or(false), Ordering::SeqCst);
        if let Ok(mut g) = state.saved_geometry.lock() {
            *g = match (window.inner_size(), window.outer_position()) {
                (Ok(size), Ok(pos)) => Some((size, pos)),
                _ => None,
            };
        }
        let _ = window.set_fullscreen(false);
        window.hide().map_err(|e| e.to_string())?;
    }
    state.hidden.store(true, Ordering::SeqCst);
    log::info!(
        "[boss] 老板键：已隐藏到托盘{}",
        if pause_by_boss {
            "，播放已暂停"
        } else {
            ""
        }
    );
    Ok(())
}

#[cfg(desktop)]
fn restore_inner(app: &AppHandle, state: &BossKeyState) -> Result<(), String> {
    if let Some(window) = main_window(app) {
        window.show().map_err(|e| e.to_string())?;
        let _ = window.unminimize();
        let geometry = state.saved_geometry.lock().ok().and_then(|mut g| g.take());
        // 先恢复普通窗口几何，再按隐藏前形态叠加最大化 / 全屏 / 置顶。
        if let Some((size, pos)) = geometry {
            let _ = window.set_size(size);
            let _ = window.set_position(pos);
        }
        let _ = window.set_always_on_top(state.was_always_on_top.swap(false, Ordering::SeqCst));
        if state.was_maximized.swap(false, Ordering::SeqCst) {
            let _ = window.maximize();
        }
        if state.was_fullscreen.swap(false, Ordering::SeqCst) {
            let _ = window.set_fullscreen(true);
        }
        let _ = window.set_focus();
    }
    state.hidden.store(false, Ordering::SeqCst);
    if state.paused_by_boss.swap(false, Ordering::SeqCst) {
        let _ = app.mpv().play(Default::default());
    }
    log::info!("[boss] 老板键：已恢复窗口");
    Ok(())
}

/// 退出时释放托盘与热键，避免通知区幽灵图标。
#[cfg(desktop)]
pub fn shutdown(app: &AppHandle) {
    let state = app.state::<BossKeyState>();
    if let Ok(current) = state.current.lock() {
        if !current.is_empty() {
            let _ = app.global_shortcut().unregister(current.as_str());
        }
    }
    if let Some(tray) = app.try_state::<TrayIcon<tauri::Wry>>() {
        let _ = tray.set_visible(false);
    }
}

/// Android：无托盘 / 热键，退出 no-op。
#[cfg(not(desktop))]
pub fn shutdown(_app: &AppHandle) {}
