//! 媒体服务器历史独立播放门禁（对齐上游 `lib/ui/raw_play.dart::openMediaServerHistory`）。
//!
//! - 服务器历史只依赖当前成员的本地记录，不要求开启远端进度同步；
//! - 成员媒体库门禁优先：无权限直接给出上游文案；
//! - 历史条目必须与 sourceKey / itemId 严格一致且通过家庭可见性检查；
//! - 独立播放窗口回传的记录可能没有 URL，旧记录也可能含过期的取流会话，
//!   因此播放前重新解析服务器来源，不直接信任历史里的 URL。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn handle(q: &Value) -> Value {
    let member = q.get("member");
    let settings = q.get("settings").unwrap_or(&Value::Null);
    let item = q.get("history");
    let source_key = s(q, "sourceKey");
    let item_id = s(q, "itemId");

    let allowed = settings.get("allowedMembers")
        .and_then(Value::as_array)
        .map(|a| match member {
            None | Some(Value::Null) => false,
            Some(m) => a.contains(m),
        })
        .unwrap_or(true);
    if !allowed {
        let reason = s(settings, "blockedReason");
        return json!({ "ok": false, "reason": if reason.is_empty() { "当前档案无权访问媒体库" } else { reason } });
    }
    let Some(hist) = item.and_then(Value::as_object) else {
        return json!({ "ok": false, "reason": "当前档案找不到这条观看记录" });
    };
    let hist_val = Value::Object(hist.clone());
    let match_ok = s(&hist_val, "sourceKey") == source_key
        && s(&hist_val, "vodId") == item_id
        && !source_key.is_empty()
        && !item_id.is_empty();
    let family_allows = q.get("familyAllowsHistory").and_then(Value::as_bool).unwrap_or(true);
    if !match_ok || !family_allows {
        return json!({ "ok": false, "reason": "当前档案找不到这条观看记录" });
    }
    if !source_key.starts_with("media:") {
        return json!({ "ok": false, "reason": "不是媒体服务器历史记录" });
    }
    json!({
        "ok": true,
        "sourceKey": source_key,
        "itemId": item_id,
        "fromStart": q.get("fromStart").and_then(Value::as_bool).unwrap_or(false),
        "reopenFromServer": true,
        "trustHistoryUrl": false,
        "reason": "",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_gate_and_strict_history_match() {
        let base = json!({
            "member": "kid",
            "settings": { "allowedMembers": ["adult"], "blockedReason": "儿童档案不可访问媒体库" },
            "sourceKey": "media:srv:1",
            "itemId": "item-7",
            "history": { "sourceKey": "media:srv:1", "vodId": "item-7" }
        });
        assert_eq!(handle(&base)["reason"], "儿童档案不可访问媒体库");
        let mut ok = base.clone();
        ok["settings"] = json!({ "allowedMembers": ["kid"] });
        assert_eq!(handle(&ok)["ok"], true);
        assert_eq!(handle(&ok)["trustHistoryUrl"], false);
        ok["history"]["vodId"] = json!("item-8");
        assert_eq!(handle(&ok)["reason"], "当前档案找不到这条观看记录");
    }

    #[test]
    fn rejects_non_media_source() {
        let r = handle(&json!({ "sourceKey": "site:1", "itemId": "a", "history": {"sourceKey":"site:1","vodId":"a"} }));
        assert_eq!(r["reason"], "不是媒体服务器历史记录");
    }
}
