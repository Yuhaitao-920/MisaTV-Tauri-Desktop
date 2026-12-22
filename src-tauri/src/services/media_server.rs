//! 媒体服务器（Emby / Jellyfin）REST 客户端。
//! 对齐上游 lib/services/media/media_server_service.dart：
//! 测试连接、列媒体库、列项目、列剧集、拼图片与直链地址。

use serde::{Deserialize, Serialize};

use crate::models::MediaServer;

/// URL 编码（使用工程已有的 percent-encoding）。
fn enc(value: &str) -> String {
    percent_encoding::utf8_percent_encode(value, percent_encoding::NON_ALPHANUMERIC).to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaLibrary {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaItem {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub series_name: String,
    #[serde(default)]
    pub season_number: i32,
    #[serde(default)]
    pub episode_number: i32,
    #[serde(default)]
    pub played: bool,
    #[serde(default)]
    pub position_ms: i64,
    #[serde(default)]
    pub is_series: bool,
    #[serde(default)]
    pub is_playable: bool,
}

fn client() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(30))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())
}

fn base(server: &MediaServer) -> String {
    server.base_url.trim_end_matches('/').to_string()
}

/// 统一带 api_key 参数的 GET JSON。
async fn get_json(server: &MediaServer, path: &str) -> Result<serde_json::Value, String> {
    let url = format!("{}{}", base(server), path);
    let mut req = client()?.get(&url).header("User-Agent", "MisaTV/1.0");
    if !server.api_key.trim().is_empty() {
        req = req.query(&[("api_key", server.api_key.trim())]);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("连接媒体服务器失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("媒体服务器返回 {}", resp.status()));
    }
    resp.json::<serde_json::Value>()
        .await
        .map_err(|e| format!("解析媒体服务器响应失败: {e}"))
}

fn strv(v: Option<&serde_json::Value>) -> String {
    v.and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn parse_item(v: &serde_json::Value) -> MediaItem {
    let kind = strv(v.get("Type"));
    let is_series = kind == "Series" || kind == "Show";
    let is_playable = matches!(kind.as_str(), "Movie" | "Episode" | "Video");
    let year = strv(v.get("ProductionYear"));
    let subtitle = if year.is_empty() { strv(v.get("Overview")) } else { year };
    MediaItem {
        id: strv(v.get("Id")),
        name: strv(v.get("Name")),
        subtitle,
        series_name: strv(v.get("SeriesName")),
        season_number: v.get("SeasonNumber").and_then(|x| x.as_i64()).unwrap_or(0) as i32,
        episode_number: v.get("EpisodeNumber").and_then(|x| x.as_i64()).unwrap_or(0) as i32,
        played: v.get("UserData").and_then(|u| u.get("Played")).and_then(|x| x.as_bool()).unwrap_or(false),
        position_ms: v
            .get("UserData")
            .and_then(|u| u.get("PlaybackPositionTicks"))
            .and_then(|x| x.as_i64())
            .map(|t| t / 10_000)
            .unwrap_or(0),
        kind,
        is_series,
        is_playable,
    }
}

/// 测试连接：GET /System/Info。
pub async fn test(server: &MediaServer) -> Result<ServerInfo, String> {
    let v = get_json(server, "/System/Info").await?;
    Ok(ServerInfo {
        name: strv(v.get("ServerName")),
        version: strv(v.get("Version")),
    })
}

/// 列媒体库：Jellyfin /Library/SelectableMediaFolders，Emby 回退 /Library/VirtualFolders。
pub async fn libraries(server: &MediaServer) -> Result<Vec<MediaLibrary>, String> {
    for path in [
        "/Library/SelectableMediaFolders",
        "/Library/VirtualFolders",
    ] {
        if let Ok(v) = get_json(server, path).await {
            if let Some(arr) = v.as_array() {
                let list: Vec<MediaLibrary> = arr
                    .iter()
                    .map(|x| MediaLibrary {
                        id: strv(x.get("Id")),
                        name: strv(x.get("Name")),
                    })
                    .filter(|x| !x.id.is_empty())
                    .collect();
                if !list.is_empty() {
                    return Ok(list);
                }
            }
        }
    }
    Err("未读取到媒体库".into())
}

/// 列项目：GET /Items（可指定 ParentId 与 SearchTerm）。
pub async fn items(
    server: &MediaServer,
    parent_id: &str,
    search: &str,
) -> Result<Vec<MediaItem>, String> {
    let mut query: Vec<(String, String)> = vec![
        ("Recursive".into(), "true".into()),
        ("Limit".into(), "300".into()),
    ];
    if !search.is_empty() {
        query.push(("SearchTerm".into(), search.to_string()));
    } else if !parent_id.is_empty() {
        query.push(("ParentId".into(), parent_id.to_string()));
    }
    if !server.user_id.trim().is_empty() {
        query.push(("UserId".into(), server.user_id.trim().to_string()));
    }
    let qs = query
        .iter()
        .map(|(k, v)| format!("{}={}", k, enc(v)))
        .collect::<Vec<_>>()
        .join("&");
    let v = get_json(server, &format!("/Items?{qs}")).await?;
    Ok(v.get("Items")
        .and_then(|x| x.as_array())
        .map(|arr| arr.iter().map(parse_item).collect())
        .unwrap_or_default())
}

/// 列剧集：GET /Shows/{id}/Episodes。
pub async fn episodes(server: &MediaServer, series_id: &str) -> Result<Vec<MediaItem>, String> {
    let mut path = format!("/Shows/{}/Episodes?Recursive=true", enc(series_id));
    if !server.user_id.trim().is_empty() {
        path.push_str(&format!("&UserId={}", enc(server.user_id.trim())));
    }
    let v = get_json(server, &path).await?;
    Ok(v.get("Items")
        .and_then(|x| x.as_array())
        .map(|arr| arr.iter().map(parse_item).collect())
        .unwrap_or_default())
}

/// 图片地址：GET /Items/{id}/Images/Primary。
pub fn image_url(server: &MediaServer, item: &MediaItem) -> String {
    if item.id.is_empty() {
        return String::new();
    }
    let mut url = format!(
        "{}/Items/{}/Images/Primary?MaxWidth=300&Quality=80",
        base(server),
        enc(&item.id)
    );
    if !server.api_key.trim().is_empty() {
        url.push_str(&format!("&api_key={}", enc(server.api_key.trim())));
    }
    url
}

/// 直链播放地址：GET /Items/{id}/file。
pub fn stream_url(server: &MediaServer, item: &MediaItem) -> String {
    let mut url = format!("{}/Items/{}/file", base(server), enc(&item.id));
    if !server.api_key.trim().is_empty() {
        url.push_str(&format!("?api_key={}", enc(server.api_key.trim())));
    }
    url
}

/// 生成 16 字节十六进制随机设备 id（对齐上游 _randomId）。
fn random_device_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    // 混合时间低位与进程地址，足够作为设备标识（非安全凭据）。
    let seed = nanos ^ (std::process::id() as u128).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    format!("{:032x}", seed as u128)
}

/// 构造 Emby/Jellyfin 标准 Authorization 头（对齐上游 _authorization）。
/// 用标准头而非 api_key 查询串，取流中继跨域重定向到对象存储时可剥离凭据。
fn authorization(server: &MediaServer, device_id: &str) -> Result<String, String> {
    let token = server.api_key.trim();
    if token.chars().any(|c| c == '"' || c == '\\' || (c as u32) < 0x20) {
        return Err("媒体服务器令牌格式错误，请重新登录".into());
    }
    let scheme = if server.kind.eq_ignore_ascii_case("emby") { "Emby" } else { "MediaBrowser" };
    let version = env!("CARGO_PKG_VERSION");
    let mut value = format!(
        "{} Client=\"MisaTV\", Device=\"MisaTV\", DeviceId=\"{}\", Version=\"{}\"",
        scheme, device_id, version
    );
    if !token.is_empty() {
        value.push_str(&format!(", Token=\"{}\"", token));
    }
    Ok(value)
}

/// 账号密码登录（对齐上游 signIn）：POST /Users/AuthenticateByName，
/// 仅提交到用户指定的 HTTPS 端点或本机，不跟随重定向，只取回 token 与用户 id。
pub async fn sign_in(
    server: &MediaServer,
    username: &str,
    password: &str,
) -> Result<MediaServer, String> {
    let root = reqwest::Url::parse(server.base_url.trim())
        .map_err(|e| format!("服务器地址无效: {e}"))?;
    if !root.has_host() || root.host_str().unwrap_or("").is_empty() {
        return Err("请填写不含账号、参数和片段的服务器地址".into());
    }
    if !root.username().is_empty() || !root.password().unwrap_or("").is_empty() {
        return Err("请填写不含账号、参数和片段的服务器地址".into());
    }
    if root.query().is_some() || root.fragment().is_some() {
        return Err("请填写不含账号、参数和片段的服务器地址".into());
    }
    let host = root.host_str().unwrap_or("");
    let local = matches!(host, "127.0.0.1" | "::1" | "localhost");
    if root.scheme() != "https" && !(root.scheme() == "http" && local) {
        return Err("账号登录需要 HTTPS 地址。本地 HTTP 服务器请使用 API Key".into());
    }
    let name = username.trim();
    if name.is_empty() {
        return Err("请填写用户名".into());
    }
    let device_id = random_device_id();
    let auth = authorization(server, &device_id)?;
    let url = format!("{}/Users/AuthenticateByName", base(server));
    // 账号密码只提交到用户指定的端点，不跟随重定向。
    let no_redirect = crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(12))
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())?;
    let resp = no_redirect
        .post(&url)
        .header("Content-Type", "application/json; charset=utf-8")
        .header("Accept", "application/json")
        .header("Authorization", auth)
        .json(&serde_json::json!({ "Username": name, "Pw": password }))
        .send()
        .await
        .map_err(|_| "登录失败，请检查服务器地址、证书和网络".to_string())?;
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("登录失败，请核对服务器地址和账号（HTTP {status}）"));
    }
    let data: serde_json::Value = resp
        .json()
        .await
        .map_err(|_| "登录响应不是有效的 JSON".to_string())?;
    let token = strv(data.get("AccessToken"));
    let user = data.get("User");
    let user_id = user.map(|u| strv(u.get("Id"))).unwrap_or_default();
    let user_name = user.map(|u| strv(u.get("Name"))).unwrap_or_default();
    if token.trim().is_empty() || user_id.is_empty() {
        return Err("登录响应缺少有效的访问令牌或用户 ID".into());
    }
    Ok(MediaServer {
        id: server.id.clone(),
        kind: server.kind.clone(),
        name: server.name.clone(),
        base_url: server.base_url.clone(),
        api_key: token.trim().to_string(),
        user_id,
        user_name: if user_name.is_empty() { name.to_string() } else { user_name },
    })
}

/// 播放解析结果：源地址 + 需透传给播放器的请求头（对齐上游 PlayResult）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedPlayback {
    pub url: String,
    pub headers: std::collections::HashMap<String, String>,
    /// 媒体服务器外挂字幕流（对齐上游 MediaStreams 的 SubtitleSidecar）。
    #[serde(default)]
    pub sidecars: Vec<super::subtitle_sidecar_rules::SubtitleSidecar>,
}

/// 按集解析真实播放源（对齐上游 resolveEpisode）：先请求 PlaybackInfo，
/// 挑可直接播放的媒体源，再用标准 Authorization 头拼 /Videos/{id}/stream。
pub async fn resolve_episode(server: &MediaServer, entry_url: &str) -> Result<ResolvedPlayback, String> {
    let root = reqwest::Url::parse(server.base_url.trim())
        .map_err(|e| format!("服务器地址无效: {e}"))?;
    let entry = reqwest::Url::parse(entry_url)
        .map_err(|_| "媒体服务器或条目标识无效，请重新选择".to_string())?;
    let root_origin = root.origin().ascii_serialization();
    let entry_origin = entry.origin().ascii_serialization();
    if root_origin != entry_origin || !entry.username().is_empty() || entry.password().is_some() {
        return Err("媒体服务器或条目标识无效，请重新选择".into());
    }
    // 从 stream_url 生成的 /Items/{id}/file 路径里取条目 id。
    let item_id = entry
        .path_segments()
        .and_then(|mut segs| {
            let mut prev = "";
            loop {
                match segs.next() {
                    None => break None,
                    Some(s) if prev.eq_ignore_ascii_case("Items") => break Some(s.to_string()),
                    Some(s) => prev = s,
                }
            }
        })
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "媒体服务器或条目标识无效，请重新选择".to_string())?;

    let user_id = if !server.user_id.trim().is_empty() {
        server.user_id.trim().to_string()
    } else {
        String::new()
    };
    let path = format!("/Items/{}/PlaybackInfo", enc(&item_id));
    // Emby 且无 userId 时用 POST（允许省略 UserId），绝不猜测其他用户 id。
    let info: serde_json::Value = if server.kind.eq_ignore_ascii_case("emby") && user_id.is_empty() {
        let url = format!("{}{}", base(server), path);
        let auth = authorization(server, &random_device_id())?;
        let resp = client()?
            .post(&url)
            .header("Authorization", auth)
            .json(&serde_json::json!({ "IsPlayback": true }))
            .send()
            .await
            .map_err(|e| format!("请求 PlaybackInfo 失败: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("PlaybackInfo 返回 {}", resp.status()));
        }
        resp.json().await.map_err(|e| format!("解析 PlaybackInfo 失败: {e}"))?
    } else {
        let mut query = String::new();
        if !user_id.is_empty() {
            query = format!("?UserId={}", enc(&user_id));
        }
        get_json(server, &format!("{path}{query}")).await?
    };

    let mut source: Option<&serde_json::Value> = None;
    if let Some(sources) = info.get("MediaSources").and_then(|x| x.as_array()) {
        for cand in sources {
            let id = strv(cand.get("Id"));
            if id.is_empty() || cand.get("RequiresOpening").and_then(|x| x.as_bool()).unwrap_or(false) {
                continue;
            }
            let direct = cand.get("SupportsDirectPlay").and_then(|x| x.as_bool()).unwrap_or(false)
                || cand.get("SupportsDirectStream").and_then(|x| x.as_bool()).unwrap_or(false);
            if source.is_none() || direct {
                source = Some(cand);
                if direct { break; }
            }
        }
    }
    let source = source.ok_or_else(|| "服务器未返回可直接播放的媒体源，请检查播放权限".to_string())?;
    let container = strv(source.get("Container")).split(',').next().unwrap_or("").trim().to_lowercase();
    let ext = if !container.is_empty() && container.len() <= 12 && container.chars().all(|c| c.is_ascii_alphanumeric()) {
        format!(".{container}")
    } else {
        String::new()
    };
    let session = strv(info.get("PlaySessionId"));
    let session = if session.is_empty() { random_device_id() } else { session };
    let source_id = strv(source.get("Id"));
    let mut stream = reqwest::Url::parse(&format!(
        "{}/Videos/{}/stream{}",
        base(server),
        enc(&item_id),
        ext
    )).map_err(|e| format!("拼接受流地址失败: {e}"))?;
    stream.query_pairs_mut()
        .append_pair("Static", "true")
        .append_pair("MediaSourceId", &source_id)
        .append_pair("PlaySessionId", &session);
    let auth = authorization(server, &random_device_id())?;
    let mut headers = std::collections::HashMap::new();
    headers.insert("Authorization".to_string(), auth.clone());
    let sidecars = super::subtitle_sidecar_rules::media_server_sidecars(
        &base(server), &item_id, source, &auth,
    );
    Ok(ResolvedPlayback { url: stream.to_string(), headers, sidecars })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_item_kind() {
        let v: serde_json::Value = serde_json::from_str(
            r#"{"Id":"1","Name":"电影","Type":"Movie","ProductionYear":"2024","UserData":{"Played":true}}"#,
        )
        .unwrap();
        let item = parse_item(&v);
        assert_eq!(item.id, "1");
        assert!(item.is_playable);
        assert!(!item.is_series);
        assert!(item.played);
        assert_eq!(item.subtitle, "2024");
    }

    #[test]
    fn authorization_header_format() {
        let server = MediaServer {
            id: "m1".into(), kind: "jellyfin".into(), name: "J".into(),
            base_url: "https://media.test".into(), api_key: "tok123".into(),
            user_id: "u1".into(), user_name: "alice".into(),
        };
        let auth = authorization(&server, "abcdef0123456789abcdef0123456789").unwrap();
        assert!(auth.starts_with("MediaBrowser Client=\"MisaTV\""), "{auth}");
        assert!(auth.contains("DeviceId=\"abcdef0123456789abcdef0123456789\""), "{auth}");
        assert!(auth.contains("Token=\"tok123\""), "{auth}");
        // Emby 用 Emby scheme。
        let emby = MediaServer { kind: "emby".into(), ..server };
        assert!(authorization(&emby, "d").unwrap().starts_with("Emby "));
    }

    #[test]
    fn authorization_rejects_bad_token() {
        let server = MediaServer {
            id: "m1".into(), kind: "jellyfin".into(), name: "J".into(),
            base_url: "https://media.test".into(), api_key: "bad\"token".into(),
            user_id: String::new(), user_name: String::new(),
        };
        assert!(authorization(&server, "d").is_err());
    }

    #[test]
    fn random_device_id_is_32_hex() {
        let id = random_device_id();
        assert_eq!(id.len(), 32);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
