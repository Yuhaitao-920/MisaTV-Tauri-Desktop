//! 媒体服务器剧集身份：从播放地址解析真实 itemId
//! （对齐上游 `lib/services/player/media_server_item_identity.dart`）。
//!
//! 媒体库播放会话依赖 `/Videos/<itemId>/stream` 与 `/Items/<itemId>/Download`
//! 的路径解析；地址缺失标识、被代理改写或使用非标准路径时必须返回空串，
//! 由调用方按「身份不明」处理，绝不沿用上一集的 itemId 写到错误条目。

pub fn media_server_item_id_from_url(url: &str) -> String {
    let text = url.trim();
    if text.is_empty() {
        return String::new();
    }
    let Ok(parsed) = reqwest::Url::parse(text) else {
        return String::new();
    };
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host_str().unwrap_or_default().is_empty()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return String::new();
    }
    let segments: Vec<String> = parsed
        .path_segments()
        .map(|s| s.map(|x| x.to_string()).collect())
        .unwrap_or_default();
    if segments.len() < 3 {
        return String::new();
    }
    // 反向代理前缀也可能叫 Videos。只认尾部的取流路径，忽略图片与元数据端点。
    let marker = segments[segments.len() - 3].to_ascii_lowercase();
    let resource = segments[segments.len() - 1].to_ascii_lowercase();
    let is_stream = marker == "videos"
        && (resource == "stream"
            || resource == "original"
            || (resource.starts_with("stream.")
                && resource.len() <= "stream.".len() + 12
                && resource["stream.".len()..]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric()))
            || (resource.starts_with("original.")
                && resource.len() <= "original.".len() + 12
                && resource["original.".len()..]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric())));
    let is_download = marker == "items" && resource == "download";
    if !is_stream && !is_download {
        return String::new();
    }
    let id = &segments[segments.len() - 2];
    if !id.is_empty()
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && !matches!(id.to_ascii_lowercase().as_str(), "stream" | "download" | "original")
    {
        id.clone()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stream_and_download_paths() {
        assert_eq!(
            media_server_item_id_from_url("https://emby.local/Videos/abc-123/stream.mkv?Static=true"),
            "abc-123"
        );
        assert_eq!(
            media_server_item_id_from_url("http://proxy.local/Emby/Items/item_9/Download"),
            "item_9"
        );
        assert_eq!(
            media_server_item_id_from_url("https://emby.local/Videos/abc_9/original"),
            "abc_9"
        );
    }

    #[test]
    fn rejects_images_metadata_and_userinfo() {
        assert_eq!(
            media_server_item_id_from_url("https://emby.local/Items/abc/Images/Primary"),
            ""
        );
        assert_eq!(
            media_server_item_id_from_url("https://emby.local/Videos/stream/stream.mkv"),
            ""
        );
        assert_eq!(
            media_server_item_id_from_url("https://user:pass@emby.local/Videos/abc/stream"),
            ""
        );
        assert_eq!(media_server_item_id_from_url("https://emby.local/System/Info"), "");
        assert_eq!(media_server_item_id_from_url(""), "");
    }
}
