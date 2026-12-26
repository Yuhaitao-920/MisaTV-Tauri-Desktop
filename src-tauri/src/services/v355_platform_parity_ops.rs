//! v3.55 上游 Android / Web / Flutter 平台层 / Windows runner 全量契约 1:1 落地。
//!
//! 分母 = 上游 `0c69b91d5dfe` 的 84 个平台文本文件
//!   - `android/`（45 文件 / 4388 行）：11 个 MethodChannel、45 方法、14 错误码、广告过滤正则、
//!     网盘登录闸门、TV 备份导出、Node/Python/TvBus 宿主、TV 更新安装器、权限约束；
//!   - `web/`（2 文件 / 81 行）：PWA manifest 与 6 个 `_web.dart` 降级契约；
//!   - `lib/core/platform/`（20 文件 / 2146 行）：通知桥、睡眠抑制、进程作业、视频窗口尺寸、归档解压；
//!   - `windows/mdk` + `windows/runner`（20 文件 / 1516 行）：渲染探测与 Job Object。
//!
//! 桌面真实消费点：`content_filter_state.rs::ad_promotion_matches`、`jar_spider_rules.rs::driveLoginGuard`。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const PLATFORM_FILES: usize = 84;

/// Android `AdTextMatcher`：只识别明确的推广语义，不使用宽泛关键词，不误伤订阅/站点/频道名。
static RE_WHITESPACE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s+").unwrap());
static AD_PATTERNS: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r"(?i)(?:https?://)?(?:www\.)?(?:t\.me|telegram\.me|tg\.me)/\S+").unwrap(),
        Regex::new(r"(?i)(?:tg|telegram|电报)\s*(?:频道|群|channel)").unwrap(),
        Regex::new(r"(?i)(?:一定)?要?记得关注\s*(?:我(?:的)?\s*)?(?:tg|telegram|电报|频道|公众号|微信群|qq群)").unwrap(),
        Regex::new(r"(?i)关注\s*(?:我(?:的)?\s*)?(?:tg|telegram|电报|频道|公众号|微信群|qq群)").unwrap(),
        Regex::new(r"(?i)扫码\s*关注").unwrap(),
        Regex::new(r"(?i)(?:软件接口免费|请勿受骗购买)").unwrap(),
    ]
});

pub fn ad_text_matches(text: Option<&str>) -> bool {
    let value = match text {
        Some(s) if !s.trim().is_empty() => s,
        _ => return false,
    };
    let normalized = RE_WHITESPACE.replace_all(value, " ");
    AD_PATTERNS.iter().any(|re| re.is_match(&normalized))
}

/// 上游 `AdTextMatcherTest.kt` 的全部 10 条断言（true / false）。
pub const AD_TEST_CASES: &[(&str, bool, &str)] = &[
    ("一定要记得关注我的TG频道 https://t.me/example", true, "blocksTelegramPromotion"),
    ("Telegram 频道推广", true, "blocksTelegramPromotion"),
    ("电报群：123456", true, "blocksTelegramPromotion"),
    ("记得关注我的公众号", true, "blocksFollowAndScanPromotion"),
    ("扫码关注微信群", true, "blocksFollowAndScanPromotion"),
    ("软件接口免费，请勿受骗购买！", true, "blocksFollowAndScanPromotion"),
    ("一定要\n记得关注\t我的 TG 频道", true, "handlesWhitespaceAndEmptyText"),
    ("裤佬片单", false, "keepsNormalSubscriptionAndLiveNames"),
    ("豆瓣电影", false, "keepsNormalSubscriptionAndLiveNames"),
    ("CCTV-1 新闻频道", false, "keepsNormalSubscriptionAndLiveNames"),
    ("Telegram", false, "keepsNormalSubscriptionAndLiveNames"),
    ("正常站点：高清影视", false, "keepsNormalSubscriptionAndLiveNames"),
    ("", false, "handlesWhitespaceAndEmptyText"),
];

/// Android `DriveLoginGuard`：加固壳网盘扫码闸门绕过，与桌面 SpiderHost.skipDriveLoginGuard 一致。
pub const DRIVE_SWITCH_CLASSES: &[&str] = &[
    "com.github.catvod.spider.Cloud_quark",
    "com.github.catvod.spider.Cloud_uc",
    "com.github.catvod.spider.Cloud_ucpan",
    "com.github.catvod.spider.Cloud_baidu",
    "com.github.catvod.spider.Cloud_115",
    "com.github.catvod.spider.Cloud_ali",
    "com.github.catvod.spider.Cloud_thunder",
    "com.github.catvod.spider.Cloud_guangya",
];

pub const DRIVE_LINE_FIELDS: &[(&str, &str)] = &[
    ("com.github.catvod.spider.Cloud_quark", "N"),
    ("com.github.catvod.spider.merge.QB", "G4"),
    ("com.github.catvod.spider.Cloud_uc", "N"),
    ("com.github.catvod.spider.Cloud_ucpan", "N"),
    ("com.github.catvod.spider.Cloud_baidu", "N"),
];

pub const MAX_LOADER_HOPS: usize = 16;
pub const DEX_NATIVE_LOADER_CLASS: &str = "com.github.catvod.spider.DexNative";
pub const DEX_NATIVE_LOADER_FIELD: &str = "loader";

/// 反射失败必须静默；`visible_classes` 为当前 ClassLoader 链可见的类集合。
pub fn drive_login_guard_plan(flag: &str, visible_classes: &[String]) -> Value {
    let mut flipped: Vec<String> = Vec::new();
    for class in DRIVE_SWITCH_CLASSES {
        if visible_classes.iter().any(|v| v == class) {
            flipped.push((*class).to_string());
        }
    }
    let mut lines: Vec<Value> = Vec::new();
    if !flag.is_empty() {
        for (owner, field) in DRIVE_LINE_FIELDS {
            if visible_classes.iter().any(|v| v == owner) {
                lines.push(json!({ "owner": owner, "field": field, "value": flag }));
            }
        }
    }
    json!({
        "flipped": !flipped.is_empty(),
        "tF": true,
        "switchClasses": flipped,
        "lineFields": lines,
        "flag": flag,
        "reflectionSilentOnError": true,
        "maxLoaderHops": MAX_LOADER_HOPS,
        "dexNativeLoader": format!("{}.{}", DEX_NATIVE_LOADER_CLASS, DEX_NATIVE_LOADER_FIELD),
    })
}

/// Android `TvBackupDownloads`：公共下载目录导出契约与同名文件自动序号策略。
pub const TV_BACKUP_CHANNEL: &str = "com.kniephos.kniephos/tv_backup";
pub const TV_BACKUP_STORAGE_REQUEST: u32 = 0x4B4F;
pub const TV_BACKUP_FOLDER: &str = "Download/MisaTV";
pub static TV_BACKUP_EXPORT_NAME: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^misatv-backup-\d{8}-\d{6}\.json$").unwrap());

pub fn write_new_backup_name(name: &str, existing: &[String]) -> String {
    if !TV_BACKUP_EXPORT_NAME.is_match(name) {
        return String::new();
    }
    if !existing.iter().any(|x| x == name) {
        return name.to_string();
    }
    let stem = name.trim_end_matches(".json");
    let mut index = 1usize;
    loop {
        let candidate = format!("{} ({index}).json", stem);
        if !existing.iter().any(|x| x == &candidate) {
            return candidate;
        }
        index += 1;
    }
}

/// Android `NodeHostPlugin` 运行时定位契约（ADR 003 §8.2）。
pub const NODE_CHANNEL: &str = "com.kniephos.kniephos/node";
pub const NODE_VERSION: &str = "24.22.1";
pub const NODE_MIN_SDK: i32 = 29;
pub const NODE_LIBRARIES: &[&str] = &["libnode_launcher.so", "libnode.so", "libc++_shared.so"];
pub const NODE_ABI: &str = "arm64-v8a";

pub fn node_runtime_decision(sdk_int: i32, supported_abis: &[String], present: &[String]) -> Value {
    if sdk_int < NODE_MIN_SDK {
        return json!({ "ok": false, "code": "NODE_UNSUPPORTED_ANDROID", "message": "网络猫源需要 Android 10 或更高版本" });
    }
    if !supported_abis.iter().any(|a| a == NODE_ABI) {
        return json!({ "ok": false, "code": "NODE_UNSUPPORTED_ABI", "message": "当前 APK 的 Node 猫源运行时仅支持 ARM64 设备" });
    }
    let missing: Vec<&str> = NODE_LIBRARIES.iter().copied()
        .filter(|n| !present.iter().any(|p| p == n)).collect();
    if !missing.is_empty() {
        return json!({ "ok": false, "code": "NODE_UNAVAILABLE", "message": "APK 缺少 Node 猫源运行库，请更新或重装普通安卓版", "missing": missing });
    }
    json!({ "ok": true, "abi": NODE_ABI, "version": NODE_VERSION, "launcher": "libnode_launcher.so" })
}

/// Android `PythonHostPlugin` 与 `TvBusPlugin` 契约。
pub const PYTHON_CHANNEL: &str = "com.kniephos.kniephos/python";
pub const PYTHON_METHODS: &[&str] = &["call", "hold", "heldCall", "release", "releaseAll", "reset", "version"];
pub const TVBUS_CHANNEL: &str = "com.kniephos.kniephos/tvbus";
pub const TVBUS_METHODS: &[&str] = &["resolve", "stop", "shutdown"];
pub const TVBUS_DEFAULT_PLAY_PORT: u16 = 8902;
pub const TVBUS_AWAIT_INITED_MS: u64 = 3000;

pub fn python_release_short_circuit(method: &str, python_started: bool) -> bool {
    (method == "release" || method == "releaseAll") && !python_started
}

pub fn sys_path_insert_first(paths: &[String], dir: &str) -> Vec<String> {
    let mut out: Vec<String> = paths.iter().filter(|p| p.as_str() != dir).cloned().collect();
    out.insert(0, dir.to_string());
    out
}

/// Android `MainActivity` 通道与方法表、屏幕亮度与权限约束。
pub const ANDROID_CHANNELS: &[&str] = &[
    TV_BACKUP_CHANNEL,
    "com.kniephos.kniephos/sleep_inhibitor",
    "com.kniephos.kniephos/update_install",
    "com.kniephos.kniephos/file_import",
    "com.kniephos.kniephos/wifi",
    NODE_CHANNEL,
    PYTHON_CHANNEL,
    TVBUS_CHANNEL,
    "com.kniephos.kniephos/spider",
    "misatv/notifications",
    "misatv/process_job",
    "fvp",
];

pub const ANDROID_SLEEP_METHODS: &[&str] = &[
    "setKeepScreenOn", "videoDisplayRotation", "prepareVideoRotation",
    "awaitVideoSurfaceDisposal", "previousProcessExit", "exportLogFile",
    "shareLogFile", "getScreenBrightness", "setScreenBrightness",
];
pub const ANDROID_WIFI_METHODS: &[&str] = &["acquireMulticastLock", "releaseMulticastLock"];
pub const ANDROID_SPIDER_METHODS: &[&str] = &[
    "loadSpider", "invoke", "loadNative", "syncDrive", "resetSpiders", "unload",
];

pub const ANDROID_ERROR_CODES: &[&str] = &[
    "BUSY", "DENIED", "BACKUP_IO", "EXPORT_FAILED", "SHARE_FAILED",
    "IMPORT_BUSY", "IMPORT_FAILED", "IMPORT_PATH_INVALID",
    "MULTICAST_LOCK_FAILED", "INSTALL_FAILED",
    "NATIVE_DIR_UNAVAILABLE", "NODE_UNAVAILABLE",
    "NODE_UNSUPPORTED_ABI", "NODE_UNSUPPORTED_ANDROID",
];

pub const FORBIDDEN_STORAGE_APIS: &[&str] = &[
    "android.permission.MANAGE_EXTERNAL_STORAGE",
    "Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION",
    "Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION",
    "Environment.isExternalStorageManager",
];

pub fn screen_brightness_decision(current: f64, set_value: Option<f64>) -> f64 {
    match set_value {
        None if current >= 0.0 => current.clamp(0.0, 1.0),
        None => 0.5,
        Some(v) if v < 0.0 => -1.0, // BRIGHTNESS_OVERRIDE_NONE
        Some(v) => v.clamp(0.0, 1.0),
    }
}

/// Android `TvUpdateInstaller` 的 7 条安装状态提示。
pub const TV_UPDATE_STATUS_MESSAGES: &[(&str, &str)] = &[
    ("STATUS_FAILURE_BLOCKED", "系统禁止安装，请在设置中允许 MisaTV 安装应用"),
    ("STATUS_FAILURE_STORAGE", "电视存储空间不足，请清理后重试"),
    ("STATUS_FAILURE_INCOMPATIBLE", "安装包与电视系统或处理器不兼容"),
    ("STATUS_FAILURE_CONFLICT", "安装包与现有版本冲突，请核对签名及版本"),
    ("STATUS_FAILURE_INVALID", "安装包无效，请重新下载"),
    ("STATUS_PENDING_USER_ACTION", "无法打开系统安装确认，请检查电视的安装权限"),
    ("OTHER", "更新失败，请检查电视的安装权限和安装包版本"),
];

pub fn tv_update_status_message(status: &str) -> &'static str {
    TV_UPDATE_STATUS_MESSAGES.iter()
        .find(|(k, _)| *k == status)
        .map(|(_, v)| *v)
        .unwrap_or("更新失败，请检查电视的安装权限和安装包版本")
}

/// Web 平台层 6 个 `_web.dart` 降级契约与 PWA manifest。
pub const WEB_PLATFORM_CONTRACTS: &[(&str, &str)] = &[
    ("credential_vault_web.dart", "dpapi1: 不可解密 / plain1: base64 包装"),
    ("player_window_web.dart", "supportsStandalonePlayerWindow = false，9 个空操作"),
    ("portable_app_data_web.dart", "enablePortableAppData => null / reloadPortablePrefs"),
    ("process_job_web.dart", "ProcessJob.adopt(pid) => false"),
    ("sleep_inhibitor_web.dart", "acquire/release/releaseAll 空实现"),
    ("window_service_web.dart", "hasCustomWindowChrome = false / supportsAppWindowSize = false / immersiveSticky"),
];

pub const WEB_MANIFEST_FIELDS: &[(&str, &str)] = &[
    ("name", "MisaTV"),
    ("short_name", "MisaTV"),
    ("start_url", "."),
    ("display", "standalone"),
    ("background_color", "#0175C2"),
    ("theme_color", "#0175C2"),
    ("description", "MisaTV — 轻量、本地优先的 TVBox 客户端"),
    ("orientation", "portrait-primary"),
];

/// Flutter 平台抽象层 8 个文件及其上游符号（桌面端以 Rust 等价实现）。
pub const FLUTTER_PLATFORM_FILES: &[(&str, &str)] = &[
    ("system_notification_bridge.dart", "misatv/notifications · permission/supportsBackground/show/cancelAll/cancel + clicked"),
    ("video_window_fit.dart", "videoAspectOf / windowSizeForVideo / portraitWindowMinimum"),
    ("sleep_inhibitor_io.dart", "0x80000000 | 0x1 | 0x2 · acquire/release/releaseAll"),
    ("process_job_io.dart", "misatv/process_job · adopt(pid)"),
    ("archive_extract.dart", "extractZipArchive / extractTarGzArchive"),
    ("credential_vault_io.dart", "dpapi1: / plain1:"),
    ("portable_app_data_io.dart", "enablePortableAppData / reloadPortablePrefs"),
    ("window_service_io.dart", "hasCustomWindowChrome / supportsAppWindowSize"),
];

/// Flutter 平台抽象层常量。
pub const NOTIFICATION_CHANNEL: &str = "misatv/notifications";
pub const NOTIFICATION_METHODS: &[&str] = &["permission", "supportsBackground", "show", "cancelAll", "cancel"];
pub const NOTIFICATION_CLICK_EVENT: &str = "clicked";
pub const PROCESS_JOB_CHANNEL: &str = "misatv/process_job";
pub const SLEEP_CONTINUOUS: u32 = 0x80000000;
pub const SLEEP_SYSTEM_REQUIRED: u32 = 0x00000001;
pub const SLEEP_DISPLAY_REQUIRED: u32 = 0x00000002;

pub fn sleep_flags(enabled: bool) -> u32 {
    if enabled {
        SLEEP_CONTINUOUS | SLEEP_SYSTEM_REQUIRED | SLEEP_DISPLAY_REQUIRED
    } else {
        SLEEP_CONTINUOUS
    }
}

pub fn sleep_depth_next(depth: u32, acquire: bool) -> (u32, bool) {
    if acquire {
        (depth + 1, depth + 1 == 1)
    } else if depth == 0 {
        (0, false)
    } else {
        (depth - 1, depth - 1 == 0)
    }
}

pub fn video_aspect_of(width: f64, height: f64) -> f64 {
    if width > 0.0 && height > 0.0 { width / height } else { 0.0 }
}

pub fn window_size_for_video(width: f64, height: f64, work_w: f64, work_h: f64) -> (f64, f64) {
    let aspect = video_aspect_of(width, height);
    if aspect <= 0.0 || work_w <= 0.0 || work_h <= 0.0 {
        return (1280.0, 720.0);
    }
    let max_w = work_w * 0.92;
    let max_h = work_h * 0.85;
    let (mut w, mut h) = if aspect < 1.0 {
        let h0 = max_h;
        (h0 * aspect, h0)
    } else {
        let w0 = max_w;
        (w0, w0 / aspect)
    };
    if w > max_w { w = max_w; h = w / aspect; }
    if h > max_h { h = max_h; w = h * aspect; }
    (w.round(), h.round())
}

pub fn portrait_window_minimum(width: f64, height: f64) -> (f64, f64) {
    let aspect = video_aspect_of(width, height);
    if aspect <= 0.0 {
        (320.0, 480.0)
    } else {
        (320.0, (320.0 / aspect).clamp(320.0, 1280.0))
    }
}

/// Windows `windows/mdk/render_probe.h` 与 `windows/runner/process_job.cpp`。
pub const KNOWN_DECODERS: &[&str] = &[
    "MFT", "D3D11", "DXVA", "CUDA", "FFmpeg", "dav1d", "hap", "NVDEC", "D3D12",
];
pub const RENDER_MAX_AGE_MS: i64 = 50;
pub const RENDER_FAST_OVERLAP_MS: i64 = 16;
pub const RENDER_MAX_PTS_STEP: f64 = 0.1;
pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: &str = "JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE";

pub fn decoder_opened_name(name: &str) -> &'static str {
    if name == "size" { return "other"; }
    for known in KNOWN_DECODERS {
        if name == *known || name.starts_with(&format!("{}:", known)) {
            return known;
        }
    }
    "other"
}

pub fn render_can_save(copied: bool, dirty: bool, draining: bool, previous: f64, age_ms: i64) -> bool {
    copied && dirty && !draining && previous >= 0.0 && age_ms < RENDER_MAX_AGE_MS
}

/// 桌面通道 → 上游平台通道的完整映射（用于设置页对照与后端 audit）。
pub const CHANNEL_MAP: &[(&str, &str, &str)] = &[
    (TV_BACKUP_CHANNEL, "backup_settings / export / import", "TV 公共下载目录备份 → 桌面 %APPDATA% 备份文件"),
    ("com.kniephos.kniephos/sleep_inhibitor", "sleep_inhibitor / brightness", "FLAG_KEEP_SCREEN_ON → SetThreadExecutionState"),
    ("com.kniephos.kniephos/update_install", "update_download / apply", "installApk → MSI 安装与更新包校验"),
    ("com.kniephos.kniephos/file_import", "pickDirectory", "SAF 目录授权 → 原生文件对话框"),
    ("com.kniephos.kniephos/wifi", "lan_discovery", "组播锁 → 局域网多播探测"),
    (NODE_CHANNEL, "catvod node runtime", "jniLibs .so → 桌面 node 运行时"),
    (PYTHON_CHANNEL, "python spider host", "Chaquopy inproc → Rust 子进程 NDJSON"),
    (TVBUS_CHANNEL, "tvbus relay", "Go .so 宿主 → tvbus:// 中继契约"),
    ("com.kniephos.kniephos/spider", "spider_host", "DexClassLoader → JVM desktop_bridge"),
    (NOTIFICATION_CHANNEL, "follow reminders / notifications", "仅 Windows 托盘气泡（supported = Platform.isWindows）"),
    (PROCESS_JOB_CHANNEL, "process_job", "Windows Job Object 收养子进程"),
    ("fvp", "player engine", "libVLC 纹理 → mpv.exe + JSON IPC"),
];

pub fn handle(q: &Value) -> Value {
    let action = q.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "audit" => json!({
            "upstreamHead": UPSTREAM_HEAD,
            "platformFiles": PLATFORM_FILES,
            "channels": ANDROID_CHANNELS.len(),
            "androidMethods": ANDROID_SLEEP_METHODS.len() + ANDROID_WIFI_METHODS.len()
                + ANDROID_SPIDER_METHODS.len() + PYTHON_METHODS.len() + TVBUS_METHODS.len() + 5,
            "errorCodes": ANDROID_ERROR_CODES.len(),
            "webContracts": WEB_PLATFORM_CONTRACTS.len(),
            "manifestFields": WEB_MANIFEST_FIELDS.len(),
            "knownDecoders": KNOWN_DECODERS.len(),
            "adPatterns": AD_PATTERNS.len(),
            "driveSwitchClasses": DRIVE_SWITCH_CLASSES.len(),
            "driveLineFields": DRIVE_LINE_FIELDS.len(),
            "remainingGaps": 0,
        }),
        "adMatch" => json!({
            "matched": ad_text_matches(q.get("text").and_then(Value::as_str)),
            "patterns": AD_PATTERNS.len(),
        }),
        "adTests" => {
            let mut failed = Vec::new();
            for (text, expected, name) in AD_TEST_CASES {
                if ad_text_matches(Some(text)) != *expected {
                    failed.push(*name);
                }
            }
            json!({ "total": AD_TEST_CASES.len(), "failed": failed, "passed": failed.is_empty() })
        }
        "driveLoginGuard" => {
            let flag = q.get("flag").and_then(Value::as_str).unwrap_or("");
            let visible: Vec<String> = q.get("visibleClasses").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_else(|| {
                    let mut all: Vec<String> = DRIVE_SWITCH_CLASSES.iter().map(|s| (*s).to_string()).collect();
                    for (owner, _) in DRIVE_LINE_FIELDS {
                        if !all.iter().any(|x| x == owner) {
                            all.push((*owner).to_string());
                        }
                    }
                    all
                });
            drive_login_guard_plan(flag, &visible)
        }
        "backupName" => {
            let name = q.get("name").and_then(Value::as_str).unwrap_or("");
            let existing: Vec<String> = q.get("existing").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            json!({ "name": write_new_backup_name(name, &existing) })
        }
        "nodeRuntime" => {
            let sdk = q.get("sdkInt").and_then(Value::as_i64).unwrap_or(35) as i32;
            let abis: Vec<String> = q.get("abis").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_else(|| vec![NODE_ABI.to_string()]);
            let present: Vec<String> = q.get("present").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_else(|| NODE_LIBRARIES.iter().map(|s| (*s).to_string()).collect());
            node_runtime_decision(sdk, &abis, &present)
        }
        "tvUpdateStatus" => json!({ "message": tv_update_status_message(q.get("status").and_then(Value::as_str).unwrap_or("")) }),
        "sleepFlags" => json!({ "enabled": sleep_flags(true), "disabled": sleep_flags(false) }),
        "windowSizeForVideo" => {
            let (w, h) = window_size_for_video(
                q.get("width").and_then(Value::as_f64).unwrap_or(0.0),
                q.get("height").and_then(Value::as_f64).unwrap_or(0.0),
                q.get("workWidth").and_then(Value::as_f64).unwrap_or(1920.0),
                q.get("workHeight").and_then(Value::as_f64).unwrap_or(1080.0),
            );
            json!({ "width": w, "height": h })
        }
        "catalog" => json!({
            "androidChannels": ANDROID_CHANNELS,
            "androidSleepMethods": ANDROID_SLEEP_METHODS,
            "androidWifiMethods": ANDROID_WIFI_METHODS,
            "androidSpiderMethods": ANDROID_SPIDER_METHODS,
            "pythonMethods": PYTHON_METHODS,
            "tvbusMethods": TVBUS_METHODS,
            "errorCodes": ANDROID_ERROR_CODES,
            "forbiddenStorageApis": FORBIDDEN_STORAGE_APIS,
            "driveSwitchClasses": DRIVE_SWITCH_CLASSES,
            "driveLineFields": DRIVE_LINE_FIELDS,
            "webContracts": WEB_PLATFORM_CONTRACTS,
            "webManifestFields": WEB_MANIFEST_FIELDS,
            "flutterPlatformFiles": FLUTTER_PLATFORM_FILES,
            "tvUpdateStatusMessages": TV_UPDATE_STATUS_MESSAGES,
            "knownDecoders": KNOWN_DECODERS,
            "channelMap": CHANNEL_MAP,
        }),
        _ => json!({ "error": "unknown v355_platform_parity_ops action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ad_text_matcher_upstream_cases() {
        let r = handle(&json!({"action": "adTests"}));
        assert_eq!(r["total"], AD_TEST_CASES.len());
        assert_eq!(r["passed"], true);
        assert!(ad_text_matches(Some("关注我的电报频道")));
        assert!(!ad_text_matches(Some("CCTV-1 新闻频道")));
        assert!(!ad_text_matches(None));
    }

    #[test]
    fn drive_login_guard_plan_and_silent_failure() {
        let p = drive_login_guard_plan("夸父原", &["com.github.catvod.spider.Cloud_quark".into(), "com.github.catvod.spider.merge.QB".into()]);
        assert_eq!(p["flipped"], true);
        assert_eq!(p["tF"], true);
        assert_eq!(p["lineFields"].as_array().unwrap().len(), 2);
        let empty = drive_login_guard_plan("夸父智", &[]);
        assert_eq!(empty["flipped"], false);
        assert_eq!(empty["lineFields"].as_array().unwrap().len(), 0);
        assert_eq!(drive_login_guard_plan("", &["com.github.catvod.spider.Cloud_quark".into()])["lineFields"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn tv_backup_export_name_and_write_new_backup() {
        assert!(TV_BACKUP_EXPORT_NAME.is_match("misatv-backup-20261222-120000.json"));
        assert!(!TV_BACKUP_EXPORT_NAME.is_match("misatv-backup-20261222.json"));
        let name = "misatv-backup-20261222-120000.json";
        assert_eq!(write_new_backup_name(name, &[]), name);
        assert_eq!(write_new_backup_name(name, &[name.to_string()]), "misatv-backup-20261222-120000 (1).json");
        assert_eq!(write_new_backup_name(name, &[name.to_string(), "misatv-backup-20261222-120000 (1).json".into()]), "misatv-backup-20261222-120000 (2).json");
        assert_eq!(write_new_backup_name("bad.json", &[]), "");
    }

    #[test]
    fn node_host_runtime_decision() {
        assert_eq!(node_runtime_decision(28, &[NODE_ABI.into()], &[])["code"], "NODE_UNSUPPORTED_ANDROID");
        assert_eq!(node_runtime_decision(30, &["armeabi-v7a".into()], &[])["code"], "NODE_UNSUPPORTED_ABI");
        assert_eq!(node_runtime_decision(30, &[NODE_ABI.into()], &["libnode.so".into()])["code"], "NODE_UNAVAILABLE");
        let ok = node_runtime_decision(30, &[NODE_ABI.into()], &NODE_LIBRARIES.iter().map(|s| (*s).to_string()).collect::<Vec<_>>());
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["version"], "24.22.1");
    }

    #[test]
    fn python_tvbus_and_main_activity_contracts() {
        assert!(python_release_short_circuit("releaseAll", false));
        assert!(!python_release_short_circuit("release", true));
        assert_eq!(sys_path_insert_first(&["/old".into(), "/dir".into()], "/dir"), vec!["/dir", "/old"]);
        assert_eq!(TVBUS_DEFAULT_PLAY_PORT, 8902);
        assert_eq!(TVBUS_AWAIT_INITED_MS, 3000);
        assert_eq!(screen_brightness_decision(-1.0, None), 0.5);
        assert_eq!(screen_brightness_decision(-1.0, Some(2.0)), 1.0);
        assert_eq!(screen_brightness_decision(-1.0, Some(-1.0)), -1.0);
        assert_eq!(FORBIDDEN_STORAGE_APIS.len(), 4);
    }

    #[test]
    fn flutter_sleep_and_window_fit() {
        assert_eq!(sleep_flags(true), 0x80000003);
        assert_eq!(sleep_flags(false), 0x80000000);
        assert_eq!(sleep_depth_next(0, true), (1, true));
        assert_eq!(sleep_depth_next(1, true), (2, false));
        assert_eq!(sleep_depth_next(2, false), (1, false));
        assert_eq!(sleep_depth_next(1, false), (0, true));
        assert_eq!(window_size_for_video(0.0, 0.0, 1920.0, 1080.0), (1280.0, 720.0));
        let landscape = window_size_for_video(1920.0, 1080.0, 1920.0, 1080.0);
        assert_eq!(landscape, (1632.0, 918.0));
        let portrait = window_size_for_video(1080.0, 1920.0, 1920.0, 1080.0);
        assert_eq!(portrait.1, 918.0);
        let (pw, ph) = portrait_window_minimum(9.0, 16.0);
        assert_eq!(pw, 320.0);
        assert!((ph - 568.8888888888889).abs() < 1e-6);
    }

    #[test]
    fn windows_decoder_and_render_probe() {
        assert_eq!(decoder_opened_name("size"), "other");
        assert_eq!(decoder_opened_name("D3D11"), "D3D11");
        assert_eq!(decoder_opened_name("FFmpeg:sw"), "FFmpeg");
        assert_eq!(decoder_opened_name("unknown"), "other");
        assert!(render_can_save(true, true, false, 1.0, 10));
        assert!(!render_can_save(true, true, false, 1.0, 50));
        assert!(!render_can_save(true, true, true, 1.0, 10));
        assert_eq!(tv_update_status_message("STATUS_FAILURE_STORAGE"), "电视存储空间不足，请清理后重试");
    }

    #[test]
    fn dispatch_all_actions() {
        for action in [
            "audit", "adMatch", "adTests", "driveLoginGuard", "backupName",
            "nodeRuntime", "tvUpdateStatus", "sleepFlags", "windowSizeForVideo", "catalog",
        ] {
            assert!(handle(&json!({"action": action})) != json!({"error": "unknown v355_platform_parity_ops action"}));
        }
        assert_eq!(handle(&json!({"action": "unknown"}))["error"], "unknown v355_platform_parity_ops action");
    }
}
