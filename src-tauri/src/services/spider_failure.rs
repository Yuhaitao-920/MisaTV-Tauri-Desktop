//! 蜘蛛调用失败的归因（对齐上游 `lib/services/jar_spider/spider_failure.dart`）。
//!
//! JAR / JS / PY 蜘蛛的失败都收敛成一句原始英文或堆栈，用户分不清是运行时缺失、
//! 正在准备、源脚本失效、403 拒绝、网络代理问题还是缺 ext。这里把原始错误文本
//! 归到七类并给出「下一步该做什么」；只做文本判定，不改调用链，分类失败时退回
//! `unknown`，绝不因为归因不准而改变原有错误处理。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpiderFailureKind {
    RuntimeMissing,
    RuntimeInstalling,
    SourceBroken,
    AccessDenied,
    Network,
    NeedsExt,
    Unknown,
}

impl SpiderFailureKind {
    pub fn as_wire(self) -> &'static str {
        match self {
            Self::RuntimeMissing => "runtimeMissing",
            Self::RuntimeInstalling => "runtimeInstalling",
            Self::SourceBroken => "sourceBroken",
            Self::AccessDenied => "accessDenied",
            Self::Network => "network",
            Self::NeedsExt => "needsExt",
            Self::Unknown => "unknown",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::RuntimeMissing => "缺少运行时",
            Self::RuntimeInstalling => "正在准备运行时",
            Self::SourceBroken => "源脚本失效",
            Self::AccessDenied => "源服务拒绝访问（HTTP 403）",
            Self::Network => "网络或代理异常",
            Self::NeedsExt => "需要补充 ext 配置",
            Self::Unknown => "源调用失败",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::RuntimeMissing => "随包运行时不可用，请重新安装应用后重试",
            Self::RuntimeInstalling => "正在准备随包运行时，稍后重试即可",
            Self::SourceBroken => "建议换用其他源，或联系订阅提供者更新",
            Self::AccessDenied => "检查代理出口、更新订阅或源；仍失败请联系订阅提供者",
            Self::Network => "检查网络与代理设置后重试",
            Self::NeedsExt => "在站点编辑里补上 ext 参数",
            Self::Unknown => "可到「导入诊断」里对该源单独体检",
        }
    }

    fn actionable(self) -> bool {
        !matches!(self, Self::RuntimeInstalling | Self::Unknown)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiderFailure {
    pub kind: String,
    pub title: String,
    pub hint: String,
    pub detail: String,
    pub actionable: bool,
    pub message: String,
}

impl SpiderFailure {
    pub fn new(kind: SpiderFailureKind, detail: String) -> Self {
        let title = kind.title().to_string();
        let hint = kind.hint().to_string();
        let message = format!("{}（{}）", title, hint);
        Self {
            kind: kind.as_wire().to_string(),
            title,
            hint,
            detail,
            actionable: kind.actionable(),
            message,
        }
    }
}

fn contains_any(lower: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| lower.contains(n))
}

/// 压缩成一行并截断：错误信息常带大段堆栈，原样塞进界面会把行撑爆。
pub fn condense_error(error: &str) -> String {
    let text = match error.find('#') {
        // 只剥离 `#[0-9]+` 形态的 Dart 堆栈起始行，普通文案中的 # 保留。
        Some(pos) if error[pos..].starts_with('#') => {
            let rest = &error[pos..];
            let digits = rest[1..].chars().take_while(|c| c.is_ascii_digit()).count();
            if digits > 0 {
                &error[..pos]
            } else {
                error
            }
        }
        _ => error,
    };
    let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return "未知错误".to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= 200 {
        text
    } else {
        let mut s: String = chars[..200].iter().collect();
        s.push('…');
        s
    }
}

/// 识别 `http 403` / `status: 403` / `statusCode=403` 等形态，避免把普通数字 403 误判。
fn is_http_403(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    for (i, _) in lower.match_indices("403") {
        let before = lower[..i].trim_end();
        let prefix_ok = before == "http"
            || before.ends_with("http:")
            || before == "status"
            || before.ends_with("status:")
            || before.ends_with("status=")
            || before == "statuscode"
            || before.ends_with("statuscode:")
            || before.ends_with("statuscode=")
            || before == "status_code"
            || before.ends_with("status_code:")
            || before.ends_with("status_code=");
        let after = bytes.get(i + 3).copied().unwrap_or(b' ');
        if prefix_ok && !after.is_ascii_alphanumeric() {
            return true;
        }
    }
    false
}

/// 把一段原始错误归因（对齐上游 `classifySpiderFailure`）。
///
/// `runtime_installed` 用来区分「真的没装」与「装了但起不来」：都出现
/// `缺少 JVM 运行时` 字样时归缺失类，但已装的提示换成重装，避免用户以为点一下安装就好。
pub fn classify_spider_failure(error: &str, runtime_installed: Option<bool>) -> SpiderFailure {
    let detail = condense_error(error);
    let lower = detail.to_lowercase();

    let kind = if contains_any(
        &lower,
        &[
            "缺少 jvm 运行时",
            "jvm 运行时缺少",
            "dex2jar 工具缺失",
            "加固壳支持不完整",
            "缺少 python",
            "python 运行时",
            "请先在设置里下载",
            "请重新安装 jvm",
        ],
    ) {
        SpiderFailureKind::RuntimeMissing
    } else if contains_any(&lower, &["正在安装", "正在下载", "安装中", "downloading"]) {
        SpiderFailureKind::RuntimeInstalling
    } else if contains_any(
        &lower,
        &["sourceexception: 需要 ext", "需要 ext", "ext 为空", "缺少 ext"],
    ) {
        SpiderFailureKind::NeedsExt
    } else if is_http_403(&lower) {
        // 403 是远端明确拒绝，不是网络不通；盲目重试或换执行器都不能恢复。
        SpiderFailureKind::AccessDenied
    } else if contains_any(
        &lower,
        &[
            "socketexception",
            "connection refused",
            "connection reset",
            "connection closed",
            "failed host lookup",
            "handshake",
            "certificate",
            "tls",
            "超时",
            "timed out",
            "timeout",
            "网络请求失败",
            "代理",
            "proxy",
        ],
    ) {
        SpiderFailureKind::Network
    } else if contains_any(
        &lower,
        &[
            "http 404",
            "http 500",
            "http 502",
            "http 503",
            "内容过小",
            "源可能已失效",
            "脚本为空",
            "脚本解析失败",
            "语法错误",
            "syntaxerror",
            "referenceerror",
            "typeerror",
            "蜘蛛返回错误",
            "jvm 启动失败",
            "常驻蜘蛛进程启动失败",
            "clickhouse",
        ],
    ) {
        SpiderFailureKind::SourceBroken
    } else {
        SpiderFailureKind::Unknown
    };

    let mut out = SpiderFailure::new(kind, detail.clone());
    if kind == SpiderFailureKind::RuntimeMissing && runtime_installed == Some(true) {
        out.hint = "运行时疑似损坏，请重新安装应用恢复随包组件".to_string();
        out.message = format!("{}（{}）", out.title, out.hint);
    }
    if kind == SpiderFailureKind::AccessDenied
        && contains_any(&lower, &["签名服务", "sign service", "signature service"])
    {
        out.title = "源签名服务拒绝请求".to_string();
        out.hint = "签名或访问校验未通过；可检查代理出口、更新订阅或源，仍失败请联系提供者"
            .to_string();
        out.message = format!("{}（{}）", out.title, out.hint);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_runtime_missing_and_installed_damage() {
        let f = classify_spider_failure("缺少 JVM 运行时，无法启动", None);
        assert_eq!(f.kind, "runtimeMissing");
        assert!(f.actionable);
        let f2 = classify_spider_failure("缺少 JVM 运行时，无法启动", Some(true));
        assert_eq!(f2.kind, "runtimeMissing");
        assert!(f2.hint.contains("损坏"));
    }

    #[test]
    fn classifies_installing_and_needs_ext() {
        assert_eq!(
            classify_spider_failure("正在下载 JRE17", None).kind,
            "runtimeInstalling"
        );
        assert_eq!(
            classify_spider_failure("sourceexception: 需要 ext", None).kind,
            "needsExt"
        );
    }

    #[test]
    fn classifies_403_signature_without_mistaking_ordinary_numbers() {
        let f = classify_spider_failure("HTTP 403 signature service failed", None);
        assert_eq!(f.kind, "accessDenied");
        assert_eq!(f.title, "源签名服务拒绝请求");
        assert_eq!(classify_spider_failure("id=403 正常返回", None).kind, "unknown");
    }

    #[test]
    fn classifies_network_and_source_broken() {
        assert_eq!(
            classify_spider_failure("connection reset by peer", None).kind,
            "network"
        );
        assert_eq!(classify_spider_failure("HTTP 404 not found", None).kind, "sourceBroken");
        assert_eq!(classify_spider_failure("clickhouse query error", None).kind, "sourceBroken");
    }

    #[test]
    fn condenses_stack_and_unknown() {
        let long = format!("{}#0 foo\n#1 bar", "x".repeat(260));
        let f = classify_spider_failure(&long, None);
        assert_eq!(f.kind, "unknown");
        assert!(!f.actionable);
        assert_eq!(f.detail.chars().count(), 201);
        assert!(!f.detail.contains('#'));
        assert_eq!(condense_error("   "), "未知错误");
    }
}
