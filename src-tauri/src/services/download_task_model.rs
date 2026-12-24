//! aria2 下载任务模型（对齐 `lib/models/download_task.dart`）。
//!
//! `tellActive` / `tellWaiting` / `tellStopped` 的一行；一次取全 statusKeys 减少往返。
//! BT 任务的 `infoHash` 用于播放器「下载当前视频」去重。

use serde_json::{json, Value};

pub const STATUS_KEYS: &[&str] = &[
    "gid", "status", "totalLength", "completedLength", "downloadSpeed", "uploadSpeed",
    "connections", "numSeeders", "dir", "errorCode", "errorMessage", "files",
    "bittorrent", "infoHash",
];

fn i(v: &Value, key: &str) -> i64 {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_i64().unwrap_or_else(|| n.as_f64().unwrap_or(0.0) as i64),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn format_download_size(bytes: i64) -> String {
    if bytes <= 0 {
        return "0 B".into();
    }
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let text = if value >= 100.0 || unit == 0 {
        format!("{:.0}", value)
    } else {
        format!("{:.1}", value)
    };
    format!("{text} {}", UNITS[unit])
}

pub fn status_label(status: &str) -> String {
    match status {
        "active" => "下载中".into(),
        "waiting" => "等待中".into(),
        "paused" => "已暂停".into(),
        "complete" => "已完成".into(),
        "error" => "失败".into(),
        "removed" => "已移除".into(),
        _ => if status.is_empty() { "未知".into() } else { status.to_string() },
    }
}

pub fn parse_task(raw: &Value) -> Value {
    let mut file_name = String::new();
    if let Some(first) = raw.get("files").and_then(Value::as_array).and_then(|a| a.first()) {
        file_name = s(first, "path").to_string();
    }
    let mut torrent_name = String::new();
    if let Some(bt) = raw.get("bittorrent").and_then(Value::as_object) {
        if let Some(info) = bt.get("info") {
            torrent_name = s(info, "name").to_string();
        }
    }
    if !torrent_name.trim().is_empty() {
        file_name = torrent_name;
    }
    let status = s(raw, "status").to_string();
    let title = {
        let base = file_name.trim().rsplit(['/', '\\']).next().unwrap_or("").trim();
        if !base.is_empty() {
            base.to_string()
        } else if !raw.get("bittorrent").and_then(Value::as_object).map(|m| m.is_empty()).unwrap_or(true) {
            "磁力任务".into()
        } else {
            s(raw, "gid").to_string()
        }
    };
    let total = i(raw, "totalLength");
    let completed = i(raw, "completedLength");
    let progress = if total > 0 {
        (completed as f64 / total as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    json!({
        "gid": s(raw, "gid"),
        "status": status,
        "statusLabel": status_label(&status),
        "totalLength": total,
        "completedLength": completed,
        "downloadSpeed": i(raw, "downloadSpeed"),
        "uploadSpeed": i(raw, "uploadSpeed"),
        "connections": i(raw, "connections"),
        "seeders": i(raw, "numSeeders"),
        "dir": s(raw, "dir"),
        "fileName": file_name,
        "title": title,
        "errorCode": s(raw, "errorCode"),
        "errorMessage": s(raw, "errorMessage"),
        "isTorrent": raw.get("bittorrent").and_then(Value::as_object).map(|m| !m.is_empty()).unwrap_or(false),
        "infoHash": s(raw, "infoHash"),
        "progress": progress,
        "sizeText": format_download_size(total),
        "speedText": format!("{}/s", format_download_size(i(raw, "downloadSpeed"))),
        "isActive": status == "active",
        "isFinished": matches!(status.as_str(), "complete" | "error" | "removed"),
    })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "parseTask",
    };
    match action {
        "statusKeys" => json!({ "keys": STATUS_KEYS }),
        "statusLabel" => json!({ "label": status_label(s(q, "status")) }),
        "formatSize" => json!({ "text": format_download_size(i(q, "bytes")) }),
        "formatSpeed" => json!({ "text": format!("{}/s", format_download_size(i(q, "bytesPerSecond"))) }),
        _ => parse_task(q.get("task").unwrap_or(q)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_parse() {
        assert_eq!(format_download_size(0), "0 B");
        assert_eq!(format_download_size(1024), "1.0 KB");
        assert_eq!(format_download_size(1536), "1.5 KB");
        assert_eq!(format_download_size(1_288_490_188), "1.2 GB");
        assert_eq!(status_label("paused"), "已暂停");
        let raw = json!({
            "gid": "g1", "status": "active", "totalLength": "2000", "completedLength": 1000,
            "downloadSpeed": 512, "numSeeders": 3, "connections": 4,
            "files": [{ "path": "C:/downloads/a.mp4" }],
            "bittorrent": { "info": { "name": "影片" } }, "infoHash": "abcd"
        });
        let t = parse_task(&raw);
        assert_eq!(t["title"], "影片");
        assert_eq!(t["progress"], 0.5);
        assert_eq!(t["isTorrent"], true);
        assert_eq!(t["infoHash"], "abcd");
        assert_eq!(t["speedText"], "512 B/s");
    }
}
