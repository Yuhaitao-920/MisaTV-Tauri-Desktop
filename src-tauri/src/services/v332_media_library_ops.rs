//! 对齐上游 `services/media/media_library_index.dart`、`services/media/media_library_service.dart`、
//! `services/timeline_preview/media_server_timeline.dart`、`services/timeline_preview/timeline_preview_contract.dart`、
//! `services/timeline_preview/trickplay_timeline.dart`、`core/platform/video_window_fit.dart`。
//! 本地媒体库稳定 ID（FNV-1a 32）、播放意图、相对路径防逃逸、续播点、
//! 时间轴格式化与章节/Trickplay 计划、裁剪参数校验与视频宽高比。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn arr(v: &Value, key: &str) -> Vec<Value> {
    v.get(key).and_then(Value::as_array).cloned().unwrap_or_default()
}
fn obj(v: &Value, key: &str) -> Value {
    v.get(key).cloned().unwrap_or_else(|| json!({}))
}

/// 对齐 `_stableId`：32 位 FNV-1a，Web/VM/Rust 跨平台一致。
pub fn stable_id(prefix: &str, input: &str) -> String {
    let mut hash: u32 = 0x811c9dc5;
    for byte in input.encode_utf16() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(0x01000193);
    }
    format!("{prefix}{hash:08x}")
}

/// 对齐 `normalizeRelativePath`：拒绝绝对路径、盘符与 `..` 段。
pub fn normalize_relative_path(raw: &str) -> Option<String> {
    let value = raw.trim().replace('\\', "/");
    if value.is_empty() || value.starts_with('/') {
        return None;
    }
    if value.len() >= 2 && value.as_bytes()[1] == b':' && value.as_bytes()[0].is_ascii_alphabetic() {
        return None;
    }
    let parts: Vec<&str> = value.split('/').collect();
    if parts.iter().any(|p| *p == "..") {
        return None;
    }
    Some(parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/"))
}

/// 对齐 `buildFileKey`：`<rootKey>|<normalizedRelativePath>`，空 root 记 `legacy`。
pub fn build_file_key(root_key: &str, relative_path: &str) -> String {
    let root = root_key.trim();
    let root = if root.is_empty() { "legacy" } else { root };
    let relative = normalize_relative_path(relative_path)
        .unwrap_or_else(|| relative_path.trim().replace('\\', "/"));
    format!("{root}|{relative}")
}

/// 对齐 `buildMediaWorkId`。
pub fn build_media_work_id(library_id: &str, title: &str, year: i64) -> String {
    format!("library:{}:{}", library_id,
            stable_id("w", &format!("{}|{year}", title.trim().to_lowercase())))
}

/// 对齐 `buildStandaloneWorkId`。
pub fn build_standalone_work_id(library_id: &str, resource_ref: &str) -> String {
    format!("library:{}:s:{}", library_id, stable_id("s", resource_ref))
}

/// 对齐 `buildVersionId`。
pub fn build_version_id(file_key: &str) -> String {
    stable_id("v", &file_key.trim().to_lowercase())
}

/// 对齐 `buildMediaPlaybackIntent`：负起始时间钳 0，未指定 resumeMode 时按位置推断。
pub fn build_media_playback_intent(entry: &Value, library_id: &str, member_id: &str,
                                   request_id: &str, launched_at_ms: i64,
                                   start_position_ms: i64, resume_mode: Option<&str>,
                                   allow_record: bool, allow_report: bool,
                                   expected_duration_ms: Option<i64>) -> Value {
    let position = start_position_ms.max(0);
    let mode = resume_mode.map(str::to_string)
        .unwrap_or_else(|| if position > 0 { "resume".into() } else { "new".into() });
    json!({
        "requestId": request_id,
        "memberId": member_id,
        "scopeKind": "mediaLibrary",
        "mediaScopeId": library_id,
        "workId": s(entry, "workId"),
        "episodeToken": s(entry, "episodeToken"),
        "versionId": s(entry, "versionId"),
        "sourceKind": "mediaLibrary",
        "resourceRef": s(entry, "resourceRef"),
        "startPositionMs": position,
        "resumeMode": mode,
        "allowRecord": allow_record,
        "allowReport": allow_report,
        "launchedAtMs": launched_at_ms,
        "expectedDurationMs": expected_duration_ms,
    })
}

/// 对齐 `resolveMediaLibraryResume`：同 `media|<workId>` 键、同集、有效进度且未接近播完才给续播点。
pub fn resolve_media_library_resume(history: &[Value], work_id: &str, episode_token: &str) -> Option<Value> {
    let key = format!("media|{work_id}");
    for item in history {
        if s(item, "key") != key { continue; }
        if s(item, "episodeName") != episode_token { return None; }
        let position = i(item, "positionMs");
        let duration = i(item, "durationMs");
        if position <= 0 || duration <= 0 { return None; }
        if position as f64 >= duration as f64 * 0.97 { return None; }
        return Some(json!({"positionMs": position, "durationMs": duration}));
    }
    None
}

/// 对齐 `formatTimelineTime`：≥1 小时显示 `H:MM:SS`，否则 `M:SS`，目标值钳至 [0, duration]。
pub fn format_timeline_time(target_ms: i64, duration_ms: i64) -> String {
    let mut ms = target_ms.max(0);
    if duration_ms > 0 && ms > duration_ms {
        ms = duration_ms;
    }
    let total_seconds = ms / 1000;
    let two = |v: i64| if v < 10 { format!("0{v}") } else { v.to_string() };
    let seconds = total_seconds % 60;
    if duration_ms >= 3_600_000 {
        format!("{}:{}:{}", total_seconds / 3600, two((total_seconds / 60) % 60), two(seconds))
    } else {
        format!("{}:{}", total_seconds / 60, two(seconds))
    }
}

/// 对齐 `buildMediaServerTimelinePlan`：章节标记 + 缺图诊断 + Trickplay 决策。
pub fn build_media_server_timeline_plan(data: &Value, chapter_images: &Value) -> Value {
    let duration_ms = i(data, "durationMs");
    let mut issues = arr(data, "issues");
    let mut marks = Vec::new();
    let mut chapters = Vec::new();
    for ch in arr(data, "chapters") {
        if !b(&ch, "valid") || i(&ch, "startMs") >= duration_ms { continue; }
        let start = i(&ch, "startMs");
        let end = i(&ch, "endMs").min(duration_ms);
        if end <= start { continue; }
        marks.push(json!({"atMs": start, "kind": "chapter"}));
        let tag = s(&ch, "imageTag");
        let bytes = chapter_images.get(tag).and_then(Value::as_str).unwrap_or("");
        if !bytes.is_empty() {
            chapters.push(json!({"startMs": start, "endMs": end, "imageTag": tag}));
        }
    }
    let mut chapter_loader_ready = false;
    if !chapters.is_empty() {
        chapter_loader_ready = true;
    } else if b(data, "hasChapters") {
        issues.push("章节缺图，时间轴只保留时间点".into());
    }
    let trickplay = obj(data, "trickplay");
    let trickplay_ready = b(&trickplay, "valid") && duration_ms > 0 && b(&trickplay, "hasMetadata");
    json!({
        "issues": issues,
        "marks": marks,
        "chapters": chapters,
        "chapterLoaderReady": chapter_loader_ready,
        "trickplayLoaderReady": trickplay_ready,
        "durationMs": duration_ms,
    })
}

/// 对齐 `cropTimelineImage` 前置条件：非法裁剪矩形返回 null（不进入解码）。
pub fn crop_timeline_image(crop: &Value, max_width: i64, max_height: i64) -> Value {
    let width = i(crop, "width");
    let height = i(crop, "height");
    let x = i(crop, "x");
    let y = i(crop, "y");
    if width <= 0 || height <= 0 || x < 0 || y < 0 {
        return Value::Null;
    }
    json!({
        "cropX": x, "cropY": y, "cropWidth": width, "cropHeight": height,
        "maxWidth": max_width.max(1), "maxHeight": max_height.max(1),
    })
}

/// 对齐 `createTrickplayLoader` 的单位感知契约：按 sheet 网格与时长定位单帧坐标。
pub fn create_trickplay_loader(metadata: &Value, at_ms: i64, duration_ms: i64) -> Value {
    let columns = i(metadata, "columns").max(1);
    let rows = i(metadata, "rows").max(1);
    let count = (columns * rows).max(1);
    let interval = i(metadata, "intervalMs").max(1);
    let total_frames = if duration_ms <= 0 { 0 } else { ((duration_ms + interval - 1) / interval).min(count) };
    if total_frames <= 0 || at_ms < 0 {
        return Value::Null;
    }
    let index = (at_ms / interval).min(total_frames - 1);
    json!({
        "index": index,
        "sheetIndex": index / count,
        "column": index % columns,
        "row": (index % count) / columns,
        "tileWidth": i(metadata, "tileWidth"),
        "tileHeight": i(metadata, "tileHeight"),
    })
}

/// 对齐 `videoAspectOf`：宽高均大于 0 时返回宽高比，否则 0。
pub fn video_aspect_of(width: f64, height: f64) -> f64 {
    if width > 0.0 && height > 0.0 { width / height } else { 0.0 }
}

pub fn handle(q: &Value) -> Value {
    let entry = obj(q, "entry");
    match s(q, "action") {
        "stableId" => json!({"id": stable_id(s(q, "prefix"), s(q, "input"))}),
        "normalizeRelativePath" => json!({"path": normalize_relative_path(s(q, "raw"))}),
        "buildFileKey" => json!({"fileKey": build_file_key(s(q, "rootKey"), s(q, "relativePath"))}),
        "buildMediaWorkId" => json!({"workId": build_media_work_id(s(q, "libraryId"), s(q, "title"), i(q, "year"))}),
        "buildStandaloneWorkId" => json!({"workId": build_standalone_work_id(s(q, "libraryId"), s(q, "resourceRef"))}),
        "buildVersionId" => json!({"versionId": build_version_id(s(q, "fileKey"))}),
        "buildMediaPlaybackIntent" => build_media_playback_intent(
            &entry, s(q, "libraryId"), s(q, "memberId"), s(q, "requestId"),
            i(q, "launchedAtMs"), i(q, "startPositionMs"),
            q.get("resumeMode").and_then(Value::as_str),
            b(q, "allowRecord"), b(q, "allowReport"),
            q.get("expectedDurationMs").and_then(Value::as_i64),
        ),
        "resolveMediaLibraryResume" => json!({"resume": resolve_media_library_resume(&arr(q, "history"), s(q, "workId"), s(q, "episodeToken"))}),
        "formatTimelineTime" => json!({"text": format_timeline_time(i(q, "targetMs"), i(q, "durationMs"))}),
        "buildMediaServerTimelinePlan" => build_media_server_timeline_plan(&obj(q, "data"), &obj(q, "chapterImages")),
        "cropTimelineImage" => crop_timeline_image(&obj(q, "crop"), i(q, "maxWidth"), i(q, "maxHeight")),
        "createTrickplayLoader" => create_trickplay_loader(&obj(q, "metadata"), i(q, "atMs"), i(q, "durationMs")),
        "videoAspectOf" => json!({"aspect": video_aspect_of(f(q, "width"), f(q, "height"))}),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_ids_and_path_guard() {
        assert_eq!(stable_id("w", "abc|2026"), stable_id("w", "abc|2026"));
        assert_eq!(stable_id("v", "ROOT|A.MKV").len(), 9);
        assert_eq!(normalize_relative_path("a\\b/./c.mkv"), Some("a/b/./c.mkv".into()));
        assert_eq!(normalize_relative_path("../a"), None);
        assert_eq!(normalize_relative_path("C:/a"), None);
        assert_eq!(build_file_key("", "a/b.mkv"), "legacy|a/b.mkv");
        assert_eq!(build_media_work_id("lib", "Name", 2026), format!("library:lib:{}", stable_id("w", "name|2026")));
        assert_eq!(build_standalone_work_id("lib", "res"), format!("library:lib:s:{}", stable_id("s", "res")));
        assert_eq!(build_version_id("K|f"), stable_id("v", "k|f"));
    }

    #[test]
    fn playback_intent_and_resume_point() {
        let intent = build_media_playback_intent(&json!({"workId": "w1", "episodeToken": "e1", "versionId": "v1", "resourceRef": "r1"}),
                                                 "lib1", "m1", "req1", 1234, -5, None, true, false, Some(60000));
        assert_eq!(intent["startPositionMs"], 0);
        assert_eq!(intent["resumeMode"], "new");
        assert_eq!(intent["scopeKind"], "mediaLibrary");
        let history = vec![json!({"key": "media|w1", "episodeName": "e1", "positionMs": 10000, "durationMs": 60000})];
        assert_eq!(resolve_media_library_resume(&history, "w1", "e1").unwrap()["positionMs"], 10000);
        assert_eq!(resolve_media_library_resume(&history, "w1", "e2"), None);
        let near_end = vec![json!({"key": "media|w1", "episodeName": "e1", "positionMs": 59000, "durationMs": 60000})];
        assert_eq!(resolve_media_library_resume(&near_end, "w1", "e1"), None);
    }

    #[test]
    fn timeline_format_plan_crop_and_aspect() {
        assert_eq!(format_timeline_time(65000, 120000), "1:05");
        assert_eq!(format_timeline_time(3661000, 4000000), "1:01:01");
        assert_eq!(format_timeline_time(-1, 0), "0:00");
        let plan = build_media_server_timeline_plan(&json!({
            "durationMs": 10000, "issues": [], "hasChapters": true,
            "chapters": [{"valid": true, "startMs": 1000, "endMs": 3000, "imageTag": "t1"}],
            "trickplay": {"valid": true, "hasMetadata": true}
        }), &json!({}));
        assert_eq!(plan["marks"].as_array().unwrap().len(), 1);
        assert_eq!(plan["issues"][0], "章节缺图，时间轴只保留时间点");
        assert_eq!(plan["trickplayLoaderReady"], true);
        assert_eq!(crop_timeline_image(&json!({"x": 1, "y": 2, "width": 0, "height": 10}), 320, 180), Value::Null);
        let loader = create_trickplay_loader(&json!({"columns": 5, "rows": 5, "intervalMs": 1000, "tileWidth": 160, "tileHeight": 90}), 6500, 10000);
        assert_eq!(loader["index"], 6);
        assert_eq!(loader["column"], 1);
        assert_eq!(video_aspect_of(1920.0, 1080.0), 16.0 / 9.0);
        assert_eq!(video_aspect_of(0.0, 1080.0), 0.0);
    }
}
