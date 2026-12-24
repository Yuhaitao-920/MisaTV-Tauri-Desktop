//! 百度网盘分享链接识别、CAT `++` 描述串解析与 errno 中文归因
//! （对齐上游 `services/drive/baidu_native.dart`）。
//!
//! 关键契约：`shareId ++ uk ++ fs_id ++ name ++ seKey` 段序不可颠倒，
//! 段序搞反恒回 errno=-7（分享不存在）；seKey 是 base64，可能自带 `+`，
//! 因此只切前 4 个 `++` 分隔符，余下整段作为 seKey。

use regex::Regex;
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaiduShareRef {
    pub short: String,
    pub pwd: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaiduPlusFile {
    pub share_id: String,
    pub uk: String,
    pub fsid: String,
    pub name: String,
    pub sekey: String,
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid regex")
}

fn share_id_url_re() -> Regex {
    re(r"(?i)(?:pan|yun)\.baidu\.com/s/([0-9a-zA-Z_-]+)")
}
fn share_init_re() -> Regex {
    re(r#"(?i)/share/init\?[^"'\s]*?surl=([0-9a-zA-Z_-]+)"#)
}
fn share_json_surl_re() -> Regex {
    re(r#"(?i)"surl"\s*:\s*"([0-9a-zA-Z_-]{8,})""#)
}
fn pwd_re() -> Regex {
    re(r"(?i)[?&](?:pwd|password|passcode)=([0-9a-zA-Z]{4})")
}

fn unescape_json(s: &str) -> String {
    let re_u = re(r"\\u([0-9a-fA-F]{4})");
    let s = re_u.replace_all(s, |caps: &regex::Captures| {
        let code = u32::from_str_radix(caps.get(1).unwrap().as_str(), 16).unwrap_or(0);
        char::from_u32(code).map(|c| c.to_string()).unwrap_or_default()
    });
    re(r#"\\(["\\/])"#)
        .replace_all(&s, |caps: &regex::Captures| caps[1].to_string())
        .into_owned()
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(a), Some(b)) = (hexv(bytes[i + 1]), hexv(bytes[i + 2])) {
                out.push(a * 16 + b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hexv(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// 从分享链接 / `do=pan` 代理地址 / 播放描述 JSON 里取分享 id 与提取码。
pub fn extract_baidu_share(text: &str) -> Option<BaiduShareRef> {
    let candidates = share_text_candidates(text);
    for c in &candidates {
        let short = if let Some(m) = share_id_url_re().captures(c) {
            m.get(1).unwrap().as_str().to_string()
        } else if let Some(m) = share_init_re().captures(c) {
            format!("1{}", m.get(1).unwrap().as_str())
        } else if let Some(m) = share_json_surl_re().captures(c) {
            m.get(1).unwrap().as_str().to_string()
        } else {
            continue;
        };
        let pwd = pwd_re()
            .captures(c)
            .map(|m| m.get(1).unwrap().as_str().to_string())
            .unwrap_or_default();
        return Some(BaiduShareRef { short, pwd });
    }
    None
}

/// 展开 URL 编码的 episode id / `url=` 参数，避免只扫原始文本漏掉分享链接。
fn share_text_candidates(text: &str) -> Vec<String> {
    let mut out = vec![text.to_string()];
    let re_url = re(r#"(?i)(?:url|link|uri)=([^&\s"']+)"#);
    for caps in re_url.captures_iter(text) {
        let decoded = percent_decode(caps.get(1).unwrap().as_str());
        if !decoded.is_empty() && !out.contains(&decoded) {
            out.push(decoded);
        }
    }
    if text.contains('%') {
        let decoded = percent_decode(text);
        if !out.contains(&decoded) {
            out.push(decoded);
        }
    }
    out
}

/// CAT 系壳 `shareId ++ uk ++ fs_id ++ name ++ seKey`。
pub fn extract_baidu_plus(text: &str) -> Option<BaiduPlusFile> {
    let trimmed = text.trim();
    if !trimmed.contains("++") || trimmed.len() < 20 {
        return None;
    }
    if trimmed.to_ascii_lowercase().starts_with("http://")
        || trimmed.to_ascii_lowercase().starts_with("https://")
    {
        return None;
    }
    let mut cut = Vec::with_capacity(4);
    let mut from = 0usize;
    for _ in 0..4 {
        let at = trimmed[from..].find("++")? + from;
        cut.push(trimmed[from..at].trim().to_string());
        from = at + 2;
    }
    let mut sekey = trimmed[from..].trim().to_string();
    if sekey.ends_with('…') || sekey.ends_with("...") {
        sekey.pop();
        sekey = sekey.trim().to_string();
    }
    let share_id = cut[0].clone();
    let uk = cut[1].clone();
    let fsid = cut[2].clone();
    let name = cut[3].clone();
    if share_id.is_empty() || uk.is_empty() || fsid.is_empty() {
        return None;
    }
    Some(BaiduPlusFile {
        share_id,
        uk,
        fsid,
        name,
        sekey,
    })
}

/// 从播放描述 JSON 取内层文件线索（`path` 末段优先，其次 `name` / `server_filename`）。
pub fn extract_baidu_inner_name(text: &str) -> String {
    let re_path = re(r#""path"\s*:\s*"((?:[^"\\]|\\.)*)""#);
    if let Some(m) = re_path.captures(text) {
        let decoded = percent_decode(m.get(1).unwrap().as_str());
        if let Some(last) = decoded.split('/').filter(|s| !s.is_empty()).last() {
            let name = unescape_json(last);
            if !name.is_empty() {
                return name;
            }
        }
    }
    let re_name = re(r#""(?:name|server_filename)"\s*:\s*"((?:[^"\\]|\\.)*)""#);
    re_name
        .captures(text)
        .map(|m| unescape_json(m.get(1).unwrap().as_str()))
        .unwrap_or_default()
}

/// 该文本是否值得交给百度原生解链。
pub fn looks_like_baidu_share(text: &str) -> bool {
    if extract_baidu_plus(text).is_some() {
        return true;
    }
    let trimmed = text.trim_start();
    // 只有 `"surl"` 而没有完整凭据时，原生解链必定失败并白等数秒，交回蜘蛛自己解。
    if trimmed.starts_with('{') && share_json_surl_re().is_match(text) {
        return false;
    }
    if extract_baidu_share(text).is_some() {
        return true;
    }
    let re_pan_query = re(r"(?i)pan\.baidu\.com(?:/|[^0-9a-zA-Z_-]|$)");
    let re_fsid = re(r#""(?:fs_id|fileId)"\s*:\s*"?(\d+)"?"#);
    for c in share_text_candidates(text) {
        if re_pan_query.is_match(&c) && re_fsid.is_match(&c) {
            return true;
        }
    }
    false
}

/// 百度接口 errno → 人话（含 -7 段序错陷阱提示）。
pub fn baidu_errno_text(errno: i64) -> &'static str {
    match errno {
        -6 => "百度登录态失效，请到「配置→网盘绑定」重新扫码绑定百度",
        -7 => "分享参数不匹配（shareId/uk 段序或 seKey 不对）",
        -9 => "分享需要提取码（该线路未携带提取码）",
        -12 | 200025 => "提取码错误",
        105 => "分享链接不正确",
        116 => "分享不存在或已失效",
        113 => "分享已过期",
        118 => "没有下载权限",
        -20 => "需要验证码（账号被风控，请在浏览器完成验证后重试）",
        -65 => "触发频率限制，稍后重试",
        -1 | -4 => "内容违规，无法获取",
        _ => "未知错误",
    }
}

pub fn handle(args: &Value) -> Value {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("");
    let text = args.get("text").and_then(Value::as_str).unwrap_or("");
    match action {
        "errno" => {
            let code = args.get("errno").and_then(Value::as_i64).unwrap_or(0);
            json!({ "message": baidu_errno_text(code) })
        }
        "innerName" => json!({ "name": extract_baidu_inner_name(text) }),
        "plus" => match extract_baidu_plus(text) {
            Some(f) => json!({
                "shareId": f.share_id, "uk": f.uk, "fsid": f.fsid,
                "name": f.name, "sekey": f.sekey,
            }),
            None => Value::Null,
        },
        "share" => match extract_baidu_share(text) {
            Some(s) => json!({ "short": s.short, "pwd": s.pwd }),
            None => Value::Null,
        },
        _ => json!({ "looksLikeShare": looks_like_baidu_share(text) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_share_link_and_pwd() {
        let s = extract_baidu_share("https://pan.baidu.com/s/1AbCdEfGh?pwd=7k2m").unwrap();
        assert_eq!(s.short, "1AbCdEfGh");
        assert_eq!(s.pwd, "7k2m");
        assert!(looks_like_baidu_share("https://pan.baidu.com/s/1AbCdEfGh?pwd=7k2m"));
        assert!(!looks_like_baidu_share(r#"{"surl":"1AbCdEfGh"}"#));
    }

    #[test]
    fn parses_plus_descriptor_with_base64_plus_in_sekey() {
        let raw = "67698425202++1100830236519++773303697958675++A.Record.of....mp4+++/ZCBLkVQK8qM2eKG";
        let f = extract_baidu_plus(raw).unwrap();
        assert_eq!(f.share_id, "67698425202");
        assert_eq!(f.uk, "1100830236519");
        assert_eq!(f.fsid, "773303697958675");
        assert_eq!(f.sekey, "+/ZCBLkVQK8qM2eKG");
        assert!(looks_like_baidu_share(raw));
    }

    #[test]
    fn extracts_inner_name_and_errno_text() {
        assert_eq!(
            extract_baidu_inner_name(r#"{"path":"/movies/%E7%8E%8B%E5%AD%90.mp4","name":"x"}"#),
            "王子.mp4"
        );
        assert_eq!(
            extract_baidu_inner_name(r#"{"server_filename":"a\u4e2d\u6587.srt"}"#),
            "a中文.srt"
        );
        assert!(baidu_errno_text(-7).contains("段序"));
        assert_eq!(baidu_errno_text(-9), "分享需要提取码（该线路未携带提取码）");
        assert_eq!(baidu_errno_text(999), "未知错误");
    }
}
