//! 猫源 `.js.md5` 脚本内容校验（对齐上游 `services/js_spider/js_spider_script.dart`）。
//!
//! 部分猫源把完整 Node bundle 以 `image/jpeg` 伪装返回，因此只校验实际文本，
//! 不看 URL 扩展名或 HTTP Content-Type；地址在错误文案里必须脱掉 userinfo。

use serde_json::{json, Value};

pub fn safe_url(url: &str) -> String {
    match reqwest::Url::parse(url) {
        Ok(mut u) => {
            if u.username().is_empty() && u.password().is_none() {
                url.to_string()
            } else {
                let _ = u.set_username("");
                let _ = u.set_password(None);
                u.to_string()
            }
        }
        Err(_) => "（地址无效）".to_string(),
    }
}

pub fn validate_cat_vod_script(raw: &str, url: &str) -> Result<String, String> {
    let text = raw.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        return Err(format!("猫源 JS 内容为空：{}", safe_url(url)));
    }
    if text.starts_with("//bb") {
        return Err("该猫源是 QuickJS 字节码，无法作为 Node 服务运行".to_string());
    }
    let lower = text.to_ascii_lowercase();
    if text.starts_with('<') || lower.starts_with("not found") {
        return Err(format!("猫源脚本地址返回了网页而不是 JS：{}", safe_url(url)));
    }
    if text.contains('\0') {
        return Err(format!("猫源脚本地址返回了二进制内容：{}", safe_url(url)));
    }
    Ok(text.to_string())
}

pub fn handle(args: &Value) -> Value {
    let raw = args.get("raw").and_then(Value::as_str).unwrap_or("");
    let url = args.get("url").and_then(Value::as_str).unwrap_or("");
    match validate_cat_vod_script(raw, url) {
        Ok(text) => json!({ "ok": true, "text": text, "error": "" }),
        Err(error) => json!({ "ok": false, "text": "", "error": error }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_node_bundle_and_rejects_junk() {
        assert_eq!(
            validate_cat_vod_script("\u{feff}const x = 1;\n", "https://a/b.js").unwrap(),
            "const x = 1;"
        );
        assert!(validate_cat_vod_script("//bb\0binary", "https://a/b.js").unwrap_err().contains("字节码"));
        assert!(validate_cat_vod_script("<html>404</html>", "https://a/b.js").unwrap_err().contains("网页"));
        assert!(validate_cat_vod_script("a\0b", "https://a/b.js").unwrap_err().contains("二进制"));
    }

    #[test]
    fn redacts_userinfo_in_error_url() {
        assert!(validate_cat_vod_script("", "https://user:pass@example.com/a.js")
            .unwrap_err()
            .contains("https://example.com/a.js"));
        assert_eq!(safe_url("not a url"), "（地址无效）");
    }
}
