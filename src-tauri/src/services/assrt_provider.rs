//! ASSRT（伪射手开放 API）检索与详情解析，完整对齐上游
//! `lib/services/subtitle/assrt_provider.dart`。
//!
//! 相比早期的 `subtitle.rs::parse_assrt_search`，本模块补齐了上游实测踩坑：
//!   - 400 / status!=0 / HTTP 错误给出可操作中文提示（token 无效、关键词过短）；
//!   - 同一接口兼容新旧两种 JSON 形态（`id`/`native_name` 与 `fileid`/`m_title`）；
//!   - 新格式 `m_lang` 的 `&nbsp;`、`m_subtype` 数字代号、`release_site`→`m_rl_name`；
//!   - 509 频率限制退避重试（800/1600/2400ms）；
//!   - 主关键词空结果等 800ms 重试一次；退化关键词只留真能对上中文剧名的条目；
//!   - `sub/detail` 解析 `status`/`errmsg` 与 `filelist` 包内直链（免整包解压）。

use std::time::Duration;

use regex::Regex;
use serde_json::Value;

pub const ASSRT_API_BASE: &str = "https://api.assrt.net/v1";
pub const ASSRT_PROVIDER_ID: &str = "assrt";
pub const ASSRT_PROVIDER_NAME: &str = "assrt（伪射手，需 token）";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssrtHit {
    pub id: String,
    pub title: String,
    pub language: String,
    pub format: String,
    pub subname: String,
    pub detail: String,
    pub episode_hint: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssrtDetailInfo {
    pub url: String,
    pub filename: String,
    /// 包内直链（onthefly，免解压；取不到为空）。
    pub direct: String,
    pub direct_name: String,
}

fn str_field(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn re(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}

fn assrt_error(json: &Value, status: i64) -> String {
    let errmsg = str_field(json.get("errmsg"));
    if !errmsg.is_empty() {
        return errmsg;
    }
    let msg = str_field(json.get("error").and_then(|e| e.get("msg")));
    if !msg.is_empty() {
        return msg;
    }
    format!("错误码 {status}")
}

/// 把 ASSRT 库异常翻译成用户可执行的中文提示（对齐上游 catch 分支）。
pub fn assrt_error_hint(msg: &str) -> String {
    let lower = msg.to_ascii_lowercase();
    if lower.contains("token") {
        return "assrt token 无效或已过期，请到「配置 → 外挂字幕」重新填写后重试".into();
    }
    if lower.contains("词")
        || lower.contains("长度")
        || lower.contains("keyword")
        || lower.contains("101")
    {
        return "assrt 要求搜索词至少 3 个字符，当前剧名过短，可手动补充剧集/全名再搜".into();
    }
    format!("assrt 检索失败：{msg}")
}

/// 解析 `/sub/search` 响应，兼容新旧两种 JSON 形态。
pub fn parse_assrt_search(body: &str, status_code: u16) -> Result<Vec<AssrtHit>, String> {
    if status_code == 400 {
        return Err("关键词过短（assrt 要求搜索词 ≥3 个字符）".into());
    }
    if status_code != 200 {
        return Err(format!("assrt 服务错误 HTTP {status_code}"));
    }
    let json: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return Ok(Vec::new()),
    };
    if let Some(code) = json.get("status").and_then(Value::as_i64) {
        if code != 0 {
            return Err(assrt_error(&json, code));
        }
    }
    let subs = match json.get("sub").and_then(|s| s.get("subs")) {
        Some(Value::Array(a)) => a,
        _ => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for raw in subs {
        let Some(obj) = raw.as_object() else { continue };
        let id = str_field(raw.get("id"));
        let id = if id.is_empty() {
            str_field(raw.get("fileid"))
        } else {
            id
        };
        if id.is_empty() {
            continue;
        }
        let native_name = str_field(raw.get("native_name"));
        let m_title = str_field(raw.get("m_title"));
        let m_title_bot = str_field(raw.get("m_title_bot"));
        let video_name = {
            let old = str_field(raw.get("videoname"));
            if old.is_empty() {
                str_field(raw.get("m_videoname"))
            } else {
                old
            }
        };
        let sub_name = str_field(raw.get("sub_name"));
        let display_name = [&native_name, &m_title_bot, &m_title, &video_name, &sub_name]
            .into_iter()
            .find(|s| !s.is_empty() && s.as_str() != "不知道")
            .cloned()
            .unwrap_or_default();
        if display_name.is_empty() {
            continue;
        }
        let lang_desc = match raw.get("lang") {
            Some(Value::Object(_)) => str_field(raw.get("lang").and_then(|l| l.get("desc"))),
            _ => str_field(raw.get("m_lang")).replace("&nbsp;", " ").trim().to_string(),
        };
        let site = {
            let s = str_field(raw.get("release_site"));
            if s.is_empty() {
                str_field(raw.get("m_rl_name"))
            } else {
                s
            }
        };
        let sub_type = str_field(raw.get("subtype"));
        let m_sub_type = str_field(raw.get("m_subtype"));
        let is_digit = re(r"^\d+$").map(|r| r.is_match(&sub_type)).unwrap_or(false);
        let format = if is_digit {
            m_sub_type
        } else if !sub_type.is_empty() {
            sub_type
        } else {
            m_sub_type
        };
        let hint_video = if video_name.is_empty() {
            display_name.clone()
        } else {
            video_name.clone()
        };
        let _ = obj;
        out.push(AssrtHit {
            id,
            title: display_name,
            language: lang_desc,
            format: format.to_ascii_lowercase(),
            subname: hint_video.clone(),
            detail: site,
            episode_hint: episode_of(&hint_video),
        });
    }
    Ok(out)
}

/// 从发布名里取集号（`...S01E03...` → `3`；空串表示整片/合集包）。
pub fn episode_of(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if let Some(r) = re(r"s\d{1,2}[\s._-]*e(\d{1,3})") {
        if let Some(c) = r.captures(&lower) {
            if let Some(m) = c.get(1) {
                return m.as_str().parse::<u32>().unwrap_or(0).to_string();
            }
        }
    }
    if let Some(r) = re(r"(?:^|[^a-z])e(?:p)?[\s._-]*(\d{1,3})(?:[^0-9]|$)") {
        if let Some(c) = r.captures(&lower) {
            if let Some(m) = c.get(1) {
                return m.as_str().parse::<u32>().unwrap_or(0).to_string();
            }
        }
    }
    if let Some(r) = re(r"第[\s._-]*(\d{1,3})[\s._-]*[集话]") {
        if let Some(c) = r.captures(name) {
            if let Some(m) = c.get(1) {
                return m.as_str().parse::<u32>().unwrap_or(0).to_string();
            }
        }
    }
    String::new()
}

/// 退化关键词的结果过滤：中文剧名（≥2 汉字）必须真能对上候选标题，
/// 英文剧名不做过滤（避免误杀 `Dangerous Animals` 里的 `Animals`）。
pub fn filter_relevant(hits: &[AssrtHit], target_title: &str, query_title: &str, raw_name: &str) -> Vec<AssrtHit> {
    let mut cjk = std::collections::BTreeSet::new();
    if let Some(r) = re(r"[\u{4e00}-\u{9fff}]{2,}") {
        for source in [target_title, query_title, raw_name] {
            for m in r.find_iter(source) {
                let t = m.as_str().trim();
                if !t.is_empty() {
                    cjk.insert(t.to_string());
                }
            }
        }
    }
    if cjk.is_empty() {
        return hits.to_vec();
    }
    hits.iter()
        .filter(|c| {
            let hay = format!("{} {} {}", c.title, c.subname, c.detail);
            cjk.iter().any(|k| hay.contains(k))
        })
        .cloned()
        .collect()
}

/// 解析 `/sub/detail` 响应（含 `filelist` 包内直链与 status/errmsg 错误）。
pub fn parse_assrt_detail(body: &str, status_code: u16) -> Result<AssrtDetailInfo, String> {
    if status_code == 400 {
        return Err("关键词过短（assrt 要求搜索词 ≥3 个字符）".into());
    }
    if status_code != 200 {
        return Err(format!("assrt 服务错误 HTTP {status_code}"));
    }
    let json: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return Ok(AssrtDetailInfo::default()),
    };
    if let Some(code) = json.get("status").and_then(Value::as_i64) {
        if code != 0 {
            return Err(assrt_error(&json, code));
        }
    }
    let subs = match json.get("sub").and_then(|s| s.get("subs")) {
        Some(Value::Array(a)) if !a.is_empty() => a,
        _ => return Ok(AssrtDetailInfo::default()),
    };
    let Some(first) = subs[0].as_object() else {
        return Ok(AssrtDetailInfo::default());
    };
    let url = str_field(first.get("url"));
    let filename = str_field(first.get("filename"));
    let mut direct = String::new();
    let mut direct_name = String::new();
    if let Some(Value::Array(files)) = first.get("filelist") {
        for f in files {
            let Some(obj) = f.as_object() else { continue };
            let f_name = str_field(f.get("f"));
            let f_url = str_field(f.get("url"));
            let probe = if f_name.is_empty() { &f_url } else { &f_name };
            let is_sub = re(r"(?i)\.(srt|ass|ssa|vtt|sub)$")
                .map(|r| r.is_match(probe))
                .unwrap_or(false);
            if !is_sub || f_url.is_empty() || f_url == url {
                continue;
            }
            direct_name = if f_name.is_empty() {
                f_url.rsplit('/').next().unwrap_or("").to_string()
            } else {
                f_name
            };
            direct = f_url;
            break;
        }
    }
    Ok(AssrtDetailInfo { url, filename, direct, direct_name })
}

/// 生成按「干净剧名优先」排序的检索词序列（去重、去空）。
pub fn ordered_keywords(normalized_title: &str, keywords: &[String]) -> Vec<String> {
    let mut tried = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    let mut push = |k: &str| {
        let k = k.trim();
        if !k.is_empty() && tried.insert(k.to_ascii_lowercase()) {
            out.push(k.to_string());
        }
    };
    if !normalized_title.trim().is_empty() {
        push(normalized_title);
    }
    for k in keywords {
        push(k);
    }
    out
}

/// 单次 `/sub/search`：509 限流退避重试 3 次（800/1600/2400ms）。
pub async fn assrt_search(
    client: &reqwest::Client,
    token: &str,
    keyword: &str,
) -> Result<Vec<AssrtHit>, String> {
    let url = format!(
        "{ASSRT_API_BASE}/sub/search?q={}&token={}",
        url_encode(keyword),
        url_encode(token)
    );
    let mut last_status = 0u16;
    let mut last_body = String::new();
    for attempt in 0..3 {
        let resp = tokio::time::timeout(Duration::from_secs(8), client.get(&url).send())
            .await
            .map_err(|_| "assrt 服务不可达或网络异常".to_string())?
            .map_err(|_| "assrt 服务不可达或网络异常".to_string())?;
        last_status = resp.status().as_u16();
        last_body = resp.text().await.unwrap_or_default();
        if last_status != 509 {
            return parse_assrt_search(&last_body, last_status);
        }
        if attempt < 2 {
            tokio::time::sleep(Duration::from_millis(800 * (attempt + 1))).await;
        }
    }
    Err(format!("assrt 触发频率限制 HTTP {last_status}"))
}

/// `/sub/detail` 请求（带 HTTP 状态与 4MB 上限）。
pub async fn fetch_assrt_detail(
    client: &reqwest::Client,
    token: &str,
    id: &str,
) -> Result<AssrtDetailInfo, String> {
    let url = format!(
        "{ASSRT_API_BASE}/sub/detail?id={}&token={}",
        url_encode(id),
        url_encode(token)
    );
    let resp = tokio::time::timeout(Duration::from_secs(10), client.get(&url).send())
        .await
        .map_err(|_| "assrt 详情请求超时".to_string())?
        .map_err(|e| format!("assrt 详情请求失败: {e}"))?;
    let status = resp.status().as_u16();
    let body = resp.text().await.map_err(|e| e.to_string())?;
    parse_assrt_detail(&body, status)
}

/// 上游 `searchAssrt` 完整决策：主词空重试一次、退化词中文相关性过滤、
/// 真实未收录与接口抖动给出不同提示。
pub async fn search_assrt_full(
    client: &reqwest::Client,
    token: &str,
    primary: &str,
    ordered: &[String],
    target_title: &str,
    query_title: &str,
    raw_name: &str,
) -> Result<Vec<AssrtHit>, String> {
    let mut saw_empty_primary = false;
    for kw in ordered {
        let hit = assrt_search(client, token, kw).await?;
        if hit.is_empty() && kw == primary {
            saw_empty_primary = true;
            tokio::time::sleep(Duration::from_millis(800)).await;
            let retry = assrt_search(client, token, kw).await?;
            if !retry.is_empty() {
                return Ok(retry);
            }
            continue;
        }
        if hit.is_empty() {
            continue;
        }
        if kw == primary {
            return Ok(hit);
        }
        let filtered = filter_relevant(&hit, target_title, query_title, raw_name);
        if !filtered.is_empty() {
            return Ok(filtered);
        }
    }
    if saw_empty_primary {
        return Err(format!(
            "assrt 上没搜到「{}」的字幕（接口有响应，属该片未收录；可换成别的片名再搜一次）",
            primary
        ));
    }
    Ok(Vec::new())
}

fn url_encode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_old_and_new_search_formats() {
        let old = r#"{"status":0,"sub":{"subs":[{"id":733904,"native_name":"人性本兽 Animals (2026)","videoname":"不知道","subtype":"Subrip(srt)","lang":{"desc":"英 简 繁"}}]}}"#;
        let hits = parse_assrt_search(old, 200).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "733904");
        assert_eq!(hits[0].title, "人性本兽 Animals (2026)");
        assert_eq!(hits[0].language, "英 简 繁");

        let new = r#"{"status":0,"sub":{"subs":[{"fileid":669742,"m_title":"The Odyssey (2026)/奥德赛 (2026)","m_videoname":"奥德赛.S01E03.mkv","m_subtype":"Subrip(srt)","m_lang":"英&nbsp;简","sub_name":"奥德赛.zip","m_rl_name":"发布组"}]}}"#;
        let hits2 = parse_assrt_search(new, 200).unwrap();
        assert_eq!(hits2.len(), 1);
        assert_eq!(hits2[0].id, "669742");
        assert_eq!(hits2[0].language, "英 简");
        assert_eq!(hits2[0].format, "subrip(srt)");
        assert_eq!(hits2[0].detail, "发布组");
        assert_eq!(hits2[0].episode_hint, "3");
    }

    #[test]
    fn search_status_errors_are_actionable() {
        assert!(parse_assrt_search("{}", 400).unwrap_err().contains("3 个字符"));
        let err = parse_assrt_search(r#"{"status":101,"errmsg":"invalid token"}"#, 200).unwrap_err();
        assert!(err.contains("invalid token"));
        assert!(assrt_error_hint(&err).contains("重新填写"));
    }

    #[test]
    fn detail_prefers_filelist_direct() {
        let body = r#"{"status":0,"sub":{"subs":[{"url":"https://x/a.rar","filename":"a.rar","filelist":[{"f":"readme.nfo","url":"https://x/nfo"},{"f":"a.zh.srt","url":"https://x/a.zh.srt"}]}]}}"#;
        let info = parse_assrt_detail(body, 200).unwrap();
        assert_eq!(info.url, "https://x/a.rar");
        assert_eq!(info.direct, "https://x/a.zh.srt");
        assert_eq!(info.direct_name, "a.zh.srt");
    }

    #[test]
    fn filter_relevant_keeps_only_matching_cjk() {
        let hits = vec![
            AssrtHit { id: "1".into(), title: "人性本兽 Animals (2026)".into(), ..Default::default() },
            AssrtHit { id: "2".into(), title: "Dangerous Animals".into(), ..Default::default() },
        ];
        let out = filter_relevant(&hits, "人性本兽", "人性本兽", "人性本兽 Animals");
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].id, "1");
        let english = filter_relevant(&hits, "Animals", "Animals", "Animals");
        assert_eq!(english.len(), 2);
    }

    #[test]
    fn ordered_keywords_dedup_and_primary_first() {
        let ks = ordered_keywords("枕边杀局", &["枕边杀局（臻彩）".into(), "枕边杀局".into(), "枕边".into()]);
        assert_eq!(ks, ["枕边杀局", "枕边杀局（臻彩）", "枕边"]);
    }
}
