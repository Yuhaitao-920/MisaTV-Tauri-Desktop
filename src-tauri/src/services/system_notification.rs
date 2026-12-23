//! Windows 原生托盘气泡通知桥（对齐上游 `core/platform/system_notification_bridge.dart`）。
//!
//! 上游 Windows 用托盘气泡真实投递追剧提醒，并以 `clicked` 回调回传通知 id；
//! WebView2 的 `Notification` API 在桌面端不可靠，这里由 Rust 直接调用
//! `Shell_NotifyIconW` 投递，点击气泡时向前端发射 `notification-clicked` 事件。
//! Windows 托盘同一时刻只有一个气泡，取消即移除托盘图标（与上游一致）。
//! 权限、去重、静默时段与内容权限仍由调用方（提醒引擎）判断。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use tauri::{AppHandle, Emitter};

#[cfg(target_os = "windows")]
use std::ffi::{c_void, OsStr};
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;

pub const CLICK_EVENT: &str = "notification-clicked";
pub const MULTIPLE_ID: &str = "__multiple__";

const MAX_TITLE_UNITS: usize = 63;
const MAX_BODY_UNITS: usize = 255;
const MAX_ID_LEN: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationText {
    pub id: String,
    pub title: String,
    pub body: String,
}

/// 纯规则：清洗标题/正文并按 Win32 缓冲区上限截断，拒绝空 id。
pub fn sanitize_notification(id: &str, title: &str, body: &str) -> Option<NotificationText> {
    let id = id.trim();
    if id.is_empty() || id.len() > MAX_ID_LEN {
        return None;
    }
    let clean = |s: &str, max_units: usize| -> String {
        let mut units: Vec<u16> = Vec::new();
        for ch in s.chars() {
            let c = if ch.is_control() { ' ' } else { ch };
            let mut buf = [0u16; 2];
            let len = c.encode_utf16(&mut buf).len();
            for &u in &buf[..len] {
                if units.len() >= max_units {
                    break;
                }
                units.push(u);
            }
            if units.len() >= max_units {
                break;
            }
        }
        String::from_utf16_lossy(&units).trim().to_string()
    };
    let title = clean(title, MAX_TITLE_UNITS);
    let body = clean(body, MAX_BODY_UNITS);
    if title.is_empty() || body.is_empty() {
        return None;
    }
    Some(NotificationText {
        id: id.to_string(),
        title,
        body,
    })
}

/// 纯规则：当前通知 id 是否落在取消列表中；空列表表示取消全部。
pub fn should_cancel(current_id: &str, ids: &[String]) -> bool {
    if current_id.is_empty() {
        return false;
    }
    ids.is_empty() || ids.iter().any(|id| id == current_id)
}

pub fn supported() -> bool {
    cfg!(target_os = "windows")
}

pub fn request_permission() -> bool {
    supported()
}

#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
struct HwndHandle(*mut std::ffi::c_void);

#[cfg(target_os = "windows")]
unsafe impl Send for HwndHandle {}

#[cfg(target_os = "windows")]
static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
#[cfg(target_os = "windows")]
static CURRENT_ID: Mutex<String> = Mutex::new(String::new());
#[cfg(target_os = "windows")]
static TRAY_READY: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "windows")]
static TRAY_ADDED: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "windows")]
static TRAY_HWND: Mutex<Option<HwndHandle>> = Mutex::new(None);

/// 由 `lib.rs` setup 安装一次 AppHandle，启动托盘消息线程。
pub fn install(app: &AppHandle) {
    #[cfg(target_os = "windows")]
    {
        if let Ok(mut guard) = APP.lock() {
            *guard = Some(app.clone());
        }
        if TRAY_READY.load(Ordering::SeqCst) {
            return;
        }
        std::thread::Builder::new()
            .name("misatv-tray-notify".into())
            .spawn(win::tray_message_loop)
            .ok();
    }
    #[cfg(not(target_os = "windows"))]
    let _ = app;
}

/// 真实展示一条系统通知；只有平台确认显示后才返回 true。
pub fn show(id: &str, title: &str, body: &str) -> bool {
    let Some(text) = sanitize_notification(id, title, body) else {
        return false;
    };
    #[cfg(target_os = "windows")]
    {
        if !TRAY_READY.load(Ordering::SeqCst) {
            for _ in 0..40 {
                if TRAY_READY.load(Ordering::SeqCst) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
        }
        if !TRAY_READY.load(Ordering::SeqCst) {
            return false;
        }
        if let Ok(mut guard) = CURRENT_ID.lock() {
            *guard = text.id.clone();
        }
        win::show_balloon(&text)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = text;
        false
    }
}

pub fn cancel_all() {
    cancel(&[]);
}

pub fn cancel(ids: &[String]) {
    #[cfg(target_os = "windows")]
    {
        let current = CURRENT_ID.lock().ok().map(|g| g.clone()).unwrap_or_default();
        if should_cancel(&current, ids) {
            win::remove_icon();
            TRAY_ADDED.store(false, Ordering::SeqCst);
            if let Ok(mut g) = CURRENT_ID.lock() {
                g.clear();
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = ids;
}

#[cfg(target_os = "windows")]
mod win {
    use super::*;

    const NIM_ADD: u32 = 0;
    const NIM_MODIFY: u32 = 1;
    const NIM_DELETE: u32 = 2;
    const NIF_MESSAGE: u32 = 0x0000_0001;
    const NIF_TIP: u32 = 0x0000_0004;
    const NIF_INFO: u32 = 0x0000_0010;
    const NIIF_INFO: u32 = 0x0000_0001;
    const WM_USER: u32 = 0x0400;
    const TRAY_CALLBACK: u32 = WM_USER + 20;
    const WM_DESTROY: u32 = 0x0002;
    const NIN_BALLOONUSERCLICK: u32 = 5;
    const HWND_MESSAGE: *mut c_void = -3isize as *mut c_void;

    #[repr(C)]
    struct NotifyIconDataW {
        cb_size: u32,
        hwnd: *mut c_void,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        h_icon: *mut c_void,
        sz_tip: [u16; 128],
        dw_state: u32,
        dw_state_mask: u32,
        sz_info: [u16; 256],
        u_timeout: u32,
        sz_info_title: [u16; 64],
        dw_info_flags: u32,
        guid_item: [u8; 16],
        h_balloon_icon: *mut c_void,
    }

    impl NotifyIconDataW {
        fn new() -> Self {
            Self {
                cb_size: std::mem::size_of::<Self>() as u32,
                hwnd: std::ptr::null_mut(),
                u_id: 1,
                u_flags: 0,
                u_callback_message: TRAY_CALLBACK,
                h_icon: std::ptr::null_mut(),
                sz_tip: [0u16; 128],
                dw_state: 0,
                dw_state_mask: 0,
                sz_info: [0u16; 256],
                u_timeout: 0,
                sz_info_title: [0u16; 64],
                dw_info_flags: 0,
                guid_item: [0u8; 16],
                h_balloon_icon: std::ptr::null_mut(),
            }
        }
    }

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt: Point,
        l_private: u32,
    }

    type WndProc = extern "system" fn(*mut c_void, u32, usize, isize) -> isize;

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: Option<WndProc>,
        h_instance: *mut c_void,
        h_icon: *mut c_void,
        h_cursor: *mut c_void,
        hbr_background: *mut c_void,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: *mut c_void,
    }

    #[link(name = "shell32")]
    extern "system" {
        fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NotifyIconDataW) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(lp_wnd_class: *const WndClassExW) -> u16;
        fn UnregisterClassW(lp_class_name: *const u16, h_instance: *mut c_void) -> i32;
        fn CreateWindowExW(
            dw_ex_style: u32,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: u32,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            hwnd_parent: *mut c_void,
            h_menu: *mut c_void,
            h_instance: *mut c_void,
            lp_param: *mut c_void,
        ) -> *mut c_void;
        fn DefWindowProcW(hwnd: *mut c_void, msg: u32, w_param: usize, l_param: isize) -> isize;
        fn GetMessageW(lp_msg: *mut Msg, hwnd: *mut c_void, msg_filter_min: u32, msg_filter_max: u32) -> i32;
        fn TranslateMessage(lp_msg: *const Msg) -> i32;
        fn DispatchMessageW(lp_msg: *const Msg) -> isize;
        fn PostQuitMessage(n_exit_code: i32);
        fn DestroyWindow(hwnd: *mut c_void) -> i32;
    }

    fn to_u16_buf(s: &str, capacity: usize) -> [u16; 256] {
        let mut buf = [0u16; 256];
        for (i, unit) in OsStr::new(s).encode_wide().take(capacity - 1).enumerate() {
            buf[i] = unit;
        }
        buf
    }

    fn fixed_tip_buf(s: &str) -> [u16; 128] {
        let mut buf = [0u16; 128];
        for (i, unit) in OsStr::new(s).encode_wide().take(127).enumerate() {
            buf[i] = unit;
        }
        buf
    }

    fn fixed_title_buf(s: &str) -> [u16; 64] {
        let mut buf = [0u16; 64];
        for (i, unit) in OsStr::new(s).encode_wide().take(63).enumerate() {
            buf[i] = unit;
        }
        buf
    }

    extern "system" fn tray_wnd_proc(
        hwnd: *mut c_void,
        msg: u32,
        w_param: usize,
        l_param: isize,
    ) -> isize {
        if msg == TRAY_CALLBACK {
            let code = (l_param as u32) & 0xffff;
            if code == NIN_BALLOONUSERCLICK {
                let id = CURRENT_ID.lock().ok().map(|g| g.clone()).unwrap_or_default();
                if !id.is_empty() {
                    if let Some(app) = APP.lock().ok().and_then(|g| g.clone()) {
                        let _ = app.emit(CLICK_EVENT, id);
                    }
                }
                TRAY_ADDED.store(false, Ordering::SeqCst);
            }
            return 0;
        }
        if msg == WM_DESTROY {
            unsafe { PostQuitMessage(0) };
            return 0;
        }
        unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
    }

    pub fn tray_message_loop() {
        let class_name: Vec<u16> = OsStr::new("MisaTVTrayNotify\0").encode_wide().collect();
        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(tray_wnd_proc),
            h_instance: std::ptr::null_mut(),
            h_icon: std::ptr::null_mut(),
            h_cursor: std::ptr::null_mut(),
            hbr_background: std::ptr::null_mut(),
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: std::ptr::null_mut(),
        };
        unsafe {
            if RegisterClassExW(&wc) == 0 {
                return;
            }
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if hwnd.is_null() {
                UnregisterClassW(class_name.as_ptr(), std::ptr::null_mut());
                return;
            }
            if let Ok(mut g) = TRAY_HWND.lock() {
                *g = Some(HwndHandle(hwnd));
            }
            TRAY_READY.store(true, Ordering::SeqCst);
            let mut msg = Msg {
                hwnd: std::ptr::null_mut(),
                message: 0,
                w_param: 0,
                l_param: 0,
                time: 0,
                pt: Point { x: 0, y: 0 },
                l_private: 0,
            };
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let _ = DestroyWindow(hwnd);
            UnregisterClassW(class_name.as_ptr(), std::ptr::null_mut());
            TRAY_READY.store(false, Ordering::SeqCst);
            if let Ok(mut g) = TRAY_HWND.lock() {
                *g = None;
            }
        }
    }

    pub fn show_balloon(text: &NotificationText) -> bool {
        let Some(hwnd) = TRAY_HWND.lock().ok().and_then(|g| g.map(|h| h.0)) else {
            return false;
        };
        let mut data = NotifyIconDataW::new();
        data.hwnd = hwnd;
        data.sz_tip = fixed_tip_buf("MisaTV");
        if !TRAY_ADDED.load(Ordering::SeqCst) {
            data.u_flags = NIF_MESSAGE | NIF_TIP;
            if unsafe { Shell_NotifyIconW(NIM_ADD, &data) } == 0 {
                return false;
            }
            TRAY_ADDED.store(true, Ordering::SeqCst);
        }
        data.u_flags = NIF_MESSAGE | NIF_TIP | NIF_INFO;
        data.sz_info = to_u16_buf(&text.body, MAX_BODY_UNITS + 1);
        data.sz_info_title = fixed_title_buf(&text.title);
        data.u_timeout = 6000;
        data.dw_info_flags = NIIF_INFO;
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) != 0 }
    }

    pub fn remove_icon() {
        let Some(hwnd) = TRAY_HWND.lock().ok().and_then(|g| g.map(|h| h.0)) else {
            return;
        };
        let mut data = NotifyIconDataW::new();
        data.hwnd = hwnd;
        unsafe { Shell_NotifyIconW(NIM_DELETE, &data) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_truncates_and_rejects_empty() {
        let long_title = "标".repeat(100);
        let n = sanitize_notification(" k1 ", &long_title, "有更新\n请查看").unwrap();
        assert_eq!(n.id, "k1");
        assert_eq!(n.title.encode_utf16().count(), MAX_TITLE_UNITS);
        assert!(n.body.contains("有更新 请查看"));
        assert!(sanitize_notification("", "t", "b").is_none());
        assert!(sanitize_notification("k", "  ", "b").is_none());
    }

    #[test]
    fn cancel_semantics_match_windows_single_balloon() {
        assert!(should_cancel("k1", &[]));
        assert!(should_cancel("k1", vec!["k2".into(), "k1".into()].as_slice()));
        assert!(!should_cancel("k1", &["k2".into()]));
        assert!(!should_cancel("", &[]));
    }
}
