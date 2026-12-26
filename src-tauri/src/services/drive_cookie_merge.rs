//! 夸克 / 百度会话 Cookie 清洗、Set-Cookie 合并与会话三态判定
//! （对齐上游 `services/drive/quark_session_io.dart` 与 `services/drive/baidu_session_io.dart`）。
//!
//! - `valid: true` = 登录态确认；`false` = 明确访客/失效；`null` = 网络或网关异常，保持原状；
//! - 先清历史坏键（键名含 `$`，如 `$1__puus`），再合并新 Set-Cookie，否则同名永远命不中；
//! - 百度 errno -6 才是未登录，其它负值只是接口临时错误，不能误判成登出。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const QUARK_REFERER: &str = "https://pan.quark.cn/";
pub const BAIDU_REFERER: &str = "https://pan.baidu.com/";
pub const QUARK_MEMBER_URL: &str = concat!(
    "https://drive-pc.quark.cn/1/clouddrive/member",
    "?pr=ucpro&fr=pc&uc_param_str=&fetch_subscribe=true&_ch=home&fetch_identity=true"
);
pub const BAIDU_TOKEN_URL: &str = concat!(
    "https://pan.baidu.com/api/gettemplatevariable",
    "?fields=%5B%22bdstoken%22%2C%22uk%22%5D&channel=chunlei&web=1&app_id=250528&clienttype=0"
);

static DIGITS_ONLY: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d+$").unwrap());

/// 清掉历史版本合并出错留下的坏键（键名带 `$`）。
pub fn sanitize_cookie(cookie: &str) -> String {
    let segs: Vec<&str> = cookie
        .split(';')
        .map(str::trim)
        .filter(|seg| {
            let eq = seg.find('=').unwrap_or(0);
            eq > 0 && !seg[..eq].contains('$')
        })
        .collect();
    segs.join("; ")
}

/// 上游 `Set-Cookie` 合并进账号 Cookie（同名覆盖、新键追加）。
pub fn merge_set_cookies(base: &str, set_cookies: &[String]) -> String {
    let mut out = base.trim().to_string();
    for line in set_cookies {
        let pair = line.split(';').next().unwrap_or("").trim();
        let eq = match pair.find('=') {
            Some(i) if i > 0 => i,
            _ => continue,
        };
        let key = pair[..eq].trim();
        if key.is_empty() {
            continue;
        }
        let value = pair[eq + 1..].trim();
        let escaped = regex::escape(key);
        let re = Regex::new(&format!(r"(?i)(^|;\s*){escaped}=[^;]*")).unwrap();
        if let Some(caps) = re.captures(&out) {
            let prefix = caps.get(1).map(|x| x.as_str()).unwrap_or("");
            let replacement = format!("{prefix}{key}={value}");
            let range = caps.get(0).unwrap().range();
            out.replace_range(range, &replacement);
        } else if out.is_empty() {
            out = format!("{key}={value}");
        } else {
            out.push_str(&format!("; {key}={value}"));
        }
    }
    out
}

fn int_field(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(|x| {
        x.as_i64()
            .or_else(|| x.as_f64().map(|f| f as i64))
            .or_else(|| x.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
    })
}

fn digits(s: &str) -> String {
    let t = s.trim().to_string();
    if DIGITS_ONLY.is_match(&t) { t } else { String::new() }
}

/// 根据 Cookie 与探测响应计算会话结果。
/// `provider` 为 `quark` 或 `baidu`；`body` 为 JSON 字符串（非 JSON → 状态未知）。
pub fn session_decision(provider: &str, status: i64, body: &str, set_cookies: &[String], original: &str) -> Value {
    let original = original.trim().to_string();
    if original.is_empty() {
        return json!({ "cookie": "", "changed": false, "valid": null, "userId": "" });
    }
    let base = sanitize_cookie(&original);
    let parsed: Option<Value> = serde_json::from_str(body.trim()).ok();
    let valid;
    let guest;
    let mut user_id = String::new();

    if provider.eq_ignore_ascii_case("quark") {
        let code = parsed.as_ref().and_then(|v| int_field(v, "code"));
        valid = status == 200 && code == Some(0);
        guest = status == 401 || code == Some(31001);
    } else {
        let errno = parsed.as_ref().and_then(|v| int_field(v, "errno"));
        valid = status == 200 && errno == Some(0);
        guest = errno == Some(-6);
        if valid {
            if let Some(res) = parsed.as_ref().and_then(|v| v.get("result")) {
                if let Some(uk) = res.get("uk").and_then(Value::as_str) {
                    user_id = digits(uk);
                }
            }
            if user_id.is_empty() {
                if let Some(fields) = parsed.as_ref()
                    .and_then(|v| v.get("data"))
                    .and_then(|v| v.get("fields"))
                {
                    if let Some(uid) = fields.get("uid").and_then(Value::as_str) {
                        user_id = digits(uid);
                    }
                }
            }
        }
    }
    let merged = merge_set_cookies(&base, set_cookies);
    let valid_value = if valid { json!(true) } else if guest { json!(false) } else { Value::Null };
    json!({
        "cookie": merged,
        "changed": merged != original,
        "valid": valid_value,
        "userId": user_id,
    })
}

/// 上游 `spider_env.dart::_syncCloudDrive`：凭据键完全由当前绑定状态决定，
/// 解绑后必须先清掉旧 Cookie，再按绑定状态注入（迅雷三键同源、光鸭两键同源）。
pub fn spider_env_cookie_object(existing: &Value, cookies: &std::collections::HashMap<String, String>) -> Value {
    let mut obj = existing.as_object().cloned().unwrap_or_default();
    for key in [
        "quarkCookie", "ucCookie", "baiduCookie", "115Cookie", "biliCookie",
        "xunleiToken", "xunleiCookie", "thunderCookie", "guangyaToken", "guangyaCookie",
    ] {
        obj.remove(key);
    }
    let get = |name: &str| cookies.get(name).map(|s| s.trim()).unwrap_or("").to_string();
    let (quark, uc, baidu, pan115, bili, thunder, guangya) = (
        get("quark"), get("uc"), get("baidu"), get("115"), get("bili"), get("thunder"), get("guangya"),
    );
    for (key, val) in [
        ("quarkCookie", quark), ("ucCookie", uc), ("baiduCookie", baidu),
        ("115Cookie", pan115), ("biliCookie", bili),
        ("xunleiToken", thunder.clone()), ("xunleiCookie", thunder.clone()), ("thunderCookie", thunder),
        ("guangyaToken", guangya.clone()), ("guangyaCookie", guangya),
    ] {
        if !val.is_empty() {
            obj.insert(key.to_string(), json!(val));
        }
    }
    Value::Object(obj)
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let cookies: Vec<String> = q
        .get("setCookies")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "sanitizeCookie" => json!({ "cookie": sanitize_cookie(s("cookie")) }),
        "mergeSetCookies" => json!({ "cookie": merge_set_cookies(s("base"), &cookies) }),
        "sessionDecision" => json!(session_decision(
            s("provider"),
            q.get("status").and_then(Value::as_i64).unwrap_or(0),
            s("body"),
            &cookies,
            s("cookie"),
        )),
        "spiderEnvCookieObject" => {
            let map = q.get("cookies").and_then(Value::as_object)
                .map(|m| m.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
                .unwrap_or_default();
            json!({ "object": spider_env_cookie_object(q.get("existing").unwrap_or(&Value::Null), &map) })
        }
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_removes_dollar_keys_and_keeps_valid() {
        assert_eq!(
            sanitize_cookie("$1__puus=bad; __puus=good;  =empty; __pus=ok"),
            "__puus=good; __pus=ok"
        );
    }

    #[test]
    fn merge_overwrites_case_insensitively_and_appends() {
        let base = "a=1; __puus=old; c=3";
        let out = merge_set_cookies(base, &["__PUUS=new; Path=/".into(), "d=4".into()]);
        assert_eq!(out, "a=1; __PUUS=new; c=3; d=4");
    }

    #[test]
    fn quark_and_baidu_three_state() {
        let quark_ok = session_decision("quark", 200, r#"{"code":0}"#, &[], "a=1");
        assert_eq!(quark_ok["valid"], true);
        let quark_guest = session_decision("quark", 200, r#"{"code":31001}"#, &[], "a=1");
        assert_eq!(quark_guest["valid"], false);
        let quark_unknown = session_decision("quark", 502, "<html>", &[], "a=1");
        assert!(quark_unknown["valid"].is_null());
        let baidu = session_decision("baidu", 200, r#"{"errno":0,"result":{"uk":"123456"}}"#, &[], "BDUSS=x");
        assert_eq!(baidu["valid"], true);
        assert_eq!(baidu["userId"], "123456");
        let baidu_guest = session_decision("baidu", 200, r#"{"errno":-6}"#, &[], "BDUSS=x");
        assert_eq!(baidu_guest["valid"], false);
        let baidu_temp = session_decision("baidu", 200, r#"{"errno":-2}"#, &[], "BDUSS=x");
        assert!(baidu_temp["valid"].is_null());
    }

    #[test]
    fn spider_env_cookies_clear_on_unbind_and_mirror_aliases() {
        let old = json!({"keep": 1, "quarkCookie": "stale", "xunleiToken": "stale"});
        let empty: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let cleared = spider_env_cookie_object(&old, &empty);
        assert_eq!(cleared["keep"], 1);
        assert!(cleared.get("quarkCookie").is_none());
        assert!(cleared.get("xunleiToken").is_none());
        let mut bound = std::collections::HashMap::new();
        bound.insert("quark".into(), "q=1".into());
        bound.insert("thunder".into(), "t=2".into());
        bound.insert("guangya".into(), "g=3".into());
        let out = spider_env_cookie_object(&cleared, &bound);
        assert_eq!(out["quarkCookie"], "q=1");
        assert_eq!(out["xunleiToken"], "t=2");
        assert_eq!(out["xunleiCookie"], "t=2");
        assert_eq!(out["thunderCookie"], "t=2");
        assert_eq!(out["guangyaToken"], "g=3");
        assert_eq!(out["guangyaCookie"], "g=3");
    }
}
