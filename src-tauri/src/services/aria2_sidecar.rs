//! 内置 BT 引擎 aria2c sidecar（对齐上游 `lib/services/torrent/aria2_sidecar.dart`）。
//!
//! - 懒启动：首次磁力播放才拉起，常驻复用；`--stop-with-process=<pid>` 防孤儿；
//! - 只连本机 `127.0.0.1:<port>/jsonrpc`，`token:<secret>` 认证；
//! - 显式 `Content-Length`（aria2 HTTP 服务不认 chunked，否则 -32700 Parse error）；
//! - 只读文件清单与 `bitfield` 供 `magnet_rules.rs` 门控使用。

use std::collections::BTreeMap;
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tokio::sync::Mutex;

use super::aria2_args;

#[derive(Debug, Default)]
struct Aria2Runtime {
    child: Option<Child>,
    port: u16,
    secret: String,
    dir: String,
    exe: String,
}

impl Aria2Runtime {
    fn alive(&self) -> bool {
        self.port > 0 && !self.secret.is_empty() && self.child.as_ref().map(|c| c.id() > 0).unwrap_or(false)
    }
}

fn runtime() -> &'static Mutex<Aria2Runtime> {
    static RT: OnceLock<Mutex<Aria2Runtime>> = OnceLock::new();
    RT.get_or_init(|| Mutex::new(Aria2Runtime::default()))
}

fn http() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

fn random_secret() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or_else(|_| now_ms());
    let salt = nanos ^ 0x5f3759dfu64 ^ (std::process::id() as u64).wrapping_mul(0x9e3779b97f4a7c15);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{:x}{:x}{:x}", nanos, salt.wrapping_mul(2654435761).wrapping_add(seq), seq)
}

fn free_port() -> Result<u16, String> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    drop(listener);
    Ok(port)
}

fn locate_exe(data_dir: &str) -> Option<String> {
    let candidates = [
        format!("{data_dir}/aria2/aria2c.exe"),
        format!("{data_dir}/aria2c.exe"),
        "aria2c.exe".to_string(),
    ];
    for c in candidates {
        if c == "aria2c.exe" {
            if let Ok(out) = Command::new("where").args(["aria2c.exe"]).output() {
                if out.status.success() {
                    let line = String::from_utf8_lossy(&out.stdout);
                    if let Some(first) = line.lines().next() {
                        let p = first.trim();
                        if !p.is_empty() && std::path::Path::new(p).is_file() {
                            return Some(p.to_string());
                        }
                    }
                }
            }
            continue;
        }
        if std::path::Path::new(&c).is_file() {
            return Some(c);
        }
    }
    None
}

/// 探测本地 aria2c 是否可用（不启动进程）。
pub async fn available(data_dir: &str) -> Option<String> {
    let rt = runtime().lock().await;
    if !rt.exe.is_empty() && std::path::Path::new(&rt.exe).is_file() {
        return Some(rt.exe.clone());
    }
    locate_exe(data_dir)
}

/// 启动或复用常驻 aria2c；返回 RPC 端点与 token。
pub async fn ensure(data_dir: &str) -> Result<(u16, String), String> {
    let mut rt = runtime().lock().await;
    if rt.alive() {
        return Ok((rt.port, rt.secret.clone()));
    }
    let exe = locate_exe(data_dir).ok_or_else(|| {
        "BT 引擎缺失：未找到 aria2c.exe（可将 aria2c.exe 放入应用目录 aria2/ 下；磁力播放不可用，将回落到「复制链接」提示）".to_string()
    })?;
    let dir = format!("{data_dir}/downloads");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建下载目录失败: {e}"))?;
    let port = free_port()?;
    let secret = random_secret();
    let args = aria2_args::aria2_args(
        port,
        &secret,
        &dir,
        Some(std::process::id()),
    );
    let child = Command::new(&exe)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("BT 引擎启动异常 {e}"))?;
    // 主程序崩溃/强杀时由 Win32 Job Object 一并回收 aria2c。
    let _ = super::process_job::adopt(child.id());
    rt.child = Some(child);
    rt.port = port;
    rt.secret = secret.clone();
    rt.dir = dir;
    rt.exe = exe.clone();
    drop(rt);

    let client = http()?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        match call_raw(&client, port, &secret, "aria2.getVersion", &[]).await {
            Ok(v) if !v.get("error").is_some() => {
                return Ok((port, secret));
            }
            _ => tokio::time::sleep(Duration::from_millis(200)).await,
        }
    }
    stop().await;
    Err("BT 引擎启动异常：RPC 就绪超时".into())
}

async fn call_raw(
    client: &reqwest::Client,
    port: u16,
    secret: &str,
    method: &str,
    params: &[Value],
) -> Result<Value, String> {
    let mut all = Vec::with_capacity(params.len() + 1);
    all.push(json!(format!("token:{secret}")));
    all.extend_from_slice(params);
    let body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": "kniephos",
        "method": method,
        "params": all,
    }))
    .map_err(|e| e.to_string())?;
    let resp = client
        .post(format!("http://127.0.0.1:{port}/jsonrpc"))
        .header("Content-Type", "application/json")
        .header("Content-Length", body.len().to_string())
        .body(body)
        .send()
        .await
        .map_err(|e| format!("{method} 请求失败: {e}"))?;
    let text = resp.text().await.map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|_| format!("{method}: 非法 RPC 应答"))?;
    if let Some(err) = value.get("error") {
        let msg = err.get("message").and_then(Value::as_str).unwrap_or("rpc error");
        return Err(format!("{method}: {msg}"));
    }
    Ok(value.get("result").cloned().unwrap_or(Value::Null))
}

/// 执行任意 aria2 RPC（自动懒启动）。
pub async fn call(method: &str, params: &[Value]) -> Result<Value, String> {
    let data_dir = crate::services::download::downloads_dir_str();
    let (port, secret) = ensure(&data_dir).await?;
    let client = http()?;
    call_raw(&client, port, &secret, method, params).await
}

pub async fn add_magnet(magnet: &str, options: &BTreeMap<String, String>) -> Result<String, String> {
    let opt = options_to_json(options);
    let v = call("aria2.addUri", &[json!([magnet]), opt]).await?;
    let gid = v.as_str().unwrap_or("").to_string();
    if gid.is_empty() { Err("aria2 未返回任务 GID".into()) } else { Ok(gid) }
}

pub async fn add_download(uris: &[String], options: &BTreeMap<String, String>) -> Result<String, String> {
    let opt = options_to_json(options);
    let v = call("aria2.addUri", &[json!(uris), opt]).await?;
    let gid = v.as_str().unwrap_or("").to_string();
    if gid.is_empty() { Err("aria2 未返回任务 GID".into()) } else { Ok(gid) }
}

pub async fn tell_active() -> Result<Vec<Value>, String> {
    let v = call("aria2.tellActive", &[]).await?;
    Ok(v.as_array().cloned().unwrap_or_default())
}

pub async fn tell_waiting(offset: usize, num: usize) -> Result<Vec<Value>, String> {
    let v = call("aria2.tellWaiting", &[json!(offset), json!(num)]).await?;
    Ok(v.as_array().cloned().unwrap_or_default())
}

pub async fn tell_stopped(offset: usize, num: usize) -> Result<Vec<Value>, String> {
    let v = call("aria2.tellStopped", &[json!(offset), json!(num)]).await?;
    Ok(v.as_array().cloned().unwrap_or_default())
}

pub async fn global_stat() -> Result<Value, String> {
    call("aria2.globalStat", &[]).await
}

pub async fn pause(gid: &str) -> Result<(), String> {
    call("aria2.pause", &[json!(gid)]).await.map(|_| ())
}

pub async fn pause_all() -> Result<(), String> {
    call("aria2.pauseAll", &[]).await.map(|_| ())
}

pub async fn unpause(gid: &str) -> Result<(), String> {
    call("aria2.unpause", &[json!(gid)]).await.map(|_| ())
}

pub async fn unpause_all() -> Result<(), String> {
    call("aria2.unpauseAll", &[]).await.map(|_| ())
}

pub async fn remove(gid: &str) -> Result<(), String> {
    call("aria2.remove", &[json!(gid)]).await.map(|_| ())
}

pub async fn remove_download_result(gid: &str) -> Result<(), String> {
    call("aria2.removeDownloadResult", &[json!(gid)]).await.map(|_| ())
}

pub async fn change_global_option(options: &BTreeMap<String, String>) -> Result<(), String> {
    call("aria2.changeGlobalOption", &[options_to_json(options)]).await.map(|_| ())
}

pub async fn status(gid: &str) -> Result<Value, String> {
    call("aria2.tellStatus", &[json!(gid)]).await
}

pub async fn files(gid: &str) -> Result<Vec<Value>, String> {
    let v = call("aria2.getFiles", &[json!(gid)]).await?;
    Ok(v.as_array().cloned().unwrap_or_default())
}

/// 选中 BT 任务中指定索引的文件（1-based，对齐 `aria2.changeOption`）。
pub async fn select_file(gid: &str, index: usize) -> Result<(), String> {
    call(
        "aria2.changeOption",
        &[json!(gid), json!({ "select-file": index.to_string() })],
    )
    .await
    .map(|_| ())
}

pub async fn stop() {
    let mut rt = runtime().lock().await;
    if let Some(mut child) = rt.child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    rt.port = 0;
    rt.secret.clear();
}

fn options_to_json(options: &BTreeMap<String, String>) -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in options {
        map.insert(k.clone(), Value::String(v.clone()));
    }
    Value::Object(map)
}

/// 上游 `magnet.dart::firstFollowedBy`：aria2 1.37 返回数组，旧版返回字符串，取第一个非空 GID。
pub fn first_followed_by(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .find(|s| !s.is_empty())
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    }
}

/// 上游 `Aria2Sidecar._findSystemAria2` 与 `RangeConcurrency` 自适应状态机 1:1 委托。
pub fn system_aria2(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::find_system_aria2_delegate(q)
}
pub fn range_concurrency_v374(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::range_concurrency_session_delegate(q)
}

/// 上游 `RangeConcurrency._set`、`VodTransfer.received/hitRate` 1:1 委托。
pub fn range_adjustment_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("rangeConcurrencyAdjustment", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn range_remembered_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("rangeConcurrencyRemembered", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn transfer_received(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("vodTransferReceived", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn transfer_hit_rate(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("vodTransferHitRate", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "rangeAdjustmentV375" => range_adjustment_v375(q),
        "rangeRememberedV375" => range_remembered_v375(q),
        "transferReceived" => transfer_received(q),
        "transferHitRate" => transfer_hit_rate(q),
        "findSystemAria2" => system_aria2(q),
        "rangeConcurrencySession" => range_concurrency_v374(q),
        "firstFollowedBy" => json!({ "gid": first_followed_by(q.get("followedBy")) }),
        "available" => json!({ "available": locate_exe(q.get("dataDir").and_then(Value::as_str).unwrap_or("")) }),
        _ => json!({ "error": "unknown aria2_sidecar action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_is_non_empty_and_varies() {
        let a = random_secret();
        assert!(a.len() >= 16);
        assert_ne!(a, random_secret());
    }

    #[test]
    fn options_to_json_keeps_string_values() {
        let mut m = BTreeMap::new();
        m.insert("pause-metadata".into(), "true".into());
        m.insert("dir".into(), "C:/bt".into());
        let v = options_to_json(&m);
        assert_eq!(v["pause-metadata"], "true");
        assert_eq!(v["dir"], "C:/bt");
    }

    #[test]
    fn arguments_include_stop_with_process() {
        let args = aria2_args::aria2_args(6800, "tok", "C:/bt", Some(std::process::id()));
        assert!(args.contains(&format!("--stop-with-process={}", std::process::id())));
    }

    #[test]
    fn followed_by_accepts_string_and_array() {
        assert_eq!(first_followed_by(Some(&json!(" GID1 "))), "GID1");
        assert_eq!(first_followed_by(Some(&json!(["", "GID2", "GID3"]))), "GID2");
        assert_eq!(first_followed_by(Some(&json!([]))), "");
        assert_eq!(first_followed_by(None), "");
    }
}
