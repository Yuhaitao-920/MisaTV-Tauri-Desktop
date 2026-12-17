//! 蜘蛛运行时调度框架。
//!
//! 上游 MisaTV 支持 JS / Python / JAR / Node 四类蜘蛛脚本，其中 JAR 类的
//! shell-real 加固壳不随 GPL 发布，需使用者自行提供。本模块提供：
//! 1. 运行时探测（哪些引擎可用）
//! 2. 统一执行接口（调用外部引擎执行脚本并返回 JSON）
//! 3. 加固壳 JAR 的加载契约（接口定义 + 探测）
//!
//! 设计原则：本项目不内置任何脚本引擎二进制，也不内置任何影视源脚本；
//! 引擎通过配置指定路径，由使用者自行部署。

pub mod jar;

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeKind {
    Js,
    Python,
    Node,
    Jar,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub kind: RuntimeKind,
    pub name: String,
    pub available: bool,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiderConfig {
    pub kind: RuntimeKind,
    /// 脚本或 JAR 路径（应用数据目录内的相对路径或绝对路径）
    pub script: String,
    /// 引擎可执行文件路径（JS/Python/Node 用；JAR 用 java）
    #[serde(default)]
    pub engine: String,
    /// 调用的动作与参数
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub params: serde_json::Value,
}

/// 探测各运行时可用性。Android 上 JS 由 WebView/JSC 提供，其余需外部引擎。
pub fn detect() -> Vec<RuntimeInfo> {
    vec![
        RuntimeInfo {
            kind: RuntimeKind::Jar,
            name: "Java 加固壳 (shell-real)".into(),
            available: jar::detect_shell(),
            path: jar::shell_path().to_string_lossy().into_owned(),
            note: "需使用者自行放置 shell-real JAR，本项目不内置".into(),
        },
        RuntimeInfo {
            kind: RuntimeKind::Js,
            name: "JavaScript".into(),
            available: true,
            path: "WebView / QuickJS".into(),
            note: "通过前端 WebView 执行，无需外部引擎".into(),
        },
        RuntimeInfo {
            kind: RuntimeKind::Python,
            name: "Python".into(),
            available: which("python3").is_some(),
            path: which("python3").unwrap_or_default(),
            note: "需外部 Python 引擎（Android 上通常不可用）".into(),
        },
        RuntimeInfo {
            kind: RuntimeKind::Node,
            name: "Node.js".into(),
            available: which("node").is_some(),
            path: which("node").unwrap_or_default(),
            note: "需外部 Node 引擎（Android 上通常不可用）".into(),
        },
    ]
}

fn which(name: &str) -> Option<String> {
    let paths = std::env::var("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(if cfg!(windows) { format!("{name}.exe") } else { name.to_string() });
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

/// 执行一个蜘蛛调用。JS 由前端处理；Python/Node/JAR 走外部进程。
pub async fn execute(config: &SpiderConfig, data_dir: &Path) -> Result<serde_json::Value, String> {
    match config.kind {
        RuntimeKind::Js => Err("JS 蜘蛛请通过前端 runJs 执行".to_string()),
        RuntimeKind::Python | RuntimeKind::Node => {
            let engine = if config.engine.is_empty() {
                match config.kind {
                    RuntimeKind::Python => which("python3").ok_or("未找到 python3")?,
                    RuntimeKind::Node => which("node").ok_or("未找到 node")?,
                    _ => unreachable!(),
                }
            } else { config.engine.clone() };
            let script = data_dir.join(&config.script);
            let output = std::process::Command::new(engine)
                .arg(&script)
                .arg(&config.action)
                .arg(config.params.to_string())
                .output()
                .map_err(|e| format!("执行蜘蛛失败: {e}"))?;
            if !output.status.success() {
                return Err(format!("蜘蛛退出码 {:?}: {}", output.status.code(),
                    String::from_utf8_lossy(&output.stderr)));
            }
            let text = String::from_utf8_lossy(&output.stdout);
            serde_json::from_str(text.trim()).map_err(|e| format!("蜘蛛输出不是 JSON: {e}"))
        }
        RuntimeKind::Jar => jar::execute(config, data_dir),
    }
}
