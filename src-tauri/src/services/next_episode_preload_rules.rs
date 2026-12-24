//! 下一集预热就绪令牌与 no-store 门禁（对齐上游 `player/next_episode_preload.dart` 1.7.3+22 改动）。
//!
//! - `Cache-Control: no-store` 时禁止落盘（`allowDisk = false`）；
//! - 就绪项按 `(workId, episodeToken, rawUrl, owner)` 四元组隔离，不按裸 URL 在成员间复用；
//! - 只有预热 URL 与当前源地址一致且中继缓存开启时才直接 `cachedDirect`，否则附加一次性
//!   `warm` 令牌并保留原地址作为回退。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn allow_disk_from_headers(headers: &Value) -> bool {
    let mut allow = true;
    if let Some(obj) = headers.as_object() {
        for (k, v) in obj {
            if k.eq_ignore_ascii_case("cache-control") {
                let val = v.as_str().unwrap_or("").to_lowercase();
                if val.contains("no-store") {
                    allow = false;
                }
            }
        }
    }
    allow
}

pub fn ready_key(work_id: &str, episode_token: &str, raw_url: &str, owner: &str) -> String {
    format!("{}|{}|{}|{}", work_id, episode_token, raw_url, owner)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "allowDisk" => json!({ "allowDisk": allow_disk_from_headers(q.get("headers").unwrap_or(&Value::Null)) }),
        "readyKey" => json!({ "key": ready_key(
            s(q, "workId"), s(q, "episodeToken"), s(q, "rawUrl"), s(q, "owner")) }),
        "resolveAttach" => {
            let ready = q.get("ready").unwrap_or(&Value::Null);
            let raw_url = s(q, "rawUrl");
            let relay_base = s(q, "relayBase");
            let caching = q.get("caching").and_then(Value::as_bool).unwrap_or(false);
            let expected_key = ready_key(
                s(q, "workId"), s(q, "episodeToken"), raw_url, s(q, "owner"));
            let key_ok = s(ready, "key") == expected_key;
            let ready_url = s(ready, "url");
            let playlist = ready.get("playlist").and_then(Value::as_str).unwrap_or("");
            let cached_direct = key_ok && playlist.is_empty() && caching
                && ready_url == raw_url
                && relay_base == raw_url;
            let usable = key_ok;
            if !usable {
                return json!({ "usable": false, "cacheDirect": false, "attach": "", "fallback": "" });
            }
            let attach = if s(ready, "token").is_empty() {
                ready_url.to_string()
            } else {
                format!("{ready_url}&warm={}", s(ready, "token"))
            };
            json!({
                "usable": true,
                "cacheDirect": cached_direct,
                "attach": if cached_direct { raw_url.to_string() } else { attach },
                "fallback": if cached_direct { raw_url.to_string() } else { ready_url.to_string() },
            })
        }
        _ => json!({ "error": "unknown next_episode_preload_rules action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_store_disables_disk_only() {
        assert_eq!(allow_disk_from_headers(&json!({"Cache-Control": "public, no-store"})), false);
        assert_eq!(allow_disk_from_headers(&json!({"cache-control": "max-age=60"})), true);
    }

    #[test]
    fn ready_key_is_owner_scoped_and_attach_respects_cached_direct() {
        let key = ready_key("w", "S1E2", "https://a/1.m3u8", "member");
        assert!(key.contains("member"));
        assert_ne!(key, ready_key("w", "S1E2", "https://a/1.m3u8", "other"));
        let ready = json!({ "key": key, "url": "https://a/1.m3u8", "token": "t1" });
        let r = handle(&json!({
            "action": "resolveAttach", "ready": ready, "rawUrl": "https://a/1.m3u8",
            "relayBase": "https://a/1.m3u8", "caching": true,
            "workId": "w", "episodeToken": "S1E2", "owner": "member"
        }));
        assert_eq!(r["cacheDirect"], true);
        assert_eq!(r["attach"], "https://a/1.m3u8");
        let ready = json!({ "key": key, "url": "https://relay/play?id=2", "token": "t1" });
        let r = handle(&json!({
            "action": "resolveAttach", "ready": ready, "rawUrl": "https://a/1.m3u8",
            "relayBase": "https://a/1.m3u8", "caching": true,
            "workId": "w", "episodeToken": "S1E2", "owner": "member"
        }));
        assert_eq!(r["attach"], "https://relay/play?id=2&warm=t1");
        assert_eq!(r["fallback"], "https://relay/play?id=2");
    }
}
