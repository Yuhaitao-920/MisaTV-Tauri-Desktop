//! 中继 `/play` 上游提前断流补取与 Range 透传（对齐上游 `local_relay_io.dart`）。
//!
//! 仅在「上游已发出响应头、正常读到中途却提前断开」时补一次缺失区间；
//! 播放器切集、拖动或关闭导致的下游断开绝不触发补取。补取响应必须严格
//! 匹配期望的 Content-Range / Content-Length / ETag / Last-Modified，
//! 否则整段请求判失败，绝不把错误页或不匹配数据拼给播放器。

use regex::Regex;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteRange {
    pub start: u64,
    pub end: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentRange {
    pub start: u64,
    pub end: u64,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumePlan {
    pub range: String,
    pub if_range: String,
    pub start: u64,
    pub last: u64,
    pub total: u64,
    pub expected_bytes: usize,
}

/// 只接受单段 `bytes=start-end` 或 `bytes=start-`，拒绝多段与后缀范围。
pub fn parse_client_range(raw: &str) -> Option<ByteRange> {
    let s = raw.trim();
    if !s.to_ascii_lowercase().starts_with("bytes=") { return None; }
    let body = &s[6..];
    if body.contains(',') { return None; }
    let (a, b) = body.split_once('-')?;
    if a.is_empty() { return None; } // 后缀范围 bytes=-500 交给上游原样处理
    let start: u64 = a.trim().parse().ok()?;
    let end = if b.trim().is_empty() {
        u64::MAX
    } else {
        b.trim().parse().ok()?
    };
    if end < start { return None; }
    Some(ByteRange { start, end })
}

/// 解析 `bytes start-end/total`（大小写不敏感，允许 `*` 总长？不允许，用于严格校验）。
pub fn parse_content_range(raw: &str) -> Option<ContentRange> {
    static RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"(?i)^bytes\s+(\d+)-(\d+)/(\d+)$").expect("content range regex")
    });
    let m = RE.captures(raw.trim())?;
    Some(ContentRange {
        start: m[1].parse().ok()?,
        end: m[2].parse().ok()?,
        total: m[3].parse().ok()?,
    })
}

/// 上游 `LocalRelay._wrongProxyRange` 1:1 委托。
pub fn wrong_proxy_range(
    status: u16,
    content_range: &str,
    content_length: i64,
    requested: Option<&str>,
) -> bool {
    super::v371_upstream_sync_ops::wrong_proxy_range(status as i64, content_range, content_length, requested)
}

/// 上游 `LocalRelay._videoRange` 1:1 委托。
pub fn video_range(range_hdr: Option<&str>, total: Option<i64>) -> Option<String> {
    super::v371_upstream_sync_ops::video_range(range_hdr, total)
}

/// 上游 `LocalRelay._canResumeMedia` 1:1 委托。
pub fn can_resume_media(content_length: i64, encoding: &str, content_type: &str, proxy_video: bool) -> bool {
    super::v371_upstream_sync_ops::can_resume_media(content_length, encoding, content_type, proxy_video)
}

/// 上游 `LocalRelay._rangeForLog` 1:1 委托（不记录地址、凭据与任意头内容）。
pub fn range_for_log(value: Option<&str>) -> String {
    super::v371_upstream_sync_ops::range_for_log(value)
}

/// 上游 `LocalRelay` 分段请求、头改写、短片校验与回退重试 1:1 委托。
pub fn relay_segmented_video(q: &Value) -> Value {
    super::v372_upstream_remaining_ops::relay_segmented_video_delegate(q)
}

pub fn relay_proxy_video_headers(q: &Value) -> Value {
    super::v372_upstream_remaining_ops::relay_proxy_video_headers_delegate(q)
}

pub fn relay_cache_decision(q: &Value) -> bool {
    super::v372_upstream_remaining_ops::relay_cache_decision_delegate(q)
}

pub fn relay_validate_mkv_piece(q: &Value) -> bool {
    super::v372_upstream_remaining_ops::relay_validate_mkv_piece_delegate(q)
}

pub fn relay_retry_reason(q: &Value) -> Option<String> {
    super::v372_upstream_remaining_ops::relay_retry_reason_delegate(q)
}

pub fn cacheable_content_type(ct: &str) -> bool {
    let lower = ct.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    if lower.is_empty() { return true; }
    if lower.starts_with("video/") || lower.starts_with("audio/") { return true; }
    matches!(
        lower.as_str(),
        "application/octet-stream"
            | "application/mp4"
            | "application/mpeg"
            | "application/ogg"
            | "application/vnd.apple.mpegurl"
            | "application/x-mpegurl"
            | "application/dash+xml"
            | "binary/octet-stream"
    )
}

/// 生成一次补取计划；任何校验不过都返回 None（放弃补取，不拼错数据）。
#[allow(clippy::too_many_arguments)]
pub fn plan_resume(
    original_status: u16,
    declared_len: Option<u64>,
    content_range: Option<&str>,
    content_encoding: Option<&str>,
    content_type: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
    original_url: &str,
    final_url: &str,
    written: usize,
    guard_private: bool,
) -> Option<ResumePlan> {
    let total_declared = declared_len?;
    let written_u64 = written as u64;
    if total_declared <= written_u64 || total_declared > (usize::MAX as u64) { return None; }
    if content_encoding.map(str::trim).unwrap_or("").len() > 0 { return None; }
    if !cacheable_content_type(content_type) { return None; }
    if guard_private && super::relay_access::is_private_target(final_url) { return None; }

    let (start, total) = if original_status == 206 {
        let cr = parse_content_range(content_range?)?;
        if cr.end != cr.start + total_declared - 1 || cr.start + total_declared > cr.total {
            return None;
        }
        (cr.start, cr.total)
    } else if original_status == 200 {
        if content_range.map(str::trim).unwrap_or("").len() > 0 { return None; }
        (0u64, total_declared)
    } else {
        return None;
    };

    let tag = etag.unwrap_or("").trim();
    let modified = last_modified.unwrap_or("").trim();
    let validator = if tag.starts_with('"') { tag } else { modified };
    // 无验证器且上游发生了跳转时，不能假定新地址仍是同一文件。
    if validator.is_empty() && final_url != original_url { return None; }

    let first = start + written_u64;
    let last = start + total_declared - 1;
    Some(ResumePlan {
        range: format!("bytes={first}-{last}"),
        if_range: validator.to_string(),
        start,
        last,
        total,
        expected_bytes: (total_declared - written_u64) as usize,
    })
}

/// 严格校验补取响应：必须 206、精确区间、精确长度、内容未变更且无编码。
#[allow(clippy::too_many_arguments)]
pub fn validate_resume(
    plan: &ResumePlan,
    status: u16,
    content_range: Option<&str>,
    content_length: Option<u64>,
    content_encoding: Option<&str>,
    content_type: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
    body: &[u8],
) -> Result<(), String> {
    if status != 206 { return Err("补取未返回 206".into()); }
    let cr = parse_content_range(content_range.unwrap_or(""))
        .ok_or_else(|| "补取缺少有效 Content-Range".to_string())?;
    let expected_first = plan.start + (plan.last - plan.start + 1 - plan.expected_bytes as u64);
    if cr.start != expected_first || cr.end != plan.last || cr.total != plan.total {
        return Err("补取区间不匹配".into());
    }
    if content_length != Some(plan.expected_bytes as u64) || body.len() != plan.expected_bytes {
        return Err("补取长度不匹配".into());
    }
    if content_encoding.map(str::trim).unwrap_or("").len() > 0 || !cacheable_content_type(content_type) {
        return Err("补取内容不可拼接".into());
    }
    if !plan.if_range.is_empty() {
        let tag = etag.unwrap_or("").trim();
        let modified = last_modified.unwrap_or("").trim();
        let now = if tag.starts_with('"') { tag } else { modified };
        if now != plan.if_range { return Err("补取期间资源已变更".into()); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h<'a>(headers: &'a [(String, String)], key: &str) -> Option<&'a str> {
        headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str())
    }

    #[test]
    fn client_range_single_only() {
        assert_eq!(parse_client_range("bytes=10-17"), Some(ByteRange { start: 10, end: 17 }));
        assert_eq!(parse_client_range("BYTES=10-"), Some(ByteRange { start: 10, end: u64::MAX }));
        assert_eq!(parse_client_range("bytes=0-1,5-6"), None);
        assert_eq!(parse_client_range("bytes=-500"), None);
        assert_eq!(parse_client_range("items=0-9"), None);
    }

    #[test]
    fn resume_missing_bytes_with_validator() {
        let plan = plan_resume(
            200, Some(8), None, None, "video/mp2t", Some("\"v1\""), None,
            "https://cdn.example.org/a.ts", "https://cdn.example.org/a.ts", 4, true,
        ).expect("plan");
        assert_eq!(plan.range, "bytes=4-7");
        assert_eq!(plan.if_range, "\"v1\"");
        assert_eq!(plan.expected_bytes, 4);
    }

    #[test]
    fn resume_slice_relative_to_original_file() {
        let plan = plan_resume(
            206, Some(8), Some("bytes 10-17/30"), None, "video/mp2t", Some("\"v1\""), None,
            "https://cdn.example.org/a.ts", "https://cdn.example.org/a.ts", 4, true,
        ).expect("plan");
        assert_eq!(plan.range, "bytes=14-17");
        assert_eq!(plan.total, 30);
        assert!(validate_resume(
            &plan, 206, Some("bytes 14-17/30"), Some(4), None, "video/mp2t",
            Some("\"v1\""), None, b"efgh",
        ).is_ok());
    }

    #[test]
    fn reject_wrong_range_full_response_changed_tag_and_second_truncation() {
        let plan = plan_resume(
            200, Some(8), None, None, "video/mp2t", Some("\"v1\""), None,
            "https://cdn.example.org/a.ts", "https://cdn.example.org/a.ts", 4, false,
        ).unwrap();
        assert!(validate_resume(
            &plan, 206, Some("bytes 7-10/8"), Some(4), None, "video/mp2t",
            Some("\"v1\""), None, b"efgh",
        ).is_err());
        assert!(validate_resume(
            &plan, 200, None, Some(8), None, "video/mp2t", Some("\"v1\""), None, b"abcdefgh",
        ).is_err());
        assert!(validate_resume(
            &plan, 206, Some("bytes 4-7/8"), Some(4), None, "video/mp2t",
            Some("\"v2\""), None, b"efgh",
        ).is_err());
        assert!(validate_resume(
            &plan, 206, Some("bytes 4-7/8"), Some(4), None, "video/mp2t",
            Some("\"v1\""), None, b"ef",
        ).is_err());
    }

    #[test]
    fn reject_html_encoding_cross_origin_without_validator_and_private_target() {
        assert!(plan_resume(
            200, Some(8), None, None, "text/html", Some("\"v1\""), None,
            "https://cdn.example.org/a.ts", "https://cdn.example.org/a.ts", 4, true,
        ).is_none());
        assert!(plan_resume(
            200, Some(8), None, Some("gzip"), "video/mp2t", Some("\"v1\""), None,
            "https://cdn.example.org/a.ts", "https://cdn.example.org/a.ts", 4, true,
        ).is_none());
        assert!(plan_resume(
            200, Some(8), None, None, "video/mp2t", None, None,
            "https://cdn.example.org/a.ts", "https://mirror.example.org/a.ts", 4, true,
        ).is_none());
        assert!(plan_resume(
            200, Some(8), None, None, "video/mp2t", Some("\"v1\""), None,
            "http://127.0.0.1:8080/a.ts", "http://127.0.0.1:8080/a.ts", 4, true,
        ).is_none());
        let headers = vec![("Content-Type".into(), "video/mp2t".into())];
        assert_eq!(h(&headers, "content-type"), Some("video/mp2t"));
    }
}
