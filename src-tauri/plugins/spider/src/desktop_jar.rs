//! 站点 JAR 下载 + dex2jar 转换 + 缓存（从 JarManager.kt 移植）。
//! 订阅 spider 字段形如 `url;md5;hash`：下载原始包 → 若含 classes.dex 则外部
//! dex2jar 转 class → DexJarRepair 修 super 误译 → 合并 assets/.so/.guard → 缓存。

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::desktop_runtime::{d2j_class_path, Paths, SHIM_JARS};

#[path = "../../../src/services/dex_big_string.rs"]
mod dex_big_string;

const CONVERTED_REV: u32 = 3;

#[derive(Clone, Debug)]
struct JarSpec {
    url: String,
    key: String,
}

/// 解析 `url;md5;hash`：key 优先声明的 md5，否则取 URL 的 md5。
fn parse_spec(raw: &str) -> Option<JarSpec> {
    let spec = raw.trim();
    if spec.is_empty() { return None; }
    let parts: Vec<&str> = spec.split(';').collect();
    let url = parts[0].trim();
    if !url.to_lowercase().starts_with("http") { return None; }
    let mut md5 = String::new();
    for i in 1..parts.len().saturating_sub(1) {
        if parts[i].trim().eq_ignore_ascii_case("md5") {
            md5 = parts[i + 1].trim().to_lowercase();
        }
    }
    let key = if md5.is_empty() { md5_hex(url.as_bytes()) } else { md5 };
    Some(JarSpec { url: url.to_string(), key })
}

fn md5_hex(bytes: &[u8]) -> String {
    use md5::Digest;
    let mut h = md5::Md5::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

/// zip 内的条目名集合。
fn zip_names(path: &Path) -> Vec<String> {
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };
    let mut archive = match zip::ZipArchive::new(file) {
        Ok(z) => z,
        Err(_) => return Vec::new(),
    };
    (0..archive.len()).filter_map(|i| archive.by_index(i).ok().map(|f| f.name().to_string())).collect()
}

fn looks_like_spider_jar(path: &Path) -> bool {
    zip_names(path).iter().any(|n| {
        let l = n.to_lowercase();
        l.ends_with(".class") || l.ends_with(".dex") || l.ends_with(".so")
            || l.ends_with(".guard") || l.starts_with("assets/")
    })
}

/// 下载原始包（带重试，写 .part 后原子改名）。
fn download(url: &str, target: &Path) -> Result<(), String> {
    log::info!("[JarManager] 下载 JAR: {}", &url[..url.len().min(100)]);
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(60))
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .map_err(|e| e.to_string())?;
    let bytes = client.get(url)
        .header("User-Agent", "MisaTV/1.0")
        .send().map_err(|e| format!("JAR 下载失败: {e}"))?
        .error_for_status().map_err(|e| format!("JAR HTTP 错误: {e}"))?
        .bytes().map_err(|e| e.to_string())?;
    if bytes.len() < 512 { return Err("JAR 过小".into()); }
    let tmp = PathBuf::from(format!("{}.part", target.display()));
    let mut f = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    f.write_all(&bytes).map_err(|e| e.to_string())?;
    drop(f);
    if target.exists() { let _ = std::fs::remove_file(target); }
    std::fs::rename(&tmp, target).map_err(|e| e.to_string())?;
    Ok(())
}

/// 外部 dex2jar 转换：java -cp <d2j> Dex2jarCmd raw -o part --force
fn dex2jar(java: &Path, d2j_cp: &str, raw: &Path, part: &Path) -> Result<(), String> {
    let mut cmd = Command::new(java);
    crate::desktop_runtime::no_window(&mut cmd);
    let out = cmd
        .args(["-Xmx512m", "-XX:+UseSerialGC", "-XX:TieredStopAtLevel=1", "-Dfile.encoding=UTF-8",
               "-cp", d2j_cp, "com.googlecode.dex2jar.tools.Dex2jarCmd"])
        .arg(raw).arg("-o").arg(part).arg("--force")
        .output().map_err(|e| format!("dex2jar 启动失败: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    if !out.status.success() || !part.exists() || std::fs::metadata(part).map(|m| m.len()).unwrap_or(0) < 512 {
        let tail = text.trim().lines().last().unwrap_or("dex2jar 失败");
        let _ = std::fs::remove_file(part);
        return Err(format!("dex2jar 转换失败: {}", &tail[..tail.len().min(120)]));
    }
    Ok(())
}

/// DEX 超限字符串常量预修补（对齐上游 `dex_big_string.dart` / `jar_spider.dart::_prepatchBigStrings`）。
/// 把超过 class 常量池 65535 字节上限的字符串换成短占位符，保存 sidecar 供 BigStrRepair 还原；
/// 没有超限常量时返回 None，调用方照常用原包转换。
fn prepatch_dex_big_strings(raw: &Path, part: &Path) -> Option<(PathBuf, PathBuf)> {
    let bytes = std::fs::read(raw).ok()?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let patched_jar = PathBuf::from(format!("{}.dexpatch.jar", part.display()));
    let sidecar = PathBuf::from(format!("{}.bigstr", part.display()));
    let mut hits = Vec::new();
    let mut changed = false;
    let out = std::fs::File::create(&patched_jar).ok()?;
    let mut zw = zip::ZipWriter::new(out);
    let opts = zip::write::SimpleFileOptions::default();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i).ok()?;
        let name = f.name().to_string();
        let mut data = Vec::new();
        f.read_to_end(&mut data).ok()?;
        if name.to_lowercase().ends_with(".dex") {
            let patch = dex_big_string::patch_dex_big_strings(&data, hits.len());
            if patch.patched() {
                changed = true;
                hits.extend(patch.hits);
                data = patch.bytes;
            }
        }
        zw.start_file(&name, opts).ok()?;
        zw.write_all(&data).ok()?;
    }
    zw.finish().ok()?;
    if !changed {
        let _ = std::fs::remove_file(&patched_jar);
        return None;
    }
    std::fs::write(&sidecar, dex_big_string::encode_big_string_sidecar(&hits)).ok()?;
    log::warn!("[JarManager] {}", dex_big_string::describe_big_string_hits(&hits));
    Some((patched_jar, sidecar))
}

/// 用 BigStrRepair 把 dex2jar 产物里的占位符还原成完整字符串（失败保留原产物）。
fn restore_big_strings(
    java: &Path,
    d2j_cp: &str,
    bridge: &Path,
    product: &Path,
    sidecar: &Path,
) -> Option<PathBuf> {
    let tool = bridge.parent()?.join("bigstr-repair.jar");
    if !tool.exists() { return None; }
    let work = PathBuf::from(format!("{}.bigstr.jar", product.display()));
    let cp = format!("{};{}", tool.display(), d2j_cp);
    let mut cmd = Command::new(java);
    crate::desktop_runtime::no_window(&mut cmd);
    let ok = cmd
        .args(["-Xmx384m", "-XX:+UseSerialGC", "-XX:TieredStopAtLevel=1", "-Dfile.encoding=UTF-8",
               "-cp", &cp, "com.kniephos.jarfix.BigStrRepair"])
        .arg(sidecar).arg(product).arg(&work)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if ok
        && std::fs::metadata(&work).map(|m| m.len()).unwrap_or(0) > 1024
        && zip_names(&work).iter().any(|n| n.to_lowercase().ends_with(".class"))
    {
        Some(work)
    } else {
        let _ = std::fs::remove_file(&work);
        None
    }
}

/// DexJarRepair：native-bridge.jar 的修 classifier，失败保留原产物。
fn repair(java: &Path, d2j_cp: &str, bridge: &Path, raw: &Path, part: &Path) -> Option<PathBuf> {
    let work = PathBuf::from(format!("{}.fixed.jar", part.display()));
    let cp = format!("{};{}", bridge.display(), d2j_cp);
    let mut cmd = Command::new(java);
    crate::desktop_runtime::no_window(&mut cmd);
    let ok = cmd
        .args(["-Xmx512m", "-XX:+UseSerialGC", "-XX:TieredStopAtLevel=1", "-Dfile.encoding=UTF-8",
               "-cp", &cp, "com.winbox.nativebridge.DexJarRepair"])
        .arg(raw).arg(&work).arg(java).arg(d2j_cp)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if ok && std::fs::metadata(&work).map(|m| m.len()).unwrap_or(0) > 1024
        && zip_names(&work).iter().any(|n| n.to_lowercase().ends_with(".class")) {
        Some(work)
    } else {
        let _ = std::fs::remove_file(&work);
        None
    }
}

/// 合并原包的 assets/、*.so、*.guard 到产物（加固壳读 .so 必需）。
fn merge_assets(raw: &Path, jar: &Path) {
    let result = (|| -> Result<(), String> {
        let existing: std::collections::HashSet<String> = zip_names(jar).into_iter().collect();
        let out = PathBuf::from(format!("{}.merged", jar.display()));
        let dst = std::fs::File::create(&out).map_err(|e| e.to_string())?;
        let mut zw = zip::ZipWriter::new(dst);
        let opts = zip::write::SimpleFileOptions::default();
        // 先写产物全部条目
        let src = std::fs::File::open(jar).map_err(|e| e.to_string())?;
        let mut za = zip::ZipArchive::new(src).map_err(|e| e.to_string())?;
        for i in 0..za.len() {
            let mut f = za.by_index(i).map_err(|e| e.to_string())?;
            if f.is_dir() { continue; }
            let name = f.name().to_string();
            zw.start_file(&name, opts).map_err(|e| e.to_string())?;
            let mut buf = Vec::new();
            f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            zw.write_all(&buf).map_err(|e| e.to_string())?;
        }
        drop(za);
        // 再补原包资源
        let src = std::fs::File::open(raw).map_err(|e| e.to_string())?;
        let mut za = zip::ZipArchive::new(src).map_err(|e| e.to_string())?;
        for i in 0..za.len() {
            let mut f = za.by_index(i).map_err(|e| e.to_string())?;
            if f.is_dir() { continue; }
            let name = f.name().to_string();
            let l = name.to_lowercase();
            let keep = name.starts_with("assets/") || l.ends_with(".so") || l.ends_with(".guard");
            if !keep || existing.contains(&name) { continue; }
            zw.start_file(&name, opts).map_err(|e| e.to_string())?;
            let mut buf = Vec::new();
            f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            zw.write_all(&buf).map_err(|e| e.to_string())?;
        }
        drop(za);
        let _written = zw.finish().map_err(|e| e.to_string())?; // finish 消费 zw，无需再 drop
        if std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0) > 1024 && std::fs::remove_file(jar).is_ok() {
            std::fs::rename(&out, jar).map_err(|e| e.to_string())?;
        } else {
            let _ = std::fs::remove_file(&out);
        }
        Ok(())
    })();
    if let Err(e) = result {
        log::warn!("[JarManager] assets 合并失败（保留原产物）: {e}");
    }
}

fn prepare_one(spec: &JarSpec, java: &Path, d2j_cp: &str, paths: &Paths) -> Result<PathBuf, String> {
    let raw = paths.jars.join(format!("{}.jar", spec.key));
    if !raw.exists() || std::fs::metadata(&raw).map(|m| m.len()).unwrap_or(0) < 512 || !looks_like_spider_jar(&raw) {
        download(&spec.url, &raw)?;
        if !looks_like_spider_jar(&raw) {
            return Err(format!("下载内容不是有效蜘蛛 JAR: {}", &spec.url[..spec.url.len().min(80)]));
        }
    }
    let names = zip_names(&raw);
    if !names.iter().any(|n| n.to_lowercase().ends_with(".dex")) {
        log::info!("[JarManager] {} 已是 class jar，直接用", &spec.key[..spec.key.len().min(8)]);
        return Ok(raw);
    }
    let target = paths.converted.join(format!("{}.v{}.jar", spec.key, CONVERTED_REV));
    let needs_assets = names.iter().any(|n| {
        let l = n.to_lowercase();
        l.ends_with(".so") || l.ends_with(".guard") || (l.starts_with("assets/") && l.ends_with(".bin"))
    });
    if target.exists() && std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0) > 1024 {
        let ok = !needs_assets || zip_names(&target).iter().any(|n| n.starts_with("assets/"));
        if ok { return Ok(target); }
        let _ = std::fs::remove_file(&target);
    }
    log::info!("[JarManager] {} 开始 dex2jar 转换（较慢）…", &spec.key[..spec.key.len().min(8)]);
    let part = paths.converted.join(format!("{}.part.jar", spec.key));
    let _ = std::fs::remove_file(&part);
    let prepatch = prepatch_dex_big_strings(&raw, &part);
    let dex_input = prepatch.as_ref().map(|(p, _)| p.as_path()).unwrap_or(&raw);
    dex2jar(java, d2j_cp, dex_input, &part)?;
    let mut product = part.clone();
    let bridge = paths.shims.join("native-bridge.jar");
    if bridge.exists() {
        if let Some(work) = repair(java, d2j_cp, &bridge, &raw, &part) {
            product = work;
        }
    }
    if let Some((_, sidecar)) = prepatch.as_ref() {
        if let Some(restored) = restore_big_strings(java, d2j_cp, &bridge, &product, sidecar) {
            product = restored;
        }
    }
    merge_assets(&raw, &product);
    let _ = std::fs::remove_file(&target);
    if std::fs::rename(&product, &target).is_err() {
        // 跨设备 rename 失败时退化为复制
        std::fs::copy(&product, &target).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&product);
    }
    if product != part { let _ = std::fs::remove_file(&part); }
    log::info!("[JarManager] {} 转换完成", &spec.key[..spec.key.len().min(8)]);
    Ok(target)
}

/// 收集订阅里引用的所有 jar spec（全局 spider + 各站点 jar，去重），
/// 返回 SpiderHost --serve 需要的分号分隔绝对路径。
pub fn prepare_jar_list(
    specs_raw: &[String],
    java: &Path,
    paths: &Paths,
) -> Result<String, String> {
    let mut seen = std::collections::HashSet::new();
    let mut specs: Vec<JarSpec> = Vec::new();
    for raw in specs_raw {
        if let Some(spec) = parse_spec(raw) {
            if seen.insert(spec.key.clone()) { specs.push(spec); }
        }
    }
    if specs.is_empty() {
        log::info!("[JarManager] 订阅未声明任何 jar，走空列表");
        return Ok(String::new());
    }
    let d2j_cp = d2j_class_path(paths);
    let mut paths_out: Vec<String> = Vec::new();
    for spec in &specs {
        match prepare_one(spec, java, &d2j_cp, paths) {
            Ok(p) => paths_out.push(p.to_string_lossy().into_owned()),
            Err(e) => log::warn!("[JarManager] {} 准备失败: {e}", &spec.key[..spec.key.len().min(8)]),
        }
    }
    log::info!("[JarManager] JAR 就绪 {}/{}", paths_out.len(), specs.len());
    Ok(paths_out.join(";"))
}

/// 转换一批"本地已下载"的原始 jar（Tauri spider_runtime.rs 的 ensure_jar 已下载
/// 到 app_data/spider/jars/），返回可供 SpiderHost --serve 使用的 class jar 路径。
/// key 用文件名（去掉 .jar），缓存到 converted/。
pub fn prepare_local_jars(local_paths: &[String], java: &Path, paths: &Paths) -> Vec<String> {
    let d2j_cp = d2j_class_path(paths);
    let mut out = Vec::new();
    for p in local_paths {
        let raw = PathBuf::from(p);
        if !raw.exists() { continue; }
        let key = raw.file_stem().map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty()).unwrap_or_else(|| md5_hex(p.as_bytes()));
        let spec = JarSpec { url: String::new(), key: key.clone() };
        // 复用 prepare_one 的转换链，但跳过下载（raw 已存在且有效）。
        match convert_existing(&spec, &raw, java, &d2j_cp, paths) {
            Ok(p) => out.push(p.to_string_lossy().into_owned()),
            Err(e) => log::warn!("[JarManager] {} 转换失败: {e}", &key[..key.len().min(8)]),
        }
    }
    out
}

/// 与 prepare_one 相同的转换链，但不下载（调用方保证 raw 已存在）。
fn convert_existing(spec: &JarSpec, raw: &Path, java: &Path, d2j_cp: &str, paths: &Paths) -> Result<PathBuf, String> {
    if !looks_like_spider_jar(raw) {
        return Err("不是有效蜘蛛 JAR".into());
    }
    let names = zip_names(raw);
    if !names.iter().any(|n| n.to_lowercase().ends_with(".dex")) {
        return Ok(raw.to_path_buf());
    }
    let target = paths.converted.join(format!("{}.v{}.jar", spec.key, CONVERTED_REV));
    let needs_assets = names.iter().any(|n| {
        let l = n.to_lowercase();
        l.ends_with(".so") || l.ends_with(".guard") || (l.starts_with("assets/") && l.ends_with(".bin"))
    });
    if target.exists() && std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0) > 1024 {
        let ok = !needs_assets || zip_names(&target).iter().any(|n| n.starts_with("assets/"));
        if ok { return Ok(target); }
        let _ = std::fs::remove_file(&target);
    }
    log::info!("[JarManager] {} 开始 dex2jar 转换…", &spec.key[..spec.key.len().min(8)]);
    let part = paths.converted.join(format!("{}.part.jar", spec.key));
    let _ = std::fs::remove_file(&part);
    let prepatch = prepatch_dex_big_strings(raw, &part);
    let dex_input = prepatch.as_ref().map(|(p, _)| p.as_path()).unwrap_or(raw);
    dex2jar(java, d2j_cp, dex_input, &part)?;
    let mut product = part.clone();
    let bridge = paths.shims.join("native-bridge.jar");
    if bridge.exists() {
        if let Some(work) = repair(java, d2j_cp, &bridge, raw, &part) { product = work; }
    }
    if let Some((_, sidecar)) = prepatch.as_ref() {
        if let Some(restored) = restore_big_strings(java, d2j_cp, &bridge, &product, sidecar) {
            product = restored;
        }
    }
    merge_assets(raw, &product);
    let _ = std::fs::remove_file(&target);
    if std::fs::rename(&product, &target).is_err() {
        std::fs::copy(&product, &target).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&product);
    }
    if product != part { let _ = std::fs::remove_file(&part); }
    Ok(target)
}

/// 该 shim 是否存在（供 desktop.rs 检查资源完整性）。
pub fn shim_exists(paths: &Paths, name: &str) -> bool {
    SHIM_JARS.contains(&name) && paths.shims.join(name).exists()
}
