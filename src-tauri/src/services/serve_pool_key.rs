//! JAR 源服务池键隔离（对齐上游 `lib/services/jar_spider/serve_pool_key.dart`）。
//!
//! AList 登录桥给同一只 JAR 源注入了登录态，必须与未登录实例分池；否则普通请求会借用
//! 带登录 Cookie 的蜘蛛实例，反之亦然。池键在 `jarKey` 后追加 `|alist-login` 段及可选后缀。

use serde_json::json;

const ALIST_LOGIN_POOL_SEGMENT: &str = "alist-login";

pub fn serve_pool_key_for_jar(jar_key: &str, alist_login_profile: bool, suffix: Option<&str>) -> String {
    let profile = if alist_login_profile {
        format!("|{ALIST_LOGIN_POOL_SEGMENT}")
    } else {
        String::new()
    };
    format!("{jar_key}{profile}{}", suffix.unwrap_or(""))
}

pub fn serve_pool_key_matches_jar_profile(
    pool_key: &str,
    jar_key: &str,
    alist_login_profile: bool,
) -> bool {
    if jar_key.is_empty() || !pool_key.starts_with(jar_key) {
        return false;
    }
    let rest = &pool_key[jar_key.len()..];
    if !rest.starts_with('|') {
        return false;
    }
    let first = rest[1..].split('|').next().unwrap_or("");
    (first == ALIST_LOGIN_POOL_SEGMENT) == alist_login_profile
}

pub fn inspect(jar_key: &str, alist_login_profile: bool, suffix: Option<&str>) -> serde_json::Value {
    let key = serve_pool_key_for_jar(jar_key, alist_login_profile, suffix);
    json!({
        "poolKey": key,
        "matches": serve_pool_key_matches_jar_profile(&key, jar_key, alist_login_profile),
        "crossProfileMatches": serve_pool_key_matches_jar_profile(&key, jar_key, !alist_login_profile),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_key_isolates_alist_login_profile() {
        let plain = serve_pool_key_for_jar("csp_AListSh", false, Some("|v1"));
        let login = serve_pool_key_for_jar("csp_AListSh", true, Some("|v2"));
        assert_eq!(plain, "csp_AListSh|v1");
        assert_eq!(login, "csp_AListSh|alist-login|v2");
        assert!(!serve_pool_key_matches_jar_profile("csp_AListSh", "csp_AListSh", false));
        assert!(serve_pool_key_matches_jar_profile(&plain, "csp_AListSh", false));
        assert!(!serve_pool_key_matches_jar_profile(&plain, "csp_AListSh", true));
        assert!(serve_pool_key_matches_jar_profile(&login, "csp_AListSh", true));
        assert!(!serve_pool_key_matches_jar_profile(&login, "csp_AListSh", false));
    }

    #[test]
    fn pool_key_rejects_other_jar_prefix() {
        assert!(!serve_pool_key_matches_jar_profile("csp_AListSh2|alist-login", "csp_AListSh", true));
        assert!(!serve_pool_key_matches_jar_profile("csp_AListSh", "csp_AListSh", true));
    }
}
