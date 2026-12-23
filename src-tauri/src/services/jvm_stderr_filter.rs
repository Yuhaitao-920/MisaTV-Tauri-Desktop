//! JVM stderr 堆栈折叠过滤器（共享实现见 `src-tauri/shared/jvm_stderr_filter.rs`）。

#[path = "../../shared/jvm_stderr_filter.rs"]
mod imp;

pub use imp::{is_jvm_noise, JvmStderrFilter};
