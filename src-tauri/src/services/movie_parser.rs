//! CMS XML/JSON 与 `spider.action()` 响应解析（对齐上游 `services/movie_parser.dart`）。
//!
//! - `parse(text, type, sourceKey)`：`type == 0` 走 XML，其余走 JSON；
//! - `parseClasses` 同时接受 `class` / `classes` 的数组与对象形态；
//! - `toDetail` 把 `vod_tag` 为 `1` / `folder` 的网盘子目录与可播条目分离，避免只取第一条当详情；
//! - `parseSpiderAction` 对齐 TVBox `Result.web` + `Result.msg`，非 JSON / 空串回落空结果而不是抛错。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Map, Value};
use url::Url;

use super::text_utils::{escape_keycap_hash, split_playlist_entries};

static RE_XML_TY: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"<ty\b([^>]*)>([\s\S]*?)</ty>"#).unwrap()
});
static RE_XML_VIDEO: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?s)<video\b[^>]*>([\s\S]*?)</video>").unwrap());
static RE_XML_DD: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?s)<dd\b([^>]*)>([\s\S]*?)</dd>"#).unwrap());
static RE_XML_CLASS: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?is)<class\b[^>]*>([\s\S]*?)</class>").unwrap());
static RE_XML_LIST: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?is)<list\b([^>]*)>([\s\S]*?)</list>").unwrap());

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn text_of(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn str_field(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(x) = v.get(*k) {
            if !x.is_null() {
                return text_of(x).trim().to_string();
            }
        }
    }
    String::new()
}

fn int_field(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)).or_else(|| x.as_str().and_then(|t| t.trim().parse::<i64>().ok())))
        .unwrap_or(0)
}

fn xml_attr(tag_attrs: &str, name: &str) -> String {
    for quote in ['"', '\''] {
        let needle = format!("{name}={quote}");
        if let Some(pos) = tag_attrs.find(&needle) {
            let rest = &tag_attrs[pos + needle.len()..];
            if let Some(end) = rest.find(quote) {
                return rest[..end].trim().to_string();
            }
        }
    }
    String::new()
}

fn xml_child_text(block: &str, name: &str) -> String {
    let re = Regex::new(&format!(r"(?is)<{name}\b[^>]*>([\s\S]*?)</{name}>")).unwrap();
    re.captures(block)
        .map(|c| c.get(1).map(|m| m.as_str()).unwrap_or("").trim().to_string())
        .unwrap_or_default()
}

pub fn parse_classes(root: &Value) -> Vec<Value> {
    let raw = root.get("class").or_else(|| root.get("classes"));
    let mut entries = Vec::new();
    match raw {
        Some(Value::Array(arr)) => {
            for e in arr {
                if e.is_object() {
                    entries.push(e.clone());
                }
            }
        }
        Some(Value::Object(map)) => {
            for (k, value) in map {
                if let Some(obj) = value.as_object() {
                    let mut merged = obj.clone();
                    merged.insert("type_id".to_string(), json!(k));
                    entries.push(Value::Object(merged));
                } else {
                    entries.push(json!({"type_id": k, "type_name": text_of(value)}));
                }
            }
        }
        _ => {}
    }
    let mut out = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let id = str_field(entry, &["type_id", "id", "tid"]);
        let name = str_field(entry, &["type_name", "name", "title"]);
        if id.is_empty() || name.is_empty() {
            continue;
        }
        let mut obj = Map::new();
        obj.insert("id".into(), json!(id));
        obj.insert("name".into(), json!(name));
        if let Some(flag) = entry.get("type_flag") {
            if !flag.is_null() {
                obj.insert("flag".into(), flag.clone());
            }
        }
        obj.insert("filters".into(), json!(class_filters(root, entry, &id, index)));
        out.push(Value::Object(obj));
    }
    out
}

fn class_filters(root: &Value, entry: &Value, class_id: &str, index: usize) -> Vec<Value> {
    let own = parse_filters(entry.get("filters"));
    if !own.is_empty() {
        return own;
    }
    if let Some(top) = root.get("filters").and_then(Value::as_object) {
        for key in [class_id, &index.to_string()] {
            if key.is_empty() || key == "-1" {
                continue;
            }
            if let Some(by_id) = top.get(key) {
                let groups = parse_filters(Some(by_id));
                if !groups.is_empty() {
                    return groups;
                }
            }
        }
        if top.values().all(|v| v.is_object()) {
            return parse_filters(root.get("filters"));
        }
    }
    Vec::new()
}

fn parse_filters(raw: Option<&Value>) -> Vec<Value> {
    match raw {
        Some(Value::Array(arr)) => arr
            .iter()
            .enumerate()
            .map(|(i, item)| to_filter_group(&i.to_string(), item))
            .filter(|g| g.get("values").and_then(Value::as_array).map(|v| !v.is_empty()).unwrap_or(false))
            .collect(),
        Some(Value::Object(map)) => map
            .iter()
            .map(|(k, v)| to_filter_group(k, v))
            .filter(|g| g.get("values").and_then(Value::as_array).map(|v| !v.is_empty()).unwrap_or(false))
            .collect(),
        _ => Vec::new(),
    }
}

fn to_filter_group(raw_key: &str, raw: &Value) -> Value {
    let o = raw.as_object();
    let values_raw = o.and_then(|m| m.get("value").or_else(|| m.get("values"))).and_then(Value::as_array);
    let mut values = Vec::new();
    if let Some(arr) = values_raw {
        for it in arr {
            if let Some(m) = it.as_object() {
                let n = str_field(it, &["n", "name", "title", "tab"]);
                let v = match m.get("v").or_else(|| m.get("value")).or_else(|| m.get("val")) {
                    Some(x) if !x.is_null() => text_of(x),
                    _ => n.clone(),
                };
                if !n.is_empty() || !v.is_empty() {
                    values.push(json!({"tab": str_field(it, &["tab"]), "n": n, "v": v}));
                }
            }
        }
    }
    let key = o.and_then(|m| m.get("key").or_else(|| m.get("k"))).map(text_of).unwrap_or_default();
    let key = key.trim();
    let name = o.and_then(|m| m.get("name").or_else(|| m.get("key")).or_else(|| m.get("k")))
        .map(text_of).unwrap_or_default();
    let name = name.trim();
    json!({
        "key": if key.is_empty() { raw_key } else { key },
        "name": if name.is_empty() { raw_key } else { name },
        "values": values,
    })
}

fn normalize_id(raw_id: &Value, raw_name: &str) -> String {
    let id = text_of(raw_id).trim().to_string();
    if id.is_empty() { raw_name.trim().to_string() } else { id }
}

fn normalize_pic(raw: &Value) -> String {
    text_of(raw).trim().to_string()
}

fn normalize_video(v: &Value) -> Value {
    let play_from = str_field(v, &["vod_play_from"]);
    let play_url = str_field(v, &["vod_play_url"]);
    let mut flags = Vec::new();
    if !play_from.is_empty() && !play_url.is_empty() {
        let fs: Vec<&str> = play_from.split("$$$").collect();
        let us: Vec<&str> = play_url.split("$$$").collect();
        for i in 0..fs.len().min(us.len()) {
            let f = fs[i].trim();
            let u = us[i].trim();
            if !f.is_empty() && !u.is_empty() {
                flags.push(json!({"flag": f, "urls": u}));
            }
        }
    }
    json!({
        "id": normalize_id(v.get("vod_id").unwrap_or(&Value::Null), str_field(v, &["vod_name"]).as_str()),
        "name": str_field(v, &["vod_name"]),
        "tid": int_field(v, "type_id"),
        "type": str_field(v, &["type_name"]),
        "pic": normalize_pic(v.get("vod_pic").unwrap_or(&Value::Null)),
        "lang": str_field(v, &["vod_lang"]),
        "area": str_field(v, &["vod_area"]),
        "year": int_field(v, "vod_year"),
        "state": str_field(v, &["vod_state"]),
        "note": str_field(v, &["vod_remarks"]),
        "actor": str_field(v, &["vod_actor"]),
        "director": str_field(v, &["vod_director"]),
        "des": str_field(v, &["vod_content"]),
        "tag": str_field(v, &["vod_tag"]),
        "action": str_field(v, &["action"]),
        "last": str_field(v, &["vod_time"]),
        "urlFlags": flags,
    })
}

pub fn parse_json(text: &str) -> Value {
    let decoded: Value = match serde_json::from_str(text.trim()) {
        Ok(v) => v,
        Err(_) => return json!({"classes": [], "movie": Value::Null}),
    };
    let root = match decoded.as_object() {
        Some(o) => o,
        None => return json!({"classes": [], "movie": Value::Null}),
    };
    let classes = parse_classes(&decoded);
    let videos: Vec<Value> = root.get("list").and_then(Value::as_array)
        .map(|arr| arr.iter().filter(|v| v.is_object()).map(normalize_video).collect())
        .unwrap_or_default();
    json!({
        "classes": classes,
        "movie": {
            "page": int_field(&decoded, "page"),
            "pagecount": int_field(&decoded, "pagecount"),
            "pagesize": int_field(&decoded, "limit"),
            "recordcount": int_field(&decoded, "total"),
            "videos": videos,
        }
    })
}

pub fn parse_xml(text: &str) -> Value {
    let rss_start = match text.find("<rss") {
        Some(i) => i,
        None => return json!({"classes": [], "movie": Value::Null}),
    };
    let rss = &text[rss_start..];
    let mut classes = Vec::new();
    let class_block = RE_XML_CLASS.captures(rss)
        .and_then(|c| c.get(1).map(|m| m.as_str()))
        .unwrap_or("");
    if !class_block.is_empty() {
        for caps in RE_XML_TY.captures_iter(class_block) {
            let attrs = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let id = xml_attr(attrs, "id");
            let name = caps.get(2).map(|m| m.as_str()).unwrap_or("").trim().to_string();
            if id.is_empty() || name.is_empty() {
                continue;
            }
            let mut obj = json!({"id": id, "name": name, "filters": []});
            let flag = xml_attr(attrs, "flag");
            if !flag.is_empty() {
                obj["flag"] = json!(flag);
            }
            classes.push(obj);
        }
    }
    let list_start = match RE_XML_LIST.captures(rss) {
        Some(c) => c,
        None => return json!({"classes": classes, "movie": Value::Null}),
    };
    let list_attrs = list_start.get(1).map(|m| m.as_str()).unwrap_or("");
    let list_body = list_start.get(2).map(|m| m.as_str()).unwrap_or("");
    let mut videos = Vec::new();
    for caps in RE_XML_VIDEO.captures_iter(list_body) {
        let block = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let mut url_flags = Vec::new();
        if let Some(dl_start) = block.find("<dl") {
            let dl = &block[dl_start..];
            if let Some(dl_end) = dl.find("</dl>") {
                for dd in RE_XML_DD.captures_iter(&dl[..dl_end]) {
                    let flag = xml_attr(dd.get(1).map(|m| m.as_str()).unwrap_or(""), "flag");
                    let urls = dd.get(2).map(|m| m.as_str()).unwrap_or("").trim().to_string();
                    if !flag.is_empty() && !urls.is_empty() {
                        url_flags.push(json!({"flag": flag, "urls": urls}));
                    }
                }
            }
        }
        videos.push(json!({
            "id": xml_child_text(block, "id"),
            "name": xml_child_text(block, "name"),
            "tid": xml_child_text(block, "tid").parse::<i64>().unwrap_or(0),
            "type": xml_child_text(block, "type"),
            "pic": normalize_pic(&json!(xml_child_text(block, "pic"))),
            "lang": xml_child_text(block, "lang"),
            "area": xml_child_text(block, "area"),
            "year": xml_child_text(block, "year").parse::<i64>().unwrap_or(0),
            "state": xml_child_text(block, "state"),
            "note": xml_child_text(block, "note"),
            "actor": xml_child_text(block, "actor"),
            "director": xml_child_text(block, "director"),
            "des": xml_child_text(block, "des"),
            "tag": xml_child_text(block, "tag"),
            "action": xml_child_text(block, "action"),
            "last": xml_child_text(block, "last"),
            "urlFlags": url_flags,
        }));
    }
    json!({
        "classes": classes,
        "movie": {
            "page": xml_attr(list_attrs, "page").parse::<i64>().unwrap_or(0),
            "pagecount": xml_attr(list_attrs, "pagecount").parse::<i64>().unwrap_or(0),
            "pagesize": xml_attr(list_attrs, "pagesize").parse::<i64>().unwrap_or(0),
            "recordcount": xml_attr(list_attrs, "recordcount").parse::<i64>().unwrap_or(0),
            "videos": videos,
        }
    })
}

pub fn parse(text: &str, kind: i64) -> Value {
    if kind == 0 { parse_xml(text) } else { parse_json(text) }
}

pub fn to_items(movie: Option<&Value>, source_key: &str) -> Vec<Value> {
    let mut out = Vec::new();
    if let Some(videos) = movie.and_then(|m| m.get("videos")).and_then(Value::as_array) {
        for v in videos {
            out.push(json!({
                "id": s(v, "id"),
                "name": s(v, "name"),
                "pic": s(v, "pic"),
                "remarks": s(v, "note"),
                "year": if int_field(v, "year") > 0 { int_field(v, "year").to_string() } else { String::new() },
                "area": s(v, "area"),
                "type": s(v, "type"),
                "sourceKey": source_key,
                "tag": s(v, "tag"),
                "action": s(v, "action"),
            }));
        }
    }
    out
}

pub fn parse_episodes(urls: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for part in split_playlist_entries(urls) {
        let t = part.trim();
        if t.is_empty() {
            continue;
        }
        let (name, url) = match t.find('$') {
            Some(i) => {
                let name = t[..i].trim();
                let url = escape_keycap_hash(t[i + 1..].trim());
                (if name.is_empty() { format!("第{}集", out.len() + 1) } else { name.to_string() }, url)
            }
            None => (format!("第{}集", out.len() + 1), escape_keycap_hash(t)),
        };
        out.push(json!({"name": name, "url": url}));
    }
    out
}

fn is_folder_tag(tag: &str) -> bool {
    let v = tag.trim().to_lowercase();
    v == "1" || v == "folder"
}

/// 分离网盘子目录与可播条目，取可播第一条组装详情。
pub fn to_detail(movie: Option<&Value>, source_key: &str) -> Value {
    let raw_videos = match movie.and_then(|m| m.get("videos")).and_then(Value::as_array) {
        Some(v) if !v.is_empty() => v,
        _ => return Value::Null,
    };
    // 兼容 CMS 原始 vod_* 字段与 parse_json 已归一化的字段。
    let normalized: Vec<Value> = raw_videos
        .iter()
        .map(|v| {
            if v.get("vod_id").is_some() || v.get("vod_name").is_some() || v.get("vod_tag").is_some() {
                normalize_video(v)
            } else {
                v.clone()
            }
        })
        .collect();
    let videos = normalized.iter().collect::<Vec<&Value>>();
    let folders: Vec<Value> = videos.iter().filter(|v| is_folder_tag(s(v, "tag")))
        .map(|v| to_items(Some(&json!({"videos": [v]})), source_key).into_iter().next().unwrap_or(Value::Null))
        .collect();
    let playable: Vec<&Value> = videos.iter().copied().filter(|v| !is_folder_tag(s(v, "tag"))).collect();
    let v = playable.first().copied().unwrap_or(&videos[0]);
    let mut flags = Vec::new();
    let mut episodes = Map::new();
    if let Some(url_flags) = v.get("urlFlags").and_then(Value::as_array) {
        for item in url_flags {
            let flag = s(item, "flag");
            let eps = parse_episodes(s(item, "urls"));
            if eps.is_empty() {
                continue;
            }
            flags.push(json!(flag));
            episodes.insert(flag.to_string(), json!(eps));
        }
    }
    let year = int_field(v, "year");
    json!({
        "id": s(v, "id"),
        "name": s(v, "name"),
        "pic": s(v, "pic"),
        "type": s(v, "type"),
        "year": if year > 0 { year.to_string() } else { String::new() },
        "area": s(v, "area"),
        "director": s(v, "director"),
        "actor": s(v, "actor"),
        "des": s(v, "des"),
        "remarks": s(v, "note"),
        "flags": flags,
        "episodes": episodes,
        "folders": folders,
        "sourceKey": source_key,
    })
}

fn bare_web(raw: &str) -> Option<Value> {
    let url = raw.trim();
    let uri = Url::parse(url).ok()?;
    if uri.scheme() != "http" && uri.scheme() != "https" {
        return None;
    }
    Some(json!({"url": uri.to_string(), "mode": "browser", "cookies": []}))
}

fn parse_web(raw: &Value) -> Option<Value> {
    let map = raw.as_object()?;
    let url = str_field(raw, &["url"]);
    let uri = Url::parse(&url).ok()?;
    if uri.scheme() != "http" && uri.scheme() != "https" {
        return None;
    }
    let mode = if str_field(raw, &["mode"]) == "view" { "view" } else { "browser" };
    let mut cookies = Vec::new();
    if let Some(arr) = raw.get("cookie").and_then(Value::as_array) {
        for item in arr {
            let keys: Vec<String> = item.get("keys").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|k| k.as_str()).filter(|k| !k.trim().is_empty()).map(str::to_string).collect())
                .unwrap_or_default();
            if keys.is_empty() {
                continue;
            }
            let group_url = str_field(item, &["url"]);
            let target = if group_url.is_empty() { uri.to_string() } else { group_url };
            let group_uri = match Url::parse(&target) {
                Ok(u) if u.scheme() == "http" || u.scheme() == "https" => u,
                _ => continue,
            };
            cookies.push(json!({"url": group_uri.to_string(), "keys": keys}));
        }
    }
    Some(json!({"url": uri.to_string(), "mode": mode, "cookies": cookies}))
}

/// 解析 `spider.action()` 返回值（TVBox Result.web + Result.msg）。
pub fn parse_spider_action(text: &str) -> Value {
    let raw = text.trim();
    if raw.is_empty() {
        return json!({"web": Value::Null, "msg": ""});
    }
    if let Some(web) = bare_web(raw) {
        return json!({"web": web, "msg": ""});
    }
    if !raw.starts_with('{') {
        return json!({"web": Value::Null, "msg": ""});
    }
    let decoded: Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(_) => return json!({"web": Value::Null, "msg": ""}),
    };
    let code = decoded.get("code");
    let msg = if matches!(code, Some(Value::Number(n)) if n.as_i64() != Some(0)) {
        String::new()
    } else {
        str_field(&decoded, &["msg"])
    };
    let web = decoded.get("web").and_then(|w| match w {
        Value::String(s) => bare_web(s),
        other => parse_web(other),
    }).or_else(|| bare_web(&str_field(&decoded, &["url"])));
    json!({ "web": web, "msg": msg })
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let kind = q.get("type").and_then(Value::as_i64).unwrap_or(1);
    let movie = q.get("movie").cloned();
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "parse" => parse(s("text"), kind),
        "parseClasses" => json!({ "classes": parse_classes(&q.get("root").cloned().unwrap_or(json!({}))) }),
        "toItems" => json!({ "items": to_items(movie.as_ref(), s("sourceKey")) }),
        "toDetail" => to_detail(movie.as_ref(), s("sourceKey")),
        "parseEpisodes" => json!({ "episodes": parse_episodes(s("urls")) }),
        "parseSpiderAction" => parse_spider_action(s("text")),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_json_classes_and_videos() {
        let raw = r#"{"class":{"1":{"type_name":"电影"},"2":{"type_name":"剧集"}},"page":1,"pagecount":3,"total":42,"list":[{"vod_id":"v1","vod_name":"繁花","vod_year":"2023","vod_play_from":"线路1$$$线路2","vod_play_url":"第1集$a.m3u8$$$第1集$b.m3u8"}]}"#;
        let body = parse(raw, 1);
        assert_eq!(body["classes"].as_array().unwrap().len(), 2);
        assert_eq!(body["movie"]["recordcount"], 42);
        let detail = to_detail(Some(&body["movie"]), "src");
        assert_eq!(detail["flags"].as_array().unwrap().len(), 2);
        assert_eq!(detail["episodes"]["线路1"][0]["name"], "第1集");
    }

    #[test]
    fn folder_tag_separated_from_playable() {
        let movie = json!({"videos": [
            {"vod_id": "f1", "vod_name": "夸克 51", "vod_tag": "folder"},
            {"vod_id": "v2", "vod_name": "正片", "vod_play_from": "主", "vod_play_url": "第1集$x.m3u8"}
        ]});
        let detail = to_detail(Some(&movie), "s");
        assert_eq!(detail["id"], "v2");
        assert_eq!(detail["folders"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn spider_action_bare_and_json() {
        assert_eq!(parse_spider_action("https://a.com/x")["web"]["url"], "https://a.com/x");
        let j = parse_spider_action(r#"{"code":0,"msg":"ok","web":{"url":"https://a.com","mode":"view","cookie":[{"keys":["k"],"url":"https://a.com/c"}]}}"#);
        assert_eq!(j["msg"], "ok");
        assert_eq!(j["web"]["mode"], "view");
        assert_eq!(j["web"]["cookies"][0]["keys"][0], "k");
        assert_eq!(parse_spider_action(r#"{"code":1,"msg":"err"}"#)["msg"], "");
        assert!(parse_spider_action("<html>")["web"].is_null());
    }

    #[test]
    fn parse_xml_basic() {
        let xml = r#"<rss><class><ty id="1" flag="m">电影</ty></class><list page="2" pagecount="5"><video><id>7</id><name>测试</name><dl><dd flag="主">第1集$a.mp4</dd></dl></video></list></rss>"#;
        let body = parse(xml, 0);
        assert_eq!(body["classes"][0]["name"], "电影");
        assert_eq!(body["movie"]["page"], 2);
        assert_eq!(body["movie"]["videos"][0]["name"], "测试");
        assert_eq!(body["movie"]["videos"][0]["urlFlags"][0]["flag"], "主");
    }
}
