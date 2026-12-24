//! 刷新源详情后定位当前正在播放的集（对齐上游 `services/player/history_playlist.dart`）。
//!
//! 严格按 URL 唯一命中 → 集名签名唯一命中 → 受控下标回退的顺序，绝不把歧义猜测成某一集：
//! - 原线路不存在时，仅在所有线路中按 URL 全局唯一匹配；
//! - 原线路存在时，URL 唯一命中优先；集名签名唯一命中次之；签名有多个候选时返回 None；
//! - 只有签名为空或「正片」等非明确集号时，才允许用历史下标回退。

use regex::Regex;
use serde_json::{json, Value};

/// 对齐上游 `auto_line_switch.dart::episodeSignature`。
pub fn episode_signature(raw: &str) -> String {
    let text = raw.trim().to_lowercase();
    if text.is_empty() {
        return String::new();
    }
    let date_re = Regex::new(r"\d{4}[-/.年]\d{1,2}[-/.月]\d{1,2}").unwrap();
    let clean_re = Regex::new(r"[\s\-_:：·,，。!！?？【】\[\]()（）/\.年月日号]").unwrap();
    if date_re.is_match(&text) {
        return clean_re.replace_all(&text, "").to_string();
    }
    let se_re = Regex::new(r"s\d+e(\d+)").unwrap();
    if let Some(c) = se_re.captures(&text) {
        if let Ok(n) = c[1].parse::<i64>() {
            return format!("n{n}");
        }
    }
    for pat in [
        r"第\s*(\d{1,4})\s*[集期话]",
        r"(\d{1,4})\s*[集期话]",
    ] {
        let re = Regex::new(pat).unwrap();
        if let Some(c) = re.captures(&text) {
            if let Ok(n) = c[1].parse::<i64>() {
                return format!("n{n}");
            }
        }
    }
    let bare_re = Regex::new(r"^[\s【\[(（]*(\d{1,4})[\s】\])）]*$").unwrap();
    if let Some(c) = bare_re.captures(&text) {
        if let Ok(n) = c[1].parse::<i64>() {
            if !(1900..=2099).contains(&n) {
                return format!("n{n}");
            }
        }
    }
    let strip_re = Regex::new(r"[\s\-_:：·,，。!！?？【】\[\]()（）第集话期]").unwrap();
    strip_re.replace_all(&text, "").to_string()
}

fn allows_history_index_fallback(signature: &str) -> bool {
    signature.is_empty() || signature == "正片"
}

fn matching_indices(episodes: &[Value], pred: impl Fn(&Value) -> bool) -> Vec<i64> {
    episodes
        .iter()
        .enumerate()
        .filter(|(_, e)| pred(e))
        .map(|(i, _)| i as i64)
        .collect()
}

fn ep_name(ep: &Value) -> &str {
    ep.get("name").and_then(|v| v.as_str()).unwrap_or("")
}

fn ep_url(ep: &Value) -> &str {
    ep.get("url").and_then(|v| v.as_str()).unwrap_or("").trim()
}

fn line_flag(line: &Value) -> &str {
    line.get("name")
        .or_else(|| line.get("flag"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
}

fn line_episodes(line: &Value) -> &[Value] {
    line.get("episodes").and_then(|v| v.as_array()).map(|v| v.as_slice()).unwrap_or(&[])
}

/// 在刷新后的线路列表中定位当前集，返回 `(flag, index)`。
pub fn locate_history_episode(
    lines: &[Value],
    flag: &str,
    name: &str,
    raw_url: &str,
    history_index: Option<i64>,
) -> Option<(String, i64)> {
    let url = raw_url.trim();
    let orig = lines.iter().find(|l| line_flag(l) == flag).map(line_episodes);
    let Some(original) = orig else {
        if url.is_empty() {
            return None;
        }
        let mut match_out: Option<(String, i64)> = None;
        for line in lines {
            for (i, ep) in line_episodes(line).iter().enumerate() {
                if ep_url(ep) != url {
                    continue;
                }
                if match_out.is_some() {
                    return None;
                }
                match_out = Some((line_flag(line).to_string(), i as i64));
            }
        }
        return match_out;
    };

    if original.is_empty() {
        if url.is_empty() {
            return None;
        }
        let mut match_out: Option<(String, i64)> = None;
        for line in lines {
            for (i, ep) in line_episodes(line).iter().enumerate() {
                if ep_url(ep) != url {
                    continue;
                }
                if match_out.is_some() {
                    return None;
                }
                match_out = Some((line_flag(line).to_string(), i as i64));
            }
        }
        return match_out;
    }

    if !url.is_empty() {
        let matches = matching_indices(original, |e| ep_url(e) == url);
        if matches.len() == 1 {
            return Some((flag.to_string(), matches[0]));
        }
    }
    let signature = episode_signature(name);
    if !signature.is_empty() {
        let matches = matching_indices(original, |e| episode_signature(ep_name(e)) == signature);
        if matches.len() == 1 {
            return Some((flag.to_string(), matches[0]));
        }
        if !matches.is_empty() {
            return None;
        }
    }
    if !allows_history_index_fallback(&signature) {
        return None;
    }
    if let Some(idx) = history_index {
        if idx >= 0 && (idx as usize) < original.len() {
            return Some((flag.to_string(), idx));
        }
    }
    None
}

pub fn locate_from_json(args: &Value) -> Value {
    let lines = args
        .get("lines")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let flag = args.get("flag").and_then(|v| v.as_str()).unwrap_or("");
    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let raw_url = args.get("rawUrl").and_then(|v| v.as_str()).unwrap_or("");
    let history_index = args
        .get("historyIndex")
        .and_then(|v| v.as_i64())
        .or_else(|| args.get("historyIndex").and_then(|v| v.as_u64()).map(|u| u as i64));
    match locate_history_episode(&lines, flag, name, raw_url, history_index) {
        Some((f, idx)) => json!({ "found": true, "flag": f, "index": idx }),
        None => json!({ "found": false, "flag": "", "index": -1 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> Vec<Value> {
        vec![json!({
            "name": "线路1",
            "episodes": [
                {"name": "第1集", "url": "https://x/1.m3u8"},
                {"name": "第2集", "url": "https://x/2.m3u8"},
                {"name": "正片", "url": "https://x/3.m3u8"}
            ]
        })]
    }

    #[test]
    fn signature_parses_multiple_formats() {
        assert_eq!(episode_signature("第12集"), "n12");
        assert_eq!(episode_signature("S01E10"), "n10");
        assert_eq!(episode_signature("2024-05-01 特别篇"), "20240501特别篇");
        assert_eq!(episode_signature("正片"), "正片");
    }

    #[test]
    fn locates_by_url_then_signature() {
        let ls = lines();
        assert_eq!(locate_history_episode(&ls, "线路1", "第1集", "https://x/2.m3u8", Some(0)), Some(("线路1".into(), 1)));
        assert_eq!(locate_history_episode(&ls, "线路1", "第2集", "", None), Some(("线路1".into(), 1)));
    }

    #[test]
    fn explicit_episode_never_falls_back_to_index() {
        let ls = lines();
        assert_eq!(locate_history_episode(&ls, "线路1", "第8集", "", Some(0)), None);
        assert_eq!(locate_history_episode(&ls, "线路1", "正片", "", Some(2)), Some(("线路1".into(), 2)));
    }

    #[test]
    fn global_url_match_requires_uniqueness() {
        let mut ls = lines();
        ls.push(json!({"name":"线路2","episodes":[{"name":"第2集","url":"https://x/2.m3u8"}]}));
        assert_eq!(locate_history_episode(&ls, "未知线路", "第2集", "https://x/2.m3u8", None), None);
    }
}
