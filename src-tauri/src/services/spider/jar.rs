//! Java 加固壳（shell-real）加载契约。
//!
//! 上游 MisaTV 的 `assets/jvm/shell-real/*.jar` 因授权原因不入库，本项目同样不包含。
//! 本模块定义统一的加载与调用约定，使用者放入兼容 JAR 后即可启用：
//!   - JAR 路径：<data_dir>/spider/jar/shell-real.jar
//!   - 入口类：由 JAR 的 META-INF/MANIFEST.MF Main-Class 指定
//!   - 调用协议：java -jar shell-real.jar <action> <json-params>，stdout 输出 JSON
//!
//! 这与上游加固壳的「命令行传参 + stdout 返回」方式一致。

use super::SpiderConfig;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellInfo {
    pub present: bool,
    pub path: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub main_class: String,
}

pub fn shell_path() -> PathBuf {
    std::env::temp_dir()
        .join("misatv-rust")
        .join("spider")
        .join("jar")
        .join("shell-real.jar")
}

/// 探测使用者是否放置了加固壳 JAR，并读取 MANIFEST 的 Main-Class。
pub fn detect_shell() -> bool {
    shell_path().is_file()
}

pub fn shell_info() -> ShellInfo {
    let path = shell_path();
    let present = path.is_file();
    let size = std::fs::metadata(&path).map(|m| m.len() as i64).unwrap_or(0);
    let main_class = if present { read_main_class(&path) } else { String::new() };
    ShellInfo {
        present,
        path: path.to_string_lossy().into_owned(),
        size,
        main_class,
    }
}

fn read_main_class(jar: &Path) -> String {
    // MANIFEST.MF 位于 JAR 的 META-INF/ 目录，这里只做轻量扫描：
    // 读取 ZIP 中央目录中的条目名，找到 MANIFEST 后用 zip 工具不可用的情况下
    // 退化为读取 JAR 前 64KB 中的明文（多数 JAR 的 MANIFEST 在开头）。
    let data = std::fs::read(jar).unwrap_or_default();
    let head = &data[..data.len().min(65536)];
    let text = String::from_utf8_lossy(head);
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("Main-Class:") {
            return v.trim().to_string();
        }
    }
    String::new()
}

/// 调用加固壳执行动作。
pub fn execute(config: &SpiderConfig, data_dir: &Path) -> Result<serde_json::Value, String> {
    let jar = if config.script.is_empty() {
        shell_path()
    } else {
        let p = Path::new(&config.script);
        if p.is_absolute() { p.to_path_buf() } else { data_dir.join(p) }
    };
    if !jar.is_file() {
        return Err("未找到加固壳 JAR，请将 shell-real.jar 放入 spider/jar 目录".to_string());
    }
    let engine = if config.engine.is_empty() { "java" } else { &config.engine };
    let output = std::process::Command::new(engine)
        .arg("-jar")
        .arg(&jar)
        .arg(&config.action)
        .arg(config.params.to_string())
        .output()
        .map_err(|e| format!("启动 Java 加固壳失败: {e}（Android 需自带 JRE）"))?;
    if !output.status.success() {
        return Err(format!("加固壳退出码 {:?}: {}", output.status.code(),
            String::from_utf8_lossy(&output.stderr)));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(text.trim())
        .map_err(|e| format!("加固壳输出不是 JSON: {e}"))
}
