//! HTTP 断点续传 / 完整性判断（对齐上游 `services/download/download_resume.dart`）。
//!
//! 关键约束：
//! - 206 必须核对起点、区间、总长与资源版本，无法证明连续就安全重下；
//! - 服务器忽略 Range 返回 200 时绝不能把新响应拼在旧 `.part` 后面；
//! - 416 只有确认本地长度确实等于总长才可完成，否则安全重下；
//! - 截短、超长、无进展、长度未知都不能误报成功。

/// 解析 `Content-Range: bytes a-b/total` 或 416 的 `bytes * /total`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentRange {
    pub start: i64,
    pub end: i64,
    /// 总长；`*` 时为 0（未知）。
    pub total: i64,
}

impl ContentRange {
    pub fn length(self) -> i64 {
        if self.start >= 0 && self.end >= self.start {
            self.end - self.start + 1
        } else {
            0
        }
    }

    pub fn parse(raw: Option<&str>) -> Option<Self> {
        let text = raw?.trim();
        let rest = text.strip_prefix("bytes ").or_else(|| text.strip_prefix("BYTES "))?;
        let (range_part, total_part) = rest.rsplit_once('/')?;
        let total = if total_part == "*" {
            0
        } else {
            total_part.parse::<i64>().ok()?
        };
        let (start, end) = if let Some((a, b)) = range_part.split_once('-') {
            (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?)
        } else if range_part == "*" {
            (-1, -1)
        } else {
            return None;
        };
        if start >= 0 && (end < start || total <= 0 || end >= total) {
            return None;
        }
        Some(Self { start, end, total })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeAction {
    /// 使用当前响应体从 0 写入（全新下载，或服务器忽略 Range 返回 200）。
    WriteFromZero,
    /// 使用当前 206 响应体追加到 `.part` 末尾。
    Append,
    /// 当前响应不能安全使用：丢弃响应体，重新发起不带 Range 的请求。
    RestartFresh,
    /// 416 且本地长度确实等于总长：可以进入校验/发布。
    CompleteAlready,
    /// 失败，保留 `.part` 供稍后重试。
    Fail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadFailureCode {
    None,
    NeedsLogin,
    SourceUnavailable,
    Http416Incomplete,
    RangeMismatch,
    VersionChanged,
    UnknownLength,
    Overlong,
    Incomplete,
    DiskFull,
    Network,
    Http,
    Other,
}

impl DownloadFailureCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::NeedsLogin => "needsLogin",
            Self::SourceUnavailable => "sourceUnavailable",
            Self::Http416Incomplete => "http416Incomplete",
            Self::RangeMismatch => "rangeMismatch",
            Self::VersionChanged => "versionChanged",
            Self::UnknownLength => "unknownLength",
            Self::Overlong => "overlong",
            Self::Incomplete => "incomplete",
            Self::DiskFull => "diskFull",
            Self::Network => "network",
            Self::Http => "http",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumeDecision {
    pub action: ResumeAction,
    pub failure_code: DownloadFailureCode,
    pub reason: String,
    pub append_from: u64,
    pub expected_total: u64,
    pub etag: String,
    pub last_modified: String,
}

impl ResumeDecision {
    pub fn is_failure(&self) -> bool {
        self.action == ResumeAction::Fail
    }
}

pub fn classify_http_status(status_code: u16) -> DownloadFailureCode {
    match status_code {
        401 | 403 => DownloadFailureCode::NeedsLogin,
        404 | 410 => DownloadFailureCode::SourceUnavailable,
        416 => DownloadFailureCode::Http416Incomplete,
        _ => DownloadFailureCode::Http,
    }
}

/// 把磁盘写入异常分类：ENOSPC（errno 28）识别为磁盘空间不足。
pub fn classify_disk_error(text: &str) -> DownloadFailureCode {
    let lower = text.to_ascii_lowercase();
    if lower.contains("errno = 28")
        || lower.contains("errno=28")
        || lower.contains("no space left")
        || lower.contains("not enough space")
        || lower.contains("磁盘空间不足")
        || lower.contains("enospc")
    {
        DownloadFailureCode::DiskFull
    } else {
        DownloadFailureCode::Network
    }
}

/// 根据本地已有字节与响应头决定下一步动作。
#[allow(clippy::too_many_arguments)]
pub fn decide_download_response(
    status_code: u16,
    content_range_header: Option<&str>,
    content_length: i64,
    local_bytes: u64,
    stored_total: u64,
    stored_etag: &str,
    stored_last_modified: &str,
    response_etag: &str,
    response_last_modified: &str,
    range_requested: bool,
) -> ResumeDecision {
    let pick = |response: &str, stored: &str| {
        if !response.trim().is_empty() {
            response.trim().to_string()
        } else {
            stored.trim().to_string()
        }
    };
    let etag = pick(response_etag, stored_etag);
    let last_modified = pick(response_last_modified, stored_last_modified);

    if status_code == 416 {
        let range = ContentRange::parse(content_range_header);
        let total = range.map(|r| r.total).unwrap_or(0).max(0) as u64;
        if local_bytes > 0
            && total > 0
            && local_bytes == total
            && (stored_total == 0 || stored_total == total)
        {
            return ResumeDecision {
                action: ResumeAction::CompleteAlready,
                failure_code: DownloadFailureCode::None,
                reason: "http416Complete".into(),
                append_from: 0,
                expected_total: total,
                etag,
                last_modified,
            };
        }
        return ResumeDecision {
            action: ResumeAction::RestartFresh,
            failure_code: DownloadFailureCode::Http416Incomplete,
            reason: "http416Incomplete".into(),
            append_from: 0,
            expected_total: 0,
            etag,
            last_modified,
        };
    }

    if status_code == 200 {
        let total = content_length.max(0) as u64;
        let reason = if range_requested && local_bytes > 0 {
            "rangeIgnored"
        } else if local_bytes > 0 {
            "freshOverwrite"
        } else {
            "fresh"
        };
        return ResumeDecision {
            action: ResumeAction::WriteFromZero,
            failure_code: if range_requested && local_bytes > 0 {
                DownloadFailureCode::RangeMismatch
            } else {
                DownloadFailureCode::None
            },
            reason: reason.into(),
            append_from: 0,
            expected_total: total,
            etag: response_etag.trim().to_string(),
            last_modified: response_last_modified.trim().to_string(),
        };
    }

    if status_code != 206 {
        return ResumeDecision {
            action: ResumeAction::Fail,
            failure_code: classify_http_status(status_code),
            reason: format!("http{status_code}"),
            append_from: 0,
            expected_total: 0,
            etag,
            last_modified,
        };
    }

    let range = match ContentRange::parse(content_range_header) {
        Some(r) if r.total > 0 => r,
        _ => {
            return ResumeDecision {
                action: ResumeAction::RestartFresh,
                failure_code: DownloadFailureCode::RangeMismatch,
                reason: "rangeHeaderInvalid".into(),
                append_from: 0,
                expected_total: 0,
                etag,
                last_modified,
            }
        }
    };
    if content_length > 0 && range.length() != content_length {
        return ResumeDecision {
            action: ResumeAction::RestartFresh,
            failure_code: DownloadFailureCode::RangeMismatch,
            reason: "rangeLengthMismatch".into(),
            append_from: 0,
            expected_total: 0,
            etag,
            last_modified,
        };
    }
    if range.end >= range.total {
        return ResumeDecision {
            action: ResumeAction::RestartFresh,
            failure_code: DownloadFailureCode::RangeMismatch,
            reason: "rangeEndBeyondTotal".into(),
            append_from: 0,
            expected_total: 0,
            etag,
            last_modified,
        };
    }
    if stored_total > 0 && range.total as u64 != stored_total {
        return ResumeDecision {
            action: ResumeAction::RestartFresh,
            failure_code: DownloadFailureCode::VersionChanged,
            reason: "totalChanged".into(),
            append_from: 0,
            expected_total: 0,
            etag,
            last_modified,
        };
    }
    if !stored_etag.trim().is_empty() {
        if response_etag.trim().is_empty() {
            return ResumeDecision {
                action: ResumeAction::RestartFresh,
                failure_code: DownloadFailureCode::VersionChanged,
                reason: "etagMissingOnResume".into(),
                append_from: 0,
                expected_total: 0,
                etag,
                last_modified,
            };
        }
        if response_etag.trim() != stored_etag.trim() {
            return ResumeDecision {
                action: ResumeAction::RestartFresh,
                failure_code: DownloadFailureCode::VersionChanged,
                reason: "etagChanged".into(),
                append_from: 0,
                expected_total: 0,
                etag,
                last_modified,
            };
        }
    }
    if !stored_last_modified.trim().is_empty() {
        if response_last_modified.trim().is_empty() {
            return ResumeDecision {
                action: ResumeAction::RestartFresh,
                failure_code: DownloadFailureCode::VersionChanged,
                reason: "lastModifiedMissingOnResume".into(),
                append_from: 0,
                expected_total: 0,
                etag,
                last_modified,
            };
        }
        if response_last_modified.trim() != stored_last_modified.trim() {
            return ResumeDecision {
                action: ResumeAction::RestartFresh,
                failure_code: DownloadFailureCode::VersionChanged,
                reason: "lastModifiedChanged".into(),
                append_from: 0,
                expected_total: 0,
                etag,
                last_modified,
            };
        }
    }

    if local_bytes == 0 {
        if range.start != 0 {
            return ResumeDecision {
                action: ResumeAction::RestartFresh,
                failure_code: DownloadFailureCode::RangeMismatch,
                reason: "rangeStartNotZero".into(),
                append_from: 0,
                expected_total: range.total as u64,
                etag,
                last_modified,
            };
        }
        return ResumeDecision {
            action: ResumeAction::WriteFromZero,
            failure_code: DownloadFailureCode::None,
            reason: "fresh206".into(),
            append_from: 0,
            expected_total: range.total as u64,
            etag,
            last_modified,
        };
    }

    if range.start != local_bytes as i64 {
        return ResumeDecision {
            action: ResumeAction::RestartFresh,
            failure_code: DownloadFailureCode::RangeMismatch,
            reason: "rangeStartMismatch".into(),
            append_from: 0,
            expected_total: range.total as u64,
            etag,
            last_modified,
        };
    }
    if range.total as u64 <= local_bytes {
        return ResumeDecision {
            action: ResumeAction::RestartFresh,
            failure_code: DownloadFailureCode::RangeMismatch,
            reason: "rangeTotalNotBeyondLocal".into(),
            append_from: 0,
            expected_total: range.total as u64,
            etag,
            last_modified,
        };
    }
    ResumeDecision {
        action: ResumeAction::Append,
        failure_code: DownloadFailureCode::None,
        reason: "append".into(),
        append_from: local_bytes,
        expected_total: range.total as u64,
        etag,
        last_modified,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalCheck {
    pub ok: bool,
    pub failure_code: DownloadFailureCode,
}

/// 单段响应结束后的最终长度核对；未知长度不能当作成功。
pub fn check_final_length(received: u64, total: u64, expected_total: u64) -> FinalCheck {
    if total == 0 {
        return FinalCheck { ok: false, failure_code: DownloadFailureCode::UnknownLength };
    }
    if expected_total > 0 && total != expected_total {
        return FinalCheck { ok: false, failure_code: DownloadFailureCode::VersionChanged };
    }
    if received > total {
        return FinalCheck { ok: false, failure_code: DownloadFailureCode::Overlong };
    }
    if received < total {
        return FinalCheck { ok: false, failure_code: DownloadFailureCode::Incomplete };
    }
    FinalCheck { ok: true, failure_code: DownloadFailureCode::None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_range_parse() {
        assert_eq!(
            ContentRange::parse(Some("bytes 100-199/500")),
            Some(ContentRange { start: 100, end: 199, total: 500 })
        );
        assert_eq!(
            ContentRange::parse(Some("bytes */500")),
            Some(ContentRange { start: -1, end: -1, total: 500 })
        );
        assert_eq!(ContentRange::parse(Some("bytes 0-9/*")), None);
        assert_eq!(ContentRange::parse(Some("bytes 9-2/100")), None);
        assert_eq!(ContentRange::parse(Some("bytes 0-100/100")), None);
    }

    #[test]
    fn append_only_when_continuous() {
        let d = decide_download_response(
            206, Some("bytes 100-199/500"), 100, 100, 500, "\"v1\"", "", "\"v1\"", "", true,
        );
        assert_eq!(d.action, ResumeAction::Append);
        assert_eq!(d.append_from, 100);
        assert_eq!(d.expected_total, 500);

        let d = decide_download_response(
            206, Some("bytes 50-149/500"), 100, 100, 500, "\"v1\"", "", "\"v1\"", "", true,
        );
        assert_eq!(d.action, ResumeAction::RestartFresh);
        assert_eq!(d.reason, "rangeStartMismatch");
    }

    #[test]
    fn range_ignored_never_appends() {
        let d = decide_download_response(200, None, 500, 100, 500, "", "", "", "", true);
        assert_eq!(d.action, ResumeAction::WriteFromZero);
        assert_eq!(d.failure_code, DownloadFailureCode::RangeMismatch);
        assert_eq!(d.reason, "rangeIgnored");
    }

    #[test]
    fn status_416_rules() {
        let d = decide_download_response(416, Some("bytes */500"), 0, 500, 500, "", "", "", "", true);
        assert_eq!(d.action, ResumeAction::CompleteAlready);
        let d = decide_download_response(416, Some("bytes */500"), 0, 100, 500, "", "", "", "", true);
        assert_eq!(d.action, ResumeAction::RestartFresh);
        assert_eq!(d.failure_code, DownloadFailureCode::Http416Incomplete);
    }

    #[test]
    fn version_change_restarts() {
        let d = decide_download_response(
            206, Some("bytes 100-199/500"), 100, 100, 500, "\"v1\"", "", "\"v2\"", "", true,
        );
        assert_eq!(d.action, ResumeAction::RestartFresh);
        assert_eq!(d.failure_code, DownloadFailureCode::VersionChanged);
        assert_eq!(d.reason, "etagChanged");
        let d = decide_download_response(
            206, Some("bytes 100-199/500"), 100, 100, 500, "\"v1\"", "", "", "", true,
        );
        assert_eq!(d.reason, "etagMissingOnResume");
    }

    #[test]
    fn final_length_check() {
        assert!(check_final_length(500, 500, 500).ok);
        assert_eq!(check_final_length(499, 500, 500).failure_code, DownloadFailureCode::Incomplete);
        assert_eq!(check_final_length(501, 500, 500).failure_code, DownloadFailureCode::Overlong);
        assert_eq!(check_final_length(500, 0, 0).failure_code, DownloadFailureCode::UnknownLength);
        assert_eq!(check_final_length(500, 600, 500).failure_code, DownloadFailureCode::VersionChanged);
    }
}
