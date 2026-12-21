//! 局域网同步与设备流转（对齐上游 `services/lan/*` + `AppState.syncViaLan`）。
//!
//! 一个 HTTP 服务同时提供三个端点：
//! · `/sync`     —— 配对码保护的同步包读写（历史/收藏/片头片尾/订阅名，复用 sync_bundle）；
//! · `/flow`     —— 接收别的设备推来的「正在播这一集」，由前端确认后开始播放；
//! · `/ping`     —— 设备探测应答。
//! UDP 9981 只做「我在这里」的 probe/announce，不传任何凭据；真正的流转走 HTTP。

use std::{
    collections::HashMap,
    io::Read,
    net::{IpAddr, SocketAddr, UdpSocket},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Sender},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};
use tiny_http::{Header, Response, Server};
use url::Url;

use crate::{
    services::sync_bundle::{self, SyncBundle, SyncMergeReport},
    state::StateStore,
};

const DISCOVERY_PORT: u16 = 9981;
const DEFAULT_LAN_PORT: u16 = 9979;
const DEVICE_TTL_MS: i64 = 18_000;
const MAX_BODY: u64 = 4 * 1024 * 1024;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn device_name(state: &crate::models::AppState) -> String {
    let n = state.sync_settings.device_name.trim();
    if !n.is_empty() {
        return n.to_string();
    }
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "MisaTV".into())
}

fn device_id(state: &crate::models::AppState) -> String {
    let mut id = state.sync_settings.device_id.trim().to_string();
    if id.is_empty() {
        id = format!("win-{:016x}", now_ms() as u64);
    }
    id
}

fn json_response(body: String, status: u16) -> Response<std::io::Cursor<Vec<u8>>> {
    let content_type = Header::from_bytes(&b"Content-Type"[..], &b"application/json; charset=utf-8"[..])
        .expect("valid content-type header");
    Response::from_string(body)
        .with_status_code(status)
        .with_header(content_type)
}

fn constant_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.as_bytes().iter().zip(b.as_bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// tiny_http 的 Request::url() 含 query；路由匹配只能用路径部分。
fn route_of(url: &str) -> &str {
    url.split('?').next().unwrap_or("")
}

fn query_value(uri: &str, key: &str) -> Option<String> {
    let query = uri.split_once('?')?.1.split('#').next()?;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if k == key {
            return Some(
                percent_encoding::percent_decode_str(v)
                    .decode_utf8_lossy()
                    .to_string(),
            );
        }
    }
    None
}

/// 把用户填的地址归一成 `http://host[:port]`（对齐上游 normalizeLanBase）。
pub fn normalize_lan_base(raw: &str) -> Result<String, String> {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return Err("请填写对方设备地址".into());
    }
    if !text.contains("://") {
        text = format!("http://{}", text);
    }
    let parsed = Url::parse(&text).map_err(|_| "对方设备地址格式不正确".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("局域网同步只支持 http/https 地址".into());
    }
    if parsed.username() != "" || parsed.password().is_some() {
        return Err("地址不要带账号密码".into());
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| "对方设备地址缺少主机名".to_string())?;
    if host.is_empty() {
        return Err("对方设备地址缺少主机名".into());
    }
    let authority = match parsed.port() {
        Some(p) => format!("{}:{}", host, p),
        None => host.to_string(),
    };
    Ok(format!("{}://{}", parsed.scheme(), authority))
}

/// 本机 IPv4 地址（过滤回环，优先家庭/办公网段）。
pub fn lan_addresses() -> Vec<String> {
    let mut out = Vec::new();
    for target in ["8.8.8.8:80", "192.168.1.1:80", "10.0.0.1:80"] {
        if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
            if socket.connect(target).is_ok() {
                if let Ok(addr) = socket.local_addr() {
                    if let IpAddr::V4(ip) = addr.ip() {
                        if !ip.is_loopback() && !out.contains(&ip.to_string()) {
                            out.push(ip.to_string());
                        }
                    }
                }
            }
        }
    }
    if out.is_empty() {
        out.push("127.0.0.1".into());
    }
    out.sort_by_key(|ip| {
        if ip.starts_with("192.168.") {
            0
        } else if ip.starts_with("10.") {
            1
        } else if ip.starts_with("172.") {
            2
        } else {
            3
        }
    });
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanDevice {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub last_seen_at: i64,
}

impl LanDevice {
    pub fn base_url(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanPing {
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub schema_version: i32,
    #[serde(default)]
    pub flow: bool,
    #[serde(default)]
    pub party: bool,
    #[serde(default)]
    pub platform: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowPayload {
    #[serde(default)]
    pub vod_name: String,
    #[serde(default)]
    pub episode_name: String,
    #[serde(default)]
    pub episode_index: i32,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub from_device: String,
    #[serde(default)]
    pub flag: String,
    #[serde(default)]
    pub position_ms: i64,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub pic: String,
    #[serde(default)]
    pub source_name: String,
    #[serde(default)]
    pub source_key: String,
    #[serde(default)]
    pub vod_id: String,
    #[serde(default)]
    pub sent_at_ms: i64,
    #[serde(default)]
    pub reply_port: u16,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowProgress {
    #[serde(default)]
    pub vod_name: String,
    #[serde(default)]
    pub episode_name: String,
    #[serde(default)]
    pub episode_index: i32,
    #[serde(default)]
    pub position_ms: i64,
    #[serde(default)]
    pub duration_ms: i64,
    #[serde(default)]
    pub source_key: String,
    #[serde(default)]
    pub vod_id: String,
    #[serde(default)]
    pub from_device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowAck {
    accepted: bool,
    message: String,
}

#[derive(Debug)]
struct DiscoveryRuntime {
    stop: Arc<AtomicBool>,
    active: AtomicBool,
    socket: Arc<UdpSocket>,
    devices: Arc<Mutex<Vec<LanDevice>>>,
}

pub(crate) struct Runtime {
    pub(crate) port: u16,
    pub(crate) stop: Arc<AtomicBool>,
    discovery: Option<DiscoveryRuntime>,
}

#[derive(Default)]
pub struct LanState {
    pub(crate) inner: Mutex<Option<Runtime>>,
}

fn pending() -> &'static Mutex<HashMap<String, Sender<bool>>> {
    static PENDING: OnceLock<Mutex<HashMap<String, Sender<bool>>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(HashMap::new()))
}

fn read_body(request: &mut tiny_http::Request) -> Result<String, String> {
    let mut body = String::new();
    request
        .as_reader()
        .take(MAX_BODY)
        .read_to_string(&mut body)
        .map_err(|e| format!("读取请求体失败：{}", e))?;
    Ok(body)
}

fn token_ok(request: &tiny_http::Request, expected: &str) -> bool {
    if expected.trim().is_empty() {
        return true;
    }
    let from_query = query_value(request.url(), "token").unwrap_or_default();
    if constant_eq(from_query.trim(), expected.trim()) {
        return true;
    }
    request
        .headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case("x-sync-token"))
        .map(|h| constant_eq(h.value.as_str().trim(), expected.trim()))
        .unwrap_or(false)
}

fn handle_request(app: &AppHandle, store: &StateStore, mut request: tiny_http::Request) {
    let method = request.method().to_string();
    let path = request.url().to_string();
    // tiny_http 的 url() 带 query（/sync?token=...），匹配路由前必须去掉。
    let route = route_of(&path).to_string();
    let result: Result<(u16, String), String> = (|| {
        if method != "GET" && method != "POST" {
            return Ok((405, json!({"error": "method not allowed"}).to_string()));
        }
        match route.as_str() {
            "/ping" => {
                let state = store.snapshot();
                Ok((
                    200,
                    serde_json::to_string(&LanPing {
                        app: "MisaTV".into(),
                        name: device_name(&state),
                        schema_version: 2,
                        flow: true,
                        party: false,
                        platform: "windows".into(),
                    })
                    .unwrap_or_default(),
                ))
            }
            "/sync" => {
                let snapshot = store.snapshot();
                if !token_ok(&request, &snapshot.sync_settings.lan_token) {
                    return Ok((403, json!({"error": "配对码不正确"}).to_string()));
                }
                if method == "GET" {
                    let bundle = sync_bundle::build_bundle(&snapshot, &device_name(&snapshot), now_ms());
                    return Ok((200, serde_json::to_string(&bundle).unwrap_or_default()));
                }
                let body = read_body(&mut request)?;
                let bundle: SyncBundle = serde_json::from_str(&body)
                    .map_err(|e| format!("同步包无法解析：{}", e))?;
                let mut merged = store.snapshot();
                let report = sync_bundle::apply_bundle(&mut merged, &bundle);
                merged.sync_settings.last_sync_at = now_ms();
                store.mutate(|s| *s = merged.clone())?;
                let reply = sync_bundle::build_bundle(&merged, &device_name(&merged), now_ms());
                Ok((
                    200,
                    json!({"ok": true, "report": report, "bundle": reply}).to_string(),
                ))
            }
            "/flow" => {
                if method != "POST" {
                    return Ok((405, json!({"error": "流转需要 POST"}).to_string()));
                }
                let body = read_body(&mut request)?;
                let payload: FlowPayload = serde_json::from_str(&body)
                    .map_err(|e| format!("流转数据无法解析：{}", e))?;
                if payload.url.trim().is_empty() || payload.vod_name.trim().is_empty() {
                    return Ok((400, json!({"error": "流转数据缺少 url 或片名"}).to_string()));
                }
                let remote_host = request
                    .remote_addr()
                    .map(|a: &SocketAddr| a.ip().to_string())
                    .unwrap_or_default();
                let id = format!("flow-{}-{:04x}", now_ms(), (std::process::id() & 0xffff) as u32);
                let (tx, rx) = mpsc::channel();
                pending().lock().expect("pending lock poisoned").insert(id.clone(), tx);
                let _ = app.emit(
                    "lan-flow-request",
                    json!({"id": id, "payload": payload, "remoteHost": remote_host}),
                );
                let accepted = rx
                    .recv_timeout(Duration::from_secs(45))
                    .unwrap_or(false);
                pending().lock().expect("pending lock poisoned").remove(&id);
                let ack = FlowAck {
                    accepted,
                    message: if accepted { "已接受流转".into() } else { "已拒绝或超时".into() },
                };
                Ok((
                    if accepted { 200 } else { 409 },
                    serde_json::to_string(&ack).unwrap_or_default(),
                ))
            }
            "/flow-progress" => {
                if method != "POST" {
                    return Ok((405, json!({"error": "流转进度需要 POST"}).to_string()));
                }
                let body = read_body(&mut request)?;
                let progress: FlowProgress = serde_json::from_str(&body)
                    .map_err(|e| format!("流转进度无法解析：{}", e))?;
                if progress.vod_name.trim().is_empty() {
                    return Ok((400, json!({"error": "流转进度缺少片名"}).to_string()));
                }
                let _ = app.emit("lan-flow-progress", progress);
                Ok((200, json!({"accepted": true}).to_string()))
            }
            _ => Ok((404, json!({"error": "not found"}).to_string())),
        }
    })();
    let (status, body) = match result {
        Ok(v) => v,
        Err(e) => {
            log::warn!("[lan] 处理 {} {} 失败：{}", method, path, e);
            (500, json!({"error": e}).to_string())
        }
    };
    let _ = request.respond(json_response(body, status));
}

/// 启动局域网 HTTP 服务（幂等）。返回实际监听端口。
pub fn start_server(app: AppHandle, store: StateStore, lan: &LanState) -> Result<u16, String> {
    let mut guard = lan.inner.lock().map_err(|e| e.to_string())?;
    if let Some(rt) = guard.as_ref() {
        if !rt.stop.load(Ordering::Relaxed) {
            return Ok(rt.port);
        }
    }
    let server = Server::http("0.0.0.0:9979")
        .or_else(|_| Server::http("0.0.0.0:0"))
        .map_err(|e| format!("局域网服务启动失败：{}", e))?;
    let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(DEFAULT_LAN_PORT);
    let stop = Arc::new(AtomicBool::new(false));
    let worker = {
        let stop = stop.clone();
        let app = app.clone();
        let store = store.clone();
        thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                match server.recv_timeout(Duration::from_millis(300)) {
                    Ok(Some(req)) => handle_request(&app, &store, req),
                    Ok(None) => {}
                    Err(e) => {
                        log::warn!("[lan] 服务连接异常：{}", e);
                    }
                }
            }
            log::info!("[lan] 局域网服务线程已退出");
        })
    };
    *guard = Some(Runtime {
        port,
        stop,
        discovery: None,
    });
    drop(guard);
    let _ = worker; // 线程随 stop 标志退出，不 join 避免阻塞 UI 命令。
    // 被动监听让别的设备能发现本机（不广播）。
    start_discovery(app, store, lan, false)?;
    log::info!("[lan] 局域网服务已启动：0.0.0.0:{}", port);
    Ok(port)
}

pub fn stop_server(lan: &LanState) {
    if let Ok(mut guard) = lan.inner.lock() {
        if let Some(rt) = guard.take() {
            rt.stop.store(true, Ordering::Relaxed);
            if let Some(d) = rt.discovery {
                d.stop.store(true, Ordering::Relaxed);
            }
            log::info!("[lan] 局域网服务已停止");
        }
    }
    let mut pending = pending().lock().expect("pending lock poisoned");
    for (_, tx) in pending.drain() {
        let _ = tx.send(false);
    }
}

fn upsert_device(devices: &mut Vec<LanDevice>, device: LanDevice) -> bool {
    let now = now_ms();
    devices.retain(|d| now - d.last_seen_at < DEVICE_TTL_MS);
    if let Some(cur) = devices.iter_mut().find(|d| d.id == device.id) {
        let changed = cur.host != device.host
            || cur.port != device.port
            || cur.name != device.name;
        *cur = device;
        changed
    } else {
        devices.push(device);
        true
    }
}

fn broadcast_targets() -> Vec<String> {
    let mut out = vec!["255.255.255.255".to_string()];
    for ip in lan_addresses() {
        let parts: Vec<&str> = ip.split('.').collect();
        if parts.len() == 4 {
            let target = format!("{}.{}.{}.255", parts[0], parts[1], parts[2]);
            if !out.contains(&target) {
                out.push(target);
            }
        }
    }
    out
}

pub fn start_discovery(
    app: AppHandle,
    store: StateStore,
    lan: &LanState,
    active: bool,
) -> Result<(), String> {
    let port = {
        let guard = lan.inner.lock().map_err(|e| e.to_string())?;
        match guard.as_ref() {
            Some(rt) if !rt.stop.load(Ordering::Relaxed) => rt.port,
            _ => return Err("局域网服务尚未启动".into()),
        }
    };
    let id = device_id(&store.snapshot());
    let mut guard = lan.inner.lock().map_err(|e| e.to_string())?;
    let rt = guard.as_mut().ok_or_else(|| "局域网服务尚未启动".to_string())?;
    if let Some(d) = rt.discovery.as_ref() {
        if active {
            d.active.store(true, Ordering::Relaxed);
            let probe = json!({"app":"MisaTV","kind":"flow-probe","id":id}).to_string();
            for target in broadcast_targets() {
                let _ = d.socket.send_to(probe.as_bytes(), (target.as_str(), DISCOVERY_PORT));
            }
        }
        return Ok(());
    }
    let socket = Arc::new(
        UdpSocket::bind(("0.0.0.0", DISCOVERY_PORT))
            .map_err(|e| format!("UDP {} 绑定失败：{}", DISCOVERY_PORT, e))?,
    );
    socket
        .set_broadcast(true)
        .map_err(|e| format!("启用 UDP 广播失败：{}", e))?;
    socket
        .set_read_timeout(Some(Duration::from_millis(400)))
        .map_err(|e| e.to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let active_flag = Arc::new(AtomicBool::new(active));
    let devices: Arc<Mutex<Vec<LanDevice>>> = Arc::new(Mutex::new(Vec::new()));
    {
        let socket = socket.clone();
        let stop = stop.clone();
        let devices = devices.clone();
        let active_flag = active_flag.clone();
        let app = app.clone();
        let id = id.clone();
        let port = port;
        let name = device_name(&store.snapshot());
        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while !stop.load(Ordering::Relaxed) {
                let (len, from) = match socket.recv_from(&mut buf) {
                    Ok(v) => v,
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut => continue,
                    Err(e) => {
                        log::warn!("[lan] UDP 接收失败：{}", e);
                        break;
                    }
                };
                let text = match std::str::from_utf8(&buf[..len]) {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                let msg: Value = match serde_json::from_str(text) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                if msg.get("app").and_then(|v| v.as_str()) != Some("MisaTV") {
                    continue;
                }
                let kind = msg.get("kind").and_then(|v| v.as_str()).unwrap_or("");
                let remote_id = msg.get("id").and_then(|v| v.as_str()).unwrap_or("");
                if remote_id == id {
                    continue;
                }
                if kind == "flow-probe" {
                    let announce = json!({
                        "app":"MisaTV","kind":"flow-announce","id":id,
                        "name":name,"port":port,"platform":"windows"
                    })
                    .to_string();
                    let _ = socket.send_to(announce.as_bytes(), from);
                    let ip = from.ip().to_string();
                    let parts: Vec<&str> = ip.split('.').collect();
                    if parts.len() == 4 {
                        let broadcast = format!("{}.{}.{}.255", parts[0], parts[1], parts[2]);
                        let _ = socket.send_to(announce.as_bytes(), (broadcast.as_str(), DISCOVERY_PORT));
                    }
                    continue;
                }
                if kind != "flow-announce" {
                    continue;
                }
                let remote_port = msg.get("port").and_then(|v| v.as_u64()).unwrap_or(0);
                if remote_port == 0 {
                    continue;
                }
                let device = LanDevice {
                    id: remote_id.to_string(),
                    name: msg.get("name").and_then(|v| v.as_str()).unwrap_or("MisaTV").to_string(),
                    host: from.ip().to_string(),
                    port: remote_port as u16,
                    platform: msg.get("platform").and_then(|v| v.as_str()).unwrap_or("unknown").to_string(),
                    last_seen_at: now_ms(),
                };
                let changed = devices
                    .lock()
                    .map(|mut list| upsert_device(&mut list, device))
                    .unwrap_or(false);
                if changed {
                    let snapshot = devices.lock().map(|list| list.clone()).unwrap_or_default();
                    let _ = app.emit("lan-devices", snapshot);
                }
            }
            let _ = active_flag;
        });
    }
    rt.discovery = Some(DiscoveryRuntime {
        stop,
        active: AtomicBool::new(active),
        socket,
        devices,
    });
    if active {
        let probe = json!({"app":"MisaTV","kind":"flow-probe","id":id}).to_string();
        for target in broadcast_targets() {
            let _ = rt
                .discovery
                .as_ref()
                .unwrap()
                .socket
                .send_to(probe.as_bytes(), (target.as_str(), DISCOVERY_PORT));
        }
    }
    Ok(())
}

pub fn stop_discovery(lan: &LanState) -> Vec<LanDevice> {
    let mut guard = match lan.inner.lock() {
        Ok(g) => g,
        Err(_) => return Vec::new(),
    };
    if let Some(rt) = guard.as_mut() {
        if let Some(d) = rt.discovery.as_mut() {
            d.active.store(false, Ordering::Relaxed);
        }
    }
    Vec::new()
}

pub fn discovery_devices(lan: &LanState, active: bool) -> Vec<LanDevice> {
    let guard = match lan.inner.lock() {
        Ok(g) => g,
        Err(_) => return Vec::new(),
    };
    guard.as_ref().and_then(|rt| rt.discovery.as_ref()).map(|d| {
        if active {
            d.active.store(true, Ordering::Relaxed);
        }
        d.devices
            .lock()
            .map(|list| {
                let now = now_ms();
                list.iter()
                    .filter(|x| now - x.last_seen_at < DEVICE_TTL_MS)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }).unwrap_or_default()
}

/// 局域网双向同步：拉取 → 合并 → 回推 → 再合并对端回包。
pub async fn sync_via_lan(
    store: StateStore,
    base_url: String,
    token: String,
) -> Result<SyncMergeReport, String> {
    let base = normalize_lan_base(&base_url)?;
    let query = format!("token={}", percent_encoding::utf8_percent_encode(&token, percent_encoding::NON_ALPHANUMERIC));
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|e| e.to_string())?;

    let remote_text = client
        .get(format!("{}/sync?{}", base, query))
        .send()
        .await
        .map_err(|e| format!("读取对端同步包失败：{}", e))?
        .error_for_status()
        .map_err(|e| format!("对端拒绝同步：{}", e))?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    let remote_bundle: SyncBundle = serde_json::from_str(&remote_text)
        .map_err(|e| format!("对端同步包不是合法 JSON：{}", e))?;

    let mut merged = store.snapshot();
    let mut report = sync_bundle::apply_bundle(&mut merged, &remote_bundle);
    let bundle = sync_bundle::build_bundle(&merged, &device_name(&merged), now_ms());
    let reply: Value = client
        .post(format!("{}/sync?{}", base, query))
        .json(&bundle)
        .send()
        .await
        .map_err(|e| format!("写回对端失败：{}", e))?
        .error_for_status()
        .map_err(|e| format!("对端拒绝写回：{}", e))?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if let Some(reply_bundle) = reply.get("bundle") {
        if let Ok(b) = serde_json::from_value::<SyncBundle>(reply_bundle.clone()) {
            let _ = sync_bundle::apply_bundle(&mut merged, &b);
        }
    }
    merged.sync_settings.last_sync_at = now_ms();
    store.mutate(|s| *s = merged)?;
    report.pushed = true;
    log::info!("[lan] 局域网同步完成：{}（{}）", base, report.summary());
    Ok(report)
}

pub async fn ping(base_url: String) -> Result<LanPing, String> {
    let base = normalize_lan_base(&base_url)?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .build()
        .map_err(|e| e.to_string())?;
    client
        .get(format!("{}/ping", base))
        .send()
        .await
        .map_err(|e| format!("无法连接对端：{}", e))?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())
}

pub async fn flow_push(base_url: String, payload: FlowPayload) -> Result<FlowAck, String> {
    let base = normalize_lan_base(&base_url)?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(55))
        .build()
        .map_err(|e| e.to_string())?;
    let reply = client
        .post(format!("{}/flow", base))
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("推送失败：{}", e))?;
    let status = reply.status();
    let ack: FlowAck = reply
        .json()
        .await
        .map_err(|e| format!("对端应答无法解析：{}", e))?;
    if status.is_success() || ack.accepted {
        Ok(ack)
    } else {
        Err(ack.message)
    }
}

pub async fn flow_progress_push(base_url: String, progress: FlowProgress) -> Result<(), String> {
    let base = normalize_lan_base(&base_url)?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;
    client
        .post(format!("{}/flow-progress", base))
        .json(&progress)
        .send()
        .await
        .map_err(|e| format!("回传进度失败：{}", e))?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn flow_decision(id: String, accepted: bool) -> bool {
    pending()
        .lock()
        .expect("pending lock poisoned")
        .remove(&id)
        .map(|tx| tx.send(accepted).is_ok())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_url_keeps_port_and_drops_path() {
        assert_eq!(
            normalize_lan_base("192.168.1.8:9979/sync?token=x").unwrap(),
            "http://192.168.1.8:9979"
        );
        assert_eq!(
            normalize_lan_base("HTTP://MISATV-PC:9979").unwrap(),
            "http://misatv-pc:9979"
        );
    }

    #[test]
    fn normalize_url_rejects_bad_input() {
        assert!(normalize_lan_base("   ").is_err());
        assert!(normalize_lan_base("ftp://192.168.1.8").is_err());
        assert!(normalize_lan_base("http://user:pass@192.168.1.8").is_err());
    }

    #[test]
    fn constant_time_token_compare() {
        assert!(constant_eq("abc123", "abc123"));
        assert!(!constant_eq("abc123", "abc124"));
        assert!(!constant_eq("abc", "abcd"));
    }

    #[test]
    fn route_ignores_query_string() {
        assert_eq!(route_of("/sync?token=abc"), "/sync");
        assert_eq!(route_of("/flow"), "/flow");
    }

    #[test]
    fn query_decodes_percent_escapes() {
        assert_eq!(query_value("/sync?token=a%2Bb", "token").unwrap(), "a+b");
        assert_eq!(query_value("/sync?x=1", "token"), None);
    }

    #[test]
    fn flow_payload_defaults_when_partial() {
        let p: FlowPayload = serde_json::from_value(json!({"url":"http://x","vodName":"片名"})).unwrap();
        assert_eq!(p.url, "http://x");
        assert_eq!(p.vod_name, "片名");
        assert_eq!(p.episode_index, 0);
    }
}
