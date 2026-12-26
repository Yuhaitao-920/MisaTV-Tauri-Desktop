//! 上游 `services/artwork/artwork_service.dart` 的 JSON 解析口径（v3.51 逐键对齐）。
//!
//! 覆盖 TMDB / Bilibili / IMDb 元数据探测的 14 个协议键：
//! `b_3`、`b_4`、`wbi_img`、`org_title`、`ep_size`、`pubtime`、`qid`、
//! `ep_cover`、`release_date`、`popularity`、`vote_average`、`translations`、
//! `iso_639_1`、`still_path`。
//!
//! 全部为纯函数，直接供 `artwork_metadata.rs` 与前端对照面板消费，不内置任何影视源。

use serde_json::{json, Value};

const WBI_MIXIN_KEY_ENC_TAB: [usize; 64] = [
    46, 47, 18, 2, 53, 8, 23, 32, 15, 50, 10, 31, 58, 3, 45, 35, 27, 43, 5, 49, 33, 9, 42, 19,
    29, 28, 14, 39, 12, 38, 41, 13, 37, 48, 7, 16, 24, 55, 40, 61, 26, 17, 0, 1, 60, 51, 30, 4,
    22, 25, 54, 21, 56, 59, 6, 63, 57, 62, 11, 36, 20, 34, 44, 52,
];

fn strv(v: &Value, key: &str) -> String {
    v.get(key)
        .map(|x| match x {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        })
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn numv(v: &Value, key: &str) -> f64 {
    v.get(key)
        .and_then(|x| x.as_f64().or_else(|| x.as_i64().map(|i| i as f64)))
        .unwrap_or(0.0)
}

/// `b_3` / `b_4` → B 站 `buvid3` / `buvid4` Cookie；空值不写入。
pub fn bili_fingerprint_cookie(data: &Value) -> String {
    let b3 = strv(data, "b_3");
    let b4 = strv(data, "b_4");
    let mut parts = Vec::new();
    if !b3.is_empty() {
        parts.push(format!("buvid3={b3}"));
    }
    if !b4.is_empty() {
        parts.push(format!("buvid4={b4}"));
    }
    parts.join("; ")
}

fn path_part_of_url(url: &str) -> &str {
    let t = url.trim();
    if t.is_empty() {
        return "";
    }
    let after_scheme = t.split_once("://").map(|(_, r)| r).unwrap_or(t);
    let no_query = after_scheme.split(['?', '#']).next().unwrap_or(after_scheme);
    let path_start = no_query.find('/').unwrap_or(no_query.len());
    let path = &no_query[path_start..];
    if path.is_empty() { t } else { path }
}

fn wbi_key_from_url(url: &str) -> String {
    let p = path_part_of_url(url);
    let name = p.rsplit('/').next().unwrap_or("");
    name.split('.').next().unwrap_or("").to_string()
}

/// `wbi_img`（未登录 code=-101 时依然有效）→ 32 位 mixinKey。
pub fn bili_wbi_mixin_key(data: &Value) -> String {
    let wbi = data.get("wbi_img").unwrap_or(&Value::Null);
    let img = wbi_key_from_url(&strv(wbi, "img_url"));
    let sub = wbi_key_from_url(&strv(wbi, "sub_url"));
    if img.is_empty() || sub.is_empty() {
        return String::new();
    }
    let orig = format!("{img}{sub}");
    let chars: Vec<char> = orig.chars().collect();
    let mut key = String::new();
    for &idx in &WBI_MIXIN_KEY_ENC_TAB {
        if idx >= chars.len() || key.chars().count() >= 32 {
            break;
        }
        key.push(chars[idx]);
    }
    if key.chars().count() == 32 { key } else { String::new() }
}

/// 清洗 B 站标题中的 HTML 实体与多余空白。
pub fn clean_bili_text(raw: &str) -> String {
    let mut t = raw.trim().replace("&amp;", "&").replace("&quot;", "\"");
    t = t.replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">");
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// B 站搜索条目：`org_title` 原名 / `ep_size` 集数 / `pubtime` 发布时间 / `ep_cover` 分集封面 / `qid` 类型。
pub fn bili_search_candidate(item: &Value) -> Option<Value> {
    if !item.is_object() {
        return None;
    }
    let title = clean_bili_text(&strv(item, "title"));
    let org_title = clean_bili_text(&strv(item, "org_title"));
    if title.is_empty() && org_title.is_empty() {
        return None;
    }
    let ep_size = numv(item, "ep_size") as i64;
    let pubtime = numv(item, "pubtime") as i64;
    let cover = strv(item, "ep_cover");
    let qid = strv(item, "qid");
    let year_from_pub = if pubtime >= 10_000_000_000 {
        // 毫秒时间戳
        pubtime / 1000 / 86400 / 365 + 1970
    } else if pubtime >= 1_000_000_000 {
        pubtime / 86400 / 365 + 1970
    } else if pubtime >= 1900 && pubtime <= 2100 {
        pubtime
    } else {
        0
    };
    Some(json!({
        "title": title,
        "orgTitle": org_title,
        "epSize": ep_size,
        "pubtime": pubtime,
        "pubYear": year_from_pub,
        "epCover": cover,
        "qid": qid,
        "isTv": qid.starts_with("tv"),
    }))
}

/// TMDB 搜索候选打分：`release_date` 年份匹配 + `popularity` 人气决胜。
pub fn tmdb_pick_candidate<'a>(items: &'a [Value], year: &str, prefer_tv: bool, media_type: &str) -> Option<&'a Value> {
    let mut best: Option<&Value> = None;
    let mut best_score: f64 = -1.0;
    let mut best_popularity: f64 = -1.0;
    let mut seen = std::collections::HashSet::new();
    for item in items {
        let Some(obj) = item.as_object() else { continue };
        let id = obj.get("id").map(|x| x.to_string()).unwrap_or_default();
        if !seen.insert(format!("{media_type}:{id}")) {
            continue;
        }
        let date = strv(item, "release_date");
        let date = if date.is_empty() { strv(item, "first_air_date") } else { date };
        let year_match = !year.is_empty() && date.starts_with(year);
        let popularity = numv(item, "popularity");
        let score = if year_match { 35.0 } else { 0.0 } + if prefer_tv && media_type == "tv" { 10.0 } else { 0.0 };
        if score > best_score || (score == best_score && popularity > best_popularity) {
            best_score = score;
            best_popularity = popularity;
            best = Some(item);
        }
    }
    best
}

/// TMDB `translations` 列表 → 可用的标题集（`data.title` / `data.name`）。
pub fn tmdb_translation_titles(root: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let Some(list) = root.get("translations").and_then(Value::as_array) else {
        return out;
    };
    for raw in list {
        let Some(data) = raw.get("data") else { continue };
        if !data.is_object() {
            continue;
        }
        for key in ["title", "name"] {
            let title = strv(data, key);
            if !title.is_empty() && !out.contains(&title) {
                out.push(title);
            }
        }
    }
    out
}

/// TMDB backdrop 打分：`iso_639_1`（xx/none/空 = 无文字剧照）与 `vote_average`。
pub fn tmdb_backdrop_score(item: &Value) -> f64 {
    let width = numv(item, "width");
    let height = numv(item, "height");
    if width < 1200.0 || height <= 0.0 {
        return 0.0;
    }
    let ratio = width / height;
    if !(1.45..=2.0).contains(&ratio) {
        return 0.0;
    }
    let language = strv(item, "iso_639_1").to_lowercase();
    let is_still = language.is_empty() || language == "xx" || language == "none";
    let mut score = width;
    if (1.6..=1.9).contains(&ratio) {
        score += 400.0;
    }
    score += numv(item, "vote_average") * 12.0;
    if !is_still {
        if matches!(language.as_str(), "zh" | "en" | "ko") {
            score += 200.0;
        }
    }
    score
}

/// TMDB 分集剧照路径（`still_path`）；空值或非字符串一律返回空串。
pub fn tmdb_still_path(raw: &Value) -> String {
    strv(raw, "still_path")
}

/// 分集封面回退：`ep_cover` 优先于 `cover`。
pub fn episode_cover_of(raw: &Value) -> String {
    let ep = strv(raw, "ep_cover");
    if !ep.is_empty() { ep } else { strv(raw, "cover") }
}

/// 上游 `ArtworkService` JSON 键对照表的命令入口（供自检与前端核对）。
pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "biliFingerprintCookie" => json!({ "cookie": bili_fingerprint_cookie(q.get("data").unwrap_or(&Value::Null)) }),
        "biliWbiMixinKey" => json!({ "mixinKey": bili_wbi_mixin_key(q.get("data").unwrap_or(&Value::Null)) }),
        "biliSearchCandidate" => json!({ "candidate": bili_search_candidate(q.get("item").unwrap_or(&Value::Null)) }),
        "tmdbPickCandidate" => {
            let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            let year = q.get("year").and_then(Value::as_str).unwrap_or("");
            let prefer_tv = q.get("preferTv").and_then(Value::as_bool).unwrap_or(false);
            let media_type = q.get("mediaType").and_then(Value::as_str).unwrap_or("tv");
            json!({ "candidate": tmdb_pick_candidate(&items, year, prefer_tv, media_type) })
        }
        "tmdbTranslationTitles" => json!({ "titles": tmdb_translation_titles(q.get("root").unwrap_or(&Value::Null)) }),
        "tmdbBackdropScore" => json!({ "score": tmdb_backdrop_score(q.get("item").unwrap_or(&Value::Null)) }),
        "tmdbStillPath" => json!({ "stillPath": tmdb_still_path(q.get("raw").unwrap_or(&Value::Null)) }),
        "episodeCover" => json!({ "cover": episode_cover_of(q.get("raw").unwrap_or(&Value::Null)) }),
        _ => json!({ "error": "unknown artwork json parity action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bili_fingerprint_builds_cookie() {
        let d = json!({"b_3": "  B3 ", "b_4": "B4"});
        assert_eq!(bili_fingerprint_cookie(&d), "buvid3=B3; buvid4=B4");
        assert_eq!(bili_fingerprint_cookie(&json!({"b_3": ""})), "");
    }

    #[test]
    fn wbi_mixin_key_uses_32_char_table() {
        let img: String = ('0'..='9').cycle().take(32).collect();
        let sub: String = ('a'..='z').cycle().take(32).collect();
        let d = json!({"wbi_img": {"img_url": format!("https://i0.hdslb.com/bfs/new_dyn/{img}.png"), "sub_url": format!("https://i0.hdslb.com/bfs/new_dyn/{sub}.png")}});
        let key = bili_wbi_mixin_key(&d);
        assert_eq!(key.chars().count(), 32);
        let mut unauth = d.clone();
        unauth["code"] = json!(-101);
        assert_eq!(key, bili_wbi_mixin_key(&unauth));
        assert_eq!(bili_wbi_mixin_key(&json!({})), "");
    }

    #[test]
    fn bili_candidate_reads_original_title_and_ep_size() {
        let c = bili_search_candidate(&json!({
            "title": "鬼灭之刃 柱训练篇", "org_title": "鬼滅の刃 柱稽古編",
            "ep_size": 8, "pubtime": 1717200000, "ep_cover": "https://x/c.jpg", "qid": "tv"
        })).unwrap();
        assert_eq!(c["orgTitle"], "鬼滅の刃 柱稽古編");
        assert_eq!(c["epSize"], 8);
        assert_eq!(c["epCover"], "https://x/c.jpg");
        assert_eq!(c["isTv"], true);
        assert!(c["pubYear"].as_i64().unwrap() >= 2024);
    }

    #[test]
    fn tmdb_candidate_prefers_year_and_popularity() {
        let items = json!([
            {"id": 1, "release_date": "2019-01-01", "popularity": 90.0},
            {"id": 2, "first_air_date": "2024-04-01", "popularity": 60.0},
            {"id": 3, "first_air_date": "2024-05-01", "popularity": 80.0}
        ]);
        let arr = items.as_array().unwrap();
        let best = tmdb_pick_candidate(arr, "2024", true, "tv").unwrap();
        assert_eq!(best["id"], 3);
    }

    #[test]
    fn tmdb_translations_backdrop_and_still() {
        let root = json!({"translations": [
            {"iso_639_1": "zh", "data": {"title": "沙丘", "name": ""}},
            {"iso_639_1": "en", "data": {"title": "Dune"}}
        ]});
        assert_eq!(tmdb_translation_titles(&root), vec!["沙丘", "Dune"]);
        let still = json!({"iso_639_1": "xx", "width": 1920, "height": 1080, "vote_average": 8.0});
        assert!(tmdb_backdrop_score(&still) > 2000.0);
        assert_eq!(tmdb_backdrop_score(&json!({"iso_639_1": "zh", "width": 400, "height": 300})), 0.0);
        assert_eq!(tmdb_still_path(&json!({"still_path": "/abc.jpg"})), "/abc.jpg");
        assert_eq!(episode_cover_of(&json!({"ep_cover": "/e.jpg", "cover": "/c.jpg"})), "/e.jpg");
    }
}
