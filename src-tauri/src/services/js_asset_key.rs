//! 内置 JS 资产键换算（对齐上游 `services/js_spider/js_asset_key.dart`）。
//!
//! `assets://xxx` 与 `clan://localhost/xxx` 是 CatVod / TVBox 离线包里同一个
//! 包内资源的两种写法，都指 `assets/xxx`；必须剥掉 `;md5;xxx` 校验尾缀与
//! `?name=x` 查询串。普通 `http(s)` / `file://` 返回 None，避免把网络地址
//! 误判成内置脚本（实测 `Unsupported scheme 'assets' in URI` 8ms 失败）。

use serde_json::{json, Value};

pub fn bundle_asset_key_of(api: &str) -> Option<String> {
    let raw = api.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_ascii_lowercase();
    let relative = if lower.starts_with("assets://") {
        &raw["assets://".len()..]
    } else if lower.starts_with("clan://localhost/") {
        &raw["clan://localhost/".len()..]
    } else {
        return None;
    };
    let head = relative.split('?').next().unwrap_or("");
    let path = head.split(';').next().unwrap_or("").replace('\\', "/");
    let cleaned = path.trim_start_matches('/');
    if cleaned.is_empty() {
        return None;
    }
    Some(format!("assets/{cleaned}"))
}

pub fn handle(args: &Value) -> Value {
    let api = args.get("api").and_then(Value::as_str).unwrap_or("");
    json!({ "assetKey": bundle_asset_key_of(api) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_assets_and_clan_urls() {
        assert_eq!(
            bundle_asset_key_of("assets://bhdc/宝盒/lib/drpy2.min.js"),
            Some("assets/bhdc/宝盒/lib/drpy2.min.js".into())
        );
        assert_eq!(
            bundle_asset_key_of("clan://localhost/js/a.js;md5;abc123?name=x"),
            Some("assets/js/a.js".into())
        );
        assert_eq!(
            bundle_asset_key_of("ASSETS://lib/a.js"),
            Some("assets/lib/a.js".into())
        );
        assert_eq!(bundle_asset_key_of("https://example.com/a.js"), None);
        assert_eq!(bundle_asset_key_of("file:///a.js"), None);
        assert_eq!(bundle_asset_key_of("assets://"), None);
    }
}
