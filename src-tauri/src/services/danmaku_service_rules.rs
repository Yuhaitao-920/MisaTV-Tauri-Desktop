//! 弹幕接口健康、候选排序与自动匹配决策（对齐上游 `lib/services/danmaku/danmaku_service.dart`
//! 与 `danmaku_endpoints.dart`）。
//!
//! - 会话级冷却：首次失败 2 分钟、重复失败 10 分钟、成功清零；冷却中的接口不参与检索；
//! - 超时 8s / 8s / 40s、最大重定向 3、并发上限 4、展开前 4 部番剧、单源 15、全局 60、缓存 200；
//! - 自动匹配排序：标题净化完全相等 > 包含 > 其它；同季 > 无季 > 异季；同集 > 无集号 > 其它集；
//!   最终「同集 + 无集号 + 其余」去重取前 3 个候选。

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

pub const SEARCH_TIMEOUT_SEC: u64 = 8;
pub const BANGUMI_TIMEOUT_SEC: u64 = 8;
pub const COMMENT_TIMEOUT_SEC: u64 = 40;
pub const MAX_REDIRECTS: i64 = 3;
pub const MAX_CONCURRENT: usize = 4;
pub const MAX_ANIME_EXPAND: usize = 4;
pub const MAX_PER_SOURCE: usize = 15;
pub const MAX_ANIMES: usize = 60;
pub const MAX_CACHE: usize = 200;
pub const FIRST_COOL_MS: i64 = 2 * 60 * 1000;
pub const REPEAT_COOL_MS: i64 = 10 * 60 * 1000;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn clean_title(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        let code = ch as u32;
        let c = if (0xFF01..=0xFF5E).contains(&code) {
            char::from_u32(code - 0xFEE0).unwrap_or(ch)
        } else if ch == '\u{3000}' {
            ' '
        } else {
            ch
        };
        if c.is_alphanumeric() {
            out.push(c.to_lowercase().next().unwrap_or(c));
        }
    }
    out
}

fn season_of(raw: &str) -> Option<i64> {
    let low = raw.to_lowercase();
    let re = regex::Regex::new(r"(?i)(?:s|season\s*)(\d{1,2})\s*e\s*\d{1,4}|第\s*(\d{1,2})\s*季|s\s*(\d{1,2})(?![0-9a-z])").ok()?;
    let cap = re.captures(&low)?;
    let n = cap.get(1).or_else(|| cap.get(2)).or_else(|| cap.get(3))?.as_str().parse::<i64>().ok()?;
    if (1..=99).contains(&n) { Some(n) } else { None }
}

fn season_rank(title: &str, season: Option<i64>) -> i64 {
    let t = season_of(title);
    match (t, season) {
        (Some(t), Some(s)) if t == s => 0,
        (Some(_), Some(_)) => 2,
        _ => 1,
    }
}

fn ep_number(c: &Value) -> Option<i64> {
    c.get("episodeNumber").and_then(Value::as_i64)
        .or_else(|| c.get("episode").and_then(Value::as_i64))
        .or_else(|| {
            c.get("episodeTitle").and_then(Value::as_str).and_then(|t| {
                regex::Regex::new(r"(\d+)").ok()?.captures(t)?
                    .get(1)?.as_str().parse::<i64>().ok()
            })
        })
}

fn candidate_matches_ep(c: &Value, target: &str) -> bool {
    let target = target.trim();
    if target.is_empty() { return false; }
    ep_number(c).map(|n| n.to_string() == target).unwrap_or(false)
        || !s(c, "episodeTitle").trim().is_empty()
            && s(c, "episodeTitle").to_lowercase().contains(&target.to_lowercase())
}

/// 稳定排序候选（对齐 `DanmakuService.rankCandidates`）。
pub fn rank_candidates(candidates: &[Value], keyword: &str, season: Option<i64>, ep: Option<&str>) -> Vec<Value> {
    let k = clean_title(keyword);
    let looks_for_ep = ep.map(|x| !x.trim().is_empty()).unwrap_or(false);
    let mut seen = HashSet::new();
    let mut rows: Vec<(i64, i64, i64, Option<i64>, usize, &Value)> = Vec::new();
    for c in candidates {
        let key = format!("{}::{}::{}::{}::{}",
            s(c, "source"), s(c, "title"), s(c, "episodeTitle"),
            s(c, "episodeNumber"), c.get("episodeId").and_then(Value::as_i64).unwrap_or(0));
        if !seen.insert(key) { continue; }
        let t = clean_title(s(c, "title"));
        let rank = if k.is_empty() || t.is_empty() { 2 }
            else if t == k { 0 }
            else if t.contains(&k) || k.contains(&t) { 1 }
            else { 2 };
        let ep_match = if looks_for_ep && candidate_matches_ep(c, ep.unwrap_or("")) { 0 } else { 1 };
        rows.push((rank, season_rank(s(c, "title"), season), ep_match, ep_number(c), rows.len(), c));
    }
    rows.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
            .then_with(|| match (a.3, b.3) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
            .then(a.4.cmp(&b.4))
    });
    rows.into_iter().map(|r| r.5.clone()).collect()
}

/// 自动匹配候选选取（对齐 `danmaku_part.dart::_loadDanmaku::fetchFirst`）。
pub fn auto_candidates(candidates: &[Value], keyword: &str, season: Option<i64>, ep: &str) -> Vec<Value> {
    let ranked = rank_candidates(candidates, keyword, season, Some(ep));
    let mut exact = Vec::new();
    let mut no_ep = Vec::new();
    let mut rest = Vec::new();
    for c in ranked {
        if candidate_matches_ep(&c, ep) { exact.push(c); }
        else if ep_number(&c).is_none() { no_ep.push(c); }
        else { rest.push(c); }
    }
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for c in exact.into_iter().chain(no_ep).chain(rest).take(3) {
        let key = format!("{}::{}", s(&c, "source"), c.get("episodeId").and_then(Value::as_i64).unwrap_or(0));
        if seen.insert(key) { out.push(c); }
    }
    out
}

/// 会话级接口健康表（`DanmakuEndpointHealth`）。
pub fn health_handle(q: &Value) -> Value {
    let action = s(q, "action");
    let now = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    let mut fails: HashMap<String, (i64, i64)> = HashMap::new();
    if let Some(arr) = q.get("failures").and_then(Value::as_array) {
        for f in arr {
            let url = s(f, "url");
            if !url.is_empty() {
                fails.insert(url.to_string(), (
                    f.get("count").and_then(Value::as_i64).unwrap_or(1),
                    f.get("untilMs").and_then(Value::as_i64).unwrap_or(0),
                ));
            }
        }
    }
    match action {
        "isCooling" => {
            let until = fails.get(s(q, "url")).map(|x| x.1).unwrap_or(0);
            json!({ "cooling": until > now, "untilMs": until })
        }
        "markFail" => {
            let url = s(q, "url");
            if url.is_empty() { return json!({ "failures": [], "coolMs": 0 }); }
            let count = fails.get(url).map(|x| x.0).unwrap_or(0) + 1;
            let cool = if count <= 1 { FIRST_COOL_MS } else { REPEAT_COOL_MS };
            fails.insert(url.to_string(), (count, now + cool));
            json!({ "coolMs": cool, "count": count, "failures": failures_vec(&fails) })
        }
        "markOk" => {
            fails.remove(s(q, "url"));
            json!({ "failures": failures_vec(&fails) })
        }
        "coolingCount" => {
            json!({ "count": fails.values().filter(|(_, until)| *until > now).count() })
        }
        _ => json!({ "error": "unknown health action", "action": action }),
    }
}

fn failures_vec(fails: &HashMap<String, (i64, i64)>) -> Vec<Value> {
    let mut out: Vec<(&String, &(i64, i64))> = fails.iter().collect();
    out.sort_by(|a, b| a.0.cmp(b.0));
    out.into_iter().map(|(u, (c, until))| json!({ "url": u, "count": c, "untilMs": until })).collect()
}

/// 设置 JSON 取值（`danmaku` / `settings` / 唯一值）。
pub fn settings_from_map(map: &Value) -> Value {
    let Some(obj) = map.as_object() else { return json!({}); };
    if let Some(v) = obj.get("danmaku") { return v.clone(); }
    if let Some(v) = obj.get("settings") { return v.clone(); }
    if obj.len() == 1 { return obj.values().next().cloned().unwrap_or(Value::Null); }
    json!({})
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "constants" => json!({
            "searchTimeoutSec": SEARCH_TIMEOUT_SEC,
            "bangumiTimeoutSec": BANGUMI_TIMEOUT_SEC,
            "commentTimeoutSec": COMMENT_TIMEOUT_SEC,
            "maxRedirects": MAX_REDIRECTS,
            "maxConcurrent": MAX_CONCURRENT,
            "maxAnimeExpand": MAX_ANIME_EXPAND,
            "maxPerSource": MAX_PER_SOURCE,
            "maxAnimes": MAX_ANIMES,
            "maxCache": MAX_CACHE,
            "firstCoolMs": FIRST_COOL_MS,
            "repeatCoolMs": REPEAT_COOL_MS,
        }),
        "health" => health_handle(q),
        "settingsFromMap" => settings_from_map(q.get("map").unwrap_or(q)),
        "fetchGuard" => {
            let ep = q.get("episodeId").and_then(Value::as_i64).unwrap_or(0);
            let source = s(q, "source").trim();
            json!({ "allowed": ep > 0 && !source.is_empty(), "timeoutSec": COMMENT_TIMEOUT_SEC })
        }
        "rankCandidates" => {
            let list = q.get("candidates").and_then(Value::as_array).cloned().unwrap_or_default();
            let season = q.get("season").and_then(Value::as_i64);
            json!({ "items": rank_candidates(&list, s(q, "keyword"), season, q.get("ep").and_then(Value::as_str)) })
        }
        "autoCandidates" => {
            let list = q.get("candidates").and_then(Value::as_array).cloned().unwrap_or_default();
            let season = q.get("season").and_then(Value::as_i64);
            json!({ "items": auto_candidates(&list, s(q, "keyword"), season, s(q, "ep")) })
        }
        "availableEndpoints" => {
            let all = q.get("endpoints").and_then(Value::as_array).cloned().unwrap_or_default();
            let now = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
            let fails = health_handle(&json!({ "action": "coolingCount", "failures": q.get("failures"), "nowMs": now }));
            let _ = fails;
            let mut fails_map: HashMap<String, i64> = HashMap::new();
            if let Some(arr) = q.get("failures").and_then(Value::as_array) {
                for f in arr {
                    fails_map.insert(s(f, "url").to_string(), f.get("untilMs").and_then(Value::as_i64).unwrap_or(0));
                }
            }
            let live: Vec<Value> = all.into_iter().filter(|e| {
                let u = s(e, "url");
                e.get("enabled").and_then(Value::as_bool).unwrap_or(false)
                    && !u.trim().is_empty()
                    && fails_map.get(u).copied().unwrap_or(0) <= now
            }).collect();
            json!({ "endpoints": live, "concurrency": MAX_CONCURRENT, "expand": MAX_ANIME_EXPAND })
        }
        _ => json!({ "error": "unknown danmaku_service_rules action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_cooling_escalates_and_resets() {
        let first = health_handle(&json!({ "action": "markFail", "url": "https://a", "nowMs": 1000 }));
        assert_eq!(first["coolMs"], FIRST_COOL_MS);
        let second = health_handle(&json!({ "action": "markFail", "url": "https://a", "nowMs": 2000, "failures": first["failures"] }));
        assert_eq!(second["coolMs"], REPEAT_COOL_MS);
        assert_eq!(health_handle(&json!({ "action": "isCooling", "url": "https://a", "nowMs": 2000, "failures": second["failures"] }))["cooling"], true);
        assert_eq!(health_handle(&json!({ "action": "isCooling", "url": "https://a", "nowMs": 2000 + REPEAT_COOL_MS + 1, "failures": second["failures"] }))["cooling"], false);
        assert_eq!(health_handle(&json!({ "action": "markOk", "url": "https://a", "failures": second["failures"] }))["failures"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn auto_candidates_prefers_exact_episode() {
        let list = vec![
            json!({ "source": "A", "title": "斗破苍穹", "episodeTitle": "第2集", "episodeId": 2 }),
            json!({ "source": "B", "title": "斗破苍穹", "episodeTitle": "第10集", "episodeId": 10 }),
            json!({ "source": "C", "title": "斗破苍穹 年番", "episodeTitle": "合集", "episodeId": 3 }),
        ];
        let picks = auto_candidates(&list, "斗破苍穹", Some(1), "10");
        assert_eq!(picks.len(), 3);
        assert_eq!(picks[0]["episodeId"], 10);
    }

    #[test]
    fn settings_keys_and_fetch_guard() {
        assert_eq!(settings_from_map(&json!({ "danmaku": {"enabled": true} }))["enabled"], true);
        assert_eq!(settings_from_map(&json!({ "x": 7 })), json!(7));
        assert_eq!(handle(&json!({ "action": "fetchGuard", "episodeId": 0, "source": "A" }))["allowed"], false);
        assert_eq!(handle(&json!({ "action": "fetchGuard", "episodeId": 9, "source": "A" }))["allowed"], true);
    }

    #[test]
    fn available_endpoints_skips_cooling() {
        let r = handle(&json!({
            "action": "availableEndpoints", "nowMs": 100,
            "endpoints": [
                {"url":"https://a","enabled":true},
                {"url":"https://b","enabled":true},
                {"url":"https://c","enabled":false}
            ],
            "failures": [{"url":"https://a","untilMs":500}]
        }));
        let arr = r["endpoints"].as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["url"], "https://b");
    }
}
