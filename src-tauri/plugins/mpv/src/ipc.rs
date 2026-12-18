//! 桌面端 mpv JSON IPC 客户端。
//!
//! Windows 上 mpv `--input-ipc-server=\\.\pipe\<name>` 建立命名管道，
//! 本模块用 interprocess 连接它，通过 JSON 命令控制播放、查询属性。
//! 命令契约与 Android libmpv 插件完全一致，前端 `api.ts` 无需改动。

use std::{
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    time::{Duration, Instant},
};

use serde_json::{json, Value};

use crate::{Error, Result};

#[cfg(windows)]
use interprocess::{
    os::windows::named_pipe::{pipe_mode, DuplexPipeStream},
    TryClone,
};

static REQ_ID: AtomicU64 = AtomicU64::new(1);
/// 每次新建 mpv 会话都换一条管道：旧会话被 kill 后命名管道可能短暂残留，
/// 复用 `pid` 当管道名会让新 mpv 连到旧进程，画面黑屏且进度永远 0:00。
static SESSION_SEQ: AtomicU64 = AtomicU64::new(1);

/// IPC 单条命令的硬超时。
///
/// 关键（2026-12-18 卡死复盘）：旧实现在**当前线程**用 `read_line()` 阻塞读，
/// 循环顶部的 deadline 检查只有在读到一行后才会再次执行；mpv 加载失效
/// `/chunk` 流卡住时不回任何字节，`read_line()` 永久阻塞，6 秒超时形同虚设。
/// 更糟的是此时 `command()` 持有 `session` 的 Mutex，前端看门狗换源调用的
/// `destroy()` 也要拿同一把锁 → 整个播放器死锁，只能强杀进程。
///
/// `interprocess` 2.2.2 的命名管道没有 `set_read_timeout`，因此改为：
/// 读端在**独立线程**持续阻塞读并把 JSON 推入 channel，命令线程用
/// `recv_timeout` 等待——即使 mpv 永不响应，也必然在超时后返回并释放锁。
const IPC_TIMEOUT: Duration = Duration::from_secs(4);

#[cfg(windows)]
type IpWriter = DuplexPipeStream<pipe_mode::Bytes>;
#[cfg(not(windows))]
type IpWriter = std::os::unix::net::UnixStream;

/// 交给写线程的一项任务：写入一行 JSON，并把结果回送给 command()。
struct WriteJob {
    id: u64,
    line: String,
    ack: mpsc::Sender<std::io::Result<()>>,
}

/// 一条已建立的 mpv IPC 会话。
pub struct MpvSession {
    #[allow(dead_code)]
    child: Child,
    pipe_name: String,
    /// 写端在独立线程：command() 把整行交给它，并用 recv_timeout 等写结果。
    /// 这样 write_all 即使因 mpv 不读管道而阻塞，command() 也会在 4s 内超时返回，
    /// 不会再出现「读有超时、写无超时」的半吊子保护。
    writer_tx: mpsc::Sender<WriteJob>,
    /// reader 线程把所有解析好的 JSON 消息推到这里；command 按 request_id 匹配。
    rx: Receiver<Value>,
}

impl MpvSession {
    /// 启动 mpv 并等待命名管道可用，然后连接。
    pub fn start(
        mpv_exe: &PathBuf,
        url: &str,
        headers: &std::collections::HashMap<String, String>,
        wid: Option<isize>,
    ) -> Result<Self> {
        let session_no = SESSION_SEQ.fetch_add(1, Ordering::Relaxed);
        let pipe_name = format!(r"\\.\pipe\misatv_mpv_{}_{}", std::process::id(), session_no);
        let pipe_arg = format!("--input-ipc-server={}", pipe_name);
        log::info!("[Mpv] 新建会话 IPC={}", pipe_name);

        // 【v2.21 深度诊断】让 mpv 自己把详细日志落盘。IPC 通道若整体停摆，
        // 这是唯一还能看到 mpv 内部（demux/VO/IPC 读线程）状态的证据源。
        // 落在 app 的 logs/ 目录（mpv.exe 在 data/mpv/ 下，logs 与 mpv 同级），
        // 这样用户「导出运行日志」时会一并带出。
        let mpv_dir = mpv_exe
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        let logs_dir = mpv_dir
            .parent()
            .map(|d| d.join("logs"))
            .unwrap_or_else(|| mpv_dir.to_path_buf());
        let _ = std::fs::create_dir_all(&logs_dir);
        let mpv_log = logs_dir.join(format!(
            "mpv-diag-{}-{}.log",
            std::process::id(),
            session_no
        ));
        log::info!("[Mpv] 诊断日志 -> {}", mpv_log.display());

        // 对齐 Kotlin 桌面版已验证的 mpv 参数：禁用外部配置 / 关 ytdl / 保留窗口 / 赤道参数用等号。
        let mut cmd = Command::new(mpv_exe);
        cmd.arg("--no-config")
            .arg("--ytdl=no")
            .arg("--keep-open=yes")
            .arg("--force-window=yes")
            .arg("--idle=yes")
            .arg("--msg-level=all=info")
            .arg(format!("--log-file={}", mpv_log.display()))
            .arg(&pipe_arg);

        // Windows 桌面端：把 mpv 画面嵌进 Tauri 主窗口（Win32 HWND），
        // 再由 desktop.rs 把 mpv 子窗口压到 WebView2 之下，UI 与画面同窗显示。
        if let Some(hwnd) = wid {
            cmd.arg(format!("--wid={}", hwnd));
        }

        if !headers.is_empty() {
            let hs = headers
                .iter()
                .map(|(k, v)| format!("{}: {}", k, v))
                .collect::<Vec<_>>()
                .join(", ");
            cmd.arg(format!("--http-header-fields={}", hs));
            if let Some(ua) = headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("User-Agent"))
            {
                cmd.arg(format!("--user-agent={}", ua.1));
            }
            if let Some(rf) = headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("Referer"))
            {
                cmd.arg(format!("--referrer={}", rf.1));
            }
        }

        if !url.is_empty() {
            cmd.arg(url);
        }

        // 对齐 Kotlin 桌面版 DesktopPlayer.play()：mpv 输出不再静默丢弃。
        // 卡死时（demuxer 读不出索引 / 取流被 reset）必须能从运行日志看到 mpv 的真实报错。
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(Error::Io)?;
        if let Some(out) = child.stdout.take() {
            std::thread::spawn(move || {
                let mut n = 0usize;
                for line in std::io::BufReader::new(out).lines() {
                    match line {
                        Ok(l) => {
                            if n < 120 {
                                log::warn!("[MpvOut] {}", l.chars().take(300).collect::<String>());
                                n += 1;
                            }
                        }
                        Err(_) => break,
                    }
                }
            });
        }
        if let Some(err) = child.stderr.take() {
            std::thread::spawn(move || {
                let mut n = 0usize;
                for line in std::io::BufReader::new(err).lines() {
                    match line {
                        Ok(l) => {
                            if n < 120 {
                                log::warn!("[MpvErr] {}", l.chars().take(300).collect::<String>());
                                n += 1;
                            }
                        }
                        Err(_) => break,
                    }
                }
            });
        }

        // 连接命名管道：mpv 启动到建管道有短暂延迟，轮询等待最多 8 秒。
        let deadline = Instant::now() + Duration::from_secs(8);
        let stream = loop {
            match connect_pipe(&pipe_name) {
                Ok(s) => break s,
                Err(_) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(120))
                }
                Err(e) => {
                    // mpv 可能已经启动但绑定管道失败；不能留下孤儿进程占着窗口/IPC。
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(e);
                }
            }
        };

        // 写句柄与读句柄分离：原 stream 交给 reader 线程持续阻塞读，
        // 克隆出的写句柄交给独立的 writer 线程。command() 只与两条 channel 打交道，
        // 读、写两侧都用 recv_timeout 硬超时——读写任何一侧阻塞都不会挂死调用线程。
        let writer: IpWriter = stream.try_clone().map_err(Error::Io)?;
        let (writer_tx, writer_rx) = mpsc::channel::<WriteJob>();
        std::thread::spawn(move || {
            let mut writer = writer;
            let mut seq = 0u64;
            log::info!("[MpvDiag] writer 线程启动");
            while let Ok(job) = writer_rx.recv() {
                seq += 1;
                log::info!(
                    "[MpvDiag] writer recv seq={} id={} bytes={}",
                    seq,
                    job.id,
                    job.line.len()
                );
                let t0 = Instant::now();
                let r = writer
                    .write_all(job.line.as_bytes())
                    .and_then(|_| writer.write_all(b"\n"))
                    .and_then(|_| writer.flush());
                log::info!(
                    "[MpvDiag] writer write done seq={} id={} ms={} ok={}",
                    seq,
                    job.id,
                    t0.elapsed().as_millis(),
                    r.is_ok()
                );
                // 【v2.21 修复】旧代码在这里 `if ack.send(r).is_err() { break }`：
                // command() 一旦写超时放弃，接收端 drop，本线程就永久退出，
                // 之后所有命令的 writer_tx.send() 全部失败 —— 整条 IPC 写通道死亡。
                // 改为：即使这个 ack 无人接收也继续服务后续命令。
                let _ = job.ack.send(r);
            }
            log::info!("[MpvDiag] writer 线程退出(writer_rx 断开)");
        });

        let (tx, rx) = mpsc::channel::<Value>();
        let reader_name = pipe_name.clone();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stream);
            let mut seq = 0u64;
            log::info!("[MpvDiag] reader 线程启动 {}", reader_name);
            loop {
                let mut buf = String::new();
                match reader.read_line(&mut buf) {
                    Ok(0) => {
                        log::info!("[Mpv] IPC reader 结束(EOF) {}", reader_name);
                        break;
                    }
                    Ok(_) => {
                        if let Ok(v) = serde_json::from_str::<Value>(buf.trim()) {
                            seq += 1;
                            if seq <= 40 {
                                log::info!(
                                    "[MpvDiag] reader msg seq={} rid={:?} err={:?} ev={:?}",
                                    seq,
                                    v.get("request_id").and_then(|x| x.as_u64()),
                                    v.get("error").and_then(|e| e.as_str()),
                                    v.get("event").and_then(|e| e.as_str())
                                );
                            }
                            if tx.send(v).is_err() {
                                break; // 接收端已丢弃会话
                            }
                        }
                    }
                    Err(e) => {
                        log::warn!("[Mpv] IPC reader 读错误 {}: {}", reader_name, e);
                        break;
                    }
                }
            }
        });

        Ok(MpvSession {
            child,
            pipe_name,
            writer_tx,
            rx,
        })
    }

    /// 同步终止 mpv：绝不能只发 `quit` 后把 Child 丢掉。
    /// 直接 kill + wait，不依赖 IPC，因此即使 mpv 卡在取流也能立即回收。
    pub fn terminate(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        log::info!("[Mpv] 会话已终止 IPC={}", self.pipe_name);
    }

    #[allow(dead_code)]
    pub fn pipe_name(&self) -> &str {
        &self.pipe_name
    }

    /// 发送一条 JSON IPC 命令并返回 `data` 字段（若有）。
    /// `params` 是完整的 mpv 命令数组，如 `["loadfile", url, "replace"]`。
    ///
    /// 读端在独立线程，这里只用 `recv_timeout` 等待；超时立即返回 Err 并
    /// 释放外层 session 锁，避免卡死时把 destroy/create 一起拖进死锁。
    pub fn command(&mut self, params: Value) -> Result<Option<Value>> {
        let id = REQ_ID.fetch_add(1, Ordering::Relaxed);
        let req = json!({ "command": params, "request_id": id });

        let line = serde_json::to_string(&req).map_err(|_| Error::Ipc("serialize".into()))?;
        // 写也走独立线程 + 硬超时：mpv 不读管道时 write_all 会永久阻塞，
        // 旧代码只给读加超时，写仍卡死主线程 → create/loadFile 永不返回。
        let (ack_tx, ack_rx) = mpsc::channel::<std::io::Result<()>>();
        self.writer_tx
            .send(WriteJob {
                id,
                line: line.clone(),
                ack: ack_tx,
            })
            .map_err(|_| {
                log::warn!("[MpvDiag] writer_tx.send 失败 id={} —— 写线程已退出", id);
                Error::Ipc("writer thread gone".into())
            })?;
        match ack_rx.recv_timeout(IPC_TIMEOUT) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(Error::Io(e)),
            Err(_) => {
                let alive = match self.child.try_wait() {
                    Ok(None) => "alive",
                    Ok(Some(status)) => {
                        log::warn!("[MpvDiag] mpv 已退出 status={:?}", status.code());
                        "exited"
                    }
                    Err(e) => {
                        log::warn!("[MpvDiag] try_wait 错误 {}", e);
                        "unknown"
                    }
                };
                log::warn!(
                    "[Mpv] IPC 写超时 id={} cmd={} —— mpv 未读管道 (mpv={})",
                    id,
                    line,
                    alive
                );
                return Err(Error::Ipc("write timeout".into()));
            }
        }

        let deadline = Instant::now() + IPC_TIMEOUT;
        loop {
            let remain = deadline.saturating_duration_since(Instant::now());
            if remain.is_zero() {
                log::warn!(
                    "[Mpv] IPC 命令超时 id={} cmd={} —— mpv 未响应，交由看门狗换源",
                    id,
                    line
                );
                return Err(Error::Ipc("timeout".into()));
            }
            match self.rx.recv_timeout(remain) {
                Ok(v) => {
                    if v.get("error").and_then(|e| e.as_str()) == Some("event") {
                        continue;
                    }
                    if v.get("request_id").and_then(|x| x.as_u64()) == Some(id) {
                        let err = v.get("error").and_then(|e| e.as_str()).unwrap_or("success");
                        if err != "success" {
                            return Err(Error::Ipc(err.to_string()));
                        }
                        return Ok(v.get("data").cloned());
                    }
                    // 其它 request_id 的响应（并发命令）——单会话串行调用时不应出现，忽略。
                }
                Err(RecvTimeoutError::Timeout) => {
                    log::warn!(
                        "[Mpv] IPC 命令超时 id={} cmd={} —— mpv 未响应，交由看门狗换源",
                        id,
                        line
                    );
                    return Err(Error::Ipc("timeout".into()));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(Error::Ipc("eof".into()));
                }
            }
        }
    }

    /// 查询单个属性，返回值已转为字符串。
    pub fn get_property_str(&mut self, key: &str) -> Result<String> {
        let data = self.command(json!(["get_property", key]))?;
        Ok(value_to_string(data))
    }

    pub fn get_property_num(&mut self, key: &str) -> Result<f64> {
        let data = self.command(json!(["get_property", key]))?;
        Ok(data.and_then(|v| v.as_f64()).unwrap_or(0.0))
    }

    pub fn get_property_bool(&mut self, key: &str) -> Result<bool> {
        let data = self.command(json!(["get_property", key]))?;
        Ok(data.and_then(|v| v.as_bool()).unwrap_or(false))
    }

    /// 读取整数属性（如 window-id / HWND），避免 f64 精度丢失。
    pub fn get_property_i64(&mut self, key: &str) -> Result<i64> {
        let data = self.command(json!(["get_property", key]))?;
        Ok(data
            .and_then(|v| v.as_i64().or_else(|| v.as_u64().map(|n| n as i64)))
            .unwrap_or(0))
    }

    pub fn set_property(&mut self, key: &str, value: Value) -> Result<()> {
        self.command(json!(["set_property", key, value]))?;
        Ok(())
    }
}

impl Drop for MpvSession {
    fn drop(&mut self) {
        self.terminate();
    }
}

fn value_to_string(v: Option<Value>) -> String {
    match v {
        Some(Value::String(s)) => s,
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

#[cfg(windows)]
fn connect_pipe(name: &str) -> Result<DuplexPipeStream<pipe_mode::Bytes>> {
    DuplexPipeStream::<pipe_mode::Bytes>::connect_by_path(name).map_err(|e| Error::Io(e))
}

#[cfg(not(windows))]
fn connect_pipe(name: &str) -> Result<std::os::unix::net::UnixStream> {
    let path = name.trim_start_matches(r"\\.\pipe\");
    std::os::unix::net::UnixStream::connect(path).map_err(|e| Error::Io(e))
}
