//! Upstream-aligned tolerant parsing for TVBox/CMS payloads.
//!
//! The Flutter implementation (`movie_parser.dart`) accepts `class` as either an
//! array or an object and also reads the plural `classes` key used by a few
//! spiders. Detail responses may expose episodes as structured `vod_play_list`
//! instead of the legacy `vod_play_from`/`vod_play_url` strings. Both are
//! normalized here before the data reaches the frontend.

use crate::models::VodCategory;
use serde_json::Value;

/// Extract a non-empty string from any of the supplied keys.
pub fn string_field<'a>(value: &'a Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(raw) = value.get(*key) {
            if let Some(s) = raw.as_str() {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            } else if raw.is_number() || raw.is_boolean() {
                return Some(raw.to_string());
            }
        }
    }
    None
}

/// Parse categories from `class` / `classes`, mirroring upstream `parseClasses`.
///
/// Supported shapes:
/// - `[{ "type_id": "1", "type_name": "电影" }, ...]`
/// - `{ "1": "电影", "2": { "type_name": "电视剧" } }`
/// - `[{ "id": "1", "name": "电影" }, ...]` (aliases used by some spiders)
pub fn parse_categories(root: &Value) -> Vec<VodCategory> {
    let raw = root.get("class").or_else(|| root.get("classes"));
    let mut entries: Vec<(String, String)> = Vec::new();

    match raw {
        Some(Value::Array(items)) => {
            for item in items {
                if !item.is_object() {
                    continue;
                }
                let id =
                    string_field(item, &["type_id", "typeId", "id", "tid"]).unwrap_or_default();
                let name = string_field(item, &["type_name", "typeName", "name", "title"])
                    .unwrap_or_default();
                if !name.is_empty() {
                    entries.push((id, name));
                }
            }
        }
        Some(Value::Object(map)) => {
            for (key, value) in map {
                if value.is_object() {
                    let id = string_field(value, &["type_id", "typeId", "id", "tid"])
                        .unwrap_or_else(|| key.trim().to_string());
                    let name = string_field(value, &["type_name", "typeName", "name", "title"])
                        .unwrap_or_else(|| key.trim().to_string());
                    if !name.is_empty() {
                        entries.push((id, name));
                    }
                } else if let Some(name) = value.as_str() {
                    let name = name.trim();
                    if !name.is_empty() {
                        entries.push((key.trim().to_string(), name.to_string()));
                    }
                }
            }
        }
        _ => {}
    }

    let mut seen = std::collections::HashSet::new();
    entries
        .into_iter()
        .filter(|(id, name)| {
            let identity = if id.is_empty() {
                name.as_str()
            } else {
                id.as_str()
            };
            seen.insert(identity.to_string())
        })
        .map(|(id, name)| VodCategory { id, name })
        .collect()
}

/// Normalize episode data into the legacy line string understood by the UI.
///
/// `vod_play_list` shape (used by several hardened spiders):
/// ```json
/// [{ "flag": "线路1", "urls": [{ "name": "第1集", "url": "https://..." }] }]
/// ```
/// The resulting string uses `$$$` between lines, `#` between episodes and a
/// single `$` between an episode name and its address, exactly like upstream.
pub fn normalize_play_fields(item: &Value) -> (Option<String>, Option<String>) {
    let structured = structured_play_strings(item);
    if let Some((from, url)) = structured {
        return (Some(from), Some(url));
    }
    (
        string_field(
            item,
            &["vod_play_from", "vodPlayFrom", "play_from", "playFrom"],
        ),
        string_field(item, &["vod_play_url", "vodPlayUrl", "play_url", "playUrl"]),
    )
}

fn structured_play_strings(item: &Value) -> Option<(String, String)> {
    let raw = item
        .get("vod_play_list")
        .or_else(|| item.get("vodPlayList"))
        .or_else(|| item.get("playList"))?;
    let mut flags: Vec<String> = Vec::new();
    let mut blocks: Vec<String> = Vec::new();

    let groups: Vec<(String, &Value)> = match raw {
        Value::Array(items) => items
            .iter()
            .map(|group| {
                let flag = string_field(group, &["flag", "name", "title"])
                    .unwrap_or_else(|| "播放".to_string());
                (flag, group)
            })
            .collect(),
        Value::Object(map) => map
            .iter()
            .map(|(flag, urls)| (flag.trim().to_string(), urls))
            .collect(),
        _ => return None,
    };

    for (flag, group) in groups {
        let episodes: Vec<String> = match group.get("urls").or_else(|| group.get("episodes")) {
            Some(Value::Array(items)) => items.iter().filter_map(episode_string).collect(),
            Some(Value::Object(map)) => map
                .iter()
                .filter_map(|(name, url)| {
                    let url = url.as_str()?.trim();
                    if url.is_empty() {
                        return None;
                    }
                    Some(format!("{}${}", name.trim(), url))
                })
                .collect(),
            _ if group.is_array() => group
                .as_array()
                .unwrap()
                .iter()
                .filter_map(episode_string)
                .collect(),
            _ => Vec::new(),
        };
        if episodes.is_empty() {
            continue;
        }
        blocks.push(episodes.join("#"));
        flags.push(if flag.is_empty() {
            "播放".to_string()
        } else {
            flag
        });
    }

    if blocks.is_empty() {
        return None;
    }
    Some((flags.join("$$$"), blocks.join("$$$")))
}

fn episode_string(value: &Value) -> Option<String> {
    if let Some(url) = value.as_str() {
        let url = url.trim();
        if url.is_empty() {
            return None;
        }
        return Some(format!("播放${url}"));
    }
    let name = string_field(value, &["name", "title"]).unwrap_or_default();
    let url = string_field(value, &["url", "play_url", "link"])?;
    Some(format!(
        "{}${url}",
        if name.is_empty() { "播放" } else { &name }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_object_categories() {
        let root: Value =
            serde_json::from_str(r#"{"class":{"1":"电视剧","2":{"type_name":"电影"}},"list":[]}"#)
                .unwrap();
        let cats = parse_categories(&root);
        assert_eq!(cats.len(), 2);
        assert_eq!(cats[0].id, "1");
        assert_eq!(cats[0].name, "电视剧");
        assert_eq!(cats[1].id, "2");
        assert_eq!(cats[1].name, "电影");
    }

    #[test]
    fn parses_structured_episodes() {
        let item: Value = serde_json::from_str(
            r#"{"vod_play_list":[{"flag":"线路A","urls":[{"name":"第1集","url":"http://v/1"},{"name":"第2集","url":"http://v/2"}]}]}"#,
        )
        .unwrap();
        let (from, url) = normalize_play_fields(&item);
        assert_eq!(from.as_deref(), Some("线路A"));
        assert_eq!(url.as_deref(), Some("第1集$http://v/1#第2集$http://v/2"));
    }
}
