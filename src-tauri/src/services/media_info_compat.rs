//! 媒体信息兼容归一（对齐上游 `lib/services/player/media_info_compat_io.dart`）。
//!
//! 将 fvp / mpv 的轨道信息归一为统一的 `CompatMediaInfo`，
//! 轨道索引缺省时按该类型出现顺序补齐，metadata 全部转字符串，异常输入返回 `null`。

use serde_json::{json, Map, Value};

fn as_i64(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn as_f64(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn as_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn map_of(raw: Option<&Value>) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(obj) = raw.and_then(Value::as_object) {
        for (k, v) in obj {
            out.insert(k.clone(), json!(as_str(Some(v))));
        }
    }
    out
}

fn stream_of(item: &Value, fallback_index: usize, kind: &str) -> Value {
    let codec_obj = item.get("codec").filter(|v| v.is_object());
    let pick = |key: &str| -> Option<&Value> {
        codec_obj
            .and_then(|c| c.get(key))
            .or_else(|| item.get(key))
    };
    let index = if let Some(i) = item.get("index").and_then(Value::as_i64) {
        i
    } else {
        fallback_index as i64
    };
    let mut codec = as_str(pick("codec"));
    if codec.is_empty() {
        codec = as_str(item.get("codec"));
    }
    if codec.is_empty() {
        codec = as_str(item.get("codecName"));
    }
    let channels = as_i64(pick("channels"));
    let width = as_i64(pick("width"));
    let height = as_i64(pick("height"));
    let frame_rate = as_f64(pick("frameRate").or_else(|| item.get("fps")));
    json!({
        "index": index,
        "codec": codec,
        "channels": if kind == "audio" { channels } else { 0 },
        "width": if kind == "audio" { 0 } else { width },
        "height": if kind == "audio" { 0 } else { height },
        "frameRate": if kind == "subtitle" { 0.0 } else { frame_rate },
        "metadata": Value::Object(map_of(item.get("metadata"))),
    })
}

fn list_of(raw: Option<&Value>, kind: &str) -> Vec<Value> {
    let mut out = Vec::new();
    if let Some(items) = raw.and_then(Value::as_array) {
        for (i, item) in items.iter().enumerate() {
            if item.is_object() {
                out.push(stream_of(item, i, kind));
            }
        }
    }
    out
}

pub fn compat_media_info(raw: &Value) -> Option<Value> {
    if !raw.is_object() {
        return None;
    }
    let video = list_of(raw.get("video"), "video");
    let audio = list_of(raw.get("audio"), "audio");
    let subtitle = list_of(raw.get("subtitle"), "subtitle");
    Some(json!({
        "bitRate": as_i64(raw.get("bitRate").or_else(|| raw.get("bitrate"))),
        "format": as_str(raw.get("format")),
        "video": video,
        "audio": audio,
        "subtitle": subtitle,
    }))
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "compatMediaInfo" => match compat_media_info(q.get("raw").unwrap_or(&Value::Null)) {
            Some(v) => json!({ "ok": true, "info": v }),
            None => json!({ "ok": false, "info": Value::Null }),
        },
        _ => json!({ "error": "unknown media_info_compat action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fvp_shaped_info() {
        let raw = json!({
            "bitRate": 4200000, "format": "mp4",
            "video": [{"index": 0, "codec": {"codec": "h264", "width": 1920, "height": 1080, "frameRate": 23.976}, "metadata": {"lang": "und"}}],
            "audio": [{"codec": {"codec": "aac", "channels": 2}}],
            "subtitle": [{"codec": {"codec": "ass"}}]
        });
        let info = compat_media_info(&raw).unwrap();
        assert_eq!(info["bitRate"], 4200000);
        assert_eq!(info["video"][0]["codec"], "h264");
        assert_eq!(info["video"][0]["width"], 1920);
        assert_eq!(info["audio"][0]["index"], 0);
        assert_eq!(info["audio"][0]["channels"], 2);
        assert_eq!(info["subtitle"][0]["frameRate"], 0.0);
        assert_eq!(info["video"][0]["metadata"]["lang"], "und");
    }

    #[test]
    fn mpv_track_list_shape() {
        let raw = json!({
            "video": [{"codec": "hevc", "width": 3840, "height": 2160, "fps": 60}],
            "audio": [{"codec": "flac", "channels": 6}]
        });
        let info = compat_media_info(&raw).unwrap();
        assert_eq!(info["video"][0]["codec"], "hevc");
        assert_eq!(info["video"][0]["frameRate"], 60.0);
        assert_eq!(info["audio"][0]["channels"], 6);
        assert_eq!(compat_media_info(&json!(null)), None);
    }
}
