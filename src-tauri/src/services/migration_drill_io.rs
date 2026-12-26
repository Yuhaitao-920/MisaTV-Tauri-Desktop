//! 旧端 LocalStore 迁移演练（对齐上游 `services/viewer/migration_drill.dart`）。
//!
//! 关键约束：
//! - 旧键统一 `ls:<JSON [category, ...parts]>`，只识别 history / favorite /
//!   search / skip / subtitle 五类白名单，网盘凭据等非个人字段不进候选；
//! - 演练写入 `viewer-data/gen-N.json` 与 `.recovery.json`，读回逐字节比对，
//!   任一步骤失败即停在当前失败点，不自动启用未提交候选；
//! - 报告与个人快照分离：对账报告只含类别/计数/摘要，不导出非个人原始内容。

use std::collections::BTreeMap;

use serde_json::{json, Value};

pub const COMMIT_MARKER_PATH: &str = "viewer-data/committed.json";
pub const COMMIT_INTENT_PATH: &str = "viewer-data/commit.intent.json";
/// 上游 `viewer/migration_drill.dart::kViewerDataSchema`。
pub const VIEWER_DATA_SCHEMA: &str = super::upstream_contract_keys::VIEWER_DATA_SCHEMA;
/// 上游 `viewer/migration_drill.dart::pointerPath`。
pub const POINTER_PATH: &str = super::upstream_contract_keys::POINTER_PATH;
/// 上游 `viewer/migration_drill.dart::legacyPath`。
pub const LEGACY_PATH: &str = super::upstream_contract_keys::LEGACY_PATH;

/// 迁移演练全部约定路径（schema / 活动指针 / 旧版路径 / 提交标记 / 提交意图）。
pub fn contract_paths() -> serde_json::Value {
    serde_json::json!({
        "schema": VIEWER_DATA_SCHEMA,
        "pointer": POINTER_PATH,
        "legacy": LEGACY_PATH,
        "commitMarker": COMMIT_MARKER_PATH,
        "commitIntent": COMMIT_INTENT_PATH,
    })
}
pub const HISTORY_CATEGORY: &str = "history";
pub const FAVORITE_CATEGORY: &str = "favorite";
pub const SEARCH_CATEGORY: &str = "search";
pub const SKIP_CATEGORY: &str = "skip";
pub const SUBTITLE_CATEGORY: &str = "subtitle";

fn structured_key(category: &str, parts: &[Value]) -> String {
    let mut arr = Vec::with_capacity(parts.len() + 1);
    arr.push(json!(category));
    arr.extend_from_slice(parts);
    format!("ls:{}", serde_json::to_string(&arr).unwrap_or_else(|_| "[]".into()))
}

pub fn history_legacy_key(key: &str) -> String {
    structured_key(HISTORY_CATEGORY, &[json!(key)])
}
pub fn favorite_legacy_key(key: &str) -> String {
    structured_key(FAVORITE_CATEGORY, &[json!(key)])
}
pub fn search_legacy_key(index: i64) -> String {
    structured_key(SEARCH_CATEGORY, &[json!(index)])
}
pub fn skip_legacy_key(key: &str) -> String {
    structured_key(SKIP_CATEGORY, &[json!(key)])
}
pub fn subtitle_legacy_key(resource: &str, episode: &str) -> String {
    structured_key(SUBTITLE_CATEGORY, &[json!(resource), json!(episode)])
}
pub fn generation_path(generation: i64) -> String {
    format!("viewer-data/gen-{generation}.json")
}
pub fn recovery_path(generation: i64) -> String {
    format!("viewer-data/gen-{generation}.recovery.json")
}

pub fn category_of_key(legacy_key: &str) -> Option<String> {
    let body = legacy_key.strip_prefix("ls:")?;
    let arr: Value = serde_json::from_str(body).ok()?;
    let items = arr.as_array()?;
    if items.is_empty() {
        return None;
    }
    items.first()?.as_str().map(str::to_string)
}

#[derive(Clone, Debug, Default)]
pub struct MigrationReadResult {
    pub content: Option<String>,
    pub exists: bool,
    pub corrupt: bool,
    pub error: String,
}

#[derive(Clone, Debug, Default)]
pub struct MemoryStore {
    pub entries: BTreeMap<String, String>,
    pub corrupt: BTreeMap<String, String>,
    pub readonly: bool,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read_result(&self, path: &str) -> MigrationReadResult {
        if let Some(err) = self.corrupt.get(path) {
            return MigrationReadResult {
                content: None,
                exists: true,
                corrupt: true,
                error: err.clone(),
            };
        }
        match self.entries.get(path) {
            Some(c) => MigrationReadResult {
                content: Some(c.clone()),
                exists: true,
                corrupt: false,
                error: String::new(),
            },
            None => MigrationReadResult::default(),
        }
    }

    pub fn read(&self, path: &str) -> Option<String> {
        let r = self.read_result(path);
        if r.corrupt || !r.exists { None } else { r.content }
    }

    pub fn put_raw(&mut self, path: &str, content: &str) -> bool {
        if self.readonly { return false; }
        self.corrupt.remove(path);
        self.entries.insert(path.to_string(), content.to_string());
        true
    }

    pub fn remove(&mut self, path: &str) -> bool {
        if self.readonly { return false; }
        self.corrupt.remove(path);
        self.entries.remove(path).is_some()
    }

    pub fn keys(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }
}

/// 把 LocalStore 快照适配为迁移源数据；只收白名单类别。
pub fn from_local_store_snapshot(snapshot: &Value, source_version: i64) -> Value {
    let mut records = Vec::new();
    let mut non_personal = BTreeMap::new();
    let mut order = 0i64;
    let Some(obj) = snapshot.as_object() else {
        return json!({ "records": [], "nonPersonal": {}, "sourceVersion": source_version });
    };
    for (k, v) in obj {
        if let Some(cat) = category_of_key(k) {
            if [HISTORY_CATEGORY, FAVORITE_CATEGORY, SEARCH_CATEGORY, SKIP_CATEGORY, SUBTITLE_CATEGORY]
                .contains(&cat.as_str())
            {
                records.push(json!({
                    "legacyKey": k,
                    "category": cat,
                    "value": v,
                    "order": order,
                }));
                order += 1;
                continue;
            }
        }
        non_personal.insert(k.clone(), v.clone());
    }
    records.sort_by_key(|r| r["order"].as_i64().unwrap_or(0));
    json!({
        "records": records,
        "nonPersonal": non_personal,
        "sourceVersion": source_version,
        "recordCount": records.len(),
    })
}

pub fn candidate_json(source: &Value) -> String {
    serde_json::to_string(&json!({
        "schema": "viewer-migration-candidate-v1",
        "records": source.get("records").cloned().unwrap_or(json!([])),
        "sourceVersion": source.get("sourceVersion").cloned().unwrap_or(json!(1)),
    }))
    .unwrap_or_else(|_| "{}".into())
}

pub fn to_comparison_json(source: &Value, candidate: &Value) -> Value {
    let mut by_cat: BTreeMap<String, i64> = BTreeMap::new();
    for rec in source.get("records").and_then(Value::as_array).unwrap_or(&Vec::new()) {
        let cat = rec.get("category").and_then(Value::as_str).unwrap_or("unknown");
        *by_cat.entry(cat.to_string()).or_insert(0) += 1;
    }
    let cand_count = candidate.get("records").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
    let source_count = source.get("records").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
    json!({
        "byCategory": by_cat,
        "sourceCount": source_count,
        "candidateCount": cand_count,
        "exactMatch": serde_json::to_string(source.get("records").unwrap_or(&json!([]))).unwrap_or_default()
            == serde_json::to_string(candidate.get("records").unwrap_or(&json!([]))).unwrap_or_default(),
        "nonPersonalExcluded": source.get("nonPersonal").and_then(Value::as_object).map(|m| m.len()).unwrap_or(0),
    })
}

pub fn to_personal_json(source: &Value) -> Value {
    json!({
        "records": source.get("records").cloned().unwrap_or(json!([])),
        "sourceVersion": source.get("sourceVersion").cloned().unwrap_or(json!(1)),
        "personalOnly": true,
    })
}

/// 执行一次完整迁移演练：候选写入 → 恢复副本 → 回读校验 → 模拟损坏失败点 → 报告。
pub fn run_drill(store: &mut MemoryStore, snapshot: &Value, generation: i64) -> Value {
    let source = from_local_store_snapshot(snapshot, 1);
    let candidate = candidate_json(&source);
    let gen_path = generation_path(generation);
    let rec_path = recovery_path(generation);

    if !store.put_raw(&gen_path, &candidate) {
        return drill_result(false, "writeCandidateFailed", &gen_path, 0);
    }
    if !store.put_raw(&rec_path, &candidate) {
        return drill_result(false, "writeRecoveryCopyFailed", &rec_path, 0);
    }
    let readback = store.read_result(&gen_path);
    if readback.corrupt || readback.content.as_deref() != Some(candidate.as_str()) {
        return drill_result(false, "readbackMismatch", &gen_path, 0);
    }
    let recovery = store.read_result(&rec_path);
    if recovery.corrupt || recovery.content.as_deref() != Some(candidate.as_str()) {
        return drill_result(false, "recoveryMismatch", &rec_path, 0);
    }
    // 故意写入半截候选检验防护：必须能被识别为损坏，不污染正式候选。
    let mut probe = MemoryStore::new();
    let half: String = String::from_utf8_lossy(&candidate.as_bytes()[..candidate.len() / 2]).into_owned();
    probe.put_raw(&gen_path, &half);
    let parsed: Result<Value, _> = serde_json::from_str(probe.read(&gen_path).unwrap_or_default().trim());
    if parsed.is_ok() && candidate.len() > 8 {
        return drill_result(false, "tamperDetectionFailed", &gen_path, 0);
    }
    let parsed_candidate: Value = serde_json::from_str(&candidate).unwrap_or(json!({}));
    let comparison = to_comparison_json(&source, &parsed_candidate);
    json!({
        "ok": true,
        "failurePoint": "",
        "schema": VIEWER_DATA_SCHEMA,
        "path": gen_path,
        "recoveryPath": rec_path,
        "elapsedMs": 0,
        "comparison": comparison,
        "personal": to_personal_json(&source),
        "candidate": parsed_candidate,
    })
}

fn drill_result(ok: bool, point: &str, path: &str, elapsed_ms: i64) -> Value {
    json!({
        "ok": ok,
        "failurePoint": point,
        "path": path,
        "elapsedMs": elapsed_ms,
    })
}

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "historyLegacyKey" => json!({ "key": history_legacy_key(q.get("key").and_then(Value::as_str).unwrap_or("")) }),
        "favoriteLegacyKey" => json!({ "key": favorite_legacy_key(q.get("key").and_then(Value::as_str).unwrap_or("")) }),
        "searchLegacyKey" => json!({ "key": search_legacy_key(q.get("index").and_then(Value::as_i64).unwrap_or(0)) }),
        "skipLegacyKey" => json!({ "key": skip_legacy_key(q.get("key").and_then(Value::as_str).unwrap_or("")) }),
        "subtitleLegacyKey" => json!({
            "key": subtitle_legacy_key(
                q.get("resource").and_then(Value::as_str).unwrap_or(""),
                q.get("episode").and_then(Value::as_str).unwrap_or(""),
            )
        }),
        "categoryOfKey" => json!({ "category": category_of_key(q.get("legacyKey").and_then(Value::as_str).unwrap_or("")) }),
        "contractPaths" => contract_paths(),
        "generationPath" => json!({ "path": generation_path(q.get("generation").and_then(Value::as_i64).unwrap_or(1)) }),
        "recoveryPath" => json!({ "path": recovery_path(q.get("generation").and_then(Value::as_i64).unwrap_or(1)) }),
        "fromLocalStoreSnapshot" => from_local_store_snapshot(
            q.get("snapshot").unwrap_or(&json!({})),
            q.get("sourceVersion").and_then(Value::as_i64).unwrap_or(1),
        ),
        "toComparisonJson" => to_comparison_json(
            q.get("source").unwrap_or(&json!({})),
            q.get("candidate").unwrap_or(&json!({})),
        ),
        "toPersonalJson" => to_personal_json(q.get("source").unwrap_or(&json!({}))),
        "runDrill" => {
            let mut store = MemoryStore::new();
            let generation = q.get("generation").and_then(Value::as_i64).unwrap_or(1);
            run_drill(&mut store, q.get("snapshot").unwrap_or(&json!({})), generation)
        }
        "storeRead" => {
            let mut store = MemoryStore::new();
            let path = q.get("path").and_then(Value::as_str).unwrap_or("");
            if let Some(entries) = q.get("entries").and_then(Value::as_object) {
                for (k, v) in entries {
                    if let Some(s) = v.as_str() { store.put_raw(k, s); }
                }
            }
            if q.get("corrupt").and_then(Value::as_bool).unwrap_or(false) {
                store.corrupt.insert(path.to_string(), "corrupt".into());
            }
            let r = store.read_result(path);
            json!({ "exists": r.exists, "corrupt": r.corrupt, "error": r.error, "content": r.content })
        }
        _ => json!({ "error": "unknown migration_drill_io action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_keys_roundtrip() {
        assert_eq!(category_of_key(&history_legacy_key("abc")), Some("history".into()));
        assert_eq!(category_of_key(&subtitle_legacy_key("r", "e")), Some("subtitle".into()));
        assert_eq!(category_of_key(&search_legacy_key(3)), Some("search".into()));
        assert_eq!(category_of_key("not-json"), None);
        assert_eq!(generation_path(2), "viewer-data/gen-2.json");
        assert_eq!(recovery_path(2), "viewer-data/gen-2.recovery.json");
    }

    #[test]
    fn snapshot_excludes_non_personal_and_drill_passes() {
        let snap = json!({
            history_legacy_key("v1"): {"positionMs": 1000},
            favorite_legacy_key("v1"): true,
            "drive/cookie": "secret-should-not-export"
        });
        let mut store = MemoryStore::new();
        let result = run_drill(&mut store, &snap, 1);
        assert_eq!(result["ok"], true);
        assert_eq!(result["comparison"]["nonPersonalExcluded"], 1);
        assert_eq!(result["comparison"]["sourceCount"], 2);
        assert_eq!(result["comparison"]["exactMatch"], true);
        assert!(result["personal"].to_string().contains("history"));
        assert!(!result["personal"].to_string().contains("secret-should-not-export"));
    }
}
