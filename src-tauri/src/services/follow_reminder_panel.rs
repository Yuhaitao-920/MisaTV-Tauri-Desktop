//! 对齐上游 `ui/widgets/follow_reminders/follow_reminder_panel.dart`：
//! 追剧更新提醒面板（本地提醒默认关闭、静默时段、订阅作品、待发/已送达、儿童模式标题遮挡）。
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

pub fn trust_label(trust: &str) -> &'static str {
    match trust {
        "confirmed" => "可信排期",
        "estimated" => "预计排期",
        _ => "暂无排期（检测到新增）",
    }
}

pub fn panel(q: &Value) -> Value {
    let empty = json!({});
    let settings = q.get("settings").unwrap_or(&empty);
    let subs = q.get("subscriptions").and_then(Value::as_array).cloned().unwrap_or_default();
    let works = q.get("works").and_then(Value::as_array).cloned().unwrap_or_default();
    let pending = q.get("pending").and_then(Value::as_array).cloned().unwrap_or_default();
    let hint = q.get("hint").unwrap_or(&empty);
    let kids_mode = b(q, "kidsMode");
    let delivered = q.get("deliveredCount").and_then(Value::as_i64).unwrap_or(0);
    let enabled = b(settings, "enabled");
    let quiet = settings.get("quietHours").and_then(|qh| qh.get("enabled")).and_then(Value::as_bool).unwrap_or(false);

    let work_rows: Vec<Value> = works
        .iter()
        .map(|w| {
            let wid = s(w, "workId");
            let subscribed = subs.iter().any(|sub| s(sub, "workId") == wid);
            json!({
                "workId": wid,
                "title": if kids_mode { "已订阅作品" } else { s(w, "title") },
                "hasSchedule": b(w, "hasSchedule"),
                "scheduleHint": if b(w, "hasSchedule") { "" } else { "暂无排期 · 仍可订阅更新" },
                "subscribed": subscribed,
                "actionLabel": if subscribed { "已订阅" } else { "订阅" },
            })
        })
        .collect();

    let pending_rows: Vec<Value> = pending
        .iter()
        .map(|item| {
            let trust = item.get("schedule").and_then(|sc| sc.get("trust")).and_then(Value::as_str).unwrap_or("");
            json!({
                "key": s(item, "key"),
                "title": s(item, "title"),
                "body": format!("{} · {}", s(item, "body"), trust_label(trust)),
                "trustLabel": trust_label(trust),
            })
        })
        .collect();

    json!({
        "title": "更新提醒",
        "description": "本地提醒默认关闭；开启后只对已订阅作品的“可信新增剧集”提醒。",
        "enabled": enabled,
        "enabledLabel": if enabled { "已开启" } else { "已关闭" },
        "enabledAction": if enabled { "关闭" } else { "开启" },
        "hint": s(hint, "message"),
        "quietLabel": format!("静默时段（23:00–07:00，跨午夜）：{}", if quiet { "已开启" } else { "未开启" }),
        "worksTitle": "订阅作品更新",
        "worksEmptyHint": "暂无可订阅的作品",
        "works": work_rows,
        "summary": format!("待发提醒：{} 条 · 已送达：{} 条", pending.len(), delivered),
        "deliverLabel": "立即检查并发送",
        "deliveryMessage": s(q, "deliveryMessage"),
        "pending": pending_rows,
    })
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("panel") {
        "trustLabel" => json!({ "label": trust_label(s(q, "trust")) }),
        _ => panel(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_off_and_kids_mode_hides_titles() {
        let r = panel(&json!({
            "kidsMode": true,
            "works": [{"workId": "w1", "title": "某剧", "hasSchedule": false}]
        }));
        assert_eq!(r["enabledLabel"], "已关闭");
        assert_eq!(r["works"][0]["title"], "已订阅作品");
        assert_eq!(r["works"][0]["scheduleHint"], "暂无排期 · 仍可订阅更新");
        assert_eq!(r["works"][0]["actionLabel"], "订阅");
    }

    #[test]
    fn subscriptions_pending_and_quiet_hours() {
        let r = panel(&json!({
            "settings": {"enabled": true, "quietHours": {"enabled": true}},
            "subscriptions": [{"workId": "w1"}],
            "works": [{"workId": "w1", "title": "某剧", "hasSchedule": true}],
            "pending": [{"key": "k1", "title": "第3集", "body": "更新", "schedule": {"trust": "confirmed"}}],
            "deliveredCount": 7
        }));
        assert_eq!(r["enabledAction"], "关闭");
        assert!(r["quietLabel"].as_str().unwrap().contains("已开启"));
        assert_eq!(r["works"][0]["actionLabel"], "已订阅");
        assert_eq!(r["summary"], "待发提醒：1 条 · 已送达：7 条");
        assert_eq!(r["pending"][0]["trustLabel"], "可信排期");
    }

    #[test]
    fn trust_labels() {
        assert_eq!(trust_label("confirmed"), "可信排期");
        assert_eq!(trust_label("estimated"), "预计排期");
        assert_eq!(trust_label("none"), "暂无排期（检测到新增）");
    }
}
