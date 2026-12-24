//! 对齐上游 `ui/widgets/repo_picker.dart`：多仓子仓 / 单仓订阅选择器决策。
//! 多仓只加载当前子仓；切换与刷新互斥，失败只提示不抛异常。
use serde_json::{json, Value};

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

pub fn build_options(q: &Value) -> Value {
    let groups = q.get("depotGroups").and_then(Value::as_array).cloned().unwrap_or_default();
    let standalone = q.get("standaloneProfiles").and_then(Value::as_array).cloned().unwrap_or_default();
    let active_id = s(q, "activeProfileId");
    let busy_profile = s(q, "busyProfileId");
    let busy_depot = s(q, "busyDepotId");
    let large = q.get("large").and_then(Value::as_bool).unwrap_or(false);

    let mut group_rows = Vec::new();
    for g in &groups {
        let gid = s(g, "id");
        let children = g.get("children").and_then(Value::as_array).cloned().unwrap_or_default();
        let child_rows: Vec<Value> = children
            .iter()
            .map(|c| {
                let cid = s(c, "id");
                json!({
                    "id": cid,
                    "name": s(c, "name"),
                    "active": !cid.is_empty() && cid == active_id,
                    "busy": !cid.is_empty() && cid == busy_profile,
                    "canSelect": busy_profile.is_empty() && !cid.is_empty(),
                })
            })
            .collect();
        group_rows.push(json!({
            "id": gid,
            "name": s(g, "name"),
            "url": s(g, "url"),
            "canRefresh": !s(g, "url").is_empty() && busy_depot.is_empty() && busy_profile.is_empty(),
            "busy": !gid.is_empty() && gid == busy_depot,
            "children": child_rows,
        }));
    }

    let standalone_rows: Vec<Value> = standalone
        .iter()
        .map(|p| {
            let pid = s(p, "id");
            json!({
                "id": pid,
                "name": s(p, "name"),
                "active": !pid.is_empty() && pid == active_id,
                "busy": !pid.is_empty() && pid == busy_profile,
                "canSelect": busy_profile.is_empty() && !pid.is_empty(),
            })
        })
        .collect();

    json!({
        "title": if large { "切换仓库 / 订阅" } else { "选择订阅" },
        "description": "多仓只加载当前子仓；其余子仓切换时才拉取，不会合并全部站点。",
        "emptyHint": "还没有订阅，请先导入配置",
        "empty": group_rows.is_empty() && standalone_rows.is_empty(),
        "standaloneLabel": "单仓订阅",
        "groups": group_rows,
        "standalone": standalone_rows,
    })
}

pub fn activate_feedback(q: &Value) -> Value {
    let id = s(q, "id");
    let error = s(q, "error");
    let busy = s(q, "busyProfileId");
    if !busy.is_empty() {
        return json!({ "ok": false, "busy": true, "message": "正在切换订阅，请稍候" });
    }
    if id.is_empty() {
        return json!({ "ok": false, "busy": false, "message": "切换失败：订阅 id 为空" });
    }
    if !error.is_empty() {
        return json!({ "ok": false, "busy": false, "message": format!("切换失败：{error}") });
    }
    json!({ "ok": true, "busy": false, "message": "", "close": true })
}

pub fn refresh_feedback(q: &Value) -> Value {
    let name = s(q, "name");
    let url = s(q, "url");
    let busy = s(q, "busyDepotId");
    let error = s(q, "error");
    if !busy.is_empty() {
        return json!({ "ok": false, "message": "正在刷新多仓，请稍候" });
    }
    if url.is_empty() {
        return json!({ "ok": false, "message": "该多仓没有地址，无法刷新" });
    }
    if !error.is_empty() {
        return json!({ "ok": false, "message": format!("刷新多仓失败：{error}") });
    }
    json!({ "ok": true, "message": format!("已刷新多仓「{name}」") })
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("options") {
        "activateFeedback" => activate_feedback(q),
        "refreshFeedback" => refresh_feedback(q),
        _ => build_options(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_and_standalone_render() {
        let r = handle(&json!({
            "activeProfileId": "p2",
            "depotGroups": [{"id": "g1", "name": "多仓A", "url": "https://a/",
                "children": [{"id": "p1", "name": "子仓1"}, {"id": "p2", "name": "子仓2"}]}],
            "standaloneProfiles": [{"id": "s1", "name": "单仓"}]
        }));
        assert_eq!(r["empty"], false);
        assert_eq!(r["groups"][0]["canRefresh"], true);
        assert_eq!(r["groups"][0]["children"][1]["active"], true);
        assert_eq!(r["standalone"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn busy_blocks_select_and_refresh() {
        let r = handle(&json!({
            "busyProfileId": "p1",
            "depotGroups": [{"id": "g1", "url": "https://a/", "children": [{"id": "p1", "name": "X"}]}]
        }));
        assert_eq!(r["groups"][0]["canRefresh"], false);
        assert_eq!(r["groups"][0]["children"][0]["canSelect"], false);
        assert_eq!(activate_feedback(&json!({"id":"p2","busyProfileId":"p1"}))["busy"], true);
    }

    #[test]
    fn feedback_messages_match_upstream() {
        assert!(activate_feedback(&json!({"id":"p1","error":"timeout"}))["message"]
            .as_str().unwrap().contains("切换失败：timeout"));
        assert_eq!(refresh_feedback(&json!({"name":"A","url":"https://a/"}))["message"], "已刷新多仓「A」");
        assert!(refresh_feedback(&json!({"name":"A","error":"404","url":"https://a/"}))["message"]
            .as_str().unwrap().contains("刷新多仓失败：404"));
    }
}
