//! 上游 `subtitle` / `sync` / `timeline_preview` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `AssrtDetail.collectCjk`、`SubtitleChoice.restoreFile`、
//! `SubtitleQuery.withCustomKeyword`、`SubtitleCandidate.exactOf`、
//! `HistorySyncSnapshot.stringMapOf`、`HistorySyncStreamMerger.addAll`、
//! `MediaServerTrickplayInfo.toMetadata` 与 `TimelinePreviewSource.addPlainOrUnit`。
//! 关键约束：CJK 词组至少 2 字且去重、精确标题比较忽略大小写与空白、
//! 字符串映射丢弃空键空值、事件按幂等键合并、无效 Trickplay 元数据返回 null。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

static CJK: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\u{4e00}-\u{9fff}]{2,}").unwrap());

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}

/// 对齐 `AssrtDetail.collectCjk`：提取连续两个及以上汉字并去重。
pub fn collect_cjk(source: &str, cjk: &mut Vec<String>) {
    for m in CJK.find_iter(source) {
        let token = m.as_str().trim();
        if !token.is_empty() && !cjk.iter().any(|x| x == token) {
            cjk.push(token.to_string());
        }
    }
}

/// 对齐 `SubtitleChoice.restoreFile`：按字幕名从缓存恢复文件记录。
pub fn restore_file(cached: Option<&[Value]>, name: &str) -> Value {
    if name.is_empty() {
        return Value::Null;
    }
    let Some(list) = cached else {
        return Value::Null;
    };
    match list.iter().find(|e| s(e, "name") == name) {
        Some(entry) => json!({
            "name": s(entry, "name"),
            "url": s(entry, "url"),
            "path": s(entry, "path"),
            "language": s(entry, "language"),
        }),
        None => Value::Null,
    }
}

/// 对齐 `SubtitleQuery.withCustomKeyword`：仅替换自定义关键词。
pub fn with_custom_keyword(query: &Value, keyword: &str) -> Value {
    let mut next = query.clone();
    next["customKeyword"] = json!(keyword);
    next
}

/// 对齐 `SubtitleCandidate.exactOf`：want 为空视为非精确，否则忽略大小写与空白全等。
pub fn exact_of(want: &str, candidate_title: &str) -> i64 {
    if want.is_empty() {
        return 1;
    }
    let normalized: String = candidate_title
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let want_norm: String = want
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if !normalized.is_empty() && normalized == want_norm {
        0
    } else {
        1
    }
}

/// 对齐 `HistorySyncSnapshot.stringMapOf`：丢弃空键与空值。
pub fn string_map_of(raw: &Value) -> Value {
    let Some(map) = raw.as_object() else {
        return json!({});
    };
    let mut out = serde_json::Map::new();
    for (k, v) in map {
        let key = k.as_str();
        let value = v
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| v.to_string());
        if key.is_empty() || value.is_empty() || value == "null" {
            continue;
        }
        out.insert(key.to_string(), json!(value));
    }
    Value::Object(out)
}

/// 对齐 `HistorySyncStreamMerger.addAll`：按事件键幂等追加。
pub fn add_all(events: &mut Vec<Value>, incoming: &[Value]) -> i64 {
    let mut added = 0;
    for event in incoming {
        let key = event.get("eventKey").and_then(Value::as_str).unwrap_or("");
        if !key.is_empty()
            && events
                .iter()
                .any(|e| e.get("eventKey").and_then(Value::as_str) == Some(key))
        {
            continue;
        }
        events.push(event.clone());
        added += 1;
    }
    added
}

/// 对齐 `MediaServerTrickplayInfo.toMetadata`：valid 或尺寸/间隔非法时返回 null。
pub fn to_metadata(info: &Value) -> Value {
    if !info.get("valid").and_then(Value::as_bool).unwrap_or(false) {
        return Value::Null;
    }
    let tile_width = i(info, "tileWidth");
    let tile_height = i(info, "tileHeight");
    let columns = i(info, "columns");
    let rows = i(info, "rows");
    let interval_ms = i(info, "intervalMs");
    let tile_count = i(info, "tileCount");
    if tile_width <= 0
        || tile_height <= 0
        || columns <= 0
        || rows <= 0
        || interval_ms <= 0
        || tile_count <= 0
    {
        return Value::Null;
    }
    json!({
        "tileWidth": tile_width,
        "tileHeight": tile_height,
        "columns": columns,
        "rows": rows,
        "intervalMs": interval_ms,
        "tileCount": tile_count,
        "imageWidth": i(info, "imageWidth"),
        "imageHeight": i(info, "imageHeight"),
    })
}

/// 对齐 `TrickplayTileMapper.tilesCovering`：按目标时间计算覆盖的单个 tile。
pub fn tiles_covering(target_ms: i64, duration_ms: i64, metadata: &Value) -> Vec<Value> {
    let interval_ms = i(metadata, "intervalMs");
    let tile_count = i(metadata, "tileCount");
    if target_ms < 0 || duration_ms <= 0 || interval_ms <= 0 || tile_count <= 0 {
        return Vec::new();
    }
    let mut us = target_ms * 1000;
    let dur_us = duration_ms * 1000;
    let interval_us = interval_ms * 1000;
    if us >= dur_us {
        us = if dur_us % interval_us == 0 {
            dur_us - 1
        } else {
            dur_us
        };
    }
    let index = us / interval_us;
    if index < 0 || index >= tile_count {
        return Vec::new();
    }
    vec![json!({
        "index": index,
        "tileWidth": i(metadata, "tileWidth"),
        "tileHeight": i(metadata, "tileHeight"),
        "columns": i(metadata, "columns"),
        "rows": i(metadata, "rows"),
        "startMs": index * interval_ms,
    })]
}

/// 对齐 `TimelinePreviewSource.addPlainOrUnit`：按 loader 类型分流。
pub fn add_plain_or_unit(providers: &mut Vec<Value>, loader: Option<&Value>, label: &str) {
    let Some(loader) = loader else {
        return;
    };
    if loader.get("kind").and_then(Value::as_str) == Some("unit") {
        providers.push(json!({"label": label, "unit": loader}));
    } else if loader.get("kind").and_then(Value::as_str) == Some("plain") {
        providers.push(json!({"label": label, "plain": loader}));
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "collectCjk" => {
            let mut cjk = q["cjk"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            collect_cjk(s(q, "source"), &mut cjk);
            json!(cjk)
        }
        "restoreFile" => restore_file(
            Some(
                q["cached"]
                    .as_array()
                    .map(|a| a.as_slice())
                    .unwrap_or_default(),
            ),
            s(q, "name"),
        ),
        "withCustomKeyword" => {
            with_custom_keyword(q.get("query").unwrap_or(&json!({})), s(q, "keyword"))
        }
        "exactOf" => json!(exact_of(s(q, "want"), s(q, "title"))),
        "stringMapOf" => string_map_of(q.get("raw").unwrap_or(&Value::Null)),
        "addAll" => {
            let mut events = q["events"].as_array().cloned().unwrap_or_default();
            let added = add_all(
                &mut events,
                q["incoming"]
                    .as_array()
                    .map(|a| a.as_slice())
                    .unwrap_or(&[]),
            );
            json!({"added": added, "events": events})
        }
        "toMetadata" => to_metadata(q.get("info").unwrap_or(&json!({}))),
        "tilesCovering" => json!(tiles_covering(
            i(q, "targetMs"),
            i(q, "durationMs"),
            q.get("metadata").unwrap_or(&json!({})),
        )),
        "addPlainOrUnit" => {
            let mut providers = q["providers"].as_array().cloned().unwrap_or_default();
            add_plain_or_unit(&mut providers, q.get("loader"), s(q, "label"));
            json!(providers)
        }
        _ => json!({"error": "unknown upstream_subtitle_sync_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_cjk_extracts_chinese_phrases_once() {
        let mut out = Vec::new();
        collect_cjk("钢铁侠 钢铁侠 Iron Man 复仇者联盟", &mut out);
        assert_eq!(out, vec!["钢铁侠", "复仇者联盟"]);
        let mut none = Vec::new();
        collect_cjk("a b 中", &mut none);
        assert!(none.is_empty());
    }

    #[test]
    fn exact_of_normalizes_case_and_spaces() {
        assert_eq!(exact_of("", "anything"), 1);
        assert_eq!(exact_of("Iron Man", " i r o n   m a n "), 0);
        assert_eq!(exact_of("Iron Man", "Iron Man 2"), 1);
    }

    #[test]
    fn string_map_of_and_add_all_are_conservative() {
        let out = string_map_of(&json!({"a": "1", "b": "", "": "x", "c": 42}));
        assert_eq!(out, json!({"a": "1", "c": "42"}));
        let mut events = vec![json!({"eventKey": "k1"})];
        assert_eq!(
            add_all(
                &mut events,
                &[json!({"eventKey": "k1"}), json!({"eventKey": "k2"})]
            ),
            1
        );
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn metadata_and_provider_dispatch() {
        assert!(to_metadata(&json!({"valid": false})).is_null());
        let meta = to_metadata(
            &json!({"valid": true, "tileWidth": 160, "tileHeight": 90, "columns": 10, "rows": 10, "intervalMs": 1000, "tileCount": 100}),
        );
        assert_eq!(meta["tileCount"], 100);
        let mut providers = Vec::new();
        add_plain_or_unit(&mut providers, None, "a");
        add_plain_or_unit(&mut providers, Some(&json!({"kind": "unit"})), "b");
        add_plain_or_unit(&mut providers, Some(&json!({"kind": "plain"})), "c");
        assert_eq!(providers.len(), 2);
        assert!(providers[0].get("unit").is_some());
        assert!(providers[1].get("plain").is_some());
    }

    #[test]
    fn tiles_covering_clamps_to_duration_and_tile_count() {
        let meta = json!({"intervalMs": 1000, "tileCount": 10, "tileWidth": 160, "tileHeight": 90, "columns": 5, "rows": 2});
        assert_eq!(tiles_covering(2500, 10_000, &meta)[0]["index"], 2);
        assert_eq!(tiles_covering(10_000, 10_000, &meta)[0]["index"], 9);
        assert!(tiles_covering(-1, 10_000, &meta).is_empty());
        assert_eq!(
            tiles_covering(1000, 1000, &json!({"intervalMs": 1000, "tileCount": 1}))[0]["index"],
            0
        );
        assert!(
            tiles_covering(1000, 1000, &json!({"intervalMs": 1000, "tileCount": 0})).is_empty()
        );
    }
}
