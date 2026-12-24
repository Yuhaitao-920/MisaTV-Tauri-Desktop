//! 追剧可信剧集目录与起播计划（对齐上游 `services/follow_center/follow_catalog.dart`）。
//!
//! 把宿主详情行转成一套规范剧集身份，合并两种观看态键
//! （旧完整键 `workId|S1E17|vunknown` 与短 token `S1E17`），并产出
//! `openable / needsChoice / unavailable` 三态起播结果。目录绝不存播放地址、
//! 请求头或凭据；本地探测日期永不作为播出日期。

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn opt_i32(v: &Value, key: &str) -> Option<i32> {
    v.get(key).and_then(|x| x.as_i64()).and_then(|n| i32::try_from(n).ok())
}

/// 解析规范剧集 token：`S1E17` / `S-E3` / `SP1:2` / `D20261218` / `IDX3`。
pub fn parse_follow_episode_token(raw: &str) -> Value {
    let token = raw.trim();
    let upper = token.to_uppercase();
    if let Some(rest) = upper.strip_prefix('S') {
        if let Some(e) = rest.find('E') {
            let season_str = rest[..e].trim();
            let ep_str = rest[e + 1..].trim();
            if (season_str.is_empty()
                || season_str == "-"
                || season_str.chars().all(|c| c.is_ascii_digit()))
                && !ep_str.is_empty()
                && ep_str.chars().all(|c| c.is_ascii_digit())
            {
                let season = if season_str.is_empty() {
                    None
                } else {
                    season_str.parse::<i32>().ok()
                };
                let episode = ep_str.parse::<i32>().unwrap_or(0);
                return json!({
                    "token": token, "season": season, "episode": episode,
                    "dateOrdinal": Value::Null, "isSpecial": false,
                    "trusted": true, "untrustedIndex": Value::Null,
                    "isRegular": true, "order": episode,
                });
            }
        }
    }
    if let Some(rest) = upper.strip_prefix("SP") {
        let (num_str, season_str) = match rest.split_once(':') {
            Some((a, b)) => (a, Some(b)),
            None => (rest, None),
        };
        if !num_str.is_empty() && num_str.chars().all(|c| c.is_ascii_digit()) {
            let season = season_str.and_then(|x| x.parse::<i32>().ok());
            return json!({
                "token": token, "season": season,
                "episode": num_str.parse::<i32>().unwrap_or(0),
                "dateOrdinal": Value::Null, "isSpecial": true,
                "trusted": true, "untrustedIndex": Value::Null,
                "isRegular": false, "order": Value::Null,
            });
        }
    }
    if let Some(rest) = upper.strip_prefix('D') {
        if rest.len() == 8 && rest.chars().all(|c| c.is_ascii_digit()) {
            return json!({
                "token": token, "season": Value::Null, "episode": Value::Null,
                "dateOrdinal": rest, "isSpecial": false,
                "trusted": true, "untrustedIndex": Value::Null,
                "isRegular": false, "order": Value::Null,
            });
        }
    }
    let idx = upper
        .strip_prefix("IDX")
        .and_then(|x| x.split('@').next())
        .and_then(|x| x.parse::<i32>().ok());
    json!({
        "token": token, "season": Value::Null, "episode": Value::Null,
        "dateOrdinal": Value::Null, "isSpecial": false,
        "trusted": false, "untrustedIndex": idx,
        "isRegular": false, "order": Value::Null,
    })
}

/// 规范观看态键：`workId|token|vVersionId`（versionId 缺失为 `unknown`）。
pub fn follow_watch_state_key_for(work_id: &str, token: &str, version_id: &str) -> String {
    let v = if version_id.trim().is_empty() { "unknown" } else { version_id.trim() };
    format!("{}|{}|v{}", work_id, token, v)
}

/// 同时接受旧完整键与短 token，解析为统一的剧集引用。
pub fn parse_follow_episode_ref(work_id: &str, raw: &str, version_id: &str) -> Value {
    let t = raw.trim();
    let (token, ver, legacy) = if let Some((wid, rest)) = t.split_once('|') {
        let (short, ver) = match rest.split_once('|') {
            Some((a, b)) => (a, b.trim_start_matches('v').to_string()),
            None => (rest, version_id.to_string()),
        };
        // 完整键前缀必须是同一作品，否则拒绝跨作品混用。
        if !wid.is_empty() && wid != work_id {
            return json!({"valid": false, "reason": "workIdMismatch"});
        }
        (short.to_string(), ver, true)
    } else {
        (t.to_string(), version_id.to_string(), false)
    };
    let effective_ver = if ver.is_empty() { "unknown".to_string() } else { ver.to_string() };
    let state_key = follow_watch_state_key_for(work_id, &token, &effective_ver);
    let identity = parse_follow_episode_token(&token);
    json!({
        "valid": true, "workId": work_id, "token": token,
        "versionId": effective_ver, "legacyFullKey": legacy,
        "stateKey": state_key, "identity": identity,
    })
}

/// 构建可信剧集目录：按 token + versionId 去重、合并观看态、可信序号优先排序。
///
/// 入参：`{ workId, episodes: [{token, name, versionId, scheduleTrust, airedAtMs, playable}],
///          watchStates: {stateKey: true} }`
pub fn build_follow_catalog(input: &Value) -> Value {
    let work_id = s(input, "workId");
    let raw_eps = input.get("episodes").and_then(Value::as_array).cloned().unwrap_or_default();
    let states = input.get("watchStates").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut by_token: BTreeMap<String, Value> = BTreeMap::new();

    for (idx, ep) in raw_eps.iter().enumerate() {
        let token = s(ep, "token");
        if token.is_empty() {
            continue;
        }
        let ver = s(ep, "versionId");
        let ver = if ver.is_empty() { "unknown".to_string() } else { ver };
        let identity = parse_follow_episode_token(&token);
        let state_key = follow_watch_state_key_for(&work_id, &token, &ver);
        let short_watched = states.get(&token).and_then(Value::as_bool).unwrap_or(false);
        let full_watched = states.get(&state_key).and_then(Value::as_bool).unwrap_or(false);
        let trust = match s(ep, "scheduleTrust").as_str() {
            "confirmed" => "confirmed",
            "estimated" => "estimated",
            _ => "none",
        };
        // 本地检测时间永不作为播出日期：只有 confirmed/estimated 才认 airedAtMs。
        let aired = if trust == "none" {
            Value::Null
        } else {
            ep.get("airedAtMs").cloned().unwrap_or(Value::Null)
        };
        // 同一 token 重复出现：优先保留可播、有明确日期、观看态为真的条目。
        let candidate = json!({
            "token": token.clone(), "name": s(ep, "name"), "versionId": ver,
            "stateKey": state_key, "identity": identity,
            "scheduleTrust": trust, "airedAtMs": aired,
            "playable": ep.get("playable").and_then(Value::as_bool).unwrap_or(true),
            "watched": short_watched || full_watched,
            "position": idx,
        });
        match by_token.get(&token) {
            None => { by_token.insert(token, candidate); }
            Some(old) => {
                let old_rank = (
                    old["playable"].as_bool().unwrap_or(false),
                    old["scheduleTrust"] != "none",
                    old["watched"].as_bool().unwrap_or(false),
                );
                let new_rank = (
                    candidate["playable"].as_bool().unwrap_or(false),
                    candidate["scheduleTrust"] != "none",
                    candidate["watched"].as_bool().unwrap_or(false),
                );
                if new_rank > old_rank {
                    by_token.insert(token, candidate);
                }
            }
        }
    }

    let mut items: Vec<Value> = by_token.into_values().collect();
    items.sort_by(|a, b| {
        let ao = a["identity"]["order"].as_i64();
        let bo = b["identity"]["order"].as_i64();
        match (ao, bo) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => {
                let ai = a["identity"]["untrustedIndex"].as_i64().unwrap_or(i64::MAX);
                let bi = b["identity"]["untrustedIndex"].as_i64().unwrap_or(i64::MAX);
                ai.cmp(&bi).then_with(|| a["position"].as_u64().cmp(&b["position"].as_u64()))
            }
        }
    });
    let total = items.len();
    let watched = items.iter().filter(|x| x["watched"].as_bool().unwrap_or(false)).count();
    json!({
        "workId": work_id,
        "episodes": items,
        "total": total,
        "watchedCount": watched,
    })
}

/// 三态起播计划：openable / needsChoice / unavailable。
pub fn plan_follow_launch(input: &Value) -> Value {
    let catalog = build_follow_catalog(input);
    let eps = catalog.get("episodes").and_then(Value::as_array).cloned().unwrap_or_default();
    let wanted = s(input, "wantedToken");
    if eps.is_empty() {
        return json!({"kind": "unavailable", "reason": "noCatalog", "episode": Value::Null});
    }
    let pick = if !wanted.is_empty() {
        eps.iter().find(|e| s(e, "token") == wanted).cloned()
    } else {
        // 优先第一个未看且可播的可信正片，其次第一个可播集。
        eps.iter()
            .find(|e| e["playable"].as_bool().unwrap_or(false)
                && !e["watched"].as_bool().unwrap_or(false)
                && e["identity"]["isRegular"].as_bool().unwrap_or(false))
            .or_else(|| eps.iter().find(|e| e["playable"].as_bool().unwrap_or(false)))
            .cloned()
    };
    let Some(ep) = pick else {
        return json!({"kind": "needsChoice", "reason": "noPlayableEpisode", "episode": Value::Null});
    };
    if !wanted.is_empty() && !ep["playable"].as_bool().unwrap_or(false) {
        return json!({"kind": "needsChoice", "reason": "wantedNotPlayable", "episode": ep});
    }
    if ep["identity"]["trusted"].as_bool().unwrap_or(false) == false && wanted.is_empty() {
        return json!({"kind": "needsChoice", "reason": "untrustedToken", "episode": ep});
    }
    json!({"kind": "openable", "reason": "ready", "episode": ep})
}

/// 自动更新标记决策与 20 步撤销栈。
#[derive(Debug, Default, Clone)]
pub struct FollowMarkUndo {
    stack: Vec<(String, String, bool)>,
}

impl FollowMarkUndo {
    pub fn push(&mut self, work_id: &str, token: &str, previous: bool) {
        if self.stack.len() >= 20 {
            self.stack.remove(0);
        }
        self.stack.push((work_id.to_string(), token.to_string(), previous));
    }

    pub fn undo(&mut self) -> Option<(String, String, bool)> {
        self.stack.pop()
    }
}

/// 计算可信更新标记：只接受 confirmed 日期的更新，或严格递增的可信正片序号。
pub fn auto_mark_decision(input: &Value) -> Value {
    let trust = s(input, "scheduleTrust");
    let identity = parse_follow_episode_token(&s(input, "token"));
    let watched = input.get("watched").and_then(Value::as_bool).unwrap_or(false);
    let max_order = opt_i32(input, "maxWatchedOrder");
    let is_new = match (trust.as_str(), identity["order"].as_i64(), max_order) {
        ("confirmed", Some(order), Some(max)) => order > max as i64,
        ("confirmed", Some(_), None) => true,
        _ => false,
    };
    let reason = if is_new { "confirmedNewEpisode" } else { "unconfirmedSchedule" };
    json!({ "mark": is_new && !watched, "reason": reason })
}

/// 对齐上游 `normalizeFollowEpisodeId(workId, rawId)`：按可信剧集目录归一单集身份。
pub fn normalize_follow_episode_id(work_id: &str, raw_id: &str) -> String {
    let parsed = parse_follow_episode_token(raw_id);
    let token = parsed
        .get("token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if !token.is_empty() {
        token.to_string()
    } else {
        // 目录不认识的ID保留原值，交给点击复核的 trusted 判定拦截。
        let _ = work_id;
        raw_id.trim().to_string()
    }
}

/// 对齐上游 `parseTrustedFollowEnded`：仅凭明确完结/未完结标记判断，绝不用宽松 contains。
/// `未完结` / `更新至 16 集` / `全网更新至 17 集` 一律判为 false。
pub fn parse_trusted_follow_ended(remarks: &str) -> Option<bool> {
    let text = remarks.trim();
    if text.is_empty() {
        return None;
    }
    if ["未完结", "未完", "连载", "更新", "待续"]
        .iter()
        .any(|k| text.contains(k))
    {
        return Some(false);
    }
    if ["完结", "已完", "全集"].iter().any(|k| text.contains(k)) {
        return Some(true);
    }
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(rest) = compact.strip_prefix('全') {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() && rest[digits.len()..].starts_with('集') {
            return Some(true);
        }
    }
    None
}

/// 上游 `followEpisodeTokenFromStateKey(workId, stateKey)`：
/// 从观看状态键 `workId|token|v<version>` 反解可信剧集 token。
pub fn follow_episode_token_from_state_key(work_id: &str, state_key: &str) -> Option<String> {
    let prefix = format!("{work_id}|");
    let rest = state_key.strip_prefix(&prefix)?;
    let token = match rest.rfind("|v") {
        Some(pos) => &rest[..pos],
        None => rest,
    };
    let token = token.trim();
    if token.is_empty() { None } else { Some(token.to_string()) }
}

/// 上游 `decideFollowAutoMarkOnFinished`：播完后自动标记已看的守卫链。
///
/// 顺序：偏好开关 → 播放完成 → 可信单集 → 未标记 → 档案未切换 → 归一化身份非空。
pub fn decide_follow_auto_mark_on_finished(input: &Value) -> Value {
    let auto_enabled = input
        .get("autoMarkWatched")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !auto_enabled {
        return json!({ "mark": false, "reason": "autoMarkDisabled" });
    }
    if !input.get("playbackCompleted").and_then(Value::as_bool).unwrap_or(false) {
        return json!({ "mark": false, "reason": "notCompleted" });
    }
    if !input.get("trustedEpisode").and_then(Value::as_bool).unwrap_or(false) {
        return json!({ "mark": false, "reason": "untrustedEpisode" });
    }
    if input.get("alreadyWatched").and_then(Value::as_bool).unwrap_or(false) {
        return json!({ "mark": false, "reason": "alreadyWatched" });
    }
    let scope = input.get("scope").and_then(Value::as_str);
    let active_scope = input.get("activeScope").and_then(Value::as_str);
    if let (Some(a), Some(b)) = (scope, active_scope) {
        if a != b {
            return json!({ "mark": false, "reason": "scopeChanged" });
        }
    }
    let work_id = s(input, "workId");
    let episode_token = s(input, "episodeToken");
    let token = normalize_follow_episode_id(&work_id, &episode_token);
    if token.is_empty() {
        return json!({ "mark": false, "reason": "emptyEpisode" });
    }
    json!({ "mark": true, "reason": "autoMarkEnabled", "token": token })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_parsing() {
        assert_eq!(parse_follow_episode_token("S1E17")["order"], 17);
        assert_eq!(parse_follow_episode_token("S-E3")["season"], Value::Null);
        assert_eq!(parse_follow_episode_token("SP1:2")["isSpecial"], true);
        assert_eq!(parse_follow_episode_token("D20261218")["dateOrdinal"], "20261218");
        assert_eq!(parse_follow_episode_token("IDX3")["trusted"], false);
        assert_eq!(parse_follow_episode_token("IDX3")["untrustedIndex"], 3);
    }

    #[test]
    fn legacy_and_short_state_keys_merge() {
        let r = parse_follow_episode_ref("w1", "w1|S1E17|vunknown", "v2");
        assert_eq!(r["legacyFullKey"], true);
        assert_eq!(r["stateKey"], "w1|S1E17|vunknown");
        let r2 = parse_follow_episode_ref("w1", "S2E18", "v2");
        assert_eq!(r2["stateKey"], "w1|S2E18|vv2");
        assert_eq!(parse_follow_episode_ref("w1", "w2|S1E1|v1", "v1")["valid"], false);
    }

    #[test]
    fn catalog_merges_legacy_and_short_watch_states() {
        let r = build_follow_catalog(&json!({
            "workId": "w1",
            "episodes": [
                {"token": "S1E2", "name": "第2集", "scheduleTrust": "none"},
                {"token": "S1E1", "name": "第1集", "scheduleTrust": "confirmed", "airedAtMs": 1000},
                {"token": "S1E1", "name": "第1集(重名)", "scheduleTrust": "none"}
            ],
            "watchStates": {"w1|S1E1|vunknown": true, "S1E2": true}
        }));
        assert_eq!(r["total"], 2);
        assert_eq!(r["watchedCount"], 2);
        assert_eq!(r["episodes"][0]["token"], "S1E1");
        assert_eq!(r["episodes"][0]["airedAtMs"], 1000);
        assert_eq!(r["episodes"][1]["token"], "S1E2");
    }

    #[test]
    fn launch_plan_three_states() {
        let base = json!({
            "workId": "w1",
            "episodes": [{"token": "S1E1", "name": "第1集", "playable": false}]
        });
        assert_eq!(plan_follow_launch(&base)["kind"], "needsChoice");
        let mut ok = base.clone();
        ok["episodes"][0]["playable"] = json!(true);
        assert_eq!(plan_follow_launch(&ok)["kind"], "openable");
        assert_eq!(plan_follow_launch(&json!({"workId": "w1", "episodes": []}))["kind"], "unavailable");
    }

    #[test]
    fn auto_mark_requires_confirmed_new_episode() {
        assert_eq!(auto_mark_decision(&json!({
            "scheduleTrust": "confirmed", "token": "S1E18", "maxWatchedOrder": 17
        }))["mark"], true);
        assert_eq!(auto_mark_decision(&json!({
            "scheduleTrust": "estimated", "token": "S1E18", "maxWatchedOrder": 17
        }))["mark"], false);
    }

    #[test]
    fn trusted_ended_rejects_ambiguous_remarks() {
        assert_eq!(parse_trusted_follow_ended("未完结"), Some(false));
        assert_eq!(parse_trusted_follow_ended("更新至 16 集"), Some(false));
        assert_eq!(parse_trusted_follow_ended("全网更新至 17 集"), Some(false));
        assert_eq!(parse_trusted_follow_ended("已完结"), Some(true));
        assert_eq!(parse_trusted_follow_ended("全 24 集"), Some(true));
        assert_eq!(parse_trusted_follow_ended("热播中"), None);
    }

    #[test]
    fn normalize_follow_episode_id_keeps_known_token() {
        assert_eq!(normalize_follow_episode_id("src|vod", "S1E17"), "S1E17");
        assert_eq!(normalize_follow_episode_id("src|vod", "未知集"), "未知集");
    }

    #[test]
    fn undo_stack_caps_at_twenty() {
        let mut stack = FollowMarkUndo::default();
        for i in 0..25 {
            stack.push("w1", &format!("S1E{}", i), false);
        }
        let mut popped = 0;
        while stack.undo().is_some() {
            popped += 1;
        }
        assert_eq!(popped, 20);
    }

    #[test]
    fn state_key_token_and_auto_mark_guard_chain() {
        assert_eq!(
            follow_episode_token_from_state_key("src|vod", "src|vod|S1E17|vunknown"),
            Some("S1E17".into())
        );
        assert_eq!(follow_episode_token_from_state_key("src|vod", "other|S1E17"), None);
        let base = json!({
            "autoMarkWatched": true, "playbackCompleted": true, "trustedEpisode": true,
            "alreadyWatched": false, "workId": "src|vod", "episodeToken": "S1E17"
        });
        assert_eq!(decide_follow_auto_mark_on_finished(&base)["mark"], true);
        let mut changed = base;
        changed["scope"] = json!("kid");
        changed["activeScope"] = json!("adult");
        assert_eq!(decide_follow_auto_mark_on_finished(&changed)["reason"], "scopeChanged");
    }
}
