//! 设置备份格式校验与旧版 Win-Box 备份迁移
//! （对齐上游 `lib/services/backup_data.dart`）。
//!
//! 上游同时支持三类文件：
//!   · 原生 `kniephos-backup` v1（桌面端即完整 AppState JSON）；
//!   · 旧版 Electron Win-Box `win-box-backup`（`settings.userConfig` + `driveTokens`）；
//!   · 直接选中的 `user-config.json`（`profiles[].json` 或 `sources/lives/global`）。
//!
//! 迁移输出统一归一为桌面端 `AppState` 可消费的补丁对象：
//! `configProfiles` / `netdisks` / `sites` / `liveChannels` / `spiderUrl` / `parses` / `flags`。

use serde_json::{json, Map, Value};

pub const KIND: &str = "kniephos-backup";
pub const VERSION: i64 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizedBackup {
    /// "native" / "win-box" / "user-config"
    pub kind: String,
    /// 归一后的桌面端 AppState（或补丁）对象。
    pub native: Value,
}

fn str_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn decode_json_value(raw: Option<&Value>) -> Option<Value> {
    let v = raw?;
    match v {
        Value::Object(_) => Some(v.clone()),
        Value::String(s) if !s.trim().is_empty() => serde_json::from_str::<Value>(s.trim()).ok(),
        _ => None,
    }
}

fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 毫秒时间戳 → UTC ISO 8601（Howard Hinnant civil_from_days 算法，零依赖）。
fn unix_ms_to_iso(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        m, d,
        rem / 3_600_000,
        (rem / 60_000) % 60,
        (rem / 1000) % 60,
        rem % 1000
    )
}

fn parse_imported_at(raw: Option<&Value>) -> String {
    let s = str_of(raw);
    if !s.is_empty() {
        return s;
    }
    unix_ms_to_iso(now_millis())
}

fn decode_user_config(raw: Option<&Value>) -> Option<Value> {
    match raw {
        Some(Value::Object(map)) => {
            if map.contains_key("sources") || map.contains_key("profiles") {
                return Some(Value::Object(map.clone()));
            }
            if let Some(inner) = map.get("user-config") {
                return decode_user_config(Some(inner));
            }
            None
        }
        other => {
            let decoded = decode_json_value(other)?;
            if decoded.get("sources").is_some() || decoded.get("profiles").is_some() {
                Some(decoded)
            } else {
                None
            }
        }
    }
}

fn sites_of(raw_json: &Value) -> Vec<String> {
    raw_json
        .get("sites")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|s| s.as_str().map(|x| x.to_string())).collect())
        .unwrap_or_default()
}

/// 把旧版 user-config 转成桌面端 AppState 补丁（对齐 _fromUserConfig）。
pub fn from_user_config(user_config: &Value, source_url: &str) -> Value {
    let mut profiles: Vec<Value> = Vec::new();
    let mut all_sites: Vec<String> = Vec::new();
    let mut all_lives: Vec<Value> = Vec::new();

    if let Some(raw_profiles) = user_config.get("profiles").and_then(|v| v.as_array()) {
        for (idx, entry) in raw_profiles.iter().enumerate() {
            let Some(map) = entry.as_object() else { continue };
            let Some(raw_json) = decode_json_value(map.get("json")) else { continue };
            let sites = sites_of(&raw_json);
            let lives = raw_json
                .get("lives")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            all_sites.extend(sites.iter().cloned());
            all_lives.extend(lives.iter().cloned());
            let id = str_of(map.get("id"));
            let id = if id.is_empty() {
                format!("legacy{}{idx}", now_millis())
            } else {
                id
            };
            let name = str_of(map.get("name"));
            let name = if name.is_empty() {
                format!("Win-Box 配置 {}", profiles.len() + 1)
            } else {
                name
            };
            let url = {
                let u = str_of(map.get("apiUrl"));
                if u.is_empty() { source_url.to_string() } else { u }
            };
            profiles.push(json!({
                "id": id,
                "name": name,
                "url": url,
                "baseUrl": "",
                "rawJson": raw_json.to_string(),
                "importedAt": parse_imported_at(map.get("importedAt")),
                "siteCount": sites.len(),
                "liveCount": lives.len(),
            }));
        }
    }

    if profiles.is_empty() {
        let sites = user_config
            .get("sources")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let lives = user_config
            .get("lives")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if !sites.is_empty() || !lives.is_empty() {
            let global = user_config.get("global").and_then(|v| v.as_object());
            let spider = global
                .and_then(|g| g.get("spider"))
                .or_else(|| user_config.get("spider"));
            let flags = global
                .and_then(|g| g.get("flags"))
                .or_else(|| user_config.get("flags"));
            let raw_json = json!({
                "sites": sites,
                "lives": lives,
                "parses": user_config.get("parses").cloned().unwrap_or_else(|| json!([])),
                "spider": spider.cloned().unwrap_or_else(|| json!("")),
                "flags": flags.cloned().unwrap_or_else(|| json!([])),
            });
            all_sites.extend(sites_of(&raw_json));
            all_lives.extend(lives);
            let legacy_url = {
                let u = str_of(user_config.get("apiUrl"));
                if u.is_empty() { source_url.to_string() } else { u }
            };
            profiles.push(json!({
                "id": format!("legacy{}", now_millis()),
                "name": "Win-Box 备份",
                "url": legacy_url,
                "baseUrl": "",
                "rawJson": raw_json.to_string(),
                "importedAt": parse_imported_at(None),
                "siteCount": sites_of(&raw_json).len(),
                "liveCount": raw_json.get("lives").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0),
            }));
        }
    }

    let active_old = str_of(user_config.get("activeProfileId"));
    let active = profiles
        .iter()
        .any(|p| p.get("id").and_then(|v| v.as_str()) == Some(active_old.as_str()))
        .then_some(active_old)
        .or_else(|| profiles.first().and_then(|p| p.get("id").and_then(|v| v.as_str())).map(|s| s.to_string()))
        .unwrap_or_default();
    let ui = user_config.get("ui").and_then(|v| v.as_object());
    let active_site_key = ui
        .and_then(|m| m.get("activeSourceKey"))
        .map(|v| str_of(Some(v)))
        .unwrap_or_default();

    json!({
        "kind": KIND,
        "version": VERSION,
        "configProfiles": profiles,
        "activeProfileId": active,
        "activeSiteKey": active_site_key,
        "sites": all_sites,
        "liveChannels": all_lives,
        "favorites": [],
        "history": [],
        "searchHistory": [],
        "netdisks": [],
    })
}

fn from_win_box(map: &Map<String, Value>) -> Result<Value, String> {
    let settings = map.get("settings").and_then(|v| v.as_object());
    let user_config = decode_user_config(settings.and_then(|m| m.get("userConfig")))
        .ok_or_else(|| "备份里缺少设置内容（settings.userConfig）".to_string())?;
    let mut result = from_user_config(&user_config, "");
    let mut drives = Vec::new();
    if let Some(tokens) = settings.and_then(|m| m.get("driveTokens")).and_then(|v| v.as_object()) {
        let at = now_millis();
        for (provider, value) in tokens {
            let provider = provider.trim();
            let cookie = str_of(Some(value));
            if provider.is_empty() || cookie.is_empty() {
                continue;
            }
            drives.push(json!({
                "provider": provider,
                "cookie": cookie,
                "updatedAt": at,
            }));
        }
    }
    if let Some(obj) = result.as_object_mut() {
        obj.insert("netdisks".into(), Value::Array(drives));
    }
    Ok(result)
}

/// 统一入口：校验备份格式并把旧版 Win-Box 备份归一为桌面端补丁。
pub fn normalize_backup(text: &str) -> Result<NormalizedBackup, String> {
    let raw: Value = serde_json::from_str(text).map_err(|e| format!("不是有效的 JSON 文件: {e}"))?;
    let map = raw.as_object().ok_or_else(|| "备份内容不是 JSON 对象".to_string())?;
    let kind = str_of(map.get("kind"));
    let format = str_of(map.get("format"));
    let app = str_of(map.get("app"));

    if kind == KIND || format == KIND {
        let version = map
            .get("version")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        if version < 1 {
            return Err("备份版本号缺失或非法".into());
        }
        if version > VERSION {
            return Err(format!("备份版本 {version} 高于当前支持的 {VERSION}，请升级软件后再导入"));
        }
        return Ok(NormalizedBackup { kind: "native".into(), native: raw });
    }
    if kind == "win-box-backup" || app == "win-box" {
        return Ok(NormalizedBackup {
            kind: "win-box".into(),
            native: from_win_box(map)?,
        });
    }
    if let Some(user_config) = decode_user_config(map.get("user-config")).or_else(|| {
        if map.contains_key("sources") || map.contains_key("profiles") {
            Some(Value::Object(map.clone()))
        } else {
            None
        }
    }) {
        return Ok(NormalizedBackup {
            kind: "user-config".into(),
            native: from_user_config(&user_config, ""),
        });
    }
    Err("不是 MisaTV 或 Win-Box 的设置备份文件".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_native_v1_and_rejects_future_version() {
        let v1 = r#"{"kind":"kniephos-backup","version":1,"settings":{"progressMemory":true}}"#;
        assert_eq!(normalize_backup(v1).unwrap().kind, "native");
        let v9 = r#"{"kind":"kniephos-backup","version":9,"settings":{}}"#;
        assert!(normalize_backup(v9).is_err());
        assert!(normalize_backup("[]").is_err());
    }

    #[test]
    fn migrates_win_box_backup_profiles_and_cookies() {
        let text = r#"{
          "kind":"win-box-backup",
          "settings":{
            "userConfig":"{\"profiles\":[{\"id\":\"p1\",\"name\":\"我的订阅\",\"apiUrl\":\"https://a\",\"json\":\"{\\\"sites\\\":[\\\"a+https://x\\\"],\\\"lives\\\":[]}\"}],\"activeProfileId\":\"p1\"}",
            "driveTokens":{"quark":"__puus=abc"}
          }
        }"#;
        let out = normalize_backup(text).unwrap();
        assert_eq!(out.kind, "win-box");
        let profiles = out.native.get("configProfiles").unwrap().as_array().unwrap();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0]["name"], "我的订阅");
        assert_eq!(profiles[0]["siteCount"], 1);
        assert_eq!(out.native["netdisks"][0]["provider"], "quark");
        assert_eq!(out.native["netdisks"][0]["cookie"], "__puus=abc");
        assert_eq!(out.native["activeProfileId"], "p1");
    }

    #[test]
    fn migrates_bare_user_config_sources() {
        let text = r#"{"sources":["csp_WeX+https://x"],"lives":[],"global":{"spider":"https://jar"}}"#;
        let out = normalize_backup(text).unwrap();
        assert_eq!(out.kind, "user-config");
        assert_eq!(out.native["sites"][0], "csp_WeX+https://x");
        let raw = out.native["configProfiles"][0]["rawJson"].as_str().unwrap();
        assert!(raw.contains("https://jar"));
    }
}
