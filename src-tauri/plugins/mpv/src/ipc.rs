//! 桌面端 mpv JSON IPC 客户端。
//!
//! Windows 上 mpv `--input-ipc-server=\\.\pipe\<name>` 建立命名管道，
//! 本模块用 interprocess 连接它，通过 JSON 命令控制播放、查询属性。
//! 命令契约与 Android libmpv 插件完全一致，前端 `api.ts` 无需改动。

use std::{
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use serde_json::{json, Value};

use crate::{Error, Result};

#[cfg(windows)]
use interprocess::os::windows::named_pipe::{pipe_mode, DuplexPipeStream};

static REQ_ID: AtomicU64 = AtomicU64::new(1);
/// 每次新建 mpv 会话都换一条管道：旧会话被 kill 后命名管道可能短暂残留，
/// 复用 `pid` 当管道名会让新 mpv 连到旧进程，画面黑屏且进度永远 0:00。
static SESSION_SEQ: AtomicU64 = AtomicU64::new(1);

/// 一条已建立的 mpv IPC 会话。
pub struct MpvSession {
    #[allow(dead_code)]
    child: Child,
    pipe_name: String,
    #[cfg(windows)]
    reader: BufReader<DuplexPipeStream<pipe_mode::Bytes>>,
    #[cfg(not(windows))]
    reader: BufReader<std::os::unix::net::UnixStream>,
}

impl MpvSession {
    /// 启动 mpv 并等待命名管道可用，然后连接。
    pub fn start(
        mpv_exe: &PathBuf,
        url: &str,
        headers: &std::collections::HashMap<String, String>,
        wid: Option<isize>,
    ) -> Result<Self> {
        let pipe_name = format!(
            r"\\.\pipe\misatv_mpv_{}_{}",
            std::process::id(),
            SESSION_SEQ.fetch_add(1, Ordering::Relaxed)
        );
        let pipe_arg = format!("--input-ipc-server={}", pipe_name);
        log::info!("[Mpv] 新建会话 IPC={}", pipe_name);

        // 对齐 Kotlin 桌面版已验证的 mpv 参数：禁用外部配置 / 关 ytdl / 保留窗口 / 赤道参数用等号。
        let mut cmd = Command::new(mpv_exe);
        cmd.arg("--no-config")
            .arg("--ytdl=no")
            .arg("--keep-open=yes")
            .arg("--force-window=yes")
            .arg("--idle=yes")
            .arg("--msg-level=all=warn")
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
        // 卡死时（demuxer 读不出索引 / 取流被 reset）必须能从运行日志看到 mpv 的真实报错，
        // 否则日志里只有 resolve_play 成功、没有任何播放器信息，无法定位。
        // 用管道接住 stdout/stderr，各起一个守护线程把前 120 行写进运行日志；
        // 行读完后循环自然结束，不阻塞 mpv 退出。
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| Error::Io(e))?;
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
        loop {
            match connect_pipe(&pipe_name) {
                Ok(stream) => {
                    return Ok(MpvSession {
                        child,
                        pipe_name,
                        reader: BufReader::new(stream),
                    })
                }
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
        }
    }

    /// 同步终止 mpv：绝不能只发 `quit` 后把 Child 丢掉。
    /// 卡死时 `quit` 这条 IPC 本身会等 6 秒超时，旧的 destroy/create 随后
    /// 立即新建同管道名会话，就会连到尚未退出的旧 mpv —— 表现为黑屏 0:00。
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
    pub fn command(&mut self, params: Value) -> Result<Option<Value>> {
        let id = REQ_ID.fetch_add(1, Ordering::Relaxed);
        let req = json!({ "command": params, "request_id": id });

        let line = serde_json::to_string(&req).map_err(|_| Error::Ipc("serialize".into()))?;
        // 通过 reader 底层的可写句柄发送（BufReader 不实现 Write，用 get_mut）。
        self.reader
            .get_mut()
            .write_all(line.as_bytes())
            .map_err(Error::Io)?;
        self.reader.get_mut().write_all(b"\n").map_err(Error::Io)?;

        // 读响应：跳过事件消息，按 request_id 匹配。
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            if Instant::now() > deadline {
                return Err(Error::Ipc("timeout".into()));
            }
            let mut buf = String::new();
            let n = self.reader.read_line(&mut buf).map_err(|e| Error::Io(e))?;
            if n == 0 {
                return Err(Error::Ipc("eof".into()));
            }
            let v: Value = match serde_json::from_str(buf.trim()) {
                Ok(v) => v,
                Err(_) => continue, // 非 JSON 日志行，忽略
            };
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
