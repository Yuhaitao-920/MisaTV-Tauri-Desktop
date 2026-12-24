//! 迅雷安全验证页白名单与回调（对齐 `lib/ui/widgets/xunlei_verify_dialog.dart`）。
//!
//! 账号密码登录触发 `review_panel` 后，可以用应用内验证页完成短信/安全验证；
//! 只允许 `xunlei.com` 及其子域，回调固定 `xlaccsdk01://xunlei.com/callback`，
//! 权限请求一律拒绝，验证成功后关闭弹窗重走一次密码登录（设备已被信任）。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn is_callback(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else { return false };
    parsed.scheme().eq_ignore_ascii_case("xlaccsdk01")
        && parsed.host_str().map(|h| h.eq_ignore_ascii_case("xunlei.com")).unwrap_or(false)
        && parsed.path() == "/callback"
}

pub fn is_trusted_page(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else { return false };
    let scheme = parsed.scheme().to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return false;
    }
    let host = parsed.host_str().unwrap_or("").to_ascii_lowercase();
    host == "xunlei.com" || host.ends_with(".xunlei.com")
}

/// 主帧导航决策：回调成功；非可信域立刻停止加载并失败；可信域继续等待注入。
pub fn navigation_decision(q: &Value) -> Value {
    let url = s(q, "url");
    if is_callback(url) {
        return json!({ "action": "stopAndSucceed", "trusted": true });
    }
    if is_trusted_page(url) {
        return json!({ "action": "continue", "trusted": true });
    }
    json!({ "action": "stopAndFail", "trusted": false, "reason": "验证页加载失败，请改用短信验证码" })
}

/// JS 结果 handler：`__close__` 视为失败，其余非空结果视为成功；完成态只生效一次。
pub fn result_decision(q: &Value) -> Value {
    let done = q.get("done").and_then(Value::as_bool).unwrap_or(false);
    if done {
        return json!({ "ok": false, "finished": false, "reason": "alreadyDone" });
    }
    let raw = s(q, "raw");
    if raw == "__close__" {
        return json!({ "ok": false, "finished": true, "reason": "closed" });
    }
    json!({ "ok": !raw.is_empty(), "finished": true, "reason": if raw.is_empty() { "empty" } else { "verified" } })
}

/// 注入脚本身份：验证页用 8.31 壳身份（不是 v3/login 的 25.0.5.25）。
pub fn injection_globals(q: &Value) -> Value {
    json!({
        "env": "android",
        "appid": "40",
        "appName": s(q, "packageName"),
        "clientVersion": s(q, "clientVersion"),
        "deviceid": s(q, "deviceSign"),
        "platformVersion": "10",
        "event": "login3",
        "pollIntervalMs": 120,
        "pollTimeoutMs": 10_000,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "navigationDecision",
    };
    match action {
        "isCallback" => json!({ "callback": is_callback(s(q, "url")) }),
        "isTrustedPage" => json!({ "trusted": is_trusted_page(s(q, "url")) }),
        "resultDecision" => result_decision(q),
        "injectionGlobals" => injection_globals(q),
        "permissionRequest" => json!({ "action": "DENY" }),
        _ => navigation_decision(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitelist_and_callback() {
        assert!(is_callback("xlaccsdk01://xunlei.com/callback"));
        assert!(!is_callback("xlaccsdk01://evil.com/callback"));
        assert!(!is_callback("https://xunlei.com/callback"));
        assert!(is_trusted_page("https://verify.xunlei.com/captcha"));
        assert!(!is_trusted_page("https://xunlei.com.evil.com/captcha"));
        assert!(!is_trusted_page("javascript:alert(1)"));
        assert_eq!(navigation_decision(&json!({ "url": "https://evil.com" }))["action"], "stopAndFail");
        assert_eq!(navigation_decision(&json!({ "url": "xlaccsdk01://xunlei.com/callback" }))["action"], "stopAndSucceed");
    }

    #[test]
    fn result_once() {
        assert_eq!(result_decision(&json!({ "raw": "__close__" }))["ok"], false);
        assert_eq!(result_decision(&json!({ "raw": "{\"ok\":true}" }))["ok"], true);
        assert_eq!(result_decision(&json!({ "raw": "{\"ok\":true}", "done": true }))["finished"], false);
    }
}
