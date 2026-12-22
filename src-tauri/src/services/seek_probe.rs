//! 播放器读盘行为观测（对齐上游 `lib/services/play_seek_probe.dart`）。
//!
//! 唯一目的：识别「播放器在纯顺序读、从不 seek 到文件尾」这种病态模式
//! （mkv 的 Cues 在文件尾，读不到索引就没有首帧，只能一直顺扫）。
//!
//! 关键设计（上游踩过三次坑后的最终口径）：
//!   · 按「文件总长」分桶，不同文件互不污染；
//!   · 活跃桶取**最后写入的那个**，切换文件时不会被旧文件残留样本压过；
//!   · 30 秒滑动窗口，样本超过 128 条截断，最多保留 8 个桶且绝不淘汰活跃桶；
//!   · 判据只看活跃桶：≥3 条、跨度 ≥2.5s、未摸过尾部(>80%)、最大偏移 <5%。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;

const WINDOW: Duration = Duration::from_secs(30);
const MAX_PER_BUCKET: usize = 128;
const MAX_BUCKETS: usize = 8;
pub const DEFAULT_MIN_SPAN_MS: u128 = 2500;
pub const DEFAULT_PROGRESS_LIMIT: f64 = 0.05;

#[derive(Debug, Clone, Copy)]
struct Sample {
    start: i64,
    at: Instant,
}

#[derive(Debug, Default)]
struct Inner {
    buckets: HashMap<i64, Vec<Sample>>,
    last_total: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeekProbeSnapshot {
    pub total: i64,
    pub requests: usize,
    pub max_start: i64,
    pub tail_touched: bool,
    pub span_ms: u128,
    pub buckets: usize,
    pub looks_sequential_only: bool,
}

/// 纯规则判定：给定活跃桶的样本，是否像「只顺读、不 seek 尾部」。
fn looks_sequential_only_samples(
    samples: &[Sample],
    total: i64,
    min_span: Duration,
    progress_limit: f64,
) -> bool {
    if total <= 0 || samples.len() < 3 {
        return false;
    }
    let span = match (samples.first(), samples.last()) {
        (Some(a), Some(b)) => b.at.saturating_duration_since(a.at),
        _ => return false,
    };
    if span < min_span {
        return false;
    }
    let max_start = samples.iter().map(|s| s.start).max().unwrap_or(0);
    if (max_start as f64) > (total as f64) * 0.8 {
        return false;
    }
    (max_start as f64) < (total as f64) * progress_limit
}

pub struct SeekProbe {
    inner: Mutex<Inner>,
}

impl Default for SeekProbe {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
        }
    }
}

impl SeekProbe {
    pub fn global() -> &'static Self {
        static PROBE: OnceLock<SeekProbe> = OnceLock::new();
        PROBE.get_or_init(SeekProbe::default)
    }

    /// 记一条上游 Range 结果；total <= 0 时不记（没有总长就算不出百分比）。
    pub fn note_range(&self, start: i64, total: i64) {
        if start < 0 || total <= 0 {
            return;
        }
        let Ok(mut inner) = self.inner.lock() else {
            return;
        };
        let now = Instant::now();
        inner.last_total = total;
        let list = inner.buckets.entry(total).or_default();
        list.push(Sample { start, at: now });
        let cutoff = now.checked_sub(WINDOW);
        if let Some(cutoff) = cutoff {
            let drop = list.iter().take_while(|s| s.at < cutoff).count();
            if drop > 0 {
                list.drain(..drop);
            }
        }
        if list.len() > MAX_PER_BUCKET {
            let excess = list.len() - MAX_PER_BUCKET;
            list.drain(..excess);
        }
        Self::prune_buckets(&mut inner);
    }

    /// 桶太多时淘汰样本最少的，但绝不淘汰刚写入的那个。
    fn prune_buckets(inner: &mut Inner) {
        if inner.buckets.len() <= MAX_BUCKETS {
            return;
        }
        let mut candidates: Vec<i64> = inner
            .buckets
            .keys()
            .copied()
            .filter(|k| *k != inner.last_total)
            .collect();
        candidates.sort_by_key(|k| inner.buckets[k].len());
        let need = inner.buckets.len() - MAX_BUCKETS;
        for k in candidates.into_iter().take(need) {
            inner.buckets.remove(&k);
        }
    }

    /// 清空全部桶（换片 / 换线路时调用）。
    pub fn reset(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.buckets.clear();
            inner.last_total = 0;
        }
    }

    pub fn snapshot(&self) -> SeekProbeSnapshot {
        self.snapshot_with(Duration::from_millis(DEFAULT_MIN_SPAN_MS as u64), DEFAULT_PROGRESS_LIMIT)
    }

    pub fn snapshot_with(&self, min_span: Duration, progress_limit: f64) -> SeekProbeSnapshot {
        let inner = self.inner.lock();
        let Ok(inner) = inner else {
            return SeekProbeSnapshot {
                total: 0,
                requests: 0,
                max_start: 0,
                tail_touched: false,
                span_ms: 0,
                buckets: 0,
                looks_sequential_only: false,
            };
        };
        let total = inner.last_total;
        let active = inner.buckets.get(&total).map(Vec::as_slice).unwrap_or(&[]);
        let max_start = active.iter().map(|s| s.start).max().unwrap_or(0);
        let tail_touched = total > 0 && (max_start as f64) > (total as f64) * 0.8;
        let span_ms = match (active.first(), active.last()) {
            (Some(a), Some(b)) => b.at.saturating_duration_since(a.at).as_millis(),
            _ => 0,
        };
        SeekProbeSnapshot {
            total,
            requests: active.len(),
            max_start,
            tail_touched,
            span_ms,
            buckets: inner.buckets.len(),
            looks_sequential_only: looks_sequential_only_samples(
                active,
                total,
                min_span,
                progress_limit,
            ),
        }
    }
}

/// 从 `Content-Range: bytes 0-1023/9999` 解析文件总长。
pub fn total_from_content_range(raw: &str) -> Option<i64> {
    let value = raw.split_once(':')?.1.trim();
    let (_, total) = value.split_once('/')?;
    total.trim().parse::<i64>().ok().filter(|n| *n > 0)
}

/// 从 `Range: bytes=1048576-` 解析起始偏移（多段 Range 视为 0）。
pub fn start_from_range(raw: &str) -> i64 {
    let Some((_, value)) = raw.split_once('=') else {
        return 0;
    };
    if value.contains(',') {
        return 0;
    }
    value
        .split('-')
        .next()
        .unwrap_or("")
        .trim()
        .parse::<i64>()
        .unwrap_or(0)
        .max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_range_headers() {
        assert_eq!(start_from_range("bytes=1048576-"), 1048576);
        assert_eq!(start_from_range("bytes=0-1023"), 0);
        assert_eq!(start_from_range("bytes=0-100,200-300"), 0);
        assert_eq!(total_from_content_range("Content-Range: bytes 0-1023/9999"), Some(9999));
        assert_eq!(total_from_content_range("Content-Range: bytes 0-1023/*"), None);
    }

    #[test]
    fn sequential_only_needs_three_samples_span_and_no_tail() {
        let t0 = Instant::now() - Duration::from_secs(4);
        let samples = vec![
            Sample { start: 0, at: t0 },
            Sample { start: 8 * 1024 * 1024, at: t0 + Duration::from_secs(1) },
            Sample { start: 40 * 1024 * 1024, at: t0 + Duration::from_secs(3) },
        ];
        let total = 6_422_075_667;
        assert!(looks_sequential_only_samples(
            &samples,
            total,
            Duration::from_millis(2500),
            0.05
        ));
        // 摸过尾部 → 不算病态
        let mut tail = samples.clone();
        tail.push(Sample { start: total * 9 / 10, at: t0 + Duration::from_secs(4) });
        assert!(!looks_sequential_only_samples(
            &tail,
            total,
            Duration::from_millis(2500),
            0.05
        ));
        // 1.4GB 顺读到 16.4%（243MB）：5% 阈值不误判（上游 2026-11-17 E17 实测）
        let fast_read = vec![
            Sample { start: 0, at: t0 },
            Sample { start: 120 * 1024 * 1024, at: t0 + Duration::from_secs(1) },
            Sample { start: 243 * 1024 * 1024, at: t0 + Duration::from_secs(3) },
        ];
        assert!(!looks_sequential_only_samples(
            &fast_read,
            1_483_631_041,
            Duration::from_millis(2500),
            0.05
        ));
    }

    #[test]
    fn active_bucket_is_last_written_and_prune_keeps_it() {
        let probe = SeekProbe::default();
        probe.note_range(0, 1000);
        probe.note_range(10, 1000);
        probe.note_range(0, 2000);
        probe.note_range(20, 2000);
        probe.note_range(40, 2000);
        let snap = probe.snapshot_with(Duration::from_millis(2500), 0.05);
        assert_eq!(snap.total, 2000);
        assert_eq!(snap.requests, 3);
        assert_eq!(snap.max_start, 40);
        assert_eq!(snap.buckets, 2);
        probe.reset();
        assert_eq!(probe.snapshot().requests, 0);
    }
}
