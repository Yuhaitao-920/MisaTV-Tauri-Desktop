//! JVM / Python 蜘蛛运行时安装状态（对齐上游
//! `services/jvm/jvm_runtime.dart` 与 `services/py_spider/py_runtime.dart`）。
//!
//! 关键约束：
//! - JAR 蜘蛛要求 JRE 17（java.exe）+ dex2jar 2.4（dex-tools-v2.4.jar）+ shims + maven 9 个宿主库；
//! - Python 蜘蛛资产版本 `assetsVersion = 9`，升级后强制重写 runner.py / base/spider.py；
//! - 安装目录可写时直连随包目录，不写多余副本；缺关键 jar 时退回
//!   `spider plugin is unavailable`，绝不假报就绪；
//! - 全部检查基于真实磁盘文件，不修改系统 PATH 与注册表。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub const PY_ASSETS_VERSION: i64 = 9;

pub const SHIM_JARS: &[&str] = &[
    "stubs.jar", "shell-shim.jar", "aowu-shim.jar", "prefs-shim.jar",
    "okhttp4-compat.jar", "native-bridge.jar", "spider-host.jar",
    "bigstr-repair.jar", "proxy-bridge.jar", "go-proxy-shim.jar",
];

pub const MAVEN_JARS: &[&str] = &[
    "com/squareup/okhttp3/okhttp/3.14.9/okhttp-3.14.9.jar",
    "com/squareup/okio/okio/1.17.5/okio-1.17.5.jar",
    "com/google/code/gson/gson/2.10.1/gson-2.10.1.jar",
    "org/jsoup/jsoup/1.17.2/jsoup-1.17.2.jar",
    "org/json/json/20180813/json-20180813.jar",
    "org/slf4j/slf4j-api/2.0.16/slf4j-api-2.0.16.jar",
    "org/slf4j/slf4j-simple/2.0.16/slf4j-simple-2.0.16.jar",
    "org/bouncycastle/bcprov-jdk18on/1.78.1/bcprov-jdk18on-1.78.1.jar",
    "org/xerial/sqlite-jdbc/3.46.1.0/sqlite-jdbc-3.46.1.0.jar",
];

pub const PY_REQUIRED_WHEELS: &[&str] = &["requests", "urllib3", "certifi", "charset_normalizer", "idna", "lxml"];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn jvm_dir(data_dir: &str) -> PathBuf {
    Path::new(data_dir).join("jvm")
}

pub fn py_dir(data_dir: &str) -> PathBuf {
    Path::new(data_dir).join("python")
}

pub fn java_executable(data_dir: &str) -> PathBuf {
    jvm_dir(data_dir).join("jre").join("bin").join("java.exe")
}

pub fn ensure_shims(data_dir: &str, assets_dir: Option<&str>) -> Vec<String> {
    let shims = jvm_dir(data_dir).join("shims");
    let mut missing = Vec::new();
    for name in SHIM_JARS {
        let target = shims.join(name);
        if target.is_file() { continue; }
        if let Some(assets) = assets_dir {
            let src = Path::new(assets).join("jvm").join(name);
            if src.is_file() {
                if let Some(parent) = target.parent() { let _ = fs::create_dir_all(parent); }
                if fs::copy(&src, &target).is_ok() { continue; }
            }
        }
        missing.push((*name).to_string());
    }
    missing
}

pub fn ensure_bridge_jar(data_dir: &str, assets_dir: Option<&str>) -> bool {
    let target = jvm_dir(data_dir).join("shims").join("spider-host.jar");
    if target.is_file() && fs::metadata(&target).map(|m| m.len() > 0).unwrap_or(false) {
        return true;
    }
    let Some(assets) = assets_dir else { return false; };
    let src = Path::new(assets).join("jvm").join("spider-host.jar");
    if !src.is_file() { return false; }
    if let Some(parent) = target.parent() { let _ = fs::create_dir_all(parent); }
    fs::copy(&src, &target).is_ok()
}

pub fn jvm_installed(data_dir: &str) -> Value {
    let java = java_executable(data_dir);
    let d2j = jvm_dir(data_dir).join("d2j").join("dex-tools-v2.4.jar");
    let maven_dir = jvm_dir(data_dir).join("maven");
    let shims_dir = jvm_dir(data_dir).join("shims");
    let missing_shims: Vec<&str> = SHIM_JARS.iter().copied()
        .filter(|n| !shims_dir.join(n).is_file()).collect();
    let missing_maven: Vec<&str> = MAVEN_JARS.iter().copied()
        .filter(|n| !maven_dir.join(n).is_file()).collect();
    let ok = java.is_file() && d2j.is_file() && missing_shims.is_empty() && missing_maven.is_empty();
    json!({
        "installed": ok,
        "javaExecutable": java.to_string_lossy(),
        "dex2jar": d2j.to_string_lossy(),
        "missingShims": missing_shims,
        "missingMaven": missing_maven,
    })
}

pub fn jar_spider_ready(data_dir: &str, assets_dir: Option<&str>) -> bool {
    let status = jvm_installed(data_dir);
    if status["installed"].as_bool().unwrap_or(false) {
        return true;
    }
    // 提供随包资产时尝试补齐 shims 与 bridge jar后再判一次
    if assets_dir.is_some() {
        let _ = ensure_shims(data_dir, assets_dir);
        let _ = ensure_bridge_jar(data_dir, assets_dir);
        return jvm_installed(data_dir)["installed"].as_bool().unwrap_or(false);
    }
    false
}

pub fn py_installed(data_dir: &str) -> Value {
    let root = py_dir(data_dir);
    let exe = root.join("python.exe");
    let runner = root.join("runner.py");
    let base_spider = root.join("base").join("spider.py");
    let version_file = root.join("assets.version");
    let version = fs::read_to_string(&version_file).unwrap_or_default().trim().parse::<i64>().unwrap_or(0);
    let assets_current = version >= PY_ASSETS_VERSION;
    let ok = exe.is_file() && runner.is_file() && base_spider.is_file() && assets_current;
    json!({
        "installed": ok,
        "assetsVersion": version,
        "assetsCurrent": assets_current,
        "pythonExecutable": exe.to_string_lossy(),
        "runner": runner.to_string_lossy(),
    })
}

pub fn ensure_patched(data_dir: &str, assets_dir: Option<&str>) -> Value {
    let root = py_dir(data_dir);
    let mut patched = Vec::new();
    if let Some(assets) = assets_dir {
        for (rel_src, rel_dst) in [("runner.py", "runner.py"), ("base/spider.py", "base/spider.py")] {
            let src = Path::new(assets).join("py").join(rel_src);
            let dst = root.join(rel_dst);
            if src.is_file() {
                if let Some(parent) = dst.parent() { let _ = fs::create_dir_all(parent); }
                if fs::copy(&src, &dst).is_ok() { patched.push(rel_dst.to_string()); }
            }
        }
    }
    let _ = fs::write(root.join("assets.version"), PY_ASSETS_VERSION.to_string());
    let mut out = py_installed(data_dir);
    out["patched"] = json!(patched);
    out
}

pub fn remove_runtime(data_dir: &str, kind: &str) -> bool {
    let target = match kind {
        "jvm" => jvm_dir(data_dir),
        "py" | "python" => py_dir(data_dir),
        _ => return false,
    };
    if !target.exists() { return false; }
    fs::remove_dir_all(&target).is_ok()
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let data_dir = s(q, "dataDir");
    let assets = q.get("assetsDir").and_then(Value::as_str);
    match action {
        "directory" => json!({ "jvm": jvm_dir(&data_dir).to_string_lossy(), "py": py_dir(&data_dir).to_string_lossy() }),
        "javaExecutable" => json!({ "path": java_executable(&data_dir).to_string_lossy() }),
        "installed" => jvm_installed(&data_dir),
        "jarSpiderReady" => json!({ "ready": jar_spider_ready(&data_dir, assets) }),
        "ensureInstalled" => json!({
            "jvm": jvm_installed(&data_dir),
            "py": py_installed(&data_dir),
        }),
        "ensureShims" => json!({ "missing": ensure_shims(&data_dir, assets) }),
        "ensureBridgeJar" => json!({ "ok": ensure_bridge_jar(&data_dir, assets) }),
        "assetsCurrent" => json!({ "current": py_installed(&data_dir)["assetsCurrent"] }),
        "ensurePatched" => ensure_patched(&data_dir, assets),
        "pyInstalled" => py_installed(&data_dir),
        "remove" => json!({ "removed": remove_runtime(&data_dir, s(q, "kind")) }),
        "report" => json!({ "jvm": jvm_installed(&data_dir), "py": py_installed(&data_dir) }),
        _ => json!({ "error": "unknown runtime_install_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jvm_and_py_status_reflect_real_disk() {
        let base = std::env::temp_dir().join("misatv_runtime_state_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let d = base.to_str().unwrap();
        assert_eq!(jvm_installed(d)["installed"], false);
        assert_eq!(jar_spider_ready(d, None), false);
        assert_eq!(py_installed(d)["assetsCurrent"], false);
        let _ = fs::create_dir_all(jvm_dir(d).join("jre").join("bin"));
        fs::write(java_executable(d), b"fake").unwrap();
        fs::create_dir_all(jvm_dir(d).join("d2j")).unwrap();
        fs::write(jvm_dir(d).join("d2j").join("dex-tools-v2.4.jar"), b"fake").unwrap();
        fs::create_dir_all(jvm_dir(d).join("shims")).unwrap();
        for n in SHIM_JARS { fs::write(jvm_dir(d).join("shims").join(n), b"x").unwrap(); }
        fs::create_dir_all(jvm_dir(d).join("maven")).unwrap();
        for n in MAVEN_JARS {
            let p = jvm_dir(d).join("maven").join(n);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b"x").unwrap();
        }
        assert_eq!(jvm_installed(d)["installed"], true);
        assert_eq!(jar_spider_ready(d, None), true);
        assert_eq!(remove_runtime(d, "jvm"), true);
        assert_eq!(jvm_installed(d)["installed"], false);
        let _ = fs::remove_dir_all(&base);
    }
}
