//! Windows Job Object 子进程树收养（共享实现见 `src-tauri/shared/process_job.rs`）。

#[path = "../../shared/process_job.rs"]
mod imp;

pub use imp::{adopt, adopt_child, adopt_with, should_adopt, ManagedRuntime};
