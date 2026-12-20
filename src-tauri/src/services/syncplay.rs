//! 一起看 Syncplay 协议客户端（对齐上游 party/watch_party.dart + syncplay_client.dart）。
//!
//! Syncplay 是公共服务器上的跨网播放同步协议：房主与观众连同一服务器、进同一房间，
//! 互相广播 State 对齐播放进度。官方端点强制 STARTTLS；自建服务器可明文。
//!
//! 本模块只实现一起看需要的子集：Hello / Set.file / State / List / Chat / Ping +
//! STARTTLS 升级 + ignoringOnTheFly 回执 + RTT/前向延迟 + 保活。
//! 纯逻辑（端点解析、报文构造、ACK 追踪、媒体编码、时间外推）为独立函数，便于单测。

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc as std_mpsc;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter};

// ---------------------------------------------------------------------------
// 常量（对齐上游 syncplay_endpoint.dart / syncplay_client.dart）
// ---------------------------------------------------------------------------

/// 官方公共端点（强制 STARTTLS）。
pub const DEFAULT_ENDPOINT: &str = "syncplay.pl:8996";
const OFFICIAL_ENDPOINTS: &[&str] = &[
    "syncplay.pl:8995",
    "syncplay.pl:8996",
    "syncplay.pl:8997",
    "syncplay.pl:8998",
    "syncplay.pl:8999",
];
const PROTOCOL_VERSION: &str = "1.7.0";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const HELLO_TIMEOUT: Duration = Duration::from_secs(12);
const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(5);
const RTT_WEIGHT: f64 = 0.85;
/// 媒体地址编码前缀（对齐上游 party_media.dart）。
const MEDIA_PREFIX: &str = "MISAURL1:";
/// 官方服务器把 Set.file.name 截断到 250 字符，编码载荷上限 900（对齐上游）。
const MEDIA_MAX_ENCODED: usize = 900;

// ---------------------------------------------------------------------------
// 纯逻辑：端点解析
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

impl Endpoint {
    pub fn label(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
    /// 官方端点必须 STARTTLS；自建由用户决定。
    pub fn is_official(&self) -> bool {
        OFFICIAL_ENDPOINTS.contains(&self.label().as_str())
    }
}

/// 解析 `host:port`，支持 `[::1]:8996` 形式的 IPv6。非法返回 None。
pub fn parse_endpoint(input: &str) -> Option<Endpoint> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    let (host, port_text) = if text.starts_with('[') {
        let close = text.find(']')?;
        let host = &text[..=close];
        let rest = &text[close + 1..];
        if !rest.starts_with(':') {
            return None;
        }
        (host, &rest[1..])
    } else {
        let colon = text.rfind(':')?;
        (&text[..colon], &text[colon + 1..])
    };
    let host = host.trim();
    let port_text = port_text.trim();
    if host.is_empty() || port_text.is_empty() {
        return None;
    }
    let port: u16 = port_text.parse().ok()?;
    if port == 0 {
        return None;
    }
    Some(Endpoint {
        host: host.to_string(),
        port,
    })
}

// ---------------------------------------------------------------------------
// 纯逻辑：ACK 追踪（对齐上游 SyncplayAckTracker）
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone)]
pub struct AckTracker {
    server: i64,
    latency_calculation: f64,
}

impl AckTracker {
    /// 收到服务器 State 时调用。
    pub fn observe(&mut self, state: &Value) {
        if let Some(ignoring) = state.get("ignoringOnTheFly").and_then(|v| v.as_object()) {
            if let Some(server) = ignoring.get("server").and_then(|v| v.as_i64()) {
                self.server = server;
            }
        }
        if let Some(stamp) = state
            .get("ping")
            .and_then(|v| v.get("latencyCalculation"))
            .and_then(|v| v.as_f64())
        {
            self.latency_calculation = stamp;
        }
    }

    /// 下一条 State 要回执的 ignoringOnTheFly；无内容返回 None。
    pub fn take_outgoing(&mut self) -> Option<Value> {
        if self.server == 0 {
            return None;
        }
        let out = json!({ "server": self.server });
        self.server = 0;
        Some(out)
    }

    /// 服务器时间戳（取一次即清空）。
    pub fn take_latency_calculation(&mut self) -> Option<f64> {
        let value = self.latency_calculation;
        self.latency_calculation = 0.0;
        if value == 0.0 {
            None
        } else {
            Some(value)
        }
    }

    pub fn reset(&mut self) {
        self.server = 0;
        self.latency_calculation = 0.0;
    }
}

// ---------------------------------------------------------------------------
// 纯逻辑：State 报文构造（对齐上游 buildSyncplayState）
// ---------------------------------------------------------------------------

pub fn build_state(
    position: f64,
    paused: bool,
    do_seek: bool,
    client_latency_calculation: f64,
    client_rtt: f64,
    ignoring: Option<Value>,
    latency_calculation: Option<f64>,
) -> Value {
    let mut ping = json!({
        "clientLatencyCalculation": client_latency_calculation,
        "clientRtt": client_rtt,
    });
    if let Some(lc) = latency_calculation {
        ping["latencyCalculation"] = json!(lc);
    }
    let mut playstate = json!({ "position": position, "paused": paused });
    if do_seek {
        playstate["doSeek"] = json!(true);
    }
    let mut state = json!({ "ping": ping, "playstate": playstate });
    if let Some(ig) = ignoring {
        state["ignoringOnTheFly"] = ig;
    }
    json!({ "State": state })
}

/// Unix 时间（秒，浮点）——对齐上游 DateTime.now().millisecondsSinceEpoch / 1000。
pub fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as f64
        / 1000.0
}

/// 未暂停时把上报位置外推到"现在"（对齐上游 forwardDelay）。
/// forward_delay 一般取前向延迟的一半（RTT/2），补上网络时延。
pub fn extrapolate_position(raw: f64, paused: bool, forward_delay: f64) -> f64 {
    if paused {
        raw
    } else {
        raw + forward_delay
    }
}

// ---------------------------------------------------------------------------
// 纯逻辑：媒体地址编码（对齐上游 party_media.dart）
// ---------------------------------------------------------------------------

/// 把播放地址编码进 Set.file.name。超长返回 None（官方服务器截断到 250）。
pub fn encode_media(url: &str, title: &str, episode: &str) -> Option<String> {
    if url.trim().is_empty() {
        return None;
    }
    let mut obj = json!({ "u": url });
    if !title.is_empty() {
        obj["t"] = json!(title);
    }
    if !episode.is_empty() {
        obj["e"] = json!(episode);
    }
    let payload = base64::Engine::encode(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
        obj.to_string().as_bytes(),
    );
    let encoded = format!("{}{}", MEDIA_PREFIX, payload);
    if encoded.len() > MEDIA_MAX_ENCODED {
        return None;
    }
    Some(encoded)
}

/// 从 Set.file.name 解出媒体地址；不是我们的载荷返回 None。
pub fn decode_media(name: &str) -> Option<(String, String, String)> {
    let payload = name.strip_prefix(MEDIA_PREFIX)?;
    let bytes =
        base64::Engine::decode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, payload).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let url = v.get("u")?.as_str()?.to_string();
    if url.trim().is_empty() {
        return None;
    }
    let title = v
        .get("t")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let episode = v
        .get("e")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    Some((url, title, episode))
}

// ---------------------------------------------------------------------------
// 会话状态（暴露给前端）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionState {
    pub connected: bool,
    pub hosting: bool,
    pub endpoint: String,
    pub room: String,
    pub username: String,
    pub tls: bool,
    pub members: Vec<String>,
    pub file_name: String,
    pub message: String,
    pub last_position: f64,
    pub last_paused: bool,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            connected: false,
            hosting: false,
            endpoint: DEFAULT_ENDPOINT.to_string(),
            room: String::new(),
            username: String::new(),
            tls: false,
            members: Vec::new(),
            file_name: String::new(),
            message: String::new(),
            last_position: 0.0,
            last_paused: true,
        }
    }
}

/// 推送给前端的事件载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyEvent {
    pub kind: String, // connected/disconnected/joined/userJoined/userLeft/fileChanged/chat/state/error
    pub username: String,
    pub message: String,
    pub file_name: String,
    pub position: f64,
    pub paused: bool,
    pub do_seek: bool,
    pub set_by: String,
    pub members: Vec<String>,
}

impl PartyEvent {
    fn simple(kind: &str, message: &str) -> Self {
        Self {
            kind: kind.to_string(),
            username: String::new(),
            message: message.to_string(),
            file_name: String::new(),
            position: 0.0,
            paused: false,
            do_seek: false,
            set_by: String::new(),
            members: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// 运行时：单例 + 会话控制通道
// ---------------------------------------------------------------------------

struct Runtime {
    app: Mutex<Option<AppHandle>>,
    state: Mutex<SessionState>,
    /// 写通道：发送要写到 socket 的 JSON 行。
    writer: Mutex<Option<std_mpsc::Sender<String>>>,
    /// 停止标志：置 true 后读循环退出。
    stop: AtomicBool,
    /// 会话代号：每次连接 +1，避免旧会话事件串到新会话。
    generation: AtomicU64,
}

fn runtime() -> &'static Runtime {
    static RT: OnceLock<Runtime> = OnceLock::new();
    RT.get_or_init(|| Runtime {
        app: Mutex::new(None),
        state: Mutex::new(SessionState::default()),
        writer: Mutex::new(None),
        stop: AtomicBool::new(false),
        generation: AtomicU64::new(0),
    })
}

fn emit(event: PartyEvent) {
    if let Some(app) = runtime().app.lock().unwrap().as_ref() {
        let _ = app.emit("syncplay-event", event);
    }
}

fn patch_state(f: impl FnOnce(&mut SessionState)) {
    let mut s = runtime().state.lock().unwrap();
    f(&mut s);
    let snapshot = s.clone();
    drop(s);
    if let Some(app) = runtime().app.lock().unwrap().as_ref() {
        let _ = app.emit("syncplay-state", snapshot);
    }
}

fn send_line(line: String) -> Result<(), String> {
    let w = runtime().writer.lock().unwrap();
    let tx = w.as_ref().ok_or("未连接到 Syncplay 服务器")?;
    tx.send(line).map_err(|_| "连接已断开".to_string())
}

fn send_json(v: Value) -> Result<(), String> {
    send_line(format!(
        "{}\r\n",
        serde_json::to_string(&v).map_err(|e| e.to_string())?
    ))
}

// ---------------------------------------------------------------------------
// 对外命令
// ---------------------------------------------------------------------------

/// 连接 Syncplay 服务器并加入房间。官方端点自动 STARTTLS。
pub fn connect(
    app: AppHandle,
    endpoint_text: String,
    room: String,
    username: String,
    use_tls: Option<bool>,
) -> Result<SessionState, String> {
    let ep = parse_endpoint(&endpoint_text).ok_or("服务器地址格式应为 host:port")?;
    let tls = use_tls.unwrap_or_else(|| ep.is_official());
    // 断开旧会话
    disconnect();
    *runtime().app.lock().unwrap() = Some(app);
    runtime().stop.store(false, Ordering::SeqCst);
    let gen = runtime().generation.fetch_add(1, Ordering::SeqCst) + 1;

    patch_state(|s| {
        s.connected = false;
        s.endpoint = ep.label();
        s.room = room.clone();
        s.username = username.clone();
        s.tls = tls;
        s.members.clear();
        s.message = "正在连接…".to_string();
    });

    let (tx, rx) = std_mpsc::channel::<String>();
    *runtime().writer.lock().unwrap() = Some(tx);

    std::thread::spawn(move || {
        if let Err(e) = session_loop(ep, room, username, tls, gen, rx) {
            emit(PartyEvent::simple("error", &e));
            patch_state(|s| s.message = e.clone());
        }
    });

    Ok(runtime().state.lock().unwrap().clone())
}

/// 断开连接、作废会话。
pub fn disconnect() -> SessionState {
    runtime().stop.store(true, Ordering::SeqCst);
    runtime().generation.fetch_add(1, Ordering::SeqCst);
    if let Some(app) = runtime().app.lock().unwrap().as_ref() {
        let _ = app.emit(
            "syncplay-event",
            PartyEvent::simple("disconnected", "已断开"),
        );
    }
    patch_state(|s| {
        s.connected = false;
        s.members.clear();
        s.message = "已断开".to_string();
    });
    *runtime().writer.lock().unwrap() = None;
    runtime().state.lock().unwrap().clone()
}

pub fn status() -> SessionState {
    runtime().state.lock().unwrap().clone()
}

/// 声明当前房间播放的文件（媒体地址编码进 file.name）。
pub fn set_file(name: String, duration: f64) -> Result<(), String> {
    send_json(json!({ "Set": { "file": { "name": name, "duration": duration, "size": 0 } } }))
}

/// 上报本地播放状态。do_seek=true 表示显式暂停/拖动（会影响房主）。
pub fn publish(position: f64, paused: bool, do_seek: bool) -> Result<(), String> {
    let mut ack = AckTracker::default();
    // ACK/latency 需要基于最近一次收到的 State；这里用轻量快照（在收包线程里维护），
    // 命令侧只构造基础 State。真正的 ACK 回执在收包线程内即时发。
    let state = build_state(
        position,
        paused,
        do_seek,
        now_ms(),
        0.0,
        ack.take_outgoing(),
        ack.take_latency_calculation(),
    );
    patch_state(|s| {
        s.last_position = position;
        s.last_paused = paused;
    });
    send_json(state)
}

pub fn chat(message: String) -> Result<(), String> {
    let text = message.trim();
    if text.is_empty() {
        return Ok(());
    }
    send_json(json!({ "Chat": text }))
}

pub fn request_list() -> Result<(), String> {
    send_json(json!({ "List": Value::Null }))
}

// ---------------------------------------------------------------------------
// 会话循环：连接 / STARTTLS / 报文收发 / 保活
// ---------------------------------------------------------------------------

fn session_loop(
    ep: Endpoint,
    room: String,
    username: String,
    tls: bool,
    gen: u64,
    rx: std_mpsc::Receiver<String>,
) -> Result<(), String> {
    use std::net::{TcpStream, ToSocketAddrs};

    let addr = format!("{}:{}", ep.host, ep.port);
    let stream = TcpStream::connect_timeout(
        &addr
            .to_socket_addrs()
            .map_err(|e| e.to_string())?
            .next()
            .ok_or("无法解析服务器地址")?,
        CONNECT_TIMEOUT,
    )
    .map_err(|e| format!("连接服务器失败: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_millis(300)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(CONNECT_TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream.set_nodelay(true).ok();

    // STARTTLS：官方端点先明文协商，再升级为 TLS。
    let mut stream = if tls {
        starttls(stream, &ep.host)?
    } else {
        Stream::Plain(stream)
    };

    // Hello：构造握手报文（带 features）。
    let hello = json!({
        "Hello": {
            "username": username,
            "room": { "name": room },
            "version": PROTOCOL_VERSION,
            "features": {
                "sharedPlaylists": false,
                "chat": true,
                "featureList": true,
                "readiness": true,
                "managedRooms": false,
            }
        }
    });
    write_line(&mut stream, &hello.to_string())?;

    let mut reader = BufReaderTls::new(stream);
    let mut ack = AckTracker::default();
    let mut rtt: f64 = 0.0;
    let mut last_ping_sent: Option<Instant> = None;
    let mut last_keepalive = Instant::now();
    let mut hello_done = false;
    let hello_deadline = Instant::now() + HELLO_TIMEOUT;
    let mut buffer = String::new();

    while !runtime().stop.load(Ordering::SeqCst)
        && runtime().generation.load(Ordering::SeqCst) == gen
    {
        // Hello 超时：服务器迟迟不握手则断开（对齐上游 12s 超时）。
        if !hello_done && Instant::now() > hello_deadline {
            return Err("等待服务器 Hello 应答超时".to_string());
        }
        // 写：从通道取待发送行（非阻塞）。
        loop {
            match rx.try_recv() {
                Ok(line) => {
                    let v: Result<Value, _> = serde_json::from_str(line.trim());
                    // ACK 回执在 State 报文里即时补上（对齐上游 ignoringOnTheFly）。
                    let mut is_state = false;
                    let out = if let Ok(mut val) = v {
                        if let Some(state) = val.get_mut("State") {
                            is_state = true;
                            if let Some(ig) = ack.take_outgoing() {
                                state["ignoringOnTheFly"] = ig;
                            }
                            if let Some(lc) = ack.take_latency_calculation() {
                                if let Some(ping) = state.get_mut("ping") {
                                    ping["latencyCalculation"] = json!(lc);
                                }
                            }
                        }
                        serde_json::to_string(&val).unwrap_or(line)
                    } else {
                        line
                    };
                    write_line(reader.get_mut(), &out)?;
                    if is_state {
                        last_ping_sent = Some(Instant::now());
                    }
                }
                Err(std_mpsc::TryRecvError::Empty) => break,
                Err(std_mpsc::TryRecvError::Disconnected) => return Ok(()),
            }
        }

        // 读一行（带超时，超时后继续循环处理保活/写）。
        buffer.clear();
        match reader.read_line(&mut buffer) {
            Ok(0) => return Err("服务器关闭了连接".to_string()),
            Ok(_) => {
                let line = buffer.trim();
                if line.is_empty() {
                    continue;
                }
                let v: Value = match serde_json::from_str(line) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let was_hello = hello_done;
                handle_server_message(&v, &mut ack, &mut rtt, &mut last_ping_sent);
                if !was_hello && v.get("Hello").is_some() {
                    hello_done = true;
                    // Hello 后请求成员列表。
                    let _ = send_json(json!({ "List": Value::Null }));
                }
            }
            Err(ref e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(e) => return Err(format!("读取失败: {e}")),
        }

        // 保活：定期复述当前状态（对齐上游 _sendKeepAlive）。
        if hello_done
            && !runtime().stop.load(Ordering::SeqCst)
            && last_keepalive.elapsed() >= KEEPALIVE_INTERVAL
        {
            last_keepalive = Instant::now();
            let s = runtime().state.lock().unwrap().clone();
            let state = build_state(
                s.last_position,
                s.last_paused,
                false,
                now_ms(),
                rtt,
                None,
                None,
            );
            write_line(reader.get_mut(), &state.to_string())?;
            last_ping_sent = Some(Instant::now());
        }
    }
    Ok(())
}

/// 处理服务器下发的报文。
fn handle_server_message(
    v: &Value,
    ack: &mut AckTracker,
    rtt: &mut f64,
    last_ping_sent: &mut Option<Instant>,
) {
    if let Some(hello) = v.get("Hello") {
        let assigned = hello.get("username").and_then(|x| x.as_str()).unwrap_or("");
        let room = hello
            .get("room")
            .and_then(|x| x.get("name"))
            .and_then(|x| x.as_str())
            .unwrap_or("");
        patch_state(|s| {
            if !assigned.is_empty() {
                s.username = assigned.to_string();
            }
            if !room.is_empty() {
                s.room = room.to_string();
            }
            s.connected = true;
            s.message = "已连接".to_string();
        });
        let mut ev = PartyEvent::simple("joined", "已加入房间");
        ev.username = assigned.to_string();
        emit(ev);
        return;
    }
    if let Some(state) = v.get("State") {
        ack.observe(state);
        // RTT：回显的 latencyCalculation 与最近发出的 clientLatencyCalculation 之差。
        if let Some(sent) = last_ping_sent.take() {
            let measured = sent.elapsed().as_secs_f64();
            *rtt = if *rtt == 0.0 {
                measured
            } else {
                *rtt * RTT_WEIGHT + measured * (1.0 - RTT_WEIGHT)
            };
        }
        let forward_delay = *rtt / 2.0;
        if let Some(ps) = state.get("playstate") {
            let raw = ps.get("position").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let paused = ps.get("paused").and_then(|x| x.as_bool()).unwrap_or(false);
            let do_seek = ps.get("doSeek").and_then(|x| x.as_bool()).unwrap_or(false);
            let set_by = ps.get("setBy").and_then(|x| x.as_str()).unwrap_or("");
            let position = extrapolate_position(raw, paused, forward_delay);
            let mut ev = PartyEvent::simple("state", "远端播放状态");
            ev.position = position;
            ev.paused = paused;
            ev.do_seek = do_seek;
            ev.set_by = set_by.to_string();
            emit(ev);
            patch_state(|s| {
                s.last_position = position;
                s.last_paused = paused;
            });
        }
        return;
    }
    if let Some(list) = v.get("List") {
        // 服务器 List 应答：房间成员用户名列表。
        let members: Vec<String> = list
            .as_object()
            .and_then(|m| {
                m.values()
                    .find_map(|x| x.get("roomUsers").and_then(|r| r.as_array()))
            })
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        if !members.is_empty() {
            patch_state(|s| s.members = members.clone());
            let mut ev = PartyEvent::simple("roster", "成员列表");
            ev.members = members;
            emit(ev);
        }
        return;
    }
    if let Some(set) = v.get("Set").and_then(|x| x.as_object()) {
        // Set.user：成员加入/离开、文件变更。
        for (username, detail) in set {
            let Some(detail) = detail.as_object() else {
                continue;
            };
            if let Some(event) = detail.get("event").and_then(|x| x.as_object()) {
                if let Some(kind) = event.keys().next() {
                    let e = if kind == "joined" {
                        "userJoined"
                    } else {
                        "userLeft"
                    };
                    let mut ev = PartyEvent::simple(e, "成员变更");
                    ev.username = username.clone();
                    emit(ev);
                    patch_state(|s| {
                        if e == "userJoined" && !s.members.contains(username) {
                            s.members.push(username.clone());
                        } else if e == "userLeft" {
                            s.members.retain(|m| m != username);
                        }
                    });
                }
            }
            if let Some(file) = detail.get("file").and_then(|x| x.as_object()) {
                let name = file.get("name").and_then(|x| x.as_str()).unwrap_or("");
                if !name.is_empty() {
                    let mut ev = PartyEvent::simple("fileChanged", "文件变更");
                    ev.file_name = name.to_string();
                    ev.username = username.clone();
                    emit(ev);
                    patch_state(|s| s.file_name = name.to_string());
                }
            }
        }
        return;
    }
    if let Some(chat) = v.get("Chat").and_then(|x| x.as_object()) {
        let message = chat.get("message").and_then(|x| x.as_str()).unwrap_or("");
        if !message.is_empty() {
            let username = chat.get("username").and_then(|x| x.as_str()).unwrap_or("");
            let mut ev = PartyEvent::simple("chat", message);
            ev.username = username.to_string();
            emit(ev);
        }
        return;
    }
    if v.get("Error").is_some() {
        let msg = v
            .get("Error")
            .and_then(|x| x.as_str())
            .unwrap_or("服务器错误");
        emit(PartyEvent::simple("error", msg));
    }
}

// ---------------------------------------------------------------------------
// STARTTLS + 读写适配
// ---------------------------------------------------------------------------

/// 明文协商 STARTTLS，成功后把 TcpStream 升级为 TLS 流。
fn starttls(stream: std::net::TcpStream, host: &str) -> Result<Stream, String> {
    use std::io::{Read, Write};
    let mut plain = stream.try_clone().map_err(|e| e.to_string())?;
    // 发 startTLS 请求。
    plain
        .write_all(b"{\"TLS\":{\"startTLS\":\"send\"}}\r\n")
        .map_err(|e| format!("STARTTLS 请求失败: {e}"))?;
    plain.flush().ok();
    // 读服务器应答（可能夹杂其它行，找 TLS 行）。
    let mut buf = [0u8; 8192];
    let mut text = String::new();
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    while Instant::now() < deadline {
        let n = plain.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("STARTTLS 期间服务器关闭连接".to_string());
        }
        text.push_str(&String::from_utf8_lossy(&buf[..n]));
        if let Some(line) = text.lines().find(|l| l.contains("\"TLS\"")) {
            let v: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
            let verdict = v
                .get("TLS")
                .and_then(|x| x.get("startTLS"))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if verdict == "true" || verdict == "ok" || verdict == "yes" {
                break;
            }
            return Err(format!("服务器拒绝 STARTTLS: {verdict}"));
        }
    }
    if !text.contains("\"TLS\"") {
        return Err("STARTTLS 超时".to_string());
    }

    use rustls::pki_types::ServerName;
    use std::sync::Arc;
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_root_certificates(roots)
        .with_no_client_auth();
    // SNI 用主机名（peer_addr 只是 IP，与证书 CN/SAN 不匹配）。
    let server_name = ServerName::try_from(
        host.trim_start_matches('[')
            .trim_end_matches(']')
            .to_string(),
    )
    .map_err(|_| "服务器地址不是合法 TLS 主机名".to_string())?
    .to_owned();
    let conn =
        rustls::ClientConnection::new(Arc::new(config), server_name).map_err(|e| e.to_string())?;
    // 用同步 rustls::StreamOwned 包装（避免混用 tokio 运行时）。
    let tls = rustls::StreamOwned::new(conn, stream);
    Ok(Stream::Tls(tls))
}

/// 连接流：明文或 TLS。
enum Stream {
    Plain(std::net::TcpStream),
    Tls(rustls::StreamOwned<rustls::ClientConnection, std::net::TcpStream>),
}

impl std::io::Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.read(buf),
            Stream::Tls(s) => s.read(buf),
        }
    }
}
impl std::io::Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.write(buf),
            Stream::Tls(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.flush(),
            Stream::Tls(s) => s.flush(),
        }
    }
}

fn write_line<S: std::io::Write>(stream: &mut S, line: &str) -> Result<(), String> {
    use std::io::Write;
    stream
        .write_all(line.as_bytes())
        .map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())
}

/// 带 BufReader 的行读取器（包装 Stream，支持取回底层流写报文）。
struct BufReaderTls {
    reader: std::io::BufReader<Stream>,
}

impl BufReaderTls {
    fn new(stream: Stream) -> Self {
        Self {
            reader: std::io::BufReader::new(stream),
        }
    }
    fn read_line(&mut self, out: &mut String) -> std::io::Result<usize> {
        use std::io::BufRead;
        self.reader.read_line(out)
    }
    fn get_mut(&mut self) -> &mut Stream {
        self.reader.get_mut()
    }
}

// ---------------------------------------------------------------------------
// 单测（纯逻辑）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_endpoint_basic() {
        let e = parse_endpoint("syncplay.pl:8996").unwrap();
        assert_eq!(e.host, "syncplay.pl");
        assert_eq!(e.port, 8996);
        assert!(e.is_official());
    }
    #[test]
    fn parse_endpoint_ipv6() {
        let e = parse_endpoint("[::1]:8996").unwrap();
        assert_eq!(e.host, "[::1]");
        assert_eq!(e.port, 8996);
    }
    #[test]
    fn parse_endpoint_invalid() {
        assert!(parse_endpoint("").is_none());
        assert!(parse_endpoint("nocolon").is_none());
        assert!(parse_endpoint("host:0").is_none());
        assert!(parse_endpoint("host:99999").is_none());
        assert!(parse_endpoint("[::1").is_none());
    }
    #[test]
    fn endpoint_official_detection() {
        assert!(parse_endpoint("syncplay.pl:8995").unwrap().is_official());
        assert!(!parse_endpoint("127.0.0.1:8996").unwrap().is_official());
    }
    #[test]
    fn ack_outgoing_and_clear() {
        let mut a = AckTracker::default();
        assert!(a.take_outgoing().is_none());
        a.observe(&json!({"ignoringOnTheFly": {"server": 3}}));
        let out = a.take_outgoing().unwrap();
        assert_eq!(out["server"], 3);
        assert!(a.take_outgoing().is_none());
    }
    #[test]
    fn ack_latency_take_once() {
        let mut a = AckTracker::default();
        a.observe(&json!({"ping": {"latencyCalculation": 123.5}}));
        assert_eq!(a.take_latency_calculation(), Some(123.5));
        assert!(a.take_latency_calculation().is_none());
    }
    #[test]
    fn build_state_fields() {
        let s = build_state(
            42.0,
            true,
            false,
            1000.0,
            0.2,
            Some(json!({"server": 1})),
            Some(9.0),
        );
        assert_eq!(s["State"]["playstate"]["position"], 42.0);
        assert_eq!(s["State"]["playstate"]["paused"], true);
        assert!(s["State"]["playstate"].get("doSeek").is_none());
        assert_eq!(s["State"]["ping"]["clientRtt"], 0.2);
        assert_eq!(s["State"]["ping"]["latencyCalculation"], 9.0);
        assert_eq!(s["State"]["ignoringOnTheFly"]["server"], 1);
    }
    #[test]
    fn build_state_doseek() {
        let s = build_state(0.0, false, true, 0.0, 0.0, None, None);
        assert_eq!(s["State"]["playstate"]["doSeek"], true);
        assert!(s["State"].get("ignoringOnTheFly").is_none());
    }
    #[test]
    fn extrapolate() {
        assert_eq!(extrapolate_position(10.0, true, 0.5), 10.0);
        assert_eq!(extrapolate_position(10.0, false, 0.5), 10.5);
    }
    #[test]
    fn media_encode_decode() {
        let enc = encode_media("https://example.com/v.m3u8", "标题", "第1集").unwrap();
        assert!(enc.starts_with(MEDIA_PREFIX));
        let (url, title, ep) = decode_media(&enc).unwrap();
        assert_eq!(url, "https://example.com/v.m3u8");
        assert_eq!(title, "标题");
        assert_eq!(ep, "第1集");
    }
    #[test]
    fn media_decode_reject_foreign() {
        assert!(decode_media("some normal episode name").is_none());
        assert!(encode_media("", "", "").is_none());
    }
    #[test]
    fn media_encode_too_long() {
        let long = "x".repeat(2000);
        assert!(encode_media(&long, "", "").is_none());
    }
}
