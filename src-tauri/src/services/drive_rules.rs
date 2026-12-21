//! 网盘/蜘蛛/JAR 纯规则层（对齐上游 yagami-hue/MisaTV 三个 Windows 修复提交）。
//!
//! 本模块只做纯计算，不读写状态、不发网络、不碰 DOM，可独立单测：
//! - `jar_cache_spec`：JAR 声明 `url;md5;HASH` 清洗（去掉 U+200E 等方向标记，
//!   否则 Windows Java 启动器把标记转问号致 dex2jar 打不开）、md5 校验、缓存键。
//! - `drive_descriptor`：集地址里的网盘描述符解析（`provider@base64(JSON)` 与嵌套信封）、
//!   短键归一、自然排序（第 2 集排第 10 集前）、分享文本 percent-decode 候选。
//! - `handoff`：切集预加载交接判定——warm token 头、manifest 首片替换、Range 解析、
//!   超范围重定向判定、缓存有效性（对齐 PlaybackStart）。

use base64::Engine;

/// 只清理解释层的方向/零宽标记，不影响 URL 路径或签名。
/// 对齐上游 JarCacheSpec._formatMarks。
const FORMAT_MARKS: &[char] = &[
    '\u{061c}', '\u{200b}', '\u{200c}', '\u{200d}', '\u{200e}', '\u{200f}', '\u{202a}',
    '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2060}', '\u{2066}', '\u{2067}',
    '\u{2068}', '\u{2069}', '\u{feff}',
];

pub fn strip_format_marks(s: &str) -> String {
    s.chars().filter(|c| !FORMAT_MARKS.contains(c)).collect()
}

fn is_md5(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// JAR 声明解析结果：`url` 为真实地址，`md5` 为清洗后的合法摘要（空=未声明/非法），
/// `legacy_key` 为原始声明（用于复用旧缓存文件）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JarCacheSpec {
    pub url: String,
    pub md5: String,
    pub legacy_key: String,
}

impl JarCacheSpec {
    /// 对齐上游 `JarCacheSpec.parse`：按 `;` 分段，找 `md5` 段，清洗方向标记，
    /// 只接受 32 位小写 hex；非法一律退回空摘要（缓存键退化为 URL 摘要）。
    pub fn parse(raw: &str) -> Self {
        let parts: Vec<&str> = raw.split(';').collect();
        let url = parts.first().unwrap_or(&"").trim().to_string();
        let mut md5 = String::new();
        let mut legacy_key = String::new();
        let mut i = 1;
        while i + 1 < parts.len() {
            if parts[i].trim().eq_ignore_ascii_case("md5") {
                let original = parts[i + 1].trim().to_lowercase();
                let cleaned = strip_format_marks(&original).trim().to_string();
                if is_md5(&cleaned) {
                    md5 = cleaned;
                    legacy_key = original;
                    break;
                }
            }
            i += 1;
        }
        Self {
            url,
            md5,
            legacy_key,
        }
    }

    /// 缓存键：声明合法 md5 用它；否则用 URL 的 md5（32 hex）。
    pub fn key(&self) -> String {
        if !self.md5.is_empty() || self.url.is_empty() {
            return self.md5.clone();
        }
        md5::compute(self.url.as_bytes())
            .0
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    /// 是否允许复用旧缓存文件：旧名只允许格式标记 + hex，长度 ≤64，
    /// 且清洗后与声明摘要一致（此时旧文件名带标记，须复制到规范名）。
    pub fn can_reuse_legacy(&self) -> bool {
        if self.md5.is_empty() || self.legacy_key == self.md5 || self.legacy_key.len() > 64 {
            return false;
        }
        strip_format_marks(&self.legacy_key) == self.md5
            && self
                .legacy_key
                .chars()
                .all(|c| c.is_ascii_hexdigit() || FORMAT_MARKS.contains(&c))
    }
}

/// 自然排序：把 `第2集` 排在 `第10集` 前。对齐上游 `compareDriveNames`。
/// 返回 std::cmp::Ordering，供 `sort_by` 直接用。
pub fn compare_drive_names(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let chunks = |s: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = String::new();
        let mut cur_digit: Option<bool> = None;
        for ch in s.chars() {
            let d = ch.is_ascii_digit();
            if cur_digit.is_some() && cur_digit != Some(d) {
                out.push(std::mem::take(&mut cur));
            }
            cur_digit = Some(d);
            cur.push(ch);
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    };
    let ca = chunks(a);
    let cb = chunks(b);
    let n = ca.len().min(cb.len());
    for i in 0..n {
        let (l, r) = (&ca[i], &cb[i]);
        match (l.parse::<u128>(), r.parse::<u128>()) {
            (Ok(ln), Ok(rn)) => {
                if ln != rn {
                    return ln.cmp(&rn);
                }
            }
            _ => {
                let ord = l.to_lowercase().cmp(&r.to_lowercase());
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
    ca.len().cmp(&cb.len())
}

/// 描述符：集地址里的 `provider@base64(JSON)`（对齐上游 DriveDescriptor）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveDescriptor {
    pub provider: String,
    pub data: serde_json::Map<String, Value>,
}

fn decode_b64_json(source: &str) -> Option<serde_json::Map<String, Value>> {
    let mut b64 = source.replace('-', "+").replace('_', "/");
    match b64.len() % 4 {
        2 => b64.push_str("=="),
        3 => b64.push('='),
        _ => {}
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
    let v: Value = serde_json::from_slice(&bytes).ok()?;
    match v {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

const DESCRIPTOR_PROVIDERS: &[&str] = &["quark", "uc", "baidu", "115", "ali", "alipan"];

/// 解析 `provider@base64(JSON)` 形态的描述符；非该形态返回 None（绝不 panic）。
pub fn parse_drive_descriptor(id: &str) -> Option<DriveDescriptor> {
    let s = id.trim();
    let (prefix, payload) = s.split_once('@')?;
    let provider = prefix.trim().to_lowercase();
    if !DESCRIPTOR_PROVIDERS.contains(&provider.as_str()) {
        return None;
    }
    if payload.is_empty()
        || !payload
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '/' | '=' | '-'))
    {
        return None;
    }
    let data = decode_b64_json(payload)?;
    Some(DriveDescriptor {
        provider: if provider == "alipan" {
            "ali".to_string()
        } else {
            provider
        },
        data,
    })
}

/// 从描述对象里取第一个非空字符串/数字字段（多字段名兼容）。
pub fn descriptor_field(data: &serde_json::Map<String, Value>, names: &[&str]) -> String {
    for name in names {
        if let Some(v) = data.get(*name) {
            match v {
                Value::String(s) if !s.trim().is_empty() => return s.trim().to_string(),
                Value::Number(n) => return n.to_string(),
                _ => {}
            }
        }
    }
    String::new()
}

/// 文本匹配候选 = 原文 + 逐层 percent-decode（≤3 轮）。
/// jar 常把分享链接塞进 `do=pan` 代理地址的 query 并 percent-encode，裸正则匹配不到。
pub fn share_text_candidates(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = text.to_string();
    for _ in 0..3 {
        if current.is_empty() {
            break;
        }
        out.push(current.clone());
        let next = percent_decode(&current);
        if next == current {
            break;
        }
        current = next;
    }
    out
}

/// 轻量 percent-decode：非法 `%` 序列时停止解析，回退原文（对齐 Uri.decodeComponent 失败语义）。
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return s.to_string();
            }
            let h = hex_val(bytes[i + 1]);
            let l = hex_val(bytes[i + 2]);
            match (h, l) {
                (Some(hi), Some(lo)) => {
                    out.push(hi * 16 + lo);
                    i += 3;
                }
                _ => return s.to_string(),
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// 夸克分享引用（对齐上游 QuarkShareRef）：pwd_id 必须有，其余可选。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QuarkShareRef {
    pub pwd_id: String,
    pub passcode: String,
    pub file_id: String,
    pub file_token: String,
    pub dir_fid: String,
    pub name: String,
    pub stoken: String,
}

fn is_plain_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn is_hex(s: &str) -> bool {
    s.len() >= 8 && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// 从文本提取夸克分享引用（对齐上游 extractQuarkShare）：
/// ① `quark@base64(JSON)` 描述符；② 集参数 JSON；③ `pan.quark.cn/s/<id>` 直链；④ CAT 壳 `~~` 串。
pub fn extract_quark_share(text: &str) -> Option<QuarkShareRef> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    // ① 描述符
    if let Some(d) = parse_drive_descriptor(t) {
        if d.provider != "quark" {
            return None;
        }
        let pwd_id = descriptor_field(&d.data, &["shareId", "pwdId", "sId"]);
        if pwd_id.is_empty() {
            return None;
        }
        let pass = descriptor_field(&d.data, &["passcode", "pwd"]);
        return Some(QuarkShareRef {
            pwd_id,
            passcode: pass,
            file_id: descriptor_field(&d.data, &["fileId", "fid", "fs_id"]),
            file_token: descriptor_field(&d.data, &["fileToken", "share_fid_token", "fid_token"]),
            dir_fid: descriptor_field(&d.data, &["pdir_fid", "pdirFid"]),
            name: descriptor_field(&d.data, &["name", "fileName", "file_name", "vodName"]),
            stoken: descriptor_field(&d.data, &["stoken"]),
        });
    }
    // ② 集参数 JSON
    if let Ok(v) = serde_json::from_str::<Value>(t) {
        if let Some(obj) = v.as_object() {
            let sid = descriptor_field(obj, &["sId", "pwd_id"]);
            if !sid.is_empty() && !sid.bytes().all(|b| b.is_ascii_digit()) && is_plain_id(&sid) {
                return Some(QuarkShareRef {
                    pwd_id: sid,
                    passcode: descriptor_field(obj, &["passcode", "pwd"]),
                    file_id: descriptor_field(obj, &["fid"]),
                    file_token: descriptor_field(obj, &["share_fid_token", "shareFidToken"]),
                    dir_fid: descriptor_field(obj, &["pdir_fid"]),
                    name: descriptor_field(obj, &["file_name", "vodName"]),
                    stoken: descriptor_field(obj, &["sToken", "stoken"]),
                });
            }
        }
    }
    // ③ 直链 pan.quark.cn/s/<id>；passcode 4 位字母数字
    let lower = t.to_lowercase();
    if let Some(pos) = lower.find("pan.quark.cn/s/") {
        let rest = &t[pos + "pan.quark.cn/s/".len()..];
        let pwd_id: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        if !pwd_id.is_empty() {
            let passcode = extract_passcode(t);
            return Some(QuarkShareRef {
                pwd_id,
                passcode,
                ..Default::default()
            });
        }
    }
    // ④ CAT 壳 `fid~~token~~pwd_id~~name`（只切前 3 段）
    if t.contains("~~") && t.len() >= 20 && !lower.starts_with("http") {
        let parts: Vec<&str> = t.splitn(4, "~~").collect();
        if parts.len() == 4 && is_hex(parts[0]) && is_hex(parts[1]) && is_plain_id(parts[2]) {
            return Some(QuarkShareRef {
                pwd_id: parts[2].to_string(),
                file_id: parts[0].to_string(),
                file_token: parts[1].to_string(),
                name: parts[3].trim().to_string(),
                ..Default::default()
            });
        }
    }
    None
}

fn extract_passcode(text: &str) -> String {
    for key in ["pwd", "password", "passcode"] {
        let needle = format!("{key}=");
        let lower = text.to_lowercase();
        if let Some(pos) = lower.find(&needle) {
            let rest = &text[pos + needle.len()..];
            let code: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric()).take(4).collect();
            if !code.is_empty() {
                return code;
            }
        }
    }
    String::new()
}

use serde_json::Value;

/// 切集交接：解析 `Range: bytes=start-end` 头，返回 (start, end_opt)。
/// 对齐 PlaybackStart.serve 的 range 正则 `^bytes=(\d+)-(\d*)$`。
pub fn parse_range(range: &str) -> Option<(u64, Option<u64>)> {
    let rest = range.strip_prefix("bytes=")?;
    let (s, e) = rest.split_once('-')?;
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if !e.is_empty() && !e.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let start = s.parse().ok()?;
    let end = if e.is_empty() { None } else { Some(e.parse().ok()?) };
    Some((start, end))
}

/// 缓存读取判定：给定总长度 length、已缓存字节 cached、请求 range 与方法，
/// 返回 (start, end) 表示可从缓存服务；None 表示应重定向回源（超出缓存范围）。
/// 对齐 PlaybackStart.serve：MP4/网盘只保存开头，超出范围交回原地址，不拼接不同版本数据。
pub fn handoff_range(
    length: u64,
    cached: u64,
    range: Option<&str>,
    is_head: bool,
) -> Option<(u64, u64)> {
    let mut start = 0u64;
    let mut end = length.saturating_sub(1);
    let has_range = range.is_some();
    if let Some(r) = range {
        let (s, e) = parse_range(r)?;
        start = s;
        if let Some(e) = e {
            end = end.min(e);
        }
        if end < start {
            return None;
        }
    }
    // 超出缓存数据范围且非 HEAD：交回原地址，避免拼接不同版本。
    if !is_head && (start >= cached || (range.is_none() && cached < length)) {
        return None;
    }
    let data_end = cached.saturating_sub(1);
    if has_range {
        end = end.min(data_end);
        if start > end {
            return None;
        }
    } else {
        end = data_end;
    }
    Some((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST: &str = "0123456789abcdef0123456789abcdef";
    const URL: &str = "https://example.org/spider.jar?signature=a+b%2Fc=";

    #[test]
    fn jar_strips_direction_marks_and_keeps_signature() {
        let raw = format!("{URL};md5;{DIGEST}\u{200e}");
        let spec = JarCacheSpec::parse(&raw);
        assert_eq!(spec.url, URL);
        assert_eq!(spec.md5, DIGEST);
        assert_eq!(spec.key(), DIGEST);
        assert!(spec.can_reuse_legacy());
        let upper = DIGEST.to_uppercase();
        let sp2 = JarCacheSpec::parse(&format!("{URL};MD5;\u{200b}{upper}\u{200f}"));
        assert_eq!(sp2.md5, DIGEST);
    }

    #[test]
    fn jar_invalid_digest_falls_back_to_url_md5() {
        let fallback = JarCacheSpec::parse(URL).key();
        for invalid in ["abc", "../x", "x?", &format!("{DIGEST}!"), ""] {
            let spec = JarCacheSpec::parse(&format!("{URL};md5;{invalid}"));
            assert!(spec.md5.is_empty());
            assert_eq!(spec.key(), fallback);
            assert_eq!(spec.key().len(), 32);
            assert!(!spec.can_reuse_legacy());
        }
    }

    #[test]
    fn jar_no_legacy_reuse_when_clean_equals_md5() {
        let spec = JarCacheSpec::parse(&format!("{URL};md5;{DIGEST}"));
        assert!(!spec.can_reuse_legacy());
    }

    #[test]
    fn natural_sort_episode_two_before_ten() {
        let mut names = vec!["第10集", "第2集", "第1集"];
        names.sort_by(|a, b| compare_drive_names(a, b));
        assert_eq!(names, vec!["第1集", "第2集", "第10集"]);
    }

    #[test]
    fn natural_sort_files_and_dirs() {
        let mut names = vec!["10.mkv", "2.mkv", "1.mkv"];
        names.sort_by(|a, b| compare_drive_names(a, b));
        assert_eq!(names, vec!["1.mkv", "2.mkv", "10.mkv"]);
    }

    #[test]
    fn parse_descriptor_prefix_form() {
        let json = serde_json::json!({"fileId":"f1","shareId":"s1"});
        let b64 = base64::engine::general_purpose::STANDARD.encode(json.to_string());
        let d = parse_drive_descriptor(&format!("quark@{b64}")).unwrap();
        assert_eq!(d.provider, "quark");
        assert_eq!(descriptor_field(&d.data, &["fileId", "fid"]), "f1");
        assert_eq!(descriptor_field(&d.data, &["shareId"]), "s1");
    }

    #[test]
    fn parse_descriptor_rejects_bad_input() {
        assert!(parse_drive_descriptor("not-a-descriptor").is_none());
        assert!(parse_drive_descriptor("unknown@YWJj").is_none());
        assert!(parse_drive_descriptor("quark@!!").is_none());
    }

    #[test]
    fn share_candidates_percent_decode() {
        let c = share_text_candidates("https://x/s/a%3Fpwd%3D123");
        assert_eq!(c.len(), 2);
        assert_eq!(c[1], "https://x/s/a?pwd=123");
    }

    #[test]
    fn share_candidates_invalid_percent_stops() {
        let c = share_text_candidates("abc%ZZdef");
        assert_eq!(c, vec!["abc%ZZdef"]);
    }

    #[test]
    fn range_parsing() {
        assert_eq!(parse_range("bytes=0-"), Some((0, None)));
        assert_eq!(parse_range("bytes=4-7"), Some((4, Some(7))));
        assert!(parse_range("bytes=-7").is_none());
        assert!(parse_range("bytes=0-x").is_none());
        assert!(parse_range("items=0-1").is_none());
    }

    #[test]
    fn handoff_serves_cached_head_then_redirects_beyond() {
        // 总长 8，只缓存开头 4 字节。
        assert_eq!(handoff_range(8, 4, Some("bytes=0-"), false), Some((0, 3)));
        assert_eq!(handoff_range(8, 4, Some("bytes=1-2"), false), Some((1, 2)));
        // 超出缓存 → 回源。
        assert_eq!(handoff_range(8, 4, Some("bytes=4-"), false), None);
        // HEAD 超出缓存同样无数据可服务。
        assert_eq!(handoff_range(8, 4, Some("bytes=4-"), true), None);
        // HEAD 落在缓存内可服务。
        assert_eq!(handoff_range(8, 4, Some("bytes=0-"), true), Some((0, 3)));
    }

    #[test]
    fn handoff_full_request_needs_full_cache() {
        assert_eq!(handoff_range(4, 4, None, false), Some((0, 3)));
        assert_eq!(handoff_range(8, 4, None, false), None);
    }

    #[test]
    fn extract_quark_from_direct_link() {
        let r = extract_quark_share("https://pan.quark.cn/s/abc123XY?pwd=4k9p").unwrap();
        assert_eq!(r.pwd_id, "abc123XY");
        assert_eq!(r.passcode, "4k9p");
    }

    #[test]
    fn extract_quark_from_json_payload() {
        let json = r#"{"sId":"shareABC","pwd":"1234","fid":"f1","share_fid_token":"tok"}"#;
        let r = extract_quark_share(json).unwrap();
        assert_eq!(r.pwd_id, "shareABC");
        assert_eq!(r.passcode, "1234");
        assert_eq!(r.file_id, "f1");
        assert_eq!(r.file_token, "tok");
    }

    #[test]
    fn extract_quark_from_cat_tilde() {
        let t = "f0fa80322caa4b579c0f89cb46004ffc~~13db5508613442d0fc3c3062d78986a4~~803858da27e1~~Ep02.mkv";
        let r = extract_quark_share(t).unwrap();
        assert_eq!(r.pwd_id, "803858da27e1");
        assert_eq!(r.file_id, "f0fa80322caa4b579c0f89cb46004ffc");
        assert_eq!(r.name, "Ep02.mkv");
    }

    #[test]
    fn extract_quark_rejects_garbage() {
        assert!(extract_quark_share("随便一段文字").is_none());
        assert!(extract_quark_share("https://example.com/video.m3u8").is_none());
    }
}
