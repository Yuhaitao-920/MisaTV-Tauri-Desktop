//! 桌面 JVM 蜘蛛运行时（从已验证的 Kotlin Compose 桌面版 JvmRuntime.kt 移植）。
//!
//! 职责：定位 JRE 17、把随包 shim/unidbg/dex2jar/maven jar 释放到可写数据目录、
//! 构造 SpiderHost 启动所需的 classpath 与 JVM 参数。参数逐项对齐上游
//! assets/jvm/src/SpiderHost.java 与 lib/services/jar_spider/*。

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(desktop)]
use tauri::{Manager, Runtime};

#[path = "../../../src/services/bundled_runtime.rs"]
mod bundled_runtime;

/// Windows 下隐藏后台子进程（java.exe）的控制台窗口。
/// 只影响窗口显示，不影响 stdin/stdout/stderr 管道通信。非 Windows 为空操作。
pub(crate) fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

/// 清理上次运行遗留的 SpiderHost JVM（对齐上游 ProcessJob.adopt 的意图：
/// 绝不让残留 java.exe 锁住缓存目录/占用 chunk 端口）。
///
/// 背景 JVM 用 CREATE_NO_WINDOW 启动，Windows 下不会随父进程退出：一旦应用被
/// 强关或崩溃，旧 JVM 会残留，每个都占着一个 threadProxy/chunk 端口（19979+）。
/// 累积后新 JVM 的 threadProxy 从低位 bind 就会报
/// 「Java多线程启动失败: Address already in use: bind」，夸克原画线路全部失效。
///
/// 每次启动在加载任何 JAR、启动任何 JVM 之前同步清理「本应用数据目录下」的
/// java.exe；按可执行文件路径前缀匹配，绝不误杀系统里其他 Java 程序。
/// 即使清理失败也不致命（仅记日志），不影响本次启动。
pub(crate) fn kill_stale_jvm(data_dir: &Path) {
    #[cfg(windows)]
    {
        let prefix = data_dir
            .to_string_lossy()
            .replace('\\', "/")
            .replace('\'', "''")
            .to_lowercase();
        let mut ps = String::from(
            "Get-CimInstance Win32_Process -Filter \"name='java.exe'\" | Where-Object { $_.ExecutablePath -and $_.ExecutablePath.Replace('\\','/').ToLower().StartsWith('",
        );
        ps.push_str(&prefix);
        ps.push_str("') } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }");
        let mut cmd = Command::new("powershell.exe");
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps,
        ]);
        no_window(&mut cmd);
        match cmd.output() {
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr);
                if !err.trim().is_empty() {
                    log::warn!("[JvmRuntime] 清理残留 JVM 警告: {}", err.trim());
                }
            }
            Err(e) => log::warn!("[JvmRuntime] 清理残留 JVM 失败: {e}"),
        }
    }
    #[cfg(not(windows))]
    let _ = data_dir;
}

/// 10 个 shim jar（上游 assets/jvm/*.jar，随包 resources/jvm/shims/）。
pub const SHIM_JARS: &[&str] = &[
    "stubs.jar",
    "spider-host.jar",
    "shell-shim.jar",
    "native-bridge.jar",
    "aowu-shim.jar",
    "prefs-shim.jar",
    "okhttp4-compat.jar",
    "proxy-bridge.jar",
    "bigstr-repair.jar",
    "go-proxy-shim.jar",
];

/// unidbg 0.9.9 运行期（18 个，约 39MB），首次解包加固壳 ARM .so 用。
pub const NATIVE_JARS: &[&str] = &[
    "unidbg-android-0.9.9.jar", "unidbg-api-0.9.9.jar",
    "unidbg-unicorn2-0.9.9.jar", "unidbg-dynarmic-0.9.9.jar",
    "unicorn-1.0.15.jar", "capstone-3.1.8.jar", "keystone-0.9.7.jar",
    "demumble-1.0.4.jar", "commons-codec-1.21.0.jar",
    "commons-collections4-4.5.0.jar", "commons-io-2.21.0.jar",
    "fastjson-1.2.83.jar", "apk-parser-2.6.10.jar", "jna-5.10.0.jar",
    "native-lib-loader-2.3.5.jar", "asm-9.7.jar",
    "slf4j-api-2.0.16.jar", "slf4j-simple-2.0.16.jar",
];

/// SpiderHost 依赖的 maven 库（随包 resources/jvm/maven/）。
pub const MAVEN_JARS: &[&str] = &[
    "gson-2.10.1.jar", "json-20180813.jar", "okhttp-3.14.9.jar",
    "okio-1.17.5.jar", "jsoup-1.17.2.jar", "slf4j-api-2.0.16.jar",
    "slf4j-simple-2.0.16.jar", "bcprov-jdk18on-1.78.1.jar",
    "sqlite-jdbc-3.46.1.0.jar",
];

/// dex2jar 2.4 工具链（23 个，随包 resources/jvm/d2j/）。
pub const D2J_JARS: &[&str] = &[
    "dex-tools-v2.4.jar", "d2j-base-cmd-v2.4.jar", "d2j-jasmin-v2.4.jar",
    "d2j-smali-v2.4.jar", "dex-ir-v2.4.jar", "dex-reader-api-v2.4.jar",
    "dex-reader-v2.4.jar", "dex-translator-v2.4.jar", "dex-writer-v2.4.jar",
    "dx-30.0.2.jar", "asm-9.5.jar", "asm-analysis-9.5.jar",
    "asm-commons-9.5.jar", "asm-tree-9.5.jar", "asm-util-9.5.jar",
    "antlr-3.5.2.jar", "antlr-runtime-3.5.2.jar", "antlr4-4.9.3.jar",
    "antlr4-runtime-4.9.3.jar", "ST4-4.3.1.jar", "icu4j-69.1.jar",
    "javax.json-1.0.4.jar", "org.abego.treelayout.core-1.0.3.jar",
];

/// 目录布局（对齐 DesktopPaths）。
#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub shims: PathBuf,
    pub native: PathBuf,
    pub d2j: PathBuf,
    pub maven: PathBuf,
    pub spider_cache: PathBuf,
    pub jars: PathBuf,
    pub converted: PathBuf,
    pub payloads: PathBuf,
}

impl Paths {
    pub fn new(root: PathBuf) -> Self {
        let shims = root.join("shims");
        let native = root.join("native");
        let spider_cache = root.join("spider_cache");
        let paths = Self {
            root: root.clone(),
            shims: shims.clone(),
            native: native.clone(),
            d2j: root.join("d2j"),
            maven: root.join("maven"),
            spider_cache: spider_cache.clone(),
            jars: spider_cache.join("jars"),
            converted: spider_cache.join("converted"),
            payloads: spider_cache.join("payloads"),
        };
        for d in [&paths.root, &shims, &native, &paths.d2j, &paths.maven,
                  &paths.jars, &paths.converted, &paths.payloads] {
            let _ = std::fs::create_dir_all(d);
        }
        paths
    }
}

/// 找到随包资源目录（Tauri 打包可能保留 resources/ 子目录，也可能平铺）。
fn resource_base<R: Runtime>(app: &impl Manager<R>) -> Option<PathBuf> {
    let res = app.path().resource_dir().ok()?;
    if res.join("jvm").is_dir() {
        Some(res)
    } else if res.join("resources").join("jvm").is_dir() {
        Some(res.join("resources"))
    } else {
        None
    }
}

/// 把资源目录里的 jar 释放到目标目录（按大小跳过，避免每次启动重复写大文件）。
fn release_jars(from: &Path, to: &Path, names: &[&str]) -> Result<usize, String> {
    let mut written = 0usize;
    for name in names {
        let src = from.join(name);
        let dst = to.join(name);
        if !src.exists() {
            return Err(format!("随包资源缺失: {}", src.display()));
        }
        let need = match (std::fs::metadata(&src), std::fs::metadata(&dst)) {
            (Ok(a), Ok(b)) => a.len() != b.len(),
            _ => true,
        };
        if need {
            let bytes = std::fs::read(&src).map_err(|e| format!("读取 {} 失败: {e}", src.display()))?;
            std::fs::write(&dst, bytes).map_err(|e| format!("写入 {} 失败: {e}", dst.display()))?;
            written += 1;
        }
    }
    Ok(written)
}

/// 释放全部运行时资源（shims / native / d2j / maven）。幂等。
pub fn prepare_resources<R: Runtime>(
    app: &impl Manager<R>,
    paths: &Paths,
) -> Result<(), String> {
    let base = resource_base(app).ok_or_else(|| "未找到随包 jvm 资源目录".to_string())?;
    release_jars(&base.join("jvm/shims"), &paths.shims, SHIM_JARS)?;
    release_jars(&base.join("jvm/native"), &paths.native, NATIVE_JARS)?;
    release_jars(&base.join("jvm/d2j"), &paths.d2j, D2J_JARS)?;
    // maven 库可选：缺失不致命（部分环境用系统已装的同名库兜底）。
    let _ = release_jars(&base.join("jvm/maven"), &paths.maven, MAVEN_JARS);
    // 随包 JRE 17 释放到 data/jre（首次约 80MB，按 java.exe 存在性跳过）。
    // find_java_plain 只查 data/jre，因此必须先在这里落地。
    let bundled_jre = base.join("jvm").join("jre");
    let data_jre = paths.root.join("jre");
    // 对齐上游 BundledRuntime.directMode：安装目录可写时直连随包 JRE，不复制整份副本。
    let direct = bundled_runtime::direct_mode("jvm/jre", None);
    if direct.is_some() {
        log::info!("[JvmRuntime] 随包 JRE 直连模式，无需复制到 userdata");
    } else if !data_jre.join("bin/java.exe").exists() && bundled_jre.join("bin/java.exe").exists() {
        if let Err(e) = copy_dir_recursive(&bundled_jre, &data_jre) {
            log::warn!("[JvmRuntime] JRE 释放失败: {e}（将尝试 JAVA_HOME/PATH）");
        } else {
            log::info!("[JvmRuntime] JRE 已释放到 {}", data_jre.display());
        }
    }
    log::info!("[JvmRuntime] 运行时资源就绪 shims={} native={} d2j={}",
        SHIM_JARS.len(), NATIVE_JARS.len(), D2J_JARS.len());
    Ok(())
}

/// 定位 java 可执行文件：随包 jre > JAVA_HOME > PATH。要求版本 >= 17。
pub fn find_java<R: Runtime>(app: &impl Manager<R>) -> Result<PathBuf, String> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    // 随包完整 JRE（CI 下载 Temurin JRE 17 放到 resources/jvm/jre/）。
    // 安装目录可写时直连随包目录，否则复制到 data/jre（保持与 mpv 一致的可写策略）。
    let direct = bundled_runtime::direct_mode("jvm/jre", None);
    if let Some(ref dir) = direct {
        let exe = dir.join("bin/java.exe");
        if exe.exists() {
            candidates.push(exe);
        }
    }
    if let Some(base) = resource_base(app) {
        let bundled = base.join("jvm").join("jre");
        let data_jre = app.path().app_data_dir().unwrap_or_default().join("jre");
        if !data_jre.join("bin/java.exe").exists() && bundled.join("bin/java.exe").exists() {
            if direct.is_none() {
                copy_dir_recursive(&bundled, &data_jre)?;
                candidates.push(data_jre.join("bin/java.exe"));
            } else {
                candidates.push(bundled.join("bin/java.exe"));
            }
        } else if data_jre.join("bin/java.exe").exists() {
            candidates.push(data_jre.join("bin/java.exe"));
        }
    }
    if let Ok(home) = std::env::var("JAVA_HOME") {
        candidates.push(PathBuf::from(home).join("bin").join("java.exe"));
    }
    candidates.push(PathBuf::from("java"));

    let mut last = String::new();
    for exe in candidates {
        let mut cmd = Command::new(&exe);
        no_window(&mut cmd);
        match cmd.arg("-version").output() {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout).to_string()
                    + &String::from_utf8_lossy(&out.stderr);
                let v = major_version(&text);
                if v >= 17 {
                    log::info!("[JvmRuntime] 使用 JRE: {} (version {})", exe.display(), v);
                    return Ok(exe);
                }
                last = format!("版本不足 17: {}", exe.display());
            }
            Err(e) => last = format!("{e} @ {}", exe.display()),
        }
    }
    Err(format!("未找到 Java 17+（{last}）。请安装 JDK 17 或检查随包 JRE。"))
}

/// 无 AppHandle 版本 JRE 定位：数据目录 jre > JAVA_HOME > PATH。
/// （随包资源在 init 阶段已释放到 data/jre，因此这里只需数据目录。）
pub fn find_java_plain(paths: &Paths) -> Result<PathBuf, String> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let data_jre = paths.root.join("jre");
    candidates.push(data_jre.join("bin/java.exe"));
    if let Ok(home) = std::env::var("JAVA_HOME") {
        candidates.push(PathBuf::from(home).join("bin").join("java.exe"));
    }
    candidates.push(PathBuf::from("java"));
    let mut last = String::new();
    for exe in candidates {
        let mut cmd = Command::new(&exe);
        no_window(&mut cmd);
        match cmd.arg("-version").output() {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout).to_string()
                    + &String::from_utf8_lossy(&out.stderr);
                let v = major_version(&text);
                if v >= 17 {
                    log::info!("[JvmRuntime] 使用 JRE: {} (version {})", exe.display(), v);
                    return Ok(exe);
                }
                last = format!("版本不足 17: {}", exe.display());
            }
            Err(e) => last = format!("{e} @ {}", exe.display()),
        }
    }
    Err(format!("未找到 Java 17+（{last}）。请确认随包 JRE 完整。"))
}

fn major_version(out: &str) -> u32 {
    // 形如 openjdk version "17.0.13" 或 java version "1.8.0_xxx"
    let bytes = out.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'"' {
            let rest = &out[i + 1..];
            let end = rest.find('"').unwrap_or(rest.len());
            let ver = &rest[..end];
            let mut it = ver.split('.');
            let a = it.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
            return if a == 1 { it.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0) } else { a };
        }
    }
    0
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let to = dst.join(entry.file_name());
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &to)?;
        } else {
            std::fs::copy(entry.path(), &to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// 供 fetch 模块复用：把随包 jvm 资源目录整体释放到数据目录。
#[cfg(desktop)]
pub(crate) fn copy_dir_recursive_pub(src: &Path, dst: &Path) -> Result<(), String> {
    copy_dir_recursive(src, dst)
}

/// SpiderHost classpath：所有 shim（排除 shell-shim）+ native(unidbg) + maven。
/// ★ 绝不能把 shell-shim.jar 放进 classpath：它是纯 Java 影子 DexNative，
///   没有 -Dtvbox.shellShimClasses 时 getSpider 恒 null → Guard.init 首个调用 NPE。
pub fn build_class_path(paths: &Paths) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&paths.shims) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.ends_with(".jar") && name != "shell-shim.jar" {
                parts.push(e.path().to_string_lossy().into_owned());
            }
        }
    }
    if let Ok(rd) = std::fs::read_dir(&paths.native) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().ends_with(".jar") {
                parts.push(e.path().to_string_lossy().into_owned());
            }
        }
    }
    if let Ok(rd) = std::fs::read_dir(&paths.maven) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().ends_with(".jar") {
                parts.push(e.path().to_string_lossy().into_owned());
            }
        }
    }
    parts.join(";")
}

/// dex2jar classpath（data/d2j 下所有 jar，分号分隔）。
pub fn d2j_class_path(paths: &Paths) -> String {
    let mut names: Vec<_> = match std::fs::read_dir(&paths.d2j) {
        Ok(rd) => rd.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".jar")).collect(),
        Err(_) => return String::new(),
    };
    names.sort_by_key(|e| e.file_name());
    names.iter().map(|e| e.path().to_string_lossy().into_owned()).collect::<Vec<_>>().join(";")
}

/// JDK17 兼容参数 + 原生桥参数（对齐 jvmCommonArgs + nativeProps）。
pub fn jvm_args(java: &Path, paths: &Paths, d2j_cp: &str) -> Vec<String> {
    let open_packages = [
        "java.base/java.lang", "java.base/java.lang.reflect", "java.base/java.lang.invoke",
        "java.base/java.util", "java.base/java.util.concurrent", "java.base/java.io",
        "java.base/java.net", "java.base/java.nio", "java.base/java.security",
        "java.base/java.text", "java.base/sun.net.www.protocol.jar",
    ];
    let mut args: Vec<String> = vec![
        "-noverify".into(), "-Xms16m".into(), "-Xmx1024m".into(),
        "-XX:MaxMetaspaceSize=256m".into(), "-XX:+UseSerialGC".into(),
        "-XX:TieredStopAtLevel=1".into(),
        "-Djava.security.manager=allow".into(),
        "-Dfile.encoding=UTF-8".into(),
        "-Dsun.stdout.encoding=UTF-8".into(),
        "-Dsun.stderr.encoding=UTF-8".into(),
    ];
    for p in open_packages {
        args.push(format!("--add-opens={p}=ALL-UNNAMED"));
    }
    // 原生桥：unidbg dynarmic 后端 + dex2jar 路径 + spider 缓存目录。
    args.push("-Dtvbox.native.backend=dynarmic".into());
    args.push(format!("-Dtvbox.native.work={}", paths.spider_cache.display()));
    args.push(format!("-Dtvbox.native.patch={}", paths.payloads.display()));
    args.push(format!("-Dtvbox.d2j.java={}", java.display()));
    args.push(format!("-Dtvbox.d2j.cp={d2j_cp}"));
    args.push(format!("-Dtvbox.d2j.cache={}", paths.native.join("runtime_dex").display()));
    args.push(format!("-Dtvbox.spiderCacheDir={}", paths.spider_cache.display()));
    args.push("-Dmisatv.spider.playbackScanDialogs=false".into());
    args.push("-Djna.nosys=true".into());
    let _ = std::fs::create_dir_all(paths.native.join("runtime_dex"));
    args
}
