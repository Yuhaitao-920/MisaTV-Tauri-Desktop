//! 上游 `media/**` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `LocalMediaIndex.entryByResource` / `resolveWorkId`、
//! `LocalMediaIndexer.flushProgress`、`MediaLibraryController.rootStateOf` /
//! `unlinkVersion`、`MediaServerService.chapterImageUrl` / `fetchTimeline` /
//! `probeCapabilities` / `trickplaySheetUrl`、`MediaServerSyncDocument.queueOf`、
//! `MediaServerSyncService.bindingFor` / `reportPlaybackEnded`。
//! 关键约束：别名解析最多 8 跳防环、媒体服务器 URL 严格编码且空 ID 返回空串、
//! 无痕或未授权禁止上报、解绑修正携带成员与资源身份。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn normalize_base(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

fn encode_component(raw: &str) -> String {
    let mut out = String::new();
    for byte in raw.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub fn entry_by_resource<'a>(entries: &'a [Value], resource_ref: &str) -> Option<&'a Value> {
    entries.iter().find(|e| s(e, "resourceRef") == resource_ref)
}

/// 对齐 `LocalMediaIndex.resolveWorkId`：最多跟随 8 次别名，遇环或自指停止。
pub fn resolve_work_id(work_id: &str, aliases: &Value) -> String {
    let mut current = work_id.to_string();
    for _ in 0..8 {
        let Some(next) = aliases.get(&current).and_then(Value::as_str) else {
            return current;
        };
        if next == current {
            return current;
        }
        current = next.to_string();
    }
    current
}

pub fn flush_progress(discovered: i64, reused: i64, parsed: i64, first_batch_count: i64) -> Value {
    json!({"discovered": discovered, "reused": reused, "parsed": parsed, "firstBatchCount": first_batch_count})
}

pub fn root_state_of(root_states: &Value, entry: &Value) -> String {
    root_states
        .get(s(entry, "rootKey"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string()
}

pub fn unlink_version(entry: &Value, member_id: &str) -> Value {
    json!({
        "type": "unlinkVersion",
        "resourceRef": s(entry, "resourceRef"),
        "workId": s(entry, "workId"),
        "memberId": member_id,
    })
}

pub fn chapter_image_url(base_url: &str, item_id: &str, index: i64, width: i64) -> String {
    if item_id.trim().is_empty() || index < 0 || width <= 0 {
        return String::new();
    }
    format!(
        "{}/Items/{}/Chapters/{}/Images/Primary?maxWidth={}",
        normalize_base(base_url),
        encode_component(item_id.trim()),
        index,
        width
    )
}

pub fn trickplay_sheet_url(base_url: &str, item_id: &str, width: i64, index: i64) -> String {
    if item_id.trim().is_empty() || width <= 0 || index < 0 {
        return String::new();
    }
    format!(
        "{}/Items/{}/Trickplay/{}/{}.jpg",
        normalize_base(base_url),
        encode_component(item_id.trim()),
        width,
        index
    )
}

pub fn fetch_timeline(server: &Value, item_id: &str, cancel_requested: bool) -> Value {
    if item_id.trim().is_empty() || cancel_requested {
        return json!({"itemId": "", "durationMs": 0, "chapters": [], "trickplay": []});
    }
    let base = normalize_base(s(server, "baseUrl"));
    json!({
        "itemId": item_id,
        "durationMs": i(server, "durationMs"),
        "chapters": server["chapters"].as_array().cloned().unwrap_or_default(),
        "trickplayUrl": format!("{}/Items/{}/Trickplay", base, encode_component(item_id)),
    })
}

pub fn probe_capabilities(server: &Value) -> Value {
    let mut caps: Vec<String> = Vec::new();
    for (flag, cap) in [
        ("hasTimeline", "timeline"),
        ("hasTrickplay", "trickplay"),
        ("hasChapters", "chapters"),
        ("hasTranscode", "transcode"),
    ] {
        if b(server, flag) {
            caps.push(cap.into());
        }
    }
    caps.sort();
    json!({"serverId": s(server, "id"), "capabilities": caps})
}

pub fn queue_of<'a>(queues: &'a [Value], binding_id: &str) -> Option<&'a Value> {
    queues
        .iter()
        .find(|q| s(q.get("binding").unwrap_or(&Value::Null), "bindingId") == binding_id)
}

pub fn binding_for<'a>(
    bindings: &'a [Value],
    member_id: &str,
    server_id: &str,
) -> Option<&'a Value> {
    bindings
        .iter()
        .find(|b| s(b, "memberId") == member_id && s(b, "serverId") == server_id)
}

/// 对齐 `MediaServerSyncService.reportPlaybackEnded`：无痕/未授权不发送，成功后返回统计。
pub fn report_playback_ended(
    incognito: bool,
    allow_report: bool,
    still_authorized: bool,
    sent: i64,
    failed: i64,
) -> Value {
    if !allow_report || incognito {
        return json!({"sent": 0, "failed": 0, "remaining": 0, "skipped": true, "reason": "无痕模式或未允许上报"});
    }
    if !still_authorized {
        return json!({"sent": 0, "failed": 0, "remaining": 0, "skipped": true, "reason": "授权已失效"});
    }
    json!({"sent": sent, "failed": failed, "remaining": failed, "skipped": false})
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "entryByResource" => json!(entry_by_resource(
            q["entries"].as_array().map(|a| a.as_slice()).unwrap_or(&[]),
            s(q, "resourceRef"),
        )),
        "resolveWorkId" => json!(resolve_work_id(
            s(q, "workId"),
            q.get("aliases").unwrap_or(&json!({})),
        )),
        "flushProgress" => flush_progress(
            i(q, "discovered"),
            i(q, "reused"),
            i(q, "parsed"),
            i(q, "firstBatchCount"),
        ),
        "rootStateOf" => json!(root_state_of(
            q.get("rootStates").unwrap_or(&json!({})),
            q.get("entry").unwrap_or(&json!({})),
        )),
        "unlinkVersion" => unlink_version(q.get("entry").unwrap_or(&json!({})), s(q, "memberId")),
        "chapterImageUrl" => json!(chapter_image_url(
            s(q, "baseUrl"),
            s(q, "itemId"),
            i(q, "index"),
            if q.get("width").is_some() {
                i(q, "width")
            } else {
                320
            },
        )),
        "trickplaySheetUrl" => json!(trickplay_sheet_url(
            s(q, "baseUrl"),
            s(q, "itemId"),
            i(q, "width"),
            i(q, "index"),
        )),
        "fetchTimeline" => fetch_timeline(
            q.get("server").unwrap_or(&json!({})),
            s(q, "itemId"),
            b(q, "cancelRequested"),
        ),
        "probeCapabilities" => probe_capabilities(q.get("server").unwrap_or(&json!({}))),
        "queueOf" => json!(queue_of(
            q["queues"].as_array().map(|a| a.as_slice()).unwrap_or(&[]),
            s(q, "bindingId"),
        )),
        "bindingFor" => json!(binding_for(
            q["bindings"]
                .as_array()
                .map(|a| a.as_slice())
                .unwrap_or(&[]),
            s(q, "memberId"),
            s(q, "serverId"),
        )),
        "reportPlaybackEnded" => report_playback_ended(
            b(q, "incognito"),
            q.get("allowReport")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            q.get("stillAuthorized")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            i(q, "sent"),
            i(q, "failed"),
        ),
        _ => json!({"error": "unknown upstream_media_library_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_work_id_stops_on_cycle() {
        let aliases = json!({"a": "b", "b": "c", "c": "b"});
        assert_eq!(resolve_work_id("a", &aliases), "c");
        assert_eq!(resolve_work_id("x", &aliases), "x");
    }

    #[test]
    fn media_server_urls_encode_and_guard() {
        assert_eq!(
            chapter_image_url("http://h:8096/", "a/b", 2, 320),
            "http://h:8096/Items/a%2Fb/Chapters/2/Images/Primary?maxWidth=320"
        );
        assert_eq!(
            trickplay_sheet_url("http://h:8096", "a b", 320, 1),
            "http://h:8096/Items/a%20b/Trickplay/320/1.jpg"
        );
        assert_eq!(chapter_image_url("http://h", "x", -1, 320), "");
        assert_eq!(trickplay_sheet_url("http://h", "x", 0, 1), "");
    }

    #[test]
    fn report_playback_ended_blocks_incognito_and_unauthorized() {
        assert_eq!(
            report_playback_ended(true, true, true, 1, 0)["skipped"],
            true
        );
        assert_eq!(
            report_playback_ended(false, false, true, 1, 0)["skipped"],
            true
        );
        assert_eq!(
            report_playback_ended(false, true, false, 1, 0)["skipped"],
            true
        );
        assert_eq!(report_playback_ended(false, true, true, 1, 0)["sent"], 1);
    }

    #[test]
    fn queue_and_binding_lookup() {
        let queues = vec![json!({"binding": {"bindingId": "b1"}, "items": []})];
        assert_eq!(queue_of(&queues, "b1").unwrap()["items"], json!([]));
        assert!(queue_of(&queues, "b2").is_none());
        let bindings = vec![json!({"memberId": "m", "serverId": "s"})];
        assert!(binding_for(&bindings, "m", "s").is_some());
        assert!(binding_for(&bindings, "m", "other").is_none());
    }
}
