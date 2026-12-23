//! JVM stderr 堆栈折叠过滤器（对齐上游 `services/jar_spider/spider_host.dart::JvmStderrFilter`）。
//!
//! 加固壳 JVM 会反复打印整屏异常堆栈，`errorTail` 与运行日志很快被噪声淹没。
//! 本过滤器把「异常首行 + 后续堆栈」收成一个块，按首行计数折叠高频同类异常，
//! 并保留最近一条有意义的 stderr。零外部依赖，通过 `#[path]` 供主 crate 与 spider 插件复用。

const MAX_HEADERS: usize = 256;

#[derive(Debug)]
pub struct JvmStderrFilter {
    pub spam_threshold: usize,
    counts: Vec<(String, usize)>,
    header: Option<String>,
    frames: usize,
    last_meaningful: Option<String>,
}

impl Default for JvmStderrFilter {
    fn default() -> Self {
        Self::new(20)
    }
}

impl JvmStderrFilter {
    pub fn new(spam_threshold: usize) -> Self {
        Self {
            spam_threshold: spam_threshold.max(1),
            counts: Vec::new(),
            header: None,
            frames: 0,
            last_meaningful: None,
        }
    }

    /// 最近一条有意义的 stderr（堆栈场景取首行）。
    pub fn last_meaningful_line(&self) -> Option<&str> {
        self.last_meaningful.as_deref()
    }

    /// 喂入一行，返回需要保留的行（空 vec = 被折叠）。
    pub fn feed(&mut self, line: &str) -> Vec<String> {
        if is_jvm_noise(line) {
            return Vec::new();
        }
        if self.header.is_some() {
            if is_continuation(line) {
                self.frames += 1;
                return Vec::new();
            }
            let mut out = self.close_block();
            out.extend(self.feed(line));
            return out;
        }
        if is_header(line) {
            self.header = Some(line.to_string());
            self.frames = 0;
            self.last_meaningful = Some(line.to_string());
            return Vec::new();
        }
        self.last_meaningful = Some(line.to_string());
        vec![line.to_string()]
    }

    /// 流结束（子进程退出）时冲掉未闭合的堆栈块。
    pub fn flush(&mut self) -> Vec<String> {
        if self.header.is_none() {
            Vec::new()
        } else {
            self.close_block()
        }
    }

    fn close_block(&mut self) -> Vec<String> {
        let Some(header) = self.header.take() else {
            return Vec::new();
        };
        let frames = self.frames;
        self.frames = 0;

        let nth = if let Some(entry) = self.counts.iter_mut().find(|(k, _)| *k == header) {
            entry.1 += 1;
            entry.1
        } else {
            if self.counts.len() >= MAX_HEADERS {
                self.counts.remove(0);
            }
            self.counts.push((header.clone(), 1));
            1
        };
        if nth > self.spam_threshold && nth % self.spam_threshold != 0 {
            return Vec::new();
        }

        let mut out = header;
        let mut details = Vec::new();
        if frames > 0 {
            details.push(format!("堆栈 {frames} 行已折叠"));
        }
        if nth > 1 {
            details.push(format!("同类第 {nth} 次"));
        }
        if !details.is_empty() {
            out.push_str("（");
            out.push_str(&details.join("；"));
            out.push('）');
        }
        vec![out]
    }
}

fn is_java_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn is_exception_class_name(head: &str) -> bool {
    let parts: Vec<&str> = head.split('.').collect();
    if parts.len() < 2 {
        return false;
    }
    let last = parts[parts.len() - 1];
    if !(last.ends_with("Exception") || last.ends_with("Error")) {
        return false;
    }
    parts.iter().all(|p| is_java_ident(p))
}

/// `^(?:Caused by:\s*)?(?:[A-Za-z_$][\w$]*\.)+[A-Za-z_$][\w$]*(?:Exception|Error)(?::.*)?$`
/// 或 `^Exception in thread "[^"]*"\s+...`。
fn is_header(line: &str) -> bool {
    let mut rest = line.trim_end();
    if let Some(after) = rest.strip_prefix("Exception in thread \"") {
        let Some(end) = after.find('"') else {
            return false;
        };
        rest = after[end + 1..].trim_start();
    } else if let Some(after) = rest.strip_prefix("Caused by:") {
        rest = after.trim_start();
    }
    let head = rest.split(':').next().unwrap_or("");
    is_exception_class_name(head)
}

/// 堆栈帧 / `... N more` / `Caused by:` / `Suppressed:`（均要求行首空白）。
fn is_continuation(line: &str) -> bool {
    let ws_len = line
        .chars()
        .take_while(|&c| c == ' ' || c == '\t')
        .count();
    if ws_len == 0 {
        return false;
    }
    let trimmed = line[ws_len..].trim_end();
    if trimmed.starts_with("at ") && trimmed[3..].split_whitespace().next().is_some() {
        return true;
    }
    if let Some(more) = trimmed.strip_prefix("...") {
        let mut body = more.trim_start();
        if let Some(idx) = body.find("more") {
            body = body[..idx].trim_end();
            return !body.is_empty() && body.chars().all(|c| c.is_ascii_digit());
        }
    }
    for prefix in ["Caused by:", "Suppressed:"] {
        if let Some(after) = trimmed.strip_prefix(prefix) {
            if !after.trim_start().is_empty() {
                return true;
            }
        }
    }
    false
}

/// JVM 自身的启动告警，与站源无关，不进入 errorTail。
pub fn is_jvm_noise(line: &str) -> bool {
    line.starts_with("OpenJDK 64-Bit Server VM warning")
        || line.contains("-noverify were deprecated")
        || line.starts_with("WARNING: System::setSecurityManager")
        || line.starts_with("WARNING: Please consider reporting this to the maintainers")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_stack_and_keeps_last_meaningful() {
        let mut f = JvmStderrFilter::default();
        assert!(f
            .feed("OpenJDK 64-Bit Server VM warning: -noverify were deprecated")
            .is_empty());
        assert!(f.feed("java.lang.RuntimeException: boom").is_empty());
        assert!(f.feed("\tat com.example.A.run(A.java:12)").is_empty());
        assert!(f.feed("\t... 7 more").is_empty());
        let emitted = f.feed("服务就绪");
        assert_eq!(emitted.len(), 2);
        assert!(emitted[0].contains("堆栈 2 行已折叠"));
        assert_eq!(emitted[1], "服务就绪");
        assert_eq!(f.last_meaningful_line(), Some("服务就绪"));
        assert!(f.flush().is_empty());
    }

    #[test]
    fn collapses_repeated_exceptions_at_threshold() {
        let mut f = JvmStderrFilter::new(2);
        let mut emitted = Vec::new();
        for _ in 0..5 {
            emitted.extend(f.feed("java.io.IOException: timeout"));
            emitted.extend(f.feed("\tat java.net.Socket.read(Socket.java:1)"));
        }
        emitted.extend(f.flush());
        // threshold=2：第 1、2、4 次保留，第 3、5 次折叠（nth % threshold != 0）。
        assert_eq!(emitted.len(), 3);
        assert!(emitted[0].contains("堆栈 1 行已折叠"));
        assert!(emitted[2].contains("同类第 4 次"));
    }
}
