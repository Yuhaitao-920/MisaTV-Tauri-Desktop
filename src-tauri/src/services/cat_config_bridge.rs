//! 猫源配置桥（对齐上游 `lib/services/js_spider/cat_config_bridge.dart`）。
//!
//! 猫源 `/website` 配置页把网盘登录态写进 `<support>/nodecat/data_<id>/default.db.json`
//! 的 `<provider>.cookie`，猫源自己的播放链路读同一份；App 的网盘面板写的是
//! `driveAccounts`（再由 `SpiderEnv.sync` 落到 jar 系蜘蛛的文件通道）。这里只搬
//! **纯 cookie 型**网盘（quark / uc / baidu / 115），迅雷/光鸭是 token 型不处理。

use crate::models::NetdiskAccount;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const CAT_TO_APP: &[(&str, &str)] = &[
    ("quark", "quark"),
    ("uc", "uc"),
    ("baidu", "baidu"),
    ("115", "115"),
];

pub fn valid_cat_id(cat_id: &str) -> bool {
    let id = cat_id.trim();
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn db_file(support_dir: &Path, cat_id: &str) -> Option<PathBuf> {
    if !valid_cat_id(cat_id) {
        return None;
    }
    Some(
        support_dir
            .join("nodecat")
            .join(format!("data_{}", cat_id.trim().to_lowercase()))
            .join("default.db.json"),
    )
}

fn cookie_str(entry: Option<&Value>) -> String {
    match entry {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Object(map)) => map
            .get("cookie")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        _ => String::new(),
    }
}

/// 读猫源已配置的 cookie（键为 App provider 名）；文件不存在/损坏返回空表。
pub fn read_cookies(support_dir: &Path, cat_id: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Some(path) = db_file(support_dir, cat_id) else {
        return out;
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return out;
    };
    let Ok(Value::Object(root)) = serde_json::from_str::<Value>(&text) else {
        return out;
    };
    for (cat_key, app_key) in CAT_TO_APP {
        let cookie = cookie_str(root.get(*cat_key));
        if !cookie.is_empty() {
            out.insert((*app_key).to_string(), cookie);
        }
    }
    out
}

/// 把 App cookie 写进猫源 `default.db.json`，保留其余字段；空值表示解绑。
pub fn write_cookies(
    support_dir: &Path,
    cat_id: &str,
    cookies: &BTreeMap<String, String>,
) -> bool {
    let Some(path) = db_file(support_dir, cat_id) else {
        return false;
    };
    let mut root: serde_json::Map<String, Value> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let mut changed = false;
    for (app_key, cat_key) in CAT_TO_APP {
        let cookie = cookies.get(*app_key).map(|s| s.trim()).unwrap_or("").to_string();
        let mut obj = match root.get(*cat_key) {
            Some(Value::Object(m)) => m.clone(),
            _ => serde_json::Map::new(),
        };
        let current = obj.get("cookie").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if current == cookie {
            continue;
        }
        if cookie.is_empty() {
            obj.remove("cookie");
        } else {
            obj.insert("cookie".into(), Value::String(cookie));
        }
        changed = true;
        if obj.is_empty() {
            root.remove(*cat_key);
        } else {
            root.insert((*cat_key).into(), Value::Object(obj));
        }
    }
    if !changed {
        return false;
    }
    if let Some(parent) = path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    let Ok(text) = serde_json::to_string(&Value::Object(root)) else {
        return false;
    };
    std::fs::write(path, text).is_ok()
}

/// 把猫源 cookie 合并进 App `netdisks`（只覆盖非空值，不清除已有会话）。
pub fn merge_into_netdisks(
    netdisks: &mut Vec<NetdiskAccount>,
    cookies: &BTreeMap<String, String>,
) -> bool {
    let mut changed = false;
    for (provider, cookie) in cookies {
        if cookie.is_empty() {
            continue;
        }
        if let Some(acc) = netdisks.iter_mut().find(|a| a.provider == *provider) {
            if acc.cookie != *cookie {
                acc.cookie = cookie.clone();
                changed = true;
            }
        } else {
            netdisks.push(NetdiskAccount {
                provider: provider.clone(),
                session: String::new(),
                cookie: cookie.clone(),
                token: String::new(),
                nickname: String::new(),
                avatar: String::new(),
                username: String::new(),
                extra: std::collections::HashMap::new(),
            });
            changed = true;
        }
    }
    changed
}

pub fn inspect(cookies: &BTreeMap<String, String>) -> Value {
    json!({
        "providers": CAT_TO_APP.iter().map(|(_, app)| *app).collect::<Vec<_>>(),
        "imported": cookies,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cat_id_must_be_32_hex() {
        assert!(valid_cat_id("0123456789abcdef0123456789abcdef"));
        assert!(!valid_cat_id("0123456789abcdef"));
        assert!(!valid_cat_id("../../etc/passwd"));
        assert!(db_file(Path::new("C:/data"), "../../etc/passwd").is_none());
    }

    #[test]
    fn read_and_write_cookies_preserve_other_fields() {
        let dir = std::env::temp_dir().join(format!("misatv_cat_bridge_{}", std::process::id()));
        let id = "0123456789abcdef0123456789abcdef";
        let path = db_file(&dir, id).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{"quark":{"cookie":"old","qr":"session"},"other":1}"#).unwrap();

        let read = read_cookies(&dir, id);
        assert_eq!(read.get("quark").map(|s| s.as_str()), Some("old"));

        let mut to_write = BTreeMap::new();
        to_write.insert("quark".into(), "new".into());
        to_write.insert("uc".into(), "uc=1".into());
        assert!(write_cookies(&dir, id, &to_write));
        let root: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(root["quark"]["cookie"], "new");
        assert_eq!(root["quark"]["qr"], "session");
        assert_eq!(root["other"], 1);
        assert_eq!(read_cookies(&dir, id).get("uc").map(|s| s.as_str()), Some("uc=1"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn merge_updates_existing_and_adds_missing() {
        let mut accounts = vec![NetdiskAccount {
            provider: "quark".into(),
            session: String::new(),
            cookie: "old".into(),
            token: String::new(),
            nickname: String::new(),
            avatar: String::new(),
            username: String::new(),
            extra: std::collections::HashMap::new(),
        }];
        let mut cookies = BTreeMap::new();
        cookies.insert("quark".into(), "new".into());
        cookies.insert("115".into(), "ck=115".into());
        assert!(merge_into_netdisks(&mut accounts, &cookies));
        assert_eq!(accounts.len(), 2);
        assert_eq!(accounts[0].cookie, "new");
        assert_eq!(accounts[1].provider, "115");
    }
}
