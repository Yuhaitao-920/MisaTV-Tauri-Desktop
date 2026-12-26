//! 网盘分享树遍历与目录请求参数（对齐上游 `services/drive/share_listing.dart`）。
//!
//! - 根目录与嵌套文件夹共享 60 页请求预算、10 次分页游标去重、目录访问去重；
//! - 取消信号即时中断；videosOnly 剔除非视频并按文件夹/文件名自然排序；
//! - 分享会话凭据与临时直链只存活于本次页面/播放器，不进入剧集地址；
//! - 夸克/UC 共用 `share/sharepage/detail` 协议参数口径。

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn bf(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub const MAX_PAGES: usize = 60;
pub const MAX_CURSORS: usize = 10;

/// 自然排序（数字段按数值比较，与上游 `compareDriveNames` 一致）。
pub fn compare_drive_names(a: &str, b: &str) -> std::cmp::Ordering {
    let aa = a.to_lowercase();
    let bb = b.to_lowercase();
    let ax: Vec<String> = aa.split(|c: char| c.is_ascii_digit()).map(|x| x.to_string()).collect();
    let bx: Vec<String> = bb.split(|c: char| c.is_ascii_digit()).map(|x| x.to_string()).collect();
    let mut pa = 0usize;
    let mut pb = 0usize;
    for i in 0..ax.len().min(bx.len()) {
        if ax[i] != bx[i] {
            return ax[i].cmp(&bx[i]);
        }
        pa += ax[i].len();
        pb += bx[i].len();
        let na = aa[pa..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>();
        let nb = bb[pb..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>();
        if !na.is_empty() && !nb.is_empty() {
            let ord = na.parse::<i64>().unwrap_or(0).cmp(&nb.parse::<i64>().unwrap_or(0));
            if ord != std::cmp::Ordering::Equal {
                return ord;
            }
        }
        pa += na.len();
        pb += nb.len();
    }
    aa.cmp(&bb)
}

/// `pages` 为 `dir -> [{cursor, next, title, nodes:[{id,name,token,isDirectory,video,size}]}]`。
/// 纯规则遍历：不执行网络请求，以便完整单测预算、去重与排序。
pub fn read_share_tree(q: &Value) -> Value {
    let label = s(q, "label");
    let root = if s(q, "root").is_empty() { "0" } else { s(q, "root") };
    let videos_only = q.get("videosOnly").and_then(Value::as_bool).unwrap_or(true);
    let pages_map = q.get("pages").unwrap_or(&Value::Null);
    let mut queue: Vec<(String, String, String)> = vec![(root.to_string(), String::new(), String::new())];
    let mut visited = BTreeSet::new();
    let mut files: BTreeMap<String, Value> = BTreeMap::new();
    let mut title = String::new();
    let mut truncated = false;
    let mut page_count = 0usize;
    let mut i = 0usize;
    while i < queue.len() {
        let (dir, token, path) = queue[i].clone();
        i += 1;
        if !visited.insert(dir.clone()) {
            continue;
        }
        let mut cursors = BTreeSet::new();
        let mut cursor = String::new();
        loop {
            if bf(q, "canceled") {
                return json!({ "error": "已取消读取分享", "canceled": true });
            }
            if page_count >= MAX_PAGES {
                truncated = true;
                break;
            }
            if cursors.len() >= MAX_CURSORS || !cursors.insert(cursor.clone()) {
                truncated = true;
                break;
            }
            let page = pages_map
                .get(&dir)
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .find(|p| s(p, "cursor") == cursor)
                        .cloned()
                        .unwrap_or_else(|| json!({"nodes": []}))
                })
                .unwrap_or_else(|| json!({"nodes": []}));
            page_count += 1;
            if title.is_empty() {
                title = s(&page, "title").to_string();
            }
            let nodes = page.get("nodes").and_then(Value::as_array).cloned().unwrap_or_default();
            for node in nodes {
                let id = s(&node, "id");
                if id.is_empty() {
                    continue;
                }
                let name = s(&node, "name");
                let folder = if path.is_empty() {
                    name.to_string()
                } else {
                    format!("{path} / {name}")
                };
                if bf(&node, "isDirectory") {
                    queue.push((id.to_string(), s(&node, "token").to_string(), folder));
                } else {
                    let is_video = bf(&node, "video")
                        || name.to_lowercase().ends_with(".mp4")
                        || name.to_lowercase().ends_with(".mkv")
                        || name.to_lowercase().ends_with(".m3u8");
                    if !videos_only || is_video {
                        files.insert(id.to_string(), json!({
                            "fid": id,
                            "token": s(&node, "token"),
                            "name": name,
                            "size": i64f(&node, "size"),
                            "folder": if path.is_empty() { "" } else { path.as_str() },
                        }));
                    }
                }
            }
            let next = s(&page, "next").to_string();
            if next.is_empty() {
                break;
            }
            cursor = next;
        }
        if truncated {
            break;
        }
    }
    let mut entries: Vec<Value> = files.into_values().collect();
    if videos_only {
        if entries.is_empty() {
            return json!({
                "error": if truncated { "已读取的目录中没有视频，请尝试分享更小的文件夹" } else { "分享中没有可播放的视频" },
                "entries": [], "truncated": truncated,
            });
        }
        entries.sort_by(|a, b| {
            compare_drive_names(s(a, "folder"), s(b, "folder"))
                .then_with(|| compare_drive_names(s(a, "name"), s(b, "name")))
        });
    }
    if title.is_empty() {
        title = entries.first().map(|e| s(e, "folder").to_string()).unwrap_or_default();
    }
    if title.is_empty() {
        title = format!("{label}分享");
    }
    json!({ "title": title, "entries": entries, "truncated": truncated, "pagesUsed": page_count })
}

/// 夸克/UC `share/sharepage/detail` 查询参数（含 `_sort` 与分页条件）。
pub fn cloud_directory_query(q: &Value) -> Value {
    let videos_only = q.get("videosOnly").and_then(Value::as_bool).unwrap_or(true);
    let root = s(q, "root");
    let page = i64f(q, "page").max(1);
    let size = i64f(q, "pageSize").max(1);
    let dir = s(q, "dir");
    json!({
        "pr": s(q, "client"),
        "fr": "pc",
        "pwd_id": s(q, "pwdId"),
        "stoken": s(q, "stoken"),
        "pdir_fid": dir,
        "force": "0",
        "_fetch_banner": "0",
        "_fetch_share": if videos_only && dir == root && page == 1 { "1" } else { "0" },
        "_fetch_total": "1",
        "_sort": "file_type:asc,file_name:asc",
        "share_fid_token": s(q, "dirToken"),
        "_page": page.to_string(),
        "_size": size.to_string(),
    })
}

/// 上游 `share_listing.dart`：`obj_category == 'video'` 或 `format_type` 以 `video/` 开头。
pub fn is_video_share_object(raw: &Value) -> bool {
    s(raw, "obj_category") == "video"
        || s(raw, "format_type").to_lowercase().starts_with("video/")
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "isVideoShareObject" => json!({ "isVideo": is_video_share_object(q.get("raw").unwrap_or(&Value::Null)) }),
        "compareNames" => json!({ "order": compare_drive_names(s(q, "a"), s(q, "b")) as i32 }),
        "readShareTree" => read_share_tree(q),
        "cloudDirectoryQuery" => cloud_directory_query(q),
        _ => json!({ "error": "unknown share_listing action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn natural_sort_handles_episode_numbers() {
        assert_eq!(compare_drive_names("第2集", "第10集"), std::cmp::Ordering::Less);
        assert_eq!(compare_drive_names("a.mp4", "a.mkv"), std::cmp::Ordering::Greater);
    }

    #[test]
    fn reads_nested_folders_with_budget_and_video_filter() {
        let q = json!({
            "action": "readShareTree", "label": "夸克", "videosOnly": true,
            "pages": {
                "0": [{"cursor": "", "title": "剧集", "next": "", "nodes": [
                    {"id": "d1", "name": "第一季", "isDirectory": true, "token": "t1"},
                    {"id": "f0", "name": "readme.txt", "isDirectory": false}
                ]}],
                "d1": [{"cursor": "", "next": "", "nodes": [
                    {"id": "f10", "name": "第10集.mp4", "isDirectory": false, "video": true, "size": 200},
                    {"id": "f2", "name": "第2集.mp4", "isDirectory": false, "video": true, "size": 100}
                ]}]
            }
        });
        let r = handle(&q);
        assert_eq!(r["title"], "剧集");
        assert_eq!(r["entries"].as_array().unwrap().len(), 2);
        assert_eq!(r["entries"][0]["name"], "第2集.mp4");
        assert_eq!(r["entries"][0]["folder"], "第一季");
    }

    #[test]
    fn cloud_query_sets_fetch_share_only_on_root_first_page() {
        let q = json!({"action": "cloudDirectoryQuery", "client": "ucpro", "pwdId": "p", "stoken": "s", "dir": "0", "root": "0", "page": 1, "pageSize": 50, "videosOnly": true});
        assert_eq!(handle(&q)["_fetch_share"], "1");
        let mut q2 = q;
        q2["page"] = json!(2);
        assert_eq!(handle(&q2)["_fetch_share"], "0");
    }

    #[test]
    fn video_object_accepts_category_or_mime() {
        assert!(is_video_share_object(&json!({"obj_category": "video"})));
        assert!(is_video_share_object(&json!({"format_type": "VIDEO/MP4"})));
        assert!(!is_video_share_object(&json!({"obj_category": "file", "format_type": "image/png"})));
    }
}
