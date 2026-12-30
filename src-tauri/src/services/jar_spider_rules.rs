//! JAR 蜘蛛识别与壳版本失配判定（对齐上游 `services/jar_spider/jar_spider.dart`）。
//!
//! - 从 ZIP 中央目录条目名识别 `.class` / `.dex` / `.so` / `.guard` / `assets/`；
//! - `looksLikeBiliFlag` 独立抽出，避免 B 站线路落到 UC 分支导致 Cookie 刷新失效；
//! - `isJarShimMissMessage` 识别订阅壳与真实实现版本失配的典型错误。

use serde_json::{json, Value};

use super::jar_payload::class_count_of_jar;

/// 上游 `isSpiderJarBytes`：ZIP 内是否含蜘蛛运行时条目。
/// 上游 `JarSpiderService.jarHasDex` 1:1 委托：只检查根目录 `classesNN.dex`。
pub fn jar_has_dex(names: &[String]) -> bool {
    let vals: Vec<Value> = names.iter().map(|n| json!(n)).collect();
    super::v371_upstream_sync_ops::dispatch_jar_has_dex(&vals)
}

pub fn is_spider_jar_bytes(bytes: &[u8]) -> bool {
    if class_count_of_jar(bytes) <= 0 {
        return false;
    }
    // 中央目录中的文件名以明文存放；大小写不敏感扫描即可覆盖条目名判定。
    // 为避免误判注释/压缩数据，只在 `PK\x01\x02` 中央目录头区间扫描。
    let mut found = false;
    for pos in 0..bytes.len().saturating_sub(46) {
        if &bytes[pos..pos + 4] != b"PK\x01\x02" {
            continue;
        }
        let name_len = u16::from_le_bytes([bytes[pos + 28], bytes[pos + 29]]) as usize;
        let start = pos + 46;
        let end = start + name_len;
        if end > bytes.len() {
            break;
        }
        let name = String::from_utf8_lossy(&bytes[start..end]).to_ascii_lowercase();
        if name.ends_with(".class")
            || name.ends_with(".dex")
            || name.ends_with(".so")
            || name.ends_with(".guard")
            || name.starts_with("assets/")
        {
            found = true;
            break;
        }
    }
    // 若中央目录头解析被 ZIP64 等变体打断，退化到整体明文扫描（仅当确为有效 ZIP）。
    if !found {
        let lower: Vec<u8> = bytes.iter().map(|b| b.to_ascii_lowercase()).collect();
        found = [&b".class"[..], b".dex", b".so", b".guard", b"assets/"]
            .iter()
            .any(|token| lower.windows(token.len()).any(|w| w == *token));
    }
    found
}

/// 上游 `isAowuShellClass`：简单类名以 `amns` 结尾或包含 `aowu`。
pub fn is_aowu_shell_class(class_name: &str) -> bool {
    let simple = class_name.replace('/', ".").rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    simple.ends_with("amns") || simple.contains("aowu")
}

/// 上游 `looksLikeBiliFlag`：线路名/失败文案是否指向哔哩哔哩。
pub fn looks_like_bili_flag(flag: &str) -> bool {
    if flag.contains("哔哩") {
        return true;
    }
    let re_b_station = regex::Regex::new(r"(?i)[Bb]\s*站").unwrap();
    if re_b_station.is_match(flag) {
        return true;
    }
    let lower = flag.to_ascii_lowercase();
    if lower.contains("bilibili") {
        return true;
    }
    regex::Regex::new(r"(^|[^a-z])bili([^a-z]|$)")
        .unwrap()
        .is_match(&lower)
}

/// 上游 `isJarShimMissMessage`：订阅壳与真实实现版本不匹配的典型错误。
pub fn is_jar_shim_miss_message(message: &str) -> bool {
    const TOKENS: &[&str] = &[
        "ClassNotFoundException", "NoClassDefFoundError", "UnsatisfiedLinkError",
        "NoSuchMethodError", "ExceptionInInitializerError", "VerifyError",
        "ShellShim", "加固壳解包失败", "app-api-verify-sign", "Empty key",
        "JSONObject text must begin", "无真实实现可加载",
    ];
    TOKENS.iter().any(|t| message.contains(t))
        || (message.contains("getSharedPreferences") && message.contains("is null"))
        || (message.contains("Spider.init") && message.contains("is null"))
}

/// 上游 `_driveProviderFromFlag` 的网盘识别（B 站判定优先于 UC）。
pub fn drive_provider_from_flag(flag: &str) -> Option<&'static str> {
    let lower = flag.to_ascii_lowercase();
    if looks_like_bili_flag(flag) {
        return Some("bili");
    }
    if regex::Regex::new(r"(^|[^0-9])115([^0-9]|$)").unwrap().is_match(flag) {
        return Some("115");
    }
    if flag.contains("迅雷") || lower.contains("xunlei") || lower.contains("thunder") {
        return Some("thunder");
    }
    if flag.contains("光鸭") || flag.contains("光雅") || lower.contains("guangya") {
        return Some("guangya");
    }
    if lower.contains("quark") || flag.contains("夸克") {
        return Some("quark");
    }
    if lower.contains("uc") || flag.contains("优汐") {
        return Some("uc");
    }
    if flag.contains("百度") || lower.contains("baidu") {
        return Some("baidu");
    }
    None
}

/// 对齐上游 `jar_cache_spec.dart::JarCacheEntry`（8cbbe638）：
/// 版本化 JAR 键 `<32位md5>[.<32位revision>]`，新包换路径避免覆盖 JVM 正在读的文件。
pub fn is_jar_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    let is_hex32 = |s: &[u8]| s.len() == 32 && s.iter().all(|b| b.is_ascii_hexdigit());
    if is_hex32(bytes) {
        return true;
    }
    bytes.len() == 65 && bytes[32] == b'.' && is_hex32(&bytes[..32]) && is_hex32(&bytes[33..])
}

pub fn jar_version_key(key: &str, revision: &str) -> String {
    if revision.trim().is_empty() {
        key.to_string()
    } else {
        format!("{key}.{}", revision.trim())
    }
}

pub fn jar_converted_key_of(base: &str) -> String {
    let stripped = base
        .rsplit_once(".v")
        .filter(|(_, suffix)| !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()))
        .map(|(head, _)| head)
        .unwrap_or(base);
    if is_jar_key(stripped) {
        stripped.to_string()
    } else {
        String::new()
    }
}

/// 解析 `<key>.jar.checked` 的内容；旧版只写时间戳或 revision 非法时回退旧路径。
pub fn jar_stamp_read(content: &str) -> Option<(String, String)> {
    let obj: Value = serde_json::from_str(content).ok()?;
    let revision = obj.get("revision")?.as_str()?.to_string();
    let etag = obj.get("etag")?.as_str()?.to_string();
    if !revision.is_empty() && !is_hex32_lower(&revision) {
        return None;
    }
    Some((revision, etag))
}

fn is_hex32_lower(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JarRefreshOutcome {
    NotModified,
    PublishNew { changed: bool },
}

/// 对齐上游 `_readOrDownload`：304 只更新日期戳，内容变化才切换 revision 并作废池。
pub fn jar_refresh_decision(cached: bool, etag: Option<&str>, old_digest: &str, new_digest: &str) -> JarRefreshOutcome {
    if etag.is_none() {
        return JarRefreshOutcome::NotModified;
    }
    JarRefreshOutcome::PublishNew {
        changed: cached && old_digest != new_digest,
    }
}

/// 上游 `JarSpider._jarSpecs / _spiderUtf8Environment / _rememberPayload / _dropStaleIndexEntries` 1:1 委托。
pub fn jar_specs(q: &Value) -> Value {
    super::v373_private_algorithm_ops::jar_specs_delegate(q)
}
pub fn spider_utf8_environment(q: &Value) -> Value {
    super::v373_private_algorithm_ops::spider_utf8_environment_delegate(q)
}
pub fn remember_payload(q: &Value) -> Value {
    super::v373_private_algorithm_ops::remember_payload_delegate(q)
}
pub fn drop_stale_index_entries(q: &Value) -> Value {
    super::v373_private_algorithm_ops::drop_stale_index_entries_delegate(q)
}

pub fn handle(q: &Value) -> Value {
    let text = q.get("text").and_then(Value::as_str).unwrap_or("");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "jarSpecs" => jar_specs(q),
        "spiderUtf8Environment" => spider_utf8_environment(q),
        "rememberPayload" => remember_payload(q),
        "dropStaleIndexEntries" => drop_stale_index_entries(q),
        "isSpiderJarBytes" => {
            let bytes: Vec<u8> = q.get("bytes").and_then(Value::as_array).unwrap_or(&vec![])
                .iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect();
            json!({ "value": is_spider_jar_bytes(&bytes) })
        }
        "isAowuShellClass" => json!({ "value": is_aowu_shell_class(text) }),
        "looksLikeBiliFlag" => json!({ "value": looks_like_bili_flag(text) }),
        "isJarShimMissMessage" => json!({ "value": is_jar_shim_miss_message(text) }),
        "driveProvider" => json!({ "provider": drive_provider_from_flag(text) }),
        "isJarKey" => json!({ "value": is_jar_key(text) }),
        "jarVersionKey" => json!({ "versionKey": jar_version_key(text, q.get("revision").and_then(Value::as_str).unwrap_or("")) }),
        "jarConvertedKeyOf" => json!({ "key": jar_converted_key_of(text) }),
        "jarStampRead" => json!({ "stamp": jar_stamp_read(text) }),
        "driveLoginGuard" => super::v355_platform_parity_ops::drive_login_guard_plan(
            q.get("flag").and_then(Value::as_str).unwrap_or(text),
            &q.get("visibleClasses").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>())
                .unwrap_or_else(|| {
                    let mut all: Vec<String> = super::v355_platform_parity_ops::DRIVE_SWITCH_CLASSES
                        .iter().map(|s| (*s).to_string()).collect();
                    for (owner, _) in super::v355_platform_parity_ops::DRIVE_LINE_FIELDS {
                        if !all.iter().any(|x| x == owner) {
                            all.push((*owner).to_string());
                        }
                    }
                    all
                }),
        ),
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_class_and_bili_flag() {
        assert!(is_aowu_shell_class("com/aowu/FooAMNS"));
        assert!(!is_aowu_shell_class("com/example/Player"));
        assert!(looks_like_bili_flag("B站解析"));
        assert!(looks_like_bili_flag("bili_cookie"));
        assert!(looks_like_bili_flag("bilibili"));
        assert!(!looks_like_bili_flag("uc网盘"));
        assert_eq!(drive_provider_from_flag("B站-UC"), Some("bili"));
    }

    #[test]
    fn shim_miss_errors() {
        assert!(is_jar_shim_miss_message("java.lang.ClassNotFoundException: com.a"));
        assert!(is_jar_shim_miss_message("Spider.init is null"));
        assert!(!is_jar_shim_miss_message("网络超时"));
    }

    #[test]
    fn spider_jar_bytes_requires_zip_with_runtime_entry() {
        assert!(!is_spider_jar_bytes(b"not a zip"));
        // 最小 ZIP：仅 EOCD，无中央目录条目
        let minimal = [b'P', b'K', 5, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert!(!is_spider_jar_bytes(&minimal));
    }

    #[test]
    fn upstream_8cbbe638_versioned_jar_cache_entry() {
        let key = "a".repeat(32);
        let rev = "b".repeat(32);
        assert!(is_jar_key(&key));
        assert!(is_jar_key(&format!("{key}.{rev}")));
        assert!(!is_jar_key("not-a-key"));
        assert_eq!(jar_version_key(&key, ""), key);
        assert_eq!(jar_version_key(&key, &rev), format!("{key}.{rev}"));
        assert_eq!(jar_converted_key_of(&format!("{key}.v1")), key);
        assert_eq!(jar_converted_key_of(&format!("{key}.{rev}.v2")), format!("{key}.{rev}"));
        assert_eq!(jar_stamp_read(&format!(r#"{{"revision":"{rev}","etag":"\"v1\""}}"#)), Some((rev.clone(), "\"v1\"".into())));
        assert_eq!(jar_stamp_read("2026-12-26T00:00:00"), None);
        assert_eq!(jar_stamp_read(r#"{"revision":"bad","etag":""}"#), None);
        assert_eq!(jar_refresh_decision(true, None, "old", "new"), JarRefreshOutcome::NotModified);
        assert_eq!(jar_refresh_decision(true, Some("\"v2\""), "old", "new"), JarRefreshOutcome::PublishNew { changed: true });
        assert_eq!(jar_refresh_decision(false, Some("\"v2\""), "", "new"), JarRefreshOutcome::PublishNew { changed: false });
    }

    #[test]
    fn drive_login_guard_action_aligns_android_shell_contract() {
        let r = handle(&json!({"action": "driveLoginGuard", "flag": "夸父原"}));
        assert_eq!(r["flipped"], true);
        assert_eq!(r["tF"], true);
        assert_eq!(r["lineFields"].as_array().unwrap().len(), 5);
        assert_eq!(r["maxLoaderHops"], 16);
    }
}
