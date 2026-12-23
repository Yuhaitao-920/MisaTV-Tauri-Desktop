//! 本地订阅 / 本地蜘蛛 / 本地包导入的纯规则（对齐 `services/local_import_service_io.dart`）。
//!
//! 所有本地内容都会复制到应用数据目录后再使用：原文件/文件夹被删除或移动
//! 不会让已导入的源失效；导入时把包内相对路径改写成 `file://` 托管路径。
use serde_json::Value;

pub const LOCAL_FILE_EXTENSIONS: &[&str] = &[
    ".py", ".js", ".jar", ".json", ".txt", ".m3u", ".m3u8",
    ".png", ".jpg", ".jpeg", ".webp", ".gif", ".ico",
];

pub fn safe_name(input: &str) -> String {
    let cleaned: String = input
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() { "local".into() } else { trimmed.to_string() }
}

fn file_stem(path: &str) -> String {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    base.rsplit_once('.')
        .filter(|(stem, ext)| !stem.is_empty() && !ext.is_empty() && ext.len() <= 8)
        .map(|(stem, _)| stem.to_string())
        .unwrap_or_else(|| base.to_string())
}

/// 脚本站点 key 用「扩展名 + 安全文件名 + 内容 md5」：重复导入更新原站点而非重复添加。
pub fn script_key(extension: &str, path: &str, md5_hex: &str) -> String {
    format!("{}_{}_{}", extension, safe_name(&file_stem(path)), md5_hex)
}

pub fn script_site(extension: &str, path: &str, md5_hex: &str) -> Value {
    let name = file_stem(path);
    let key = script_key(extension, path, md5_hex);
    serde_json::json!({
        "key": key,
        "name": name,
        "type": 3,
        "api": format!("file:///{}_{}.{}", safe_name(&name), md5_hex, extension),
    })
}

pub fn has_allowed_local_extension(lower: &str) -> bool {
    LOCAL_FILE_EXTENSIONS.iter().any(|ext| lower.contains(ext))
}

pub fn is_script_of(path: &str, extension: &str) -> bool {
    path.rsplit_once('.').map(|(_, e)| e.eq_ignore_ascii_case(extension)).unwrap_or(false)
}

/// 包内 JSON 候选文件优先级：config/api (0) > index (1) > .json (2) > .txt (3)。
pub fn json_priority(file_name: &str) -> u8 {
    let name = file_name.to_ascii_lowercase();
    if matches!(name.as_str(), "config.json" | "api.json" | "config.txt" | "api.txt") {
        return 0;
    }
    if matches!(name.as_str(), "index.json" | "index.txt") {
        return 1;
    }
    if name.ends_with(".json") { 2 } else { 3 }
}

pub fn is_json_candidate(file_name: &str) -> bool {
    let name = file_name.to_ascii_lowercase();
    name.ends_with(".json") || name.ends_with(".txt")
}

/// 去掉 JSON 前的 BOM / 说明文字与尾部内容，便于 lenient 解析。
pub fn trim_json_object(text: &str) -> &str {
    let trimmed = text.trim_start_matches('\u{feff}').trim();
    let Some(start) = trimmed.find('{') else { return ""; };
    let Some(end) = trimmed.rfind('}') else { return ""; };
    if end <= start { return ""; }
    &trimmed[start..=end]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitRef {
    pub path: String,
    pub suffix: String,
    pub query: String,
}

/// 拆出 `.py?name=X` 的查询串、`URL;md5;xxx` 的校验尾缀，
/// 以及 `./config/env.json$线路名` 的 `$` 自定义参数。
pub fn split_ref(raw: &str) -> SplitRef {
    let (before_query, query) = match raw.split_once('?') {
        Some((a, b)) => (a, format!("?{b}")),
        None => (raw, String::new()),
    };
    let (path_part, dollar) = match before_query.split_once('$') {
        Some((a, b)) => (a, format!("${b}")),
        None => (before_query, String::new()),
    };
    let (path, semi) = match path_part.split_once(';') {
        Some((a, b)) => (a, format!(";{b}")),
        None => (path_part, String::new()),
    };
    SplitRef { path: path.trim().to_string(), suffix: format!("{semi}{dollar}"), query }
}

fn join_package_path(root: &str, rel: &str) -> Option<String> {
    let mut out = String::new();
    for seg in rel.replace('\\', "/").split('/') {
        if seg.is_empty() || seg == "." { continue; }
        if seg == ".." { return None; }
        if !out.is_empty() { out.push('/'); }
        out.push_str(seg);
    }
    if out.is_empty() { None } else { Some(format!("{}/{}", root.trim_end_matches('/'), out)) }
}

/// 在本地包里找引用指向的文件：先按完整相对路径，再试去掉一级目录、最后只用文件名
/// （兼容 `clan://localhost/<包名>/...` 的虚拟前缀），与上游 `_findInPackage` 对齐。
fn find_in_package<F>(root: &str, rel: &str, exists: &F) -> Option<String>
where
    F: Fn(&str) -> bool,
{
    let clean = rel.replace('\\', "/").trim().trim_start_matches('/').to_string();
    if clean.is_empty() { return None; }
    let parts: Vec<&str> = clean.split('/').collect();
    let mut candidates: Vec<String> = Vec::new();
    if let Some(p) = join_package_path(root, &clean) { candidates.push(p); }
    if let Some(decoded) = percent_decode_component(&clean) {
        if decoded != clean {
            if let Some(p) = join_package_path(root, &decoded) { candidates.push(p); }
        }
    }
    if parts.len() > 1 {
        if let Some(p) = join_package_path(root, &parts[1..].join("/")) { candidates.push(p); }
    }
    if let Some(last) = parts.last() {
        if let Some(p) = join_package_path(root, last) { candidates.push(p); }
    }
    candidates.into_iter().find(|p| exists(p))
}

fn percent_decode_component(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = (bytes[i + 1] as char).to_digit(16)?;
            let l = (bytes[i + 2] as char).to_digit(16)?;
            out.push((h * 16 + l) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn file_url_of(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    if normalized.starts_with('/') { format!("file://{normalized}") } else { format!("file:///{normalized}") }
}

/// 把单个本地引用改写成 `file://`；找不到原文件或属于网络地址时原样返回。
pub fn local_ref<F>(value: &Value, package_root: &str, exists: &F) -> Value
where
    F: Fn(&str) -> bool,
{
    let Value::String(raw) = value else { return value.clone(); };
    let trimmed = raw.trim();
    if trimmed.is_empty() { return value.clone(); }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://")
        || lower.starts_with("file://") || lower.starts_with("proxy://")
    {
        return value.clone();
    }
    let relative = if lower.starts_with("clan://localhost/") {
        Some(&trimmed["clan://localhost/".len()..])
    } else if lower.starts_with("assets://") {
        Some(&trimmed["assets://".len()..])
    } else if lower.starts_with("pkg://") {
        Some(&trimmed["pkg://".len()..])
    } else {
        None
    };
    let source = relative.unwrap_or(trimmed);
    if relative.is_none() && (!has_allowed_local_extension(&lower) || trimmed.len() > 2048) {
        return value.clone();
    }
    let parts = split_ref(source);
    let Some(found) = find_in_package(package_root, &parts.path, exists) else { return value.clone(); };
    Value::String(format!("{}{}{}", file_url_of(&found), parts.suffix, parts.query))
}

const ROOT_FIELDS: &[&str] = &["spider", "logo", "wallpaper"];
const LIST_FIELDS: &[&str] = &["sites", "lives", "parses"];
const ITEM_FIELDS: &[&str] = &["api", "url", "jar", "playUrl", "ext", "icon", "logo"];

/// 把订阅里指向包内的相对路径改写成 `file://`（兼容 CatVod / TVBox 离线包三种写法）。
pub fn rewrite_local_paths<F>(text: &str, package_root: &str, exists: F) -> String
where
    F: Fn(&str) -> bool,
{
    let trimmed = trim_json_object(text);
    if trimmed.is_empty() { return text.to_string(); }
    let Ok(Value::Object(mut root)) = serde_json::from_str::<Value>(trimmed) else {
        return text.to_string();
    };
    for key in ROOT_FIELDS {
        if let Some(v) = root.get(*key) {
            let rewritten = local_ref(v, package_root, &exists);
            root.insert((*key).to_string(), rewritten);
        }
    }
    for list_key in LIST_FIELDS {
        let Some(Value::Array(items)) = root.get_mut(*list_key) else { continue; };
        for item in items.iter_mut() {
            let Value::Object(map) = item else { continue; };
            for field in ITEM_FIELDS {
                if let Some(v) = map.get(*field) {
                    let rewritten = local_ref(v, package_root, &exists);
                    map.insert((*field).to_string(), rewritten);
                }
            }
        }
    }
    serde_json::to_string_pretty(&Value::Object(root)).unwrap_or_else(|_| text.to_string())
}

/// 供 JS 前端调用的 JSON 预览输入（避免直接传闭包）。
pub fn rewrite_local_paths_with_files(text: &str, package_root: &str, files: &[String]) -> String {
    rewrite_local_paths(text, package_root, |p| {
        let folded = if cfg!(windows) { p.to_ascii_lowercase() } else { p.to_string() };
        files.iter().any(|f| {
            let f = if cfg!(windows) { f.to_ascii_lowercase() } else { f.clone() };
            f == folded
        })
    })
}

pub fn merge_site_entries(existing: &[Value], incoming: &[Value]) -> Vec<Value> {
    let mut keys = std::collections::HashSet::new();
    let mut out = Vec::new();
    for entry in existing.iter().chain(incoming.iter()) {
        let key = entry.get("key").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if key.is_empty() || keys.insert(key) {
            out.push(entry.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_name_and_script_key() {
        assert_eq!(safe_name("  a/b:c*d?e\"f<g>h|i  "), "a_b_c_d_e_f_g_h_i");
        assert_eq!(safe_name("   "), "local");
        let key = script_key("py", "C:/pkg/my_spider.py", "abc123");
        assert_eq!(key, "py_my_spider_abc123");
    }

    #[test]
    fn priority_and_split_ref() {
        assert_eq!(json_priority("config.json"), 0);
        assert_eq!(json_priority("index.txt"), 1);
        assert_eq!(json_priority("a.json"), 2);
        assert_eq!(json_priority("readme.txt"), 3);
        let s = split_ref("./config/env.json;md5;123$线路A?name=X");
        assert_eq!(s.path, "./config/env.json");
        assert_eq!(s.suffix, ";md5;123$线路A");
        assert_eq!(s.query, "?name=X");
    }

    #[test]
    fn rewrite_local_paths_covers_three_forms() {
        let text = r#"{
            "spider": "./spider.jar;md5;abc",
            "sites": [
                {"key":"a","api":"clan://localhost/pkg/js/site.js$线路1"},
                {"key":"b","api":"assets://pkg/py/x.py?name=Y"},
                {"key":"c","api":"https://example.com/api"},
                {"key":"d","api":"pkg://pkg/missing.js"}
            ]
        }"#;
        let files = vec![
            "/pkg/spider.jar".to_string(),
            "/pkg/js/site.js".to_string(),
            "/pkg/py/x.py".to_string(),
        ];
        let out = rewrite_local_paths_with_files(text, "/pkg", &files);
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["spider"], "file:///pkg/spider.jar;md5;abc");
        assert_eq!(v["sites"][0]["api"], "file:///pkg/js/site.js$线路1");
        assert_eq!(v["sites"][1]["api"], "file:///pkg/py/x.py?name=Y");
        assert_eq!(v["sites"][2]["api"], "https://example.com/api");
        assert_eq!(v["sites"][3]["api"], "pkg://pkg/missing.js");
    }
}
