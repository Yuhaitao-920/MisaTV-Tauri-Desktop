//! 手机协助电视服务（对齐上游 yagami-hue/MisaTV 1.7.0 `tv_assist_service_io.dart`）。
//!
//! 本机 HTTP 服务绑定 0.0.0.0:19880，手机浏览器在同一可信局域网访问 `/assist/`，
//! 用电视显示的 6 位短码配对，电视本机确认后建立会话，手机可提交限定动作
//! （搜索 / 提交订阅 / 推送播放 / 直播 / EPG / 字幕 / 方向键 / 播控 / 音量）。
//!
//! 协议版本 2，与上游 `tv_assist_contract.dart` 一致：
//! - GET  `/assist/state`          会话状态
//! - POST `/assist/apply`          配对申请（secret 或 shortCode）
//! - POST `/assist/action`         动作（需 X-Misa-Session 令牌）
//! - GET  `/assist/`               手机网页
//!
//! 动作的实际执行通过 Tauri 事件桥交给前端：Rust 收到动作后 emit `tv-assist-action`，
//! 前端执行后调用 `tv_assist_action_result` 命令回传，Rust 侧用 channel 等待（带超时）。
//! 这样订阅导入 / 播放等真正副作用留在已加载 AppState 的前端，避免 Rust 端重复实现业务。

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};
use tiny_http::{Header, Response, Server, StatusCode};

use crate::models::AppState;

/// 协议版本（对齐上游 kTvAssistProtocolVersion）。
pub const PROTOCOL_VERSION: &str = "2";
/// 默认监听端口（对齐上游 defaultPort = 19880）。
pub const DEFAULT_PORT: u16 = 19880;
/// 扫码配对入口有效期（上游 kTvAssistScanTtl = 2 分钟）。
const SCAN_TTL: Duration = Duration::from_secs(120);
/// 空闲会话有效期（上游 kTvAssistIdleTtl = 10 分钟）。
const IDLE_TTL: Duration = Duration::from_secs(600);
/// 会话最长期限（上游 kTvAssistSessionTtl = 30 分钟）。
const SESSION_TTL: Duration = Duration::from_secs(1800);
/// 普通请求体上限（上游 maxBodyBytes = 16KB）。
const MAX_BODY: usize = 16 * 1024;
/// 动作请求体上限（上游 maxActionBodyBytes = 544KB，容纳字幕正文）。
const MAX_ACTION_BODY: usize = 544 * 1024;
/// 最多配对尝试次数（上游 maxPairAttempts = 5）。
const MAX_PAIR_ATTEMPTS: u32 = 5;
/// 动作执行等待前端回传的超时（上游 maxActionTimeout = 8 秒）。
const ACTION_TIMEOUT: Duration = Duration::from_secs(8);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// 会话阶段（对齐上游 TvAssistPhase）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Off,
    WaitingScan,
    WaitingConfirm,
    Connected,
    Ended,
    Expired,
}

impl Phase {
    fn wire(&self) -> &'static str {
        match self {
            Phase::Off => "off",
            Phase::WaitingScan => "waitingScan",
            Phase::WaitingConfirm => "waitingConfirm",
            Phase::Connected => "connected",
            Phase::Ended => "ended",
            Phase::Expired => "expired",
        }
    }
}

/// 拒绝原因（对齐上游 TvAssistRejectReason）。
fn reject_reason(r: &str) -> &'static str {
    match r {
        "unknownAction" => "unknownAction",
        "invalidParams" => "invalidParams",
        "noSession" => "noSession",
        "expired" => "expired",
        "unauthorized" => "unauthorized",
        "waitingConfirm" => "waitingConfirm",
        "busy" => "busy",
        "unsupported" => "unsupported",
        "targetUnavailable" => "targetUnavailable",
        "noPlayer" => "noPlayer",
        _ => "internal",
    }
}

/// 待电视确认的配对申请（对齐上游 _PendingRequest）。
#[derive(Debug, Clone)]
struct PendingRequest {
    request_id: String,
    pending_token: String,
    phone_label: String,
    verify_code: String,
    address_hint: String,
    requested_at: u64,
    expires_at: Instant,
    switch_request: bool,
}

/// 已建立的会话（对齐上游 _Session）。
#[derive(Debug, Clone)]
struct Session {
    session_id: String,
    member_id: String,
    phone_label: String,
    verify_code: String,
    token: String,
    created_at: u64,
    last_activity_at: Instant,
    max_expires_at: Instant,
}

/// 电视端展示的会话状态（对齐上游 TvAssistSessionState，字段 camelCase）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionState {
    pub phase: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub session_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub member_id: String,
    pub tv_name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub short_code: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pairing_url: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub phone_label: String,
    pub created_at_ms: u64,
    pub expires_at_ms: u64,
    pub remaining_ms: u64,
    pub can_control: bool,
    pub awaiting_confirm: bool,
    pub message: String,
    pub has_subscription: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub verify_code: String,
}

/// 待确认申请快照（供桌面端弹窗展示，不含任何凭据）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairRequest {
    pub request_id: String,
    pub phone_label: String,
    pub verify_code: String,
    pub address_hint: String,
    pub requested_at_ms: u64,
    pub switch_request: bool,
}

/// 动作执行请求（emit 给前端的载荷）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ActionCommand {
    request_id: String,
    action: String,
    params: serde_json::Value,
    session_id: String,
}

/// 手机协助服务运行时状态。
struct AssistState {
    phase: Phase,
    session_id: String,
    member_id: String,
    tv_name: String,
    /// 配对长口令（二维码/扫码链接携带）。
    pairing_secret: String,
    /// 6 位短码（手机手动输入）。
    short_code: String,
    entry_created_at: u64,
    entry_expires_at: Option<Instant>,
    pair_attempts: u32,
    pending: Option<PendingRequest>,
    session: Option<Session>,
    ended_reason: String,
    message: String,
    /// 会话内完成的动作回执（request_id -> result），用于去重。
    receipts: HashMap<String, serde_json::Value>,
    /// 等待前端回传的 action channel。
    waiting: HashMap<String, Sender<serde_json::Value>>,
    /// 每个 IP 最近配对失败时间，用于限流。
    ip_pair_failures: HashMap<String, Vec<Instant>>,
}

impl AssistState {
    fn new() -> Self {
        Self {
            phase: Phase::Off,
            session_id: String::new(),
            member_id: String::new(),
            tv_name: "MisaTV 桌面版".to_string(),
            pairing_secret: String::new(),
            short_code: String::new(),
            entry_created_at: 0,
            entry_expires_at: None,
            pair_attempts: 0,
            pending: None,
            session: None,
            ended_reason: String::new(),
            message: String::new(),
            receipts: HashMap::new(),
            waiting: HashMap::new(),
            ip_pair_failures: HashMap::new(),
        }
    }

    fn remaining(&self, expiry: Option<Instant>) -> u64 {
        expiry
            .map(|e| {
                e.checked_duration_since(Instant::now())
                    .unwrap_or_default()
                    .as_millis() as u64
            })
            .unwrap_or(0)
    }

    fn session_expires_at(s: &Session) -> Instant {
        let idle = s.last_activity_at + IDLE_TTL;
        if s.max_expires_at < idle {
            s.max_expires_at
        } else {
            idle
        }
    }

    fn build_state(&self, has_subscription: bool) -> SessionState {
        let mut st = SessionState {
            phase: self.phase.wire().to_string(),
            session_id: String::new(),
            member_id: String::new(),
            tv_name: self.tv_name.clone(),
            short_code: String::new(),
            pairing_url: String::new(),
            phone_label: String::new(),
            created_at_ms: 0,
            expires_at_ms: 0,
            remaining_ms: 0,
            can_control: false,
            awaiting_confirm: false,
            message: self.message.clone(),
            has_subscription,
            verify_code: String::new(),
        };
        match self.phase {
            Phase::WaitingScan => {
                st.session_id = self.session_id.clone();
                st.member_id = self.member_id.clone();
                st.short_code = self.short_code.clone();
                st.pairing_url = self.pairing_url();
                st.created_at_ms = self.entry_created_at;
                st.expires_at_ms = self.entry_expires_at.map(instant_ms).unwrap_or(0);
                st.remaining_ms = self.remaining(self.entry_expires_at);
            }
            Phase::WaitingConfirm => {
                if let Some(p) = &self.pending {
                    st.session_id = self.session_id.clone();
                    st.member_id = self.member_id.clone();
                    st.phone_label = p.phone_label.clone();
                    st.pairing_url = self.pairing_url();
                    st.created_at_ms = p.requested_at;
                    st.expires_at_ms = instant_ms(p.expires_at);
                    st.remaining_ms = self.remaining(Some(p.expires_at));
                    st.awaiting_confirm = true;
                    st.verify_code = p.verify_code.clone();
                    if self.message.is_empty() {
                        st.message = if p.switch_request {
                            "等待电视确认更换手机".into()
                        } else {
                            "等待电视确认".into()
                        };
                    }
                }
            }
            Phase::Connected => {
                if let Some(s) = &self.session {
                    let exp = Self::session_expires_at(s);
                    st.session_id = s.session_id.clone();
                    st.member_id = s.member_id.clone();
                    st.phone_label = s.phone_label.clone();
                    st.pairing_url = self.pairing_url();
                    st.created_at_ms = s.created_at;
                    st.expires_at_ms = instant_ms(exp);
                    st.remaining_ms = self.remaining(Some(exp));
                    st.can_control = true;
                    st.verify_code = s.verify_code.clone();
                    st.message.clear();
                }
            }
            _ => {}
        }
        st
    }

    fn pairing_url(&self) -> String {
        if self.entry_expires_at.is_some() {
            format!("http://{}:{}/assist/", local_ip(), DEFAULT_PORT)
        } else {
            String::new()
        }
    }

    fn new_entry(&mut self, member: &str) {
        self.session_id = format!("sess-{}", random_hex(6));
        self.member_id = member.to_string();
        self.pairing_secret = random_token(24);
        self.short_code = random_digits(6);
        self.entry_created_at = now_ms();
        self.entry_expires_at = Some(Instant::now() + SCAN_TTL);
        self.pair_attempts = 0;
        self.pending = None;
        self.phase = Phase::WaitingScan;
        self.message.clear();
        self.ended_reason.clear();
    }

    fn clear_entry(&mut self) {
        self.pairing_secret.clear();
        self.short_code.clear();
        self.entry_expires_at = None;
        self.pending = None;
    }

    fn end_session(&mut self, reason: &str) {
        self.session = None;
        self.phase = Phase::Ended;
        self.ended_reason = reason.to_string();
        self.message = end_message(reason).to_string();
        self.receipts.clear();
        self.clear_entry();
        // 唤醒所有等待回传的 action，避免前端事件悬空。
        for (_, tx) in self.waiting.drain() {
            let _ = tx.send(json!({
                "ok": false,
                "result": "rejected",
                "reason": "noSession",
                "message": "连接已结束",
            }));
        }
    }
}

fn instant_ms(i: Instant) -> u64 {
    // 用「当前墙上时间 + 距现在的剩余时长」换算，避免 Instant 无 UNIX 基准的问题。
    let remain = i
        .checked_duration_since(Instant::now())
        .unwrap_or_default()
        .as_millis() as u64;
    now_ms() + remain
}

fn end_message(reason: &str) -> &'static str {
    match reason {
        "expired" => "会话已过期，请在手机上重新扫码",
        "endedByTv" | "user" => "连接已在本机结束",
        "rejected" => "已拒绝连接申请",
        "replacedByNewPhone" => "已有新手机接管连接",
        "memberChanged" => "档案已切换，连接已结束",
        "tvExit" => "应用已退出",
        _ => "连接已结束",
    }
}

/// 全局共享：服务开关、状态、AppHandle、HTTP Server 句柄。
struct Runtime {
    state: Mutex<AssistState>,
    app: Mutex<Option<AppHandle>>,
    running: AtomicBool,
    server: Mutex<Option<ServerHandle>>,
}

/// tiny_http Server 不能跨线程持有引用；用一个关闭信号线程配合 accept 超时实现停止。
struct ServerHandle {
    addr: String,
}

static RUNTIME: std::sync::OnceLock<Runtime> = std::sync::OnceLock::new();

fn runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| Runtime {
        state: Mutex::new(AssistState::new()),
        app: Mutex::new(None),
        running: AtomicBool::new(false),
        server: Mutex::new(None),
    })
}

/// 简易随机数（基于系统时间 + 原子自增 + 地址混淆），不引入 rand 依赖。
/// 配对用途的短码/令牌不需要密码学强度，且配合尝试次数限流与短 TTL。
fn next_rand() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering as O};
    static CTR: AtomicU64 = AtomicU64::new(0);
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let c = CTR.fetch_add(1, O::SeqCst);
    let ptr = &CTR as *const _ as u64;
    // xorshift 打散低位相关性。
    let mut x = t ^ c.wrapping_mul(0x9E3779B97F4A7C15) ^ ptr;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    x.wrapping_mul(0x2545F4914F6CDD1D)
}

fn json(v: serde_json::Value) -> String {
    serde_json::to_string(&v).unwrap_or_else(|_| "{}".to_string())
}

/// 从已保存的 AppHandle 读取当前 AppState（供 HTTP 线程判断订阅/成员）。
fn current_app_state() -> Option<AppState> {
    runtime()
        .app
        .lock()
        .ok()
        .and_then(|g| g.as_ref().cloned())
        .and_then(|app| {
            app.try_state::<crate::state::StateStore>()
                .map(|s| s.snapshot())
        })
}

fn random_hex(n: usize) -> String {
    const H: &[u8] = b"0123456789abcdef";
    (0..n)
        .map(|_| H[(next_rand() & 15) as usize] as char)
        .collect()
}

fn random_token(n: usize) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
    (0..n)
        .map(|_| ALPHABET[(next_rand() as usize) % ALPHABET.len()] as char)
        .collect()
}

fn random_digits(n: usize) -> String {
    (0..n)
        .map(|_| char::from(b'0' + (next_rand() % 10) as u8))
        .collect()
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// 本机局域网 IP（不真正发包，只让内核选出口网卡，对齐 download::local_ip）。
pub fn local_ip() -> std::net::IpAddr {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| s.connect("8.8.8.8:80").map(|_| s))
        .ok()
        .and_then(|s| s.local_addr().ok())
        .map(|a| a.ip())
        .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))
}

fn has_subscription(state: &AppState) -> bool {
    !state.sites.is_empty() && state.sites.iter().any(|s| !s.trim().is_empty())
}

/// 启动服务（幂等）：生成新配对入口并绑定 0.0.0.0:19880。
pub fn start(app: AppHandle, state: &AppState) -> Result<SessionState, String> {
    let member = if state.active_viewer_id.trim().is_empty() {
        "viewer-default".to_string()
    } else {
        state.active_viewer_id.trim().to_string()
    };
    {
        let mut st = runtime().state.lock().map_err(|e| e.to_string())?;
        st.new_entry(&member);
        let out = st.build_state(has_subscription(state));
        drop(st);
        *runtime().app.lock().map_err(|e| e.to_string())? = Some(app.clone());
        let _ = app.emit("tv-assist-state", &out);
    }
    if !runtime().running.swap(true, Ordering::SeqCst) {
        let addr = format!("0.0.0.0:{}", DEFAULT_PORT);
        let server = Server::http(addr.as_str()).map_err(|e| format!("无法监听 {addr}: {e}"))?;
        *runtime().server.lock().map_err(|e| e.to_string())? =
            Some(ServerHandle { addr: addr.clone() });
        log::info!("[tv-assist] 手机协助服务已启动 {addr}");
        std::thread::spawn(move || serve_loop(server));
    }
    Ok(runtime()
        .state
        .lock()
        .unwrap()
        .build_state(has_subscription(state)))
}

/// 停止服务：作废凭据/会话，监听线程在下一个请求超时后退出。
pub fn stop(state: &AppState) -> SessionState {
    {
        let mut st = runtime().state.lock().unwrap();
        st.end_session("user");
        st.phase = Phase::Ended;
    }
    runtime().running.store(false, Ordering::SeqCst);
    // tiny_http 无优雅 close；主动连一下本机端口让 accept 循环醒来检查 running 标志。
    if let Some(h) = runtime().server.lock().unwrap().as_ref() {
        let _ = std::net::TcpStream::connect(h.addr.replace("0.0.0.0", "127.0.0.1"));
    }
    let out = runtime()
        .state
        .lock()
        .unwrap()
        .build_state(has_subscription(state));
    if let Some(app) = runtime().app.lock().unwrap().as_ref() {
        let _ = app.emit("tv-assist-state", &out);
    }
    out
}

/// 刷新配对入口（生成新短码；连接中生成换机入口）。
pub fn refresh(state: &AppState) -> SessionState {
    let member = if state.active_viewer_id.trim().is_empty() {
        "viewer-default".to_string()
    } else {
        state.active_viewer_id.trim().to_string()
    };
    let mut st = runtime().state.lock().unwrap();
    if st.phase == Phase::Off {
        return st.build_state(has_subscription(state));
    }
    if st.phase == Phase::Connected {
        st.new_entry(&member);
    } else {
        st.new_entry(&member);
        st.phase = Phase::WaitingScan;
    }
    let out = st.build_state(has_subscription(state));
    drop(st);
    if let Some(app) = runtime().app.lock().unwrap().as_ref() {
        let _ = app.emit("tv-assist-state", &out);
    }
    out
}

/// 查询待确认申请（桌面端弹窗轮询）。
pub fn pending_requests() -> Vec<PairRequest> {
    let st = runtime().state.lock().unwrap();
    st.pending
        .as_ref()
        .map(|p| PairRequest {
            request_id: p.request_id.clone(),
            phone_label: p.phone_label.clone(),
            verify_code: p.verify_code.clone(),
            address_hint: p.address_hint.clone(),
            requested_at_ms: p.requested_at,
            switch_request: p.switch_request,
        })
        .into_iter()
        .collect()
}

/// 批准配对申请（建立会话并发放令牌）。返回 (状态, 可选会话令牌)。
pub fn approve(request_id: &str, app_state: &AppState) -> (SessionState, Option<String>) {
    let token = random_token(32);
    let mut st = runtime().state.lock().unwrap();
    let member = if app_state.active_viewer_id.trim().is_empty() {
        "viewer-default".to_string()
    } else {
        app_state.active_viewer_id.trim().to_string()
    };
    let p = match st.pending.take() {
        Some(p) if p.request_id == request_id => p,
        other => {
            st.pending = other;
            return (st.build_state(has_subscription(app_state)), None);
        }
    };
    if member != st.member_id {
        st.phase = Phase::Ended;
        st.message = end_message("memberChanged").into();
        st.clear_entry();
        let out = st.build_state(has_subscription(app_state));
        return (out, None);
    }
    let now = Instant::now();
    st.session = Some(Session {
        session_id: st.session_id.clone(),
        member_id: member,
        phone_label: p.phone_label.clone(),
        verify_code: p.verify_code.clone(),
        token: token.clone(),
        created_at: now_ms(),
        last_activity_at: now,
        max_expires_at: now + SESSION_TTL,
    });
    st.clear_entry();
    st.phase = Phase::Connected;
    st.message.clear();
    st.receipts.clear();
    let out = st.build_state(has_subscription(app_state));
    drop(st);
    if let Some(app) = runtime().app.lock().unwrap().as_ref() {
        let _ = app.emit("tv-assist-state", &out);
    }
    (out, Some(token))
}

/// 拒绝配对申请。
pub fn reject(request_id: &str, app_state: &AppState) -> SessionState {
    let mut st = runtime().state.lock().unwrap();
    let is_switch = st
        .pending
        .as_ref()
        .map(|p| p.switch_request)
        .unwrap_or(false);
    let matched = st
        .pending
        .as_ref()
        .map(|p| p.request_id == request_id)
        .unwrap_or(false);
    if matched {
        st.pending = None;
        if st.phase == Phase::Connected {
            st.message.clear();
        } else {
            st.clear_entry();
            st.phase = Phase::Ended;
            st.message = end_message("rejected").into();
        }
    }
    let _ = is_switch;
    let out = st.build_state(has_subscription(app_state));
    drop(st);
    if let Some(app) = runtime().app.lock().unwrap().as_ref() {
        let _ = app.emit("tv-assist-state", &out);
    }
    out
}

/// 查询状态（桌面端）。
pub fn state(app_state: &AppState) -> SessionState {
    tick();
    runtime()
        .state
        .lock()
        .unwrap()
        .build_state(has_subscription(app_state))
}

/// 前端执行动作后回传结果：唤醒等待中的 HTTP 请求。
pub fn action_result(request_id: String, result: serde_json::Value) {
    let mut st = runtime().state.lock().unwrap();
    if let Some(tx) = st.waiting.remove(&request_id) {
        let _ = tx.send(result.clone());
    }
    // 记录回执用于去重（保留最近 32 条）。
    if st.receipts.len() > 32 {
        if let Some(k) = st.receipts.keys().next().cloned() {
            st.receipts.remove(&k);
        }
    }
    st.receipts.insert(request_id, result);
}

/// 定时检查过期（桌面端轮询时调用）。
fn tick() {
    let mut st = runtime().state.lock().unwrap();
    let reason = {
        let e = st.entry_expires_at;
        let s = st.session.clone();
        if (st.phase == Phase::WaitingScan || st.phase == Phase::WaitingConfirm)
            && e.map(|x| x <= Instant::now()).unwrap_or(false)
        {
            Some("expired")
        } else if st.phase == Phase::Connected
            && s.as_ref()
                .map(|x| AssistState::session_expired(x))
                .unwrap_or(false)
        {
            Some("expired")
        } else {
            None
        }
    };
    if let Some(r) = reason {
        st.end_session(r);
    }
}

impl AssistState {
    fn session_expired(s: &Session) -> bool {
        let exp = Self::session_expires_at(s);
        exp <= Instant::now()
    }
}

// ---------------- HTTP 服务 ----------------

fn serve_loop(server: Server) {
    for mut request in server.incoming_requests() {
        if !runtime().running.load(Ordering::SeqCst) {
            let _ = request.respond(plain(503, "stopped"));
            continue;
        }
        let url = request.url().to_string();
        let method = format!("{:?}", request.method());
        let remote_ip = request
            .remote_addr()
            .map(|a| a.ip().to_string())
            .unwrap_or_default();
        let headers: HashMap<String, String> = request
            .headers()
            .iter()
            .map(|h| {
                (
                    h.field.as_str().as_str().to_ascii_lowercase(),
                    h.value.as_str().to_string(),
                )
            })
            .collect();
        let path = url.split('?').next().unwrap_or("/").to_string();
        let body = read_body(&mut request);
        let resp = route(&path, &method, &remote_ip, &headers, &body);
        let _ = request.respond(resp);
    }
    log::info!("[tv-assist] 手机协助服务已停止");
}

/// 读取请求体（限制大小）。
fn read_body(request: &mut tiny_http::Request) -> Vec<u8> {
    let mut buf = Vec::new();
    use std::io::Read;
    let mut limited = request.as_reader().take((MAX_ACTION_BODY + 1) as u64);
    let _ = limited.read_to_end(&mut buf);
    buf
}

fn json_response(status: u16, value: serde_json::Value) -> Response<Cursor<Vec<u8>>> {
    Response::from_data(json(value).into_bytes())
        .with_status_code(StatusCode(status))
        .with_header(
            Header::from_bytes(
                &b"Content-Type"[..],
                &b"application/json; charset=utf-8"[..],
            )
            .unwrap(),
        )
        .with_header(Header::from_bytes(&b"Cache-Control"[..], &b"no-store"[..]).unwrap())
}

fn plain(status: u16, text: &str) -> Response<Cursor<Vec<u8>>> {
    Response::from_string(text).with_status_code(StatusCode(status))
}

/// 处理单个路由，返回 HTTP 响应。
fn route(
    path: &str,
    method: &str,
    remote_ip: &str,
    headers: &HashMap<String, String>,
    body: &[u8],
) -> Response<Cursor<Vec<u8>>> {
    // 只放行局域网/本机来源（对齐上游 _isAllowedRemote）。
    if !allowed_remote(remote_ip) {
        return plain(403, "forbidden");
    }
    match path {
        "/assist" => {
            if method != "GET" {
                return plain(405, "methodNotAllowed");
            }
            Response::from_string("")
                .with_status_code(StatusCode(308))
                .with_header(Header::from_bytes(&b"Location"[..], &b"/assist/"[..]).unwrap())
        }
        "/assist/" | "/assist/index.html" => {
            if method != "GET" {
                return plain(405, "methodNotAllowed");
            }
            Response::from_data(MOBILE_PAGE.as_bytes().to_vec()).with_header(
                Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap(),
            )
        }
        "/assist/state" => {
            if method != "GET" {
                return plain(405, "methodNotAllowed");
            }
            tick();
            let app_state = runtime().state.lock().unwrap();
            // 手机带令牌时返回较完整状态；否则为公开状态。
            let has_sub = current_app_state()
                .map(|s| has_subscription(&s))
                .unwrap_or(false);
            let mut st = app_state.build_state(has_sub);
            // 手机端需要知道自己的 verify_code 与 session_id，但不得泄露 pairing secret。
            let token = headers.get("x-misa-session").cloned().unwrap_or_default();
            let pending_token = headers.get("x-misa-pending").cloned().unwrap_or_default();
            if !token.is_empty() {
                if let Some(s) = &app_state.session {
                    if constant_time_eq(&token, &s.token) {
                        st.can_control = true;
                    }
                }
            }
            if st.awaiting_confirm && !pending_token.is_empty() {
                if let Some(p) = &app_state.pending {
                    if constant_time_eq(&pending_token, &p.pending_token) {
                        st.verify_code = p.verify_code.clone();
                    }
                }
            }
            drop(app_state);
            json_response(200, serde_json::to_value(st).unwrap_or(json!({})))
        }
        "/assist/apply" => {
            if method != "POST" {
                return plain(405, "methodNotAllowed");
            }
            if !origin_allowed(headers) {
                return plain(403, "forbiddenOrigin");
            }
            handle_apply(body, remote_ip)
        }
        "/assist/action" => {
            if method != "POST" {
                return plain(405, "methodNotAllowed");
            }
            if !origin_allowed(headers) {
                return plain(403, "forbiddenOrigin");
            }
            handle_action(body, headers)
        }
        _ => plain(404, "notFound"),
    }
}

fn allowed_remote(ip: &str) -> bool {
    if ip.is_empty() {
        return true;
    }
    if ip == "127.0.0.1" || ip == "::1" {
        return true;
    }
    if let Ok(addr) = ip.parse::<std::net::Ipv4Addr>() {
        // 只允许 RFC1918 私有网段 + 链路本地。
        let o = addr.octets();
        return o[0] == 10
            || (o[0] == 172 && (16..=31).contains(&o[1]))
            || (o[0] == 192 && o[1] == 168)
            || (o[0] == 169 && o[1] == 254);
    }
    false
}

fn origin_allowed(headers: &HashMap<String, String>) -> bool {
    // 允许无 Origin（手机浏览器直连表单）或与本机同源。
    let Some(origin) = headers.get("origin") else {
        return true;
    };
    if origin.is_empty() || origin == "null" {
        return true;
    }
    let host_ok = headers
        .get("host")
        .map(|h| origin.contains(h.as_str()))
        .unwrap_or(false);
    host_ok || origin.starts_with("http://localhost") || origin.starts_with("http://127.0.0.1")
}

fn response_rejected(request_id: &str, reason: &str, message: &str) -> serde_json::Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "requestId": request_id,
        "ok": false,
        "result": "rejected",
        "reason": reject_reason(reason),
        "message": message,
        "retryable": reason == "busy",
    })
}

fn parse_body(body: &[u8], max: usize) -> Option<serde_json::Value> {
    if body.len() > max {
        return None;
    }
    serde_json::from_slice::<serde_json::Value>(body).ok()
}

fn handle_apply(body: &[u8], remote_ip: &str) -> Response<Cursor<Vec<u8>>> {
    let v = match parse_body(body, MAX_BODY) {
        Some(v) => v,
        None => return json_response(413, response_rejected("", "invalidParams", "请求内容过大")),
    };
    let request_id = v
        .get("requestId")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let proto = v
        .get("protocolVersion")
        .and_then(|x| x.as_str())
        .unwrap_or("");
    if proto != PROTOCOL_VERSION {
        return json_response(
            200,
            response_rejected(&request_id, "unsupported", "协议版本不受支持"),
        );
    }
    let app_state = current_app_state().unwrap_or_default();
    let mut st = runtime().state.lock().unwrap();

    // IP 配对失败限流（最近 1 分钟最多 10 次）。用独立作用域，避免可变借用跨越后续字段访问。
    let now = Instant::now();
    let rate_limited = {
        let failures = st
            .ip_pair_failures
            .entry(remote_ip.to_string())
            .or_default();
        failures.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
        failures.len() >= 10
    };
    if rate_limited {
        return json_response(
            200,
            response_rejected(&request_id, "busy", "尝试次数过多，请稍后再试"),
        );
    }
    if st.pending.is_some() {
        return json_response(
            200,
            response_rejected(&request_id, "busy", "已有待电视确认的申请，请稍候"),
        );
    }
    let entry_active = st.entry_expires_at.map(|e| e > now).unwrap_or(false)
        && !st.pairing_secret.is_empty()
        && !st.short_code.is_empty();
    if !entry_active {
        let reason = if st.phase == Phase::Expired {
            "expired"
        } else {
            "unauthorized"
        };
        let msg = if st.phase == Phase::Expired {
            "配对码已过期，请在电视上刷新"
        } else {
            "配对码已失效，请在电视上刷新"
        };
        return json_response(200, response_rejected(&request_id, reason, msg));
    }
    let secret = v.get("secret").and_then(|x| x.as_str()).unwrap_or("");
    let short_code = v.get("shortCode").and_then(|x| x.as_str()).unwrap_or("");
    let secret_ok = !secret.is_empty() && constant_time_eq(secret, &st.pairing_secret);
    let code_ok = !short_code.is_empty() && constant_time_eq(short_code, &st.short_code);
    if !secret_ok && !code_ok {
        st.pair_attempts += 1;
        st.ip_pair_failures
            .entry(remote_ip.to_string())
            .or_default()
            .push(now);
        let exhausted = st.pair_attempts >= MAX_PAIR_ATTEMPTS;
        if exhausted {
            st.clear_entry();
            st.phase = Phase::Expired;
            st.message = "尝试次数过多，请在电视上刷新配对码".into();
        }
        return json_response(
            200,
            response_rejected(
                &request_id,
                "unauthorized",
                if exhausted {
                    "尝试次数过多，请在电视上刷新配对码"
                } else {
                    "配对码或短码不正确"
                },
            ),
        );
    }
    let phone_label = sanitize_label(
        v.get("phoneLabel").and_then(|x| x.as_str()).unwrap_or(""),
        "手机浏览器",
    );
    let is_switch = st.phase == Phase::Connected && st.session.is_some();
    let pending = PendingRequest {
        request_id: format!("req-{}", random_hex(8)),
        pending_token: random_token(24),
        phone_label: phone_label.clone(),
        verify_code: random_digits(6),
        address_hint: mask_ip(remote_ip),
        requested_at: now_ms(),
        expires_at: st.entry_expires_at.unwrap(),
        switch_request: is_switch,
    };
    let out =
        serde_json::to_value(st.build_state(has_subscription(&app_state))).unwrap_or(json!({}));
    st.pending = Some(pending.clone());
    st.phase = Phase::WaitingConfirm;
    st.pairing_secret.clear();
    st.short_code.clear();
    st.pair_attempts = 0;
    st.message.clear();
    drop(st);
    // 通知桌面：有待确认申请。
    if let Some(app) = runtime().app.lock().unwrap().as_ref() {
        let _ = app.emit(
            "tv-assist-pending",
            &PairRequest {
                request_id: pending.request_id.clone(),
                phone_label: pending.phone_label.clone(),
                verify_code: pending.verify_code.clone(),
                address_hint: pending.address_hint.clone(),
                requested_at_ms: pending.requested_at,
                switch_request: pending.switch_request,
            },
        );
        let _ = app.emit("tv-assist-state", &out);
    }
    json_response(
        200,
        json!({
            "protocolVersion": PROTOCOL_VERSION,
            "requestId": request_id,
            "ok": true,
            "result": "pending",
            "state": out,
            "payload": {
                "pendingToken": pending.pending_token,
                "verifyCode": pending.verify_code,
                "phoneLabel": pending.phone_label,
            },
            "message": "等待电视确认",
        }),
    )
}

fn handle_action(body: &[u8], headers: &HashMap<String, String>) -> Response<Cursor<Vec<u8>>> {
    let v = match parse_body(body, MAX_ACTION_BODY) {
        Some(v) => v,
        None => return json_response(413, response_rejected("", "invalidParams", "请求内容过大")),
    };
    let request_id = v
        .get("requestId")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let action = v
        .get("action")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let token = headers.get("x-misa-session").cloned().unwrap_or_default();
    if token.is_empty() {
        return json_response(
            200,
            response_rejected(&request_id, "unauthorized", "电视尚未确认连接或连接已结束"),
        );
    }
    // 校验会话令牌与有效性。
    {
        let mut st = runtime().state.lock().unwrap();
        let valid = st
            .session
            .as_ref()
            .map(|s| constant_time_eq(&token, &s.token))
            .unwrap_or(false);
        if !valid {
            return json_response(
                200,
                response_rejected(&request_id, "unauthorized", "连接已失效，请重新扫码"),
            );
        }
        if st.phase != Phase::Connected {
            return json_response(
                200,
                response_rejected(&request_id, "noSession", "连接尚未建立"),
            );
        }
        // 已执行过的请求直接回传去重结果。
        if let Some(receipt) = st.receipts.get(&request_id) {
            return json_response(200, receipt.clone());
        }
        // 更新活动时间。
        if let Some(s) = st.session.as_mut() {
            s.last_activity_at = Instant::now();
        }
    }
    // 未知动作不执行（对齐上游 tryFromWire 返回 null）。
    if !KNOWN_ACTIONS.contains(&action.as_str()) {
        return json_response(
            200,
            response_rejected(&request_id, "unknownAction", "电视不支持这个操作"),
        );
    }
    // 通过事件桥交给前端执行，并等待结果。
    let (tx, rx) = mpsc::channel::<serde_json::Value>();
    {
        let mut st = runtime().state.lock().unwrap();
        st.waiting.insert(request_id.clone(), tx);
    }
    let cmd = ActionCommand {
        request_id: request_id.clone(),
        action: action.clone(),
        params: v.get("params").cloned().unwrap_or(json!({})),
        session_id: "".to_string(),
    };
    let emitted = {
        let app = runtime().app.lock().unwrap();
        app.as_ref()
            .map(|a| a.emit("tv-assist-action", &cmd).is_ok())
            .unwrap_or(false)
    };
    if !emitted {
        let mut st = runtime().state.lock().unwrap();
        st.waiting.remove(&request_id);
        return json_response(
            200,
            response_rejected(
                &request_id,
                "targetUnavailable",
                "电视当前页面不接受这个操作",
            ),
        );
    }
    let result = rx
        .recv_timeout(ACTION_TIMEOUT)
        .unwrap_or_else(|_| response_rejected(&request_id, "busy", "电视处理超时，请稍后重试"));
    {
        let mut st = runtime().state.lock().unwrap();
        st.waiting.remove(&request_id);
        if st.receipts.len() > 32 {
            if let Some(k) = st.receipts.keys().next().cloned() {
                st.receipts.remove(&k);
            }
        }
        st.receipts.insert(request_id.clone(), result.clone());
    }
    json_response(200, result)
}

const KNOWN_ACTIONS: &[&str] = &[
    "submitImport",
    "search",
    "direction",
    "confirm",
    "back",
    "pause",
    "resume",
    "volumeUp",
    "volumeDown",
    "previousEpisode",
    "nextEpisode",
    "submitLive",
    "submitEpg",
    "submitSubtitle",
    "pushPlayback",
];

fn sanitize_label(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw.chars().take(24).filter(|c| !c.is_control()).collect();
    if cleaned.trim().is_empty() {
        fallback.to_string()
    } else {
        cleaned
    }
}

fn mask_ip(ip: &str) -> String {
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() == 4 {
        format!("{}.{}.***.***", parts[0], parts[1])
    } else {
        "局域网".to_string()
    }
}

// ---------------- 手机网页（内联单文件，功能完整）----------------

const MOBILE_PAGE: &str = r#"<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>MisaTV 手机协助</title>
<style>
:root{--bg:#0f1115;--card:#1a1d24;--fg:#e8eaed;--sub:#9aa0a6;--pri:#4f8cff;--ok:#34c759;--err:#ff453a}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 system-ui,-apple-system,"Segoe UI",sans-serif;padding:16px;max-width:520px;margin:auto}
h1{font-size:19px;margin:4px 0 16px}h2{font-size:15px;margin:0 0 8px;color:var(--sub)}
.card{background:var(--card);border-radius:14px;padding:16px;margin-bottom:12px}
input,select,button{font:inherit}input,select{width:100%;background:#0b0d11;color:var(--fg);border:1px solid #333844;border-radius:9px;padding:10px 12px;margin:6px 0}
button{background:var(--pri);color:#fff;border:0;border-radius:9px;padding:10px 14px;cursor:pointer;font-weight:600}
button.ghost{background:#2a2f3a}button:disabled{opacity:.5;cursor:not-allowed}
.row{display:flex;gap:8px;align-items:center}.pill{display:inline-block;padding:3px 10px;border-radius:99px;background:#2a2f3a;font-size:12px;color:var(--sub)}
.pill.on{background:#1e3a2a;color:var(--ok)}.pill.wait{background:#3a331e;color:#ffd60a}
.code{font-size:30px;font-weight:700;letter-spacing:8px;text-align:center;margin:10px 0;font-variant-numeric:tabular-nums}
.hint{color:var(--sub);font-size:13px;margin:8px 0}.err{color:var(--err);font-size:13px;min-height:18px}
.status{color:var(--sub);font-size:13px;min-height:18px;margin-top:6px}
.dpad{display:grid;grid-template-columns:repeat(3,60px);grid-template-rows:repeat(2,44px);gap:6px;justify-content:center;margin:8px auto}
.dpad button{padding:0}.remote{display:grid;grid-template-columns:repeat(3,1fr);gap:6px;margin-top:8px}
.tools details{margin:6px 0}.tools summary{cursor:pointer;padding:8px 0;color:var(--sub)}
.result{max-height:200px;overflow:auto}.result div{padding:8px;border-bottom:1px solid #2a2f3a;cursor:pointer}
.hide{display:none}.stage{margin-top:10px}
</style></head><body>
<h1>MisaTV 手机协助 <span id="pill" class="pill">连接中…</span></h1>
<div id="global-hint" class="hint">请用电视上显示的短码配对；本页面不展示电视的订阅、历史与路径。</div>

<div id="stage-manual" class="stage card hide">
  <h2>输入配对码</h2>
  <input id="short-code" maxlength="6" placeholder="电视上显示的 6 位短码" inputmode="numeric" autocomplete="off">
  <div class="err" id="manual-error"></div>
  <button id="btn-apply">连接电视</button>
</div>

<div id="stage-waiting" class="stage card hide">
  <h2>等待电视确认</h2>
  <p class="hint">请核对电视上显示的确认码：</p>
  <div class="code" id="verify-code">——</div>
  <button id="btn-retry" class="ghost">重新输入短码</button>
</div>

<div id="stage-ended" class="stage card hide">
  <h2 id="ended-text">连接已结束</h2>
  <button id="btn-reconnect">重新连接</button>
</div>

<div id="stage-connected" class="stage hide">
  <div class="card"><span id="tv-info">已连接</span> <span id="remaining" class="pill">30:00</span></div>
  <div class="card"><h2>搜索</h2><div class="row"><input id="search-input" placeholder="输入片名"><button id="btn-search">搜索</button></div><div id="search-status" class="status"></div><div id="search-result" class="result"></div></div>
  <div class="card"><h2>遥控器</h2>
    <div class="dpad">
      <button data-dir="up" style="grid-column:2">▲</button>
      <button data-dir="left">◀</button><button data-act="confirm">OK</button><button data-dir="right">▶</button>
      <button data-dir="down" style="grid-column:2">▼</button>
    </div>
    <div class="remote">
      <button data-act="back">返回</button><button data-act="pause" id="btn-playpause">暂停</button><button data-act="resume">继续</button>
      <button data-act="previousEpisode">上一集</button><button data-act="nextEpisode">下一集</button>
      <button data-act="volumeDown">音量−</button><button data-act="volumeUp">音量+</button>
    </div>
    <div id="remote-status" class="status"></div>
  </div>
  <div class="tools card">
    <details><summary>提交订阅地址</summary><input id="import-url" placeholder="https://…"><button id="btn-import">发送给电视确认</button><div id="import-status" class="status"></div></details>
    <details><summary>推送播放地址</summary><input id="push-url" placeholder="https://…（视频直链或 m3u8）"><input id="push-title" placeholder="片名（可选）"><button id="btn-push">推送到电视（需确认）</button><div id="push-status" class="status"></div></details>
    <details><summary>提交直播源</summary><input id="live-url" placeholder="m3u8 地址"><input id="live-name" placeholder="频道名（可选）"><button id="btn-live">发送给电视预览</button><div id="live-status" class="status"></div></details>
    <details><summary>提交 EPG</summary><input id="epg-url" placeholder="XML 地址"><button id="btn-epg">发送给电视预览</button><div id="epg-status" class="status"></div></details>
  </div>
</div>

<script>
(()=>{'use strict';
const P='2', $=id=>document.getElementById(id);
const S={phase:'',token:'',pending:'',verify:'',remaining:0};
const stages={manual:$('stage-manual'),waiting:$('stage-waiting'),ended:$('stage-ended'),connected:$('stage-connected')};
function show(name){Object.entries(stages).forEach(([k,e])=>e.classList.toggle('hide',k!==name));}
function pill(t,c){const e=$('pill');e.textContent=t;e.className='pill'+(c?' '+c:'');}
function rid(){return 'r-'+Date.now().toString(36)+'-'+Math.random().toString(36).slice(2,8);}
async function api(path,body,method){
  const h={'Accept':'application/json'};
  if(S.token)h['X-Misa-Session']=S.token;else if(S.pending)h['X-Misa-Pending']=S.pending;
  const opt={method:method||(body?'POST':'GET'),cache:'no-store',headers:h};
  if(body){h['Content-Type']='application/json';opt.body=JSON.stringify(body);}
  const r=await fetch(path,opt);let d={};try{d=await r.json();}catch(e){}
  if(d.protocolVersion&&d.protocolVersion!==P){pill('版本过期','err');throw new Error('页面版本过期，请刷新');}
  if(d.state)applyState(d.state);
  if(d.payload){if(d.payload.pendingToken)S.pending=d.payload.pendingToken;if(d.payload.verifyCode)S.verify=d.payload.verifyCode;}
  if(typeof d.sessionToken==='string')S.token=d.sessionToken;
  return d;
}
function applyState(st){
  S.phase=st.phase||'';S.remaining=st.remainingMs||0;
  if(st.verifyCode)S.verify=st.verifyCode;
  if(st.phoneLabel)$('tv-info').textContent='已连接 · '+st.phoneLabel;
  if(st.canControl){pill('已连接','on');show('connected');}
  else if(st.phase==='waitingConfirm'){pill('待确认','wait');$('verify-code').textContent=S.verify||'——';show('waiting');}
  else if(st.phase==='waitingScan'||st.phase==='off'){pill('待配对');show('manual');}
  else if(st.phase==='ended'||st.phase==='expired'){pill('已结束');$('ended-text').textContent=st.message||'连接已结束';show('ended');}
}
async function poll(){try{const st=await api('state');applyState(st);}catch(e){}}
async function action(name,params,statusEl){
  if(!S.token){if(statusEl)statusEl.textContent='尚未连接';return null;}
  const d=await api('action',{protocolVersion:P,requestId:rid(),sessionId:'',action:name,params:params||{},clientTimeMs:Date.now()});
  if(statusEl)statusEl.textContent=d.ok===false?(d.message||'操作未执行'):(d.message||'已发送');
  return d;
}
$('btn-apply').onclick=async()=>{
  const code=$('short-code').value.trim();$('manual-error').textContent='';
  if(!code){$('manual-error').textContent='请输入短码';return;}
  const d=await api('apply',{protocolVersion:P,requestId:rid(),sessionId:'',secret:'',shortCode:code,phoneLabel:'手机浏览器',clientTimeMs:Date.now()});
  if(d.ok===false){$('manual-error').textContent=d.message||'配对失败';}
};
$('btn-retry').onclick=()=>{S.pending='';show('manual');};
$('btn-reconnect').onclick=()=>{S.token='';S.pending='';show('manual');};
$('btn-search').onclick=async()=>{
  const q=$('search-input').value.trim();if(!q)return;
  $('search-status').textContent='搜索中…';
  const d=await action('search',{query:q},$('search-status'));
  const box=$('search-result');box.innerHTML='';
  const items=(d&&(d.results||d.payload&&d.payload.results))||[];
  if(!items.length){box.innerHTML='<div class="hint">没有结果或电视当前不接受搜索</div>';return;}
  items.forEach(v=>{const row=document.createElement('div');row.textContent=v.name||v.title||String(v);row.onclick=()=>action('pushPlayback',{url:v.url||'',title:v.name||v.title||''},$('search-status'));box.appendChild(row);});
};
document.querySelectorAll('[data-dir]').forEach(b=>b.onclick=()=>action('direction',{direction:b.dataset.dir},$('remote-status')));
document.querySelectorAll('[data-act]').forEach(b=>b.onclick=()=>{
  const a=b.dataset.act;
  if(a==='pause')$('btn-playpause').textContent='继续';
  if(a==='resume')$('btn-playpause').textContent='暂停';
  action(a,{},$('remote-status'));
});
$('btn-import').onclick=()=>action('submitImport',{url:$('import-url').value.trim()},$('import-status'));
$('btn-push').onclick=()=>action('pushPlayback',{url:$('push-url').value.trim(),title:$('push-title').value.trim()},$('push-status'));
$('btn-live').onclick=()=>action('submitLive',{url:$('live-url').value.trim(),name:$('live-name').value.trim()},$('live-status'));
$('btn-epg').onclick=()=>action('submitEpg',{url:$('epg-url').value.trim()},$('epg-status'));
setInterval(()=>{
  if(S.phase==='connected'&&S.remaining>0){S.remaining=Math.max(0,S.remaining-1000);const m=Math.floor(S.remaining/60000),s=Math.floor(S.remaining%60000/1000);$('remaining').textContent=m+':'+String(s).padStart(2,'0');}
},1000);
setInterval(poll,3000);
poll();
})();
</script></body></html>"#;
