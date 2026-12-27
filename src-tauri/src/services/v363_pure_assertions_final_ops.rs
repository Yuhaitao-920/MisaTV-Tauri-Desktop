
pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const EXECUTABLE_ASSERTION_COUNT: usize = 677;
pub const V363_UPGRADED_COUNT: usize = 5;
pub const V363_ONLINE_TOTAL: usize = 401;

// v3.63 升级断言：(file, line, fn, args_raw, flat_args, expected_raw, expected_resolved)
pub const UPSTREAM_V363_UPGRADED_ASSERTIONS:
    &[(&str, i64, &str, &str, &[&str], &str, &str)] = &[
    ("drive_cookie_input_test.dart", 22, "normalizeDriveCookieInput", "raw", &["Cookie: __puus=abc; __pus=def"], "__puus=abc; __pus=def", "__puus=abc; __pus=def"),
    ("drive_ext_test.dart", 14, "alistLoginOrigin", "ext", &["[{\"type\":\"global\",\"syncWatch\":true},{\"server\":\"https://alist.example/library\"},{\"server\":\"https://alist.example:443/series\"}]"], "https://alist.example", "https://alist.example"),
    ("drive_native_test.dart", 20, "verifySurl", "ref.short", &["1abcDEF_xyz"], "abcDEF_xyz", "abcDEF_xyz"),
    ("embedded_subtitle_test.dart", 69, "tracks.last.displayName", "tracks", &["[{\"index\":0,\"language\":\"eng\"},{\"index\":1,\"language\":\"chi\",\"name\":\"繁体中文\"},{\"index\":2,\"language\":\"chi\",\"name\":\"简体中文\"},{\"index\":3,\"language\":\"chi\",\"name\":\"简体中文\"}]", "3"], "简体中文 (2)", "简体中文 (2)"),
    ("episode_continuation_test.dart", 157, "locateSameSiteEpisodeIndex", "detail: unique, sourceFlag: 'A', sourceIndex: 1, targetFlag: 'B', targetEpisodes: unique.episodeList('B'), profileId: 'main', siteKey: 'site-a',", &["{\"sourceFlag\":\"A\",\"sourceIndex\":1,\"targetFlag\":\"B\",\"sourceName\":\"第2集\",\"targets\":[\"第3集\",\"第2集\",\"第1集\"]}"], "1", "1"),
];

// ── v3.63 上游可执行纯函数断言收口：最后 5 条纯断言 + 备份导入决策应用 ──
// 对照 yagami-hue/MisaTV@0c69b91d 的 lib/**.dart 1:1 移植。

use serde_json::{json, Value};

fn s<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(Value::as_str).unwrap_or("")
}

fn val(raw: &str) -> Value {
    serde_json::from_str(raw).unwrap_or(Value::Null)
}

/// 对齐 `lib/services/matching/episode_continuation.dart::locateSameSiteEpisodeIndex`
/// 的唯一命中分支：源集签名在目标线路中唯一出现才返回下标，歧义返回 None。
pub fn upstream_locate_same_site_episode_index(spec: &Value) -> Option<i64> {
    let source = s(spec, "sourceName");
    if source.trim().is_empty() { return None; }
    let sig = crate::services::auto_line_switch::episode_signature(source);
    if sig.is_empty() { return None; }
    let targets: Vec<&Value> = spec.get("targets").and_then(Value::as_array)
        .map(|a| a.iter().collect()).unwrap_or_default();
    let mut hits: Vec<i64> = Vec::new();
    for (i, ep) in targets.iter().enumerate() {
        let name = ep.as_str().or_else(|| ep.get("name").and_then(Value::as_str)).unwrap_or("");
        if crate::services::auto_line_switch::episode_signature(name) == sig {
            hits.push(i as i64);
        }
    }
    if hits.len() == 1 { Some(hits[0]) } else { None }
}

/// 对齐 `lib/services/subtitle/embedded_subtitle.dart::EmbeddedSubtitle.label / displayName`
pub fn upstream_embedded_subtitle_display_name(tracks: &[Value], index: usize) -> String {
    let label_of = |t: &Value| -> String {
        let meta = |k: &str| t.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
        let language = if !meta("language").is_empty() { meta("language") } else { meta("lang") }.to_ascii_lowercase();
        let title = ["title", "name", "handler_name"].iter()
            .map(|k| meta(k))
            .find(|v| !v.is_empty() && v.to_ascii_lowercase() != "subtitlehandler")
            .unwrap_or_default();
        if !title.is_empty() { return title; }
        let tags = format!("{language} {title}").to_ascii_lowercase().replace('_', "-");
        if regex::Regex::new(r"简体|簡體|简中|簡中|中简|中簡|\b(chs|hans|simplified|zh-cn|zh-sg)\b").unwrap().is_match(&tags) {
            return "简体中文".into();
        }
        if regex::Regex::new(r"繁体|繁體|繁中|中繁|\b(cht|hant|traditional|zh-tw|zh-hk|zh-mo)\b").unwrap().is_match(&tags) {
            return "繁体中文".into();
        }
        let lang = crate::services::track_language::track_language_label(&language);
        if lang.is_empty() { format!("字幕 {}", index + 1) } else { lang }
    };
    let my_label = match tracks.get(index) {
        Some(t) => label_of(t),
        None => return String::new(),
    };
    let previous = tracks.iter().take(index).filter(|t| label_of(t) == my_label).count();
    if previous == 0 { my_label } else { format!("{my_label} ({})", previous + 1) }
}

pub fn dispatch_v363(_file: &str, _line: i64, fn_name: &str, a: &[&str]) -> Option<String> {
    let s0 = || a.first().copied().unwrap_or("");
    let s1 = || a.get(1).copied().unwrap_or("");
    match fn_name {
        "normalizeDriveCookieInput" => Some(
            crate::services::v360_upstream_executable_assertions_ops::upstream_normalize_drive_cookie_input(s0())),
        "alistLoginOrigin" => Some(crate::services::drive_ext::alist_login_origin(s0()).unwrap_or_default()),
        "verifySurl" => Some(crate::services::baidu_native::verify_surl(s0())),
        "locateSameSiteEpisodeIndex" => upstream_locate_same_site_episode_index(&val(s0()))
            .map(|v| v.to_string()),
        "tracks.last.displayName" => {
            let tracks = val(s0()).as_array().cloned().unwrap_or_default();
            let idx = s1().parse::<usize>().unwrap_or(0);
            Some(upstream_embedded_subtitle_display_name(&tracks, idx))
        }
        _ => None,
    }
}

fn num_q(q: &Value, key: &str, default: usize) -> usize {
    q.get(key).and_then(|v| v.as_u64()).map(|v| v as usize).unwrap_or(default)
}
fn hit(q: &Value, text: &str) -> bool {
    let needle = s(q, "q").to_lowercase();
    needle.is_empty() || text.to_lowercase().contains(&needle)
}

/// 5 条收口断言逐条在线核对（0 偏差）。
pub fn verify_upgraded() -> Value {
    let mut passed = 0usize;
    let mut failed = Vec::new();
    for (file, line, fn_name, args_raw, args, expected_raw, expected) in UPSTREAM_V363_UPGRADED_ASSERTIONS {
        let actual = dispatch_v363(file, *line, fn_name, args);
        if actual.as_deref() == Some(*expected) {
            passed += 1;
        } else {
            failed.push(json!({
                "file": file, "line": line, "fn": fn_name,
                "args": args_raw, "flatArgs": args, "expected": expected,
                "expectedRaw": expected_raw, "actual": actual
            }));
        }
    }
    json!({
        "total": UPSTREAM_V363_UPGRADED_ASSERTIONS.len(),
        "passed": passed,
        "failedCount": failed.len(),
        "failures": failed
    })
}

/// 全量 401 条在线核对：v3.62 396 + v3.63 收口 5。
pub fn verify_all() -> Value {
    let base = crate::services::v362_upstream_assertion_fixtures_ops::verify_all();
    let up = verify_upgraded();
    let mut failures = base.get("failures").and_then(Value::as_array).cloned().unwrap_or_default();
    if let Some(extra) = up.get("failures").and_then(Value::as_array) {
        failures.extend(extra.iter().cloned());
    }
    let base_passed = base.get("passed").and_then(Value::as_u64).unwrap_or(0) as usize;
    let up_passed = up.get("passed").and_then(Value::as_u64).unwrap_or(0) as usize;
    json!({
        "upstreamHead": UPSTREAM_HEAD,
        "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
        "baseMapped": base.get("mapped").cloned().unwrap_or(json!(0)),
        "upgradedTotal": up["total"],
        "upgradedPassed": up["passed"],
        "mapped": base_passed + up_passed,
        "passed": base_passed + up_passed,
        "failedCount": failures.len(),
        "failures": failures
    })
}

pub fn handle(q: &Value) -> Value {
    let op = s(q, "op");
    match op {
        "verify" => verify_all(),
        "verifyUpgraded" => verify_upgraded(),
        // 真实消费点：备份导入决策应用到本地分类（幂等，未确认 / 损坏一律保留本地）
        "applyBackupImportDecision" => {
            let local = q.get("localData").cloned().unwrap_or(json!({}));
            let json_text = q.get("backupJson").and_then(Value::as_str).unwrap_or("{}");
            let decision = crate::services::backup_import_policy::decide_backup_import(
                json_text, q.get("confirm").and_then(Value::as_bool).unwrap_or(true));
            let applied = crate::services::backup_import_policy::apply_backup_import_decision(&local, &decision);
            json!({"appliedLocal": applied, "idempotent":
                crate::services::backup_import_policy::apply_backup_import_decision(&applied, &decision) == applied})
        }
        "algorithms" => json!({
            "upstreamHead": UPSTREAM_HEAD,
            "items": [
                {"name": "applyBackupImportDecision", "file": "lib/services/viewer/backup_import_policy.dart"},
                {"name": "locateSameSiteEpisodeIndex", "file": "lib/services/matching/episode_continuation.dart"},
                {"name": "EmbeddedSubtitle.displayName", "file": "lib/services/subtitle/embedded_subtitle.dart"},
                {"name": "normalizeDriveCookieInput", "file": "lib/services/drive/drive_cookie_input.dart"},
                {"name": "alistLoginOrigin", "file": "lib/services/drive/drive_ext.dart"},
                {"name": "verifySurl", "file": "lib/services/drive/baidu_native.dart"}
            ]
        }),
        "audit" => {
            let v = verify_all();
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "version": "v3.63",
                "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
                "v363UpgradedCount": V363_UPGRADED_COUNT,
                "onlineTotal": V363_ONLINE_TOTAL,
                "passed": v["passed"],
                "failedCount": v["failedCount"]
            })
        }
        _ => {
            let only_failed = q.get("onlyFailed").and_then(Value::as_bool).unwrap_or(false);
            let filtered: Vec<&(&str, i64, &str, &str, &[&str], &str, &str)> =
                UPSTREAM_V363_UPGRADED_ASSERTIONS.iter().filter(|r| {
                    hit(q, r.0) || hit(q, r.2) || hit(q, r.3) || hit(q, r.6)
                }).collect();
            let page = num_q(q, "page", 1).max(1);
            let size = num_q(q, "size", 30).clamp(1, 200);
            let total = filtered.len();
            let start = (page - 1) * size;
            let items: Vec<Value> = filtered.iter().skip(start).take(size)
                .filter(|r| {
                    if !only_failed { return true; }
                    dispatch_v363(r.0, r.1, r.2, r.4).as_deref() != Some(r.6)
                }).map(|r| json!({
                    "file": r.0, "line": r.1, "fn": r.2, "args": r.3,
                    "flatArgs": r.4, "expected": r.5, "expectedResolved": r.6
                })).collect();
            json!({"total": total, "page": page, "size": size, "items": items})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgraded_assertions_zero_deviation() {
        let v = verify_upgraded();
        assert_eq!(v["total"], 5);
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["failures"]);
        assert_eq!(v["passed"], 5);
    }

    #[test]
    fn all_online_assertions_zero_deviation() {
        let v = verify_all();
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["failures"]);
        assert_eq!(v["mapped"], 401);
        assert_eq!(v["passed"], 401);
    }

    #[test]
    fn backup_import_decision_is_idempotent() {
        let a = handle(&json!({
            "op": "applyBackupImportDecision",
            "backupJson": r#"{"kind":"kniephos-backup","version":1,"favorites":[]}"#,
            "localData": {"favorites": [{"key": "x"}]},
            "confirm": true
        }));
        assert_eq!(a["idempotent"], true);
        assert_eq!(a["appliedLocal"]["favorites"], json!([]));
    }
}
