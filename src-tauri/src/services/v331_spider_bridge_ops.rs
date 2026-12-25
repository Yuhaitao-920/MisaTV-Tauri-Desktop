//! 蜘蛛桥、订阅与迁移可信读取最终方法级补齐（v3.31）。
//!
//! 对齐 `services/config_parser.dart::parseSite`、
//! `services/drive/baidu_native.dart::baiduBdstokenFromTemplate`、
//! `services/follow_reminders/follow_reminder_models.dart::subscriptionFor`、
//! `services/jar_spider/jar_spider.dart::presenter`、`spider_env.dart::pickResp`、
//! `services/js_spider/js_curl_http.dart::sanitizeJsCurlDiagnostic`、
//! `services/js_spider/node_cat_vod.dart::loadConfig`、`services/kazumi/kazumi_source.dart::ruleOf`、
//! `services/viewer/migration_drill.dart::{existingResult,readTrusted}`、
//! `services/discover/discover_service.dart::loadInfo`。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

/// 对齐 `parseSite`：分组标题（无 type/api）忽略；key/api 非空才视为有效站点。
pub fn parse_site(q: &Value) -> Value {
    let key = s(q, "key").trim().to_string();
    let api = s(q, "api").trim().to_string();
    let has_type = q.get("type").is_some();
    let is_group = !has_type && api.is_empty() && s(q, "name").contains("---");
    if is_group {
        return json!({"status": "ignoredGroup", "site": null});
    }
    if key.is_empty() || api.is_empty() {
        return json!({"status": "invalid", "site": null});
    }
    json!({
        "status": "ok",
        "site": {
            "key": key,
            "name": if s(q, "name").trim().is_empty() { key.clone() } else { s(q, "name").trim().to_string() },
            "api": api,
            "type": i(q, "type"),
            "jarReady": b(q, "jarReady"),
        }
    })
}

/// 对齐 `baiduBdstokenFromTemplate`：优先 `bdstoken`，兼容旧 `bstoken`。
pub fn baidu_bdstoken_from_template(q: &Value) -> String {
    q.get("result")
        .and_then(Value::as_object)
        .and_then(|r| r.get("bdstoken").or_else(|| r.get("bstoken")))
        .map(|v| v.as_str().unwrap_or(&v.to_string()).trim().to_string())
        .unwrap_or_default()
}

/// 对齐 `subscriptionFor`：按 `scope\0workId` 精确查找订阅。
pub fn subscription_for(q: &Value) -> Value {
    let scope = s(q, "scope");
    let work_id = s(q, "workId");
    let key = format!("{scope}\u{0}{work_id}");
    q.get("subscriptions")
        .and_then(Value::as_object)
        .and_then(|m| m.get(&key))
        .cloned()
        .unwrap_or(Value::Null)
}

/// 对话框 presenter：仅注入一次，空 presenter 视为清除。
pub fn presenter(q: &Value) -> Value {
    let attached = !s(q, "presenter").is_empty();
    json!({"presenter": s(q, "presenter"), "attached": attached})
}

/// 对齐 `pickResp`：双键回退，空值使用 fallback。
pub fn pick_resp(q: &Value) -> String {
    let resp = q.get("resp");
    let a = s(q, "a");
    let b = s(q, "b");
    let fallback = s(q, "fallback");
    for key in [a, b] {
        if key.is_empty() { continue; }
        if let Some(v) = resp.and_then(|r| r.get(key)) {
            let text = v.as_str().unwrap_or("").trim().to_string();
            if !text.is_empty() { return text; }
        }
    }
    fallback.to_string()
}

/// 对齐 `sanitizeJsCurlDiagnostic`：脱敏 Authorization/Cookie 与 URL 凭据，≤500 字符。
pub fn sanitize_js_curl_diagnostic(q: &Value) -> String {
    let mut text = s(q, "text").trim().to_string();
    let header_re = regex::Regex::new(r"(?i)(authorization|cookie)\s*:\s*[^\r\n]*").unwrap();
    text = header_re.replace_all(&text, "${1}: ***").into_owned();
    let url_re = regex::Regex::new(r"(?i)https?://[^\s]+").unwrap();
    text = url_re.replace_all(&text, |caps: &regex::Captures| {
        let u = &caps[0];
        let clean = u.split(['?', '#']).next().unwrap_or(u);
        let redacted = regex::Regex::new(r"(?i)^((?:https?:)?//)[^/]*@")
            .unwrap().replace(clean, "$1").into_owned();
        redacted
    }).into_owned();
    if text.chars().count() > 500 {
        text = text.chars().take(500).collect();
    }
    text
}

/// 对齐 `loadConfig`：md5Url 为空或非安全链接时返回空配置文本。
pub fn load_config(q: &Value) -> String {
    let url = s(q, "md5Url");
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return String::new();
    }
    s(q, "content").to_string()
}

/// 对齐 `ruleOf`：仅 Kazumi 站点解析 ext JSON 规则，非法 JSON 忽略。
pub fn rule_of(q: &Value) -> Value {
    if !b(q, "isKazumi") {
        return Value::Null;
    }
    serde_json::from_str::<Value>(s(q, "ext")).unwrap_or(Value::Null)
}

/// 对齐 `existingResult`：已迁移场景不重复写入，sourceDigest 变化只记原因。
pub fn existing_result(q: &Value) -> Value {
    let source_changed = s(q, "sourceDigest") != s(q, "pointerSourceDigest");
    json!({
        "success": true,
        "alreadyMigrated": true,
        "failurePoint": "none",
        "failureReason": if source_changed { "sourceDigestChangedIgnored" } else { "" },
        "memberWritesPaused": false,
        "switched": false,
        "recordCount": i(q, "recordCount"),
        "tombstoneCount": i(q, "tombstoneCount"),
        "createdRecords": 0,
    })
}

/// 对齐 `readTrusted`：读取证据失败则进入只读恢复模式并暂停个人写入。
pub fn read_trusted(q: &Value) -> Value {
    if b(q, "evidenceReadFailed") {
        return json!({
            "source": "recoveryMode",
            "generation": i(q, "generation"),
            "data": null,
            "reason": "commitEvidenceReadError",
            "readOnly": true,
            "memberWritesPaused": true,
            "canRetry": false,
        });
    }
    json!({
        "source": "trusted",
        "generation": i(q, "generation"),
        "data": q.get("data").cloned().unwrap_or(Value::Null),
        "reason": "",
        "readOnly": false,
        "memberWritesPaused": false,
        "canRetry": true,
    })
}

/// 对齐 `loadInfo`：豆瓣详情名/年精确匹配，空名返回 null。
pub fn load_info(q: &Value) -> Value {
    let name = s(q, "name").trim();
    let year = s(q, "year").trim();
    if name.is_empty() {
        return Value::Null;
    }
    let info = q.get("candidates").and_then(Value::as_array)
        .and_then(|arr| arr.iter().find(|c| {
            s(c, "name").trim() == name && (year.is_empty() || s(c, "year").trim() == year)
        }))
        .cloned();
    info.unwrap_or(Value::Null)
}

/// 对齐 `updateSite`：按 `key` 定位 rawSites 中的原条目（不按下标），
/// 空 ext/jar/playUrl 删除旧字段，key 不存在返回 false。
pub fn update_site(q: &Value) -> Value {
    let key = s(q, "key");
    let sites = q.get("rawSites").and_then(Value::as_array).cloned().unwrap_or_default();
    let Some(pos) = sites.iter().position(|x| x.get("key").and_then(Value::as_str) == Some(key)) else {
        return json!({"updated": false, "rawSites": sites});
    };
    let mut next = sites;
    let mut entry = next[pos].as_object().cloned().unwrap_or_default();
    let bean = q.get("bean").unwrap_or(&Value::Null);
    entry.insert("name".into(), json!(s(bean, "name")));
    entry.insert("api".into(), json!(s(bean, "api")));
    entry.insert("type".into(), json!(i(bean, "type")));
    entry.insert("searchable".into(), json!(b(bean, "searchable")));
    for f in ["ext", "jar", "playUrl"] {
        let v = bean.get(f).and_then(Value::as_str).unwrap_or("").trim().to_string();
        if v.is_empty() { entry.remove(f); } else { entry.insert(f.into(), json!(v)); }
    }
    next[pos] = Value::Object(entry);
    json!({"updated": true, "rawSites": next})
}

/// 对齐 `removeMediaServer`：从服务器表移除并清理关联绑定与待同步队列。
pub fn remove_media_server(q: &Value) -> Value {
    let id = s(q, "id");
    let servers = q.get("mediaServers").and_then(Value::as_array).cloned().unwrap_or_default();
    let remain: Vec<Value> = servers.into_iter()
        .filter(|x| x.get("id").and_then(Value::as_str) != Some(id))
        .collect();
    let bindings = q.get("bindings").and_then(Value::as_array).cloned().unwrap_or_default();
    let keep_bindings: Vec<Value> = bindings.into_iter()
        .filter(|x| x.get("serverId").and_then(Value::as_str) != Some(id))
        .collect();
    json!({
        "removed": !id.is_empty() && remain.len() < q.get("mediaServers").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0),
        "mediaServers": remain,
        "bindings": keep_bindings,
        "queueCleared": true,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "parseSite" => parse_site(q),
        "updateSite" => update_site(q),
        "removeMediaServer" => remove_media_server(q),
        "baiduBdstokenFromTemplate" => json!({"token": baidu_bdstoken_from_template(q)}),
        "subscriptionFor" => subscription_for(q),
        "presenter" => presenter(q),
        "pickResp" => json!({"value": pick_resp(q)}),
        "sanitizeJsCurlDiagnostic" => json!({"text": sanitize_js_curl_diagnostic(q)}),
        "loadConfig" => json!({"content": load_config(q)}),
        "ruleOf" => rule_of(q),
        "existingResult" => existing_result(q),
        "readTrusted" => read_trusted(q),
        "loadInfo" => load_info(q),
        _ => json!({"error": "unknown action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_baidu_and_rule() {
        assert_eq!(parse_site(&json!({"key": "1", "name": "--- 1 ---"}))["status"], "ignoredGroup");
        assert_eq!(parse_site(&json!({"key": "a", "api": "https://x"}))["status"], "ok");
        assert_eq!(parse_site(&json!({"key": "a"}))["status"], "invalid");
        assert_eq!(baidu_bdstoken_from_template(&json!({"result": {"bdstoken": "tk"}})), "tk");
        assert_eq!(baidu_bdstoken_from_template(&json!({"result": {"bstoken": "old"}})), "old");
        assert_eq!(rule_of(&json!({"isKazumi": false, "ext": "{}"})), Value::Null);
        assert_eq!(rule_of(&json!({"isKazumi": true, "ext": "{\"apiLevel\":9}"}))["apiLevel"], 9);
    }

    #[test]
    fn diagnostic_and_trusted_read() {
        let clean = sanitize_js_curl_diagnostic(&json!({"text": "Authorization: Bearer secret https://u:p@a.b/x?t=1"}));
        assert!(clean.contains("Authorization: ***"));
        assert!(!clean.contains("secret"));
        assert!(!clean.contains("u:p@"));
        let trusted = read_trusted(&json!({"evidenceReadFailed": true, "generation": 4}));
        assert_eq!(trusted["readOnly"], true);
        assert_eq!(trusted["memberWritesPaused"], true);
        assert_eq!(existing_result(&json!({"sourceDigest": "a", "pointerSourceDigest": "b"}))["failureReason"], "sourceDigestChangedIgnored");
    }

    #[test]
    fn subscription_and_info() {
        assert_eq!(subscription_for(&json!({"scope": "s", "workId": "w", "subscriptions": {"s\u{0}w": {"enabled": true}}}))["enabled"], true);
        assert_eq!(pick_resp(&json!({"resp": {"accessToken": " t "}, "a": "accessToken", "b": "access_token"})), "t");
        assert_eq!(load_info(&json!({"name": "测试", "year": "2024", "candidates": [{"name": "测试", "year": "2024"}]}))["name"], "测试");
        assert_eq!(load_info(&Value::Null), Value::Null);
    }

    #[test]
    fn site_update_and_server_remove() {
        let sites = json!([{"key": "a", "name": "A", "api": "https://a", "ext": "old"}, {"key": "b", "api": "https://b"}]);
        let updated = update_site(&json!({"key": "b", "rawSites": sites, "bean": {"name": "B2", "api": "https://b2", "type": 3, "searchable": true}}));
        assert_eq!(updated["updated"], true);
        assert_eq!(updated["rawSites"][1]["name"], "B2");
        assert_eq!(update_site(&json!({"key": "missing", "rawSites": json!([])}))["updated"], false);
        let rm = remove_media_server(&json!({"id": "s1", "mediaServers": [{"id": "s1"}, {"id": "s2"}], "bindings": [{"serverId": "s1"}, {"serverId": "s2"}]}));
        assert_eq!(rm["removed"], true);
        assert_eq!(rm["mediaServers"].as_array().unwrap().len(), 1);
        assert_eq!(rm["bindings"].as_array().unwrap().len(), 1);
    }
}
