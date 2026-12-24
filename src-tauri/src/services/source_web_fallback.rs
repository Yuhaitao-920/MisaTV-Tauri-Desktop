//! 来源网页白名单与 Web 兜底（对齐上游 `lib/ui/widgets/source_web_fallback.dart`）。
//!
//! 只允许已识别的公开站点首页与剧集页；绝不把通用 ext（可能是配置文件、个人令牌或脚本）
//! 交给浏览器。要求 https、无端口/用户信息/查询/片段、路径为空或 `/`。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn parse_https_root(raw: &str) -> Option<(String, String)> {
    let s = raw.trim();
    let rest = s.strip_prefix("https://")?;
    if rest.is_empty() || rest.contains(char::is_whitespace) { return None; }
    let authority_end = rest.find(|c| c == '/' || c == '?' || c == '#').unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let tail = &rest[authority_end..];
    if authority.is_empty() || authority.contains('@') || authority.contains(':') { return None; }
    if tail.starts_with('?') || tail.starts_with('#') { return None; }
    let path = tail.split(['?', '#']).next().unwrap_or("");
    if !path.is_empty() && path != "/" { return None; }
    let host = authority.to_lowercase();
    if !host.contains('.') || host.starts_with('.') || host.ends_with('.') { return None; }
    let root = format!("https://{host}");
    Some((host, root))
}

pub fn source_web_page(site: Option<&Value>, episode: Option<&str>) -> Option<String> {
    let site = site?;
    let api = s(site, "api");
    let ext = s(site, "ext");
    let first = ext.split(',').next().unwrap_or("").trim();
    let (host, root) = parse_https_root(first)?;
    if api == "csp_Czsapp" && host == "www.4kcz.com" && episode.is_none() {
        return Some(root);
    }
    if api == "csp_Jpys" && host == "www.sunnafh.com" {
        if episode.is_none() { return Some(root); }
        let ep = episode.unwrap_or("");
        let re = regex::Regex::new(r"^(\d+)\|(\d+)$").ok()?;
        let cap = re.captures(ep)?;
        return Some(format!("{}/vod/play/{}/sid/{}", root, &cap[1], &cap[2]));
    }
    None
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "sourceWebPage" => {
            let page = source_web_page(q.get("site"), q.get("episode").and_then(Value::as_str));
            json!({ "url": page, "allowed": page.is_some() })
        }
        "openOutcome" => {
            let external = q.get("externalSuccess").and_then(Value::as_bool).unwrap_or(false);
            let web = q.get("webSuccess").and_then(Value::as_bool).unwrap_or(false);
            let ok = external || web;
            json!({ "ok": ok, "toast": if ok { "" } else { "未能打开来源网页" } })
        }
        _ => json!({ "error": "unknown source_web_fallback action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whitelisted_https_roots_are_opened() {
        let cz = json!({ "api": "csp_Czsapp", "ext": "https://www.4kcz.com,token=secret" });
        assert_eq!(source_web_page(Some(&cz), None), Some("https://www.4kcz.com".into()));
        let jp = json!({ "api": "csp_Jpys", "ext": "https://www.sunnafh.com" });
        assert_eq!(source_web_page(Some(&jp), Some("12|34")), Some("https://www.sunnafh.com/vod/play/12/sid/34".into()));
        assert_eq!(source_web_page(Some(&jp), Some("bad")), None);
        let generic = json!({ "api": "csp_Any", "ext": "https://example.com" });
        assert_eq!(source_web_page(Some(&generic), None), None);
        let bad = json!({ "api": "csp_Czsapp", "ext": "http://www.4kcz.com:8080/?t=1#x" });
        assert_eq!(source_web_page(Some(&bad), None), None);
    }
}
