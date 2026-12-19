use crate::models::LiveChannel;

/// 远程直播订阅地址是否需要在播放前展开：
/// 只有 .m3u（聚合频道列表）与 .txt 需要；.m3u8 是单条流，直接交给播放器。
pub fn needs_expand(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    let path = lower.split('?').next().unwrap_or("");
    (path.ends_with(".m3u") || path.ends_with(".txt")) && !path.ends_with(".m3u8")
}

/// 抓取远程直播订阅并解析成频道列表，对齐上游 live_service 的 fetch + LiveParser。
/// 用桌面 UA，跟最多 3 跳重定向；广播流（.m3u8）不会被当作列表解析。
pub async fn fetch_subscription(url: &str) -> Result<Vec<LiveChannel>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::limited(3))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("构建客户端失败: {e}"))?;
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("抓取直播订阅失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("直播订阅返回 {}", resp.status()));
    }
    let text = resp.text().await.map_err(|e| format!("读取直播订阅失败: {e}"))?;
    Ok(parse_subscription(&text))
}

/// 从 M3U #EXTINF 属性串中提取形如 key="value" 的属性值（如 group-title="央视IPV4"）。
fn extract_attr(attrs: &str, key: &str) -> Option<String> {
    let needle = format!("{}=\"", key);
    let start = attrs.find(&needle)? + needle.len();
    let rest = &attrs[start..];
    let end = rest.find('"')?;
    let value = rest[..end].trim();
    if value.is_empty() { None } else { Some(value.to_string()) }
}

/// 解析直播订阅：M3U（#EXTINF / #EXTGRP）与 TXT（名称,URL）。
pub fn parse_subscription(text: &str) -> Vec<LiveChannel> {
    let mut channels = Vec::new();
    let mut pending_name: Option<String> = None;
    let mut pending_group: Option<String> = None;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("#EXTM3U") {
            continue;
        }
        if let Some(name) = line.strip_prefix("#EXTINF:") {
            pending_name = name.split(',').nth(1).map(|s| s.trim().to_string());
            // 对齐上游 live_service：从 #EXTINF 属性里提取 group-title="央视IPV4"。
            // 主流 M3U（APTV / Kimentanm）用 group-title 而非 #EXTGRP，必须兼容。
            if pending_group.is_none() {
                if let Some(gt) = extract_attr(name, "group-title") {
                    pending_group = Some(gt);
                }
            }
            continue;
        }
        if let Some(group) = line.strip_prefix("#EXTGRP:") {
            pending_group = Some(group.trim().to_string());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }

        let (name, url) = if let Some(pending) = pending_name.take() {
            (pending, line.to_string())
        } else if let Some((name, url)) = line.split_once(',') {
            (name.trim().to_string(), url.trim().to_string())
        } else {
            continue;
        };
        if url.is_empty() {
            continue;
        }
        channels.push(LiveChannel {
            name,
            url,
            group: pending_group.take(),
        });
    }
    channels
}
