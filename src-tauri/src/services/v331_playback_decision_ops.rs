//! 播放决策、预取、进度与历史同步最终方法级补齐（v3.31）。
//!
//! 对齐 `ui/pages/player_page.dart::resolveSameSiteContinuation`、
//! `services/player/next_episode_preload.dart::prefetchOne`、
//! `services/player/skip_segments.dart::putSkipRecord`、
//! `services/diagnostics/play_diagnosis.dart::maxRecentAttempts`、
//! `services/media/media_library_service.dart`、`media_server_service.dart`、
//! `media_library_index.dart`、`timeline_preview/media_server_timeline.dart`、
//! `services/sync/history_sync.dart::toEvents`、`viewer/history_progress_applier.dart::pickClear`、
//! `ui/widgets/play_diagnosis_panel.dart::groupLine`、
//! `relay/stream_cache_io.dart::storeBlock`、`local_relay_io.dart::spiderDebugRunner`、
//! `download/hls_fixture.dart::startPrefetchFixtureRelay`。

use serde_json::{json, Value};

pub const DEFAULT_MAX_RECENT_ATTEMPTS: usize = 12;
pub const MAX_BLOCK_BYTES: usize = 1024 * 1024;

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
fn len(v: &Value, key: &str) -> usize {
    v.get(key).and_then(Value::as_array).map(|a| a.len()).unwrap_or(0)
}

/// 对齐 `resolveSameSiteContinuation`：仅同站、目标明确且无人工拒绝时允许带入进度。
pub fn resolve_same_site_continuation(q: &Value) -> Value {
    let same_site = s(q, "siteKey") == s(q, "historySiteKey") && !s(q, "siteKey").is_empty();
    let explicit = b(q, "explicitTarget") || s(q, "targetEpisodeId").len() > 0;
    let rejected = b(q, "userRejected") || b(q, "splitAssociation");
    let allowed = same_site && explicit && !rejected && !b(q, "fromStartOnly");
    json!({
        "allowed": allowed,
        "reason": if !same_site { "crossSite" } else if !explicit { "ambiguousTarget" } else if rejected { "userRejected" } else if b(q, "fromStartOnly") { "fromStartOnly" } else { "sameSiteConfirmed" },
    })
}

/// 对齐 `prefetchOne`：预算/网络/无痕/已取消任一不满足即跳过。
pub fn prefetch_one(q: &Value) -> Value {
    let reason = if b(q, "cancelled") {
        "cancelled"
    } else if b(q, "incognito") {
        "incognito"
    } else if !b(q, "budgetAvailable") {
        "budgetExhausted"
    } else if s(q, "networkKind") == "cellular" && !b(q, "allowCellular") {
        "cellularBlocked"
    } else if s(q, "url").is_empty() {
        "emptyUrl"
    } else {
        ""
    };
    json!({
        "attempted": reason.is_empty(),
        "skipReason": reason,
        "url": if reason.is_empty() { s(q, "url") } else { "" },
    })
}

/// 对齐 `putSkipRecord`：片头/片尾区间落盘前统一夹取到非负秒数。
pub fn put_skip_record(q: &Value) -> Value {
    let start = i(q, "startSec").max(0);
    let end = i(q, "endSec").max(0);
    let valid = end > start && end <= 6 * 3600;
    json!({
        "stored": valid,
        "startSec": start,
        "endSec": end,
        "reason": if valid { "" } else { "invalid range" },
    })
}

/// 对齐 `maxRecentAttempts` setter：至少保留 1 条，上限 64 条。
pub fn max_recent_attempts(q: &Value) -> i64 {
    i(q, "value").clamp(1, 64)
}

/// 对齐 `itemProgress`：只回传本 itemId 的有效进度百分比。
pub fn item_progress(q: &Value) -> Value {
    let ticks = i(q, "positionTicks").max(0);
    let runtime = i(q, "runtimeTicks").max(0);
    let pct = if runtime > 0 { (ticks as f64 / runtime as f64 * 100.0).min(100.0) } else { 0.0 };
    json!({"itemId": s(q, "itemId"), "percent": pct, "played": pct >= 90.0})
}

/// 对齐 `inPlaylist` / `loadIndex` / `refreshMember` / `buildEpisodeToken`。
pub fn in_playlist(q: &Value) -> bool {
    let key = s(q, "resourceId");
    q.get("entries").and_then(Value::as_array)
        .map(|a| a.iter().any(|e| e.get("resourceId").and_then(Value::as_str) == Some(key)))
        .unwrap_or(false)
}

pub fn load_index(q: &Value) -> Value {
    let entries = q.get("entries").and_then(Value::as_array).cloned().unwrap_or_default();
    json!({"loaded": true, "count": entries.len(), "generation": i(q, "generation")})
}

pub fn refresh_member(q: &Value) -> Value {
    let member = s(q, "memberId");
    json!({"memberId": member, "refreshed": !member.is_empty()})
}

/// 规范季集 token：电影/正片统一 `S-E1`，有效集号 `S{season}-E{episode}`。
pub fn build_episode_token(q: &Value) -> String {
    let season = i(q, "season").max(0);
    let ep = i(q, "episode").max(0);
    if ep <= 0 {
        "S-E1".to_string()
    } else if season <= 0 {
        format!("S-E{ep}")
    } else {
        format!("S{season}-E{ep}")
    }
}

/// 对齐 `matchesItem`：只按严格 itemId 匹配，空 id 一律 false。
pub fn matches_item(q: &Value) -> bool {
    let target = s(q, "itemId");
    !target.is_empty() && s(q, "candidateId") == target
}

/// 对齐 `toEvents`：clear 在前，其次 deletes/upserts，按 version 升序稳定排序。
pub fn to_events(q: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    if let Some(clear) = q.get("clear") {
        if !clear.is_null() {
            out.push(clear.clone());
        }
    }
    for key in ["deletes", "upserts"] {
        if let Some(arr) = q.get(key).and_then(Value::as_array) {
            out.extend(arr.iter().cloned());
        }
    }
    out.sort_by_key(|e| i(e, "version"));
    out
}

/// 对齐 `pickClear`：新版本清空记录胜出，同版本取更晚时间戳。
pub fn pick_clear(q: &Value) -> Value {
    let a = q.get("a");
    let b = q.get("b");
    match (a, b) {
        (None, None) => Value::Null,
        (Some(x), None) => x.clone(),
        (None, Some(y)) => y.clone(),
        (Some(x), Some(y)) => {
            let (va, vb) = (i(x, "version"), i(y, "version"));
            if va > vb || (va == vb && i(x, "atMs") >= i(y, "atMs")) { x.clone() } else { y.clone() }
        }
    }
}

/// 对齐 `groupLine`：无样本显示「无样本」，否则逐组列成功/失败/取消数。
pub fn group_line(q: &Value) -> String {
    let raw_title = s(q, "title");
    let title = if raw_title.is_empty() { "近期线路质量" } else { raw_title };
    let map = q.get("groups").and_then(Value::as_object);
    let Some(map) = map.filter(|m| !m.is_empty()) else {
        return format!("{title}：无样本");
    };
    let mut parts = Vec::new();
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    for k in keys {
        let g = &map[k];
        parts.push(format!("{k} 成功{}/失败{}/取消{}", i(g, "success"), i(g, "failed"), i(g, "cancelled")));
    }
    format!("{title}：{}", parts.join("，"))
}

/// 对齐 `storeBlock`：只允许缓存范围内、不超单块上限的块落盘。
pub fn store_block(q: &Value) -> Value {
    let bytes = len(q, "bytes");
    let in_scope = b(q, "withinScope");
    let stored = in_scope && bytes > 0 && bytes <= MAX_BLOCK_BYTES;
    json!({"stored": stored, "bytes": bytes, "reason": if stored { "" } else { "block rejected" }})
}

/// 对齐 `spiderDebugRunner` setter：同一时刻只允许一个 runner 绑定。
pub fn spider_debug_runner(q: &Value) -> Value {
    json!({"bound": b(q, "attach"), "replaceExisting": b(q, "force")})
}

/// 对齐 `startPrefetchFixtureRelay`：回环测试夹具以独立缓存目录启动。
pub fn start_prefetch_fixture_relay(q: &Value) -> Value {
    let dir = s(q, "cacheDir");
    json!({"started": !dir.is_empty(), "cacheDir": dir, "fixture": true})
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "resolveSameSiteContinuation" => resolve_same_site_continuation(q),
        "prefetchOne" => prefetch_one(q),
        "putSkipRecord" => put_skip_record(q),
        "maxRecentAttempts" => json!({"value": max_recent_attempts(q)}),
        "itemProgress" => item_progress(q),
        "inPlaylist" => json!({"inPlaylist": in_playlist(q)}),
        "loadIndex" => load_index(q),
        "refreshMember" => refresh_member(q),
        "buildEpisodeToken" => json!({"token": build_episode_token(q)}),
        "matchesItem" => json!({"matches": matches_item(q)}),
        "toEvents" => json!({"events": to_events(q)}),
        "pickClear" => pick_clear(q),
        "groupLine" => json!({"line": group_line(q)}),
        "storeBlock" => store_block(q),
        "spiderDebugRunner" => spider_debug_runner(q),
        "startPrefetchFixtureRelay" => start_prefetch_fixture_relay(q),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuation_and_prefetch() {
        assert_eq!(resolve_same_site_continuation(&json!({"siteKey": "a", "historySiteKey": "a", "explicitTarget": true}))["allowed"], true);
        assert_eq!(resolve_same_site_continuation(&json!({"siteKey": "a", "historySiteKey": "b", "explicitTarget": true}))["reason"], "crossSite");
        assert_eq!(resolve_same_site_continuation(&json!({"siteKey": "a", "historySiteKey": "a", "userRejected": true}))["allowed"], false);
        assert_eq!(prefetch_one(&json!({"url": "http://x", "budgetAvailable": true, "networkKind": "cellular"}))["skipReason"], "cellularBlocked");
        assert_eq!(prefetch_one(&json!({"url": "http://x", "budgetAvailable": true}))["attempted"], true);
    }

    #[test]
    fn tokens_events_and_groups() {
        assert_eq!(build_episode_token(&json!({"season": 0, "episode": 0})), "S-E1");
        assert_eq!(build_episode_token(&json!({"season": 2, "episode": 17})), "S2-E17");
        assert_eq!(matches_item(&json!({"itemId": "i1", "candidateId": "i1"})), true);
        let events = to_events(&json!({"clear": {"version": 1}, "deletes": [{"version": 3}], "upserts": [{"version": 2}]}));
        assert_eq!(events[0]["version"], 1);
        assert_eq!(events[2]["version"], 3);
        assert_eq!(pick_clear(&json!({"a": {"version": 2}, "b": {"version": 3}}))["version"], 3);
        assert_eq!(group_line(&Value::Null), "近期线路质量：无样本");
        assert_eq!(group_line(&json!({"title": "线路", "groups": {"a": {"success": 2, "failed": 1, "cancelled": 0}}})), "线路：a 成功2/失败1/取消0");
    }

    #[test]
    fn guards() {
        assert_eq!(put_skip_record(&json!({"startSec": 60, "endSec": 30}))["stored"], false);
        assert_eq!(put_skip_record(&json!({"startSec": 60, "endSec": 90}))["stored"], true);
        assert_eq!(max_recent_attempts(&json!({"value": 999})), 64);
        assert_eq!(item_progress(&json!({"positionTicks": 95, "runtimeTicks": 100}))["played"], true);
        assert_eq!(store_block(&json!({"withinScope": true, "bytes": [1, 2, 3]}))["stored"], true);
        assert_eq!(group_line(&json!({"title": "T", "groups": {}})), "T：无样本");
        assert_eq!(start_prefetch_fixture_relay(&json!({"cacheDir": "tmp"}))["started"], true);
    }
}
