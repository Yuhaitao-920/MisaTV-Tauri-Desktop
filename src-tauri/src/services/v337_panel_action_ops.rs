//! v3.37 面板真实执行决策层（纯决策，无 IO）。
//! 把 v3.36 的 12 个面板从「toast 占位」升级为真实可落盘行为：
//! 对照上游 `lib/ui/widgets/import_sheet.dart`、`lib/services/player/player_assistant_prefs.dart`、
//! `lib/services/danmaku/danmaku_settings.dart`、`lib/services/download/download_scope.dart`、
//! `lib/services/playback/playback_progress.dart`、`lib/services/viewer/progress_merge.dart`、
//! `lib/services/diagnostics/play_diagnosis.dart`、`lib/services/source/source_ranking.dart`。

use serde_json::{json, Value};
use std::collections::BTreeSet;

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn f(v: &Value, key: &str, fallback: f64) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(fallback)
}

fn i(v: &Value, key: &str, fallback: i64) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(fallback)
}

fn b(v: &Value, key: &str, fallback: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(fallback)
}

fn arr<'a>(v: &'a Value, key: &str) -> Vec<&'a Value> {
    v.get(key).and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default()
}

/// 上游 `kDefaultChromeOrder` 的桌面按钮标识（对齐 lib/services/player/player_assistant_prefs.dart）。
pub const DEFAULT_CHROME_ORDER: &[&str] = &[
    "episodes", "lines", "quality", "danmaku", "subtitles", "audio", "skip",
    "details", "diagnosis", "speed", "settings", "refresh", "volume",
];

/// 默认按钮标题（面板展示用）。
pub const DEFAULT_CHROME_LABELS: &[(&str, &str)] = &[
    ("episodes", "选集"),
    ("lines", "播放线路"),
    ("quality", "画质"),
    ("danmaku", "弹幕设置"),
    ("subtitles", "字幕"),
    ("audio", "音轨"),
    ("skip", "跳过片头片尾"),
    ("details", "影片详情"),
    ("diagnosis", "播放诊断"),
    ("speed", "播放速度"),
    ("settings", "播放设置"),
    ("refresh", "刷新（重新取流）"),
    ("volume", "音量"),
];

/// 上游 `PlayerChromePrefs.effectiveOrder`：去重、缺项补末尾、设置入口永不隐藏。
pub fn normalize_chrome(config: &Value) -> Value {
    let mut order: Vec<String> = Vec::new();
    for item in arr(config, "order") {
        let id = item.as_str().unwrap_or("").trim().to_string();
        if !id.is_empty() && !order.contains(&id) {
            order.push(id);
        }
    }
    for &id in DEFAULT_CHROME_ORDER {
        if !order.iter().any(|x| x == id) {
            order.push(id.to_string());
        }
    }
    let hidden: BTreeSet<String> = arr(config, "hidden")
        .into_iter()
        .filter_map(|x| x.as_str().map(|v| v.trim().to_string()))
        .filter(|x| !x.is_empty())
        .collect();
    let pinned: BTreeSet<String> = arr(config, "pinned")
        .into_iter()
        .filter_map(|x| x.as_str().map(|v| v.trim().to_string()))
        .filter(|x| !x.is_empty())
        .collect();
    let visible: Vec<String> = order
        .iter()
        .filter(|id| id.as_str() != "settings" && !hidden.contains(id.as_str()))
        .cloned()
        .collect();
    let mut buttons = Vec::new();
    for id in &order {
        let label = DEFAULT_CHROME_LABELS
            .iter()
            .find(|(k, _)| *k == id.as_str())
            .map(|(_, l)| *l)
            .unwrap_or(id.as_str());
        buttons.push(json!({
            "id": id,
            "label": label,
            "visible": id == "settings" || !hidden.contains(id.as_str()),
            "pinned": pinned.contains(id.as_str()),
        }));
    }
    json!({
        "order": order,
        "hidden": hidden.into_iter().collect::<Vec<_>>(),
        "pinned": pinned.into_iter().collect::<Vec<_>>(),
        "visibleOrder": visible,
        "buttons": buttons,
    })
}

/// 上游 `DanmakuSettings.fromJson` / `copyWith` 的归一化口径。
/// area 0.1..1.0、opacity 0..1、fontSize 20..200、offset 秒（可正可负）。
pub fn normalize_danmaku(raw: &Value) -> Value {
    let area = (f(raw, "area", 1.0)).clamp(0.1, 1.0);
    let opacity = (f(raw, "opacity", 0.85)).clamp(0.0, 1.0);
    let offset = (f(raw, "offset", 0.0)).clamp(-600.0, 600.0);
    let font_size = (f(raw, "fontSize", 36.0)).clamp(20.0, 200.0);
    let mut words: Vec<String> = Vec::new();
    for w in arr(raw, "words") {
        if let Some(text) = w.as_str() {
            let t = text.trim();
            if !t.is_empty() && !words.iter().any(|x| x == t) {
                words.push(t.to_string());
            }
        }
    }
    json!({
        "area": area,
        "opacity": opacity,
        "offset": offset,
        "fontSize": font_size,
        "words": words,
        "regexWords": words.iter().filter(|w| w.starts_with('/') && w.ends_with('/') && w.len() > 2).count(),
    })
}

/// 导入前预览变更：按上游 `import_sheet.dart` 输出新增 / 删除 / 修改的源。
/// `current` 与 `incoming` 均为 `{ "sites": [{"name","api",...}], "liveChannels": [{"name","url",...}] }`。
pub fn import_diff(current: &Value, incoming: &Value) -> Value {
    let mut diff = json!({ "added": [], "removed": [], "changed": [], "unchanged": 0 });
    for (kind, id_key) in [("sites", "api"), ("liveChannels", "url")] {
        let cur = arr(current, kind);
        let inc = arr(incoming, kind);
        let cur_map: std::collections::BTreeMap<String, &Value> = cur
            .into_iter()
            .filter_map(|x| {
                let n = s(x, "name");
                if n.is_empty() { None } else { Some((n, x)) }
            })
            .collect();
        let inc_map: std::collections::BTreeMap<String, &Value> = inc
            .into_iter()
            .filter_map(|x| {
                let n = s(x, "name");
                if n.is_empty() { None } else { Some((n, x)) }
            })
            .collect();
        let mut added = Vec::new();
        let mut removed = Vec::new();
        let mut changed = Vec::new();
        let mut unchanged = 0i64;
        for (name, item) in &inc_map {
            match cur_map.get(name) {
                None => added.push(json!({ "kind": kind, "name": name, "url": s(item, id_key) })),
                Some(old) => {
                    if s(old, id_key) != s(item, id_key) {
                        changed.push(json!({
                            "kind": kind, "name": name,
                            "from": s(old, id_key), "to": s(item, id_key)
                        }));
                    } else {
                        unchanged += 1;
                    }
                }
            }
        }
        for name in cur_map.keys() {
            if !inc_map.contains_key(name) {
                removed.push(json!({ "kind": kind, "name": name }));
            }
        }
        diff["added"].as_array_mut().unwrap().extend(added);
        diff["removed"].as_array_mut().unwrap().extend(removed);
        diff["changed"].as_array_mut().unwrap().extend(changed);
        diff["unchanged"] = json!(diff["unchanged"].as_i64().unwrap_or(0) + unchanged);
    }
    diff["summary"] = json!(format!(
        "新增 {} · 删除 {} · 修改 {} · 未变 {}",
        diff["added"].as_array().map(|a| a.len()).unwrap_or(0),
        diff["removed"].as_array().map(|a| a.len()).unwrap_or(0),
        diff["changed"].as_array().map(|a| a.len()).unwrap_or(0),
        diff["unchanged"]
    ));
    diff
}

/// 订阅快照：自动保存上一版本 + 回滚前对比（对齐上游 `sync/subscription_links.dart`）。
pub fn build_snapshot(sites: &Value, live_channels: &Value, spider_url: &str) -> Value {
    json!({
        "at": now_ms(),
        "spiderUrl": spider_url,
        "sites": sites,
        "liveChannels": live_channels,
    })
}

pub fn snapshot_diff(old: &Value, new: &Value) -> Value {
    let old_names: BTreeSet<String> = arr(old, "sites")
        .into_iter()
        .map(|x| s(x, "name"))
        .filter(|n| !n.is_empty())
        .collect();
    let new_names: BTreeSet<String> = arr(new, "sites")
        .into_iter()
        .map(|x| s(x, "name"))
        .filter(|n| !n.is_empty())
        .collect();
    let added: Vec<String> = new_names.difference(&old_names).cloned().collect();
    let removed: Vec<String> = old_names.difference(&new_names).cloned().collect();
    json!({
        "added": added,
        "removed": removed,
        "spiderUrlChanged": s(old, "spiderUrl") != s(new, "spiderUrl"),
        "hasChanges": !added.is_empty() || !removed.is_empty() || s(old, "spiderUrl") != s(new, "spiderUrl"),
    })
}

/// 真实书签：使用播放进度（毫秒）而非墙钟时间，保留片长与百分比（对齐上游 `VideoBookmark`）。
pub fn build_bookmark(name: &str, position_ms: i64, duration_ms: i64) -> Value {
    let name = name.trim();
    let name = if name.is_empty() { "书签" } else { name };
    let pos = position_ms.max(0);
    let dur = duration_ms.max(0);
    let percent = if dur > 0 { ((pos as f64 / dur as f64) * 1000.0).round() / 10.0 } else { 0.0 };
    json!({
        "name": name,
        "positionMs": pos,
        "durationMs": dur,
        "percent": percent,
        "at": now_ms(),
    })
}

/// 下载更多操作真实执行计划（对齐上游 `offline_record_tile.dart` / `download_scope.dart`）。
pub fn download_action_plan(action: &str, record: &Value, member_id: &str) -> Value {
    let id = s(record, "id");
    let url = s(record, "url");
    let title = s(record, "title");
    let member = if member_id.trim().is_empty() { "viewer-default" } else { member_id.trim() };
    match action {
        "修复" => json!({
            "ok": !id.is_empty(), "op": "redownload", "id": id,
            "reason": "先移除损坏记录再按原地址重新下载", "memberId": member,
        }),
        "重新下载" | "重试下载" => json!({
            "ok": !url.is_empty(), "op": "redownload", "id": id, "url": url, "title": title,
            "memberId": member,
        }),
        "重新授权" => json!({
            "ok": !url.is_empty(), "op": "refreshCookie", "id": id, "url": url,
            "memberId": member,
        }),
        "认领到当前成员" => json!({
            "ok": !id.is_empty(), "op": "claim", "id": id, "memberId": member,
        }),
        "删除托管副本（保留记录）" => json!({
            "ok": !id.is_empty(), "op": "cancel", "id": id, "memberId": member,
        }),
        "仅移除记录（保留文件）" => json!({
            "ok": !id.is_empty(), "op": "removeRecord", "id": id, "memberId": member,
        }),
        _ => json!({ "ok": false, "op": "noop", "error": "unknown download action" }),
    }
}

/// 画质硬筛选（对齐上游 `source_ranking.dart` / `source_clarity_resolution_filter.dart`）：
/// `hard = false` 时仅软排序；`hard = true` 时跳过低于偏好清晰度的候选。
pub fn quality_filter(preference: &str, hard: bool, candidates: &[Value]) -> Value {
    let rank = |c: &Value| -> i64 {
        match s(c, "quality").to_ascii_lowercase().as_str() {
            "4k" | "2160p" => 4,
            "1080p" | "fhd" | "蓝光" => 3,
            "720p" | "hd" | "超清" => 2,
            "480p" | "sd" | "高清" => 1,
            _ => 0,
        }
    };
    let min = match preference.to_ascii_lowercase().as_str() {
        "4k" | "2160p" => 4,
        "1080p" | "fhd" | "蓝光" => 3,
        "720p" | "hd" | "超清" => 2,
        "480p" | "sd" | "高清" => 1,
        _ => 0,
    };
    let mut sorted: Vec<Value> = candidates.to_vec();
    sorted.sort_by(|a, b| rank(b).cmp(&rank(a)));
    let kept: Vec<Value> = if hard {
        sorted.into_iter().filter(|c| rank(c) >= min).collect()
    } else {
        sorted
    };
    json!({
        "preference": preference,
        "hard": hard,
        "total": candidates.len(),
        "kept": kept.len(),
        "skipped": candidates.len().saturating_sub(kept.len()),
        "candidates": kept,
    })
}

/// 诊断样本归一化（对齐上游 `play_diagnosis.dart`）：只保留匿名阶段与相对耗时。
pub fn diagnosis_stages(records: &[Value]) -> Value {
    let mut stages: Vec<Value> = Vec::new();
    for r in records {
        let name = s(r, "stage");
        if name.is_empty() { continue; }
        stages.push(json!({
            "name": name,
            "ms": i(r, "elapsedMs", 0).max(0),
            "ok": b(r, "ok", true),
        }));
    }
    let total: i64 = stages.iter().filter_map(|x| x["ms"].as_i64()).sum();
    json!({ "stages": stages, "totalMs": total, "count": stages.len() })
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action").as_str() {
        "chromeConfig" => normalize_chrome(q.get("config").unwrap_or(&Value::Null)),
        "danmakuSettings" => normalize_danmaku(q.get("settings").unwrap_or(&Value::Null)),
        "importDiff" => import_diff(
            q.get("current").unwrap_or(&Value::Null),
            q.get("incoming").unwrap_or(&Value::Null),
        ),
        "buildSnapshot" => build_snapshot(
            q.get("sites").unwrap_or(&Value::Null),
            q.get("liveChannels").unwrap_or(&Value::Null),
            &s(q, "spiderUrl"),
        ),
        "snapshotDiff" => snapshot_diff(
            q.get("old").unwrap_or(&Value::Null),
            q.get("new").unwrap_or(&Value::Null),
        ),
        "buildBookmark" => build_bookmark(
            &s(q, "name"),
            i(q, "positionMs", 0),
            i(q, "durationMs", 0),
        ),
        "downloadActionPlan" => download_action_plan(
            &s(q, "actionName"),
            q.get("record").unwrap_or(&Value::Null),
            &s(q, "memberId"),
        ),
        "qualityFilter" => {
            let list: Vec<Value> = arr(q, "candidates").into_iter().cloned().collect();
            quality_filter(&s(q, "preference"), b(q, "hard", false), &list)
        }
        "diagnosisStages" => {
            let list: Vec<Value> = arr(q, "records").into_iter().cloned().collect();
            diagnosis_stages(&list)
        }
        _ => json!({ "ok": false, "error": "unknown v337 action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chrome_effective_order_never_drops_settings() {
        let out = normalize_chrome(&json!({
            "order": ["speed", "speed", "danmaku"],
            "hidden": ["settings", "danmaku"],
            "pinned": ["speed"],
        }));
        let order = out["order"].as_array().unwrap();
        assert_eq!(order.len(), DEFAULT_CHROME_ORDER.len());
        assert_eq!(out["visibleOrder"].as_array().unwrap().contains(&json!("settings")), false);
        assert_eq!(out["buttons"].as_array().unwrap().iter().find(|x| x["id"] == "settings").unwrap()["visible"], true);
        assert_eq!(out["buttons"].as_array().unwrap().iter().find(|x| x["id"] == "speed").unwrap()["pinned"], true);
    }

    #[test]
    fn danmaku_settings_clamp_and_dedupe() {
        let out = normalize_danmaku(&json!({
            "area": 2.0, "opacity": -1.0, "offset": 9999.0,
            "fontSize": 10.0, "words": ["广告", "/^赞助/", "广告"]
        }));
        assert_eq!(out["area"], 1.0);
        assert_eq!(out["opacity"], 0.0);
        assert_eq!(out["offset"], 600.0);
        assert_eq!(out["fontSize"], 20.0);
        assert_eq!(out["words"], json!(["广告", "/^赞助/"]));
        assert_eq!(out["regexWords"], 1);
        assert_eq!(normalize_danmaku(&json!({}))["opacity"], 0.85);
    }

    #[test]
    fn import_diff_reports_added_removed_changed() {
        let cur = json!({ "sites": [
            {"name": "A", "api": "https://a"}, {"name": "B", "api": "https://b"}
        ] });
        let inc = json!({ "sites": [
            {"name": "A", "api": "https://a2"}, {"name": "C", "api": "https://c"}
        ] });
        let d = import_diff(&cur, &inc);
        assert_eq!(d["added"].as_array().unwrap().len(), 1);
        assert_eq!(d["removed"].as_array().unwrap().len(), 1);
        assert_eq!(d["changed"].as_array().unwrap().len(), 1);
        assert!(s(&d, "summary").contains("新增 1"));
    }

    #[test]
    fn snapshot_build_and_diff() {
        let a = build_snapshot(&json!([{"name": "A", "api": "https://a"}]), &json!([]), "https://old");
        let b = build_snapshot(&json!([{"name": "B", "api": "https://b"}]), &json!([]), "https://new");
        let d = snapshot_diff(&a, &b);
        assert_eq!(d["added"], json!(["B"]));
        assert_eq!(d["removed"], json!(["A"]));
        assert_eq!(d["spiderUrlChanged"], true);
        assert_eq!(snapshot_diff(&a, &a)["hasChanges"], false);
    }

    #[test]
    fn bookmark_uses_position_not_wallclock() {
        let bm = build_bookmark("  ", 90_000, 180_000);
        assert_eq!(bm["name"], "书签");
        assert_eq!(bm["positionMs"], 90_000);
        assert_eq!(bm["percent"], 50.0);
        assert_eq!(build_bookmark("A", 10, 0)["percent"], 0.0);
    }

    #[test]
    fn download_action_plans_are_actionable() {
        let rec = json!({ "id": "d1", "url": "https://x/1.mp4", "title": "EP1" });
        assert_eq!(download_action_plan("修复", &rec, "m1")["op"], "redownload");
        assert_eq!(download_action_plan("认领到当前成员", &rec, "m1")["memberId"], "m1");
        assert_eq!(download_action_plan("仅移除记录（保留文件）", &rec, "m1")["op"], "removeRecord");
        assert_eq!(download_action_plan("未知", &rec, "m1")["ok"], false);
    }

    #[test]
    fn quality_hard_filter_skips_below_preference() {
        let list = vec![json!({"quality": "480p"}), json!({"quality": "1080p"}), json!({"quality": "4k"})];
        let soft = quality_filter("1080p", false, &list);
        assert_eq!(soft["kept"], 3);
        assert_eq!(soft["candidates"][0]["quality"], "4k");
        let hard = quality_filter("1080p", true, &list);
        assert_eq!(hard["kept"], 2);
        assert_eq!(hard["skipped"], 1);
    }

    #[test]
    fn diagnosis_stages_summarizes_redacted_timing() {
        let out = diagnosis_stages(&[
            json!({"stage": "spider", "elapsedMs": 120, "ok": true}),
            json!({"stage": "parse", "elapsedMs": 80, "ok": false}),
        ]);
        assert_eq!(out["count"], 2);
        assert_eq!(out["totalMs"], 200);
    }

    #[test]
    fn handle_dispatch_all_v337_actions() {
        for action in [
            "chromeConfig", "danmakuSettings", "importDiff", "buildSnapshot",
            "snapshotDiff", "buildBookmark", "downloadActionPlan", "qualityFilter",
            "diagnosisStages",
        ] {
            let r = handle(&json!({ "action": action }));
            assert_ne!(r["error"], "unknown v337 action", "action {action}");
        }
        assert_eq!(handle(&json!({ "action": "none" }))["ok"], false);
    }
}
