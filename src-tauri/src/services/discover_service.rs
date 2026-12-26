//! 对齐上游 `services/discover/discover_service.dart` + `discover_models.dart`：
//! 豆瓣探索 URL、探索/榜单条目解析、演职员归一与合并、标题清洗。
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn build_explore_url(media_type: &str, query: &Value) -> String {
    let tags: Vec<String> = query
        .get("tags")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .map(str::trim)
                .filter(|t| !t.is_empty() && *t != "全部")
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let count = query.get("count").and_then(Value::as_i64).unwrap_or(20).clamp(1, 50);
    let start = query.get("start").and_then(Value::as_i64).unwrap_or(0).clamp(0, 500);
    let sort = s(query, "sort").trim().to_string();
    let mut params = vec![
        format!("start={start}"),
        format!("count={count}"),
        format!("tags={}", percent_encode(&tags.join(","))),
    ];
    if !sort.is_empty() {
        params.push(format!("sort={}", percent_encode(&sort)));
    }
    format!("https://m.douban.com/rexxar/api/v2/{media_type}/recommend?{}", params.join("&"))
}

pub fn year_from_card_subtitle(subtitle: &str) -> Option<i64> {
    let re = regex::Regex::new(r"(19|20)\d{2}").unwrap();
    re.find(subtitle).and_then(|m| m.as_str().parse::<i64>().ok())
}

fn is_http_url(u: &str) -> bool {
    let lower = u.to_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

pub fn parse_douban_explore_items(root: &Value, media_type: &str) -> Vec<Value> {
    let Some(items) = root.get("items").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in items {
        if s(raw, "type") != media_type {
            continue;
        }
        let title = s(raw, "title").trim().to_string();
        let id = s(raw, "id").trim().to_string();
        let pic = raw.get("pic").unwrap_or(&Value::Null);
        let mut cover = if pic.is_object() {
            let large = s(pic, "large").to_string();
            if large.is_empty() { s(pic, "normal").to_string() } else { large.to_string() }
        } else {
            String::new()
        };
        if cover.trim().is_empty() {
            cover = s(raw, "cover_url").trim().to_string();
        }
        cover = cover.trim().to_string();
        if title.is_empty() || !is_http_url(&cover) {
            continue;
        }
        if !id.is_empty() && !seen.insert(id.clone()) {
            continue;
        }
        out.push(json!({
            "title": title,
            "year": year_from_card_subtitle(s(raw, "card_subtitle")),
            "poster": cover,
            "mediaType": media_type,
            "doubanId": if is_digits(&id) { id } else { String::new() },
        }));
    }
    out
}

pub fn parse_douban_collection_items(root: &Value, media_type: &str) -> Vec<Value> {
    let list = root
        .get("subject_collection_items")
        .or_else(|| root.get("items"))
        .and_then(Value::as_array);
    let Some(list) = list else { return Vec::new() };
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in list {
        let r#type = s(raw, "type");
        if !r#type.is_empty() && r#type != media_type {
            continue;
        }
        let title = s(raw, "title").trim().to_string();
        if title.is_empty() {
            continue;
        }
        let id = s(raw, "id").trim().to_string();
        if !seen.insert(if id.is_empty() { title.clone() } else { id.clone() }) {
            continue;
        }
        let pic = raw.get("pic").unwrap_or(&Value::Null);
        let mut cover = if pic.is_object() {
            let large = s(pic, "large").to_string();
            if large.is_empty() { s(pic, "normal").to_string() } else { large.to_string() }
        } else {
            String::new()
        };
        if cover.trim().is_empty() {
            let c = raw.get("cover").unwrap_or(&Value::Null);
            cover = if c.is_object() { s(c, "url").to_string() } else { s(raw, "cover_url").to_string() };
        }
        cover = cover.trim().to_string();
        let re = regex::Regex::new(r"(19|20)\d{2}").unwrap();
        let year = re.find(s(raw, "year"))
            .or_else(|| re.find(s(raw, "card_subtitle")))
            .and_then(|m| m.as_str().parse::<i64>().ok());
        out.push(json!({
            "title": title,
            "year": year,
            "poster": if is_http_url(&cover) { cover } else { String::new() },
            "mediaType": media_type,
            "doubanId": if is_digits(&id) { id } else { String::new() },
        }));
    }
    out
}

pub fn clean_douban_search_title(raw: &str) -> String {
    let mut t = raw.replace(['\u{200e}', '\u{200f}', '\u{200b}'], "").trim().to_string();
    let re = regex::Regex::new(r"\s*\(\s*(?:19|20)\d{2}\s*\)\s*$").unwrap();
    t = re.replace(&t, "").into_owned();
    t.trim().to_string()
}

pub fn douban_match_title(raw: &str) -> String {
    let mut t = clean_douban_search_title(raw);
    let re_season = regex::Regex::new(r"(?i)\s*(?:season|series)\s*[0-9]{1,2}\s*$").unwrap();
    let re_s = regex::Regex::new(r"(?i)\s*S[0-9]{1,2}\s*$").unwrap();
    let re_cn = regex::Regex::new(r"\s*第\s*[0-9一二三四五六七八九十两]+\s*[季部]\s*$").unwrap();
    t = re_cn.replace(&t, "").into_owned();
    t = re_season.replace(&t, "").into_owned();
    t = re_s.replace(&t, "").into_owned();
    t.trim().to_string()
}

pub fn large_douban_poster(raw: &str) -> String {
    let url = raw.trim();
    let re = regex::Regex::new(r"/view/photo/[^/]+/public/(p\d+\.jpg)").unwrap();
    match re.captures(url) {
        Some(c) => format!("https://img3.doubanio.com/view/photo/l/public/{}", &c[1]),
        None => url.to_string(),
    }
}

pub fn one_line_text(raw: &str, max_chars: usize) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars: Vec<char> = collapsed.chars().collect();
    if chars.len() <= max_chars {
        collapsed
    } else {
        chars[..max_chars].iter().collect()
    }
}

pub fn parse_douban_credits(root: &Value) -> Vec<Value> {
    let rows = root
        .get("actors")
        .or_else(|| root.get("items"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in rows {
        let name = s(&raw, "name").trim().to_string();
        if name.is_empty() || !seen.insert(name.clone()) {
            continue;
        }
        let avatar_obj = raw.get("avatar").unwrap_or(&Value::Null);
        let avatar = if avatar_obj.is_object() {
            let large = s(avatar_obj, "large");
            if large.is_empty() { s(avatar_obj, "normal") } else { large }
                .trim().to_string()
        } else {
            avatar_obj.as_str().unwrap_or("").trim().to_string()
        };
        let simple = s(&raw, "simple_character").trim().to_string();
        let character = s(&raw, "character").trim().to_string();
        let mut role = if !simple.is_empty() { simple } else { character };
        if !role.is_empty() && !role.starts_with('饰') {
            let re = regex::Regex::new(r"饰\s*([^)）]+)").unwrap();
            if let Some(c) = re.captures(&role) {
                role = format!("饰 {}", c[1].trim());
            }
        }
        let roles: Vec<String> = raw.get("roles")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::trim).map(str::to_string)).collect())
            .unwrap_or_default();
        let mut category = s(&raw, "category").trim().to_string();
        if category.is_empty() && roles.iter().any(|r| r == "演员") {
            category = "演员".into();
        }
        out.push(json!({ "name": name, "avatar": avatar, "role": role, "category": category }));
    }
    out
}

/// 名单顺序优先，豆瓣演员表非空时丢弃名单里对不上的条目（常混入导演/编剧）。
pub fn merge_douban_cast(actors: &[String], credits: &[Value]) -> Vec<Value> {
    let mut by_name = std::collections::BTreeMap::<String, Value>::new();
    for c in credits {
        by_name.entry(s(c, "name").to_string()).or_insert_with(|| c.clone());
    }
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in actors {
        let name = raw.trim().to_string();
        if !super::discover_vocab::looks_like_cast_name(&name) || !seen.insert(name.clone()) {
            continue;
        }
        match by_name.get(&name) {
            Some(m) => out.push(m.clone()),
            None if credits.is_empty() => out.push(json!({ "name": name, "avatar": "", "role": "", "category": "" })),
            None => {}
        }
    }
    if out.is_empty() && !credits.is_empty() {
        for c in credits {
            let name = s(c, "name");
            let actor = s(c, "category") == "演员" || s(c, "role").starts_with("饰");
            if actor && seen.insert(name.to_string()) {
                out.push(c.clone());
            }
        }
    }
    out
}

fn names_of(value: Option<&Value>) -> Vec<String> {
    let Some(Value::Array(list)) = value else { return Vec::new() };
    let mut out = Vec::new();
    for row in list {
        let name = row.as_str().or_else(|| row.get("name").and_then(Value::as_str)).unwrap_or("").trim();
        if !name.is_empty() && !out.iter().any(|x| x == name) {
            out.push(name.to_string());
        }
    }
    out
}

fn as_double(v: Option<&Value>) -> Option<f64> {
    v.and_then(|x| x.as_f64()).or_else(|| v.and_then(Value::as_str).and_then(|x| x.parse().ok()))
}

/// 上游 `parseDoubanInfo`：豆瓣 subject JSON → 详情信息；缺 id/title 返回 Null。
pub fn parse_douban_info(root: &Value, media_type: &str, credits: &[Value]) -> Value {
    let id = s(root, "id").trim().to_string();
    let title = s(root, "title").trim().to_string();
    if id.is_empty() || title.is_empty() {
        return Value::Null;
    }
    let pic = root.get("pic").and_then(Value::as_object);
    let cover = pic
        .and_then(|p| p.get("large").or_else(|| p.get("normal")))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let genres: Vec<String> = root
        .get("genres")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::trim).filter(|x| !x.is_empty()).map(str::to_string).collect())
        .unwrap_or_default();
    let actors = names_of(root.get("actors"));
    let directors = names_of(root.get("directors"));
    let cast = merge_douban_cast(&actors, credits);
    json!({
        "id": id,
        "mediaType": media_type,
        "title": title,
        "year": s(root, "year").trim(),
        "intro": one_line_text(s(root, "intro"), 1200),
        "rating": as_double(root.get("rating").and_then(|r| r.get("value"))),
        "cover": cover,
        "genres": genres,
        "countries": names_of(root.get("countries")),
        "originalTitle": s(root, "original_title").trim(),
        "directors": directors,
        "actors": actors,
        "cast": cast,
    })
}

/// 上游 `parseDoubanRecommendations`：至少 5 位数字 id、去重，支持数组或 `recommendations` 包装。
pub fn parse_douban_recommendations(root: &Value) -> Vec<Value> {
    let rows = root.as_array().or_else(|| root.get("recommendations").and_then(Value::as_array));
    let Some(rows) = rows else { return Vec::new() };
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for raw in rows {
        let id = s(raw, "id").trim().to_string();
        let title = s(raw, "title").trim().to_string();
        if id.len() < 5 || !id.chars().all(|c| c.is_ascii_digit()) || title.is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        let pic = raw.get("pic").and_then(Value::as_object);
        let poster = pic
            .and_then(|p| p.get("large").or_else(|| p.get("normal")))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let subtitle = s(raw, "card_subtitle");
        out.push(json!({
            "id": id,
            "title": title,
            "year": year_from_card_subtitle(&subtitle),
            "poster": poster,
            "subtitle": one_line_text(&subtitle, 80),
            "rating": as_double(raw.get("rating").and_then(|r| r.get("value"))),
            "mediaType": if s(raw, "type") == "tv" { "tv" } else { "movie" },
        }));
    }
    out
}

/// 上游 `parseDoubanSearchItems`：`more_url` 与 `labels` 判定剧集/电影。
pub fn parse_douban_search_items(root: &Value) -> Vec<Value> {
    let rows = root.as_array().or_else(|| root.get("items").and_then(Value::as_array));
    let Some(rows) = rows else { return Vec::new() };
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in rows {
        let url = s(raw, "url");
        let mut id = s(raw, "id").trim().to_string();
        if !(id.len() >= 5 && is_digits(&id)) {
            if let Some(idx) = url.find("/subject/") {
                let tail = &url[idx + "/subject/".len()..];
                let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
                id = digits;
            }
        }
        if !(id.len() >= 5 && is_digits(&id)) || !seen.insert(id.clone()) {
            continue;
        }
        let title = clean_douban_search_title(&s(raw, "title"));
        if title.is_empty() {
            continue;
        }
        let more_url = s(raw, "more_url");
        let mut is_tv = more_url.contains("is_tv:'1'") || more_url.contains("is_tv: \"1\"");
        if !is_tv {
            if let Some(labels) = raw.get("labels").and_then(Value::as_array) {
                is_tv = labels.iter().any(|l| {
                    let text = s(l, "text");
                    text.contains("剧集") || text.contains("综艺")
                });
            }
        }
        let pic = raw.get("pic").unwrap_or(&Value::Null);
        let poster = if pic.is_object() {
            let large = s(pic, "large");
            if large.is_empty() { s(pic, "normal").to_string() } else { large.to_string() }
        } else {
            s(raw, "cover_url").to_string()
        };
        out.push(json!({
            "id": id,
            "title": title,
            "year": year_from_card_subtitle(&s(raw, "card_subtitle")),
            "poster": poster.trim(),
            "mediaType": if is_tv { "tv" } else { "movie" },
            "moreUrl": more_url,
        }));
    }
    out
}

fn as_i64(v: Option<&Value>) -> i64 {
    v.and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

/// 上游 `parseDoubanReviews`：`abstract` 220 字单行、`useful_count`、`comments_count`、`create_time`。
pub fn parse_douban_reviews(root: &Value) -> Vec<Value> {
    let rows = root.as_array().or_else(|| root.get("reviews").and_then(Value::as_array));
    let Some(rows) = rows else { return Vec::new() };
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in rows {
        let id = s(raw, "id").trim().to_string();
        let title = s(raw, "title").trim().to_string();
        if id.is_empty() || title.is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        let rating = raw.get("rating").and_then(|r| r.get("value").and_then(Value::as_f64));
        let author = s(raw.get("user").unwrap_or(&Value::Null), "name").trim().to_string();
        out.push(json!({
            "id": id,
            "title": title,
            "abstract": one_line_text(&s(raw, "abstract"), 220),
            "rating": rating,
            "usefulCount": as_i64(raw.get("useful_count")),
            "commentsCount": as_i64(raw.get("comments_count")),
            "author": author,
            "date": s(raw, "create_time").trim(),
        }));
    }
    out
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let empty = json!({});
    match action {
        "parseSearchItems" => json!({ "items": parse_douban_search_items(q.get("json").unwrap_or(&empty)) }),
        "parseReviews" => json!({ "items": parse_douban_reviews(q.get("json").unwrap_or(&empty)) }),
        "buildExploreUrl" => json!({ "url": build_explore_url(s(q, "mediaType"), q.get("query").unwrap_or(&empty)) }),
        "parseExploreItems" => json!({ "items": parse_douban_explore_items(q.get("json").unwrap_or(&empty), s(q, "mediaType")) }),
        "parseCollectionItems" => json!({ "items": parse_douban_collection_items(q.get("json").unwrap_or(&empty), s(q, "mediaType")) }),
        "parseCredits" => json!({ "cast": parse_douban_credits(q.get("json").unwrap_or(&empty)) }),
        "parseInfo" => {
            let credits: Vec<Value> = q.get("credits").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "info": parse_douban_info(q.get("json").unwrap_or(&empty), s(q, "mediaType"), &credits) })
        }
        "parseRecommendations" => json!({ "items": parse_douban_recommendations(q.get("json").unwrap_or(&empty)) }),
        "mergeCast" => {
            let actors: Vec<String> = q.get("actors").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
                .unwrap_or_default();
            let credits: Vec<Value> = q.get("credits").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "cast": merge_douban_cast(&actors, &credits) })
        }
        "cleanTitle" => json!({ "title": douban_match_title(s(q, "title")) }),
        "largePoster" => json!({ "url": large_douban_poster(s(q, "url")) }),
        "oneLineText" => json!({ "text": one_line_text(s(q, "text"), q.get("maxChars").and_then(Value::as_u64).unwrap_or(1200) as usize) }),
        _ => json!({ "error": "unknown discover_service action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explore_url_clamps_and_encodes() {
        let u = build_explore_url("tv", &json!({ "tags": ["全部", "国产", "悬疑 剧"], "count": 99, "start": -5, "sort": "recommend" }));
        assert!(u.starts_with("https://m.douban.com/rexxar/api/v2/tv/recommend?"));
        assert!(u.contains("count=50"));
        assert!(u.contains("start=0"));
        assert!(u.contains("tags=%E5%9B%BD%E4%BA%A7%2C%E6%82%AC%E7%96%91%20%E5%89%A7"));
        assert!(u.contains("sort=recommend"));
    }

    #[test]
    fn explore_items_drop_bad_covers_and_dedupe() {
        let raw = json!({ "items": [
            { "type": "tv", "title": "A", "id": "123", "pic": { "large": "https://img/a.jpg" }, "card_subtitle": "2018 / 导演" },
            { "type": "tv", "title": "A dup", "id": "123", "pic": { "large": "https://img/b.jpg" } },
            { "type": "movie", "title": "B", "id": "456", "cover_url": "https://img/c.jpg" },
            { "type": "tv", "title": "C", "id": "789", "cover_url": "ftp://bad" }
        ]});
        let items = parse_douban_explore_items(&raw, "tv");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["year"], 2018);
        assert_eq!(items[0]["doubanId"], "123");
    }

    #[test]
    fn credits_and_cast_merge() {
        let raw = json!({ "actors": [
            { "name": "张三", "avatar": { "large": "https://a" }, "simple_character": "饰 李四" },
            { "name": "张三", "role": "dup" },
            { "name": "导演", "category": "导演" }
        ]});
        let credits = parse_douban_credits(&raw);
        assert_eq!(credits.len(), 2);
        assert_eq!(credits[0]["role"], "饰 李四");
        assert_eq!(credits[1]["category"], "导演");
        let merged = merge_douban_cast(&["张三".into(), "导演".into()], &credits);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0]["name"], "张三");
    }

    #[test]
    fn title_clean_and_poster() {
        assert_eq!(douban_match_title("庆余年 第一季 (2019)"), "庆余年");
        assert_eq!(large_douban_poster("https://img1.doubanio.com/view/photo/s_ratio_poster/public/p123.jpg"), "https://img3.doubanio.com/view/photo/l/public/p123.jpg");
        assert_eq!(one_line_text("a  \n b", 10), "a b");
    }

    #[test]
    fn parse_info_and_recommendations() {
        let root = json!({
            "id": "1234567", "title": "测试剧", "year": "2026",
            "rating": {"value": 8.9}, "pic": {"large": "https://img/a.jpg"},
            "genres": ["剧情"], "countries": [{"name": "中国大陆"}],
            "directors": [{"name": "张三"}], "actors": [{"name": "李四"}]
        });
        let info = parse_douban_info(&root, "tv", &[]);
        assert_eq!(info["title"], "测试剧");
        assert_eq!(info["rating"], 8.9);
        assert_eq!(info["directors"][0], "张三");
        assert!(parse_douban_info(&json!({}), "tv", &[]).is_null());
        let recs = parse_douban_recommendations(&json!({"recommendations": [
            {"id": "7654321", "title": "推荐", "card_subtitle": "2025 / 剧情", "type": "movie"},
            {"id": "12", "title": "短 id 丢弃", "card_subtitle": "2025"}
        ]}));
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0]["year"], 2025);
    }

    #[test]
    fn search_items_use_more_url_and_labels() {
        let raw = json!({"items": [
            {"id": "1234567", "title": "庆余年 (2019)", "url": "https://movie.douban.com/subject/1234567/",
             "more_url": "subject_collection/...?is_tv:'1'", "card_subtitle": "2019 / 剧情"},
            {"id": "", "title": "跨越 subject", "url": "https://movie.douban.com/subject/7654321/",
             "labels": [{"text": "剧集"}]}
        ]});
        let items = parse_douban_search_items(&raw);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["mediaType"], "tv");
        assert_eq!(items[0]["moreUrl"], "subject_collection/...?is_tv:'1'");
        assert_eq!(items[1]["id"], "7654321");
        assert_eq!(items[1]["mediaType"], "tv");
    }

    #[test]
    fn reviews_read_abstract_and_counts() {
        let raw = json!({"reviews": [
            {"id": "r1", "title": "好看", "abstract": " 第一行 \n 第二行 ",
             "useful_count": 12, "comments_count": 3, "create_time": "2026-01-02",
             "rating": {"value": 8.5}, "user": {"name": "影迷"}}
        ]});
        let items = parse_douban_reviews(&raw);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["abstract"], "第一行 第二行");
        assert_eq!(items[0]["usefulCount"], 12);
        assert_eq!(items[0]["commentsCount"], 3);
        assert_eq!(items[0]["date"], "2026-01-02");
        assert_eq!(items[0]["author"], "影迷");
    }
}
