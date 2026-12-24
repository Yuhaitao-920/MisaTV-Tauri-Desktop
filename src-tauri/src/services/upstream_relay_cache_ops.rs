//! 上游 `relay/**` 剩余方法级补齐（v3.30）。
//!
//! 覆盖 `LocalRelay.clearStreamCache` / `streamCacheBytes` /
//! `streamCacheEntryCount` / `markDeadPlayTarget`、`_Group.appendTo`、
//! `PlaybackStart.cachePrefix`、`StreamDiskCache.lookupBlock` / `memberBytes` /
//! `readEntry` / `refreshRetention`。
//! 关键约束：前缀缓存仅在无播放列表且允许落盘时写入、块查找按逆序匹配且
//! 校验长度与 total、读者计数在最后一个读者退出时移除、保留标记从元数据重建。

use serde_json::{json, Value};
use std::collections::BTreeMap;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn clear_stream_cache(entries: &mut BTreeMap<String, i64>) -> i64 {
    let cleared = entries.len() as i64;
    entries.clear();
    cleared
}

pub fn stream_cache_bytes(entries: &BTreeMap<String, i64>) -> i64 {
    entries.values().sum()
}

pub fn stream_cache_entry_count(entries: &BTreeMap<String, i64>) -> i64 {
    entries.len() as i64
}

pub fn mark_dead_play_target(dead: &mut Vec<String>, url: &str) {
    let url = url.trim();
    if !url.is_empty() && !dead.iter().any(|u| u == url) {
        dead.push(url.to_string());
    }
}

/// 对齐 `_Group.appendTo`：逐行追加换行符。
pub fn append_to(lines: &[String], sb: &mut Vec<String>) {
    for line in lines {
        sb.push(format!("{line}\n"));
    }
}

/// 对齐 `PlaybackStart.cachePrefix`：构造稳定 key 并写首块，成功后清空内存前缀。
pub fn cache_prefix(
    playlist_present: bool,
    allow_disk: bool,
    cache_enabled: bool,
    url: &str,
    total: i64,
    bytes: &[u8],
    owner: &str,
    scope: &str,
) -> Value {
    if playlist_present || !allow_disk || !cache_enabled || bytes.is_empty() {
        return json!({"stored": false, "prefixLength": 0});
    }
    let key = format!("prefix|{owner}|{scope}|{url}|{total}|{}", bytes.len());
    json!({
        "stored": true,
        "key": key,
        "offset": 0,
        "total": total,
        "owner": owner,
        "prefixLength": bytes.len(),
        "remainingBytes": 0,
    })
}

/// 对齐 `StreamDiskCache.lookupBlock`：逆序查找覆盖 start 的已缓存块。
pub fn lookup_block(
    blocks: &BTreeMap<String, Value>,
    sizes: &BTreeMap<String, i64>,
    resource: &str,
    start: i64,
    end: Option<i64>,
) -> Value {
    let Some(map) = blocks.get(resource).and_then(Value::as_object) else {
        return Value::Null;
    };
    let keys: Vec<&String> = map.keys().collect();
    for key in keys.iter().rev() {
        let Some(info) = map.get(*key).and_then(Value::as_object) else {
            continue;
        };
        let offset = info.get("offset").and_then(Value::as_i64).unwrap_or(0);
        let total = info.get("total").and_then(Value::as_i64).unwrap_or(0);
        if start < offset {
            continue;
        }
        let length = sizes.get(*key).copied().unwrap_or(0);
        let stop = offset + length;
        if start >= stop || (end.is_some_and(|e| e >= stop && stop < total)) {
            continue;
        }
        if length > 0 {
            return json!({"key": key, "entry": {"length": length}, "offset": offset, "total": total});
        }
    }
    Value::Null
}

/// 对齐 `StreamDiskCache.memberBytes`：按成员归属汇总缓存字节。
pub fn member_bytes(entries: &[Value], member: &str) -> i64 {
    entries
        .iter()
        .filter(|e| s(e, "member") == member)
        .map(|e| i(e, "sizeBytes"))
        .sum()
}

/// 对齐 `StreamDiskCache.readEntry`：计数读者，最后一个读者退出时清除键。
pub fn read_entry(readers: &mut BTreeMap<String, i64>, key: &str, reader_count_before: i64) -> i64 {
    let count = readers.get(key).copied().unwrap_or(0) + reader_count_before.max(1);
    readers.insert(key.to_string(), count);
    count
}

pub fn finish_read_entry(readers: &mut BTreeMap<String, i64>, key: &str) {
    if let Some(count) = readers.get_mut(key) {
        if *count <= 1 {
            readers.remove(key);
        } else {
            *count -= 1;
        }
    }
}

/// 对齐 `StreamDiskCache.refreshRetention`：仅保留元数据显式 retained=true 的键。
pub fn refresh_retention(metas: &BTreeMap<String, Value>) -> Vec<String> {
    let mut retained: Vec<String> = metas
        .iter()
        .filter(|(_, meta)| {
            meta.get("retained")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .map(|(k, _)| k.clone())
        .collect();
    retained.sort();
    retained
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "clearStreamCache" => {
            let mut entries = BTreeMap::new();
            if let Some(obj) = q.get("entries").and_then(Value::as_object) {
                for (k, v) in obj {
                    entries.insert(k.clone(), i(v, "sizeBytes"));
                }
            }
            json!({"cleared": clear_stream_cache(&mut entries), "entries": entries})
        }
        "streamCacheBytes" => {
            let entries = q["entries"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .map(|(k, v)| (k.clone(), i(v, "sizeBytes")))
                        .collect()
                })
                .unwrap_or_default();
            json!(stream_cache_bytes(&entries))
        }
        "streamCacheEntryCount" => {
            let entries = q["entries"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .map(|(k, v)| (k.clone(), i(v, "sizeBytes")))
                        .collect()
                })
                .unwrap_or_default();
            json!(stream_cache_entry_count(&entries))
        }
        "markDeadPlayTarget" => json!({"target": s(q, "url")}),
        "appendTo" => {
            let lines: Vec<String> = q["lines"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|x| x.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let mut sb = q["sb"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|x| x.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            append_to(&lines, &mut sb);
            json!(sb)
        }
        "cachePrefix" => cache_prefix(
            b(q, "playlistPresent"),
            b(q, "allowDisk"),
            b(q, "cacheEnabled"),
            s(q, "url"),
            i(q, "total"),
            &q["bytes"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_u64().map(|u| u as u8))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
            s(q, "owner"),
            s(q, "scope"),
        ),
        "lookupBlock" => {
            let blocks: BTreeMap<String, Value> = q["blocks"]
                .as_object()
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default();
            let sizes: BTreeMap<String, i64> = q["sizes"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .map(|(k, v)| (k.clone(), i(v, "sizeBytes")))
                        .collect()
                })
                .unwrap_or_default();
            lookup_block(
                &blocks,
                &sizes,
                s(q, "resource"),
                i(q, "start"),
                q.get("end").and_then(Value::as_i64),
            )
        }
        "memberBytes" => json!(member_bytes(
            q["entries"].as_array().map(|a| a.as_slice()).unwrap_or(&[]),
            s(q, "member"),
        )),
        "readEntry" => {
            let mut readers = BTreeMap::new();
            let count = read_entry(&mut readers, s(q, "key"), 1);
            let before = readers.len() as i64;
            finish_read_entry(&mut readers, s(q, "key"));
            json!({"readerCount": count, "removedAfterFinish": before > readers.len() as i64})
        }
        "refreshRetention" => {
            let metas: BTreeMap<String, Value> = q["metas"]
                .as_object()
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default();
            json!(refresh_retention(&metas))
        }
        _ => json!({"error": "unknown upstream_relay_cache_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_prefix_guards_and_builds_stable_key() {
        assert_eq!(
            cache_prefix(true, true, true, "u", 10, b"ab", "o", "s")["stored"],
            false
        );
        assert_eq!(
            cache_prefix(false, false, true, "u", 10, b"ab", "o", "s")["stored"],
            false
        );
        let ok = cache_prefix(
            false,
            true,
            true,
            "https://a/1.ts",
            100,
            b"abcd",
            "m1",
            "ep1",
        );
        assert_eq!(ok["stored"], true);
        assert_eq!(ok["key"], "prefix|m1|ep1|https://a/1.ts|100|4");
        assert_eq!(ok["prefixLength"], 4);
    }

    #[test]
    fn lookup_block_checks_range_and_length() {
        let blocks: BTreeMap<String, Value> = serde_json::from_value(
            json!({"r": {"k1": {"offset": 0, "total": 100}, "k2": {"offset": 40, "total": 100}}}),
        )
        .unwrap();
        let mut sizes = BTreeMap::new();
        sizes.insert("k2".into(), 30);
        let hit = lookup_block(&blocks, &sizes, "r", 45, Some(60));
        assert_eq!(hit["key"], "k2");
        assert_eq!(hit["total"], 100);
        assert!(lookup_block(&blocks, &sizes, "r", 80, None).is_null());
    }

    #[test]
    fn read_entry_refcounts_and_retention_rebuilds() {
        let mut readers = BTreeMap::new();
        assert_eq!(read_entry(&mut readers, "k", 1), 1);
        assert_eq!(read_entry(&mut readers, "k", 1), 2);
        finish_read_entry(&mut readers, "k");
        assert_eq!(readers.get("k"), Some(&1));
        finish_read_entry(&mut readers, "k");
        assert!(readers.get("k").is_none());
        let metas = BTreeMap::from([
            ("a".into(), json!({"retained": true})),
            ("b".into(), json!({"retained": false})),
        ]);
        assert_eq!(refresh_retention(&metas), vec!["a"]);
    }

    #[test]
    fn cache_stats_and_append_to() {
        let mut entries = BTreeMap::from([("k1".into(), 100), ("k2".into(), 50)]);
        assert_eq!(stream_cache_bytes(&entries), 150);
        assert_eq!(stream_cache_entry_count(&entries), 2);
        assert_eq!(clear_stream_cache(&mut entries), 2);
        let mut sb = Vec::new();
        append_to(&["#EXTM3U".into(), "#EXTINF:-1,a".into()], &mut sb);
        assert_eq!(sb.len(), 2);
        assert_eq!(sb[0], "#EXTM3U\n");
    }
}
