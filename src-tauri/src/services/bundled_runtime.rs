//! 随包运行时直连模式（对齐上游 `lib/services/bundled_runtime.dart`）。
//!
//! Windows 安装目录可写时直连 `<exe>/runtime/<name>`，不再往 userdata 复制整份
//! JRE 副本（约 205MB）；只读安装目录（典型 Program Files）与不可写环境仍走
//! 复制策略：运行时需要往自己目录写 shims / 版本标记 / 缓存。
//! 随包缺失才回退下载逻辑。纯逻辑，便于独立自检。

use std::path::{Path, PathBuf};

fn candidate_roots(exe_dir: Option<&Path>) -> Option<Vec<PathBuf>> {
    let base = match exe_dir {
        Some(p) => p.to_path_buf(),
        None => std::env::current_exe().ok()?.parent()?.to_path_buf(),
    };
    Some(vec![
        base.join("runtime"),
        base.join("resources"),
        base.join("..").join("Resources").join("runtime"),
        base,
    ])
}

/// 随包根目录：`<exe>/runtime` / `<exe>/resources` / `<exe>/../Resources/runtime`；不存在返回 None。
pub fn root(exe_dir: Option<&Path>) -> Option<PathBuf> {
    candidate_roots(exe_dir)?
        .into_iter()
        .find(|c| c.is_dir())
}

/// 随包中的指定运行时目录；不存在返回 None。
pub fn locate(name: &str, exe_dir: Option<&Path>) -> Option<PathBuf> {
    candidate_roots(exe_dir)?
        .into_iter()
        .map(|c| c.join(name))
        .find(|d| d.is_dir())
}

/// 实际探测目录是否可写（创建并删除一个一次性探针文件）。
pub fn is_dir_writable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let probe = dir.join(format!(".misatv-write-{}", std::process::id()));
    match std::fs::OpenOptions::new().create_new(true).write(true).open(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// 是否可以采用直连模式：只有 Windows 随包目录存在且安装目录可写时成立。
///
/// 返回直连的运行时目录；不可写 / 非 Windows / 随包缺失时返回 None，调用方回退复制。
pub fn direct_mode(name: &str, exe_dir: Option<&Path>) -> Option<PathBuf> {
    if cfg!(not(target_os = "windows")) {
        return None;
    }
    let base = match exe_dir {
        Some(p) => p.to_path_buf(),
        None => std::env::current_exe().ok()?.parent()?.to_path_buf(),
    };
    let runtime = locate(name, Some(&base))?;
    if is_dir_writable(&base) && is_dir_writable(&runtime) {
        Some(runtime)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locates_runtime_and_probes_writability() {
        let base = std::env::temp_dir().join(format!("misatv-bundled-{}", std::process::id()));
        let runtime = base.join("runtime").join("jvm").join("jre");
        let _ = std::fs::create_dir_all(&runtime);
        assert_eq!(root(Some(&base)), Some(base.join("runtime")));
        assert_eq!(locate("jvm/jre", Some(&base)), Some(runtime.clone()));
        assert!(is_dir_writable(&runtime));
        assert!(!is_dir_writable(&base.join("nonexistent-dir")));
        let _ = std::fs::remove_dir_all(&base);
    }
}
