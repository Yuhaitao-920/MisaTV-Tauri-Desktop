//! 封面/元数据标题清洗与 TMDB 季选择（对齐上游 `services/artwork/artwork_service.dart`）。
//!
//! 把资源站常见括号版本标签、清晰度/压制词、体积、扩展名、年份剥离，供封面
//! 匹配与搜索使用；`pick_seasons` 按「季号提示 → 集数一致 → 合并相邻季 → 年份 → 最近季」选季。

use regex::Regex;
use serde_json::{json, Value};

const METADATA_TAGS: &[&str] = &[
    "imax", "杜比版", "点映版", "公映版", "修复版", "高清版", "超清版", "蓝光版", "未删减版",
    "无删减版", "抢先版", "尝鲜版", "会员版", "网络版", "tv版", "普通话版", "原声版", "双语版",
    "中字版", "国粤双语", "国英双语", "中配版", "日语版", "国语版", "粤语版",
];

const GENERIC_WORDS: &[&str] = &[
    "直播", "回看", "回顾", "解说", "剪辑", "花絮", "完整版", "加长版", "抢先版", "片段", "正片",
    "预告", "二创", "混剪", "第",
];

fn metadata_tag_regex() -> Regex {
    let mut tags: Vec<&str> = METADATA_TAGS.to_vec();
    tags.sort_by(|a, b| b.chars().count().cmp(&a.chars().count()));
    let escaped: Vec<String> = tags
        .iter()
        .map(|t| regex::escape(t))
        .collect();
    Regex::new(&format!("(?i){}", escaped.join("|"))).unwrap()
}

/// 片名归一：去掉括号里的版本说明、清晰度/压制/语言标签、体积、扩展名与年份。
pub fn clean_metadata_title(raw: &str) -> String {
    let re_bracket = Regex::new(r"\[[^\]]*\]|\([^)]*\)|【[^】]*】|（[^）]*）").unwrap();
    let text = re_bracket.replace_all(raw, " ");
    let text = metadata_tag_regex().replace_all(&text, " ");
    let re_size = Regex::new(r"(?i)\d+(?:\.\d+)?\s*(?:gb|mb|gib|mib)\b").unwrap();
    let text = re_size.replace_all(&text, " ");
    let re_ext = Regex::new(r"(?i)\.(mkv|mp4|avi|ts|rmvb|flv|m2ts|mov|wmv)\b").unwrap();
    let text = re_ext.replace_all(&text, " ");
    let re_year = Regex::new(r"\b(19|20)\d{2}\b").unwrap();
    let text = re_year.replace_all(&text, " ");
    let text = Regex::new(r"[_\.]+").unwrap().replace_all(&text, " ");
    let text = Regex::new(r"\s+").unwrap().replace_all(&text, " ").trim().to_string();
    Regex::new(r"^[-–—]+|[-–—]+$")
        .unwrap()
        .replace_all(&text, "")
        .trim()
        .to_string()
}

/// 去掉季号后缀，得到适合元数据搜索的主标题。
pub fn strip_season_suffix(value: &str, trailing_sequel: bool) -> String {
    let text = Regex::new(r"第\s*[0-9一二三四五六七八九十两]+\s*[季部]")
        .unwrap()
        .replace_all(value, " ");
    let text = Regex::new(r"(?i)season\s*[0-9]{1,2}")
        .unwrap()
        .replace_all(&text, " ");
    let text = Regex::new(r"(?i)([0-9]{1,2})(?:st|nd|rd|th)\s+season")
        .unwrap()
        .replace_all(&text, " ");
    let text = Regex::new(r"(?i)(?:^|[\s._-])S[0-9]{1,2}(?:[\s._-]|$)")
        .unwrap()
        .replace_all(&text, " ");
    let text = if trailing_sequel {
        Regex::new(
            r"(?i)[\s：:\-–—_]\s*(?:第\s*)?(?:[2-9]|1[0-9]|II|III|IV|V|VI|VII|VIII|IX|X|2nd|3rd|4th|5th)\s*$",
        )
        .unwrap()
        .replace_all(&text, " ")
        .into_owned()
    } else {
        text.into_owned()
    };
    Regex::new(r"\s+")
        .unwrap()
        .replace_all(&text, " ")
        .trim()
        .to_string()
}

pub fn is_generic_resource_text(text: &str) -> bool {
    let value = text.trim();
    if value.is_empty() {
        return true;
    }
    if GENERIC_WORDS.iter().any(|w| value.starts_with(w)) {
        return true;
    }
    Regex::new(r"[\d\s\p{P}\p{S}]")
        .unwrap()
        .replace_all(value, "")
        .is_empty()
}

fn extract_drama_title(raw: &str) -> String {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return text;
    }
    text = Regex::new(r"^\s*\d{8}\s*")
        .unwrap()
        .replace_all(&text, " ")
        .into_owned();
    text = Regex::new(r"^\s*(?:19|20)\d{2}[-./年]\d{1,2}[-./月]\d{1,2}日?\s*")
        .unwrap()
        .replace_all(&text, " ")
        .into_owned();
    text = Regex::new(r"^\s*「[^」]{1,30}」\s*")
        .unwrap()
        .replace_all(&text, " ")
        .trim()
        .to_string();
    // 《标题》优先
    if let Some(caps) = Regex::new(r"《([^》]{1,80})》").unwrap().captures(&text) {
        let inner = caps.get(1).unwrap().as_str().trim();
        if !inner.is_empty() && !is_generic_resource_text(inner) {
            return inner.to_string();
        }
    }
    let re_tail = Regex::new(
        r"\s*(?:【[^】]{1,40}】|\[[^\]]{1,40}\]|（[^）]{1,40}）|\([^)]{1,40}\))\s*$",
    )
    .unwrap();
    for _ in 0..3 {
        let before = text.clone();
        text = re_tail.replace_all(&text, " ").trim().to_string();
        if text == before {
            break;
        }
    }
    // 日期后面跟【剧名】直播…：括号里才是剧名
    if let Some(caps) = Regex::new(r"【([^】]{1,60})】").unwrap().captures(&text) {
        let inner = caps.get(1).unwrap().as_str().trim();
        let outside = Regex::new(r"【[^】]*】")
            .unwrap()
            .replace_all(&text, " ")
            .trim()
            .to_string();
        if !inner.is_empty() && is_generic_resource_text(&outside) {
            return inner.to_string();
        }
    }
    text = Regex::new(r"^\s*(?:「[^」]{1,30}」|【[^】]{1,30}】)\s*")
        .unwrap()
        .replace_all(&text, " ")
        .trim()
        .to_string();
    let parts: Vec<&str> = Regex::new(r"\s*/\s*")
        .unwrap()
        .split(&text)
        .collect();
    if parts.len() > 1 && parts[0].trim().chars().count() <= 24 {
        text = parts[0].trim().to_string();
    }
    text = Regex::new(r"^\s*(?:直播|回看|回顾|解说|剪辑|花絮|片段|正片片段|二创|混剪)\s*")
        .unwrap()
        .replace_all(&text, " ")
        .trim()
        .to_string();
    Regex::new(r"^\s*\d+秒\s*")
        .unwrap()
        .replace_all(&text, " ")
        .trim()
        .to_string()
}

/// 从资源名里提取真正的剧名，用于封面匹配；取不到时保留原片名。
pub fn drama_title(raw: &str) -> String {
    let extracted = extract_drama_title(raw);
    let cleaned = clean_metadata_title(&extracted);
    if cleaned.is_empty() {
        extracted.trim().to_string()
    } else {
        cleaned
    }
}

#[derive(Clone, Debug)]
struct SeasonInfo {
    number: i64,
    count: i64,
    air_year: String,
}

/// 选出与站点集数对应的 TMDB 季。
pub fn pick_seasons(seasons: &[Value], episode_count: i64, season_hint: Option<i64>, year: &str) -> Vec<i64> {
    if episode_count <= 0 {
        return Vec::new();
    }
    let mut parsed: Vec<SeasonInfo> = Vec::new();
    for raw in seasons {
        let Some(map) = raw.as_object() else {
            continue;
        };
        let number = map.get("season_number").and_then(Value::as_i64).unwrap_or(0);
        let count = map.get("episode_count").and_then(Value::as_i64).unwrap_or(0);
        if number <= 0 || count <= 0 {
            continue;
        }
        let air_date = map.get("air_date").and_then(Value::as_str).unwrap_or("");
        let air_year = Regex::new(r"^(19|20)\d{2}")
            .unwrap()
            .find(air_date.trim())
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        parsed.push(SeasonInfo { number, count, air_year });
    }
    parsed.sort_by_key(|s| s.number);
    if parsed.is_empty() {
        return Vec::new();
    }
    if let Some(hint) = season_hint {
        if let Some(pos) = parsed.iter().position(|s| s.number == hint) {
            let hinted = &parsed[pos];
            if episode_count <= hinted.count + 1 {
                return vec![hinted.number];
            }
            let mut total = hinted.count;
            let mut numbers = vec![hinted.number];
            let mut i = pos + 1;
            while i < parsed.len() && numbers.len() < 3 {
                if parsed[i].number != *numbers.last().unwrap() + 1 {
                    break;
                }
                total += parsed[i].count;
                numbers.push(parsed[i].number);
                if total >= episode_count {
                    return numbers;
                }
                i += 1;
            }
        }
    }
    let exact: Vec<&SeasonInfo> = parsed.iter().filter(|s| s.count == episode_count).collect();
    if exact.len() == 1 {
        return vec![exact[0].number];
    }
    if parsed.len() == 1 && episode_count <= parsed[0].count {
        return vec![parsed[0].number];
    }
    let total: i64 = parsed.iter().map(|s| s.count).sum();
    if total == episode_count {
        return parsed.iter().map(|s| s.number).collect();
    }
    if season_hint.is_none() && !year.is_empty() {
        let by_year: Vec<&SeasonInfo> = parsed.iter().filter(|s| s.air_year == year).collect();
        if by_year.len() == 1 {
            return vec![by_year[0].number];
        }
    }
    if exact.len() > 1 {
        return vec![exact.last().unwrap().number];
    }
    if season_hint.is_none() && episode_count <= parsed.last().unwrap().count {
        return vec![parsed.last().unwrap().number];
    }
    Vec::new()
}

fn cn_number(raw: &str) -> Option<i64> {
    const DIGITS: [(&str, i64); 10] = [
        ("零", 0), ("一", 1), ("二", 2), ("三", 3), ("四", 4),
        ("五", 5), ("六", 6), ("七", 7), ("八", 8), ("九", 9),
    ];
    if raw.chars().all(|c| c.is_ascii_digit()) {
        return raw.parse().ok();
    }
    if raw == "两" {
        return Some(2);
    }
    if raw == "十" {
        return Some(10);
    }
    if raw == "百" {
        return Some(100);
    }
    let mut total = 0i64;
    let mut section = 0i64;
    let mut number = 0i64;
    for ch in raw.chars() {
        if let Some((_, d)) = DIGITS.iter().find(|(k, _)| *k == ch.to_string()) {
            number = *d;
            continue;
        }
        match ch {
            '十' => {
                section += (if number == 0 { 1 } else { number }) * 10;
                number = 0;
            }
            '百' => {
                section += (if number == 0 { 1 } else { number }) * 100;
                number = 0;
            }
            _ => return None,
        }
    }
    total = section + number;
    if total > 0 { Some(total) } else { None }
}

fn roman_number(raw: &str) -> Option<i64> {
    let map: std::collections::BTreeMap<char, i64> = [
        ('I', 1), ('V', 5), ('X', 10), ('L', 50), ('C', 100), ('D', 500), ('M', 1000),
    ].into_iter().collect();
    let upper = raw.to_ascii_uppercase();
    let mut total = 0i64;
    let chars: Vec<char> = upper.chars().collect();
    for i in 0..chars.len() {
        let val = *map.get(&chars[i])?;
        let next = chars.get(i + 1).and_then(|c| map.get(c)).copied().unwrap_or(0);
        if next > val {
            total -= val;
        } else {
            total += val;
        }
    }
    if total > 0 { Some(total) } else { None }
}

/// 上游 `ArtworkService.seasonHintOf`：从片名解析季号（中文/英文/序数/罗马/尾续集）。
pub fn season_hint_of(text: &str, trailing_sequel: bool) -> Option<i64> {
    let value = super::artwork_probe_rules::to_half_width(text.trim());
    if value.is_empty() {
        return None;
    }
    let re_zh = regex::Regex::new(r"第\s*([0-9]+|[一二三四五六七八九十百零两]+)\s*[季部]").unwrap();
    if let Some(m) = re_zh.captures(&value) {
        if let Some(n) = cn_number(&m[1]) {
            if n > 0 {
                return Some(n);
            }
        }
    }
    let re_en = regex::Regex::new(r"(?i)(?:season|series)\s*([0-9]{1,2})").unwrap();
    if let Some(m) = re_en.captures(&value) {
        return m[1].parse().ok();
    }
    let re_ord = regex::Regex::new(r"(?i)([0-9]{1,2})(?:st|nd|rd|th)\s+season").unwrap();
    if let Some(m) = re_ord.captures(&value) {
        return m[1].parse().ok();
    }
    let re_short = regex::Regex::new(r"(?i)(?:^|[\s._\-:：])S(?:eason)?\s*([0-9]{1,2})(?:[\s._\-]|$)").unwrap();
    if let Some(m) = re_short.captures(&value) {
        return m[1].parse().ok();
    }
    if !trailing_sequel {
        return None;
    }
    let re_tail = regex::Regex::new(
        r"(?i)[\s：:\-–—_]\s*(?:第\s*)?([2-9]|1[0-9]|II|III|IV|V|VI|VII|VIII|IX|X|2nd|3rd|4th|5th)\s*$",
    ).unwrap();
    let m = re_tail.captures(&value)?;
    let token = &m[1];
    if let Ok(n) = token.parse::<i64>() {
        return Some(n);
    }
    if let Some(digits) = regex::Regex::new(r"^[0-9]+").unwrap().find(token) {
        return digits.as_str().parse().ok();
    }
    roman_number(token)
}

/// 上游 `ArtworkService.episodeTitleCandidates`：剧名 + 去季尾候选，按出现顺序去重。
pub fn episode_title_candidates(raw: &str) -> Vec<String> {
    let mut out = vec![raw.trim().to_string()];
    let stripped = strip_season_suffix(&drama_title(raw), true).trim().to_string();
    if !stripped.is_empty() && !out.contains(&stripped) {
        out.push(stripped);
    }
    out.retain(|x| !x.is_empty());
    out
}

pub fn handle(args: &Value) -> Value {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("");
    let text = args.get("text").and_then(Value::as_str).unwrap_or("");
    match action {
        "cleanMetadataTitle" => json!({ "title": clean_metadata_title(text) }),
        "stripSeasonSuffix" => json!({
            "title": strip_season_suffix(text, args.get("trailingSequel").and_then(Value::as_bool).unwrap_or(false))
        }),
        "dramaTitle" => json!({ "title": drama_title(text) }),
        "seasonHint" => json!({
            "season": season_hint_of(text, args.get("trailingSequel").and_then(Value::as_bool).unwrap_or(false))
        }),
        "episodeTitleCandidates" => json!({ "candidates": episode_title_candidates(text) }),
        "pickSeasons" => {
            let seasons = args.get("seasons").and_then(Value::as_array).cloned().unwrap_or_default();
            let count = args.get("episodeCount").and_then(Value::as_i64).unwrap_or(0);
            let hint = args.get("seasonHint").and_then(Value::as_i64);
            let year = args.get("year").and_then(Value::as_str).unwrap_or("");
            json!({ "seasons": pick_seasons(&seasons, count, hint, year) })
        }
        _ => json!({ "error": "unknown artwork metadata action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_metadata_title() {
        assert_eq!(
            clean_metadata_title("枕边杀局（臻彩）[4K][HDR] 2026 1.2GB.mkv"),
            "枕边杀局"
        );
        assert_eq!(strip_season_suffix("庆余年 第二季", false), "庆余年");
        assert_eq!(strip_season_suffix("Show Season 2", false), "Show");
    }

    #[test]
    fn extracts_drama_title_from_live_noise() {
        assert_eq!(drama_title("20261026【玉置秋】直播全集"), "玉置秋");
        assert_eq!(drama_title("《玉置秋》尺度解析"), "玉置秋");
    }

    #[test]
    fn picks_seasons_by_hint_count_and_year() {
        let seasons = json!([
            {"season_number": 1, "episode_count": 12, "air_date": "2023-01-01"},
            {"season_number": 2, "episode_count": 12, "air_date": "2024-01-01"}
        ]);
        let arr = seasons.as_array().unwrap();
        assert_eq!(pick_seasons(arr, 24, Some(1), ""), vec![1, 2]);
        assert_eq!(pick_seasons(arr, 12, None, "2024"), vec![2]);
        assert_eq!(pick_seasons(arr, 12, None, ""), vec![2]);
        assert!(pick_seasons(arr, 100, None, "").is_empty());
    }

    #[test]
    fn season_hint_and_episode_title_candidates() {
        assert_eq!(season_hint_of("庆余年 第二季", false), Some(2));
        assert_eq!(season_hint_of("Show Season 3", false), Some(3));
        assert_eq!(season_hint_of("Show S2", false), Some(2));
        assert_eq!(season_hint_of("Show IV", true), Some(4));
        assert_eq!(season_hint_of("Show", true), None);
        let c = episode_title_candidates("庆余年 第二季");
        assert!(c.contains(&"庆余年".to_string()));
        assert!(c.len() >= 2);
    }
}
