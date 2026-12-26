//! 媒体服务器（Emby / Jellyfin）REST 客户端。
//! 对齐上游 1.7.2 `lib/services/media/media_server_service.dart`：
//! 测试连接、列媒体库、列项目、列剧集、拼图片与直链地址，
//! 凭据只走请求头（Authorization + X-Emby-Token），不拼进 URL / 日志；
//! 401/403 给出可操作中文提示，并支持把误填的用户名纠正为真实用户 ID。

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
    /// 上游 models/media_server.dart：CollectionType（movies / tvshows / music…）。
    #[serde(default)]
    pub collection_type: String,
}

/// `open_libraries` 的返回值：可能把误填的用户名纠正为服务器真实用户 ID。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedLibraries {
    pub server: MediaServer,
    pub libraries: Vec<MediaLibrary>,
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
    /// 上游 models/media_server.dart：SeriesId（剧集归属）。
    #[serde(default)]
    pub series_id: String,
    /// 上游 models/media_server.dart：DateLastMediaAdded（Unix 毫秒）。
    #[serde(default)]
    pub date_last_media_added: i64,
}

/// 带 HTTP 状态码的 API 失败，供 `open_libraries` 判定是否需要纠正用户 ID。
#[derive(Debug, Clone)]
pub struct ApiFailure {
    pub status: Option<u16>,
    pub message: String,
}

impl ApiFailure {
    fn message(message: impl Into<String>) -> Self {
        Self { status: None, message: message.into() }
    }
}

impl std::fmt::Display for ApiFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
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

/// 进程内稳定的设备身份（只用于 Authorization 头，不是凭据）。
fn device_id() -> &'static str {
    static DEVICE_ID: once_cell::sync::Lazy<String> = once_cell::sync::Lazy::new(random_device_id);
    &DEVICE_ID
}

/// 校验令牌格式（对齐上游 `_token`）。
fn token(server: &MediaServer) -> Result<String, ApiFailure> {
    let token = server.api_key.trim();
    if token.chars().any(|c| c == '"' || c == '\\' || (c as u32) < 0x20) {
        return Err(ApiFailure::message("媒体服务器令牌格式错误，请重新登录"));
    }
    Ok(token.to_string())
}

/// 构造 Emby/Jellyfin 标准 Authorization 头（对齐上游 `_authorization`）。
fn authorization(server: &MediaServer, device: &str) -> Result<String, ApiFailure> {
    let token = token(server)?;
    let scheme = if server.kind.eq_ignore_ascii_case("emby") { "Emby" } else { "MediaBrowser" };
    let version = env!("CARGO_PKG_VERSION");
    let mut value = format!(
        "{} Client=\"MisaTV\", Device=\"MisaTV\", DeviceId=\"{}\", Version=\"{}\"",
        scheme, device, version
    );
    if !token.is_empty() {
        value.push_str(&format!(", Token=\"{}\"", token));
    }
    Ok(value)
}

/// 与登录使用同一设备身份的 API 请求头（对齐上游 `_apiHeaders`）：
/// 同时携带标准 Authorization 与旧服务识别的 X-Emby-Token，部分 Jellyfin 已关闭旧认证。
fn api_headers(server: &MediaServer) -> Result<Vec<(String, String)>, ApiFailure> {
    let token = token(server)?;
    let auth = authorization(server, device_id())?;
    let mut headers = vec![("Accept".to_string(), "application/json".to_string())];
    if !token.is_empty() {
        headers.push(("Authorization".to_string(), auth));
        headers.push(("X-Emby-Token".to_string(), token));
    }
    Ok(headers)
}

/// 图片请求头（对齐上游 `imageHeaders`）：凭据只走请求头，不拼进地址。
pub fn image_headers(server: &MediaServer) -> Result<Vec<(String, String)>, ApiFailure> {
    let token = token(server)?;
    let mut headers = vec![("Accept".to_string(), "image/*".to_string())];
    if !token.is_empty() {
        if server.kind.eq_ignore_ascii_case("jellyfin") {
            headers.push(("Authorization".to_string(), format!("MediaBrowser Token=\"{token}\"")));
        } else {
            headers.push(("X-Emby-Token".to_string(), token));
        }
    }
    Ok(headers)
}

/// 401 / 403 具体中文提示（对齐上游 `_httpFailure`）。
fn http_failure(server: &MediaServer, status: u16) -> ApiFailure {
    let kind = if server.kind.eq_ignore_ascii_case("emby") { "Emby" } else { "Jellyfin" };
    let message = match status {
        401 if !server.user_name.trim().is_empty() => {
            format!("{kind} 认证失败（HTTP 401），请重新登录。")
        }
        401 => format!(
            "{kind} 认证失败（HTTP 401）。请使用账号登录，或检查 API Key 和用户 ID。用户 ID 应填写服务器分配的标识。"
        ),
        403 => format!("{kind} 拒绝访问（HTTP 403）。请检查该账号的媒体库权限。"),
        _ => format!("服务器返回 HTTP {status}"),
    };
    ApiFailure { status: Some(status), message }
}

/// 统一带认证头的 GET JSON；`path` 可自带查询串，`query` 追加额外参数。
async fn get_json(
    server: &MediaServer,
    path: &str,
    query: &[(&str, &str)],
) -> Result<serde_json::Value, ApiFailure> {
    let mut url = reqwest::Url::parse(&format!("{}{}", base(server), path))
        .map_err(|e| ApiFailure::message(format!("服务器地址无效: {e}")))?;
    if !query.is_empty() {
        let mut pairs = url.query_pairs_mut();
        for (k, v) in query {
            pairs.append_pair(k, v);
        }
    }
    let mut req = client()
        .map_err(|e| ApiFailure::message(e))?
        .get(url)
        .header("User-Agent", "MisaTV/1.0");
    for (k, v) in api_headers(server)? {
        req = req.header(k, v);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| ApiFailure::message(format!("连接媒体服务器失败: {e}")))?;
    let status = resp.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(http_failure(server, status));
    }
    resp.json::<serde_json::Value>()
        .await
        .map_err(|e| ApiFailure::message(format!("解析媒体服务器响应失败: {e}")))
}

fn strv(v: Option<&serde_json::Value>) -> String {
    v.and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn parse_library(v: &serde_json::Value) -> MediaLibrary {
    MediaLibrary {
        id: strv(v.get("Id")),
        name: strv(v.get("Name")),
        collection_type: v.get("CollectionType")
            .or_else(|| v.get("collectionType"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
    }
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
        // 上游 models/media_server.dart：ParentIndexNumber / IndexNumber 优先回退口径。
        season_number: v.get("SeasonNumber")
            .or_else(|| v.get("ParentIndexNumber"))
            .and_then(|x| x.as_i64())
            .unwrap_or(0) as i32,
        episode_number: v.get("EpisodeNumber")
            .or_else(|| v.get("IndexNumber"))
            .and_then(|x| x.as_i64())
            .unwrap_or(0) as i32,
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
        series_id: strv(v.get("SeriesId")),
        date_last_media_added: v.get("DateLastMediaAdded")
            .and_then(|x| x.as_i64())
            .unwrap_or(0),
    }
}

fn items_of(v: &serde_json::Value) -> Vec<&serde_json::Value> {
    if let Some(arr) = v.as_array() {
        return arr.iter().collect();
    }
    v.get("Items")
        .and_then(|x| x.as_array())
        .map(|arr| arr.iter().collect())
        .unwrap_or_default()
}

/// 测试连接：GET /System/Info。
pub async fn test(server: &MediaServer) -> Result<ServerInfo, String> {
    let v = get_json(server, "/System/Info", &[]).await.map_err(|e| e.message)?;
    Ok(ServerInfo {
        name: strv(v.get("ServerName")),
        version: strv(v.get("Version")),
    })
}

/// 列媒体库：有用户 ID 时优先 `/Users/{id}/Views`（对齐上游 `libraries`），
/// 否则回退 Jellyfin `/Library/SelectableMediaFolders` 与 Emby `/Library/VirtualFolders`。
pub async fn libraries(server: &MediaServer) -> Result<Vec<MediaLibrary>, ApiFailure> {
    let uid = server.user_id.trim();
    if !uid.is_empty() {
        let v = get_json(server, &format!("/Users/{}/Views", enc(uid)), &[]).await?;
        return Ok(items_of(&v).into_iter().map(parse_library).filter(|x| !x.id.is_empty()).collect());
    }
    for path in [
        "/Library/SelectableMediaFolders",
        "/Library/VirtualFolders",
    ] {
        if let Ok(v) = get_json(server, path, &[]).await {
            let list: Vec<MediaLibrary> = items_of(&v)
                .into_iter()
                .map(parse_library)
                .filter(|x| !x.id.is_empty())
                .collect();
            if !list.is_empty() {
                return Ok(list);
            }
        }
    }
    Err(ApiFailure::message("未读取到媒体库"))
}

/// 仅在服务器拒绝手填的用户标识后，用当前令牌核对是否误填了用户名。
/// 不枚举用户、不改用无用户限制的接口，也不使用 currentUser 的本地回退值。
/// 对齐上游 `openLibraries`。
pub async fn open_libraries(server: &MediaServer) -> Result<OpenedLibraries, String> {
    match libraries(server).await {
        Ok(list) => return Ok(OpenedLibraries { server: server.clone(), libraries: list }),
        Err(err) => {
            let entered = server.user_id.trim();
            let is_rejected = matches!(err.status, Some(400) | Some(401) | Some(404));
            let looks_like_username = !entered.is_empty()
                && !server.api_key.trim().is_empty()
                && server.user_name.trim().is_empty()
                && !(entered.len() == 32 && entered.chars().all(|c| c.is_ascii_hexdigit()));
            if !is_rejected || !looks_like_username {
                return Err(err.message);
            }
            let me = get_json(server, "/Users/Me", &[]).await;
            if let Ok(me) = me {
                let name = strv(me.get("Name"));
                let id = strv(me.get("Id"));
                if name == entered
                    && id != entered
                    && !id.is_empty()
                    && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                {
                    let corrected = MediaServer { user_id: id, ..server.clone() };
                    match libraries(&corrected).await {
                        Ok(list) => {
                            return Ok(OpenedLibraries { server: corrected, libraries: list });
                        }
                        Err(err2) => return Err(err2.message),
                    }
                }
            }
            Err(err.message)
        }
    }
}

/// 列项目：GET /Items（可指定 ParentId 与 SearchTerm）。
pub async fn items(
    server: &MediaServer,
    parent_id: &str,
    search: &str,
) -> Result<Vec<MediaItem>, String> {
    let mut query: Vec<(&str, String)> = vec![
        ("Recursive", "true".into()),
        ("Limit", "300".into()),
    ];
    if !search.is_empty() {
        query.push(("SearchTerm", search.to_string()));
    } else if !parent_id.is_empty() {
        query.push(("ParentId", parent_id.to_string()));
    }
    if !server.user_id.trim().is_empty() {
        query.push(("UserId", server.user_id.trim().to_string()));
    }
    let pairs: Vec<(&str, &str)> = query.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let v = get_json(server, "/Items", &pairs).await.map_err(|e| e.message)?;
    Ok(items_of(&v).into_iter().map(parse_item).collect())
}

/// 列剧集：GET /Shows/{id}/Episodes。
pub async fn episodes(server: &MediaServer, series_id: &str) -> Result<Vec<MediaItem>, String> {
    let mut query: Vec<(&str, String)> = vec![("Recursive", "true".into())];
    if !server.user_id.trim().is_empty() {
        query.push(("UserId", server.user_id.trim().to_string()));
    }
    let pairs: Vec<(&str, &str)> = query.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let v = get_json(server, &format!("/Shows/{}/Episodes", enc(series_id)), &pairs)
        .await
        .map_err(|e| e.message)?;
    Ok(items_of(&v).into_iter().map(parse_item).collect())
}

/// 图片地址：GET /Items/{id}/Images/Primary（认证由 `image_headers` 提供，不拼 api_key）。
pub fn image_url(server: &MediaServer, item: &MediaItem) -> String {
    if item.id.is_empty() {
        return String::new();
    }
    format!(
        "{}/Items/{}/Images/Primary?MaxWidth=300&Quality=80",
        base(server),
        enc(&item.id)
    )
}

/// 直链播放地址：GET /Items/{id}/file（认证由 resolve_episode 的请求头提供）。
pub fn stream_url(server: &MediaServer, item: &MediaItem) -> String {
    format!("{}/Items/{}/file", base(server), enc(&item.id))
}

/// 生成 16 字节十六进制随机设备 id（对齐上游 `_randomId`）。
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
    let auth = authorization(server, device_id()).map_err(|e| e.message)?;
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
        let failure = http_failure(server, status.as_u16());
        return Err(failure.message);
    }
    let data: serde_json::Value = resp
        .json()
        .await
        .map_err(|_| "登录响应不是有效的 JSON".to_string())?;
    let access = strv(data.get("AccessToken"));
    let user = data.get("User");
    let user_id = user.map(|u| strv(u.get("Id"))).unwrap_or_default();
    let user_name = user.map(|u| strv(u.get("Name"))).unwrap_or_default();
    if access.trim().is_empty() || user_id.is_empty() {
        return Err("登录响应缺少有效的访问令牌或用户 ID".into());
    }
    Ok(MediaServer {
        id: server.id.clone(),
        kind: server.kind.clone(),
        name: server.name.clone(),
        base_url: server.base_url.clone(),
        api_key: access.trim().to_string(),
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

    let user_id = server.user_id.trim().to_string();
    let path = format!("/Items/{}/PlaybackInfo", enc(&item_id));
    // Emby 且无 userId 时用 POST（允许省略 UserId），绝不猜测其他用户 id。
    let info: serde_json::Value = if server.kind.eq_ignore_ascii_case("emby") && user_id.is_empty() {
        let url = format!("{}{}", base(server), path);
        let auth = authorization(server, device_id()).map_err(|e| e.message)?;
        let resp = client()
            .map_err(|e| e)?
            .post(&url)
            .header("Authorization", auth)
            .header("Accept", "application/json")
            .json(&serde_json::json!({ "IsPlayback": true }))
            .send()
            .await
            .map_err(|e| format!("请求 PlaybackInfo 失败: {e}"))?;
        let status = resp.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(http_failure(server, status).message);
        }
        resp.json().await.map_err(|e| format!("解析 PlaybackInfo 失败: {e}"))?
    } else {
        let pairs: &[(&str, &str)] = if user_id.is_empty() {
            &[]
        } else {
            &[("UserId", user_id.as_str())]
        };
        get_json(server, &path, pairs).await.map_err(|e| e.message)?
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
    let auth = authorization(server, device_id()).map_err(|e| e.message)?;
    let mut headers = std::collections::HashMap::new();
    headers.insert("Authorization".to_string(), auth.clone());
    if let Ok(token) = token(server) {
        if !token.is_empty() {
            headers.insert("X-Emby-Token".to_string(), token);
        }
    }
    let sidecars = super::subtitle_sidecar_rules::media_server_sidecars(
        &base(server), &item_id, source, &auth,
    );
    Ok(ResolvedPlayback { url: stream.to_string(), headers, sidecars })
}

/// 拉取媒体服务器时间轴（章节 / Trickplay / 片头片尾）并做可靠区间校验。
/// 任一辅助请求失败都降级，不阻断播放（对齐上游 media_server_timeline.dart）。
pub async fn timeline(
    server: &MediaServer,
    item_id: &str,
) -> Result<super::media_server_timeline::MediaServerTimelineData, String> {
    let item_id = item_id.trim();
    if item_id.is_empty() {
        return Err("媒体项 ID 为空".into());
    }
    let mut query: Vec<(&str, &str)> = vec![("Fields", "Chapters,Trickplay")];
    let uid = server.user_id.trim().to_string();
    if !uid.is_empty() {
        query.push(("UserId", uid.as_str()));
    }
    let item = get_json(server, &format!("/Items/{}", item_id), &query)
        .await
        .map_err(|e| e.message)?;
    let intro = get_json(server, &format!("/Items/{}/IntroSegments", item_id), &[])
        .await
        .ok();
    Ok(super::media_server_timeline::MediaServerTimelineData::parse(
        item_id,
        Some(&item),
        item.get("Trickplay"),
        intro.as_ref(),
        intro.as_ref(),
    ))
}

/// 把本地观看进度写回 Emby / Jellyfin（对齐上游 `media_server_service.dart::pushProgress`）。
/// 调用方必须已确认绑定、显式开关与成员；凭据只走请求头，不拼进 URL 或日志。
pub async fn push_progress(
    server: &MediaServer,
    user_id: &str,
    item_id: &str,
    position_ms: i64,
    played: bool,
) -> Result<bool, String> {
    let uid = if user_id.trim().is_empty() {
        server.user_id.trim()
    } else {
        user_id.trim()
    };
    if uid.is_empty() || item_id.trim().is_empty() {
        return Ok(false);
    }
    let headers = api_headers(server).map_err(|e| e.message)?;
    let cli = client()?;
    let base = base(server);
    let item = enc(item_id.trim());
    let url = if played {
        format!("{base}/Users/{}/PlayedItems/{item}", enc(uid))
    } else {
        format!("{base}/Sessions/Playing/Progress")
    };
    let mut req = cli.post(&url);
    for (k, v) in &headers {
        req = req.header(k.as_str(), v.as_str());
    }
    if !played {
        req = req.json(&serde_json::json!({
            "ItemId": item_id.trim(),
            "PositionTicks": (position_ms.max(0) as i64).saturating_mul(10_000),
            "IsPaused": true,
            "CanSeek": true,
            "PlayMethod": "DirectPlay",
            "EventName": "timeupdate",
        }));
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(http_failure(server, resp.status().as_u16()).message);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(kind: &str) -> MediaServer {
        MediaServer {
            id: "m1".into(), kind: kind.into(), name: "J".into(),
            base_url: "https://media.test".into(), api_key: "tok123".into(),
            user_id: "u1".into(), user_name: "alice".into(),
        }
    }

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
    fn upstream_emby_fields_parity() {
        let lib = parse_library(&serde_json::json!(
            {"Id":"l1","Name":"电影","CollectionType":"movies"}
        ));
        assert_eq!(lib.collection_type, "movies");
        let v = serde_json::json!({
            "Id":"e1","Name":"第3集","Type":"Episode",
            "SeriesId":"s9","ParentIndexNumber":2,"IndexNumber":3,
            "DateLastMediaAdded":1730000000000_i64
        });
        let item = parse_item(&v);
        assert_eq!(item.series_id, "s9");
        assert_eq!(item.season_number, 2);
        assert_eq!(item.episode_number, 3);
        assert_eq!(item.date_last_media_added, 1730000000000);
    }

    #[test]
    fn authorization_header_format() {
        let server = sample("jellyfin");
        let auth = authorization(&server, "abcdef0123456789abcdef0123456789").unwrap();
        assert!(auth.starts_with("MediaBrowser Client=\"MisaTV\""), "{auth}");
        assert!(auth.contains("DeviceId=\"abcdef0123456789abcdef0123456789\""), "{auth}");
        assert!(auth.contains("Token=\"tok123\""), "{auth}");
        // Emby 用 Emby scheme。
        assert!(authorization(&sample("emby"), "d").unwrap().starts_with("Emby "));
    }

    #[test]
    fn authorization_rejects_bad_token() {
        let server = MediaServer { api_key: "bad\"token".into(), ..sample("jellyfin") };
        assert!(authorization(&server, "d").is_err());
    }

    #[test]
    fn api_headers_keep_both_auth_headers() {
        let headers = api_headers(&sample("jellyfin")).unwrap();
        assert!(headers.iter().any(|(k, v)| k == "Authorization" && v.contains("MediaBrowser")));
        assert!(headers.iter().any(|(k, v)| k == "X-Emby-Token" && v == "tok123"));
    }

    #[test]
    fn image_headers_follow_server_kind() {
        let jellyfin = image_headers(&sample("jellyfin")).unwrap();
        assert!(jellyfin.iter().any(|(k, v)| k == "Authorization" && v == "MediaBrowser Token=\"tok123\""));
        assert!(!jellyfin.iter().any(|(k, _)| k == "X-Emby-Token"));
        let emby = image_headers(&sample("emby")).unwrap();
        assert!(emby.iter().any(|(k, v)| k == "X-Emby-Token" && v == "tok123"));
        assert!(!emby.iter().any(|(k, _)| k == "Authorization"));
    }

    #[test]
    fn urls_never_leak_api_key() {
        let server = sample("jellyfin");
        let item = MediaItem { id: "42".into(), name: "X".into(), ..default_item() };
        assert!(!image_url(&server, &item).contains("tok123"));
        assert!(!stream_url(&server, &item).contains("tok123"));
    }

    #[test]
    fn http_failure_messages_are_actionable() {
        let mut s = sample("jellyfin");
        s.user_name.clear();
        let m = http_failure(&s, 401).message;
        assert!(m.contains("Jellyfin") && m.contains("用户 ID"), "{m}");
        s.user_name = "alice".into();
        let m = http_failure(&s, 401).message;
        assert!(m.contains("请重新登录"), "{m}");
        assert!(http_failure(&s, 403).message.contains("媒体库权限"));
        assert_eq!(http_failure(&s, 500).status, Some(500));
    }

    #[test]
    fn parse_library_items() {
        let v: serde_json::Value = serde_json::from_str(
            r#"{"Items":[{"Id":"lib1","Name":"电影"},{"Id":"","Name":"忽略"}]}"#,
        )
        .unwrap();
        let list: Vec<MediaLibrary> = items_of(&v).into_iter().map(parse_library)
            .filter(|x| !x.id.is_empty()).collect();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "电影");
    }

    #[test]
    fn random_device_id_is_32_hex() {
        let id = random_device_id();
        assert_eq!(id.len(), 32);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(device_id().len(), 32);
    }

    fn default_item() -> MediaItem {
        MediaItem {
            id: String::new(), name: String::new(), subtitle: String::new(), kind: String::new(),
            series_name: String::new(), season_number: 0, episode_number: 0,
            played: false, position_ms: 0, is_series: false, is_playable: false,
            series_id: String::new(), date_last_media_added: 0,
        }
    }
}
