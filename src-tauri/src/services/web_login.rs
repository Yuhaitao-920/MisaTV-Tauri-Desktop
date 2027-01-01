//! 内嵌 WebView 网盘扫码登录（对齐上游 `drive_web_login_dialog.dart`）。
//!
//! 上游用内嵌 WebView 打开各家官方登录页，用户扫码/登录后从 CookieManager 读取
//! 会话 Cookie（含 HttpOnly）保存到本机。桌面端 Tauri 2 在 Windows 上通过
//! `PlatformWebview::controller()` 拿到 WebView2 原生 controller，再用
//! `ICoreWebView2_2::CookieManager().GetCookies()` 读全部 Cookie——这是唯一能拿到
//! HttpOnly 登录态（BDUSS / SESSDATA / __puus）的可靠路径，JS document.cookie 读不到。
//!
//! 流程：①open_login_window 打开官方登录页（用户扫码/登录）；②read_cookies 读取
//! 该窗口 WebView2 里指定域名的全部 Cookie，拼成 `name=value; ...` 返回前端落盘。

use serde::Serialize;
use tauri::AppHandle;
// 多 WebView 子窗口（登录页承载）是桌面专属能力；Android 上这些入口
// 返回明确错误 / no-op，Cookie 读取走下方 not(windows) fallback。
#[cfg(desktop)]
use tauri::{Manager, WebviewBuilder, WebviewUrl};

/// 一家网盘的网页登录配置（对齐上游 _WebLoginConfig 的核心字段）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebLoginConfig {
    pub provider: String,
    pub name: String,
    pub login_url: String,
    /// 读取 Cookie 时用来过滤的域名后缀（含主域与接口域）。
    pub cookie_domains: Vec<String>,
    /// 判定已登录所必需的 Cookie 名（上游 authCookies）。
    pub auth_cookies: Vec<String>,
    /// 会话齐全所需的 Cookie 名（上游 readyCookies，如百度 STOKEN 晚于 BDUSS 下发）。
    pub ready_cookies: Vec<String>,
    /// 提示文案。
    pub hint: String,
}

/// 上游 7 家网页登录 + 阿里云盘。与前端 DRIVE_LOGINS 对齐。
pub fn web_login_config(provider: &str) -> Option<WebLoginConfig> {
    let (name, url, domains, auth, ready, hint) = match provider {
        "quark" => (
            "夸克网盘", "https://pan.quark.cn/login",
            vec!["quark.cn"],
            vec!["__puus", "__pus"], vec![],
            "用夸克 App 扫码登录，登录成功后自动保存会话",
        ),
        "uc" => (
            "UC 网盘", "https://drive.uc.cn/",
            vec!["uc.cn"],
            vec!["__puus", "PUVID"], vec![],
            "用 UC 浏览器扫码登录（页面顶部可切微信/UC 扫码）",
        ),
        "baidu" => (
            "百度网盘", "https://passport.baidu.com/v2/?login&tpl=netdisk&u=https%3A%2F%2Fpan.baidu.com%2Fdisk%2Fhome",
            vec!["baidu.com"],
            vec!["BDUSS"], vec!["STOKEN"],
            "使用百度 APP 扫码登录；页面会跳转到网盘并自动保存会话",
        ),
        "115" => (
            "115 网盘", "https://115.com/",
            vec!["115.com"],
            vec!["UID", "CID"], vec!["UID", "CID", "SEID"],
            "扫码或在网页登录后自动保存会话",
        ),
        "bili" => (
            "哔哩哔哩", "https://passport.bilibili.com/login",
            vec!["bilibili.com"],
            vec!["SESSDATA"], vec!["SESSDATA", "DedeUserID"],
            "用哔哩哔哩 App 扫码登录，登录成功后自动保存会话",
        ),
        "thunder" => (
            "迅雷云盘", "https://pan.xunlei.com/",
            vec!["xunlei.com"],
            vec!["sessionid", "userid"], vec![],
            "扫码登录，登录成功后自动保存会话",
        ),
        "guangya" => (
            "光鸭云盘", "https://www.guangyapan.com/home/",
            vec!["guangyapan.com"],
            vec!["token", "access_token"], vec![],
            "扫码登录，登录成功后自动保存会话",
        ),
        "aliyun" | "ali" => (
            "阿里云盘", "https://www.aliyundrive.com/",
            vec!["aliyundrive.com", "alipan.com"],
            vec!["refresh_token"], vec![],
            "用阿里云盘 App 扫码登录，登录成功后自动保存会话",
        ),
        _ => return None,
    };
    Some(WebLoginConfig {
        provider: provider.to_string(),
        name: name.into(),
        login_url: url.into(),
        cookie_domains: domains.into_iter().map(|s| s.into()).collect(),
        auth_cookies: auth.into_iter().map(|s| s.into()).collect(),
        ready_cookies: ready.into_iter().map(|s| s.into()).collect(),
        hint: hint.into(),
    })
}

/// 主窗口内的原生子 WebView label（对齐上游 InAppWebView：真正内嵌在登录弹窗里）。
pub const LOGIN_WEBVIEW_LABEL: &str = "netdisk-login-webview";
/// 旧版独立登录窗口 label（仅用于关闭历史残留窗口）。
pub const LOGIN_WINDOW_LABEL: &str = "netdisk-login";

/// 标准 Edge UA：避免 WebView2 默认 UA 被百度等登录页降级成空白/极简版。
const LOGIN_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0";

/// 在主窗口内的登录弹窗占位区创建/更新原生子 WebView，加载官方登录页。
/// (x, y, width, height) 为相对主窗口内容区的逻辑像素（CSS px）。
#[cfg(desktop)]
pub fn open_embedded(
    app: &AppHandle,
    provider: &str,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<WebLoginConfig, String> {
    let cfg = web_login_config(provider)
        .ok_or_else(|| format!("{provider} 不支持内嵌网页登录"))?;
    let login_url = cfg.login_url.parse::<url::Url>().map_err(|e: url::ParseError| e.to_string())?;
    // 先清掉历史独立窗口，避免 Cookie 分散在两个 WebView2 实例里。
    close_login_window(app);
    let win = app.get_window("main").ok_or_else(|| "主窗口未就绪".to_string())?;
    let pos = tauri::LogicalPosition::new(x.max(0.0), y.max(0.0));
    let size = tauri::LogicalSize::new(width.max(100.0), height.max(100.0));
    if let Some(wv) = app.get_webview(LOGIN_WEBVIEW_LABEL) {
        wv.set_position(pos).map_err(|e| e.to_string())?;
        wv.set_size(size).map_err(|e| e.to_string())?;
        wv.navigate(login_url).map_err(|e| e.to_string())?;
        return Ok(cfg);
    }
    log::info!(
        "[内嵌登录] 创建子 WebView: {} @ ({x:.0},{y:.0}) {width:.0}x{height:.0}",
        cfg.login_url
    );
    let builder = WebviewBuilder::new(LOGIN_WEBVIEW_LABEL, WebviewUrl::External(login_url))
        .user_agent(LOGIN_USER_AGENT)
        .on_page_load(|_, payload| {
            log::info!(
                "[内嵌登录] {:?}: {}",
                payload.event(),
                payload.url().as_str()
            );
        });
    win.add_child(builder, pos, size).map_err(|e| e.to_string())?;
    Ok(cfg)
}

/// Android：无多 WebView 子窗口，无法内嵌官方登录页（改用手动粘贴 Cookie）。
#[cfg(not(desktop))]
pub fn open_embedded(
    _app: &AppHandle,
    provider: &str,
    _x: f64,
    _y: f64,
    _width: f64,
    _height: f64,
) -> Result<WebLoginConfig, String> {
    Err(format!("{provider} 的内嵌网页登录仅支持桌面端，请在网盘设置中手动粘贴 Cookie"))
}

/// 同步内嵌登录 WebView 的位置与尺寸（弹窗布局变化 / 窗口缩放时调用）。
#[cfg(desktop)]
pub fn sync_bounds(app: &AppHandle, x: f64, y: f64, width: f64, height: f64) -> Result<(), String> {
    if let Some(wv) = app.get_webview(LOGIN_WEBVIEW_LABEL) {
        wv.set_position(tauri::LogicalPosition::new(x.max(0.0), y.max(0.0)))
            .map_err(|e| e.to_string())?;
        wv.set_size(tauri::LogicalSize::new(width.max(100.0), height.max(100.0)))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Android：无子 WebView，no-op。
#[cfg(not(desktop))]
pub fn sync_bounds(_app: &AppHandle, _x: f64, _y: f64, _width: f64, _height: f64) -> Result<(), String> {
    Ok(())
}

/// 刷新内嵌登录页（重新导航到官方登录 URL）。
#[cfg(desktop)]
pub fn reload_embedded(app: &AppHandle, provider: &str) -> Result<(), String> {
    let cfg = web_login_config(provider)
        .ok_or_else(|| format!("{provider} 不支持内嵌网页登录"))?;
    let login_url = cfg.login_url.parse::<url::Url>().map_err(|e: url::ParseError| e.to_string())?;
    if let Some(wv) = app.get_webview(LOGIN_WEBVIEW_LABEL) {
        wv.navigate(login_url).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Android：无子 WebView，no-op。
#[cfg(not(desktop))]
pub fn reload_embedded(_app: &AppHandle, _provider: &str) -> Result<(), String> {
    Ok(())
}

/// 关闭内嵌登录 WebView 与历史独立窗口（只关登录页，不影响主窗）。
#[cfg(desktop)]
pub fn close_login_window(app: &AppHandle) {
    if let Some(wv) = app.get_webview(LOGIN_WEBVIEW_LABEL) {
        let _ = wv.close();
    }
    if let Some(win) = app.get_webview_window(LOGIN_WINDOW_LABEL) {
        let _ = win.close();
    }
}

/// Android：无子 WebView，no-op。
#[cfg(not(desktop))]
pub fn close_login_window(_app: &AppHandle) {}

/// 读取登录窗口里指定域名的全部 Cookie（含 HttpOnly），拼成请求头 Cookie 串。
#[cfg(windows)]
pub fn read_cookies(app: &AppHandle, provider: &str) -> Result<String, String> {
    let cfg = web_login_config(provider)
        .ok_or_else(|| format!("{provider} 不支持内嵌网页登录"))?;
    let all = if app.get_webview(LOGIN_WEBVIEW_LABEL).is_some() {
        read_cookies_for_label(app, LOGIN_WEBVIEW_LABEL)?
    } else if app.get_webview_window(LOGIN_WINDOW_LABEL).is_some() {
        read_cookies_for_label(app, LOGIN_WINDOW_LABEL)?
    } else {
        return Err("登录页未打开，请重试".to_string());
    };
    let pairs = filter_cookie_pairs(&all, &cfg.cookie_domains);
    if pairs.is_empty() {
        return Err("没有读到该网盘的 Cookie，请确认已在登录页完成扫码/登录".to_string());
    }
    Ok(pairs.join("; "))
}

/// 从指定 label 的 WebView2 读取全部 Cookie 三元组 (name, value, domain)（含 HttpOnly）。
#[cfg(windows)]
pub fn read_cookies_for_label(
    app: &AppHandle,
    label: &str,
) -> Result<Vec<(String, String, String)>, String> {
    use webview2_com::{
        Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Cookie, ICoreWebView2_2,
        },
        GetCookiesCompletedHandler, take_pwstr, wait_with_pump,
    };
    use windows::core::{Interface, PWSTR};
    use std::sync::mpsc;

    // 用 Channel 把 with_webview 回调里的异步 COM 读取结果同步出来。
    // 宏同时适配主窗口内嵌子 WebView（Webview）与历史独立窗口（WebviewWindow）。
    macro_rules! cookies_from {
        ($target:expr) => {{
        let (tx, rx) = mpsc::channel::<Result<Vec<(String, String, String)>, String>>();
        let tx_result = $target.with_webview(move |platform| {
        let controller = platform.controller();
        let result = (|| -> Result<Vec<(String, String, String)>, String> {
            unsafe {
                let webview = controller.CoreWebView2()
                    .map_err(|e| format!("取 WebView2 失败: {e}"))?;
                let webview2 = webview.cast::<ICoreWebView2_2>()
                    .map_err(|e| format!("取 ICoreWebView2_2 失败: {e}"))?;
                let manager = webview2.CookieManager()
                    .map_err(|e| format!("取 CookieManager 失败: {e}"))?;

                let (inner_tx, inner_rx) = mpsc::channel::<Result<Vec<(String, String, String)>, String>>();
                manager.GetCookies(
                    windows::core::PCWSTR::null(),
                    &GetCookiesCompletedHandler::create(Box::new(
                        move |error_code, cookie_list| {
                            let out = (|| -> Result<Vec<(String, String, String)>, String> {
                                error_code
                                    .map_err(|e| format!("读取 Cookie 失败: {e}"))?;
                                let mut items = Vec::new();
                                if let Some(list) = cookie_list {
                                    let mut count: u32 = 0;
                                    list.Count(&mut count)
                                        .map_err(|e| e.to_string())?;
                                    for i in 0..count {
                                        let cookie: ICoreWebView2Cookie = list.GetValueAtIndex(i)
                                            .map_err(|e| e.to_string())?;
                                        let mut name = PWSTR::null();
                                        let mut value = PWSTR::null();
                                        let mut domain = PWSTR::null();
                                        cookie.Name(&mut name)
                                            .and_then(|_| cookie.Value(&mut value))
                                            .and_then(|_| cookie.Domain(&mut domain))
                                            .map_err(|e| e.to_string())?;
                                        items.push((
                                            take_pwstr(name),
                                            take_pwstr(value),
                                            take_pwstr(domain),
                                        ));
                                    }
                                }
                                Ok(items)
                            })();
                            inner_tx.send(out).map_err(|_| windows::core::Error::from(
                                windows::Win32::Foundation::E_UNEXPECTED,
                            ))
                        },
                    )),
                ).map_err(|e| format!("发起 GetCookies 失败: {e}"))?;
                wait_with_pump(inner_rx).map_err(|e| e.to_string())?
            }
        })();
        let _ = tx.send(result);
        });
        if tx_result.is_err() {
            return Err("无法访问登录页的 WebView2".to_string());
        }
        rx.recv().map_err(|e| e.to_string())?
        }};
    }

    if let Some(wv) = app.get_webview(LOGIN_WEBVIEW_LABEL) {
        cookies_from!(wv)
    } else if let Some(win) = app.get_webview_window(LOGIN_WINDOW_LABEL) {
        cookies_from!(win)
    } else {
        Err("登录页未打开，请重试".to_string())
    }
}

#[cfg(not(windows))]
pub fn read_cookies_for_label(
    _app: &AppHandle,
    _label: &str,
) -> Result<Vec<(String, String, String)>, String> {
    Err("仅 Windows 支持读取 WebView2 Cookie".to_string())
}

/// 按域名后缀过滤 Cookie 三元组 (name, value, domain)，拼成 `name=value` 列表。
/// 域名去掉前导点、大小写不敏感；主域与子域都保留（如 pan.baidu.com 命中 baidu.com）。
pub fn filter_cookie_pairs(all: &[(String, String, String)], domains: &[String]) -> Vec<String> {
    let wanted: Vec<String> = domains.iter()
        .map(|d| d.trim_start_matches('.').to_lowercase()).collect();
    let mut out = Vec::new();
    for (name, value, domain) in all {
        let d = domain.trim_start_matches('.').to_lowercase();
        if name.is_empty() || value.is_empty() { continue; }
        if !wanted.iter().any(|w| d == *w || d.ends_with(&format!(".{w}"))) { continue; }
        out.push(format!("{name}={value}"));
    }
    out
}

#[cfg(test)]
mod tests_web_login {
    use super::*;

    #[test]
    fn config_covers_upstream_seven() {
        for p in ["quark", "uc", "baidu", "115", "bili", "thunder", "guangya"] {
            let c = web_login_config(p).unwrap_or_else(|| panic!("{p} 缺失配置"));
            assert!(c.login_url.starts_with("https://"), "{p} 登录页非 https");
            assert!(!c.cookie_domains.is_empty(), "{p} 无 cookie 域名");
            assert!(!c.auth_cookies.is_empty(), "{p} 无登录态字段");
        }
        assert!(web_login_config("unknown").is_none());
    }

    #[test]
    fn filter_by_domain() {
        let all = vec![
            ("BDUSS".into(), "abc".into(), ".baidu.com".into()),
            ("STOKEN".into(), "xyz".into(), "pan.baidu.com".into()),
            ("other".into(), "1".into(), "example.com".into()),
            ("empty".into(), "".into(), "baidu.com".into()),
        ];
        let domains = vec!["baidu.com".into()];
        let got = filter_cookie_pairs(&all, &domains);
        assert_eq!(got, vec!["BDUSS=abc", "STOKEN=xyz"]);
    }

    #[test]
    fn filter_multi_domains() {
        let all = vec![
            ("refresh_token".into(), "t".into(), ".aliyundrive.com".into()),
            ("t".into(), "2".into(), "alipan.com".into()),
        ];
        let got = filter_cookie_pairs(&all, &vec!["aliyundrive.com".into(), "alipan.com".into()]);
        assert_eq!(got.len(), 2);
    }
}

/// 非 Windows 平台：无 WebView2 CookieManager，退回错误提示。
#[cfg(not(windows))]
pub fn read_cookies(_app: &AppHandle, provider: &str) -> Result<String, String> {
    Err(format!("{provider} 的内嵌扫码读 Cookie 仅支持 Windows"))
}
