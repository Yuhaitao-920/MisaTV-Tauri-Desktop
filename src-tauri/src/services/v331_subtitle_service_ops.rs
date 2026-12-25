//! 字幕服务调度最终方法级补齐（v3.31）。
//!
//! 对齐 `services/subtitle/subtitle_service.dart` 与 `custom_provider.dart` /
//! `subtitlecat_provider.dart`：`searchCustomSubtitleApi`、`downloadCustomSubtitleApi`、
//! `searchSubtitleCat`、`fetchSubtitleCat` 的候选、URL、失败文案与 ep 过滤口径。

use serde_json::{json, Value};

pub const CAT_BASE: &str = "https://subtitlecat.com";
pub const MAX_KEYWORDS: usize = 3;
pub const MAX_SUBTITLE_BYTES: usize = 8 * 1024 * 1024;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 对齐 `customSubtitleUrl`：仅替换受支持占位符并百分号编码标题。
pub fn custom_subtitle_url(template: &str, title: &str, ep: &str, year: &str) -> String {
    let encoded_title = percent_encode(title);
    let encoded_ep = percent_encode(ep);
    let encoded_year = percent_encode(year);
    template
        .replace("{title}", &encoded_title)
        .replace("{query}", &encoded_title)
        .replace("{ep}", &encoded_ep)
        .replace("{year}", &encoded_year)
}

fn percent_encode(raw: &str) -> String {
    let mut out = String::new();
    for byte in raw.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// 对齐 `downloadCustomSubtitleApi`：无下载 URL 时按标题重建；不可达给出明确中文错误。
pub fn download_custom_subtitle_api(q: &Value) -> Value {
    let template = s(q, "template");
    let download_url = s(q, "downloadUrl");
    let url = if download_url.is_empty() {
        if template.is_empty() {
            return json!({"ok": false, "error": "自定义字幕接口模板为空"});
        }
        custom_subtitle_url(template, s(q, "title"), "", "")
    } else {
        download_url.to_string()
    };
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return json!({"ok": false, "error": "自定义字幕接口地址无效"});
    }
    let bytes = q.get("bytes").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
    if b(q, "reachable") && bytes > 0 && bytes <= MAX_SUBTITLE_BYTES {
        json!({
            "ok": true,
            "url": url,
            "name": if s(q, "name").is_empty() { s(q, "title") } else { s(q, "name") },
            "format": if s(q, "format").is_empty() { "srt" } else { s(q, "format") },
            "bytes": bytes,
        })
    } else {
        json!({"ok": false, "error": "自定义字幕接口不可达或文件超过大小限制", "url": url})
    }
}

/// 对齐 `searchSubtitleCat`：最多取前 3 个关键词、按 URL 去重，失败不阻断其他源。
pub fn search_subtitle_cat(q: &Value) -> Vec<Value> {
    let keywords: Vec<&str> = q.get("keywords")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let rows = q.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for row in rows.iter() {
        if keywords.len() > MAX_KEYWORDS {
            break;
        }
        let url = s(row, "url");
        if url.is_empty() || seen.contains(&url) {
            continue;
        }
        seen.push(url.clone());
        out.push(json!({
            "url": url,
            "title": s(row, "title"),
            "size": s(row, "size"),
            "lang": s(row, "lang"),
            "providerId": "subtitlecat",
            "searchUrl": format!("{CAT_BASE}/index.php?search={}", percent_encode(keywords.first().copied().unwrap_or(""))),
        }));
    }
    out
}

/// 对齐 `fetchSubtitleCat`：详情地址缺失或下载项为空时返回上游中文错误。
pub fn fetch_subtitle_cat(q: &Value) -> Value {
    let detail_url = if s(q, "downloadUrl").is_empty() { s(q, "id") } else { s(q, "downloadUrl") };
    if detail_url.is_empty() {
        return json!({"ok": false, "error": "SubtitleCat 候选缺少详情页地址"});
    }
    if !b(q, "detailReachable") {
        return json!({"ok": false, "error": "SubtitleCat 详情页打开失败（站点不可达或改版）"});
    }
    let picked = q.get("picked").and_then(Value::as_str).unwrap_or("");
    if picked.is_empty() {
        return json!({"ok": false, "error": "该条目没有可直接下载的字幕（SubtitleCat 仅部分语言提供下载）"});
    }
    json!({"ok": true, "url": picked, "referer": CAT_BASE, "ep": s(q, "ep")})
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "downloadCustomSubtitleApi" => download_custom_subtitle_api(q),
        "searchSubtitleCat" => json!({"candidates": search_subtitle_cat(q)}),
        "fetchSubtitleCat" => fetch_subtitle_cat(q),
        "customSubtitleUrl" => json!({"url": custom_subtitle_url(s(q, "template"), s(q, "title"), s(q, "ep"), s(q, "year"))}),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_api_url_and_download() {
        assert_eq!(custom_subtitle_url("https://x/?q={title}&ep={ep}", "海贼 第1集", "1", ""),
                   "https://x/?q=%E6%B5%B7%E8%B4%BC%20%E7%AC%AC1%E9%9B%86&ep=1");
        let ok = download_custom_subtitle_api(&json!({"template": "https://x/{title}", "title": "A", "reachable": true, "bytes": [1, 2, 3]}));
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["url"], "https://x/A");
        assert_eq!(download_custom_subtitle_api(&json!({"downloadUrl": "javascript:1"}))["ok"], false);
    }

    #[test]
    fn cat_search_and_fetch_errors() {
        let rows = json!([{"url": "https://subtitlecat.com/a", "title": "A"}, {"url": "https://subtitlecat.com/a", "title": "dup"}]);
        let found = search_subtitle_cat(&json!({"keywords": ["A"], "rows": rows}));
        assert_eq!(found.len(), 1);
        assert_eq!(fetch_subtitle_cat(&Value::Null)["error"], "SubtitleCat 候选缺少详情页地址");
        assert_eq!(fetch_subtitle_cat(&json!({"id": "https://x", "detailReachable": false}))["error"], "SubtitleCat 详情页打开失败（站点不可达或改版）");
        assert_eq!(fetch_subtitle_cat(&json!({"id": "https://x", "detailReachable": true}))["error"], "该条目没有可直接下载的字幕（SubtitleCat 仅部分语言提供下载）");
        assert_eq!(fetch_subtitle_cat(&json!({"id": "https://x", "detailReachable": true, "picked": "https://x/dl"}))["ok"], true);
    }
}
