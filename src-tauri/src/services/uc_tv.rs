//! UC TV 开放平台扫码授权（1:1 移植上游 `services/drive/uc_tv_token.dart`）。
//!
//! 协议来自 TVBox wex 系 jar 的扫码流：
//!   1. GET  /oauth/authorize → status=0 + req_id/query_token/qr_data(base64 PNG)
//!   2. GET  /oauth/code      → status=0 + code 即授权成功（11003 = 未确认）
//!   3. POST api.extscreen.com/ucdrive/token → 原样保存响应体为 Wex_ucpan_token
//!
//! 成功后由前端把 token/deviceId 写进 UC 账户的 extra，再由 spider_runtime
//! 同步到 `Wex_ucpan_token` / `Wex_ucpan_device_id` 两个 prefs 键。

use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use url::Url;

const SECRET: &str = "&l3srvtd7p42l0d0x1u8d7yc8ye9kki4d";
const CLIENT_ID: &str = "5acf882d27b74502b7040b0c65519aa7";
const UA: &str = "Mozilla/5.0 (Linux; U; Android 12; zh-cn; V2238A Build/V417IR) AppleWebKit/533.1 (KHTML, like Gecko) Mobile Safari/533.1";
const AUTHORIZE_URL: &str = "https://open-api-drive.uc.cn/oauth/authorize";
const CODE_URL: &str = "https://open-api-drive.uc.cn/oauth/code";
const EXCHANGE_URL: &str = "http://api.extscreen.com/ucdrive/token";
const APP_VER: &str = "1.6.8";
const CHANNEL: &str = "UCTVOFFICIALWEB";

static REQ_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UcTvSession {
    pub req_id: String,
    pub query_token: String,
    pub device_id: String,
    pub image_data_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UcTvPoll {
    /// wait / ok / expired / error
    pub state: String,
    pub code: Option<String>,
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UcTvExchange {
    pub ok: bool,
    pub token: Option<String>,
    pub hint: Option<String>,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// 与上游 `newDeviceId()` 对齐：时间戳的 MD5。
pub fn new_device_id() -> String {
    format!("{:x}", md5::compute(now_ms().to_string()))
}

fn req_id() -> String {
    let seq = REQ_SEQ.fetch_add(1, Ordering::Relaxed);
    let h = format!(
        "{:x}",
        md5::compute(format!("{}-{}-{}", now_ms(), std::process::id(), seq))
    );
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

fn sign(method: &str, path: &str, ts: u128) -> String {
    let raw = format!("{}&{}&{}{}", method, path, ts, SECRET);
    format!("{:x}", Sha256::digest(raw.as_bytes()))
}

fn headers(method: &str, path: &str) -> HeaderMap {
    let ts = now_ms();
    let mut h = HeaderMap::new();
    if let Ok(v) = HeaderValue::from_str(UA) {
        h.insert(reqwest::header::USER_AGENT, v);
    }
    if let Ok(v) = HeaderValue::from_str(&ts.to_string()) {
        h.insert("x-pan-tm", v);
    }
    if let Ok(v) = HeaderValue::from_str(&sign(method, path, ts)) {
        h.insert("x-pan-token", v);
    }
    if let Ok(v) = HeaderValue::from_str(CLIENT_ID) {
        h.insert("x-pan-client-id", v);
    }
    h.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/plain;charset=UTF-8"),
    );
    h
}

fn client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent(UA)
        .build()
        .unwrap_or_else(|_| Client::new())
}

fn int_of(value: Option<&Value>, fallback: i64) -> i64 {
    match value {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(fallback),
        Some(Value::String(s)) => s.parse().unwrap_or(fallback),
        _ => fallback,
    }
}

fn str_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn build_url(base: &str, pairs: &[(&str, String)]) -> Result<Url, String> {
    let mut url = Url::parse(base).map_err(|e| e.to_string())?;
    {
        let mut query = url.query_pairs_mut();
        for (k, v) in pairs {
            query.append_pair(k, v);
        }
    }
    Ok(url)
}

fn common_pairs(device_id: &str) -> Vec<(&'static str, String)> {
    vec![
        ("access_token", String::new()),
        ("app_ver", APP_VER.to_string()),
        ("device_id", device_id.to_string()),
        ("device_brand", "Xiaomi".to_string()),
        ("platform", "tv".to_string()),
        ("device_name", "22081212C".to_string()),
        ("device_model", "22081212C".to_string()),
        ("build_device", "star2qltechn".to_string()),
        ("build_product", "22081212C".to_string()),
        ("device_gpu", "Adreno (TM) 640".to_string()),
        ("activity_rect", "{}".to_string()),
        ("channel", CHANNEL.to_string()),
        ("client_id", CLIENT_ID.to_string()),
        ("scope", "netdisk".to_string()),
    ]
}

/// 第一步：取二维码。
pub fn create(device_id: Option<String>) -> Result<UcTvSession, String> {
    let device_id = device_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(new_device_id);
    let rid = req_id();
    let mut pairs = common_pairs(&device_id);
    pairs.extend([
        ("req_id", rid.clone()),
        ("auth_type", "code".to_string()),
        ("qrcode", "1".to_string()),
        ("qr_width", "460".to_string()),
        ("qr_height", "460".to_string()),
    ]);
    let url = build_url(AUTHORIZE_URL, &pairs)?;
    let text = client()
        .get(url)
        .headers(headers("GET", "/oauth/authorize"))
        .send()
        .map_err(|e| format!("UC TV 取码请求失败：{e}"))?
        .text()
        .map_err(|e| format!("UC TV 取码响应读取失败：{e}"))?;
    let json: Value =
        serde_json::from_str(&text).map_err(|e| format!("UC TV 取码响应不是 JSON：{e}"))?;
    let status = int_of(json.get("status"), -1);
    let qr = str_of(json.get("qr_data")).replace(['\r', '\n'], "");
    let query_token = str_of(json.get("query_token"));
    if status != 0 || qr.is_empty() || query_token.is_empty() {
        let info = str_of(json.get("error_info"));
        return Err(format!(
            "UC TV 取码失败：{}",
            if info.is_empty() {
                "响应异常".to_string()
            } else {
                info
            }
        ));
    }
    Ok(UcTvSession {
        req_id: rid,
        query_token,
        device_id,
        image_data_url: format!("data:image/png;base64,{qr}"),
    })
}

/// 第二步：轮询授权状态。
pub fn poll(req_id: &str, query_token: &str, device_id: &str) -> Result<UcTvPoll, String> {
    let mut pairs = common_pairs(device_id);
    pairs.extend([
        ("req_id", req_id.to_string()),
        ("query_token", query_token.to_string()),
    ]);
    let url = build_url(CODE_URL, &pairs)?;
    let text = client()
        .get(url)
        .headers(headers("GET", "/oauth/code"))
        .send()
        .map_err(|e| format!("UC TV 轮询请求失败：{e}"))?
        .text()
        .map_err(|e| format!("UC TV 轮询响应读取失败：{e}"))?;
    let json: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => {
            return Ok(UcTvPoll {
                state: "error".into(),
                code: None,
                hint: Some("UC TV 轮询失败".into()),
            })
        }
    };
    let status = int_of(json.get("status"), -1);
    let code = str_of(json.get("code"));
    if status == 0 && !code.is_empty() {
        return Ok(UcTvPoll {
            state: "ok".into(),
            code: Some(code),
            hint: None,
        });
    }
    let errno = int_of(json.get("errno"), 0);
    let info = str_of(json.get("error_info"));
    if errno == 11003 || info.contains("未确认") {
        return Ok(UcTvPoll {
            state: "wait".into(),
            code: None,
            hint: None,
        });
    }
    if info.contains("过期") || info.contains("失效") {
        return Ok(UcTvPoll {
            state: "expired".into(),
            code: None,
            hint: Some(if info.is_empty() {
                "二维码已过期，请刷新".into()
            } else {
                info
            }),
        });
    }
    Ok(UcTvPoll {
        state: "error".into(),
        code: None,
        hint: Some(if info.is_empty() {
            format!("轮询异常（status={status}）")
        } else {
            info
        }),
    })
}

/// 第三步：用授权码兑换 token（响应体原样保存）。
pub fn exchange(req_id: &str, device_id: &str, code: &str) -> Result<UcTvExchange, String> {
    let body = serde_json::json!({
        "req_id": req_id,
        "app_ver": APP_VER,
        "device_id": device_id,
        "device_brand": "Xiaomi",
        "platform": "tv",
        "device_name": "22081212C",
        "device_model": "22081212C",
        "build_device": "star2qltechn",
        "build_product": "22081212C",
        "device_gpu": "Adreno (TM) 640",
        "activity_rect": "%7B%7D",
        "channel": CHANNEL,
        "code": code,
    });
    let res = client()
        .post(EXCHANGE_URL)
        .header(CONTENT_TYPE, "application/json; charset=utf-8")
        .body(body.to_string())
        .send()
        .map_err(|e| format!("UC TV 兑换请求失败：{e}"))?;
    let status = res.status();
    let text = res
        .text()
        .map_err(|e| format!("UC TV 兑换响应读取失败：{e}"))?;
    let parsed: Option<Value> = serde_json::from_str(&text).ok();
    let data = parsed.as_ref().and_then(|v| v.get("data"));
    let access = str_of(data.and_then(|d| d.get("access_token")));
    let refresh = str_of(data.and_then(|d| d.get("refresh_token")));
    if !access.is_empty() && !refresh.is_empty() {
        return Ok(UcTvExchange {
            ok: true,
            token: Some(text),
            hint: None,
        });
    }
    let info = str_of(data.and_then(|d| d.get("error_info")));
    let hint = if !info.is_empty() {
        info
    } else {
        str_of(parsed.as_ref().and_then(|v| v.get("message")))
    };
    Ok(UcTvExchange {
        ok: false,
        token: None,
        hint: Some(if hint.is_empty() {
            format!("HTTP {}", status.as_u16())
        } else {
            hint
        }),
    })
}
