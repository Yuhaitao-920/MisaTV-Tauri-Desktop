//! TVBox 订阅「代理规则」（对齐上游 `lib/services/relay/proxy_rules.dart`）。
//!
//! `rules[].hosts` 命中的地址不走直连，改走本机中继的通用代理口
//! `/proxy?do=proxy&url=…`，由中继带着应用自己的代理设置去取。
//! 与 FongMi `Proxy` 一致：普通域名按「地址包含」匹配，带正则元字符的条目按正则匹配；
//! 非法正则退化为普通域名包含匹配，绝不能因为一条写错的规则把整份订阅的请求都打到代理上。

use once_cell::sync::OnceLock;
use regex::Regex;
use serde_json::Value;
use std::sync::Mutex;

const REGEX_META: &[char] = &['*', '(', ')', '[', ']', '\\', '|', '^', '$', '+', '?'];

static CURRENT: OnceLock<Mutex<ProxyRules>> = OnceLock::new();

#[derive(Debug, Clone, Default)]
pub struct ProxyRules {
    plain: Vec<String>,
    regex: Vec<Regex>,
}

impl ProxyRules {
    pub fn from_patterns<I: IntoIterator<Item = String>>(patterns: I) -> Self {
        let mut out = Self::default();
        for raw in patterns {
            let text = raw.trim();
            if text.is_empty() {
                continue;
            }
            if text.chars().any(|c| REGEX_META.contains(&c)) {
                match Regex::new(&format!("(?i){text}")) {
                    Ok(re) => out.regex.push(re),
                    Err(_) => out.plain.push(text.to_ascii_lowercase()),
                }
            } else {
                out.plain.push(text.to_ascii_lowercase());
            }
        }
        out
    }

    /// 从订阅 `rules` 数组抽出所有 `hosts`（不止 `name == proxy` 的那条）。
    pub fn from_rules(rules: Option<&Value>) -> Self {
        let mut patterns = Vec::new();
        if let Some(arr) = rules.and_then(|v| v.as_array()) {
            for rule in arr {
                if let Some(hosts) = rule.get("hosts").and_then(|v| v.as_array()) {
                    for host in hosts {
                        let text = host.as_str().unwrap_or("").trim();
                        if !text.is_empty() {
                            patterns.push(text.to_string());
                        }
                    }
                }
            }
        }
        Self::from_patterns(patterns)
    }

    pub fn is_empty(&self) -> bool {
        self.plain.is_empty() && self.regex.is_empty()
    }

    pub fn matches(&self, url: &str) -> bool {
        if url.is_empty() {
            return false;
        }
        let lower = url.to_ascii_lowercase();
        if self.plain.iter().any(|p| lower.contains(p.as_str())) {
            return true;
        }
        self.regex.iter().any(|re| re.is_match(url))
    }

    /// 改写成中继通用代理地址；`headers` 会一起带过去（Referer / Cookie 不能丢）。
    pub fn rewrite(&self, url: &str, relay_base: &str, headers: Option<&Value>) -> String {
        let base = relay_base.trim().trim_end_matches('/');
        if base.is_empty() || url.to_ascii_lowercase().starts_with(&base.to_ascii_lowercase()) {
            return url.to_string();
        }
        let mut out = format!("{base}/proxy?do=proxy&url={}", url_encode(url));
        if let Some(h) = headers {
            if h.is_object() && !h.as_object().map(|m| m.is_empty()).unwrap_or(true) {
                out.push_str(&format!("&h={}", url_encode(&h.to_string())));
            }
        }
        out
    }
}

/// 轻量 percent-encode（对齐 Uri.encodeComponent：保留未保留字符，其余转 %XX）。
pub fn url_encode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn global() -> &'static Mutex<ProxyRules> {
    CURRENT.get_or_init(|| Mutex::new(ProxyRules::default()))
}

pub fn configure(rules: ProxyRules) {
    if let Ok(mut g) = global().lock() {
        *g = rules;
    }
}

pub fn configure_from_state(state: &crate::models::AppState) -> Result<(), String> {
    let patterns = state
        .rules
        .iter()
        .flat_map(|r| r.hosts.iter().cloned())
        .collect::<Vec<_>>();
    configure(ProxyRules::from_patterns(patterns));
    Ok(())
}

pub fn matches_current(url: &str) -> bool {
    global().lock().map(|g| g.matches(url)).unwrap_or(false)
}

pub fn rewrite_current(url: &str, relay_base: &str, headers: Option<&Value>) -> String {
    global()
        .lock()
        .map(|g| g.rewrite(url, relay_base, headers))
        .unwrap_or_else(|_| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_and_regex_rules() {
        let rules = ProxyRules::from_rules(Some(&serde_json::json!([
            {"name": "proxy", "hosts": ["example.com", ".*workers\\.dev", "[invalid"]},
            {"name": "other", "hosts": ["cdn.test"]}
        ])));
        assert!(rules.matches("https://a.example.com/1.m3u8"));
        assert!(rules.matches("https://foo.workers.dev/v.m3u8"));
        assert!(rules.matches("https://cdn.test/seg.ts"));
        assert!(rules.matches("https://host/[invalid/x"));
        assert!(!rules.matches("https://other.org/seg.ts"));
    }

    #[test]
    fn rewrite_uses_relay_and_header_param() {
        let rules = ProxyRules::from_patterns(["example.com".to_string()]);
        let out = rules.rewrite(
            "https://a.example.com/seg.ts?k=1&b=2",
            "http://127.0.0.1:9978/",
            Some(&serde_json::json!({"Referer": "https://a.example.com/"})),
        );
        assert!(out.starts_with("http://127.0.0.1:9978/proxy?do=proxy&url=https%3A%2F%2Fa.example.com%2Fseg.ts%3Fk%3D1%26b%3D2"));
        assert!(out.contains("&h=%7B"));
        // 不重复套娃
        assert_eq!(rules.rewrite(&out, "http://127.0.0.1:9978", None), out);
    }

    #[test]
    fn empty_rules_no_match() {
        let rules = ProxyRules::from_patterns(Vec::<String>::new());
        assert!(rules.is_empty());
        assert!(!rules.matches("https://anything.com"));
    }
}
