//! 本地 WebVTT 时间轴缩略图数据加载（对齐上游
//! `services/timeline_preview/local_vtt_io.dart` + `local_vtt_index.dart`）。
//!
//! 读取视频同目录 `<stem>.vtt` 与其中的同目录图片 cue，转换为 data URL 交给
//! 前端 `timeline-preview.ts` 解析与裁剪；只接受单段相对图片文件名。

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Serialize;
use std::{collections::HashMap, fs, path::{Path, PathBuf}};

const MAX_VTT_BYTES: u64 = 256 * 1024;
const MAX_IMAGE_BYTES: u64 = 128 * 1024;
const MAX_TOTAL_BYTES: usize = 6 * 1024 * 1024;
const MAX_IMAGES: usize = 300;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePreviewData {
    pub vtt: String,
    pub images: HashMap<String, String>,
}

pub fn vtt_file_name_for_video(video_path: &str) -> String {
    let name = Path::new(video_path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if name.is_empty() {
        return String::new();
    }
    let stem = match name.rfind('.') {
        Some(dot) if dot > 0 => &name[..dot],
        _ => name.as_str(),
    };
    if stem.is_empty() || stem == "." || stem == ".." {
        return String::new();
    }
    format!("{}.vtt", stem)
}

/// 仅接受同目录单段 jpg/jpeg/png/webp 文件名（对齐 sanitizeVttImagePath）。
pub fn sanitize_vtt_image_path(raw: &str) -> Option<String> {
    let t = raw.trim().split("#xywh=").next().unwrap_or("").trim();
    if t.is_empty() || t.contains('\0') || t.starts_with('/') || t.starts_with('\\') {
        return None;
    }
    let first_sep = t.find(['/', '\\']);
    if let Some(colon) = t.find(':') {
        if first_sep.map(|s| colon < s).unwrap_or(true) {
            return None;
        }
    }
    if t.split(['/', '\\']).any(|s| s == "..") {
        return None;
    }
    let parts: Vec<&str> = t.split(['/', '\\']).filter(|s| !s.is_empty() && *s != ".").collect();
    if parts.len() != 1 {
        return None;
    }
    let name = parts[0];
    let dot = name.rfind('.')?;
    if dot == 0 {
        return None;
    }
    let ext = name[dot + 1..].to_lowercase();
    if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp") {
        return None;
    }
    Some(name.to_string())
}

fn mime_for(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

pub fn load(video_path: &str) -> Option<TimelinePreviewData> {
    let video = Path::new(video_path);
    let dir = video.parent()?;
    let vtt_name = vtt_file_name_for_video(video_path);
    if vtt_name.is_empty() {
        return None;
    }
    let vtt_path: PathBuf = dir.join(vtt_name);
    let meta = fs::metadata(&vtt_path).ok()?;
    if meta.len() > MAX_VTT_BYTES {
        return None;
    }
    let vtt = fs::read_to_string(&vtt_path).ok()?;
    let mut data = TimelinePreviewData { vtt: vtt.clone(), images: HashMap::new() };
    let mut total = 0usize;
    // 收集 VTT 中引用的同目录图片 cue（前端按 cue 顺序匹配并按 #xywh 裁剪）。
    for token in vtt.split_whitespace() {
        if data.images.len() >= MAX_IMAGES {
            break;
        }
        let raw = token.split("#xywh=").next().unwrap_or(token);
        let name = match sanitize_vtt_image_path(raw) {
            Some(n) => n,
            None => continue,
        };
        if data.images.contains_key(&name) {
            continue;
        }
        let img_path = dir.join(&name);
        let m = match fs::metadata(&img_path) {
            Ok(m) if m.is_file() && m.len() <= MAX_IMAGE_BYTES => m,
            _ => continue,
        };
        if total + m.len() as usize > MAX_TOTAL_BYTES {
            continue;
        }
        if let Ok(bytes) = fs::read(&img_path) {
            total += bytes.len();
            let url = format!("data:{};base64,{}", mime_for(&name), STANDARD.encode(&bytes));
            data.images.insert(name, url);
        }
    }
    if data.images.is_empty() {
        None
    } else {
        Some(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vtt_name_and_image_safety() {
        assert_eq!(vtt_file_name_for_video("D:/movie/A.B.mp4"), "A.B.vtt");
        assert_eq!(sanitize_vtt_image_path("tile.jpg#xywh=0,0,160,90"), Some("tile.jpg".into()));
        assert_eq!(sanitize_vtt_image_path("../evil.png"), None);
        assert_eq!(sanitize_vtt_image_path("https://a.com/x.jpg"), None);
        assert_eq!(sanitize_vtt_image_path("C:/x.jpg"), None);
        assert_eq!(sanitize_vtt_image_path("sub/a.txt"), None);
    }
}
