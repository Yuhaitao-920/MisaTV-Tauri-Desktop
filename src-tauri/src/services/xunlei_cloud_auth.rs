//! 迅雷云盘登录签名与账号状态（对齐上游
//! `services/torrent/xunlei_cloud.dart`）。
//!
//! 关键约束：
//! - 验证码签名链顺序固定：10 段盐，前一轮 md5 输出拼盐后再 md5，最终 `1.<hex>`；
//! - 设备签名 `div101.<deviceId><md5(sha1(deviceId+packageName+appId+appKey))>`；
//! - 登录方式三选一：密码 / 刷新 token / 短信验证码；账号标识自动判 email / phone / username；
//! - 只保存访问令牌、刷新令牌与过期时间，绝不保存明文密码或验证码；令牌过期前 60s 主动刷新。

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};


use serde_json::{json, Value};

pub const XUNLEI_CLIENT_ID: &str = "Xp6vsxz_7IYVw2BB";
pub const XUNLEI_CLIENT_VERSION: &str = "8.31.0.9726";
pub const XUNLEI_PACKAGE_NAME: &str = "com.xunlei.downloadprovider";
pub const XUNLEI_APP_ID: &str = "40";
pub const XUNLEI_APP_KEY: &str = "34a062aaa22f906fca4fefe9fb3a3021";
pub const XUNLEI_API_BASE: &str = "https://api-pan.xunlei.com/drive/v1";
pub const XUNLEI_USER_BASE: &str = "https://xluser-ssl.xunlei.com/v1";
pub const XUNLEI_CORE_LOGIN_URL: &str = "https://xluser-ssl.xunlei.com/xluser.core.login/v3/login";
pub const XUNLEI_SEND_SMS_URL: &str = "https://xluser-ssl.xunlei.com/xluser.core.login/v3/sendsms";
pub const XUNLEI_SMS_LOGIN_URL: &str = "https://xluser-ssl.xunlei.com/xluser.core.login/v3/smslogin";

pub const CAPTCHA_SALTS: &[&str] = &[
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

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

pub fn md5_hex(input: &str) -> String {
    format!("{:x}", md5::compute(input.as_bytes()))
}

/// 纯 Rust SHA-1（避免为单一签名引入新依赖）。
pub fn sha1_hex(input: &str) -> String {
    let bytes = input.as_bytes();
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut msg = bytes.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (idx, word) in chunk.chunks_exact(4).enumerate() {
            w[idx] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for j in 16..80 {
            w[j] = (w[j - 3] ^ w[j - 8] ^ w[j - 14] ^ w[j - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for j in 0..80 {
            let (f, k) = match j {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a.rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[j]);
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
    h.iter().map(|x| format!("{x:08x}")).collect()
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

pub fn random_device_id(salt: i64) -> String {
    let mut out = String::with_capacity(32);
    let mut state = (salt as u64) ^ 0x9E3779B97F4A7C15u64;
    for _ in 0..32 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push(char::from_digit((state % 16) as u32, 16).unwrap_or('0'));
    }
    out
}

pub fn device_sign(device_id: &str) -> String {
    let base = format!("{device_id}{XUNLEI_PACKAGE_NAME}{XUNLEI_APP_ID}{XUNLEI_APP_KEY}");
    format!("div101.{device_id}{}", md5_hex(&sha1_hex(&base)))
}

pub fn captcha_sign(device_id: &str, timestamp_ms: i64) -> (String, String) {
    let ts = timestamp_ms.to_string();
    let mut text = format!("{XUNLEI_CLIENT_ID}{XUNLEI_CLIENT_VERSION}{XUNLEI_PACKAGE_NAME}{device_id}{ts}");
    for salt in CAPTCHA_SALTS {
        text = md5_hex(&format!("{text}{salt}"));
    }
    (ts, format!("1.{text}"))
}

pub fn login_meta(username: &str) -> BTreeMap<String, String> {
    let value = username.trim();
    let mut meta = BTreeMap::new();
    let at = value.find('@');
    if let Some(at_pos) = at {
        let local = &value[..at_pos];
        let domain = &value[at_pos + 1..];
        if !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') {
            meta.insert("email".into(), value.to_string());
            return meta;
        }
    }
    if (11..=18).contains(&value.len()) && value.chars().all(|c| c.is_ascii_digit()) {
        meta.insert("phone_number".into(), value.to_string());
    } else {
        meta.insert("username".into(), value.to_string());
    }
    meta
}

pub fn action_of(method: &str, url: &str) -> String {
    let path = url.split('?').next().unwrap_or("");
    let path = path.split("://").nth(1).map(|rest| rest.find('/').map(|i| &rest[i..]).unwrap_or("")).unwrap_or(path);
    format!("{}:{}", method.to_ascii_uppercase(), path)
}

#[derive(Clone, Debug, Default)]
pub struct XunleiAccount {
    pub device_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at_ms: i64,
    pub user_id: String,
    pub nickname: String,
}

impl XunleiAccount {
    pub fn needs_refresh(&self, now_ms: i64) -> bool {
        self.access_token.is_empty() || now_ms >= self.expires_at_ms.saturating_sub(60_000)
    }

    pub fn apply_response(&mut self, resp: &Value, now_ms: i64) -> bool {
        let token = s(resp, "access_token");
        if token.is_empty() { return false; }
        self.access_token = token.to_string();
        let refresh = s(resp, "refresh_token");
        if !refresh.is_empty() { self.refresh_token = refresh.to_string(); }
        let expires_in = i(resp, "expires_in").max(0);
        self.expires_at_ms = now_ms.saturating_add(expires_in.saturating_mul(1000));
        self.user_id = s(resp, "user_id").to_string();
        self.nickname = s(resp, "nickname").to_string();
        true
    }

    pub fn safe_json(&self) -> Value {
        json!({
            "deviceId": self.device_id,
            "hasToken": !self.access_token.is_empty(),
            "hasRefreshToken": !self.refresh_token.is_empty(),
            "expiresAtMs": self.expires_at_ms,
            "userId": self.user_id,
            "nickname": self.nickname,
        })
    }
}

pub fn login_request(kind: &str, q: &Value) -> Value {
    let device_id = if s(q, "deviceId").is_empty() {
        random_device_id(i(q, "nowMs"))
    } else {
        s(q, "deviceId").to_string()
    };
    let (ts, sign) = captcha_sign(&device_id, i(q, "nowMs"));
    let mut body = BTreeMap::new();
    body.insert("client_id".into(), json!(XUNLEI_CLIENT_ID));
    body.insert("client_version".into(), json!(XUNLEI_CLIENT_VERSION));
    body.insert("device_id".into(), json!(device_id));
    body.insert("device_sign".into(), json!(device_sign(&device_id)));
    body.insert("captcha_time".into(), json!(ts));
    body.insert("captcha_sign".into(), json!(sign));
    match kind {
        "password" => {
            let username = s(q, "username");
            for (k, v) in login_meta(username) { body.insert(k, json!(v)); }
            body.insert("password".into(), json!(s(q, "password")));
        }
        "refreshToken" => {
            body.insert("refresh_token".into(), json!(s(q, "refreshToken")));
            body.insert("grant_type".into(), json!("refresh_token"));
        }
        "sms" => {
            body.insert("phone_number".into(), json!(s(q, "phoneNumber")));
            body.insert("verify_code".into(), json!(s(q, "verifyCode")));
        }
        _ => {}
    }
    let url = match kind {
        "sms" => XUNLEI_SMS_LOGIN_URL,
        _ => XUNLEI_CORE_LOGIN_URL,
    };
    json!({
        "url": url,
        "method": "POST",
        "action": action_of("POST", url),
        "body": body,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let now = i(q, "nowMs");
    let device_id = if s(q, "deviceId").is_empty() { random_device_id(now) } else { s(q, "deviceId").to_string() };
    match action {
        "randomDeviceId" => json!({ "deviceId": device_id }),
        "deviceSign" => json!({ "deviceSign": device_sign(s(q, "deviceId")) }),
        "captchaSign" => {
            let (ts, sign) = captcha_sign(s(q, "deviceId"), now);
            json!({ "timestamp": ts, "sign": sign })
        }
        "v368LoginMeta" => json!(super::v368_production_algorithm_batch_ops::xunlei_login_meta(s(q, "username"))),
        "v368ReviewUrl" => json!(super::v368_production_algorithm_batch_ops::parse_xunlei_review_url(s(q, "url"))),
        "v368JwtSub" => json!({ "sub": super::v368_production_algorithm_batch_ops::xunlei_jwt_sub(s(q, "token")) }),
        "v368DeviceSign" => json!({ "deviceSign": super::v368_production_algorithm_batch_ops::xunlei_device_sign(s(q, "deviceId")) }),
        "v368LoginResponse" => json!(super::v368_production_algorithm_batch_ops::parse_xunlei_login_response(
            q.get("json").unwrap_or(&json!({})),
        )),
        "loginMeta" => json!(login_meta(s(q, "username"))),
        "actionOf" => json!({ "action": action_of(s(q, "method"), s(q, "url")) }),
        "loginWithPassword" => login_request("password", q),
        "loginWithRefreshToken" => login_request("refreshToken", q),
        "loginWithSms" => login_request("sms", q),
        "applyLoginResponse" => {
            let mut acc = XunleiAccount {
                device_id: device_id.clone(),
                ..Default::default()
            };
            if acc.apply_response(q.get("response").unwrap_or(&json!({})), now) {
                acc.safe_json()
            } else {
                json!({ "error": "登录响应缺少 access_token" })
            }
        }
        "needsRefresh" => json!({ "refresh": XunleiAccount {
            device_id,
            access_token: s(q, "accessToken").to_string(),
            refresh_token: s(q, "refreshToken").to_string(),
            expires_at_ms: i(q, "expiresAtMs"),
            ..Default::default()
        }.needs_refresh(now) }),
        _ => json!({ "error": "unknown xunlei_cloud_auth action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_and_md5_known_vectors() {
        assert_eq!(sha1_hex("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(md5_hex("abc"), "900150983cd24fb0d6963f7d28e17f72");
    }

    #[test]
    fn captcha_sign_is_stable_and_login_meta_classified() {
        let (ts, sign) = captcha_sign("0123456789abcdef0123456789abcdef", 1700000000000);
        assert_eq!(ts, "1700000000000");
        assert!(sign.starts_with("1.") && sign.len() == 34);
        assert_eq!(sign, captcha_sign("0123456789abcdef0123456789abcdef", 1700000000000).1);
        assert_eq!(login_meta("a@b.com").get("email").map(String::as_str), Some("a@b.com"));
        assert_eq!(login_meta("13800138000").get("phone_number").map(String::as_str), Some("13800138000"));
        assert_eq!(login_meta("myname").get("username").map(String::as_str), Some("myname"));
    }

    #[test]
    fn token_refresh_window_and_request_shape() {
        let acc = XunleiAccount { access_token: "t".into(), expires_at_ms: 120_000, ..Default::default() };
        assert!(!acc.needs_refresh(5_000));
        assert!(acc.needs_refresh(61_000));
        let req = login_request("password", &json!({"username":"13800138000","password":"p"}));
        assert_eq!(req["action"], "POST:/xluser.core.login/v3/login");
        assert_eq!(req["body"]["phone_number"], "13800138000");
        assert!(req["body"].get("password").is_some());
    }
}
