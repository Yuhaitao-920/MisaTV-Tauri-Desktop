//! 网盘凭据 → 加固壳读取通道（1:1 移植上游 spider_env.dart）。
//!
//! 加固壳（wex / aowu / Pizazz / 太太太硬了）**不读** cookies.json，而是各自到
//! 固定位置取 Cookie。只写 cookies.json 会导致：即使应用内扫码成功、凭据进了
//! AppState.netdisks，壳的 playerContent 仍回
//! 「还没有配置夸克 Cookie，请先去配置中心登录夸克」。
//!
//! 与上游 sync() 对齐，逐通道写、互不阻断：
//!  1. `<spiderCache>/files/TV/.quarkcookie`（裸 cookie，wex 主通道）
//!  1b. `<spiderCache>/files/aowu/`（嗷呜系壳）
//!  2. `<spiderCache>/shared_prefs/seed.txt`（`表名\t键\t值`，prefs-shim 读）
//!  3. `<tmp>/tvbox-ext/TVBox/*.txt`（JSON `{"cookie":…}`，Pizazz/太太太硬了）
//!  5. `<dataDir>/TVBox/*.txt`（裸 cookie，本地中继读）
//! 另保留 `<spiderCache>/cookies.json` 用于桥侧兼容读取。

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;

const WEX_PREFS: &str = "NewWexFnw_preferences";

/// wex 文件通道：provider → 文件名（裸 cookie）。
const WEX_FILES: &[(&str, &[&str])] = &[
    ("quark", &[".quarkcookie", "quark_cookie.txt"]),
    ("uc", &[".ucpancookie", "uc_cookie.txt"]),
    ("baidu", &[".baiducookie", "baidu_cookie.txt", "baidu.txt"]),
    ("115", &[".115cookie", "115_cookie.txt"]),
    (
        "thunder",
        &[
            ".xunleitoken",
            ".xunleicookie",
            ".thundertoken",
            "xunlei_token.txt",
            "xunlei_cookie.txt",
            "thunder_token.txt",
            "xunlei.txt",
        ],
    ),
    (
        "guangya",
        &[
            ".guangyatoken",
            ".guangyacookie",
            "guangya_token.txt",
            "guangya_cookie.txt",
            "guangya.txt",
        ],
    ),
];

/// wex SharedPreferences 键：provider → `Wex_*` 键名。
const WEX_PREFS_KEYS: &[(&str, &[&str])] = &[
    ("quark", &["Wex_quark_cookie"]),
    ("uc", &["Wex_ucpan_cookie"]),
    ("baidu", &["Wex_baidu_cookie"]),
    ("115", &["Wex_pan115_cookie", "Wex_115_cookie"]),
    ("thunder", &["thunderCfg", "Wex_thunder_token"]),
    ("guangya", &["Wex_GuangYa_Cache", "Wex_guangya_token"]),
    ("pan189", &["Wex_pan189_cookie"]),
    ("pan123", &["Wex_123_Login"]),
    ("bili", &["Wex_bili_cookie"]),
    ("pan139", &["Wex_139_cookie"]),
    ("pan1me", &["Wex_pan1me_cookie"]),
    ("panlian", &["Wex_panlian_account"]),
    ("guanying", &["Wex_guanying_cookie"]),
    ("woniu", &["Wex_WoNiu4K_Cookie"]),
];

/// Pizazz / 太太太硬了通道：provider → 文件名（JSON 对象）。
const PIZAZZ_FILES: &[(&str, &str)] = &[
    ("quark", "quark_cookie.txt"),
    ("uc", "uc_cookie.txt"),
    ("aliyun", "ali_cookie.txt"),
    ("baidu", "baidu.txt"),
];

/// TVBox 站点 Cookie 通道：provider → `<dataDir>/TVBox/<文件名>`（裸 cookie）。
const SITE_COOKIE_FILES: &[(&str, &str)] = &[
    ("bili", "bili_cookie.txt"),
    ("115", "115.txt"),
    ("quark", "quark_cookie.txt"),
    ("uc", "uc_cookie.txt"),
];

fn normalized(cookies: &HashMap<String, String>) -> HashMap<String, String> {
    cookies
        .iter()
        .map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_string()))
        .filter(|(k, v)| !k.is_empty() && !v.is_empty())
        .collect()
}

/// 写文件；父目录不存在则创建。失败只记录，不中断其它通道。
fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut f) = fs::File::create(path) {
        let _ = f.write_all(content.as_bytes());
        let _ = f.flush();
    }
}

fn remove_file(path: &Path) {
    let _ = fs::remove_file(path);
}

/// 通道 1：wex 裸 cookie 文件 `<spiderCache>/files/TV/…`。
fn sync_wex_files(cache: &Path, cookies: &HashMap<String, String>) {
    let dir = cache.join("files").join("TV");
    for (provider, names) in WEX_FILES {
        let value = cookies.get(*provider).map(String::as_str).unwrap_or("");
        for name in *names {
            let path = dir.join(name);
            if value.is_empty() {
                remove_file(&path);
            } else {
                write_file(&path, value);
            }
        }
    }
}

/// 通道 1b：嗷呜系壳 `<spiderCache>/files/aowu/…`（只写不删，目录里还有它自己的文件）。
fn sync_aowu_files(cache: &Path, cookies: &HashMap<String, String>) {
    let dir = cache.join("files").join("aowu");
    for (provider, names) in WEX_FILES {
        let value = cookies.get(*provider).map(String::as_str).unwrap_or("");
        if value.is_empty() {
            continue;
        }
        for name in *names {
            write_file(&dir.join(name), value);
        }
        // 嗷呜自己的凭据文件 `<provider>.auth`，JSON 双写 cookie/value。
        let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
        write_file(
            &dir.join(format!("{provider}.auth")),
            &format!("{{\"cookie\":\"{escaped}\",\"value\":\"{escaped}\"}}"),
        );
    }
}

/// prefs 值清洗：去掉换行与制表符，避免破坏 `表名\t键\t值` 行格式。
fn clean(value: &str) -> String {
    value
        .chars()
        .map(|c| if c == '\n' || c == '\r' || c == '\t' { ' ' } else { c })
        .collect()
}

/// 通道 2：`<spiderCache>/shared_prefs/seed.txt`，行格式 `表名\t键\t值`。
fn sync_wex_seed(
    cache: &Path,
    cookies: &HashMap<String, String>,
    seed: &HashMap<String, String>,
) {
    let mut lines: Vec<String> = Vec::new();
    for (provider, keys) in WEX_PREFS_KEYS {
        if let Some(value) = cookies.get(*provider) {
            for key in *keys {
                lines.push(format!("{WEX_PREFS}\t{key}\t{}", clean(value)));
            }
        }
    }
    for (key, value) in seed {
        if !key.is_empty() && !value.is_empty() {
            lines.push(format!("{WEX_PREFS}\t{}\t{}", key, clean(value)));
        }
    }
    // 桌面端没有 Go 代理（ARM32 + Android root 场景），强制 Java 多线程取流；
    // 否则原画线路必报「Go多线程启动失败」。
    lines.push(format!("{WEX_PREFS}\tpan.thread_proxy_mode\tjava"));

    let path = cache.join("shared_prefs").join("seed.txt");
    write_file(&path, &format!("{}\n", lines.join("\n")));
}

/// 通道 3：`<tmp>/tvbox-ext/TVBox/*.txt`，JSON `{"cookie":…}`。
fn sync_pizazz_files(
    tmp_dir: &Path,
    cookies: &HashMap<String, String>,
    seed: &HashMap<String, String>,
) {
    let dir = tmp_dir.join("tvbox-ext").join("TVBox");
    for (provider, name) in PIZAZZ_FILES {
        let value = cookies
            .get(*provider)
            .or_else(|| if *provider == "aliyun" { cookies.get("ali") } else { None })
            .map(String::as_str)
            .unwrap_or("");
        let path = dir.join(name);
        if value.is_empty() {
            remove_file(&path);
            continue;
        }
        // quark / uc 的登录判定是「三字段均非空」→ 占位 nickname/member_type。
        let nickname = seed.get("pizazz_nickname").map(String::as_str).unwrap_or("MisaTV");
        let member_type = seed.get("pizazz_member_type").map(String::as_str).unwrap_or("1");
        let extra = if *provider == "quark" || *provider == "uc" {
            format!(
                ",\"nickname\":\"{}\",\"member_type\":\"{}\"",
                clean(nickname),
                clean(member_type)
            )
        } else {
            String::new()
        };
        let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
        write_file(&path, &format!("{{\"cookie\":\"{escaped}\"{extra}}}"));
    }
}

/// 通道 5：`<dataDir>/TVBox/*.txt`（裸 cookie，本地中继读）。
/// 未配置时也要写空文件：中继回 404 + 中文正文会被蜘蛛当 Cookie 拼进请求头。
fn sync_site_cookie_files(data_dir: &Path, cookies: &HashMap<String, String>) {
    let dir = data_dir.join("TVBox");
    for (provider, name) in SITE_COOKIE_FILES {
        let value = cookies.get(*provider).map(String::as_str).unwrap_or("");
        write_file(&dir.join(name), value);
    }
}

/// 完整对齐上游 spider_env.sync()：把所有凭据写进加固壳读取的各通道。
///
/// - `spider_cache`：spider_cache 目录（JVM 侧 -Dtvbox.spiderCacheDir 指向它）
/// - `data_dir`：应用数据目录（TVBox 站点 cookie 落点）；为空则回退到 spider_cache 的父目录
/// - `tmp_dir`：临时目录（Pizazz 通道）；通常系统 temp
pub fn sync_all(
    spider_cache: &Path,
    data_dir: &Path,
    tmp_dir: &Path,
    cookies: &HashMap<String, String>,
    seed: &HashMap<String, String>,
) {
    let norm = normalized(cookies);
    sync_wex_files(spider_cache, &norm);
    sync_aowu_files(spider_cache, &norm);
    sync_wex_seed(spider_cache, &norm, seed);
    sync_pizazz_files(tmp_dir, &norm, seed);
    sync_site_cookie_files(data_dir, &norm);
}
