//! 历史持久集号索引透传（对齐上游 `lib/ui/open_player.dart` 1.7.3+22 改动）。
//!
//! 打开播放器时，历史记录的集号索引与当前 `episodeIndex` 必须一致，
//! 否则续播进度会写到错误的集上；越界 / 负数 / 非数字一律回退到当前下标。

use serde_json::{json, Value};

fn i(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(Value::as_i64)
}

pub fn persistent_index(episodes: &Value, episode_index: i64, history: Option<&Value>) -> i64 {
    let len = episodes.as_array().map(|a| a.len() as i64).unwrap_or(0);
    let clamp = |n: i64| if n < 0 { 0 } else if len > 0 && n >= len { len - 1 } else { n };
    let current = clamp(episode_index);
    let Some(h) = history else { return current; };
    let saved = h.get("episodeIndex").and_then(Value::as_i64)
        .or_else(|| h.get("historyEpisodeIndex").and_then(Value::as_i64));
    // 历史索引只在 collected 明确指向当前剧集时生效，避免旧记录串集。
    let same_work = h.get("workKey").and_then(Value::as_str)
        .zip(episodes.get("workKey").and_then(Value::as_str))
        .map(|(a, b)| a == b)
        .unwrap_or(true);
    if !same_work { return current; }
    saved.map(clamp).unwrap_or(current)
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("persistentIndex");
    let episodes = q.get("episodes").unwrap_or(&Value::Null);
    let current = i(q, "episodeIndex").unwrap_or(0);
    let idx = match action {
        "persistentIndex" | "resolve" => persistent_index(episodes, current, q.get("history")),
        _ => return json!({ "error": "unknown history_episode_index action", "action": action }),
    };
    json!({
        "historyEpisodeIndex": idx,
        "episodeIndex": idx,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn propagates_valid_history_index_and_clamps() {
        let eps = json!([{"id":1},{"id":2},{"id":3}]);
        let r = handle(&json!({ "episodes": eps, "episodeIndex": 2, "history": {"episodeIndex": 1} }));
        assert_eq!(r["historyEpisodeIndex"], 1);
        assert_eq!(r["episodeIndex"], 1);
        assert_eq!(handle(&json!({ "episodes": eps, "episodeIndex": 0, "history": {"episodeIndex": 99} }))["episodeIndex"], 2);
        assert_eq!(handle(&json!({ "episodes": eps, "episodeIndex": 2 }))["episodeIndex"], 2);
    }

    #[test]
    fn different_work_never_overrides() {
        let eps = json!({"workKey": "w1", "items": [1,2,3]});
        let r = handle(&json!({ "episodes": eps, "episodeIndex": 2, "history": {"workKey": "w2", "episodeIndex": 0} }));
        assert_eq!(r["episodeIndex"], 2);
    }
}
