//! TV 助手统计、限制与待确认操作脱敏（对齐上游
//! `services/tv_assist/tv_assist_types.dart`）。
//!
//! - 指标只记脱敏计数与动作名，事件队列上限 200 条，绝不保存配对 secret、短码、
//!   会话令牌、订阅原文、字幕正文、私人地址或完整 IP；
//! - 待确认操作给电视的快照必须剥掉 URL 查询串与字幕正文，仅留来源主机/名称/标题与预览；
//! - 受限操作结果区分 applied / accepted（已收未确认起播）/ rejected，同一 requestId 只出一次最终回执。

use serde_json::{json, Map, Value};

const EVENT_LIMIT: usize = 200;
pub const PROTOCOL_VERSION: i64 = 1;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn bf(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn default_limits() -> Value {
    json!({
        "maxPairAttempts": 5,
        "maxPendingRequests": 1,
        "maxActionsPerSecond": 20,
        "maxQueueDepth": 8,
        "maxDirectionRepeats": 15,
        "minDirectionRepeatIntervalMs": 45,
        "maxActionTimeoutMs": 8000,
        "maxBodyBytes": 16384,
        "maxActionBodyBytes": 557056,
        "maxDedupeEntries": 200,
        "approvedTokenGraceMs": 30000,
        "ipRequestsPerTenSeconds": 60,
        "ipFailedPairAttempts": 10,
        "maxHoldAgeMs": 6000,
        "pendingOperationTtlMs": 90000,
        "maxReceiptEntries": 32,
    })
}

fn host_of(url: &str) -> Option<String> {
    let t = url.trim();
    let after = t
        .split_once("://")
        .map(|(_, r)| r)
        .unwrap_or("");
    let host = after
        .split('/')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("")
        .split('@')
        .last()
        .unwrap_or("");
    let host = host.trim_start_matches('[').split(']').next().unwrap_or("");
    if host.is_empty() { None } else { Some(host.to_lowercase()) }
}

fn non_empty(v: Option<&Value>) -> Option<String> {
    let t = v.and_then(Value::as_str).unwrap_or("").trim().to_string();
    if t.is_empty() { None } else { Some(t) }
}

/// 待确认操作 → 电视端只读快照（脱敏，不含字幕正文/URL query/令牌）。
pub fn pending_to_tv_json(op: &Value) -> Value {
    let action = s(op, "action");
    let params = op.get("params").unwrap_or(&Value::Null);
    let mut out = Map::new();
    out.insert("requestId".into(), json!(s(op, "requestId")));
    out.insert("action".into(), json!(action));
    out.insert("phoneLabel".into(), json!(s(op, "phoneLabel")));
    out.insert("createdAtMs".into(), json!(i64f(op, "createdAtMs")));
    out.insert("expiresAtMs".into(), json!(i64f(op, "expiresAtMs")));
    out.insert("contentHeld".into(), json!(bf(op, "contentHeld")));
    let source = match action {
        "submitLive" => non_empty(params.get("displaySource"))
            .or_else(|| host_of(s(params, "url"))),
        "submitEpg" | "pushPlayback" => host_of(s(params, "url")),
        _ => None,
    };
    if let Some(v) = source {
        out.insert("source".into(), json!(v));
    }
    if let Some(v) = non_empty(params.get("name")) {
        out.insert("name".into(), json!(v));
    }
    if let Some(v) = non_empty(params.get("title")) {
        out.insert("title".into(), json!(v));
    }
    if let Some(v) = non_empty(params.get("episodeName")) {
        out.insert("episodeName".into(), json!(v));
    }
    if action == "pushPlayback" {
        out.insert("positionMs".into(), json!(i64f(params, "positionMs")));
    }
    let is_subtitle = action == "submitSubtitle";
    if is_subtitle {
        out.insert("subtitleName".into(), json!(s(op, "subtitleName")));
        out.insert("subtitleLanguage".into(), json!(s(op, "subtitleLanguage")));
        out.insert("subtitleBytes".into(), json!(i64f(op, "subtitleBytes")));
        let preview = s(op, "subtitlePreview");
        if !preview.is_empty() {
            out.insert("subtitlePreview".into(), json!(preview));
        }
    }
    Value::Object(out)
}

/// 上游 `TvAssistMetrics.toJson()` 的 45 个脱敏计数键（不含 `events`）。
pub const METRIC_KEYS: &[&str] = &[
    "httpRequests", "httpRejected", "pairAttempts", "pairAccepted", "pairRejected",
    "pairWrongCode", "pairRateLimited", "switchRequests", "approvals", "rejections",
    "revokes", "expiries", "memberChanges", "permissionRevokes", "contextInvalidations",
    "actionsReceived", "actionsExecuted", "actionsAccepted", "actionsRejected",
    "actionsDeduplicated", "actionsBusy", "actionsUnauthorized", "actionsInvalid",
    "actionsUnknown", "actionsTargetUnavailable", "actionsLocalConfirmBlocked",
    "actionsRepeatLimited", "actionsSessionLostAfterAwait",
    "operationRequests", "operationValidationRejected", "operationPendingCreated",
    "operationPendingBusy", "operationApplied", "operationAccepted",
    "operationReceiptUpdated", "operationRejectedByTv", "operationExpired",
    "operationInvalidated", "operationDeduplicated", "operationSessionLostAfterApply",
    "operationSubtitleBytesPeak", "operationSubtitleTempCleared",
    "operationSubtitleTempHeldBytes",
];

pub fn is_known_metric(name: &str) -> bool {
    METRIC_KEYS.contains(&name)
}

/// 上游 `TvAssistMetrics()` 初始全零快照（附 200 条上限事件队列）。
pub fn default_metrics() -> Value {
    let mut out = serde_json::Map::new();
    for k in METRIC_KEYS {
        out.insert((*k).to_string(), json!(0));
    }
    out.insert("events".to_string(), json!([]));
    Value::Object(out)
}

/// 指标计数器：有界事件队列 + 显式允许清单。
pub fn add_metric(metrics: &Value, name: &str, event: Option<&Value>) -> Value {
    let mut out = metrics.clone();
    if !out.is_object() {
        out = json!({});
    }
    if !is_known_metric(name) {
        return out;
    }
    let count = out.get(name).and_then(Value::as_i64).unwrap_or(0) + 1;
    out[name] = json!(count);
    if let Some(ev) = event {
        let mut events = out
            .get("events")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if events.len() >= EVENT_LIMIT {
            events.remove(0);
        }
        events.push(ev.clone());
        out["events"] = json!(events);
    }
    out
}

fn receipt_from(op: &Value, result: &str, ok: bool, reason: &str, msg: &str, at_ms: i64) -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "requestId": s(op, "requestId"),
        "action": s(op, "action"),
        "ok": ok,
        "result": result,
        "reason": reason,
        "retryable": false,
        "message": msg,
        "payload": {},
        "atMs": at_ms,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "limits" => default_limits(),
        "metricKeys" => json!({ "keys": METRIC_KEYS, "default": default_metrics() }),
        "pendingToTvJson" => pending_to_tv_json(q.get("operation").unwrap_or(q)),
        "addMetric" => add_metric(
            q.get("metrics").unwrap_or(&Value::Null),
            s(q, "name"),
            q.get("event"),
        ),
        "operationResult" => {
            let kind = s(q, "result");
            let executed = kind == "applied" || kind == "accepted";
            json!({
                "executed": executed,
                "result": if kind.is_empty() { if executed { "applied" } else { "rejected" } } else { kind },
                "retryable": bf(q, "retryable"),
                "reason": s(q, "reason"),
                "message": s(q, "message"),
                "payload": q.get("payload").cloned().unwrap_or_else(|| json!({})),
            })
        }
        "receipt" => {
            let op = q.get("operation").unwrap_or(q);
            let result = s(q, "result");
            let ok = result == "applied" || result == "accepted";
            receipt_from(
                op,
                &result,
                ok,
                s(q, "reason"),
                s(q, "message"),
                i64f(q, "atMs"),
            )
        }
        "finalReceipt" => {
            // 同一 requestId 只产生一次最终回执；已存在则拒绝覆盖。
            let existing = q.get("existingReceipts").and_then(Value::as_array);
            let id = s(q, "requestId");
            let already = existing
                .map(|arr| {
                    arr.iter().any(|r| {
                        s(r, "requestId") == id
                            && matches!(s(r, "result"), "applied" | "rejected" | "expired" | "invalidated")
                    })
                })
                .unwrap_or(false);
            if already {
                return json!({ "emitted": false, "receipt": Value::Null });
            }
            let op = q.get("operation").unwrap_or(q);
            let result = s(q, "result");
            json!({
                "emitted": true,
                "receipt": receipt_from(op, &result, result == "applied", s(q, "reason"), s(q, "message"), i64f(q, "atMs")),
            })
        }
        _ => json!({ "error": "unknown tv_assist_types action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pending_op_redacts_url_query_and_subtitle_body() {
        let op = json!({
            "requestId": "r1", "action": "submitSubtitle", "phoneLabel": "手机",
            "createdAtMs": 1000, "expiresAtMs": 91000, "contentHeld": true,
            "subtitleName": "a.srt", "subtitleLanguage": "zh", "subtitleBytes": 2048,
            "subtitlePreview": "第一行",
            "params": {"content": "SECRET_SUBTITLE", "url": "https://api.example.com/epg?token=SECRET"}
        });
        let out = pending_to_tv_json(&op);
        let s = out.to_string();
        assert!(!s.contains("SECRET_SUBTITLE"));
        assert!(!s.contains("token=SECRET"));
        assert_eq!(out["subtitleBytes"], 2048);
        assert_eq!(out["subtitlePreview"], "第一行");
    }

    #[test]
    fn metrics_event_queue_bounded() {
        let mut m = json!({});
        for _ in 0..205 {
            m = add_metric(&m, "httpRequests", Some(&json!({"k": 1})));
        }
        assert_eq!(m["httpRequests"], 205);
        assert_eq!(m["events"].as_array().unwrap().len(), EVENT_LIMIT);
    }

    #[test]
    fn final_receipt_emits_once() {
        let op = json!({"requestId": "r1", "action": "submitLive"});
        let first = handle(&json!({"action": "finalReceipt", "operation": op, "result": "applied", "atMs": 9}));
        assert_eq!(first["emitted"], true);
        let second = handle(&json!({
            "action": "finalReceipt", "operation": op, "requestId": "r1", "result": "rejected",
            "existingReceipts": [first["receipt"]]
        }));
        assert_eq!(second["emitted"], false);
    }

    #[test]
    fn metric_allowlist_covers_upstream_to_json_keys() {
        assert_eq!(METRIC_KEYS.len(), 43);
        assert!(is_known_metric("actionsSessionLostAfterAwait"));
        assert!(is_known_metric("operationSubtitleTempHeldBytes"));
        assert!(!is_known_metric("secret"));
        let base = default_metrics();
        assert_eq!(base["pairAccepted"], 0);
        assert_eq!(base["events"].as_array().unwrap().len(), 0);
        let m = add_metric(&base, "actionsAccepted", None);
        assert_eq!(m["actionsAccepted"], 1);
        assert_eq!(add_metric(&m, "secret", None)["actionsAccepted"], 1);
    }
}
