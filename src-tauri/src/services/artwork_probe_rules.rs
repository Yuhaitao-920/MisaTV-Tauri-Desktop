//! 对齐上游 `services/artwork/artwork_service.dart` 纯函数：360 图片解析、相关性、横图仲裁与标题匹配键。
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn num(v: &Value, key: &str) -> f64 {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(t)) => t.parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

pub fn to_half_width(text: &str) -> String {
    text.chars().map(|c| {
        let cp = c as u32;
        if cp == 0x3000 { ' ' }
        else if (0xFF01..=0xFF5E).contains(&cp) { char::from_u32(cp - 0xFEE0).unwrap_or(c) }
        else { c }
    }).collect()
}

pub fn relevance_key(raw: &str) -> String {
    let re = regex::Regex::new(r#"[\s·・\-—_.,，。:：;；!！?？'"“”‘’()（）\[\]【】<>《》/\\|]+"#).unwrap();
    re.replace_all(&to_half_width(raw).to_lowercase(), "").into_owned()
}

pub fn title_match_key(raw: &str) -> String {
    let mut text = to_half_width(&super::artwork_metadata::drama_title(raw));
    if text.is_empty() {
        text = to_half_width(raw.trim());
    }
    let tag_re = regex::Regex::new(r"<[^>]*>").unwrap();
    text = tag_re.replace_all(&text, " ").into_owned();
    let book_re = regex::Regex::new(r"《([^》]{1,80})》").unwrap();
    if let Some(c) = book_re.captures(&text) {
        text = c[1].to_string();
    }
    text = text.to_lowercase();
    let dub_re = regex::Regex::new(r"(中配版|粤配版|国语版|日语版|台配版|中配|粤配|国语|日语|台配)").unwrap();
    text = dub_re.replace_all(&text, "").into_owned();
    text.chars().filter(|c| !c.is_whitespace() && !c.is_ascii_punctuation() && !is_punct_or_symbol(*c)).collect()
}

fn is_punct_or_symbol(c: char) -> bool {
    // 覆盖常见 Unicode 标点与符号；ASCII 标点由 is_ascii_punctuation 判定。
    let cp = c as u32;
    matches!(cp,
        0x2000..=0x206F | 0x3000..=0x303F | 0xFF00..=0xFF0F | 0xFF1A..=0xFF20 |
        0xFF3B..=0xFF40 | 0xFF5B..=0xFF65 | 0x00A1..=0x00BF | 0x2010..=0x2027)
}

pub fn metadata_year(raw: &str) -> String {
    let re = regex::Regex::new(r"(19|20)\d{2}").unwrap();
    re.find_iter(raw).last().map(|m| m.as_str().to_string()).unwrap_or_default()
}

fn cn2num(token: &str) -> i64 {
    let digits = |c: char| -> i64 {
        match c {
            '一' => 1, '二' | '两' => 2, '三' => 3, '四' => 4, '五' => 5,
            '六' => 6, '七' => 7, '八' => 8, '九' => 9,
            _ => 0,
        }
    };
    if !token.is_empty() && token.bytes().all(|b| b.is_ascii_digit()) {
        return token.parse::<i64>().unwrap_or(0);
    }
    let re = regex::Regex::new(r"^([一二三四五六七八九]?)(十?)([一二三四五六七八九]?)$").unwrap();
    let Some(c) = re.captures(token) else { return 0 };
    let head = c.get(1).map(|m| m.as_str()).unwrap_or("");
    let ten = c.get(2).map(|m| m.as_str()).unwrap_or("");
    let tail = c.get(3).map(|m| m.as_str()).unwrap_or("");
    if head.is_empty() && ten.is_empty() && tail.is_empty() {
        return 0;
    }
    let tens = if !ten.is_empty() {
        if head.is_empty() { 10 } else { digits(head.chars().next().unwrap()) * 10 }
    } else { 0 };
    let ones = if tail.is_empty() { 0 } else { digits(tail.chars().next().unwrap()) };
    let value = tens + ones;
    if value > 0 { value } else { digits(head.chars().next().unwrap_or(' ')) }
}

pub fn so360_season_no(raw: &str) -> i64 {
    let re = regex::Regex::new(r"第\s*(\d+|[一二两三四五六七八九十]+)\s*[季部]").unwrap();
    re.captures(raw).map(|c| cn2num(&c[1])).unwrap_or(0)
}

pub fn so360_relevant_hit(query: &str, title: &str) -> bool {
    let q = relevance_key(query);
    let t = relevance_key(title);
    if q.is_empty() || t.is_empty() {
        return false;
    }
    let season = so360_season_no(query);
    if season > 0 && so360_season_no(title) != season {
        return false;
    }
    if t.contains(&q) || q.contains(&t) {
        return true;
    }
    let has_cjk = regex::Regex::new(r"[\u{3400}-\u{9fff}]").unwrap().is_match(&q);
    let min = if has_cjk { 4 } else { 6 };
    let (shorter, longer) = if q.chars().count() <= t.chars().count() { (&q, &t) } else { (&t, &q) };
    let s_chars: Vec<char> = shorter.chars().collect();
    for length in (min..=s_chars.len()).rev() {
        for i in 0..=s_chars.len() - length {
            let sub: String = s_chars[i..i + length].iter().collect();
            if longer.contains(&sub) {
                return true;
            }
        }
    }
    false
}

pub fn parse_so360(root: &Value) -> Vec<Value> {
    let Some(list) = root.get("list").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for raw in list {
        let url = s(raw, "img");
        let url = if url.is_empty() { s(raw, "thumb") } else { url }.trim().to_string();
        let lower = url.to_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            continue;
        }
        let title = s(raw, "title");
        let title = if title.is_empty() { s(raw, "litetitle") } else { title }.trim().to_string();
        let width = raw.get("width").and_then(Value::as_i64).unwrap_or(0);
        let height = raw.get("height").and_then(Value::as_i64).unwrap_or(0);
        out.push(json!({ "title": title, "url": url, "width": width, "height": height }));
    }
    out
}

fn looks_like_cover(title: &str) -> bool {
    let re = regex::Regex::new(r"(?i)封面|海报|横版|cover|poster").unwrap();
    re.is_match(title)
}

fn junk_cover_title(title: &str) -> bool {
    let re = regex::Regex::new(r"(解析|解说|拉片|混剪|剪辑|逐帧|盘点|影评|剧评|速看|一口气|图解|吐槽|花絮|预告|片段|特辑|采访|发布会|路透|饭拍|生图)").unwrap();
    re.is_match(title)
}

pub fn pick_so360_backdrop(candidates: &[Value], name: &str, year: &str) -> Option<Value> {
    let wanted = relevance_key(name);
    if wanted.is_empty() {
        return None;
    }
    let junk_re = regex::Regex::new(r"(?i)(游戏|攻略|下载|百度云|网盘|资源)").unwrap();
    let year_re = regex::Regex::new(r"(?:19|20)\d{2}").unwrap();
    let mut picked: Vec<Value> = Vec::new();
    for c in candidates {
        let w = num(c, "width");
        let h = num(c, "height");
        let ratio = if h > 0.0 { w / h } else { 0.0 };
        if w < 800.0 || h < 400.0 || ratio < 1.4 || ratio > 2.4 {
            continue;
        }
        let title = s(c, "title");
        if !relevance_key(title).contains(&wanted) || !so360_relevant_hit(name, title) {
            continue;
        }
        if junk_cover_title(title) || junk_re.is_match(title) {
            continue;
        }
        let url = s(c, "url");
        let host = url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_lowercase)).unwrap_or_default();
        if host.contains("hdslb.com") || host.contains("bilibili") || host.contains("baidu.com") || host.contains("bdstatic.com") {
            continue;
        }
        let wanted_year = year.trim();
        if !wanted_year.is_empty() {
            let years: std::collections::BTreeSet<String> = year_re.find_iter(title).map(|m| m.as_str().to_string()).collect();
            if !years.is_empty() && !years.contains(wanted_year) {
                continue;
            }
        }
        if picked.iter().any(|p| s(p, "url") == url) {
            continue;
        }
        picked.push(c.clone());
    }
    let score = |c: &Value| -> f64 {
        let title = s(c, "title");
        let w = num(c, "width");
        let h = num(c, "height").max(1.0);
        let mut v = 0.0;
        if looks_like_cover(title) { v += 25.0; }
        else if regex::Regex::new(r"(?i)剧照|横版|壁纸|still|backdrop").unwrap().is_match(title) { v += 10.0; }
        if regex::Regex::new(r"下载|百度云|网盘|资源").unwrap().is_match(title) { v -= 20.0; }
        v - ((w / h) - 16.0 / 9.0).abs()
    };
    picked.sort_by(|a, b| {
        let by_score = score(b).partial_cmp(&score(a)).unwrap_or(std::cmp::Ordering::Equal);
        if by_score != std::cmp::Ordering::Equal { by_score }
        else {
            let area = |c: &Value| num(c, "width") * num(c, "height");
            area(b).partial_cmp(&area(a)).unwrap_or(std::cmp::Ordering::Equal)
        }
    });
    picked.into_iter().next()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let empty = Vec::new();
    match action {
        "parseSo360" => json!({ "items": parse_so360(q.get("json").unwrap_or(&Value::Null)) }),
        "relevantHit" => json!({ "hit": so360_relevant_hit(s(q, "query"), s(q, "title")) }),
        "pickBackdrop" => {
            let items = q.get("items").and_then(Value::as_array).unwrap_or(&empty);
            json!({ "item": pick_so360_backdrop(items, s(q, "name"), s(q, "year")) })
        }
        "titleMatchKey" => json!({ "key": title_match_key(s(q, "title")) }),
        "seasonNo" => json!({ "season": so360_season_no(s(q, "title")) }),
        "metadataYear" => json!({ "year": metadata_year(s(q, "title")) }),
        _ => json!({ "error": "unknown artwork_probe_rules action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_filter_so360() {
        let raw = json!({ "list": [
            { "img": "https://img.so.com/1.jpg", "title": "庆余年 第二季 横版封面", "width": 1920, "height": 1080 },
            { "thumb": "ftp://bad", "title": "x" },
            { "img": "https://hdslb.com/2.jpg", "title": "庆余年 第二季 剧照", "width": 1920, "height": 1080 },
            { "img": "https://img.so.com/3.jpg", "title": "庆余年 第一季 剧照", "width": 1920, "height": 1080 },
            { "img": "https://img.so.com/4.jpg", "title": "庆余年 第二季 解说", "width": 1920, "height": 1080 },
            { "img": "https://img.so.com/5.jpg", "title": "庆余年 第二季 竖版", "width": 600, "height": 1000 }
        ]});
        let items = parse_so360(&raw);
        assert_eq!(items.len(), 5);
        let best = pick_so360_backdrop(&items, "庆余年 第二季", "").unwrap();
        assert_eq!(best["url"], "https://img.so.com/1.jpg");
    }

    #[test]
    fn season_and_relevance() {
        assert_eq!(so360_season_no("第4季"), 4);
        assert_eq!(so360_season_no("第十二部"), 12);
        assert!(!so360_relevant_hit("庆余年 第二季", "庆余年 第一季 剧照"));
        assert!(so360_relevant_hit("漫长的离别", "《漫长的离别》 剧照"));
    }

    #[test]
    fn title_match_key_folds_dub_and_punct() {
        let a = title_match_key("《庆余年：第二季》(中配版)");
        let b = title_match_key("庆余年 第二季");
        assert_eq!(a, b);
        assert_eq!(metadata_year("Show 2019 S02E01"), "2019");
    }
}
