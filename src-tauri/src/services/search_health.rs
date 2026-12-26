//! 对齐上游 `lib/services/search_service.dart` 的搜索健康度与结果归并口径。
//!
//! - `healthKeyOf`：同一个 key 在不同订阅里可能指向不同 API，带 `\0<api>` 避免串状态；
//! - `markSiteHealthy` / `markSiteFailed`：成功自愈，失败计入连续失败并触发冷却；
//! - `tierOf`：CMS 优先 → Kazumi → JS/PY → JAR/加固壳，慢源不把快源往后挤；
//! - `rankItems`：相关度优先，同级按源类型、片名、来源名、id 稳定排序；
//! - `absorb`：同片多源保留响应更快的源类型，顺带补封面并记录同源数。

use serde_json::{json, Map, Value};
use std::collections::HashMap;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// 健康记录身份：`key\0api`，与上游 `healthKeyOf` 一致。
pub fn health_key_of(key: &str, api: &str) -> String {
    format!("{key}\0{api}")
}

pub fn mark_site_healthy(health: &Map<String, Value>, key: &str, api: &str) -> Value {
    let mut next = health.clone();
    let id = health_key_of(key, api);
    next.insert(id.clone(), json!({ "failures": 0, "cooldownUntilMs": 0, "lastError": "" }));
    json!({ "health": next, "healthKey": id, "healthy": true })
}

pub fn mark_site_failed(
    health: &Map<String, Value>,
    key: &str,
    api: &str,
    error: &str,
    now_ms: i64,
) -> Value {
    let mut next = health.clone();
    let id = health_key_of(key, api);
    let prev = next.get(&id).and_then(|v| v.get("failures")).and_then(Value::as_i64).unwrap_or(0);
    let failures = (prev + 1).min(10);
    // 连续失败阶梯冷却：1s, 2s, 4s, 8s, 16s, 32s, 64s（上限 64s）。
    let cooldown_ms = 1000_i64 << (failures - 1).min(6);
    next.insert(
        id.clone(),
        json!({
            "failures": failures,
            "cooldownUntilMs": now_ms + cooldown_ms,
            "lastError": error,
        }),
    );
    json!({ "health": next, "healthKey": id, "failures": failures, "cooldownMs": cooldown_ms })
}

pub fn is_site_in_cooldown(health: &Map<String, Value>, key: &str, api: &str, now_ms: i64) -> bool {
    let id = health_key_of(key, api);
    health
        .get(&id)
        .and_then(|v| v.get("cooldownUntilMs"))
        .and_then(Value::as_i64)
        .map(|until| until > now_ms)
        .unwrap_or(false)
}

/// 源类型分级：CMS(0) → Kazumi(1) → JS/PY(2) → JAR/加固壳(3) → 未知(4)。
pub fn tier_of(site: Option<&Value>) -> i32 {
    let Some(s) = site else {
        return 4;
    };
    let api = s.get("api").and_then(Value::as_str).unwrap_or("");
    let kind = s.get("type").and_then(Value::as_i64).unwrap_or(0);
    let is_jar = api.contains(".jar")
        || api.contains("csp_")
        || s.get("isJarSpider").and_then(Value::as_bool).unwrap_or(false);
    if is_jar {
        return 3;
    }
    if kind == 3 {
        return 2;
    }
    if api.contains("bangumi") || api.contains("kazumi") || s.get("isKazumi").and_then(Value::as_bool).unwrap_or(false) {
        return 1;
    }
    0
}

fn compact(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '·' | '-' | '_' | ':' | '：' | '（' | '）' | '(' | ')' | '[' | ']'))
        .collect::<String>()
        .to_lowercase()
}

fn dice(a: &str, b: &str) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let bigrams = |s: &str| -> HashMap<String, usize> {
        let chars: Vec<char> = s.chars().collect();
        let mut m = HashMap::new();
        if chars.len() == 1 {
            m.insert(chars[0].to_string(), 1);
            return m;
        }
        for w in chars.windows(2) {
            *m.entry(w.iter().collect()).or_insert(0) += 1;
        }
        m
    };
    let x = bigrams(a);
    let y = bigrams(b);
    let inter: usize = x.iter().map(|(k, v)| (*v).min(y.get(k).copied().unwrap_or(0))).sum();
    let total: usize = x.values().sum::<usize>() + y.values().sum::<usize>();
    if total == 0 {
        0.0
    } else {
        2.0 * inter as f64 / total as f64
    }
}

pub fn search_title_score(query: &str, candidate: &str) -> i32 {
    let q = compact(query);
    let c = compact(candidate);
    if q.is_empty() || c.is_empty() {
        return 0;
    }
    if c == q {
        return 100;
    }
    let clip = candidate.contains("解说")
        || candidate.contains("速看")
        || candidate.contains("预告")
        || candidate.contains("片段");
    let penalty = if clip { 15 } else { 0 };
    if c.contains(&q) {
        return (85 - penalty).max(0);
    }
    if q.starts_with(&c) || c.starts_with(&q) {
        return (70 - penalty).max(0);
    }
    let sim = dice(&q, &c);
    if sim >= 0.75 {
        return ((sim * 70.0).round() as i32 - penalty).max(0);
    }
    0
}

pub fn dedupe_key(name: &str, year: &str) -> String {
    format!("{}|{}", compact(name), year.trim())
}

/// 同片多源归并：保留 tier 更小的源类型，顺带补封面并累计同源数。
pub fn absorb(merged: &mut Map<String, Value>, counts: &mut HashMap<String, i32>, item: &Value, sites: &[Value]) {
    let name = item.get("name").and_then(Value::as_str).unwrap_or("");
    let year = item.get("year").and_then(Value::as_str).unwrap_or("");
    let key = dedupe_key(name, year);
    *counts.entry(key.clone()).or_insert(0) += 1;
    let Some(existing) = merged.get(&key).cloned() else {
        merged.insert(key, item.clone());
        return;
    };
    let source_key = item.get("sourceKey").and_then(Value::as_str).unwrap_or("");
    let site = sites.iter().find(|s| s.get("key").and_then(Value::as_str) == Some(source_key));
    let old_source = existing.get("sourceKey").and_then(Value::as_str).unwrap_or("");
    let old_site = sites.iter().find(|s| s.get("key").and_then(Value::as_str) == Some(old_source));
    let keep_item = if tier_of(site) < tier_of(old_site) { item } else { &existing };
    let other = if std::ptr::eq(keep_item, item) { &existing } else { item };
    let mut keep = keep_item.clone();
    let keep_pic = keep.get("pic").and_then(Value::as_str).unwrap_or("");
    if keep_pic.is_empty() {
        if let Some(pic) = other.get("pic").and_then(Value::as_str) {
            if !pic.is_empty() && keep.as_object_mut().is_some() {
                keep["pic"] = json!(pic);
            }
        }
    }
    merged.insert(key, keep);
}

pub fn rank_items(items: &[Value], query: &str, sites: &[Value]) -> Vec<Value> {
    let mut scored: Vec<(i32, i32, &Value)> = items
        .iter()
        .map(|item| {
            let name = item.get("name").and_then(Value::as_str).unwrap_or("");
            let source_key = item.get("sourceKey").and_then(Value::as_str).unwrap_or("");
            let site = sites.iter().find(|s| s.get("key").and_then(Value::as_str) == Some(source_key));
            (search_title_score(query, name), tier_of(site), item)
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| {
                let na = a.2.get("name").and_then(Value::as_str).unwrap_or("");
                let nb = b.2.get("name").and_then(Value::as_str).unwrap_or("");
                na.cmp(nb)
            })
            .then_with(|| {
                let sa = a.2.get("sourceName").and_then(Value::as_str).unwrap_or("");
                let sb = b.2.get("sourceName").and_then(Value::as_str).unwrap_or("");
                sa.cmp(sb)
            })
    });
    scored.into_iter().map(|(_, _, v)| v.clone()).collect()
}

/// 对齐 `SearchAccumulator.allSnapshot`：「全部」保留每个源的原始条目，
/// 不做跨源同名去重（否则网盘/CMS 先返回的同名资源会折叠掉视频网站结果）。
pub fn all_snapshot(source_items: &[Value], counts: &HashMap<String, i32>, query: &str, sites: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for list in source_items {
        let Some(items) = list.as_array() else { continue };
        for item in items {
            let key = dedupe_key(
                item.get("name").and_then(Value::as_str).unwrap_or(""),
                item.get("year").and_then(Value::as_str).unwrap_or(""),
            );
            let same = (counts.get(&key).copied().unwrap_or(1) - 1).max(0);
            let mut copy = item.clone();
            if copy.get("sameFromOtherSources").and_then(Value::as_i64).unwrap_or(0) != same as i64 {
                copy["sameFromOtherSources"] = json!(same);
            }
            out.push(copy);
        }
    }
    rank_items(&out, query, sites)
}

/// 上游 `SearchProgress.perSource` / `SearchPerSource`：
/// 逐源 `{key, name, status, count, error, ms}`，status ∈ ok / empty / error。
pub fn per_source_progress(
    source_items: &[Value],
    sites: &[Value],
    timings: Option<&HashMap<String, i64>>,
) -> Vec<Value> {
    let mut out = Vec::new();
    for (idx, list) in source_items.iter().enumerate() {
        let key = s(list, "key");
        let name = s(list, "name");
        let count = list.get("items").and_then(Value::as_array).map(|a| a.len() as i64).unwrap_or(0);
        let error = s(list, "error");
        let status = if !error.is_empty() {
            "error"
        } else if count > 0 {
            "ok"
        } else {
            "empty"
        };
        let ms = timings
            .and_then(|m| m.get(key).or_else(|| m.get(&(idx as i64).to_string())))
            .copied()
            .unwrap_or(0);
        let site_name = sites
            .iter()
            .find(|site| s(site, "key") == key)
            .map(|site| s(site, "name"))
            .unwrap_or("");
        out.push(json!({
            "key": key,
            "name": if name.is_empty() { site_name } else { name },
            "status": status,
            "count": count,
            "error": error,
            "ms": ms,
        }));
    }
    out
}

/// 对齐 `SearchAccumulator.scheduleEmit`：全部完成时立即发射 finished，
/// 否则按 `emitInterval` 节流，避免每来一个源都刷一次 UI。
pub fn schedule_emit(
    done: usize,
    usable: usize,
    timer_active: bool,
    emit_interval_ms: i64,
    now_ms: i64,
) -> Value {
    if done >= usable {
        json!({ "finished": true, "emit": true, "startTimer": false, "atMs": now_ms })
    } else if timer_active {
        json!({ "finished": false, "emit": false, "startTimer": false, "atMs": now_ms })
    } else {
        json!({ "finished": false, "emit": false, "startTimer": true, "atMs": now_ms + emit_interval_ms })
    }
}

pub fn handle(args: &Value) -> Value {
    let health = args
        .get("health")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let key = args.get("key").and_then(Value::as_str).unwrap_or("");
    let api = args.get("api").and_then(Value::as_str).unwrap_or("");
    match args.get("action").and_then(Value::as_str).unwrap_or("healthKey") {
        "healthKey" => json!({ "healthKey": health_key_of(key, api) }),
        "healthy" => mark_site_healthy(&health, key, api),
        "failed" => mark_site_failed(
            &health,
            key,
            api,
            args.get("error").and_then(Value::as_str).unwrap_or(""),
            args.get("nowMs").and_then(Value::as_i64).unwrap_or(0),
        ),
        "cooldown" => json!({
            "inCooldown": is_site_in_cooldown(
                &health, key, api,
                args.get("nowMs").and_then(Value::as_i64).unwrap_or(0),
            )
        }),
        "perSource" => {
            let sites = args.get("sites").and_then(Value::as_array).cloned().unwrap_or_default();
            let source_items = args.get("sourceItems").and_then(Value::as_array).cloned().unwrap_or_default();
            let timings = args.get("timings").and_then(Value::as_object).map(|m| {
                m.iter().filter_map(|(k, v)| v.as_i64().map(|n| (k.clone(), n))).collect::<HashMap<_, _>>()
            });
            json!({ "perSource": per_source_progress(&source_items, &sites, timings.as_ref()) })
        }
        "tier" => json!({ "tier": tier_of(args.get("site")) }),
        "score" => json!({
            "score": search_title_score(
                args.get("query").and_then(Value::as_str).unwrap_or(""),
                args.get("candidate").and_then(Value::as_str).unwrap_or(""),
            )
        }),
        "rank" => {
            let sites = args.get("sites").and_then(Value::as_array).cloned().unwrap_or_default();
            let items = args.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "items": rank_items(&items, args.get("query").and_then(Value::as_str).unwrap_or(""), &sites) })
        }
        "allSnapshot" => {
            let sites = args.get("sites").and_then(Value::as_array).cloned().unwrap_or_default();
            let source_items = args.get("sourceItems").and_then(Value::as_array).cloned().unwrap_or_default();
            let mut counts: HashMap<String, i32> = HashMap::new();
            for list in &source_items {
                if let Some(items) = list.as_array() {
                    for item in items {
                        let k = dedupe_key(
                            item.get("name").and_then(Value::as_str).unwrap_or(""),
                            item.get("year").and_then(Value::as_str).unwrap_or(""),
                        );
                        *counts.entry(k).or_insert(0) += 1;
                    }
                }
            }
            json!({ "items": all_snapshot(&source_items, &counts, args.get("query").and_then(Value::as_str).unwrap_or(""), &sites) })
        }
        "scheduleEmit" => schedule_emit(
            args.get("done").and_then(Value::as_u64).unwrap_or(0) as usize,
            args.get("usable").and_then(Value::as_u64).unwrap_or(0) as usize,
            args.get("timerActive").and_then(Value::as_bool).unwrap_or(false),
            args.get("emitIntervalMs").and_then(Value::as_i64).unwrap_or(150),
            args.get("nowMs").and_then(Value::as_i64).unwrap_or(0),
        ),
        _ => json!({ "health": health }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_snapshot_keeps_duplicate_names_and_schedule_emit_throttles() {
        let lists = vec![
            json!([{"name": "权力的游戏", "year": "2011", "sourceName": "A"}]),
            json!([{"name": "权力的游戏", "year": "2011", "sourceName": "B"}]),
        ];
        let mut counts = HashMap::new();
        *counts.entry(dedupe_key("权力的游戏", "2011")).or_insert(0) = 2;
        let all = all_snapshot(&lists, &counts, "权力的游戏", &[]);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0]["sameFromOtherSources"], 1);
        assert_eq!(schedule_emit(1, 3, false, 150, 1000), json!({
            "finished": false, "emit": false, "startTimer": true, "atMs": 1150
        }));
        assert_eq!(schedule_emit(3, 3, true, 150, 1000)["finished"], true);
    }

    #[test]
    fn health_key_distinguishes_same_key_different_api() {
        assert_ne!(health_key_of("a", "api1"), health_key_of("a", "api2"));
    }

    #[test]
    fn failures_escalate_and_success_heals() {
        let r = mark_site_failed(&Map::new(), "a", "api1", "timeout", 1000);
        assert_eq!(r["failures"], 1);
        assert_eq!(r["cooldownMs"], 1000);
        let health = r["health"].as_object().unwrap().clone();
        assert!(is_site_in_cooldown(&health, "a", "api1", 1500));
        assert!(!is_site_in_cooldown(&health, "a", "api1", 2500));
        let r = mark_site_healthy(&health, "a", "api1");
        assert_eq!(r["health"]["a\0api1"]["failures"], 0);
    }

    #[test]
    fn tier_orders_cms_before_jar() {
        assert_eq!(tier_of(Some(&json!({"api":"https://cms/api.php/vod","type":0}))), 0);
        assert_eq!(tier_of(Some(&json!({"api":"https://x/j.js","type":3}))), 2);
        assert_eq!(tier_of(Some(&json!({"api":"csp_NewDouBanGuard","type":0}))), 3);
    }

    #[test]
    fn rank_prefers_exact_then_cms() {
        let sites = vec![
            json!({"key":"cms","api":"https://cms/api.php/vod","type":0}),
            json!({"key":"jar","api":"csp_XGuard","type":0}),
        ];
        let items = vec![
            json!({"name":"奥德赛 解说","sourceKey":"cms","id":"2","sourceName":"CMS"}),
            json!({"name":"奥德赛","sourceKey":"jar","id":"1","sourceName":"JAR"}),
            json!({"name":"奥德赛","sourceKey":"cms","id":"3","sourceName":"CMS"}),
        ];
        let ranked = rank_items(&items, "奥德赛", &sites);
        assert_eq!(ranked[0]["id"], "3");
        assert_eq!(ranked[1]["id"], "1");
        assert_eq!(ranked[2]["id"], "2");
    }

    #[test]
    fn per_source_progress_emits_upstream_search_per_source() {
        let sites = vec![json!({"key": "s1", "name": "站点一"})];
        let source_items = vec![
            json!({"key": "s1", "name": "", "items": [{"name": "A"}]}),
            json!({"key": "s2", "name": "站点二", "items": []}),
            json!({"key": "s3", "name": "站点三", "error": "timeout", "items": []}),
        ];
        let mut timings = HashMap::new();
        timings.insert("s1".to_string(), 320);
        let rows = per_source_progress(&source_items, &sites, Some(&timings));
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["name"], "站点一");
        assert_eq!(rows[0]["status"], "ok");
        assert_eq!(rows[0]["count"], 1);
        assert_eq!(rows[0]["ms"], 320);
        assert_eq!(rows[1]["status"], "empty");
        assert_eq!(rows[2]["status"], "error");
        assert_eq!(rows[2]["error"], "timeout");
    }
}
