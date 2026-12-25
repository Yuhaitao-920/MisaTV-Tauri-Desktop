//! 对齐上游 `models/video_download.dart`、`models/video_download_record.dart`、
//! `services/download/download_identity.dart`、`services/download/download_resume.dart`。
//! HLS 识别、Windows 文件名清洗、下载状态枚举归一化、旧记录迁移与成员可见性、文本 SHA-256。

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::download_identity::{canonical_episode_token, is_trusted_episode_token};

const DOWNLOAD_STATUSES: &[&str] = &["downloading", "paused", "completed", "failed", "cancelled", "queued"];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn arr(v: &Value, key: &str) -> Vec<Value> {
    v.get(key).and_then(Value::as_array).cloned().unwrap_or_default()
}

/// 对齐 `looksLikeHlsUrl`。
pub fn looks_like_hls_url(url: &str) -> bool {
    url.to_lowercase().contains("m3u8")
}

/// 对齐 `sanitizeDownloadFileName`：替换 Windows 禁用字符、压缩空白、去首尾点/空格、限 120 字符。
pub fn sanitize_download_file_name(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if matches!(ch, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || (ch as u32) < 0x20 {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    let collapsed: String = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut text = collapsed.trim().to_string();
    while text.ends_with('.') || text.ends_with(' ') {
        text = text[..text.len() - 1].trim_end().to_string();
    }
    if text.chars().count() > 120 {
        text = text.chars().take(120).collect::<String>().trim_end().to_string();
    }
    if text.is_empty() { "video".to_string() } else { text }
}

/// 对齐 `videoDownloadStatusFromName`：非法值回落 `paused`。
pub fn video_download_status_from_name(name: &str) -> &'static str {
    DOWNLOAD_STATUSES.iter().copied().find(|x| *x == name).unwrap_or("paused")
}

/// 对齐 `migrateLegacyDownloadRecords`：schemaVersion<2 提升、归属与保守留存、可信集 token 规范化。
pub fn migrate_legacy_download_records(input: &[Value]) -> Value {
    let mut migrated = 0usize;
    let mut token_migrated = 0usize;
    let mut out = Vec::with_capacity(input.len());
    for rec in input {
        let mut r = rec.clone();
        let raw_token = s(&r, "episodeToken").trim().to_string();
        if !raw_token.is_empty() && is_trusted_episode_token(&raw_token) {
            let canonical = canonical_episode_token(&raw_token);
            if !canonical.is_empty() && canonical != s(&r, "episodeToken") {
                if let Some(m) = r.as_object_mut() {
                    m.insert("episodeToken".into(), Value::String(canonical));
                }
                token_migrated += 1;
            }
        }
        let version = r.get("schemaVersion").and_then(Value::as_i64).unwrap_or(0);
        if version >= 2 {
            out.push(r);
            continue;
        }
        let member_empty = s(&r, "memberId").trim().is_empty();
        let ownership = s(&r, "ownership").to_string();
        let kind_unknown = s(&r, "resourceKind") == "legacyUnknown";
        if let Some(m) = r.as_object_mut() {
            m.insert("schemaVersion".into(), json!(2));
            if member_empty {
                m.insert("ownership".into(), Value::String("legacyUnowned".into()));
            } else if ownership == "legacyUnowned" {
                m.insert("ownership".into(), Value::String("member".into()));
            }
            if kind_unknown {
                m.insert("retained".into(), json!(false));
            }
            m.insert("persistSource".into(), json!(true));
        }
        migrated += 1;
        out.push(r);
    }
    let unowned = out.iter().filter(|r| s(r, "ownership") == "legacyUnowned").count();
    json!({
        "records": out,
        "migratedCount": migrated,
        "unownedCount": unowned,
        "tokenMigratedCount": token_migrated,
        "changed": migrated > 0 || token_migrated > 0,
    })
}

/// 对齐 `visibleDownloadRecords`：当前成员专属 + 非儿童且显式允许认领的旧无归属任务。
pub fn visible_download_records(records: &[Value], member_id: &str, is_child: bool, allow_unowned: bool) -> Value {
    let mut owned = Vec::new();
    let mut legacy_unowned = Vec::new();
    for rec in records {
        if s(rec, "ownership") == "member" && s(rec, "memberId") == member_id {
            owned.push(rec.clone());
        } else if s(rec, "ownership") == "legacyUnowned" && !is_child && allow_unowned {
            legacy_unowned.push(rec.clone());
        }
    }
    json!({"owned": owned, "legacyUnowned": legacy_unowned})
}

/// 对齐 `sha256HexOfText`。
pub fn sha256_hex_of_text(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "looksLikeHlsUrl" => json!({"result": looks_like_hls_url(s(q, "url"))}),
        "sanitizeDownloadFileName" => json!({"name": sanitize_download_file_name(s(q, "raw"))}),
        "videoDownloadStatusFromName" => json!({"status": video_download_status_from_name(s(q, "name"))}),
        "migrateLegacyDownloadRecords" => migrate_legacy_download_records(&arr(q, "records")),
        "visibleDownloadRecords" => visible_download_records(&arr(q, "records"), s(q, "memberId"), b(q, "isChild"), b(q, "allowUnowned")),
        "sha256HexOfText" => json!({"hash": sha256_hex_of_text(s(q, "text"))}),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hls_and_filename_sanitization() {
        assert!(looks_like_hls_url("https://a/LIVE.M3U8?x=1"));
        assert!(!looks_like_hls_url("https://a/video.mp4"));
        assert_eq!(sanitize_download_file_name("  a/b:c*?\"<>|  ..  "), "a_b_c______");
        assert_eq!(sanitize_download_file_name("   ..."), "video");
        assert_eq!(sanitize_download_file_name(&"x".repeat(200)).len(), 120);
        assert_eq!(video_download_status_from_name("completed"), "completed");
        assert_eq!(video_download_status_from_name("unknown"), "paused");
    }

    #[test]
    fn legacy_migration_and_visibility() {
        let input = vec![
            json!({"episodeToken": "S1E17", "schemaVersion": 1, "memberId": "", "ownership": "member", "resourceKind": "legacyUnknown", "retained": true}),
            json!({"episodeToken": "S1E17", "schemaVersion": 2, "memberId": "m1", "ownership": "member"}),
        ];
        let result = migrate_legacy_download_records(&input);
        assert_eq!(result["migratedCount"], 1);
        assert_eq!(result["unownedCount"], 1);
        assert_eq!(result["records"][0]["ownership"], "legacyUnowned");
        assert_eq!(result["records"][0]["retained"], false);
        assert_eq!(result["records"][0]["persistSource"], true);
        let vis = visible_download_records(&result["records"].as_array().unwrap().to_vec(), "m1", false, true);
        assert_eq!(vis["owned"].as_array().unwrap().len(), 1);
        assert_eq!(vis["legacyUnowned"].as_array().unwrap().len(), 1);
        let child = visible_download_records(&result["records"].as_array().unwrap().to_vec(), "m1", true, true);
        assert_eq!(child["legacyUnowned"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn sha256_of_known_text() {
        assert_eq!(sha256_hex_of_text("abc"),
                   "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
