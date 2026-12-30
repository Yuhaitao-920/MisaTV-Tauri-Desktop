//! 更新包资产筛选规则（对齐上游 `services/update/update_service.dart`）。
//!
//! - 平台 token 按分隔符切分，避免 `arm64` 误命中 `arm`；
//! - 未标 ABI 的历史包不能推送给 32 位设备；
//! - 全量包识别 Android 或 `full` token。

use serde_json::{json, Value};

/// 对齐 `lib/services/update/update_service.dart::UpdateService.normalizeVersion`：
/// 去掉 `v` 前缀与 `+构建号`，保留预发布后缀。
/// 上游 `UpdateService._pickMacAsset.compatible` 1:1 委托。
pub fn mac_asset_compatible(name: &str, intel: bool) -> bool {
    super::v371_upstream_sync_ops::mac_asset_compatible(name, intel)
}

/// 上游 `UpdateService._pickMacAsset / _pickWindowsAsset` 1:1 委托。
pub fn pick_mac_asset(q: &Value) -> Option<Value> {
    super::v372_upstream_remaining_ops::pick_mac_asset_delegate(q)
}

pub fn pick_windows_asset(q: &Value) -> Option<Value> {
    super::v372_upstream_remaining_ops::pick_windows_asset_delegate(q)
}

pub fn normalize_version(raw: &str) -> String {
    let mut text = raw.trim().to_string();
    if text.to_ascii_lowercase().starts_with('v') {
        text = text[1..].to_string();
    }
    if let Some(cut) = text.find('+') {
        text = text[..cut].to_string();
    }
    text.trim().to_string()
}

/// 对齐 `UpdateService.compareVersions`：按点分逐段数值比较，
/// 段数不同时短的一方补 0；同号时带预发布后缀（`-beta`）更低。
pub fn compare_versions(a: &str, b: &str) -> i32 {
    fn split(raw: &str) -> (Vec<i64>, String) {
        let text = normalize_version(raw);
        let (core, pre) = match text.find('-') {
            Some(d) => (text[..d].to_string(), text[d + 1..].to_string()),
            None => (text, String::new()),
        };
        let parts = core
            .split('.')
            .map(|piece| {
                let digits: String = piece.chars().filter(|c| c.is_ascii_digit()).collect();
                digits.parse::<i64>().unwrap_or(0)
            })
            .collect();
        (parts, pre)
    }
    let (left, left_pre) = split(a);
    let (right, right_pre) = split(b);
    let depth = left.len().max(right.len());
    for idx in 0..depth {
        let l = left.get(idx).copied().unwrap_or(0);
        let r = right.get(idx).copied().unwrap_or(0);
        if l != r {
            return if l > r { 1 } else { -1 };
        }
    }
    if left_pre == right_pre {
        0
    } else if left_pre.is_empty() {
        1
    } else if right_pre.is_empty() {
        -1
    } else if left_pre < right_pre {
        -1
    } else {
        1
    }
}

pub fn is_newer_version(remote: &str, local: &str) -> bool {
    compare_versions(remote, local) > 0
}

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

/// 上游 services/update/update_service.dart::parseGithubRelease / fetchLatest：
/// 跳过 draft 与 prerelease，记录 published_at 供更新弹窗展示。
pub fn parse_release_meta(v: &Value) -> Value {
    let draft = v.get("draft").and_then(Value::as_bool).unwrap_or(false);
    let prerelease = v.get("prerelease").and_then(Value::as_bool).unwrap_or(false);
    let tag = v.get("tag_name").or_else(|| v.get("tagName")).and_then(Value::as_str).unwrap_or("");
    let published_at = v.get("published_at").or_else(|| v.get("publishedAt")).and_then(Value::as_str).unwrap_or("");
    json!({
        "draft": draft,
        "prerelease": prerelease,
        "eligible": !draft && !prerelease && !tag.is_empty(),
        "tag": tag,
        "publishedAt": published_at,
    })
}

/// 从 GitHub releases 列表挑首个正式版本（对齐上游 `if (draft || prerelease) continue`）。
pub fn pick_stable_release(releases: &[Value]) -> Option<Value> {
    releases.iter()
        .map(parse_release_meta)
        .find(|r| r["eligible"].as_bool().unwrap_or(false))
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
        "pickMacAsset" => json!({ "asset": pick_mac_asset(q) }),
        "pickWindowsAsset" => json!({ "asset": pick_windows_asset(q) }),
        "parseReleaseMeta" => parse_release_meta(q.get("release").unwrap_or(q)),
        "pickStableRelease" => {
            let list = q.get("releases").and_then(Value::as_array).cloned().unwrap_or_default();
            match pick_stable_release(&list) {
                Some(r) => json!({ "release": r }),
                None => json!({ "release": null }),
            }
        }
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_normalize_and_compare_match_upstream() {
        assert_eq!(normalize_version("v0.9.1"), "0.9.1");
        assert_eq!(normalize_version(" V1.2.3 "), "1.2.3");
        assert_eq!(normalize_version("1.2.3+45"), "1.2.3");
        assert_eq!(compare_versions("0.9.0", "0.9.0"), 0);
        assert_eq!(compare_versions("v0.9.0+10", "0.9.0"), 0);
        assert_eq!(compare_versions("1.2", "1.2.0"), 0);
        assert_eq!(compare_versions("1", "1.0.0"), 0);
        assert_eq!(compare_versions("", "0.0.0"), 0);
        assert_eq!(compare_versions("0.10.0", "0.9.9"), 1);
        assert_eq!(compare_versions("1.2.1000", "1.2.3"), 1);
        assert_eq!(compare_versions("1.2.3.4", "1.2.3"), 1);
        assert_eq!(compare_versions("1.0.0-beta", "1.0.0"), -1);
        assert_eq!(compare_versions("1.0.0-alpha", "1.0.0-beta"), -1);
        assert!(is_newer_version("v3.65", "v3.64"));
    }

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

    #[test]
    fn release_meta_skips_draft_and_prerelease() {
        let list = vec![
            json!({"tag_name": "v3.50-beta", "prerelease": true, "published_at": "2026-12-25T00:00:00Z"}),
            json!({"tag_name": "v3.49", "draft": false, "prerelease": false, "published_at": "2026-12-26T08:00:00Z"}),
        ];
        let picked = pick_stable_release(&list).unwrap();
        assert_eq!(picked["tag"], "v3.49");
        assert_eq!(picked["publishedAt"], "2026-12-26T08:00:00Z");
        assert_eq!(parse_release_meta(&list[0])["eligible"], false);
    }
}
