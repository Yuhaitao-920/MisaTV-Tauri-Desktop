//! 夸克 / UC 网盘「免登录（游客态）」直链解析。
//!
//! 对齐上游 `lib/services/drive/{quark_guest,uc_guest,drive_guest,share_listing}.dart`：
//! 与账号链路并列，全程不带 Cookie、不转存、不写用户网盘。
//!
//! - 夸克：`POST /share/sharepage/token` → `GET /share/sharepage/detail`（递归定位 fid /
//!   share_fid_token）→ `GET share/sharepage/rich_text/preview`，失败再试 `video/preview`
//!   三组入口（非 m3u8 优先）；播放头 **不带 Cookie 也不带 Referer**，否则 CDN 403。
//! - UC：`POST /share/sharepage/token` → 复合串自带 `share_fid_token` 直接试，否则递归列目录
//!   → `POST /file/download` 四组 `(query, tokenField)` 尝试（微信端 `fids_token` 优先）；
//!   播放头带 UC 客户端 UA + `Referer: https://drive.uc.cn/`，**不带 Cookie**。
//!
//! 直链确认只读 `Range: bytes=0-1023` 的首块即断开，避免 CDN 忽略 Range 时把整部大文件拖完。

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// 夸克游客 UA：普通桌面浏览器（免登录接口认这个，不能用客户端 UA）。
pub const GUEST_BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

/// UC 免登录 UA：UC 网盘客户端（换成普通浏览器 UA 会被判非法）。
pub const GUEST_CLIENT_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
AppleWebKit/537.36 (KHTML, like Gecko) uc-cloud-drive/2.5.20 Chrome/100.0.4896.160 \
Electron/18.3.5.4-b478491100 Safari/537.36 Channel/pckk_other_ch";

pub const QUARK_API: &str = "https://drive-pc.quark.cn/1/clouddrive";
pub const QUARK_RICH_PREVIEW: &str =
    "https://drive.quark.cn/1/clouddrive/share/sharepage/rich_text/preview";
pub const UC_API: &str = "https://pc-api.uc.cn/1/clouddrive";

const ACCEPT: &str = "application/json, text/plain, */*";
const QUARK_REFERER: &str = "https://pan.quark.cn/";
const UC_REFERER: &str = "https://drive.uc.cn";
const PAGE_SIZE: usize = 50;
const MAX_NODES: usize = 400;

const QUARK_VIDEO_ATTEMPTS: &[(&str, &str, &str)] = &[
    ("https://drive.quark.cn/1/clouddrive", "h5", "https://vt.quark.cn"),
    ("https://drive.quark.cn/1/clouddrive", "pc", "https://pan.quark.cn"),
    ("https://drive-h.quark.cn/1/clouddrive", "h5", "https://pan.quark.cn"),
];

const UC_DOWNLOAD_ATTEMPTS: &[(&str, &str)] = &[
    ("pr=UCBrowser&fr=wechat", "fids_token"),
    ("pr=UCBrowser&fr=pc", "fids_token"),
    ("pr=UCBrowser&fr=wechat", "fid_token_list"),
    ("pr=UCBrowser&fr=pc", "fid_token_list"),
];

/// 分享目录里的一个候选文件（`fid` 与 `token` 必须成对出现）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuestShareFile {
    pub fid: String,
    pub token: String,
    pub name: String,
    pub size: u64,
}

pub fn guest_str(v: Option<&Value>) -> String {
    match v {
        None => String::new(),
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Null) => String::new(),
        Some(other) => other.to_string().trim_matches('"').to_string(),
    }
}

pub fn guest_int(v: Option<&Value>) -> Option<i64> {
    match v {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_u64().map(|u| u as i64)),
        Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

pub fn guest_dig<'a>(node: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut cur = node;
    for key in path {
        match cur.get(*key) {
            Some(v) => cur = v,
            None => return None,
        }
    }
    Some(cur)
}

pub fn guest_clip(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        text.to_string()
    } else {
        format!("{}…", chars[..max].iter().collect::<String>())
    }
}

pub fn guest_iter_urls(node: &Value, out: &mut Vec<String>) {
    match node {
        Value::Object(map) => {
            for v in map.values() {
                guest_iter_urls(v, out);
            }
        }
        Value::Array(list) => {
            for v in list {
                guest_iter_urls(v, out);
            }
        }
        Value::String(s) => {
            if s.starts_with("http") {
                out.push(s.trim().to_string());
            }
        }
        _ => {}
    }
}

/// 接口业务成功：HTTP 200 且 `code == 0`。
pub fn response_ok(status: u16, body: &str) -> bool {
    if status != 200 {
        return false;
    }
    match serde_json::from_str::<Value>(body) {
        Ok(v) => guest_int(v.get("code")) == Some(0),
        Err(_) => false,
    }
}

pub fn parse_share_token(body: &str) -> String {
    if !response_ok(200, body) {
        return String::new();
    }
    match serde_json::from_str::<Value>(body) {
        Ok(v) => guest_str(guest_dig(&v, &["data", "stoken"])),
        Err(_) => String::new(),
    }
}

pub fn parse_rich_preview_url(body: &str) -> String {
    if !response_ok(200, body) {
        return String::new();
    }
    match serde_json::from_str::<Value>(body) {
        Ok(v) => guest_str(guest_dig(&v, &["data", "download_url"])),
        Err(_) => String::new(),
    }
}

pub fn parse_uc_download_url(body: &str) -> String {
    if !response_ok(200, body) {
        return String::new();
    }
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return String::new();
    };
    let data = v.get("data");
    let item = match data {
        Some(Value::Array(list)) => list.first(),
        other => other,
    };
    let url = guest_str(item.and_then(|it| it.get("download_url")));
    if url.starts_with("http") {
        url
    } else {
        String::new()
    }
}

/// 从 `video/preview` 的多层响应中挑选直链：非 m3u8 优先，m3u8 兜底。
pub fn pick_video_preview_url(body: &str) -> String {
    if !response_ok(200, body) {
        return String::new();
    }
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return String::new();
    };
    let mut urls = Vec::new();
    guest_iter_urls(v.get("data").unwrap_or(&Value::Null), &mut urls);
    let mut m3u8 = String::new();
    for url in urls {
        if !url.contains("drive.quark.cn") && !url.contains("dl-c-") {
            continue;
        }
        if !url.to_lowercase().contains(".m3u8") {
            return url;
        }
        if m3u8.is_empty() {
            m3u8 = url;
        }
    }
    m3u8
}

/// 对齐上游 `_locateFile(selectedId)`：按推送目录选中的原 fid 精确补取令牌，
/// 绝不回退到其他同名视频。
pub fn locate_selected_by_id(all: &[GuestShareFile], selected_fid: &str) -> Option<GuestShareFile> {
    if selected_fid.is_empty() {
        return None;
    }
    all.iter().find(|f| f.fid == selected_fid).cloned()
}

/// 从整棵分享树里挑目标文件：① fid 精确命中；② 集名精确/包含唯一；③ 整树唯一才自动选。
pub fn pick_guest_share_file(
    all: &[GuestShareFile],
    prefer_fid: &str,
    prefer_name: &str,
) -> Option<GuestShareFile> {
    if all.is_empty() {
        return None;
    }
    if !prefer_fid.is_empty() {
        if let Some(f) = all.iter().find(|f| f.fid == prefer_fid) {
            return Some(f.clone());
        }
    }
    if !prefer_name.is_empty() {
        let exact: Vec<&GuestShareFile> = all.iter().filter(|f| f.name == prefer_name).collect();
        if exact.len() == 1 {
            return Some(exact[0].clone());
        }
        let loose: Vec<&GuestShareFile> = all
            .iter()
            .filter(|f| f.name.contains(prefer_name) || prefer_name.contains(&f.name))
            .collect();
        if loose.len() == 1 {
            return Some(loose[0].clone());
        }
    }
    if all.len() == 1 {
        return Some(all[0].clone());
    }
    None
}

/// Range 探针结论：`None` = 可用，`Some(reason)` = 不可用。
pub fn validate_guest_media_url_decision(
    status: u16,
    content_type: &str,
    content_length: u64,
    expected_size: u64,
) -> Option<String> {
    if status != 200 && status != 206 {
        return Some(format!("HTTP {status}"));
    }
    let ct = content_type.to_lowercase();
    if ct.contains("json") || ct.contains("text/html") {
        return Some(format!("返回了 {content_type} 而不是媒体流"));
    }
    if expected_size > 0 && status == 200 && content_length > 0 && content_length != expected_size {
        return Some(format!("大小不符（{content_length} ≠ {expected_size}）"));
    }
    None
}

/// 播放直链请求头：游客态绝不注入 Cookie；夸克连 Referer 都不能带。
pub fn play_headers(provider: &str) -> BTreeMap<String, String> {
    let mut h = BTreeMap::new();
    h.insert("Accept".into(), "*/*".into());
    h.insert("Accept-Encoding".into(), "identity".into());
    if provider.eq_ignore_ascii_case("uc") {
        h.insert("User-Agent".into(), GUEST_CLIENT_UA.into());
        h.insert("Referer".into(), "https://drive.uc.cn/".into());
    } else {
        h.insert("User-Agent".into(), GUEST_BROWSER_UA.into());
    }
    h
}

fn api_headers(provider: &str) -> BTreeMap<String, String> {
    let mut h = BTreeMap::new();
    h.insert("Accept".into(), ACCEPT.into());
    if provider.eq_ignore_ascii_case("uc") {
        h.insert("User-Agent".into(), GUEST_CLIENT_UA.into());
        h.insert("Referer".into(), UC_REFERER.into());
    } else {
        h.insert("User-Agent".into(), GUEST_BROWSER_UA.into());
        h.insert("Referer".into(), QUARK_REFERER.into());
    }
    h
}

/// UC FTY 系复合集地址 `<name>__<fid>+<pwdId>+<share_fid_token>` 的第 4 段令牌。
pub fn uc_compound_token(raw: &str) -> String {
    let re = regex::Regex::new(r"(?i)^.*?__([0-9a-f]{32})\+([0-9a-z]{10,32})\+([0-9a-f]{32})$")
        .unwrap_or_else(|_| regex::Regex::new(r"^$").unwrap());
    match re.captures(raw.trim()) {
        Some(c) => c.get(3).map(|m| m.as_str().trim().to_string()).unwrap_or_default(),
        None => String::new(),
    }
}

/// 解析 UC 分享引用：`(pwd_id, passcode, file_id, name)`。
pub fn extract_uc_share(text: &str) -> Option<(String, String, String, String)> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    // ① 描述符 uc@base64(JSON)
    if let Some(d) = super::drive_rules::parse_drive_descriptor(t) {
        if d.provider == "uc" {
            let pwd = super::drive_rules::descriptor_field(
                &d.data,
                &["shareId", "pwdId", "sId"],
            );
            if !pwd.is_empty() {
                let pass = super::drive_rules::descriptor_field(&d.data, &["passcode", "pwd"]);
                let fid = super::drive_rules::descriptor_field(
                    &d.data,
                    &["fileId", "fid", "fs_id", "file_id"],
                );
                let name = super::drive_rules::descriptor_field(
                    &d.data,
                    &["name", "fileName", "file_name"],
                );
                return Some((pwd, pass, fid, name));
            }
        }
    }
    // ② FTY 系复合集地址
    let compound_re = regex::Regex::new(
        r"(?i)^(.*?)__([0-9a-f]{32})\+([0-9a-z]{10,32})\+([0-9a-f]{32})$",
    )
    .unwrap_or_else(|_| regex::Regex::new(r"^$").unwrap());
    if let Some(c) = compound_re.captures(t) {
        return Some((
            c.get(3).map(|m| m.as_str().to_string()).unwrap_or_default(),
            String::new(),
            c.get(2).map(|m| m.as_str().to_string()).unwrap_or_default(),
            c.get(1).map(|m| m.as_str().to_string()).unwrap_or_default(),
        ));
    }
    // ③ 显式 UC 分享 URL
    let url_re = regex::Regex::new(r"(?i)(?:drive|fast)\.uc\.cn/s/([0-9a-zA-Z_-]+)")
        .unwrap_or_else(|_| regex::Regex::new(r"^$").unwrap());
    if let Some(c) = url_re.captures(t) {
        let pwd = c.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        let passcode = extract_passcode(t);
        return Some((pwd, passcode, String::new(), String::new()));
    }
    None
}

fn extract_passcode(text: &str) -> String {
    let lower = text.to_lowercase();
    for key in ["pwd", "password", "passcode"] {
        let needle = format!("{key}=");
        if let Some(pos) = lower.find(&needle) {
            let rest = &text[pos + needle.len()..];
            let code: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .take(4)
                .collect();
            if !code.is_empty() {
                return code;
            }
        }
    }
    String::new()
}

pub fn guest_failed(reason: &str) -> Value {
    json!({ "ok": false, "url": "", "headers": {}, "message": guest_clip(reason, 120) })
}

pub fn guest_ok(url: &str, provider: &str) -> Value {
    json!({
        "ok": true,
        "url": url,
        "headers": play_headers(provider),
        "message": "",
    })
}

fn client() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(20))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())
}

async fn guest_post(
    c: &reqwest::Client,
    url: &str,
    headers: &BTreeMap<String, String>,
    body: &Value,
) -> Result<(u16, String, String), String> {
    let mut req = c.post(url);
    for (k, v) in headers {
        req = req.header(k.as_str(), v.as_str());
    }
    let resp = req.json(body).send().await.map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    let ct = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    Ok((status, text, ct))
}

async fn guest_get(
    c: &reqwest::Client,
    url: &str,
    headers: &BTreeMap<String, String>,
) -> Result<(u16, String, String), String> {
    let mut req = c.get(url);
    for (k, v) in headers {
        req = req.header(k.as_str(), v.as_str());
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    let ct = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    Ok((status, text, ct))
}

/// 递归列分享目录树并收集全部文件（`share_fid_token` 与 `fid` 成对保留）。
async fn read_cloud_tree(
    c: &reqwest::Client,
    provider: &str,
    api: &str,
    client_name: &str,
    pwd_id: &str,
    stoken: &str,
    root: &str,
) -> Result<Vec<GuestShareFile>, String> {
    let mut headers = api_headers(provider);
    headers.insert("Content-Type".into(), "application/json".into());
    let mut out: Vec<GuestShareFile> = Vec::new();
    let mut queue: Vec<(String, String)> = vec![(root.to_string(), String::new())];
    let mut seen_dirs: Vec<String> = Vec::new();

    while let Some((dir, dir_token)) = queue.pop() {
        if out.len() >= MAX_NODES || seen_dirs.contains(&dir) {
            continue;
        }
        seen_dirs.push(dir.clone());
        let mut page = 1usize;
        loop {
            let url = format!(
                "{api}/share/sharepage/detail?pr={client_name}&fr=pc&pwd_id={pwd_id}&stoken={stoken}\
&pdir_fid={dir}&force=0&_fetch_banner=0&_fetch_share=0&_fetch_total=1\
&_sort=file_type:asc,file_name:asc&share_fid_token={dir_token}&_page={page}&_size={PAGE_SIZE}"
            );
            let (status, body, ct) = guest_get(c, &url, &headers).await?;
            if ct.to_lowercase().contains("text/html") || !response_ok(status, &body) {
                return Err(format!("读取分享目录失败（HTTP {status}）"));
            }
            let v: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
            let list = guest_dig(&v, &["data", "list"])
                .and_then(|x| x.as_array())
                .cloned()
                .unwrap_or_default();
            let total = guest_int(guest_dig(&v, &["metadata", "_total"]));
            for item in &list {
                let fid = guest_str(item.get("fid"));
                let name = guest_str(item.get("file_name").or_else(|| item.get("name")));
                let token = guest_str(item.get("share_fid_token"));
                let size = guest_int(item.get("size")).unwrap_or(0).max(0) as u64;
                let is_dir = item.get("dir").and_then(|x| x.as_bool()).unwrap_or(false)
                    || guest_int(item.get("file_type")) == Some(0);
                if is_dir {
                    if !fid.is_empty() {
                        queue.push((fid, token));
                    }
                } else if !fid.is_empty() {
                    out.push(GuestShareFile { fid, token, name, size });
                }
            }
            if list.len() < PAGE_SIZE
                || matches!(total, Some(t) if (page * PAGE_SIZE) as i64 >= t)
                || out.len() >= MAX_NODES
            {
                break;
            }
            page += 1;
        }
    }
    Ok(out)
}

/// 只读 1KB 的 Range 探针；CDN 忽略 Range 回 200 时立即断开，绝不拖完整文件。
async fn validate_guest_url(
    c: &reqwest::Client,
    url: &str,
    provider: &str,
    expected_size: u64,
) -> Result<(), String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("地址无效".into());
    }
    let mut req = c.get(url).header("Range", "bytes=0-1023");
    for (k, v) in play_headers(provider) {
        req = req.header(k, v);
    }
    let resp = req.send().await.map_err(|e| guest_clip(&e.to_string(), 120))?;
    let status = resp.status().as_u16();
    let ct = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let length = resp
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    use futures::StreamExt;
    let mut stream = resp.bytes_stream();
    let _ = stream.next().await;
    drop(stream);
    match validate_guest_media_url_decision(status, &ct, length, expected_size) {
        None => Ok(()),
        Some(reason) => Err(reason),
    }
}

fn selected_file_of(raw: Option<&Value>) -> Option<GuestShareFile> {
    let v = raw?;
    let fid = guest_str(v.get("fid"));
    if fid.is_empty() {
        return None;
    }
    Some(GuestShareFile {
        fid,
        token: guest_str(v.get("token").or_else(|| v.get("shareFidToken"))),
        name: guest_str(v.get("name")),
        size: guest_int(v.get("size")).unwrap_or(0).max(0) as u64,
    })
}

/// 全局串行锁：分享会话（stoken / 目录遍历）是共享状态机，并发会互相污染。
static GUEST_CHAIN: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

fn chain() -> &'static tokio::sync::Mutex<()> {
    GUEST_CHAIN.get_or_init(|| tokio::sync::Mutex::new(()))
}

/// 夸克游客态三步取链（对齐 `resolveQuarkGuest`）。
pub async fn resolve_quark_guest(
    text: &str,
    selected_file: Option<&Value>,
    episode_name: &str,
    validate: bool,
) -> Value {
    let _guard = chain().lock().await;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return guest_failed("播放地址为空");
    }
    let Some(r) = super::drive_rules::extract_quark_share(trimmed) else {
        return guest_failed("未识别夸克分享");
    };
    if r.pwd_id.is_empty() {
        return guest_failed("分享 ID 为空");
    }
    let Ok(c) = client() else {
        return guest_failed("无法创建网络客户端");
    };
    let mut headers = api_headers("quark");
    headers.insert("Content-Type".into(), "application/json; charset=utf-8".into());
    let stoken = if !r.stoken.is_empty() {
        r.stoken.clone()
    } else {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let url = format!("{QUARK_API}/share/sharepage/token?pr=ucpro&fr=pc&__t={ts}");
        match guest_post(&c, &url, &headers, &json!({"pwd_id": r.pwd_id, "passcode": r.passcode})).await {
            Ok((status, body, _)) if response_ok(status, &body) => parse_share_token(&body),
            _ => String::new(),
        }
    };
    if stoken.is_empty() {
        return guest_failed("分享不可用（游客取 token 失败）");
    }

    let sel = selected_file_of(selected_file);
    // 对齐上游 f633acfa782a：从推送目录选中的文件只按原 ID 补取令牌，
    // 不能回退到其他同名视频；缺 token 时仍须读树按 fid 精确补取。
    let (fid, file_token, size) = if let Some(f) = sel {
        if !f.token.is_empty() {
            (f.fid, f.token, f.size)
        } else {
            match read_cloud_tree(&c, "quark", QUARK_API, "ucpro", &r.pwd_id, &stoken, &r.dir_fid).await {
                Ok(tree) => match locate_selected_by_id(&tree, &f.fid) {
                    Some(located) if !located.token.is_empty() => {
                        (located.fid, located.token, located.size)
                    }
                    _ => return guest_failed("分享内未定位到目标文件（可能已失效或集数不匹配）"),
                },
                Err(e) => return guest_failed(&format!("读取夸克分享目录失败（{}）", guest_clip(&e, 60))),
            }
        }
    } else if !r.file_id.is_empty() && !r.file_token.is_empty() {
        (r.file_id.clone(), r.file_token.clone(), 0)
    } else {
        match read_cloud_tree(&c, "quark", QUARK_API, "ucpro", &r.pwd_id, &stoken, &r.dir_fid).await {
            Ok(tree) => {
                let prefer = if !episode_name.trim().is_empty() {
                    episode_name.trim()
                } else {
                    &r.name
                };
                match pick_guest_share_file(&tree, &r.file_id, prefer) {
                    Some(f) => (f.fid, f.token, f.size),
                    None => return guest_failed("分享内未定位到目标文件（可能已失效或集数不匹配）"),
                }
            }
            Err(e) => return guest_failed(&format!("读取夸克分享目录失败（{}）", guest_clip(&e, 60))),
        }
    };
    if fid.is_empty() {
        return guest_failed("目标文件 fid 为空");
    }
    if file_token.is_empty() {
        return guest_failed("目标文件缺少分享令牌");
    }

    let rich_url = format!(
        "{QUARK_RICH_PREVIEW}?fid={fid}&fid_token={file_token}&fr=h5&pr=ucpro&pwd_id={}&stoken={stoken}",
        r.pwd_id
    );
    let mut rich_headers = api_headers("quark");
    rich_headers.insert("Origin".into(), "https://vt.quark.cn".into());
    rich_headers.insert("x-clouddrive-st".into(), "null".into());
    rich_headers.insert("Referer".into(), "https://vt.quark.cn/".into());
    let mut url = match guest_get(&c, &rich_url, &rich_headers).await {
        Ok((status, body, ct)) if !ct.to_lowercase().contains("text/html") && response_ok(status, &body) => {
            parse_rich_preview_url(&body)
        }
        _ => String::new(),
    };
    if url.is_empty() {
        for (base, fr, site) in QUARK_VIDEO_ATTEMPTS {
            let vurl = format!(
                "{base}/share/sharepage/video/preview?fid={fid}&fid_token={file_token}&fr={fr}\
&pr=ucpro&pwd_id={}&stoken={stoken}&resolution=low,normal,high,super,2k,4k\
&supports=fmp4,m3u8,dolby_vision",
                r.pwd_id
            );
            let mut vh = api_headers("quark");
            vh.insert("Origin".into(), (*site).into());
            vh.insert("Referer".into(), format!("{site}/"));
            vh.insert("x-clouddrive-st".into(), "null".into());
            if let Ok((_status, body, ct)) = guest_get(&c, &vurl, &vh).await {
                if !ct.to_lowercase().contains("text/html") {
                    let picked = pick_video_preview_url(&body);
                    if !picked.is_empty() && !picked.to_lowercase().contains(".m3u8") {
                        url = picked;
                        break;
                    }
                    if url.is_empty() {
                        url = picked;
                    }
                }
            }
        }
    }
    if url.is_empty() {
        return guest_failed("未取到免登录直链（接口拒绝或分享受限）");
    }
    if validate {
        if let Err(reason) = validate_guest_url(&c, &url, "quark", size).await {
            return guest_failed(&format!("免登录直链不可用（{reason}）"));
        }
    }
    guest_ok(&url, "quark")
}

/// 下载接口尝试四组 `(query, tokenField)`，任一成功即返回。
async fn uc_download(
    c: &reqwest::Client,
    pwd_id: &str,
    stoken: &str,
    fid: &str,
    fid_token: &str,
) -> String {
    let mut headers = api_headers("uc");
    headers.insert("Content-Type".into(), "application/json".into());
    for (query, field) in UC_DOWNLOAD_ATTEMPTS {
        let url = format!("{UC_API}/file/download?{query}");
        let body = json!({
            "fids": [fid],
            (*field): [fid_token],
            "pwd_id": pwd_id,
            "stoken": stoken,
            "speedup_session": "",
        });
        if let Ok((status, text, ct)) = guest_post(c, &url, &headers, &body).await {
            if ct.to_lowercase().contains("text/html") || status != 200 {
                continue;
            }
            let got = parse_uc_download_url(&text);
            if !got.is_empty() {
                return got;
            }
        }
    }
    String::new()
}

/// UC 游客态三步取链（对齐 `resolveUcGuest`）。
pub async fn resolve_uc_guest(
    text: &str,
    selected_file: Option<&Value>,
    episode_name: &str,
    validate: bool,
) -> Value {
    let _guard = chain().lock().await;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return guest_failed("播放地址为空");
    }
    let Some((pwd_id, passcode, file_id, name)) = extract_uc_share(trimmed) else {
        return guest_failed("未识别 UC 分享");
    };
    if pwd_id.is_empty() {
        return guest_failed("分享 ID 为空");
    }
    let Ok(c) = client() else {
        return guest_failed("无法创建网络客户端");
    };
    let mut headers = api_headers("uc");
    headers.insert("Content-Type".into(), "application/json".into());
    let stoken = match guest_post(
        &c,
        &format!("{UC_API}/share/sharepage/token?pr=UCBrowser&fr=pc"),
        &headers,
        &json!({"pwd_id": pwd_id, "passcode": passcode}),
    )
    .await
    {
        Ok((status, body, _)) if response_ok(status, &body) => parse_share_token(&body),
        _ => String::new(),
    };
    if stoken.is_empty() {
        return guest_failed("分享不可用（游客取 token 失败）");
    }

    let sel = selected_file_of(selected_file);
    let compound_token = uc_compound_token(trimmed);
    let mut fid = sel.as_ref().map(|f| f.fid.clone()).unwrap_or_else(|| file_id.clone());
    let mut file_token = sel
        .as_ref()
        .map(|f| f.token.clone())
        .unwrap_or_else(|| compound_token.clone());
    let mut size = sel.as_ref().map(|f| f.size).unwrap_or(0);
    let mut prefer = sel
        .as_ref()
        .map(|f| f.name.clone())
        .unwrap_or_else(|| if !episode_name.trim().is_empty() { episode_name.trim().to_string() } else { name.clone() });

    let mut url = if !fid.is_empty() && !file_token.is_empty() {
        uc_download(&c, &pwd_id, &stoken, &fid, &file_token).await
    } else {
        String::new()
    };
    if url.is_empty() && (sel.is_none() || file_token.is_empty()) {
        match read_cloud_tree(&c, "uc", UC_API, "UCBrowser", &pwd_id, &stoken, "0").await {
            Ok(tree) => {
                // 对齐上游 f633acfa782a：选中文件只按原 fid 补取令牌，不回退同名视频。
                let located = if let Some(ref selected) = sel {
                    locate_selected_by_id(&tree, &selected.fid)
                } else {
                    pick_guest_share_file(&tree, &fid, &prefer)
                };
                match located {
                    Some(f) => {
                        fid = f.fid;
                        file_token = f.token;
                        size = f.size;
                        prefer = f.name;
                    }
                    None => return guest_failed("分享内未定位到目标文件（可能已失效或集数不匹配）"),
                }
                if file_token.is_empty() {
                    return guest_failed(&format!(
                        "目标文件「{}」缺少分享令牌",
                        guest_clip(&prefer, 30)
                    ));
                }
                url = uc_download(&c, &pwd_id, &stoken, &fid, &file_token).await;
            }
            Err(e) => return guest_failed(&format!("读取 UC 分享目录失败（{}）", guest_clip(&e, 60))),
        }
    }
    if url.is_empty() {
        return guest_failed("未取到免登录直链（接口拒绝或分享受限）");
    }
    if validate {
        if let Err(reason) = validate_guest_url(&c, &url, "uc", size).await {
            return guest_failed(&format!("免登录直链不可用（{reason}）"));
        }
    }
    guest_ok(&url, "uc")
}

/// 供 `netdisk.rs::resolve_share` 列分享目录使用（游客态，不取播放地址）。
pub async fn list_guest_share(provider: &str, text: &str) -> Result<Vec<super::netdisk::ShareFile>, String> {
    let trimmed = text.trim();
    let (api, client_name, pwd_id, stoken) = if provider.eq_ignore_ascii_case("uc") {
        let (pwd, pass, _, _) = extract_uc_share(trimmed).ok_or("未识别 UC 分享")?;
        let c = client()?;
        let mut h = api_headers("uc");
        h.insert("Content-Type".into(), "application/json".into());
        let (status, body, _) = guest_post(
            &c,
            &format!("{UC_API}/share/sharepage/token?pr=UCBrowser&fr=pc"),
            &h,
            &json!({"pwd_id": pwd, "passcode": pass}),
        )
        .await
        .map_err(|e| e.to_string())?;
        let token = if response_ok(status, &body) {
            parse_share_token(&body)
        } else {
            String::new()
        };
        if token.is_empty() {
            return Err("无法打开 UC 分享，请检查链接和提取码".into());
        }
        (UC_API, "UCBrowser", pwd, token)
    } else {
        let r = super::drive_rules::extract_quark_share(trimmed).ok_or("未识别夸克分享")?;
        let c = client()?;
        let mut h = api_headers("quark");
        h.insert("Content-Type".into(), "application/json; charset=utf-8".into());
        let token = if !r.stoken.is_empty() {
            r.stoken.clone()
        } else {
            let (status, body, _) = guest_post(
                &c,
                &format!("{QUARK_API}/share/sharepage/token?pr=ucpro&fr=pc"),
                &h,
                &json!({"pwd_id": r.pwd_id, "passcode": r.passcode}),
            )
            .await
            .map_err(|e| e.to_string())?;
            let t = if response_ok(status, &body) { parse_share_token(&body) } else { String::new() };
            t
        };
        if token.is_empty() {
            return Err("无法打开夸克分享，请检查链接和提取码".into());
        }
        (QUARK_API, "ucpro", r.pwd_id, token)
    };
    let c = client()?;
    let root = if provider.eq_ignore_ascii_case("quark") {
        super::drive_rules::extract_quark_share(trimmed)
            .map(|r| r.dir_fid)
            .unwrap_or_default()
    } else {
        String::new()
    };
    let files = read_cloud_tree(&c, provider, api, client_name, &pwd_id, &stoken, &root).await?;
    Ok(files
        .into_iter()
        .map(|f| super::netdisk::ShareFile {
            name: f.name,
            fid: f.fid,
            size: f.size,
            is_dir: false,
            download_url: String::new(),
            headers: BTreeMap::new(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_token_and_download_url_parsing() {
        assert_eq!(parse_share_token(r#"{"code":0,"data":{"stoken":"abc"}}"#), "abc");
        assert_eq!(parse_share_token(r#"{"code":401,"data":{"stoken":"abc"}}"#), "");
        assert_eq!(
            parse_uc_download_url(r#"{"code":0,"data":[{"download_url":"https://x.test/a.mp4"}]}"#),
            "https://x.test/a.mp4"
        );
        assert_eq!(
            parse_rich_preview_url(r#"{"code":0,"data":{"download_url":"https://v.test/b.mp4"}}"#),
            "https://v.test/b.mp4"
        );
    }

    #[test]
    fn pick_file_guards_against_guessing() {
        let a = GuestShareFile { fid: "f1".into(), token: "t1".into(), name: "第1集.mp4".into(), size: 10 };
        let b = GuestShareFile { fid: "f2".into(), token: "t2".into(), name: "第2集.mp4".into(), size: 20 };
        let all = vec![a.clone(), b.clone()];
        assert_eq!(pick_guest_share_file(&all, "f2", ""), Some(b));
        assert_eq!(pick_guest_share_file(&all, "", "第1集.mp4"), Some(a.clone()));
        assert_eq!(pick_guest_share_file(&all, "missing", "第3集"), None);
        assert_eq!(pick_guest_share_file(&all[..1], "", ""), Some(a));
    }

    #[test]
    fn play_headers_never_carry_cookie() {
        let q = play_headers("quark");
        let u = play_headers("uc");
        assert!(!q.contains_key("Cookie"));
        assert!(!q.contains_key("Referer"));
        assert_eq!(q["User-Agent"], GUEST_BROWSER_UA);
        assert!(!u.contains_key("Cookie"));
        assert_eq!(u["Referer"], "https://drive.uc.cn/");
        assert_eq!(u["User-Agent"], GUEST_CLIENT_UA);
    }

    #[test]
    fn range_probe_decision() {
        assert_eq!(validate_guest_media_url_decision(206, "video/mp4", 0, 1000), None);
        assert_eq!(validate_guest_media_url_decision(200, "video/mp4", 1000, 1000), None);
        assert_eq!(
            validate_guest_media_url_decision(200, "video/mp4", 500, 1000),
            Some("大小不符（500 ≠ 1000）".into())
        );
        assert!(validate_guest_media_url_decision(200, "text/html", 0, 0).is_some());
        assert!(validate_guest_media_url_decision(403, "video/mp4", 0, 0).is_some());
    }

    #[test]
    fn uc_compound_and_share_extraction() {
        let raw = "第1集__0123456789abcdef0123456789abcdef+abc1234567890+0123456789abcdef0123456789abcdef";
        assert_eq!(
            uc_compound_token(raw),
            "0123456789abcdef0123456789abcdef"
        );
        assert_eq!(
            extract_uc_share("https://drive.uc.cn/s/abc123?pwd=8888"),
            Some(("abc123".into(), "8888".into(), String::new(), String::new()))
        );
        let (pwd, _, fid, name) = extract_uc_share(raw).unwrap();
        assert_eq!(pwd, "abc1234567890");
        assert_eq!(fid, "0123456789abcdef0123456789abcdef");
        assert_eq!(name, "第1集");
    }

    #[test]
    fn video_preview_prefers_non_m3u8() {
        let body = r#"{"code":0,"data":{"a":"https://dl-c-1.example.com/x.m3u8","b":"https://drive.quark.cn/raw.mp4"}}"#;
        assert_eq!(pick_video_preview_url(body), "https://drive.quark.cn/raw.mp4");
        let body2 = r#"{"code":0,"data":{"a":"https://dl-c-1.example.com/x.m3u8"}}"#;
        assert_eq!(pick_video_preview_url(body2), "https://dl-c-1.example.com/x.m3u8");
    }

    #[test]
    fn located_selected_file_never_falls_back_to_same_name() {
        let tree = vec![
            GuestShareFile { fid: "f1".into(), token: "t1".into(), name: "第01集.mp4".into(), size: 100 },
            GuestShareFile { fid: "f2".into(), token: "t2".into(), name: "第01集.mp4".into(), size: 200 },
        ];
        let found = locate_selected_by_id(&tree, "f2").unwrap();
        assert_eq!(found.token, "t2");
        assert!(locate_selected_by_id(&tree, "missing").is_none());
        assert!(locate_selected_by_id(&tree, "").is_none());
    }
}
