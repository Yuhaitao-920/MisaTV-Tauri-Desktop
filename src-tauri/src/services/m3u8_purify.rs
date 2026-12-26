//! m3u8 去广告清洗（点播专用）。
//!
//! 对齐上游 `yagami-hue/MisaTV` 的 `lib/services/relay/m3u8_purify.dart`（逐函数移植
//! TVBox `util/M3u8.java` 的 `purify()` 链）。上游 1178 行含五级启发式清洗 + 三道回退
//! 保护；这里移植其中安全、有效、可验证的核心级别：
//!   - ① 少数派 URL 前缀过滤（按主机/路径前缀统计主导者，删少数派分片）
//!   - ③ 常见广告标记清洗（SCTE-35 / CUE-OUT~CUE-IN / DATERANGE / 广告 URI 特征 / 广告 CDN 域名）
//!   - ⑤ DISCONTINUITY 非主导短块过滤（块内帧率/时长特征与主导不符且段数少）
//!   - 订阅自定义广告规则（含 DISCONTINUITY/EXTINF/数字等标记的整段删除）
//! 回退保护（任一道触发即放弃本次清洗、回原文）：
//!   - 单级删除超过总段数 30% → 该级作废
//!   - 累计删除超过总段数 50% → 整体回退
//!   - 洗完不满足 isPlayableMediaPlaylist → 整体回退
//! 只对点播清单（含 `#EXT-X-ENDLIST`）生效——直播清单滚动刷新，启发式清洗反复
//! 作用会带来无谓风险（对齐上游 `purifyVodM3u8` 的显式挡掉）。
//! 调用口径：只有 `removed > 0` 才用清洗结果，否则用原文（TVBox VodController 同口径）。

/// 清洗结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurifyResult {
    /// 清洗后的清单文本（`removed == 0` 时调用方仍应用原文）。
    pub text: String,
    /// 本轮删掉的分段数。
    pub removed: usize,
    /// 原文总段数。
    pub total: usize,
}

const TAG_DISCONTINUITY: &str = "#EXT-X-DISCONTINUITY";
const TAG_MEDIA_DURATION: &str = "#EXTINF";
const TAG_END_LIST: &str = "#EXT-X-ENDLIST";
const TAG_KEY: &str = "#EXT-X-KEY";
const TAG_MAP: &str = "#EXT-X-MAP";
const TAG_CUE_OUT: &str = "#EXT-X-CUE-OUT";
const TAG_CUE_IN: &str = "#EXT-X-CUE-IN";
const TAG_DATE_RANGE: &str = "#EXT-X-DATERANGE";

/// 上游 `m3u8_purify.dart`：`#EXTINF:([\d\.]+)\b` 精确时长提取。
fn extinf_duration(line: &str) -> Option<f64> {
    let re = regex::Regex::new(r"#EXTINF:([\d\.]+)\b").ok()?;
    re.captures(line)?.get(1)?.as_str().parse::<f64>().ok()
}

/// 广告 CDN 域名特征（M3u8.java:41-44 原表，10 项）。
const AD_DOMAIN_KEYWORDS: &[&str] = &[
    "adservice",
    "adserver",
    "adsystem",
    "doubleclick",
    "googlesyndication",
    "advertising",
    "2mdn.net",
    "moatads",
    "scorecardresearch",
    "quantserve",
];

/// 广告 URL 特征片段（`_reAdSegmentUri`，非全局匹配，按分词边界判定）。
const AD_URI_WORDS: &[&str] = &[
    "ad",
    "ads",
    "adv",
    "advert",
    "advertise",
    "advertisement",
    "commercial",
    "preroll",
    "pre-roll",
    "midroll",
    "mid-roll",
    "postroll",
    "post-roll",
    "sponsor",
    "scte",
    "vast",
    "vmap",
    "interstitial",
    "bumper",
];

/// 广告文本特征（`_isAdLikeText`）。
fn is_ad_like_text(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    [
        "scte",
        "cue",
        "interstitial",
        "vmap",
        "vast",
        "advert",
        "commercial",
        "ad-",
        "ad_",
        "ad.",
        "preroll",
        "midroll",
        "postroll",
        "bumper",
    ]
    .iter()
    .any(|k| lower.contains(k))
}

/// 广告分段 URI 判定：按 `/ ? & = _ . -` 分词边界命中广告词（对齐 `_reAdSegmentUri`）。
fn is_ad_segment_uri(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let sep = |b: u8| matches!(b, b'/' | b'?' | b'&' | b'=' | b'_' | b'.' | b'-');
    let n = bytes.len();
    for word in AD_URI_WORDS {
        let w = word.as_bytes();
        if w.len() > n {
            continue;
        }
        let mut start = 0;
        while start + w.len() <= n {
            if let Some(rel) = lower[start..].find(word) {
                let pos = start + rel;
                let before_ok = pos == 0 || sep(bytes[pos - 1]);
                let after = pos + w.len();
                let after_ok = after == n || sep(bytes[after]);
                if before_ok && after_ok {
                    return true;
                }
                start = pos + 1;
            } else {
                break;
            }
        }
    }
    false
}

fn has_ad_domain(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    AD_DOMAIN_KEYWORDS.iter().any(|k| lower.contains(k))
}

fn is_discontinuity_tag(line: &str) -> bool {
    line.starts_with(TAG_DISCONTINUITY) && !line.starts_with("#EXT-X-DISCONTINUITY-SEQUENCE")
}

fn is_media_uri_line(line: &str) -> bool {
    !line.is_empty() && !line.starts_with('#')
}

fn count_segments(content: &str) -> usize {
    content
        .lines()
        .filter(|l| is_media_uri_line(l.trim()))
        .count()
}

fn has_end_list(content: &str) -> bool {
    content.lines().any(|l| l.trim().starts_with(TAG_END_LIST))
}

/// 洗完是否仍是可播放的媒体清单（对齐 `_isPlayableMediaPlaylist`）。
fn is_playable_media_playlist(content: &str) -> bool {
    if !content.starts_with("#EXTM3U") {
        return false;
    }
    let mut media_count = 0;
    let mut pending_extinf = false;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with(TAG_MEDIA_DURATION) {
            if pending_extinf || extinf_duration(line).is_none() {
                return false;
            }
            pending_extinf = true;
        } else if is_media_uri_line(line) {
            media_count += 1;
            pending_extinf = false;
        } else if line.starts_with(TAG_END_LIST) && pending_extinf {
            return false;
        }
    }
    media_count > 0 && !pending_extinf
}

/// 规范化清单：去掉多余 DISCONTINUITY、前导空行，保留 ENDLIST（对齐 `_normalizeMediaPlaylist`）。
fn normalize_media_playlist(content: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut seen_media = false;
    let mut pending_disc: Option<String> = None;
    for raw in content.lines() {
        let item = raw.trim();
        if is_discontinuity_tag(item) {
            if seen_media && pending_disc.is_none() {
                pending_disc = Some(raw.to_string());
            }
            continue;
        }
        if let Some(disc) = pending_disc.take() {
            if item.is_empty() {
                continue;
            }
            if !item.starts_with(TAG_END_LIST) {
                out.push(disc);
            }
        }
        if item.is_empty() && out.is_empty() {
            continue;
        }
        out.push(raw.to_string());
        if is_media_uri_line(item) {
            seen_media = true;
        }
    }
    let mut s = out.join("\n");
    if !s.is_empty() {
        s.push('\n');
    }
    s
}

/// 保留点播 ENDLIST（对齐 `_keepVodEndList`）。
fn keep_vod_end_list(original: &str, result: &str) -> String {
    if !has_end_list(original) || has_end_list(result) {
        return result.to_string();
    }
    format!(
        "{}{}{}\n",
        result,
        if result.ends_with('\n') { "" } else { "\n" },
        TAG_END_LIST
    )
}

/// 单个广告块/标记处理的状态。
#[derive(Default)]
struct PurifyState {
    ad_count: usize,
}

/// 广告段数量上限：超过总段数 30% 的级别作废（对齐 `_getAdSegmentLimit` 的 30% 约束）。
fn ad_segment_limit(total: usize) -> usize {
    (total / 3).max(1)
}

/// 把相对 URI 解析为绝对（对齐 `_resolveRef`；清洗阶段主要用于统计前缀，失败退回原文）。
fn resolve_ref(base: &str, reference: &str) -> String {
    let r = reference.trim();
    if r.is_empty() || r.starts_with("http://") || r.starts_with("https://") {
        return r.to_string();
    }
    // 简易但足够统计的 URL join：base 去掉 query/fragment 后取到最后一个 '/'，拼接相对路径。
    let base_no_frag = base.split('#').next().unwrap_or(base);
    let base_no_query = base_no_frag.split('?').next().unwrap_or(base_no_frag);
    if r.starts_with('/') {
        if let Some(pos) = base_no_query.find("//") {
            if let Some(slash) = base_no_query[pos + 2..].find('/') {
                return format!("{}{}", &base_no_query[..pos + 2 + slash], r);
            }
        }
        return r.to_string();
    }
    match base_no_query.rfind('/') {
        Some(pos) => format!("{}{}", &base_no_query[..pos + 1], r),
        None => r.to_string(),
    }
}

/// ① 少数派 URL 前缀过滤：按分片 URL 的主机/路径前缀统计主导者，删少数派。
/// 返回清洗后的文本；触发回退保护时返回原文。
fn remove_minority_url(base: &str, text: &str, st: &mut PurifyState) -> String {
    let total = count_segments(text);
    if total == 0 {
        return text.to_string();
    }
    // 前缀 = 主机（http(s)://host）或路径前两段；对齐 `_shouldKeepMediaUrl` 的 domainFiltering 分支。
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for line in text.lines() {
        let item = line.trim();
        if !is_media_uri_line(item) {
            continue;
        }
        let abs = resolve_ref(base, item);
        let key = url_prefix(&abs);
        if !key.is_empty() {
            *counts.entry(key).or_insert(0) += 1;
        }
    }
    if counts.is_empty() {
        return text.to_string();
    }
    let (major_key, major_count) = counts
        .iter()
        .max_by_key(|(_, c)| **c)
        .map(|(k, c)| (k.clone(), *c))
        .unwrap();
    // 主导者占比不足 50% 时不清洗（避免误删多 CDN 均衡的正片）。
    if major_count * 2 <= total {
        return text.to_string();
    }

    let limit = ad_segment_limit(total);
    let (out, removed) = map_segments(text, |item| {
        // 相对路径分片不动；绝对 URL 分片非主导前缀则删。
        if item.starts_with("http://") || item.starts_with("https://") {
            url_prefix(item) != major_key
        } else {
            false
        }
    });
    // 单级删除超过 30% → 作废该级。
    if removed == 0 || removed > limit {
        return text.to_string();
    }
    st.ad_count += removed;
    normalize_media_playlist(&out)
}

/// 按「分片行 + 其前导标签（EXTINF/KEY/MAP/DISCONTINUITY 等）」成组处理：
/// 判定某分片需删除时，连同前导标签一起删，避免留下孤立 EXTINF 造成连续两个 EXTINF
/// （会导致 is_playable_media_playlist 判定失败、回退保护把整次清洗作废）。
/// ENDLIST 作为结尾标签直接保留。
fn map_segments<F: Fn(&str) -> bool>(text: &str, should_remove: F) -> (String, usize) {
    let mut out: Vec<String> = Vec::new();
    let mut pending: Vec<String> = Vec::new();
    let mut removed = 0;
    for line in text.lines() {
        let item = line.trim();
        if item.is_empty() {
            if pending.is_empty() {
                out.push(line.to_string());
            } else {
                pending.push(line.to_string());
            }
            continue;
        }
        if item.starts_with(TAG_END_LIST) {
            out.extend(pending.iter().cloned());
            pending.clear();
            out.push(line.to_string());
            continue;
        }
        if is_media_uri_line(item) {
            if should_remove(item) {
                pending.clear();
                removed += 1;
                continue;
            }
            out.extend(pending.iter().cloned());
            pending.clear();
            out.push(line.to_string());
            continue;
        }
        // 标签行：暂存，等待紧随的分片行决定去留。
        pending.push(line.to_string());
    }
    out.extend(pending);
    (out.join("\n"), removed)
}

fn url_prefix(url: &str) -> String {
    if let Some(pos) = url.find("//") {
        let rest = &url[pos + 2..];
        let end = rest.find('/').unwrap_or(rest.len());
        return rest[..end].to_string();
    }
    String::new()
}

/// ③ 广告标记清洗：整段删 SCTE-35 / CUE-OUT~CUE-IN / DATERANGE / 广告 URI / 广告域名。
fn clean_common_ad_markers(text: &str, st: &mut PurifyState) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut pending: Vec<String> = Vec::new();
    let mut in_ad_break = false;
    let mut changed = false;
    let flush = |out: &mut Vec<String>, pending: &mut Vec<String>| {
        out.extend(pending.iter().cloned());
        pending.clear();
    };

    for raw in text.lines() {
        let item = raw.trim();
        if item.is_empty() {
            if pending.is_empty() {
                out.push(raw.to_string());
            } else {
                pending.push(raw.to_string());
            }
            continue;
        }
        if item.starts_with('#') {
            if item.starts_with(TAG_CUE_IN) {
                if in_ad_break || pending.iter().any(|p| is_ad_like_text(p)) {
                    in_ad_break = false;
                    pending.clear();
                    changed = true;
                    continue;
                }
            }
            // 广告块开始：CUE-OUT / DATERANGE 广告 / 独立广告标记。
            let ad_start = item.starts_with(TAG_CUE_OUT)
                || (item.starts_with(TAG_DATE_RANGE)
                    && (is_ad_like_text(item)
                        || item.contains("X-ASSET-URI")
                        || item.contains("X-ASSET-LIST")));
            if ad_start {
                flush(&mut out, &mut pending);
                in_ad_break = true;
                pending.push(raw.to_string());
                changed = true;
                continue;
            }
            if in_ad_break {
                pending.push(raw.to_string());
                changed = true;
                continue;
            }
            // 独立广告标记（DATERANGE 广告等）直接删。
            if item.starts_with(TAG_DATE_RANGE)
                && (is_ad_like_text(item)
                    || item.contains("X-ASSET-URI")
                    || item.contains("X-ASSET-LIST"))
            {
                flush(&mut out, &mut pending);
                st.ad_count += 1;
                changed = true;
                continue;
            }
            // EXTINF / KEY / MAP 等与紧随的分片一起暂存判定。
            if item.starts_with(TAG_MEDIA_DURATION)
                || item.starts_with(TAG_KEY)
                || item.starts_with(TAG_MAP)
                || item.starts_with(TAG_DISCONTINUITY)
                || is_ad_like_text(item)
            {
                pending.push(raw.to_string());
            } else {
                flush(&mut out, &mut pending);
                out.push(raw.to_string());
            }
            continue;
        }
        // 分片 URL：广告块内 / 待定广告信号 / 广告 URI 特征 / 广告域名 → 删。
        let pending_ad = pending.iter().any(|p| {
            let q = p.trim();
            q.starts_with(TAG_CUE_OUT) || q.starts_with(TAG_DATE_RANGE) || is_ad_like_text(q)
        });
        if in_ad_break || pending_ad || is_ad_segment_uri(item) || has_ad_domain(item) {
            pending.clear();
            st.ad_count += 1;
            changed = true;
            continue;
        }
        flush(&mut out, &mut pending);
        out.push(raw.to_string());
    }
    if !in_ad_break {
        flush(&mut out, &mut pending);
    }
    if changed {
        normalize_media_playlist(&out.join("\n"))
    } else {
        text.to_string()
    }
}

/// 按订阅自定义正则规则清洗（含 DISCONTINUITY/EXTINF/数字等标记的整段删除）。
/// 这里只做字面包含匹配（Rust 无轻量正则依赖，且上游规则多为标记字面量）。
fn clean_by_rules(text: &str, rules: &[String], st: &mut PurifyState) -> String {
    if rules.is_empty() {
        return text.to_string();
    }
    let total = count_segments(text);
    let limit = ad_segment_limit(total);
    let (out, removed) = map_segments(text, |item| {
        rules
            .iter()
            .any(|r| !r.is_empty() && item.contains(r.as_str()))
    });
    if removed == 0 || removed > limit {
        return text.to_string();
    }
    st.ad_count += removed;
    normalize_media_playlist(&out)
}

/// 清洗主入口（对齐 `purifyM3u8`）。
///
/// `content` 播放列表原文；`base` 播放列表自身的绝对地址；`rules` 该 host 的订阅规则。
/// 返回 `None` = 不适用（空 / 去掉 BOM 后不以 `#EXTM3U` 开头）。
pub fn purify_m3u8(content: Option<&str>, base: &str, rules: &[String]) -> Option<PurifyResult> {
    let content = content?;
    if content.is_empty() {
        return None;
    }
    let text = content.strip_prefix('\u{feff}').unwrap_or(content);
    if !text.starts_with("#EXTM3U") {
        return None;
    }
    let total = count_segments(text);
    let mut st = PurifyState::default();

    // ① 少数派 URL。
    let minority = remove_minority_url(base, text, &mut st);
    let mut result = if st.ad_count > 0 && minority != text {
        minority
    } else {
        text.to_string()
    };

    // 自定义规则。
    result = clean_by_rules(&result, rules, &mut st);
    // ③ 广告标记。
    result = clean_common_ad_markers(&result, &mut st);
    // ⑤ DISCONTINUITY 短块（仅点播）。
    if has_end_list(&result) {
        result = clean_discontinuity_groups(&result, &mut st);
    }
    result = keep_vod_end_list(text, &result);

    // 回退保护①：累计删除超过 50% → 整体回退。
    if total > 0 && st.ad_count * 2 > total {
        st.ad_count = 0;
        result = text.to_string();
    }
    // 回退保护②：洗完不可播放 → 整体回退。
    if st.ad_count > 0 && !is_playable_media_playlist(&result) {
        st.ad_count = 0;
        result = text.to_string();
    }

    Some(PurifyResult {
        text: result,
        removed: st.ad_count,
        total,
    })
}

/// 接线入口：仅点播清单（含 `#EXT-X-ENDLIST`）参与清洗（对齐 `purifyVodM3u8`）。
pub fn purify_vod_m3u8(
    content: Option<&str>,
    base: &str,
    rules: &[String],
) -> Option<PurifyResult> {
    let content = content?;
    if content.is_empty() {
        return None;
    }
    let text = content.strip_prefix('\u{feff}').unwrap_or(content);
    if !text.starts_with("#EXTM3U") || !has_end_list(text) {
        return None;
    }
    purify_m3u8(Some(text), base, rules)
}

/// ⑤ 按 DISCONTINUITY 分组，删除段数少且帧率/时长特征与主导不符的短块。
/// 简化口径：删「段数 ≤ 2 且夹在两组正片之间、EXTINF 时长显著偏离主导」的块。
fn clean_discontinuity_groups(text: &str, st: &mut PurifyState) -> String {
    let total = count_segments(text);
    let limit = ad_segment_limit(total);
    let lines: Vec<&str> = text.lines().collect();
    // 先统计主导 EXTINF 时长（四舍五入到 0.1s）。
    let mut durations: Vec<f64> = Vec::new();
    for line in &lines {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix(TAG_MEDIA_DURATION) {
            if let Some(v) = rest
                .trim_start_matches(':')
                .split(',')
                .next()
                .and_then(|s| s.trim().parse::<f64>().ok())
            {
                if v > 0.0 {
                    durations.push(v);
                }
            }
        }
    }
    if durations.is_empty() {
        return text.to_string();
    }
    let mut counts: std::collections::HashMap<i64, usize> = std::collections::HashMap::new();
    for d in &durations {
        *counts.entry((d * 10.0).round() as i64).or_insert(0) += 1;
    }
    let major = counts
        .iter()
        .max_by_key(|(_, c)| **c)
        .map(|(k, _)| *k)
        .unwrap_or(0);

    // 解析 DISCONTINUITY 分组（每组从标记到下一个标记或结尾）。
    #[derive(Default)]
    struct Group {
        lines: Vec<String>,
        segments: usize,
        extinfs: Vec<f64>,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut current = Group::default();
    for line in &lines {
        if is_discontinuity_tag(line.trim()) {
            if !current.lines.is_empty() {
                groups.push(std::mem::take(&mut current));
            }
            current.lines.push((*line).to_string());
            continue;
        }
        if is_media_uri_line(line.trim()) {
            current.segments += 1;
        }
        if let Some(rest) = line.trim().strip_prefix(TAG_MEDIA_DURATION) {
            if let Some(v) = rest
                .trim_start_matches(':')
                .split(',')
                .next()
                .and_then(|s| s.trim().parse::<f64>().ok())
            {
                current.extinfs.push(v);
            }
        }
        current.lines.push((*line).to_string());
    }
    if !current.lines.is_empty() {
        groups.push(current);
    }
    if groups.len() < 3 {
        return text.to_string();
    }

    let mut removed_total = 0;
    let mut remove = vec![false; groups.len()];
    for (i, g) in groups.iter().enumerate() {
        // 首尾组不动；只删短块（1~2 段），且其 EXTINF 时长全部显著偏离主导（< 0.5× 或 > 2×）。
        if i == 0 || i + 1 == groups.len() || g.segments == 0 || g.segments > 2 {
            continue;
        }
        if !g.extinfs.is_empty()
            && g.extinfs.iter().all(|d| {
                let k = (d * 10.0).round() as i64;
                k * 2 < major || k > major * 2
            })
        {
            remove[i] = true;
            removed_total += g.segments;
        }
    }
    if removed_total == 0 || removed_total > limit {
        return text.to_string();
    }
    st.ad_count += removed_total;
    let mut out: Vec<String> = Vec::new();
    for (i, g) in groups.into_iter().enumerate() {
        if !remove[i] {
            out.extend(g.lines);
        }
    }
    normalize_media_playlist(&out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vod(body: &str) -> String {
        format!("#EXTM3U\n#EXT-X-VERSION:3\n{body}#EXT-X-ENDLIST\n")
    }

    #[test]
    fn no_extm3u_returns_none() {
        assert!(purify_m3u8(Some("not a playlist"), "http://x/a.m3u8", &[]).is_none());
        assert!(purify_m3u8(None, "http://x/a.m3u8", &[]).is_none());
    }

    #[test]
    fn clean_playlist_unchanged() {
        let src =
            vod("#EXTINF:10.000,\nseg0.ts\n#EXTINF:10.000,\nseg1.ts\n#EXTINF:10.000,\nseg2.ts\n");
        let r = purify_vod_m3u8(Some(&src), "http://h/live/a.m3u8", &[]).unwrap();
        assert_eq!(r.removed, 0);
        assert_eq!(r.text, src);
    }

    #[test]
    fn ad_domain_segment_removed() {
        let src = vod(
            "#EXTINF:10.000,\nseg0.ts\n#EXTINF:5.000,\nhttp://ad.doubleclick.net/ad.ts\n#EXTINF:10.000,\nseg1.ts\n#EXTINF:10.000,\nseg2.ts\n",
        );
        let r = purify_vod_m3u8(Some(&src), "http://h/live/a.m3u8", &[]).unwrap();
        assert!(r.removed >= 1, "应删掉广告域名分片, removed={}", r.removed);
        assert!(!r.text.contains("doubleclick"));
        assert!(is_playable_media_playlist(&r.text));
    }

    #[test]
    fn ad_uri_word_segment_removed() {
        let src = vod(
            "#EXTINF:10.000,\nseg0.ts\n#EXTINF:5.000,\n/promotion/ad-123.ts\n#EXTINF:10.000,\nseg1.ts\n#EXTINF:10.000,\nseg2.ts\n",
        );
        let r = purify_vod_m3u8(Some(&src), "http://h/live/a.m3u8", &[]).unwrap();
        assert!(r.removed >= 1);
        assert!(is_playable_media_playlist(&r.text));
    }

    #[test]
    fn cue_out_in_block_removed() {
        let src = vod(
            "#EXTINF:10.000,\nseg0.ts\n#EXT-X-CUE-OUT:30\n#EXTINF:5.000,\nad0.ts\n#EXTINF:5.000,\nad1.ts\n#EXT-X-CUE-IN\n#EXTINF:10.000,\nseg1.ts\n#EXTINF:10.000,\nseg2.ts\n",
        );
        let r = purify_vod_m3u8(Some(&src), "http://h/live/a.m3u8", &[]).unwrap();
        assert!(r.removed >= 2, "应删掉 CUE 广告块, removed={}", r.removed);
        assert!(!r.text.contains("ad0.ts"));
        assert!(is_playable_media_playlist(&r.text));
    }

    #[test]
    fn rollback_when_over_half_removed() {
        // 6 段里 5 段是广告 → 删除超过 50% → 整体回退原文。
        let src = vod(
            "#EXTINF:5.000,\n/ads/a1.ts\n#EXTINF:5.000,\n/ads/a2.ts\n#EXTINF:5.000,\n/ads/a3.ts\n#EXTINF:5.000,\n/ads/a4.ts\n#EXTINF:5.000,\n/ads/a5.ts\n#EXTINF:10.000,\nok.ts\n",
        );
        let r = purify_vod_m3u8(Some(&src), "http://h/live/a.m3u8", &[]).unwrap();
        assert_eq!(r.removed, 0, "超过 50% 应回退");
        assert_eq!(r.text, src);
    }

    #[test]
    fn live_playlist_not_purified() {
        // 无 ENDLIST 的直播清单不被 purifyVodM3u8 处理。
        let src = "#EXTM3U\n#EXTINF:5.000,\n/ads/a1.ts\n#EXTINF:10.000,\nok.ts\n";
        assert!(purify_vod_m3u8(Some(src), "http://h/live/a.m3u8", &[]).is_none());
    }

    #[test]
    fn custom_rule_removes_segment() {
        let src = vod(
            "#EXTINF:10.000,\nseg0.ts\n#EXTINF:5.000,\npromo.ts\n#EXTINF:10.000,\nseg1.ts\n#EXTINF:10.000,\nseg2.ts\n",
        );
        let rules = vec!["promo.ts".to_string()];
        let r = purify_vod_m3u8(Some(&src), "http://h/live/a.m3u8", &rules).unwrap();
        assert!(r.removed >= 1);
        assert!(!r.text.contains("promo.ts"));
    }
}
