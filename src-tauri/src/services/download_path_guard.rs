//! 对齐上游 `lib/services/download/download_storage_guard.dart` 纯决策：
//! `normalizeDownloadPath` / `isPathInsideRoot` / `evaluateDeleteDecision`。
//!
//! 任何外部原片、越界路径、同名前缀目录、符号链接/目录联接、共享文件、
//! 正在播放的文件都不能成为删除目标。规范化只做词法归一，不解析链接。

use serde_json::{json, Value};

pub fn normalize_download_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let replaced = trimmed.replace('/', "\\");
    let mut parts: Vec<&str> = Vec::new();
    let (prefix, rest) = if let Some(stripped) = replaced.strip_prefix(r"\\?\") {
        (r"\\?\", stripped)
    } else if replaced.starts_with(r"\\") {
        (r"\\", &replaced[2..])
    } else {
        ("", replaced.as_str())
    };
    let mut absolute = false;
    for seg in rest.split('\\') {
        if seg.is_empty() {
            continue;
        }
        if parts.is_empty() && seg.len() == 2 && seg.as_bytes()[1] == b':' {
            parts.push(seg);
            continue;
        }
        if seg == "." {
            continue;
        }
        if seg == ".." {
            if parts.len() > 1 {
                parts.pop();
            }
            continue;
        }
        absolute = true;
        parts.push(seg);
    }
    let joined = parts.join("\\");
    if prefix.starts_with(r"\\") {
        format!("{prefix}{joined}")
    } else {
        joined
    }
    .trim_end_matches('\\')
    .to_string()
}

fn lower_if_windows(s: &str) -> String {
    #[cfg(windows)]
    {
        s.to_ascii_lowercase()
    }
    #[cfg(not(windows))]
    {
        s.to_string()
    }
}

/// [target] 是否等于或位于 [root] 之内（拒绝同名前缀兄弟目录与 `..` 越界）。
pub fn is_path_inside_root(root: &str, target: &str) -> bool {
    let r = lower_if_windows(&normalize_download_path(root));
    let t = lower_if_windows(&normalize_download_path(target));
    if r.is_empty() || t.is_empty() {
        return false;
    }
    if r == t {
        return true;
    }
    let prefix = if r.ends_with('\\') {
        r.clone()
    } else {
        format!("{r}\\")
    };
    t.starts_with(&prefix)
}

fn block(reason: &str, message: &str, path: &str) -> Value {
    json!({
        "allowed": false,
        "reason": reason,
        "message": message,
        "normalizedPath": path,
    })
}

/// 对齐 `evaluateDeleteDecision`：输入 record / managedRoots / snapshot / inUsePaths / sharedPaths。
pub fn evaluate_delete_decision(args: &Value) -> Value {
    let record = args.get("record").cloned().unwrap_or(json!({}));
    let roots: Vec<String> = args
        .get("managedRoots")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let in_use: Vec<String> = args
        .get("inUsePaths")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let shared: Vec<String> = args
        .get("sharedPaths")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let allow_unowned = args.get("allowUnowned").and_then(Value::as_bool).unwrap_or(false);
    let allow_retained = args.get("allowRetained").and_then(Value::as_bool).unwrap_or(false);
    let snapshot = args.get("snapshot");

    let kind = record.get("resourceKind").and_then(Value::as_str).unwrap_or("");
    if kind == "externalOriginal" {
        return block("externalOriginal", "外部原片不属于下载缓存，不会被删除", "");
    }
    if kind != "offlineCopy" && kind != "legacyUnknown" {
        return block("notManagedCopy", "该资源不是托管离线副本，不能作为下载文件删除", "");
    }
    let ownership = record.get("ownership").and_then(Value::as_str).unwrap_or("");
    if ownership == "legacyUnowned" && !allow_unowned {
        return block("unowned", "旧任务没有成员归属，请先认领或由有权用户明确确认后再删除", "");
    }
    if record.get("retained").and_then(Value::as_bool).unwrap_or(false) && !allow_retained {
        return block("protectedRetained", "该下载已设为保留，请先取消保留再清理", "");
    }
    let raw = record.get("filePath").and_then(Value::as_str).unwrap_or("").trim();
    if raw.is_empty() {
        return block("emptyPath", "任务没有关联的本地文件", "");
    }
    let normalized = normalize_download_path(raw);
    if roots.is_empty() {
        return block("outsideManagedRoot", "没有可用的受控下载目录，拒绝删除", &normalized);
    }
    if !roots.iter().any(|r| is_path_inside_root(r, &normalized)) {
        return block("outsideManagedRoot", "文件不在受控下载目录内，拒绝删除", &normalized);
    }
    if let Some(s) = snapshot {
        if !s.get("exists").and_then(Value::as_bool).unwrap_or(false) {
            return block("missing", "文件不存在，无需删除", &normalized);
        }
        if s.get("isDirectory").and_then(Value::as_bool).unwrap_or(false) {
            return block("notAFile", "目标是目录而不是下载文件，拒绝删除", &normalized);
        }
        let real = s.get("realPath").and_then(Value::as_str).unwrap_or("").trim();
        let norm_real = normalize_download_path(real);
        if s.get("isLink").and_then(Value::as_bool).unwrap_or(false)
            || (!norm_real.is_empty() && lower_if_windows(&norm_real) != lower_if_windows(&normalized))
        {
            return block("symlinkOrJunction", "文件是符号链接或目录联接，拒绝删除", &normalized);
        }
        if !norm_real.is_empty() && !roots.iter().any(|r| is_path_inside_root(r, &norm_real)) {
            return block("outsideManagedRoot", "链接指向受控下载目录之外，拒绝删除", &normalized);
        }
    }
    let lower_target = lower_if_windows(&normalized);
    if in_use
        .iter()
        .any(|p| lower_if_windows(&normalize_download_path(p)) == lower_target)
    {
        return block("inUse", "文件正在播放或被占用，暂不删除", &normalized);
    }
    if shared
        .iter()
        .any(|p| lower_if_windows(&normalize_download_path(p)) == lower_target)
    {
        return block("sharedReference", "文件被其他任务或共享引用，不能单独删除", &normalized);
    }
    json!({
        "allowed": true,
        "reason": "none",
        "message": "",
        "normalizedPath": normalized,
    })
}

pub fn handle(args: &Value) -> Value {
    match args.get("action").and_then(Value::as_str).unwrap_or("decide") {
        "normalize" => json!({ "path": normalize_download_path(args.get("path").and_then(Value::as_str).unwrap_or("")) }),
        "inside" => json!({
            "inside": is_path_inside_root(
                args.get("root").and_then(Value::as_str).unwrap_or(""),
                args.get("target").and_then(Value::as_str).unwrap_or(""),
            )
        }),
        _ => evaluate_delete_decision(args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_handles_dot_and_dotdot() {
        assert_eq!(normalize_download_path("C:/Downloads/./a/../b/movie.mp4"), r"C:\Downloads\b\movie.mp4");
    }

    #[test]
    fn inside_root_rejects_sibling_prefix() {
        assert!(is_path_inside_root(r"C:\Downloads", r"C:\Downloads\a.mp4"));
        assert!(!is_path_inside_root(r"C:\Downloads", r"C:\Downloads2\a.mp4"));
        assert!(!is_path_inside_root(r"C:\Downloads", r"C:\Downloads\..\a.mp4"));
    }

    #[test]
    fn blocks_external_and_outside_root() {
        let rec = json!({"resourceKind": "externalOriginal", "filePath": "C:/a.mp4"});
        assert_eq!(evaluate_delete_decision(&json!({"record": rec}))["reason"], "externalOriginal");
        let rec = json!({"resourceKind": "offlineCopy", "filePath": "D:/a.mp4"});
        let out = evaluate_delete_decision(&json!({"record": rec, "managedRoots": ["C:/Downloads"]}));
        assert_eq!(out["reason"], "outsideManagedRoot");
    }

    #[test]
    fn allows_verified_managed_copy() {
        let rec = json!({"resourceKind": "offlineCopy", "filePath": "C:/Downloads/a.mp4"});
        let out = evaluate_delete_decision(&json!({
            "record": rec,
            "managedRoots": ["C:/Downloads"],
            "snapshot": {"exists": true, "isDirectory": false, "isLink": false, "realPath": ""}
        }));
        assert_eq!(out["allowed"], true);
    }

    #[test]
    fn blocks_symlink_and_in_use() {
        let rec = json!({"resourceKind": "offlineCopy", "filePath": "C:/Downloads/a.mp4"});
        let out = evaluate_delete_decision(&json!({
            "record": rec,
            "managedRoots": ["C:/Downloads"],
            "inUsePaths": ["C:/Downloads/a.mp4"]
        }));
        assert_eq!(out["reason"], "inUse");
        let out = evaluate_delete_decision(&json!({
            "record": rec,
            "managedRoots": ["C:/Downloads"],
            "snapshot": {"exists": true, "isLink": true, "realPath": "D:/secret.mp4"}
        }));
        assert_eq!(out["reason"], "symlinkOrJunction");
    }
}
