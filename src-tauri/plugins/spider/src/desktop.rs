//! 桌面端 spider 插件实现（从已验证的 Kotlin Compose 桌面版移植）。
//!
//! 4 个命令全部桥接到内置 SpiderHost JVM：下载/转换站点 JAR → dex2jar →
//! unidbg 解包加固壳 → JSON-RPC 调 home/search/detail/play。随包资源（JRE17 +
//! shim/native/d2j/maven jar）由 CI 下载打包，首次使用释放到可写数据目录。

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::de::DeserializeOwned;
use tauri::{AppHandle, Manager, Runtime};

use crate::desktop_bridge::Bridge;
use crate::desktop_jar;
use crate::desktop_runtime::{self, Paths};
use crate::{models::*, Error, Result};

/// 全部可变状态用内部可变性，使 commands 可用 &self 调用（与移动插件契约一致）。
struct State {
    java: Option<PathBuf>,
    bridge: Arc<Bridge>,
    /// instance_key -> className（Tauri invoke 只带 instance_key，className 为空）
    instances: HashMap<String, String>,
    /// 当前 --serve 的 jar 列表（分号分隔）
    jar_list: String,
    /// 上次注入到加固壳的网盘凭据指纹。凭据变化时须重建 JVM：
    /// 加固壳在蜘蛛 init() 时把 Cookie 读进静态字段并缓存"未登录/已登录"，
    /// 长驻 JVM 不重启就不会重读磁盘上刚扫码写入的新 Cookie。
    cred_fingerprint: String,
}

pub struct Spider<R: Runtime> {
    paths: Paths,
    state: Mutex<State>,
    /// 保存句柄以便首次加载蜘蛛时触发 jvm 运行时按需下载与进度事件。
    app: AppHandle<R>,
    _marker: std::marker::PhantomData<fn() -> R>,
}

pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    _api: tauri::plugin::PluginApi<R, C>,
) -> Result<Spider<R>> {
    let data_dir = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
    // 先清掉上次运行遗留的 SpiderHost JVM：它们不会被 Windows 随父进程回收，
    // 各自占着 chunk/threadProxy 端口，累积后新 JVM 的 threadProxy bind 必失败
    // （夸克原画线路报「Java多线程启动失败: Address already in use: bind」）。
    crate::desktop_runtime::kill_stale_jvm(&data_dir);
    let paths = Paths::new(data_dir);
    // 首次释放随包运行时资源（shim/unidbg/dex2jar/maven），幂等。失败不致命，
    // 真正使用前 load_spider 会再尝试并给出明确错误。
    let _ = desktop_runtime::prepare_resources(app, &paths);
    Ok(Spider {
        paths,
        state: Mutex::new(State {
            java: None,
            bridge: Arc::new(Bridge::new(PathBuf::new(), String::new(), Vec::new())),
            instances: HashMap::new(),
            jar_list: String::new(),
            cred_fingerprint: String::new(),
        }),
        app: app.clone(),
        _marker: std::marker::PhantomData,
    })
}

impl<R: Runtime> Spider<R> {
    /// 首次使用时定位 JRE + 构造 classpath/JVM 参数（结果缓存到 state）。
    fn ensure_runtime(&self) -> Result<()> {
        let mut st = self.state.lock().map_err(|_| Error::Other("state lock poisoned".into()))?;
        if st.java.is_some() { return Ok(()); }
        // 新包不再内置 jvm 运行时：数据目录缺失时按镜像回退下载并解压。
        // 同步执行在 Tauri 命令线程池中，进度经 runtime://download 事件推送。
        crate::fetch::ensure_jvm(&self.app, &self.paths).map_err(Error::Other)?;
        let java = desktop_runtime::find_java_plain(&self.paths).map_err(Error::Other)?;
        let classpath = desktop_runtime::build_class_path(&self.paths);
        let d2j_cp = desktop_runtime::d2j_class_path(&self.paths);
        let args = desktop_runtime::jvm_args(&java, &self.paths, &d2j_cp);
        st.bridge = Arc::new(Bridge::new(java.clone(), classpath, args));
        st.java = Some(java);
        Ok(())
    }

    /// 当前 jar 集（含本次传入的原始 jar 转换产物 + 已缓存的 converted）。
    fn collect_jar_list(&self, incoming: &[String]) -> Result<String> {
        let java = {
            let st = self.state.lock().map_err(|_| Error::Other("lock".into()))?;
            st.java.clone().ok_or_else(|| Error::Other("JRE 未就绪".into()))?
        };
        let mut converted = desktop_jar::prepare_local_jars(incoming, &java, &self.paths);
        let mut all: Vec<String> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&self.paths.converted) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.ends_with(".jar") && !n.contains(".part") && !n.contains(".fixed") && !n.contains(".merged") {
                    all.push(e.path().to_string_lossy().into_owned());
                }
            }
        }
        for p in converted.drain(..) { if !all.contains(&p) { all.push(p); } }
        all.sort();
        all.dedup();
        Ok(all.join(";"))
    }

    pub fn load_spider(&self, payload: LoadSpiderArgs) -> Result<SpiderResult> {
        self.ensure_runtime()?;
        let jar_list = self.collect_jar_list(&payload.paths)?;

        let class_name = if payload.class_name.is_empty() {
            payload.instance_key.clone()
        } else {
            payload.class_name.clone()
        };
        {
            let mut st = self.state.lock().map_err(|_| Error::Other("lock".into()))?;
            st.instances.insert(payload.instance_key.clone(), class_name.clone());
            st.jar_list = jar_list.clone();
        }
        // 确保 JVM 以该 jar 集启动（jar 集变化时自动重启）。
        let bridge = {
            let st = self.state.lock().map_err(|_| Error::Other("lock".into()))?;
            st.bridge.clone()
        };
        if let Err(e) = bridge.ensure_started(&jar_list) {
            return Ok(SpiderResult {
                ok: false, data: String::new(), error: e, proxy_port: 0, debug: String::new(),
            });
        }
        // __warm__：预建蜘蛛实例（含 init(ext)），失败不阻断加载（某些蜘蛛无 init）。
        // 若 JVM 在 warm 中退出，自愈重建后重试一次。
        let warm_args = vec![payload.ext.clone()];
        let mut warm = bridge.call(&class_name, "__warm__", &warm_args, Duration::from_secs(90));
        if let Err(ref e) = warm {
            if Self::is_engine_dead_error(e) && self.restart_engine() {
                let nb = self.state.lock().map(|s| s.bridge.clone()).unwrap_or(bridge.clone());
                warm = nb.call(&class_name, "__warm__", &warm_args, Duration::from_secs(90));
            }
        }
        let (ok, error, pp) = match warm {
            Ok(r) if r.ok => (true, String::new(), r.proxy_port),
            Ok(r) => (false, r.data, r.proxy_port),
            Err(e) => (false, e, 0),
        };
        Ok(SpiderResult { ok, data: String::new(), error, proxy_port: pp, debug: String::new() })
    }

    /// 引擎自愈：常驻 JVM 意外退出后，复用 state 中已准备的 jar_list 重建桥
    /// （不重复下载/解包 JAR）。对齐 Kotlin AppState::restartEngineBlocking。
    /// 用 Mutex 串行化，避免并发请求同时拉起多个 JVM。
    fn restart_engine(&self) -> bool {
        let (bridge, jar_list) = {
            let st = match self.state.lock() { Ok(s) => s, Err(_) => return false };
            (st.bridge.clone(), st.jar_list.clone())
        };
        if bridge.is_alive() {
            return true; // 别人已重建
        }
        if jar_list.is_empty() {
            return false; // 还没准备过 jar，无法复用重建
        }
        log::warn!("[Spider] 解析引擎已退出，正在自动重启…");
        bridge.shutdown();
        match bridge.ensure_started(&jar_list) {
            Ok(()) => {
                log::info!("[Spider] 解析引擎自动重启成功");
                true
            }
            Err(e) => {
                log::warn!("[Spider] 解析引擎自动重启失败: {e}");
                false
            }
        }
    }

    /// 判断一次调用失败是否由 JVM 进程退出导致（触发自愈重试的信号）。
    fn is_engine_dead_error(err: &str) -> bool {
        err.contains("JVM 进程已退出")
            || err.contains("管道正在被关闭")
            || err.contains("os error 232")
            || err.contains("stdin 已关闭")
            || err.contains("JVM 桥未启动")
    }

    pub fn invoke(&self, payload: InvokeArgs) -> Result<SpiderResult> {
        let (bridge, class_name) = {
            let st = self.state.lock().map_err(|_| Error::Other("lock".into()))?;
            let cls = if payload.class_name.is_empty() {
                st.instances.get(&payload.instance_key).cloned().unwrap_or_default()
            } else {
                payload.class_name.clone()
            };
            (st.bridge.clone(), cls)
        };
        if class_name.is_empty() {
            return Ok(SpiderResult {
                ok: false, data: String::new(), error: "蜘蛛未加载（instance 不存在）".into(),
                proxy_port: 0, debug: String::new(),
            });
        }

        // 调用前发现进程已死：先自愈重建，再取新桥。
        let mut use_bridge = bridge;
        let mut need_retry = !use_bridge.is_alive();
        if need_retry && self.restart_engine() {
            use_bridge = self.state.lock().map(|s| s.bridge.clone()).unwrap_or(use_bridge);
            need_retry = false;
        }

        // 单次调用：JVM 在调用中退出 → 自愈后由外层重试一次。
        let call_once = |b: &Arc<Bridge>| -> std::result::Result<crate::desktop_bridge::Reply, String> {
            b.call(&class_name, &payload.method, &payload.args, Duration::from_secs(90))
        };
        let mut result = if need_retry {
            Err("JVM 进程已退出".to_string())
        } else {
            call_once(&use_bridge)
        };
        if let Err(ref e) = result {
            if Self::is_engine_dead_error(e) && self.restart_engine() {
                use_bridge = self.state.lock().map(|s| s.bridge.clone()).unwrap_or(use_bridge);
                result = call_once(&use_bridge); // 重试一次（对齐 Kotlin invokeSpiderOnce retried）
            }
        }

        match result {
            Ok(r) => Ok(SpiderResult {
                ok: r.ok,
                data: r.data.clone(),
                error: if r.ok { String::new() } else { r.data },
                proxy_port: r.proxy_port,
                debug: String::new(),
            }),
            Err(e) => Ok(SpiderResult {
                ok: false, data: String::new(), error: e, proxy_port: 0, debug: String::new(),
            }),
        }
    }

    pub fn sync_drive(&self, payload: SyncDriveArgs) -> Result<SpiderResult> {
        // 1:1 对齐上游 spider_env.sync()：加固壳不读 cookies.json，而是各自到固定位置取
        // Cookie（wex 读 files/TV/.quarkcookie、aowu 读 files/aowu/、prefs-shim 读
        // shared_prefs/seed.txt、Pizazz 读 tvbox-ext/TVBox/*.txt、TVBox 站点读 TVBox/*.txt）。
        // 只写 cookies.json 会导致扫码成功后壳仍报「还没有配置夸克 Cookie」。
        let cache = if payload.cache_dir.is_empty() {
            self.paths.spider_cache.clone()
        } else {
            PathBuf::from(&payload.cache_dir)
        };
        let _ = std::fs::create_dir_all(&cache);
        // 保留桥侧兼容读取。
        if let Ok(json) = serde_json::to_string(&payload.cookies) {
            let _ = std::fs::write(cache.join("cookies.json"), json);
        }
        // 多通道注入：data_dir 用数据目录根（TVBox 站点 cookie 落点），tmp 用系统临时目录。
        let data_dir = self.paths.root.clone();
        let tmp_dir = std::env::temp_dir();
        crate::drive_sync::sync_all(&cache, &data_dir, &tmp_dir, &payload.cookies, &payload.seed);

        // 凭据变化后必须重建 JVM：加固壳（wex/aowu 等）在蜘蛛 init(ext) 时把 Cookie
        // 读进静态字段并缓存"未登录"判定，长驻 JVM 不重启就不会重读刚写入的新 Cookie，
        // 于是扫码成功后 playerContent 仍回「还没有配置夸克 Cookie」。
        // 上游用一次性 JVM（每次取链新建进程）天然规避；桌面版是常驻桥，这里显式重建。
        // 指纹只在真正变化时触发，正常播放不会重启，避免拖慢取流。
        let fingerprint = Self::credential_fingerprint(&payload.cookies, &payload.seed);
        {
            let mut st = match self.state.lock() { Ok(s) => s, Err(_) => return Ok(SpiderResult {
                ok: true, data: String::new(), error: String::new(), proxy_port: 0, debug: String::new(),
            }) };
            let prev = st.cred_fingerprint.clone();
            // 首次调用且无任何凭据：仅记录基线，不重启（此时 JVM 多半还没起来）。
            let no_creds = payload.cookies.is_empty() && payload.seed.is_empty();
            let changed = !prev.is_empty() && prev != fingerprint;
            st.cred_fingerprint = fingerprint;
            if changed && !no_creds {
                // 关掉旧 JVM 并清空已缓存的蜘蛛实例；下一次 load_spider/play 会走
                // ensure_started 重建 JVM、重新 __warm__/init，从而读到新 Cookie。
                st.bridge.shutdown();
                st.instances.clear();
                log::info!("[Spider] 网盘凭据已变化，重启解析引擎以重新读取 Cookie");
            }
        }

        Ok(SpiderResult { ok: true, data: String::new(), error: String::new(), proxy_port: 0, debug: String::new() })
    }

    /// 由 cookies + seed 计算稳定指纹（BTreeMap 排序，避免 HashMap 迭代顺序抖动）。
    fn credential_fingerprint(
        cookies: &HashMap<String, String>,
        seed: &HashMap<String, String>,
    ) -> String {
        let mut sorted: Vec<(&String, &String)> = cookies.iter().chain(seed.iter()).collect();
        sorted.sort_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.cmp(b.1)));
        let mut hasher = DefaultHasher::new();
        for (k, v) in sorted {
            k.hash(&mut hasher);
            v.hash(&mut hasher);
        }
        format!("{:016x}:{}", hasher.finish(), cookies.len() + seed.len())
    }

    pub fn unload(&self) -> Result<SpiderResult> {
        let bridge = {
            let st = self.state.lock().map_err(|_| Error::Other("lock".into()))?;
            st.bridge.clone()
        };
        bridge.shutdown();
        if let Ok(mut st) = self.state.lock() { st.instances.clear(); }
        Ok(SpiderResult { ok: true, data: String::new(), error: String::new(), proxy_port: 0, debug: String::new() })
    }

    pub fn proxy_port(&self) -> i32 { 0 }
}
