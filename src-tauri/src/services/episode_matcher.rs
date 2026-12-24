//! 同片同集识别与续播建议（对齐上游 `services/matching/episode_matcher.dart`）。
//!
//! 设计边界（与上游一致）：
//! - 站内 vodId 只用于同站定位，绝不当作跨站全局 ID；
//! - 年份、类型、明确季号、正片/特典、不同日期冲突一律不自动选择；
//! - 弱证据、同分歧义、未知版本只交给用户确认；
//! - 区间合集、上下篇、累计集号无可靠映射时不自动带入进度；
//! - 「可信同集」与「允许带入进度」分开判定，禁止按长度比例默认换算；
//! - 人工拒绝 / 拆分 / 成员隔离优先；无痕不产生关联建议写入。

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

/// 决策枚举（与上游 MatchDecision 对齐）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchDecision {
    AutoSelect,
    NeedsConfirmation,
    NoCandidate,
}

impl MatchDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AutoSelect => "autoSelect",
            Self::NeedsConfirmation => "needsConfirmation",
            Self::NoCandidate => "noCandidate",
        }
    }
}

/// 成员关联账本（只读查询；匹配器自身绝不写盘）。
#[derive(Debug, Default, Clone)]
pub struct AssociationBook {
    states: BTreeMap<(String, String), String>,
}

impl AssociationBook {
    pub fn record(&mut self, member_key: &str, pair_key: &str, state: &str) {
        let k = (member_key.to_string(), pair_key.to_string());
        // 人工拒绝已写入账本后，自动建议不得把拒绝翻成别的状态。
        if self.states.get(&k).map(String::as_str) == Some("rejected") && state != "rejected" {
            return;
        }
        self.states.insert(k, state.to_string());
    }

    pub fn state_of(&self, member_key: &str, pair_key: &str) -> Option<&str> {
        self.states
            .get(&(member_key.to_string(), pair_key.to_string()))
            .map(String::as_str)
    }

    pub fn clear_member(&mut self, member_key: &str) {
        self.states.retain(|(m, _), _| m != member_key);
    }
}

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn opt_s(v: &Value, key: &str) -> Option<String> {
    let t = s(v, key);
    if t.is_empty() {
        None
    } else {
        Some(t)
    }
}

fn i64_field(v: &Value, key: &str) -> Option<i64> {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
}

fn bool_field(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 归一化标题：去空白与常见标点，仅用于比较，不做跨站 ID 假设。
pub fn normalize_title(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_alphanumeric() || ch.is_ascii_digit() || ('\u{4e00}'..='\u{9fff}').contains(&ch) {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        }
    }
    out
}

/// 结构化外部 ID（命名空间 + 值），例如 `tmdb:123`。
pub fn external_ids(v: &Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(map) = v.get("externalIds").and_then(Value::as_object) {
        for (k, val) in map {
            if let Some(x) = val.as_str() {
                let ns = k.trim().to_lowercase();
                let value = x.trim();
                if !ns.is_empty() && !value.is_empty() {
                    out.insert(ns, value.to_string());
                }
            }
        }
    }
    out
}

/// 关联对键：使用归一化标题 + 年份 + 订阅档案上下文，避免站内同号冲突。
pub fn association_pair_key(source: &Value, candidate: &Value) -> String {
    let a = normalize_title(&s(source, "name"));
    let b = normalize_title(&s(candidate, "name"));
    let ya = s(source, "year");
    let yb = s(candidate, "year");
    let pa = s(source, "profileId");
    let pb = s(candidate, "profileId");
    let ka = format!("{}|{}|{}", a, ya, pa);
    let kb = format!("{}|{}|{}", b, yb, pb);
    if ka <= kb {
        format!("{}|{}", ka, kb)
    } else {
        format!("{}|{}", kb, ka)
    }
}

/// 作品来源键：外部 ID 优先，其次归一化名+年份+类型。
pub fn work_source_key(work: &Value) -> String {
    let ids = external_ids(work);
    if let Some((ns, val)) = ids.iter().next() {
        return format!("{}:{}", ns, val);
    }
    format!(
        "t:{}:{}:{}",
        normalize_title(&s(work, "name")),
        s(work, "year"),
        s(work, "type")
    )
}

/// 从标题提取明确季号（S2 / 第二季）；无明确季号返回 None（不是 S1）。
fn season_of_title(raw: &str) -> Option<i32> {
    let lower = raw.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    for i in 0..chars.len() {
        let is_s = chars[i] == 's' && (i == 0 || !chars[i - 1].is_ascii_alphanumeric());
        let is_ji = chars[i] == '第';
        if !is_s && !is_ji {
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < chars.len() && chars[end].is_ascii_digit() {
            end += 1;
        }
        if end <= start || end - start > 2 {
            continue;
        }
        if is_ji && (end >= chars.len() || chars[end] != '季') {
            continue;
        }
        let digits: String = chars[start..end].iter().collect();
        if let Ok(n) = digits.parse::<i32>() {
            if (1..=99).contains(&n) {
                return Some(n);
            }
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedEpisode {
    season: Option<i32>,
    episode: Option<i32>,
    date_ordinal: Option<String>,
    is_special: bool,
    is_range: bool,
    is_part: bool,
    format_token: String,
    version: String,
}

impl ParsedEpisode {
    fn is_movie_like(&self) -> bool {
        !self.is_special && self.date_ordinal.is_none() && self.episode.is_none()
    }
}

/// 解析单集名：S1E12 / 第12集 / 12 / SP1 / D20261218 / 上篇 / 1-3 集。
pub fn parse_episode(raw: &str, format_token: &str, version_id: Option<&str>) -> ParsedEpisode {
    let t = raw.trim();
    let lower = t.to_lowercase();
    let is_part = "上篇|下篇|上集|下集|part\\s*[12]|①|②"
        .split('|')
        .any(|p| regex_contains(&lower, p));
    // S2E03-E04 / 第3-4集 / 3~4 都属于区间合集，不自动带入进度。
    let dash_e_range = lower
        .split("-e")
        .nth(1)
        .map(|x| x.chars().take_while(|c| c.is_ascii_digit()).count() > 0)
        .unwrap_or(false);
    let is_range = dash_e_range
        || regex_contains(&lower, r"\d+\s*[-~～]\s*\d+")
        || regex_contains(&lower, r"\d+\s*-\s*\d+\s*集");
    let version = version_id
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .unwrap_or("unknown")
        .to_string();

    // S01E12 / S-E3
    if let Some(idx) = lower.find("e") {
        let before = &lower[..idx];
        let s_pos = before.rfind('s');
        if let Some(sp) = s_pos {
            let s_part = before[sp + 1..].trim();
            let after = lower[idx + 1..].trim_start();
            let ep_digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !ep_digits.is_empty() && (s_part.is_empty() || s_part.chars().all(|c| c.is_ascii_digit())) {
                let season = if s_part.is_empty() {
                    None
                } else {
                    s_part.parse::<i32>().ok()
                };
                if let Ok(ep) = ep_digits.parse::<i32>() {
                    return ParsedEpisode {
                        season,
                        episode: Some(ep),
                        date_ordinal: None,
                        is_special: false,
                        is_range,
                        is_part,
                        format_token: format_token.to_string(),
                        version,
                    };
                }
            }
        }
    }
    // SP1 / SP1:2
    if let Some(rest) = lower.strip_prefix("sp") {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            let season = rest
                .find(':')
                .and_then(|p| rest[p + 1..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<i32>().ok());
            return ParsedEpisode {
                season,
                episode: digits.parse::<i32>().ok(),
                date_ordinal: None,
                is_special: true,
                is_range,
                is_part,
                format_token: format_token.to_string(),
                version,
            };
        }
    }
    // D20261218
    if let Some(rest) = lower.strip_prefix('d') {
        if rest.len() == 8 && rest.chars().all(|c| c.is_ascii_digit()) {
            return ParsedEpisode {
                season: None,
                episode: None,
                date_ordinal: Some(rest.to_string()),
                is_special: false,
                is_range,
                is_part,
                format_token: format_token.to_string(),
                version,
            };
        }
    }
    // 第 N 集 / 第N话
    let digits_after = |markers: &[&str]| -> Option<i32> {
        for m in markers {
            if let Some(p) = lower.find(m) {
                let tail = lower[p + m.len()..].trim_start();
                let d: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
                if !d.is_empty() {
                    return d.parse::<i32>().ok();
                }
            }
        }
        None
    };
    if let Some(ep) = digits_after(&["第", "ep", "集"]) {
        return ParsedEpisode {
            season: season_of_title(t),
            episode: Some(ep),
            date_ordinal: None,
            is_special: false,
            is_range,
            is_part,
            format_token: format_token.to_string(),
            version,
        };
    }
    // 纯数字集名
    if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) {
        return ParsedEpisode {
            season: season_of_title(t),
            episode: t.parse::<i32>().ok(),
            date_ordinal: None,
            is_special: false,
            is_range,
            is_part,
            format_token: format_token.to_string(),
            version,
        };
    }
    ParsedEpisode {
        season: season_of_title(t),
        episode: None,
        date_ordinal: None,
        is_special: false,
        is_range,
        is_part,
        format_token: format_token.to_string(),
        version,
    }
}

/// 极简子串匹配，避免引入 regex crate 到纯逻辑服务。
fn regex_contains(haystack: &str, pattern: &str) -> bool {
    match pattern {
        r"\d+\s*[-~～]\s*\d+" | r"\d+\s*-\s*\d+\s*集" => {
            let bytes = haystack.as_bytes();
            for i in 0..bytes.len() {
                if !bytes[i].is_ascii_digit() {
                    continue;
                }
                let mut j = i;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                let mut k = j;
                while k < bytes.len() && (bytes[k] == b' ' || bytes[k] == b'-' || bytes[k] == b'~'
                    || haystack[k..].starts_with('～'))
                {
                    k += 1;
                }
                if k < bytes.len() && bytes[k].is_ascii_digit() {
                    let is_ji = pattern.ends_with("集")
                        && haystack[k..].trim_start_matches(|c: char| c.is_ascii_digit()).starts_with('集');
                    if !pattern.ends_with("集") || is_ji {
                        return true;
                    }
                }
            }
            false
        }
        "上篇|下篇|上集|下集|part\\s*[12]|①|②" => {
            ["上篇", "下篇", "上集", "下集", "part1", "part2", "part 1", "part 2", "①", "②"]
                .iter()
                .any(|k| haystack.contains(k))
        }
        _ => haystack.contains(pattern),
    }
}

#[derive(Debug, Clone)]
struct WorkEval {
    trusted: bool,
    weak: bool,
    rejected: bool,
    reasons: Vec<&'static str>,
}

fn evaluate_work(source: &Value, candidate: &Value) -> WorkEval {
    let mut reasons = Vec::new();
    let sn = normalize_title(&s(source, "name"));
    let cn = normalize_title(&s(candidate, "name"));
    let mut rejected = false;
    let mut trusted = false;
    let mut weak = false;

    if sn != cn {
        rejected = true;
        reasons.push("titleMismatch");
    }
    let sy = s(source, "year");
    let cy = s(candidate, "year");
    if !sy.is_empty() && !cy.is_empty() && sy != cy {
        rejected = true;
        reasons.push("yearConflict");
    }
    let st = s(source, "type");
    let ct = s(candidate, "type");
    if !st.is_empty() && !ct.is_empty() && st != ct {
        rejected = true;
        reasons.push("typeConflict");
    }
    let ss = season_of_title(&s(source, "name"));
    let cs = season_of_title(&s(candidate, "name"));
    if ss.is_some() && cs.is_some() && ss != cs {
        rejected = true;
        reasons.push("seasonConflict");
    }
    if rejected {
        return WorkEval { trusted: false, weak: false, rejected: true, reasons };
    }

    let a = external_ids(source);
    let b = external_ids(candidate);
    let ext_match = a.iter().any(|(ns, val)| b.get(ns).map(String::as_str) == Some(val.as_str()));
    if ext_match {
        trusted = true;
        reasons.push("trustedExternalId");
    } else if bool_field(source, "sameWork") || bool_field(candidate, "sameWork") {
        trusted = true;
        reasons.push("trustedSameWork");
    } else if sn == cn && !sy.is_empty() && sy == cy {
        trusted = true;
        reasons.push("trustedNameAndYear");
    } else if sn == cn {
        weak = true;
        if sy.is_empty() || cy.is_empty() {
            reasons.push("weakYearMissing");
        } else {
            reasons.push("weakTitleOnly");
        }
    } else {
        rejected = true;
        reasons.push("workIdentityAmbiguous");
    }
    if ss.is_none() || cs.is_none() {
        reasons.push("seasonUnknown");
    }
    WorkEval { trusted, weak, rejected, reasons }
}

#[derive(Debug, Clone)]
struct EpisodeEval {
    matched: bool,
    partial_clue: bool,
    reasons: Vec<&'static str>,
}

fn evaluate_episode(
    src: &ParsedEpisode,
    cand: &ParsedEpisode,
    src_work_season: Option<i32>,
    cand_work_season: Option<i32>,
) -> EpisodeEval {
    let mut reasons = Vec::new();
    if src.is_range || cand.is_range {
        reasons.push("episodeRangeUnsupported");
        return EpisodeEval { matched: false, partial_clue: false, reasons };
    }
    if src.is_part || cand.is_part {
        reasons.push("episodePartUnsupported");
        return EpisodeEval { matched: false, partial_clue: false, reasons };
    }
    if src.is_special != cand.is_special {
        reasons.push("specialVsRegular");
        return EpisodeEval { matched: false, partial_clue: false, reasons };
    }
    if src.date_ordinal != cand.date_ordinal {
        reasons.push("dateMismatch");
        return EpisodeEval { matched: false, partial_clue: false, reasons };
    }
    let src_season = src.season.or(src_work_season);
    let cand_season = cand.season.or(cand_work_season);
    if src_season.is_some() && cand_season.is_some() && src_season != cand_season {
        reasons.push("seasonConflict");
        return EpisodeEval { matched: false, partial_clue: false, reasons };
    }
    if !src.format_token.is_empty() && !cand.format_token.is_empty()
        && src.format_token != cand.format_token
    {
        reasons.push("versionConflict");
        return EpisodeEval { matched: false, partial_clue: false, reasons };
    }
    // 双方均电影态（无集号）：唯一作品匹配即可视为同一部电影。
    if src.is_movie_like() && cand.is_movie_like() {
        reasons.push("uniqueEpisode");
        return EpisodeEval { matched: true, partial_clue: false, reasons };
    }
    match (src.episode, cand.episode) {
        (Some(a), Some(b)) if a == b => {
            reasons.push("uniqueEpisode");
            EpisodeEval { matched: true, partial_clue: false, reasons }
        }
        (Some(_), Some(_)) => {
            reasons.push("episodeNumberMismatch");
            EpisodeEval { matched: false, partial_clue: false, reasons }
        }
        (None, Some(_)) | (Some(_), None) => {
            reasons.push("episodeMetaMissing");
            EpisodeEval { matched: false, partial_clue: true, reasons }
        }
        (None, None) => {
            reasons.push("episodeMetaMissing");
            EpisodeEval { matched: false, partial_clue: false, reasons }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct TimelineEval {
    version_conflict: bool,
    version_evidence_known: bool,
    duration_mismatch: bool,
    duration_evidence_known: bool,
    position_fits: bool,
    timeline_compatible: bool,
}

fn evaluate_timeline(
    source_work: &Value,
    source: &Value,
    src_ep: &ParsedEpisode,
    cand_work: &Value,
    cand_ep_ref: &Value,
    position_ms: i64,
) -> TimelineEval {
    let sv = opt_s(source_work, "versionId")
        .or_else(|| opt_s(source, "versionId"))
        .unwrap_or_else(|| src_ep.version.clone());
    let cv = opt_s(cand_work, "versionId")
        .unwrap_or_else(|| s(cand_ep_ref, "versionId"));
    let cv = if cv.is_empty() { "unknown".to_string() } else { cv };
    let known_a = sv != "unknown";
    let known_b = cv != "unknown";
    let version_conflict = if known_a && known_b {
        sv != cv
    } else if sv != cv {
        let known = if known_a { sv.as_str() } else if known_b { cv.as_str() } else { "unknown" };
        known != "unknown" && known != "standard"
    } else {
        false
    };
    let version_evidence_known = known_a && known_b && sv == cv;
    let sd = i64_field(source, "durationMs").filter(|x| *x > 0);
    let cd = i64_field(cand_ep_ref, "durationMs").filter(|x| *x > 0);
    let mut duration_evidence_known = false;
    let mut duration_mismatch = false;
    if let (Some(a), Some(b)) = (sd, cd) {
        duration_evidence_known = true;
        let threshold = ((a as f64) * 0.1).max(120_000.0);
        if ((a - b) as f64).abs() > threshold {
            duration_mismatch = true;
        }
    }
    let position_fits = cd.map(|d| position_ms < d).unwrap_or(true);
    TimelineEval {
        version_conflict,
        version_evidence_known,
        duration_mismatch,
        duration_evidence_known,
        position_fits,
        timeline_compatible: version_evidence_known
            && duration_evidence_known
            && !version_conflict
            && !duration_mismatch,
    }
}

fn push_unique(list: &mut Vec<&'static str>, reason: &'static str) {
    if !list.contains(&reason) {
        list.push(reason);
    }
}

/// 执行同片同集匹配，返回决策、原因、每个候选作品报告与进度建议。
///
/// 输入 JSON：
/// `{ sourceWork, sourceEpisode, positionMs, memberKey, incognito,
///    associations: {memberKey: {pairKey: state}},
///    candidates: [{ work, workKey, episodes: [EpisodeRef] }] }`
pub fn match_episode(query: &Value) -> Value {
    let source_work = query.get("sourceWork").cloned().unwrap_or_else(|| json!({}));
    let source_ep_ref = query.get("sourceEpisode").cloned().unwrap_or_else(|| json!({}));
    let position_ms = i64_field(query, "positionMs").unwrap_or(0).max(0);
    let member_key = s(query, "memberKey");
    let member_key = if member_key.is_empty() { "default" } else { &member_key };
    let incognito = bool_field(query, "incognito");
    let candidates = query
        .get("candidates")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let src_ep = parse_episode(
        &s(&source_ep_ref, "name"),
        &s(&source_ep_ref, "formatToken"),
        opt_s(&source_ep_ref, "versionId").as_deref(),
    );
    let src_work_season = season_of_title(&s(&source_work, "name"));
    let mut book = AssociationBook::default();
    if let Some(map) = query.get("associations").and_then(Value::as_object) {
        for (m, pairs) in map {
            if let Some(pm) = pairs.as_object() {
                for (pk, st) in pm {
                    if let Some(state) = st.as_str() {
                        book.record(m, pk, state);
                    }
                }
            }
        }
    }

    let mut reports = Vec::new();
    let mut matches = Vec::new();
    let mut reasons = Vec::new();
    let mut any_trusted_work = false;
    let mut any_weak_work = false;
    let mut human_rejected_any = false;
    let mut split_any = false;
    let mut first_partial: Option<(usize, usize)> = None;
    let mut partial_reasons: Vec<&'static str> = Vec::new();
    let mut mismatch_reasons: Vec<&'static str> = Vec::new();

    for (wi, candidate) in candidates.iter().enumerate() {
        let cand_work = candidate.get("work").cloned().unwrap_or_else(|| json!({}));
        let work_eval = evaluate_work(&source_work, &cand_work);
        let pair_key = association_pair_key(&source_work, &cand_work);
        let assoc = book.state_of(member_key, &pair_key).unwrap_or("");
        let human_rejected = assoc == "rejected";
        let split_association = assoc == "split";
        let mut cand_reasons = work_eval.reasons.clone();
        if human_rejected {
            human_rejected_any = true;
            push_unique(&mut cand_reasons, "humanRejected");
            push_unique(&mut reasons, "humanRejected");
        }
        if split_association {
            split_any = true;
            push_unique(&mut cand_reasons, "splitAssociation");
            push_unique(&mut reasons, "splitAssociation");
        }
        let work_key = work_source_key(&cand_work);
        if work_eval.rejected || human_rejected || split_association {
            if work_eval.rejected {
                for r in &work_eval.reasons {
                    push_unique(&mut reasons, r);
                }
            }
            reports.push(json!({
                "workIndex": wi, "workTrusted": false, "weak": work_eval.weak,
                "rejected": work_eval.rejected, "humanRejected": human_rejected,
                "splitAssociation": split_association, "matchedEpisodeIndices": Vec::<Value>::new(),
                "partialClue": false, "reasons": cand_reasons, "workKey": work_key,
            }));
            continue;
        }
        if work_eval.trusted {
            any_trusted_work = true;
        }
        if work_eval.weak {
            any_weak_work = true;
        }
        let cand_work_season = season_of_title(&s(&cand_work, "name"));
        let cand_eps = candidate
            .get("episodes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut matched_episodes = Vec::new();
        let mut candidate_partial = false;
        let mut candidate_reasons: Vec<&'static str> = cand_reasons.clone();
        for (ei, cand_ep_ref) in cand_eps.iter().enumerate() {
            let cand_ep = parse_episode(
                &s(cand_ep_ref, "name"),
                &s(cand_ep_ref, "formatToken"),
                opt_s(cand_ep_ref, "versionId").as_deref(),
            );
            let ev = evaluate_episode(&src_ep, &cand_ep, src_work_season, cand_work_season);
            if ev.matched {
                matched_episodes.push(ei);
                let tl = evaluate_timeline(&source_work, &source_ep_ref, &src_ep, &cand_work, cand_ep_ref, position_ms);
                matches.push(json!({
                    "workIndex": wi, "episodeIndex": ei, "partialClue": false,
                    "workTrusted": work_eval.trusted, "weak": work_eval.weak,
                    "timelineCompatible": tl.timeline_compatible,
                    "versionConflict": tl.version_conflict,
                    "durationMismatch": tl.duration_mismatch,
                    "positionFits": tl.position_fits,
                }));
            } else if ev.partial_clue {
                candidate_partial = true;
                if first_partial.is_none() {
                    first_partial = Some((wi, ei));
                }
                for r in ev.reasons {
                    push_unique(&mut candidate_reasons, r);
                    push_unique(&mut partial_reasons, r);
                }
            } else {
                for r in ev.reasons {
                    push_unique(&mut candidate_reasons, r);
                    push_unique(&mut mismatch_reasons, r);
                }
            }
        }
        if matched_episodes.is_empty() {
            push_unique(&mut candidate_reasons, if candidate_partial { "versionUnknown" } else { "episodeNumberMismatch" });
        }
        reports.push(json!({
            "workIndex": wi, "workTrusted": work_eval.trusted, "weak": work_eval.weak,
            "rejected": false, "humanRejected": false, "splitAssociation": false,
            "matchedEpisodeIndices": matched_episodes,
            "partialClue": candidate_partial, "reasons": candidate_reasons,
            "workKey": work_key, "lineRefs": cand_eps.iter().map(|e| s(e, "name")).collect::<Vec<_>>(),
        }));
    }

    let unique_eps: BTreeSet<usize> = matches
        .iter()
        .filter(|m| {
            m.get("workTrusted").and_then(Value::as_bool) == Some(true)
                && m.get("timelineCompatible").and_then(Value::as_bool) == Some(true)
                && m.get("positionFits").and_then(Value::as_bool) == Some(true)
        })
        .map(|m| m.get("episodeIndex").and_then(Value::as_u64).unwrap_or(0) as usize)
        .collect();
    // 与上游一致：autoSelect 只要求作品可信 + 无版本/时长冲突 + 位置合法；
    // 是否允许带入进度另由 timelineCompatible（版本与时长证据已知且一致）决定。
    let trusted_unique = matches.len() == 1
        && any_trusted_work
        && !any_weak_work
        && !human_rejected_any
        && !split_any
        && matches[0].get("workTrusted").and_then(Value::as_bool) == Some(true)
        && matches[0].get("versionConflict").and_then(Value::as_bool) != Some(true)
        && matches[0].get("durationMismatch").and_then(Value::as_bool) != Some(true)
        && matches[0].get("positionFits").and_then(Value::as_bool) == Some(true);

    let decision = if trusted_unique {
        MatchDecision::AutoSelect
    } else if !matches.is_empty() || first_partial.is_some() {
        MatchDecision::NeedsConfirmation
    } else {
        MatchDecision::NoCandidate
    };
    let allow_carry_progress = trusted_unique
        && matches[0].get("timelineCompatible").and_then(Value::as_bool) == Some(true)
        && position_ms > 0
        && unique_eps.len() == 1;
    if decision == MatchDecision::AutoSelect {
        push_unique(&mut reasons, "positionCarried");
    } else if !matches.is_empty() {
        push_unique(&mut reasons, "versionUnknown");
        if !partial_reasons.is_empty() {
            for r in &partial_reasons {
                push_unique(&mut reasons, r);
            }
        }
    } else {
        for r in &mismatch_reasons {
            push_unique(&mut reasons, r);
        }
    }
    if incognito {
        push_unique(&mut reasons, "incognitoNoPersist");
    }

    let proposal = if trusted_unique && !incognito {
        let empty = json!({});
        let wi = matches[0]["workIndex"].as_u64().unwrap_or(0) as usize;
        let cand_work = candidates.get(wi).and_then(|c| c.get("work")).unwrap_or(&empty);
        Some(json!({
            "viewerId": member_key,
            "canonicalTitleId": format!("title-{}", work_source_key(cand_work)),
            "state": "candidate",
            "decidedBy": "trustedMetadata",
        }))
    } else {
        None
    };

    let suggested_start_ms = if allow_carry_progress { position_ms } else { 0 };
    json!({
        "decision": decision.as_str(),
        "isAuto": decision == MatchDecision::AutoSelect,
        "reasons": reasons,
        "matches": matches,
        "candidates": reports,
        "allowCarryProgress": allow_carry_progress,
        "suggestedStartMs": suggested_start_ms,
        "restartRecommended": !allow_carry_progress,
        "proposal": proposal,
        "incognito": incognito,
    })
}

/// 上游 `EpisodeMatcher.buildProposal(workIndex, identity)`：
/// 生成候选关联提案；无痕模式不持久化关联（返回 Null）。
///
/// 关联键使用 `title-<workSourceKey>` 的结构化哈希口径，避免字符串拼接与站内同号冲突。
pub fn build_proposal(query: &Value, work_index: usize, identity: &Value) -> Value {
    if bool_field(query, "incognito") {
        return Value::Null;
    }
    let Some(cand) = query
        .get("candidates")
        .and_then(Value::as_array)
        .and_then(|a| a.get(work_index))
    else {
        return Value::Null;
    };
    let cand_work = cand.get("work").cloned().unwrap_or_else(|| json!({}));
    let src_work = query.get("sourceWork").cloned().unwrap_or_else(|| json!({}));
    let profile_id = opt_s(&src_work, "profileId")
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty());
    let member_key = s(query, "memberKey");
    let member_key = if member_key.is_empty() { "default".to_string() } else { member_key };
    json!({
        "viewerId": member_key,
        "canonicalTitleId": format!("title-{}", work_source_key(&cand_work)),
        "source": {
            "profileId": profile_id,
            "siteKey": s(&src_work, "siteKey"),
            "vodId": s(&src_work, "vodId"),
            "sourceType": "unknown",
        },
        "episode": identity,
        "state": "candidate",
        "decidedBy": "trustedMetadata",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> Value {
        json!({
            "sourceWork": {"name": "庆余年 第二季", "year": "2024", "type": "剧集",
                "versionId": "standard", "externalIds": {"tmdb": "12345"}},
            "sourceEpisode": {"name": "S2E03", "durationMs": 4500000},
            "positionMs": 1200000,
            "memberKey": "m1",
            "candidates": [{
                "work": {"name": "庆余年 第二季", "year": "2024", "type": "剧集",
                    "versionId": "standard", "externalIds": {"tmdb": "12345"}},
                "episodes": [
                    {"name": "第1集", "durationMs": 4500000},
                    {"name": "第3集", "durationMs": 4500000},
                    {"name": "第4集", "durationMs": 4500000}
                ]
            }]
        })
    }

    #[test]
    fn auto_select_and_carry_progress() {
        let r = match_episode(&query());
        assert_eq!(r["decision"], "autoSelect");
        assert_eq!(r["allowCarryProgress"], true);
        assert_eq!(r["suggestedStartMs"], 1200000);
        assert_eq!(r["matches"][0]["episodeIndex"], 1);
        assert!(r["proposal"].is_object());
    }

    #[test]
    fn incognito_has_no_proposal() {
        let mut q = query();
        q["incognito"] = json!(true);
        let r = match_episode(&q);
        assert_eq!(r["decision"], "autoSelect");
        assert!(r["proposal"].is_null());
    }

    #[test]
    fn human_rejected_blocks_auto() {
        let mut q = query();
        let pair = association_pair_key(&q["sourceWork"], &q["candidates"][0]["work"]);
        let mut bucket = serde_json::Map::new();
        bucket.insert(pair, json!("rejected"));
        q["associations"] = json!({"m1": bucket});
        let r = match_episode(&q);
        assert_eq!(r["decision"], "noCandidate");
        assert!(r["reasons"].as_array().unwrap().iter().any(|x| x == "humanRejected"));
        assert_eq!(r["allowCarryProgress"], false);
    }

    #[test]
    fn duration_and_version_conflicts_prevent_carry() {
        let mut q = query();
        q["candidates"][0]["episodes"][1]["durationMs"] = json!(3200000);
        let r = match_episode(&q);
        assert_eq!(r["decision"], "needsConfirmation");
        assert_eq!(r["allowCarryProgress"], false);
        assert_eq!(r["restartRecommended"], true);
    }

    #[test]
    fn year_conflict_rejects_work() {
        let mut q = query();
        q["candidates"][0]["work"]["year"] = json!("2023");
        let r = match_episode(&q);
        assert_eq!(r["decision"], "noCandidate");
        assert!(r["reasons"].as_array().unwrap().iter().any(|x| x == "yearConflict"));
    }

    #[test]
    fn range_and_part_never_auto_carry() {
        let mut q = query();
        q["sourceEpisode"]["name"] = json!("S2E03-E04");
        assert_eq!(match_episode(&q)["allowCarryProgress"], false);
        q["sourceEpisode"]["name"] = json!("第3集上篇");
        assert_eq!(match_episode(&q)["allowCarryProgress"], false);
    }

    #[test]
    fn association_book_never_overwrites_rejection() {
        let mut book = AssociationBook::default();
        book.record("m1", "pair", "rejected");
        book.record("m1", "pair", "confirmed");
        assert_eq!(book.state_of("m1", "pair"), Some("rejected"));
        book.clear_member("m1");
        assert_eq!(book.state_of("m1", "pair"), None);
    }

    #[test]
    fn build_proposal_respects_incognito_and_hash_key() {
        let q = json!({
            "memberKey": "m1", "sourceWork": {"siteKey": "s1", "vodId": "v1"},
            "candidates": [{"work": {"name": "奥德赛", "year": "2026", "type": "vod"}}]
        });
        let identity = json!({"token": "S1E1"});
        let p = build_proposal(&q, 0, &identity);
        assert_eq!(p["state"], "candidate");
        assert_eq!(p["viewerId"], "m1");
        assert!(p["canonicalTitleId"].as_str().unwrap().starts_with("title-"));
        let mut inc = q;
        inc["incognito"] = json!(true);
        assert!(build_proposal(&inc, 0, &identity).is_null());
    }

    #[test]
    fn episode_parser_distinguishes_special_date_index() {
        let sp = parse_episode("SP1:2", "", None);
        assert!(sp.is_special);
        assert_eq!(sp.season, Some(2));
        let d = parse_episode("D20261218", "", None);
        assert_eq!(d.date_ordinal.as_deref(), Some("20261218"));
        assert!(!d.is_regular_or_movie());
    }
}

impl ParsedEpisode {
    fn is_regular_or_movie(&self) -> bool {
        !self.is_special && self.date_ordinal.is_none()
    }
}
