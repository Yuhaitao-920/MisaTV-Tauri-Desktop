//! 对齐上游 `services/follow_center/follow_catalog.dart`、
//! `services/matching/episode_continuation.dart`、`services/matching/episode_matcher.dart`。
//! 追剧目录 → 作品/集状态还原（显式 watched 优先、最新进度兜底）、
//! 打开计划新鲜度与身份可信校验、跨源续播与跨源集匹配决策。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn arr(v: &Value, key: &str) -> Vec<Value> {
    v.get(key).and_then(Value::as_array).cloned().unwrap_or_default()
}
fn obj(v: &Value, key: &str) -> Value {
    v.get(key).cloned().unwrap_or_else(|| json!({}))
}

fn episode_from_catalog(ep: &Value, marks: &[Value]) -> Value {
    let mut watched: Option<bool> = None;
    let mut position_ms = 0i64;
    let mut duration_ms = 0i64;
    let mut last_played_at = 0i64;
    let mut latest = -1i64;
    for mark in marks {
        match s(mark, "status") {
            "watched" => watched = Some(true),
            "unwatched" => {
                if watched.is_none() { watched = Some(false); }
            }
            "inProgress" => {
                if watched.is_none() { watched = Some(false); }
                let updated = i(mark, "updatedAtMs");
                if updated >= latest {
                    latest = updated;
                    position_ms = i(mark, "positionMs");
                    duration_ms = i(mark, "durationMs");
                    last_played_at = updated;
                }
            }
            _ => {}
        }
    }
    let watched_marks: Vec<&Value> = marks.iter().filter(|m| s(m, "status") == "watched").collect();
    let unwatched_marks: Vec<&Value> = marks.iter().filter(|m| s(m, "status") == "unwatched").collect();
    if !watched_marks.is_empty() {
        watched = Some(true);
        if let Some(rec) = watched_marks.iter().max_by_key(|m| i(m, "updatedAtMs")) {
            let d = i(rec, "durationMs");
            if d > 0 {
                duration_ms = d;
                position_ms = d;
            }
            if i(rec, "updatedAtMs") > 0 { last_played_at = i(rec, "updatedAtMs"); }
        }
    } else if !unwatched_marks.is_empty() {
        if let Some(rec) = unwatched_marks.iter().max_by_key(|m| i(m, "updatedAtMs")) {
            if latest <= i(rec, "updatedAtMs") {
                watched = Some(false);
                position_ms = 0;
            }
        }
    }
    json!({
        "id": s(ep, "token"),
        "label": s(ep, "label"),
        "order": i(ep, "order"),
        "regular": b(ep, "regular"),
        "trusted": b(ep, "trusted"),
        "available": b(ep, "available"),
        "watched": watched,
        "positionMs": position_ms,
        "durationMs": duration_ms,
        "lastPlayedAt": last_played_at,
        "scheduledAt": ep.get("scheduledAt").cloned().unwrap_or(Value::Null),
        "estimated": b(ep, "estimated"),
    })
}

/// 对齐 `buildFollowWorkFromCatalog`：按 `token` 归并 watchMarks，显式 watched 优先。
pub fn build_follow_work_from_catalog(catalog: &Value, watch_marks: &[Value], legacy_episodes: &[Value]) -> Value {
    let work_id = s(catalog, "workId");
    let mut marks_by_token: std::collections::BTreeMap<String, Vec<Value>> = std::collections::BTreeMap::new();
    for mark in watch_marks {
        let raw_key = s(mark, "rawKey").trim();
        let prefix = format!("{work_id}|");
        let token = if let Some(rest) = raw_key.strip_prefix(&prefix) {
            match rest.rfind("|v") { Some(sep) => rest[..sep].trim().to_string(), None => rest.trim().to_string() }
        } else {
            raw_key.to_string()
        };
        if !token.is_empty() {
            marks_by_token.entry(token).or_default().push(mark.clone());
        }
    }
    let mut episodes = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for group in ["episodes", "specials", "untrusted"] {
        for ep in arr(catalog, group) {
            let token = s(&ep, "token").to_string();
            if token.is_empty() { continue; }
            seen.insert(token.clone());
            episodes.push(episode_from_catalog(&ep, marks_by_token.get(&token).map(Vec::as_slice).unwrap_or(&[])));
        }
    }
    for legacy in legacy_episodes {
        let token = s(legacy, "id").trim().to_string();
        if token.is_empty() || !seen.insert(token.clone()) { continue; }
        let mut ep = json!({
            "id": token, "label": s(legacy, "label"), "order": i(legacy, "order"),
            "regular": true, "trusted": true, "available": true, "watched": legacy.get("watched").cloned().unwrap_or(Value::Null),
            "positionMs": i(legacy, "positionMs"), "durationMs": i(legacy, "durationMs"),
            "lastPlayedAt": i(legacy, "lastPlayedAt"), "scheduledAt": Value::Null, "estimated": false,
        });
        if let Some(marks) = marks_by_token.get(&token) {
            ep = episode_from_catalog(&ep, marks);
        }
        episodes.push(ep);
    }
    let mut work = catalog.clone();
    if !work.is_object() { work = json!({}); }
    work.as_object_mut().unwrap().insert("episodes".into(), Value::Array(episodes));
    work
}

/// 对齐 `verifyFollowLaunchPlan`：档案切换、详情陈旧、集信任/冲突/可用性逐级校验。
pub fn verify_follow_launch_plan(plan: &Value, fresh_catalog: &Value, active_scope: &str) -> Value {
    let unavailable = |reason: &str, message: &str| {
        json!({"kind": "unavailable", "reason": reason, "message": message,
               "scope": plan.get("scope").cloned().unwrap_or(Value::Null),
               "episodeToken": plan.get("episodeToken").cloned().unwrap_or(Value::Null)})
    };
    if s(plan, "scope") != active_scope {
        return unavailable("scopeMismatch", "已切换档案，已取消本次打开");
    }
    if s(plan, "kind") != "openable" {
        return plan.clone();
    }
    if !b(fresh_catalog, "refreshed") || b(fresh_catalog, "stale") {
        return unavailable("detailUnavailable", "当前详情暂不可用，请稍后重试");
    }
    let token = s(plan, "episodeToken");
    if token.is_empty() {
        return unavailable("episodeNotFound", "没有可打开的目标集");
    }
    let mut found: Option<Value> = None;
    for group in ["episodes", "specials", "untrusted"] {
        for ep in arr(fresh_catalog, group) {
            if s(&ep, "token") == token {
                found = Some(ep);
                break;
            }
        }
        if found.is_some() { break; }
    }
    let Some(episode) = found else {
        return unavailable("episodeUnavailable", "当前详情中没有这一集");
    };
    if !b(&episode, "trusted") {
        return unavailable("episodeUntrusted", "这一集的身份无法确认，请进入详情手动选择");
    }
    if b(&episode, "hasConflict") {
        return json!({"kind": "needsChoice", "reason": "identityConflict",
                      "message": "同一集存在不同版本或季冲突，请进入详情选择",
                      "scope": s(plan, "scope"), "episodeToken": token});
    }
    if !b(&episode, "available") || b(&episode, "missingNow") || arr(&episode, "lines").is_empty() {
        return unavailable("episodeUnavailable", "这一集当前暂不可用");
    }
    let lines = arr(&episode, "lines");
    let mut presence = lines[0].clone();
    let preferred = s(plan, "matchedFlag");
    if !preferred.is_empty() {
        for line in &lines {
            if s(line, "flag") == preferred {
                presence = line.clone();
                break;
            }
        }
    }
    let version_tags = arr(&episode, "versionTags");
    let version = if version_tags.len() == 1 { s(&version_tags[0], "") } else { "" };
    let start_ms = i(plan, "startMs");
    json!({
        "kind": "openable",
        "reason": if start_ms > 0 { "resume" } else { s(plan, "reason") },
        "message": if start_ms > 0 { "继续播放" } else { "开始播放" },
        "scope": s(plan, "scope"),
        "workId": s(plan, "workId"),
        "title": s(plan, "title"),
        "episodeToken": token,
        "episodeLabel": s(&episode, "label"),
        "startMs": start_ms,
        "versionId": version,
        "matchedFlag": s(&presence, "flag"),
        "matchedIndex": i(&presence, "index"),
        "matchedEpisodeName": s(&presence, "label"),
    })
}

/// 对齐 `followAutoMarkEnabled`。
pub fn follow_auto_mark_enabled(book: &Value) -> bool {
    b(book, "autoMarkWatched")
}

fn episode_list(detail: &Value, flag: &str) -> Vec<Value> {
    let flags = detail.get("flags").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>())
        .unwrap_or_default();
    if flags.is_empty() {
        return arr(detail, "episodes");
    }
    let target = if flag.is_empty() { flags[0].as_str() } else { flag };
    for list in arr(detail, "episodeLists") {
        if s(&list, "flag") == target {
            return arr(&list, "episodes");
        }
    }
    arr(detail, "episodes")
}

fn episode_ref(ep: &Value, duration_ms: Option<i64>, version_id: Option<&str>) -> Value {
    json!({
        "name": s(ep, "name"),
        "durationMs": duration_ms.unwrap_or_else(|| i(ep, "durationMs")),
        "versionId": version_id.unwrap_or_else(|| s(ep, "versionId")),
    })
}

fn timeline_compatible(a: &Value, b: &Value) -> bool {
    let va = s(a, "versionId");
    let vb = s(b, "versionId");
    if !va.is_empty() && !vb.is_empty() && va != vb {
        return false;
    }
    let da = i(a, "durationMs");
    let db = i(b, "durationMs");
    if da > 0 && db > 0 {
        let diff = (da - db).abs();
        if diff > (da.max(db) * 15 / 100).max(120_000) {
            return false;
        }
    }
    true
}

/// 对齐 `matchAcrossVod` 的核心纯判定：源选集下标校验 → 候选展开 → 作品可信/集唯一/时间轴相容 → 是否携带进度。
pub fn match_across_vod(q: &Value) -> Value {
    let source = obj(q, "source");
    let source_index = i(q, "sourceEpisodeIndex");
    let position_ms = i(q, "positionMs");
    let source_detail = obj(&source, "detail");
    let source_flag = s(&source, "flag");
    let source_episodes = episode_list(&source_detail, source_flag);
    let no_match = |reason: &str| json!({
        "decision": "noCandidate", "workTrusted": false, "episodeUnique": false,
        "timelineCompatible": false, "trustedSameEpisode": false, "allowCarryProgress": false,
        "candidateIndices": [], "matches": [], "reasons": [reason],
        "suggestedStartMs": null, "restartRecommended": false,
    });
    if source_index < 0 || source_index >= source_episodes.len() as i64 {
        return no_match("episodeMetaMissing");
    }
    let source_ep = episode_ref(&source_episodes[source_index as usize],
                                q.get("sourceDurationMs").and_then(Value::as_i64),
                                q.get("sourceVersionId").and_then(Value::as_str));
    let candidates = arr(q, "candidates");
    let cand_durations = obj(q, "candidateDurationsMs");
    let cand_versions = obj(q, "candidateVersionIds");
    let mut matches = Vec::new();
    let mut candidate_indices = Vec::new();
    for (ci, cand) in candidates.iter().enumerate() {
        let detail = obj(cand, "detail");
        let flag = s(cand, "flag");
        let episodes = episode_list(&detail, flag);
        let durations = cand_durations.get(ci.to_string()).and_then(Value::as_array).cloned().unwrap_or_default();
        let versions = cand_versions.get(ci.to_string()).and_then(Value::as_array).cloned().unwrap_or_default();
        for (ei, ep) in episodes.iter().enumerate() {
            let target = episode_ref(ep,
                durations.get(ei).and_then(Value::as_i64),
                versions.get(ei).and_then(Value::as_str));
            let name_eq = s(&source_ep, "name") == s(&target, "name");
            if !name_eq { continue; }
            let compatible = timeline_compatible(&source_ep, &target);
            matches.push(json!({
                "candidateIndex": ci, "episodeIndex": ei, "name": s(&target, "name"),
                "timelineCompatible": compatible, "nameMatch": name_eq,
            }));
            candidate_indices.push(ei);
        }
    }
    candidate_indices.sort_unstable();
    candidate_indices.dedup();
    if matches.is_empty() {
        return no_match("noCandidate");
    }
    let work_trusted = candidates.len() == 1;
    let episode_unique = candidate_indices.len() == 1;
    let timeline_ok = matches.iter().all(|m| b(m, "timelineCompatible"));
    let trusted_same = work_trusted && episode_unique && timeline_ok;
    let best = &matches[0];
    let target_duration = i(&source_episodes[best["episodeIndex"].as_u64().unwrap_or(0) as usize], "durationMs");
    let allow_carry = trusted_same && position_ms > 0 && (target_duration <= 0 || target_duration >= position_ms);
    json!({
        "decision": if allow_carry { "carryProgress" } else if trusted_same { "restart" } else { "needsChoice" },
        "workTrusted": work_trusted,
        "episodeUnique": episode_unique,
        "timelineCompatible": timeline_ok,
        "trustedSameEpisode": trusted_same,
        "allowCarryProgress": allow_carry,
        "candidateIndices": candidate_indices,
        "matches": matches,
        "reasons": if allow_carry { vec!["trustedSameEpisode"] } else { vec!["insufficientEvidence"] },
        "suggestedStartMs": if allow_carry { position_ms } else { 0 },
        "restartRecommended": !allow_carry,
        "candidateWorkIndex": best["candidateIndex"],
        "candidateEpisodeIndex": best["episodeIndex"],
    })
}

/// 对齐 `resolveCrossSourceContinuation`：基于 `matchAcrossVod` 生成跨源续播候选项与选择结果。
pub fn resolve_cross_source_continuation(q: &Value) -> Value {
    let source_detail = obj(q, "sourceDetail");
    let source_flag = s(q, "sourceFlag");
    let source_index = i(q, "sourceIndex");
    let episodes = episode_list(&source_detail, source_flag);
    if source_index < 0 || source_index >= episodes.len() as i64 {
        return json!({"status": "noCandidate", "options": [], "message": "源选集下标无效，无法自动续播"});
    }
    let candidates = arr(q, "candidates");
    if candidates.is_empty() {
        return json!({"status": "noCandidate", "options": [], "message": "无可用跨源候选"});
    }
    let mut options = Vec::new();
    for (ci, cand) in candidates.iter().enumerate() {
        let detail = obj(cand, "detail");
        let flag = if s(cand, "flag").is_empty() { s(&detail, "flag") } else { s(cand, "flag") };
        let list = episode_list(&detail, &flag);
        let matched = match_across_vod(&json!({
            "source": {"detail": source_detail, "flag": source_flag},
            "sourceEpisodeIndex": source_index,
            "positionMs": i(q, "positionMs"),
            "candidates": [cand],
        }));
        options.push(json!({
            "candidateIndex": ci,
            "siteKey": s(cand, "siteKey"),
            "flag": flag,
            "episodeCount": list.len(),
            "allowCarryProgress": b(&matched, "allowCarryProgress"),
            "suggestedStartMs": matched.get("suggestedStartMs").cloned().unwrap_or(Value::Null),
            "item": cand,
        }));
    }
    let chosen = options.iter().find(|o| b(o, "allowCarryProgress")).cloned();
    let status = if chosen.is_some() { "auto" } else if options.len() == 1 { "single" } else { "needsChoice" };
    json!({"status": status, "options": options, "chosen": chosen, "message": ""})
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "buildFollowWorkFromCatalog" => build_follow_work_from_catalog(&obj(q, "catalog"), &arr(q, "watchMarks"), &arr(q, "legacyEpisodes")),
        "verifyFollowLaunchPlan" => verify_follow_launch_plan(&obj(q, "plan"), &obj(q, "freshCatalog"), s(q, "activeScope")),
        "followAutoMarkEnabled" => json!({"enabled": follow_auto_mark_enabled(q)}),
        "matchAcrossVod" => match_across_vod(q),
        "resolveCrossSourceContinuation" => resolve_cross_source_continuation(q),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_watch_marks_override_and_launch_plan_guard() {
        let catalog = json!({
            "workId": "w1", "refreshed": true, "stale": false,
            "episodes": [{"token": "S1E1", "label": "第1集", "order": 1, "regular": true,
                          "trusted": true, "available": true, "versionTags": ["V1"],
                          "lines": [{"flag": "f1", "index": 0, "label": "第1集"}]}]
        });
        let marks = vec![
            json!({"rawKey": "w1|S1E1", "status": "inProgress", "positionMs": 5000, "durationMs": 60000, "updatedAtMs": 1000}),
            json!({"rawKey": "w1|S1E1", "status": "watched", "positionMs": 0, "durationMs": 60000, "updatedAtMs": 2000}),
        ];
        let work = build_follow_work_from_catalog(&catalog, &marks, &[]);
        assert_eq!(work["episodes"][0]["watched"], true);
        assert_eq!(work["episodes"][0]["positionMs"], 60000);
        let plan = json!({"kind": "openable", "scope": "m1", "episodeToken": "S1E1", "startMs": 0, "reason": "manual"});
        let ok = verify_follow_launch_plan(&plan, &catalog, "m1");
        assert_eq!(ok["kind"], "openable");
        assert_eq!(ok["matchedFlag"], "f1");
        assert_eq!(verify_follow_launch_plan(&plan, &catalog, "m2")["reason"], "scopeMismatch");
        let stale = json!({"refreshed": false, "stale": true});
        assert_eq!(verify_follow_launch_plan(&plan, &stale, "m1")["reason"], "detailUnavailable");
        assert_eq!(follow_auto_mark_enabled(&json!({"autoMarkWatched": true})), true);
    }

    #[test]
    fn cross_source_match_and_continuation() {
        let detail = json!({"flags": ["f1"], "episodeLists": [{"flag": "f1", "episodes": [
            {"name": "第1集", "durationMs": 60000, "versionId": "v1"},
            {"name": "第2集", "durationMs": 60000, "versionId": "v1"}
        ]}]});
        let cand = json!({"detail": detail, "flag": "f1", "siteKey": "site2"});
        let q = json!({"source": {"detail": detail, "flag": "f1"}, "sourceEpisodeIndex": 0,
                       "positionMs": 12000, "candidates": [cand]});
        let m = match_across_vod(&q);
        assert_eq!(m["allowCarryProgress"], true);
        assert_eq!(m["suggestedStartMs"], 12000);
        assert_eq!(m["candidateIndices"], json!([0]));
        let bad = match_across_vod(&json!({"source": {"detail": detail, "flag": "f1"},
                                           "sourceEpisodeIndex": 99, "positionMs": 1, "candidates": []}));
        assert_eq!(bad["decision"], "noCandidate");
        let cont = resolve_cross_source_continuation(&json!({"sourceDetail": detail, "sourceFlag": "f1",
            "sourceIndex": 0, "positionMs": 12000, "candidates": [cand]}));
        assert_eq!(cont["status"], "auto");
        assert_eq!(cont["chosen"]["suggestedStartMs"], 12000);
    }
}
