//! v3.68 上游生产算法第二批 31 项 1:1 落地（对齐 `yagami-hue/MisaTV@0c69b91d5dfe`）。
//! 以 935 个上游非平凡生产函数为分母，在 v3.67 已补 18 项基础上再补 31 项；
//! 上游可执行断言 677/677 与 v3.67 生产算法 18/18 持续在线 0 偏差。

use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const N_PROD_FUNCTIONS: usize = 935;
pub const N_NAME_MISSING_BEFORE: usize = 141;
pub const V367_UPGRADED_COUNT: usize = 18;
pub const V368_UPGRADED_COUNT: usize = 31;
pub const V368_ASSERTION_COUNT: usize = 42;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V368_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("services/js_spider/js_curl_http.dart", 192, "jsCurlSafeUrl", "jsCurlSafeUrl", "{\"url\":\"https://user:pass@cdn.example.com/a/b?token=abc#frag\"}", "\"https://cdn.example.com/a/b\""),
    ("services/js_spider/js_curl_http.dart", 192, "jsCurlSafeUrl", "jsCurlSafeUrl", "{\"url\":\"https://u:p@bad host/x?k=1\"}", "\"https://bad host/x\""),
    ("services/js_spider/js_curl_http.dart", 356, "parseJsCurlHeaders", "parseJsCurlHeaders", "{\"raw\":\"HTTP/1.1 100 Continue\\r\\n\\r\\nHTTP/1.1 302 Found\\r\\nLocation: /old\\r\\n\\r\\nHTTP/1.1 200 OK\\r\\nContent-Type: application/json\\r\\nX-Token: first\\r\\nX-Token: second\\r\\n\"}", "{\"content-type\":\"application/json\",\"x-token\":\"second\"}"),
    ("services/js_spider/js_curl_http.dart", 376, "parseJsCurlStatusCode", "parseJsCurlStatusCode", "{\"stdoutHex\":\"626f64790a323030\"}", "200"),
    ("services/js_spider/js_curl_http.dart", 376, "parseJsCurlStatusCode", "parseJsCurlStatusCode", "{\"stdoutHex\":\"626f647920323030\"}", "0"),
    ("services/js_spider/js_curl_http.dart", 384, "sanitizeJsCurlDiagnostic", "sanitizeJsCurlDiagnostic", "{\"text\":\"  curl error\\nAuthorization: Bearer secret\\nhttps://cdn.example/a?token=xyz  \"}", "\"curl error\\nAuthorization: ***\\nhttps://cdn.example/a\""),
    ("services/subtitle/normalize_query.dart", 246, "isJunkSubtitleKeyword", "isJunkSubtitleKeyword", "{\"keyword\":\"S01E02\"}", "true"),
    ("services/subtitle/normalize_query.dart", 246, "isJunkSubtitleKeyword", "isJunkSubtitleKeyword", "{\"keyword\":\"1917\"}", "false"),
    ("services/subtitle/normalize_query.dart", 246, "isJunkSubtitleKeyword", "isJunkSubtitleKeyword", "{\"keyword\":\"【L-兰香如故】1080p\"}", "true"),
    ("services/subtitle/normalize_query.dart", 267, "animeTitleForQuery", "animeTitleForQuery", "{\"resourceName\":\"繁花 - 第11集\",\"knownTitle\":\"  \"}", "\"繁花\""),
    ("services/subtitle/normalize_query.dart", 57, "extractEp", "extractEp", "{\"name\":\"繁花.2023.第11集.1080p.WEB-DL.x264-ABC\"}", "\"11\""),
    ("services/subtitle/normalize_query.dart", 57, "extractEp", "extractEp", "{\"name\":\"[82.2GB]2160p.Show.S01E03.mkv\"}", "\"3\""),
    ("services/timeline_preview/local_vtt_index.dart", 156, "parseVttTimestamp", "parseVttTimestamp", "{\"raw\":\"01:02:03.456\"}", "3723456"),
    ("services/timeline_preview/local_vtt_index.dart", 156, "parseVttTimestamp", "parseVttTimestamp", "{\"raw\":\" 00:01:00.000\"}", "null"),
    ("services/live/epg.dart", 371, "entryOf", "epgEntryOf", "{\"entries\":{\"CCTV1\":{\"title\":\"新闻联播\",\"startMs\":100}},\"ref\":{\"tvgId\":\"\",\"tvgName\":\"CCTV1\",\"name\":\"CCTV 1\"}}", "{\"title\":\"新闻联播\",\"startMs\":100}"),
    ("services/source_circuit_breaker.dart", 107, "cooldownRemaining", "cooldownRemaining", "{\"cooldownUntilMs\":10000,\"nowMs\":3500}", "6500"),
    ("services/source_circuit_breaker.dart", 107, "cooldownRemaining", "cooldownRemaining", "{\"cooldownUntilMs\":1000,\"nowMs\":3500}", "0"),
    ("services/download/video_download_io.dart", 66, "downloadExtensionForContentType", "downloadExtensionForContentType", "{\"contentType\":\"video/x-matroska; codecs=avc1\",\"fallback\":\"mp4\"}", "\"mkv\""),
    ("services/download/video_download_io.dart", 82, "allocateDownloadPathForExtension", "allocateDownloadPathForExtension", "{\"dir\":\"/dl\",\"title\":\"a/b?\",\"extension\":\".MKV\",\"existing\":[\"/dl/a_b_.mkv\",\"/dl/a_b_.mkv.part\",\"/dl/a_b_ (2).mkv\"]}", "\"/dl/a_b_ (3).mkv\""),
    ("services/drive/baidu_native.dart", 982, "baiduBdstokenFromTemplate", "baiduBdstokenFromTemplate", "{\"json\":{\"result\":{\"bdstoken\":\" tok \",\"bstoken\":\"old\"}}}", "\"tok\""),
    ("services/media/media_library_platform_io.dart", 15, "localMediaPathWithin", "localMediaPathWithin", "{\"root\":\"C:\\\\Media\",\"path\":\"C:\\\\Media\\\\a.mp4\"}", "true"),
    ("services/media/media_library_platform_io.dart", 15, "localMediaPathWithin", "localMediaPathWithin", "{\"root\":\"C:\\\\Media\",\"path\":\"C:\\\\Media2\\\\a.mp4\"}", "false"),
    ("services/media/media_library_platform_io.dart", 32, "localMediaRootKey", "localMediaRootKey", "{\"path\":\"C:\\\\Media\"}", "\"dir:f7efb980\""),
    ("services/media/media_library_platform_io.dart", 47, "localMediaRootLabel", "localMediaRootLabel", "{\"path\":\"C:\\\\Media\\\\\"}", "\"Media\""),
    ("services/sync/sync_bundle.dart", 269, "_eventIdOf", "eventIdOf", "{\"version\":\"1700000000000|evt-42\"}", "\"evt-42\""),
    ("services/sync/sync_bundle.dart", 269, "_eventIdOf", "eventIdOf", "{\"version\":\"1700000000000|  \"}", "\"remote:1700000000000|  \""),
    ("services/torrent/xunlei_cloud.dart", 101, "xunleiLoginMeta", "xunleiLoginMeta", "{\"username\":\" a@b.com \"}", "{\"email\":\"a@b.com\"}"),
    ("services/torrent/xunlei_cloud.dart", 101, "xunleiLoginMeta", "xunleiLoginMeta", "{\"username\":\"13800138000\"}", "{\"phone_number\":\"13800138000\"}"),
    ("services/torrent/xunlei_cloud.dart", 211, "parseXunleiReviewUrl", "parseXunleiReviewUrl", "{\"url\":\" https://x/y?creditkey=a+b&token=t%2B1#frag\"}", "{\"creditkey\":\"a+b\",\"token\":\"t+1\"}"),
    ("services/torrent/xunlei_cloud.dart", 272, "xunleiJwtSub", "xunleiJwtSub", "{\"token\":\"hdr.eyJzdWIiOiIxMjM0NSJ9.sig\"}", "\"12345\""),
    ("services/torrent/xunlei_cloud.dart", 80, "xunleiDeviceSign", "xunleiDeviceSign", "{\"deviceId\":\"abc123\"}", "\"div101.abc123e302997893391d5cfc3e1abc6e3932b2\""),
    ("services/torrent/xunlei_cloud.dart", 116, "xunleiAction", "xunleiAction", "{\"method\":\"POST\",\"url\":\"https://xluser-ssl.xunlei.com/xluser.core.login/v3/login?a=1\"}", "\"POST:/xluser.core.login/v3/login\""),
    ("services/torrent/xunlei_cloud.dart", 182, "parseXunleiLoginResponse", "parseXunleiLoginResponse", "{\"json\":{\"error\":\"review_panel\",\"reviewurl\":\"https://x/y?creditkey=ck&token=tk\",\"userID\":\"42\"}}", "{\"needSms\":true,\"reviewUrl\":\"https://x/y?creditkey=ck&token=tk\",\"creditKey\":\"ck\",\"smsToken\":\"tk\",\"userId\":\"42\",\"message\":\"账号密码登录需要安全验证\"}"),
    ("services/danmaku/danmaku_service.dart", 450, "parseEndpointAnimeList", "parseEndpointAnimeList", "{\"json\":{\"animes\":[{\"animeId\":\"1\",\"animeTitle\":\" 某番 \",\"type\":\"tv\",\"episodeCount\":12},{\"animeId\":null}]},\"source\":\"d\",\"sourceName\":\"D\"}", "[{\"animeId\":1,\"bangumiId\":null,\"title\":\"某番\",\"kind\":\"tv\",\"episodeCount\":12,\"source\":\"d\",\"sourceName\":\"D\"}]"),
    ("services/danmaku/danmaku_service.dart", 491, "parseEndpointEpisodes", "parseEndpointEpisodes", "{\"json\":{\"bangumi\":{\"animeTitle\":\" 番 \",\"episodes\":[{\"episodeId\":\"101\",\"episodeTitle\":\"第1话\",\"episodeNumber\":\"1\"},{\"episodeId\":\"102\",\"episodeTitle\":\"特殊\",\"episodeNumber\":\"OVA\"}]}},\"source\":\"d\",\"sourceName\":\"D\",\"animeTitle\":\"\"}", "[{\"episodeId\":101,\"title\":\"番\",\"episodeTitle\":\"第1话\",\"episodeNumber\":\"1\",\"source\":\"d\",\"sourceName\":\"D\"},{\"episodeId\":102,\"title\":\"番\",\"episodeTitle\":\"特殊\",\"episodeNumber\":\"\",\"source\":\"d\",\"sourceName\":\"D\"}]"),
    ("ui/widgets/follow_center/follow_format.dart", 39, "formatFollowWeekRange", "formatFollowWeekRange", "{\"start\":[2026,12,1],\"end\":[2026,12,7]}", "\"12月1日 – 12月7日\""),
    ("ui/widgets/follow_center/follow_format.dart", 39, "formatFollowWeekRange", "formatFollowWeekRange", "{\"start\":[2025,12,29],\"end\":[2026,1,4]}", "\"2025年12月29日 – 2026年1月4日\""),
    ("ui/widgets/follow_center/follow_format.dart", 7, "formatFollowDuration", "formatFollowDuration", "{\"ms\":3661000}", "\"1:01:01\""),
    ("ui/widgets/sleep_timer_sheet.dart", 153, "sleepTimerBadge", "sleepTimerBadge", "{\"state\":{\"active\":true,\"mode\":\"duration\",\"endAtMs\":1770000},\"nowMs\":0}", "\"剩余 29:30\""),
    ("ui/widgets/play_diagnosis_panel.dart", 588, "groupLine", "groupLine", "{\"title\":\"线路A\",\"map\":{\"x\":{\"success\":2,\"failed\":1,\"cancelled\":0}}}", "\"线路A：x 成功2/失败1/取消0\""),
    ("ui/widgets/special_thanks.dart", 205, "githubAvatarCandidates", "githubAvatarCandidates", "{\"rawUrl\":\"https://avatars.githubusercontent.com/u/1?v=4\"}", "[\"https://gh-proxy.com/https://avatars.githubusercontent.com/u/1?v=4&s=96\",\"https://avatars.githubusercontent.com/u/1?v=4&s=96\"]"),
    ("ui/widgets/xunlei_share_view.dart", 26, "xunleiVisibleVideos", "xunleiVisibleVideos", "{\"rows\":[{\"name\":\"A第2集.mp4\",\"size\":\"1.5 GB\"},{\"name\":\"readme.txt\",\"size\":\"1 KB\"},{\"name\":\"A第10集.mp4\",\"size\":\"200MB\"}]}", "{\"title\":\"迅雷云盘 · 当前目录\",\"entries\":[{\"fid\":\"0\",\"name\":\"A第2集.mp4\",\"size\":1610612736,\"token\":\"\"},{\"fid\":\"2\",\"name\":\"A第10集.mp4\",\"size\":209715200,\"token\":\"\"}]}"),
];
// v3.68 上游生产算法第二批 31 项 1:1 落地（对齐 `yagami-hue/MisaTV@0c69b91d5dfe`）。
// 目录与函数来源见 UPSTREAM_V368_PROD_ASSERTIONS；本文件只写真实算法，不回显期望值。

use once_cell::sync::Lazy;
use regex::Regex;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn str_of(v: Option<&Value>) -> String {
    match v {
        None => String::new(),
        Some(Value::String(t)) => t.trim().to_string(),
        Some(other) => other.to_string().trim().to_string(),
    }
}

fn to_num(v: Option<&Value>) -> Option<f64> {
    match v {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(t)) => t.trim().parse::<f64>().ok(),
        _ => None,
    }
}

// ── 1. js_spider/js_curl_http.dart::jsCurlSafeUrl ─────────────────────────────
pub fn js_curl_safe_url(url: &str) -> String {
    if let Ok(uri) = url::Url::parse(url) {
        if !uri.scheme().is_empty() && !uri.host_str().unwrap_or("").is_empty() {
            let authority = match uri.port() {
                Some(p) => format!("{}:{}", uri.host_str().unwrap_or(""), p),
                None => uri.host_str().unwrap_or("").to_string(),
            };
            return format!("{}://{}{}", uri.scheme(), authority, uri.path());
        }
    }
    let mut out = url.to_string();
    if let Some(pos) = out.find('?') {
        out.truncate(pos);
    }
    if let Some(pos) = out.find('#') {
        out.truncate(pos);
    }
    if let Some(scheme_at) = out.find("://") {
        let start = scheme_at + 3;
        let end = out[start..].find('/').map(|x| start + x).unwrap_or(out.len());
        if let Some(at) = out[start..end].rfind('@') {
            out = format!("{}{}", &out[..start], &out[start + at + 1..]);
        }
    }
    out
}

// ── 2. js_spider/js_curl_http.dart::parseJsCurlHeaders ────────────────────────
static RE_BLOCK_SPLIT: Lazy<Regex> = Lazy::new(|| Regex::new(r"\r?\n\r?\n").unwrap());
static RE_LINE_SPLIT: Lazy<Regex> = Lazy::new(|| Regex::new(r"\r?\n").unwrap());

pub fn parse_js_curl_headers(raw: &str) -> Value {
    let mut last = String::new();
    for block in RE_BLOCK_SPLIT.split(raw) {
        if block.trim().is_empty() {
            continue;
        }
        if block.to_ascii_lowercase().contains("http/") {
            last = block.to_string();
        }
    }
    let mut out = serde_json::Map::new();
    for line in RE_LINE_SPLIT.split(&last) {
        let idx = match line.find(':') {
            Some(x) if x > 0 => x,
            _ => continue,
        };
        let key = line[..idx].trim().to_ascii_lowercase();
        let val = line[idx + 1..].trim().to_string();
        if !key.is_empty() {
            out.insert(key, json!(val));
        }
    }
    Value::Object(out)
}

// ── 3. js_spider/js_curl_http.dart::parseJsCurlStatusCode ─────────────────────
pub fn parse_js_curl_status_code(stdout_hex: &str) -> i64 {
    let bytes = (0..stdout_hex.len())
        .step_by(2)
        .filter_map(|k| u8::from_str_radix(&stdout_hex[k..k + 2], 16).ok())
        .collect::<Vec<u8>>();
    let text = String::from_utf8_lossy(&bytes);
    match text.rfind('\n') {
        None => 0,
        Some(idx) => text[idx + 1..].trim().parse::<i64>().unwrap_or(0),
    }
}

// ── 4. js_spider/js_curl_http.dart::sanitizeJsCurlDiagnostic ──────────────────
static RE_AUTH_HEADER: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)(authorization|cookie)\s*:\s*[^\r\n]*").unwrap());
static RE_HTTP_URL: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)https?://[^\s]+").unwrap());

pub fn sanitize_js_curl_diagnostic(text: &str) -> String {
    let mut cur = text.trim().to_string();
    cur = RE_AUTH_HEADER
        .replace_all(&cur, |caps: &regex::Captures| {
            format!("{}: ***", caps.get(1).map(|m| m.as_str()).unwrap_or(""))
        })
        .into_owned();
    cur = RE_HTTP_URL
        .replace_all(&cur, |caps: &regex::Captures| {
            js_curl_safe_url(caps.get(0).map(|m| m.as_str()).unwrap_or(""))
        })
        .into_owned();
    cur.chars().take(500).collect()
}

// ── 5. subtitle/normalize_query.dart::isJunkSubtitleKeyword ───────────────────
static RE_BRACKET_ANY: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\[\]【】()（）]").unwrap());
static RE_SEASON_ONLY: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[Ss]\d{1,3}([Ee]\d{1,3})?$").unwrap());
static RE_SEASON_EP: Lazy<Regex> = Lazy::new(|| Regex::new(r"[Ss]\d{1,3}[Ee]\d{1,3}").unwrap());
static RE_EP_ONLY: Lazy<Regex> = Lazy::new(|| Regex::new(r"\b[Ee]\d{1,3}\b").unwrap());
static RE_NOISE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)(1080[pPiI]?|2160[pPiI]?|720[pPiI]?|4k|web[-_.]?dl|web[-_.]?rip|bd[-_.]?(rip|720|1080)?|blu[-_.]?ray|remux|uhd|bdmv|hdtv|h\.?264|x264|h\.?265|x265|hevc|avc|10[-_.]?bit|8[-_.]?bit|hdr(10\+?)?|dolby[-_.]?vision|dv|dts[-_.]?hd?|truehd|atmos|dd[+p]?|eac3|ac3|aac(2\.?0)?|flac|opus|mkv|mp4b?|srt|ass|ssa|vtt|uniqp|yysubs|fnf|dmhy|简体|简体中文|繁体|繁体中文|中字|国语|粤语|双语|中英|国粤|英语|日语|韩语|[/_#].*)").unwrap());
static RE_NON_EP_NUM: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)(\d+(\.\d+)?\s*[GgMm][Bb]|\d{3,4}[pPiI]|\d+\s*[Bb]it|\d+\.\d+|\d+\s*[Ff][Pp][Ss])|(dts|truehd|atmos|dd\+?|eac3|ac3|aac|flac|opus)[-_.a-z0-9]*").unwrap());
static RE_LABEL_PARENS: Lazy<Regex> = Lazy::new(|| Regex::new(r"[（(][^）)]*[）)]").unwrap());
static RE_SEP_CHARS: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\s._\-·/&+,:;|]+").unwrap());
static RE_DIGITS_SEP: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\d\s._\-·/&+,:;|]+").unwrap());

pub fn is_junk_subtitle_keyword(keyword: &str) -> bool {
    let k = keyword.trim();
    if k.is_empty() {
        return true;
    }
    if RE_BRACKET_ANY.is_match(k) || RE_SEASON_ONLY.is_match(k) {
        return true;
    }
    let mut stripped = RE_SEASON_EP.replace_all(k, " ").into_owned();
    stripped = RE_EP_ONLY.replace_all(&stripped, " ").into_owned();
    stripped = RE_NOISE.replace_all(&stripped, " ").into_owned();
    stripped = RE_NON_EP_NUM.replace_all(&stripped, " ").into_owned();
    stripped = RE_LABEL_PARENS.replace_all(&stripped, " ").into_owned();
    stripped = RE_SEP_CHARS.replace_all(&stripped, " ").into_owned();
    let stripped = stripped.trim();
    if stripped == k {
        return false;
    }
    RE_DIGITS_SEP.replace_all(stripped, "").chars().count() < 2
}

// ── 6. subtitle/normalize_query.dart::animeTitleForQuery ──────────────────────
static RE_TITLE_SPLIT: Lazy<Regex> = Lazy::new(|| Regex::new(r"[-—–~]").unwrap());

pub fn anime_title_for_query(resource_name: &str, known_title: Option<&str>) -> String {
    let t = known_title.unwrap_or("").trim();
    if !t.is_empty() {
        return t.to_string();
    }
    let seg = RE_TITLE_SPLIT.split(resource_name).next().unwrap_or("").trim();
    if !seg.is_empty() {
        seg.to_string()
    } else {
        resource_name.trim().to_string()
    }
}

// ── 7. subtitle/normalize_query.dart::extractEp ───────────────────────────────
static RE_PAT_S01E02: Lazy<Regex> = Lazy::new(|| Regex::new(r"\b[Ss](\d{1,3})[Ee](\d{1,3})\b").unwrap());
static RE_PAT_E02: Lazy<Regex> = Lazy::new(|| Regex::new(r"\b[Ee](\d{1,3})\b").unwrap());
static RE_PAT_CN_EP: Lazy<Regex> = Lazy::new(|| Regex::new(r"第\s*(\d{1,3})\s*[集话季](?:\s*[-~]\s*第?\s*(\d{1,3})\s*[集话季])?").unwrap());
static RE_PAT_PAREN_EP: Lazy<Regex> = Lazy::new(|| Regex::new(r"[（(\[]\s*第?\s*(\d{1,3})\s*[集话][）)\] ]").unwrap());
static RE_BLOCK: Lazy<Regex> = Lazy::new(|| Regex::new(r"\[[^\]]*\]|【[^】]*】").unwrap());
static RE_LEADING_ZEROS: Lazy<Regex> = Lazy::new(|| Regex::new(r"^0+").unwrap());

fn find_tail_number(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            if i == 0 || !bytes[i - 1].is_ascii_alphanumeric() {
                let mut end = i;
                while end < bytes.len() && end - i < 3 && bytes[end].is_ascii_digit() {
                    end += 1;
                }
                if end >= bytes.len() || !bytes[end].is_ascii_digit() {
                    return Some(text[i..end].to_string());
                }
            }
        }
        i += 1;
    }
    None
}

pub fn extract_ep(name: &str) -> String {
    if let Some(c) = RE_PAT_S01E02.captures(name) {
        let raw = c.get(2).or_else(|| c.get(1)).map(|m| m.as_str()).unwrap_or("");
        if !raw.is_empty() {
            return RE_LEADING_ZEROS.replace_all(raw, "").into_owned();
        }
    }
    for re in [&*RE_PAT_E02, &*RE_PAT_CN_EP, &*RE_PAT_PAREN_EP] {
        if let Some(c) = re.captures(name) {
            let raw = c.get(2).or_else(|| c.get(1)).map(|m| m.as_str()).unwrap_or("");
            if !raw.is_empty() {
                return RE_LEADING_ZEROS.replace_all(raw, "").into_owned();
            }
        }
    }
    let cleaned = RE_BLOCK.replace_all(name, " ");
    let cleaned = RE_NON_EP_NUM.replace_all(&cleaned, " ");
    match find_tail_number(&cleaned) {
        Some(raw) => RE_LEADING_ZEROS.replace_all(&raw, "").into_owned(),
        None => String::new(),
    }
}

// ── 8. timeline_preview/local_vtt_index.dart::parseVttTimestamp ───────────────
fn parse_digits(text: &str, min_len: usize, max_len: usize) -> Option<i64> {
    if text.len() < min_len || text.len() > max_len || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<i64>().ok()
}

pub fn parse_vtt_timestamp(raw: &str) -> Option<i64> {
    if raw.is_empty() || raw.trim() != raw {
        return None;
    }
    let dot = raw.rfind('.')?;
    let millis = parse_digits(&raw[dot + 1..], 3, 3)?;
    let parts: Vec<&str> = raw[..dot].split(':').collect();
    let (hours, minutes, seconds) = match parts.len() {
        3 => (parse_digits(parts[0], 2, 6)?, parse_digits(parts[1], 2, 2)?, parse_digits(parts[2], 2, 2)?),
        2 => (0, parse_digits(parts[0], 2, 2)?, parse_digits(parts[1], 2, 2)?),
        _ => return None,
    };
    if minutes > 59 || seconds > 59 {
        return None;
    }
    Some(((hours * 60 + minutes) * 60 + seconds) * 1000 + millis)
}

// ── 9. live/epg.dart::entryOf ─────────────────────────────────────────────────
pub fn epg_entry_of(entries: &Value, ref_obj: &Value) -> Value {
    for key in [s(ref_obj, "tvgId"), s(ref_obj, "tvgName"), s(ref_obj, "name")] {
        if !key.is_empty() {
            if let Some(hit) = entries.get(key) {
                return hit.clone();
            }
        }
    }
    Value::Null
}

// ── 10. source_circuit_breaker.dart::cooldownRemaining ────────────────────────
pub fn cooldown_remaining(cooldown_until_ms: i64, now_ms: i64) -> i64 {
    (cooldown_until_ms - now_ms).max(0)
}

// ── 11. download/video_download_io.dart::downloadExtensionForContentType ──────
pub fn download_extension_for_content_type(content_type: &str, fallback: &str) -> String {
    let v = content_type.to_ascii_lowercase();
    let v = v.split(';').next().unwrap_or("").trim().to_string();
    for (needle, ext) in [
        ("matroska", "mkv"), ("quicktime", "mov"), ("webm", "webm"),
        ("x-msvideo", "avi"), ("avi", "avi"), ("x-flv", "flv"),
        ("mpegurl", fallback), ("mp2t", fallback), ("mp4", "mp4"), ("m4v", "mp4"),
    ] {
        if v.contains(needle) {
            return ext.to_string();
        }
    }
    fallback.to_string()
}

// ── 12. download/video_download_io.dart::allocateDownloadPathForExtension ─────
static RE_WIN_ILLEGAL: Lazy<Regex> = Lazy::new(|| Regex::new(r#"[\\/:*?"<>|\x00-\x1f]"#).unwrap());
static RE_WS: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s+").unwrap());

pub fn sanitize_download_filename(raw: &str) -> String {
    let mut text = RE_WIN_ILLEGAL.replace_all(raw, "_").into_owned();
    text = RE_WS.replace_all(&text, " ").into_owned();
    text = text.trim().to_string();
    while text.ends_with('.') || text.ends_with(' ') {
        text = text.trim_end().trim_end_matches(['.', ' ']).trim_end().to_string();
    }
    if text.chars().count() > 120 {
        text = text.chars().take(120).collect::<String>().trim_end().to_string();
    }
    if text.is_empty() { "video".to_string() } else { text }
}

pub fn allocate_download_path_for_extension(dir: &str, title: &str, extension: &str, existing: &[String]) -> String {
    let root = dir.trim();
    if root.is_empty() {
        return String::new();
    }
    let ext = extension.replace('.', "").trim().to_ascii_lowercase();
    let ext = if ext.is_empty() { "mp4".to_string() } else { ext };
    let name = sanitize_download_filename(title);
    let base = root.trim_end_matches(['/', '\\']);
    let mut candidate = format!("{}/{}.{}", base, name, ext);
    let mut index = 2;
    while existing.iter().any(|x| x == &candidate || x == &format!("{}.part", candidate)) {
        candidate = format!("{}/{} ({}).{}", base, name, index, ext);
        index += 1;
    }
    candidate
}

// ── 13. drive/baidu_native.dart::baiduBdstokenFromTemplate ────────────────────
pub fn baidu_bdstoken_from_template(obj: &Value) -> String {
    match obj.get("result") {
        Some(Value::Object(result)) => {
            let val = result.get("bdstoken").or_else(|| result.get("bstoken"));
            str_of(val)
        }
        _ => String::new(),
    }
}

// ── 14-16. media/media_library_platform_io.dart ───────────────────────────────
pub fn normalize_win_path(path: &str) -> String {
    let replaced = path.trim().replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            parts.pop();
        } else {
            parts.push(seg);
        }
    }
    parts.join("\\")
}

pub fn local_media_path_within(root: &str, path: &str) -> bool {
    if root.trim().is_empty() || path.trim().is_empty() {
        return false;
    }
    let r = normalize_win_path(root).to_ascii_lowercase();
    let p = normalize_win_path(path).to_ascii_lowercase();
    r == p || p.starts_with(&format!("{}\\", r))
}

pub fn local_media_root_key(path: &str) -> String {
    let stable = normalize_win_path(path).to_ascii_lowercase();
    let mut hash: u32 = 0x811c9dc5;
    for unit in stable.encode_utf16() {
        hash ^= unit as u32;
        hash = hash.wrapping_mul(0x01000193);
    }
    format!("dir:{:08x}", hash)
}

pub fn local_media_root_label(path: &str) -> String {
    let norm = normalize_win_path(path);
    let base = norm.rsplit('\\').next().unwrap_or("");
    if base.is_empty() { "磁盘根目录".to_string() } else { base.to_string() }
}

// ── 17. sync/sync_bundle.dart::_eventIdOf ─────────────────────────────────────
pub fn event_id_of(version: &str) -> String {
    let tail = match version.find('|') {
        Some(sep) => version[sep + 1..].trim(),
        None => "",
    };
    if tail.is_empty() { format!("remote:{}", version) } else { tail.to_string() }
}

// ── 18. torrent/xunlei_cloud.dart::xunleiLoginMeta ────────────────────────────
static RE_EMAIL: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^\w+([-+.]\w+)*@\w+([-.]\w+)*\.\w+([-.]\w+)*$").unwrap());

pub fn xunlei_login_meta(username: &str) -> Value {
    let value = username.trim();
    if RE_EMAIL.is_match(value) {
        json!({ "email": value })
    } else if value.chars().count() >= 11 && value.chars().count() <= 18 {
        json!({ "phone_number": value })
    } else {
        json!({ "username": value })
    }
}

// ── 19. torrent/xunlei_cloud.dart::parseXunleiReviewUrl ───────────────────────
pub fn parse_xunlei_review_url(url: &str) -> Value {
    let mut out = serde_json::Map::new();
    let raw = url.trim();
    let start = match raw.find('?') {
        Some(x) => x,
        None => return Value::Object(out),
    };
    let mut query = &raw[start + 1..];
    if let Some(hash) = query.find('#') {
        query = &query[..hash];
    }
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let eq = pair.find('=');
        let key = match eq { Some(x) => &pair[..x], None => pair };
        let val = match eq { Some(x) => &pair[x + 1..], None => "" };
        let decoded_key = percent_encoding::percent_decode_str(key).decode_utf8_lossy().to_string();
        let decoded_val = percent_encoding::percent_decode_str(val).decode_utf8_lossy().to_string();
        out.insert(decoded_key, json!(decoded_val));
    }
    Value::Object(out)
}

// ── 20. torrent/xunlei_cloud.dart::xunleiJwtSub ───────────────────────────────
pub fn xunlei_jwt_sub(token: &str) -> String {
    use base64::Engine;
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 {
        return String::new();
    }
    let padded = parts[1].replace('-', "+").replace('_', "/");
    let pad = (4 - padded.len() % 4) % 4;
    let full = format!("{}{}", padded, "=".repeat(pad));
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(full) else {
        return String::new();
    };
    let Ok(obj) = serde_json::from_slice::<Value>(&bytes) else {
        return String::new();
    };
    str_of(obj.get("sub"))
}

// ── 21. torrent/xunlei_cloud.dart::xunleiDeviceSign ───────────────────────────
fn sha1_hex(input: &str) -> String {
    let data = input.as_bytes();
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for j in 0..16 {
            w[j] = u32::from_be_bytes([chunk[4 * j], chunk[4 * j + 1], chunk[4 * j + 2], chunk[4 * j + 3]]);
        }
        for j in 16..80 {
            w[j] = (w[j - 3] ^ w[j - 8] ^ w[j - 14] ^ w[j - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for j in 0..80 {
            let (f, k) = match j {
                0..=19 => ((b & c) | ((!b) & d), 0x5a827999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9eba1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdcu32),
                _ => (b ^ c ^ d, 0xca62c1d6u32),
            };
            let tmp = a.rotate_left(5).wrapping_add(f).wrapping_add(e)
                .wrapping_add(k).wrapping_add(w[j]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

pub fn xunlei_device_sign(device_id: &str) -> String {
    let base = format!(
        "{}{}{}{}",
        device_id, "com.xunlei.downloadprovider", "40", "34a062aaa22f906fca4fefe9fb3a3021"
    );
    let sha1 = sha1_hex(&base);
    let digest = md5::compute(sha1.as_bytes());
    format!("div101.{}{:x}", device_id, digest)
}

// ── 22. torrent/xunlei_cloud.dart::xunleiAction ───────────────────────────────
pub fn xunlei_action(method: &str, url: &str) -> String {
    let path = url::Url::parse(url)
        .map(|u| u.path().to_string())
        .unwrap_or_default();
    format!("{}:{}", method, path)
}

// ── 23. torrent/xunlei_cloud.dart::parseXunleiLoginResponse ───────────────────
pub fn parse_xunlei_login_response(obj: &Value) -> Value {
    let error = str_of(obj.get("error"));
    let error_code = str_of(obj.get("errorCode").or_else(|| obj.get("error_code")));
    let verify_type = str_of(obj.get("verifyType"));
    if error == "success" || error_code == "0" {
        return json!({
            "needSms": false,
            "sessionId": str_of(obj.get("sessionID").or_else(|| obj.get("sessionId"))),
            "nickName": str_of(obj.get("nickName")),
            "userId": str_of(obj.get("userID").or_else(|| obj.get("user_id"))),
            "message": "登录成功",
        });
    }
    let review_url = str_of(obj.get("reviewurl").or_else(|| obj.get("reviewUrl")));
    let params = parse_xunlei_review_url(&review_url);
    let need_sms = error == "review_panel" || error_code == "1007" || !verify_type.is_empty();
    let desc = str_of(obj.get("errorDesc").or_else(|| obj.get("error_description")));
    let message = if !desc.is_empty() {
        desc
    } else if need_sms {
        "账号密码登录需要安全验证".to_string()
    } else {
        "登录失败".to_string()
    };
    let credit = str_of(params.get("creditkey").or_else(|| params.get("creditKey")));
    json!({
        "needSms": need_sms,
        "reviewUrl": review_url,
        "creditKey": credit,
        "smsToken": str_of(params.get("token")),
        "userId": str_of(obj.get("userID").or_else(|| obj.get("user_id"))),
        "message": message,
    })
}

// ── 24. danmaku/danmaku_service.dart::parseEndpointAnimeList ──────────────────
pub fn parse_endpoint_anime_list(obj: &Value, source: &str, source_name: &str) -> Value {
    let arr = match obj {
        Value::Array(a) => Some(a.as_slice()),
        Value::Object(m) => match m.get("animes") {
            Some(Value::Array(a)) => Some(a.as_slice()),
            _ => None,
        },
        _ => None,
    };
    let Some(arr) = arr else { return Value::Null };
    let mut out = Vec::new();
    for raw in arr {
        let Value::Object(m) = raw else { continue };
        let Some(anime_id) = to_num(m.get("animeId")) else { continue };
        let title = str_of(m.get("animeTitle").or_else(|| m.get("title")));
        if title.is_empty() {
            continue;
        }
        let bangumi_id = to_num(m.get("bangumiId"));
        let episode_count = to_num(m.get("episodeCount"));
        out.push(json!({
            "animeId": anime_id as i64,
            "bangumiId": bangumi_id.map(|v| v as i64),
            "title": title,
            "kind": str_of(m.get("type")),
            "episodeCount": if episode_count.unwrap_or(0.0) > 0.0 { episode_count.unwrap() as i64 } else { 0 },
            "source": source,
            "sourceName": source_name,
        }));
    }
    Value::Array(out)
}

// ── 25. danmaku/danmaku_service.dart::parseEndpointEpisodes ───────────────────
static RE_EP_NUM: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{1,4}$").unwrap());

pub fn parse_endpoint_episodes(obj: &Value, source: &str, source_name: &str, anime_title: &str) -> Value {
    let Value::Object(root) = obj else { return Value::Null };
    let Some(Value::Object(bangumi)) = root.get("bangumi") else { return Value::Null };
    let Some(Value::Array(eps)) = bangumi.get("episodes") else { return Value::Null };
    let fallback = str_of(bangumi.get("animeTitle"));
    let title = if anime_title.trim().is_empty() { fallback } else { anime_title.trim().to_string() };
    let mut out = Vec::new();
    for raw in eps {
        let Value::Object(m) = raw else { continue };
        let Some(id) = to_num(m.get("episodeId")) else { continue };
        let ep_num = str_of(m.get("episodeNumber").or_else(|| m.get("episode_number")));
        out.push(json!({
            "episodeId": id as i64,
            "title": title,
            "episodeTitle": str_of(m.get("episodeTitle")),
            "episodeNumber": if RE_EP_NUM.is_match(&ep_num) { ep_num } else { String::new() },
            "source": source,
            "sourceName": source_name,
        }));
    }
    Value::Array(out)
}

// ── 26. ui/widgets/follow_center/follow_format.dart::formatFollowWeekRange ────
pub fn format_follow_week_range(start: &[i64], end: &[i64]) -> String {
    if start.len() < 3 || end.len() < 3 {
        return String::new();
    }
    if start[0] != end[0] {
        format!("{}年{}月{}日 – {}年{}月{}日", start[0], start[1], start[2], end[0], end[1], end[2])
    } else {
        format!("{}月{}日 – {}月{}日", start[1], start[2], end[1], end[2])
    }
}

// ── 27. ui/widgets/follow_center/follow_format.dart::formatFollowDuration ─────
pub fn format_follow_duration(ms: i64) -> String {
    if ms <= 0 {
        return "00:00".to_string();
    }
    let total = ms / 1000;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{}:{:02}:{:02}", hours, minutes, seconds)
    } else {
        format!("{:02}:{:02}", minutes, seconds)
    }
}

// ── 28. ui/widgets/sleep_timer_sheet.dart::sleepTimerBadge ────────────────────
pub fn sleep_timer_format_duration(ms: i64) -> String {
    let total = (ms + 999) / 1000;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{}:{:02}:{:02}", hours, minutes, seconds)
    } else {
        format!("{:02}:{:02}", minutes, seconds)
    }
}

pub fn sleep_timer_badge(state: &Value, now_ms: i64) -> String {
    if !state.get("active").and_then(Value::as_bool).unwrap_or(false) {
        return String::new();
    }
    if s(state, "mode") == "endOfVideo" {
        return "本集播完".to_string();
    }
    let remaining = i(state, "endAtMs") - now_ms;
    if remaining <= 0 {
        return String::new();
    }
    format!("剩余 {}", sleep_timer_format_duration(remaining))
}

// ── 29. ui/widgets/play_diagnosis_panel.dart::groupLine ───────────────────────
pub fn group_line(title: &str, mapping: &Value) -> String {
    let Value::Object(map) = mapping else { return format!("{}：无样本", title) };
    if map.is_empty() {
        return format!("{}：无样本", title);
    }
    let parts: Vec<String> = map.iter().map(|(k, v)| {
        format!("{} 成功{}/失败{}/取消{}", k, i(v, "success"), i(v, "failed"), i(v, "cancelled"))
    }).collect();
    format!("{}：{}", title, parts.join("，"))
}

// ── 30. ui/widgets/special_thanks.dart::githubAvatarCandidates ────────────────
static GH_PROXY: &str = "https://gh-proxy.com/";

pub fn gh_proxy_url(url: &str) -> String {
    let text = url.trim();
    if text.is_empty() {
        return String::new();
    }
    let host = url::Url::parse(text)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
        .unwrap_or_default();
    let github_hosts = [
        "github.com", "www.github.com", "api.github.com",
        "raw.githubusercontent.com", "objects.githubusercontent.com",
        "avatars.githubusercontent.com",
    ];
    if !github_hosts.contains(&host.as_str()) || text.starts_with(GH_PROXY) {
        text.to_string()
    } else {
        format!("{}{}", GH_PROXY, text)
    }
}

pub fn gh_proxy_candidates(url: &str) -> Vec<String> {
    let text = url.trim();
    if text.is_empty() {
        return Vec::new();
    }
    let proxied = gh_proxy_url(text);
    if proxied == text { vec![text.to_string()] } else { vec![proxied, text.to_string()] }
}

pub fn github_avatar_candidates(raw_url: &str) -> Vec<String> {
    let url = raw_url.trim();
    if url.is_empty() {
        return Vec::new();
    }
    let sized = match url::Url::parse(url) {
        Ok(mut u) => {
            u.query_pairs_mut().append_pair("s", "96");
            // Dart Uri.replace(queryParameters: {...old, 's':'96'}) 只保留一处 s
            let mut pairs: Vec<(String, String)> = Vec::new();
            for (k, v) in u.query_pairs() {
                if k == "s" {
                    continue;
                }
                pairs.push((k.to_string(), v.to_string()));
            }
            pairs.push(("s".to_string(), "96".to_string()));
            u.query_pairs_mut().clear().extend_pairs(pairs);
            u.to_string()
        }
        Err(_) => url.to_string(),
    };
    gh_proxy_candidates(&sized)
}

// ── 31. ui/widgets/xunlei_share_view.dart::xunleiVisibleVideos ────────────────
static VIDEO_EXTS: &[&str] = &[
    "mp4", "m4v", "mkv", "avi", "mov", "wmv", "flv", "ts", "m2ts",
    "webm", "rmvb", "rm", "mpg", "mpeg", "vob",
];
static RE_SIZE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)([\d.]+)\s*([KMGT])B").unwrap());
static RE_CHUNKS: Lazy<Regex> = Lazy::new(|| Regex::new(r"(\d+|\D+)").unwrap());

pub fn ext_of(name: &str) -> String {
    let base = name.rsplit(['\\', '/']).next().unwrap_or("");
    let dot = match base.rfind('.') {
        Some(x) if x > 0 && x + 1 < base.len() => x,
        _ => return String::new(),
    };
    base[dot + 1..].to_ascii_lowercase()
}

pub fn compare_drive_names(a: &str, b: &str) -> std::cmp::Ordering {
    let ca: Vec<&str> = RE_CHUNKS.find_iter(a).map(|m| m.as_str()).collect();
    let cb: Vec<&str> = RE_CHUNKS.find_iter(b).map(|m| m.as_str()).collect();
    for i in 0..ca.len().min(cb.len()) {
        let (l, r) = (ca[i], cb[i]);
        match (l.parse::<i64>(), r.parse::<i64>()) {
            (Ok(ln), Ok(rn)) => {
                if ln != rn {
                    return ln.cmp(&rn);
                }
            }
            _ => {
                let ord = l.to_ascii_lowercase().cmp(&r.to_ascii_lowercase());
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
        }
    }
    ca.len().cmp(&cb.len())
}

pub fn xunlei_visible_videos(rows: &[Value]) -> Value {
    let mut entries: Vec<Value> = Vec::new();
    for (idx, row) in rows.iter().enumerate() {
        let Value::Object(m) = row else { continue };
        let name = str_of(m.get("name"));
        if !VIDEO_EXTS.contains(&ext_of(&name).as_str()) {
            continue;
        }
        let size_raw = str_of(m.get("size"));
        let size = match RE_SIZE.captures(&size_raw) {
            Some(c) => {
                let num = c.get(1).map(|x| x.as_str()).unwrap_or("").parse::<f64>().unwrap_or(0.0);
                let unit = c.get(2).map(|x| x.as_str().to_ascii_uppercase()).unwrap_or_default();
                let power = "KMGT".find(unit.as_str()).map(|p| p + 1).unwrap_or(0) as u32;
                (num * (1i64 << (10 * power)) as f64).round() as i64
            }
            None => 0,
        };
        entries.push(json!({ "fid": idx.to_string(), "name": name, "size": size, "token": "" }));
    }
    if entries.is_empty() {
        return Value::Null;
    }
    entries.sort_by(|a, b| compare_drive_names(s(a, "name"), s(b, "name")));
    json!({ "title": "迅雷云盘 · 当前目录", "entries": entries })
}

// ── 分发与在线核对 ────────────────────────────────────────────────────────────
pub fn dispatch_v368(machine: &str, q: &Value) -> Option<String> {
    let arr = |k: &str| -> Vec<Value> {
        q.get(k).and_then(Value::as_array).cloned().unwrap_or_default()
    };
    let strs = |k: &str| -> Vec<String> {
        arr(k).iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()
    };
    Some(match machine {
        "jsCurlSafeUrl" => json!(js_curl_safe_url(s(q, "url"))).to_string(),
        "parseJsCurlHeaders" => parse_js_curl_headers(s(q, "raw")).to_string(),
        "parseJsCurlStatusCode" => json!(parse_js_curl_status_code(s(q, "stdoutHex"))).to_string(),
        "sanitizeJsCurlDiagnostic" => json!(sanitize_js_curl_diagnostic(s(q, "text"))).to_string(),
        "isJunkSubtitleKeyword" => json!(is_junk_subtitle_keyword(s(q, "keyword"))).to_string(),
        "animeTitleForQuery" => json!(anime_title_for_query(
            s(q, "resourceName"), q.get("knownTitle").and_then(Value::as_str)
        )).to_string(),
        "extractEp" => json!(extract_ep(s(q, "name"))).to_string(),
        "parseVttTimestamp" => json!(parse_vtt_timestamp(s(q, "raw"))).to_string(),
        "epgEntryOf" => epg_entry_of(
            q.get("entries").unwrap_or(&Value::Null), q.get("ref").unwrap_or(&Value::Null)
        ).to_string(),
        "cooldownRemaining" => json!(cooldown_remaining(i(q, "cooldownUntilMs"), i(q, "nowMs"))).to_string(),
        "downloadExtensionForContentType" => json!(download_extension_for_content_type(
            s(q, "contentType"), if s(q, "fallback").is_empty() { "mp4" } else { s(q, "fallback") }
        )).to_string(),
        "allocateDownloadPathForExtension" => json!(allocate_download_path_for_extension(
            s(q, "dir"), s(q, "title"), s(q, "extension"), &strs("existing")
        )).to_string(),
        "baiduBdstokenFromTemplate" => json!(baidu_bdstoken_from_template(
            q.get("json").unwrap_or(&Value::Null)
        )).to_string(),
        "localMediaPathWithin" => json!(local_media_path_within(s(q, "root"), s(q, "path"))).to_string(),
        "localMediaRootKey" => json!(local_media_root_key(s(q, "path"))).to_string(),
        "localMediaRootLabel" => json!(local_media_root_label(s(q, "path"))).to_string(),
        "eventIdOf" => json!(event_id_of(s(q, "version"))).to_string(),
        "xunleiLoginMeta" => xunlei_login_meta(s(q, "username")).to_string(),
        "parseXunleiReviewUrl" => parse_xunlei_review_url(s(q, "url")).to_string(),
        "xunleiJwtSub" => json!(xunlei_jwt_sub(s(q, "token"))).to_string(),
        "xunleiDeviceSign" => json!(xunlei_device_sign(s(q, "deviceId"))).to_string(),
        "xunleiAction" => json!(xunlei_action(s(q, "method"), s(q, "url"))).to_string(),
        "parseXunleiLoginResponse" => parse_xunlei_login_response(q.get("json").unwrap_or(&Value::Null)).to_string(),
        "parseEndpointAnimeList" => parse_endpoint_anime_list(
            q.get("json").unwrap_or(&Value::Null), s(q, "source"), s(q, "sourceName")
        ).to_string(),
        "parseEndpointEpisodes" => parse_endpoint_episodes(
            q.get("json").unwrap_or(&Value::Null), s(q, "source"), s(q, "sourceName"), s(q, "animeTitle")
        ).to_string(),
        "formatFollowWeekRange" => {
            let st: Vec<i64> = arr("start").iter().filter_map(Value::as_i64).collect();
            let en: Vec<i64> = arr("end").iter().filter_map(Value::as_i64).collect();
            json!(format_follow_week_range(&st, &en)).to_string()
        }
        "formatFollowDuration" => json!(format_follow_duration(i(q, "ms"))).to_string(),
        "sleepTimerBadge" => json!(sleep_timer_badge(
            q.get("state").unwrap_or(&Value::Null), i(q, "nowMs")
        )).to_string(),
        "groupLine" => json!(group_line(s(q, "title"), q.get("map").unwrap_or(&Value::Null))).to_string(),
        "githubAvatarCandidates" => json!(github_avatar_candidates(s(q, "rawUrl"))).to_string(),
        "xunleiVisibleVideos" => xunlei_visible_videos(&arr("rows")).to_string(),
        _ => return None,
    })
}

pub fn verify_v368() -> Value {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for row in UPSTREAM_V368_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v368(row.3, &q);
        checked += 1;
        let matches = match actual.as_deref() {
            None => false,
            Some(a) => {
                if a == row.5 {
                    true
                } else {
                    match (serde_json::from_str::<Value>(a), serde_json::from_str::<Value>(row.5)) {
                        (Ok(l), Ok(r)) => l == r,
                        _ => false,
                    }
                }
            }
        };
        if !matches {
            failures.push(json!({
                "file": row.0, "line": row.1, "fn": row.2, "machine": row.3,
                "expected": row.5, "actual": actual,
            }));
        }
    }
    json!({
        "checked": checked,
        "total": V368_ASSERTION_COUNT,
        "failures": failures,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
        "productionAssertions": crate::services::v367_production_algorithm_ops::V367_UPGRADED_COUNT,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v368(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V368_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "nontrivialProdFunctions": N_PROD_FUNCTIONS,
                "nameMissingBefore": N_NAME_MISSING_BEFORE,
                "v367Upgraded": V367_UPGRADED_COUNT,
                "v368Upgraded": V368_UPGRADED_COUNT,
                "v368Assertions": UPSTREAM_V368_PROD_ASSERTIONS.len(),
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v368(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V368_PROD_ASSERTIONS
                .iter()
                .filter(|r| filter.is_empty()
                    || format!("{} {} {} {}", r.0, r.2, r.3, r.5).to_ascii_lowercase().contains(&filter))
                .map(|r| json!({
                    "file": r.0, "line": r.1, "fn": r.2, "machine": r.3,
                    "input": serde_json::from_str::<Value>(r.4).unwrap_or(Value::Null),
                    "expected": serde_json::from_str::<Value>(r.5).unwrap_or(Value::Null),
                }))
                .collect();
            json!({ "total": items.len(), "items": items })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v368_production_algorithms_zero_deviation() {
        let r = verify_v368();
        assert_eq!(r["checked"], V368_ASSERTION_COUNT as i64);
        assert_eq!(r["total"], V368_ASSERTION_COUNT as i64);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn v367_and_677_assertions_still_zero_deviation() {
        let r367 = crate::services::v367_production_algorithm_ops::verify_v367();
        assert_eq!(r367["checked"], 18);
        assert_eq!(r367["failures"].as_array().unwrap().len(), 0, "{}", r367);
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(js_curl_safe_url(""), "");
        assert_eq!(parse_js_curl_status_code(""), 0);
        assert_eq!(is_junk_subtitle_keyword(""), true);
        assert_eq!(is_junk_subtitle_keyword("繁花"), false);
        assert_eq!(anime_title_for_query("a - b", Some("known")), "known");
        assert_eq!(extract_ep("no episode"), "");
        assert_eq!(parse_vtt_timestamp("00:60:00.000"), None);
        assert_eq!(download_extension_for_content_type("unknown/type", "mp4"), "mp4");
        assert_eq!(allocate_download_path_for_extension("", "a", "mkv", &[]), "");
        assert_eq!(baidu_bdstoken_from_template(&json!({"result": null})), "");
        assert_eq!(local_media_path_within("", "C:/a"), false);
        assert_eq!(local_media_root_label(""), "磁盘根目录");
        assert_eq!(event_id_of(""), "remote:");
        assert_eq!(xunlei_jwt_sub("invalid"), "");
        assert_eq!(xunlei_device_sign("a").starts_with("div101.a"), true);
        assert_eq!(parse_xunlei_review_url("https://x/y").as_object().unwrap().len(), 0);
        assert_eq!(parse_endpoint_anime_list(&json!({"animes": "bad"}), "d", "D"), Value::Null);
        assert_eq!(parse_endpoint_episodes(&json!({}), "d", "D", ""), Value::Null);
        assert_eq!(format_follow_duration(0), "00:00");
        assert_eq!(sleep_timer_badge(&json!({"active": false}), 0), "");
        assert_eq!(group_line("T", &json!({})), "T：无样本");
        assert_eq!(github_avatar_candidates(""), Vec::<String>::new());
        assert_eq!(xunlei_visible_videos(&[]), Value::Null);
        assert_eq!(ext_of(".gitignore"), "");
        assert_eq!(sanitize_download_filename("   "), "video");
    }
}
