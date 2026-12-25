//! 对齐上游 `services/jar_spider/spider_host.dart`、`jar_spider.dart`、`dex_big_string.dart`、
//! `services/js_spider/js_curl_http.dart`、`node_cat_vod.dart`。
//! 平台专属不移植项（见排除清单）：`runKniephosTv`（Flutter 应用入口）、
//! `jsSpiderWorkerMain`（Dart isolate 入口）、`androidCurlCaFilePath` /
//! `androidCurlTempDirPath` / `ensureAndroidCurlRuntime` / `resetAndroidCurlRuntimeCache` /
//! `resolveAndroidCurlExe`（Android 专属 curl 运行时）。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn obj(v: &Value, key: &str) -> Value {
    v.get(key).cloned().unwrap_or_else(|| json!({}))
}

/// 对齐 `hostProxyPortOf`：从 `[host-proxy] listening port=<port>` 行提取端口。
pub fn host_proxy_port_of(line: &str) -> Option<i64> {
    const MARKER: &str = "[host-proxy] listening port=";
    let at = line.find(MARKER)?;
    let tail = &line[at + MARKER.len()..];
    let digits: String = tail.chars().skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<i64>().ok()
}

/// 对齐 `rewriteLocalProxy`：只接管本机 9978 / -1 / 0 的 `/proxy` 路由，
/// 壳自己的 `/chunk` 等路径保持原样；同端口 `/proxy/<n>` 归一为 `/proxy`。
pub fn rewrite_local_proxy(url: &str, proxy_port: i64) -> String {
    if proxy_port <= 0 || url.is_empty() {
        return url.to_string();
    }
    static RE: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
        regex::Regex::new(r"^(https?://(?:127\.0\.0\.1|localhost)):(-?\d+)(/proxy/\d+|/proxy)?").unwrap()
    });
    let Some(caps) = RE.captures(url) else { return url.to_string() };
    let port = caps.get(2).and_then(|m| m.as_str().parse::<i64>().ok()).unwrap_or(0);
    let tail_all = &url[caps.get(0).unwrap().end()..];
    if port == proxy_port {
        let route = caps.get(3).map(|m| m.as_str()).unwrap_or("");
        return if route.starts_with("/proxy/") {
            format!("http://127.0.0.1:{proxy_port}/proxy{tail_all}")
        } else {
            url.to_string()
        };
    }
    if port != 9978 && port > 0 {
        return url.to_string();
    }
    let Some(route) = caps.get(3) else { return url.to_string() };
    if route.as_str() != "/proxy" && !route.as_str().starts_with("/proxy/") {
        return url.to_string();
    }
    format!("http://127.0.0.1:{proxy_port}/proxy{tail_all}")
}

/// 对齐 `pickPlayUrl`：壳返回的 JSON 支持 `url` 为字符串或数组。
pub fn pick_play_url(raw_json: &str) -> String {
    match serde_json::from_str::<Value>(raw_json) {
        Ok(Value::Object(map)) => match map.get("url") {
            Some(Value::Array(items)) => items.iter()
                .map(|x| match x { Value::String(t) => t.as_str(), Value::Null => "", other => other.as_str().unwrap_or("") })
                .map(str::trim).find(|t| !t.is_empty()).unwrap_or("").to_string(),
            Some(Value::String(t)) => t.trim().to_string(),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

/// 对齐 `driveShareKey`：`provider|<id 截断 96 字符>`。
pub fn drive_share_key(provider: &str, id: &str) -> String {
    let t = id.trim();
    let cut: String = t.chars().take(96).collect();
    format!("{provider}|{cut}")
}

/// 对齐 `setSpiderPlaybackDialogPresenter` 的纯状态契约（presenter 在 Rust 侧以选项状态表达）。
pub fn set_spider_playback_dialog_presenter(state: &Value, presenter: &Value) -> Value {
    let mut next = state.clone();
    if !next.is_object() {
        next = json!({});
    }
    next.as_object_mut().unwrap().insert("spiderPlaybackDialogPresenter".into(), presenter.clone());
    next
}

/// 对齐 `catVodScriptUrl`：只接受 `.js.md5` 的 http(s) 地址并去掉末尾 4 字符。
pub fn cat_vod_script_url(input: &str) -> Option<String> {
    let text = input.trim();
    let uri = url::Url::parse(text).ok()?;
    if !matches!(uri.scheme(), "http" | "https") || uri.host_str().unwrap_or("").is_empty()
        || !uri.path().to_lowercase().ends_with(".js.md5")
    {
        return None;
    }
    let cut = text.find(['?', '#']).unwrap_or(text.len());
    if cut < 4 {
        return None;
    }
    Some(format!("{}{}", &text[..cut - 4], &text[cut..]))
}

/// 对齐 `normalizeJsCurlUrl`。
pub fn normalize_js_curl_url(url_text: &str) -> String {
    url::Url::parse(url_text).map(|u| u.to_string()).unwrap_or_else(|_| url_text.to_string())
}

/// 对齐 `jsCurlSafeUrl`：只保留 scheme://host[:port]/path，脱敏 userinfo/query/fragment。
pub fn js_curl_safe_url(url_text: &str) -> String {
    if let Ok(uri) = url::Url::parse(url_text) {
        if !uri.scheme().is_empty() && !uri.host_str().unwrap_or("").is_empty() {
            let authority = match uri.port() {
                Some(p) => format!("{}:{p}", uri.host_str().unwrap_or("")),
                None => uri.host_str().unwrap_or("").to_string(),
            };
            return format!("{}://{}{}", uri.scheme(), authority, uri.path());
        }
    }
    let mut s = url_text.to_string();
    if let Some(at) = s.find('?') { s.truncate(at); }
    if let Some(at) = s.find('#') { s.truncate(at); }
    if let Some(scheme_at) = s.find("://") {
        let authority_start = scheme_at + 3;
        let slash_at = s[authority_start..].find('/').map(|p| authority_start + p).unwrap_or(s.len());
        if let Some(at) = s[authority_start..slash_at].rfind('@') {
            let abs = authority_start + at;
            s = format!("{}{}", &s[..authority_start], &s[abs + 1..]);
        }
    }
    s
}

/// 对齐 `jsCurlArtifactPath`。
pub fn js_curl_artifact_path(temp_dir: &str, kind: &str, file_token: &str, seq: i64, extension: &str) -> String {
    let name = if file_token.is_empty() {
        format!("{kind}{seq}{extension}")
    } else {
        format!("{kind}_{file_token}_{seq}{extension}")
    };
    let dir = temp_dir.trim_end_matches(['/', '\\']);
    if dir.is_empty() { name } else { format!("{dir}/{name}") }
}

/// 对齐 `parseJsCurlStatusCode`：取 stdout 末行十进制状态码。
pub fn parse_js_curl_status_code(stdout_bytes: &[u8]) -> i64 {
    let out = String::from_utf8_lossy(stdout_bytes);
    match out.rfind('\n') {
        Some(idx) => out[idx + 1..].trim().parse::<i64>().unwrap_or(0),
        None => 0,
    }
}

/// 对齐 `summarizeJsCurlSpawnError`：脱敏 + 截断至 500 字符，不记 Cookie/Authorization。
pub fn summarize_js_curl_spawn_error(error: &str, executable: Option<&str>) -> String {
    let exe = executable.unwrap_or("");
    let exe_name = exe.rsplit(['/', '\\']).next().unwrap_or("-");
    let raw = if error.starts_with("ProcessException: ") {
        format!("ProcessException: {} (exe={exe_name})", &error["ProcessException: ".len()..])
    } else {
        format!("Exception: {error}")
    };
    let mut sanitized = raw;
    for secret_key in ["Cookie", "cookie", "Authorization", "authorization", "token=", "stoken="] {
        if let Some(pos) = sanitized.find(secret_key) {
            let end = sanitized[pos..].find([' ', ',', ';', '\n']).map(|p| pos + p).unwrap_or(sanitized.len());
            sanitized.replace_range(pos..end, "[REDACTED]");
        }
    }
    let chars: Vec<char> = format!("进程启动失败 {sanitized}").chars().collect();
    if chars.len() > 500 { chars[..500].iter().collect() } else { chars.into_iter().collect() }
}

/// 对齐 `classifyJsCurlFailure` 的失败分类优先级。
pub fn classify_js_curl_failure(exit_code: i64, stderr: &str, status: i64, body_empty: bool) -> &'static str {
    let s = stderr.to_lowercase();
    if exit_code == 28 || s.contains("timeout") || s.contains("timed out") || s.contains("operation timed out") {
        return "timeout";
    }
    if exit_code == 6 || s.contains("could not resolve") || s.contains("resolve host")
        || s.contains("name or service not known") || s.contains("could not resolve host") {
        return "dns";
    }
    if exit_code == 60 || exit_code == 51 || s.contains("ssl") || s.contains("certificate") {
        return "tls";
    }
    if exit_code == 7 || s.contains("failed to connect") || s.contains("connection refused")
        || s.contains("could not connect") || s.contains("connection timed out") {
        return "connection";
    }
    if (500..600).contains(&status) { return "http_5xx"; }
    if (400..500).contains(&status) { return "http_4xx"; }
    if body_empty && (200..400).contains(&status) { return "empty_body"; }
    if exit_code != 0 { return "nonzero_exit"; }
    "empty_body"
}

/// 对齐 `jsCurlDefaultExists`：路径存在性判定（不抛异常）。
pub fn js_curl_default_exists(path: &str) -> bool {
    !path.is_empty() && std::path::Path::new(path).exists()
}

/// 对齐 `_readUleb`：返回 (值, 下一偏移, 宽度)。
pub fn read_uleb_for_test(b: &[u8], at: usize) -> Option<(u64, usize, usize)> {
    let mut result: u64 = 0;
    let mut shift = 0u32;
    let mut o = at;
    loop {
        if o >= b.len() || shift > 28 { return None; }
        let byte = b[o];
        o += 1;
        result |= ((byte & 0x7f) as u64) << shift;
        if byte & 0x80 == 0 { break; }
        shift += 7;
    }
    Some((result, o, o - at))
}

/// 对齐 `_writeUlebPadded`：按固定宽度写 uleb128（允许非最短形式以保持 item 长度）。
pub fn write_uleb_padded_for_test(b: &mut [u8], at: usize, width: usize, value: u64) {
    let mut v = value;
    for idx in 0..width {
        let mut byte = (v & 0x7f) as u8;
        v >>= 7;
        if idx != width - 1 { byte |= 0x80; }
        if at + idx < b.len() { b[at + idx] = byte; }
    }
}

/// 对齐 `_decodeMutf8`：BMP 外字符按两个 UTF-16 码元还原，非法字节跳过。
pub fn decode_mutf8_for_test(b: &[u8], start: usize, end: usize) -> String {
    let end = end.min(b.len());
    let mut units: Vec<u16> = Vec::new();
    let mut i = start.min(end);
    while i < end {
        let c = b[i];
        if c < 0x80 {
            units.push(c as u16);
            i += 1;
        } else if (c & 0xe0) == 0xc0 && i + 1 < end {
            units.push((((c & 0x1f) as u16) << 6) | ((b[i + 1] & 0x3f) as u16));
            i += 2;
        } else if (c & 0xf0) == 0xe0 && i + 2 < end {
            units.push((((c & 0x0f) as u16) << 12)
                | (((b[i + 1] & 0x3f) as u16) << 6)
                | ((b[i + 2] & 0x3f) as u16));
            i += 3;
        } else {
            units.push(0xfffd);
            i += 1;
        }
    }
    String::from_utf16_lossy(&units)
}

/// 对齐 `_adler32`：每 5552 字节取模，避免溢出。
pub fn adler32_for_test(b: &[u8], start: usize, end: usize) -> u32 {
    const MOD: u32 = 65521;
    let end = end.min(b.len());
    let mut a: u32 = 1;
    let mut sum: u32 = 0;
    let mut i = start.min(end);
    while i < end {
        let chunk = (end - i).min(5552);
        for k in 0..chunk {
            a += b[i + k] as u32;
            sum += a;
        }
        a %= MOD;
        sum %= MOD;
        i += chunk;
    }
    ((sum << 16) | a) & 0xffff_ffff
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "hostProxyPortOf" => json!({"port": host_proxy_port_of(s(q, "line"))}),
        "rewriteLocalProxy" => json!({"url": rewrite_local_proxy(s(q, "url"), i(q, "proxyPort"))}),
        "pickPlayUrl" => json!({"url": pick_play_url(s(q, "rawJson"))}),
        "driveShareKey" => json!({"key": drive_share_key(s(q, "provider"), s(q, "id"))}),
        "setSpiderPlaybackDialogPresenter" => json!(set_spider_playback_dialog_presenter(&obj(q, "state"), &q.get("presenter").cloned().unwrap_or(Value::Null))),
        "catVodScriptUrl" => json!({"url": cat_vod_script_url(s(q, "input"))}),
        "normalizeJsCurlUrl" => json!({"url": normalize_js_curl_url(s(q, "url"))}),
        "jsCurlSafeUrl" => json!({"url": js_curl_safe_url(s(q, "url"))}),
        "jsCurlArtifactPath" => json!({"path": js_curl_artifact_path(s(q, "tempDirPath"), s(q, "kind"), s(q, "fileToken"), i(q, "seq"), s(q, "extension"))}),
        "parseJsCurlStatusCode" => json!({"status": parse_js_curl_status_code(&q.get("stdoutBytes").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect::<Vec<u8>>()).unwrap_or_default())}),
        "summarizeJsCurlSpawnError" => json!({"text": summarize_js_curl_spawn_error(s(q, "error"), q.get("executable").and_then(Value::as_str))}),
        "classifyJsCurlFailure" => json!({"kind": classify_js_curl_failure(i(q, "exitCode"), s(q, "stderr"), i(q, "status"), b(q, "bodyEmpty"))}),
        "jsCurlDefaultExists" => json!({"exists": js_curl_default_exists(s(q, "path"))}),
        "readUlebForTest" => {
            let bytes = q.get("bytes").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect::<Vec<u8>>()).unwrap_or_default();
            json!(read_uleb_for_test(&bytes, i(q, "at").max(0) as usize).map(|(v, next, width)| json!({"value": v, "next": next, "width": width})))
        }
        "writeUlebPaddedForTest" => {
            let mut bytes = q.get("bytes").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect::<Vec<u8>>()).unwrap_or_default();
            write_uleb_padded_for_test(&mut bytes, i(q, "at").max(0) as usize, i(q, "width").max(0) as usize, i(q, "value").max(0) as u64);
            json!({"bytes": bytes})
        }
        "decodeMutf8ForTest" => {
            let bytes = q.get("bytes").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect::<Vec<u8>>()).unwrap_or_default();
            json!({"text": decode_mutf8_for_test(&bytes, i(q, "start").max(0) as usize, i(q, "end").max(0) as usize)})
        }
        "adler32ForTest" => {
            let bytes = q.get("bytes").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect::<Vec<u8>>()).unwrap_or_default();
            json!({"checksum": adler32_for_test(&bytes, i(q, "start").max(0) as usize, i(q, "end").max(0) as usize)})
        }
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_proxy_and_pick_play_url() {
        assert_eq!(host_proxy_port_of("[host-proxy] listening port=9978"), Some(9978));
        assert_eq!(host_proxy_port_of("no port here"), None);
        assert_eq!(rewrite_local_proxy("http://127.0.0.1:9978/proxy?do=py", 12345),
                   "http://127.0.0.1:12345/proxy?do=py");
        assert_eq!(rewrite_local_proxy("http://127.0.0.1:-1/proxy?do=py", 12345),
                   "http://127.0.0.1:12345/proxy?do=py");
        assert_eq!(rewrite_local_proxy("http://127.0.0.1:9978/chunk/1", 12345),
                   "http://127.0.0.1:9978/chunk/1");
        assert_eq!(pick_play_url(r#"{"url":["", "https://a/1.m3u8"]}"#), "https://a/1.m3u8");
        assert_eq!(drive_share_key("quark", &"x".repeat(120)).len(), "quark|".len() + 96);
    }

    #[test]
    fn curl_safe_url_and_failure_classification() {
        assert_eq!(js_curl_safe_url("https://user:pass@a.com:8443/p?token=secret#frag"),
                   "https://a.com:8443/p");
        assert_eq!(js_curl_safe_url("https://user:pass@a.com/p?x=1"), "https://a.com/p");
        assert_eq!(normalize_js_curl_url("https://a.com"), "https://a.com/");
        assert_eq!(js_curl_artifact_path("/tmp", "d", "tok", 2, ".txt"), "/tmp/d_tok_2.txt");
        assert_eq!(parse_js_curl_status_code(b"body\n200"), 200);
        assert_eq!(classify_js_curl_failure(28, "", 0, true), "timeout");
        assert_eq!(classify_js_curl_failure(6, "", 0, true), "dns");
        assert_eq!(classify_js_curl_failure(0, "SSL cert", 0, true), "tls");
        assert_eq!(classify_js_curl_failure(0, "", 503, false), "http_5xx");
        assert_eq!(classify_js_curl_failure(0, "", 200, true), "empty_body");
        assert_eq!(cat_vod_script_url("https://a.com/x.js.md5?t=1"), Some("https://a.com/x.js?t=1".into()));
        assert_eq!(cat_vod_script_url("https://a.com/x.js"), None);
        assert!(!summarize_js_curl_spawn_error("ProcessException: Cookie=abc", Some("/bin/curl.exe")).contains("abc"));
    }

    #[test]
    fn dex_big_string_primitives() {
        let mut buf = vec![0u8; 8];
        write_uleb_padded_for_test(&mut buf, 0, 3, 300);
        assert_eq!(read_uleb_for_test(&buf, 0), Some((300, 3, 3)));
        assert_eq!(decode_mutf8_for_test(&[b'a', 0xc3, 0xa9], 0, 3), "aé");
        assert_eq!(adler32_for_test(b"Wikipedia", 0, 9), 0x11e60398);
    }
}
