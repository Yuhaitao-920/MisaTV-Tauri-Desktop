//! 对齐上游 `lib/services/torrent/aria2_sidecar.dart` 的 `aria2Args` 与状态解析。
//!
//! 参数写错会静默劣化磁力播放体验，因此锁死为可单测对拍的纯函数：
//! 绝不读用户 aria2.conf；不预分配；moov 常在 MP4 文件尾，首尾各优先 8M。

use serde_json::{json, Value};

pub fn aria2_args(port: u16, secret: &str, dir: &str, stop_with_pid: Option<u32>) -> Vec<String> {
    let mut args = vec![
        "--no-conf=true".into(),
        "--enable-rpc=true".into(),
        "--rpc-listen-all=false".into(),
        format!("--rpc-listen-port={port}"),
        format!("--rpc-secret={secret}"),
        format!("--dir={dir}"),
        "--file-allocation=none".into(),
        "--continue=true".into(),
        "--allow-overwrite=false".into(),
        "--auto-file-renaming=false".into(),
        "--bt-save-metadata=true".into(),
        "--bt-remove-unselected-file=false".into(),
        "--seed-time=0".into(),
        "--bt-prioritize-piece=head=8M,tail=8M".into(),
        "--bt-tracker-timeout=20".into(),
        "--bt-tracker-connect-timeout=10".into(),
        "--enable-dht=true".into(),
        "--enable-dht6=false".into(),
        "--bt-enable-lpd=true".into(),
        "--enable-peer-exchange=true".into(),
        "--max-concurrent-downloads=3".into(),
        "--disk-cache=32M".into(),
        "--console-log-level=error".into(),
        "--log-level=error".into(),
        "--summary-interval=0".into(),
        "--quiet=true".into(),
    ];
    if let Some(pid) = stop_with_pid {
        args.push(format!("--stop-with-process={pid}"));
    }
    args
}

/// aria2 JSON-RPC 数值字段可能是数字或字符串，统一按整数解析。
pub fn rpc_int(v: Option<&Value>) -> i64 {
    match v {
        None => 0,
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

pub fn rpc_str<'a>(v: Option<&'a Value>, key: &str) -> &'a str {
    v.and_then(|x| x.get(key))
        .and_then(Value::as_str)
        .unwrap_or("")
}

pub fn parse_file_raw(v: &Value) -> Value {
    json!({
        "index": rpc_int(v.get("index")),
        "path": rpc_str(Some(v), "path"),
        "length": rpc_int(v.get("length")),
    })
}

pub fn parse_status(v: &Value) -> Value {
    json!({
        "status": rpc_str(Some(v), "status"),
        "totalLength": rpc_int(v.get("totalLength")),
        "completedLength": rpc_int(v.get("completedLength")),
        "downloadSpeed": rpc_int(v.get("downloadSpeed")),
        "pieceLength": rpc_int(v.get("pieceLength")),
        "bitfield": rpc_str(Some(v), "bitfield"),
        "errorCode": rpc_str(Some(v), "errorCode"),
        "errorMessage": rpc_str(Some(v), "errorMessage"),
        "connections": rpc_int(v.get("connections")),
        "numSeeders": rpc_int(v.get("numSeeders")),
    })
}

pub fn handle(args: &Value) -> Value {
    match args.get("action").and_then(Value::as_str).unwrap_or("args") {
        "file" => parse_file_raw(args.get("raw").unwrap_or(&Value::Null)),
        "status" => parse_status(args.get("raw").unwrap_or(&Value::Null)),
        _ => json!({
            "args": aria2_args(
                args.get("port").and_then(Value::as_u64).unwrap_or(6800) as u16,
                args.get("secret").and_then(Value::as_str).unwrap_or(""),
                args.get("dir").and_then(Value::as_str).unwrap_or(""),
                args.get("stopWithPid").and_then(Value::as_u64).map(|v| v as u32),
            )
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aria2_args_never_reads_user_conf_and_prioritizes_tail() {
        let args = aria2_args(6800, "s3cr3t", "C:/bt", Some(1234));
        assert!(args.contains(&"--no-conf=true".to_string()));
        assert!(args.contains(&"--rpc-listen-port=6800".to_string()));
        assert!(args.contains(&"--bt-prioritize-piece=head=8M,tail=8M".to_string()));
        assert!(args.contains(&"--stop-with-process=1234".to_string()));
        assert!(args.contains(&"--file-allocation=none".to_string()));
    }

    #[test]
    fn parses_string_numbers_from_rpc() {
        let raw = json!({"index":"3","path":["C:/bt/a.mp4"],"length":"1048576"});
        let f = parse_file_raw(&raw);
        assert_eq!(f["index"], 3);
        assert_eq!(f["length"], 1048576);
        let st = parse_status(&json!({"totalLength":"2048","completedLength":"1024","status":"active"}));
        assert_eq!(st["totalLength"], 2048);
        assert_eq!(st["completedLength"], 1024);
    }
}
