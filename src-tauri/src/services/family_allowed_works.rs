//! 对齐上游 `ui/widgets/family_profiles/family_allowed_works_panel.dart`：
//! 儿童允许作品面板（默认孩子选择、家长管理门禁、三元组隔离、授权/撤回反馈）。
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn is_child(member: &Value) -> bool {
    member.get("child").and_then(Value::as_bool).unwrap_or(false)
}

fn pick_default_child(members: &[Value], active_id: &str) -> String {
    if !active_id.is_empty() {
        if let Some(m) = members.iter().find(|m| s(m, "id") == active_id) {
            if is_child(m) {
                return active_id.to_string();
            }
        }
    }
    members
        .iter()
        .find(|m| is_child(m))
        .map(|m| s(m, "id").to_string())
        .unwrap_or_default()
}

fn allows(entries: &[Value], member_id: &str, profile_id: &str, work_id: &str) -> bool {
    entries.iter().any(|e| {
        s(e, "memberId") == member_id
            && s(e, "profileId") == profile_id
            && s(e, "workId") == work_id
    })
}

pub fn panel(q: &Value) -> Value {
    let members = q.get("members").and_then(Value::as_array).cloned().unwrap_or_default();
    let candidates = q.get("candidates").and_then(Value::as_array).cloned().unwrap_or_default();
    let entries = q
        .get("book")
        .and_then(|b| b.get("entries"))
        .and_then(Value::as_array)
        .or_else(|| q.get("entries").and_then(Value::as_array))
        .cloned()
        .unwrap_or_default();
    let profile_id = s(q, "profileId");
    let active_id = s(q, "activeId");
    let child_id = s(q, "childId");
    let child_id = if child_id.is_empty() || !members.iter().any(|m| s(m, "id") == child_id && is_child(m)) {
        pick_default_child(&members, &active_id)
    } else {
        child_id.to_string()
    };
    let active_member = members.iter().find(|m| s(m, "id") == active_id);
    let can_manage = active_member.map(|m| !is_child(m)).unwrap_or(false);
    let children: Vec<Value> = members
        .iter()
        .filter(|m| is_child(m))
        .map(|m| json!({ "id": s(m, "id"), "name": s(m, "name") }))
        .collect();

    let visible_entries: Vec<&Value> = entries
        .iter()
        .filter(|e| s(e, "memberId") == child_id && s(e, "profileId") == profile_id)
        .collect();
    let visible_candidates: Vec<Value> = candidates
        .iter()
        .filter(|c| !allows(&entries, &child_id, &profile_id, s(c, "workId")))
        .cloned()
        .collect();

    json!({
        "childId": child_id,
        "canManage": can_manage,
        "children": children,
        "entries": visible_entries,
        "candidates": visible_candidates,
        "emptyCandidatesHint": "暂无可添加的候选作品",
        "emptyEntriesHint": "尚未单独允许任何作品",
    })
}

pub fn grant_feedback(q: &Value) -> Value {
    let title = s(q, "title");
    let ok = q.get("ok").and_then(Value::as_bool).unwrap_or(false);
    json!({
        "ok": ok,
        "message": if ok {
            format!("已允许「{title}」；仅在当前订阅与档案生效。")
        } else {
            "未允许：已取消或校验未通过。".to_string()
        },
    })
}

pub fn revoke_feedback(q: &Value) -> Value {
    let title = s(q, "title");
    let ok = q.get("ok").and_then(Value::as_bool).unwrap_or(false);
    json!({
        "ok": ok,
        "message": if ok {
            format!("已撤回「{title}」。")
        } else {
            "未撤回：已取消或校验未通过。".to_string()
        },
    })
}

/// 上游 `AppState._requiresRating` 1:1 委托。
pub fn requires_rating(member: &Value, device: &Value) -> bool {
    super::v371_upstream_sync_ops::family_requires_rating(member, device)
}

/// 上游 `HomePage._applyItems` 与 `AppState.familyAllowsVod` 1:1 委托。
pub fn home_apply_items(q: &Value) -> Value {
    super::v372_upstream_remaining_ops::home_apply_items_delegate(q)
}

pub fn family_vod_allowed(q: &Value) -> bool {
    super::v372_upstream_remaining_ops::family_vod_allowed_delegate(q)
}

/// 上游 `_handleNavHover / _buildCandidate / _removeSitesByTombstone / _parseOutro /
/// _resolveWheel / _biliSearchResults / _collectVideos / _adoptForeignPayload` 1:1 委托。
pub fn handle_nav_hover(q: &Value) -> String {
    super::v373_private_algorithm_ops::handle_nav_hover_delegate(q)
}
pub fn build_candidate_counts(q: &Value) -> Value {
    super::v373_private_algorithm_ops::build_candidate_counts_delegate(q)
}
pub fn remove_sites_by_tombstone_plan(q: &Value) -> Value {
    super::v373_private_algorithm_ops::remove_sites_by_tombstone_plan_delegate(q)
}
pub fn parse_outro(q: &Value) -> Value {
    super::v373_private_algorithm_ops::parse_outro_delegate(q)
}
pub fn resolve_wheel_pick(q: &Value) -> Value {
    super::v373_private_algorithm_ops::resolve_wheel_pick_delegate(q)
}
pub fn bili_search_results(q: &Value) -> Value {
    super::v373_private_algorithm_ops::bili_search_results_delegate(q)
}
pub fn collect_videos_filter(q: &Value) -> Value {
    super::v373_private_algorithm_ops::collect_videos_filter_delegate(q)
}
pub fn adopt_foreign_payload_decision(q: &Value) -> Value {
    super::v373_private_algorithm_ops::adopt_foreign_payload_decision_delegate(q)
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("panel") {
        "grantFeedback" => grant_feedback(q),
        "revokeFeedback" => revoke_feedback(q),
        "homeApplyItems" => home_apply_items(q),
        "familyVodAllowed" => json!({ "allowed": family_vod_allowed(q) }),
        "handleNavHover" => json!({ "decision": handle_nav_hover(q) }),
        "buildCandidateCounts" => build_candidate_counts(q),
        "removeSitesByTombstonePlan" => remove_sites_by_tombstone_plan(q),
        "parseOutro" => parse_outro(q),
        "resolveWheelPick" => resolve_wheel_pick(q),
        "biliSearchResults" => bili_search_results(q),
        "collectVideosFilter" => collect_videos_filter(q),
        "adoptForeignPayloadDecision" => adopt_foreign_payload_decision(q),
        _ => panel(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_default_child_and_blocks_child_management() {
        let q = json!({
            "members": [
                {"id": "adult", "name": "家长", "child": false},
                {"id": "kid1", "name": "孩子1", "child": true}
            ],
            "activeId": "adult",
            "profileId": "p1",
            "candidates": [{"workId": "w1", "title": "动画"}]
        });
        let r = panel(&q);
        assert_eq!(r["childId"], "kid1");
        assert_eq!(r["canManage"], true);
        assert_eq!(r["candidates"].as_array().unwrap().len(), 1);
        let child_view = panel(&json!({"members": q["members"], "activeId": "kid1", "profileId": "p1"}));
        assert_eq!(child_view["canManage"], false);
    }

    #[test]
    fn entries_are_scoped_by_member_and_profile() {
        let q = json!({
            "members": [{"id": "kid1", "child": true}],
            "activeId": "kid1",
            "profileId": "p1",
            "book": {"version": 1, "entries": [
                {"memberId": "kid1", "profileId": "p1", "workId": "w1", "grantedAtMs": 1},
                {"memberId": "kid1", "profileId": "p2", "workId": "w2", "grantedAtMs": 2},
                {"memberId": "kid2", "profileId": "p1", "workId": "w3", "grantedAtMs": 3}
            ]},
            "candidates": [
                {"workId": "w1", "title": "已允许"},
                {"workId": "w2", "title": "其他档案"}
            ]
        });
        let r = panel(&q);
        assert_eq!(r["entries"].as_array().unwrap().len(), 1);
        assert_eq!(r["candidates"].as_array().unwrap().len(), 1);
        assert_eq!(r["candidates"][0]["workId"], "w2");
    }

    #[test]
    fn feedback_matches_upstream_wording() {
        assert_eq!(grant_feedback(&json!({"ok": true, "title": "动画"}))["message"],
            "已允许「动画」；仅在当前订阅与档案生效。");
        assert_eq!(revoke_feedback(&json!({"ok": true, "title": "动画"}))["message"],
            "已撤回「动画」。");
        assert!(grant_feedback(&json!({"ok": false, "title": "动画"}))["message"]
            .as_str().unwrap().contains("未允许"));
    }
}
