use serde_json::Value;

use crate::models::{ParseConfig, SiteConfig, Vod, VodCategory, VodList};

use super::config_rules;

fn as_string(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

fn as_bool(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

/// 解析 TVBox JSON 订阅。兼容两种主流格式：
///   1. `{ "urls": [ {name, api, ...}, ... ] }` —— 精简订阅
///   2. `{ "sites": [ {key, name, type, api, ext, ...}, ... ] }` —— 完整 TVBox 配置（可含 spider 加固壳）
/// api 中多地址用 + 分隔时取第一个；type=3 的 csp_xxxGuard 为蜘蛛类名，原样保留。
/// 配置正文预处理：先解 base64 包裹/图片内嵌订阅，再做宽松 JSON 清洗。
/// 对齐上游 ConfigParser.parse / decodeBase64Payload / decodeEmbeddedBase64Payload。
pub fn normalize_config_text(text: &str) -> String {
    let trimmed = text.trim();
    let decoded = if config_rules::looks_like_json_body(trimmed) {
        trimmed.to_string()
    } else {
        config_rules::decode_base64_payload(trimmed)
            .or_else(|| config_rules::decode_embedded_base64_payload(trimmed))
            .unwrap_or_else(|| trimmed.to_string())
    };
    let sanitized = config_rules::sanitize_json(&decoded);
    config_rules::escape_raw_newlines_in_strings(&sanitized)
}

pub fn parse_subscription(text: &str) -> Result<Vec<SiteConfig>, String> {
    parse_subscription_with_base(text, "")
}

/// 带 baseUrl 的解析：相对路径（./xxx、../xxx）按订阅地址解析成绝对地址。
pub fn parse_subscription_with_base(text: &str, base_url: &str) -> Result<Vec<SiteConfig>, String> {
    let normalized = normalize_config_text(text);
    let root: Value = super::json_utils::parse_json_lenient(&normalized)
        .map_err(|e| format!("订阅 JSON 解析失败: {e}"))?;

    // 兼容 urls / sites 两种数组键；也允许根节点直接是数组。
    // 上游还接受只有 `live` 别名的纯直播配置（没有 sites 也能导入）。
    let empty: Vec<Value> = Vec::new();
    let items: &[Value] = if let Some(arr) = root.as_array() {
        arr
    } else if let Some(arr) = root
        .get("urls")
        .and_then(Value::as_array)
        .or_else(|| root.get("sites").and_then(Value::as_array))
    {
        arr
    } else {
        &empty
    };

    let mut sites = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for item in items {
        let name = as_string(item.get("name")).unwrap_or_default();
        let raw_api = as_string(item.get("api")).unwrap_or_default();
        let key_raw = as_string(item.get("key")).unwrap_or_default();

        // 分组标题（如 `--- 1 ---`）不是站点：上游标记为 SKIP/SEPARATOR，这里跳过。
        let is_separator = name.trim().starts_with("---") && raw_api.is_empty();
        if is_separator {
            continue;
        }
        if name.is_empty() || raw_api.is_empty() {
            continue;
        }
        // 多 API 用 + 分隔取第一个；csp_ 蜘蛛类名不含 +，原样保留。
        let api_first = raw_api.split('+').next().unwrap_or(&raw_api).trim();
        let api = if base_url.is_empty() {
            api_first.to_string()
        } else {
            config_rules::resolve_relative(base_url, api_first)
        };
        if api.is_empty() {
            continue;
        }
        let key = if key_raw.is_empty() { name.clone() } else { key_raw };
        if !seen.insert(key.clone()) {
            continue; // 去重：同一 key 只保留首个
        }
        let site_type = item.get("type").and_then(Value::as_i64).unwrap_or(0) as i32;
        // indexs 可能是数字（1）或布尔
        let indexs = as_bool(item.get("indexs"));
        // py_ 前缀蜘蛛强制 filterable=1（对齐上游 ConfigParser）。
        let filterable = key.starts_with("py_") || as_bool(item.get("filterable"));
        // ext 里的相对路径（./lib/token.json、$$$ 多段、单引号 JSON）按 baseUrl 解析。
        let ext_raw = as_string(item.get("ext")).unwrap_or_default();
        let ext = if base_url.is_empty() {
            ext_raw
        } else {
            resolve_ext_paths(&ext_raw, base_url)
        };
        sites.push(SiteConfig {
            key,
            name,
            api,
            searchable: as_bool(item.get("searchable")),
            enabled: true,
            filterable,
            site_type,
            ext,
            indexs,
            click: as_string(item.get("click")).unwrap_or_default(),
            play_url: as_string(item.get("playUrl")).unwrap_or_default(),
            jar: as_string(item.get("jar")).unwrap_or_default(),
            timeout: item.get("timeout").and_then(Value::as_i64).unwrap_or(0),
            style: as_string(item.get("style")).unwrap_or_default(),
            name_updated_at: None,
            home_page: as_string(item.get("homePage")).unwrap_or_default(),
        });
    }
    // 只有 live 别名的纯直播配置也接受（sites 为空但不报错，由调用方看 lives）。
    if sites.is_empty() && root.get("live").is_none() && root.get("lives").is_none() {
        return Err("订阅中没有可用的站点（urls / sites 均为空）".to_string());
    }
    Ok(sites)
}

/// ext 里的相对路径解析：支持 `$$$` 多段、单引号 JSON 包着的相对路径。
fn resolve_ext_paths(ext: &str, base_url: &str) -> String {
    if ext.is_empty() {
        return String::new();
    }
    // `$$$` 多段：逐段解析相对路径。
    if ext.contains("$$$") {
        return ext
            .split("$$$")
            .map(|seg| config_rules::resolve_relative(base_url, seg))
            .collect::<Vec<_>>()
            .join("$$$");
    }
    // 单引号 JSON 串：把其中 `"key": "./path"` 的相对值解析掉。
    if ext.trim_start().starts_with('{') || ext.trim_start().starts_with('\'') {
        let unquoted = ext.trim().trim_matches('\'');
        if let Ok(mut v) = serde_json::from_str::<Value>(unquoted) {
            if let Some(obj) = v.as_object_mut() {
                for (_, val) in obj.iter_mut() {
                    if let Some(s) = val.as_str() {
                        if s.starts_with("./") || s.starts_with("../") {
                            *val = Value::String(config_rules::resolve_relative(base_url, s));
                        }
                    }
                }
            }
            return serde_json::to_string(&v).unwrap_or_else(|_| ext.to_string());
        }
    }
    config_rules::resolve_relative(base_url, ext)
}

/// 苹果 CMS 采集接口直接返回影片页（对齐上游 ConfigParser.decodeUrlSubscription）：
/// 把 `{code:1,list:[...],class:[...]}` 包装成只含一个站点定义的订阅，
/// 绝不把当天的影片列表当订阅快照（否则每次刷新都产生无意义的历史版本）。
/// 非采集接口形态原样返回。
pub fn decode_url_subscription(raw: &str, url: &str) -> String {
    let body = raw.trim().to_string();
    let trimmed = body.trim_start();
    if !body.contains("\"list\"") || !trimmed.starts_with('{') {
        return body;
    }
    let root: Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(_) => return body,
    };
    let obj = match root.as_object() {
        Some(o) => o,
        None => return body,
    };
    // 已是订阅配置（含这些键）则不处理。
    const CONFIG_KEYS: &[&str] = &["sites", "lives", "live", "urls", "storeHouse"];
    if CONFIG_KEYS.iter().any(|k| obj.contains_key(*k)) {
        return body;
    }
    // code != 1 表示采集接口失败，原样返回由上层报错。
    if let Some(code) = obj.get("code") {
        if code.as_str().unwrap_or("") != "1" && code.as_i64() != Some(1) {
            return body;
        }
    }
    let list = match obj.get("list").and_then(Value::as_array) {
        Some(l) => l,
        None => return body,
    };
    let has_classes = obj.get("class").and_then(Value::as_array).map(|classes| {
        classes.iter().any(|c| {
            c.get("type_id").is_some() && c.get("type_name").and_then(Value::as_str).is_some()
        })
    }).unwrap_or(false);
    let has_videos = list.iter().any(|v| {
        v.get("vod_id").is_some() && v.get("vod_name").and_then(Value::as_str).is_some()
    });
    let is_vod_api = {
        let lower = url.to_lowercase();
        lower.contains("/provide/vod")
    };
    if !is_vod_api && !has_classes {
        return body;
    }
    if !has_videos && !(is_vod_api && has_classes && list.is_empty()) {
        return body;
    }
    // 站点地址用原始 URL（去查询串），key 用 sha256(api) 前缀，对齐上游 `cms_<sha256>`。
    let api = url.split('?').next().unwrap_or(url).trim().to_string();
    if api.is_empty() {
        return body;
    }
    let host = reqwest::Url::parse(&api)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_string()))
        .unwrap_or_else(|| "CMS".into());
    let digest = {
        use sha2::{Digest as _, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(api.as_bytes());
        format!("{:x}", hasher.finalize())
    };
    let wrapped = serde_json::json!({
        "sites": [{
            "key": format!("cms_{}", digest),
            "name": host,
            "type": 1,
            "api": api,
        }]
    });
    wrapped.to_string()
}

/// 解析订阅中的直播源（lives 数组），对齐 TVBox 格式。
pub fn parse_lives(text: &str) -> Vec<crate::models::LiveChannel> {
    let root: Value = match serde_json::from_str(text.trim()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let lives = match root.get("lives").and_then(Value::as_array) {
        Some(a) => a,
        None => return Vec::new(),
    };
    lives
        .iter()
        .filter_map(|item| {
            let name = as_string(item.get("name"))?;
            let url = as_string(item.get("url"))?;
            Some(crate::models::LiveChannel {
                name,
                url,
                group: Some(as_string(item.get("group")).unwrap_or_default()),
                logo: as_string(item.get("logo")).unwrap_or_default(),
                tvg_id: as_string(item.get("tvgId").or_else(|| item.get("tvg_id"))).unwrap_or_default(),
                tvg_name: as_string(item.get("tvgName").or_else(|| item.get("tvg_name"))).unwrap_or_default(),
                epg: as_string(item.get("epg")).unwrap_or_default(),
                ua: as_string(item.get("ua")).unwrap_or_default(),
                referer: as_string(item.get("referer")).unwrap_or_default(),
                origin: as_string(item.get("origin")).unwrap_or_default(),
                catchup_source: as_string(item.get("catchupSource").or_else(|| item.get("catchup_source"))).unwrap_or_default(),
                catchup_type: as_string(item.get("catchupType").or_else(|| item.get("catchup_type"))).unwrap_or_default(),
                epg_time_zone: as_string(item.get("epgTimeZone").or_else(|| item.get("epg_time_zone"))).unwrap_or_default(),
            })
        })
        .collect()
}

/// 订阅根部的 `parses[]`：VIP / 网页解析接口。
/// 支持 name/url/type/ext；type 缺失按 0（网页接口）处理。
pub fn parse_parses(text: &str) -> Vec<ParseConfig> {
    let root: Value = match serde_json::from_str(text.trim()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    root.get("parses")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let name = as_string(item.get("name")).unwrap_or_default();
                    let url = as_string(item.get("url"))?;
                    if url.is_empty() {
                        return None;
                    }
                    Some(ParseConfig {
                        name,
                        url,
                        ext: as_string(item.get("ext")).unwrap_or_default(),
                        parse_type: item
                            .get("type")
                            .and_then(Value::as_i64)
                            .or_else(|| {
                                item.get("type")
                                    .and_then(Value::as_str)
                                    .and_then(|s| s.parse().ok())
                            })
                            .unwrap_or(0) as i32,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// 订阅根部的 `flags[]`：被标为 VIP 的线路。
pub fn parse_flags(text: &str) -> Vec<String> {
    let root: Value = match serde_json::from_str(text.trim()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    root.get("flags")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| match v {
                    Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
                    Value::Number(n) => Some(n.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// 解析订阅 `rules[].hosts`（TVBox 代理规则，对齐上游 ProxyRules.fromRules）。
pub fn parse_rules(text: &str) -> Vec<crate::models::ProxyRuleEntry> {
    let root: Value = match serde_json::from_str(text.trim()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    root.get("rules")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|rule| {
                    let hosts = rule
                        .get("hosts")
                        .and_then(Value::as_array)
                        .map(|hs| {
                            hs.iter()
                                .filter_map(|h| match h {
                                    Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
                                    _ => None,
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    Some(crate::models::ProxyRuleEntry {
                        name: rule.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
                        hosts,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// 对齐上游 CmsSource._buildUri：只更新 CMS 自己的查询参数，其他参数（可能是
/// 签名、token 或重复 key）原样保留，绝不把整个查询串拆成 Map 后重新编码。
/// 否则带签名的地址（如 `?sign=a%2Bb&k=1&k=2`）会被重编码/丢弃而鉴权失败。
fn build_url(api: &str, params: &[(String, String)]) -> Result<String, String> {
    fn enc(value: &str) -> String {
        percent_encoding::utf8_percent_encode(value, percent_encoding::NON_ALPHANUMERIC).to_string()
    }
    let mut url = reqwest::Url::parse(api).map_err(|e| format!("站点地址无效: {e}"))?;
    let original_query = url.query().unwrap_or("").to_string();
    let fragment = url.fragment().map(|f| f.to_string());
    url.set_query(None);
    url.set_fragment(None);

    let mut pending: Vec<(String, String)> = params.to_vec();
    let mut parts: Vec<String> = Vec::new();
    for part in original_query.split('&').filter(|p| !p.is_empty()) {
        let key_raw = part.split('=').next().unwrap_or("");
        let key = percent_encoding::percent_decode_str(key_raw)
            .decode_utf8_lossy()
            .to_string();
        if let Some(pos) = pending.iter().position(|(k, _)| k == &key) {
            let (_, value) = pending.remove(pos);
            parts.push(format!("{}={}", enc(&key), enc(&value)));
        } else {
            // 原样保留，含签名与重复 key。
            parts.push(part.to_string());
        }
    }
    for (key, value) in pending {
        parts.push(format!("{}={}", enc(&key), enc(&value)));
    }

    let mut out = url.to_string();
    if !parts.is_empty() {
        out.push('?');
        out.push_str(&parts.join("&"));
    }
    if let Some(frag) = fragment {
        out.push('#');
        out.push_str(&frag);
    }
    Ok(out)
}

async fn fetch_text(url: &str) -> Result<String, String> {
    let client = crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get(url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Linux; Android 13) AppleWebKit/537.36",
        )
        .send()
        .await
        .map_err(|e| format!("请求失败: {e}"))?;
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    // 尝试 UTF-8，失败则按 GBK 解码（少量老站点仍用 GBK）。
    match String::from_utf8(bytes.to_vec()) {
        Ok(s) => Ok(s),
        Err(_) => Ok(decode_gbk(&bytes)),
    }
}

fn decode_gbk(bytes: &[u8]) -> String {
    // Windows-1252 兜底；完整 GBK 表体积大，这里对中文站点至少避免乱码崩溃。
    // 真正的 GBK 转码由前端 TextDecoder('gbk') 在必要时补做。
    bytes.iter().map(|&b| b as char).collect()
}

async fn fetch_json(url: &str) -> Result<Value, String> {
    let text = fetch_text(url).await?;
    serde_json::from_str(&text).map_err(|e| format!("CMS 返回不是合法 JSON: {e}"))
}

/// 自动识别 CMS 返回：JSON 直接解析；XML（type 0）走 XML 解析。
async fn fetch_list(url: &str, source: &str) -> Result<VodList, String> {
    let text = fetch_text(url).await?;
    let trimmed = text.trim_start();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        let root: Value = super::json_utils::parse_json_lenient(trimmed)
            .map_err(|e| format!("CMS 返回不是合法 JSON: {e}"))?;
        Ok(parse_list(&root, source))
    } else if trimmed.starts_with('<') {
        parse_xml_list(trimmed, source)
    } else {
        Err("CMS 返回格式无法识别".to_string())
    }
}

/// 解析 TVBox type 0 XML：<r><class><ty id>..</ty></class><list><video>..</video></list></r>
fn parse_xml_list(xml: &str, source: &str) -> Result<VodList, String> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut list = Vec::new();
    let mut categories = Vec::new();
    let mut cur: Option<serde_json::Map<String, Value>> = None;
    let mut tag = String::new();
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                match name.as_str() {
                    "video" => cur = Some(serde_json::Map::new()),
                    "ty" => {
                        let id = e
                            .attributes()
                            .flatten()
                            .find(|a| a.key.as_ref() == b"id")
                            .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                            .unwrap_or_default();
                        let mut m = serde_json::Map::new();
                        m.insert("type_id".into(), Value::String(id));
                        categories.push(m);
                        tag = "ty".into();
                    }
                    _ => tag = name,
                }
            }
            Ok(Event::Text(e)) => {
                let t = e.unescape().unwrap_or_default().into_owned();
                if let Some(m) = cur.as_mut() {
                    if !tag.is_empty() && tag != "video" {
                        m.insert(tag.clone(), Value::String(t));
                    }
                } else if tag == "ty" {
                    if let Some(last) = categories.last_mut() {
                        last.insert("type_name".into(), Value::String(t));
                    }
                }
            }
            Ok(Event::End(e)) if e.name().as_ref() == b"video" => {
                if let Some(m) = cur.take() {
                    let v = Value::Object(m);
                    if let Some(vod) = map_vod(&v, source) {
                        list.push(vod);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    let categories = categories
        .into_iter()
        .filter_map(|c| {
            Some(VodCategory {
                id: as_string(c.get("type_id"))?,
                name: as_string(c.get("type_name")).unwrap_or_default(),
            })
        })
        .collect();
    Ok(VodList {
        list,
        categories,
        page: 1,
        page_count: 1,
    })
}

fn map_vod(item: &Value, source: &str) -> Option<Vod> {
    super::vod_contract::map_vod_item(item, source)
}

fn parse_list(root: &Value, source: &str) -> VodList {
    let list = root
        .get("list")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|v| map_vod(v, source)).collect())
        .unwrap_or_default();

    let categories = super::vod_parse::parse_categories(root);

    let page = root.get("page").and_then(Value::as_i64).unwrap_or(1) as i32;
    let page_count = root.get("pagecount").and_then(Value::as_i64).unwrap_or(1) as i32;

    VodList {
        list,
        categories,
        page,
        page_count,
    }
}

/// csp_ 前缀是 TVBox 蜘蛛类名（如 csp_NewDouBanGuard），不是 HTTP 地址，
/// 需要使用者自备加固壳 JAR + JRE 才能执行；这里给出明确提示而非拼 URL 失败。
fn guard_spider_error(site: &SiteConfig) -> Option<String> {
    if site.site_type == 3 || site.api.starts_with("csp_") {
        Some(format!(
            "「{}」是蜘蛛站点（{}），需自备加固壳 JAR 与 JRE 才能播放；本项目不内置脚本引擎。",
            site.name, site.api
        ))
    } else {
        None
    }
}

pub async fn fetch_home(
    site: &SiteConfig,
    type_id: Option<&str>,
    page: i32,
) -> Result<VodList, String> {
    if let Some(err) = guard_spider_error(site) {
        return Err(err);
    }
    let mut params = vec![
        ("ac".to_string(), "list".to_string()),
        ("pg".to_string(), page.to_string()),
    ];
    if let Some(tid) = type_id {
        if !tid.is_empty() {
            params.push(("tid".to_string(), tid.to_string()));
        }
    }
    let url = build_url(&site.api, &params)?;
    fetch_list(&url, &site.name).await
}

pub async fn search(site: &SiteConfig, keyword: &str) -> Result<VodList, String> {
    if !site.searchable {
        return Err("该站点不支持搜索".to_string());
    }
    if let Some(err) = guard_spider_error(site) {
        return Err(err);
    }
    let url = build_url(
        &site.api,
        &[
            ("ac".to_string(), "search".to_string()),
            ("wd".to_string(), keyword.to_string()),
        ],
    )?;
    fetch_list(&url, &site.name).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_full_tvbox_config_sites() {
        let json = r#"{
            "spider": "http://example.com/shell.jar;md5;abc",
            "sites": [
                {"key":"Douban","name":"免费分享","type":3,"api":"csp_NewDouBanGuard","searchable":0,"indexs":1,"ext":"http://ext.txt"},
                {"key":"MyPan","name":"我的网盘","type":3,"api":"csp_MyPanGuard","searchable":1,"filterable":1},
                {"key":"Douban","name":"重复项","type":3,"api":"csp_Dup","searchable":0}
            ],
            "lives": [{"name":"CCTV","url":"http://x.m3u8","group":"央视"}]
        }"#;
        let sites = parse_subscription(json).expect("应解析成功");
        assert_eq!(sites.len(), 2, "重复 key 应被去重");
        assert_eq!(sites[0].api, "csp_NewDouBanGuard");
        assert_eq!(sites[0].site_type, 3);
        assert_eq!(sites[0].ext, "http://ext.txt");
        assert!(sites[0].indexs);
        assert!(sites[1].searchable);

        let lives = parse_lives(json);
        assert_eq!(lives.len(), 1);
        assert_eq!(lives[0].name, "CCTV");
        assert_eq!(lives[0].group.as_deref(), Some("央视"));
    }

    #[test]
    fn parse_legacy_urls_array() {
        let json = r#"{"urls":[{"name":"旧站点","api":"http://a.com/api.php+http://b.com/api.php","searchable":1}]}"#;
        let sites = parse_subscription(json).expect("应解析成功");
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].api, "http://a.com/api.php", "多 API 应取第一个");
        assert!(sites[0].searchable);
    }

    #[test]
    fn build_url_preserves_signature_and_duplicate_keys() {
        // 对齐上游 CmsSource._buildUri：签名/重复参数原样保留，只更新 CMS 自己的 key。
        let api = "http://api.test/?ac=list&token=a%2Bb%3D&k=1&k=2#frag";
        let params = vec![
            ("ac".to_string(), "search".to_string()),
            ("wd".to_string(), "海贼 王".to_string()),
        ];
        let out = build_url(api, &params).expect("应构建成功");
        assert!(out.contains("token=a%2Bb%3D"), "签名参数必须原样保留: {out}");
        assert!(out.contains("k=1&k=2"), "重复 key 必须保留: {out}");
        assert!(out.contains("ac=search"), "CMS 参数应被更新: {out}");
        assert!(out.contains("wd=%E6%B5%B7%E8%B4%BC%20%E7%8E%8B") || out.contains("wd=%E6%B5%B7%E8%B4%BC+%E7%8E%8B"), "中文应编码: {out}");
        assert!(out.ends_with("#frag"), "片段应保留: {out}");
    }

    #[test]
    fn build_url_without_query_appends_params() {
        let out = build_url("http://api.test/api.php", &[("ac".into(), "list".into())]).unwrap();
        assert_eq!(out, "http://api.test/api.php?ac=list");
    }

    #[test]
    fn decode_cms_vod_api_to_site() {
        // 对齐上游 decodeUrlSubscription：苹果 CMS 采集接口影片页 → 单站点定义。
        let raw = r#"{"code":1,"class":[{"type_id":1,"type_name":"电影"}],"list":[{"vod_id":1,"vod_name":"测试片"}]}"#;
        let out = decode_url_subscription(raw, "http://api.test/api.php/provide/vod?ac=list");
        let sites = parse_subscription(&out).expect("应包装成可解析的订阅");
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].api, "http://api.test/api.php/provide/vod");
        assert!(sites[0].key.starts_with("cms_"));
    }

    #[test]
    fn decode_cms_keeps_regular_subscription() {
        // 已是订阅配置（含 sites）应原样返回，不误包装。
        let raw = r#"{"sites":[{"key":"a","name":"A","api":"http://a/api.php"}]}"#;
        let out = decode_url_subscription(raw, "http://x/sub.json");
        assert!(out.contains("\"sites\""));
        assert_eq!(parse_subscription(&out).unwrap().len(), 1);
    }
}
