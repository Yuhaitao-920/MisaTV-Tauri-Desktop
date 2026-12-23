//! 加固壳 payload 候选选择、首页分类兜底与 shim 安全发布
//! （对齐上游 `services/jar_spider/payload_selection.dart`、
//! `catalog_fallback.dart`、`payload_shim_repair.dart`）。
//!
//! 关键背景：一个 jar key 下常缓存多个聚合包，每只壳只装在其中某一个里，
//! `*` 默认记录很可能不含目标类，绝不能无条件当候选。

use std::collections::BTreeSet;

use serde_json::{json, Value};

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// 判定一条 index 记录能否作为候选。
///
/// - exact（`index[className]`）：只要文件存在就收（本类曾验证成功）；
/// - star（`*`）：必须含目标类才收；目标类未知（预热）才放行。
pub fn judge_payload_entry(
    entry_kind: &str,
    file_exists: bool,
    contains_wanted: bool,
    wanted_known: bool,
) -> (bool, &'static str) {
    if !file_exists {
        return (false, "missing-file");
    }
    if entry_kind == "exact" {
        return (true, "exact-record");
    }
    if !wanted_known {
        return (true, "star-no-target");
    }
    if !contains_wanted {
        return (false, "star-lacks-target");
    }
    (true, "star-has-target")
}

/// 从 index 与类存在性查询中选出候选文件名，trusted 精确记录优先。
///
/// 入参：`{ index: {className: name, "*": name}, wantedClass,
///          exists: [name], containsWanted: [name] }`
pub fn select_payload_candidates(input: &Value) -> Value {
    let index = input.get("index").and_then(Value::as_object).cloned().unwrap_or_default();
    let wanted = s(input, "wantedClass");
    let wanted_known = !wanted.trim().is_empty();
    let exists: BTreeSet<String> = input
        .get("exists")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let contains: BTreeSet<String> = input
        .get("containsWanted")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let mut out = Vec::new();
    for (key, val) in &index {
        let Some(name) = val.as_str() else { continue };
        let kind = if key == "*" { "star" } else { "exact" };
        let (accept, reason) = judge_payload_entry(
            kind,
            exists.contains(name),
            contains.contains(name),
            wanted_known,
        );
        if accept {
            out.push(json!({
                "name": name, "trusted": kind == "exact",
                "containsWanted": contains.contains(name),
                "reason": reason,
            }));
        }
    }
    out.sort_by(|a, b| {
        b["trusted"].as_bool().cmp(&a["trusted"].as_bool())
            .then_with(|| a["name"].as_str().cmp(&b["name"].as_str()))
    });
    json!({ "candidates": out, "wantedKnown": wanted_known })
}

/// 首页只给分类时，最多尝试三个不同分类；出现异常立即停止，避免故障源反复超时。
///
/// 入参：`{ classes: [{id, name}], responses: {id: {items, page, pagecount, total, error}} }`
pub fn first_available_category(input: &Value) -> Value {
    let classes = input.get("classes").and_then(Value::as_array).cloned().unwrap_or_default();
    let responses = input.get("responses").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut seen = BTreeSet::new();
    for cat in &classes {
        if seen.len() >= 3 {
            break;
        }
        let id = s(cat, "id");
        if id.trim().is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        let Some(resp) = responses.get(&id) else { continue };
        if b(resp, "error") || resp.get("error").is_some() {
            break;
        }
        let items = resp.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
        if items.is_empty() {
            continue;
        }
        let page = resp.get("page").and_then(Value::as_u64).unwrap_or(1);
        let pagecount = resp.get("pagecount").and_then(Value::as_u64).unwrap_or(0).max(1);
        let total = resp.get("total").and_then(Value::as_u64).unwrap_or(0).max(items.len() as u64);
        return json!({
            "classes": classes, "items": items, "page": page,
            "pagecount": pagecount, "total": total,
            "homeFallback": true, "usedCategory": id,
        });
    }
    Value::Null
}

/// 纯 std 扫描 ZIP central directory 统计 `.class` 条目数。
///
/// 不解压、不执行 jar 内代码；损坏或截断返回 -1。
pub fn class_count_of_jar(bytes: &[u8]) -> i64 {
    // 从尾部向前找 End of Central Directory（0x06054b50），注释最长 65535。
    let max_back = bytes.len().min(65535 + 22);
    let mut eocd = None;
    for pos in (bytes.len().saturating_sub(max_back)..bytes.len()).rev() {
        if pos + 22 > bytes.len() {
            continue;
        }
        if &bytes[pos..pos + 4] == b"PK\x05\x06" {
            eocd = Some(pos);
            break;
        }
    }
    let Some(eocd) = eocd else { return -1 };
    let cd_entries = u16::from_le_bytes([bytes[eocd + 10], bytes[eocd + 11]]) as usize;
    let cd_size = u32::from_le_bytes([
        bytes[eocd + 12], bytes[eocd + 13], bytes[eocd + 14], bytes[eocd + 15],
    ]) as usize;
    let cd_offset = u32::from_le_bytes([
        bytes[eocd + 16], bytes[eocd + 17], bytes[eocd + 18], bytes[eocd + 19],
    ]) as usize;
    if cd_offset + cd_size > bytes.len() {
        return -1;
    }
    let mut cursor = cd_offset;
    let mut count = 0i64;
    for _ in 0..cd_entries {
        if cursor + 46 > cd_offset + cd_size
            || &bytes[cursor..cursor + 4] != b"PK\x01\x02"
        {
            return -1;
        }
        let name_len = u16::from_le_bytes([bytes[cursor + 28], bytes[cursor + 29]]) as usize;
        let extra_len = u16::from_le_bytes([bytes[cursor + 30], bytes[cursor + 31]]) as usize;
        let comment_len = u16::from_le_bytes([bytes[cursor + 32], bytes[cursor + 33]]) as usize;
        let start = cursor + 46;
        let end = start + name_len + extra_len + comment_len;
        if end > cd_offset + cd_size {
            return -1;
        }
        if bytes[start..start + name_len]
            .iter()
            .map(|c| c.to_ascii_lowercase())
            .collect::<Vec<_>>()
            .ends_with(b".class")
        {
            count += 1;
        }
        cursor = end;
    }
    count
}

/// shim 修复产物的安全判定：修复进程被杀会留下截断 jar，类条目数必须不少于输入。
pub fn should_accept_repair(input_classes: i64, fixed_classes: i64, valid: bool) -> bool {
    valid && input_classes >= 0 && fixed_classes >= input_classes
}

/// 判断某次发布是否应采用修复产物（对齐 publishPayloadShim）。
pub fn publish_payload_shim(input: &Value) -> Value {
    let original = input.get("bytes").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect::<Vec<_>>())
        .unwrap_or_default();
    let fixed = input.get("fixedBytes").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u8).collect::<Vec<_>>());
    let input_count = class_count_of_jar(&original);
    let (use_fixed, fixed_count, fixed_len) = match &fixed {
        None => (false, -1, 0usize),
        Some(fb) => {
            let fc = class_count_of_jar(fb);
            (should_accept_repair(input_count, fc, true), fc, fb.len())
        }
    };
    let length = if use_fixed { fixed_len } else { original.len() };
    json!({
        "useFixed": use_fixed,
        "inputClasses": input_count,
        "fixedClasses": fixed_count,
        "length": length,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_requires_target_class() {
        assert_eq!(judge_payload_entry("star", true, false, true), (false, "star-lacks-target"));
        assert_eq!(judge_payload_entry("star", true, true, true), (true, "star-has-target"));
        assert_eq!(judge_payload_entry("star", true, false, false), (true, "star-no-target"));
        assert_eq!(judge_payload_entry("exact", true, false, true), (true, "exact-record"));
        assert_eq!(judge_payload_entry("exact", false, true, true), (false, "missing-file"));
    }

    #[test]
    fn exact_record_wins_over_star() {
        let r = select_payload_candidates(&json!({
            "wantedClass": "com.github.catvod.spider.NewDouBanGuard",
            "index": {
                "*": "default.jar",
                "com.github.catvod.spider.NewDouBanGuard": "wex.jar"
            },
            "exists": ["default.jar", "wex.jar"],
            "containsWanted": ["wex.jar"]
        }));
        assert_eq!(r["candidates"][0]["name"], "wex.jar");
        assert_eq!(r["candidates"][0]["trusted"], true);
        assert_eq!(r["candidates"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn first_available_category_skips_empty_and_caps_three() {
        let r = first_available_category(&json!({
            "classes": [{"id": "a"}, {"id": "b"}, {"id": "c"}, {"id": "d"}],
            "responses": {"a": {"items": []}, "b": {"items": [{"vod_id": "1"}]}}
        }));
        assert_eq!(r["usedCategory"], "b");
        assert_eq!(r["homeFallback"], true);
        assert_eq!(r["total"], 1);
        assert_eq!(r["pagecount"], 1);
    }

    #[test]
    fn first_available_category_stops_on_error() {
        let r = first_available_category(&json!({
            "classes": [{"id": "a"}, {"id": "b"}],
            "responses": {"a": {"error": "timeout"}, "b": {"items": [{"vod_id": "2"}]}}
        }));
        assert_eq!(r, Value::Null);
    }

    #[test]
    fn jar_class_counter_and_repair_guard() {
        // 构造最小 ZIP：EOCD(22) + 2 条 central directory 记录（A.class / B.txt）。
        let mut bytes = Vec::new();
        let cd_offset = 0usize;
        for name in [b"A.class".as_slice(), b"B.txt".as_slice()] {
            let mut e = vec![0x50u8, 0x4b, 0x01, 0x02];
            e.extend_from_slice(&[0u8; 24]);
            e.extend_from_slice(&(name.len() as u16).to_le_bytes());
            e.extend_from_slice(&0u16.to_le_bytes());
            e.extend_from_slice(&0u16.to_le_bytes());
            e.extend_from_slice(&[0u8; 12]);
            e.extend_from_slice(name);
            bytes.extend_from_slice(&e);
        }
        let cd_size = bytes.len();
        bytes.extend_from_slice(b"PK\x05\x06");
        bytes.extend_from_slice(&[0u8; 4]);
        bytes.extend_from_slice(&(2u16).to_le_bytes());
        bytes.extend_from_slice(&(2u16).to_le_bytes());
        bytes.extend_from_slice(&(cd_size as u32).to_le_bytes());
        bytes.extend_from_slice(&(cd_offset as u32).to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        assert_eq!(class_count_of_jar(&bytes), 1);
        assert_eq!(class_count_of_jar(b"not a zip"), -1);
        assert_eq!(should_accept_repair(1, 0, true), false);
        assert_eq!(should_accept_repair(1, 1, true), true);
        assert_eq!(should_accept_repair(1, 5, false), false);
    }
}
