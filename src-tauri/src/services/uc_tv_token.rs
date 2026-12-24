//! UC 电视端开放平台 OAuth 扫码取 token 规则（对齐上游 `services/drive/uc_tv_token.dart`）。
//!
//! 协议流：
//! 1. `GET /oauth/authorize` → `status:0, req_id, query_token, qr_data(base64 PNG)`；
//! 2. `GET /oauth/code` → `status:0 && code` 成功，`11003`/「未确认」等待，「过期」/「失效」需刷新；
//! 3. `POST api.extscreen.com/ucdrive/token` → 原样保存响应体（`Wex_ucpan_token`）。
//!
//! 本模块只提供签名、设备 ID、请求头与三阶段响应判定（无网络 IO）。

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub const SECRET: &str = "&l3srvtd7p42l0d0x1u8d7yc8ye9kki4d";
pub const CLIENT_ID: &str = "5acf882d27b74502b7040b0c65519aa7";
pub const UA: &str = concat!(
    "Mozilla/5.0 (Linux; U; Android 12; zh-cn; V2238A Build/V417IR) ",
    "AppleWebKit/533.1 (KHTML, like Gecko) Mobile Safari/533.1"
);
pub const AUTHORIZE_URL: &str = "https://open-api-drive.uc.cn/oauth/authorize";
pub const CODE_URL: &str = "https://open-api-drive.uc.cn/oauth/code";
pub const EXCHANGE_URL: &str = "http://api.extscreen.com/ucdrive/token";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn int_field(v: &Value, key: &str, fallback: i64) -> i64 {
    v.get(key).and_then(|x| {
        x.as_i64()
            .or_else(|| x.as_f64().map(|f| f as i64))
            .or_else(|| x.as_str().and_then(|t| t.trim().parse::<i64>().ok()))
    }).unwrap_or(fallback)
}

pub fn new_device_id(ts_ms: i64) -> String {
    format!("{:x}", md5::compute(format!("{ts_ms}").as_bytes()))
}

/// `sha256("$method&$path&$ts$SECRET")`
pub fn sign(method: &str, path: &str, ts_ms: i64) -> String {
    let raw = format!("{}&{}&{}&{}", method, path, ts_ms, SECRET);
    let digest = Sha256::digest(raw.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn auth_headers(method: &str, path: &str, ts_ms: i64) -> Value {
    json!({
        "User-Agent": UA,
        "x-pan-tm": format!("{ts_ms}"),
        "x-pan-token": sign(method, path, ts_ms),
        "content-type": "text/plain;charset=UTF-8",
        "x-pan-client-id": CLIENT_ID,
    })
}

/// 阶段 1：创建二维码会话。
pub fn authorize_decision(json: Option<&Value>, req_id: &str, device_id: &str) -> Result<Value, String> {
    let j = match json {
        Some(v) => v,
        None => return Err("UC TV 取码失败：响应异常".to_string()),
    };
    let status = int_field(j, "status", -1);
    let qr = s(j, "qr_data").replace(['\r', '\n'], "");
    let query_token = s(j, "query_token").to_string();
    if status != 0 || qr.is_empty() || query_token.is_empty() {
        let info = s(j, "error_info");
        return Err(format!("UC TV 取码失败：{}", if info.is_empty() { "响应异常" } else { info }));
    }
    Ok(json!({
        "reqId": req_id,
        "queryToken": query_token,
        "deviceId": device_id,
        "imageDataUrl": format!("data:image/png;base64,{qr}"),
    }))
}

/// 阶段 2：轮询扫码状态。
pub fn poll_decision(json: Option<&Value>) -> Value {
    let j = match json {
        Some(v) => v,
        None => return json!({ "state": "error", "code": "", "hint": "UC TV 轮询失败" }),
    };
    let status = int_field(j, "status", -1);
    let code = s(j, "code");
    if status == 0 && !code.is_empty() {
        return json!({ "state": "ok", "code": code, "hint": "" });
    }
    let errno = int_field(j, "errno", 0);
    let info = s(j, "error_info");
    if errno == 11003 || info.contains("未确认") {
        return json!({ "state": "wait", "code": "", "hint": "" });
    }
    if info.contains("过期") || info.contains("失效") {
        return json!({
            "state": "expired",
            "code": "",
            "hint": if info.is_empty() { "二维码已过期，请刷新" } else { info },
        });
    }
    json!({
        "state": "error",
        "code": "",
        "hint": if info.is_empty() { format!("轮询异常（status={status}）") } else { info.to_string() },
    })
}

/// 阶段 3：兑换 token（成功时原样保存响应体）。
pub fn exchange_decision(json: Option<&Value>, status: i64, raw_body: &str) -> Value {
    let j = match json {
        Some(v) => v,
        None => return json!({ "ok": false, "token": "", "hint": "UC TV 兑换请求失败" }),
    };
    let data = j.get("data");
    let access = data.and_then(|d| d.get("access_token")).and_then(Value::as_str).unwrap_or("");
    let refresh = data.and_then(|d| d.get("refresh_token")).and_then(Value::as_str).unwrap_or("");
    if !access.is_empty() && !refresh.is_empty() {
        return json!({ "ok": true, "token": raw_body, "hint": "" });
    }
    let info = data.and_then(|d| d.get("error_info")).and_then(Value::as_str).unwrap_or("");
    let hint = if !info.is_empty() {
        info.to_string()
    } else {
        let msg = s(j, "message");
        if msg.is_empty() { format!("HTTP {status}") } else { msg.to_string() }
    };
    json!({ "ok": false, "token": "", "hint": format!("UC TV 兑换失败：{hint}") })
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let ts = q.get("timestampMs").and_then(Value::as_i64).unwrap_or(0);
    let json = q.get("json").cloned();
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "newDeviceId" => json!({ "deviceId": new_device_id(ts) }),
        "sign" => json!({ "token": sign(s("method"), s("path"), ts) }),
        "authHeaders" => auth_headers(s("method"), s("path"), ts),
        "authorizeDecision" => match authorize_decision(json.as_ref(), s("reqId"), s("deviceId")) {
            Ok(v) => json!({ "ok": true, "session": v, "error": "" }),
            Err(e) => json!({ "ok": false, "session": Value::Null, "error": e }),
        },
        "pollDecision" => poll_decision(json.as_ref()),
        "exchangeDecision" => exchange_decision(
            json.as_ref(),
            q.get("status").and_then(Value::as_i64).unwrap_or(200),
            s("rawBody"),
        ),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_id_and_sign_are_deterministic() {
        assert_eq!(new_device_id(1700000000000), new_device_id(1700000000000));
        assert_eq!(new_device_id(1700000000000).len(), 32);
        assert_eq!(sign("GET", "/oauth/authorize", 1).len(), 64);
        assert_eq!(auth_headers("GET", "/oauth/authorize", 1)["x-pan-client-id"], CLIENT_ID);
    }

    #[test]
    fn authorize_poll_exchange_states() {
        let ok = json!({"status": 0, "qr_data": "iVBORw0K", "query_token": "qt"});
        let sess = authorize_decision(Some(&ok), "rid", "dev").unwrap();
        assert_eq!(sess["imageDataUrl"], "data:image/png;base64,iVBORw0K");
        assert!(authorize_decision(Some(&json!({"status": 1, "error_info": "bad"})), "rid", "dev").is_err());
        assert_eq!(poll_decision(Some(&json!({"errno": 11003})))["state"], "wait");
        assert_eq!(poll_decision(Some(&json!({"status": 0, "code": "C1"})))["code"], "C1");
        assert_eq!(poll_decision(Some(&json!({"error_info": "二维码已过期"})))["state"], "expired");
        let ex = json!({"data": {"access_token": "a", "refresh_token": "r"}});
        assert_eq!(exchange_decision(Some(&ex), 200, "RAW")["token"], "RAW");
        assert_eq!(exchange_decision(Some(&json!({"data": {"error_info": "bad"}})), 400, "RAW")["hint"],
                   "UC TV 兑换失败：bad");
    }
}
