//! 更新包资产筛选规则（对齐上游 `services/update/update_service.dart`）。
//!
//! - 平台 token 按分隔符切分，避免 `arm64` 误命中 `arm`；
//! - 未标 ABI 的历史包不能推送给 32 位设备；
//! - 全量包识别 Android 或 `full` token。

use serde_json::{json, Value};

fn has_token(name: &str, tokens: &[&str]) -> bool {
    let lower = name.to_ascii_lowercase();
    let re = regex::Regex::new(r"[_\-.+ ]").unwrap();
    let parts: Vec<&str> = re.split(&lower).collect();
    tokens.iter().any(|t| parts.iter().any(|p| p == t))
}

pub fn is_tv_asset(name: &str) -> bool {
    has_token(name, &["tv", "tv32"])
}

pub fn is_explicit_full_asset(name: &str) -> bool {
    name.to_ascii_lowercase().contains("android")
        || regex::Regex::new(r"(?i)(^|[-_.])full([-_.]|$)")
            .unwrap()
            .is_match(name)
}

/// 32 位设备兼容性：未标 ABI 的历史包不推送给 32 位设备。
pub fn compatible(name: &str, arm32: bool) -> bool {
    if has_token(name, &["x86", "x64", "x86_64"]) {
        return false;
    }
    let v7 = has_token(name, &["tv32", "armeabi-v7a", "armv7", "armv7a", "arm32"]);
    if !arm32 {
        return !v7;
    }
    v7 && !has_token(name, &["arm64", "aarch64"])
}

/// 从候选资产中挑出首个符合 TV / 32 位约束的包。
pub fn pick_asset<'a>(names: &'a [String], tv: bool, arm32: bool) -> Option<&'a str> {
    for name in names {
        if tv && !is_tv_asset(name) {
            continue;
        }
        if !compatible(name, arm32) {
            continue;
        }
        return Some(name.as_str());
    }
    None
}

pub fn handle(q: &Value) -> Value {
    let name = q.get("name").and_then(Value::as_str).unwrap_or("");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "isTvAsset" => json!({ "value": is_tv_asset(name) }),
        "isExplicitFullAsset" => json!({ "value": is_explicit_full_asset(name) }),
        "compatible" => json!({ "value": compatible(name, q.get("arm32").and_then(Value::as_bool).unwrap_or(false)) }),
        "pickAsset" => {
            let names: Vec<String> = q.get("names").and_then(Value::as_array).unwrap_or(&vec![])
                .iter().filter_map(Value::as_str).map(str::to_string).collect();
            let picked = pick_asset(&names, q.get("tv").and_then(Value::as_bool).unwrap_or(false),
                q.get("arm32").and_then(Value::as_bool).unwrap_or(false));
            json!({ "name": picked })
        }
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tv_and_full_tokens() {
        assert!(is_tv_asset("MisaTV-v3.21-tv.apk"));
        assert!(is_tv_asset("MisaTV-v3.21-tv32.apk"));
        assert!(!is_tv_asset("MisaTV-v3.21-arm64.apk"));
        assert!(is_explicit_full_asset("MisaTV-full.apk"));
        assert!(!is_explicit_full_asset("MisaTV-tv.apk"));
    }

    #[test]
    fn abi_compatibility_and_pick() {
        assert!(!compatible("app-arm64.apk", true));
        assert!(compatible("app-armv7a.apk", true));
        assert!(!compatible("app-noabi.apk", true));
        assert!(compatible("app-noabi.apk", false));
        let names = vec!["app-arm64.apk".to_string(), "app-tv32-armv7a.apk".to_string()];
        assert_eq!(pick_asset(&names, true, true), Some("app-tv32-armv7a.apk"));
    }
}
