//! 首页字体包校验与镜像候选 URL（对齐上游 `services/fonts/hero_fonts.dart`）。
//!
//! - 字体文件魔数校验：TTF `00 01 00 00`、OTF `OTTO`、`true`、`ttcf`；
//! - GitHub / raw.githubusercontent.com 链接自动插 `gh-proxy.com` 镜像优先；
//! - 自定义字体名只保留安全字符，禁止路径化。

use serde_json::{json, Value};

/// 有效字体文件：至少 1024 字节且魔数匹配 TrueType / OpenType。
pub fn looks_like_font(bytes: &[u8]) -> bool {
    if bytes.len() < 1024 {
        return false;
    }
    bytes[0] == 0x00 && bytes[1] == 0x01 && bytes[2] == 0x00 && bytes[3] == 0x00
        || matches!(&bytes[..4], b"OTTO" | b"true" | b"ttcf")
}

fn is_github_url(url: &str) -> bool {
    url.starts_with("https://github.com/")
        || url.starts_with("http://github.com/")
        || url.starts_with("https://raw.githubusercontent.com/")
}

/// GitHub 链接先插 gh-proxy.com 镜像，再给原链接（空串忽略，去重）。
pub fn font_mirror_urls(primary: &str, fallback: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |raw: &str| {
        let url = raw.trim();
        if url.is_empty() || out.iter().any(|x| x == url) {
            return;
        }
        if is_github_url(url) {
            let mirror = format!("https://gh-proxy.com/{url}");
            if !out.contains(&mirror) {
                out.push(mirror);
            }
        }
        out.push(url.to_string());
    };
    add(primary);
    add(fallback);
    out
}

/// 自定义字体显示名：去路径与非法字符，空时回退默认名。
pub fn custom_font_name(file_name: &str) -> String {
    let stem = file_name
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(file_name);
    let cleaned: String = stem
        .chars()
        .map(|c| if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') { '_' } else { c })
        .collect();
    let cleaned = cleaned.trim().to_string();
    if cleaned.is_empty() { "自定义字体".to_string() } else { cleaned }
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "looksLikeFont" => {
            let bytes: Vec<u8> = q.get("bytes").and_then(Value::as_array).unwrap_or(&vec![])
                .iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect();
            json!({ "value": looks_like_font(&bytes) })
        }
        "mirrorUrls" => json!({ "urls": font_mirror_urls(s("url"), s("fallbackUrl")) }),
        "customName" => json!({ "name": custom_font_name(s("fileName")) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_magic_and_size() {
        let mut ttf = vec![0u8; 1024];
        ttf[..4].copy_from_slice(&[0, 1, 0, 0]);
        assert!(looks_like_font(&ttf));
        assert!(!looks_like_font(&ttf[..512]));
        let mut otf = vec![0u8; 1024];
        otf[..4].copy_from_slice(b"OTTO");
        assert!(looks_like_font(&otf));
    }

    #[test]
    fn github_mirrors_and_safe_name() {
        let urls = font_mirror_urls("https://github.com/a/b.ttf", "https://cdn.example.com/b.ttf");
        assert_eq!(urls[0], "https://gh-proxy.com/https://github.com/a/b.ttf");
        assert_eq!(urls[1], "https://github.com/a/b.ttf");
        assert_eq!(urls[2], "https://cdn.example.com/b.ttf");
        assert_eq!(custom_font_name("C:\\Fonts/My:Font.ttf"), "My_Font");
    }
}
