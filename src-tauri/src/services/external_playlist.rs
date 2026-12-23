//! 第三方播放器的选集播放列表（M3U）。
//! 对齐上游 `lib/services/player/external_playlist_io.dart` + `cast_part.dart`。
//!
//! 外部播放器只认一个 URL，原来只能播当前这一集。这里写一份 M3U，把每一集
//! 指向本机中继的 `/ext/<token>/<index>`；外部播放器切集时由中继按需解析，
//! 避免启动前把整季直链全部跑一遍。当前集写真实已预热地址。

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

pub const DEFAULT_MAX_SESSIONS: usize = 12;
/// 会话过期时间（毫秒），对齐上游一天的陈旧清理窗口。
pub const SESSION_TTL_MS: u64 = 6 * 3600 * 1000;

static SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExternalPlaylistEpisode {
    pub name: String,
    pub url: String,
}

/// 生成安全 `#EXTINF` 标题：去除换行防注入，空名回退「第N集」。
pub fn safe_episode_title(raw: &str, index: usize) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c == '\r' || c == '\n' { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string();
    if cleaned.is_empty() {
        format!("第{}集", index + 1)
    } else {
        cleaned
    }
}

/// 当前集放在第一位（外部播放器默认从第一项起播），其余按原顺序轮转；
/// 这样「下一集」仍然是原剧集的下一集。
pub fn episode_order(len: usize, current_index: usize) -> Vec<usize> {
    if len == 0 {
        return Vec::new();
    }
    let idx = current_index.min(len - 1);
    (idx..len).chain(0..idx).collect()
}

/// 生成 M3U 文本。当前集写真实地址，其余写 `/ext/<token>/<index>`（有中继时）。
pub fn build_m3u(
    episodes: &[ExternalPlaylistEpisode],
    current_index: usize,
    current_url: Option<&str>,
    relay_base: &str,
    token: &str,
) -> String {
    let mut out = String::from("#EXTM3U\n");
    if episodes.len() < 2 {
        return out;
    }
    let index = current_index.min(episodes.len() - 1);
    let base = relay_base.trim().trim_end_matches('/');
    let direct = current_url.map(str::trim).filter(|s| !s.is_empty());
    for ep_idx in episode_order(episodes.len(), index) {
        let title = safe_episode_title(&episodes[ep_idx].name, ep_idx);
        out.push_str(&format!("#EXTINF:-1,{title}\n"));
        let line = if ep_idx == index {
            match direct {
                Some(url) => url.to_string(),
                None => episodes[ep_idx].url.clone(),
            }
        } else if !base.is_empty() {
            format!("{base}/ext/{token}/{ep_idx}")
        } else {
            episodes[ep_idx].url.clone()
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}

pub fn to_base36(mut n: u64) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".into();
    }
    let mut buf = Vec::new();
    while n > 0 {
        buf.push(DIGITS[(n % 36) as usize] as char);
        n /= 36;
    }
    buf.iter().rev().collect()
}

pub fn new_token(now_ms: u64) -> String {
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    format!("ep{}{}", to_base36(now_ms), seq)
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn session_dir(support_dir: &Path) -> PathBuf {
    support_dir.join("ext-playlists")
}

/// 清理过期会话并限制上限，返回保留的 token 列表（按文件修改时间升序）。
pub fn cleanup(dir: &Path, max_sessions: usize, now_ms: u64) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(PathBuf, u64, String)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("m3u") {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(now_ms);
        if now_ms.saturating_sub(modified) > SESSION_TTL_MS {
            let _ = fs::remove_file(&path);
            continue;
        }
        let token = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        files.push((path, modified, token));
    }
    files.sort_by_key(|f| f.1);
    let max = max_sessions.max(1);
    while files.len() > max {
        let (path, _, _) = files.remove(0);
        let _ = fs::remove_file(path);
    }
    files.into_iter().map(|f| f.2).collect()
}

/// 写入播放列表并返回文件路径。不足两集返回 None。
pub fn write_playlist(
    support_dir: &Path,
    episodes: &[ExternalPlaylistEpisode],
    current_index: usize,
    current_url: Option<&str>,
    relay_base: &str,
    max_sessions: usize,
) -> Result<Option<(String, String, String)>, String> {
    if episodes.len() < 2 {
        return Ok(None);
    }
    let dir = session_dir(support_dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let now = now_ms();
    cleanup(&dir, max_sessions, now);
    let token = new_token(now);
    let content = build_m3u(episodes, current_index, current_url, relay_base, &token);
    let path = dir.join(format!("{token}.m3u"));
    fs::write(&path, content.as_bytes()).map_err(|e| e.to_string())?;
    Ok(Some((
        token,
        path.to_string_lossy().to_string(),
        content,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eps() -> Vec<ExternalPlaylistEpisode> {
        vec![
            ExternalPlaylistEpisode { name: "第1集".into(), url: "https://cdn/a1.m3u8".into() },
            ExternalPlaylistEpisode { name: "第2集".into(), url: "https://cdn/a2.m3u8".into() },
            ExternalPlaylistEpisode { name: "第3集".into(), url: "https://cdn/a3.m3u8".into() },
        ]
    }

    #[test]
    fn current_episode_first_and_rotates() {
        assert_eq!(episode_order(3, 1), vec![1, 2, 0]);
        assert_eq!(episode_order(3, 0), vec![0, 1, 2]);
        assert_eq!(episode_order(0, 0), Vec::<usize>::new());
    }

    #[test]
    fn m3u_uses_current_url_and_ext_relay_for_others() {
        let text = build_m3u(&eps(), 1, Some("https://warm/a2.m3u8"), "http://127.0.0.1:9978", "ep1");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "#EXTM3U");
        assert_eq!(lines[1], "#EXTINF:-1,第2集");
        assert_eq!(lines[2], "https://warm/a2.m3u8");
        assert_eq!(lines[3], "#EXTINF:-1,第3集");
        assert_eq!(lines[4], "http://127.0.0.1:9978/ext/ep1/2");
        assert_eq!(lines[5], "#EXTINF:-1,第1集");
        assert_eq!(lines[6], "http://127.0.0.1:9978/ext/ep1/0");
    }

    #[test]
    fn title_sanitizes_newlines_and_empty() {
        assert_eq!(safe_episode_title("A\r\n#EXTINF:999,hack", 4), "A  #EXTINF:999,hack");
        assert_eq!(safe_episode_title("  \n ", 4), "第5集");
    }

    #[test]
    fn refuses_single_episode() {
        let text = build_m3u(&eps()[..1], 0, None, "", "ep1");
        assert_eq!(text, "#EXTM3U\n");
    }

    #[test]
    fn writes_and_prunes_sessions() {
        let dir = std::env::temp_dir().join(format!("misatv_ext_pl_{}", now_ms()));
        let _ = fs::remove_dir_all(&dir);
        for _ in 0..4 {
            let r = write_playlist(&dir, &eps(), 0, None, "", 2).unwrap();
            assert!(r.is_some());
        }
        assert_eq!(cleanup(&session_dir(&dir), 2, now_ms()).len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }
}
