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
    let client = crate::services::proxy::client_builder()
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

/// 播放前解析直播频道的最终地址（对齐上游 live_player_page._resolveFinalUrl）。
///
/// 聚合源如 `live.php?id=CCTV1` 本身不是流，必须用频道 UA 请求才会 302 到真实
/// m3u8；播放器按原始 URL 后缀判断容器类型会当成渐进式文件而报打开失败。
/// 逐跳手动跟随 Location（最多 3 跳），每一跳都带频道 UA/Referer/Origin，
/// 让 migu 之类按出口 IP 签名的 CDN 在**用户本机**拿到有效地址。
/// 任何异常都静默回退原地址，不改变原有播放路径。
pub async fn resolve_live_url(
    url: &str,
    ua: &str,
    referer: &str,
    origin: &str,
) -> String {
    let parsed = match reqwest::Url::parse(url) {
        Ok(u) => u,
        Err(_) => return url.to_string(),
    };
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return url.to_string();
    }
    // 已知流媒体后缀：直接交给播放器，无需取址。
    const KNOWN: &[&str] = &[
        ".m3u8", ".m3u", ".mpd", ".flv", ".ts", ".mp4", ".mkv", ".avi",
        ".mov", ".m4a", ".mp3", ".aac", ".ism",
    ];
    let path = parsed.path().to_ascii_lowercase();
    if KNOWN.iter().any(|ext| path.ends_with(ext)) {
        return url.to_string();
    }

    let default_ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";
    let ua = if ua.trim().is_empty() { default_ua } else { ua.trim() };
    let client = match crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    {
        Ok(c) => c,
        Err(_) => return url.to_string(),
    };

    let mut current = parsed;
    for _ in 0..3 {
        let mut req = client.get(current.clone()).header("User-Agent", ua);
        if !referer.trim().is_empty() {
            req = req.header("Referer", referer.trim());
        }
        if !origin.trim().is_empty() {
            req = req.header("Origin", origin.trim());
        }
        let resp = match req.send().await {
            Ok(r) => r,
            Err(_) => break,
        };
        let status = resp.status();
        let location = resp
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        // 只有 3xx 且带 Location 才继续；2xx/4xx/5xx 一律停。
        if !(status.is_redirection()) {
            break;
        }
        let location = match location {
            Some(l) if !l.is_empty() => l,
            _ => break,
        };
        let next = match reqwest::Url::parse(&location) {
            Ok(u) => u,
            Err(_) => match current.join(&location) {
                Ok(u) => u,
                Err(_) => break,
            },
        };
        if next == current {
            break;
        }
        current = next;
        let p = current.path().to_ascii_lowercase();
        if KNOWN.iter().any(|ext| p.ends_with(ext)) {
            break;
        }
    }
    let result = current.to_string();
    if result != url {
        log::info!("[Live] 直播重定向取址 {} -> {}", url, result);
    }
    result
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
/// 对齐上游 `models/live.dart::channelLines`：`url$线路名` 拆分与缺省「源N」命名。
pub fn channel_lines(q: &serde_json::Value) -> serde_json::Value {
    let empty: Vec<serde_json::Value> = Vec::new();
    let urls = q.get("urls").and_then(serde_json::Value::as_array).unwrap_or(&empty);
    serde_json::Value::Array(super::v367_production_algorithm_ops::channel_lines(urls))
}

pub fn parse_subscription(text: &str) -> Vec<LiveChannel> {
    let mut channels = Vec::new();
    let mut pending_name: Option<String> = None;
    let mut pending_group: Option<String> = None;
    let mut pending_logo: Option<String> = None;
    let mut pending_tvg_id: Option<String> = None;
    let mut pending_tvg_name: Option<String> = None;
    let mut pending_epg: Option<String> = None;
    let mut pending_ua: Option<String> = None;
    let mut pending_referer: Option<String> = None;
    let mut pending_origin: Option<String> = None;
    let mut pending_catchup_source: Option<String> = None;
    let mut pending_catchup_type: Option<String> = None;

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
            pending_logo = extract_attr(name, "tvg-logo");
            pending_tvg_id = extract_attr(name, "tvg-id");
            pending_tvg_name = extract_attr(name, "tvg-name");
            pending_epg = extract_attr(name, "epg").or_else(|| extract_attr(name, "url-tvg"));
            // 关键：APTV / Kimentanm 频道在 #EXTINF 里带 http-user-agent / http-referer /
            // http-origin。live.php 这类聚合地址必须用频道 UA 请求才 302 到真实 m3u8，
            // 否则播放器拿到 404。上游 live_player_page 用这些属性拼 httpHeaders。
            pending_ua = extract_attr(name, "http-user-agent");
            pending_referer = extract_attr(name, "http-referer");
            pending_origin = extract_attr(name, "http-origin");
            // 对齐上游 live_parser：M3U catchup / catchup-source / catchup-type。
            pending_catchup_source = extract_attr(name, "catchup-source")
                .or_else(|| {
                    extract_attr(name, "catchup")
                        .filter(|v| {
                            !matches!(
                                v.to_ascii_lowercase().as_str(),
                                "shift" | "timeshift" | "xc" | "xtream" | "flussonic" | "append" | "default"
                            )
                        })
                });
            pending_catchup_type = extract_attr(name, "catchup-type")
                .or_else(|| extract_attr(name, "catchup"));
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
            logo: pending_logo.take().unwrap_or_default(),
            tvg_id: pending_tvg_id.take().unwrap_or_default(),
            tvg_name: pending_tvg_name.take().unwrap_or_default(),
            epg: pending_epg.take().unwrap_or_default(),
            ua: pending_ua.take().unwrap_or_default(),
            referer: pending_referer.take().unwrap_or_default(),
            origin: pending_origin.take().unwrap_or_default(),
            catchup_source: pending_catchup_source.take().unwrap_or_default(),
            catchup_type: pending_catchup_type.take().unwrap_or_default(),
            epg_time_zone: String::new(),
        });
    }
    channels
}

/// 直播起播前快速预检：主清单 → 子清单 → 首片，任一层被源站拒绝立即返回明确 HTTP 状态。
///
/// 背景：部分聚合源（如 migu）主清单返回 200，但子清单 `01.m3u8` 直接返回 661。
/// mpv 只能报 `HTTP error 661` 并在日志里静默失败，前端 till 20s 超时才提示，
/// 用户既看不到原因也不会自动换线路。预检用与中继相同的 UA/Referer/Origin
/// 在 4 秒内定位失败层，让 `enterLivePlayer` 立刻自动尝试下一条线路。
/// 只做只读 GET，不改任何播放状态；非 HLS 直接放行，不增加开销。
pub async fn probe_live_stream(
    url: &str,
    ua: &str,
    referer: &str,
    origin: &str,
) -> serde_json::Value {
    let ok = |stage: &str, status: u16| {
        serde_json::json!({"ok": true, "stage": stage, "status": status, "message": ""})
    };
    let bad = |stage: &str, status: u16, message: &str| {
        serde_json::json!({"ok": false, "stage": stage, "status": status, "message": message})
    };
    let mut parsed = match reqwest::Url::parse(url) {
        Ok(u) => u,
        Err(_) => return ok("direct", 200),
    };
    // 容错：若误传本机中继地址，取出 url 参数还原源站地址再预检。
    if matches!(parsed.path(), "/" | "/play") {
        if let Some((_, inner)) = parsed.query_pairs().find(|(k, _)| k == "url") {
            if let Ok(u) = reqwest::Url::parse(&inner) {
                parsed = u;
            }
        }
    }
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return ok("direct", 200);
    }
    let path = parsed.path().to_ascii_lowercase();
    if !path.ends_with(".m3u8") {
        return ok("direct", 200);
    }
    let client = match crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(4))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
    {
        Ok(c) => c,
        Err(_) => return bad("transport", 0, "无法构建直播预检客户端"),
    };
    let default_ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";
    let ua = if ua.trim().is_empty() { default_ua } else { ua.trim() };
    let mut current = parsed;
    // 实测记录（2026-12-31 v3.78）：migu GSLB 为三级链
    // live.php -> 302 gslbmgsplive:80（签名）-> 302 hlsztemgsplive:8080 -> 200。
    // 好节点是 hlsztemgsplive:8080；gslbmgsplive:80 偶发不调度（主/子清单 661）。
    // 因此预检通过时必须带回 reqwest 自动跟随重定向后的最终落点（resp.url()），
    // 起播一律用「预检实际验证过」的地址，而不是解析停在的中间节点。
    let mut verified_final = String::new();
    // 最多下钻 3 层清单（主清单 → 多码率子清单 → 媒体清单）。
    for depth in 0..3 {
        let mut req = client.get(current.clone()).header("User-Agent", ua);
        if !referer.trim().is_empty() {
            req = req.header("Referer", referer.trim());
        }
        if !origin.trim().is_empty() {
            req = req.header("Origin", origin.trim());
        }
        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => {
                // v3.83：连接失败/超时必须判为失败并提示换线。此前误返回 ok，
                // 导致死线路被当作「预检通过」直接交给 mpv，黑屏到 20 秒超时且
                // 不会自动切下一条线路（如 173.208.212.130:8181 连接被拒）。
                log::warn!("[Live] 预检连接失败 stage={depth} url={}: {e}", current);
                return bad("transport", 0, "源站无法连接（连接超时或拒绝）");
            }
        };
        let status = resp.status().as_u16();
        let final_url = resp.url().clone();
        if (200..300).contains(&status) {
            verified_final = final_url.to_string();
        }
        if !(200..300).contains(&status) {
            let stage = if depth == 0 { "master" } else { "playlist" };
            log::warn!("[Live] 预检拒绝 stage={stage} status={status} url={final_url}");
            return bad(stage, status, &format!("源站拒绝（HTTP {status}）"));
        }
        let body = match resp.text().await {
            Ok(t) => t,
            Err(_) => return bad("transport", 0, "读取直播清单失败（连接中断）"),
        };
        if !body.trim_start().starts_with("#EXTM3U") {
            return serde_json::json!({"ok": true, "stage": "media", "status": status, "message": "", "final_url": verified_final});
        }
        let child = body.lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .and_then(|uri| final_url.join(uri).ok());
        let Some(next) = child else {
            return serde_json::json!({"ok": true, "stage": "media", "status": status, "message": "", "final_url": verified_final});
        };
        // 最后一层是媒体清单：只探测首片前 1KB，确认分片未被防盗链拒绝。
        if depth == 2 || !next.path().to_ascii_lowercase().ends_with(".m3u8") {
            let mut seg_req = client.get(next.clone())
                .header("User-Agent", ua)
                .header("Range", "bytes=0-1023");
            if !referer.trim().is_empty() {
                seg_req = seg_req.header("Referer", referer.trim());
            }
            if !origin.trim().is_empty() {
                seg_req = seg_req.header("Origin", origin.trim());
            }
            match seg_req.send().await {
                Ok(r) => {
                    let s = r.status().as_u16();
                    if s >= 400 {
                        log::warn!("[Live] 预检首片拒绝 status={s} url={}", r.url());
                        return bad("segment", s, &format!("首片被拒绝（HTTP {s}）"));
                    }
                    return serde_json::json!({"ok": true, "stage": "media", "status": s, "message": "", "final_url": r.url().to_string()});
                }
                Err(e) => {
                    log::warn!("[Live] 预检首片连接失败 url={}: {e}", next);
                    return bad("segment", 0, "首片无法连接（连接超时或拒绝）");
                }
            }
        }
        current = next;
    }
    serde_json::json!({"ok": true, "stage": "media", "status": 200, "message": "", "final_url": verified_final})
}

/// 直播起播准备（后端一体化）：解析最终地址 → 预检 → 被拒则重新解析换节点重试。
///
/// 背景：migu 等 GSLB 轮询源对同一签名在部分节点返回 661，重新请求入口
/// （live.php）会负载均衡到可用节点。此前该循环在前端 TS 侧执行，probe 的
/// invoke 若静默失败会直接放行坏节点；现整体下沉后端，每一步都有日志，
/// 前端一次调用即可拿到「已验证可播」的源站地址或明确失败状态。
pub async fn live_prepare_url(
    url: &str,
    ua: &str,
    referer: &str,
    origin: &str,
    attempts: usize,
) -> serde_json::Value {
    let attempts = attempts.clamp(1, 6);
    let host_of = |u: &str| {
        reqwest::Url::parse(u)
            .ok()
            .map(|p| p.host_str().map(|h| h.to_string()).unwrap_or_default())
            .unwrap_or_default()
    };
    let mut last_probe = serde_json::json!({"ok": false, "stage": "", "status": 0, "message": ""});
    let mut final_url = url.to_string();
    let mut prev_failed_url = String::new();
    let mut same_url_fails = 0u32;
    let mut tried_attempts = 0usize;
    for attempt in 1..=attempts {
        tried_attempts = attempt;
        let resolved = resolve_live_url(url, ua, referer, origin).await;
        if attempt > 1 {
            log::info!(
                "[Live] 预检被拒重试 {attempt}/{attempts} 换节点 {} -> {}",
                host_of(&final_url),
                host_of(&resolved)
            );
        }
        final_url = resolved;
        last_probe = probe_live_stream(&final_url, ua, referer, origin).await;
        let probe_ok = last_probe.get("ok").and_then(serde_json::Value::as_bool).unwrap_or(false);
        if probe_ok {
            // v3.78：预检通过时优先返回预检实际验证过的最终落点（reqwest 跟随
            // 重定向后的 resp.url()）。migu GSLB 三级链下解析可能停在中间节点
            // gslbmgsplive:80，而验证实际落在健康节点 hlsztemgsplive:8080，
            // 起播必须用后者，避免「预检通过但播放 661」的节点漂移。
            let probe_final = last_probe.get("final_url")
                .and_then(serde_json::Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let play_url = probe_final.unwrap_or_else(|| final_url.clone());
            if play_url != final_url {
                log::info!(
                    "[Live] 预检落点 {play_url} 与解析终点 {} 不同，采用预检落点起播",
                    host_of(&final_url)
                );
            }
            log::info!(
                "[Live] 预检通过 attempt={attempt} node={} stage={}",
                host_of(&play_url),
                last_probe.get("stage").and_then(serde_json::Value::as_str).unwrap_or("")
            );
            return serde_json::json!({
                "ok": true,
                "url": play_url,
                "probe": last_probe,
                "attempts": attempt,
            });
        }
        let stage = last_probe.get("stage").and_then(serde_json::Value::as_str).unwrap_or("");
        let status = last_probe.get("status").and_then(serde_json::Value::as_u64).unwrap_or(0);
        log::warn!(
            "[Live] 预检拒绝 attempt={attempt}/{attempts} node={} stage={stage} status={status}",
            host_of(&final_url)
        );
        // v3.83：重解析拿到的地址与上次完全相同（订阅源缓存了同一签名/同一节点，
        // 如 Kimentanm live.php 固定返回过期签名 -> migu 660），继续重试只是重复
        // 撞同一面墙（超时源还会白等 4 秒×N），连续两次同一地址被拒即提前结束。
        same_url_fails = if final_url == prev_failed_url { same_url_fails + 1 } else { 1 };
        prev_failed_url = final_url.clone();
        if same_url_fails >= 2 {
            log::warn!(
                "[Live] 同一地址连续 {same_url_fails} 次预检失败，停止重试 node={}",
                host_of(&final_url)
            );
            break;
        }
    }
    serde_json::json!({
        "ok": false,
        "url": final_url,
        "probe": last_probe,
        "attempts": tried_attempts,
    })
}

#[cfg(test)]
mod tests_live_ua {
    use super::*;
    #[test]
    fn parses_extinf_ua_referer() {
        let m3u = "#EXTM3U\n#EXTINF:-1 tvg-id=\"CCTV1\" http-user-agent=\"AptvPlayer-UA\" group-title=\"央视IPV4\",CCTV1\nhttp://101.35.240.114:88/live.php?id=CCTV1\n#EXTINF:-1 http-user-agent=\"iPhone\" http-referer=\"https://aptv.app/\" group-title=\"央视\",CCTV16\nhttp://101.35.240.114:88/live.php?id=CCTV16\n";
        let ch = parse_subscription(m3u);
        assert_eq!(ch.len(), 2);
        assert_eq!(ch[0].name, "CCTV1");
        assert_eq!(ch[0].ua, "AptvPlayer-UA");
        assert_eq!(ch[0].group.as_deref(), Some("央视IPV4"));
        assert_eq!(ch[1].ua, "iPhone");
        assert_eq!(ch[1].referer, "https://aptv.app/");
    }

    #[test]
    fn parses_extinf_catchup() {
        let m3u = "#EXTM3U\n#EXTINF:-1 catchup=\"shift\" group-title=\"央视\",CCTV1\nhttps://x/live/1.m3u8\n#EXTINF:-1 catchup=\"append\" catchup-source=\"?utc=${utc}\",CCTV2\nhttps://x/live/2.m3u8\n";
        let ch = parse_subscription(m3u);
        assert_eq!(ch.len(), 2);
        assert_eq!(ch[0].catchup_type, "shift");
        assert_eq!(ch[0].catchup_source, "");
        assert_eq!(ch[1].catchup_type, "append");
        assert_eq!(ch[1].catchup_source, "?utc=${utc}");
    }
}
