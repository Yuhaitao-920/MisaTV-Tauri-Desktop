//! 下载任务稳定身份、旧记录迁移与可见性（对齐上游 `lib/services/download/download_identity.dart`）。
//!
//! - 影片身份不使用路径、标题、临时 URL 或显示顺序；
//! - 订阅作品身份为 `sourceKey|vodId`，剧集用可信 token，禁止 `IDX` 下标；
//! - 旧记录迁移幂等、不新增/删除记录、不触碰文件；
//! - 无可靠归属的旧任务单独归类，绝不直接分配给当前成员（尤其儿童）。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

use super::follow_catalog::parse_follow_episode_token;

static LEGACY_SEASON_HYPHEN: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^S(\d+)-E(\d+)$").unwrap());

pub const K_MOVIE_EPISODE_TOKEN: &str = "S-E1";

pub fn is_trusted_episode_token(token: &str) -> bool {
    let value = token.trim();
    if value.is_empty() || value.starts_with("IDX") {
        return false;
    }
    let parsed = parse_follow_episode_token(value);
    if parsed["trusted"].as_bool().unwrap_or(false) {
        return true;
    }
    LEGACY_SEASON_HYPHEN.is_match(value)
}

pub fn canonical_episode_token(raw: &str) -> String {
    let value = raw.trim();
    if let Some(caps) = LEGACY_SEASON_HYPHEN.captures(value) {
        return format!("S{}E{}", &caps[1], &caps[2]);
    }
    let parsed = parse_follow_episode_token(value);
    if !parsed["trusted"].as_bool().unwrap_or(false) {
        return value.to_string();
    }
    let season = parsed["season"].as_i64();
    let episode = parsed["episode"].as_i64();
    if parsed["isSpecial"].as_bool().unwrap_or(false) {
        let ep = episode.unwrap_or(0);
        return match season {
            Some(s) => format!("SP{ep}:{s}"),
            None => format!("SP{ep}:-"),
        };
    }
    if let Some(date) = parsed["dateOrdinal"].as_i64() {
        return format!("D{date}");
    }
    match (season, episode) {
        (Some(s), Some(e)) => format!("S{s}E{e}"),
        (None, Some(e)) => format!("S-E{e}"),
        _ => value.to_string(),
    }
}

/// 校验新下载任务的稳定身份；返回 `Ok(())` 或中文原因。
pub fn validate_request_identity(q: &Value) -> Result<(), String> {
    let member_id = q.get("memberId").and_then(Value::as_str).unwrap_or("").trim();
    if member_id.is_empty() {
        return Err("缺少发起成员".into());
    }
    let scope_kind = q.get("scopeKind").and_then(Value::as_str).unwrap_or("").trim();
    if !matches!(scope_kind, "subscription" | "mediaLibrary" | "mediaServer") {
        return Err("来源范围不合法".into());
    }
    if scope_kind == "subscription"
        && q.get("subscriptionId").and_then(Value::as_str).unwrap_or("").trim().is_empty()
    {
        return Err("订阅任务缺少订阅标识".into());
    }
    if matches!(scope_kind, "mediaLibrary" | "mediaServer")
        && q.get("mediaScopeId").and_then(Value::as_str).unwrap_or("").trim().is_empty()
    {
        return Err("媒体库/服务器任务缺少范围标识".into());
    }
    let work = q.get("workId").and_then(Value::as_str).unwrap_or("").trim();
    if work.is_empty() {
        return Err("缺少稳定作品身份".into());
    }
    if scope_kind == "subscription" && !work.contains('|') {
        return Err("订阅作品身份应为 sourceKey|vodId".into());
    }
    let token = q.get("episodeToken").and_then(Value::as_str).unwrap_or("");
    if !is_trusted_episode_token(token) {
        return Err("剧集身份不可信（不能使用下标或标题）".into());
    }
    Ok(())
}

/// 旧记录迁移（幂等）：只补齐 `schemaVersion` 与规范 token，不改 id、不删文件。
pub fn migrate_legacy_records(records: &[Value]) -> Value {
    let mut migrated = 0usize;
    let mut token_migrated = 0usize;
    let mut out = Vec::with_capacity(records.len());
    for rec in records {
        let mut r = rec.clone();
        let raw_token = r.get("episodeToken").and_then(Value::as_str).unwrap_or("").trim().to_string();
        if !raw_token.is_empty() && is_trusted_episode_token(&raw_token) {
            let canonical = canonical_episode_token(&raw_token);
            if !canonical.is_empty() && canonical != raw_token {
                r["episodeToken"] = json!(canonical);
                token_migrated += 1;
            }
        }
        let schema = r.get("schemaVersion").and_then(Value::as_i64).unwrap_or(0);
        if schema >= 2 {
            out.push(r);
            continue;
        }
        r["schemaVersion"] = json!(2);
        let member_id = r.get("memberId").and_then(Value::as_str).unwrap_or("").trim();
        let ownership = r.get("ownership").and_then(Value::as_str).unwrap_or("").to_string();
        if member_id.is_empty() {
            r["ownership"] = json!("legacyUnowned");
        } else if ownership == "legacyUnowned" {
            r["ownership"] = json!("member");
        }
        let resource_kind = r.get("resourceKind").and_then(Value::as_str).unwrap_or("").to_string();
        if resource_kind == "legacyUnknown" || resource_kind.is_empty() {
            r["retained"] = json!(false);
        }
        r["persistSource"] = json!(true);
        migrated += 1;
        out.push(r);
    }
    let unowned = out
        .iter()
        .filter(|r| r.get("ownership").and_then(Value::as_str) == Some("legacyUnowned"))
        .count();
    json!({
        "records": out,
        "migratedCount": migrated,
        "tokenMigratedCount": token_migrated,
        "unownedCount": unowned,
        "changed": migrated > 0 || token_migrated > 0,
    })
}

/// 当前成员可见的下载记录；儿童永远看不到未归属旧任务或其他成员的任务。
pub fn visible_records(records: &[Value], member_id: &str, is_child: bool, allow_unowned: bool) -> Value {
    let mut owned = Vec::new();
    let mut legacy_unowned = Vec::new();
    for rec in records {
        let ownership = rec.get("ownership").and_then(Value::as_str).unwrap_or("");
        let rec_member = rec.get("memberId").and_then(Value::as_str).unwrap_or("");
        if ownership == "member" && rec_member == member_id {
            owned.push(rec.clone());
        } else if ownership == "legacyUnowned" && !is_child && allow_unowned {
            legacy_unowned.push(rec.clone());
        }
    }
    json!({ "owned": owned, "legacyUnowned": legacy_unowned })
}

pub fn record_visible_to_member(
    record: &Value,
    active_member_id: &str,
    is_child: bool,
    allow_unowned: bool,
) -> bool {
    let ownership = record.get("ownership").and_then(Value::as_str).unwrap_or("");
    if ownership == "member" {
        record.get("memberId").and_then(Value::as_str).unwrap_or("") == active_member_id
    } else {
        !is_child && allow_unowned
    }
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "isTrustedToken" => json!(is_trusted_episode_token(
            q.get("token").and_then(Value::as_str).unwrap_or("")
        )),
        "canonicalToken" => json!(canonical_episode_token(
            q.get("token").and_then(Value::as_str).unwrap_or("")
        )),
        "validateIdentity" => match validate_request_identity(q) {
            Ok(()) => json!({ "ok": true, "reason": "" }),
            Err(reason) => json!({ "ok": false, "reason": reason }),
        },
        "migrateLegacy" => {
            let empty = Vec::new();
            let records = q.get("records").and_then(Value::as_array).unwrap_or(&empty);
            migrate_legacy_records(records)
        }
        "visibleRecords" => {
            let empty = Vec::new();
            let records = q.get("records").and_then(Value::as_array).unwrap_or(&empty);
            visible_records(
                records,
                q.get("memberId").and_then(Value::as_str).unwrap_or(""),
                q.get("isChild").and_then(Value::as_bool).unwrap_or(false),
                q.get("allowUnowned").and_then(Value::as_bool).unwrap_or(false),
            )
        }
        "recordVisibleToMember" => {
            let empty = Value::Null;
            let record = q.get("record").unwrap_or(&empty);
            json!(record_visible_to_member(
                record,
                q.get("activeMemberId").and_then(Value::as_str).unwrap_or(""),
                q.get("isChild").and_then(Value::as_bool).unwrap_or(false),
                q.get("allowUnowned").and_then(Value::as_bool).unwrap_or(false),
            ))
        }
        _ => json!({ "error": "unknown download_identity action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trusted_tokens() {
        assert!(is_trusted_episode_token("S1E17"));
        assert!(is_trusted_episode_token("S-E17"));
        assert!(is_trusted_episode_token("S2-E1"));
        assert!(is_trusted_episode_token("SP1:-"));
        assert!(is_trusted_episode_token("D20261218"));
        assert!(!is_trusted_episode_token("IDX3"));
        assert!(!is_trusted_episode_token("第3集"));
        assert_eq!(canonical_episode_token("S2-E1"), "S2E1");
        assert_eq!(canonical_episode_token("S-E17"), "S-E17");
        assert_eq!(canonical_episode_token("IDX3"), "IDX3");
    }

    #[test]
    fn identity_validation() {
        let ok = json!({
            "memberId": "m1", "scopeKind": "subscription", "subscriptionId": "sub1",
            "workId": "site|123", "episodeToken": "S1E2"
        });
        assert!(validate_request_identity(&ok).is_ok());
        let mut bad = ok.clone();
        bad["workId"] = json!("123");
        assert!(validate_request_identity(&bad).is_err());
        let mut bad2 = ok;
        bad2["episodeToken"] = json!("IDX1");
        assert!(validate_request_identity(&bad2).is_err());
    }

    #[test]
    fn migration_is_idempotent_and_preserves_unowned() {
        let recs = vec![json!({
            "id": "d1", "memberId": "", "ownership": "member", "episodeToken": "S2-E1",
            "schemaVersion": 1, "resourceKind": "legacyUnknown", "url": "https://a/b.m3u8"
        })];
        let first = migrate_legacy_records(&recs);
        assert_eq!(first["migratedCount"], 1);
        assert_eq!(first["tokenMigratedCount"], 1);
        assert_eq!(first["unownedCount"], 1);
        assert_eq!(first["records"][0]["episodeToken"], "S2E1");
        assert_eq!(first["records"][0]["ownership"], "legacyUnowned");
        assert_eq!(first["records"][0]["persistSource"], true);
        let second = migrate_legacy_records(first["records"].as_array().unwrap());
        assert_eq!(second["changed"], false);
        assert_eq!(second["migratedCount"], 0);
    }

    #[test]
    fn child_never_sees_unowned() {
        let recs = vec![json!({"ownership": "legacyUnowned", "memberId": ""})];
        assert_eq!(visible_records(&recs, "m1", true, true)["legacyUnowned"].as_array().unwrap().len(), 0);
        assert_eq!(visible_records(&recs, "m1", false, true)["legacyUnowned"].as_array().unwrap().len(), 1);
        assert!(!record_visible_to_member(&recs[0], "m1", true, true));
    }
}
