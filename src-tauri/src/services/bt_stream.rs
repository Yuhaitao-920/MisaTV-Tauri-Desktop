//! 磁力（BT）取流的 piece 门控与取消判定（对齐上游 `services/torrent/bt_stream.dart`）。
//!
//! 中继 `/bt/<hash>/<index>` 依赖它读盘与做 piece 门控：命中会话且文件序号一致才返回
//! 取流信息；`waitCovered` 等待 `[start,end]`（文件内相对字节）所在 piece 全部落盘，
//! 超时/停滞/弹窗取消立即放弃，不再空转。桌面端提供统一判定接口供外部 BT 代理接入。

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BtStreamInfo {
    pub abs_path: String,
    pub length: u64,
    pub file_offset: u64,
    pub piece_length: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BtWaitOutcome {
    #[default]
    Covered,
    Canceled,
    Timeout,
    Stall,
    NoProgress,
}

impl BtWaitOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Covered => "covered",
            Self::Canceled => "canceled",
            Self::Timeout => "timeout",
            Self::Stall => "stall",
            Self::NoProgress => "noProgress",
        }
    }
}

/// 命中会话且文件序号一致才返回取流信息（其余返回 None → 中继回 404）。
pub fn resolve_stream(
    sessions: &[Value],
    info_hash: &str,
    file_index: i64,
) -> Option<BtStreamInfo> {
    let hash = info_hash.trim().to_lowercase();
    if hash.is_empty() || file_index < 0 {
        return None;
    }
    for s in sessions {
        let h = s.get("infoHash").and_then(|v| v.as_str()).unwrap_or("").trim().to_lowercase();
        if h != hash {
            continue;
        }
        let files = s.get("files").and_then(|v| v.as_array())?;
        let f = files.get(file_index as usize)?;
        let length = f.get("length").and_then(|v| v.as_u64()).unwrap_or(0);
        let file_offset = f.get("fileOffset").and_then(|v| v.as_u64()).unwrap_or(0);
        let piece_length = s.get("pieceLength").and_then(|v| v.as_u64()).unwrap_or(0);
        let abs_path = f.get("absPath").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if abs_path.is_empty() || length == 0 || piece_length == 0 {
            return None;
        }
        return Some(BtStreamInfo { abs_path, length, file_offset, piece_length });
    }
    None
}

/// 文件内相对字节区间 `[start,end]` 映射到的全局 piece 下标区间。
pub fn piece_range(info: &BtStreamInfo, start: u64, end: u64) -> Option<(u64, u64)> {
    if info.piece_length == 0 || info.length == 0 {
        return None;
    }
    let s = start.min(info.length.saturating_sub(1));
    let e = end.min(info.length.saturating_sub(1));
    if s > e {
        return None;
    }
    let first = info.file_offset.saturating_add(s) / info.piece_length;
    let last = info.file_offset.saturating_add(e) / info.piece_length;
    Some((first, last))
}

/// 目标区间对应的 piece 是否全部落盘。
pub fn pieces_covered(
    info: &BtStreamInfo,
    have_pieces: &[bool],
    start: u64,
    end: u64,
) -> bool {
    let Some((first, last)) = piece_range(info, start, end) else {
        return false;
    };
    for idx in first..=last {
        match have_pieces.get(idx as usize) {
            Some(true) => {}
            _ => return false,
        }
    }
    true
}

/// 等待判定：取消优先于一切；已覆盖即成功；随后按停滞/超时/零进度分类。
pub fn wait_covered_decision(
    info: &BtStreamInfo,
    have_pieces: &[bool],
    start: u64,
    end: u64,
    elapsed_ms: u64,
    since_progress_ms: u64,
    timeout_ms: u64,
    stall_ms: u64,
    canceled: bool,
) -> BtWaitOutcome {
    if canceled {
        return BtWaitOutcome::Canceled;
    }
    if pieces_covered(info, have_pieces, start, end) {
        return BtWaitOutcome::Covered;
    }
    if elapsed_ms >= timeout_ms {
        return BtWaitOutcome::Timeout;
    }
    if stall_ms > 0 && since_progress_ms >= stall_ms {
        return BtWaitOutcome::Stall;
    }
    if since_progress_ms >= timeout_ms {
        return BtWaitOutcome::NoProgress;
    }
    BtWaitOutcome::Timeout
}

pub fn decide_from_json(args: &Value) -> Value {
    let sessions = args.get("sessions").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let hash = args.get("infoHash").and_then(|v| v.as_str()).unwrap_or("");
    let file_index = args.get("fileIndex").and_then(|v| v.as_i64()).unwrap_or(-1);
    let Some(info) = resolve_stream(&sessions, hash, file_index) else {
        return json!({ "status": "canceled", "found": false, "info": null });
    };
    let start = args.get("start").and_then(|v| v.as_u64()).unwrap_or(0);
    let end = args.get("end").and_then(|v| v.as_u64()).unwrap_or(0);
    let have: Vec<bool> = args
        .get("havePieces")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().map(|p| p.as_bool().unwrap_or(false)).collect())
        .unwrap_or_default();
    let outcome = wait_covered_decision(
        &info,
        &have,
        start,
        end,
        args.get("elapsedMs").and_then(|v| v.as_u64()).unwrap_or(0),
        args.get("sinceProgressMs").and_then(|v| v.as_u64()).unwrap_or(0),
        args.get("timeoutMs").and_then(|v| v.as_u64()).unwrap_or(30_000),
        args.get("stallMs").and_then(|v| v.as_u64()).unwrap_or(10_000),
        args.get("canceled").and_then(|v| v.as_bool()).unwrap_or(false),
    );
    json!({
        "status": outcome.as_str(),
        "found": true,
        "info": info,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> BtStreamInfo {
        BtStreamInfo {
            abs_path: "D:/movie.mp4".into(),
            length: 1000,
            file_offset: 512,
            piece_length: 256,
        }
    }

    #[test]
    fn resolve_requires_hash_and_index_match() {
        let sessions = vec![json!({
            "infoHash": "ABCDEF",
            "pieceLength": 256,
            "files": [{"absPath":"D:/movie.mp4","length":1000,"fileOffset":512}]
        })];
        let got = resolve_stream(&sessions, "abcdef", 0).unwrap();
        assert_eq!(got.file_offset, 512);
        assert!(resolve_stream(&sessions, "abcdef", 1).is_none());
        assert!(resolve_stream(&sessions, "000000", 0).is_none());
    }

    #[test]
    fn piece_range_and_coverage() {
        let info = info();
        assert_eq!(piece_range(&info, 0, 0), Some((2, 2)));
        assert_eq!(piece_range(&info, 0, 999), Some((2, 5)));
        let have = vec![true, true, true, false, true, false];
        assert!(!pieces_covered(&info, &have, 0, 999));
        let have_all = vec![true; 6];
        assert!(pieces_covered(&info, &have_all, 0, 999));
    }

    #[test]
    fn cancel_wins_and_stall_beats_timeout() {
        let info = info();
        let have = vec![true; 6];
        assert_eq!(
            wait_covered_decision(&info, &have, 0, 100, 0, 0, 30_000, 10_000, true),
            BtWaitOutcome::Canceled
        );
        assert_eq!(
            wait_covered_decision(&info, &[], 0, 100, 5_000, 12_000, 30_000, 10_000, false),
            BtWaitOutcome::Stall
        );
        assert_eq!(
            wait_covered_decision(&info, &[], 0, 100, 31_000, 2_000, 30_000, 10_000, false),
            BtWaitOutcome::Timeout
        );
    }
}
