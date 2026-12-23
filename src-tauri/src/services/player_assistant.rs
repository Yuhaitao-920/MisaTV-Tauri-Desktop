//! 播放助手偏好与单集观看状态内核（对齐上游 player/player_assistant_prefs.dart）。
//!
//! 关键约束：
//! - 作品/单集键按成员作用域构造；未提供可信剪辑版本时保持 `unknown`，不默认合并到 standard。
//! - 进度按「序号推进」，允许用户回拖；不按设备时钟取最大播放位置。
//! - 用户手工改回未看会写入 `manual_unwatched_at_ms`，抵抗旧窗口重放「已看」。
//! - 删除单条 / 清空会提升代次，使旧会话写入失效；明确重新播放才允许重建。
//! - 纯 std 实现，不依赖 serde/DOM，便于独立单测。

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

pub const K_MOVIE_EPISODE_TOKEN: &str = "kMovieEpisodeToken";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EpisodeWatchStatus {
    #[default]
    Unknown,
    Unwatched,
    InProgress,
    Watched,
}

impl EpisodeWatchStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Unwatched => "unwatched",
            Self::InProgress => "inProgress",
            Self::Watched => "watched",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EpisodeWatchRecord {
    pub key: String,
    pub status: EpisodeWatchStatus,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub updated_at_ms: i64,
    pub evidence: String,
    pub manual_unwatched_at_ms: i64,
    /// 写入该记录时的状态代次；低于当前代次的旧会话写入应被拒绝。
    pub generation: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoBookmark {
    pub id: String,
    pub work_key: String,
    pub title: String,
    pub episode_name: String,
    pub position_ms: i64,
    pub label: String,
    pub created_at: i64,
}

/// 上游 `playbackWorkKey`：订阅 | 源 | 作品 ID。
pub fn playback_work_key(subscription_key: &str, source_key: &str, vod_id: &str) -> String {
    format!("{}|{}|{}", subscription_key.trim(), source_key.trim(), vod_id.trim())
}

/// 未提供可信剪辑版本时保持独立未知键，不能默认当成 standard 合并。
pub fn normalized_episode_version_id(version_id: Option<&str>) -> String {
    let trimmed = version_id.unwrap_or("").trim();
    if trimmed.is_empty() {
        "unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpisodeInfo {
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub special: bool,
    pub date_ordinal: Option<i32>,
}

fn digits_value(s: &str) -> Option<i32> {
    let t = s.trim();
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    t.parse::<i32>().ok()
}

/// 对齐上游 `normalizeEpisodeInfo` 的核心识别口径：SxxExx / 第N季第N集 / 第N集 / SP / 日期序号。
pub fn normalize_episode_info(name: &str) -> EpisodeInfo {
    let lower = name.to_lowercase();
    let mut info = EpisodeInfo::default();

    // SP / 特别篇：SP03 或 特别篇3
    if lower.starts_with("sp") || lower.contains("特别篇") {
        info.special = true;
        let tail = lower
            .trim_start_matches("sp")
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>();
        info.episode = digits_value(&tail);
        return info;
    }

    // 日期型：2024-01-02 / 2024.01.02 / 20240102
    let ymd = lower
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    if ymd.len() >= 3 && ymd[0].len() == 4 {
        if let (Some(y), Some(m), Some(d)) = (
            digits_value(ymd[0]),
            digits_value(ymd[1]),
            digits_value(ymd[2]),
        ) {
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                info.date_ordinal = Some(y * 10_000 + m * 100 + d);
                return info;
            }
        }
    }

    // S01E02 / S1E2
    if let Some(pos) = lower.find('e') {
        let before = &lower[..pos];
        let after = &lower[pos + 1..];
        if let Some(s_pos) = before.rfind('s') {
            let season = digits_value(&before[s_pos + 1..]);
            let ep = after
                .chars()
                .skip_while(|c| !c.is_ascii_digit())
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>();
            let episode = digits_value(&ep);
            if season.is_some() || episode.is_some() {
                info.season = season;
                info.episode = episode;
                return info;
            }
        }
    }

    // 第N季第N集 / 第N集
    let season = lower
        .split("第")
        .nth(1)
        .and_then(|tail| tail.split('季').next())
        .and_then(digits_value);
    if season.is_some() {
        let ep = lower
            .split('集')
            .next()
            .unwrap_or("")
            .rsplit('第')
            .next()
            .unwrap_or("")
            .trim();
        info.season = season;
        info.episode = digits_value(ep);
        return info;
    }
    let first_ep = lower
        .split("第")
        .nth(1)
        .and_then(|tail| tail.split('集').next())
        .and_then(digits_value);
    if first_ep.is_some() {
        info.episode = first_ep;
        return info;
    }

    // 纯数字或 01/02 形式
    let num = lower
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>();
    info.episode = digits_value(&num);
    info
}

/// 对齐上游 `episodeStateKeyFor`。
pub fn episode_state_key_for(
    work_key: &str,
    episode_name: &str,
    episode_index: i32,
    version_id: Option<&str>,
) -> String {
    let info = normalize_episode_info(episode_name);
    let id = if info.special {
        format!("SP{}:{}", info.episode.unwrap_or(0), info.season.unwrap_or(-1))
    } else if let Some(ordinal) = info.date_ordinal {
        format!("D{}", ordinal)
    } else if let Some(ep) = info.episode {
        format!("S{}E{}", info.season.unwrap_or(-1), ep)
    } else {
        format!("IDX{}", episode_index.max(0))
    };
    format!("{}|{}|v{}", work_key, id, normalized_episode_version_id(version_id))
}

/// 按作品记忆的倍速（对齐 PerSeriesSpeedStore），超出合法范围回退默认 1.0。
pub fn clamp_series_speed(speed: f64) -> f64 {
    if !speed.is_finite() || speed < 0.5 || speed > 4.0 {
        return 1.0;
    }
    (speed * 100.0).round() / 100.0
}

/// 书签id：稳定标识，同一作品/集/位置去重。
pub fn bookmark_fingerprint(work_key: &str, episode_name: &str, position_ms: i64) -> String {
    let pos = position_ms.max(0);
    format!("{}|{}|{}", work_key.trim(), episode_name.trim(), pos)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EpisodeWatchStateStore {
    pub entries: HashMap<String, EpisodeWatchRecord>,
    pub deleted: HashMap<String, u64>,
    pub generation: u64,
    pub clear_generation: u64,
}

impl EpisodeWatchStateStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status_for(
        &self,
        key: &str,
        trusted_identity: bool,
        session_generation: u64,
    ) -> EpisodeWatchStatus {
        if !trusted_identity || session_generation < self.clear_generation {
            return EpisodeWatchStatus::Unknown;
        }
        if let Some(&g) = self.deleted.get(key) {
            if g > session_generation {
                return EpisodeWatchStatus::Unknown;
            }
        }
        self.entries
            .get(key)
            .filter(|r| r.generation >= self.clear_generation && r.generation >= session_generation)
            .map(|r| r.status)
            .unwrap_or(EpisodeWatchStatus::Unknown)
    }

    /// 用户手工改回未看：写入撤销时间并提升代次，使旧窗口「已看」重放无效。
    pub fn mark_unwatched(&mut self, key: &str, now_ms: i64) {
        self.generation = self.generation.saturating_add(1);
        let entry = self
            .entries
            .entry(key.to_string())
            .or_insert_with(|| EpisodeWatchRecord {
                key: key.to_string(),
                status: EpisodeWatchStatus::Unwatched,
                position_ms: 0,
                duration_ms: 0,
                updated_at_ms: now_ms,
                evidence: "manual".to_string(),
                manual_unwatched_at_ms: 0,
                generation: self.generation,
            });
        entry.status = EpisodeWatchStatus::Unwatched;
        entry.position_ms = 0;
        entry.updated_at_ms = now_ms;
        entry.evidence = "manual".to_string();
        entry.manual_unwatched_at_ms = now_ms;
        entry.generation = self.generation;
        self.deleted.remove(key);
    }

    pub fn delete(&mut self, key: &str, now_ms: i64) {
        self.generation = self.generation.saturating_add(1);
        self.entries.remove(key);
        self.deleted.insert(key.to_string(), self.generation);
        let _ = now_ms;
    }

    pub fn clear_all(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.clear_generation = self.generation;
        self.entries.clear();
        self.deleted.clear();
    }

    /// 写入真实播放进度。返回是否接受；旧会话代次、手工撤销、墓碑均拒绝。
    pub fn apply_position(
        &mut self,
        key: &str,
        position_ms: i64,
        duration_ms: i64,
        evidence: &str,
        now_ms: i64,
        trusted_identity: bool,
        session_generation: u64,
        replayed_watched: bool,
    ) -> bool {
        if !trusted_identity || session_generation < self.clear_generation {
            return false;
        }
        if let Some(&g) = self.deleted.get(key) {
            if g > session_generation {
                return false;
            }
        }
        if let Some(existing) = self.entries.get(key) {
            if existing.manual_unwatched_at_ms > 0 && !replayed_watched {
                return false;
            }
            if existing.status == EpisodeWatchStatus::Watched && !replayed_watched {
                return false;
            }
            if existing.generation > session_generation {
                return false;
            }
        }
        let pos = position_ms.max(0);
        let dur = duration_ms.max(0);
        let status = if dur > 0 && pos * 100 >= dur * 95 {
            EpisodeWatchStatus::Watched
        } else if pos > 0 {
            EpisodeWatchStatus::InProgress
        } else {
            EpisodeWatchStatus::Unwatched
        };
        self.entries.insert(
            key.to_string(),
            EpisodeWatchRecord {
                key: key.to_string(),
                status,
                position_ms: pos,
                duration_ms: dur,
                updated_at_ms: now_ms,
                evidence: evidence.to_string(),
                manual_unwatched_at_ms: 0,
                generation: session_generation.max(self.clear_generation),
            },
        );
        true
    }

    pub fn import_entries(&mut self, entries: HashMap<String, EpisodeWatchRecord>) {
        for (k, v) in entries {
            if v.generation >= self.clear_generation {
                self.entries.insert(k, v);
            }
        }
    }
}

/// 按作品 / 集 / 位置去重的书签列表（最多 200 条，按位置升序）。
pub fn dedupe_bookmarks(items: Vec<VideoBookmark>, limit: usize) -> Vec<VideoBookmark> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for item in items {
        let fp = bookmark_fingerprint(&item.work_key, &item.episode_name, item.position_ms);
        if seen.insert(fp) {
            out.push(item);
        }
    }
    out.sort_by(|a, b| a.position_ms.cmp(&b.position_ms).then(a.created_at.cmp(&b.created_at)));
    let cap = limit.max(1);
    if out.len() > cap {
        out.truncate(cap);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_and_episode_keys_follow_upstream() {
        let wk = playback_work_key("sub", "src", "vod1");
        assert_eq!(wk, "sub|src|vod1");
        assert_eq!(
            episode_state_key_for(&wk, "第2集", 1, None),
            "sub|src|vod1|S-1E2|vunknown"
        );
        assert_eq!(
            episode_state_key_for(&wk, "S01E03", 2, Some("director")),
            "sub|src|vod1|S1E3|vdirector"
        );
        assert_eq!(episode_state_key_for(&wk, "SP02", 0, None), "sub|src|vod1|SP2:-1|vunknown");
        assert_eq!(
            episode_state_key_for(&wk, "2024-01-02", 0, None),
            "sub|src|vod1|D20240102|vunknown"
        );
    }

    #[test]
    fn watch_state_rejects_stale_and_manual_unwatched_replay() {
        let mut store = EpisodeWatchStateStore::new();
        let key = "w|s|v|S-1E1|vunknown";
        assert!(store.apply_position(key, 9600, 10000, "play", 1000, true, 0, false));
        assert_eq!(store.status_for(key, true, 0), EpisodeWatchStatus::Watched);
        // 旧窗口重放已看，不覆盖手工未看
        store.mark_unwatched(key, 2000);
        assert_eq!(store.status_for(key, true, 1), EpisodeWatchStatus::Unwatched);
        assert!(!store.apply_position(key, 9800, 10000, "stale", 3000, true, 0, false));
        // 明确重新播放才允许重建
        assert!(store.apply_position(key, 1000, 10000, "replay", 4000, true, 1, true));
        assert_eq!(store.status_for(key, true, 1), EpisodeWatchStatus::InProgress);
    }

    #[test]
    fn delete_and_clear_bump_generation() {
        let mut store = EpisodeWatchStateStore::new();
        let key = "k1";
        assert!(store.apply_position(key, 100, 1000, "play", 100, true, 0, false));
        store.delete(key, 200);
        assert_eq!(store.status_for(key, true, 0), EpisodeWatchStatus::Unknown);
        assert!(!store.apply_position(key, 200, 1000, "old", 300, true, 0, false));
        store.clear_all();
        assert!(store.entries.is_empty());
        assert!(store.deleted.is_empty());
    }

    #[test]
    fn speed_and_bookmarks_rules() {
        assert_eq!(clamp_series_speed(f64::NAN), 1.0);
        assert_eq!(clamp_series_speed(9.0), 1.0);
        assert_eq!(clamp_series_speed(1.256), 1.26);
        let mk = |pos: i64, at: i64| VideoBookmark {
            id: String::new(),
            work_key: "w".into(),
            title: "t".into(),
            episode_name: "第1集".into(),
            position_ms: pos,
            label: String::new(),
            created_at: at,
        };
        let out = dedupe_bookmarks(vec![mk(20, 2), mk(10, 1), mk(20, 3)], 10);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].position_ms, 10);
    }
}
