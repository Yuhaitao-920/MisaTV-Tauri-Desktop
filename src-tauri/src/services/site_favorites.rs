//! 对齐上游 `ui/widgets/site_favorites.dart`：站点收藏夹与爱心按钮决策。
//! 收藏按档案隔离；点击收藏项需先切档案再确认站点仍存在且可用。
use serde_json::{json, Value};

fn site_key(site: &Value) -> String {
    site.get("key")
        .or_else(|| site.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn display_name(site: &Value) -> String {
    site.get("displayName")
        .or_else(|| site.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn profile_id(profile: &Value) -> String {
    profile
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

/// 收藏表按 `profileId|siteKey` 键存储，档案隔离。
pub fn toggle(favorites: &Value, profile_id: &str, site_key_str: &str) -> Value {
    let mut out = favorites
        .as_object()
        .cloned()
        .unwrap_or_default();
    let key = format!("{profile_id}|{site_key_str}");
    let key = if profile_id.is_empty() {
        site_key_str.to_string()
    } else {
        key
    };
    if out.contains_key(&key) {
        out.remove(&key);
    } else {
        out.insert(key, json!(true));
    }
    Value::Object(out)
}

pub fn is_favorite(favorites: &Value, profile_id: &str, site_key_str: &str) -> bool {
    let key = if profile_id.is_empty() {
        site_key_str.to_string()
    } else {
        format!("{profile_id}|{site_key_str}")
    };
    favorites.get(&key).and_then(Value::as_bool).unwrap_or(false)
        || favorites.get(site_key_str).and_then(Value::as_bool).unwrap_or(false)
}

fn site_usable(site: &Value, jar_ready: bool) -> bool {
    let api = site.get("api").and_then(Value::as_str).unwrap_or("").trim();
    let is_jar = api.starts_with("csp_");
    let supported = !api.is_empty() && !api.contains("douban") && !is_jar;
    supported || (jar_ready && is_jar)
}

/// 构造收藏夹列表：附带所属档案、显示名、可用性。
pub fn list_items(favorites: &Value, profiles: &Value, sites: &Value, jar_ready: bool) -> Vec<Value> {
    let profiles_map = profiles.as_object();
    let sites_by_profile = sites.as_object();
    let mut out = Vec::new();
    if let Some(map) = favorites.as_object() {
        for (key, val) in map {
            if !val.as_bool().unwrap_or(false) {
                continue;
            }
            let (pid, sk) = match key.split_once('|') {
                Some((p, s)) => (p.to_string(), s.to_string()),
                None => (String::new(), key.clone()),
            };
            let profile = profiles_map
                .and_then(|m| m.get(&pid))
                .cloned()
                .unwrap_or_else(|| json!({"id": pid, "name": pid}));
            let site = sites_by_profile
                .and_then(|m| m.get(&pid))
                .and_then(|arr| arr.as_array())
                .and_then(|arr| arr.iter().find(|s| site_key(s) == sk))
                .cloned()
                .unwrap_or_else(|| json!({"key": sk, "name": sk, "api": ""}));
            out.push(json!({
                "profileId": pid,
                "profileName": profile.get("name").and_then(Value::as_str).unwrap_or(""),
                "siteKey": sk,
                "title": display_name(&site),
                "usable": site_usable(&site, jar_ready),
                "tooltip": if is_favorite(favorites, &pid, &sk) { "取消收藏站点" } else { "收藏站点" },
            }));
        }
    }
    out.sort_by(|a, b| {
        a["profileName"].as_str().unwrap_or("").cmp(b["profileName"].as_str().unwrap_or(""))
            .then_with(|| a["title"].as_str().unwrap_or("").cmp(b["title"].as_str().unwrap_or("")))
    });
    out
}

/// 点击收藏项：需要时切档案，切完后再确认站点确实在当前档案里且可用。
pub fn activate_decision(
    item: &Value,
    active_profile_id: &str,
    sites: &Value,
    jar_ready: bool,
) -> Value {
    let pid = item.get("profileId").and_then(Value::as_str).unwrap_or("");
    let sk = item.get("siteKey").and_then(Value::as_str).unwrap_or("");
    let needs_profile_switch = !pid.is_empty() && pid != active_profile_id;
    let current_sites = sites
        .get("sites")
        .unwrap_or(sites)
        .as_array()
        .cloned()
        .unwrap_or_default();
    let exists = current_sites.iter().any(|s| site_key(s) == sk);
    let usable = current_sites
        .iter()
        .find(|s| site_key(s) == sk)
        .map(|s| site_usable(s, jar_ready))
        .unwrap_or(false);
    let ok = (!needs_profile_switch || !pid.is_empty()) && exists && usable;
    json!({
        "needsProfileSwitch": needs_profile_switch,
        "activateProfileId": if needs_profile_switch { pid } else { "" },
        "setActiveSite": sk,
        "canOpen": ok,
        "reason": if !exists { "当前档案中不存在该站点" }
            else if !usable { "该站点不可用" }
            else if needs_profile_switch && pid.is_empty() { "档案标识为空" }
            else { "" },
    })
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("list");
    let empty = json!({});
    let favorites = q.get("favorites").unwrap_or(&empty);
    let profiles = q.get("profiles").unwrap_or(&empty);
    let sites = q.get("sites").unwrap_or(&empty);
    match action {
        "toggle" => json!({
            "favorites": toggle(favorites, q.get("profileId").and_then(Value::as_str).unwrap_or(""),
                q.get("siteKey").and_then(Value::as_str).unwrap_or("")),
        }),
        "isFavorite" => json!({
            "saved": is_favorite(favorites, q.get("profileId").and_then(Value::as_str).unwrap_or(""),
                q.get("siteKey").and_then(Value::as_str).unwrap_or("")),
        }),
        "activate" => activate_decision(
            q.get("item").unwrap_or(&json!({})),
            q.get("activeProfileId").and_then(Value::as_str).unwrap_or(""),
            sites,
            q.get("jarReady").and_then(Value::as_bool).unwrap_or(false),
        ),
        _ => {
            let items = list_items(favorites, profiles, sites, q.get("jarReady").and_then(Value::as_bool).unwrap_or(false));
            json!({
                "title": "站点收藏夹",
                "emptyHint": "点击站点旁的爱心即可收藏",
                "items": items,
                "count": items.len(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_is_profile_scoped() {
        let empty = json!({});
        let a = toggle(&empty, "pa", "site1");
        assert!(is_favorite(&a, "pa", "site1"));
        assert!(!is_favorite(&a, "pb", "site1"));
        let b = toggle(&a, "pa", "site1");
        assert!(!is_favorite(&b, "pa", "site1"));
    }

    #[test]
    fn list_items_sort_and_skip_unfavorited() {
        let fav = json!({"pa|s1": true, "pb|s2": false, "pb|s3": true});
        let profiles = json!({"pa": {"name": "A"}, "pb": {"name": "B"}});
        let sites = json!({
            "pa": [{"key": "s1", "name": "站点1", "api": "csp_X"}],
            "pb": [{"key": "s3", "name": "站点3", "api": ""}]
        });
        let r = handle(&json!({"favorites": fav, "profiles": profiles, "sites": sites}));
        assert_eq!(r["count"], 2);
        assert_eq!(r["items"][0]["title"], "站点1");
        assert_eq!(r["items"][1]["usable"], false);
    }

    #[test]
    fn activate_requires_profile_switch_then_confirms_site() {
        let d = activate_decision(
            &json!({"profileId": "pb", "siteKey": "s3"}),
            "pa",
            &json!({"sites": [{"key": "s3", "name": "站点3", "api": "csp_Y"}]}),
            true,
        );
        assert_eq!(d["needsProfileSwitch"], true);
        assert_eq!(d["activateProfileId"], "pb");
        assert_eq!(d["canOpen"], true);
        let missing = activate_decision(
            &json!({"profileId": "pb", "siteKey": "s4"}),
            "pa",
            &json!({"sites": [{"key": "s3", "api": "csp_Y"}]}),
            true,
        );
        assert_eq!(missing["canOpen"], false);
    }
}
