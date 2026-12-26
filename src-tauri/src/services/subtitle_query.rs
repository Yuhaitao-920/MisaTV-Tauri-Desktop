//! 字幕检索词归一化与垃圾词门禁，移植上游
//! `lib/services/subtitle/normalize_query.dart`。
//!
//! 解决实测问题：
//!   - `【L-兰香如故】`、`[1.9GB]S01E02.mkv` 中方括号段必须先切，否则 `/` 被当发布组、`-` 被当副标题；
//!   - `枕边杀局（臻彩）` 的画质标签必须剥掉才能命中 assrt；
//!   - 年份只剥独立出现的（`请回答1988` 不能剥）；
//!   - 集号提取先抹掉体积/分辨率/声道/位深，避免把 `82.2GB` 认成第 82 集；
//!   - `S01E02 【L` 这类残片在发出请求前就挡掉，避免触发 509 限流。

use regex::Regex;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NormalizedSubtitleQuery {
    pub title: String,
    pub ep: String,
}

fn rx(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}

const NOISE: &str = concat!(
    r"(?i)(1080[pPiI]?|2160[pPiI]?|720[pPiI]?|4k|web[-_.]?dl|web[-_.]?rip|",
    r"bd[-_.]?(rip|720|1080)?|blu[-_.]?ray|remux|uhd|bdmv|hdtv|h\.?264|x264|",
    r"h\.?265|x265|hevc|avc|10[-_.]?bit|8[-_.]?bit|hdr(10\+?)?|dolby[-_.]?vision|dv|",
    r"dts[-_.]?hd?|truehd|atmos|dd[+p]?|eac3|ac3|aac(2\.?0)?|flac|opus|mkv|mp4b?|",
    r"srt|ass|ssa|vtt|uniqp|yysubs|fnf|dmhy|简体|简体中文|繁体|繁体中文|中字|国语|",
    r"粤语|双语|中英|国粤|英语|日语|韩语|[/_#].*)"
);
const BLOCK: &str = r"\[[^\]]*\]|【[^】]*】";
const NON_EPISODE_NUMBERS: &str = concat!(
    r"(?i)(\d+(\.\d+)?\s*[GgMm][Bb]|\d{3,4}[pPiI]|\d+\s*[Bb]it|\d+\.\d+|",
    r"\d+\s*[Ff][Pp][Ss])|(dts|truehd|atmos|dd\+?|eac3|ac3|aac|flac|opus)[-_.a-z0-9]*"
);
const QUALITY: &str = concat!(
    r"(?i)(8k|4k|2160[pi]?|1080[pi]?|720[pi]?|576[pi]?|480[pi]?|",
    r"web[-_.]?dl|web[-_.]?rip|blu[-_.]?ray|remux|bdrip|bdmv|hdtv|hdr10\+?|hdr|sdr|dolby|",
    r"x\.?264|x\.?265|h\.?264|h\.?265|hevc|avc|10bit|8bit|aac|ac3|eac3|ddp?|dts|truehd|atmos|",
    r"flac|opus|60fps|50fps|hq|hd|fhd|uhd|sd)"
);
const LABEL: &str = concat!(
    r"(?i)(臻彩|真彩|原画|高码率|臻享|蓝光|超清|高清|标清|抢鲜|抢先|杜比视界|杜比|视界|",
    r"HDR10?\+?|SDR|国语版|粤语版|中字版|未删减|完整版|加长版|修复版|修復版|",
    r"国配|台配|国粤|英字|双语|中字)"
);

fn has_cjk_run(text: &str) -> bool {
    rx(r"[\u{4e00}-\u{9fff}]{2,}")
        .map(|r| r.is_match(text))
        .unwrap_or(false)
}

fn cjk_run_in_blocks(name: &str) -> String {
    let mut best = String::new();
    let Some(block) = rx(BLOCK) else { return best };
    let Some(cjk) = rx(r"[\u{4e00}-\u{9fff}]{2,}") else { return best };
    for m in block.find_iter(name) {
        for run in cjk.find_iter(m.as_str()) {
            if run.as_str().chars().count() > best.chars().count() {
                best = run.as_str().to_string();
            }
        }
    }
    best
}

/// 提取集号（优先中文「第N集」→ SxxExx / Exx → 末尾数字，先抹掉非集号数字）。
pub fn extract_ep(name: &str) -> String {
    let patterns = [
        r"(?i)\b[Ss](\d{1,3})[Ee](\d{1,3})\b",
        r"(?i)\b[Ee](\d{1,3})\b",
        r"第\s*(\d{1,3})\s*[集话季](?:\s*[-~]\s*第?\s*(\d{1,3})\s*[集话季])?",
        r"[（(\[]\s*第?\s*(\d{1,3})\s*[集话][）)\] ]",
    ];
    for pattern in patterns {
        let Some(r) = rx(pattern) else { continue };
        for c in r.captures_iter(name) {
            let raw = c.get(2).or_else(|| c.get(1)).map(|m| m.as_str()).unwrap_or("");
            if !raw.is_empty() {
                return raw.trim_start_matches('0').to_string();
            }
        }
    }
    let cleaned = rx(BLOCK)
        .map(|r| r.replace_all(name, " ").into_owned())
        .unwrap_or_else(|| name.to_string());
    let cleaned = rx(NON_EPISODE_NUMBERS)
        .map(|r| r.replace_all(&cleaned, " ").into_owned())
        .unwrap_or(cleaned);
    // 等价 `(?<![0-9A-Za-z])(\d{1,3})(?![0-9])`：从后往前扫描最多 3 位数字。
    let bytes = cleaned.as_bytes();
    let mut i = bytes.len();
    while i > 0 {
        while i > 0 && !bytes[i - 1].is_ascii_digit() {
            i -= 1;
        }
        if i == 0 {
            break;
        }
        let end = i;
        let mut start = i;
        while start > 0 && bytes[start - 1].is_ascii_digit() && end - start < 3 {
            start -= 1;
        }
        // 前一位不能是数字/字母，后一位不能是数字。
        let prev_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let next_ok = end == bytes.len() || !bytes[end].is_ascii_digit();
        if prev_ok && next_ok && end - start <= 3 {
            let num = cleaned[start..end].trim_start_matches('0');
            return if num.is_empty() { "0".into() } else { num.into() };
        }
        i = start;
    }
    String::new()
}

/// 去掉独立出现的年份（前面是空白或连接符，后面是空白或结尾）。
fn strip_standalone_year(title: &str) -> String {
    let b = title.as_bytes();
    let mut out = String::with_capacity(title.len());
    let mut i = 0;
    while i < b.len() {
        if i + 4 <= b.len()
            && ((b[i] == b'1' && b[i + 1] == b'9') || (b[i] == b'2' && b[i + 1] == b'0'))
            && b[i + 2].is_ascii_digit()
            && b[i + 3].is_ascii_digit()
        {
            let prev_ok = i == 0 || matches!(b[i - 1], b' ' | b'-' | b'\xe2' | b'_' | b'\t');
            let next_ok = i + 4 == b.len() || matches!(b[i + 4], b' ' | b'\t' | b'\r' | b'\n');
            if prev_ok && next_ok {
                out.push(' ');
                i += 4;
                continue;
            }
        }
        let ch = title[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// 提取剧名主标题（先切方括号段、去集名/画质标签/年份/发布组）。
pub fn normalize_title(name: &str) -> String {
    let mut title = rx(BLOCK)
        .map(|r| r.replace_all(name, " ").into_owned())
        .unwrap_or_else(|| name.to_string());
    if let Some(r) = rx(r"[-—–]\s*第\s*\d+\s*[集话][^(-—–]*") {
        if let Some(m) = r.find(&title) {
            title = title[..m.start()].to_string();
        }
    }
    if let Some(r) = rx(r"^(.*?)[-\s]*(第\s*\d+\s*[集话]).*$") {
        if let Some(c) = r.captures(&title) {
            title = c.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
        }
    } else if let Some(r) = rx(r"第\s*\d+\s*[集话]") {
        if let Some(m) = r.find(&title) {
            if m.start() > 0 {
                title = title[..m.start()].to_string();
            }
        }
    }
    if let Some(r) = rx(r"^(.*?)\s*[-—–]\s*([^-—–]{1,20})$") {
        if let Some(c) = r.captures(title.trim()) {
            if c.get(1).map(|m| m.as_str().chars().count()).unwrap_or(0) >= 2 {
                title = c.get(1).unwrap().as_str().to_string();
            }
        }
    }
    let bracket = rx(r"[（(]([^（()）]*)[)）]");
    let label = rx(LABEL);
    let quality = rx(QUALITY);
    if let Some(br) = bracket {
        title = br
            .replace_all(&title, |c: &regex::Captures| {
                let inner = c.get(1).map(|m| m.as_str().trim()).unwrap_or("");
                if inner.is_empty() {
                    return " ".to_string();
                }
                let is_tag = rx(r"^\d{1,4}$").map(|r| r.is_match(inner)).unwrap_or(false)
                    || rx(r"^(全\s*)?\d{1,4}\s*[集话季]")
                        .map(|r| r.is_match(inner))
                        .unwrap_or(false)
                    || label.as_ref().map(|r| r.is_match(inner)).unwrap_or(false)
                    || (quality.as_ref().map(|r| r.is_match(inner)).unwrap_or(false)
                        && quality
                            .as_ref()
                            .map(|r| r.replace_all(inner, ""))
                            .map(|s| {
                                s.chars()
                                    .filter(|c| !" \t.-_,/+&".contains(*c))
                                    .count()
                                    == 0
                            })
                            .unwrap_or(false));
                if is_tag {
                    " ".to_string()
                } else {
                    c.get(0).unwrap().as_str().to_string()
                }
            })
            .into_owned();
    }
    title = rx(NOISE)
        .map(|r| r.replace_all(&title, " ").into_owned())
        .unwrap_or(title);
    title = rx(r"\s{2,}").map(|r| r.replace_all(&title, " ").into_owned()).unwrap_or(title);
    title = title.replace('.', " ").trim().to_string();
    title = strip_standalone_year(&title);
    title = rx(r"[\[【].*?[\]】]").map(|r| r.replace_all(&title, " ").into_owned()).unwrap_or(title);
    if let Some(l) = &label {
        title = l.replace_all(&title, " ").into_owned();
    }
    title = rx(r"\s{2,}").map(|r| r.replace_all(&title, " ").into_owned()).unwrap_or(title);
    let title = title.trim().to_string();
    if !has_cjk_run(&title) {
        let from_block = cjk_run_in_blocks(name);
        if !from_block.is_empty() {
            return from_block;
        }
    }
    title
}

pub fn normalize_subtitle_query(name: &str) -> NormalizedSubtitleQuery {
    NormalizedSubtitleQuery { title: normalize_title(name), ep: extract_ep(name) }
}

/// 生成剧名关键词变体（主标题 + 去空格 + 去尾段 + 去紧贴年份）。
pub fn title_variants(title: &str) -> Vec<String> {
    let t = title.trim();
    if t.is_empty() {
        return Vec::new();
    }
    let mut out = vec![t.to_string()];
    let no_space: String = t.chars().filter(|c| !c.is_whitespace() && *c != '·' && *c != '/').collect();
    if !no_space.is_empty() && no_space != t {
        out.push(no_space);
    }
    let parts: Vec<&str> = t.split_whitespace().collect();
    if parts.len() > 1 && parts.last().map(|s| s.chars().count()).unwrap_or(0) > 1 {
        let joined = parts[..parts.len() - 1].join(" ");
        if !joined.is_empty() {
            out.push(joined);
        }
    }
    if let Some(r) = rx(r"^(.{2,}?)((?:19|20)\d{2})$") {
        if let Some(c) = r.captures(t) {
            let base = c.get(1).map(|m| m.as_str().trim()).unwrap_or("");
            if !base.is_empty() {
                out.push(base.to_string());
            }
        }
    }
    // 对齐上游 Dart `out.toSet().take(4)`：LinkedHashSet 保持插入顺序去重，
    // 不能 sort（否则「奥德赛2026」的去掉年份变体会被排到第一位）。
    let mut seen = std::collections::HashSet::new();
    out.into_iter().filter(|x| seen.insert(x.clone())).take(4).collect()
}

pub fn build_search_query(name: &str) -> String {
    let q = normalize_subtitle_query(name);
    if q.ep.is_empty() {
        q.title
    } else {
        format!("{} {}", q.title, q.ep)
    }
}

/// 检索词是否是不能拿来搜的残片（未闭合括号 / 只有季集号 / 剥噪后不足 2 字）。
pub fn is_junk_keyword(keyword: &str) -> bool {
    let k = keyword.trim();
    if k.is_empty() {
        return true;
    }
    if rx(r"[\[\]【】()（）]").map(|r| r.is_match(k)).unwrap_or(false) {
        return true;
    }
    if rx(r"(?i)^[Ss]\d{1,3}([Ee]\d{1,3})?$").map(|r| r.is_match(k)).unwrap_or(false) {
        return true;
    }
    let mut stripped = k.to_string();
    for pattern in [
        r"(?i)[Ss]\d{1,3}[Ee]\d{1,3}",
        r"(?i)\b[Ee]\d{1,3}\b",
        QUALITY,
        NON_EPISODE_NUMBERS,
        LABEL,
    ] {
        if let Some(r) = rx(pattern) {
            stripped = r.replace_all(&stripped, " ").into_owned();
        }
    }
    stripped = rx(r"[\s._\-·/&+,:;|]+")
        .map(|r| r.replace_all(&stripped, " ").into_owned())
        .unwrap_or(stripped)
        .trim()
        .to_string();
    if stripped == k {
        return false;
    }
    let body: String = stripped
        .chars()
        .filter(|c| !c.is_ascii_digit() && !" \t._-·/&+,:;|".contains(*c))
        .collect();
    body.chars().count() < 2
}

pub fn anime_title_for_query(resource_name: &str, known_title: Option<&str>) -> String {
    let t = known_title.unwrap_or("").trim();
    if !t.is_empty() {
        return t.to_string();
    }
    let seg = resource_name.split(['-', '—', '–', '~']).next().unwrap_or("").trim();
    if !seg.is_empty() {
        seg.to_string()
    } else {
        resource_name.trim().to_string()
    }
}

/// 生成按主标题优先排序的检索词列表（剔除残片与重复）。
pub fn candidate_keywords(query: &NormalizedSubtitleQuery, extra: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |s: &str| {
        let s = s.trim();
        if !s.is_empty() && !is_junk_keyword(s) && !out.iter().any(|x| x.eq_ignore_ascii_case(s)) {
            out.push(s.to_string());
        }
    };
    push(&query.title);
    for v in title_variants(&query.title) {
        push(&v);
    }
    if !query.ep.is_empty() {
        push(&format!("{} {}", query.title, query.ep));
    }
    for k in extra {
        push(k);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_block_and_quality_tags() {
        assert_eq!(normalize_title("枕边杀局（臻彩）"), "枕边杀局");
        assert_eq!(normalize_title("[1.9GB]S01E02.mkv【L-兰香如故】"), "兰香如故");
        assert_eq!(normalize_title("请回答1988"), "请回答1988");
        assert_eq!(normalize_title("人性本兽（真彩） Animals 2026"), "人性本兽 Animals");
    }

    #[test]
    fn ep_ignores_size_and_bitrate() {
        assert_eq!(extract_ep("[82.2GB]2160p.DTS-HD.MA.5.1.10bit.mkv"), "");
        assert_eq!(extract_ep("繁花.2023.第11集.1080p.WEB-DL.x264-ABC"), "11");
        assert_eq!(extract_ep("Show.S01E10.1080p.mkv"), "10");
    }

    #[test]
    fn junk_keywords_blocked_but_clean_titles_kept() {
        assert!(is_junk_keyword("S01E02 【L"));
        assert!(is_junk_keyword("S01E02"));
        assert!(!is_junk_keyword("枕边杀局"));
        assert!(!is_junk_keyword("1917"));
    }

    #[test]
    fn variants_and_candidates_ordered() {
        let q = normalize_subtitle_query("奥德赛2026（臻彩）");
        assert_eq!(q.title, "奥德赛2026");
        assert_eq!(extract_ep("奥德赛2026 S01E03"), "3");
        // 对齐 Dart LinkedHashSet 插入顺序：主标题在前，去年份变体在后。
        assert_eq!(title_variants(&q.title), vec!["奥德赛2026", "奥德赛"]);
        let ks = candidate_keywords(&q, &[]);
        assert_eq!(ks[0], "奥德赛2026");
        assert!(ks.contains(&"奥德赛".to_string()));
    }
}
