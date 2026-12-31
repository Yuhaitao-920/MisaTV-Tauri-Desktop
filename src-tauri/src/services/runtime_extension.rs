//! 内置运行时扩展的就绪提示文案（对齐上游 `services/runtime_extension.dart`）。
//!
//! Windows / macOS 的 Python / JVM / 加固壳运行时随发布包内置，正常不弹下载确认框；
//! 这里只保留标题、平台支持与提示文案的纯决策。

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeExtension {
    Jvm,
    Guard,
    Python,
}

impl RuntimeExtension {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "jvm" => Some(Self::Jvm),
            "guard" => Some(Self::Guard),
            "python" => Some(Self::Python),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Jvm => "JVM 运行时",
            Self::Guard => "加固壳支持",
            Self::Python => "Python 运行时",
        }
    }

    /// Windows / macOS 支持 JVM 与加固壳；Python 另含 Android（随 APK 内置）。
    pub fn supported(self, platform: &str) -> bool {
        let p = platform.to_ascii_lowercase();
        let desktop = p == "windows" || p == "macos";
        match self {
            Self::Python => desktop || p == "android",
            _ => desktop,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimePromptResult {
    Ready,
    Preparing,
    Unavailable,
}

impl RuntimePromptResult {
    pub fn message_for(self, kind: RuntimeExtension, platform: &str) -> &'static str {
        match self {
            RuntimePromptResult::Ready => "",
            RuntimePromptResult::Preparing => "正在准备运行时，完成后重试即可",
            RuntimePromptResult::Unavailable => {
                if platform.eq_ignore_ascii_case("android") && kind == RuntimeExtension::Python {
                    "Python 运行时随 APK 内置，请重新安装应用后重试"
                } else {
                    "运行时随包内置，但初始化失败，请重新安装应用后重试"
                }
            }
        }
    }
}

/// 按已安装/安装中/平台支持判定提示结果（不弹下载框）。
pub fn ensure_prompt_result(
    kind: RuntimeExtension,
    platform: &str,
    installed: bool,
    installing: bool,
) -> RuntimePromptResult {
    if installed {
        return RuntimePromptResult::Ready;
    }
    if !kind.supported(platform) {
        return RuntimePromptResult::Unavailable;
    }
    if installing {
        return RuntimePromptResult::Preparing;
    }
    if platform.eq_ignore_ascii_case("windows") || platform.eq_ignore_ascii_case("macos") {
        RuntimePromptResult::Ready
    } else {
        RuntimePromptResult::Unavailable
    }
}

/// 上游 `RuntimePromptResultMessage.messageFor`、`JvmRuntime.supportsJavaVersion`、
/// `extractStandalonePython` 与 `SourceBean.unsupportedReason` 1:1 委托。
pub fn prompt_message_v374(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::dispatch_v374("runtimePromptMessage", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn java_version_supported(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::supports_java_version_delegate(q)
}
pub fn standalone_python_plan(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::standalone_python_delegate(q)
}
pub fn source_unsupported_reason(q: &Value) -> Value {
    super::v374_upstream_range_sync_ops::dispatch_v374("sourceUnsupportedReason", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

/// 上游 `androidCacheBridge / _payloadBridge / desktopLoginPlatform / dartBinaryName` 1:1 委托。
pub fn android_cache_bridge_v375(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("androidCacheBridge", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn android_cache_classpath(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("androidCacheClasspath", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn desktop_login_platform(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("desktopLoginPlatform", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}
pub fn dart_binary_name(q: &Value) -> Value {
    super::v375_vod_transfer_ops::dispatch_v375("dartBinaryName", q)
        .and_then(|x| serde_json::from_str(&x).ok()).unwrap_or(Value::Null)
}

pub fn handle(q: &Value) -> Value {
    let kind = q
        .get("kind")
        .and_then(Value::as_str)
        .and_then(RuntimeExtension::from_str);
    let platform = q.get("platform").and_then(Value::as_str).unwrap_or("windows");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "androidCacheBridgeV375" => android_cache_bridge_v375(q),
        "androidCacheClasspath" => android_cache_classpath(q),
        "desktopLoginPlatform" => desktop_login_platform(q),
        "dartBinaryName" => dart_binary_name(q),
        "promptMessageV374" => prompt_message_v374(q),
        "javaVersionSupported" => java_version_supported(q),
        "standalonePythonPlan" => standalone_python_plan(q),
        "sourceUnsupportedReason" => source_unsupported_reason(q),
        "title" => json!({ "title": kind.map(RuntimeExtension::title).unwrap_or("") }),
        "supported" => json!({ "value": kind.map(|k| k.supported(platform)).unwrap_or(false) }),
        "messageFor" => {
            let result = q
                .get("result")
                .and_then(Value::as_str)
                .map(|r| match r {
                    "ready" => RuntimePromptResult::Ready,
                    "preparing" => RuntimePromptResult::Preparing,
                    _ => RuntimePromptResult::Unavailable,
                })
                .unwrap_or(RuntimePromptResult::Unavailable);
            json!({ "message": result.message_for(kind.unwrap_or(RuntimeExtension::Jvm), platform) })
        }
        "ensurePromptResult" => {
            let result = ensure_prompt_result(
                kind.unwrap_or(RuntimeExtension::Jvm),
                platform,
                q.get("installed").and_then(Value::as_bool).unwrap_or(false),
                q.get("installing").and_then(Value::as_bool).unwrap_or(false),
            );
            json!({
                "result": match result {
                    RuntimePromptResult::Ready => "ready",
                    RuntimePromptResult::Preparing => "preparing",
                    RuntimePromptResult::Unavailable => "unavailable",
                },
                "message": result.message_for(kind.unwrap_or(RuntimeExtension::Jvm), platform),
            })
        }
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_and_platform_support() {
        assert_eq!(RuntimeExtension::Guard.title(), "加固壳支持");
        assert!(RuntimeExtension::Jvm.supported("windows"));
        assert!(!RuntimeExtension::Jvm.supported("android"));
        assert!(RuntimeExtension::Python.supported("android"));
    }

    #[test]
    fn builtin_prompt_never_downloads() {
        assert_eq!(
            ensure_prompt_result(RuntimeExtension::Jvm, "windows", false, false),
            RuntimePromptResult::Ready
        );
        assert_eq!(
            ensure_prompt_result(RuntimeExtension::Jvm, "windows", false, true),
            RuntimePromptResult::Preparing
        );
        assert!(RuntimePromptResult::Unavailable
            .message_for(RuntimeExtension::Python, "android")
            .contains("APK"));
    }
}
