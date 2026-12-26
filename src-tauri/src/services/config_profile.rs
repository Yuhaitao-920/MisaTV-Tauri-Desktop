//! 多订阅档案与合并导出（对齐上游 `models/site_config.dart::ConfigProfile` +
//! `state/app_state.dart::exportMergedConfig` + `services/config_parser.dart::mergeForExport`）。
//!
//! 上游 `_MergeExportDialog` 让勾选的多个 ConfigProfile 按 key 去重合并成一份
//! 可独立运行的 TVBox 订阅 JSON，并把各档案不同的全局 spider 回填到源自己的 `jar`。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 订阅档案：保存订阅原文，作为合并导出的输入。
/// 字段对齐上游 ConfigProfile 的导出相关子集，旧 state.json 缺省自动补空。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub raw_json: String,
    #[serde(default)]
    pub imported_at: String,
    #[serde(default)]
    pub site_count: i64,
    #[serde(default)]
    pub live_count: i64,
    /// 上游 ConfigProfile.depotName：多仓显示名（仓库名，不是子仓名）。
    #[serde(default)]
    pub depot_name: String,
    /// 上游 ConfigProfile.depotOrder：子仓在多仓列表里的顺序，用于 UI 分组排序。
    #[serde(default)]
    pub depot_order: i64,
    /// 上游 ConfigProfile.lastRefreshAt：最近一次成功刷新订阅的 ISO 时间（本地导入为空）。
    #[serde(default)]
    pub last_refresh_at: String,
}

impl ConfigProfile {
    /// 从订阅原文解析上游多仓元数据（`depotName` / `depotOrder` / `lastRefreshAt`）。
    /// 兼容订阅顶层与嵌套 `profile` 对象；坏值一律安全回退，不阻断导入。
    pub fn depot_meta_from_json(raw: &str) -> (String, i64, String) {
        let Ok(v) = serde_json::from_str::<Value>(raw) else {
            return (String::new(), 0, String::new());
        };
        let mut map = v.as_object().cloned();
        if let Some(nested) = map.as_ref()
            .and_then(|m| m.get("profile"))
            .and_then(Value::as_object)
            .cloned()
        {
            map = Some(nested);
        }
        let obj = map.unwrap_or_default();
        let depot_name = str_of(obj.get("depotName"));
        let depot_order = obj.get("depotOrder").and_then(Value::as_i64).unwrap_or(0);
        let last_refresh_at = str_of(obj.get("lastRefreshAt"));
        (depot_name, depot_order, last_refresh_at)
    }

    /// 解析相对路径的基准：优先实际取到正文的地址，旧档案回落到用户填的地址。
    pub fn resolve_base_url(&self) -> &str {
        let base = self.base_url.trim();
        if !base.is_empty() {
            base
        } else {
            self.url.trim()
        }
    }

    pub fn has_content(&self) -> bool {
        !self.raw_json.trim().is_empty()
    }
}

pub fn str_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn arr_of<'a>(v: Option<&'a Value>, key: &str) -> &'a [Value] {
    v.and_then(|x| x.get(key))
        .and_then(Value::as_array)
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

/// 上游 `_MergeExportDialogState._selected`：默认勾选所有有正文的档案。
pub fn default_selected_ids(profiles: &[ConfigProfile]) -> Vec<String> {
    profiles
        .iter()
        .filter(|p| p.has_content())
        .map(|p| p.id.clone())
        .collect()
}

/// 只保留选中且确实有正文的档案，保持档案原始顺序。
pub fn normalize_selected_ids(profiles: &[ConfigProfile], selected: &[String]) -> Vec<String> {
    let set: std::collections::HashSet<&str> = selected.iter().map(|s| s.as_str()).collect();
    profiles
        .iter()
        .filter(|p| set.contains(p.id.as_str()) && p.has_content())
        .map(|p| p.id.clone())
        .collect()
}

/// 取 URL 的目录基准（`Uri.resolve('./')` 等价的纯字符串实现）。
/// 例如 `https://a.test/sub/conf.json?x=./y` → `https://a.test/sub/`。
fn base_dir(base_url: &str) -> String {
    let b = base_url.trim();
    let scheme_end = match b.find("://") {
        Some(i) => i + 3,
        None => return String::new(),
    };
    let after = &b[scheme_end..];
    let authority_end = after.find('/').unwrap_or(after.len());
    let host_port = &after[..authority_end];
    if host_port.is_empty() {
        return String::new();
    }
    let path_and_query = &after[authority_end..];
    let path = path_and_query.split(['?', '#']).next().unwrap_or("");
    let cut = path.rfind('/').map(|i| i + 1).unwrap_or(0);
    format!("{}://{}{}", &b[..scheme_end - 3], host_port, &path[..cut])
}

/// 对齐 `ConfigParser.fixContentPath`：把 JSON 字符串开头、`$$$` 之后的
/// `./` 与 `../` 按订阅地址解析成绝对地址；`api` 与 `ext` 两种位置全覆盖。
pub fn fix_content_path(base_url: &str, content: &str) -> String {
    let base = base_dir(base_url);
    if base.is_empty() || content.is_empty() {
        return content.to_string();
    }
    // 解析 "./" 相对 base_dir，"../" 相对 base_dir 的父目录。
    let dot = base.clone();
    let dot_dot = if let Some(stripped) = base.strip_suffix('/') {
        match stripped.rfind('/') {
            Some(i) => stripped[..i + 1].to_string(),
            None => base.clone(),
        }
    } else {
        base.clone()
    };
    let mut out = content.to_string();
    for (from, to) in [
        ("\"./", format!("\"{dot}")),
        ("\"../", format!("\"{dot_dot}")),
        ("'./", format!("'{dot}")),
        ("'../", format!("'{dot_dot}")),
        ("$$$./", format!("$$${dot}")),
        ("$$$../", format!("$$${dot_dot}")),
    ] {
        out = out.replace(from, &to);
    }
    out
}

/// 宽容解析订阅原文：去 BOM、找首个 `{` 与末个 `}`，坏档案返回 Err 而不影响其余档案。
pub fn parse_profile_config(raw_json: &str, base_url: &str) -> Result<Value, String> {
    let fixed = fix_content_path(base_url, raw_json.trim_start_matches('\u{feff}'));
    let start = fixed.find('{').ok_or_else(|| "配置不是 JSON 对象".to_string())?;
    let end = fixed.rfind('}').ok_or_else(|| "配置不是 JSON 对象".to_string())?;
    if end <= start {
        return Err("配置不是 JSON 对象".to_string());
    }
    let slice = &fixed[start..=end];
    serde_json::from_str(slice).map_err(|e| format!("订阅 JSON 解析失败: {e}"))
}

fn push_unique(list: &mut Vec<Value>, item: Value) {
    if !list.iter().any(|v| *v == item) {
        list.push(item);
    }
}

fn push_unique_str(list: &mut Vec<String>, s: String) {
    if !s.is_empty() && !list.iter().any(|v| *v == s) {
        list.push(s);
    }
}

fn headers_of(config: &Value, seen: &mut std::collections::HashMap<String, Value>) {
    let raw = config.get("headers");
    match raw {
        Some(Value::Array(arr)) => {
            for h in arr {
                if let Some(host) = h.get("host").map(|v| str_of(Some(v))).filter(|s| !s.is_empty()) {
                    seen.entry(host.to_lowercase()).or_insert_with(|| h.clone());
                }
            }
        }
        Some(Value::Object(map)) => {
            for (host, header) in map {
                if !host.is_empty() {
                    let key = host.to_lowercase();
                    seen.entry(key).or_insert_with(|| {
                        let mut m = Map::new();
                        m.insert("host".into(), Value::String(host.clone()));
                        m.insert("header".into(), header.clone());
                        Value::Object(m)
                    });
                }
            }
        }
        _ => {}
    }
}

/// 对齐 `ConfigParser.mergeForExport`：按 key 去重（先到先得），
/// 把各档案不同的全局 spider 回填到源自己的 jar，并合并直播/解析与全局配置。
pub fn merge_for_export(configs: &[Value]) -> Value {
    let spider = configs
        .iter()
        .map(|c| str_of(c.get("spider")))
        .find(|s| !s.is_empty())
        .unwrap_or_default();

    let mut sites: Vec<Value> = Vec::new();
    let mut seen_keys = std::collections::HashSet::new();
    let mut parses: Vec<Value> = Vec::new();
    let mut lives: Vec<Value> = Vec::new();
    let mut live_keys = std::collections::HashSet::new();
    let mut flags: Vec<String> = Vec::new();
    let mut hosts: Map<String, Value> = Map::new();
    let mut rules: Vec<Value> = Vec::new();
    let mut doh: Vec<String> = Vec::new();
    let mut ads: Vec<String> = Vec::new();
    let mut proxy: Vec<Value> = Vec::new();
    let mut headers: std::collections::HashMap<String, Value> = std::collections::HashMap::new();

    for c in configs {
        let c_spider = str_of(c.get("spider"));
        for site in arr_of(Some(c), "sites") {
            let key = str_of(site.get("key"));
            if key.is_empty() || !seen_keys.insert(key.clone()) {
                continue;
            }
            let jar = str_of(site.get("jar"));
            let fallback_jar = if jar.is_empty()
                && !c_spider.is_empty()
                && c_spider != spider
            {
                c_spider.clone()
            } else {
                String::new()
            };
            if fallback_jar.is_empty() {
                sites.push(site.clone());
            } else if let Some(obj) = site.as_object() {
                let mut next = obj.clone();
                next.insert("jar".into(), Value::String(fallback_jar));
                sites.push(Value::Object(next));
            } else {
                sites.push(site.clone());
            }
        }
        for p in arr_of(Some(c), "parses") {
            let name = str_of(p.get("name"));
            let url = str_of(p.get("url"));
            if !parses
                .iter()
                .any(|e| str_of(e.get("name")) == name && str_of(e.get("url")) == url)
            {
                parses.push(p.clone());
            }
        }
        for live in arr_of(Some(c), "lives").iter().chain(arr_of(Some(c), "live")) {
            let key = format!("{}|{}", str_of(live.get("name")), str_of(live.get("url")));
            if live_keys.insert(key) {
                lives.push(live.clone());
            }
        }
        for f in arr_of(Some(c), "flags") {
            push_unique_str(&mut flags, str_of(Some(f)));
        }
        if let Some(h) = c.get("hosts").and_then(Value::as_object) {
            for (k, v) in h {
                hosts.insert(k.clone(), v.clone());
            }
        }
        for r in arr_of(Some(c), "rules") {
            push_unique(&mut rules, r.clone());
        }
        for s in arr_of(Some(c), "doh") {
            push_unique_str(&mut doh, str_of(Some(s)));
        }
        for s in arr_of(Some(c), "ads") {
            push_unique_str(&mut ads, str_of(Some(s)));
        }
        for p in arr_of(Some(c), "proxy") {
            push_unique(&mut proxy, p.clone());
        }
        headers_of(c, &mut headers);
    }

    let mut out = Map::new();
    out.insert("sites".into(), Value::Array(sites));
    out.insert("parses".into(), Value::Array(parses));
    out.insert("lives".into(), Value::Array(lives));
    out.insert(
        "flags".into(),
        Value::Array(flags.into_iter().map(Value::String).collect()),
    );
    out.insert("spider".into(), Value::String(spider));
    out.insert("jarCache".into(), Value::String(String::new()));
    out.insert("danmaku".into(), Value::String(String::new()));
    out.insert("wallpaper".into(), Value::String(String::new()));
    out.insert("hosts".into(), Value::Object(hosts));
    out.insert("rules".into(), Value::Array(rules));
    out.insert(
        "doh".into(),
        Value::Array(doh.into_iter().map(Value::String).collect()),
    );
    out.insert(
        "ads".into(),
        Value::Array(ads.into_iter().map(Value::String).collect()),
    );
    out.insert("proxy".into(), Value::Array(proxy));
    if !headers.is_empty() {
        let mut list: Vec<Value> = headers.into_values().collect();
        list.sort_by(|a, b| str_of(a.get("host")).cmp(&str_of(b.get("host"))));
        out.insert("headers".into(), Value::Array(list));
    }
    Value::Object(out)
}

/// 2 空格缩进的稳定 JSON 序列化（对齐 `JsonEncoder.withIndent('  ')`）。
pub fn pretty_json(v: &Value) -> String {
    let mut out = String::new();
    write_pretty(v, 0, &mut out);
    out
}

fn write_pretty(v: &Value, depth: usize, out: &mut String) {
    match v {
        Value::String(s) => {
            out.push('"');
            for ch in s.chars() {
                match ch {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Null => out.push_str("null"),
        Value::Array(arr) => {
            if arr.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                for _ in 0..=depth {
                    out.push_str("  ");
                }
                write_pretty(item, depth + 1, out);
            }
            out.push('\n');
            for _ in 0..depth {
                out.push_str("  ");
            }
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (i, (k, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                for _ in 0..=depth {
                    out.push_str("  ");
                }
                write_pretty(&Value::String(k.clone()), depth + 1, out);
                out.push_str(": ");
                write_pretty(item, depth + 1, out);
            }
            out.push('\n');
            for _ in 0..depth {
                out.push_str("  ");
            }
            out.push('}');
        }
        _ => out.push_str("null"),
    }
}

/// 对齐 `AppState.exportMergedConfig`：单份坏档案跳过，全部坏/无选中抛错。
pub fn export_merged_config(
    profiles: &[ConfigProfile],
    selected: &[String],
) -> Result<String, String> {
    let ids = normalize_selected_ids(profiles, selected);
    let mut configs = Vec::new();
    for p in profiles {
        if !ids.contains(&p.id) {
            continue;
        }
        if let Ok(c) = parse_profile_config(&p.raw_json, p.resolve_base_url()) {
            configs.push(c);
        }
    }
    if configs.is_empty() {
        return Err("没有可导出的配置".to_string());
    }
    Ok(pretty_json(&merge_for_export(&configs)))
}

/// 从一次订阅导入构造档案；重复导入同一 url 时保留原 id 与首次导入时间。
pub fn profile_of_import(
    url: &str,
    raw_body: &str,
    site_count: i64,
    live_count: i64,
    existing: Option<&ConfigProfile>,
    local_seq: i64,
) -> ConfigProfile {
    let trimmed_url = url.trim();
    let name = if trimmed_url.is_empty() {
        format!("本地配置 {local_seq}")
    } else {
        let host = trimmed_url
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .trim();
        if host.is_empty() {
            trimmed_url.to_string()
        } else {
            host.to_string()
        }
    };
    let id = match existing {
        Some(e) if !e.id.is_empty() => e.id.clone(),
        _ if trimmed_url.is_empty() => format!("profile-local-{local_seq}"),
        _ => {
            let mut acc: u64 = 14695981039346656037;
            for b in trimmed_url.as_bytes() {
                acc ^= *b as u64;
                acc = acc.wrapping_mul(1099511628211);
            }
            format!("profile-{:016x}", acc)
        }
    };
    let (depot_name, depot_order, last_refresh_at) = match existing {
        Some(e) => (e.depot_name.clone(), e.depot_order, e.last_refresh_at.clone()),
        None => ConfigProfile::depot_meta_from_json(raw_body),
    };
    ConfigProfile {
        id,
        name: existing.map(|e| e.name.clone()).unwrap_or(name),
        url: trimmed_url.to_string(),
        base_url: if trimmed_url.is_empty() {
            String::new()
        } else {
            trimmed_url.to_string()
        },
        raw_json: raw_body.to_string(),
        imported_at: existing
            .map(|e| e.imported_at.clone())
            .unwrap_or_else(|| format!("local-{local_seq}")),
        site_count,
        live_count,
        depot_name,
        depot_order,
        last_refresh_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(id: &str, name: &str, url: &str, raw: &str, sites: i64, lives: i64) -> ConfigProfile {
        ConfigProfile {
            id: id.into(),
            name: name.into(),
            url: url.into(),
            base_url: url.into(),
            raw_json: raw.into(),
            imported_at: "2026-12-23T10:00:00".into(),
            site_count: sites,
            live_count: lives,
            depot_name: String::new(),
            depot_order: 0,
            last_refresh_at: String::new(),
        }
    }

    #[test]
    fn default_selection_skips_lazy_profiles() {
        let profiles = vec![
            p("a", "A", "https://a.test/c.json", "{}", 1, 0),
            p("b", "B", "https://b.test/c.json", "  ", 0, 0),
            p("c", "C", "https://c.test/c.json", "{}", 2, 3),
        ];
        assert_eq!(default_selected_ids(&profiles), vec!["a", "c"]);
        assert_eq!(normalize_selected_ids(&profiles, &["c".into(), "b".into()]), vec!["c"]);
    }

    #[test]
    fn fix_content_path_resolves_api_ext_and_delimiter() {
        let base = "https://a.test/sub/conf.json?x=1";
        let raw = r#"{"api":"./api.json","ext":{"p":"../lib/t.json"},"jar":"$$$./jar/x.jar"}"#;
        assert_eq!(
            fix_content_path(base, "\"../lib/t.json\""),
            "\"https://a.test/lib/t.json\""
        );
        assert_eq!(
            fix_content_path(base, raw),
            raw.replace("\"./", "\"https://a.test/sub/")
                .replace("\"../", "\"https://a.test/")
                .replace("$$$./", "$$$https://a.test/sub/")
        );
    }

    #[test]
    fn merge_for_export_dedups_and_backfills_spider_jar() {
        let a = serde_json::json!({
            "spider": "http://cdn.test/common.jar;md5;abc",
            "sites": [{"key": "k1", "name": "A", "api": "a", "jar": ""},
                      {"key": "dup", "name": "A2", "api": "a2"}],
            "parses": [{"name": "p1", "url": "https://p1"}],
            "lives": [{"name": "CCTV", "url": "https://live/1"}],
            "flags": ["vip"],
            "hosts": {"a.test": "1.2.3.4"},
            "doh": ["https://doh"],
            "headers": [{"host": "A.Test", "header": {"User-Agent": "ua1"}}]
        });
        let b = serde_json::json!({
            "spider": "http://cdn.test/other.jar;md5;def",
            "sites": [{"key": "k1", "name": "B", "api": "b"},
                      {"key": "k2", "name": "B2", "api": "b2", "jar": ""}],
            "parses": [{"name": "p1", "url": "https://p1"}, {"name": "p2", "url": "https://p2"}],
            "live": [{"name": "CCTV", "url": "https://live/1"}, {"name": "CCTV2", "url": "https://live/2"}],
            "flags": ["vip", "svip"],
            "headers": [{"host": "a.test", "header": {"User-Agent": "ua2"}}]
        });
        let merged = merge_for_export(&[a, b]);
        assert_eq!(
            str_of(merged.get("spider")),
            "http://cdn.test/common.jar;md5;abc"
        );
        let sites = merged.get("sites").unwrap().as_array().unwrap();
        assert_eq!(sites.len(), 3);
        assert_eq!(str_of(sites[0].get("name")), "A");
        assert_eq!(str_of(sites[1].get("name")), "A2");
        assert_eq!(str_of(sites[2].get("name")), "B2");
        assert_eq!(
            str_of(sites[2].get("jar")),
            "http://cdn.test/other.jar;md5;def"
        );
        assert_eq!(merged.get("parses").unwrap().as_array().unwrap().len(), 2);
        assert_eq!(merged.get("lives").unwrap().as_array().unwrap().len(), 2);
        assert_eq!(merged.get("flags").unwrap().as_array().unwrap().len(), 2);
        assert_eq!(
            merged.get("headers").unwrap().as_array().unwrap()[0]
                .get("header")
                .unwrap()
                .get("User-Agent")
                .map(|v| str_of(Some(v)))
                .unwrap_or_default(),
            "ua1"
        );
    }

    #[test]
    fn export_merged_config_skips_bad_profile() {
        let profiles = vec![
            p("a", "A", "", "not json", 0, 0),
            p("b", "B", "", r#"{"sites":[{"key":"k","name":"N","api":"https://a"}]}"#, 1, 0),
        ];
        let text = export_merged_config(&profiles, &default_selected_ids(&profiles)).unwrap();
        assert!(text.contains("\"name\": \"N\""));
        assert!(export_merged_config(&profiles, &[]).is_err());
    }

    #[test]
    fn depot_meta_from_import_populates_upstream_fields() {
        let raw = r#"{"depotName":"主仓","depotOrder":3,"lastRefreshAt":"2026-12-26T08:00:00","sites":[]}"#;
        let prof = profile_of_import("https://a.test/c.json", raw, 0, 0, None, 1);
        assert_eq!(prof.depot_name, "主仓");
        assert_eq!(prof.depot_order, 3);
        assert_eq!(prof.last_refresh_at, "2026-12-26T08:00:00");
        let serialized = serde_json::to_value(&prof).unwrap();
        assert_eq!(serialized["depotName"], "主仓");
        assert_eq!(serialized["depotOrder"], 3);
        assert_eq!(ConfigProfile::depot_meta_from_json("bad"), (String::new(), 0, String::new()));
    }
}
