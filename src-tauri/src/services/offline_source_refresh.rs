//! 离线副本来源刷新决策，对齐上游
//! `lib/services/playback/offline_playback_hooks.dart::_refreshSource`。
//!
//! 离线副本原站点地址失效时，绝不能凭下标猜新地址：
//!   - 先核对成员/订阅范围是否变化，变了直接 `needsPermission`；
//!   - 从 `workId` 尾部拆出 `siteKey|vodId`，找不到原站点返回 `sourceUnavailable`；
//!   - 剧集 token 必须是可信的规范身份（SxxExx / 第N集 / DyyyyMMdd / SPn），
//!     否则 `unsupportedToken`；
//!   - 按身份 + 剪辑版本筛选候选，多版本冲突返回 `needsChoice`；
//!   - 返回候选列表供调用方逐个解析播放，找到同一集的可播直链。

use regex::Regex;
use serde_json::{json, Value};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpisodeIdentity {
    pub date_ordinal: String,
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub is_special: bool,
}

impl EpisodeIdentity {
    pub fn trusted(&self) -> bool {
        !self.date_ordinal.is_empty() || self.episode.is_some()
    }
}

fn rx(p: &str) -> Option<Regex> {
    Regex::new(p).ok()
}

/// 解析规范剧集 token（`S01E12` / `第12集` / `D20261218` / `SP1`）。
pub fn parse_episode_token(raw: &str) -> EpisodeIdentity {
    let t = raw.trim();
    let lower = t.to_ascii_lowercase();
    let mut id = EpisodeIdentity::default();
    if let Some(r) = rx(r"^d(\d{8})$") {
        if let Some(c) = r.captures(&lower) {
            id.date_ordinal = c.get(1).unwrap().as_str().to_string();
            return id;
        }
    }
    if let Some(r) = rx(r"(?i)^sp\s*(\d{1,3})$") {
        if let Some(c) = r.captures(t) {
            id.is_special = true;
            id.episode = c.get(1).and_then(|m| m.as_str().parse().ok());
            return id;
        }
    }
    if let Some(r) = rx(r"(?i)^s(\d{1,2})\s*e(\d{1,4})$") {
        if let Some(c) = r.captures(t) {
            id.season = c.get(1).and_then(|m| m.as_str().parse().ok());
            id.episode = c.get(2).and_then(|m| m.as_str().parse().ok());
            return id;
        }
    }
    if let Some(r) = rx(r"^第\s*(\d{1,4})\s*[集话]$") {
        if let Some(c) = r.captures(t) {
            id.episode = c.get(1).and_then(|m| m.as_str().parse().ok());
            return id;
        }
    }
    if let Some(r) = rx(r"^(\d{1,4})$") {
        if let Some(c) = r.captures(t) {
            id.episode = c.get(1).and_then(|m| m.as_str().parse().ok());
        }
    }
    id
}

/// 从集名里解析日期 / 季集 / 特别篇身份（对齐上游 `normalizeEpisodeInfo`）。
pub fn episode_info_of(name: &str) -> EpisodeIdentity {
    let t = name.trim();
    let lower = t.to_ascii_lowercase();
    let mut id = EpisodeIdentity::default();
    if let Some(r) = rx(r"(20\d{2})[-./]?(\d{2})[-./]?(\d{2})") {
        if let Some(c) = r.captures(t) {
            id.date_ordinal = format!(
                "{}{}{}",
                c.get(1).unwrap().as_str(),
                c.get(2).unwrap().as_str(),
                c.get(3).unwrap().as_str()
            );
            return id;
        }
    }
    id.is_special = rx(r"(?i)(^|[^a-z])(sp|special|ova|剧场版|番外)")
        .map(|r| r.is_match(t))
        .unwrap_or(false);
    if let Some(r) = rx(r"(?i)s(\d{1,2})\s*e(\d{1,4})") {
        if let Some(c) = r.captures(&lower) {
            id.season = c.get(1).and_then(|m| m.as_str().parse().ok());
            id.episode = c.get(2).and_then(|m| m.as_str().parse().ok());
            return id;
        }
    }
    if let Some(r) = rx(r"第\s*(\d{1,4})\s*[集话]") {
        if let Some(c) = r.captures(t) {
            id.episode = c.get(1).and_then(|m| m.as_str().parse().ok());
            return id;
        }
    }
    if let Some(r) = rx(r"(?i)(?:^|[^a-z])e(?:p)?(\d{1,4})(?:[^0-9]|$)") {
        if let Some(c) = r.captures(&lower) {
            id.episode = c.get(1).and_then(|m| m.as_str().parse().ok());
            return id;
        }
    }
    id
}

fn identity_matches(want: &EpisodeIdentity, got: &EpisodeIdentity) -> bool {
    if !want.date_ordinal.is_empty() {
        return got.date_ordinal == want.date_ordinal;
    }
    if want.is_special {
        return got.is_special
            && got.episode == want.episode
            && (want.season.is_none() || got.season == want.season);
    }
    !got.is_special
        && got.date_ordinal.is_empty()
        && got.episode == want.episode
        && (want.season.is_none() || got.season == want.season)
}

/// 版本标签（对齐上游 `detectFollowVersionTag`）。
fn version_tag_of(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    for (tag, pat) in [
        ("director", r"(?i)导演剪辑|director'?s?\s*cut"),
        ("extended", r"(?i)加长版|extended"),
        ("remaster", r"(?i)修复版|remaster"),
        ("uncut", r"(?i)未删减|uncut"),
    ] {
        if rx(pat).map(|r| r.is_match(&lower)).unwrap_or(false) {
            return tag.to_string();
        }
    }
    String::new()
}

fn hit(status: &str, message: &str, extra: Value) -> Value {
    let mut out = json!({ "status": status, "message": message });
    if let Some(obj) = out.as_object_mut() {
        if let Some(extra_obj) = extra.as_object() {
            for (k, v) in extra_obj {
                obj.insert(k.clone(), v.clone());
            }
        }
    }
    out
}

/// 命令入口：纯决策，返回 `{ status, message, ... }`。
///
/// 入参：`{ request, activeViewerId, activeProfileId, sites, detail }`。
pub fn plan_refresh(args: &Value) -> Value {
    let req = args.get("request").unwrap_or(args);
    let member_id = req.get("memberId").and_then(Value::as_str).unwrap_or("");
    let subscription_id = req.get("subscriptionId").and_then(Value::as_str).unwrap_or("");
    let active_viewer = args.get("activeViewerId").and_then(Value::as_str).unwrap_or("");
    let active_profile = args.get("activeProfileId").and_then(Value::as_str).unwrap_or("");
    if !member_id.is_empty() && member_id != active_viewer {
        return hit("needsPermission", "成员已变化，拒绝按旧身份刷新", Value::Null);
    }
    if !subscription_id.is_empty()
        && subscription_id != "default"
        && subscription_id != active_profile
    {
        return hit("needsPermission", "订阅范围已变化，拒绝按旧身份刷新", Value::Null);
    }
    let work_id = req.get("workId").and_then(Value::as_str).unwrap_or("");
    let parts: Vec<&str> = work_id.split('|').collect();
    if parts.len() < 2 {
        return hit("unsupportedToken", "作品身份缺失，拒绝猜测来源地址", Value::Null);
    }
    let site_key = parts[parts.len() - 2];
    let vod_id = parts[parts.len() - 1];
    let sites = args.get("sites").and_then(Value::as_array);
    let site_exists = sites.map(|arr| {
        arr.iter().any(|s| s.get("key").and_then(Value::as_str).unwrap_or("") == site_key)
    }).unwrap_or(true);
    if !site_exists {
        return hit("sourceUnavailable", "找不到原站点", json!({ "siteKey": site_key }));
    }
    let token = req.get("episodeToken").and_then(Value::as_str).unwrap_or("");
    let identity = parse_episode_token(token);
    if token.is_empty() || !identity.trusted() {
        return hit("unsupportedToken", "剧集身份不可信，拒绝猜测来源地址", Value::Null);
    }
    let wanted_version = req.get("versionId").and_then(Value::as_str).unwrap_or("").trim().to_string();
    let version_known = !wanted_version.is_empty();

    let detail = args.get("detail");
    let flags: Vec<String> = detail
        .and_then(|d| d.get("flags"))
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let episodes = detail.and_then(|d| d.get("episodes"));
    let Some(ep_arr) = episodes.and_then(Value::as_array) else {
        return hit("needsNetwork", "来源详情不可用", json!({ "siteKey": site_key, "vodId": vod_id }));
    };
    let flag_list = if flags.is_empty() {
        let mut seen = std::collections::BTreeSet::new();
        ep_arr
            .iter()
            .filter_map(|e| e.get("flag").and_then(Value::as_str))
            .filter(|s| seen.insert(s.to_string()))
            .map(|s| s.to_string())
            .collect()
    } else {
        flags
    };
    let mut candidates = Vec::new();
    let mut version_tags = std::collections::BTreeSet::new();
    for flag in &flag_list {
        for ep in ep_arr.iter().filter(|e| {
            e.get("flag").and_then(Value::as_str).unwrap_or("") == flag.as_str()
        }) {
            let name = ep.get("name").and_then(Value::as_str).unwrap_or("");
            let url = ep.get("url").and_then(Value::as_str).unwrap_or("");
            if url.is_empty() || !identity_matches(&identity, &episode_info_of(name)) {
                continue;
            }
            let tag = version_tag_of(name);
            if version_known {
                if tag != wanted_version
                    && !(wanted_version == "standard" && tag.is_empty())
                {
                    continue;
                }
            } else if !tag.is_empty() {
                version_tags.insert(tag.clone());
            }
            candidates.push(json!({
                "flag": flag,
                "name": name,
                "url": url,
                "versionTag": tag,
            }));
        }
    }
    let base = json!({
        "siteKey": site_key,
        "vodId": vod_id,
        "token": token,
        "versionId": wanted_version,
    });
    if candidates.is_empty() {
        let msg = if version_known {
            "来源中已找不到指定版本"
        } else {
            "来源中已找不到原剧集"
        };
        return hit("sourceChanged", msg, base);
    }
    if !version_known && version_tags.len() > 1 {
        return hit("needsChoice", "来源中存在多个剪辑版本，无法确认原资源", base);
    }
    let mut ok = hit("ok", "", base);
    ok["candidates"] = json!(candidates);
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_args() -> Value {
        json!({
            "activeViewerId": "u1",
            "activeProfileId": "p1",
            "request": {
                "memberId": "u1",
                "subscriptionId": "default",
                "workId": "work|siteA|vod123",
                "episodeToken": "S01E03",
                "versionId": ""
            },
            "sites": [{"key": "siteA", "name": "A"}],
            "detail": {
                "flags": ["line1"],
                "episodes": [
                    {"flag": "line1", "name": "第2集", "url": "u2"},
                    {"flag": "line1", "name": "S01E03 第3集", "url": "u3"}
                ]
            }
        })
    }

    #[test]
    fn refresh_matches_identity_not_index() {
        let r = plan_refresh(&base_args());
        assert_eq!(r["status"], "ok");
        assert_eq!(r["candidates"].as_array().unwrap().len(), 1);
        assert_eq!(r["candidates"][0]["url"], "u3");
    }

    #[test]
    fn member_change_denied() {
        let mut a = base_args();
        a["request"]["memberId"] = json!("u2");
        assert_eq!(plan_refresh(&a)["status"], "needsPermission");
    }

    #[test]
    fn multiple_versions_need_choice() {
        let mut a = base_args();
        a["detail"]["episodes"] = json!([
            {"flag": "line1", "name": "S01E03 第3集 未删减", "url": "u1"},
            {"flag": "line1", "name": "S01E03 第3集 导演剪辑", "url": "u2"}
        ]);
        assert_eq!(plan_refresh(&a)["status"], "needsChoice");
        a["request"]["versionId"] = json!("director");
        let r = plan_refresh(&a);
        assert_eq!(r["status"], "ok");
        assert_eq!(r["candidates"][0]["url"], "u2");
    }

    #[test]
    fn untrusted_token_rejected() {
        let mut a = base_args();
        a["request"]["episodeToken"] = json!("whatever");
        assert_eq!(plan_refresh(&a)["status"], "unsupportedToken");
    }
}
