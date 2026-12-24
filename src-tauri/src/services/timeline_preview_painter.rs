//! 对齐上游 `ui/widgets/timeline_preview/timeline_preview_painter.dart`：
//! 进度条轨道几何与标记（书签/章节/片头结束/片尾开始）的形状、颜色与上限。
use serde_json::{json, Value};

pub const MAX_MARKS: usize = 512;
pub const MARK_RADIUS: f64 = 3.5;

fn style_for(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "bookmark" => ("circle", "#FFC107"),
        "chapter" => ("diamond", "#4DD0E1"),
        "introEnd" => ("triangle", "#66BB6A"),
        "outroStart" => ("square", "#E040FB"),
        _ => ("circle", "#FFC107"),
    }
}

pub fn describe_track(q: &Value) -> Value {
    let empty = json!({
        "visible": false, "trackStart": 0.0, "trackEnd": 0.0, "centerY": 0.0, "marks": [],
    });
    let width = q.get("width").and_then(Value::as_f64).unwrap_or(0.0);
    let height = q.get("height").and_then(Value::as_f64).unwrap_or(0.0);
    let inset = q.get("trackInset").and_then(Value::as_f64).unwrap_or(0.0);
    let duration_us = q.get("durationUs").and_then(Value::as_i64).unwrap_or(0);
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return empty;
    }
    if duration_us <= 0 {
        return empty;
    }
    if !inset.is_finite() || inset < 0.0 || inset > width / 2.0 {
        return empty;
    }
    let start = inset;
    let end = width - inset;
    if end - start <= 0.0 {
        return empty;
    }
    let center_y = (height / 2.0).clamp(0.0, height);
    let mut resolved = Vec::new();
    let marks = q.get("marks").and_then(Value::as_array).cloned().unwrap_or_default();
    for mark in marks {
        let at_us = mark.get("atUs").and_then(Value::as_i64).unwrap_or(-1);
        let kind = mark.get("kind").and_then(Value::as_str).unwrap_or("bookmark");
        if at_us < 0 || at_us > duration_us {
            continue;
        }
        let ratio = (at_us as f64 / duration_us as f64).clamp(0.0, 1.0);
        let x = (start + (end - start) * ratio).clamp(0.0, width);
        let (shape, color) = style_for(kind);
        resolved.push(json!({
            "x": x, "y": center_y, "kind": kind, "shape": shape, "color": color,
        }));
        if resolved.len() >= MAX_MARKS {
            break;
        }
    }
    json!({
        "visible": true,
        "trackStart": start,
        "trackEnd": end,
        "centerY": center_y,
        "radius": (height / 4.0).clamp(1.0, MARK_RADIUS),
        "marks": resolved,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("describeTrack");
    match action {
        "styleFor" => {
            let kind = q.get("kind").and_then(Value::as_str).unwrap_or("");
            let (shape, color) = style_for(kind);
            json!({ "shape": shape, "color": color })
        }
        _ => describe_track(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_size_or_inset_hides_track() {
        assert_eq!(describe_track(&json!({"width": 0, "height": 10, "trackInset": 0, "durationUs": 1000}))["visible"], false);
        assert_eq!(describe_track(&json!({"width": 100, "height": 10, "trackInset": 60, "durationUs": 1000}))["visible"], false);
        assert_eq!(describe_track(&json!({"width": 100, "height": 10, "trackInset": 5, "durationUs": 0}))["visible"], false);
    }

    #[test]
    fn marks_resolve_to_track_positions_with_upstream_style() {
        let r = describe_track(&json!({
            "width": 200, "height": 20, "trackInset": 10, "durationUs": 1000,
            "marks": [
                {"atUs": 0, "kind": "bookmark"},
                {"atUs": 500, "kind": "chapter"},
                {"atUs": 750, "kind": "introEnd"},
                {"atUs": 1000, "kind": "outroStart"},
                {"atUs": 1001, "kind": "bookmark"},
                {"atUs": -1, "kind": "bookmark"}
            ]
        }));
        assert_eq!(r["visible"], true);
        assert_eq!(r["trackStart"], 10.0);
        assert_eq!(r["trackEnd"], 190.0);
        assert_eq!(r["centerY"], 10.0);
        assert_eq!(r["radius"], 3.5);
        let marks = r["marks"].as_array().unwrap();
        assert_eq!(marks.len(), 4);
        assert_eq!(marks[0]["x"], 10.0);
        assert_eq!(marks[0]["shape"], "circle");
        assert_eq!(marks[1]["shape"], "diamond");
        assert_eq!(marks[1]["color"], "#4DD0E1");
        assert_eq!(marks[2]["shape"], "triangle");
        assert_eq!(marks[3]["shape"], "square");
        assert_eq!(marks[3]["x"], 190.0);
    }
}
