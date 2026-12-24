//! 网盘「免登录（游客态）」取链的公共契约。
//! 对齐上游 `lib/services/drive/drive_guest.dart`。
//!
//! 与账号链路并列：这里全程不带任何 Cookie，同样只读分享、不转存、不写用户网盘。
//! ★ 播放请求头与账号链路完全不同：游客直链不能带 Cookie（夸克连 Referer
//!   都不能带），否则 CDN 直接 403。中继侧靠 `ng=1` 标记跳过账号 Cookie 注入。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 夸克游客 UA：普通桌面浏览器（免登录接口认这个，不能用客户端 UA）。
pub const GUEST_BROWSER_UA: &str = concat!(
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 ",
    "(KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"
);

/// UC 免登录 UA：UC 网盘客户端（换成普通浏览器 UA 会被判非法请求）。
pub const GUEST_CLIENT_UA: &str = concat!(
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 ",
    "(KHTML, like Gecko) uc-cloud-drive/2.5.20 Chrome/100.0.4896.160 ",
    "Electron/18.3.5.4-b478491100 Safari/537.36 Channel/pckk_other_ch"
);

/// 游客标记：中继见到 `ng=1` 时不得注入账号 Cookie / Referer。
pub const GUEST_WARM_TAG: &str = "ng=1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuestProvider {
    Quark,
    Uc,
}

impl GuestProvider {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "quark" | "夸克" => Some(Self::Quark),
            "uc" => Some(Self::Uc),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Quark => "quark",
            Self::Uc => "uc",
        }
    }

    /// 免登录信息接口主机与游客 UA。
    pub fn api_host_and_ua(self) -> (&'static str, &'static str) {
        match self {
            Self::Quark => ("drive-pc.quark.cn", GUEST_BROWSER_UA),
            Self::Uc => ("pc-api.uc.cn", GUEST_CLIENT_UA),
        }
    }

    /// 直链入口：夸克走 H5 preview，UC 走微信端下载入口。
    pub fn direct_host(self) -> &'static str {
        match self {
            Self::Quark => "drive.quark.cn",
            Self::Uc => "pc-api.uc.cn",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GuestRequest {
    pub uri: String,
    pub method: String,
    pub headers: std::collections::BTreeMap<String, String>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GuestResponse {
    pub status: u16,
    pub text: String,
    pub content_type: String,
}

impl GuestResponse {
    /// 宽容 JSON：非对象 / 解析失败一律返回空表（绝不抛）。
    pub fn json(&self) -> Map<String, Value> {
        serde_json::from_str::<Value>(&self.text)
            .ok()
            .and_then(|v| match v {
                Value::Object(m) => Some(m),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// 网盘接口的业务码（0 = 成功）。
    pub fn code(&self) -> Option<i64> {
        self.json().get("code").and_then(Value::as_i64)
    }

    /// 业务成功：HTTP 200 且 code == 0。
    pub fn ok(&self) -> bool {
        self.status == 200 && self.code() == Some(0)
    }

    /// 接口返回的可读错误（message 优先，其次 code）。
    pub fn error_text(&self) -> String {
        let msg = self
            .json()
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !msg.is_empty() {
            return msg;
        }
        match self.code() {
            Some(c) => format!("code={c}"),
            None => format!("HTTP {}", self.status),
        }
    }

    pub fn looks_like_html(&self) -> bool {
        self.content_type.to_ascii_lowercase().contains("text/html")
            || self.text.trim_start().starts_with('<')
    }
}

/// 游客态请求头：只带 UA，绝不带 Cookie；夸克连 Referer 都不带。
pub fn guest_headers(provider: GuestProvider, extra: &std::collections::BTreeMap<String, String>) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    for (k, v) in extra {
        let lower = k.to_ascii_lowercase();
        if lower == "cookie" || lower == "referer" || lower == "authorization" {
            continue;
        }
        out.insert(k.clone(), v.clone());
    }
    out.insert("User-Agent".into(), provider.api_host_and_ua().1.into());
    out
}

/// 给游客直链追加 `ng=1` 标记，供中继跳过账号 Cookie 注入。
pub fn mark_guest_direct_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains("ng=1") {
        return trimmed.to_string();
    }
    let sep = if trimmed.contains('?') { '&' } else { '?' };
    format!("{trimmed}{sep}{GUEST_WARM_TAG}")
}

/// 中继参数清理：游客请求强制丢弃 Cookie / Referer（夸克连 Referer 都不能带）。
pub fn sanitize_relay_headers(
    ng: bool,
    cookie: Option<String>,
    referer: Option<String>,
) -> (Option<String>, Option<String>) {
    if ng {
        (None, None)
    } else {
        (cookie, referer)
    }
}

/// 上游 `guestIterUrls`：递归收集 JSON 中所有 http(s) URL（转码预览地址藏在多层结构里）。
pub fn guest_iter_urls(node: &Value, out: &mut Vec<String>) {
    match node {
        Value::String(s) => {
            let t = s.trim();
            if (t.starts_with("http://") || t.starts_with("https://")) && !out.contains(&t.to_string()) {
                out.push(t.to_string());
            }
        }
        Value::Array(list) => {
            for item in list {
                guest_iter_urls(item, out);
            }
        }
        Value::Object(map) => {
            for item in map.values() {
                guest_iter_urls(item, out);
            }
        }
        _ => {}
    }
}

/// 上游 `guestBriefError`：错误消息单行化并截断到 120 字符，避免长堆栈/敏感参数外泄。
pub fn guest_brief_error(text: &str, max_chars: usize) -> String {
    let flat = text.replace(['\r', '\n'], " ");
    let trimmed = flat.trim();
    trim_chars(trimmed, max_chars.max(1))
}

fn trim_chars(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn provider_ua_and_hosts() {
        assert_eq!(GuestProvider::parse("quark"), Some(GuestProvider::Quark));
        assert_eq!(GuestProvider::parse("UC"), Some(GuestProvider::Uc));
        assert_eq!(GuestProvider::parse("baidu"), None);
        assert_eq!(GuestProvider::Quark.api_host_and_ua().0, "drive-pc.quark.cn");
        assert_eq!(GuestProvider::Uc.api_host_and_ua().1, GUEST_CLIENT_UA);
    }

    #[test]
    fn guest_headers_strip_cookies_and_referer() {
        let mut extra = std::collections::BTreeMap::new();
        extra.insert("Cookie".into(), "secret=1".into());
        extra.insert("Referer".into(), "https://account.example".into());
        extra.insert("Accept".into(), "application/json".into());
        let out = guest_headers(GuestProvider::Quark, &extra);
        assert!(!out.contains_key("Cookie"));
        assert!(!out.contains_key("Referer"));
        assert_eq!(out.get("User-Agent").unwrap(), GUEST_BROWSER_UA);
        assert_eq!(out.get("Accept").unwrap(), "application/json");
    }

    #[test]
    fn tolerant_json_and_error_text() {
        let r = GuestResponse {
            status: 200,
            text: r#"{"code":0,"message":"ok","data":{}}"#.into(),
            content_type: "application/json".into(),
        };
        assert!(r.ok());
        let err = GuestResponse {
            status: 200,
            text: r#"{"code":401,"message":"token expired"}"#.into(),
            content_type: String::new(),
        };
        assert!(!err.ok());
        assert_eq!(err.error_text(), "token expired");
        let html = GuestResponse {
            status: 200,
            text: "<html>challenge</html>".into(),
            content_type: "text/html".into(),
        };
        assert!(html.looks_like_html());
        assert_eq!(html.error_text(), "HTTP 200");
    }

    #[test]
    fn mark_guest_direct_url_idempotent() {
        assert_eq!(
            mark_guest_direct_url("https://drive.quark.cn/a?token=1"),
            "https://drive.quark.cn/a?token=1&ng=1"
        );
        assert_eq!(
            mark_guest_direct_url("https://drive.quark.cn/a?token=1&ng=1"),
            "https://drive.quark.cn/a?token=1&ng=1"
        );
        assert_eq!(mark_guest_direct_url(""), "");
    }

    #[test]
    fn relay_sanitizes_guest_headers() {
        let (cookie, referer) = sanitize_relay_headers(true, Some("k=v".into()), Some("https://x".into()));
        assert_eq!((cookie, referer), (None, None));
        let (cookie, referer) = sanitize_relay_headers(false, Some("k=v".into()), Some("https://x".into()));
        assert_eq!(cookie.as_deref(), Some("k=v"));
        assert_eq!(referer.as_deref(), Some("https://x"));
    }

    #[test]
    fn guest_iter_urls_and_brief_error() {
        let node = json!({"a": {"b": ["https://a.b/1.m3u8", "x", {"c": "http://c.d/2"}]}});
        let mut urls = Vec::new();
        guest_iter_urls(&node, &mut urls);
        assert_eq!(urls, vec!["https://a.b/1.m3u8", "http://c.d/2"]);
        let err = guest_brief_error("第一行\n第二行  ", 12);
        assert_eq!(err, "第一行 第二行");
        assert_eq!(guest_brief_error("0123456789abcdef", 12), "0123456789ab");
    }
}
