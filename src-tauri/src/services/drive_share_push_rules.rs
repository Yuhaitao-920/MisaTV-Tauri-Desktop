//! 对齐上游 `lib/ui/widgets/drive_share_push.dart`（f633acfa782a）纯决策：
//! `directPushUrl` / `publicDriveShare` / `parsePushInput` /
//! `driveSharePushProviders` / `driveSharePushStatus`。
//!
//! 手输和剪贴板共用：提取单链接分享文案，不改写媒体地址的签名参数；
//! 只对视频直链使用用户附带的请求头，不把请求头传给分享目录接口。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Map, Value};

static TRAILING_PUNCT: Lazy<Regex> = Lazy::new(|| Regex::new(r"[。；，！、]+$").unwrap());
static URL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?i)https?://[^\s<>"'“”【】]+"#).unwrap());
static PASSCODE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?:提取码|访问码|密码)\s*[:：]?\s*([a-zA-Z0-9]{4})(?:[^a-zA-Z0-9]|$)").unwrap()
});
static PASSCODE_IN_TEXT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[，；。](?:提取码|访问码|密码)").unwrap());
static HAS_PWD_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)[?&](?:pwd|password|passcode|code)=").unwrap());
static SHARE_PATH_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^/s/[A-Za-z0-9_-]+/?$").unwrap());
static BAIDU_SURl_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?:^|&)surl=").unwrap());
static DO_PAN_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)(?:^|&)(?:do=pan|site=baidu)(?:&|$)").unwrap());
static VIDEO_PAGE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(v\.qq\.com|iqiyi\.com|youku\.com|bilibili\.com|douyin\.com|kuaishou\.com|mgtv\.com|sohu\.com)")
        .unwrap()
});

fn normalize_host_url(raw: &str) -> String {
    let s = raw.trim().trim_start_matches(|c| c == '\u{200B}' || c == '\u{2060}');
    let s = s.trim_end_matches(|c| c == '\u{200B}' || c == '\u{2060}').trim();
    if s.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\') {
        return s.to_string();
    }
    match reqwest::Url::parse(s) {
        Ok(u) => {
            let mut out = format!("{}://{}", u.scheme(), u.host_str().unwrap_or(""));
            if let Some(port) = u.port() {
                out.push_str(&format!(":{port}"));
            }
            out.push_str(u.path());
            out.push_str(u.query().map(|q| format!("?{q}")).unwrap_or_default().as_str());
            out.push_str(u.fragment().map(|f| format!("#{f}")).unwrap_or_default().as_str());
            out
        }
        Err(_) => s.to_string(),
    }
}

fn has_forbidden_chars(text: &str) -> bool {
    text.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\')
}

/// 只有官方分享地址进入详情页。播放描述符、嵌套代理继续走原来的单文件入口。
pub fn public_drive_share(text: &str) -> Option<(&'static str, String)> {
    let candidate = if text.contains("://") {
        text.to_string()
    } else {
        format!("https://{text}")
    };
    let uri = reqwest::Url::parse(&candidate).ok()?;
    if !matches!(uri.scheme(), "http" | "https")
        || !uri.username().is_empty()
        || uri.password().is_some()
        || uri.port().is_some()
    {
        return None;
    }
    let provider = match uri.host_str().unwrap_or("") {
        "pan.quark.cn" => "quark",
        "drive.uc.cn" | "fast.uc.cn" => "uc",
        "pan.baidu.com" | "yun.baidu.com" => "baidu",
        "www.guangyapan.com" | "guangyapan.com" => "guangya",
        "pan.xunlei.com" => "thunder",
        _ => return None,
    };
    if !SHARE_PATH_RE.is_match(uri.path()) {
        return None;
    }
    let mut out = uri;
    let _ = out.set_scheme("https");
    Some((provider, out.to_string()))
}

/// 保留原始签名查询串。支持没有扩展名的流地址，不接收本地路径或带账号的地址。
pub fn direct_push_url(input: &str) -> Option<String> {
    let text = normalize_host_url(input);
    if has_forbidden_chars(&text) {
        return None;
    }
    let uri = reqwest::Url::parse(&text).ok()?;
    if !matches!(uri.scheme(), "http" | "https")
        || uri.host_str().unwrap_or("").is_empty()
        || !uri.username().is_empty()
        || uri.password().is_some()
        || provider_of(&text).is_some()
        || VIDEO_PAGE_RE.is_match(&text)
    {
        return None;
    }
    Some(text)
}

fn provider_of(text: &str) -> Option<&'static str> {
    if let Some((provider, _)) = public_drive_share(text) {
        return Some(provider);
    }
    if let Ok(uri) = reqwest::Url::parse(text) {
        if matches!(uri.scheme(), "http" | "https") {
            let host = uri.host_str().unwrap_or("");
            let query = uri.query().unwrap_or("");
            if matches!(host, "pan.baidu.com" | "yun.baidu.com")
                && uri.path() == "/share/init"
                && BAIDU_SURl_RE.is_match(query)
            {
                return Some("baidu");
            }
            if !DO_PAN_RE.is_match(query) {
                return None;
            }
        }
    }
    if super::baidu_share_rules::looks_like_baidu_share(text) {
        return Some("baidu");
    }
    if text.to_ascii_lowercase().contains("drive.uc.cn") || text.to_ascii_lowercase().contains("uc share") {
        return Some("uc");
    }
    if text.to_ascii_lowercase().contains("pan.quark.cn") || text.to_ascii_lowercase().contains("quark") {
        return Some("quark");
    }
    None
}

fn extract_single_link(text: &str) -> Option<(String, usize, usize)> {
    let matches: Vec<_> = URL_RE.find_iter(text).take(2).collect();
    if matches.len() > 1 || matches.is_empty() {
        return None;
    }
    let m = matches[0];
    let link = TRAILING_PUNCT.replace_all(m.as_str(), "").to_string();
    let link_end = m.start() + link.len();
    Some((link, m.start(), link_end))
}

/// 对齐 `_parsePushLink`：提取单链接分享文案，不覆盖链接自带的提取码。
pub fn parse_push_link(input: &str) -> Option<Value> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    let direct = if PASSCODE_IN_TEXT_RE.is_match(text) {
        None
    } else {
        let candidate = TRAILING_PUNCT.replace_all(text, "");
        direct_push_url(&candidate)
    };
    if let Some(url) = direct {
        return Some(json!({ "link": url, "provider": Value::Null }));
    }

    let Some((mut link, match_start, match_end)) = extract_single_link(text) else {
        if let Some((provider, uri)) = public_drive_share(text) {
            return Some(json!({ "link": uri, "provider": provider }));
        }
        return provider_of(text).map(|p| json!({ "link": text, "provider": p }));
    };
    let code_at = PASSCODE_IN_TEXT_RE.find(&link).map(|m| m.start());
    if let Some(pos) = code_at {
        if pos > 0 {
            link = link[..pos].to_string();
        }
    }
    let normalized = normalize_host_url(&link);
    let uri = reqwest::Url::parse(&normalized).ok()?;
    if uri.host_str().unwrap_or("").is_empty()
        || !uri.username().is_empty()
        || uri.password().is_some()
    {
        return None;
    }
    let provider = provider_of(&link);
    if provider.is_none() {
        return direct_push_url(&link).map(|url| json!({ "link": url, "provider": Value::Null }));
    }
    let mut without_link = String::with_capacity(text.len());
    without_link.push_str(&text[..match_start]);
    without_link.push(' ');
    if match_end < text.len() {
        without_link.push_str(&text[match_end..]);
    }
    let passcode = PASSCODE_RE
        .captures(&without_link)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string());
    if let Some(pwd) = passcode {
        if !HAS_PWD_RE.is_match(&link) {
            let fragment = link.find('#').unwrap_or(link.len());
            let sep = if uri.query().is_some() { "&" } else { "?" };
            link = format!("{}{sep}pwd={}{}", &link[..fragment], pwd, &link[fragment..]);
        }
    }
    Some(json!({ "link": link, "provider": provider }))
}

/// 对齐 `parsePushInput` + `splitPushHeaders`。
pub fn parse_push_input(input: &str) -> Option<Value> {
    let cleaned = input
        .trim()
        .trim_start_matches(|c| c == '\u{200B}' || c == '\u{2060}')
        .trim_end_matches(|c| c == '\u{200B}' || c == '\u{2060}')
        .trim();
    let (text, headers) = super::push_headers::split_push_headers(cleaned)?;
    let target = parse_push_link(&text)?;
    let provider = target.get("provider").and_then(Value::as_str);
    if provider.is_some() && !headers.is_empty() {
        return None;
    }
    Some(json!({
        "link": target["link"],
        "provider": provider,
        "headers": headers,
    }))
}

pub fn label_of(provider: &str) -> &'static str {
    match provider {
        "quark" => "夸克",
        "uc" => "UC",
        "baidu" => "百度",
        "guangya" => "光鸭云盘",
        "thunder" => "迅雷云盘",
        _ => "网盘",
    }
}

pub fn drive_share_push_providers(tokens: &Map<String, Value>) -> Vec<Value> {
    ["quark", "uc", "baidu"]
        .into_iter()
        .map(|provider| {
            let bound = tokens
                .get(provider)
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .is_empty()
                == false;
            json!({ "provider": provider, "label": label_of(provider), "bound": bound })
        })
        .collect()
}

pub fn drive_share_push_status(tokens: &Map<String, Value>) -> String {
    let bound: Vec<&str> = ["quark", "uc", "baidu"]
        .into_iter()
        .filter(|p| {
            tokens
                .get(*p)
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .is_empty()
                == false
        })
        .map(label_of)
        .collect();
    if bound.is_empty() {
        "未绑定账号".to_string()
    } else {
        format!("已绑定 {}", bound.join(" / "))
    }
}

pub fn handle(args: &Value) -> Value {
    let tokens = args
        .get("tokens")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    match args.get("action").and_then(Value::as_str).unwrap_or("parse") {
        "directUrl" => json!({ "url": args.get("text").and_then(Value::as_str).and_then(direct_push_url) }),
        "publicShare" => match args.get("text").and_then(Value::as_str).and_then(public_drive_share) {
            Some((provider, uri)) => json!({ "provider": provider, "uri": uri }),
            None => Value::Null,
        },
        "v368Bdstoken" => json!({ "bdstoken": super::v368_production_algorithm_batch_ops::baidu_bdstoken_from_template(
            args.get("json").unwrap_or(&json!({})),
        ) }),
        "v368XunleiVisibleVideos" => json!(super::v368_production_algorithm_batch_ops::xunlei_visible_videos(
            args.get("rows").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or_default(),
        )),
        "v368CompareDriveNames" => json!({ "order": match super::v368_production_algorithm_batch_ops::compare_drive_names(
            args.get("a").and_then(Value::as_str).unwrap_or(""),
            args.get("b").and_then(Value::as_str).unwrap_or(""),
        ) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        } }),
        "providers" => json!({ "providers": drive_share_push_providers(&tokens) }),
        "providersOfClasses" => json!({ "providers": super::v367_production_algorithm_ops::drive_providers_of_classes(
            &args.get("classNames").and_then(Value::as_array)
                .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect::<Vec<String>>())
                .unwrap_or_default()) }),
        "pickPlayUrl" => json!({ "url": super::v367_production_algorithm_ops::pick_play_url(
            args.get("rawJson").and_then(Value::as_str).unwrap_or("")) }),
        "status" => json!({ "status": drive_share_push_status(&tokens) }),
        _ => match args.get("input").and_then(Value::as_str).and_then(parse_push_input) {
            Some(v) => json!({ "ok": true, "link": v["link"], "provider": v["provider"], "headers": v["headers"] }),
            None => json!({ "ok": false }),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_direct_with_kodi_headers() {
        let v = parse_push_input("https://cdn.example/a.m3u8?sig=A+B|Referer=https%3A%2F%2Fsite.example%2F").unwrap();
        assert_eq!(v["link"], "https://cdn.example/a.m3u8?sig=A+B");
        assert_eq!(v["provider"], Value::Null);
        assert_eq!(v["headers"]["Referer"], "https://site.example/");
    }

    #[test]
    fn parse_share_text_with_passcode() {
        let v = parse_push_input("https://pan.quark.cn/s/abcd1234 提取码: 9x2k").unwrap();
        assert_eq!(v["provider"], "quark");
        assert_eq!(v["link"], "https://pan.quark.cn/s/abcd1234?pwd=9x2k");
        assert_eq!(v["headers"], json!({}));
    }

    #[test]
    fn share_link_rejects_headers() {
        assert!(parse_push_input("https://pan.quark.cn/s/abcd1234|Referer=https://x/").is_none());
    }

    #[test]
    fn public_share_requires_s_path() {
        assert_eq!(public_drive_share("https://pan.quark.cn/s/abc-123"), Some(("quark", "https://pan.quark.cn/s/abc-123".into())));
        assert!(public_drive_share("https://pan.quark.cn/s/abc/other").is_none());
    }

    #[test]
    fn status_and_providers() {
        let mut tokens = Map::new();
        tokens.insert("quark".into(), json!("cookie=1"));
        assert_eq!(drive_share_push_status(&tokens), "已绑定 夸克");
        let ps = drive_share_push_providers(&tokens);
        assert_eq!(ps.len(), 3);
        assert_eq!(ps[0]["bound"], true);
        assert_eq!(ps[1]["bound"], false);
    }
}
