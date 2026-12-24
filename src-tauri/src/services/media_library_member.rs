//! 私人媒体库成员门禁（对齐上游 `services/media/media_library_service.dart`）。
//!
//! 标准档案可访问私人媒体库；儿童档案仅在 `allowChildMembers` 开启时允许，
//! 未识别成员一律拒绝，避免跨档案泄露私人视频。

use serde_json::{json, Value};

pub fn media_library_allows_member(allow_child_members: bool, member_kind: &str) -> bool {
    let kind = member_kind.trim().to_ascii_lowercase();
    if kind.is_empty() {
        return false;
    }
    if kind == "standard" || kind == "adult" {
        return true;
    }
    allow_child_members
}

pub fn media_library_blocked_reason(allow_child_members: bool, member_kind: &str) -> String {
    let kind = member_kind.trim().to_ascii_lowercase();
    if kind.is_empty() {
        return "未识别当前成员，私人媒体库不可用".to_string();
    }
    if kind == "standard" || kind == "adult" {
        return String::new();
    }
    if !allow_child_members {
        return "当前为儿童档案，私人媒体库默认隐藏。可由成人档案在“本地视频”中允许。".to_string();
    }
    String::new()
}

pub fn handle(args: &Value) -> Value {
    let allow_child = args
        .get("allowChildMembers")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let kind = args.get("memberKind").and_then(Value::as_str).unwrap_or("");
    json!({
        "allowed": media_library_allows_member(allow_child, kind),
        "reason": media_library_blocked_reason(allow_child, kind),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates_child_member() {
        assert!(media_library_allows_member(false, "standard"));
        assert!(!media_library_allows_member(false, "child"));
        assert!(media_library_allows_member(true, "child"));
        assert!(!media_library_allows_member(true, ""));
        assert!(media_library_blocked_reason(false, "child").contains("儿童档案"));
        assert_eq!(media_library_blocked_reason(false, "standard"), "");
    }
}
