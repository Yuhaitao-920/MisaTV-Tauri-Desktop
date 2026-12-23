//! 饭太硬「海绵」（csp_HmysGuard）原生两段取链。
//!
//! 对齐上游 `lib/services/jar_spider/hyms_native.dart`：旧壳 `playerContent` 只带详情页里的
//! 旧 `vod_token/cur_time` 调 `/api/video/collection`，现在会返回空 `vod_url`；必须先
//! `/api/video/result` 用旧 token 换新 token/cur_time，再 `/api/video/collection` 取真实 m3u8。
//! 响应体是 `base64(AES-256-CBC)` 且首块前少一个 `{`，补齐后再解析。
//! 免费态通常只给 19 秒广告并附带 `check_page_url`，此时交给前端滑块验证弹窗补 session。

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use base64::Engine;
use serde_json::Value;

use super::hls_download::aes256_cbc_decrypt_raw;

const BASE: &str = "https://u.gslock.com";
const DEVICE_ID: &str = "a8ebc3ed43119349";
const INIT_SIGN: &str = "DDB6E4D2927F807ED778F887390ABFD7";
const API_SIGN: &str = "72BE38FB5F59D0194FC892F28133A5AA";
const API_KEY: &[u8; 32] = b"aZ9$kU5%qI7=yC2=zH2#gM0@pX7^wF3a";
const INIT_TIME: &str = "1793597323760";
const API_TIME: &str = "1793597325806";
const UA: &str = "Mozilla/5.0 (Linux; Android 12; TVBox Build/SKQ1.211113.001; wv) \
AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/97.0.4692.98 Mobile Safari/537.36";
const VERIFY_HOSTS: [&str; 3] = [
    "https://u.gslock.com",
    "https://u.yyxdmn.com",
    "https://u.jsyysm.com",
];

/// 滑块验证完成后回传的会话参数。
#[derive(Clone, Debug, Default)]
pub struct VerifySession {
    pub session_id: String,
    pub sig: String,
    pub nc_token: String,
    pub cookie: String,
}

impl VerifySession {
    pub fn is_usable(&self) -> bool {
        !self.sig.is_empty() && !self.nc_token.is_empty()
    }
}

#[derive(Default)]
struct HymsState {
    token: Option<String>,
    verify_session: Option<VerifySession>,
}

fn state() -> &'static Mutex<HymsState> {
    static STATE: OnceLock<Mutex<HymsState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(HymsState::default()))
}

/// 清空会话（切换站点或用户主动取消验证时调用）。
pub fn clear_session() {
    if let Ok(mut guard) = state().lock() {
        guard.verify_session = None;
    }
}

/// 注入滑块验证会话与 Cookie。
pub fn set_verify_session(session: VerifySession) {
    if let Ok(mut guard) = state().lock() {
        guard.verify_session = if session.is_usable() { Some(session) } else { None };
    }
}

/// 追加原生 do_v2 响应写入的 Cookie。
pub fn append_cookie(cookie: &str) {
    let cookie = cookie.trim();
    if cookie.is_empty() {
        return;
    }
    if let Ok(mut guard) = state().lock() {
        let entry = guard.verify_session.get_or_insert_with(VerifySession::default);
        let mut parts: Vec<String> = entry
            .cookie
            .split(';')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        for item in cookie.split(';') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let key = item.split('=').next().unwrap_or("").to_string();
            if !key.is_empty() {
                parts.retain(|p| p.split('=').next().unwrap_or("") != key);
            }
            parts.push(item.to_string());
        }
        entry.cookie = parts.join("; ");
    }
}

/// 解析 `collection_id@@@vod_token@@@cur_time@@@vod_id`。
pub fn parse_id(id: &str) -> Option<(String, String, String, String)> {
    let parts: Vec<&str> = id.split("@@@").collect();
    if parts.len() < 4 {
        return None;
    }
    let out = (
        parts[0].trim().to_string(),
        parts[1].trim().to_string(),
        parts[2].trim().to_string(),
        parts[3].trim().to_string(),
    );
    if out.0.is_empty() || out.3.is_empty() {
        return None;
    }
    Some(out)
}

/// 解密海绵源响应体：base64 → IV(16) + AES-256-CBC(no unpad) → 截取 `{...}`。
pub fn decrypt_api_body(body: &str) -> Option<String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(body.trim())
        .ok()?;
    if bytes.len() < 32 || bytes.len() % 16 != 0 {
        return None;
    }
    let mut iv = [0u8; 16];
    iv.copy_from_slice(&bytes[..16]);
    let plain = aes256_cbc_decrypt_raw(&bytes[16..], API_KEY, &iv);
    let text = String::from_utf8_lossy(&plain);
    let end = text.rfind('}')?;
    let result = if text.trim_start().starts_with('{') {
        let start = text.find('{')?;
        text[start..=end].to_string()
    } else {
        let start = text.find('"')?;
        if start > end {
            return None;
        }
        format!("{{{}}}", &text[start..=end])
    };
    serde_json::from_str::<Value>(&result).ok()?;
    Some(result)
}

/// 免费态返回 19 秒下载 App 广告；真实剧集通常几十分钟。
pub fn is_ad(result: Option<&Value>) -> bool {
    let Some(result) = result else { return false };
    let duration = result.get("duration").and_then(Value::as_str).unwrap_or("").trim();
    let parts: Vec<&str> = duration.split(':').collect();
    if parts.len() == 3 {
        let sec = parts[0].parse::<i64>().unwrap_or(0) * 3600
            + parts[1].parse::<i64>().unwrap_or(0) * 60
            + parts[2].parse::<i64>().unwrap_or(0);
        if sec > 0 && sec < 90 {
            return true;
        }
    }
    let check = result
        .get("check_page_url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    !check.is_empty() && duration.is_empty()
}

/// 从 `/api/video/collection` 的 `result` 里挑直链。
pub fn pick_url(result: Option<&Value>) -> Option<String> {
    let result = result?;
    for key in ["vod_url", "tc_vod_url", "down_url"] {
        let value = result.get(key).and_then(Value::as_str).unwrap_or("").trim();
        if value.starts_with("http://") || value.starts_with("https://") {
            return Some(value.to_string());
        }
    }
    let mut parsed = result.get("m3u8_json")?.clone();
    if let Some(text) = parsed.as_str() {
        parsed = serde_json::from_str::<Value>(text).ok()?;
    }
    let list = parsed.as_array()?;
    for item in list {
        if let Some(map) = item.as_object() {
            let value = map.get("url").and_then(Value::as_str).unwrap_or("").trim();
            if value.starts_with("http://") || value.starts_with("https://") {
                return Some(value.to_string());
            }
        } else if let Some(text) = item.as_str() {
            if text.starts_with("http") {
                return Some(text.to_string());
            }
        }
    }
    None
}

/// 从 `/api/video/result` 的剧集列表里挑新 token/cur_time。
pub fn pick_fresh_token(result: Option<&Value>, collection_id: &str) -> Option<(String, String)> {
    let episodes = result?
        .get("result")?
        .get("vod_collection")?
        .as_array()?;
    if episodes.is_empty() {
        return None;
    }
    let mut chosen = episodes.first();
    for item in episodes {
        let id = item
            .get("id")
            .map(|v| match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            })
            .unwrap_or_default();
        if id.trim() == collection_id {
            chosen = Some(item);
            break;
        }
    }
    let obj = chosen?.as_object()?;
    let token = obj.get("vod_token").and_then(Value::as_str).unwrap_or("").trim().to_string();
    let time = obj.get("cur_time").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if token.is_empty() || time.is_empty() {
        return None;
    }
    Some((token, time))
}

/// 把 jQuery `$.param` 风格的嵌套 JSON 扁平化成表单字段。
pub fn flatten_form_params(data: &Value, prefix: &str, out: &mut Vec<(String, String)>) {
    match data {
        Value::Object(map) => {
            for (k, v) in map {
                let key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}[{k}]")
                };
                flatten_form_params(v, &key, out);
            }
        }
        Value::Array(list) => {
            for item in list {
                flatten_form_params(item, &format!("{prefix}[]"), out);
            }
        }
        Value::Null => out.push((prefix.to_string(), String::new())),
        Value::Bool(b) => out.push((prefix.to_string(), b.to_string())),
        Value::Number(n) => out.push((prefix.to_string(), n.to_string())),
        Value::String(s) => out.push((prefix.to_string(), s.clone())),
    }
}

fn headers(token: &str, sign: &str, cur_time: &str, cookie: &str) -> Vec<(String, String)> {
    let mut out = vec![
        ("sys_platform".into(), "2".into()),
        ("device_id".into(), DEVICE_ID.into()),
        ("sysrelease".into(), "10".into()),
        ("User-Agent".into(), "okhttp/4.9.0".into()),
        ("sign".into(), sign.into()),
        ("cur_time".into(), cur_time.into()),
        ("channel_code".into(), "xk_sp01".into()),
        ("mobmodel".into(), "TVBox".into()),
        ("version".into(), "50100".into()),
        ("token".into(), token.into()),
        ("log-header".into(), "I am the log request header.".into()),
        ("mob_mfr".into(), "Android".into()),
        ("package_name".into(), "com.lineone.connecter".into()),
        ("app_id".into(), "xingkongshipin".into()),
    ];
    if !cookie.is_empty() {
        out.push(("Cookie".into(), cookie.into()));
    }
    out
}

fn body_form(
    collection_id: &str,
    vod_token: &str,
    cur_time: &str,
    vod_id: &str,
    session: Option<&VerifySession>,
) -> Vec<(String, String)> {
    vec![
        ("sig".into(), session.map(|s| s.sig.clone()).unwrap_or_default()),
        ("collection_id".into(), collection_id.into()),
        ("nc_token".into(), session.map(|s| s.nc_token.clone()).unwrap_or_default()),
        ("code".into(), String::new()),
        ("phone".into(), String::new()),
        ("vod_id".into(), vod_id.into()),
        ("session_id".into(), session.map(|s| s.session_id.clone()).unwrap_or_default()),
        ("cur_time".into(), cur_time.into()),
        ("vod_token".into(), vod_token.into()),
    ]
}

fn cookies_from_headers(headers: &reqwest::header::HeaderMap) -> String {
    let mut pairs = Vec::new();
    for value in headers.get_all("set-cookie").iter() {
        if let Ok(text) = value.to_str() {
            if let Some(first) = text.split(';').next() {
                let item = first.trim();
                if !item.is_empty() {
                    pairs.push(item.to_string());
                }
            }
        }
    }
    pairs.join("; ")
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

async fn ensure_token(refresh: bool) -> Option<String> {
    if !refresh {
        if let Ok(guard) = state().lock() {
            if let Some(token) = guard.token.clone() {
                return Some(token);
            }
        }
    }
    let form: Vec<(String, String)> = vec![
        ("invited_by".into(), String::new()),
        ("ua".into(), UA.into()),
        ("is_install".into(), "1".into()),
    ];
    let resp = client()
        .post(format!("{BASE}/api/public/init"))
        .headers(headers("", INIT_SIGN, INIT_TIME, "").into_iter().map(|(k, v)| {
            (reqwest::header::HeaderName::from_bytes(k.as_bytes()).unwrap(), reqwest::header::HeaderValue::from_str(&v).unwrap())
        }).collect::<reqwest::header::HeaderMap>())
        .form(&form)
        .send()
        .await
        .ok()?;
    let text = resp.text().await.ok()?;
    let plain = decrypt_api_body(&text)?;
    let json: Value = serde_json::from_str(&plain).ok()?;
    let token = json
        .get("result")?
        .get("user_info")?
        .get("token")?
        .as_str()?
        .trim()
        .to_string();
    if token.is_empty() {
        return None;
    }
    if let Ok(mut guard) = state().lock() {
        guard.token = Some(token.clone());
    }
    Some(token)
}

fn api_headers(token: &str, cookie: &str) -> reqwest::header::HeaderMap {
    let mut map = reqwest::header::HeaderMap::new();
    for (k, v) in headers(token, API_SIGN, API_TIME, cookie) {
        if let (Ok(name), Ok(value)) = (
            reqwest::header::HeaderName::from_bytes(k.as_bytes()),
            reqwest::header::HeaderValue::from_str(&v),
        ) {
            map.insert(name, value);
        }
    }
    map
}

async fn post_api(path: &str, form: &[(String, String)], token: &str, cookie: &str) -> Option<(String, String)> {
    let resp = client()
        .post(format!("{BASE}{path}"))
        .headers(api_headers(token, cookie))
        .form(form)
        .send()
        .await
        .ok()?;
    let new_cookie = cookies_from_headers(resp.headers());
    let body = resp.text().await.ok()?;
    Some((body, new_cookie))
}

/// 解析结果：直链、需要滑块验证、或无可用结果（回退旧壳错误路径）。
#[derive(Debug)]
pub enum ResolveOutcome {
    Url(String),
    NeedCaptcha { check_url: String },
    None,
}

/// 两段取链。前端在 `NeedCaptcha` 时打开滑块验证页，完成后带 session 再调一次。
pub async fn resolve(id: &str) -> ResolveOutcome {
    let Some((collection_id, vod_token, cur_time, vod_id)) = parse_id(id) else {
        return ResolveOutcome::None;
    };
    for attempt in 0..2 {
        let Some(token) = ensure_token(attempt > 0).await else {
            return ResolveOutcome::None;
        };
        let session = state()
            .lock()
            .ok()
            .and_then(|g| g.verify_session.clone());
        let result_form = body_form(&collection_id, &vod_token, &cur_time, &vod_id, session.as_ref());
        let Some((result_raw, _)) = post_api("/api/video/result", &result_form, &token, "").await else {
            invalidate_token();
            continue;
        };
        let Some(result_json) = decrypt_api_body(&result_raw)
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        else {
            invalidate_token();
            continue;
        };
        let Some((fresh_token, fresh_time)) = pick_fresh_token(Some(&result_json), &collection_id) else {
            invalidate_token();
            continue;
        };
        let cookie = session.as_ref().map(|s| s.cookie.as_str()).unwrap_or("");
        let collection_form = body_form(&collection_id, &fresh_token, &fresh_time, &vod_id, session.as_ref());
        let Some((collection_raw, new_cookie)) =
            post_api("/api/video/collection", &collection_form, &token, cookie).await
        else {
            invalidate_token();
            continue;
        };
        if !new_cookie.is_empty() {
            append_cookie(&new_cookie);
        }
        let collection_json = decrypt_api_body(&collection_raw)
            .and_then(|s| serde_json::from_str::<Value>(&s).ok());
        let play_result = collection_json.as_ref().and_then(|j| j.get("result"));
        let url = pick_url(play_result);
        if let Some(url) = url.clone() {
            if !is_ad(play_result) {
                return ResolveOutcome::Url(url);
            }
        }
        let check_url = play_result
            .and_then(|r| r.get("check_page_url"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if check_url.is_empty() {
            invalidate_token();
            continue;
        }
        if session.is_none() {
            return ResolveOutcome::NeedCaptcha { check_url };
        }
        // 已有验证会话仍只拿到广告：清空 session 让下一轮弹新的滑块。
        clear_session();
        invalidate_token();
    }
    ResolveOutcome::None
}

fn invalidate_token() {
    if let Ok(mut guard) = state().lock() {
        guard.token = None;
    }
}

/// 调用上游三个 `do_v2` 域名，返回 `captchaVerifyResult == true` 及 Cookie。
pub fn verify_do_v2_sync(params_json: &str, page_url: &str, ua: &str) -> (bool, String) {
    let Ok(params) = serde_json::from_str::<Value>(params_json) else {
        return (false, String::new());
    };
    let mut form = Vec::new();
    flatten_form_params(&params, "", &mut form);
    let uri = url::Url::parse(page_url).ok();
    let origin = uri
        .as_ref()
        .map(|u| format!("{}://{}", u.scheme(), u.host_str().unwrap_or("")))
        .unwrap_or_default();
    let referer = if origin.is_empty() {
        page_url.to_string()
    } else {
        format!("{origin}/")
    };
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new());
    for host in VERIFY_HOSTS {
        let mut req = client
            .post(format!("{host}/api/check/do_v2"))
            .header("X-Requested-With", "XMLHttpRequest")
            .header("Accept", "application/json, text/javascript, */*; q=0.01")
            .header("Content-Type", "application/x-www-form-urlencoded; charset=UTF-8")
            .header("Sec-Fetch-Site", "cross-site")
            .header("Sec-Fetch-Mode", "cors")
            .header("Sec-Fetch-Dest", "empty")
            .form(&form);
        if !origin.is_empty() {
            req = req.header("Origin", &origin).header("Referer", &referer);
        }
        if !ua.is_empty() {
            req = req.header("User-Agent", ua);
        }
        let Ok(resp) = req.send() else { continue };
        let cookie = cookies_from_headers(resp.headers());
        if !cookie.is_empty() {
            append_cookie(&cookie);
        }
        let Ok(text) = resp.text() else { continue };
        let ok = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v.get("captchaVerifyResult").and_then(Value::as_bool))
            .unwrap_or(false);
        if ok {
            return (true, cookie);
        }
    }
    (false, String::new())
}

#[cfg(test)]
mod tests_hyms {
    use super::*;

    #[test]
    fn parse_id_requires_four_parts() {
        assert!(parse_id("a@@@b@@@c").is_none());
        assert!(parse_id("@@@b@@@c@@@d").is_none());
        assert_eq!(
            parse_id(" 100 @@@ tok @@@ 123 @@@ 99 "),
            Some(("100".into(), "tok".into(), "123".into(), "99".into()))
        );
    }

    #[test]
    fn is_ad_detects_short_duration_and_check_url() {
        assert!(is_ad(Some(&serde_json::json!({"duration": "00:00:19"}))));
        assert!(is_ad(Some(&serde_json::json!({"check_page_url": "https://x", "duration": ""}))));
        assert!(!is_ad(Some(&serde_json::json!({"duration": "01:24:10"}))));
        assert!(!is_ad(None));
    }

    #[test]
    fn pick_url_covers_direct_and_m3u8_json() {
        assert_eq!(
            pick_url(Some(&serde_json::json!({"vod_url": "https://a/b.m3u8"}))),
            Some("https://a/b.m3u8".into())
        );
        assert_eq!(
            pick_url(Some(&serde_json::json!({"m3u8_json": [{"url": "https://c/d.m3u8"}]}))),
            Some("https://c/d.m3u8".into())
        );
        assert_eq!(
            pick_url(Some(&serde_json::json!({"m3u8_json": "[\"https://e/f.m3u8\"]"}))),
            Some("https://e/f.m3u8".into())
        );
        assert_eq!(pick_url(Some(&serde_json::json!({"vod_url": ""}))), None);
    }

    #[test]
    fn pick_fresh_token_prefers_matching_collection() {
        let data = serde_json::json!({"result": {"vod_collection": [
            {"id": "1", "vod_token": "old", "cur_time": "1"},
            {"id": "2", "vod_token": "new", "cur_time": "2"}
        ]}});
        assert_eq!(pick_fresh_token(Some(&data), "2"), Some(("new".into(), "2".into())));
        assert_eq!(pick_fresh_token(Some(&data), "9"), Some(("old".into(), "1".into())));
    }

    #[test]
    fn flatten_form_params_follows_jquery_param() {
        let data = serde_json::json!({"a": "1", "b": {"c": "2"}, "d": ["3", "4"], "e": null});
        let mut out = Vec::new();
        flatten_form_params(&data, "", &mut out);
        assert_eq!(
            out,
            vec![
                ("a".into(), "1".into()),
                ("b[c]".into(), "2".into()),
                ("d[]".into(), "3".into()),
                ("d[]".into(), "4".into()),
                ("e".into(), String::new()),
            ]
        );
    }

    #[test]
    fn decrypt_api_body_rejects_short_or_non_base64() {
        assert_eq!(decrypt_api_body("not-base64!"), None);
        assert_eq!(decrypt_api_body("AAAA"), None);
    }
}
