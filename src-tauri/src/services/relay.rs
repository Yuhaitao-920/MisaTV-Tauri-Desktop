use base64::Engine;
use super::proxy::blocking_client_builder;
use std::time::Duration;
use tiny_http::{Header, Response, Server, StatusCode};

/// 本机中继：127.0.0.1:9978/?url=<encoded>&ua=&referer=&cookie=&m3u8=1&noad=1&dav=<id>
/// 用途与上游一致：给取流请求注入 UA / Referer / Cookie，
/// 并可递归改写 m3u8 分片与密钥地址、过滤广告片段；
/// `dav=<id>` 时按本机 WebDAV 服务器凭据注入 Basic 认证。
pub fn start(data_dir: std::path::PathBuf) {
    std::thread::spawn(move || {
        let server = match Server::http("127.0.0.1:9978") {
            Ok(s) => s,
            Err(e) => {
                log::error!("[relay] 无法监听 127.0.0.1:9978: {e}");
                return;
            }
        };
        // 对齐上游 proxy_rules.dart：命中订阅代理规则（或已配置全局网络代理）的地址
        // 走带代理设置的客户端，其余地址保持直连。
        let proxy_client = blocking_client_builder()
            .timeout(Duration::from_secs(30))
            .danger_accept_invalid_certs(true)
            .build();
        let direct_client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(30))
            .danger_accept_invalid_certs(true)
            .build();
        let (proxy_client, direct_client) = match (proxy_client, direct_client) {
            (Ok(p), Ok(d)) => (p, d),
            (Err(e), _) | (_, Err(e)) => {
                log::error!("[relay] 创建 HTTP 客户端失败: {e}");
                return;
            }
        };
        let token = super::relay_access::access_token().to_string();

        for request in server.incoming_requests() {
            let uri = match reqwest::Url::parse(&format!("http://relay.local{}", request.url())) {
                Ok(u) => u,
                Err(_) => {
                    let _ = request.respond(Response::from_string("bad request").with_status_code(StatusCode(400)));
                    continue;
                }
            };
            let mut pairs = uri.query_pairs();
            let mut params: std::collections::HashMap<String, String> = pairs.by_ref()
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect();
            // 对齐上游 proxy_rules.dart::rewrite：/proxy?do=proxy&url=…&h={headers}
            // 把规则随行的 Referer / Cookie / User-Agent 拆回标准中继参数。
            if let Some(h) = params.get("h").and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok()) {
                let mapping = [("User-Agent", "ua"), ("Referer", "referer"), ("Cookie", "cookie")];
                for (from, to) in mapping {
                    if !params.contains_key(to) {
                        if let Some(v) = h.get(from).and_then(|x| x.as_str()) {
                            params.insert(to.to_string(), v.to_string());
                        }
                    }
                }
            }
            let Some(target) = params.get("url").cloned() else {
                let _ = request.respond(Response::from_string("missing url").with_status_code(StatusCode(400)));
                continue;
            };

            // 对齐上游 relay_access.dart + relay_origin.dart：
            // 浏览器请求必须带本进程随机令牌，且不允许借中继访问回环 / 内网；
            // 原生播放器（mpv / FFmpeg）不带 Origin / Sec-Fetch-*，不受限制。
            let headers: std::collections::HashMap<String, String> = request.headers().iter()
                .map(|h| (h.field.as_str().to_string().to_ascii_lowercase(), h.value.as_str().to_string()))
                .collect();
            let origin = headers.get("origin").map(String::as_str);
            let sec_fetch_site = headers.get("sec-fetch-site").map(String::as_str);
            let sec_fetch_mode = headers.get("sec-fetch-mode").map(String::as_str);
            if super::relay_access::is_browser_request(origin, sec_fetch_site, sec_fetch_mode) {
                let provided = params.get("tk").map(String::as_str)
                    .or_else(|| headers.get("x-misatv-token").map(String::as_str));
                if !super::relay_access::token_matches(&token, provided) {
                    let _ = request.respond(Response::from_string("relay access denied").with_status_code(StatusCode(403)));
                    continue;
                }
                let verdict = super::relay_access::evaluate_origin(
                    request.url(), origin, headers.get("host").map(String::as_str), sec_fetch_site,
                );
                if verdict == super::relay_access::RelayOriginVerdict::CrossSiteDenied {
                    let _ = request.respond(Response::from_string("cross-site denied").with_status_code(StatusCode(403)));
                    continue;
                }
                if super::relay_access::is_private_target(&target) {
                    let _ = request.respond(Response::from_string("private target denied").with_status_code(StatusCode(403)));
                    continue;
                }
            }
            let ng = params.get("ng").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false);
            let ua = params.get("ua").cloned();
            // 对齐上游 drive_guest.dart：游客直链不能带 Cookie（夸克连 Referer 都不能带）。
            let (referer, cookie) = super::drive_guest::sanitize_relay_headers(
                ng,
                params.get("referer").cloned(),
                params.get("cookie").cloned(),
            );
            let rewrite_m3u8 = params.get("m3u8").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false);
            // 对齐上游 73f58a9aa6：嗅探确认的 HLS 有时无后缀、响应仅 text/plain。
            // hls=1 仅用于本地路由判定，不修改带签名的源地址，也不传给分片。
            let hls_hint = params.get("hls").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false);
            let no_ad = params.get("noad").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false);

            let client = if super::proxy_rules::matches_current(&target)
                || super::proxy::effective().is_some()
            {
                &proxy_client
            } else {
                &direct_client
            };
            // 对齐上游 relay/play_response_watch.dart + playback_start.dart：
            // 观察本次 /play 的 HTTP 状态（旧请求迟到不污染重试），并让起播预热令牌
            // 直通首片 / 清单，避免播放器起播时再回源一次。
            let watch_keys = super::play_response_watch::on_request(request.url());
            let requested_url = format!("http://127.0.0.1:9978{}", request.url());
            if let Some(warm) = super::playback_start::serve(&requested_url, request.method().as_str()) {
                for q in &watch_keys {
                    super::play_response_watch::record_status(q, 200);
                }
                super::play_speed_meter::global_add(warm.body.len() as u64);
                let mut out = Response::from_data(warm.body).with_status_code(StatusCode(200));
                if let Ok(header) = Header::from_bytes(&b"Content-Type"[..], warm.content_type.as_bytes()) {
                    out.add_header(header);
                }
                let allow_origin = origin
                    .filter(|o| !o.trim().is_empty() && !o.eq_ignore_ascii_case("null"))
                    .unwrap_or("*");
                if let Ok(header) = Header::from_bytes(&b"Access-Control-Allow-Origin"[..], allow_origin.as_bytes()) {
                    out.add_header(header);
                }
                if let Ok(header) = Header::from_bytes(
                    &b"Access-Control-Allow-Methods"[..],
                    super::upstream_contract_keys::RELAY_ALLOW_METHODS.as_bytes(),
                ) {
                    out.add_header(header);
                }
                let _ = request.respond(out);
                continue;
            }
            let client_range = headers.get("range").and_then(|v| super::relay_resume::parse_client_range(v));
            // 对齐上游 stream_cache_io.dart：整段 GET 的小文件先查边播缓存，命中直接读盘；
            // 带 Range 的请求、m3u8 清单与 gzip 响应都不进缓存。
            let cache_key = if client_range.is_none() {
                Some(super::stream_cache::key_of(&target))
            } else {
                None
            };
            if let Some(ref key) = cache_key {
                if let Some((cached, cached_type)) = super::stream_cache::lookup(key) {
                    super::play_speed_meter::global_add(cached.len() as u64);
                    let mut out = Response::from_data(cached).with_status_code(StatusCode(200));
                    if let Ok(header) = Header::from_bytes(&b"Content-Type"[..], cached_type.as_bytes()) {
                        out.add_header(header);
                    }
                    if let Ok(header) = Header::from_bytes(&b"X-MisaTV-Cache"[..], &b"HIT"[..]) {
                        out.add_header(header);
                    }
                    let allow_origin = origin
                        .filter(|o| !o.trim().is_empty() && !o.eq_ignore_ascii_case("null"))
                        .unwrap_or("*");
                    if let Ok(header) = Header::from_bytes(&b"Access-Control-Allow-Origin"[..], allow_origin.as_bytes()) {
                        out.add_header(header);
                    }
                    if let Ok(header) = Header::from_bytes(
                        &b"Access-Control-Allow-Methods"[..],
                        super::upstream_contract_keys::RELAY_ALLOW_METHODS.as_bytes(),
                    ) {
                        out.add_header(header);
                    }
                    for q in &watch_keys { super::play_response_watch::record_status(q, 200); }
                    let _ = request.respond(out);
                    continue;
                }
            }
            let mut builder = client.get(&target);
            if let Some(ref ua) = ua {
                builder = builder.header("User-Agent", ua.as_str());
            } else {
                builder = builder.header("User-Agent", "Mozilla/5.0 (Linux; Android 13)");
            }
            if let Some(ref referer) = referer {
                builder = builder.header("Referer", referer.as_str());
            }
            if let Some(ref cookie) = cookie {
                builder = builder.header("Cookie", cookie.as_str());
            }
            // WebDAV 认证播放：从本机 state.json 读取账户并解密 DPAPI 凭据，注入 Basic 头。
            if let Some(dav_id) = params.get("dav") {
                if let Some(auth) = dav_basic_auth(&data_dir, dav_id) {
                    builder = builder.header("Authorization", auth.as_str());
                }
            }
            if let Some(range) = headers.get("range") {
                builder = builder.header("Range", range.as_str());
            }

            let response = match builder.send() {
                Ok(r) => r,
                Err(e) => {
                    for q in &watch_keys { super::play_response_watch::record_status(q, 502); }
                    let _ = request.respond(
                        Response::from_string(format!("upstream error: {e}"))
                            .with_status_code(StatusCode(502)),
                    );
                    continue;
                }
            };

            let mut status = response.status().as_u16();
            let origin_status = status;
            if status >= 400 {
                log::warn!("[relay] 上游拒绝 status={status} target={target}");
                // v3.78 直播清单自愈：migu 等 GSLB 源偶发把解析终点停在坏节点
                // （gslbmgsplive:80 不调度，主/子清单 661；健康落点是重新解析后
                // 的 hlsztemgsplive:8080）。带 live 入口参数的清单请求被拒时，
                // 重新走入口解析拿健康落点，以 302 把播放器无感重定向到新的
                // 中继地址；lv 计数防循环（最多 2 次），拿不到新地址时透传错误。
                let lv = params.get("lv").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
                let live_entry = params.get("live").cloned().unwrap_or_default();
                let target_is_playlist = target.split('?').next().unwrap_or("")
                    .to_ascii_lowercase().ends_with(".m3u8");
                if target_is_playlist && !live_entry.is_empty() && lv < 2 {
                    let ua_s = ua.clone().unwrap_or_default();
                    let referer_s = referer.clone().unwrap_or_default();
                    let origin_s = params.get("origin").cloned().unwrap_or_default();
                    let fresh = block_on_async(super::live::resolve_live_url(
                        &live_entry, &ua_s, &referer_s, &origin_s,
                    ));
                    if !fresh.is_empty() && fresh != target {
                        let location = live_selfheal_location(
                            &fresh, &ua_s, &referer_s, &origin_s, &live_entry, lv + 1,
                        );
                        log::info!(
                            "[relay] 直播清单自愈 status={status} 重新解析 {} -> {}",
                            host_str(&target), host_str(&fresh)
                        );
                        if let Ok(h) = Header::from_bytes(&b"Location"[..], location.as_bytes()) {
                            let out = Response::from_string("live re-resolved")
                                .with_status_code(StatusCode(302))
                                .with_header(h);
                            let _ = request.respond(out);
                            continue;
                        }
                    } else {
                        log::info!(
                            "[relay] 直播清单自愈未获得新地址（fresh 重复或为空），透传 status={status}"
                        );
                    }
                }
            }
            let hdr = |key: reqwest::header::HeaderName| -> Option<String> {
                response.headers().get(key).and_then(|v| v.to_str().ok()).map(str::to_string)
            };
            let content_type = hdr(reqwest::header::CONTENT_TYPE)
                .unwrap_or_else(|| "application/octet-stream".to_string());
            let declared_len = hdr(reqwest::header::CONTENT_LENGTH).and_then(|v| v.parse::<u64>().ok());
            let content_range = hdr(reqwest::header::CONTENT_RANGE);
            let content_encoding = hdr(reqwest::header::CONTENT_ENCODING);
            let etag = hdr(reqwest::header::ETAG);
            let last_modified = hdr(reqwest::header::LAST_MODIFIED);
            let final_url = response.url().as_str().to_string();
            let mut body = response.bytes().unwrap_or_default().to_vec();

            // m3u8 改写：把相对分片/密钥地址改成走本中继，保证鉴权头不丢。
            let looks_m3u8 = hls_hint
                || content_type.contains("mpegurl")
                || target.to_ascii_lowercase().ends_with(".m3u8")
                || String::from_utf8_lossy(&body[..body.len().min(64)]).starts_with("#EXTM3U");
            let is_m3u8 = looks_m3u8;

            // 对齐上游 local_relay_io.dart::_resumePlayBody：
            // 上游发出 Content-Length 却提前断开时，仅补一次精确缺失区间；
            // 补取响应验证失败则整段判失败，不把错误页或不匹配字节拼给播放器。
            let mut resumed_range: Option<String> = None;
            if !is_m3u8 && (status == 200 || status == 206) {
                if let Some(plan) = super::relay_resume::plan_resume(
                    status,
                    declared_len,
                    content_range.as_deref(),
                    content_encoding.as_deref(),
                    &content_type,
                    etag.as_deref(),
                    last_modified.as_deref(),
                    &target,
                    &final_url,
                    body.len(),
                    super::relay_access::is_browser_request(origin, sec_fetch_site, sec_fetch_mode),
                ) {
                    let mut retry = client.get(&final_url)
                        .header("Range", plan.range.as_str());
                    if !plan.if_range.is_empty() {
                        retry = retry.header("If-Range", plan.if_range.as_str());
                    }
                    if let Some(ua) = &ua {
                        retry = retry.header("User-Agent", ua.as_str());
                    } else {
                        retry = retry.header("User-Agent", "Mozilla/5.0 (Linux; Android 13)");
                    }
                    if let Some(referer) = &referer { retry = retry.header("Referer", referer.as_str()); }
                    if let Some(cookie) = &cookie { retry = retry.header("Cookie", cookie.as_str()); }
                    match retry.send() {
                        Ok(r2) => {
                            let r2_status = r2.status().as_u16();
                            let r2_len = r2.headers().get(reqwest::header::CONTENT_LENGTH)
                                .and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
                            let r2_range = r2.headers().get(reqwest::header::CONTENT_RANGE)
                                .and_then(|v| v.to_str().ok()).map(str::to_string);
                            let r2_enc = r2.headers().get(reqwest::header::CONTENT_ENCODING)
                                .and_then(|v| v.to_str().ok()).map(str::to_string);
                            let r2_type = r2.headers().get(reqwest::header::CONTENT_TYPE)
                                .and_then(|v| v.to_str().ok()).unwrap_or("application/octet-stream").to_string();
                            let r2_etag = r2.headers().get(reqwest::header::ETAG)
                                .and_then(|v| v.to_str().ok()).map(str::to_string);
                            let r2_mod = r2.headers().get(reqwest::header::LAST_MODIFIED)
                                .and_then(|v| v.to_str().ok()).map(str::to_string);
                            let chunk = r2.bytes().unwrap_or_default().to_vec();
                            match super::relay_resume::validate_resume(
                                &plan, r2_status, r2_range.as_deref(), r2_len,
                                r2_enc.as_deref(), &r2_type, r2_etag.as_deref(), r2_mod.as_deref(), &chunk,
                            ) {
                                Ok(()) => {
                                    body.extend_from_slice(&chunk);
                                    resumed_range = Some(format!("bytes {}-{}/{}", plan.start, plan.last, plan.total));
                                    log::info!("[relay] /play 补取剩余区间 {}", plan.range);
                                }
                                Err(e) => {
                                    log::warn!("[relay] /play 上游提前中断且补取校验失败: {e}");
                                    for q in &watch_keys { super::play_response_watch::record_status(q, 502); }
                                    let _ = request.respond(
                                        Response::from_string("upstream truncated")
                                            .with_status_code(StatusCode(502)),
                                    );
                                    continue;
                                }
                            }
                        }
                        Err(_) => {
                            log::warn!("[relay] /play 上游提前中断且补取失败");
                            for q in &watch_keys { super::play_response_watch::record_status(q, 502); }
                            let _ = request.respond(
                                Response::from_string("upstream truncated").with_status_code(StatusCode(502)),
                            );
                            continue;
                        }
                    }
                } else if declared_len.is_some() && body.len() < declared_len.unwrap_or(0) as usize {
                    log::warn!("[relay] /play 上游提前中断 received={} expected={:?}", body.len(), declared_len);
                    for q in &watch_keys { super::play_response_watch::record_status(q, 502); }
                    let _ = request.respond(
                        Response::from_string("upstream truncated").with_status_code(StatusCode(502)),
                    );
                    continue;
                }
            }
            // 对齐上游 f633acfa782a：清单跳转/子清单/分片沿用「推送直链凭据仅用于原站」。
            let guest_origin = if ng {
                params.get("gorigin").map(String::as_str).unwrap_or(target.as_str())
            } else {
                ""
            };
            let final_body = if rewrite_m3u8 && is_m3u8 {
                rewrite_playlist(&String::from_utf8_lossy(&body), &target, no_ad, &params, guest_origin)
                    .into_bytes()
            } else if no_ad && is_m3u8 {
                purify_text(Some(&String::from_utf8_lossy(&body)), &target, &[]).into_bytes()
            } else {
                body
            };

            // 对齐上游 stream_cache_io.dart：仅整段 GET 的小文件落盘，m3u8 清单 / gzip / 超上限不缓存。
            let mut cache_miss = false;
            if cache_key.is_some() {
                let eligibility = super::stream_cache::check_eligibility(
                    origin_status,
                    client_range.is_some(),
                    &content_type,
                    content_encoding.as_deref(),
                    final_body.len() as u64,
                    is_m3u8,
                );
                if let super::stream_cache::Eligibility::Accept { persistable, reason } = eligibility {
                    if super::stream_cache::store_response(
                        &target,
                        &content_type,
                        &final_body,
                        persistable,
                        &reason,
                        true,
                    ).is_ok() {
                        cache_miss = true;
                    }
                }
            }

            // 对齐上游 play_speed_meter.dart：中继是播放数据唯一必经之路，按实际转发字节计量。
            super::play_speed_meter::global_add(final_body.len() as u64);

            if resumed_range.is_some() && status == 200 && client_range.is_some() {
                status = 206;
            }
            let mut out = Response::from_data(final_body).with_status_code(StatusCode(status));
            if let Ok(header) = Header::from_bytes(&b"Content-Type"[..], content_type.as_bytes()) {
                out.add_header(header);
            }
            if cache_miss {
                if let Ok(header) = Header::from_bytes(&b"X-MisaTV-Cache"[..], &b"MISS"[..]) {
                    out.add_header(header);
                }
            }
            if let Some(range) = resumed_range {
                if status == 206 {
                    if let Ok(header) = Header::from_bytes(&b"Content-Range"[..], range.as_bytes()) {
                        out.add_header(header);
                    }
                }
            }
            // 收紧 CORS：仅回写同源或已通过令牌校验的 Origin（对齐 relay_origin.dart）。
            let allow_origin = origin
                .filter(|o| !o.trim().is_empty() && !o.eq_ignore_ascii_case("null"))
                .unwrap_or("*");
            if let Ok(header) = Header::from_bytes(&b"Access-Control-Allow-Origin"[..], allow_origin.as_bytes()) {
                out.add_header(header);
            }
            if let Ok(header) = Header::from_bytes(
                &b"Access-Control-Allow-Methods"[..],
                super::upstream_contract_keys::RELAY_ALLOW_METHODS.as_bytes(),
            ) {
                out.add_header(header);
            }
            for q in &watch_keys { super::play_response_watch::record_status(q, status); }
            let _ = request.respond(out);
        }
    });
}

/// 把 m3u8 里的相对 URI 改为经本中继代理的绝对地址（递归保留 ua/referer/cookie）。
fn rewrite_playlist(
    text: &str,
    base: &str,
    no_ad: bool,
    params: &std::collections::HashMap<String, String>,
    guest_origin: &str,
) -> String {
    let mut lines = Vec::new();
    if no_ad {
        // 对齐上游 m3u8_purify：点播清单做五级核心清洗（广告 URI/域名、SCTE-35、
        // 少数派 URL、DISCONTINUITY 短块），带三道回退保护；removed=0 时用原文。
        let cleaned = purify_text(Some(text), base, &[]);
        for line in cleaned.lines() { lines.push(line.to_string()); }
    } else {
        for line in text.lines() { lines.push(line.to_string()); }
    }
    let base_url = reqwest::Url::parse(base).ok();
    let mut out = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            // 处理 #EXT-X-KEY:METHOD=AES-128,URI="key.bin"
            if trimmed.starts_with("#EXT-X-KEY") {
                if let Some(uri) = extract_attr(trimmed, "URI") {
                    let proxied = proxy_url(&resolve(&uri, base_url.as_ref()), params, guest_origin);
                    out.push(trimmed.replace(&format!("URI=\"{}\"", uri), &format!("URI=\"{}\"", proxied)));
                    continue;
                }
            }
            // 处理 #EXT-X-MAP:URI="init.mp4"
            if trimmed.starts_with("#EXT-X-MAP") {
                if let Some(uri) = extract_attr(trimmed, "URI") {
                    let proxied = proxy_url(&resolve(&uri, base_url.as_ref()), params, guest_origin);
                    out.push(trimmed.replace(&format!("URI=\"{}\"", uri), &format!("URI=\"{}\"", proxied)));
                    continue;
                }
            }
            out.push(line);
            continue;
        }
        let proxied = proxy_url(&resolve(trimmed, base_url.as_ref()), params, guest_origin);
        out.push(proxied);
    }
    out.join("\n")
}

fn extract_attr(line: &str, key: &str) -> Option<String> {
    let needle = format!("{}=\"", key);
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn resolve(uri: &str, base: Option<&reqwest::Url>) -> String {
    if uri.starts_with("http://") || uri.starts_with("https://") {
        return uri.to_string();
    }
    if let Some(b) = base {
        if let Ok(j) = b.join(uri) { return j.to_string(); }
    }
    uri.to_string()
}

fn proxy_url(
    url: &str,
    params: &std::collections::HashMap<String, String>,
    guest_origin: &str,
) -> String {
    let ng = params.get("ng").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false);
    if ng && !guest_origin.is_empty() {
        // 对齐上游 _manifestChild：凭据仅用于原站，跨源子清单/分片移除敏感头。
        let mut headers = std::collections::BTreeMap::new();
        for (param, header) in [("ua", "User-Agent"), ("referer", "Referer"), ("cookie", "Cookie")] {
            if let Some(v) = params.get(param) {
                headers.insert(header.to_string(), v.clone());
            }
        }
        return super::manifest_child_guard::manifest_child_url(
            url,
            &headers,
            Some(guest_origin),
            super::relay_access::access_token(),
        );
    }
    let mut q = url::form_urlencoded::Serializer::new(String::new());
    q.append_pair("url", url);
    for key in ["ua", "referer", "cookie"] {
        if ng && (key == "referer" || key == "cookie") { continue; }
        if let Some(v) = params.get(key) { q.append_pair(key, v); }
    }
    if ng { q.append_pair("ng", "1"); }
    // v3.78 直播自愈参数透传：子清单/密钥改写继续携带 live 入口与 lv 计数，
    // 嵌套清单被源站拒绝时同样能触发重新解析换节点。
    if let Some(live) = params.get("live") {
        q.append_pair("live", live);
        let lv = params.get("lv").cloned().unwrap_or_else(|| "0".to_string());
        q.append_pair("lv", &lv);
    }
    if let Some(v) = params.get("origin") { q.append_pair("origin", v); }
    q.append_pair("tk", super::relay_access::access_token());
    format!("http://127.0.0.1:9978/?{}", q.finish())
}

/// 在中继同步线程上执行异步函数：主线程不在 tokio runtime 内，
/// 退化为一次性 current_thread runtime（reqwest 需要 IO 驱动）。
fn block_on_async<F: std::future::Future>(fut: F) -> F::Output {
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        tokio::task::block_in_place(|| handle.block_on(fut))
    } else {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("relay selfheal runtime")
            .block_on(fut)
    }
}

fn host_str(url: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_string()))
        .unwrap_or_default()
}

/// v3.78 直播清单自愈的 302 目标：把重新解析得到的健康落点重新包成中继地址，
/// 保留 ua/referer/origin 鉴权头并携带 live 入口与递增的 lv 防循环计数。
fn live_selfheal_location(
    fresh: &str,
    ua: &str,
    referer: &str,
    origin: &str,
    live: &str,
    lv: u32,
) -> String {
    let mut q = url::form_urlencoded::Serializer::new(String::new());
    q.append_pair("url", fresh);
    q.append_pair("m3u8", "1");
    if !ua.trim().is_empty() { q.append_pair("ua", ua.trim()); }
    if !referer.trim().is_empty() { q.append_pair("referer", referer.trim()); }
    if !origin.trim().is_empty() { q.append_pair("origin", origin.trim()); }
    q.append_pair("live", live);
    q.append_pair("lv", &lv.to_string());
    q.append_pair("tk", super::relay_access::access_token());
    format!("http://127.0.0.1:9978/?{}", q.finish())
}

/// 去广告包装：对齐上游 m3u8_purify，只对点播清单清洗；清洗失败/removed=0 用原文。
/// 上游口径是「点播专用」——直播清单（无 ENDLIST）不参与，避免滚动刷新反复清洗带来风险。
fn purify_text(content: Option<&str>, base: &str, rules: &[String]) -> String {
    match super::m3u8_purify::purify_vod_m3u8(content, base, rules) {
        Some(result) if result.removed > 0 => {
            log::info!("[relay] m3u8 去广告: 删除 {}/{} 段", result.removed, result.total);
            result.text
        }
        _ => content.unwrap_or("").to_string(),
    }
}

/// 从磁盘 state.json 找到 WebDAV 账户并生成 Basic 认证头（密码经 DPAPI 解密）。
fn dav_basic_auth(data_dir: &std::path::Path, dav_id: &str) -> Option<String> {
    let text = std::fs::read_to_string(data_dir.join("state.json")).ok()?;
    let root: serde_json::Value = serde_json::from_str(&text).ok()?;
    let webdavs = root.get("webdavs")?.as_array()?;
    let acc = webdavs.iter().find(|a| {
        a.get("id").and_then(|v| v.as_str()) == Some(dav_id)
            || a.get("url").and_then(|v| v.as_str()) == Some(dav_id)
            || a.get("name").and_then(|v| v.as_str()) == Some(dav_id)
    })?;
    let user = acc
        .get("username")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if user.is_empty() {
        return None;
    }
    let stored = acc
        .get("password")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let pass = super::credential_vault::unprotect(stored).unwrap_or_default();
    let raw = format!("{user}:{pass}");
    Some(format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(raw.as_bytes())
    ))
}

#[cfg(test)]
mod tests_relay_selfheal {
    use super::*;

    #[test]
    fn live_selfheal_location_carries_auth_and_counter() {
        let loc = live_selfheal_location(
            "http://hlsztemgsplive.miguvideo.com:8080/wd_r2/cctv/cctv1hd/1200/index.m3u8?msisdn=a",
            "AptvPlayer-UA", "http://miguvideo.com/", "", "http://101.35.240.114:88/live.php?id=CCTV1", 1,
        );
        assert!(loc.starts_with("http://127.0.0.1:9978/?"));
        assert!(loc.contains("url=http%3A%2F%2Fhlsztemgsplive.miguvideo.com%3A8080%2Fwd_r2%2Fcctv%2Fcctv1hd%2F1200%2Findex.m3u8"));
        assert!(loc.contains("m3u8=1"));
        assert!(loc.contains("ua=AptvPlayer-UA"));
        assert!(loc.contains("referer=http%3A%2F%2Fmiguvideo.com%2F"));
        assert!(loc.contains("live=http%3A%2F%2F101.35.240.114%3A88%2Flive.php%3Fid%3DCCTV1"));
        assert!(loc.contains("lv=1"));
        assert!(loc.contains("tk="));
    }

    #[test]
    fn live_selfheal_location_empty_origin_omitted() {
        let loc = live_selfheal_location("http://a/x.m3u8", "", "", "", "http://e/live.php", 2);
        assert!(!loc.contains("origin="));
        assert!(!loc.contains("ua="));
        assert!(loc.contains("lv=2"));
    }

    #[test]
    fn host_str_parses_host_only() {
        assert_eq!(host_str("http://gslbmgsplive.miguvideo.com/x.m3u8?msisdn=1"), "gslbmgsplive.miguvideo.com");
        assert_eq!(host_str("not a url"), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relay_purify_removes_ad_domain() {
        let src = "#EXTM3U\n#EXT-X-VERSION:3\n#EXTINF:10.000,\nseg0.ts\n#EXTINF:5.000,\nhttp://ad.doubleclick.net/a.ts\n#EXTINF:10.000,\nseg1.ts\n#EXTINF:10.000,\nseg2.ts\n#EXT-X-ENDLIST\n";
        let out = purify_text(Some(src), "http://h/live/a.m3u8", &[]);
        assert!(!out.contains("doubleclick"));
        assert!(out.contains("seg0.ts") && out.contains("seg1.ts"));
    }

    #[test]
    fn relay_purify_keeps_clean_playlist() {
        let src = "#EXTM3U\n#EXTINF:10.000,\nseg0.ts\n#EXTINF:10.000,\nseg1.ts\n#EXT-X-ENDLIST\n";
        let out = purify_text(Some(src), "http://h/live/a.m3u8", &[]);
        assert_eq!(out, src);
    }
}
