//! B 站弹幕 XML / JSON 解析（对齐上游 `services/danmaku/danmaku_xml.dart`）。
//!
//! - 按响应首字符自动探测 XML / JSON；XML 支持自闭合 `<d/>`、属性顺序任意、单双引号、CDATA；
//! - 实体反转义顺序固定（先其它后 `&amp;`），避免二次转义；
//! - 数字采用 JS `parseFloat` / `parseInt` 前导数字口径；模式 7/8/9 脚本弹幕丢弃；
//! - 字号钳制 12..40，颜色转 `#rrggbb`，空内容丢弃。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

static NUMBER_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^\s*[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?").unwrap());
static INT_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\s*([+-]?\d+)").unwrap());
static SELF_CLOSING_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"<d\b([^>]*?)\/>").unwrap());
static D_ELEMENT_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?s)<d\b([^>]*)>(.*?)</d>").unwrap());
static P_ATTR_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?:^|\s)p\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());
static CDATA_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?s)<!\[CDATA\[(.*?)\]\]>").unwrap());

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn unescape_xml(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn js_parse_float(raw: &str) -> Option<f64> {
    NUMBER_RE
        .find(raw)
        .and_then(|m| m.as_str().trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
}

fn js_parse_int(raw: &str) -> Option<i64> {
    INT_RE
        .captures(raw)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
}

fn to_type(mode: i64) -> Option<&'static str> {
    match mode {
        1 | 2 | 3 | 6 => Some("scroll"),
        4 => Some("bottom"),
        5 => Some("top"),
        _ => None,
    }
}

fn to_hex_color(n: i64) -> String {
    let hex = format!("{:06x}", (n as u32) & 0xFFFFFF);
    format!("#{hex}")
}

fn clamp(v: i64, lo: i64, hi: i64) -> i64 {
    v.clamp(lo, hi)
}

fn item(time: f64, kind: &str, text: String, size: i64, color: String) -> Value {
    json!({ "time": time, "type": kind, "text": text, "size": size, "color": color })
}

pub fn parse_xml(xml: &str) -> Vec<Value> {
    let normalized = SELF_CLOSING_RE.replace_all(xml, "<d$1></d>");
    let mut out = Vec::new();
    for caps in D_ELEMENT_RE.captures_iter(&normalized) {
        let attrs = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let pm = match P_ATTR_RE.captures(attrs) {
            Some(m) => m,
            None => continue,
        };
        let p = pm.get(1).or_else(|| pm.get(2)).map(|m| m.as_str()).unwrap_or("");
        let parts: Vec<&str> = p.split(',').collect();
        let time = match parts.first().and_then(|x| js_parse_float(x)) {
            Some(t) => t,
            None => continue,
        };
        let mode = parts.get(1).and_then(|x| js_parse_int(x)).unwrap_or(0);
        let kind = match to_type(mode) {
            Some(k) => k,
            None => continue,
        };
        let size_raw = parts.get(2).and_then(|x| js_parse_int(x)).unwrap_or(25);
        let size = clamp(if size_raw == 0 { 25 } else { size_raw }, 12, 40);
        let color = to_hex_color(parts.get(3).and_then(|x| js_parse_int(x)).unwrap_or(0));
        let raw_body = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        let body = CDATA_RE.replace_all(raw_body, "$1");
        let text = unescape_xml(&body).replace('\r', "");
        if text.trim().is_empty() {
            continue;
        }
        out.push(item(time, kind, text, size, color));
    }
    out
}

pub fn parse_json_text(text: &str) -> Vec<Value> {
    let parsed: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr = if let Some(a) = parsed.as_array() {
        a.clone()
    } else if let Some(a) = parsed.get("comments").and_then(Value::as_array) {
        a.clone()
    } else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for c in arr {
        let p = match c.get("p").and_then(Value::as_str) {
            Some(v) => v,
            None => continue,
        };
        let parts: Vec<&str> = p.split(',').collect();
        let time = match parts.first().and_then(|x| js_parse_float(x)) {
            Some(t) => t,
            None => continue,
        };
        let kind = match to_type(parts.get(1).and_then(|x| js_parse_int(x)).unwrap_or(0)) {
            Some(k) => k,
            None => continue,
        };
        let color = to_hex_color(parts.get(2).and_then(|x| js_parse_int(x)).unwrap_or(16777215));
        let content = c.get("m").and_then(Value::as_str).unwrap_or("");
        if content.trim().is_empty() {
            continue;
        }
        out.push(item(time, kind, content.to_string(), 25, color));
    }
    out
}

pub fn parse_response(text: &str) -> Vec<Value> {
    let t = text.trim();
    if t.is_empty() {
        return Vec::new();
    }
    if t.starts_with('<') {
        parse_xml(t)
    } else {
        parse_json_text(t)
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "unescapeXml" => json!({ "text": unescape_xml(s(q, "text")) }),
        "parseXml" => {
            let items = parse_xml(s(q, "xml"));
            json!({ "items": items, "count": items.len() })
        }
        "parseJson" => {
            let items = parse_json_text(s(q, "json"));
            json!({ "items": items, "count": items.len() })
        }
        "parseResponse" => {
            let items = parse_response(s(q, "text"));
            json!({ "items": items, "count": items.len() })
        }
        _ => json!({ "error": "unknown danmaku_xml action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn xml_attributes_cdata_and_entities() {
        let xml = r#"<i><d p="1.5,1,25,16777215,0" >&lt;hello&gt; &amp; world</d><d p='2.0,7,25,0'/><d p="3.0,5,999,255"><![CDATA[顶]]></d></i>"#;
        let r = handle(&json!({"action": "parseXml", "xml": xml}));
        let items = r["items"].as_array().unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["text"], "<hello> & world");
        assert_eq!(items[0]["type"], "scroll");
        assert_eq!(items[1]["type"], "top");
        assert_eq!(items[1]["size"], 40);
        assert_eq!(items[1]["color"], "#0000ff");
    }

    #[test]
    fn json_bilibili_comments() {
        let text = r#"{"count":1,"comments":[{"p":"12.5,4,16711680,0","m":"哈哈"}]}"#;
        let r = handle(&json!({"action": "parseResponse", "text": text}));
        assert_eq!(r["count"], 1);
        assert_eq!(r["items"][0]["type"], "bottom");
        assert_eq!(r["items"][0]["color"], "#ff0000");
    }
}
