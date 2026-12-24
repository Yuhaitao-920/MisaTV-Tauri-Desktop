//! 光鸭（光芽）云盘分享免登录解析（对齐上游 `lib/services/drive/guangya_share.dart`）。
//!
//! 全程不带 Cookie、不转存、不写用户网盘；只读分享：
//! 1. POST `/userres/v1/get_share_summary` → 标题与文件总数；
//! 2. POST `/userres/v1/get_share_access_token` → accessToken；
//! 3. POST `/userres/v1/get_share_page_files_list` 递归列目录（cursor 分页）；
//! 4. POST `/userres/v1/get_share_download_url` 取单文件播放地址，
//!    仅使用分享本身允许的 https 地址（不创建订单或转存任务），
//!    并经本机中继补游客 UA（不带 Cookie / Referer）。

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::drive_guest::GUEST_BROWSER_UA;
use super::netdisk::ShareFile;
use super::proxy_rules::url_encode;

const API: &str = "https://api.guangyapan.com/userres/v1";
const RELAY_BASE: &str = "http://127.0.0.1:9978";
const MAX_NODES: usize = 500;

/// 解析光鸭分享链接：`https://www.guangyapan.com/s/<shareId>?pwd=<code>`。
/// 返回 `(shareId, passcode)`；无法解析时返回 `None`。
pub fn parse_guangya_link(link: &str) -> Option<(String, String)> {
    let parsed = reqwest::Url::parse(link.trim()).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    if !host.ends_with("guangyapan.com") && !host.ends_with("guangya.cn") {
        return None;
    }
    let id = parsed
        .path_segments()?
        .find(|seg| !seg.trim().is_empty())?
        .trim()
        .to_string();
    let passcode = ["pwd", "code", "passcode", "password"]
        .iter()
        .find_map(|k| parsed.query_pairs().find(|(key, _)| key == k).map(|(_, v)| v.into_owned()))
        .unwrap_or_default();
    if id.is_empty() {
        return None;
    }
    Some((id, passcode))
}

fn guest_int(v: Option<&Value>) -> Option<i64> {
    match v {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_u64().map(|u| u as i64)),
        Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn guest_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

async fn post(action: &str, params: Value) -> Result<Value, String> {
    let url = format!("{API}/{action}");
    let resp = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?
        .post(url)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .header("User-Agent", GUEST_BROWSER_UA)
        .header("Origin", "https://www.guangyapan.com")
        .header("Referer", "https://www.guangyapan.com/")
        .json(&params)
        .send()
        .await
        .map_err(|e| format!("光鸭请求失败: {e}"))?;
    let status = resp.status().as_u16();
    let body: Value = resp.json().await.map_err(|e| format!("光鸭响应解析失败: {e}"))?;
    let code = guest_int(body.get("code")).unwrap_or(0);
    if status != 200 || code != 0 || !body.get("data").is_some_and(|v| v.is_object()) {
        let msg = match code {
            209 => "光鸭分享需要正确的提取码",
            200 | 201 | 202 => "光鸭分享已失效或已过期",
            _ => "光鸭暂未提供访问权限，请在官方分享页确认",
        };
        return Err(msg.to_string());
    }
    Ok(body.get("data").cloned().unwrap_or(Value::Null))
}

fn relay_guest_url(raw: &str) -> String {
    format!(
        "{RELAY_BASE}/?url={}&ua={}",
        url_encode(raw),
        url_encode(GUEST_BROWSER_UA)
    )
}

/// 递归列出光鸭分享目录并解析可播放文件。
pub async fn list_guangya_share(link: &str) -> Result<Vec<ShareFile>, String> {
    let (id, pwd) = parse_guangya_link(link)
        .ok_or_else(|| "无法从链接中识别光鸭分享 ID".to_string())?;
    let info = post("get_share_summary", json!({ "shareId": id })).await?;
    let mut token_params = json!({ "shareId": id });
    if !pwd.is_empty() {
        token_params["code"] = json!(pwd);
    }
    let session = post("get_share_access_token", token_params).await?;
    let token = guest_str(session.get("accessToken"));
    if token.is_empty() {
        return Err("无法打开光鸭分享，请确认提取码".into());
    }

    let mut queue: Vec<String> = vec![String::new()];
    let mut visited: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut out: Vec<ShareFile> = Vec::new();

    while let Some(dir) = queue.pop() {
        if !visited.insert(dir.clone()) {
            continue;
        }
        let mut cursor = String::new();
        loop {
            if out.len() >= MAX_NODES {
                break;
            }
            let mut params = json!({
                "parentId": dir,
                "accessToken": token,
                "orderBy": 0,
                "sortType": 0,
                "pageSize": 100,
            });
            if !cursor.is_empty() {
                params["cursor"] = json!(cursor);
            }
            let data = post("get_share_page_files_list", params).await?;
            let files = data.get("list").and_then(|v| v.as_array()).cloned().unwrap_or_default();
            if dir.is_empty() && cursor.is_empty() && files.is_empty()
                && guest_int(info.get("totalFileNum")).unwrap_or(0) > 0
                && data.get("hasMore").and_then(|v| v.as_bool()) != Some(true)
            {
                return Err(format!(
                    "光鸭分享摘要显示 {} 个文件，但当前目录暂未显示文件，请在官方分享页确认",
                    guest_int(info.get("totalFileNum")).unwrap_or(0)
                ));
            }
            for item in files.iter().filter(|v| v.is_object()) {
                let fid = guest_str(item.get("fileId"));
                let name = guest_str(item.get("fileName"));
                let size = guest_int(item.get("fileSize")).unwrap_or(0).max(0) as u64;
                let is_dir = guest_int(item.get("resType")) == Some(2);
                if fid.is_empty() {
                    continue;
                }
                if is_dir {
                    queue.push(fid);
                } else {
                    let mut download_url = String::new();
                    if let Ok(d) = post("get_share_download_url", json!({
                        "fileId": fid,
                        "accessToken": token,
                    })).await {
                        let raw = guest_str(d.get("downloadUrl"));
                        if let Ok(u) = reqwest::Url::parse(&raw) {
                            if u.scheme() == "https" && !u.host_str().unwrap_or("").is_empty() && u.username().is_empty() {
                                download_url = relay_guest_url(u.as_str());
                            }
                        }
                    }
                    out.push(ShareFile { name, fid, size, is_dir: false, download_url, headers: BTreeMap::new() });
                }
            }
            let has_more = data.get("hasMore").and_then(|v| v.as_bool()).unwrap_or(false);
            let next = guest_str(data.get("cursor"));
            if !has_more || next.is_empty() || next == cursor {
                break;
            }
            cursor = next;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_link_variants() {
        assert_eq!(
            parse_guangya_link("https://www.guangyapan.com/s/abc123?pwd=9527"),
            Some(("abc123".into(), "9527".into()))
        );
        assert_eq!(
            parse_guangya_link("https://www.guangyapan.com/share/xyz?code=8888"),
            Some(("xyz".into(), "8888".into()))
        );
        assert_eq!(parse_guangya_link("https://pan.quark.cn/s/abc123"), None);
    }

    #[test]
    fn guest_int_and_str() {
        assert_eq!(guest_int(Some(&json!(209))), Some(209));
        assert_eq!(guest_int(Some(&json!("42"))), Some(42));
        assert_eq!(guest_int(Some(&json!(null))), None);
        assert_eq!(guest_str(Some(&json!("  token-1 "))), "token-1");
    }
}
