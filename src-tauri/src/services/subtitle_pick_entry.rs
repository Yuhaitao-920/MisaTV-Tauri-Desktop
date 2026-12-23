//! 字幕压缩包内「挑哪条字幕」的纯函数打分（对齐上游 `lib/services/subtitle/pick_entry.dart`）。
//!
//! 规则：扩展名优先级 + 与视频名/集号匹配 + 语言优先级（简中 > 繁中/简英 > 双语 > 英文）
//! + SDH 听障版降权 + 噪声条目剔除（README / .nfo / .sfv / __MACOSX / 隐藏文件 / 大 txt）。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickOptions {
    #[serde(default)]
    pub video_name: String,
    #[serde(default)]
    pub ep: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickableEntry {
    pub name: String,
    pub bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoredEntry {
    pub name: String,
    pub score: f64,
    pub bytes: usize,
}

fn ext_of(name: &str) -> String {
    let trimmed = name.trim();
    let base = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
    match base.rsplit_once('.') {
        Some((_, ext))
            if !ext.is_empty()
                && ext.len() <= 5
                && ext.chars().all(|c| c.is_ascii_alphanumeric())
                && !base.starts_with('.') =>
        {
            ext.to_ascii_lowercase()
        }
        _ => String::new(),
    }
}

fn ext_score(name: &str) -> Option<f64> {
    match ext_of(name).as_str() {
        "ass" | "ssa" => Some(40.0),
        "srt" => Some(30.0),
        "vtt" => Some(20.0),
        "sub" | "txt" => Some(5.0),
        _ => None,
    }
}

fn norm(s: &str) -> String {
    let last = s.rsplit(['/', '\\']).next().unwrap_or("");
    let stem = match last.rfind('.') {
        // 只剥 1-5 位字母数字扩展名
        Some(pos) => {
            let ext = &last[pos + 1..];
            if !ext.is_empty() && ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
                &last[..pos]
            } else {
                last
            }
        }
        None => last,
    };
    stem.chars()
        .filter(|c| !matches!(c, ' ' | '.' | '_' | '-' | '[' | ']' | '(' | ')' | '{' | '}' | '（' | '）' | '【' | '】'))
        .flat_map(char::to_lowercase)
        .collect()
}

fn is_noise(name: &str, size: usize) -> bool {
    let p = name.replace('\\', "/");
    let trimmed = p.trim();
    if trimmed.is_empty() || trimmed.ends_with('/') {
        return true;
    }
    if trimmed.to_lowercase().contains("__macosx/") {
        return true;
    }
    // 任一级路径段以 . 开头即隐藏文件/目录
    if p.split('/').any(|seg| seg.starts_with('.')) {
        return true;
    }
    let base = p.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
    let base_stem = base.split('.').next().unwrap_or("");
    if matches!(base_stem, "readme" | "readme.txt" | "readme.md") {
        return true;
    }
    if base.ends_with(".nfo")
        || base.ends_with(".sfv")
        || base.ends_with(".md5")
        || base.ends_with(".url")
        || base.ends_with(".ini")
        || base.ends_with(".ds_store")
    {
        return true;
    }
    if ext_of(&p) == "txt" && size > 200 * 1024 {
        return true;
    }
    false
}

/// 从名称里提取集号（`S01E12` / `EP12` / `第12集` → "12"；无则空串）。
pub fn ep_of(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    // s01e12
    // s01e12 / S1E12
    for (i, _) in lower.match_indices('s') {
        let after = &lower[i + 1..];
        let digits = after.chars().take_while(|c| c.is_ascii_digit()).count();
        if (1..=2).contains(&digits) {
            let epos = i + 1 + digits;
            if bytes.get(epos) == Some(&b'e') {
                let edigits = lower[epos + 1..].chars().take_while(|c| c.is_ascii_digit()).count();
                if (1..=3).contains(&edigits) {
                    return lower[epos + 1..epos + 1 + edigits]
                        .parse::<u32>()
                        .map(|n| n.to_string())
                        .unwrap_or_default();
                }
            }
        }
    }
    // (?:^|[^a-z])e(?:p)?[._ -]*(\d{1,3})(?:[^0-9]|$)
    for (i, _) in lower.match_indices('e') {
        if i > 0 && bytes[i - 1].is_ascii_lowercase() {
            continue;
        }
        let mut j = i + 1;
        if bytes.get(j) == Some(&b'p') {
            j += 1;
        }
        while matches!(bytes.get(j), Some(b' ') | Some(b'.') | Some(b'_') | Some(b'-')) {
            j += 1;
        }
        let start = j;
        while matches!(bytes.get(j), Some(c) if c.is_ascii_digit()) {
            j += 1;
        }
        let digits = j - start;
        if (1..=3).contains(&digits) {
            let next = bytes.get(j).copied().unwrap_or(b' ');
            if !next.is_ascii_digit() {
                return lower[start..j].parse::<u32>().map(|n| n.to_string()).unwrap_or_default();
            }
        }
    }
    // 第12集 / 第12话
    if let Some(pos) = lower.find('第') {
        let mut j = pos + "第".len();
        while matches!(bytes.get(j), Some(b' ') | Some(b'.') | Some(b'_') | Some(b'-')) {
            j += 1;
        }
        let start = j;
        while matches!(bytes.get(j), Some(c) if c.is_ascii_digit()) {
            j += 1;
        }
        let digits = j - start;
        if (1..=3).contains(&digits) {
            let tail = &lower[j..];
            if tail.starts_with('集') || tail.starts_with('话') {
                return lower[start..j].parse::<u32>().map(|n| n.to_string()).unwrap_or_default();
            }
        }
    }
    String::new()
}

fn contains_any(lower: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| lower.contains(n))
}

/// 单条目打分（越高越应被选中；`f64::NEG_INFINITY` = 直接排除）。
pub fn score_entry(name: &str, size: usize, opts: &PickOptions) -> f64 {
    if is_noise(name, size) {
        return f64::NEG_INFINITY;
    }
    let base = match ext_score(name) {
        Some(v) => v,
        None => return f64::NEG_INFINITY,
    };
    if size < 32 {
        return f64::NEG_INFINITY;
    }
    let mut score = base;

    let n_video = norm(&opts.video_name);
    let n_name = norm(name);
    if !n_video.is_empty() && !n_name.is_empty() {
        if n_name == n_video {
            score += 30.0;
        } else if n_name.contains(&n_video) || n_video.contains(&n_name) {
            score += 22.0;
        } else {
            let head: String = n_video.chars().take(if n_video.chars().count() < 10 { n_video.chars().count() } else { 10 }).collect();
            if !head.is_empty() && n_name.contains(&head) {
                score += 10.0;
            }
        }
    }

    // 语言优先级：简中 > 简体/繁中/简英 > 双语 > 英文；SDH 听障版降权。
    let lower = name.to_ascii_lowercase();
    if contains_any(&lower, &["简中", "简體", "简体", "chs", "zh-cn", "zh_cn", "zh.cn", ".chi", "中文"]) {
        score += 26.0;
    } else if contains_any(&lower, &["chs&eng", "简英", "简繁"]) {
        score += 22.0;
    } else if contains_any(&lower, &["繁中", "繁體", "繁体", "cht", "zh-tw", "zh_tw", "zh.tw", ".cht"]) {
        score += 20.0;
    } else if contains_any(&lower, &["双语", "雙語", "中英", "bilingual"]) {
        score += 16.0;
    } else if contains_any(&lower, &["eng", "english", ".en"]) {
        score += 4.0;
    }
    if contains_any(&lower, &["sdh", "听障", "聽障", "hearing"]) {
        score -= 12.0;
    }

    let want_ep: String = opts.ep.chars().filter(|c| c.is_ascii_digit()).collect();
    let got_ep = ep_of(name);
    if !want_ep.is_empty() && !got_ep.is_empty() {
        score += if want_ep == got_ep { 20.0 } else { -15.0 };
    }
    score
}

/// 按分数降序取前 n 条，同分按字节数降序；噪声与非法项一律排除。
pub fn pick_entries(entries: &[PickableEntry], opts: &PickOptions, n: usize) -> Vec<ScoredEntry> {
    let mut scored: Vec<ScoredEntry> = entries
        .iter()
        .filter_map(|e| {
            let score = score_entry(&e.name, e.bytes, opts);
            score.is_finite().then_some(ScoredEntry {
                name: e.name.clone(),
                score,
                bytes: e.bytes,
            })
        })
        .collect();
    scored.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.bytes.cmp(&a.bytes))
    });
    scored.truncate(n.max(1));
    scored
}

pub fn pick_best_entry(entries: &[PickableEntry], opts: &PickOptions) -> Option<ScoredEntry> {
    pick_entries(entries, opts, 1).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(name: &str, bytes: usize) -> PickableEntry {
        PickableEntry { name: name.into(), bytes }
    }

    #[test]
    fn noise_entries_are_excluded() {
        let opts = PickOptions::default();
        assert_eq!(score_entry("__MACOSX/._a.ass", 1024, &opts), f64::NEG_INFINITY);
        assert_eq!(score_entry("readme.txt", 1024, &opts), f64::NEG_INFINITY);
        assert_eq!(score_entry("info.nfo", 1024, &opts), f64::NEG_INFINITY);
        assert_eq!(score_entry("notes.txt", 300 * 1024, &opts), f64::NEG_INFINITY);
        assert_eq!(score_entry("a.ass", 20, &opts), f64::NEG_INFINITY);
        assert_eq!(score_entry("a.jpg", 1024, &opts), f64::NEG_INFINITY);
    }

    #[test]
    fn prefers_simplified_chinese_over_sdh_english() {
        let opts = PickOptions { video_name: "人性本兽 S01E02".into(), ep: "2".into() };
        let list = vec![
            e("Movie.S01E02.1080p.eng.sdh.ass", 90_000),
            e("Movie.S01E02.简体.ass", 40_000),
            e("Movie.S01E02.eng.ass", 50_000),
        ];
        let best = pick_best_entry(&list, &opts).unwrap();
        assert!(best.name.contains("简体"));
    }

    #[test]
    fn episode_mismatch_is_penalized() {
        let opts = PickOptions { video_name: "剧集".into(), ep: "12".into() };
        let a = score_entry("Show.E12.简中.srt", 40_000, &opts);
        let b = score_entry("Show.E03.简中.srt", 40_000, &opts);
        assert_eq!(a - b, 35.0);
        assert_eq!(ep_of("S01E12"), "12");
        assert_eq!(ep_of("第12集"), "12");
        assert_eq!(ep_of("EP7"), "7");
    }

    #[test]
    fn extension_priority_and_top_n() {
        let opts = PickOptions::default();
        let list = vec![
            e("a.srt", 40_000),
            e("b.ass", 40_000),
            e("c.vtt", 40_000),
        ];
        let top = pick_entries(&list, &opts, 2);
        assert_eq!(top.len(), 2);
        assert!(top[0].name.ends_with(".ass"));
        assert!(top[1].name.ends_with(".srt"));
    }
}
