//! 对齐上游 `ui/widgets/live_catchup_sheet.dart`：频道节目单 + 回看入口决策。
//! 节目单始终可看；仅当频道声明 catchup/catchup-source 且节目已结束或正在播时
//! 才显示「回看 / 从头看」。频道头合并遵循同播放器 UA 优先级。
use serde_json::{json, Value};

use super::catchup::{build_catchup_url, CatchupProgram};
use super::text_utils::{split_url_headers, split_url_headers_clean};

fn str_field<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(Value::as_str).unwrap_or("")
}

fn header_value(headers: &Value, want_lower: &str) -> String {
    headers
        .as_object()
        .and_then(|m| {
            m.iter().find(|(k, _)| k.eq_ignore_ascii_case(want_lower))
        })
        .and_then(|(_, v)| v.as_str())
        .unwrap_or("")
        .to_string()
}

/// 对齐 `_channelHeaders`：channel.header > inline > 频道 UA（仅无同名 UA 时）> Referer/Origin。
pub fn channel_headers(channel: &Value, raw_line_url: &str, policy: &Value) -> Value {
    let clean = split_url_headers_clean(raw_line_url);
    let inline = split_url_headers(raw_line_url);
    let mut out = serde_json::Map::new();
    if let Some(ch) = channel.get("header").and_then(Value::as_object) {
        for (k, v) in ch {
            out.insert(k.clone(), v.clone());
        }
    }
    if let Some(inl) = inline.as_object() {
        for (k, v) in inl {
            out.insert(k.clone(), v.clone());
        }
    }
    let ch_ua = str_field(channel, "ua");
    if !ch_ua.is_empty()
        && header_value(&Value::Object(out.clone()), "user-agent").is_empty()
    {
        out.insert("User-Agent".into(), json!(ch_ua));
    }
    for (field, canonical) in [("referer", "Referer"), ("origin", "Origin")] {
        let v = str_field(channel, field);
        if !v.is_empty() {
            out.insert(canonical.into(), json!(v));
        }
    }
    // 与直播播放器同一套自定义 UA 优先级：命中的接口规则 > 已有 UA > 全局默认。
    let mut headers = Value::Object(out);
    if let Some(rule_ua) = super::live_ua_policy::match_rule(&clean, policy) {
        if !rule_ua.is_empty() {
            headers = super::live_ua_policy::with_live_header(&headers, &rule_ua);
        }
    } else if super::live_ua_policy::live_header_value(&headers, "user-agent").is_empty() {
        let fallback = super::live_ua_policy::resolve(&clean, "", policy);
        if !fallback.is_empty() {
            headers = super::live_ua_policy::with_live_header(&headers, &fallback);
        }
    }
    headers
}

pub fn program_row(program: &Value, now_ms: i64, supported: bool) -> Value {
    let start = program.get("startMs").and_then(Value::as_i64).unwrap_or(0);
    let end = program.get("endMs").and_then(Value::as_i64).unwrap_or(0);
    let past = end <= now_ms;
    let current = start <= now_ms && now_ms < end;
    let can_catchup = supported && (past || current);
    let label = if can_catchup {
        if current { "从头看" } else { "回看" }
    } else if current {
        "直播中"
    } else if past {
        "已结束"
    } else {
        "未开始"
    };
    json!({
        "title": str_field(program, "title"),
        "startMs": start,
        "endMs": end,
        "range": str_field(program, "range"),
        "past": past,
        "current": current,
        "canCatchup": can_catchup,
        "actionLabel": label,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("sheet");
    let channel = q.get("channel").cloned().unwrap_or_else(|| json!({}));
    let programs = q
        .get("programs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let now_ms = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    let catchup_type = str_field(&channel, "catchupType");
    let catchup_source = str_field(&channel, "catchupSource");
    let supported = !catchup_type.trim().is_empty() || !catchup_source.trim().is_empty();
    let policy = q.get("policy")
        .map(|p| super::live_ua_policy::parse_policy(p))
        .unwrap_or_else(|| json!({ "defaultUa": "", "rules": [] }));

    match action {
        "headers" => channel_headers(&channel, str_field(q, "rawLine"), &policy),
        "programRow" => program_row(
            q.get("program").unwrap_or(&json!({})),
            now_ms,
            supported,
        ),
        "catchupUrl" => {
            let empty = json!({});
            let program = q.get("program").unwrap_or(&empty);
            let start = program.get("startMs").and_then(Value::as_i64).unwrap_or(0);
            let end = program.get("endMs").and_then(Value::as_i64).unwrap_or(0);
            let live_url = str_field(q, "liveUrl");
            let tz = q.get("tzOffsetSec").and_then(Value::as_i64).unwrap_or(0);
            match build_catchup_url(
                live_url,
                catchup_source,
                catchup_type,
                CatchupProgram { start_ms: start, end_ms: end },
                now_ms,
                tz,
            ) {
                Some(r) => json!({ "url": r.url, "kind": r.kind, "supported": supported }),
                None => json!({
                    "url": "",
                    "kind": "",
                    "supported": supported,
                    "error": if supported {
                        format!("这个节目的回看地址无法生成（{}）",
                            if catchup_type.trim().is_empty() { "未声明类型" } else { catchup_type })
                    } else {
                        "该频道未提供直播回看".to_string()
                    }
                }),
            }
        }
        _ => {
            let rows: Vec<Value> = programs
                .iter()
                .map(|p| program_row(p, now_ms, supported))
                .collect();
            json!({
                "title": format!("{} · 节目单", str_field(&channel, "name")),
                "supported": supported,
                "notice": if supported { "" } else { "该频道未声明回看能力，只能查看节目单。" },
                "programCount": rows.len(),
                "rows": rows,
                "headers": channel_headers(&channel, str_field(q, "rawLine"), &policy),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_channel_only_views_epg() {
        let q = json!({
            "channel": {"name": "CCTV1"},
            "nowMs": 1000,
            "programs": [
                {"title": "过去", "startMs": 0, "endMs": 500},
                {"title": "正在", "startMs": 900, "endMs": 2000},
                {"title": "未来", "startMs": 3000, "endMs": 4000}
            ]
        });
        let r = handle(&q);
        assert_eq!(r["supported"], false);
        assert_eq!(r["rows"][0]["actionLabel"], "已结束");
        assert_eq!(r["rows"][1]["actionLabel"], "直播中");
        assert_eq!(r["rows"][2]["actionLabel"], "未开始");
        assert!(r["notice"].as_str().unwrap().contains("只能查看节目单"));
    }

    #[test]
    fn supported_channel_allows_past_and_current() {
        let q = json!({
            "channel": {"name": "CCTV1", "catchupType": "append", "catchupSource": "?utc=${utc}"},
            "nowMs": 1000,
            "programs": [
                {"title": "过去", "startMs": 0, "endMs": 500},
                {"title": "正在", "startMs": 900, "endMs": 2000},
                {"title": "未来", "startMs": 3000, "endMs": 4000}
            ]
        });
        let r = handle(&q);
        assert_eq!(r["rows"][0]["actionLabel"], "回看");
        assert_eq!(r["rows"][1]["actionLabel"], "从头看");
        assert_eq!(r["rows"][2]["actionLabel"], "未开始");
    }

    #[test]
    fn channel_headers_merges_without_duplicate_ua() {
        let channel = json!({
            "header": {"user-agent": "ChannelUA"},
            "ua": "FallbackUA",
            "referer": "https://ref.example/",
            "origin": "https://origin.example"
        });
        let h = channel_headers(&channel, "https://live.example/1.m3u8@Referer=https://inline/", &json!({ "defaultUa": "", "rules": [] }));
        assert_eq!(h["user-agent"], "ChannelUA");
        assert_eq!(h["Referer"], "https://ref.example/");
        assert_eq!(h["Origin"], "https://origin.example");
    }

    #[test]
    fn channel_headers_uses_channel_ua_when_absent() {
        let h = channel_headers(&json!({"ua": "CCTV-UA"}), "https://live.example/1.m3u8", &json!({ "defaultUa": "", "rules": [] }));
        assert_eq!(h["User-Agent"], "CCTV-UA");
    }

    #[test]
    fn catchup_failure_message_matches_upstream() {
        let r = handle(&json!({
            "action": "catchupUrl",
            "channel": {"catchupType": "shift"},
            "liveUrl": "not-a-url",
            "program": {"startMs": 0, "endMs": 1000},
            "nowMs": 2000
        }));
        assert_eq!(r["url"], "");
        assert!(r["error"].as_str().unwrap().contains("shift"));
    }
}
