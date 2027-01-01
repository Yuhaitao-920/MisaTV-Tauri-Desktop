//! 海绵源滑块验证弹窗（对齐上游 `lib/ui/widgets/hyms_captcha_dialog.dart`）。
//!
//! 用主窗口内的原生子 WebView 加载阿里云滑块验证页，注入 `_installScript` 的 Tauri 版：
//! JS 通过 `https://hyms.localhost/{session,verify}` 调 Rust 自定义 HTTPS 协议，
//! 绕过验证页对 jQuery / 同步跨域 XHR 的依赖，并把 `session_id / sig / nc_token` 与
//! WebView2 Cookie 一起交回 `hyms_native`，再调 `/api/video/collection` 换真实 m3u8。
//! 使用桌面浏览器 UA（上游明确要求：伪装移动端会被阿里云判虚拟环境 F009）。

use std::sync::{Mutex, OnceLock};

use http::{header, Method, Response, StatusCode};
use serde_json::Value;
use tauri::{AppHandle, LogicalPosition, LogicalSize, UriSchemeContext, WebviewUrl};
#[cfg(desktop)]
use tauri::{
    webview::{PageLoadEvent, WebviewBuilder},
    Manager,
};

use super::hyms_native::{self, VerifySession};
use super::web_login;

const SCHEME: &str = "hyms";
const LABEL: &str = "hyms-captcha";
const BRIDGE_ORIGIN: &str = "https://hyms.localhost";
const CAPTCHA_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0";
const COOKIE_DOMAINS: [&str; 4] = [
    "u.gslock.com",
    "u.yyxdmn.com",
    "u.jsyysm.com",
    "aliyuncs.com",
];
const INSTALL_SCRIPT: &str = include_str!("hyms_captcha_script.js");

#[derive(Default)]
struct CaptchaState {
    running: bool,
    done: bool,
    page_url: String,
    /// 上游 `hyms_captcha_dialog.dart` do_v2 载荷的 `sceneId`，用于日志定位。
    scene_id: String,
    session: Option<VerifySession>,
}

/// 上游 `do_v2` 载荷 `sceneId` 读取与诊断行拼接。
pub fn scene_id_of(payload: &Value) -> String {
    payload.get("sceneId").and_then(Value::as_str).unwrap_or("").trim().to_string()
}

pub fn diagnostic_line(payload: &Value) -> String {
    format!(" scene={}", scene_id_of(payload))
}

fn state() -> &'static Mutex<CaptchaState> {
    static STATE: OnceLock<Mutex<CaptchaState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(CaptchaState::default()))
}

fn reply(status: StatusCode, body: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::ACCESS_CONTROL_ALLOW_METHODS, "POST, GET, OPTIONS")
        .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "Content-Type")
        .body(body.as_bytes().to_vec())
        .unwrap_or_else(|_| Response::new(body.as_bytes().to_vec()))
}

/// 注册到 `tauri::Builder::register_uri_scheme_protocol("hyms", ...)`。
pub fn protocol_handler(
    ctx: UriSchemeContext<'_, tauri::Wry>,
    request: http::Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let path = request.uri().path().to_string();
    if request.method() == Method::OPTIONS {
        return reply(StatusCode::NO_CONTENT, "{}");
    }
    if path == "/ping" {
        return reply(StatusCode::OK, r#"{"ok":true}"#);
    }
    if request.method() != Method::POST {
        return reply(StatusCode::METHOD_NOT_ALLOWED, r#"{"ok":false}"#);
    }
    let Ok(body) = std::str::from_utf8(request.body()) else {
        return reply(StatusCode::BAD_REQUEST, r#"{"ok":false}"#);
    };
    let Ok(json) = serde_json::from_str::<Value>(body) else {
        return reply(StatusCode::BAD_REQUEST, r#"{"ok":false}"#);
    };
    match path.as_str() {
        "/session" => {
            let session_id = json.get("session_id").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let sig = json.get("sig").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let nc_token = json.get("nc_token").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let js_cookie = json.get("cookie").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if sig.is_empty() || nc_token.is_empty() {
                return reply(StatusCode::OK, r#"{"ok":false}"#);
            }
            // WebView2 CookieManager 读到的 HttpOnly Cookie（含 u.gslock.com 等域）。
            let mut cookie_parts = vec![js_cookie];
            if let Ok(cookies) = web_login::read_cookies_for_label(ctx.app_handle(), LABEL) {
                let domains: Vec<String> = COOKIE_DOMAINS.iter().map(|s| s.to_string()).collect();
                let pairs = web_login::filter_cookie_pairs(&cookies, &domains);
                if !pairs.is_empty() {
                    cookie_parts.push(pairs.join("; "));
                }
            }
            let session = VerifySession {
                session_id,
                sig,
                nc_token,
                cookie: dedup_cookie(&cookie_parts.join("; ")),
            };
            hyms_native::set_verify_session(session.clone());
            if let Ok(mut guard) = state().lock() {
                guard.done = true;
                guard.session = Some(session);
            }
            reply(StatusCode::OK, r#"{"ok":true}"#)
        }
        "/verify" => {
            if let Ok(mut guard) = state().lock() {
                guard.scene_id = scene_id_of(&json);
            }
            let mut params = json.clone();
            if let Some(obj) = params.as_object_mut() {
                obj.remove("pageUrl");
                obj.remove("ua");
            }
            let page_url = state()
                .lock()
                .ok()
                .map(|g| g.page_url.clone())
                .unwrap_or_default();
            let ua = json.get("ua").and_then(Value::as_str).unwrap_or(CAPTCHA_USER_AGENT);
            let (ok, _cookie) =
                hyms_native::verify_do_v2_sync(&params.to_string(), &page_url, ua);
            reply(
                StatusCode::OK,
                &format!(r#"{{"captchaVerifyResult":{}}}"#, if ok { "true" } else { "false" }),
            )
        }
        _ => reply(StatusCode::NOT_FOUND, r#"{"ok":false}"#),
    }
}

/// 按 Cookie 名去重合并（后面的覆盖前面的）。
pub fn dedup_cookie(raw: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for item in raw.split(';') {
        let item = item.trim();
        if item.is_empty() || !item.contains('=') {
            continue;
        }
        let key = item.split('=').next().unwrap_or("");
        parts.retain(|p| p.split('=').next().unwrap_or("") != key);
        parts.push(item.to_string());
    }
    parts.join("; ")
}

/// 在主窗口的占位矩形内创建滑块验证子 WebView。
#[cfg(desktop)]
pub fn open(app: &AppHandle, check_url: &str, x: f64, y: f64, width: f64, height: f64) -> Result<(), String> {
    let url = check_url.parse::<url::Url>().map_err(|e| e.to_string())?;
    if url.scheme() != "https" && url.scheme() != "http" {
        return Err("验证页地址无效".to_string());
    }
    close(app);
    {
        let mut guard = state().lock().map_err(|e| e.to_string())?;
        guard.running = true;
        guard.done = false;
        guard.session = None;
        guard.page_url = check_url.to_string();
    }
    let win = app.get_window("main").ok_or_else(|| "主窗口未就绪".to_string())?;
    let pos = LogicalPosition::new(x.max(0.0), y.max(0.0));
    let size = LogicalSize::new(width.max(320.0), height.max(400.0));
    let script = INSTALL_SCRIPT.to_string();
    let builder = WebviewBuilder::new(LABEL, WebviewUrl::External(url))
        .user_agent(CAPTCHA_USER_AGENT)
        .use_https_scheme(true)
        .initialization_script(script.clone())
        .on_page_load(move |wv, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                // Windows WebView2 的 initialization_script 在部分版本不生效，加载后补注入。
                let _ = wv.eval(&script);
            }
        });
    if let Err(e) = win.add_child(builder, pos, size) {
        if let Ok(mut guard) = state().lock() {
            guard.running = false;
        }
        return Err(e.to_string());
    }
    log::info!("[海绵验证] 打开滑块验证页 {check_url}");
    Ok(())
}

/// Android：无多 WebView 子窗口，验证页承载不了滑块验证（由蜘蛛端自行回退）。
#[cfg(not(desktop))]
pub fn open(_app: &AppHandle, _check_url: &str, _x: f64, _y: f64, _width: f64, _height: f64) -> Result<(), String> {
    Err("Android 不支持内嵌滑块验证页".to_string())
}

/// 同步弹窗布局变化时的子 WebView 位置。
#[cfg(desktop)]
pub fn sync_bounds(app: &AppHandle, x: f64, y: f64, width: f64, height: f64) -> Result<(), String> {
    if let Some(wv) = app.get_webview(LABEL) {
        wv.set_position(LogicalPosition::new(x.max(0.0), y.max(0.0)))
            .map_err(|e| e.to_string())?;
        wv.set_size(LogicalSize::new(width.max(320.0), height.max(400.0)))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Android：无子 WebView，no-op。
#[cfg(not(desktop))]
pub fn sync_bounds(_app: &AppHandle, _x: f64, _y: f64, _width: f64, _height: f64) -> Result<(), String> {
    Ok(())
}

/// 关闭验证页并取消等待。
pub fn close(app: &AppHandle) {
    #[cfg(desktop)]
    if let Some(wv) = app.get_webview(LABEL) {
        let _ = wv.close();
    }
    if let Ok(mut guard) = state().lock() {
        guard.running = false;
        guard.done = false;
        guard.session = None;
        guard.page_url.clear();
    }
}

/// 供前端轮询：idle / running / done / cancelled。
pub fn status() -> serde_json::Value {
    let guard = state().lock().ok();
    let (running, done, has_session, scene_id) = guard
        .as_ref()
        .map(|g| (g.running, g.done, g.session.as_ref().map(|s| s.is_usable()).unwrap_or(false), g.scene_id.clone()))
        .unwrap_or((false, false, false, String::new()));
    let state_name = if done && has_session {
        "done"
    } else if running {
        "running"
    } else {
        "idle"
    };
    serde_json::json!({ "state": state_name, "cookie": has_session, "sceneId": scene_id })
}

#[cfg(test)]
mod tests_hyms_captcha {
    use super::*;

    #[test]
    fn dedup_cookie_keeps_last_value() {
        let merged = dedup_cookie("a=1; b=2; a=3; c=4");
        assert_eq!(merged, "b=2; a=3; c=4");
    }

    #[test]
    fn install_script_uses_https_bridge() {
        assert!(INSTALL_SCRIPT.contains(BRIDGE_ORIGIN));
        assert!(INSTALL_SCRIPT.contains("/api/check/do_v2"));
        assert!(INSTALL_SCRIPT.contains("getSlideVerifyData"));
        assert!(!INSTALL_SCRIPT.contains("flutter_inappwebview"));
    }

    #[test]
    fn scene_id_diagnostic_line_matches_upstream() {
        assert_eq!(scene_id_of(&serde_json::json!({"sceneId": " SC-1 "})), "SC-1");
        assert_eq!(diagnostic_line(&serde_json::json!({"sceneId": "SC-1"})), " scene=SC-1");
        assert_eq!(diagnostic_line(&serde_json::json!({})), " scene=");
    }
}
