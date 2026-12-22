//! 迅雷云盘登录（对齐上游 `services/torrent/xunlei_cloud.dart`）。
//! 只保存 access/refresh token 与设备指纹，不保存账号密码；支持账号密码 → 短信验证 →
//! 刷新令牌三条路径，令牌与设备号落进 AppState.xunleiAccount。

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use serde_json::{json, Value};
use crate::{models::XunleiAccount, state::StateStore};

const API_BASE: &str = "https://api-pan.xunlei.com/drive/v1";
const USER_BASE: &str = "https://xluser-ssl.xunlei.com/v1";
const CORE_LOGIN_URL: &str = "https://xluser-ssl.xunlei.com/xluser.core.login/v3/login";
const SEND_SMS_URL: &str = "https://xluser-ssl.xunlei.com/xluser.core.login/v3/sendsms";
const SMS_LOGIN_URL: &str = "https://xluser-ssl.xunlei.com/xluser.core.login/v3/smslogin";

const CLIENT_ID: &str = "Xp6vsxz_7IYVw2BB";
const CLIENT_SECRET: &str = "Xp6vsy4tN9toTVdMSpomVdXpRmES";
const CLIENT_VERSION: &str = "8.31.0.9726";
const PACKAGE_NAME: &str = "com.xunlei.downloadprovider";
const APP_ID: &str = "40";
const APP_KEY: &str = "34a062aaa22f906fca4fefe9fb3a3021";
const LOGIN_CLIENT_VERSION: &str = "25.0.5.25";
const LOGIN_SDK_VERSION: &str = "513006";
const LOGIN_UA: &str = "android-ok-http-client/xl-acc-sdk/version-5.1.3.513006";
const SMS_CLIENT_VERSION: &str = "8.31.0.9726";
const SMS_SDK_VERSION: &str = "231500";
const SMS_UA: &str = "android-ok-http-client/xl-acc-sdk/version-5.0.12.512000";
const USER_UA: &str = "ANDROID-com.xunlei.downloadprovider/8.31.0.9726 netWorkType/5G \
    appid/40 deviceName/Xiaomi_M2004j7ac deviceModel/M2004J7AC \
    OSVersion/12 protocolVersion/301 platformVersion/10 sdkVersion/512000 \
    Oauth2Client/0.9 (Linux 4_14_186-perf-gddfs8vbb238b) (JAVA 0)";

const CAPTCHA_SALTS: [&str; 10] = [
    "9uJNVj/wLmdwKrJaVj/omlQ",
    "Oz64Lp0GigmChHMf/6TNfxx7O9PyopcczMsnf",
    "Eb+L7Ce+Ej48u",
    "jKY0",
    "ASr0zCl6v8W4aidjPK5KHd1Lq3t+vBFf41dqv5+fnOd",
    "wQlozdg6r1qxh0eRmt3QgNXOvSZO6q/GXK",
    "gmirk+ciAvIgA/cxUUCema47jr/YToixTT+Q6O",
    "5IiCoM9B1/788ntB",
    "P07JH0h6qoM6TSUAK2aL9T5s2QBVeY9JWvalf",
    "+oK0AN",
];

static RANDOM_COUNTER: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn random_hex(len: usize) -> String {
    let n = now_ms() as u64
        ^ ((std::process::id() as u64) << 32)
        ^ RANDOM_COUNTER.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x9E3779B97F4A7C15);
    let mut out = String::new();
    let mut x = n;
    for i in 0..len {
        if i % 8 == 0 {
            x = x.rotate_left(17).wrapping_mul(0xBF58476D1CE4E5B9) ^ (i as u64 + 0x9E3779B9);
        }
        out.push(char::from_digit(((x >> ((i % 8) * 4)) & 0xf) as u32, 16).unwrap_or('0'));
    }
    out
}

fn text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn md5_hex(input: &str) -> String {
    format!("{:x}", md5::compute(input.as_bytes()))
}

/// 标准 SHA-1（只依赖标准库，避免为设备签名再引一个 crate）。
fn sha1_hex(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut msg = bytes.to_vec();
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = [
        0x67452301u32,
        0xEFCDAB89u32,
        0x98BADCFEu32,
        0x10325476u32,
        0xC3D2E1F0u32,
    ];
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

fn device_sign(device_id: &str) -> String {
    let base = format!("{}{}{}{}", device_id, PACKAGE_NAME, APP_ID, APP_KEY);
    format!("div101.{}{}", device_id, md5_hex(&sha1_hex(&base)))
}

fn captcha_sign(device_id: &str) -> (String, String) {
    let timestamp = now_ms().to_string();
    let mut value = format!("{}{}{}{}{}", CLIENT_ID, CLIENT_VERSION, PACKAGE_NAME, device_id, timestamp);
    for salt in CAPTCHA_SALTS {
        value = md5_hex(&format!("{}{}", value, salt));
    }
    (timestamp, format!("1.{}", value))
}

fn login_meta(username: &str) -> Value {
    let name = username.trim();
    if name.contains('@') && name.contains('.') {
        json!({"email": name})
    } else if name.len() >= 11 && name.len() <= 18 && name.chars().all(|c| c.is_ascii_digit()) {
        json!({"phone_number": name})
    } else {
        json!({"username": name})
    }
}

fn parse_review_url(url: &str) -> (String, String) {
    let raw = url.trim();
    let query = match raw.split_once('?') {
        Some((_, q)) => q.split('#').next().unwrap_or(""),
        None => return (String::new(), String::new()),
    };
    let mut credit_key = String::new();
    let mut token = String::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let key = percent_encoding::percent_decode_str(k).decode_utf8_lossy().to_string();
        let val = percent_encoding::percent_decode_str(v).decode_utf8_lossy().to_string();
        if key == "creditkey" || key == "creditKey" {
            credit_key = val;
        } else if key == "token" {
            token = val;
        }
    }
    (credit_key, token)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginStep {
    pub need_sms: bool,
    pub credit_key: String,
    pub sms_token: String,
    pub review_url: String,
    pub session_id: String,
    pub nick_name: String,
    pub user_id: String,
    pub message: String,
    pub success: bool,
}

impl LoginStep {
    fn message_only(msg: impl Into<String>) -> Self {
        Self {
            need_sms: false,
            credit_key: String::new(),
            sms_token: String::new(),
            review_url: String::new(),
            session_id: String::new(),
            nick_name: String::new(),
            user_id: String::new(),
            message: msg.into(),
            success: false,
        }
    }
}

fn parse_login_response(json: &Value) -> LoginStep {
    let error = text(json.get("error"));
    let error_code = text(json.get("errorCode").or_else(|| json.get("error_code")));
    let verify_type = text(json.get("verifyType"));
    let review_url = text(json.get("reviewurl").or_else(|| json.get("reviewUrl")));
    let (credit_from_url, token_from_url) = parse_review_url(&review_url);
    if error == "success" || error_code == "0" {
        return LoginStep {
            need_sms: false,
            credit_key: credit_from_url,
            sms_token: token_from_url,
            review_url,
            session_id: text(json.get("sessionID").or_else(|| json.get("sessionId"))),
            nick_name: text(json.get("nickName")),
            user_id: text(json.get("userID").or_else(|| json.get("user_id"))),
            message: "登录成功".into(),
            success: true,
        };
    }
    let need_sms = error == "review_panel" || error_code == "1007" || !verify_type.is_empty();
    let message = {
        let desc = text(json.get("errorDesc").or_else(|| json.get("error_description")));
        if desc.is_empty() {
            if need_sms { "账号密码登录需要安全验证".into() } else { "登录失败".into() }
        } else {
            desc
        }
    };
    LoginStep {
        need_sms,
        credit_key: credit_from_url,
        sms_token: token_from_url,
        review_url,
        session_id: String::new(),
        nick_name: String::new(),
        user_id: text(json.get("userID").or_else(|| json.get("user_id"))),
        message,
        success: false,
    }
}

fn login_body(device_id: &str, peer_id: &str, version: &str, sdk: &str, credit_key: &str) -> Value {
    json!({
        "protocolVersion": "301",
        "sequenceNo": format!("{}", 10000000 + (now_ms() % 90000000)),
        "platformVersion": "10",
        "isCompressed": "0",
        "appid": APP_ID,
        "clientVersion": version,
        "peerID": peer_id,
        "appName": format!("ANDROID-{}", PACKAGE_NAME),
        "sdkVersion": sdk,
        "devicesign": device_sign(device_id),
        "netWorkType": "WIFI",
        "providerName": "NONE",
        "deviceModel": "M2004J7AC",
        "deviceName": "Xiaomi_M2004j7ac",
        "OSVersion": "12",
        "creditkey": credit_key,
        "hl": "zh-CN",
    })
}

fn base_headers(device_id: &str) -> reqwest::header::HeaderMap {
    let mut headers = reqwest::header::HeaderMap::new();
    for (name, value) in [
        ("User-Agent", USER_UA),
        ("Accept", "application/json;charset=UTF-8"),
        ("X-Client-Id", CLIENT_ID),
        ("X-Client-Version", CLIENT_VERSION),
    ] {
        if let (Ok(k), Ok(v)) = (
            reqwest::header::HeaderName::from_bytes(name.as_bytes()),
            reqwest::header::HeaderValue::from_str(value),
        ) {
            headers.insert(k, v);
        }
    }
    if let (Ok(k), Ok(v)) = (
        reqwest::header::HeaderName::from_bytes(b"X-Device-Id"),
        reqwest::header::HeaderValue::from_str(device_id),
    ) {
        headers.insert(k, v);
    }
    headers
}

fn api_error(json: &Value) -> Option<String> {
    let error = text(json.get("error"));
    if !error.is_empty() && error != "success" {
        let desc = text(json.get("error_description").or_else(|| json.get("errorDesc")));
        return Some(if desc.is_empty() { error } else { desc });
    }
    let code = text(json.get("error_code").or_else(|| json.get("errorCode")));
    if !code.is_empty() && code != "0" {
        let desc = text(json.get("error_description").or_else(|| json.get("errorDesc")));
        return Some(if desc.is_empty() { format!("迅雷接口错误码 {}", code) } else { desc });
    }
    None
}

async fn post_json(url: &str, headers: &reqwest::header::HeaderMap, body: &Value) -> Result<Value, String> {
    let client = crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .post(url)
        .headers(headers.clone())
        .json(body)
        .send()
        .await
        .map_err(|e| format!("迅雷接口请求失败：{}", e))?;
    let status = response.status();
    let raw = response.text().await.map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&raw)
        .map_err(|_| format!("迅雷接口返回异常（HTTP {}）", status.as_u16()))?;
    Ok(value)
}

async fn ensure_device(store: &StateStore) -> (String, String) {
    let account = store.snapshot().xunlei_account;
    if !account.device_id.trim().is_empty() && !account.peer_id.trim().is_empty() {
        return (account.device_id, account.peer_id);
    }
    let device_id = if account.device_id.trim().is_empty() {
        random_hex(32)
    } else {
        account.device_id.clone()
    };
    let peer_id = if account.peer_id.trim().is_empty() {
        random_hex(32)
    } else {
        account.peer_id.clone()
    };
    let _ = store.mutate(|s| {
        s.xunlei_account.device_id = device_id.clone();
        s.xunlei_account.peer_id = peer_id.clone();
    });
    (device_id, peer_id)
}

fn jwt_sub(token: &str) -> String {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 {
        return String::new();
    }
    let decoded = base64::Engine::decode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, parts[1])
        .or_else(|_| base64::Engine::decode(&base64::engine::general_purpose::URL_SAFE, parts[1]));
    if let Ok(bytes) = decoded {
        if let Ok(v) = serde_json::from_slice::<Value>(&bytes) {
            return text(v.get("sub"));
        }
    }
    String::new()
}

async fn init_captcha(
    _account: &XunleiAccount,
    device_id: &str,
    username: &str,
    user_id: &str,
    action: &str,
) -> String {
    let (timestamp, sign) = captcha_sign(device_id);
    let mut meta = login_meta(username);
    if let Value::Object(ref mut map) = meta {
        map.insert("client_version".into(), json!(CLIENT_VERSION));
        map.insert("package_name".into(), json!(PACKAGE_NAME));
        map.insert("timestamp".into(), json!(timestamp));
        map.insert("captcha_sign".into(), json!(sign));
        if !user_id.trim().is_empty() {
            map.insert("user_id".into(), json!(user_id));
        }
    }
    let body = json!({
        "action": action,
        "captcha_token": "",
        "client_id": CLIENT_ID,
        "device_id": device_id,
        "meta": meta,
        "redirect_uri": "xlaccsdk01://xunlei.com/callback?state=harbor",
    });
    match post_json(
        &format!("{}/shield/captcha/init", USER_BASE),
        &base_headers(device_id),
        &body,
    )
    .await
    {
        Ok(v) => text(v.get("captcha_token")),
        Err(_) => String::new(),
    }
}

async fn fill_nickname(store: &StateStore, device_id: &str, access_token: &str) {
    if access_token.is_empty() {
        return;
    }
    let mut headers = base_headers(device_id);
    if let (Ok(k), Ok(v)) = (
        reqwest::header::HeaderName::from_bytes(b"Authorization"),
        reqwest::header::HeaderValue::from_str(&format!("Bearer {}", access_token)),
    ) {
        headers.insert(k, v);
    }
    if let Ok(client) = crate::services::proxy::client_builder().timeout(Duration::from_secs(8)).build() {
        if let Ok(response) = client.get(format!("{}/user/me", USER_BASE)).headers(headers).send().await {
            if let Ok(v) = response.json::<Value>().await {
                let name = text(v.get("nickname").or_else(|| v.get("nickName")));
                if !name.is_empty() {
                    let _ = store.mutate(|s| s.xunlei_account.nick_name = name.clone());
                }
            }
        }
    }
}

fn token_from_json(json: &Value, fallback_user: &str, device: (String, String), nick: &str, enabled: bool) -> Result<XunleiAccount, String> {
    if let Some(msg) = api_error(json) {
        return Err(msg);
    }
    let access = text(json.get("access_token").or_else(|| json.get("accessToken")));
    let refresh = text(json.get("refresh_token").or_else(|| json.get("refreshToken")));
    if access.is_empty() || refresh.is_empty() {
        return Err("迅雷未返回令牌，请检查账号或稍后重试".into());
    }
    let expires = text(json.get("expires_in"))
        .parse::<i64>()
        .unwrap_or(0);
    let user_id = {
        let id = text(json.get("sub"));
        if id.is_empty() { jwt_sub(&access) } else { id }
    };
    Ok(XunleiAccount {
        access_token: access,
        refresh_token: refresh,
        token_type: {
            let t = text(json.get("token_type"));
            if t.is_empty() { "Bearer".into() } else { t }
        },
        expires_at: if expires > 0 { now_ms() + expires * 1000 } else { 0 },
        user_id: if user_id.is_empty() { fallback_user.to_string() } else { user_id },
        nick_name: nick.to_string(),
        device_id: device.0,
        peer_id: device.1,
        enabled,
    })
}

async fn finish_login(
    store: &StateStore,
    step: &LoginStep,
    username: &str,
    device: (String, String),
) -> Result<XunleiAccount, String> {
    let captcha = init_captcha(
        &store.snapshot().xunlei_account,
        &device.0,
        username,
        &step.user_id,
        "POST:/v1/auth/signin/token",
    )
    .await;
    let mut headers = base_headers(&device.0);
    if !captcha.is_empty() {
        if let (Ok(k), Ok(v)) = (
            reqwest::header::HeaderName::from_bytes(b"X-Captcha-Token"),
            reqwest::header::HeaderValue::from_str(&captcha),
        ) {
            headers.insert(k, v);
        }
    }
    let body = json!({
        "client_id": CLIENT_ID,
        "client_secret": CLIENT_SECRET,
        "provider": "access_end_point_token",
        "signin_token": step.session_id,
    });
    let reply = post_json(
        &format!("{}/auth/signin/token?client_id={}", USER_BASE, CLIENT_ID),
        &headers,
        &body,
    )
    .await?;
    let account = token_from_json(&reply, username, device.clone(), &step.nick_name, true)?;
    let _ = store.mutate(|s| s.xunlei_account = account.clone());
    fill_nickname(store, &device.0, &account.access_token).await;
    Ok(store.snapshot().xunlei_account)
}

pub async fn login_password(store: StateStore, username: String, password: String) -> Result<LoginStep, String> {
    let name = username.trim().to_string();
    if name.is_empty() || password.is_empty() {
        return Err("请填写迅雷账号和密码".into());
    }
    let device = ensure_device(&store).await;
    let mut body = login_body(&device.0, &device.1, LOGIN_CLIENT_VERSION, LOGIN_SDK_VERSION, "");
    if let Value::Object(ref mut map) = body {
        map.insert("userName".into(), json!(name));
        map.insert("passWord".into(), json!(password));
        map.insert("verifyKey".into(), json!(""));
        map.insert("verifyCode".into(), json!(""));
        map.insert("isMd5Pwd".into(), json!("0"));
    }
    let mut headers = reqwest::header::HeaderMap::new();
    if let (Ok(k), Ok(v)) = (
        reqwest::header::HeaderName::from_bytes(b"User-Agent"),
        reqwest::header::HeaderValue::from_str(LOGIN_UA),
    ) {
        headers.insert(k, v);
    }
    let reply = post_json(CORE_LOGIN_URL, &headers, &body).await?;
    let step = parse_login_response(&reply);
    if step.need_sms {
        return Ok(step);
    }
    if step.session_id.is_empty() {
        return Err(if step.message == "登录成功" || step.message.is_empty() {
            "登录响应缺少 sessionID，请重试一次".into()
        } else {
            step.message
        });
    }
    let account = finish_login(&store, &step, &name, device).await?;
    let mut result = step;
    result.success = account.logged_in();
    result.nick_name = account.nick_name.clone();
    result.user_id = account.user_id.clone();
    result.message = format!("登录成功：{}", account.nick_name);
    Ok(result)
}

pub async fn send_sms(store: StateStore, mobile: String) -> Result<LoginStep, String> {
    let phone = mobile.trim().to_string();
    if phone.is_empty() {
        return Err("请填写手机号".into());
    }
    let device = ensure_device(&store).await;
    let mut body = login_body(&device.0, &device.1, SMS_CLIENT_VERSION, SMS_SDK_VERSION, "");
    if let Value::Object(ref mut map) = body {
        map.insert("mobile".into(), json!(phone));
        map.insert("register".into(), json!("0"));
    }
    let mut headers = reqwest::header::HeaderMap::new();
    if let (Ok(k), Ok(v)) = (
        reqwest::header::HeaderName::from_bytes(b"User-Agent"),
        reqwest::header::HeaderValue::from_str(SMS_UA),
    ) {
        headers.insert(k, v);
    }
    let reply = post_json(SEND_SMS_URL, &headers, &body).await?;
    let credit_key = text(reply.get("creditkey").or_else(|| reply.get("creditKey")));
    let sms_token = text(reply.get("token"));
    if credit_key.is_empty() {
        let msg = text(reply.get("errorDesc").or_else(|| reply.get("error_description")));
        return Err(if msg.is_empty() { "短信发送失败，请重试".into() } else { msg });
    }
    let mut step = LoginStep::message_only(if sms_token.is_empty() { "验证码已发送" } else { "验证码已发送" });
    step.need_sms = true;
    step.credit_key = credit_key;
    step.sms_token = sms_token;
    Ok(step)
}

pub async fn login_sms(
    store: StateStore,
    mobile: String,
    code: String,
    credit_key: String,
    sms_token: String,
) -> Result<XunleiAccount, String> {
    let phone = mobile.trim().to_string();
    let sms_code = code.trim().to_string();
    if phone.is_empty() || sms_code.is_empty() {
        return Err("请填写手机号和短信验证码".into());
    }
    let device = ensure_device(&store).await;
    let mut body = login_body(&device.0, &device.1, SMS_CLIENT_VERSION, SMS_SDK_VERSION, &credit_key);
    if let Value::Object(ref mut map) = body {
        map.insert("mobile".into(), json!(phone));
        map.insert("smsCode".into(), json!(sms_code));
        map.insert("token".into(), json!(sms_token));
        map.insert("register".into(), json!("0"));
    }
    let mut headers = reqwest::header::HeaderMap::new();
    if let (Ok(k), Ok(v)) = (
        reqwest::header::HeaderName::from_bytes(b"User-Agent"),
        reqwest::header::HeaderValue::from_str(SMS_UA),
    ) {
        headers.insert(k, v);
    }
    let reply = post_json(SMS_LOGIN_URL, &headers, &body).await?;
    let step = parse_login_response(&reply);
    if step.session_id.is_empty() {
        return Err(step.message);
    }
    finish_login(&store, &step, &phone, device).await
}

pub async fn login_refresh(store: StateStore, refresh_token: String) -> Result<XunleiAccount, String> {
    let token = refresh_token.trim().to_string();
    if token.is_empty() {
        return Err("请填写 refresh_token".into());
    }
    let device = ensure_device(&store).await;
    let body = json!({
        "grant_type": "refresh_token",
        "refresh_token": token,
        "client_id": CLIENT_ID,
        "client_secret": CLIENT_SECRET,
    });
    let reply = post_json(
        &format!("{}/auth/token", USER_BASE),
        &base_headers(&device.0),
        &body,
    )
    .await
    .map_err(|e| format!("刷新令牌无效：{}", e))?;
    let account = token_from_json(&reply, "", device.clone(), "", true)
        .map_err(|e| format!("刷新令牌无效：{}", e))?;
    let _ = store.mutate(|s| s.xunlei_account = account.clone());
    fill_nickname(&store, &device.0, &account.access_token).await;
    Ok(store.snapshot().xunlei_account)
}

pub fn logout(store: &StateStore) -> XunleiAccount {
    let keep = store.snapshot().xunlei_account;
    let next = XunleiAccount {
        device_id: keep.device_id,
        peer_id: keep.peer_id,
        enabled: keep.enabled,
        ..Default::default()
    };
    let _ = store.mutate(|s| s.xunlei_account = next.clone());
    next
}

pub fn set_enabled(store: &StateStore, enabled: bool) -> XunleiAccount {
    let _ = store.mutate(|s| {
        s.xunlei_account.enabled = enabled;
        s.settings.magnet_prefer_thunder = enabled;
    });
    store.snapshot().xunlei_account
}

// ---------- 磁力提交迅雷云盘离线下载（对齐上游 xunlei_cloud.dart::openMagnet） ----------

const DOWNLOAD_UA: &str =
    "Dalvik/2.1.0 (Linux; U; Android 12; M2004J7AC Build/SP1A.210812.016)";

#[derive(Clone, Debug, serde::Serialize)]
pub struct CloudPlay {
    pub url: String,
    pub title: String,
    pub file_name: String,
    pub info_hash: String,
    pub headers: std::collections::HashMap<String, String>,
}

#[derive(Clone, Debug)]
struct CloudFile {
    id: String,
    name: String,
    size: u64,
    kind: String,
    web_content_link: String,
    media_urls: Vec<String>,
}

impl CloudFile {
    fn from_json(json: &Value) -> Self {
        let mut media_urls = Vec::new();
        if let Some(medias) = json.get("medias").and_then(|v| v.as_array()) {
            for item in medias {
                if let Some(url) = item.get("link").and_then(|l| l.get("url")).and_then(|u| u.as_str()) {
                    let url = url.trim();
                    if !url.is_empty() {
                        media_urls.push(url.to_string());
                    }
                }
            }
        }
        Self {
            id: text(json.get("id")),
            name: text(json.get("name")),
            size: text(json.get("size")).parse().unwrap_or(0),
            kind: text(json.get("kind")),
            web_content_link: text(json.get("web_content_link")),
            media_urls,
        }
    }

    fn is_folder(&self) -> bool {
        self.kind == "drive#folder"
    }
}

/// 按片名线索优先、其次最大视频挑正片（对齐上游 `_pickCloudVideo`）。
fn pick_cloud_video(files: &[CloudFile], prefer_name: &str) -> Option<CloudFile> {
    let mut videos: Vec<&CloudFile> = files
        .iter()
        .filter(|f| !f.is_folder() && f.size > 0 && crate::services::local_media::is_video_file(&f.name))
        .collect();
    if videos.is_empty() {
        return None;
    }
    let hint = stem_key(prefer_name);
    if !hint.is_empty() {
        for file in &videos {
            let key = stem_key(&file.name);
            if !key.is_empty() && (key.contains(&hint) || hint.contains(&key)) {
                return Some((*file).clone());
            }
        }
    }
    videos.sort_by(|a, b| b.size.cmp(&a.size));
    videos.first().map(|f| (*f).clone())
}

fn stem_key(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let stem = lower
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(lower.as_str());
    stem.chars()
        .filter(|c| c.is_alphanumeric() || c.is_alphabetic())
        .collect()
}

async fn cloud_api(
    client: &reqwest::Client,
    headers: &reqwest::header::HeaderMap,
    method: reqwest::Method,
    path: &str,
    query: &[(&str, &str)],
    body: Option<Value>,
) -> Result<Value, String> {
    let url = format!("{}{}", API_BASE, path);
    let mut req = client.request(method, url).headers(headers.clone()).query(query);
    if let Some(body) = body {
        req = req.json(&body);
    }
    let response = req.send().await.map_err(|e| format!("迅雷云盘请求失败：{}", e))?;
    let status = response.status();
    let raw = response.text().await.map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&raw)
        .map_err(|_| format!("迅雷云盘返回异常（HTTP {}）", status.as_u16()))?;
    if let Some(err) = api_error(&value) {
        let code = text(value.get("error_code").or_else(|| value.get("errorCode")));
        if code == "9" {
            return Err("迅雷云盘触发安全验证（错误码 9），请稍后重试".into());
        }
        return Err(format!("迅雷云盘：{}", err));
    }
    Ok(value)
}

async fn cloud_file_by_id(
    client: &reqwest::Client,
    headers: &reqwest::header::HeaderMap,
    id: &str,
) -> Result<CloudFile, String> {
    let path = format!("/files/{}", id);
    let json = cloud_api(client, headers, reqwest::Method::GET, &path, &[], None).await?;
    let file = json.get("file").unwrap_or(&json);
    Ok(CloudFile::from_json(file))
}

async fn collect_cloud_videos(
    client: &reqwest::Client,
    headers: &reqwest::header::HeaderMap,
    folder_id: &str,
    depth: u8,
    out: &mut Vec<CloudFile>,
) -> Result<(), String> {
    if depth > 3 || out.len() >= 200 {
        return Ok(());
    }
    let filter = r#"{"phase":{"eq":"PHASE_TYPE_COMPLETE"},"trashed":{"eq":false}}"#;
    let query = [
        ("space", ""),
        ("__type", "drive"),
        ("refresh", "true"),
        ("__sync", "true"),
        ("parent_id", folder_id),
        ("with_audit", "true"),
        ("limit", "100"),
        ("filters", filter),
    ];
    let listed = cloud_api(client, headers, reqwest::Method::GET, "/files", &query, None).await?;
    if let Some(files) = listed.get("files").and_then(|v| v.as_array()) {
        for item in files {
            let file = CloudFile::from_json(item);
            if file.id.is_empty() {
                continue;
            }
            if file.is_folder() {
                Box::pin(collect_cloud_videos(client, headers, &file.id, depth + 1, out)).await?;
            } else if file.size > 0 && crate::services::local_media::is_video_file(&file.name) {
                out.push(file);
            }
        }
    }
    Ok(())
}

/// 磁力链接提交到迅雷云盘并等待云端完成，返回可直接播放的地址与请求头。
pub async fn open_magnet(
    store: &StateStore,
    magnet: &str,
    title: &str,
) -> Result<CloudPlay, String> {
    let account = store.snapshot().xunlei_account;
    if !account.enabled || account.access_token.trim().is_empty() {
        return Err("迅雷云盘未登录或已关闭".into());
    }
    let uri = magnet.trim();
    if !uri.to_ascii_lowercase().starts_with("magnet:") {
        return Err("不是有效的磁力链接".into());
    }
    let device = ensure_device(store).await;
    let client = crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|e| e.to_string())?;
    let mut headers = base_headers(&device.0);
    if let (Ok(k), Ok(v)) = (
        reqwest::header::HeaderName::from_bytes(b"Authorization"),
        reqwest::header::HeaderValue::from_str(&format!("{} {}", account.token_type, account.access_token)),
    ) {
        headers.insert(k, v);
    }

    let add = cloud_api(
        &client,
        &headers,
        reqwest::Method::POST,
        "/files",
        &[],
        Some(json!({
            "kind": "drive#file",
            "name": "",
            "parent_id": "",
            "upload_type": "UPLOAD_TYPE_URL",
            "url": { "url": uri },
        })),
    )
    .await?;
    let task_id = text(add.get("task").and_then(|t| t.get("id")));
    if task_id.is_empty() {
        return Err(format!("迅雷云盘未返回任务：{}", api_error(&add).unwrap_or_default()));
    }

    let mut task = add.get("task").cloned().unwrap_or(Value::Null);
    let deadline = std::time::Instant::now() + Duration::from_secs(180);
    loop {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let listed = cloud_api(
            &client,
            &headers,
            reqwest::Method::GET,
            "/tasks",
            &[("type", "offline"), ("limit", "10000")],
            None,
        )
        .await?;
        if let Some(tasks) = listed.get("tasks").and_then(|v| v.as_array()) {
            for item in tasks {
                if text(item.get("id")) == task_id {
                    task = item.clone();
                    break;
                }
            }
        }
        let phase = text(task.get("phase"));
        if phase == "PHASE_TYPE_ERROR" {
            return Err(format!("迅雷云盘任务失败：{}", text(task.get("message"))));
        }
        if phase == "PHASE_TYPE_COMPLETE" {
            break;
        }
        if std::time::Instant::now() >= deadline {
            return Err("迅雷云盘离线下载超时（任务仍在云端继续）".into());
        }
    }

    let file_id = text(task.get("file_id"));
    if file_id.is_empty() {
        return Err("迅雷云盘任务完成但没有文件信息".into());
    }
    let file = cloud_file_by_id(&client, &headers, &file_id).await?;
    let mut videos = Vec::new();
    if file.is_folder() {
        collect_cloud_videos(&client, &headers, &file.id, 0, &mut videos).await?;
    } else {
        videos.push(file);
    }
    let picked = pick_cloud_video(&videos, title)
        .ok_or_else(|| "迅雷云盘里没有找到视频文件".to_string())?;
    let detail = if picked.web_content_link.is_empty() {
        cloud_file_by_id(&client, &headers, &picked.id).await?
    } else {
        picked.clone()
    };
    let mut url = detail.web_content_link.trim().to_string();
    if url.is_empty() {
        url = detail.media_urls.first().cloned().unwrap_or_default();
    }
    if url.is_empty() {
        return Err("迅雷云盘没有返回可播放地址（可能需要会员）".into());
    }
    let info_hash = crate::services::bt::parse_magnet(uri)
        .ok()
        .and_then(|info| info.info_hash)
        .unwrap_or_else(|| sha1_hex(uri));
    let mut req_headers = std::collections::HashMap::new();
    req_headers.insert("User-Agent".to_string(), DOWNLOAD_UA.to_string());
    Ok(CloudPlay {
        url,
        title: if title.trim().is_empty() {
            picked.name.clone()
        } else {
            title.trim().to_string()
        },
        file_name: picked.name,
        info_hash,
        headers: req_headers,
    })
}

#[cfg(test)]
mod cloud_play_tests {
    use super::{pick_cloud_video, stem_key, CloudFile};

    #[test]
    fn picks_video_by_name_hint_then_size() {
        let files = vec![
            CloudFile { id: "1".into(), name: "sample.mp4".into(), size: 100, kind: "drive#file".into(), web_content_link: "".into(), media_urls: vec![] },
            CloudFile { id: "2".into(), name: "庆余年.S01E01.4K.mkv".into(), size: 1000, kind: "drive#file".into(), web_content_link: "".into(), media_urls: vec![] },
            CloudFile { id: "3".into(), name: "封面.jpg".into(), size: 99999, kind: "drive#file".into(), web_content_link: "".into(), media_urls: vec![] },
        ];
        let picked = pick_cloud_video(&files, "庆余年").expect("should pick");
        assert_eq!(picked.id, "2");
        let largest = pick_cloud_video(&files, "").expect("should pick");
        assert_eq!(largest.id, "2");
        assert_eq!(stem_key("庆余年.S01E01.4K.mkv"), "庆余年s01e014k");
    }
}
