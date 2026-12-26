//! 直播订阅解析与请求头规则（对齐上游 `services/live_parser.dart` + `services/live_service.dart`）。
//!
//! - 订阅地址本身是 HLS 播放列表时当作单条直播流，避免把 `.ts` 分片当频道；
//! - 单级 UA / Referer / 公共头 + 根部 host 规则补到每个频道，频道自有声明优先；
//! - 支持 JSON 分组、M3U、TXT 三种直播单格式，并按名称合并同名频道的多条线路。

use serde_json::{json, Value};

use super::config_parser_rules::header_rule_for_url;
use super::text_utils::{
    escape_keycap_hash, extract_m3u_name, is_live_url, is_setting_line, m3u_group, m3u_meta,
    m3u_settings, normalize_group_name, split_playlist_entries,
};

pub const DEFAULT_GROUP_NAME: &str = "默认分组";
pub const DEFAULT_CHANNEL_NAME: &str = "未命名频道";
pub const CLIENT_UA: &str = "okhttp/3.12.0";

/// 已知直播服务要求的固定 UA（host 不区分大小写）。
pub fn default_ua_live_host(host: &str) -> Option<&'static str> {
    match host.trim().to_ascii_lowercase().as_str() {
        "live.ottiptv.cc" => Some("qqlive"),
        _ => None,
    }
}

/// 订阅地址本身就是一个 HLS 播放列表（而不是频道列表）。
pub fn is_direct_playlist(raw: &str) -> bool {
    let upper = raw.to_ascii_uppercase();
    upper.contains("#EXT-X-TARGETDURATION")
        || upper.contains("#EXT-X-MEDIA-SEQUENCE")
        || upper.contains("#EXT-X-STREAM-INF")
}

/// 本机 `/proxy?do=py` 蜘蛛代理地址（TVBox 直播蜘蛛取流约定）。
pub fn is_spider_proxy_url(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url.trim()) else { return false };
    if parsed.path() != "/proxy" {
        return false;
    }
    let do_val = parsed.query_pairs().find(|(k, _)| k == "do").map(|(_, v)| v.into_owned());
    if do_val.as_deref() != Some("py") {
        return false;
    }
    let host = parsed.host_str().unwrap_or("");
    host == "127.0.0.1" || host == "localhost" || host.is_empty()
}

/// `/proxy?do=live&type=txt&ext=<base64url>` 的 URL-safe base64 解码。
pub fn decode_url_safe(input: &str) -> String {
    let mut s = input.trim().split('&').next().unwrap_or("").to_string();
    s = s.replace('-', "+").replace('_', "/");
    while s.len() % 4 != 0 {
        s.push('=');
    }
    use base64::Engine;
    if let Ok(bytes) = base64::engine::general_purpose::URL_SAFE.decode(&s) {
        if let Ok(text) = String::from_utf8(bytes) {
            return text;
        }
    }
    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(&s) {
        if let Ok(text) = String::from_utf8(bytes) {
            return text;
        }
    }
    input.to_string()
}

/// 把直链播放列表包成一条可直接点播的频道。
pub fn direct_stream(name: &str, url: &str, ua: &str, referer: &str, header: Option<&Value>) -> Vec<Value> {
    let label = if name.trim().is_empty() { DEFAULT_CHANNEL_NAME } else { name };
    let group = if name.trim().is_empty() { DEFAULT_GROUP_NAME } else { name };
    vec![json!({
        "group": group,
        "channels": [{
            "name": label,
            "urls": [url],
            "ua": ua,
            "referer": referer,
            "header": header.cloned().unwrap_or(Value::Null),
        }],
    })]
}

fn field<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn header_value(headers: &Value, name: &str) -> String {
    if let Some(obj) = headers.as_object() {
        for (k, v) in obj {
            if k.eq_ignore_ascii_case(name) {
                return v.as_str().unwrap_or("").to_string();
            }
        }
    }
    String::new()
}

/// 把直播单级 UA / Referer / 公共头补到每个频道上（频道已有值优先）。
pub fn apply_defaults(groups: Vec<Value>, ua: &str, referer: &str, header: Option<&Value>) -> Vec<Value> {
    if groups.is_empty() || (ua.is_empty() && referer.is_empty() && header.is_none()) {
        return groups;
    }
    groups
        .into_iter()
        .map(|g| {
            let mut out = g.clone();
            if let Some(channels) = out.get_mut("channels").and_then(Value::as_array_mut) {
                for c in channels.iter_mut() {
                    if field(c, "ua").is_empty() && !ua.is_empty() {
                        c["ua"] = json!(ua);
                    }
                    if field(c, "referer").is_empty() && !referer.is_empty() {
                        c["referer"] = json!(referer);
                    }
                    if c.get("header").map(|v| v.is_null()).unwrap_or(true) {
                        if let Some(h) = header {
                            c["header"] = h.clone();
                        }
                    }
                }
            }
            out
        })
        .collect()
}

/// 按根部 `headers` 里的 host 规则补齐频道头；频道已带同名头时以频道为准。
pub fn apply_host_headers(groups: Vec<Value>, rules: &[Value]) -> Vec<Value> {
    if groups.is_empty() || rules.is_empty() {
        return groups;
    }
    groups
        .into_iter()
        .map(|g| {
            let mut out = g.clone();
            if let Some(channels) = out.get_mut("channels").and_then(Value::as_array_mut) {
                for c in channels.iter_mut() {
                    let urls: Vec<String> = c
                        .get("urls")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                        .unwrap_or_default();
                    let mut hit: Option<Value> = None;
                    for u in &urls {
                        if let Some(r) = header_rule_for_url(u, rules) {
                            hit = Some(r);
                            break;
                        }
                    }
                    let Some(rule) = hit else { continue };
                    let Some(rule_header) = rule.get("header").and_then(Value::as_object) else {
                        continue;
                    };
                    if rule_header.is_empty() {
                        continue;
                    }
                    let mut merged = c
                        .get("header")
                        .and_then(Value::as_object)
                        .cloned()
                        .unwrap_or_default();
                    for (k, v) in rule_header {
                        let exists = merged.keys().any(|ek| ek.eq_ignore_ascii_case(k));
                        if !exists {
                            merged.insert(k.clone(), v.clone());
                        }
                    }
                    let merged_val = Value::Object(merged.clone());
                    if field(c, "ua").is_empty() {
                        c["ua"] = json!(header_value(&merged_val, "user-agent"));
                    }
                    if field(c, "referer").is_empty() {
                        c["referer"] = json!(header_value(&merged_val, "referer"));
                    }
                    c["header"] = merged_val;
                }
            }
            out
        })
        .collect()
}

fn merge_meta_to(dst: &mut Value, src: &Value) {
    let Some(s) = src.as_object() else { return };
    let d = dst.as_object_mut().unwrap();
    for (k, v) in s {
        if k == "header" {
            if let Some(h) = v.as_object() {
                d.insert(k.clone(), Value::Object(h.clone()));
            } else if let Ok(decoded) = serde_json::from_str::<Value>(v.as_str().unwrap_or("")) {
                if let Some(h) = decoded.as_object() {
                    d.insert(k.clone(), Value::Object(h.clone()));
                }
            }
        } else {
            d.insert(k.clone(), v.clone());
        }
    }
}

fn set_if_empty(ch: &mut Value, key: &str, value: &str) {
    if field(ch, key).is_empty() && !value.is_empty() {
        ch[key] = json!(value);
    }
}

fn merge_meta_to_channel(ch: &mut Value, meta: &Value) {
    let Some(obj) = meta.as_object() else { return };
    for (k, v) in obj {
        let text = v.as_str().unwrap_or("");
        match k.as_str() {
            "header" => {
                if let Some(h) = v.as_object() {
                    if ch.get("header").map(|x| x.is_null()).unwrap_or(true) {
                        ch["header"] = Value::Object(h.clone());
                    }
                }
            }
            "catchup" => {
                if text.contains('\u{1}') {
                    let parts: Vec<&str> = text.split('\u{1}').collect();
                    ch["catchupType"] = json!(parts.first().copied().unwrap_or(""));
                    ch["catchupSource"] = json!(parts.get(1).copied().unwrap_or(""));
                    ch["catchupReplace"] = json!(parts.get(2).copied().unwrap_or(""));
                } else {
                    ch["catchupType"] = json!(text);
                }
            }
            "parse" => {
                if ch.get("parse").map(|x| x.is_null()).unwrap_or(true) {
                    if let Ok(n) = text.parse::<i64>() {
                        ch["parse"] = json!(n);
                    }
                }
            }
            "logo" => set_if_empty(ch, "logo", text),
            "epg" => set_if_empty(ch, "epg", text),
            "ua" => set_if_empty(ch, "ua", text),
            "click" => set_if_empty(ch, "click", text),
            "format" => set_if_empty(ch, "format", text),
            "origin" => set_if_empty(ch, "origin", text),
            "referer" => set_if_empty(ch, "referer", text),
            "tvg-id" => set_if_empty(ch, "tvgId", text),
            "tvg-name" => set_if_empty(ch, "tvgName", text),
            "tvg-chno" => set_if_empty(ch, "tvgChno", text),
            _ => {}
        }
    }
}

fn find_or_create_group<'a>(groups: &'a mut Vec<Value>, name: &str) -> &'a mut Value {
    let n = normalize_group_name(Some(name));
    if let Some(pos) = groups.iter().position(|g| field(g, "group") == n) {
        return &mut groups[pos];
    }
    groups.push(json!({ "group": n, "channels": [] }));
    groups.last_mut().unwrap()
}

fn add_channel(group: &mut Value, channel: Value) {
    let Some(channels) = group.get_mut("channels").and_then(Value::as_array_mut) else { return };
    let name = field(&channel, "name");
    let existing = if name.is_empty() {
        None
    } else {
        channels.iter_mut().find(|c| field(c, "name") == name)
    };
    let Some(existing) = existing else {
        channels.push(channel);
        return;
    };
    if let (Some(dst), Some(src)) = (
        existing.get_mut("urls").and_then(Value::as_array_mut),
        channel.get("urls").and_then(Value::as_array),
    ) {
        for u in src {
            if let Some(s) = u.as_str() {
                let t = s.trim();
                if is_live_url(t) && !dst.iter().any(|x| x.as_str() == Some(t)) {
                    dst.push(json!(t));
                }
            }
        }
    }
    for key in ["logo", "epg", "ua", "click", "format", "origin", "referer", "tvgId", "tvgName", "tvgChno", "header", "parse"] {
        if existing.get(key).map(|x| x.is_null()).unwrap_or(true) {
            if let Some(v) = channel.get(key) {
                existing[key] = v.clone();
            }
        }
    }
}

fn to_groups(raw_groups: Vec<Value>) -> Vec<Value> {
    let mut out = Vec::new();
    for mut g in raw_groups {
        let mut channels = Vec::new();
        if let Some(list) = g.get_mut("channels").and_then(Value::as_array_mut) {
            for mut c in list.drain(..) {
                let urls = c.get("urls").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
                if urls == 0 {
                    continue;
                }
                if field(&c, "name").is_empty() {
                    c["name"] = json!(DEFAULT_CHANNEL_NAME);
                }
                channels.push(c);
            }
        }
        if !channels.is_empty() {
            g["channels"] = json!(channels);
            out.push(g);
        }
    }
    out
}

fn normalize_json_groups(list: &[Value]) -> Vec<Value> {
    let mut result = Vec::new();
    for ge in list {
        let Some(obj) = ge.as_object() else { continue };
        let mut group_name = field(ge, "group").to_string();
        if group_name.is_empty() {
            group_name = field(ge, "name").to_string();
        }
        if group_name.is_empty() {
            group_name = DEFAULT_GROUP_NAME.to_string();
        }
        let mut out_group = find_or_create_group(&mut result, &group_name);
        let channels = ge
            .get("channels")
            .or_else(|| ge.get("channel"))
            .and_then(Value::as_array);
        let Some(channels) = channels else { continue };
        for ce in channels {
            let Some(co) = ce.as_object() else { continue };
            let mut ch = json!({
                "name": field(ce, "name"),
                "urls": co.get("urls").and_then(Value::as_array).map(|a| a.iter()
                    .filter_map(Value::as_str).map(str::trim).filter(|u| is_live_url(u))
                    .map(|u| json!(u)).collect::<Vec<_>>()).unwrap_or_default(),
                "logo": field(ce, "logo"),
                "epg": field(ce, "epg"),
                "ua": field(ce, "ua"),
                "click": field(ce, "click"),
                "format": field(ce, "format"),
                "origin": field(ce, "origin"),
                "referer": field(ce, "referer"),
                "tvgId": field(ce, "tvg-id"),
                "tvgName": field(ce, "tvg-name"),
                "tvgChno": field(ce, "tvg-chno"),
                "header": co.get("header").cloned().unwrap_or(Value::Null),
            });
            if let Ok(parse) = field(ce, "parse").parse::<i64>() {
                ch["parse"] = json!(parse);
            }
            if let Some(catchup) = ce.get("catchup").and_then(Value::as_object) {
                ch["catchupType"] = json!(field(&Value::Object(catchup.clone()), "type"));
                ch["catchupSource"] = json!(field(&Value::Object(catchup.clone()), "source"));
                ch["catchupReplace"] = json!(field(&Value::Object(catchup.clone()), "replace"));
            }
            if !field(ce, "catchup-source").is_empty() && field(&ch, "catchupSource").is_empty() {
                ch["catchupSource"] = json!(field(ce, "catchup-source"));
            }
            if !field(ce, "catchup-replace").is_empty() && field(&ch, "catchupReplace").is_empty() {
                ch["catchupReplace"] = json!(field(ce, "catchup-replace"));
            }
            add_channel(&mut out_group, ch);
        }
    }
    to_groups(result)
}

fn parse_header_string(text: &str) -> Value {
    let mut headers = serde_json::Map::new();
    for param in text.split('&') {
        let Some(idx) = param.find('=') else { continue };
        if idx == 0 {
            continue;
        }
        let k = param[..idx].trim().replace('"', "");
        let v = param[idx + 1..].trim().replace('"', "");
        headers.insert(k, json!(v));
    }
    if headers.is_empty() { Value::Null } else { json!({ "header": Value::Object(headers) }) }
}

fn parse_m3u(raw: &str) -> Vec<Value> {
    let mut result = Vec::new();
    let mut pending_meta = json!({});
    let mut current_group: Option<String> = None;
    let mut pending_channel: Option<Value> = None;
    let text = raw.replace("\r\n", "\n").replace('\r', "");
    for raw_line in text.split('\n') {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("#EXTM3U") {
            pending_meta = json!({});
            merge_meta_to(&mut pending_meta, &m3u_meta(line));
            continue;
        }
        if is_setting_line(line) {
            merge_meta_to(&mut pending_meta, &m3u_settings(line));
            continue;
        }
        if line.starts_with("#EXTINF") || line.contains("#EXTINF") {
            let group_name = normalize_group_name(Some(&m3u_group(line)));
            current_group = Some(group_name.clone());
            find_or_create_group(&mut result, &group_name);
            let mut channel = json!({ "name": extract_m3u_name(line), "urls": [] });
            merge_meta_to_channel(&mut channel, &m3u_meta(line));
            merge_meta_to_channel(&mut channel, &pending_meta);
            pending_meta = json!({});
            pending_channel = Some(channel);
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let group_name = current_group.clone().unwrap_or_else(|| DEFAULT_GROUP_NAME.to_string());
        let group = find_or_create_group(&mut result, &group_name);
        let mut channel = pending_channel.take().unwrap_or_else(|| json!({ "name": "", "urls": [] }));
        let parts: Vec<&str> = line.split('|').collect();
        let url = parts[0].trim();
        if !is_live_url(url) {
            pending_channel = Some(channel);
            continue;
        }
        if parts.len() > 1 {
            let h = parse_header_string(&parts[1..].join("|"));
            merge_meta_to(&mut pending_meta, &h);
        }
        merge_meta_to_channel(&mut channel, &pending_meta);
        let urls = channel.get_mut("urls").and_then(Value::as_array_mut).unwrap();
        if !urls.iter().any(|x| x.as_str() == Some(url)) {
            urls.push(json!(url));
        }
        add_channel(group, channel);
        pending_meta = json!({});
    }
    to_groups(result)
}

/// 对齐上游 `live_parser.dart`：`#(?=\s*[a-zA-Z][a-zA-Z0-9+.-]*://)`。
/// 网页台地址中的 `#/live?id=8` 是前端路由，不能被当作线路分隔符。
pub fn split_webview_playlist_entries(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '#' && !super::text_utils::is_keycap_at(&chars, i) {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j].is_ascii_alphabetic() {
                // 扫出 [a-zA-Z][a-zA-Z0-9+.-]*://
                let mut k = j + 1;
                while k < chars.len()
                    && (chars[k].is_ascii_alphanumeric()
                        || chars[k] == '+'
                        || chars[k] == '.'
                        || chars[k] == '-')
                {
                    k += 1;
                }
                if k + 2 < chars.len() && chars[k] == ':' && chars[k + 1] == '/' && chars[k + 2] == '/' {
                    out.push(chars[start..i].iter().collect());
                    start = i + 1;
                }
            }
        }
        i += 1;
    }
    out.push(chars[start..].iter().collect());
    out
}

fn parse_txt(raw: &str) -> Vec<Value> {
    let mut result = Vec::new();
    let text = raw.replace("\r\n", "\n").replace('\r', "");
    let mut current_group: Option<String> = None;
    let mut pending_meta = json!({});
    for raw_line in text.split('\n') {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            if is_setting_line(line) {
                merge_meta_to(&mut pending_meta, &m3u_settings(line));
            }
            continue;
        }
        if line.contains("#genre#") {
            current_group = Some(line.split(',').next().unwrap_or("").trim().to_string());
            pending_meta = json!({});
            continue;
        }
        let Some(comma) = line.find(',') else { continue };
        let group_name = current_group.clone().unwrap_or_else(|| DEFAULT_GROUP_NAME.to_string());
        let group = find_or_create_group(&mut result, &group_name);
        let mut channel = json!({ "name": line[..comma].trim(), "urls": [] });
        merge_meta_to_channel(&mut channel, &pending_meta);
        let mut urls: Vec<String> = Vec::new();
        let value = line[comma + 1..].trim();
        // 对齐上游 live_parser.dart：网页台的 #/path、#?id= 是前端路由，
        // 只有下一条线路（# 后紧跟 scheme://）才开始分隔。
        let entries = if value.contains("webview://") {
            split_webview_playlist_entries(value)
        } else {
            split_playlist_entries(value)
        };
        for part in entries {
            let url = escape_keycap_hash(part.trim());
            if is_live_url(&url) && !urls.contains(&url) {
                urls.push(url);
            }
        }
        if urls.is_empty() {
            continue;
        }
        channel["urls"] = json!(urls);
        add_channel(group, channel);
        pending_meta = json!({});
    }
    to_groups(result)
}

/// JSON 分组 / M3U / TXT 三种直播单格式统一解析。
pub fn parse_to_groups(raw: &str) -> Vec<Value> {
    let s = raw.trim();
    if s.is_empty() {
        return Vec::new();
    }
    if let Ok(decoded) = serde_json::from_str::<Value>(s) {
        if let Some(list) = decoded.as_array() {
            return normalize_json_groups(list);
        }
    }
    if s.starts_with("#EXTM3U") {
        return parse_m3u(s);
    }
    parse_txt(s)
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let groups: Vec<Value> = q.get("groups").and_then(Value::as_array).cloned().unwrap_or_default();
    let rules: Vec<Value> = q.get("rules").and_then(Value::as_array).cloned().unwrap_or_default();
    match s("action") {
        "isDirectPlaylist" => json!({ "value": is_direct_playlist(s("text")) }),
        "defaultUaLiveHost" => json!({ "ua": default_ua_live_host(s("host")) }),
        "isSpiderProxyUrl" => json!({ "value": is_spider_proxy_url(s("url")) }),
        "decodeUrlSafe" => json!({ "url": decode_url_safe(s("text")) }),
        "directStream" => json!({ "groups": direct_stream(s("name"), s("url"), s("ua"), s("referer"), q.get("header")) }),
        "parseToGroups" => json!({ "groups": parse_to_groups(s("raw")) }),
        "applyDefaults" => json!({ "groups": apply_defaults(groups, s("ua"), s("referer"), q.get("header")) }),
        "applyHostHeaders" => json!({ "groups": apply_host_headers(groups, &rules) }),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_playlist_and_ua() {
        assert!(is_direct_playlist("#EXTM3U\n#EXT-X-TARGETDURATION:10"));
        assert!(!is_direct_playlist("#EXTM3U\n#EXTINF:-1,CCTV1"));
        assert_eq!(default_ua_live_host("LIVE.OTTIPTV.CC"), Some("qqlive"));
        assert!(is_spider_proxy_url("http://127.0.0.1:9978/proxy?do=py&id=1"));
        assert!(!is_spider_proxy_url("http://example.com/proxy?do=py"));
    }

    #[test]
    fn webview_playlist_keeps_fragment_routes() {
        let raw = "电视台,webview://https://example.org/#/live?id=8#https://backup.example.org/a.m3u8";
        let groups = parse_to_groups(raw);
        let urls = groups[0]["channels"][0]["urls"].as_array().unwrap();
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[0], "webview://https://example.org/#/live?id=8");
        assert_eq!(urls[1], "https://backup.example.org/a.m3u8");
        let mixed = "频道,https://example.org/first.m3u8# webview://https://example.org/#/live";
        let groups = parse_to_groups(mixed);
        let urls = groups[0]["channels"][0]["urls"].as_array().unwrap();
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[1], "webview://https://example.org/#/live");
        assert!(parse_to_groups("频道,webview://file:///etc/passwd").is_empty());
    }

    #[test]
    fn parse_m3u_merge_duplicates_and_defaults() {
        let raw = "#EXTM3U\n#EXTINF:-1,CCTV1\nhttp://a.b/1.m3u8|User-Agent=okhttp/3.12.0\n#EXTINF:-1,CCTV1\nhttp://a.b/2.m3u8\n";
        let groups = parse_to_groups(raw);
        assert_eq!(groups.len(), 1);
        let ch = &groups[0]["channels"][0];
        assert_eq!(ch["urls"].as_array().unwrap().len(), 2);
        let with_defaults = apply_defaults(groups, "tvua", "", None);
        assert_eq!(with_defaults[0]["channels"][0]["ua"], "tvua");
    }

    #[test]
    fn parse_txt_and_decode_url_safe() {
        let raw = "央视频道,#genre#\nCCTV1,http://a.b/1.m3u8#http://a.b/2.m3u8\n";
        let groups = parse_to_groups(raw);
        assert_eq!(groups[0]["group"], "央视频道");
        assert_eq!(groups[0]["channels"][0]["urls"].as_array().unwrap().len(), 2);
        assert_eq!(decode_url_safe(&base64_url("https://a.b/live.m3u")), "https://a.b/live.m3u");
    }

    fn base64_url(s: &str) -> String {
        use base64::Engine;
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(s)
    }
}
