//! 上游 `models/tv_assist_contract.dart` 协议 v2 参数校验与脱敏契约（v3.26）。
//!
//! 关键约束：
//! - 二维码 secret、订阅原文、本地路径绝不写入日志、证据或手机状态 JSON；
//! - 所有 URL 候选只允许 http/https 且有 authority，并按类型限制最大长度；
//! - 字幕候选只接受 `.srt/.ass/.ssa/.vtt` 文本白名单，拒绝路径分隔符与超限字节；
//! - 弹幕 search 参数只接受 query/step 两键且拒绝控制字符；episodes/apply 必须三键且 batch>0、index>=0；
//! - 手机状态只包含有限字段，不含二维码 secret、订阅原文与成员信息。

use serde_json::{json, Value};

pub const PROTOCOL_VERSION: &str = "2";
pub const SCAN_TTL_MS: i64 = 120_000;
pub const IDLE_TTL_MS: i64 = 600_000;
pub const SESSION_TTL_MS: i64 = 1_800_000;
pub const MAX_SEARCH_LENGTH: usize = 80;
pub const MAX_IMPORT_URL_LENGTH: usize = 2048;
pub const MAX_LIVE_URL_LENGTH: usize = 2048;
pub const MAX_EPG_URL_LENGTH: usize = 2048;
pub const MAX_PLAYBACK_URL_LENGTH: usize = 2048;
pub const MAX_PUSH_TITLE_LENGTH: usize = 120;
pub const MAX_SUBTITLE_BYTES: usize = 256 * 1024;
pub const MAX_SUBTITLE_NAME_LENGTH: usize = 128;
pub const VERIFY_CODE_LENGTH: usize = 6;

pub const ACTIONS: &[&str] = &[
    "submitImport", "search", "danmaku", "direction", "confirm", "back", "pause", "resume",
    "volumeUp", "volumeDown", "previousEpisode", "nextEpisode", "submitLive", "submitEpg",
    "submitSubtitle", "pushPlayback",
];

pub const DIRECTIONS: &[&str] = &["up", "down", "left", "right", "ok"];

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

pub fn is_http_url(raw: Option<&Value>, max_len: usize) -> bool {
    let Some(v) = raw else { return false };
    let text = match v {
        Value::String(s) => s.trim().to_string(),
        Value::Null => return false,
        other => other.to_string().trim().to_string(),
    };
    if text.is_empty() || text.len() > max_len {
        return false;
    }
    let Some((scheme, rest)) = text.split_once("://") else {
        return false;
    };
    let scheme = scheme.to_lowercase();
    if scheme != "http" && scheme != "https" {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    !authority.is_empty() && !authority.contains('@') && !authority.contains(char::is_whitespace)
}

pub fn is_text_subtitle_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    for ext in [".srt", ".ass", ".ssa", ".vtt"] {
        if lower.ends_with(ext) {
            return lower.len() > ext.len();
        }
    }
    false
}

pub fn valid_subtitle_candidate(name: &str, content: &str) -> bool {
    if name.is_empty()
        || name.len() > MAX_SUBTITLE_NAME_LENGTH
        || name.contains('/')
        || name.contains('\\')
        || !is_text_subtitle_name(name)
        || content.trim().is_empty()
        || content.len() > MAX_SUBTITLE_BYTES
    {
        return false;
    }
    true
}

pub fn import_candidate(params: &Value) -> Option<Value> {
    let url = s(params, "url").trim().to_string();
    if url.is_empty() || url.len() > MAX_IMPORT_URL_LENGTH {
        return None;
    }
    let display = match url.split_once("://") {
        Some((scheme, rest)) => {
            let host = rest.split(['/', '?', '#']).next().unwrap_or("");
            if host.is_empty() { "未识别的订阅地址".to_string() } else { format!("{scheme}://{host}") }
        }
        None => "未识别的订阅地址".to_string(),
    };
    Some(json!({
        "url": url,
        "note": s(params, "note"),
        "requestId": s(params, "requestId"),
        "displaySource": display,
    }))
}

pub fn live_candidate(params: &Value) -> Option<Value> {
    let url = s(params, "url").trim().to_string();
    if !is_http_url(params.get("url"), MAX_LIVE_URL_LENGTH) {
        return None;
    }
    let display = url.split_once("://").map(|(_, r)| r.split(['/', '?', '#']).next().unwrap_or("").to_string())
        .unwrap_or_default();
    Some(json!({
        "url": url,
        "name": s(params, "name").trim(),
        "displaySource": if display.is_empty() { "未识别的直播地址".to_string() } else { display },
    }))
}

pub fn epg_candidate(params: &Value) -> Option<Value> {
    let url = s(params, "url").trim().to_string();
    if !is_http_url(params.get("url"), MAX_EPG_URL_LENGTH) {
        return None;
    }
    Some(json!({"url": url, "name": s(params, "name").trim()}))
}

pub fn subtitle_candidate(params: &Value) -> Option<Value> {
    let name = s(params, "name").trim().to_string();
    let content = s(params, "content");
    if !valid_subtitle_candidate(&name, &content) {
        return None;
    }
    Some(json!({
        "name": name,
        "content": content,
        "language": s(params, "language").trim(),
    }))
}

pub fn playback_push_candidate(params: &Value) -> Option<Value> {
    let title = s(params, "title").trim().to_string();
    let url = s(params, "url").trim().to_string();
    let pos = params.get("positionMs").and_then(Value::as_i64).unwrap_or(0);
    if !is_http_url(params.get("url"), MAX_PLAYBACK_URL_LENGTH)
        || title.is_empty()
        || title.len() > MAX_PUSH_TITLE_LENGTH
        || pos < 0
    {
        return None;
    }
    Some(json!({
        "url": url,
        "title": title,
        "episodeName": s(params, "episodeName").trim(),
        "positionMs": pos,
    }))
}

/// 返回 `None` 表示合法；否则为 `invalidParams`。
pub fn validate_params(action: &str, params: &Value) -> Option<&'static str> {
    let obj = params.as_object()?;
    let invalid = Some("invalidParams");
    match action {
        "danmaku" => {
            if s(params, "step") == "search" {
                let query = params.get("query").and_then(Value::as_str).unwrap_or("");
                if obj.len() != 2
                    || query.trim().is_empty()
                    || query.len() > MAX_SEARCH_LENGTH
                    || query.chars().any(|c| (c as u32) < 0x20 || (c as u32) == 0x7f)
                {
                    return invalid;
                }
            } else {
                let step = s(params, "step");
                let batch = params.get("batch").and_then(Value::as_i64).unwrap_or(0);
                let index = params.get("index").and_then(Value::as_i64).unwrap_or(-1);
                if (step != "episodes" && step != "apply")
                    || obj.len() != 3
                    || batch <= 0
                    || index < 0
                {
                    return invalid;
                }
            }
        }
        "search" => {
            let raw = s(params, "query");
            let query = raw.trim();
            if query.is_empty() || query.len() > MAX_SEARCH_LENGTH {
                return invalid;
            }
        }
        "direction" => {
            let dir = s(params, "direction");
            if !DIRECTIONS.contains(&dir.as_str()) {
                return invalid;
            }
        }
        "submitImport" => {
            let raw = s(params, "url");
            let url = raw.trim();
            if url.is_empty() || url.len() > MAX_IMPORT_URL_LENGTH {
                return invalid;
            }
        }
        "submitLive" => {
            if !is_http_url(params.get("url"), MAX_LIVE_URL_LENGTH) {
                return invalid;
            }
        }
        "submitEpg" => {
            if !is_http_url(params.get("url"), MAX_EPG_URL_LENGTH) {
                return invalid;
            }
        }
        "submitSubtitle" => {
            if !valid_subtitle_candidate(&s(params, "name").trim(), &s(params, "content")) {
                return invalid;
            }
        }
        "pushPlayback" => {
            let raw_title = s(params, "title");
            let title = raw_title.trim();
            let pos = params.get("positionMs");
            if !is_http_url(params.get("url"), MAX_PLAYBACK_URL_LENGTH)
                || title.is_empty()
                || title.len() > MAX_PUSH_TITLE_LENGTH
                || pos
                    .as_ref()
                    .map(|v| v.as_i64().map(|n| n < 0).unwrap_or(true))
                    .unwrap_or(false)
            {
                return invalid;
            }
        }
        "confirm" | "back" | "pause" | "resume" | "volumeUp" | "volumeDown" | "previousEpisode" | "nextEpisode" => {}
        _ => return Some("unknownAction"),
    }
    None
}

/// 手机有限状态白名单：绝不含 secret、pairingUrl、memberId、shortCode、订阅原文或本地路径。
pub fn session_to_phone_json(state: &Value) -> Value {
    let phase = s(state, "phase");
    let mut out = json!({
        "protocolVersion": PROTOCOL_VERSION,
        "phase": phase,
        "sessionId": s(state, "sessionId"),
        "tvName": s(state, "tvName"),
        "phoneLabel": s(state, "phoneLabel"),
        "remainingMs": i(state, "remainingMs"),
        "canControl": b(state, "canControl"),
        "awaitingConfirm": b(state, "awaitingConfirm"),
        "hasSubscription": b(state, "hasSubscription"),
    });
    for key in ["verifyCode", "pendingAction", "pendingRequestId"] {
        let val = s(state, key);
        if !val.is_empty() {
            out[key] = json!(val);
        }
    }
    // 上游 `TvAssistSessionState.toJson`：pendingSinceMs > 0 才写入。
    let pending_since_ms = i(state, "pendingSinceMs");
    if pending_since_ms > 0 {
        out["pendingSinceMs"] = json!(pending_since_ms);
    }
    out
}

pub fn pairing_to_qr_payload(info: &Value) -> String {
    format!("misatv://assist?session={}&secret={}", s(info, "sessionId"), s(info, "secret"))
}

pub fn pairing_to_tv_json(info: &Value) -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "sessionId": s(info, "sessionId"),
        "pairingUrl": s(info, "pairingUrl"),
        "shortCode": s(info, "shortCode"),
        "expiresAtMs": i(info, "expiresAtMs"),
        "tvName": s(info, "tvName"),
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let params = q.get("params").unwrap_or(&Value::Null);
    match action.as_str() {
        "importCandidate" => import_candidate(params).map_or(Value::Null, |v| v),
        "liveCandidate" => live_candidate(params).map_or(Value::Null, |v| v),
        "epgCandidate" => epg_candidate(params).map_or(Value::Null, |v| v),
        "subtitleCandidate" => subtitle_candidate(params).map_or(Value::Null, |v| v),
        "playbackPushCandidate" => playback_push_candidate(params).map_or(Value::Null, |v| v),
        "validateParams" => match validate_params(&s(q, "tvAction"), params) {
            None => json!({"ok": true, "reason": "none"}),
            Some(reason) => json!({"ok": false, "reason": reason}),
        },
        "sessionToPhoneJson" => session_to_phone_json(params),
        "pairingToQrPayload" => json!({"payload": pairing_to_qr_payload(params)}),
        "pairingToTvJson" => pairing_to_tv_json(params),
        "isHttpUrl" => json!({"valid": is_http_url(params.get("url"), i(q, "maxLength").max(1) as usize)}),
        "isTextSubtitleName" => json!({"valid": is_text_subtitle_name(&s(params, "name"))}),
        _ => json!({"ok": false, "reason": "unknownAction"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_reject_unsafe_urls_and_subtitle_names() {
        assert!(live_candidate(&json!({"url": "https://live.example/a.m3u8", "name": "CCTV"})).is_some());
        assert!(live_candidate(&json!({"url": "file:///C:/secret"})).is_none());
        assert!(epg_candidate(&json!({"url": "http://epg.example/xmltv.xml"})).is_some());
        assert!(epg_candidate(&json!({"url": "ftp://epg.example/xmltv.xml"})).is_none());
        assert!(subtitle_candidate(&json!({"name": "../a.srt", "content": "1"})).is_none());
        assert!(subtitle_candidate(&json!({"name": "a.mp4", "content": "1"})).is_none());
        assert!(subtitle_candidate(&json!({"name": "中文.srt", "content": "1\n00:00:00,000 --> 00:00:01,000\nHi"})).is_some());
    }

    #[test]
    fn validate_params_enforces_exact_key_sets() {
        assert_eq!(validate_params("danmaku", &json!({"step": "search", "query": "abc", "extra": 1})), Some("invalidParams"));
        assert_eq!(validate_params("danmaku", &json!({"step": "search", "query": "a\u{0007}b"})), Some("invalidParams"));
        assert_eq!(validate_params("danmaku", &json!({"step": "episodes", "batch": 1, "index": 0})), None);
        assert_eq!(validate_params("danmaku", &json!({"step": "apply", "batch": 0, "index": 0})), Some("invalidParams"));
        assert_eq!(validate_params("pushPlayback", &json!({"url": "https://v.example/1.mp4", "title": "t", "positionMs": -1})), Some("invalidParams"));
        assert_eq!(validate_params("pushPlayback", &json!({"url": "https://v.example/1.mp4", "title": "t", "positionMs": 100})), None);
    }

    #[test]
    fn phone_state_never_leaks_secret_or_subscription() {
        let state = json!({
            "phase": "connected", "sessionId": "s1", "secret": "TOP-SECRET",
            "pairingUrl": "http://127.0.0.1:9979/p?secret=TOP-SECRET",
            "memberId": "m1", "shortCode": "123456", "tvName": "客厅电视",
            "verifyCode": "654321", "canControl": true, "remainingMs": 60000,
            "awaitingConfirm": false, "hasSubscription": true, "message": "sub://secret-url"
        });
        let phone = session_to_phone_json(&state);
        assert_eq!(phone["protocolVersion"], "2");
        assert_eq!(phone["verifyCode"], "654321");
        assert!(phone.get("secret").is_none());
        assert!(phone.get("pairingUrl").is_none());
        assert!(phone.get("memberId").is_none());
        assert!(phone.get("shortCode").is_none());
        assert!(phone.get("message").is_none());
        let qr = pairing_to_qr_payload(&json!({"sessionId": "s1", "secret": "SECRET", "pairingUrl": "http://x"}));
        assert_eq!(qr, "misatv://assist?session=s1&secret=SECRET");
        assert!(!qr.contains("http://x"));
    }

    #[test]
    fn phone_state_includes_pending_since_ms_only_when_positive() {
        let state = json!({"phase": "connected", "pendingSinceMs": 1750000000000_i64});
        assert_eq!(session_to_phone_json(&state)["pendingSinceMs"], 1750000000000_i64);
        assert!(session_to_phone_json(&json!({"phase": "connected"})).get("pendingSinceMs").is_none());
    }
}
