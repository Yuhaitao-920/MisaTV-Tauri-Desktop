//! 与 SpiderHost JVM 进程的 JSON-RPC 桥（从 SpiderHostBridge.kt 移植）。
//!
//! 协议（assets/jvm/src/SpiderHost.java::serve）：
//!   → stdin : {"id":"r1","className":"...","method":"home","args":["..."]}
//!   ← stdout: {"id":"r1","ok":true,"data":"<结果串>","pp":<代理端口>}
//!   quit 结束；__ping__ 预热；带 "ev" 的行是对话框事件（本桥忽略）。
//!
//! 架构：一个常驻 stdout reader 线程解析信封并按 id 分发到 pending 通道；
//! call() 注册通道 → 写 stdin（互斥串行）→ 等待应答。与 Kotlin 版一致。
//!
//! 自愈：alive 是跨线程共享标志，stdout reader 检测到 JVM 退出时置 false，
//! 使 is_alive()/ensure_started()/call() 都能感知。对齐 Kotlin SpiderHostBridge
//! 在 stdout 读线程退出时 synchronized(stateLock){ alive=false } 的行为——
//! 否则 is_alive() 永远为真、ensure_started() 不重启，会永久卡在「管道已关闭」。

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;

#[path = "../../../shared/process_job.rs"]
mod process_job;
#[path = "../../../shared/jvm_stderr_filter.rs"]
mod jvm_stderr_filter;

#[derive(Clone, Debug)]
pub struct Reply {
    pub ok: bool,
    pub data: String,
    pub proxy_port: i32,
}

type Sender = std::sync::mpsc::Sender<Reply>;
type PendingMap = Arc<Mutex<std::collections::HashMap<String, Sender>>>;

struct Inner {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    jar_list: String,
}

/// JVM 桥。inner 保护进程与 stdin 写；pending 由 reader 线程与 call 共享；
/// alive 为跨线程共享标志（reader 线程在进程退出时置 false）。
pub struct Bridge {
    inner: Mutex<Inner>,
    alive: Arc<AtomicBool>,
    pending: PendingMap,
    seq: AtomicU64,
    java: PathBuf,
    classpath: String,
    jvm_args: Vec<String>,
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

fn parse_envelope(line: &str) -> Option<(String, bool, String, i32)> {
    let v: Value = serde_json::from_str(line).ok()?;
    let id = v.get("id")?.as_str().unwrap_or("").to_string();
    let ok = v.get("ok").and_then(|x| x.as_bool()).unwrap_or(false);
    let data = v.get("data").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let pp = v.get("pp").and_then(|x| x.as_i64()).unwrap_or(0) as i32;
    Some((id, ok, data, pp))
}

/// 唤醒并清空所有等待者（进程退出/重启时调用）。
fn fail_all_pending(pending: &PendingMap, msg: &str) {
    if let Ok(mut map) = pending.lock() {
        for (_, tx) in map.drain() {
            let _ = tx.send(Reply { ok: false, data: msg.to_string(), proxy_port: 0 });
        }
    }
}

impl Bridge {
    pub fn new(java: PathBuf, classpath: String, jvm_args: Vec<String>) -> Self {
        Self {
            inner: Mutex::new(Inner {
                child: None, stdin: None, jar_list: String::new(),
            }),
            alive: Arc::new(AtomicBool::new(false)),
            pending: Arc::new(Mutex::new(std::collections::HashMap::new())),
            seq: AtomicU64::new(0),
            java, classpath, jvm_args,
        }
    }

    /// 确保桥已启动且 jar_list 匹配；jar_list 变化或进程已退出则重启
    /// （serve 在启动时一次性 setupEnv(jars)，无法动态新增 jar）。
    pub fn ensure_started(&self, jar_list: &str) -> Result<(), String> {
        {
            let mut g = self.inner.lock().map_err(|_| "bridge lock poisoned".to_string())?;
            if self.alive.load(Ordering::SeqCst) && g.jar_list == jar_list {
                return Ok(());
            }
            Self::stop_inner(&mut g, &self.alive);
            let mut cmd = Command::new(&self.java);
            // 后台 JVM 不弹出黑色控制台窗口；stdin/stdout/stderr 仍走管道，诊断照常记录。
            crate::desktop_runtime::no_window(&mut cmd);
            cmd.args(&self.jvm_args)
                .arg("-cp").arg(&self.classpath)
                .arg("SpiderHost")
                .arg("--serve").arg(jar_list)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            log::info!("[Bridge] 启动 JVM: {} --serve <{} chars>", self.java.display(), jar_list.len());
            let mut child = cmd.spawn().map_err(|e| format!("启动 SpiderHost 失败: {e}"))?;
            // 对齐上游 ProcessJob.adopt：主程序崩溃/强杀时由系统回收 JVM 子进程树。
            process_job::adopt_child(&child, process_job::ManagedRuntime::Jvm);
            let stdin = child.stdin.take().ok_or_else(|| "无法获取 JVM stdin".to_string())?;
            let stdout = child.stdout.take().ok_or_else(|| "无法获取 JVM stdout".to_string())?;
            let stderr = child.stderr.take().ok_or_else(|| "无法获取 JVM stderr".to_string())?;
            g.stdin = Some(stdin);
            g.child = Some(child);
            g.jar_list = jar_list.to_string();
            self.alive.store(true, Ordering::SeqCst);

            // stderr 消费线程：对齐上游 JvmStderrFilter 折叠堆栈与高频同类异常，
            // 同时保留解包诊断行，防止管道写满卡死 JVM。
            std::thread::spawn(move || {
                let mut filter = jvm_stderr_filter::JvmStderrFilter::default();
                for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                    for kept in filter.feed(&line) {
                        if kept.contains("Exception") || kept.contains("Error")
                            || kept.contains("ERROR") || kept.contains("错误")
                            || kept.contains("[native-bridge]")
                            || kept.contains("[ShellShim]") || kept.contains("[Init]") {
                            log::warn!("[JvmStderr] {}", &kept[..kept.len().min(400)]);
                        }
                    }
                }
                for kept in filter.flush() {
                    log::warn!("[JvmStderr] {}", &kept[..kept.len().min(400)]);
                }
            });

            // stdout 常驻 reader：解析信封，按 id 分发到 pending。
            let pending = self.pending.clone();
            let alive = self.alive.clone();
            let java = self.java.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    let t = line.trim();
                    if t.is_empty() { continue; }
                    if t.contains("\"ev\"") { continue; } // 对话框事件，桌面桥未接 UI
                    if let Some((id, ok, data, pp)) = parse_envelope(t) {
                        if id.is_empty() { continue; }
                        let tx = pending.lock().ok().and_then(|m| m.get(&id).cloned());
                        if let Some(tx) = tx {
                            let _ = tx.send(Reply { ok, data, proxy_port: pp });
                        }
                    }
                }
                // 进程退出：JVM 进程已退出 → alive 置 false + 唤醒所有等待者。
                // 关键：必须置 false，否则上层 is_alive() 永远真、不会自愈重启。
                alive.store(false, Ordering::SeqCst);
                fail_all_pending(&pending, "JVM 进程已退出");
                log::warn!("[Bridge] JVM 进程退出: {}", java.display());
            });
        }
        // 预热探针必须在锁外（call 会取 inner 锁写 stdin）。
        let reply = self.call("", "__ping__", &[], Duration::from_secs(25))?;
        log::info!("[Bridge] ping ok={}", reply.ok);
        Ok(reply)
            .and_then(|r| if r.ok { Ok(()) } else { Err(format!("JVM 预热失败: {}", r.data)) })
    }

    fn stop_inner(g: &mut Inner, alive: &AtomicBool) {
        if let Some(mut stdin) = g.stdin.take() {
            let _ = stdin.write_all(b"quit\n");
            let _ = stdin.flush();
        }
        if let Some(mut child) = g.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        alive.store(false, Ordering::SeqCst);
    }

    pub fn shutdown(&self) {
        if let Ok(mut g) = self.inner.lock() {
            Self::stop_inner(&mut g, &self.alive);
        }
        fail_all_pending(&self.pending, "JVM 桥已关闭");
    }

    pub fn is_alive(&self) -> bool {
        self.alive.load(Ordering::SeqCst)
    }

    /// 发送一次 RPC 并等待应答。
    pub fn call(&self, class_name: &str, method: &str, args: &[String], timeout: Duration)
        -> Result<Reply, String>
    {
        // 1) 注册等待通道（在写请求之前，避免应答先到丢失）
        let seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let id = format!("r{seq}");
        let (tx, rx) = std::sync::mpsc::channel::<Reply>();
        self.pending.lock().map_err(|_| "pending lock poisoned".to_string())?
            .insert(id.clone(), tx);

        // 2) 写 stdin（inner 锁串行化，短持锁；stdin 以 &mut 写入）
        {
            let mut g = self.inner.lock().map_err(|_| "bridge lock poisoned".to_string())?;
            if !self.alive.load(Ordering::SeqCst) {
                if let Ok(mut map) = self.pending.lock() { map.remove(&id); }
                return Err("JVM 进程已退出".into());
            }
            let args_json = args.iter().map(|a| format!("\"{}\"", escape_json(a)))
                .collect::<Vec<_>>().join(",");
            let req = format!(
                "{{\"id\":\"{}\",\"className\":\"{}\",\"method\":\"{}\",\"args\":[{}]}}\n",
                id, escape_json(class_name), escape_json(method), args_json
            );
            let stdin = match g.stdin.as_mut() {
                Some(s) => s,
                None => {
                    self.alive.store(false, Ordering::SeqCst);
                    if let Ok(mut map) = self.pending.lock() { map.remove(&id); }
                    return Err("JVM 进程已退出".into());
                }
            };
            if let Err(e) = stdin.write_all(req.as_bytes()) {
                // 管道已关闭（os error 232）→ 标记进程死亡，让上层自愈重启。
                self.alive.store(false, Ordering::SeqCst);
                if let Ok(mut map) = self.pending.lock() { map.remove(&id); }
                return Err(format!("JVM 进程已退出: {e}"));
            }
            if let Err(e) = stdin.flush() {
                self.alive.store(false, Ordering::SeqCst);
                if let Ok(mut map) = self.pending.lock() { map.remove(&id); }
                return Err(format!("JVM 进程已退出: {e}"));
            }
        }

        // 3) 等待应答
        let result = rx.recv_timeout(timeout)
            .map_err(|e| format!("调用超时: {method} ({e})"));
        // 4) 清理 pending
        if let Ok(mut map) = self.pending.lock() { map.remove(&id); }
        result
    }
}
