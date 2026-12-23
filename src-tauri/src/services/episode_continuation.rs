//! 同片同集续播与跨源关联决策（移植上游 `services/matching/episode_continuation.dart`）。
//!
//! 复用 `episode_matcher::match_episode` 的证据判定，把「同站换线 / 历史定位 /
//! 跨源自动切换」包装成播放器可直接消费的候选、建议起播位置与确认原因。
//! 自动入口只在强阳性且唯一时给出 `autoPlay`，版本/片长/季集冲突或歧义一律
//! 要求确认或从头播放，绝不按列表下标猜测集身份。

use serde_json::{json, Value};

use super::episode_matcher::{association_pair_key, match_episode};

#[derive(Debug, Clone)]
pub struct ContinuationCandidate {
    pub site_key: String,
    pub site_name: String,
    pub flag: String,
    pub work: Value,
    pub episodes: Vec<Value>,
    pub candidate_index: i64,
}

#[derive(Debug, Clone)]
pub struct ContinuationArgs {
    pub source_work: Value,
    pub source_episode: Value,
    pub position_ms: i64,
    pub member_key: String,
    pub incognito: bool,
    pub associations: Value,
    pub candidates: Vec<ContinuationCandidate>,
    pub same_site_default_index: i64,
}

const BLOCKING_CARRY_REASONS: &[&str] = &[
    "versionConflict",
    "durationMismatch",
    "durationShorterThanPosition",
    "negativePosition",
    "dateFormatConflict",
    "episodeRangeUnsupported",
    "episodePartUnsupported",
    "episodeMetaMissing",
    "legacyEpisodeUnknown",
    "seasonMappingMissing",
    "episodeNumberMismatch",
    "specialVsRegular",
    "dateMismatch",
    "seasonConflict",
    "yearConflict",
    "workIdConflict",
    "typeConflict",
    "titleMismatch",
    "humanRejected",
    "splitAssociation",
];

const REASON_LABELS: &[(&str, &str)] = &[
    ("yearConflict", "年份冲突"),
    ("workIdConflict", "作品 ID 冲突"),
    ("typeConflict", "类型冲突（电影/剧集）"),
    ("titleMismatch", "片名不一致"),
    ("seasonConflict", "季号冲突"),
    ("seasonUnknown", "季号未知，无法确认同一季"),
    ("seasonMappingMissing", "缺少季集映射"),
    ("specialVsRegular", "特典与正片不同"),
    ("episodeRangeUnsupported", "合集/区间无法无损映射"),
    ("episodePartUnsupported", "上下篇无法确认"),
    ("episodeMetaMissing", "缺少可靠集号"),
    ("legacyEpisodeUnknown", "旧记录缺少可靠集身份"),
    ("dateMismatch", "日期不同"),
    ("dateFormatConflict", "同日期格式差异"),
    ("versionConflict", "版本/剪辑不同"),
    ("durationMismatch", "片长明显不同"),
    ("durationShorterThanPosition", "目标时长短于当前进度"),
    ("ambiguousCandidates", "存在多个无法区分的候选"),
    ("workIdentityAmbiguous", "无法区分作品"),
    ("weakTitleOnly", "仅有弱标题证据"),
    ("weakYearMissing", "缺年份证据"),
    ("humanRejected", "已被人工拒绝关联"),
    ("splitAssociation", "已拆分关联"),
    ("subscriptionContextUnknown", "订阅上下文未知"),
    ("negativePosition", "播放位置为负"),
];

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn i64_of(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn bool_of(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn opt_i64(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(Value::as_i64)
}

fn reason_summary(reasons: &[String]) -> String {
    if reasons.is_empty() {
        return "缺少同集证据".into();
    }
    let mut picks: Vec<String> = Vec::new();
    for r in reasons.iter().take(3) {
        let label = REASON_LABELS
            .iter()
            .find(|(code, _)| *code == r.as_str())
            .map(|(_, label)| *label)
            .unwrap_or("证据不足");
        if !picks.iter().any(|p| p == label) {
            picks.push(label.into());
        }
    }
    if picks.is_empty() {
        "证据不足".into()
    } else {
        picks.join("、")
    }
}

/// 供关联决策持久化使用：计算与 matcher 一致的跨源作品对键。
pub fn cross_source_association_pair_key(source_detail: &Value, candidate_detail: &Value) -> String {
    association_pair_key(source_detail, candidate_detail)
}

/// 从前端 JSON 参数构造续播决策输入。
pub fn args_from_json(v: &Value) -> ContinuationArgs {
    let candidates = v
        .get("candidates")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(i, c)| ContinuationCandidate {
                    site_key: s(c, "siteKey"),
                    site_name: {
                        let n = s(c, "siteName");
                        if n.is_empty() { s(c, "siteKey") } else { n }
                    },
                    flag: s(c, "flag"),
                    work: c.get("work").cloned().unwrap_or_else(|| json!({})),
                    episodes: c
                        .get("episodes")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default(),
                    candidate_index: opt_i64(c, "candidateIndex").unwrap_or(i as i64),
                })
                .collect()
        })
        .unwrap_or_default();
    ContinuationArgs {
        source_work: v.get("sourceWork").cloned().unwrap_or_else(|| json!({})),
        source_episode: v.get("sourceEpisode").cloned().unwrap_or_else(|| json!({})),
        position_ms: i64_of(v, "positionMs"),
        member_key: s(v, "memberKey"),
        incognito: bool_of(v, "incognito"),
        associations: v.get("associations").cloned().unwrap_or_else(|| json!({})),
        candidates,
        same_site_default_index: opt_i64(v, "sameSiteDefaultIndex").unwrap_or(-1),
    }
}

/// 把 `match_episode` 的结果转换为播放器可直接消费的续播决策。
pub fn resolve_continuation(args: &ContinuationArgs) -> Value {
    let position_ms = args.position_ms.max(0);
    let member_key = if args.member_key.trim().is_empty() {
        "default".to_string()
    } else {
        args.member_key.clone()
    };

    let mut query_candidates = Vec::new();
    for cand in &args.candidates {
        query_candidates.push(json!({
            "work": cand.work.clone(),
            "episodes": cand.episodes.clone(),
            "workKey": association_pair_key(&args.source_work, &cand.work),
        }));
    }
    let query = json!({
        "sourceWork": args.source_work.clone(),
        "sourceEpisode": args.source_episode.clone(),
        "positionMs": position_ms,
        "memberKey": member_key,
        "incognito": args.incognito,
        "associations": args.associations.clone(),
        "sourceKey": association_pair_key(&args.source_work, &args.source_work),
        "candidates": query_candidates,
    });
    let raw = match_episode(&query);
    let auto = raw["decision"].as_str() == Some("autoSelect");
    let reasons: Vec<String> = raw["reasons"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let blocking_carry = reasons.iter().any(|r| BLOCKING_CARRY_REASONS.contains(&r.as_str()));
    let timeline_compatible = raw["matches"]
        .as_array()
        .and_then(|a| a.first())
        .and_then(|m| m.get("timelineCompatible"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let requires_runtime_timeline_check = !timeline_compatible;

    let mut options: Vec<Value> = Vec::new();
    let mut chosen: Option<Value> = None;
    let matches = raw["matches"].as_array().cloned().unwrap_or_default();
    for m in &matches {
        let work_index = i64_of(m, "workIndex");
        let episode_index = i64_of(m, "episodeIndex");
        if work_index < 0 || episode_index < 0 {
            continue;
        }
        let wi = work_index as usize;
        let ei = episode_index as usize;
        let Some(cand) = args.candidates.get(wi) else { continue };
        let Some(ep) = cand.episodes.get(ei) else { continue };
        let partial = bool_of(m, "partialClue");
        let manual_carry_allowed = !auto && !partial && !blocking_carry && position_ms >= 0;
        let is_chosen = auto && options.is_empty() && (bool_of(m, "canCarryProgress") || !blocking_carry);
        let suggested_start = if auto {
            if partial || blocking_carry {
                Value::Null
            } else {
                opt_i64(&raw, "suggestedStartMs").map(Value::from).unwrap_or(Value::Null)
            }
        } else if manual_carry_allowed {
            Value::from(position_ms)
        } else {
            Value::Null
        };
        let opt = json!({
            "candidateIndex": cand.candidate_index,
            "siteKey": cand.site_key.clone(),
            "siteName": cand.site_name.clone(),
            "flag": cand.flag.clone(),
            "episodeIndex": ei,
            "episodeName": s(ep, "name"),
            "workName": s(&cand.work, "name"),
            "year": s(&cand.work, "year"),
            "type": s(&cand.work, "type"),
            "suggestedStartMs": suggested_start,
            "requiresConfirmation": !auto,
            "requiresRuntimeTimelineCheck": (is_chosen && requires_runtime_timeline_check)
                || (manual_carry_allowed && !timeline_compatible),
            "fromStartOnly": !auto && !manual_carry_allowed,
            "reasonCodes": reasons.clone(),
        });
        if is_chosen {
            chosen = Some(opt.clone());
        }
        options.push(opt);
    }

    // 非自动且无候选时，保留同站默认下标供用户确认，不自动起播。
    if !auto && options.is_empty() && args.same_site_default_index >= 0 {
        if let Some(cand) = args.candidates.first() {
            let idx = args.same_site_default_index as usize;
            if let Some(ep) = cand.episodes.get(idx) {
                options.push(json!({
                    "candidateIndex": cand.candidate_index,
                    "siteKey": cand.site_key.clone(),
                    "siteName": cand.site_name.clone(),
                    "flag": cand.flag.clone(),
                    "episodeIndex": idx,
                    "episodeName": s(ep, "name"),
                    "workName": s(&cand.work, "name"),
                    "year": s(&cand.work, "year"),
                    "type": s(&cand.work, "type"),
                    "suggestedStartMs": Value::Null,
                    "requiresConfirmation": true,
                    "requiresRuntimeTimelineCheck": false,
                    "fromStartOnly": true,
                    "reasonCodes": reasons.clone(),
                }));
            }
        }
    }

    if auto && !options.is_empty() {
        let pick = chosen.clone().unwrap_or_else(|| options[0].clone());
        let message = if bool_of(&pick, "requiresRuntimeTimelineCheck") {
            "已定位同一集；将在目标播放器初始化后校验时长/版本再带入进度"
        } else {
            "已定位同一集，可自动续播"
        };
        return json!({
            "status": "autoPlay",
            "message": message,
            "options": options,
            "chosen": pick,
            "raw": raw,
        });
    }
    if !options.is_empty() {
        return json!({
            "status": "needsConfirmation",
            "message": format!("无法自动续播：{}。请选择确认线路或从头播放。", reason_summary(&reasons)),
            "options": options,
            "chosen": Value::Null,
            "raw": raw,
        });
    }
    json!({
        "status": "noCandidate",
        "message": format!("没有可续播的候选：{}", reason_summary(&reasons)),
        "options": Vec::<Value>::new(),
        "chosen": Value::Null,
        "raw": raw,
    })
}

/// 历史续播/选集面板定位辅助：仅在同站唯一且可信时返回目标下标，
/// 否则返回 None（调用方保留原下标或提示确认，不按旧签名猜测）。
pub fn locate_same_site_episode_index(args: &ContinuationArgs) -> Option<i64> {
    let mut probe = args.clone();
    probe.position_ms = 0;
    probe.same_site_default_index = -1;
    let result = resolve_continuation(&probe);
    if result["status"].as_str() == Some("autoPlay") {
        result["chosen"]["episodeIndex"].as_i64()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work(name: &str, year: &str) -> Value {
        let mut v = json!({
            "name": name, "year": year, "type": "剧集",
            "versionId": "standard", "siteKey": "siteA", "vodId": "vod-1",
        });
        v["externalIds"] = json!({"tmdb": "12345"});
        v
    }

    fn candidate(flag: &str, names: &[&str]) -> ContinuationCandidate {
        ContinuationCandidate {
            site_key: "siteA".into(),
            site_name: "站点A".into(),
            flag: flag.into(),
            work: work("庆余年 第二季", "2024"),
            episodes: names.iter().map(|n| json!({"name": n, "durationMs": 4500000})).collect(),
            candidate_index: 0,
        }
    }

    fn args() -> ContinuationArgs {
        ContinuationArgs {
            source_work: work("庆余年 第二季", "2024"),
            source_episode: json!({"name": "S2E03", "durationMs": 4500000, "versionId": "standard"}),
            position_ms: 1200000,
            member_key: "m1".into(),
            incognito: false,
            associations: json!({}),
            candidates: vec![candidate("线路1", &["第1集", "第3集", "第4集"])],
            same_site_default_index: -1,
        }
    }

    #[test]
    fn same_site_auto_play_locates_episode() {
        let r = resolve_continuation(&args());
        assert_eq!(r["status"], "autoPlay");
        assert_eq!(r["chosen"]["episodeIndex"], 1);
        assert_eq!(r["chosen"]["episodeName"], "第3集");
        assert_eq!(r["chosen"]["suggestedStartMs"], 1200000);
        assert_eq!(locate_same_site_episode_index(&args()), Some(1));
    }

    #[test]
    fn duration_conflict_requires_confirmation() {
        let mut a = args();
        a.candidates[0].episodes[1]["durationMs"] = json!(3200000);
        let r = resolve_continuation(&a);
        assert_ne!(r["status"], "autoPlay");
        assert_eq!(locate_same_site_episode_index(&a), None);
    }

    #[test]
    fn year_conflict_has_no_candidate() {
        let mut a = args();
        a.candidates[0].work = work("庆余年 第二季", "2023");
        let r = resolve_continuation(&a);
        assert_eq!(r["status"], "noCandidate");
        assert!(r["message"].as_str().unwrap().contains("年份冲突"));
    }

    #[test]
    fn human_rejection_blocks_auto_play() {
        let mut a = args();
        let pair = cross_source_association_pair_key(&a.source_work, &a.candidates[0].work);
        a.associations = json!({"m1": {pair: "rejected"}});
        let r = resolve_continuation(&a);
        assert_ne!(r["status"], "autoPlay");
        assert!(r["raw"]["reasons"].as_array().unwrap().iter().any(|x| x == "humanRejected"));
    }

    #[test]
    fn same_site_default_only_with_confirmation() {
        let mut a = args();
        a.candidates[0].work = work("完全不同的作品", "2019");
        a.same_site_default_index = 0;
        let r = resolve_continuation(&a);
        assert_eq!(r["status"], "needsConfirmation");
        assert_eq!(r["options"][0]["episodeIndex"], 0);
        assert_eq!(r["options"][0]["requiresConfirmation"], true);
        assert_eq!(r["options"][0]["fromStartOnly"], true);
    }

    #[test]
    fn cross_source_candidate_preserves_index() {
        let mut a = args();
        a.candidates[0].candidate_index = 7;
        a.candidates[0].flag = "线路乙".into();
        let r = resolve_continuation(&a);
        assert_eq!(r["status"], "autoPlay");
        assert_eq!(r["chosen"]["candidateIndex"], 7);
        assert_eq!(r["chosen"]["flag"], "线路乙");
    }
}
