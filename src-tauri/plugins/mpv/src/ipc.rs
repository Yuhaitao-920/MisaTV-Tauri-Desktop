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
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, RecvTimeoutError},
        Arc,
    },
    time::{Duration, Instant},
};

use serde_json::{json, Value};

#[path = "../../../shared/process_job.rs"]
mod process_job;

use crate::{Error, Result};

#[cfg(windows)]
use interprocess::os::windows::named_pipe::{pipe_mode, DuplexPipeStream};

static REQ_ID: AtomicU64 = AtomicU64::new(1);
/// 每次新建 mpv 会话都换一条管道：旧会话被 kill 后命名管道可能短暂残留，
/// 复用 `pid` 当管道名会让新 mpv 连到旧进程，画面黑屏且进度永远 0:00。
static SESSION_SEQ: AtomicU64 = AtomicU64::new(1);

/// IPC 单条命令的硬超时。
///
/// 【2026-12-19 真根因复盘】此前把读写拆到两个线程、写句柄用 try_clone()：
/// Windows 上 try_clone 是 DuplicateHandle，两个句柄指向同一命名管道文件对象；
/// 同步 ReadFile 阻塞读会独占该文件对象，另一线程对克隆句柄的 WriteFile 被内核
/// 永久阻塞。表现：create 的 id=1(window-id) 成功，reader 进入阻塞 read_line 后，
/// id=2(loadfile) 的 write_all 永久卡住，mpv 从未收到 loadfile（停在 idle 画面）。
/// 5 个本机单线程实验均无法复现正因如此。
///
/// 修复：读写共用同一个句柄，在单一 IPC worker 线程里串行「写一整行 → 读到响应」；
/// command() 只用 recv_timeout 等待 worker 回送结果，仍保有 4s 硬超时，
/// 任何一侧卡住都不会挂死调用线程/UI 线程。
const IPC_TIMEOUT: Duration = Duration::from_secs(4);

#[cfg(windows)]
type IpStream = DuplexPipeStream<pipe_mode::Bytes>;
#[cfg(not(windows))]
type IpStream = std::os::unix::net::UnixStream;

/// 交给 IPC worker 的一项请求：写入一行 JSON，等待对应 request_id 的响应。
struct IpcJob {
    id: u64,
    line: String,
    ack: mpsc::Sender<Result<Option<Value>>>,
}

/// 一条已建立的 mpv IPC 会话。
pub struct MpvSession {
    #[allow(dead_code)]
    child: Child,
    pipe_name: String,
    /// 所有 IPC 命令经此 channel 交给单 worker 线程（同一句柄串行读写）。
    job_tx: mpsc::Sender<IpcJob>,
    /// worker 线程是否仍存活（管道 EOF / 读写致命错误时置 false），供诊断。
    worker_alive: Arc<AtomicBool>,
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
        // 对齐上游 ProcessJob.adopt：主程序崩溃/强杀时由系统回收 mpv 子进程树。
        process_job::adopt_child(&child, process_job::ManagedRuntime::Mpv);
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

        // 【v2.22 根治】读写共用同一个管道句柄，在单 worker 线程里串行操作。
        // 绝不 try_clone()：Windows DuplicateHandle 会让读、写句柄指向同一文件对象，
        // 阻塞 read_line 独占句柄 → 另一线程 write_all 被内核挂死（v2.17~v2.21 黑屏真因）。
        // BufReader 持有 stream，写时通过 get_mut() 拿到底层同一句柄写，读用 read_line。
        let (job_tx, job_rx) = mpsc::channel::<IpcJob>();
        let worker_alive = Arc::new(AtomicBool::new(true));
        let alive_flag = worker_alive.clone();
        let worker_pipe = pipe_name.clone();
        std::thread::spawn(move || {
            let mut io = BufReader::new(stream);
            let mut seq = 0u64;
            log::info!(
                "[MpvDiag] IPC worker 线程启动（单句柄串行读写）{}",
                worker_pipe
            );
            while let Ok(job) = job_rx.recv() {
                seq += 1;
                log::info!(
                    "[MpvDiag] worker recv seq={} id={} bytes={}",
                    seq,
                    job.id,
                    job.line.len()
                );

                // 写：与读共用同一句柄（BufReader::get_mut 暴露底层 stream）。
                let t0 = Instant::now();
                let write_r = (|| -> std::io::Result<()> {
                    io.get_mut().write_all(job.line.as_bytes())?;
                    io.get_mut().write_all(b"\n")?;
                    io.get_mut().flush()?;
                    Ok(())
                })();
                log::info!(
                    "[MpvDiag] worker write done seq={} id={} ms={} ok={}",
                    seq,
                    job.id,
                    t0.elapsed().as_millis(),
                    write_r.is_ok()
                );
                if let Err(e) = write_r {
                    alive_flag.store(false, Ordering::Relaxed);
                    let _ = job.ack.send(Err(Error::Io(e)));
                    break;
                }

                // 读响应：同一线程、同一句柄，跳过事件，匹配 request_id。
                // 【v2.23 真根因修复】必须区分两类错误，绝不能一视同仁：
                //  1) 致命 IO 错误（EOF / 读错误 / 写错误）：管道已坏，worker 必须退出，
                //     否则后续每条命令都会堆积到 4s 超时，UI 彻底卡死。
                //  2) 命令级 error（mpv 返回 error != success，如 "property unavailable"、
                //     "property not found"）：这是查询尚未就绪属性的【正常】响应，例如刚
                //     loadfile 时 time-pos/duration/eof-reached 都可能 unavailable。
                //     这种只让本次 command 返回 Err（上层用 unwrap_or 兜底），worker 必须
                //     继续存活。v2.22 把 result.is_err() 一律当致命 → worker 在首帧查询
                //     `seq=5 err=property unavailable` 后立即退出 → 之后所有 mpv.* 控制
                //     命令（播放/暂停/倍速/选轨/getState）全部 job_tx.send 失败，表现为
                //     「控制栏按钮没效果」+「watchdog 误判卡死反复换源」。
                let mut io_fatal = false;
                let result: Result<Option<Value>> = loop {
                    let mut buf = String::new();
                    match io.read_line(&mut buf) {
                        Ok(0) => {
                            log::warn!("[MpvDiag] IPC EOF seq={} —— mpv 关闭管道", seq);
                            io_fatal = true;
                            break Err(Error::Ipc("eof".into()));
                        }
                        Ok(_) => {
                            let v = match serde_json::from_str::<Value>(buf.trim()) {
                                Ok(v) => v,
                                Err(_) => continue,
                            };
                            let rid = v.get("request_id").and_then(|x| x.as_u64());
                            if seq <= 40 {
                                log::info!(
                                    "[MpvDiag] worker msg seq={} rid={:?} err={:?} ev={:?}",
                                    seq,
                                    rid,
                                    v.get("error").and_then(|e| e.as_str()),
                                    v.get("event").and_then(|e| e.as_str())
                                );
                            }
                            // mpv 主动事件没有 request_id，跳过继续读。
                            if rid != Some(job.id) {
                                continue;
                            }
                            let err = v.get("error").and_then(|e| e.as_str()).unwrap_or("success");
                            break if err == "success" {
                                Ok(v.get("data").cloned())
                            } else {
                                // 命令级错误：仅本次失败，worker 继续服务后续命令。
                                Err(Error::Ipc(err.to_string()))
                            };
                        }
                        Err(e) => {
                            log::warn!("[MpvDiag] IPC 读错误 seq={} {:?}", seq, e);
                            io_fatal = true;
                            break Err(Error::Io(e));
                        }
                    }
                };

                let _ = job.ack.send(result);
                // 只有真正的 IO 错误才终止 worker；命令级 error 后继续存活。
                if io_fatal {
                    alive_flag.store(false, Ordering::Relaxed);
                    break;
                }
            }
            alive_flag.store(false, Ordering::Relaxed);
            log::info!("[MpvDiag] IPC worker 线程退出 {}", worker_pipe);
        });

        Ok(MpvSession {
            child,
            pipe_name,
            job_tx,
            worker_alive,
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

    #[allow(dead_code)]
    pub fn worker_alive(&self) -> bool {
        self.worker_alive.load(Ordering::Relaxed)
    }

    /// 发送一条 JSON IPC 命令并返回 `data` 字段（若有）。
    /// `params` 是完整的 mpv 命令数组，如 `["loadfile", url, "replace"]`。
    ///
    /// 命令交给单 worker 线程执行（同一句柄串行读写），这里只用 recv_timeout
    /// 等待结果；超时立即返回 Err 并释放外层 session 锁，避免卡死时把
    /// destroy/create 一起拖进死锁。
    pub fn command(&mut self, params: Value) -> Result<Option<Value>> {
        let id = REQ_ID.fetch_add(1, Ordering::Relaxed);
        let req = json!({ "command": params, "request_id": id });

        let line = serde_json::to_string(&req).map_err(|_| Error::Ipc("serialize".into()))?;
        let (ack_tx, ack_rx) = mpsc::channel::<Result<Option<Value>>>();
        self.job_tx
            .send(IpcJob {
                id,
                line: line.clone(),
                ack: ack_tx,
            })
            .map_err(|_| {
                log::warn!("[MpvDiag] job_tx.send 失败 id={} —— IPC worker 已退出", id);
                Error::Ipc("ipc worker gone".into())
            })?;

        match ack_rx.recv_timeout(IPC_TIMEOUT) {
            Ok(r) => r,
            Err(RecvTimeoutError::Disconnected) => {
                log::warn!("[MpvDiag] ack 通道断开 id={} —— IPC worker 退出", id);
                Err(Error::Ipc("eof".into()))
            }
            Err(RecvTimeoutError::Timeout) => {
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
                    "[Mpv] IPC 命令超时 id={} cmd={} —— worker 未在 4s 内完成 (mpv={}, worker_alive={})",
                    id,
                    line,
                    alive,
                    self.worker_alive.load(Ordering::Relaxed)
                );
                Err(Error::Ipc("timeout".into()))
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
    DuplexPipeStream::<pipe_mode::Bytes>::connect_by_path(name).map_err(Error::Io)
}

#[cfg(not(windows))]
fn connect_pipe(name: &str) -> Result<std::os::unix::net::UnixStream> {
    let path = name.trim_start_matches(r"\\.\pipe\");
    std::os::unix::net::UnixStream::connect(path).map_err(Error::Io)
}
