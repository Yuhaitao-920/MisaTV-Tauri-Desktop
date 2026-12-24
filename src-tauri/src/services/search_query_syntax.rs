//! 对齐上游 `lib/services/matching/search_query.dart` 结构化搜索语法。
//!
//! `year:2024` / `year:2020-2024` / `type:电影,电视剧` / `area:大陆` / `-广告`。
//! 中英文冒号都认，字段名大小写不敏感；未识别的 `xxx:yyy` 原样留在关键词里。
//! 缺失元数据（year/type/area 为空）一律放行，只淘汰「明确不匹配」的条目。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

static YEAR_SINGLE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(\d{4})$").unwrap());
static YEAR_RANGE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^(\d{4})\s*(?:-|\.\.|~|～|至|到)\s*(\d{4})$").unwrap());
static YEAR_OPEN_MIN: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^(\d{4})\s*(?:\.\.|~|至|到)\s*$").unwrap());
static YEAR_OPEN_MAX: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^(?:\.\.|~|至|到)\s*(\d{4})$").unwrap());
static YEAR_IN_TEXT: Lazy<Regex> = Lazy::new(|| Regex::new(r"\d{4}").unwrap());

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchQuery {
    pub raw: String,
    pub keyword: String,
    pub year: Option<i32>,
    pub year_min: Option<i32>,
    pub year_max: Option<i32>,
    pub types: Vec<String>,
    pub areas: Vec<String>,
    pub excludes: Vec<String>,
}

impl SearchQuery {
    pub fn is_empty(&self) -> bool {
        self.keyword.is_empty()
    }

    pub fn has_filters(&self) -> bool {
        self.year.is_some()
            || self.year_min.is_some()
            || self.year_max.is_some()
            || !self.types.is_empty()
            || !self.areas.is_empty()
            || !self.excludes.is_empty()
    }

    pub fn filter_summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(y) = self.year {
            parts.push(y.to_string());
        } else if self.year_min.is_some() || self.year_max.is_some() {
            parts.push(format!(
                "{}–{}",
                self.year_min.map(|v| v.to_string()).unwrap_or_default(),
                self.year_max.map(|v| v.to_string()).unwrap_or_default()
            ));
        }
        if !self.types.is_empty() {
            parts.push(self.types.join("/"));
        }
        if !self.areas.is_empty() {
            parts.push(self.areas.join("/"));
        }
        if !self.excludes.is_empty() {
            let ex: Vec<String> = self.excludes.iter().map(|e| format!("-{e}")).collect();
            parts.push(format!("排除 {}", ex.join(" ")));
        }
        parts.join(" · ")
    }

    pub fn accepts(&self, name: &str, year: &str, kind: &str, area: &str) -> bool {
        let lower_name = name.to_ascii_lowercase();
        for word in &self.excludes {
            if lower_name.contains(word.as_str()) {
                return false;
            }
        }
        let item_year = YEAR_IN_TEXT.find(year).and_then(|m| m.as_str().parse::<i32>().ok());
        if let Some(exact) = self.year {
            if let Some(y) = item_year {
                if y != exact {
                    return false;
                }
            }
        } else if let (Some(min), Some(max)) = (self.year_min, self.year_max) {
            if let Some(y) = item_year {
                if y < min || y > max {
                    return false;
                }
            }
        } else if let Some(min) = self.year_min {
            if let Some(y) = item_year {
                if y < min {
                    return false;
                }
            }
        } else if let Some(max) = self.year_max {
            if let Some(y) = item_year {
                if y > max {
                    return false;
                }
            }
        }
        if !self.types.is_empty() && !kind.trim().is_empty() {
            let haystack = kind.to_ascii_lowercase();
            if !self.types.iter().any(|t| haystack.contains(t.as_str())) {
                return false;
            }
        }
        if !self.areas.is_empty() && !area.trim().is_empty() {
            let haystack = area.to_ascii_lowercase();
            if !self.areas.iter().any(|a| haystack.contains(a.as_str())) {
                return false;
            }
        }
        true
    }

    pub fn to_json(&self) -> Value {
        json!({
            "raw": self.raw,
            "keyword": self.keyword,
            "year": self.year,
            "yearMin": self.year_min,
            "yearMax": self.year_max,
            "types": self.types,
            "areas": self.areas,
            "excludes": self.excludes,
            "isEmpty": self.is_empty(),
            "hasFilters": self.has_filters(),
            "filterSummary": self.filter_summary(),
        })
    }
}

fn field_alias(name: &str) -> Option<&'static str> {
    match name.to_ascii_lowercase().as_str() {
        "year" | "年份" => Some("year"),
        "type" | "类型" => Some("type"),
        "area" | "地区" => Some("area"),
        _ => None,
    }
}

fn field_separator_index(token: &str) -> Option<usize> {
    let half = token.find(':');
    let full = token.find('：');
    let index = match (half, full) {
        (Some(h), Some(f)) => Some(h.min(f)),
        (Some(h), None) => Some(h),
        (None, Some(f)) => Some(f),
        (None, None) => None,
    }?;
    if index == 0 {
        return None;
    }
    field_alias(&token[..index])?;
    Some(index)
}

fn parse_year(value: &str) -> Option<(Option<i32>, Option<i32>, Option<i32>)> {
    if let Some(caps) = YEAR_SINGLE.captures(value) {
        return Some((caps[1].parse::<i32>().ok(), None, None));
    }
    if let Some(caps) = YEAR_RANGE.captures(value) {
        let mut a = caps[1].parse::<i32>().ok()?;
        let mut b = caps[2].parse::<i32>().ok()?;
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        return Some((None, Some(a), Some(b)));
    }
    if let Some(caps) = YEAR_OPEN_MIN.captures(value) {
        return Some((None, caps[1].parse::<i32>().ok(), None));
    }
    if let Some(caps) = YEAR_OPEN_MAX.captures(value) {
        return Some((None, None, caps[1].parse::<i32>().ok()));
    }
    None
}

fn split_multi(value: &str) -> Vec<String> {
    value
        .split(|c: char| matches!(c, ',' | '/' | '、' | '|'))
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn parse_search_query(raw: &str) -> SearchQuery {
    let input = raw.trim();
    if input.is_empty() {
        return SearchQuery::default();
    }
    let mut q = SearchQuery {
        raw: input.to_string(),
        ..Default::default()
    };
    for token in input.split_whitespace() {
        if token.len() > 1 && token.starts_with('-') && !token.starts_with("--") {
            let word = token[1..].trim().to_ascii_lowercase();
            if !word.is_empty() {
                q.excludes.push(word);
            }
            continue;
        }
        if let Some(sep) = field_separator_index(token) {
            let field = field_alias(&token[..sep]).unwrap();
            let sep_len = token[sep..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            let value = token[sep + sep_len..].trim();
            if !value.is_empty() {
                match field {
                    "year" => {
                        if let Some((exact, min, max)) = parse_year(value) {
                            q.year = exact;
                            q.year_min = min;
                            q.year_max = max;
                            continue;
                        }
                    }
                    "type" => {
                        q.types.extend(split_multi(value));
                        continue;
                    }
                    "area" => {
                        q.areas.extend(split_multi(value));
                        continue;
                    }
                    _ => {}
                }
            }
        }
        q.keyword.push_str(token);
        q.keyword.push(' ');
    }
    q.keyword = q.keyword.trim().to_string();
    q
}

pub fn handle(args: &Value) -> Value {
    let raw = args.get("input").and_then(Value::as_str).unwrap_or("");
    let q = parse_search_query(raw);
    if args.get("action").and_then(Value::as_str) == Some("accepts") {
        let item = args.get("item").cloned().unwrap_or(json!({}));
        let accepted = q.accepts(
            item.get("name").and_then(Value::as_str).unwrap_or(""),
            item.get("year").and_then(Value::as_str).unwrap_or(""),
            item.get("type").and_then(Value::as_str).unwrap_or(""),
            item.get("area").and_then(Value::as_str).unwrap_or(""),
        );
        return json!({ "accepted": accepted, "query": q.to_json() });
    }
    q.to_json()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_structured_query_and_keeps_unknown_colon() {
        let q = parse_search_query("奥德赛 year:2020-2024 type:电影,纪录片 -预告 https://a.example/x");
        assert_eq!(q.keyword, "奥德赛 https://a.example/x");
        assert_eq!(q.year_min, Some(2020));
        assert_eq!(q.year_max, Some(2024));
        assert_eq!(q.types, vec!["电影", "纪录片"]);
        assert_eq!(q.excludes, vec!["预告"]);
        assert!(q.has_filters());
    }

    #[test]
    fn accepts_missing_metadata_and_rejects_conflicts() {
        let q = parse_search_query("year:2024 type:电影 -广告");
        assert!(!q.accepts("奥德赛 广告", "", "", ""));
        assert!(q.accepts("奥德赛", "", "", ""));
        assert!(q.accepts("奥德赛", "2024", "电影", ""));
        assert!(!q.accepts("奥德赛", "2020", "电影", ""));
        assert!(!q.accepts("奥德赛", "", "电视剧", ""));
    }

    #[test]
    fn reversed_year_range_is_tolerated() {
        let q = parse_search_query("片名 年份：2024至2020");
        assert_eq!(q.year_min, Some(2020));
        assert_eq!(q.year_max, Some(2024));
    }
}
