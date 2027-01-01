//! TVBox/CatVod 蜘蛛运行时接入层。
//!
//! 把订阅里的 `spider` 加固壳 JAR 下载到本地缓存，通过 tauri-plugin-spider
//! （Android 端 DexClassLoader + 原生解密）加载 csp_* 蜘蛛并调用 home/search/detail/play。
//! 本项目不内置任何蜘蛛 JAR 或影视源，全部由使用者订阅提供。

use std::path::PathBuf;

use serde_json::Value;
use tauri::{Manager, Runtime};
use tauri_plugin_spider::{InvokeArgs, LoadSpiderArgs, SpiderExt, SyncDriveArgs};

use crate::models::{SiteConfig, Vod, VodList};

/// 蜘蛛 JAR 缓存目录：<app_data>/spider/jars
fn jars_dir<R: Runtime>(app: &impl Manager<R>) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("spider")
        .join("jars");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// 从 URL 下载蜘蛛 JAR 到本地缓存，返回本地路径。
/// 对齐上游 `JarCacheSpec`：`url;md5;HASH` 声明的摘要清洗掉方向标记后作为缓存键，
/// 旧文件名带标记时复用已验证的 legacy 缓存，避免 Windows Java 启动器把标记转成问号。
async fn ensure_jar<R: Runtime>(app: &impl Manager<R>, url: &str) -> Result<PathBuf, String> {
    let spec = super::drive_rules::JarCacheSpec::parse(url);
    if spec.url.is_empty() {
        return Err("蜘蛛 JAR 地址为空".to_string());
    }
    let dir = jars_dir(app)?;
    let key = spec.key();
    let path = dir.join(format!("spider_{key}.jar"));
    if path.exists()
        && std::fs::metadata(&path)
            .map(|m| m.len() > 1024)
            .unwrap_or(false)
    {
        return Ok(path);
    }
    // 复用旧缓存：非法文件名（含方向标记）但内容摘要与声明一致时，复制到规范名。
    if spec.can_reuse_legacy() {
        let legacy = dir.join(format!("{}.jar", spec.legacy_key));
        if let Ok(content) = std::fs::read(&legacy) {
            if content.len() > 1024
                && !spec.md5.is_empty()
                && format!("{:x}", md5::compute(&content)) == spec.md5
            {
                let _ = std::fs::write(&path, &content);
                if path.exists() {
                    return Ok(path);
                }
            }
        }
    }
    let client = crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(60))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())?;
    let bytes = client
        .get(&spec.url)
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .await
        .map_err(|e| format!("下载蜘蛛 JAR 失败: {e}"))?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if bytes.len() < 1024 {
        return Err("蜘蛛 JAR 文件过小，可能下载失败".to_string());
    }
    // 声明合法 md5 时校验内容，防止缓存错配（对齐上游 reuseLegacyFile 的摘要口径）。
    if !spec.md5.is_empty() && format!("{:x}", md5::compute(&bytes)) != spec.md5 {
        return Err("蜘蛛 JAR 内容与声明 md5 不符".to_string());
    }
    std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// 同步网盘凭据到原生壳（从 AppState.netdisks 构造）。
pub fn sync_drive_accounts<R: Runtime>(
    app: &impl Manager<R>,
    accounts: &[crate::models::NetdiskAccount],
    seed: &std::collections::HashMap<String, String>,
    cache_dir: &str,
) -> Result<(), String> {
    let cookies: std::collections::HashMap<String, String> = accounts
        .iter()
        .map(|a| {
            let value = if !a.cookie.is_empty() {
                a.cookie.clone()
            } else if !a.token.is_empty() {
                a.token.clone()
            } else {
                a.session.clone()
            };
            (a.provider.clone(), value)
        })
        .collect();
    // 上游 SpiderEnv.sync(seed:) 的 seed 来自 DriveAccount.extra，UC TV token
    // 就走这里的 Wex_ucpan_token / Wex_ucpan_device_id 两个键。
    let mut effective_seed = seed.clone();
    for account in accounts {
        for (key, value) in &account.extra {
            if key.starts_with("Wex_") && !value.is_empty() {
                effective_seed.insert(key.clone(), value.clone());
            }
        }
        if let Some(token) = account.extra.get("uctvToken") {
            if !token.is_empty() {
                effective_seed.insert("Wex_ucpan_token".to_string(), token.clone());
            }
        }
        if let Some(device_id) = account.extra.get("uctvDeviceId") {
            if !device_id.is_empty() {
                effective_seed.insert("Wex_ucpan_device_id".to_string(), device_id.clone());
            }
        }
    }
    let res = app
        .spider()
        .sync_drive(SyncDriveArgs {
            cookies,
            seed: effective_seed,
            cache_dir: cache_dir.to_string(),
        })
        .map_err(|e| e.to_string())?;
    if res.ok {
        Ok(())
    } else {
        Err(res.error)
    }
}

/// TVBox 约定：`csp_Xxx` → `com.github.catvod.spider.Xxx`，其余按全类名/补包名。
/// 订阅里的 api 是展示用的别名，必须映射后才能交给 DexClassLoader。
pub fn spider_class_name(api: &str) -> String {
    let mut value = api.trim();
    if let Some(q) = value.find('?') {
        value = &value[..q];
    }
    if value.starts_with("csp_") {
        format!("com.github.catvod.spider.{}", &value[4..])
    } else if value.contains('.') {
        value.to_string()
    } else {
        format!("com.github.catvod.spider.{value}")
    }
}

/// 对齐 `test/shell_class_suffix_test.dart::stripped`：加固壳类名 → payload 真实类名后缀剥离。
/// 剥离失败返回空串，表示不是加固壳（`_payloadCandidates` 据此拒绝普通类）。
pub fn shell_class_suffix_stripped(class_name: &str) -> String {
    let full = class_name.replace('/', ".");
    let simple = full.rsplit('.').next().unwrap_or("");
    for suffix in ["Guard", "Amns", "CAT", "DexNative"] {
        if let Some(head) = simple.strip_suffix(suffix) {
            if suffix == "CAT" && simple.len() <= suffix.len() {
                continue;
            }
            return head.to_string();
        }
    }
    String::new()
}

/// 加载一个蜘蛛站点（csp_* 类名），复用已加载实例。
async fn load_site<R: Runtime>(
    app: &impl Manager<R>,
    site: &SiteConfig,
    spider_url: &str,
) -> Result<String, String> {
    let jar = ensure_jar(app, spider_url).await?;
    let cache_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("spider")
        .to_string_lossy()
        .into_owned();
    let key = site.key.clone();
    let class_name = spider_class_name(&site.api);
    log::info!("蜘蛛站点 {} → 类名 {}", site.name, class_name);
    let res = app
        .spider()
        .load_spider(LoadSpiderArgs {
            paths: vec![jar.to_string_lossy().into_owned()],
            class_name,
            ext: site.ext.clone(),
            cache_dir,
            instance_key: key.clone(),
        })
        .map_err(|e| e.to_string())?;
    if res.ok {
        log::info!("蜘蛛 {} 加载成功: {}", site.name, jar.display());
        Ok(key)
    } else {
        log::error!("蜘蛛 {} 加载失败: {}", site.name, res.error);
        Err(res.error)
    }
}

/// 启动时预热最多 3 个参与搜索的 JAR 源（对齐上游 `warmup_plan.dart`）。
/// 只预热已就绪的 JRE，绝不静默下载运行时；单个失败只记日志，不影响其它源。
pub async fn warmup<R: Runtime>(
    app: &impl Manager<R>,
    sites: &[SiteConfig],
    spider_url: &str,
) -> usize {
    if spider_url.is_empty() || sites.is_empty() {
        return 0;
    }
    let runtime_ready = app
        .path()
        .app_data_dir()
        .map(|d| d.join("jre").join("bin").join("java.exe").exists())
        .unwrap_or(false);
    if !runtime_ready {
        return 0;
    }
    let plan = super::warmup::build_warm_up_plan(
        sites,
        runtime_ready,
        |_| 0,
        super::warmup::WARM_UP_LIMIT,
    );
    let mut warmed = 0usize;
    for item in plan {
        if let Some(site) = sites.iter().find(|s| s.key == item.key) {
            match load_site(app, site, spider_url).await {
                Ok(_) => {
                    warmed += 1;
                    log::info!("JAR 预热完成: {}", site.name);
                }
                Err(e) => log::debug!("JAR 预热跳过 {}: {}", site.name, e),
            }
        }
    }
    warmed
}

/// 启动后台全量预热：把所有参与搜索的蜘蛛源实例都建好。
///
/// 单 JVM 常驻架构下蜘蛛实例按类名缓存在 SpiderHost 里（`spiders[cacheKey]`），
/// 但首页磁盘缓存（home_cache）让启动不再触达任何蜘蛛站点，实例全部冷到
/// 第一次聚合搜索才逐个 init（加固壳每站点 1–5 秒，几十个站点分 3 并发要
/// 1–3 分钟），表现为搜索一直停在「搜索中…」。这里在启动后低并发（3）后台
/// 预热全部可搜索蜘蛛站点，此后每次搜索与详情都是零初始化直连。
/// 对齐上游 `warmup_plan.dart` 的「启动预热、绝不静默下载运行时」原则。
pub async fn warmup_all<R: Runtime>(
    app: &tauri::AppHandle<R>,
    sites: &[SiteConfig],
    spider_url: &str,
) -> usize {
    use futures::StreamExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    if spider_url.is_empty() || sites.is_empty() {
        return 0;
    }
    let runtime_ready = app
        .path()
        .app_data_dir()
        .map(|d| d.join("jre").join("bin").join("java.exe").exists())
        .unwrap_or(false);
    if !runtime_ready {
        return 0;
    }
    let list: Vec<SiteConfig> = sites
        .iter()
        .filter(|s| s.searchable && s.enabled && is_spider_site(s))
        .cloned()
        .collect();
    if list.is_empty() {
        return 0;
    }
    log::info!("启动全量预热: {} 个蜘蛛站点（并发 3，后台执行）", list.len());
    let spider = spider_url.to_string();
    let ok_cnt = Arc::new(AtomicUsize::new(0));
    let tasks = futures::stream::iter(list.into_iter())
        .map(|site| {
            let app = app.clone();
            let spider = spider.clone();
            let ok_cnt = ok_cnt.clone();
            async move {
                match load_site(&app, &site, &spider).await {
                    Ok(_) => {
                        ok_cnt.fetch_add(1, Ordering::Relaxed);
                        log::info!("全量预热实例就绪: {}", site.name);
                    }
                    Err(e) => log::debug!("全量预热跳过 {}: {}", site.name, e),
                }
            }
        })
        .buffer_unordered(3);
    tasks.collect::<Vec<()>>().await;
    ok_cnt.load(Ordering::Relaxed)
}

async fn call<R: Runtime>(
    app: &impl Manager<R>,
    instance_key: &str,
    ext: &str,
    method: &str,
    args: Vec<String>,
) -> Result<String, String> {
    // Upstream JarSpiderService._callServeHost always calls `args: [ext, ...args]`.
    // SpiderPool keys instances by (className, ext), so omitting ext here creates
    // a fresh instance initialized with the episode id instead of the site ext —
    // hardened spiders then resolve an empty base URL and return 404/empty lists.
    let mut full_args = Vec::with_capacity(args.len() + 1);
    full_args.push(ext.to_string());
    full_args.extend(args);
    let res = app
        .spider()
        .invoke(InvokeArgs {
            method: method.to_string(),
            args: full_args,
            class_name: String::new(),
            instance_key: instance_key.to_string(),
        })
        .map_err(|e| e.to_string())?;
    if res.ok {
        log::info!("蜘蛛调用 {} 成功, 返回 {} 字节", method, res.data.len());
        Ok(res.data)
    } else {
        log::error!("蜘蛛调用 {} 失败: {}", method, res.error);
        Err(res.error)
    }
}

fn is_spider_site(site: &SiteConfig) -> bool {
    site.site_type == 3 || site.api.starts_with("csp_") || site.api.starts_with("com.github.catvod")
}

#[cfg(test)]
mod tests {
    use super::spider_class_name;

    #[test]
    fn shell_class_suffix_matches_upstream() {
        use super::shell_class_suffix_stripped;
        assert_eq!(shell_class_suffix_stripped("com.github.catvod.spider.WoGGGuard"), "WoGG");
        assert_eq!(shell_class_suffix_stripped("com.github.catvod.spider.WoggAmns"), "Wogg");
        assert_eq!(shell_class_suffix_stripped("com.github.catvod.spider.MoggCAT"), "Mogg");
        assert_eq!(shell_class_suffix_stripped("com.github.catvod.spider.CAT"), "");
        assert_eq!(shell_class_suffix_stripped("com.github.catvod.spider.FooDexNative"), "Foo");
        assert_eq!(shell_class_suffix_stripped("com.github.catvod.spider.Douban"), "");
    }

    #[test]
    fn maps_tvbox_aliases() {
        assert_eq!(
            spider_class_name("csp_NewDouBanGuard"),
            "com.github.catvod.spider.NewDouBanGuard"
        );
        assert_eq!(
            spider_class_name("csp_AiNewYiDong4KGuard"),
            "com.github.catvod.spider.AiNewYiDong4KGuard"
        );
        assert_eq!(spider_class_name("com.custom.Spider"), "com.custom.Spider");
        assert_eq!(
            spider_class_name("MySpider?a=1"),
            "com.github.catvod.spider.MySpider"
        );
    }
}

/// 通过蜘蛛获取首页/分类，返回 VodList。
pub async fn fetch_home<R: Runtime>(
    app: &impl Manager<R>,
    site: &SiteConfig,
    spider_url: &str,
    type_id: Option<&str>,
    page: i32,
) -> Result<VodList, String> {
    if !is_spider_site(site) {
        return Err("该站点不是蜘蛛站点".to_string());
    }
    let key = load_site(app, site, spider_url).await?;
    let method = if type_id.is_none() || type_id == Some("") {
        "homeContent"
    } else {
        "categoryContent"
    };
    let args = if method == "categoryContent" {
        vec![
            type_id.unwrap_or("").to_string(),
            page.to_string(),
            String::new(),
        ]
    } else {
        vec!["true".to_string()]
    };
    let data = call(app, &key, &site.ext, method, args).await?;
    let mut list = parse_vod_list(&data, &site.name, page)?;

    // 对齐上游 js_spider 94086a31a9：首页推荐为空时按分类回退。
    // 豆瓣站把个人收藏置顶，优先公开分类（hot_gaia/tv_hot），再保留原首项；
    // 不改动菜单顺序，也不向未声明这些分类的站点发额外请求。
    if type_id.is_none() || type_id == Some("") {
        if list.list.is_empty() && !list.categories.is_empty() {
            let is_douban = super::config_rules::is_douban_site(
                &site.key,
                &site.api,
                site.site_type,
            );
            let ids: Vec<String> = list.categories.iter().map(|c| c.id.clone()).collect();
            for fallback_id in super::config_rules::js_home_fallback_ids(is_douban, &ids) {
                let cat_args = vec![fallback_id.clone(), "1".to_string(), String::new()];
                match call(app, &key, &site.ext, "categoryContent", cat_args).await {
                    Ok(cat_data) => {
                        if let Ok(cat_list) = parse_vod_list(&cat_data, &site.name, 1) {
                            if !cat_list.list.is_empty() {
                                list.list = cat_list.list;
                                list.page_count = cat_list.page_count.max(1);
                                log::info!(
                                    "首页推荐为空，分类 {} 回退到 {} 条（站点 {}）",
                                    fallback_id,
                                    list.list.len(),
                                    site.name
                                );
                                break;
                            }
                        }
                    }
                    Err(e) => log::debug!("分类 {} 回退失败: {e}", fallback_id),
                }
            }
        }
    }
    Ok(list)
}

/// 通过蜘蛛搜索。
pub async fn search<R: Runtime>(
    app: &impl Manager<R>,
    site: &SiteConfig,
    spider_url: &str,
    keyword: &str,
) -> Result<VodList, String> {
    if !is_spider_site(site) {
        return Err("该站点不是蜘蛛站点".to_string());
    }
    let key = load_site(app, site, spider_url).await?;
    let data = call(
        app,
        &key,
        &site.ext,
        "searchContent",
        vec![keyword.to_string(), "1".to_string()],
    )
    .await?;
    parse_vod_list(&data, &site.name, 1)
}

/// 通过蜘蛛获取详情（选集/播放地址）。
pub async fn detail<R: Runtime>(
    app: &impl Manager<R>,
    site: &SiteConfig,
    spider_url: &str,
    id: &str,
) -> Result<VodList, String> {
    let key = load_site(app, site, spider_url).await?;
    let data = call(app, &key, &site.ext, "detailContent", vec![id.to_string()]).await?;
    // Some hardened sources return a minimal detail object without play fields.
    // Keep a bounded raw sample in the log so the next feedback can identify
    // whether the id is wrong or the source changed its response shape.
    if data.len() < 600
        || !(data.contains("vod_play") || data.contains("play_url") || data.contains("playList"))
    {
        let sample: String = data.chars().take(1200).collect();
        log::warn!(
            "detailContent 原始返回({}字节, id={}): {}",
            data.len(),
            id.chars().take(120).collect::<String>(),
            sample
        );
    }
    parse_vod_list(&data, &site.name, 1)
}

/// 通过蜘蛛解析播放地址。返回 playerContent JSON（含 flag/url/header）。
pub async fn play<R: Runtime>(
    app: &impl Manager<R>,
    site: &SiteConfig,
    spider_url: &str,
    flag: &str,
    id: &str,
    vip_flags: &[String],
) -> Result<Value, String> {
    let key = load_site(app, site, spider_url).await?;
    // 上游契约：playerContent(flag, id, vipFlags)，VIP 线路依赖订阅的 flags[]。
    let data = call(
        app,
        &key,
        &site.ext,
        "playerContent",
        vec![flag.to_string(), id.to_string(), vip_flags.join(",")],
    )
    .await?;
    let trimmed = data.trim();
    // 对齐上游：加固壳可能直接返回裸播放地址，而不是 JSON 契约。
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        serde_json::from_str(trimmed).map_err(|e| format!("播放地址解析失败: {e}"))
    } else if trimmed.is_empty() {
        Err("蜘蛛没有返回播放地址".to_string())
    } else {
        Ok(serde_json::json!({ "url": trimmed }))
    }
}

/// TVBox 原生配置中心：调用 `spider.action(action)` 并返回原始响应。
pub async fn action<R: Runtime>(
    app: &impl Manager<R>,
    site: &SiteConfig,
    spider_url: &str,
    action: &str,
) -> Result<String, String> {
    let key = load_site(app, site, spider_url).await?;
    call(app, &key, &site.ext, "action", vec![action.to_string()]).await
}

/// 把蜘蛛返回的 JSON 解析为 VodList（兼容 list/class 结构与 detailContent.folders）。
fn parse_vod_list(text: &str, source: &str, page: i32) -> Result<VodList, String> {
    let root: Value =
        serde_json::from_str(text.trim()).map_err(|e| format!("蜘蛛返回不是 JSON: {e}"))?;
    let mut list: Vec<Vod> = root
        .get("list")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|v| map_vod(v, source)).collect())
        .unwrap_or_default();
    // 网盘型加固源 detailContent 的 folders 是子目录（点击进分类而非详情）。
    if let Some(folders) = root.get("folders").and_then(Value::as_array) {
        for folder in folders {
            if let Some(mut v) = map_vod(folder, source) {
                if !v.is_folder() {
                    v.tag = Some("folder".to_string());
                }
                list.push(v);
            }
        }
    }
    // Upstream movie_parser.parseClasses: accept class/classes in array or object form.
    // Hardened sources (e.g. csp_AiNewHuaJuanGuard) return class as an object map.
    let categories = super::vod_parse::parse_categories(&root);
    let page_count = root
        .get("pagecount")
        .or_else(|| root.get("pageCount"))
        .and_then(Value::as_i64)
        .unwrap_or(1) as i32;
    Ok(VodList {
        list,
        categories,
        page,
        page_count,
    })
}

fn map_vod(item: &Value, source: &str) -> Option<Vod> {
    super::vod_contract::map_vod_item(item, source)
}
