//! 内容过滤规则与家长密码（对齐 `lib/services/content_filter.dart` +
//! `lib/ui/widgets/content_filter_panel.dart` 的纯规则部分）。
//!
//! R18 / 成人内容一键屏蔽：密码只存 `<saltHex>:<sha256Hex>` 摘要，不存明文；
//! 关闭过滤与修改关键词必须验证密码；关键词去分类后缀（伦理片 → 伦理）避免
//! 分类名与条目类型字段不一致造成漏过滤；过滤只影响浏览与搜索，不删收藏/历史。

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const PASSWORD_MIN_LENGTH: usize = 4;
pub const DEFAULT_KEYWORDS: &[&str] = &[
    "R18", "18+", "18禁", "NSFW", "adult", "成人", "情色", "色情", "伦理片", "🔞",
];
pub const LEGACY_DEFAULT_KEYWORDS: &[&str] = &[
    "R18", "18+", "18禁", "NSFW", "adult", "成人", "情色", "色情", "🔞",
];
const GENRE_SUFFIXES: [&str; 4] = ["片", "剧", "区", "类"];

static SALT_SEQ: AtomicU64 = AtomicU64::new(0);

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn random_salt() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
    let seq = SALT_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id() as u64;
    sha256_hex(&format!("{nanos}:{pid}:{seq}"))
}

pub fn hash_password(password: &str, salt: Option<&str>) -> String {
    let salt = salt.unwrap_or("").to_string();
    let salt = if salt.is_empty() { random_salt() } else { salt };
    format!("{salt}:{}", sha256_hex(&format!("{salt}:{password}")))
}

/// 常量时间比较；摘要格式非法或密码错误都返回 false。
pub fn verify_password(password: &str, stored: &str) -> bool {
    let Some((salt, expected)) = stored.split_once(':') else { return false };
    if salt.is_empty() || expected.is_empty() {
        return false;
    }
    let actual = sha256_hex(&format!("{salt}:{password}"));
    let a = actual.as_bytes();
    let e = expected.to_ascii_lowercase().into_bytes();
    if a.len() != e.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(e.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn normalize_keywords(raw: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for chunk in raw {
        for part in chunk.split(|c: char| ['\r', '\n', ',', '，', '、', ';', '；'].contains(&c)) {
            let word = part.trim();
            if word.is_empty() || !seen.insert(word.to_ascii_lowercase()) {
                continue;
            }
            out.push(word.to_string());
        }
    }
    out
}

pub fn settings_from_json(raw: Option<&Value>) -> Value {
    let defaults = json!({ "enabled": false, "keywords": DEFAULT_KEYWORDS, "passwordHash": "" });
    let Some(raw) = raw.and_then(Value::as_object) else { return defaults };
    let enabled = raw.get("enabled").map(|v| match v {
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
        Value::String(t) => matches!(t.trim().to_ascii_lowercase().as_str(), "true" | "1"),
        _ => false,
    }).unwrap_or(false);
    let password_hash = raw.get("passwordHash").and_then(Value::as_str).unwrap_or("").trim().to_string();
    let Some(stored) = raw.get("keywords") else {
        return json!({ "enabled": enabled, "keywords": DEFAULT_KEYWORDS, "passwordHash": password_hash });
    };
    let words: Vec<String> = match stored {
        Value::Array(a) => a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect(),
        Value::String(t) => vec![t.clone()],
        _ => vec![],
    };
    let keywords = normalize_keywords(&words);
    let legacy = normalize_keywords(&LEGACY_DEFAULT_KEYWORDS.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let is_legacy = keywords.len() == legacy.len()
        && keywords.iter().all(|w| legacy.iter().any(|o| o.eq_ignore_ascii_case(w)));
    let final_keywords = if is_legacy {
        DEFAULT_KEYWORDS.iter().map(|s| s.to_string()).collect::<Vec<_>>()
    } else {
        keywords
    };
    json!({ "enabled": enabled, "keywords": final_keywords, "passwordHash": password_hash })
}

fn active(cfg: &Value) -> bool {
    b(cfg, "enabled")
        && cfg.get("keywords").and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false)
}

fn keywords<'a>(cfg: &'a Value) -> Vec<String> {
    cfg.get("keywords")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

fn matches_text(cfg: &Value, text: &str) -> bool {
    if !active(cfg) || text.is_empty() {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    keywords(cfg).iter().any(|k| lower.contains(&k.to_ascii_lowercase()))
}

fn matches_genre_stem(cfg: &Value, text: &str) -> bool {
    if !active(cfg) || text.is_empty() {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    for keyword in keywords(cfg) {
        let k = keyword.to_ascii_lowercase();
        for suffix in GENRE_SUFFIXES {
            if k.len() < suffix.len() + 2 || !k.ends_with(suffix) {
                continue;
            }
            let stem = &k[..k.len() - suffix.len()];
            if lower.contains(stem) {
                return true;
            }
        }
    }
    false
}

fn matches_fields(cfg: &Value, fields: &[&str]) -> bool {
    fields.iter().any(|f| matches_text(cfg, f))
}

pub fn visible_filter_group(cfg: &Value, group: &Value) -> Value {
    if !active(cfg) {
        return group.clone();
    }
    if matches_fields(cfg, &[s(group, "name"), s(group, "key")])
        || matches_genre_stem(cfg, s(group, "name"))
    {
        return Value::Null;
    }
    let values = group.get("values").and_then(Value::as_array).cloned().unwrap_or_default();
    let before = values.len();
    let kept: Vec<Value> = values
        .into_iter()
        .filter(|opt| {
            !(matches_fields(cfg, &[s(opt, "n"), s(opt, "v"), s(opt, "tab")])
                || matches_genre_stem(cfg, s(opt, "n"))
                || matches_genre_stem(cfg, s(opt, "v")))
        })
        .collect();
    if kept.is_empty() {
        return Value::Null;
    }
    if kept.len() == before {
        return group.clone();
    }
    let mut out = group.clone();
    out["values"] = json!(kept);
    out
}

pub fn visible_class(cfg: &Value, cls: &Value) -> Value {
    if !active(cfg) {
        return cls.clone();
    }
    if matches_fields(cfg, &[s(cls, "name"), s(cls, "id")]) || matches_genre_stem(cfg, s(cls, "name")) {
        return Value::Null;
    }
    let filters = cls.get("filters").and_then(Value::as_array).cloned().unwrap_or_default();
    let before = filters.len();
    let mut changed = false;
    let mut kept: Vec<Value> = Vec::new();
    for group in filters {
        let visible = visible_filter_group(cfg, &group);
        if visible.is_null() {
            changed = true;
        } else {
            changed |= visible != group;
            kept.push(visible);
        }
    }
    if !changed {
        return cls.clone();
    }
    let _ = before;
    let mut out = cls.clone();
    out["filters"] = json!(kept);
    out
}

/// 上游 `blocksClass`：分类名 / 分类 id / 类型词干命中屏蔽词。
pub fn blocks_class(cfg: &Value, cls: &Value) -> bool {
    matches_fields(cfg, &[s(cls, "name"), s(cls, "id")]) || matches_genre_stem(cfg, s(cls, "name"))
}

/// 上游 `blocksFilterOption`：筛选选项显示名 / 提交值 / 所属标签 / 类型词干。
pub fn blocks_filter_option(cfg: &Value, option: &Value) -> bool {
    matches_fields(cfg, &[s(option, "n"), s(option, "v"), s(option, "tab")])
        || matches_genre_stem(cfg, s(option, "n"))
        || matches_genre_stem(cfg, s(option, "v"))
}

/// 上游 `blocksFilterGroup`：筛选组名 / key / 类型词干。
pub fn blocks_filter_group(cfg: &Value, group: &Value) -> bool {
    matches_fields(cfg, &[s(group, "name"), s(group, "key")])
        || matches_genre_stem(cfg, s(group, "name"))
}

pub fn blocks_vod(cfg: &Value, item: &Value) -> bool {
    matches_fields(cfg, &[
        s(item, "name"), s(item, "remarks"), s(item, "type"),
        s(item, "area"), s(item, "tag"), s(item, "sourceName"),
    ]) || matches_genre_stem(cfg, s(item, "type"))
}

pub fn blocks_detail(cfg: &Value, item: &Value) -> bool {
    matches_fields(cfg, &[
        s(item, "name"), s(item, "type"), s(item, "area"),
        s(item, "actor"), s(item, "des"), s(item, "remarks"),
    ])
}

pub fn blocks_source(cfg: &Value, item: &Value) -> bool {
    matches_fields(cfg, &[s(item, "name"), s(item, "api"), s(item, "key")])
}

/// 开关门禁：开启时若未设密码需设置；关闭或修改关键词时若已设密码必须验证。
pub fn toggle_gate(q: &Value) -> Value {
    let cfg = settings_from_json(q.get("settings"));
    let enable = b(q, "enable");
    let password = s(q, "password");
    let has_password = !s(&cfg, "passwordHash").is_empty();
    let mut next = cfg.clone();
    let action = if enable {
        if has_password {
            "apply"
        } else {
            if password.trim().len() < PASSWORD_MIN_LENGTH {
                return json!({ "ok": false, "action": "needSetPassword", "error": "关闭密码至少 4 位" });
            }
            next["passwordHash"] = json!(hash_password(password, None));
            "setPasswordAndApply"
        }
    } else if !has_password {
        "apply"
    } else if !verify_password(password, s(&cfg, "passwordHash")) {
        return json!({ "ok": false, "action": "needVerifyPassword", "error": "关闭过滤需要输入密码" });
    } else {
        "apply"
    };
    next["enabled"] = json!(enable);
    json!({ "ok": true, "action": action, "settings": next })
}

pub fn edit_keywords_gate(q: &Value) -> Value {
    let cfg = settings_from_json(q.get("settings"));
    let has_password = !s(&cfg, "passwordHash").is_empty();
    if b(&cfg, "enabled") && has_password && !verify_password(s(q, "password"), s(&cfg, "passwordHash")) {
        return json!({ "ok": false, "needVerifyPassword": true });
    }
    let mut next = cfg;
    let words: Vec<String> = q.get("keywords")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    next["keywords"] = json!(normalize_keywords(&words));
    json!({ "ok": true, "needVerifyPassword": false, "settings": next })
}

pub fn handle(q: &Value) -> Value {
    let action = match q.get("action") {
        Some(Value::String(a)) => a.as_str(),
        _ => "settingsFromJson",
    };
    match action {
        "hashPassword" => json!({ "hash": hash_password(s(q, "password"), q.get("salt").and_then(Value::as_str)) }),
        "verifyPassword" => json!({ "valid": verify_password(s(q, "password"), s(q, "stored")) }),
        "normalizeKeywords" => {
            let raw: Vec<String> = q.get("keywords")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            json!({ "keywords": normalize_keywords(&raw) })
        }
        "toggleGate" => toggle_gate(q),
        "editKeywordsGate" => edit_keywords_gate(q),
        "visibleFilterGroup" => visible_filter_group(&settings_from_json(q.get("settings")), q.get("group").unwrap_or(&Value::Null)),
        "visibleClass" => visible_class(&settings_from_json(q.get("settings")), q.get("class").unwrap_or(&Value::Null)),
        "blocksClass" => json!({ "blocked": blocks_class(&settings_from_json(q.get("settings")), q.get("class").unwrap_or(&Value::Null)) }),
        "blocksFilterOption" => json!({ "blocked": blocks_filter_option(&settings_from_json(q.get("settings")), q.get("option").unwrap_or(&Value::Null)) }),
        "blocksFilterGroup" => json!({ "blocked": blocks_filter_group(&settings_from_json(q.get("settings")), q.get("group").unwrap_or(&Value::Null)) }),
        "blocksVod" => json!({ "blocked": blocks_vod(&settings_from_json(q.get("settings")), q.get("item").unwrap_or(&Value::Null)) }),
        "blocksDetail" => json!({ "blocked": blocks_detail(&settings_from_json(q.get("settings")), q.get("item").unwrap_or(&Value::Null)) }),
        "blocksSource" => json!({ "blocked": blocks_source(&settings_from_json(q.get("settings")), q.get("item").unwrap_or(&Value::Null)) }),
        _ => settings_from_json(q.get("settings")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_hash_and_verify() {
        let h = hash_password("1234", Some("abc"));
        assert!(h.starts_with("abc:"));
        assert!(verify_password("1234", &h));
        assert!(!verify_password("12345", &h));
        assert!(!verify_password("1234", "badformat"));
    }

    #[test]
    fn genre_stem_and_toggle_gate() {
        let mut cfg = settings_from_json(Some(&json!({ "enabled": true, "keywords": ["伦理片"] })));
        assert!(blocks_vod(&cfg, &json!({ "name": "某片", "type": "伦理" })));
        let group = json!({ "key": "g", "name": "类型", "values": [{ "n": "伦理", "v": "l" }, { "n": "喜剧", "v": "c" }] });
        let vg = visible_filter_group(&cfg, &group);
        assert_eq!(vg["values"].as_array().unwrap().len(), 1);
        assert_eq!(vg["values"][0]["n"], "喜剧");
        cfg["passwordHash"] = json!(hash_password("1234", Some("salt")));
        assert_eq!(toggle_gate(&json!({ "settings": cfg, "enable": false, "password": "" }))["ok"], false);
        assert_eq!(toggle_gate(&json!({ "settings": cfg, "enable": false, "password": "1234" }))["ok"], true);
        cfg["passwordHash"] = json!("");
        assert_eq!(toggle_gate(&json!({ "settings": cfg, "enable": false }))["ok"], true);
    }
}
