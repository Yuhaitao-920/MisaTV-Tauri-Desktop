//! 备份导入决策守卫（对齐上游 `lib/services/viewer/backup_import_policy.dart`）。
//!
//! 在归一化之前按原始备份来源检查四类个人数据：
//! - 逐项校验元素关键字段与类型，混合好坏条目按整类损坏处理并拒绝导入；
//! - Win-Box 令牌值必须是非空字符串，绝不把数字/对象 toString 后当凭据；
//! - 合法显式空列表只有确认覆盖后才清空；缺失/未知格式保留本地；
//! - 所有判断都是纯函数，不修改磁盘状态，便于预览与独立自检。

use serde_json::{Map, Value};

pub const K_BACKUP_PROTECTED_CATEGORIES: [&str; 4] = [
    "favorites",
    "history",
    "searchHistory",
    "driveAccounts",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupImportFormat {
    NativeMisa,
    WinBoxBackup,
    WinBoxUserConfig,
    Unknown,
}

impl BackupImportFormat {
    pub fn wire(self) -> &'static str {
        match self {
            Self::NativeMisa => "nativeMisa",
            Self::WinBoxBackup => "winBoxBackup",
            Self::WinBoxUserConfig => "winBoxUserConfig",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupFieldPresence {
    Missing,
    ExplicitEmpty,
    Present,
    Corrupted,
}

impl BackupFieldPresence {
    pub fn wire(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::ExplicitEmpty => "explicitEmpty",
            Self::Present => "present",
            Self::Corrupted => "corrupted",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupImportAction {
    KeepLocal,
    ClearLocal,
    ReplaceWithImported,
    RejectCorrupted,
    NeedsConfirmation,
}

impl BackupImportAction {
    pub fn wire(self) -> &'static str {
        match self {
            Self::KeepLocal => "keepLocal",
            Self::ClearLocal => "clearLocal",
            Self::ReplaceWithImported => "replaceWithImported",
            Self::RejectCorrupted => "rejectCorrupted",
            Self::NeedsConfirmation => "needsConfirmation",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupCategoryDecision {
    pub category: &'static str,
    pub presence: BackupFieldPresence,
    pub action: BackupImportAction,
    pub imported_value: Vec<Value>,
    pub reason: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupImportDecision {
    pub format: BackupImportFormat,
    pub categories: Vec<BackupCategoryDecision>,
}

impl BackupImportDecision {
    pub fn preview_lines(&self) -> Vec<String> {
        let mut lines = vec![format!("格式：{}", self.format.wire())];
        for c in &self.categories {
            let label = match c.category {
                "favorites" => "收藏",
                "history" => "观看历史",
                "searchHistory" => "搜索历史",
                "driveAccounts" => "网盘账号",
                _ => c.category,
            };
            let line = match c.action {
                BackupImportAction::KeepLocal => format!("{label}：缺失或格式未携带 → 保留本地"),
                BackupImportAction::RejectCorrupted => {
                    format!("{label}：内容损坏（{}）→ 拒绝导入", c.reason)
                }
                BackupImportAction::NeedsConfirmation => {
                    if c.presence == BackupFieldPresence::ExplicitEmpty {
                        format!("{label}：备份显式为空白 → 确认后清空本地")
                    } else {
                        format!("{label}：备份含 {} 条 → 确认后替换本地", c.imported_value.len())
                    }
                }
                BackupImportAction::ClearLocal => format!("{label}：确认清空本地"),
                BackupImportAction::ReplaceWithImported => {
                    format!("{label}：将替换为导入的 {} 条", c.imported_value.len())
                }
            };
            lines.push(line);
        }
        lines
    }

    pub fn has_corrupted(&self) -> bool {
        self.categories
            .iter()
            .any(|c| c.action == BackupImportAction::RejectCorrupted)
    }

    pub fn needs_confirmation(&self) -> bool {
        self.categories
            .iter()
            .any(|c| c.action == BackupImportAction::NeedsConfirmation)
    }
}

struct FieldState {
    presence: BackupFieldPresence,
    value: Vec<Value>,
    reason: &'static str,
}

impl FieldState {
    fn missing(reason: &'static str) -> Self {
        Self {
            presence: BackupFieldPresence::Missing,
            value: Vec::new(),
            reason,
        }
    }
    fn corrupted(reason: &'static str) -> Self {
        Self {
            presence: BackupFieldPresence::Corrupted,
            value: Vec::new(),
            reason,
        }
    }
}

struct SourceView {
    format: BackupImportFormat,
    root: Option<Map<String, Value>>,
    drive_tokens: Option<Map<String, Value>>,
    drive_tokens_corrupted: bool,
    unsupported_version: bool,
}

fn decode_map(raw: Option<&Value>) -> Option<Map<String, Value>> {
    match raw? {
        Value::Object(m) => Some(m.clone()),
        Value::String(s) if !s.trim().is_empty() => {
            serde_json::from_str::<Value>(s.trim()).ok()?.as_object().cloned()
        }
        _ => None,
    }
}

fn decode_user_config(raw: Option<&Value>) -> Option<Map<String, Value>> {
    let map = decode_map(raw)?;
    if map.contains_key("sources") || map.contains_key("profiles") {
        return Some(map);
    }
    if let Some(inner) = map.get("user-config") {
        return decode_map(Some(inner));
    }
    None
}

fn parse_source(raw_text: &str) -> SourceView {
    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(raw_text) else {
        return SourceView {
            format: BackupImportFormat::Unknown,
            root: None,
            drive_tokens: None,
            drive_tokens_corrupted: false,
            unsupported_version: false,
        };
    };
    let kind = map.get("kind").and_then(Value::as_str).unwrap_or("");
    let format = map.get("format").and_then(Value::as_str).unwrap_or("");
    if kind == "kniephos-backup" || format == "kniephos-backup" {
        let version = map.get("version").and_then(Value::as_i64);
        return SourceView {
            format: BackupImportFormat::NativeMisa,
            root: Some(map),
            drive_tokens: None,
            drive_tokens_corrupted: false,
            unsupported_version: version != Some(1),
        };
    }
    if kind == "win-box-backup" || map.get("app").and_then(Value::as_str) == Some("win-box") {
        let settings = map.get("settings").and_then(Value::as_object);
        let user_config = settings.and_then(|s| decode_user_config(s.get("userConfig")));
        let tokens_raw = settings.and_then(|s| s.get("driveTokens"));
        let tokens_corrupted = match tokens_raw {
            None | Some(Value::Object(_)) => false,
            _ => true,
        };
        let tokens = tokens_raw.and_then(Value::as_object).cloned();
        return SourceView {
            format: BackupImportFormat::WinBoxBackup,
            root: user_config,
            drive_tokens: tokens,
            drive_tokens_corrupted: tokens_corrupted,
            unsupported_version: false,
        };
    }
    if let Some(user_config) = decode_user_config(Some(&Value::Object(map))) {
        return SourceView {
            format: BackupImportFormat::WinBoxUserConfig,
            root: Some(user_config),
            drive_tokens: None,
            drive_tokens_corrupted: false,
            unsupported_version: false,
        };
    }
    SourceView {
        format: BackupImportFormat::Unknown,
        root: None,
        drive_tokens: None,
        drive_tokens_corrupted: false,
        unsupported_version: false,
    }
}

fn is_nonempty_string(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
}

fn is_optional_string(v: Option<&Value>) -> bool {
    v.map(|x| x.is_string()).unwrap_or(true)
}

fn is_optional_num(v: Option<&Value>) -> bool {
    v.map(|x| x.is_number()).unwrap_or(true)
}

fn is_optional_bool(v: Option<&Value>) -> bool {
    v.map(|x| x.is_boolean()).unwrap_or(true)
}

fn valid_favorite_item(raw: &Value) -> bool {
    let Some(m) = raw.as_object() else {
        return false;
    };
    if !is_nonempty_string(m.get("key")) {
        return false;
    }
    if !is_optional_string(m.get("name")) || !is_optional_num(m.get("createdAt")) || !is_optional_num(m.get("updatedAt")) {
        return false;
    }
    if m.contains_key("hasUpdate") && !is_optional_bool(m.get("hasUpdate")) {
        return false;
    }
    for field in [
        "sourceKey", "sourceName", "vodId", "pic", "remarks", "year", "type",
        "title", "note", "updateSignature", "updateNote",
    ] {
        if let Some(v) = m.get(field) {
            if !v.is_null() && !v.is_string() {
                return false;
            }
        }
    }
    true
}

fn valid_history_item(raw: &Value) -> bool {
    let Some(m) = raw.as_object() else {
        return false;
    };
    if !is_nonempty_string(m.get("key")) || !m.get("name").map(|v| v.is_string()).unwrap_or(false) {
        return false;
    }
    if !is_optional_num(m.get("updatedAt")) {
        return false;
    }
    for field in ["episodeIndex", "positionMs", "durationMs"] {
        if let Some(v) = m.get(field).filter(|v| !v.is_null()) {
            let Some(n) = v.as_f64() else {
                return false;
            };
            if n < 0.0 || !n.is_finite() || n.fract() != 0.0 {
                return false;
            }
        }
    }
    if let Some(h) = m.get("headers") {
        if !h.is_null() && !h.is_object() {
            return false;
        }
    }
    for field in [
        "sourceKey", "sourceName", "vodId", "detailRequestId", "detailLookupId", "pic", "remarks",
        "flag", "episodeName", "url", "rawUrl",
    ] {
        if let Some(v) = m.get(field) {
            if !v.is_null() && !v.is_string() {
                return false;
            }
        }
    }
    true
}

fn valid_search_history_item(raw: &Value) -> bool {
    raw.as_str().map(|s| !s.trim().is_empty()).unwrap_or(false)
}

fn valid_drive_account_item(raw: &Value) -> bool {
    let Some(m) = raw.as_object() else {
        return false;
    };
    if !is_nonempty_string(m.get("provider")) {
        return false;
    }
    let cookie = m.get("cookie");
    if !is_optional_string(cookie) {
        return false;
    }
    if !is_optional_string(m.get("username")) || !is_optional_num(m.get("updatedAt")) {
        return false;
    }
    let extra = match m.get("extra") {
        None | Some(Value::Null) => None,
        Some(Value::Object(e)) => Some(e),
        _ => return false,
    };
    let mut extra_map = std::collections::HashMap::new();
    if let Some(e) = extra {
        for (k, v) in e {
            if !v.is_string() {
                return false;
            }
            extra_map.insert(k.trim().to_string(), v.as_str().unwrap_or("").to_string());
        }
    }
    let has_cookie = cookie
        .and_then(Value::as_str)
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let has_token = ["token", "cookie"]
        .iter()
        .any(|k| extra_map.get(*k).map(|s| !s.trim().is_empty()).unwrap_or(false));
    has_cookie || has_token
}

fn inspect_native_list(root: &Map<String, Value>, key: &str, valid: fn(&Value) -> bool) -> FieldState {
    let Some(value) = root.get(key) else {
        return FieldState::missing("fieldMissing");
    };
    let Some(list) = value.as_array() else {
        return FieldState::corrupted("fieldNotList");
    };
    for item in list {
        if !valid(item) {
            return FieldState::corrupted("invalidItem");
        }
    }
    if list.is_empty() {
        return FieldState {
            presence: BackupFieldPresence::ExplicitEmpty,
            value: Vec::new(),
            reason: "explicitEmptyList",
        };
    }
    FieldState {
        presence: BackupFieldPresence::Present,
        value: list.clone(),
        reason: "",
    }
}

fn inspect_win_box_drive_accounts(source: &SourceView) -> FieldState {
    if source.drive_tokens_corrupted {
        return FieldState::corrupted("winBoxTokensNotMap");
    }
    let Some(tokens) = source.drive_tokens.as_ref() else {
        return FieldState::missing("winBoxNoTokens");
    };
    if tokens.is_empty() {
        return FieldState::missing("winBoxNoTokens");
    }
    let mut accounts = Vec::new();
    for (provider, raw) in tokens {
        if provider.trim().is_empty() {
            return FieldState::corrupted("winBoxProviderInvalid");
        }
        // 绝不把非字符串值 toString 后当令牌。
        let Some(cookie) = raw.as_str() else {
            return FieldState::corrupted("winBoxTokenNotString");
        };
        if cookie.trim().is_empty() {
            return FieldState::corrupted("winBoxTokenEmpty");
        }
        accounts.push(serde_json::json!({
            "provider": provider.trim(), "cookie": cookie.trim(),
        }));
    }
    FieldState {
        presence: BackupFieldPresence::Present,
        value: accounts,
        reason: "",
    }
}

fn decide_category(
    category: &'static str,
    field: FieldState,
    overwrite_confirmed: bool,
) -> BackupCategoryDecision {
    let (action, reason) = match field.presence {
        BackupFieldPresence::Missing => (BackupImportAction::KeepLocal, field.reason),
        BackupFieldPresence::Corrupted => (BackupImportAction::RejectCorrupted, field.reason),
        BackupFieldPresence::ExplicitEmpty => {
            if overwrite_confirmed {
                (BackupImportAction::ClearLocal, "explicitEmptyConfirmed")
            } else {
                (BackupImportAction::NeedsConfirmation, "explicitEmptyNeedsOverwriteConfirm")
            }
        }
        BackupFieldPresence::Present => {
            if overwrite_confirmed {
                (BackupImportAction::ReplaceWithImported, "overwriteConfirmed")
            } else {
                (BackupImportAction::NeedsConfirmation, "overwriteNeedsConfirm")
            }
        }
    };
    BackupCategoryDecision {
        category,
        presence: field.presence,
        action,
        imported_value: field.value,
        reason,
    }
}

/// 纯函数：在归一化之前判断四类本地数据该如何处理。
pub fn decide_backup_import(raw_backup_text: &str, overwrite_confirmed: bool) -> BackupImportDecision {
    let source = parse_source(raw_backup_text);
    let mut categories = Vec::with_capacity(4);
    for category in K_BACKUP_PROTECTED_CATEGORIES {
        let field = if source.unsupported_version {
            FieldState::corrupted("unsupportedVersion")
        } else if source.format == BackupImportFormat::NativeMisa {
            let root = source.root.as_ref();
            match (category, root) {
                ("favorites", Some(r)) => inspect_native_list(r, "favorites", valid_favorite_item),
                ("history", Some(r)) => inspect_native_list(r, "history", valid_history_item),
                ("searchHistory", Some(r)) => {
                    inspect_native_list(r, "searchHistory", valid_search_history_item)
                }
                ("driveAccounts", Some(r)) => {
                    inspect_native_list(r, "driveAccounts", valid_drive_account_item)
                }
                _ => FieldState::missing("unsupportedCategory"),
            }
        } else if source.format == BackupImportFormat::WinBoxBackup {
            if category == "driveAccounts" {
                inspect_win_box_drive_accounts(&source)
            } else {
                FieldState::missing("winBoxFormatHasNoSuchField")
            }
        } else if source.format == BackupImportFormat::WinBoxUserConfig {
            FieldState::missing("userConfigFormatHasNoSuchField")
        } else {
            FieldState::missing("unknownOrInvalidBackup")
        };
        categories.push(decide_category(category, field, overwrite_confirmed));
    }
    BackupImportDecision {
        format: source.format,
        categories,
    }
}

/// 把决策应用到本地合成数据；未确认 / 缺失 / 损坏一律保留本地，重复应用结果一致。
/// 对齐 `lib/services/viewer/backup_import_policy.dart::applyBackupImportDecision`。
pub fn apply_backup_import_decision(local_data: &Value, decision: &BackupImportDecision) -> Value {
    let mut next = local_data.clone();
    let Some(map) = next.as_object_mut() else {
        return next;
    };
    for c in &decision.categories {
        let key = if c.category == "driveAccounts" { "netdisks" } else { c.category };
        match c.action {
            BackupImportAction::KeepLocal
            | BackupImportAction::RejectCorrupted
            | BackupImportAction::NeedsConfirmation => {}
            BackupImportAction::ClearLocal => {
                map.insert(key.to_string(), Value::Array(Vec::new()));
            }
            BackupImportAction::ReplaceWithImported => {
                map.insert(key.to_string(), Value::Array(c.imported_value.clone()));
            }
        }
    }
    next
}

/// 生成交给真实恢复函数的数据：缺失 / 损坏 / 未确认的分类从 payload 中移除（保留本地），
/// 合法显式空且已确认的分类写入空列表（清空），确认后的替换写入导入值。
/// 桌面 `AppState` 中网盘账号字段为 `netdisks`，这里同步映射 `driveAccounts` → `netdisks`。
pub fn prepare_backup_restore_data(
    normalized_data: &Value,
    decision: &BackupImportDecision,
) -> Value {
    let mut out = normalized_data.clone();
    let Some(map) = out.as_object_mut() else {
        return out;
    };
    for c in &decision.categories {
        let key = if c.category == "driveAccounts" {
            "netdisks"
        } else {
            c.category
        };
        match c.action {
            BackupImportAction::KeepLocal
            | BackupImportAction::RejectCorrupted
            | BackupImportAction::NeedsConfirmation => {
                map.remove(key);
            }
            BackupImportAction::ClearLocal => {
                map.insert(key.to_string(), Value::Array(Vec::new()));
            }
            BackupImportAction::ReplaceWithImported => {
                map.insert(key.to_string(), Value::Array(c.imported_value.clone()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_good_bad_entries_reject_whole_category() {
        let json = serde_json::json!({
            "kind": "kniephos-backup", "version": 1,
            "favorites": [
                {"key": "a|s|1", "name": "A"},
                {"key": 123, "name": "B"}
            ],
            "searchHistory": ["片名"]
        }).to_string();
        let d = decide_backup_import(&json, true);
        assert_eq!(d.format, BackupImportFormat::NativeMisa);
        let fav = d.categories.iter().find(|c| c.category == "favorites").unwrap();
        assert_eq!(fav.action, BackupImportAction::RejectCorrupted);
        assert_eq!(fav.reason, "invalidItem");
        let hist = d.categories.iter().find(|c| c.category == "history").unwrap();
        assert_eq!(hist.action, BackupImportAction::KeepLocal);
    }

    #[test]
    fn winbox_non_string_token_is_corrupted_not_stringified() {
        let json = serde_json::json!({
            "kind": "win-box-backup",
            "settings": {"driveTokens": {"quark": 12345}}
        }).to_string();
        let d = decide_backup_import(&json, true);
        let acc = d.categories.iter().find(|c| c.category == "driveAccounts").unwrap();
        assert_eq!(acc.action, BackupImportAction::RejectCorrupted);
        assert_eq!(acc.reason, "winBoxTokenNotString");
    }

    #[test]
    fn explicit_empty_requires_confirmation() {
        let json = serde_json::json!({
            "kind": "kniephos-backup", "version": 1, "favorites": []
        }).to_string();
        let pending = decide_backup_import(&json, false);
        let fav = pending.categories.iter().find(|c| c.category == "favorites").unwrap();
        assert_eq!(fav.action, BackupImportAction::NeedsConfirmation);
        let confirmed = decide_backup_import(&json, true);
        let patch = prepare_backup_restore_data(&serde_json::json!({"favorites": [{"key":"x"}]}), &confirmed);
        assert_eq!(patch["favorites"], serde_json::json!([]));
        let applied = apply_backup_import_decision(&serde_json::json!({"favorites": [{"key":"x"}]}), &confirmed);
        assert_eq!(applied["favorites"], serde_json::json!([]));
        assert_eq!(apply_backup_import_decision(&applied, &confirmed), applied);
    }
}
