//! 豆瓣探索数据层状态与匹配（对齐上游
//! `services/discover/discover_service.dart`）。
//!
//! 关键约束：
//! - 风控：连续 3 次 403/429 后本会话冷却 10 分钟，所有失败返回空结果不抛错；
//! - 词表缓存 24h、分区缓存 6h，`sections` / `vocab` 命中直接返回；
//! - 同名匹配优先精确标题 + 同年（发布年差 ≤1 才接受同名多季，宁可配错也不跨 5 年）；
//! - 模糊匹配长度比 ≥0.62（同年放宽到 0.5）且年份一致，按分数择优。

use std::collections::BTreeMap;

use serde_json::{json, Value};

const SECTIONS_TTL_MS: i64 = 6 * 3600 * 1000;
const VOCAB_TTL_MS: i64 = 24 * 3600 * 1000;
const COOLDOWN_MS: i64 = 10 * 60 * 1000;
const MAX_FAILURES: i64 = 3;

pub const MOVIE_GENRES: &[&str] = &[
    "喜剧", "爱情", "动作", "科幻", "动画", "悬疑", "犯罪", "惊悚", "冒险", "音乐",
    "历史", "奇幻", "恐怖", "战争", "传记", "歌舞", "武侠", "灾难", "西部", "纪录片", "短片",
];
pub const MOVIE_REGIONS: &[&str] = &[
    "华语", "欧美", "韩国", "日本", "中国大陆", "美国", "中国香港", "中国台湾", "英国",
    "法国", "德国", "意大利", "西班牙", "印度", "泰国", "俄罗斯", "加拿大", "澳大利亚", "爱尔兰", "瑞典", "巴西", "丹麦",
];
pub const TV_REGIONS: &[&str] = &[
    "华语", "欧美", "国外", "韩国", "日本", "中国大陆", "中国香港", "美国", "英国", "泰国",
    "中国台湾", "意大利", "法国", "德国", "西班牙", "俄罗斯", "瑞典", "巴西", "丹麦", "印度", "加拿大", "爱尔兰", "澳大利亚",
];
pub const TV_SUBTYPES: &[&str] = &[
    "美剧", "英剧", "韩剧", "日剧", "国产剧", "港剧", "日本动画", "纪录片",
];
pub const DOUBAN_SORTS: &[(&str, &str)] = &[
    ("T", "综合排序"), ("U", "近期热度"), ("R", "按时间"), ("S", "高分优先"),
];
pub const SECTION_DEFS: &[(&str, &str)] = &[
    ("movie_hot_gaia", "豆瓣热门电影"),
    ("movie_showing", "正在上映"),
    ("movie_top250", "豆瓣高分电影"),
    ("tv_hot", "豆瓣热门剧集"),
    ("tv_chinese_best_weekly", "华语剧集口碑榜"),
];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn default_vocabulary() -> Value {
    json!({
        "movie": {
            "genres": MOVIE_GENRES,
            "regions": MOVIE_REGIONS,
            "sorts": DOUBAN_SORTS.iter().map(|(id, label)| json!({"id": id, "label": label})).collect::<Vec<_>>(),
        },
        "tv": {
            "subtypes": TV_SUBTYPES,
            "regions": TV_REGIONS,
            "sorts": DOUBAN_SORTS.iter().map(|(id, label)| json!({"id": id, "label": label})).collect::<Vec<_>>(),
        },
    })
}

pub fn default_sections() -> Vec<Value> {
    SECTION_DEFS.iter().map(|(id, title)| json!({ "id": id, "title": title, "items": [] })).collect()
}

pub fn normalize_title(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.trim().chars() {
        if ch.is_alphanumeric() {
            out.extend(ch.to_lowercase());
        }
    }
    out
}

pub fn title_keys(row: &Value) -> Vec<String> {
    let mut keys = Vec::new();
    for field in ["title", "originalTitle", "original_title"] {
        let v = s(row, field);
        if !v.is_empty() {
            let n = normalize_title(v);
            if !n.is_empty() && !keys.contains(&n) { keys.push(n); }
        }
    }
    keys
}

pub fn same_title(row: &Value, want: &str) -> bool {
    let want = normalize_title(want);
    !want.is_empty() && title_keys(row).contains(&want)
}

pub fn as_subject(row: &Value) -> Value {
    let id = s(row, "id");
    let title = if s(row, "title").is_empty() { s(row, "name") } else { s(row, "title") };
    json!({
        "id": id,
        "title": title,
        "originalTitle": s(row, "originalTitle"),
        "year": s(row, "year"),
        "cover": s(row, "cover"),
        "rating": row.get("rating").cloned().unwrap_or(Value::Null),
    })
}

pub fn suggest_titles(rows: &[Value], query: &str) -> Vec<String> {
    let q = normalize_title(query);
    if q.is_empty() { return Vec::new(); }
    let mut out: Vec<String> = Vec::new();
    for row in rows {
        let title = if s(row, "title").is_empty() { s(row, "name") } else { s(row, "title") };
        if title.is_empty() { continue; }
        let key = normalize_title(title);
        if (key.contains(&q) || q.contains(&key)) && !out.iter().any(|x| x == title) {
            out.push(title.to_string());
        }
        for k in title_keys(row) {
            if k.contains(&q) && !out.contains(&k) && out.len() < 20 {
                out.push(k);
            }
        }
    }
    out
}

pub fn find_subject(rows: &[Value], want: &str, want_year: &str) -> Option<Value> {
    let want_norm = normalize_title(want);
    if want_norm.is_empty() { return None; }
    let usable: Vec<&Value> = rows.iter().filter(|r| !title_keys(r).is_empty()).collect();
    let exact: Vec<&&Value> = usable.iter().filter(|r| same_title(r, &want_norm)).collect();
    if !exact.is_empty() {
        if !want_year.is_empty() {
            let dated: Vec<&&Value> = exact.iter().copied()
                .filter(|r| s(r, "year").parse::<i64>().is_ok())
                .collect();
            if !dated.is_empty() && dated.len() == exact.len() {
                if let Ok(wy) = want_year.parse::<i64>() {
                    let mut close: Vec<&&Value> = dated.iter().copied()
                        .filter(|r| (s(r, "year").parse::<i64>().unwrap_or(0) - wy).abs() <= 1)
                        .collect();
                    if close.is_empty() { return None; }
                    close.sort_by_key(|r| (s(r, "year").parse::<i64>().unwrap_or(0) - wy).abs());
                    return Some(as_subject(close[0]));
                }
            }
            for r in &exact {
                if s(r, "year") == want_year { return Some(as_subject(r)); }
            }
        }
        return Some(as_subject(exact[0]));
    }
    let mut best: Option<&Value> = None;
    let mut best_score = 0.0f64;
    for r in usable {
        let row_year = s(r, "year");
        if !want_year.is_empty() && !row_year.is_empty() && row_year != want_year { continue; }
        for key in title_keys(r) {
            if !key.contains(&want_norm) && !want_norm.contains(&key) { continue; }
            let shorter = key.chars().count().min(want_norm.chars().count()) as f64;
            let longer = key.chars().count().max(want_norm.chars().count()) as f64;
            let ratio = if longer == 0.0 { 0.0 } else { shorter / longer };
            let min_ratio = if !want_year.is_empty() && row_year == want_year { 0.5 } else { 0.62 };
            if ratio < min_ratio { continue; }
            let score = ratio * 100.0 + if row_year == want_year && !want_year.is_empty() { 20.0 } else { 0.0 };
            if score > best_score {
                best_score = score;
                best = Some(r);
            }
        }
    }
    best.map(as_subject)
}

#[derive(Clone, Debug, Default)]
pub struct DiscoverState {
    pub consecutive_failures: i64,
    pub cooldown_until_ms: i64,
    pub sections_at_ms: i64,
    pub sections: Vec<Value>,
    pub vocab_at_ms: i64,
    pub vocab: Value,
    pub cache: BTreeMap<String, (i64, Value)>,
}

impl DiscoverState {
    pub fn new() -> Self {
        Self {
            sections: default_sections(),
            vocab: default_vocabulary(),
            ..Default::default()
        }
    }

    pub fn in_cooldown(&self, now_ms: i64) -> bool {
        now_ms < self.cooldown_until_ms
    }

    /// 记录一次 HTTP 结果；连续 3 次 403/429 触发 10 分钟冷却。
    pub fn note_http_status(&mut self, status: i64, now_ms: i64) -> bool {
        if status == 403 || status == 429 {
            self.consecutive_failures += 1;
            if self.consecutive_failures >= MAX_FAILURES {
                self.cooldown_until_ms = now_ms.saturating_add(COOLDOWN_MS);
            }
        } else if status >= 200 && status < 400 {
            self.consecutive_failures = 0;
        }
        self.in_cooldown(now_ms)
    }

    pub fn cache_get(&self, key: &str, ttl_ms: i64, now_ms: i64) -> Option<Value> {
        let (at, val) = self.cache.get(key)?;
        if now_ms - *at < ttl_ms { Some(val.clone()) } else { None }
    }

    pub fn cache_put(&mut self, key: &str, val: Value, now_ms: i64) {
        self.cache.insert(key.to_string(), (now_ms, val));
    }

    pub fn load_sections(&mut self, now_ms: i64, fetch: Option<Value>) -> Value {
        if now_ms - self.sections_at_ms < SECTIONS_TTL_MS && !self.sections.is_empty() {
            return json!({ "sections": self.sections, "fromCache": true });
        }
        if self.in_cooldown(now_ms) {
            return json!({ "sections": self.sections, "fromCache": true, "cooldown": true });
        }
        if let Some(v) = fetch {
            self.sections = v.as_array().cloned().unwrap_or_default();
            self.sections_at_ms = now_ms;
        }
        json!({ "sections": self.sections, "fromCache": false })
    }

    pub fn load_vocabulary(&mut self, now_ms: i64, fetch: Option<Value>) -> Value {
        if now_ms - self.vocab_at_ms < VOCAB_TTL_MS {
            return json!({ "vocab": self.vocab, "fromCache": true });
        }
        if self.in_cooldown(now_ms) {
            return json!({ "vocab": self.vocab, "fromCache": true, "cooldown": true });
        }
        if let Some(v) = fetch {
            self.vocab = v;
            self.vocab_at_ms = now_ms;
        }
        json!({ "vocab": self.vocab, "fromCache": false })
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = DiscoverState::new();
    let now = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    let rows: Vec<Value> = q.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
    match action {
        "defaultVocabulary" => st.vocab,
        "defaultSections" => json!({ "sections": st.sections }),
        "normalizeTitle" => json!({ "title": normalize_title(s(q, "title")) }),
        "titleKeys" => json!({ "keys": title_keys(q.get("row").unwrap_or(&json!({}))) }),
        "sameTitle" => json!({ "same": same_title(q.get("row").unwrap_or(&json!({})), s(q, "title")) }),
        "asSubject" => as_subject(q.get("row").unwrap_or(&json!({}))),
        "suggestTitles" => json!({ "titles": suggest_titles(&rows, s(q, "query")) }),
        "findSubject" => find_subject(&rows, s(q, "title"), s(q, "year")).unwrap_or(Value::Null),
        "noteHttpStatus" => json!({ "cooldown": st.note_http_status(q.get("status").and_then(Value::as_i64).unwrap_or(0), now) }),
        "loadSections" => st.load_sections(now, q.get("fetch").cloned()),
        "loadVocabulary" => st.load_vocabulary(now, q.get("fetch").cloned()),
        _ => json!({ "error": "unknown discover_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_year_guard_blocks_wrong_season() {
        let rows = vec![
            json!({"id":"1","title":"庆余年","year":"2019"}),
            json!({"id":"2","title":"庆余年","year":"2024"}),
        ];
        assert_eq!(find_subject(&rows, "庆余年", "2019").unwrap()["id"], "1");
        assert_eq!(find_subject(&rows, "庆余年", "2024").unwrap()["id"], "2");
        assert_eq!(find_subject(&rows, "庆余年", "2010"), None);
    }

    #[test]
    fn cooldown_after_three_blocks() {
        let mut st = DiscoverState::new();
        assert!(!st.note_http_status(403, 100));
        assert!(!st.note_http_status(429, 200));
        assert!(st.note_http_status(403, 300));
        assert!(st.in_cooldown(300));
        assert!(st.in_cooldown(300 + COOLDOWN_MS - 1));
        assert!(!st.in_cooldown(300 + COOLDOWN_MS));
    }
}
