//! Kazumi 规则解析（对齐上游 `services/kazumi/kazumi_rule.dart`）。
//!
//! 兼容 API Level 1~9：老规则只有 `searchURL/searchList/...`，新规则额外有
//! `searchMode/chapterMode`、`searchApiConfig`、`chapterApiConfig`，搜索与选集可分别走 XPath / API。
//! 解析保持宽松：缺字段不报错，由调用方按 `valid` 与模式判断能否使用。

use serde_json::{json, Map, Value};

pub const K_KAZUMI_SOURCE_TYPE: i64 = 5;

fn s(v: &Value, key: &str) -> String {
    v.get(key).map(|x| match x {
        Value::String(t) => t.trim().to_string(),
        Value::Null => String::new(),
        other => other.to_string().trim().to_string(),
    }).unwrap_or_default()
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(|x| {
        x.as_i64()
            .or_else(|| x.as_f64().map(|f| f as i64))
            .or_else(|| x.as_str().and_then(|t| t.trim().parse::<i64>().ok()))
    }).unwrap_or(0)
}

pub fn parse_api_request(value: Option<&Value>) -> Option<Value> {
    let request = value?.get("request")?;
    let url = s(request, "url");
    if url.is_empty() {
        return None;
    }
    let mut query = Map::new();
    if let Some(q) = request.get("query").and_then(Value::as_object) {
        for (k, v) in q {
            if !v.is_null() {
                let text = match v {
                    Value::String(t) => t.clone(),
                    other => other.to_string(),
                };
                query.insert(k.clone(), json!(text));
            }
        }
    }
    let method = s(request, "method").to_uppercase();
    Some(json!({
        "method": if method.is_empty() { "GET" } else { method.as_str() },
        "url": url,
        "query": query,
    }))
}

pub fn parse_search_api(value: Option<&Value>) -> Option<Value> {
    let request = parse_api_request(value)?;
    let v = value?;
    Some(json!({
        "request": request,
        "listPath": s(v, "listPath"),
        "namePath": s(v, "namePath"),
        "sourcePath": s(v, "sourcePath"),
        "sourceTemplate": s(v, "sourceTemplate"),
    }))
}

pub fn parse_chapter_api(value: Option<&Value>) -> Option<Value> {
    let v = value?;
    let request = parse_api_request(Some(v));
    let sep = |k: &str, def: &str| {
        v.get(k).map(|x| x.as_str().unwrap_or(def).to_string()).unwrap_or_else(|| def.to_string())
    };
    Some(json!({
        "request": request,
        "format": s(v, "format").to_lowercase(),
        "roadNamesPath": s(v, "roadNamesPath"),
        "roadEpisodesPath": s(v, "roadEpisodesPath"),
        "roadSeparator": sep("roadSeparator", "$$$"),
        "episodeSeparator": sep("episodeSeparator", "#"),
        "fieldSeparator": sep("fieldSeparator", "$"),
    }))
}

pub fn stable_hash(text: &str) -> String {
    let mut hash = 0i64;
    for c in text.chars() {
        hash = (hash.wrapping_mul(31).wrapping_add(c as i64)) & 0x7fff_ffff;
    }
    format!("{hash:x}")
}

pub fn rule_key(name: &str) -> String {
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();
    if slug.is_empty() {
        format!("kazumi_{}", stable_hash(name))
    } else {
        format!("kazumi_{slug}")
    }
}

pub fn parse_rule(raw: &Value) -> Value {
    let search_mode_raw = s(raw, "searchMode").to_lowercase();
    let chapter_mode_raw = s(raw, "chapterMode").to_lowercase();
    let search_url = s(raw, "searchURL");
    let search_list = s(raw, "searchList");
    let chapter_roads = s(raw, "chapterRoads");
    let search_mode = if !search_mode_raw.is_empty() {
        search_mode_raw
    } else if !search_url.is_empty() && !search_list.is_empty() {
        "xpath".to_string()
    } else {
        "api".to_string()
    };
    let chapter_mode = if !chapter_mode_raw.is_empty() {
        chapter_mode_raw
    } else if !chapter_roads.is_empty() {
        "xpath".to_string()
    } else {
        "api".to_string()
    };
    let name = s(raw, "name");
    let search_api = parse_search_api(raw.get("searchApiConfig"));
    let chapter_api = parse_chapter_api(raw.get("chapterApiConfig"));
    let valid = !name.is_empty()
        && if search_mode == "api" { search_api.is_some() } else { !search_url.is_empty() && !search_list.is_empty() };
    let key = rule_key(&name);
    let source_bean = json!({
        "key": key,
        "name": name,
        "type": K_KAZUMI_SOURCE_TYPE,
        "api": format!("kazumi://{key}"),
        "searchable": 1,
        "quickSearch": 1,
        "changeable": 0,
        "filterable": 0,
        "playerType": -1,
        "timeout": 20,
        "ext": serde_json::to_string(raw).unwrap_or_default(),
    });
    json!({
        "raw": raw,
        "api": i(raw, "api"),
        "name": name,
        "version": s(raw, "version"),
        "baseUrl": s(raw, "baseURL"),
        "searchMode": search_mode,
        "chapterMode": chapter_mode,
        "userAgent": s(raw, "userAgent"),
        "referer": s(raw, "referer"),
        "searchUrl": search_url,
        "searchList": search_list,
        "searchName": s(raw, "searchName"),
        "searchResult": s(raw, "searchResult"),
        "chapterRoads": chapter_roads,
        "chapterResult": s(raw, "chapterResult"),
        "usePost": raw.get("usePost").and_then(Value::as_bool).unwrap_or(false),
        "searchApi": search_api,
        "chapterApi": chapter_api,
        "valid": valid,
        "key": key,
        "sourceBean": source_bean,
    })
}

pub fn handle(q: &Value) -> Value {
    let raw = q.get("json").unwrap_or(q);
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "parseRule" => parse_rule(raw),
        "parseApiRequest" => json!({ "request": parse_api_request(Some(raw)) }),
        "parseSearchApi" => json!({ "searchApi": parse_search_api(Some(raw)) }),
        "parseChapterApi" => json!({ "chapterApi": parse_chapter_api(Some(raw)) }),
        "ruleKey" => json!({ "key": rule_key(s(raw, "name").as_str()) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infer_modes_and_source_bean() {
        let old = json!({"name": "我的规则", "api": 8, "searchURL": "https://a/s?q={key}", "searchList": "//a"});
        let r = parse_rule(&old);
        assert_eq!(r["searchMode"], "xpath");
        assert_eq!(r["chapterMode"], "api");
        assert_eq!(r["valid"], true);
        assert_eq!(r["key"], format!("kazumi_{}", stable_hash("我的规则")));
        assert_eq!(r["sourceBean"]["type"], 5);
        assert_eq!(r["sourceBean"]["api"], format!("kazumi://{}", r["key"].as_str().unwrap()));
    }

    #[test]
    fn api_level_9_configs() {
        let new = json!({
            "name": "New", "searchMode": "api", "chapterMode": "api",
            "searchApiConfig": {"request": {"method": "post", "url": "https://a/api", "query": {"k": "{key}"}}, "listPath": "$.data"},
            "chapterApiConfig": {"format": "delimited", "request": {"url": "https://a/ch"}}
        });
        let r = parse_rule(&new);
        assert_eq!(r["valid"], true);
        assert_eq!(r["searchApi"]["request"]["method"], "POST");
        assert_eq!(r["searchApi"]["request"]["query"]["k"], "{key}");
        assert_eq!(r["chapterApi"]["format"], "delimited");
        assert_eq!(r["chapterApi"]["roadSeparator"], "$$$");
        assert_eq!(r["chapterApi"]["request"]["method"], "GET");
    }

    #[test]
    fn empty_slug_uses_stable_hash() {
        assert!(rule_key("!!!").starts_with("kazumi_"));
        assert!(!rule_key("!!!").contains("___"));
    }
}
