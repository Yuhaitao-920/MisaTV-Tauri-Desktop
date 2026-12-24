//! 对齐上游 `models/viewer_identity.dart`：成员身份、家长限制、来源/剧集安全引用。
//! 原始定位信息只留在进程内受控注册表，序列化仅输出 sha256 安全引用。
use once_cell::sync::Lazy;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::sync::Mutex;

static SAFE_ID_REGISTRY: Lazy<Mutex<VecDeque<(String, String)>>> =
    Lazy::new(|| Mutex::new(VecDeque::new()));
static SAFE_SOURCE_REGISTRY: Lazy<Mutex<VecDeque<(String, Value)>>> =
    Lazy::new(|| Mutex::new(VecDeque::new()));

pub fn sha256_hex(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    let digest = h.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn safe_digest(prefix: &str, input: &str) -> String {
    format!("{prefix}-{}", &sha256_hex(input)[..32])
}

pub fn is_safe_id_ref(prefix: &str, value: &str) -> bool {
    if value.len() != prefix.len() + 33 || !value.starts_with(prefix) {
        return false;
    }
    let suffix = &value[prefix.len() + 1..];
    suffix.len() == 32 && suffix.bytes().all(|b| b.is_ascii_hexdigit())
}

/// 已是安全引用时原样返回，避免跨进程二次摘要漂移。
pub fn register_safe_id(prefix: &str, raw: &str) -> String {
    if raw.is_empty() || is_safe_id_ref(prefix, raw) {
        return raw.to_string();
    }
    let reference = safe_digest(prefix, raw);
    if let Ok(mut reg) = SAFE_ID_REGISTRY.lock() {
        if reg.len() >= 8192 {
            reg.pop_front();
        }
        if let Some(pos) = reg.iter().position(|(k, _)| k == &reference) {
            reg.remove(pos);
        }
        reg.push_back((reference.clone(), raw.to_string()));
    }
    reference
}

pub fn resolve_safe_id(value: &str) -> String {
    if let Ok(reg) = SAFE_ID_REGISTRY.lock() {
        if let Some((_, raw)) = reg.iter().rev().find(|(k, _)| k == value) {
            return raw.clone();
        }
    }
    value.to_string()
}

pub fn debug_reset_registries() {
    if let Ok(mut a) = SAFE_ID_REGISTRY.lock() {
        a.clear();
    }
    if let Ok(mut b) = SAFE_SOURCE_REGISTRY.lock() {
        b.clear();
    }
}

pub fn register_source_ref(source: &Value) -> String {
    let r = source.safe_ref();
    if let Ok(mut reg) = SAFE_SOURCE_REGISTRY.lock() {
        if reg.len() >= 4096 {
            reg.pop_front();
        }
        if let Some(pos) = reg.iter().position(|(k, _)| k == &r) {
            reg.remove(pos);
        }
        reg.push_back((r.clone(), source.clone()));
    }
    r
}

pub trait SourceRefExt {
    fn safe_ref(&self) -> String;
}

impl SourceRefExt for Value {
    fn safe_ref(&self) -> String {
        let profile = str_field(self, "profileId");
        let kind = str_field(self, "sourceType");
        let key = str_field(self, "rawKey");
        let opaque = str_field(self, "opaqueRef");
        let basis = if !key.is_empty() {
            key
        } else if !opaque.is_empty() {
            opaque
        } else {
            String::new()
        };
        safe_digest("src", &format!("{profile}\u{1f}{kind}\u{1f}{basis}"))
    }
}

fn str_field(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn i64_field(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn bool_field(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(default)
}

pub fn default_restriction() -> Value {
    json!({ "maxRating": 18, "allowDownloads": true, "allowSearch": true })
}

pub fn restriction_tighter_with(device: &Value, member: &Value) -> Value {
    let d_max = device.get("maxRating").and_then(Value::as_i64).unwrap_or(18);
    let m_max = member.get("maxRating").and_then(Value::as_i64).unwrap_or(18);
    json!({
        "maxRating": d_max.min(m_max),
        "allowDownloads": bool_field(device, "allowDownloads", true) && bool_field(member, "allowDownloads", true),
        "allowSearch": bool_field(device, "allowSearch", true) && bool_field(member, "allowSearch", true),
    })
}

pub fn requires_parental_verification(profile: &Value, leaving_child: bool, relaxing: bool) -> bool {
    str_field(profile, "kind") == "child" && (leaving_child || relaxing)
}

pub fn profile_can_delete(profile: &Value) -> bool {
    str_field(profile, "id") != "viewer-default"
}

pub fn profile_effective_restriction(profile: &Value, device_minimum: &Value) -> Value {
    let empty = json!({});
    let member = profile.get("memberRestriction").unwrap_or(&empty);
    restriction_tighter_with(device_minimum, member)
}

/// 对齐上游 `SourceRef.encodeKey / tryDecodeKey`。
pub fn encode_source_key(source: &Value) -> String {
    let arr = json!([
        str_field(source, "profileId"),
        str_field(source, "sourceType"),
        str_field(source, "rawKey"),
        str_field(source, "opaqueRef"),
        i64_field(source, "profileSeq"),
    ]);
    arr.to_string()
}

pub fn decode_source_key(raw: &str) -> Option<Value> {
    let arr: Value = serde_json::from_str(raw).ok()?;
    let a = arr.as_array()?;
    if a.len() != 5 || a.iter().any(|v| !v.is_string() && !v.is_i64()) {
        return None;
    }
    Some(json!({
        "profileId": a[0].as_str().unwrap_or(""),
        "sourceType": a[1].as_str().unwrap_or("unknown"),
        "rawKey": a[2].as_str().unwrap_or(""),
        "opaqueRef": a[3].as_str().unwrap_or(""),
        "profileSeq": a[4].as_i64().unwrap_or(0),
    }))
}

pub fn split_progress_conflicts(source_pos: Option<i64>, canonical_pos: Option<i64>) -> bool {
    match (source_pos, canonical_pos) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    }
}

pub fn handle(q: &Value) -> Value {
    let action = str_field(q, "action");
    match action.as_str() {
        "registerSafeId" => {
            let prefix = str_field(q, "prefix");
            let raw = str_field(q, "raw");
            json!({ "safeId": register_safe_id(&prefix, &raw) })
        }
        "resolveSafeId" => json!({ "raw": resolve_safe_id(&str_field(q, "value")) }),
        "safeDigest" => {
            json!({ "safeId": safe_digest(&str_field(q, "prefix"), &str_field(q, "input")) })
        }
        "restriction" => {
            let empty = json!({});
            let device = q.get("deviceMinimum").unwrap_or(&empty);
            let member = q.get("memberRestriction").unwrap_or(&empty);
            json!({ "effective": restriction_tighter_with(device, member) })
        }
        "profile" => {
            let empty = json!({});
            let profile = q.get("profile").unwrap_or(&empty);
            let device = q.get("deviceMinimum").unwrap_or(&empty);
            json!({
                "canDelete": profile_can_delete(profile),
                "requiresParentalVerification": requires_parental_verification(
                    profile,
                    q.get("leavingChildProfile").and_then(Value::as_bool).unwrap_or(false),
                    q.get("relaxingFilter").and_then(Value::as_bool).unwrap_or(false),
                ),
                "effectiveRestriction": profile_effective_restriction(profile, device),
            })
        }
        "sourceRef" => {
            let empty = json!({});
            let src = q.get("source").unwrap_or(&empty);
            json!({
                "safeRef": register_source_ref(src),
                "encodedKey": encode_source_key(src),
            })
        }
        "decodeSourceKey" => match q.get("key").and_then(Value::as_str).and_then(decode_source_key) {
            Some(v) => json!({ "ok": true, "source": v }),
            None => json!({ "ok": false, "error": "无效的来源身份键" }),
        },
        "conflict" => json!({
            "conflict": split_progress_conflicts(
                q.get("sourcePositionMs").and_then(Value::as_i64),
                q.get("canonicalPositionMs").and_then(Value::as_i64),
            )
        }),
        _ => json!({ "error": "unknown viewer_identity action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_id_register_and_idempotent() {
        debug_reset_registries();
        let r = register_safe_id("sess", "raw-session-1");
        assert!(is_safe_id_ref("sess", &r));
        assert_eq!(r.len(), "sess".len() + 1 + 32);
        assert_eq!(register_safe_id("sess", &r), r);
        assert_eq!(resolve_safe_id(&r), "raw-session-1");
        assert_eq!(resolve_safe_id("sess-unknown"), "sess-unknown");
    }

    #[test]
    fn restriction_only_tightens() {
        let device = json!({ "maxRating": 12, "allowDownloads": false, "allowSearch": true });
        let member = json!({ "maxRating": 18, "allowDownloads": true, "allowSearch": false });
        assert_eq!(
            restriction_tighter_with(&device, &member),
            json!({ "maxRating": 12, "allowDownloads": false, "allowSearch": false })
        );
    }

    #[test]
    fn child_profile_verification() {
        let child = json!({ "id": "viewer-1", "kind": "child" });
        assert!(requires_parental_verification(&child, true, false));
        assert!(requires_parental_verification(&child, false, true));
        assert!(!requires_parental_verification(&child, false, false));
        assert!(profile_can_delete(&child));
        assert!(!profile_can_delete(&json!({ "id": "viewer-default" })));
    }

    #[test]
    fn source_key_roundtrip_and_digest() {
        let src = json!({ "profileId": "p1", "sourceType": "cms", "rawKey": "site|vod", "opaqueRef": "", "profileSeq": 3 });
        let key = encode_source_key(&src);
        let decoded = decode_source_key(&key).unwrap();
        assert_eq!(decoded["rawKey"], "site|vod");
        assert_eq!(decoded["profileSeq"], 3);
        assert_ne!(src.safe_ref(), key);
        assert!(decode_source_key("not-json").is_none());
    }

    #[test]
    fn conflict_requires_both_positions() {
        assert!(split_progress_conflicts(Some(1000), Some(2000)));
        assert!(!split_progress_conflicts(Some(1000), Some(1000)));
        assert!(!split_progress_conflicts(Some(1000), None));
    }
}
