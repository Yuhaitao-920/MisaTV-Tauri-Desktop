//! 对齐上游 `lib/services/discover/discover_models.dart` +
//! `lib/services/discover/discover_service.dart` 的纯决策：
//! `parseDoubanVocab` / `discoverYearValues` / `yearTagRange` /
//! `looksLikeCastName` / `castNameFromToken` / `normalizeDoubanTitle`。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Map, Value};

pub const ALL_TAG: &str = "全部";

pub const MOVIE_GENRES: &[&str] = &[
    "喜剧", "爱情", "动作", "科幻", "动画", "悬疑", "犯罪", "惊悚", "冒险", "音乐", "历史",
    "奇幻", "恐怖", "战争", "传记", "歌舞", "武侠", "灾难", "西部", "纪录片", "短片",
];

pub const MOVIE_REGIONS: &[&str] = &[
    "华语", "欧美", "韩国", "日本", "中国大陆", "美国", "中国香港", "中国台湾", "英国", "法国",
    "德国", "意大利", "西班牙", "印度", "泰国", "俄罗斯", "加拿大", "澳大利亚", "爱尔兰",
    "瑞典", "巴西", "丹麦",
];

pub const TV_REGIONS: &[&str] = &[
    "华语", "欧美", "国外", "韩国", "日本", "中国大陆", "中国香港", "美国", "英国", "泰国",
    "中国台湾", "意大利", "法国", "德国", "西班牙", "俄罗斯", "瑞典", "巴西", "丹麦", "印度",
    "加拿大", "爱尔兰",
];

pub const TV_SUBTYPES: &[&str] = &[
    "美剧", "英剧", "韩剧", "日剧", "国产剧", "港剧", "日本动画", "纪录片",
];

pub const DOUBAN_SORTS: &[(&str, &str)] = &[
    ("T", "综合排序"),
    ("U", "近期热度"),
    ("R", "按时间"),
    ("S", "高分优先"),
];

static NON_CAST_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"导演|编剧|监制|出品|制片|主演|演员|饰|配音|原著|改编|摄影|美术|剪辑|特效|统筹|策划|嘉宾|主持|友情|特别|联合|执行|总导演").unwrap()
});
static LEAD_ROLE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^主演\s*[:：]?\s*").unwrap());
static ROLE_TAIL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[（(：:\s]+$").unwrap());
static NORMALIZE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\s\p{P}\p{S}]").unwrap());
static YEAR4_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{4}$").unwrap());
static DECADE4_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(\d{4})年代$").unwrap());
static DECADE2_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(\d{2})年代$").unwrap());

pub fn discover_year_values(now_year: i32) -> Vec<String> {
    let mut out = vec![ALL_TAG.to_string()];
    for i in 0..12 {
        out.push((now_year - i).to_string());
    }
    out.extend(["2010年代", "2000年代", "90年代", "80年代", "更早"].map(str::to_string));
    out
}

/// 年代 tag → 年份区间；`全部` / 非法值返回 `None`。
pub fn year_tag_range(tag: &str) -> Option<(i32, i32)> {
    let v = tag.trim();
    if v.is_empty() || v == ALL_TAG {
        return None;
    }
    if YEAR4_RE.is_match(v) {
        let y = v.parse::<i32>().ok()?;
        return Some((y, y));
    }
    if let Some(caps) = DECADE4_RE.captures(v) {
        let y = caps[1].parse::<i32>().ok()?;
        return Some((y, y + 9));
    }
    if let Some(caps) = DECADE2_RE.captures(v) {
        let y = caps[1].parse::<i32>().ok()?;
        let base = if y >= 30 { 1900 + y } else { 2000 + y };
        return Some((base, base + 9));
    }
    if v == "更早" {
        return Some((0, 1979));
    }
    None
}

fn pick_vocab_list(map: &Map<String, Value>, type_name: &str) -> Vec<String> {
    let Some(cats) = map.get("recommend_categories").and_then(Value::as_array) else {
        return Vec::new();
    };
    for c in cats {
        let Some(obj) = c.as_object() else {
            continue;
        };
        if obj.get("type").and_then(Value::as_str).unwrap_or("") != type_name {
            continue;
        }
        let Some(data) = obj.get("data").and_then(Value::as_array) else {
            return Vec::new();
        };
        return data
            .iter()
            .filter_map(|d| d.get("text").and_then(Value::as_str))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "类型")
            .collect();
    }
    Vec::new()
}

fn merge_all<S: AsRef<str>>(list: impl IntoIterator<Item = S>) -> Vec<String> {
    let mut out = vec![ALL_TAG.to_string()];
    for v in list {
        let s = v.as_ref();
        if s == ALL_TAG || out.iter().any(|x| x == s) {
            continue;
        }
        out.push(s.to_string());
    }
    out
}

pub fn parse_douban_vocab(raw: Option<&Value>, media_type: &str, now_year: i32) -> Value {
    let map = raw.and_then(Value::as_object);
    let genres = map.map(|m| pick_vocab_list(m, "类型")).unwrap_or_default();
    let regions = map.map(|m| pick_vocab_list(m, "地区")).unwrap_or_default();

    let mut dimensions = Vec::new();
    if media_type == "movie" {
        dimensions.push(json!({
            "key": "类型", "label": "类型",
            "values": merge_all(if genres.is_empty() { MOVIE_GENRES.iter().map(|s| s.to_string()).collect::<Vec<_>>() } else { genres.clone() }),
        }));
    } else {
        let mut tv_values = vec![ALL_TAG.to_string()];
        tv_values.extend(TV_SUBTYPES.iter().map(|s| s.to_string()));
        dimensions.push(json!({ "key": "类型", "label": "类型", "values": tv_values }));
    }
    dimensions.push(json!({
        "key": "地区", "label": "地区",
        "values": merge_all(if regions.is_empty() {
            (if media_type == "movie" { MOVIE_REGIONS } else { TV_REGIONS }).iter().map(|s| s.to_string()).collect::<Vec<_>>()
        } else { regions.clone() }),
    }));
    dimensions.push(json!({
        "key": "年代", "label": "年代", "values": discover_year_values(now_year),
    }));

    let mut sorts = Vec::new();
    let mut default_sort = String::new();
    if let Some(raw_sorts) = map.and_then(|m| m.get("sorts")).and_then(Value::as_array) {
        for s in raw_sorts {
            let Some(obj) = s.as_object() else { continue };
            let id = obj.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let label = obj.get("text").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if id.is_empty() || label.is_empty() {
                continue;
            }
            if default_sort.is_empty() && obj.get("checked").and_then(Value::as_bool) == Some(true) {
                default_sort = id.clone();
            }
            sorts.push(json!({ "id": id, "label": label }));
        }
    }
    if sorts.is_empty() {
        sorts = DOUBAN_SORTS.iter().map(|(id, label)| json!({ "id": id, "label": label })).collect();
    }
    if default_sort.is_empty() {
        default_sort = sorts[0]["id"].as_str().unwrap_or("T").to_string();
    }
    json!({ "dimensions": dimensions, "sorts": sorts, "defaultSort": default_sort })
}

pub fn normalize_douban_title(value: &str) -> String {
    NORMALIZE_RE.replace_all(value.to_lowercase().as_str(), "").into_owned()
}

pub fn looks_like_cast_name(raw: &str) -> bool {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > 20 {
        return false;
    }
    if name.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    !NON_CAST_RE.is_match(name)
}

/// `孟子义(饰暮晚摇)` → `孟子义`；`导演 张三` / `饰 王响` → `None`。
pub fn cast_name_from_token(raw: &str) -> Option<String> {
    let mut name = raw.trim().to_string();
    if name.is_empty() {
        return None;
    }
    if let Some(idx) = name.find('饰') {
        if idx == 0 {
            return None;
        }
        let head = name[..idx].to_string();
        name = ROLE_TAIL_RE.replace_all(head.trim(), "").into_owned();
    }
    name = LEAD_ROLE_RE.replace_all(name.trim(), "").into_owned();
    name = name.trim().to_string();
    if looks_like_cast_name(&name) {
        Some(name)
    } else {
        None
    }
}

pub fn handle(args: &Value) -> Value {
    match args.get("action").and_then(Value::as_str).unwrap_or("vocab") {
        "years" => json!({ "values": discover_year_values(args.get("nowYear").and_then(Value::as_i64).unwrap_or(2026) as i32) }),
        "yearRange" => match year_tag_range(args.get("tag").and_then(Value::as_str).unwrap_or("")) {
            Some((from, to)) => json!({ "from": from, "to": to }),
            None => Value::Null,
        },
        "normalizeTitle" => json!({ "title": normalize_douban_title(args.get("title").and_then(Value::as_str).unwrap_or("")) }),
        "castName" => json!({ "name": cast_name_from_token(args.get("token").and_then(Value::as_str).unwrap_or("")) }),
        "looksLikeCast" => json!({ "ok": looks_like_cast_name(args.get("name").and_then(Value::as_str).unwrap_or("")) }),
        _ => parse_douban_vocab(
            args.get("raw"),
            args.get("mediaType").and_then(Value::as_str).unwrap_or("movie"),
            args.get("nowYear").and_then(Value::as_i64).unwrap_or(2026) as i32,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_tag_range_handles_all_forms() {
        assert_eq!(year_tag_range("全部"), None);
        assert_eq!(year_tag_range("2024"), Some((2024, 2024)));
        assert_eq!(year_tag_range("2010年代"), Some((2010, 2019)));
        assert_eq!(year_tag_range("90年代"), Some((1990, 1999)));
        assert_eq!(year_tag_range("更早"), Some((0, 1979)));
    }

    #[test]
    fn parses_online_vocab_and_falls_back_to_builtin() {
        let raw = json!({
            "recommend_categories": [
                {"type": "类型", "data": [{"text": "类型"}, {"text": "悬疑"}, {"text": "喜剧"}]},
                {"type": "地区", "data": [{"text": "日本"}]}
            ],
            "sorts": [{"name": "S", "text": "高分优先", "checked": true}]
        });
        let v = parse_douban_vocab(Some(&raw), "movie", 2026);
        assert_eq!(v["dimensions"][0]["values"], json!(["全部", "悬疑", "喜剧"]));
        assert_eq!(v["dimensions"][1]["values"], json!(["全部", "日本"]));
        assert_eq!(v["defaultSort"], "S");
        let fallback = parse_douban_vocab(None, "tv", 2026);
        assert_eq!(fallback["dimensions"][0]["values"][1], "美剧");
    }

    #[test]
    fn cast_name_extraction_is_conservative() {
        assert_eq!(cast_name_from_token("孟子义(饰暮晚摇)").as_deref(), Some("孟子义"));
        assert_eq!(cast_name_from_token("主演：张三").as_deref(), Some("张三"));
        assert_eq!(cast_name_from_token("导演 张三"), None);
        assert_eq!(cast_name_from_token("饰 王响"), None);
        assert_eq!(cast_name_from_token("12345"), None);
    }
}
