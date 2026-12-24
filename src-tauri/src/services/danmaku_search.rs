//! 手动弹幕搜索两级弹窗决策（对齐上游 `lib/ui/pages/player/danmaku_search_dialog.dart`）。
//!
//! 与自动匹配不同，手动选择不受自动展开数量和集号限制，仅在真正取到弹幕后返回选择：
//! - 输入变化 / 返回 / 打开作品 / 选择剧集都递增请求序号，过期结果一律丢弃；
//! - 作品列表标出同名同来源的重复条目 `#bangumiId`，避免用户选错版本；
//! - 剧集列表支持按「集数」或标题大小写无关筛选，并标注「同集」与当前选中；
//! - 空弹幕不关闭弹窗，只提示换集或换来源。

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn season_of(raw: &str) -> Option<i64> {
    let low = raw.to_lowercase();
    let re = regex::Regex::new(r"(?i)(?:s|season\s*)(\d{1,2})\s*e\s*\d{1,4}|第\s*(\d{1,2})\s*季").ok()?;
    let cap = re.captures(&low)?;
    let n = cap.get(1).or_else(|| cap.get(2))?.as_str().parse::<i64>().ok()?;
    if (1..=99).contains(&n) { Some(n) } else { None }
}

/// 上游 `danmaku_query.dart::danmakuEpisodeLabel` 的 Rust 口径。
pub fn episode_label(c: &Value) -> String {
    let title = s(c, "episodeTitle").trim().to_string();
    let number = c.get("episodeNumber").and_then(Value::as_i64)
        .or_else(|| c.get("episode").and_then(Value::as_i64));
    let num_str = c.get("episodeNumber").and_then(Value::as_str)
        .or_else(|| c.get("episode").and_then(Value::as_str)).unwrap_or("");
    let n = number.or_else(|| num_str.trim().parse::<i64>().ok());
    let Some(n) = n else {
        return if title.is_empty() {
            format!("条目 #{}", i(c, "episodeId"))
        } else {
            title
        };
    };
    let label = format!("第{n}集");
    if title.is_empty() || title == n.to_string() || title == label {
        return label;
    }
    let parsed = regex::Regex::new(r"(?i)(?:s|season\s*)\d{1,2}\s*e\s*(\d{1,4})")
        .ok()
        .and_then(|re| re.captures(&title))
        .and_then(|cap| cap.get(1)?.as_str().parse::<i64>().ok())
        .or_else(|| {
            regex::Regex::new(r"(?i)第\s*(\d{1,4})\s*[集话話期章]|E\s*(\d{1,4})|更新至\s*(\d{1,4})|^\s*(\d{1,4})\s*$")
                .ok()
                .and_then(|re| re.captures(&title))
                .and_then(|cap| {
                    (1..cap.len()).filter_map(|idx| cap.get(idx))
                        .find_map(|m| m.as_str().parse::<i64>().ok())
                })
        });
    if parsed == Some(n) {
        title
    } else {
        format!("{label} · {title}")
    }
}

fn episode_number_of(c: &Value) -> Option<i64> {
    c.get("episodeNumber").and_then(Value::as_i64)
        .or_else(|| c.get("episode").and_then(Value::as_i64))
        .or_else(|| {
            c.get("episodeTitle").and_then(Value::as_str).and_then(|t| {
                regex::Regex::new(r"(\d+)").ok()?.captures(t)?
                    .get(1)?.as_str().parse::<i64>().ok()
            })
        })
}

/// 作品列表副标题与重复条目标记（对齐 `_titles[index]` 构造）。
pub fn title_subtitle(anime: &Value, titles: &[Value]) -> String {
    let mut parts = Vec::new();
    let source = s(anime, "sourceName");
    if !source.is_empty() { parts.push(source.to_string()); }
    let kind = s(anime, "kind");
    if !kind.is_empty() { parts.push(kind.to_string()); }
    let count = i(anime, "episodeCount");
    if count > 0 { parts.push(format!("共{count}集")); }
    let duplicate = titles.iter().any(|other| {
        other["title"] == anime["title"]
            && other["sourceName"] == anime["sourceName"]
            && other["bangumiId"] != anime["bangumiId"]
    });
    if duplicate { parts.push(format!("条目 #{}", i(anime, "bangumiId"))); }
    parts.join(" · ")
}

/// 剧集筛选：纯数字按集号精确匹配，其余按标题大小写无关包含匹配。
pub fn filter_episodes<'a>(episodes: &'a [Value], filter: &str) -> Vec<&'a Value> {
    let f = filter.trim();
    if f.is_empty() { return episodes.iter().collect(); }
    if let Ok(number) = f.parse::<i64>() {
        return episodes.iter()
            .filter(|e| episode_number_of(e) == Some(number))
            .collect();
    }
    let low = f.to_lowercase();
    episodes.iter()
        .filter(|e| s(e, "episodeTitle").to_lowercase().contains(&low))
        .collect()
}

/// 剧集行状态（对齐 `_select` 的 selected / 同集 / 禁用态）。
pub fn episode_row_state(c: &Value, current: Option<&Value>, episode: &str) -> Value {
    let selected = current.map(|c0| {
        s(c0, "source") == s(c, "source") && i(c0, "episodeId") == i(c, "episodeId")
    }).unwrap_or(false);
    let same_ep = !episode.is_empty()
        && episode_number_of(c).map(|n| n.to_string() == episode.trim()).unwrap_or(false);
    json!({
        "label": episode_label(c),
        "selected": selected,
        "sameEpisode": same_ep,
        "mark": if selected { "selected" } else if same_ep { "同集" } else { "" },
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "seasonOf" => json!({ "season": season_of(s(q, "keyword")) }),
        "episodeLabel" => json!({ "label": episode_label(q) }),
        "titleSubtitle" => {
            let titles = q.get("titles").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "subtitle": title_subtitle(q, &titles) })
        }
        "filterEpisodes" => {
            let eps = q.get("episodes").and_then(Value::as_array).cloned().unwrap_or_default();
            let rows = filter_episodes(&eps, s(q, "filter"));
            json!({ "items": rows })
        }
        "episodeRow" => {
            let cur = q.get("current");
            episode_row_state(q, cur, s(q, "episode"))
        }
        "editQuery" => {
            let seq = i(q, "requestSeq") + 1;
            json!({ "requestSeq": seq, "titles": [], "message": "", "loading": false, "stale": true })
        }
        "search" => {
            let seq = i(q, "requestSeq") + 1;
            let keyword = s(q, "keyword").trim().to_string();
            if keyword.is_empty() {
                return json!({ "requestSeq": seq, "titles": [], "loading": false, "message": "请输入片名" });
            }
            let season = season_of(&keyword).or_else(|| {
                q.get("season").and_then(Value::as_i64).filter(|v| *v > 0)
            });
            let titles = q.get("titles").and_then(Value::as_array).cloned().unwrap_or_default();
            let msg = if titles.is_empty() {
                "未找到作品，请换个片名或检查设置中的弹幕接口"
            } else { "" };
            json!({ "requestSeq": seq, "season": season, "titles": titles, "loading": false, "message": msg })
        }
        "select" => {
            let seq = i(q, "requestSeq") + 1;
            let items = q.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            let active = i(q, "activeSeq");
            if active != i(q, "requestSeq") || items.is_empty() {
                return json!({
                    "requestSeq": seq,
                    "selected": false,
                    "loading": false,
                    "message": "未获取到弹幕，请选择其他剧集或来源",
                });
            }
            json!({
                "requestSeq": seq,
                "selected": true,
                "candidate": q.get("candidate").cloned().unwrap_or(Value::Null),
                "items": items,
                "message": "",
            })
        }
        _ => json!({ "error": "unknown danmaku_search action", "action": action }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn episode_label_compacts_and_keeps_original_when_matches() {
        let c = json!({ "episodeTitle": "第212话", "episodeNumber": 212, "episodeId": 9, "source": "d" });
        assert_eq!(episode_label(&c), "第212话");
        let plain = json!({ "episodeTitle": "第212集", "episodeNumber": 212, "episodeId": 9, "source": "d" });
        assert_eq!(episode_label(&plain), "第212集");
        let titled = json!({ "episodeTitle": "第212集 决战", "episodeNumber": 212, "episodeId": 9, "source": "d" });
        assert_eq!(episode_label(&titled), "第212集 决战");
        let none = json!({ "episodeTitle": "", "episodeId": 42 });
        assert_eq!(episode_label(&none), "条目 #42");
    }

    #[test]
    fn filter_and_row_state() {
        let eps = vec![
            json!({ "episodeTitle": "第1集 初遇", "episodeNumber": 1, "episodeId": 11, "source": "a" }),
            json!({ "episodeTitle": "第10集 决战", "episodeNumber": 10, "episodeId": 110, "source": "a" }),
        ];
        assert_eq!(filter_episodes(&eps, "10").len(), 1);
        assert_eq!(filter_episodes(&eps, "决战").len(), 1);
        assert_eq!(filter_episodes(&eps, "").len(), 2);
        assert_eq!(episode_row_state(&eps[1], None, "10")["mark"], "同集");
        assert_eq!(episode_row_state(&eps[1], Some(&eps[1]), "1")["mark"], "selected");
    }

    #[test]
    fn request_seq_discards_stale_results() {
        let q = json!({ "action": "select", "requestSeq": 3, "activeSeq": 4, "items": [{"text": "x"}], "candidate": {} });
        let r = handle(&q);
        assert_eq!(r["selected"], false);
        assert_eq!(r["message"], "未获取到弹幕，请选择其他剧集或来源");
        let q = json!({ "action": "select", "requestSeq": 4, "activeSeq": 4, "items": [{"text": "x"}], "candidate": {"episodeId": 1} });
        assert_eq!(handle(&q)["selected"], true);
    }

    #[test]
    fn duplicate_titles_and_empty_query() {
        let a = json!({ "title": "斗破苍穹", "sourceName": "A", "kind": "番剧", "episodeCount": 212, "bangumiId": 7 });
        let b = json!({ "title": "斗破苍穹", "sourceName": "A", "bangumiId": 8 });
        assert!(title_subtitle(&a, &[a.clone(), b]).contains("条目 #7"));
        assert_eq!(handle(&json!({ "action": "search", "keyword": "  " }))["message"], "请输入片名");
        assert_eq!(handle(&json!({ "action": "search", "keyword": "某剧 S02E01" }))["season"], 2);
    }
}
