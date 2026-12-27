//! 海报补图优先级与回退（对齐 `lib/ui/widgets/poster_image.dart`）。
//!
//! 搜索和详情共用同一套补图策略：先看网络源（豆瓣大图替换、非豆瓣才带自定义头），
//! 再按片名查封面库，最后才用 data: 内嵌图（小雅等目录源常把站点图标当封面，
//! 优先级最低）；预览直接复用选中的原图，不再猜测地址。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// 豆瓣图片显示 URL：将 `/view/photo/...` 等缩略路径替换为 `/large/...`。
pub fn douban_image_display_url(url: &str) -> String {
    if !is_douban_image_url(url) {
        return url.to_string();
    }
    if let Some(pos) = url.find("/view/photo/") {
        let (head, tail) = url.split_at(pos);
        return format!("{head}/large/{}", &tail["/view/photo/".len()..]);
    }
    url.to_string()
}

/// 对齐 `lib/services/discover/cover_images.dart::doubanCoverUrl` 与
/// `discover_models.dart::relayImageUrl`：只接受 http(s) 地址；本机中继未启动时原样返回，
/// 启动时统一包成本机 `/img?u=...&ref=https://m.douban.com/`，由中继补齐 Referer。
pub fn douban_cover_url(raw: &str, relay_running: bool) -> Option<String> {
    let url = raw.trim();
    if url.is_empty() {
        return None;
    }
    let lower = url.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return None;
    }
    if !relay_running {
        return Some(url.to_string());
    }
    Some(crate::services::image_proxy::relay_image_url(
        url,
        "https://m.douban.com/",
    ))
}

pub fn is_douban_image_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("doubanio.com") || lower.contains("douban.com")
}

/// 是否是可用的 data: 图片（必须 `image/` MIME 且非空负载）。
pub fn usable_embedded_image(data_url: &str) -> bool {
    let Some(rest) = data_url.strip_prefix("data:") else { return false };
    let Some((mime, payload)) = rest.split_once(',') else { return false };
    mime.to_ascii_lowercase().starts_with("image/") && !payload.is_empty()
}

/// 生成有序补图队列（去重、网络优先、内嵌最后、拼音首字母去前缀候选）。
pub fn build_poster_queue(q: &Value) -> Value {
    let sources = q.get("sources").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut network: Vec<Value> = Vec::new();
    let mut embedded: Vec<String> = Vec::new();
    let mut seen_network: Vec<(String, String)> = Vec::new();
    for src in sources {
        let url = s(&src, "url").trim();
        if url.is_empty() { continue; }
        if url.starts_with("data:") {
            if usable_embedded_image(url) && !embedded.iter().any(|x| x == url) {
                embedded.push(url.to_string());
            }
            continue;
        }
        let headers = src.get("headers").and_then(Value::as_object).cloned().unwrap_or_default();
        let key = (url.to_string(), serde_json::to_string(&headers).unwrap_or_default());
        if seen_network.iter().any(|x| x.0 == key.0 && x.1 == key.1) {
            continue;
        }
        seen_network.push(key);
        network.push(json!({
            "url": douban_image_display_url(url),
            "headers": if headers.is_empty() || is_douban_image_url(url) { Value::Null } else { Value::Object(headers) },
            "displayUrl": douban_image_display_url(url),
        }));
    }
    let name = s(q, "name").trim();
    let mut titles: Vec<String> = Vec::new();
    if !name.is_empty() {
        titles.push(name.to_string());
        // 目录源有时附加拼音首字母，原名补图失败后再试去掉前缀的片名。
        if !embedded.is_empty() && name.len() >= 2 {
            let chars: Vec<char> = name.chars().collect();
            if chars[0].is_ascii_uppercase() && ('\u{4e00}'..='\u{9fa5}').contains(&chars[1]) {
                let tail: String = chars[1..].iter().collect();
                if !tail.is_empty() {
                    titles.push(tail);
                }
            }
        }
    }
    json!({
        "network": network,
        "lookupTitles": titles,
        "embedded": embedded,
        "count": network.len() + titles.len() + embedded.len(),
    })
}

/// 异步查得候选 URL 后决定是否追加（generation 过期或已试过则丢弃）。
pub fn append_lookup(q: &Value) -> Value {
    let fresh = q.get("generation").and_then(Value::as_i64).unwrap_or(0)
        == q.get("currentGeneration").and_then(Value::as_i64).unwrap_or(-1);
    let url = s(q, "url").trim();
    let tried = q.get("triedUrls").and_then(Value::as_array).map(|a| {
        a.iter().filter_map(Value::as_str).collect::<Vec<_>>()
    }).unwrap_or_default();
    let append = fresh && !url.is_empty() && !tried.iter().any(|u| *u == url);
    json!({ "append": append, "url": if append { url } else { "" } })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "buildPosterQueue",
    };
    match action {
        "doubanImageDisplayUrl" => json!({ "url": douban_image_display_url(s(q, "url")) }),
        "isDoubanImageUrl" => json!({ "douban": is_douban_image_url(s(q, "url")) }),
        "usableEmbeddedImage" => json!({ "usable": usable_embedded_image(s(q, "url")) }),
        "appendLookup" => append_lookup(q),
        _ => build_poster_queue(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn douban_large_and_embedded() {
        assert_eq!(douban_image_display_url("https://img9.doubanio.com/view/photo/s/public/p1.jpg"), "https://img9.doubanio.com/large/s/public/p1.jpg");
        assert!(is_douban_image_url("https://img1.doubanio.com/view/subject/l/public/s.jpg"));
        assert!(usable_embedded_image("data:image/png;base64,AAAA"));
        assert!(!usable_embedded_image("data:text/plain;base64,AAAA"));
    }

    #[test]
    fn queue_priority_and_generation_guard() {
        let q = json!({ "name": "A炊烟袅袅", "sources": [
            { "url": "data:image/png;base64,AAAA" },
            { "url": "https://img9.doubanio.com/view/photo/s/public/p1.jpg", "headers": { "Referer": "x" } },
            { "url": "https://img9.doubanio.com/view/photo/s/public/p1.jpg", "headers": { "Referer": "x" } },
            { "url": "https://example.com/p.jpg", "headers": { "Referer": "y" } }
        ]});
        let r = build_poster_queue(&q);
        assert_eq!(r["network"].as_array().unwrap().len(), 2);
        assert_eq!(r["network"][0]["headers"], Value::Null);
        assert_eq!(r["network"][1]["headers"]["Referer"], "y");
        assert_eq!(r["lookupTitles"], json!(["A炊烟袅袅", "炊烟袅袅"]));
        assert_eq!(r["embedded"].as_array().unwrap().len(), 1);
        assert_eq!(append_lookup(&json!({ "generation": 2, "currentGeneration": 1, "url": "https://x" }))["append"], false);
        assert_eq!(append_lookup(&json!({ "generation": 2, "currentGeneration": 2, "url": "https://x", "triedUrls": ["https://x"] }))["append"], false);
    }
}
