//! URL 归一与镜像工具（对齐上游 `core/net/url_utils.dart`）。
//!
//! - `normalizeHostUrl` 复用 `app_http_rules`（RFC 3492 punycode 中文域名）；
//! - `siteRootOf` 产出 Referer 用的站根（去 userinfo 与路径，保留非默认端口）；
//! - `githubMirrorUrls` 把 GitHub raw/blob 地址映射为 jsDelivr 双镜像候选；
//! - `protocolAltUrl` 同路径换协议（http ↔ https）。

use serde_json::{json, Value};
use url::Url;

use super::app_http_rules::normalize_host_url;

pub fn site_root_of(url: &str) -> String {
    let normalized = normalize_host_url(url);
    let uri = match Url::parse(&normalized) {
        Ok(u) => u,
        Err(_) => return String::new(),
    };
    if uri.scheme() != "http" && uri.scheme() != "https" {
        return String::new();
    }
    let host = uri.host_str().unwrap_or("");
    if host.is_empty() {
        return String::new();
    }
    let port = uri.port().map(|p| format!(":{p}")).unwrap_or_default();
    format!("{}://{host}{port}/", uri.scheme())
}

/// GitHub raw / blob 地址 → jsDelivr 镜像候选（非 GitHub 返回空数组）。
pub fn github_mirror_urls(url: &str) -> Vec<String> {
    let uri = match Url::parse(url.trim()) {
        Ok(u) => u,
        Err(_) => return Vec::new(),
    };
    let host = uri.host_str().unwrap_or("").to_lowercase();
    let segs: Vec<String> = uri
        .path_segments()
        .map(|s| s.filter(|x| !x.is_empty()).map(str::to_string).collect())
        .unwrap_or_default();
    let (owner, repo, ref_name, rest): (String, String, String, Vec<String>) =
        if host == "raw.githubusercontent.com" {
            if segs.len() < 4 {
                return Vec::new();
            }
            if segs.len() >= 6 && segs[2] == "refs" && (segs[3] == "heads" || segs[3] == "tags") {
                (segs[0].clone(), segs[1].clone(), segs[4].clone(), segs[5..].to_vec())
            } else {
                (segs[0].clone(), segs[1].clone(), segs[2].clone(), segs[3..].to_vec())
            }
        } else if host == "github.com" || host == "www.github.com" {
            if segs.len() < 5 || (segs[2] != "raw" && segs[2] != "blob") {
                return Vec::new();
            }
            if segs.len() >= 7 && segs[3] == "refs" && (segs[4] == "heads" || segs[4] == "tags") {
                (segs[0].clone(), segs[1].clone(), segs[5].clone(), segs[6..].to_vec())
            } else {
                (segs[0].clone(), segs[1].clone(), segs[3].clone(), segs[4..].to_vec())
            }
        } else {
            return Vec::new();
        };
    if owner.is_empty() || repo.is_empty() || ref_name.is_empty() || rest.is_empty() {
        return Vec::new();
    }
    let mut safe_ref = String::new();
    for b in ref_name.as_bytes() {
        let c = *b;
        if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'~') {
            safe_ref.push(c as char);
        } else {
            safe_ref.push_str(&format!("%{c:02X}"));
        }
    }
    let path = rest.join("/");
    vec![
        format!("https://cdn.jsdelivr.net/gh/{owner}/{repo}@{safe_ref}/{path}"),
        format!("https://fastly.jsdelivr.net/gh/{owner}/{repo}@{safe_ref}/{path}"),
    ]
}

pub fn protocol_alt_url(url: &str) -> String {
    let normalized = normalize_host_url(url);
    let mut uri = match Url::parse(&normalized) {
        Ok(u) => u,
        Err(_) => return String::new(),
    };
    match uri.scheme() {
        "http" => {
            let _ = uri.set_scheme("https");
            uri.to_string()
        }
        "https" => {
            let _ = uri.set_scheme("http");
            uri.to_string()
        }
        _ => String::new(),
    }
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "normalizeHostUrl" => json!({ "url": normalize_host_url(s("url")) }),
        "siteRootOf" => json!({ "root": site_root_of(s("url")) }),
        "githubMirrorUrls" => json!({ "urls": github_mirror_urls(s("url")) }),
        "protocolAltUrl" => json!({ "url": protocol_alt_url(s("url")) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_root_protocol_and_idna() {
        assert_eq!(site_root_of("https://a.b/c/d.json?x=1"), "https://a.b/");
        assert_eq!(site_root_of("http://a.b:8443/c/d.json"), "http://a.b:8443/");
        assert_eq!(site_root_of("file:///C:/a"), "");
        assert_eq!(protocol_alt_url("https://a.b/x?y=1"), "http://a.b/x?y=1");
        assert_eq!(protocol_alt_url("http://a.b/x"), "https://a.b/x");
        assert_eq!(protocol_alt_url("ftp://a.b/x"), "");
        assert_eq!(normalize_host_url("https://影视仓.com/a"), "https://xn--5mqx81b535a.com/a");
    }

    #[test]
    fn github_mirrors_raw_blob_and_refs() {
        let m1 = github_mirror_urls("https://raw.githubusercontent.com/o/r/main/sub/a.json");
        assert_eq!(m1.len(), 2);
        assert_eq!(m1[0], "https://cdn.jsdelivr.net/gh/o/r@main/sub/a.json");
        let m2 = github_mirror_urls("https://github.com/o/r/blob/refs/heads/dev/a.json");
        assert_eq!(m2[0], "https://cdn.jsdelivr.net/gh/o/r@dev/a.json");
        assert!(github_mirror_urls("https://example.com/a.json").is_empty());
    }
}
