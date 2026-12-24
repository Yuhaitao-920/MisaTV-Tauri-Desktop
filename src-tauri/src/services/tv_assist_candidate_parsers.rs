//! 上游 `models/tv_assist_contract.dart` 剩余 5 项 `tryFromParams` 候选构造器（v3.29）。
//!
//! 覆盖 `TvAssistImportCandidate`、`TvAssistLiveCandidate`、`TvAssistEpgCandidate`、
//! `TvAssistSubtitleCandidate`、`TvAssistPlaybackPush`。严格复用协议 v2 的
//! http/https + authority URL 门禁、字幕文本白名单与 UTF-8 字节上限；
//! 字幕内容只在内存中传递，绝不落盘、不回显路径。

use serde_json::{json, Value};

use super::tv_assist_contract_v2::{
    is_http_url, is_text_subtitle_name, MAX_EPG_URL_LENGTH, MAX_IMPORT_URL_LENGTH,
    MAX_LIVE_URL_LENGTH, MAX_PLAYBACK_URL_LENGTH, MAX_PUSH_TITLE_LENGTH, MAX_SUBTITLE_BYTES,
    MAX_SUBTITLE_NAME_LENGTH,
};

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}
fn s_raw(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(x)) => x.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

/// 对齐 `TvAssistImportCandidate.tryFromParams`：url trim 非空且不超过 2048 字符。
pub fn import_try_from_params(params: &Value) -> Option<Value> {
    let url = s(params, "url");
    if url.is_empty() || url.chars().count() > MAX_IMPORT_URL_LENGTH {
        return None;
    }
    Some(json!({
        "url": url,
        "note": s_raw(params, "note"),
        "requestId": s_raw(params, "requestId"),
    }))
}

/// 对齐 `TvAssistLiveCandidate.tryFromParams`：http/https + authority、<= 2048。
pub fn live_try_from_params(params: &Value) -> Option<Value> {
    let url = s(params, "url");
    if !is_http_url(params.get("url"), MAX_LIVE_URL_LENGTH) {
        return None;
    }
    Some(json!({ "url": url, "name": s(params, "name") }))
}

/// 对齐 `TvAssistEpgCandidate.tryFromParams`：http/https + authority、<= 2048。
pub fn epg_try_from_params(params: &Value) -> Option<Value> {
    let url = s(params, "url");
    if !is_http_url(params.get("url"), MAX_EPG_URL_LENGTH) {
        return None;
    }
    Some(json!({ "url": url, "name": s(params, "name") }))
}

/// 对齐 `TvAssistSubtitleCandidate.tryFromParams`：
/// 文件名白名单 `.srt/.ass/.ssa/.vtt` + 无路径分隔符 + UTF-8 内容 <= 256 KiB。
pub fn subtitle_try_from_params(params: &Value) -> Option<Value> {
    let name = s(params, "name");
    let content = s_raw(params, "content");
    if name.is_empty()
        || name.chars().count() > MAX_SUBTITLE_NAME_LENGTH
        || name.contains('/')
        || name.contains('\\')
        || !is_text_subtitle_name(&name)
        || content.trim().is_empty()
        || content.len() > MAX_SUBTITLE_BYTES
    {
        return None;
    }
    Some(json!({
        "name": name,
        "content": content,
        "language": s(params, "language"),
    }))
}

/// 对齐 `TvAssistPlaybackPush.tryFromParams`：URL、标题非空 <=120、positionMs >= 0。
pub fn playback_push_try_from_params(params: &Value) -> Option<Value> {
    let title = s(params, "title");
    let url = s(params, "url");
    let position = params
        .get("positionMs")
        .and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)))
        .unwrap_or(0);
    if !is_http_url(params.get("url"), MAX_PLAYBACK_URL_LENGTH)
        || title.is_empty()
        || title.chars().count() > MAX_PUSH_TITLE_LENGTH
        || position < 0
    {
        return None;
    }
    Some(json!({
        "url": url,
        "title": title,
        "episodeName": s(params, "episodeName"),
        "positionMs": position,
    }))
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("all");
    let params = q.get("params").unwrap_or(q);
    let candidate = match action {
        "import" | "importCandidate" => import_try_from_params(params),
        "live" | "liveCandidate" => live_try_from_params(params),
        "epg" | "epgCandidate" => epg_try_from_params(params),
        "subtitle" | "subtitleCandidate" => subtitle_try_from_params(params),
        "playbackPush" | "pushPlayback" => playback_push_try_from_params(params),
        _ => {
            let import = import_try_from_params(params);
            let live = live_try_from_params(params);
            let epg = epg_try_from_params(params);
            let subtitle = subtitle_try_from_params(params);
            let playback_push = playback_push_try_from_params(params);
            return json!({
                "import": import,
                "live": live,
                "epg": epg,
                "subtitle": subtitle,
                "playbackPush": playback_push,
            });
        }
    };
    json!({ "candidate": candidate, "accepted": candidate.is_some() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_accepts_non_http_url_within_limit() {
        assert!(import_try_from_params(
            &json!({"url": "tvbox://sub/abc", "note": "n", "requestId": "r"})
        )
        .is_some());
        assert!(import_try_from_params(&json!({"url": "   "})).is_none());
        assert!(import_try_from_params(&json!({"url": "x".repeat(2049)})).is_none());
    }

    #[test]
    fn live_and_epg_require_http_authority() {
        let p = json!({"url": "https://live.example/a.m3u8", "name": "CCTV"});
        assert_eq!(live_try_from_params(&p).unwrap()["name"], "CCTV");
        assert_eq!(
            epg_try_from_params(&p).unwrap()["url"],
            "https://live.example/a.m3u8"
        );
        assert!(live_try_from_params(&json!({"url": "file:///C:/a.m3u8"})).is_none());
        assert!(epg_try_from_params(&json!({"url": "javascript:alert(1)"})).is_none());
    }

    #[test]
    fn subtitle_rejects_paths_and_non_text_extensions() {
        assert!(subtitle_try_from_params(
            &json!({"name": "zh.srt", "content": "1\n00:00:00,000 --> 00:00:01,000\nHi"})
        )
        .is_some());
        assert!(subtitle_try_from_params(&json!({"name": ".srt", "content": "x"})).is_none());
        assert!(subtitle_try_from_params(&json!({"name": "../a.ass", "content": "x"})).is_none());
        assert!(subtitle_try_from_params(&json!({"name": "a.mp4", "content": "x"})).is_none());
        assert!(subtitle_try_from_params(&json!({"name": "a.vtt", "content": "   "})).is_none());
    }

    #[test]
    fn playback_push_validates_title_position_and_url() {
        let p = json!({"url": "https://v.example/1.mp4", "title": "Movie", "episodeName": "E1", "positionMs": 1500});
        let r = playback_push_try_from_params(&p).unwrap();
        assert_eq!(r["positionMs"], 1500);
        assert_eq!(r["episodeName"], "E1");
        assert!(playback_push_try_from_params(
            &json!({"url": "https://v.example/1.mp4", "title": "T", "positionMs": -1})
        )
        .is_none());
        assert!(playback_push_try_from_params(
            &json!({"url": "https://v.example/1.mp4", "title": ""})
        )
        .is_none());
    }
}
