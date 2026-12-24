//! 百度网盘「免转存」原生分享解析与目录列举。
//! 对齐上游 `lib/services/drive/baidu_native.dart` 的真实网络协议：
//!
//! - `GET  /share/init?surl=<去首位1>` → HTML（含 13 位 `t`）
//! - `POST /share/verify?surl=&t=&…` → errno 0 + `Set-Cookie: BDCLND`
//! - `GET  /s/<short>` → HTML（`shareid` / `share_uk` / 根条目）
//! - `GET  /share/list?shareid&uk&fid&sekey&time&rand` → 签名 dlink
//!
//! 两个协议坑不可回退：`surl` 去掉首位 `1`；`t` 必须来自 `/share/init`。
//! dlink 防盗链按 UA 判定，播放必须带网盘客户端 UA；Range 预探测必须手动跟随
//! 重定向并在跨源时剥离 Cookie，否则会丢掉 UA 返回 403。
//! 本模块不转存、不建目录、不删文件、不轮询任务。

use std::collections::BTreeMap;
use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};

use super::baidu_native as rules;
use super::baidu_share_rules::baidu_errno_text;
use super::drive_cookie_merge::{merge_set_cookies, sanitize_cookie};

const REF: &str = "https://pan.baidu.com/";
const REF_DISK: &str = "https://pan.baidu.com/disk/main";
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
(KHTML, like Gecko) Chrome/126.0.6478.61 Safari/537.36";
const DL_UA: &str = "netdisk;P2SP;3.0.0;windows;;;";
const SHARE_DEVICE: &str = "73CED981D0F186D12BC18CAE1684FFD5|VSRCQTF6W";
const SHARE_USER_API: &str = "https://mbd.baidu.com/userx/v1/info/get\
?appname=baiduboxapp&fields=%5B%22bg_image%22,%22member%22,%22uid%22,\
%22avatar%22,%22avatar_member%22%5D&lang=zh-cn";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BaiduLink {
    pub ok: bool,
    pub url: String,
    pub headers: BTreeMap<String, String>,
    pub message: String,
}

impl BaiduLink {
    pub fn failed(msg: impl Into<String>) -> Self {
        Self { ok: false, message: msg.into(), ..Self::default() }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct BaiduSharedFile {
    pub share_id: String,
    pub uk: String,
    pub sekey: String,
    pub fsid: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct BaiduShareRef {
    pub short: String,
    pub pwd: String,
}

#[derive(Debug, Clone)]
struct BaiduSession {
    cookie: String,
}

#[derive(Debug, Clone)]
struct HttpResult {
    status: u16,
    text: String,
    json: Value,
    set_cookies: Vec<String>,
}

fn chain() -> &'static tokio::sync::Mutex<()> {
    static CHAIN: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    CHAIN.get_or_init(|| tokio::sync::Mutex::new(()))
}

fn http() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(25))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())
}

/// 手动跟随重定向所需的「不自动跳转」客户端（本工程 reqwest 未开 `redirect` feature，
/// 不能调用 `RequestBuilder::redirect`，只能在 ClientBuilder 上设置 Policy::none）。
fn http_no_redirect() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::none())
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("static baidu regex")
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_http_url(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    low.starts_with("https://") || low.starts_with("http://")
}

fn int_or_none(v: Option<&Value>) -> Option<i64> {
    match v {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn str_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

/// 百分号编码 sekey（用于 `BDCLND` Cookie），与 Dart `Uri.encodeComponent` 对齐。
pub fn encoded_sekey(sekey: &str) -> String {
    let mut out = String::with_capacity(sekey.len());
    for b in sekey.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// 分享签名接口要求原始 sekey（不要 Cookie 编码）。
pub fn raw_sekey(cookie: &str) -> String {
    let v = rules::cookie_value_of(cookie, "BDCLND");
    percent_encoding::percent_decode_str(&v).decode_utf8_lossy().into_owned()
}

/// 解析 CAT 系壳 `shareId ++ uk ++ fs_id ++ name ++ seKey`。
/// 只切前 4 个 `++`：seKey 是 base64 且文件名可能含 `++`。
pub fn extract_baidu_plus(text: &str) -> Option<BaiduSharedFile> {
    let trimmed = text.trim();
    if trimmed.len() < 20 || is_http_url(trimmed) || !trimmed.contains("++") {
        return None;
    }
    let mut cut = Vec::with_capacity(4);
    let mut from = 0usize;
    for _ in 0..4 {
        let at = trimmed[from..].find("++")? + from;
        cut.push(trimmed[from..at].trim().to_string());
        from = at + 2;
    }
    let mut sekey = trimmed[from..].trim().to_string();
    if sekey.ends_with('…') || sekey.ends_with("...") {
        sekey = sekey.trim_end_matches("...").trim_end_matches('…').trim().to_string();
    }
    let share_id = cut[0].clone();
    let uk = cut[1].clone();
    let fsid = cut[2].clone();
    let name = cut[3].clone();
    if !digits(&share_id) || !digits(&uk) || !digits(&fsid) || sekey.is_empty() {
        return None;
    }
    Some(BaiduSharedFile { share_id, uk, sekey, fsid, name })
}

/// 从描述符 / JSON / `++` 串提取分享者文件凭据。
pub fn extract_baidu_shared_file(text: &str) -> Option<BaiduSharedFile> {
    if let Some(plus) = extract_baidu_plus(text) {
        return Some(plus);
    }
    if let Ok(root) = serde_json::from_str::<Value>(text.trim()) {
        if let Some(obj) = root.as_object() {
            let get = |keys: &[&str]| -> String {
                for k in keys {
                    if let Some(v) = obj.get(*k) {
                        let s = str_of(Some(v));
                        if !s.is_empty() { return s; }
                    }
                }
                String::new()
            };
            let share_id = get(&["share_id", "shareId"]);
            let uk = get(&["uk"]);
            let fsid = get(&["fs_id", "fileId", "fsid"]);
            let sekey = get(&["seKey", "sekey", "randsk", "bdclnd"]);
            let is_dir = obj.get("isdir").map(|v| str_of(Some(v)) == "1").unwrap_or(false);
            if !is_dir && digits(&share_id) && digits(&uk) && digits(&fsid) && !sekey.is_empty() {
                return Some(BaiduSharedFile {
                    share_id,
                    uk,
                    sekey,
                    fsid,
                    name: rules::extract_baidu_inner_name(text),
                });
            }
        }
    }
    None
}

/// 从分享链接 / 代理地址 / 播放描述中提取短 id 与提取码。
pub fn extract_baidu_share(text: &str) -> Option<BaiduShareRef> {
    let share_re = re(r"(?:pan|yun)\.baidu\.com/s/([0-9a-zA-Z_-]+)");
    let init_re = re(r#"/share/init\?[^"'\s]*?surl=([0-9a-zA-Z_-]+)"#);
    let json_re = re(r#""surl"\s*:\s*"([0-9a-zA-Z_-]{8,})""#);
    let pwd_re = re(r"[?&](?:pwd|password|passcode)=([0-9a-zA-Z]{4})");
    let candidates: Vec<String> = share_text_candidates(text);
    for c in &candidates {
        let short = share_re
            .captures(c)
            .and_then(|m| m.get(1))
            .or_else(|| init_re.captures(c).and_then(|m| m.get(1)))
            .or_else(|| json_re.captures(c).and_then(|m| m.get(1)))
            .map(|m| m.as_str().to_string());
        if let Some(short) = short {
            return Some(BaiduShareRef {
                short,
                pwd: pwd_re.captures(c).map(|m| m[1].to_string()).unwrap_or_default(),
            });
        }
    }
    None
}

fn share_text_candidates(text: &str) -> Vec<String> {
    let mut out = vec![text.trim().to_string()];
    let unescaped = text.replace("\\u0026", "&").replace("\\/", "/").replace("\\\"", "\"");
    if unescaped != text {
        out.push(unescaped);
    }
    out
}

/// 从 `/share/init` HTML 取 13 位 `t`（自造值恒定 errno 105）。
pub fn extract_share_t(html: &str) -> Option<String> {
    for pat in [
        r#""t"\s*:\s*(\d{13})"#,
        r#"\bt\s*[:=]\s*"?(\d{13})"#,
        r#"locals\.set\(['"]servertime['"],\s*(\d{13})"#,
    ] {
        if let Some(c) = re(pat).captures(html) {
            return Some(c[1].to_string());
        }
    }
    None
}

pub fn extract_share_id_uk(html: &str) -> (String, String) {
    let id = re(r#""shareid"\s*:\s*(\d+)"#)
        .captures(html)
        .map(|c| c[1].to_string())
        .unwrap_or_default();
    let uk = re(r#""share_uk"\s*:\s*"?(\d+)"#)
        .captures(html)
        .or_else(|| re(r#""uk"\s*:\s*"?(\d+)"#).captures(html))
        .map(|c| c[1].to_string())
        .unwrap_or_default();
    (id, uk)
}

/// 解析 `/share/list` 返回的一页目录。
pub fn parse_baidu_share_page(data: &Value, page: usize) -> Result<Value, String> {
    let errno = int_or_none(data.get("errno"));
    let list = data.get("list").and_then(Value::as_array);
    if errno != Some(0) || list.is_none() {
        return Err(match errno {
            None | Some(0) => "百度分享目录不可用，请在官方页面确认访问权限".into(),
            Some(e) => format!("{}（errno={e}）", baidu_errno_text(e)),
        });
    }
    let list = list.unwrap();
    let mut nodes = Vec::new();
    for f in list.iter().filter_map(Value::as_object) {
        let is_dir = str_of(f.get("isdir")) == "1";
        let name = str_of(f.get("server_filename"));
        let fid = str_of(f.get(if is_dir { "path" } else { "fs_id" }));
        nodes.push(json!({
            "fid": fid,
            "name": name,
            "isDirectory": is_dir,
            "size": int_or_none(f.get("size")).unwrap_or(0),
            "video": str_of(f.get("category")) == "1",
        }));
    }
    Ok(json!({
        "nodes": nodes,
        "title": str_of(data.get("title")),
        "next": if list.len() >= 100 { (page + 1).to_string() } else { String::new() },
    }))
}

/// 按集名从分享根条目精确 / 唯一命中；拿不准就拒绝，绝不默认播首集。
pub fn pick_root_item(items: &[Value], episode_name: &str) -> (Option<Value>, String) {
    if items.is_empty() {
        return (None, "分享内没有可播文件".into());
    }
    let wanted = episode_name.trim();
    let videos: Vec<&Value> = items
        .iter()
        .filter(|it| it.get("isdir").and_then(Value::as_bool) != Some(true))
        .filter(|it| {
            let name = it.get("name").and_then(Value::as_str).unwrap_or("");
            let low = name.to_ascii_lowercase();
            low.ends_with(".mkv") || low.ends_with(".mp4") || low.ends_with(".ts")
                || low.ends_with(".avi") || low.ends_with(".rmvb") || low.ends_with(".flv")
                || low.ends_with(".mov") || low.ends_with(".wmv") || low.ends_with(".m4v")
                || low.ends_with(".webm")
        })
        .collect();
    if videos.is_empty() {
        return (None, "分享内没有可播视频文件".into());
    }
    if wanted.is_empty() {
        if videos.len() == 1 {
            return (Some(videos[0].clone()), String::new());
        }
        return (None, format!("分享内有多达 {} 个视频，请指定集名", videos.len()));
    }
    let stem = |s: &str| -> String {
        let low = s.to_ascii_lowercase();
        let cut = low.rfind('.').unwrap_or(low.len());
        low[..cut].to_string()
    };
    let target = stem(wanted);
    let mut exact: Vec<&Value> = videos
        .iter()
        .copied()
        .filter(|it| {
            let name = it.get("name").and_then(Value::as_str).unwrap_or("");
            stem(name) == target || name == wanted
        })
        .collect();
    if exact.is_empty() {
        exact = videos
            .iter()
            .copied()
            .filter(|it| {
                let name = it.get("name").and_then(Value::as_str).unwrap_or("");
                stem(name).contains(&target) || target.contains(&stem(name))
            })
            .collect();
    }
    if exact.len() == 1 {
        return (Some(exact[0].clone()), String::new());
    }
    if exact.len() > 1 {
        return (None, format!("集名「{wanted}」命中多个文件，请确认具体集名"));
    }
    (None, format!("分享内未找到集名「{wanted}」对应的视频"))
}

async fn session_request(
    client: &reqwest::Client,
    session: &mut BaiduSession,
    url: &str,
    method: &str,
    body: Option<&str>,
    referer: &str,
) -> Result<HttpResult, String> {
    let mut req = if method.eq_ignore_ascii_case("POST") {
        client.post(url)
    } else {
        client.get(url)
    };
    req = req
        .header("User-Agent", UA)
        .header("Referer", referer)
        .header("Accept", "application/json, text/plain, */*")
        .header("Cookie", sanitize_cookie(&session.cookie));
    if let Some(b) = body {
        req = req
            .header("Content-Type", "application/x-www-form-urlencoded; charset=UTF-8")
            .body(b.to_string());
    }
    let resp = req.send().await.map_err(|e| format!("百度请求失败: {e}"))?;
    let status = resp.status().as_u16();
    let set_cookies: Vec<String> = resp
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok().map(|s| s.to_string()))
        .collect();
    if !set_cookies.is_empty() {
        session.cookie = merge_set_cookies(&session.cookie, &set_cookies);
    }
    let text = resp.text().await.unwrap_or_default();
    let json = serde_json::from_str(&text).unwrap_or(Value::Null);
    Ok(HttpResult { status, text, json, set_cookies })
}

async fn open_baidu_share(
    client: &reqwest::Client,
    session: &mut BaiduSession,
    short: &str,
    pwd: &str,
) -> Result<(String, String, String, String), String> {
    let surl = rules::verify_surl(short);
    if !pwd.is_empty() {
        let init = session_request(
            client,
            session,
            &format!("https://pan.baidu.com/share/init?surl={surl}"),
            "GET",
            None,
            REF,
        )
        .await?;
        let t = extract_share_t(&init.text)
            .ok_or("分享页打不开（取不到 t，分享可能已失效）")?;
        let verify = session_request(
            client,
            session,
            &format!(
                "https://pan.baidu.com/share/verify?surl={surl}&t={t}\
&channel=chunlei&web=1&app_id=250528&bdstoken=null&logid=&clienttype=0"
            ),
            "POST",
            Some(&format!("pwd={}&vcode=&vcode_str=", percent_encode_simple(pwd))),
            &format!("https://pan.baidu.com/share/init?surl={surl}"),
        )
        .await?;
        let errno = int_or_none(verify.json.get("errno"));
        if errno != Some(0) {
            return Err(match errno {
                Some(e) => format!("{}（errno={e}）", baidu_errno_text(e)),
                None => "提取码验证响应异常".into(),
            });
        }
    }
    let sekey_encoded = rules::cookie_value_of(&session.cookie, "BDCLND");
    if !pwd.is_empty() && sekey_encoded.is_empty() {
        return Err("提取码已通过但未拿到分享会话（BDCLND 缺失）".into());
    }
    let page = session_request(
        client,
        session,
        &format!("https://pan.baidu.com/s/{short}"),
        "GET",
        None,
        REF,
    )
    .await?;
    let (share_id, uk) = extract_share_id_uk(&page.text);
    if share_id.is_empty() || uk.is_empty() {
        return Err("分享页信息不完整，请检查提取码或在百度网盘中验证".into());
    }
    Ok((share_id, uk, sekey_encoded, page.text))
}

fn percent_encode_simple(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[derive(Debug, Clone)]
struct ShareListAttempt {
    link: Option<BaiduLink>,
    reason: String,
    retryable: bool,
}

impl ShareListAttempt {
    fn retry(reason: impl Into<String>) -> Self {
        Self { link: None, reason: reason.into(), retryable: true }
    }
    fn fail(reason: impl Into<String>) -> Self {
        Self { link: None, reason: reason.into(), retryable: false }
    }
}

async fn share_list_once(
    client: &reqwest::Client,
    share_id: &str,
    uk: &str,
    fsid: &str,
    sekey: &str,
    bduss: &str,
    uid: &str,
    cookie: &str,
) -> ShareListAttempt {
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .to_string();
    let rand = rules::baidu_share_rand(bduss, uid, &time);
    let url = format!(
        "https://pan.baidu.com/share/list?shareid={share_id}&uk={uk}&fid={fsid}\
&sekey={}&origin=dlna&devuid={}&clienttype=1\
&channel=android_12_zhao_bd-netdisk_1024266h&version=11.30.2&time={time}&rand={rand}",
        percent_encode_simple(sekey),
        percent_encode_simple(SHARE_DEVICE),
    );
    let Ok(resp) = client
        .get(&url)
        .header("User-Agent", UA)
        .header("Referer", REF)
        .header("Cookie", sanitize_cookie(cookie))
        .send()
        .await
    else {
        return ShareListAttempt::fail("签名分享接口不可用（HTTP 异常）");
    };
    let text = resp.text().await.unwrap_or_default();
    let json: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let errno = int_or_none(json.get("errno"));
    if matches!(errno, Some(-7) | Some(105)) {
        let e = errno.unwrap();
        return ShareListAttempt::retry(format!("{}（errno={e}）", baidu_errno_text(e)));
    }
    if let Some(e) = errno {
        if e != 0 {
            return ShareListAttempt::fail(format!("{}（errno={e}）", baidu_errno_text(e)));
        }
    }
    let exact: Vec<&Value> = json
        .get("list")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter(|it| str_of(it.get("fs_id")) == fsid && int_or_none(it.get("isdir")) == Some(0))
                .collect()
        })
        .unwrap_or_default();
    if errno.is_none() || exact.len() != 1 {
        return ShareListAttempt::fail("分享接口未定位到所选文件");
    }
    let dlink = str_of(exact[0].get("dlink"));
    if !is_http_url(&dlink) {
        return ShareListAttempt::fail("分享接口未返回有效下载地址");
    }
    let mut headers = BTreeMap::new();
    headers.insert("Cookie".into(), sanitize_cookie(cookie));
    headers.insert("User-Agent".into(), DL_UA.into());
    headers.insert("Referer".into(), REF.into());
    // 手动跟随重定向：避免自动跟随丢掉客户端 UA 导致 CDN 403。
    if let Some(invalid) = probe_shared_direct(&dlink, &headers).await {
        return ShareListAttempt::fail(format!("免转存直链不可用（{invalid}）"));
    }
    ShareListAttempt {
        link: Some(BaiduLink { ok: true, url: dlink, headers, message: String::new() }),
        reason: String::new(),
        retryable: false,
    }
}

/// Range 预探测 `bytes=0-0`：必须 206 + `bytes 0-0/<总长>` + 非 text/json/xml。
/// 只看响应头，最多 5 跳且整条链 12 秒预算；跨源剥离 Cookie/Authorization。
async fn probe_shared_direct(
    url: &str,
    headers: &BTreeMap<String, String>,
) -> Option<String> {
    let Ok(client) = http_no_redirect() else {
        return Some("无法创建 Range 探测客户端".into());
    };
    let sensitive = ["cookie", "cookie2", "authorization", "proxy-authorization", "www-authenticate", "proxy-authenticate"];
    let origin = reqwest::Url::parse(url).ok()?;
    let mut current = origin.clone();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
    for _ in 0..=5 {
        if std::time::Instant::now() >= deadline {
            return Some("Range 探测超时（重定向链过长）".into());
        }
        let mut req = client
            .get(current.clone())
            .header("Range", "bytes=0-0")
            .timeout(std::time::Duration::from_secs(8));
        let cross_origin = current.scheme() != origin.scheme()
            || current.host_str() != origin.host_str()
            || current.port() != origin.port();
        for (k, v) in headers {
            if cross_origin && sensitive.contains(&k.to_ascii_lowercase().as_str()) {
                continue;
            }
            req = req.header(k.as_str(), v.as_str());
        }
        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => return Some(format!("Range 探测失败（{e}）")),
        };
        let status = resp.status().as_u16();
        if (300..400).contains(&status) {
            let loc = resp
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| current.join(s).ok());
            match loc {
                Some(next) => { current = next; continue; }
                None => return Some("重定向缺少 Location".into()),
            }
        }
        if status != 206 {
            return Some(format!("HTTP {status}"));
        }
        let cr = resp
            .headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !cr.starts_with("bytes 0-0/") {
            return Some("Content-Range 不符合首字节探测".into());
        }
        let ct = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ct.starts_with("text/") || ct.contains("json") || ct.contains("xml") {
            return Some("返回内容为文本而非媒体".into());
        }
        return None;
    }
    Some("Range 探测超过 5 跳".into())
}

async fn try_shared_direct_link(
    client: &reqwest::Client,
    file: &BaiduSharedFile,
    cookie: &str,
) -> BaiduLink {
    if !digits(&file.share_id) || !digits(&file.uk) || !digits(&file.fsid) || file.sekey.is_empty() {
        return BaiduLink::failed("分享文件会话不完整");
    }
    let bduss = rules::cookie_value_of(cookie, "BDUSS");
    if bduss.is_empty() {
        return BaiduLink::failed("Cookie 缺少 BDUSS（百度登录态无效）");
    }
    let shared_cookie = merge_set_cookies(
        &sanitize_cookie(cookie),
        &[format!("BDCLND={}", encoded_sekey(&file.sekey))],
    );
    let Ok(user_resp) = client
        .get(SHARE_USER_API)
        .header("User-Agent", UA)
        .header("Referer", REF)
        .header("Cookie", sanitize_cookie(&shared_cookie))
        .send()
        .await
    else {
        return BaiduLink::failed("未能取到百度账号 uid（登录态可能失效）");
    };
    let user_text = user_resp.text().await.unwrap_or_default();
    let user: Value = serde_json::from_str(&user_text).unwrap_or(Value::Null);
    let uid = str_of(user.pointer("/data/fields/uid"));
    if int_or_none(user.get("errno")) != Some(0) || !digits(&uid) {
        return BaiduLink::failed("百度账号 uid 获取失败");
    }
    let mut last_reason = String::from("分享接口未返回有效下载地址");
    for (share_id, uk) in rules::share_id_orders(&file.share_id, &file.uk) {
        let attempt = share_list_once(
            client, &share_id, &uk, &file.fsid, &file.sekey, &bduss, &uid, &shared_cookie,
        )
        .await;
        if let Some(link) = attempt.link {
            return link;
        }
        last_reason = attempt.reason;
        if !attempt.retryable {
            break;
        }
    }
    BaiduLink::failed(last_reason)
}

async fn resolve_baidu_direct_inner(
    client: &reqwest::Client,
    text: &str,
    cookie: &str,
    episode_name: &str,
) -> BaiduLink {
    if cookie.trim().is_empty() {
        return BaiduLink::failed("未绑定百度账号（Cookie 缺失）");
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return BaiduLink::failed("播放地址为空");
    }
    if let Some(file) = extract_baidu_shared_file(trimmed) {
        return try_shared_direct_link(client, &file, cookie).await;
    }
    if let Some(share) = extract_baidu_share(trimmed) {
        let mut session = BaiduSession { cookie: sanitize_cookie(cookie) };
        let (share_id, uk, sekey_encoded, html) =
            match open_baidu_share(client, &mut session, &share.short, &share.pwd).await {
                Ok(v) => v,
                Err(e) => return BaiduLink::failed(e),
            };
        let items = rules::parse_baidu_share_items(&html);
        let (target, reason) = pick_root_item(&items, episode_name);
        let Some(target) = target else {
            return BaiduLink::failed(reason);
        };
        let file = BaiduSharedFile {
            share_id,
            uk,
            sekey: raw_sekey(&format!("BDCLND={sekey_encoded}")),
            fsid: str_of(target.get("fsid")),
            name: str_of(target.get("name")),
        };
        return try_shared_direct_link(client, &file, &session.cookie).await;
    }
    // 本人盘 `do=pan&site=baidu&fileId=<fs_id>` 只读直链。
    let fsid_re = re(r#"[?&](?:fileId|file_id|fs_id|fids)=([^&#"'\s]+)"#);
    let is_pan = text.to_ascii_lowercase().contains("do=pan") || text.to_ascii_lowercase().contains("site=baidu");
    let fsid = fsid_re.captures(trimmed).map(|c| c[1].to_string()).unwrap_or_default();
    if fsid.len() >= 6 && digits(&fsid) && is_pan {
        let mut session = BaiduSession { cookie: sanitize_cookie(cookie) };
        let tpl = session_request(
            client,
            &mut session,
            "https://pan.baidu.com/api/gettemplatevariable?clienttype=0&app_id=250528&web=1&fields=%5B%22bdstoken%22%5D",
            "GET",
            None,
            REF,
        )
        .await;
        let Ok(tpl) = tpl else { return BaiduLink::failed("未取到 bdstoken（百度登录态可能失效）"); };
        let bdstoken = rules::bdstoken_from_template(&tpl.json);
        if bdstoken.is_empty() {
            return BaiduLink::failed("未取到 bdstoken（百度登录态可能失效）");
        }
        let url = format!(
            "https://pan.baidu.com/api/filemetas?dlink=1&fsids=%5B{fsid}%5D&thumb=0\
&web=1&app_id=250528&channel=chunlei&clienttype=0&bdstoken={}",
            percent_encode_simple(&bdstoken)
        );
        if let Ok(meta) = session_request(client, &mut session, &url, "GET", None, REF_DISK).await {
            let dlink = str_of(meta.json.pointer("/info/0/dlink"));
            if int_or_none(meta.json.get("errno")) == Some(0) && is_http_url(&dlink) {
                let mut headers = BTreeMap::new();
                headers.insert("User-Agent".into(), DL_UA.into());
                headers.insert("Referer".into(), REF.into());
                headers.insert("Cookie".into(), session.cookie);
                return BaiduLink { ok: true, url: dlink, headers, message: String::new() };
            }
            let code = int_or_none(meta.json.get("errno")).unwrap_or(meta.status as i64);
            return BaiduLink::failed(format!("未取到下载地址（errno={code}）"));
        }
    }
    BaiduLink::failed("未识别百度分享链接")
}

/// 串行化的百度取链入口（对齐 `_enqueueBaidu` 全局链）。
pub async fn resolve_baidu_direct(text: &str, cookie: &str, episode_name: &str) -> BaiduLink {
    let _guard = chain().lock().await;
    let Ok(client) = http() else {
        return BaiduLink::failed("无法创建 HTTP 客户端");
    };
    match tokio::time::timeout(
        std::time::Duration::from_secs(45),
        resolve_baidu_direct_inner(&client, text, cookie, episode_name),
    )
    .await
    {
        Ok(link) => link,
        Err(_) => BaiduLink::failed("百度取链超时（45s）"),
    }
}

pub async fn resolve_baidu_shared_file(descriptor: &str, cookie: &str) -> BaiduLink {
    if cookie.trim().is_empty() {
        return BaiduLink::failed("未绑定百度账号（Cookie 缺失）");
    }
    let Some(file) = extract_baidu_shared_file(descriptor) else {
        return BaiduLink::failed("不是可用的百度分享描述符（需要 shareId/uk/fileId/randsk）");
    };
    let _guard = chain().lock().await;
    let Ok(client) = http() else {
        return BaiduLink::failed("无法创建 HTTP 客户端");
    };
    try_shared_direct_link(&client, &file, cookie).await
}

/// 免登录列举百度分享目录树（对齐 `listBaiduShare` + `readShareTree`）。
pub async fn list_baidu_share(link: &str) -> Result<Vec<super::netdisk::ShareFile>, String> {
    let Some(share) = extract_baidu_share(link) else {
        return Err("未识别百度分享".into());
    };
    let client = http()?;
    let mut session = BaiduSession { cookie: String::new() };
    let (share_id, uk, sekey_encoded, _) =
        open_baidu_share(&client, &mut session, &share.short, &share.pwd).await?;
    let mut out = Vec::new();
    let mut page = 1usize;
    loop {
        let url = format!(
            "https://pan.baidu.com/share/list?shareid={share_id}&uk={uk}\
&web=1&app_id=250528&channel=chunlei&clienttype=0&page={page}\
&num=100&order=name&desc=0&root=1"
        );
        let resp = session_request(
            &client,
            &mut session,
            &url,
            "GET",
            None,
            &format!("https://pan.baidu.com/s/{}", share.short),
        )
        .await?;
        let parsed = parse_baidu_share_page(&resp.json, page)?;
        let nodes = parsed.get("nodes").and_then(Value::as_array).cloned().unwrap_or_default();
        let count = nodes.len();
        for n in nodes {
            out.push(super::netdisk::ShareFile {
                name: str_of(n.get("name")),
                fid: str_of(n.get("fid")),
                size: int_or_none(n.get("size")).unwrap_or(0).max(0) as u64,
                is_dir: n.get("isDirectory").and_then(Value::as_bool).unwrap_or(false),
                download_url: String::new(),
                headers: BTreeMap::new(),
            });
        }
        let next = str_of(parsed.get("next"));
        if next.is_empty() || count < 100 || page >= 20 {
            break;
        }
        page += 1;
    }
    Ok(out)
}

/// 按分享会话解析选中的子文件为直链（目录列举后点文件取链）。
pub async fn resolve_baidu_shared_fid(
    link: &str,
    fid: &str,
    cookie: &str,
) -> BaiduLink {
    let Some(share) = extract_baidu_share(link) else {
        return BaiduLink::failed("未识别百度分享");
    };
    let Ok(client) = http() else {
        return BaiduLink::failed("无法创建 HTTP 客户端");
    };
    let mut session = BaiduSession { cookie: sanitize_cookie(cookie) };
    let (share_id, uk, sekey_encoded, _) =
        match open_baidu_share(&client, &mut session, &share.short, &share.pwd).await {
            Ok(v) => v,
            Err(e) => return BaiduLink::failed(e),
        };
    let file = BaiduSharedFile {
        share_id,
        uk,
        sekey: raw_sekey(&format!("BDCLND={sekey_encoded}")),
        fsid: fid.to_string(),
        name: String::new(),
    };
    let _guard = chain().lock().await;
    try_shared_direct_link(&client, &file, &session.cookie).await
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    let get = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    match action {
        "extractSharedFile" => json!({ "file": extract_baidu_shared_file(get("text")) }),
        "extractShare" => json!({ "share": extract_baidu_share(get("text")) }),
        "extractShareT" => json!({ "t": extract_share_t(get("html")) }),
        "extractShareIdUk" => {
            let (share_id, uk) = extract_share_id_uk(get("html"));
            json!({ "shareId": share_id, "uk": uk })
        }
        "parseSharePage" => match parse_baidu_share_page(q.get("json").unwrap_or(&Value::Null), 1) {
            Ok(v) => v,
            Err(e) => json!({ "error": e }),
        },
        "pickRootItem" => {
            let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            let (item, reason) = pick_root_item(&items, get("episodeName"));
            json!({ "item": item, "reason": reason })
        }
        "encodedSekey" => json!({ "sekey": encoded_sekey(get("sekey")) }),
        _ => json!({ "error": "unknown baidu_native_resolve action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_plus_keeps_base64_plus_in_sekey() {
        let s = "67698425202++1100830236519++773303697958675++A.Record.of....mp4+++ZCBLkVQK8qM2eKG";
        let f = extract_baidu_plus(s).expect("parse plus");
        assert_eq!(f.share_id, "67698425202");
        assert_eq!(f.uk, "1100830236519");
        assert_eq!(f.fsid, "773303697958675");
        assert_eq!(f.name, "A.Record.of....mp4");
        assert_eq!(f.sekey, "+ZCBLkVQK8qM2eKG");
    }

    #[test]
    fn extract_share_and_surl() {
        let r = extract_baidu_share("https://pan.baidu.com/s/1abc_XY8z?pwd=4k9p").unwrap();
        assert_eq!(r.short, "1abc_XY8z");
        assert_eq!(r.pwd, "4k9p");
        assert_eq!(rules::verify_surl(&r.short), "abc_XY8z");
    }

    #[test]
    fn share_t_and_id_uk() {
        let html = r#"locals.set("servertime", 1761234567890); "shareid":12345,"share_uk":"67890""#;
        assert_eq!(extract_share_t(html).as_deref(), Some("1761234567890"));
        let (id, uk) = extract_share_id_uk(html);
        assert_eq!((id.as_str(), uk.as_str()), ("12345", "67890"));
    }

    #[test]
    fn parse_page_and_pick_unique_episode() {
        let data = json!({
            "errno": 0, "title": "示例分享",
            "list": [
                {"fs_id": 111, "isdir": 0, "server_filename": "第01集.mkv", "size": 1024, "category": "1"},
                {"fs_id": 222, "isdir": 0, "server_filename": "第02集.mkv", "size": 2048, "category": "1"},
                {"fs_id": 333, "isdir": 1, "path": "/share/特典", "server_filename": "特典", "size": 0, "category": "0"}
            ]
        });
        let page = parse_baidu_share_page(&data, 1).unwrap();
        let nodes = page["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[2]["isDirectory"], true);
        assert_eq!(page["next"], "");
        let (item, reason) = pick_root_item(nodes, "第02集");
        assert!(reason.is_empty());
        assert_eq!(item.unwrap()["fid"], "222");
        let (_, ambiguous) = pick_root_item(nodes, "示例");
        assert!(ambiguous.contains("未找到"));
    }

    #[test]
    fn encoded_and_raw_sekey_roundtrip() {
        assert_eq!(encoded_sekey("a+b/c="), "a%2Bb%2Fc%3D");
        assert_eq!(raw_sekey("BDCLND=a%2Bb%2Fc%3D"), "a+b/c=");
    }
}
