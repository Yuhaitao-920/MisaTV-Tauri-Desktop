//! 上游 `app.dart` 与 `core/**` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `_AppTitleBarObserver.didRemove`、`AppLog.exportLatestLog` /
//! `shareLatestLog`、`AppHttp.authHeadersOf` / `probeText`、
//! `ProxyHttpOverrides.createHttpClient`、`RuntimeFetch.fileFromAny`、
//! `_WindowsTextures.createTexture`、`_WindowsPrefsApi.waitForSingleObject`、
//! `SystemNotificationBridge.supportsBackground`、`_WindowChromeObserver`
//! 的四个窗口状态回调与 `AppTheme.accentForeground`。
//! 关键约束：Basic 认证做 percent-decode 容错、文本探测仅接受 http/https
//! 并限制 maxBytes、多线路下载按序回退且最小字节门禁、窗口全屏/最大化
//! 状态互斥、暗色主题强调前景不混色。

use base64::Engine;
use serde_json::{json, Value};

pub const DEFAULT_PROBE_TIMEOUT_MS: i64 = 15_000;
pub const DEFAULT_PROBE_MAX_BYTES: i64 = 32 * 1024;
pub const WAIT_OBJECT_0: i64 = 0;
pub const WAIT_TIMEOUT: i64 = 258;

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

/// 对齐 `_AppTitleBarObserver.didRemove`：仅当该路由确实在栈中时才同步标题栏。
pub fn did_remove(routes: &[String], route: &str) -> (Vec<String>, bool) {
    if let Some(pos) = routes.iter().position(|r| r == route) {
        let mut next = routes.to_vec();
        next.remove(pos);
        (next, true)
    } else {
        (routes.to_vec(), false)
    }
}

/// 对齐 `AppLog.exportLatestLog`：仅 Android 原生通道支持；桌面端返回 null。
pub fn export_latest_log(
    platform: &str,
    flushed: bool,
    latest_path: Option<&str>,
    stamp: &str,
) -> Value {
    if platform != "android" {
        return Value::Null;
    }
    if !flushed {
        return Value::Null;
    }
    match latest_path {
        None => json!(""),
        Some(path) => json!({"path": path, "name": format!("misatv-{stamp}.log")}),
    }
}

/// 对齐 `AppLog.shareLatestLog`：仅 Android 原生通道支持；没有日志则 false。
pub fn share_latest_log(
    platform: &str,
    flushed: bool,
    latest_path: Option<&str>,
    stamp: &str,
) -> Value {
    if platform != "android" {
        return Value::Null;
    }
    if !flushed {
        return json!(false);
    }
    match latest_path {
        None => json!(false),
        Some(path) => json!({"shared": true, "path": path, "name": format!("misatv-{stamp}.log")}),
    }
}

fn decode_component(value: &str) -> String {
    let mut out = Vec::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut k = 0;
    while k < bytes.len() {
        if bytes[k] == b'%' && k + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex(bytes[k + 1]), hex(bytes[k + 2])) {
                out.push((hi << 4) | lo);
                k += 3;
                continue;
            }
        }
        if bytes[k] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[k]);
        }
        k += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// 对齐 `AppHttp.authHeadersOf`：URI userInfo 中取 Basic 凭据，解码失败原样使用。
pub fn auth_headers_of(uri: &str) -> Value {
    let Some(rest) = uri.split_once("://").map(|(_, r)| r) else {
        return json!({});
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let Some((info, _host)) = authority.rsplit_once('@') else {
        return json!({});
    };
    if info.is_empty() || !info.contains(':') {
        return json!({});
    }
    let (user, pass) = info.split_once(':').unwrap_or(("", ""));
    let decoded = format!("{}:{}", decode_component(user), decode_component(pass));
    let token = base64::engine::general_purpose::STANDARD.encode(decoded.as_bytes());
    json!({"authorization": format!("Basic {token}")})
}

/// 对齐 `AppHttp.probeText`：协议、文本 MIME、大小上限与二进制媒体跳过门禁。
pub fn probe_text(
    url: &str,
    content_type: &str,
    bytes: &[u8],
    max_bytes: i64,
    skip_binary_media: bool,
) -> Value {
    let trimmed = url.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Value::Null;
    }
    if bytes.is_empty() || bytes.len() as i64 > max_bytes.max(0) {
        return Value::Null;
    }
    let ct = content_type.to_ascii_lowercase();
    if skip_binary_media
        && (ct.starts_with("video/")
            || ct.starts_with("audio/")
            || ct == "application/octet-stream")
    {
        return Value::Null;
    }
    if bytes.iter().any(|c| *c == 0) {
        return Value::Null;
    }
    let text = String::from_utf8_lossy(bytes).into_owned();
    json!({"url": trimmed, "contentType": content_type, "text": text})
}

/// 对齐 `ProxyHttpOverrides.createHttpClient`：按 URI 匹配代理规则。
pub fn create_http_client(proxy_for_uri: Option<&str>) -> Value {
    json!({"findProxy": proxy_for_uri.unwrap_or("DIRECT")})
}

/// 对齐 `RuntimeFetch.fileFromAny`：多线路按序尝试，失败记录并回退，全部失败抛最后错误。
pub fn file_from_any(urls: &[String], min_bytes: i64, results: &[Value]) -> Value {
    if urls.is_empty() {
        return json!({"error": "no candidate urls"});
    }
    let mut last_error = String::new();
    let mut attempts = Vec::new();
    for k in 0..urls.len() {
        let url = &urls[k];
        let result = results.get(k).cloned().unwrap_or(Value::Null);
        let ok = result.get("error").is_none()
            && result.get("bytes").and_then(Value::as_i64).unwrap_or(0) >= min_bytes;
        if ok {
            attempts.push(json!({"url": url, "ok": true}));
            return json!({"ok": true, "url": url, "bytes": result["bytes"], "attempts": attempts});
        }
        last_error = result
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("insufficient bytes")
            .to_string();
        attempts.push(json!({"url": url, "ok": false, "error": last_error}));
    }
    json!({"ok": false, "error": last_error, "attempts": attempts})
}

/// 对齐 `_WindowsTextures.createTexture`：按窗口物理尺寸约束并生成纹理句柄。
pub fn create_texture(
    player_handle: i64,
    width: i64,
    height: i64,
    tunnel: bool,
    window_width: i64,
    window_height: i64,
    reuse: bool,
    max_width: i64,
    max_height: i64,
) -> i64 {
    if player_handle <= 0 || width <= 0 || height <= 0 {
        return -1;
    }
    let bound_w = if window_width > 0 {
        window_width.min(max_width)
    } else {
        max_width
    };
    let bound_h = if window_height > 0 {
        window_height.min(max_height)
    } else {
        max_height
    };
    let scale = (bound_w as f64 / width as f64)
        .min(bound_h as f64 / height as f64)
        .min(1.0);
    let w = ((width as f64 * scale).round() as i64).max(1);
    let h = ((height as f64 * scale).round() as i64).max(1);
    let _ = (tunnel, reuse);
    player_handle ^ (w << 16) ^ h
}

/// 对齐 `_WindowsPrefsApi.waitForSingleObject`：带超时的互斥锁等待。
pub fn wait_for_single_object(signaled: bool, timeout_ms: i64) -> i64 {
    let _ = timeout_ms;
    if signaled {
        WAIT_OBJECT_0
    } else {
        WAIT_TIMEOUT
    }
}

/// 对齐 `SystemNotificationBridge.supportsBackground`：通道不可用时保守返回 false。
pub fn supports_background(supported: bool, channel_result: Option<bool>) -> bool {
    if !supported {
        return false;
    }
    channel_result.unwrap_or(false)
}

/// 对齐 `_WindowChromeObserver` 四个窗口状态回调：全屏优先于最大化状态显示。
pub fn on_window_enter_full_screen(state: &mut Value) {
    state["fullScreen"] = json!(true);
    if state["fullScreen"].as_bool().unwrap_or(false) {
        state["maximized"] = json!(false);
    }
}
pub fn on_window_leave_full_screen(state: &mut Value) {
    state["fullScreen"] = json!(false);
}
pub fn on_window_maximize(state: &mut Value) {
    if !state["fullScreen"].as_bool().unwrap_or(false) {
        state["maximized"] = json!(true);
    }
}
pub fn on_window_unmaximize(state: &mut Value) {
    state["maximized"] = json!(false);
}

/// 对齐 `AppTheme.accentForeground`：暗色用 primary 原色，亮色与 #11170F 混合 45%。
pub fn accent_foreground(dark: bool, primary: &str) -> String {
    if dark {
        return primary.to_string();
    }
    let rgb = parse_hex_rgb(primary).unwrap_or((17, 23, 15));
    let mixed = (
        (rgb.0 as f64 * 0.55 + 17.0 * 0.45).round() as u8,
        (rgb.1 as f64 * 0.55 + 23.0 * 0.45).round() as u8,
        (rgb.2 as f64 * 0.55 + 15.0 * 0.45).round() as u8,
    );
    format!("#{:02X}{:02X}{:02X}", mixed.0, mixed.1, mixed.2)
}

fn parse_hex_rgb(color: &str) -> Option<(u8, u8, u8)> {
    let hex = color.trim().strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    Some((
        u8::from_str_radix(&hex[0..2], 16).ok()?,
        u8::from_str_radix(&hex[2..4], 16).ok()?,
        u8::from_str_radix(&hex[4..6], 16).ok()?,
    ))
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "didRemove" => {
            let routes: Vec<String> = q["routes"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|x| x.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let (next, sync) = did_remove(&routes, s(q, "route"));
            json!({"routes": next, "sync": sync})
        }
        "exportLatestLog" => export_latest_log(
            s(q, "platform"),
            b(q, "flushed"),
            q.get("latestPath").and_then(Value::as_str),
            s(q, "stamp"),
        ),
        "shareLatestLog" => share_latest_log(
            s(q, "platform"),
            b(q, "flushed"),
            q.get("latestPath").and_then(Value::as_str),
            s(q, "stamp"),
        ),
        "authHeadersOf" => auth_headers_of(s(q, "uri")),
        "probeText" => {
            let bytes: Vec<u8> = q["bytes"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_u64().map(|u| u as u8))
                        .collect()
                })
                .unwrap_or_default();
            probe_text(
                s(q, "url"),
                s(q, "contentType"),
                &bytes,
                if q.get("maxBytes").is_some() {
                    i(q, "maxBytes")
                } else {
                    DEFAULT_PROBE_MAX_BYTES
                },
                b(q, "skipBinaryMedia"),
            )
        }
        "createHttpClient" => create_http_client(q.get("proxyForUri").and_then(Value::as_str)),
        "fileFromAny" => {
            let urls: Vec<String> = q["urls"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|x| x.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let results = q["results"].as_array().cloned().unwrap_or_default();
            file_from_any(&urls, i(q, "minBytes"), &results)
        }
        "createTexture" => json!(create_texture(
            i(q, "playerHandle"),
            i(q, "width"),
            i(q, "height"),
            b(q, "tunnel"),
            i(q, "windowWidth"),
            i(q, "windowHeight"),
            b(q, "reuse"),
            if q.get("maxWidth").is_some() {
                i(q, "maxWidth")
            } else {
                3840
            },
            if q.get("maxHeight").is_some() {
                i(q, "maxHeight")
            } else {
                2160
            },
        )),
        "waitForSingleObject" => json!(wait_for_single_object(b(q, "signaled"), i(q, "timeoutMs"))),
        "supportsBackground" => {
            json!(supports_background(
                b(q, "supported"),
                q.get("channelResult").and_then(Value::as_bool)
            ))
        }
        "onWindowEnterFullScreen" => {
            let mut st = q.get("state").cloned().unwrap_or(json!({}));
            on_window_enter_full_screen(&mut st);
            st
        }
        "onWindowLeaveFullScreen" => {
            let mut st = q.get("state").cloned().unwrap_or(json!({}));
            on_window_leave_full_screen(&mut st);
            st
        }
        "onWindowMaximize" => {
            let mut st = q.get("state").cloned().unwrap_or(json!({}));
            on_window_maximize(&mut st);
            st
        }
        "onWindowUnmaximize" => {
            let mut st = q.get("state").cloned().unwrap_or(json!({}));
            on_window_unmaximize(&mut st);
            st
        }
        "accentForeground" => json!(accent_foreground(b(q, "dark"), s(q, "primary"))),
        _ => json!({"error": "unknown upstream_core_platform_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_headers_of_decodes_percent_credentials() {
        let v = auth_headers_of("http://user%40a:p%3Ass@example.com/live.m3u8");
        let auth = v["authorization"].as_str().unwrap();
        assert!(auth.starts_with("Basic "));
        let decoded = String::from_utf8(
            base64::engine::general_purpose::STANDARD
                .decode(&auth[6..])
                .unwrap(),
        )
        .unwrap();
        assert_eq!(decoded, "user@a:p:ss");
        assert_eq!(auth_headers_of("https://example.com/"), json!({}));
    }

    #[test]
    fn probe_text_enforces_protocol_size_and_binary() {
        assert!(probe_text("ftp://x", "text/plain", b"ok", 100, false).is_null());
        assert!(probe_text("https://x", "text/plain", &[0, 1, 2], 100, false).is_null());
        assert!(probe_text("https://x", "video/mp4", b"ok", 100, true).is_null());
        assert!(probe_text("https://x", "text/plain", b"ok", 1, false).is_null());
        assert_eq!(
            probe_text("https://x", "text/plain", b"ok", 100, false)["text"],
            "ok"
        );
    }

    #[test]
    fn file_from_any_falls_back_to_second_line() {
        let urls = vec!["https://a/1".to_string(), "https://b/1".to_string()];
        let results = vec![json!({"error": "timeout"}), json!({"bytes": 2048})];
        let out = file_from_any(&urls, 1024, &results);
        assert_eq!(out["ok"], true);
        assert_eq!(out["url"], "https://b/1");
        assert_eq!(out["attempts"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn window_state_callbacks_are_exclusive() {
        let mut st = json!({});
        on_window_maximize(&mut st);
        assert_eq!(st["maximized"], true);
        on_window_enter_full_screen(&mut st);
        assert_eq!(st["fullScreen"], true);
        assert_eq!(st["maximized"], false);
        on_window_maximize(&mut st);
        assert_eq!(st["maximized"], false);
        on_window_leave_full_screen(&mut st);
        on_window_maximize(&mut st);
        assert_eq!(st["maximized"], true);
        on_window_unmaximize(&mut st);
        assert_eq!(st["maximized"], false);
    }

    #[test]
    fn accent_foreground_follows_brightness() {
        assert_eq!(accent_foreground(true, "#336699"), "#336699");
        assert_eq!(accent_foreground(false, "#000000"), "#080A07");
    }

    #[test]
    fn did_remove_only_syncs_known_route() {
        let routes = vec!["/home".to_string(), "/detail".to_string()];
        let (next, sync) = did_remove(&routes, "/detail");
        assert!(sync);
        assert_eq!(next, vec!["/home"]);
        assert!(!did_remove(&routes, "/other").1);
    }
}
