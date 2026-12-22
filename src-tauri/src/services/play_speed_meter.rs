//! 播放下行速率计量（对齐上游 `lib/services/play_speed_meter.dart`）。
//!
//! 中继 `/play` 是播放数据唯一的必经之路，在这里数字节最准：它反映用户实际拿到的
//! 下行速率，而不是容器里写的标称码率（Remux / WEB 源常为 0）。

use serde::Serialize;
use std::sync::Mutex;
use std::time::Instant;

const MIN_WINDOW_MS: u128 = 300;
const STALE_MS: u128 = 3000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelaySpeedStatus {
    pub total_bytes: u64,
    pub bytes_per_second: f64,
    pub text: String,
    pub flowing: bool,
}

#[derive(Debug)]
pub struct PlaySpeedMeter {
    total: u64,
    sample_total: u64,
    started: Instant,
    bytes_per_second: f64,
}

impl Default for PlaySpeedMeter {
    fn default() -> Self {
        Self {
            total: 0,
            sample_total: 0,
            started: Instant::now(),
            bytes_per_second: 0.0,
        }
    }
}

impl PlaySpeedMeter {
    pub fn add(&mut self, bytes: u64) {
        self.total = self.total.saturating_add(bytes);
    }

    /// 播放器换了地址（切集 / 换线路）：累计值归零。
    pub fn reset(&mut self) {
        self.total = 0;
        self.sample_total = 0;
        self.bytes_per_second = 0.0;
        self.started = Instant::now();
    }

    pub fn total_bytes(&self) -> u64 {
        self.total
    }

    pub fn bytes_per_second(&mut self) -> f64 {
        let elapsed = self.started.elapsed().as_millis();
        if elapsed < MIN_WINDOW_MS {
            return self.bytes_per_second;
        }
        let delta = self.total.saturating_sub(self.sample_total);
        if delta == 0 {
            if elapsed >= STALE_MS {
                self.bytes_per_second = 0.0;
            }
            return self.bytes_per_second;
        }
        self.bytes_per_second = delta as f64 * 1000.0 / elapsed as f64;
        self.sample_total = self.total;
        self.started = Instant::now();
        self.bytes_per_second
    }

    pub fn flowing(&mut self) -> bool {
        self.bytes_per_second() > 0.0
    }

    /// 上屏文案：`12.3 MB/s` / `860 KB/s` / `0 B/s`（空串表示无流量）。
    pub fn text(&mut self) -> String {
        let value = self.bytes_per_second();
        if value <= 0.0 {
            return String::new();
        }
        if value >= 1024.0 * 1024.0 {
            format!("{:.1} MB/s", value / (1024.0 * 1024.0))
        } else if value >= 1024.0 {
            format!("{} KB/s", (value / 1024.0).round() as u64)
        } else {
            format!("{} B/s", value.round() as u64)
        }
    }
}

static GLOBAL_METER: Mutex<Option<PlaySpeedMeter>> = Mutex::new(None);

fn with_meter<R>(f: impl FnOnce(&mut PlaySpeedMeter) -> R) -> R {
    let mut guard = GLOBAL_METER.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(PlaySpeedMeter::default))
}

pub fn global_add(bytes: u64) {
    if bytes > 0 {
        with_meter(|m| m.add(bytes));
    }
}

pub fn global_reset() {
    with_meter(|m| m.reset());
}

pub fn global_status() -> RelaySpeedStatus {
    with_meter(|m| {
        let bps = m.bytes_per_second();
        RelaySpeedStatus {
            total_bytes: m.total_bytes(),
            bytes_per_second: bps,
            text: m.text(),
            flowing: bps > 0.0,
        }
    })
}

#[cfg(test)]
mod tests_play_speed_meter {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn accumulates_and_reports_rate() {
        let mut m = PlaySpeedMeter::default();
        m.add(0);
        assert_eq!(m.total_bytes(), 0);
        m.add(500_000);
        thread::sleep(Duration::from_millis(330));
        assert!(m.bytes_per_second() > 0.0);
        assert!(m.text().ends_with("KB/s") || m.text().ends_with("MB/s"));
    }

    #[test]
    fn reset_clears_counters() {
        let mut m = PlaySpeedMeter::default();
        m.add(1000);
        m.reset();
        assert_eq!(m.total_bytes(), 0);
        assert_eq!(m.bytes_per_second(), 0.0);
        assert_eq!(m.text(), "");
        assert!(!m.flowing());
    }

    #[test]
    fn stale_rate_decays_to_zero() {
        let mut m = PlaySpeedMeter::default();
        m.add(100_000);
        thread::sleep(Duration::from_millis(350));
        assert!(m.bytes_per_second() > 0.0);
        thread::sleep(Duration::from_millis(3100));
        assert_eq!(m.bytes_per_second(), 0.0);
        assert_eq!(m.text(), "");
    }

    #[test]
    fn formats_speed_text() {
        let mut m = PlaySpeedMeter::default();
        m.add(3 * 1024 * 1024);
        thread::sleep(Duration::from_millis(320));
        assert!(m.text().ends_with("MB/s"), "got {}", m.text());
    }
}
