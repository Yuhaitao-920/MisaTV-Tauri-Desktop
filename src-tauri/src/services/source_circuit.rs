//! 源健康度阶梯熔断（对齐上游 source_circuit_breaker.dart）。
//!
//! 聚合搜索会对几十个源并发请求。失效源如果每次都参与，会把每轮搜索拖到单源超时上限。
//! 按连续失败次数做阶梯冷却：
//!   · 第 1 次失败：只记账，不阻断（偶发抖动）；
//!   · 第 2 次失败：冷却 15 分钟；
//!   · 第 3 次失败：冷却 2 小时；
//!   · 第 4 次及以上：冷却 24 小时；
//! 冷却结束自动放行一次探测；成功一次立即清零并恢复正常。
//! 另外：长期「请求成功但 0 条」的源达到阈值后先跳过，每 N 轮放行一次探测。

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// 单次失败记录（对齐上游 SourceCircuitRecord）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitRecord {
    pub failure_count: u32,
    pub last_failure_at: i64,
    pub cooldown_until: i64,
    pub last_error: String,
}

/// 给设置页展示的冷却中源（脱敏后的精简视图）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitView {
    pub key: String,
    pub failure_count: u32,
    pub cooldown_until: i64,
    pub remaining_secs: u64,
    pub last_error: String,
}

/// 熔断状态快照（给设置页展示）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitSnapshot {
    pub cooling_count: usize,
    pub records: Vec<CircuitView>,
    pub empty_streaks: HashMap<String, u32>,
}

pub const COOLDOWN_LEVELS: [Duration; 3] = [
    Duration::from_secs(15 * 60),
    Duration::from_secs(2 * 60 * 60),
    Duration::from_secs(24 * 60 * 60),
];
/// 连续「成功但 0 条」达到该值后开始跳过（对齐上游 emptySkipThreshold）。
pub const EMPTY_SKIP_THRESHOLD: u32 = 8;
/// 每 N 轮放行一次探测（对齐上游 emptyProbeEvery）。
pub const EMPTY_PROBE_EVERY: u32 = 5;

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn cooldown_for(count: u32) -> Duration {
    match count {
        0 | 1 => Duration::ZERO,
        2 => COOLDOWN_LEVELS[0],
        3 => COOLDOWN_LEVELS[1],
        _ => COOLDOWN_LEVELS[2],
    }
}

fn short_error(err: &str) -> String {
    let text = err.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= 300 {
        text
    } else {
        text.chars().take(300).collect::<String>() + "…"
    }
}

#[derive(Debug, Default)]
pub struct SourceCircuitBreaker {
    records: HashMap<String, CircuitRecord>,
    empty_streaks: HashMap<String, u32>,
    empty_skips: HashMap<String, u32>,
}

impl SourceCircuitBreaker {
    /// 该源当前是否可用（冷却中返回 false）。
    pub fn is_available(&self, key: &str) -> bool {
        match self.records.get(key) {
            None => true,
            Some(r) => now_secs() >= r.cooldown_until,
        }
    }

    pub fn failure_count(&self, key: &str) -> u32 {
        self.records.get(key).map(|r| r.failure_count).unwrap_or(0)
    }

    pub fn cooldown_remaining_secs(&self, key: &str) -> u64 {
        match self.records.get(key) {
            None => 0,
            Some(r) => (r.cooldown_until - now_secs()).max(0) as u64,
        }
    }

    /// 记录一次失败，返回本次触发的冷却时长（0 = 不阻断）。
    pub fn record_failure(&mut self, key: &str, error: &str) -> Duration {
        if key.is_empty() {
            return Duration::ZERO;
        }
        let now = now_secs();
        let next = self.failure_count(key) + 1;
        let cooldown = cooldown_for(next);
        self.records.insert(
            key.to_string(),
            CircuitRecord {
                failure_count: next,
                last_failure_at: now,
                cooldown_until: now + cooldown.as_secs() as i64,
                last_error: short_error(error),
            },
        );
        cooldown
    }

    /// 成功一次即自愈：清空该源的失败计数与冷却。
    pub fn record_success(&mut self, key: &str) {
        if !key.is_empty() {
            self.records.remove(key);
        }
    }

    /// 记录一次「请求成功但 0 条」。
    pub fn record_empty(&mut self, key: &str) {
        if key.is_empty() {
            return;
        }
        *self.empty_streaks.entry(key.to_string()).or_insert(0) += 1;
        self.empty_skips.remove(key);
    }

    /// 记录一次有结果：零结果计数清零。
    pub fn record_hit(&mut self, key: &str) {
        if key.is_empty() {
            return;
        }
        self.empty_streaks.remove(key);
        self.empty_skips.remove(key);
    }

    /// 本轮是否因「长期零结果」跳过该源（每 EMPTY_PROBE_EVERY 轮放行一次探测）。
    pub fn should_skip_as_empty(&mut self, key: &str) -> bool {
        let streak = self.empty_streaks.get(key).copied().unwrap_or(0);
        if streak < EMPTY_SKIP_THRESHOLD {
            return false;
        }
        let skipped = self.empty_skips.get(key).copied().unwrap_or(0);
        if skipped >= EMPTY_PROBE_EVERY - 1 {
            self.empty_skips.insert(key.to_string(), 0);
            return false;
        }
        self.empty_skips.insert(key.to_string(), skipped + 1);
        true
    }

    /// 手动重置指定源；key 为空时清空全部。
    pub fn reset(&mut self, key: &str) {
        if key.is_empty() {
            self.records.clear();
            self.empty_streaks.clear();
            self.empty_skips.clear();
        } else {
            self.records.remove(key);
            self.empty_streaks.remove(key);
            self.empty_skips.remove(key);
        }
    }

    pub fn snapshot(&self) -> CircuitSnapshot {
        let now = now_secs();
        let mut records: Vec<CircuitView> = self
            .records
            .iter()
            .filter(|(_, r)| r.cooldown_until > now)
            .map(|(k, r)| CircuitView {
                key: k.clone(),
                failure_count: r.failure_count,
                cooldown_until: r.cooldown_until,
                remaining_secs: (r.cooldown_until - now).max(0) as u64,
                last_error: r.last_error.clone(),
            })
            .collect();
        records.sort_by(|a, b| b.remaining_secs.cmp(&a.remaining_secs));
        CircuitSnapshot {
            cooling_count: records.len(),
            records,
            empty_streaks: self.empty_streaks.clone(),
        }
    }

    /// 导出为 JSON（对齐上游 exportJsonString，零结果计数单独放 __empty）。
    pub fn export_json(&self) -> String {
        let mut map = serde_json::Map::new();
        for (k, r) in &self.records {
            if let Ok(v) = serde_json::to_value(r) {
                map.insert(k.clone(), v);
            }
        }
        if !self.empty_streaks.is_empty() {
            if let Ok(v) = serde_json::to_value(&self.empty_streaks) {
                map.insert("__empty".to_string(), v);
            }
        }
        serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_string())
    }

    /// 导入 JSON（损坏档案按空处理；早于 7 天前的冷却记录丢弃）。
    pub fn import_json(&mut self, raw: &str) {
        let text = raw.trim();
        if text.is_empty() {
            return;
        }
        let value: serde_json::Value = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(_) => return,
        };
        let obj = match value.as_object() {
            Some(o) => o,
            None => return,
        };
        let now = now_secs();
        let cutoff = now - 7 * 24 * 60 * 60;
        if let Some(empty) = obj.get("__empty").and_then(|v| v.as_object()) {
            for (k, v) in empty {
                if let Some(n) = v.as_u64() {
                    self.empty_streaks.insert(k.clone(), n as u32);
                }
            }
        }
        for (k, v) in obj {
            if k == "__empty" {
                continue;
            }
            if let Ok(record) = serde_json::from_value::<CircuitRecord>(v.clone()) {
                if record.cooldown_until < cutoff {
                    continue;
                }
                self.records.insert(k.clone(), record);
            }
        }
    }
}

/// Tauri 全局状态：熔断表 + 持久化文件路径。
pub struct CircuitState {
    pub inner: Mutex<SourceCircuitBreaker>,
    pub file: std::path::PathBuf,
}

impl CircuitState {
    pub fn load(file: std::path::PathBuf) -> Self {
        let mut breaker = SourceCircuitBreaker::default();
        if let Ok(raw) = std::fs::read_to_string(&file) {
            breaker.import_json(&raw);
        }
        Self {
            inner: Mutex::new(breaker),
            file,
        }
    }

    pub fn persist(&self, breaker: &SourceCircuitBreaker) {
        if let Some(parent) = self.file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&self.file, breaker.export_json());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldown_levels() {
        assert_eq!(cooldown_for(0), Duration::ZERO);
        assert_eq!(cooldown_for(1), Duration::ZERO);
        assert_eq!(cooldown_for(2), Duration::from_secs(900));
        assert_eq!(cooldown_for(3), Duration::from_secs(7200));
        assert_eq!(cooldown_for(4), Duration::from_secs(86400));
        assert_eq!(cooldown_for(9), Duration::from_secs(86400));
    }

    #[test]
    fn failure_then_success_self_heals() {
        let mut c = SourceCircuitBreaker::default();
        let k = "site-a";
        assert_eq!(c.record_failure(k, "timeout"), Duration::ZERO);
        assert!(c.is_available(k));
        assert_eq!(c.record_failure(k, "error 404"), Duration::from_secs(900));
        assert!(!c.is_available(k));
        assert_eq!(c.failure_count(k), 2);
        assert!(c.cooldown_remaining_secs(k) > 0);
        c.record_success(k);
        assert!(c.is_available(k));
        assert_eq!(c.failure_count(k), 0);
    }

    #[test]
    fn empty_streak_skip_and_probe() {
        let mut c = SourceCircuitBreaker::default();
        let k = "site-b";
        for _ in 0..7 {
            c.record_empty(k);
            assert!(!c.should_skip_as_empty(k));
        }
        // 第 8 次起：跳过 4 轮，第 5 轮放行探测。
        c.record_empty(k);
        assert!(c.should_skip_as_empty(k));
        assert!(c.should_skip_as_empty(k));
        assert!(c.should_skip_as_empty(k));
        assert!(c.should_skip_as_empty(k));
        assert!(!c.should_skip_as_empty(k));
        c.record_hit(k);
        assert_eq!(c.empty_streaks.get(k), None);
        assert!(!c.should_skip_as_empty(k));
    }

    #[test]
    fn persist_roundtrip() {
        let mut c = SourceCircuitBreaker::default();
        c.record_failure("site-c", "boom");
        c.record_failure("site-c", "boom again");
        c.record_empty("site-d");
        let json = c.export_json();
        let mut c2 = SourceCircuitBreaker::default();
        c2.import_json(&json);
        assert_eq!(c2.failure_count("site-c"), 2);
        assert!(!c2.is_available("site-c"));
        assert_eq!(c2.empty_streaks.get("site-d"), Some(&1));
    }

    #[test]
    fn corrupt_json_is_noop() {
        let mut c = SourceCircuitBreaker::default();
        c.import_json("not json {");
        assert_eq!(c.snapshot().cooling_count, 0);
    }
}
