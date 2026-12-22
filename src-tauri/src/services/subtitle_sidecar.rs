//! 随片字幕网络层（对齐上游 `lib/services/subtitle/sidecar.dart` 的 `_download` / `alistSidecars`）。
//! 纯规则（匹配、语言排序、蜘蛛字段解析、时间轴校验、本地/WebDAV/媒体服务器发现）
//! 见 `subtitle_sidecar_rules.rs`，本模块统一 re-export。

use std::path::Path;
use std::time::Duration;

pub use super::subtitle_sidecar_rules::*;
use super::subtitle_sidecar_rules::{decode_subtitle_bytes, safe_file_name, LIMIT};

use super::subtitle::{inspect_subtitle_health, SubtitleChoiceInfo, SubtitleDownloadResult};

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .danger_accept_invalid_certs(true)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

/// 读取随片字幕并落盘供 mpv `sub-add` 挂载。
/// 跨域跳转剥离认证头，最多 5 次跳转、4MB 限流，且必须有时间轴。
pub async fn load_sidecar(track: &SubtitleSidecar, app_dir: &Path) -> Result<SubtitleDownloadResult, String> {
    if track.allowed.as_ref().is_some_and(|f| !f()) {
        return Err("资源已失效".into());
    }
    let mut uri = valid_http_url(&track.url).ok_or_else(|| "无法读取字幕".to_string())?;
    let mut authenticated = true;
    let cli = client();
    let mut bytes: Vec<u8> = Vec::new();
    let mut loaded = false;
    for _ in 0..5 {
        if track.allowed.as_ref().is_some_and(|f| !f()) {
            return Err("资源已失效".into());
        }
        let mut req = cli.get(uri.clone());
        if authenticated {
            for (k, v) in &track.headers {
                req = req.header(k.as_str(), v.as_str());
            }
        }
        let resp = tokio::time::timeout(Duration::from_secs(10), req.send())
            .await
            .map_err(|_| "无法读取字幕".to_string())?
            .map_err(|_| "无法读取字幕".to_string())?;
        if resp.status().is_redirection() {
            let Some(loc) = resp.headers().get(reqwest::header::LOCATION).and_then(|v| v.to_str().ok()) else {
                return Err("无法读取字幕".into());
            };
            let next = uri.join(loc).map_err(|_| "无法读取字幕".to_string())?;
            if next.origin() != uri.origin() { authenticated = false; }
            uri = next;
            continue;
        }
        if resp.status().as_u16() != 200 {
            return Err("无法读取字幕".into());
        }
        if resp.content_length().unwrap_or(0) > LIMIT as u64 {
            return Err("文件过大".into());
        }
        use futures::StreamExt;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|_| "无法读取字幕".to_string())?;
            if bytes.len() + chunk.len() > LIMIT {
                return Err("文件过大".into());
            }
            bytes.extend_from_slice(&chunk);
        }
        loaded = true;
        break;
    }
    if !loaded {
        return Err("无法读取字幕".into());
    }
    if track.allowed.as_ref().is_some_and(|f| !f()) {
        return Err("资源已失效".into());
    }
    let text = decode_subtitle_bytes(&bytes);
    if !has_timeline(&text) {
        return Err("没有字幕时间轴".into());
    }
    let format = SubtitleSidecar::extension(&track.name).unwrap_or("srt").to_string();
    let dir = app_dir.join("subtitles");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建字幕目录失败: {e}"))?;
    let nonce = format!("{:x}", md5::compute(format!("{}\0{}", track.url, bytes.len())));
    let path = dir.join(format!("sidecar-{nonce}.{format}"));
    std::fs::write(&path, text.as_bytes()).map_err(|e| format!("写入字幕失败: {e}"))?;
    Ok(SubtitleDownloadResult {
        path: path.to_string_lossy().into_owned(),
        name: safe_file_name(&track.name),
        format: format.clone(),
        choices: vec![SubtitleChoiceInfo {
            name: safe_file_name(&track.name),
            format,
            byte_length: text.len(),
        }],
        health: inspect_subtitle_health(&text),
    })
}

/// AList / 小雅目录源：仅列当前目录，单独使用每个字幕自己的 sign（对齐 `alistSidecars`）。
pub async fn alist_sidecars(address: &str) -> Vec<SubtitleSidecar> {
    let Some(u) = valid_http_url(address) else { return Vec::new(); };
    let parts: Vec<String> = u.path_segments()
        .map(|segs| segs.map(str::to_string).collect())
        .unwrap_or_default();
    let Some(d) = parts.iter().position(|s| s == "d") else { return Vec::new(); };
    if d + 1 >= parts.len() || parts.iter().any(|s| s == ".." || s.contains('/') || s.contains('\\')) {
        return Vec::new();
    }
    let video = parts.last().cloned().unwrap_or_default();
    let folder = format!("/{}", parts[d + 1..parts.len() - 1].join("/"));
    let mut endpoint = u.clone();
    endpoint.set_path(&format!("{}/api/fs/list", parts[..d].join("/")));
    endpoint.set_query(None);
    let body = serde_json::json!({ "path": folder, "page": 1, "per_page": 0, "refresh": false });
    let resp = match tokio::time::timeout(Duration::from_secs(8), client().post(endpoint.clone()).json(&body).send()).await {
        Ok(Ok(r)) => r,
        _ => return Vec::new(),
    };
    if resp.status().as_u16() != 200 { return Vec::new(); }
    let Ok(bytes) = resp.bytes().await else { return Vec::new(); };
    if bytes.len() > LIMIT { return Vec::new(); }
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) else { return Vec::new(); };
    let Some(files) = json.get("data").and_then(|d| d.get("content")).and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for file in files {
        let Some(name) = file.get("name").and_then(serde_json::Value::as_str) else { continue; };
        if file.get("is_dir").and_then(serde_json::Value::as_bool).unwrap_or(false)
            || name.contains('/') || name.contains('\\')
            || !SubtitleSidecar::matches(&video, name) {
            continue;
        }
        let mut sub_url = endpoint.clone();
        let mut segs: Vec<String> = parts[..parts.len() - 1].to_vec();
        segs.push(name.to_string());
        sub_url.set_path(&format!("/{}", segs.join("/")));
        let mut q = sub_url.query_pairs_mut();
        q.clear();
        if let Some(sign) = file.get("sign").and_then(serde_json::Value::as_str) {
            if !sign.is_empty() { q.append_pair("sign", sign); }
        }
        drop(q);
        out.push(SubtitleSidecar::new(name.to_string(), sub_url.to_string()));
    }
    SubtitleSidecar::sort_tracks(&mut out);
    out
}

use url::Url;
fn valid_http_url(raw: &str) -> Option<Url> {
    let u = Url::parse(raw.trim()).ok()?;
    if !matches!(u.scheme(), "http" | "https") || u.host_str().unwrap_or("").is_empty() || !u.username().is_empty() {
        return None;
    }
    Some(u)
}
