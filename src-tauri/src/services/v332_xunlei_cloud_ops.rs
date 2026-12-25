//! 对齐上游 `services/torrent/xunlei_cloud.dart`：设备号与签名、登录响应判定、
//! 验证面板链接（保留 base64 中的 `+`）、JWT `sub` 解析。

use percent_encoding::percent_decode_str;
use serde_json::{json, Value};

const XUNLEI_CLIENT_ID: &str = "Xp6vsxz_7IYVw2BB";
const XUNLEI_CLIENT_VERSION: &str = "8.31.0.9726";
const XUNLEI_PACKAGE_NAME: &str = "com.xunlei.downloadprovider";
const XUNLEI_APP_ID: &str = "40";
const XUNLEI_APP_KEY: &str = "34a062aaa22f906fca4fefe9fb3a3021";
const XUNLEI_CAPTCHA_ALGORITHMS: &[&str] = &[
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
fn text_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(t)) => t.trim().to_string(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string().trim().to_string(),
    }
}
fn md5_hex(input: &str) -> String {
    format!("{:x}", md5::compute(input.as_bytes()))
}

/// 最小 SHA-1 实现（对齐 Dart `sha1.convert`，避免引入新 crate）。
fn sha1_hex(input: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let bit_len = (input.len() as u64).wrapping_mul(8);
    let mut msg = input.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for idx in 0..16 {
            w[idx] = u32::from_be_bytes([chunk[idx * 4], chunk[idx * 4 + 1], chunk[idx * 4 + 2], chunk[idx * 4 + 3]]);
        }
        for idx in 16..80 {
            w[idx] = (w[idx - 3] ^ w[idx - 8] ^ w[idx - 14] ^ w[idx - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for idx in 0..80 {
            let (f, k) = match idx {
                0..=19 => ((b & c) | (!b & d), 0x5a827999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
                _ => (b ^ c ^ d, 0xca62c1d6),
            };
            let temp = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(w[idx]);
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

/// 对齐 `xunleiRandomDeviceId`：32 位十六进制设备号。
pub fn xunlei_random_device_id(seed: Option<u64>) -> String {
    let mut state = seed.unwrap_or_else(|| {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x9e3779b97f4a7c15)
    }) | 1;
    let mut out = String::with_capacity(32);
    for _ in 0..32 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push_str(&format!("{:x}", (state >> 60) & 0xf));
    }
    out
}

/// 对齐 `xunleiDeviceSign`：`div101.<deviceId><md5(sha1(deviceId+package+appid+appKey))>`。
pub fn xunlei_device_sign(device_id: &str) -> String {
    let base = format!("{device_id}{XUNLEI_PACKAGE_NAME}{XUNLEI_APP_ID}{XUNLEI_APP_KEY}");
    format!("div101.{device_id}{}", md5_hex(&sha1_hex(base.as_bytes())))
}

/// 对齐 `xunleiAction`：`METHOD:/path`。
pub fn xunlei_action(method: &str, url: &str) -> String {
    let path = url::Url::parse(url).map(|u| u.path().to_string()).unwrap_or_default();
    format!("{method}:{path}")
}

/// 对齐 `parseXunleiReviewUrl`：手动按 `&`/`=` 切分并 percent-decode，保留 `+`。
pub fn parse_xunlei_review_url(url: &str) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    let raw = url.trim();
    let Some(start) = raw.find('?') else { return out };
    let mut query = &raw[start + 1..];
    if let Some(hash) = query.find('#') {
        query = &query[..hash];
    }
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = match pair.find('=') {
            Some(eq) => (&pair[..eq], &pair[eq + 1..]),
            None => (pair, ""),
        };
        let dec = |x: &str| percent_decode_str(x).decode_utf8_lossy().to_string();
        out.insert(dec(k), dec(v));
    }
    out
}

/// 对齐 `parseXunleiLoginResponse`：成功/安全验证/失败三态判定。
pub fn parse_xunlei_login_response(json: &Value) -> Value {
    let error = text_of(json.get("error"));
    let error_code = text_of(json.get("errorCode").or_else(|| json.get("error_code")));
    let verify_type = text_of(json.get("verifyType"));
    if error == "success" || error_code == "0" {
        return json!({
            "needSms": false,
            "sessionId": text_of(json.get("sessionID").or_else(|| json.get("sessionId"))),
            "nickName": text_of(json.get("nickName")),
            "userId": text_of(json.get("userID").or_else(|| json.get("user_id"))),
            "message": "登录成功",
        });
    }
    let review_url = text_of(json.get("reviewurl").or_else(|| json.get("reviewUrl")));
    let params = parse_xunlei_review_url(&review_url);
    let need_sms = error == "review_panel" || error_code == "1007" || !verify_type.is_empty();
    let msg = text_of(json.get("errorDesc").or_else(|| json.get("error_description")));
    json!({
        "needSms": need_sms,
        "reviewUrl": review_url,
        "creditKey": params.get("creditkey").or_else(|| params.get("creditKey")).cloned().unwrap_or_default(),
        "smsToken": params.get("token").cloned().unwrap_or_default(),
        "userId": text_of(json.get("userID").or_else(|| json.get("user_id"))),
        "message": if msg.is_empty() { if need_sms { "账号密码登录需要安全验证" } else { "登录失败" } } else { msg.as_str() },
    })
}

/// 对齐 `xunleiReviewUrlWithDevice`：仅当缺少 deviceid 参数时追加签名设备号。
pub fn xunlei_review_url_with_device(url: &str, device_id: &str) -> String {
    let raw = url.trim();
    if raw.is_empty() || device_id.trim().is_empty() {
        return raw.to_string();
    }
    if parse_xunlei_review_url(raw).contains_key("deviceid") {
        return raw.to_string();
    }
    let sign = xunlei_device_sign(device_id.trim());
    let sep = if raw.contains('?') { '&' } else { '?' };
    format!("{raw}{sep}deviceid={}", percent_encoding::utf8_percent_encode(&sign, percent_encoding::NON_ALPHANUMERIC))
}

/// 对齐 `xunleiJwtSub`：从此段载荷解析 `sub`。
pub fn xunlei_jwt_sub(token: &str) -> String {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 {
        return String::new();
    }
    let normalized = parts[1].replace('-', "+").replace('_', "/");
    let padded = format!("{normalized}{}", "=".repeat((4 - normalized.len() % 4) % 4));
    match base64::Engine::decode(&base64::engine::general_purpose::STANDARD, padded) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes)
            .map(|v| text_of(v.get("sub"))).unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// 对齐 `xunleiCaptchaSign`：时间戳毫秒 + 固定多轮 md5 盐链。
pub fn xunlei_captcha_sign(device_id: &str, now_ms: i64) -> Value {
    let timestamp = now_ms.to_string();
    let mut text = format!("{XUNLEI_CLIENT_ID}{XUNLEI_CLIENT_VERSION}{XUNLEI_PACKAGE_NAME}{device_id}{timestamp}");
    for algorithm in XUNLEI_CAPTCHA_ALGORITHMS {
        text = md5_hex(&format!("{text}{algorithm}"));
    }
    json!({"timestamp": timestamp, "sign": format!("1.{text}")})
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "xunleiRandomDeviceId" => json!({"deviceId": xunlei_random_device_id(q.get("seed").and_then(Value::as_u64))}),
        "xunleiDeviceSign" => json!({"sign": xunlei_device_sign(s(q, "deviceId"))}),
        "xunleiAction" => json!({"action": xunlei_action(s(q, "method"), s(q, "url"))}),
        "parseXunleiReviewUrl" => json!({"params": parse_xunlei_review_url(s(q, "url"))}),
        "parseXunleiLoginResponse" => parse_xunlei_login_response(q),
        "xunleiReviewUrlWithDevice" => json!({"url": xunlei_review_url_with_device(s(q, "url"), s(q, "deviceId"))}),
        "xunleiJwtSub" => json!({"sub": xunlei_jwt_sub(s(q, "token"))}),
        "xunleiCaptchaSign" => xunlei_captcha_sign(s(q, "deviceId"), i64::from(q.get("nowMs").and_then(Value::as_i64).unwrap_or(0))),
        _ => json!({"error": "unknown action"}),
    }
}

fn i64_from(v: Option<i64>) -> i64 {
    v.unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_id_sign_and_action() {
        let id = xunlei_random_device_id(Some(42));
        assert_eq!(id.len(), 32);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(xunlei_device_sign(&id), format!("div101.{id}{}", md5_hex(&sha1_hex(
            format!("{id}{XUNLEI_PACKAGE_NAME}{XUNLEI_APP_ID}{XUNLEI_APP_KEY}").as_bytes()))));
        assert_eq!(xunlei_action("POST", "https://a.com/login?x=1"), "POST:/login");
    }

    #[test]
    fn review_url_preserves_plus_and_jwt_sub() {
        let url = "https://a.com/review?creditkey=ab+cd/ef==&token=t+1";
        let params = parse_xunlei_review_url(url);
        assert_eq!(params["creditkey"], "ab+cd/ef==");
        assert_eq!(xunlei_review_url_with_device(url, "dev"), format!("{url}&deviceid={}",
            percent_encoding::utf8_percent_encode(&xunlei_device_sign("dev"), percent_encoding::NON_ALPHANUMERIC)));
        let token = format!("h.{}..sig", base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, r#"{"sub":"u123"}"#));
        assert_eq!(xunlei_jwt_sub(&token), "u123");
    }

    #[test]
    fn login_response_and_captcha_sign() {
        let ok = parse_xunlei_login_response(&json!({"error": "success", "sessionID": "sid", "userID": "u1"}));
        assert_eq!(ok["message"], "登录成功");
        assert_eq!(ok["sessionId"], "sid");
        let sms = parse_xunlei_login_response(&json!({"errorCode": "1007", "errorDesc": "验证"}));
        assert_eq!(sms["needSms"], true);
        assert_eq!(sms["message"], "验证");
        let sign = xunlei_captcha_sign("dev", 1700000000000);
        assert_eq!(sign["sign"].as_str().unwrap().len(), 34);
        assert_eq!(i64_from(sign["timestamp"].as_str().unwrap().parse().ok()), 1700000000000);
    }
}
