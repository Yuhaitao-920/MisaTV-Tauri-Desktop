//! 视频帧截图清洗与唯一落盘（对齐上游 `lib/services/player/frame_capture.dart` +
//! `frame_storage_io.dart` + `frame_storage.dart`）。
//!
//! 只包含用户主动触发的截图；文件名不含片源地址/选集 URL，已存在时自动换名不覆盖。
//! 桌面播放器由 mpv 生成 PNG，本模块负责标题清洗、唯一命名与结果状态机。

use base64::Engine;
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

static URL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"https?://\S+").unwrap());
static BAD_CHARS_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"[\\/:*?"<>|\x00-\x1f]"#).unwrap());

/// 对齐上游 `sanitizeFrameTitle`：去 URL、非法文件名字符换 `_`、限 32 字符。
pub fn sanitize_frame_title(title: &str) -> String {
    let cleaned = URL_RE.replace_all(title, "");
    let cleaned = BAD_CHARS_RE.replace_all(&cleaned, "_").trim().to_string();
    if cleaned.is_empty() {
        return "frame".into();
    }
    cleaned.chars().take(32).collect()
}

/// 本地 civil-from-days 时间戳（毫秒，无 chrono 依赖），输出 `yyyyMMdd-HHmmss-mmm`。
fn stamp_from_epoch_ms(epoch_ms: i64) -> String {
    let local = epoch_ms.div_euclid(1000);
    let millis = epoch_ms.rem_euclid(1000);
    let days = local.div_euclid(86400);
    let rem = local.rem_euclid(86400);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}{m:02}{d:02}-{:02}{:02}{:02}-{millis:03}",
        rem / 3600,
        (rem / 60) % 60,
        rem % 60
    )
}

/// 在 `supportDir/screenshots` 下生成不重复的 PNG 路径（最多 100 次尝试）。
pub fn plan_frame_path(support_dir: &Path, title: &str, epoch_ms: i64, seq_start: i64) -> Option<PathBuf> {
    let dir = support_dir.join("screenshots");
    let safe = sanitize_frame_title(title);
    let stamp = stamp_from_epoch_ms(epoch_ms);
    for attempt in 0..100 {
        let seq = seq_start + attempt;
        let candidate = dir.join(format!("MisaTV_{safe}_{stamp}_{seq}.png"));
        if !candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

pub fn capture_result(ok: bool, path: Option<&str>, bytes: usize, error_code: &str, message: &str) -> Value {
    json!({
        "ok": ok,
        "path": path,
        "width": 0,
        "height": 0,
        "bytes": bytes,
        "errorCode": error_code,
        "message": message,
    })
}

fn write_png(support_dir: &Path, title: &str, png: &[u8], epoch_ms: i64, seq_start: i64) -> Value {
    if png.is_empty() || !png.starts_with(&[0x89, b'P', b'N', b'G']) {
        return capture_result(false, None, png.len(), "badData", "视频帧像素格式异常，未写出文件");
    }
    let target = match plan_frame_path(support_dir, title, epoch_ms, seq_start) {
        Some(p) => p,
        None => return capture_result(false, None, png.len(), "nameExhausted", "无法生成不重复的截图文件名"),
    };
    if let Some(parent) = target.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            return capture_result(false, None, png.len(), "writeFailed", &format!("写入截图文件失败：{e}"));
        }
    }
    match fs::write(&target, png) {
        Ok(()) => capture_result(true, Some(&target.to_string_lossy()), png.len(), "", ""),
        Err(e) => capture_result(false, None, png.len(), "writeFailed", &format!("写入截图文件失败，请检查磁盘空间与目录权限：{e}")),
    }
}

pub fn handle(q: &Value) -> Value {
    let support_dir = PathBuf::from(
        q.get("supportDir")
            .and_then(Value::as_str)
            .unwrap_or("."),
    );
    let title = q.get("title").and_then(Value::as_str).unwrap_or("");
    let epoch_ms = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    let seq_start = q.get("seq").and_then(Value::as_i64).unwrap_or(1);
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "sanitizeTitle" => json!(sanitize_frame_title(title)),
        "planPath" => match plan_frame_path(&support_dir, title, epoch_ms, seq_start) {
            Some(p) => json!({ "ok": true, "path": p.to_string_lossy().to_string() }),
            None => json!({ "ok": false, "errorCode": "nameExhausted", "message": "无法生成不重复的截图文件名" }),
        },
        "store" => {
            let png = if let Some(b64) = q.get("pngBase64").and_then(Value::as_str) {
                base64::engine::general_purpose::STANDARD.decode(b64).unwrap_or_default()
            } else if let Some(src) = q.get("sourcePath").and_then(Value::as_str) {
                fs::read(src).unwrap_or_default()
            } else {
                Vec::new()
            };
            write_png(&support_dir, title, &png, epoch_ms, seq_start)
        }
        _ => json!({ "error": "unknown frame_capture action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_title_rules() {
        assert_eq!(sanitize_frame_title("https://a.com/b.m3u8 第1集"), "第1集");
        assert_eq!(sanitize_frame_title("A/B:C*D?\"E<F>G|H"), "A_B_C_D__E_F_G_H");
        assert_eq!(sanitize_frame_title("   "), "frame");
        assert_eq!(sanitize_frame_title("一二三四五六七八九十甲乙丙丁戊己庚辛壬癸子丑寅卯辰巳午未申酉戌亥").chars().count(), 32);
    }

    #[test]
    fn plan_path_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("misatv_frame_test_{}", std::process::id()));
        let _ = fs::create_dir_all(dir.join("screenshots"));
        let p1 = plan_frame_path(&dir, "测试", 0, 1).unwrap();
        fs::write(&p1, b"png").unwrap();
        let p2 = plan_frame_path(&dir, "测试", 0, 1).unwrap();
        assert_ne!(p1, p2);
        assert!(p2.to_string_lossy().contains("MisaTV_测试_"));
        let _ = fs::remove_file(&p1);
    }

    #[test]
    fn result_uses_upstream_error_codes() {
        let r = capture_result(false, None, 0, "noFrame", "没有可捕获的视频帧");
        assert_eq!(r["errorCode"], "noFrame");
        assert_eq!(r["ok"], false);
    }
}
