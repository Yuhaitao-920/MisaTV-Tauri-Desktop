//! 自动换线的集名匹配与线路轮转（对齐上游 `services/player/auto_line_switch.dart`）。
//!
//! - `第16集` / `【16】` / `S01E16` 归成 `n16`；日期型综艺保留完整文本，不把年份当集号；
//! - 目标明确是第 N 集但对方线路没有时返回 -1，绝不把 16 集错播成第 1 集；
//! - 线路候选从当前线路之后循环一圈，不回头；
//! - 片名归一去尾部 `(2024)` / `【2024】` 年份，不去季/集后缀，避免跨季误配。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

static DATE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\d{4}[-/.年]\d{1,2}[-/.月]\d{1,2}").unwrap());
static PUNCT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[\s\-_:：·,，。!！?？【】\[\]()（）/\.年月日号]").unwrap());
static SE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)s\d+e(\d+)").unwrap());
static CN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"第\s*(\d{1,4})\s*[集期话]").unwrap());
static SUFFIX_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(\d{1,4})\s*[集期话]").unwrap());
static BARE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[\s【\[(（]*(\d{1,4})[\s】\])）]*$").unwrap());
static YEAR_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[（(\[【]\s*(19|20)\d{2}\s*[）)\]】]").unwrap());
static TITLE_PUNCT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[\s\-_:：·,，。!！?？]").unwrap());

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn episode_signature(raw: &str) -> String {
    let text = raw.trim().to_lowercase();
    if text.is_empty() {
        return String::new();
    }
    if DATE_RE.is_match(&text) {
        return PUNCT_RE.replace_all(&text, "").to_string();
    }
    if let Some(c) = SE_RE.captures(&text) {
        if let Ok(n) = c[1].parse::<i64>() {
            return format!("n{n}");
        }
    }
    if let Some(c) = CN_RE.captures(&text) {
        if let Ok(n) = c[1].parse::<i64>() {
            return format!("n{n}");
        }
    }
    if let Some(c) = SUFFIX_RE.captures(&text) {
        if let Ok(n) = c[1].parse::<i64>() {
            return format!("n{n}");
        }
    }
    if let Some(c) = BARE_RE.captures(&text) {
        let n = c[1].parse::<i64>().unwrap_or(0);
        if !(1900..=2099).contains(&n) {
            return format!("n{n}");
        }
    }
    PUNCT_RE
        .replace_all(&text, "")
        .replace(['第', '集', '话', '期'], "")
}

pub fn match_episode_index(episodes: &[Value], target_name: &str, fallback: i64) -> i64 {
    if episodes.is_empty() {
        return -1;
    }
    let target = episode_signature(target_name);
    if !target.is_empty() {
        for (i, ep) in episodes.iter().enumerate() {
            if episode_signature(s(ep, "name")) == target {
                return i as i64;
            }
        }
        if target.starts_with('n') {
            return -1;
        }
    }
    if fallback >= 0 && (fallback as usize) < episodes.len() {
        return fallback;
    }
    0
}

pub fn next_line_candidates(flags: &[String], current: &str) -> Vec<String> {
    if flags.len() <= 1 {
        return Vec::new();
    }
    let start = match flags.iter().position(|x| x == current) {
        Some(i) => i,
        None => return flags.to_vec(),
    };
    (1..flags.len())
        .map(|off| flags[(start + off) % flags.len()].clone())
        .collect()
}

pub fn title_signature(raw: &str) -> String {
    let lower = raw.to_lowercase();
    let no_year = YEAR_RE.replace_all(&lower, "");
    TITLE_PUNCT_RE.replace_all(&no_year, "").to_string()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "episodeSignature" => json!({ "signature": episode_signature(s(q, "name")) }),
        "titleSignature" => json!({ "signature": title_signature(s(q, "title")) }),
        "matchEpisodeIndex" => {
            let eps = q.get("episodes").and_then(Value::as_array).cloned().unwrap_or_default();
            let fallback = q.get("fallback").and_then(Value::as_i64).unwrap_or(0);
            json!({ "index": match_episode_index(&eps, s(q, "targetName"), fallback) })
        }
        "nextLineCandidates" => {
            let flags: Vec<String> = q
                .get("flags")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(|x| x.to_string()).collect())
                .unwrap_or_default();
            json!({ "lines": next_line_candidates(&flags, s(q, "current")) })
        }
        _ => json!({ "error": "unknown auto_line_switch action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn signatures_normalize_episode_forms() {
        assert_eq!(episode_signature("第16集"), "n16");
        assert_eq!(episode_signature("【16】"), "n16");
        assert_eq!(episode_signature("S01E16"), "n16");
        assert!(episode_signature("2024-01-01期").starts_with("20240101"));
        assert_eq!(title_signature("庆余年 (2024)"), "庆余年");
        assert_eq!(title_signature("庆余年 第二季"), "庆余年第二季");
    }

    #[test]
    fn missing_explicit_episode_never_falls_back() {
        let eps = json!([{"name": "第1集"}, {"name": "第2集"}]);
        assert_eq!(match_episode_index(eps.as_array().unwrap(), "第16集", 0), -1);
        assert_eq!(match_episode_index(eps.as_array().unwrap(), "第2集", 0), 1);
    }

    #[test]
    fn line_candidates_wrap_without_repeat() {
        let flags = vec!["a".into(), "b".into(), "c".into()];
        assert_eq!(next_line_candidates(&flags, "c"), vec!["a", "b"]);
        assert!(next_line_candidates(&flags, "x").is_empty() == false);
    }
}
