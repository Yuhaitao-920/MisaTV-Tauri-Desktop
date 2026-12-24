//! 在线字幕检索 / 下载 / 挂载服务，对齐上游 `yagami-hue/MisaTV`
//! `lib/services/subtitle/*`（subtitle_service / subtitlecat_provider /
//! assrt_provider / custom_provider / normalize_query / subtitle_models /
//! subtitle_from_bytes / subtitle_health）。
//!
//! 纯规则函数（标题归一化、集号提取、自定义 API 解析与展开、三源 JSON/HTML
//! 解析、候选排序、字幕格式识别、质量体检）与网络层分离，便于离线单测。
//!
//! 落盘位置：`<app_data_dir>/subtitles/<安全文件名>`，包缓存
//! `<app_data_dir>/subtitles/cache/<provider>|<id>.json`。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

// ---------------------------------------------------------------------------
// 数据模型（字段与上游 camelCase 对齐）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleQuery {
    pub title: String,
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub season: Option<i32>,
    #[serde(default)]
    pub episode: Option<i32>,
    #[serde(default)]
    pub raw_name: String,
    /// 用户手动改过的检索词；非空时覆盖自动推断的剧名。
    #[serde(default)]
    pub custom_keyword: String,
}

impl SubtitleQuery {
    /// 实际用于检索的剧名：手填优先，否则切掉站点标签 / 集名 / 清晰度噪声。
    pub fn effective_title(&self) -> String {
        let custom = self.custom_keyword.trim();
        if !custom.is_empty() {
            return custom.to_string();
        }
        let source = if !self.title.trim().is_empty() {
            self.title.trim()
        } else {
            self.raw_name.trim()
        };
        let cleaned = super::subtitle_query::normalize_title(source);
        if !cleaned.is_empty() {
            return cleaned;
        }
        if !source.is_empty() {
            return source.to_string();
        }
        self.raw_name.trim().to_string()
    }

    pub fn episode_hint(&self) -> String {
        if let Some(ep) = self.episode {
            if ep > 0 {
                return ep.to_string();
            }
        }
        let src = if self.raw_name.trim().is_empty() {
            self.title.clone()
        } else {
            self.raw_name.clone()
        };
        extract_ep(&src)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleCandidate {
    pub provider_id: String,
    pub provider_name: String,
    pub id: String,
    pub title: String,
    pub language: String,
    pub format: String,
    pub download_url: String,
    #[serde(default)]
    pub subname: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub video_name: String,
    #[serde(default)]
    pub episode_hint: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleChoice {
    pub name: String,
    pub format: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleHealth {
    pub count: usize,
    pub span_sec: f64,
    pub avg_gap_sec: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleDownloadResult {
    /// 已落盘字幕绝对路径，可直接传给 mpv `sub-add`。
    pub path: String,
    pub name: String,
    pub format: String,
    /// 字幕包内条目数；>1 时前端可让用户在已落盘条目间切换。
    pub choices: Vec<SubtitleChoiceInfo>,
    pub health: SubtitleHealth,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleChoiceInfo {
    pub name: String,
    pub format: String,
    pub byte_length: usize,
}

#[derive(Debug, Clone)]
pub struct CustomSubtitleApi {
    pub id: String,
    pub name: String,
    pub url_template: String,
}

#[derive(Debug, Clone)]
pub struct CatRow {
    pub url: String,
    pub name: String,
    pub size: String,
    pub downloads: i64,
    pub languages: i64,
}

#[derive(Debug, Clone)]
pub struct CatLangRow {
    pub lang: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct CatPick {
    pub lang: String,
    pub url: String,
    pub label: String,
}

// ---------------------------------------------------------------------------
// 纯规则：标题归一化 / 集号提取（对齐 normalize_query.dart）
// ---------------------------------------------------------------------------

const CAT_BASE: &str = "https://www.subtitlecat.com";
const ASSRT_BASE: &str = "https://api.assrt.net/v1";

fn re(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}

/// `[1.9GB]`、`【L-兰香如故】` 一类的方块段，必须最先切掉。
pub fn normalize_title(name: &str) -> String {
    let block = match re(r"\[[^\]]*\]|【[^】]*】") {
        Some(r) => r,
        None => return name.trim().to_string(),
    };
    let mut title = block.replace_all(name, " ").into_owned();
    if let Some(r) = re(r"[-—–]\s*第\s*\d+\s*[集话][^(-—–]*") {
        if let Some(m) = r.find(&title) {
            title.truncate(m.start());
        }
    }
    if let Some(r) = re(r"^(.*?)[-\s]*(第\s*\d+\s*[集话]).*$") {
        if let Some(caps) = r.captures(&title) {
            title = caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        }
    } else if let Some(r) = re(r"第\s*\d+\s*[集话]") {
        if let Some(m) = r.find(&title) {
            if m.start() > 0 {
                title.truncate(m.start());
            }
        }
    }
    if let Some(r) = re(r"^(.*?)\s*[-—–]\s*([^-—–]{1,20})$") {
        if let Some(caps) = r.captures(&title) {
            let right = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            // 右侧不像集名/版本标签时不切
            if re(r"(?i)(1080|720|2160|4k|web|bd|hdr|x264|x265|mkv|mp4|国语|粤语|中字|简|繁)")
                .map(|x| x.is_match(right))
                .unwrap_or(false)
                || right.chars().count() <= 8
            {
                title = caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            }
        }
    }
    let noise = match re(
        r"(?i)(1080[pPiI]?|2160[pPiI]?|720[pPiI]?|4k|web[-_.]?dl|web[-_.]?rip|bd[-_.]?(rip|720|1080)?|blu[-_.]?ray|remux|uhd|bdmv|hdtv|h\.?264|x264|h\.?265|x265|hevc|avc|10[-_.]?bit|8[-_.]?bit|hdr(10\+?)?|dolby[-_.]?vision|dts[-_.]?hd?|truehd|atmos|dd[+p]?|eac3|ac3|aac(2\.?0)?|flac|opus|mkv|mp4b?|srt|ass|ssa|vtt|uniqp|yysubs|fnf|dmhy|简体|简体中文|繁体|繁体中文|中字|国语|粤语|双语|中英|国粤|英语|日语|韩语|[/_#].*)",
    ) {
        Some(r) => r,
        None => return title.trim().to_string(),
    };
    title = noise.replace_all(&title, " ").into_owned();
    let year = match re(r"(?i)(?:19|20)\d{2}|臻彩|真彩|国语版|粤语版|全集|完结") {
        Some(r) => r,
        None => return collapse_ws(&title),
    };
    title = year.replace_all(&title, " ").into_owned();
    let title = collapse_ws(&title);
    title
        .trim_matches(|c: char| {
            !c.is_alphanumeric() && !('\u{4e00}'..='\u{9fff}').contains(&c)
        })
        .to_string()
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 提取集号：S01E03 → 3，第11集 → 11，E05 → 5；先抹掉体积/分辨率/声道数字。
pub fn extract_ep(name: &str) -> String {
    let patterns = [
        r"(?i)(?:^|[^A-Za-z0-9])[Ss](\d{1,3})[Ee](\d{1,3})(?:[^0-9]|$)",
        r"(?i)(?:^|[^A-Za-z0-9])[Ee](\d{1,3})(?:[^0-9]|$)",
        r"第\s*(\d{1,3})\s*[集话季](?:\s*[-~]\s*第?\s*(\d{1,3})\s*[集话季])?",
        r"[（(\[]\s*第?\s*(\d{1,3})\s*[集话][）)\] ]",
    ];
    for pat in patterns {
        if let Ok(r) = Regex::new(pat) {
            for caps in r.captures_iter(name) {
                let raw = caps
                    .get(2)
                    .or_else(|| caps.get(1))
                    .map(|m| m.as_str())
                    .unwrap_or("");
                if !raw.is_empty() {
                    return raw.trim_start_matches('0').to_string();
                }
            }
        }
    }
    let block = re(r"\[[^\]]*\]|【[^】]*】")
        .map(|r| r.replace_all(name, " ").into_owned())
        .unwrap_or_else(|| name.to_string());
    let non_ep = match re(
        r"(?i)(\d+(\.\d+)?\s*[GgMm][Bb]|\d{3,4}[pPiI]|\d+\s*[Bb]it|\d+\.\d+|\d+\s*[Ff][Pp][Ss])|(dts|truehd|atmos|dd\+?|eac3|ac3|aac|flac|opus)[-_.a-z0-9]*",
    ) {
        Some(r) => r,
        None => return String::new(),
    };
    let cleaned = non_ep.replace_all(&block, " ");
    if let Ok(r) = Regex::new(r"(?:^|[^0-9A-Za-z])(\d{1,3})(?:[^0-9]|$)") {
        if let Some(c) = r.captures(&cleaned) {
            if let Some(m) = c.get(1) {
                return m.as_str().trim_start_matches('0').to_string();
            }
        }
    }
    String::new()
}

// ---------------------------------------------------------------------------
// 纯规则：自定义 API 解析与展开（对齐 custom_provider.dart）
// ---------------------------------------------------------------------------

/// 每行 `名称@https://example.com/sub?title={title}&ep={episode}`。
pub fn parse_custom_subtitle_apis(text: &str) -> Vec<CustomSubtitleApi> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut name = String::new();
        let mut template = line.to_string();
        if let Some(at) = line.rfind('@') {
            let tail = line[at + 1..].trim();
            if tail.starts_with("http://") || tail.starts_with("https://") {
                name = line[..at].trim().to_string();
                template = tail.to_string();
            }
        }
        if !(template.starts_with("http://") || template.starts_with("https://")) {
            continue;
        }
        if !seen.insert(template.clone()) {
            continue;
        }
        let label = if name.is_empty() {
            template
                .split('/')
                .nth(2)
                .unwrap_or("自定义字幕")
                .to_string()
        } else {
            name
        };
        out.push(CustomSubtitleApi {
            id: format!("custom:{}", out.len()),
            name: if label.is_empty() { "自定义字幕".into() } else { label },
            url_template: template,
        });
    }
    out
}

pub fn expand_custom_subtitle_url(template: &str, query: &SubtitleQuery) -> String {
    let raw = query.raw_name.trim();
    let source = if !query.title.trim().is_empty() {
        query.title.trim()
    } else {
        raw
    };
    let title = normalize_title(source);
    let ep = query.episode_hint();
    let repl = [
        ("{title}", title),
        ("{rawName}", if raw.is_empty() { source.to_string() } else { raw.to_string() }),
        ("{year}", query.year.map(|v| v.to_string()).unwrap_or_default()),
        ("{season}", query.season.map(|v| v.to_string()).unwrap_or_default()),
        ("{episode}", ep),
    ];
    let mut out = template.to_string();
    for (k, v) in repl {
        out = out.replace(k, &url_encode(&v));
    }
    out
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 纯规则：候选排序（中文优先 + 标题精确命中优先，稳定排序）
// ---------------------------------------------------------------------------

pub fn sort_subtitle_candidates(list: Vec<SubtitleCandidate>, title: &str) -> Vec<SubtitleCandidate> {
    let want: String = title
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let zh_re = re(r"(?i)简|繁|中文|中英|双语|zh");
    let mut rows: Vec<(usize, usize, usize, SubtitleCandidate)> = list
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            let text = format!("{} {} {}", c.language, c.detail, c.subname);
            let zh = if zh_re.as_ref().map(|r| r.is_match(&text)).unwrap_or(false) {
                0
            } else {
                1
            };
            let t: String = c
                .title
                .trim()
                .to_lowercase()
                .chars()
                .filter(|ch| !ch.is_whitespace())
                .collect();
            let exact = if !want.is_empty() && !t.is_empty() && t == want { 0 } else { 1 };
            (zh, exact, i, c)
        })
        .collect();
    rows.sort_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));
    rows.into_iter().map(|(_, _, _, c)| c).collect()
}

// ---------------------------------------------------------------------------
// 纯规则：SubtitleCat 搜索 / 详情 HTML 解析
// ---------------------------------------------------------------------------

fn decode_entities(s: &str) -> String {
    let mut out = s
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'");
    if let Ok(r) = Regex::new(r"&#(x?[0-9a-fA-F]+);") {
        out = r
            .replace_all(&out, |caps: &regex::Captures| {
                match caps.get(1) {
                    None => caps.get(0).map(|m| m.as_str().to_string()).unwrap_or_default(),
                    Some(raw_match) => {
                        let raw = raw_match.as_str();
                        let code = if raw.starts_with('x') || raw.starts_with('X') {
                            u32::from_str_radix(&raw[1..], 16).ok()
                        } else {
                            raw.parse::<u32>().ok()
                        };
                        code.and_then(char::from_u32)
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| caps.get(0).map(|m| m.as_str().to_string()).unwrap_or_default())
                    }
                }
            })
            .into_owned();
    }
    out
}

fn clean_html_text(html: &str) -> String {
    let stripped = re(r"<[^>]*>")
        .map(|r| r.replace_all(html, " ").into_owned())
        .unwrap_or_else(|| html.to_string());
    collapse_ws(&decode_entities(&stripped))
}

fn cat_abs(href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        href.to_string()
    } else {
        format!("{CAT_BASE}{}{}", if href.starts_with('/') { "" } else { "/" }, href)
    }
}

fn row_ranges(html: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    if let Ok(r) = Regex::new(r"(?is)<tr\b[^>]*>.*?</tr>") {
        for m in r.find_iter(html) {
            out.push((m.start(), m.end(), m.as_str().to_string()));
        }
    }
    out
}

fn row_html_at(rows: &[(usize, usize, String)], offset: usize) -> String {
    for (start, end, html) in rows {
        if offset >= *start && offset < *end {
            return html.clone();
        }
    }
    String::new()
}

pub fn parse_cat_search(html: &str) -> Vec<CatRow> {
    if html.is_empty() {
        return Vec::new();
    }
    let rows = row_ranges(html);
    let anchor = match re(r#"(?is)<a\b[^>]*?href\s*=\s*(?:"([^"]*)"|'([^']*)')[^>]*>(.*?)</a>"#) {
        Some(r) => r,
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    for caps in anchor.captures_iter(html) {
        let href = caps
            .get(1)
            .or_else(|| caps.get(2))
            .map(|m| m.as_str().trim())
            .unwrap_or("");
        let name = clean_html_text(caps.get(3).map(|m| m.as_str()).unwrap_or(""));
        if href.is_empty() || name.is_empty() || !href.contains("subs/") {
            continue;
        }
        if !re(r"(?i)\.html?(\?|#|$)")
            .map(|r| r.is_match(href))
            .unwrap_or(false)
        {
            continue;
        }
        let url = cat_abs(href);
        if out.iter().any(|r: &CatRow| r.url == url) {
            continue;
        }
        let row_text = clean_html_text(&row_html_at(&rows, caps.get(0).unwrap().start()));
        let num = |pat: &str| -> i64 {
            re(pat)
                .and_then(|r| r.captures(&row_text))
                .and_then(|c| c.get(1).map(|m| m.as_str()))
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(0)
        };
        let size = re(r"(?i)Size\s*([\d.]+\s*[KMG]B)")
            .and_then(|r| r.captures(&row_text))
            .and_then(|c| c.get(1).map(|m| m.as_str().trim().to_string()))
            .unwrap_or_default();
        out.push(CatRow {
            url,
            name,
            size,
            downloads: num(r"(?i)Downloads?\s*(\d+)"),
            languages: num(r"(?i)Languages?\s*(\d+)"),
        });
    }
    out
}

pub fn parse_cat_detail(html: &str) -> Vec<CatLangRow> {
    if html.is_empty() {
        return Vec::new();
    }
    let rows = row_ranges(html);
    let anchor = match re(r#"(?is)<a\b[^>]*?href\s*=\s*(?:"([^"]*)"|'([^']*)')[^>]*>(.*?)</a>"#) {
        Some(r) => r,
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    for caps in anchor.captures_iter(html) {
        let href = caps
            .get(1)
            .or_else(|| caps.get(2))
            .map(|m| m.as_str().trim())
            .unwrap_or("");
        if !re(r"(?i)\.srt(\?|$)")
            .map(|r| r.is_match(href))
            .unwrap_or(false)
        {
            continue;
        }
        let url = cat_abs(href);
        if out.iter().any(|r: &CatLangRow| r.url == url) {
            continue;
        }
        let row_html = row_html_at(&rows, caps.get(0).unwrap().start());
        let lang = re(r"(?is)<td\b[^>]*>(.*?)</td>")
            .and_then(|r| r.captures(&row_html))
            .map(|c| clean_html_text(c.get(1).map(|m| m.as_str()).unwrap_or("")))
            .unwrap_or_default();
        let lang = if lang.is_empty() {
            cat_file_name_from_url(&url)
                .strip_suffix(".srt")
                .unwrap_or(&url)
                .to_string()
        } else {
            lang
        };
        out.push(CatLangRow { lang, url });
    }
    out
}

fn cat_file_name_from_url(url: &str) -> String {
    url.split('?')
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .next()
        .unwrap_or(url)
        .to_string()
}

pub fn pick_cat_download(rows: &[CatLangRow]) -> Option<CatPick> {
    if rows.is_empty() {
        return None;
    }
    let order = [
        (r"(?i)zh-cn|chinese \(simplified\)|简体|简中", "简中"),
        (r"(?i)zh-tw|chinese \(traditional\)|繁體|繁体|繁中", "繁中"),
        (r"(?i)-zh([-_.]|$)|chinese|中文", "中文"),
        (r"(?i)-en([-_.]|$)|english|英文", "英文"),
    ];
    for (pat, label) in order {
        let r = match re(pat) {
            Some(x) => x,
            None => continue,
        };
        for row in rows {
            if r.is_match(&row.url) || r.is_match(&row.lang) {
                return Some(CatPick {
                    lang: row.lang.clone(),
                    url: row.url.clone(),
                    label: label.to_string(),
                });
            }
        }
    }
    let first = &rows[0];
    Some(CatPick {
        lang: first.lang.clone(),
        url: first.url.clone(),
        label: if first.lang.is_empty() {
            "未知语言".into()
        } else {
            first.lang.clone()
        },
    })
}

fn norm_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(c))
        .collect()
}

pub fn rank_cat_rows(rows: Vec<CatRow>, keywords: &[String], limit: usize) -> Vec<CatRow> {
    let kws: Vec<String> = keywords
        .iter()
        .map(|k| norm_text(k))
        .filter(|k| k.chars().count() >= 2)
        .collect();
    let mut scored: Vec<(i64, usize, CatRow)> = rows
        .into_iter()
        .enumerate()
        .map(|(i, r)| {
            let n = norm_text(&r.name);
            let mut score = 0i64;
            for kw in &kws {
                if n.contains(kw) {
                    score += 100;
                    if n == *kw {
                        score += 200;
                    } else if n.starts_with(kw) {
                        score += 50;
                    }
                }
            }
            score += (r.downloads / 100).min(50);
            (score, i, r)
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().take(limit).map(|(_, _, r)| r).collect()
}

// ---------------------------------------------------------------------------
// 纯规则：ASSRT 搜索 / 详情解析（兼容新旧两种 JSON 形态）
// ---------------------------------------------------------------------------

fn str_field(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn val_str(v: &Value) -> String {
    str_field(Some(v))
}

pub fn parse_assrt_search(body: &str, status_code: u16) -> Result<Vec<SubtitleCandidate>, String> {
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
    if let Some(status) = json.get("status").and_then(Value::as_i64) {
        if status != 0 {
            let msg = str_field(json.get("message"));
            return Err(if msg.is_empty() {
                format!("assrt 错误 status={status}")
            } else {
                msg
            });
        }
    }
    let subs = json
        .get("sub")
        .and_then(|s| s.get("subs"))
        .and_then(Value::as_array);
    let Some(subs) = subs else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for raw in subs {
        let Some(obj) = raw.as_object() else { continue };
        let id = str_field(obj.get("id").or_else(|| obj.get("fileid")));
        if id.is_empty() {
            continue;
        }
        let native_name = str_field(obj.get("native_name"));
        let m_title = str_field(obj.get("m_title"));
        let m_title_bot = str_field(obj.get("m_title_bot"));
        let video_name = {
            let a = str_field(obj.get("videoname"));
            let b = str_field(obj.get("m_videoname"));
            if !a.is_empty() { a } else { b }
        };
        let sub_name = str_field(obj.get("sub_name"));
        let display = [native_name, m_title_bot, m_title, video_name.clone(), sub_name]
            .into_iter()
            .find(|s| !s.is_empty() && s != "不知道")
            .unwrap_or_default();
        if display.is_empty() {
            continue;
        }
        let mLang = str_field(obj.get("m_lang")).replace("&nbsp;", " ").trim().to_string();
        let lang_desc = obj
            .get("lang")
            .and_then(|l| l.get("desc"))
            .map(val_str)
            .unwrap_or(mLang);
        let site = {
            let a = str_field(obj.get("release_site"));
            if !a.is_empty() { a } else { str_field(obj.get("m_rl_name")) }
        };
        let sub_type = str_field(obj.get("subtype"));
        let m_sub_type = str_field(obj.get("m_subtype"));
        let format = if sub_type.chars().all(|c| c.is_ascii_digit()) && !sub_type.is_empty() {
            m_sub_type
        } else if !sub_type.is_empty() {
            sub_type
        } else {
            m_sub_type
        };
        let hint_src = if !video_name.is_empty() { &video_name } else { &display };
        let episode_hint = extract_ep(hint_src);
        let subname = hint_src.to_string();
        out.push(SubtitleCandidate {
            provider_id: "assrt".into(),
            provider_name: "assrt（伪射手，需 token）".into(),
            id,
            title: display,
            language: lang_desc,
            format: format.to_lowercase(),
            download_url: String::new(),
            subname,
            detail: site,
            video_name,
            episode_hint,
        });
    }
    Ok(out)
}

/// 从自定义 API 返回的 JSON 中提取候选（数组或 data/results/subtitles/list 下）。
pub fn parse_json_candidates(
    body: &str,
    provider_id: &str,
    provider_name: &str,
    fallback_url: &str,
) -> Vec<SubtitleCandidate> {
    let json: Value = match serde_json::from_str(body.trim()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr = if let Some(a) = json.as_array() {
        Some(a)
    } else {
        ["data", "results", "subtitles", "list"]
            .iter()
            .find_map(|k| json.get(*k).and_then(Value::as_array))
    };
    let Some(arr) = arr else { return Vec::new() };
    let mut out = Vec::new();
    for (i, item) in arr.iter().enumerate() {
        let obj = match item.as_object() {
            Some(o) => o,
            None => continue,
        };
        let title = ["title", "name", "filename", "sub_name"]
            .iter()
            .find_map(|k| obj.get(*k).map(val_str).filter(|s| !s.is_empty()))
            .unwrap_or_else(|| format!("{provider_name} #{}", i + 1));
        let id = ["id", "fileid", "url", "download_url", "link"]
            .iter()
            .find_map(|k| obj.get(*k).map(val_str).filter(|s| !s.is_empty()))
            .unwrap_or_else(|| format!("{i}"));
        let download_url = ["download_url", "url", "link", "download"]
            .iter()
            .find_map(|k| obj.get(*k).map(val_str).filter(|s| s.starts_with("http")))
            .unwrap_or_default();
        let language = ["language", "lang", "desc"]
            .iter()
            .find_map(|k| obj.get(*k).map(val_str).filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "自动".into());
        let format = ["format", "ext", "subtype"]
            .iter()
            .find_map(|k| obj.get(*k).map(val_str).filter(|s| !s.is_empty()))
            .unwrap_or_else(|| subtitle_format(&download_url).to_string());
        out.push(SubtitleCandidate {
            provider_id: provider_id.to_string(),
            provider_name: provider_name.to_string(),
            id,
            title: title.clone(),
            language,
            format,
            download_url: if download_url.is_empty() {
                fallback_url.to_string()
            } else {
                download_url
            },
            subname: title.clone(),
            detail: "自定义 API".into(),
            video_name: String::new(),
            episode_hint: extract_ep(&title),
        });
    }
    out
}

// ---------------------------------------------------------------------------
// 纯规则：格式识别 / 正文清洗 / 质量体检
// ---------------------------------------------------------------------------

pub fn subtitle_format(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    let path = lower.split('?').next().unwrap_or(&lower);
    if path.ends_with(".ass") {
        "ass"
    } else if path.ends_with(".ssa") {
        "ssa"
    } else if path.ends_with(".vtt") {
        "vtt"
    } else if path.ends_with(".srt") {
        "srt"
    } else if path.ends_with(".sub") || path.ends_with(".txt") {
        "txt"
    } else if path.ends_with(".zip") {
        "zip"
    } else if path.ends_with(".gz") || path.ends_with(".gzip") {
        "gz"
    } else if path.ends_with(".rar") || path.ends_with(".7z") {
        "archive"
    } else {
        ""
    }
}

pub fn looks_like_subtitle(bytes: &[u8], text: &str) -> bool {
    if bytes.starts_with(&[0x50, 0x4b, 0x03, 0x04])
        || bytes.starts_with(&[0x1f, 0x8b])
        || bytes.starts_with(b"Rar!")
        || bytes.starts_with(b"7z\xbc\xaf")
    {
        return true;
    }
    let head = text.trim_start();
    head.starts_with("1")
        || head.starts_with("\u{feff}1")
        || head.to_ascii_lowercase().starts_with("[script info]")
        || head.to_ascii_lowercase().starts_with("webvtt")
}

/// 去掉 UTF-8 BOM，统一 CRLF；丢弃明显 HTML 错误页。
pub fn clean_subtitle_text(text: &str) -> String {
    let t = text.trim_start_matches('\u{feff}');
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("<!doctype") || lower.starts_with("<html") {
        return String::new();
    }
    t.replace("\r\n", "\n").replace('\r', "\n")
}

/// 质量体检：字幕条数 / 时间跨度 / 平均间隔（识别「AI 摘要」假字幕）。
pub fn inspect_subtitle_health(text: &str) -> SubtitleHealth {
    let times = match re(r"(\d{1,2}):(\d{2}):(\d{2})[,.](\d{1,3})\s*-->") {
        Some(r) => r,
        None => return SubtitleHealth { count: 0, span_sec: 0.0, avg_gap_sec: 0.0 },
    };
    let mut secs = Vec::new();
    for caps in times.captures_iter(text) {
        let h = caps.get(1).and_then(|m| m.as_str().parse::<f64>().ok()).unwrap_or(0.0);
        let m = caps.get(2).and_then(|m| m.as_str().parse::<f64>().ok()).unwrap_or(0.0);
        let s = caps.get(3).and_then(|m| m.as_str().parse::<f64>().ok()).unwrap_or(0.0);
        secs.push(h * 3600.0 + m * 60.0 + s);
    }
    let count = secs.len();
    if count == 0 {
        return SubtitleHealth { count: 0, span_sec: 0.0, avg_gap_sec: 0.0 };
    }
    let span = secs[count - 1] - secs[0];
    SubtitleHealth {
        count,
        span_sec: span.max(0.0),
        avg_gap_sec: if count > 1 { span / (count - 1) as f64 } else { 0.0 },
    }
}

// ---------------------------------------------------------------------------
// 网络层：并行检索 + 下载解码 + 缓存
// ---------------------------------------------------------------------------

fn client() -> reqwest::Client {
    crate::services::proxy::client_builder()
        .timeout(Duration::from_secs(12))
        .danger_accept_invalid_certs(true)
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) MisaTV/1.7.1")
        .gzip(true)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

fn package_cache() -> &'static Mutex<HashMap<String, Vec<SubtitleChoice>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<SubtitleChoice>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cache_key(c: &SubtitleCandidate) -> String {
    format!("{}|{}", c.provider_id, c.id)
}

fn cache_file(app_dir: &Path, key: &str) -> PathBuf {
    let safe: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '|' || c == '-' || c == '_' { c } else { '_' })
        .take(120)
        .collect();
    app_dir.join("subtitles").join("cache").join(format!("{safe}.json"))
}

fn read_disk_cache(app_dir: &Path, key: &str) -> Option<Vec<SubtitleChoice>> {
    let raw = std::fs::read_to_string(cache_file(app_dir, key)).ok()?;
    let v: Vec<SubtitleChoice> = serde_json::from_str(&raw).ok()?;
    if v.is_empty() { None } else { Some(v) }
}

fn write_disk_cache(app_dir: &Path, key: &str, choices: &[SubtitleChoice]) {
    if let Some(parent) = cache_file(app_dir, key).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(choices) {
        let _ = std::fs::write(cache_file(app_dir, key), json);
    }
}

pub fn cached_choices(app_dir: &Path, c: &SubtitleCandidate) -> Option<Vec<SubtitleChoice>> {
    let key = cache_key(c);
    if let Ok(guard) = package_cache().lock() {
        if let Some(hit) = guard.get(&key) {
            return Some(hit.clone());
        }
    }
    let hit = read_disk_cache(app_dir, &key)?;
    if let Ok(mut guard) = package_cache().lock() {
        guard.insert(key, hit.clone());
    }
    Some(hit)
}

fn remember_choices(app_dir: &Path, key: &str, choices: Vec<SubtitleChoice>) {
    if choices.is_empty() {
        return;
    }
    if let Ok(mut guard) = package_cache().lock() {
        if guard.len() >= 32 && !guard.contains_key(key) {
            if let Some(first) = guard.keys().next().cloned() {
                guard.remove(&first);
            }
        }
        guard.insert(key.to_string(), choices.clone());
    }
    write_disk_cache(app_dir, key, &choices);
}

async fn search_cat(query: &SubtitleQuery) -> Vec<SubtitleCandidate> {
    let kw = query.effective_title();
    if kw.is_empty() {
        return Vec::new();
    }
    let cli = client();
    let search_url = format!("{CAT_BASE}/index.php?search={}", url_encode(&kw));
    let html = match tokio::time::timeout(Duration::from_secs(12), cli.get(&search_url).send())
        .await
        .ok()
        .and_then(|r| r.ok())
    {
        Some(r) => match r.text().await {
            Ok(t) => t,
            Err(_) => return Vec::new(),
        },
        None => return Vec::new(),
    };
    let keywords: Vec<String> = vec![kw.clone(), normalize_title(&query.raw_name)]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    let rows = rank_cat_rows(parse_cat_search(&html), &keywords, 6);
    let mut out = Vec::new();
    for row in rows {
        let detail_html = match tokio::time::timeout(Duration::from_secs(10), cli.get(&row.url).send())
            .await
            .ok()
            .and_then(|r| r.ok())
        {
            Some(r) => r.text().await.unwrap_or_default(),
            None => String::new(),
        };
        let langs = parse_cat_detail(&detail_html);
        let Some(pick) = pick_cat_download(&langs) else { continue };
        let id = row
            .url
            .rsplit('/')
            .next()
            .unwrap_or(&row.url)
            .trim_end_matches(".html")
            .to_string();
        out.push(SubtitleCandidate {
            provider_id: "subtitlecat".into(),
            provider_name: "SubtitleCat（免 token）".into(),
            id,
            title: row.name.clone(),
            language: pick.label,
            format: "srt".into(),
            download_url: pick.url,
            subname: row.name.clone(),
            detail: format!("{} · {} 语言 · {} 下载", row.size, row.languages, row.downloads),
            video_name: row.name,
            episode_hint: String::new(),
        });
    }
    out
}

async fn search_assrt(query: &SubtitleQuery, token: &str) -> Vec<SubtitleCandidate> {
    let token = token.trim();
    if token.is_empty() {
        return Vec::new();
    }
    let q = super::subtitle_query::normalize_subtitle_query(
        if !query.title.trim().is_empty() { &query.title } else { &query.raw_name },
    );
    let effective = query.effective_title();
    let primary = if effective.chars().count() >= 3 {
        effective.clone()
    } else {
        q.title.clone()
    };
    if primary.chars().count() < 3 {
        return Vec::new();
    }
    let mut extra = Vec::new();
    if !query.custom_keyword.trim().is_empty() {
        extra.push(query.custom_keyword.clone());
    }
    let keywords = super::subtitle_query::candidate_keywords(&q, &extra);
    let ordered = super::assrt_provider::ordered_keywords(&primary, &keywords);
    let cli = client();
    let hits = match super::assrt_provider::search_assrt_full(
        &cli,
        token,
        &primary,
        &ordered,
        &effective,
        &query.title,
        &query.raw_name,
    )
    .await
    {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    hits.into_iter()
        .map(|h| SubtitleCandidate {
            provider_id: super::assrt_provider::ASSRT_PROVIDER_ID.into(),
            provider_name: super::assrt_provider::ASSRT_PROVIDER_NAME.into(),
            id: h.id,
            title: h.title,
            language: h.language,
            format: h.format,
            download_url: String::new(),
            subname: h.subname.clone(),
            detail: h.detail,
            video_name: h.subname,
            episode_hint: h.episode_hint,
        })
        .collect()
}

async fn search_custom(query: &SubtitleQuery, custom_apis: &str) -> Vec<SubtitleCandidate> {
    let cli = client();
    let mut out = Vec::new();
    for api in parse_custom_subtitle_apis(custom_apis) {
        let url = expand_custom_subtitle_url(&api.url_template, query);
        let resp = match tokio::time::timeout(Duration::from_secs(12), cli.get(&url).send())
            .await
            .ok()
            .and_then(|r| r.ok())
        {
            Some(r) => r,
            None => continue,
        };
        if resp.status().as_u16() != 200 {
            continue;
        }
        let bytes = match resp.bytes().await {
            Ok(b) => b,
            Err(_) => continue,
        };
        let text = String::from_utf8_lossy(&bytes);
        let trimmed = text.trim();
        if trimmed.starts_with('{') || trimmed.starts_with('[') {
            out.extend(parse_json_candidates(
                trimmed,
                &api.id,
                &api.name,
                &url,
            ));
        } else if looks_like_subtitle(&bytes, trimmed) {
            out.push(SubtitleCandidate {
                provider_id: api.id.clone(),
                provider_name: api.name.clone(),
                id: url.clone(),
                title: api.name.clone(),
                language: "自动".into(),
                format: subtitle_format(&url).to_string(),
                download_url: url.clone(),
                subname: String::new(),
                detail: "自定义 API".into(),
                video_name: String::new(),
                episode_hint: query.episode_hint(),
            });
        }
    }
    out
}

/// 三源并行检索，单源失败不影响其它源；结果按中文优先 + 标题精确命中排序。
pub async fn search_subtitles(
    query: SubtitleQuery,
    asrt_token: &str,
    custom_apis: &str,
) -> Vec<SubtitleCandidate> {
    let q1 = query.clone();
    let token = asrt_token.to_string();
    let custom = custom_apis.to_string();
    let (cat, assrt, cust) = tokio::join!(
        search_cat(&query),
        search_assrt(&q1, &token),
        search_custom(&q1, &custom),
    );
    let mut all = Vec::new();
    all.extend(cat);
    all.extend(assrt);
    all.extend(cust);
    sort_subtitle_candidates(all, &query.effective_title())
}

/// 从字节中解出一个字幕包的全部条目（纯文本 / ZIP / gzip）。
pub fn decode_subtitle_package(name_hint: &str, bytes: &[u8]) -> Result<Vec<SubtitleChoice>, String> {
    let mut out = Vec::new();
    // 1) ZIP 包（ASSRT 常见）
    if bytes.starts_with(&[0x50, 0x4b, 0x03, 0x04]) {
        let cursor = std::io::Cursor::new(bytes);
        let mut archive = zip::ZipArchive::new(cursor).map_err(|e| format!("ZIP 解压失败: {e}"))?;
        for i in 0..archive.len() {
            let mut entry = match archive.by_index(i) {
                Ok(e) => e,
                Err(_) => continue,
            };
            if entry.is_dir() {
                continue;
            }
            let entry_name = entry.name().rsplit('/').next().unwrap_or(entry.name()).to_string();
            let fmt = subtitle_format(&entry_name);
            if !matches!(fmt, "srt" | "ass" | "ssa" | "vtt" | "txt") {
                continue;
            }
            let mut buf = Vec::new();
            if std::io::Read::read_to_end(&mut entry, &mut buf).is_err() {
                continue;
            }
            let text = clean_subtitle_text(&String::from_utf8_lossy(&buf));
            if text.trim().is_empty() {
                continue;
            }
            out.push(SubtitleChoice { name: entry_name, format: fmt.to_string(), text });
        }
        if out.is_empty() {
            return Err("压缩包内没有可识别的字幕（srt/ass/ssa/vtt）".into());
        }
        // 对齐上游 subtitle/pick_entry.dart：扩展名 + 视频名 + 语言 + SDH 降权 + 集号打分。
        let opts = super::subtitle_pick_entry::PickOptions {
            video_name: name_hint.to_string(),
            ep: super::subtitle_pick_entry::ep_of(name_hint),
        };
        out.sort_by(|a, b| {
            let sa = super::subtitle_pick_entry::score_entry(&a.name, a.text.len(), &opts);
            let sb = super::subtitle_pick_entry::score_entry(&b.name, b.text.len(), &opts);
            sb.partial_cmp(&sa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.text.len().cmp(&a.text.len()))
        });
        return Ok(out);
    }
    // 2) gzip 单文件（条目名优先取头里的 FNAME，对齐上游 archive.dart::_gzName）
    if bytes.starts_with(&[0x1f, 0x8b]) {
        use std::io::Read;
        let mut dec = flate2::read::GzDecoder::new(bytes);
        let mut buf = Vec::new();
        dec.read_to_end(&mut buf).map_err(|e| format!("gzip 解压失败: {e}"))?;
        let gz_name = super::subtitle_archive::gz_name(bytes);
        let nested = super::subtitle_archive::detect_archive_kind(&buf).is_some();
        let hint = if nested {
            name_hint
        } else {
            gz_name.as_deref().unwrap_or(name_hint)
        };
        return decode_subtitle_package(hint, &buf);
    }
    // 3) RAR / 7Z / BZ2：探测本机外部解压器并挑出字幕条目（对齐上游 koni_archive 路径）
    if let Some(kind) = super::subtitle_archive::detect_archive_kind(bytes) {
        if kind.needs_external() {
            let entries = super::subtitle_archive::extract_external_archive(name_hint, bytes)?;
            let mut out: Vec<SubtitleChoice> = entries
                .into_iter()
                .map(|(name, text)| {
                    let fmt = subtitle_format(&name);
                    let fmt = if fmt.is_empty() { "srt".to_string() } else { fmt.to_string() };
                    SubtitleChoice { name, format: fmt, text }
                })
                .collect();
            let opts = super::subtitle_pick_entry::PickOptions {
                video_name: name_hint.to_string(),
                ep: super::subtitle_pick_entry::ep_of(name_hint),
            };
            out.sort_by(|a, b| {
                let sa = super::subtitle_pick_entry::score_entry(&a.name, a.text.len(), &opts);
                let sb = super::subtitle_pick_entry::score_entry(&b.name, b.text.len(), &opts);
                sb.partial_cmp(&sa)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b.text.len().cmp(&a.text.len()))
            });
            return Ok(out);
        }
    }
    // 4) 纯文本字幕
    let text = clean_subtitle_text(&String::from_utf8_lossy(bytes));
    if text.trim().is_empty() || !looks_like_subtitle(bytes, &text) {
        return Err("下载内容不是可识别的字幕文件".into());
    }
    let fmt = {
        let detected = subtitle_format(name_hint);
        if !detected.is_empty() && detected != "zip" && detected != "gz" && detected != "archive" {
            detected.to_string()
        } else if text.to_ascii_lowercase().starts_with("[script info]") {
            "ass".into()
        } else if text.to_ascii_lowercase().starts_with("webvtt") {
            "vtt".into()
        } else {
            "srt".into()
        }
    };
    let name = {
        let base = name_hint
            .split('?')
            .next()
            .unwrap_or(name_hint)
            .rsplit('/')
            .next()
            .unwrap_or("subtitle");
        if subtitle_format(base).is_empty() {
            format!("{base}.{fmt}")
        } else {
            base.to_string()
        }
    };
    out.push(SubtitleChoice { name, format: fmt, text });
    Ok(out)
}

/// 按候选来源下载并解码，挑选最优条目落盘并返回 mpv 可直接 `sub-add` 的路径。
pub async fn download_subtitle(
    candidate: &SubtitleCandidate,
    asrt_token: &str,
    custom_apis: &str,
    app_dir: &Path,
) -> Result<SubtitleDownloadResult, String> {
    let key = cache_key(candidate);
    let cli = client();
    let mut name_override = String::new();
    let bytes = if candidate.provider_id == "assrt" {
        // 对齐上游 assrt_provider.dart::assrtDownload：
        // ① 包内直链（filelist.onthefly，免解压）优先，且非归档时直接采用；
        // ② 否则下载整包（detail.url）再解压挑条目。
        let detail = if candidate.download_url.starts_with("http") {
            super::assrt_provider::AssrtDetailInfo {
                url: candidate.download_url.clone(),
                filename: candidate.subname.clone(),
                ..Default::default()
            }
        } else {
            super::assrt_provider::fetch_assrt_detail(&cli, asrt_token.trim(), &candidate.id)
                .await
                .map_err(|e| super::assrt_provider::assrt_error_hint(&e))?
        };
        let to_abs = |u: &str| -> String {
            if u.starts_with("http") {
                u.to_string()
            } else {
                format!("{ASSRT_BASE}{}{}", if u.starts_with('/') { "" } else { "/" }, u)
            }
        };
        let mut picked: Option<Vec<u8>> = None;
        if !detail.direct.is_empty() {
            let direct_url = to_abs(&detail.direct);
            if let Ok(resp) = cli.get(&direct_url).send().await {
                if let Ok(b) = resp.bytes().await {
                    let buf = b.to_vec();
                    if super::subtitle_archive::detect_archive_kind(&buf).is_none()
                        && looks_like_subtitle(&buf, &String::from_utf8_lossy(&buf).into_owned())
                    {
                        name_override = if detail.direct_name.is_empty() {
                            detail.filename.clone()
                        } else {
                            detail.direct_name.clone()
                        };
                        picked = Some(buf);
                    }
                }
            }
        }
        if picked.is_none() {
            let pkg = if !detail.url.is_empty() {
                to_abs(&detail.url)
            } else {
                to_abs(&detail.direct)
            };
            if pkg.is_empty() {
                return Err("未取得字幕下载地址（assrt detail 为空）".into());
            }
            name_override = detail.filename.clone();
            picked = Some(
                cli.get(&pkg)
                    .send()
                    .await
                    .map_err(|e| format!("字幕包下载失败: {e}"))?
                    .bytes()
                    .await
                    .map_err(|e| format!("字幕包读取失败: {e}"))?
                    .to_vec(),
            );
        }
        picked.unwrap_or_default()
    } else if candidate.download_url.starts_with("http") {
        cli.get(&candidate.download_url)
            .send()
            .await
            .map_err(|e| format!("字幕下载失败: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("字幕读取失败: {e}"))?
            .to_vec()
    } else {
        // 自定义 API 的候选 id 可能是模板 URL
        let url = expand_custom_subtitle_url(&custom_apis.lines().next().unwrap_or(""), &SubtitleQuery {
            title: candidate.title.clone(),
            raw_name: candidate.subname.clone(),
            ..Default::default()
        });
        if !url.starts_with("http") {
            return Err("该字幕候选缺少下载地址".into());
        }
        cli.get(&url)
            .send()
            .await
            .map_err(|e| format!("字幕下载失败: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("字幕读取失败: {e}"))?
            .to_vec()
    };

    let name_hint = if !name_override.is_empty() {
        name_override
    } else if candidate.download_url.is_empty() {
        format!("{}.{}", candidate.title, candidate.format)
    } else {
        candidate.download_url.clone()
    };
    let choices = decode_subtitle_package(&name_hint, &bytes)?;
    remember_choices(app_dir, &key, choices.clone());

    // 优先上游 pick_entry.dart 的压缩条目打分（噪声剔除 / SDH 降权 / 语言 / 集号严格匹配），
    // 无合格条目时回退既有简中优先策略。
    let pickable: Vec<super::subtitle_pick_entry::PickableEntry> = choices
        .iter()
        .map(|c| super::subtitle_pick_entry::PickableEntry {
            name: c.name.clone(),
            bytes: c.text.len(),
        })
        .collect();
    let pick_opts = super::subtitle_pick_entry::PickOptions {
        video_name: name_hint.clone(),
        ep: super::subtitle_pick_entry::ep_of(&candidate.episode_hint),
    };
    let pick = super::subtitle_pick_entry::pick_best_entry(&pickable, &pick_opts)
        .and_then(|best| {
            choices
                .iter()
                .find(|c| c.name == best.name && c.text.len() == best.bytes)
                .cloned()
        })
        .unwrap_or_else(|| pick_best_choice(&choices, &candidate.episode_hint));
    let dir = app_dir.join("subtitles");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建字幕目录失败: {e}"))?;
    let safe_name = safe_file_name(&format!(
        "{}_{}.{}",
        candidate.provider_id,
        pick.name,
        pick.format
    ));
    let path = dir.join(safe_name);
    std::fs::write(&path, pick.text.as_bytes()).map_err(|e| format!("写入字幕失败: {e}"))?;
    Ok(SubtitleDownloadResult {
        path: path.to_string_lossy().into_owned(),
        name: pick.name.clone(),
        format: pick.format.clone(),
        choices: choices
            .iter()
            .map(|c| SubtitleChoiceInfo {
                name: c.name.clone(),
                format: c.format.clone(),
                byte_length: c.text.len(),
            })
            .collect(),
        health: inspect_subtitle_health(&pick.text),
    })
}

/// 对已缓存的字幕包，按用户选中的条目名重新落盘（避免重复下载）。
pub fn select_cached_subtitle(
    candidate: &SubtitleCandidate,
    choice_name: &str,
    app_dir: &Path,
) -> Result<SubtitleDownloadResult, String> {
    let choices = cached_choices(app_dir, candidate)
        .ok_or_else(|| "该字幕包缓存已过期，请重新下载".to_string())?;
    let pick = choices
        .iter()
        .find(|c| c.name == choice_name)
        .ok_or_else(|| "未找到选中的字幕条目".to_string())?;
    let dir = app_dir.join("subtitles");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建字幕目录失败: {e}"))?;
    let safe_name = safe_file_name(&format!(
        "{}_{}.{}",
        candidate.provider_id,
        pick.name,
        pick.format
    ));
    let path = dir.join(safe_name);
    std::fs::write(&path, pick.text.as_bytes()).map_err(|e| format!("写入字幕失败: {e}"))?;
    Ok(SubtitleDownloadResult {
        path: path.to_string_lossy().into_owned(),
        name: pick.name.clone(),
        format: pick.format.clone(),
        choices: choices
            .iter()
            .map(|c| SubtitleChoiceInfo {
                name: c.name.clone(),
                format: c.format.clone(),
                byte_length: c.text.len(),
            })
            .collect(),
        health: inspect_subtitle_health(&pick.text),
    })
}

fn parse_assrt_direct(body: &str) -> Option<String> {
    let json: Value = serde_json::from_str(body).ok()?;
    let sub = json.get("sub")?;
    for key in ["url", "download_url", "file", "link"] {
        let s = str_field(sub.get(key));
        if !s.is_empty() {
            return Some(s.replace("\\/", "/"));
        }
    }
    None
}

pub fn pick_best_choice(choices: &[SubtitleChoice], episode_hint: &str) -> SubtitleChoice {
    let zh_re = re(r"(?i)简|zh-cn|chinese \(simplified\)|简体|简中").unwrap();
    let zh_tw = re(r"(?i)繁|zh-tw|chinese \(traditional\)|繁體|繁中").unwrap();
    let rank = |c: &SubtitleChoice| -> (i32, i64) {
        let mut score = 0i32;
        if zh_re.is_match(&c.name) {
            score += 300;
        } else if zh_tw.is_match(&c.name) {
            score += 200;
        } else if re(r"(?i)中文|chinese|中英|双语|zh")
            .map(|r| r.is_match(&c.name))
            .unwrap_or(false)
        {
            score += 100;
        }
        if !episode_hint.is_empty() && c.name.contains(episode_hint) {
            score += 150;
        }
        let health = inspect_subtitle_health(&c.text);
        if health.count >= 20 && health.avg_gap_sec > 0.0 && health.avg_gap_sec < 30.0 {
            score += 50;
        }
        (score, c.text.len() as i64)
    };
    choices
        .iter()
        .max_by_key(|c| rank(c))
        .cloned()
        .unwrap_or_else(|| choices[0].clone())
}

fn safe_file_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric()
                || matches!(c, '.' | '-' | '_' | ' ' | '\u{4e00}'..='\u{9fff}')
            {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches(|c| c == '_' || c == ' ');
    if cleaned.is_empty() { "subtitle.srt".into() } else { cleaned.to_string() }
}

// ---------------------------------------------------------------------------
// 单测（离线纯规则，不依赖网络 / Tauri）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_title_strips_site_noise() {
        assert_eq!(normalize_title("[1.9GB]S01E02.mkv【L-兰香如故】"), "S01E02");
        assert_eq!(normalize_title("繁花.2023.第11集.1080p.WEB-DL.x264-ABC"), "繁花");
        assert_eq!(normalize_title("奥德赛2026（臻彩）"), "奥德赛");
    }

    #[test]
    fn extract_ep_avoids_size_and_codec_numbers() {
        assert_eq!(extract_ep("[2.4GB]E06.2160p.DTS-HD.MA.5.1.mkv"), "6");
        assert_eq!(extract_ep("繁花 第11集 1080p"), "11");
        assert_eq!(extract_ep("Show.S01E03.1080p"), "3");
        assert_eq!(extract_ep("Movie.2024.10bit.mkv"), "");
    }

    #[test]
    fn custom_api_parse_and_expand() {
        let apis = parse_custom_subtitle_apis(
            "# 注释\nMySubs@https://example.com/sub?title={title}&ep={episode}\n\
             https://example.com/sub?title={title}\n\
             MySubs@https://example.com/sub?title={title}&ep={episode}",
        );
        assert_eq!(apis.len(), 2);
        assert_eq!(apis[0].name, "MySubs");
        let q = SubtitleQuery {
            title: "奥德赛 2026".into(),
            raw_name: "The Odyssey S01E03.mkv".into(),
            ..Default::default()
        };
        let url = expand_custom_subtitle_url(&apis[0].url_template, &q);
        assert!(url.contains("title=%E5%A5%A5%E5%BE%B7%E8%B5%9B"));
        assert!(url.contains("ep=3"));
    }

    #[test]
    fn sort_candidates_prefers_chinese_and_exact_title() {
        let mk = |title: &str, lang: &str| SubtitleCandidate {
            provider_id: "p".into(),
            provider_name: "P".into(),
            id: title.into(),
            title: title.into(),
            language: lang.into(),
            format: "srt".into(),
            download_url: String::new(),
            subname: String::new(),
            detail: String::new(),
            video_name: String::new(),
            episode_hint: String::new(),
        };
        let sorted = sort_subtitle_candidates(
            vec![
                mk("Odyssey", "English"),
                mk("The Odyssey 2026", "English"),
                mk("Odyssey", "简中"),
                mk("奥德赛", "简中"),
            ],
            "奥德赛",
        );
        assert_eq!(sorted[0].title, "奥德赛");
        assert_eq!(sorted[1].language, "简中");
    }

    #[test]
    fn parse_cat_search_and_detail() {
        let html = r#"
          <table><tr><td><a href="/subs/12345/the-odyssey.html">The Odyssey (2026)</a></td>
          <td>Downloads 1200 Languages 3 Size 1.2GB</td></tr></table>
        "#;
        let rows = parse_cat_search(html);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].url, "https://www.subtitlecat.com/subs/12345/the-odyssey.html");
        assert_eq!(rows[0].downloads, 1200);
        let detail = r#"<tr><td>Chinese (Simplified)</td><td><a href="/subs/12345/odyssey.zh-cn.srt">下载</a></td></tr>
          <tr><td>English</td><td><a href="/subs/12345/odyssey.en.srt">下载</a></td></tr>"#;
        let langs = parse_cat_detail(detail);
        assert_eq!(langs.len(), 2);
        let pick = pick_cat_download(&langs).unwrap();
        assert!(pick.url.contains("zh-cn"));
        assert_eq!(pick.label, "简中");
    }

    #[test]
    fn parse_assrt_both_formats() {
        let old = r#"{"status":0,"sub":{"subs":[{"id":733904,"native_name":"人性本兽 Animals (2026)",
            "videoname":"人性本兽E03.mkv","subtype":"Subrip(srt)","lang":{"desc":"英 简 繁"}}]}}"#;
        let a = parse_assrt_search(old, 200).unwrap();
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].id, "733904");
        assert_eq!(a[0].episode_hint, "3");
        let new = r#"{"status":0,"sub":{"subs":[{"fileid":669742,"m_title":"The Odyssey/奥德赛 (2026)",
            "m_videoname":"奥德赛.S01E05.mkv","subtype":"2","m_subtype":"Subrip(srt)","m_lang":"英&nbsp;简"}]}}"#;
        let b = parse_assrt_search(new, 200).unwrap();
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].id, "669742");
        assert_eq!(b[0].language, "英 简");
        assert!(b[0].format.contains("srt"));
    }

    #[test]
    fn json_candidates_and_health() {
        let c = parse_json_candidates(
            r#"{"data":[{"id":"1","title":"奥德赛 S01E02 简中","language":"zh-cn","download_url":"https://x/1.srt"}]}"#,
            "custom:0", "MySubs", "https://x",
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].episode_hint, "2");
        let srt = "1\n00:00:01,000 --> 00:00:04,000\n你好\n\n2\n00:00:06,000 --> 00:00:09,000\n世界\n";
        let h = inspect_subtitle_health(srt);
        assert_eq!(h.count, 2);
        assert!((h.avg_gap_sec - 5.0).abs() < 0.01);
    }

    #[test]
    fn decode_plain_srt_and_pick_zh() {
        let srt = "1\n00:00:01,000 --> 00:00:04,000\nHello\n";
        let choices = decode_subtitle_package("odyssey.srt", srt.as_bytes()).unwrap();
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].format, "srt");
        let multi = vec![
            SubtitleChoice { name: "movie.en.srt".into(), format: "srt".into(), text: srt.into() },
            SubtitleChoice { name: "movie.zh-cn.srt".into(), format: "srt".into(), text: srt.into() },
        ];
        assert_eq!(pick_best_choice(&multi, "2").name, "movie.zh-cn.srt");
    }
}
