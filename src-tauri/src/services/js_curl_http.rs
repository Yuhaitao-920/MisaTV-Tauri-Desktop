//! JS 蜘蛛 curl HTTP 纯规则与诊断（对齐上游 `lib/services/js_spider/js_curl_http.dart`，ADR 003 阶段 1）。
//!
//! 只做路径决策、argv 构造、响应头/状态码解析、诊断脱敏与失败分类，
//! 不在这里发起真实网络请求；诊断字段仅进入 Rust 侧日志，绝不塞进 JS `__net` 契约。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

static HEADER_SENSITIVE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(authorization|cookie)\s*:\s*[^\r\n]*").unwrap()
});
static URL_IN_TEXT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)https?://[^\s]+").unwrap());

/// 对齐上游 `node_cat_vod.dart::catVodScriptUrl` 的 `.js.md5` 校验后缀剥离。
pub fn cat_vod_script_url(input: &str) -> Option<String> {
    super::v369_production_algorithm_batch_ops::cat_vod_script_url(input)
}

pub const FAILURE_CURL_UNAVAILABLE: &str = "curl_unavailable";
pub const FAILURE_SPAWN_ERROR: &str = "spawn_error";
pub const FAILURE_TIMEOUT: &str = "timeout";
pub const FAILURE_DNS: &str = "dns";
pub const FAILURE_TLS: &str = "tls";
pub const FAILURE_CONNECTION: &str = "connection";
pub const FAILURE_HTTP4XX: &str = "http_4xx";
pub const FAILURE_HTTP5XX: &str = "http_5xx";
pub const FAILURE_EMPTY_BODY: &str = "empty_body";
pub const FAILURE_NONZERO_EXIT: &str = "nonzero_exit";
pub const FAILURE_TEMP_DIR_ERROR: &str = "temp_dir_error";

pub const SOURCE_OVERRIDE: &str = "override";
pub const SOURCE_INJECTED: &str = "injected";
pub const SOURCE_PLATFORM: &str = "platform";
pub const SOURCE_SYSTEM: &str = "system";
pub const SOURCE_KILL_SWITCH: &str = "kill_switch";
pub const SOURCE_UNAVAILABLE: &str = "unavailable";

/// curl 路径决策（对齐 `JsCurlLocator.resolve` 的 1~5 顺序）。
pub fn locate(
    operating_system: &str,
    injected_exe: Option<&str>,
    environment: &std::collections::BTreeMap<String, String>,
    compile_time_define: Option<&str>,
    exists_and_executable: &dyn Fn(&str) -> bool,
) -> Option<(String, &'static str)> {
    let define = compile_time_define.unwrap_or("").trim();
    let env_override = environment.get("MISA_JS_CURL").map(|s| s.trim()).unwrap_or("");
    let override_val = if !define.is_empty() { define } else { env_override };
    if !override_val.is_empty() {
        return if override_val == "0" {
            Some((String::new(), SOURCE_KILL_SWITCH))
        } else {
            Some((override_val.to_string(), SOURCE_OVERRIDE))
        };
    }
    if let Some(injected) = injected_exe.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if exists_and_executable(injected) {
            return Some((injected.to_string(), SOURCE_INJECTED));
        }
    }
    let os = operating_system.to_ascii_lowercase();
    if os == "windows" {
        return Some(("curl.exe".to_string(), SOURCE_PLATFORM));
    }
    if os == "macos" || os == "linux" {
        return Some(("/usr/bin/curl".to_string(), SOURCE_PLATFORM));
    }
    if os == "android" {
        return if exists_and_executable("/system/bin/curl") {
            Some(("/system/bin/curl".to_string(), SOURCE_SYSTEM))
        } else {
            None
        };
    }
    Some(("/usr/bin/curl".to_string(), SOURCE_PLATFORM))
}

/// URL 规范化：交给 `url::Url` 处理中文路径/参数，已存在的 `%XX` 不二次编码。
pub fn normalize_url(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(u) => u.to_string(),
        Err(_) => url.to_string(),
    }
}

/// 日志专用 URL 脱敏：只保留 `scheme://host[:port]/path`，
/// 去掉 userinfo、query 与 fragment；解析失败时退化为字符串级裁剪。
pub fn safe_url(url: &str) -> String {
    if let Ok(u) = url::Url::parse(url) {
        if !u.scheme().is_empty() && !u.host_str().unwrap_or("").is_empty() {
            let host = u.host_str().unwrap_or("");
            let authority = match u.port() {
                Some(p) => format!("{host}:{p}"),
                None => host.to_string(),
            };
            return format!("{}://{authority}{}", u.scheme(), u.path());
        }
    }
    let mut s = url.to_string();
    if let Some(q) = s.find('?') {
        s.truncate(q);
    }
    if let Some(f) = s.find('#') {
        s.truncate(f);
    }
    if let Some(scheme_at) = s.find("://") {
        let authority_start = scheme_at + 3;
        let slash_at = s[authority_start..].find('/').map(|i| i + authority_start);
        let authority_end = slash_at.unwrap_or(s.len());
        if let Some(at) = s[authority_start..authority_end].rfind('@') {
            let idx = authority_start + at;
            s = format!("{}{}", &s[..authority_start], &s[idx + 1..]);
        }
    }
    s
}

/// 统一规划 curl 产物文件名（多 worker 共享临时目录时 token 隔离）。
pub fn artifact_path(temp_dir: &str, kind: &str, file_token: &str, seq: i64, extension: &str) -> String {
    let name = if file_token.is_empty() {
        format!("{kind}{seq}{extension}")
    } else {
        format!("{kind}_{file_token}_{seq}{extension}")
    };
    format!("{}/{}", temp_dir.trim_end_matches('/'), name)
}

/// 纯函数构造 curl argv（与上游 `buildJsCurlCommand` 逐项对齐）。
pub fn build_command(
    request_url: &str,
    temp_dir: &str,
    seq: i64,
    method: &str,
    headers: &std::collections::BTreeMap<String, String>,
    body: &str,
    timeout_ms: i64,
    redirect: bool,
    insecure: bool,
    https_only_redirects: bool,
    ca_bundle: Option<&str>,
    file_token: &str,
) -> Value {
    let head_path = artifact_path(temp_dir, "h", file_token, seq, ".txt");
    let body_path = artifact_path(temp_dir, "b", file_token, seq, ".bin");
    let payload_path = artifact_path(temp_dir, "d", file_token, seq, ".txt");
    let timeout_sec = ((timeout_ms + 999) / 1000).clamp(3, 120);
    let connect_sec = timeout_sec.clamp(3, 20);

    let mut args: Vec<String> = vec![
        "-sS".into(),
        "--connect-timeout".into(),
        connect_sec.to_string(),
        "--max-time".into(),
        timeout_sec.to_string(),
        "-D".into(),
        head_path.clone(),
        "-o".into(),
        body_path.clone(),
        "-w".into(),
        "\n%{http_code}".into(),
    ];
    if redirect {
        args.extend(["-L".into(), "--max-redirs".into(), "8".into()]);
    }
    if https_only_redirects {
        args.extend([
            "--proto".into(),
            "-all,https".into(),
            "--proto-redir".into(),
            "-all,https".into(),
        ]);
    }
    if let Some(ca) = ca_bundle.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        args.extend(["--cacert".into(), ca.to_string()]);
    }
    if insecure {
        args.push("-k".into());
    }
    let m = method.to_ascii_lowercase();
    if m == "post" {
        args.extend(["-X".into(), "POST".into()]);
    } else if m == "head" || m == "header" {
        args.push("--head".into());
    }
    let mut effective = std::collections::BTreeMap::new();
    effective.insert("User-Agent".into(), "okhttp/4.12.0".into());
    effective.insert("Accept".into(), "*/*".into());
    effective.insert("Accept-Language".into(), "zh-CN,zh;q=0.9,en;q=0.8".into());
    for (k, v) in headers {
        effective.insert(k.clone(), v.clone());
    }
    for (k, v) in &effective {
        args.extend(["-H".into(), format!("{k}: {v}")]);
    }
    let planned_payload = if !body.is_empty() && m != "head" && m != "header" {
        args.extend(["--data-binary".into(), format!("@{payload_path}")]);
        Some(payload_path)
    } else {
        None
    };
    args.extend(["--url".into(), request_url.to_string()]);
    json!({
        "arguments": args,
        "requestUrl": request_url,
        "headPath": head_path,
        "bodyPath": body_path,
        "payloadPath": planned_payload,
    })
}

/// 解析 `-D` 头文件：多段（100/302/200）时取最后一个含 `http/` 的块，同名后者覆盖。
pub fn parse_headers(raw: &str) -> std::collections::BTreeMap<String, String> {
    let mut last = "";
    for block in Regex::new(r"\r?\n\r?\n").unwrap().split(raw) {
        if block.trim().is_empty() {
            continue;
        }
        if block.to_ascii_lowercase().contains("http/") {
            last = block;
        }
    }
    let mut out = std::collections::BTreeMap::new();
    for line in Regex::new(r"\r?\n").unwrap().split(last) {
        if let Some(idx) = line.find(':') {
            if idx == 0 {
                continue;
            }
            let key = line[..idx].trim().to_ascii_lowercase();
            let value = line[idx + 1..].trim().to_string();
            if !key.is_empty() {
                out.insert(key, value);
            }
        }
    }
    out
}

/// 从 stdout（`-w '\n%{http_code}'`）解析末尾状态码；无换行尾行时返回 0。
pub fn parse_status_code(stdout: &str) -> i64 {
    match stdout.rfind('\n') {
        Some(idx) => stdout[idx + 1..].trim().parse::<i64>().unwrap_or(0),
        None => 0,
    }
}

/// stderr 诊断脱敏 + 截断（≤500 字符，不记 Cookie/Authorization）。
pub fn sanitize_diagnostic(text: &str) -> String {
    let mut s = text.trim().to_string();
    s = HEADER_SENSITIVE_RE
        .replace_all(&s, |caps: &regex::Captures| {
            format!("{}: ***", &caps[1])
        })
        .to_string();
    s = URL_IN_TEXT_RE
        .replace_all(&s, |caps: &regex::Captures| safe_url(&caps[0]))
        .to_string();
    if s.chars().count() > 500 {
        s = s.chars().take(500).collect();
    }
    s
}

/// 按 curl 退出码 / stderr 关键字做粗粒度失败分类（仅诊断）。
pub fn classify_failure(exit_code: i64, stderr: &str, status: i64, body_empty: bool) -> &'static str {
    let s = stderr.to_ascii_lowercase();
    if exit_code == 28 || s.contains("timeout") || s.contains("timed out") {
        return FAILURE_TIMEOUT;
    }
    if exit_code == 6
        || s.contains("could not resolve")
        || s.contains("resolve host")
        || s.contains("name or service not known")
    {
        return FAILURE_DNS;
    }
    if exit_code == 60 || exit_code == 51 || s.contains("ssl") || s.contains("certificate") {
        return FAILURE_TLS;
    }
    if exit_code == 7
        || s.contains("failed to connect")
        || s.contains("connection refused")
        || s.contains("could not connect")
        || s.contains("connection timed out")
    {
        return FAILURE_CONNECTION;
    }
    if (500..600).contains(&status) {
        return FAILURE_HTTP5XX;
    }
    if (400..500).contains(&status) {
        return FAILURE_HTTP4XX;
    }
    if body_empty && (200..400).contains(&status) {
        return FAILURE_EMPTY_BODY;
    }
    if exit_code != 0 {
        return FAILURE_NONZERO_EXIT;
    }
    FAILURE_EMPTY_BODY
}

/// 对一次 curl 进程结果做编排决策（不含实际进程执行）。
pub fn evaluate_response(q: &Value) -> Value {
    let exit_code = q.get("exitCode").and_then(Value::as_i64).unwrap_or(-1);
    let stdout = q.get("stdout").and_then(Value::as_str).unwrap_or("");
    let stderr = q.get("stderr").and_then(Value::as_str).unwrap_or("");
    let body_len = q.get("bodyLen").and_then(Value::as_u64).unwrap_or(0);
    let method = q.get("method").and_then(Value::as_str).unwrap_or("get");
    let status = parse_status_code(stdout);
    let body_empty = body_len == 0;
    let allow_insecure_fallback = q
        .get("allowInsecureFallback")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let ssl_failed = exit_code != 0 && (stderr.contains("SSL") || stderr.contains("certificate"));
    let insecure_fallback_used = ssl_failed && allow_insecure_fallback;
    let insecure_fallback_blocked = ssl_failed && !allow_insecure_fallback;

    let mut failure_kind: Option<&'static str> = None;
    if exit_code != 0 || status == 0 || status >= 400 {
        failure_kind = Some(classify_failure(
            if insecure_fallback_used { 0 } else { exit_code },
            if insecure_fallback_used { "" } else { stderr },
            status,
            body_empty,
        ));
    } else if body_empty && !matches!(method.to_ascii_lowercase().as_str(), "head" | "header") {
        failure_kind = Some(FAILURE_EMPTY_BODY);
    }
    json!({
        "status": status,
        "headers": Value::Object(q.get("headers").and_then(Value::as_object).cloned().unwrap_or_default().into_iter().filter(|(k, _)| k != "cookie" && k != "authorization").collect()),
        "failureKind": failure_kind,
        "stderrTail": sanitize_diagnostic(stderr),
        "insecureFallbackUsed": insecure_fallback_used,
        "insecureFallbackBlocked": insecure_fallback_blocked,
        "exitCode": exit_code,
        "transportFailed": exit_code != 0 || status == 0,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "locate" => {
            let mut env = std::collections::BTreeMap::new();
            if let Some(map) = q.get("environment").and_then(Value::as_object) {
                for (k, v) in map {
                    if let Some(s) = v.as_str() {
                        env.insert(k.clone(), s.to_string());
                    }
                }
            }
            let injected = q.get("injectedExe").and_then(Value::as_str);
            let define = q.get("compileTimeDefine").and_then(Value::as_str);
            let exists = |_: &str| q.get("injectedExists").and_then(Value::as_bool).unwrap_or(true);
            match locate(
                q.get("os").and_then(Value::as_str).unwrap_or("windows"),
                injected,
                &env,
                define,
                &exists,
            ) {
                Some((executable, source)) => json!({
                    "executable": executable,
                    "source": source,
                    "isDisabled": executable.is_empty(),
                }),
                None => json!({
                    "executable": "",
                    "source": SOURCE_UNAVAILABLE,
                    "isDisabled": true,
                }),
            }
        }
        "command" => {
            let mut headers = std::collections::BTreeMap::new();
            if let Some(map) = q.get("headers").and_then(Value::as_object) {
                for (k, v) in map {
                    if let Some(s) = v.as_str() {
                        headers.insert(k.clone(), s.to_string());
                    }
                }
            }
            let url = q.get("requestUrl").and_then(Value::as_str).unwrap_or("");
            let normalized = normalize_url(url);
            build_command(
                &normalized,
                q.get("tempDirPath").and_then(Value::as_str).unwrap_or("."),
                q.get("seq").and_then(Value::as_i64).unwrap_or(1),
                q.get("method").and_then(Value::as_str).unwrap_or("get"),
                &headers,
                q.get("body").and_then(Value::as_str).unwrap_or(""),
                q.get("timeoutMs").and_then(Value::as_i64).unwrap_or(15000),
                q.get("redirect").and_then(Value::as_bool).unwrap_or(true),
                q.get("insecure").and_then(Value::as_bool).unwrap_or(false),
                q.get("httpsOnlyRedirects").and_then(Value::as_bool).unwrap_or(false),
                q.get("caBundle").and_then(Value::as_str),
                q.get("fileToken").and_then(Value::as_str).unwrap_or(""),
            )
        }
        "headers" => json!(parse_headers(q.get("raw").and_then(Value::as_str).unwrap_or(""))),
        "status" => json!(parse_status_code(q.get("stdout").and_then(Value::as_str).unwrap_or(""))),
        "diagnostic" => json!(sanitize_diagnostic(q.get("text").and_then(Value::as_str).unwrap_or(""))),
        "classify" => json!(classify_failure(
            q.get("exitCode").and_then(Value::as_i64).unwrap_or(-1),
            q.get("stderr").and_then(Value::as_str).unwrap_or(""),
            q.get("status").and_then(Value::as_i64).unwrap_or(0),
            q.get("bodyEmpty").and_then(Value::as_bool).unwrap_or(true),
        )),
        "safeUrl" => json!(safe_url(q.get("url").and_then(Value::as_str).unwrap_or(""))),
        "response" => evaluate_response(q),
        _ => json!({"error": "unknown js_curl_http action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locate_order_and_kill_switch() {
        let mut env = std::collections::BTreeMap::new();
        env.insert("MISA_JS_CURL".into(), "0".into());
        assert_eq!(locate("windows", None, &env, None, &|_| true), Some((String::new(), SOURCE_KILL_SWITCH)));
        env.clear();
        assert_eq!(locate("windows", None, &env, None, &|_| true), Some(("curl.exe".into(), SOURCE_PLATFORM)));
        assert_eq!(locate("android", Some("/system/bin/curl"), &env, None, &|_| false), None);
        assert_eq!(locate("android", None, &env, None, &|_| true), Some(("/system/bin/curl".into(), SOURCE_SYSTEM)));
    }

    #[test]
    fn safe_url_strips_userinfo_and_query() {
        assert_eq!(safe_url("https://u:p@example.com/a?token=abc#x"), "https://example.com/a");
        assert_eq!(safe_url("https://example.com:8443/a?x=1"), "https://example.com:8443/a");
    }

    #[test]
    fn command_invariants() {
        let headers = std::collections::BTreeMap::new();
        let c = build_command("https://e.com/a", "/tmp", 1, "post", &headers, "hi", 2500, true, false, true, None, "tok");
        let args = c["arguments"].as_array().unwrap();
        assert!(args.iter().any(|v| v.as_str() == Some("--proto-redir")));
        assert!(args.iter().any(|v| v.as_str() == Some("-all,https")));
        assert!(args.iter().any(|v| v.as_str() == Some("--data-binary")));
        assert_eq!(c["payloadPath"], "/tmp/d_tok_1.txt");
    }

    #[test]
    fn parse_headers_and_status() {
        let raw = "HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nX-A: 1\r\nX-A: 2\r\n\r\n";
        let h = parse_headers(raw);
        assert_eq!(h["x-a"], "2");
        assert_eq!(parse_status_code("body\n200"), 200);
        assert_eq!(parse_status_code("200"), 0);
    }

    #[test]
    fn diagnostic_and_classify() {
        let d = sanitize_diagnostic("curl: (60) Authorization: Bearer secret https://e.com/a?token=xyz");
        assert!(!d.contains("secret"));
        assert!(!d.contains("token=xyz"));
        assert_eq!(classify_failure(28, "", 0, true), FAILURE_TIMEOUT);
        assert_eq!(classify_failure(60, "", 0, true), FAILURE_TLS);
        assert_eq!(classify_failure(0, "", 404, true), FAILURE_HTTP4XX);
    }
}
