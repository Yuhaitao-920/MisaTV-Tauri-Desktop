//! 对齐上游 `ui/widgets/offline_download/offline_record_tile.dart` 与
//! `models/download_task.dart`：离线记录状态徽章、校验标签、aria2 状态与体积/速度格式化。
use serde_json::{json, Value};

pub fn status_label(status: &str) -> &'static str {
    match status {
        "downloading" => "下载中",
        "paused" => "已暂停",
        "completed" => "已完成",
        "failed" => "下载失败",
        "cancelled" => "已取消",
        "queued" => "排队中",
        _ => "未知",
    }
}

pub fn status_icon(status: &str) -> &'static str {
    match status {
        "downloading" => "downloading",
        "paused" => "pause_circle",
        "completed" => "check_circle",
        "failed" => "error_outline",
        "cancelled" => "cancel_outlined",
        "queued" => "schedule",
        _ => "help_outline",
    }
}

/// 颜色语义槽位：primary / error / tertiary / secondary / muted。
pub fn status_color_slot(status: &str) -> &'static str {
    match status {
        "completed" | "downloading" => "primary",
        "failed" => "error",
        "paused" => "tertiary",
        "queued" => "secondary",
        "cancelled" => "muted",
        _ => "muted",
    }
}

pub fn verification_label(verification: &str) -> &'static str {
    match verification {
        "unverified" => "未校验",
        "verified" => "已校验",
        "failed" => "校验失败",
        _ => "未校验",
    }
}

pub fn format_download_size(bytes: i64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes <= 0 {
        return "0 B".to_string();
    }
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let text = if value >= 100.0 || unit == 0 {
        value.round().to_string()
    } else {
        format!("{value:.1}")
    };
    format!("{text} {}", UNITS[unit])
}

pub fn format_download_speed(bytes_per_second: i64) -> String {
    format!("{}/s", format_download_size(bytes_per_second))
}

pub fn aria2_status_label<'a>(status: &'a str) -> &'a str {
    match status {
        "active" => "下载中",
        "waiting" => "等待中",
        "paused" => "已暂停",
        "complete" => "已完成",
        "error" => "失败",
        "removed" => "已移除",
        "" => "未知",
        other => other,
    }
}

fn int_of(v: &Value) -> i64 {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(0),
        Value::String(s) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

pub fn aria2_task(q: &Value) -> Value {
    let gid = q.get("gid").and_then(Value::as_str).unwrap_or("");
    let status = q.get("status").and_then(Value::as_str).unwrap_or("");
    let total = int_of(q.get("totalLength").unwrap_or(&json!(0)));
    let completed = int_of(q.get("completedLength").unwrap_or(&json!(0)));
    let speed = int_of(q.get("downloadSpeed").unwrap_or(&json!(0)));
    let mut file_name = q
        .get("files")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|f| f.get("path"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let bt_name = q
        .get("bittorrent")
        .and_then(|b| b.get("info"))
        .and_then(|i| i.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if !bt_name.trim().is_empty() {
        file_name = bt_name.to_string();
    }
    let is_torrent = q
        .get("bittorrent")
        .and_then(Value::as_object)
        .map(|m| !m.is_empty())
        .unwrap_or(false);
    let base = file_name.rsplit(['\\', '/']).next().unwrap_or("").trim().to_string();
    let title = if !base.is_empty() {
        base
    } else if is_torrent {
        "磁力任务".to_string()
    } else {
        gid.to_string()
    };
    let progress = if total <= 0 {
        0.0
    } else {
        (completed as f64 / total as f64).clamp(0.0, 1.0)
    };
    json!({
        "gid": gid,
        "status": status,
        "statusLabel": aria2_status_label(status),
        "title": title,
        "totalLength": total,
        "completedLength": completed,
        "progress": progress,
        "sizeText": format_download_size(total),
        "speedText": format_download_speed(speed),
        "isActive": status == "active",
        "isWaiting": status == "waiting",
        "isPaused": status == "paused",
        "isComplete": status == "complete",
        "isError": status == "error",
        "isFinished": status == "complete" || status == "error" || status == "removed",
    })
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("tile");
    let status = q.get("status").and_then(Value::as_str).unwrap_or("");
    match action {
        "statusLabel" => json!({ "label": status_label(status) }),
        "statusIcon" => json!({ "icon": status_icon(status) }),
        "statusColor" => json!({ "slot": status_color_slot(status) }),
        "verificationLabel" => json!({ "label": verification_label(status) }),
        "formatSize" => json!({ "text": format_download_size(q.get("bytes").and_then(Value::as_i64).unwrap_or(0)) }),
        "formatSpeed" => json!({ "text": format_download_speed(q.get("bytesPerSecond").and_then(Value::as_i64).unwrap_or(0)) }),
        "aria2Task" => aria2_task(q.get("task").unwrap_or(q)),
        _ => json!({
            "statusLabel": status_label(status),
            "statusIcon": status_icon(status),
            "statusColorSlot": status_color_slot(status),
            "verificationLabel": verification_label(
                q.get("verification").and_then(Value::as_str).unwrap_or("unverified")
            ),
            "sizeText": format_download_size(q.get("totalBytes").and_then(Value::as_i64).unwrap_or(0)),
            "speedText": format_download_speed(q.get("speed").and_then(Value::as_i64).unwrap_or(0)),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_mapping_matches_upstream() {
        assert_eq!(status_label("downloading"), "下载中");
        assert_eq!(status_label("queued"), "排队中");
        assert_eq!(status_icon("failed"), "error_outline");
        assert_eq!(status_color_slot("failed"), "error");
        assert_eq!(status_color_slot("cancelled"), "muted");
        assert_eq!(verification_label("verified"), "已校验");
        assert_eq!(verification_label("failed"), "校验失败");
    }

    #[test]
    fn format_size_and_speed() {
        assert_eq!(format_download_size(0), "0 B");
        assert_eq!(format_download_size(1024), "1.0 KB");
        assert_eq!(format_download_size(1536), "1.5 KB");
        assert_eq!(format_download_size(1_288_490_188), "1.2 GB");
        assert_eq!(format_download_speed(1024), "1.0 KB/s");
    }

    #[test]
    fn aria2_task_prefers_torrent_name_and_computes_progress() {
        let t = aria2_task(&json!({
            "gid": "g1", "status": "active", "totalLength": "1000", "completedLength": 250,
            "downloadSpeed": "512",
            "files": [{"path": "/tmp/a.mp4"}],
            "bittorrent": {"info": {"name": "电影合集/第1集.mkv"}}
        }));
        assert_eq!(t["title"], "第1集.mkv");
        assert_eq!(t["statusLabel"], "下载中");
        assert_eq!(t["progress"], 0.25);
        assert_eq!(t["speedText"], "512 B/s");
        assert_eq!(t["isFinished"], false);
    }
}
