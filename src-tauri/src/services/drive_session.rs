//! 网盘登录态探测与 Cookie 刷新
//! （对齐上游 `lib/services/drive/{quark,uc,baidu,bili,pan115}_session_io.dart`）。
//!
//! 只看「有没有 Cookie」会把访客态当成登录成功：夸克/UC 登录页一打开就下发
//! `__pus` / `PUVID`，百度只有 BDUSS 缺 STOKEN 会在 `playerContent` 报 errno -6，
//! B 站过期 SESSDATA 仍存在但 `/nav` 回 -101。这里用各家的权威接口判定
//! `valid`：true=确认登录、false=明确访客、None=网络/风控异常（保持原状）。
//!
//! 同时吸收响应里的 `Set-Cookie`（夸克/UC 常在校验后下发新 `__puus`），
//! 并清掉历史合并出错留下的 `$` 坏键，避免同名替换永远命不中。

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const BROWSER_UA: &str = concat!(
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 ",
    "(KHTML, like Gecko) Chrome/126.0.6478.61 Safari/537.36"
);
pub const QUARK_UA: &str = concat!(
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 ",
    "(KHTML, like Gecko) quark-cloud-drive/2.5.20 Chrome/100.0.4896.160 ",
    "Electron/18.3.5.4-b478491100 Safari/537.36 Channel/pckk_other_ch"
);
pub const BAIDU_SHARE_UA: &str =
    "netdisk;12.24.6;WinBox;android-android;12;JSbridge4.4.0;jointBridge;1.1.0";

const QUARK_MEMBER_URL: &str = "https://drive-pc.quark.cn/1/clouddrive/member?pr=ucpro&fr=pc&uc_param_str=&fetch_subscribe=true&_ch=home&fetch_identity=true";
const UC_MEMBER_URL: &str = "https://pc-api.uc.cn/1/clouddrive/member?entry=ft&fr=pc&pr=UCBrowser&fetch_subscribe=true&_ch=home";
const UC_INFO_URL: &str = "https://fast.uc.cn/api/info?fr=pc&pr=UCBrowser";
const BAIDU_TOKEN_URL: &str = "https://pan.baidu.com/api/gettemplatevariable?fields=%5B%22bdstoken%22%2C%22uk%22%5D&channel=chunlei&web=1&app_id=250528&clienttype=0";
const BAIDU_PAN_UINFO_URL: &str = "https://pan.baidu.com/rest/2.0/xpan/nas?method=uinfo";
const BAIDU_USER_INFO_URL: &str = "https://mbd.baidu.com/userx/v1/info/get?appname=baiduboxapp&fields=%5B%22bg_image%22,%22member%22,%22uid%22,%22avatar%22,%22avatar_member%22%5D&lang=zh-cn";
const BILI_NAV_URL: &str = "https://api.bilibili.com/x/web-interface/nav";
const PAN115_NAV_URL: &str = "https://my.115.com/?ct=ajax&ac=nav";
const PAN115_USER_INFO_URL: &str = "https://webapi.115.com/user/info";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DriveSessionResult {
    pub cookie: String,
    pub changed: bool,
    /// None = 网络异常/无法判断，调用方必须保持原状，不能误判成登出。
    pub valid: Option<bool>,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub message: String,
}

impl Default for DriveSessionResult {
    fn default() -> Self {
        Self {
            cookie: String::new(),
            changed: false,
            valid: None,
            user_id: String::new(),
            message: String::new(),
        }
    }
}

impl DriveSessionResult {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn unknown(original: &str) -> Self {
        Self {
            cookie: original.to_string(),
            ..Self::default()
        }
    }
}

/// 清掉历史版本合并出错留下的坏键（键名带 `$`，如 `$1__puus`）。
pub fn sanitize_cookie(cookie: &str) -> String {
    cookie
        .split(';')
        .map(|s| s.trim())
        .filter(|seg| {
            let Some(eq) = seg.find('=') else { return false };
            eq > 0 && !seg[..eq].contains('$')
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// 把上游 `Set-Cookie` 合并进账号 Cookie（同名覆盖、新键追加），大小写不敏感。
pub fn merge_set_cookies(base: &str, set_cookies: &[String]) -> String {
    let mut out = sanitize_cookie(base);
    for line in set_cookies {
        let pair = line.split(';').next().unwrap_or("").trim();
        let Some(eq) = pair.find('=') else { continue };
        if eq == 0 {
            continue;
        }
        let key = pair[..eq].trim();
        if key.is_empty() || key.contains('$') {
            continue;
        }
        let value = pair[eq + 1..].trim();
        let lower_key = key.to_ascii_lowercase();
        let mut replaced = false;
        let mut next = String::with_capacity(out.len() + key.len() + value.len() + 2);
        let mut cursor = 0usize;
        while cursor < out.len() {
            let rest = &out[cursor..];
            let seg_end = rest.find(';').map(|i| cursor + i).unwrap_or(out.len());
            let seg = &out[cursor..seg_end];
            let trimmed = seg.trim_start();
            let lead = seg_end - cursor - trimmed.len();
            let eq_pos = trimmed.find('=');
            let is_match = match eq_pos {
                Some(p) if p > 0 => trimmed[..p].eq_ignore_ascii_case(&lower_key),
                _ => false,
            };
            if is_match {
                next.push_str(&out[..cursor + lead]);
                next.push_str(key);
                next.push('=');
                next.push_str(value);
                let tail = if seg_end < out.len() { &out[seg_end..] } else { "" };
                next.push_str(tail);
                out = next;
                replaced = true;
                break;
            }
            cursor = seg_end + 1;
        }
        if !replaced {
            if out.is_empty() {
                out = format!("{key}={value}");
            } else {
                out.push_str("; ");
                out.push_str(key);
                out.push('=');
                out.push_str(value);
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionProvider {
    Quark,
    Uc,
    Baidu,
    Bili,
    Pan115,
}

impl SessionProvider {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "quark" | "夸克" => Some(Self::Quark),
            "uc" | "uc网盘" => Some(Self::Uc),
            "baidu" | "百度" | "baidunetdisk" => Some(Self::Baidu),
            "bili" | "bilibili" | "b站" => Some(Self::Bili),
            "115" | "pan115" => Some(Self::Pan115),
            _ => None,
        }
    }
}

fn num(value: Option<&Value>) -> Option<i64> {
    match value {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_u64().map(|u| u.min(i64::MAX as u64) as i64)),
        Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// 纯判定：按各家权威状态码/业务码归因 valid（对齐五个 refresh_*_session）。
pub fn classify_session(
    provider: SessionProvider,
    status: u16,
    body: &str,
) -> (Option<bool>, String) {
    let json: Option<Value> = serde_json::from_str::<Value>(body).ok().filter(|v| v.is_object());
    let obj = json.as_ref().and_then(|v| v.as_object());
    let get = |key: &str| obj.and_then(|m| m.get(key));
    match provider {
        SessionProvider::Quark => {
            let code = num(get("code"));
            if status == 200 && code == Some(0) {
                (Some(true), String::new())
            } else if status == 401 || code == Some(31001) {
                (Some(false), "夸克账号未登录或已过期".into())
            } else {
                (None, "夸克登录态暂无法判断".into())
            }
        }
        SessionProvider::Uc => {
            let code = num(get("code"));
            if status == 200 && code == Some(0) {
                (Some(true), String::new())
            } else if status == 401 || code == Some(31001) {
                (Some(false), "UC 账号未登录或已过期".into())
            } else {
                (None, "UC 登录态暂无法判断".into())
            }
        }
        SessionProvider::Baidu => {
            let errno = num(get("errno"));
            let valid = status == 200 && errno == Some(0);
            let uk = get("result")
                .and_then(|r| r.get("uk"))
                .map(|v| match v {
                    Value::String(s) => s.trim().to_string(),
                    Value::Number(n) => n.to_string(),
                    _ => String::new(),
                })
                .unwrap_or_default();
            let uk = if is_digits(&uk) { uk } else { String::new() };
            if valid {
                (Some(true), uk)
            } else if errno == Some(-6) {
                (Some(false), "百度登录态已失效（errno -6）".into())
            } else {
                (None, "百度登录态暂无法判断".into())
            }
        }
        SessionProvider::Bili => {
            let code = num(get("code"));
            let is_login = get("data").and_then(|d| d.get("isLogin")) == Some(&Value::Bool(true));
            if status == 200 && code == Some(0) && is_login {
                (Some(true), String::new())
            } else if code == Some(-101) {
                (Some(false), "B 站账号未登录".into())
            } else {
                (None, "B 站登录态暂无法判断".into())
            }
        }
        SessionProvider::Pan115 => {
            let state = get("state").and_then(|v| v.as_bool());
            if status == 200 && state == Some(true) {
                (Some(true), String::new())
            } else if status == 200 && state == Some(false) {
                (Some(false), "115 网盘未登录".into())
            } else {
                (None, "115 登录态暂无法判断".into())
            }
        }
    }
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())
}

struct Probe {
    status: u16,
    body: String,
    set_cookies: Vec<String>,
}

fn get_probe(
    client: &reqwest::blocking::Client,
    url: &str,
    ua: &str,
    referer: &str,
    cookie: &str,
    extra_headers: &[(&str, &str)],
) -> Result<Probe, String> {
    let mut req = client
        .get(url)
        .header("User-Agent", ua)
        .header("Referer", referer)
        .header("Accept", "application/json, text/plain, */*")
        .header("Cookie", cookie);
    for (k, v) in extra_headers {
        req = req.header(*k, *v);
    }
    let resp = req.send().map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    let set_cookies: Vec<String> = resp
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok().map(|s| s.to_string()))
        .collect();
    let body = resp.text().unwrap_or_default();
    Ok(Probe { status, body, set_cookies })
}

fn post_probe(
    client: &reqwest::blocking::Client,
    url: &str,
    ua: &str,
    referer: &str,
    cookie: &str,
    body_text: &str,
) -> Result<Probe, String> {
    let resp = client
        .post(url)
        .header("User-Agent", ua)
        .header("Referer", referer)
        .header("Content-Type", "application/json")
        .header("x-biz-retry", "0")
        .header("Cookie", cookie)
        .body(body_text.to_string())
        .send()
        .map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    let set_cookies: Vec<String> = resp
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok().map(|s| s.to_string()))
        .collect();
    let body = resp.text().unwrap_or_default();
    Ok(Probe { status, body, set_cookies })
}

fn uc_nickname(client: &reqwest::blocking::Client, cookie: &str) -> String {
    let Ok(probe) = post_probe(client, UC_INFO_URL, BROWSER_UA, "https://drive.uc.cn/", cookie, "{\"st\":\"\"}") else {
        return String::new();
    };
    let Ok(json) = serde_json::from_str::<Value>(&probe.body) else {
        return String::new();
    };
    if json.get("success") != Some(&Value::Bool(true)) {
        return String::new();
    }
    json.get("data")
        .and_then(|d| d.get("nickname"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn baidu_uid(client: &reqwest::blocking::Client, cookie: &str, url: &str, ua: &str) -> String {
    let Ok(probe) = get_probe(client, url, ua, "https://pan.baidu.com/", cookie, &[]) else {
        return String::new();
    };
    if !(200..300).contains(&probe.status) {
        return String::new();
    }
    let Ok(json) = serde_json::from_str::<Value>(&probe.body) else {
        return String::new();
    };
    if num(json.get("errno")) != Some(0) {
        return String::new();
    }
    let id = if url == BAIDU_USER_INFO_URL {
        json.get("data")
            .and_then(|d| d.get("fields"))
            .and_then(|f| f.get("uid"))
    } else {
        json.get("uk")
    }
    .map(|v| match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    })
    .unwrap_or_default();
    if is_digits(&id) { id } else { String::new() }
}

/// 探测并刷新指定网盘登录态；不写盘，由调用方决定是否保存。
pub fn refresh_session(provider: &str, cookie: &str) -> DriveSessionResult {
    let original = cookie.trim();
    if original.is_empty() {
        return DriveSessionResult::empty();
    }
    let Some(kind) = SessionProvider::parse(provider) else {
        return DriveSessionResult::unknown(original);
    };
    let base = sanitize_cookie(original);
    if base.is_empty() {
        return DriveSessionResult::unknown(original);
    }
    let Ok(client) = client() else {
        return DriveSessionResult::unknown(original);
    };
    let probe = match kind {
        SessionProvider::Quark => get_probe(
            &client, QUARK_MEMBER_URL, QUARK_UA, "https://pan.quark.cn/", &base,
            &[("Origin", "https://pan.quark.cn")],
        ),
        SessionProvider::Uc => get_probe(
            &client, UC_MEMBER_URL, BROWSER_UA, "https://drive.uc.cn/", &base,
            &[("Origin", "https://drive.uc.cn")],
        ),
        SessionProvider::Baidu => get_probe(
            &client, BAIDU_TOKEN_URL, BROWSER_UA, "https://pan.baidu.com/", &base, &[],
        ),
        SessionProvider::Bili => get_probe(
            &client, BILI_NAV_URL, BROWSER_UA, "https://www.bilibili.com/", &base, &[],
        ),
        SessionProvider::Pan115 => get_probe(
            &client, PAN115_NAV_URL, BROWSER_UA, "https://115.com/", &base, &[],
        ),
    };
    let Ok(probe) = probe else {
        return DriveSessionResult::unknown(original);
    };
    let merged = merge_set_cookies(&base, &probe.set_cookies);
    let (mut valid, mut user_id) = classify_session(kind, probe.status, &probe.body);
    let mut message = match valid {
        Some(true) => String::new(),
        Some(false) => format!("{}登录态已失效，请重新扫码登录", provider),
        None => format!("{}登录态暂无法判断，保留现有凭据", provider),
    };

    match kind {
        SessionProvider::Uc if valid != Some(false) && valid != Some(true) => {
            if !uc_nickname(&client, &merged).is_empty() {
                valid = Some(true);
                message.clear();
            }
        }
        SessionProvider::Baidu if valid == Some(true) && !is_digits(&user_id) => {
            user_id = baidu_uid(&client, &merged, BAIDU_PAN_UINFO_URL, BROWSER_UA);
            if !is_digits(&user_id) {
                user_id = baidu_uid(&client, &merged, BAIDU_USER_INFO_URL, BAIDU_SHARE_UA);
            }
        }
        SessionProvider::Pan115 if valid != Some(true) => {
            if let Ok(info) = get_probe(&client, PAN115_USER_INFO_URL, BROWSER_UA, "https://115.com/", &base, &[]) {
                let combined = merge_set_cookies(&merged, &info.set_cookies);
                let (info_valid, _) = classify_session(kind, info.status, &info.body);
                if info_valid == Some(true) {
                    valid = Some(true);
                    message.clear();
                }
                let changed = combined != original;
                return DriveSessionResult {
                    cookie: combined,
                    changed,
                    valid,
                    user_id,
                    message,
                };
            }
        }
        _ => {}
    }

    let changed = merged != original;
    DriveSessionResult {
        cookie: merged,
        changed,
        valid,
        user_id,
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_removes_dollar_keys() {
        assert_eq!(
            sanitize_cookie("__puus=ok; $1__puus=bad;  =empty; STOKEN=abc"),
            "__puus=ok; STOKEN=abc"
        );
    }

    #[test]
    fn merge_set_cookies_overwrites_case_insensitively() {
        let merged = merge_set_cookies(
            "__puus=old; foo=1",
            &["__PUUS=new; Path=/; HttpOnly".into(), "bar=2; Path=/".into()],
        );
        assert_eq!(merged, "__PUUS=new; foo=1; bar=2");
    }

    #[test]
    fn classify_all_five_providers() {
        assert_eq!(classify_session(SessionProvider::Quark, 200, r#"{"code":0}"#).0, Some(true));
        assert_eq!(classify_session(SessionProvider::Quark, 200, r#"{"code":31001}"#).0, Some(false));
        assert_eq!(classify_session(SessionProvider::Uc, 401, "{}").0, Some(false));
        assert_eq!(
            classify_session(SessionProvider::Baidu, 200, r#"{"errno":0,"result":{"uk":"12345"}}"#),
            (Some(true), "12345".into())
        );
        assert_eq!(classify_session(SessionProvider::Baidu, 200, r#"{"errno":-6}"#).0, Some(false));
        assert_eq!(
            classify_session(SessionProvider::Bili, 200, r#"{"code":0,"data":{"isLogin":true}}"#).0,
            Some(true)
        );
        assert_eq!(classify_session(SessionProvider::Bili, 200, r#"{"code":-101}"#).0, Some(false));
        assert_eq!(classify_session(SessionProvider::Pan115, 200, r#"{"state":true}"#).0, Some(true));
        assert_eq!(classify_session(SessionProvider::Pan115, 200, "<html>error</html>").0, None);
    }
}
