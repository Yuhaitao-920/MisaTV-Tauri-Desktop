//! 五类源类型适配器注册表与能力矩阵
//! （对齐上游 `services/source/source_adapter.dart` + `source_adapters.dart`）。
//!
//! 上游把 `SourceService` 中散落的 `if (site.isJsSpider) ...` 收敛到适配器，
//! 避免「首页能看、搜索报错」这类半可用状态。这里以纯判定表落地同一契约：
//! 注册表按 js → py → jar → kazumi → cms 顺序取第一个命中，CMS 兜底恒为 true。

use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFamily {
    Cms,
    Js,
    Py,
    Jar,
    Kazumi,
}

impl SourceFamily {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cms => "cms",
            Self::Js => "js",
            Self::Py => "py",
            Self::Jar => "jar",
            Self::Kazumi => "kazumi",
        }
    }

    /// 对应适配器是否具备蜘蛛直播 / action / play 链路。
    pub fn is_spider(self) -> bool {
        matches!(self, Self::Js | Self::Py | Self::Jar)
    }

    pub fn supports_action(self) -> bool {
        self.is_spider()
    }

    pub fn supports_play(self) -> bool {
        self.is_spider() || self == Self::Kazumi
    }
}

fn flag(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").trim().to_lowercase()
}

/// 与上游 `SourceBean.isJsSpider / isPySpider / isJarSpider / isKazumi` 对齐的判定。
pub fn supports_family(site: &Value, family: SourceFamily) -> bool {
    match family {
        SourceFamily::Cms => true,
        SourceFamily::Js => {
            flag(site, "isJsSpider")
                || flag(site, "jsSpider")
                || text(site, "type") == "js"
                || text(site, "spiderType") == "js"
                || text(site, "api").starts_with("js:")
        }
        SourceFamily::Py => {
            flag(site, "isPySpider")
                || flag(site, "pySpider")
                || text(site, "type") == "py"
                || text(site, "spiderType") == "py"
                || text(site, "api").starts_with("py:")
        }
        SourceFamily::Jar => {
            flag(site, "isJarSpider")
                || flag(site, "jarSpider")
                || text(site, "type") == "jar"
                || text(site, "spiderType") == "jar"
                || text(site, "api").starts_with("jar:")
                || text(site, "api").ends_with(".jar")
                || text(site, "api").contains(";md5;")
        }
        SourceFamily::Kazumi => {
            flag(site, "isKazumi")
                || flag(site, "kazumi")
                || text(site, "type") == "kazumi"
                || text(site, "spiderType") == "kazumi"
                || text(site, "api").starts_with("kazumi:")
        }
    }
}

/// 注册表按优先级取第一个命中的适配器。
pub fn resolve_family(site: &Value) -> SourceFamily {
    for family in [
        SourceFamily::Js,
        SourceFamily::Py,
        SourceFamily::Jar,
        SourceFamily::Kazumi,
        SourceFamily::Cms,
    ] {
        if supports_family(site, family) {
            return family;
        }
    }
    SourceFamily::Cms
}

/// 该源类型是否支持指定方法（home/category/detail/search/live/action/play）。
pub fn supports_method(site: &Value, method: &str) -> (bool, String) {
    let family = resolve_family(site);
    let display = s_text(site, "name");
    let ok = match method {
        "home" | "category" | "detail" | "search" => true,
        "live" => family.is_spider(),
        "action" => family.supports_action(),
        "play" => family.supports_play(),
        _ => return (false, format!("unknown method: {}", method)),
    };
    let reason = if ok {
        String::new()
    } else if method == "live" {
        format!("{} 不是蜘蛛源，无法加载直播", if display.is_empty() { "该源".into() } else { display })
    } else {
        format!("{:?} 源不支持 {}", family, method)
    };
    (ok, reason)
}

/// 单个站点的适配器能力矩阵。
pub fn source_adapter_resolve(site: &Value) -> Value {
    let family = resolve_family(site);
    let display = s_text(site, "name");
    let live_error = if family.is_spider() {
        Value::Null
    } else {
        json!(format!("{} 不是蜘蛛源，无法加载直播", display))
    };
    json!({
        "family": family.as_str(),
        "isSpider": family.is_spider(),
        "displayName": display,
        "supports": {
            "home": true,
            "category": true,
            "detail": true,
            "search": true,
            "live": family.is_spider(),
            "action": family.supports_action(),
            "play": family.supports_play(),
        },
        "liveError": live_error,
    })
}

fn s_text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

/// 批量解析与家族统计，供「源审计」使用。
pub fn source_adapter_matrix(sites: &Value) -> Value {
    let arr = sites.as_array().cloned().unwrap_or_default();
    let mut rows = Vec::new();
    let mut counts = std::collections::BTreeMap::new();
    for site in arr {
        let info = source_adapter_resolve(&site);
        *counts.entry(info["family"].as_str().unwrap_or("cms").to_string()).or_insert(0) += 1;
        rows.push(info);
    }
    let total = rows.len();
    json!({ "sites": rows, "counts": counts, "total": total })
}

/// 上游 `SourceService.decodeThunder`：`thunder://` base64 解码并剥 `AA…ZZ` 包装。
pub fn decode_thunder(raw: &str) -> String {
    let s = raw.trim();
    let Some(b64) = s.strip_prefix("thunder://").or_else(|| s.strip_prefix("THUNDER://")) else {
        return String::new();
    };
    let b64 = b64.trim();
    if b64.is_empty() {
        return String::new();
    }
    use base64::Engine;
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) else {
        return String::new();
    };
    let decoded = String::from_utf8_lossy(&bytes);
    decoded
        .strip_prefix("AA")
        .and_then(|x| x.strip_suffix("ZZ"))
        .map(|x| x.trim().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_priority_and_cms_fallback() {
        assert_eq!(resolve_family(&json!({"api": "js:file:///a.js"})), SourceFamily::Js);
        assert_eq!(resolve_family(&json!({"api": "py:file:///a.py"})), SourceFamily::Py);
        assert_eq!(resolve_family(&json!({"api": "http://x/jar;md5;abc"})), SourceFamily::Jar);
        assert_eq!(resolve_family(&json!({"isKazumi": true})), SourceFamily::Kazumi);
        assert_eq!(resolve_family(&json!({"api": "https://x/api"})), SourceFamily::Cms);
        // 多标记时按 js > py > jar > kazumi > cms 优先级。
        assert_eq!(resolve_family(&json!({"isJarSpider": true, "isJsSpider": true})), SourceFamily::Js);
    }

    #[test]
    fn capability_matrix_matches_upstream() {
        let js = source_adapter_resolve(&json!({"name": "JS源", "isJsSpider": true}));
        assert_eq!(js["supports"]["live"], true);
        assert_eq!(js["supports"]["action"], true);
        assert_eq!(js["supports"]["play"], true);
        let cms = source_adapter_resolve(&json!({"name": "CMS源"}));
        assert_eq!(cms["supports"]["live"], false);
        assert_eq!(cms["supports"]["action"], false);
        assert_eq!(cms["supports"]["play"], false);
        assert!(cms["liveError"].as_str().unwrap().contains("不是蜘蛛源"));
        let kazumi = source_adapter_resolve(&json!({"name": "K", "isKazumi": true}));
        assert_eq!(kazumi["supports"]["play"], true);
        assert_eq!(kazumi["supports"]["live"], false);
    }

    #[test]
    fn supports_method_reports_reason() {
        let (ok, reason) = supports_method(&json!({"name": "A"}), "live");
        assert_eq!(ok, false);
        assert!(reason.contains("A"));
        let (ok, _) = supports_method(&json!({"type": "jar"}), "action");
        assert_eq!(ok, true);
    }

    #[test]
    fn matrix_counts_families() {
        let r = source_adapter_matrix(&json!([
            {"api": "js:a"}, {"api": "js:b"}, {"api": "https://c"}, {"isKazumi": true}
        ]));
        assert_eq!(r["total"], 4);
        assert_eq!(r["counts"]["js"], 2);
        assert_eq!(r["counts"]["cms"], 1);
        assert_eq!(r["counts"]["kazumi"], 1);
    }

    #[test]
    fn decode_thunder_strips_aa_zz() {
        let url = "magnet:?xt=urn:btih:ABC";
        let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, format!("AA{url}ZZ"));
        assert_eq!(decode_thunder(&format!("thunder://{encoded}")), url);
        assert_eq!(decode_thunder("https://a.b/1.mp4"), "");
    }
}
