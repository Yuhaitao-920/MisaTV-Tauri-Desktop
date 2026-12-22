//! TMDB 封面凭证与图床镜像（对齐上游 `lib/services/artwork/tmdb_auth.dart` / `tmdb_network.dart`）。
//!
//! · v3 API Key（32 位十六进制）走 `api_key` 查询参数；
//! · v4 Read Access Token（JWT）走 `Authorization: Bearer` 请求头；
//! 两种不能混用；同时填写优先 v4 Token，避免密钥进入 URL / 日志 / 代理。
//! 拿到 backdrop_path 后返回官方图床地址，前端经本机 `/img` 代理显示，
//! 代理在回源失败时按 `tmdb_image_mirrors` 顺序自动换镜像。

use std::{collections::HashMap, sync::{Mutex, OnceLock}, time::Duration};

use serde::Serialize;

use crate::models::AppSettings;
use crate::services::doh;

/// TMDB 图床前缀，按顺序回退（对齐上游 `kTmdbImagePrefixes`）。
pub const TMDB_IMAGE_PREFIXES: &[&str] = &[
    "https://image.tmdb.org/t/p/",
    "https://tmdb-image.nocorp.space/t/p/",
    "https://tmdb.org/t/p/",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TmdbCredentialKind {
    None,
    ApiKey,
    ReadToken,
}

#[derive(Debug, Clone)]
pub struct TmdbCredential {
    pub kind: TmdbCredentialKind,
    pub value: String,
}

fn is_jwt(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3
        && parts[0].starts_with("eyJ")
        && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
}

fn is_hex32(text: &str) -> bool {
    text.len() == 32 && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// 归一整段粘贴的凭证（去 `Authorization: Bearer `、引号、空白）。
fn normalize(raw: &str) -> String {
    let mut text = raw.trim().to_string();
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("authorization:") {
        text = text[14..].trim().to_string();
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("bearer ") {
        text = text[7..].trim().to_string();
    }
    text = text.replace(['“', '”'], "\"");
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"')) || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text = text[1..text.len() - 1].trim().to_string();
    }
    text
}

pub fn parse_credential(raw: &str) -> TmdbCredential {
    let text = normalize(raw);
    if text.is_empty() {
        return TmdbCredential { kind: TmdbCredentialKind::None, value: String::new() };
    }
    if is_jwt(&text) || (text.len() > 60 && !text.contains(' ')) {
        return TmdbCredential { kind: TmdbCredentialKind::ReadToken, value: text };
    }
    if is_hex32(&text) || (text.len() >= 24 && text.chars().all(|c| c.is_ascii_alphanumeric())) {
        return TmdbCredential { kind: TmdbCredentialKind::ApiKey, value: text };
    }
    TmdbCredential { kind: TmdbCredentialKind::None, value: String::new() }
}

/// 从设置中的两个框解析实际使用的凭据（优先 v4 Token）。
pub fn resolve_credential(api_key: &str, read_token: &str) -> TmdbCredential {
    let token = parse_credential(read_token);
    if token.kind == TmdbCredentialKind::ReadToken {
        return token;
    }
    let key = parse_credential(api_key);
    if key.kind != TmdbCredentialKind::None {
        return key;
    }
    token
}

pub fn masked(cred: &TmdbCredential) -> String {
    if cred.kind == TmdbCredentialKind::None {
        return String::new();
    }
    if cred.value.len() <= 8 {
        return "••••".into();
    }
    format!("{}…{}", &cred.value[..4], &cred.value[cred.value.len() - 4..])
}

pub fn credential_label(api_key: &str, read_token: &str) -> String {
    let cred = resolve_credential(api_key, read_token);
    match cred.kind {
        TmdbCredentialKind::ReadToken => format!("v4 Read Access Token · {}", masked(&cred)),
        TmdbCredentialKind::ApiKey => format!("v3 API Key · {}", masked(&cred)),
        TmdbCredentialKind::None => "未配置（可在 TMDB 后台申请免费 API 密钥）".into(),
    }
}

/// 拼一张 TMDB 图片地址（对齐上游 `tmdbImageUrl`）。
pub fn tmdb_image_url(path: &str, size: &str) -> String {
    let clean = path.trim();
    if clean.is_empty() {
        return String::new();
    }
    if clean.starts_with("http://") || clean.starts_with("https://") {
        return clean.to_string();
    }
    let normalized = if clean.starts_with('/') { clean.to_string() } else { format!("/{clean}") };
    format!("{}{size}{normalized}", TMDB_IMAGE_PREFIXES[0])
}

/// 给定一张 TMDB 图地址，返回全部可用图床（官方在前，对齐上游 `tmdbImageMirrors`）。
pub fn tmdb_image_mirrors(raw: &str) -> Vec<String> {
    let Ok(uri) = url::Url::parse(raw.trim()) else {
        return Vec::new();
    };
    let host = uri.host_str().unwrap_or("").to_ascii_lowercase();
    let is_tmdb = host == "tmdb.org"
        || host == "image.tmdb.org"
        || host == "tmdb-image.nocorp.space"
        || host.ends_with(".tmdb.org");
    if !is_tmdb {
        return Vec::new();
    }
    let Some(index) = uri.path().find("/t/p/") else {
        return Vec::new();
    };
    let rest = &uri.path()[index + "/t/p/".len()..];
    if rest.is_empty() {
        return Vec::new();
    }
    let suffix = if uri.query().is_some() {
        format!("?{}", uri.query().unwrap_or(""))
    } else {
        String::new()
    };
    let mut out = Vec::new();
    for prefix in TMDB_IMAGE_PREFIXES {
        let candidate = format!("{prefix}{rest}{suffix}");
        if !out.contains(&candidate) {
            out.push(candidate);
        }
    }
    out
}

static CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, Option<String>>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 按片名（与年份）搜索 TMDB 横图，返回官方图床地址；失败返回 None。
pub async fn backdrop(title: &str, year: &str, settings: &AppSettings) -> Option<String> {
    let cred = resolve_credential(&settings.tmdb_api_key, &settings.tmdb_read_token);
    if cred.kind == TmdbCredentialKind::None || title.trim().is_empty() {
        return None;
    }
    let key = format!("{}|{}", title.trim().to_ascii_lowercase(), year.trim());
    if let Ok(map) = cache().lock() {
        if let Some(hit) = map.get(&key) {
            return hit.clone();
        }
    }
    let result = fetch_backdrop(title, year, &cred).await;
    if let Ok(mut map) = cache().lock() {
        map.insert(key, result.clone());
    }
    result
}

async fn fetch_backdrop(title: &str, year: &str, cred: &TmdbCredential) -> Option<String> {
    let mut builder = doh::client_for_host("api.themoviedb.org")
        .timeout(Duration::from_secs(8))
        .user_agent("MisaTV-Desktop/2.90");
    let use_bearer = cred.kind == TmdbCredentialKind::ReadToken;
    let client = builder.build().ok()?;
    let mut path: Option<String> = None;
    for kind in ["movie", "tv"] {
        let mut url = format!(
            "https://api.themoviedb.org/3/search/{kind}?query={}&language=zh-CN&include_adult=false",
            title.trim()
        );
        if !year.trim().is_empty() {
            let field = if kind == "movie" { "year" } else { "first_air_date_year" };
            url.push_str(&format!("&{field}={}", year.trim()));
        }
        if cred.kind == TmdbCredentialKind::ApiKey {
            url.push_str(&format!("&api_key={}", cred.value));
        }
        let mut req = client
            .get(&url)
            .header("Accept", "application/json");
        if use_bearer {
            req = req.header("Authorization", format!("Bearer {}", cred.value));
        }
        let resp = req.send().await.ok()?;
        if !resp.status().is_success() {
            continue;
        }
        let json: serde_json::Value = resp.json().await.ok()?;
        let results = json.get("results")?.as_array()?;
        for item in results {
            if let Some(p) = item
                .get("backdrop_path")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                path = Some(p.to_string());
                break;
            }
        }
        if path.is_some() {
            break;
        }
        // 电影未命中时退回海报（而不是直接放弃），但 TV 搜索会再找一次横图。
        if kind == "movie" {
            for item in results {
                if let Some(p) = item
                    .get("poster_path")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                {
                    path = Some(p.to_string());
                    break;
                }
            }
        }
    }
    path.map(|p| tmdb_image_url(&p, "original"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_v3_and_v4_credentials() {
        let key = "0123456789abcdef0123456789abcdef";
        let c = parse_credential(&format!("  Authorization: Bearer \"{key}\" "));
        assert_eq!(c.kind, TmdbCredentialKind::ApiKey);
        assert_eq!(c.value, key);

        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjMifQ.abcdefghijklmnop";
        let c = parse_credential(&format!("Bearer {jwt}"));
        assert_eq!(c.kind, TmdbCredentialKind::ReadToken);
        assert_eq!(c.value, jwt);

        assert_eq!(parse_credential("not-a-key").kind, TmdbCredentialKind::None);
        // 优先 v4 Token，避免密钥进 URL
        let resolved = resolve_credential(key, jwt);
        assert_eq!(resolved.kind, TmdbCredentialKind::ReadToken);
        assert!(credential_label(key, jwt).contains("v4 Read Access Token"));
        assert!(credential_label(key, "").contains("v3 API Key"));
        assert!(credential_label(key, "").contains("0123…cdef"));
    }

    #[test]
    fn builds_image_mirrors() {
        let url = "https://image.tmdb.org/t/p/w780/abc123.jpg";
        assert_eq!(
            tmdb_image_mirrors(url),
            vec![
                "https://image.tmdb.org/t/p/w780/abc123.jpg",
                "https://tmdb-image.nocorp.space/t/p/w780/abc123.jpg",
                "https://tmdb.org/t/p/w780/abc123.jpg",
            ]
        );
        assert_eq!(tmdb_image_url("/abc.jpg", "w780"), "https://image.tmdb.org/t/p/w780/abc.jpg");
        assert!(tmdb_image_mirrors("https://example.com/a.jpg").is_empty());
    }
}
