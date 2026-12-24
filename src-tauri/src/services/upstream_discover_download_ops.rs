//! 上游 `discover` / `download` / `drive` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `DiscoverService.htmlSearchSubject` / `loadDetailExtra`、
//! `OfflinePlaybackRequest.toDebugJson` 与 `_HttpResult.fetchPage`。
//! 关键约束：HTML 搜索受熔断与临时封禁门禁、详情附加信息按 `name|year` 与 TTL
//! 缓存、离线请求调试 JSON 仅序列化约定字段、UC 分享分页严格校验 HTTP 与 code。

use once_cell::sync::Lazy;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Mutex;

static EXTRA_CACHE: Lazy<Mutex<BTreeMap<String, (i64, Value)>>> =
    Lazy::new(|| Mutex::new(BTreeMap::new()));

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

/// 对齐 `DiscoverService.htmlSearchSubject`：空名/熔断/封禁期直接跳过。
pub fn html_search_subject(
    name: &str,
    year: &str,
    breaker_open: bool,
    blocked_until_ms: i64,
    now_ms: i64,
    candidate: Option<Value>,
) -> Value {
    if name.trim().is_empty() || breaker_open || (blocked_until_ms > 0 && now_ms < blocked_until_ms)
    {
        return Value::Null;
    }
    let _ = year;
    candidate.unwrap_or(Value::Null)
}

/// 对齐 `DiscoverService.loadDetailExtra`：按 `name|year` 缓存，TTL 内命中即返回。
pub fn load_detail_extra(
    name: &str,
    year: &str,
    now_ms: i64,
    ttl_ms: i64,
    fetch: Option<Value>,
) -> Value {
    let n = name.trim();
    if n.is_empty() {
        return Value::Null;
    }
    let key = format!("{n}|{year}");
    if let Some((at, val)) = EXTRA_CACHE.lock().unwrap().get(&key) {
        if now_ms - at < ttl_ms {
            return val.clone();
        }
    }
    let value = fetch.unwrap_or(Value::Null);
    if !value.is_null() {
        EXTRA_CACHE
            .lock()
            .unwrap()
            .insert(key, (now_ms, value.clone()));
    }
    value
}

/// 对齐 `OfflinePlaybackRequest.toDebugJson`：固定字段 + 可空字段裁剪。
pub fn to_debug_json(req: &Value) -> Value {
    let mut out = json!({
        "requestId": s(req, "requestId"),
        "memberId": s(req, "memberId"),
        "scopeKind": s(req, "scopeKind"),
        "subscriptionId": s(req, "subscriptionId"),
        "mediaScopeId": s(req, "mediaScopeId"),
        "workId": s(req, "workId"),
        "episodeToken": s(req, "episodeToken"),
        "versionId": s(req, "versionId"),
        "sourceKind": s(req, "sourceKind"),
        "resourceRef": s(req, "resourceRef"),
        "startPositionMs": i(req, "startPositionMs"),
        "allowRecord": b(req, "allowRecord"),
        "allowReport": b(req, "allowReport"),
        "launchedAtMs": i(req, "launchedAtMs"),
        "resumeMode": s(req, "resumeMode"),
    });
    for key in [
        "expectedDurationMs",
        "seasonNumber",
        "episodeNumber",
        "originalEpisodeOrder",
    ] {
        if req.get(key).is_some_and(|v| !v.is_null()) {
            out[key] = req[key].clone();
        }
    }
    out
}

/// 对齐 `_HttpResult.fetchPage`：page = offset / pageSize + 1，HTTP 200 且 code 0 才取列表。
pub fn fetch_page(
    status: i64,
    json: &Value,
    offset: i64,
    page_size: i64,
) -> Result<Vec<Value>, String> {
    let page = if page_size > 0 {
        offset / page_size + 1
    } else {
        1
    };
    let code = json.get("code").and_then(Value::as_i64).unwrap_or(-1);
    if status != 200 || code != 0 {
        return Err(format!(
            "UC 分享列表失败 HTTP {status}, code={}",
            json.get("code")
                .map(|v| v.to_string())
                .unwrap_or_else(|| "-".into())
        ));
    }
    let list = json
        .get("data")
        .and_then(|d| d.get("list"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let _ = page;
    Ok(list)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "htmlSearchSubject" => html_search_subject(
            s(q, "name"),
            s(q, "year"),
            b(q, "breakerOpen"),
            i(q, "blockedUntilMs"),
            i(q, "nowMs"),
            q.get("candidate").cloned(),
        ),
        "loadDetailExtra" => load_detail_extra(
            s(q, "name"),
            s(q, "year"),
            i(q, "nowMs"),
            if q.get("ttlMs").is_some() {
                i(q, "ttlMs")
            } else {
                600_000
            },
            q.get("fetch").cloned(),
        ),
        "toDebugJson" => to_debug_json(q.get("request").unwrap_or(q)),
        "fetchPage" => {
            match fetch_page(
                i(q, "status"),
                q.get("json").unwrap_or(&json!({})),
                i(q, "offset"),
                if q.get("pageSize").is_some() {
                    i(q, "pageSize")
                } else {
                    100
                },
            ) {
                Ok(list) => json!({"list": list}),
                Err(err) => json!({"error": err}),
            }
        }
        _ => json!({"error": "unknown upstream_discover_download_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_search_subject_respects_guards() {
        assert!(html_search_subject("  ", "", false, 0, 100, Some(json!({"id": "1"}))).is_null());
        assert!(html_search_subject("名", "", true, 0, 100, Some(json!({"id": "1"}))).is_null());
        assert!(html_search_subject("名", "", false, 200, 100, Some(json!({"id": "1"}))).is_null());
        assert_eq!(
            html_search_subject("名", "", false, 200, 300, Some(json!({"id": "1"})))["id"],
            "1"
        );
    }

    #[test]
    fn load_detail_extra_caches_within_ttl() {
        let v = load_detail_extra("测试", "2026", 1000, 500, Some(json!({"score": 9})));
        assert_eq!(v["score"], 9);
        assert_eq!(
            load_detail_extra("测试", "2026", 1200, 500, Some(json!({"score": 1})))["score"],
            9
        );
        assert_eq!(
            load_detail_extra("测试", "2026", 1600, 500, Some(json!({"score": 2})))["score"],
            2
        );
    }

    #[test]
    fn to_debug_json_omits_null_optionals() {
        let v = to_debug_json(&json!({"requestId": "r1", "allowRecord": true}));
        assert_eq!(v["requestId"], "r1");
        assert_eq!(v["allowRecord"], true);
        assert!(v.get("seasonNumber").is_none());
    }

    #[test]
    fn fetch_page_checks_status_and_code() {
        let ok = json!({"code": 0, "data": {"list": [{"fid": "1"}]}});
        assert_eq!(fetch_page(200, &ok, 200, 100).unwrap().len(), 1);
        assert!(fetch_page(500, &ok, 0, 100).is_err());
        assert!(fetch_page(200, &json!({"code": 9}), 0, 100).is_err());
    }
}
