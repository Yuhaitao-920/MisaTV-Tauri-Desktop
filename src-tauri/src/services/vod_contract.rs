//! VOD 契约与搜索聚合（对齐上游 `models/vod.dart`）。
//!
//! - `is_playable_media_url`：空地址、`error.mp4`、相对路径、`parse_api=…&url=…` 不可直交播放器；
//! - `is_likely_video_page`：视频网站网页播放页应交解析器 / 网页嗅探；
//! - `vod_is_folder` / `vod_is_action`：TVBox `vod_tag=1|folder` 与 `action` 的点击语义；
//! - `aggregate_search_items` / `auto_exclusions`：搜索聚合字段 `aggregatedItems` / `autoExclusions`。

use crate::models::Vod;
use serde_json::Value;

fn as_string(v: Option<&Value>) -> Option<String> {
    match v {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

/// 提取 Vod 新增字段（`tag` / `action` / `folders` / `sameFromOtherSources`）。
pub fn vod_extras(item: &Value) -> (Option<String>, Option<String>, Option<Vec<Vod>>, Option<i32>) {
    let tag = as_string(item.get("vod_tag"))
        .or_else(|| as_string(item.get("vodTag")))
        .or_else(|| as_string(item.get("tag")))
        .filter(|s| !s.is_empty());
    let action = as_string(item.get("action"))
        .filter(|s| !s.trim().is_empty());
    let folders = item
        .get("folders")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| map_vod_item(v, ""))
                .collect::<Vec<_>>()
        })
        .filter(|v| !v.is_empty());
    let same = item
        .get("sameFromOtherSources")
        .or_else(|| item.get("same_from_other_sources"))
        .and_then(Value::as_i64)
        .map(|n| n as i32)
        .filter(|n| *n > 0);
    (tag, action, folders, same)
}

/// 从 CMS JSON 条目构造 Vod（供 cms.rs 与 spider_runtime.rs 共用）。
pub fn map_vod_item(item: &Value, source: &str) -> Option<Vod> {
    let id = as_string(item.get("vod_id")).or_else(|| as_string(item.get("vodId")))?;
    let name = as_string(item.get("vod_name"))
        .or_else(|| as_string(item.get("vodName")))
        .unwrap_or_default();
    if name.is_empty() {
        return None;
    }
    let (tag, action, folders, same) = vod_extras(item);
    let (play_from, play_url) = super::vod_parse::normalize_play_fields(item);
    Some(Vod {
        id,
        name,
        cover: as_string(item.get("vod_pic")).or_else(|| as_string(item.get("vodPic"))),
        remarks: as_string(item.get("vod_remarks")).or_else(|| as_string(item.get("vodRemarks"))),
        year: as_string(item.get("vod_year")).or_else(|| as_string(item.get("vodYear"))),
        area: as_string(item.get("vod_area")).or_else(|| as_string(item.get("vodArea"))),
        actor: as_string(item.get("vod_actor")).or_else(|| as_string(item.get("vodActor"))),
        director: as_string(item.get("vod_director"))
            .or_else(|| as_string(item.get("vodDirector"))),
        content: as_string(item.get("vod_content"))
            .or_else(|| as_string(item.get("vodContent"))),
        play_from,
        play_url,
        type_id: as_string(item.get("type_id")).or_else(|| as_string(item.get("typeId"))),
        type_name: as_string(item.get("type_name")).or_else(|| as_string(item.get("typeName"))),
        source: if source.is_empty() {
            None
        } else {
            Some(source.to_string())
        },
        tag,
        action,
        folders,
        same_from_other_sources: same,
    })
}

/// `vod_tag=1|folder`：分类文件夹（点击进分类列表，而不是打开详情页）。
pub fn vod_is_folder(tag: &str) -> bool {
    let value = tag.trim().to_ascii_lowercase();
    value == "1" || value == "folder"
}

/// 带 `action` 的条目是操作项（登录 / 清除 / 打开配置页），不是影片。
pub fn vod_is_action(action: &str) -> bool {
    !action.trim().is_empty()
}

/// 最终播放地址是否可以直接交给播放器（对齐上游 `isPlayableMediaUrl`）。
pub fn is_playable_media_url(raw: &str) -> bool {
    let url = raw.trim();
    if url.is_empty() || url.to_ascii_lowercase().contains("error.mp4") {
        return false;
    }
    // Windows 本地绝对路径 `D:\...` / `D:/...`
    let bytes = url.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        return true;
    }
    if url.to_ascii_lowercase().starts_with("file://") {
        return true;
    }
    // 协议地址 `scheme://...`；`parse_api=…&url=…` 与普通相对路径因无 `://` 被挡住。
    let scheme_len = url
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'+' || *b == b'.' || *b == b'-')
        .count();
    scheme_len > 0
        && scheme_len + 3 <= url.len()
        && url.as_bytes().get(scheme_len) == Some(&b':')
        && url[scheme_len + 1..].starts_with("//")
}

/// 是否是「视频网站的网页播放页」而不是媒体直链（命中后应改走解析 / 网页嗅探）。
pub fn is_likely_video_page(raw: &str) -> bool {
    let url = raw.trim();
    let lower = url.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return false;
    }
    let path_and_query = lower
        .split_once("://")
        .map(|(_, r)| r)
        .unwrap_or("");
    let path = path_and_query.split('?').next().unwrap_or(path_and_query);
    if [".m3u8", ".mp4", ".flv", ".ts", ".mkv", ".webm", ".mov", ".avi", ".mp3", ".m4a", ".m4v", ".mpd"]
        .iter()
        .any(|ext| path.ends_with(ext))
    {
        return false;
    }
    let host = path_and_query
        .split('/')
        .next()
        .unwrap_or("")
        .split('@')
        .last()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("");
    const HOSTS: [&str; 17] = [
        "v.qq.com", "iqiyi.com", "qiyi.com", "youku.com", "mgtv.com", "bilibili.com", "sohu.com",
        "le.com", "pptv.com", "1905.com", "wasu.cn", "ixigua.com", "douyin.com", "acfun.cn",
        "tudou.com", "ruyi.tv", "migu.cn",
    ];
    HOSTS.iter().any(|h| host == *h || host.ends_with(&format!(".{h}")))
}

/// 解析 `spider.action(action)` 的返回（TVBox 契约：`{"web":"...","parse":1}` 或 `{"url":"..."}`）。
pub fn parse_spider_action_result(raw: &str) -> Value {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return serde_json::json!({ "kind": "empty", "web": "", "url": "" });
    }
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        if let Some(web) = v.get("web").and_then(Value::as_str) {
            if !web.trim().is_empty() {
                return serde_json::json!({
                    "kind": "web",
                    "web": web,
                    "url": v.get("url").and_then(Value::as_str).unwrap_or(""),
                    "parse": v.get("parse").and_then(Value::as_i64).unwrap_or(0),
                });
            }
        }
        if let Some(url) = v.get("url").and_then(Value::as_str) {
            if !url.trim().is_empty() {
                return serde_json::json!({ "kind": "url", "web": "", "url": url, "parse": 0 });
            }
        }
        return serde_json::json!({ "kind": "json", "web": "", "url": "", "data": v });
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return serde_json::json!({ "kind": "web", "web": trimmed, "url": "", "parse": 0 });
    }
    serde_json::json!({ "kind": "text", "web": "", "url": "", "text": trimmed })
}

/// 搜索聚合：合并 `items` 与 `allItems`，去重并按源名统计 `sameFromOtherSources`。
pub fn aggregate_search_items(items: &[Value], all_items: Option<&[Value]>) -> Vec<Value> {
    let source = all_items.unwrap_or(items);
    let mut out: Vec<Value> = Vec::new();
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for item in source {
        let key = format!(
            "{}|{}",
            item.get("sourceKey").and_then(Value::as_str).unwrap_or(""),
            item.get("id").and_then(Value::as_str).unwrap_or(""),
        );
        if seen.contains_key(&key) {
            continue;
        }
        seen.insert(key, out.len());
        out.push(item.clone());
    }
    // 按归一化片名统计跨源出现次数。
    let mut name_counts: std::collections::HashMap<String, i32> = std::collections::HashMap::new();
    for item in &out {
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if !name.is_empty() {
            *name_counts.entry(name).or_insert(0) += 1;
        }
    }
    for item in &mut out {
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let count = name_counts.get(&name).copied().unwrap_or(0);
        if count > 1 {
            item["sameFromOtherSources"] = Value::from(count - 1);
        }
    }
    out
}

/// 自动排除映射：被用户排除的源键 → 排除原因（对齐上游 `SearchProgress.autoExclusions`）。
pub fn auto_exclusions(reasons: &std::collections::BTreeMap<String, String>) -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in reasons {
        if !k.is_empty() && !v.is_empty() {
            map.insert(k.clone(), Value::String(v.clone()));
        }
    }
    Value::Object(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playable_url_rules() {
        assert!(is_playable_media_url("https://cdn.test/a.m3u8?token=1"));
        assert!(is_playable_media_url("D:\\Movies\\a.mp4"));
        assert!(is_playable_media_url("file:///C:/a.mp4"));
        assert!(!is_playable_media_url(""));
        assert!(!is_playable_media_url("https://cdn.test/error.mp4"));
        assert!(!is_playable_media_url("parse_api=https://x&url=y"));
        assert!(!is_playable_media_url("/relative/a.mp4"));
    }

    #[test]
    fn video_page_detection() {
        assert!(is_likely_video_page("https://v.qq.com/x/cover/abc.html"));
        assert!(!is_likely_video_page("https://v.qq.com/x/cover/a.m3u8?k=1"));
        assert!(!is_likely_video_page("https://cdn.test/a.mp4"));
    }

    #[test]
    fn folder_and_action_flags() {
        assert!(vod_is_folder("1"));
        assert!(vod_is_folder("FOLDER"));
        assert!(!vod_is_folder("2"));
        assert!(vod_is_action("login"));
        assert!(!vod_is_action("  "));
    }

    #[test]
    fn extras_from_json() {
        let item = serde_json::json!({
            "vod_id": "12", "vod_name": "分类", "vod_tag": "folder",
            "folders": [{"vod_id": "13", "vod_name": "子目录"}]
        });
        let vod = map_vod_item(&item, "site").unwrap();
        assert!(vod.is_folder());
        assert_eq!(vod.folders.as_ref().map(|v| v.len()), Some(1));
    }

    #[test]
    fn action_result_parsing() {
        assert_eq!(parse_spider_action_result(r#"{"web":"https://a.test/cfg"}"#)["kind"], "web");
        assert_eq!(parse_spider_action_result("https://a.test/cfg")["kind"], "web");
        assert_eq!(parse_spider_action_result("")["kind"], "empty");
    }

    #[test]
    fn search_aggregation_counts_sources() {
        let items = vec![
            serde_json::json!({"id": "1", "name": "同一部", "sourceKey": "a"}),
            serde_json::json!({"id": "2", "name": "同一部", "sourceKey": "b"}),
            serde_json::json!({"id": "1", "name": "同一部", "sourceKey": "a"}),
        ];
        let out = aggregate_search_items(&items, None);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0]["sameFromOtherSources"], 1);
    }
}
