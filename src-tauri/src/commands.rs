use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use futures::stream::{self, StreamExt};
use tauri::{Emitter, Manager, State};
use tauri_plugin_sniff::SniffExt;

use crate::{
    models::{AppState, FavoriteItem, HistoryItem, MediaServer, SiteConfig, SkipSegment, Vod, VodList},
    services::{self, cms, source_circuit::CircuitState},
    state::StateStore,
};

/// 并发抓取站点数量上限。加固壳每站点首次加载需解压 + 初始化，过高会拖慢整机。
const FETCH_CONCURRENCY: usize = 12;
/// 单个站点抓取的硬超时。部分站点 DNS 解析失败或反复重试会挂住几十秒，
/// 不设上限会拖垮整批首页加载，表现为"卡死"。超时即放弃该站点。
const SITE_FETCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(12);

/// 给单个站点的抓取套上硬超时，超时返回 None（该站点被跳过）。
async fn with_timeout<T>(future: impl std::future::Future<Output = T>) -> Option<T> {
    tokio::time::timeout(SITE_FETCH_TIMEOUT, future).await.ok()
}

/// 整批站点抓取的总时间预算。到点即返回已完成的部分，绝不让慢站点拖住首页。
/// 98 站点里常有一二十个 DNS 失败/超时站点，等齐它们会把首页拖到 90 秒以上。
const HOME_TOTAL_BUDGET: std::time::Duration = std::time::Duration::from_secs(10);

/// 当前毫秒时间戳（对齐上游 DateTime.now().millisecondsSinceEpoch，用于跨设备 LWW 同步）。
fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 当前活动成员 ID；空值归一为默认成员（对齐上游 ViewerId.defaultMember）。
fn active_member(state: &AppState) -> String {
    let id = state.active_viewer_id.trim();
    if id.is_empty() {
        "viewer-default".to_string()
    } else {
        id.to_string()
    }
}

/// 记录是否归属当前成员（旧存档无 member_id 视为默认成员）。
fn belongs_to_member(raw: &str, member: &str) -> bool {
    let id = if raw.is_empty() {
        "viewer-default"
    } else {
        raw
    };
    id == member
}

#[tauri::command]
pub fn get_state(store: State<'_, StateStore>) -> AppState {
    store.snapshot()
}

#[tauri::command]
pub fn set_state(
    store: State<'_, StateStore>,
    patch: serde_json::Value,
) -> Result<AppState, String> {
    let next = store.patch(patch)?;
    services::proxy::apply_from_settings(&next.settings);
    services::doh::apply_from_settings(&next.settings);
    services::stream_cache::configure(
        next.settings.edge_cache,
        next.settings.cache_limit_mb.max(1) as u64,
    );
    let _ = services::proxy_rules::configure_from_state(&next);
    Ok(next)
}

/// 检查地址是否命中订阅代理规则（对齐上游 ProxyRules.matches）。
#[tauri::command]
pub fn proxy_rules_match(url: String) -> bool {
    services::proxy_rules::matches_current(&url)
}

/// 按订阅代理规则改写为中继通用代理地址（对齐上游 ProxyRules.rewrite）。
#[tauri::command]
pub fn proxy_rules_rewrite(
    url: String,
    relay_base: String,
    headers: Option<serde_json::Value>,
) -> String {
    services::proxy_rules::rewrite_current(&url, &relay_base, headers.as_ref())
}

/// 按片名搜索 TMDB 横图（对齐上游 `artwork_service.dart`：凭证归一 + DoH + 镜像回退）。
#[tauri::command]
pub async fn tmdb_backdrop(
    store: State<'_, StateStore>,
    title: String,
    year: Option<String>,
) -> Result<Option<String>, String> {
    let state = store.snapshot();
    Ok(services::tmdb::backdrop(&title, year.as_deref().unwrap_or(""), &state.settings).await)
}

/// 设置页用的一行脱敏凭证说明（对齐上游 `TmdbCredential.label`）。
#[tauri::command]
pub fn tmdb_credential_label(
    api_key: Option<String>,
    read_token: Option<String>,
) -> String {
    services::tmdb::credential_label(api_key.as_deref().unwrap_or(""), read_token.as_deref().unwrap_or(""))
}

/// DoH 防 DNS 污染状态与诊断（对齐上游 `doh_client_io.dart` / `tmdb_network.dart`）。
#[tauri::command]
pub fn doh_status() -> serde_json::Value {
    services::doh::status()
}

#[tauri::command]
pub async fn doh_diagnose(host: String) -> services::doh::DohDiagnosis {
    services::doh::diagnose(&host).await
}

/// 代理诊断状态（对齐上游 ProxyRuntime.summary / bridgePort）。
#[tauri::command]
pub fn proxy_status() -> serde_json::Value {
    let effective = services::proxy::effective();
    let configured = services::proxy::configured();
    serde_json::json!({
        "configured": configured,
        "effective": effective,
        "summary": effective.map(|c| c.summary()).unwrap_or_else(|| "直连".into()),
        "bridgePort": services::proxy::bridge_port(),
    })
}

/// 设置老板键：先注册/释放全局热键，成功后才持久化，避免设置显示成功但按了没反应。
#[tauri::command]
pub fn set_boss_key(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    value: String,
) -> Result<String, String> {
    let normalized = services::boss_key::apply(&app, &value)?;
    store.patch(serde_json::json!({ "settings": { "bossKey": normalized } }))?;
    Ok(normalized)
}

#[tauri::command]
pub fn open_external(app: tauri::AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// 从可执行文件名推断播放器类型（对齐上游 external_players.dart::externalPlayerKind）。
/// 用于决定「从第 N 秒起播」的命令行参数语法。
fn external_player_kind(path: &str) -> &'static str {
    let name = path.replace('\\', "/");
    let mut base = name.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
    if base.ends_with(".exe") {
        base.truncate(base.len() - 4);
    }
    if base.starts_with("potplayer") {
        "potplayer"
    } else if base == "vlc" {
        "vlc"
    } else if base.starts_with("mpv") {
        "mpv"
    } else if base.starts_with("mpc-hc") || base.starts_with("mpc_hc") {
        "mpc-hc"
    } else {
        "custom"
    }
}

/// 「从第 N 秒起播」参数（对齐上游 externalSeekArgs）；未知播放器不传。
fn external_seek_args(kind: &str, seconds: i64) -> Vec<String> {
    if seconds <= 0 {
        return Vec::new();
    }
    match kind {
        "potplayer" => {
            let h = seconds / 3600;
            let m = (seconds % 3600) / 60;
            let s = seconds % 60;
            vec![format!("/seek={}:{:02}:{:02}", h, m, s)]
        }
        "vlc" => vec![format!("--start-time={}", seconds)],
        "mpv" => vec![format!("--start={}", seconds)],
        _ => Vec::new(),
    }
}

/// 用指定 exe 启动外部播放器播放 URL（对齐上游 launchExternalPlayer）。
/// 分离进程：应用退出不带走播放器；返回启动结果，失败原因直接给前端提示。
#[tauri::command]
pub fn launch_external_player(path: String, url: String, seek_sec: i64) -> Result<bool, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err("未设置第三方播放器路径".into());
    }
    let exe = std::path::Path::new(path);
    if !exe.is_file() {
        return Err(format!("播放器文件不存在：{}", path));
    }
    let kind = external_player_kind(path);
    let mut args = external_seek_args(kind, seek_sec);
    args.push(url);

    let mut cmd = std::process::Command::new(path);
    cmd.args(&args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x00000008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    match cmd.spawn() {
        Ok(_) => Ok(true),
        Err(e) => Err(format!("启动外部播放器失败：{}", e)),
    }
}

/// 展开 reqwest/anyhow 的完整错误链，避免只看到 "error sending request" 这种顶层信息。
fn error_chain(error: &(dyn std::error::Error + 'static)) -> String {
    let mut parts = vec![error.to_string()];
    let mut source = error.source();
    while let Some(current) = source {
        parts.push(current.to_string());
        source = current.source();
    }
    parts.join(" <- ")
}

fn build_subscription_client(
    resolved: Option<(String, SocketAddr)>,
    accept_invalid_certs: bool,
) -> Result<reqwest::Client, String> {
    let mut builder = crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::limited(5))
        .gzip(true);
    if accept_invalid_certs {
        builder = builder.danger_accept_invalid_certs(true);
    }
    if let Some((host, addr)) = resolved {
        // 保留原域名做 SNI/Host，只把连接目标换成 DoH 解析出的 IP。
        builder = builder.resolve(&host, addr);
    }
    builder.build().map_err(|e| e.to_string())
}

fn subscription_request(client: &reqwest::Client, url: &str) -> reqwest::RequestBuilder {
    client
        .get(url)
        .header("User-Agent", "Mozilla/5.0 (Linux; Android 13)")
        .header("Accept", "application/json,text/plain,*/*")
        .header("Accept-Language", "zh-CN,zh;q=0.9")
}

/// 通过公共 DoH 解析域名。国内网络对部分订阅域名 DNS 污染/劫持时，直连会失败，
/// 但用解析出的真实 IP + 原域名 SNI 往往可以正常完成 TLS 请求。
async fn resolve_via_doh(host: &str) -> Vec<std::net::IpAddr> {
    // 优先用对齐上游 `doh_client_io.dart` 的三端点解析器（含污染地址过滤与缓存）。
    if let Some(ip) = crate::services::doh::resolve_host_direct(host).await {
        let addr = std::net::IpAddr::V4(ip);
        log::info!("DoH(上游端点) {} 解析 -> {}", host, addr);
        return vec![addr];
    }
    let client = match crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(8))
        .build()
    {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let endpoints = [
        "https://doh.pub/dns-query",
        "https://dns.alidns.com/resolve",
        "https://dns.google/resolve",
        "https://cloudflare-dns.com/dns-query",
    ];
    for endpoint in endpoints {
        let url = format!("{endpoint}?name={host}&type=A");
        let response = match client
            .get(&url)
            .header("Accept", "application/dns-json")
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                log::warn!("DoH {} 请求失败: {}", endpoint, error_chain(&e));
                continue;
            }
        };
        let json: serde_json::Value = match response.json().await {
            Ok(v) => v,
            Err(e) => {
                log::warn!("DoH {} 响应解析失败: {}", endpoint, error_chain(&e));
                continue;
            }
        };
        let mut ips = Vec::new();
        if let Some(answers) = json.get("Answer").and_then(|v| v.as_array()) {
            for answer in answers {
                if answer.get("type").and_then(|v| v.as_u64()) != Some(1) {
                    continue;
                }
                if let Some(data) = answer.get("data").and_then(|v| v.as_str()) {
                    if let Ok(ip) = data.parse::<std::net::IpAddr>() {
                        if !ips.contains(&ip) {
                            ips.push(ip);
                        }
                    }
                }
            }
        }
        if !ips.is_empty() {
            log::info!("DoH {} 解析 {} -> {:?}", endpoint, host, ips);
            return ips;
        }
    }
    Vec::new()
}

async fn download_subscription(url: &str) -> Result<String, String> {
    let direct = build_subscription_client(None, false)?;
    let mut last_error = String::new();

    match subscription_request(&direct, url).send().await {
        Ok(response) => {
            let status = response.status();
            if !status.is_success() {
                last_error = format!("直连返回 HTTP {status}");
                log::warn!("订阅直连失败: {}", last_error);
            } else {
                let body = response.text().await.map_err(|e| error_chain(&e))?;
                log::info!("订阅下载成功（直连），{} 字节", body.len());
                return Ok(body);
            }
        }
        Err(e) => {
            last_error = error_chain(&e);
            log::warn!("订阅直连失败: {}", last_error);
        }
    }

    let parsed = reqwest::Url::parse(url).map_err(|e| format!("订阅地址无效: {e}"))?;
    let host = parsed.host_str().unwrap_or_default().to_string();
    let port = parsed.port_or_known_default().unwrap_or(443);
    let mut attempts: Vec<(String, reqwest::Client)> = Vec::new();

    if !host.is_empty() && host.parse::<std::net::IpAddr>().is_err() {
        for ip in resolve_via_doh(&host).await {
            match build_subscription_client(Some((host.clone(), SocketAddr::new(ip, port))), false)
            {
                Ok(client) => attempts.push((format!("DoH {ip}"), client)),
                Err(e) => log::warn!("DoH 客户端构建失败 {ip}: {e}"),
            }
        }
    }

    let lower = last_error.to_lowercase();
    if ["certificate", "tls", "ssl", "peer"]
        .iter()
        .any(|k| lower.contains(k))
    {
        match build_subscription_client(None, true) {
            Ok(client) => attempts.push(("宽松证书直连".to_string(), client)),
            Err(e) => log::warn!("宽松证书客户端构建失败: {e}"),
        }
    }

    for (label, client) in attempts {
        match subscription_request(&client, url).send().await {
            Ok(response) => {
                let status = response.status();
                if !status.is_success() {
                    last_error = format!("{label} 返回 HTTP {status}");
                    log::warn!("订阅回退失败: {}", last_error);
                    continue;
                }
                let body = response.text().await.map_err(|e| error_chain(&e))?;
                log::info!("订阅下载成功（{label}），{} 字节", body.len());
                return Ok(body);
            }
            Err(e) => {
                last_error = format!("{label}: {}", error_chain(&e));
                log::warn!("订阅回退失败: {}", last_error);
            }
        }
    }

    Err(format!(
        "下载订阅失败: {last_error}（已尝试直连、DoH IP 回退与证书回退）"
    ))
}

/// v3.07：本地离线包导入路径改写（对齐 `local_import_service_io.dart::rewriteLocalPaths`）。
/// 递归枚举包目录内文件，把 `clan://` / `assets://` / `pkg://` 与相对路径改写为 `file://`。
#[tauri::command]
pub fn local_import_rewrite(text: String, package_root: String) -> String {
    let root = package_root.trim();
    if root.is_empty() {
        return text;
    }
    fn collect(dir: &std::path::Path, out: &mut Vec<String>, depth: usize) {
        if depth > 6 || out.len() >= 4000 { return; }
        let Ok(entries) = std::fs::read_dir(dir) else { return; };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else { continue; };
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name == "__MACOSX" { continue; }
            let path = entry.path();
            if file_type.is_file() {
                out.push(path.to_string_lossy().into_owned());
            } else if file_type.is_dir() {
                collect(&path, out, depth + 1);
            }
        }
    }
    let mut files = Vec::new();
    collect(std::path::Path::new(root), &mut files, 0);
    services::local_import::rewrite_local_paths_with_files(&text, root, &files)
}

#[tauri::command]
pub async fn import_subscription(
    store: State<'_, StateStore>,
    text: String,
) -> Result<usize, String> {
    let is_url = text.trim_start().starts_with("http://") || text.trim_start().starts_with("https://");
    let url_copy = text.trim().to_string();
    let raw_body =
        if is_url {
            download_subscription(&url_copy).await?
        } else {
            text
        };
    // 对齐上游 decodeUrlSubscription：苹果 CMS 采集接口直接返回影片页时，
    // 只保存站点定义，不把当天影片列表当订阅快照。
    let body = if is_url {
        cms::decode_url_subscription(&raw_body, &url_copy)
    } else {
        raw_body
    };

    // 从 URL 导入时带 baseUrl，支持订阅里的相对路径（./jar/x.jar、./a.js 等）。
    let base_url = if is_url { url_copy.as_str() } else { "" };
    let sites = cms::parse_subscription_with_base(&body, base_url)?;
    let mut next = store.snapshot();
    for site in &sites {
        if let Some(existing) = next.site_configs.iter_mut().find(|s| s.key == site.key) {
            *existing = site.clone();
        } else {
            next.site_configs.push(site.clone());
        }
    }
    next.sites = next.site_configs.iter().map(|s| s.name.clone()).collect();

    // 完整 TVBox 配置附带解析接口、VIP 线路标记、直播源与加固壳地址，一并导入
    next.parses = cms::parse_parses(&body);
    next.flags = cms::parse_flags(&body);
    next.rules = cms::parse_rules(&body);
    let lives = cms::parse_lives(&body);
    let lives_len_for_log = lives.len();
    if !lives.is_empty() {
        // 合并而非覆盖：保留用户已有频道，按 url 去重
        for ch in lives {
            if !next.live_channels.iter().any(|c| c.url == ch.url) {
                next.live_channels.push(ch);
            }
        }
    }
    if let Ok(root) = serde_json::from_str::<serde_json::Value>(body.trim()) {
        if let Some(spider) = root.get("spider").and_then(serde_json::Value::as_str) {
            if !spider.is_empty() {
                next.spider_url = spider.to_string();
            }
        }
    }
    let spider_url_for_log = next.spider_url.clone();
    let parses_count = next.parses.len();
    let flags_count = next.flags.len();

    // 对齐上游 ConfigProfile：每份订阅原文独立存档案，供「合并导出配置」勾选。
    // 重复导入同一个地址时覆盖正文并保留原 id / 首次导入时间。
    let import_url = if is_url { url_copy.as_str() } else { "" };
    let existing_profile = if import_url.is_empty() {
        None
    } else {
        next.config_profiles
            .iter()
            .find(|p| p.url == import_url)
            .cloned()
    };
    let profile = services::config_profile::profile_of_import(
        import_url,
        &body,
        sites.len() as i64,
        lives_len_for_log as i64,
        existing_profile.as_ref(),
        next.config_profiles.len() as i64 + 1,
    );
    next.config_profiles.retain(|p| p.id != profile.id);
    next.config_profiles.push(profile);

    let count = sites.len();
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    log::info!(
        "导入订阅完成: {} 个站点, {} 个解析接口, {} 个 VIP 标记, {} 个直播频道, spider={}",
        count,
        parses_count,
        flags_count,
        lives_len_for_log,
        if spider_url_for_log.is_empty() {
            "无"
        } else {
            "有"
        }
    );
    Ok(count)
}

#[tauri::command]
pub fn import_live(store: State<'_, StateStore>, text: String) -> Result<usize, String> {
    let channels = services::live::parse_subscription(&text);
    let mut next = store.snapshot();
    next.live_channels = channels;
    let count = next.live_channels.len();
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(count)
}

#[tauri::command]
pub fn toggle_favorite(store: State<'_, StateStore>, vod: Vod) -> Result<bool, String> {
    let mut next = store.snapshot();
    let member = active_member(&next);
    // 对齐上游按 viewerId 隔离收藏：只判定/操作当前成员自己的收藏。
    let existed = next
        .favorites
        .iter()
        .any(|f| f.id == vod.id && belongs_to_member(&f.member_id, &member));
    if existed {
        next.favorites
            .retain(|f| !(f.id == vod.id && belongs_to_member(&f.member_id, &member)));
    } else {
        let now = now_millis();
        // 对齐上游 FavoriteItem：记下 sourceKey / vodId / remarks，供「检查更新」回源拉详情比对指纹。
        // 上游允许 vodId 与 key 不同（跨档案/换源），这里优先用站点返回的真实 id。
        let source_key = vod.source.clone().unwrap_or_default();
        let fav_id = vod.id.clone();
        let vod_id = vod.id.clone();
        next.favorites.push(FavoriteItem {
            id: fav_id,
            title: vod.name,
            cover: vod.cover,
            member_id: member,
            created_at: now,
            updated_at: now,
            source_key,
            vod_id,
            remarks: vod.remarks.unwrap_or_default(),
            display_title: String::new(),
            note: String::new(),
            update_signature: String::new(),
            has_update: false,
            update_note: String::new(),
        });
    }
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(!existed)
}

#[tauri::command]
pub fn record_history(store: State<'_, StateStore>, vod: Vod, progress: f64) -> Result<(), String> {
    let mut next = store.snapshot();
    let member = active_member(&next);
    // 对齐上游按 viewerId 隔离历史：只顶掉当前成员自己的同作品记录，别动其它成员。
    next.history
        .retain(|h| !(h.id == vod.id && belongs_to_member(&h.member_id, &member)));
    next.history.insert(
        0,
        HistoryItem {
            id: vod.id,
            title: vod.name,
            cover: vod.cover,
            progress,
            member_id: member,
            updated_at: now_millis(),
            source_key: String::new(),
            source_name: String::new(),
            vod_id: String::new(),
            detail_request_id: String::new(),
            detail_lookup_id: String::new(),
            flag: String::new(),
            episode_name: String::new(),
            episode_index: 0,
            url: String::new(),
            raw_url: String::new(),
            headers: String::new(),
            duration_ms: 0,
            position_ms: 0,
            remarks: String::new(),
        },
    );
    // 每个成员各自保留上限，避免一个成员刷历史把其它成员的记录挤掉。
    let mut per_member: HashMap<String, usize> = HashMap::new();
    let limit = next.settings.history_limit.max(1) as usize;
    next.history.retain(|h| {
        let m = if h.member_id.is_empty() {
            "viewer-default"
        } else {
            &h.member_id
        };
        let c = per_member.entry(m.to_string()).or_insert(0);
        *c += 1;
        *c <= limit
    });
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(())
}

#[tauri::command]
pub fn clear_history(store: State<'_, StateStore>) -> Result<(), String> {
    let mut next = store.snapshot();
    let member = active_member(&next);
    // 对齐上游：清空历史只清当前成员，不影响其它家庭成员。
    next.history
        .retain(|h| !belongs_to_member(&h.member_id, &member));
    // 对齐上游 history_sync：清空留下全局墓碑（版本号 `<16位毫秒>|<eventId>`），
    // 让另一台设备的旧快照无法把已清空的历史"复活"。桌面端按成员隔离，
    // 墓碑 key 用 `成员|*` 前缀，合并时只压制该成员的旧条目。
    let version = format!("{:016}|clear:{}", now_millis(), member);
    next.history_clear_version = version;
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(())
}

#[tauri::command]
pub fn record_search(store: State<'_, StateStore>, keyword: String) -> Result<(), String> {
    let keyword = keyword.trim().to_string();
    if keyword.is_empty() {
        return Ok(());
    }
    let mut next = store.snapshot();
    next.search_history.retain(|k| k != &keyword);
    next.search_history.insert(0, keyword);
    next.search_history.truncate(50);
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(())
}

#[tauri::command]
pub fn clear_search_history(store: State<'_, StateStore>) -> Result<(), String> {
    let mut next = store.snapshot();
    next.search_history.clear();
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(())
}

/// 导出完整状态为 JSON 备份（包含站点、收藏、历史、设置）。
#[tauri::command]
pub fn export_backup(store: State<'_, StateStore>) -> Result<String, String> {
    serde_json::to_string_pretty(&store.snapshot()).map_err(|e| e.to_string())
}

/// 备份导入决策（对齐上游 backup_import_policy.dart）。
/// 四类个人数据逐项校验：损坏整类拒绝、缺失保留本地、显式空/有条目需确认覆盖。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupCategoryDecision {
    pub category: String,
    /// missing / explicitEmpty / present / corrupted
    pub presence: String,
    /// keepLocal / clearLocal / replaceWithImported / rejectCorrupted / needsConfirmation
    pub action: String,
    pub count: usize,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupValidation {
    pub can_import: bool,
    pub format_known: bool,
    /// 脱敏预览行，只说保留/替换 N 条/清空/拒绝，不显示任何凭据内容。
    pub preview_lines: Vec<String>,
    pub categories: Vec<BackupCategoryDecision>,
}

fn backup_nonempty_string(v: Option<&serde_json::Value>) -> bool {
    matches!(v, Some(serde_json::Value::String(s)) if !s.trim().is_empty())
}

fn backup_optional_string(v: Option<&serde_json::Value>) -> bool {
    matches!(v, None | Some(serde_json::Value::Null))
        || matches!(v, Some(serde_json::Value::String(_)))
}

fn backup_optional_num(v: Option<&serde_json::Value>) -> bool {
    matches!(v, None | Some(serde_json::Value::Null))
        || matches!(v, Some(serde_json::Value::Number(_)))
}

/// 校验单个 favorites 条目：id 非空字符串，title/cover/memberId 可选字符串。
fn backup_valid_favorite(v: &serde_json::Value) -> bool {
    let obj = match v.as_object() {
        Some(o) => o,
        None => return false,
    };
    backup_nonempty_string(obj.get("id"))
        && backup_optional_string(obj.get("title"))
        && backup_optional_string(obj.get("cover"))
        && backup_optional_string(obj.get("memberId"))
}

/// 校验单个 history 条目：id 非空字符串，title 字符串，progress 可选数字，memberId 可选字符串。
fn backup_valid_history(v: &serde_json::Value) -> bool {
    let obj = match v.as_object() {
        Some(o) => o,
        None => return false,
    };
    backup_nonempty_string(obj.get("id"))
        && backup_optional_string(obj.get("title"))
        && backup_optional_string(obj.get("cover"))
        && backup_optional_num(obj.get("progress"))
        && backup_optional_string(obj.get("memberId"))
}

/// 校验单个搜索历史条目：非空字符串。
fn backup_valid_search(v: &serde_json::Value) -> bool {
    matches!(v, serde_json::Value::String(s) if !s.trim().is_empty())
}

/// 校验单个网盘账号：provider 非空字符串，凭据字段可选字符串，extra 为 string->string 映射。
fn backup_valid_netdisk(v: &serde_json::Value) -> bool {
    let obj = match v.as_object() {
        Some(o) => o,
        None => return false,
    };
    if !backup_nonempty_string(obj.get("provider")) {
        return false;
    }
    for key in ["session", "cookie", "token", "nickname", "avatar", "username"] {
        if !backup_optional_string(obj.get(key)) {
            return false;
        }
    }
    if let Some(extra) = obj.get("extra") {
        match extra {
            serde_json::Value::Null => {}
            serde_json::Value::Object(map) => {
                for val in map.values() {
                    if !matches!(val, serde_json::Value::String(_)) {
                        return false;
                    }
                }
            }
            _ => return false,
        }
    }
    true
}

/// 校验单个 WebDAV 账号：name/url 非空字符串，username/password 可选字符串。
fn backup_valid_webdav(v: &serde_json::Value) -> bool {
    let obj = match v.as_object() {
        Some(o) => o,
        None => return false,
    };
    backup_nonempty_string(obj.get("name"))
        && backup_nonempty_string(obj.get("url"))
        && backup_optional_string(obj.get("username"))
        && backup_optional_string(obj.get("password"))
}

/// 一个类别的决策：缺失→保留本地；空数组→确认后清空；全合法→确认后替换；含坏条目→整类拒绝。
/// keys 中每项为 (字段名, 该项校验器)；一个类别可由多个数组组成（网盘凭据 = netdisks + webdavs）。
fn backup_category_decision(
    category: &str,
    root: &serde_json::Value,
    keys: &[(&str, fn(&serde_json::Value) -> bool)],
) -> BackupCategoryDecision {
    let mut present_any = false;
    let mut all: Vec<(&str, &serde_json::Value)> = Vec::new();
    for (key, _valid) in keys {
        match root.get(*key) {
            None => {}
            Some(serde_json::Value::Null) => present_any = true,
            Some(serde_json::Value::Array(arr)) => {
                present_any = true;
                for v in arr {
                    all.push((key, v));
                }
            }
            Some(_) => {
                return BackupCategoryDecision {
                    category: category.into(),
                    presence: "corrupted".into(),
                    action: "rejectCorrupted".into(),
                    count: 0,
                    reason: Some(format!("{key} 不是数组")),
                };
            }
        }
    }
    if !present_any {
        return BackupCategoryDecision {
            category: category.into(),
            presence: "missing".into(),
            action: "keepLocal".into(),
            count: 0,
            reason: None,
        };
    }
    // 逐项按各自字段的校验器校验；混合好坏条目按整类损坏处理。
    for (key, v) in &all {
        let valid = keys.iter().find(|(k, _)| k == key).map(|(_, f)| *f).unwrap();
        if !valid(v) {
            return BackupCategoryDecision {
                category: category.into(),
                presence: "corrupted".into(),
                action: "rejectCorrupted".into(),
                count: 0,
                reason: Some("invalidItem".into()),
            };
        }
    }
    let count = all.len();
    if count == 0 {
        BackupCategoryDecision {
            category: category.into(),
            presence: "explicitEmpty".into(),
            action: "needsConfirmation".into(),
            count: 0,
            reason: None,
        }
    } else {
        BackupCategoryDecision {
            category: category.into(),
            presence: "present".into(),
            action: "needsConfirmation".into(),
            count,
            reason: None,
        }
    }
}

/// 校验备份 JSON（导入前调用）。对齐上游 backup_import_policy：
/// 逐项校验四类个人数据，损坏整类拒绝导入；返回脱敏预览供用户确认。
#[tauri::command]
pub fn validate_backup(json: String) -> Result<BackupValidation, String> {
    // 对齐上游 services/backup_data.dart：先归一原生 / Win-Box / user-config 三类备份。
    let normalized = services::backup_data::normalize_backup(&json)?;
    let value = normalized.native;
    let root = value.as_object().ok_or_else(|| "备份根节点不是对象".to_string())?;
    // 桌面端原生备份就是完整 AppState（camelCase）；要求至少有一个已知字段。
    let known = [
        "settings", "sites", "siteConfigs", "favorites", "history", "liveChannels", "viewerProfiles",
    ];
    let format_known = known.iter().any(|k| root.contains_key(*k));

    let categories = vec![
        backup_category_decision("favorites", &value, &[("favorites", backup_valid_favorite as fn(&serde_json::Value) -> bool)]),
        backup_category_decision("history", &value, &[("history", backup_valid_history as fn(&serde_json::Value) -> bool)]),
        backup_category_decision("searchHistory", &value, &[("searchHistory", backup_valid_search as fn(&serde_json::Value) -> bool)]),
        backup_category_decision("driveAccounts", &value, &[
            ("netdisks", backup_valid_netdisk as fn(&serde_json::Value) -> bool),
            ("webdavs", backup_valid_webdav as fn(&serde_json::Value) -> bool),
        ]),
    ];

    let has_corrupted = categories.iter().any(|c| c.action == "rejectCorrupted");
    let can_import = format_known && !has_corrupted;

    let labels = ["收藏", "观看历史", "搜索历史", "网盘凭据"];
    let preview_lines: Vec<String> = categories
        .iter()
        .zip(labels.iter())
        .map(|(c, label)| match c.action.as_str() {
            "keepLocal" => format!("{label}：备份未携带 → 保留本地"),
            "rejectCorrupted" => format!("{label}：内容损坏（{}）→ 拒绝导入", c.reason.as_deref().unwrap_or("invalid")),
            "needsConfirmation" if c.presence == "explicitEmpty" => format!("{label}：备份显式为空 → 确认后清空本地"),
            "needsConfirmation" => format!("{label}：备份含 {} 条 → 确认后替换本地", c.count),
            "clearLocal" => format!("{label}：确认清空本地"),
            _ => format!("{label}：将替换为导入的 {} 条", c.count),
        })
        .collect();

    Ok(BackupValidation {
        can_import,
        format_known,
        preview_lines,
        categories,
    })
}

/// 从 JSON 备份恢复状态；仅覆盖已知字段，未知字段忽略。
/// 调用前端必须先走 validate_backup 并让用户确认；此处做第二道类型校验防止绕过。
#[tauri::command]
pub fn import_backup(store: State<'_, StateStore>, json: String, confirm: Option<bool>) -> Result<usize, String> {
    // 上游 backup_import_policy：在归一化之前按原始来源守卫四类个人数据，
    // 混合好坏整类拒绝、Win-Box 非字符串令牌绝不 toString、缺失/未知格式保留本地。
    let decision = services::backup_import_policy::decide_backup_import(&json, confirm.unwrap_or(true));
    if decision.has_corrupted() {
        return Err(format!(
            "备份个人数据损坏，已拒绝导入：\n{}",
            decision.preview_lines().join("\n")
        ));
    }
    if decision.needs_confirmation() {
        return Err("备份包含待确认覆盖的个人数据，请先在预览中确认".to_string());
    }
    let normalized = services::backup_data::normalize_backup(&json)?;
    let value = services::backup_import_policy::prepare_backup_restore_data(&normalized.native, &decision);
    // 原生备份是完整 AppState；旧版 Win-Box / user-config 归一为补丁，
    // 按字段合入现有状态，绝不覆盖当前主题/成员/运行时设置。
    if normalized.kind == "native" {
        let _: AppState =
            serde_json::from_value(value.clone()).map_err(|e| format!("备份结构不兼容: {e}"))?;
        store.patch(value)?;
        return Ok(1);
    }
    store.mutate(|state| {
        if let Some(profiles) = value.get("configProfiles").and_then(|v| v.as_array()) {
            for raw in profiles {
                let Ok(p) = serde_json::from_value::<crate::services::config_profile::ConfigProfile>(raw.clone()) else {
                    continue;
                };
                state.config_profiles.retain(|old| old.id != p.id);
                state.config_profiles.push(p);
            }
        }
        if let Some(sites) = value.get("sites").and_then(|v| v.as_array()) {
            for raw in sites {
                if let Some(s) = raw.as_str() {
                    if !s.is_empty() && !state.sites.contains(&s.to_string()) {
                        state.sites.push(s.to_string());
                    }
                }
            }
        }
        if let Some(drives) = value.get("netdisks").and_then(|v| v.as_array()) {
            for raw in drives {
                let Ok(d) = serde_json::from_value::<crate::models::NetdiskAccount>(raw.clone()) else {
                    continue;
                };
                if d.provider.is_empty() {
                    continue;
                }
                state.netdisks.retain(|old| old.provider != d.provider);
                state.netdisks.push(d);
            }
        }
        if let Some(lives) = value.get("liveChannels").and_then(|v| v.as_array()) {
            for raw in lives {
                let Ok(ch) = serde_json::from_value::<crate::models::LiveChannel>(raw.clone()) else {
                    continue;
                };
                if !ch.name.is_empty() && !state.live_channels.iter().any(|old| old.name == ch.name && old.url == ch.url) {
                    state.live_channels.push(ch);
                }
            }
        }
    })?;
    Ok(1)
}

/// 片头片尾秒数上限（6 小时），对齐上游 skipSecMax，防手滑输入天文数字。
const SKIP_SEC_MAX: i64 = 6 * 3600;

fn clamp_skip_seconds(value: i64) -> i64 {
    if value <= 0 {
        0
    } else if value > SKIP_SEC_MAX {
        SKIP_SEC_MAX
    } else {
        value
    }
}

/// 保存片头片尾设置（对齐上游 putResourceSkipRecord）：
/// 按资源级生效——先删除该 resource 下所有集的旧记录，只保留当前一条；
/// 两项都为 0 = 清除整个资源的设置。key 格式 `resource|episode` 保留兼容。
#[tauri::command]
pub fn save_skip_segment(
    store: State<'_, StateStore>,
    resource: String,
    episode: String,
    intro: i64,
    outro: i64,
    label: String,
) -> Result<AppState, String> {
    let resource = resource.trim();
    if resource.is_empty() {
        return Err("资源标识不能为空".into());
    }
    let intro = clamp_skip_seconds(intro);
    let outro = clamp_skip_seconds(outro);
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let prefix = format!("{}|", resource);
    store.mutate(|state| {
        state.skip_segments.retain(|k, _| !k.starts_with(&prefix));
        if intro > 0 || outro > 0 {
            let key = format!("{}|{}", resource, episode.trim());
            state.skip_segments.insert(
                key,
                SkipSegment {
                    intro,
                    outro,
                    at,
                    from: label,
                },
            );
        }
    })
}

#[tauri::command]
pub fn list_sites(store: State<'_, StateStore>) -> Vec<SiteConfig> {
    store
        .snapshot()
        .site_configs
        .into_iter()
        .filter(|s| s.enabled)
        .collect()
}

/// 逐站体检（源审计）：按上游 SourceHealth 口径返回每个站点的状态与脱敏说明。
#[tauri::command]
pub async fn probe_sites<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
) -> Result<Vec<services::site_health::SourceHealth>, String> {
    let state = store.snapshot();
    let sites: Vec<SiteConfig> = state
        .site_configs
        .into_iter()
        .filter(|s| s.enabled)
        .collect();
    let spider_url = state.spider_url.clone();
    let results = stream::iter(sites.into_iter().map(|site| {
        let app = app.clone();
        let spider = spider_url.clone();
        async move { services::site_health::probe(&app, &site, &spider).await }
    }))
    .buffer_unordered(8)
    .collect::<Vec<_>>()
    .await;
    Ok(results)
}

#[tauri::command]
pub async fn fetch_home<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
    site_key: Option<String>,
    type_id: Option<String>,
    page: Option<i32>,
) -> Result<VodList, String> {
    let state = store.snapshot();
    let sites: Vec<SiteConfig> = state
        .site_configs
        .clone()
        .into_iter()
        .filter(|s| s.enabled && site_key.as_ref().is_none_or(|k| &s.key == k))
        .collect();
    let spider_url = state.spider_url.clone();

    let mut result = VodList {
        list: Vec::new(),
        categories: Vec::new(),
        page: page.unwrap_or(1),
        page_count: 1,
    };

    // 有界并发 + 总时间预算：每站点独立抓，且整批最多等 HOME_TOTAL_BUDGET。
    // 到点立即把已完成站点返回，剩余慢站点交给后台，绝不让首页停在加载态 90 秒。
    let site_count = sites.len();
    let page_num = result.page;
    let single_site = site_count <= 1;

    // 单站点（用户主动切换）给足时间，聚合首页才用总预算收敛。
    let budget = if single_site {
        std::time::Duration::from_secs(25)
    } else {
        HOME_TOTAL_BUDGET
    };
    let deadline = tokio::time::Instant::now() + budget;

    let tasks = stream::iter(sites.into_iter().map(|site| {
        let app = app.clone();
        let spider = spider_url.clone();
        let type_id = type_id.clone();
        async move {
            let name = site.name.clone();
            let part = if site.site_type == 3 || site.api.starts_with("csp_") {
                if spider.is_empty() {
                    return None;
                }
                with_timeout(services::spider_runtime::fetch_home(
                    &app,
                    &site,
                    &spider,
                    type_id.as_deref(),
                    page_num,
                ))
                .await
            } else {
                with_timeout(cms::fetch_home(&site, type_id.as_deref(), page_num)).await
            };
            // 对齐上游 home_cache.dart：按源分片 stale-while-revalidate，
            // 成功即刷新，失败或预算到点时允许 14 天内的陈旧缓存兜底。
            let app_dir = app.path().app_data_dir().ok();
            let cache_key =
                services::home_cache_store::home_cache_key("", &site.key, &site.api, &site.ext);
            let now = services::home_cache_store::now_ms();
            match part {
                Some(Ok(list)) => {
                    if let Some(dir) = &app_dir {
                        services::home_cache_store::write(dir, &cache_key, &list, now);
                    }
                    Some((name, Ok(list)))
                }
                Some(Err(e)) => {
                    if let Some(dir) = &app_dir {
                        if let Some(entry) = services::home_cache_store::read(dir, &cache_key, now) {
                            log::info!("首页站点 {} 网络失败，使用按源陈旧缓存兜底", name);
                            return Some((name, Ok(entry.list)));
                        }
                    }
                    Some((name, Err(e)))
                }
                None => None,
            }
        }
    }))
    .buffer_unordered(FETCH_CONCURRENCY);

    // 只要预算没到就持续收集完成结果；到点停止等待，用已完成的部分渲染。
    tokio::pin!(tasks);
    let mut done = 0usize;
    loop {
        match tokio::time::timeout_at(deadline, tasks.next()).await {
            Ok(Some(item)) => {
                done += 1;
                if let Some((name, part)) = item {
                    match part {
                        Ok(part) => {
                            if result.categories.is_empty() {
                                result.categories = part.categories;
                            }
                            result.page_count = result.page_count.max(part.page_count);
                            result.list.extend(part.list);
                        }
                        Err(e) => log::warn!("首页站点 {} 取数据失败: {}", name, e),
                    }
                }
            }
            Ok(None) => break, // 所有站点都完成
            Err(_) => {
                // 预算到点，停止等待剩余站点
                log::info!(
                    "首页抓取到达 {}s 预算，已完成 {}/{} 个站点",
                    budget.as_secs(),
                    done,
                    site_count
                );
                break;
            }
        }
    }
    log::info!(
        "首页加载完成: {} 个站点({} 已响应), {} 条数据",
        site_count,
        done,
        result.list.len()
    );

    // 仅默认首页（全站点、第一页、无分类）写缓存，供下次冷启动秒开。
    if site_key.is_none() && type_id.is_none() && page.unwrap_or(1) <= 1 {
        if let Ok(dir) = app.path().app_data_dir() {
            let mut keys: Vec<String> = state
                .site_configs
                .iter()
                .filter(|s| s.enabled)
                .map(|s| s.key.clone())
                .collect();
            keys.sort();
            services::home_cache::save(&dir, &keys, &result);
        }
    }
    Ok(result)
}

/// 通过站点 key 找到配置，供详情/播放复用。
fn find_site(state: &AppState, key: &str) -> Result<SiteConfig, String> {
    state
        .site_configs
        .iter()
        .find(|s| s.key == key)
        .cloned()
        .ok_or_else(|| format!("未找到站点: {key}"))
}

/// 获取影片详情与选集。csp_ 蜘蛛站点走 detailContent，普通站点走 CMS。
#[tauri::command]
pub async fn fetch_detail<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
    site_key: String,
    id: String,
    fallback: Vod,
) -> Result<Vod, String> {
    let state = store.snapshot();
    let site = match find_site(&state, &site_key) {
        Ok(s) => s,
        Err(e) => return Ok(fallback), // 站点不在配置里：直接用首页/搜索已带的 Vod
    };
    if !is_spider(&site) {
        return Ok(fallback); // 普通站点：Vod 里已含 playUrl
    }
    let spider_url = state.spider_url.clone();
    if spider_url.is_empty() {
        return Ok(fallback);
    }
    // 对齐 resolve_play：detailContent 解析网盘分享链接（生成选集）同样依赖本机网盘
    // Cookie。此前只有播放取链前同步，详情阶段未同步——用户扫码登录后立刻点进详情，
    // 壳里仍是旧凭据/无凭据，夸克返回「分享链接失效或已取消」→ 选集为空。
    // 这里在每次详情请求前把凭据同步给壳，避免「登录了却仍不显示剧集」。
    if let Ok(dir) = app.path().app_data_dir() {
        let cache_dir = dir.join("spider_cache").to_string_lossy().into_owned();
        if let Err(e) = services::spider_runtime::sync_drive_accounts(
            &app,
            &state.netdisks,
            &HashMap::new(),
            &cache_dir,
        ) {
            log::warn!("同步网盘凭据到蜘蛛失败(detail): {e}");
        }
    }
    match services::spider_runtime::detail(&app, &site, &spider_url, &id).await {
        Ok(list) => match list.list.into_iter().next() {
            // 详情里带了选集：优先用详情数据（对齐上游 detailContent）。
            Some(vod) if vod.play_url.as_ref().is_some_and(|u| !u.trim().is_empty()) => Ok(vod),
            // 详情里没有选集：保留首页已带的 Vod（它可能有 playUrl），不要用空壳覆盖它，
            // 否则首页明明有选集的剧集点进来反而变空。
            Some(_) => Ok(fallback),
            None => {
                log::warn!("蜘蛛详情为空(id={id})，回退首页已带数据");
                Ok(fallback)
            }
        },
        Err(e) => {
            log::warn!("蜘蛛详情失败，回退首页数据: {e}");
            Ok(fallback)
        }
    }
}

/// 解析真实播放地址。csp_ 蜘蛛站点走 playerContent，普通站点应用 playUrl 模板。
/// 命中订阅 flags[] 的 VIP 线路统一标记 parse=1，交给解析引擎处理。
#[tauri::command]
pub async fn resolve_play<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
    site_key: String,
    flag: String,
    id: String,
) -> Result<serde_json::Value, String> {
    let state = store.snapshot();
    let site = find_site(&state, &site_key)?;
    // 对齐上游 jar_spider.dart：饭太硬「海绵」（csp_HmysGuard）壳的 playerContent 仍用
    // 详情页旧 token 调 /api/video/collection，只能拿到空 vod_url / 19 秒广告。
    // 先走原生两段取链；需要滑块时返回 kind=captcha 交给前端弹内嵌验证页。
    let is_hyms = site.api.to_ascii_lowercase().contains("hmys")
        || site.key.to_ascii_lowercase().contains("hmys");
    if is_hyms {
        match services::hyms_native::resolve(&id).await {
            services::hyms_native::ResolveOutcome::Url(url) => {
                log::info!("海绵原生两段取链成功 url={}", url.chars().take(140).collect::<String>());
                return Ok(serde_json::json!({
                    "url": url,
                    "flag": flag,
                    "headers": { "Accept": "*/*", "User-Agent": "Mozi" }
                }));
            }
            services::hyms_native::ResolveOutcome::NeedCaptcha { check_url } => {
                log::info!("海绵需要滑块验证 checkUrl={}", check_url.chars().take(140).collect::<String>());
                return Ok(serde_json::json!({
                    "kind": "captcha",
                    "checkUrl": check_url,
                    "flag": flag
                }));
            }
            services::hyms_native::ResolveOutcome::None => {}
        }
    }
    let spider_url = state.spider_url.clone();
    let vip = state.flags.iter().any(|f| f == &flag);
    let mut result = if is_spider(&site) {
        if spider_url.is_empty() {
            return Err("尚未导入蜘蛛加固壳，无法解析播放地址".to_string());
        }
        // 对齐上游 drive_ext：每次取链前把本机网盘凭据同步给蜘蛛壳，
        // 否则扫码成功后重试仍会拿到「还没有配置 Cookie」。
        // 关键：加固壳（AiWex 系）在 <dataDir>/spider_cache 下运行，并通过
        // -Dtvbox.spiderCacheDir 从该目录的 files/TV/.quarkcookie 读取 Cookie。
        // 这里必须写 spider_cache，写成 spider 会让壳永远读不到、即使扫码成功也报
        // 「还没有配置夸克 Cookie」。与 plugins/spider Paths::new 保持一致。
        let cache_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| e.to_string())?
            .join("spider_cache")
            .to_string_lossy()
            .into_owned();
        if let Err(e) = services::spider_runtime::sync_drive_accounts(
            &app,
            &state.netdisks,
            &std::collections::HashMap::new(),
            &cache_dir,
        ) {
            log::warn!("同步网盘凭据到蜘蛛失败: {e}");
        }
        services::spider_runtime::play(&app, &site, &spider_url, &flag, &id, &state.flags).await?
    } else {
        let target = if !site.play_url.is_empty() && site.play_url.contains("{playUrl}") {
            site.play_url.replace("{playUrl}", &id)
        } else {
            id.clone()
        };
        serde_json::json!({ "url": target, "flag": flag })
    };
    // 对齐上游 bili_dash_fallback.dart：壳只下发 DASH MPD 代理时，mpv 无法解复用，
    // 用 aid/cid 请求官方 fnval=1 的 durl 单文件 mp4（带音轨）替换。
    if let Some(map) = result.as_object_mut() {
        if let Some(url) = map.get("url").and_then(serde_json::Value::as_str).map(str::to_string) {
            if services::bili_dash_fallback::looks_like_shell_dash(&url) {
                let cookie = state
                    .netdisks
                    .iter()
                    .find(|d| d.provider.eq_ignore_ascii_case("bili"))
                    .map(|d| d.cookie.clone())
                    .unwrap_or_default();
                match services::bili_dash_fallback::resolve(&url, &cookie).await {
                    Some(direct) => {
                        log::info!("B 站 DASH 回退取到 durl: {}", direct.chars().take(140).collect::<String>());
                        map.insert("url".into(), serde_json::json!(direct));
                    }
                    None => log::warn!("B 站 DASH 回退未取到 durl，保留原地址"),
                }
            }
        }
    }
    // 对齐上游 jar_spider：壳返回的本机 /chunk 地址先把 thread/chunk 改写成实测最优值，
    // 再做一次 Range 预热登记会话，否则 mpv 并发探针会踩壳的竞态一直停在「正在初始化」。
    if let Some(map) = result.as_object_mut() {
        if let Some(url) = map.get("url").and_then(serde_json::Value::as_str) {
            if services::chunk_stream::is_local_chunk_play_url(url) {
                let tuned = services::chunk_stream::tune_chunk_url(url);
                log::info!("/chunk 改写: {url} -> {tuned}");
                map.insert("url".into(), serde_json::json!(tuned));
                // 预热必须在交给播放器之前完成；阻塞式裸 TCP 放在线程里，避免卡住 Tauri 异步运行时。
                let warm_target = tuned.clone();
                let warmed = tokio::task::spawn_blocking(move || {
                    services::chunk_stream::warm_up_local_play_url(&warm_target)
                })
                .await
                .unwrap_or(false);
                if !warmed {
                    log::warn!("/chunk 预热未成功，仍交给播放器尝试");
                }
                // 壳的首访响应会写两条相同的 Content-Length，ExoPlayer 能容忍，
                // 但 mpv 的 HTTP demuxer 会判成 ErrorUnknownFormat。改走本机净化
                // 代理：只保留一条 CL、规范化 Range/ContentType，流式转发不缓冲。
                let proxied = services::chunk_proxy::proxy_url(&tuned);
                log::info!("/chunk 交给净化代理: {tuned} -> {proxied}");
                map.insert("url".into(), serde_json::json!(proxied));
            }
        }
    }
    // 对齐上游 m3u8 去广告：ad_skip 开启时，远程 m3u8 清单经本机 relay 拉取并清洗，
    // 分片地址递归改写回 relay（带 ua/referer/cookie），mpv 拿到的是清洗后的清单。
    // 仅处理远程 http(s) m3u8；本地 chunk/净化代理地址与非 m3u8 流不动（它们另有链路）。
    if state.settings.ad_skip {
        if let Some(map) = result.as_object_mut() {
            if let Some(url) = map.get("url").and_then(serde_json::Value::as_str) {
                let lower = url.to_ascii_lowercase();
                let is_remote_m3u8 = (lower.starts_with("http://") || lower.starts_with("https://"))
                    && (lower.split('?').next().unwrap_or("").ends_with(".m3u8")
                        || lower.contains(".m3u8?"))
                    && !url.contains("127.0.0.1:9978")
                    && !url.contains("127.0.0.1:19977");
                if is_remote_m3u8 {
                    let mut enc = url::form_urlencoded::Serializer::new(String::new());
                    enc.append_pair("url", url);
                    enc.append_pair("m3u8", "1");
                    enc.append_pair("noad", "1");
                    enc.append_pair("tk", services::relay_access::access_token());
                    let relay_url = format!("http://127.0.0.1:9978/?{}", enc.finish());
                    log::info!("ad_skip 去广告: {url} -> {relay_url}");
                    map.insert("url".into(), serde_json::json!(relay_url));
                }
            }
        }
    }
    if vip {
        if let Some(map) = result.as_object_mut() {
            map.insert("parse".into(), serde_json::json!(1));
        }
    }
    let preview: String = serde_json::to_string(&result)
        .unwrap_or_default()
        .chars()
        .take(600)
        .collect();
    let id_preview: String = id.chars().take(160).collect();
    log::info!("resolve_play: flag={flag} id={id_preview} result={preview}");
    Ok(result)
}

/// VIP / 网页解析：按订阅 parses[] 依次尝试 JSON 接口与网页嗅探。
#[tauri::command]
pub async fn resolve_parse<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
    target: String,
    headers: HashMap<String, String>,
    click: String,
) -> Result<Option<services::parse_service::ParseResolution>, String> {
    let state = store.snapshot();
    let parses = state.parses.clone();
    let app_for_sniff = app.clone();
    let resolved =
        services::parse_service::resolve(&parses, &target, &headers, &click, move |url, h, c| {
            let app = app_for_sniff.clone();
            async move {
                let args = tauri_plugin_sniff::SniffArgs {
                    url: url.clone(),
                    headers: h.clone(),
                    click: c,
                    timeout_ms: 20_000,
                };
                let mobile = tokio::task::spawn_blocking(move || app.sniff().sniff(args))
                    .await
                    .ok()
                    .and_then(|result| result.ok());
                match mobile {
                    Some(hit) if hit.ok && !hit.url.is_empty() => {
                        Some(services::parse_service::ParseResolution {
                            url: hit.url,
                            headers: hit.headers,
                            via: if hit.via.is_empty() {
                                "sniff".into()
                            } else {
                                hit.via
                            },
                            ..Default::default()
                        })
                    }
                    _ => services::parse_service::http_sniff(&url, &h).await,
                }
            }
        })
        .await;
    let target_preview: String = target.chars().take(200).collect();
    match &resolved {
        Some(hit) => {
            let url_preview: String = hit.url.chars().take(200).collect();
            log::info!(
                "resolve_parse: target={target_preview} -> {url_preview} ({})",
                hit.via
            );
        }
        None => log::warn!("resolve_parse: target={target_preview} -> 无结果"),
    }
    Ok(resolved)
}

fn is_spider(site: &SiteConfig) -> bool {
    site.site_type == 3 || site.api.starts_with("csp_") || site.api.starts_with("com.github.catvod")
}

/// 首页缓存的年龄（秒）。前端据此判断是否需要后台刷新：
/// 缓存很新时直接展示，不再重复并发抓全部站点。
#[tauri::command]
pub fn home_cache_age<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
) -> Option<u64> {
    let state = store.snapshot();
    let mut keys: Vec<String> = state
        .site_configs
        .iter()
        .filter(|s| s.enabled)
        .map(|s| s.key.clone())
        .collect();
    keys.sort();
    app.path()
        .app_data_dir()
        .ok()
        .and_then(|dir| services::home_cache::age_secs(&dir, &keys))
}

/// 冷启动时读取上次首页结果，让界面先显示数据，后台再静默刷新。
/// 只有启用站点集合未变化时才命中，避免订阅变更后展示旧数据。
#[tauri::command]
pub fn fetch_home_cached<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
) -> Option<VodList> {
    let state = store.snapshot();
    let mut keys: Vec<String> = state
        .site_configs
        .iter()
        .filter(|s| s.enabled)
        .map(|s| s.key.clone())
        .collect();
    keys.sort();
    app.path()
        .app_data_dir()
        .ok()
        .and_then(|dir| services::home_cache::load(&dir, &keys))
}

/// 按上游 `SearchService.runPool` 分池并发：同 JAR 组排队不消耗单源超时，
/// 也不阻塞其他 JAR 或 CMS 站点（对齐 test/search_coverage_test.dart）。
async fn run_search_pool<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    sites: std::sync::Arc<Vec<SiteConfig>>,
    spider_url: String,
    keyword: String,
    pool: std::sync::Arc<std::sync::Mutex<services::search_pool::SearchPoolScheduler>>,
    workers: usize,
    finished: std::sync::Arc<AtomicUsize>,
    total: usize,
) -> Vec<(String, String, Option<Result<VodList, String>>)> {
    let mut out = Vec::new();
    let mut tasks = stream::iter(0..workers.max(1))
        .map(|_| {
            let app = app.clone();
            let sites = sites.clone();
            let spider = spider_url.clone();
            let kw = keyword.clone();
            let pool = pool.clone();
            let finished = finished.clone();
            async move {
                let mut local = Vec::new();
                loop {
                    let idx = { pool.lock().expect("search pool lock").take() };
                    let Some(idx) = idx else { break };
                    let site = &sites[idx];
                    let key = site.key.clone();
                    let name = site.name.clone();
                    let part = if services::search_pool::is_spider(site) {
                        if spider.is_empty() {
                            None
                        } else {
                            with_timeout(services::spider_runtime::search(&app, site, &spider, &kw)).await
                        }
                    } else {
                        with_timeout(cms::search(site, &kw)).await
                    };
                    let result = match part {
                        Some(Ok(p)) => Some(Ok(p)),
                        Some(Err(e)) => Some(Err(e.to_string())),
                        None => Some(Err("请求超时".to_string())),
                    };
                    pool.lock().expect("search pool lock").finish(idx);
                    // 对齐上游 search_page.dart：结果随站点返回实时上屏，
                    // 每完成一个站点就向前端广播增量结果与进度（done/total）。
                    let done = finished.fetch_add(1, Ordering::Relaxed) + 1;
                    let (ok, err_msg, vods) = match &result {
                        Some(Ok(l)) => (true, String::new(), l.list.clone()),
                        Some(Err(e)) => (false, e.clone(), Vec::new()),
                        None => (false, "请求超时".to_string(), Vec::new()),
                    };
                    let _ = app.emit(
                        "search-site-result",
                        serde_json::json!({
                            "keyword": kw, "key": &key, "name": &name,
                            "ok": ok, "error": err_msg,
                            "done": done, "total": total, "vods": vods,
                        }),
                    );
                    local.push((key, name, result));
                }
                local
            }
        })
        .buffer_unordered(workers.max(1));
    while let Some(chunk) = tasks.next().await {
        out.extend(chunk);
    }
    out
}

#[tauri::command]
pub async fn search_vods<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
    circuit: State<'_, CircuitState>,
    keyword: String,
) -> Result<Vec<Vod>, String> {
    let keyword = keyword.trim().to_string();
    if keyword.is_empty() {
        return Ok(Vec::new());
    }
    let state = store.snapshot();
    let spider_url = state.spider_url.clone();
    let sites: Vec<SiteConfig> = state
        .site_configs
        .into_iter()
        .filter(|s| s.enabled && s.searchable)
        .collect();

    // 对齐上游 search_service.dart：用户搜索不设整轮预算，也不因「长期零结果」
    // 跳过站点（空结果不是故障）；只有冷却中的源暂缓，锁只在同步段持有。
    let (active_sites, skipped_cooling) = {
        let c = circuit.inner.lock().expect("circuit lock poisoned");
        let mut kept = Vec::new();
        let mut cooling = 0usize;
        for s in sites {
            if !c.is_available(&s.key) {
                cooling += 1;
                continue;
            }
            kept.push(s);
        }
        (kept, cooling)
    };
    let skipped_empty = 0usize;

    // CMS 与蜘蛛分池并发：CMS 16 worker，蜘蛛 32 worker，
    // 共享同一 JAR 的站点按 3 个常驻 JVM 限额排队（不阻塞其他 JAR）。
    let site_count = active_sites.len();
    let cms_sites: Vec<usize> = active_sites.iter().enumerate()
        .filter(|(_, s)| !services::search_pool::is_spider(s))
        .map(|(i, _)| i).collect();
    let spider_sites: Vec<usize> = active_sites.iter().enumerate()
        .filter(|(_, s)| services::search_pool::is_spider(s))
        .map(|(i, _)| i).collect();
    let cms_pool = std::sync::Arc::new(std::sync::Mutex::new(
        services::search_pool::SearchPoolScheduler::new(&cms_sites, std::collections::HashMap::new(), 1),
    ));
    let spider_groups = spider_sites.iter().map(|&i| {
        (i, services::search_pool::jar_group(&active_sites[i], ""))
    }).collect();
    let spider_pool = std::sync::Arc::new(std::sync::Mutex::new(
        services::search_pool::SearchPoolScheduler::new(
            &spider_sites, spider_groups, services::search_pool::JAR_GROUP_LIMIT,
        ),
    ));
    let shared = std::sync::Arc::new(active_sites);
    // 进度广播：两池共享同一计数器与总数，前端据此实时上屏（对齐上游流式搜索）。
    let finished = std::sync::Arc::new(AtomicUsize::new(0));
    let total = shared.len();
    let (cms_parts, spider_parts) = tokio::join!(
        run_search_pool(
            &app, shared.clone(), spider_url.clone(), keyword.clone(),
            cms_pool, services::search_pool::CMS_CONCURRENCY,
            finished.clone(), total,
        ),
        run_search_pool(
            &app, shared, spider_url.clone(), keyword.clone(),
            spider_pool, services::search_pool::SPIDER_CONCURRENCY,
            finished, total,
        ),
    );
    let mut parts = cms_parts;
    parts.extend(spider_parts);

    let mut all = Vec::new();
    {
        let mut c = circuit.inner.lock().expect("circuit lock poisoned");
        let mut changed = false;
        for (key, name, result) in parts {
            match result {
                None => {} // 未配置蜘蛛，非站点故障，不记账
                Some(Ok(part)) => {
                    if part.list.is_empty() {
                        c.record_empty(&key);
                    } else {
                        c.record_success(&key);
                        c.record_hit(&key);
                        all.extend(part.list);
                    }
                    changed = true;
                }
                Some(Err(e)) => {
                    let cooldown = c.record_failure(&key, &e);
                    log::warn!("搜索站点 {} 失败: {}{}", name, e,
                        if cooldown.as_secs() > 0 { format!("（冷却 {} 秒）", cooldown.as_secs()) } else { String::new() });
                    changed = true;
                }
            }
        }
        if changed {
            circuit.persist(&c);
        }
    }
    log::info!(
        "搜索 \"{}\" 完成: {} 个站点（熔断跳过 {} 冷却 / {} 空结果）, {} 条结果",
        keyword,
        site_count,
        skipped_cooling,
        skipped_empty,
        all.len()
    );

    let mut seen = std::collections::HashSet::new();
    all.retain(|vod| {
        let key = format!("{}|{}", vod.name, vod.year.clone().unwrap_or_default());
        seen.insert(key)
    });
    Ok(all)
}

// ---------- 源阶梯熔断（对齐上游 SourceCircuitBreaker）----------

/// 当前冷却中的源与失败计数（设置页「源健康」展示真实数据）。
#[tauri::command]
pub fn circuit_snapshot(circuit: State<'_, CircuitState>) -> services::source_circuit::CircuitSnapshot {
    circuit.inner.lock().expect("circuit lock poisoned").snapshot()
}

/// 手动重置熔断记录：key 为空清空全部，否则只重置指定源。
#[tauri::command]
pub fn circuit_reset(circuit: State<'_, CircuitState>, key: String) -> services::source_circuit::CircuitSnapshot {
    let mut c = circuit.inner.lock().expect("circuit lock poisoned");
    if key.is_empty() {
        c.reset("");
    } else {
        c.reset(&key);
    }
    circuit.persist(&c);
    c.snapshot()
}

// ---------- 阶段5：网盘 / WebDAV / BT ----------

#[tauri::command]
pub async fn netdisk_qr(
    config: services::netdisk::NetdiskConfig,
) -> Result<services::netdisk::QrSession, String> {
    services::netdisk::create_session(&config).await
}

#[tauri::command]
pub async fn netdisk_poll(
    config: services::netdisk::NetdiskConfig,
    state: String,
) -> Result<serde_json::Value, String> {
    services::netdisk::poll(&config, &state).await
}

/// 内置网盘服务商列表（对齐上游 MisaTV 的 driveProviderNames）。
#[tauri::command]
pub fn netdisk_providers() -> Vec<services::netdisk::ProviderInfo> {
    services::netdisk::providers()
}

/// 内嵌 WebView 网页登录配置（对齐上游 7 家网页登录）。
#[tauri::command]
pub fn netdisk_web_login_config(provider: String) -> Result<Option<services::web_login::WebLoginConfig>, String> {
    Ok(services::web_login::web_login_config(&provider))
}

/// 在主窗口登录弹窗占位区创建原生子 WebView，内嵌加载官方登录页（对齐上游 InAppWebView）。
#[tauri::command]
pub async fn netdisk_web_login_open(
    app: tauri::AppHandle,
    provider: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<services::web_login::WebLoginConfig, String> {
    // Windows 上 add_child 在同步命令/消息循环里会触发 WebView2 死锁（wry#583），
    // 必须放到独立阻塞线程执行，等主消息循环调度创建子 WebView。
    tokio::task::spawn_blocking(move || {
        services::web_login::open_embedded(&app, &provider, x, y, width, height)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// 同步内嵌登录 WebView 的位置与尺寸（窗口缩放 / 弹窗布局变化时）。
#[tauri::command]
pub fn netdisk_web_login_bounds(
    app: tauri::AppHandle,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<(), String> {
    services::web_login::sync_bounds(&app, x, y, width, height)
}

/// 刷新内嵌登录页（重新导航官方登录 URL）。
#[tauri::command]
pub fn netdisk_web_login_reload(app: tauri::AppHandle, provider: String) -> Result<(), String> {
    services::web_login::reload_embedded(&app, &provider)
}

/// 从内嵌登录 WebView2 读取该网盘全部 Cookie（含 HttpOnly）。
/// 与 open 同理必须在独立线程执行：同步命令占住主消息循环时，
/// WebView2 CookieManager 的异步回调无法及时泵送，会让 1.5s 轮询永久卡住。
#[tauri::command]
pub async fn netdisk_web_login_cookies(
    app: tauri::AppHandle,
    provider: String,
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || services::web_login::read_cookies(&app, &provider))
        .await
        .map_err(|e| e.to_string())?
}

/// 探测并刷新网盘登录态（对齐上游五个 refresh_*_session）：
/// 吸收新下发的 Set-Cookie、清除 `$` 坏键、明确区分访客态与网络异常。
#[tauri::command]
pub async fn netdisk_refresh_session(
    provider: String,
    cookie: String,
) -> services::drive_session::DriveSessionResult {
    tokio::task::spawn_blocking(move || services::drive_session::refresh_session(&provider, &cookie))
        .await
        .unwrap_or_else(|e| services::drive_session::DriveSessionResult {
            message: format!("会话探测任务失败: {e}"),
            ..Default::default()
        })
}

/// 关闭内嵌登录 WebView（只关登录页，不影响主窗）。
#[tauri::command]
pub fn netdisk_web_login_close(app: tauri::AppHandle) {
    services::web_login::close_login_window(&app)
}

/// 网盘分享免转存取链（夸克/UC），只返回直链，不转存到用户网盘。
#[tauri::command]
pub async fn netdisk_resolve(
    provider: String,
    share_url: String,
    cookie: String,
) -> Result<Vec<services::netdisk::ShareFile>, String> {
    services::netdisk::resolve_share(&provider, &share_url, &cookie).await
}

#[tauri::command]
pub fn save_netdisk(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    account: crate::models::NetdiskAccount,
) -> Result<(), String> {
    let mut next = store.snapshot();
    next.netdisks.retain(|a| a.provider != account.provider);
    next.netdisks.push(account);
    store.patch(serde_json::to_value(next.clone()).map_err(|e| e.to_string())?)?;
    // 与 delete_netdisk 对齐：保存后立刻同步蜘蛛壳，UC TV token 也要立即生效。
    if let Ok(dir) = app.path().app_data_dir() {
        let cache_dir = dir.join("spider_cache").to_string_lossy().to_string();
        let seed: HashMap<String, String> = HashMap::new();
        let _ =
            services::spider_runtime::sync_drive_accounts(&app, &next.netdisks, &seed, &cache_dir);
    }
    Ok(())
}

/// 网盘「退出」：删除本机凭据，并立刻把剩余凭据同步给蜘蛛壳，
/// 避免加固壳仍从 `spider_cache` 旧 Cookie 读到已退出的账号。
#[tauri::command]
pub fn delete_netdisk(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    provider: String,
) -> Result<(), String> {
    let mut next = store.snapshot();
    next.netdisks.retain(|a| a.provider != provider);
    store.patch(serde_json::to_value(next.clone()).map_err(|e| e.to_string())?)?;
    if let Ok(dir) = app.path().app_data_dir() {
        let cache_dir = dir.join("spider_cache").to_string_lossy().to_string();
        let seed: HashMap<String, String> = HashMap::new();
        // 同步失败不能回滚删除：凭据已经从 state.json 移除，下次取链也会再同步。
        let _ =
            services::spider_runtime::sync_drive_accounts(&app, &next.netdisks, &seed, &cache_dir);
    }
    Ok(())
}

// ---------- UC TV 授权（对齐上游 uc_tv_token.dart） ----------

#[tauri::command]
pub fn uc_tv_create(device_id: Option<String>) -> Result<services::uc_tv::UcTvSession, String> {
    services::uc_tv::create(device_id)
}

#[tauri::command]
pub fn uc_tv_poll(
    req_id: String,
    query_token: String,
    device_id: String,
) -> Result<services::uc_tv::UcTvPoll, String> {
    services::uc_tv::poll(&req_id, &query_token, &device_id)
}

#[tauri::command]
pub fn uc_tv_exchange(
    req_id: String,
    device_id: String,
    code: String,
) -> Result<services::uc_tv::UcTvExchange, String> {
    services::uc_tv::exchange(&req_id, &device_id, &code)
}

#[tauri::command]
pub async fn webdav_list(
    config: services::webdav::WebDavConfig,
    path: Option<String>,
) -> Result<Vec<services::webdav::WebDavEntry>, String> {
    Ok(services::webdav::browse(&config, path.as_deref())
        .await?
        .entries)
}

/// WebDAV 双向同步（对齐上游 AppState.syncViaWebDav）：
/// 拉取远端同步包 → 按 LWW 墓碑合并进本机 → 把合并结果写回远端。
/// 只同步历史 / 收藏 / 片头片尾 / 订阅名称，不传订阅内容与账号凭据。
#[tauri::command]
pub async fn webdav_sync(
    store: State<'_, StateStore>,
    config: services::webdav::WebDavConfig,
    remote_path: String,
    device_name: String,
) -> Result<services::sync_bundle::SyncMergeReport, String> {
    let mut merged_state = store.snapshot();
    // 对齐上游 legacy_sync_guard.dart：显式配对后成员包写入独立资源，
    // 旧端可写的 sync.json 绝不承载成员数据；未配对时继续读旧包但做冲突隔离。
    let pairing_id = merged_state.sync_settings.sync_pairing_id.trim().to_string();
    let mut path = services::webdav::normalize_remote_path(&remote_path);
    if !pairing_id.is_empty() {
        let viewer_id = if merged_state.active_viewer_id.trim().is_empty() {
            "viewer-default"
        } else {
            merged_state.active_viewer_id.trim()
        };
        let member = services::legacy_sync_guard::member_resource(&pairing_id, viewer_id)
            .ok_or_else(|| "同步配对 ID 或成员 ID 非法".to_string())?;
        let base = std::path::Path::new(&path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "/MisaTV".into());
        path = services::webdav::normalize_remote_path(&format!("{base}/{member}"));
        if services::legacy_sync_guard::is_legacy_writable_resource(&path) {
            return Err("成员同步禁止写入旧端 sync.json 资源".into());
        }
    }

    // 1) 拉取远端（await 期间不持 state 锁）。
    let remote = services::webdav::get_text(&config, &path).await?;
    let mut report = services::sync_bundle::SyncMergeReport::default();
    if let Some(text) = remote {
        if !text.trim().is_empty() {
            let mut bundle = services::sync_bundle::parse_bundle(&text)?;
            if services::legacy_sync_guard::is_legacy_writable_resource(&path) {
                // 旧 v2 包缺可靠删除版本时，与本地墓碑/清空冲突的条目隔离，不复活已删历史。
                let keys: Vec<String> = bundle
                    .history
                    .items
                    .iter()
                    .map(services::sync_bundle::history_key)
                    .collect();
                let verdict = services::legacy_sync_guard::intake_legacy_v2_history(
                    &keys,
                    &bundle.history.item_versions,
                    &bundle.history.deleted_versions,
                    Some(&bundle.history.clear_version),
                    &merged_state.history_deleted_versions,
                    Some(&merged_state.history_clear_version),
                );
                if !verdict.quarantined_keys.is_empty() {
                    log::warn!(
                        "[WebDavSync] 旧 v2 包隔离 {} 条与墓碑冲突的历史",
                        verdict.quarantined_keys.len()
                    );
                    bundle.history.items.retain(|i| {
                        verdict.accepted_keys.contains(&services::sync_bundle::history_key(i))
                    });
                }
            }
            report = services::sync_bundle::apply_bundle(&mut merged_state, &bundle);
        }
    }

    // 2) 用合并后的状态构建新包（历史版本/墓碑取合并后的值）。
    let bundle = services::sync_bundle::build_bundle(&merged_state, &device_name, now_millis());
    let payload = serde_json::to_string(&bundle).map_err(|e| e.to_string())?;

    // 3) 写回远端，成功后才落盘本机并更新时间戳（避免写失败却改了同步时间）。
    services::webdav::put_text(&config, &path, &payload).await?;
    let now = now_millis();
    merged_state.sync_settings.remote_path = path.clone();
    merged_state.sync_settings.last_sync_at = now;
    merged_state.sync_settings.dav_server_url = config.url.trim_end_matches('/').to_string();
    report.pushed = true;
    // 用 mutate 整体替换，保证历史墓碑表等新字段一起落盘。
    store.mutate(|state| *state = merged_state)?;
    log::info!(
        "WebDAV 同步完成: {} → {}（历史 {} · 收藏 {} · 片头片尾 {} · 订阅名 {}）",
        config.url,
        path,
        report.history_accepted,
        report.favorites_changed,
        report.skips_changed,
        report.profile_names_changed
    );
    Ok(report)
}

/// 上传本机订阅链接到 WebDAV（对齐上游 SubscriptionLinks.upload）：
/// 写 `<remotePath>.subscriptions.json`，只含 http(s) 且无 userinfo 的地址，合并保留远端已有条目。
#[tauri::command]
pub async fn webdav_upload_subscriptions(
    store: State<'_, StateStore>,
    config: services::webdav::WebDavConfig,
    remote_path: String,
    selected: Vec<String>,
) -> Result<usize, String> {
    if selected.is_empty() {
        return Ok(0);
    }
    let base = services::webdav::normalize_remote_path(&remote_path);
    let path = format!("{}.subscriptions.json", base);
    fn allowed(url: &str) -> bool {
        let u = url.trim();
        if !u.starts_with("http://") && !u.starts_with("https://") {
            return false;
        }
        if let Ok(parsed) = reqwest::Url::parse(u) {
            !parsed.host_str().unwrap_or_default().is_empty()
                && parsed.username().is_empty()
                && parsed.password().is_none()
                && !u.chars().any(|c| c.is_whitespace() || c == '\\')
        } else {
            false
        }
    }
    let state = store.snapshot();
    let mut links: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    // 保留远端已有条目。
    if let Some(text) = services::webdav::get_text(&config, &path).await? {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
            if value.get("version").and_then(|v| v.as_i64()) == Some(1) {
                if let Some(obj) = value.get("links").and_then(|v| v.as_object()) {
                    for (k, v) in obj {
                        if allowed(k) {
                            if let Some(name) = v.as_str() {
                                links.insert(k.clone(), serde_json::Value::String(name.to_string()));
                            }
                        }
                    }
                }
            }
        }
    }
    let mut added = 0usize;
    for site in &state.site_configs {
        let api = site.api.trim();
        if !allowed(api) || !selected.iter().any(|s| s.trim() == api) {
            continue;
        }
        links.insert(api.to_string(), serde_json::Value::String(site.name.clone()));
        added += 1;
    }
    if links.is_empty() {
        return Ok(0);
    }
    let payload = serde_json::json!({ "version": 1, "links": links });
    services::webdav::put_text(&config, &path, &payload.to_string()).await?;
    Ok(added)
}

/// 从 WebDAV 读取远端订阅链接（对齐上游 SubscriptionLinks.read）：
/// 返回本机尚缺少的 {url: name}（调用方展示勾选后再逐条导入）。
#[tauri::command]
pub async fn webdav_read_subscriptions(
    store: State<'_, StateStore>,
    config: services::webdav::WebDavConfig,
    remote_path: String,
) -> Result<serde_json::Value, String> {
    let base = services::webdav::normalize_remote_path(&remote_path);
    let path = format!("{}.subscriptions.json", base);
    let text = match services::webdav::get_text(&config, &path).await? {
        Some(t) => t,
        None => return Ok(serde_json::json!({})),
    };
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("远端订阅列表不是合法 JSON: {e}"))?;
    let links = value.get("links").and_then(|v| v.as_object())
        .ok_or_else(|| "远端订阅列表格式无效".to_string())?;
    let state = store.snapshot();
    let local: std::collections::HashSet<&str> = state
        .site_configs
        .iter()
        .map(|s| s.api.trim())
        .collect();
    let mut out = serde_json::Map::new();
    for (url, name) in links {
        if local.contains(url.as_str()) {
            continue;
        }
        if let Some(n) = name.as_str() {
            out.insert(url.clone(), serde_json::Value::String(n.to_string()));
        }
    }
    Ok(serde_json::Value::Object(out))
}

#[tauri::command]
pub fn save_webdav(
    store: State<'_, StateStore>,
    mut account: crate::models::WebDavAccount,
) -> Result<(), String> {
    // 稳定 id：供 `wrapDavPlayUrl` 与本机中继注入 Basic 认证使用。
    if account.id.trim().is_empty() {
        let seed = format!("{}|{}", account.name, account.url);
        let mut hash: u64 = 0xcbf29ce484222325;
        for b in seed.bytes() {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        account.id = format!("dav-{hash:016x}");
    }
    let mut next = store.snapshot();
    next.webdavs.retain(|a| a.name != account.name && a.id != account.id);
    next.webdavs.push(account);
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(())
}

#[tauri::command]
pub fn parse_magnet(uri: String) -> Result<services::bt::BtInfo, String> {
    services::bt::parse_magnet(&uri)
}

#[tauri::command]
pub async fn probe_range(url: String) -> Result<services::bt::BtStream, String> {
    services::bt::probe_range(&url).await
}

// ---------- 阶段6：蜘蛛运行时 / Syncplay / EPG ----------

#[tauri::command]
pub fn spider_runtimes() -> Vec<services::spider::RuntimeInfo> {
    services::spider::detect()
}

#[tauri::command]
pub async fn spider_execute(
    config: services::spider::SpiderConfig,
    app: tauri::AppHandle,
) -> Result<serde_json::Value, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    services::spider::execute(&config, &dir).await
}

#[tauri::command]
pub fn spider_shell_info() -> services::spider::jar::ShellInfo {
    services::spider::jar::shell_info()
}

#[tauri::command]
pub async fn epg_fetch(
    url: String,
    channel: Option<String>,
) -> Result<Vec<services::epg::Programme>, String> {
    services::epg::fetch(&url, channel.as_deref()).await
}

#[tauri::command]
pub fn epg_parse(
    xml: String,
    channel: Option<String>,
) -> Result<Vec<services::epg::Programme>, String> {
    services::epg::parse_xmltv_legacy(&xml, channel.as_deref())
}

/// 对齐上游 EpgService.loadFor：按当前订阅的 EPG 地址 + 频道 tvg-id/tvg-name/name 加载
/// 当前 / 下一档节目（6h 缓存 + 同日判定 + gzip/GBK + 多源合并 + 失败回退旧缓存）。
#[tauri::command]
pub async fn epg_status(
    store: State<'_, StateStore>,
    time_zone: Option<String>,
    refresh: Option<bool>,
) -> Result<std::collections::HashMap<String, services::epg::EpgEntry>, String> {
    let state = store.snapshot();
    let refs: Vec<services::epg::EpgChannelRef> = state.live_channels.iter()
        .map(services::epg::EpgChannelRef::from_live)
        .collect();
    Ok(services::epg::load_entries_for(
        &state.settings.epg_url,
        time_zone.as_deref().unwrap_or(""),
        &refs,
        refresh.unwrap_or(false),
    ).await)
}

// ---------- 在线字幕（对齐上游 lib/services/subtitle/*）----------

#[tauri::command]
pub async fn subtitle_search(
    store: State<'_, StateStore>,
    query: services::subtitle::SubtitleQuery,
) -> Result<Vec<services::subtitle::SubtitleCandidate>, String> {
    let settings = store.snapshot().settings;
    Ok(services::subtitle::search_subtitles(
        query,
        &settings.asrt_token,
        &settings.custom_sub_api,
    )
    .await)
}

#[tauri::command]
pub async fn subtitle_download(
    store: State<'_, StateStore>,
    app: tauri::AppHandle,
    candidate: services::subtitle::SubtitleCandidate,
) -> Result<services::subtitle::SubtitleDownloadResult, String> {
    let settings = store.snapshot().settings;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    services::subtitle::download_subtitle(
        &candidate,
        &settings.asrt_token,
        &settings.custom_sub_api,
        &dir,
    )
    .await
}

#[tauri::command]
pub fn subtitle_select_cached(
    app: tauri::AppHandle,
    candidate: services::subtitle::SubtitleCandidate,
    choice_name: String,
) -> Result<services::subtitle::SubtitleDownloadResult, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    services::subtitle::select_cached_subtitle(&candidate, &choice_name, &dir)
}

// ---------- 随片字幕（对齐上游 subtitle_sidecar.dart）----------

#[tauri::command]
pub async fn subtitle_sidecar_load(
    app: tauri::AppHandle,
    track: services::subtitle_sidecar::SubtitleSidecar,
) -> Result<services::subtitle::SubtitleDownloadResult, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    services::subtitle_sidecar::load_sidecar(&track, &dir).await
}

#[tauri::command]
pub fn subtitle_sidecars_for_local(path: String) -> Vec<services::subtitle_sidecar::SubtitleSidecar> {
    services::subtitle_sidecar::local_sidecars(std::path::Path::new(&path), None)
}

#[tauri::command]
pub async fn subtitle_sidecars_for_alist(url: String) -> Vec<services::subtitle_sidecar::SubtitleSidecar> {
    services::subtitle_sidecar::alist_sidecars(&url).await
}

/// WebDAV 同目录随片字幕：沿用该服务器的 Basic 认证，移除服务器后字幕立即失效。
#[tauri::command]
pub async fn subtitle_sidecars_for_webdav(
    store: State<'_, StateStore>,
    server_url: String,
    video_path: String,
) -> Result<Vec<services::subtitle_sidecar::SubtitleSidecar>, String> {
    let state = store.snapshot();
    let Some(account) = state.webdavs.iter().find(|w| w.url.trim() == server_url.trim()) else {
        return Ok(Vec::new());
    };
    let cfg = services::webdav::WebDavConfig {
        id: account.id.clone(),
        url: account.url.clone(),
        username: account.username.clone(),
        password: account.password.clone(),
    };
    let parent = video_path.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
    let Ok(entries) = services::webdav::list(&cfg, Some(&parent)).await else {
        return Ok(Vec::new());
    };
    let video_name = video_path.rsplit('/').next().unwrap_or("");
    let auth = if account.username.is_empty() {
        String::new()
    } else {
        use base64::Engine;
        format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(
            format!("{}:{}", account.username, account.password)
        ))
    };
    let expected = (account.url.clone(), account.username.clone());
    let store_owned: StateStore = (&*store).clone();
    let allowed: std::sync::Arc<dyn Fn() -> bool + Send + Sync> = std::sync::Arc::new(move || {
        store_owned.snapshot().webdavs.iter().any(|w| {
            w.url == expected.0 && w.username == expected.1
        })
    });
    Ok(services::subtitle_sidecar::webdav_sidecars(
        &cfg.url, &auth, &video_path, video_name, &entries, Some(allowed),
    ))
}

// ---------- 直播回看（对齐上游 live/catchup.dart）----------

#[tauri::command]
pub fn live_catchup_url(
    live_url: String,
    catchup_source: String,
    catchup_type: String,
    start_ms: i64,
    end_ms: i64,
    tz_offset_sec: i64,
) -> Option<services::catchup::CatchupResult> {
    services::catchup::build_catchup_url(
        &live_url,
        &catchup_source,
        &catchup_type,
        services::catchup::CatchupProgram { start_ms, end_ms },
        chrono_ms_now(),
        tz_offset_sec,
    )
}

fn chrono_ms_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 抓取远程直播订阅并解析成频道列表（对齐上游 live_service.fetch）。
#[tauri::command]
pub async fn fetch_live_subscription(
    url: String,
) -> Result<Vec<crate::models::LiveChannel>, String> {
    services::live::fetch_subscription(&url).await
}

/// 导出当前直播频道为 TXT / M3U（对齐上游 `live/live_export.dart`）。
/// 纯本地格式化，不发请求；文件名由前端传本地日期，避免引入时区依赖。
#[tauri::command]
pub fn live_export(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    format: String,
    name: Option<String>,
    date: Option<String>,
    save: Option<bool>,
) -> serde_json::Value {
    let state = store.snapshot();
    let is_m3u = format.eq_ignore_ascii_case("m3u");
    let content = if is_m3u {
        services::live_export::render_m3u(&state.live_channels)
    } else {
        services::live_export::render_txt(&state.live_channels)
    };
    let ext = if is_m3u { "m3u" } else { "txt" };
    let filename = services::live_export::suggested_name(
        name.as_deref().unwrap_or("直播源"),
        date.as_deref().unwrap_or(""),
        ext,
    );
    let mut saved_path = String::new();
    if save.unwrap_or(false) {
        if let Ok(dir) = app.path().app_data_dir().map(|d| d.join("exports")) {
            if std::fs::create_dir_all(&dir).is_ok() {
                let path = dir.join(&filename);
                if std::fs::write(&path, content.as_bytes()).is_ok() {
                    saved_path = path.to_string_lossy().into_owned();
                }
            }
        }
    }
    serde_json::json!({
        "content": content,
        "filename": filename,
        "format": if is_m3u { "m3u" } else { "txt" },
        "channels": state.live_channels.len(),
        "savedPath": saved_path,
    })
}

/// 播放前解析直播频道最终地址（跟随 302 到真实 m3u8），对齐上游 _resolveFinalUrl。
#[tauri::command]
pub async fn resolve_live_url(
    url: String,
    ua: Option<String>,
    referer: Option<String>,
    origin: Option<String>,
) -> String {
    services::live::resolve_live_url(
        &url,
        ua.as_deref().unwrap_or(""),
        referer.as_deref().unwrap_or(""),
        origin.as_deref().unwrap_or(""),
    )
    .await
}

/// 直播起播前快速预检（主清单 / 子清单 / 首片），提前识别 661 等源站拒绝并自动换线路。
#[tauri::command]
pub async fn probe_live_stream(
    url: String,
    ua: Option<String>,
    referer: Option<String>,
    origin: Option<String>,
) -> serde_json::Value {
    services::live::probe_live_stream(
        &url,
        ua.as_deref().unwrap_or(""),
        referer.as_deref().unwrap_or(""),
        origin.as_deref().unwrap_or(""),
    )
    .await
}

/// 直播起播准备一体化：解析最终地址 + 预检 + 被拒重新解析换节点重试（后端带日志）。
#[tauri::command]
pub async fn live_prepare_url(
    url: String,
    ua: Option<String>,
    referer: Option<String>,
    origin: Option<String>,
    attempts: Option<usize>,
) -> serde_json::Value {
    services::live::live_prepare_url(
        &url,
        ua.as_deref().unwrap_or(""),
        referer.as_deref().unwrap_or(""),
        origin.as_deref().unwrap_or(""),
        attempts.unwrap_or(4),
    )
    .await
}

#[tauri::command]
pub fn sync_create(
    state: State<'_, services::sync::SyncState>,
    name: String,
    media: String,
    user: String,
) -> services::sync::SyncRoom {
    state.create(name, media, user)
}

#[tauri::command]
pub fn sync_join(
    state: State<'_, services::sync::SyncState>,
    id: String,
    user: String,
) -> Result<services::sync::SyncRoom, String> {
    state.join(&id, user)
}

#[tauri::command]
pub fn sync_command(
    state: State<'_, services::sync::SyncState>,
    cmd: services::sync::SyncCommand,
) -> Result<services::sync::SyncRoom, String> {
    state.command(cmd)
}

#[tauri::command]
pub fn sync_list(state: State<'_, services::sync::SyncState>) -> Vec<services::sync::SyncRoom> {
    state.list()
}

#[tauri::command]
pub fn sync_position(state: State<'_, services::sync::SyncState>, id: String) -> Option<f64> {
    state.current_position(&id)
}

/// 把最近 7 天的运行日志复制到可访问目录，返回目标目录路径。
#[tauri::command]
pub fn export_logs(app: tauri::AppHandle) -> Result<String, String> {
    use std::{fs, path::PathBuf};

    let src = services::app_log::log_dir(&app).ok_or_else(|| "无法定位日志目录".to_string())?;
    if !src.exists() {
        return Err("暂无运行日志".to_string());
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(p) = app.path().download_dir() {
        candidates.push(p.join("MisaTV-logs"));
    }
    if let Ok(p) = app.path().document_dir() {
        candidates.push(p.join("MisaTV-logs"));
    }
    if let Ok(p) = app.path().app_data_dir() {
        candidates.push(p.join("logs_export"));
    }
    let dest = candidates
        .into_iter()
        .find(|p| fs::create_dir_all(p).is_ok())
        .ok_or_else(|| "无法创建日志导出目录".to_string())?;

    let mut copied = 0usize;
    for entry in fs::read_dir(&src).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|s| s.to_str()) != Some("log") {
            continue;
        }
        if let Some(name) = path.file_name() {
            if fs::copy(&path, dest.join(name)).is_ok() {
                copied += 1;
            }
        }
    }
    log::info!("导出运行日志 {} 个文件到 {}", copied, dest.display());
    Ok(format!("{}（{} 个文件）", dest.display(), copied))
}

/// 把前端生成的文本报告（审计报告等）写到用户可访问目录，返回完整路径。
#[tauri::command]
pub fn export_report(
    app: tauri::AppHandle,
    file_name: String,
    content: String,
) -> Result<String, String> {
    use std::{fs, path::PathBuf};

    // 只允许简单文件名，避免路径穿越。
    let safe: String = file_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let safe = if safe.is_empty() { "report.json".to_string() } else { safe };

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(p) = app.path().download_dir() {
        candidates.push(p.join("MisaTV-reports"));
    }
    if let Ok(p) = app.path().document_dir() {
        candidates.push(p.join("MisaTV-reports"));
    }
    if let Ok(p) = app.path().app_data_dir() {
        candidates.push(p.join("reports_export"));
    }
    let dir = candidates
        .into_iter()
        .find(|p| fs::create_dir_all(p).is_ok())
        .ok_or_else(|| "无法创建报告导出目录".to_string())?;
    let path = dir.join(safe);
    fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

/// 拉取用户自行配置的弹幕接口文本（XML / JSON / 纯文本），供播放器本地解析。
#[tauri::command]
pub async fn fetch_text(
    url: String,
    user_agent: Option<String>,
    referer: Option<String>,
) -> Result<String, String> {
    let ua = user_agent.unwrap_or_else(|| "MisaTV-Desktop/2.90".into());
    let mut headers: Vec<(&str, &str)> = Vec::new();
    if let Some(ref r) = referer {
        headers.push(("Referer", r.as_str()));
        headers.push(("Accept", "application/json, text/plain, */*"));
    }
    let text = crate::services::doh::get_text_with_headers(&url, &ua, &headers).await?;
    if text.len() > 2 * 1024 * 1024 {
        return Err("弹幕接口返回内容超过 2MB".to_string());
    }
    Ok(text)
}

// ---------- 媒体服务器（Emby / Jellyfin）----------

#[tauri::command]
pub async fn media_server_test(
    server: MediaServer,
) -> Result<services::media_server::ServerInfo, String> {
    services::media_server::test(&server).await
}

#[tauri::command]
pub async fn media_server_libraries(
    server: MediaServer,
) -> Result<Vec<services::media_server::MediaLibrary>, String> {
    services::media_server::libraries(&server).await.map_err(|e| e.to_string())
}

/// 与上游 `openLibraries` 对齐：读取媒体库并在拒绝时自动纠正误填的用户名。
#[tauri::command]
pub async fn media_server_open_libraries(
    server: MediaServer,
) -> Result<services::media_server::OpenedLibraries, String> {
    services::media_server::open_libraries(&server).await
}

#[tauri::command]
pub async fn media_server_items(
    server: MediaServer,
    parent_id: String,
    search: String,
) -> Result<Vec<services::media_server::MediaItem>, String> {
    services::media_server::items(&server, &parent_id, &search).await
}

#[tauri::command]
pub async fn media_server_episodes(
    server: MediaServer,
    series_id: String,
) -> Result<Vec<services::media_server::MediaItem>, String> {
    services::media_server::episodes(&server, &series_id).await
}

#[tauri::command]
pub fn media_server_image_url(server: MediaServer, item_id: String) -> String {
    let raw = services::media_server::image_url(
        &server,
        &services::media_server::MediaItem {
            id: item_id,
            name: String::new(),
            subtitle: String::new(),
            kind: String::new(),
            series_name: String::new(),
            season_number: 0,
            episode_number: 0,
            played: false,
            position_ms: 0,
            is_series: false,
            is_playable: true,
            series_id: String::new(),
            date_last_media_added: 0,
            run_time_ms: 0,
        },
    );
    if raw.is_empty() {
        return String::new();
    }
    // 上游 imageHeaders：凭据只走请求头。本机 /img 代理透传认证头并缓存，避免 api_key 进 URL。
    let headers = services::media_server::image_headers(&server).unwrap_or_default();
    let mut auth_key = "";
    let mut auth_value = "";
    for (k, v) in &headers {
        if k.eq_ignore_ascii_case("authorization") || k.eq_ignore_ascii_case("x-emby-token") {
            auth_key = k.as_str();
            auth_value = v.as_str();
            break;
        }
    }
    services::image_proxy::relay_image_url_with_auth(&raw, "", auth_key, auth_value)
}

#[tauri::command]
pub fn media_server_stream_url(server: MediaServer, item_id: String) -> String {
    services::media_server::stream_url(
        &server,
        &services::media_server::MediaItem {
            id: item_id,
            name: String::new(),
            subtitle: String::new(),
            kind: String::new(),
            series_name: String::new(),
            season_number: 0,
            episode_number: 0,
            played: false,
            position_ms: 0,
            is_series: false,
            is_playable: true,
            series_id: String::new(),
            date_last_media_added: 0,
            run_time_ms: 0,
        },
    )
}

/// 媒体服务器账号密码登录（对齐上游 signIn）：成功后返回带 token/userId 的配置。
#[tauri::command]
pub async fn media_server_sign_in(
    server: MediaServer,
    username: String,
    password: String,
) -> Result<MediaServer, String> {
    services::media_server::sign_in(&server, &username, &password).await
}

/// 按集解析真实播放源（对齐上游 resolveEpisode）：PlaybackInfo → 直链 + Authorization 头。
#[tauri::command]
pub async fn media_server_resolve_episode(
    server: MediaServer,
    entry_url: String,
) -> Result<services::media_server::ResolvedPlayback, String> {
    services::media_server::resolve_episode(&server, &entry_url).await
}

/// 拉取媒体服务器时间轴（章节 / Trickplay / 片头片尾可靠区间）。
#[tauri::command]
pub async fn media_server_timeline_fetch(
    server: MediaServer,
    item_id: String,
) -> Result<services::media_server_timeline::MediaServerTimelineData, String> {
    services::media_server::timeline(&server, &item_id).await
}

// ---------- 自绘标题栏窗口控制（对齐上游桌面端无边框窗口） ----------
// Tauri 2 的 Window::minimize/unmaximize/maximize/set_fullscreen/
// set_always_on_top/start_dragging 仅在 desktop 目标存在；Android 上窗口由
// 系统管理，这些命令保持注册但为 no-op（前端无需按平台分支调用）。
#[cfg(desktop)]
fn win_minimize(w: &tauri::Window) -> Result<(), tauri::Error> {
    w.minimize()
}
#[cfg(not(desktop))]
fn win_minimize(w: &tauri::Window) -> Result<(), tauri::Error> {
    let _ = w;
    Ok(())
}

#[cfg(desktop)]
fn win_maximize(w: &tauri::Window) -> Result<(), tauri::Error> {
    w.maximize()
}
#[cfg(not(desktop))]
fn win_maximize(w: &tauri::Window) -> Result<(), tauri::Error> {
    let _ = w;
    Ok(())
}

#[cfg(desktop)]
fn win_unmaximize(w: &tauri::Window) -> Result<(), tauri::Error> {
    w.unmaximize()
}
#[cfg(not(desktop))]
fn win_unmaximize(w: &tauri::Window) -> Result<(), tauri::Error> {
    let _ = w;
    Ok(())
}

#[cfg(desktop)]
fn win_set_fullscreen(w: &tauri::Window, on: bool) -> Result<(), tauri::Error> {
    w.set_fullscreen(on)
}
#[cfg(not(desktop))]
fn win_set_fullscreen(w: &tauri::Window, on: bool) -> Result<(), tauri::Error> {
    let _ = (w, on);
    Ok(())
}

#[cfg(desktop)]
fn win_set_always_on_top(w: &tauri::Window, on: bool) -> Result<(), tauri::Error> {
    w.set_always_on_top(on)
}
#[cfg(not(desktop))]
fn win_set_always_on_top(w: &tauri::Window, on: bool) -> Result<(), tauri::Error> {
    let _ = (w, on);
    Ok(())
}

#[cfg(desktop)]
fn win_start_dragging(w: &tauri::Window) -> Result<(), tauri::Error> {
    w.start_dragging()
}
#[cfg(not(desktop))]
fn win_start_dragging(w: &tauri::Window) -> Result<(), tauri::Error> {
    let _ = w;
    Ok(())
}

#[tauri::command]
pub fn window_minimize(window: tauri::Window) {
    let _ = win_minimize(&window);
}

#[tauri::command]
pub fn window_toggle_maximize(window: tauri::Window) {
    let maximized = window.is_maximized().unwrap_or(false);
    let _ = if maximized {
        win_unmaximize(&window)
    } else {
        win_maximize(&window)
    };
}

/// 播放器全屏：对齐上游桌面端的窗口级全屏（set_fullscreen）。
/// mpv 画面是嵌入主窗口的子窗口，窗口进入全屏后会 resize，
/// 前端 resize 监听会调用 syncVideo 重新贴合客户区。
#[tauri::command]
pub fn window_toggle_fullscreen(window: tauri::Window) {
    let full = window.is_fullscreen().unwrap_or(false);
    log::info!("[Window] toggle fullscreen: {} -> {}", full, !full);
    let _ = win_set_fullscreen(&window, !full);
}

#[tauri::command]
pub fn window_close(window: tauri::Window) {
    let _ = window.close();
}

/// 直播播放器顶栏「置顶」：对齐上游 _toggleAlwaysOnTop（仅本次播放生效）。
#[tauri::command]
pub fn window_set_always_on_top(window: tauri::Window, on: bool) {
    log::info!("[Window] set always_on_top: {}", on);
    let _ = win_set_always_on_top(&window, on);
}

/// 直播播放器顶栏「画中画 / 小窗」：对齐上游 _toggleMini 的桌面等效实现——
/// 缩小主窗口并置顶，再点一次恢复原尺寸与位置。mpv 子窗口随窗口 resize 由
/// 前端 syncVideo 重新贴合。
#[tauri::command]
pub fn window_toggle_pip(window: tauri::Window) -> bool {
    use std::sync::Mutex;
    static PIP_RESTORE: Mutex<
        Option<(
            tauri::PhysicalSize<u32>,
            tauri::PhysicalPosition<i32>,
            bool,
            bool,
        )>,
    > = Mutex::new(None);
    let mut guard = match PIP_RESTORE.lock() {
        Ok(g) => g,
        Err(_) => return false,
    };
    if let Some((size, pos, was_maximized, was_always_on_top)) = guard.take() {
        let _ = win_set_fullscreen(&window, false);
        let _ = win_unmaximize(&window);
        let _ = window.set_min_size(Some(tauri::PhysicalSize::new(
            services::window_layout::MIN_WINDOW_WIDTH,
            services::window_layout::MIN_WINDOW_HEIGHT,
        )));
        let _ = window.set_size(size);
        let _ = window.set_position(pos);
        let _ = win_set_always_on_top(&window, was_always_on_top);
        if was_maximized {
            let _ = win_maximize(&window);
        }
        log::info!("[Window] exit pip: restore size/pos/maximized/on-top");
        return false;
    }
    if let Ok(size) = window.inner_size() {
        let pos = window
            .outer_position()
            .map(|p| tauri::PhysicalPosition { x: p.x, y: p.y })
            .unwrap_or(tauri::PhysicalPosition { x: 80, y: 80 });
        *guard = Some((
            size,
            pos,
            window.is_maximized().unwrap_or(false),
            window.is_always_on_top().unwrap_or(false),
        ));
    }
    let _ = win_set_always_on_top(&window, true);
    let _ = window.set_size(tauri::PhysicalSize::new(480, 300));
    let _ = window.set_position(tauri::PhysicalPosition::new(80, 80));
    log::info!("[Window] enter pip: 480x300 always-on-top");
    true
}

/// 独立播放器窗口按视频分辨率切横 / 竖版（对齐上游 `video_window_fit.dart`）。
/// 只在分辨率真的变了才调用：同一段视频里用户自己拖过的尺寸不会被反复覆盖。
#[tauri::command]
pub fn window_fit_video(
    window: tauri::Window,
    width: u32,
    height: u32,
) -> Option<serde_json::Value> {
    let monitor = window.current_monitor().ok().flatten()?;
    let area = monitor.work_area();
    let work_w = area.size.width;
    let work_h = area.size.height;
    let (w, h) = services::window_layout::window_size_for_video(width, height, work_w, work_h);
    let (min_w, min_h) = services::window_layout::portrait_window_minimum(width, height);
    let _ = window.set_min_size(Some(tauri::PhysicalSize::new(min_w, min_h)));
    let _ = window.set_size(tauri::PhysicalSize::new(w, h));
    // 在新尺寸下按工作区居中。
    let x = area.position.x + ((work_w as i64 - w as i64) / 2) as i32;
    let y = area.position.y + ((work_h as i64 - h as i64) / 2) as i32;
    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    log::info!("[Window] fit video {width}x{height} -> {w}x{h} (min {min_w}x{min_h})");
    Some(serde_json::json!({
        "width": w, "height": h, "minWidth": min_w, "minHeight": min_h
    }))
}

/// 所有页面顶部拖拽：由前端在 pointerdown 时调用，覆盖详情 / 播放器 /
/// 二级及以下页面——这些页面会隐藏全局标题栏，只靠 `data-tauri-drag-region`
/// 无法覆盖到页面自己的顶栏。
#[tauri::command]
pub fn window_start_drag(window: tauri::Window) {
    let _ = win_start_dragging(&window);
}

/// 前端关键节点日志写入运行日志（播放器诊断用）。
/// 前端 console 不落盘，播放卡死时无法从日志判断卡在 create / loadFile / watchdog，
/// 因此提供此通道把状态写进 misatv-*.log，便于下次精准定位。
#[tauri::command]
pub fn log_frontend(message: String) {
    log::info!("[Frontend] {}", message);
}

/// 清空播放缓存：删除本机封面图缓存（img-cache）与边播磁盘缓存（cache/stream）中
/// 的已知未保护条目，不动 downloads/、收藏 / 历史 / 订阅 / state.json。
/// 对齐上游 `stream_cache_io.dart::clearWithResult` 与设置页「清空播放缓存」。
/// 返回清理的文件数。
#[tauri::command]
pub fn clear_play_cache(app: tauri::AppHandle) -> Result<usize, String> {
    use std::fs;
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("无法定位数据目录: {}", e))?
        .join("img-cache");
    let mut removed = 0usize;
    if dir.exists() {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    match fs::remove_file(&path) {
                        Ok(_) => removed += 1,
                        Err(e) => log::warn!("[Cache] 删除缓存文件失败 {}: {}", path.display(), e),
                    }
                }
            }
        }
    }
    let stream_reclaimed = services::stream_cache::clear(false);
    removed += if stream_reclaimed > 0 { 1 } else { 0 };
    log::info!("[Cache] 已清空播放缓存 {} 个文件，边播缓存回收 {} 字节", removed, stream_reclaimed);
    Ok(removed)
}

/// 边播磁盘缓存状态（对齐上游 StreamDiskCache.entries / info）。
#[tauri::command]
pub fn stream_cache_info() -> serde_json::Value {
    let info = services::stream_cache::info();
    let entries = services::stream_cache::entries();
    serde_json::json!({
        "info": info,
        "entries": entries,
    })
}

/// 按配额压缩边播缓存，返回实际回收字节与淘汰条数。
#[tauri::command]
pub fn stream_cache_compress(quota_mb: Option<u64>, include_retained: Option<bool>) -> serde_json::Value {
    serde_json::json!(services::stream_cache::compress(
        quota_mb,
        include_retained.unwrap_or(false),
    ))
}

/// 固定/保留单条边播缓存，防止被 LRU 淘汰与清缓存删除。
#[tauri::command]
pub fn stream_cache_pin(key: String, pinned: Option<bool>, retained: Option<bool>) -> bool {
    services::stream_cache::pin(&key, pinned.unwrap_or(false), retained.unwrap_or(false))
}

/// 记住当前窗口尺寸：把主窗口的逻辑尺寸写入 state.window_size，
/// 下次启动由 setup 恢复。前端「记住当前窗口尺寸」按钮调用。
#[tauri::command]
pub fn window_save_size(window: tauri::Window, store: State<'_, StateStore>) -> Result<(), String> {
    let size = window
        .inner_size()
        .map_err(|e| format!("读取窗口尺寸失败: {}", e))?;
    // 转成逻辑尺寸（CSS 像素）保存，避免不同 DPI 显示器下恢复后被放大。
    let scale = window.scale_factor().unwrap_or(1.0);
    let logical: tauri::LogicalSize<u32> = size.to_logical(scale);
    store.patch(serde_json::json!({
        "windowSize": { "width": logical.width, "height": logical.height }
    }))?;
    log::info!("[Window] 记住尺寸 {}x{} (logical)", logical.width, logical.height);
    Ok(())
}

/// 读取已记住的窗口尺寸：设置页回显「窗口尺寸」小字用。
#[tauri::command]
pub fn window_get_size(store: State<'_, StateStore>) -> Option<crate::models::WindowSize> {
    store.snapshot().window_size
}

/// 恢复默认窗口尺寸（对齐上游 group_playback.dart「恢复默认窗口尺寸」）：
/// 清除记忆并把当前主窗口还原为 1280×800（逻辑像素）。
#[tauri::command]
pub fn window_reset_size(window: tauri::Window, store: State<'_, StateStore>) -> Result<(), String> {
    store.mutate(|s| s.window_size = None)?;
    let scale = window.scale_factor().unwrap_or(1.0);
    let _ = window.set_size(tauri::PhysicalSize::new(
        (1280.0 * scale).round() as u32,
        (800.0 * scale).round() as u32,
    ));
    log::info!("[Window] 已恢复默认窗口尺寸 1280x800 (logical)");
    Ok(())
}

/// 打开运行日志目录（对齐上游 `AppLog.openDirectory()`）。
#[tauri::command]
pub fn open_log_dir(app: tauri::AppHandle) -> Result<String, String> {
    services::app_log::open_directory(&app)
}

/// 打开受控下载目录（对齐上游 `download_folder_io.dart::openDownloadFolder`）。
#[tauri::command]
pub fn open_download_folder(app: tauri::AppHandle) -> Result<String, String> {
    let dir = services::download::downloads_dir(&app)?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer.exe")
            .arg(&dir)
            .spawn()
            .map_err(|e| format!("无法打开下载目录: {e}"))?;
    }
    #[cfg(not(target_os = "windows"))]
    let _ = dir;
    Ok(dir.to_string_lossy().into_owned())
}

/// 备份导入决策预览（对齐上游 `backup_import_policy.dart::decideBackupImport` +
/// `applyBackupImportDecision`：传入 localData 时返回应用决策后的本地分类预览）。
#[tauri::command]
pub fn backup_import_preview(
    json: String,
    confirm: Option<bool>,
    local_data: Option<String>,
) -> serde_json::Value {
    let decision = services::backup_import_policy::decide_backup_import(&json, confirm.unwrap_or(false));
    let applied_local = local_data.and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .map(|local| services::backup_import_policy::apply_backup_import_decision(&local, &decision));
    serde_json::json!({
        "format": decision.format.wire(),
        "hasCorrupted": decision.has_corrupted(),
        "needsConfirmation": decision.needs_confirmation(),
        "previewLines": decision.preview_lines(),
        "categories": decision.categories.iter().map(|c| serde_json::json!({
            "category": c.category,
            "presence": c.presence.wire(),
            "action": c.action.wire(),
            "count": c.imported_value.len(),
            "reason": c.reason,
        })).collect::<Vec<_>>(),
        "appliedLocal": applied_local,
    })
}

/// 观察本机 `/play` 请求的 HTTP 状态（对齐上游 `relay/play_response_watch.dart`）。
#[tauri::command]
pub fn play_response_watch_start(relay_url: String) -> Option<String> {
    services::play_response_watch::start(&relay_url)
}

#[tauri::command]
pub fn play_response_watch_status(query: String) -> Option<u16> {
    services::play_response_watch::status_of(&query)
}

#[tauri::command]
pub fn play_response_watch_close(query: String) {
    services::play_response_watch::close(&query);
}

/// 注册起播预热令牌（对齐上游 `relay/playback_start.dart`），返回 token 与带 warm 的入口地址。
/// 只传入本次剧集的首片 / 清单字节；客户端切集或退出时调用 playback_warm_detach。
#[tauri::command]
pub fn playback_warm_start(
    url: String,
    playlist: Option<String>,
    segment: Option<String>,
    bytes_base64: String,
    content_type: Option<String>,
    relay_url: String,
) -> Result<serde_json::Value, String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(bytes_base64.trim())
        .map_err(|e| format!("预热数据解码失败: {e}"))?;
    let (token, entry) = services::playback_start::start(
        url,
        playlist,
        segment,
        bytes,
        content_type.unwrap_or_default(),
        &relay_url,
    );
    Ok(serde_json::json!({ "token": token, "entry": entry }))
}

#[tauri::command]
pub fn playback_warm_detach(token: String) -> bool {
    services::playback_start::detach(&token)
}

// ---------- 应用内运行日志查看（对齐上游「发送最新日志」，不依赖外部文件管理器） ----------
#[tauri::command]
pub fn read_logs(app: tauri::AppHandle, max_lines: usize) -> Result<String, String> {
    use std::fs;

    let dir = services::app_log::log_dir(&app).ok_or_else(|| "无法定位日志目录".to_string())?;
    let mut files: Vec<std::path::PathBuf> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().and_then(|s| s.to_str()) == Some("log")
                && p.file_name()
                    .and_then(|s| s.to_str())
                    .map(|n| n.starts_with("misatv-"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    let latest = files
        .into_iter()
        .next()
        .ok_or_else(|| "暂无运行日志".to_string())?;
    let content = fs::read_to_string(&latest).map_err(|e| e.to_string())?;
    let lines: Vec<&str> = content.lines().collect();
    let take = max_lines.clamp(50, 3000);
    let start = lines.len().saturating_sub(take);
    Ok(lines[start..].join("\n"))
}

// ---------- 视频下载（对齐上游 video_download_manager：断点续传 + 进度事件） ----------
#[tauri::command]
pub async fn download_start(
    app: tauri::AppHandle,
    id: String,
    url: String,
    title: String,
    headers: Option<HashMap<String, String>>,
) -> Result<(), String> {
    services::download::start(app, id, url, title, headers.unwrap_or_default()).await
}

#[tauri::command]
pub fn download_pause(id: String) -> bool {
    services::download::control(&id, 1)
}

#[tauri::command]
pub async fn download_resume(
    app: tauri::AppHandle,
    id: String,
    url: String,
    title: String,
    headers: Option<HashMap<String, String>>,
) -> Result<(), String> {
    services::download::start(app, id, url, title, headers.unwrap_or_default()).await
}

#[tauri::command]
pub fn download_cancel(id: String) -> bool {
    services::download::control(&id, 2)
}

#[tauri::command]
pub fn download_remove(app: tauri::AppHandle, id: String) -> Result<(), String> {
    services::download::remove(&app, id)
}

#[tauri::command]
pub fn download_local_ip() -> String {
    services::download::local_ip()
}

#[tauri::command]
pub fn download_open_dir(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = services::download::downloads_dir(&app)?;
    app.opener()
        .open_path(dir.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|e| e.to_string())
}

// ---------- 连播预取（对齐上游 prefetch_controls）：预热下一集连接首字节 ----------
/// 当前默认路由的网络类型（wifi / ethernet / unknown）；只查路由表，不发请求。
#[tauri::command]
pub fn network_kind() -> &'static str {
    services::preload_network::prefetch_network_type()
}

#[tauri::command]
pub async fn prefetch_url(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    url: String,
    headers: Option<HashMap<String, String>>,
) -> Result<bool, String> {
    // 对齐上游 download_settings.dart：默认关闭高流量预取，先过预算门禁再连首片。
    let state = store.snapshot();
    let settings = &state.settings.download_settings.prefetch;
    let free = app.path().app_data_dir().ok()
        .and_then(|d| services::download_file_ops::free_disk_bytes(&d.to_string_lossy()));
    // 对齐上游 services/player/preload_network.dart：查 Windows 路由表得真实网络类型，
    // 绝不用硬编码 ethernet 绕过「仅 Wi-Fi / 有线」门禁。
    let network_kind = services::preload_network::prefetch_network_type();
    let budget = services::prefetch_settings::prefetch_budget(
        settings,
        network_kind,
        free.map(|v| v.min(i64::MAX as u64) as i64),
        Some(0),
    );
    if !budget.allowed {
        return Ok(false);
    }
    let client = crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
        .map_err(|e| e.to_string())?;
    let mut req = client
        .get(&url)
        .header("Range", "bytes=0-1023")
        .header("User-Agent", "Mozilla/5.0");
    if let Some(hs) = headers {
        for (k, v) in hs {
            req = req.header(k, v);
        }
    }
    match req.send().await {
        Ok(resp) => {
            // 只读极少字节即可建立连接与 TLS 会话；不缓存整段、不落盘。
            let _ = resp.bytes().await.ok();
            Ok(true)
        }
        Err(e) => Err(e.to_string()),
    }
}

// ---------- 手机协助（对齐上游 tv_assist_service_io）：局域网配对 + 会话 + 动作桥 ----------
#[tauri::command]
pub fn tv_assist_start(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
) -> Result<services::tv_assist::SessionState, String> {
    services::tv_assist::start(app, &store.snapshot())
}

#[tauri::command]
pub fn tv_assist_stop(store: State<'_, StateStore>) -> services::tv_assist::SessionState {
    services::tv_assist::stop(&store.snapshot())
}

#[tauri::command]
pub fn tv_assist_refresh(store: State<'_, StateStore>) -> services::tv_assist::SessionState {
    services::tv_assist::refresh(&store.snapshot())
}

#[tauri::command]
pub fn tv_assist_state(store: State<'_, StateStore>) -> services::tv_assist::SessionState {
    services::tv_assist::state(&store.snapshot())
}

#[tauri::command]
pub fn tv_assist_pending() -> Vec<services::tv_assist::PairRequest> {
    services::tv_assist::pending_requests()
}

#[tauri::command]
pub fn tv_assist_approve(
    request_id: String,
    store: State<'_, StateStore>,
) -> (services::tv_assist::SessionState, Option<String>) {
    services::tv_assist::approve(&request_id, &store.snapshot())
}

#[tauri::command]
pub fn tv_assist_reject(
    request_id: String,
    store: State<'_, StateStore>,
) -> services::tv_assist::SessionState {
    services::tv_assist::reject(&request_id, &store.snapshot())
}

#[tauri::command]
pub fn tv_assist_action_result(request_id: String, result: serde_json::Value) {
    services::tv_assist::action_result(request_id, result);
}

// ---------- 一起看 Syncplay（对齐上游 party/watch_party + syncplay_client）：真 TCP/STARTTLS 协议 ----------
#[tauri::command]
pub fn syncplay_connect(
    app: tauri::AppHandle,
    endpoint: String,
    room: String,
    username: String,
    use_tls: Option<bool>,
) -> Result<services::syncplay::SessionState, String> {
    services::syncplay::connect(app, endpoint, room, username, use_tls)
}

#[tauri::command]
pub fn syncplay_disconnect() -> services::syncplay::SessionState {
    services::syncplay::disconnect()
}

#[tauri::command]
pub fn syncplay_status() -> services::syncplay::SessionState {
    services::syncplay::status()
}

#[tauri::command]
pub fn syncplay_set_file(name: String, duration: f64) -> Result<(), String> {
    services::syncplay::set_file(name, duration)
}

#[tauri::command]
pub fn syncplay_publish(position: f64, paused: bool, do_seek: bool) -> Result<(), String> {
    services::syncplay::publish(position, paused, do_seek)
}

#[tauri::command]
pub fn syncplay_chat(message: String) -> Result<(), String> {
    services::syncplay::chat(message)
}

#[tauri::command]
pub fn syncplay_request_list() -> Result<(), String> {
    services::syncplay::request_list()
}

// ---------- 收藏更新检测 + 编辑（对齐上游 favorites_page.dart / app_state.checkFavoriteUpdates） ----------

/// 计算收藏更新指纹：备注 + 每条线路的「线路名:集数:末集名」（对齐上游 favoriteSignature）。
/// play_from 用 $$$ 分线路，play_url 每条线路用 # 分集、每集「名$地址」。
fn favorite_signature(remarks: &str, play_from: Option<&String>, play_url: Option<&String>) -> String {
    let mut parts: Vec<String> = vec![remarks.trim().to_string()];
    let lines: Vec<&str> = play_from
        .map(|s| s.split("$$$").collect())
        .unwrap_or_default();
    let url_lines: Vec<&str> = play_url
        .map(|s| s.split("$$$").collect())
        .unwrap_or_default();
    // 上游 flags 为空时退回 episodes.keys；这里线路名缺失则用序号兜底。
    let count = lines.len().max(url_lines.len());
    for i in 0..count {
        // 线路名缺失时用「线路N」兜底（对齐前端 parseLines），避免空 flag 让不同线路撞指纹。
        let flag = match lines.get(i).copied().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            Some(s) => s.to_string(),
            None if url_lines.len() > 1 => format!("线路{}", i + 1),
            None => String::new(),
        };
        let episodes: Vec<&str> = url_lines
            .get(i)
            .map(|s| s.split('#').filter(|e| !e.trim().is_empty()).collect())
            .unwrap_or_default();
        // 末集名：有「名$地址」取名；裸地址（无 $）用「第N集」，避免把易变的
        // 签名/时间戳 URL 写进指纹造成误报更新（对齐前端 parseLines 的兜底）。
        let last_name = episodes.last().map(|e| {
            match e.find('$') {
                Some(pos) => e[..pos].trim().to_string(),
                None => format!("第{}集", episodes.len()),
            }
        }).unwrap_or_default();
        parts.push(format!("{}:{}:{}", flag, episodes.len(), last_name));
    }
    parts.join("|")
}

/// 编辑收藏的显示标题与备注（对齐上游 updateFavorite）。
#[tauri::command]
pub fn update_favorite(
    store: State<'_, StateStore>,
    id: String,
    title: String,
    note: String,
) -> Result<AppState, String> {
    let mut next = store.snapshot();
    let member = active_member(&next);
    if let Some(f) = next.favorites.iter_mut().find(|f| {
        f.id == id && belongs_to_member(&f.member_id, &member)
    }) {
        f.display_title = title.trim().to_string();
        f.note = note.trim().to_string();
        f.updated_at = now_millis();
    }
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)
}

/// 标记收藏「已读」：清除 has_update 标记（对齐上游 markFavoriteSeen），不改 updatedAt。
#[tauri::command]
pub fn mark_favorite_seen(
    store: State<'_, StateStore>,
    id: String,
) -> Result<AppState, String> {
    let mut next = store.snapshot();
    let member = active_member(&next);
    if let Some(f) = next.favorites.iter_mut().find(|f| {
        f.id == id && belongs_to_member(&f.member_id, &member)
    }) {
        f.has_update = false;
        f.update_note = String::new();
    }
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)
}

/// 删除单条历史（对齐上游 history_page 的 onDelete → removeHistory）。
#[tauri::command]
pub fn remove_history(store: State<'_, StateStore>, id: String) -> Result<AppState, String> {
    let mut next = store.snapshot();
    let member = active_member(&next);
    next.history.retain(|h| !(h.id == id && belongs_to_member(&h.member_id, &member)));
    // 写墓碑：防止另一台设备的旧快照把已删历史复活（对齐上游 historyTombstones）。
    next.history_deleted_versions
        .insert(id.clone(), format!("{:016}|del:{}", now_millis(), member));
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)
}

/// 收藏更新检测：对每条可回源的收藏拉详情，比对指纹，首次记基线、之后变化标记 hasUpdate。
/// 返回本次发现更新的条数（对齐上游 checkFavoriteUpdates 返回 found）。
#[tauri::command]
pub async fn check_favorite_updates<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
    force: bool,
) -> Result<usize, String> {
    let state = store.snapshot();
    let member = active_member(&state);
    let sites: HashMap<String, SiteConfig> = state
        .site_configs
        .iter()
        .cloned()
        .map(|s| (s.key.clone(), s))
        .collect();
    // 收集待检查任务：仅 spider 站点 + 有 sourceKey/vodId 且当前成员可见的收藏。
    let mut tasks: Vec<(usize, String, String, String)> = Vec::new();
    for (i, f) in state.favorites.iter().enumerate() {
        if !belongs_to_member(&f.member_id, &member) || f.source_key.is_empty() {
            continue;
        }
        let vid = if f.vod_id.trim().is_empty() { &f.id } else { &f.vod_id };
        if vid.trim().is_empty() { continue; }
        let site = match sites.get(&f.source_key) { Some(s) => s, None => continue };
        if !is_spider(site) { continue; }
        // 后台自动检查只碰 CMS/JS 源；force（手动）才覆盖加固壳 JAR 源，避免静默触发大下载。
        if !force && site.api.trim_start().to_ascii_lowercase().starts_with("csp_") {
            continue;
        }
        tasks.push((i, f.source_key.clone(), vid.clone(), f.remarks.clone()));
    }
    if tasks.is_empty() { return Ok(0); }

    let spider_url = state.spider_url.clone();
    if spider_url.is_empty() { return Ok(0); }

    // 同步网盘凭据给壳（详情解析网盘分享链接需要），对齐 fetch_detail。
    if let Ok(dir) = app.path().app_data_dir() {
        let cache_dir = dir.join("spider_cache").to_string_lossy().into_owned();
        let _ = services::spider_runtime::sync_drive_accounts(
            &app, &state.netdisks, &HashMap::new(), &cache_dir,
        );
    }

    // 并发回源拉详情，最多 3 路（对齐上游 workers=3）。
    let results = stream::iter(tasks)
        .map(|(idx, site_key, vid, old_remarks)| {
            let app = app.clone();
            let sites = &sites;
            let spider_url = spider_url.clone();
            async move {
                let detail = match sites.get(&site_key) {
                    Some(site) => services::spider_runtime::detail(&app, site, &spider_url, &vid).await,
                    None => return None,
                };
                let vod = match detail {
                    Ok(list) => list.list.into_iter().next(),
                    Err(_) => return None,
                }?;
                let vod2 = vod.clone();
                let signature = favorite_signature(
                    &vod.remarks.clone().unwrap_or_default(),
                    vod.play_from.as_ref(),
                    vod.play_url.as_ref(),
                );
                let update_note = vod2.remarks.unwrap_or_default().trim().to_string();
                Some((idx, signature, update_note))
            }
        })
        .buffer_unordered(3)
        .collect::<Vec<_>>()
        .await;

    // 写回：只更新仍在收藏里的条目的更新字段，保留期间的改名/备注/删除。
    let mut next = store.snapshot();
    let mut found = 0usize;
    for (idx, signature, update_note) in results.into_iter().flatten() {
        if idx >= next.favorites.len() { continue; }
        let f = &mut next.favorites[idx];
        if !belongs_to_member(&f.member_id, &member) { continue; }
        let old_sig = f.update_signature.clone();
        let changed = !old_sig.is_empty() && signature != old_sig;
        if changed {
            found += 1;
            f.has_update = true;
            f.update_note = if update_note.is_empty() { "剧集有更新".to_string() } else { update_note };
        }
        f.update_signature = signature;
    }
    if found > 0 || !next.favorites.is_empty() {
        store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    }
    Ok(found)
}

// ---------- 直播频道收藏（对齐上游 app_state.toggleLiveFavorite / isLiveFavorite） ----------

/// 切换直播频道收藏（key = `源名|分组|频道名`，订阅地址变动后仍命中）。返回切换后是否收藏。
#[tauri::command]
pub fn toggle_live_favorite(store: State<'_, StateStore>, key: String) -> Result<bool, String> {
    let mut next = store.snapshot();
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err("直播收藏 key 不能为空".to_string());
    }
    let added = if let Some(pos) = next.live_favorites.iter().position(|k| k == &key) {
        next.live_favorites.remove(pos);
        false
    } else {
        next.live_favorites.push(key);
        true
    };
    next.live_favorites.sort();
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(added)
}

// ---------- 片头片尾批量导入/导出/清空（对齐上游 app_state.skipSegmentsJson 等） ----------

/// 导出全部片头片尾记录为 JSON（对齐上游 skipSegmentsJson）。
#[tauri::command]
pub fn export_skip_segments(store: State<'_, StateStore>) -> Result<String, String> {
    let state = store.snapshot();
    serde_json::to_string(&state.skip_segments).map_err(|e| e.to_string())
}

/// 解析单条片头片尾记录（对齐上游 normalizeSkipRecord）：intro/outro 必须是非负整数，
/// 其余字段可选；非法记录返回 None 被忽略。
fn parse_skip_record(v: &serde_json::Value) -> Option<SkipSegment> {
    let intro = v.get("intro").and_then(|x| x.as_i64())?;
    let outro = v.get("outro").and_then(|x| x.as_i64())?;
    if intro < 0 || outro < 0 {
        return None;
    }
    Some(SkipSegment {
        intro,
        outro,
        at: v.get("at").and_then(|x| x.as_i64()).unwrap_or(0),
        from: v.get("from").and_then(|x| x.as_str()).unwrap_or("").to_string(),
    })
}

/// 导入片头片尾记录：同键以导入为准，其余保留（对齐上游 importSkipSegmentsJson）。
/// 返回成功导入的条数。忽略格式非法的单条记录。
#[tauri::command]
pub fn import_skip_segments(store: State<'_, StateStore>, text: String) -> Result<usize, String> {
    let parsed: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| "片头片尾文件格式不正确".to_string())?;
    let obj = parsed.as_object().ok_or_else(|| "片头片尾文件格式不正确".to_string())?;
    let mut next = store.snapshot();
    let mut count = 0usize;
    for (k, v) in obj {
        if let Some(record) = parse_skip_record(v) {
            next.skip_segments.insert(k.clone(), record);
            count += 1;
        }
    }
    if count == 0 {
        return Ok(0);
    }
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(count)
}

/// 清空全部片头片尾记录（对齐上游 clearSkipSegments）。
#[tauri::command]
pub fn clear_skip_segments(store: State<'_, StateStore>) -> Result<(), String> {
    let mut next = store.snapshot();
    next.skip_segments.clear();
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?).map(|_| ())
}

// ---------- 单集历史进度精确回写（对齐上游 app_state.updateHistoryProgress） ----------

/// 精确更新当前成员某条历史的播放进度与集信息（按 key 定位，不存在则新建）。
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn update_history_progress(
    store: State<'_, StateStore>,
    key: String,
    title: String,
    progress: f64,
    source_key: String,
    source_name: String,
    vod_id: String,
    detail_request_id: String,
    flag: String,
    episode_name: String,
    episode_index: i64,
    url: String,
    raw_url: String,
    headers: String,
    duration_ms: i64,
    position_ms: i64,
    cover: Option<String>,
) -> Result<(), String> {
    let mut next = store.snapshot();
    let member = active_member(&next);
    let now = now_millis();
    if let Some(h) = next.history.iter_mut().find(|h| {
        h.id == key && belongs_to_member(&h.member_id, &member)
    }) {
        h.progress = progress;
        h.updated_at = now;
        h.source_key = source_key;
        h.source_name = source_name;
        h.vod_id = vod_id;
        h.detail_request_id = detail_request_id;
        h.flag = flag;
        h.episode_name = episode_name;
        h.episode_index = episode_index;
        h.url = url;
        h.raw_url = raw_url;
        h.headers = headers;
        h.duration_ms = duration_ms;
        h.position_ms = position_ms;
    } else {
        next.history.insert(0, HistoryItem {
            id: key,
            title,
            cover,
            progress,
            member_id: member,
            updated_at: now,
            source_key,
            source_name,
            vod_id,
            detail_request_id,
            detail_lookup_id: String::new(),
            flag,
            episode_name,
            episode_index,
            url,
            raw_url,
            headers,
            duration_ms,
            position_ms,
            remarks: String::new(),
        });
    }
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?).map(|_| ())
}


// ---------- 本地媒体库（对齐上游 LocalMediaService.scan） ----------

/// 带根状态与部分失败报告的扫描（对齐上游 LocalDirectoryScanSource）。
/// 部分失败时保留上一成功索引，不让半截结果覆盖用户媒体库。
#[tauri::command]
pub fn local_media_scan_report(
    store: State<'_, StateStore>,
    limit: Option<usize>,
) -> Result<services::local_media::LocalMediaScanReport, String> {
    let state = store.snapshot();
    let excluded: std::collections::HashSet<String> = state.local_media_excluded.iter().cloned().collect();
    let mut report = services::local_media::scan_report(
        state.local_media_dirs.clone(),
        limit.unwrap_or(800).clamp(1, 5000),
        &excluded,
    );
    if report.partial_failure && !state.local_media_snapshot.is_empty() {
        log::warn!("[LocalMedia] 扫描部分失败，保留上一索引（{} 条）", state.local_media_snapshot.len());
        report.files = state.local_media_snapshot;
    } else {
        let files = report.files.clone();
        store.mutate(|s| s.local_media_snapshot = files)?;
    }
    Ok(report)
}

#[tauri::command]
pub fn local_media_scan(
    store: State<'_, StateStore>,
    limit: Option<usize>,
) -> Result<Vec<services::local_media::LocalMediaFile>, String> {
    Ok(local_media_scan_report(store, limit)?.files)
}

/// 加入 / 移出同目录连播列表（对齐 upstream togglePlaylist）。
#[tauri::command]
pub fn local_media_toggle_playlist(
    store: State<'_, StateStore>,
    path: String,
    resource_id: Option<String>,
) -> Result<Vec<services::local_media::LocalMediaFile>, String> {
    let state = store.snapshot();
    // 对齐上游 media_library_index：按 rootKey|relativePath 精确作用，跨根同相对路径不串扰。
    let excluded = services::local_media::toggle_excluded_resource(
        &state.local_media_excluded,
        &path,
        resource_id.as_deref().unwrap_or(""),
    );
    store.mutate(|s| s.local_media_excluded = excluded.clone())?;
    let set: std::collections::HashSet<String> = excluded.into_iter().collect();
    let report = services::local_media::scan_report(state.local_media_dirs.clone(), 800, &set);
    let files = if report.partial_failure && !state.local_media_snapshot.is_empty() {
        state.local_media_snapshot
    } else {
        report.files
    };
    let result = files.clone();
    store.mutate(|s| s.local_media_snapshot = result.clone())?;
    Ok(result)
}

/// 清空本地媒体库索引与播放列表设置（保留授权目录与磁盘原片，对齐 upstream resetIndex）。
#[tauri::command]
pub fn local_media_reset_index(
    store: State<'_, StateStore>,
) -> Result<Vec<services::local_media::LocalMediaFile>, String> {
    store.mutate(|s| s.local_media_excluded.clear())?;
    let state = store.snapshot();
    let report = services::local_media::scan_report(
        state.local_media_dirs.clone(), 800, &std::collections::HashSet::new(),
    );
    let files = report.files.clone();
    store.mutate(|s| s.local_media_snapshot = files.clone())?;
    Ok(files)
}

// ---------- 局域网同步 / 设备流转（对齐上游 services/lan/*） ----------

#[tauri::command]
pub fn lan_start_server(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    lan: State<'_, services::lan_sync::LanState>,
) -> Result<u16, String> {
    services::lan_sync::start_server(app, (*store).clone(), &lan)
}

#[tauri::command]
pub fn lan_stop_server(lan: State<'_, services::lan_sync::LanState>) -> Result<(), String> {
    services::lan_sync::stop_server(&lan);
    Ok(())
}

#[tauri::command]
pub fn lan_status(
    lan: State<'_, services::lan_sync::LanState>,
) -> Result<serde_json::Value, String> {
    let (running, port) = match lan.inner.lock() {
        Ok(g) => g
            .as_ref()
            .map(|rt| (!rt.stop.load(std::sync::atomic::Ordering::Relaxed), rt.port))
            .unwrap_or((false, 0)),
        Err(_) => (false, 0),
    };
    let devices = services::lan_sync::discovery_devices(&lan, false);
    Ok(serde_json::json!({
        "running": running,
        "port": port,
        "devices": devices,
    }))
}

#[tauri::command]
pub fn lan_addresses() -> Result<Vec<String>, String> {
    Ok(services::lan_sync::lan_addresses())
}

#[tauri::command]
pub async fn lan_ping(base_url: String) -> Result<services::lan_sync::LanPing, String> {
    services::lan_sync::ping(base_url).await
}

#[tauri::command]
pub async fn lan_sync(
    store: State<'_, StateStore>,
    base_url: String,
    token: String,
) -> Result<services::sync_bundle::SyncMergeReport, String> {
    services::lan_sync::sync_via_lan((*store).clone(), base_url, token).await
}

#[tauri::command]
pub fn lan_set_receive_enabled(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    lan: State<'_, services::lan_sync::LanState>,
    enabled: bool,
) -> Result<(), String> {
    if enabled {
        services::lan_sync::start_server(app, (*store).clone(), &lan)?;
    } else {
        services::lan_sync::stop_server(&lan);
    }
    let mut next = store.snapshot();
    next.settings.flow_receive_enabled = enabled;
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(())
}

#[tauri::command]
pub fn lan_flow_start(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    lan: State<'_, services::lan_sync::LanState>,
) -> Result<Vec<services::lan_sync::LanDevice>, String> {
    services::lan_sync::start_server(app.clone(), (*store).clone(), &lan)?;
    services::lan_sync::start_discovery(app, (*store).clone(), &lan, true)?;
    Ok(services::lan_sync::discovery_devices(&lan, true))
}

#[tauri::command]
pub fn lan_flow_stop(
    lan: State<'_, services::lan_sync::LanState>,
) -> Result<Vec<services::lan_sync::LanDevice>, String> {
    Ok(services::lan_sync::stop_discovery(&lan))
}

#[tauri::command]
pub fn lan_flow_devices(
    lan: State<'_, services::lan_sync::LanState>,
) -> Result<Vec<services::lan_sync::LanDevice>, String> {
    Ok(services::lan_sync::discovery_devices(&lan, false))
}

#[tauri::command]
pub async fn lan_flow_push(
    base_url: String,
    payload: services::lan_sync::FlowPayload,
) -> Result<services::lan_sync::FlowAck, String> {
    services::lan_sync::flow_push(base_url, payload).await
}

#[tauri::command]
pub async fn lan_flow_progress(
    base_url: String,
    progress: services::lan_sync::FlowProgress,
) -> Result<(), String> {
    services::lan_sync::flow_progress_push(base_url, progress).await
}

#[tauri::command]
pub fn lan_flow_decision(id: String, accepted: bool) -> Result<bool, String> {
    Ok(services::lan_sync::flow_decision(id, accepted))
}

// ---------- 迅雷云盘登录（对齐上游 XunleiCloudService） ----------

#[tauri::command]
pub async fn xunlei_login(
    store: State<'_, StateStore>,
    username: String,
    password: String,
) -> Result<services::xunlei::LoginStep, String> {
    services::xunlei::login_password((*store).clone(), username, password).await
}

#[tauri::command]
pub async fn xunlei_send_sms(
    store: State<'_, StateStore>,
    mobile: String,
) -> Result<services::xunlei::LoginStep, String> {
    services::xunlei::send_sms((*store).clone(), mobile).await
}

#[tauri::command]
pub async fn xunlei_login_sms(
    store: State<'_, StateStore>,
    mobile: String,
    code: String,
    credit_key: String,
    sms_token: String,
) -> Result<crate::models::XunleiAccount, String> {
    services::xunlei::login_sms((*store).clone(), mobile, code, credit_key, sms_token).await
}

#[tauri::command]
pub async fn xunlei_login_refresh(
    store: State<'_, StateStore>,
    refresh_token: String,
) -> Result<crate::models::XunleiAccount, String> {
    services::xunlei::login_refresh((*store).clone(), refresh_token).await
}

#[tauri::command]
pub fn xunlei_logout(store: State<'_, StateStore>) -> Result<crate::models::XunleiAccount, String> {
    Ok(services::xunlei::logout(&store))
}

#[tauri::command]
pub fn xunlei_set_enabled(
    store: State<'_, StateStore>,
    enabled: bool,
) -> Result<crate::models::XunleiAccount, String> {
    Ok(services::xunlei::set_enabled(&store, enabled))
}

/// 磁力提交迅雷云盘离线下载，完成后返回可直接播放的地址与请求头（对齐上游 openMagnet）。
#[tauri::command]
pub async fn xunlei_open_magnet(
    store: State<'_, StateStore>,
    magnet: String,
    title: String,
) -> Result<services::xunlei::CloudPlay, String> {
    services::xunlei::open_magnet(&store, &magnet, &title).await
}

/// Yaozhi MPV 扩展安装状态（对齐上游 MpvExtension.isInstalled / meta）。
#[tauri::command]
pub async fn mpv_extension_status(app: tauri::AppHandle) -> services::mpv_extension::MpvExtStatus {
    services::mpv_extension::status(&app)
}

/// 下载并安装 Yaozhi MPV 整合包，进度通过 `mpv-ext-progress` 事件推送。
#[tauri::command]
pub async fn mpv_extension_install(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
) -> Result<services::mpv_extension::MpvExtStatus, String> {
    let st = services::mpv_extension::install(&app).await?;
    store.patch(serde_json::json!({ "settings": { "mpvExtInstalled": true } }))?;
    Ok(st)
}

/// 读盘行为观测快照（对齐上游 PlaySeekProbe）：供诊断报告识别纯顺序读。
#[tauri::command]
pub fn seek_probe_status() -> services::seek_probe::SeekProbeSnapshot {
    services::seek_probe::SeekProbe::global().snapshot()
}

#[tauri::command]
pub fn seek_probe_reset() {
    services::seek_probe::SeekProbe::global().reset();
}

/// 本机中继浏览器访问令牌（对齐 relay_access.dart，切集/直播中继 URL 自动附带）。
#[tauri::command]
pub fn relay_access_token() -> String {
    services::relay_access::access_token().to_string()
}

/// 中继实际下行速率（对齐上游 play_speed_meter.dart）。
#[tauri::command]
pub fn relay_speed_status() -> services::play_speed_meter::RelaySpeedStatus {
    services::play_speed_meter::global_status()
}

#[tauri::command]
pub fn relay_speed_reset() {
    services::play_speed_meter::global_reset();
}

/// 把直链包装成本机流净化代理地址（对齐上游 drive_slow_switch 的换路动作）。
#[tauri::command]
pub fn chunk_proxy_url(url: String) -> String {
    services::chunk_proxy::proxy_url(&url)
}

/// 播放期间阻止系统休眠 / 关屏（对齐上游 SleepInhibitor.acquire/release）。
#[tauri::command]
pub fn sleep_inhibitor_acquire() -> bool {
    services::sleep_inhibitor::acquire();
    services::sleep_inhibitor::is_active()
}

#[tauri::command]
pub fn sleep_inhibitor_release() -> bool {
    services::sleep_inhibitor::release();
    services::sleep_inhibitor::is_active()
}

#[tauri::command]
pub fn sleep_inhibitor_release_all() -> bool {
    services::sleep_inhibitor::release_all();
    services::sleep_inhibitor::is_active()
}

/// 本地凭据保险箱状态（对齐上游 CredentialVault：Windows DPAPI 优先）。
#[tauri::command]
pub fn credential_vault_status() -> serde_json::Value {
    let probe = services::credential_vault::protect("misatv-vault-probe");
    let dpapi = probe.starts_with("dpapi1:");
    let usable = services::credential_vault::unprotect(&probe).as_deref() == Some("misatv-vault-probe");
    serde_json::json!({
        "dpapi": dpapi,
        "usable": usable,
        "scheme": if dpapi { "dpapi1" } else { "plain1" }
    })
}

#[tauri::command]
pub fn sleep_inhibitor_status() -> serde_json::Value {
    serde_json::json!({
        "active": services::sleep_inhibitor::is_active(),
        "depth": services::sleep_inhibitor::depth(),
    })
}

/// 导入本地 TXT / M3U 直播源文本（对齐上游 local_live_service.dart）。
/// `append=true` 时并入现有频道并按 name+url 去重；否则替换。
#[tauri::command]
pub fn import_live_text(
    store: State<'_, StateStore>,
    text: String,
    append: bool,
) -> Result<usize, String> {
    let channels = services::live::parse_subscription(&text.trim_start_matches('\u{feff}'));
    let mut next = store.snapshot();
    if append {
        let mut merged = next.live_channels.clone();
        let mut seen: std::collections::HashSet<String> = merged
            .iter()
            .map(|c| format!("{}|{}", c.name, c.url))
            .collect();
        for c in channels {
            if seen.insert(format!("{}|{}", c.name, c.url)) {
                merged.push(c);
            }
        }
        next.live_channels = merged;
    } else {
        next.live_channels = channels;
    }
    let count = next.live_channels.len();
    store.patch(serde_json::to_value(next).map_err(|e| e.to_string())?)?;
    Ok(count)
}

/// 导出应用内更新包到下载目录（对齐上游 update_download.dart）。
#[tauri::command]
pub async fn download_update(
    app: tauri::AppHandle,
    url: String,
    file_name: String,
    expected_size: Option<u64>,
    sha256: Option<String>,
) -> Result<String, String> {
    let dir = services::download::downloads_dir(&app)?;
    let outcome = services::update_download::download(
        &services::update_download::UpdateDownloadRequest {
            url,
            file_name,
            expected_size,
            sha256,
        },
        &dir,
    )
    .await?;
    log::info!(
        "更新包下载完成: {} bytes={} resumed={} sha256={}",
        outcome.path.display(),
        outcome.total_size,
        outcome.resumed,
        outcome.sha256
    );
    Ok(outcome.path.to_string_lossy().into_owned())
}

/// 启动 MSI 安装流程（对齐上游 update_download.dart 的 install）。
#[tauri::command]
pub fn install_update(path: String) -> Result<(), String> {
    let p = std::path::Path::new(&path);
    if !p.is_file() || !p.to_string_lossy().to_ascii_lowercase().ends_with(".msi") {
        return Err("安装包不存在或不是 .msi 文件".to_string());
    }
    if cfg!(target_os = "windows") {
        std::process::Command::new("msiexec")
            .arg("/i")
            .arg(&path)
            .arg("/passive")
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    } else {
        Err("仅 Windows 支持 MSI 安装".to_string())
    }
}

/// 按时间偏移重写本地 SRT / VTT / ASS 字幕并导出到下载目录。
#[tauri::command]
pub fn subtitle_export_shifted(
    app: tauri::AppHandle,
    content: String,
    file_name: String,
    shift_seconds: f64,
) -> Result<String, String> {
    services::subtitle_offset::export_shifted_content(&app, &file_name, &content, shift_seconds)
}

/// 生成「一起看」加密邀请码（对齐上游 MISAPARTY1，可与上游互通）。
#[tauri::command]
pub fn create_party_invite(end_point: String, room: String) -> String {
    services::party_invite::create_party_invite(&end_point, &room)
}

/// 解析「一起看」加密邀请码，返回服务器与房间名。
#[tauri::command]
pub fn parse_party_invite(code: String) -> Option<services::party_invite::PartyInvite> {
    services::party_invite::parse_party_invite(&code)
}

#[tauri::command]
pub fn playback_in_use_add(path: String) {
    services::playback_in_use::add(&path);
}

#[tauri::command]
pub fn playback_in_use_remove(path: String) {
    services::playback_in_use::remove(&path);
}

#[tauri::command]
pub fn playback_in_use_paths() -> Vec<String> {
    services::playback_in_use::paths()
}

#[tauri::command]
pub fn playback_in_use_is_locked(path: String) -> bool {
    services::playback_in_use::is_in_use(&path)
}

/// 手动触发旧版数据目录迁移（启动时也会自动执行一次）。
#[tauri::command]
pub fn migrate_legacy_support_dir(
    app: tauri::AppHandle,
) -> Result<services::support_dir_migration::MigrationReport, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("无法取得应用数据目录: {}", e))?;
    Ok(services::support_dir_migration::migrate_legacy(
        &dir,
        std::env::current_exe().ok().as_deref(),
    ))
}

/// 开启一次蜘蛛调试会话（对齐上游 SpiderDebugService：异步、generation 防旧回调、busy 保护）。
#[tauri::command]
pub fn spider_debug_start(
    app: tauri::AppHandle,
    method: String,
    url: String,
    timeout_ms: Option<u64>,
) -> Result<services::spider_debug::SpiderDebugSnapshot, String> {
    use services::spider_debug::{now_ms, SpiderDebugState, SpiderDebugStateKind};
    let timeout = timeout_ms.unwrap_or(15_000).clamp(1_000, 60_000);
    let state = app.state::<SpiderDebugState>();
    let (id, gen) = state
        .lock()
        .start(&method, timeout.saturating_add(2_000), now_ms())
        .ok_or_else(|| "已有调试会话正在运行".to_string())?;
    let snap = state
        .lock()
        .snapshot(&id, now_ms())
        .ok_or_else(|| "会话创建失败".to_string())?;
    let bg_app = app.clone();
    let bg_id = id.clone();
    std::thread::spawn(move || {
        let bg = bg_app.state::<SpiderDebugState>();
        let started = now_ms();
        bg.lock().record_request(&bg_id, gen, url.clone(), started);
        let result = run_spider_debug_request(&url, Duration::from_millis(timeout));
        let elapsed = now_ms().saturating_sub(started);
        let kind = if result.starts_with("ERR ") {
            SpiderDebugStateKind::Error
        } else {
            SpiderDebugStateKind::Done
        };
        bg.lock().set_state(&bg_id, gen, kind, result, elapsed, now_ms());
    });
    Ok(snap)
}

fn run_spider_debug_request(url: &str, timeout: Duration) -> String {
    use std::io::Read;
    let parsed = match reqwest::Url::parse(url.trim()) {
        Ok(u) => u,
        Err(e) => return format!("ERR 地址无效: {}", e),
    };
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return "ERR 仅支持 http/https".to_string();
    }
    let client = match reqwest::blocking::Client::builder()
        .timeout(timeout)
        .user_agent("MisaTV-Debug/2.96")
        .build()
    {
        Ok(c) => c,
        Err(e) => return format!("ERR 客户端初始化失败: {}", e),
    };
    let resp = match client.get(parsed).send() {
        Ok(r) => r,
        Err(e) => return format!("ERR 请求失败: {}", e),
    };
    let status = resp.status().as_u16();
    let mut buf = Vec::new();
    if let Err(e) = resp.take(65_536).read_to_end(&mut buf) {
        if buf.is_empty() {
            return format!("ERR 读取失败: {}", e);
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let body: String = text.chars().take(16_384).collect();
    format!("HTTP {}\n{}", status, body)
}

#[tauri::command]
pub fn spider_debug_cancel(
    app: tauri::AppHandle,
    session_id: String,
) -> bool {
    app.state::<services::spider_debug::SpiderDebugState>()
        .lock()
        .cancel(&session_id, services::spider_debug::now_ms())
}

#[tauri::command]
pub fn spider_debug_snapshot(
    app: tauri::AppHandle,
    session_id: String,
) -> Option<services::spider_debug::SpiderDebugSnapshot> {
    app.state::<services::spider_debug::SpiderDebugState>()
        .lock()
        .snapshot(&session_id, services::spider_debug::now_ms())
}

/// 读取本地视频同目录 WebVTT 缩略图索引与图像（对齐 local_vtt_io.dart）。
#[tauri::command]
pub fn timeline_preview_data(video_path: String) -> Option<services::timeline_preview::TimelinePreviewData> {
    services::timeline_preview::load(&video_path)
}

// ---- v2.97：播放助手 / 下一集首片预热 / 离线播放守卫 / 成员进度合并 ----

#[tauri::command]
pub fn assistant_episode_state_key(
    subscription_key: String,
    source_key: String,
    vod_id: String,
    episode_name: String,
    episode_index: i32,
    version_id: Option<String>,
) -> String {
    let work = services::player_assistant::playback_work_key(&subscription_key, &source_key, &vod_id);
    services::player_assistant::episode_state_key_for(
        &work,
        &episode_name,
        episode_index,
        version_id.as_deref(),
    )
}

#[tauri::command]
pub fn assistant_watch_apply(
    state_json: String,
    key: String,
    position_ms: i64,
    duration_ms: i64,
    evidence: String,
    now_ms: i64,
    trusted_identity: bool,
    session_generation: u64,
    replayed_watched: bool,
) -> Result<String, String> {
    let mut store: services::player_assistant::EpisodeWatchStateStore =
        serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    store.apply_position(
        &key,
        position_ms,
        duration_ms,
        &evidence,
        now_ms,
        trusted_identity,
        session_generation,
        replayed_watched,
    );
    serde_json::to_string(&store).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn assistant_watch_mark(
    state_json: String,
    key: String,
    action: String,
    now_ms: i64,
) -> Result<String, String> {
    let mut store: services::player_assistant::EpisodeWatchStateStore =
        serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    match action.as_str() {
        "unwatched" => store.mark_unwatched(&key, now_ms),
        "delete" => store.delete(&key, now_ms),
        "clear" => store.clear_all(),
        _ => return Err(format!("未知操作: {}", action)),
    }
    serde_json::to_string(&store).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn assistant_watch_status(
    state_json: String,
    key: String,
    trusted_identity: bool,
    session_generation: u64,
) -> Result<String, String> {
    let store: services::player_assistant::EpisodeWatchStateStore =
        serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    Ok(store.status_for(&key, trusted_identity, session_generation).as_str().to_string())
}

#[tauri::command]
pub fn assistant_bookmarks_dedupe(items_json: String, limit: usize) -> Result<String, String> {
    let items: Vec<services::player_assistant::VideoBookmark> =
        serde_json::from_str(&items_json).map_err(|e| e.to_string())?;
    let out = services::player_assistant::dedupe_bookmarks(items, limit);
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn assistant_series_speed(speed: f64) -> f64 {
    services::player_assistant::clamp_series_speed(speed)
}

/// 只预热下一集 /chunk 首片 1024B，不跟随重定向，2 秒超时，失败静默返回统计。
#[tauri::command]
pub async fn preload_next_episode(
    current: Option<String>,
    next: String,
) -> services::next_episode_preload::WarmupSnapshot {
    use services::next_episode_preload as p;
    let mut warm = p::NextEpisodeWarmup::new();
    let Some((gen, query)) = warm.begin(current.as_deref(), &next) else {
        return warm.snapshot();
    };
    let Some(parts) = p::parse_chunk_url(&next) else {
        warm.finish(gen, "invalidUrl");
        return warm.snapshot();
    };
    let url = format!("http://{}:{}/chunk?{}", parts.host, parts.port, query);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(2_000))
        .redirect(reqwest::redirect::Policy::none())
        .build();
    let Ok(client) = client else {
        warm.finish(gen, "clientFailed");
        return warm.snapshot();
    };
    if !warm.record_request(gen) {
        return warm.snapshot();
    }
    match client
        .get(&url)
        .header("Range", "bytes=0-1023")
        .header("Accept-Encoding", "identity")
        .send()
        .await
    {
        Ok(resp) => {
            if resp.status() != reqwest::StatusCode::PARTIAL_CONTENT {
                warm.finish(gen, "badStatus");
                return warm.snapshot();
            }
            match resp.bytes().await {
                Ok(bytes) => {
                    let n = p::parse_chunk_probe_response(&bytes).unwrap_or(0);
                    warm.record_bytes(gen, n);
                    warm.finish(gen, if n == 0 { "emptyBody" } else { "" });
                }
                Err(_) => warm.finish(gen, "readFailed"),
            }
        }
        Err(_) => warm.finish(gen, "networkFailed"),
    }
    warm.snapshot()
}

#[tauri::command]
pub fn offline_playback_check(
    record: Option<services::offline_playback::OfflineRecordView>,
    request: services::offline_playback::OfflineOpenRequest,
) -> services::offline_playback::OfflineOpenResult {
    services::offline_playback::evaluate_offline_open(record.as_ref(), &request)
}

#[tauri::command]
pub fn offline_source_refresh(
    request_member_id: String,
    active_member_id: String,
    request_subscription_id: String,
    active_subscription_id: String,
    work_id: String,
) -> Result<(String, String), String> {
    services::offline_playback::evaluate_source_refresh(
        &request_member_id,
        &active_member_id,
        &request_subscription_id,
        &active_subscription_id,
        &work_id,
    )
    .map_err(|(code, msg)| format!("{}: {}", code, msg))
}

#[tauri::command]
pub fn cache_download_identity(
    member_id: String,
    subscription_id: String,
    cache_key: String,
) -> services::offline_playback::CacheDownloadIdentity {
    services::offline_playback::cache_entry_download_identity(&member_id, &subscription_id, &cache_key)
}

#[tauri::command]
pub fn progress_merge_authorize(
    state_json: String,
    viewer_id: String,
    credential_ref: String,
) -> Result<serde_json::Value, String> {
    use services::progress_merge::ProgressMergeEngine;
    let mut engine: ProgressMergeEngine = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    let epoch = engine.auth.authorize(&viewer_id, &credential_ref)?;
    let state = serde_json::to_value(&engine).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "state": state, "epoch": epoch }))
}

#[tauri::command]
pub fn progress_merge_revoke(
    state_json: String,
    viewer_id: String,
) -> Result<serde_json::Value, String> {
    use services::progress_merge::ProgressMergeEngine;
    let mut engine: ProgressMergeEngine = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    let epoch = engine.auth.revoke(&viewer_id);
    let state = serde_json::to_value(&engine).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "state": state, "epoch": epoch }))
}

#[tauri::command]
pub fn progress_merge_open_session(
    state_json: String,
    viewer_id: String,
    mode: String,
    sequence: u64,
    replay: bool,
) -> Result<services::progress_merge::PlaybackSession, String> {
    use services::progress_merge::{ProgressMergeEngine, SessionMode};
    let engine: ProgressMergeEngine = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    Ok(engine.open_session(&viewer_id, SessionMode::parse(&mode), sequence, replay))
}

#[tauri::command]
pub fn progress_merge_apply(
    state_json: String,
    session: services::progress_merge::PlaybackSession,
    key: String,
    position_ms: i64,
    duration_ms: i64,
    now_ms: i64,
) -> Result<serde_json::Value, String> {
    use services::progress_merge::ProgressMergeEngine;
    let mut engine: ProgressMergeEngine = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    let accepted = engine.apply(&session, &key, position_ms, duration_ms, now_ms);
    let state = serde_json::to_value(&engine).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "state": state, "accepted": accepted }))
}

#[tauri::command]
pub fn progress_merge_maintenance(
    state_json: String,
    op: String,
    key: String,
    limit: usize,
) -> Result<serde_json::Value, String> {
    use services::progress_merge::ProgressMergeEngine;
    let mut engine: ProgressMergeEngine = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    let mut events = Vec::new();
    match op.as_str() {
        "delete" => engine.delete(&key),
        "clear" => engine.clear(),
        "takePending" => events = engine.take_pending(limit),
        _ => return Err(format!("未知操作: {}", op)),
    }
    let state = serde_json::to_value(&engine).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "state": state, "events": events }))
}

// ==== v2.98：一次补齐上游 11 项真缺口（后端命令）====

#[tauri::command]
pub fn persistent_playback_check(
    request_json: String,
    active_member_id: String,
    active_profile_id: String,
    work_title: Option<String>,
    allows_vod: bool,
    allows_scope: Option<bool>,
    saved_position_ms: i64,
) -> Result<serde_json::Value, String> {
    use services::persistent_playback::{allows_persistent_playback, resolve_start_position, PersistentPlaybackRequest};
    let request: PersistentPlaybackRequest =
        serde_json::from_str(&request_json).map_err(|e| e.to_string())?;
    let (allowed, status) = allows_persistent_playback(
        &request,
        &active_member_id,
        &active_profile_id,
        work_title.as_deref(),
        allows_vod,
        allows_scope,
    );
    let resolved = if allowed {
        resolve_start_position(&request, saved_position_ms)
    } else {
        0
    };
    Ok(serde_json::json!({
        "allowed": allowed,
        "status": status.as_str(),
        "resolvedStartPositionMs": resolved,
        "requestId": request.request_id,
    }))
}

#[tauri::command]
pub fn viewing_events_append(
    state_json: String,
    events_json: String,
    viewer_id: Option<String>,
) -> Result<serde_json::Value, String> {
    use services::viewing_event_store::{append_events, load_events, to_store_json};
    let current: serde_json::Value =
        serde_json::from_str(&state_json).unwrap_or(serde_json::json!({"version": 1, "events": []}));
    let incoming: Vec<serde_json::Value> =
        serde_json::from_str(&events_json).map_err(|e| e.to_string())?;
    let existing = load_events(&current);
    let (events, changed) = append_events(&existing, &incoming, viewer_id.as_deref());
    let state = to_store_json(&events);
    Ok(serde_json::json!({ "state": state, "changed": changed, "count": events.len() }))
}

#[tauri::command]
pub fn association_decide(
    state_json: String,
    decision_json: String,
    incognito: bool,
) -> Result<serde_json::Value, String> {
    use services::association_store::{human_decision, AssociationDecision, AssociationStoreData};
    let data: AssociationStoreData = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    let decision: AssociationDecision =
        serde_json::from_str(&decision_json).map_err(|e| e.to_string())?;
    let next = human_decision(&data, decision, incognito, now_millis());
    Ok(serde_json::to_value(next).map_err(|e| e.to_string())?)
}

#[tauri::command]
pub fn association_suggest(
    state_json: String,
    suggestion_json: String,
    incognito: bool,
) -> Result<serde_json::Value, String> {
    use services::association_store::{
        apply_automatic_suggestion, AssociationDecision, AssociationStoreData,
    };
    let data: AssociationStoreData = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    let suggestion: AssociationDecision =
        serde_json::from_str(&suggestion_json).map_err(|e| e.to_string())?;
    let next = apply_automatic_suggestion(&data, suggestion, incognito, now_millis());
    Ok(serde_json::to_value(next).map_err(|e| e.to_string())?)
}

#[tauri::command]
pub fn association_undo(state_json: String) -> Result<serde_json::Value, String> {
    use services::association_store::{undo, AssociationStoreData};
    let data: AssociationStoreData = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(undo(&data)).map_err(|e| e.to_string())?)
}

#[tauri::command]
pub fn association_list(
    state_json: String,
    member_key: String,
    subscription_key: String,
) -> Result<serde_json::Value, String> {
    use services::association_store::{book_for, AssociationStoreData};
    let data: AssociationStoreData = serde_json::from_str(&state_json).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({
        "book": book_for(&data, &member_key, &subscription_key),
        "undoDepth": data.undo_stack.len(),
    }))
}

#[tauri::command]
pub fn drive_guest_plan(
    provider: String,
    response_status: u16,
    response_text: String,
    response_content_type: String,
) -> Result<serde_json::Value, String> {
    use services::drive_guest::{guest_headers, GuestProvider, GuestResponse, GUEST_WARM_TAG};
    let p = GuestProvider::parse(&provider)
        .ok_or_else(|| format!("unknown guest provider: {provider}"))?;
    let response = GuestResponse {
        status: response_status,
        text: response_text,
        content_type: response_content_type,
    };
    let (api_host, ua) = p.api_host_and_ua();
    Ok(serde_json::json!({
        "provider": p.as_str(),
        "apiHost": api_host,
        "directHost": p.direct_host(),
        "userAgent": ua,
        "noCookie": true,
        "warmTag": GUEST_WARM_TAG,
        "headers": guest_headers(p, &std::collections::BTreeMap::new()),
        "ok": response.ok(),
        "code": response.code(),
        "errorText": response.error_text(),
        "looksLikeHtml": response.looks_like_html(),
    }))
}

#[tauri::command]
pub fn external_playlist_create(
    app: tauri::AppHandle,
    episodes_json: String,
    current_index: usize,
    current_url: Option<String>,
    relay_base: String,
) -> Result<serde_json::Value, String> {
    use services::external_playlist::{write_playlist, ExternalPlaylistEpisode};
    let episodes: Vec<ExternalPlaylistEpisode> =
        serde_json::from_str(&episodes_json).map_err(|e| e.to_string())?;
    let support_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let result = write_playlist(
        &support_dir,
        &episodes,
        current_index,
        current_url.as_deref(),
        &relay_base,
        services::external_playlist::DEFAULT_MAX_SESSIONS,
    )?;
    match result {
        Some((token, path, content)) => Ok(serde_json::json!({
            "token": token, "path": path, "content": content, "count": episodes.len(),
        })),
        None => Ok(serde_json::json!({ "token": "", "path": "", "content": "", "count": 0 })),
    }
}

fn tv_assist_guard() -> &'static services::tv_assist_guard::TvAssistGuard {
    static GUARD: std::sync::OnceLock<services::tv_assist_guard::TvAssistGuard> =
        std::sync::OnceLock::new();
    GUARD.get_or_init(services::tv_assist_guard::TvAssistGuard::new)
}

#[tauri::command]
pub fn tv_assist_guard_set(blocked: bool) -> Result<serde_json::Value, String> {
    tv_assist_guard().set_blocked(blocked);
    Ok(serde_json::json!({ "blocked": tv_assist_guard().blocked() }))
}

#[tauri::command]
pub fn tv_assist_intent_dispatch(intent: String) -> Result<serde_json::Value, String> {
    use services::tv_assist_guard::TvAssistIntent;
    let parsed = TvAssistIntent::parse(&intent)
        .ok_or_else(|| format!("unknown tv assist intent: {intent}"))?;
    let (dispatched, reason) = tv_assist_guard().dispatch(parsed, now_millis() as u64);
    Ok(serde_json::json!({
        "dispatched": dispatched,
        "reason": reason,
        "intent": parsed.as_str(),
        "pageKeyHint": parsed.key_hint(),
    }))
}

// === v2.99：对齐上游 services/matching/episode_matcher.dart ===
#[tauri::command]
pub fn episode_match_evaluate(query_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&query_json)
        .map_err(|e| format!("invalid episode match query: {e}"))?;
    Ok(services::episode_matcher::match_episode(&q))
}

// === v2.99：对齐上游 services/viewer/history_progress_applier.dart ===
#[tauri::command]
pub fn history_progress_apply(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid history progress input: {e}"))?;
    Ok(services::history_progress_applier::apply_progress(&q))
}

#[tauri::command]
pub fn history_progress_update_in_store(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid history progress update: {e}"))?;
    Ok(services::history_progress_applier::update_progress_in_store(&q))
}

#[tauri::command]
pub fn history_snapshot_merge(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid history snapshot: {e}"))?;
    Ok(services::history_progress_applier::merge_history_snapshot(&q))
}

#[tauri::command]
pub fn history_personal_snapshot_merge(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid personal snapshot: {e}"))?;
    Ok(services::history_progress_applier::merge_personal_snapshot(&q))
}

// === v2.99：对齐上游 services/follow_center/follow_catalog.dart ===
#[tauri::command]
pub fn follow_catalog_parse_token(token: String) -> serde_json::Value {
    services::follow_catalog::parse_follow_episode_token(&token)
}

#[tauri::command]
pub fn follow_catalog_build(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow catalog input: {e}"))?;
    Ok(services::follow_catalog::build_follow_catalog(&q))
}

#[tauri::command]
pub fn follow_catalog_plan_launch(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow launch input: {e}"))?;
    Ok(services::follow_catalog::plan_follow_launch(&q))
}

#[tauri::command]
pub fn follow_catalog_auto_mark(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow auto mark input: {e}"))?;
    Ok(services::follow_catalog::auto_mark_decision(&q))
}

// === v2.99：对齐上游 services/jar_spider/payload_selection.dart 等 ===
#[tauri::command]
pub fn jar_payload_select(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid jar payload input: {e}"))?;
    Ok(services::jar_payload::select_payload_candidates(&q))
}

#[tauri::command]
pub fn jar_payload_first_category(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid category fallback input: {e}"))?;
    Ok(services::jar_payload::first_available_category(&q))
}

#[tauri::command]
pub fn jar_payload_class_count(bytes: Vec<u8>) -> i64 {
    services::jar_payload::class_count_of_jar(&bytes)
}

// === v2.99：对齐上游 services/source/source_adapter.dart 等 ===
#[tauri::command]
pub fn source_adapter_resolve(site: serde_json::Value) -> serde_json::Value {
    services::source_adapter::source_adapter_resolve(&site)
}

#[tauri::command]
pub fn source_adapter_matrix(sites: serde_json::Value) -> serde_json::Value {
    services::source_adapter::source_adapter_matrix(&sites)
}

#[tauri::command]
pub fn source_adapter_supports_method(
    site: serde_json::Value,
    method: String,
) -> serde_json::Value {
    let (ok, reason) = services::source_adapter::supports_method(&site, &method);
    serde_json::json!({ "ok": ok, "reason": reason, "method": method })
}

// === v2.99：对齐上游 ui/widgets/web_sniffer_scripts.dart ===
#[tauri::command]
pub fn web_sniffer_scripts() -> serde_json::Value {
    serde_json::json!({
        "hook": services::web_sniffer::WEB_SNIFF_HOOK_SCRIPT,
        "scan": services::web_sniffer::WEB_SNIFF_SCAN_SCRIPT,
    })
}

#[tauri::command]
pub fn web_sniffer_parse_result(raw: String) -> serde_json::Value {
    services::web_sniffer::parse_sniff_result(&raw)
}

// ---------- v3.00：Vod 契约与 TVBox action 链路 ----------

/// TVBox 原生配置中心：调用 `spider.action(action)`，解析 web / url 返回。
#[tauri::command]
pub async fn spider_action_invoke<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    store: State<'_, StateStore>,
    site_key: String,
    action: String,
) -> Result<serde_json::Value, String> {
    let state = store.snapshot();
    let site = find_site(&state, &site_key)?;
    if !is_spider(&site) {
        return Err("该站点不是蜘蛛源，不支持 action 操作".to_string());
    }
    let spider_url = state.spider_url.clone();
    if spider_url.is_empty() {
        return Err("尚未导入蜘蛛加固壳，无法执行 action".to_string());
    }
    let raw = services::spider_runtime::action(&app, &site, &spider_url, &action).await?;
    Ok(services::vod_contract::parse_spider_action_result(&raw))
}

/// 校验播放地址是否可直接交给播放器，以及是否像视频网站网页播放页。
#[tauri::command]
pub fn vod_playable_check(url: String) -> serde_json::Value {
    serde_json::json!({
        "playable": services::vod_contract::is_playable_media_url(&url),
        "likelyVideoPage": services::vod_contract::is_likely_video_page(&url),
    })
}

/// 搜索聚合：生成 `aggregatedItems` 与 `autoExclusions`。
#[tauri::command]
pub fn vod_contract_aggregate(input: serde_json::Value) -> serde_json::Value {
    let items = input
        .get("items")
        .and_then(serde_json::Value::as_array)
        .map(|v| v.as_slice())
        .unwrap_or(&[]);
    let all = input
        .get("allItems")
        .and_then(serde_json::Value::as_array)
        .map(|v| v.as_slice());
    let aggregated = services::vod_contract::aggregate_search_items(items, all);
    let mut reasons = std::collections::BTreeMap::new();
    if let Some(map) = input.get("autoExclusions").and_then(serde_json::Value::as_object) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                reasons.insert(k.clone(), s.to_string());
            }
        }
    }
    serde_json::json!({
        "aggregatedItems": aggregated,
        "autoExclusions": services::vod_contract::auto_exclusions(&reasons),
    })
}

/// 拉取 Kazumi 官方规则仓库索引（按名称排序，带版本号）。
#[tauri::command]
pub async fn kazumi_fetch_index() -> Result<Vec<serde_json::Value>, String> {
    services::kazumi_repo::fetch_index().await
}

/// 拉取单条 Kazumi 规则 JSON。
#[tauri::command]
pub async fn kazumi_fetch_rule(name: String) -> Result<serde_json::Value, String> {
    services::kazumi_repo::fetch_rule(&name).await
}

/// 合并勾选下载的规则（覆盖更新，未勾选保留）。
#[tauri::command]
pub fn kazumi_merge_rules(
    installed: Vec<serde_json::Value>,
    fetched: Vec<serde_json::Value>,
) -> Vec<serde_json::Value> {
    services::kazumi_repo::merge_kazumi_rules(&installed, &fetched)
}

/// 列出订阅档案（对齐上游 `app.vodProfiles`）。
/// 旧版本升级上来没有档案时，从当前已导入配置补一份可导出的快照。
#[tauri::command]
pub fn config_profiles_list(
    store: State<'_, StateStore>,
) -> Result<Vec<services::config_profile::ConfigProfile>, String> {
    let mut next = store.snapshot();
    if next.config_profiles.is_empty()
        && (!next.site_configs.is_empty()
            || !next.spider_url.is_empty()
            || !next.live_channels.is_empty())
    {
        let mut root = serde_json::Map::new();
        root.insert("sites".into(), serde_json::to_value(&next.site_configs).unwrap_or_default());
        root.insert("parses".into(), serde_json::to_value(&next.parses).unwrap_or_default());
        root.insert("flags".into(), serde_json::to_value(&next.flags).unwrap_or_default());
        root.insert("lives".into(), serde_json::to_value(&next.live_channels).unwrap_or_default());
        root.insert("spider".into(), serde_json::Value::String(next.spider_url.clone()));
        root.insert("jarCache".into(), serde_json::Value::String("true".into()));
        let raw = serde_json::to_string(&serde_json::Value::Object(root))
            .map_err(|e| e.to_string())?;
        let profile = services::config_profile::profile_of_import(
            next.spider_url.as_str(),
            &raw,
            next.site_configs.len() as i64,
            next.live_channels.len() as i64,
            None,
            1,
        );
        next.config_profiles.push(profile);
        store.patch(serde_json::to_value(&next).map_err(|e| e.to_string())?)?;
    }
    Ok(next.config_profiles)
}

/// 删除一份订阅档案（不影响已导入的站点与播放）。
#[tauri::command]
pub fn config_profile_delete(store: State<'_, StateStore>, id: String) -> Result<(), String> {
    store.mutate(|next| {
        next.config_profiles.retain(|p| p.id != id);
    })?;
    Ok(())
}

/// 对齐 `AppState.exportMergedConfig`：把勾选档案合并去重成一份 TVBox 订阅 JSON 文本。
#[tauri::command]
pub fn config_profile_merge_export(
    store: State<'_, StateStore>,
    selected_ids: Vec<String>,
) -> Result<String, String> {
    let next = store.snapshot();
    services::config_profile::export_merged_config(&next.config_profiles, &selected_ids)
}

/// 合并导出并落盘为 `misatv-merged-<timestamp>.json`，返回完整路径。
#[tauri::command]
pub fn config_profile_export_to_file(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    selected_ids: Vec<String>,
) -> Result<String, String> {
    let text = config_profile_merge_export(store, selected_ids)?;
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("exports");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let path = dir.join(format!("misatv-merged-{stamp}.json"));
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

// ---------- v3.02：海绵原生两段取链 + 滑块验证 + B 站 DASH 回退 ----------

/// 海绵（csp_HmysGuard）原生两段取链；需要滑块时返回 kind=captcha 与 checkUrl。
#[tauri::command]
pub async fn hyms_resolve(id: String) -> serde_json::Value {
    match services::hyms_native::resolve(&id).await {
        services::hyms_native::ResolveOutcome::Url(url) => {
            serde_json::json!({ "kind": "url", "url": url })
        }
        services::hyms_native::ResolveOutcome::NeedCaptcha { check_url } => {
            serde_json::json!({ "kind": "captcha", "checkUrl": check_url })
        }
        services::hyms_native::ResolveOutcome::None => serde_json::json!({ "kind": "none" }),
    }
}

/// 打开海绵阿里云滑块验证子 WebView（占位矩形为相对主窗口内容区的逻辑像素）。
#[tauri::command]
pub fn hyms_captcha_open(
    app: tauri::AppHandle,
    check_url: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<(), String> {
    services::hyms_captcha::open(&app, &check_url, x, y, width, height)
}

#[tauri::command]
pub fn hyms_captcha_bounds(
    app: tauri::AppHandle,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<(), String> {
    services::hyms_captcha::sync_bounds(&app, x, y, width, height)
}

#[tauri::command]
pub fn hyms_captcha_status() -> serde_json::Value {
    services::hyms_captcha::status()
}

#[tauri::command]
pub fn hyms_captcha_close(app: tauri::AppHandle) {
    services::hyms_captcha::close(&app);
}

/// 供验证页桥接失败时手动重试 do_v2 原生验证。
#[tauri::command]
pub fn hyms_verify(params_json: String, page_url: String, ua: String) -> Result<bool, String> {
    let (ok, _cookie) = services::hyms_native::verify_do_v2_sync(&params_json, &page_url, &ua);
    Ok(ok)
}

/// B 站 DASH 壳代理回退到官方 durl 单文件 mp4。
#[tauri::command]
pub async fn bili_dash_resolve(shell_url: String, cookie: String) -> Result<Option<String>, String> {
    Ok(services::bili_dash_fallback::resolve(&shell_url, &cookie).await)
}

/// 智能选源：按线路质量评分、屏蔽与画质偏好确定性排序线路。
#[tauri::command]
pub fn source_ranking_flags(args_json: String) -> Result<serde_json::Value, String> {
    let args: serde_json::Value =
        serde_json::from_str(&args_json).map_err(|e| format!("source_ranking_flags: {}", e))?;
    Ok(services::source_ranking::ranked_flags_from_json(&args))
}

/// 搜索中途自动换源硬冲突早校验（标题 / 年份 / 类型 / 外部作品 ID）。
#[tauri::command]
pub fn source_auto_switch_verdict(args_json: String) -> Result<serde_json::Value, String> {
    let args: serde_json::Value =
        serde_json::from_str(&args_json).map_err(|e| format!("source_auto_switch_verdict: {}", e))?;
    Ok(services::source_ranking::auto_switch_verdict_from_json(&args))
}

/// 清晰度筛选：实际分辨率优先于预测与声明文本。
#[tauri::command]
pub fn source_clarity_resolution_filter(args_json: String) -> Result<serde_json::Value, String> {
    let args: serde_json::Value = serde_json::from_str(&args_json)
        .map_err(|e| format!("source_clarity_resolution_filter: {}", e))?;
    Ok(services::source_ranking::clarity_filter_from_json(&args))
}

/// 媒体服务器时间轴：章节 / Trickplay 拼图 / 片头片尾可靠区间解析。
#[tauri::command]
pub fn media_server_timeline_parse(args_json: String) -> Result<serde_json::Value, String> {
    let args: serde_json::Value =
        serde_json::from_str(&args_json).map_err(|e| format!("media_server_timeline_parse: {}", e))?;
    Ok(services::media_server_timeline::parse_from_json(&args))
}

/// 同片同集续播与跨源关联决策（对齐上游 episode_continuation.dart）。
#[tauri::command]
pub fn episode_continuation_resolve(args_json: String) -> Result<serde_json::Value, String> {
    let args: serde_json::Value =
        serde_json::from_str(&args_json).map_err(|e| format!("episode_continuation_resolve: {}", e))?;
    Ok(services::episode_continuation::resolve_continuation(
        &services::episode_continuation::args_from_json(&args),
    ))
}

/// 同站唯一可信定位：仅自动续播命中时返回目标下标，否则 null。
#[tauri::command]
pub fn episode_continuation_locate(args_json: String) -> Result<serde_json::Value, String> {
    let args: serde_json::Value =
        serde_json::from_str(&args_json).map_err(|e| format!("episode_continuation_locate: {}", e))?;
    Ok(services::episode_continuation::locate_same_site_episode_index(
        &services::episode_continuation::args_from_json(&args),
    )
    .map(serde_json::Value::from)
    .unwrap_or(serde_json::Value::Null))
}

/// 跨源作品对键（与 matcher 同口径，供人工关联决策持久化）。
#[tauri::command]
pub fn episode_continuation_pair_key(
    source_json: String,
    candidate_json: String,
) -> Result<String, String> {
    let source: serde_json::Value =
        serde_json::from_str(&source_json).map_err(|e| format!("source_json: {}", e))?;
    let candidate: serde_json::Value =
        serde_json::from_str(&candidate_json).map_err(|e| format!("candidate_json: {}", e))?;
    Ok(services::episode_continuation::cross_source_association_pair_key(
        &source, &candidate,
    ))
}

/// 媒体服务器续播计划：冲突/远端已看/未知要求用户选择。
/// 未显式传 local 时自动从本机历史读取 `media:<serverId>|<itemId>` 进度。
#[tauri::command]
pub fn media_server_resume_plan(
    store: State<'_, StateStore>,
    args_json: String,
) -> Result<serde_json::Value, String> {
    let mut args: serde_json::Value =
        serde_json::from_str(&args_json).map_err(|e| format!("media_server_resume_plan: {}", e))?;
    if args.get("local").is_none() || args["local"].is_null() {
        if let (Some(server_id), Some(item_id)) = (
            args.get("serverId").and_then(serde_json::Value::as_str),
            args.get("itemId").and_then(serde_json::Value::as_str),
        ) {
            if let Ok(snap) = serde_json::to_value(store.snapshot()) {
                let hist = snap.get("history").and_then(serde_json::Value::as_array)
                    .cloned().unwrap_or_default();
                if let Some(local) = services::media_server_playback::local_progress_of(
                    &hist, server_id, item_id,
                ) {
                    args["local"] = local;
                }
            }
        }
    }
    Ok(services::media_server_playback::plan_from_json(&args))
}

/// 媒体服务器本次播放结束归属：只认本次开始之后写入且条目名一致的历史。
/// history 缺省时自动读取本机历史。
#[tauri::command]
pub fn media_server_playback_outcome(
    store: State<'_, StateStore>,
    args_json: String,
) -> Result<serde_json::Value, String> {
    let mut args: serde_json::Value = serde_json::from_str(&args_json)
        .map_err(|e| format!("media_server_playback_outcome: {}", e))?;
    if args.get("history").is_none() {
        if let Ok(snap) = serde_json::to_value(store.snapshot()) {
            if let Some(h) = snap.get("history").cloned() {
                args["history"] = h;
            }
        }
    }
    Ok(services::media_server_playback::outcome_from_json(&args)
        .unwrap_or(serde_json::Value::Null))
}

/// 运行时下载镜像并发测速择优（256KB / 5s 窗口，全不可达回退原顺序）。
#[tauri::command]
pub fn mirror_rank(urls_json: String) -> Result<Vec<String>, String> {
    let urls: Vec<String> =
        serde_json::from_str(&urls_json).map_err(|e| format!("mirror_rank: {}", e))?;
    Ok(services::download_mirrors::rank_with_fallback(urls))
}

// ---------- v3.06：蜘蛛失败归因 / 字幕包条目打分 / 下载作用域守卫 / 媒体服务器受控进度同步 ----------

/// 蜘蛛调用失败归因（对齐上游 `classifySpiderFailure`）。
#[tauri::command]
pub fn spider_failure_classify(
    error: String,
    runtime_installed: Option<bool>,
) -> services::spider_failure::SpiderFailure {
    services::spider_failure::classify_spider_failure(&error, runtime_installed)
}

/// 字幕压缩包内条目打分排序（对齐上游 `subtitle/pick_entry.dart`）。
#[tauri::command]
pub fn subtitle_pick_entries(
    entries_json: String,
    opts_json: String,
    limit: Option<usize>,
) -> Result<Vec<services::subtitle_pick_entry::ScoredEntry>, String> {
    let entries: Vec<services::subtitle_pick_entry::PickableEntry> =
        serde_json::from_str(&entries_json).map_err(|e| format!("subtitle_pick_entries: {e}"))?;
    let opts: services::subtitle_pick_entry::PickOptions = serde_json::from_str(&opts_json)
        .unwrap_or_default();
    Ok(services::subtitle_pick_entry::pick_entries(
        &entries,
        &opts,
        limit.unwrap_or(3),
    ))
}

/// 单个托管下载文件的删除守卫判定（对齐上游 `evaluateDeleteDecision`）。
#[tauri::command]
pub fn download_delete_decision(
    app: tauri::AppHandle,
    record_json: String,
    all_json: String,
    roots_json: String,
    in_use_json: String,
    shared_json: String,
    allow_unowned: bool,
    allow_retained: bool,
    snapshot_json: Option<String>,
) -> Result<services::download_scope::DeleteDecision, String> {
    let record: services::download_scope::DownloadRecordView =
        serde_json::from_str(&record_json).map_err(|e| format!("download_delete_decision: {e}"))?;
    let all: Vec<services::download_scope::DownloadRecordView> =
        serde_json::from_str(&all_json).unwrap_or_default();
    let mut roots: Vec<String> = serde_json::from_str(&roots_json).unwrap_or_default();
    if roots.is_empty() {
        roots.push(services::download::downloads_dir(&app)?.to_string_lossy().into_owned());
    }
    let in_use: std::collections::HashSet<String> =
        serde_json::from_str(&in_use_json).unwrap_or_default();
    let shared: std::collections::HashSet<String> =
        serde_json::from_str(&shared_json).unwrap_or_default();
    let snapshot: Option<services::download_scope::DownloadPathSnapshot> =
        snapshot_json.and_then(|s| serde_json::from_str(&s).ok());
    Ok(services::download_scope::evaluate_delete_decision(
        &record,
        &all,
        &roots,
        &in_use,
        &shared,
        allow_unowned,
        allow_retained,
        snapshot.as_ref(),
    ))
}

/// 下载作用域清理预览（对齐上游 `DownloadScopePlan`）。
#[tauri::command]
pub fn download_scope_preview(
    app: tauri::AppHandle,
    scope_json: String,
    records_json: String,
    roots_json: String,
    in_use_json: String,
    shared_json: String,
    snapshots_json: String,
    delete_files: bool,
) -> Result<services::download_scope::ScopePlan, String> {
    let scope: services::download_scope::DownloadScope =
        serde_json::from_str(&scope_json).map_err(|e| format!("download_scope_preview: {e}"))?;
    let records: Vec<services::download_scope::DownloadRecordView> =
        serde_json::from_str(&records_json).unwrap_or_default();
    let mut roots: Vec<String> = serde_json::from_str(&roots_json).unwrap_or_default();
    if delete_files && roots.is_empty() {
        roots.push(services::download::downloads_dir(&app)?.to_string_lossy().into_owned());
    }
    let in_use: std::collections::HashSet<String> =
        serde_json::from_str(&in_use_json).unwrap_or_default();
    let shared: std::collections::HashSet<String> =
        serde_json::from_str(&shared_json).unwrap_or_default();
    let snapshots: std::collections::HashMap<String, services::download_scope::DownloadPathSnapshot> =
        serde_json::from_str(&snapshots_json).unwrap_or_default();
    Ok(services::download_scope::build_scope_plan(
        &scope,
        &records,
        &roots,
        &in_use,
        &shared,
        &snapshots,
        delete_files,
    ))
}

fn sync_queue() -> &'static std::sync::Mutex<services::media_server_sync::SyncQueue> {
    static QUEUE: std::sync::OnceLock<std::sync::Mutex<services::media_server_sync::SyncQueue>> =
        std::sync::OnceLock::new();
    QUEUE.get_or_init(|| std::sync::Mutex::new(services::media_server_sync::SyncQueue::new()))
}

/// 媒体服务器能力门控计划（对齐上游 `MediaServerCapabilities.plan`）。
#[tauri::command]
pub fn media_server_sync_plan(
    capabilities_json: String,
    enabled: bool,
) -> Result<services::media_server_sync::FeaturePlan, String> {
    let caps: std::collections::HashSet<services::media_server_sync::Capability> =
        serde_json::from_str(&capabilities_json)
            .map_err(|e| format!("media_server_sync_plan: {e}"))?;
    Ok(services::media_server_sync::feature_plan(&caps, enabled))
}

/// 入队一条本地观看进度报告（显式开关 + 四元组绑定 + 能力允许，pull 来源绝不入队）。
#[tauri::command]
pub fn media_server_sync_enqueue(
    report_json: String,
    binding_json: String,
    enabled: bool,
    capabilities_json: String,
) -> Result<bool, String> {
    let mut report: services::media_server_sync::PlaybackReport =
        serde_json::from_str(&report_json).map_err(|e| format!("media_server_sync_enqueue: {e}"))?;
    // 对齐上游 media_server_item_identity.dart：带真实播放地址时，
    // 只允许 push 与地址解析出的 itemId 完全一致的报告；身份不明直接拒绝。
    if !report.media_url.trim().is_empty() {
        let parsed = services::media_server_item_identity::media_server_item_id_from_url(&report.media_url);
        if parsed.is_empty() || parsed != report.item_id {
            return Ok(false);
        }
    }
    let binding: services::media_server_sync::MediaServerBinding =
        serde_json::from_str(&binding_json)
            .map_err(|e| format!("media_server_sync_enqueue: {e}"))?;
    let caps: std::collections::HashSet<services::media_server_sync::Capability> =
        serde_json::from_str(&capabilities_json).unwrap_or_default();
    Ok(sync_queue()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .enqueue(report, Some(&binding), enabled, &caps))
}

/// 读取待同步进度数（绑定切换后旧队列保留但不发送）。
#[tauri::command]
pub fn media_server_sync_status() -> services::media_server_sync::SyncOutcome {
    let remaining = sync_queue()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remaining();
    services::media_server_sync::SyncOutcome {
        remaining,
        ..Default::default()
    }
}

/// 按当前绑定把待同步进度写回 Emby/Jellyfin；失败保留待重试。
#[tauri::command]
pub async fn media_server_sync_flush(
    server: MediaServer,
    server_user_id: String,
    binding_json: String,
    limit: Option<usize>,
) -> Result<services::media_server_sync::SyncOutcome, String> {
    let binding: services::media_server_sync::MediaServerBinding =
        serde_json::from_str(&binding_json)
            .map_err(|e| format!("media_server_sync_flush: {e}"))?;
    if !binding.valid() {
        return Err("媒体服务器绑定不完整".into());
    }
    let batch = sync_queue()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take_for_binding(&binding, limit.unwrap_or(20).max(1));
    let mut sent = Vec::new();
    let mut failed = Vec::new();
    for item in &batch {
        match services::media_server::push_progress(
            &server,
            if server_user_id.trim().is_empty() {
                &binding.server_user_id
            } else {
                &server_user_id
            },
            &item.item_id,
            item.position_ms,
            item.played,
        )
        .await
        {
            Ok(true) => sent.push(item.clone()),
            Ok(false) => failed.push(item.clone()),
            Err(_) => failed.push(item.clone()),
        }
    }
    Ok(sync_queue()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .acknowledge(&sent, &failed))
}

// ==== v3.10：上游 Windows 桌面缺口补齐（Job Object / 原生通知 / 宽容 JSON / 分片缓存） ====

/// 对齐上游 `ProcessJob.adopt`：把内部长驻子进程交给 Windows Job Object 收养。
#[tauri::command]
pub fn process_job_adopt(pid: u32) -> bool {
    services::process_job::adopt(pid)
}

/// 对齐上游 `parseJsonLenient`：宽容解析订阅/壳站点返回的非标 JSON。
#[tauri::command]
pub fn parse_json_lenient(text: String) -> Result<serde_json::Value, String> {
    services::json_utils::parse_json_lenient(&text)
}

/// 对齐上游 `SystemNotificationBridge`：Windows 托盘气泡真实投递与点击回传。
#[tauri::command]
pub fn system_notification_supported() -> bool {
    services::system_notification::supported()
}

#[tauri::command]
pub fn system_notification_permission() -> bool {
    services::system_notification::request_permission()
}

#[tauri::command]
pub fn system_notification_show(id: String, title: String, body: String) -> bool {
    services::system_notification::show(&id, &title, &body)
}

#[tauri::command]
pub fn system_notification_cancel(ids: Vec<String>) {
    services::system_notification::cancel(&ids);
}

#[tauri::command]
pub fn system_notification_cancel_all() {
    services::system_notification::cancel_all();
}

/// 对齐上游 `FollowNotificationClickRouter.handle`：通知点击前复核作用域/权限/订阅/剧集身份。
#[tauri::command]
pub fn follow_notification_click_handle(
    store: State<'_, StateStore>,
    raw: String,
    active_scope: String,
) -> services::follow_notification_click::FollowClickCheck {
    let state = store.snapshot();
    services::follow_notification_click::handle_notification_click(
        &raw,
        &active_scope,
        services::system_notification::request_permission(),
        state.settings.follow_reminder_enabled,
        &|work_id| state.follow_reminders.get(work_id).copied().unwrap_or(false),
        &|_, _| true,
    )
}

/// 对齐上游 `parseTrustedFollowEnded`：按明确标记判断作品是否完结。
#[tauri::command]
pub fn follow_work_ended_from_remarks(remarks: String) -> Option<bool> {
    services::follow_catalog::parse_trusted_follow_ended(&remarks)
}

/// 对齐上游 `homeCachePrune`：清理超龄/超额按源首页缓存。
#[tauri::command]
pub fn home_cache_store_prune(app: tauri::AppHandle) -> usize {
    let Ok(dir) = app.path().app_data_dir() else {
        return 0;
    };
    services::home_cache_store::prune(&dir, services::home_cache_store::now_ms())
}

#[tauri::command]
pub fn home_cache_store_status(app: tauri::AppHandle) -> serde_json::Value {
    let Ok(dir) = app.path().app_data_dir() else {
        return serde_json::json!({ "entries": 0, "bytes": 0, "maxEntries": 24 });
    };
    let store_dir = dir.join("home_cache");
    let mut entries = 0usize;
    let mut bytes = 0u64;
    if let Ok(list) = std::fs::read_dir(&store_dir) {
        for item in list.flatten() {
            if !item.path().to_string_lossy().to_ascii_lowercase().ends_with(".json") {
                continue;
            }
            entries += 1;
            bytes = bytes.saturating_add(item.metadata().map(|m| m.len()).unwrap_or(0));
        }
    }
    serde_json::json!({
        "entries": entries,
        "bytes": bytes,
        "maxEntries": services::home_cache_store::HOME_CACHE_MAX_ENTRIES,
        "ttlDays": 14,
    })
}

// ---------- v3.11：夸克/UC 游客态免登录取链、ext 加固与猫源配置桥 ----------

/// 夸克/UC 网盘游客态免登录直链解析（对齐上游 quark_guest.dart / uc_guest.dart）。
#[tauri::command]
pub async fn drive_guest_resolve(
    provider: String,
    text: String,
    selected_file_json: Option<String>,
    episode_name: Option<String>,
    validate: Option<bool>,
) -> serde_json::Value {
    let selected = selected_file_json
        .as_deref()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok());
    let ep = episode_name.unwrap_or_default();
    let do_validate = validate.unwrap_or(true);
    if provider.eq_ignore_ascii_case("uc") {
        services::drive_guest_resolve::resolve_uc_guest(&text, selected.as_ref(), &ep, do_validate).await
    } else {
        services::drive_guest_resolve::resolve_quark_guest(&text, selected.as_ref(), &ep, do_validate).await
    }
}

#[tauri::command]
pub fn drive_ext_inspect(ext: String) -> serde_json::Value {
    services::drive_ext::inspect(&ext)
}

#[tauri::command]
pub fn drive_ext_enrich(ext: String, tokens_json: String, relay_base: String) -> String {
    let tokens: std::collections::BTreeMap<String, String> =
        serde_json::from_str(&tokens_json).unwrap_or_default();
    services::drive_ext::enrich_spider_ext(&ext, &tokens, &relay_base)
}

#[tauri::command]
pub fn serve_pool_key(
    jar_key: String,
    alist_login_profile: bool,
    suffix: Option<String>,
) -> serde_json::Value {
    services::serve_pool_key::inspect(&jar_key, alist_login_profile, suffix.as_deref())
}

#[tauri::command]
pub fn history_playlist_locate(args_json: String) -> serde_json::Value {
    match serde_json::from_str::<serde_json::Value>(&args_json) {
        Ok(v) => services::history_playlist::locate_from_json(&v),
        Err(e) => serde_json::json!({ "found": false, "flag": "", "index": -1, "error": e.to_string() }),
    }
}

#[tauri::command]
pub fn file_url_convert(raw: String) -> serde_json::Value {
    services::file_url::inspect(&raw)
}

#[tauri::command]
pub fn bt_stream_decide(args_json: String) -> serde_json::Value {
    match serde_json::from_str::<serde_json::Value>(&args_json) {
        Ok(v) => services::bt_stream::decide_from_json(&v),
        Err(e) => serde_json::json!({ "status": "canceled", "found": false, "error": e.to_string() }),
    }
}

#[tauri::command]
pub fn cat_config_read_cookies(app: tauri::AppHandle, cat_id: String) -> serde_json::Value {
    let Ok(dir) = app.path().app_data_dir() else {
        return serde_json::json!({ "providers": [], "imported": {} });
    };
    let cookies = services::cat_config_bridge::read_cookies(&dir, &cat_id);
    services::cat_config_bridge::inspect(&cookies)
}

/// 把猫源 `default.db.json` 的纯 cookie 型网盘凭据导回 App，并立刻同步给蜘蛛壳。
#[tauri::command]
pub fn cat_config_import_cookies(
    app: tauri::AppHandle,
    store: State<'_, StateStore>,
    cat_id: String,
) -> Result<serde_json::Value, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let cookies = services::cat_config_bridge::read_cookies(&dir, &cat_id);
    let mut next = store.snapshot();
    let changed = services::cat_config_bridge::merge_into_netdisks(&mut next.netdisks, &cookies);
    if changed {
        store.patch(serde_json::to_value(next.clone()).map_err(|e| e.to_string())?)?;
        let cache_dir = dir.join("spider_cache").to_string_lossy().to_string();
        let seed: HashMap<String, String> = HashMap::new();
        let _ = services::spider_runtime::sync_drive_accounts(&app, &next.netdisks, &seed, &cache_dir);
    }
    Ok(services::cat_config_bridge::inspect(&cookies))
}

// === v3.12：对齐上游字幕/渲染/离线刷新/画面比例全套决策 ===
#[tauri::command]
pub fn assrt_search_parse(body: String, status_code: u16) -> Result<serde_json::Value, String> {
    let hits = services::assrt_provider::parse_assrt_search(&body, status_code)?;
    let target = serde_json::json!(hits.iter().map(|h| serde_json::json!({
        "id": h.id, "title": h.title, "language": h.language, "format": h.format,
        "subname": h.subname, "detail": h.detail, "episodeHint": h.episode_hint,
    })).collect::<Vec<_>>());
    Ok(target)
}

#[tauri::command]
pub fn assrt_detail_parse(body: String, status_code: u16) -> Result<serde_json::Value, String> {
    let d = services::assrt_provider::parse_assrt_detail(&body, status_code)?;
    Ok(serde_json::json!({
        "url": d.url, "filename": d.filename,
        "direct": d.direct, "directName": d.direct_name,
    }))
}

#[tauri::command]
pub fn subtitle_archive_detect(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid archive detect input: {e}"))?;
    let bytes = q.get("bytes").and_then(serde_json::Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_u64().map(|n| n as u8)).collect::<Vec<u8>>())
        .unwrap_or_default();
    let kind = services::subtitle_archive::detect_archive_kind(&bytes);
    Ok(serde_json::json!({
        "kind": kind.map(|k| k.label()),
        "needsExternal": kind.map(|k| k.needs_external()).unwrap_or(false),
        "gzName": services::subtitle_archive::gz_name(&bytes),
    }))
}

#[tauri::command]
pub fn subtitle_query_normalize(name: String) -> serde_json::Value {
    let q = services::subtitle_query::normalize_subtitle_query(&name);
    serde_json::json!({
        "title": q.title,
        "ep": q.ep,
        "variants": services::subtitle_query::title_variants(&q.title),
        "junk": services::subtitle_query::is_junk_keyword(&name),
        "keywords": services::subtitle_query::candidate_keywords(&q, &[]),
        "buildQuery": services::subtitle_query::build_search_query(&name),
    })
}

#[tauri::command]
pub fn subtitle_offset_ephemeral(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid ephemeral subtitle input: {e}"))?;
    Ok(services::subtitle_offset_ephemeral::handle(&q))
}

#[tauri::command]
pub fn windows_render_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid windows render input: {e}"))?;
    Ok(services::windows_render::decide(&q))
}

#[tauri::command]
pub fn offline_source_refresh_plan(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid offline source refresh input: {e}"))?;
    Ok(services::offline_source_refresh::plan_refresh(&q))
}

#[tauri::command]
pub fn player_fit_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player fit input: {e}"))?;
    Ok(services::player_fit::decide(&q))
}


// ---- v3.13：对齐上游 0b0938e921aa 的 12 项纯决策模块 ----

#[tauri::command]
pub fn magnet_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid magnet rules input: {e}"))?;
    Ok(services::magnet_rules::handle(&q))
}

#[tauri::command]
pub fn baidu_share_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid baidu share rules input: {e}"))?;
    Ok(services::baidu_share_rules::handle(&q))
}

#[tauri::command]
pub fn proxy_host_policy_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid proxy host policy input: {e}"))?;
    Ok(services::proxy_host_policy::handle(&q))
}

#[tauri::command]
pub fn js_asset_key_resolve(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid js asset key input: {e}"))?;
    Ok(services::js_asset_key::handle(&q))
}

#[tauri::command]
pub fn syncplay_endpoint_parse(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid syncplay endpoint input: {e}"))?;
    Ok(services::syncplay_endpoint::handle(&q))
}

#[tauri::command]
pub fn node_cat_vod_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid node cat vod rules input: {e}"))?;
    Ok(services::node_cat_vod_rules::handle(&q))
}

#[tauri::command]
pub fn artwork_metadata_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid artwork metadata input: {e}"))?;
    Ok(services::artwork_metadata::handle(&q))
}

#[tauri::command]
pub fn player_defaults_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player defaults input: {e}"))?;
    Ok(services::player_defaults::handle(&q))
}

#[tauri::command]
pub fn follow_group_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow group rules input: {e}"))?;
    Ok(services::follow_group_rules::handle(&q))
}

#[tauri::command]
pub fn media_library_member_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid media library member input: {e}"))?;
    Ok(services::media_library_member::handle(&q))
}

#[tauri::command]
pub fn cat_vod_script_validate(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid cat vod script input: {e}"))?;
    Ok(services::cat_vod_script_rules::handle(&q))
}

#[tauri::command]
pub fn live_key_map_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid live key map input: {e}"))?;
    Ok(services::live_key_map::handle(&q))
}

// ---- v3.14：对齐上游 f633acfa782a 与全量缺失符号审计的 10 项纯决策模块 ----
#[tauri::command]
pub fn push_headers_parse(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid push_headers input: {e}"))?;
    Ok(services::push_headers::handle(&q))
}
#[tauri::command]
pub fn drive_share_push_parse(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid drive_share_push_rules input: {e}"))?;
    Ok(services::drive_share_push_rules::handle(&q))
}
#[tauri::command]
pub fn manifest_child_guard_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid manifest_child_guard input: {e}"))?;
    Ok(services::manifest_child_guard::handle(&q))
}
#[tauri::command]
pub fn search_query_syntax_parse(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid search_query_syntax input: {e}"))?;
    Ok(services::search_query_syntax::handle(&q))
}
#[tauri::command]
pub fn download_path_guard_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid download_path_guard input: {e}"))?;
    Ok(services::download_path_guard::handle(&q))
}
#[tauri::command]
pub fn tv_assist_push_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_push input: {e}"))?;
    Ok(services::tv_assist_push::handle(&q))
}
#[tauri::command]
pub fn aria2_args_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid aria2_args input: {e}"))?;
    Ok(services::aria2_args::handle(&q))
}
#[tauri::command]
pub fn search_health_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid search_health input: {e}"))?;
    Ok(services::search_health::handle(&q))
}
#[tauri::command]
pub fn config_parser_rules_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid config_parser_rules input: {e}"))?;
    Ok(services::config_parser_rules::handle(&q))
}
#[tauri::command]
pub fn discover_vocab_decide(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid discover_vocab input: {e}"))?;
    Ok(services::discover_vocab::handle(&q))
}

#[tauri::command]
pub fn js_curl_http_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid js_curl_http input: {e}"))?;
    Ok(services::js_curl_http::handle(&q))
}

#[tauri::command]
pub fn download_identity_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid download_identity input: {e}"))?;
    Ok(services::download_identity::handle(&q))
}

#[tauri::command]
pub fn follow_host_store_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_host_store input: {e}"))?;
    Ok(services::follow_host_store::handle(&q))
}

#[tauri::command]
pub fn frame_capture_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid frame_capture input: {e}"))?;
    Ok(services::frame_capture::handle(&q))
}

#[tauri::command]
pub fn audio_loudness_capability_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid audio_loudness_capability input: {e}"))?;
    Ok(services::audio_loudness_capability::handle(&q))
}

#[tauri::command]
pub fn backup_restore_flow_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid backup_restore_flow input: {e}"))?;
    Ok(services::backup_restore_flow::handle(&q))
}

#[tauri::command]
pub fn default_external_player_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid default_external_player input: {e}"))?;
    Ok(services::default_external_player::handle(&q))
}

#[tauri::command]
pub fn archive_extract_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid archive_extract input: {e}"))?;
    Ok(services::archive_extract::handle(&q))
}

#[tauri::command]
pub fn immersive_metrics_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid immersive_metrics input: {e}"))?;
    Ok(services::immersive_metrics::handle(&q))
}

#[tauri::command]
pub fn follow_format_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_format input: {e}"))?;
    Ok(services::follow_format::handle(&q))
}

#[tauri::command]
pub fn media_info_compat_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid media_info_compat input: {e}"))?;
    Ok(services::media_info_compat::handle(&q))
}

#[tauri::command]
pub fn app_theme_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid app_theme input: {e}"))?;
    Ok(services::app_theme::handle(&q))
}

#[tauri::command]
pub fn family_allowed_works_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid family_allowed_works input: {e}"))?;
    Ok(services::family_allowed_works::handle(&q))
}

#[tauri::command]
pub fn family_backup_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid family_backup input: {e}"))?;
    Ok(services::family_backup::handle(&q))
}

#[tauri::command]
pub fn follow_panels_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_panels input: {e}"))?;
    Ok(services::follow_panels::handle(&q))
}

#[tauri::command]
pub fn follow_reminder_panel_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_reminder_panel input: {e}"))?;
    Ok(services::follow_reminder_panel::handle(&q))
}

#[tauri::command]
pub fn folder_browse_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid folder_browse input: {e}"))?;
    Ok(services::folder_browse::handle(&q))
}

#[tauri::command]
pub fn live_catchup_sheet_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid live_catchup_sheet input: {e}"))?;
    Ok(services::live_catchup_sheet::handle(&q))
}

#[tauri::command]
pub fn live_ua_policy_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid live_ua_policy input: {e}"))?;
    Ok(services::live_ua_policy::handle(&q))
}

#[tauri::command]
pub fn offline_record_tile_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid offline_record_tile input: {e}"))?;
    Ok(services::offline_record_tile::handle(&q))
}

#[tauri::command]
pub fn prefetch_controls_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid prefetch_controls input: {e}"))?;
    Ok(services::prefetch_controls::handle(&q))
}

#[tauri::command]
pub fn repo_picker_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid repo_picker input: {e}"))?;
    Ok(services::repo_picker::handle(&q))
}

#[tauri::command]
pub fn site_favorites_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid site_favorites input: {e}"))?;
    Ok(services::site_favorites::handle(&q))
}

#[tauri::command]
pub fn sleep_timer_sheet_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid sleep_timer_sheet input: {e}"))?;
    Ok(services::sleep_timer_sheet::handle(&q))
}

#[tauri::command]
pub fn text_utils_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid text_utils input: {e}"))?;
    Ok(services::text_utils::handle(&q))
}

#[tauri::command]
pub fn timeline_preview_painter_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid timeline_preview_painter input: {e}"))?;
    Ok(services::timeline_preview_painter::handle(&q))
}

#[tauri::command]
pub fn app_http_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid app_http_rules input: {e}"))?;
    Ok(services::app_http_rules::handle(&q))
}

#[tauri::command]
pub fn artwork_probe_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid artwork_probe_rules input: {e}"))?;
    Ok(services::artwork_probe_rules::handle(&q))
}

#[tauri::command]
pub fn baidu_native_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid baidu_native input: {e}"))?;
    Ok(services::baidu_native::handle(&q))
}

#[tauri::command]
pub fn cache_scope_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid cache_scope input: {e}"))?;
    Ok(services::cache_scope::handle(&q))
}

#[tauri::command]
pub fn config_parser_rules_ex_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid config_parser_rules_ex input: {e}"))?;
    Ok(services::config_parser_rules_ex::handle(&q))
}

#[tauri::command]
pub fn discover_service_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid discover_service input: {e}"))?;
    Ok(services::discover_service::handle(&q))
}

#[tauri::command]
pub fn download_batch_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid download_batch_rules input: {e}"))?;
    Ok(services::download_batch_rules::handle(&q))
}

#[tauri::command]
pub fn follow_book_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_book input: {e}"))?;
    Ok(services::follow_book::handle(&q))
}

#[tauri::command]
pub fn follow_reminder_models_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_reminder_models input: {e}"))?;
    Ok(services::follow_reminder_models::handle(&q))
}

#[tauri::command]
pub fn migration_drill_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid migration_drill input: {e}"))?;
    Ok(services::migration_drill::handle(&q))
}

#[tauri::command]
pub fn media_library_index_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid media_library_index input: {e}"))?;
    Ok(services::media_library_index::handle(&q))
}

#[tauri::command]
pub fn member_runtime_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid member_runtime input: {e}"))?;
    Ok(services::member_runtime::handle(&q))
}

#[tauri::command]
pub fn player_assistant_prefs_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player_assistant_prefs input: {e}"))?;
    Ok(services::player_assistant_prefs::handle(&q))
}

#[tauri::command]
pub fn portable_app_data_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid portable_app_data input: {e}"))?;
    Ok(services::portable_app_data::handle(&q))
}

#[tauri::command]
pub fn viewer_identity_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid viewer_identity input: {e}"))?;
    Ok(services::viewer_identity::handle(&q))
}

#[tauri::command]
pub fn cache_quota_sync_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid cache_quota_sync input: {e}"))?;
    Ok(services::cache_quota_sync::handle(&q))
}

#[tauri::command]
pub fn danmaku_search_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid danmaku_search input: {e}"))?;
    Ok(services::danmaku_search::handle(&q))
}

#[tauri::command]
pub fn danmaku_service_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid danmaku_service_rules input: {e}"))?;
    Ok(services::danmaku_service_rules::handle(&q))
}

#[tauri::command]
pub fn danmaku_selection_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid danmaku_selection input: {e}"))?;
    Ok(services::danmaku_selection::handle(&q))
}

#[tauri::command]
pub fn detail_opener_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid detail_opener_rules input: {e}"))?;
    Ok(services::detail_opener_rules::handle(&q))
}

#[tauri::command]
pub fn history_episode_index_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid history_episode_index input: {e}"))?;
    Ok(services::history_episode_index::handle(&q))
}

#[tauri::command]
pub fn media_library_platform_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid media_library_platform_rules input: {e}"))?;
    Ok(services::media_library_platform_rules::handle(&q))
}

#[tauri::command]
pub fn media_server_history_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid media_server_history input: {e}"))?;
    Ok(services::media_server_history::handle(&q))
}

#[tauri::command]
pub fn next_episode_preload_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid next_episode_preload_rules input: {e}"))?;
    Ok(services::next_episode_preload_rules::handle(&q))
}

#[tauri::command]
pub fn player_chrome_prefs_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player_chrome_prefs input: {e}"))?;
    Ok(services::player_chrome_prefs::handle(&q))
}

#[tauri::command]
pub fn player_sheet_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player_sheet_rules input: {e}"))?;
    Ok(services::player_sheet_rules::handle(&q))
}

#[tauri::command]
pub fn source_web_fallback_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid source_web_fallback input: {e}"))?;
    Ok(services::source_web_fallback::handle(&q))
}

#[tauri::command]
pub fn subtitle_package_cache_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid subtitle_package_cache input: {e}"))?;
    Ok(services::subtitle_package_cache::handle(&q))
}

#[tauri::command]
pub fn tv_assist_danmaku_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_danmaku input: {e}"))?;
    Ok(services::tv_assist_danmaku::handle(&q))
}

#[tauri::command]
pub fn tv_file_store_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_file_store input: {e}"))?;
    Ok(services::tv_file_store::handle(&q))
}

#[tauri::command]
pub fn content_filter_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid content_filter_rules input: {e}"))?;
    Ok(services::content_filter_rules::handle(&q))
}

#[tauri::command]
pub fn download_task_model_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid download_task_model input: {e}"))?;
    Ok(services::download_task_model::handle(&q))
}

#[tauri::command]
pub fn family_backup_picker_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid family_backup_picker_rules input: {e}"))?;
    Ok(services::family_backup_picker_rules::handle(&q))
}

#[tauri::command]
pub fn immersive_group_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid immersive_group_rules input: {e}"))?;
    Ok(services::immersive_group_rules::handle(&q))
}

#[tauri::command]
pub fn name_input_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid name_input_rules input: {e}"))?;
    Ok(services::name_input_rules::handle(&q))
}

#[tauri::command]
pub fn play_diagnosis_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid play_diagnosis_rules input: {e}"))?;
    Ok(services::play_diagnosis_rules::handle(&q))
}

#[tauri::command]
pub fn player_window_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player_window_rules input: {e}"))?;
    Ok(services::player_window_rules::handle(&q))
}

#[tauri::command]
pub fn poster_image_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid poster_image_rules input: {e}"))?;
    Ok(services::poster_image_rules::handle(&q))
}

#[tauri::command]
pub fn spider_dialog_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid spider_dialog_rules input: {e}"))?;
    Ok(services::spider_dialog_rules::handle(&q))
}

#[tauri::command]
pub fn torrent_play_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid torrent_play_rules input: {e}"))?;
    Ok(services::torrent_play_rules::handle(&q))
}

#[tauri::command]
pub fn update_dialog_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid update_dialog_rules input: {e}"))?;
    Ok(services::update_dialog_rules::handle(&q))
}

#[tauri::command]
pub fn video_download_io_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid video_download_io_rules input: {e}"))?;
    Ok(services::video_download_io_rules::handle(&q))
}

#[tauri::command]
pub fn watch_party_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid watch_party_rules input: {e}"))?;
    Ok(services::watch_party_rules::handle(&q))
}

#[tauri::command]
pub fn window_service_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid window_service_rules input: {e}"))?;
    Ok(services::window_service_rules::handle(&q))
}

#[tauri::command]
pub fn xunlei_verify_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid xunlei_verify_rules input: {e}"))?;
    Ok(services::xunlei_verify_rules::handle(&q))
}

#[cfg(test)]
mod favorite_tests {
    use super::{favorite_signature, parse_skip_record};

    #[test]
    fn signature_empty_detail() {
        assert_eq!(favorite_signature("", None, None), "");
    }

    #[test]
    fn signature_remarks_and_episodes() {
        let from = "线路A$$$线路B".to_string();
        let url = "第1集$a#第2集$b$$$第3集$c#第20集$d".to_string();
        // 线路A: 2 集末集「第2集」；线路B: 2 集末集「第20集」
        let sig = favorite_signature("更新至20集", Some(&from), Some(&url));
        assert_eq!(sig, "更新至20集|线路A:2:第2集|线路B:2:第20集");
    }

    #[test]
    fn signature_changes_when_episode_count_changes() {
        let from = "线路A".to_string();
        let url1 = "第1集$a#第2集$b".to_string();
        let url2 = "第1集$a#第2集$b#第3集$c".to_string();
        let s1 = favorite_signature("", Some(&from), Some(&url1));
        let s2 = favorite_signature("", Some(&from), Some(&url2));
        assert_ne!(s1, s2);
    }

    #[test]
    fn signature_bare_url_uses_episode_number_not_url() {
        // 裸地址（无 $）末集名用「第N集」，不把易变 URL 写进指纹。
        let url = "https://cdn.example.com/a.m3u8?t=123#https://cdn.example.com/b.m3u8?t=456".to_string();
        let sig = favorite_signature("", None, Some(&url));
        assert_eq!(sig, "|:2:第2集");
    }

    #[test]
    fn skip_record_valid() {
        let v: serde_json::Value =
            serde_json::from_str(r#"{"intro":90,"outro":120,"at":123,"from":"第3集"}"#).unwrap();
        let rec = parse_skip_record(&v).unwrap();
        assert_eq!(rec.intro, 90);
        assert_eq!(rec.outro, 120);
        assert_eq!(rec.at, 123);
        assert_eq!(rec.from, "第3集");
    }

    #[test]
    fn skip_record_optional_fields_default() {
        let v: serde_json::Value = serde_json::from_str(r#"{"intro":0,"outro":30}"#).unwrap();
        let rec = parse_skip_record(&v).unwrap();
        assert_eq!(rec.intro, 0);
        assert_eq!(rec.outro, 30);
        assert_eq!(rec.at, 0);
        assert_eq!(rec.from, "");
    }

    #[test]
    fn skip_record_rejects_invalid() {
        // 缺 intro/outro、负数、非数字都非法。
        assert!(parse_skip_record(&serde_json::json!({"intro":10})).is_none());
        assert!(parse_skip_record(&serde_json::json!({"intro":-1,"outro":10})).is_none());
        assert!(parse_skip_record(&serde_json::json!({"intro":"x","outro":10})).is_none());
        assert!(parse_skip_record(&serde_json::json!({})).is_none());
    }
}

#[tauri::command]
pub fn auto_line_switch_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid auto_line_switch input: {e}"))?;
    Ok(services::auto_line_switch::handle(&q))
}


#[tauri::command]
pub fn chapter_timeline_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid chapter_timeline input: {e}"))?;
    Ok(services::chapter_timeline::handle(&q))
}


#[tauri::command]
pub fn danmaku_settings_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid danmaku_settings_rules input: {e}"))?;
    Ok(services::danmaku_settings_rules::handle(&q))
}


#[tauri::command]
pub fn danmaku_xml_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid danmaku_xml input: {e}"))?;
    Ok(services::danmaku_xml::handle(&q))
}


#[tauri::command]
pub fn episode_target_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid episode_target input: {e}"))?;
    Ok(services::episode_target::handle(&q))
}


#[tauri::command]
pub fn follow_calendar_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_calendar_rules input: {e}"))?;
    Ok(services::follow_calendar_rules::handle(&q))
}


#[tauri::command]
pub fn follow_reminder_scheduler_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_reminder_scheduler input: {e}"))?;
    Ok(services::follow_reminder_scheduler::handle(&q))
}


#[tauri::command]
pub fn log_redact_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid log_redact input: {e}"))?;
    Ok(services::log_redact::handle(&q))
}


#[tauri::command]
pub fn network_speed_smoother_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid network_speed_smoother input: {e}"))?;
    Ok(services::network_speed_smoother::handle(&q))
}


#[tauri::command]
pub fn payload_selection_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid payload_selection input: {e}"))?;
    Ok(services::payload_selection::handle(&q))
}


#[tauri::command]
pub fn play_page_unwrap_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid play_page_unwrap input: {e}"))?;
    Ok(services::play_page_unwrap::handle(&q))
}


#[tauri::command]
pub fn play_performance_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid play_performance input: {e}"))?;
    Ok(services::play_performance::handle(&q))
}


#[tauri::command]
pub fn playback_progress_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid playback_progress input: {e}"))?;
    Ok(services::playback_progress::handle(&q))
}


#[tauri::command]
pub fn player_window_session_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player_window_session input: {e}"))?;
    Ok(services::player_window_session::handle(&q))
}


#[tauri::command]
pub fn share_listing_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid share_listing input: {e}"))?;
    Ok(services::share_listing::handle(&q))
}


#[tauri::command]
pub fn skip_segments_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid skip_segments input: {e}"))?;
    Ok(services::skip_segments::handle(&q))
}


#[tauri::command]
pub fn track_language_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid track_language input: {e}"))?;
    Ok(services::track_language::handle(&q))
}


#[tauri::command]
pub fn tv_assist_types_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_types input: {e}"))?;
    Ok(services::tv_assist_types::handle(&q))
}


#[tauri::command]
pub fn custom_subtitle_provider_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid custom_subtitle_provider input: {e}"))?;
    Ok(services::custom_subtitle_provider::handle(&q))
}


#[tauri::command]
pub fn dav_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid dav_rules input: {e}"))?;
    Ok(services::dav_rules::handle(&q))
}


#[tauri::command]
pub fn drive_cookie_input_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid drive_cookie_input input: {e}"))?;
    Ok(services::drive_cookie_input::handle(&q))
}


#[tauri::command]
pub fn drive_cookie_merge_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid drive_cookie_merge input: {e}"))?;
    Ok(services::drive_cookie_merge::handle(&q))
}


#[tauri::command]
pub fn esm_transform_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid esm_transform input: {e}"))?;
    Ok(services::esm_transform::handle(&q))
}


#[tauri::command]
pub fn external_players_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid external_players input: {e}"))?;
    Ok(services::external_players::handle(&q))
}


#[tauri::command]
pub fn flow_payload_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid flow_payload input: {e}"))?;
    Ok(services::flow_payload::handle(&q))
}


#[tauri::command]
pub fn hls_playlist_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid hls_playlist input: {e}"))?;
    Ok(services::hls_playlist::handle(&q))
}


#[tauri::command]
pub fn json_repair_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid json_repair input: {e}"))?;
    Ok(services::json_repair::handle(&q))
}


#[tauri::command]
pub fn kazumi_rule_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid kazumi_rule input: {e}"))?;
    Ok(services::kazumi_rule::handle(&q))
}


#[tauri::command]
pub fn local_vtt_index_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid local_vtt_index input: {e}"))?;
    Ok(services::local_vtt_index::handle(&q))
}


#[tauri::command]
pub fn movie_parser_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid movie_parser input: {e}"))?;
    Ok(services::movie_parser::handle(&q))
}


#[tauri::command]
pub fn party_media_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid party_media input: {e}"))?;
    Ok(services::party_media::handle(&q))
}


#[tauri::command]
pub fn play_result_parser_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid play_result_parser input: {e}"))?;
    Ok(services::play_result_parser::handle(&q))
}


#[tauri::command]
pub fn subtitle_archive_kind_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid subtitle_archive_kind input: {e}"))?;
    Ok(services::subtitle_archive_kind::handle(&q))
}


#[tauri::command]
pub fn subtitle_offset_files_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid subtitle_offset_files input: {e}"))?;
    Ok(services::subtitle_offset_files::handle(&q))
}


#[tauri::command]
pub fn subtitle_package_store_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid subtitle_package_store input: {e}"))?;
    Ok(services::subtitle_package_store::handle(&q))
}


#[tauri::command]
pub fn tv_assist_push_wait_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_push_wait input: {e}"))?;
    Ok(services::tv_assist_push_wait::handle(&q))
}


#[tauri::command]
pub fn uc_tv_token_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid uc_tv_token input: {e}"))?;
    Ok(services::uc_tv_token::handle(&q))
}


#[tauri::command]
pub fn url_utils_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid url_utils input: {e}"))?;
    Ok(services::url_utils::handle(&q))
}


#[tauri::command]
pub fn follow_calendar_format_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_calendar_format input: {e}"))?;
    Ok(services::follow_calendar_format::handle(&q))
}


#[tauri::command]
pub fn follow_models_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_models_rules input: {e}"))?;
    Ok(services::follow_models_rules::handle(&q))
}


#[tauri::command]
pub fn hero_fonts_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid hero_fonts_rules input: {e}"))?;
    Ok(services::hero_fonts_rules::handle(&q))
}


#[tauri::command]
pub fn jar_spider_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid jar_spider_rules input: {e}"))?;
    Ok(services::jar_spider_rules::handle(&q))
}


#[tauri::command]
pub fn live_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid live_rules input: {e}"))?;
    Ok(services::live_rules::handle(&q))
}


#[tauri::command]
pub fn progress_service_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid progress_service_rules input: {e}"))?;
    Ok(services::progress_service_rules::handle(&q))
}


#[tauri::command]
pub fn runtime_extension_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid runtime_extension input: {e}"))?;
    Ok(services::runtime_extension::handle(&q))
}


#[tauri::command]
pub fn sleep_timer_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid sleep_timer input: {e}"))?;
    Ok(services::sleep_timer::handle(&q))
}


#[tauri::command]
pub fn subtitle_shift_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid subtitle_shift input: {e}"))?;
    Ok(services::subtitle_shift::handle(&q))
}


#[tauri::command]
pub fn subtitle_text_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid subtitle_text input: {e}"))?;
    Ok(services::subtitle_text::handle(&q))
}


#[tauri::command]
pub fn update_asset_rules_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid update_asset_rules input: {e}"))?;
    Ok(services::update_asset_rules::handle(&q))
}


#[tauri::command]
pub fn viewing_stats_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid viewing_stats input: {e}"))?;
    Ok(services::viewing_stats::handle(&q))
}


#[tauri::command]
pub fn follow_catalog_state_key_token(work_id: String, state_key: String) -> Option<String> {
    services::follow_catalog::follow_episode_token_from_state_key(&work_id, &state_key)
}


#[tauri::command]
pub fn follow_catalog_auto_mark_finished(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_catalog_auto_mark_finished input: {e}"))?;
    Ok(services::follow_catalog::decide_follow_auto_mark_on_finished(&q))
}


#[tauri::command]
pub fn baidu_native_resolve_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid baidu_native_resolve input: {e}"))?;
    Ok(services::baidu_native_resolve::handle(&q))
}


#[tauri::command]
pub fn aria2_sidecar_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid aria2_sidecar input: {e}"))?;
    Ok(services::aria2_sidecar::handle(&q))
}


#[tauri::command]
pub fn download_manager_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid download_manager input: {e}"))?;
    Ok(services::download_manager::handle(&q))
}


#[tauri::command]
pub fn kazumi_source_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid kazumi_source input: {e}"))?;
    Ok(services::kazumi_source::handle(&q))
}


#[tauri::command]
pub fn stream_cache_scope_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid stream_cache_scope input: {e}"))?;
    Ok(services::stream_cache_scope::handle(&q))
}


#[tauri::command]
pub fn download_storage_guard_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid download_storage_guard input: {e}"))?;
    Ok(services::download_storage_guard::handle(&q))
}


#[tauri::command]
pub fn update_reveal_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid update_reveal input: {e}"))?;
    Ok(services::update_reveal::handle(&q))
}


#[tauri::command]
pub fn play_diagnosis_recent_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid play_diagnosis_recent input: {e}"))?;
    Ok(services::play_diagnosis_recent::handle(&q))
}

#[tauri::command]
pub fn next_episode_preload_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid next_episode_preload_state input: {e}"))?;
    Ok(services::next_episode_preload_state::handle(&q))
}

#[tauri::command]
pub fn migration_drill_io_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid migration_drill_io input: {e}"))?;
    Ok(services::migration_drill_io::handle(&q))
}

#[tauri::command]
pub fn tv_assist_operation_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_operation input: {e}"))?;
    Ok(services::tv_assist_operation::handle(&q))
}

#[tauri::command]
pub fn media_server_sync_queue_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid media_server_sync_queue input: {e}"))?;
    Ok(services::media_server_sync_queue::handle(&q))
}

#[tauri::command]
pub fn player_assistant_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player_assistant_state input: {e}"))?;
    Ok(services::player_assistant_state::handle(&q))
}

#[tauri::command]
pub fn follow_book_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid follow_book_state input: {e}"))?;
    Ok(services::follow_book_state::handle(&q))
}

#[tauri::command]
pub fn viewer_progress_service_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid viewer_progress_service input: {e}"))?;
    Ok(services::viewer_progress_service::handle(&q))
}

#[tauri::command]
pub fn local_relay_io_ext_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid local_relay_io_ext input: {e}"))?;
    Ok(services::local_relay_io_ext::handle(&q))
}

#[tauri::command]
pub fn local_import_io_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid local_import_io input: {e}"))?;
    Ok(services::local_import_io::handle(&q))
}

#[tauri::command]
pub fn discover_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid discover_state input: {e}"))?;
    Ok(services::discover_state::handle(&q))
}

#[tauri::command]
pub fn tv_assist_session_host_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_session_host input: {e}"))?;
    Ok(services::tv_assist_session_host::handle(&q))
}

#[tauri::command]
pub fn tv_assist_action_router_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_action_router input: {e}"))?;
    Ok(services::tv_assist_action_router::handle(&q))
}

#[tauri::command]
pub fn xunlei_cloud_auth_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid xunlei_cloud_auth input: {e}"))?;
    Ok(services::xunlei_cloud_auth::handle(&q))
}

#[tauri::command]
pub fn file_dialog_io_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid file_dialog_io input: {e}"))?;
    Ok(services::file_dialog_io::handle(&q))
}

#[tauri::command]
pub fn watch_party_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid watch_party_state input: {e}"))?;
    Ok(services::watch_party_state::handle(&q))
}

#[tauri::command]
pub fn runtime_install_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid runtime_install_state input: {e}"))?;
    Ok(services::runtime_install_state::handle(&q))
}

#[tauri::command]
pub fn viewer_progress_merge_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid viewer_progress_merge_state input: {e}"))?;
    Ok(services::viewer_progress_merge_state::handle(&q))
}

#[tauri::command]
pub fn hero_fonts_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid hero_fonts_state input: {e}"))?;
    Ok(services::hero_fonts_state::handle(&q))
}

#[tauri::command]
pub fn lan_discovery_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid lan_discovery_state input: {e}"))?;
    Ok(services::lan_discovery_state::handle(&q))
}

#[tauri::command]
pub fn portable_app_data_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid portable_app_data_state input: {e}"))?;
    Ok(services::portable_app_data_state::handle(&q))
}

#[tauri::command]
pub fn boss_key_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid boss_key_state input: {e}"))?;
    Ok(services::boss_key_state::handle(&q))
}

#[tauri::command]
pub fn content_filter_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid content_filter_state input: {e}"))?;
    Ok(services::content_filter_state::handle(&q))
}

#[tauri::command]
pub fn js_spider_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid js_spider_state input: {e}"))?;
    Ok(services::js_spider_state::handle(&q))
}

#[tauri::command]
pub fn media_library_service_state_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid media_library_service_state input: {e}"))?;
    Ok(services::media_library_service_state::handle(&q))
}

#[tauri::command]
pub fn app_state_aggregation_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid app_state_aggregation input: {e}"))?;
    Ok(services::app_state_aggregation::handle(&q))
}

#[tauri::command]
pub fn local_store_scope_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid local_store_scope input: {e}"))?;
    Ok(services::local_store_scope::handle(&q))
}

#[tauri::command]
pub fn member_runtime_host_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid member_runtime_host input: {e}"))?;
    Ok(services::member_runtime_host::handle(&q))
}

#[tauri::command]
pub fn video_download_lifecycle_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid video_download_lifecycle input: {e}"))?;
    Ok(services::video_download_lifecycle::handle(&q))
}

#[tauri::command]
pub fn jar_spider_host_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid jar_spider_host input: {e}"))?;
    Ok(services::jar_spider_host::handle(&q))
}

#[tauri::command]
pub fn play_diagnosis_recorder_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid play_diagnosis_recorder input: {e}"))?;
    Ok(services::play_diagnosis_recorder::handle(&q))
}

#[tauri::command]
pub fn proxy_bridge_reader_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid proxy_bridge_reader input: {e}"))?;
    Ok(services::proxy_bridge_reader::handle(&q))
}

#[tauri::command]
pub fn jar_serve_host_runtime_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid jar_serve_host_runtime input: {e}"))?;
    Ok(services::jar_serve_host_runtime::handle(&q))
}

#[tauri::command]
pub fn tv_assist_contract_v2_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_contract_v2 input: {e}"))?;
    Ok(services::tv_assist_contract_v2::handle(&q))
}

#[tauri::command]
pub fn local_store_catalog_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid local_store_catalog input: {e}"))?;
    Ok(services::local_store_catalog::handle(&q))
}

#[tauri::command]
pub fn app_state_profile_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid app_state_profile_ops input: {e}"))?;
    Ok(services::app_state_profile_ops::handle(&q))
}

#[tauri::command]
pub fn app_state_viewer_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid app_state_viewer_ops input: {e}"))?;
    Ok(services::app_state_viewer_ops::handle(&q))
}

#[tauri::command]
pub fn app_state_runtime_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid app_state_runtime_ops input: {e}"))?;
    Ok(services::app_state_runtime_ops::handle(&q))
}

#[tauri::command]
pub fn player_session_lifecycle_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player_session_lifecycle input: {e}"))?;
    Ok(services::player_session_lifecycle::handle(&q))
}

#[tauri::command]
pub fn player_controller_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid player_controller_ops input: {e}"))?;
    Ok(services::player_controller_ops::handle(&q))
}

#[tauri::command]
pub fn video_download_manager_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid video_download_manager_ops input: {e}"))?;
    Ok(services::video_download_manager_ops::handle(&q))
}

#[tauri::command]
pub fn hls_fixture_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid hls_fixture_ops input: {e}"))?;
    Ok(services::hls_fixture_ops::handle(&q))
}

#[tauri::command]
pub fn tv_assist_candidate_parsers_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid tv_assist_candidate_parsers input: {e}"))?;
    Ok(services::tv_assist_candidate_parsers::handle(&q))
}

#[tauri::command]
pub fn detail_page_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid detail_page_ops input: {e}"))?;
    Ok(services::detail_page_ops::handle(&q))
}
#[tauri::command]
pub fn upstream_core_platform_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_core_platform_ops input: {e}"))?;
    Ok(services::upstream_core_platform_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_model_helpers_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_model_helpers input: {e}"))?;
    Ok(services::upstream_model_helpers::handle(&q))
}

#[tauri::command]
pub fn upstream_source_runtime_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_source_runtime_ops input: {e}"))?;
    Ok(services::upstream_source_runtime_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_discover_download_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_discover_download_ops input: {e}"))?;
    Ok(services::upstream_discover_download_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_follow_reminder_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_follow_reminder_ops input: {e}"))?;
    Ok(services::upstream_follow_reminder_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_spider_runtime_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_spider_runtime_ops input: {e}"))?;
    Ok(services::upstream_spider_runtime_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_media_library_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_media_library_ops input: {e}"))?;
    Ok(services::upstream_media_library_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_player_prefetch_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_player_prefetch_ops input: {e}"))?;
    Ok(services::upstream_player_prefetch_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_relay_cache_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_relay_cache_ops input: {e}"))?;
    Ok(services::upstream_relay_cache_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_subtitle_sync_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_subtitle_sync_ops input: {e}"))?;
    Ok(services::upstream_subtitle_sync_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_tv_assist_viewer_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_tv_assist_viewer_ops input: {e}"))?;
    Ok(services::upstream_tv_assist_viewer_ops::handle(&q))
}

#[tauri::command]
pub fn upstream_immersive_ui_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid upstream_immersive_ui_ops input: {e}"))?;
    Ok(services::upstream_immersive_ui_ops::handle(&q))
}

#[tauri::command]
pub fn v331_window_shell_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v331_window_shell_ops input: {e}"))?;
    Ok(services::v331_window_shell_ops::handle(&q))
}

#[tauri::command]
pub fn v331_standalone_player_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v331_standalone_player_ops input: {e}"))?;
    Ok(services::v331_standalone_player_ops::handle(&q))
}

#[tauri::command]
pub fn v331_play_routing_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v331_play_routing_ops input: {e}"))?;
    Ok(services::v331_play_routing_ops::handle(&q))
}

#[tauri::command]
pub fn v331_playback_decision_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v331_playback_decision_ops input: {e}"))?;
    Ok(services::v331_playback_decision_ops::handle(&q))
}

#[tauri::command]
pub fn v331_subtitle_service_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v331_subtitle_service_ops input: {e}"))?;
    Ok(services::v331_subtitle_service_ops::handle(&q))
}

#[tauri::command]
pub fn v331_net_transport_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v331_net_transport_ops input: {e}"))?;
    Ok(services::v331_net_transport_ops::handle(&q))
}

#[tauri::command]
pub fn v331_spider_bridge_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v331_spider_bridge_ops input: {e}"))?;
    Ok(services::v331_spider_bridge_ops::handle(&q))
}

#[tauri::command]
pub fn v332_viewer_progress_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_viewer_progress_ops input: {e}"))?;
    Ok(services::v332_viewer_progress_ops::handle(&q))
}

#[tauri::command]
pub fn v332_media_library_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_media_library_ops input: {e}"))?;
    Ok(services::v332_media_library_ops::handle(&q))
}

#[tauri::command]
pub fn v332_drive_share_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_drive_share_ops input: {e}"))?;
    Ok(services::v332_drive_share_ops::handle(&q))
}

#[tauri::command]
pub fn v332_spider_host_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_spider_host_ops input: {e}"))?;
    Ok(services::v332_spider_host_ops::handle(&q))
}

#[tauri::command]
pub fn v332_xunlei_cloud_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_xunlei_cloud_ops input: {e}"))?;
    Ok(services::v332_xunlei_cloud_ops::handle(&q))
}

#[tauri::command]
pub fn v332_download_rules_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_download_rules_ops input: {e}"))?;
    Ok(services::v332_download_rules_ops::handle(&q))
}

#[tauri::command]
pub fn v332_subtitle_discover_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_subtitle_discover_ops input: {e}"))?;
    Ok(services::v332_subtitle_discover_ops::handle(&q))
}

#[tauri::command]
pub fn v332_follow_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_follow_ops input: {e}"))?;
    Ok(services::v332_follow_ops::handle(&q))
}

#[tauri::command]
pub fn v332_playback_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v332_playback_ops input: {e}"))?;
    Ok(services::v332_playback_ops::handle(&q))
}

#[tauri::command]
pub fn v335_ui_parity_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v335_ui_parity_ops input: {e}"))?;
    Ok(services::v335_ui_parity_ops::handle(&q))
}

#[tauri::command]
pub fn v336_upstream_parity_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v336_upstream_parity_ops input: {e}"))?;
    Ok(services::v336_upstream_parity_ops::handle(&q))
}

#[tauri::command]
pub fn v337_panel_action_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v337_panel_action_ops input: {e}"))?;
    Ok(services::v337_panel_action_ops::handle(&q))
}

#[tauri::command]
pub fn v338_upstream_copy_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v338_upstream_copy_ops input: {e}"))?;
    Ok(services::v338_upstream_copy_ops::handle(&q))
}

#[tauri::command]
pub fn v339_upstream_ui_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v339_upstream_ui_ops input: {e}"))?;
    Ok(services::v339_upstream_ui_ops::handle(&q))
}

#[tauri::command]
pub fn v340_upstream_contract_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v340_upstream_contract_ops input: {e}"))?;
    Ok(services::v340_upstream_contract_ops::handle(&q))
}

#[tauri::command]
pub fn v341_upstream_runtime_contract_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v341_upstream_runtime_contract_ops input: {e}"))?;
    Ok(services::v341_upstream_runtime_contract_ops::handle(&q))
}
#[tauri::command]
pub fn v342_upstream_full_contract_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v342_upstream_full_contract_ops input: {e}"))?;
    Ok(services::v342_upstream_full_contract_ops::handle(&q))
}
#[tauri::command]
pub fn v343_upstream_atom_contract_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v343_upstream_atom_contract_ops input: {e}"))?;
    Ok(services::v343_upstream_atom_contract_ops::handle(&q))
}
#[tauri::command]
pub fn v344_upstream_structure_contract_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v344_upstream_structure_contract_ops input: {e}"))?;
    Ok(services::v344_upstream_structure_contract_ops::handle(&q))
}
#[tauri::command]
pub fn v345_upstream_call_contract_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v345_upstream_call_contract_ops input: {e}"))?;
    Ok(services::v345_upstream_call_contract_ops::handle(&q))
}
#[tauri::command]
pub fn v346_settings_error_parity_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v346_settings_error_parity_ops input: {e}"))?;
    Ok(services::v346_settings_error_parity_ops::handle(&q))
}

#[tauri::command]
pub fn v347_page_interaction_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v347_page_interaction_ops input: {e}"))?;
    Ok(services::v347_page_interaction_ops::handle(&q))
}

#[tauri::command]
pub fn v348_immersive_interaction_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v348_immersive_interaction_ops input: {e}"))?;
    Ok(services::v348_immersive_interaction_ops::handle(&q))
}

#[tauri::command]
pub fn v349_upstream_model_contract_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v349_upstream_model_contract_ops input: {e}"))?;
    Ok(services::v349_upstream_model_contract_ops::handle(&q))
}

#[tauri::command]
pub fn v350_upstream_model_fields_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v350_upstream_model_fields_ops input: {e}"))?;
    Ok(services::v350_upstream_model_fields_ops::handle(&q))
}

#[tauri::command]
pub fn v351_upstream_json_parity_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v351_upstream_json_parity_ops input: {e}"))?;
    Ok(services::v351_upstream_json_parity_ops::handle(&q))
}

#[tauri::command]
pub fn v352_upstream_algorithm_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v352_upstream_algorithm_ops input: {e}"))?;
    Ok(services::v352_upstream_algorithm_ops::handle(&q))
}

#[tauri::command]
pub fn v353_upstream_sync_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v353_upstream_sync_ops input: {e}"))?;
    Ok(services::v353_upstream_sync_ops::handle(&q))
}

#[tauri::command]
pub fn v354_upstream_final_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v354_upstream_final_ops input: {e}"))?;
    Ok(services::v354_upstream_final_ops::handle(&q))
}

#[tauri::command]
pub fn v355_platform_parity_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v355_platform_parity_ops input: {e}"))?;
    Ok(services::v355_platform_parity_ops::handle(&q))
}

#[tauri::command]
pub fn v356_build_supply_chain_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v356_build_supply_chain_ops input: {e}"))?;
    Ok(services::v356_build_supply_chain_ops::handle(&q))
}

#[tauri::command]
pub fn v357_upstream_test_expectations_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v357_upstream_test_expectations_ops input: {e}"))?;
    Ok(services::v357_upstream_test_expectations_ops::handle(&q))
}

#[tauri::command]
pub fn v358_assets_tests_parity_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v358_assets_tests_parity_ops input: {e}"))?;
    Ok(services::v358_assets_tests_parity_ops::handle(&q))
}

#[tauri::command]
pub fn v360_upstream_executable_assertions_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v360_upstream_executable_assertions_ops input: {e}"))?;
    Ok(services::v360_upstream_executable_assertions_ops::handle(&q))
}

#[tauri::command]
pub fn v361_upstream_assertion_upgrade_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v361_upstream_assertion_upgrade_ops input: {e}"))?;
    Ok(services::v361_upstream_assertion_upgrade_ops::handle(&q))
}

#[tauri::command]
pub fn v362_upstream_assertion_fixtures_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v362_upstream_assertion_fixtures_ops input: {e}"))?;
    Ok(services::v362_upstream_assertion_fixtures_ops::handle(&q))
}

#[tauri::command]
pub fn v363_pure_assertions_final_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v363_pure_assertions_final_ops input: {e}"))?;
    Ok(services::v363_pure_assertions_final_ops::handle(&q))
}

#[tauri::command]
pub fn v364_stateful_replay_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v364_stateful_replay_ops input: {e}"))?;
    Ok(services::v364_stateful_replay_ops::handle(&q))
}

#[tauri::command]
pub fn v365_upstream_assertion_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v365_upstream_assertion_ops input: {e}"))?;
    Ok(services::v365_upstream_assertion_ops::handle(&q))
}

#[tauri::command]
pub fn v366_full_assertions_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v366_full_assertions_ops input: {e}"))?;
    Ok(services::v366_full_assertions_ops::handle(&q))
}

#[tauri::command]
pub fn v375_vod_transfer_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v375_vod_transfer_ops input: {e}"))?;
    Ok(services::v375_vod_transfer_ops::handle(&q))
}

#[tauri::command]
pub fn v374_upstream_range_sync_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v374_upstream_range_sync_ops input: {e}"))?;
    Ok(services::v374_upstream_range_sync_ops::handle(&q))
}

#[tauri::command]
pub fn v373_private_algorithm_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v373_private_algorithm_ops input: {e}"))?;
    Ok(services::v373_private_algorithm_ops::handle(&q))
}

#[tauri::command]
pub fn v372_upstream_remaining_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v372_upstream_remaining_ops input: {e}"))?;
    Ok(services::v372_upstream_remaining_ops::handle(&q))
}

#[tauri::command]
pub fn v371_upstream_sync_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v371_upstream_sync_ops input: {e}"))?;
    Ok(services::v371_upstream_sync_ops::handle(&q))
}

#[tauri::command]
pub fn v370_upstream_final_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v370_upstream_final_ops input: {e}"))?;
    Ok(services::v370_upstream_final_ops::handle(&q))
}

#[tauri::command]
pub fn v369_production_algorithm_batch_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v369_production_algorithm_batch_ops input: {e}"))?;
    Ok(services::v369_production_algorithm_batch_ops::handle(&q))
}

#[tauri::command]
pub fn v368_production_algorithm_batch_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v368_production_algorithm_batch_ops input: {e}"))?;
    Ok(services::v368_production_algorithm_batch_ops::handle(&q))
}

#[tauri::command]
pub fn v367_production_algorithm_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v367_production_algorithm_ops input: {e}"))?;
    Ok(services::v367_production_algorithm_ops::handle(&q))
}

#[tauri::command]
pub fn v359_upstream_literals_ops_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid v359_upstream_literals_ops input: {e}"))?;
    Ok(services::v359_upstream_literals_ops::handle(&q))
}

#[tauri::command]
pub fn artwork_json_parity_handle(input_json: String) -> Result<serde_json::Value, String> {
    let q: serde_json::Value = serde_json::from_str(&input_json)
        .map_err(|e| format!("invalid artwork_json_parity input: {e}"))?;
    Ok(services::artwork_json_parity::handle(&q))
}
