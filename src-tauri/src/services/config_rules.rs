//! 订阅配置解析容错 + 豆瓣首页回退纯规则。
//!
//! 对齐上游 `yagami-hue/MisaTV`：
//! - `a8d4692500` ConfigParser：宽松 JSON（注释/尾随逗号/裸换行/错位引号）、
//!   base64 包裹订阅、图片末尾内嵌 base64、相对路径按 baseUrl 解析、live 别名、
//!   py_ 强制 filterable、分组标题不算坏源。
//! - `94086a31a9` js_spider：首页推荐为空时豆瓣站优先公开分类。
//!
//! 全部为无 IO 纯函数，可独立单测（绕开本机缺 dlltool 的 Tauri 链接限制）。

use base64::Engine;

/// 宽松 JSON 预处理：把常见"非标但可用"的 TVBox 订阅修成严格 JSON。
/// 不触碰字符串字面量的内部内容（含裸换行、转义、@、# 等）。
pub fn sanitize_json(input: &str) -> String {
    // 按 Unicode char 处理（不是字节），否则中文会被 UTF-8 拆成乱码。
    let s = input.trim().trim_start_matches('\u{feff}').trim();
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(s.len() + 16);
    let mut i = 0usize;
    let mut in_str = false;
    let mut escaped = false;
    // 只要看到 `,` 后面（跳过空白/注释）是 `}` 或 `]`，就删掉该逗号。
    while i < n {
        let c = chars[i];
        if in_str {
            out.push(c);
            if escaped {
                escaped = false;
                i += 1;
                continue;
            }
            if c == '\\' {
                escaped = true;
                i += 1;
                continue;
            }
            if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_str = true;
            out.push('"');
            i += 1;
            continue;
        }
        // 行注释 // 与 # ：到行尾。仅当不在字符串内。
        if c == '#' || (c == '/' && i + 1 < n && chars[i + 1] == '/') {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // 块注释 /* ... */。
        if c == '/' && i + 1 < n && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < n && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(n);
            continue;
        }
        if c == ',' {
            // 向前看：跳过空白和注释，若下一个有效字符是闭合括号则丢弃逗号。
            let mut j = i + 1;
            loop {
                while j < n && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < n && chars[j] == '#' {
                    while j < n && chars[j] != '\n' {
                        j += 1;
                    }
                    continue;
                }
                if j + 1 < n && chars[j] == '/' && chars[j + 1] == '/' {
                    while j < n && chars[j] != '\n' {
                        j += 1;
                    }
                    continue;
                }
                break;
            }
            if j < n && (chars[j] == '}' || chars[j] == ']') {
                i += 1;
                continue;
            }
            out.push(',');
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// 字符串字面量内的裸换行转义：把 `out` 中处于引号内的真实换行改成 `\n`。
/// 单独一步，避免与注释/尾随逗号处理相互干扰。
pub fn escape_raw_newlines_in_strings(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    let mut in_str = false;
    let mut escaped = false;
    while i < n {
        let c = chars[i];
        if in_str {
            if escaped {
                out.push(c);
                escaped = false;
                i += 1;
                continue;
            }
            if c == '\\' {
                out.push('\\');
                escaped = true;
                i += 1;
                continue;
            }
            if c == '"' {
                out.push('"');
                in_str = false;
                i += 1;
                continue;
            }
            if c == '\n' {
                out.push_str("\\n");
                i += 1;
                continue;
            }
            if c == '\r' {
                i += 1;
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if c == '"' {
            in_str = true;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// 正文是否像 JSON 订阅：忽略 BOM/空白，接受 `{` 或 `[` 开头。
pub fn looks_like_json_body(text: &str) -> bool {
    let t = text.trim().trim_start_matches('\u{feff}').trim_start();
    t.starts_with('{') || t.starts_with('[')
}

/// 纯 base64 订阅解码：整段是合法 base64 且解出 JSON。
pub fn decode_base64_payload(text: &str) -> Option<String> {
    let t = text.trim();
    // 直播文本 / 普通文本保持原样（这里返回 None 让调用方不解码）。
    if t.is_empty() || looks_like_json_body(t) {
        return None;
    }
    // base64 只含这些字符，且长度是 4 的倍数。
    if !t
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
        || t.len() % 4 != 0
    {
        return None;
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(t).ok()?;
    let s = String::from_utf8(bytes).ok()?;
    if looks_like_json_body(&s) {
        Some(s)
    } else {
        None
    }
}

/// 图片/二进制末尾追加的 base64 订阅：取尾部连续 base64 段解码。
pub fn decode_embedded_base64_payload(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut start = bytes.len();
    while start > 0 {
        let b = bytes[start - 1];
        if b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=' {
            start -= 1;
        } else {
            break;
        }
    }
    if start >= bytes.len() {
        return None;
    }
    let tail = &text[start..];
    decode_base64_payload(tail).and_then(|s| {
        if looks_like_json_body(&s) {
            Some(s)
        } else {
            None
        }
    })
}

/// 把相对路径按 baseUrl 解析成绝对地址，失败时原样返回。
/// baseUrl 含查询串（如 `?proxy=https://other/sub/path#x/y`）时按真实 URI 目录解析。
pub fn resolve_relative(base_url: &str, rel: &str) -> String {
    if !rel.starts_with("./") && !rel.starts_with("../") {
        return rel.to_string();
    }
    let base = match url::Url::parse(base_url) {
        Ok(u) => u,
        Err(_) => return rel.to_string(),
    };
    match base.join(rel) {
        Ok(u) => u.to_string(),
        Err(_) => rel.to_string(),
    }
}

/// 是否豆瓣推荐源：key 或 api 命中"豆瓣"，但排除普通 CMS 视频站。
pub fn is_douban_site(key: &str, api: &str, site_type: i32) -> bool {
    if site_type != 0 && key.contains("豆瓣") {
        return true;
    }
    if api.contains("Douban") || api.contains("douban") {
        return true;
    }
    // CMS 站点即使名字含"豆瓣影视"也不算推荐源。
    false
}

/// 首页推荐为空时的回退分类顺序：豆瓣站优先公开分类，再保留原首项。
/// 返回分类 id 列表（去重、最多 2 个）。
pub fn js_home_fallback_ids(is_douban: bool, class_ids: &[String]) -> Vec<String> {
    if class_ids.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    if is_douban && class_ids.first().map(|s| s.as_str()) == Some("interests") {
        for id in ["hot_gaia", "tv_hot"] {
            if class_ids.iter().any(|c| c == id) {
                out.push(id.to_string());
                break;
            }
        }
    }
    if !out.iter().any(|x| x == &class_ids[0]) {
        out.push(class_ids[0].clone());
    }
    out
}

/// 豆瓣图床域名识别（imgN.doubanio.com / qnmob*-sign.doubanio.com）。
pub fn is_douban_image_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("doubanio.com") || lower.contains("douban.com")
}

/// 上游 models/site_config.dart::TvBusCore.fromJson：订阅里的 tvbus 引擎配置。
/// `so` 非空即 hasEngine；`resp` 非空时主程序在 /tvbus 暴露给引擎取配置。
pub fn parse_tvbus_core(v: &serde_json::Value) -> serde_json::Value {
    let strv = |key: &str| v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let options: Vec<serde_json::Value> = v
        .get("option")
        .and_then(|x| x.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|it| {
                    let key = it.get("key")?.as_str()?.to_string();
                    let values: Vec<String> = it
                        .get("values")
                        .and_then(|x| x.as_array())
                        .map(|a| a.iter().filter_map(|y| y.as_str().map(String::from)).collect())
                        .unwrap_or_default();
                    Some(serde_json::json!({"key": key, "values": values}))
                })
                .collect()
        })
        .unwrap_or_default();
    let so = strv("so");
    serde_json::json!({
        "auth": strv("auth"),
        "name": strv("name"),
        "pass": strv("pass"),
        "broker": strv("broker"),
        "domain": strv("domain"),
        "resp": strv("resp"),
        "sign": strv("sign"),
        "pkg": strv("pkg"),
        "so": so,
        "key": strv("key"),
        "option": options,
        "hasEngine": !so.trim().is_empty(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_comments_and_trailing_commas() {
        let raw = r#"
        {
          // 站点
          "sites": [
            {"key":"a","type":1,"api":"http://a",},
          ],
        }
        "#;
        let clean = sanitize_json(raw);
        let v: serde_json::Value = serde_json::from_str(&clean).unwrap();
        assert_eq!(v["sites"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn sanitize_hash_comment_and_tvbox_ext() {
        let raw = "{\n # type1 聚合\n \"sites\":[{\"key\":\"a\",\"type\":1,\"api\":\"http://a\",\"ext\":\"#keep\"}]\n}";
        let clean = sanitize_json(raw);
        assert!(
            clean.contains("#keep"),
            "字符串内的 # 不能被当注释删掉: {clean}"
        );
        let v: serde_json::Value = serde_json::from_str(&clean).unwrap();
        assert_eq!(v["sites"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn escape_raw_newlines_keeps_string_content() {
        let raw = "{\"sites\":[{\"ext\":\"第一行\n第二行\"}]}";
        let clean = escape_raw_newlines_in_strings(raw);
        let v: serde_json::Value = serde_json::from_str(&clean).unwrap();
        assert!(v["sites"][0]["ext"].as_str().unwrap().contains("第一行"));
    }

    #[test]
    fn looks_like_json_body_cases() {
        assert!(looks_like_json_body("  {\"sites\":[]}"));
        assert!(looks_like_json_body("\u{feff} [{\"url\":\"http://a\"}]"));
        assert!(!looks_like_json_body("<html><body>你好</body></html>"));
    }

    #[test]
    fn decode_base64_payload_roundtrip() {
        let json = r#"{"sites":[{"key":"a","type":1,"api":"http://a"}]}"#;
        let b64 = base64::engine::general_purpose::STANDARD.encode(json);
        assert_eq!(decode_base64_payload(&b64).unwrap(), json);
        assert_eq!(decode_base64_payload("#genre#\nCCTV1,http://a.m3u8"), None);
        assert_eq!(decode_base64_payload("not-json-random-text"), None);
    }

    #[test]
    fn decode_embedded_base64_from_binary_prefix() {
        let json = r#"{"sites":[{"key":"a","type":3,"api":"csp_A"}]}"#;
        let b64 = base64::engine::general_purpose::STANDARD.encode(json);
        let body = format!("\u{0}\u{1}JFIF\u{0}\u{ffff}{b64}");
        assert_eq!(decode_embedded_base64_payload(&body).unwrap(), json);
        assert_eq!(
            decode_embedded_base64_payload("\u{0}JFIF\u{0}not-a-sub"),
            None
        );
    }

    #[test]
    fn resolve_relative_paths() {
        let base = "https://cdn.example.com/sub/99188.json";
        assert_eq!(
            resolve_relative(base, "./lib/token.json"),
            "https://cdn.example.com/sub/lib/token.json"
        );
        assert_eq!(
            resolve_relative(base, "../config.json"),
            "https://cdn.example.com/config.json"
        );
        assert_eq!(resolve_relative(base, "http://a/x"), "http://a/x");
    }

    #[test]
    fn is_douban_site_cases() {
        assert!(is_douban_site("drpy_js_豆瓣", "./js/douban.js", 3));
        assert!(is_douban_site("x", "csp_Douban", 3));
        assert!(!is_douban_site(
            "cms",
            "http://example.com/api.php/provide/vod",
            0
        ));
    }

    #[test]
    fn douban_fallback_prefers_public_categories() {
        let ids = [
            "interests".to_string(),
            "hot_gaia".to_string(),
            "tv_hot".to_string(),
        ];
        assert_eq!(js_home_fallback_ids(true, &ids), ["hot_gaia", "interests"]);
        assert_eq!(js_home_fallback_ids(false, &ids), ["interests"]);
        assert_eq!(js_home_fallback_ids(true, &ids[..1]), ["interests"]);
        assert!(js_home_fallback_ids(true, &[]).is_empty());
    }

    #[test]
    fn douban_image_url_recognition() {
        assert!(is_douban_image_url(
            "https://img9.doubanio.com/view/photo/p1.jpg"
        ));
        assert!(is_douban_image_url(
            "https://qnmob3-sign.doubanio.com/view/photo/p1.jpg"
        ));
        assert!(!is_douban_image_url("https://example.com/a.jpg"));
    }

    #[test]
    fn parse_tvbus_core_broker_and_engine() {
        let raw: serde_json::Value = serde_json::from_str(
            r#"{"broker":"http://b.test","so":"http://cdn.test/libtv.so","resp":"ok","option":[{"key":"k","values":["1","2"]}]}"#,
        ).unwrap();
        let core = parse_tvbus_core(&raw);
        assert_eq!(core["broker"], "http://b.test");
        assert_eq!(core["resp"], "ok");
        assert_eq!(core["hasEngine"], true);
        assert_eq!(core["option"][0]["values"].as_array().unwrap().len(), 2);
        assert_eq!(parse_tvbus_core(&serde_json::json!({}))["hasEngine"], false);
    }
}
