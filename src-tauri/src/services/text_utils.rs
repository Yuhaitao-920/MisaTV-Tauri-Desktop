//! 对齐上游 `core/utils/text_utils.dart`：M3U 元数据 / 分组名 / 设置行 /
//! TVBox URL 内联请求头 / 井号键帽分集。纯规则，无副作用。
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const DEFAULT_GROUP_NAME: &str = "直播";
pub const LEGACY_DEFAULT_GROUP_NAME: &str = "Ungrouped";
pub const DEFAULT_CHANNEL_NAME: &str = "Unnamed";

static RE_TVG_LOGO: Lazy<Regex> = Lazy::new(|| Regex::new(r#"tvg-logo="(.*?)""#).unwrap());
static RE_TVG_URL: Lazy<Regex> = Lazy::new(|| Regex::new(r#"tvg-url="(.*?)""#).unwrap());
static RE_TVG_ID: Lazy<Regex> = Lazy::new(|| Regex::new(r#"tvg-id="(.*?)""#).unwrap());
static RE_TVG_NAME: Lazy<Regex> = Lazy::new(|| Regex::new(r#"tvg-name="(.*?)""#).unwrap());
static RE_TVG_CHNO: Lazy<Regex> = Lazy::new(|| Regex::new(r#"tvg-chno="(.*?)""#).unwrap());
static RE_UA: Lazy<Regex> = Lazy::new(|| Regex::new(r#"http-user-agent="(.*?)""#).unwrap());
static RE_CATCHUP: Lazy<Regex> = Lazy::new(|| Regex::new(r#"catchup="(.*?)""#).unwrap());
static RE_CATCHUP_SOURCE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"catchup-source="(.*?)""#).unwrap());
static RE_CATCHUP_REPLACE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"catchup-replace="(.*?)""#).unwrap());
static RE_GROUP_TITLE: Lazy<Regex> = Lazy::new(|| Regex::new(r#"group-title="(.*?)""#).unwrap());
static RE_EP_NAME: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s*,\s*(.+?)\s*$").unwrap());
static RE_AUTHORITY: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)^https?://[^/?#]+").unwrap());
static RE_INLINE_HEADER: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)@(referer|referrer|user-agent|ua|cookie)=").unwrap());
static RE_HTTP_PREFIX: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^https?://").unwrap());

pub fn first_group(text: &str, re: &Regex) -> String {
    re.captures(text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}

pub fn normalize_group_name(name: Option<&str>) -> String {
    match name {
        None => DEFAULT_GROUP_NAME.to_string(),
        Some(raw) => {
            let t = raw.trim();
            if t.is_empty() || t.eq_ignore_ascii_case(LEGACY_DEFAULT_GROUP_NAME) {
                DEFAULT_GROUP_NAME.to_string()
            } else {
                t.to_string()
            }
        }
    }
}

pub fn is_live_url(url: &str) -> bool {
    !url.is_empty()
        && (url.starts_with("http")
            || url.starts_with("webview://http://")
            || url.starts_with("webview://https://")
            || url.starts_with("rtp")
            || url.starts_with("rtsp")
            || url.starts_with("rtmp")
            || url.starts_with("tvbus://"))
}

/// 取 #EXTINF 最后一个逗号后的频道名，兼容引号内逗号。
pub fn extract_m3u_name(line: &str) -> String {
    let in_quote = line.bytes().filter(|&b| b == b'"').count() % 2 == 1;
    if !in_quote {
        return RE_EP_NAME
            .captures(line)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();
    }
    // 引号未闭合时按最后一个 `",` 之后查找
    if let Some(idx) = line.rfind("\",") {
        return line[idx + 2..].trim().to_string();
    }
    RE_EP_NAME
        .captures(line)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_default()
}

pub fn m3u_meta(line: &str) -> Value {
    let mut out = serde_json::Map::new();
    let mut put = |k: &str, v: String| {
        if !v.is_empty() {
            out.insert(k.to_string(), json!(v));
        }
    };
    put("logo", first_group(line, &RE_TVG_LOGO));
    // 复刻上游怪癖：tvg-url 会子串命中 x-tvg-url
    put("epg", first_group(line, &RE_TVG_URL));
    put("tvg-id", first_group(line, &RE_TVG_ID));
    put("tvg-name", first_group(line, &RE_TVG_NAME));
    put("tvg-chno", first_group(line, &RE_TVG_CHNO));
    put("ua", first_group(line, &RE_UA));
    let catchup = first_group(line, &RE_CATCHUP);
    let source = first_group(line, &RE_CATCHUP_SOURCE);
    let replace = first_group(line, &RE_CATCHUP_REPLACE);
    if !catchup.is_empty() || !source.is_empty() || !replace.is_empty() {
        put("catchup", format!("{catchup}\u{1}{source}\u{1}{replace}"));
    }
    Value::Object(out)
}

pub fn m3u_group(line: &str) -> String {
    first_group(line, &RE_GROUP_TITLE)
}

pub fn is_setting_line(line: &str) -> bool {
    line.starts_with("ua")
        || line.starts_with("parse")
        || line.starts_with("click")
        || line.starts_with("player")
        || line.starts_with("header")
        || line.starts_with("format")
        || line.starts_with("origin")
        || line.starts_with("referer")
        || line.starts_with("#EXTHTTP:")
        || line.starts_with("#EXTVLCOPT:")
        || line.starts_with("#KODIPROP:")
}

fn setting_value(line: &str, key: &str) -> String {
    let needle = format!("{key}=");
    let Some(idx) = line.find(&needle) else {
        return String::new();
    };
    line[idx + needle.len()..]
        .trim()
        .replace('"', "")
}

pub fn m3u_settings(line: &str) -> Value {
    let mut out = serde_json::Map::new();
    let mut put = |k: &str, v: String| {
        if !v.is_empty() {
            out.insert(k.to_string(), json!(v));
        }
    };
    if line.starts_with("ua") {
        put("ua", setting_value(line, "ua"));
    }
    if line.starts_with("parse") {
        put("parse", setting_value(line, "parse"));
    }
    if line.starts_with("click") {
        put("click", setting_value(line, "click"));
    }
    if line.starts_with("header") {
        put("header", setting_value(line, "header"));
    }
    if line.starts_with("format") {
        put("format", setting_value(line, "format"));
    }
    if line.starts_with("origin") {
        put("origin", setting_value(line, "origin"));
    }
    if line.starts_with("referer") {
        put("referer", setting_value(line, "referer"));
    }
    if line.starts_with("#EXTHTTP:") {
        put("header", line.rsplit("#EXTHTTP:").next().unwrap_or("").trim().to_string());
    }
    if line.starts_with("#EXTVLCOPT:") {
        if line.contains("http-user-agent") {
            put("ua", setting_value(line, "http-user-agent"));
        }
        if line.contains("http-origin") {
            put("origin", setting_value(line, "http-origin"));
        }
        if line.contains("http-referrer") {
            put("referer", setting_value(line, "http-referrer"));
        }
    }
    if line.starts_with("#KODIPROP:") && line.contains("manifest_type=") {
        put("format", setting_value(line, "manifest_type"));
    }
    Value::Object(out)
}

/// TVBox 的后缀只从 authority 之后按受支持的请求头名称拆分，
/// 不截断用户名/密码/域名，也不误伤查询串中的 `@token=`。
fn inline_header_matches(url: &str) -> Vec<(usize, usize, String)> {
    let Some(auth) = RE_AUTHORITY.find(url) else {
        return Vec::new();
    };
    RE_INLINE_HEADER
        .find_iter(&url[auth.end()..])
        .map(|m| {
            let key = m.as_str()[1..m.as_str().len() - 1].to_ascii_lowercase();
            (auth.end() + m.start(), auth.end() + m.end(), key)
        })
        .collect()
}

pub fn split_url_headers_clean(raw: &str) -> String {
    let s = raw.trim();
    let matches = inline_header_matches(s);
    match matches.first() {
        Some((start, _, _)) => s[..*start].to_string(),
        None => s.to_string(),
    }
}

pub fn split_url_headers(raw: &str) -> Value {
    let s = raw.trim();
    let matches = inline_header_matches(s);
    let mut out = serde_json::Map::new();
    for (i, (start, end, key)) in matches.iter().enumerate() {
        let stop = if i + 1 == matches.len() {
            s.len()
        } else {
            matches[i + 1].0
        };
        let value = s[*end..stop].trim().to_string();
        if value.is_empty() {
            continue;
        }
        let canonical = match key.as_str() {
            "referer" | "referrer" => "Referer",
            "user-agent" | "ua" => "User-Agent",
            "cookie" => "Cookie",
            _ => continue,
        };
        out.entry(canonical.to_string()).or_insert(json!(value));
    }
    Value::Object(out)
}

/// 判断下标处的 `#` 是否为井号键帽（`#️⃣` / `#⃣`）。
pub fn is_keycap_at(chars: &[char], idx: usize) -> bool {
    let rest = &chars[idx + 1..];
    if rest.first() == Some(&'\u{FE0F}') {
        rest.get(1) == Some(&'\u{20E3}')
    } else {
        rest.first() == Some(&'\u{20E3}')
    }
}

/// TVBox 用 # 分集 / 分线路，但井号键帽是一个完整字符。
pub fn split_playlist_entries(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut start = 0usize;
    for (i, c) in chars.iter().enumerate() {
        if *c == '#' && !is_keycap_at(&chars, i) {
            out.push(chars[start..i].iter().collect());
            start = i + 1;
        }
    }
    out.push(chars[start..].iter().collect());
    out
}

/// HTTP URL 中的裸 # 会被当成 fragment，仅键帽 `#️⃣` / `#⃣` 编码。
pub fn escape_keycap_hash(value: &str) -> String {
    if !value.contains('#') || !RE_HTTP_PREFIX.is_match(value) {
        return value.to_string();
    }
    let chars: Vec<char> = value.chars().collect();
    let mut out = String::with_capacity(value.len());
    for (i, c) in chars.iter().enumerate() {
        if *c == '#' && is_keycap_at(&chars, i) {
            out.push_str("%23");
        } else {
            out.push(*c);
        }
    }
    out
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    let text = q.get("text").and_then(Value::as_str).unwrap_or("");
    let value = q.get("value").and_then(Value::as_str).unwrap_or(text);
    match action {
        "normalizeGroupName" => json!({ "name": normalize_group_name(q.get("name").and_then(Value::as_str)) }),
        "isLiveUrl" => json!({ "live": is_live_url(&value) }),
        "extractM3uName" => json!({ "name": extract_m3u_name(&value) }),
        "m3uMeta" => m3u_meta(&value),
        "m3uGroup" => json!({ "group": m3u_group(&value) }),
        "isSettingLine" => json!({ "setting": is_setting_line(&value) }),
        "m3uSettings" => m3u_settings(&value),
        "splitUrlHeadersClean" => json!({ "url": split_url_headers_clean(&value) }),
        "splitUrlHeaders" => split_url_headers(&value),
        "splitPlaylistEntries" => json!({ "entries": split_playlist_entries(&value) }),
        "escapeKeycapHash" => json!({ "value": escape_keycap_hash(&value) }),
        _ => json!({
            "defaultGroupName": DEFAULT_GROUP_NAME,
            "legacyDefaultGroupName": LEGACY_DEFAULT_GROUP_NAME,
            "defaultChannelName": DEFAULT_CHANNEL_NAME,
            "normalizeGroupName": normalize_group_name(q.get("name").and_then(Value::as_str)),
            "isLiveUrl": is_live_url(&value),
            "extractM3uName": extract_m3u_name(&value),
            "m3uMeta": m3u_meta(&value),
            "m3uGroup": m3u_group(&value),
            "isSettingLine": is_setting_line(&value),
            "m3uSettings": m3u_settings(&value),
            "splitUrlHeadersClean": split_url_headers_clean(&value),
            "splitUrlHeaders": split_url_headers(&value),
            "splitPlaylistEntries": split_playlist_entries(&value),
            "escapeKeycapHash": escape_keycap_hash(&value),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_group_handles_null_legacy_and_whitespace() {
        assert_eq!(normalize_group_name(None), "直播");
        assert_eq!(normalize_group_name(Some("  ")), "直播");
        assert_eq!(normalize_group_name(Some("UNGROUPED")), "直播");
        assert_eq!(normalize_group_name(Some(" 央视 ")), "央视");
    }

    #[test]
    fn extract_name_keeps_commas_inside_quotes() {
        assert_eq!(
            extract_m3u_name("#EXTINF:-1 tvg-name=\"A,B\",CCTV,新闻"),
            "B\",CCTV,新闻"
        );
        assert_eq!(
            extract_m3u_name("#EXTINF:-1 tvg-name=\"A,B\",CCTV,新闻\""),
            "CCTV,新闻\""
        );
    }

    #[test]
    fn m3u_meta_includes_catchup_triplet_and_epg_substring() {
        let line = r#"#EXTINF:-1 tvg-logo="a.png" x-tvg-url="epg.xml" catchup="append" catchup-source="?utc=${utc}" group-title="央视"#;
        let m = m3u_meta(line);
        assert_eq!(m["logo"], "a.png");
        assert_eq!(m["epg"], "epg.xml");
        assert_eq!(m["catchup"], "append\u{1}?utc=${utc}\u{1}");
        assert_eq!(m3u_group(line), "");
    }

    #[test]
    fn settings_line_parses_vlc_and_kodi() {
        let v = "#EXTVLCOPT:http-user-agent=Mozilla/5.0";
        assert!(is_setting_line(v));
        assert_eq!(m3u_settings(v)["ua"], "Mozilla/5.0");
        assert_eq!(
            m3u_settings("#KODIPROP:manifest_type=hls")["format"],
            "hls"
        );
    }

    #[test]
    fn inline_headers_only_after_authority() {
        let raw = "https://user@host.com/live.m3u8?auth=@token=1@Referer=https://a.com@User-Agent=Mozilla";
        assert_eq!(
            split_url_headers_clean(raw),
            "https://user@host.com/live.m3u8?auth=@token=1"
        );
        let h = split_url_headers(raw);
        assert_eq!(h["Referer"], "https://a.com");
        assert_eq!(h["User-Agent"], "Mozilla");
        assert!(h.get("Cookie").is_none());
    }

    #[test]
    fn keycap_hash_survives_split_and_http_escaping() {
        let entries = split_playlist_entries("第1集#️⃣https://a.com/1.m3u8#第2集https://a.com/2.m3u8");
        assert_eq!(entries.len(), 2);
        assert!(entries[0].contains("#️⃣"));
        assert_eq!(
            escape_keycap_hash("https://a.com/1#️⃣.m3u8"),
            "https://a.com/1%23️⃣.m3u8"
        );
        assert_eq!(escape_keycap_hash("第1集#️⃣"), "第1集#️⃣");
    }
}
