//! 精确身份续播位置查询（对齐上游 `services/playback/playback_progress.dart`）。
//!
//! - 只使用成员 + 范围 + 稳定作品/集/版本；歧义、完播、时长不匹配给明确结果，
//!   绝不把未知起点静默当成 0，也不跨订阅/跨成员借用进度；
//! - 兼容旧版电影单集 token `S-E0` → `S-E1`；
//! - 时长容差 5%（最少 5 秒），距结尾 3 秒内不续播。

use serde_json::{json, Value};

use super::download_identity::{canonical_episode_token, K_MOVIE_EPISODE_TOKEN};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i64f(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn bf(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn result(q: &Value, code: &str, allowed: bool, pos: i64, reason: &str) -> Value {
    json!({
        "allowed": allowed,
        "positionMs": pos,
        "durationMs": i64f(q, "durationMs"),
        "updatedAtMs": i64f(q, "updatedAtMs"),
        "needsChoice": code == "durationMismatch",
        "restartFromStart": matches!(code, "watched" | "durationMismatch" | "nearEnd"),
        "reason": reason,
        "workKey": s(q, "workKey"),
        "token": s(q, "token"),
        "code": code,
    })
}

pub fn work_key(scope_kind: &str, subscription_id: &str, work_id: &str) -> String {
    if scope_kind == "subscription" {
        let parts: Vec<&str> = work_id.split('|').collect();
        if parts.len() < 2 {
            return String::new();
        }
        let source_key = parts[parts.len() - 2];
        let vod_id = parts[parts.len() - 1];
        let profile = if subscription_id.trim().is_empty() {
            "default"
        } else {
            subscription_id.trim()
        };
        return format!("{profile}|{source_key}|{vod_id}");
    }
    work_id.trim().to_string()
}

/// `records` 为 `key -> {positionMs,durationMs,updatedAtMs,status}`，`query` 为查询条件。
pub fn lookup(query: &Value, records: &Value) -> Value {
    if bf(query, "incognito") || !bf(query, "allowRecord") {
        return result(&json!({}), "incognito", true, 0, "incognito");
    }
    let member = s(query, "memberId").trim().to_string();
    if member.is_empty() || s(query, "memberId") != s(query, "recordMemberId") {
        return result(&json!({}), "missingMember", false, 0, "missingMember");
    }
    let wk = work_key(
        s(query, "scopeKind"),
        s(query, "subscriptionId"),
        s(query, "workId"),
    );
    let token = canonical_episode_token(s(query, "episodeToken"));
    let raw_version = s(query, "versionId").trim();
    let version = raw_version.strip_prefix('v').unwrap_or(raw_version);
    if wk.is_empty() || token.is_empty() {
        return result(&json!({"workKey": wk, "token": token}), "invalidIdentity", false, 0, "invalidIdentity");
    }
    let key = format!("{wk}|{token}|v{version}");
    let mut rec = records.get(&key).cloned();
    if rec.is_none() && token == K_MOVIE_EPISODE_TOKEN {
        rec = records.get(&format!("{wk}|S-E0|v{version}")).cloned();
    }
    let mut ctx = json!({"workKey": wk, "token": token});
    let rec = match rec {
        Some(v) => v,
        None => return result(&ctx, "noSavedProgress", true, 0, "noSavedProgress"),
    };
    let duration = i64f(&rec, "durationMs");
    let updated = i64f(&rec, "updatedAtMs");
    ctx["durationMs"] = json!(duration);
    ctx["updatedAtMs"] = json!(updated);
    if s(&rec, "status") == "watched" {
        return result(&ctx, "watched", true, 0, "watched");
    }
    let expected = i64f(query, "expectedDurationMs");
    if expected > 0 && duration > 0 {
        let diff = (expected - duration).abs();
        let tolerance = (expected / 20).max(5000);
        if diff > tolerance {
            return result(&ctx, "durationMismatch", true, 0, "durationMismatch");
        }
    }
    let pos = i64f(&rec, "positionMs");
    if pos <= 0 || (duration > 0 && pos >= duration - 3000) {
        return result(&ctx, "nearEnd", true, 0, "nearEnd");
    }
    result(&ctx, "resume", true, pos, "resume")
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "workKey" => json!({
            "workKey": work_key(s(q, "scopeKind"), s(q, "subscriptionId"), s(q, "workId"))
        }),
        "lookup" => lookup(
            q.get("query").unwrap_or(q),
            q.get("records").unwrap_or(&Value::Null),
        ),
        _ => json!({ "error": "unknown playback_progress action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn exact_identity_and_legacy_movie_token() {
        let records = json!({
            "default|src|vod|S-E1|v1": {"positionMs": 123456, "durationMs": 600000, "updatedAtMs": 99, "status": "watching"}
        });
        let q = json!({
            "memberId": "m1", "recordMemberId": "m1", "allowRecord": true,
            "scopeKind": "subscription", "subscriptionId": "", "workId": "src|vod",
            "episodeToken": "S-E1", "versionId": "v1", "expectedDurationMs": 600000
        });
        let r = lookup(&q, &records);
        assert_eq!(r["reason"], "resume");
        assert_eq!(r["positionMs"], 123456);
    }

    #[test]
    fn duration_mismatch_and_near_end_restart() {
        let records = json!({
            "w|S-E2|v": {"positionMs": 1000, "durationMs": 600000, "status": "watching"},
            "w|S-E3|v": {"positionMs": 598000, "durationMs": 600000, "status": "watching"}
        });
        let base = json!({"memberId": "m1", "recordMemberId": "m1", "allowRecord": true, "scopeKind": "other", "workId": "w"});
        let mut q1 = base.clone();
        q1["episodeToken"] = json!("S-E2");
        q1["expectedDurationMs"] = json!(900000);
        assert_eq!(lookup(&q1, &records)["reason"], "durationMismatch");
        let mut q2 = base.clone();
        q2["episodeToken"] = json!("S-E3");
        assert_eq!(lookup(&q2, &records)["reason"], "nearEnd");
    }

    #[test]
    fn incognito_and_missing_member_blocked() {
        let q = json!({"incognito": true, "allowRecord": true});
        assert_eq!(lookup(&q, &json!({}))["reason"], "incognito");
        assert_eq!(lookup(&json!({"memberId": "m1", "allowRecord": true}), &json!({}))["reason"], "missingMember");
    }
}
