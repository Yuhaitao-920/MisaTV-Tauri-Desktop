//! Kazumi 规则源发现 / 搜索 / 章节解析（对齐上游 `lib/services/kazumi/kazumi_source.dart`）。
//!
//! 本模块实现真实可测的解析与取数：
//! - JSONPath 子集（`$`、`.`、`..`、`[n]`、`*`），覆盖 Kazumi 官方规则写法；
//! - 搜索 JSON / 章节 JSON（`$$$` 分线路、`#` 分集、第一个 `$` 分名称与地址）；
//! - 搜索 HTML / 章节 HTML（轻量 XPath 子集，支持 `.//` / `. /` / `//tag[@attr='v']`）；
//! - B 站番剧日历、Bangumi 本季番剧与热门榜（含 wsrv.nl 图片代理与周几分类）。

use std::collections::HashSet;
use std::time::Duration;

use regex::Regex;
use serde_json::{json, Value};

const KAZUMI_MIRROR: &str = "https://api.kazumi.fyi";
const BILI_TIMELINE_URL: &str = "https://api.bilibili.com/pgc/web/timeline?types=1&before=6&after=6";
const WEEKDAY_NAMES: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
(KHTML, like Gecko) Chrome/126.0.6478.61 Safari/537.36";

fn http() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())
}

fn s<'a>(v: Option<&'a Value>, key: &str) -> &'a str {
    v.and_then(|x| x.get(key)).and_then(Value::as_str).unwrap_or("")
}

fn text_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(x)) => x.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

/// 轻量 JSONPath：`$.data.list`、`data[0].name`、`$..title`、`data.*`。
pub fn json_values(root: &Value, path: &str) -> Vec<Value> {
    let p = path.trim();
    if p.is_empty() || root.is_null() {
        return Vec::new();
    }
    let mut segments: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut bracket = false;
    let mut chars = p.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '[' => { bracket = true; if !cur.is_empty() { segments.push(std::mem::take(&mut cur)); } }
            ']' => { bracket = false; if !cur.is_empty() { segments.push(std::mem::take(&mut cur)); cur.clear(); } }
            '.' if !bracket => {
                if chars.peek() == Some(&'.') {
                    chars.next();
                    if !cur.is_empty() { segments.push(std::mem::take(&mut cur)); }
                    segments.push("..".to_string());
                } else if !cur.is_empty() {
                    segments.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() { segments.push(cur); }
    let mut current = vec![root.clone()];
    for seg in segments {
        let seg = seg.trim();
        if seg.is_empty() || seg == "$" || seg == "@" {
            continue;
        }
        if seg == ".." {
            let mut next = Vec::new();
            collect_descendants(root, &mut next);
            current = next;
            continue;
        }
        let mut next = Vec::new();
        for node in current {
            if seg == "*" {
                match node {
                    Value::Array(arr) => next.extend(arr.iter().cloned()),
                    Value::Object(map) => next.extend(map.values().cloned()),
                    _ => {}
                }
                continue;
            }
            if let Ok(idx) = seg.parse::<usize>() {
                if let Value::Array(arr) = node {
                    if let Some(item) = arr.get(idx) { next.push(item.clone()); }
                }
                continue;
            }
            match node {
                Value::Object(map) => {
                    if let Some(item) = map.get(seg) { next.push(item.clone()); }
                }
                Value::Array(arr) => {
                    for item in arr {
                        if let Some(found) = item.get(seg) { next.push(found.clone()); }
                    }
                }
                _ => {}
            }
        }
        current = next;
    }
    current
}

fn collect_descendants(node: &Value, out: &mut Vec<Value>) {
    match node {
        Value::Object(map) => {
            for (k, v) in map {
                if k != ".." { out.push(v.clone()); }
                collect_descendants(v, out);
            }
        }
        Value::Array(arr) => {
            for v in arr {
                collect_descendants(v, out);
            }
        }
        _ => {}
    }
}

pub fn json_items(root: &Value, path: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for v in json_values(root, path) {
        match v {
            Value::Array(arr) => out.extend(arr),
            other => out.push(other),
        }
    }
    out
}

pub fn json_strings(root: &Value, path: &str) -> Vec<String> {
    let mut out = Vec::new();
    for v in json_values(root, path) {
        match v {
            Value::Array(arr) => {
                for item in arr {
                    let t = text_of(Some(&item));
                    if !t.is_empty() { out.push(t); }
                }
            }
            other => {
                let t = text_of(Some(&other));
                if !t.is_empty() { out.push(t); }
            }
        }
    }
    out
}

pub fn json_string(root: &Value, path: &str) -> String {
    json_values(root, path)
        .into_iter()
        .next()
        .map(|v| match v {
            Value::Object(_) | Value::Array(_) => String::new(),
            other => text_of(Some(&other)),
        })
        .unwrap_or_default()
}

pub fn fill_template(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("@{k}"), v);
    }
    out
}

pub fn absolute_url(base: &str, href: &str) -> String {
    let value = href.trim();
    if value.is_empty() {
        return String::new();
    }
    let Ok(base_uri) = reqwest::Url::parse(base.trim()) else {
        return value.to_string();
    };
    let Ok(resolved) = base_uri.join(value) else {
        return value.to_string();
    };
    if resolved.scheme() == "http" && base_uri.scheme() == "https" && resolved.host_str() == base_uri.host_str() {
        let mut upgraded = resolved;
        let _ = upgraded.set_scheme("https");
        return upgraded.to_string();
    }
    resolved.to_string()
}

fn looks_like_url(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() { return false; }
    if v.starts_with("//") { return true; }
    let low = v.to_ascii_lowercase();
    ["https:", "http:", "magnet:", "thunder:", "ftp:", "ed2k:", "/", "#", "javascript:"]
        .iter()
        .any(|p| low.starts_with(p))
}

pub fn normalize_xpath(selector: &str) -> String {
    let v = selector.trim();
    if v.is_empty() { return String::new(); }
    if let Some(rest) = v.strip_prefix(".//") { return format!("/{rest}"); }
    if let Some(rest) = v.strip_prefix("./") { return format!("/{rest}"); }
    if v.starts_with('/') { v.to_string() } else { format!("//{v}") }
}

/// 轻量 HTML XPath 节点提取：支持 `//tag`、`//tag[@attr='val']`、`@attr`、`text()`。
/// 只做单节点取文本/属性，不构建完整 DOM（无额外依赖）。
fn xpath_first_match<'a>(html: &'a str, selector: &str) -> Option<(usize, usize, String)> {
    let norm = normalize_xpath(selector);
    if norm.is_empty() { return None; }
    let attr_re = Regex::new(r#"\[@([a-zA-Z0-9_-]+)\s*=\s*['"]([^'"]*)['"]\]"#).ok()?;
    let text_suffix = norm.ends_with("/text()");
    let attr_suffix = Regex::new(r"/@([a-zA-Z0-9_-]+)$").ok()?.captures(&norm)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()));
    let mut core = norm.as_str();
    if text_suffix { core = core.trim_end_matches("/text()"); }
    if let Some(ref a) = attr_suffix {
        core = core.trim_end_matches(&format!("/@{a}"));
    }
    let parts: Vec<&str> = core.split('/').filter(|p| !p.is_empty()).collect();
    let tag = parts.last().copied().unwrap_or("");
    if tag.is_empty() || tag == "*" { return None; }
    let filter = attr_re.captures(core).map(|c| (c[1].to_string(), c[2].to_string()));
    let tag_clean = tag.split('[').next().unwrap_or(tag);
    let open_re = Regex::new(&format!(r"(?i)<{tag_clean}\b([^>]*)>")).ok()?;
    let close_re = Regex::new(&format!(r"(?i)</{tag_clean}\s*>")).ok()?;
    let mut from = 0usize;
    while let Some(m) = open_re.captures(&html[from..]) {
        let abs = from + m.get(0).unwrap().start();
        let attrs = m.get(1).map(|g| g.as_str()).unwrap_or("");
        if let Some((ref k, ref v)) = filter {
            let needle = format!("{k}=\"{v}\"");
            let needle2 = format!("{k}='{v}'");
            if !attrs.contains(&needle) && !attrs.contains(&needle2) {
                from = abs + m.get(0).unwrap().len();
                continue;
            }
        }
        let body_start = abs + m.get(0).unwrap().len();
        let end = close_re
            .find(&html[body_start..])
            .map(|c| body_start + c.end())
            .unwrap_or(html.len().min(body_start + 20000));
        let body = &html[body_start..end];
        let value = if let Some(ref attr) = attr_suffix {
            let re = Regex::new(&format!(r#"(?i)\b{attr}\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#)).ok()?;
            re.captures(attrs)
                .map(|c| c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3)).map(|g| g.as_str()).unwrap_or(""))
                .unwrap_or("")
                .to_string()
        } else if text_suffix {
            strip_tags(body)
        } else {
            strip_tags(body)
        };
        return Some((abs, end, value.trim().to_string()));
    }
    None
}

fn strip_tags(raw: &str) -> String {
    let no_tags = Regex::new(r"(?is)<[^>]+>").unwrap().replace_all(raw, " ").into_owned();
    no_tags
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn xpath_nodes<'a>(html: &'a str, selector: &str) -> Vec<(usize, usize, String, String)> {
    // 返回 (start, end, text, attrs)；针对 `//li[@class='...']` 列表节点。
    let norm = normalize_xpath(selector);
    if norm.is_empty() { return Vec::new(); }
    let mut out = Vec::new();
    let attr_re = Regex::new(r#"\[@([a-zA-Z0-9_-]+)\s*=\s*['"]([^'"]*)['"]\]"#).unwrap();
    let parts: Vec<&str> = norm.split('/').filter(|p| !p.is_empty()).collect();
    let Some(last) = parts.last() else { return out; };
    let tag = last.split('[').next().unwrap_or("");
    if tag.is_empty() || tag == "*" { return out; }
    let filter = attr_re.captures(last).map(|c| (c[1].to_string(), c[2].to_string()));
    let open_re = match Regex::new(&format!(r"(?i)<{tag}\b([^>]*)>")) { Ok(r) => r, Err(_) => return out };
    let close_re = match Regex::new(&format!(r"(?i)</{tag}\s*>")) { Ok(r) => r, Err(_) => return out };
    let mut from = 0usize;
    while let Some(m) = open_re.captures(&html[from..]) {
        let abs = from + m.get(0).unwrap().start();
        let attrs = m.get(1).map(|g| g.as_str()).unwrap_or("");
        if let Some((ref k, ref v)) = filter {
            let n1 = format!("{k}=\"{v}\"");
            let n2 = format!("{k}='{v}'");
            if !attrs.contains(&n1) && !attrs.contains(&n2) {
                from = abs + m.get(0).unwrap().len();
                continue;
            }
        }
        let body_start = abs + m.get(0).unwrap().len();
        let end = close_re.find(&html[body_start..])
            .map(|c| body_start + c.end())
            .unwrap_or(html.len().min(body_start + 20000));
        out.push((abs, end, strip_tags(&html[body_start..end]), attrs.to_string()));
        from = end;
        if out.len() >= 500 { break; }
    }
    out
}

fn node_attr(attrs: &str, keys: &[&str]) -> String {
    for k in keys {
        let pat = format!(r#"(?i)\b{k}\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#);
        if let Ok(re) = Regex::new(&pat) {
            if let Some(c) = re.captures(attrs) {
                let v = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3))
                    .map(|m| m.as_str().trim()).unwrap_or("");
                if !v.is_empty() { return v.to_string(); }
            }
        }
    }
    String::new()
}

pub fn parse_search_json(rule: &Value, root: &Value, source_key: &str, source_name: &str) -> Vec<Value> {
    let api = match rule.get("searchApi") { Some(v @ Value::Object(_)) => v, _ => return Vec::new() };
    let list_path = s(Some(api), "listPath");
    let name_path = s(Some(api), "namePath");
    let source_path = s(Some(api), "sourcePath");
    let template = s(Some(api), "sourceTemplate");
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in json_items(root, &list_path) {
        let name = json_string(&entry, &name_path);
        let source = json_string(&entry, &source_path);
        let id = if !template.is_empty() {
            fill_template(&template, &[("source", &source)])
        } else {
            source
        };
        if name.is_empty() || id.is_empty() || !seen.insert(id.clone()) { continue; }
        out.push(json!({
            "id": id, "name": name, "sourceKey": source_key,
            "sourceName": source_name, "tag": source_key,
        }));
    }
    out
}

pub fn parse_search_html(rule: &Value, page_url: &str, html: &str, source_key: &str, source_name: &str) -> Vec<Value> {
    let list_sel = s(Some(rule), "searchList");
    let name_sel = s(Some(rule), "searchName");
    let result_sel = s(Some(rule), "searchResult");
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (start, end, _, attrs) in xpath_nodes(html, &list_sel) {
        let scope = &html[start..end];
        let name = xpath_first_match(scope, &name_sel)
            .map(|(_, _, t)| t)
            .unwrap_or_default();
        let href = if result_sel.is_empty() {
            node_attr(&attrs, &["href", "data-href", "data-url", "src"])
        } else {
            let mut found = String::new();
            if result_sel.contains("/@") {
                found = xpath_first_match(scope, &result_sel)
                    .map(|(_, _, t)| t)
                    .filter(|v| looks_like_url(v))
                    .unwrap_or_default();
            } else {
                for attr in ["href", "data-href", "data-url", "src"] {
                    if let Some(v) = xpath_first_match(scope, &format!("{result_sel}/@{attr}"))
                        .map(|(_, _, t)| t)
                        .filter(|v| looks_like_url(v))
                    {
                        found = v;
                        break;
                    }
                }
            }
            if found.is_empty() {
                xpath_first_match(scope, &result_sel)
                    .map(|(_, _, t)| t)
                    .filter(|v| looks_like_url(v))
                    .unwrap_or_else(|| node_attr(&attrs, &["href", "data-href", "data-url", "src"]))
            } else {
                found
            }
        };
        let url = absolute_url(page_url, &href);
        if name.is_empty() || url.is_empty() || !seen.insert(url.clone()) { continue; }
        out.push(json!({
            "id": url, "name": name, "sourceKey": source_key,
            "sourceName": source_name, "tag": source_key,
        }));
    }
    out
}

pub fn parse_chapter_json(rule: &Value, root: &Value) -> Vec<Value> {
    let api = match rule.get("chapterApi") { Some(v @ Value::Object(_)) => v, _ => return Vec::new() };
    let road_sep = s(Some(api), "roadSeparator");
    let ep_sep = s(Some(api), "episodeSeparator");
    let field_sep = s(Some(api), "fieldSeparator");
    let road_sep = if road_sep.is_empty() { "$$$" } else { road_sep };
    let ep_sep = if ep_sep.is_empty() { "#" } else { ep_sep };
    let field_sep = if field_sep.is_empty() { "$" } else { field_sep };
    let names = json_strings(root, &s(Some(api), "roadNamesPath"))
        .into_iter()
        .flat_map(|n| n.split(road_sep).map(|x| x.trim().to_string()).collect::<Vec<_>>())
        .filter(|n| !n.is_empty())
        .collect::<Vec<_>>();
    let road_values = json_strings(root, &s(Some(api), "roadEpisodesPath"));
    if road_values.is_empty() { return Vec::new(); }
    let mut roads = Vec::new();
    let mut used = HashSet::new();
    let mut road_index = 0usize;
    for raw_road in road_values.iter().flat_map(|v| v.split(road_sep)) {
        let mut episodes = Vec::new();
        for raw_ep in raw_road.split(ep_sep) {
            let mut fields = raw_ep.split(field_sep);
            let Some(name) = fields.next() else { continue };
            let url = fields.collect::<Vec<_>>().join(field_sep);
            let url = url.trim();
            if url.is_empty() { continue; }
            let name = name.trim();
            episodes.push(json!({
                "name": if name.is_empty() { format!("第{}集", episodes.len() + 1) } else { name.to_string() },
                "url": url,
            }));
        }
        if episodes.is_empty() { road_index += 1; continue; }
        let base_name = names.get(road_index).cloned()
            .unwrap_or_else(|| format!("线路{}", roads.len() + 1));
        let mut unique = base_name.clone();
        let mut suffix = 2usize;
        while !used.insert(unique.clone()) {
            unique = format!("{base_name} {suffix}");
            suffix += 1;
        }
        roads.push(json!({ "name": unique, "episodes": episodes }));
        road_index += 1;
    }
    roads
}

pub fn parse_chapter_html(rule: &Value, page_url: &str, html: &str) -> Vec<Value> {
    let roads_sel = s(Some(rule), "chapterRoads");
    let result_sel = s(Some(rule), "chapterResult");
    let mut roads = Vec::new();
    let mut used = HashSet::new();
    for (i, (start, end, _, attrs)) in xpath_nodes(html, &roads_sel).into_iter().enumerate() {
        let scope = &html[start..end];
        let mut episodes = Vec::new();
        let mut seen = HashSet::new();
        for (_, _, text, link_attrs) in xpath_nodes(scope, &result_sel) {
            let href = node_attr(&link_attrs, &["href", "data-href", "data-url", "src"]);
            let url = absolute_url(page_url, &href);
            if url.is_empty() || !seen.insert(url.clone()) { continue; }
            episodes.push(json!({
                "name": if text.is_empty() { format!("第{}集", episodes.len() + 1) } else { text },
                "url": url,
            }));
        }
        if episodes.is_empty() { continue; }
        let base = node_attr(&attrs, &["data-name", "name", "title"]);
        let base = if base.is_empty() { format!("线路{}", i + 1) } else { base };
        let mut unique = base.clone();
        let mut suffix = 2usize;
        while !used.insert(unique.clone()) {
            unique = format!("{base} {suffix}");
            suffix += 1;
        }
        roads.push(json!({ "name": unique, "episodes": episodes }));
    }
    roads
}

pub fn parse_bili_timeline(root: &Value, source_key: &str, source_name: &str, day_id: &str) -> Vec<Value> {
    let days = root.get("result").unwrap_or(root);
    let Some(days) = days.as_array() else { return Vec::new() };
    let wanted = day_id.trim().to_ascii_lowercase();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for day in days {
        let weekday = text_of(day.get("day_of_week")).parse::<i64>().unwrap_or(0);
        let key = format!("day{weekday}");
        if !wanted.is_empty() && key != wanted { continue; }
        let Some(eps) = day.get("episodes").and_then(Value::as_array) else { continue };
        for item in eps {
            let name = s(Some(item), "title").trim().to_string();
            if name.is_empty() || !seen.insert(name.clone()) { continue; }
            out.push(json!({
                "id": name, "name": name,
                "pic": s(Some(item), "cover"),
                "remarks": s(Some(item), "pub_index"),
                "type": "动画",
                "sourceKey": source_key, "sourceName": source_name, "tag": source_key,
            }));
        }
    }
    out
}

pub fn bangumi_image(images: Option<&Value>) -> String {
    let Some(map) = images.and_then(Value::as_object) else { return String::new() };
    let mut url = String::new();
    for key in ["common", "large", "medium", "grid", "small"] {
        if let Some(v) = map.get(key).and_then(Value::as_str) {
            if !v.trim().is_empty() { url = v.trim().to_string(); break; }
        }
    }
    if url.is_empty() { return url; }
    if let Ok(uri) = reqwest::Url::parse(&url) {
        if matches!(uri.host_str(), Some("lain.bgm.tv" | "api.bgm.tv")) {
            let source = format!("{}{}", uri.host_str().unwrap_or(""), uri.path());
            return format!("https://wsrv.nl/?url={}", percent_encode_simple(&source));
        }
    }
    url
}

fn percent_encode_simple(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn bangumi_item(subject: &Value, source_key: &str, source_name: &str) -> Option<Value> {
    let subject = subject.get("subject").unwrap_or(subject);
    let cn = s(Some(subject), "nameCN");
    let cn_lower = s(Some(subject), "name_cn");
    let name = if !cn.trim().is_empty() { cn } else if !cn_lower.trim().is_empty() { cn_lower } else { s(Some(subject), "name") };
    let name = name.trim();
    if name.is_empty() { return None; }
    let date = s(Some(subject), "date");
    let year = if date.len() >= 4 { date[..4].to_string() } else {
        let info = subject.get("info").map(|v| v.to_string()).unwrap_or_default();
        Regex::new(r"(\d{4})年").ok()
            .and_then(|re| re.captures(&info).map(|c| c[1].to_string()))
            .unwrap_or_default()
    };
    let score = subject.get("rating").and_then(|r| r.get("score"))
        .and_then(Value::as_f64).unwrap_or(0.0);
    let remarks = if score > 0.0 { format!("{score:.1}分") } else { String::new() };
    Some(json!({
        "id": name, "name": name,
        "pic": bangumi_image(subject.get("images")),
        "remarks": remarks, "year": year, "type": "动画",
        "sourceKey": source_key, "sourceName": source_name, "tag": source_key,
    }))
}

pub fn parse_bangumi_season(root: &Value, source_key: &str, source_name: &str, day_id: &str) -> Vec<Value> {
    let Some(days) = root.as_array() else { return Vec::new() };
    let wanted = day_id.trim().to_ascii_lowercase();
    let mut out = Vec::new();
    for day in days {
        let weekday = text_of(day.get("day_of_week")).parse::<i64>().unwrap_or(0);
        if !wanted.is_empty() && format!("day{weekday}") != wanted { continue; }
        if let Some(subjects) = day.get("subjects").and_then(Value::as_array) {
            for raw in subjects {
                if let Some(item) = bangumi_item(raw, source_key, source_name) { out.push(item); }
            }
        }
    }
    out
}

pub fn parse_bangumi_subjects(root: &Value, source_key: &str, source_name: &str) -> Vec<Value> {
    let list = root.get("data").unwrap_or(root);
    let Some(list) = list.as_array() else { return Vec::new() };
    list.iter().filter_map(|raw| bangumi_item(raw, source_key, source_name)).collect()
}

pub fn weekday_classes(season_days: &[Value], bili_days: &[Value]) -> Vec<Value> {
    let mut has = [false; 7];
    for day in season_days {
        let n = text_of(day.get("day_of_week")).parse::<usize>().unwrap_or(0);
        if (1..=7).contains(&n) && day.get("subjects").and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false) {
            has[n - 1] = true;
        }
    }
    for day in bili_days {
        let n = text_of(day.get("day_of_week")).parse::<usize>().unwrap_or(0);
        if (1..=7).contains(&n) && day.get("episodes").and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false) {
            has[n - 1] = true;
        }
    }
    has.iter().enumerate()
        .filter(|(_, present)| **present)
        .map(|(i, _)| json!({ "id": format!("day{}", i + 1), "name": WEEKDAY_NAMES[i] }))
        .collect()
}

pub fn season_range(year: i32, month: u32) -> (String, String) {
    let start_month = ((month.saturating_sub(1)) / 3) * 3 + 1;
    let end_month = start_month + 3;
    let end_year = if end_month > 12 { year + 1 } else { year };
    let norm_end = if end_month > 12 { end_month - 12 } else { end_month };
    (
        format!("{year:04}-{}", format!("{start_month:02}-01")),
        format!("{end_year:04}-{norm_end:02}-01"),
    )
}

async fn get_json(client: &reqwest::Client, url: &str) -> Result<Value, String> {
    let resp = client.get(url).header("User-Agent", UA).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    let text = resp.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| format!("JSON 解析失败: {e}"))
}

pub async fn fetch_bili_timeline(day_id: &str) -> Result<Vec<Value>, String> {
    let client = http()?;
    let root = get_json(&client, BILI_TIMELINE_URL).await?;
    Ok(parse_bili_timeline(&root, "kazumi", "Kazumi", day_id))
}

pub async fn fetch_bangumi_season(day_id: &str) -> Result<Vec<Value>, String> {
    let client = http()?;
    let url = format!("{KAZUMI_MIRROR}/kazumi/v1/calendar/season");
    let root = get_json(&client, &url).await?;
    Ok(parse_bangumi_season(&root, "kazumi", "Kazumi", day_id))
}

pub async fn fetch_bangumi_subjects() -> Result<Vec<Value>, String> {
    let client = http()?;
    let url = format!("{KAZUMI_MIRROR}/kazumi/v1/popular/subjects");
    let root = get_json(&client, &url).await?;
    Ok(parse_bangumi_subjects(&root, "kazumi", "Kazumi"))
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    let rule = q.get("rule").unwrap_or(&Value::Null);
    let key = s(Some(q), "sourceKey");
    let name = s(Some(q), "sourceName");
    match action {
        "jsonValues" => json!({ "values": json_values(q.get("json").unwrap_or(&Value::Null), s(Some(q), "path")) }),
        "parseSearchJson" => json!({ "items": parse_search_json(rule, q.get("json").unwrap_or(&Value::Null), &key, &name) }),
        "parseSearchHtml" => json!({ "items": parse_search_html(rule, s(Some(q), "pageUrl"), s(Some(q), "html"), &key, &name) }),
        "parseChapterJson" => json!({ "roads": parse_chapter_json(rule, q.get("json").unwrap_or(&Value::Null)) }),
        "parseChapterHtml" => json!({ "roads": parse_chapter_html(rule, s(Some(q), "pageUrl"), s(Some(q), "html")) }),
        "parseBiliTimeline" => json!({ "items": parse_bili_timeline(q.get("json").unwrap_or(&Value::Null), &key, &name, s(Some(q), "dayId")) }),
        "parseBangumiSeason" => json!({ "items": parse_bangumi_season(q.get("json").unwrap_or(&Value::Null), &key, &name, s(Some(q), "dayId")) }),
        "parseBangumiSubjects" => json!({ "items": parse_bangumi_subjects(q.get("json").unwrap_or(&Value::Null), &key, &name) }),
        "weekdayClasses" => {
            let days = |k: &str| q.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "classes": weekday_classes(&days("seasonDays"), &days("biliDays")) })
        }
        "seasonRange" => {
            let (start, end) = season_range(
                q.get("year").and_then(Value::as_i64).unwrap_or(2026) as i32,
                q.get("month").and_then(Value::as_u64).unwrap_or(1) as u32,
            );
            json!({ "start": start, "end": end })
        }
        _ => json!({ "error": "unknown kazumi_source action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsonpath_subset_reads_nested_and_wildcard() {
        let root = json!({"data": {"list": [{"title":"A"}, {"title":"B"}], "id": 7}});
        assert_eq!(json_string(&root, "$.data.id"), "7");
        assert_eq!(json_items(&root, "$.data.list").len(), 2);
        assert_eq!(json_strings(&root, "$.data.list[*].title"), vec!["A", "B"]);
        assert_eq!(json_strings(&root, "$..title"), vec!["A", "B"]);
    }

    #[test]
    fn parse_search_json_dedups_and_fills_template() {
        let rule = json!({"searchApi": {
            "listPath": "$.list", "namePath": "$.title", "sourcePath": "$.id",
            "sourceTemplate": "https://example.com/watch/@source"
        }});
        let root = json!({"list": [
            {"title":"番剧一","id":"123"},
            {"title":"番剧一","id":"123"},
            {"title":"番剧二","id":"456"}
        ]});
        let items = parse_search_json(&rule, &root, "kz", "Kazumi");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["id"], "https://example.com/watch/123");
        assert_eq!(items[0]["sourceKey"], "kz");
    }

    #[test]
    fn parse_chapter_json_delimited_roads() {
        let rule = json!({"chapterApi": {
            "roadNamesPath": "$.roads", "roadEpisodesPath": "$.episodes",
            "roadSeparator": "$$$", "episodeSeparator": "#", "fieldSeparator": "$"
        }});
        let root = json!({"roads": ["主线路$$$备用"], "episodes": [
            "第1集$m3u8://a$$$第1集$m3u8://b#第2集$m3u8://c"
        ]});
        let roads = parse_chapter_json(&rule, &root);
        assert_eq!(roads.len(), 2);
        assert_eq!(roads[0]["name"], "主线路");
        assert_eq!(roads[0]["episodes"][0]["url"], "m3u8://a");
        assert_eq!(roads[1]["episodes"][1]["name"], "第2集");
    }

    #[test]
    fn parse_bili_and_bangumi_items() {
        let bili = json!({"result": [{"day_of_week": 1, "episodes": [
            {"title":"某番","cover":"https://img/a.jpg","pub_index":"更新至第3集"}
        ]}]});
        let items = parse_bili_timeline(&bili, "kz", "Kazumi", "day1");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["remarks"], "更新至第3集");
        assert!(parse_bili_timeline(&bili, "kz", "Kazumi", "day2").is_empty());
        let season = json!([{"day_of_week": 3, "subjects": [{"subject": {
            "nameCN":"中文名","date":"2026-01-01","rating":{"score":8.5},
            "images":{"common":"https://lain.bgm.tv/pic/cover/l/x.jpg"}
        }}]}]);
        let s = parse_bangumi_season(&season, "kz", "Kazumi", "day3");
        assert_eq!(s[0]["name"], "中文名");
        assert_eq!(s[0]["remarks"], "8.5分");
        assert!(s[0]["pic"].as_str().unwrap().starts_with("https://wsrv.nl/"));
    }

    #[test]
    fn weekday_and_season_range() {
        let days = vec![json!({"day_of_week": 2, "subjects": [{"id": 1}]})];
        let classes = weekday_classes(&days, &[]);
        assert_eq!(classes, vec![json!({"id":"day2","name":"周二"})]);
        assert_eq!(season_range(2026, 1), ("2026-01-01".into(), "2026-04-01".into()));
        assert_eq!(season_range(2026, 11), ("2026-10-01".into(), "2027-01-01".into()));
    }

    #[test]
    fn parse_search_html_basic() {
        let rule = json!({"searchList": "//li[@class='item']", "searchName": ".//h3", "searchResult": ".//a"});
        let html = r#"<ul><li class="item"><h3>测试番剧</h3><a href="/watch/42">详情</a></li></ul>"#;
        let items = parse_search_html(&rule, "https://example.com/list?q=a", html, "kz", "Kazumi");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["name"], "测试番剧");
        assert_eq!(items[0]["id"], "https://example.com/watch/42");
    }
}
