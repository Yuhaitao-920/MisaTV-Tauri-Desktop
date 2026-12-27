//! 对齐上游 `core/net/url_utils.dart` + `core/net/app_http.dart` 纯规则：
//! IDNA 域名归一、GitHub jsDelivr 镜像、Set-Cookie 解析与默认请求头。
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn encode_digit(d: u32) -> char {
    if d < 26 {
        (b'a' + d as u8) as char
    } else {
        (b'0' + (d - 26) as u8) as char
    }
}

fn adapt(mut delta: u32, numpoints: u32, first_time: bool) -> u32 {
    delta = if first_time { delta / 700 } else { delta / 2 };
    delta += delta / numpoints;
    let mut k = 0u32;
    while delta > ((36 - 1) * 26) / 2 {
        delta /= 36 - 1;
        k += 36;
    }
    k + (36 * delta) / (delta + 38)
}

/// RFC 3492 Punycode，对齐 Dart `normalizeHostUrl` 的 `xn--` 编码。
pub fn punycode(label: &str) -> String {
    let input: Vec<char> = label.chars().collect();
    let mut output: Vec<char> = input.iter().copied().filter(|c| c.is_ascii()).collect();
    let b = output.len();
    let basic_count = b as u32;
    if b > 0 {
        output.push('-');
    }
    let mut h = b as u32;
    let mut n = 128u32;
    let mut delta = 0u32;
    let mut bias = 72u32;
    while (h as usize) < input.len() {
        let mut m = u32::MAX;
        for &c in &input {
            let cp = c as u32;
            if cp >= n && cp < m {
                m = cp;
            }
        }
        if m == u32::MAX {
            break;
        }
        delta += (m - n) * (h + 1);
        n = m;
        for &c in &input {
            let cp = c as u32;
            if cp < n {
                delta += 1;
            }
            if cp == n {
                let mut q = delta;
                let mut k = 0u32;
                loop {
                    let t = ((36 * (k + 1)) as i64 - bias as i64).clamp(1, 26) as u32;
                    if q < t {
                        break;
                    }
                    output.push(encode_digit(t + (q - t) % (36 - t)));
                    q = (q - t) / (36 - t);
                    k += 1;
                }
                output.push(encode_digit(q));
                bias = adapt(delta, h + 1, h == basic_count);
                delta = 0;
                h += 1;
            }
        }
        delta += 1;
        n += 1;
    }
    output.into_iter().collect()
}

fn normalize_host_head(url: &str) -> (String, String, String, String) {
    let text = url.trim();
    let re = regex::Regex::new(r"^([A-Za-z][A-Za-z0-9+.\-]*://)([^/?#]*)(.*)$").unwrap();
    let Some(c) = re.captures(text) else {
        return (String::new(), String::new(), String::new(), text.to_string());
    };
    (c[1].to_string(), c[2].to_string(), c[3].to_string(), text.to_string())
}

pub fn normalize_host_url(url: &str) -> String {
    let (scheme, authority, rest, original) = normalize_host_head(url);
    if scheme.is_empty() || authority.is_empty() || authority.starts_with('[') {
        return original;
    }
    let (user_info, host_port) = match authority.rfind('@') {
        Some(at) => (authority[..=at].to_string(), authority[at + 1..].to_string()),
        None => (String::new(), authority),
    };
    let mut host = host_port.clone();
    let mut port = String::new();
    if let Some(colon) = host_port.rfind(':') {
        if host_port[colon + 1..].parse::<u32>().is_ok() {
            host = host_port[..colon].to_string();
            port = host_port[colon..].to_string();
        }
    }
    if host.contains('%') {
        host = percent_encoding::percent_decode_str(&host).decode_utf8_lossy().to_string();
    }
    if host.chars().all(|c| (c as u32) < 0x80) {
        return original;
    }
    let labels = host.split('.').map(|label| {
        if label.chars().all(|c| (c as u32) < 0x80) {
            label.to_string()
        } else {
            format!("xn--{}", punycode(label))
        }
    }).collect::<Vec<_>>().join(".");
    format!("{scheme}{user_info}{labels}{port}{rest}")
}

pub fn site_root_of(url: &str) -> String {
    let normalized = normalize_host_url(url);
    let Ok(parsed) = url::Url::parse(&normalized) else {
        return String::new();
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return String::new();
    }
    let host = parsed.host_str().unwrap_or("");
    let port = parsed.port().map(|p| format!(":{p}")).unwrap_or_default();
    format!("{}://{host}{port}/", parsed.scheme())
}

fn encoded_ref(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn github_mirror_urls(url: &str) -> Vec<String> {
    let Ok(parsed) = url::Url::parse(url.trim()) else {
        return Vec::new();
    };
    let host = parsed.host_str().unwrap_or("").to_lowercase();
    let segs: Vec<String> = parsed.path_segments().map(|s| s.map(str::to_string).collect()).unwrap_or_default();
    let (owner, repo, reference, rest) = if host == "raw.githubusercontent.com" {
        if segs.len() < 4 { return Vec::new(); }
        if segs.len() >= 6 && segs[2] == "refs" && (segs[3] == "heads" || segs[3] == "tags") {
            (segs[0].clone(), segs[1].clone(), segs[4].clone(), segs[5..].to_vec())
        } else {
            (segs[0].clone(), segs[1].clone(), segs[2].clone(), segs[3..].to_vec())
        }
    } else if host == "github.com" || host == "www.github.com" {
        if segs.len() < 5 || (segs[2] != "raw" && segs[2] != "blob") { return Vec::new(); }
        if segs.len() >= 7 && segs[3] == "refs" && (segs[4] == "heads" || segs[4] == "tags") {
            (segs[0].clone(), segs[1].clone(), segs[5].clone(), segs[6..].to_vec())
        } else {
            (segs[0].clone(), segs[1].clone(), segs[3].clone(), segs[4..].to_vec())
        }
    } else {
        return Vec::new();
    };
    if owner.is_empty() || repo.is_empty() || reference.is_empty() || rest.is_empty() {
        return Vec::new();
    }
    let path = rest.join("/");
    vec![
        format!("https://cdn.jsdelivr.net/gh/{owner}/{repo}@{}/{path}", encoded_ref(&reference)),
        format!("https://fastly.jsdelivr.net/gh/{owner}/{repo}@{}/{path}", encoded_ref(&reference)),
    ]
}

pub fn protocol_alt_url(url: &str) -> String {
    let Ok(mut parsed) = url::Url::parse(&normalize_host_url(url)) else {
        return String::new();
    };
    match parsed.scheme() {
        "http" => { let _ = parsed.set_scheme("https"); }
        "https" => { let _ = parsed.set_scheme("http"); }
        _ => return String::new(),
    }
    parsed.to_string()
}

const COOKIE_ATTRS: &[&str] = &[
    "expires", "max-age", "domain", "path", "secure", "httponly", "samesite", "priority", "partitioned",
];

pub fn parse_set_cookie_header(raw: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for part in raw.split(';') {
        let trimmed = part.trim();
        let Some((k, v)) = trimmed.split_once('=') else { continue };
        let key = k.trim();
        if COOKIE_ATTRS.contains(&key.to_lowercase().as_str()) || key.is_empty() {
            continue;
        }
        let val = v.trim();
        if val.is_empty() || !seen.insert(key.to_lowercase()) {
            continue;
        }
        out.push(format!("{key}={val}"));
    }
    out.join("; ")
}

/// 对齐 `core/net/app_http.dart::AppHttp._captureCookies`：
/// 同名 Cookie 后值覆盖前值（按出现顺序保留首次位置），避免 `sid=old; sid=new` 同时发给服务端。
pub fn capture_cookies(existing: &str, fresh: &str) -> String {
    let mut values: Vec<(String, String)> = Vec::new();
    for source in [existing, fresh] {
        for part in source.split(';') {
            let Some(idx) = part.find('=') else { continue };
            if idx == 0 { continue; }
            let key = part[..idx].trim().to_string();
            let value = part[idx + 1..].trim().to_string();
            if key.is_empty() { continue; }
            if let Some(slot) = values.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            } else {
                values.push((key, value));
            }
        }
    }
    values.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ")
}

pub fn cookies_for(store: &BTreeMap<String, String>, url: &str) -> String {
    let Ok(parsed) = url::Url::parse(&normalize_host_url(url)) else {
        return String::new();
    };
    let Some(host) = parsed.host_str() else { return String::new() };
    let host_lower = host.to_lowercase();
    let mut matched: Vec<(u8, usize, String)> = Vec::new();
    for (h, cookies) in store {
        let exact = h.eq_ignore_ascii_case(&host_lower);
        let wildcard = h.starts_with('.') && host_lower.ends_with(h);
        if (exact || wildcard) && !cookies.is_empty() {
            matched.push((if exact { 0 } else { 1 }, h.len(), cookies.clone()));
        }
    }
    matched.sort_by(|a, b| (a.0, std::cmp::Reverse(a.1)).cmp(&(b.0, std::cmp::Reverse(b.1))));
    matched.into_iter().map(|(_, _, c)| c).collect::<Vec<_>>().join("; ")
}

pub fn default_headers() -> Value {
    json!({
        "User-Agent": "okhttp/4.12.0",
        "Accept": "*/*",
        "Accept-Language": "zh-CN,zh;q=0.9,en;q=0.8",
    })
}

pub fn handle(q: &Value) -> Value {
    let url = q.get("url").and_then(Value::as_str).unwrap_or("");
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "normalizeHostUrl" => json!({ "url": normalize_host_url(url) }),
        "siteRoot" => json!({ "root": site_root_of(url) }),
        "githubMirrors" => json!({ "mirrors": github_mirror_urls(url) }),
        "protocolAlt" => json!({ "url": protocol_alt_url(url) }),
        "parseSetCookie" => json!({ "cookies": parse_set_cookie_header(q.get("raw").and_then(Value::as_str).unwrap_or("")) }),
        "cookiesFor" => {
            let mut store = BTreeMap::new();
            if let Some(obj) = q.get("store").and_then(Value::as_object) {
                for (k, v) in obj {
                    if let Some(s) = v.as_str() {
                        store.insert(k.clone(), s.to_string());
                    }
                }
            }
            json!({ "cookies": cookies_for(&store, url) })
        }
        "defaultHeaders" => default_headers(),
        _ => json!({ "error": "unknown app_http_rules action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_cookies_overrides_same_name() {
        assert_eq!(capture_cookies("sid=abc", "sid=new"), "sid=new");
        assert_eq!(capture_cookies("sid=abc; a=1", "b=2; sid=new"), "sid=new; a=1; b=2");
    }

    #[test]
    fn punycode_chinese_domain() {
        assert_eq!(normalize_host_url("https://影视仓.com/list.json"), "https://xn--5mqx81b535a.com/list.json");
        assert_eq!(normalize_host_url("https://example.com:8080/a?b=1"), "https://example.com:8080/a?b=1");
        assert_eq!(site_root_of("https://a.b/c/d.json?x=1"), "https://a.b/");
    }

    #[test]
    fn github_mirrors_blob_and_raw() {
        let m = github_mirror_urls("https://github.com/yagami-hue/MisaTV/blob/main/foo/bar.json");
        assert_eq!(m.len(), 2);
        assert_eq!(m[0], "https://cdn.jsdelivr.net/gh/yagami-hue/MisaTV@main/foo/bar.json");
        let m2 = github_mirror_urls("https://raw.githubusercontent.com/a/b/refs/heads/dev/x.json");
        assert_eq!(m2[0], "https://cdn.jsdelivr.net/gh/a/b@dev/x.json");
        assert!(github_mirror_urls("https://example.com/a.json").is_empty());
        assert_eq!(protocol_alt_url("https://a.com/x"), "http://a.com/x");
    }

    #[test]
    fn cookie_parsing_and_host_scope() {
        let c = parse_set_cookie_header("BDUSS=abc; Path=/; HttpOnly; Expires=Wed, 21 Oct 2026; STOKEN=xyz; Path=/");
        assert_eq!(c, "BDUSS=abc; STOKEN=xyz");
        let mut store = BTreeMap::new();
        store.insert("a.example".into(), "k=1".into());
        store.insert(".example".into(), "s=2".into());
        assert_eq!(cookies_for(&store, "https://a.example/x"), "k=1; s=2");
        assert_eq!(cookies_for(&store, "https://other.org/x"), "");
    }
}
