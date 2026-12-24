//! 智能选源与线路质量评分（对齐上游 `services/matching/source_ranking.dart`）。
//!
//! 上游把「选哪条线路」从纯顺序尝试升级为确定性评分排序：
//! - 线路近期质量样本（成功率、近期失败、缓冲事件）决定基础分；
//! - 来源健康度冷却、画质偏好（软偏好 / 严格过滤）、屏蔽来源与屏蔽线路一起参与；
//! - 同分按 siteKey/flag 字典序，避免并发到达顺序影响胜负；
//! - 搜索中途早校验标题/年份/类型/外部作品 ID 硬冲突，冲突项仍出现在普通结果中，
//!   但不参与自动换源；
//! - 清晰度筛选按「实际分辨率 → 预测 → 声明文本」优先，未知独立成桶。
//!
//! 本模块只做纯逻辑，不直接依赖网络或全局状态，便于独立单测。

use std::collections::HashMap;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum QualityPreference {
    #[default]
    Auto,
    High1080,
    Uhd4k,
}

impl QualityPreference {
    pub fn from_str(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "high1080" => Self::High1080,
            "uhd4k" => Self::Uhd4k,
            _ => Self::Auto,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceQualityPrefs {
    #[serde(default)]
    pub blocked_sources: Vec<String>,
    #[serde(default)]
    pub blocked_lines: Vec<String>,
    #[serde(default)]
    pub blocked_source_keys: Vec<String>,
    #[serde(default)]
    pub prefer_quality: QualityPreference,
    #[serde(default)]
    pub strict_quality_filter: bool,
}

/// 稳定匿名键：SHA-256 前 16 位十六进制，与上游 `PlayDiagnosisRecorder._stableKey` 一致。
pub fn stable_key(prefix: &str, raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    let hex = format!("{:x}", hasher.finalize());
    format!("{}-{}", prefix, &hex[..16])
}

pub fn line_identity(profile_id: &str, site_key: &str, flag: &str) -> String {
    format!("vod|{}|{}|{}", profile_id, site_key, flag)
}

pub fn source_identity(profile_id: &str, site_key: &str) -> String {
    format!("{}|{}", profile_id, site_key)
}

pub fn line_key_for(profile_id: &str, site_key: &str, flag: &str) -> String {
    stable_key("ln", &line_identity(profile_id, site_key, flag))
}

pub fn source_key_for(profile_id: &str, site_key: &str) -> String {
    stable_key("src", &source_identity(profile_id, site_key))
}

impl SourceQualityPrefs {
    pub fn is_source_blocked(&self, profile_id: &str, site_key: &str) -> bool {
        self.blocked_sources
            .iter()
            .any(|s| s.eq_ignore_ascii_case(site_key))
            || self
                .blocked_source_keys
                .iter()
                .any(|s| s == &source_key_for(profile_id, site_key))
    }

    pub fn is_line_blocked(&self, profile_id: &str, site_key: &str, flag: &str) -> bool {
        self.blocked_lines
            .iter()
            .any(|s| s == &line_key_for(profile_id, site_key, flag))
            || self.is_source_blocked(profile_id, site_key)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineQualitySummary {
    #[serde(default)]
    pub samples: i64,
    #[serde(default)]
    pub success: i64,
    #[serde(default)]
    pub failed: i64,
    #[serde(default)]
    pub cancelled: i64,
    #[serde(default)]
    pub buffering_events: i64,
    #[serde(default)]
    pub recent_failure_count: i64,
    #[serde(default)]
    pub avg_startup_ms: Option<i64>,
    #[serde(default)]
    pub last_failure: String,
}

impl LineQualitySummary {
    pub fn success_rate(&self) -> Option<f64> {
        let den = self.success + self.failed;
        if den <= 0 {
            None
        } else {
            Some(self.success as f64 / den as f64)
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceScore {
    pub site_key: String,
    pub flag: String,
    pub line_key: String,
    pub source_key: String,
    pub score: f64,
    pub samples: i64,
    pub success: i64,
    pub failed: i64,
    pub cancelled: i64,
    pub recent_failures: i64,
    pub success_rate: Option<f64>,
    pub avg_startup_ms: Option<i64>,
    pub blocked: bool,
    pub blocked_by: Option<String>,
    pub notes: Vec<String>,
    pub eligible: bool,
}

pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

/// 仅依据线路近期质量摘要估算评分（设置页展示用，与自动排序同口径成分）。
pub fn score_from_line(line: Option<&LineQualitySummary>) -> f64 {
    let mut score = 60.0;
    if let Some(line) = line {
        if line.samples > 0 {
            if let Some(rate) = line.success_rate() {
                let weight = if line.samples >= 5 { 1.0 } else { line.samples as f64 / 5.0 };
                score += (rate * 45.0 - 20.0) * weight;
                score += (line.success - line.failed) as f64 * 0.5;
            }
        }
        if line.recent_failure_count > 0 {
            score -= line.recent_failure_count as f64 * 6.0;
        }
        let lf = line.last_failure.trim().to_ascii_lowercase();
        if !lf.is_empty() && lf != "none" {
            score -= 3.0;
        }
        if line.buffering_events > 0 {
            score -= clamp(line.buffering_events as f64 * 2.0, 0.0, 8.0);
        }
    }
    score
}

pub fn quality_rank_of_text(text: &str) -> i32 {
    let t = text.to_ascii_lowercase();
    if t.contains("4k") || t.contains("2160") || t.contains("uhd") || t.contains("hdr") {
        return 4;
    }
    if t.contains("1080") || t.contains("蓝光") || t.contains("高清") || t.contains("hd") {
        return 2;
    }
    0
}

/// 严格画质过滤：仅当 prefs.strict_quality_filter 为真时跳过低于偏好的线路。
pub fn passes_strict_quality(prefs: &SourceQualityPrefs, item_quality_text: &str) -> bool {
    if !prefs.strict_quality_filter {
        return true;
    }
    match prefs.prefer_quality {
        QualityPreference::Auto => true,
        QualityPreference::High1080 => quality_rank_of_text(item_quality_text) >= 2,
        QualityPreference::Uhd4k => quality_rank_of_text(item_quality_text) >= 4,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn score(
    site_key: &str,
    flag: &str,
    profile_id: &str,
    line: Option<&LineQualitySummary>,
    source_stats: Option<(i64, i64)>,
    prefs: &SourceQualityPrefs,
    source_healthy: bool,
    item_quality_text: &str,
) -> SourceScore {
    let line_key = line_key_for(profile_id, site_key, flag);
    let source_key = source_key_for(profile_id, site_key);
    let blocked_by_source = prefs.is_source_blocked(profile_id, site_key);
    let blocked_by_line = prefs.blocked_lines.iter().any(|s| s == &line_key);
    let blocked = blocked_by_source || blocked_by_line;
    let mut notes: Vec<String> = Vec::new();
    let mut value = 60.0;
    let samples = line.map(|l| l.samples).unwrap_or(0);
    let success = line.map(|l| l.success).unwrap_or(0);
    let failed = line.map(|l| l.failed).unwrap_or(0);
    let cancelled = line.map(|l| l.cancelled).unwrap_or(0);
    let rate = line.and_then(|l| l.success_rate());
    if let (Some(line), Some(rate)) = (line, rate) {
        if samples > 0 {
            let weight = if samples >= 5 { 1.0 } else { samples as f64 / 5.0 };
            value += (rate * 45.0 - 20.0) * weight;
            value += (success - failed) as f64 * 0.5;
            notes.push(format!("线路样本 {} 成功率 {:.1}%", samples, rate * 100.0));
        }
    } else if let Some((s_ok, s_fail)) = source_stats {
        let den = s_ok + s_fail;
        if den > 0 {
            let r2 = s_ok as f64 / den as f64;
            let weight = if den >= 5 { 1.0 } else { den as f64 / 5.0 };
            value += (r2 * 30.0 - 14.0) * weight;
            notes.push(format!("来源样本 {} 成功率 {:.0}%", den, r2 * 100.0));
        } else {
            notes.push("暂无样本".into());
        }
    } else {
        notes.push("暂无样本".into());
    }
    let recent_failures = line.map(|l| l.recent_failure_count).unwrap_or(0);
    if recent_failures > 0 {
        value -= recent_failures as f64 * 6.0;
        notes.push(format!("近期失败 {} 次", recent_failures));
    }
    if let Some(line) = line {
        let lf = line.last_failure.trim().to_ascii_lowercase();
        if !lf.is_empty() && lf != "none" {
            value -= 3.0;
        }
        if line.buffering_events > 0 {
            value -= clamp(line.buffering_events as f64 * 2.0, 0.0, 8.0);
        }
    }
    if !source_healthy {
        value -= 15.0;
        notes.push("来源近期失败冷却".into());
    }
    if prefs.prefer_quality != QualityPreference::Auto {
        let q = quality_rank_of_text(item_quality_text);
        match prefs.prefer_quality {
            QualityPreference::Uhd4k => {
                if q >= 4 {
                    value += 12.0;
                    notes.push("4K 偏好匹配".into());
                } else if q >= 2 {
                    value += 2.0;
                } else {
                    value -= 6.0;
                    notes.push("未标记 4K".into());
                }
            }
            QualityPreference::High1080 => {
                if q >= 2 {
                    value += 8.0;
                    notes.push("1080P+ 偏好匹配".into());
                } else {
                    value -= 4.0;
                }
            }
            QualityPreference::Auto => {}
        }
    }
    SourceScore {
        site_key: site_key.to_string(),
        flag: flag.to_string(),
        line_key,
        source_key,
        score: if blocked { -1000.0 } else { value },
        samples,
        success,
        failed,
        cancelled,
        recent_failures,
        success_rate: rate,
        avg_startup_ms: line.and_then(|l| l.avg_startup_ms),
        blocked,
        blocked_by: if blocked_by_source {
            Some("source".into())
        } else if blocked_by_line {
            Some("line".into())
        } else {
            None
        },
        notes,
        eligible: !blocked,
    }
}

/// 确定性排序：分数高优先，同分按 siteKey/flag 字典序。
pub fn compare_scores(a: &SourceScore, b: &SourceScore) -> std::cmp::Ordering {
    b.score
        .partial_cmp(&a.score)
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| a.site_key.cmp(&b.site_key))
        .then_with(|| a.flag.cmp(&b.flag))
}

pub fn quality_summary_text(s: &SourceScore) -> String {
    if s.blocked {
        return if s.blocked_by.as_deref() == Some("source") {
            "已屏蔽来源，不参与自动选源".into()
        } else {
            "已屏蔽该线路".into()
        };
    }
    let mut parts = vec![format!("评分 {:.0}", s.score), format!("样本 {}", s.samples)];
    if let Some(rate) = s.success_rate {
        parts.push(format!("成功率 {:.0}%", rate * 100.0));
    }
    parts.push(format!("近期失败 {}", s.recent_failures));
    parts.join(" · ")
}

/// 对一条线路的分数列表做确定性排序，过滤屏蔽与严格画质不达标项。
pub fn rank_scores(mut scores: Vec<SourceScore>) -> Vec<SourceScore> {
    scores.sort_by(compare_scores);
    scores.into_iter().filter(|s| s.eligible).collect()
}

// ---------------------------------------------------------------------------
// 搜索中途早校验（AutoSwitchSearchFilter）
// ---------------------------------------------------------------------------

pub fn parse_external_ids(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Ok(re) = Regex::new(r"(?i)(tmdb|imdb|douban|tvdb|anilist|bangumi)\s*[:=]\s*([A-Za-z0-9_-]+)") {
        for cap in re.captures_iter(text) {
            let ns = cap[1].to_ascii_lowercase();
            out.entry(ns).or_insert_with(|| cap[2].to_string());
        }
    }
    out
}

/// 对齐上游 `_normalizeTitleKey`：去季/部编号与标点，便于跨源标题严格比对。
pub fn normalize_title_key(raw: &str) -> String {
    let cleaned = raw.trim().to_ascii_lowercase();
    let cn_season = Regex::new(r"第\s*[0-9零〇一二三四五六七八九十百两兩]+\s*[季部]").ok();
    let en_season = Regex::new(r"(?i)(?:^|[^a-z0-9])s(?:eason)?\s*0*\d{1,2}(?![0-9])").ok();
    let mut s = cleaned;
    if let Some(re) = cn_season {
        s = re.replace_all(&s, " ").into_owned();
    }
    if let Some(re) = en_season {
        s = re.replace_all(&s, " ").into_owned();
    }
    s.chars()
        .filter(|c| !c.is_whitespace() && !" -_:：·,，。!！?？()（）[]【】".contains(*c))
        .collect()
}

fn known_year(value: &str) -> bool {
    let v = value.trim().to_ascii_lowercase();
    !v.is_empty() && !matches!(v.as_str(), "未知" | "unknown" | "不详" | "n/a" | "-")
}

fn kind_of(t: &str) -> i32 {
    let t = t.to_ascii_lowercase();
    if t.contains("电影") || t.contains("movie") || t.contains("片") {
        return 1;
    }
    if t.contains("剧")
        || t.contains("series")
        || t.contains("动漫")
        || t.contains("动画")
        || t.contains("番")
        || t.contains("综艺")
        || t.contains("variety")
    {
        return 2;
    }
    0
}

/// 返回空串表示允许自动换源；非空为硬冲突原因枚举（对齐上游 SearchAutoVerdict.reason）。
pub fn auto_switch_conflict_reason(
    item: &Value,
    source_title_key: &str,
    source_year: &str,
    source_type: &str,
    source_external_ids: &HashMap<String, String>,
) -> &'static str {
    if source_title_key.trim().is_empty() {
        return "";
    }
    let name = str_of(item, "name");
    if normalize_title_key(&name) != source_title_key {
        return "titleMismatch";
    }
    let year = str_of(item, "year");
    if known_year(source_year) && known_year(&year) && source_year.trim() != year.trim() {
        return "yearConflict";
    }
    let sk = kind_of(source_type);
    let ck = kind_of(&str_of(item, "type"));
    if sk != 0 && ck != 0 && sk != ck {
        return "typeConflict";
    }
    let candidate_external = parse_external_ids(&str_of(item, "tag"));
    for (ns, val) in source_external_ids {
        if let Some(cand) = candidate_external.get(ns) {
            if !cand.trim().is_empty()
                && !val.trim().is_empty()
                && !cand.trim().eq_ignore_ascii_case(val.trim())
            {
                return "workIdConflict";
            }
        }
    }
    ""
}

// ---------------------------------------------------------------------------
// 清晰度解析（实际分辨率优先，未命中再预测与声明）
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ClarityFilter {
    #[default]
    All,
    Uhd4k,
    Fhd1080,
    Hd720,
    Smooth,
    Unknown,
}

impl ClarityFilter {
    pub fn from_str(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "uhd4k" => Self::Uhd4k,
            "fhd1080" => Self::Fhd1080,
            "hd720" => Self::Hd720,
            "smooth" => Self::Smooth,
            "unknown" => Self::Unknown,
            _ => Self::All,
        }
    }

    /// 上游 `clarityFilterLabel`：清晰度筛选项展示文案。
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "全部",
            Self::Uhd4k => "4K",
            Self::Fhd1080 => "1080P",
            Self::Hd720 => "720P",
            Self::Smooth => "流畅",
            Self::Unknown => "未知",
        }
    }
}

pub fn clarity_filter_label(filter: ClarityFilter) -> &'static str {
    filter.label()
}

pub fn clarity_of_text(text: &str) -> ClarityFilter {
    let t = text.to_ascii_lowercase();
    if Regex::new(r"(^|[^0-9])(2160|4k|uhd|hdr|蓝光4k)")
        .ok()
        .map(|re| re.is_match(&t))
        .unwrap_or(false)
    {
        return ClarityFilter::Uhd4k;
    }
    if Regex::new(r"(^|[^0-9])(1080|蓝光|高清|hd)")
        .ok()
        .map(|re| re.is_match(&t))
        .unwrap_or(false)
    {
        return ClarityFilter::Fhd1080;
    }
    if Regex::new(r"(^|[^0-9])720")
        .ok()
        .map(|re| re.is_match(&t))
        .unwrap_or(false)
    {
        return ClarityFilter::Hd720;
    }
    if Regex::new(r"流畅|标清|(^|[^0-9])(480|360|sd)")
        .ok()
        .map(|re| re.is_match(&t))
        .unwrap_or(false)
    {
        return ClarityFilter::Smooth;
    }
    ClarityFilter::Unknown
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceClarityResolution {
    #[serde(default)]
    pub declared: String,
    #[serde(default)]
    pub predicted: String,
    #[serde(default)]
    pub actual: String,
}

impl SourceClarityResolution {
    pub fn bucket(&self) -> ClarityFilter {
        for text in [&self.actual, &self.predicted, &self.declared] {
            if !text.trim().is_empty() {
                let b = clarity_of_text(text);
                if b != ClarityFilter::Unknown {
                    return b;
                }
            }
        }
        ClarityFilter::Unknown
    }
}

pub fn str_of(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// items: 搜索结果数组；resolutions: `{ "sourceKey|id": {declared,predicted,actual} }`。
/// 返回按清晰度桶筛出的原始顺序（不改变手动排序）。
pub fn apply_clarity_resolution_filter(
    items: &[Value],
    filter: ClarityFilter,
    resolutions: &HashMap<String, SourceClarityResolution>,
) -> Vec<Value> {
    if filter == ClarityFilter::All {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|item| {
            let key = format!("{}|{}", str_of(item, "sourceKey"), str_of(item, "id"));
            let bucket = match resolutions.get(&key) {
                Some(res) => res.bucket(),
                None => clarity_of_text(&format!(
                    "{} {} {}",
                    str_of(item, "name"),
                    str_of(item, "remarks"),
                    str_of(item, "tag")
                )),
            };
            bucket == filter
        })
        .cloned()
        .collect()
}

// ---------------------------------------------------------------------------
// Tauri 命令用 JSON 入口
// ---------------------------------------------------------------------------

fn summarize_of(v: &Value) -> Option<LineQualitySummary> {
    if !v.is_object() {
        return None;
    }
    Some(LineQualitySummary {
        samples: v.get("samples").and_then(|x| x.as_i64()).unwrap_or(0),
        success: v.get("success").and_then(|x| x.as_i64()).unwrap_or(0),
        failed: v.get("failed").and_then(|x| x.as_i64()).unwrap_or(0),
        cancelled: v.get("cancelled").and_then(|x| x.as_i64()).unwrap_or(0),
        buffering_events: v.get("bufferingEvents").and_then(|x| x.as_i64()).unwrap_or(0),
        recent_failure_count: v.get("recentFailureCount").and_then(|x| x.as_i64()).unwrap_or(0),
        avg_startup_ms: v.get("avgStartupMs").and_then(|x| x.as_i64()),
        last_failure: str_of(v, "lastFailure"),
    })
}

fn prefs_of(v: Option<&Value>) -> SourceQualityPrefs {
    let Some(v) = v else { return SourceQualityPrefs::default() };
    let strings = |k: &str| -> Vec<String> {
        v.get(k)
            .and_then(|x| x.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default()
    };
    SourceQualityPrefs {
        blocked_sources: strings("blockedSources"),
        blocked_lines: strings("blockedLines"),
        blocked_source_keys: strings("blockedSourceKeys"),
        prefer_quality: QualityPreference::from_str(&str_of(v, "preferQuality")),
        strict_quality_filter: v
            .get("strictQualityFilter")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
    }
}

/// args: `{ flags, siteKey, profileId, lines?: {flag: summary}, sourceStats?: [ok, fail],
///          prefs?, sourceHealthy?, itemQualityText? }`
pub fn ranked_flags_from_json(args: &Value) -> Value {
    let flags: Vec<String> = args
        .get("flags")
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let site_key = str_of(args, "siteKey");
    let profile_id = str_of(args, "profileId");
    let prefs = prefs_of(args.get("prefs"));
    let healthy = args
        .get("sourceHealthy")
        .and_then(|x| x.as_bool())
        .unwrap_or(true);
    let quality_text = str_of(args, "itemQualityText");
    let lines = args.get("lines");
    let source_stats = args.get("sourceStats").and_then(|x| x.as_array()).and_then(|a| {
        if a.len() >= 2 {
            Some((
                a[0].as_i64().unwrap_or(0),
                a[1].as_i64().unwrap_or(0),
            ))
        } else {
            None
        }
    });
    let mut scores = Vec::with_capacity(flags.len());
    for flag in flags {
        let line = lines.and_then(|m| m.get(&flag)).and_then(summarize_of);
        scores.push(score(
            &site_key,
            &flag,
            &profile_id,
            line.as_ref(),
            source_stats,
            &prefs,
            healthy,
            &quality_text,
        ));
    }
    let strict = passes_strict_quality(&prefs, &quality_text);
    let flags: Vec<String> = if strict {
        rank_scores(scores.clone()).into_iter().map(|s| s.flag).collect()
    } else {
        Vec::new()
    };
    scores.sort_by(compare_scores);
    let mut out: Vec<Value> = Vec::with_capacity(scores.len());
    for s in scores {
        let eligible = s.eligible && strict;
        let summary = quality_summary_text(&s);
        out.push(serde_json::json!({
            "flag": s.flag,
            "score": s.score,
            "lineKey": s.line_key,
            "sourceKey": s.source_key,
            "summary": summary,
            "notes": s.notes,
            "blocked": s.blocked,
            "blockedBy": s.blocked_by,
            "eligible": eligible,
        }));
    }
    serde_json::json!({
        "flags": flags,
        "scores": out,
        "strictFiltered": !strict,
    })
}

/// args: `{ item, sourceTitleKey, sourceYear, sourceType, sourceExternalIds }`
pub fn auto_switch_verdict_from_json(args: &Value) -> Value {
    let item = args.get("item").cloned().unwrap_or(Value::Null);
    let ext = args
        .get("sourceExternalIds")
        .and_then(|x| x.as_object())
        .map(|m| {
            m.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();
    let reason = auto_switch_conflict_reason(
        &item,
        &str_of(args, "sourceTitleKey"),
        &str_of(args, "sourceYear"),
        &str_of(args, "sourceType"),
        &ext,
    );
    serde_json::json!({ "autoEligible": reason.is_empty(), "reason": reason })
}

/// args: `{ items, filter, resolutions }`
pub fn clarity_filter_from_json(args: &Value) -> Value {
    let items: Vec<Value> = args
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    let filter = ClarityFilter::from_str(&str_of(args, "filter"));
    let resolutions: HashMap<String, SourceClarityResolution> = args
        .get("resolutions")
        .and_then(|x| x.as_object())
        .map(|m| {
            m.iter()
                .map(|(k, v)| {
                    (
                        k.clone(),
                        SourceClarityResolution {
                            declared: str_of(v, "declared"),
                            predicted: str_of(v, "predicted"),
                            actual: str_of(v, "actual"),
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let out = apply_clarity_resolution_filter(&items, filter, &resolutions);
    Value::Array(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(samples: i64, success: i64, failed: i64, recent_failures: i64) -> LineQualitySummary {
        LineQualitySummary {
            samples,
            success,
            failed,
            recent_failure_count: recent_failures,
            ..Default::default()
        }
    }

    #[test]
    fn stable_keys_are_deterministic_and_scoped() {
        assert_eq!(line_key_for("p", "s", "f"), line_key_for("p", "s", "f"));
        assert_ne!(line_key_for("p", "s", "f"), line_key_for("p", "s", "g"));
        assert_ne!(source_key_for("p", "s"), line_key_for("p", "s", "f"));
    }

    #[test]
    fn score_prefers_high_success_rate() {
        let good = score("s", "a", "p", Some(&summary(10, 10, 0, 0)), None, &SourceQualityPrefs::default(), true, "");
        let bad = score("s", "b", "p", Some(&summary(10, 1, 9, 3)), None, &SourceQualityPrefs::default(), true, "");
        assert!(good.score > bad.score);
        assert!(good.eligible);
        assert!(bad.eligible);
    }

    #[test]
    fn blocked_source_and_line_are_excluded() {
        let prefs = SourceQualityPrefs {
            blocked_sources: vec!["S".into()],
            ..Default::default()
        };
        let s = score("s", "a", "p", None, None, &prefs, true, "");
        assert!(s.blocked);
        assert_eq!(s.blocked_by.as_deref(), Some("source"));
        assert!(!s.eligible);
        assert_eq!(quality_summary_text(&s), "已屏蔽来源，不参与自动选源");
    }

    #[test]
    fn strict_quality_filter_drops_unmarked_lines() {
        let prefs = SourceQualityPrefs {
            prefer_quality: QualityPreference::High1080,
            strict_quality_filter: true,
            ..Default::default()
        };
        assert!(!passes_strict_quality(&prefs, "流畅"));
        assert!(passes_strict_quality(&prefs, "蓝光1080P"));
        let out = ranked_flags_from_json(&serde_json::json!({
            "flags": ["低清", "高清"], "siteKey": "s", "profileId": "p",
            "prefs": prefs, "itemQualityText": "1080P"
        }));
        // 同一条目的画质文本对所有线路一致：1080P 条目在 high1080 严格过滤下均准入。
        assert_eq!(out["flags"], serde_json::json!(["低清", "高清"]));
        assert_eq!(out["strictFiltered"], false);
        let below = ranked_flags_from_json(&serde_json::json!({
            "flags": ["低清", "高清"], "siteKey": "s", "profileId": "p",
            "prefs": prefs, "itemQualityText": "流畅"
        }));
        assert_eq!(below["flags"], serde_json::json!([]));
        assert_eq!(below["strictFiltered"], true);
    }

    #[test]
    fn deterministic_order_ignores_input_order() {
        let a = score("sa", "f1", "p", None, None, &SourceQualityPrefs::default(), true, "");
        let b = score("sb", "f1", "p", None, None, &SourceQualityPrefs::default(), true, "");
        assert_eq!(compare_scores(&a, &b), std::cmp::Ordering::Less);
    }

    #[test]
    fn auto_switch_detects_hard_conflicts() {
        let item = serde_json::json!({ "name": "庆余年 第二季", "year": "2024", "type": "剧集", "tag": "douban:35245652" });
        let other = serde_json::json!({ "name": "雪中悍刀行", "year": "2024", "type": "剧集", "tag": "" });
        assert_eq!(auto_switch_conflict_reason(&other, "庆余年", "2024", "剧集", &HashMap::new()), "titleMismatch");
        // 上游 _normalizeTitleKey 会剥掉季号，续集同名但年份/类型/作品 ID 冲突仍会被拦截。
        let title = normalize_title_key("庆余年 第二季");
        assert_eq!(auto_switch_conflict_reason(&item, &title, "2019", "剧集", &HashMap::new()), "yearConflict");
        assert_eq!(auto_switch_conflict_reason(&item, &title, "2024", "电影", &HashMap::new()), "typeConflict");
        let mut ids = HashMap::new();
        ids.insert("douban".into(), "123456".into());
        assert_eq!(auto_switch_conflict_reason(&item, &title, "2024", "剧集", &ids), "workIdConflict");
        assert_eq!(auto_switch_conflict_reason(&item, &title, "2024", "剧集", &HashMap::new()), "");
    }

    #[test]
    fn clarity_uses_actual_then_predicted_then_declared() {
        let res = SourceClarityResolution {
            declared: "蓝光1080P".into(),
            predicted: "720P".into(),
            actual: "4K 2160P".into(),
        };
        assert_eq!(res.bucket(), ClarityFilter::Uhd4k);
        let items = vec![
            serde_json::json!({"sourceKey": "s", "id": "1", "name": "A", "remarks": "", "tag": ""}),
            serde_json::json!({"sourceKey": "s", "id": "2", "name": "B 1080P", "remarks": "", "tag": ""}),
        ];
        let mut map = HashMap::new();
        map.insert("s|1".into(), res);
        let only_4k = apply_clarity_resolution_filter(&items, ClarityFilter::Uhd4k, &map);
        assert_eq!(only_4k.len(), 1);
        assert_eq!(str_of(&only_4k[0], "id"), "1");
    }
}
