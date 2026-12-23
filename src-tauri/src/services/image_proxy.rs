//! 本机封面图代理，对齐上游 LocalRelay 的 /img 路由职责：
//! 资源站封面图床普遍校验 Referer/UA，WebView 直接 <img src> 会被判盗链返回 403，
//! 首页于是全是破图。这里用桌面 UA + 可选 Referer 抓取远程图片，落盘缓存后
//! 以 image/* 返回给 WebView，前端把封面地址改写成 /img?u=...&ref=... 即可。

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::Duration;

use crate::services::chunk_proxy::PROXY_PORT;

const DESKTOP_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

/// 把封面地址包成本机 /img 代理地址。referer 为空时省略。
pub fn relay_image_url(url: &str, referer: &str) -> String {
    relay_image_url_with_auth(url, referer, "", "")
}

/// 带请求头认证的封面代理地址（对齐上游 `imageHeaders`：媒体服务器图片只走头认证）。
/// `auth_key` 仅允许 `authorization` / `x-emby-token`，避免任意头注入。
pub fn relay_image_url_with_auth(
    url: &str,
    referer: &str,
    auth_key: &str,
    auth_value: &str,
) -> String {
    let u = url.trim();
    if u.is_empty() {
        return String::new();
    }
    let safe_key = match auth_key.trim().to_ascii_lowercase().as_str() {
        "authorization" => "authorization",
        "x-emby-token" => "x-emby-token",
        _ => "",
    };
    let mut enc = url::form_urlencoded::Serializer::new(String::new());
    enc.append_pair("u", u);
    if !referer.trim().is_empty() {
        enc.append_pair("ref", referer.trim());
    }
    if !safe_key.is_empty() && !auth_value.trim().is_empty() {
        enc.append_pair("authk", safe_key);
        enc.append_pair("authv", auth_value.trim());
    }
    format!("http://127.0.0.1:{PROXY_PORT}/img?{}", enc.finish())
}

/// 真正抓图：校验 http(s)、桌面 UA + Referer、仅接受 image/*、磁盘缓存。
pub fn fetch_image(url: &str, referer: &str, cache_dir: &Path) -> (String, Vec<u8>) {
    fetch_image_with_auth(url, referer, "", "", cache_dir)
}

/// 带可选认证头的抓图；凭据只经本机代理头传递，不进 URL 与缓存键日志。
pub fn fetch_image_with_auth(
    url: &str,
    referer: &str,
    auth_key: &str,
    auth_value: &str,
    cache_dir: &Path,
) -> (String, Vec<u8>) {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return (bad_request(), Vec::new());
    }
    let safe_key = match auth_key.trim().to_ascii_lowercase().as_str() {
        "authorization" => "authorization",
        "x-emby-token" => "x-emby-token",
        _ => "",
    };
    let auth_value = if safe_key.is_empty() { "" } else { auth_value.trim() };
    let mut hasher = DefaultHasher::new();
    (url.to_string(), referer.to_string(), safe_key.to_string(), auth_value.to_string()).hash(&mut hasher);
    let key = format!("{:016x}", hasher.finish());
    let ext = image_ext(url);
    let cache_file = cache_dir.join(format!("{key}.{ext}"));
    if let Ok(bytes) = fs::read(&cache_file) {
        if !bytes.is_empty() {
            return (ok_head(&content_type(&ext), bytes.len()), bytes);
        }
    }
    let builder = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::limited(4));
    let client = match builder.build() {
        Ok(c) => c,
        Err(e) => {
            log::warn!("[image-proxy] 构建客户端失败: {e}");
            return (bad_gateway(), Vec::new());
        }
    };
    // TMDB 图床按顺序回退（对齐上游 `tmdbImageMirrors`）：官方 → 公共镜像 → 备用域名。
    let mirrors = crate::services::tmdb::tmdb_image_mirrors(url);
    let candidates: Vec<&str> = if mirrors.is_empty() {
        vec![url]
    } else {
        mirrors.iter().map(|s| s.as_str()).collect()
    };
    for candidate in candidates {
        let mut req = client.get(candidate).header("User-Agent", DESKTOP_UA);
        if !referer.trim().is_empty() {
            req = req.header("Referer", referer.trim());
        }
        if !safe_key.is_empty() && !auth_value.is_empty() {
            req = req.header(safe_key, auth_value);
        }
        let resp = match req.send() {
            Ok(r) => r,
            Err(e) => {
                log::warn!("[image-proxy] 抓取封面失败 {}: {e}", truncate(candidate, 90));
                continue;
            }
        };
        if !resp.status().is_success() {
            log::warn!("[image-proxy] 上游状态 {} {}", resp.status(), truncate(candidate, 90));
            continue;
        }
        let ctype = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !ctype.starts_with("image/") {
            // 站点返回的可能是 HTML 反盗链页，直接换下一个镜像，不缓存。
            log::warn!("[image-proxy] 非图片响应 {ctype} {}", truncate(candidate, 90));
            continue;
        }
        let bytes = match resp.bytes() {
            Ok(b) => b.to_vec(),
            Err(e) => {
                log::warn!("[image-proxy] 读取封面字节失败: {e}");
                continue;
            }
        };
        if bytes.is_empty() {
            continue;
        }
        let _ = fs::write(&cache_file, &bytes);
        return (ok_head(&content_type(&ext), bytes.len()), bytes);
    }
    (bad_gateway(), Vec::new())
}

fn content_type(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        _ => "image/jpeg",
    }
}

fn image_ext(url: &str) -> String {
    let lower = url.to_ascii_lowercase();
    let no_query = lower.split('?').next().unwrap_or("");
    for ext in ["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg"] {
        if no_query.ends_with(&format!(".{ext}")) {
            return ext.to_string();
        }
    }
    "jpg".to_string()
}

fn ok_head(ctype: &str, len: usize) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {len}\r\nCache-Control: public, max-age=604800\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n"
    )
}

fn bad_request() -> String {
    "HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
}

fn bad_gateway() -> String {
    "HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
}

fn truncate(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relay_wraps_url_and_referer() {
        let u = relay_image_url("https://img.example/p.jpg?x=1&y=2", "https://site/");
        assert!(u.starts_with("http://127.0.0.1:19977/img?"));
        assert!(u.contains("u=https%3A%2F%2Fimg.example"));
        assert!(u.contains("ref=https%3A%2F%2Fsite%2F"));
    }

    #[test]
    fn relay_skips_referer_when_empty() {
        let u = relay_image_url("https://img.example/p.jpg", "");
        assert!(!u.contains("ref="));
    }

    #[test]
    fn relay_with_auth_whitelists_headers() {
        let u = relay_image_url_with_auth(
            "https://media.test/Items/1/Images/Primary",
            "",
            "Authorization",
            "MediaBrowser Token=\"tok\"",
        );
        assert!(u.contains("authk=authorization"), "{u}");
        assert!(u.contains("authv=MediaBrowser"), "{u}");
        let bad = relay_image_url_with_auth("https://x/p.jpg", "", "Cookie", "a=1");
        assert!(!bad.contains("authk="), "{bad}");
    }

    #[test]
    fn image_extension_detection() {
        assert_eq!(image_ext("https://x/a.PNG?token=1"), "png");
        assert_eq!(image_ext("https://x/a.webp"), "webp");
        assert_eq!(image_ext("https://x/pic"), "jpg");
    }
}
