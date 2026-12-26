//! 多端同步数据包（对齐上游 `services/sync/sync_bundle.dart` + `history_sync.dart`）。
//!
//! 把「历史 / 收藏 / 片头片尾」打包成一份可经 WebDAV 传输的 JSON：
//! · 历史沿用版本 + 墓碑模型（`<16位毫秒>|<eventId>` 字典序比较），删除与清空不会被旧数据复活；
//! · 收藏 / 片头片尾按各自的更新时间取新（last-write-wins）。
//! 构建与合并都是纯函数，便于单测。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{AppState, FavoriteItem, HistoryItem, SiteConfig, SkipSegment};

/// 历史版本号：`<16 位零填充毫秒>|<eventId>`，字符串字典序 == 时间先后序。
pub fn version_of(updated_at: i64, event_id: &str) -> String {
    format!("{:016}|{}", updated_at.max(0), event_id)
}

/// 取版本号里的时间戳（毫秒）；解析失败返回 0。
fn updated_at_of(version: &str) -> i64 {
    let head = version.split('|').next().unwrap_or("");
    head.trim().parse().unwrap_or(0)
}

/// 一份跨设备同步包（对齐上游 SyncBundle.schemaVersion=2）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncBundle {
    #[serde(default = "default_schema_version")]
    pub schema_version: i32,
    #[serde(default)]
    pub exported_at: i64,
    #[serde(default)]
    pub device_name: String,
    #[serde(default)]
    pub history: HistorySnapshot,
    #[serde(default)]
    pub favorites: Vec<FavoriteItem>,
    #[serde(default)]
    pub skips: std::collections::HashMap<String, SkipSegment>,
    /// 订阅「链接 → 名称」映射（只同步名称，不同步订阅内容）。
    #[serde(default)]
    pub profile_names: std::collections::HashMap<String, ProfileNameRecord>,
}

fn default_schema_version() -> i32 {
    2
}

/// 历史快照：正文 + 每条目版本 + 删除墓碑 + 清空墓碑。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySnapshot {
    #[serde(default)]
    pub items: Vec<HistoryItem>,
    #[serde(default)]
    pub item_versions: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub deleted_versions: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub clear_version: String,
}

/// 订阅名称记录（对齐上游 ProfileNameRecord）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileNameRecord {
    pub url: String,
    pub name: String,
    pub updated_at: i64,
}

/// 合并报告（对齐上游 SyncMergeReport）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncMergeReport {
    #[serde(default)]
    pub history_accepted: i64,
    #[serde(default)]
    pub favorites_changed: i64,
    #[serde(default)]
    pub skips_changed: i64,
    #[serde(default)]
    pub profile_names_changed: i64,
    #[serde(default)]
    pub remote_device: String,
    #[serde(default)]
    pub pushed: bool,
}

impl SyncMergeReport {
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.history_accepted > 0 {
            parts.push(format!("历史 {} 条", self.history_accepted));
        }
        if self.favorites_changed > 0 {
            parts.push(format!("收藏 {} 条", self.favorites_changed));
        }
        if self.skips_changed > 0 {
            parts.push(format!("片头片尾 {} 条", self.skips_changed));
        }
        if self.profile_names_changed > 0 {
            parts.push(format!("订阅名称 {} 条", self.profile_names_changed));
        }
        if parts.is_empty() {
            "本机数据已是最新，无需合并".to_string()
        } else {
            format!("已合并 {}", parts.join("、"))
        }
    }
}

/// 历史条目稳定 key：对齐上游 `sourceKey|vodId`。桌面端没有 sourceKey，用站点名 + id。
pub fn history_key(item: &HistoryItem) -> String {
    if item.id.is_empty() {
        return String::new();
    }
    item.id.clone()
}

/// 收藏条目稳定 key：对齐上游 FavoriteItem.key。桌面端用 id。
fn favorite_key(item: &FavoriteItem) -> String {
    item.id.clone()
}

/// 归一化订阅地址作为跨端名称同步键（对齐上游 `normalizeProfileUrlKey`）。
///
/// 规则刻意保守（宁可不匹配，也不要错配）：scheme 与 host 转小写、去掉默认端口
/// 与 fragment；原样保留 userinfo、path（含大小写与百分号编码）与 query（token 有意义）。
/// 解析不出 `scheme://authority` 时返回 trim 后的原文，不猜。
pub fn normalize_profile_url_key(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return String::new();
    }
    let without_fragment = text.split('#').next().unwrap_or(text);
    let Some((scheme, rest)) = without_fragment.split_once("://") else {
        return text.to_string();
    };
    if scheme.is_empty() || !scheme.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '.' || c == '-') {
        return text.to_string();
    }
    let scheme = scheme.to_ascii_lowercase();
    let (authority, path_and_query) = match rest.find('/') {
        Some(pos) => (&rest[..pos], &rest[pos..]),
        None => (rest, ""),
    };
    let (user_info, host_port) = match authority.rfind('@') {
        Some(pos) => (&authority[..=pos], &authority[pos + 1..]),
        None => ("", authority),
    };
    if host_port.is_empty() {
        return text.to_string();
    }
    let (host, port) = if host_port.starts_with('[') {
        // IPv6 字面量不做拆分，整体小写即可。
        (host_port.to_ascii_lowercase(), String::new())
    } else {
        match host_port.rfind(':') {
            Some(pos) if host_port[pos + 1..].chars().all(|c| c.is_ascii_digit()) => {
                (host_port[..pos].to_ascii_lowercase(), host_port[pos + 1..].to_string())
            }
            _ => (host_port.to_ascii_lowercase(), String::new()),
        }
    };
    let default_port = (scheme == "http" && port == "80") || (scheme == "https" && port == "443");
    let port_part = if default_port || port.is_empty() {
        String::new()
    } else {
        format!(":{port}")
    };
    format!("{scheme}://{user_info}{host}{port_part}{path_and_query}")
}

/// 从本机站点派生要推送的「订阅链接 → 自定义名称」映射。
/// 只收用户显式命名过（`name_updated_at` 有值）且名称非空的档案；自动生成的名字不推。
pub fn profile_name_records_of(
    sites: &[SiteConfig],
) -> std::collections::HashMap<String, ProfileNameRecord> {
    let mut out: std::collections::HashMap<String, ProfileNameRecord> =
        std::collections::HashMap::new();
    for site in sites {
        let Some(updated_at) = site.name_updated_at else {
            continue;
        };
        let name = site.name.trim();
        if site.api.trim().is_empty() || name.is_empty() {
            continue;
        }
        let key = normalize_profile_url_key(&site.api);
        if key.is_empty() {
            continue;
        }
        let better = out
            .get(&key)
            .map(|cur| updated_at > cur.updated_at)
            .unwrap_or(true);
        if better {
            out.insert(
                key.clone(),
                ProfileNameRecord {
                    url: key,
                    name: name.to_string(),
                    updated_at,
                },
            );
        }
    }
    out
}

/// 把远端映射按 last-write-wins 套到本机档案上，**不创建任何新档案**。
/// 采纳时同步写入 `name_updated_at`，保证两端推回再 apply 幂等收敛。
pub fn apply_profile_names(
    sites: &mut [SiteConfig],
    incoming: &std::collections::HashMap<String, ProfileNameRecord>,
) -> i64 {
    let mut renamed = 0i64;
    for site in sites.iter_mut() {
        let key = normalize_profile_url_key(&site.api);
        let rec = if key.is_empty() {
            None
        } else {
            incoming.get(&key)
        };
        let Some(rec) = rec else {
            continue;
        };
        if rec.updated_at <= 0 || rec.name.trim().is_empty() {
            continue;
        }
        if rec.updated_at <= site.name_updated_at.unwrap_or(0) {
            continue;
        }
        if site.name != rec.name {
            site.name = rec.name.clone();
            renamed += 1;
        }
        site.name_updated_at = Some(rec.updated_at);
    }
    renamed
}

/// 从当前 AppState 构建同步包（对齐上游 buildSyncBundle）。
pub fn build_bundle(state: &AppState, device_name: &str, now: i64) -> SyncBundle {
    let mut history_items = Vec::new();
    let mut item_versions = std::collections::HashMap::new();
    for item in &state.history {
        let key = history_key(item);
        if key.is_empty() {
            continue;
        }
        history_items.push(item.clone());
        // eventId 用 `local:<key>`：同一台机器重复构建得到同一版本号，天然幂等。
        item_versions.insert(key.clone(), version_of(item.updated_at, &format!("local:{}", key)));
    }
    // 订阅链接 → 名称：只推用户显式命名过的档案，按归一化链接作键（对齐上游 profile_name_sync）。
    let profile_names = profile_name_records_of(&state.site_configs);
    SyncBundle {
        schema_version: 2,
        exported_at: now,
        device_name: device_name.to_string(),
        history: HistorySnapshot {
            items: history_items,
            item_versions,
            deleted_versions: state.history_deleted_versions.clone(),
            clear_version: state.history_clear_version.clone(),
        },
        favorites: state.favorites.clone(),
        skips: state.skip_segments.clone(),
        profile_names,
    }
}

/// 把远端同步包合并进本地 state（对齐上游 applySyncBundle）。
/// 返回合并报告；调用方负责落盘。
pub fn apply_bundle(state: &mut AppState, bundle: &SyncBundle) -> SyncMergeReport {
    let mut report = SyncMergeReport {
        remote_device: bundle.device_name.clone(),
        ..Default::default()
    };

    // ---- 历史：条目级 LWW + 墓碑 + 清空墓碑 ----
    report.history_accepted = merge_history(state, &bundle.history);

    // ---- 收藏：同 key 按 updatedAt 取新 ----
    let mut fav_map: std::collections::HashMap<String, FavoriteItem> =
        std::collections::HashMap::new();
    for item in &state.favorites {
        let key = favorite_key(item);
        if !key.is_empty() {
            fav_map.insert(key, item.clone());
        }
    }
    for incoming in &bundle.favorites {
        let key = favorite_key(incoming);
        if key.is_empty() {
            continue;
        }
        let take = match fav_map.get(&key) {
            None => true,
            Some(cur) => incoming.updated_at > cur.updated_at,
        };
        if take {
            fav_map.insert(key, incoming.clone());
            report.favorites_changed += 1;
        }
    }
    if report.favorites_changed > 0 {
        let mut merged: Vec<FavoriteItem> = fav_map.into_values().collect();
        merged.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        state.favorites = merged;
    }

    // ---- 片头片尾：同键按写入时间 at 取新 ----
    for (key, incoming) in &bundle.skips {
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let take = match state.skip_segments.get(key) {
            None => true,
            Some(cur) => incoming.at > cur.at,
        };
        if take {
            state.skip_segments.insert(key.to_string(), incoming.clone());
            report.skips_changed += 1;
        }
    }

    // ---- 订阅名称：只改名、按归一化链接匹配 + last-write-wins，不重新拉取订阅内容 ----
    report.profile_names_changed += apply_profile_names(
        &mut state.site_configs,
        &bundle.profile_names,
    );
    if report.profile_names_changed > 0 {
        state.sites = state.site_configs.iter().map(|s| s.name.clone()).collect();
    }

    report
}

/// 历史合并：版本大的赢；删除墓碑 ≥ upsert 版本时丢弃；清空墓碑压制更早事件。
/// 桌面端按成员隔离，墓碑/清空版本号里带成员后缀，合并时仅压制对应成员条目。
fn merge_history(state: &mut AppState, incoming: &HistorySnapshot) -> i64 {
    let clear = state.history_clear_version.clone();
    let incoming_clear = incoming.clear_version.clone();

    // 清空墓碑：取版本更大的一方。
    if !incoming_clear.is_empty()
        && (clear.is_empty() || incoming_clear.as_str() > clear.as_str())
    {
        state.history_clear_version = incoming_clear.clone();
    }
    let effective_clear = state.history_clear_version.clone();

    // 墓碑表合并：同 key 取版本更大者。
    for (key, ver) in &incoming.deleted_versions {
        if key.is_empty() || ver.is_empty() {
            continue;
        }
        let take = match state.history_deleted_versions.get(key) {
            None => true,
            Some(cur) => ver.as_str() > cur.as_str(),
        };
        if take {
            state.history_deleted_versions.insert(key.clone(), ver.clone());
        }
    }

    // 当前 history → map(key -> (item, version))
    let mut items: std::collections::HashMap<String, HistoryItem> =
        std::collections::HashMap::new();
    let mut versions: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for item in &state.history {
        let key = history_key(item);
        if key.is_empty() {
            continue;
        }
        items.insert(key.clone(), item.clone());
        versions.insert(key.clone(), version_of(item.updated_at, &format!("local:{}", key)));
    }

    // 远端 items + 版本，按版本升序应用，保证「旧后到 / 旧先到」结果一致。
    let mut events: Vec<(String, HistoryItem)> = Vec::new();
    for item in &incoming.items {
        let key = history_key(item);
        if key.is_empty() {
            continue;
        }
        let ver = incoming
            .item_versions
            .get(&key)
            .cloned()
            .unwrap_or_else(|| version_of(item.updated_at, &format!("remote:{}", key)));
        events.push((ver, item.clone()));
    }
    events.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));

    let mut accepted = 0i64;
    for (ver, item) in events {
        // 清空墓碑压制：事件的成员与清空墓碑一致且版本更早则丢弃。
        if !effective_clear.is_empty() && ver.as_str() <= effective_clear.as_str() {
            // clear 版本里带 `:clear:<member>`，只有同成员才压制。
            let member = item.member_id.trim();
            let m = if member.is_empty() { "viewer-default" } else { member };
            if effective_clear.ends_with(&format!(":clear:{}", m)) {
                continue;
            }
        }
        let key = history_key(&item);
        // 删除墓碑：墓碑版本 ≥ 本次 upsert 版本 → 是删除前的旧状态，丢弃。
        if let Some(tomb) = state.history_deleted_versions.get(&key) {
            if ver.as_str() <= tomb.as_str() {
                continue;
            }
        }
        // 条目级 LWW。
        let take = match versions.get(&key) {
            None => true,
            Some(cur) => ver.as_str() > cur.as_str(),
        };
        if take {
            items.insert(key.clone(), item);
            versions.insert(key, ver);
            accepted += 1;
        }
    }

    if accepted > 0 {
        let mut merged: Vec<HistoryItem> = items.into_values().collect();
        merged.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        state.history = merged;
    }
    accepted
}

/// 从 JSON 解析同步包（远端文件可能损坏，返回 Result）。
pub fn parse_bundle(text: &str) -> Result<SyncBundle, String> {
    let value: Value = serde_json::from_str(text.trim())
        .map_err(|e| format!("远端同步文件不是合法 JSON: {e}"))?;
    if !value.is_object() {
        return Err("远端同步文件不是 JSON 对象".into());
    }
    serde_json::from_value(value).map_err(|e| format!("远端同步文件结构无效: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, updated: i64) -> HistoryItem {
        HistoryItem {
            id: id.into(),
            title: id.into(),
            cover: None,
            progress: 0.0,
            member_id: String::new(),
            updated_at: updated,
            source_key: String::new(),
            source_name: String::new(),
            vod_id: String::new(),
            detail_request_id: String::new(),
            detail_lookup_id: String::new(),
            flag: String::new(),
            episode_name: String::new(),
            episode_index: 0,
            url: String::new(),
            raw_url: String::new(),
            headers: String::new(),
            duration_ms: 0,
            position_ms: 0,
            remarks: String::new(),
        }
    }

    fn fav(id: &str, updated: i64) -> FavoriteItem {
        FavoriteItem {
            id: id.into(),
            title: id.into(),
            cover: None,
            member_id: String::new(),
            created_at: updated,
            updated_at: updated,
            source_key: String::new(),
            vod_id: String::new(),
            remarks: String::new(),
            display_title: String::new(),
            note: String::new(),
            update_signature: String::new(),
            has_update: false,
            update_note: String::new(),
        }
    }

    #[test]
    fn version_is_lexicographically_ordered() {
        let a = version_of(100, "dev:1");
        let b = version_of(101, "dev:1");
        assert!(a.as_str() < b.as_str());
        assert_eq!(updated_at_of(&a), 100);
    }

    #[test]
    fn history_lww_takes_newer() {
        let mut state = AppState::default();
        state.history = vec![item("h1", 100)];
        let mut incoming = HistorySnapshot::default();
        incoming.items = vec![item("h1", 200)];
        incoming.item_versions.insert(
            "h1".into(),
            version_of(200, "remote:h1"),
        );
        let bundle = SyncBundle {
            schema_version: 2,
            exported_at: 0,
            device_name: "B".into(),
            history: incoming,
            favorites: vec![],
            skips: Default::default(),
            profile_names: Default::default(),
        };
        let report = apply_bundle(&mut state, &bundle);
        assert_eq!(report.history_accepted, 1);
        assert_eq!(state.history.len(), 1);
        assert_eq!(state.history[0].updated_at, 200);
    }

    #[test]
    fn history_tombstone_prevents_resurrection() {
        let mut state = AppState::default();
        state.history = vec![];
        state.history_deleted_versions.insert(
            "h1".into(),
            version_of(300, "dev:del"),
        );
        let mut incoming = HistorySnapshot::default();
        incoming.items = vec![item("h1", 200)]; // 删除之前的旧状态
        incoming.item_versions.insert("h1".into(), version_of(200, "remote:h1"));
        let bundle = SyncBundle {
            schema_version: 2,
            exported_at: 0,
            device_name: "B".into(),
            history: incoming,
            favorites: vec![],
            skips: Default::default(),
            profile_names: Default::default(),
        };
        let report = apply_bundle(&mut state, &bundle);
        assert_eq!(report.history_accepted, 0);
        assert!(state.history.is_empty(), "删除墓碑应阻止旧 upsert 复活");
    }

    #[test]
    fn favorites_lww_takes_newer() {
        let mut state = AppState::default();
        state.favorites = vec![fav("f1", 100)];
        let bundle = SyncBundle {
            schema_version: 2,
            exported_at: 0,
            device_name: "B".into(),
            history: Default::default(),
            favorites: vec![fav("f1", 200)],
            skips: Default::default(),
            profile_names: Default::default(),
        };
        let report = apply_bundle(&mut state, &bundle);
        assert_eq!(report.favorites_changed, 1);
        assert_eq!(state.favorites[0].updated_at, 200);
    }

    #[test]
    fn skips_lww_takes_newer() {
        let mut state = AppState::default();
        state.skip_segments.insert(
            "r|e".into(),
            SkipSegment {
                intro: 10,
                outro: 0,
                at: 100,
                from: String::new(),
            },
        );
        let mut skips = std::collections::HashMap::new();
        skips.insert(
            "r|e".to_string(),
            SkipSegment {
                intro: 20,
                outro: 5,
                at: 200,
                from: String::new(),
            },
        );
        let bundle = SyncBundle {
            schema_version: 2,
            exported_at: 0,
            device_name: "B".into(),
            history: Default::default(),
            favorites: vec![],
            skips,
            profile_names: Default::default(),
        };
        let report = apply_bundle(&mut state, &bundle);
        assert_eq!(report.skips_changed, 1);
        assert_eq!(state.skip_segments["r|e"].intro, 20);
    }

    #[test]
    fn build_bundle_is_idempotent() {
        let mut state = AppState::default();
        state.history = vec![item("h1", 100)];
        let a = build_bundle(&state, "A", 1000);
        let b = build_bundle(&state, "A", 1000);
        assert_eq!(a.history.item_versions, b.history.item_versions);
    }

    #[test]
    fn normalize_profile_url_key_is_conservative() {
        assert_eq!(
            normalize_profile_url_key("HTTPS://EXAMPLE.COM:443/a/Sub.json?token=AbC%2B1#frag"),
            "https://example.com/a/Sub.json?token=AbC%2B1"
        );
        assert_eq!(
            normalize_profile_url_key("http://u:p@Host.COM:80/x?k=1"),
            "http://u:p@host.com/x?k=1"
        );
        assert_eq!(normalize_profile_url_key("not a url"), "not a url");
        assert_eq!(normalize_profile_url_key(""), "");
    }

    #[test]
    fn profile_names_lww_and_normalized_match() {
        let mut state = AppState::default();
        state.site_configs.push(SiteConfig {
            key: "s1".into(),
            name: "新名字".into(),
            api: "https://Example.COM:443/sub.json?token=1".into(),
            searchable: true,
            enabled: true,
            filterable: false,
            site_type: 0,
            ext: String::new(),
            indexs: false,
            click: String::new(),
            play_url: String::new(),
            jar: String::new(),
            timeout: 0,
            style: String::new(),
            name_updated_at: Some(2000),
            home_page: String::new(),
        });
        let mut incoming = std::collections::HashMap::new();
        incoming.insert(
            "https://example.com/sub.json?token=1".into(),
            ProfileNameRecord {
                url: "https://example.com/sub.json?token=1".into(),
                name: "旧名字".into(),
                updated_at: 1000,
            },
        );
        let mut bundle = build_bundle(&state, "A", 3000);
        // 旧同步包不能覆盖较新的本地命名。
        bundle.profile_names = incoming;
        let report = apply_bundle(&mut state, &bundle);
        assert_eq!(report.profile_names_changed, 0);
        assert_eq!(state.site_configs[0].name, "新名字");

        // 归一化键一致时新名字可以采纳，且不创建任何新档案。
        let mut newer = std::collections::HashMap::new();
        newer.insert(
            "https://example.com/sub.json?token=1".into(),
            ProfileNameRecord {
                url: "https://example.com/sub.json?token=1".into(),
                name: "最新名字".into(),
                updated_at: 4000,
            },
        );
        bundle.profile_names = newer;
        let report = apply_bundle(&mut state, &bundle);
        assert_eq!(report.profile_names_changed, 1);
        assert_eq!(state.site_configs.len(), 1);
        assert_eq!(state.site_configs[0].name, "最新名字");
        assert_eq!(state.site_configs[0].name_updated_at, Some(4000));
        // 构建同步包时只推显式命名过的档案。
        let rebuilt = build_bundle(&state, "A", 5000);
        assert_eq!(rebuilt.profile_names.len(), 1);
    }
}
