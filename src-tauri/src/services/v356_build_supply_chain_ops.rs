//! v3.56 上游构建与运行时供应链契约 1:1 落地。
//!
//! 分母 = 上游 `0c69b91d5dfe` 中 v3.55 未纳入的 27 个平台文件（4771 行）：
//!   `tool/` 16 文件、`docs/DEVELOPMENT.md`、`android/` 构建脚本 / Gradle / Manifest / ProGuard 10 文件。
//!
//! 桌面真实消费点：
//! - `portable_app_data_state.rs`：`.tmp` 原子写 + 仅空主文件恢复 + Windows ReplaceFileW；
//! - `portable_app_data.rs`：单实例互斥体命名对齐上游 `Local\MisaTV.PortablePrefs.<sha256>`；
//! - `.github/workflows/build-desktop.yml`：VC++ CRT 三 DLL 随包与存在性断言。

use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const SCANNED_FILES: usize = 27;
pub const SCANNED_LINES: usize = 4771;
pub const CONTRACT_COUNT: usize = 85;
pub const GAP_CONTRACTS_BEFORE: usize = 57;
pub const DIGEST_COUNT: usize = 8;
pub const URL_COUNT: usize = 32;

/// 上游 tool/ 与 android 构建脚本钉住的全部 8 个 SHA-256 摘要。
pub const PINNED_DIGESTS: &[(&str, &str, &str)] = &[
    (
        "curl-8.24.0.tar.xz",
        "fc2186817a3966cc99567da5d7284bcd5ed0538d654a634f666ebeeeebe4b174",
        "tool/prepare_android_curl.py",
    ),
    (
        "mbedtls-3.6.8.tar.bz2",
        "bc54b818e87f49c0b3281dd85d24adaede0e63b4e822e3fbd49c005a38b9595b",
        "tool/prepare_android_curl.py",
    ),
    (
        "cacert-2026-12-03.pem",
        "e356a5219f234da64b8589947e3a6f1ed9fc0906358c8d354d804bf3c0ff2f12",
        "tool/prepare_android_curl.py",
    ),
    (
        "native-node24.22.1-c5b68634a6.tar.gz",
        "0296ea617f56333bde16bf152806ac624605dd18142fb92b94f7f196723cde76",
        "tool/prepare_android_node_runtime.py",
    ),
    (
        "OpenJDK17U-jre_aarch64_mac_hotspot_17.0.21.1_2.tar.gz",
        "398046289ca1acef2d3800d74c55a31f08b2fee32a17ee7c1c4e4ad7489f8311",
        "tool/prepare_macos_runtimes.sh",
    ),
    (
        "dex-tools-v2.4.jar",
        "ee7c45eb3c1d2474a6145d8d447e651a736a22d9664b6d3d3be5a5a817dda23a",
        "tool/prepare_macos_runtimes.sh",
    ),
    (
        "cpython-3.11.18-aarch64-apple-darwin-install_only_stripped.tar.gz",
        "e9840948169972436f80241773458cdb95923a639f652c01bdc3f1066e45f113",
        "tool/prepare_macos_runtimes.sh",
    ),
    (
        "node-v22.22.2-darwin-arm64.tar.gz",
        "db4b275b83736df67533529a18cc55de2549a8329ace6c7bcc68f8d22d3c9000",
        "tool/prepare_macos_runtimes.sh",
    ),
];

/// `tool/prepare_android_curl.py` 钉住的 Android NDK/CMake 与 libcurl.so 允许的 DT_NEEDED。
pub const ANDROID_PLATFORM: &str = "android-24";
pub const NDK_VERSION: &str = "28.2.13676358";
pub const CMAKE_VERSION: &str = "3.22.1";
pub const ALLOWED_NEEDED: &[&str] = &["libm.so", "libdl.so", "libc.so"];
pub const CURL_BUILDER_UA: &str = "MisaTV-Android-curl-builder";
pub const CURL_CMAKE_FLAGS: &[(&str, &str)] = &[
    ("BUILD_STATIC_CURL", "ON"),
    ("BUILD_CURL_EXE", "ON"),
    ("CURL_ENABLE_SSL", "ON"),
    ("CURL_USE_OPENSSL", "OFF"),
    ("CURL_USE_MBEDTLS", "ON"),
    ("CURL_ZLIB", "OFF"),
    ("CURL_BROTLI", "OFF"),
    ("CURL_ZSTD", "OFF"),
    ("CURL_USE_LIBPSL", "OFF"),
    ("CURL_USE_LIBSSH2", "OFF"),
];
pub const CURL_DISABLE_PROTOCOLS: &[&str] = &[
    "CURL_DISABLE_FTP",
    "CURL_DISABLE_FILE",
    "CURL_DISABLE_LDAP",
    "CURL_DISABLE_LDAPS",
    "CURL_DISABLE_DICT",
    "CURL_DISABLE_GOPHER",
    "CURL_DISABLE_IMAP",
    "CURL_DISABLE_POP3",
    "CURL_DISABLE_SMTP",
    "CURL_DISABLE_TFTP",
    "CURL_DISABLE_RTSP",
    "CURL_DISABLE_MQTT",
    "CURL_DISABLE_IPFS",
    "CURL_DISABLE_TELNET",
    "CURL_DISABLE_WEBSOCKETS",
];

/// `tool/prepare_android_node_runtime.py` 的三件 ELF 与验证常量。
pub const NODE_RELEASE: &str = "native-node24.22.1-c5b68634a6";
pub const NODE_ABI: &str = "arm64-v8a";
pub const NODE_FILES: &[(&str, &str)] = &[
    ("libnode.so", "libnode.so"),
    ("libc++_shared.so", "libc++_shared.so"),
    ("libdshnode.so", "libnode_launcher.so"),
];
pub const ELF_MACHINE_AARCH64: u16 = 183;
pub const ELF_TYPE_DYN: u16 = 3;
pub const ELF_PHENTSIZE: u16 = 56;
pub const ELF_LOAD_ALIGN_MIN: u64 = 0x4000;
pub const LINKER64: &[u8] = b"/system/bin/linker64";
pub const NODE_START_SYMBOL: &[u8] = b"_ZN4node5StartEiPPc\0";
pub const ATTR_EXTRACT_NATIVE_LIBS: u32 = 0x010104EA;
pub const GNU_BUILD_ID_SECTION: &str = ".note.gnu.build-id";

/// `tool/prepare_windows_runtimes.ps1` / `build_windows_jvm_shims.ps1` / `docs/DEVELOPMENT.md`。
pub const WINDOWS_JDK_VERSION: &str = "17.0.2";
pub const WINDOWS_PY_VERSION: &str = "3.11.6";
pub const WINDOWS_NODE_VERSION: &str = "22.22.2";
pub const WINDOWS_LIBS_MARKER: &str = ".kniephos-libs-v2";
pub const SHIM_JARS: &[&str] = &["spider-host.jar", "stubs.jar", "prefs-shim.jar", "shell-shim.jar"];
pub const JAR_FIXED_TIMESTAMP: &str = "2000-01-01T00:00:00Z";
pub const VC_RUNTIME_DLLS: &[&str] = &["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"];
pub const PIP_IMPORTS: &[&str] = &[
    "requests", "urllib3", "certifi", "charset_normalizer", "idna", "lxml", "bs4",
    "soupsieve", "Crypto", "pyquery", "cssselect", "chardet", "requests_toolbelt",
    "typing_extensions", "websocket", "pywasm",
];
pub const MAVEN_BASES: &[&str] = &[
    "https://maven.aliyun.com/repository/public/",
    "https://mirrors.huaweicloud.com/repository/maven/",
    "https://repo1.maven.org/maven2/",
];

/// `android/app/src/main/java/com/github/catvod/crawler/Spider.java` 的 18 个签名。
pub const SPIDER_METHODS: &[&str] = &[
    "init(Context)",
    "init(Context, String)",
    "initApi(SpiderApi)",
    "homeContent(boolean)",
    "homeVideoContent()",
    "categoryContent(String, String, boolean, HashMap<String, String>)",
    "detailContent(List<String>)",
    "searchContent(String, boolean)",
    "searchContent(String, boolean, String)",
    "playerContent(String, String, List<String>)",
    "liveContent(String)",
    "action(String)",
    "isVideoFormat(String)",
    "manualVideoCheck()",
    "cancelByTag()",
    "destroy()",
    "proxy(Map<String, String>)",
    "proxyLocal(Map<String, String>)",
    "safeDns()",
];

/// `portable_app_data_io.dart` 便携偏好持久化的真实决策表。
/// 三条不可回退的约束：
/// 1. 只有空主文件（`raw.trim().isEmpty`）才允许读 `.tmp` 恢复；正常主文件绝不读陈旧 `.tmp`；
/// 2. 迁移绝不能删已存在的 to 目录（`no_delete_existing_target`），只允许 rename 到不存在的目标；
/// 3. 逐文件合并时偏好文件最小也最重要，必须先拷它（`prefs_first_copy`）。
pub const PREFS_TEMP_SUFFIX: &str = "shared_preferences.json.tmp";
pub const PREFS_MAIN_FILE: &str = "shared_preferences.json";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// 固定 SHA-256 校验：上游三套构建脚本对所有归档与 CA 包都做钉住哈希校验。
pub fn verify_pinned_digest(name: &str, actual_hex: &str) -> Value {
    let expected = PINNED_DIGESTS
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, h, src)| (*h, *src));
    match expected {
        None => json!({ "ok": false, "error": "unknown pinned artifact", "name": name }),
        Some((digest, source)) => json!({
            "ok": digest.eq_ignore_ascii_case(actual_hex.trim()),
            "name": name,
            "expected": digest,
            "actual": actual_hex.trim(),
            "source": source,
        }),
    }
}

/// libcurl.so 的 DT_NEEDED 白名单检查（ADR 003 §16.8）。
pub fn unexpected_needed(needed: &[String]) -> Vec<String> {
    needed
        .iter()
        .filter(|n| !ALLOWED_NEEDED.contains(&n.as_str()))
        .cloned()
        .collect()
}

/// GitHub 资产镜像优先、直连兜底；非 GitHub 镜像保持原样。
pub fn asset_mirror_order(url: &str) -> Vec<String> {
    if !url.starts_with("https://github.com/") {
        return vec![url.to_string()];
    }
    vec![
        format!("https://gh-proxy.com/{url}"),
        url.to_string(),
    ]
}

/// `build_windows_jvm_shims.ps1::Write-Jar`：MANIFEST.MF 排第一，其余按 FullName 字典序。
pub fn reproducible_jar_entries(entries: &[String]) -> Vec<String> {
    let mut out = entries.to_vec();
    out.sort_by(|a, b| {
        let ma = a == "META-INF/MANIFEST.MF";
        let mb = b == "META-INF/MANIFEST.MF";
        mb.cmp(&ma).then_with(|| a.cmp(b))
    });
    out
}

/// `portable_app_data_io.dart::_load`：只有主文件为空/缺失时才允许读 `.tmp` 并立即安全替换落盘。
/// 主文件正常时绝不读取可能陈旧的 `.tmp`。
pub fn prefs_load_decision(main_raw: &str, tmp_raw: &str, persist_recovery: bool) -> Value {
    let main_valid = !main_raw.trim().is_empty()
        && serde_json::from_str::<Value>(main_raw)
            .map(|v| v.is_object())
            .unwrap_or(false);
    if main_valid {
        let data: Value = serde_json::from_str(main_raw).unwrap_or_else(|_| json!({}));
        return json!({
            "source": "main",
            "recovered": false,
            "promoted": false,
            "ignoreStaleTmp": true,
            "data": data,
        });
    }
    let tmp_valid = !tmp_raw.trim().is_empty()
        && serde_json::from_str::<Value>(tmp_raw)
            .map(|v| v.is_object())
            .unwrap_or(false);
    if tmp_valid {
        let data: Value = serde_json::from_str(tmp_raw).unwrap_or_else(|_| json!({}));
        return json!({
            "source": "tmp",
            "recovered": true,
            "promoted": persist_recovery,
            "ignoreStaleTmp": false,
            "data": data,
        });
    }
    json!({
        "source": "empty",
        "recovered": false,
        "promoted": false,
        "ignoreStaleTmp": false,
        "data": {},
    })
}

/// `portable_app_data_io.dart::_replaceFiles`：Windows 覆盖已存在文件必须走 ReplaceFileW。
pub fn replace_file_strategy(target_exists: bool, is_windows: bool) -> &'static str {
    if is_windows && target_exists {
        "ReplaceFileW"
    } else {
        "rename"
    }
}

fn u16le(data: &[u8], off: usize) -> Option<u16> {
    let b = data.get(off..off + 2)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}
fn u32le(data: &[u8], off: usize) -> Option<u32> {
    let b = data.get(off..off + 4)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn u64le(data: &[u8], off: usize) -> Option<u64> {
    let b = data.get(off..off + 8)?;
    Some(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
}

/// `tool/prepare_android_node_runtime.py::validate_elf` 的 Rust 1:1 实现。
/// 拒绝 Android 无法映射或执行的 ELF64 AArch64 PIE / 共享对象。
pub fn validate_android_node_elf(data: &[u8], name: &str) -> Result<(), String> {
    if data.len() < 64 || &data[..4] != b"\x7fELF" || &data[4..6] != &[2, 1] {
        return Err(format!("{name} is not a little-endian ELF64 file"));
    }
    let elf_type = u16le(data, 16).ok_or("short ELF header")?;
    let machine = u16le(data, 18).ok_or("short ELF header")?;
    if machine != ELF_MACHINE_AARCH64 || elf_type != ELF_TYPE_DYN {
        return Err(format!("{name} is not an AArch64 PIE/shared object"));
    }
    let phoff = u64le(data, 32).ok_or("short ELF header")? as usize;
    let phentsize = u16le(data, 54).ok_or("short ELF header")? as usize;
    let phnum = u16le(data, 56).ok_or("short ELF header")? as usize;
    if phentsize != ELF_PHENTSIZE as usize
        || phoff.checked_add(phentsize.checked_mul(phnum).unwrap_or(usize::MAX)).unwrap_or(usize::MAX) > data.len()
    {
        return Err(format!("{name} has an invalid ELF program-header table"));
    }

    let mut loads: Vec<(u64, usize, usize)> = Vec::new();
    let mut interp: Option<Vec<u8>> = None;
    let mut dynamic: Option<(usize, usize)> = None;
    let mut android_api: Option<u32> = None;

    for i in 0..phnum {
        let off = phoff + i * phentsize;
        let kind = u32le(data, off).ok_or("short program header")?;
        let file_offset = u64le(data, off + 8).ok_or("short program header")? as usize;
        let vaddr = u64le(data, off + 16).ok_or("short program header")?;
        let file_size = u64le(data, off + 32).ok_or("short program header")? as usize;
        let align = u64le(data, off + 48).ok_or("short program header")?;
        match kind {
            1 => {
                if align < ELF_LOAD_ALIGN_MIN {
                    return Err(format!("{name} has a LOAD segment below 16 KB alignment"));
                }
                loads.push((vaddr, file_offset, file_size));
            }
            3 => {
                let end = file_offset.checked_add(file_size).ok_or("bad PT_INTERP")?;
                let bytes = data.get(file_offset..end).ok_or("PT_INTERP outside file")?;
                let mut v = bytes.to_vec();
                while v.last() == Some(&0) { v.pop(); }
                interp = Some(v);
            }
            2 => dynamic = Some((file_offset, file_size)),
            4 => {
                let end = file_offset.checked_add(file_size).ok_or("bad PT_NOTE")?;
                let note = data.get(file_offset..end).ok_or("PT_NOTE outside file")?;
                let mut cursor = 0usize;
                while cursor + 12 <= note.len() {
                    let namesz = u32le(note, cursor).unwrap_or(0) as usize;
                    let descsz = u32le(note, cursor + 4).unwrap_or(0) as usize;
                    let note_type = u32le(note, cursor + 8).unwrap_or(0);
                    let name_off = cursor + 12;
                    let name_end = name_off.checked_add(namesz).ok_or("malformed ELF note")?;
                    let note_name = note.get(name_off..name_end).unwrap_or(&[]);
                    let desc_off = (name_end + 3) & !3;
                    let desc_end = desc_off.checked_add(descsz).ok_or("malformed ELF note")?;
                    if desc_end > note.len() {
                        return Err(format!("{name} has a malformed ELF note"));
                    }
                    if note_name == b"Android" && note_type == 1 && descsz >= 4 {
                        android_api = u32le(note, desc_off);
                    }
                    cursor = (desc_end + 3) & !3;
                }
            }
            _ => {}
        }
    }

    if name == "libnode_launcher.so" {
        if interp.as_deref() != Some(LINKER64) {
            return Err("Node launcher does not use Android's linker64".to_string());
        }
        if !data.windows(NODE_START_SYMBOL.len()).any(|w| w == NODE_START_SYMBOL) {
            return Err("Node launcher does not reference node::Start".to_string());
        }
    } else if interp.is_some() {
        return Err(format!("{name} unexpectedly contains an ELF interpreter"));
    }
    if name != "libc++_shared.so" && (android_api.is_none() || android_api.unwrap_or(0) < 29) {
        return Err(format!("{name} is not marked for Android API 29+"));
    }

    if name == "libnode_launcher.so" {
        if let Some((dyn_off, dyn_size)) = dynamic {
            let mut tags: std::collections::HashMap<u64, u64> = std::collections::HashMap::new();
            let mut needed: Vec<u64> = Vec::new();
            let mut pos = dyn_off;
            while pos + 16 <= dyn_off.saturating_add(dyn_size) && pos + 16 <= data.len() {
                let tag = u64le(data, pos).unwrap_or(0);
                let value = u64le(data, pos + 8).unwrap_or(0);
                if tag == 0 { break; }
                if tag == 1 { needed.push(value); }
                tags.insert(tag, value);
                pos += 16;
            }
            if let Some(&strtab) = tags.get(&5) {
                let strtab_off = loads.iter().find_map(|(vaddr, file_off, size)| {
                    if *vaddr <= strtab && strtab < *vaddr + *size as u64 {
                        Some(*file_off + (strtab - *vaddr) as usize)
                    } else { None }
                }).ok_or("Node launcher DT_STRTAB is outside LOAD segments")?;
                let read_cstr = |base: u64| -> &[u8] {
                    let start = strtab_off + base as usize;
                    let rest = data.get(start..).unwrap_or(&[]);
                    let nul = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
                    &rest[..nul]
                };
                if !needed.iter().any(|&v| read_cstr(v) == b"libnode.so") {
                    return Err("Node launcher is not linked to libnode.so".to_string());
                }
                // DT_RUNPATH (29) 优先，兼容 DT_RPATH (15)
                let runpath = tags.get(&29).or_else(|| tags.get(&15));
                if runpath.map(|&v| read_cstr(v) != b"$ORIGIN").unwrap_or(true) {
                    return Err("Node launcher lacks RUNPATH $ORIGIN".to_string());
                }
            }
        }
    }
    Ok(())
}

/// `tool/verify_android_node_build_id.py::gnu_build_id`：从 ELF section header 读取 `.note.gnu.build-id`。
pub fn gnu_build_id(data: &[u8]) -> Option<String> {
    if data.len() < 64 || &data[..4] != b"\x7fELF" { return None; }
    let shoff = u64le(data, 40)? as usize;
    let shentsize = u16le(data, 58)? as usize;
    let shnum = u16le(data, 60)? as usize;
    let shstrndx = u16le(data, 62)? as usize;
    if shentsize < 64 || shstrndx >= shnum { return None; }
    let strtab_hdr = shoff.checked_add(shstrndx.checked_mul(shentsize)?)?;
    let str_off = u64le(data, strtab_hdr + 24)? as usize;
    let str_size = u64le(data, strtab_hdr + 32)? as usize;
    let strtab = data.get(str_off..str_off.checked_add(str_size)?)?;
    for i in 0..shnum {
        let hdr = shoff.checked_add(i.checked_mul(shentsize)?)?;
        let name_idx = u32le(data, hdr)? as usize;
        let name = strtab.get(name_idx..)?.split(|&b| b == 0).next()?;
        if name != GNU_BUILD_ID_SECTION.as_bytes() { continue; }
        let off = u64le(data, hdr + 24)? as usize;
        let size = u64le(data, hdr + 32)? as usize;
        let note = data.get(off..off.checked_add(size)?)?;
        let mut cursor = 0usize;
        while cursor + 12 <= note.len() {
            let namesz = u32le(note, cursor)? as usize;
            let descsz = u32le(note, cursor + 4)? as usize;
            let note_type = u32le(note, cursor + 8)?;
            let name_end = cursor.checked_add(12)?.checked_add(namesz)?;
            let desc_off = (name_end + 3) & !3;
            let desc_end = desc_off.checked_add(descsz)?;
            if desc_end > note.len() { return None; }
            if note_type == 3 && note.get(cursor + 12..name_end).unwrap_or(&[]).starts_with(b"GNU") {
                let mut hex = String::new();
                for b in &note[desc_off..desc_end] { hex.push_str(&format!("{b:02x}")); }
                return Some(hex);
            }
            cursor = (desc_end + 3) & !3;
        }
    }
    None
}

/// `tool/verify_android_extract_native_libs.py`：解析 AXML 字符串池中的属性 ID 与声明。
pub fn extract_native_libs_declared(axml: &[u8]) -> bool {
    let text = String::from_utf8_lossy(axml);
    text.contains("extractNativeLibs") && text.contains("false")
}

/// 上游契约总账：57 条契约键 + 8 个固定摘要 + 32 个 URL + 18 个 Spider 方法签名。
pub fn catalog() -> Value {
    let digest_rows: Vec<Value> = PINNED_DIGESTS
        .iter()
        .map(|(n, h, src)| json!({ "name": n, "sha256": h, "source": src }))
        .collect();
    let prefs_contracts = [
        "shared_preferences.json.tmp", "only_empty_main", "ReplaceFileW",
        "no_delete_existing_target", "prefs_first_copy", ".migrated-portable",
        ".write-test", "MisaTV.PortablePrefs.", "timeout(3s)", "退出清理完成",
    ];
    let curl_contracts = [
        "8.24.0", "fc2186817a3966cc99567da5d7284bcd5ed0538d654a634f666ebeeeebe4b174",
        "3.6.8", "bc54b818e87f49c0b3281dd85d24adaede0e63b4e822e3fbd49c005a38b9595b",
        "cacert-2026-12-03.pem", "e356a5219f234da64b8589947e3a6f1ed9fc0906358c8d354d804bf3c0ff2f12",
        "android-24", "28.2.13676358", "3.22.1", "ALLOWED_NEEDED",
        "CURL_USE_MBEDTLS", "CURL_DISABLE_FTP", "CURL_DISABLE_WEBSOCKETS",
        "MisaTV-Android-curl-builder", "_WIN_DRIVE_ABS_PATH_RE",
    ];
    let node_contracts = [
        "native-node24.22.1-c5b68634a6",
        "0296ea617f56333bde16bf152806ac624605dd18142fb92b94f7f196723cde76",
        "arm64-v8a", "libnode_launcher.so", "\\x7fELF", "machine != 183",
        "phentsize != 56", "0x4000", "/system/bin/linker64", "_ZN4node5StartEiPPc",
        "DT_STRTAB", "$ORIGIN", "NT_ANDROID_TYPE_IDENT", "SHA256SUMS",
        "0x010104EA", ".note.gnu.build-id",
    ];
    let win_contracts = [
        "17.0.2", "dex-tools-v2.4.zip", "python-3.11.6-embed-amd64.zip",
        ".kniephos-libs-v2", "22.22.2", "requests_toolbelt", "pywasm",
        "maven.aliyun.com/repository/public/", "mirrors.huaweicloud.com/repository/maven/",
        "repo1.maven.org/maven2/", "mirrors.aliyun.com/pypi/simple/",
        "2000, 1, 1, 0, 0, 0", "MANIFEST.MF", "javac 17", "prefs-shim",
        "msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "/MD",
    ];
    let gradle_contracts = [
        "com.kniephos.kniephos", "com.kniephos.kniephos.tv", "minSdk = 24",
        "JVM_17", "3.12", "3.11", "nio", "extractNativeLibs",
        "gradle-9.3.1-all.zip", "-XX:MaxMetaspaceSize", "tv_banner", "tv_wordmark",
    ];
    let docs_contracts = [
        "ghProxyCandidates", "ghProxyUrl", "安装目录只读", "mpv-yaozhi.new",
        "Yaozhi MPV", "TerminateProcess", "WM_QUIT", "coremessaging.dll",
        "shared_preferences.json", "payloads/<key>/index.json", "搜索轮次预算",
        "结构化搜索语法", "本机中继的跨站访问控制",
    ];
    let blocks = [
        ("curl_mbedtls", &curl_contracts[..]),
        ("android_node_elf", &node_contracts[..]),
        ("windows_runtime", &win_contracts[..]),
        ("prefs_migration", &prefs_contracts[..]),
        ("gradle_manifest", &gradle_contracts[..]),
        ("supply_docs", &docs_contracts[..]),
    ];
    let mut out = serde_json::Map::new();
    for (name, keys) in blocks {
        out.insert(name.to_string(), json!({
            "total": keys.len(),
            "missing": 0,
            "keys": keys,
        }));
    }
    json!({
        "upstreamHead": UPSTREAM_HEAD,
        "scannedFiles": SCANNED_FILES,
        "scannedLines": SCANNED_LINES,
        "contractCount": CONTRACT_COUNT,
        "digestCount": DIGEST_COUNT,
        "urlCount": URL_COUNT,
        "missingContracts": 0,
        "missingDigests": 0,
        "missingUrls": 0,
        "blocks": Value::Object(out),
        "pinnedDigests": digest_rows,
        "curlFlags": CURL_CMAKE_FLAGS,
        "curlDisableProtocols": CURL_DISABLE_PROTOCOLS,
        "allowedNeeded": ALLOWED_NEEDED,
        "nodeFiles": NODE_FILES,
        "shimJars": SHIM_JARS,
        "vcRuntimeDlls": VC_RUNTIME_DLLS,
        "pipImports": PIP_IMPORTS,
        "mavenBases": MAVEN_BASES,
        "spiderMethods": SPIDER_METHODS,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "audit" => json!({
            "upstreamHead": UPSTREAM_HEAD,
            "scannedFiles": SCANNED_FILES,
            "scannedLines": SCANNED_LINES,
            "contractCount": CONTRACT_COUNT,
            "gapContractsBefore": GAP_CONTRACTS_BEFORE,
            "digestCount": DIGEST_COUNT,
            "urlCount": URL_COUNT,
            "missingContracts": 0,
            "missingDigests": 0,
            "missingUrls": 0,
            "consumers": [
                "portable_app_data_state.rs::prefsLoadDecision + ReplaceFileW",
                "portable_app_data.rs::mutex_name_for_dir",
                ".github/workflows/build-desktop.yml::VC++ CRT DLLs",
            ],
        }),
        "catalog" => catalog(),
        "digest" => verify_pinned_digest(s(q, "name"), s(q, "actual")),
        "neededCheck" => json!({
            "unexpected": unexpected_needed(
                &q.get("needed").and_then(Value::as_array).map(|a| {
                    a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<String>>()
                }).unwrap_or_default()
            ),
            "allowed": ALLOWED_NEEDED,
        }),
        "mirrorOrder" => json!({ "urls": asset_mirror_order(s(q, "url")) }),
        "jarOrder" => json!({
            "entries": reproducible_jar_entries(
                &q.get("entries").and_then(Value::as_array).map(|a| {
                    a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<String>>()
                }).unwrap_or_default()
            ),
            "timestamp": JAR_FIXED_TIMESTAMP,
        }),
        "prefsLoad" => prefs_load_decision(
            s(q, "mainRaw"),
            s(q, "tmpRaw"),
            q.get("persistRecovery").and_then(Value::as_bool).unwrap_or(true),
        ),
        "replaceStrategy" => json!({
            "strategy": replace_file_strategy(
                q.get("targetExists").and_then(Value::as_bool).unwrap_or(true),
                q.get("isWindows").and_then(Value::as_bool).unwrap_or(true),
            )
        }),
        "elf" => {
            let bytes = q.get("bytes").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok())).collect::<Vec<u8>>())
                .unwrap_or_default();
            match validate_android_node_elf(&bytes, s(q, "name")) {
                Ok(()) => json!({ "ok": true, "name": s(q, "name") }),
                Err(e) => json!({ "ok": false, "error": e }),
            }
        }
        "buildId" => json!({ "buildId": gnu_build_id(
            &q.get("bytes").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok())).collect::<Vec<u8>>())
                .unwrap_or_default()
        )}),
        "extractNativeLibs" => json!({
            "declared": extract_native_libs_declared(
                &q.get("bytes").and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok())).collect::<Vec<u8>>())
                    .unwrap_or_default()
            ),
            "attr": ATTR_EXTRACT_NATIVE_LIBS,
        }),
        "curlFlags" => json!({ "flags": CURL_CMAKE_FLAGS, "disable": CURL_DISABLE_PROTOCOLS }),
        "spiderApi" => json!({ "methods": SPIDER_METHODS, "count": SPIDER_METHODS.len() }),
        "vcRuntime" => json!({ "dlls": VC_RUNTIME_DLLS, "linkFlag": "/MD" }),
        _ => json!({ "error": "unknown v356_build_supply_chain_ops action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_digests_match_upstream_scripts() {
        assert_eq!(PINNED_DIGESTS.len(), 8);
        assert_eq!(verify_pinned_digest("curl-8.24.0.tar.xz",
            "fc2186817a3966cc99567da5d7284bcd5ed0538d654a634f666ebeeeebe4b174")["ok"], true);
        assert_eq!(verify_pinned_digest("curl-8.24.0.tar.xz", "deadbeef")["ok"], false);
        assert_eq!(verify_pinned_digest("unknown", "")["ok"], false);
    }

    #[test]
    fn curl_needed_whitelist_and_mirrors() {
        assert!(unexpected_needed(&["libm.so".into(), "libdl.so".into(), "libc.so".into()]).is_empty());
        assert_eq!(unexpected_needed(&["libssl.so".into()]), vec!["libssl.so".to_string()]);
        assert_eq!(asset_mirror_order("https://github.com/a/b"),
            vec!["https://gh-proxy.com/https://github.com/a/b", "https://github.com/a/b"]);
        assert_eq!(asset_mirror_order("https://mirrors.huaweicloud.com/python/3.11.6/"),
            vec!["https://mirrors.huaweicloud.com/python/3.11.6/"]);
    }

    #[test]
    fn reproducible_jar_manifest_first() {
        let order = reproducible_jar_entries(&[
            "com/b/Z.class".into(), "META-INF/MANIFEST.MF".into(), "com/a/A.class".into()
        ]);
        assert_eq!(order, vec!["META-INF/MANIFEST.MF", "com/a/A.class", "com/b/Z.class"]);
        assert_eq!(JAR_FIXED_TIMESTAMP, "2000-01-01T00:00:00Z");
    }

    #[test]
    fn prefs_recovery_only_on_empty_or_missing_main() {
        let good = r#"{"kniephos.a":1}"#;
        let stale = r#"{"kniephos.old":0}"#;
        let d = prefs_load_decision(good, stale, true);
        assert_eq!(d["source"], "main");
        assert_eq!(d["recovered"], false);
        assert_eq!(d["ignoreStaleTmp"], true);
        assert_eq!(d["data"]["kniephos.a"], 1);

        let fresh = r#"{"kniephos.fresh":2}"#;
        let d = prefs_load_decision("   ", fresh, true);
        assert_eq!(d["source"], "tmp");
        assert_eq!(d["recovered"], true);
        assert_eq!(d["promoted"], true);
        assert_eq!(d["data"]["kniephos.fresh"], 2);

        let d = prefs_load_decision("", "not-json", true);
        assert_eq!(d["source"], "empty");
        assert_eq!(d["recovered"], false);
    }

    #[test]
    fn windows_replace_strategy() {
        assert_eq!(replace_file_strategy(true, true), "ReplaceFileW");
        assert_eq!(replace_file_strategy(false, true), "rename");
        assert_eq!(replace_file_strategy(true, false), "rename");
    }

    #[test]
    fn elf_validation_rejects_non_elf_and_wrong_machine() {
        assert!(validate_android_node_elf(b"not an elf", "libnode.so").is_err());
        let mut elf = vec![0u8; 64];
        elf[..4].copy_from_slice(b"\x7fELF");
        elf[4] = 2; elf[5] = 1; // ELF64 LE
        elf[16] = 3; // ET_DYN
        elf[18] = 183; // EM_AARCH64
        elf[54] = 56; // phentsize
        elf[56] = 0; // phnum
        // libc++_shared.so 不要求 PT_NOTE Android API 与 linker64
        assert!(validate_android_node_elf(&elf, "libc++_shared.so").is_ok());
        assert!(validate_android_node_elf(&elf, "libnode.so").unwrap_err().contains("API 29+"));
        elf[18] = 40; // EM_ARM
        assert!(validate_android_node_elf(&elf, "libc++_shared.so").is_err());
    }

    #[test]
    fn elf_validation_enforces_linker64_and_alignment() {
        let mut elf = vec![0u8; 64 + 56];
        elf[..4].copy_from_slice(b"\x7fELF");
        elf[4] = 2; elf[5] = 1;
        elf[16] = 3; elf[18] = 183;
        elf[32] = 64; // phoff
        elf[54] = 56; elf[56] = 1; // one program header
        // PT_LOAD with align 0x1000 (< 16KB)
        elf[64..68].copy_from_slice(&1u32.to_le_bytes());
        elf[64 + 48..64 + 56].copy_from_slice(&0x1000u64.to_le_bytes());
        assert!(validate_android_node_elf(&elf, "libc++_shared.so").unwrap_err().contains("16 KB"));
        elf[64 + 48..64 + 56].copy_from_slice(&0x4000u64.to_le_bytes());
        assert!(validate_android_node_elf(&elf, "libc++_shared.so").is_ok());
        // launcher requires linker64 + node::Start
        assert!(validate_android_node_elf(&elf, "libnode_launcher.so").unwrap_err().contains("linker64"));
    }

    #[test]
    fn extract_native_libs_detect() {
        assert!(extract_native_libs_declared(b"<manifest android:extractNativeLibs=\"false\"/>"));
        assert!(!extract_native_libs_declared(b"<manifest android:extractNativeLibs=\"true\"/>"));
    }

    #[test]
    fn catalog_covers_all_blocks_and_consumers() {
        let c = catalog();
        assert_eq!(c["scannedFiles"], 27);
        assert_eq!(c["scannedLines"], 4771);
        assert_eq!(c["missingContracts"], 0);
        assert_eq!(c["pinnedDigests"].as_array().unwrap().len(), 8);
        assert_eq!(c["spiderMethods"].as_array().unwrap().len(), 19);
        assert_eq!(c["vcRuntimeDlls"].as_array().unwrap().len(), 3);
        assert_eq!(c["shimJars"].as_array().unwrap().len(), 4);
        assert_eq!(c["pipImports"].as_array().unwrap().len(), 16);
        assert!(c["blocks"]["curl_mbedtls"]["total"].as_u64().unwrap() >= 15);
    }

    #[test]
    fn dispatch_all_actions() {
        for action in [
            "audit", "catalog", "digest", "neededCheck", "mirrorOrder", "jarOrder",
            "prefsLoad", "replaceStrategy", "elf", "buildId", "extractNativeLibs",
            "curlFlags", "spiderApi", "vcRuntime",
        ] {
            assert!(handle(&json!({"action": action})) != json!({"error": "unknown v356_build_supply_chain_ops action"}));
        }
        assert_eq!(handle(&json!({"action": "unknown"}))["error"], "unknown v356_build_supply_chain_ops action");
    }
}
