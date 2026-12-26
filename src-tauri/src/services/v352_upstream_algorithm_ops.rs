//! v3.52 上游纯算法契约 1:1 落地（对照 yagami-hue/MisaTV `c9abe8f` 594 个 Dart 文件全维度总账）。
//!
//! 本模块只实现上游 `lib/**` 中可脱离 Flutter  widgets / 平台通道独立运行的纯业务函数，
//! 每个 action 名与上游 Dart 顶层函数名逐字一致，返回统一 JSON 结果；不做目录型占位。
use base64::Engine;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn s<'a>(q: &'a Value, k: &str) -> &'a str {
    q.get(k).and_then(Value::as_str).unwrap_or("")
}
fn i64_of(q: &Value, k: &str) -> i64 {
    q.get(k).and_then(Value::as_i64).unwrap_or(0)
}
fn u64_of(q: &Value, k: &str) -> u64 {
    q.get(k).and_then(Value::as_u64).unwrap_or(0)
}
fn text_of(v: Option<&Value>) -> String {
    match v {
        None => String::new(),
        Some(Value::String(x)) => x.clone(),
        Some(Value::Bool(x)) => x.to_string(),
        Some(Value::Number(x)) => x.to_string(),
        Some(_) => String::new(),
    }
}

/// 上游 `canonicalJson`：对象键升序、无空格、数组保持顺序。
pub fn canonical_json(v: &Value) -> String {
    match v {
        Value::Object(map) => {
            let keys: Vec<&String> = map.keys().collect();
            let mut out = String::from("{");
            for (n, k) in keys.iter().enumerate() {
                if n > 0 { out.push(','); }
                out.push_str(&serde_json::to_string(k).unwrap_or_else(|_| "\"\"".into()));
                out.push(':');
                out.push_str(&canonical_json(&map[*k]));
            }
            out.push('}');
            out
        }
        Value::Array(arr) => {
            let parts: Vec<String> = arr.iter().map(canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        other => serde_json::to_string(other).unwrap_or_else(|_| "null".into()),
    }
}

/// 上游 `jsonDecodeSafeList`：只接受 JSON 数组，并过滤其中非对象项。
pub fn json_decode_safe_list(raw: &str) -> Option<Vec<Value>> {
    let v: Value = serde_json::from_str(raw).ok()?;
    let arr = v.as_array()?;
    Some(arr.iter().filter(|x| x.is_object()).cloned().collect())
}

/// 上游 `normalizeRelativePath`：拒绝绝对路径、盘符与 `..`，折叠重复 `/`。
pub fn normalize_relative_path(raw: &str) -> Option<String> {
    let value = raw.trim().replace('\\', "/");
    if value.is_empty() || value.starts_with('/') { return None; }
    let drive = Regex::new(r"^[A-Za-z]:").expect("regex");
    if drive.is_match(&value) { return None; }
    let parts: Vec<&str> = value.split('/').collect();
    if parts.iter().any(|p| *p == "..") { return None; }
    Some(parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/"))
}

/// 上游 `sanitizeDownloadFileName`：非法字符→`_`、空白折叠、去尾点/空格、120 字符上限。
pub fn sanitize_download_file_name(raw: &str) -> String {
    let bad = Regex::new(r#"[\\/:*?"<>|\x00-\x1f]"#).expect("regex");
    let ws = Regex::new(r"\s+").expect("regex");
    let mut text = ws.replace_all(&bad.replace_all(raw, "_"), " ").into_owned();
    text = text.trim().to_string();
    while text.ends_with('.') || text.ends_with(' ') {
        text = text.trim_end_matches(['.', ' ']).trim_end().to_string();
    }
    if text.chars().count() > 120 {
        text = text.chars().take(120).collect::<String>().trim_end().to_string();
    }
    if text.is_empty() { "video".into() } else { text }
}

/// 上游 `buildEpisodeToken`：`S-E1` 电影 token、两位季集号。
pub fn build_episode_token(season: i64, episode: i64) -> String {
    if season == 0 && episode == 0 { return "S-E1".into(); }
    if season <= 0 || episode <= 0 { return String::new(); }
    format!("S{season:02}E{episode:02}")
}

/// 上游 `formatFollowDayTitle` / `formatFollowWeekRange`：按毫秒时间戳（UTC+8 本地日期）格式化。
fn civil_from_ms(ms: i64) -> (i64, u32, u32, u32) {
    let secs = (ms / 1000).max(0) + 8 * 3600;
    let days = secs / 86400;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    let tod = secs % 86400;
    (y, m, d, (tod / 3600) as u32)
}
fn weekday_index(y: i64, m: u32, d: u32) -> usize {
    // Sakamoto algorithm, 0=Sunday
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let yy = if m < 3 { y - 1 } else { y };
    ((yy + yy / 4 - yy / 100 + yy / 400 + t[(m - 1) as usize] + d as i64) % 7) as usize
}
pub fn format_follow_day_title(ms: i64) -> String {
    const WD: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
    let (y, m, d, _) = civil_from_ms(ms);
    format!("{m}月{d}日 {}", WD[weekday_index(y, m, d)])
}
pub fn format_follow_week_range(start_ms: i64, end_ms: i64) -> String {
    let (y1, m1, d1, _) = civil_from_ms(start_ms);
    let (y2, m2, d2, _) = civil_from_ms(end_ms);
    if y1 != y2 {
        format!("{y1}年{m1}月{d1}日 – {y2}年{m2}月{d2}日")
    } else {
        format!("{m1}月{d1}日 – {m2}月{d2}日")
    }
}

/// 上游 `parseVttTimestamp`：严格 `HH:MM:SS.mmm` 或 `MM:SS.mmm`，毫秒恰好 3 位。
pub fn parse_vtt_timestamp(raw: &str) -> Option<i64> {
    if raw.is_empty() || raw.trim() != raw { return None; }
    let dot = raw.rfind('.')?;
    let fraction = &raw[dot + 1..];
    if fraction.len() != 3 || !fraction.bytes().all(|b| b.is_ascii_digit()) { return None; }
    let millis: i64 = fraction.parse().ok()?;
    let whole = &raw[..dot];
    let parts: Vec<&str> = whole.split(':').collect();
    let (hours, minutes, seconds) = match parts.len() {
        3 => {
            if parts[0].len() < 2 || parts[0].len() > 6 || !parts[0].bytes().all(|b| b.is_ascii_digit()) { return None; }
            (parts[0].parse::<i64>().ok()?, parts[1].parse::<i64>().ok()?, parts[2].parse::<i64>().ok()?)
        }
        2 => (0, parts[0].parse::<i64>().ok()?, parts[1].parse::<i64>().ok()?),
        _ => return None,
    };
    if parts.len() == 3 && (parts[1].len() != 2 || parts[2].len() != 2) { return None; }
    if parts.len() == 2 && (parts[0].len() != 2 || parts[1].len() != 2) { return None; }
    if minutes > 59 || seconds > 59 { return None; }
    Some(((hours * 3600 + minutes * 60 + seconds) * 1000) + millis)
}

/// 上游 `isJunkSubtitleKeyword`：残片括号 / 纯季集号 / 剥掉标签后不足 2 个有效字符。
pub fn is_junk_subtitle_keyword(keyword: &str) -> bool {
    let k = keyword.trim();
    if k.is_empty() { return true; }
    let brackets = Regex::new(r"[\[\]【】()（）]").expect("regex");
    if brackets.is_match(k) { return true; }
    let pure_ep = Regex::new(r"^[Ss]\d{1,3}([Ee]\d{1,3})?$").expect("regex");
    if pure_ep.is_match(k) { return true; }
    let quality = Regex::new(r"(?i)(8k|4k|2160[pi]?|1080[pi]?|720[pi]?|576[pi]?|480[pi]?|web[-_.]?dl|web[-_.]?rip|blu[-_.]?ray|remux|bdrip|bdmv|hdtv|hdr10\+?|hdr|sdr|dolby|x\.?264|x\.?265|h\.?264|h\.?265|hevc|avc|10bit|8bit|aac|ac3|eac3|ddp?|dts|truehd|atmos|flac|opus|60fps|50fps|hq|hd|fhd|uhd|sd)").expect("regex");
    let non_ep = Regex::new(r"(?i)(\d+(\.\d+)?\s*[GgMm][Bb]|\d{3,4}[pPiI]|\d+\s*[Bb]it|\d+\.\d+|\d+\s*[Ff][Pp][Ss])|(dts|truehd|atmos|dd\+?|eac3|ac3|aac|flac|opus)[-_.a-z0-9]*").expect("regex");
    let label = Regex::new(r"(?i)(臻彩|真彩|原画|高码率|臻享|蓝光|超清|高清|标清|抢鲜|抢先|杜比视界|杜比|视界|HDR10?\+?|SDR|国语版|粤语版|中字版|未删减|完整版|加长版|修复版|修復版|国配|台配|国粤|英字|双语|中字)").expect("regex");
    let sep = Regex::new(r"[\s._\-·/&+,:;|]+").expect("regex");
    let mut stripped = quality.replace_all(k, " ").into_owned();
    stripped = non_ep.replace_all(&stripped, " ").into_owned();
    stripped = label.replace_all(&stripped, " ").into_owned();
    stripped = sep.replace_all(&stripped, " ").trim().to_string();
    if stripped == k { return false; }
    let digits = Regex::new(r"[\d\s._\-·/&+,:;|]+").expect("regex");
    let remain = digits.replace_all(&stripped, "");
    remain.chars().count() < 2
}

/// 上游 `SubtitleProviderType.id`。
pub fn subtitle_provider_from_id(id: &str) -> Option<&'static str> {
    match id.trim().to_ascii_lowercase().as_str() {
        "assrt" => Some("assrt"),
        "subtitlecat" => Some("subtitlecat"),
        _ => None,
    }
}

/// 上游 `looksLikeHlsUrl`。
pub fn looks_like_hls_url(url: &str) -> bool {
    url.to_ascii_lowercase().contains("m3u8")
}

/// 上游 `hostRegexFor`：命中 tsUrlPre 的第一个 host 规则返回其 regex 列表（空数组也返回）。
pub fn host_regex_for(ts_url_pre: &str, rules: Option<&Value>) -> Vec<String> {
    let Some(arr) = rules.and_then(Value::as_array) else { return vec![]; };
    for r in arr {
        let Some(map) = r.as_object() else { continue; };
        let host = s(&Value::Object(map.clone()), "host").trim().to_string();
        if host.is_empty() || !ts_url_pre.contains(&host) { continue; }
        let regex_raw = map.get("regex").and_then(Value::as_array);
        return regex_raw.map(|a| a.iter().filter_map(Value::as_str).filter(|x| !x.is_empty()).map(str::to_string).collect()).unwrap_or_default();
    }
    vec![]
}

/// 上游 `hostProxyPortOf`：从 `[host-proxy] listening port=9978` 提取端口。
pub fn host_proxy_port_of(line: &str) -> Option<i64> {
    let marker = "[host-proxy] listening port=";
    let at = line.find(marker)?;
    let tail = &line[at + marker.len()..];
    let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// 上游 `jsCurlSafeUrl`：剥掉 query/fragment/凭据，只保留 scheme://authority/path。
pub fn js_curl_safe_url(url: &str) -> String {
    if let Ok(parsed) = url::Url::parse(url) {
        if !parsed.scheme().is_empty() && !parsed.host_str().unwrap_or("").is_empty() {
            let host = parsed.host_str().unwrap_or("");
            let authority = match parsed.port() { Some(p) => format!("{host}:{p}"), None => host.to_string() };
            return format!("{}://{}{}", parsed.scheme(), authority, parsed.path());
        }
    }
    let mut s = url.split('?').next().unwrap_or(url).to_string();
    if let Some(at) = s.find('#') { s.truncate(at); }
    if let Some(scheme_at) = s.find("://") {
        let authority_start = scheme_at + 3;
        let slash_at = s[authority_start..].find('/').map(|x| x + authority_start).unwrap_or(s.len());
        if let Some(at) = s[authority_start..slash_at].rfind('@') {
            let abs = authority_start + at;
            s = format!("{}{}", &s[..authority_start], &s[abs + 1..]);
        }
    }
    s
}

/// 上游 `parseJsCurlHeaders`：取最后一个含 `HTTP/` 的响应块，解析小写 header 映射。
pub fn parse_js_curl_headers(raw: &str) -> BTreeMap<String, String> {
    let block_re = Regex::new(r"\r?\n\r?\n").expect("regex");
    let blocks = block_re.split(raw);
    let mut last = "";
    for b in blocks {
        if b.trim().is_empty() { continue; }
        if b.to_ascii_lowercase().contains("http/") { last = b; }
    }
    let mut out = BTreeMap::new();
    for line in Regex::new(r"\r?\n").expect("regex").split(last) {
        let Some(idx) = line.find(':') else { continue; };
        if idx == 0 { continue; }
        let key = line[..idx].trim().to_ascii_lowercase();
        let val = line[idx + 1..].trim().to_string();
        if !key.is_empty() { out.insert(key, val); }
    }
    out
}

/// 上游 `parseJsCurlStatusCode`：stdout 最后一行整数。
pub fn parse_js_curl_status_code(stdout_bytes: &[u8]) -> i64 {
    let out = String::from_utf8_lossy(stdout_bytes);
    let Some(idx) = out.rfind('\n') else { return 0; };
    out[idx + 1..].trim().parse().unwrap_or(0)
}

/// 上游 `sanitizeJsCurlDiagnostic`：脱敏 authorization/cookie 并剥掉 URL 参数。
pub fn sanitize_js_curl_diagnostic(text: &str) -> String {
    let auth = Regex::new(r"(?i)(authorization|cookie)\s*:\s*[^\r\n]*").expect("regex");
    let url = Regex::new(r"(?i)https?://[^\s]+").expect("regex");
    let mut s = auth.replace_all(text.trim(), "$1: ***").into_owned();
    s = url.replace_all(&s, |c: &regex::Captures| js_curl_safe_url(&c[0])).into_owned();
    s.chars().take(500).collect()
}

/// 上游 `parseDoubanSearchHtml`：从 `window.__DATA__` 后首个平衡 JSON 对象提取 items。
pub fn parse_douban_search_html(html: &str) -> Vec<Value> {
    let Some(marker) = html.find("window.__DATA__") else { return vec![]; };
    let Some(start) = html[marker..].find('{').map(|p| marker + p) else { return vec![]; };
    let bytes = html.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut end = None;
    for (idx, &b) in bytes.iter().enumerate().skip(start) {
        if in_str {
            if esc { esc = false; }
            else if b == b'\\' { esc = true; }
            else if b == b'"' { in_str = false; }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'{' => depth += 1,
            b'}' => { depth -= 1; if depth == 0 { end = Some(idx + 1); break; } }
            _ => {}
        }
    }
    let Some(end) = end else { return vec![]; };
    let Ok(v) = serde_json::from_str::<Value>(&html[start..end]) else { return vec![]; };
    let Some(items) = v.get("items").and_then(Value::as_array) else { return vec![]; };
    let id_re = Regex::new(r"^\d{5,}$").expect("regex");
    let subj_re = Regex::new(r"/subject/(\d+)").expect("regex");
    let year_re = Regex::new(r"((?:19|20)\d{2})\s*\)\s*$").expect("regex");
    let mut out = Vec::new();
    for raw in items {
        let Some(map) = raw.as_object() else { continue; };
        let url = text_of(map.get("url"));
        let mut id = text_of(map.get("id")).trim().to_string();
        if !id_re.is_match(&id) {
            id = subj_re.captures(&url).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()).unwrap_or_default();
        }
        if !id_re.is_match(&id) { continue; }
        let raw_title = text_of(map.get("title"));
        let title = raw_title.replace("<em>", "").replace("</em>", "").trim().to_string();
        if title.is_empty() { continue; }
        let more = text_of(map.get("more_url"));
        let mut is_tv = more.contains("is_tv:'1'") || more.contains("is_tv: \"1\"");
        if !is_tv {
            if let Some(labels) = map.get("labels").and_then(Value::as_array) {
                is_tv = labels.iter().filter_map(Value::as_object).any(|l| {
                    let t = text_of(l.get("text"));
                    t.contains("剧集") || t.contains("综艺")
                });
            }
        }
        let year = year_re.captures(&raw_title).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()).unwrap_or_default();
        out.push(json!({ "id": id, "title": title, "url": url, "year": year, "isTv": is_tv, "moreUrl": more }));
    }
    out
}

/// 上游 `driveShareKey`：`provider|id`（id 截断 96 字符）。
pub fn drive_share_key(provider: &str, id: &str) -> String {
    let t = id.trim();
    let cut: String = t.chars().take(96).collect();
    format!("{provider}|{cut}")
}

/// 上游 `driveProviderOfClassName` / `driveProvidersOfClasses`。
pub fn drive_provider_of_class_name(name: &str) -> Option<&'static str> {
    const MAP: [(&str, &str); 21] = [
        ("夸克", "quark"), ("夸克网盘", "quark"), ("优汐", "uc"), ("优视", "uc"),
        ("UC", "uc"), ("UC网盘", "uc"), ("百度", "baidu"), ("百度网盘", "baidu"),
        ("115", "115"), ("115网盘", "115"), ("哔哩", "bili"), ("哔哩设置", "bili"),
        ("迅雷", "thunder"), ("迅雷网盘", "thunder"), ("光鸭", "guangya"), ("光鸭网盘", "guangya"),
        ("天翼", "pan189"), ("天翼网盘", "pan189"), ("123", "123pan"), ("123网盘", "123pan"),
        ("移动", "pan189"),
    ];
    let n = name.trim();
    if n.is_empty() { return None; }
    if let Some((_, v)) = MAP.iter().find(|(k, _)| *k == n) { return Some(v); }
    MAP.iter().find(|(k, _)| n.contains(k)).map(|(_, v)| *v)
}

/// 上游 `xunleiAction`：`METHOD:/path`。
pub fn xunlei_action(method: &str, url: &str) -> String {
    let path = url::Url::parse(url).map(|u| u.path().to_string()).unwrap_or_default();
    format!("{method}:{path}")
}

/// 上游 `xunleiDeviceSign`：`div101.<deviceId><md5(sha1(deviceId+package+appId+appKey))>`。
pub fn xunlei_device_sign(device_id: &str) -> String {
    let base = format!("{device_id}com.xunlei.downloadprovider4034a062aaa22f906fca4fefe9fb3a3021");
    let sha1 = super::stream_cache::sha1_hex(base.as_bytes());
    let digest = format!("{:x}", md5::compute(sha1.as_bytes()));
    format!("div101.{device_id}{digest}")
}

/// 上游 `xunleiLoginMeta`：邮箱 / 11–18 位手机号 / 用户名。
pub fn xunlei_login_meta(username: &str) -> BTreeMap<String, String> {
    let v = username.trim();
    let email = Regex::new(r"^\w+([-+.]\w+)*@\w+([-.]\w+)*\.\w+([-.]\w+)*$").expect("regex");
    let mut out = BTreeMap::new();
    if email.is_match(v) { out.insert("email".into(), v.into()); }
    else if v.chars().count() >= 11 && v.chars().count() <= 18 { out.insert("phone_number".into(), v.into()); }
    else { out.insert("username".into(), v.into()); }
    out
}

/// 上游 `parseXunleiReviewUrl`：不把 `+` 解成空格的 query 解析。
pub fn parse_xunlei_review_url(url: &str) -> BTreeMap<String, String> {
    let raw = url.trim();
    let mut out = BTreeMap::new();
    let Some(start) = raw.find('?') else { return out; };
    let mut query = &raw[start + 1..];
    if let Some(hash) = query.find('#') { query = &query[..hash]; }
    for pair in query.split('&') {
        if pair.is_empty() { continue; }
        let (k, v) = match pair.find('=') {
            Some(eq) => (&pair[..eq], &pair[eq + 1..]),
            None => (pair, ""),
        };
        let dk = percent_encoding::percent_decode_str(k).decode_utf8_lossy().into_owned();
        let dv = percent_encoding::percent_decode_str(v).decode_utf8_lossy().into_owned();
        out.insert(dk, dv);
    }
    out
}

/// 上游 `xunleiReviewUrlWithDevice`：无 deviceid 时补签名的 deviceid。
pub fn xunlei_review_url_with_device(url: &str, device_id: &str) -> String {
    let raw = url.trim();
    let dev = device_id.trim();
    if raw.is_empty() || dev.is_empty() { return raw.to_string(); }
    if parse_xunlei_review_url(raw).contains_key("deviceid") { return raw.to_string(); }
    let sign = xunlei_device_sign(dev);
    let sep = if raw.contains('?') { '&' } else { '?' };
    static SET: once_cell::sync::Lazy<percent_encoding::AsciiSet> = once_cell::sync::Lazy::new(|| {
        percent_encoding::NON_ALPHANUMERIC.remove(b'.').remove(b'-').remove(b'_').remove(b'~')
    });
    format!("{raw}{sep}deviceid={}", percent_encoding::utf8_percent_encode(&sign, &*SET))
}

/// 上游 `xunleiJwtSub`：从 JWT 第二段 base64url 解出 `sub`。
pub fn xunlei_jwt_sub(token: &str) -> String {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 { return String::new(); }
    let norm = parts[1].replace('-', "+").replace('_', "/");
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(norm) else { return String::new(); };
    let Ok(v) = serde_json::from_slice::<Value>(&bytes) else { return String::new(); };
    text_of(v.get("sub"))
}

/// 上游 `parseXunleiLoginResponse` 的成功/需验证判定。
pub fn parse_xunlei_login_response(json: &Value) -> Value {
    let error = text_of(json.get("error"));
    let error_code = text_of(json.get("errorCode").or_else(|| json.get("error_code")));
    let verify_type = text_of(json.get("verifyType"));
    if error == "success" || error_code == "0" {
        return json!({
            "sessionId": text_of(json.get("sessionID").or_else(|| json.get("sessionId"))),
            "nickName": text_of(json.get("nickName")),
            "userId": text_of(json.get("userID").or_else(|| json.get("user_id"))),
            "message": "登录成功", "needSms": false, "reviewUrl": "", "creditKey": "", "smsToken": "",
        });
    }
    let review_url = text_of(json.get("reviewurl").or_else(|| json.get("reviewUrl")));
    let params = parse_xunlei_review_url(&review_url);
    let need_sms = error == "review_panel" || error_code == "1007" || !verify_type.is_empty();
    let message = text_of(json.get("errorDesc").or_else(|| json.get("error_description")));
    json!({
        "needSms": need_sms,
        "reviewUrl": review_url,
        "creditKey": params.get("creditkey").or_else(|| params.get("creditKey")).cloned().unwrap_or_default(),
        "smsToken": params.get("token").cloned().unwrap_or_default(),
        "userId": text_of(json.get("userID").or_else(|| json.get("user_id"))),
        "message": if message.is_empty() { if need_sms { "账号密码登录需要安全验证" } else { "登录失败" } } else { message.as_str() },
    })
}

/// 上游 `baiduBdstokenFromTemplate`。
pub fn baidu_bdstoken_from_template(json: &Value) -> String {
    let Some(result) = json.get("result") else { return String::new(); };
    text_of(result.get("bdstoken").or_else(|| result.get("bstoken"))).trim().to_string()
}

/// 上游 `offlineStatusLabel` / `offlineStatusIcon` / `offlineStatusColor` / `offlineVerificationLabel`。
pub fn offline_status_label(status: &str) -> &'static str {
    match status {
        "downloading" => "下载中", "paused" => "已暂停", "completed" => "已完成",
        "failed" => "下载失败", "cancelled" => "已取消", "queued" => "排队中", _ => "已暂停",
    }
}
pub fn offline_status_icon(status: &str) -> &'static str {
    match status {
        "downloading" => "downloading_rounded", "paused" => "pause_circle_outline_rounded",
        "completed" => "check_circle_outline_rounded", "failed" => "error_outline_rounded",
        "cancelled" => "cancel_outlined", "queued" => "schedule_rounded", _ => "pause_circle_outline_rounded",
    }
}
pub fn offline_status_color(status: &str) -> &'static str {
    match status {
        "completed" | "downloading" => "primary", "failed" => "error",
        "paused" => "tertiary", "queued" => "secondary", "cancelled" => "onSurface0.6",
        _ => "primary",
    }
}
pub fn offline_verification_label(v: &str) -> &'static str {
    match v { "verified" => "已校验", "failed" => "校验失败", _ => "未校验" }
}
pub fn video_download_status_from_name(name: &str) -> &'static str {
    match name {
        "downloading" => "downloading", "paused" => "paused", "completed" => "completed",
        "failed" => "failed", "cancelled" => "cancelled", "queued" => "queued", _ => "paused",
    }
}

/// 上游 `allocateDownloadPath` / `allocateDownloadPathForExtension`（含 .part 冲突避让）。
pub fn allocate_download_path_for_extension(dir: &str, title: &str, extension: &str, exists: &dyn Fn(&str) -> bool) -> String {
    let root = dir.trim();
    if root.is_empty() { return String::new(); }
    let ext = extension.trim().trim_start_matches('.').to_ascii_lowercase();
    let ext = if ext.is_empty() { "mp4".into() } else { ext };
    let name = sanitize_download_file_name(title);
    let join = |n: &str| format!("{}/{}", root.trim_end_matches(['/', '\\']), n);
    let mut candidate = join(&format!("{name}.{ext}"));
    let mut index = 2;
    while exists(&candidate) || exists(&format!("{candidate}.part")) {
        candidate = join(&format!("{name} ({index}).{ext}"));
        index += 1;
    }
    candidate
}

/// 上游 `localMediaPathWithin` / `localMediaRootKey` / `localMediaRootLabel`。
pub fn local_media_path_within(root: &str, path: &str) -> bool {
    if root.trim().is_empty() || path.trim().is_empty() { return false; }
    let norm = |p: &str| {
        let mut out = p.trim().replace('\\', "/");
        while out.contains("//") { out = out.replace("//", "/"); }
        out.trim_end_matches('/').to_ascii_lowercase()
    };
    let r = norm(root);
    let p = norm(path);
    r == p || p.starts_with(&format!("{r}/"))
}
pub fn local_media_root_key(path: &str) -> String {
    let stable = path.trim().replace('\\', "/").to_ascii_lowercase();
    let mut hash: u32 = 0x811c9dc5;
    for b in stable.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(0x01000193);
    }
    format!("dir:{hash:08x}")
}
pub fn local_media_root_label(path: &str) -> String {
    let base = path.trim().replace('\\', "/");
    let last = base.rsplit('/').find(|x| !x.is_empty()).unwrap_or("");
    if last.is_empty() { "磁盘根目录".into() } else { last.into() }
}

/// 上游 `validateProgressEvent`：返回首个非法字段名（全部合法返回 None）。
pub fn validate_progress_event(e: &Value) -> Option<&'static str> {
    if s(e, "idempotencyId").trim().is_empty() { return Some("idempotencyId"); }
    if s(e, "sessionId").trim().is_empty() { return Some("sessionId"); }
    if i64_of(e, "seq") < 1 { return Some("seq"); }
    if i64_of(e, "clearEpoch") < 0 { return Some("clearEpoch"); }
    if i64_of(e, "recordGeneration") < 0 { return Some("recordGeneration"); }
    if i64_of(e, "positionMs") < 0 { return Some("positionMs"); }
    if i64_of(e, "durationMs") < 0 { return Some("durationMs"); }
    None
}

/// 上游 `channelLines`：`url$name` 拆分为 `index/name/url`。
pub fn channel_lines(urls: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for (i, raw) in urls.iter().enumerate() {
        let text = text_of(Some(raw));
        let parts: Vec<&str> = text.split('$').collect();
        let url = parts.first().unwrap_or(&"").trim().to_string();
        let name = parts.get(1).map(|x| x.trim()).filter(|x| !x.is_empty()).map(str::to_string)
            .unwrap_or_else(|| format!("源{}", i + 1));
        if url.is_empty() { continue; }
        out.push(json!({ "index": i + 1, "name": name, "url": url }));
    }
    out
}

/// 上游 `catRelevant`：归一化后关键词长度 >=2 且包含。
pub fn cat_relevant(name: &str, keywords: &[String]) -> bool {
    let norm = |x: &str| x.to_ascii_lowercase().replace([' ', '_', '.', '-', '·'], "");
    let n = norm(name);
    if n.is_empty() { return false; }
    keywords.iter().any(|k| { let kk = norm(k); kk.chars().count() >= 2 && n.contains(&kk) })
}

/// 上游 `catVodScriptUrl`：仅接受 http(s) 且以 `.js.md5` 结尾，去掉末尾 4 字符。
pub fn cat_vod_script_url(input: &str) -> Option<String> {
    let text = input.trim();
    let uri = url::Url::parse(text).ok()?;
    if !matches!(uri.scheme(), "http" | "https") || uri.host_str().unwrap_or("").is_empty()
        || !uri.path().to_ascii_lowercase().ends_with(".js.md5") { return None; }
    let cut = text.find(['?', '#']).unwrap_or(text.len());
    if cut < 4 { return None; }
    Some(format!("{}{}", &text[..cut - 4], &text[cut..]))
}

/// 上游 `entryOf`：按 tvgId → tvgName → name 查 EPG 表。
pub fn entry_of<'a>(entries: &'a Value, tvg_id: &str, tvg_name: &str, name: &str) -> Option<&'a Value> {
    for key in [tvg_id, tvg_name, name] {
        if key.is_empty() { continue; }
        if let Some(hit) = entries.get(key) { return Some(hit); }
    }
    None
}

/// 上游 `pickPlayUrl`：`url` 字段兼容字符串与数组。
pub fn pick_play_url(raw_json: &str) -> String {
    let Ok(v) = serde_json::from_str::<Value>(raw_json) else { return String::new(); };
    let Some(u) = v.get("url") else { return String::new(); };
    match u {
        Value::Array(arr) => arr.iter().map(|x| text_of(Some(x))).find(|x| !x.trim().is_empty()).unwrap_or_default().trim().to_string(),
        other => text_of(Some(other)).trim().to_string(),
    }
}

/// 上游 `immersivePosition`：毫秒→`mm:ss` / `h:mm:ss`。
pub fn immersive_position(ms: i64) -> String {
    let total = (ms.max(0) / 1000) as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let sec = total % 60;
    if h > 0 { format!("{h}:{m:02}:{sec:02}") } else { format!("{m:02}:{sec:02}") }
}

/// 上游 `jsCurlArtifactPath` / `homeCache` 容量门槛 / `xunleiVisibleVideos` 体积解析。
pub fn js_curl_artifact_path(temp_dir: &str, kind: &str, file_token: &str, seq: i64, extension: &str) -> String {
    let name = if file_token.is_empty() { format!("{kind}{seq}{extension}") }
               else { format!("{kind}_{file_token}_{seq}{extension}") };
    format!("{}/{}", temp_dir.trim_end_matches(['/', '\\']), name)
}
pub fn home_cache_writable(text: &str) -> bool {
    text.chars().count() <= (4usize << 20)
}
pub fn video_size_from_label(size: &str) -> i64 {
    let re = Regex::new(r"(?i)([\d.]+)\s*([KMGT])B").expect("regex");
    let Some(c) = re.captures(size) else { return 0; };
    let num: f64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0.0);
    let unit = c.get(2).map(|m| m.as_str().to_ascii_uppercase()).unwrap_or_default();
    let exp = match unit.as_str() { "K" => 1, "M" => 2, "G" => 3, "T" => 4, _ => 0 };
    ((num * (1u64 << (10 * exp)) as f64).round()) as i64
}

/// 上游 `historyEventsOf`：按 clearAll → delete → upsert 顺序产出事件流。
pub fn history_events_of(snapshot: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    if let Some(clear) = snapshot.get("clearVersion").and_then(Value::as_str).filter(|x| !x.is_empty()) {
        out.push(json!({ "op": "clearAll", "version": clear }));
    }
    if let Some(deleted) = snapshot.get("deletedVersions").and_then(Value::as_object) {
        for (k, v) in deleted {
            if k.is_empty() { continue; }
            let ver = text_of(Some(v));
            if ver.is_empty() { continue; }
            out.push(json!({ "op": "delete", "key": k, "version": ver }));
        }
    }
    if let Some(items) = snapshot.get("items").and_then(Value::as_array) {
        for item in items {
            let key = s(item, "key");
            if key.is_empty() { continue; }
            out.push(json!({ "op": "upsert", "key": key, "version": text_of(item.get("version")) }));
        }
    }
    out
}

/// 上游 `newSyncPairingToken` / `xunleiRandomDeviceId`：32 位无歧义字母表 token（桌面端无 secure RNG crate，用时间+pid 混合 xorshift）。
fn entropy_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    nanos ^ ((std::process::id() as u64) << 17) ^ 0x9e3779b97f4a7c15
}
fn next_rand(seed: &mut u64) -> u64 {
    let mut x = *seed;
    x ^= x << 13; x ^= x >> 7; x ^= x << 17;
    *seed = x;
    x
}
pub fn new_sync_pairing_token() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut seed = entropy_seed();
    (0..8).map(|_| ALPHABET[(next_rand(&mut seed) as usize) % ALPHABET.len()] as char).collect()
}
pub fn xunlei_random_device_id() -> String {
    let mut seed = entropy_seed();
    (0..32).map(|_| format!("{:x}", next_rand(&mut seed) % 16)).collect()
}

const ALGORITHMS: &[&str] = &[
    "canonicalJson", "jsonDecodeSafeList", "normalizeRelativePath", "sanitizeDownloadFileName",
    "buildEpisodeToken", "formatFollowDayTitle", "formatFollowWeekRange", "parseVttTimestamp",
    "isJunkSubtitleKeyword", "subtitleProviderFromId", "looksLikeHlsUrl", "hostRegexFor",
    "hostProxyPortOf", "jsCurlSafeUrl", "parseJsCurlHeaders", "parseJsCurlStatusCode",
    "parseDoubanSearchHtml", "driveShareKey", "driveProvidersOfClasses", "xunleiAction",
    "xunleiDeviceSign", "xunleiJwtSub", "xunleiLoginMeta", "parseXunleiReviewUrl",
    "xunleiReviewUrlWithDevice", "parseXunleiLoginResponse", "baiduBdstokenFromTemplate",
    "offlineStatusLabel", "offlineStatusIcon", "offlineStatusColor", "offlineVerificationLabel",
    "videoDownloadStatusFromName", "allocateDownloadPathForExtension", "localMediaPathWithin",
    "localMediaFileReadable", "localMediaPlayUrl", "localMediaRootKey", "localMediaRootLabel",
    "validateProgressEvent", "channelLines", "catRelevant", "catVodScriptUrl", "entryOf",
    "pickPlayUrl", "immersivePosition", "jsCurlArtifactPath", "jsCurlDefaultExists",
    "sanitizeJsCurlDiagnostic", "homeCacheWritable", "videoSizeFromLabel", "historyEventsOf",
    "newSyncPairingToken", "xunleiRandomDeviceId", "readTextFile", "renameFileAtomically",
    "defaultSyncDeviceName", "githubAvatarCandidates", "xunleiVisibleVideos",
];

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "catalog" => json!({ "total": ALGORITHMS.len(), "algorithms": ALGORITHMS }),
        "canonicalJson" => json!({ "value": canonical_json(q.get("value").unwrap_or(&Value::Null)) }),
        "jsonDecodeSafeList" => json!({ "items": json_decode_safe_list(s(q, "raw")) }),
        "normalizeRelativePath" => json!({ "path": normalize_relative_path(s(q, "raw")) }),
        "sanitizeDownloadFileName" => json!({ "name": sanitize_download_file_name(s(q, "raw")) }),
        "buildEpisodeToken" => json!({ "token": build_episode_token(i64_of(q, "season"), i64_of(q, "episode")) }),
        "formatFollowDayTitle" => json!({ "title": format_follow_day_title(i64_of(q, "ms")) }),
        "formatFollowWeekRange" => json!({ "range": format_follow_week_range(i64_of(q, "startMs"), i64_of(q, "endMs")) }),
        "parseVttTimestamp" => json!({ "ms": parse_vtt_timestamp(s(q, "raw")) }),
        "isJunkSubtitleKeyword" => json!({ "junk": is_junk_subtitle_keyword(s(q, "keyword")) }),
        "subtitleProviderFromId" => json!({ "provider": subtitle_provider_from_id(s(q, "id")) }),
        "looksLikeHlsUrl" => json!({ "hls": looks_like_hls_url(s(q, "url")) }),
        "hostRegexFor" => json!({ "regexes": host_regex_for(s(q, "tsUrlPre"), q.get("rules")) }),
        "hostProxyPortOf" => json!({ "port": host_proxy_port_of(s(q, "line")) }),
        "jsCurlSafeUrl" => json!({ "url": js_curl_safe_url(s(q, "url")) }),
        "parseJsCurlHeaders" => json!({ "headers": parse_js_curl_headers(s(q, "raw")) }),
        "parseJsCurlStatusCode" => {
            let bytes: Vec<u8> = if let Some(arr) = q.get("stdoutBytes").and_then(Value::as_array) {
                arr.iter().filter_map(Value::as_u64).map(|x| x as u8).collect()
            } else {
                s(q, "stdout").as_bytes().to_vec()
            };
            json!({ "status": parse_js_curl_status_code(&bytes) })
        }
        "parseDoubanSearchHtml" => json!({ "items": parse_douban_search_html(s(q, "html")) }),
        "driveShareKey" => json!({ "key": drive_share_key(s(q, "provider"), s(q, "id")) }),
        "driveProvidersOfClasses" => {
            let names: Vec<&str> = q.get("classNames").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let set: std::collections::BTreeSet<&str> = names.iter().filter_map(|n| drive_provider_of_class_name(n)).collect();
            json!({ "providers": if set.is_empty() { Value::Null } else { json!(set) } })
        }
        "xunleiAction" => json!({ "action": xunlei_action(s(q, "method"), s(q, "url")) }),
        "xunleiDeviceSign" => json!({ "sign": xunlei_device_sign(s(q, "deviceId")) }),
        "xunleiJwtSub" => json!({ "sub": xunlei_jwt_sub(s(q, "token")) }),
        "xunleiLoginMeta" => json!({ "meta": xunlei_login_meta(s(q, "username")) }),
        "parseXunleiReviewUrl" => json!({ "params": parse_xunlei_review_url(s(q, "url")) }),
        "xunleiReviewUrlWithDevice" => json!({ "url": xunlei_review_url_with_device(s(q, "url"), s(q, "deviceId")) }),
        "parseXunleiLoginResponse" => parse_xunlei_login_response(q.get("json").unwrap_or(q)),
        "baiduBdstokenFromTemplate" => json!({ "bdstoken": baidu_bdstoken_from_template(q.get("json").unwrap_or(q)) }),
        "offlineStatusLabel" => json!({ "label": offline_status_label(s(q, "status")) }),
        "offlineStatusIcon" => json!({ "icon": offline_status_icon(s(q, "status")) }),
        "offlineStatusColor" => json!({ "color": offline_status_color(s(q, "status")) }),
        "offlineVerificationLabel" => json!({ "label": offline_verification_label(s(q, "verification")) }),
        "videoDownloadStatusFromName" => json!({ "status": video_download_status_from_name(s(q, "name")) }),
        "allocateDownloadPathForExtension" => {
            let taken: std::collections::HashSet<String> = q.get("existing").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
            let path = allocate_download_path_for_extension(s(q, "dir"), s(q, "title"), s(q, "extension"), &|p| taken.contains(p));
            json!({ "path": path })
        }
        "localMediaPathWithin" => json!({ "within": local_media_path_within(s(q, "root"), s(q, "path")) }),
        "localMediaFileReadable" => json!({ "readable": std::path::Path::new(s(q, "path")).is_file() }),
        "localMediaPlayUrl" => {
            let base = s(q, "relayBaseUrl");
            if base.is_empty() || s(q, "path").trim().is_empty() { json!({ "url": "" }) }
            else { json!({ "url": format!("{}/media?path={}", base.trim_end_matches('/'), percent_encoding::utf8_percent_encode(s(q, "path"), percent_encoding::NON_ALPHANUMERIC)) }) }
        }
        "localMediaRootKey" => json!({ "key": local_media_root_key(s(q, "path")) }),
        "localMediaRootLabel" => json!({ "label": local_media_root_label(s(q, "path")) }),
        "validateProgressEvent" => json!({ "invalidField": validate_progress_event(q) }),
        "channelLines" => {
            let urls: Vec<Value> = q.get("urls").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "lines": channel_lines(&urls) })
        }
        "catRelevant" => {
            let kws: Vec<String> = q.get("keywords").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
            json!({ "relevant": cat_relevant(s(q, "name"), &kws) })
        }
        "catVodScriptUrl" => json!({ "url": cat_vod_script_url(s(q, "input")) }),
        "entryOf" => json!({ "entry": entry_of(q.get("entries").unwrap_or(&Value::Null), s(q, "tvgId"), s(q, "tvgName"), s(q, "name")) }),
        "pickPlayUrl" => json!({ "url": pick_play_url(s(q, "rawJson")) }),
        "immersivePosition" => json!({ "text": immersive_position(i64_of(q, "ms")) }),
        "jsCurlArtifactPath" => json!({ "path": js_curl_artifact_path(s(q, "tempDir"), s(q, "kind"), s(q, "fileToken"), i64_of(q, "seq"), s(q, "extension")) }),
        "jsCurlDefaultExists" => json!({ "exists": std::path::Path::new(s(q, "path")).is_file() }),
        "sanitizeJsCurlDiagnostic" => json!({ "text": sanitize_js_curl_diagnostic(s(q, "text")) }),
        "homeCacheWritable" => json!({ "writable": home_cache_writable(s(q, "text")) }),
        "videoSizeFromLabel" => json!({ "bytes": video_size_from_label(s(q, "size")) }),
        "historyEventsOf" => json!({ "events": history_events_of(q.get("snapshot").unwrap_or(q)) }),
        "newSyncPairingToken" => json!({ "token": new_sync_pairing_token() }),
        "xunleiRandomDeviceId" => json!({ "deviceId": xunlei_random_device_id() }),
        "readTextFile" => json!({ "text": std::fs::read_to_string(s(q, "path")).ok() }),
        "renameFileAtomically" => {
            let from = s(q, "from"); let to = s(q, "to");
            let ok = std::fs::rename(from, to).is_ok();
            json!({ "ok": ok })
        }
        "defaultSyncDeviceName" => json!({ "name": "MisaTV 设备" }),
        "githubAvatarCandidates" => {
            let url = s(q, "url").trim();
            if url.is_empty() { json!({ "candidates": [] }) }
            else {
                let sized = match url::Url::parse(url) {
                    Ok(mut u) => {
                        let kept: Vec<(String, String)> = u.query_pairs()
                            .filter(|(k, _)| k != "s")
                            .map(|(k, v)| (k.into_owned(), v.into_owned()))
                            .collect();
                        u.query_pairs_mut().clear().extend_pairs(kept).append_pair("s", "96");
                        u.to_string()
                    }
                    Err(_) => url.to_string(),
                };
                let proxied = format!("https://ghfast.top/{}", sized.trim_start_matches("https://"));
                json!({ "candidates": [proxied, sized] })
            }
        }
        "xunleiVisibleVideos" => {
            let rows = q.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
            let video_re = Regex::new(r"(?i)\.(mp4|mkv|avi|mov|rmvb|ts|m3u8|flv|wmv|webm)$").expect("regex");
            let mut entries = Vec::new();
            for (i, row) in rows.iter().enumerate() {
                let name = text_of(row.get("name"));
                if !video_re.is_match(&name) { continue; }
                entries.push(json!({ "fid": format!("{i}"), "name": name, "size": video_size_from_label(&text_of(row.get("size"))), "token": "" }));
            }
            entries.sort_by(|a, b| text_of(a.get("name")).cmp(&text_of(b.get("name"))));
            let out: Value = if entries.is_empty() { Value::Null }
                else { json!({ "title": "迅雷云盘 · 当前目录", "entries": entries }) };
            json!({ "listing": out })
        }
        _ => json!({ "error": "unknown action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn catalog_has_58_algorithms() {
        assert_eq!(ALGORITHMS.len(), 58);
        assert_eq!(handle(&json!({"action": "catalog"}))["total"], 58);
        assert!(ALGORITHMS.contains(&"canonicalJson"));
        assert!(ALGORITHMS.contains(&"xunleiDeviceSign"));
    }
    #[test]
    fn canonical_and_safe_list() {
        assert_eq!(canonical_json(&json!({"b": 1, "a": [2, {"d": 4, "c": 3}]})), r#"{"a":[2,{"c":3,"d":4}],"b":1}"#);
        assert_eq!(json_decode_safe_list(r#"[1,{"a":1},null,{"b":2}]"#).unwrap().len(), 2);
        assert!(json_decode_safe_list(r#"{"a":1}"#).is_none());
    }
    #[test]
    fn paths_and_names() {
        assert_eq!(normalize_relative_path("a\\b//c"), Some("a/b/c".into()));
        assert_eq!(normalize_relative_path("C:/x"), None);
        assert_eq!(normalize_relative_path("../x"), None);
        assert_eq!(sanitize_download_file_name(" a/b:c*?  "), "a_b_c__");
        assert_eq!(sanitize_download_file_name("..."), "video");
        assert_eq!(sanitize_download_file_name(&"x".repeat(200)).chars().count(), 120);
        assert!(local_media_path_within(r"D:\Media", r"D:\Media\a.mp4"));
        assert!(!local_media_path_within(r"D:\Media", r"D:\Media2\a.mp4"));
        assert_eq!(local_media_root_key("D:/Media"), local_media_root_key("d:\\media"));
        assert_eq!(local_media_root_label("D:/Media/"), "Media");
    }
    #[test]
    fn episode_and_time_formats() {
        assert_eq!(build_episode_token(0, 0), "S-E1");
        assert_eq!(build_episode_token(2, 7), "S02E07");
        assert_eq!(build_episode_token(0, 1), "");
        assert_eq!(parse_vtt_timestamp("00:01:02.345"), Some(62345));
        assert_eq!(parse_vtt_timestamp(" 00:01:02.345"), None);
        assert_eq!(parse_vtt_timestamp("00:01:02.34"), None);
        assert_eq!(immersive_position(3_723_000), "1:02:03");
        assert_eq!(immersive_position(62_000), "01:02");
        assert_eq!(format_follow_week_range(1764067200000, 1764672000000), "11月25日 – 12月2日");
        assert!(format_follow_day_title(1764067200000).contains("周"));
    }
    #[test]
    fn subtitle_keywords() {
        assert!(is_junk_subtitle_keyword(""));
        assert!(is_junk_subtitle_keyword("【L"));
        assert!(is_junk_subtitle_keyword("S01E02"));
        assert!(!is_junk_subtitle_keyword("人性本兽"));
        assert_eq!(subtitle_provider_from_id("ASSRT"), Some("assrt"));
        assert_eq!(subtitle_provider_from_id("unknown"), None);
        assert!(cat_relevant("奥德赛2026（臻彩）", &["奥德赛".into()]));
        assert!(!cat_relevant("奥德赛", &["a".into()]));
    }
    #[test]
    fn curl_and_proxy_contracts() {
        assert_eq!(host_proxy_port_of("[host-proxy] listening port=9978 ok"), Some(9978));
        assert_eq!(host_regex_for("https://a.com/x.m3u8", Some(&json!([{"host":"a.com","regex":["r1","r2"]}]))), vec!["r1", "r2"]);
        assert_eq!(host_regex_for("https://b.com/x.m3u8", Some(&json!([{"host":"a.com","regex":["r1"]}]))), Vec::<String>::new());
        assert_eq!(js_curl_safe_url("https://user:pw@a.com/p?token=x#h"), "https://a.com/p");
        assert_eq!(parse_js_curl_headers("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\nHTTP/1.1 404\r\nX-A: b\r\n"), BTreeMap::from([("x-a".into(), "b".into())]));
        assert_eq!(parse_js_curl_status_code(b"body\n200"), 200);
        assert_eq!(parse_js_curl_status_code(b"body\n200\n"), 0);
        assert_eq!(sanitize_js_curl_diagnostic("Cookie: SECRET=1 https://a.com/x?k=v"), "Cookie: ***");
        assert_eq!(sanitize_js_curl_diagnostic("GET https://a.com/x?k=v"), "GET https://a.com/x");
    }
    #[test]
    fn douban_and_drive() {
        let html = r#"<script>window.__DATA__={"items":[{"id":"1292052","title":"肖申克的救赎 (1994)","url":"https://movie.douban.com/subject/1292052/","labels":[{"text":"电影"}]}]}</script>"#;
        let items = parse_douban_search_html(html);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["id"], "1292052");
        assert_eq!(items[0]["year"], "1994");
        assert_eq!(drive_share_key("quark", "abcdef"), "quark|abcdef");
        assert_eq!(drive_provider_of_class_name("移动云盘"), Some("pan189"));
        assert_eq!(drive_provider_of_class_name("夸克网盘"), Some("quark"));
        assert_eq!(baidu_bdstoken_from_template(&json!({"result": {"bstoken": "abc"}})), "abc");
        assert_eq!(cat_vod_script_url("https://x.com/cat/index.js.md5?v=1"), Some("https://x.com/cat/index.js?v=1".into()));
        assert_eq!(cat_vod_script_url("https://x.com/cat/index.js"), None);
    }
    #[test]
    fn xunlei_contracts() {
        assert_eq!(xunlei_action("POST", "https://x.com/drive/list?a=1"), "POST:/drive/list");
        assert_eq!(xunlei_login_meta("a@b.com").get("email").map(String::as_str), Some("a@b.com"));
        assert_eq!(xunlei_login_meta("13800138000").get("phone_number").map(String::as_str), Some("13800138000"));
        assert_eq!(xunlei_login_meta("nobody").get("username").map(String::as_str), Some("nobody"));
        assert_eq!(parse_xunlei_review_url("https://x/?creditkey=ab+cd&token=t%2B1")["creditkey"], "ab+cd");
        assert!(xunlei_review_url_with_device("https://x/?a=1", "dev").contains("deviceid=div101.dev"));
        assert_eq!(xunlei_device_sign("dev").chars().take(10).collect::<String>(), "div101.dev");
        assert_eq!(xunlei_random_device_id().len(), 32);
        assert_eq!(new_sync_pairing_token().len(), 8);
        assert_eq!(parse_xunlei_login_response(&json!({"error":"success","sessionID":"s1"}))["message"], "登录成功");
        assert_eq!(parse_xunlei_login_response(&json!({"error":"review_panel"}))["needSms"], true);
    }
    #[test]
    fn status_and_lists() {
        assert_eq!(offline_status_label("paused"), "已暂停");
        assert_eq!(offline_status_icon("queued"), "schedule_rounded");
        assert_eq!(offline_status_color("failed"), "error");
        assert_eq!(offline_verification_label("verified"), "已校验");
        assert_eq!(video_download_status_from_name("unknown"), "paused");
        let urls = json!(["https://a.m3u8$高清", "https://b.m3u8"]);
        assert_eq!(channel_lines(urls.as_array().unwrap())[1]["name"], "源2");
        assert_eq!(pick_play_url(r#"{"url":["","https://v.mp4"]}"#), "https://v.mp4");
        assert_eq!(entry_of(&json!({"CCTV1":{"title":"a"}}), "", "CCTV1", "x").unwrap()["title"], "a");
        assert_eq!(video_size_from_label("1.5 GB"), 1610612736);
        assert_eq!(home_cache_writable("abc"), true);
        assert_eq!(history_events_of(&json!({"clearVersion":"c1","deletedVersions":{"k":"d1"},"items":[{"key":"k2","version":"v2"}]})).len(), 3);
    }
    #[test]
    fn validation_and_dispatch() {
        let ok = json!({"idempotencyId":"i","sessionId":"s","seq":1,"clearEpoch":0,"recordGeneration":0,"positionMs":0,"durationMs":0});
        assert_eq!(validate_progress_event(&ok), None);
        let mut bad = ok.clone(); bad["seq"] = json!(0);
        assert_eq!(validate_progress_event(&bad), Some("seq"));
        assert_eq!(handle(&json!({"action": "canonicalJson", "value": {"b": 1, "a": 2}}))["value"], r#"{"a":2,"b":1}"#);
        assert_eq!(handle(&json!({"action": "buildEpisodeToken", "season": 1, "episode": 2}))["token"], "S01E02");
        assert_eq!(handle(&json!({"action": "unknown"})).get("error").unwrap(), "unknown action");
    }
}
