//! 更新弹窗状态机（对齐 `lib/ui/widgets/update_dialog.dart`）。
//!
//! 下载中禁止重复起下载；取消请求只置位，由下载循环在安全点退出；
//! 下载成功记录 savedPath 并聚焦安装按钮；安装遇到权限需求时等待生命周期 resumed 再重试。

use serde_json::{json, Value};

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn format_bytes(value: i64) -> String {
    if value <= 0 {
        return "0 B".into();
    }
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = value as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    let text = if unit == 0 {
        format!("{:.0}", size)
    } else {
        format!("{:.1}", size)
    };
    format!("{text} {}", UNITS[unit])
}

pub fn progress_text(q: &Value) -> Value {
    let received = i(q, "received").max(0);
    let total = i(q, "total").max(0);
    let ratio = if total > 0 {
        Some((received as f64 / total as f64).clamp(0.0, 1.0))
    } else {
        None
    };
    let percent = ratio.map(|r| format!(" · {:.0}%", r * 100.0)).unwrap_or_default();
    let text = if total > 0 {
        format!("{} / {}{percent}", format_bytes(received), format_bytes(total))
    } else {
        format!("已下载 {}", format_bytes(received))
    };
    json!({ "ratio": ratio, "text": text })
}

pub fn download_gate(q: &Value) -> Value {
    if b(q, "downloading") {
        return json!({ "action": "none", "reason": "alreadyDownloading" });
    }
    if s(q, "downloadUrl").trim().is_empty() || b(q, "isWeb") {
        return json!({ "action": "openExternal", "url": s(q, "openUrl") });
    }
    json!({ "action": "startDownload", "total": i(q, "assetSize") })
}

/// 生命周期 resumed 且正在等待安装权限时，重新触发打开下载包。
pub fn resume_gate(q: &Value) -> Value {
    let resume = s(q, "lifecycle") == "resumed";
    let open = resume && b(q, "waitingForPermission") && b(q, "currentRoute");
    json!({ "retryInstall": open, "clearWaiting": open })
}

/// 更新状态转移：start / progress / cancel / done / error / open。
pub fn transition(q: &Value) -> Value {
    let event = s(q, "event");
    let mut st = q.get("state").cloned().unwrap_or_else(|| json!({
        "downloading": false, "opening": false, "cancelRequested": false,
        "received": 0, "total": 0, "savedPath": "", "error": "", "waitingForPermission": false,
    }));
    match event {
        "start" => {
            let gate = download_gate(q);
            if gate["action"] == "startDownload" {
                st["downloading"] = json!(true);
                st["cancelRequested"] = json!(false);
                st["received"] = json!(0);
                st["total"] = json!(gate["total"]);
                st["error"] = json!("");
                st["savedPath"] = json!("");
            }
            json!({ "state": st, "decision": gate })
        }
        "progress" => {
            st["received"] = json!(i(q, "received"));
            if i(q, "total") > 0 { st["total"] = json!(i(q, "total")); }
            json!({ "state": st, "decision": { "action": "render" } })
        }
        "cancel" => {
            st["cancelRequested"] = json!(true);
            json!({ "state": st, "decision": { "action": "cancelPending" } })
        }
        "done" => {
            st["downloading"] = json!(false);
            st["savedPath"] = json!(s(q, "savedPath"));
            json!({ "state": st, "decision": { "action": "focusInstall" } })
        }
        "cancelled" => {
            st["downloading"] = json!(false);
            st["cancelRequested"] = json!(false);
            json!({ "state": st, "decision": { "action": "idle" } })
        }
        "error" => {
            st["downloading"] = json!(false);
            st["error"] = json!(s(q, "message"));
            json!({ "state": st, "decision": { "action": "error" } })
        }
        _ => json!({ "state": st, "decision": { "action": "none" } }),
    }
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "transition",
    };
    match action {
        "formatBytes" => json!({ "text": format_bytes(i(q, "value")) }),
        "progressText" => progress_text(q),
        "downloadGate" => download_gate(q),
        "resumeGate" => resume_gate(q),
        _ => transition(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_gates() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(1_288_490_188), "1.2 GB");
        assert_eq!(download_gate(&json!({ "downloading": true }))["action"], "none");
        assert_eq!(download_gate(&json!({ "downloadUrl": "", "openUrl": "https://x" }))["action"], "openExternal");
        assert_eq!(resume_gate(&json!({ "lifecycle": "resumed", "waitingForPermission": true, "currentRoute": true }))["retryInstall"], true);
        let r = progress_text(&json!({ "received": 50, "total": 200 }));
        assert!(r["text"].as_str().unwrap().contains("25%"));
    }

    #[test]
    fn transition_lifecycle() {
        let s1 = transition(&json!({ "event": "start", "downloadUrl": "https://x/a.msi", "assetSize": 1000 }));
        assert_eq!(s1["state"]["downloading"], true);
        assert_eq!(s1["decision"]["action"], "startDownload");
        let s2 = transition(&json!({ "event": "done", "state": s1["state"], "savedPath": "C:/a.msi" }));
        assert_eq!(s2["state"]["downloading"], false);
        assert_eq!(s2["decision"]["action"], "focusInstall");
    }
}
