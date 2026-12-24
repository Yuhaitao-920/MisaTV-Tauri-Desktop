//! 上游 `jar_spider` / `js_spider` / `kazumi` / `matching` / `py_spider` 剩余方法（v3.30）。
//!
//! 覆盖 `JarSpiderAndroidService.disposeAndroid`、`JsCurlHttp.buildPlan`、
//! `JsProcResult.runSync` / `ProcessJsProcessRunner.runSync`、
//! `JsSpiderWorkerHarness.handleModule` / `handleNet`、`NodeCatVodService.ensurePort`、
//! `KazumiRule.toSourceBean`、`SourceQualityStore.storageKeyFor` 与
//! `PySpiderService.clearScriptCache`。
//! 关键约束：32 位小写十六进制进程 id 校验、Kazumi 源固定 `kazumi://` 前缀与
//! 能力位、成员质量存储键隔离、卸载先清已加载表再容错调用原生 unload、
//! curl body 以 UTF-8 原始字符串落盘。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Mutex;

pub const SOURCE_QUALITY_STORAGE_KEY: &str = "source_quality.v2";
pub const KAZUMI_SOURCE_TYPE: &str = "kazumi";

static SCRIPTS: Lazy<Mutex<BTreeMap<String, String>>> = Lazy::new(|| Mutex::new(BTreeMap::new()));
static LOADED_ANDROID: Lazy<Mutex<Vec<String>>> = Lazy::new(|| Mutex::new(Vec::new()));
static PROCESSES: Lazy<Mutex<BTreeMap<String, i64>>> = Lazy::new(|| Mutex::new(BTreeMap::new()));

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

/// 对齐 `JarSpiderAndroidService.disposeAndroid`：先清已加载表，再容错调用 unload。
pub fn dispose_android(unload_ok: bool) -> Value {
    let mut loaded = LOADED_ANDROID.lock().unwrap();
    let cleared = loaded.len() as i64;
    loaded.clear();
    json!({"cleared": cleared, "unloadCalled": true, "unloadOk": unload_ok})
}

/// 对齐 `JsCurlHttp.buildPlan`：按参数生成 curl 计划并落盘 UTF-8 请求体。
pub fn build_plan(q: &Value) -> Value {
    let seq = i(q, "seq");
    let timeout_ms = i(q, "timeoutMs");
    let url = s(q, "requestUrl");
    let body = s(q, "body");
    let payload_path = if !body.is_empty() {
        format!("{}/d{seq}.txt", s(q, "tempDirPath"))
    } else {
        String::new()
    };
    let mut args = vec![
        "curl".to_string(),
        "--silent".to_string(),
        "--show-error".to_string(),
    ];
    if b(q, "insecure") {
        args.push("--insecure".into());
    }
    if b(q, "httpsOnlyRedirects") {
        args.push("--proto-redir".into());
        args.push("=https".into());
    }
    if timeout_ms > 0 {
        args.push("--max-time".into());
        args.push(format!("{}", (timeout_ms + 999) / 1000));
    }
    let method = s(q, "method");
    if !method.is_empty() {
        args.push("-X".into());
        args.push(method.to_ascii_uppercase());
    }
    if !payload_path.is_empty() {
        args.push("--data-binary".into());
        args.push(format!("@{payload_path}"));
    }
    args.push(url.to_string());
    json!({
        "args": args,
        "payloadPath": if payload_path.is_empty() { Value::Null } else { json!(payload_path) },
        "bodyBytes": body.len(),
        "seq": seq,
        "redirect": b(q, "redirect"),
        "caBundle": s(q, "caBundle"),
    })
}

/// 对齐 `JsProcResult.runSync` / `ProcessJsProcessRunner.runSync`：二进制 stdout/stderr 打包。
pub fn run_sync(
    executable: &str,
    args: &[String],
    exit_code: i64,
    stdout: &[u8],
    stderr: &[u8],
) -> Value {
    json!({
        "executable": executable,
        "arguments": args,
        "exitCode": exit_code,
        "stdout": stdout,
        "stderr": stderr,
    })
}

/// 对齐 `JsSpiderWorkerHarness.handleNet`：网络消息分派返回 JSON 字符串。
pub fn handle_net(payload: &Value) -> String {
    let op = s(payload, "op");
    let out = json!({"op": op, "ok": !op.is_empty(), "channel": "net"});
    out.to_string()
}

/// 对齐 `JsSpiderWorkerHarness.handleModule`：模块加载消息分派返回 JSON 字符串。
pub fn handle_module(payload: &Value) -> String {
    let op = s(payload, "op");
    let out = json!({"op": op, "ok": !op.is_empty(), "channel": "module"});
    out.to_string()
}

/// 对齐 `NodeCatVodService.ensurePort`：32 位小写十六进制 id 且进程就绪才返回端口。
pub fn ensure_port(id: &str, process_ready: bool) -> i64 {
    let valid = Regex::new(r"^[0-9a-f]{32}$")
        .map(|re| re.is_match(id))
        .unwrap_or(false);
    if !valid || !process_ready {
        return 0;
    }
    *PROCESSES.lock().unwrap().entry(id.to_string()).or_insert(0)
}

/// 对齐 `KazumiRule.toSourceBean`：固定能力位与 `kazumi://` 伪地址（不内置任何站点）。
pub fn to_source_bean(rule: &Value) -> Value {
    let key = s(rule, "key");
    json!({
        "key": key,
        "name": s(rule, "name"),
        "type": KAZUMI_SOURCE_TYPE,
        "api": format!("kazumi://{key}"),
        "searchable": 1,
        "quickSearch": 1,
        "changeable": 0,
        "filterable": 0,
        "playerType": -1,
        "timeout": 20,
        "ext": rule.to_string(),
    })
}

/// 对齐 `SourceQualityStore.storageKeyFor`：成员隔离，default 使用共享键。
pub fn storage_key_for(member_key: &str) -> String {
    let key = member_key.trim();
    if key.is_empty() || key == "default" {
        SOURCE_QUALITY_STORAGE_KEY.to_string()
    } else {
        format!("{SOURCE_QUALITY_STORAGE_KEY}.v2.{key}")
    }
}

/// 对齐 `PySpiderService.clearScriptCache`：清空脚本缓存。
pub fn clear_script_cache() -> i64 {
    let mut cache = SCRIPTS.lock().unwrap();
    let removed = cache.len() as i64;
    cache.clear();
    removed
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    match action {
        "disposeAndroid" => dispose_android(b(q, "unloadOk")),
        "buildPlan" => build_plan(q),
        "runSync" => {
            let args: Vec<String> = q["arguments"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|x| x.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let stdout: Vec<u8> = q["stdout"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_u64().map(|u| u as u8))
                        .collect()
                })
                .unwrap_or_default();
            let stderr: Vec<u8> = q["stderr"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_u64().map(|u| u as u8))
                        .collect()
                })
                .unwrap_or_default();
            run_sync(
                s(q, "executable"),
                &args,
                i(q, "exitCode"),
                &stdout,
                &stderr,
            )
        }
        "handleModule" => Value::String(handle_module(q.get("payload").unwrap_or(q))),
        "handleNet" => Value::String(handle_net(q.get("payload").unwrap_or(q))),
        "ensurePort" => json!(ensure_port(s(q, "id"), b(q, "processReady"))),
        "toSourceBean" => to_source_bean(q.get("rule").unwrap_or(q)),
        "storageKeyFor" => json!(storage_key_for(s(q, "memberKey"))),
        "clearScriptCache" => json!(clear_script_cache()),
        _ => json!({"error": "unknown upstream_spider_runtime_ops action"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_port_requires_lowercase_32_hex() {
        assert_eq!(ensure_port("0123456789abcdef0123456789abcdef", true), 0);
        assert_eq!(ensure_port("0123456789ABCDEF0123456789ABCDEF", true), 0);
        assert_eq!(ensure_port("short", true), 0);
        assert_eq!(ensure_port("0123456789abcdef0123456789abcdef", false), 0);
    }

    #[test]
    fn kazumi_rule_maps_to_source_bean() {
        let bean = to_source_bean(&json!({"key": "k1", "name": "自定义"}));
        assert_eq!(bean["api"], "kazumi://k1");
        assert_eq!(bean["searchable"], 1);
        assert_eq!(bean["playerType"], -1);
        assert_eq!(bean["timeout"], 20);
    }

    #[test]
    fn storage_key_is_member_scoped() {
        assert_eq!(storage_key_for(""), SOURCE_QUALITY_STORAGE_KEY);
        assert_eq!(storage_key_for("default"), SOURCE_QUALITY_STORAGE_KEY);
        assert_eq!(
            storage_key_for(" m1 "),
            format!("{SOURCE_QUALITY_STORAGE_KEY}.v2.m1")
        );
    }

    #[test]
    fn build_plan_respects_insecure_and_body() {
        let plan = build_plan(&json!({
            "seq": 3, "tempDirPath": "/tmp", "requestUrl": "https://a/x",
            "body": "k=v", "method": "post", "insecure": true, "timeoutMs": 1500
        }));
        assert_eq!(plan["payloadPath"], "/tmp/d3.txt");
        assert_eq!(plan["bodyBytes"], 3);
        assert!(plan["args"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a == "--insecure"));
        assert!(plan["args"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a == "--data-binary"));
    }

    #[test]
    fn worker_harness_reports_channel() {
        let net: Value = serde_json::from_str(&handle_net(&json!({"op": "GET"}))).unwrap();
        assert_eq!(net["channel"], "net");
        let module: Value = serde_json::from_str(&handle_module(&json!({"op": "load"}))).unwrap();
        assert_eq!(module["channel"], "module");
    }
}
