//! 明确目标集解析（对齐上游 `services/player/episode_target.dart`）。
//!
//! - 只按精确名称或可信季+集号定位，特别篇/未知集号/跨季同名不退回数组下标；
//! - 统一 token 与下载身份共用 `download_identity::canonical_episode_token`，
//!   单部电影/正片统一使用 `K_MOVIE_EPISODE_TOKEN`（`S-E1`），避免续播与下载各用一套；
//! - 日期型综艺用 `D20261218`，特别篇用 `SP<n>:<season|->`。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

use super::download_identity::{canonical_episode_token, is_trusted_episode_token, K_MOVIE_EPISODE_TOKEN};

static DATE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?:^|\D)((?:19|20)\d{2})[-.年/](1[0-2]|0?[1-9])[-.月/]([12]\d|3[01]|0?[1-9])").unwrap()
});
static DATE_COMPACT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?:^|\D)((?:19|20)\d{2})(0[1-9]|1[0-2])(0[1-9]|[12]\d|3[01])(?:[^\d]|$)").unwrap());
static SPECIAL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:SP|OVA|OAD|特别篇|番外篇?|彩蛋|花絮|前传)\s*0*(\d{1,3})?").unwrap()
});
static SEASON_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:\bS(?:EASON)?\s*0*(\d{1,2})(?:[Ee]|[^\d]|$)|第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*[季部])").unwrap()
});
static EP_CODE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(?:S\s*\d{1,2}\s*)?E(?:P)?\s*0*(\d{1,4})\b").unwrap()
});
static EP_CN_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*[集话話期回]").unwrap()
});
static EP_TRAIL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:^|[^\p{L}\p{N}])0*(\d{1,4})\s*[集话話期](?:[^\p{L}\p{N}]|$)").unwrap()
});

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn parse_cn_number(raw: &str) -> Option<i64> {
    if raw.is_empty() {
        return None;
    }
    if let Ok(n) = raw.parse::<i64>() {
        return Some(n);
    }
    let digits = [('零', 0), ('〇', 0), ('一', 1), ('二', 2), ('两', 2), ('兩', 2),
        ('三', 3), ('四', 4), ('五', 5), ('六', 6), ('七', 7), ('八', 8), ('九', 9)];
    let chars: Vec<char> = raw.chars().collect();
    if let Some(&last) = chars.last() {
        if last == '十' {
            let tens = if chars.len() > 1 {
                digits.iter().find(|(c, _)| *c == chars[0]).map(|(_, v)| *v).unwrap_or(1)
            } else { 1 };
            return Some(tens * 10);
        }
        if last == '百' {
            let hundreds = if chars.len() > 1 {
                digits.iter().find(|(c, _)| *c == chars[0]).map(|(_, v)| *v).unwrap_or(1)
            } else { 1 };
            return Some(hundreds * 100);
        }
    }
    let mut total = 0i64;
    let mut cur = 0i64;
    for &c in &chars {
        match c {
            '十' => { total += if cur == 0 { 1 } else { cur } * 10; cur = 0; }
            '百' => { total += if cur == 0 { 1 } else { cur } * 100; cur = 0; }
            '零' | '〇' => { cur = 0; }
            _ => {
                if let Some((_, v)) = digits.iter().find(|(d, _)| *d == c) {
                    cur = *v;
                }
            }
        }
    }
    let val = total + cur;
    if val > 0 { Some(val) } else { None }
}

#[derive(Debug, Default)]
struct NameInfo {
    season: Option<i64>,
    episode: Option<i64>,
    date_ordinal: Option<String>,
    is_special: bool,
}

fn parse_name(name: &str) -> NameInfo {
    let mut info = NameInfo::default();
    if DATE_RE.captures(name).is_some() {
        let c = DATE_RE.captures(name).unwrap();
        info.date_ordinal = Some(format!("{}{:02}{:02}", &c[1], c[2].parse::<i64>().unwrap_or(0), c[3].parse::<i64>().unwrap_or(0)));
        return info;
    }
    if let Some(c) = DATE_COMPACT_RE.captures(name) {
        // 紧凑日期 `20261218` 必须取年+月+日三段，不能只取年份。
        info.date_ordinal = Some(format!("{}{}{}", &c[1], &c[2], &c[3]));
        return info;
    }
    if let Some(c) = SPECIAL_RE.captures(name) {
        info.is_special = true;
        info.episode = c.get(1).and_then(|m| m.as_str().parse::<i64>().ok());
    }
    if let Some(c) = SEASON_RE.captures(name) {
        info.season = c.get(1).map(|m| m.as_str().parse::<i64>().unwrap_or(0))
            .or_else(|| c.get(2).and_then(|m| parse_cn_number(m.as_str())));
    }
    if let Some(c) = EP_CODE_RE.captures(name) {
        info.episode = c[1].parse::<i64>().ok();
        return info;
    }
    if let Some(c) = EP_CN_RE.captures(name) {
        info.episode = parse_cn_number(&c[1]);
        return info;
    }
    if let Some(c) = EP_TRAIL_RE.captures(name) {
        info.episode = c[1].parse::<i64>().ok();
    }
    info
}

/// 从显示名生成统一 token；未知返回空串，绝不用数组下标。
pub fn canonical_episode_token_for_name(name: &str, single_video: bool) -> String {
    let info = parse_name(name);
    if let Some(date) = info.date_ordinal {
        return format!("D{date}");
    }
    if info.is_special {
        return format!("SP{}:{}", info.episode.unwrap_or(0), info.season.map(|s| s.to_string()).unwrap_or_else(|| "-".into()));
    }
    if let Some(ep) = info.episode {
        return match info.season {
            Some(s) => format!("S{s}E{ep}"),
            None => format!("S-E{ep}"),
        };
    }
    let t = name.trim();
    if single_video || t.is_empty() || t == "正片" {
        K_MOVIE_EPISODE_TOKEN.to_string()
    } else {
        String::new()
    }
}

/// 精确名称优先 → 可信季+集号 → 仅按集号；找不到返回 None。
pub fn resolve_episode_index_for_target(
    episodes: &[Value],
    name: &str,
    number: Option<i64>,
) -> Option<usize> {
    let wanted_name = name.trim();
    if wanted_name.is_empty() && number.is_none() {
        return None;
    }
    if !wanted_name.is_empty() {
        for (i, ep) in episodes.iter().enumerate() {
            if s(ep, "name").trim() == wanted_name {
                return Some(i);
            }
        }
        let wanted = parse_name(wanted_name);
        if let Some(want_ep) = wanted.episode {
            for (i, ep) in episodes.iter().enumerate() {
                let got = parse_name(s(ep, "name"));
                if got.episode == Some(want_ep) && got.season == wanted.season {
                    return Some(i);
                }
            }
        }
    }
    if let Some(num) = number {
        for (i, ep) in episodes.iter().enumerate() {
            if parse_name(s(ep, "name")).episode == Some(num) {
                return Some(i);
            }
        }
    }
    None
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "canonicalToken" => {
            let raw = s(q, "token");
            let token = if is_trusted_episode_token(raw) {
                canonical_episode_token(raw)
            } else {
                String::new()
            };
            json!({ "token": token })
        }
        "canonicalTokenForName" => json!({
            "token": canonical_episode_token_for_name(s(q, "name"), q.get("singleVideo").and_then(Value::as_bool).unwrap_or(false))
        }),
        "resolveIndex" => {
            let episodes = q.get("episodes").and_then(Value::as_array).cloned().unwrap_or_default();
            let number = q.get("number").and_then(Value::as_i64);
            let idx = resolve_episode_index_for_target(&episodes, s(q, "name"), number);
            json!({ "index": idx })
        }
        _ => json!({ "error": "unknown episode_target action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn token_for_date_special_movie_and_season() {
        assert_eq!(canonical_episode_token_for_name("2024-05-10期", false), "D20240510");
        assert_eq!(canonical_episode_token_for_name("SP02", false), "SP2:-");
        assert_eq!(canonical_episode_token_for_name("S02E05", false), "S2E5");
        assert_eq!(canonical_episode_token_for_name("第05集", false), "S-E5");
        assert_eq!(canonical_episode_token_for_name("正片", true), "S-E1");
        assert_eq!(canonical_episode_token_for_name("未知名", false), "");
    }

    #[test]
    fn resolve_target_never_falls_back_to_index() {
        let eps = json!([{"name": "第1集"}, {"name": "第2集"}, {"name": "SP1"}]);
        let arr = eps.as_array().unwrap();
        assert_eq!(resolve_episode_index_for_target(arr, "第2集", None), Some(1));
        assert_eq!(resolve_episode_index_for_target(arr, "第9集", None), None);
        assert_eq!(resolve_episode_index_for_target(arr, "", Some(2)), Some(1));
    }

    #[test]
    fn chinese_numerals() {
        assert_eq!(parse_cn_number("十二"), Some(12));
        assert_eq!(parse_cn_number("二十三"), Some(23));
        assert_eq!(parse_cn_number("5"), Some(5));
    }
}
