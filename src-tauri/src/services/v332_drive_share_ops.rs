//! 对齐上游 `services/drive/uc_native.dart`、`quark_native.dart`、`baidu_native.dart`、
//! `drive_guest.dart`、`drive_descriptor.dart`、`drive_login_types.dart`、
//! `quark_guest.dart`、`uc_guest.dart`、`share_listing.dart`。
//! 网盘分享识别、UC 复合集、百度 shareId/uk 双序、访客传输请求契约、
//! 目录树分页查询参数与登录能力白名单。

use regex::Regex;
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn obj(v: &Value, key: &str) -> Value {
    v.get(key).cloned().unwrap_or_else(|| json!({}))
}

pub const DRIVE_WEB_LOGIN_PROVIDERS: &[&str] = &[
    "quark", "uc", "baidu", "115", "bili", "thunder", "guangya",
];

/// 对齐 `driveSupportsWebLogin`。
pub fn drive_supports_web_login(provider: &str) -> bool {
    DRIVE_WEB_LOGIN_PROVIDERS.contains(&provider.trim())
}

/// 对齐 `looksLikeUcCompound`：`<name>__<32位hex>+<10~32位小写字母数字>+<32位hex>`。
pub fn looks_like_uc_compound(text: &str) -> bool {
    static RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)^.*?__([0-9a-f]{32})\+([0-9a-z]{10,32})\+([0-9a-f]{32})$").unwrap()
    });
    RE.is_match(text.trim())
}

/// 对齐 `looksLikeUcShare`：优先描述符 provider，其次 UC 分享链接/复合集。
pub fn looks_like_uc_share(text: &str, flag: &str) -> bool {
    let desc = obj(&drive_descriptor(text), "descriptor");
    if !desc.is_null() && s(&desc, "provider") == "uc" {
        return true;
    }
    if looks_like_uc_compound(text) {
        return true;
    }
    static SHARE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)(?:drive|fast)\.uc\.cn/s/([0-9a-zA-Z_-]+)").unwrap()
    });
    SHARE.is_match(text) || flag.to_lowercase().starts_with("uc")
}

/// 对齐 `looksLikeQuarkShare`：优先描述符 provider，其次夸克分享链接与复合 `~~`。
pub fn looks_like_quark_share(text: &str, flag: &str) -> bool {
    let desc = obj(&drive_descriptor(text), "descriptor");
    if !desc.is_null() && s(&desc, "provider") == "quark" {
        return true;
    }
    static SHARE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)pan\.quark\.cn/s/([0-9a-zA-Z_-]+)").unwrap()
    });
    SHARE.is_match(text) || text.contains("~~") || flag.to_lowercase().starts_with("quark")
}

/// 对齐 `unsupportedNestedProvider`：嵌套信封中非 quark/uc/baidu 的 provider 返回其名称，否则空串。
pub fn unsupported_nested_provider(id: &str) -> String {
    let desc = obj(&drive_descriptor(id.trim()), "descriptor");
    if desc.is_null() {
        return String::new();
    }
    let provider = s(&desc, "provider");
    if matches!(provider, "quark" | "uc" | "baidu") {
        String::new()
    } else {
        provider.to_string()
    }
}

/// 上游 `drive_descriptor.dart` 嵌套信封识别的纯契约（provider@base64 / 嵌套 JSON）。
pub fn drive_descriptor(text: &str) -> Value {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return json!({"descriptor": null});
    }
    if let Some(at) = trimmed.find('@') {
        let provider = trimmed[..at].trim().to_lowercase();
        if !provider.is_empty() {
            return json!({"descriptor": {"provider": provider, "id": trimmed[at + 1..].trim()}});
        }
    }
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        if let Some(provider) = v.get("provider").and_then(Value::as_str) {
            return json!({"descriptor": {"provider": provider.to_lowercase(), "id": s(&v, "id")}});
        }
    }
    json!({"descriptor": null})
}

/// 对齐 `baiduShareIdOrders`：shareId != uk 时再给一组互换候选。
pub fn baidu_share_id_orders(share_id: &str, uk: &str) -> Vec<Value> {
    let first = json!({"shareId": share_id, "uk": uk});
    if share_id == uk {
        vec![first]
    } else {
        vec![first, json!({"shareId": uk, "uk": share_id})]
    }
}

/// 对齐 `defaultGuestTransport` 的请求契约：默认 12s 连接/20s 读取，JSON 允许 gzip。
pub fn default_guest_transport(request: &Value) -> Value {
    json!({
        "method": s(request, "method"),
        "uri": s(request, "uri"),
        "headers": obj(request, "headers"),
        "body": request.get("body").cloned().unwrap_or(Value::Null),
        "connectTimeoutMs": 12000,
        "readTimeoutMs": 20000,
        "allowGzip": true,
        "rawRangeProbe": false,
    })
}

/// 对齐 `resolveUcDirect` / `resolveQuarkDirect` 的入口前置判定与错误文案。
pub fn resolve_uc_direct(input: &Value) -> Value {
    let text = s(input, "text").trim().to_string();
    let cookie = s(input, "cookie").trim().to_string();
    if cookie.is_empty() {
        return json!({"ok": false, "link": null, "error": "未绑定 UC 账号（Cookie 缺失）"});
    }
    if text.is_empty() {
        return json!({"ok": false, "link": null, "error": "播放地址为空"});
    }
    let ref_info = obj(&drive_descriptor(&text), "descriptor");
    if !looks_like_uc_share(&text, s(input, "flag")) {
        let err = if !ref_info.is_null() {
            format!("不是 UC 网盘分享（provider={}）", s(&ref_info, "provider"))
        } else {
            "未识别 UC 分享链接".to_string()
        };
        return json!({"ok": false, "link": null, "error": err});
    }
    let pwd_id = s(&ref_info, "id");
    if pwd_id.is_empty() {
        return json!({"ok": false, "link": null, "error": "分享 ID 为空"});
    }
    json!({"ok": true, "pwdId": pwd_id, "passcode": s(input, "passcode"), "cookie": cookie})
}

/// 对齐 `resolveQuarkDirect` 的入口前置判定与错误文案。
pub fn resolve_quark_direct(input: &Value) -> Value {
    let text = s(input, "text").trim().to_string();
    let cookie = s(input, "cookie").trim().to_string();
    if cookie.is_empty() {
        return json!({"ok": false, "link": null, "error": "未绑定夸克账号（Cookie 缺失）"});
    }
    if text.is_empty() {
        return json!({"ok": false, "link": null, "error": "播放地址为空"});
    }
    let ref_info = obj(&drive_descriptor(&text), "descriptor");
    let pwd_id = s(&ref_info, "id");
    if !looks_like_quark_share(&text, s(input, "flag")) || pwd_id.is_empty() {
        return json!({"ok": false, "link": null, "error": "未识别夸克分享"});
    }
    json!({"ok": true, "pwdId": pwd_id, "stoken": s(input, "stoken"), "cookie": cookie})
}

/// 对齐 `listQuarkShare` / `listUcShare` 的入口判定与错误文案。
pub fn list_quark_share(input: &Value) -> Value {
    let text = s(input, "text");
    let desc = obj(&drive_descriptor(text), "descriptor");
    let pwd_id = if !s(&desc, "id").is_empty() { s(&desc, "id").to_string() } else {
        static RE: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
            regex::Regex::new(r"(?i)pan\.quark\.cn/s/([0-9a-zA-Z_-]+)").unwrap()
        });
        RE.captures(text).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()).unwrap_or_default()
    };
    if pwd_id.is_empty() || !looks_like_quark_share(text, "") {
        return json!({"ok": false, "error": "未识别夸克分享"});
    }
    json!({"ok": true, "provider": "quark", "pwdId": pwd_id, "query": read_cloud_directory(input)})
}

pub fn list_uc_share(input: &Value) -> Value {
    let text = s(input, "text");
    let desc = obj(&drive_descriptor(text), "descriptor");
    let pwd_id = if !s(&desc, "id").is_empty() { s(&desc, "id").to_string() } else {
        static RE: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
            regex::Regex::new(r"(?i)(?:drive|fast)\.uc\.cn/s/([0-9a-zA-Z_-]+)").unwrap()
        });
        RE.captures(text).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()).unwrap_or_default()
    };
    if pwd_id.is_empty() || !looks_like_uc_share(text, "") {
        return json!({"ok": false, "error": "未识别 UC 分享"});
    }
    json!({"ok": true, "provider": "uc", "pwdId": pwd_id, "query": read_cloud_directory(input)})
}

/// 对齐 `readCloudDirectory` 的 `/share/sharepage/detail` 查询参数构造。
pub fn read_cloud_directory(input: &Value) -> Value {
    let api = s(input, "api").trim_end_matches('/').to_string();
    let client = s(input, "client");
    let pwd_id = s(input, "pwdId");
    let stoken = s(input, "stoken");
    let dir = if s(input, "root").is_empty() { "0" } else { s(input, "root") };
    let page = i(input, "page").max(1);
    let size = i(input, "pageSize").max(1);
    let videos_only = b(input, "videosOnly");
    let uri = format!(
        "{api}/share/sharepage/detail?pr={client}&fr=pc&pwd_id={pwd_id}&stoken={stoken}&pdir_fid={dir}&force=0&_fetch_banner=0&_fetch_share={}&_fetch_total=1&_sort=file_type:asc,file_name:asc&share_fid_token={}&_page={page}&_size={size}",
        if videos_only && dir == "0" && page == 1 { "1" } else { "0" },
        s(input, "shareFidToken"),
    );
    json!({"uri": uri, "page": page, "pageSize": size, "root": dir, "videosOnly": videos_only})
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "driveSupportsWebLogin" => json!({"supported": drive_supports_web_login(s(q, "provider"))}),
        "looksLikeUcCompound" => json!({"result": looks_like_uc_compound(s(q, "text"))}),
        "looksLikeUcShare" => json!({"result": looks_like_uc_share(s(q, "text"), s(q, "flag"))}),
        "looksLikeQuarkShare" => json!({"result": looks_like_quark_share(s(q, "text"), s(q, "flag"))}),
        "unsupportedNestedProvider" => json!({"provider": unsupported_nested_provider(s(q, "id"))}),
        "baiduShareIdOrders" => json!({"orders": baidu_share_id_orders(s(q, "shareId"), s(q, "uk"))}),
        "defaultGuestTransport" => default_guest_transport(q),
        "resolveUcDirect" => resolve_uc_direct(q),
        "resolveQuarkDirect" => resolve_quark_direct(q),
        "listQuarkShare" => list_quark_share(q),
        "listUcShare" => list_uc_share(q),
        "readCloudDirectory" => read_cloud_directory(q),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_recognition_and_web_login() {
        assert!(drive_supports_web_login("quark"));
        assert!(!drive_supports_web_login("pan189"));
        assert!(looks_like_uc_compound("Movie__0123456789abcdef0123456789abcdef+abcdefghij+0123456789abcdef0123456789abcdef"));
        assert!(!looks_like_uc_compound("Movie~~abc"));
        assert!(looks_like_uc_share("https://drive.uc.cn/s/abcdef", ""));
        assert!(!looks_like_quark_share("https://drive.uc.cn/s/abcdef", ""));
        assert!(looks_like_quark_share("https://pan.quark.cn/s/abcdef", ""));
        assert_eq!(unsupported_nested_provider("pan189@YWJj"), "pan189");
        assert_eq!(unsupported_nested_provider("quark@YWJj"), "");
    }

    #[test]
    fn baidu_orders_and_guest_query() {
        let orders = baidu_share_id_orders("111", "222");
        assert_eq!(orders.len(), 2);
        assert_eq!(orders[1]["shareId"], "222");
        assert_eq!(baidu_share_id_orders("111", "111").len(), 1);
        let q = read_cloud_directory(&json!({"api": "https://api", "client": "UCBrowser", "pwdId": "p1",
            "stoken": "st", "pageSize": 100, "videosOnly": true}));
        assert!(s(&q, "uri").contains("_fetch_share=1"));
        assert!(s(&q, "uri").contains("_page=1&_size=100"));
    }

    #[test]
    fn resolve_guards_and_transport_contract() {
        assert_eq!(s(&resolve_uc_direct(&json!({"text": "a"})), "error"), "未绑定 UC 账号（Cookie 缺失）");
        assert!(b(&resolve_uc_direct(&json!({"text": "quark@abc", "cookie": "c"})), "ok") == false);
        assert_eq!(s(&resolve_quark_direct(&json!({"text": "", "cookie": "c"})), "error"), "播放地址为空");
        assert_eq!(i(&default_guest_transport(&json!({"method": "GET", "uri": "https://a"})), "connectTimeoutMs"), 12000);
        assert!(b(&list_uc_share(&json!({"text": "https://drive.uc.cn/s/abc"})), "ok"));
    }
}
