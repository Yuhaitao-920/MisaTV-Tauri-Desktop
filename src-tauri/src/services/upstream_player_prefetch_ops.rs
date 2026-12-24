//! 上游 `player/**` / `torrent/**` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `ExternalPlaylistService.createPlaylist`、`PrefetchController.prefetchAhead`、
//! `EpisodeWatchStateStore.recordWatched`、`PlayerKernelHooks.setExternalSubtitle` /
//! `setSubtitleTracks`、`SubtitleOffsetFiles.resetHooks`、
//! `DownloadManager.startPolling` 与 `TorrentPlay.setDownloadDir`。
//! 关键约束：外部播放列表把当前集置顶且写真实地址避免重新起蜘蛛、
//! 预取取消后不再产生请求、已看记录时间戳单调且清除墓碑、
//! 下载目录切换需重建 sidecar 与会话、轮询定时器幂等。

use serde_json::{json, Value};
use std::collections::BTreeSet;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 对齐 `ExternalPlaylistService.createPlaylist`：当前集置顶轮转，写入 M3U 文本。
pub fn create_playlist(
    relay_base: &str,
    episodes: &[Value],
    current_index: i64,
    current_url: Option<&str>,
    token: &str,
) -> Option<Value> {
    if episodes.len() < 2 || relay_base.trim().is_empty() {
        return None;
    }
    let index = current_index.clamp(0, episodes.len() as i64 - 1) as usize;
    let mut order: Vec<usize> = (index..episodes.len()).collect();
    order.extend(0..index);
    let mut lines = vec!["#EXTM3U".to_string()];
    for &ep_idx in &order {
        let raw_name = s(&episodes[ep_idx], "name").replace(['\r', '\n'], " ");
        let name = raw_name.trim();
        let name = if name.is_empty() {
            format!("第{}集", ep_idx + 1)
        } else {
            name.to_string()
        };
        let direct = if ep_idx == index {
            current_url
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .map(str::to_string)
        } else {
            None
        };
        lines.push(format!("#EXTINF:-1,{name}"));
        lines.push(direct.unwrap_or_else(|| {
            format!(
                "{}/ext/{token}/{}",
                relay_base.trim_end_matches('/'),
                ep_idx
            )
        }));
    }
    Some(json!({
        "token": token,
        "currentIndex": index,
        "path": format!("ext-playlists/{token}.m3u"),
        "content": format!("{}\n", lines.join("\n")),
        "count": episodes.len(),
    }))
}

/// 对齐 `PrefetchController.prefetchAhead`：按 off/one/two 限额与取消门禁生成结果。
pub fn prefetch_ahead(
    upcoming: &[Value],
    mode: &str,
    canceled: bool,
    current_index: i64,
    episode_count: i64,
) -> Vec<Value> {
    let limit = match mode {
        "off" => 0,
        "one" => 1,
        "two" => 2,
        _ => 1,
    };
    if canceled {
        return vec![json!({"allowed": false, "reason": "canceled", "message": "预取已取消"})];
    }
    let mut seen = BTreeSet::new();
    let mut outcomes = Vec::new();
    for target in upcoming {
        if outcomes.len() >= limit {
            break;
        }
        let url = s(target, "url").trim().to_string();
        let token = s(target, "episodeToken").trim().to_string();
        let allowed = !url.is_empty() && !token.is_empty() && seen.insert(token.clone());
        outcomes.push(json!({
            "allowed": allowed,
            "reason": if url.is_empty() { "emptyUrl" } else if !seen.is_empty() && allowed { "accepted" } else { "duplicate" },
            "episodeToken": token,
            "currentIndex": current_index,
            "episodeCount": episode_count,
        }));
    }
    outcomes
}

/// 对齐 `EpisodeWatchStateStore.recordWatched`：无痕/非正时长拒绝，时间戳单调并清墓碑。
pub fn record_watched(
    key: &str,
    duration_ms: i64,
    incognito: bool,
    existing_updated_at_ms: i64,
    deleted: &BTreeSet<String>,
) -> Value {
    if incognito || duration_ms <= 0 || key.is_empty() {
        return json!({"saved": false});
    }
    let stamp = next_stamp_ms(existing_updated_at_ms);
    json!({
        "saved": true,
        "entry": {
            "key": key,
            "status": "watched",
            "positionMs": duration_ms,
            "durationMs": duration_ms,
            "updatedAtMs": stamp,
            "evidence": "completed",
        },
        "tombstoneCleared": deleted.contains(key),
    })
}

fn next_stamp_ms(existing: i64) -> i64 {
    let now = 1_760_000_000_000i64;
    if now <= existing {
        existing + 1
    } else {
        now
    }
}

/// 对齐 `PlayerKernelHooks.setExternalSubtitle`：debug hook 优先于播放器内核。
pub fn set_external_subtitle(path: &str, hook_active: bool) -> Value {
    if path.trim().is_empty() {
        return json!({"applied": false, "via": "none"});
    }
    json!({"applied": true, "via": if hook_active { "debugHook" } else { "controller" }, "path": path})
}

/// 对齐 `PlayerKernelHooks.setSubtitleTracks`：非 fvp 内核缺接口时安全返回 false。
pub fn set_subtitle_tracks(tracks: &[i64], hook_active: bool, kernel_supports: bool) -> bool {
    if hook_active || kernel_supports {
        let _ = tracks;
        true
    } else {
        false
    }
}

/// 对齐 `SubtitleOffsetFiles.resetHooks`：清除所有字幕偏移调试钩子。
pub fn reset_hooks() -> Value {
    json!({"debugReadText": null, "debugWriteShifted": null})
}

/// 对齐 `DownloadManager.startPolling`：已存在定时器时保持原定时器。
pub fn start_polling(already_running: bool, interval_ms: i64) -> Value {
    let interval = if interval_ms > 0 { interval_ms } else { 2000 };
    json!({"started": !already_running, "intervalMs": interval, "quiet": true})
}

/// 对齐 `TorrentPlay.setDownloadDir`：目录变化时重建 sidecar 并清空会话。
pub fn set_download_dir(current: &str, next: &str, support_dir: &str) -> Value {
    let next = next.trim();
    if next == current {
        return json!({"changed": false, "downloadDir": current});
    }
    json!({
        "changed": true,
        "downloadDir": next,
        "sidecarDisposed": true,
        "sessionsCleared": true,
        "supportDir": support_dir,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "createPlaylist" => json!(create_playlist(
            s(q, "relayBase"),
            q["episodes"]
                .as_array()
                .map(|a| a.as_slice())
                .unwrap_or(&[]),
            i(q, "currentIndex"),
            q.get("currentUrl").and_then(Value::as_str),
            s(q, "token"),
        )),
        "prefetchAhead" => json!(prefetch_ahead(
            q["upcoming"]
                .as_array()
                .map(|a| a.as_slice())
                .unwrap_or(&[]),
            s(q, "mode"),
            b(q, "canceled"),
            i(q, "currentIndex"),
            i(q, "episodeCount"),
        )),
        "recordWatched" => {
            let deleted: BTreeSet<String> = q["deleted"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            record_watched(
                s(q, "key"),
                i(q, "durationMs"),
                b(q, "incognito"),
                i(q, "existingUpdatedAtMs"),
                &deleted,
            )
        }
        "setExternalSubtitle" => set_external_subtitle(s(q, "path"), b(q, "hookActive")),
        "setSubtitleTracks" => json!(set_subtitle_tracks(
            &q["tracks"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_i64()).collect::<Vec<_>>())
                .unwrap_or_default(),
            b(q, "hookActive"),
            b(q, "kernelSupports"),
        )),
        "resetHooks" => reset_hooks(),
        "startPolling" => start_polling(b(q, "alreadyRunning"), i(q, "intervalMs")),
        "setDownloadDir" => set_download_dir(s(q, "current"), s(q, "next"), s(q, "supportDir")),
        _ => json!({"error": "unknown upstream_player_prefetch_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playlist_puts_current_first_and_uses_direct_url() {
        let episodes = vec![
            json!({"name": "第1集"}),
            json!({"name": "第2集"}),
            json!({"name": "第3集"}),
        ];
        let out = create_playlist(
            "http://127.0.0.1:9978",
            &episodes,
            1,
            Some("https://cdn/ep2.m3u8"),
            "ep1",
        )
        .unwrap();
        let content = out["content"].as_str().unwrap();
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines[0], "#EXTM3U");
        assert_eq!(lines[1], "#EXTINF:-1,第2集");
        assert_eq!(lines[2], "https://cdn/ep2.m3u8");
        assert_eq!(lines[3], "#EXTINF:-1,第3集");
        assert_eq!(lines[4], "http://127.0.0.1:9978/ext/ep1/2");
        assert_eq!(lines[5], "#EXTINF:-1,第1集");
        assert!(create_playlist("http://x", &episodes[..1], 0, None, "t").is_none());
    }

    #[test]
    fn prefetch_respects_cancel_and_limit() {
        let upcoming = vec![
            json!({"episodeToken": "e2", "url": "https://a/2"}),
            json!({"episodeToken": "e3", "url": "https://a/3"}),
            json!({"episodeToken": "e2", "url": "https://a/2"}),
        ];
        assert_eq!(
            prefetch_ahead(&upcoming, "two", true, 0, 10)[0]["reason"],
            "canceled"
        );
        assert_eq!(prefetch_ahead(&upcoming, "one", false, 0, 10).len(), 1);
        assert_eq!(prefetch_ahead(&upcoming, "two", false, 0, 10).len(), 2);
        assert_eq!(prefetch_ahead(&upcoming, "off", false, 0, 10).len(), 0);
    }

    #[test]
    fn record_watched_guards_incognito_and_clears_tombstone() {
        let mut deleted = BTreeSet::new();
        deleted.insert("k1".into());
        assert_eq!(record_watched("k1", 0, false, 0, &deleted)["saved"], false);
        assert_eq!(
            record_watched("k1", 1000, true, 0, &deleted)["saved"],
            false
        );
        let ok = record_watched("k1", 1000, false, 2_000_000_000_000, &deleted);
        assert_eq!(ok["saved"], true);
        assert_eq!(ok["tombstoneCleared"], true);
        assert_eq!(ok["entry"]["updatedAtMs"], 2_000_000_000_001i64);
    }

    #[test]
    fn download_dir_and_polling_are_idempotent() {
        assert_eq!(set_download_dir("/d", "/d", "/s")["changed"], false);
        assert_eq!(set_download_dir("/d", "/e", "/s")["changed"], true);
        assert_eq!(start_polling(true, 1000)["started"], false);
        assert_eq!(start_polling(false, 0)["intervalMs"], 2000);
    }

    #[test]
    fn subtitle_hooks_fallback() {
        assert_eq!(set_external_subtitle("", false)["applied"], false);
        assert_eq!(set_external_subtitle("/a.srt", false)["via"], "controller");
        assert_eq!(set_external_subtitle("/a.srt", true)["via"], "debugHook");
        assert!(!set_subtitle_tracks(&[1], false, false));
        assert!(set_subtitle_tracks(&[1], false, true));
    }
}
