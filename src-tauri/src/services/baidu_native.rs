//! 对齐上游 `services/drive/baidu_native.dart` 纯函数：签名 rand、surl、分享页解析与段序候选。
//! 补充 `baidu_share_rules.rs` 的链接识别，不重复实现已有归因。
use serde_json::{json, Value};

const SHARE_DEVICE: &str = "73CED981D0F186D12BC18CAE1684FFD5|VSRCQTF6W";

/// 纯 Rust SHA-1（对齐 dart:convert / package:crypto 的 sha1.convert）。
fn sha1_hex(input: &str) -> String {
    let bytes = input.as_bytes();
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut msg = bytes.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a.rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = String::with_capacity(40);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

pub fn verify_surl(short: &str) -> String {
    if short.starts_with('1') {
        short[1..].to_string()
    } else {
        short.to_string()
    }
}

pub fn baidu_share_rand(bduss: &str, uid: &str, time: &str) -> String {
    sha1_hex(&format!(
        "{}{uid}ebrcUYiuxaZv2XGu7KIYKxUrqfnOfpDF{time}{SHARE_DEVICE}11.30.2ae5821440fab5e1a61a025f014bd8972",
        sha1_hex(bduss)
    ))
}

pub fn share_id_orders(share_id: &str, uk: &str) -> Vec<(String, String)> {
    if share_id == uk {
        vec![(share_id.to_string(), uk.to_string())]
    } else {
        vec![
            (share_id.to_string(), uk.to_string()),
            (uk.to_string(), share_id.to_string()),
        ]
    }
}

pub fn unescape_json(raw: &str) -> String {
    raw.replace("\\\"", "\"")
        .replace("\\\\", "\\")
        .replace("\\/", "/")
        .replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
        .replace("\\u0026", "&")
}

pub fn last_group(segment: &str, pattern: &str) -> String {
    let re = regex::Regex::new(pattern).unwrap();
    re.captures_iter(segment)
        .last()
        .map(|c| c[1].to_string())
        .unwrap_or_default()
}

pub fn parse_baidu_share_items(html: &str) -> Vec<Value> {
    let name_re = regex::Regex::new(r#""server_filename"\s*:\s*"((?:[^"\\]|\\.)*)""#).unwrap();
    let fsid_re = r#""fs_id"\s*:\s*(\d+)"#;
    let isdir_re = r#""isdir"\s*:\s*(\d+)"#;
    let path_re = r#""path"\s*:\s*"((?:[^"\\]|\\.)*)""#;
    let mut out = Vec::new();
    for m in name_re.captures_iter(html) {
        let start = m.get(0).unwrap().start().saturating_sub(800);
        let segment = &html[start..m.get(0).unwrap().start()];
        let fsid = last_group(segment, fsid_re);
        if fsid.is_empty() {
            continue;
        }
        let isdir = last_group(segment, isdir_re) == "1";
        out.push(json!({
            "name": unescape_json(&m[1]),
            "fsid": fsid,
            "isdir": isdir,
            "path": unescape_json(&last_group(segment, path_re)),
        }));
    }
    out
}

pub fn extract_baidu_inner_name(text: &str) -> String {
    let path_re = regex::Regex::new(r#""path"\s*:\s*"((?:[^"\\]|\\.)*)""#).unwrap();
    let name_re = regex::Regex::new(r#""(?:name|server_filename)"\s*:\s*"((?:[^"\\]|\\.)*)""#).unwrap();
    if let Some(c) = path_re.captures(text) {
        let decoded = percent_encoding::percent_decode_str(&c[1]).decode_utf8_lossy().to_string();
        if let Some(last) = decoded.split('/').filter(|p| !p.is_empty()).last() {
            return unescape_json(last);
        }
    }
    name_re.captures(text).map(|c| unescape_json(&c[1])).unwrap_or_default()
}

pub fn bdstoken_from_template(root: &Value) -> String {
    root.get("result")
        .and_then(|r| r.get("bdstoken").or_else(|| r.get("bstoken")))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

pub fn cookie_value_of(cookie: &str, name: &str) -> String {
    let escaped = regex::escape(name);
    let re = regex::Regex::new(&format!(r"(?i)(?:^|;\s*){escaped}=([^;]*)")).unwrap();
    re.captures(cookie).map(|c| c[1].to_string()).unwrap_or_default()
}

pub fn sort_by_natural_name(mut items: Vec<Value>) -> Vec<Value> {
    items.sort_by(|a, b| {
        let x = a.get("name").and_then(Value::as_str).unwrap_or("");
        let y = b.get("name").and_then(Value::as_str).unwrap_or("");
        compare_drive_names(x, y)
    });
    items
}

/// 自然序：连续数字按数值比较，其余按字符字典序（对齐上游 compareDriveNames）。
pub fn compare_drive_names(a: &str, b: &str) -> std::cmp::Ordering {
    let ca: Vec<char> = a.chars().collect();
    let cb: Vec<char> = b.chars().collect();
    let (mut i, mut j) = (0usize, 0usize);
    while i < ca.len() && j < cb.len() {
        if ca[i].is_ascii_digit() && cb[j].is_ascii_digit() {
            let si = i;
            let sj = j;
            while i < ca.len() && ca[i].is_ascii_digit() { i += 1; }
            while j < cb.len() && cb[j].is_ascii_digit() { j += 1; }
            let na: u128 = ca[si..i].iter().collect::<String>().parse().unwrap_or(0);
            let nb: u128 = cb[sj..j].iter().collect::<String>().parse().unwrap_or(0);
            if na != nb { return na.cmp(&nb); }
        } else {
            if ca[i] != cb[j] {
                return ca[i].to_lowercase().cmp(cb[j].to_lowercase());
            }
            i += 1;
            j += 1;
        }
    }
    ca.len().cmp(&cb.len())
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    let get = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    match action {
        "verifySurl" => json!({ "surl": verify_surl(get("short")) }),
        "shareRand" => json!({ "rand": baidu_share_rand(get("bduss"), get("uid"), get("time")) }),
        "shareIdOrders" => {
            let pairs = share_id_orders(get("shareId"), get("uk"));
            json!({ "orders": pairs.into_iter().map(|(a, b)| json!({ "shareId": a, "uk": b })).collect::<Vec<_>>() })
        }
        "parseShareItems" => json!({ "items": parse_baidu_share_items(get("html")) }),
        "extractInnerName" => json!({ "name": extract_baidu_inner_name(get("text")) }),
        "bdstoken" => json!({ "bdstoken": bdstoken_from_template(q.get("json").unwrap_or(&Value::Null)) }),
        "cookieValue" => json!({ "value": cookie_value_of(get("cookie"), get("name")) }),
        "sortByNaturalName" => {
            let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "items": sort_by_natural_name(items) })
        }
        _ => json!({ "error": "unknown baidu_native action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_known_vector() {
        assert_eq!(sha1_hex("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(sha1_hex(""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    }

    #[test]
    fn surl_and_orders() {
        assert_eq!(verify_surl("1123456789"), "123456789");
        assert_eq!(verify_surl("abcd"), "abcd");
        let orders = share_id_orders("111", "222");
        assert_eq!(orders, vec![("111".into(), "222".into()), ("222".into(), "111".into())]);
        assert_eq!(share_id_orders("111", "111").len(), 1);
    }

    #[test]
    fn parse_share_items_and_natural_sort() {
        let html = r#"{"fs_id":123,"isdir":0,"path":"/share/A.mkv","server_filename":"A.mkv"},{"fs_id":456,"isdir":1,"path":"/share/B","server_filename":"B"}"#;
        let items = parse_baidu_share_items(html);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["fsid"], "123");
        assert_eq!(items[1]["isdir"], true);
        let sorted = sort_by_natural_name(vec![
            json!({ "name": "第10集.mkv" }),
            json!({ "name": "第2集.mkv" }),
        ]);
        assert_eq!(sorted[0]["name"], "第2集.mkv");
    }

    #[test]
    fn cookie_and_template() {
        assert_eq!(cookie_value_of("a=1; BDUSS=xyz; c=3", "bduss"), "xyz");
        assert_eq!(bdstoken_from_template(&json!({ "result": { "bstoken": "tok" } })), "tok");
        assert_eq!(extract_baidu_inner_name(r#"{"path":"/share/%E7%94%B5%E5%BD%B1.mp4"}"#), "电影.mp4");
    }
}
