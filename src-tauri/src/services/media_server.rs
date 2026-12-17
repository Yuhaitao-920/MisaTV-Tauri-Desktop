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
    reqwest::Client::builder()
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
}
