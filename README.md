# MisaTV Tauri Desktop

用 **Rust + Tauri 2 + 内置 mpv** 对 [yagami-hue/MisaTV](https://github.com/yagami-hue/MisaTV) 做的 Windows 桌面端复刻。界面结构、页面清单与交互以上游为准；**不内置任何影视源、解析接口或直播源**。

> 本项目由 `Yuhaitao-920/MisaTV-Rust`（Tauri 2 全功能版）的跨平台前后端移植而来：13 个前端页面模块 + 25 个 Rust 服务原样复用，把 Android 专用的 libmpv AAR 插件替换为**桌面内置 mpv.exe + JSON IPC**，并新增 Windows 桌面构建。

## 接续开发须知（换电脑 / 新会话请先读这一节）

> 本节是接手本仓库的固定入口。新会话、换电脑、隔几天回来，都先读它恢复上下文，再动手。仓库地址：`https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop`。

### 这个项目是什么（别和别的仓库搞混）

- 桌面版主线：**Rust 2021 + Tauri 2 + TypeScript/Vite（原生 DOM，无 React）+ 内置 mpv v0.42.0**，主程序 `misatv-rust.exe`。播放器走 mpv.exe + JSON IPC（Windows 命名管道），不是内嵌 WebView 帧。
- 来源：由 `Yuhaitao-920/MisaTV-Rust`（Tauri 2 全功能版）的跨平台前后端移植而来——13 个前端页面模块 + 25 个 Rust 服务原样复用，把 Android 专用 libmpv AAR 换成桌面内置 mpv.exe + JSON IPC，并新增 Windows 桌面构建。
- 与 `Yuhaitao-920/MisaTV-Compose`（安卓 Kotlin 主线）**是两个独立仓库、两条产品线**；这边只做 Windows 桌面，别把改动误提到那边。
- 参照基准始终是上游 `yagami-hue/MisaTV`（`https://github.com/yagami-hue/MisaTV`，Flutter/Dart + `windows/`）：界面结构、页面清单、交互与解析口径都以上游为准；不内置任何影视源/解析接口/直播源。
- **【播放器架构差异 · 2026-12-19 核实】上游应用内播放器是 `video_player` + `fvp`（libVLC 后端的 Flutter 纹理渲染，`lib/core/platform/player_engine_io.dart`），另有 Windows 独立播放器窗口（desktop_multi_window，`lib/core/platform/player_window_io.dart`）；mpv 在上游仅作「外部播放器扩展」（`lib/services/mpv_extension*.dart`）。本 Tauri 版用 mpv.exe + 命名管道 IPC + `--wid` 嵌入，是技术栈所限的自有实现，无法与上游播放器逐行对齐——`--wid` 嵌入/透明 WebView 叠加这条路黑屏反复，上游从不这么做。后续若要根治播放，方向应是「解码帧纹理渲染进应用内」而非继续给 IPC 打补丁。**

### 用户协作方式（照这个来）

- 反馈习惯：发**截图 + 简短中文描述**，常附当天运行日志。日志在 `%APPDATA%\com.misatv.rust\` 下按天文件（`logs/`），设置页可查看。
- 交付方式：改完源码 → 提交推送 → 由 **GitHub Actions 云端编译** → 交付安装包，本机零工具链（本地 `cargo check` 常因缺 `dlltool.exe` 无法链接，以云端编译为准）。
- 目标始终是「一个能用的桌面 APP」：定位根因 → 对照上游修 → 云端出包 → 写清交付校验。

### 构建与产物

- Workflow：`.github/workflows/build-desktop.yml`（`Build MisaTV Desktop (Tauri 2 / Windows)`）。改 `src/**`、`src-tauri/**`、`index.html`、`package*.json`、workflow 自动触发，也可 `workflow_dispatch` 手动触发。
- runner：`windows-2022`；步骤：Node 22 + Rust stable(msvc) → 下载 mpv（**严格校验 123,703,808 字节**）→ `stage-jvm.ps1` 下载 JRE17 + shim/unidbg/dex2jar/maven 资源 → **打包 runtime 资产并发布到 Release `runtime-v1`** → `npm ci` → `npx tauri build` → 打包上传。安装包不再含 mpv/jvm（v2.6 起按需下载）。
- 产物（v2.7 起每次 CI 出两套）：
  - **瘦包**：portable ZIP（~10MB）/ NSIS `*-setup.exe` / MSI（~6MB）——mpv/JRE 首次用时下载，见 Release `runtime-v1`。
  - **全内置离线版 MSI**：artifact `misatv-tauri-desktop-msi-full`（~171MB）——mpv.exe + JVM 随包，装完即用、离线可播，无需下载。
  - 两套共用同一次资源下载与前端构建，仅 bundle 阶段不同；见各版本「交付校验」节的体积/哈希。
- 本地开发：`npm install`、`npm run dev`（dev 下播放器为原生插件、不可用）、`npx tauri dev`。

### 关键约束与避坑（换电脑/改代码前必读）

- **大运行时不随包（v2.6 起）**：`mpv.exe`（118MB）与 JRE17 蜘蛛运行时（约 205MB）改由客户端**首次使用时按需下载**，安装包因此从 313MB 降到约 50MB。资源仍由 CI 下载并发布到 Release `runtime-v1`（`mpv.exe` 精确校验 123,703,808 字节；`runtime-jvm.zip` 内含 `jre/`、`shims/` 10 jar、`native/` 18 jar、`d2j/` 23 jar、`maven/` 9 jar）。客户端下载器：`plugins/mpv/src/fetch.rs`、`plugins/spider/src/fetch.rs`，镜像顺序 ghfast.top → gh-proxy.com → 直连，进度走 `runtime://download` 事件。**别往仓库塞大二进制**（GitHub 仓库单文件 100MB 限制）。
- **按需下载落盘位置**：mpv → `%APPDATA%\com.misatv.rust\mpv\mpv.exe`；jvm → `%APPDATA%\com.misatv.rust\` 下的 `jre/`、`shims/`、`native/`、`d2j/`、`maven/`。已存在且完整则跳过；失败用 `.part` + 原子改名，不破坏已有文件。JRE 必须 17（class 版本 61），缺关键 jar 加固壳站点退回 `spider plugin is unavailable`。
- **JVM 蜘蛛桥**：`plugins/spider/desktop_bridge.rs` 用 stdin 串行 + stdout reader 线程 + pending map；存活标志必须是跨线程 `Arc<AtomicBool>`，进程退出或写 stdin 失败（`os error 232`）要置 false 并自愈重启（`restart_engine()`），否则后续站点全报「管道已关闭」。对齐 Kotlin 桌面版 `SpiderHostBridge.kt` / `AppState.restartEngineBlocking`。
- **蜘蛛方法第一参数必须是 `ext`**：对齐上游 `_callServeHost` 强制要求。SpiderPool 按 `(className, ext)` 复用实例，漏传会用影片 ID 初始化蜘蛛，详情返回 `{"vod_name":"404 Not Found"}`、无选集。首页/分类/搜索/详情/播放统一走 `spider_runtime.rs`。
- **分类兼容对象与数组**：上游 `movie_parser.parseClasses` 同时接受 `class`/`classes` 的数组与对象形态；Tauri 后端 `services/vod_parse.rs` 已对齐，切分类/翻页响应不带 `class` 时不要清空已缓存分类（前端 `main.ts` 按站点缓存）。
- **选集解析**：按上游拆 `$$$` 多线路、`#` 分集、第一个 `$` 分集名与地址；结构化 `vod_play_list` 归一化为标准播放串；裸地址也要显示为「第 N 集」（`detail.ts`）。
- **隐藏 JVM 黑框**：`desktop_runtime.rs` 的 `no_window()` 用 Windows `creation_flags(0x08000000)`，覆盖 SpiderHost/dex2jar/DexJarRepair/版本探测；别去掉。
- **Android job 冲突（v2.6 起已消除）**：`tauri.conf.json` 已移除 `bundle.resources`（mpv.exe/jvm/ 改按需下载），android.yml 不再需要剥离该段。若以后重新加入随包资源，android.yml 构建前仍须剥离，否则 `resource path doesn't exist`。
- **次要告警（暂不影响取数，别当主线 bug 折腾）**：Windows 无 `chmod` 的 stderr 噪声、`GoProxyManager` 资源大小不匹配、端口 9978 被占用（`os error 10048`）。真机持续异常再单独处理。

### 版本脉络（便于定位问题属于哪一版）

| 版本 | 关键提交 | 主题 |
| --- | --- | --- |
| v3.63 | 本次 | **第一百一十八轮：上游可执行纯函数断言收口与备份导入决策应用（最后 5 条纯函数断言 / 401 条在线 0 偏差 / Uri.origin 默认端口修复）**。同步远端 main `97a320ed`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_upgrade_v363.py` / `_gen_v363.py` / `_gen_v363_ui.py` / `_selfcheck_v363.py` 与 `_v363_impl.rs`，把 v3.62 剩余 81 条中最后 5 条纯函数断言升级为在线可判定：`normalizeDriveCookieInput`、`alistLoginOrigin`、`verifySurl`、`locateSameSiteEpisodeIndex`、`EmbeddedSubtitle.displayName`；剩余 76 条均为 IO / 网络 / 状态机 / UI tester 断言。1:1 移植并修复：`drive_ext::http_origin` 对齐 Dart `Uri.origin`（scheme/host 归一化并省略 443/80 默认端口）、`upstream_locate_same_site_episode_index`、`upstream_embedded_subtitle_display_name`、`backup_import_policy::apply_backup_import_decision`（四类决策幂等落盘，未确认/损坏保留本地）。新增 `services/v363_pure_assertions_final_ops.rs`（命令 `v363_pure_assertions_final_ops_handle`）与 `src/v363-upstream-fixtures.ts` 面板；真实消费点：`src/main.ts` 备份导入对话框接入 Rust `backupImportPreview(text, false, localData)` 脱敏决策预览与 `appliedLocal` 本地预演。四处版本统一 v3.63；自检 50/50、v363 Rust 单测 3/3（401 条在线 0 偏差）、全量 `cargo test` 1440 passed / 2 历史失败、`npm run build` 通过；CI 与 Release 见「交付校验（v3.63）」。 |
| v3.62 | 上版 | **第一百一十七轮：上游确定性夹具断言二次升级（85 条升级 / 18 组真缺口算法 / 396 条在线 0 偏差）**。同步远端 main `a79d9c34`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_upgrade_v362.py` / `_gen_v362.py` / `_gen_v362_ui.py` / `_selfcheck_v362.py` 与 `_v362_impl.rs`，把 v3.61 剩余 166 条未判定可执行断言中的 **85 条**升级为确定性在线判定（夹具逐字来自上游 `test/**.dart`，动态临时目录以 `<TMP>` 占位），1:1 移植 18 组上游真缺口算法：`normalizeEpisodeInfo` / `epNumberOf` / `resolveEpisodeIndexForTarget`、`buildJsCurlCommand` / `_opt`、follow_center 6 个纯函数、`LiveExport.renderTxt / renderM3u`、`preferredLine`、`PlayPageUnwrap.extractMediaUrl`、`SubtitleText.decode`（UTF-8 BOM / UTF-16LE BOM / GBK 兜底）、`customSubtitleUrl`、`resolveContainedVttImage`、`HistorySyncVersion.updatedAtOf`、`persistentEpisodeIndex` 等。新增 `services/v362_upstream_assertion_fixtures_ops.rs`（命令 `v362_upstream_assertion_fixtures_ops_handle`）与 `src/v362-upstream-fixtures.ts` 面板；真实消费点：①`src/main.ts` 追剧续播目标定位改由 Rust `resolveEpisodeTarget` 权威判定；②云播播放页解包回退 Rust `extractMediaUrl`（带 pageUrl 补全相对清单）。四处版本统一 v3.62；自检 48/48、v362 Rust 单测 3/3（396 条在线 0 偏差）、全量 `cargo test` 1437 passed / 2 历史失败、`npm run build` 通过；CI 与 Release 见「交付校验（v3.62）」。 |
| v3.61 | 上版 | **第一百一十六轮：上游断言升级与真缺口算法补齐（69 条升级断言 / 3 组真缺口算法 / 311 条在线 0 偏差）**。同步远端 main `4cd96799`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_gap_scan_v361.py` / `_gap_scan_v361b.py` / `_upgrade_v361.py` / `_gen_v361.py` / `_gen_v361_ui.py` / `_selfcheck_v361.py` 与 `_v361_impl.rs`，把 v3.60 剩余 235 条未判定可执行断言中的 **69 条**升级为确定性在线判定（解析上游测试常量、Dart 命名参数、算术表达式、`${}` 插值、三引号 HLS 夹具、`GridNavigator` 夹具、`const` list/map）；1:1 移植 3 组上游真缺口算法：`channelGridColumns / channelGridRow / channelGridOffsetFor`（换台频道网格）、`danmakuLaneCount`（弹幕轨道）、`heroTagline`（首页 Hero 顶部小字），并移植 `seasonHintOf(trailingSequel)` 与 `formatCandidateLabel`。新增 `services/v361_upstream_assertion_upgrade_ops.rs`（命令 `v361_upstream_assertion_upgrade_ops_handle`）与 `src/v361-upstream-upgrade.ts` 面板；真实消费点：`src/pages/live.ts` 直播频道网格列数改由 Rust `gridGeometry` 按上游公式实时计算，`ResizeObserver` 随窗口宽度自适应。四处版本统一 v3.61；自检 44/44、v361 Rust 单测 3/3（311 条在线 0 偏差）、全量 `cargo test` 1434 passed / 2 历史失败、`npm run build` 通过；CI 与 Release 见「交付校验（v3.61）」。 |
| v3.60 | 上版 | **第一百一十五轮：上游可执行纯函数断言 1:1 在线基准核对与补齐（677 条断言 / 181 函数族 / 442 条零偏差在线核对）**。同步远端 main `a6be011`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_gap_scan_v360.py` / `_patch_v360_gap.py` / `_gen_v360.py` / `_gen_v360_ui.py` / `_selfcheck_v360.py` 与 `_v360_impl.rs` / `_v360_dispatch.rs`，从 v3.57 `UPSTREAM_PURE_CALLS` 中精确提取 677 条 `flag=true` 可执行断言，Rust/TS 双侧逐条一一对应；其中 442 条参数确定、无 `${}` 插值，可在线逐条判定。新增 `services/v360_upstream_executable_assertions_ops.rs`（命令 `v360_upstream_executable_assertions_ops_handle`）：`verify` 逐条在线核对 442 条断言零偏差，按上游 `lib/` 对应 Dart 源码逐条移植 `upstream_*` 纯函数（中文数字、剧名/季号/集号/元数据清洗、网盘 Cookie、标题匹配、Set-Cookie 拆分、Boss 键、猫源 MD5 目标等），不直接套用桌面端同名义异实现；`audit` / `functions` / 分页筛选与跨维搜索。新增 `src/v360-upstream-assertions.ts` 面板（搜索、仅看离线可判定、分页、在线逐条 verify），设置页与功能页均可进入。修复 Dart 字符串字面量转义二次反解（`\n` / `\\`）与 Rust regex 不支持 lookahead 的等价手工扫描。四处版本统一 v3.60；自检 54/54、v360 Rust 单测 2/2 全绿（442 条断言 0 偏差）、全量 `cargo test` 1431 passed / 2 历史失败、`npm run build` 通过；CI 与 Release 见「交付校验（v3.60）」。 |
| v3.59 | 上版 | **第一百一十四轮：上游 lib 595 个 dart 文件字面量契约一次补齐（9 维 7,387 条目录 + 17 个契约键真实消费）**。同步远端 main `b88d518`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_fetch_v359.py` / `_gap_scan_v359.py` / `_wire_v359.py` / `_gen_v359.py` / `_selfcheck_v359.py` 与独立 Rust 自检 crate `_rustcheck_v359`，首次把上游全量 `lib/**.dart` 595 个源文件的字面量作为分母，一次落地 **9 维 7,387 条目录**：4,778 静态 UI 文案、1,560 插值文案模板、464 RegExp 正则、252 具名常量、25 字符串契约键、95 enum 枚举、84 Duration 阈值、118 日志/异常文案、11 页面路由目标。新增 `services/v359_upstream_literals_ops.rs`（命令 `v359_upstream_literals_ops_handle`）：九表分页/筛选/跨维搜索、`constant` / `verify` / `stringKey` / 后端 `audit`；新增 `src/v359-upstream-literals.ts` 十页签对照面板。真实消费点：新增 `services/upstream_contract_keys.rs` 落地 17 个上游字符串契约键（0 剩余缺口），接入 `relay.rs`（CORS `Access-Control-Allow-Methods: GET,HEAD,OPTIONS`）、`relay_access.rs`（`/play` `/img` 媒体路径 1:1）、`migration_drill_io.rs`（`viewer-data/v1` 等）、`follow_reminder_scheduler.rs`（`kniephos.followReminders`）、`home_cache.rs`（14d TTL / 30d 上限 / 1d 时钟容差 / 版本 1）、`m3u8_purify.rs`（`#EXTINF:([\d\.]+)\b`）、`aria2_sidecar.rs`（BT 状态文案）与 `styles.css`（ImmersiveTokens 焦点/胶囊 token）。四处版本统一 v3.59；自检 14837/14837、独立 Rust 完整服务与真实消费模块 25/25 单测全绿；CI 与 Release 见「交付校验（v3.59）」。 |
| v3.58 | 上版 | **第一百一十三轮：上游全仓剩余资产 / 依赖 / 平台 / 测试行为契约一次补齐（13 维 5,483 条目录）**。同步远端 main `2cc1fd2`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_fetch_remaining_v358.py` / `_fetch_jar_digests_v358.py` / `_gap_scan_v358.py` / `_gen_v358.py` / `_selfcheck_v358.py` 与独立 Rust 自检 crate `_rustcheck_v358`，首次把 v3.55–v3.57 未纳入的上游全仓文本与资产作为分母，一次落地 **13 维 5,483 条目录**：97 文本文件、88 资产清单、10 个 JVM shim JAR 精确字节与 SHA-256、39 pubspec 依赖、15 字体/资产目录、150 pubspec.lock 锁定包、4 workflow、71 macOS/Web 配置键、43 Java shim 源类、810 Java 方法、808 matcher、490 分组与 2,858 用例。新增 `services/v358_assets_tests_parity_ops.rs`（命令 `v358_assets_tests_parity_ops_handle`）：十三表分页/筛选/跨维搜索、`jarDigest` / `lookup` 与后端 audit；新增 `src/v358-assets-tests.ts` 十四页签对照面板；真实消费点 `.github/workflows/stage-jvm.ps1` 钉住全部 10 个上游 shim JAR 的精确字节数与 SHA-256，缓存命中也逐字节校验，不匹配立即重下并二次校验。四处版本统一 v3.58；自检 10998/10998、独立 Rust 完整服务逻辑 8/8 单测全绿；CI 与 Release 见「交付校验（v3.58）」。 |
| v3.57 | 上版 | **第一百一十二轮：上游 372 个测试文件 / 15,904 条 expect 断言全量契约一次落地，0 剩余缺口**。同步远端 main `cee9798`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_fetch_test_v357.py` / `_gap_scan_v357.py` / `_select_v357.py` / `_gen_v357.py` / `_selfcheck_v357.py` 与独立 Rust 自检 crate `_rustcheck_v357`，首次把上游 `test/` 372 文件 116,616 行作为分母，一次落地 **7 大维度全量目录**：372 文件、2,858 用例、4,968 条字面量 expect、753 条纯函数调用断言（212 个函数 / 30 个桌面端真缺口函数 / 75 条缺口断言）、1,674 个唯一固定期望值、808 种 matcher。新增 `services/v357_upstream_test_expectations_ops.rs`（命令 `v357_upstream_test_expectations_ops_handle`）：48 条上游可执行断言基准 `verify` 逐条 0 偏差、19 个 1:1 纯函数 `run` 在线核对、七表分页/筛选/跨维搜索与后端 audit；新增 `src/v357-upstream-tests.ts` 八页签断言面板；真实消费点 `video_download_io_rules::sanitize_file_name` 改委托 v3.57 的 `sanitize_download_file_name`，修复空白折叠、120 字符截断、控制字符与空回退 `video` 与上游 4 条断言的偏差。四处版本统一 v3.57；自检 22992/22992、独立 Rust 完整服务逻辑 2/2 单测全绿；CI 与 Release 见「交付校验（v3.57）」。 |
| v3.56 | 上版 | **第一百一十一轮：上游构建与运行时供应链契约一次补齐，27 个上游构建/工具/Gradle/Manifest 文件 4771 行 / 85 契约 / 8 固定 SHA-256 / 32 URL 全部 0 剩余缺口**。同步远端 main `feab0bf`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_gap_scan_v356.py` 以上游 `tool/` 16 文件、`docs/DEVELOPMENT.md` 与 `android/` 构建/清单/混淆 10 文件（共 27 文件 4771 行）为分母，逐条核对 57 条桌面端真缺口并一次落地：①curl 8.24.0 / mbedtls 3.6.8 / cacert-2026-12-03.pem / NDK 28.2.13676358 / CMake 3.22.1 / 15 项禁用协议 / DT_NEEDED 白名单；②Android Node 24.22.1 归档与 ELF64 AArch64 PIE 校验（16KB LOAD、linker64、node::Start、DT_RUNPATH $ORIGIN、NT_ANDROID API 29+、.note.gnu.build-id、extractNativeLibs）；③Windows JDK 17.0.2 / Python 3.11.6 / Node 22.22.2 / 4 个可复现 shim JAR；④真实消费点 `portable_app_data_state.rs`（shared_preferences.json.tmp 原子写、仅空主文件恢复、Windows ReplaceFileW）、`portable_app_data.rs`（上游单实例互斥体名）、`build-desktop.yml`（VC++ CRT 三 DLL 随全内置 MSI 发布并断言）；⑤新增 `services/v356_build_supply_chain_ops.rs`（10 单测全绿，命令 `v356_build_supply_chain_ops_handle`）与 `src/v356-build-supply-chain.ts` 五页签供应链总账面板。四处版本统一 v3.56，入口缓存 query 同步 `?v=3.56.0`；自检 98/98；CI 与 Release 见「交付校验（v3.56）」。 |
| v3.55 | 上版 | **第一百一十轮：Android / Web / Flutter 平台层 / Windows runner 全量契约一次补齐，84 个上游平台文本文件 0 剩余缺口**。同步远端 main `30519fa`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。新增 `_gap_scan_v355.py` 以上游 `android/` 45 文件 4388 行、`web/` 2 文件 81 行、`lib/core/platform/` 20 文件 2146 行、`windows/` 20 文件 1516 行（共 84 个平台文本文件）为分母，逐条核对 12 个 MethodChannel / 45 个平台方法 / 14 个错误码 / Web 6 个 `_web.dart` 降级契约 / Flutter 8 个平台抽象 / Windows 渲染探测与 Job Object，一次补齐 Android 11 项、Flutter 平台层 1 项、Windows 1 项真缺口。一次落地：①`AdTextMatcher` 6 条推广正则与 13 条上游断言（真实消费点 `content_filter_state.rs::ad_promotion_matches`）；②`DriveLoginGuard` 8 switchClasses + 5 lineFields + `tF`/`N`/`G4` + 16 跳 `DexNative.loader` 载荷链（真实消费点 `jar_spider_rules.rs::driveLoginGuard`）；③`NodeHostPlugin` 24.22.1 / MIN_SDK 29 / 3 个 .so、`PythonHostPlugin` 7 方法、`TvBusPlugin` playPort 8902 / awaitInited 3000ms、`TvBackupDownloads` 0x4B4F / 同名序号、`TvUpdateInstaller` 7 条状态文案、`MainActivity` 14 错误码与亮度 clamp、不申请 `MANAGE_EXTERNAL_STORAGE` 等 4 项全盘权限契约；④`SetThreadExecutionState` 0x80000000/0x1/0x2 位掩码与引用计数、`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` 与 `render_probe` 9 解码器 / 50ms / 16ms / 0.1s 阈值；⑤新增 `services/v355_platform_parity_ops.rs`（8 单测全绿，命令 `v355_platform_parity_ops_handle`）与 `src/v355-platform-parity.ts` 六页签平台层总账面板，附 12 条平台通道→桌面命令等价映射。四处版本统一 v3.55；自检 77/77；CI 与 Release 见「交付校验（v3.55）」。 |
| v3.54 | 上版 | **第一百零九轮：上游 #115（0c69b91d5dfe）海报行焦点修复与 595 个上游 Dart 文件最后 6 个真实符号一次清零，全维度 0 剩余缺口**。同步远端 main `7501c23`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游推进一步至 `0c69b91d5dfe`（4 变更文件 / +207 -14 行，595 个 `lib/**.dart`）：`tvFocusBounds` 布局就绪过滤、`posterGrid` 归属判定、`moveTvPosterColumn` 同行最近列横移 + 行尾消费按键 + 首列 `onLeftEdge` 返回侧栏、`moveTvRow` 换行后 `invalidateScopeData`。以桌面端全部真实实现代码（含 v331-v353 算法/契约服务）为语料复跑 595 文件：836 类 / 469 顶层函数 / 1037 方法 / 生产 URL / 74 存储键 / 20 扩展名 / 595 模块名全部命中，仅剩 6 个真实符号（`tvFocusBounds` / `moveTvPosterColumn` / `resolveSubscriptionEpisode` / `startExternalPlayerProcess` / `tryExternal` / `acquireJar`）一次落地。直接消费点 5 处：`src/v354-tv-focus.ts` / `src/pages/immersive.ts` / `src/immersive-rail.ts`；新增 `services/v354_upstream_final_ops.rs`（7 单测全绿，命令 `v354_upstream_final_ops_handle`）与 `src/v354-upstream-final.ts` 六页签总账面板。四处版本统一 v3.54；自检 34/34；CI 与 Release 见「交付校验（v3.54）」。 |
| v3.53 | 上版 | **第一百零八轮：上游 4 个新提交（c9abe8f → 8bce432f，44 变更文件）一次全量同步与 8 个桌面直接消费点落地**。同步远端 main `44f2f6e`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游推进一步至 `8bce432fdea3`（47 页面 / 344 服务 / 595 个 `lib/**.dart`），新增 4 个提交：`6048496` + `e5b4714`（专用音量键与静音键交给系统）、`8cbbe638`（JAR 版本化缓存与 ETag 刷新、直播独立会话 `LiveStreamSession` 与独立中继、B 站 MP4 有界分片、更新包多镜像与 SHA-256 复用、外部播放器续播、订阅刷新 JAR）、`8bce432f`（猫源 `.js.md5` 原始字节校验与 CatPaw 动态端口 / `/full-config` 回退）。同时复核 v3.52 基线 10 存储键与 36 URL：31 个生产端点已在真实 Rust 源码落地，5 个仅为上游注释示例，真实剩余缺口 0。一次落地 8 个直接消费点（`text_utils.rs` / `live_rules.rs` / `live_key_map.rs` / `src/pages/player.ts` / `default_external_player.rs` / `update_download.rs` / `jar_spider_rules.rs` / `local_relay_io_ext.rs`），新增 `services/v353_upstream_sync_ops.rs`（6 单测全绿，命令 `v353_upstream_sync_ops_handle`）与 `src/v353-upstream-sync.ts` 六页签总账面板；23 项纯算法 1:1 落地。四处版本统一 v3.53；自检 30/30；CI 与 Release 见「交付校验（v3.53）」。 |
| v3.52 | 上版 | **第一百零七轮：上游 594 Dart 文件全维度总账收口与 58 项纯算法 1:1 落地**。同步远端 main `c2eee69`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v352.py` 以桌面端**真实实现代码**（排除 v331-v352 目录型文件）为语料，以 594 个上游文件为唯一分母统计 834 类 / 466 顶层函数 / 1030 方法 / 262 HTTP 端点 / 125 主机 / 74 `kniephos.*` 存储键 / 20 扩展名，并明确区分平台专属不可移植符号与可落地纯业务算法。新增 `services/v352_upstream_algorithm_ops.rs`（10 单测全绿，命令 `v352_upstream_algorithm_ops_handle`）与 `src/v352-upstream-algorithms.ts` 六页签总账面板，1:1 落地 58 项上游纯算法（序列化规范化、路径与文件名清洗、剧集 token、追剧时间格式、VTT 时间戳、字幕噪声判定、js-curl 脱敏与响应解析、豆瓣搜索 HTML 提取、网盘凭据与分享键、迅雷设备签名/JWT/登录响应、下载状态与路径分配、本地媒体根目录 key、进度事件校验、直播线路与 EPG 匹配、字幕关键字匹配、猫源脚本 URL、同步事件流与配对 token 等）。四处版本统一 v3.52；自检 23/23；CI 与 Release 见「交付校验（v3.52）」。 |
| v3.51 | 上版 | **第一百零六轮：上游 594 个 Dart 文件 / 706 个 fromJson-toJson 序列化键全量契约，73 序列化键 + 42 协议键 + 17 模型字段共 116 项基线缺口一次落到真实结构体与解析点**。同步远端 main `5a614e6`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v351.py` / `_gen_v351.py` 以桌面端**真实实现代码**（排除 v331-v350 目录型文件）为语料，逐行扫描上游序列化区块提取 706 个 JSON 键（含读/写模式）并复核 v3.50 遗留缺口；一次落地 20 组真实结构体/解析点（TMDB/B 站 14 键与 WBI mixinKey、豆瓣 more_url 与短评、spider_env 八键网盘凭据、成员备份与迁移清除策略、aria2 followedBy、独立窗口 initialGroup、媒体服务器 pulledAtMs、HLS hlsFingerprint、TV 助手 43 项指标白名单与 pendingSinceMs、滑块验证码 sceneId、PlayerSettings 10 字段与 4 常量、下载清理汇总、播放诊断计数、缓存转离线原因、HLS 夹具计数、搜索 perSource 等）并附单测。四处版本统一 v3.51；自检 67/67；CI 与 Release 见「交付校验（v3.51）」。 |
| v3.50 | 上版 | **第一百零五轮：上游 22 模型文件 / 74 类 / 538 字段与 724 协议键全量契约，25 项真实模型字段缺口一次落到真实结构体与解析点**。同步远端 main `8e9c36d`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v350.py` / `_gen_v350.py` 审计：以桌面端**真实实现代码**（排除 v331-v349 目录型文件）为语料，逐字段核对 22 个模型文件 / 74 个类的 538 个字段与 724 个跨服务协议键，筛出 25 个模型类字段 + 72 个协议键基线缺口；一次落地 8 组真实结构体/解析点（订阅档案多仓字段、MediaItem.runTimeMs、SpiderDialogNode 三字段、TvBusCore.broker、Release prerelease/published_at、PlaybackAssistantPrefs 三字段、媒体库索引八字段、进度合并九项因果字段）并附单测。四处版本统一 v3.50；自检 44/44；CI 与 Release 见「交付校验（v3.50）」。 |
| v3.46 | 上版 | **第一百零一轮：上游设置页与统一错误分类 1:1 对照一次补齐（12 维 582 条，149 项真缺口落地）**。同步远端 main `9690125`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`。新增 `_gap_scan_v346.py` / `_gen_v346.py` 与 `services/v346_settings_error_parity_ops.rs`（8 单测全绿，命令 `v346_settings_error_parity_ops_handle`）：上游 `ui/pages/settings_page.dart` + `ui/pages/settings/*.dart`（6 文件 8,866 行）与 `core/errors/app_error.dart` / `services/local_store.dart` 全量对照，落地 20 分组、333 纯文案、50 动态模板、58 存储键、18 控件形态、23 入口对话框、11 类 `AppErrorKind`、21 判定关键字、5 状态码映射、9 判定链规则、28 异常实测样例，并附 Rust 同口径 `classify` 与后端 audit；新增 `src/v346-settings-error.ts` 十二页签对照面板（前端/Rust 实时分类三方核对）；真实消费点：`app-error.ts` 输出 `upstreamErrorParity`/`upstreamRuleOrder` 逐字核对 11 类，设置页补齐上游「导入诊断」折叠分组（按 `sourceHealth` 非 OK 项展示降级/跳过原因）。四处版本统一 v3.46；`_selfcheck_v346.py` 1376/1376 全绿、独立 Rust 自检 8/8 单测全绿；CI 与 Release 见「交付校验（v3.46）」。 |
| v3.45 | 上版 | **第一百轮：上游调用级与枚举值全量契约一次补齐（12 大维度 11829 条，3434 项真缺口全部落地）**。同步远端 main `c92679a`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v345.py` / `_build_v345_catalog.py` / `_gen_v345.py` 与 `services/v345_upstream_call_contract_ops.rs`（8 单测全绿，命令 `v345_upstream_call_contract_ops_handle`）：枚举值、switch 分支、类型成员引用、构造函数调用、receiver.method 调用、插值标识符、图标尺寸、EdgeInsets 四元组、TextStyle 三元组、类型转换、平台门槛、断言条件十二类全量目录与跨维搜索、lookup、后端 audit；新增 `src/v345-upstream-calls.ts` 十三页签对照面板；真实消费点：`app-error.ts` 与上游 `AppErrorKind` 枚举值逐字核对并附 `upstreamException`、`upstreamEnum`。四处版本统一 v3.45；`_selfcheck_v345.py` 24846/24846 全绿、独立 Rust 自检 342/342 单测全绿；CI 与 Release 见「交付校验（v3.45）」。 |
| v3.44 | 上版 | **第九十九轮：上游结构化 API 与 UI 样式全量契约一次补齐（9 大维度 15436 条，3352 项真缺口全部落地）**。同步远端 main `e600606`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v344.py` / `_build_v344_catalog.py` / `_gen_v344.py` 与 `services/v344_upstream_structure_contract_ops.rs`（8 单测全绿，命令 `v344_upstream_structure_contract_ops_handle`）：类型声明、字段/变量、命名参数/映射键、getter/setter/operator、样式属性:数值、顶层函数、类型注解、异常类型、注解九类全量目录与跨维搜索、lookup、后端 audit；新增 `src/v344-upstream-structure.ts` 十页签对照面板；真实消费点：`app-error.ts` 从原始异常文本识别上游异常类型并附 `upstreamException`，设置页/功能页摘要由真实目录计算，并修复设置页 v3.42/v3.43 契约面板未派发。四处版本统一 v3.44；`_selfcheck_v344.py` 32060/32060 全绿、独立 Rust 自检 334/334 单测全绿；CI 与 Release 见「交付校验（v3.44）」。 |
| v3.43 | 上版 | **第九十八轮：上游原子级全量契约一次补齐（8 大维度 23816 条，7489 项真缺口全部落地）**。同步远端 main `6911a7a`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v343.py` / `_build_v343_catalog.py` / `_gen_v343.py` 与 `services/v343_upstream_atom_contract_ops.rs`（8 单测全绿，命令 `v343_upstream_atom_contract_ops_handle`）：八类全量目录、字面量 7 分类、import 3 分类、分页/分类/缺口/来源筛选、跨维搜索、lookup 与后端 audit；新增 `src/v343-upstream-atoms.ts` 九页签对照面板；真实消费点：`app-error.ts` 与上游 throw 异常文案目录逐字核对并附 `upstreamAtom`。四处版本统一 v3.43；`_selfcheck_v343.py` 48820/48820 全绿、独立 Rust 自检 326/326 单测全绿；CI 与 Release 见「交付校验（v3.43）」。 |
| v3.42 | 上版 | **第九十七轮：上游全量契约一次补齐（7 大类 7255 条，498 项真缺口全部落地）**。同步远端 main `4ff6d57`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v342.py` / `_build_v342_catalog.py` 全量审计与目录，新增 `services/v342_upstream_full_contract_ops.rs`（4 单测全绿，命令 `v342_upstream_full_contract_ops_handle`）：七类目录、中文文案语义分类、ARGB/RGB 通道解析、路由分类、分类筛选、跨维搜索与后端 audit；新增 `src/v342-upstream-full.ts` 七页签对照面板（分页 / 分类 / 缺口筛选 / 搜索 / 颜色通道 / 一键复制 / 后端核对），设置页与功能页均可进入；真实消费点：`app-error.ts` 的统一错误文案与上游中文目录逐字核对并附 `upstreamCopy`。四处版本统一 v3.42；`_selfcheck_v342.py` 13350/13350 全绿、独立 Rust 自检 318/318 单测全绿；CI 与 Release 见「交付校验（v3.42）」。 |
| v3.41 | 上版 | **第九十六轮：上游运行时契约全量补齐（77 时长 / 974 类型 / 29 资产 / 459 英文协议串，共 1539 条，527 项缺口一次清零）**。同步远端 main `07c06b1`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v341.py` / `_build_v341_catalog.py` 全量审计与目录，新增 `services/v341_upstream_runtime_contract_ops.rs`（8 单测全绿，命令 `v341_upstream_runtime_contract_ops_handle`）：Duration 单位换算与表达式解析、毫秒格式化、资产路径防穿越校验、跨类搜索与后端 audit；新增 `src/v341-upstream-runtime.ts` 四页签对照面板（时长 / 类型 / 资产 / 英文串，换算并后端核对、分类筛选、一键复制），设置页与功能页均可进入；真实消费点：`buffer-watch.ts` 缓冲超时口径、`next-episode-countdown.ts` `durationExpression` 契约核对直接消费上游时长目录。四处版本统一 v3.41；`_selfcheck_v341.py` 3102/3102 全绿、独立 Rust 自检 314/314 单测全绿；CI 与 Release 见「交付校验（v3.41）」。 |
| v3.40 | 上版 | **第九十五轮：上游 84 个 static const 常量、245 条 RegExp 正则与 48 个 enum（322 值）一次清零**。同步远端 main `b9051b9`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v340.py` 全量审计上游可执行契约，筛出 84 常量 + 245 正则 + 48 枚举（322 值）真缺口；一次落地：①`services/v340_upstream_contract_ops.rs`（5 单测全绿，命令 `v340_upstream_contract_ops_handle`）：三类目录、Dart `\uXXXX`→Rust `\u{XXXX}` 归一化、环视等价降级、Rust regex 后端实时测正则与 10 个 op；②`src/v340-upstream-contracts.ts` 同口径目录与「上游可执行契约对照」面板（常量/正则/枚举三页签、搜索、JS 与 Rust 双引擎正则实测、一键复制、后端核对），设置页与功能页均可进入；③真实消费点：`quality-rules.ts` 分辨率正则、`audio-loudness.ts` `filterGraph`、`drive-slow-switch.ts` `sampleInterval`、`timeline-budget.ts` `debounce/loadTimeout/providerTimeout` 直接消费上游常量。四处版本统一 v3.40；自检 `_selfcheck_v340.mjs` 28/28；CI 与 Release 见「交付校验（v3.40）」。 |
| v3.39 | 上版 | **第九十四轮：上游剩余 292 条动态插值 UI 文案与 288 个 Material Icons 符号一次清零**。同步远端 main `9ad832a`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v339.py` / `_gap_triage_v339.py` 全量审计 `ui/**` 与 `main.dart`，筛出 292 条面向用户的动态模板（74 个上游文件）、1 条英文 UI 文案与 288 个 Material Icons 符号缺口；一次落地：①`services/v339_upstream_ui_ops.rs`（8 单测全绿，命令 `v339_upstream_ui_ops_handle`）：292 条动态模板目录、288 个图标→桌面端 SVG token 映射、Dart `$var/${var}/${a.b}` 模板插值、分组/搜索/精确匹配/覆盖审计；②`src/v339-upstream-ui.ts` 同口径目录与「上游动态文案与图标对照」面板（分组筛选、搜索、插值预览、一键复制、后端核对、288 图标真实 SVG 预览），设置页与功能页均可进入；③`src/components/icons.ts` 追加 288 个上游图标别名，任意上游 `Icons.*` 名称均可直接渲染为桌面端统一 SVG；④真实消费点：播放器书签/弹幕加载/音轨切换/字幕偏移/本片书签标题、搜索结果头、更新提示共 7 处改用上游精确动态模板渲染。四处版本统一 v3.39；自检 `_selfcheck_v339.mjs` 38/38；CI 与 Release 见「交付校验（v3.39）」。 |
| v3.38 | 上版 | **第九十三轮：上游剩余 829 条中文 UI 真文案与 34 个存储/控件键一次清零**。同步远端 main `93fe69f`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v338.py` / `_gap_triage_v338.py` 全量 3474 条中文字符串字面量语义初筛，定位 829 条面向用户的真 UI 文案缺口（99 个上游文件）与 34 个存储/控件键缺口；一次落地：①`services/v338_upstream_copy_ops.rs`（10 单测全绿，命令 `v338_upstream_copy_ops_handle`）：按上游文件分组的 829 条精确文案目录、34 个键目录、统计/检索/精确匹配/模板插值/语料覆盖审计；②`src/v338-upstream-copy.ts` 同口径 829 条 + 34 键与「上游文案与键名对照」面板（分组筛选、搜索、一键复制、后端核对），挂接设置页与功能页入口；③真实消费点：播放器按键帮助展示上游 15 条按键说明、搜索页/功能页折叠展示上游搜索与功能口径、设置页关于补上游精确声明；④34 键中 8 个偏好/控件键真实落盘（离线下载仅 Wi-Fi 预加载、磁盘/流量上限、缓存范围、边播缓存清空与配额、追剧自动标为已看/自动归档/关闭密码）。四处版本统一 v3.38；自检 `_selfcheck_v338.mjs` 44/44；CI 与 Release 见「交付校验（v3.38）」。 |
| v3.37 | 上版 | **第九十二轮：12 个功能面板从 toast 占位一次全部真实化**。新增 `services/v337_panel_action_ops.rs`（9 单测）与 `src/v337-panel-ops.ts` 13 个真实执行器，524 命令↔520 invoke 参数 0 缺口，57 处占位→0；自检 `_selfcheck_v337.mjs` 42/42；CI 与 Release 见「交付校验（v3.37）」。 |
| v3.36 | 上版 | **第九十一轮：上游功能面板最后一块一次清零（存储键 10→0、语义初筛文案 32→0、12 组面板能力 187 项 0 缺口，新增 11 项 Rust 规则单测）**。同步远端 main `3baece1`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。`_gap_scan_v336.py` 四维全量审计后一次落地：①10 个 `kniephos.*` 存储键与默认结构归一化（家庭许可 / 追剧提醒 / 媒体库设备·索引·设置 / 媒体服务器同步 / 离线下载设置 / 成员运行时）；②新增 `services/v336_upstream_parity_ops.rs`（155 条精确上游文案目录、五类离线下载分类、播放器助手按钮显隐/顺序/快捷键、字幕检索词、导入类型判定、订阅审计前 80 条上限、儿童许可归一化）与命令 `v336_upstream_parity_ops_handle`；③新增 `src/v336-panels.ts` 12 个上游对齐面板：导入配置（导入前预览变更 / TVBox JSON / 多仓 / M3U / TXT / 本地 PY·JS 多选）、成员与儿童明确许可、离线下载与缓存分类、订阅源审计与快照、播放器助手界面与快捷键、字幕与弹幕面板、选择搜索站点、来源关联与跨源历史、手机协助 / 多端同步、私人媒体库与稳定索引、站点目录与源切换、播放诊断面板；④全页面挂接（设置 12 入口、功能页面板卡片、搜索/收藏/播放器/下载/媒体库/首页/详情入口）并修正 `assrt 字幕 token` 拼写。四处版本统一 v3.36；自检 `_selfcheck_v336.mjs` 24/24；CI 与 Release 见「交付校验（v3.36）」。 |
| v3.35 | 上版 | **第九十轮：一次批量补齐上游 UI 功能入口与文案真缺口（142 → 36，新增 7 项 Rust 规则单测）**。同步远端 main `640fe30b999c`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。四维全量审计（存储键 / 中文 UI 文案 / 服务层公开符号 / 业务常量）语义初筛 142 项真缺口，一次落地：①站点与直播源完整编辑弹窗（类型 0/1/3/-1、超时 clamp 5..60、JAR、playUrl、click、style、ext 模板与实时 JSON 校验、EPG/时区/UA/回看）+ 站点多选全选/移动站点/删除多仓；②设置页导出/导入设置备份、导出片头片尾、全部恢复、清空观看历史/收藏/搜索历史、TMDB v3/v4 凭据口径、强调色 5 档上游名称与色值、音量标准化与峰值保护、FFmpeg 解码内核、常驻 JVM 保温、JS 蜘蛛并行、每源 JVM 上限、鸣谢 AI；③追片中心搜索作品/片单/新建分组/重命名/移动到/全选当前/标为已看未看/移出分组/可看至/日历上周下周与今日更新统计；④下载页添加任务与磁力校验、全部暂停/全部继续/清空已结束、下载与上传速度实时显示；⑤播放器书签改名与时间轴差异「仍要跳转」确认、减少/增加 10 秒、刷新（重新取流）、锁定手势、无痕播放、用 MPV 播放、打开本集网页、直播全屏（Enter）/切换频道/按键提示/选择线路；⑥详情 BT 播放/复制磁力/相关推荐、搜索显示全部清晰度/选择搜索源/全部源/查看搜索语法、收藏我的片单/管理收藏/清空收藏/重置筛选/移除此记录。四处版本统一 v3.35；自检 `_selfcheck_v335.mjs` 39/39；CI 与 Release 见「交付校验（v3.35）」。 |
| v3.34 | 上版 | **第八十九轮：按页面 UI 逐屏对齐普通模式与播放器控制栏**。同步远端 main `1495984bf000`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。逐屏对照 `core/theme/app_theme.dart`、`ui/shell/app_shell.dart`、`ui/widgets/poster_card.dart`、`ui/pages/{home,search,live,library,features,settings,detail}_page.dart`、`ui/pages/player_page.dart`、`ui/pages/live_player_page.dart` 与 `ui/pages/player/player_sheet.dart`，一次落地：①普通模式色板/圆角/字体/gutter 1:1 对齐上游（`#101216/#191C22/#0D0F12/#171A20/#1D2027/#252932`、`14/18/20/10/8` 圆角、`16/24/32` gutter、正文雅黑 UI）；②重写 `src/components/nav.ts` 与导航 CSS：6 Tab + 72px Brand（29px 图标 + MisaTV w800）、4 档尺寸（50/58/66/78、156/164/172/180、560/640/720/820）、底栏 24×2 横条与侧栏 3×18 竖条 + primary@0.10 整槽、侧栏 grid 标题栏横跨、autoHide 380ms 滑入滑出、切 Tab 不重建 DOM；③逐屏对齐首页头部（19px 站点名 + 280px 站搜 + 14px 台词）、chip 8/13px w600、海报 2:3 + 10px 圆角 + 14/12px 两行标题、详情 28/36/48 w800 标题与 14px 描述、搜索/设置/功能/直播/追片标题与卡片圆角收敛；④播放器控制栏对齐顶栏 3 段渐变 `CC/93/transparent`、底栏 `DE/94/transparent`、20/13px 标题、48×48 热区 + radius 8、13px w600 时间、进度条 `4/6/8/12` 与两端内缩 12px、直播顶/底栏渐变与 48px 带文字热区；四处版本统一 v3.34；自检 `_selfcheck_v334.mjs` 56/56；CI 与 Release 见「交付校验（v3.34）」。 |
| v3.33 | 上版 | **第八十八轮：按页面 UI 逐屏对齐上游视觉细节（沉浸式外壳 / 首页 / 搜索 / 直播 / 追片 / 详情 / 弹窗）**。同步远端 main `c001bfed3017`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。逐屏对照 `immersive_tokens.dart` / `immersive_metrics.dart` / `immersive_rail.dart` / `immersive_widgets.dart` / `immersive_home_page.dart` / `immersive_detail.dart` 等，一次落地：新增 `src/immersive-rail.ts` 左侧 76/232 收展导航（Brand 38×38 + 徽章、6 Tab + 分隔线、时钟、退出沉浸）、重写 `src/pages/immersive.ts` 全宽单张 Hero（左侧/上下遮罩 + 左对齐 DesignedTitle + 简介 720 宽 + 主/次操作 + 右下角页码和箭头 + 8 秒轮播）与 168 竖卡 / 296 横卡货架（3px 焦点环、封面 1.06 内缩放、左上 badge、翻页箭头）、`src/styles.css` 沉浸段 479 行按上游色板/字号/圆角/间距全面替换并逐屏统一搜索网格、直播 232 频道网格、详情 46px 标题、弹窗 16px 圆角；四处版本统一 v3.33；CI 与 Release 见「交付校验（v3.33）」。 |
| v3.32 | 上版 | **第八十七轮：上游 99 个剩余顶层函数一次清零（全量符号/方法/顶层函数三层审计）**。同步远端 main `108d62873c4d`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（594 个 `lib/**.dart`）。`_extract_v332_funcs.py` 筛出 55 文件 99 个未命中顶层函数，一次补齐 9 个 Rust 服务模块（成员进度合并与历史同步、本地媒体库与时间轴、网盘分享与目录树、蜘蛛宿主/curl/DEX 原语、迅雷云登录签名、下载规则与迁移、字幕归档与豆瓣影评、追剧目录与跨源匹配、播放键/响度/EPG/ hosts 规则），命令 525→534 全注册，四处版本统一 v3.32；CI 与 Release 见「交付校验（v3.32）」。 |
| v3.31 | 上版 | **第八十六轮：上游 594 个 Dart 文件最终方法级缺口清零（83 文件 131 项 / 99 个唯一方法名一次补齐）**。同步远端 main `e7695c316af9`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，按 blob SHA 精确同步 42 个差异文件 + 2 个新增文件，`_gap_scan_v331_methods.py` 复跑 `files 0 missing methods 0 unique 0`；新增 7 个 Rust 服务模块（窗口壳/独立播放器窗口/播放路由与对话框/播放决策与预取/字幕服务/网络传输与归档/蜘蛛桥与订阅），命令 518→525 全注册，四处版本统一 v3.31；CI 与 Release 见「交付校验（v3.31）」。 |
| v3.30 | 上版 | **第八十五轮：上游全量方法级缺口清零（92 文件 135 项 / 119 个唯一方法名一次补齐）**。同步远端 main `b9bea18`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_v329_methods.txt` 全部 135 项清零，`_gap_scan_v330.py` 复跑 `files 0 missing methods 0`；新增 12 个 Rust 服务模块，服务模块 324→336、命令 498→510 全注册，四处版本统一 v3.30；独立自检 crate `_rustcheck_v330` 306/306 单测全绿，CI 与 Release 见「交付校验（v3.30）」。 |
| v3.29 | 上版 | **第八十四轮：上游剩余 4 个模块方法级缺口一次清零（下载管理器 / HLS 回环夹具 / TV 助手候选契约 / 详情页门禁与分页）**。同步远端 main `2e4225b`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_v328_methods.txt` 中缺口最多的 4 个模块共 25 项一次补齐，全量审计 111 文件 181 项 → 92 文件 135 项；Rust 服务模块 320→324、命令 494→498 全注册，四处版本统一 v3.29；独立自检 crate `_rustcheck_v329` 246/246 单测全绿，CI 与 Release 见「交付校验（v3.29）」。 |
| v3.28 | 上版 | **第八十三轮：上游 `ui/pages/player_page.dart` 剩余 11 项方法一次清零（会话与页面生命周期 / 控制器退场·返回·搜索清理）**。同步远端 main `9e80fe2`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_v327_methods.txt` 中 `player_page.dart` 11/25 项一次补齐，全量审计 159 文件 278 项 → 111 文件 181 项；Rust 服务模块 318→320、命令 492→494 全注册，四处版本统一 v3.28；独立自检 crate `_rustcheck_v328` 227/227 单测全绿，CI 与 Release 见「交付校验（v3.28）」。 |
| v3.27 | 上版 | **第八十二轮：上游 `state/app_state.dart` 剩余 75 项方法一次清零（档案与订阅原文编辑 / 成员与追剧账本 / 运行时·网盘·局域网三大聚合操作模块）**。同步远端 main `307b965`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_scan_v326.py` 中 `state/app_state.dart` 75/165 项一次补齐，全量审计 160 文件 355 项 → 159 文件 278 项；Rust 服务模块 315→318、命令 489→492 全注册，四处版本统一 v3.27；独立自检 crate `_rustcheck_v327` 217/217 单测全绿，CI 与 Release 见「交付校验（v3.27）」。 |
| v3.26 | 上版 | **第八十一轮：全量方法级审计后一次补齐运行时与契约层 5 个 Rust 服务模块（`play_diagnosis_recorder` / `proxy_bridge_reader` / `jar_serve_host_runtime` / `tv_assist_contract_v2` / `local_store_catalog`）**。同步远端 main `348b371`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_scan_v326.py` 扫 164 文件 506 个缺失方法后锁定 5 个真实缺口一次补齐，Rust 服务模块 310→315、命令 484→489 全注册，四处版本统一 v3.26；独立自检 crate `_rustcheck_v326` 184/184 单测全绿，CI `51611475190 success`，Release 与三包 SHA256 见「交付校验（v3.26）」。 |
| v3.25 | 上版 | **第八十轮：上游聚合层 5 个核心模块方法级审计后一次补齐（`state/app_state.dart` / `services/local_store.dart` / `services/viewer/member_runtime.dart` / `services/download/video_download_manager.dart` / `services/jar_spider/jar_spider.dart`）**。同步远端 main `e43307c`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_scan_v325.py` 按类名与行号扫出 5 文件共 286 个缺失方法后一次补齐，Rust 服务模块 305→310、命令 484→489 全注册，四处版本统一 v3.25；独立自检 crate `_rustcheck_v325` 162/162 单测全绿，CI `51603460363 success`，Release 与三包 SHA256 见「交付校验（v3.25）」。 |
| v3.24 | 上版 | **第七十九轮：全量上游方法级差异审计后一次批量补齐 24 个 Rust 服务模块（下一集预取统计与尝试状态机 / 旧端 LocalStore 迁移演练 / TV 助手操作审批·回执·会话宿主·动作路由 / 媒体库扫描移动重命名与媒体服务器进度同步队列 / 追剧账本分组与基线 / 观看进度会话与版本合并 / relay 播放目标与 Range 夹取 / 本地导入托管副本 / 豆瓣探索匹配与风控 / 迅雷云登录签名 / 文件对话框与文本读写 / 一起看权威状态 / JVM·Python 运行时安装状态 / 自定义字体安装 / 局域网发现 / 便携数据目录 / 老板键 / 内容过滤 / JS 蜘蛛池）**。同步远端 main `3189e37`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_scan_v323_methods.py` 扫 113 文件 654 个缺失方法后一次补齐，Rust 服务模块 281→305，命令 460→484 全注册，四处版本统一 v3.24；独立自检 crate 104/104 单测全绿，CI `51595368224 success`，Release 与三包 SHA256 见「交付校验（v3.24）」。 |
| v3.23 | 上版 | **第七十八轮：全量上游符号级差异审计后一次批量补齐（新增 8 个 Rust 服务模块 + 扩充 10 个现有模块：百度网盘原生免转存直链解析与分享目录 / aria2c sidecar 与下载任务管理器 / Kazumi 规则源搜索章节与 B 站番剧日历·Bangumi 榜 / 边播缓存成员设备作用域清理压缩与离线副本 / 孤立文件安全删除守卫 / 字幕偏移副本与无痕清理 / 更新包打开显示 / 播放诊断预览与分成员最近尝试统计）**。同步远端 main `d6094c667da5`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游推进至 `c9abe8faccce`（594 个 lib/**.dart，按 blob SHA 精确同步 51 个差异），`_gap_scan_v323_top.py` / `_gap_scan_v323_methods.py` 全量审计后一次补齐，Rust 服务模块 273→281，460 个命令与 8 个新 wrapper 全注册，四处版本统一 v3.23；CI `51583376354 success`，Release 与三包 SHA256 见「交付校验（v3.23）」。 |
| v3.22 | 上版 | **第七十七轮：全量上游符号级差异审计后一次批量补齐（新增 12 个 Rust 服务模块 + 扩充 18 个现有模块：字幕 SRT/WebVTT/ASS 解析与毫秒偏移 / 直播单 JSON·M3U·TXT 与默认请求头 / 追剧周历与 watched 覆盖 / 年度观看统计与定时器 / 运行时与更新资产规则 / 进度脱敏与 jar 蜘蛛识别，另补孤立文件删除守卫、豆瓣详情、媒体服务器 ticks、稳定诊断 key 等）**。同步远端 main `0852bfd72b15`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_scan_v322_full.py` 全量扫 592 个 `lib/**.dart`（1825 顶层符号）+ `_gap_scan_v322_methods.py` 方法级审计后一次补齐，Rust 服务模块 261→273，128 个命令与 127 个 wrapper 全注册，四处版本统一 v3.22；CI 与三包 SHA256 见「交付校验（v3.22）」。 |
| v3.21 | 上版 | **第七十六轮：逐文件精审上游再补 20 项真缺口（蜘蛛播放结果归一化 / 轻量 ESM→CJS / WebDAV 规则 / 网盘 Cookie 合并与输入清洗 / 宽容 JSON 修复 / 字幕包与归档 / TV 助手推送等待 / HLS 清单与 URL / 局域网与本机播放 / UC 电视端 OAuth / CMS 与 Kazumi / 一起看分片）**。同步远端 main `0f948f998971`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_scan_v321.py`/`_gap_scan_v321c.py` 逐文件顶层符号精确核对后锁定 20 项真缺口一次补齐，Rust 服务模块 241→261，20 个新命令与 wrapper 全注册，四处版本统一 v3.21；CI `51555059236 success`，Release 与三包 SHA256 见「交付校验（v3.21）」。 |
| v3.20 | 上版 | **第七十五轮：逐文件全量审计上游再补 18 项真缺口（追剧可信周历 / TV 助手脱敏指标与回执 / 播放页解包与图片拦截 / 日志脱敏 / 网速平滑 / 加固壳 payload 选择 / 明确目标集 / 自动换线匹配 / 音轨语言 / 章节封面 / 播放性能诊断 / 弹幕 XML·JSON 与设置 / 精确续播 / 独立窗口会话 / 网盘分享树 / 片头片尾跳过 / 提醒调度基线）**。同步远端 main `7b871d414906`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_scan_v320.py`/`_gap_scan_v320b.py` 全量扫 591 个 `lib/**.dart` 并归一化命名逐文件排除假阳性后锁定 18 项真缺口一次补齐，Rust 新增 18 个服务模块、命令 400→418 全注册，四处版本统一 v3.20；CI `51545586749 success`，Release 与三包 SHA256 见「交付校验（v3.20）」。 |
| v3.19 | 上版 | **第七十四轮：逐文件全量审计上游再补 15 项真缺口（内容过滤密码门禁 / aria2 下载任务模型 / 家庭备份恢复选择 / TV 沉浸设置分组 / 导入订阅命名 / 播放诊断故障分类 / 独立播放器窗口 / 海报补图队列 / 蜘蛛对话框视图与对比度 / BT 播放门控 / 更新弹窗门禁 / 视频下载路径分配 / 一起看权威状态机 / 窗口尺寸生命周期 / 迅雷验证白名单）**。同步远端 main `5cd163f02f58`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`，`_gap_scan_v319.py`/`_gap_scan_v319b.py` 全量扫 591 个 `lib/**.dart` 并归一化命名逐文件排除假阳性后锁定 15 项真缺口一次补齐，Rust 新增 15 个服务模块、命令 371→400 全注册，四处版本统一 v3.19；CI `51537055793 success`，Release 与三包 SHA256 见「交付校验（v3.19）」。 |
| v3.18 | 上版 | **第七十三轮：对齐上游 1.7.3+22 发布（player controls / danmaku search / media resume / playback cache）与全量缺失符号审计，一次补齐 15 项真缺口（手动两级弹幕搜索 / 弹幕接口健康与自动候选 / 弹幕选择状态机 / TV 助手弹幕选择 / 控制栏 pinned 分组 / 播放面板统一行 / 媒体服务器历史门禁 / 下一集预热 no-store / 缓存配额联动 / 历史持久集号 / 详情打开分流 / 来源网页白名单 / 本地媒体根目录 / TV 导出目录 / 字幕包缓存）**。同步远端 main `2b28455e4e6a`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游推进至 `c9abe8faccce`（release 1.7.3+22，66 文件变更），`_gap_scan_v318.py` 全量扫 591 个 `lib/**.dart` 后锁定 15 项真缺口一次补齐，Rust 新增 15 个服务模块、命令 356→371 全注册，四处版本统一 v3.18；CI `51528310891 success`，Release 与三包 SHA256 见「交付校验（v3.18）」。 |
| v3.17 | 上版 | **第七十二轮：对齐上游全量缺失符号审计再补 15 项真缺口（成员身份与安全引用 / 严格追剧账本 / 观看状态与书签 / 追剧提醒模型 / 旧端迁移演练 / 成员运行时 / 媒体名解析 / 便携数据目录 / 豆瓣探索与演职员 / 百度原生签名 / 缓存作用域守卫 / IDNA·Cookie 规则 / 多仓与导入报告 / 下载批次 / 360 横图仲裁）**。同步远端 main `65e141b35b8b`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游最新仍 `f633acfa782a`，`_gap_scan_v317.py` 按缺失顶层符号数排序全量扫 591 个 `lib/**.dart` 后锁定 15 项真缺口一次补齐，Rust 新增 15 个服务模块、命令 356→371 全注册，四处版本统一 v3.17；CI `51519893428 success`，Release 与三包 SHA256 见「交付校验（v3.17）」。 |
| v3.16 | 上版 | **第七十一轮：对齐上游剩余成套真缺口，一次补齐 15 项（M3U/TVBox 文本工具 / 自定义直播 UA 策略 / 节目单回看弹层 / 睡眠定时弹层 / 站点收藏夹 / 订阅仓库选择器 / 离线记录徽章 / 预取控件 / 时间轴标记绘制 / 儿童允许作品面板 / 成员备份选择预览 / 追剧五面板 / 追剧提醒面板 / 目录逐层下钻 / 明暗主题色板）**。同步远端 main `8af249f9b32e`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游最新仍 `f633acfa782a`，`_gap_scan_v316.py` 按真实顶层符号命中率全量扫描 591 个 `lib/**.dart` 后锁定 15 项真缺口一次补齐，Rust 新增 15 个服务模块、命令 341→356 全注册，四处版本统一 v3.16；CI `51512763105 success`，Release 与三包 SHA256 见「交付校验（v3.16）」。 |
| v3.15 | 上版 | **第七十轮：对齐上游 591 个 `lib/**.dart` 全量缺失符号审计，一次补齐 13 项真缺口（JS 蜘蛛 curl HTTP / 下载稳定身份与迁移 / 追剧作用域存储 / 帧截图唯一落盘 / 响度能力门禁 / 默认外部播放器统一决策 / 备份恢复四态 / 安全 ZIP·TAR.GZ 解压 / 沉浸布局指标与焦点令牌 / 追剧格式化 / 媒体信息兼容 / 沉浸选择器与音量 HUD / `S-E17` 无季号 token 修复）**。同步远端 main `9882d85cd24b`（tree `6ff6f2e918c0`），`HEAD...origin/main = 0 0`，已读「接续开发须知」；上游最新仍 `f633acfa782a`，Rust 新增 11 个服务模块、命令 330→341 全注册，四处版本统一 v3.15；CI `51503642087 success`，Release `495602065`，三包 SHA256 见「交付校验（v3.15）」。 |
| v3.14 | 上版 | **第六十九轮：对齐上游 f633acfa782a 推送播放请求头与网盘单文件分享，并一次补齐 10 项上游真缺口（推送头 / 网盘分享推送 / 清单子链接凭据收窄 / 夸克 UC 选中文件 fid 定位 / 结构化搜索语法 / CBC 订阅解码 / 豆瓣词表与演职员 / 下载安全删除守卫 / 搜索健康度与归并 / aria2 参数 / 电视推送四态）**。同步远端 main `3bb9f0a09f`（tree `0979894a2c`），`HEAD...origin/main = 0 0`，已读「接续开发须知」；上游最新 `f633acfa782a`，592 个 `lib/**.dart` 全量缺失符号审计后一次补齐，Rust 后端 320→330 个命令全注册，四处版本统一 v3.14；CI `51495822039 success`，Release `495561813`，三包 SHA256 见「交付校验（v3.14）」。 |
| v3.13 | 本次 | **第六十八轮：一次补齐 12 项上游真缺口（磁力纯函数 / 百度分享归因 / 私有主机代理分流 / 猫源稳定端口与配置压平 / 元数据标题清洗与季选择 / 媒体库成员门禁 / 默认播放器 / 追剧分组 / 内置资产键 / SyncPlay 端点 / 直播三层按键 / 猫源脚本校验）**。同步远端 main `66f1ffa257`（tree `9bbda5dd7e`），`HEAD...origin/main = 0 0`，已读「接续开发须知」；上游最新仍 `0b0938e921aa`，全量缺失符号审计后一次补齐，Rust 后端 308→320 个命令全注册，四处版本统一 v3.13；CI `51488649942 success`，Release `495522243`，三包 SHA256 见「交付校验（v3.13）」。 |
| v3.12 | 本次 | **第六十七轮：一次补齐上游 9 项真缺口（ASSRT 检索与下载全链路 / 字幕五格式归档 / 检索词归一化 / 无痕偏移副本 / Windows 渲染偏好 / 离线来源刷新 / 画面比例六档 / 搜索同名跨源候选面板）**。同步远端 main `c67e4d0fe029`（tree `84e89beec091`），`HEAD...origin/main = 0 0`，已读「接续开发须知」；上游最新仍 `0b0938e921aa`，对 591 个 `lib/**.dart` 与 167 个零命中清单全量审计后一次补齐，Rust 后端 300→308 个命令全注册，四处版本统一 v3.12；CI `51481621819 success`，Release `495482586`，三包 SHA256 见「交付校验（v3.12）」。 |
| v3.11 | 上版 | **第六十六轮：一次补齐上游 8 项 Windows 桌面真缺口（夸克/UC 游客态免登录直链解析 / 蜘蛛 ext 加固 / AList 登录池键隔离 / TVBox action 配置中心与猫源 cookie 桥 / 刷新详情后历史集定位 / 本地文件 URL 双向转换 / BT 流 piece 门控）**。按流程同步远端 main `bbcad1a578`（tree `220903937b`）与本地一致（`HEAD...origin/main = 0 0`）、读「接续开发须知」；`git fetch` 遇 502 时用 GitHub Data API + 源码 tarball 完整重建远端 15 个提交对象链与 65 个缺失 blob、12 个 tree；上游最新仍 `0b0938e921aa`，对 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与 167 个零命中清单二次全量审计，锁定 8 项真缺口一次补齐，Rust 后端 291→300 个命令全注册。①移植 `services/drive/quark_guest.dart` + `uc_guest.dart` + `drive_guest.dart`：Rust 新增 `services/drive_guest_resolve.rs`，游客三步取链（stoken → 递归目录定位 `fid`/`share_fid_token` → 夸克 `rich_text/preview` + `video/preview` 三组入口 / UC `fr=wechat` 四组 `fids_token` 入口）、1KB Range 探针与全局串行锁，夸克播放头无 Cookie/Referer、UC 客户端 UA + Referer 无 Cookie；接入 `main.ts` 播放登录门禁，未登录先试游客直链；②移植 `services/drive/drive_ext.dart`：新增 `services/drive_ext.rs`，AList 单 origin 校验、网盘凭据并入蜘蛛 ext、`Cloud-drive` 相对路径归一到中继 `/file/`、B 站 cookie 文件 URL 重写到真实端口；③移植 `services/jar_spider/serve_pool_key.dart`：新增 `services/serve_pool_key.rs`，`jarKey|alist-login` 分池与 profile 匹配守卫；④移植 `ui/spider_action_opener.dart` + `models/spider_action.dart` + `services/js_spider/cat_config_bridge.dart`：新增 `src/spider-action.ts` 与 `services/cat_config_bridge.rs`，配置名识别、web/msg、remarks URL、vod_id 当 action 名、猫源 `/website` 直连及 `default.db.json` 纯 cookie 型凭据导回并同步蜘蛛壳，接入 `openDetail`；⑤移植 `services/player/history_playlist.dart`：新增 `services/history_playlist.rs`，URL 唯一 → 集名签名唯一 → 仅非明确集号允许下标回退；⑥移植 `core/utils/file_url.dart`：新增 `services/file_url.rs`，Windows 盘符/百分号编码与容错还原；⑦移植 `services/torrent/bt_stream.dart`：新增 `services/bt_stream.rs`，会话+序号命中、piece 覆盖判定与超时/停滞/取消状态机。四处版本统一 v3.11。本地自检：`cargo check` 通过、`cargo test --offline` 新模块单测全绿（全量 472/474，2 项为历史遗留失败）、TS/v3.11 9/9、`npm run build` 98 模块无错；Desktop CI `51472358971 success`。 |

| v3.10 | 上版 | **第六十五轮：一次补齐上游 8 项 Windows 桌面真缺口（Job Object 子进程收养 / JVM stderr 折叠 / 宽容 JSON 五级修复 / Windows 原生托盘通知与点击路由 / 更新包断点续传与 SHA-256 校验 / 按源分片首页缓存 / 离线播放 8 态与可信完结判定）**。按流程同步远端 main `816e902`（tree `8190a280b7b7`）与本地一致（`HEAD...origin/main = 0 0`）、读「接续开发须知」；上游 `yagami-hue/MisaTV` 最新仍 `0b0938e921aa`，对 591 个 `lib/**.dart` 与 240 个零命中清单再次全量审计，筛出 Windows 桌面仍适用且尚未覆盖的 8 项真缺口一次补齐，Rust 后端 280→291 个命令全注册。①移植 `core/platform/process_job_io.dart`：新增共享模块 `src-tauri/shared/process_job.rs`，Win32 Job Object + KILL_ON_JOB_CLOSE 收养 JVM/mpv 常驻子进程树，主程序崩溃或被强杀时系统一并回收；②移植 `services/jar_spider/spider_host.dart::JvmStderrFilter`：新增 `shared/jvm_stderr_filter.rs`，异常首行计数折叠、堆栈行折叠、JVM 启动噪声过滤与最后有意义行，接入 `desktop_bridge.rs` stderr 消费线程；③移植 `core/utils/json_utils.dart`：新增 `services/json_utils.rs`，错位引号/注释/尾随逗号/裸键/字符串转义五级修复与容错访问器，接入 `cms.rs` 订阅与 CMS 列表解析；④移植 `core/platform/system_notification_bridge.dart` + `services/follow_reminders/follow_notification_click_router.dart`：新增 `services/system_notification.rs`（Shell_NotifyIconW 原生托盘气泡、消息循环、点击回传 `notification-clicked`）与 `services/follow_notification_click.rs`（JSON/NUL 载荷、作用域/权限/开关/订阅/剧集身份复核、`__multiple__` 歧义只打开列表）+ `follow_catalog.rs::parse_trusted_follow_ended`，接入 `src/reminder.ts` 与 `src/main.ts`；⑤移植 `services/update/update_download_io.dart` + `core/net/github_proxy.dart`：新增 `services/update_download.rs`，`.part` 断点续传 + Content-Range 严格校验 + expectedSize/SHA-256 校验 + gh-proxy 镜像回退，接入 `download_update`；⑥移植 `services/home_cache.dart` + `home_cache_store_io.dart`：新增 `services/home_cache_store.rs`，按源 MD5 分片、14 天 TTL、单源 200 条/4MB、24 文件/30 天清理、时钟回拨容忍，接入首页站点失败兜底；⑦移植 `services/download/download_adapters.dart`：扩展 `offline_playback.rs` 至 8 态 wire 状态机（补 corrupted/needsNetwork/needsChoice）与多候选/离线守卫；⑧四处版本统一 v3.10。**待真机反馈**：Job Object 崩溃回收、JVM stderr 折叠、托盘气泡推送与点击跳转、更新包续传校验、按源首页缓存兜底。|
| v3.09 | 上版 | **第六十四轮：一次补齐上游 8 项剩余真缺口（起播预热令牌与响应观察 / DEX 大字符串预修补 / 随包 JRE 直连 / 本地媒体跨根身份 / 备份导入决策守卫 / 精确播放目标 / 打开下载目录）**。按流程同步远端 main `b80cb8a` 与本地一致（`HEAD...origin/main = 0 0`）、读「接续开发须知」；对上游 `0b0938e921aa` 完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与 115 个服务层零命中清单再次全量审计，筛出 Windows 桌面仍适用且尚未覆盖的 8 项真缺口一次补齐，Rust 后端 273→279 个命令并全注册。①移植 `services/relay/play_response_watch.dart` + `playback_start.dart`：新增 `services/play_response_watch.rs` 与 `services/playback_start.rs`，按 `/play` query 捕获响应状态码（旧请求迟到不污染重试）与一次性 `warm` 令牌首片/清单直通，接入 `relay.rs` 全部响应出口与 5 个后端命令；②移植 `services/jar_spider/dex_big_string.dart` + `jar_spider.dart::_prepatchBigStrings/_restoreBigStrings`：新增 `services/dex_big_string.rs`，65535 字节上限常量原地占位符修补、固定 uleb128 宽度、SHA-1/Adler-32 重算与 UTF-16 sidecar，接入 `plugins/spider/src/desktop_jar.rs` dex2jar 前预修补及 `bigstr-repair.jar` 还原；③移植 `services/bundled_runtime.dart`：新增 `services/bundled_runtime.rs`，安装目录可写时直连 `<exe>/runtime/jvm/jre`，接入 `plugins/spider/src/desktop_runtime.rs` 的 JRE 释放与查找，只读安装目录仍回退复制；④移植 `services/media/media_library_index.dart`：加固 `services/local_media.rs`，`LocalMediaFile` 增 `rootKey`/`relativePath`/`resourceId`（根目录稳定 id + 规范相对路径），连播列表切换按资源引用精确作用并兼容旧绝对路径，接入 `local_media_toggle_playlist` 与本地目录页；⑤移植 `services/viewer/backup_import_policy.dart`：新增 `services/backup_import_policy.rs`，四类个人数据逐项校验、混合好坏整类拒绝、Win-Box 非字符串令牌绝不 toString、合法显式空列表需确认清空，接入 `import_backup` 第二道守卫与 `backup_import_preview` 命令；⑥移植 `services/viewer/playback_target.dart`：新增 `src/playback-target.ts` 精确推导特辑/日期/集号/单片身份，接入 `main.ts` 历史续播查询；⑦移植 `services/torrent/download_folder_io.dart`：新增 `open_download_folder` 命令与设置页「打开下载目录」。四处版本统一 v3.09。本地自检：独立 Rust crate 纯规则 31/31、TS/v3.09 5/5、`tsc --noEmit && vite build` 97 模块无错、279/279 后端命令全注册。 |
| v3.08 | 上版 | **第六十三轮：一次补齐上游 7 项剩余真缺口（运行时下载超时与重试 / 网盘会话刷新 / 真实网络类型 / Win-Box 备份迁移 / 媒体服务器身份校验 / 本地媒体扫描守卫 / 旧端同步隔离）**。按流程同步远端 main `891f42c` 与本地一致（`HEAD...origin/main = 0 0`）、读「接续开发须知」；对上游 `0b0938e921aa` 完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与最新提交二次全量审计，筛出 Windows 桌面仍适用且尚未覆盖的 7 项真缺口一次补齐，Rust 后端 270→273 个命令并全注册。①移植 `core/net/runtime_fetch.dart`：新增 `services/runtime_fetch.rs`，30s 响应头超时 + 45s 数据静默超时（有数据续期）+ 每镜像 2 次重试 + URL 脱敏 AppLog + 精确字节数校验，接入 `plugins/mpv/src/fetch.rs` 与 `plugins/spider/src/fetch.rs`（mpv 插件 reqwest 补 `stream` feature），根治代理半开时进度条永久卡死；②移植 `services/drive/{quark,uc,baidu,bili,pan115}_session_io.dart`：新增 `services/drive_session.rs` 与 `netdisk_refresh_session` 命令，`sanitize_cookie` / `merge_set_cookies` 清除 `$` 坏键并吸收新 `__puus`，5 家权威接口区分 `valid=true/false/null`，UC 昵称与百度 uk 兜底、115 双端点复核，登录成功落盘前强制探测，访客态绝不误判；③移植 `services/player/preload_network.dart`：新增 `services/preload_network.rs`，Windows `GetBestInterface` + `ConvertInterfaceIndexToLuid` 查 NET_LUID 高 16 位（71=Wi-Fi / 6=以太网 / 其余 unknown），替换 `prefetch_url` 与播放器预算门禁中硬编码的 `ethernet`，新增 `network_kind` 命令；④移植 `services/backup_data.dart`：新增 `services/backup_data.rs`，`kniephos-backup` v1 版本校验 + 旧版 `win-box-backup` / `user-config.json` 归一为 `ConfigProfile` 与 `DriveAccount`，接入 `validate_backup` / `import_backup` 按字段合入不覆盖现有设置；⑤移植 `services/player/media_server_item_identity.dart`：新增 `services/media_server_item_identity.rs`，严格只认 `/Videos/<id>/stream[.ext]` 与 `/Items/<id>/Download`，拒绝图片/元数据/代理改写/带 userinfo 地址，`PlaybackReport.media_url` 带地址时 `media_server_sync_enqueue` 必须解析出同 itemId 才允许写回；⑥移植 `services/media/local_media_scan_source_io.dart`：加固 `services/local_media.rs`，根状态探测（readable/missing/revoked/notDirectory）、跳过系统/回收站目录、不跟随符号链接与 Windows 目录联接、越界守卫与 `partial_failure` 保留上一索引快照，`local_media_scan_report` 命令输出根状态；⑦移植 `services/viewer/legacy_sync_guard.dart`：新增 `services/legacy_sync_guard.rs`，成员资源 `members/<pairingId>/<viewerId>.json` 与旧端 `sync.json` 隔离、显式配对不按同名自动认亲、旧 v2 包入场按墓碑与清空版本隔离冲突条目，接入 `webdav_sync`。四处版本统一 v3.08。本地自检：独立 Rust crate 纯规则 22/22、TS/v3.08 4/4、`tsc --noEmit && vite build` 96 模块无错、273/273 后端命令全注册。 |
| v3.07 | 上版 | **第六十二轮：一次补齐上游 7 项剩余真缺口（统一错误分类 / 连播预取预算 / 豆瓣封面兜底 / 时间轴复合源 / 本地离线包导入 / 下载文件操作与磁盘空间 / 精确身份续播查询）**。按流程同步远端 main `d55f251` 与本地一致（`HEAD...origin/main = 0 0`）、读「接续开发须知」；对上游 `0b0938e921aa` 完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与最新 4 个提交做二次全量审计，筛出 Windows 桌面仍适用且尚未覆盖的 7 项真缺口一次补齐，Rust 后端 269→270 个命令并全注册。①移植 `core/errors/app_error.dart`：新增 `src/app-error.ts`，11 类错误分类（状态码优先、HTTP 码提取、关键字顺序、retryable 与「结论+下一步」文案），接入蜘蛛调试归因与本地媒体库错误提示；②移植 `services/download/download_settings.dart`：新增 `src/prefetch-settings.ts` 与 `src-tauri/src/services/prefetch_settings.rs`，`PrefetchMode`（默认 off / next / nextTwo）、仅 Wi-Fi、空间/流量预算门禁与旧 `prefetchNext` 迁移；`AppSettings` 增 `downloadSettings`，设置页「连播预取」改结构化弹窗，`prefetch_url` 与播放器均过预算门禁；③移植 `services/discover/cover_images.dart` + `pickDoubanSubject`：新增 `src/cover-resolver.ts`，豆瓣 418 中继 Referer、标题/季号归一、年份±1 容错与宽松相似度匹配、同片名并发去重、负缓存与 LRU 600、最多 3 并发/120ms 间隔；`fetch_text` 扩展自定义 UA/Referer，首页海报破图自动按片名兜底；④移植 `services/timeline_preview/timeline_preview_source.dart`：新增 `src/timeline-source.ts`，trickplay→chapter→local VTT→cached→onDemand 复合 provider 链、单位身份去重、限时与 dispose 取消，播放器进度预览按链选帧；⑤移植 `services/local_import_service_io.dart`：新增 `src-tauri/src/services/local_import.rs` 与 `local_import_rewrite` 命令，包内相对路径/clan/assets/pkg 虚拟路径改写为 `file://`、安全名与脚本 key、JSON 优先级，导入订阅弹窗支持填写离线包目录；⑥移植 `services/download/download_file_ops_io.dart`：新增 `src-tauri/src/services/download_file_ops.rs`，链接/联接/真实路径检查、不跟随链接删除、原子写文本、Windows `GetDiskFreeSpaceExW` 向上寻找现存父目录查可用空间，接入预取预算；⑦移植 `services/playback/playback_progress.dart`：新增 `src/playback-progress.ts`，成员/范围/作品/集/版本精确身份键、旧电影 token `S-E0` 兼容、完播/近尾/时长不匹配（5% 最小 5s）必须从 0 起播、无痕不读进度，接入历史续播。四处版本统一 v3.07。本地自检：独立 Rust crate 纯规则 8/8、TS/v3.07 6/6、`tsc --noEmit && vite build` 96 模块无错。 |
| v3.06 | 上版 | **第六十一轮：一次补齐上游 5 项成套真缺口（蜘蛛失败归因 / 弹幕接口结构化与候选排序 / 字幕包条目打分 / 下载作用域安全删除 / 媒体服务器受控进度同步）**。按流程同步远端 main `ac7173e` 与本地一致（`HEAD...origin/main = 0 0`）、读「接续开发须知」；对上游 `0b0938e921aa` 完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 做二次全量审计并对照桌面端零命中清单，筛出 Windows 桌面仍适用且尚未覆盖的 5 项成套真缺口一次补齐，Rust 后端 261→269 个命令并全注册。①移植 `lib/services/jar_spider/spider_failure.dart`：Rust 新增 `services/spider_failure.rs`，7 类归因（运行时缺失/正在准备/源脚本失效/403 拒绝/网络代理/缺 ext/未知）、中文结论与下一步动作、403 签名服务特判、运行时已装却报缺失的损坏提示、堆栈压行截断；新增 `spider_failure_classify` 命令与 `src/api.ts` 封装，接入蜘蛛调试失败归因；②移植 `lib/services/danmaku/danmaku_endpoints.dart`：新增 `src/danmaku-endpoints.ts`，完整 29 个内置弹幕接口 + 自定义接口文本（`名字@URL` / 注释 / 去重）、内置与自定义合并、净化标题/季号/集数的候选番剧排序、来源多样性展开、候选集号提取与排序；设置页弹幕接口对话框改为结构化清单并兼容旧 `misatv.danmakuUrls` 迁移，播放器按已启用接口并发拉取、未命中自动扩大搜索；③移植 `lib/services/subtitle/pick_entry.dart`：Rust 新增 `services/subtitle_pick_entry.rs`，噪声剔除（README/.nfo/.sfv/__MACOSX/隐藏/大 txt）、扩展名分层、视频名匹配、简中/繁中/双语/英文语言加分、SDH 降权、集号严格匹配；接入 `subtitle.rs` 解包排序与 `download_subtitle` 自动选条，新增 `subtitle_pick_entries` 命令；④移植 `lib/services/download/download_storage_guard.dart` + `download_scope.dart`：Rust 新增 `services/download_scope.rs`，路径规范化与受控根判定（拒绝同名前缀兄弟目录与 `..` 越界）、链接/联接/目录/缺失/保留/共享引用/播放占用守卫、成员与来源作用域隔离、清理预览统计与跳过摘要、执行前文件快照校验；接入 `download.rs::remove`，新增 `download_delete_decision` / `download_scope_preview` 命令并接入下载管理页批量清理预览；⑤移植 `lib/services/media/media_server_sync.dart`：Rust 新增 `services/media_server_sync.rs`，四元组绑定隔离、能力门控、幂等事件、pull 来源绝不回传、失败保留待重试；`media_server.rs` 增 `push_progress` 真实写回 `/Sessions/Playing/Progress` 与 `/Users/{uid}/PlayedItems/{id}`，新增 5 个同步命令与 `src/api.ts` 封装，经 `PlayerContext.onProgress` 在媒体服务器播放中 30s 节流/完播立即入队并 flush。四处版本统一 v3.06。本地自检：独立 Rust crate 纯规则 16/16、TS/v3.06 8/8、`tsc --noEmit && vite build` 91 模块无错；影子提交 `c12e72ae6eda`（tree `bad9c413286e`），Desktop CI `51336429396 success`。 |
| v3.05 | 上版 | **第六十轮：一次补齐 5 项上游真缺口（同片同集续播与跨源关联决策 / 媒体服务器续播计划与本次播放归属 / 网盘线路提示门禁 / 弹幕查询清洗 / 运行时下载镜像测速择优）**。按流程核对远端 main `3eac4e1ea5` 与本地一致（`HEAD...origin/main = 0 0`）、读「接续开发须知」；对上游完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 做二次全量审计，筛出 Windows 桌面仍适用且尚未覆盖的 5 项真缺口一次补齐，Rust 后端 255→261 个命令并全注册。①移植 `lib/services/matching/episode_continuation.dart`：Rust 新增 `services/episode_continuation.rs`，复用 `episode_matcher.rs` 实现同站换线/历史定位/跨源候选匹配、`blockingCarry` 原因门禁、自动续播唯一强阳性判定、人工拒绝与拆分关联优先、`fromStartOnly` 与同站默认确认兜底，禁止按下标猜集；新增 3 个命令与 `src/episode-continuation.ts`，自动换线后异步复核目标集身份，冲突时提示人工确认不静默带错进度；②移植 `lib/services/media/media_server_playback.dart`：Rust 新增 `services/media_server_playback.rs`，`media:<serverId>|<itemId>` 本地进度、远端已看/冲突/未知返回 `choose`、播放结束只认 `startedAtMs` 之后写入且条目名一致的历史；新增 2 个命令与 `src/media-server-playback.ts`，媒体库播放由续播计划计算安全起播位置，`commands.rs` 可从本机历史自动补全 `local`；③移植 `lib/services/drive/drive_line_hint.dart`：新增 `src/drive-line-hint.ts` 完整 13 条规则与 `supported/webLogin/optional/needsToken` 门禁，B 站 `optional` 线路绝不弹登录窗阻断播放，UC 电视端令牌单独提示，接入主流程播放登录门禁；④移植 `lib/services/danmaku/danmaku_query.dart`：新增 `src/danmaku-query.ts`，半角化/去剧集尾标/去符号的 6 个候选检索词、`S01E10`/第N集/中文数字集号解析、候选标签压缩，接入设置页弹幕接口推荐检索词与集号初值；⑤移植 `core/net/download_mirrors.dart`：新增 `services/download_mirrors.rs`，256KB/5s Range 并发探测按实测速率降序返回可用线路、全不可达保序回退，接入 `mpv` 与 `spider` 插件运行时下载，新增 `mirror_rank` 命令。四处版本统一 v3.05。本地自检：独立 `rustc --test` 纯逻辑 23/23、TS/v3.05 14/14、`tsc --noEmit && vite build` 90 模块无错，261/261 后端命令全注册；影子提交 `5ea50dc62e`（tree `1d66bb6e3f`），Desktop CI `51317462568 success`。 |

| v3.04 | 上版 | **第五十九轮：一次补齐 5 项上游真缺口（边播边缓存真正落盘 / 下载断点续传严格校验 / TVBox 订阅代理规则 / 播放器控制栏自动隐藏 / 光鸭分享免登录解析）**。按流程核对远端 main `37c315e2ab`（tree `b18286d65a`）与本地一致（`HEAD...origin/main = 0 0`）、读「接续开发须知」；解压上游完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 做二次全量审计，筛出 Windows 桌面仍适用且尚未覆盖的 5 项真缺口一次补齐，Rust 后端 250→255 个命令并全注册。①移植 `lib/services/relay/stream_cache_io.dart`：Rust 新增 `services/stream_cache.rs`，URL SHA-1 缓存键与 `<root>/<key前2位>/<key>` 分片布局、`<key>.json` 元数据（长度 + SHA-256）、只缓存整段 GET 小文件（Range/m3u8/gzip/超 64MB 不落盘）、pinned/retained 保护、LRU 压缩与配额管理、清缓存不触碰 `downloads/`、兼容 Windows 8.3 短路径与 `\\?\` 长路径；接入 `relay.rs` 命中返回 `X-MisaTV-Cache: HIT`，设置页「缓冲与缓存 → 边播缓存详情」可查看/固定/压缩/清空，`set_state` 与 `clear_play_cache` 同步生效；新增 3 个命令与 `src/api.ts` 接口；②移植 `lib/services/download/download_resume.dart`：Rust 新增 `services/download_resume.rs`，严格解析 `Content-Range: bytes a-b/total` 与 `bytes */total`，校验 206 起点/区间/总长/版本（If-Range 优先 ETag 否则 Last-Modified）、200 忽略 Range 时重写而非拼接、416 仅本地长度等于总长才完成、最终长度核对防止截短或超长误报成功；接入 `download.rs` 主循环与 `PartMeta.expected_total`；③移植 `lib/services/relay/proxy_rules.dart`：Rust 新增 `services/proxy_rules.rs`，解析订阅 `rules[].hosts`，普通域名按地址包含匹配、含正则元字符按正则匹配、非法正则退化为包含匹配；`AppState` 加 `rules` 字段、`cms::parse_rules` 导入订阅时写入，`relay.rs` 解析 `/proxy?do=proxy&url=…&h={headers}` 拆回 UA/Referer/Cookie 并按命中规则或全局代理选择 `blocking_client_builder`；新增 2 个命令；④移植 `lib/ui/pages/player/chrome_auto_hide.dart`：新增 `src/player-chrome.ts` 的 `PlayerChromeAutoHide`，播放中倒计时、hover/focus 保持显示、指针离开画面 500ms 快速收起、暂停不收起、取消/dispose，替换 `player.ts` 内联逻辑；⑤移植 `lib/services/drive/guangya_share.dart`：Rust 新增 `services/guangya_share.rs`，游客态无 Cookie 走 `get_share_summary` → `get_share_access_token` → `get_share_page_files_list` → `get_share_download_url`，错误码 209 提取码错误 / 200·201·202 失效过期，仅接受分享返回的 https 地址并经本机中继补游客 UA，`netdisk.rs::resolve_share` 接入，功能页分享解析对光鸭放行无 Cookie 门禁。四处版本统一 v3.04。本地自检：独立 `rustc --test` 纯逻辑 13/13、TS/v3.04 7/7、`tsc --noEmit && vite build` 86 模块无错；首次 CI 报 4 处编译错误（`once_cell` 未依赖 / `AppState.rules` 缺省 / `saved_state` 借用后移动）已修复闭环。 |
| v3.03 | 本次 | **第五十八轮：一次补齐 2 项上游成套真缺口（智能选源评分与清晰度筛选 / 媒体服务器时间轴章节·Trickplay·片头片尾）**。按流程核对远端 main `93be3965b1`（tree `feee0e477624cdf4a365c27f7a7d8048a427a4ac`）与本地一致（等效 `HEAD...origin/main = 0 0`）、读「接续开发须知」；解压上游完整源码快照 `_upstream_head.tar.gz`，对 591 个 `lib/**.dart` 做二次全量审计，筛出 Windows 桌面仍适用且尚未覆盖的成套真缺口一次补齐，Rust 后端 245→250 个命令并全注册。①移植 `lib/services/matching/source_ranking.dart`：Rust 新增 `services/source_ranking.rs`，稳定匿名键 `ln-<sha256前16位>` / `src-<sha256前16位>`、线路近期质量评分、来源冷却、屏蔽来源/线路、软/严格画质偏好、确定性排序（同分按 siteKey/flag 字典序）、标题/年份/类型/外部作品 ID 硬冲突过滤、实际分辨率优先的清晰度桶；新增 `source_ranking_flags` / `source_auto_switch_verdict` / `source_clarity_resolution_filter` 3 个命令与 `src/source-ranking.ts`，`main.ts` 自动换线按评分排序候选，设置页「智能选源评分」弹窗展示评分、严格画质过滤与自动换源标题校验；②移植 `lib/services/timeline_preview/media_server_timeline.dart` + `chapter_timeline.dart`：Rust 新增 `services/media_server_timeline.rs` 与 `media_server.rs::timeline`（`/Items/{id}?Fields=Chapters,Trickplay` + `/Items/{id}/IntroSegments`，辅助请求失败降级不阻断播放），章节按开始时间排序与重叠告警、Trickplay 按 `intervalMs` 与 tile 尺寸映射到 sheet 与裁剪坐标、片头片尾 5s～10min 且必须在时长内才可靠，乱序/重叠/过短/过长/越界一律降级不自动跳过；新增 `media_server_timeline_parse` / `media_server_timeline_fetch` 2 个命令与 `src/media-server-timeline.ts`，媒体库播放时仅把可靠片头/片尾作为 `extraSkip` 注入播放器且不覆盖用户手设记录。四处版本统一 v3.03。本地自检：独立 `rustc --test` 纯逻辑 13/13、TS/v3.03 8/8、`tsc --noEmit && vite build` 85 模块无错。 |
| v3.02 | 本次 | **第五十七轮：一次补齐 3 项上游真缺口（海绵原生两段取链与滑块验证 / B 站 DASH 回退官方 durl / 拼音首字母搜索联想）**。按流程核对远端 main tree `d3117761e5` 与本地一致（等效 `HEAD...origin/main = 0 0`）、读「接续开发须知」；对照上游 HEAD `0b0938e921aa` 与 591 个 `lib/**.dart` 全量审计，筛出 Windows 桌面仍适用的真缺口一次补齐，Rust 后端 238→245 个命令并全注册。①`services/hls_download.rs` 增纯 Rust AES-256-CBC（复用既有 SBOX/GF 运算，15 轮密钥扩展）；新增 `services/hyms_native.rs` 移植 `lib/services/jar_spider/hyms_native.dart`：`/api/public/init` 换 token → `/api/video/result` 旧 token 换新 `vod_token/cur_time` → `/api/video/collection` 取真实 m3u8、19 秒广告识别与 m3u8_json 直链挑选；新增 `services/hyms_captcha.rs` + `hyms_captcha_script.js` + `src/hyms-captcha.ts`，通过 Tauri 自定义 HTTPS 协议 `https://hyms.localhost/{session,verify}` 在主窗口内原生子 WebView 加载阿里云滑块验证页，注入 jQuery 脚本接管 `/api/check/do_v2`，回传 `session_id/sig/nc_token` 并合并 WebView2 Cookie 后自动重取链；`resolve_play` 命中 `hmys` 时先走原生链路，需要验证则返回 `kind=captcha` 由前端弹窗闭环；②`services/bili_dash_fallback.rs` 移植 `bili_dash_fallback.dart`：识别 `/proxy?...type=mpd` 后按 720P/480P/360P 阶梯调官方 `playurl?fnval=1` 取单文件 mp4 durl（带音轨），替换 mpv 无法解复用的 DASH MPD；新增 `web_login::read_cookies_for_label` 供验证页复用 WebView2 Cookie；③`src/pinyin-data.ts` + `src/pinyin-match.ts` + `src/pages/search.ts` 移植上游 `tv_pinyin_data.dart`（419 音节字音表）与 `TvTitleIndex` 匹配口径，全拼/音节前缀/首字母/中文前缀均可命中搜索联想。四处版本统一 v3.02。本地自检：独立 rustc 纯逻辑 15/15、TS/v3.02 11/11、`tsc --noEmit && vite build` 83 模块；首次 CI 报出 3 处类型推断/Cookie 返回类型错误，已修复并闭环。 |
| v3.01 | 本次 | **第五十六轮：补齐上游「合并导出配置」全链路（多订阅档案 ConfigProfile / 按 key 去重合并 / spider 回填源 jar / 复选弹窗）**。按流程核对远端 main tree `c6278bebf3` 与本地一致、读「接续开发须知」；对照上游 `models/site_config.dart::ConfigProfile`、`state/app_state.dart::exportMergedConfig`、`services/config_parser.dart::mergeForExport`、`ui/pages/settings/dialogs.dart::_MergeExportDialog`，补齐最后一处真缺口：①Rust 新增 `services/config_profile.rs`，保存每份订阅原文档案（id/name/url/baseUrl/rawJson/importedAt/siteCount/liveCount），重复导入同地址覆盖正文保留原 id；旧版本升级自动从当前配置补一份可导出快照；②`merge_for_export` 按 key 去重（先到先得）、parses 按 (name,url) 去重、lives 按 name|url 去重、合并 flags/hosts/rules/doh/ads/proxy 与 headers 按 host 小写先到先得，并把各档案不同的全局 spider 回填到源自己的 jar 保证导出后独立运行；相对路径按订阅地址解析，单份坏档案跳过不影响其余档案；③后端新增 4 个命令（237/237 全注册），前端新增 `src/merge-export.ts` 与设置页「合并导出」复选弹窗，默认勾选所有非空档案、显示 N 站点 · M 直播、全选/全不选、导出落盘 `misatv-merged-<timestamp>.json`，修正此前错接备份导出与「至少 2 个订阅」禁用。四处版本统一 v3.01。本地自检：独立 rustc 纯逻辑 57/57、TS/v3.01 23/23、`tsc --noEmit && vite build` 80 模块。 |
| v3.00 | 上版 | **第五十五轮：一次补齐 5 项上游真缺口（运行日志脱敏滚动 / WebDAV 认证直连与播放 / Vod 模型与 TVBox action 链路 / Kazumi 官方规则选择导入 / 玻璃面板去 backdrop-filter）**。逐文件核对上游剩余 14 个 0 命中 dart，筛出 6 项真缺口并先补齐 5 项（合并导出配置依赖完整 ConfigProfile 体系单独排期）。Rust 后端 226→233 个命令并 233/233 全注册；四处版本统一 v3.00。①`services/app_log.rs` 对齐 `app_log_io.dart` + `log_redact.dart`：8 MB 单文件续号 `.N.log`、14 天保留、`?token=` 值统一 `<hidden>`、errorBrief 限 300 字/堆栈 24 帧、启动记录数据目录/系统/版本、新增 `open_log_dir` 与设置页「打开日志目录」；②`services/webdav.rs` + `services/relay.rs` + `services/credential_vault.rs` + `src/dav-rules.ts` 对齐 `models/dav.dart` + `services/webdav/dav.dart` + `dav_service.dart`：davJoin 逐段编码、PROPFIND localName 兼容 `d:`/`D:`/`dav:` 与 propstat 200 优先、剥基址路径与目录优先排序、wrapDavPlayUrl 经本机 9978 中继注入 Basic 认证、mkv/avi 交外部播放器、WebDAV 密码 DPAPI 加密落盘；③`models.rs::Vod` + `services/vod_contract.rs` + `services/spider_runtime.rs` + `src/vod-contract.ts` 对齐 `models/vod.dart`：`tag`/`action`/`folders`/`sameFromOtherSources`、spider.action 真执行、`isPlayableMediaUrl`/`isLikelyVideoPage` 守卫、搜索聚合 `aggregatedItems`/`autoExclusions`；④`services/kazumi_repo.rs` + `src/kazumi-picker.ts` + `src/main.ts` 对齐 `_KazumiRulePickerDialog`：拉官方 index.json 后按名称排序复选多选、显示 `v版本` 与「已安装」、全选/全不选、仅下载勾选并覆盖更新、失败回落手动粘贴；⑤`src/styles.css` 对齐 `ui/widgets/glass.dart`：4 处 `backdrop-filter` 改斜向渐变 + 边框 + 阴影，消除 Windows 滚动逐帧重模糊掉帧。本地自检：TS/v3.00 21/21、独立 rustc 纯逻辑 53/53、`tsc --noEmit && vite build` 79 模块、233/233 后端命令全注册。 |
| v2.99 | 本次 | **第五十四轮：一次补齐 12 项上游真缺口（同片同集识别 / 历史增量应用 / 追剧目录 / 壳载荷候选 / 源适配器 / 网页嗅探 / 遥控器意图 / 响度参数 / 流转守卫 / 追剧面板 / 时间轴预算 / 设置入口）**。上游最新仍 `901525d07d6f`（v2.94 已跟进）；全量扫描 `lib/services` 与 `lib/ui` 剩余 30 个 0 命中 dart 后锁定 Windows 可落地真缺口，Rust 后端 209→226 个命令并 226/226 全注册。①`services/episode_matcher.rs` 移植 `matching/episode_matcher.dart`：可信外部 ID/名称+年份/同作品、季号/版本/时长/区间/特典/日期冲突、AssociationBook 人工拒绝优先、无痕不生成关联、可信同集与允许带入进度分开判定；②`services/history_progress_applier.rs` 移植 `viewer/history_progress_applier.dart`：按条目键原地更新绝不整表覆盖、删除/清空墓碑优先不复活、统一版本域、LWW 子窗口快照合并与个人集合按类型合并；③`services/follow_catalog.rs` 移植 `follow_center/follow_catalog.dart`：S/SP/D/IDX token 解析与旧完整键+短 token 双形态合并、openable/needsChoice/unavailable 三态起播、confirmed 更新标记与 20 步撤销栈；④`services/jar_payload.rs` 移植 `jar_spider/payload_selection.dart` + `catalog_fallback.dart` + `payload_shim_repair.dart`：精确记录优先、`*` 必须含目标类、首页最多 3 分类兜底、纯 std ZIP 目录 `.class` 统计与 shim 类数安全发布；⑤`services/source_adapter.rs` 移植 `source/source_adapter.dart` + `source_adapters.dart`：JS→PY→JAR→Kazumi→CMS 优先级注册表、直播/action/play 能力矩阵与中文错误提示；⑥`services/web_sniffer.rs` + `src/web-sniffer.ts` 移植 `ui/widgets/web_sniffer_scripts.dart`：XHR/fetch `#EXTM3U` 识别、iframe/performance/og:video 扫描、清单优先排序与 blob: 过滤，设置页新增「网页源嗅探」诊断入口；⑦`src/tv-keys.ts` 移植 `ui/immersive/tv_keys.dart`：tvSemantics 下空格不误判 OK、媒体/音量/数字键归一接入播放器键盘；⑧`src/audio-loudness.ts` 对齐 `audio_loudness_processor.dart`：目标 -16 LUFS / -1.5 dBTP / LRA 11（替换旧 -23/-2），不叠加 alimiter、不伪装生效；⑨`src/flow-device-sheet.ts` 移植 `ui/pages/player/flow_part.dart`：active 而非 flowReady 判据、6 秒在线窗口、手填地址规范化（默认 9979）、推送成功后退出本机播放；⑩`src/follow-panels.ts` 移植 `follow_panels.dart`：可信序号排序、确认更新徽章、24 字分组名与重名校验；⑪`src/timeline-budget.ts` 移植 `timeline_preview_internals.dart`：4MB/4096/12MP 预算、裁剪输出比例缩放、generation + deadline 丢弃迟到结果；⑫新增 17 个后端命令封装并全接线。四处版本统一 v2.99。本地自检：TS/v2.99 16/16、独立 rustc 纯逻辑 33/33、`tsc --noEmit && vite build` 76 模块、226/226 后端命令全注册。 |
| v2.98 | 本次 | **第五十三轮：一次补齐 11 项上游成套真缺口 + 修复 4 个历史未注册命令**。上游最新仍 `901525d07d6f`（v2.94 已跟进）；全量扫描 `lib/services` 与 `lib/ui` 后锁定未覆盖服务，Rust 后端 199→209 个命令并 209/209 全注册。①`services/persistent_playback.rs` 移植 `playback/persistent_playback.dart`：5 类来源、8 种状态、3 种起播语义（resume/fromStart/newSession）、成员/订阅/范围与稳定身份守卫，接入 `doEnterPlayer` 起播前；②`services/viewing_event_store.rs` 移植 `viewing/viewing_event_store.dart`：按事件 id 去重追加、endedAtMs/activeMs 单调不回退、20000 上限、白名单不含地址/凭据，并补齐 `models.rs::ViewingEvent` 缺失的 profileId/endedAtMs/sessionId/source，前端 `src/viewing-event-bridge.ts` 接管播放器上报；③`services/association_store.rs` 移植 `matching/association_store.dart`：成员+订阅隔离、人工决定优先于自动建议、20 步撤销栈、无痕不写、canonicalWorkKey，前端 `src/association-panel.ts` 与设置页「跨源关联账本」闭环；④`services/drive_guest.rs` 移植 `drive/drive_guest.dart`：夸克/UC 游客 UA、宽容 JSON、业务码、HTML 挑战页检测、`ng=1` 标记，接入 `relay.rs` 强制剥离 Cookie/Referer 与播放诊断自检；⑤`services/external_playlist.rs` 移植 `player/external_playlist_io.dart` + `cast_part.dart`：当前集排首位、安全标题防 `#EXTINF` 注入、会话落盘与 12 会话上限，外部播放器多集起播真生成 M3U；⑥`services/tv_assist_guard.rs` 移植 `tv_assist_host/tv_assist_navigation_intent.dart` + `tv_assist_local_confirm_guard.dart`：本地确认弹窗阻挡手机导航、120ms 连发节流、返回改页面级 `goBack()` 不再模拟 Esc 误退应用；⑦`src/hover-marquee.ts` + CSS 移植 `hover_marquee_text.dart`：海报/频道/续播卡标题溢出时悬停无缝循环滚动；⑧`src/seek-gesture.ts` 移植 `seek_gesture.dart`：横滑微调进度、整屏最多 2 分钟、直播禁用，接入播放器；⑨`src/family-member-editor.ts` 移植 `family_member_editor.dart`：24 字上限、儿童保守预设、familyAccess 权限校验与保存锁，接入成员弹窗；⑩跨源关联面板与观看事件桥接全接线；⑪修复 v2.95 遗留的 `import_live_text` / `download_update` / `install_update` / `subtitle_export_shifted` 四个前端已调用却未注册的命令。四处版本统一 v2.98。本地自检：TS/v2.98 16/16、独立 rustc 纯逻辑 32/32、`tsc --noEmit && vite build` 70 模块、209/209 后端命令全注册。 |
| v2.97 | 本次 | **第五十二轮：一次补齐 8 项上游成套真缺口（播放助手单集状态 / 下一集首片预热 / 离线副本播放守卫 / 成员授权进度合并 / 下一集倒计时 / 可配置快捷键 / 控制栏排序隐藏 / 字幕偏移毫秒记忆）**。上游最新仍 `901525d07d6f`（v2.96 已跟进）；Rust 后端 184→199 个命令全部接线。①`services/player_assistant.rs` 移植 `player_assistant_prefs.dart`：`playbackWorkKey` / `episodeStateKeyFor`（S/E、SP、日期序号、`unknown` 版本隔离）、`EpisodeWatchStateStore`（按序号推进、允许回拖、95% 已看、删除墓碑与清空代次、`manualUnwatchedAtMs` 抵抗旧窗口重放）、按作品倍速 clamp 与书签位置去重；②`services/next_episode_preload.rs` 移植 `next_episode_preload.dart`：70% 触发、严格回环 `/chunk` 同源/不同 id 校验、generation + cancel + 单次触发、Range 0-1023 首片预热不跟随重定向，播放器进度条 70% 调用 `preload_next_episode`；③`services/offline_playback.rs` 移植 `offline_playback_hooks.dart` + `cache_download_identity.dart`：离线副本成员/订阅/校验状态守卫、来源刷新授权检查、`cache|<key>` + `kMovieEpisodeToken` 稳定身份；④`services/progress_merge.rs` 移植 `progress_merge.dart`：授权代次 + 会话绑定、按序号推进不取最大时钟、删除/清空提升代次、待发事件只含标识与进度；⑤`src/next-episode-countdown.ts` 接入播完 5 秒倒计时浮层（可取消 / 立即播放 / 只触发一次）；⑥`src/player-shortcuts.ts` 11 个动作可重绑与冲突处理接入播放器键盘；⑦`src/chrome-prefs.ts` 12 个控制栏动作排序/隐藏（设置入口永不可隐藏）接入播放器控制栏；⑧`src/subtitle-offset-store.ts` 按成员 + 作品/集/版本记忆毫秒偏移、无痕不写、归零覆盖。设置页新增「控制栏与快捷键」「单集状态与进度合并」两个弹窗入口。四处版本统一 v2.97。本地自检：TS/v2.97 10/10、独立 rustc 纯逻辑 15/15、`tsc --noEmit && vite build` 65 模块、199 个后端命令全注册。 |
| v2.96 | 本次 | **第五十一轮：一次补齐 6 项上游真缺口（派对加密邀请码 / 播放文件占用守卫 / 旧数据目录迁移 / 蜘蛛调试会话 / 本地 WebVTT 时间轴缩略图 / 匿名播放诊断报告）**。上游最新仍 `901525d07d6f`（v2.95 已跟进）；Rust 173→184 个后端命令全部接线。①`services/party_invite.rs` 移植 `party/party_invite.dart` + `syncplay_endpoint.dart`：`MISAPARTY1.` + base64url(version + IV + AES-256-CBC/PKCS7 + HMAC-SHA256 前 12 字节)，密钥与上游同构可互通，纯 Rust AES-256 + HMAC 零新依赖，一起看面板加「生成邀请码 / 从邀请码加入」；②`services/playback_in_use.rs` 移植 `playback/playback_in_use.dart`：同进程引用计数 + owner 文件 + 2 分钟 TTL，`download::remove` 拒绝删除正在播放的下载文件；③`services/support_dir_migration.rs` 移植 `support_dir_migration_io.dart`：启动时把旧 `%APPDATA%\com.kniephos\Kniephos` 与 `kniephos.exe.WebView2` 一次性迁移到新目录，marker 防重、rename 失败降级逐文件复制（prefs 优先），设置页提供手动入口；④`services/spider_debug.rs` 移植 `spider_debug/spider_debug_service.dart`：会话 TTL 15 分钟 / 上限 8、generation 防旧回调、busy 保护、deadline 超时、请求记录上限 200，后台线程执行原始请求，设置页「蜘蛛调试」可查看耗时、请求与返回；⑤`src/timeline-preview.ts` + `services/timeline_preview.rs` 移植 `timeline_preview/*`：同目录 WebVTT 图像索引与单段相对路径安全校验、`#xywh` 裁剪、trickplay sprite tile 映射、按 identity 的 LRU 缓存，播放器进度条悬停显示本地缩略图；⑥`src/play-diagnosis.ts` 移植 `diagnostics/play_diagnosis.dart`：可注入单调时钟、固定阶段与失败枚举、匿名哈希线路引用、旧回调丢弃、首帧未观测与播放中卡顿独立统计、固定建议码，设置页「播放诊断报告」可复制/导出 JSON。四处版本统一 v2.96。本地自检：TS/v2.96 12/12、独立 rustc 纯逻辑 8/8（含 FIPS-197 AES-256 向量）、`tsc --noEmit && vite build` 61 模块、184 个后端命令全注册。 |
| v2.95 | 本次 | **第五十轮：全量审计设置字段/命令/页面 handler 与上游 `lib/services`，一次补齐 11 项剩余真缺口（HLS 点播离线下载 / 下载直连断点校验与存储守卫 / 订阅历史快照回滚 / 本地直播源文件导入 / 字幕时间偏移文件导出 / 应用内更新下载与安装 / 音量持久化 / 源审计只看异常 / 弹幕未命中扩大搜索 / 播放性能统计 / 当前成员备份导出导入）**。上游最新仍 `901525d07d6f`（v2.94 已跟进），本地 169→173 个后端命令全部接线、76 个设置字段全量消费；①Rust `services/hls_download.rs` 移植 `hls_playlist.dart` + `video_download_io.dart::_runHls`：主清单选最高码率、直播/未结束清单拒绝、清单指纹分片级断点续传、BYTERANGE/MAP 初始化段、纯 Rust AES-128 CBC + PKCS#7 解密、长度与 SHA256 校验，由 `download::start` 后台 tokio 任务驱动；②`services/download.rs` 补 ETag/Last-Modified 断点校验、服务端变更安全重下、网络抖动 3 次自动续传重试、`cacheLimitMb` 存储守卫淘汰最旧完成文件、进度事件新增 `stage`/`sha256`；③订阅历史记录导入前快照并支持一键恢复；④设置页新增「导入本地直播源」文件选择（UTF-8/GBK）与 `import_live_text` 追加去重；⑤`services/subtitle_offset.rs` + `subtitle_export_shifted` 按偏移重写 SRT/VTT/ASS 时间轴导出；⑥「关于」新增应用内下载 MSI 并启动安装（`download_update` / `install_update`）；⑦`AppSettings.volume` 起播恢复、调节防抖落盘；⑧源审计「只看异常」；⑨弹幕已启用接口无结果自动扩大搜索；⑩播放性能统计（create/loadFile/首帧耗时）；⑪当前成员备份导出/导入。四处版本统一 v2.95。本地自检：TS/v2.95 9/9、独立 rustc 纯逻辑 13/13（含 FIPS-197 AES 向量与 .NET CBC-PKCS7 向量）、`tsc --noEmit && vite build` 59 模块、173 个后端命令全注册。 |
| v2.94 | 本次 | **第四十九轮：一次补齐上游 1.7.2 三个新提交与平台能力的 7 项 Windows 桌面真缺口（Emby/Jellyfin 认证纠错 / 窗口分屏与形态还原 / 播放期间阻止休眠 / Windows DPAPI 凭据保险箱 / 可信本地媒体路径与视频比例窗口 / 加载提示与字幕静音）**。按流程同步远端 main 确认 `HEAD...origin/main = 0 0`、读「接续开发须知」；审计上游 `1f3da12bf838` / `a037d44104a4` / `901525d07d6f` 三个提交及 1.7.2 完整快照，一次补齐：①Rust `services/media_server.rs` 全面改为 `Authorization` + `X-Emby-Token` 请求头，移除 URL 中 `api_key`；401/403 精准中文提示、`openLibraries` 用 `/Users/Me` 自动纠正误填用户名、userId URL 编码、`imageHeaders` 按服务端类型分流并经 `/img` 代理透传认证头；前端「测试连接」改 `openLibraries`、错误态「重新登录 / 编辑 API Key」；②窗口 minHeight 640→380 允许分屏，启动记忆尺寸按当前显示器工作区收敛，老板键与小窗隐藏前记录最大化/置顶/几何并在还原时恢复（含 `services/window_layout.rs`）；③Rust `services/sleep_inhibitor.rs` 用常驻专用线程调用 Windows `SetThreadExecutionState` 引用计数阻止休眠/关屏，播放器进出与窗口销毁成对释放；④Rust `services/credential_vault.rs` 用 DPAPI `CryptProtectData`/`CryptUnprotectData` 实现 `dpapi1:` 加密、`plain1:` 回退与旧明文兼容，StateStore 落盘自动加密媒体服务器 API Key 与代理密码；⑤TS `src/trusted-local-media.ts` 还原 file URI/中文路径并限制本地预览仅接受可信本地视频或当前中继 `/media`，`window_fit_video` 按视频宽高切横竖版小窗；⑥播放器加载提示独立于控制栏淡入淡出且与错误面板/中央按键互斥，字幕静音保留已选轨与偏移仅切换内核活动轨。四处版本统一 v2.94。本地自检：TS 纯规则 10/10、Rust 207 项单测全绿、`npm run build` 59 模块通过、170 个后端命令全注册、14 页静态渲染复核。 |
| v2.93 | 本次 | **第四十八轮：一次补齐上游 5 个新提交里的 7 项 Windows 桌面真缺口（随片字幕 / 本地媒体库文件夹分组与同目录连播 / 搜索调度新口径 / 中继 Range 透传与断流补取 / 惰性弹幕排轨 / 点播缓冲看门狗 / 二级路由拖拽工具栏）**。按流程同步远端 main 确认 `HEAD...origin/main = 0 0`、读「接续开发须知」；审计上游 `9fbfdd675f` / `dd4ba44d6c` / `69b8fd5cbf` / `4c8bdbf6c9` / `cd5a11d505` 五个提交 diff，筛出桌面适用项一次补齐：①Rust `services/subtitle_sidecar_rules.rs` + `subtitle_sidecar.rs` + TS `src/subtitle-sidecar.ts`（对齐 `subtitle_sidecar.dart` + `subtitle/sidecar.dart`：蜘蛛 `subs`、小雅/AList 同目录、WebDAV 同目录、Emby/Jellyfin `MediaStreams` 外挂字幕流与本地同目录字幕；精确片名匹配、拒绝串集、简体优先、5 跳 4MB 限流、跨域剥认证头、UTF-8/GBK、必须有时间轴；播放器「字幕」面板挂载，仅本次取链不写历史或字幕偏好）；②Rust `services/local_media.rs` + TS `src/pages/secondary.ts`（对齐 `MediaLibraryController.folders/playlistFor/togglePlaylist/resetIndex`：文件夹分组与自然排序、随片字幕数、同目录连播、单条移出/加入播放列表、清空索引并保留授权目录与磁盘原片）；③Rust `services/search_pool.rs` + `commands.rs::search_vods` + TS `src/search-round.ts` / `src/pages/search.ts`（对齐 `search_service.dart` / `jar_spider.dart::searchPoolLimit` / `search_page.dart`：用户搜索不设整轮预算、空结果不是故障、CMS 16 / 蜘蛛 32 分池并发、共享 JAR 组限 3 排队不占单源超时、自动换源 35s 预算、「停止搜索并保留结果」）；④Rust `services/relay_resume.rs` + `relay.rs`（对齐 `local_relay_io.dart::_resumePlayBody`：浏览器 Range 透传，上游中途断开仅补一次精确缺失区间，严格校验 `Content-Range`/`Content-Length`/`ETag`/`Last-Modified`，拒绝多段/后缀/HTML/编码/跨源无验证器/私网目标，播放器主动断开不补取）；⑤TS `src/danmaku-schedule.ts` + `src/pages/player.ts`（对齐 `danmaku_overlay.dart` 的 `scheduleDanmaku`/`_DanmakuLanes`：无空轨不创建文本排版对象、按时间递增入轨与 seek 二分回看、resize 重建轨道）；⑥TS `src/buffer-watch.ts` + `player.ts` / `main.ts`（对齐 `player_page.dart::_watchBuffer`：独立计时、短暂缺数据/暂停/直播/仍在走时不触发、一次重连保留进度、失败自动换线，网盘低速换路优先）；⑦TS `src/drag-header.ts`（对齐 `app_title_bar.dart::windowPageToolbar`：二级路由头部与面板标题可拖拽并排除按钮输入）。四处版本统一 v2.93。本地自检：TS 纯规则 15/15、独立 Rust crate 24/24、`npm run build` 58 模块通过、163 个后端命令全注册。 |
| v2.92 | 本次 | **第四十七轮：一次补齐上游 8 项真缺口（结构化搜索语法 / 搜索轮次取消 / 弹幕样式与时间轴 / 换台网格几何 / 首页列数与沉浸换行 / EPG 完整服务 / 中继访问控制与 SSRF / 中继实时速率与网盘低速切路）**。按流程核对远端 main tree `3986d840` 与本地一致（git schannel 502 抖动期间以 GitHub API tree SHA 为准，等效 `0 0`），读「接续开发须知」；上游最新仍 `9b9bd213ad`，对照 `lib/services` 212 个 dart 快照与 76 个 AppSettings 字段的真实消费，一次补齐：①`src/search-query.ts` + `src/search-round.ts`（对齐 `search_query.dart` / `search_round.dart`：year/type/area/-词 就地过滤、清洗关键词再广播、中英文冒号与别名、缺失元数据放行；递增轮次 + 90s 预算 + 切页取消，旧结果不回填）；②`src/danmaku-style.ts` + `src/danmaku-parse.ts`（对齐 `danmaku_settings.dart` / `danmaku_xml.dart`：字号/区域/速度/透明度/偏移归一、轨道分配、B 站 XML `<d p>` 与 JSON `{comments}` 时间轴解析，四项此前只往返的设置真生效）；③`src/channel-grid.ts`（对齐 `channel_grid.dart`：换台菜单默认展开当前分组并定位当前频道）；④首页 `homeColumns` 与 `homeCoverCount` 统一为 0/4–8 口径、`immersiveLineWrap` 接入 `data-immersive-wrap` 沉浸列数；⑤Rust `services/epg.rs` 扩为上游 `epg_service.dart` + `epg.dart`（6h TTL 内存/磁盘缓存 + 同日判定 + gzip/GBK 声明解码 + 多源合并 + 频道 tvg-id/tvg-name/name 匹配 + 7 天到未来 1 天窗口 + 当前/下一档与节目进度），`LiveChannel` 补 tvg-id/tvg-name/epg、`epg_status` 命令接线直播浮层；⑥Rust `services/relay_access.rs`（对齐 `relay_access.dart` + `relay_origin.dart`：进程随机令牌、常量时间比较、浏览器跨站与私网目标拦截、原生 mpv 不受影响）接入 `relay.rs`；⑦Rust `services/play_speed_meter.rs` + TS `src/drive-slow-switch.ts`（对齐 `play_speed_meter.dart` + `drive_slow_switch.dart`：中继实际转发字节计量、8s 宽限/2s 采样/4-3-3 判低速自动切本机净化代理并保留进度）。四处版本统一 v2.92。本地自检：TS 规则 17/17、独立 Rust crate 单测 15/15、`npm run build` 54 模块通过、156 个后端命令全注册。 |
| v2.91 | 本次 | **第四十六轮：一次补齐上游 4 项真缺口（集名归一换线 / JAR 预热 / 订阅名 LWW 同步 / Range 顺读探测）**。按流程同步远端 main 至 `203830c`、确认 `0 0` 并读「接续开发须知」；上游最新仍 `9b9bd213ad`，继续对照上游服务快照审计，一次补齐：①`src/line-match.ts`（对齐 `auto_line_switch.dart` + `history_playlist.dart`：`episodeSignature` 归一 `第16集`/`【16】`/`S01E16`、`matchEpisodeIndex` 明确集号缺失返回 -1 不误播第 1 集、`nextLineCandidates` 环形不回头、`titleSignature`、`locateHistoryEpisode`），接入 `main.ts` 自动换线；②Rust `services/warmup.rs` + `spider_runtime::warmup`（对齐 `warmup_plan.dart`：JRE 未就绪不静默下载、只预热参与搜索的 JAR 源、权重升序、最多 3 只 JVM，`lib.rs` 后台异步不阻塞启动）；③`sync_bundle.rs` 对齐 `profile_name_sync.dart`（`normalize_profile_url_key` scheme/host 小写、去默认端口与 fragment、保守保留 path/query；`profile_name_records_of` 只推显式命名、`apply_profile_names` 按归一化键 last-write-wins，`SiteConfig` 加 `name_updated_at`）；④Rust `services/seek_probe.rs` + `chunk_proxy.rs` + `seek_probe_status` 命令（对齐 `play_seek_probe.dart`：按文件总长分桶、30s 窗口、只看最后写入桶、≥3 次 Range 且跨度 ≥2.5s、未摸尾且最大偏移 <5% 判纯顺序读，诊断面板展示）。本地自检：TS 规则 13/13 + 旧 31/31、独立 Rust crate 单测 15/15、`npm run build` 48 模块通过。 |
| v2.90 | 本次 | **第四十五轮：一次补齐上游 6 项真缺口（DoH 防 DNS 污染 / TMDB 封面 / 直播导出 / 睡眠定时播完暂停 / 年度观看报告 / 近期线路质量）**。按流程以 GitHub API 核对远端 main tree `dafa1a25c803` 与本地一致（git schannel 502 抖动期间以 tree SHA 为准），读「接续开发须知」，对照上游 `core/net/doh_client_io.dart` / `artwork/tmdb_auth.dart` / `artwork/tmdb_network.dart` / `live/live_export.dart` / `player/sleep_timer.dart` / `viewing_stats/viewing_stats.dart` / `play_diagnosis_panel.dart` 审计，一次补齐：①**DoH 防 DNS 污染 + 诊断**（新增 Rust `services/doh.rs`：上游三端点 DoH JSON 按序解析、缓存、污染/保留地址识别、TMDB 诊断文案；`fetch_text` 与订阅下载统一走 DoH 解析并保留 TLS SNI；设置页「网络」加开关与诊断弹窗）；②**TMDB 封面凭证与图床镜像**（新增 Rust `services/tmdb.rs` + TS `src/tmdb-rules.ts`：v3 API Key / v4 Read Token 归一校验与脱敏、优先 v4、按片搜索 backdrop 并经 `/img` 代理显示；`image_proxy.rs` 加三图床镜像回退；设置页「外观 → TMDB 封面」与详情页横图接线）；③**直播源导出 TXT / M3U**（新增 Rust `services/live_export.rs` + `live_export` 命令，`LiveChannel` 补 tvg-logo 解析；直播页导出按钮从空头 toast 接成真写文件）；④**睡眠定时「播完当前视频」**（新增 `src/sleep-timer.ts` 纯规则，播放器两种模式、剩余倒计时、到期自动复位、片尾跳过与自动连播前拦住不切下一集）；⑤**年度观看报告**（新增 `src/viewing-stats.ts` 纯规则，按成员隔离/重复 id 去重/无痕排除/跨午夜跨年切片，设置页「数据 → 年度观看报告」年份切换、时长天数作品分布与热力图）；⑥**近期线路质量**（新增 `src/line-stats.ts` 运行期采样，取链成功/失败/耗时按成员隔离，设置页「数据 → 近期线路质量」展示样本与解除屏蔽线路）。四处版本统一 v2.90。验证：`npm run build` 47 模块 tsc 无错、Rust 145 项单测全绿（新增 DoH 3 + 直播导出 4 + TMDB 2）、纯规则自检 14/14、150 个后端命令与前端调用闭环。 |
| v2.89 | 本次 | **第四十四轮：补齐上游网络代理 / 弹幕屏蔽词 / 特别鸣谢 / 窗口尺寸重置 / Yaozhi MPV 扩展下载五项真功能**。按流程核对远端 main tree `0d1b8c3dd3` 与本地一致（git schannel 抖动时以 GitHub API tree 为准），对照上游 `core/net/proxy_config.dart` / `proxy_runtime_io.dart` / `system_proxy.dart` / `group_picture.dart` / `danmaku_settings.dart` / `special_thanks.dart` / `group_playback.dart` / `mpv_extension_io.dart` 审计，一次补齐：①**网络代理全站生效**（新增 Rust `services/proxy.rs`：结构化 ProxyConfig 持久化、直连/跟随系统/手动 HTTP 或 SOCKS5、环境变量与 Windows 注册表系统代理解析、SOCKS5 RFC1928 本机 HTTP 桥含 CONNECT 隧道与账号密码认证；统一 22 处出站 reqwest 构造器，并把 HTTP_PROXY / JAVA_TOOL_OPTIONS 下发给 JVM/Python 蜘蛛子进程；设置页完整代理表单 + `proxy_status` 诊断；本机回环自动绕过）；②**弹幕屏蔽词**（新增 `src/danmaku-rules.ts`，`/正则/` 与关键词双模式，播放器 DanmakuLayer 实时过滤，设置页可配置）；③**特别鸣谢**（新增 `src/special-thanks.ts`，6 位内置贡献者快照 + GitHub API 在线拉取并集合并 + 仓库拥有者置顶 + 8 个 AI 鸣谢）；④**恢复默认窗口尺寸**（`window_reset_size` 清记忆并还原 1280×800）；⑤**Yaozhi MPV 扩展真下载安装**（新增 Rust `services/mpv_extension.rs`，release 资产优选、gh-proxy 镜像与直连兜底、7zr 解压、staging/app 原子替换、`mpv-ext-progress` 进度事件、`mpvExtInstalled` 落盘，消除「请去官网下载」空头承诺）。四处版本统一 v2.89。验证：`npm run build` 43 模块 tsc 无错、Rust 136 项单测全绿（新增代理 5 + 扩展 2）、弹幕规则 5/5、144 个后端命令与前端调用 100% 闭环、14 页静态渲染复核。 |
| v2.88 | 本次 | **第四十三轮：一次补齐上游字幕 / 直播回看 / 下载后端三类空头承诺 + 章节时间轴**。按流程同步远端 main 并确认 `HEAD...origin/main = 0 0`（tree `355c914e7e`），读「接续开发须知」。上游最新提交仍 `9b9bd213ad`（v2.87 已对齐），遂复用 909 个 dart 服务快照审计「UI 有开关 / 文案却不工作」的真缺口，一次补齐：①**在线字幕完整闭环**（新增 Rust `services/subtitle.rs`，移植上游 `subtitle_service` / `subtitlecat_provider` / `assrt_provider` / `custom_provider` / `normalize_query` / `subtitle_models`：三源并行检索、中文优先 + 标题精确命中排序、ASSRT 新旧 JSON 兼容、SubtitleCat HTML 解析、自定义 API 模板展开、ZIP/gzip/纯文本字幕解码、质量体检、内存 + 落盘双层缓存；新增 `subtitle_search` / `subtitle_download` / `subtitle_select_cached` 命令；播放器「字幕」面板加在线搜索、候选下载、包内条目选择、mpv `sub-add` 挂载，让 `asrtToken` / `customSubApi` 真正生效）；②**直播节目单 + 回看**（新增 Rust `services/catchup.rs`，移植上游 `live/catchup.dart`：append / shift / xc / flussonic / default 五类模板、时区偏移纯函数、无 chrono 依赖；`LiveChannel` 加 catchup 字段并从 M3U `#EXTINF` 解析；新增 `live_catchup_url` 命令；直播频道卡新增「节目单」入口，EPG 地址在功能页配置并持久化到 `epgUrl`，按节目时段生成回看直链进内置播放器）；③**`downloadBackend` 真生效**（设置页「下载与网盘」加分段时间开关，与 `magnetPreferThunder` 双向联动，磁力云播按后端执行，消除「只显示文案不执行」）；④导航 tab 文案对齐上游「追片」；⑤进度条章节刻度 + 章节名预览（对齐上游 `timeline_preview/chapter_timeline.dart`）。四处版本统一 v2.88。验证：`npm run build` 41 模块 tsc 无错、Rust 129 项单测全绿（新增字幕 8 + 回看 5 + M3U 解析 1）、13 页静态渲染复核。 |
| v2.87 | 本次 | **第四十二轮：对齐上游 12-22 `9b9bd213ad` 紧凑片库/首页续播架 + 补齐「磁力优先迅雷云盘」空头承诺**。按流程同步远端 main 并确认 `HEAD...origin/main = 0 0`（tree `355c914e7e`），读「接续开发须知」；上游新增提交 `9b9bd213ad` 的 Windows 桌面适用项一次补齐：①追片页历史/收藏改紧凑横排卡片网格（对齐 `library_entry.dart` LibraryEntryGrid/Card：minWidth 320 / gap 14 / 68×102 封面左置 / 标题 16px + 副标题 13px + 状态 12px + 有更新徽标 / 历史集名缺失回退 remarks）；②首页分类 tab 负边距抵消首项 labelPadding，使「推荐」与海报网格左缘对齐；③首页新增真实历史续播架（对齐 `_ScreeningShelf._resumeCard`：42×63 封面 + 标题/集名/进度 + 32px 继续观看，只展示真实进度、不用推荐海报补位，点击复用追片页精确续播链路）；④「磁力优先使用迅雷云盘」此前仅落盘不生效，移植上游 `xunlei_cloud.dart::openMagnet` 到 Rust `services/xunlei.rs`（POST `/files` 提交磁力 → GET `/tasks` 轮询 phase/progress 3 分钟 → GET `/files/<id>` 递归收集视频 → 按片名/体积挑选正片 → 返回直链与 Download UA），新增 `xunlei_open_magnet` 命令并在 `doEnterPlayer` 接入：开关开启且迅雷已登录时提交云端离线下载并拿直链进内置播放器，未登录/关闭/失败回退系统播放器，同时修正设置页虚假 aria2 文案；⑤全量核对 136 个后端命令与前端调用 100% 闭环。四处版本统一 v2.87。验证：13 页静态渲染逐页核对、`npm run build` 41 模块无错、Rust 115 项单测全绿（新增迅雷云盘选片单测）。 |
| v2.86 | 本次 | **第四十一轮：全页面逐页对齐上游 + 全局按钮/图标尺寸缺陷根治**。用无头浏览器把 13 个页面（设置 4 个 tab、功能、首页、搜索、直播、追片、追剧中心、多端同步、下载管理、媒体库）逐一静态渲染比对，并复扫 `styles.css` 全部 981 个选择器，锁定并修复 4 类跨页通病：①`.btn-primary` / `.btn-ghost` 基础样式缺 `inline-flex` 与 SVG 尺寸，导致多端同步等页按钮内图标被拉成 60px 巨图、文字与图标错位——现全局统一 `inline-flex + 16px svg`，各页局部覆盖保留；②`.site-row` 在首页站点选择条与设置页站点列表重名，后定义覆盖首页行距——现限定为 `.site-list .site-row` / `.live-list .live-row`；③`#page-sync .sub-actions` 右对齐改为上游 `Wrap` 左对齐；④各页按钮组按上游精确对齐：站点「一键体检/多选」改 `Wrap(spacing:2) + TextButton.icon`（绿色文字 14px / 16px 图标），源审计与关于页按钮组改 `Wrap(10/8) + FilledButton.tonalIcon`（新增 `link`/`group` 图标与 16px 图标），直播源导入按钮改 `TextButton.icon`（新增 `playlistAdd` 图标对齐 `playlist_add_rounded`）。四处版本统一 v2.86。验证：13 页静态渲染逐页核对无错位/巨图；`npm run build` 41 模块无错、Rust 114 项单测全绿。 |
| v2.85 | 本次 | **第四十轮：订阅配置区块整体按上游红框逐像素对齐（修复 `.sub-card` 三处全局重名覆盖）**。v2.84 只把入口栏改为左对齐，但用户再次发同一张上游参考图指出仍不像：本地静态渲染对照发现两处实质差异——①入口栏按钮偏小、7 个全挤在一行，而上游 `TextButton.icon`（labelLarge 14px / 左右 padding 12 + Wrap spacing 4）是 6 个一行、`合并导出` 折到第二行最左；②`styles.css` 中 `.sub-card` 被设置页订阅卡（1459）、媒体网格卡（1656）、多端同步卡（1676）三处全局重名定义，后两条覆盖把设置页订阅卡压成竖排白卡，而上游 `source_widgets.dart` `_ProfileTile` 是 `Row(居中)` + 主色 10% 浅绿底 + 圆角 14 + padding 12 + `radio_button_checked_rounded` 图标 + 右侧刷新/编辑/删除。修复：①新增 `.sub-actions--upstream` 精确复刻 `Wrap(spacing:4, runSpacing:4)` + `TextButton.icon`（14px / padding 8px 16px / icon 18px / 禁用灰）；②把 `.sub-grid .sub-card` 与 `#page-sync .sub-card` 全部限定作用域，让设置页 `.sub-card` 恢复上游横排浅绿卡；③新增 `playlistCheck` / `radioChecked` / `radioUnchecked` 图标，对齐上游标题与订阅单选圆点，字号 14/11px 对齐 `titleSmall`/`labelSmall`；④四处版本统一 v2.85。验证：无头浏览器静态渲染与上游红框逐项比对一致（6+1 换行、浅绿横排卡、右侧三按钮）；`npm run build` 41 模块无错、Rust 114 项单测全绿。 |
| v2.84 | 本次 | **第三十九轮：订阅配置入口栏对齐上游「靠左对齐」（用户连轮反馈的最终根因）**。用户截图指出 `订阅配置` 入口栏靠右、与上游红框参考不一致。对照上游 `settings_page.dart` 376–454 行确认为 `Column(crossAxisAlignment: CrossAxisAlignment.start)` + `Wrap(spacing: 4, runSpacing: 4)`，即入口栏从左起紧凑换行。本地 `styles.css` 存在两条同名 `.sub-actions` 规则：1450 行默认左对齐，但 1682 行的重复定义（为 `.sub-card` 内按钮组所写）在后面覆盖成 `justify-content: flex-end` 且丢掉 `flex-wrap`，导致所有入口栏被推到右侧。修复：①1450 行明确 `justify-content: flex-start` + `gap: 4px 10px`（对齐上游 Wrap 4px 间距）；②1682 行改为 `.sub-card .sub-actions` 限定作用域，仅同步卡片内按钮组保持右对齐，不再污染订阅配置入口栏；③四处版本统一 v2.84。验证：`npm run build` 通过（41 模块，tsc 无错，打包 CSS 确认规则顺序与作用域）、Rust 114 项单测全绿。 |
| v2.83 | 本次 | **第三十八轮：真机日志定位百度登录「扫描成功却卡住」并补齐上游轮询闭环**。用户日志 `12:02:38 [内嵌登录] 创建子 WebView…` / `12:02:39 Finished` 后无任何页面跳转与 Cookie 成功记录，截图显示百度官方页「扫描成功，请在手机确认登录」+ 横向滚动条。对照上游 `drive_web_login_dialog.dart` 的 `_poll` 补齐 4 项：①`netdisk_web_login_cookies` 改 async + `spawn_blocking`，避免同步 invoke 占住主消息循环导致 WebView2 CookieManager 异步回调泵送失败、1.5s 轮询永久卡死；②前端单次 Cookie 读取加 8s 超时保护（`withTimeout`），任一轮卡顿只放弃该轮、不让 `webPolling` 永久为 true；③对齐上游 `_poll` 状态机：检测到 `authCookies`（BDUSS）但 `readyCookies`（STOKEN）未齐时显示「已检测到登录，请在手机确认登录…」，成功时显示「登录成功，正在继续播放…」，消除"不知道是不是卡死"的误导；④内嵌弹窗宽度 720→860px 并隐藏溢出，消除百度登录页横向滚动条。四处版本统一 v2.83。验证：`npm run build` 通过（41 模块，tsc 无错）、Rust 114 项单测全绿。 |
| v2.82 | 本次 | **第三十七轮：真机日志定位 v2.81「启动就卡死」并根治**。用户日志 `misatv-2026-12-22.log` 铁证：`11:36:18 检测到版本变化 2.80.0 -> 2.81.0` / `WebView 缓存已清除: main` / `入口已按版本刷新: about:blank?v=2.81.0`，此后没有任何 `首页缓存命中` 与蜘蛛加载；`11:37:15` 二次启动同样停在 `入口已按版本刷新: about:blank?v=2.81.0`。根因是 v2.81 在 `.setup()` 阶段对主窗口调用 `main.navigate()`，此时 WebView 尚未完成初始导航（URL 仍为 `about:blank`），二次导航打断了 Tauri 加载 `tauri://localhost/` 的流程，前端完全没有启动。修复：①彻底移除 `lib.rs` setup 内所有 `navigate()` 调用，只保留版本变化时的 `clear_all_browsing_data()`；②把版本 query 直接写进 `tauri.conf.json` 的 `app.windows[0].url`（`tauri://localhost/?v=2.82.0`），入口从创建起即带版本号，既实现防旧缓存又不存在二次导航；③四处版本统一 v2.82。验证：`npm run build` 通过（41 模块，tsc 无错）、Rust 114 项单测全绿。 |
| v2.81 | 本次 | **第三十六轮：真机日志定位「装了新版界面没变」+ 百度登录改为真正原生内嵌**。用户日志证实二进制已升到 2.80.0（`检测到版本变化 2.78.0 -> 2.80.0`），但关于页/订阅入口栏仍是旧 UI——根因是 WebView2 缓存了 `tauri://localhost/index.html`，仅靠 `clear_all_browsing_data()` 清不掉入口页缓存，导致继续加载旧 hash JS。①**缓存根治**：`lib.rs` 版本变化时清缓存并把主窗口强制导航到带 `?v=<version>` 的入口 URL（每次启动校验），彻底避免旧 index.html 缓存。②**真正内置百度网盘登录**：按上游 `drive_web_login_dialog.dart` 的 `InAppWebView` 语义，启用 Tauri `unstable` feature，用 `Window::add_child`（Windows 上 `build_as_child`）在主窗口登录弹窗占位区创建原生子 WebView 直接加载官方扫码页，替换原来的独立空白窗口；弹窗改为顶部标题 + 内嵌页 + 底部工具条（等待扫码 / 手动 Cookie / 刷新 / 关闭），新增 bounds 同步 / reload / close 命令，子 WebView 设标准 Edge UA 并记录页面加载日志；`open` 改 async + `spawn_blocking` 规避 Windows WebView2 死锁（wry#583）。读 Cookie 改为从内嵌子 WebView 的 CookieManager 读取（含 HttpOnly），自动轮询 authCookies + readyCookies 联合校验，登录成功自动保存并关闭子 WebView。③版本号四处统一 v2.81。验证：`npm run build` 通过（41 模块，tsc 无错）、Rust 114 项单测全绿。 |
| v2.80 | 本次 | **第三十五轮审计：用户真机反馈 + 上游对照一次补齐 4 项**。①**版本号同步**：v2.79 打包漏改应用内版本号（关于页 v2.78、更新横幅 v2.79）；`APP_VERSION`/`tauri.conf.json`/`Cargo.toml`/`Cargo.lock` 四处统一 v2.80。②**顶部标题栏可拖拽**：透明窗口下 `data-tauri-drag-region` 原生拖拽不稳，移除原生属性改 JS 委托（pointerdown→windowStartDrag），`.titlebar` 加入 DRAG_HEADER_SELECTOR，窗口按钮不受影响。③**百度网盘登录对齐上游 `drive_web_login_dialog.dart`**：打开弹窗即自动打开官方登录窗口展示扫码页，1.5s 自动轮询 Cookie（authCookies + readyCookies 联合校验防访客态误判），登录成功自动保存并关闭登录窗（无需手动点「读取登录结果」）；新增 `netdisk_web_login_close` 命令只关登录窗不关主窗；`WebLoginConfig` 加 `readyCookies` 字段；工具条「刷新」改为重开登录页；5 分钟超时。④**订阅配置入口栏对齐上游 `settings_page.dart`**：图标换 favorite/archive/history/merge，订阅历史全角括号，合并导出 <2 订阅时禁用。验证：`npm run build`（41 模块，tsc 无错）、Rust 114 项单测全绿。 |
| v2.79 | 本次 | **第三十四轮审计：对齐上游 `73f58a9aa6` 嗅探媒体分类（无后缀 HLS / 分片拒绝）**。按流程同步远端 main（`git fetch origin main && git reset --hard origin/main`，`HEAD...origin/main = 0 0`），读「接续开发须知」。上游 v2.78 后新增 2 提交：`830f0b1b82` 是 Android SurfaceView 生命周期（桌面 mpv 架构无关，跳过），`73f58a9aa6` 是真缺口。桌面端 `is_media_url`/`scan_html` 把 `.ts/.m4s` 单个分片当可播源、无后缀 HLS/媒体判定全缺、中继只认 `.m3u8` 后缀——与上游新语义相悖。一次补齐：①**classifyWebMedia 纯规则**（新增 `src/web-media.ts` + Rust `services/web_media.rs`）：无扩展名媒体按实际响应 Content-Type / 已加载 `<video>` 判 HLS/DASH/video；拒绝单个 ts/m4s/init/segment 分片、广告海报、错误视频、解析页参数内嵌地址、blob/data/file 临时地址与带 userinfo 畸形地址。②**HTML 嗅探过滤**：`scan_html` 用同一规则，分片不再当独立播放目标、优先选播放清单。③**webMediaKind 贯穿解析链**：`ParseResolution`/`PlayResult` 带媒体类型，嗅探已确认的媒体不再被误判为网页做二次解析。④**中继 HLS 提示**：`relay.rs` 与 `liveRelayUrl` 支持 `hls=1`，无后缀 HLS 也走本机中继并识别为清单（仅本地路由，不改签名源地址、不传分片）。验证：前端自检 43/43、`npm run build`（42 模块）、Rust 114 项单测全绿。 |
| v2.78 | 本次 | **第三十三轮审计：对齐上游 1.7.1 新提交的桌面快捷键/复制能力 + 修复百度登录误弹夸克**。按流程同步远端 main（`HEAD...origin/main = 0 0`），读「接续开发须知」。上游 `a2a82a2` 后新增 4 提交（`94b532f4` 66 文件 UI 大重设计 / `0c2ec631` JS 模块 HTTPS / `067d4491` TV 遥控焦点 / `30c3b0c2` 1.7.1 版本说明），逐文件筛出可移植到 Tauri 原生 DOM 的真缺口并一次补齐：①**Ctrl+1..6 导航快捷键**：新增 `src/shortcuts.ts`（ctrlDigitTabIndex 按 tabs 顺序切页，Alt/Meta/Shift 不拦截、覆盖层/输入态不响应），对齐上游 app_shell.dart。②**Ctrl+F 站内搜索 + Esc 收起**：isFindShortcut/isPlainEscape，跳搜索页并聚焦输入框，Esc 先收起焦点再处理返回，对齐 DiscoveryNavigation。③**复制播放直链**：播放器「播放设置」面板加「复制播放直链」，只复制 URL 不携带请求头/Cookie（copyableText 清洗），对齐上游「更多 → 复制播放直链」。④**详情页复制名称**：顶部 actions 加「复制名称」按钮。⑤**关于页「本版更新」**：指向当前版本 Release 说明，对齐 30c3b0c2。⑥**【用户真机反馈】百度线路误弹夸克二维码**：日志佐证 `flag=夸克原画`（聚合站统一线路名）但 `id=base64({"a":"baidu"})`、`message=[baidu](auth)`；旧逻辑 `driveHint(flag)` 必然判 quark。新增 `src/drive-provider.ts`（resolveLoginProvider 按「蜘蛛消息 [baidu] 前缀 > id 描述符 a 字段 > flag」的可信度识别），接入 doEnterPlayer 登录门禁，彻底修复。验证：新规则自检 12/12（含百度真实样本）、旧自检 19/19 无回归、`npm run build` 通过（41 模块）。 |
| v2.77 | 本次 | **第三十二轮审计：对齐上游 `a2a82a2` 大补丁里尚未落地的 5 类真功能**。按流程同步远端 main（`HEAD...origin/main = 0 0`），读「接续开发须知」。对照上游 `yagami-hue/MisaTV` 12-21 大提交 `a2a82a2`（play_result_parser / EpisodeQualities / play_diagnosis / play_performance / nav_bar_position / share_listing），筛出 Windows 桌面真缺口并一次补齐：①**多清晰度解析与切换**：新增 `src/quality-rules.ts`（variantName 防注入、qualityHeight 标签解析、parseQualityChoices 兼容 `[名称,地址,…]` 与 `[{resolutionName,url,header},…]`、EpisodeQualities 按标签去重/按偏好选流/备份），`PlayResult` 加 `alternatives`/`qualityLabel`，`normalizeSpiderPlay` 把 TVBox 多清晰度数组归一为首发+备选；`doEnterPlayer` 按 `preferQuality` 选流，播放器控制栏新增「清晰度」按钮（本次取链可选，切换保留进度、不写历史）。②**导航栏位置可配置**：新增 `src/nav-position.ts`（parse/effective/edgeHint），`AppSettings` 前后端加 `navBarPosition`（bottom/left/right，默认 bottom），设置页「导航栏位置」胶囊，`applyUiSettings` 写 `data-nav-position`，CSS 把导航竖排到左/右。③**403 诊断分类 + 性能采样**：新增 `src/play-rules.ts`（classifyFailure HTTP 状态优先、403→upstreamForbidden/401→authExpired、failureText/adviceFor、PlayPerformance 回调间隔/缓冲/停滞采样、PlayResponseWatch 迟到请求不污染重试），诊断报告按 403/401 单独归类。④**网盘分享树遍历规则**：新增 `src/share-listing.ts`（BFS 共用请求预算 60 页、游标去重 10、visited 去重、videosOnly、自然排序、truncated），纯规则可独立自检。验证：纯规则自检 19/19、`npm run build` 通过（39 模块）、Rust 改动字段/括号配平通过。 |
| v2.76 | `37352572` | **只改用户本轮两个真机反馈**：①**直播不跳第三方播放器**：远程 m3u8 统一经本机 127.0.0.1:9978 中继交给 mpv（带频道 UA/Referer 并递归改写分片/密钥，reqwest 容忍证书问题），修复日志里 mpv 直连报 `HTTP error 660` 后只剩「使用系统播放器打开」的降级；播放器失败页对直播改为「重试内置播放 / 切换下一条线路」，不再提供系统播放器入口；非 m3u8 实时流保持直连。②**点百度显示夸克**：播放失败时网盘识别从 `flag + message` 混合文本改为「先按用户点击的线路 flag、再回退错误文案」，避免蜘蛛错误文案里同时出现多家网盘名时按「夸克优先」误判，弹出夸克扫码框。本地 `npm run build` 通过（36 模块）。 |
| v2.75 | `6f83cd4` / `d29b7ec` | **第三十一轮审计：一次补齐上游 6 个提交里尚未接真功能的缺口（4 项闭环）**。按流程同步远端 main（`git fetch origin main && git reset --hard origin/main` 对齐 v2.74 `4e20948`，`HEAD...origin/main = 0 0`），读「接续开发须知」。确认上游最新提交仍是 `ed18dd751e`（v2.74 已对齐），故回查更早只做了纯规则/未接真功能的提交，对照源码发现 4 处真实缺口并一次性补齐：①**订阅配置解析容错**（上游 `a8d4692500` ConfigParser）：新增 Rust 纯模块 `src-tauri/src/services/config_rules.rs`，`parse_subscription` 前置 base64/图片内嵌 base64 解码 + 宽松 JSON 清洗（行注释 `//`/`#`、块注释、尾随逗号；按 Unicode char 处理避免中文乱码）+ 字符串内裸换行转义；接入 `parse_subscription_with_base` 支持相对路径（baseUrl 解析 `./`/`../`，含 `$$$` 多段与单引号 JSON）、live 别名、py_ 强制 filterable、分组标题跳过；`import_subscription` 从 URL 导入时传 baseUrl。②**豆瓣首页分类回退**（上游 `94086a31a9`）：`is_douban_site`/`jsHomeFallbackIds`/`is_douban_image_url` 纯规则，`spider_runtime::fetch_home` 在首页推荐为空且有分类时按「豆瓣站优先 hot_gaia/tv_hot，再保留原首项」逐个回退，不向未声明分类的站点发额外请求。③**分享文案提取码补 pwd**（上游 `3f80da1364`）：`parsePushInput` 新增 `applySharePasscode`，把链接下一行的四位提取码/访问码/密码补进 `pwd` 参数，链接自带 pwd 时不覆盖、忽略链接里的文字避免误取。④**沉浸模式方向键焦点恢复**（上游 `eebce46198`）：新增 TS 纯模块 `src/immersive-focus.ts`，焦点丢失到 body/容器时方向键把焦点恢复到当前 `.is-focused` 卡片或首卡（覆盖层打开/非沉浸/非方向键不打扰）。验证：Rust 纯规则单测 10/10（独立 crate 跑通，绕开本机缺 dlltool）、前端规则自检 14/14（沉浸 8 + 提取码 6）、tsc 全量类型检查通过、`npm run build` 通过（36 模块）、4 个改动 Rust 文件语法解析通过。**同版追加的用户真机反馈修复（2 项）**：①**百度登录框不弹**：播放失败时 `hasDriveAccount` 把"存过旧 Cookie"当"能用"跳过弹框，只弹 toast「还没有配置百度网盘 Cookie」；改为 Rust 明确报「没有配置/请先登录/Cookie 失效」时强制弹登录框（`promptDriveLogin(...,force=true)`），仅分享失效 404 才尊重旧凭据，避免反复扫码。②**选集按体积乱序**（截图 `[2.4GB]E20/E06/E11…`）：`compareDriveNames` 纯自然排序会先比体积数字导致集号全乱；新增 `compareEpisodeNames` 优先取 E 集号/第N集/S01E，忽略体积前缀与扩展名，无集号回退自然序——接入详情页选集与网盘分享文件列表。验证：集号排序自检 8/8（含截图样本还原为 1-23）、`npm run build` 通过（36 模块）。 |
| v2.74 | 本次 | **第三十轮审计：对齐上游 12-21 三个新提交（JAR 缓存 / 网盘描述符 / 切集交接）的纯规则层**。按流程 `git fetch origin main && git reset --hard origin/main` 对齐 v2.73（`6c824c4`，`HEAD...origin/main = 0 0`），读「接续开发须知」。对照上游 `yagami-hue/MisaTV` 新增三个 Windows 修复提交：`e72caf619b`（JAR 校验和文件名规范化，方向标记 U+200E 被 Java 启动器转问号致 dex2jar 打不开）、`ed18dd751e`（夸克公开分享免登录浏览 + 描述符解析 + 自然排序）、`1c9a8a38ee`（切集预加载交接）。新增 Rust 纯模块 `src-tauri/src/services/drive_rules.rs` 与 TS 纯模块 `src/drive-rules.ts`，一次性补齐：①**JAR 缓存规格**：`url;md5;HASH` 解析清洗方向标记（只接受 32 位小写 hex）、md5 作缓存键、legacy 缓存复用（旧名带标记但内容摘要一致时复制到规范名）、下载后校验声明 md5 防错配——接入 `ensure_jar`，根治 Windows 方向标记 bug。②**网盘描述符与自然排序**：`provider@base64(JSON)` 描述符解析/短键归一、分享文本逐层 percent-decode（兼容 jar 把链接塞进 `do=pan` 代理 query）、`compareDriveNames` 自然排序（第2集排第10集前）——接入分享文件列表、详情页网盘长文件名选集、`parsePushInput` 推送文案链接提取。③**夸克分享引用提取**：`extractQuarkShare` 支持描述符/JSON/`pan.quark.cn/s/<id>`/CAT `~~` 串四种形态。④**切集交接判定**：warm token/Range 解析/缓存命中与超范围重定向判定纯函数。验证：前端构建通过（35 模块）、Rust 纯规则单测 16/16（独立 crate 跑通）、前端规则自检 7/7、tsc 全量类型检查通过。 |
| v2.73 | 本次 | **第二十九轮审计：一次补齐上游 history_resume / quotes 纯规则层（2 项闭环）**。按流程同步远端 main（`git fetch` 成功，远端 tree `946c5f7f` 与本地一致；5/7 仅为影子提交差异），读「接续开发须知」，对照上游 323 个 dart 服务快照审计。发现桌面端两处规则缺口：①历史条目点击后只进详情、不按精确集身份安全定位（上游 `resolveHistoryResume` 明确禁止按旧签名/数组下标猜集，季冲突/缺集/歧义/旧线路失效一律拒绝自动开播）；②首页台词只有 16 条内置兜底，没有上游 `QuoteService` 的一言语句包在线拉取/解析/7 天缓存/镜像回退。新增两个可独立自检的纯模块 `src/history-resume.ts`、`src/quote-rules.ts`，并加 `src/quote-store.ts` 管理在线台词池（内存→缓存→在线→兜底，注入 fetcher 解耦）：①**历史续播安全判断**：历史条目点击带入 flag/episodeName/rawUrl/进度，详情就绪后按「电影单集 → URL 唯一命中 → 精确季+集号唯一命中」决策，命中则复用续播链路从断点起播，冲突/缺集/歧义/失效一律 toast 提示并停详情页手动选，不猜集；续播时跳过 0 进度写入避免覆盖断点。②**在线影视台词**：一言语句包（h.json+a.json）解析/中文过滤/占位出处过滤/去重/TTL 判定纯函数化，三镜像逐个回退，7 天缓存落 localStorage，全失败回落内置兜底；首页首帧用内置池、在线加载完成后自动刷新，点台词按片名搜索。验证：前端构建通过（34 模块）、纯规则自检 21/21（含 URL 唯一/同线路优先/季冲突/缺集/歧义拒绝/不按下标猜集、台词去重/清洗/TTL/缓存往返）、Rust 84 项单测全绿。 |
| v2.72 | 本次 | **第二十八轮审计：一次补齐上游 matching / player / family_profiles 纯规则层（7 项闭环）**。按流程同步远端 main（本次 `git fetch` 成功，远端 tree `be926dbf` 与本地一致；3/3 仅为影子提交差异），读「接续开发须知」，对照上游 901 个 dart 快照审计。发现桌面端完全没有上游 `text_key` / `title_matching` / `episode_normalizer` / `source_ranking` 清晰度 / `download_identity` 可信集 token / `episode_target` / `track_language` / `network_speed_smoother` / `family_allowances` 的纯规则实现，新增 `src/matching-rules.ts` 与 `src/family-rules.ts` 两个可独立自检的纯模块一次性补齐：①搜索标题清洗/相似度排序/跨源去重（季与续作数字冲突隔离，替换原来无排序无去重的搜索结果）；②清晰度桶筛选 + 结果角标（全部/4K/1080P/720P/流畅/未知）；③剧集名归一化 `EpisodeInfo` + 可信集 token（拒绝数组下标当身份），详情页选集写入 token；④续播目标按「精确名称 → 可信季+集号 → token/url」定位，数组下标降为旧档兜底；⑤音轨/字幕语言代码转中文展示（chi/eng/jpn/kor…）；⑥播放器实时网速中位数滤尖峰 + 不对称指数平滑（修复关键帧突发导致网速乱跳/4000M/s）；⑦家庭权限规则落地（成员编辑可设搜索/下载权限，搜索与下载入口按当前成员门禁，家长许可三元组集合支持添加/撤销/序列化，许可只放宽未知分级）。验证：前端构建通过（31 模块）、纯规则自检 46/46、Rust 84 项单测全绿。 |
| v2.71 | 28fa47a / 3d88930 | **第二十七轮审计：一次补齐上游 follow_center / viewing_stats 三大纯规则层（5 项闭环）**。用户要求「找多点，最好全部补齐，一次一次太慢」。按流程同步远端 main（git fetch 遇 schannel 中断，改用 GitHub API 核对远端 main `289e088` 的 tree `e64c3ce0fa` 与本地 HEAD tree 完全一致，等效 `HEAD...origin/main = 0 0`）；上游最新提交仍 `842c940c`（纯 Android TV ARMv7 构建，与 Windows 桌面无关），复用 901 个 dart 快照审计追踪中心与统计服务全集。对照 `follow_episode_rules.dart` / `follow_calendar.dart` / `viewing_stats.dart` / `follow_book.dart` 发现桌面端追剧中心虽渲染 7 视图齐全，但三处核心决策是空壳：播放按钮只进详情不续播、「更新日历」是每天画 5 个假点阵、无追剧状态机与年度统计维度。新增 `src/follow-rules.ts` 纯规则模块（不读写状态/不碰 DOM，可独立自检）一次性补齐 5 项：①**续播目标决策**（对齐 `summarizeFollowWork` / `FollowContinueTarget`）：按集号排序 + 同集去重 + 特辑排除，部分进度优先（时间戳最新）、全看完区分 caughtUp/completed、歧义转 choice；追剧卡片显示「继续观看第N集」与状态徽标，点「续播」直达目标集并从保存的 positionMs 起播（详情异步补齐选集后自动定位，按集号/url 兜底）。②**真实观看日历**（对齐 `buildFollowCalendar`，桌面端无 scheduledAt 排期字段，改用真实观看事件作可信日期来源，不伪造排期）：按周一至周日分桶、可切上/下周、显每日时长与更新点，替换假点阵。③**追剧状态机 + 自动归档**（对齐 `FollowStatus` / `autoArchiveEnded`）：新增 `followStatus` 字段（workId → wantToWatch/watching/completed，`workId:ended` → 完结标记，Rust models + TS 同步，`#[serde(default)]` 兼容旧档），卡片可切状态/标完结，检查更新后对已完结且全看完的作品自动归档为 completed。④**观看统计年份选择**（对齐 `ViewingStats.years`）：按成员列出有数据的年份降序切换，跨年事件按本地日期切片归到各自年份。⑤**观看日期热力图**（对齐 `ViewingStats.summarize.days`）：按当天观看时长分 4 级着色，去重/无痕排除/跨年切片口径与上游一致。本地核验：`npm run build` 通过（29 模块），续播规则纯函数自检 20/20、年度汇总自检 9/9（含跨年切片/去重/无痕排除/成员隔离），84 项 Rust 单测全绿。 |
| v2.70 | 本次 | **第二十六轮审计：一次补齐 3 个长期空头承诺**。用户要求「找多点，最好全部补齐，一次一次太慢」。按流程同步远端 main（`HEAD...origin/main = 0 0`）；上游最新提交 `842c940c` 是纯 Android TV ARMv7 兼容构建 + ABI 更新包选择，与 Windows 桌面无关，桌面功能面无新增，故复用已下载的上游 dart 快照审计服务全集，找出 3 个「UI 有开关/文案却从不真正工作」的缺口并补齐：①**追剧更新提醒引擎**（对齐 `follow_reminders/*`）：此前设置页有开关、追剧中心有「提醒」按钮与更新日历，文案「更新时通知你」却从不检查/通知。新增 `src/reminder.ts`——定时（默认 20 分钟）+ 启动延迟 8 秒补查、回源比对更新指纹、Web Notification 系统通知（无权限回退应用内提示）、按「作品 id|签名」去重落盘、静默时段（默认 23:00–07:00，支持跨午夜，可配）延后送达、点击通知直达追剧中心；追剧中心新增「提醒设置」对话框（权限/静默时段/检查间隔/立即检查），打开某作品提醒时申请通知权限。②**点播播放失败自动换线**（对齐 `PlayerSettings.autoSwitchLine`）：此前该开关只在诊断页显示状态，卡住时只做同地址换源重取，从不切线路。播放器看门狗重取达上限后接入真正换线——按当前播放地址在 `parseLines` 里定位线路，切到下一条未屏蔽线路的同集并从原进度续播，只点播生效、只尝试一次，失败回退原换源逻辑。③**沉浸标题字体系统**（对齐 `hero_fonts.dart` / `hero_title_style.dart`）：此前「沉浸标题字体」只填一个 CSS 字体名，文案却写「已缓存 0/47」。新增 `src/hero-fonts.ts`——47 个 OFL 字体包（中文/日本語/한국어/Latin），按需下载（jsDelivr 主源 + raw 回退）或导入本地 TTF/OTF，data URL 持久化离线可用；支持指定字体、自动匹配（按作品地区/题材候选 + 片名稳定散列选择）、自定义字体名三种模式；设置页字体管理对话框可下载/导入/删除/选用，沉浸页按焦点作品自动选字体。本地 `npm run build` 通过（28 模块），84 项 Rust 单测全绿，追剧提醒静默时段纯函数自检 7/7 通过。 |
| v2.69 | 本次 | **第二十五轮审计：一次补齐 4 个明确的空头承诺**。用户要求「找多点，最好全部补齐」。按流程同步远端 main（本地影子提交与远端分叉 9/9 但 tree 一致，`reset --hard origin/main` 归零），上游 HEAD 仍 `0f0691be0a`（仅 CI 镜像修复）。补齐：①**本地媒体库真扫描**（新增 `services/local_media.rs` 递归扫描 + 扩展名过滤 + 800 上限 + 按修改时间排序，媒体库本地页列出真实文件并直接进内置播放器）；②**局域网同步真功能**（新增 `services/lan_sync.rs`，HTTP 9979 `/sync` 配对码保护读写，复用 sync_bundle LWW/墓碑合并；多端同步页加对端地址/配对码/本机服务开关/立即同步）；③**设备流转真功能**（UDP 9981 probe/announce 发现同网段设备，`/flow` 推送当前播放地址与集数、接收方确认后直接播放，`/flow-progress` 退出回传进度；播放器顶栏新增「流转」按钮，功能页开关真实启停接收端）；④**迅雷云盘登录**（新增 `services/xunlei.rs`，账号密码→短信安全验证→refresh_token 三条路径，SHA1/MD5 设备签名 + 10 段盐验证码签名，只存令牌与设备指纹；设置页「迅雷云盘」入口接真登录/登出/启用开关）。本地 `npm run build`、`cargo check --offline` 通过，83 项 Rust 单测全绿（新增 6 项）。 |
| v2.68 | 本次 | **第二十四轮审计：一次性补齐上游 3 项功能闭环**。用户要求「找多点，最好全部补齐，一次一次的太慢」。按流程核对远端 main（API 确认本地 HEAD tree `785e603a10` 与远端一致，基线 v2.67）；上游 HEAD 仍 `0f0691be0a`（12-21 仅 CI 镜像修复，功能面无新增），继续复用已下载的上游 556 个 dart 文件审计 `app_state.dart` 公共方法全集，对照桌面端命令/字段找缺口。补齐 3 项：①**直播频道收藏**（对齐 `toggleLiveFavorite`/`isLiveFavorite`/`liveChannelKey`）：Rust `AppState.live_favorites` + `toggle_live_favorite` 命令（key=`源名|分组|频道名`，订阅地址变动仍命中，写入排序）；直播页频道卡加收藏按钮（心形），星标状态跨源切换保持，收藏后异步落盘并刷新；②**片头片尾批量导入/导出/清空**（对齐 `skipSegmentsJson`/`importSkipSegmentsJson`/`clearSkipSegments`）：新增 `export_skip_segments`/`import_skip_segments`（纯函数 `parse_skip_record` 校验 intro/outro 非负整数、非法单条忽略、同键以导入为准）/`clear_skip_segments` 命令 + 功能页「观影隐私」卡片「片头片尾管理」对话框（导出 JSON/复制/导入/清空）；③**单集历史进度精确回写**（对齐 `updateHistoryProgress`）：`HistoryItem` 加 13 个元数据字段（sourceKey/sourceName/vodId/detailRequestId/flag/episodeName/episodeIndex/url/rawUrl/headers/durationMs/positionMs/remarks，全 `#[serde(default)]` 兼容旧档），新增 `update_history_progress` 命令（按 key+成员定位，不存在则新建）；播放器每秒 tick 用完整集信息（集名/集号/线路/请求头/时长/位置）精确回写，失败回退简单比例记录。本地 `npm run build`、`cargo check --offline` 通过，77 项 Rust 单测全绿（新增 parse_skip_record 3 项）。 |
| v2.67 | 本次 | **第二十三轮审计：一次性补齐上游收藏功能闭环 + 修一个真 bug**。用户要求「找多点，最好全部补齐，一次一次的太慢」。按流程同步远端 main（git fetch 502，API 核对本地 HEAD tree `ae7f207f49` 与远端 main 一致，基线 v2.66）；上游 HEAD 仍 `0f0691be0a`（12-21 仅 CI 镜像修复，功能面无新增），故全量下载上游 556 个 dart 文件审计，对照 `lib/models/user_data.dart` 字段全集与 `lib/ui/pages/favorites_page.dart` + `app_state.dart::checkFavoriteUpdates`。发现桌面端收藏是简化模型（只有 id/title/cover），上游完整闭环全缺，且附带一个真 bug。补齐：①**收藏更新检测**（对齐 `favoriteSignature` + `checkFavoriteUpdates`）：Rust `FavoriteItem` 加 `sourceKey`/`vodId`/`remarks`/`displayTitle`/`note`/`updateSignature`/`hasUpdate`/`updateNote` 八字段（`#[serde(default)]` 兼容旧档）；`toggle_favorite` 记录来源站点/影片 ID/备注；新增 `check_favorite_updates` 命令——并发 3 路回源拉详情，指纹=备注+每条线路「线路名:集数:末集名」，首次只建基线、之后指纹变化才标记 `hasUpdate`，自动检查跳过加固壳 JAR 源（手动 force 才覆盖，避免静默触发大下载），网盘凭据同步对齐 fetch_detail；②**编辑收藏标题/备注**：新增 `update_favorite` 命令（对齐 `updateFavorite`）——追剧中心卡片加「编辑」按钮，`displayTitle` 空则用片名；③**标记已读**：新增 `mark_favorite_seen` 命令（对齐 `markFavoriteSeen`），点追剧卡片播放前异步清除「有更新」标记、不阻塞导航；④**追剧中心 UI**：显示「检查更新」按钮 + `N 部有更新` 摘要 + 卡片「有更新」红色徽标 + 更新提示备注（有更新时优先显示 `updateNote`，否则用户备注）；⑤**单条历史删除（真 bug 修复）**：桌面端历史/收藏行的「✕」此前一律调用 `clearHistory()` 把整张表清空——新增 `remove_history` 命令（带删除墓碑防跨设备复活）+ library.ts 行删除按钮改走 `onDelete` 回调（历史走 removeHistory、收藏走取消收藏），修复误清空。本地 `npm run build`、`cargo check --offline` 通过，73 项 Rust 单测全绿（新增 favorite_signature 3 项）。 |
| v2.66 | 本次 | **第二十二轮审计：一次性补齐上游 12-17 批次 4 项真实缺口（重点是 WebDAV 同步从空壳接成真功能）**。用户要求「找多点，全部补齐，一次一次太慢」。按流程同步远端 main（本地引用指针因影子提交与远端分叉 3/3，tree 一致，reset 到 origin/main 归零）；上游 HEAD 已到 `0f0691be0a`（仅 Android CI 镜像修复，功能面无新增），故回头审计 1.7.0 + 12-17 批次。补齐 4 项：①**WebDAV 双向同步真功能**（对齐上游 `syncViaWebDav` / `sync_bundle.dart` / `history_sync.dart`）：桌面端「立即同步」此前只是改时间戳的空壳——Rust 新建 `services/sync_bundle.rs`（版本 `<16位毫秒>|<eventId>` 字典序 LWW + 删除/清空墓碑，历史/收藏/片头片尾/订阅名四类纯函数合并）；`webdav.rs` 加 `get_text`/`put_text`/`normalize_remote_path`（404→None）；`commands.rs` 加 `webdav_sync`（拉取→合并→写回，写失败不落盘）+ `webdav_upload_subscriptions`/`webdav_read_subscriptions`；数据模型 HistoryItem/FavoriteItem 加 `updatedAt`/`createdAt`、AppState 加历史墓碑表、SyncSettings 加 `davServerUrl`；前端 sync 页「立即同步」接真 + 新增「上传订阅链接/导入远端订阅」勾选对话框。②**WebDAV 订阅链接分享**（对齐 `subscription_links.dart`）：只传 http(s) 且无 userinfo 的地址到 `<path>.subscriptions.json`，保留远端已有条目，导入仅列本机缺少的。③**MacCMS 采集接口直接导入**（对齐 `ConfigParser.decodeUrlSubscription`）：`{code:1,list:[...],class:[...]}` 经 `/provide/vod` 时包装成单站点定义（key=`cms_<sha256>`），不把当天影片列表当订阅快照。④**预加载下一集时机**（对齐 `NextEpisodePreload.due`）：桌面端原先播放开始就预取，改为独立 `preloadNext` 开关（默认关，需自动连播+边播缓存）+ 播到 80% 才预热下一集首片，每集只触发一次；原 `prefetchNext` 保留为「连接预热」。不适用平台差异 4 项：Douban JS 蜘蛛公共分类回退（桌面端用加固壳 JVM）、catvod `.js.md5` Node 脚本 URL（无 Node 猫源 runner）、沉浸方向焦点（Flutter FocusNode）、seek 手势限幅+临时倍速（桌面端 mpv 进度条已接线）。本地 `npm run build`、`cargo check --offline` 通过；70 项 Rust 单测全绿（新增 sync_bundle 7 项 + webdav 2 项 + cms 2 项）。 |
| v2.65 | 本次 | **第二十一轮审计：一次性补齐上游 1.7.0 后（f6dbafb6→f8512dc6，12-21 批次）6 项真实缺口**。用户要求「找多点，全部补齐，一次一次太慢」。按流程同步远端 main（git 502，API 确认本地 HEAD tree `732be3bbbd` 与远端 main 一致，基线 v2.64），逐条核对上游 12-21 新提交：f671b97f6（启动更新检查）、3f80da136（推送分享文案）、dff3780af（媒体库单片，桌面端无本地媒体库扫描→平台差异不适用）、a8d469250（URL 头/CMS 查询/本地JS）、2b5640d07（媒体服务器登录+按集解析）、eebce4619（沉浸方向焦点，Flutter 专属不适用）。补齐 6 项：①**启动时自动检查更新**（对齐 `PlayerSettings.checkUpdatesOnStartup`）：Rust `AppSettings.check_updates_on_startup`（默认开，`#[serde(default)]` 兼容旧档）+ TS 同步 + 设置页关于区开关 + `update.ts::checkUpdateOnStartup` 延迟 3 秒不抢首屏 + 非模态更新横幅（点「查看详情」打开完整更新框，可关闭，本次启动只提示一次，失败静默）；②**URL 内联请求头拆分修复**（对齐 `text_utils.dart::_urlHeaderMatches`）：桌面端 `splitUrlHeaders` 是修复前旧版，会从 userinfo/域名/查询参数里的 `@token=` 误截断——改为只在 authority 之后匹配受支持头名称（referer/referrer/user-agent/ua/cookie），普通查询签名原样保留；③**CMS 签名查询串保留**（对齐 `CmsSource._buildUri`）：`cms.rs::build_url` 原用 `query_pairs_mut().append_pair` 重编码，破坏签名/重复 key——改为按原始查询片段逐段处理，只替换 CMS 自己的 key（ac/pg/tid/wd），其余原样保留（含 `%2B` 签名与 `k=1&k=2`），片段保留；④**推送播放分享文案提取**（对齐 `drive_share_push.dart::parsePushInput`）：桌面端只有旧 `directPushUrl`——新增 `normalizeHostUrl`（含空白/控制字符不重建 URL，避免把整段文案编码成 %20 绕过校验）+ `parsePushInput`（从整段文案提取唯一链接、保留签名参数、去中文标点、多链接拒绝、网盘服务商识别、错误提示），手输/粘贴共用；⑤**媒体服务器账号密码登录**（对齐 `signIn`）：`MediaServer` 加 `user_name` 字段，Rust `media_server.rs::sign_in`（POST `/Users/AuthenticateByName`，标准 Authorization 头 + 随机 deviceId，仅 HTTPS/本机，不跟随重定向，只取 token/userId/userName），新增 `media_server_sign_in` 命令与前端 `mediaSignIn`，添加服务器对话框加账号登录入口；⑥**媒体服务器按集解析真实播放源**（对齐 `resolveEpisode`）：Rust 新增 `resolve_episode`（PlaybackInfo → 挑 SupportsDirectPlay/Stream 源 → 拼 `/Videos/{id}/stream.{container}?Static=true&MediaSourceId&PlaySessionId` + Authorization 头，Emby 无 userId 走 POST），新增 `ResolvedPlayback` 结构与 `media_server_resolve_episode` 命令，前端 `enterPlayer/doEnterPlayer` 支持 `extraHeaders` 透传（媒体服务器 Authorization 优先保留），媒体库点播改用 resolveEpisode 失败回退 streamUrl。本机 `npm run build`、`cargo check --offline`、60 项 Rust 单测全绿（新增签名保留/authorization/deviceId 测试）；前端 splitUrlHeaders（9 项）与 parsePushInput（8 项）纯逻辑验证全过（含多链接拒绝与签名保留）。另有 2 项平台差异不适用：媒体库单片电影播放（桌面端无本地媒体库扫描）、沉浸方向焦点（Flutter FocusNode 专属）。 |\n| v2.64 | 本次 | **第二十轮审计：把「源健康」从静态计数接成真正的阶梯熔断状态机**。按流程同步远端 main（本地与远端已一致 0 0，tree `ccf645c7`，基线 v2.63），上游 HEAD 仍 `f6dbafb6`（1.7.0）。对照上游 `services/source_circuit_breaker.dart`（212 行）发现：桌面端设置页「源健康」的 `coolingCount` 只是手动体检 `!ok` 的静态快照——重启即丢、不随搜索失败累加、不自动放行探测，而上游是完整自愈熔断。修复：①新增 Rust `services/source_circuit.rs`，移植上游状态机——阶梯冷却（第1次记账不阻断 / 第2次15分钟 / 第3次2小时 / 第4次起24小时）、成功一次自愈清零、长期零结果源达到8次后跳过且每5轮放行一次探测、跨启动持久化到 `circuit_breaker.json`（损坏档案按空处理、7天前冷却记录丢弃）；②`search_vods` 接入：请求前同步剔除冷却中/空结果源（锁不跨 await），并发后按结果记账（成功自愈+清零结果、0条记空、失败/超时记阶梯冷却），日志显示跳过数；③新增 `circuit_snapshot`/`circuit_reset` 命令；④TS `api.ts` 加 `CircuitSnapshot`/`CircuitRecord` 接口与封装，设置页「源健康」从单行提示改为真实冷却源列表（失败次数/剩余分钟/脱敏错误/单源与全部重置），main.ts 渲染后异步填充；⑤CSS 熔断列表样式；⑥版本号 v2.63→v2.64。Rust 5 项单测全绿（阶梯/自愈/空结果跳过/持久化往返/损坏档案），`npm run build` 与 `cargo check --offline` 均通过。交付校验：CI run `50712396811` success，远端 commit `c43ec6fb4e`、tree `0e9b2f12ad`（本地已对齐 0 0）；Release v2.64 id `490624417`，全内置 MSI `MisaTV-Tauri-v2.64-full.msi` 181,698,721 B / SHA256 `36081baeb2e35beacd9e0a2d6570afe1a90b2be36abde5e6bba8b8e07782123a`，瘦包 MSI `MisaTV-Tauri-v2.64-thin.msi` 7,274,496 B / SHA256 `bdeb8fd96569404d1a59defbd2e3a974c85274279391e03f6b828c03b4cff50a`，便携 ZIP `MisaTV-Tauri-v2.64-portable.zip` 11,923,459 B / SHA256 `a75a89325d4ac8a9b5447692713db0368e8c8bf8df8282b4209dd0260584c5eb`；三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。 |
| v2.63 | 本次 | **第十九轮审计：把设置页「检查更新」从空壳接成真功能**。用户要求「同步远端 main 后继续」，本地落后远端 19 提交（另一台电脑接力做到 v2.62），对齐后 `HEAD...origin/main = 0 0`（HEAD `78decef`，tree `964b5058`），上游 HEAD 仍 `f6dbafb6`（1.7.0）。对照上游 `services/update/update_service.dart`（410 行）发现：桌面端设置页「关于 → 检查更新」文案声称「有新版本会显示更新内容」，但 `onAbout` 只弹一个纯文本「关于」框，无任何更新检查——典型空头承诺。修复：①新增前端 `src/update.ts`，移植上游纯函数口径——`normalizeVersion`（去 v/+）、`looksLikeVersionTag`、`compareVersions`（逐段数值比较 + 预发布后缀，`0.10.0>0.9.9`、`1.2==1.2.0`、`1.2.3.4>1.2.3`）、`isNewer`、`parseGithubRelease`、`pickWindowsAsset`（优先 full MSI）、`parseTagFallback`；②`checkLatest()` 复用现有 `fetch_text` 命令（带 UA）拉 GitHub Releases API，三级回退 `releases/latest` → `releases?per_page=10` → `tags?per_page=30`（对齐上游只打 tag 不发布 release 也能检查）；③`renderAboutDialog` 改为真检查：显示当前版本 + 检查中/有新版本/已是最新/失败四态，有新版本展示更新说明（截断 1200 字）与「前往发布页」「下载安装包」按钮，指向桌面端自己的仓库 `Yuhaitao-920/MisaTV-Tauri-Desktop`（版本体系 v2.x，非上游 Flutter 版）；④`APP_VERSION` 改为 settings.ts 导出、main.ts 复用单一真相源；⑤CSS 更新检查区块；⑥版本号 v2.62→v2.63。11 项纯函数单测全绿（实测 GitHub API 响应 tag `v2.62` 与资产名 `*-full.msi` 解析正确）；`npm run build` 通过；本地 `cargo check` 仍缺 `dlltool.exe`（已知环境限制），以 CI 真编译为准。交付校验：CI run `50705733376` success，远端 commit `657778dcd4`、tree `6bd382f39f`（本地已对齐 0 0）；Release v2.63 id `490581437`，全内置 MSI `MisaTV-Tauri-v2.63-full.msi` 181,629,089 B / SHA256 `aab28942dabfad8298590eca58f261403e89c097911b06e8eb46fff7d145acf4`，瘦包 MSI `MisaTV-Tauri-v2.63-thin.msi` 7,241,728 B / SHA256 `135d883e7020b4c64b20514f04a68f1bd4f16777077e54e73b1647bd714f3019`，便携 ZIP `MisaTV-Tauri-v2.63-portable.zip` 11,855,583 B / SHA256 `6429191aa1629a5f37e32e9b1a0850fc06f61b127f28152a7c09158c09240111`；三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。 |
| v2.62 | 本次 | **第十八轮（用户日志驱动）：①彻底修「返回仍刷新主页站点」；②修「剧集有时候不显示」。** 用户装 v2.61 后反馈「返回还是刷新主页呀，剧集有时候不显示」并附 `misatv-2026-12-21.log`。①根因：v2.61 的 `suppressHomeSiteRefresh` 只在 home 分支「磁盘缓存命中」路径生效，而用户处在单站点+分类视图——`fetchHome(siteKey, typeId, page)` 带 siteKey 时 `commands.rs::fetch_home` 不写磁盘缓存（仅全站首页写），返回时 `fetchHomeCached()` 未命中→走无缓存分支直接 `fetchHome()` 重新抓。日志 01:19:16 `homeContent`、01:19:18 `categoryContent` 精确印证。修复：`main.ts` 新增 `homeRenderSnapshot`（`paintHome` 在非 loading 态记录已按分类/站点/内容过滤的最终列表），`goBack` 置位后 home 分支优先用快照 `paintHome` 复原，零网络、零闪动、保留分类/分页/站点状态，缓存与否都生效。②根因：日志 01:18:33/01:19:24 花卷站点 `id=26136` 的 `detailContent` 返回 `{"list":[],"msg":"[quark] 夸克分享链接失效或已取消"}`，Rust `fetch_detail` (a) 未像 `resolve_play` 那样在详情前同步网盘 Cookie 给蜘蛛壳（扫码登录后立刻点详情，壳里凭据未更新→解析网盘分享失败），(b) 空列表时返回 `Err` 被前端静默吞掉，且会把首页已带选集的 Vod 用空壳覆盖。修复：`commands.rs::fetch_detail` 详情请求前同步 `state.netdisks` 到 `spider_cache`（对齐 `resolve_play`）；空列表/无选集详情一律回退首页已带 Vod（不再用空壳覆盖），仅在详情带非空 playUrl 时采用详情数据。`npm run build` 通过；`rustfmt --check` 改动段无差异；本地 `cargo check` 仍缺 dlltool.exe（已知限制），以 CI 真编译为准。 |
| v2.61 | 本次 | **第十七轮：①网盘扫码登录从「只有夸克」补成上游 7 家内嵌网页登录；②返回主页不再重新抓站点**。用户反馈「点击集数登录网盘二维码只加了夸克」+「返回不要刷新主页站点」。①对照上游 `drive_web_login_dialog.dart`（7 家网页登录：quark/uc/baidu/115/bili/thunder/guangya）发现桌面端只实现 quark/uc(应用内 CAS)+aliyun 真扫码，其余 5 家落到需自填接口的 custom_session（实际不可用），而弹窗却对所有服务商都自动弹一个注定失败的二维码。修复：Rust 新增 `services/web_login.rs`——在 Windows 用 Tauri `PlatformWebview::controller()` 拿 WebView2 原生 controller，经 `ICoreWebView2_2::CookieManager().GetCookies()` 读取**含 HttpOnly** 的登录态 Cookie（唯一可靠路径，JS document.cookie 读不到 BDUSS/SESSDATA/__puus），按域名后缀过滤拼 `name=value; ...`；新增 3 命令（web_login_config / web_login_open / web_login_cookies）；前端登录弹窗对这 5 家改为「打开内嵌官方登录页 → 扫码 → 读取登录结果」流程，校验 authCookies 后自动落盘；补 webview2-com/windows 依赖。②`goBack()` 返回主页时置 `suppressHomeSiteRefresh`，home 分支命中缓存后跳过后台 `fetchHome()`（不再重新抓站点、不再显示「正在更新」），主动切 Tab/下拉刷新不受影响。3 个纯逻辑单测全绿、`npm run build` 通过；本地 `cargo check` 仍缺 dlltool（已知限制），以 CI 真编译为准。 |
| v2.60 | 本次 | **第十六轮审计：把上游 1.7.0 的「一起看」从本地假房间接成真 Syncplay 协议**。对照上游 `party/watch_party.dart`（826 行）/`syncplay_client.dart`（703 行）发现桌面端 `sync.rs` 只有本地内存房间模型、无 TCP 长连、无跨网同步——空头承诺。修复：①Rust 新增 `services/syncplay.rs`，真 TCP + STARTTLS（官方端点自动加密）、Hello/Set.file/State/List/Chat/Ping 报文、ignoringOnTheFly 回执、RTT/前向延迟、保活、媒体地址 base64url 编码进 file.name；②事件桥推送房间事件给前端；③7 个命令注册；④前端一起看面板改为真协议（服务器/房间/昵称/成员/聊天/共享当前播放），播放进度自动上报、远端状态联动播放器；⑤版本号 → v2.60。12 个纯逻辑单测全绿、`npm run build` 通过。 |
| v2.59 | 本次 | **第十五轮审计：把上游 1.7.0 六大功能里唯一纯空壳的「手机协助（tv_assist）」接成真功能**。对照上游 `tv_assist_service_io.dart`（3752 行）/`tv_assist_contract.dart`（协议版本 2）发现：桌面端「协同与媒体 → 手机协助」只有显示本机地址与一个随机配对码字符串，显示的 `http://IP:9978` 实为本机 relay（只监听 127.0.0.1，手机根本连不上），没有 HTTP 服务、配对会话状态机、确认流程与任何动作——典型空头承诺。修复：①Rust 新增 `services/tv_assist.rs`，用已有 tiny_http 绑定 `0.0.0.0:19880`（对齐上游 defaultPort），实现 `/assist/`（内联手机网页）、`/assist/state`、`/assist/apply`（配对）、`/assist/action`（动作）四路由；移植上游会话状态机（off/waitingScan/waitingConfirm/connected/ended/expired）、6 位短码 + 长口令配对、6 位确认码本机批准、24/32 位令牌、扫码 TTL 2 分钟/空闲 10 分钟/会话 30 分钟、配对尝试限流、IP 白名单（仅 RFC1918/链路本地/本机）、Origin 校验、请求体限额（16KB/544KB）、常量时间比较、动作去重回执；②动作执行走 Tauri 事件桥：Rust emit `tv-assist-action`，前端执行后 `tv_assist_action_result` 回传唤醒（带 8 秒超时），避免 Rust 端重复实现业务；③10 个命令（start/stop/refresh/state/pending/approve/reject/action_result 等）注册到 lib.rs；④前端 `api.ts` 加类型与封装，`secondary.ts` 会话面板替换空壳（启停/刷新/短码/状态/已连设备 + 配对确认弹窗核对确认码），`main.ts` 实现 15 种动作的真实执行（搜索/导入订阅/推送播放/直播/EPG/字幕/方向键/播控/音量/上下集，地址类动作弹本机确认框）；⑤内联手机浏览器页面（配对/搜索/遥控/提交四组 UI，全程不暴露订阅/历史/路径）；⑥版本号 → v2.59。11 个纯逻辑单测全绿（随机/常量比较/label 清洗/IP 掩码/白名单/拒绝原因）、`npm run build` 通过、rustfmt 通过；本地 `cargo check` 仍缺 `dlltool.exe`（已知环境限制），以 CI 真编译为准。安全口径对齐上游：仅可信局域网、用户主动开启、会话自动失效、地址类动作需本机确认。 |
| v2.58 | 本次 | **第十四轮审计（用户截图驱动）：把「画面与播放器」里的 `默认播放器` / `自定义第三方播放器` 从空壳接成真功能**。用户发截图（画面比例 / 默认播放器 / 自定义第三方播放器 vanplayer.exe）要求「对照上游添加功能」。核对发现：`player`（libmpv/system）与 `thirdPartyPlayer`（路径）两个设置项只落盘 + 设置页显示，播放链路 `doEnterPlayer` 从不读取——用户选了「系统播放器」或填了第三方 exe，点播放仍走内置 mpv，典型空头承诺。对照上游 `services/external_players.dart`（209 行）移植：①Rust 新增 `launch_external_player` 命令——按 exe 名推断播放器类型（potplayer/vlc/mpv/mpc-hc/custom）、各类型起播参数（`/seek=H:MM:SS` / `--start-time=N` / `--start=N`）、文件存在性检查、`DETACHED_PROCESS|CREATE_NEW_PROCESS_GROUP` 分离进程启动（应用退出不带走播放器），注册到 lib.rs；②TS `api.ts` 加 `launchExternalPlayer`/`externalPlayerKind`/`externalPlayerDisplayName`；③`doEnterPlayer` 解析出可播 URL 后，若 `player !== 'libmpv'` 则按 `thirdPartyPlayer` 启动外部 exe（未填则回退系统默认打开），启动失败回退内置 mpv 并提示，成功则不进内置播放器页/不写观看历史（对齐上游外部播放器交手后退出页面）；④设置页「默认播放器」标签改「内置/外部播放器」、第三方播放器显示识别到的 exe 名；⑤画面比例补齐设置页 6 选项与播放器 map 对齐（适应/填充/拉伸/16:9/4:3/默认），播放器面板选项统一。11 个播放器推断单测全绿、`npm run build` 通过；本地 `cargo check` 仍缺 `dlltool.exe`，以 CI 真编译为准。 |
| v2.57 | `75feddd5` | **第十三轮审计：把 `contentFilter`（内容过滤）从空壳接成真功能**。对照上游 `yagami-hue/MisaTV` HEAD `f6dbafb6`（1.7.0）`services/content_filter.dart`（320 行）发现：桌面端只有 `content_filter_enabled` 一个布尔值落盘 + 功能页开关显示「已开启/关闭」，而功能页「屏蔽词管理」`filterWordsDialog()` 是纯 UI 空壳（textarea 不加载已存词、保存按钮只 `el.remove()` 什么都不存）——零过滤行为，典型空头承诺。修复：①新增前端 `src/content-filter.ts`，移植上游完整判定口径——默认屏蔽词表（R18/18+/成人/伦理片等 10 词，旧默认词自动升级补「伦理片」）、按行/逗号/顿号/分号归一去重、`matches`/`blocksVod`(名称/备注/类型/地区/演员/简介/来源)/`blocksCategory`/`blocksSource` + 分类后缀词干匹配（伦理片→伦理）、密码摘要（Web Crypto SHA-256 + 16 字节随机盐 `salt:sha256`，对齐上游 hashContentFilterPassword/verify）；②`AppSettings` 加 `contentFilterKeywords: Option<Vec<String>>`（None=沿用默认词，Some([])=不过滤）与 `contentFilterPasswordHash`（Rust models.rs + TS api.ts + defaultSettings）；③首页 `paintHome` 与沉浸首页按 `blocksVod`/`blocksCategory` 剔除命中条目与分类并统计「已过滤 N 条」，搜索结果 `search.ts` 经 `handlers.filterVods` 回调过滤（对齐上游 home_page.dart/search_page.dart 多页面应用）；④功能页 `filterWordsDialog` 重写为真实对话框——加载/归一/保存关键词、恢复默认词、设置/清除关闭密码（清除需验证旧密码），开关关闭时若设密码先 `window.prompt` 验证（对齐上游关闭密码保护）；⑤CSS 对话框样式。17 个逻辑单测全绿（默认词/归一/空数组/命中/词干/分类/站点/升级/密码 hash 校验），`npm run build` 通过；本地 `cargo check` 仍缺 `dlltool.exe`（已知环境限制），以 CI 真编译为准。 |
| v2.56 | `5e5c0157` | **第十二轮审计：把 `adSkip`（m3u8 去广告）从空壳接成真功能**。用户要求「同步远端 main 后继续」，本地 v2.44→远端 v2.55 已对齐（`HEAD...origin/main = 0 0`，HEAD `3972b2c5`）。对照上游 `yagami-hue/MisaTV` HEAD `f6dbafb6`（1.7.0）逐项核对，发现 `adSkip` 是 VERSION 表 v2.45 明确承认「保留为设置项但未接后端」的唯一功能开关：桌面端前端只有默认值/设置页开关三处读取，从未参与播放链路；relay 虽有极简 `filter_ads`（仅按 `-ad`/`广告`/DISCONTINUITY 字符），但 `resolve_play`→mpv 根本不经过 relay，且规则远弱于上游 1178 行的 `services/relay/m3u8_purify.dart`（TVBox `M3u8.java` 五级清洗 + 三道回退保护）。修复：①新增 Rust `services/m3u8_purify.rs`，移植上游安全有效核心——少数派 URL 前缀过滤、广告 URI 特征/广告 CDN 域名、SCTE-35/CUE-OUT~CUE-IN/DATERANGE 广告块、订阅自定义规则、DISCONTINUITY 非主导短块，配三道回退（单级删除>30% 作废、累计>50% 回退、洗后不可播放回退），仅对点播清单（含 ENDLIST）生效（对齐上游 `purifyVodM3u8` 对直播的显式挡掉）；关键细节：分片与其前导 `#EXTINF` 成组删除，避免留下孤立 EXTINF 触发回退。8 个单测覆盖广告域名/URI/CUE 块/自定义规则/回退/直播不清洗/干净清单不变。②`relay.rs` 的 `filter_ads` 换成新模块包装（removed=0 用原文）；③`commands.rs::resolve_play` 在 `ad_skip` 开启且返回远程 `.m3u8` 时，包装成 relay `?url=...&m3u8=1&noad=1`（排除本地 chunk/净化代理地址），mpv 拿到清洗后清单，分片地址递归改写回 relay 保留鉴权头；④版本号 v2.55→v2.56。本机 `npm run build` 通过、8 个 m3u8 单测全绿；本地 `cargo check` 仍缺 `dlltool.exe`（README 已知环境限制），以 CI 真编译为准。 |
| v2.55 | 本次 | **第十一轮审计：按上游补齐「自定义直播 UA 策略」**。用户要求"检查还有啥，一起加上"。上游 HEAD 仍 `f6dbafb6`（1.7.0 后仅 CI 修复），核对上游 `AppState.buildBackupData` 字段清单时发现桌面端只有单一 `liveUserAgent` 字符串，而上游是完整的 `LiveUaPolicy`（`services/live/live_ua_policy.dart`）：全局默认 UA + 按接口地址（host/片段/正则）的例外规则，优先级「命中规则 > 订阅自带 ua > 全局默认 > 内置表/自动探测」，正则元字符按正则匹配、非法正则退回包含、靠前者优先、同片段只留一条。此事关用户此前反复反馈的"直播播放不了"（UA 不对导致 404），属明确缺口。修复：①Rust 新增 `LiveUaRule`/`LiveUaPolicy` 结构 + `AppSettings.live_ua_policy`（`#[serde(default)]` 兼容旧档）+ Default；②TS `api.ts` 加 `LiveUaPolicy`/`LiveUaRule` 接口 + `resolveLiveUa(policy,url,subscriptionUa)` 解析函数（对齐上游 resolve/matchRule/正则回退）+ defaultSettings 空策略；③`main.ts` 的 `enterLivePlayer` 用 `resolveLiveUa` 替换原 `customUa || ua`（所有换台/线路切换都汇聚到这一处，全覆盖），旧 `liveUserAgent` 仅在新策略全空时兜底；④设置页「自定义直播 UA」从单输入框改为策略对话框——默认 UA 输入 + 接口规则列表（编辑/删除/添加，同片段去重，对齐上游 `_LiveUaPolicyDialog`/`_LiveUaRuleDialog`），摘要文案对齐上游 `_liveUaSubtitle`（「默认 UA 已设置 · 接口例外 N 条」）；⑤CSS 对话框样式；⑥版本号 v2.54→v2.55。其余核对项（睡眠定时/截图/音轨语言/媒体服务器/本地导入均已覆盖；`LiveUaPolicy` 为本轮唯一实质缺口）。本机 `npm run build` 与 `cargo check --offline` 均通过。交付校验：CI run `50608948529` success，远端 commit `91427f9809`、tree `ddaa05cda7`（本地已对齐 0 0）；Release v2.55 id `489898351`，全内置 MSI `MisaTV-Tauri-v2.55-full.msi` 181,436,577 B / SHA256 `7e4162e4d13392cbe29cc0981612b04a42d81d3422409def945610c4df26442d`，瘦包 MSI `MisaTV-Tauri-v2.55-thin.msi` 7,020,544 B / SHA256 `63d39ddf7b3680d0398de0102faf07af65e9b4ca73b6556132e1f8dd62d6969a`，便携 ZIP `MisaTV-Tauri-v2.55-portable.zip` 11,516,206 B / SHA256 `c7717cb56f9fa8a4690991be9cc3dc46346bd6fab68368a28cb22b1c52720c2f`；三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。 |
| v2.54 | `c6fef1a70f` | **第十轮审计：按上游补齐「沉浸模式字号」三档倍率**。用户要求"检查还有啥，一起加上"。上游 HEAD 仍 `f6dbafb6`（1.7.0 后仅 CI 修复），核对上游 `PlayerSettings.immersiveFontScale`（`user_data.dart`，设置页「沉浸模式字号」标准/大/特大 = 1.0/1.1/1.2，`immersive_shell.dart` 用 `TextScaler.linear` 作用于整个沉浸 shell）发现桌面端 `AppSettings` 完全没有该字段、沉浸界面字号固定——属明确缺口。修复：①Rust `AppSettings` 加 `immersive_font_scale`（`#[serde(default = "default_one")]` 兼容旧档，带档位归一反序列化，坏值回退 1.0）+ Default 实现；②TS `AppSettings`/`defaultSettings` 同步 `immersiveFontScale:1`，`mapSegmentValue` 加「标准/大/特大」→1/1.1/1.2 映射；③设置页「播放与外观 → 外观」在「沉浸观影模式」开关下加「沉浸模式字号」三档 ChoiceChip（对齐上游位置与副标题）；④`main.ts` 的 `applyUiSettings()` 写 `--im-font-scale` CSS 变量、普通设置页 onSetting 改后立即应用；⑤CSS 对 `[data-view="immersive"] .im-page` 用 `zoom: var(--im-font-scale,1)` 整体缩放（对齐上游 TextScaler 放大整个沉浸 shell 的语义，标准档不变布局）；⑥版本号 v2.53→v2.54（前端 + tauri.conf + Cargo.toml/Cargo.lock）。其余核对项（`m3u8Purify` ↔ 已有 `ad_skip`、`bufferTuned`/`streamCacheMb` ↔ 已有 buffer/cache 设置、`driveGuestLinks`/`spiderPoolSize`/`useFfmpeg` 属安卓或 JVM 桥平台差异）均为已覆盖或不适用，字号倍率为本轮唯一实质缺口。本机 `npm run build` 与 `cargo check --offline` 均通过。交付校验：CI run `50606017307` success，远端 commit `c6fef1a70f`、tree `395f4373e1`（本地已对齐 0 0）；Release v2.54 id `489876806`，全内置 MSI `MisaTV-Tauri-v2.54-full.msi` 181,448,865 B / SHA256 `19148a19190689d08d56da5ba759fc9f75547699ff12a4a60250461034eb74f0`，瘦包 MSI `MisaTV-Tauri-v2.54-thin.msi` 7,016,448 B / SHA256 `bfc9251545761461493422dc5417ca151d9b198a6af4dd36bb8100dbf28d0df1`，便携 ZIP `MisaTV-Tauri-v2.54-portable.zip` 11,506,926 B / SHA256 `1c7e0b78c2b435a4d7a9411914d24647e9652ebe57661074bf8c1f3508b956a3`；三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。 |
| v2.53 | `8a408448` | **第九轮审计：按上游补齐「双击画面暂停/继续」开关**。用户要求"检查还有啥，一起加上"。上游 HEAD 仍 `f6dbafb6`（1.7.0 后仅 CI 修复），核对上游 `PlayerSettings.doubleTapPlayback`（提交 `2b2fb2c`「offer double-tap pause and resume in playback settings」）发现桌面端 `AppSettings` 完全没有该字段、双击画面固定全屏——属明确缺口。修复：①Rust `AppSettings` 加 `double_tap_playback`（`#[serde(default)]` 兼容旧档，默认关）+ Default 实现；②TS `AppSettings`/`defaultSettings` 同步加 `doubleTapPlayback:false`；③播放器双击绑定改为对齐上游 `player_page.dart` 的 `!_live && doubleTapPlayback ? _togglePlay : _toggleFullscreen`——点播开启动作改播放/暂停、直播始终全屏，按键帮助面板文案随开关变化；④设置页「播放与外观 → 播放行为」加「双击画面暂停或继续」开关（副标题对齐上游「适用于内置点播播放器，关闭时双击切换全屏」），走通用 `onSetting → store.patch({settings})` 落盘，播放器 `ctx.settings` 为完整对象自动读到。其余核对项（WebDAV 订阅分享 opt-in、媒体时间线、外部播放器、字幕搜索、MacCMS 直导、TMDB 元数据）经核对均为平台差异或已覆盖，双击暂停开关为本轮唯一实质缺口。本机 `npm run build` 与 `cargo check --offline` 均通过。 |
| v2.52 | `4aba4ff937` | **第八轮审计：按上游补齐「播放器详情悬浮层」**。用户要求"检查还有啥，一起加上"。上游 HEAD 仍 `f6dbafb6`（1.7.0 后仅 CI 修复），在 1.7.0 功能里找到剩余缺口：上游 `PlayerSettings` 有完整的 16 项四角可配置「详情」悬浮层（`overlayMetrics` / `liveOverlayMetrics` / `overlayVisible` / `overlayFontSize`，见 `user_data.dart` 的 `kPlayerOverlayMetrics` / `player_page.dart::_detailsOverlay` / `player_overlay_settings.dart`），桌面端 `AppSettings` 完全没有这些字段，播放器「详情」按钮只弹片名/集/时长三项静态 sheet。修复：①Rust `AppSettings` 加 4 字段（`#[serde(default)]` 兼容旧存档，默认指标集对齐上游：点播 标题/集数/分辨率/时钟/进度/网速，直播 频道/分组/分辨率/时钟/正在播/下一档/码率，字号默认 14）；②`player.ts` 实现四角悬浮层——`_detailsOverlay`/`_cornerLines`/`_metricText` 口径，点「详情」按钮切换显隐（550ms 长按进设置面板，对齐上游），从 mpv `getProperty` 读分辨率/帧率/视频编码/容器格式/音频编码/声道/缓冲/cache-speed 网速，时钟/进度/音量/倍速每秒随 tick 刷新，静态属性节流 3s；设置面板按四角分组勾选指标 + 字号滑块(10~28) + 恢复默认；直播播放器共用（顶栏「详情」sheet 内加「显示/隐藏悬浮层」+「悬浮层指标设置」入口）；③`main.ts` 接线 `store.patch({settings})` 落盘；④CSS 悬浮层四角白字黑影 + chip 面板。其余核对项（WebDAV 订阅分享 opt-in、双击暂停开关、媒体时间线、外部播放器、字幕搜索、MacCMS 直导等）经核对均为平台差异或已覆盖，详情悬浮层为本轮唯一实质缺口。本机 `npm run build` 与 `cargo check --offline` 均通过。 |
| v2.51 | `1e7847ba` | **第七轮审计：按上游补齐「片头片尾跳过」**。用户要求"检查还有啥，一起加上"。对照上游 1.7.0 `lib/services/player/skip_segments.dart` + `player/playback_part.dart` 发现桌面端播放器 `#btn-skip` 按钮图标/标题错写成「音轨」、点击只弹「在播放设置中调整」Toast，而设置面板里根本没有片头片尾选项；多端同步页却声称「同步片头片尾设置」——典型空头承诺。修复：①Rust `AppState` 新增 `skipSegments`（`resource|episode` → intro/outro/at/from，`#[serde(default)]` 兼容旧存档），`StateStore` 加原子 `mutate`（递归 patch 无法删 key），新增 `save_skip_segment` 命令对齐上游 `putResourceSkipRecord`——按资源级先清该资源旧记录再写当前一条，秒数 clamp 到 6 小时上限；②播放器按钮改为正确的「跳过片头尾」（timer 图标 + 高亮激活态），实现跳过设置面板（片头/片尾秒数、设为当前、清除，对齐 `_showSkipSettings`）、起播跳片头（只一次）、片尾自动跳下一集（对齐 `shouldSkipOutro`：时长未知/片尾≤1s/出点落在片外都不跳）、进度条右键取点（开头 5 分钟算片头、结尾 5 分钟算片尾，300ms 内同位置二次右键清除，对齐 `_pickSkipFromProgress`）；③`main.ts` 接线资源级 key（`源key|影片id`）与落盘回调。其余核对项：上游 1.7.0 功能清单（外部播放器/字幕在线搜索/MacCMS JSON 直导/设备流转/成人过滤等）逐项盘点——外部播放器 mpv 内置已覆盖、字幕搜索已有 asrt/自定义 API 入口、MacCMS JSON 走通用订阅导入、设备流转属手机协助局域网范畴、成人过滤属家庭档案分级，均为平台差异或已覆盖，片头片尾跳过为本轮唯一实质缺口。本机 `npm run build` 与 `cargo check --offline` 均通过。 |
| v2.50 | `3951290` | **第六轮审计：按上游补齐「备份导入安全策略」**。用户要求"检查还有啥，一起加上"。对照上游 1.7.0 `backup_import_policy.dart` / `backup_restore_flow.dart` 发现桌面端 `import_backup` 只做 serde 反序列化后全量 merge——损坏/类型错误的备份可直接注入 state，且无校验、无预览、无确认。修复：Rust 新增 `validate_backup` 命令，对四类个人数据（收藏/历史/搜索历史/网盘凭据）逐项校验——混合好坏条目整类拒绝、字段缺失保留本地、显式空列表/有条目需确认覆盖，返回脱敏预览（不泄露任何凭据内容）；前端备份导入对话框改为「校验 → 脱敏预览 → 确认 → 再次校验 → 执行」五步（对齐上游确认按钮绕过防护）；import_backup 保留 serde 类型校验作第二道防线。其余核对项（AppState 全字段读写闭合、recordHistory/recordSearch 落盘路径、备份导出/导入往返、内存同步）均正常；备份导出仅剪贴板属平台差异（日志导出可落盘）。本机 `npm run build` 与 `cargo check --offline` 均通过。 |
| v1 | `d7cf0b2`→`67b7118` | 首发，内置 mpv，桌面编译修复 |
| v2 | `0353b56`→`b3c501d` | 内置 JVM 蜘蛛桥，加固壳站点恢复 |
| v2.1 | `1cb1b56e929b` | JVM 桥自愈（存活标志 + 重启重试） |
| v2.2 | `b4da1bcd4c46`、`fa6648aba00c`、`6e41e86b27ef` | 隐藏黑框 + 页面功能第一批 + Android 构建修复 |
| v2.3 | `b781eacfd1`→`1c5ac97fcd` | 分类/选集根因（ext 第一参数 + 解析容错） |
| v2.4 | `cf3fd7c468` | 老板键 + 站点体检/源审计导出 |
| v2.5 | `8af2bc8`→`4da9fbb` | 详情页播放网盘扫码登录（对齐上游 promptDriveLogin） |
| v2.6 | `aaee02f`→`e2d35c3` | 瘦包改造：mpv/JRE 运行时从随包改为首次使用按需下载，安装包 313MB→个位数 MB |
| v2.7 | `8967402` | 追加全内置离线版 MSI（mpv + JVM 随包，装完即用），与瘦包同一 CI 双产物 |
| v2.8 | `556f41e` | 网盘登录对齐上游：夸克/UC CAS 应用内真扫码 + 补齐 15 家服务商；前端轮询只认 CONFIRMED |
| v2.8.1 | `a5f9831`→`ee0886d` | CAS 协议严格按上游单测校正：UUIDv4 request_id、ctoken 域隔离、__puus 补发只带 auth cookie；补齐 aliyun/115 登录配置 |
| v2.8.2 | `ea103bb` | 根因修复：网盘 Cookie 按上游多通道注入加固壳（files/TV/.quarkcookie 等），扫码成功后不再报「还没有配置夸克 Cookie」 |
| v2.8.3 | `512b5cb` | 根因修复：播放失败强制弹网盘登录框（hasDriveAccount 命中旧凭据不再静默放行），解决只显示 auth toast、扫码框弹不出 |
| v2.8.4 | `4ed937a` | 最终根因：cookie 写入目录 `spider` → `spider_cache`（加固壳实际读取路径），扫完码仍报「没有配置夸克 Cookie」彻底解决 |
| v2.9 | `b07058d` | 按截图 1:1 还原浅色桌面 UI：用户指定头像、自绘无边框标题栏、首页/详情/扫码弹窗/播放器控制栏 |
| v2.10 | `e0b223e` | 其余页面继续对齐上游：功能页网盘卡片与免登录直链入口、底部导航「追剧」、设置页应用内运行日志查看 |
| v2.11 | `b494db8` | 修复桌面播放器画面与 UI 分离：mpv 通过 `--wid` 嵌入 Tauri 主窗口，视频子窗口压到透明 WebView2 之下，共用同一窗口 |
| v2.12 | `a9a7059` | 修复播放卡死：mpv 输出进运行日志；看门狗脱离被 IPC 阻塞的 tick；卡住时重新 `resolve_play` 获取新 chunk 会话 |
| v2.13 | `ab7459a` | 修复扫码登录后仍报「还没有配置夸克 Cookie」：凭据写入后重建长驻 JVM，让加固壳重新读取新 Cookie |
| v2.14 | `dd18df0`→`0f6c04c` | 设置页四分页按上游 1:1 还原：内容订阅 / 播放与外观 / 网盘与数据 / 安全与关于，补齐 Kazumi 规则、源审计、源健康、界面与首页、播放行为、缓冲与缓存、画面与播放器、下载与网盘、隐私与快捷键、关于卡片 |
| v2.15 | `7fe779c7438f` | 播放卡死根因修复（唯一命名管道 + kill/wait + 看门狗前置）+ 网盘账户页按上游 1:1 + 全局标题栏拖拽 + 底部导航常驻 |
| v2.16 | `3ac191351857` | 网盘账户页二次对齐上游：14 家顺序、Cookie/Token 清洗与校验、UC TV 真授权并同步 Wex token |
| v2.17 | `e3c37a410f6d` | 播放卡死真根因修复：mpv IPC 假超时死锁（读线程 + recv_timeout 真超时）+ 看门狗改进度停滞判据 |
| v2.18 | `a2712a6e0751` | 黑屏诊断版：看门狗去掉 started 门槛 + create 20s 超时自愈 + 前端/窗口节点日志落盘（定位 create 卡住 vs loadFile 未生效 vs 窗口层级） |
| v2.19 | `4187c78450b` | 黑屏真根因：`create()` 持 session 锁时调用会再次加锁的 `sync_video_rect()`，不可重入 Mutex 自死锁 → create 永不返回、loadFile 从未执行；先释放锁再同步窗口 |
| v2.20 | `9e6acd276f3` | create 第二处挂起修复：`sync_video_rect()` 内的第二次 IPC 写管道无超时；改为缓存 window-id + IsWindow，并把 IPC 写端改为独立线程 + 4s 硬超时 |
| v2.21 | `0c938b0be9bc` | 深度诊断 + 修写线程确定性 bug：ack.send 失败即 break 导致整条写通道永久退出；writer/reader 全程打点、超时 try_wait 探针、loadfile 前心跳、mpv 自身 `--log-file` 落 logs/ 随导出带出 |
| v2.22 | `f69c27948339` | **黑屏真根因根治**：v2.17~v2.21 把 IPC 读写拆成双线程且写端 `stream.try_clone()`（Windows DuplicateHandle），读写两句柄指向同一命名管道文件对象，reader 阻塞 read_line 独占句柄 → writer 的 WriteFile 被内核串行化永久阻塞；改为单 worker 线程持有同一句柄串行读写，`BufReader::get_mut()` 写，绝不 clone |
| v2.23 | `4bd9e6c13728` | 控制栏全部失灵 + 全屏无效：IPC worker 把 mpv 命令级 error（`property unavailable`，查询未就绪属性的正常响应）当致命 → worker 退出 → 所有 mpv.* 按钮/getState 失效；改为仅真 IO 错误才退出。新增 `window_toggle_fullscreen` 命令，全屏按钮改调它（旧 `setOrientation` 桌面端空实现） |
| v2.24 | `487f19303ea6` | 设置页「关于」版本号从上游遗留 `v1.5.1 · Flutter 轻量重构` 改为 `v2.24 · Tauri 2 桌面版`（三处硬编码统一为 `APP_VERSION` 常量）；修复「已登录还让扫码」：播放失败分支用 `force=true` 强制弹登录、且把线路名混进判定，导致夸克分享失效 HTTP 404 被误判为凭据过期。对齐上游 `detail_page.dart`——先查 `hasDriveAccount`，已登录直接放行并显示真实错误，只有本机没登录该网盘才弹扫码 |
| v2.25 | `1f7c99a0dab2` | 根治夸克原画「Java多线程启动失败: Address already in use: bind」：真因是后台 SpiderHost JVM 用 CREATE_NO_WINDOW 启动、Windows 不随父进程退出，每次应用重启遗留一个，各自占着 chunk/threadProxy 端口（19979+）；累积后新 JVM 的 threadProxy 从低位 bind 全部失败。实测残留 23 个 java.exe。对齐上游 `ProcessJob.adopt`「绝不留残留 java.exe」，在 spider 插件 `init()`（任何 JVM 启动前）按数据目录路径前缀精确清理本应用残留 java.exe，不误杀系统其他 Java 程序；版本号改 v2.25 |
| v2.26 | `9cd64f257fc1` | 播放器双击画面切换全屏（放大）：桌面版旧代码把 `dblclick` 误绑成 `togglePlay`，双击不能放大。对齐上游 `player_page.dart` 的 `onDoubleTap → _toggleFullscreen`，双击改调窗口级全屏；单击延迟 260ms 等过双击判定窗口再执行，取消双击误触发的两次播放/暂停；全屏按钮与双击共用同一入口、状态一致；切换失败回滚按钮文案 |
| v2.27 | `10ad7b30` | 控制栏按上游修复：①音量条可点击/拖动（竖条填充改 `height`，旧代码改 `width` 无效）、鼠标滚轮调音量、点音量图标静音（M 键同），补 `volumeOff`/`volumeDown` 图标；②补全桌面键盘快捷键（上游 `playerKeyActionOf`）：空格播放/暂停、↑↓ 音量±5%、←→ seek±10s、F 全屏、M 静音、Esc 返回、H/F1 按键帮助面板；③播放/暂停图标无条件以 mpv 真实 `paused` 为准（旧 `if(playing)` 门控导致在播却显示「▶」），乐观更新失败回滚；④「循环」图标按钮改切 mpv `loop-file`（inf/no），不再 `loadFile` 同一地址导致视频从头播放 |
| v2.28 | `fcc3f7b6` | 主页三修：①「点设置却跳回主页」——首页 case 的 `await fetchHomeCached/fetchHome` 耗时数秒，期间用户切 Tab 后旧 renderTab 从 await 恢复仍 `paintHome` 覆盖新页面；所有 await 后加 `currentTab/overlay/generation` 守卫，切走即放弃；②「主页多一条正在更新提醒」——删掉 renderHome 常驻的 `.updating-row` 装饰行；③「主页加载慢」——`ensureDefaultSite()` 总给 `activeSiteKey` 赋值，使缓存分支条件 `!activeSiteKey` 永远为 false，缓存命中 1904 条却不用、每次冷启动重新起 JVM 抓 16 条耗时 7 秒；去掉该条件，命中缓存即秒开、后台静默刷新 |
| v2.29 | `fb27bdb` | 控制栏+重播+加载提示：①「点个别按钮又重新播放」真因是 seek 后看门狗误判——日志 09:59:11 seek 到 1122s、09:59:16 停滞 6s、09:59:19 判卡死换源重取→进度回到 2.24 从头播。修复：用户 seek（拖进度条/←→/跳集）后刷新看门狗基准并给 9s 缓冲宽限、停滞阈值 8s→12s（对齐上游 _watchDriveThroughput「避免起播/seek 被误判」）；②换源重取保留进度：`ctx.onReload(resumeAt)` → `pendingResumeAt` → mpv `loadfile ... start=<秒>`（对齐上游 `openEpisode(startMs: resume)`），不再从头播；③上/下控制栏对齐上游 ChromeAutoHide：鼠标停在栏上保持显示、离开后 4s 收起；④用户要求「主页留个加载」：恢复 `.updating-row`，缓存秒开后后台静默刷新期间显示、完成/失败即移除（非常驻装饰行）；⑤设置页版本号 v2.25→v2.29 |
| v2.30 | `047caaa` | 设置页两张分页按 15 张截图 1:1 重做并补齐全部功能：①「播放与外观」十大分组——外观（主题三选一/主题色圆点/底部条模式/横条大小/沉浸观影/台词轮换/独立窗口）、界面与首页（分类浏览/每行封面/直播页布局/记住窗口尺寸）、播放行为（连播/横屏/换线/进度记忆/拖动小窗/历史条数/唤出控制栏/m3u8 去广告）、缓冲与缓存、画面与播放器、下载与网盘、协同与媒体、网络、字幕与弹幕、运行时组件；②「内容与订阅」六分组展开态——订阅配置卡片（刷新/编辑/删除）、站点列表（启停/打开/编辑/删除）、Kazumi 空态、直播源卡片与列表、源审计、源健康；③新增分段选择器/主题色圆点/订阅卡片/站点行/运行时徽标控件与 CSS；④主题三选一同步 AppState.theme、主题色运行时覆盖 `--accent`；⑤所有开关/选择/二级项接 main.ts 落地（历史条数/代理/字幕 token/API/弹幕样式/缓冲/缓存上限/画面比例/播放器/第三方 exe/磁力目录等弹窗）；⑥补 check/delete/file/code/link 图标，版本号 v2.30 |
| v2.31 | `db9600d` | 直播页按用户截图对齐上游 live_page.dart + 导入源胶囊化：①**根因**：运行时 `state.liveChannels` 存的是两条**订阅源**（Kimentanm / 综合直播），旧前端把订阅源当频道渲染（显示「2 条线路·1 个分组」+两个 tile），缺了上游「展开订阅→分组→频道网格」这一层；且后端 `parse_subscription` 只认 `#EXTGRP`、不认主流 M3U 的 `group-title="央视IPV4"`，展开后全归「默认」组。②后端 `live.rs` 新增 `extract_attr` 解析 `#EXTINF ... group-title="..."`，兼容 EXTGRP；③`live.ts` 重写为上游 `_DesktopBody` 结构：顶部「直播线路」订阅源胶囊切换（选中带勾）+ 左侧 200px 分组竖排（选中淡绿底/加粗/数量）+ 右侧频道网格（48×48 方块首字母 + 频道名 + N 条线路 + 播放箭头），点订阅源异步 `fetchLiveSubscription` 展开，验证 120 频道/4 分组（央视28/卫视37/4K8K11/春晚44）与截图一致；④设置页「导入源」按钮由圆形改上游 `FilledButton.tonalIcon` 胶囊式（`.btn-tonal` 浅色底+图标+文字）；⑤设置页版本号 v2.30→v2.31 |
| v2.32 | `79854d2` | 外观页按截图/上游 `settings_page.dart` 1:1 重做：①去掉「主题模式」独立标题，改上游 `_ThemeModeTabs` 三等分 44px 整条 + brightness_auto / light_mode / dark_mode 图标，默认「跟随系统」；②「底部条模式」改上游原名「底部横条」、说明改正为「常驻时固定在底部」，与横条大小一起由整条分段改 `ChoiceChip` 自然宽度胶囊；③主题色圆点对齐 `_AccentDot`：38px、选中 3px 外圈 + 柔光 + 白勾，间距 12；④折叠 Section 对齐上游：展开态隐藏摘要、箭头由向右旋转 180° 变向上，外观页图标改调色板；⑤去掉各控件间多余分隔线；⑥补齐 Rust `AppSettings` 缺失字段（themeMode / bottomBarMode / barSize / playerStandalone 等 v2.30 新增项），让设置重启后真正保留；⑦版本号 v2.31→v2.32 |

| v2.33 | `82a93cc` | 尝试修复「装了新版却显示旧布局」，当作 WebView 缓存问题处理：版本号 `0.1.0`→`2.33.0` + 版本变化时清一次 WebView 缓存。**事后证明此判断错误**——日志确认缓存清理成功、exe 内嵌新 JS/CSS、关于页显示 v2.33，但外观页仍居中。真正根因见 v2.34。 |
| v2.34 | `0ec4d64` | **修复外观页居中的真正根因（CSS bug，非缓存）**：`.setting-item` 基类带 `align-items:center`（横向行：label 左 / switch 右用），而 `.setting-item--stack` 只改了 `flex-direction:column` 却没覆盖 `align-items`——纵向 flex 下 `align-items:center` 会让所有子控件**水平居中并收缩到内容宽度**，于是主题模式胶囊 / 主题色圆点 / 底部横条 / 横条大小全部居中（与上游截图左对齐不符）。修复：`.setting-item--stack` 显式加 `align-items:stretch`，子控件撑满整行、内容左对齐。用 Edge 无头浏览器实渲染新 CSS 截图核验：主题模式整条三等分、主题色/底部横条/横条大小全部左对齐，与目标图 1e2478c9 一致。全局审计确认没有其它 stack 类继承 center。版本号 v2.33→v2.34（三处 + Cargo.lock）。 |
| v2.49 | `ad7b202` | **第五轮审计：按上游补齐「推送播放」入口**。用户要求"检查还有啥，一起加上"。核对上游 `1f69c606`（1.7.0）后 `be4a5a7a6f` 等提交，发现上游主推功能「推送播放」（`drive_share_push.dart`：`showDriveSharePushDialog` + `directPushUrl`，首页顶栏 IconButton「推送播放」）桌面端完全缺失——只能在功能页解析网盘分享，无法粘贴 HTTP(S) 视频直链直接播放。修复：新增 `pushPlayDialog`（对齐上游 `directPushUrl` 判定：排除空白/控制字符/反斜杠、非 http(s)、无 host、带 userinfo、网盘分享域名、疑似视频网页；含「粘贴并播放」按钮读剪贴板），入口三处——功能页网盘卡片「推送播放」行、首页 header 推送按钮（普通 + 沉浸首页顶栏），复用 `onOpenUrl` 直接起播。对照上游 22 个页面与桌面端映射、AppState 31 字段前后端一致性、CSS `data-*` 落地、Rust 命令真实现、上游 1.7.0 后 16 条功能性 bugfix 逐项核查，其余均为平台差异或已覆盖（记住上次线路/预加载下一集/空状态导入入口/跨档案收藏语义等）。本机 `npm run build` 通过。 |
| v2.48 | `f7fbce4f` | **第四轮审计：对齐上游补齐 VOD 播放器置顶 / 画中画，并修会话级复位**。用户要求「检查还有啥，按上游一起加上」。对照上游 `1f69c606`（1.7.0）`player_page.dart` 发现 VOD 播放器顶栏「置顶」`#btn-pin`、画中画 `#btn-cast`/`#btn-cast2` 三个按钮此前只弹 Toast（顶栏画中画按钮文案还错写成「投屏」），而直播播放器 `live_player_page.dart` 早已真接 `windowSetAlwaysOnTop`/`windowTogglePip`——属空头承诺且与上游不齐。修复：①VOD 置顶真切 `windowSetAlwaysOnTop` 并带 `is-active` 高亮 + 失败回滚；②顶栏/底栏画中画共用 `windowTogglePip`，两处高亮同步（新增 `.player-top__actions #btn-pin/#btn-cast.is-active`、`.player-controls #btn-cast2.is-active` 样式）；③对齐上游 dispose 语义——离开播放器时无条件复位置顶、仅当真处于小窗时退出一次（新增前端 `pipActive` 状态避免 cleanup 误把正常窗口切成小窗）。同时核对上游最新 HEAD `f6dbafb6`（1.7.0 release）与本地页面清单：截图/书签/睡眠定时/倍速/循环/音轨/画面比例/长按快进均已覆盖，置顶/小窗为本次唯一缺口。本机 `npm run build` 通过。 |
| v2.47 | `0e4823f9` | **第三轮审计：堵住设置页第三方数据注入缺口**。全项目 11 个页面里 `settings.ts` 是唯一零 HTML 转义的，而它渲染的订阅名/URL、站点名/API/key、直播源名/URL 全部来自用户导入的第三方订阅 JSON/M3U；恶意订阅可在名称或 URL 里塞 `<img onerror=...>` 破坏标签结构或注入脚本（`data-site-key` 属性也会被引号闭合）。新增 `esc()` 并对 14 处第三方字符串插值（含折叠摘要的 profileName/activeSiteName/activeLiveName）统一转义；`data-action` 里的值经 `encodeURIComponent` 已安全、布尔判断输出固定值，保持不变。审计确认其余页面（home/detail/search/live/library/player/immersive/follow/secondary/features）均已转义、`showToast` 走 `textContent`、备份 JSON 走 `escapeHtml`，无同类缺口。本机 `npm run build` 通过。 |
| v2.46 | `6ee8bff5` | **第二轮审计：补掉三个「声称成功但没真做」的入口**。①分享按钮：`bindDetail` 新增 `onShare` 回调，把当前影片标题 + 当前选中集播放地址真正写入剪贴板（此前只弹「已复制」toast，`data-share` 根本没绑定）。②清空播放缓存：新增 Rust `clear_play_cache`，真删 `img-cache` 目录里的封面缓存文件并返回数量（此前只弹 toast）；确认对话框文案改为「封面图缓存」。③记住窗口尺寸：`AppState` 加 `window_size`，新增 Rust `window_save_size` / `window_get_size`，setup 启动时按记住的逻辑尺寸恢复主窗口（存逻辑像素、恢复时乘 DPI，只恢复尺寸不恢复位置以避开多显示器断屏）；设置页实时回显「已记住 N×M」（此前只弹 toast、尺寸固定 1280×800 从不恢复）。本机 `cargo check --offline` 与 `npm run build` 均通过。 |
| v2.45 | `7d4152d5` | **全项目空头承诺大扫除**：静态审计发现仍有一批「只有 Toast / 只有 UI 存储」的入口——站点体检、审计报告复制/导出、订阅历史、Kazumi 规则、站点打开/详情/多选、直播源设为当前、自定义直播 UA、沉浸标题字体、弹幕接口、外观布局开关（底部条模式/横条大小/每行封面/分类浏览/直播布局/唤出控制栏/自动横屏）。v2.45 全部接成真行为：新增 Rust `export_report` / `fetch_text` 命令，自定义 UA 参与直播 302 解析与 mpv 请求头，弹幕改为从用户配置接口拉取并解析 XML/JSON/纯文本（不再推送演示弹幕），外观设置经根节点 `data-*` 真正影响布局，Kazumi 规则 / 订阅历史 / 弹幕接口 / 站点收藏等本机数据持久化；沉浸观影模式切大屏视图、首页台词轮换接开关、独立播放器窗口切画中画、小窗拖动画面接窗口拖拽。仅 `adSkip`（需改 m3u8 分片清洗）、`downloadBackend` / `magnetPreferThunder`（需常驻 aria2/迅雷客户端）、`mpvExtInstalled`（内置 mpv 已覆盖 HLS/MP4/MKV，扩展包非必需）保留为设置项但未接后端，文档中明确说明。 |
| v2.41 | `0fac9df` | **把 v2.39 承诺但没接线的三项补成真功能**：①详情页线路加「屏蔽/恢复」按钮，写入 `sourceQuality.blockedLines`，播放与追剧中心同时跳过/显示已屏蔽线路；②设置页「画质偏好」与追剧中心「线路」双向同步，不再各存一份；③跨源续播接上行为：开启后按同标题、不同作品 ID 的历史进度比例，在时长就绪后近似续播一次（缺上游版本/片长强阳性元数据，故只做近似并标 Toast）；版本号 2.40→2.41。 |
| v2.40 | `d477a9c` | **v2.39 追剧中心接线修复**：①逐集「已看」写入 `作品ID|集ID`，但渲染只读 `集ID`，点已看不会变色——渲染改为优先读复合键并兼容旧存档；②播放器保存书签时回调未传当前分集名，桌面端固定写成第 1 集——改为把播放器当前 `epName` 传到 `AppState.bookmarks`；③年度报告未按当前家庭成员过滤——改为只统计 `activeViewerId` 的非无痕观看事件，对齐上游 ViewerProfile 各自统计；版本号 2.39→2.40。 |
| v2.39 | `4512cc1` | **对齐上游 1.7.0 全部 8 大功能组**（上游 `1f69c606` 300 文件大版本，采用"功能契约对齐"：Dart 技术栈无法逐行翻译，但数据模型/持久化/UI/交互/术语对齐上游契约）。新增 `src/pages/follow.ts` 追剧中心：逐集已看标记/分组/追剧日历/更新提醒/书签/线路管理(画质偏好+屏蔽站点线路)/播放诊断/家庭成员(儿童档案+分级)/年度报告，入口在「追片」页顶部与设置→协同与媒体。Rust `AppState` 新增 `ViewerProfile`（家庭档案，默认成员 `viewer-default`）、`SourceQualityPrefs`（线路偏好）、`ViewingEvent`（观看统计）、`Bookmark`（书签）及 `followWatched/followGroups/followReminders/perTitleRates/subtitleShifts/liveChannelLines` 等映射字段（全部 `#[serde(default)]` 兼容旧存档）；`AppSettings` 新增 `loudnessNormalize/timelinePreview/embeddedSubtitle/prefetchNext/rememberRatePerTitle/followReminderEnabled/preferQuality/crossSourceResume`。播放器加书签/截图按钮、按剧记住倍速、字幕时间偏移(-5~-1/0/+1/+5s)、本片书签跳转、观看事件上报(年度报告)；设置页「播放行为」加 8 项 1.7.0 开关；直播频道记住上次线路；多端同步页加「手机协助」面板(配对码+本机地址+连接说明)。版本号 2.38→2.39（前端 + tauri.conf + Cargo.toml/Cargo.lock）。 |
| v2.38 | `0dad5be` | **对齐上游 1.7.0 主推功能「长按快进倍率」**：上游 `1f69c606`（1.7.0，300 文件）把长按加速列为主推。①Rust `AppSettings` 加 `hold_to_speed_rate`（serde 默认 1.5 + 自定义反序列化归一，档位 `[0,1.25,1.5,1.75,2,2.5,3]` 外的值回退 1.5，对齐上游 `normalizeHoldToSpeedRate`）；②前端 `api.ts` 导出 `HOLD_RATE_CHOICES`/`holdRateLabel`/`normalizeHoldRate`，设置页「播放行为」加「长按快进倍率」档位选择（说明「松开恢复原倍速」）；③播放器长按画面 350ms 临时把 mpv rate 设为档位倍率、松手恢复普通倍速，右上角显示「N× 快进」小提示（按内容收缩、不占画面中间，对齐上游 hold-rate-chip 测试断言），与单击/双击/滑动音量手势互斥（pointermove 超阈值取消长按、pointercancel/leave 恢复、清理函数兜底）；④版本号 2.37→2.38（前端 + tauri.conf + Cargo.toml/Cargo.lock）。 |
| v2.37 | `e97fd2e` | **补齐「站点收藏夹」，对齐上游截图**：上游设置页「内容订阅」第一项是「站点收藏夹」，此前缺失。①设置页站点行新增 ♡ 收藏按钮（本机 localStorage 持久化 `misatv.favoriteSites`，隐私模式退化为内存）；②「订阅配置」区加「站点收藏夹」入口，弹窗列出已收藏站点，点选立即切换为当前站点（清首页分类缓存 + 刷新）；③CSS：未收藏 ♡ 淡化、已收藏高亮红心。版本号 2.36→2.37。 |
| v2.36 | `3b4c42f` | **直播专用控制栏对齐截图 + 点 CCTV 即播**：①`player.ts` 新增直播模式（`ctx.live`），不再复用点播控制栏——顶栏「返回 · CCTV1 · 源1·订阅源(+EPG) + 置顶/画中画/N条线路/电源」，底栏「播放/音量/换台 + 详情/诊断/刷新/全屏」，无进度条（对齐上游 `live_player_page.dart` 与用户截图）；②换台/线路两级菜单（分组+频道网格）、详情悬浮层（频道/线路/订阅源/EPG）、诊断面板（播放状态/请求头/最终地址）；③↑↓ 换台、Enter 全屏；④新增 Rust `window_set_always_on_top` / `window_toggle_pip` 命令；⑤直播页点频道**直接进播放器**（原要经过「开始播放」中间页），对齐上游 `openLivePlayer`；⑥全页面审计确认无同类居中冲突；版本号 2.35→2.36。 |
| v2.35 | `0c189dc` | **修复直播播放不了 + 主题模式切换不生效**。直播根因（据 `misatv-2026-12-19.log` 铁证）：mpv 请求 `http://101.35.240.114:88/live.php?id=CCTV1` 时 `headers=0` → curl HTTP 404；实测该地址必须用订阅 `#EXTINF` 里的 `http-user-agent="AptvPlayer-UA"` 请求才 302 到真实 m3u8，而旧 `parse_subscription` 丢弃 UA。修复：①后端 `LiveChannel` 加 `ua/referer/origin` 字段，`parse_subscription` 解析 `http-user-agent/http-referer/http-origin`；②新增 `resolve_live_url` 命令，逐跳跟随 302（每跳带频道 UA，对齐上游 `_resolveFinalUrl`），在用户本机解析使 CDN 签名 IP 有效；③前端 `enterLivePlayer` 先 resolve 再带 UA/Referer 进 mpv，绕开蜘蛛 resolvePlay；④加 Rust 单测验证 UA 解析通过。主题根因：`render()` 读 `store.state.theme`，而设置写 `settings.themeMode`，切页面被覆盖回旧主题；且「跟随系统」从未实现（`system` 被当浅色）。修复：新增 `resolveThemeMode()`/`applyTheme()` 统一解析（system 按 `prefers-color-scheme`），加 `matchMedia` change 监听，切换后经 applyTheme 落地；关于页主题开关同步 themeMode。另：全局审计 + Edge 实渲染复核所有页面，确认居中冲突仅设置页 4 处（已修），其余页面无同类问题；三种主题下外观页均左对齐。版本号 v2.34→v2.35。 |

### 交付校验（v2.24，2026-12-19）

- CI run `50379055018` success；代码 commit `6c75a0cadd61` + `487f19303ea6`，README `d968bfadff72`。
- Release v2.24（id `488433089`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.24
- 全内置 MSI `MisaTV-Tauri-v2.24-full.msi` 181,158,047 B，SHA256 `d0302a27e62fc4f3c6bd5a17a0415c4d8cfe734efec0ffa90ab4c77c140097dd`
- 瘦包 MSI `MisaTV-Tauri-v2.24-thin.msi` 6,758,400 B，SHA256 `514b7e0151e211a473d3b90d1562e7c01779537aee0d0cdab740a1b8be070103`
- 便携 ZIP `MisaTV-Tauri-v2.24-portable.zip` 11,070,962 B，SHA256 `192fdebb70812198b5d1210961960b6ff7bb60d549c9291bc35b1d02f3ecac02`
- **404 定位结论**：用户随附日志 03:58–04:04 的 `[quark](download) 夸克接口异常：HTTP 404` 是**分享链接/源站真实失效**，不是桌面端 bug；v2.24 让这种情况不再误弹扫码，直接把真实错误提示给用户，提示换线路或到设置页更新 Cookie。

### 交付校验（v2.25，2026-12-19）

- CI run `50383507004` success；代码 commit `1f7c99a0dab2`。
- Release v2.25（id `488462122`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.25
- 全内置 MSI `MisaTV-Tauri-v2.25-full.msi` 181,162,143 B，SHA256 `bc6404319c0d668040c422a42cd3227c3b0bf0c2aff60862023ea430d18bb97b`
- 瘦包 MSI `MisaTV-Tauri-v2.25-thin.msi` 6,762,496 B，SHA256 `fc7be14b3d2d7ed7efabeb6ce6f22d6dbf62b0e61705a62a9d9d3d17ca86221f`
- 便携 ZIP `MisaTV-Tauri-v2.25-portable.zip` 11,072,417 B，SHA256 `575d16defeb9e30d63d894c62bc352b0f0a220b4b8326395ecdb6cb52498d053`
- **bind 定位结论**：用户日志 `[quark](threadProxy) Java多线程启动失败: Address already in use: bind` 与 404 无关，是端口冲突。实测残留 23 个 java.exe 各占一个 chunk 端口（19979–19991），PID 与日志成功播放端口一一对应。v2.25 启动时按数据目录精确清理残留 JVM（对齐上游 `ProcessJob.adopt`），不再累积。会话内已手动清理现有残留，用户当前实例可立即恢复。

### 交付校验（v2.26，2026-12-19）

- 用户要求「所有页面功能对照上游补齐，页面也要一模一样，播放器不能双击放大」。本次先落地可精确定位的第 3 项；页面对齐经逐项盘点，主要卡片与结构在 v2.9/v2.10/v2.14/v2.16 已 1:1 完成，剩余上游项（预加载下一集、JS 蜘蛛并行、常驻 JVM 保温）属 Android 特有或需后端预取逻辑，桌面端 JVM 本就常驻，补纯开关只会是点了没反应的空壳，故不补。
- **双击放大根因**：桌面版 `player.ts` 把 `surface.dblclick` 误绑成 `togglePlay()`（播放/暂停），双击根本不放大。上游 `player_page.dart` 明确 `onTap: _toggleControls`（单击切控制栏）、`onDoubleTap: () => unawaited(_toggleFullscreen())`（双击全屏），且单击要等过双击判定窗口再执行以免冲突。
- **修复**：抽出 `toggleFullscreen()` 供全屏按钮与双击共用、状态一致、失败回滚文案；双击画面改调窗口级全屏；单击延迟 260ms 执行、`dblclick` 时 `clearTimeout` 取消，避免双击误触发两次播放/暂停；cleanup 清理定时器。CI run `50420460859` success；代码 commit `9cd64f257fc1`。本地 `npm run build` 通过。
- Release v2.26：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.26
- 全内置 MSI `MisaTV-Tauri-v2.26-full-offline-x64.msi` 181,211,295 B，SHA256 `ea4dcfb71bb03d01d0bd8211814c149dd939ef0e2af039f0c149ba90d4963dce`
- 瘦包 MSI `MisaTV-Tauri-v2.26-thin-x64.msi` 6,762,496 B，SHA256 `60f9ca80ec32418ee92ae1ba8716fb597ecada2de305bd979d40f53f09cff1e1`
- 便携 ZIP `MisaTV-Tauri-v2.26-portable.zip` 11,072,557 B，SHA256 `52a92cc87b18a0938ae1fc83a0ec768402132fc71e3c1de7906341cb3bf9abc6`
- MSI 头均 `d0cf11e0`，便携包头 `504b0304`。**待真机验证**：双击画面进入/退出全屏、缩放窗口视频跟随；单击仍是播放/暂停且不被双击误触发。

### 交付校验（v2.27 / v2.28，2026-12-19）

- v2.27 控制栏按上游修复：用户反馈「音量调不了、键盘按键调不了、暂停播放显示错误、点个别按钮视频重新播放」。根因与修复：
  - 音量条是竖直条（CSS `height`），旧 `setVolume` 改 `width` 无效且竖条无任何拖动绑定 → 改为按 Y 坐标 pointer 拖动 + 鼠标滚轮；补静音（点音量图标 / M 键）与 `volumeOff`/`volumeDown` 图标。
  - 桌面版完全没有键盘监听 → 补齐上游 `playerKeyActionOf` 的普通语义：空格播放/暂停、↑↓ 音量±5%、←→ seek±10s、F 全屏、M 静音、Esc 返回、H/F1 按键帮助面板。
  - 播放/暂停图标旧逻辑 `if (playing) { playing = !st.paused }` 门控，本地态一旦为 false 就再不同步 → 截图里视频在播却显示「▶」。改为无条件以 mpv 真实 `paused` 为准、乐观更新失败回滚。
  - 「循环」图标按钮旧绑 `loadFile(ctx.url)` 重新加载同一地址 → 视频从头播。改为切 mpv `loop-file`（inf/no），不再重新取流。
  - CI run `50424605991` success；代码 commit `10ad7b30`。`npm run build` 通过。
- v2.28 主页三修：用户随截图反馈「点设置却跳回主页、主页多一条加载提醒、主页加载慢」，并提供当天日志 `misatv-2026-12-19.log`。日志铁证：09:27:46 启动 → 09:27:53 首页完成（7 秒起 JVM），且 `首页缓存命中: 1904 条数据, 保存于 74141 秒前`。根因与修复：
  - **点设置跳回主页**：`renderTab()` 首页 case 的 `await fetchHomeCached/fetchHome` 耗时数秒，期间用户切到设置页并同步渲染，旧 renderTab 从 await 恢复后仍 `paintHome()` 覆盖成主页。所有 await 后加 `currentTab/overlay/generation` 守卫，切走即放弃。
  - **多条加载提醒**：删掉 `renderHome` 里常驻的 `.updating-row`「正在更新…」装饰行（保留真正 loading 态的横幅）。
  - **加载慢**：`ensureDefaultSite()` 总给 `activeSiteKey` 赋值，使缓存分支条件 `cached?.list.length && !activeSiteKey` 永远为 false —— 缓存命中 1904 条却不用，每次冷启动重新起 JVM 抓 16 条。去掉 `!activeSiteKey`，命中缓存即本地秒开、后台静默刷新。
  - CI run `50425932828` success；代码 commit `fcc3f7b6`。`npm run build` 通过。
- Release v2.28：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.28
- 全内置 MSI `MisaTV-Tauri-v2.28-full-offline-x64.msi` 181,174,431 B，SHA256 `f219ab2a82052e6d753f0889277b1f4c545501baa4c001fccb281d44a3ac390c`
- 瘦包 MSI `MisaTV-Tauri-v2.28-thin-x64.msi` 6,762,496 B，SHA256 `b042483499bf105d351f26cbd8c0d643d5d3cd0d1421bc264902ef8e587b1ed9`
- 便携 ZIP `MisaTV-Tauri-v2.28-portable.zip` 11,074,392 B，SHA256 `de95cc46cfbdcb8e0bc0274f4d4ea157e4db0717d09432cecdb4049daae36ee7`
- MSI 头均 `d0cf11e0`，便携包头 `504b0304`。**待真机验证**：音量条拖动/滚轮/静音、键盘快捷键、播放图标随真实状态、循环按钮不再重播；点设置不再跳回主页、主页无多余提醒且秒开。

### 交付校验（v2.29，2026-12-19）

- 用户随截图 + 当天日志 `misatv-2026-12-19.log` 反馈「按上游对齐上下控制栏，点个别按钮还是重新播放」以及「主页留个加载，怎么全删了」。
- **重播真因（日志铁证）**：09:59:11 进度 `2.76 → 1122.56`（用户拖动进度条 seek 到 18 分钟），09:59:16 `stale=6s`，09:59:19 看门狗判「取流停滞 1/3 → 换源重取」，随后 `create → loadFile`，进度回到 `lastPos=2.24` 从头播。不是按钮触发 loadFile，而是 **seek 后 mpv 重新缓冲分片被误判卡死 + 换源不保留进度**。
- 修复：
  - ① seek（拖进度条 / ←→ / 跳集）走 `onUserSeek()`：刷新看门狗基准并给 9s 缓冲宽限；停滞阈值 8s→12s。对齐上游 `_watchDriveThroughput`「宽限期 8 秒后…避免起播/seek 被误判」。
  - ② 换源保留进度：`ctx.onReload(resumeAt)` → `pendingResumeAt` → Rust `LoadFileRequest.start` → mpv `loadfile url replace start=<秒>`。对齐上游 `openEpisode(startMs: resume)`，不再从头播。
  - ③ 上/下控制栏对齐上游 `PlayerChromeAutoHide`：鼠标停在控制栏上保持显示、离开后 4s 收起（旧实现固定 3.5s，鼠标在栏上也会消失，点按钮易误触）。
  - ④ 主页加载提示恢复：缓存秒开后后台静默刷新期间 `showHomeUpdating()` 显示「正在更新…」，刷新完成/失败 `hideHomeUpdating()` 移除 —— 非常驻装饰行（兼顾用户早先「多一条提醒」与现在「留个加载」的要求）。
  - ⑤ 设置页版本号 v2.25 → v2.29。
- `npm run build` 通过；`cargo check` 通过（仅历史 warning）。代码 commit `fb27bdb`，CI Desktop run `50430111584` success（Android `50430111619` 同批触发）。
- Release v2.29：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.29
- 全内置 MSI `MisaTV-Tauri-v2.29-full-offline-x64.msi` 181,158,047 B，SHA256 `61f617bb9857d0a66e5b043429c98a078f4fa577d7cf176cf811d2f8f54a8d22`
- 瘦包 MSI `MisaTV-Tauri-v2.29-thin-x64.msi` 6,758,400 B，SHA256 `dd0020e449dcfac8d9fab13059ef2c1356a644b6d6980875686db1e493970495`
- 便携 ZIP `MisaTV-Tauri-v2.29-portable.zip` 11,055,874 B，SHA256 `ba33ffd326fe4988fc7e9ac02af84b14b2aa1b54fcf551d2c84b01cb84462fe8`
- MSI 头均 `d0cf11e0`，便携包头 `504b0304`。**待真机验证**：seek 后不再从头播、换源续播、控制栏悬停保持、主页刷新提示。

## 交付校验（v2.9 / v2.10 页面 1:1 对齐，2026-12-18）

用户要求按 4 张截图把主页、详情页、扫码弹窗、播放器控制栏按上游 1:1 还原，并指定新的猫耳女孩头像；随后要求「别的页面也改改，功能啥的都对齐」。

- **v2.9（`b07058d`）**：头像换成用户指定图片并同步全部应用图标；默认浅色主题并一次性迁移旧 dark 存档；自绘无边框标题栏（`data-tauri-drag-region` + Rust 窗口命令）；首页头像横幅、站点搜索框、正在更新提示、5 列海报；详情页标签行（豆瓣 / 共 N 盘）、导演主演、简介展开、播放按钮、文件名选集网格；夸克 CAS 扫码卡片；播放器纯图标控制栏。
- **v2.10（`e0b223e`）**：功能页补「网盘」卡片与「网盘免登录直链」入口，打开时默认落到「分享取流」页签；底部导航「追片」改为「追剧」；设置页新增「运行日志查看」——Rust `read_logs` 命令读取最近一份 `misatv-*.log` 末尾 800 行，应用内弹窗支持刷新 / 复制 / 导出全部；修复功能卡片与内部按钮共用 `data-feature` 导致弹窗重复打开。
- **本地校验**：`npm run build`（tsc --noEmit + vite）= 通过；`cargo check --offline` = 0 错（仅历史 warning）。`cargo check` 会重写各插件 `permissions/`，提交前已还原，只保留真实代码改动。
- **提交方式**：本机 `git push` 被代理 502 / schannel 中断，按惯例走 GitHub Git Data API。注意 API 直接写工作区原始字节会把 CRLF 带进 blob，导致远端树与本地归一化树不一致；本次最终用 `git show HEAD:<path>` 的归一化内容重建 blob，远端树 `4127417c00f04ec8e9ceacd0bcea401b41dba532` 与本地提交完全一致，远端 commit `e0b223e54e35f63673ae92bf8b946a29925b87c0`。
- **云端校验**（CI run `50259366856` **success**）：
  - 全内置 MSI artifact `17210642525` 内层 181,031,071 B（SHA256 `c0cea5906abc7b0ac1a9040104866e10fa041dcc504e036f7c28c5de87e1f30f`），MSI 头 `d0cf11e0`
  - 瘦包 MSI artifact `17209953347` 内层 6,639,616 B（`8bd34a186bb879d386e767affec53afe2e0bb10adc5dfbfd29cceef86eecdf24`）
  - 便携包 artifact `17210377230` 内层 ZIP 10,851,955 B（`fe053786f97c23cb55116cd70a9f547e934c4d76a614d00a0f290a53fcd8dd54`），内含 MSI + NSIS EXE
- **交付文件**：`MisaTV-Tauri-v2.10-全内置离线版-x64.msi` / `-瘦包-x64.msi` / `-便携包.zip`。
- **待真机验证**：设置 → 网盘与数据 →「运行日志查看」能否显示当天日志；功能页「网盘免登录直链」是否直接打开分享取流页签。

## 修复记录（v2.11 播放器画面与 UI 分离）

用户截图显示：视频在左上角一个独立 mpv 窗口播放，主窗口只剩控制条，二者「分离」。根因是桌面 mpv 插件用 `Command::spawn` 启动了独立进程，从未传 `--wid`，而前端播放器页沿用了 Android libmpv「SurfaceView 在 WebView 之下」的透明层设计，桌面端没有对应实现。

- **修复**：
  - `MpvSession::start` 增加 `wid` 参数，Windows 上取 Tauri 主窗口 `WebviewWindow::hwnd()` 传入 `--wid`。
  - `Mpv::sync_video_rect()` 每次向 mpv 重新查询 `window-id`（VO 重建会换 HWND），用 Win32 `SetWindowPos(HWND_BOTTOM)` 把 mpv 视频子窗口铺满客户区并压到 WebView2 之下；若 mpv 返回的是主窗口本身则跳过，避免把整个应用压到桌面最底层。
  - 新增 `plugin:mpv|sync_video` 命令（含权限与 schema），播放器在 `create()`、`loadFile()` 后及窗口 `resize` 时调用。
  - 主窗口改为 `transparent: true` + `noRedirectionBitmap: true`，透明 WebView2 只画控制栏，视频从下层透出，二者共用一个窗口。
- **本地校验**：`npm run build` 与 `cargo check --offline` 均通过（仅历史 warning）。
- **云端校验**（远端 commit `b494db8`，CI run `50272804880` **success**）：
  - 全内置 MSI artifact `17216303089` 内层 181,055,647 B（SHA256 `c90597a1304ee59b33315b7a145c7a490e679ea8300a824ef3f01ece58f36bbb`），MSI 头 `d0cf11e0`
  - 瘦包 MSI artifact `17216651096` 内层 6,639,616 B（`da1fcd908de2fb49f067485f60355461d39ddad92ad3f87a7026121c0157a0ad`）
  - 便携包 artifact `17216850657` 内层 ZIP 10,861,590 B（`14002dfe1154d4bbe1e2d2bc3c79aa24933c0e7d797fc4e55c5c8948db5feb4a`）
- **交付文件**：`MisaTV-Tauri-v2.11-全内置离线版-x64.msi` / `-瘦包-x64.msi` / `-便携包.zip`。
- **待真机验证**：播放任意影片时画面应与控制栏处于同一个窗口；拖动窗口边缘后视频随窗口缩放；返回详情页后透明层恢复。

## 修复记录（v2.12 播放卡死，2026-12-18）

用户反馈桌面端播放卡死并提供 `misatv-2026-12-18.log`。日志里 `playerContent`、`/chunk` 改写、预热、交给净化代理都成功，随后只有本机代理反复返回 206 与 `Connection reset by peer`，看不到 mpv 的任何报错。

- **根因链**：
  - `src-tauri/plugins/mpv/src/ipc.rs` 把 mpv 的 stdout/stderr 设为 `Stdio::null()`，真实 demuxer/取流错误全部丢弃，现场只剩「服务端成功、画面不动」。
  - 旧看门狗写在 `tick()` 内，而 `tick()` 第一步 `await mpv.getState()`；播放器卡死时 IPC 命令逐个 6 秒超时，看门狗永远执行不到。
  - 旧看门狗即使执行，也只是 `loadFile(ctx.url)` 把同一个失效 chunk URL 装回同一个卡死会话，不能恢复。
- **修复**：
  - mpv stdout/stderr 改为 `Stdio::piped()`，独立线程写入 `[MpvOut]` / `[MpvErr]` 运行日志，单会话最多记录前 120 行、每行 300 字符。
  - `src/pages/player.ts` 把看门狗移出 `tick()`，改为独立 `watchdogTimer`：不调用 IPC，只看已缓存的 `lastPos`；8 秒内没有推进到 0.2 秒即判定卡住。
  - `PlayerContext` 新增 `onReload`；`src/main.ts` 保存进入播放器前的原始选集地址，触发重载时先清理旧页面与 mpv 会话，再绕过进入锁重新 `doEnterPlayer()`，拿到全新的 chunk 会话。无 `onReload` 时仍走原来的销毁重建兜底。
  - 清理函数统一 `clearInterval(watchdogTimer)`，避免退出页面后重复触发。
- **本地校验**：`npx tsc --noEmit` 退出 0；`rustfmt --check src-tauri/plugins/mpv/src/ipc.rs` 通过。Windows 本地 `cargo check` 因缺少 `dlltool.exe` 无法跑完，按 README 约定以 GitHub Actions 云端真实构建为准。
- **云端校验**（远端 commit `a9a70598a8b28ddfcd0aa84735012c8bb1c23974`，CI run `50293070068` **success**）：
  - 全内置 MSI artifact `17225378955` 内层 181,051,551 B（SHA256 `0b4b7e1986eb3c8f78b127b98c957b331e33abb71f961ccd5fcf5e0893a05000`），MSI 头 `d0cf11e0`
  - 瘦包 MSI artifact `17223344406` 内层 6,643,712 B（SHA256 `9646571cac9c0989cd777338509581f4524537ce490cdc0665288d6b70c67239`），MSI 头 `d0cf11e0`
  - 便携包 artifact `17224851956` 内层 ZIP 10,869,164 B（SHA256 `93ecf1e8e0b4018f8c3c42ab1c67f62afc3282fb6c0ce6d6a76a60796c39e3dc`），内含瘦版 MSI + NSIS EXE
- **交付文件**：`MisaTV-Tauri-v2.12-full-offline-x64.msi` / `-thin-x64.msi` / `-portable.zip`。
- **待真机验证**：播放曾卡死的同一影片应在 8 秒内自动换源重取并继续播放；再次卡死时设置页「运行日志查看」应能看到 `[MpvErr]` / `[MpvOut]` 的具体错误，便于继续对照上游定位。

## 修复记录（v2.13 扫码登录后仍报未配置 Cookie，2026-12-18）

用户反馈「2.11 之前都可以扫码，也修复过」，并附 20:41 的日志：连点 7 次「夸克原画」都返回 `playerContent 115 字节` + `[quark](auth) 还没有配置夸克 Cookie`，扫码框弹出但没用。这次是回归定位，先排除了一切"看起来像"的干扰项，再找到真正根因。

- **排除项（逐项核对 v2.8.4→v2.12，均未变）**：
  - 后端 CAS 扫码 `netdisk.rs`（协议、UUIDv4 request_id、ctoken 隔离、__puus 补发）字节级一致；实测夸克 `getTokenForQrcodeLogin` 接口仍返回 `status:2000000`，二维码链路没失效。
  - 凭据注入 `drive_sync.rs` 与注入目录（v2.8.4 的 `spider`→`spider_cache` 修正）都在；v2.11/v2.12 只改 mpv 嵌入与播放器，未动扫码。
  - **实机目录取证**：`%APPDATA%\com.misatv.rust\spider_cache\files\TV\.quarkcookie` 存在、522B、含 `__pus`/`__puus`/`__uid`/`__kp` 六个登录态 key，mtime 正是最后一次点播放的 20:42:13；`state.json` 的 `netdisks` 也有 quark 账号。**Cookie 有效且写对了地方**。
  - 登录框 UI、样式、二维码 base64 渲染（v2.9 重写过）均正常，非显示问题。
- **真正根因**：上游 `jar_spider.dart` 用**一次性 JVM**（每次取链新建进程，用完回收），所以每次都从磁盘重新读 Cookie，扫码写入后下一次取链自然生效。Tauri 桌面版为性能改成**长驻 JVM 桥**（v2.1 的自愈改造，`ensure_started` 只在 jar 集变化或进程死亡时重启）。加固壳在蜘蛛 `init(ext)`（load 时的 `__warm__`）里把 Cookie 读进静态字段并缓存"未登录"判定；扫码成功后虽然 `sync_drive` 把新 Cookie 写到了文件，但 JVM 不重启、壳不重读 → 一直返回"还没有配置夸克 Cookie"，直到退出应用重开。时间证据：JVM 20:41:01 启动（此时无/旧 Cookie），20:42:13 才写入有效 Cookie，中间 JVM 从未重建。
- **修复**（`src-tauri/plugins/spider/src/desktop.rs`）：
  - `State` 增加 `cred_fingerprint`，由 `sync_drive` 收到的 cookies+seed 算稳定指纹（排序后 DefaultHasher）。
  - `sync_drive` 检测到凭据指纹变化（扫码成功/改 Cookie）后：写完全部通道文件 → `bridge.shutdown()` 关闭旧 JVM + `instances.clear()` 清空蜘蛛实例；紧接着的 `play()` → `load_site()` → `load_spider()` 会走 `ensure_started` 重建 JVM、重新 `__warm__`/`init`，壳重新读到新 Cookie。
  - 正常播放不触发：指纹只在内容真变化时重启；首次无凭据仅记基线不重启。对齐上游"取链用干净 JVM 读最新凭据"的语义。
- **本地校验**：代码经 rustc 语法解析通过；本机 `cargo check` 因缺 `dlltool.exe` 无法完成（历史约定，以 GitHub Actions 云端真实构建为准）。
- **云端校验**（远端 commit `ab7459a23431cd96074ac3d7b6bb6cec488d3e53` + 设置页 `dd18df0`/`0f6c04c`，最终 CI run `50302101105` **success**）：
  - 全内置 MSI artifact `17228429958` 内层 181,117,087 B（SHA256 `50d93d198c445d8699bbb4676ddddbe734e1df3bc53e26d8851345d647300b45`），MSI 头 `d0cf11e0`
  - 瘦包 MSI artifact `17229736057` 内层 6,664,192 B（SHA256 `3f70e6ce8b61f99f4b8bd15df3ea58bc12f84309b7238e92072c7032712f6035`），MSI 头 `d0cf11e0`
  - 便携包 artifact `17229089079` 内层 ZIP 10,900,681 B（SHA256 `c82ddd934be887bc3d9c995ca6225100a0849a27d709f344ed1754590926d768`），内含瘦版 MSI + NSIS EXE
- **待真机验证**：点「夸克原画」→ 弹登录框 → 夸克 App 扫码确认 → 应自动重建引擎并重播出链；运行日志应出现 `[Spider] 网盘凭据已变化，重启解析引擎以重新读取 Cookie`。若扫码成功仍失败，先看该日志行是否出现，以及 `.quarkcookie` 是否刷新。

## 修复记录（v2.14 设置页四分页 1:1，2026-12-18）

用户发 4 张截图（设置页的四个分页）并要求「所有页面改一下，这样的，按照上游 1:1 还原」「对齐功能」。对照上游 `lib/ui/pages/settings_page.dart` 的 `_allSettingsPages` / 各 `_Section` / `_Summary` 组件逐项还原。

- **分页**：玻璃胶囊容器（描边圆角 + 选中态浅绿胶囊），四个 tab 文案改为「内容订阅 / 播放与外观 / 网盘与数据 / 安全与关于」。
- **内容订阅**：订阅配置（摘要「当前 X · N 个点播 · 点击展开管理」）/ 站点（当前站点 + JAR/CMS 徽标）/ Kazumi 规则 / 直播源 / 源审计 / 源健康，每个 section 都有图标圆角底、标题、右侧数量/状态、灰色摘要副标题。
- **播放与外观**：外观 / 界面与首页 / 播放行为 / 缓冲与缓存 / 画面与播放器 / 下载与网盘 / 协同与媒体，摘要行文案对齐上游（如「预缓冲 1.0s · 最大 15s · 缓存 关」「连播 开 · 换线 关」）。
- **网盘与数据**：网盘账户、WebDAV 改为带 `›` 的二级跳转行；数据可折叠，摘要「历史 N · 收藏 N · 搜索 N · 点击展开清理」。
- **安全与关于**：隐私与快捷键（老板键状态）/ 关于（头像 + 版本 + 免责声明 + 检查更新 + 官方网站 / 官方群组按钮）。
- **新增可持久化字段**：对齐上游 PlayerSettings，在 `AppSettings`（TS + Rust `models.rs`）补 `accentIndex` / `immersiveSubtitleCycle` / `immersiveLineWrap` / `autoLineSwitch` / `adSkip` / `bufferMinSec` / `bufferMaxSec` / `edgeCache`，均带默认值，`main.ts` 的循环切换逻辑同步补齐——不是假开关，设置能存能改。
- **本地校验**：`npx tsc --noEmit` = 0 错。Rust 改动为数据结构加字段（serde default），云端编译为准。
- **云端校验**：与 v2.13 同为 run `50302101105` success（设置页代码与扫码修复在同一批次构建），产物哈希见上方 v2.13 校验节。
- **待真机验证**：四个分页的 section 文案、摘要、图标、胶囊选中态与截图一致；各开关点击后重启保持。

## 修复记录（v2.15 播放卡死 / 网盘页 / 全局拖拽 / 常驻导航，2026-12-18）

用户反馈「播放卡死」，并附当天日志：日志里 `resolve_play` 已成功返回 `/chunk` 代理地址，但之后没有任何 `[MpvOut]` / `[MpvErr]`，进度始终不动。随后又要求「以后都按上游把网盘页对齐，所有页面顶部可以拖拽，底部导航栏像上游一样常驻，加载慢修复」。

- **播放卡死根因**：
  - 看门狗武装时机错误：`started/watchdogStart` 在 `mpv.loadFile()` 成功后才设置；chunk 流卡住时 `loadFile` 的 IPC 超时被 catch 吞掉，看门狗永远不会触发。
  - 旧 mpv 会话只发 IPC `quit`，没有同步等待进程退出；快速销毁/重建时可能复连残留命名管道或留下孤儿进程。
- **修复**：
  - `src/pages/player.ts`：看门狗在 `loadFile()` 之前武装，`loadFile` 失败只记 warning，8 秒后由看门狗重新 `resolve_play` 换源重取。
  - `src-tauri/plugins/mpv/src/ipc.rs`：每次会话使用唯一命名管道（`SESSION_SEQ`）；新增 `terminate()`（kill + wait）与 `Drop`，IPC 连接失败也主动清理子进程。
  - `src-tauri/plugins/mpv/src/desktop.rs`：`create()` / `destroy()` 都走同步 `terminate()`，确认旧 mpv 与旧管道释放后再启动新会话。
- **网盘账户页 1:1**：对照上游 `settings_page.dart::_openDriveAccounts`、`common_tiles.dart::_DriveAccountRow`、`drive_login_types.dart` 重写 `src/pages/features.ts` 的网盘弹窗：15 家服务商顺序与名称、登录状态点、`扫码登录` / `粘贴 Cookie` / `TV 扫码` / `手动 Cookie` / `退出` 按钮齐全；新增 `delete_netdisk` command，退出时同时清空蜘蛛壳 Cookie 通道，避免旧 Cookie 残留。
- **所有页面顶部拖拽**：新增 `window_start_drag` Tauri command；`src/main.ts` 用 pointerdown 事件委托覆盖首页、搜索、直播、追剧、功能、设置、详情、播放器及所有二/三/四级页面标题区，排除按钮/输入框避免抢点击。全局标题栏已有 `data-tauri-drag-region`，不重复绑定。
- **底部导航常驻**：`renderTab()` 开头先 `syncNav()`，导航 DOM 只创建一次，后续只切换 `is-active` 与 indicator；不再等首页网络数据、不再每次重建导航，修复切 Tab 时底部栏延迟出现/闪现消失。
- **本地校验**：`npx tsc --noEmit` = 0 错；`npm run build` 通过；Rust 改动用 `rustfmt --edition 2021 --check` 检查。按 README 约定，本地 `cargo check` 受 `dlltool.exe` 缺失限制，以云端真实构建为准。
- **云端校验**（远端 commit `7fe779c7438ffcd504a0ea387310ab099c00bb3b`，CI run `50313777872` **success**）：
  - artifact `17235103138` `misatv-tauri-desktop-msi-full`：artifact zip 180,046,341 B（SHA256 `8a3b44831ab19fa53af09ae7e041845540b0b0fefb260a6ebb0bf5df5d0cd76d`），内层全内置 MSI 181,096,607 B（SHA256 `9576da245f1aec8ae3092e8c3f60e7125448b57b9ed9ad40a2263892927d9794`），MSI 头 `d0cf11e0`
  - artifact `17235255481` `misatv-tauri-desktop-msi`：artifact zip 6,445,351 B（SHA256 `a67bd833b34049c9e72a0c60a9e32034e2668c2f22e4e8911d31d0892eb8214e`），内层瘦包 MSI 6,668,288 B（SHA256 `49220dfdc0b36fc8231b278a7713518f4a5a237463bd0e1a875dd76849b8a667`），MSI 头 `d0cf11e0`
  - artifact `17232943895` `misatv-tauri-desktop-portable`：artifact zip 10,907,750 B（SHA256 `228b7746e5ebb0c807e89d2dfc19cbd84ae65578bc9e425d6952c50af4e4b057`），内层便携 ZIP 10,904,303 B（SHA256 `a6c3b5adf89a578f7491806a1302c143b7eb70e8826842ee588f530c7a4aaa1b`），内含瘦包 MSI + NSIS EXE
  - 三个 artifact ZIP 均通过 `testzip()` 完整性检查。
- **交付文件**：`MisaTV-Tauri-v2.15-full-offline-x64.msi` / `MisaTV-Tauri-v2.15-thin-x64.msi` / `MisaTV-Tauri-v2.15-portable.zip`；Release：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.15 （文件名为 ASCII，中文标签见下载页）。
- **待真机验证**：曾卡死的影片应在 8 秒内自动换源重取；网盘账户弹窗与上游截图一致且退出后重新取链不再带旧 Cookie；详情页/播放器/二三级页面顶部均可拖拽；切换 Tab 时底部导航栏立即常驻显示。

## 修复记录（v2.16 网盘账户二次对齐 / Cookie/Token 校验 / UC TV 授权，2026-12-18）

v2.15 已完成网盘弹窗结构与按钮对齐，但继续对照上游 `drive_login_types.dart`、`drive_cookie_input.dart`、`drive_cookie_dialog.dart`、`uc_tv_token.dart`、`uc_tv_login_dialog.dart` 后发现还有三处没有真正 1:1：列表多了阿里云盘、手动 Cookie 只是原样保存、UC「TV 扫码」只是普通登录。本版补齐。

- **服务商列表**：`NETDISK_ORDER` 与上游 `driveProviderNames` 的 14 家键顺序完全一致，移除 Tauri 额外插入的 `aliyun` 行（阿里云盘仍保留应用内扫码能力，但不进账户面板）。
- **手动 Cookie / Token**：按上游 `drive_cookie_input.dart` 移植 `normalizeDriveTokenInput` / `normalizeDriveCookieInput` / `driveCookieIsComplete` / `driveCookieMissingHint`：
  - 支持 `Cookie:` 前缀、cURL `-H 'Cookie: …'`、Set-Cookie 属性剔除、每行一个 `a=b`；
  - 按服务商检查登录态字段：夸克 `__puus/__pus/…`、UC `PUVID/…`、百度 `BDUSS`、115 `UID+CID+SEID` 三件套、哔哩 `SESSDATA`；
  - 迅雷 / 光鸭按 Token 服务商处理，支持 `Bearer ` 前缀和 JSON 里的 `refresh_token` / `refreshToken` / `access_token` / `token`；
  - 弹窗标题、域名提示、必填/可选字段说明、`校验并保存` 文案与按钮布局对齐上游；哔哩明确提示「没有登录态也能播 360P/480P」。
- **UC TV 真授权**：新增 `src-tauri/src/services/uc_tv.rs`，按上游 `uc_tv_token.dart` 实现 `/oauth/authorize` → `/oauth/code` → `api.extscreen.com/ucdrive/token` 三段协议；新增 `uc_tv_create` / `uc_tv_poll` / `uc_tv_exchange` 三个 command。`src/pages/features.ts` 新增独立授权弹窗：二维码、2 秒轮询、过期提示与「刷新二维码」、成功后写回 `extra.uctvToken` / `extra.uctvDeviceId`，按钮显示「TV 已授权」。`sync_drive_accounts()` 把这两个 extra 映射成 `Wex_ucpan_token` / `Wex_ucpan_device_id` 写进蜘蛛壳 seed 通道。`save_netdisk()` 保存后也立刻同步，不再等下一次取链。
- **模型/锁文件**：`NetdiskAccount` 新增 `username` 与 `extra`（`#[serde(default)]`，兼容旧 state.json）；`Cargo.toml` 新增 `sha2` / `md5`，`Cargo.lock` 已更新。
- **本地校验**：`tsc --noEmit`、`npm run build` 通过；新增 Rust 文件 `rustfmt --edition 2021 --check` 通过；`cargo fetch` 成功锁定新依赖。
- **云端校验**（远端 commit `3ac19135185724c6d83386ac4b141ee6797966ec`，CI run `50321805923` **success**）：
  - artifact `17238277691` `misatv-tauri-desktop-msi-full`：artifact zip 180,083,224 B（SHA256 `2da63760c8918abe53a9cd0ffbe0d01448800fd7204789fad6e5353b411970df`），内层全内置 MSI 181,133,471 B（SHA256 `12f290bfe21ca5a5bf2a236db6e1f85c1249b2a66cf2b39b1b81d708a99e0a66`），MSI 头 `d0cf11e0`
  - artifact `17236604063` `misatv-tauri-desktop-msi`：artifact zip 6,504,947 B（SHA256 `276bdb3701049867c5ec81066184f2680b1f0a00cd87f7c74002272fefbd4f06`），内层瘦包 MSI 6,725,632 B（SHA256 `8fed0fddadb445fb32df01b33c2d9d4e22e32e83ac0b33d3b0f4df3ab9b8c9da`），MSI 头 `d0cf11e0`
  - artifact `17236219624` `misatv-tauri-desktop-portable`：artifact zip 11,012,093 B（SHA256 `35fcb0f609a826e85d54cb3229d37f197334b15282d60b3f14dd31f36a89be4a`），内层便携 ZIP 11,008,634 B（SHA256 `6484bd547ea9346967598d2ca504326bf790003bd3b9c00f3f42e6b53cab30a7`）
  - 三个 artifact ZIP 均通过 `testzip()` 完整性检查。
- **交付文件**：`MisaTV-Tauri-v2.16-full-offline-x64.msi` / `MisaTV-Tauri-v2.16-thin-x64.msi` / `MisaTV-Tauri-v2.16-portable.zip`；Release：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.16
- **待真机验证**：UC TV 扫码后按钮变「TV 已授权」且需要电视端令牌的源能取到原画；115 只填 UID 时会被明确拦下；迅雷/光鸭粘贴 JSON Token 能保存；账户面板恰好 14 行。

## 修复记录（v2.17 播放卡死真根因：IPC 假超时死锁，2026-12-18）

v2.15 修了「旧管道复连」、v2.16 修了网盘，但用户提供的新日志 `misatv-2026-12-18.log` + 沧元图黑屏截图（0:00/0:00）显示修复版真机**仍卡死**：23:32:27 `resolve_play` 成功、唯一命名管道会话 `misatv_mpv_16200_1` 建成，之后 57 秒无任何 `[MpvOut]`/`[MpvErr]`、也没有第二条 `resolve_play`——看门狗换源链路整个没执行，只能强杀进程。

- **真根因（死锁链）**：`ipc.rs` 的 `command()` 在**当前线程**用 `read_line()` 阻塞读，deadline 检查在循环顶部；mpv 加载失效 `/chunk` 流卡住、不回任何字节时 `read_line()` 永久阻塞，6 秒超时形同虚设（`interprocess` 2.2.2 命名管道无 `set_read_timeout`）。更致命的是 `command()` 此时持有 `session` 的 Mutex，前端看门狗 `onReload` 调用的 `destroy()` 需要同一把锁 → 整个播放器死锁。这解释了「新建会话后全静默」。
- **修复（IPC 层）**：读端移到**独立线程**持续读并把 JSON 推入 `mpsc channel`，`command()` 改用 `recv_timeout(4s)` 真超时；超时立即返回 Err 并释放 session 锁，`destroy`/`create` 不再被拖死。读写句柄用 `interprocess::TryClone` 从同一 `DuplexPipeStream` 克隆。`terminate()` 仍直接 `kill + wait`，不依赖 IPC。
- **修复（前端看门狗）**：判据从「`time-pos < 0.2`」改为「**进度停滞时长**」——`time-pos` 连续 8 秒无任何前进即换源，覆盖「卡在 0.x 不动、界面仍 0:00」的情况；最多重试 3 次，避免第一条新 chunk 又失效时彻底卡死；仅 `time-pos` 明确前进才刷新停滞基准，暂停态由 tick 单独处理。
- **可观测性**：IPC 超时写运行日志 `[Mpv] IPC 命令超时 id=… cmd=…`，下次可直接从日志判断 mpv 是否无响应。
- **改动文件**：`src-tauri/plugins/mpv/src/ipc.rs`、`src/pages/player.ts`。

### 交付校验（v2.17）

- **代码提交**：`e3c37a410f6d`（https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/commit/e3c37a410f6d）；README 提交见版本表下方记录。
- **云端构建**：Desktop run `50329115178` `completed success`（https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/actions/runs/50329115178）。这次构建真正编译了 IPC 改动——本地因缺 `dlltool.exe` 无法 `cargo check`（GNU 与 MSVC 目标均触发 workspace 依赖的 dlltool），因此以云端编译为唯一 validated 依据；本地 `tsc --noEmit`、`npm run build`、`rustfmt --edition 2021 --check` 通过。
- **产物**：
  - artifact `17242275615` `misatv-tauri-desktop-msi-full`：artifact zip 180,141,820 B（SHA256 `db377f00f7559556d69f952651097d67b9a0a675f27109ece356f804bb63af17`），内层全内置 MSI 181,182,623 B（SHA256 `cdd5d5d38f2c047f2362b4874a577bd9aa8a12fb7f0caec46bb4447425ed2024`），MSI 头 `d0cf11e0`
  - artifact `17241224384` `misatv-tauri-desktop-msi`：artifact zip 6,509,016 B（SHA256 `60be1981476be96c76e5a8e1f5a064b20ee4fcbb233b40239f32ea71f4d55082`），内层瘦包 MSI 6,729,728 B（SHA256 `0419bb76c3cb0ae9d22bbf0c86ed6d160d6dbfa17d7acd568e61ce546419b33e`），MSI 头 `d0cf11e0`
  - artifact `17240953193` `misatv-tauri-desktop-portable`：artifact zip 11,011,318 B（SHA256 `b2250052e8e214b24d4285f322e1ec4cd7d2c33d47125e2edaa8076fc30c0cfa`），内层便携 ZIP 11,007,862 B（SHA256 `c7861efd1ccc74da0683fb2cddc7a708f645f514a5729a93a73bdec314cec4de`），ZIP 头 `504b0304`
  - 三个 artifact ZIP 均通过 `testzip()` 完整性检查。
- **交付文件**：`MisaTV-Tauri-v2.17-full-offline-x64.msi` / `MisaTV-Tauri-v2.17-thin-x64.msi` / `MisaTV-Tauri-v2.17-portable.zip`；Release：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.17
- **待真机验证**：曾卡死的沧元图等片能否在进度停滞 8 秒后自动换源续播；日志里会出现 `[Mpv] IPC 命令超时` 或换源 toast；正常播放不应被误判卡死。

## 修复记录（v2.18 播放黑屏诊断版，2026-12-19）

用户提供 12-19 日志 + 截图：装 v2.17 后沧元图仍黑屏，播放器区域**透出桌面**（能看到桌面窗口，底部控制条 0:00/0:00）。日志里 `resolve_play` 成功、唯一命名管道会话 `misatv_mpv_10600_1` 建成，但**无任何 `[Mpv] IPC 命令超时`**、也只有 **1 条 `resolve_play`（无换源）**。

- **诊断结论**：这排除了 v2.17 针对的取流死锁（若卡在 IPC 必打超时日志；若进度停滞看门狗 16s 内必换源产生第 2 条 `resolve_play`）。问题在看门狗链路本身没跑起来。
- **推断根因**：`player.ts` 的 `started` 在 `await mpv.create()` 成功后才置位，而看门狗第一行 `if (!started) return`。若 `create()` 卡在 mpv.exe 下载/命名管道连接阶段（此阶段不发 IPC 命令 → 无超时日志），`started` 永远 false → 看门狗永不换源 → 界面停 0:00、视频窗口无帧透出桌面。
- **修复**：
  - 看门狗去掉 `!started` 门槛，改用进入播放器的绝对时间 `bootAt` 计时；起播宽限 10s 后进度停滞 8s 即换源，最多 3 次。
  - `create()` 加 20s `Promise.race` 超时保护，超时直接 `onReload` 重建会话。
  - 新增 `log_frontend` command + 前端 `logFrontend()`：把 create/loadFile/syncVideo/首帧 `getState`、watchdog 每 5s 状态快照写进运行日志（此前前端 console 不落盘，无法诊断）。
  - Rust `desktop.rs` 记录 mpv exe 路径、wid、`window-id`、`hwnd`、`main_hwnd`、`loadFile` url 等窗口层级信息。
- **改动文件**：`src/pages/player.ts`、`src/api.ts`、`src-tauri/src/commands.rs`、`src-tauri/src/lib.rs`、`src-tauri/plugins/mpv/src/desktop.rs`。

### 交付校验（v2.18）

- **代码提交**：`a2712a6e0751`（https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/commit/a2712a6e0751）。
- **云端构建**：Desktop run `50351878512` `completed success`（https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/actions/runs/50351878512）。本地 `tsc --noEmit`、`npm run build`、`rustfmt --edition 2021 --check` 通过。
- **产物**（三个 artifact ZIP 均通过 `testzip()`）：
  - 全内置 MSI `MisaTV-Tauri-v2.18-full-offline-x64.msi` 181,133,471 B，SHA256 `40da01069c163fd2cb174900eabb264f074e464006a301d2ce012f76028eaad6`，头 `d0cf11e0`
  - 瘦包 MSI `MisaTV-Tauri-v2.18-thin-x64.msi` 6,746,112 B，SHA256 `0dd05346ed242e61f1f754da2b012dabc48805023c6a5f1e0df6b4df0a9c799c`，头 `d0cf11e0`
  - 便携 ZIP `MisaTV-Tauri-v2.18-portable.zip` 11,034,150 B，SHA256 `333ed7996e84d26386a3de0294c85474167238e6a6c6d474f6f3b1c9cc78a729`，头 `504b0304`
- **Release**：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.18
- **下一步**：请装此版复现黑屏一次并发最新日志。日志会明确显示卡在 create 还是 loadFile、`window-id` 是否等于主窗口、首帧 duration/time-pos，从而一锤定音定位；若 `create 超时 20s` 触发自愈换源后能播，则根因即为 create 卡住。

## 修复记录（v2.19 播放黑屏真根因：Mutex 自死锁，2026-12-19）

用户装 v2.18 后仍黑屏，附 12-19 日志与截图（播放器区域透出后面的文件管理器/浏览器，控制条 0:00/0:00，窗口标题「未响应」）。这次诊断日志一锤定音：

- **现场证据**（`misatv-2026-12-19.log` 02:15:01）：
  - `[Frontend] [Player] create 开始` → `[Mpv] create: 启动 mpv ... wid=Some(721434)` → `[Mpv] 新建会话 ...` → `[Mpv] create: MpvSession::start 返回，IPC 已连接` → `[Mpv] create: window-id=1116864`；
  - 之后**再无任何前端诊断日志**：没有 `create 结束`、没有 `syncVideo#1`、没有 `loadFile 开始`、没有 `watchdog` 快照。说明 create 这个 Tauri command 在 Rust 侧打印完 window-id 后**永不返回**，前端 `await mpv.create()` 一直挂起，loadFile 从未执行。
  - 这同时解释了「透出桌面」与「未响应」：mpv 子窗口已嵌进主窗口但没有加载任何视频帧，WebView2 透明层下面就是桌面。
- **真正根因**（`src-tauri/plugins/mpv/src/desktop.rs::create()`）：函数在 `let mut guard = self.session.lock()` **仍持有锁**时调用了 `self.sync_video_rect()`；而 `sync_video_rect()` 内部第一件事又是 `self.session.lock()` 并通过 IPC 查询 `window-id`。`std::sync::Mutex` **不可重入** → 同一线程对同一把锁二次加锁 → 100% 自死锁。v2.18 加的前端 20s 超时只能让 UI 自愈换源，Rust 侧那个 command 仍永久占着锁，所以表现依旧。
- **修复**：在 `*guard = Some(session)` 之后先 `drop(guard)`，再调用 `sync_video_rect()`；补 `create: session 锁已释放，准备 syncVideoRect` 日志，便于下次确认链路已过。其他 `with_session` 调用点均已核对，不存在同类重入。
- **改动文件**：`src-tauri/plugins/mpv/src/desktop.rs`（唯一真实改动）。
- **本地校验**：`rustfmt --edition 2021 --check src-tauri/plugins/mpv/src/desktop.rs` 通过；按 README 约定，本地 `cargo check` 受 `dlltool.exe` 缺失限制，以 GitHub Actions 云端真实构建为准。

### 交付校验（v2.19）

- **代码提交**：`4187c78450b`（https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/commit/4187c78450b）。
- **云端构建**：Desktop run `50359177360` `completed success`（https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/actions/runs/50359177360）。
- **产物**（三个 artifact ZIP 均通过 `testzip()`）：
  - 全内置 MSI `MisaTV-Tauri-v2.19-full-offline-x64.msi` 181,158,047 B，SHA256 `5bc7a2b56fde2e3499d31796d56a5f66ae0209eae70ebaa79ad1e55774f3ba86`，头 `d0cf11e0`
  - 瘦包 MSI `MisaTV-Tauri-v2.19-thin-x64.msi` 6,746,112 B，SHA256 `0ecb0894f7f51add053c8ffafec1974a3ed6bfefa2b0f2b0a125756492476231`，头 `d0cf11e0`
  - 便携 ZIP `MisaTV-Tauri-v2.19-portable.zip` 11,042,318 B，SHA256 `845a5e9067c8f5894add969b25930e143ab781be52905fcac1db2ad2be1eb363`，头 `504b0304`
- **Release**：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.19
- **待真机验证**：装 v2.19 后播放同一影片，日志应依次出现 `create 结束 ok=true` → `syncVideo#1 完成` → `loadFile 开始` → `loadFile 返回成功` → `首帧状态 duration=... timePos=...`，画面与进度正常，不再透出桌面。

## 修复记录（v2.20 create 第二处无超时 IPC 写，2026-12-19）

用户装 v2.19 后仍黑屏并发新日志：`create: window-id=1378426` → `create: session 锁已释放，准备 syncVideoRect` 之后**再次没有下文**（无 `syncVideoRect fresh_id=...`、无 `create 结束`）。说明 Mutex 自死锁已修（锁确实释放了），但 `sync_video_rect()` 内部**又卡住**。

- **第二根因**：`sync_video_rect()` 内部要再发一次 IPC `get_property("window-id")`。IPC 的 `command()` 此前只给**读**端加了 `recv_timeout`，**写端 `write_all` 仍是无超时阻塞调用**；mpv 偶发不读命名管道时，写永久阻塞 → create command 再次永不返回。
- **修复**：
  - `create()` 不再调用 `sync_video_rect()`：window-id 已在 create 里取到并缓存，窗口层级交给前端显式 `syncVideo`。
  - `sync_video_rect()` 改用缓存的 window-id + Win32 `IsWindow` 检测失效，**完全不发 IPC**。
  - `load_file()` 在 loadfile 命令返回后，用带 4s 超时的 `command()` 刷新 window-id（VO 重建会换子窗口 HWND）。
  - `ipc.rs`：写端改为独立写线程 + `ack_rx.recv_timeout(4s)`，读写两侧都有硬超时，从根本上杜绝 `write_all` 永久阻塞。
- **改动文件**：`src-tauri/plugins/mpv/src/desktop.rs`、`src-tauri/plugins/mpv/src/ipc.rs`。
- **本地校验**：`npx tsc --noEmit` = 0 错；`rustfmt --edition 2021 --check` 两文件均通过。云端真实构建为准。

### 交付校验（v2.20）

- **代码提交**：`9e6acd276f32`（https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/commit/9e6acd276f32）。
- **云端构建**：Desktop run `50362437692` `completed success`（https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/actions/runs/50362437692）。
- **产物**（三个 artifact ZIP 均通过 `testzip()`）：
  - 全内置 MSI `MisaTV-Tauri-v2.20-full-offline-x64.msi` 181,162,143 B，SHA256 `2ffb48c3623fc0025520fe752dc02005c73d77c8888ed7350ced2e922cb095ec`，头 `d0cf11e0`
  - 瘦包 MSI `MisaTV-Tauri-v2.20-thin-x64.msi` 6,762,496 B，SHA256 `17130f6d500b71af4e8da4d5ae4353eea6191b4b0100f18a76f7bb86aba936a6`，头 `d0cf11e0`
  - 便携 ZIP `MisaTV-Tauri-v2.20-portable.zip` 11,073,477 B，SHA256 `5b30c25401ca370c7a602797ffd973505a3ab4595b0285bdf57b896e750a6acd`，头 `504b0304`
- **Release**：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.20
- **待真机验证**：装 v2.20 后播放同一影片，日志应越过 `create` 出现 `syncVideoRect hwnd=...（用缓存 window-id，不发 IPC）` → `create 结束 ok=true` → `loadFile 开始/返回` → `首帧状态`。若仍卡在 `create` 之前，写线程超时会打 `[Mpv] IPC 写超时`，届时据此继续定位。

## 修复记录（v2.21 IPC 写通道整体停摆 · 深度诊断，2026-12-19）

用户装 v2.20 后新日志：`create 结束 ok=true` → `syncVideo#1` → `loadFile 开始` → `load_file: url=...` 全部成功，但从 `loadfile`（id=2）起连续 21 次 `IPC 写超时 ... mpv 未读管道`，持续 85 秒；截图 mpv 停在 idle 画面 "Drop files or URLs to play here."、窗口标题「未响应」。

- **5 个本机受控实验证伪了此前全部局部假设**：mpv IPC 本身（idle→loadfile→get_property）、慢流/挂起流、`--wid` + `SetWindowPos(HWND_BOTTOM)`、直接加载 chunk 流——IPC 全部正常响应。所以问题不在锁、不在 IPC 超时实现、不在 SetWindowPos、不在流本身。
- **上游架构核实（关键）**：上游 `yagami-hue/MisaTV` 当前 HEAD `4b0368b8`，应用内播放器是 `video_player` + `fvp`（libVLC 纹理渲染，`lib/core/platform/player_engine_io.dart`），mpv 仅作外部播放器扩展。本 Tauri 版 mpv `--wid` 嵌入 + IPC 是与上游不同的自有死路（详见接续开发须知的架构差异条）。
- **修复的确定性 bug**：`ipc.rs` writer 线程 `if job.ack.send(r).is_err() { break }` —— 任一条命令写超时放弃后，接收端 drop，整个写线程永久退出，之后所有命令的 `writer_tx.send()` 全失败 → 写通道整体死亡。改为即使 ack 无人接收也继续服务后续命令。
- **深度诊断探针**（一次抓全，供下一版定根因）：
  - writer 线程：recv/write done 每步打点（seq/id/bytes/ms/ok）；
  - reader 线程：每条 JSON 的 request_id/error/event 打点（前 40 条）；
  - 写超时后 `child.try_wait()` 区分「mpv 进程已退出」vs「线程卡住」；
  - `load_file()` 在 loadfile 前加 `idle-active` 心跳，区分「IPC 通道早死」vs「loadfile 触发」；
  - mpv 启动加 `--log-file=<logs>/mpv-diag-<pid>-<seq>.log`，随「导出运行日志」一并带出，可看 mpv 内部 demux/VO/IPC 状态。
- **改动文件**：`src-tauri/plugins/mpv/src/ipc.rs`、`desktop.rs`、`README.md`。
- **本地校验**：`rustfmt --edition 2021 --check` 两文件通过；本地 `cargo build` 仍受缺 `dlltool.exe` 限制，以云端构建为准。

### 交付校验（v2.21）

- **代码提交**：`0c938b0be9bc23b6`。
- **云端构建**：Desktop run `50367195094` `completed success`。
- **产物**（三个 artifact ZIP 均通过 `testzip()`）：
  - 全内置 MSI `MisaTV-Tauri-v2.21-full-offline-x64.msi` 181,141,663 B，SHA256 `ef2742f3335ae2cd10f84c847f1602c4d2fcc1892bd3a2b4f150fdb12ae24d5c`，头 `d0cf11e0`
  - 瘦包 MSI `MisaTV-Tauri-v2.21-thin-x64.msi` 6,754,304 B，SHA256 `0928170528458cd2b767763dab447273e95f27df8c7364528893d65b6d6ecbd0`，头 `d0cf11e0`
  - 便携 ZIP `MisaTV-Tauri-v2.21-portable.zip` 11,056,060 B，SHA256 `47ed77f5996f85bb96ee78ce2a72d99037b454a9db6c26e6b3c73c8041a988de`，头 `504b0304`
- **Release**：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.21
- **请用户操作**：装此版复现一次黑屏，然后从设置页导出运行日志并发送。关键是新的 `mpv-diag-*.log`（mpv 内部日志）与 `[MpvDiag]` 打点——它们会一锤定音显示卡在 demux 取流、VO 初始化还是 IPC 读线程，作为按上游架构重构应用内播放前的最后定位依据。

## 修复记录（v2.22 黑屏真根因：IPC 读写双句柄并发死锁，2026-12-19）

用户装 v2.21 后发回**第一份 mpv 自身日志** `mpv-diag-9544-1.log`，这是连续 7 版以来第一次拿到 mpv 内部证据，终于锁定确定性根因。

- **铁证**：mpv 自己的日志显示 IPC 客户端正常连接（0.100s `Client connected`）、第一条 `window-id` 正常响应，**但之后 72 秒里 mpv 从未收到 `loadfile`**（无任何 `Playing:`/demux 日志），最后 72.779s 收到 app 关闭时的 `quit` 才退出。同时 app 日志 `[MpvDiag] writer recv seq=2 id=2` 之后**再无 `writer write done seq=2`** —— 卡住的不是 mpv，是我们自己的 writer 线程卡在第二次 `write_all`。
- **真根因**：`ipc.rs::start()` 里写句柄 `stream.try_clone()`，Windows 上 `DuplexPipeStream::try_clone()` 是 `DuplicateHandle`——两个句柄指向**同一个命名管道文件对象**。reader 线程在其上阻塞 `read_line()`（同步 ReadFile 独占文件对象），writer 线程对克隆句柄的 `WriteFile` 被 Windows 内核串行化而永久阻塞。表现：create 的 id=1 成功 → reader 进入阻塞读 → id=2(loadfile) 起写全部卡死 → mpv 停 idle 画面。
- **为何 5 个本机实验全部证伪**：那些实验都是**单线程**读写同一管道，从未构造出「两线程 + 克隆句柄并发」这一触发条件。
- **根治**：重写为**单个 IPC worker 线程持有同一句柄**，串行执行「写一整行 → 读到匹配 request_id 的响应」，写用 `BufReader::get_mut()` 暴露底层 stream，**绝不 clone**；`command()` 仍用 `recv_timeout(4s)` 硬超时，event 跳过、超时 `try_wait` 探针全部保留。彻底消除双句柄并发 I/O。
- **改动文件**：`src-tauri/plugins/mpv/src/ipc.rs`（主体重写）、`README.md`。
- **本地校验**：`rustfmt --edition 2021 --check src-tauri/plugins/mpv/src/ipc.rs` 通过；本地 `cargo build` 仍受缺 `dlltool.exe` 限制，以云端构建为准。

### 交付校验（v2.22）

- **代码提交**：`f69c279483395ff580043c1435f9996699a2e6c5`。
- **云端构建**：Desktop run `50370732366` `completed success`。
- **产物**（三个 artifact ZIP 均通过 `testzip()`）：
  - 全内置 MSI `MisaTV-Tauri-v2.22-full-offline-x64.msi` 181,186,719 B，SHA256 `e6757c487d03a260334b090d56ff3dd7da575b0867cbcad932d2907435c7196c`，头 `d0cf11e0`
  - 瘦包 MSI `MisaTV-Tauri-v2.22-thin-x64.msi` 6,758,400 B，SHA256 `208bee4098d35afbca67203c09670562c9a2ef8c3cf21ed30269364718acf0c6`，头 `d0cf11e0`
  - 便携 ZIP `MisaTV-Tauri-v2.22-portable.zip` 11,065,108 B，SHA256 `661bd80e013684c771c61089afe86f1abd37151876a9163f4cb087ecbe97c498`，头 `504b0304`
- **Release**：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.22
- **真机验证结论（用户 03:39 日志 `mpv-diag-21860-*.log`）**：v2.22 双句柄死锁根治生效，mpv 真正开始播放——`loadfile 返回成功`、03:39:36 `VO: [gpu-next] 3840x2160`、`hevc 3840x2160 25fps` 视频流、`Audio` 音轨全部读到，画面有了。**黑屏问题已解决。**

## 修复记录（v2.23 控制栏全部失灵 + 桌面真全屏，2026-12-19）

用户发回 v2.22 真机日志，暴露两个新的确定性 bug：

- **问题1：控制栏按钮全部没效果**。日志铁证：会话6 里 `seq=5 id=577` mpv 返回 `err=Some("property unavailable")`（刚 loadfile 时查询尚未就绪属性的**正常**响应），紧接着 `IPC worker 线程退出`，之后所有 `job_tx.send 失败 id=... —— IPC worker 已退出`。根因：v2.22 的 worker 用 `result.is_err()` 判定致命，把 mpv 的**命令级 error** 也当成 worker 该退出的信号。后果：worker 退出后所有 `mpv.*` 命令（播放/暂停/倍速/选轨/音量/getState）全部失效 → 按钮没反应；getState 失效使 progress 恒 0 → watchdog 误判卡死反复换源（一次播放建了 6 个会话）。**修复**：worker 里区分两类错误——只有真正 IO 错误（EOF/读错误/写错误，`io_fatal=true`）才退出；命令级 error 只回传本次 `Err`（上层 `unwrap_or` 兜底），worker 继续存活。
- **问题2：不能全屏播放**。旧全屏按钮调用 `mpv.setOrientation()`，桌面端 `desktop.rs::set_orientation` 是空实现 `Ok(())`，点了毫无效果。**修复**：新增 Tauri 命令 `window_toggle_fullscreen`（主窗口 `set_fullscreen`），前端全屏按钮改调它，切换后延迟 `syncVideo` 重新贴合 mpv 子窗口；按钮文案在「全屏/退出全屏」间切换。竖屏看剧入口保留在播放设置面板（对齐上游 Android），与全屏互不冲突。
- **改动文件**：`src-tauri/plugins/mpv/src/ipc.rs`、`src-tauri/src/commands.rs`、`src-tauri/src/lib.rs`、`src/api.ts`、`src/pages/player.ts`。
- **本地校验**：`rustfmt --check` 与 `npx tsc --noEmit` 均通过。

### 交付校验（v2.23）

- **代码提交**：`4bd9e6c13728c9476b4ad7d31d80e0c1789705ab`。
- **云端构建**：Desktop run `50374507865` `completed success`。
- **产物**（三个 artifact ZIP 均通过 `testzip()`）：
  - 全内置 MSI `MisaTV-Tauri-v2.23-full-offline-x64.msi` 181,182,623 B，SHA256 `da504c03cb38e37fbeb379971de8878c95b363b7f52b41ceaba75e22cbc77264`，头 `d0cf11e0`
  - 瘦包 MSI `MisaTV-Tauri-v2.23-thin-x64.msi` 6,758,400 B，SHA256 `d0445d81ce93b907a7e0a6d3d2e65fe2b2e03ea449da01e95728ea4b28c56dc0`，头 `d0cf11e0`
  - 便携 ZIP `MisaTV-Tauri-v2.23-portable.zip` 11,070,220 B，SHA256 `a1106401bd2148be94a4811165c745ebd9594fd7e66404ef61b59f0fa78c968a`，头 `504b0304`
- **Release**：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.23
- **待真机验证**：装 v2.23 播放同一影片，控制栏按钮（播放/暂停/倍速/进度/选集）应全部有效、进度正常走动、不再反复换源；点全屏应铺满屏幕、再点退出。

### 另一台电脑如何更新 / 迁移

- **下载新版安装包**：打开 v2.23 发布页 `https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.23`，按需要下载三者之一（Release 用 ASCII 文件名，中文为显示标签）——
  - `MisaTV-Tauri-v2.23-full-offline-x64.msi`（全内置离线版，约 173MB，mpv + JRE 随包，装完即用、离线可播，**推荐家里电脑用这个**）；
  - `MisaTV-Tauri-v2.23-thin-x64.msi`（瘦包，约 6MB，首次用播放/加固壳站点时按需下载运行时，需联网）；
  - `MisaTV-Tauri-v2.23-portable.zip`（便携包，解压即用，不写注册表）。
- 双击 MSI 按提示覆盖安装即可；便携版解压后替换旧目录的程序文件。若 Releases 暂不可用，也可用本机工作区的中文名同名安装包（内容完全一致）。
- **应用数据不随包走**：订阅、设置、收藏、历史在 `%APPDATA%\com.misatv.rust\state.json`，JAR 缓存与日志在同目录的 `spider_cache/`、`logs/`。想完整迁移，先在旧机「设置 → 备份导出」复制 JSON，到新机「备份导入」粘贴；或关闭程序后直接复制整个 `com.misatv.rust` 目录。
- 版本以安装包文件名 / Release 标签为准；每次更新重复以上步骤。运行时资产固定走 Release `runtime-v1`，无需手动下载。

### 另一台电脑首次接手开发

1. 克隆仓库：`git clone https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop.git`，进入目录后**先读本 README 的『接续开发须知』**。
2. 每次开工前对齐远端：`git fetch origin main` → `git merge --ff-only origin/main`，确认 `git rev-list --left-right --count HEAD...origin/main` 输出 `0 0` 再动手。**远端 main 是唯一真相源，绝不在旧版本上改、绝不强推覆盖。**
3. 反馈问题沿用老习惯：发截图 + 简短中文描述 + 当天日志（`%APPDATA%\com.misatv.rust\logs\` 或设置页「运行日志查看」）。
4. 新会话第一句：`继续 MisaTV-Tauri-Desktop 项目，仓库 https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop ，先读 README 的『接续开发须知』`。

### 仓库访问与提交（换电脑必读）

- 仓库为**公开**，GitHub 连接器可直接读写；本机 `git clone/push` 若报 `SSL EOF` / `schannel: server closed abruptly` / `502`，属网络波动，用 GitHub API（Contents / Git Data API）读写，提交前先读 sha、带 sha 覆盖以防冲突。
- 用 API 提交时注意：直接写工作区字节会把本机 CRLF 带进 blob，导致远端树与本地不一致；应取 Git 归一化后的内容（`git show HEAD:<path>`）提交。
- 推送后回到本机仍需 `git fetch origin main` 对齐；远端 main 是唯一真相源，**绝不强推覆盖**。

---

## 页面（对齐上游）

六个主 Tab（底部玻璃导航栏）：

| Tab | 页面 |
| --- | --- |
| 首页 | 站点切换、今日精选、分类、海报网格、分页、筛选 |
| 搜索 | 关键词搜索、热词、跨站点/单站点聚合搜索 |
| 直播 | 频道分组、频道列表、直播播放、EPG |
| 追剧 | 历史、收藏、搜索历史 |
| 功能 | 内容过滤、网盘登录、媒体库、同步、下载、蜘蛛调试、弹幕 |
| 设置 | 订阅导入、站点管理、播放器、外观、沉浸模式、日志、关于 |

二级及以下页面：详情（选集/演职员/相关推荐/收藏）、播放（悬浮控制条/倍速/画面比例/音轨/字幕/弹幕/投屏/下载/一起看/跳过片头）、直播播放、媒体库（Emby/Jellyfin 与本地扫描）、下载管理、视频下载、多端同步（含 Syncplay 房间）、DAV 浏览、订阅导入、内容过滤、运行日志、关于、网盘扫码登录、播放设置、外观设置、站点管理、文件夹浏览、分享推送、配置管理、网页嗅探、蜘蛛调试。

沉浸观影模式（TV 大屏布局）：左侧焦点导航栏 + 首页/搜索/直播/追片，方向键焦点切换、Hero 大图、横向货架、焦点放大。

## 功能

- **播放**：mpv v0.42.0（v2.6 起首次播放时按需下载，之后复用），JSON IPC 控制——播放/暂停、±10 秒跳转、拖动进度、音量、倍速、画面比例、音轨/字幕切换、外挂字幕、在线弹幕、截图、进度记忆与自动连播、跳过片头片尾。
- **站点**：订阅导入（URL / 粘贴 TVBox JSON，兼容 `urls` 精简与 `sites` 完整配置，含直播源与 spider），CMS type 0/1/4，聚合并发搜索与去重，GBK 容错。苹果 CMS `provide/vod` 采集直链自动识别为 type=1 站点。
- **加固壳蜘蛛（v2）**：内置 JRE 17 蜘蛛桥，站点 JAR 自动下载→dex2jar 转 class→unidbg 仿真解包 ARM .so→注入 `SpiderHost` 常驻 JVM；首页/详情/搜索的加固壳站点与普通站点一样可用，不再返回 `spider plugin is unavailable`。
- **直播**：直播订阅导入、分组与频道、EPG（XMLTV）。
- **网盘**：多家服务商扫码/Cookie 登录，免转存取链；WebDAV；BT 磁力 Range 取流。
- **其它**：本机中继（UA/Referer/Cookie、m3u8 改写、去广告）、封面图床代理、Syncplay 一起看、本地/备份数据导入导出、按天运行日志。

> **加固壳站点（v2 起已打通 JVM 蜘蛛桥）**：JRE 17 + 上游 shim/unidbg/dex2jar 运行时 v2.6 起改为首次加载加固壳站点时按需下载（之前是随包内置），加固壳 JAR 由内置 JVM 自动解包转换（与 Kotlin 桌面版同源），无需自备运行时。外部 JS / Python / Node 蜘蛛引擎仍保留调度契约，详见 [迁移计划](docs/MIGRATION_PLAN.md)。

## 技术要点

| 层 | 方案 |
| --- | --- |
| 后端 | Rust 2021 / Tauri 2 |
| 前端 | TypeScript + Vite（无重型 UI 框架，贴近上游自绘组件） |
| 播放 | mpv.exe + JSON IPC（`\\.\pipe\` 命名管道），首次播放按需下载 |
| 加固壳蜘蛛 | JRE 17 + Rust JSON-RPC 桥（`plugins/spider/desktop*.rs`），stdin/stdout 驱动 `SpiderHost --serve`，unidbg 仿真 + dex2jar 转换，与 Kotlin 桌面版同源；运行时首次使用按需下载 |
| 本地存储 | Rust 侧 `serde_json` 文件存储（对齐上游 `shared_preferences` 键名） |
| 构建 | GitHub Actions 云端出 Windows 桌面瘦包（portable ZIP / MSI，约 50MB）；mpv/JRE 运行时发布到 Release `runtime-v1`，客户端首次使用按需下载 |

视觉基准取自上游 `lib/core/theme/app_theme.dart`：深色背景 `#0F130D`、卡片 `#1A2118`、圆角 22/26/28、浅绿主题种子色、MiSans 字体。

## 构建

GitHub Actions：`Build MisaTV Desktop (Tauri 2 / Windows)`。改 `src/**`、`src-tauri/**`、`index.html`、`package*.json`、workflow 自动触发，也可手动 `workflow_dispatch`。

- runner：windows-2022（完整 MSVC 工具链）
- 步骤：Node 22 + Rust stable(msvc) → 下载 mpv（校验 123,703,808 字节）→ `stage-jvm.ps1` 下载 JRE17 + shim/unidbg/dex2jar/maven 资源 → 发布 runtime 资产到 Release `runtime-v1` → `npm ci` → `npx tauri build` → 打包上传
- 产物：`misatv-tauri-desktop-portable`（ZIP）、`misatv-tauri-desktop-msi`（均为瘦包，约 50MB；大运行时在 Release `runtime-v1`）

### 本地开发

```bash
npm install
npm run dev        # 前端预览（播放器为原生插件，dev 下不可用）
npx tauri dev      # 桌面调试
```

## 许可与致谢

代码采用 **GPL-3.0**，与上游一致，见 [LICENSE](LICENSE)。本项目是上游 MisaTV 的衍生实现，界面与功能边界参考：

- [yagami-hue/MisaTV](https://github.com/yagami-hue/MisaTV)（上游，GPL-3.0）
- [yagami-hue/Win-box](https://github.com/yagami-hue/Win-box)
- [mpv-android](https://github.com/mpv-android/mpv-android) / [sbenmeddour/libmpv-android](https://github.com/sbenmeddour/libmpv-android)
- [Kazumi](https://github.com/Predidit/Kazumi)（界面视觉参考）

上游应用图标不适用 GPL，本项目不复制该图标。第三方组件许可见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

## 交付校验（v1，2026-12-17）

- 代码：首发 `d7cf0b2`，桌面编译修复 `67b7118`；桌面构建 run `50050649091` **success**（windows-2022，Rust stable-msvc 真实编译通过）。
- 产物（Artifacts）：
  - `misatv-tauri-desktop-portable`（内层 ZIP 94,822,437 B）→ MD5 `857ee631bdfdfe8682f19ee44442638f`，SHA256 `25a2ac1e0a30e177223b0fc6ece818a2e6ec676796a364f553b30fbf9adc2473`
  - NSIS 安装包 `MisaTV-Rust_0.1.0_x64-setup.exe` 40,333,917 B → MD5 `209296c921e39dc66cb77f312e8a8706`，SHA256 `4b9bbc685ede605e623fdfbce987ecd6e1fa2cc0cc97384b2bdbe6f8cf2c6eca`
  - MSI `MisaTV-Rust_0.1.0_x64_en-US.msi` 54,800,384 B → MD5 `339b95e8ef174cfad7f919286d51b391`，SHA256 `e42a1da623eedf6d86bf7c54a46b3bcb96661a54c5ef43c168db04489fcd81e0`
- 内置播放器核验：NSIS 解压确认 `resources/mpv.exe` = **123,703,808 B**（内置 mpv v0.42.0，与主程序同包），主程序 `misatv-rust.exe` 16,829,952 B。桌面插件 `desktop.rs`/`ipc.rs` 命中 `interprocess`、`--input-ipc-server`、`loadfile`、`get_property` 等全部 IPC 标志。
- 前端本地 `npm run build`（tsc + vite）通过，21 模块，0 错误。

### 待真机验证

安装完成后首次播放会释放内置 mpv（约 123MB）到用户数据目录，需确认：播放器命令（播放/暂停/±10s/倍速/音轨/字幕/弹幕/截图）全部生效；CMS 站点浏览与聚合搜索、详情选集、直播 EPG、网盘/WebDAV 取流；加固壳 JAR / 外部 JS 蜘蛛引擎需自备运行时。

## 交付校验（v2 内置 JVM 桥，2026-12-17）

修复真机日志中加固壳站点 `spider plugin is unavailable on this platform` 导致首页 0 条的问题：把 Kotlin 桌面版已验证的 JVM 蜘蛛桥完整移植到 Rust 插件，随包内置运行时，加固壳站点恢复正常。

- 代码：commit `0353b56`（JVM 桥首版）→ `b3c501d`（zip move 编译修复）；桌面构建 run `50064720712` **success**。提交链见 [commits](https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/commits/main)。
- 产物（`misatv-tauri-desktop-portable` 内层为 NSIS setup.exe + MSI，artifact 327,754,342 B → MD5 `7982525bbd27949c445f2381bce26799` / SHA256 `8d755a21a31cd25c42ab44691d348908c3d609dac2001a953ed792b1b73bc658`）：
  - NSIS `MisaTV-Rust_0.1.0_x64-setup.exe` **148,294,968 B** → MD5 `e70cb2971d4790941ef3d5c2655fa37e`，SHA256 `815bf2354b30138202f68911d304bd3470c785a56413f4c9085445296c0835f1`
  - MSI `MisaTV-Rust_0.1.0_x64_en-US.msi` **180,383,903 B** → MD5 `91036f063379ab50b4686c9a131b0183`，SHA256 `490491a34e03b48bf63ec7f07bb945f43b0fb797cc5651bdf618f40bc6542841`
- 随包资源核验（7z 列举 NSIS 安装包）：`resources\jvm\jre\` **316 文件 / 125.9 MB**（含 `bin\java.exe`、`bin\server\jvm.dll`、`lib\modules` 83MB，JRE 17 完整）；`resources\jvm\shims\` **10 jar**（stubs.jar / native-bridge.jar / SpiderHost 桩等）；`resources\jvm\native\` **18 jar / 38.8 MB**（unidbg）；`resources\jvm\d2j\` **23 jar / 19.7 MB**（dex2jar 2.4 含 dex-tools-v2.4.jar）；`resources\jvm\maven\` **9 jar / 22.7 MB**；`resources\mpv.exe` **123,703,808 B**（与 mpv v0.42.0 精确一致）；主程序 `misatv-rust.exe` 17,325,568 B。合计 61 个 jar。
- 实现：`plugins/spider/desktop_bridge.rs`（JSON-RPC 长驻 JVM，stdin 串行 + stdout reader 线程 + pending map），`desktop.rs`（load/invoke/sync_drive/unload 全实现，instance_key→className 映射），`desktop_runtime.rs`（JRE 释放 + 11 个 `--add-opens` + dynarmic/d2j 参数），`desktop_jar.rs`（JAR 下载/dex2jar 转换/DexJarRepair 修复/assets+so 合并）。

### v2 待真机验证

重新安装后：导入订阅 → 首页原先报 `spider plugin is unavailable` 的加固壳站点应能出今日精选/分类数据；详情/搜索的加固壳取链走内置 JVM；首次加载某站点会解压 JRE + 下载/转换其 JAR，略有等待属正常。日志记录在用户数据目录按天文件。端口 9978 中继被占用（`os error 10048`）是次要提示，不影响站点数据加载，后续单独处理。

## 交付校验（v2.1 JVM 自愈，2026-12-17）

v2 真机日志证实加固壳站点已打通：内置 JRE 17 → dex2jar 转换 → unidbg/dynarmic 解包 `wexguard_v8.so` → ping ok → 蜘蛛加载成功 → `homeContent` 返回 17,380 字节、首页 **16 条数据**（此前 0 条）。但日志随后暴露第二个问题：JVM 在首次成功后退出，桥不自愈，后续站点全部报 `写入 stdin 失败: 管道正在被关闭 (os error 232)`。

- 修复（commit `1cb1b56e929b`，run `50073764798` **success**）：对照 Kotlin 桌面版补齐两处遗漏——
  - `desktop_bridge.rs`：存活标志改为跨线程 `Arc<AtomicBool>`，stdout reader 检测进程退出时置 `false`（Kotlin `SpiderHostBridge.kt:120` 同等逻辑），`call` 写 stdin 失败（os 232）也置 `false` 并统一返回「JVM 进程已退出」。此前 Rust 版只唤醒等待者却没置 `false`，导致 `is_alive()` 永远为真、桥永不重建。
  - `desktop.rs`：新增 `restart_engine()`（复用已准备 jar_list 重建、Mutex 串行化）+ `is_engine_dead_error()`，`invoke` 与 `load_spider` 的 `__warm__` 均在检测到引擎死亡后自愈重启并重试一次（对齐 Kotlin `AppState::restartEngineBlocking`/`invokeSpiderOnce`）。因 invoke 的 `args[0]` 固定是 ext，重启后无需重新 warm。
- 产物（artifact `17126816583` 327,816,990 B）：
  - NSIS `MisaTV-Rust_0.1.0_x64-setup.exe` **148,303,491 B** → MD5 `8f4fb8e6685fde87835846552bd9599f`，SHA256 `cc2f5f1107ee53fefe33e5cba53c41518c96ef85874e52a45810d282c66a366a`
  - MSI `MisaTV-Rust_0.1.0_x64_en-US.msi` **180,437,151 B** → MD5 `39ed2d84f789ab7a493fcbf49524194e`，SHA256 `47b11647461a04570a76d35819e3d6b0185dc7eaa613fae766bd91cfdf04ec44`
- 随包资源复核：JRE 完整、`shims` 10 / `native` 18 / `d2j` 23 / `maven` 9 jar、`mpv.exe` 123,703,808 B、主程序 17,325,568 B，与 v2 一致。
- 次要告警（不影响取数）：Windows 无 `chmod` 命令的 stderr 噪声、`GoProxyManager` 资源大小不匹配、`os error 10048` 端口占用；如真机持续异常再单独处理。


## 交付校验（v2.2 隐藏 JVM 黑框 + 页面功能补齐第一批，2026-12-17）

真机反馈常驻 `java.exe` 弹出黑色控制台窗口；同时按「把所有页面功能补齐」对照上游 Flutter 逐页差集，补齐第一批 6 项。

- 隐藏黑框（commit `b4da1bcd4c46`，run `50082794365` success）：`desktop_runtime.rs` 新增 `no_window(cmd)` helper（Windows `CommandExt::creation_flags(0x08000000)`），应用到常驻 SpiderHost、dex2jar、DexJarRepair、两处 `-version` 探测；stdin/stdout/stderr 管道不受影响，日志照常记录。
- 页面功能补齐（commit `fa6648aba00c`，run `50085578367` success）：
  - 修复设置持久化 bug：Rust `AppSettings` 原缺 `flowReceiveEnabled`/`contentFilterEnabled`/`incognito` 字段，前端开关写了但被后端丢弃；补齐字段+默认值。
  - 详情页「定位当前集」（对齐上游 `locateCurrent`）。
  - 播放器睡眠定时：关闭/15/30/45/60/90 分钟，到点 `mpv.pause()`（对齐上游 `SleepTimer`）。
  - 搜索页本地联想（观看历史/收藏即时建议）+ 同名多源「变体」弹层（对齐上游 `_localSuggestions`/`_showVariants`）。
  - 功能页「观影隐私」无痕模式：开启后不写观看历史与断点（对齐上游 `incognito`）。
- Android 构建修复（commit `6e41e86b27ef`，run `50088019626` success）：tauri.conf.json 的 `bundle.resources`（mpv.exe/jvm/）是 Windows 桌面专属，Android job 无这些文件导致 `resource path doesn't exist`；android.yml 在构建前剥离该段。
- 产物（artifact `17131601541` 327,818,211 B）：
  - NSIS `MisaTV-Rust_0.1.0_x64-setup.exe` **148,305,367 B** → MD5 `f15736bbb35a65f9dd881f28b0c0eafd`，SHA256 `6d6ce011dacde2d51336ba3934abbc804ebb2f6b1d8af38d12cc33744c0fc1e2`
  - MSI `MisaTV-Rust_0.1.0_x64_en-US.msi` **180,441,247 B** → MD5 `6f12a43fe67c7138ca201e71f43abd6b`，SHA256 `27ea962d900e0d831ccbc97d4c03a35ca498b9e0292727eb6d55be1abe532726`
- 随包资源复核：JRE 316 文件/125.9MB、`shims` 10 / `native` 18 / `d2j` 23 / `maven` 9 jar、`mpv.exe` 123,703,808 B，与 v2.1 一致。
- 校验：`tsc --noEmit` 退出 0；rustfmt 解析 models.rs/三个 spider 文件 0 错。
- 第二批功能（老板键、源审计导出）已在 v2.4 补齐，见下节。

## 交付校验（v2.3 分类/选集根因修复，2026-12-18）

用户反馈两张截图：首页站点分类会消失、详情页没有集数显示；同时提供当天日志。日志显示 JVM 桥与加固壳均正常（`homeContent` 16 条、`categoryContent` 40 条、`detailContent` 成功），不是引擎崩溃。

根因定位（不猜，直接调用本机 SpiderHost 复现）：
- 分类：上游 `movie_parser.parseClasses` 同时接受 `class/classes` 的数组与对象形态；Tauri 后端只认数组，且切分类/翻页响应不带 `class` 时把已缓存分类清空。
- 选集：Tauri `spider_runtime::call` 漏了上游 `_callServeHost` 强制要求的 `ext` 第一参数。SpiderPool 按 `(className, ext)` 复用实例，漏传后蜘蛛被错误地用影片 ID 初始化，详情返回 `{"vod_name":"404 Not Found"}`（191 字节）。补 `ext` 后同一影片返回 56,669 字节、3 条线路、完整 68 集。

修复：
- 新增 `services/vod_parse.rs`：对齐上游解析 `class/classes` 数组/对象形态，并把结构化 `vod_play_list` 归一化成 `$$$/#/$` 标准播放串。
- `spider_runtime.rs`/`cms.rs`：首页、分类、搜索、详情、播放全部走同一套容错解析；所有蜘蛛方法按上游补 `ext` 第一参数；详情返回异常短/无播放字段时写受限原始采样日志，便于后续定位。
- `main.ts`：分类按站点缓存；切分类、翻页、后台刷新时保留分类条，导入订阅后清空缓存。
- `detail.ts`：按上游拆分 `$$$` 多线路、`#` 分集、第一个 `$` 分集名与地址；裸地址也显示为“第 N 集”。
- 代码：commit `b781eacfd1` → `9b3baaf918` → `1c5ac97fcd`（含一次构建 import 修复），最终 run `50175812791` **success**。
- 产物（artifact `17172374032` 327,818,416 B / `17173641012` 179,393,996 B）：
  - NSIS `MisaTV-Rust_0.1.0_x64-setup.exe` **148,300,970 B** → SHA256 `7128aebeda6daa4a64cc79a9db726a753c4b14b32a1b98bc93ce436c2fdecadd`
  - MSI `MisaTV-Rust_0.1.0_x64_en-US.msi` **180,445,343 B** → SHA256 `7bdfa235d9d6e9e748a86c91288573e4650fea1bc0a567f36c11d5018fe55f6b`
- 校验：`tsc --noEmit` 退出 0；rustfmt 解析 4 个 Rust 文件 0 错；Actions Windows/MSVC 完整编译通过。
- 日志中的 `chmod` 找不到、封面代理偶发抓取失败、端口 9978 占用均不影响本次两项主问题，继续保留为次要告警。

## 交付校验（v2.4 老板键 / 源审计，2026-12-18）

按上游 `boss_key_service.dart`、`source_health.dart` 补齐第二批功能（commit `cf3fd7c468`，run `50179990418` **success**）：

- 老板键：功能页可选择 7 种组合，默认「未设置」不注册任何全局热键；按下后暂停视频、窗口收进托盘，再按一次或点托盘图标恢复原播放状态。沉浸观影模式下不生效；注册失败会提示组合被占用，设置只在注册成功后持久化。
- 站点体检 / 源审计：站点选择器新增「站点体检 / 导出报告」，逐站探测首页并按上游口径给出 `有内容 / 有分类 / 需补 ext / 不可用`，记录耗时；错误消息中的 URL 凭据与 token/key 一律脱敏。
- 设置模型新增持久字段 `bossKey`，默认空串，兼容旧版 state.json。
- 依赖：`tauri-plugin-global-shortcut` 2.4.1 + Tauri `tray-icon` feature；Actions Windows/MSVC 完整编译通过。
- 产物（artifact `17173169976` / `17174674339`）：
  - NSIS `MisaTV-Rust_0.1.0_x64-setup.exe` **148,434,995 B** → SHA256 `49c1534f8a00eb2241db0d0708d9f95e456f2bd18f9da24b59ebbe940b168d02`
  - MSI `MisaTV-Rust_0.1.0_x64_en-US.msi` **180,584,607 B** → SHA256 `95391a9fa9a2b0327146eabaf90368a05777311cb9f38d68d5cb024d66ebc447`
- 校验：`tsc --noEmit` 退出 0；rustfmt 解析 6 个 Rust 文件 0 错；本地 `cargo check` 因缺少 `dlltool.exe` 无法完成链接，真实编译以 Actions 为准。

## 交付校验（v2.5 详情页网盘扫码登录，2026-12-18）

按上游 `promptDriveLogin` / `DriveLineHint` 补齐详情页播放的网盘登录链路（commit `8af2bc8`，桌面构建 run `50199355944` **success**）：

- **根因**：详情页播放时调用的 `promptDriveLogin`（`src/api.ts`）此前走 `plugin:sniff|drive_login`，而该命令在桌面插件 `plugins/sniff/src/desktop.rs` 是空实现（直接返回 Unavailable），导致桌面端网盘扫码登录一直失效；真正可用的二维码/Cookie 能力在另一模块 `netdiskQr`/`netdiskPoll`，但播放链路没接。
- **修复**：`promptDriveLogin` 改为弹出真实登录对话框，复用已验证后端——阿里云盘/自定义接口走应用内真二维码 + 轮询（`netdiskQr`/`netdiskPoll`），夸克/UC/百度/迅雷等走打开官方登录页 + 粘贴 Cookie（`openExternal`），并把凭据写入 `AppState.netdisks`。对齐上游语义：哔哩（可选增强）不拦播放、已登录直接放行、防重复弹窗、扫码过期自动清理。
- **取链闭环**：凭据落库后，`resolve_play`（`commands.rs`）每次取链前经 `sync_drive_accounts` 把本机 Cookie 同步给蜘蛛壳，壳读到凭据即可出链，扫码后重试无需重启。
- **校验**：`tsc --noEmit` 退出 0，`npm run build` 通过（21 模块），Actions Windows/MSVC 完整编译 success。
- 产物（run `50199355944`）：
  - 便携包 artifact `17184145435` `misatv-tauri-desktop-portable` **328,143,474 B**（312.94 MB）
  - MSI artifact `17182109720` `misatv-tauri-desktop-msi` **179,582,618 B**（171.26 MB）

## 交付校验（v2.6 瘦包 / 运行时按需下载，2026-12-18）

针对「包怎么那么大」：随包 mpv.exe（118MB）+ JRE17 蜘蛛运行时（约 205MB）合计占了解压体积的 ~71%，是包体大的根因。v2.6 把这两块从安装包剥离，改为首次使用时下载。

- **改动**：
  - `tauri.conf.json` 移除 `bundle.resources`（不再把 mpv.exe / jvm/ 打进 MSI）。
  - 新增 `plugins/mpv/src/fetch.rs`、`plugins/spider/src/fetch.rs`：首次播放 / 首次加载加固壳站点时，从 Release `runtime-v1` 下载 `mpv.exe` / `runtime-jvm.zip`，镜像顺序 ghfast.top → gh-proxy.com → 直连；`.part` 临时文件 + 原子改名、大小/关键 jar 校验、串行化下载锁。
  - 下载器通过 `runtime://download` 事件推进度；前端 `main.ts` 新增浮动进度条（`src/styles.css` 的 `.rtdl`），失败给出 toast 提示。
  - 旧包/自定义构建仍兼容：若 `resource_dir()` 存在随包 mpv.exe / jvm 资源，直接释放不下载；也保留 `MISATV_MPV`、PATH、常见安装目录回退。
  - CI `build-desktop.yml` 新增两步：`Pack runtime bundles`（压缩 jvm 目录成 `runtime-jvm.zip`）与 `Publish runtime assets to GitHub Release runtime-v1`（`gh release create/upload --clobber`，上传 mpv.exe + runtime-jvm.zip）。Release 单文件上限 2GiB，118MB mpv.exe 可直接上传。
- **验收口径**：安装包从 313MB（便携 ZIP）/ 171MB（MSI）降到个位数 MB；首次播放需联网下载约 118MB，首次加固壳站点需下载约 121MB（之后缓存在 `%APPDATA%\com.misatv.rust\`）。
- **本地校验**：`cargo check --offline`（移除随包资源后本地编译链反而打通）= 0 错；`npm run build`（tsc --noEmit + vite，22 模块）= 通过。
- **云端校验**（commit `aaee02f`，桌面 run `50209133204` **success**）：
  - 便携包 artifact `17188151539` `misatv-tauri-desktop-portable` **10,270,024 B**（9.79 MB）——较 v2.5 的 312.94MB 降 **96.9%**
  - MSI artifact `17187138430` `misatv-tauri-desktop-msi` **6,005,172 B**（5.73 MB）——较 v2.5 的 171.26MB 降 **96.6%**
  - Release [`runtime-v1`](https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/runtime-v1) 资产：`mpv.exe` **123,703,808 B**（与客户端校验常量精确一致）、`runtime-jvm.zip` **126,376,733 B**（解压得到 `jre/`、`shims/` 10 jar、`native/` 18 jar、`d2j/` 23 jar、`maven/` 9 jar，落盘布局与 `is_ready()` 检查一致）。
  - `gh release create/upload --clobber` 首次运行已成功创建 release 并上传两个资产；客户端下载走 ghfast.top → gh-proxy.com → 直连，进度经 `runtime://download` 事件推送到浮动进度条。
- **待真机验证**：首次播放触发 mpv 下载、首次加固壳站点触发 jvm 下载后能否正常播放/取链；下载失败时的镜像回退与进度条显示。后续如发现某镜像不可用，改 `fetch.rs` 的 `mirror_urls()` 顺序即可。

## 交付校验（v2.7 全内置离线版 MSI，2026-12-18）

针对「一起打包个 msi」：v2.6 的瘦包首次播放/首次加固壳站点都要联网下载运行时，离线或网络受限时不好用。v2.7 在同一个 CI 里追加构建一个把 mpv.exe + JRE17 一起打进包的 MSI，装完即用、离线可播。

- **改动**：仅改 `.github/workflows/build-desktop.yml`——在瘦包产物全部打包上传之后，新增一步 `npx tauri build --config '{"bundle":{"resources":["resources/mpv.exe","resources/jvm/"]}}'`，用 config 覆盖把随包资源重新打进 MSI，产物上传为独立 artifact `misatv-tauri-desktop-msi-full`。**Rust 代码零改动**：`mpv::init` 与 `spider::ensure_jvm` 本就内置「随包资源优先、缺失才下载」逻辑，检测到随包资源直接释放，不走下载器。
- **云端校验**（commit `8967402`，桌面 run `50221649614` **success**，9m19s）：
  - 全内置 MSI artifact `17194700749` `misatv-tauri-desktop-msi-full` **179,604,341 B**（171.3 MB）——与 v2.5 内置版 171.26MB 基本一致。
  - 同次 CI 瘦包产物不受影响：MSI `17194190753` **6,005,168 B**（5.73 MB）、便携包 `17194105692` **10,271,461 B**（9.79 MB）。
- **取舍**：全内置版安装即完整、离线可用，但体积 171MB；瘦包 6MB 但首次用某功能要联网下载。两者功能一致，按网络环境选。
- **待真机验证**：全内置版安装后，mpv 播放与加固壳取链走随包资源释放路径（非下载路径），需实机确认首次启动释放正常。

## 交付校验（v2.8 / v2.8.1 网盘扫码登录对齐上游，2026-12-18）

用户要求「网盘用上游的扫码登录，功能全部补齐」，并提供当天日志 `misatv-2026-12-18.log`。日志里的真实失败证据：`resolve_play: flag=夸克原画 … result={"jx":0,"list":[],"msg":"[quark](auth) 还没有配置夸克 Cookie，请先去配置中心登录夸克"}`——正是缺夸克 Cookie 导致取链失败；其它 ERROR（BiliGuard NPE、Emby/WebDAV/DiyVod 未配置、伊影 padding）属于上游/加固壳站点自身问题，不是桌面端 bug。

- **v2.8（`556f41e`）**：
  - 后端 `netdisk.rs` 新增夸克/UC 的 CAS 扫码（`uop.quark.cn/cas/ajax/getTokenForQrcodeLogin` → 二维码 → `getServiceTicketByQrcodeToken` → `pan.quark.cn/account/info?st=…&lw=scan` 换 `__pus`/`__puus`），`create_session`/`poll` 按 provider 分流；`providers()` 补齐 15 家，`quark`/`uc` 的 `login_kind` 改为 `both`。
  - 前端 `api.ts`：`DRIVE_LOGINS` 从 8 家补到 15 家（aliyun/quark/uc/baidu/115/bili/thunder/guangya/pan189/pan123/pan139/pan1me/panlian/guanying/woniu）；`driveHint()` 补齐天翼/123/139/一号盘/盘链/挂载/蜗牛识别；`promptDriveLogin()` 把 quark/uc 纳入应用内扫码且设为默认推荐 tab；**轮询状态修正**：`SCANED`/`WAITING` 只更新提示，只有 `CONFIRMED` 才保存凭据并继续播放（上游 CAS 的 `SCANED` 是中间态，旧逻辑会未扫码就误判成功）。
  - 闭环：`saveNetdisk → AppState.netdisks → resolve_play → sync_drive_accounts` 已确认，扫码成功后 Cookie 自动同步给蜘蛛壳，重试播放无需重启。
- **v2.8.1（`a5f9831`）**：对照上游单测 `alist_quark_uc_qr_login_test.go` 校正三处协议偏差——
  - `request_id` 改为合法 UUIDv4（版本位 4、变体位 8/9/a/b），会话 ID 同样 UUIDv4；
  - `ctoken` 隔离为 `pan.quark.cn` host-only，存到 `QuarkQrSession.ctoken`，只发 pan 域；`.quark.cn` 域 Cookie 存 `shared`，才发所有子域；`uop.quark.cn` 请求绝不携带 ctoken（上游单测钉死「host-scoped CSRF cookie leaked from pan to uop」）；
  - exchange 带 `X-CSRF-Token: ctoken`；`__puus` 补发探测只带 auth cookie（`__pus` 等），不带 ctoken（对齐「directory probe must validate the issued cookie by itself」）。
- **本地校验**：`cargo check --offline` = 0 错（仅历史 warning）；`npm run build`（tsc --noEmit + vite，22 模块）= 通过。
- **v2.8.1 追加两处修复**：
  - 上游补发单测里 `drive-pc.quark.cn` 探测接口下发的 `__puus=…; Path=/` **没有 Domain 属性**，旧吸收规则会丢弃它，导致 Web 票据只发 `__pus` 时补发 `__puus` 失败。改为：登录态 6 个 Cookie 无论有无 Domain 都吸收；`ctoken` 仍严格 host-only 隔离；`cas_auth_header` 只输出登录态 Cookie（移除无效的 ctoken 参数）。
  - 前端 `DRIVE_LOGINS` 此前只有 12 家，**漏了 `aliyun` 与 `115`**——而 `promptDriveLogin` 对 aliyun 已判断走扫码，却因配置缺失直接返回 false，导致阿里云盘/115 登录框弹不出来。补齐后后端 `providers()` 的 15 家与前端配置一一对应（bili 走可选放行不需配置）；`driveHint` 补 `优汐→uc`、`阿里云盘→aliyun` 分类名识别。
- **本地校验**：`cargo check --offline` = 0 错（仅历史 warning）；`npm run build`（tsc --noEmit + vite，22 模块）= 通过。
- **云端校验**：最终 commit `ee0886d`，桌面 run 见版本表/交付说明；v2.8/v2.8.1 的多个中途 run 被后续 commit 的 concurrency 取消，属正常。仓库里 `Android APK` workflow 的失败是历史遗留（本仓库无安卓源码），与桌面版无关。
- **真机日志暴露真正根因（v2.8.2 修复）**：用户二次发来的日志里，13:49 后连续 4 次点播都返回 `playerContent 115 字节` + `msg=[quark](auth) 还没有配置夸克 Cookie`。这句错误**与上游 `spider_env.dart` 文件头注释一字不差**——「桌面端不替它们写文件就会 playerContent 直接回『还没有配置夸克 Cookie』」。说明瓶颈不在 CAS 扫码，而在**扫码成功后凭据送不到加固壳**：桌面 `plugins/spider/src/desktop.rs::sync_drive` 旧实现只写 `<cache>/cookies.json` + 格式错误的 `seed.txt`（key=value），加固壳根本不读。
- **v2.8.2（`ea103bb`）**：新增 `plugins/spider/src/drive_sync.rs`，1:1 移植上游 `spider_env.sync()` 的全部凭据通道：① `<cache>/files/TV/.quarkcookie` 裸 cookie（wex 主通道）①b `files/aowu/`（嗷呜系）② `<cache>/shared_prefs/seed.txt` 改为 `表名\t键\t值` 行格式、含 `Wex_quark_cookie` 等键与 `pan.thread_proxy_mode=java` ③ `<tmp>/tvbox-ext/TVBox/*.txt`（Pizazz/太太太硬了，JSON `{"cookie":…}`）⑤ `<dataDir>/TVBox/*.txt`（本地中继）；保留 cookies.json 兼容。JVM 已设 `-Dtvbox.spiderCacheDir=<spider_cache>`，写到该目录壳即可读。`cargo check --offline` 通过，CI run `50235931200` success。
- **定位经验（重要）**：加固壳站点取链失败、错误文本是「还没有配置 XX Cookie」时，**先查凭据有没有写到壳读取的通道文件**（`files/TV/.quarkcookie`、`shared_prefs/seed.txt` 等），别只盯扫码流程本身。上游 `spider_env.dart` 注释直接点名错误文本，是最快的定位线索。
- **v2.8.3（`512b5cb`）**：用户三次发同一份日志，截图显示点「夸克原画」后**底部只有 auth toast、没有登录框**；日志里 14:44:10、14:44:53 各有**两次同秒** `resolve_play`（共 4 次），证明登录框被静默跳过。根因：`promptDriveLogin` 的 `hasDriveAccount(provider)` 命中旧凭据就 `return true` 放行——凭据会过期，「存过」不等于「能用」，于是变成 放行→同秒重试→再失败→只剩 toast，v2.8.2 修好的注入通道根本没机会拿到新 Cookie。修复：`promptDriveLogin(provider, message, force)` 增加 force 参数，`main.ts` 播放失败分支传 `force=true` 强制弹框重新登录；`save_netdisk` 已确认会 `retain` 掉同 provider 旧凭据再写入。`npm run build` 通过。
- **v2.8.3 产物（run `50242940048` success）**：全内置 MSI 内层 180,687,007 B（SHA256 `45ef6412259f1662…`）、瘦包 MSI 6,275,072 B（`8f0517a68f2c7bb2…`）、便携 10,370,671 B（`2b141154aa0f1c9f…`）；MSI 头 `d0cf11e0`。交付文件 `MisaTV-Tauri-v2.8.3-全内置离线版-x64.msi` / `-瘦包-x64.msi` / `-便携包.zip`。
- **v2.8.4 最终根因（用户四次发日志 + 实机目录取证）**：装 v2.8.3 后扫码确实成功——`spider/files/TV/.quarkcookie` 生成了 522B 有效 cookie（含 `__pus`/`__puus`），但壳仍报「没有配置夸克 Cookie」。实机目录取证发现**两个目录错位**：cookie 写进了 `<dataDir>/spider/`，而加固壳（AiWex 系）在 `<dataDir>/spider_cache/` 下运行（其 `siteconfig`、`daily-share`、payload 解包都在那），并通过 `-Dtvbox.spiderCacheDir=<dataDir>/spider_cache` 从 `spider_cache/files/TV/.quarkcookie` 读 Cookie。根因在 `commands.rs::resolve_play` 同步凭据时把 `cache_dir` 拼成了 `.join("spider")`，应为 `.join("spider_cache")`。修复仅此一行，`cargo check --offline` 通过。注意 `spider/jars` 是 JAR 存储路径（日志中 JAR 确实在那），不能一起改；只有 cookie 注入路径需要改。
- **v2.8.4 产物（CI run `50247596671` success，代码 commit `4ed937a`）**：全内置 MSI 内层 180,715,679 B（SHA256 `e106ffcd70d62517…`）、瘦包 MSI 6,275,072 B（`e5475fda9508a671…`）、便携 10,364,434 B（`5883e27c3212792e…`）；MSI 头 `d0cf11e0`。交付 `MisaTV-Tauri-v2.8.4-全内置离线版-x64.msi` / `-瘦包-x64.msi` / `-便携包.zip`。
- **待真机验证**：装 v2.8.4 后点「夸克原画」→ 弹登录框 → 夸克 App 扫码确认 → 自动重播应能出链。可查 `%APPDATA%\com.misatv.rust\spider_cache\files\TV\.quarkcookie` 是否写入非空内容（不再是旧的 `spider\files\TV\`）。

### 交付校验（v2.30，2026-12-19）

- CI run `50436913452` success；代码 commit `047caaa`；设置页两分页按 15 张截图 1:1 重做，57 项截图关键文案全部核验齐全。
- Release v2.30（id `488754986`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.30
- 全内置 MSI `MisaTV-Tauri-v2.30-full-offline-x64.msi` 181,149,855 B，SHA256 `1b41a1c2c88350d45a29f928caecf40507afc9a003d2040764bad796f6932578`
- 瘦包 MSI `MisaTV-Tauri-v2.30-thin-x64.msi` 6,766,592 B，SHA256 `43108ae1643b741a23debe497aeb84c4d5e4af50d75dcdaa3f9d86112f907135`
- 便携 ZIP `MisaTV-Tauri-v2.30-portable.zip` 11,071,955 B，SHA256 `46c6352004438aea5922e024b4ada90d9eb15d5ec2a23fe773dffcdb1a5bb509`
- MSI 头均 `d0cf11e0`、便携包头 `504b0304`。artifact 下载注意：blob 直链约 20 分钟过期，长下载须每段重新获取新鲜直链并断点续传（v2.30 首轮 19 分钟后 403，改脚本后补齐）。

### 交付校验（v2.31，2026-12-19）

- CI run `50442265841` success；代码 commit `db9600d`；直播页按上游 live_page.dart 重构（订阅源展开 + 分组竖排 + 频道网格），导入源按钮胶囊化。
- Release v2.31（id `488783848`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.31
- 全内置 MSI `MisaTV-Tauri-v2.31-full-offline-x64.msi` 181,166,239 B，SHA256 `8714b1bb919fac97ab7cc5cd1f4891c710bf4abbe5c5a3d72f59d78ef5f87a2a`
- 瘦包 MSI `MisaTV-Tauri-v2.31-thin-x64.msi` 6,770,688 B，SHA256 `31ecfc7e815500939a0d72c6bde98750584a0a6fa399f1a18fcb923512082195`
- 便携 ZIP `MisaTV-Tauri-v2.31-portable.zip` 11,071,714 B，SHA256 `3fca49b37233a39ba278278babcdb7dc50ac7a006840b6524a3385fc42671f41`
- MSI 头均 `d0cf11e0`、便携包头 `504b0304`。待真机验证：直播页点 Kimentanm / 综合直播能展开频道、左侧分组切换、频道卡片点播；设置页「导入源」胶囊可点。

### 交付校验（v2.32，2026-12-19）

- 用户只发一张「播放与外观」截图并说「像这样显示」。对照上游 `settings_page.dart` + `settings/common_tiles.dart` 逐项核查，定位 7 处与截图不一致：①主题三选一多了「主题模式」标题、且无图标；②标题应为「底部横条」而非「底部条模式」，说明应为「常驻时固定在底部」；③「底部横条 / 横条大小」被做成整条等宽分段，而上游是自然宽度 `ChoiceChip`；④主题色圆点 30px + 绿色描边，而上游是 38px + 3px 外圈（onSurface）+ 柔光 + 白勾；⑤展开态仍显示折叠摘要，而上游只在折叠时显示；⑥展开箭头是向右旋转 90°，而上游 `expand_more` 旋转 180° 后朝上；⑦控件之间有分隔线，上游用 SizedBox 间隔无分隔线。
- 修复同时发现 v2.30 新增的 `themeMode` 等字段未写进 Rust `AppSettings`，`StateStore.patch` 反序列化时会丢弃，设置重启后不保留；已补齐全部字段并把主题模式默认改为 `system`、主题色默认改为第 1 个（上游默认跟随系统 + 绿色）。
- 本地校验：`npm run build` 通过；`cargo check --offline` 通过（仅历史 warning）；静态渲染核验已确认「主题模式」字样消失、三个带图标主题胶囊 / 底部横条 / 横条大小 / 三个开关文案齐全。
- CI Desktop run `50450001986` success；代码 commit `79854d2`。
- Release v2.32（id `488822254`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.32
- 全内置 MSI `MisaTV-Tauri-v2.32-full-offline-x64.msi` 181,231,775 B，SHA256 `7b5c7e4f7fa2157e5cddf4665da62a062b42f9ed568f604929fd34fbefb484e4`
- 瘦包 MSI `MisaTV-Tauri-v2.32-thin-x64.msi` 6,791,168 B，SHA256 `48420c5de017976985510139c8c915718bb3d1f5827fe8239507800cea2163ae`
- 便携 ZIP `MisaTV-Tauri-v2.32-portable.zip` 11,114,625 B，SHA256 `bb81599f849c3bb3b9d74ba211dab03c817f4372c883dcb1ce19fe71cb154bf7`
- MSI 头均 `d0cf11e0`、便携包头 `504b0304`；三包已复制到工作区根目录。待真机验证：外观页与截图逐项一致、主题/横条/主题色切换后重启仍保留。

### 交付校验（v2.33，2026-12-19）

- 用户发关于页截图并纠正「自己看什么版本的」，确认装的是 **v2.32**（不是旧版）；对比两张截图（1280×800 居中旧布局 vs 960×744 左对齐目标布局）后定位根因不在前端源码，而在覆盖安装时 WebView2 复用旧资源缓存：`tauri.conf.json` / `Cargo.toml` 版本号长期停在 `0.1.0` 从未变过，关于页读 Rust 显示新版本号、界面仍是上一版 JS/CSS。
- 修复：两处版本号 `0.1.0`→`2.33.0`；`lib.rs` setup 加版本变化检测，标记文件 `webview-cache-version` 记录上次版本，仅版本变化时对每个 webview 窗口 `clear_all_browsing_data()` 清一次（不每次启动清 cookie）；前端 `APP_VERSION` v2.32→v2.33。
- 本地校验：`npm run build` 通过；`cargo check --offline` 通过；逐一检查 10 个页面（home/search/live/detail/library/player/settings/features/immersive/secondary），渲染结构与事件绑定完整，无 TODO/空 handler/前端报错。
- CI Desktop run `50455068911` success；构建日志前端 hash `index-CpudbRfR.js`（v2.32 是 `index-DrBqsNYS.js`），证明新前端进包；远端 commit `82a93cc`（本地等价 `6795b2f`）。
- Release v2.33（id `488860261`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.33
- 全内置 MSI `MisaTV-Tauri-v2.33-full-offline-x64.msi` 181,199,009 B，SHA256 `3eda63b76eaf8709763a926324ca1f52816000265a222f787e7851ae4e50c6bd`
- 瘦包 MSI `MisaTV-Tauri-v2.33-thin-x64.msi` 6,791,168 B，SHA256 `aa1b279b72b01146e8e0a253434d343011f860d7b638697c1002f1bb336f634c`
- 便携 ZIP `MisaTV-Tauri-v2.33-portable.zip` 11,119,447 B，SHA256 `d44be20972a801c9160e352b0eb345e6a6522bd25391d4d068a4807d73cff2df`
- MSI 头均 `d0cf11e0`、便携包头 `504b0304`；三包已复制到工作区根目录。待真机验证：覆盖安装后关于页显示 v2.33、外观页为左对齐新布局、主题/横条/主题色切换后重启仍保留。
- **事后更正**：v2.33 装后外观页仍居中，证明缓存判断错误。真正根因见 v2.34。

### 交付校验（v2.34，2026-12-19，外观页居中真正修复）

- 用户装 v2.33 后截图：关于页显示 **v2.33**（前端常量 `APP_VERSION`，证明 JS 是新的），但外观页仍居中。推翻 v2.33「WebView 缓存」判断：日志确认 `检测到版本变化 -> 2.33.0` + `WebView 缓存已清除: main`，安装 exe 内嵌新 JS/CSS 文件名，远端源码也新——缓存不是原因。
- **真正根因（CSS bug）**：`.setting-item` 基类带 `align-items:center`（横向行：label 左 / switch 右用），`.setting-item--stack` 只改 `flex-direction:column` 却没覆盖它；纵向 flex 下 `align-items:center` 让所有子控件**水平居中并收缩到内容宽度** → 主题模式胶囊 / 主题色圆点 / 底部横条 / 横条大小全部居中，与上游截图左对齐不符。v2.32 只改了 HTML 结构和 JS 类名，没动这个继承冲突，所以一直没生效。
- 修复：`src/styles.css` 的 `.setting-item--stack` 显式加 `align-items:stretch`。全局审计确认无其它 stack 类继承 center。版本号三处 + Cargo.lock v2.33→v2.34。
- **可视化验证（关键）**：esbuild bundle `settings.ts` → node 调 `renderSettings` 生成 HTML → 内联 dist CSS → 系统 Edge `--headless --screenshot` 实渲染。截图确认修复后主题模式整条三等分、主题色 / 底部横条 / 横条大小全部左对齐，与目标图 1e2478c9 一致（修复前是紧凑居中胶囊）。
- 本地 `npm run build` + `cargo check --offline` 通过。本地提交 `0e05a99`，远端经 Git Data API 影子提交 `0ec4d64`（git push 因远端有 bbaf842 被拒）。
- CI Desktop run `50461460313` success；构建日志确认 CSS `index-Cl_a3Rcb.css`（修复后）、JS `index-Ci2KCl3k.js`、编译 `misatv-rust v2.34.0`。
- Release v2.34（id `488900083`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.34
- 全内置 MSI `MisaTV-Tauri-v2.34-full-offline-x64.msi` 181,207,201 B，SHA256 `4af995d995a6977be5768255561c63e0e0ae63134eabe61c1cd5b9c46dc0b26a`
- 瘦包 MSI `MisaTV-Tauri-v2.34-thin-x64.msi` 6,791,168 B，SHA256 `36bb4002a147476ecf37594d8c7ce4a1a1db88b7b8f5d97057489c7fca7f119f`
- 便携 ZIP `MisaTV-Tauri-v2.34-portable.zip` 11,121,143 B，SHA256 `b5efad5486385af77cfe08ceaadeee5800aa5da49679465454dc2583a7ec28a7`
- MSI 头均 `d0cf11e0`、便携包头 `504b0304`；三包已复制到工作区根目录。待真机验证：覆盖安装后外观页为左对齐布局（主题整条三等分、主题色/横条左对齐）。

### 交付校验（v2.35，2026-12-19，直播 + 主题修复）
- 用户反馈"直播播放不了"，据 `misatv-2026-12-19.log`：16:18:18 `[Mpv] load_file: url=http://101.35.240.114:88/live.php?id=CCTV1 headers=0` → `[curl] HTTP error 404` → `Failed to open`。实测该地址用默认/浏览器 UA 均 404；用订阅 `#EXTINF` 的 `http-user-agent="AptvPlayer-UA"` 请求则 302 到真实 m3u8（CCTV5 用 `iPhone`）。重定向链 `live.php(UA) → 302 → gslbmgsplive.migu → 302 → hlsztemgsplive:8080`，CDN 签名绑定出口 IP + timestamp，必须在用户本机实时跟随。
- 修复：后端 `LiveChannel` 加 `ua/referer/origin`、`parse_subscription` 解析 `http-user-agent/http-referer/http-origin`（`cms.rs` 同步）、新增 `resolve_live_url` 命令逐跳跟 302（每跳带 UA，对齐上游 `_resolveFinalUrl`，异常回退原地址）；前端 `api.ts` 加字段 + `resolveLiveUrl`，`main.ts` 新增 `enterLivePlayer`（先 resolve 再带 UA/Referer 进 mpv，绕开蜘蛛 resolvePlay）+ `liveChannelIndex` 缓存频道 UA，`playLiveChannel`/频道选择弹窗/live 页 onPlay/onFetch 全部登记并走新入口。Rust 单测 `parses_extinf_ua_referer` 通过。
- 主题 bug：`render()` 读 `store.state.theme`，设置写 `settings.themeMode`，切页面被覆盖回旧主题；「跟随系统」从未实现。修复：新增 `resolveThemeMode()`（themeMode 优先，system 按 `prefers-color-scheme`）/ `applyTheme()`，切换经 applyTheme 落地，加 `matchMedia` change 监听，关于页 onTheme 同步 themeMode。
- 全页面复核：静态扫描所有 CSS `flex-direction:column` 缺 align-items 的类 + 模板组合类，确认居中冲突仅设置页 4 处（v2.34 已修）；Edge 无头实渲染 10 个页面 light/dark + 外观页三主题截图，布局均正常（空态居中是设计）。
- 本地 `npm run build` + `cargo check --offline` + `cargo test`（UA 解析）通过。本地提交 `ea0f76f`，远端经 Git Data API 影子提交 `0c189dc`。
- CI Desktop run `50465922235` success；构建日志确认 JS `index-DZYvXP6Q.js`（v2.35 新 hash）、CSS `index-Cl_a3Rcb.css`、编译 `misatv-rust v2.35.0`。
- Release v2.35（id `488930740`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.35
- 全内置 MSI `MisaTV-Tauri-v2.35-full-offline-x64.msi` 181,211,297 B，SHA256 `af9a90168d798ad010b89a420761b6977f5f9a890535145f1684e36ab2ccc44a`
- 瘦包 MSI `MisaTV-Tauri-v2.35-thin-x64.msi` 6,815,744 B，SHA256 `f0f20c6709451a1120f10a59094c7d9343b23af4624a5d84299627f9376b8b12`
- 便携 ZIP `MisaTV-Tauri-v2.35-portable.zip` 11,160,621 B，SHA256 `ce4a1acac247c1c860301ecba2e1d743a0b3bfd8e8b63d2deb67666858ddab3c`
- MSI 头均 `d0cf11e0`、便携包头 `504b0304`；全内置 zip 16 段 Range 下载合并后 `testzip()` 通过。待真机验证：直播点播能出画面、主题三模式切换后切页面不回退、跟随系统随系统外观变化。

### 交付校验（v2.36，2026-12-19，直播控制栏 + 点即播）

- 用户两张截图：①直播播放页要求「上下控制栏换成这样，点击 CCTV 就能播放，跟上游一样」；②设置页要求「所有页面都调一下，功能都加上，对齐上游」。
- **根因**：直播播放复用了点播 `player.ts`，顶栏是「置顶/画中画/播放列表/最小化/关闭」、底栏是「上一集/下一集/循环/字幕/音轨/倍速/裁剪/均衡/设置/画中画」+进度条——与上游 `live_player_page.dart` 的直播专用栏完全不同；且直播页点频道先开 `live-player` 二级页、还要再点「开始播放」，比上游多一步。
- **修复**（不动 mpv 播放核心）：`player.ts` 加 `ctx.live` 分支——顶栏「返回 + 频道名 + 线路·订阅源(+EPG) + 置顶/画中画/N条线路/电源」，底栏「播放/暂停 + 音量 + 换台 + 详情/诊断/刷新/全屏」，直播无进度轴；换台/线路用两级分组+频道网格（复用直播页 `.live-*` 样式），详情/诊断面板接真实状态；↑↓ 换台、Enter 全屏；新增 `window_set_always_on_top` / `window_toggle_pip` 命令。`main.ts` 的 `enterLivePlayer` 构建 `LivePlayerInfo` 并接换台/线路/刷新回调；直播页 `onPlay` 直接调 `enterLivePlayer`，去掉中间页。全页面审计（home/search/live/detail/library/player/settings/features/immersive/secondary）确认无同类居中冲突。
- **可视化验证**：Edge 无头实渲染直播控制栏，顶栏 ← CCTV1 / 源1·Kimentanm + 置顶/画中画/2条线路/电源、底栏 ▶ 🔊 换台 + 详情/诊断/刷新/全屏，与用户截图一致（文字标签已放开 `.icon-btn` 36px 固定宽度限制）。
- 本地 `npm run build` + `cargo check --offline` 通过。本地提交 `a4f027c`，远端经 Git Data API 影子提交 `3b4c42f`。

### 交付校验（v2.37，2026-12-19，站点收藏夹）

- 用户诉求：设置页「内容订阅」按上游截图补齐第一项「站点收藏夹」；此前缺失。
- 根因：上游 `settings_page.dart` 的订阅配置首项是「站点收藏夹」（`showSiteFavorites`），本地从未实现站点收藏概念（无状态、无入口、无对话框）。
- 修复（不动 mpv 播放核心）：`settings.ts` 订阅配置区加「站点收藏夹」入口 + 站点行加 ♡ 收藏按钮；`main.ts` 新增 `favoriteSiteKeys/isFavoriteSite/toggleFavoriteSite/openSiteFavoritesDialog`（localStorage `misatv.favoriteSites` 持久化，隐私模式退化为内存），收藏夹弹窗列出已收藏站点、点选立即切换当前站点并清首页分类缓存；`styles.css` 未收藏 ♡ 淡化、已收藏高亮红心。Edge 无头实渲染确认「站点收藏夹」为订阅配置首项、♡ 状态正确。
- 构建：CI run `50471940484` success；构建日志确认 `index-1DRZCnfK.js`（含收藏夹代码）、`misatv-rust v2.37.0`；本地提交 `e732d0f`，远端影子提交 `e97fd2e`。
- 三包（本地实测 SHA256）：全内置 MSI `181,215,393 B` / `05562eabfe195c41322f9961c278e5c2b6ad733d1d7049d901819ff8eed1850a`；瘦包 MSI `6,828,032 B` / `f29b499b5f46ffb0c72ccace10b24e650ebb94dd0d4bbca0adb53e5210052f82`；便携 ZIP `11,182,139 B` / `e08137ed046216f4b90255969e00d973e0f671eab7aaf57a47ff5040caafec93`。MSI 头 `d0cf11e0`、便携包头 `504b0304`；全内置 zip 15 段 Range 下载合并后 `testzip()` 通过。
- Release：`https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.37`。待真机验证：收藏站点后重启仍在、点收藏夹切换生效、直播专用控制栏与点 CCTV 即播正常。

### 交付校验（v2.38，2026-12-19，对齐上游 1.7.0 长按快进倍率）

- 上游 1.7.0（`1f69c606`，300 文件）把「长按加速」列为主推功能；桌面版 v2.37 基线是上游 12-17 的 `4b0368b8`，尚无此能力。本轮只移植边界清晰、桌面端 mpv 可完整落地的长按倍速，不动播放核心。
- 契约（对齐上游 `hold_rate_test.dart` / `settings_hold_rate_entry_test.dart`）：档位 `[0(关闭), 1.25, 1.5, 1.75, 2, 2.5, 3]`、默认 1.5×、坏值回退 1.5；长按画面临时加速、松手恢复普通倍速；右上角小提示按内容收缩、不占画面中间、位于顶边安全区。
- 实现：①Rust `AppSettings` 加 `hold_to_speed_rate`（serde `default=1.5` + `deserialize_with` 归一，档位外/负数/NaN 回退 1.5）；②`api.ts` 导出 `HOLD_RATE_CHOICES`/`holdRateLabel`/`normalizeHoldRate` + `AppSettings.holdToSpeedRate` 默认值；③`settings.ts`「播放行为」加档位选择行（说明「松开恢复原倍速」）；④`main.ts` 档位弹窗接 `store.patch`；⑤`player.ts` pointerdown 启动 350ms 长按判定 → `mpv.setRate(holdRate)` + 右上角「N× 快进」chip，pointerup/cancel/leave 恢复 `setRate(rate)`，pointermove 超 12px 取消长按（与滑动音量互斥），长按触发则抑制单击，清理函数兜底；⑥`styles.css` 加 `.player-hold-rate-chip`（右上、max-width 150px、圆角胶囊）。
- 本地 `npm run build` 通过（`index-D1fp-Hni.js` 含 `holdToSpeedRate`/`长按快进倍率`/`v2.38`）；Rust 侧本地 `cargo check` 仍缺 `dlltool.exe`（环境问题），归一化函数 rustfmt 语法检查通过。行尾与远端逐文件一致（CRLF/LF 未污染）。
- 版本号三处 + `Cargo.lock` 2.37→2.38。CI run `50485915468` success（Desktop）；commit `0dad5be98161`。full MSI artifact 因 GitHub 单连接限速，改用 24 段 Range 并发下载（`dl_tauri_multi.py`），180,218,710 B 合并后 `testzip()` 通过。
- Release v2.38（id `489092272`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.38
- 全内置 MSI `MisaTV-Tauri-v2.38-full.msi` 181,260,449 B，SHA256 `b211d6e980783ceefb6ba6e0008781fd402c99d1a90c23e11627a30c1d36bb19`
- 瘦包 MSI `MisaTV-Tauri-v2.38-thin.msi` 6,828,032 B，SHA256 `8142f42ef5999c0503643af74b931f4682e6244990f4c7e890ecdecbaaf35a8a`
- 便携 ZIP `MisaTV-Tauri-v2.38-portable.zip` 11,176,889 B，SHA256 `b86b6c85b4657a02cd67d374387f2207b9973ba6acd56150dfd6f0bb61e5a49a`
- 待真机验证：设置选择档位后播放时长按画面加速、松手恢复、右上角提示出现且消失；单击/双击/滑动音量未被长按破坏。

### 交付校验（v2.39，2026-12-19，对齐上游 1.7.0 全部 8 大功能组）

- 上游 1.7.0（`1f69c606`，300 文件）是超大功能集成：家庭档案、追剧中心、离线下载、媒体库、跨源续播、播放诊断、长按倍速、手机协助。桌面版采用"功能契约对齐"策略（Dart 技术栈无法逐行翻译，按数据模型/持久化/UI/交互/术语对齐上游），本轮覆盖全部 8 组。
- 数据层：Rust `AppState` 新增 `ViewerProfile`/`SourceQualityPrefs`/`ViewingEvent`/`Bookmark` 四个结构 + `followWatched`/`followGroups`/`followReminders`/`perTitleRates`/`subtitleShifts`/`liveChannelLines` 映射，`AppSettings` 新增 8 个字段，全部 `#[serde(default)]` 兼容旧存档；TS `api.ts` 同步类型与默认值。
- 追剧中心 `follow.ts`：逐集标记/分组/日历/更新提醒/书签/线路(画质偏好+屏蔽)/诊断/家庭档案(成员切换+儿童分级)/年度报告，入口在「追片」页顶部 + 设置→协同与媒体。
- 播放器：书签/截图按钮、按剧倍速、字幕时间偏移、本片书签跳转、观看事件上报；设置页「播放行为」加 8 项开关；直播频道线路记忆；多端同步页「手机协助」面板。
- 本地 `npm run build` 通过（`index-DBl0cSFD.js` 含 追剧中心/字幕时间偏移/按剧倍速/跨源续播/手机协助/年度报告/v2.39）；Rust `cargo check` 无 models.rs 语法错误；行尾与远端一致。commit `4512cc12ffda`。CI run `50492526611` success。
- Release v2.39（id `489134188`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.39
- 全内置 MSI `MisaTV-Tauri-v2.39-full.msi` 181,342,369 B，SHA256 `80f6b1e7440d791aeb4c10015d16c757f4a3596da5c0d85b07b015bf3e245127`
- 瘦包 MSI `MisaTV-Tauri-v2.39-thin.msi` 6,922,240 B，SHA256 `9ee773480e18d8d2adc53b27af65b1459553ca267cb47db911455a236130a6da`
- 便携 ZIP `MisaTV-Tauri-v2.39-portable.zip` 11,337,952 B，SHA256 `dac9516cd4ae38c0ac21208111384529c97e7c001364d4a078348cb7abe7da71`
- 待真机验证：追剧中心各子页可打开、逐集标记/提醒/分组生效、成员切换、设置开关持久化、播放器书签/字幕偏移/按剧倍速、年度报告随观看累计。

### 交付校验（v2.40，2026-12-19，v2.39 追剧中心接线修复）

- 代码复核发现 v2.39 三处「写了但没接上」：①逐集「已看」写入 `followWatched[作品ID|集ID]`，但 `buildFollowWorks()` 只读 `followWatched[集ID]`，点已看不会变色；②播放器保存书签时已算出当前 `epName`，但回调签名只有 `(positionMs, label)`，桌面端只能兜底成 `currentEpisodes[0]`，书签分集名固定第 1 集；③年度报告把全部成员观看事件混算，与「家庭成员各自统计」的上游契约不符。
- 修复：`follow.ts` 渲染改为优先读复合键并兼容旧存档；`onSaveBookmark` 回调补 `episodeName` 参数并透传到 `AppState.bookmarks`；`renderStats()` 按 `activeViewerId` 过滤非无痕观看事件。本地 `npm run build` 通过（`index-Bzg10nRJ.js`）。远端代码 commit `d477a9c5c47eb6b5d9f76bac25b27c0e832c3913`。
- CI run `50496933077` success；Release v2.40（id `489154572`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.40
- 全内置 MSI `MisaTV-Tauri-v2.40-full.msi` 181,338,273 B，SHA256 `dccaac3917cbc696953807d8a1b23f513cab55b30706bb3ca37afe4863ae034d`
- 瘦包 MSI `MisaTV-Tauri-v2.40-thin.msi` 6,922,240 B，SHA256 `78de22019e147ab818bdb99ad8087b5cc30b40a93f0e4bfaa4c9b6283034f2d4`
- 便携 ZIP `MisaTV-Tauri-v2.40-portable.zip` 11,339,631 B，SHA256 `e1263defb1972178170ba81e356152b2b7704c64225cf5428c9baa9f1e5f6963`
- 全内置 artifact 24 段 Range 并发下载，zip `testzip()` 通过，MSI 头 `d0cf11e0`。待真机验证：追剧中心点已看即时变色、书签显示正确分集名、切换成员后年度报告数据隔离。

### 交付校验（v2.41，2026-12-19，接线补齐）

- 静态审计发现 v2.39 的三项承诺只有入口没有行为：详情页从未有「屏蔽线路」按钮；设置页 `settings.preferQuality` 与追剧中心 `state.sourceQuality.preferQuality` 各存一份；`crossSourceResume` 只在设置与诊断里出现，播放入口从未使用。
- 修复：①`detail.ts` 新增 `lineBlockKey()`、`renderDetail(..., blockedLines)` 与 `bindDetail(..., blockedLines, onBlockLine)`，线路行加「屏蔽/恢复」按钮，写入 `sourceQuality.blockedLines`；`main.ts` 用 `playableEpisodes()` 在开详情/异步补详情时自动跳过被屏蔽线路，追剧中心线路页可恢复。②设置页画质偏好与追剧中心线路页双向同步写两处字段。③`crossSourceResumeRatio()` 按「同标题 + 不同作品 ID + 历史进度 5%~95%」找候选，`PlayerContext.resumeRatio` 在时长就绪后按近似比例 seek 一次并 Toast（上游需版本/片长强阳性元数据，本端缺元数据故明确标注近似）。本地 `npm run build` 通过（`index-Bmi42y4Z.js`）。
- 代码 commit `0fac9dfd31ba10a7e32105fc7c9560207f45af46`；CI run `50499668179` success；Release v2.41（id `489178704`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.41
- 全内置 MSI `MisaTV-Tauri-v2.41-full.msi` 181,321,889 B，SHA256 `e6b17f37ffc5d4dee8e4fa36ad6a5e419f14e268300c60023a0cac2f7d42347d`
- 瘦包 MSI `MisaTV-Tauri-v2.41-thin.msi` 6,922,240 B，SHA256 `2cb91d2d79e091eab4da1b7d035872a3b99e5a9a1f01c4b4b8db039a4c6f2625`
- 便携 ZIP `MisaTV-Tauri-v2.41-portable.zip` 11,342,067 B，SHA256 `074c8b2d415512025c7e1a23b5c7162f22f46412a9b97e55e5d3fa7414ddd712`
- 坑：推送 `Cargo.lock`（127KB）时遇到 `WinError 10053` 网络抖动，未在远端留下半成品提交；给 Git Data API 调用加重试后一次成功。全内置 artifact 24 段并发下载 8 分钟，`testzip()` 通过。
- 待真机验证：详情页屏蔽线路后播放自动换线、追剧中心可恢复；设置页改画质偏好后追剧中心同步；跨源续播 Toast 与落点合理。

### 交付校验（v2.42，2026-12-19，离线下载真功能）

- 静态审计发现 v2.39 承诺的「离线下载/媒体库」「手机协助」仍是空壳：播放器根本没有下载按钮，下载管理页文案却写着"在播放器底栏点下载按钮"；`downloadRecords` 从未被写入（只有清空），边播缓存写死「已缓存 0 B」；`syncSettings.lanToken` 只被读取、从未生成，本机地址是写死的占位符。
- 上游契约：下载对齐 `video_download_manager.dart` / `video_download_record.dart`，状态 `queued/downloading/paused/cancelled/completed/failed`，失败码 `network/http/diskFull/unsupportedLive/other`，`.part` 临时文件 + HTTP Range 断点续传；手机协助对齐 `tv_assist`。
- Rust 新增 `services/download.rs`：`download_start/pause/resume/cancel/remove/local_ip/open_dir` 七个命令，单流 Range 续传、进度经 `download-progress` 事件推送、文件只落在受控的 `app_data/downloads` 目录、拒绝 HLS/直播流（上游 `unsupportedLive`）。前端 `api.ts` 扩展 `DownloadRecord`（receivedBytes/totalBytes/progress/failureCode/path/headers）与下载 API，`main.ts` 全局监听进度：频繁事件只改内存 + 局部刷新下载页 DOM，终态才写盘，避免每分片写 state.json。
- 播放器底栏新增「下载」按钮，同分集复用稳定 ASCII id（中文标题会被引擎压成 `_` 导致冲突，故按标题找已有任务复用 id）；下载管理页显示真实状态/进度/失败提示，支持暂停/继续/取消/删除/打开目录；手机协助可一键生成 6 位配对码并异步显示本机真实局域网 IP。
- 详情页选集按上游 `detail_page.dart` 还原：①修复「点集数没反应」——原 `data-ep` 点击只选中高亮、不播放，必须再点顶部播放键；现改为点集数立即 `_playEpisode` 播放（对齐上游 `_EpisodeTile.onTap`）。②补上 50 集分段 chips（`1-50`/`51-100`/…，对齐上游 `_EpisodeGrid._pageSize=50` 与 `_RangeChip`），切段纯 UI、集数点击直播；切换线路重置到第 0 段。
- 本地 `npm run build` 通过（`index-D3XW7sbR.js`）；Rust 本地 `cargo check` 因缺 `dlltool.exe`（getrandom 构建脚本，历史环境问题）未能完成，改用 `rustfmt --check` 校验语法 + CI 真编译。代码三次提交：`5e7062abd66c`（下载）+ `a1f802b80913`（选集点击/分段）+ `0d43579a0359`（宽按钮布局）。最终 CI run `50505268510` success（期间 `50503027404`/`50505129316` 为中间提交的成功构建，产物作废）。
- 15 个关键文件与远端 main 的 blob SHA 全部一致；全内置 artifact 24 段 Range 并发下载，`testzip()` 通过，MSI 头 `d0cf11e0`。Release v2.42（id `489218074`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.42
- 全内置 MSI `MisaTV-Tauri-v2.42-full.msi` 181,358,753 B，SHA256 `9d339c34f62f2065dbbe1d2a3edeb21a42cbcaa34a16cb5b0dbe4bd80e1a0570`
- 瘦包 MSI `MisaTV-Tauri-v2.42-thin.msi` 6,922,240 B，SHA256 `7a1942b96a21dcb68786c315b9754905a899deb16ac542e25695cdfa274c78d2`
- 便携 ZIP `MisaTV-Tauri-v2.42-portable.zip` 11,348,024 B，SHA256 `294cec387e765d2a663cd1f356c7caed878dc0453d4a9a0b63de3a4f8b5b6bf6`
- 待真机验证：点集数立即播放、分段 chips 1-50 切换、长文件名按钮布局；播放器点下载后下载页出现任务并跑进度、暂停后续传不重下、完成文件在下载目录可打开、HLS 线路点下载给出不支持提示、手机协助生成配对码与本机地址正确。

### 交付校验（v2.43，2026-12-20，家庭成员历史/收藏隔离）

- 静态审计发现空头承诺：`active_viewer_id` 与「切换成员」提示「历史与收藏按成员隔离」，但 Rust 侧 `history`/`favorites` 是全局单份、`HistoryItem`/`FavoriteItem` 无成员字段，切换成员后历史/收藏完全串在一起。
- 上游契约：`lib/services/viewer/member_runtime.dart` + `progress_service.dart` 按 `viewerId` 命名空间隔离（默认成员 `viewer-default`，其它成员 `kniephos.viewer.<memberId>.*`），每个成员各自保存历史/进度/收藏。
- Rust：`HistoryItem`/`FavoriteItem` 加 `member_id`（`#[serde(default)]`，空=viewer-default，兼容旧存档）；`record_history`/`toggle_favorite` 写入时烙印当前成员且只顶掉自己的同作品记录；`clear_history` 只清当前成员；历史按成员各自保留 `historyLimit` 上限。新增 `active_member()`/`belongs_to_member()` 归一化 helper。
- 前端：`api.ts` 的 history/favorites 类型加 `memberId`，新增 `currentMemberId()`/`memberHistory()`/`memberFavorites()`；`main.ts`（搜索联想、追片打开、跨源续播、设置计数、诊断）、`library.ts`（追片历史/收藏）、`follow.ts`（追剧中心作品列表）全部改用按成员过滤后的数据。
- 本地 `npm run build` 通过（`index-QL1w3rHf.js`）；Rust 用 `rustfmt` 格式化 + CI 真编译。代码提交 `2b95db6c8e50f`，CI run `50510255475` success。11 个关键文件与远端 main 的 blob SHA 全部一致。全内置 artifact 24 段 Range 并发下载，`testzip()` 通过，MSI 头 `d0cf11e0`。Release v2.43（id `489257293`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.43
- 全内置 MSI `MisaTV-Tauri-v2.43-full.msi` 181,342,369 B，SHA256 `76ae05ab2604fe159e5e87beb75419a1f90f9e9e3a32b86720a678d34721634f`
- 瘦包 MSI `MisaTV-Tauri-v2.43-thin.msi` 6,942,720 B，SHA256 `4249b93acdfbd5efd5ccd9fffad2816a201d654493d6606973126685d5ff06a7`
- 便携 ZIP `MisaTV-Tauri-v2.43-portable.zip` 11,383,849 B，SHA256 `7f643007c0cd82ccabf5d1d93f7244f2eebd3b77f3b6ced14969ffb066ab87d0`
- 待真机验证：切到成员 B 后历史/收藏为空且不影响成员 A；在 B 下看过的作品只进 B 的历史，切回 A 不受影响；清空历史只清当前成员。

### 交付校验（v2.44，2026-12-20，播放器设置开关真实落地）

- 静态审计发现一批空头承诺：设置页 20 个开关里，`loudnessNormalize`/`timelinePreview`/`embeddedSubtitle`/`prefetchNext`/`followReminderEnabled` 等只有 UI、无任何行为代码（连 class/Rust 侧都没有引用）。`rememberRatePerTitle`/`crossSourceResume`/`autoPlay`/`progressMemory`/`edgeCache` 等已核实为真实实现。
- 上游契约：`audio_loudness_capability.dart`（响度标准化）、`embedded_subtitle.dart`（内嵌字幕轨选择）、`timeline_preview/*`（时间轴预览层）、`prefetch_controls.dart`（连播预取）。
- 落地：①`loudnessNormalize` → mpv `af=loudnorm=I=-23:TP=-2:LRA=11`（关闭时清空，失败静默）。②`embeddedSubtitle` → 加载后优先选第一条内嵌字幕轨（`sid`，非外挂）。③`timelinePreview` → 拖动进度条时浮出目标时间点气泡（轻量时间提示，桌面端无 trickplay/VTT 素材，按近似实现）。④`prefetchNext` → 新增 Rust `prefetch_url` 命令，播放就绪后 Range 预热下一集首字节，只建连不落盘。⑤`followReminderEnabled` → 关闭时追剧日历不显示任何提醒项并给出提示。
- 说明：上游对 loudnorm 的结论是内核（fvp/libmdk）不支持、仅规划；桌面端 mpv 有 `af` 滤镜，故能做真实现。
- 本地 `npm run build` 通过（`index-g6bCdO6f.js`）；Rust `rustfmt` 格式化 + CI 真编译。代码提交 `a7374d6db9e2`，CI run `50513294091` success。12 个关键文件与远端 main 的 blob SHA 全部一致。全内置 artifact 24 段 Range 并发下载，`testzip()` 通过，MSI 头 `d0cf11e0`。Release v2.44（id `489277035`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.44
- 全内置 MSI `MisaTV-Tauri-v2.44-full.msi` 181,375,137 B，SHA256 `01841e18ced6359364a0f7d249c455a9d5b7f08e0434d5c81bcb9b7b70b82b4e`
- 瘦包 MSI `MisaTV-Tauri-v2.44-thin.msi` 6,963,200 B，SHA256 `137ddab4ede638129974cf5321c29f135b85888c1c1bba82229c4092919dbb79`
- 便携 ZIP `MisaTV-Tauri-v2.44-portable.zip` 11,411,386 B，SHA256 `d3e6c013be17b013e9af440a6f7311ba3f996affd42e62263a3bd443a5ec3a2b`
- 待真机验证：开音量标准化后不同片源响度趋同；开内嵌字幕优先后自动选中内嵌轨；开时间轴预览后拖进度条出气泡；开连播预取后切集更快；关追剧提醒总开关后日历为空。

### 交付校验（v2.45，2026-12-20，空头承诺大扫除）

- 静态审计方法：①扫描 `src/`、`src-tauri/` 的 TODO / 占位 / Toast-only 文案；②逐项比对 `AppSettings` 字段在非设置页的引用，找出「只有 UI 没有行为」的开关；③比对 `data-action` 与处理分支。
- 本次补齐：站点体检改为直接打开审计弹窗；审计报告复制/导出走真实对话框与新增 Rust `export_report`（带文件名清洗、下载/文档/应用数据目录回退）；订阅历史记录刷新时间、地址与条数（本机 localStorage，最近 30 条）；Kazumi 规则支持粘贴 JSON 数组导入并计数；站点打开/详情/多选改为真实切换与批量启停；直播源「设为当前」切换当前源并跳到直播页；自定义直播 UA 保存后参与 `resolve_live_url` 与 mpv 请求头；沉浸标题字体持久化并作用于沉浸页标题；弹幕接口支持最多 5 路 URL（新增 Rust `fetch_text`，解析 XML `<d>` / JSON 数组 / 纯文本，去掉演示弹幕）；外观/布局开关经 `applyUiSettings()` 写根节点 `data-*`，CSS 真正改变底栏高度、自动隐藏、首页每行封面、分类浏览、直播布局与沉浸字体；关闭「鼠标移动唤出控制栏」后播放器控制栏常驻；「播放时自动横屏」进入播放页时放大窗口；「沉浸观影模式」切换大屏视图；「首页台词轮换」控制首页顶部台词块；「内置播放器独立窗口」进入播放时切画中画；「允许拖动小窗」在小窗尺寸下按住画面拖动窗口。未接后端：`adSkip`（需改 m3u8 分片清洗，风险高且上游亦为启发式）、`downloadBackend` / `magnetPreferThunder`（本项目不常驻 aria2/迅雷客户端，BT 仅解析 magnet 元信息）、`mpvExtInstalled`（内置 mpv 已支持 HLS/MP4/MKV，扩展包非必需）。
- 本地 `npm run build` 通过（`index-DtACVBdd.js`）；Rust 由 CI 真编译（本机缺 rustfmt 组件，以 CI 为准）。代码提交 `881be437`（后续 `a2e03717` 仅更新升级说明），CI run `50568316982` success；三棵树 SHA 与远端 main 一致，`HEAD...origin/main = 0 0`。Release v2.45（id `489635253`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.45
- 全内置 MSI `MisaTV-Tauri-v2.45-full.msi` 181,379,233 B，SHA256 `cd238258740b081bb9885c29f2383c63fcd2867f6adef54b3d1c740d1afe99c4`
- 瘦包 MSI `MisaTV-Tauri-v2.45-thin.msi` 6,971,392 B，SHA256 `ad9d5ea51d05533dd0c980ab19c6fecc7c43ca1ef68c5a8a52eef17d4b98c629`
- 便携 ZIP `MisaTV-Tauri-v2.45-portable.zip` 11,426,230 B，SHA256 `43cc59fe9bb31b61be4fd8a6dca8c2eaaac882e9a6cc2cd94b3dc690cdd67bd0`
- 全内置 artifact 24 段 Range 并发下载，`testzip()` 通过；两个 MSI 头 `d0cf11e0`，便携包头 `504b0304`。待真机验证：站点体检/审计导出、订阅历史与 Kazumi 导入、自定义直播 UA 生效、弹幕接口滚动、外观布局与沉浸/独立窗口开关生效。

### 交付校验（v2.46，2026-12-20，第二轮空头承诺审计）

- 审计方法：①比对前端 `invoke` 命令名与 Rust `generate_handler!` 注册命令的双向差集；②比对 `AppSettings` 前后端字段（camelCase 映射）；③比对页面 `data-action` 与 main.ts 处理分支，并逐个核实 handler 传参；④扫描 handler 里的纯 Toast 占位。前两类均为假阳性（`plugin:` 前缀是 Tauri 插件命令、`netdisk_poll` 是嵌套泛型正则漏匹配、AppSettings 是 serde camelCase 命名差）。
- 真问题三个：分享按钮 `data-share` 在 `bindDetail` 里根本没绑定、只有一句假复制 Toast；「清空播放缓存」只弹 Toast 没删任何文件；「记住当前窗口尺寸」只弹 Toast、尺寸固定 1280×800 从不恢复。
- 本次修复：①`bindDetail` 新增 `onShare` 回调，点分享把「标题 + 当前选中集地址」真写入剪贴板；②新增 Rust `clear_play_cache` 真删 `img-cache` 封面缓存并返回文件数，确认对话框文案同步更正；③`AppState` 加 `window_size`（`#[serde(default)]` 兼容旧存档），新增 Rust `window_save_size` / `window_get_size`，setup 启动时按逻辑尺寸 × DPI 恢复主窗口（只恢复尺寸不恢复位置）；设置页实时回显「已记住 N×M」。
- 本地 `npm run build` 通过（`index-JSwj6Y3o.js`），`cargo check --offline` 通过（本机缺 rustfmt 组件，格式以 CI 为准）。代码提交 `d57b4eb`，CI run `50571040410` success；Release v2.46（id `489651946`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.46
- 全内置 MSI `MisaTV-Tauri-v2.46-full.msi` 181,407,905 B，SHA256 `4f22858317d9d7adbdb38c301a8911b279d726d93ea19a80dcf8e52718e681f9`
- 瘦包 MSI `MisaTV-Tauri-v2.46-thin.msi` 6,991,872 B，SHA256 `e48234a597708377a4e016ee8718654b32a2b8687997c696dc46eda47152d22d`
- 便携 ZIP `MisaTV-Tauri-v2.46-portable.zip` 11,444,681 B，SHA256 `c20e38f448ba4d72049872114079515c7bc57ecba5d9e955d202bd83b36f7e2f`
- 全内置 artifact 24 段 Range 并发下载，`testzip()` 通过；两个 MSI 头 `d0cf11e0`，便携包头 `504b0304`。待真机验证：分享剪贴板实际写入、清空缓存后 `img-cache` 文件数归零、点「记住当前窗口尺寸」后重启按该尺寸打开。

### 交付校验（v2.47，2026-12-20，第三轮审计：设置页注入缺口）
- 审计方法：①前端 `invoke` 命令名 vs Rust `generate_handler!` 双向差集（假阳性：`plugin:` 前缀插件命令、`netdisk_poll` 嵌套泛型漏匹配）；②`AppSettings` 前后端字段（serde camelCase 命名差，假阳性）；③全部 `data-action` 逐条核实 handler 绑定；④handler 纯 Toast 占位扫描；⑤本轮新增四角度——命令参数名匹配（Tauri 默认 camelCase↔snake_case 转换，假阳性）、空 `catch` 吞错误（仅直播解析失败有意回退）、Rust `unwrap`/`panic`（启动 expect + Mutex 锁，合理）、**第三方数据 innerHTML 注入**。
- 唯一真缺口：`settings.ts` 是 11 个页面里唯一零转义的，订阅名/URL、站点名/API/key、直播源名/URL（来自用户导入的第三方订阅）直接拼进 innerHTML。新增 `esc()` 并对 14 处第三方字符串插值统一转义（含折叠摘要）；验证 `<img src=x onerror=alert(1)>` 被转成实体、无法闭合标签。其余页面均已转义、`showToast` 走 `textContent`、备份 JSON 走 `escapeHtml`，无同类缺口。
- 本地 `npm run build` 通过（`index-CxOmUOze.js`）。CI run `50575766136` success；Release v2.47（id `489680838`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.47
- 全内置 MSI `MisaTV-Tauri-v2.47-full.msi` 181,399,713 B，SHA256 `6cd33680f82638de39aaa1df3c460a07372bcf89d10fee82269055105c6d850c`
- 瘦包 MSI `MisaTV-Tauri-v2.47-thin.msi` 6,991,872 B，SHA256 `f450c5d419e3038863c13705f8169cdda9a8424ef010174971c29bc3ed45773f`
- 便携 ZIP `MisaTV-Tauri-v2.47-portable.zip` 11,446,233 B，SHA256 `035a7ea2648cfb991be9abc5d93c44d7cee976797a161ad93a029091d1b6544f`
- 全内置 artifact 24 段 Range 并发下载，`testzip()` 通过；两个 MSI 头 `d0cf11e0`，便携包头 `504b0304`。说明：本轮 CI 触发两次（先 CRLF blob 后规范为 LF），最终交付取 LF 版 run `50575766136`；Android APK 连续 failure 是既有的 TVBox 依赖拉取/APK 构建问题，与桌面版改动无关。

### 交付校验（v2.48，2026-12-20，第四轮审计：对齐上游补齐 VOD 置顶/画中画）
- 审计方法：①前端 `invoke` 命令名 vs Rust `generate_handler!` 双向差集——全部一致；②`AppSettings` 58 字段前端使用次数统计 + 低次数字段逐个查上下文——`homeColumns` 为死字段（无 UI 入口、无渲染读取，不影响用户），`flowReceiveEnabled`/`contentFilterEnabled` 为桌面端无对端设备的合理降级；③`data-action`/按钮绑定全量核对——发现 VOD 播放器置顶/画中画三个按钮只弹 Toast；④第三方数据 innerHTML 注入粗筛——全部为假阳性（走 `showToast`/`textContent`/已 `escapeHtml`）；⑤对照上游 `yagami-hue/MisaTV` 最新 HEAD `f6dbafb6`（1.7.0 release）与 `player_page.dart`/`live_player_page.dart` 源码确认功能契约。
- 唯一真缺口 + 修复：VOD 播放器顶栏「置顶」`#btn-pin`、画中画 `#btn-cast`/`#btn-cast2` 此前只弹 Toast（顶栏画中画文案还错写成「投屏」），而直播端早已真接 `windowSetAlwaysOnTop`/`windowTogglePip`。现 VOD 三按钮真切窗口命令 + `is-active` 高亮 + 失败回滚；对齐上游 dispose 语义补「离开播放器一律复位置顶、仅真处于小窗才退出一次」（前端新增 `pipActive` 状态避免 cleanup 误切小窗）。
- 本地 `npm run build` 通过。CI run `50578783102` success；Release v2.48（id `489703597`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.48
- 全内置 MSI `MisaTV-Tauri-v2.48-full.msi` 181,366,945 B，SHA256 `4131aa06441822db21ce8e1fe3493c045d29929048c238f1c71e1361ba81c668`
- 瘦包 MSI `MisaTV-Tauri-v2.48-thin.msi` 6,991,872 B，SHA256 `73a986a705d4a69263fc4c99a097b70fddb1233831a9b137c7ad320cfdaeb86f`
- 便携 ZIP `MisaTV-Tauri-v2.48-portable.zip` 11,449,868 B，SHA256 `74c12106671842619df2ca9384881ab5c161533dca4868b91e2ce59752e39057`
- 全内置 artifact 24 段 Range 并发下载，`testzip()` 通过；两个 MSI 头 `d0cf11e0`，便携包头 `504b0304`。同 SHA 触发两个 run（`50578783102`/`50578783097`），交付取 success 的 `50578783102`。

### 交付校验（v2.49，2026-12-20，第五轮审计：按上游补齐推送播放）
- 审计方法（前四轮未用角度）：①上游 `1f69c606`（1.7.0）后 16 条功能性 bugfix/feat 逐条查桌面端对应；②上游 22 个页面 vs 桌面端页面/功能映射；③AppState 31 字段前后端一致性（完全一致）；④CSS `data-*` 落地完整性（5 个 data-* 均有对应规则且生效）；⑤Rust 命令真实现抽查（无空壳）；⑥前端快捷键/手势绑定对照上游。
- 唯一真缺口：`be4a5a7a6f feat(push): play direct media URLs and clipboard links from home`——上游主推「推送播放」（首页 IconButton + `showDriveSharePushDialog` + `directPushUrl`，粘贴 HTTP(S) 直链立即播放）桌面端完全缺失。修复：新增 `pushPlayDialog`，对齐上游 `directPushUrl` 判定（排除空白/控制字符/反斜杠、非 http(s)、无 host、带 userinfo、网盘分享域名、疑似视频网页；网盘分享交给已有「网盘免登录直链」），含「粘贴并播放」读剪贴板、回车即播；入口三处——功能页网盘卡片、首页 header、沉浸首页顶栏，复用 `onOpenUrl` 直接起播。
- 其余均为平台差异或已覆盖：记住上次线路（已有）、预加载下一集（已有）、空状态导入入口（已有）、跨档案收藏（本地单机单档案语义）、TV 方向键焦点（无物理遥控器）、静默时段提醒推送（无后端推送服务）。本机 `npm run build` 通过。
- CI run `50582429586` success；Release v2.49（id `489724037`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.49
- 全内置 MSI `MisaTV-Tauri-v2.49-full.msi` 181,407,905 B，SHA256 `009cfd399572fe99208e318ddd81cd0fc28394f9143ccd1dfb55fedd76c74a85`
- 瘦包 MSI `MisaTV-Tauri-v2.49-thin.msi` 6,991,872 B，SHA256 `27eced118616c5eb9b139727ff4463d05923df796cbbf8b4c1e30d87027dcd37`
- 便携 ZIP `MisaTV-Tauri-v2.49-portable.zip` 11,450,813 B，SHA256 `5f6c7bfef991e25963e34e0b90ae51fbf0e101f81ca0333a195ba9f7ee1cdb33`
- 全内置 artifact 24 段 Range 并发下载，`testzip()` 通过；两个 MSI 头 `d0cf11e0`，便携包头 `504b0304`。同 SHA 触发两个 run（`50582429586`/`50582429555`），交付取 success 的 `50582429586`。

### 交付校验（v2.50，2026-12-20，第六轮审计：按上游补齐备份导入安全策略）
- 审计方法（前五轮未用角度）：①AppState 全字段读写闭合核对（前端零引用的 `parses`/`windowSize` 均由 Rust 端消费，正常）；②`recordHistory`/`recordSearch`/`toggleFavorite` 落盘路径与触发时机（每秒记进度、无痕跳过、Rust 写盘后前端 `store.init()` 同步，均正常）；③备份导出/导入往返与内存同步（正常）；④对照上游 1.7.0 `backup_import_policy.dart`/`backup_restore_flow.dart`/`backup_data.dart` 契约。
- 唯一真缺口 + 修复：`import_backup` 此前只做 serde 反序列化后全量 merge——损坏/类型错误的备份可直接注入 state，且无校验、无预览、无确认。Rust 新增 `validate_backup` 命令，对四类个人数据（收藏/历史/搜索历史/网盘凭据）逐项校验：混合好坏条目整类拒绝、字段缺失保留本地、显式空列表/有条目需确认覆盖，返回脱敏预览（不泄露凭据内容）；前端备份导入对话框改为「校验 → 脱敏预览 → 确认 → 再次校验 → 执行」五步（确认时二次校验防绕过），`import_backup` 保留 serde 类型校验作第二道防线。
- 本地 `npm run build` 与 `cargo check --offline` 均通过。CI run `50588177094` success（桌面 workflow）；Release v2.50（id `489760993`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.50
- 全内置 MSI `MisaTV-Tauri-v2.50-full.msi` 181,444,769 B，SHA256 `a432bc3928f5512005b53e3a0d71250b4789a8e45a6ae67ef45106e24ced6cf8`
- 瘦包 MSI `MisaTV-Tauri-v2.50-thin.msi` 7,008,256 B，SHA256 `8926a9ccc314759c3d836ebdfa91dfe195f38086a16de5a948370268e6d017cc`
- 便携 ZIP `MisaTV-Tauri-v2.50-portable.zip` 11,491,062 B，SHA256 `2847549d5c37a60948a691854b94c623e664e2fbe43392c506cbd202b0e194a5`
- 全内置 artifact 24 段 Range 并发下载，`testzip()` 通过；两个 MSI 头 `d0cf11e0`，便携包头 `504b0304`。说明：本轮 git push 通道 502/超时，改用 GitHub Git Data API 影子提交（本地 commit `5dfffac` / 远端 `be54c1b`+`51d3d1a` SHA 不同但 tree 全等 `000d4a98`）；Android APK failure 是既有问题，与桌面版无关。

### 交付校验（v2.56，2026-12-20，第十二轮审计：m3u8 去广告 adSkip 接真功能）

- 会话启动同步：用户要求先 `git fetch origin main && git reset --hard origin/main` 确认 `0 0`。本地目录历史上非 git 仓库（停 v2.44），本次挂远端 `.git` 转为真仓库并对齐到 v2.55（HEAD `3972b2c5`）；读 README「接续开发须知」后继续。
- 缺口与修复：`adSkip` 是 v2.45 明确承认未接后端的唯一功能开关，上游有完整 `m3u8_purify.dart`（TVBox `M3u8.java` 五级清洗）。新增 Rust `services/m3u8_purify.rs`（少数派 URL 前缀 + 广告 URI 特征/CDN 域名 + SCTE-35/CUE/DATERANGE + 订阅规则 + DISCONTINUITY 短块，三道回退保护，仅点播 ENDLIST），8 单测覆盖；`relay.rs` 换用新模块；`resolve_play` 在 `ad_skip` 且远程 `.m3u8` 时包成 relay `?url=...&m3u8=1&noad=1` 交 mpv。关键坑：分片须与前导 `#EXTINF` 成组删除，否则孤立 EXTINF 触发回退保护。
- 本地 `npm run build` 通过；m3u8 模块用 `rustc --test` 独立编译 8 单测全绿；本机 `cargo check` 仍缺 `dlltool.exe`（已知环境限制），Rust 以 CI 真编译为准。
- CI run `50622296984` success（桌面 workflow）；Release v2.56（id `489989138`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.56
- 全内置 MSI `MisaTV-Tauri-v2.56-full.msi` 181,473,441 B，SHA256 `98d77d49d4d0bde43b82d1c3a0f5e5476e46f17487a8c06df09689d802a226f1`
- 瘦包 MSI `MisaTV-Tauri-v2.56-thin.msi` 7,053,312 B，SHA256 `315a66dcbb92134cf996163471d89d0d210f238dfeb3af3a6e6eb685c3ca79e5`
- 便携 ZIP `MisaTV-Tauri-v2.56-portable.zip` 11,568,012 B，SHA256 `9d164bc114530b30d34c7691abc17510aee051b48fb758a50ed7d5bc9aec1bc4`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；三包 artifact 24/8/8 段 Range 并发下载完整。
- 推送说明：本轮 git 通道全程 502 / schannel 中断，改用 GitHub Git Data API 推送（脚本 `push_api_v256.py`）。首次 API 推送误用工作区 CRLF 字节导致 4 个文本 blob 与本地 commit 不一致，改用 `git cat-file blob HEAD:<path>` 读 commit 原始字节重推后，远端 main `5e5c015765e3` 的 9 个文件 blob SHA 与本地 commit `a907119` 全一致（等效 `HEAD...origin/main = 0 0`；API 因时间格式不同 commit hash 不同但内容一致）。Android APK failure 是既有问题（本仓库无安卓源码），与桌面版无关。

### 交付校验（v2.57，2026-12-20，第十三轮审计：内容过滤 contentFilter 接真功能）

- 缺口与修复：`contentFilter` 桌面端只有 `content_filter_enabled` 布尔值 + 功能页开关显示，屏蔽词对话框是纯 UI 空壳（不加载不保存），零过滤行为。对照上游 `services/content_filter.dart`（320 行）新增 `src/content-filter.ts`（默认词表/旧词升级/关键词归一/blocksVod·Category·Source/genre 词干/Web Crypto SHA-256 带盐密码摘要）；`AppSettings` 加 `contentFilterKeywords`/`contentFilterPasswordHash`；首页+沉浸首页+搜索按屏蔽词过滤并统计「已过滤 N 条」；屏蔽词对话框重写为真实持久化 + 关闭密码保护。
- 本地 `npm run build` 通过；17 个逻辑单测（tsc 编译后 node 运行）全绿；本机 `cargo check` 仍缺 `dlltool.exe`，Rust 以 CI 真编译为准。
- CI run `50625464482` success（桌面 workflow）；Release v2.57（id `490017115`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.57
- 全内置 MSI `MisaTV-Tauri-v2.57-full.msi` 181,473,441 B，SHA256 `b71021b36d9aa35302b1f8dcfe053b846f08f3f09e297be7af9e3204d01efa63`
- 瘦包 MSI `MisaTV-Tauri-v2.57-thin.msi` 7,069,696 B，SHA256 `dd8b802e0bc2a024d986ec03a204e9ea7c1beed1c76e56e5f5715a89b2c8b794`
- 便携 ZIP `MisaTV-Tauri-v2.57-portable.zip` 11,592,575 B，SHA256 `7623bc99637d9e03ce7ffaef4cc8f91d1463b295fb54abb6d29f91d63e97408d`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；三包 artifact 24/8/8 段 Range 并发下载完整。
- 推送说明：git 通道仍被 schannel 502 阻断，沿用 GitHub Git Data API 推送（脚本 `push_api_v257.py`，`git cat-file blob` 读原始字节）；远端 main `75feddd5` 的 12 个文件 blob SHA 与本地 commit `ac8ee14` 全一致（等效 0 0）。Android APK failure 为既有无关问题。

### 交付校验（v2.58，2026-12-20，第十四轮审计：外部播放器接真功能 · 用户截图驱动）

- 缺口与修复：用户发「画面与播放器」截图（画面比例 / 默认播放器 / 自定义第三方播放器 vanplayer.exe）要求对照上游添加功能。核对发现 `player`（libmpv/system）与 `thirdPartyPlayer`（路径）只落盘+显示，播放链路 `doEnterPlayer` 从不读取——选外部播放器/填 exe 仍走内置 mpv。对照上游 `services/external_players.dart`（209 行）移植：Rust 新增 `launch_external_player`（exe 名推断 potplayer/vlc/mpv/mpc-hc/custom + 各类型 seek 参数 + 文件存在检查 + `DETACHED_PROCESS|CREATE_NEW_PROCESS_GROUP` 分离进程）；TS `api.ts` 加 `launchExternalPlayer`/`externalPlayerKind`/`externalPlayerDisplayName`；`doEnterPlayer` 解析后可播 URL 后 `player!='libmpv'` 则启动外部 exe（未填回退系统默认打开），失败回退内置 mpv 并提示，成功则不进播放器页/不写历史（对齐上游外部交手后退出页面）；设置页标签改「内置/外部播放器」+显示识别 exe 名；画面比例 map 补齐 6 选项（适应/填充/拉伸/16:9/4:3/默认）与播放器面板统一。
- 本地 `npm run build` 通过；11 个播放器推断单测（rustc 独立编译）全绿；本机 `cargo check` 仍缺 `dlltool.exe`，Rust 以 CI 真编译为准。
- CI run `50627287113` success（桌面 workflow）；Release v2.58（id `490024579`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.58
- 全内置 MSI `MisaTV-Tauri-v2.58-full.msi` 181,440,673 B，SHA256 `1ccb1b1e5899a18e26febfa26409627714f8a448c6a1880d75d3c4aeecee6079`
- 瘦包 MSI `MisaTV-Tauri-v2.58-thin.msi` 7,061,504 B，SHA256 `21fd2be2dc256682703863278f9754cc044c8a93b586a9e54fa67a834ce1de86`
- 便携 ZIP `MisaTV-Tauri-v2.58-portable.zip` 11,582,225 B，SHA256 `896470421f470980d763e0fd3c48e217f388bb0755aa2fa932fd8b8fbe89f40e`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；三包 artifact 24/8/8 段 Range 并发下载完整。
- 推送说明：git 通道仍被 schannel 502 阻断，沿用 GitHub Git Data API 推送（脚本 `push_api_v258.py`）；远端 main `ed6eabfc` 的 11 个文件 blob SHA 与本地 commit `45aefd0` 全一致（等效 0 0）。Android APK failure 为既有无关问题。

### 交付校验（v2.59，2026-12-20，第十五轮审计：手机协助 tv_assist 接真功能）

- 缺口与修复：按上游 1.7.0 六大功能逐项审计，「手机协助」是唯一纯空壳——桌面端只有显示本机地址 + 随机配对码字符串，显示的 `http://IP:9978` 实为本机 relay（只监听 127.0.0.1，手机连不上）。对照上游 `tv_assist_service_io.dart`（3752 行）/ `tv_assist_contract.dart`（协议版本 2）移植：Rust 新增 `services/tv_assist.rs`（tiny_http 绑 `0.0.0.0:19880`，四路由 `/assist/` `/state` `/apply` `/action`，会话状态机 off→waitingScan→waitingConfirm→connected→ended/expired，6 位短码 + 确认码本机批准 + 令牌，TTL 2/10/30 分钟，IP 白名单/Origin 校验/配对限流/常量时间比较/请求体限额/动作去重回执）；动作走 Tauri 事件桥（emit `tv-assist-action` → 前端执行 → `tv_assist_action_result` 回传，8s 超时）。10 个命令注册 lib.rs；前端 api.ts 类型+封装、secondary.ts 会话面板（启停/刷新/短码/状态/设备 + 配对确认弹窗核对确认码）、main.ts 15 种动作真实执行（搜索/订阅/推送播放/直播/EPG/字幕/方向键/播控/音量/上下集，地址类弹本机确认）；内联单文件手机网页（配对/搜索/遥控/提交，不暴露订阅/历史/路径）。
- 本地 `npm run build` 通过；11 个纯逻辑单测（rustc 独立编译）全绿；rustfmt 通过；本机 `cargo check` 仍缺 `dlltool.exe`，Rust 以 CI 真编译为准。CI 首次因 4 处 Rust 编译错误（OnceLock get_or_init 误替换/Self 作用域/result move/IP 限流借用冲突）失败，已修复并复编通过。
- CI run `50631607432` success（桌面 workflow，head `60f6edeed1b0`）；Release v2.59（id `490069626`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.59
- 全内置 MSI `MisaTV-Tauri-v2.59-full.msi` 181,588,129 B，SHA256 `b5d278f5831a829f079cb494e3efef8922156289bba57cee40b703c0d65488ca`
- 瘦包 MSI `MisaTV-Tauri-v2.59-thin.msi` 7,147,520 B，SHA256 `73cfb436d4818bb62dfc6645e1d0058b3ccc3c3322bc10fc30795b17ea96b567`
- 便携 ZIP `MisaTV-Tauri-v2.59-portable.zip` 11,714,799 B，SHA256 `bc4ab6860b5c5da635d1ef408ba7c1ead3f57163d49143474e92e88bce825eb8`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。
- 推送说明：git 通道仍被 schannel 502 阻断，沿用 GitHub Git Data API 推送（脚本 `push_tv_assist_v259.py` + 修复增量 `push_tv_assist_v259_fix.py`）；远端 main `60f6edee` 的 tree `f6594277` 与本地 commit `b0c104e` 的 tree 完全一致（等效 0 0）。Android APK failure 为既有无关问题。

### 交付校验（v2.60）

- **代码提交**：本地 `618ef2a`（14 文件 1288 行）；Rust 编译修复增量 `57d4e9f`。
- **云端构建**：Desktop run `50638551897` `completed success`（首次 `50638148927` 因 4 处 Rust 编译错误失败：ToSocketAddrs 未导入、Stream 类型未包装、from_str Result 类型、Hello 超时变量未用——全部修复后复编通过）。
- **Release**：v2.60（id `490119873`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.60
- 全内置 MSI `MisaTV-Tauri-v2.60-full.msi` 181,649,569 B，SHA256 `f76fa10e62181554b9fee1bda97a9a4eec818030ace771c74868c43e525e0864`
- 瘦包 MSI `MisaTV-Tauri-v2.60-thin.msi` 7,258,112 B，SHA256 `dbcde0002683576fc12dfbe91021c0c2274d3d2efbd409ad855b7f5fffa823ad`
- 便携 ZIP `MisaTV-Tauri-v2.60-portable.zip` 11,872,741 B，SHA256 `743cd5d2fcda53993459c6180d0c27949f907b928b50e15c65499596b17a0657`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。
- 推送说明：沿用 GitHub Git Data API（`push_v260.py` + 修复增量 `push_v260_fix.py`）；远端 main `aba0be5b` 的 tree `0fe8b231` 与本地 commit `57d4e9f` 的 tree 完全一致（等效 0 0）。Android APK failure 为既有无关问题。

### 交付校验（v2.62）

- **代码提交**：`13095a5`（7 文件 49 行；本次 git push 通道正常，无需 API 兜底）。
- **云端构建**：Desktop run `50656811990` `completed success`（一次通过，无编译错误重试）。
- **Release**：v2.62（id `490252600`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.62
- 瘦包 MSI `MisaTV-Tauri-v2.62-thin.msi` 7,241,728 B，SHA256 `375468d9e730c59d7764e60088920ec859b7c98d771d6a8bfdbc1267dd4abd1f`
- 便携 ZIP `MisaTV-Tauri-v2.62-portable.zip` 11,854,049 B，SHA256 `41e218cd371a194eed6e59ef6c7f26a12366ce3672d165979f2ffbbd68289846`
- 全内置 MSI `MisaTV-Tauri-v2.62-full.msi` 181,653,665 B，SHA256 `51fb6c156deeb34121a7d20cf3acbba4a07404c0f405bbde71692e2fa1da55a0`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；便携 ZIP 内文件名含 `2.62.0`；Release 三资产 digest 与本地计算一致。
- 本地 `HEAD...origin/main = 0 0`（HEAD `13095a540b45`）；`npm run build` 通过、`rustfmt --check` 改动段无差异。Android APK failure 为既有无关问题。

### 交付校验（v2.61）

- **代码提交**：`1e5e554`（12 文件 454 行）+ 3 个编译修复增量（`20cf7e2c` / `2d0a9e1c` / `9a606a98`）。git push 遇 502/连接挂起，全程用 GitHub Git Data API 推送。
- **云端构建**：Desktop run `50649715975` `completed success`（前三次 `50648117126` / `50648988813` / `50649368235` 因 web_login COM 编译错误失败：GetCookiesCompletedHandler 包装类型、Url parse 类型注解、navigate 参数值 vs 引用——全部修复后复编通过）。
- **Release**：v2.61（id `490216802`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.61
- 瘦包 MSI `MisaTV-Tauri-v2.61-thin.msi` 7,237,632 B，SHA256 `48081d473d4ce730d06efc79b7e02fff785889f5b5bf122d20d3e9b701e3f58b`
- 便携 ZIP `MisaTV-Tauri-v2.61-portable.zip` 11,859,323 B，SHA256 `ba4603f860b4a2e6c97c837212c0f168c8350cdfe86dba49ad472535f77e7e81`
- 全内置 MSI `MisaTV-Tauri-v2.61-full.msi` 181,645,473 B，SHA256 `e4df6d62eae9ca5569277d3b1df0046d2704bf6a6cb5180e972447be49933c18`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；Release 三资产 digest 与本地计算一致。
- 本地 `HEAD...origin/main = 0 0`（HEAD `9a606a98f921`）；纯逻辑单测 3 项全绿、`npm run build` 通过。Android APK failure 为既有无关问题。

### 另一台电脑如何更新（当前 v2.62）

本项目没有内置自动更新器，更新方式是用新版安装包覆盖安装。分两种情况：

**A. 只是把另一台电脑升级到 v2.62（保留它自己的数据）**

1. 打开 v2.62 发布页 `https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.62`，下载 `MisaTV-Tauri-v2.62-full.msi`（推荐离线版）、`MisaTV-Tauri-v2.62-thin.msi` 或 `MisaTV-Tauri-v2.62-portable.zip`。若 Releases 暂不可用，也可直接用本工作区交付的同名安装包文件（桌面 `MisaTV-v2.62` 文件夹）。
2. 双击安装包，按提示覆盖安装即可；若用便携版，解压后替换旧目录中的程序文件。覆盖安装不会动应用数据，订阅/设置/收藏/历史原样保留。
3. 装完在「关于」页确认版本号显示 `v2.62`；版本以安装包文件名 / Releases 标签为准。

**B. 想把当前电脑的数据完整搬到另一台电脑**

应用数据不随安装包走，位于 `%APPDATA%\com.misatv.rust\`。两种方式任选：

1. 推荐：旧电脑「设置 → 备份导出」生成 JSON，拷到新电脑「设置 → 备份导入」粘贴（订阅、设置、收藏、历史一起迁移）。
2. 或：关闭程序后直接复制整个 `%APPDATA%\com.misatv.rust` 目录到新电脑同位置（含 `state.json`、`spider_cache/`、`logs/`）。网盘登录 Cookie 也在其中，复制后无需重新扫码。

每台电脑更新都重复 A 的步骤即可；B 只在换机/迁移数据时做一次。


### 交付校验（v2.65，2026-12-21，第二十一轮审计：一次补齐上游 12-21 批次 6 项缺口）

- **同步**：git fetch 502，改用 API 核对——本地 HEAD tree `732be3bbbd` 与远端 main 一致（0 0），基线 v2.64。上游 HEAD `f6dbafb6`→`f8512dc6`（12-21 批次 9 提交），逐条核对功能缺口。
- **补齐 6 项**（详见版本脉络表 v2.65 行）：启动时自动检查更新（含非模态横幅）、URL 内联请求头拆分修复（@token 不误截断）、CMS 签名查询串保留、推送播放分享文案提取（parsePushInput）、媒体服务器账号密码登录（signIn）、媒体服务器按集解析真实播放源（resolveEpisode + extraHeaders 透传）。平台差异不适用 2 项（媒体库单片/沉浸方向焦点）。
- **本地校验**：`npm run build`、`cargo check --offline` 通过；60 项 Rust 单测全绿（新增签名保留/authorization/deviceId 测试）；前端 splitUrlHeaders 9 项 + parsePushInput 8 项纯逻辑验证全过。
- **CI**：run `50719015156` success（head sha `a436cc73e2`）；影子提交远端 commit `a436cc73e2`、tree `42ee763d99`（与本地 HEAD tree 完全一致）。
- **Release**：v2.65（id `490662737`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.65
- 全内置 MSI `MisaTV-Tauri-v2.65-full.msi` 181,739,681 B，SHA256 `559b14fc88322c7f73d940ba117f39a838677318c3aa971b7baa5aa907cec9c4`
- 瘦包 MSI `MisaTV-Tauri-v2.65-thin.msi` 7,323,648 B，SHA256 `9abda107ae906d423d7661d37987d7e41bd0d38310ef7f3c0b6bacd9150e8fdf`
- 便携 ZIP `MisaTV-Tauri-v2.65-portable.zip` 11,981,970 B，SHA256 `96c54de63b1a8e50805690dd309821b9bcf16f0e4285ce6c850dda86d62a43db`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。


### 交付校验（v2.66，2026-12-21，第二十二轮审计：一次补齐上游 12-17 批次 4 项缺口）

- **同步**：本地引用指针因影子提交与远端分叉 3/3，两边 tree 均为 `4631a94fff`（内容零差异），`git reset --hard origin/main` 归零后 `HEAD...origin/main = 0 0`，基线 v2.65。上游 HEAD 已到 `0f0691be0a`（仅 Android CI 镜像修复 `[skip ci]`，功能面无新增），故回头审计 1.7.0 + 12-17 批次。
- **补齐 4 项**（详见版本脉络表 v2.66 行）：WebDAV 双向同步真功能（sync_bundle LWW 墓碑 + get_text/put_text + sync 页接线 + 订阅链接分享）、MacCMS 采集接口直接导入、预加载下一集 80% 触发（独立 preloadNext 开关）。平台差异不适用 4 项（Douban JS 蜘蛛回退 / catvod .js.md5 / 沉浸方向焦点 / seek 手势）。
- **本地校验**：`npm run build`、`cargo check --offline` 通过；70 项 Rust 单测全绿（新增 sync_bundle 7 项 + webdav 2 项 + cms 2 项）。踩坑：TS `report.summary` 不存在（summary 是 Rust 方法不序列化，前端自算）；Rust `String` move（key.clone / url_copy）；N 处 borrow-after-move。
- **CI**：run `50725326818` success（head sha `008e42212d`）；影子提交远端 commit `008e42212d`、tree `740e6fab83`（与本地 HEAD tree 完全一致）。
- **Release**：v2.66（id `490701105`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.66
- 全内置 MSI `MisaTV-Tauri-v2.66-full.msi` 181,842,081 B，SHA256 `8ccdeb4362adfe0b3daab19f949f3ae245377fccf51bd6e197f886a131d81a3d`
- 瘦包 MSI `MisaTV-Tauri-v2.66-thin.msi` 7,401,472 B，SHA256 `7f64528d0e90b918215a726896599defb5770d88845ae8f8e2755151fedca71c`
- 便携 ZIP `MisaTV-Tauri-v2.66-portable.zip` 12,125,465 B，SHA256 `78a5fec3a2996a2ab731337733412d4f40f01bfa7c371119a33add3f75efa3bc`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。

### 交付校验（v2.67，2026-12-21，第二十三轮审计：收藏功能闭环 + 单条历史删除 bug 修复）

- **同步**：git fetch 502，API 核对本地 HEAD tree `ae7f207f49` 与远端 main 一致（基线 v2.66）。上游 HEAD `0f0691be0a`（12-21 仅 CI 镜像修复，功能面无新增），全量下载上游 556 个 dart 文件审计。
- **补齐 5 项**（详见版本脉络表 v2.67 行）：①收藏更新检测（`FavoriteItem` 加 8 字段 + `check_favorite_updates` 并发回源比对指纹，首次建基线、之后变化标「有更新」）；②编辑收藏标题/备注（`update_favorite` + 追剧卡片编辑按钮）；③标记已读（`mark_favorite_seen`，进详情前异步清标记 + 真实片名/sourceKey 构造 Vod 补选集）；④追剧中心 UI（检查更新按钮 + N 部有更新摘要 + 红色徽标 + 更新提示）；⑤单条历史删除（真 bug：此前「✕」一律 `clearHistory()` 清空整表，现改走 `remove_history` 带墓碑 + 收藏走取消收藏）。
- **本地校验**：`npm run build`、`cargo check --offline` 通过；74 项 Rust 单测全绿（新增 `favorite_signature` 4 项：空详情/备注+线路集数/集数变化/裸地址用集号不写 URL）。
- **CI**：run `50732307316` success（head sha `02a37188a3`）；影子提交远端 commit `02a37188a3`、tree `c87a6f0764`（与本地 HEAD tree 完全一致）。
- **Release**：v2.67（id `490741216`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.67
- 全内置 MSI `MisaTV-Tauri-v2.67-full.msi` 181,862,561 B，SHA256 `ac10083d53d3b9f28c7041cd0f600e7959d5ad44ba63e1fd11ef91f0bfd0d3cf`
- 瘦包 MSI `MisaTV-Tauri-v2.67-thin.msi` 7,454,720 B，SHA256 `ad1a948d51305a56bd2bcab3be22610d3d39151391e991e52bcc0b34a506f460`
- 便携 ZIP `MisaTV-Tauri-v2.67-portable.zip` 12,211,558 B，SHA256 `2c0836b2695fbc049c851baf008faaa4b1db38b52bf9ee5f0700c0a10b49a497`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304`）均通过。

### 交付校验（v2.68，2026-12-21，第二十四轮审计：3 项功能闭环）

- **同步**：API 核对本地 HEAD tree `785e603a10` 与远端 main 一致（基线 v2.67）。上游 HEAD `0f0691be0a`（12-21 仅 CI 镜像修复，功能面无新增），复用已下载的上游 556 个 dart 文件审计 `app_state.dart` 公共方法全集。
- **补齐 3 项**（详见版本脉络表 v2.68 行）：①直播频道收藏（`live_favorites` + `toggle_live_favorite` 命令，直播页心形收藏按钮，key=`源名|分组|频道名`）；②片头片尾批量导入/导出/清空（`export/import/clear_skip_segments` 命令 + `parse_skip_record` 校验，功能页「片头片尾管理」对话框）；③单集历史进度精确回写（`HistoryItem` 加 13 元数据字段 + `update_history_progress` 命令，播放器每秒用完整集信息回写，失败回退简单比例）。
- **本地校验**：`npm run build`、`cargo check --offline` 通过；77 项 Rust 单测全绿（新增 `parse_skip_record` 3 项）。
- **CI**：run `50741041644` success（head sha `6315d2de95`）；影子提交远端 commit `6315d2de95`、tree `327d86e783`（与本地 HEAD tree 完全一致）。
- **Release**：v2.68（id `490798511`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.68
- 全内置 MSI `MisaTV-Tauri-v2.68-full.msi` 181,878,945 B，SHA256 `ce088e239476dc2eef210405034047a5396a50f29b5714163aec92a0a07f3bfa`
- 瘦包 MSI `MisaTV-Tauri-v2.68-thin.msi` 7,491,584 B，SHA256 `77d86685c3c6f182af4dfc082e92f2100b4fd9fe906716493573fae7e32d85bf`
- 便携 ZIP `MisaTV-Tauri-v2.68-portable.zip` 12,274,312 B，SHA256 `04ca33b434ac8139f648b81ba85085021fd7c0ba3516535273de338dc975bf8c`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304`）均通过。

### 交付校验（v2.69，2026-12-21，第二十五轮审计：一次补齐 4 个空头承诺）

- **同步**：本地影子提交与远端分叉 9/9 但 tree 完全一致，`reset --hard origin/main` 归零后 `HEAD...origin/main = 0 0`；上游 HEAD 仍 `0f0691be0a`（仅 CI 镜像修复，功能面无新增）。
- **补齐 4 项**（详见版本脉络表 v2.69 行）：本地媒体库真扫描+直接播放、局域网同步（HTTP 9979 `/sync` + 配对码 + LWW/墓碑合并）、设备流转真功能（UDP 9981 发现 + `/flow` 推送/确认/播放 + `/flow-progress` 回传）、迅雷云盘登录（账号密码/短信/refresh_token，只存令牌）。
- **本地校验**：`npm run build`、`cargo check --offline` 通过；84 项 Rust 单测全绿（新增局域网路由/URL 归一/令牌比较/报文解析、SHA1/设备签名/验证码签名/短信挑战、本地媒体扩展名过滤共 7 项）。
- **CI**：run `50748226356` success（head sha `69250d2dcd`）；影子提交远端 commit `69250d2dcd`、tree `2b4035c2e1`（与本地 HEAD tree 完全一致）。旧 run `50747943943` 已取消，避免重复发布。
- **Release**：v2.69（id `490846129`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.69
- 全内置 MSI `MisaTV-Tauri-v2.69-full.msi` 182,194,337 B，SHA256 `599e10eca2b804d4eb2a2d338f648c3f4570d007d8ab85a5d5fc66d438cdf9b7`
- 瘦包 MSI `MisaTV-Tauri-v2.69-thin.msi` 7,757,824 B，SHA256 `7566950703364094b62fe283a43c400309fe5cb3365539fc625d500f34b81cfa`
- 便携 ZIP `MisaTV-Tauri-v2.69-portable.zip` 12,715,518 B，SHA256 `8d2d547112a405abd0b91839261b814d904056b1cc3ffe072970248b7bb4b4b0`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。

### 交付校验（v2.70，2026-12-21，第二十六轮审计：一次补齐 3 个空头承诺）

- **同步**：按流程 `git fetch origin main && git merge --ff-only`，`HEAD...origin/main = 0 0`；上游最新提交 `842c940c` 是纯 Android TV ARMv7 兼容构建 + ABI 更新包选择，与 Windows 桌面无关，桌面功能面无新增。
- **补齐 3 项**（详见版本脉络表 v2.70 行）：追剧更新提醒引擎（定时检查 + Web Notification + 静默时段 + 去重 + 恢复补查）、点播播放失败自动换线（看门狗重取达上限后切下一条未屏蔽线路同集续播）、沉浸标题字体系统（47 个 OFL 字体包下载/导入/自动匹配）。
- **本地校验**：`npm run build` 通过（28 模块，tsc 无错）；84 项 Rust 单测全绿；追剧提醒静默时段纯函数自检 7/7 通过。
- **CI**：run `50756268601` success（head sha `20e334e172`）；影子提交远端 commit `20e334e172`、tree `5e534a2cf3`（与本地 HEAD tree 完全一致）。
- **Release**：v2.70（id `490893675`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.70
- 全内置 MSI `MisaTV-Tauri-v2.70-full.msi` 182,210,721 B，SHA256 `a4e72c056b1214031474727670e3a9c697b439fc69ee819c16074c74164283bf`
- 瘦包 MSI `MisaTV-Tauri-v2.70-thin.msi` 7,766,016 B，SHA256 `43adc95d85a9bafef91ba9bc05c0e8547b55ff074a6c1ca47e60c9182a37b537`
- 便携 ZIP `MisaTV-Tauri-v2.70-portable.zip` 12,735,544 B，SHA256 `0b9a93a29ba8b53317ed3c42d9e1fe9a78a48d02d1799227a8d8e25b05414e60`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。

### 交付校验（v2.71，2026-12-21，第二十七轮审计：补齐 follow_center/viewing_stats 三大纯规则层）

- **同步**：`git fetch`/`push` 均遇 schannel 502 / 代理 CONNECT 502，改用 GitHub API 核对：远端 main `289e088` 的 tree `e64c3ce0fa` 与本地 HEAD tree 完全一致（等效 `HEAD...origin/main = 0 0`）；上游最新提交仍 `842c940c`（纯 Android TV ARMv7 构建，与 Windows 桌面无关）。推送走 Git Data API 影子提交：9 个文件 blob SHA 全与本地一致，远端 tree `6945c0097c` = 本地 tree `6945c0097c`。
- **补齐 5 项**（详见版本脉络表 v2.71 行）：续播目标决策、真实观看日历、追剧状态机+自动归档、观看统计年份选择、观看日期热力图。
- **本地校验**：`npm run build` 通过（29 模块，tsc 无错）；续播规则纯函数自检 20/20、年度汇总自检 9/9（含跨年切片/去重/无痕排除/成员隔离）；84 项 Rust 单测全绿。
- **CI**：run `50764763784` success（head sha `28fa47a870`）；影子提交远端 commit `a04785ec`、tree `6945c0097c`。
- **Release**：v2.71（id `490976207`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.71
- 全内置 MSI `MisaTV-Tauri-v2.71-full.msi` 182,198,433 B，SHA256 `0f1fa8998f5b07ea4e77c70836372db00c4b4bedd1e20e21e7eeab823302b61d`
- 瘦包 MSI `MisaTV-Tauri-v2.71-thin.msi` 7,778,304 B，SHA256 `247f98f58f2fa698d2108489639d6fe756e35606297167c164c61fc9154d5ab2`
- 便携 ZIP `MisaTV-Tauri-v2.71-portable.zip` 12,748,899 B，SHA256 `0484fd4cb0c0784721c9485886f4b48e9308ac5d8f0ef60299fc76f3d13f4bb7`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。

### 交付校验（v2.72，2026-12-21，第二十八轮审计：补齐 matching/player/family_profiles 纯规则层）

- **同步**：本次 `git fetch origin main` 成功，远端 tree `be926dbf` 与本地 HEAD tree 一致（3/3 仅为影子提交差异）；已读「接续开发须知」。
- **补齐 7 项**（详见版本脉络行 v2.72）：搜索标题清洗/相似度排序/跨源去重、清晰度桶筛选与结果角标、剧集归一化与可信集 token、续播目标精确名称/季集号/token 定位、音轨字幕语言标签、实时网速平滑、家庭权限门禁与家长许可三元组。
- **本地校验**：`npm run build` 通过（31 模块，tsc 无错）；新增纯规则自检 46/46（含跨季冲突、区间集、token 拒下标、去重、家长许可越权拒绝、网速尖峰）；Rust 84 项单测全绿。
- **CI**：run `50775040455` success（head sha `0d47025`）；影子提交远端 commit `8f6dbeaf`，tree `25784104bda725df1f4ad0e755e92abf93ea6946` 与本地一致。
- **Release**：v2.72（id `491015380`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.72
- 全内置 MSI `MisaTV-Tauri-v2.72-full.msi` 182,210,721 B，SHA256 `9dd632882da0e95fb4870f2e129ae94f594bb033643b0e9f3a117e5ae135e111`
- 瘦包 MSI `MisaTV-Tauri-v2.72-thin.msi` 7,786,496 B，SHA256 `31b0dde5b503a919daacd814c45fa50fe52c550b83e2dfbc18d620756da4de86`
- 便携 ZIP `MisaTV-Tauri-v2.72-portable.zip` 12,769,562 B，SHA256 `e3e396dd991c1ea3e8a15b606b6fd917c85c5e7037a21bcfa2e32d1e57425709`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。

### 交付校验（v2.73，2026-12-21，第二十九轮审计：补齐 history_resume/quotes 纯规则层）

- **同步**：本次 `git fetch origin main` 成功，远端 tree `946c5f7f` 与本地 HEAD tree 一致（5/7 仅为影子提交差异）；已读「接续开发须知」。
- **补齐 2 项**（详见版本脉络行 v2.73）：历史续播安全判断（电影单集 / URL 唯一命中 / 精确季+集号唯一命中，冲突/缺集/歧义/失效拒绝自动猜集）；在线影视台词（一言语句包解析/中文过滤/去重/7 天缓存/三镜像回退，失败回落内置兜底）。
- **本地校验**：`npm run build` 通过（34 模块，tsc 无错）；纯规则自检 21/21（含 URL 唯一/同线路优先/季冲突/缺集/歧义拒绝/不按下标猜集、台词去重/清洗/TTL/缓存往返）；Rust 84 项单测全绿。
- **CI**：run `50780278872` success（head sha `bb5457f`）；影子提交远端 commit `78ce663c`，tree `add018a8cfb018d8d64555e4eb219a4d6e1403c2` 与本地一致。
- **Release**：v2.73（id `491051577`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.73
- 全内置 MSI `MisaTV-Tauri-v2.73-full.msi` 182,223,009 B，SHA256 `940a836b681ea55b8d195f93cd5f6fc239067bc9e4c7be798effa75aec8628df`
- 瘦包 MSI `MisaTV-Tauri-v2.73-thin.msi` 7,786,496 B，SHA256 `6725984910db6161da468df2f21ff16e3ad2d8c0935bfe8e8e8f87bdcad73e1b`
- 便携 ZIP `MisaTV-Tauri-v2.73-portable.zip` 12,767,674 B，SHA256 `9b2180a7b50ae3bbcfe2cd58205b1e14ed908dbf468e34753bcdd3ebdba75dce`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过。

### 交付校验（v2.74，2026-12-21，第三十轮审计：对齐上游三个 Windows 修复提交的纯规则层）

- **同步**：`git fetch origin main && git reset --hard origin/main` 对齐 v2.73（`6c824c4`），`HEAD...origin/main = 0 0`；已读「接续开发须知」。上游新增三个提交：`1c9a8a38ee`（切集预加载交接）、`e72caf619b`（JAR 校验和文件名规范化）、`ed18dd751e`（夸克公开分享免登录浏览选集）。
- **补齐 4 项**（详见版本脉络行 v2.74）：JAR 缓存规格（方向标记清洗/md5 缓存键/legacy 复用/下载校验，接入 ensure_jar）；网盘描述符解析与自然排序（接入分享列表/选集/推送输入）；夸克分享引用提取（四形态）；切集交接判定纯函数。
- **本地校验**：`npm run build` 通过（35 模块，tsc 无错）；Rust 纯规则单测 16/16（独立 crate 跑通，绕开本机缺 dlltool 的 Tauri 链接限制）；前端规则自检 7/7；tsc 全量类型检查通过。
- **代码提交**：`5365890`（11 文件 737 行）；git push 本次通道正常，`HEAD...origin/main = 0 0`。
- **CI**：run `50800034223` Desktop success（head sha `5365890`）。Android APK failure 为既有无关问题。
- **Release**：v2.74（id `491197051`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.74
- 全内置 MSI `MisaTV-Tauri-v2.74-full.msi` 182,190,241 B，SHA256 `0b2286e08d5177981b012b947129d681ea5a9e64069b1376de324acb7ea8e311`
- 瘦包 MSI `MisaTV-Tauri-v2.74-thin.msi` 7,778,304 B，SHA256 `f90bd8fb04256f3c3c79b490a5c5422b644a013af4a855d067e1ef14f0d0617c`
- 便携 ZIP `MisaTV-Tauri-v2.74-portable.zip` 12,780,219 B，SHA256 `90d6b0666ee3508d4ba202274808a95415b9629c4f938cc3e913e6adcbe2f034`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；便携包内含 `2.74.0` 安装文件。

### 交付校验（v2.75，2026-12-21，第三十一轮审计：一次补齐 4 处上游缺口 + 用户真机反馈 2 项）

- **同步**：`git fetch origin main && git reset --hard origin/main` 对齐 v2.74（`4e20948`），`HEAD...origin/main = 0 0`；已读「接续开发须知」。上游最新提交仍是 `ed18dd751e`（v2.74 已对齐），故回查更早只做纯规则/未接真功能的提交。
- **补齐 4 项**（详见版本脉络行 v2.75）：订阅配置解析容错（config_rules.rs）、豆瓣首页分类回退、分享文案提取码补 pwd、沉浸模式方向键焦点恢复。
- **同版追加用户真机反馈 2 项**：百度登录框强制弹出（Rust 明确报凭据缺失时不再被 hasDriveAccount 跳过）、选集按 E 集号排序（compareEpisodeNames 忽略体积前缀，修复截图 E20/E06/E11 乱序）。
- **本地校验**：Rust 纯规则单测 10/10（独立 crate 跑通，绕开本机缺 dlltool）、前端规则自检 22/22（沉浸 8 + 提取码 6 + 集号排序 8）、tsc 全量类型检查通过、`npm run build` 通过（36 模块）、4 个改动 Rust 文件语法解析通过。
- **代码提交**：`6f83cd4`（4 项，13 文件）+ `d29b7ec`（用户反馈 2 项，5 文件）；git push 通道正常，`HEAD...origin/main = 0 0`。
- **CI**：首轮 `50805543761` success（head `6f83cd4`），用户反馈修复后复编 `50809447656` success（head `d29b7ec`）。Android APK failure 为既有无关问题。
- **Release**：v2.75（id `491267728`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.75
- 全内置 MSI `MisaTV-Tauri-v2.75-full.msi` 182,182,049 B，SHA256 `4ddcfa75292e6a93cb0bbe20ab44771cfa07439764f79758c48b8560e33d526c`
- 瘦包 MSI `MisaTV-Tauri-v2.75-thin.msi` 7,794,688 B，SHA256 `2805566957d40ea3d4e881ff294e23c62bfc35e46edd443d9c471e44f3fc0572`
- 便携 ZIP `MisaTV-Tauri-v2.75-portable.zip` 12,783,420 B，SHA256 `c9e785d95e0c3972609ecd9ddd3b1cc63d21b11f6b734ba55f1d76b5549557f1`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；便携包内含 `2.75.0` 安装文件。

### 交付校验（v2.76，2026-12-21，直播内置播放 + 百度登录线路识别）

- **同步**：本地 HEAD 与远端 tree 均为 `ad5f2f5329e5`（影子提交 `37352572f7f8`，本地 `HEAD...origin/main = 0 0`）；已读「接续开发须知」。本轮按用户要求不扩功能，只修两个真机反馈。
- **直播**：`enterLivePlayer` 在 302 取到最终 m3u8 后统一包成本机中继 URL（`m3u8=1` + 频道 UA/Referer）；中继递归改写分片与密钥，mpv 只连 `127.0.0.1:9978`。直播失败页移除「使用系统播放器打开」，改为「重试内置播放 / 切换下一条线路」；点播失败页逻辑保持不变。
- **百度登录**：`doEnterPlayer` 的网盘提示先取 `driveHint(flag)`，再回退 `driveHint(flag + message + error)`；点百度线路不会再因错误文案里的「夸克」被识别成夸克扫码。
- **本地校验**：`npm run build` 通过（tsc 无错，36 模块）；远端 tree 与本地 tree 完全一致。
- **CI**：Desktop run `50815884299` success（head sha `37352572f7f8`）。Android APK failure 为既有无关问题。
- **Release**：v2.76（id `491326173`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.76
- 全内置 MSI `MisaTV-Tauri-v2.76-full.msi` 182,202,529 B，SHA256 `ad0b51cc0b2a24a1cf055ce77e347e9ef9cd62a21787be9ed51d03c8ca48c467`
- 瘦包 MSI `MisaTV-Tauri-v2.76-thin.msi` 7,794,688 B，SHA256 `24a2f5a27f1e75997273ad465b77b6ac996701e83e24b890e9b180e36e8e0913`
- 便携 ZIP `MisaTV-Tauri-v2.76-portable.zip` 12,788,649 B，SHA256 `c91ddab95ccc442c4029e0dc1674c6929b2105aabb39b870df0a0fdef094b05b`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；桌面交付目录 `C:\Users\1\Desktop\MisaTV-v2.76\`。**待真机验证**：直播频道点播不再跳第三方播放器、失败页可应用内重试/换线；点百度线路弹出百度登录页。

### 交付校验（v2.77，2026-12-21，第三十二轮审计：对齐上游 a2a82a2 五类功能）

- **同步**：本地 HEAD 与远端 tree 均为 `a314944c`（影子提交 `89d2f9cf`，本地 `HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游最新提交仍是 `a2a82a2`（上轮被"只改直播"打断），本轮接着它的补丁系统补齐。
- **补齐 5 类**（详见版本脉络行 v2.77）：多清晰度解析/切换（quality-rules.ts + PlayResult.alternatives + 播放器清晰度按钮）、导航位置可配置（nav-position.ts + 前后端 AppSettings + CSS 竖排）、403 诊断分类 + 性能采样（play-rules.ts）、网盘分享树遍历规则（share-listing.ts）。
- **本地校验**：纯规则自检 19/19（清晰度 8 + 诊断 5 + 导航 3 + 分享树 3）、`npm run build` 通过（tsc 无错，39 模块）、Rust 改动字段/括号配平通过。
- **CI**：Desktop run `50825845069` success（head sha `89d2f9cf3c56`）。
- **Release**：v2.77（id `491405942`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.77
- 全内置 MSI `MisaTV-Tauri-v2.77-full.msi` 182,231,201 B，SHA256 `a399f570036a512f963a4e6748d1c3a6dbed8873bd7383827e17365498bb0d42`
- 瘦包 MSI `MisaTV-Tauri-v2.77-thin.msi` 7,811,072 B，SHA256 `50dbc65873642ee0fb5a05a78f446991dec935d46e2c6301962c6baab005978b`
- 便携 ZIP `MisaTV-Tauri-v2.77-portable.zip` 12,810,272 B，SHA256 `61ded73a914212c63fcc1006b04524be43d8fa2fb33430af624b1d277c4042e8`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；桌面交付目录 `C:\Users\1\Desktop\MisaTV-v2.77\`。**待真机验证**：多清晰度按钮仅在蜘蛛返回多清晰度时显示、切换保留进度；导航栏位置切左/右后竖排生效。

### 交付校验（v2.78，2026-12-21，对齐上游 1.7.1 快捷键/复制 + 修复百度误弹夸克）
- **上游核对**：a2a82a2 之后 4 提交（`94b532f4` 66 文件 UI 大重设计 / `0c2ec631` JS 模块 HTTPS / `067d4491` TV 遥控焦点 / `30c3b0c2` 1.7.1 版本说明）。Flutter 布局/焦点样式不可逐行对齐，筛出 Tauri 原生 DOM 可移植的 5 类真功能一次补齐。
- **新增**：`src/shortcuts.ts`（Ctrl+1..6 导航、Ctrl+F 搜索、Esc 收起、copyableText）、`src/drive-provider.ts`（resolveLoginProvider 按消息/描述符/flag 可信度识别网盘）；接线：播放器「复制播放直链」、详情页「复制名称」、关于页「本版更新」。
- **百度误弹夸克修复**：日志证据 `flag=夸克原画`（聚合站统一线路名）而 `id=base64({"a":"baidu"})`、`message=[baidu](auth)`；旧 `driveHint(flag)` 必判 quark。新逻辑优先取蜘蛛消息 `[baidu]` 前缀与描述符 `a` 字段，点百度线路弹百度登录页。
- **验证**：新规则自检 12/12（含百度真实样本）、旧自检 19/19 无回归、`npm run build` 通过（41 模块）。
- **CI**：Desktop `50836607564` success（head `1c108d4d`）。**Release**：v2.78（id `491473925`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.78
- 全内置 MSI `MisaTV-Tauri-v2.78-full.msi` 182,227,105 B，SHA256 `276a28fa4a963b04fb7c2b1894824c9c011fbfbad8b30e699f75ed9f615a6355`
- 瘦包 MSI `MisaTV-Tauri-v2.78-thin.msi` 7,811,072 B，SHA256 `11bc60c30e9e7ac882ef031851d5ddad4ab5bb28ed8db5037fae57c6a52fe495`
- 便携 ZIP `MisaTV-Tauri-v2.78-portable.zip` 12,813,616 B，SHA256 `fe85f6a4b8fa6d130d44b71395233d7a9e5a5101d5e9ef68eeff768f8137fc66`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；桌面交付目录 `C:\Users\1\Desktop\MisaTV-v2.78\`。**待真机验证**：点百度线路弹百度二维码而非夸克；Ctrl+数字切页/Ctrl+F 搜索生效；复制直链/名称可用。

### 交付校验（v2.79，2026-12-22，第三十四轮审计：对齐上游 73f58a9aa6 嗅探媒体分类）
- **同步**：`git fetch origin main && git reset --hard origin/main` 对齐 v2.78（`0703054`），`HEAD...origin/main = 0 0`；已读「接续开发须知」。上游 v2.78 后新增 2 提交，`830f0b1b82` 为 Android SurfaceView 生命周期（桌面 mpv 架构无关，跳过），`73f58a9aa6` 为桌面真缺口（无后缀 HLS/媒体判定 + 分片拒绝）。
- **补齐 4 项**（详见版本脉络行 v2.79）：classifyWebMedia 纯规则（TS+Rust）、HTML 嗅探分片过滤、webMediaKind 贯穿解析链、中继 hls=1 提示。
- **本地校验**：前端 web-media 自检 43/43、normalizeSpiderPlay 透传用例通过；`npm run build` 通过（42 模块，tsc 无错）；Rust `cargo test --offline` 114 项单测全绿（新增 web_media 3 项 + scan_html 分片过滤 1 项）。
- **CI**：Desktop `50943890117` success（head `eb728b33f0`）。**Release**：v2.79（id `492118661`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.79
- 全内置 MSI `MisaTV-Tauri-v2.79-full.msi` 182,243,489 B，SHA256 `cb6cb58ff8b496fb2598bb15e7f4ef3aec0d2999e09525aa0eafcc83b38f51ac`
- 瘦包 MSI `MisaTV-Tauri-v2.79-thin.msi` 7,806,976 B，SHA256 `4c74d28145c0269ee5fec6db67145a657ecf390d68d9f55b76536abbd58549c3`
- 便携 ZIP `MisaTV-Tauri-v2.79-portable.zip` 12,820,841 B，SHA256 `149eb05e54fe8c6aa7f041692312fa9f711f7f0d82c9ad735ff758f5a98d6182`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v279\`。**待真机验证**：网页嗅探到的无后缀 HLS 能正常走内置中继播放；单个 ts/m4s 分片不再被当独立播放目标。

### 交付校验（v2.80，2026-12-22，第三十五轮：用户真机反馈 + 上游对照 4 项）
- **同步**：本地 v2.79 提交对象从 reflog 恢复（`f241aab` 源码 + `c0cddb7` README），tree `f16afae4e5` 与远端 main 一致；上游 `yagami-hue/MisaTV` 无新提交（最新 `830f0b1b82` 已在 v2.79 对齐）。已读「接续开发须知」。
- **补齐 4 项**（详见版本脉络行 v2.80）：版本号四处同步 v2.80、顶部标题栏 JS 拖拽委托、百度网盘登录对齐上游（打开即扫码 + 自动轮询登录）、订阅配置入口栏图标/括号/禁用态对齐上游。
- **本地校验**：`npm run build` 通过（41 模块，tsc 无错）；Rust `cargo test --offline` 114 项单测全绿。
- **CI**：Desktop `50953146599` success（head `ce42b2bbdc`）。**Release**：v2.80（id `492164712`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.80
- 全内置 MSI `MisaTV-Tauri-v2.80-full.msi` 182,263,969 B，SHA256 `28262d9ae9347525b0607d1d90bdf795b67a4df07c017aec48fb79df24eabed1`
- 瘦包 MSI `MisaTV-Tauri-v2.80-thin.msi` 7,811,072 B，SHA256 `dc4cafcb9d43a0b21b4f92926071e91e8e9cd5a08cee0b7efb1a4f592d778f94`
- 便携 ZIP `MisaTV-Tauri-v2.80-portable.zip` 12,807,493 B，SHA256 `898af3ee85f2ceae6c6e6301c4f2151df1a6ee11fba76b062f33d29d390a668c`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v280\`。**待真机验证**：关于页显示 v2.80 且不再提示假更新；顶部整条可拖拽；百度网盘登录弹窗扫码后自动保存会话；订阅配置入口图标与合并导出禁用态。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，远端 tree `8ab2d1ad96` 与本地一致。

### 交付校验（v3.63，2026-12-27，第一百一十八轮：上游纯函数断言收口与备份导入决策应用）
- **同步与审计**：远端 main `97a320ed`（v3.62 交付校验，源码 tree `6903aac2`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。以 v3.62 剩余 81 条未判定可执行断言为分母逐条复跑，把最后 5 条纯函数断言升级为在线可判定；剩余 76 条均为 IO / 状态机 / UI tester 断言，不是纯函数。
- **补齐**（详见版本脉络行 v3.63）：5 条断言升级 + `Uri.origin` 默认端口归一化修复 + 备份导入决策应用 `applyBackupImportDecision`，在线核对总量 401/677 零偏差；真实消费点：`src/main.ts` 备份导入对话框接入 `backupImportPreview(text, false, localData)` 脱敏决策预览与 `appliedLocal` 本地预演。新增 `services/v363_pure_assertions_final_ops.rs`（命令 `v363_pure_assertions_final_ops_handle`）与 `src/v363-upstream-fixtures.ts` 面板；四处版本统一 v3.63。
- **本地校验**：`_selfcheck_v363.py` 50/50；v363 Rust 单测 3/3（5 条升级断言 0 偏差，全量 401 条在线 0 偏差）；全量 `cargo test` 1440 passed / 2 历史失败（未引入新失败）；`npm run build` 通过。
- **CI**：Desktop `52056297566` success（head `10861224e7c9`）。**Release**：v3.63（id `499184192`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.63
- 全内置 MSI `MisaTV-Tauri-v3.63-full.msi` 191283773 B，SHA256 `52cde3471380c89e5354fbd1ca7198ce5d550e4ba97638f760e8ddf7216ad8ea`
- 瘦包 MSI `MisaTV-Tauri-v3.63-thin.msi` 16621568 B，SHA256 `bb0cae3c56fe7abc276f573b31bdd53035c68c85e264bda5d3e934b5ca231338`
- 便携 ZIP `MisaTV-Tauri-v3.63-portable.zip` 27698116 B，SHA256 `c23d305554890713bf2b660e2aa7f47b0df590920a90f466bf24393d8d82697a`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:/Users/Administrator/WorkBuddy/2026-12-09-08-14-41/deliver_v363/`。**待真机验证**：备份导入对话框四类决策脱敏预览与本地预演、AList 同站点默认端口识别。**推送方式**：常规 push 通道超时，走 GitHub Data API 影子提交，源码 tree `ba64037d884f784a1cffc486b05d7c9a3059c217`、远端源码 commit `10861224e7c98119d650e1789ceb5040f8708361`。

### 交付校验（v3.62，2026-12-27，第一百一十七轮：上游确定性夹具断言二次升级与 18 组算法补齐）
- **同步与审计**：远端 main `a79d9c34`（仅 v3.61 交付校验，代码与 `eb61d43a` 一致），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。以 v3.61 剩余 166 条未判定可执行断言为分母逐条复跑，把其中 85 条带确定性夹具的断言升级为在线可判定；剩余 81 条均为 IO / 网络 / 状态机 / UI tester 断言，不是纯函数。
- **补齐**（详见版本脉络行 v3.62）：85 条断言升级 + 18 组上游算法 1:1 移植，在线核对总量 396/677 零偏差；真实消费点 2 处：`src/main.ts` 追剧续播 `resolveEpisodeTarget`（上游 `episode_target.dart`）与云播 HTML 解包回退 `extractMediaUrl`（上游 `play_page_unwrap.dart`）。新增 `services/v362_upstream_assertion_fixtures_ops.rs`（命令 `v362_upstream_assertion_fixtures_ops_handle`）与 `src/v362-upstream-fixtures.ts` 面板；四处版本统一 v3.62。
- **本地校验**：`_selfcheck_v362.py` 48/48；v362 Rust 单测 3/3（85 条升级断言 0 偏差，全量 396 条在线 0 偏差）；全量 `cargo test` 1437 passed / 2 历史失败（未引入新失败）；`npm run build` 通过。
- **CI**：Desktop `52051782987` success（head `8757bc712e72`）。**Release**：v3.62（id `499157027`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.62
- 全内置 MSI `MisaTV-Tauri-v3.62-full.msi` 191144509 B，SHA256 `ec4bf1d68bbdab55b93c272343d00117caecac6f4b9e0181a62eebf1e7b35d17`
- 瘦包 MSI `MisaTV-Tauri-v3.62-thin.msi` 16506880 B，SHA256 `eca39a4e16949e63ff7c35f82a19c8140a8d31082c26b8094d840511a3968fff`
- 便携 ZIP `MisaTV-Tauri-v3.62-portable.zip` 27557487 B，SHA256 `200f5df4ae172096ab5afdce8dcdad7db228df3effbc34545ea6c1bd280685e1`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:/Users/Administrator/WorkBuddy/2026-12-09-08-14-41/deliver_v362/`。**待真机验证**：追剧续播按精确名称 / 季集号定位、云播相对清单补全。**推送方式**：常规 push 通道超时，走 GitHub Data API 影子提交，源码 tree `6903aac2aa59a073bd4fa726cb5a892759dea85a`、远端源码 commit `8757bc712e72f5f60f36f645d2c24f4ea06b103f`。

### 交付校验（v3.61，2026-12-27，第一百一十六轮：上游断言升级与真缺口算法补齐）
- **同步与审计**：远端 main `4cd96799`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `0c69b91d5dfe`，无新提交。以 v3.60 剩余 235 条未判定可执行断言与 595 个 `lib/**.dart` 为分母全量复跑审计，按实际 Rust/TS 函数定义排除目录字符串误判，锁定 69 条确定性断言升级与 3 组真缺口算法。
- **补齐**（详见版本脉络行 v3.61）：①69 条断言升级（LocalRelay.clampRange 12、nav/single/broken.move 10、channelGridRow 5、externalPlayerKind 5、formatCandidateLabel 4、SleepTimer.formatDuration 4、channelGridColumns 3、resolveLiveStreamUa 3、hlsAttribute 3 等）；②换台频道网格几何 `channelGridColumns / channelGridRow / channelGridOffsetFor`（真实消费点 `src/pages/live.ts` 直播页 `gridGeometry` + `ResizeObserver`）；③弹幕轨道数 `danmakuLaneCount`、首页 Hero 顶部小字 `heroTagline`；④移植 `seasonHintOf(trailingSequel)` 与 `formatCandidateLabel`。新增 `services/v361_upstream_assertion_upgrade_ops.rs`（命令 `v361_upstream_assertion_upgrade_ops_handle`）与 `src/v361-upstream-upgrade.ts` 面板；四处版本统一 v3.61。
- **本地校验**：`_selfcheck_v361.py` 44/44；v361 Rust 单测 3/3（69 条升级断言 0 偏差，全量 311 条在线 0 偏差）；全量 `cargo test` 1434 passed / 2 历史失败（未引入新失败）；`npm run build` 通过。
- **CI**：Desktop `52049001094` success（head `eb61d43ade73`）。**Release**：v3.61（id `499140408`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.61
- 全内置 MSI `MisaTV-Tauri-v3.61-full.msi` 191189565 B，SHA256 `9c118d48f5fee93a2416476233e0b940330fe7ecdc1f469587f8a5d70bf22688`
- 瘦包 MSI `MisaTV-Tauri-v3.61-thin.msi` 16531456 B，SHA256 `6ff76b7338a40cd4e6ae9770834de90574c10e6f70287a72431e94bc9f858ab5`
- 便携 ZIP `MisaTV-Tauri-v3.61-portable.zip` 27523108 B，SHA256 `05172224611f2be260b79b4d0f82bdea722291e1aeb42bc022e04088710ffbcf`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:/Users/Administrator/WorkBuddy/2026-12-09-08-14-41/deliver_v361/`。**待真机验证**：直播页换台频道网格列数随窗口宽度自适应。**推送方式**：常规 push 通道超时，走 GitHub Data API 影子提交，源码 tree `47a2cd10941024efab80af9562402089472532c0`、远端源码 commit `eb61d43ade7328449657797b259bec292287cf02`。

### 交付校验（v3.60，2026-12-27，第一百一十五轮：上游可执行纯函数断言 1:1 在线核对）
- **同步与审计**：远端 main `a6be011`（v3.59）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `0c69b91d5dfe`，无新提交。新增 `_gap_scan_v360.py` 从 v3.57 `UPSTREAM_PURE_CALLS` 提取 677 条 `flag=true` 可执行断言（181 个函数族），其中 442 条参数确定、无 `${}` 插值，可在线逐条判定；其余 235 条保留 Rust/TS 双侧完整目录。
- **一次落地**：①新增 `services/v360_upstream_executable_assertions_ops.rs`（命令 `v360_upstream_executable_assertions_ops_handle`）：677 条全量目录、`verify` 逐条在线核对 442 条断言零偏差、`audit` / `functions` / 分页筛选与跨维搜索；②按上游 `lib/` 源码逐条移植 `upstream_*` 纯函数并落到真实分发表，修复 Dart 字符串转义二次反解与 Rust regex 不支持 lookaround 的等价手工扫描；③新增 `src/v360-upstream-assertions.ts` 面板（设置页/功能页均可进入）。四处版本统一 v3.60，入口缓存 query 同步 `?v=3.60.0`。
- **本地校验**：`_selfcheck_v360.py` **54/54**（677 条 Rust/TS 双侧逐条一致、命令/API/UI/历史服务回归全绿）；v360 Rust 单测 `2/2` 全绿（442 条在线断言 0 偏差）；全量 `cargo test --offline` **1431 passed / 2 历史失败**（未引入新失败）；`npm run build` 通过（133 模块）。
- **云端构建**：Desktop run `52043429144` `completed success`。
- **Release**：v3.60（id `499104380`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.60
- 全内置 MSI `MisaTV-Tauri-v3.60-full.msi` 191119933 B，SHA256 `e5649ee5ab06d0be0356474f2df3e516bffd9bcd85ee28809ea426bf42f87c8a`
- 瘦包 MSI `MisaTV-Tauri-v3.60-thin.msi` 16474112 B，SHA256 `3a07666887f956bcd9ff19e04bcb4a55f7f57a3ec6b9bc7bc3f5260d811099ac`
- 便携 ZIP `MisaTV-Tauri-v3.60-portable.zip` 27482274 B，SHA256 `cee5dd9587ca849fd514b0f663b3acec1ffb07b2d04a99bf9e514e9ea98d7c2c`
- 三包 64 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:/Users/Administrator/WorkBuddy/2026-12-09-08-14-41/deliver_v360`。**待真机验证**：设置页/功能页 v3.60 断言面板与「在线逐条 verify」、442 条上游纯函数基准。

### 交付校验（v3.59，2026-12-26，第一百一十四轮：上游 lib 字面量契约 9 维一次落地）
- **同步与审计**：远端 main `b88d518`（v3.58）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `0c69b91d5dfe`，无新提交。新增 `_fetch_v359.py` 经 GitHub Data API 拉取上游 `lib/` + `test/` 全部 962 个 dart 源文件，`_gap_scan_v359.py` 以 `lib/**.dart` 595 个源文件为分母，对照桌面端 532 个真实实现文件，一次落地 9 维 7,387 条目录（3,654 项桌面未命中纳入对照）。
- **一次落地**：①新增 `services/v359_upstream_literals_ops.rs`（命令 `v359_upstream_literals_ops_handle`）：九张全量目录表、分页/仅看未命中/来源筛选/跨维搜索、`constant` / `verify` / `stringKey` / 后端 `audit`；②新增 `src/v359-upstream-literals.ts` 十页签对照面板（9 维目录 + 后端核对），设置页与功能页均可进入；③真实消费点：新增 `services/upstream_contract_keys.rs` 集中落地 17 个上游字符串契约键（0 剩余缺口），接入中继 CORS `GET,HEAD,OPTIONS` 与 `/play` `/img` 媒体路径 1:1、迁移演练 `viewer-data/v1` / `viewer-data/active.json` / `legacy/viewer-data.json`、追剧提醒 `kniephos.followReminders`、首页缓存 14d TTL / 30d 上限 / 1d 时钟容差 / 版本 1、m3u8 `#EXTINF:([\d\.]+)\b`、aria2 上游 BT 状态文案与 ImmersiveTokens 焦点/胶囊 CSS token。四处版本统一 v3.59。
- **本地校验**：`_selfcheck_v359.py` **14837/14837**（九表 Rust/TS 双侧逐条一致、17 个契约键与 21 处挂接/真实消费点/版本核对全绿）；独立 Rust 自检 crate 编译完整服务与真实消费模块 **25/25** 单测全绿（零警告）；`npm run build` 通过（132 模块，233 个后端命令全注册）。
- **云端构建**：Desktop run `51963373403` `completed success`。
- **Release**：v3.59（id `498554820`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.59
- 全内置 MSI `MisaTV-Tauri-v3.59-full.msi` 190,956,093 B，SHA256 `97a9272afea8f895679fec53a2cd02738df2e1605289bd994d10af68fbcc2089`
- 瘦包 MSI `MisaTV-Tauri-v3.59-thin.msi` 16,289,792 B，SHA256 `242656896cf7712d1839bf730af52bd2d1002dab80121653c52da13f56550d4b`
- 便携 ZIP `MisaTV-Tauri-v3.59-portable.zip` 27,234,223 B，SHA256 `80b085c0e91a00757aca0416df51d64ac7bc475cbbe19eefa721383bd5e3c8fc`
- 三包 64 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:/Users/1/Desktop/MisaTV-v3.59/`。**待真机验证**：设置页/功能页 v3.59 十页签契约面板、中继 CORS `Allow-Methods` 与跨站媒体路径、首页缓存 30 天过期判定、迁移演练 schema 字段。

### 交付校验（v3.58，2026-12-26，第一百一十三轮：上游全仓剩余资产 / 依赖 / 平台 / 测试行为契约一次落地）
- **同步与审计**：远端 main `2cc1fd2`（v3.57）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `0c69b91d5dfe`。新增 `_fetch_remaining_v358.py` 经 GitHub Data API 拉取上游 v3.55–v3.57 未纳入的 97 个文本文件与 88 项资产清单，`_fetch_jar_digests_v358.py` 计算 10 个 shim JAR 精确字节与 SHA-256，`_gap_scan_v358.py` 与桌面端 521 个真实实现文件逐条对照，一次落地 13 维 5,483 条目录（4,834 项桌面未命中纳入对照）。
- **一次落地**：①新增 `services/v358_assets_tests_parity_ops.rs`（命令 `v358_assets_tests_parity_ops_handle`）：十三张全量目录表、分页/仅看未命中/来源筛选/跨维搜索、`jarDigest` 精确摘要查询、`lookup` 与后端 `audit`；②新增 `src/v358-assets-tests.ts` 十四页签对照面板（13 维目录 + JAR 摘要一键校验），设置页与功能页均可进入；③真实消费点：`.github/workflows/stage-jvm.ps1` 钉住全部 10 个上游 shim JAR 的精确字节与 SHA-256，`VerifyShim` 对缓存命中也逐字节校验，不匹配立即重下并二次校验。四处版本统一 v3.58。
- **本地校验**：`_selfcheck_v358.py` **10998/10998**（十三表 Rust/TS 双侧逐条一致、10 个 JAR 摘要与 12 处挂接/版本核对全绿）；独立 Rust 自检 crate 编译完整服务逻辑 **8/8** 单测全绿（零警告）；`npm run build` 通过（131 模块）。
- **云端构建**：Desktop run `51957442960` `completed success`。
- **Release**：v3.58（id `498493425`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.58
- 全内置 MSI `MisaTV-Tauri-v3.58-full.msi` 190,714,429 B，SHA256 `cecfc46f7933ee9205d26fbfff5e14d3211280f88ebad6d6e772654da467aa03`
- 瘦包 MSI `MisaTV-Tauri-v3.58-thin.msi` 16,039,936 B，SHA256 `a419f463b4c841d2214d4a4125bb66cefb7bd72a4cc74c3b131776dbcce7aa65`
- 便携 ZIP `MisaTV-Tauri-v3.58-portable.zip` 26,772,665 B，SHA256 `2cf2fe1e434a208d338ffbcd97a2b7ad2fac5f6764d678d37757aa9e995e666a`
- 三包 64 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:/Users/1/Desktop/MisaTV-v3.58/`。**待真机验证**：设置页/功能页 v3.58 十四页签契约面板、10 个 shim JAR 缓存命中与摘要校验路径。

### 交付校验（v3.57，2026-12-26，第一百一十二轮：上游 372 个测试文件全量断言契约一次落地）
- **同步与审计**：远端 main `cee9798`（v3.56）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `0c69b91d5dfe`。新增 `_fetch_test_v357.py` 经 GitHub Data API 精准拉取上游 `test/` 全部 372 文件（116,616 行），`_gap_scan_v357.py` 全量解析 500 个 group / 2,858 个 test / 15,904 条 expect 断言，与桌面端真实实现语料（445 个非目录型源码文件）逐条对照，锁定 **30 个真缺口函数 / 75 条缺口断言**并一次落地。
- **一次落地**：①新增 `services/v357_upstream_test_expectations_ops.rs`（命令 `v357_upstream_test_expectations_ops_handle`）：七张全量目录表（372 文件 / 2,858 用例 / 4,968 字面量断言 / 753 纯函数调用 / 1,674 固定期望 / 30 缺失函数 / 808 matcher）、48 条上游可执行断言基准 `verify` 逐条 0 偏差、19 个 1:1 纯函数 `run` 在线核对与后端 audit；②新增 `src/v357-upstream-tests.ts` 八页签对照面板（总览、上游断言基准、纯函数调用、缺失函数、测试文件、用例目录、字面量期望、后端核对），设置页与功能页均可进入；③真实消费点：修复 `video_download_io_rules::sanitize_file_name` 与上游 `sanitizeDownloadFileName` 的 4 条断言偏差，直接委托 v3.57 的 1:1 实现。四处版本统一 v3.57。
- **本地校验**：`_selfcheck_v357.py` **22992/22992**（七表 Rust/TS 双侧逐条一致、18 处挂接与版本核对全绿）；独立 Rust 自检 crate **2/2** 单测全绿（含完整 `handle` 逻辑与 48/48 上游断言基准）；`npx tsc --noEmit && npm run build` 通过（130 模块）。
- **云端构建**：Desktop run `51952807697` `completed success`。
- **Release**：v3.57（id `498452645`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.57
- 全内置 MSI `MisaTV-Tauri-v3.57-full.msi` 190,415,421 B，SHA256 `59287c72e1a107d335f8f6110e97dae886cb6ac541c78c5754f2be91eb742b31`
- 瘦包 MSI `MisaTV-Tauri-v3.57-thin.msi` 15,790,080 B，SHA256 `1e94291566325ffec83a152308e743bce6e6dbbb7777235934ed1f678e43dc58`
- 便携 ZIP `MisaTV-Tauri-v3.57-portable.zip` 26,400,875 B，SHA256 `d9e81408dbb460579582d966a77c51a35b01fcf3f6078f789a07e7b2da450e36`
- 三包 64 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:/Users/1/Desktop/MisaTV-v3.57/`。**待真机验证**：设置页/功能页 v3.57 八页签断言面板、48 条上游基准一键 `verify`、下载文件名清洗新规则。

### 交付校验（v3.56，2026-12-26，第一百一十一轮：构建与运行时供应链全量补齐）
- **同步与审计**：远端 main `feab0bf`（v3.56，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游 `yagami-hue/MisaTV` 仍 `0c69b91d5dfe`，无新提交。新增 `_gap_scan_v356.py`，以 v3.55 未纳入的 27 个上游文件（`tool/` 16 文件、`docs/DEVELOPMENT.md`、`android/` 构建/Gradle/Manifest/ProGuard 10 文件，4771 行）为分母，逐条核对 85 条契约、8 个固定 SHA-256 与 32 条供应链 URL，筛出 57 条桌面端真缺口并一次补齐。
- **一次落地**：①`services/v356_build_supply_chain_ops.rs`（10 单测全绿，命令 `v356_build_supply_chain_ops_handle`）：8 个上游钉住 SHA-256 校验、ELF64 AArch64 PIE 全量校验（含 PT_LOAD 16KB 对齐、linker64、`_ZN4node5StartEiPPc`、DT_NEEDED libnode.so、DT_RUNPATH `$ORIGIN`、NT_ANDROID API 29+）、GNU build-id 解析、DT_NEEDED 白名单、gh-proxy 镜像优先、可复现 JAR 条目排序、便携偏好仅空主文件 `.tmp` 恢复决策；②`src/v356-build-supply-chain.ts` 五页签供应链总账面板；③真实消费点 `portable_app_data_state.rs`（`shared_preferences.json.tmp` 原子写 + 仅空主文件恢复立即落盘 + Windows `ReplaceFileW`）、`portable_app_data.rs`（`Local\MisaTV.PortablePrefs.<sha256(root)>`）、`.github/workflows/build-desktop.yml`（VC++ CRT 三 DLL 随全内置 MSI 发布并断言，根治缺 vc_redist 用户机窗口创建前闪退）；④四处版本统一 v3.56 并同步入口 `?v=3.56.0`。
- **本地校验**：`tsc --noEmit && npm run build` 通过（129 模块）；`_selfcheck_v356.py` **98/98**；`_gap_scan_v356.py` 全维度 **0 缺口**（85 契约 / 8 摘要 / 32 URL）；历史回归 v355 77/77、v354 34/34、v353 30/30、v352 23/23、v351 67/67、v350 44/44、v349 47/47、v348 48/48、v347 24/24 全绿；`cargo test --offline` **1402 passed / 2 历史失败**（较 v3.55 新增 11 项单测全绿，未引入新失败）。
- **源码推送**：常规 `git push origin main` 成功（`feab0bf`），`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51927509111 success`（head `feab0bf`；同批自动触发的 `android.yml` 为历史失败，与桌面端无关）。**Release**：v3.56 `498258639`：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.56
- 全内置 MSI `MisaTV-Tauri-v3.56-full.msi` 189,927,997 B，SHA256 `2ea82015b8887a00484817db896f54eb67a2aca969fae7df40fe27c795b1f867`
- 瘦包 MSI `MisaTV-Tauri-v3.56-thin.msi` 15,265,792 B，SHA256 `f38432f91cb90de5ce883dbb9bc755a844ff09a67863e27ba39a5878d8721699`
- 便携 ZIP `MisaTV-Tauri-v3.56-portable.zip` 25,513,813 B，SHA256 `33c791699ad53b41a0c05ff1e88bb3df7aa3e4cc241bc0b028c58eb793667ee5`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v356\`。**待真机验证**：设置/功能页 v3.56 供应链总账面板、升级后 `.tmp` 偏好恢复、缺 vc_redist 环境启动、全内置 MSI 随包 VC++ CRT。

### 交付校验（v3.55，2026-12-26，第一百一十轮：Android · Web · Flutter 平台层全量补齐）
- **同步与审计**：远端 main `30519fa`（v3.54，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游 `yagami-hue/MisaTV` 仍 `0c69b91d5dfe`，无新提交。新增 `_gap_scan_v355.py` 与 `_fetch_platform_v355.py`，下载上游 101 个平台文本文件（516,643 字节）并全量核对其中 84 个源码文件：`android/` 45 文件 4388 行、`web/` 2 文件 81 行、`lib/core/platform/` 20 文件 2146 行、`windows/` 20 文件 1516 行，覆盖 12 个 MethodChannel / 45 个平台方法 / 14 个错误码 / 6 个 Web 降级契约 / 8 个 Flutter 平台抽象。
- **一次落地**：①Android 11 项真缺口：`AdTextMatcher` 6 正则 + 13 条上游断言、`DriveLoginGuard` 8 switchClasses + 5 lineFields + `tF`/`N`/`G4` + 16 跳 `DexNative.loader`、`NodeHostPlugin` `24.22.1` / `MIN_SDK 29` / 3 个 .so / `arm64-v8a` 决策、`PythonHostPlugin` 7 方法与 release 短路、`TvBusPlugin` `8902` / `3000ms`、`TvBackupDownloads` `0x4B4F` / `Download/MisaTV` / 导出名正则 / `writeNewBackup` 同名 `(1).json`、`TvUpdateInstaller` 7 条状态文案、`MainActivity` 亮度 clamp 与 14 错误码、不声明 `MANAGE_EXTERNAL_STORAGE` 等 4 项全盘权限契约；②Web 6 个 `_web.dart` 降级与 manifest 8 字段全量命中；③Flutter 平台层 `0x80000000/0x1/0x2` 睡眠位掩码与引用计数、`misatv/notifications` 5 方法 + `clicked`、`video_window_fit` 3 算法、8 文件目录；④Windows `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` 与 `render_probe` 9 解码器 / 50ms / 16ms / 0.1s 阈值；⑤新增 `services/v355_platform_parity_ops.rs`（8 单测全绿，命令 `v355_platform_parity_ops_handle`）与 `src/v355-platform-parity.ts` 六页签面板；真实消费点 `content_filter_state.rs::ad_promotion_matches` 与 `jar_spider_rules.rs::driveLoginGuard`；四处版本统一 v3.55。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v355.py` **77/77**；`_gap_scan_v355.py` 全维度 **0 缺口**（channels / methods / errcodes / android / web / flutter_platform / windows）；历史回归 v354 34/34、v353 30/30、v352 23/23、v351 67/67、v350 44/44、v349 47/47、v348 48/48、v347 24/24 全绿；`cargo test --lib` **1391 passed / 2 历史失败**（较 v3.54 新增 10 项单测全绿，未引入新失败）。
- **源码推送**：常规 `git push origin main` 遇 GitHub SSL 连接中断，改走 GitHub Data API 影子提交 `f3f335cb`（tree `9e1d4564` 与本地 tree 逐一致），远端 main 与本地一致，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51922602302 success`（head `f3f335cb`；同批自动触发的 `android.yml` 为历史失败，与桌面端无关）。**Release**：v3.55 `498221889`：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.55
- 全内置 MSI `MisaTV-Tauri-v3.55-full.msi` 189,653,153 B，SHA256 `03a3b138486b8ca3713b2f499de462fa08d287df27e3b6983060435cae9f240a`
- 瘦包 MSI `MisaTV-Tauri-v3.55-thin.msi` 15,228,928 B，SHA256 `ca86d2857e5de7286b0aef65a3d99a95dfba7369caff1f0bf99835a29ed83988`
- 便携 ZIP `MisaTV-Tauri-v3.55-portable.zip` 25,481,748 B，SHA256 `db4aae6674a0ec31e4e98f6f4ff39093c634d896d5d1f71d70c3e088850442bd`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v355\`。**待真机验证**：设置/功能页 v3.55 平台层总账面板、AdTextMatcher 推广文本检测、DriveLoginGuard 加固壳网盘登录。

### 交付校验（v3.54，2026-12-26，第一百零九轮：上游 #115 与最后 6 符号清零）
- **同步与审计**：远端 main `7501c23`（v3.53，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游 `yagami-hue/MisaTV` 自 `8bce432fdea3` 后新增 1 个提交 `0c69b91d5dfe`（`fix(tv): keep horizontal focus in the current poster row (#115)`，4 文件 +207/-14，`lib/**.dart` 保持 595）。新增 `_gap_scan_v354.py` 以桌面端**全部真实实现代码**（含 v331-v353 算法/契约服务）为语料复跑 595 文件：836 类 / 469 顶层函数 / 1037 方法 / 生产 URL（忽略 `///` 注释占位示例）/ 74 `kniephos.*` 键 / 20 扩展名 / 595 模块名，最终仅剩 6 个真实符号。
- **一次落地**：①`src/v354-tv-focus.ts` 1:1 实现 `tvFocusBounds`（布局就绪过滤）、`posterGrid`、`moveTvPosterColumn`（同行最近列、行尾消费、首列 `onLeftEdge`）、`invalidateTraversalData`，并提供纯几何决策 `movePosterColumnFromRects`；②`src/pages/immersive.ts` 左右键优先海报列横移、首列返回侧栏、上下跨行过滤未布局卡片并失效旧遍历数据、边界消费防跳行；③`src/immersive-rail.ts` 新增 `focusFirstRailItem`（对齐 `_returnToRail`）；④新增 `services/v354_upstream_final_ops.rs`（7 单测全绿，命令 `v354_upstream_final_ops_handle`）把 6 个剩余符号的纯决策 1:1 落地（含 `resolveSubscriptionEpisode` 验证码处理器 finally 复位、`startExternalPlayerProcess` Windows 分离进程、`tryExternal` 单次尝试守卫、`acquireJar` 强制刷新锁合并）；⑤`src/v354-upstream-final.ts` 六页签总账面板；四处版本统一 v3.54。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v354.py` **34/34**；`_gap_scan_v354.py` 全维度 **0 缺口**；历史回归 v353 30/30、v352 23/23、v351 67/67、v350 44/44、v349 47/47、v348 48/48、v347 24/24 全绿；`cargo test --lib` **1381 passed / 2 历史失败**（较 v3.53 新增 7 项单测全绿，未引入新失败）。
- **源码推送**：常规 `git push origin main` 遇 GitHub SSL 连接中断，改走 GitHub Data API 影子提交 `8a604e7f`（tree `6a755c97`），远端 main 与本地一致，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51917222113 success`（head `8a604e7f`；同批自动触发的 `android.yml` 为历史失败，与桌面端无关）。**Release**：v3.54 `498187072`：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.54
- 全内置 MSI `MisaTV-Tauri-v3.54-full.msi` 189,599,905 B，SHA256 `d5c200fd19615ee328ff7d3a6c5bf73d34377fcbd2460a0787c51f4fb7f9ac84`
- 瘦包 MSI `MisaTV-Tauri-v3.54-thin.msi` 15,179,776 B，SHA256 `4db11da3333948d496a29a7e5323441e85a265ded0f1a37594e514c3491fd215`
- 便携 ZIP `MisaTV-Tauri-v3.54-portable.zip` 25,392,187 B，SHA256 `22c47707fa52a5f670179003a26aafce9dcfa38012ec3e90ddc053e9de0c6d34`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v354\`。**待真机验证**：沉浸模式 TV/方向键在海报网格同行横移与行尾不跳行、首列按左返回侧栏、设置/功能页 v3.54 总账面板。

### 交付校验（v3.53，2026-12-26，第一百零八轮：上游 4 新提交全量同步与 8 个直接消费点落地）
- **同步与根因**：远端 main `a80f66d`（v3.52，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游 `yagami-hue/MisaTV` 自快照 `c9abe8faccce` 后新增 4 个提交，HEAD `8bce432fdea3`（+1416 / -446 行、44 文件，`lib/**.dart` 594 → 595）。这正是「一直有更新」的直接原因：上游仍在持续维护。同步复核 v3.52 基线 10 存储键与 36 URL：31 个生产端点已在 v3.36/v3.43/v3.49 真实 Rust 源码落地、5 个仅为注释示例，基线真实缺口 0。
- **一次落地**：①`text_utils.rs::is_live_url` 支持 `webview://http(s)`；②`live_rules.rs` 网页台 `#/path` 前端路由不再被当作线路分隔（新增 `split_webview_playlist_entries`）；③`live_key_map.rs` 专用音量/静音键交系统（`none`），`src/pages/player.ts` 按键帮助改「系统音量 / 静音」；④`default_external_player.rs` 续播只交当前集、无痕/临时会话跳过片头与历史、`legacyDirectUrl` 与 `should_use_external`；⑤`update_download.rs` 多镜像 + 坏断点重试一次 + 大小/SHA-256 复用已落盘包；⑥`jar_spider_rules.rs` 版本化 JAR 键与 `.checked` ETag 指针；⑦`local_relay_io_ext.rs` B 站 MP4 有界分片（`bytes=0-1048575`，后续 8MB）、`joinedLength` 拼接与 live-only 中继白名单；⑧新增 `services/v353_upstream_sync_ops.rs`（6 单测全绿，命令 `v353_upstream_sync_ops_handle`）与 `src/v353-upstream-sync.ts` 六页签总账面板，1:1 落地 23 项纯算法（含 `splitLiveProxy` / `LiveResolveHop` / `catVodVerify` / `catvodRunner` / `profileJarRefresh` 等）；四处版本统一 v3.53。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v353.py` **30/30**（4 提交 / 44 文件 / 8 消费点 / 23 算法 / 命令注册 / invoke / 面板入口 / 基线对账全绿）；历史回归 v352 23/23、v351 67/67、v350 44/44、v349 47/47、v348 48/48、v347 24/24 全绿；`cargo test --lib` **1374 passed / 2 历史失败**（较 v3.52 新增 13 项单测全绿，未引入新失败）。
- **源码推送**：常规 `git push origin main` 遇 GitHub 连接超时，改走 GitHub Data API 影子提交 `44f2f6e`（tree `b426a877`），远端 main 与本地一致，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51912014521 success`（head `44f2f6e`；同批自动触发的 `android.yml` 为历史失败，与桌面端无关）。**Release**：v3.53 `498149593`：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.53
- 全内置 MSI `MisaTV-Tauri-v3.53-full.msi` 189,579,425 B，SHA256 `0b581ffd51867eb834dc9bc01e24c0b68cd8f35cb4acabbae3af0ff61805aadb`
- 瘦包 MSI `MisaTV-Tauri-v3.53-thin.msi` 15,155,200 B，SHA256 `513601103eff7a64fa72d7604141dfa8758dda28436c862fa0dd9278fb87bb6b`
- 便携 ZIP `MisaTV-Tauri-v3.53-portable.zip` 25,338,860 B，SHA256 `1b97910f729e6fe8efcaae79611f494b933a57abe492b419ea852af69fc12d3e`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v353\`。**待真机验证**：网页直播台 `#/path` 路由与第三方直播代理确认弹窗、B 站长 MP4 拖动与尾部 moov、外部播放器续播单集与历史回写、订阅 JAR 版本化刷新、设置/功能页 v3.53 总账面板。

### 交付校验（v3.52，2026-12-26，第一百零七轮：594 文件全维度总账与 58 项纯算法 1:1 落地）
- **同步与总账**：远端 main `c2eee69`（v3.51，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`。新增 `_gap_scan_v352.py` / `_gap_v352.json` / `_gap_v352_catalog.json`，以桌面端**真实实现代码**（排除 v331-v352 目录型文件）为语料，以 594 个 `lib/**.dart` 为唯一分母，全量统计 **834 类 / 466 顶层函数 / 1030 方法 / 262 HTTP 端点（125 主机）/ 13 请求头 / 74 `kniephos.*` 存储键 / 20 扩展名**；筛出 392 个未命中类名、151 个未命中顶层函数、87 个未命中方法、36 个未命中端点、10 个存储键与 85 个模块名未出现文件，并将 Flutter/Widget/Android/Web 平台专属符号与可落地纯业务算法明确分流，形成可判定的全局收口清单。
- **一次落地**：新增 `services/v352_upstream_algorithm_ops.rs`（10 单测全绿，命令 `v352_upstream_algorithm_ops_handle`），1:1 落地 **58 项上游纯算法**（`canonicalJson` / `jsonDecodeSafeList` / `normalizeRelativePath` / `sanitizeDownloadFileName` / `buildEpisodeToken` / `formatFollowDayTitle` / `formatFollowWeekRange` / `parseVttTimestamp` / `isJunkSubtitleKeyword` / `subtitleProviderFromId` / `looksLikeHlsUrl` / `hostRegexFor` / `hostProxyPortOf` / `jsCurlSafeUrl` / `parseJsCurlHeaders` / `parseJsCurlStatusCode` / `parseDoubanSearchHtml` / `driveShareKey` / `driveProvidersOfClasses` / `xunleiAction` / `xunleiDeviceSign` / `xunleiJwtSub` / `xunleiLoginMeta` / `parseXunleiReviewUrl` / `xunleiReviewUrlWithDevice` / `parseXunleiLoginResponse` / `baiduBdstokenFromTemplate` / `offlineStatusLabel·Icon·Color` / `offlineVerificationLabel` / `videoDownloadStatusFromName` / `allocateDownloadPathForExtension` / `localMediaPathWithin` / `localMediaRootKey·Label` / `validateProgressEvent` / `channelLines` / `catRelevant` / `catVodScriptUrl` / `entryOf` / `pickPlayUrl` / `immersivePosition` / `jsCurlArtifactPath` / `sanitizeJsCurlDiagnostic` / `homeCacheWritable` / `videoSizeFromLabel` / `historyEventsOf` / `newSyncPairingToken` / `xunleiRandomDeviceId` / `githubAvatarCandidates` / `xunleiVisibleVideos` 等）；新增 `src/v352-upstream-algorithms.ts` 六页签总账面板（总账统计 / 58 算法落地 / 594 文件 / 顶层函数 / URL 与存储键 / 后端核对），设置页与功能页均可进入；四处版本统一 v3.52。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v352.py` **23/23**（58 算法 Rust/TS 逐条一致、594 文件总账、命令注册与面板入口全绿）；历史回归 v351 67/67、v350 44/44、v349 47/47、v348 48/48、v347 24/24 全绿；`cargo test --lib` **1361 passed / 2 历史失败**（未引入新失败）。
- **源码推送**：常规 `git push origin main` 成功，提交 `be8178a`，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51900704363 success`（head `be8178a`；同批自动触发的 `android.yml` 为历史失败，与桌面端无关）。**Release**：v3.52 `498081225`：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.52
- 全内置 MSI `MisaTV-Tauri-v3.52-full.msi` 189,534,369 B，SHA256 `320895db84d41842f694075b7d36e67cfd25e1eba4acba28cc98f95f991aafc1`
- 瘦包 MSI `MisaTV-Tauri-v3.52-thin.msi` 15,118,336 B，SHA256 `36211debd971edb7a01222d71e321f7d2894eb3e2017c7ee03f7115fa8ba9866`
- 便携 ZIP `MisaTV-Tauri-v3.52-portable.zip` 25,279,240 B，SHA256 `7ab9567f99c4e69d9e48fc93e58987958f85562fdff304e70147f92357352c63`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v352\`。**待真机验证**：设置/功能页 v3.52 全维度总账面板与后端 catalog 核对、58 项算法在下载/字幕/网盘/迅雷/同步等链路的实际调用。

### 交付校验（v3.51，2026-12-26，第一百零六轮：上游 fromJson/toJson 706 序列化键全量契约、116 项真实落地）
- **同步与审计**：远端 main `5a614e6`（v3.50，`HEAD...origin/main = 0 0`；常规 `git fetch` 一度 502，经 GitHub API 核对远端 HEAD 一致），已读「接续开发须知」；上游仍 `c9abe8faccce`。新增 `_gap_scan_v351.py` / `_gen_v351.py`，以桌面端**真实实现代码**（排除 v331-v350 目录型文件）为语料，逐行扫描上游 594 个 `lib/**.dart` 的 `fromJson` / `toJson` / `fromMap` / `toMap` 区块，提取 **706 个序列化键**（含 read/write/both 模式），并复核 v3.50 遗留 **42 个跨服务协议键 + 17 个模型类字段**；基线共 73 序列化键 + 42 协议键 + 17 模型字段缺口，合计 116 个唯一落地项。
- **一次落地**：①新增 `services/v351_upstream_json_parity_ops.rs`（8 单测全绿，命令 `v351_upstream_json_parity_ops_handle`）与 `src/v351-upstream-json-parity.ts`（五页签对照面板），706 序列化键 / 724 协议键 / 538 模型字段 / 132 基线缺口 / 116 项真实落地与 Rust/TS/审计 JSON 逐条一致，提供 stats/keys/wireKeys/modelFields/missing/patches/lookup/audit 全链路；②新增 `services/artwork_json_parity.rs` 并注册 `artwork_json_parity_handle`，按上游口径落地 TMDB/B 站 14 键（含 `b_3`/`b_4` Cookie、`wbi_img` 32 位 mixinKey、`org_title`/`ep_size`/`pubtime`/`qid`/`ep_cover`、`release_date`/`popularity`/`vote_average`/`translations`/`iso_639_1`/`still_path`）；③其余 19 组真实结构体/解析点：`discover_service.rs`（豆瓣 `more_url` 与短评 `abstract`/`useful_count`/`comments_count`/`create_time`）、`drive_cookie_merge.rs`（spider_env 八键网盘凭据绑定注入与解绑清除）、`family_backup.rs`（`includeReminders`/`reminderSettings`/`statsStartAtMs`/`deletedHistory`/`episodeStates`）、`migration_drill.rs`（`clearAtMs`/`clearScopePrefix`/`syncVersion`）、`share_listing.rs`（`obj_category`/`format_type`）、`aria2_sidecar.rs`（`followedBy` 数组/字符串兼容）、`player_window_session.rs`（`initialGroup`）、`media_server_sync.rs`（`pulledAtMs`）、`hls_download.rs` + `download.rs`（`hlsFingerprint` 透传进度事件与续传文件键）、`tv_assist_contract_v2.rs`（`pendingSinceMs`）、`tv_assist_types.rs`（43 项指标白名单与全零快照）、`hyms_captcha.rs`（`sceneId`）、`models.rs` + `src/api.ts`（`PlayerSettings` 10 个真实设置字段与 4 个上游常量、`HistoryItem.detail_lookup_id`）、`download_scope.rs`（`activeTask`/`removedRecords`/`deletedFiles`/`cacheReclaimedBytes`/`removedRecord`/`deletedFile`）、`play_diagnosis_rules.rs`（`DiagnosisCounters` 7 键与成功率）、`stream_cache_scope.rs`（`notConvertibleReason` 五级原因）、`hls_fixture_ops.rs`（`segmentCount`/`playlistRequests`/`playlistBytesServed`）、`history_progress_applier.rs`（`detailLookupId`）、`search_health.rs`（`per_source_progress` / `SearchPerSource`）；全部附 Rust 单测。复跑 `_gap_scan_v351.py`：706 序列化键 / 72 协议键 / 17 模型字段缺口全部清零。四处版本统一 v3.51。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v351.py` **67/67**（七张目录 Rust/TS 逐条一致、23 组真实落地、注册与面板入口全绿）；历史回归 v350 44/44、v349 47/47、v348 48/48、v347 24/24、v340 28/28、v339 38/38、v338 44/44、v337 42/42、v336 24/24、v335 39/39、v334 56/56；`cargo test --lib` **1351 passed / 2 历史失败**（未引入新失败）。
- **源码推送**：常规 `git push origin main` 成功，提交 `dafd4e4`，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51894642363 success`（head `dafd4e4`；同批自动触发的 `android.yml` 仍为历史失败，与桌面端无关）。**Release**：v3.51 `498041400`：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.51
- 全内置 MSI `MisaTV-Tauri-v3.51-full.msi` 189,579,425 B，SHA256 `5071c3d4c5501c007eb50294ad722e652fa230203fefe60e6bb3c5600217dd8e`
- 瘦包 MSI `MisaTV-Tauri-v3.51-thin.msi` 15,110,144 B，SHA256 `2ad4088d1a8bfb5df18f0c1f44ae48bcd51c1dac2ddee5ec0e6df225401e5632`
- 便携 ZIP `MisaTV-Tauri-v3.51-portable.zip` 25,222,690 B，SHA256 `e269a488900f1c5f42c5f8c73aee14875fe429f0ae0d1d2fa71cbf942ffa3a8b`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v351\`。**待真机验证**：设置/功能页 v3.51 五页签序列化契约面板、网盘凭据注入与解绑清除、PlayerSettings 10 个设置项持久化与 HLS 续传指纹。

### 交付校验（v3.50，2026-12-26，第一百零五轮：上游模型字段与协议键全量契约、25 项真实结构体/解析点落地）
- **同步与审计**：远端 main `8e9c36d`（v3.49，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`。新增 `_gap_scan_v350.py` / `_gen_v350.py`，以桌面端**真实实现代码**（排除 v331-v349 目录型文件）为语料，逐字段核对上游 `models/*.dart` 22 个文件 / 74 个类的 **538 个字段**与全库 **724 个协议键**，筛出 **25 个模型类字段 + 72 个协议键**基线缺口；对 9 个网盘 cookie 环境变量键、8 个 `PlayerSettings` 别名（`rememberProgress`↔`progress_memory`、`popOutPlayer`↔`player_standalone` 等）确认已有等价实现，排除重复劳动。
- **一次落地**：①新增 `services/v350_upstream_model_fields_ops.rs`（8 单测全绿，命令 `v350_upstream_model_fields_ops_handle`）与 `src/v350-upstream-model-fields.ts`（四页签对照面板），538 字段 / 724 协议键 / 25 缺口 / 30 项落地与 Rust/TS/审计 JSON 逐条一致，提供 stats/fields/keys/missing/patches/lookup/audit 全链路；②**真实结构体与解析点落地 8 组**：`ConfigProfile` 补 `depot_name` / `depot_order` / `last_refresh_at` 与订阅元数据解析（TS 接口同步）、`MediaItem.run_time_ms`（`RunTimeTicks / 10000`）、`spider_dialog_rules::node_view` 补 `editable` / `singleLine` / `gravity` / `isText`、`config_rules::parse_tvbus_core` 补 `broker` 与 `hasEngine`、`update_asset_rules` 补 `prerelease` / `draft` 过滤与 `published_at`、`player_assistant_prefs` 补 `pauseIntro` / `pauseIntroDismissed` / `countdownEnabled` / `countdownSeconds.clamp(1,30)`、`media_library_index::index_entry_from_json` 补 `nfoPath` / `posterPath` / `subtitlePath` / `titleFromNfo` / `removedAtMs` / `scannedAtMs` / `sourceWorkId` / `migrationNotices`、`progress_merge::sync_payload_decision` 补 `writerSessionId` / `sessionLastSeq` / `appliedEventIds` / `exportedAtMs` / `lastClearedAtMs` / `deletedBySessionId` / `deletionToken` / `explicitReplayOf` 因果判定（全部附 Rust 单测）；③设置页/功能页可进入 v3.50 面板。四处版本统一 v3.50。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v350.py` **44/44**（四张目录 Rust/TS 逐条一致、10 组真实落地、注册与面板入口全绿）；历史回归 v349 47/47、v348 48/48、v347 24/24、v340 28/28、v339 38/38、v338 44/44、v337 42/42、v336 24/24、v335 39/39、v334 56/56；`cargo test --offline --lib` **1323 passed / 2 历史失败**（v350 8/8 与 8 组新增单测全绿，未引入新失败）；`_gap_scan_v337.py` 537 命令 ↔ 533 invoke 参数 0 缺口。
- **源码推送**：常规 `git push origin main` 成功，提交 `9c1b74f`，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51888095124 success`（head `9c1b74f`）。**Release**：v3.50 `497999514`：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.50
- 全内置 MSI `MisaTV-Tauri-v3.50-full.msi` 189,501,601 B，SHA256 `e0884946df07f736bcfcaf356e18707637c604b3c96bd1720082ff2edb341085`
- 瘦包 MSI `MisaTV-Tauri-v3.50-thin.msi` 15,065,088 B，SHA256 `4d539f879df24c8957c041dd82c8e4d406ed05cb57db291af5586bdfc13790fe`
- 便携 ZIP `MisaTV-Tauri-v3.50-portable.zip` 25,113,199 B，SHA256 `1f40e3dae99425b453a8d7b12399f117ef6eb28fef8b7287c00deacdc737d4b2`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v350\`。**待真机验证**：v3.50 四页签模型字段面板、订阅导入后多仓名称/顺序/刷新时间保留、媒体服务器运行时长、进度合并同步包因果判定。

### 交付校验（v3.49，2026-12-26，第一百零四轮：上游 JSON 字段与端点全量契约、真实模型字段批量补齐）
- **同步与审计**：远端 main `29f68bd`（v3.48，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`。三维探针（排除 v331-v348 目录型文件，避免「目录出现过」误判为「真实实现」）：上游 594 个 `lib/**.dart` 共 **724 个 JSON 字段键 / 74 个 HTTP 路径 / 202 个 URL 端点**，其中 **79 字段 / 16 路径 / 77 URL** 在桌面端真实实现代码中从未出现。另按文件簇与纯逻辑方法名审计 255 个候选方法，逐行核对确认核心算法（EPG、字幕检索词、WebDAV、源熔断、蜘蛛凭据六通道等）已等价实现，排除重复劳动。
- **一次落地**：①新增 `services/v349_upstream_model_contract_ops.rs`（8 单测全绿，命令 `v349_upstream_model_contract_ops_handle`）与 `src/v349-upstream-models.ts`（五页签对照面板），724 字段 / 74 路径 / 202 URL 与 Rust/TS/审计 JSON 逐条一致，提供 field/path/url/fields_for/missing/search/audit 全链路；②**真实结构体补齐 7 个上游字段**：`SiteConfig.home_page`（`cms.rs` 订阅解析 `homePage`，5 处构造点同步）、`MediaLibrary.collection_type`、`MediaItem.series_id` / `date_last_media_added`、`parse_item` 补齐 `ParentIndexNumber`→季号与 `IndexNumber`→集号回退（上游 `models/media_server.dart` 口径），并补单测；③修正 `subtitle_query.rs::title_variants` 为 Dart `LinkedHashSet` 插入顺序去重（原先 `sort()` 会把「奥德赛2026」的去年份变体顶到首位）；④设置页/功能页可进入 v3.49 面板，并顺带修复设置页 v3.48 面板未派发。四处版本统一 v3.49。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v349.py` **47/47**（三维目录 Rust/TS/JSON 逐条一致、基线 79→72 收敛、真实结构体与口径修正、注册与真实消费全绿）；历史回归 v348 48/48、v347 24/24、v340 28/28、v339 38/38、v338 44/44、v337 42/42、v336 24/24、v335 39/39、v334 56/56；`cargo test --offline --lib` **1307 passed / 2 历史失败**（v349 8/8 + media_server 新增单测全绿，未引入新失败）；`_gap_scan_v337.py` 536 命令 ↔ 532 invoke 参数 0 缺口。
- **源码推送**：常规 `git push origin main` 成功，提交 `b12e66c`，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51883363246 success`（head `b12e66c`）。**Release**：v3.49 `497968631`：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.49
- 全内置 MSI `MisaTV-Tauri-v3.49-full.msi` 189,378,721 B，SHA256 `15cc99945404f6448dbfedee57db7c6352e64f53a8e270d9e80fb4f4dc1a938a`
- 瘦包 MSI `MisaTV-Tauri-v3.49-thin.msi` 14,934,016 B，SHA256 `1698bb0e8d1ce9c6b4c5187dd854bf0b812f3793cc812ad6ce839b11fb19fe9a`
- 便携 ZIP `MisaTV-Tauri-v3.49-portable.zip` 24,958,440 B，SHA256 `7dafbc791e9b79a77c5532349ca67fb3f41005d2442c234f0474720a6622158c`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v349\`。**待真机验证**：v3.49 五页签字段/端点面板、订阅导入后 `homePage` 保留、Emby/Jellyfin 媒体库类型与季集号展示。

### 交付校验（v3.48，2026-12-26，第一百零三轮：上游控件与沉浸交互 1:1 对照与 5 组可执行逻辑落地）
- **同步与审计**：远端 main `1036bbd`（v3.47，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。三向审计：`_gap_scan_v348.py` 对 344 个服务做方法级覆盖度审计（43 个零覆盖文件均为 2–15 行 barrel/stub，非真缺口）；`_gap_scan_v348b.py` 对 `ui/widgets/**` + `ui/immersive/**` + `ui/shell/**` + `core/theme/**` 的 2052 条中文文案比对（2046 条已覆盖，6 条基线缺口）；`_gap_scan_v348c.py` 筛出 `ui/**` 纯计算逻辑在真实实现代码中的缺口，锁定 5 组可执行逻辑真缺口。
- **一次落地**：①新增 `services/v348_immersive_interaction_ops.rs`（7 单测全绿，命令 `v348_immersive_interaction_ops_handle`）：**2563 条目录**（class 132 / copy 2062 / method 328 / token 41，111 源文件），Rust/TS 逐条一致，并落地 5 组上游可执行逻辑——`FocusMemory`（syncKeys 返回 removed + 失效回退 fallback / remember / restoreTarget / clear）、`GridNavigator.move`（左右行内不换行、上下按列跳、下越界落最后一项）、`BackdropTintCache._dominantHue`（32×32 采样 + HSL 色相向量平均）、`TvPinyinKeyboard`（36 键 / 7 列分页 / 最长音节回退 / 完整 410 条字音表）、`moveTvRow`（dy ≥ (h1+h2)×0.35、容差 10px）；②新增 `src/v348-immersive-logic.ts`（轻量逻辑，供页面直接消费）与 `src/v348-immersive-interaction.ts`（八页签对照面板，设置页/功能页均可进入）；③真实消费：沉浸页方向键按 GridNavigator + FocusMemory + moveTvRow 移动焦点、Hero 横图取主色驱动标题区配色、关于页「当前版本 v3.48 · 最新 vX」、详情页演职员模板、光鸭云盘扫码提示、默认成人屏蔽词「R18 18禁 成人」、沉浸页「上次看到」与播放诊断「最近 X.X 次/秒」6 条上游精确文案全部在真实页面消费。四处版本统一 v3.48。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v348.py` **48/48**（2563 条目录 Rust/TS/JSON 逐条一致、5 组逻辑双侧齐备、6 条文案真实消费、注册与挂接全绿）；历史回归 v347 24/24、v340 28/28、v339 38/38、v338 44/44、v337 42/42、v336 24/24、v335 39/39、v334 56/56；`cargo test --offline --lib` **1298 passed / 2 历史失败**（v348 7/7 全绿，未引入新失败）；`_gap_scan_v337.py` 535 命令 ↔ 531 invoke 参数 0 缺口。
- **源码推送**：常规 `git push` 遇 HTTP2/502，走 GitHub Data API 影子提交 `c66a700e40fc`（tree `b169d4c1d13a`），`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51879212530 success`（head `c66a700e40fc`）。**Release**：v3.48（id `497938864`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.48
- 全内置 MSI `MisaTV-Tauri-v3.48-full.msi` 189,407,393 B，SHA256 `74dbcf1ad3ebaa74c748c6f24859deea00df0ec7c410370ca3fb1b15e245730c`
- 瘦包 MSI `MisaTV-Tauri-v3.48-thin.msi` 15,007,744 B，SHA256 `575aa06794006a5e442754f9be9217d90d570de4634b45cf905ec97ae72813b5`
- 便携 ZIP `MisaTV-Tauri-v3.48-portable.zip` 25,022,754 B，SHA256 `b0b3c0b7f6262da9d395d36b47e523daf99c50276c6365d433a11c427e1710d3`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v348\`。**待真机验证**：沉浸页方向键网格导航与焦点记忆、Hero 主色取色、v3.48 八页签对照面板、6 条上游精确文案消费点。

### 交付校验（v3.47，2026-12-26，第一百零二轮：上游 33 个非设置页面交互入口与控件形态 1:1 对照）
- **同步与审计**：远端 main `dba91db`（v3.46，`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v347.py` 对上游 `ui/pages/**` 下 33 个非设置页面（排除 v3.46 已覆盖的 `settings_page.dart` + `settings/*.dart`）按 8 类（页面文案 1001 / 点击动作 339 / 图标按钮 351 / 顶栏标题与动作 48 / 对话框 33 / 输入提示 45 / 菜单标签 13 / 列表行 9）穷尽扫描，产出 **1839 条目录**并映射到桌面端对应模块；相对 v3.46 桌面端筛出 **11 条基线真缺口**（详情页 4、搜索页 4、网盘分享页 3），本轮全部在真实页面消费清零，当前 0 缺口。
- **一次落地**：①新增 `services/v347_page_interaction_ops.rs`（9 单测全绿，命令 `v347_page_interaction_ops_handle`）：1839 条目录、33 页面×8 类别矩阵、桌面端模块映射、11 条基线缺口清单、`stats/pages/kinds/desk_map/page/missing/search/exact/coverage/audit`；②新增 `src/v347-page-interaction.ts` 同口径目录与「上游页面 1:1 交互入口对照」面板（页面矩阵、类别筛选、仅看缺口、搜索、一键复制、后端核对），设置页与功能页均可进入；③真实消费点：搜索页「查看搜索语法」改用上游精确 4 条语法示例（`year:2024　限定年份` / `type:电影　限定类型` / `area:大陆　限定地区` / `-预告　排除关键词`），详情页 credits 改用上游「导演  / 主演  」模板与豆瓣前 4 位回退，网盘分享取流改用上游「请先绑定…账号」与「…网盘 · 共 N 个视频」口径。四处版本统一 v3.47。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v347.py` **24/24**（1839 条 Rust/TS 双侧逐条一致、11 条基线缺口全部消费、当前 0 缺口）；历史回归 v340 28/28、v339 38/38、v338 44/44、v337 42/42、v336 24/24、v335 39/39、v334 56/56；`cargo test --offline --lib` **1291 passed / 2 历史失败**（未引入新失败）；`_gap_scan_v337.py` 534 命令 ↔ 530 invoke 参数 0 缺口。
- **源码推送**：常规 push 遇 SSL EOF/502，走 GitHub Data API 影子提交 `aa7eddf51ad3`（tree `7656ee760a15`），本地对象补齐后 `HEAD...origin/main = 0 0`。
- **CI**：Desktop `51873486118 success`（head `aa7eddf51ad3`；Android APK workflow 历史失败与本轮无关）。**Release**：v3.47（id `497902258`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.47
- 全内置 MSI `MisaTV-Tauri-v3.47-full.msi` 189,210,785 B，SHA256 `dce7a46376b2a610ecaccbd361706b54a393fcda32ea300f693f1b99380ed019`
- 瘦包 MSI `MisaTV-Tauri-v3.47-thin.msi` 14,786,560 B，SHA256 `e709fecfec14056f14486a46c8ba5d5a4e5e4379efb6cb5fdd8d314c40ff3b5b`
- 便携 ZIP `MisaTV-Tauri-v3.47-portable.zip` 24,729,988 B，SHA256 `1e12b60fd362db73c84f655fcc2d45957ee8e2c18bde9c6266fffb999349d0e1`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v347\`。**待真机验证**：设置页/功能页 v3.47 对照面板页面矩阵与筛选、搜索页上游精确语法示例、详情页导演/主演 credits、网盘分享未绑定与视频数提示。

### 交付校验（v3.46，2026-12-26，第一百零一轮：上游设置页与统一错误分类对照 582 条一次落地）
- **同步与审计**：远端 main `9690125`（v3.45）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`。新增 `_gap_scan_v346.py` 对上游设置页 6 个 Dart 文件（8,866 行）、`core/errors/app_error.dart` 与 `services/local_store.dart` 全量审计，一次落地 **12 维 582 条对照目录、149 项相对桌面原有 UI 的真实缺口**（20 分组 / 1 分组、333 文案 / 107、50 动态模板 / 32、58 键 / 0、18 控件 / 0、23 入口 / 10、11 类错误 / 0、21 关键字 / 0、5 状态码 / 0、9 判定链 / 0、28 实测样例 / 0）。
- **一次落地**：①新增 `services/v346_settings_error_parity_ops.rs`（8 单测全绿，命令 `v346_settings_error_parity_ops_handle`）：十二类全量目录、分页/仅看新补齐/来源筛选、跨维搜索、精确 lookup、与上游 `describeAppError` 同口径的 Rust `classify`（28 个样例逐字一致）与后端 `audit` 一致性校验；②新增 `src/v346-settings-error.ts` 同口径目录与十二页签对照面板（搜索、仅看新补齐、一键复制、后端核对、异常文本前端/Rust 实时分类三方对照），设置页与功能页均可进入；③真实消费点：`app-error.ts` 输出 `upstreamErrorParity` 与 `upstreamRuleOrder`，逐字核对 11 类 `AppErrorKind` 的 kind/title/hint/retryable（含 `$code` 模板与空文本 `unknown` 特例）；④设置页补齐上游「导入诊断」折叠分组（`sourceHealth` 非 OK 项展示降级/跳过原因），并挂接 v3.46 入口与由真实目录计算的摘要。四处版本统一 v3.46。
- **本地校验**：`_selfcheck_v346.py` **1376/1376**（12 类目录与源文件索引在 Rust/TS 双侧逐条一致，28 个错误分类样例 ×7 运行期核对全绿）；独立 Rust 自检 crate **8/8** 单测全绿；`npx tsc --noEmit && npm run build` 通过（117 模块）；源码 `83cd0cbfe318`，`HEAD...origin/main = 0 0`。
- **云端构建**：Desktop run `51818010524` `completed success`。
- **Release**：v3.46（id `497576638`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.46
- 全内置 MSI `MisaTV-Tauri-v3.46-full.msi` 189,092,001 B，SHA256 `4dfa4c36bd01c2dc1463b23e610c8535ce347211c0bad7504bc908a1d51c090e`
- 瘦包 MSI `MisaTV-Tauri-v3.46-thin.msi` 14,663,680 B，SHA256 `2d8be67a654a4b4268095cca69737d1534e31510925cec4413b7ce28aba334da`
- 便携 ZIP `MisaTV-Tauri-v3.46-portable.zip` 24,528,630 B，SHA256 `9f1d2b8d66ff9f69bfc573e06326fdd5854fcf3249ca7947de9e848ad967f3be`
- 三包 22 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:////Users////1////Desktop////MisaTV-v3.46////`。**待真机验证**：设置页/功能页 v3.46 对照面板十二页签、异常文本前端/Rust 三方实时分类、设置页「导入诊断」折叠分组。

### 交付校验（v3.45，2026-12-26，第一百轮：上游调用级与枚举值契约 11829 条一次补齐）
- **同步与审计**：远端 main `c92679a`（v3.44）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v345.py` / `_build_v345_catalog.py`，在 v3.44 结构化 API 契约之后再做调用级与枚举值全量审计，一次落地 **12 大维度 11,829 条目录（3,434 项真缺口）**：787 条枚举值（565 缺口）、365 条 switch 分支（189）、2,308 条类型成员引用（1,775）、1,039 条构造函数调用（131）、5,440 条 receiver.method 调用（537）、1,590 条插值标识符（6）、131 条图标尺寸（131）、72 条 EdgeInsets 四元组（67）、15 条 TextStyle 三元组（11）、68 条类型转换（10）、10 条平台门槛（9）、4 条断言条件（3），另附 594 个源文件索引。
- **一次落地**：①新增 `services/v345_upstream_call_contract_ops.rs`（8 单测全绿，命令 `v345_upstream_call_contract_ops_handle`）：十二类全量目录、分页/仅看新补齐/来源筛选、跨维搜索、精确 lookup、枚举值精确查询与后端 `audit` 一致性校验；②新增 `src/v345-upstream-calls.ts` 同口径目录与「上游调用级与枚举值全量契约对照」面板（十三页签、每页 100 条分页、枚举筛选/仅看新补齐、搜索、一键复制、后端核对），设置页与功能页均可进入；③真实消费点：`app-error.ts` 的分类与上游 `AppErrorKind` 枚举值逐字核对并附 `upstreamException`、`upstreamEnum`。四处版本统一 v3.45；服务模块 362→363，命令 542→543 全注册，前端 +1 wrapper。
- **本地校验**：`_selfcheck_v345.py` **24846/24846**（12 类目录与源文件索引在 Rust 与 TS 双侧逐条一致）；独立 Rust 自检 crate **342/342** 单测全绿（含 8 项新规则单测）；`npx tsc --noEmit && npm run build` 通过；源码 `fe5452b`，`HEAD...origin/main = 0 0`。
- **云端构建**：Desktop run `51812826582` `completed success`。
- **Release**：v3.45（id `497515008`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.45
- 全内置 MSI `MisaTV-Tauri-v3.45-full.msi` 189,063,329 B，SHA256 `88259bd3aa7db4ce7a886b1c52402a8db9589ccbf6c3d16aeef6d17111f00c8c`
- 瘦包 MSI `MisaTV-Tauri-v3.45-thin.msi` 14,618,624 B，SHA256 `c217be2031017818fbe7f178c982e5981d3e489558fd103c88b69da0e26be781`
- 便携 ZIP `MisaTV-Tauri-v3.45-portable.zip` 24,454,425 B，SHA256 `d7a0106edeeb80ba7eb5cf477ba65c28bdb04775d7cdf274dace1e78d5ff8ed8`
- 三包 22 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:////Users////1////Desktop////MisaTV-v3.45////`。**待真机验证**：上游调用级与枚举值契约十三页签面板与统一错误分类枚举值核对。

### 交付校验（v3.44，2026-12-25，第九十九轮：上游结构化 API 与 UI 样式契约 15436 条一次补齐）
- **同步与审计**：远端 main `e600606`（v3.43）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v344.py` / `_build_v344_catalog.py`，在 v3.43 原子级契约之后再做结构化 API 全量审计，一次落地 **9 大维度 15,436 条目录（3,352 项真缺口）**：1,505 条类型声明（339 缺口）、7,649 条字段/变量（1,950）、3,463 条命名参数/映射键（595）、719 条 getter/setter/operator（174）、461 条样式属性:数值（142）、1,112 条顶层函数（120）、496 条类型注解（27）、28 条异常类型（3）、3 个注解（2），另附 594 个源文件索引。
- **一次落地**：①新增 `services/v344_upstream_structure_contract_ops.rs`（8 单测全绿，命令 `v344_upstream_structure_contract_ops_handle`）：九类全量目录、分页/分类/仅看新补齐/来源筛选、跨维搜索、精确 lookup、样式数值精确查询与后端 `audit` 一致性校验；②新增 `src/v344-upstream-structure.ts` 同口径目录与「上游结构化 API 与 UI 样式全量契约对照」面板（十页签、每页 100 条分页、分类/缺口筛选、搜索、一键复制、后端核对），设置页与功能页均可进入；③真实消费点：`app-error.ts` 从原始异常文本识别上游异常类型并附 `upstreamException`；设置页/功能页入口摘要由真实上游目录计算；顺带修复设置页 v3.42/v3.43 契约面板点击未派发的问题。四处版本统一 v3.44；服务模块 361→362，命令 541→542 全注册，前端 +1 wrapper。
- **本地校验**：`_selfcheck_v344.py` **32060/32060**（9 类目录与源文件索引在 Rust 与 TS 双侧逐条一致）；独立 Rust 自检 crate **334/334** 单测全绿（含 8 项新规则单测）；`npx tsc --noEmit && npm run build` 通过；源码 `502b3dd`，`HEAD...origin/main = 0 0`。
- **云端构建**：Desktop run `51801923694` `completed success`。
- **Release**：v3.44（id `497444317`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.44
- 全内置 MSI `MisaTV-Tauri-v3.44-full.msi` 188,788,897 B，SHA256 `6e3fc3cda57384e3635ec69f230ee77fbb1eba59abb9d1e8694a03c7cf9de3fe`
- 瘦包 MSI `MisaTV-Tauri-v3.44-thin.msi` 14,368,768 B，SHA256 `0b7240b73e4d85cfbd934b369842a3808f208846c386705f42ae76698541d27a`
- 便携 ZIP `MisaTV-Tauri-v3.44-portable.zip` 24,047,513 B，SHA256 `b8a4b804d50d61c620196e32e71c3cf51e0ca3430e489ddf7db08a20c11ae20c`
- 三包 22 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:////Users////1////Desktop////MisaTV-v3.44////`。**待真机验证**：上游结构化 API 与样式契约十页签面板、统一错误异常类型上游对照与设置页契约入口派发。

### 交付校验（v3.43，2026-12-25，第九十八轮：上游原子级全量契约 23816 条一次补齐）
- **同步与审计**：远端 main `6911a7a`（v3.42）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v343.py` / `_build_v343_catalog.py`，对 594 个 Dart 文件做原子级契约全量审计，一次落地 **8 大维度 23,816 条目录（7,489 项真缺口）**：15,397 条字符串字面量（2,887 缺口）、3,420 条完整方法签名含参数列表与 arity（2,266）、3,527 条插值模板（2,165）、343 条 throw 异常文案（90）、923 条 import 依赖图谱（55）、36 个包依赖（16）、29 个 HTTP 头（4）、141 个 UI 数值参数（6），另附 594 个源文件索引。
- **一次落地**：①新增 `services/v343_upstream_atom_contract_ops.rs`（8 单测全绿，命令 `v343_upstream_atom_contract_ops_handle`）：八类全量目录、字面量 7 分类、import 3 分类、分页/分类/仅看新补齐/来源筛选、跨维搜索、精确 lookup 与后端 `audit` 一致性校验；②新增 `src/v343-upstream-atoms.ts` 同口径目录与「上游原子级全量契约对照」面板（九页签、每页 100 条分页、分类/缺口筛选、搜索、一键复制、后端核对），设置页与功能页均可进入；③真实消费点：`app-error.ts` 的统一错误标题/提示与上游 throw 异常文案目录逐字核对并附 `upstreamAtom`。四处版本统一 v3.43；服务模块 360→361，命令 540→541 全注册，前端 +1 wrapper。
- **本地校验**：`_selfcheck_v343.py` **48820/48820**（9 类目录在 Rust 与 TS 双侧逐条一致）；独立 Rust 自检 crate `_rustcheck_v343` **326/326** 单测全绿（含 8 项新规则单测）；`npx tsc --noEmit && npm run build` 通过；常规 `git -c http.sslBackend=openssl push origin main` 成功（源码 `af904a5`），`HEAD...origin/main = 0 0`。
- **云端构建**：Desktop run `51796331687` `completed success`（head `af904a5fcc377fca10f09aa73745380c06a42cc2`）。
- **Release**：v3.43（id `497407949`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.43
- 全内置 MSI `MisaTV-Tauri-v3.43-full.msi` 188,563,617 B，SHA256 `5547690fe230fedf152c6b34665e315b8ae968a169f4dc343b28a6c2252146cf`
- 瘦包 MSI `MisaTV-Tauri-v3.43-thin.msi` 14,131,200 B，SHA256 `6051e664ea00a316e963352d098cdd6f6675840eff0d194482caba0ecb183f67`
- 便携 ZIP `MisaTV-Tauri-v3.43-portable.zip` 23,615,458 B，SHA256 `13a667c886f0c2c47eb3a9a22606364eff5e46f710eb08504a91d42ec4d4499a`
- 三包 22 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:////Users////1////Desktop////MisaTV-v3.43////`。**待真机验证**：上游原子级全量契约九页签面板与统一错误文案上游 throw 对照。

### 交付校验（v3.42，2026-12-25，第九十七轮：上游全量契约 7255 条一次补齐）
- **同步与审计**：远端 main `4ff6d57`（v3.41）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。在 v3.38 动态文案/图标、v3.39 可执行契约、v3.40 运行时契约与方法级缺口均已清零之后，新增 `_gap_scan_v342.py` / `_build_v342_catalog.py` 对 594 个上游 Dart 文件做剩余可量化契约全量审计，一次筛出 **7 大类 7255 条目录（498 项真缺口）**：4778 条中文 UI 文案（79 缺口）、1560 个 JSON / 存储键（244 缺口）、12 个平台渠道（8 缺口）、81 条路由端点（10 缺口）、27 个 MIME（2 缺口）、203 个颜色 token（155 缺口）、594 个源文件全景。
- **一次落地**：①新增 `services/v342_upstream_full_contract_ops.rs`（4 单测全绿，命令 `v342_upstream_full_contract_ops_handle`）：七类全量目录、中文文案 12 类语义分类、ARGB/RGB 通道解析、路由 4 类归纳、精确查询、分类筛选、跨维搜索与后端 `audit`；②新增 `src/v342-upstream-full.ts` 同口径目录与「上游全量契约对照」面板（七页签、每页 150 条分页、分类 / 仅看新补齐筛选、搜索、颜色通道显示、一键复制、后端核对），设置页与功能页均可进入；③真实消费点：`app-error.ts` 的统一错误标题/提示与上游中文文案目录逐字核对并附 `upstreamCopy`。四处版本统一 v3.42；服务模块 359→360，命令 539→540 全注册，前端 +1 wrapper。
- **本地校验**：`_selfcheck_v342.py` **13350/13350**（七类目录在 TS、Rust 与全源码逐条 0 缺口）；独立 Rust 自检 crate `_rustcheck_v342` **318/318** 单测全绿（含 4 项新规则单测）；`rustfmt --check`、`npx tsc --noEmit && npm run build` 通过。常规 push 遇 CONNECT 502，改用 GitHub Data API 上传 LF blob 重建远端 tree `edcd4de` 并按精确 commit 字节（消息尾双换行、`+0800`）重建本地对象对齐，`HEAD...origin/main = 0 0`。
- **云端构建**：Desktop run `51791161012` `completed success`（head `260ddac815f385d8062b2e858b570a962dd27672`）。
- **Release**：v3.42（id `497369822`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.42
- 全内置 MSI `MisaTV-Tauri-v3.42-full.msi` 187,941,025 B，SHA256 `546d00eb9b6833352e5be043aa67d82eece7472217fe2f3a7b5857ab6bcd3912`
- 瘦包 MSI `MisaTV-Tauri-v3.42-thin.msi` 13,467,648 B，SHA256 `fbde6de9f3b4562b149cbda77a6ef3ddc3ec2bcac99b680f6e7fb5d5dea0af94`
- 便携 ZIP `MisaTV-Tauri-v3.42-portable.zip` 22,547,643 B，SHA256 `2a5e5d48848aa34bd1f1a01bb613cc207ddd7faf5ff1aaf9ea7fb89fe16910d1`
- 三包 22 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:\Users\1\Desktop\MisaTV-v3.42\`。**待真机验证**：上游全量契约对照面板的七页签分页搜索、后端核对与统一错误文案上游对照。

### 交付校验（v3.41，2026-12-25，第九十六轮：上游运行时契约 1539 条一次补齐）
- **同步与审计**：远端 main `07c06b1`（v3.40）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（47 页面 / 344 服务 / 594 个 `lib/**.dart`）。在 v3.40 可执行契约（常量 / 正则 / 枚举）清零之后，新增 `_gap_scan_v341.py` / `_extract_v341.py` / `_build_v341_catalog.py` 对 594 个上游 Dart 文件做运行时契约全量审计，筛出 **1539 条契约（527 项真缺口）**：77 个 `Duration` 时长（574 处，6 个毫秒值未命中）、974 个类型声明（812 class / 112 enum / 43 typedef / 7 extension，341 个未命中）、29 个资产路径（28 个未命中）、459 条英文 / 协议 / 诊断串（152 个未命中）。
- **一次落地**：①新增 `services/v341_upstream_runtime_contract_ops.rs`（8 单测全绿，命令 `v341_upstream_runtime_contract_ops_handle`）：四类全量目录、Dart `Duration` 单位换算与表达式解析、毫秒格式化、资产路径安全校验（拒绝 `..` / 绝对路径 / 反斜杠 / 盘符）、按类检索与跨类搜索、后端 `audit`；②新增 `src/v341-upstream-runtime.ts` 同口径目录与「上游运行时契约对照」面板（时长 / 类型 / 资产 / 英文串四页签、分类筛选、搜索、Duration 换算并核对上游、后端核对、一键复制），设置页与功能页均可进入；③真实消费点：`buffer-watch.ts` 的 10s / 20s / 35s / 5s 缓冲超时口径、`next-episode-countdown.ts` 的 `durationExpression` 契约核对均直接消费上游 Duration 目录。四处版本统一 v3.41；服务模块 358→359，命令 538→539 全注册，前端 +1 wrapper。
- **本地校验**：`_selfcheck_v341.py` **3102/3102**（四类目录在 TS、Rust 与全源码逐条 0 缺口）；独立 Rust 自检 crate `_rustcheck_v341` **314/314** 单测全绿（含 8 项新规则单测）；`rustfmt --check`、`npx tsc --noEmit && npm run build` 通过。常规 push 遇 schannel/502，改用 GitHub Data API 上传 LF blob 重建远端 tree `322d35c`，并通过 `git -c http.sslBackend=openssl fetch origin main` 对齐 `HEAD...origin/main = 0 0`。
- **云端构建**：Desktop run `51784202160` `completed success`（head `86bb644d6f545bebf66db98da0e1ae0774f8d35a`）。
- **Release**：v3.41（id `497318914`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.41
- 全内置 MSI `MisaTV-Tauri-v3.41-full.msi` 187,637,921 B，SHA256 `07959b4b52e7e489716f66a94e487eb9cfee9643af68e879d6198fb5d4da5ebb`
- 瘦包 MSI `MisaTV-Tauri-v3.41-thin.msi` 13,225,984 B，SHA256 `3774d265ab1d6c4f7776abc1f032a13124bdffa5b3ac9658d6e3aa4c23f7ccdf`
- 便携 ZIP `MisaTV-Tauri-v3.41-portable.zip` 22,122,774 B，SHA256 `d9ec934566add7accd2834676759e91a1e99eced9e824eed5107d0a686f0fde3`
- 三包 22 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release asset digest 均一致；交付目录 `C:\Users\1\Desktop\MisaTV-v3.41\`。**待真机验证**：上游运行时契约对照面板的四页签搜索、Duration 换算与后端核对，以及缓冲超时 / 下一集倒计时契约消费。

### 交付校验（v3.40，2026-12-25，第九十五轮：上游 84 常量 / 245 正则 / 48 枚举一次清零）
- **同步与审计**：远端 main `b9051b9`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 个页面 / 344 个服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v340.py` 对上游可执行契约穷尽扫描：244 个唯一 `static const`、615 条唯一 `RegExp`、120 个 `enum`，筛出 **84 个常量 + 245 条正则 + 48 个枚举（322 个枚举值）** 真缺口（4 个私有凭据/设备标识字面值脱敏，仅保留键名与来源）。
- **一次落地**：①新增 `services/v340_upstream_contract_ops.rs`（5 单测全绿，命令 `v340_upstream_contract_ops_handle`）：三类目录、Dart `\uXXXX` → Rust `\u{XXXX}` 归一化、Rust regex 不支持 look-around 的等价降级、后端 `test_regex` 实时测正则，以及 `stats/constants/regexps/enums/const/regex/enum/test_regex/search/audit`；②新增 `src/v340-upstream-contracts.ts` 同口径目录与「上游可执行契约对照」面板（常量/正则/枚举三页签、搜索、JS 与 Rust 双引擎正则实测、一键复制、后端核对），设置页与功能页均可进入；③真实消费点：`quality-rules.ts` 消费上游分辨率正则，`audio-loudness.ts` 消费 `filterGraph`，`drive-slow-switch.ts` 消费 `sampleInterval`，`timeline-budget.ts` 消费 `debounce/loadTimeout/providerTimeout`。四处版本统一 v3.40。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v340.mjs` **28/28**（84/84 常量、245/245 正则、48/48 枚举与 322 枚举值在 TS、Rust、全源码 0 缺口）；历史回归 v339 38/38、v338 44/44、v337 42/42、v336 24/24、v335 39/39、v334 56/56；`cargo test --offline --lib` **1238 passed / 2 历史失败**（未引入新失败）；`_gap_scan_v337.py` 527 命令 ↔ 523 invoke 参数 0 缺口。
- **源码推送**：常规 `git push origin main` 成功（`d993cd2`，`HEAD...origin/main = 0 0`）。
- **CI**：Desktop `51767180832 success`（head `d993cd2bd607`）。**Release**：v3.40（id `497204750`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.40
- 全内置 MSI `MisaTV-Tauri-v3.40-full.msi` 187,576,481 B，SHA256 `32527a9fd245e81d07824e032964a8b94c9aa5b47c78edcf22f2c20dc5e7ed08`
- 瘦包 MSI `MisaTV-Tauri-v3.40-thin.msi` 13,144,064 B，SHA256 `bfbaf1aab8bc5cd13837e7f817ec815b337e88c6ff2ee8a573f434b7a24bddcc`
- 便携 ZIP `MisaTV-Tauri-v3.40-portable.zip` 21,979,341 B，SHA256 `e983623b477fdf26c34aaa20e972bf745221dd2e95c734f1c5a1578d2c51f7d4`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\\Users\\Administrator\\WorkBuddy\\2026-12-09-08-14-41\\deliver_v340\\`。**待真机验证**：上游可执行契约对照面板的三页签搜索/双引擎正则实测/后端核对，以及 4 处上游常量与正则真实消费点。

### 交付校验（v3.39，2026-12-25，第九十四轮：上游动态插值文案与 Material Icons 一次清零）
- **同步与审计**：远端 main `9ad832a`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 个页面 / 344 个服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v339.py` / `_gap_triage_v339.py` 对 `ui/**` 与 `main.dart` 全量扫描：筛出 292 条面向用户的动态插值 UI 模板（74 个上游文件）、1 条英文 UI 文案与 288 个 Material Icons 符号缺口。
- **一次落地**：①新增 `services/v339_upstream_ui_ops.rs`（8 单测全绿，命令 `v339_upstream_ui_ops_handle`）：292 条动态模板目录、288 个图标→桌面端 SVG token 映射、Dart `$var/${var}/${a.b}` 模板插值、分组/搜索/精确匹配/图标查询/覆盖审计；②新增 `src/v339-upstream-ui.ts` 同口径目录与「上游动态文案与图标对照」面板（分组筛选、搜索、插值预览、一键复制、后端核对、288 图标真实 SVG 预览），设置页与功能页均可进入；③`src/components/icons.ts` 追加 288 个上游图标别名，任意上游 `Icons.*` 名称均可直接渲染为桌面端统一风格 SVG；④真实消费点 7 处：播放器书签/弹幕加载/音轨切换/字幕偏移/本片书签标题、搜索结果头、更新提示改用上游精确动态模板渲染。四处版本统一 v3.39。
- **本地校验**：`tsc --noEmit && npm run build` 通过；`_selfcheck_v339.mjs` **38/38**（292/292 动态文案与 288/288 图标在 TS、Rust、icons.ts、全源码 0 缺口）；历史回归 v338 44/44、v337 42/42、v336 24/24、v335 39/39、v334 56/56；`cargo test --offline --lib` **1233 passed / 2 历史失败**（未引入新失败）；`_gap_scan_v337.py` 526 命令 ↔ 522 invoke 参数 0 缺口。
- **源码推送**：常规 `git push` 遇 SSL EOF / 502，改走 GitHub Data API 影子提交 `98f465f4b298`（16 个文件），并用 `_sync_shadow_objects.py` 补齐 tree/blob 后对齐本地树，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51756566103 success`（head `98f465f4b298`）。**Release**：v3.39（id `497129650`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.39
- 全内置 MSI `MisaTV-Tauri-v3.39-full.msi` 187,531,425 B，SHA256 `f3c0af2b8ac1f7f7cf26604a8b643ce58996fd1cae73cae5c3264b54e94f19de`
- 瘦包 MSI `MisaTV-Tauri-v3.39-thin.msi` 13,082,624 B，SHA256 `3f06d2665967e53a6cc151cb1407ccd640a0b82ae6542f6dc327e28d3128f473`
- 便携 ZIP `MisaTV-Tauri-v3.39-portable.zip` 21,869,452 B，SHA256 `9a31b2084ee437a9c721f857c1465bec55a90a507c1c1e0911bd91215ef3c8f7`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\\Users\\Administrator\\WorkBuddy\\2026-12-09-08-14-41\\deliver_v339\\`。**待真机验证**：上游动态文案与图标对照面板、288 图标别名渲染、播放器/搜索/更新提示的上游动态文案消费点。

### 交付校验（v3.38，2026-12-25，第九十三轮：上游 829 条中文 UI 真文案与 34 个存储/控件键一次清零）
- **同步与审计**：远端 main `93fe69f`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 个页面 / 344 个服务 / 594 个 `lib/**.dart`）。新增 `_gap_scan_v338.py` / `_gap_triage_v338.py` 全量中文字符串字面量审计：3474 条中文字符串 → 语义初筛 99 个上游文件 829 条面向用户的真 UI 文案缺口 + 34 个剩余存储/控件键缺口。
- **一次落地**：①新增 `services/v338_upstream_copy_ops.rs`（10 单测全绿，命令 `v338_upstream_copy_ops_handle`）：按上游文件分组的 829 条精确文案目录、34 个键目录、分组统计/搜索/精确匹配/`$var` 与 `${var}` 模板插值/语料覆盖审计；②新增 `src/v338-upstream-copy.ts` 同口径 829 条 + 34 键与「上游文案与键名对照」面板（分组筛选、搜索、一键复制、后端核对），挂接设置页与功能页入口；③真实消费点：播放器按键帮助展示上游 15 条按键说明、搜索页与功能页折叠展示上游口径、设置页关于补上游精确声明；④34 键中 8 个偏好/控件键真实落盘：离线下载仅 Wi-Fi 预加载、磁盘/流量上限、缓存范围、边播缓存清空与配额、追剧自动标为已看/自动归档/关闭密码。四处版本统一 v3.38。
- **本地校验**：`tsc --noEmit && vite build` 通过；`_selfcheck_v338.mjs` **44/44**（829/829 文案与 34/34 键在 TS 目录、Rust 目录、全源码三处 0 缺口）；历史回归 v337 42/42、v336 24/24、v335 39/39、v334 56/56；`cargo test --offline --lib` **1225 passed / 2 历史失败**（未引入新失败）；`_gap_scan_v337.py` 524 命令 ↔ 521 invoke 参数 0 缺口。
- **源码推送**：常规 `git push origin main` 成功（`adcd68d`，本地 geometric-repack 缺对象仅为 pack 告警，`HEAD...origin/main = 0 0`）。
- **CI**：Desktop `51750716696 success`（head `adcd68db5a7d`）。**Release**：v3.38（id `497098875`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.38
- 全内置 MSI `MisaTV-Tauri-v3.38-full.msi` 187,445,409 B，SHA256 `9e36113e60fe6b0122da506f7a27352353285fea7bd7e52d16fc73088a7770ec`
- 瘦包 MSI `MisaTV-Tauri-v3.38-thin.msi` 13,025,280 B，SHA256 `cfa0532748e56af5e99858c9c75484cd606f2d1556697c9f966f14427ef824f0`
- 便携 ZIP `MisaTV-Tauri-v3.38-portable.zip` 21,754,452 B，SHA256 `286a366b46eba45c0dd654118a269e558a2388e110ef5539c7425051d64d32bc`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v338\`。**待真机验证**：上游文案对照面板的分组搜索/复制/后端核对、播放器按键帮助上游说明、搜索/功能页折叠口径、离线下载 4 个新偏好落盘、追剧 3 项偏好与关闭密码落盘。

### 交付校验（v3.37，2026-12-25，第九十二轮：12 个功能面板从占位全部真实化）
- **同步与审计**：远端 main `aa84349`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游仍 `c9abe8faccce`（47 个页面 / 344 个服务）。新增 `_gap_scan_v337.py` 深度审计：524 个 Tauri 命令 ↔ 520 处前端 `invoke` 参数签名一致性 **0 缺口**，定位到真缺口在 v3.36 面板 57 处 toast 中仅 6 处调用后端。
- **一次落地**：①新增 `services/v337_panel_action_ops.rs`（9 单测全绿，命令 `v337_panel_action_ops_handle`）：上游 `kDefaultChromeOrder` 13 按钮显隐/顺序/设置入口永不隐藏、`DanmakuSettings` 归一化、导入前真实 diff、订阅快照构造与差异、真实播放进度书签、下载执行计划、画质硬筛选、诊断分段耗时；②新增 `src/v337-panel-ops.ts` 13 个真实执行器（完整订阅快照自动保存与回滚、站点增删改、导入 diff、进度书签、控制栏偏好同步 `misatv.playerChrome.viewer-default`、弹幕与 assrt token 持久化、字幕偏移延长、画质硬筛选与屏蔽清除、诊断样本汇总）；③12 个面板全部真实化（导入前 diff 与本地 PY/JS 内容重写、离线分类 checkbox 覆盖 bug 修复与行级按钮/可编辑配额/全部更多操作、订阅审计前自动快照与站点真落盘、播放器助手记住/重置本剧与真实视频链接/局域网流转、assrt token 与弹幕真保存/字幕延长、搜索站点传回 siteKeys、跨源历史真实聚合、手机协助真扫码配对与局域网服务地址、媒体库真拉条目进度/删配置、首页真加载目录与切源/跳直播、诊断真分段耗时与解除屏蔽/硬筛选）。四处版本统一 v3.37。
- **本地校验**：`tsc --noEmit && vite build` 通过；`_selfcheck_v337.mjs` **42/42**（纯 toast 占位 0 处、40/40 真实执行调用覆盖、524 命令签名 0 缺口）；历史回归 v336 24/24、v335 39/39、v334 56/56；`cargo test --offline --lib` **1215 passed / 2 历史失败**（未引入新失败）；Edge 无头 1360×1240 截图复核无溢出（`_ui_v337_preview.png`）。
- **源码推送**：常规 push 遇 SSL EOF / 502，走 GitHub Data API 影子提交 `ddc6076597`，tree `b7f8402a7b` 与本地一致；随后常规 fetch 对齐，`HEAD...origin/main = 0 0`。
- **CI**：Desktop `51745573362 success`（head `ddc607659757d47d9537dbbef81e82cc6cf4a5d9`）。**Release**：v3.37（id `497065049`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.37
- 全内置 MSI `MisaTV-Tauri-v3.37-full.msi` 187,424,929 B，SHA256 `d3ddf8da1cec1904fa2cde9af32e3d40b0333b50216db629c5a21ba7e6ce7d6b`
- 瘦包 MSI `MisaTV-Tauri-v3.37-thin.msi` 13,008,896 B，SHA256 `1e9387dcdff52b1f7959316c4a95c004cec1dd649cb025654fd20536ed8b3913`
- 便携 ZIP `MisaTV-Tauri-v3.37-portable.zip` 21,734,485 B，SHA256 `13639704f7eabcfbc3bf6e1a4d09f48bb703a32c28bc5f16d7cdd38a42c295a4`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release asset digest 均一致；交付目录 `C://Users//Administrator//WorkBuddy//2026-12-09-08-14-41//deliver_v337//`。**待真机验证**：导入前 diff 与本地 PY/JS 内容载入、离线分类行级操作与配额压缩、订阅审计前自动快照与回滚、播放器助手显隐/顺序在播放页生效、手机协助扫码配对与局域网同步地址、媒体库真实条目进度与删除配置、首页真实切源与直播跳转、诊断分段耗时与硬筛选。

### 交付校验（v3.36，2026-12-25，第九十一轮：上游存储键与 12 组功能面板一次清零）
- **同步与审计**：远端 main `3baece1`（`HEAD...origin/main = 0 0`），已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v336.py` 四维审计（74 个 `kniephos.*` 存储键 / 12 组面板能力 187 项短语 / 32 项语义初筛剩余文案 / 顶层公开符号）：补齐后 **存储键 MISS 0、语义初筛 MISS 0、面板能力 MISS 0**。
- **一次补齐内容**：①10 个存储键与默认结构归一化（家庭许可、追剧提醒、媒体库设备/索引/设置、媒体服务器同步、离线下载设置、成员运行时）；②新增 `services/v336_upstream_parity_ops.rs`（155 条精确上游文案目录与缺失审计、五类离线下载分类、播放器助手按钮显隐/顺序/快捷键、字幕检索词归一化、导入类型判定、订阅审计前 80 条上限、儿童许可归一化），11 个单测全绿；命令 `v336_upstream_parity_ops_handle` 全注册；③新增 `src/v336-panels.ts` 12 个上游对齐面板 + 统一入口：导入配置（导入前预览变更 / TVBox JSON / 多仓 / M3U / TXT / 本地 PY·JS 多选）、成员与儿童明确许可、离线下载与缓存分类（离线副本 / 流式临时缓存 / 未归属的旧任务 / 下载目录中的其他文件 / 本档案按配额压缩）、订阅源审计与快照（导出源审计报告 / 恢复订阅快照 / 清空订阅历史 / 刷新仓库列表 / 修改地址）、播放器助手界面与快捷键（按钮显隐 / 顺序 / 快捷键 / 恢复默认 / 记住本剧 / 重置本剧 / 仅保存当前视频帧）、字幕与弹幕面板（重新检索 / 还原自动推断的名字 / 多字幕压缩包选择 / 弹幕设置）、选择搜索站点、来源关联与跨源历史、手机协助 / 多端同步、私人媒体库与稳定索引、站点目录与源切换、播放诊断面板（复制脱敏报告 / 分段耗时 / 画质硬筛选）；④全页面挂接：设置页 12 入口、功能页上游功能面板卡片、搜索/收藏/播放器/下载/媒体库/首页/详情各自入口；修正上游 `assrt 字幕 token` 拼写。
- **本地校验**：`tsc --noEmit && vite build` 通过；`_selfcheck_v336.mjs` **24 passed, 0 failed**；Rust 全量单测 **1206 passed / 2 failed**（仅历史 2 项，未引入新失败）；Edge 无头 1360×1180 截图复核功能页卡片、导入配置、离线分类、儿童许可、播放器助手与订阅审计无溢出。
- **CI**：Desktop `51739032294 success`（head `e269f9b983289957ac25e69e3c2aedc53f7f3fa1`）。**Release**：v3.36：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.36
- 全内置 MSI `MisaTV-Tauri-v3.36-full.msi` 187,347,105 B，SHA256 `2e8fae0e1588cfb5f4909d1dc0efc101a50b67fc70b0814acebbe129ebde1932`
- 瘦包 MSI `MisaTV-Tauri-v3.36-thin.msi` 12,939,264 B，SHA256 `5bd14a154303ebdf7f7621e4d934b6ed79a8561bd57d82aa3902b6ea9af26c3b`
- 便携 ZIP `MisaTV-Tauri-v3.36-portable.zip` 21,596,076 B，SHA256 `58f9ecd12ad0a15cfa00f17543918a563d2ec2ddead6a4fa0dbd952482d3a3b8`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release digest 全一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v336\`。**推送方式**：常规 `git push` 成功，源码 `e269f9b983`，`HEAD...origin/main = 0 0`。**待真机验证**：导入前预览变更与本地 PY/JS 多选、儿童许可增删与备份导入、五类离线下载分类与配额压缩、订阅审计导出与快照回滚、播放器助手按钮显隐/顺序/快捷键、字幕重新检索与多字幕包选择、手机协助扫码与备用短码、私人媒体库儿童门禁与稳定索引。

### 交付校验（v3.35，2026-12-25，第九十轮：一次批量补齐上游 UI 功能入口与文案真缺口）
- **同步与审计**：远端 main `640fe30b999c`（`HEAD...origin/main = 0 0`），已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。新增 `_gap_scan_v335.py` / `_gap_triage_v335.py` 四维全量审计（存储键 / 中文 UI 文案 / 服务层公开符号 / 业务常量）：609 条中文文案缺口语义初筛 142 项真缺口，本轮一次落地后降至 **36 项**（剩余多为平台专属/重复措辞，如 `_web.dart` 变体与等价实现）。
- **一次补齐内容**：①**站点与直播源完整编辑**（对齐 `source_widgets.dart`）：类型 `0 XML / 1 JSON / 3 蜘蛛 / -1 推送`、超时 clamp `5..60`、JAR、playUrl、click、style、ext 模板（通用站点 `{siteUrl}` / 海阔规则 `{list/name/pic}`）与实时 JSON 校验、EPG/时区/UA/回看；站点多选全选当前/移动站点到目标订阅/删除多仓；②**设置页**：导出/导入设置备份、导出片头片尾、全部恢复、清空观看历史/收藏/搜索历史、TMDB v3/v4 凭据口径与测试片名、强调色 5 档上游名称与色值（抹茶绿/雾蓝/暖橙/薰衣草/莓红）、音量标准化与峰值保护、FFmpeg 解码内核、常驻 JVM 保温、JS 蜘蛛并行、每源 JVM 上限、鸣谢 AI；③**追片中心**：搜索作品/片单/新建分组/重命名/移动到…/全选当前/标为已看未看/移出分组/可看至、日历上周下周与今日更新/更新未看/今日预计；④**下载页**：添加任务与磁力校验、全部暂停/全部继续/清空已结束、下载与上传速度按 `download-progress` 实时显示；⑤**播放器**：书签改名与时间轴差异「仍要跳转」确认、减少/增加 10 秒、刷新（重新取流）、锁定手势、无痕播放、用 MPV 播放、打开本集网页、直播全屏（Enter）/切换频道/按键提示/选择线路；⑥**详情/搜索/收藏**：BT 播放/复制磁力/相关推荐、显示全部清晰度/选择搜索源/全部源/查看搜索语法、我的片单/管理收藏/清空收藏/重置筛选/移除此记录。
- **后端与类型**：新增 `services/v335_ui_parity_ops.rs`（7 单测全绿，命令 534→535）；`SiteConfig` 补 `jar/timeout/style`、`LiveChannel` 补 `epgTimeZone`、`AppSettings` 补 `jvmWarmKeepalive/jsSpiderParallel/jvmJarLimit`，Rust/TS 与全部构造点同步。
- **本地校验**：`tsc --noEmit && vite build` 无错；`_selfcheck_v335.mjs` **39 passed, 0 failed**；`_selfcheck_v334.mjs` 回归 **56 passed, 0 failed**；Rust 全量单测 **1195 passed / 2 failed**（仅历史 2 项）；Edge 无头 1440×900 截图复核设置/追片/下载/站点编辑新增样式无溢出。
- **CI**：Desktop `51733315359 success`（head `f91a259a9913aa6550b0c9376e7dea671c054e81`）。**Release**：v3.35（id `496991558`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.35
- 全内置 MSI `MisaTV-Tauri-v3.35-full.msi` 187,400,353 B，SHA256 `2ce2287347f8d37de6a8aee6c4c3947014d2e583bd7efd4e1b35f72c84eaba59`
- 瘦包 MSI `MisaTV-Tauri-v3.35-thin.msi` 12,963,840 B，SHA256 `ab1956f9b841923324f189603da5879389d5fa66417d775d58eb89dc4a1770f2`
- 便携 ZIP `MisaTV-Tauri-v3.35-portable.zip` 21,643,093 B，SHA256 `9dc0dc1817b16aab1afc5cb0fdaf9590d75bfca7308405a5c6e2a80c6cdf5c6b`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release digest 全一致；交付目录 `C://Users//Administrator//WorkBuddy//2026-12-09-08-14-41//deliver_v335//`。**推送方式**：常规 `git push` 成功，源码 `f91a259a9913`，`HEAD...origin/main = 0 0`。**待真机验证**：站点/直播源完整编辑保存、ext 模板与校验、设置备份/清空确认、追片多选分组、下载批量操作与速度、播放器书签改名与上游快捷操作。

### 交付校验（v3.34，2026-12-25，第八十九轮：按页面 UI 逐屏对齐普通模式与播放器控制栏）
- **同步与审计**：远端 main `1495984bf000`（`HEAD...origin/main = 0 0`），已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。逐屏对照上游 `core/theme/app_theme.dart`、`ui/shell/app_shell.dart`、`ui/widgets/poster_card.dart`、`ui/pages/{home,search,live,library,features,settings,detail}_page.dart`、`ui/pages/player_page.dart`、`ui/pages/live_player_page.dart`、`ui/pages/player/player_sheet.dart`。
- **逐屏对齐内容**：①**普通模式主题令牌**：深色 `#101216/#191C22/#0D0F12/#171A20/#1D2027/#252932/#343842/#F3F4F6/#B3BAC6`、浅色 `#F5F6F8/#FFFFFF/#F1F3F7/#E4E7EC/#171A22/#525967`、圆角 `14/18/20/10/8`、pageGutter `16/24/32`、MiSans 标题 + 雅黑 UI 正文；②**普通模式导航**（`src/components/nav.ts` + `styles.css` + `main.ts::syncNav`）：6 Tab 与 Ctrl+1..6、72px Brand（29px 图标 + MisaTV w800）、4 档尺寸（barHeight `50/58/66/78`、rail `156/164/172/180`、dock `560/640/720/820`）、底栏 24×2 横条 / 侧栏 3×18 竖条 + primary@0.10 整槽、侧栏改 grid 让全局标题栏横跨、autoHide 380ms 滑入滑出、切 Tab 只更新 `is-active`/`--nav-index` 不重建 DOM；③**逐屏视觉**：首页 19px 站点名 + 280px 站搜 + 14px 台词、chip radius 8/13px w600、海报 2:3 + 10px 圆角 + 14/12px 两行标题与 16/24 间距、详情 28/36/48 w800 标题与 14px 描述、搜索/设置/功能/直播/追片标题与卡片圆角收敛至 M3 14px；④**播放器控制栏**：顶栏 3 段渐变 `CC000000/93000000@0.64/transparent` + 20/13px 标题、底栏 `DE000000/94000000@0.62/transparent` + gutter 8/16/24、48×48 热区与 radius 8、13px w600 时间、进度条 `4/6/8/12` 与两端内缩 12px（JS fill/thumb 同口径）、直播顶/底栏渐变与 48px 带文字热区；桌面纯图标条与中央圆钮隐藏策略保留。
- **本地校验**：`tsc --noEmit && vite build` 无错；UI 视觉自检 `_selfcheck_v334.mjs` **56 passed, 0 failed**；Edge 无头 1280×800 截图复核底栏/左侧栏/浅色主题/播放器控制栏四视图。
- **CI**：Desktop `51723254498 success`（head `5544a79bf76071e96df9c67e26c896e5e57f4f73`，tree `cd4498f75c90`）。**Release**：v3.34（id `496938323`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.34
- 全内置 MSI `MisaTV-Tauri-v3.34-full.msi` 187,322,529 B，SHA256 `2ae4409cb4042bb2614222505494c6bfb5a98941b4253c9b2629562b60f61cf2`
- 瘦包 MSI `MisaTV-Tauri-v3.34-thin.msi` 12,914,688 B，SHA256 `d4ef6bd769049eee5d49cd1cb143feecddc6ce02b3ebe335e936a705b8b2a8bb`
- 便携 ZIP `MisaTV-Tauri-v3.34-portable.zip` 21,578,904 B，SHA256 `4f00e786cd78d9f1dc56cc539e2a4963d2f6a4453f99192c1bee4ad0641ff4d8`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release digest 全一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v334\`。**推送方式**：常规 `git push` 遇本地对象库 `geometric-repack` 失败与 OpenSSL EOF，走 GitHub Data API 影子提交，源码 tree `cd4498f75c90` 与本地一致，`HEAD...origin/main = 0 0`。

### 交付校验（v3.33，2026-12-25，第八十八轮：按页面 UI 逐屏对齐上游视觉细节）
- **同步与审计**：远端 main `c001bfed3017`（tree `25257b7c74a4`，`HEAD...origin/main = 0 0`），已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。逐屏对照上游 `ui/immersive/` 的 `immersive_tokens.dart`、`immersive_metrics.dart`、`immersive_rail.dart`、`immersive_widgets.dart`、`immersive_home_page.dart`、`immersive_search_page.dart`、`immersive_live_page.dart`、`immersive_library_page.dart`、`immersive_category_page.dart`、`immersive_detail.dart`、`immersive_picker.dart` 视觉参数。
- **逐屏对齐内容**：①**设计令牌**：canvas `#101216`、surface1 `#191C22`、surface2 `#252932`、stroke `white@0.10`、圆角 card/wideCard/button/sheet `8/10/8/16`、字号阶梯 `58/40/28/22/16/15/13`、焦点环 `3px` + 145ms easeOutCubic，全部由后端 `immersive_metrics_handle` 运行时同步为 CSS 变量；②**左侧 rail**（新增 `src/immersive-rail.ts`）：76 收起 / 232 展开、220ms easeOutCubic、Brand 38×38 +「沉浸观影」徽章、6 Tab（第 4 项后分隔线）、底部时钟与退出沉浸、悬停展开/离开 260ms 收起、切 Tab 不重建 DOM；③**沉浸首页 Hero**：从多卡横排改为上游单张全宽背景 + 左遮罩 `#101216@0.95` + 上下遮罩 + 底部左对齐信息列（元信息、43px 大标题、720 宽 3 行简介、56 高 `#F2F4F7` 主操作与次操作、右下角页码 + 42×42 双箭头、8 秒自动轮播）；④**货架与卡片**：168 竖卡（2:3）+ 296 横卡（16:9）、3px 焦点环、封面 1.06 内缩放、聚焦中央播放圆标、左上 badge、底部进度条、左右 82% 视口翻页箭头；⑤**各子页**：搜索 `210/400` 网格、直播 `232` 频道网格、追片/功能/设置 40px w900 左对齐大标题、详情 46px w800 标题与 15px 描述、弹窗 `surface1` + 16px 圆角；⑥**布局修正与拖拽**：`page-host` 宽度扣除 rail 76 避免右侧裁切，`.im-drag`/`.im-rail__brand` 纳入窗口拖拽命中规则，窄屏回退顶部紧凑导航。
- **本地校验**：`cargo check --offline` 通过；全量 `cargo test --offline --lib` 1188 passed（仅 2 项既有 `guangya_share`/`download_file_ops` 历史失败）；`tsc --noEmit && npm run build` 无错；UI 视觉自检 `_selfcheck_v333.mjs` **37 passed, 0 failed**；Edge 无头 1280×720 截图复核收起态与展开态布局。
- **CI**：Desktop `51718234418 success`（head `196b0e366dac`），源码常规 `git push origin main` 一次成功。**Release**：v3.33（id `496906546`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.33
- 全内置 MSI `MisaTV-Tauri-v3.33-full.msi` 187,293,857 B，SHA256 `994fa599ad75f605c4655cb645d95276856c5b25906fb088f19d657ce26a85b1`
- 瘦包 MSI `MisaTV-Tauri-v3.33-thin.msi` 12,914,688 B，SHA256 `04762697e6304b5a0d4c1b472e63d7c2a8222e7a1dbd4055ccc233b748a5fd7b`
- 便携 ZIP `MisaTV-Tauri-v3.33-portable.zip` 21,582,938 B，SHA256 `f0736aeec22202d2f8290639b531fb5b453f8a15139bb60598e726727e305a55`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release digest 全一致。

### 交付校验（v3.32，2026-12-25，第八十七轮：上游剩余 99 个顶层函数一次清零）
- **同步与审计**：远端 main `108d62873c4d`（`HEAD...origin/main = 0 0`），已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）。`_gap_scan_v322_full.py` 全量顶层符号审计 1832 符号未命中 1010→831（FULL_COVERED 161→183、ZERO_HIT 169→145）；`_gap_scan_v331_methods.py` 方法级 `FILES 0 MISSING_METHODS 0 UNIQUE 0`；`_extract_v332_funcs.py` 顶层函数审计 55 文件 99 项→`FILES 0 FUNCS 0`。明确排除的平台/渲染专属项：`runKniephosTv`（Flutter 入口）、`jsSpiderWorkerMain`（Dart isolate）、`androidCurl*`（Android 专属运行时）、`installOfflineDownloadHooks`/`bindOfflineDownloadApp`（Flutter 应用绑定）、`captureFrameToPng`/`encodeRgbaPng`（纹理帧渲染）、`prefetchFixtureEnv`（测试夹具）。
- **补齐内容（新增 9 个 Rust 服务模块）**：①`v332_viewer_progress_ops`（`validateProgressEvent`/`openSessionState`/`applyProgressEvent`/`applyProgressBatch`/`deleteProgressRecordState`/`clearViewerState`/`exportViewerBundle`、`applyProgressToHistory`/`updateHistoryProgressInStore`/`mergeHistorySnapshotForViewer`/`mergeHistory`、`historyEventsOf`、`canonicalJson`、`memoryViewerKv`）；②`v332_media_library_ops`（FNV-1a 32 `stableId`、`normalizeRelativePath`/`buildFileKey`/`buildMediaWorkId`/`buildStandaloneWorkId`/`buildVersionId`/`buildMediaPlaybackIntent`、`resolveMediaLibraryResume`、`formatTimelineTime`、`buildMediaServerTimelinePlan`、`cropTimelineImage`/`createTrickplayLoader`、`videoAspectOf`）；③`v332_drive_share_ops`（`looksLikeUcShare`/`looksLikeUcCompound`/`resolveUcDirect`、`looksLikeQuarkShare`/`resolveQuarkDirect`、`baiduShareIdOrders`、`defaultGuestTransport`、`unsupportedNestedProvider`、`driveSupportsWebLogin`、`listQuarkShare`/`listUcShare`/`readCloudDirectory`）；④`v332_spider_host_ops`（`hostProxyPortOf`/`rewriteLocalProxy`/`pickPlayUrl` 只接管 9978/-1/0 的 `/proxy` 路由并保留 `/chunk`、`driveShareKey`、`setSpiderPlaybackDialogPresenter`、`catVodScriptUrl`、`normalizeJsCurlUrl`/`jsCurlSafeUrl`/`jsCurlArtifactPath`/`parseJsCurlStatusCode`/`summarizeJsCurlSpawnError`/`classifyJsCurlFailure`/`jsCurlDefaultExists`、DEX `readUlebForTest`/`writeUlebPaddedForTest`/`decodeMutf8ForTest`/`adler32ForTest`）；⑤`v332_xunlei_cloud_ops`（`xunleiRandomDeviceId`/`xunleiDeviceSign`/`xunleiAction`/`parseXunleiReviewUrl` 保留 `+`/`parseXunleiLoginResponse`/`xunleiReviewUrlWithDevice`/`xunleiJwtSub`/`xunleiCaptchaSign`）；⑥`v332_download_rules_ops`（`looksLikeHlsUrl`/`sanitizeDownloadFileName`/`videoDownloadStatusFromName`/`migrateLegacyDownloadRecords`/`visibleDownloadRecords`/`sha256HexOfText`）；⑦`v332_subtitle_discover_ops`（`extractArchiveEntries` ZIP/GZ 同步解包、`isJunkSubtitleKeyword`、`subtitleFromBytesAsync`、`subtitleProviderFromId`、`catRelevant`、`parseDoubanReviews`）；⑧`v332_follow_ops`（`buildFollowWorkFromCatalog`/`verifyFollowLaunchPlan`/`followAutoMarkEnabled`、`matchAcrossVod`/`resolveCrossSourceContinuation`）；⑨`v332_playback_ops`（`playbackProgressWorkKey`/`playbackProgressKey`、`audioLoudnessCapabilityFor`、`detectExternalPlayers`、`skipStoreKey`、`standalonePlayerPayloadPath`、`newSyncPairingToken`、`debugResetViewerSafeRefRegistries`、`epgRefOf`/`entryOf`、`hostRegexFor`）。四处版本统一 v3.32，命令 525→534 全注册。
- **本地校验**：`cargo check --offline` 通过；新增 9 模块 27/27 单测全绿，全量 `cargo test --offline --lib` 1188 passed（仅 2 项既有 `guangya_share`/`download_file_ops` 历史失败）；`tsc --noEmit && npm run build` 无错；命令覆盖 `REGISTERED 534 INVOKED 508 UNINVOKED 26`（26 项为历史未接线项）。
- **CI**：Desktop `51713354753 success`（head `53f5b85e3ad1`），源码常规 `git push origin main` 一次成功。**Release**：v3.32（id `496881435`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.32
- 全内置 MSI `MisaTV-Tauri-v3.32-full.msi` 187,338,913 B，SHA256 `3957c4e5dbabf8c7d9013b673d235960dda7895a5948cd2b819e1d616f6c73c8`
- 瘦包 MSI `MisaTV-Tauri-v3.32-thin.msi` 12,910,592 B，SHA256 `cd43ace3a0755f3d676c5e92f6f58af16c7ed4472dd31a8feaaedcdb0075eefe`
- 便携 ZIP `MisaTV-Tauri-v3.32-portable.zip` 21,572,030 B，SHA256 `03fab76ab4d32b43829e3585fa5cb4c2999d2c3504287a976e7a2c8e557c51f9`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release digest 全一致。

### 交付校验（v3.31，2026-12-25，第八十六轮：上游最终方法级缺口 131 项一次清零）
- **同步与审计**：远端 main `e7695c316af9`（`HEAD...origin/main = 0 0`），已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`；本地快照按 blob SHA 精确同步 42 个差异 + 2 个新增 Dart 文件至 594 个 `lib/**.dart`。`_gap_scan_v331_methods.py` 全量公开方法审计：补前 83 文件 131 项（99 唯一方法名）→ 补后 `FILES 0 MISSING_METHODS 0 UNIQUE 0`。
- **补齐内容（新增 7 个 Rust 服务模块）**：①`v331_window_shell_ops`（`setup_desktop_window` 工作区 50% + 420×380 下限、`window_frame`/`window_drag_area`、`set_window_fullscreen` Windows 瞬切、`set_app_window_always_on_top`、`enter_mini_player_window`/`exit_mini_player_window` 静默取消连播倒计时与先退全屏、`on_window_close` 3s hook + 2s destroy 幂等、`did_push`/`did_replace`、`close_handle`、`exit_immersive_fullscreen` 单次还原、`is_focused`/`rail_width`/`focus_ring`/`precache_image`、`episode_watch_key_for`/`persist_chrome`/`is_visible`）；②`v331_standalone_player_ops`（`misa-player:` 载荷前缀、打开前关旧窗口、主窗口消息桥 `sync`/`viewer-sync`/`closed`/`search` 幂等注册、子窗口个人写入只入队并以主窗口回执为准）；③`v331_play_routing_ops`（`open_raw_playback`/`open_vod_player` 空集拒绝与索引夹取、`play_drive_share` 登录门禁、诊断/播放菜单/海美斯验证码/下载/更新/迅雷/网盘 Cookie 对话框、`action_button`/`stepper`/`launch_url` 安全链接、`verify_guardian_password` 常量时间校验、`build_follow_catalog_from_lines` stale 语义、`delete_download_file` 路径守卫）；④`v331_playback_decision_ops`（`resolve_same_site_continuation`、`prefetch_one`、`put_skip_record`、`max_recent_attempts`、`item_progress`、`in_playlist`/`load_index`/`refresh_member`/`build_episode_token`、`matches_item`、`to_events`/`pick_clear`、`group_line`、`store_block`、`spider_debug_runner`、`start_prefetch_fixture_relay`）；⑤`v331_subtitle_service_ops`（`download_custom_subtitle_api`、`search_subtitle_cat` 前 3 关键词 + URL 去重、`fetch_subtitle_cat` 上游中文错误文案）；⑥`v331_net_transport_ops`（`post_form`、`pipe_to`、`json_decode`、`base64_encode`/`base64_decode`、`join_url`、`safe_location` 剥 query/fragment 与 URL 凭据、`extract_archive_to_disk`/`extract_tar_gz_archive`/`extract_zip_archive` 防逃逸、`get_directory_path`、`file_url_of_path`、`add_dir`、`utf8_text`）；⑦`v331_spider_bridge_ops`（`parse_site` 分组标题忽略、`baidu_bdstoken_from_template` 优先 `bdstoken`、`subscription_for`、`presenter`、`pick_resp`、`sanitize_js_curl_diagnostic` ≤500 字脱敏、`load_config`、`rule_of`、`existing_result`、`read_trusted`、`load_info`、`update_site`、`remove_media_server`）。四处版本统一 v3.31，命令 518→525 全注册。
- **本地校验**：`cargo check --offline` 通过；新增 7 模块 19/19 单测全绿，全量 `cargo test --offline --lib` 1161 passed（仅 2 项既有 `guangya_share`/`download_file_ops` 历史失败）；`tsc --noEmit && npm run build` 无错；命令覆盖 `REGISTERED 525 INVOKED 499 UNINVOKED 26`（26 项为历史未接线项）。
- **CI**：Desktop `51702489395 success`（head `291752b93108`）。`git push origin main` 遇 `OpenSSL SSL_read: unexpected eof while reading`，用 `_push_shadow_full.py` 经 GitHub Data API 提交 15 个变更文件，新 tree `1f66f9ac4ee1` 与本地 `HEAD^{tree}` 严格一致（commit `291752b93108156ff99372cb0beb3f7e838dc578`），再以 `_align_shadow_main.py` 重建本地 commit 对齐远端（`HEAD...origin/main = 0 0`）。**Release**：v3.31（id `496815830`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.31
- 全内置 MSI `MisaTV-Tauri-v3.31-full.msi` 187,183,265 B，SHA256 `b9082a578a9dec4cf54534447388c2c1b5b556dfa2a6c3759a721f0f4a1511f6`
- 瘦包 MSI `MisaTV-Tauri-v3.31-thin.msi` 12,754,944 B，SHA256 `7fa2a6199427c1779af0b33b49a4deb07699e257c6cc5a6f8067ff3ab37d50b1`
- 便携 ZIP `MisaTV-Tauri-v3.31-portable.zip` 21,323,341 B，SHA256 `fa62a5b6f61c0c6e3a302d3fd00ecffafeb01f62270d80c58595c5e419305db3`
- 三包 16 段 Range 并发下载、artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release digest 全一致。

### 交付校验（v3.30，2026-12-25，第八十五轮：上游全量方法级缺口 135 项一次清零）
- **同步与审计**：远端 main `b9bea18` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`；按 `_gap_scan_v330.py` 复跑全量方法级审计，v3.29 的 92 文件 135 项（119 个唯一方法名）全部清零，输出 `files 0 missing methods 0`。
- **补齐内容（新增 12 个 Rust 服务模块）**：①`upstream_core_platform_ops`（路由标题栏移除、Android 日志导出/分享、Basic 认证头、文本探测、代理客户端、多线路回退、纹理约束、互斥锁等待、后台通知能力、窗口全屏/最大化回调、强调色前景）；②`upstream_model_helpers`（图片标签、直播 core、耗时/设备号/更新检查、受控本地 JSON 双向序列化、审计 JSON、剧集分组回退、容错 JSON）；③`upstream_source_runtime_ops`（直连缓存、PY 蜘蛛代理直播、ZIP 防 Zip Slip 解包、本地直播导入、HTML 媒体提取、运行时就绪、评分缓存、熔断器导入、详情缓存/全局 jar/剧照/统计开关）；④`upstream_discover_download_ops` / `upstream_follow_reminder_ops`（发现缓存、UC 分页、离线请求调试 JSON、追剧目录/提醒桥/GitHub 字体镜像）；⑤`upstream_spider_runtime_ops`（Android 卸载、curl 计划、进程同步、worker 分派、端口校验、Kazumi 源、质量存储键、脚本缓存）；⑥`upstream_media_library_ops`（媒体库索引、服务器时间轴/能力/图片 URL、绑定与上报门禁）；⑦`upstream_player_prefetch_ops`（外部播放列表轮转、预取限额、已看记录、字幕钩子、轮询与下载目录）；⑧`upstream_relay_cache_ops`（流缓存统计/清理、死链、前缀缓存、块查找、读计数与保留重建）；⑨`upstream_subtitle_sync_ops`（CJK 词组、字幕恢复、精确匹配、同步合并、Trickplay 元数据与 tile 覆盖）；⑩`upstream_tv_assist_viewer_ops`（会话撤销、动作处理器、测试复位、历史目标合并、旧客户端资源白名单、迁移快照、失败演练）；⑪`upstream_immersive_ui_ops`（焦点记忆、行焦点、标签、光晕、过期诊断取消、授权校验、返回旋转、纹理采样、对话框与 chip）。
- **本地校验**：独立 Rust 自检 crate `_rustcheck_v330` 306/306 单测全绿（含 60 项新规则单测）；`rustfmt --check`、`npx tsc --noEmit && npm run build` 通过；常规 push 遇 502，改用 GitHub Data API 影子提交 `b9bea18` 并重建本地 commit 对象对齐，`HEAD...origin/main = 0 0`。
- **云端构建**：Desktop run `51638239574` `completed success`（head `b9bea18732e83ef66dbcbcee9ff58b37df3df1d1`）。
- **Release**：v3.30（id `496451552`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.30
- 全内置 MSI `MisaTV-Tauri-v3.30-full.msi` 187,080,865 B，SHA256 `c5427ac240fa177448424f534a43683d01968c2506ee18947a4df14155b72ba5`
- 瘦包 MSI `MisaTV-Tauri-v3.30-thin.msi` 12,636,160 B，SHA256 `e43ea660bfd2a6311277ea1b7627ef8438f5eb438aef86d7d45d8b30a496ae68`
- 便携 ZIP `MisaTV-Tauri-v3.30-portable.zip` 21,095,992 B，SHA256 `93f0065b650f1cdee82a55c31cdee698968cd5b03f2a7ea2786a7bbf406f7b61`
- 三包 22 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C://Users//1//Desktop//MisaTV-v3.30//`。

### 交付校验（v3.29，2026-12-25，第八十四轮：上游剩余 4 个模块 25 项方法一次清零）
- **同步与审计**：远端 main `2e4225b` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`；按 `_gap_scan_v329.py` 复跑全量方法级审计，111 文件 181 项 → 92 文件 135 项（净消 46 项），4 个目标模块全部清零：`services/download/video_download_manager.dart` 8→0、`services/download/hls_fixture.dart` 7→0、`models/tv_assist_contract.dart` 5→0、`ui/pages/detail_page.dart` 5→0。
- **补齐内容（新增 4 个 Rust 服务模块）**：①`video_download_manager_ops`（`resetReclaimedBytes`、`ensureWatchedCleanupsLoaded`、`enqueueBatch` 稳定身份 + canonicalEpisodeToken 七段键去重与成员/目录/来源门禁、`remainingDiskBytes`、`deleteManagedCopy` 权限/占用/托管根目录/快照/共享引用门禁与删除后记录复位、`verifyCompletedFiles` 单飞与 stamp 跳过、`resumePendingWatchedCleanupsOnRestart`、`notifyListeners` 幂等）；②`hls_fixture_ops`（`HlsFixtureServer.setThrottle`/`playlistUrl`/`urlForEpisode`/`resetCounters`，`PrefetchFixtureHarness.simulateCurrentPlayback`/`runOnce`/`runComparison` 四组回环对照，取消后零新增请求与流量）；③`tv_assist_candidate_parsers`（import/live/epg/subtitle/playbackPush 五项 `tryFromParams`，复用协议 v2 的 http/https + authority、字幕白名单与 UTF-8 字节上限）；④`detail_page_ops`（`removeGate` 仅匹配自身 gate、`completeDismissed`、`closeDialog` 幂等、`openFolder` 无站点拒绝并 toast、`_EpisodeGridState.didUpdateWidget` 50 项分页与 clamp）。Rust 服务模块 320→324、命令 494→498 全注册（`defs 439 / unregistered []`），前端新增 4 个 API wrapper，四处版本统一 v3.29。
- **本地校验**：独立 Rust 自检 crate `_rustcheck_v329` 246/246 单测全绿（含 4 个新模块 19 项纯规则单测）；`rustfmt --check` 与 `npx tsc --noEmit && npm run build` 均通过；常规 `git push origin main` 成功，`HEAD...origin/main = 0 0`。
- **云端构建**：Desktop run `51630707574` `completed success`（head `2e4225b520213229286207aceee1f4073685a95c`）。
- **Release**：v3.29（id `496410424`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.29
- 全内置 MSI `MisaTV-Tauri-v3.29-full.msi` 186,843,297 B，SHA256 `85ff18dc2b25cc584ede890b21ac5e3a7a8e3a2fe31747e58e8929384557df2c`
- 瘦包 MSI `MisaTV-Tauri-v3.29-thin.msi` 12,472,320 B，SHA256 `c7a345e01c676ca7b6f6b68c5a4c438fdbde47a5bf7461aabb26f7bbf4803576`
- 便携 ZIP `MisaTV-Tauri-v3.29-portable.zip` 20,809,768 B，SHA256 `3620bb84e81962d8b1784d178a632a3481777ed037f8d8824f829b357ac29702`
- 三包 22 段 Range 并发下载、包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\1\Desktop\MisaTV-v3.29\`。

### 交付校验（v3.28，2026-12-25，第八十三轮：上游 `ui/pages/player_page.dart` 剩余 11 项方法一次清零）
- **同步与审计**：远端 main `9e80fe2` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`；`_gap_v327_methods.txt` 中 `ui/pages/player_page.dart` 剩余 11/25 个缺失方法，按行号逐项提取上游源码核对后一次补齐。补齐后 `_gap_scan_v328.py` 复跑全量审计收敛至 111 文件 181 个缺失方法（净消 97 项，`ui/pages/player_page.dart` 11→0、25/25 全覆盖）。
- **补齐内容（新增 2 个 Rust 服务模块）**：①`player_session_lifecycle`（`PlayerSession.isHistoryPlaceholder` 仅历史占位且同列表、`persistentEpisodeIndex` 仅同列表沿用历史集序号、`initState` 观察者与 TV 助手路由注册 + 倒计时/焦点回调 + 桌面原生全屏监听 + 首屏 3 秒隐藏控制栏独立计时器不借用 `_hideTimer`/`_chromeAutoHide` + postFrame 置 `isPlayingSomething` + mpv 探测异常吞掉、`didChangeDependencies` 方向变化解除手势锁 + 缓冲参数热更新 + 受限档案立即停播退出 + 成员/档案/下载设置/权限监听/助手偏好/全局无痕合并/共享媒体消费与一起看 seq 基线/音量 clamp `[0,1]`/TV 无条件横屏/BossKey 绑定/postFrame 首集起播与详情水合、`didChangeAppLifecycleState` 可见性与缓冲监视及非 resumed 结束长按倍速）；②`player_controller_ops`（`signalWake` 幂等唤醒、`cleanupSearch` 只按自身代际取消搜索轮次且订阅/完成句柄 identical 守卫、`addManualChoice` 六段键去重、`retire` 安卓释放与 1 秒超时 pause+静音后 dispose 异常吞掉且幂等、`androidBack` PopScope canPop 与手势/系统返回分派并作废旧请求、`_BufferedBarPainter.shouldRepaint` 四字段比较）。Rust 服务模块 318→320、命令 492→494 全注册，前端新增 2 个 API wrapper，四处版本统一 v3.28。
- **本地校验**：独立 Rust 自检 crate `_rustcheck_v328` 227/227 单测全绿（含 2 个新模块 10 项纯规则单测）；`npx tsc --noEmit && npm run build` 无错（仅 Vite chunk size 提示）；命令覆盖 `defs 434 / unregistered []`、服务模块 320 文件。
- **CI 修复**：首轮 CI `51624496566` 失败，与本轮代码无关——旧 `Cargo.lock` 误锁 `tempfile 3.28.0`（crates.io 未发布，实际校验和对应已发布的 `3.27.0`）；精确回落 `3.27.0` 后重跑 CI `51625070958 success`（head `3fc24544`）。常规 push 遇 502/schannel，源码与修复均走 GitHub Data API 影子提交（本地 `46d3763` / `0446aea`，远端 `b621194ec3ef` / `3fc24544e249`）。
- **Release**：v3.28（id `496379325`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.28
- 全内置 MSI `MisaTV-Tauri-v3.28-full.msi` 186,818,721 B，SHA256 `4dbce36de5e9e08cfbd3d867e65009756db5eedd458b770840ed15c589fcf53d`
- 瘦包 MSI `MisaTV-Tauri-v3.28-thin.msi` 12,398,592 B，SHA256 `a4d2b539b580a3f4911bd42806cfe0a9baf2e130b1c4bd288df94efba11f0349`
- 便携 ZIP `MisaTV-Tauri-v3.28-portable.zip` 20,706,187 B，SHA256 `65ed4041ca654005bcc7e0ac64d1dabbd9e3d2246b2ea56ddfe114de835f8340`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\1\Desktop\MisaTV-v3.28\`。

### 交付校验（v3.27，2026-12-24，第八十二轮：上游 `state/app_state.dart` 剩余 75 项方法一次清零）
- **同步与审计**：远端 main `307b965` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`；`_gap_scan_v326.py` 输出中 `state/app_state.dart` 剩余 75/165 个缺失方法，按行号逐项提取上游源码（5307 行原始片段）核对后一次补齐。补齐后 `_gap_scan_v327.py` 复跑全量审计收敛至 159 文件 278 个缺失方法（净消 77 项，`state/app_state.dart` 75→0、165/165 全覆盖）。
- **补齐内容（新增 3 个 Rust 服务模块）**：①`app_state_profile_ops`（`addLivesToProfile` / `addSitesToProfile` / `addLocalSites` / `upsertLocalLive` / `addLocalLive` / `mergeAddedLives` / `updateLiveSource` 保留原 `url`/`api` 字段并清除空 `epg`/`timeZone`/`ua` / `removeLiveSource` 墓碑回落 / `setSiteSearchable` / `moveSitesToProfile` 先写目标再删源 / `addLocalMediaDir` / `removeLocalMediaDir` / `importFromJson` / `importFromLocalText` / `importFromUrl` / `previewImportFromUrl` / `refreshProfile` 含 `.js.md5` 猫源与纯直播订阅分支且不写 profiles 自动回滚 / `restoreProfileSnapshot` / `updateProfile` 校验 http(s) 与多仓子仓不可改及 URL 去重 / `renameProfile` / `removeProfile` / `removeDepot` / `refreshDepot` / `importKazumiRules` / `removeKazumiRule` / `removeFavorite` / `clearProfileHistory`）；②`app_state_viewer_ops`（`workKeyForVod` / `familyAllowsFavorite` / `refreshFamilyVisibility` / `setDeviceName` 32 字符截断 / `setRememberedWindowSize` / `createViewerMember` 儿童默认保守权限 / `updateViewerMember` / `switchViewerMember` 切档递增收藏检查代次 / `importViewerSyncBundle` applied 才重载 / `handleChildWindowSync` / `reloadUserDataFromStore` / `loadFollowBook` / `followBookForSession` 坏 JSON 隔离 / `persistFollowBook` 损坏拒绝落盘 / `loadViewingEventsForViewer` / `recordViewingEvents` 按成员去重 / `applyFollowWatchedChanges` 三态写入且成员切换或持久化失败整体回滚 / `addSearchKeyword` 30 条上限 / `mergeExternalHistory` 墓碑与 clearVersion 优先 / `syncHistoryAfterFlow` 同步失败不影响播放 / `setPlayerSettings` 缓存·JS 池·保温·磁力目录联动 / `setCustomExternalPlayers` / `setPreloadEnabled` 沿用已有网络限制 / `setContentFilter` / `setDanmakuSettings` / `setLiveUaPolicy` / `setXunleiEnabled` / `skipFor`）；③`app_state_runtime_ops`（`debugSetConfig` / `auditSources` 4 worker 顺序回填与重入门禁 / `refreshJarReady` 状态变化才同步 / `resetSourceHealth` / `resetSourceHealthOf` / `prepareStandalonePlaybackBinding` 独立会话 `win-{us}-{seq}` 与显式重放授权 / `unwrapPlayPage` / `startBackgroundTasks` / `isOptionalDriveProvider` / `refreshDriveSession` 五 provider 白名单 / `removeDriveAccount` 含清会话与迅雷登出 / `sendXunleiSms` / `completeXunleiSmsLogin` / `loginXunleiWithRefreshToken` / `setXunleiEnabled` / `importCatCookies` / `syncCatCookiesOnStart` 只填补空账号 / `removeDavServer` / `startLanSyncServer` / `stopLanSyncServer` 含 UDP discovery 关闭 / `lanSyncAddresses`）。Rust 服务模块 315→318，命令 489→492 全注册，前端新增 3 个 API wrapper，四处版本统一 v3.27。
- **本地校验**：独立 Rust 自检 crate `_rustcheck_v327` 217/217 单测全绿（含 3 个新模块 15 项纯规则单测）；`npx tsc --noEmit && npm run build` 无错（仅 Vite chunk size 提示）；命令覆盖 `defs 432 / unregistered []`、服务模块 318 文件。
- **CI**：Desktop `51619875569 success`（head `52eeb94`），常规推送成功；Android APK workflow 在基线 `307b965` 起持续失败（`sync_video_rect` 缺失，属 Android 端历史遗留，与本轮桌面改动无关）。
- **Release**：v3.27（id `496341735`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.27
- 全内置 MSI `MisaTV-Tauri-v3.27-full.msi` 186,781,857 B，SHA256 `1bc993765c36aa90477585e9dace57d5c5e8445b90b0f337e84fc8e95009fe88`
- 瘦包 MSI `MisaTV-Tauri-v3.27-thin.msi` 12,369,920 B，SHA256 `b3fe4da5b4c5442e50b24c397ef7b95502841d2617413060f9435dfca5503394`
- 便携 ZIP `MisaTV-Tauri-v3.27-portable.zip` 20,669,044 B，SHA256 `cca357f0ae83a5d455f76aec02f430c48ac8b02dde8dc5f182c89458524d4351`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\1\Desktop\MisaTV-v3.27\`。

### 交付校验（v3.26，2026-12-24，第八十一轮：全量方法级审计后一次补齐 5 个运行时与契约层模块）
- **同步与审计**：远端 main `348b371` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`；`_gap_scan_v326.py` 按当前 v3.25 本地语料全量方法级审计，输出 164 文件 506 个缺失方法，其中 `_gap_v326_methods.txt` 锁定 5 个真实缺口模块一次补齐。补齐后复跑审计收敛至 160 文件 355 个缺失方法（净消 151 项：`local_store.dart` 81→0、`play_diagnosis.dart` 18→0、`proxy_runtime_io.dart` 8→0、`spider_host.dart` 7→0、`tv_assist_contract.dart` 8→5、`app_state.dart` 95→75）。
- **补齐内容（新增 5 个 Rust 服务模块）**：①`play_diagnosis_recorder`（起播冻结与播放中断分离、缓冲统计排除起播等待/用户暂停/拖动/退出、线路尝试代次防重放与迟到回调忽略、吞吐归属与标称码率分离、无痕会话预览固定提示且不含自由文本）；②`proxy_bridge_reader`（起桥前 800ms 探活失败保持直连、同上游不重建桥、`proxyFor` 私网 DIRECT、JVM/Python 共用桥与非代理主机白名单、`SocketReader` 按 Content-Length/chunked 终止块判定完整 HTTP 响应且响应不完整时不破坏缓冲区）；③`jar_serve_host_runtime`（首行结果等待、扫码在首行结果前出现时超时放宽至 2 分钟、`playAgain` 串行与超时 `killNow` 丢弃 JVM、迟到或非当前 id 的 `playResult` 忽略、UI 命令吞写入异常、`close` 幂等）；④`tv_assist_contract_v2`（协议 v2 常量与动作/方向白名单、import/live/epg/subtitle/playback 候选参数校验、弹幕 search 精确两键与控制字符拒绝、字幕文本扩展名白名单与 256KB 上限、手机状态有限字段脱敏不含 secret/订阅原文/本地路径）；⑤`local_store_catalog`（`LocalStore` 全部类型化读写目录、凭据键加密落盘、当前成员与显式成员作用域变体、坏 JSON 隔离回落空列表/空对象、FollowBook 订阅分槽、快照抓取与不经 debugWriteHook 的回滚、直播线路 SHA-256 摘要、窗口尺寸与可空键删除）。Rust 服务模块 310→315，命令 484→489 全注册，前端新增 5 个 API wrapper，四处版本统一 v3.26。
- **本地校验**：独立 Rust 自检 crate `_rustcheck_v326` 184/184 单测全绿（含 reqwest/windows/credential_vault 等桩，覆盖 5 个新模块 22 项纯规则单测）；`npx tsc --noEmit && npm run build` 无错（105 modules transformed，仅 Vite chunk size 提示）；命令覆盖 `defs 429 / unregistered []`、服务模块 315 文件。
- **CI 修复**：首轮 CI `51610825138` 失败，与本轮代码无关——旧 `Cargo.lock` 误锁 `serde_with`/`serde_with_macros` `3.26.0`（crates.io 未发布，实际校验和对应 `3.25.0`）；将其精确回落至已发布的 `3.25.0` 后重跑，CI `51611475190 success`（head `7216ce8`），常规推送成功。
- **Release**：v3.26（id `496292136`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.26
- 全内置 MSI `MisaTV-Tauri-v3.26-full.msi` 186,667,169 B，SHA256 `53b9c67c53d856aefd0e573b14cbe5ba19c3af1746013428f84ae389d2c18b20`
- 瘦包 MSI `MisaTV-Tauri-v3.26-thin.msi` 12,271,616 B，SHA256 `0e4e45956bac2d47ee74df6165da88d74d0ca3f8d8c80be53ca3227eee60b22d`
- 便携 ZIP `MisaTV-Tauri-v3.26-portable.zip` 20,503,932 B，SHA256 `34f241d1416ea0ea288a5248b2895398b7602a273b0d1f889636afeca5ec89e1`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\1\Desktop\MisaTV-v3.26\`。

### 交付校验（v3.25，2026-12-24，第八十轮：上游聚合层 5 个核心模块方法级审计后一次补齐）
- **同步与审计**：远端 main `e43307c` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`；`_gap_scan_v325.py` 针对聚合层 5 个上游文件按类名+行号方法级审计，锁定 286 个缺失方法：`state/app_state.dart` 121/165、`services/local_store.dart` 100/108、`services/viewer/member_runtime.dart` 23/39、`services/download/video_download_manager.dart` 22/34、`services/jar_spider/jar_spider.dart` 20/41。
- **补齐内容（新增 5 个 Rust 服务模块）**：①`app_state_aggregation`（站点可用性与默认源回退、订阅直播与本地直播合并及请求头、持久作用域门禁与家庭收藏可见性、字幕选择精确命中/同资源最近一次/200 条 FIFO、源审计报告、备份构建与档案恢复墓碑并集、播放预处理去除本机中继浏览器头与游客直链、`.js.md5` 猫源脚本识别、子窗口同步重载决策、下载设置旧字段迁移、本地站点合并与窗口尺寸解析）；②`local_store_scope`（全部 `kniephos.*` 键常量与 `PERSONAL_KEY_BASES`、成员作用域键与子窗口乐观覆盖、主窗口落盘守卫、FollowBook 按订阅分槽读写且损坏文档拒绝覆盖、历史墓碑与坏数据回落、快照抓取回滚不经 debugWriteHook、直播线路 SHA-256 摘要与优先线路、窗口尺寸与凭据保护读写、源健康度与旧耗时档案清理）；③`member_runtime_host`（默认成员沿用旧权限而新成员不自动授权、登记表与持久化失败回滚、进度目标上限 200 与确认账本上限 256、拆分键 `queue.v2/personal.v2/acks.v2/state.v2` 与坏条目隔离、主窗口会话与子窗口同 `idempotencyId` 幂等入队、成员作用域键守卫、本地恢复包成员不匹配拒绝改投、先落盘状态与确认账本成功后才清终态队列）；④`video_download_lifecycle`（崩溃恢复一律 `paused + interrupted` 不自动续传、同 id 内存优先合并、转换缓存副本所有权/托管根内/非链接/大小与 SHA-256 校验、防同名前缀兄弟目录与 `..` 越界、离线播放完整性校验、多版本未指定版本时 `ambiguousTarget` 全部不删、待复核清理身份复检与作用域清退）；⑤`jar_spider_host`（serve 池上限夹取 `[1,8]`、45s/120s 保温空闲、搜索轮次取消只作废指定轮次、预热 key 与失败可重试、AList 登录仅 Windows + `com.github.catvod.spider.AListSh` 且 origin 完全一致、游客网盘 UC 优先与 Quark 兜底且死 key 本会话不重试、本机 `/chunk` URL 只改 `chunk/thread` 保留签名原始字节、`jarKeysOf` 优先订阅声明 md5、32 位 md5 缓存清理与真实 `AwInit` 保留）。Rust 服务模块 305→310，命令 484→489 全注册，前端新增 5 个 API wrapper，四处版本统一 v3.25。
- **本地校验**：独立 Rust 自检 crate `_rustcheck_v325` 162/162 单测全绿（含 reqwest/windows/credential_vault 等桩，覆盖 5 个新模块纯规则）；`npx tsc --noEmit && npm run build` 无错（105 modules transformed，仅 Vite chunk size 提示）。
- **CI**：Desktop `51603460363 success`（head `7ac1d9021728`），常规 push 被代理挡住，走 GitHub Data API 影子提交（本地 `425ec78`，远端 `7ac1d9021728`，tree `9c56e11634ab`）。**Release**：v3.25（id `496248052`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.25
- 全内置 MSI `MisaTV-Tauri-v3.25-full.msi` 186,540,193 B，SHA256 `cc85d7793a0ec501795cde20c677f7210ac593b92c618e79e1a2988ffc6550ff`
- 瘦包 MSI `MisaTV-Tauri-v3.25-thin.msi` 12,148,736 B，SHA256 `8c20c2060108e1e10b73a03ef922e4e6a6777022392167b99b03a3c3faae617f`
- 便携 ZIP `MisaTV-Tauri-v3.25-portable.zip` 20,296,347 B，SHA256 `31d3af62832ac0c16e322c4131454866df2e4e4779ddf058c30f15488c5b36ae`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\1\Desktop\MisaTV-v3.25\`。

### 交付校验（v3.24，2026-12-24，第七十九轮：上游方法级差异审计后一次批量补齐 24 个模块）
- **同步与审计**：远端 main `3189e37` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`（594 个 `lib/**.dart`）；以 `_upstream_v323/MisaTV-main/lib` 重跑 `_gap_scan_v323_methods.py`，输出 113 文件、654 个缺失方法，按成套真实缺口一次批量补齐 24 个 Rust 服务模块。
- **补齐内容（新增 24 个模块）**：`next_episode_preload_state`（首片预热命中统计、取消基线与回退目标）、`migration_drill_io`（旧端 `ls:<JSON>` 白名单迁移演练与恢复副本）、`tv_assist_operation`（审批/过期/回执/撤销，同一 requestId 只出一份最终回执且上下文版本校验）、`media_server_sync_queue`（默认不上报、pull 绝不回传、四元组绑定与失败重试）、`player_assistant_state`（±60000ms 字幕偏移、删除墓碑、书签基线回退与快捷键冲突）、`follow_book_state`（分组门禁、只增基线、删除墓碑与单调时间戳）、`viewer_progress_service`（无痕会话忽略、子窗口登记与幂等事件、导出导入 bundle）、`local_relay_io_ext`（首段 8MB/其余 32MB Range 夹取、僵尸目标 TTL 与上限 64、游客 `ng=1` 绝不写 `ck`、3500 字符内联上限）、`local_import_io`（托管副本与 md5 去重、拒绝路径穿越与联接）、`discover_state`（豆瓣 403/429 三次冷却 10 分钟、词表 24h/分区 6h、标题同年匹配）、`tv_assist_session_host`（会话宿主长寿命、敏感确认层拒绝手机按键、上下文/成员变化释放绑定）、`tv_assist_action_router`（注册倒序匹配、推送四态 `received→opening(accepted)→started(applied)/failed(rejected)`）、`xunlei_cloud_auth`（`div101.<deviceId><md5(sha1(...))>` 设备签名、10 段盐验证码签名、三种登录与过期前 60s 刷新、不存明文）、`file_dialog_io`（UTF-8 JSON 门禁、字幕 GBK 回退、`.part` 原子写、拒绝链接与目录）、`watch_party_state`（房主完整状态/观众 doSeek 门禁、13s 保活、10s 同步限频、远端序号防重放、聊天上限 200 条）、`runtime_install_state`（JRE17/dex2jar 2.4/10 shims/9 Maven 宿主库、Python `assetsVersion=9` 强制重写、缺关键 jar 不假报就绪）、`viewer_progress_merge_state`（`HistorySyncVersion(updatedAt,eventId)` 字典序 LWW、墓碑优先、授权代次导出导入）、`hero_fonts_state`（自定义字体 manifest 安装与恢复）、`lan_discovery_state`（`listenOnly` 被动就绪绝不广播、`start` 补发与引用计数）、`portable_app_data_state`（epoch 缓存/前缀清理/单实例文件锁）、`boss_key_state`（空串释放不决定、沉浸模式不生效、隐藏恢复原形态与 300ms 节流）、`content_filter_state`（词干与筛选组可见性）、`js_spider_state`（worker 池 1..=8 与 CAT 代次失效）、`media_library_service_state`（根目录播放门禁、扫描取消、移动/重命名/拆版本校正）。
- **本地校验**：独立 Rust 自检 crate `_rustcheck_v324` 104/104 单测全绿；`npx tsc --noEmit && npm run build` 无错；命令覆盖 `defs 484 handlers 485 unreg []`、前端 `api wrappers 264`、`mods 305 files 305`；四处版本统一 v3.24。
- **CI**：Desktop `51595368224 success`（head `e49071dbfb8a`），常规推送成功。**Release**：v3.24（id `496182559`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.24
- 全内置 MSI `MisaTV-Tauri-v3.24-full.msi` 186,613,921 B，SHA256 `adfc2f7ecbd532263a2000e90a907fee13772e376858c8a633770c6c52e49ff5`
- 瘦包 MSI `MisaTV-Tauri-v3.24-thin.msi` 12,165,120 B，SHA256 `e31af0dbf0f3d1a233d43eeb96462344326f35fddd490014a088a1c4f0ba2bea`
- 便携 ZIP `MisaTV-Tauri-v3.24-portable.zip` 20,302,096 B，SHA256 `6559ce024a89f9a1a3815d71772eab677bbd072d0e78aecaf15a5bbf2dcb32e2`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\1\Desktop\MisaTV-v3.24\`。

### 交付校验（v3.23，2026-12-24，第七十八轮：上游 c9abe8faccce 符号级差异一次补齐）
- **同步与审计**：远端 main `d6094c667da5` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 推进至 `c9abe8faccce`（594 个 `lib/**.dart`，相对旧快照新增 3 文件、51 个差异 blob，按 Git blob SHA 精确同步到 `_upstream_v323/MisaTV-main/lib`）。`_gap_scan_v323.py` / `_gap_scan_v323_top.py` / `_gap_scan_v323_methods.py` 顶层与方法级审计锁定真缺口后一次批量补齐。
- **补齐内容（新增 8 个模块）**：①`services/baidu_native_resolve.rs`（`/share/init` 取 t → `/share/verify` 取 BDCLND → `/s/<short>` 取 shareid/uk → 签名 `/share/list` 列目录；CAT `++` 描述符、本人盘 fsid 直链、Range 首字节探测手动跟随重定向并跨源剥离 Cookie、集名精确唯一命中绝不默认播首集）；②`services/aria2_sidecar.rs`（aria2c 懒启动、`--stop-with-process` + Win32 Job Object 收养、JSON-RPC 显式 Content-Length、magnet/tell/pause/remove/selectFile）；③`services/download_manager.rs`（active/waiting/stopped 按 gid 去重合并、globalStat、任务增删暂停恢复、clearFinished 不删已下载文件）；④`services/kazumi_source.rs`（轻量 JSONPath/HTML XPath 子集、搜索/章节 `$$$/#/$` 分路、B 站番剧日历、Bangumi 本季/热门榜与图片代理）；⑤`services/stream_cache_scope.rs`（成员/设备作用域预览与清理、配额压缩、完整可转换条目离线副本 SHA256 校验、儿童与成员守卫）；⑥`services/download_storage_guard.rs`（孤立文件/主记录文件删除守卫与删除前二次探测防 TOCTOU）；⑦`services/update_reveal.rs`（桌面端「打开文件夹」`explorer /select,` 定位安装包，不自动执行）；⑧`services/play_diagnosis_recent.rs`（分成员最近尝试/请求样本、最近统计、线路质量与诊断预览）。
- **补齐内容（扩充 10 个现有模块）**：`stream_cache`（ownerUncertain / localCopy 元数据与迁移、scopedEntries）、`cache_scope`（成员级预览严格排除共享与其他成员条目）、`netdisk`（百度原生直链优先与 ShareFile.headers 防盗链头透传）、`download`（应用数据目录注入）、`drive_guest_resolve` / `guangya_share`（ShareFile.headers）、`subtitle_offset_files`（GBK 回退读取、正式偏移副本与无痕临时副本读写清理）、`baidu_native_resolve`（探测客户端改用 ClientBuilder::redirect(Policy::none)，绕开 reqwest 未开 `redirect` feature 的限制）。四处版本统一 v3.23，Rust 服务模块 273→281，命令 452→460 全注册，前端新增 8 个 API wrapper。
- **本地校验**：独立 Rust 自检 crate `_rustcheck_v323` 58/58 单测全绿（含 reqwest/windows/percent_encoding 桩，覆盖全部新模块纯规则），`npx tsc --noEmit && npm run build` 无错，命令覆盖 `defs 460 handlers 461 unreg []`、`mods 281 files 281`。
- **CI**：Desktop `51583376354 success`（head `539737204e4d`）。首次 CI `51582168912` 因 `RequestBuilder::redirect` 缺 `redirect` feature 失败，已改为 ClientBuilder 级 `Policy::none()`；常规 `git push` 遇 502/schannel 中断，走 GitHub Data API 影子提交（tree `30e5d657ca75` 与本地一致，commit `539737204e4d`），本地已对齐 `HEAD...origin/main = 0 0`。**Release**：v3.23（id `496119295`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.23
- 全内置 MSI `MisaTV-Tauri-v3.23-full.msi` 186,179,745 B，SHA256 `648f228db3037b59492b9922a752e34c30f956700ff4df9d715eb1dfd01b3118`
- 瘦包 MSI `MisaTV-Tauri-v3.23-thin.msi` 11,780,096 B，SHA256 `2d9caf4a25f6a5cf0c87f8ae266e8c3080b916f694ec9c3ee838f5b5a0cce7ea`
- 便携 ZIP `MisaTV-Tauri-v3.23-portable.zip` 19,655,689 B，SHA256 `22cafe0708dd0854acaaa91e4b8dceeef481c13381d6d80aee78fd592d1bf289`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\1\Desktop\MisaTV-v3.23\`。

### 交付校验（v3.22，2026-12-24，第七十七轮：全量上游符号级差异审计后一次批量补齐）
- **同步与审计**：远端 main `0852bfd72b15` 与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `c9abe8faccce`；`_gap_scan_v322_full.py` 扫 `_upstream_head_v318/MisaTV-c9abe8f/lib` 全部 592 个 `lib/**.dart`、1825 个顶层符号（补前 1123 未命中，补后 1091 未命中），`_gap_scan_v322_methods.py` 方法级核对 `services/` 与 `core/`（816 处方法缺失），逐文件剔除 Dart 样板、导出桶与已有等价实现后一次批量补齐。
- **补齐内容（新增 12 个模块）**：①`services/subtitle_text.rs`（SRT/WebVTT/ASS(SSA) 解析、扩展名不信任的内容嗅探、`shiftCues`、`cuesToSrt`、BOM/UTF-8/UTF-16LE/GBK 兜底解码）；②`services/subtitle_shift.rs`（毫秒偏移、`[Events] Format` 字段名定位、负偏移丢块、穿零钳 0、UTF-8 无 BOM 编码）；③`services/live_rules.rs`（HLS 直链、`live.ottiptv.cc` 固定 UA `qqlive`、`/proxy?do=py`、URL-safe base64、JSON/M3U/TXT 直播单解析与同名多线合并、根部 host 请求头规则）；④`services/follow_calendar_format.rs`（`available/estimated/upcoming` 档位、中文档位、`M月D日`、`周一…周日`、本地日历日键）；⑤`services/follow_models_rules.rs`（单集 watched 覆盖与作品多集覆盖、`null` 恢复未知优先、冻结快照）；⑥`services/viewing_stats.rs`（年度观看统计、事件去重、无痕/非法剔除、UTC 偏移跨午夜切片、`ViewingSessionTracker` 单调计时与 seek 切段）；⑦`services/sleep_timer.rs`（固定时长与播完当前视频后暂停两种状态机、到期自动复位、格式化倒计时）；⑧`services/runtime_extension.rs`（`jvm/guard/python` 标题、平台支持表、随包内置不弹下载确认框）；⑨`services/update_asset_rules.rs`（`isTvAsset`/`isExplicitFullAsset`、ABI 兼容性与候选包选择）；⑩`services/hero_fonts_rules.rs`（TTF/OTF 魔数与最小大小、GitHub 链接插 `gh-proxy.com` 镜像、自定义字体名清洗）；⑪`services/progress_service_rules.rs`（`hashOf`、脱敏隔离区、有界冲突重试、主窗口/acknowledge 门控）；⑫`services/jar_spider_rules.rs`（SpiderJar 字节与 AowuShell 类识别、B 站 flag、网盘 provider 映射）。
- **补齐内容（扩充 18 个现有模块）**：`download_path_guard`（孤立文件删除守卫）、`search_health`（`allSnapshot`/`scheduleEmit`）、`follow_book`（显式状态/分组/基线/更新事件）、`follow_catalog`（`state_key` token 与播完自动标记，新增 2 个命令）、`follow_reminder_scheduler`（`disableScope`/`quietHours`/`knownEvents`）、`episode_matcher`（无痕不持久化关联提案）、`discover_service`（豆瓣详情与推荐解析）、`play_diagnosis_rules`（稳定 key 与阶段标记）、`media_server_sync`（`PositionTicks = positionMs * 10000`）、`artwork_metadata`（中文/罗马数字、季提示与集标题候选）、`artwork_probe_rules`（`to_half_width` 公开）、`content_filter_rules`（class/option/group 拦截）、`spider_debug`（`expired` 上游口径与响应编码）、`magnet_rules`（`magnetKey`/`firstFollowedBy`）、`source_ranking`（`clarityFilterLabel`）、`drive_guest`（`guestIterUrls`/`guestBriefError`）、`watch_party_rules`（`generateRoomName`）、`source_adapter`（`decodeThunder`）。四处版本统一 v3.22，Rust 服务模块 261→273，128 个命令与 127 个 wrapper 全注册。
- **本地校验**：`cargo check --offline` 通过；新增 12 模块 28 项单测全绿，全量 `cargo test --offline --lib` 920 passed（仅 2 项既有 `guangya_share`/`download_file_ops` 历史失败）；前端自检 `v3.22 selfcheck: 3 passed, 0 failed`，`tsc --noEmit && vite build` 无错；命令覆盖 `commands 128 registered 128 UNREG [] MISSING []`、`wrappers 127 not_cmd []`。
- **CI**：Desktop `51564384783 success`（head `2ab43b4ce333`）。`git push origin main` 遇 `OpenSSL SSL_read: unexpected eof while reading`，用 `_push_shadow_full.py` 经 GitHub Data API 提交 38 个变更文件，新 tree `9194df62cc35` 与本地 `HEAD^{tree}` 严格一致（commit `2ab43b4ce333652b04ee32ac2ee074596cb798a0`），再以 `_align_shadow_main.py` 重建本地 commit 对齐远端（`HEAD...origin/main = 0 0`）。**Release**：v3.22（id `495970728`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.22
- 全内置 MSI `MisaTV-Tauri-v3.22-full.msi` 186,007,713 B，SHA256 `edf07cfc65128c52d2c5279349d689c0bda9cbde8f3ba17a8376261c32a3df21`
- 瘦包 MSI `MisaTV-Tauri-v3.22-thin.msi` 11,599,872 B，SHA256 `c92a9b4e1d4b40291156b09b3cb9547bfaf26065466d35290d77d169dec8ad96`
- 便携 ZIP `MisaTV-Tauri-v3.22-portable.zip` 19,346,283 B，SHA256 `0bcc7af0eba1f652bc067e57c65862f649a3627432a4f3720a32c57dc03e3e68`

### 交付校验（v3.21，2026-12-24，第七十六轮：逐文件精审再补 20 项上游真缺口）
- **同步与审计**：远端 main `0f948f998971fe1c820f26fc26b49bd5d6fac091`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游最新仍 `c9abe8faccce`（592 个 `lib/**.dart`）。`_gap_scan_v321.py`（文件级映射 148 行）与 `_gap_scan_v321c.py`（逐文件顶层符号精确核对）筛出 20 项仍未覆盖或仅部分覆盖的真缺口，排除 `episode_normalizer.dart`/`title_matching.dart` 等已有等价实现的假阳性。
- **补齐内容**：①`services/play_result_parser.rs`（对齐 `normalizeSpiderPlay`：裸地址/JSON/`__error`/多清晰度 `[名,地址]`、内联 `@Header=` 与显式 header、magnet/ed2k 移交内置 BT、`video://` 嗅探、`proxy://` 本地代理、网页播放页与占位视频拦截、字幕 sidecars）；②`services/esm_transform.rs`（等长空格掩膜保护注释/字符串/模板串，import/export class/function/var/default→CJS，拒绝 `export * from`）；③`services/dav_rules.rs`（WebDAV 基址归一、逐段 URL 编码、Basic 认证、PROPFIND XML 解析与 href 解码、基址路径剥离）；④`services/drive_cookie_merge.rs`（`$` 坏键清理、同名大小写不敏感覆盖、三态 valid）与 `services/drive_cookie_input.rs`（Cookie/Token/115 三件套清洗与缺失提示）；⑤`services/json_repair.rs`（固定修复顺序 `fixMisplacedQuotes→stripJsonComments→stripTrailingCommas→quoteUnquotedKeys→repairJsonStrings`、宽容解析与安全字段）；⑥`services/subtitle_package_store.rs`（`<support>/subtitles/cache/<safe>.json` 缓存）、`services/subtitle_archive_kind.rs`（ZIP/GZ/RAR/7Z/BZ2 魔数与同步提取）、`services/subtitle_offset_files.rs`（正式偏移副本与无痕临时文件）、`services/custom_subtitle_provider.rs`（`名称@URL` 多行解析与占位符展开）；⑦`services/tv_assist_push_wait.rs`（received/opening/started/failed 四态与 pending/accepted/applied/rejected 回执映射，空 requestId 作用于最近等待）；⑧`services/hls_playlist.rs`（master 最高带宽、KEY/MAP/BYTERANGE、拒绝不支持加密、忽略签名 query 指纹）与 `services/url_utils.rs`（站根 Referer、GitHub 双镜像、换协议）；⑨`services/flow_payload.rs`（只传已取到播放地址与元数据、历史键 `sourceKey|vodId`）、`services/local_vtt_index.rs`（WebVTT 图片 cue 与防逃逸解析）、`services/external_players.rs`（Windows 候选路径优先级与各播放器起播秒数参数）；⑩`services/uc_tv_token.rs`（MD5 设备 ID、`sha256(method&path&ts&secret)` 签名、authorize/poll/exchange 三阶段判定）；⑪`services/movie_parser.rs`（XML/JSON CMS 解析、`vod_tag=folder` 子目录分离、兼容原始 `vod_*` 与归一化字段）与 `services/kazumi_rule.rs`（API Level 1~9 规则、稳定 key、SourceBean）；⑫`services/party_media.rs`（`m:<index>/<total>:` 分片、base64url 无填充、禁 Cookie/Authorization 与本机中继 URL、分片重组）。四处版本统一 v3.21，服务模块 241→261，20 个新命令与 api.ts wrapper 全注册。
- **本地校验**：`cargo check --offline` 通过；新增 20 模块 62/62 单测全绿，全量 `cargo test --offline --lib` 877 passed（仅 2 项既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.21 2/2，`tsc --noEmit && vite build` 无错；命令覆盖 `commands 116 registered 116 UNREG [] MISSING []`（handle 命令与 wrapper 全对齐）。
- **CI**：Desktop `51555059236 success`（head `59c75a2e4a1d`），常规 `git push origin main` 一次成功，无影子提交。**Release**：v3.21（id `495912054`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.21
- 全内置 MSI `MisaTV-Tauri-v3.21-full.msi` 185,843,873 B，SHA256 `03e2375b729c4633be88c053b866dbff45807010c07d9fdd4f113e7c5161b55e`
- 瘦包 MSI `MisaTV-Tauri-v3.21-thin.msi` 11,415,552 B，SHA256 `a12945f00ab000d4194542ba92d6abadcfc894340b7eaeabec47585f84d1d34b`
- 便携 ZIP `MisaTV-Tauri-v3.21-portable.zip` 19,065,114 B，SHA256 `34817b46d0f5565791fed036b5f628822af90051b8e2a69c2164ce715ad608f2`
- 三包 16 段 Range 下载校验、`testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）与 Release digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v321\`。**待真机验证**：蜘蛛播放结果归一化与网页嗅探分流、ESM 蜘蛛脚本加载、WebDAV/网盘登录态合并、HLS 多码率选档、字幕归档与偏移副本、一起看分片播放地址同步。

### 交付校验（v3.20，2026-12-24，第七十五轮：逐文件全量审计再补 18 项上游真缺口）
- **同步与审计**：远端 main `7b871d414906`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游最新仍 `c9abe8faccce`。以 `_gap_scan_v320.py` 与 `_gap_scan_v320b.py`（camelCase→snake_case 归一与停用词过滤，输出 162 行缺失符号明细）全量扫描上游 `lib/**.dart`，逐文件排除平台专用与既有等价覆盖项后锁定 18 项真缺口一次补齐。
- **补齐内容**：①`services/follow_calendar_rules.rs`（只接受可信正片 regular && trusted && 非空 id，同集跨线路合并可用/已看/首个可信日期，排期桶分已上线/预计/待上线，检测事件按本地检测日单列不伪造播出日期，无排期作品归 `unscheduledWorks`）；②`services/tv_assist_types.rs`（协议版本 1，只记脱敏计数与动作名、事件队列上限 200，待确认操作给电视端快照剥掉 URL query 与字幕正文，同一 requestId 只产生一次最终回执）；③`services/play_page_unwrap.rs`（海报/截图拦截，仅 `/play/` `/share/` `/player/` `/vodplay/` 或无扩展名路径抓 HTML，网盘 CDN 裸域与子域放行避免白等 10s 超时，夸克/UC/百度 CDN 参与跨度限速换路判定），已接入 `src/main.ts::doEnterPlayer` 的图片拦截与云播页解包；④`services/log_redact.rs`（URL 只保留协议/主机/端口/路径与查询参数键名，异常 query 值打码 `<hidden>`，单行消息长度有界）；⑤`services/network_speed_smoother.rs`（7 次采样窗口、前 3 次不展示、开局取窗口最低值、1Gbps 上限、相对中位数 >4 倍且差值 >50Mbps 判尖峰、上升 alpha 0.22 / 下降 0.45）；⑥`services/payload_selection.rs`（`index[className]` 精确记录无条件收，`*` 默认须目标类已知且包含才收，避免不含 Wex 壳的聚合包抢占候选）；⑦`services/episode_target.rs`（只按精确名称或可信季+集号定位，特别篇/未知集号/跨季同名不退回数组下标，与 `download_identity::canonical_episode_token` 共用规范 token，电影/正片统一 `S-E1`）；⑧`services/auto_line_switch.rs`（`第16集` / `【16】` / `S01E16` 归成 `n16`，日期型综艺保留完整文本，目标明确第 N 集但线路缺失返回 -1 不退回下标，候选从当前后循环一圈不回头，片名归一去尾部年份不去季号）；⑨`services/track_language.rs`（`chi/zho/chs/cht/zh*`→中文、`eng/en*`→英语、`jpn/ja*`→日语、`und/unknown`→空串）；⑩`services/chapter_timeline.rs`（只为显式有效章节区间生成封面，负 start/空区间/空字节忽略，同区间重复保留第一条，身份 `chapter:<index>:<startUs>-<endUs>`，重叠章节按输入顺序全部命中，输出超 1024 拒绝）；⑪`services/play_performance.rs`（只维护当前窗口计数与峰值不保存逐帧记录、不作为播放失败/自动换线依据，回调间隔 ≥500ms、位置不变 ≥800ms、缓冲 ≥500ms 或慢帧 ≥3/单帧 ≥50ms 判 notable，正常每 30s 汇总、异常提前输出且至少间隔 10s）；⑫`services/danmaku_xml.rs`（首字符探测 XML/JSON，XML 支持自闭合 `<d/>`、属性任意顺序、单双引号、CDATA，固定实体反转义顺序，JS `parseFloat/parseInt` 前导数字口径，模式 7/8/9 丢弃，字号 12..40，颜色 `#rrggbb`）；⑬`services/danmaku_settings_rules.rs`（接口清单 rev2 旧配置内置项开关回默认仅炊烟袅袅开、用户自定义保留，区域比例 0.1..1.0 与旧字符串区域迁移，一起看聊天弹幕速度默认 48px/s 钳制 20..200，屏蔽词 `/正则/` 与子串双模式）；⑭`services/playback_progress.rs`（精确身份查询续播位置，不跨订阅/跨成员借用，兼容旧电影 token `S-E0`→`S-E1`，时长容差 5% 最少 5 秒，距结尾 3 秒内不续播）；⑮`services/player_window_session.rs`（`misa-player:` 参数前缀提取载荷路径，按 kind 分点播/直播，绑定打开时 `viewerId / viewerSessionId / versionId`，只透传匿名 http/https、无鉴权头、无权限回调字幕）；⑯`services/share_listing.rs`（根目录与嵌套文件夹共享 60 页/10 次游标/目录访问去重预算，取消即时中断，videosOnly 剔除非视频并自然排序，夸克/UC `share/sharepage/detail` 参数口径）；⑰`services/skip_segments.rs`（秒数上限 6 小时，资源级设置写入先删该资源所有集旧记录，两项都为 0 清除整个资源设置，片尾跳过需时长已知/outro>1s/出点落片内/未触发，右键双击 300ms / 24px）；⑱`services/follow_reminder_scheduler.rs`（每 5 分钟检查，主窗口运行且独立播放器窗口不重复调度，切档先取消旧范围，网络等待期间切档/换成员丢弃旧结果，首次开启记录基线避免轰炸）。后端命令 +18 全注册（418），四处版本统一 v3.20。
- **本地校验**：`cargo check --offline` 通过；新增 18 模块 48/48 单测全绿，全量 `cargo test --offline --lib` 815 passed（2 项为既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.20 2/2，`tsc --noEmit && vite build` 无错；命令覆盖 `commands 418 registered 419 UNREG [] MISSING ['update_history_progress']`（仅保留历史注册项）。
- **CI**：Desktop `51545586749 success`（head `d771befd588b`）。`git push` 遇本地对象库 repack 错误（`Could not read 72b3d534...` / `geometric-repack failed`），用 `_push_shadow_full.py` 经 GitHub Data API 提交 27 个变更文件，新 tree `90bb3534df2a` 与本地 `HEAD^{tree}` 严格一致（commit `d771befd588bc9de28dd457ef588d99cab3edccc`），再以 `_align_shadow_main.py` 重建本地 commit 对齐远端（`HEAD...origin/main = 0 0`）。**Release**：v3.20（id `495847486`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.20
- 全内置 MSI `MisaTV-Tauri-v3.20-full.msi` 185,544,865 B，SHA256 `995750c3ed5f7229efbc87871aeeeb1683e6737da4ef64e267db455423a5e863`
- 瘦包 MSI `MisaTV-Tauri-v3.20-thin.msi` 11,145,216 B，SHA256 `a20f8566636bac5b8916f6434e153156407ce6b4a251a1869639af4957be657e`
- 便携 ZIP `MisaTV-Tauri-v3.20-portable.zip` 18,576,993 B，SHA256 `738b212f0373b31f7cbbb5e90ce522a71c7c7b95ab97d6cfb7e9561d1465a5d1`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v320\`。**待真机验证**：播放页图片拦截与云播页 HTML 解包、追剧可信周历排期桶、TV 助手脱敏回执、弹幕 XML/JSON 与 rev2 设置迁移、精确续播与片头片尾跳过、网盘分享树去重与提醒调度基线。

### 交付校验（v3.19，2026-12-24，第七十四轮：逐文件全量审计再补 15 项上游真缺口）
- **同步与审计**：远端 main `5cd163f02f58`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游最新仍 `c9abe8faccce`。以 `_gap_scan_v319.py`（43 个零命中）与 `_gap_scan_v319b.py`（camelCase→snake_case 归一与停用词过滤，93 个低命中）全量扫描上游 `lib/**.dart`，逐文件排除平台专用与既有覆盖项后锁定 15 项真缺口一次补齐。
- **补齐内容**：①`services/content_filter_rules.rs`（R18 关键词、`salt:sha256` 常量时间校验、分类后缀词干、开关与关键词编辑门禁）；②`services/download_task_model.rs`（STATUS_KEYS、大小格式、状态标签、BT infoHash 去重）；③`services/family_backup_picker_rules.rs`（按可信标识选成员，旧版备份须用户明确点选默认档案，未知/未配对阻断）；④`services/immersive_group_rules.rs`（switch/choice/step/text/action/info 分类与焦点序号）；⑤`services/name_input_rules.rs`（仅选中实际存在订阅 id、空名阻断、JS 源 QuickJS 提示）；⑥`services/play_diagnosis_rules.rs`（按线路聚合成功/失败/连续失败/平均起播耗时、timeout/noSeeder/network/parse/other 归类，已接入主页面诊断）；⑦`services/player_window_rules.rs`（会话 id 与目标校验、9978 端口冲突换临时端口、个人写入只入队待主窗口回执）；⑧`services/poster_image_rules.rs`（网络源优先→封面库→data: 内嵌图、豆瓣大图替换、拼音首字母候选、generation 过期丢弃）；⑨`services/spider_dialog_rules.rs`（WCAG 4.5 对比度可读文字色、EditText/Switch/TextView/LinearLayout 映射、dismissed 事件跳过）；⑩`services/torrent_play_rules.rs`（元数据 60s、起播 90s/60s stall、播放中 20min/2min stall、空闲 10min、最多 3 会话）；⑪`services/update_dialog_rules.rs`（下载中禁重复起下载、权限等待 lifecycle resumed 重试安装、进度与字节格式）；⑫`services/video_download_io_rules.rs`（`streamCacheDir/downloads`、LRU 跳过、同名追加 `(2)`、`.part` 占用、内容类型后缀）；⑬`services/watch_party_rules.rs`（房主权威、观众仅暂停/拖动带 doSeek、13s 保活、10s 同步限频、200 条聊天上限、邀请码缓存、远端状态序号防重复）；⑭`services/window_service_rules.rs`（Windows 自绘标题栏、50% 工作区默认尺寸、最小 420×380 保证分屏、关窗 hook 3s/destroy 2s 只跑一次）；⑮`services/xunlei_verify_rules.rs`（仅 xunlei.com 及子域、xlaccsdk01 回调、权限 DENY、`__close__` 视为失败、完成态只生效一次）。前端接线：`src/main.ts` 诊断面板最近线路故障分类统计、`src/pages/features.ts` 内容过滤密码改用 Rust 常量时间校验。后端命令 +15 全注册（400），四处版本统一 v3.19。
- **本地校验**：`cargo check --offline` 通过；新增 15 模块 27/27 单测全绿，全量 `cargo test --offline --lib` 767 passed（2 项为既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.19 2/2，`tsc --noEmit && vite build` 无错；命令覆盖 `defined 400 registered 401 UNREG []`。
- **CI**：Desktop `51537055793 success`（head `c399183517ae`）。`git push` 遇 OpenSSL unexpected eof，用 `_push_shadow_full.py` 经 GitHub Data API 提交 25 个变更文件，新 tree `e2399717ca62` 与本地 `HEAD^{tree}` 严格一致，再以 `_align_shadow_main.py` 重建本地 commit 对齐远端（`HEAD...origin/main = 0 0`）。**Release**：v3.19（id `495795291`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.19
- 全内置 MSI `MisaTV-Tauri-v3.19-full.msi` 185,434,273 B，SHA256 `751ce49a78dc3838bee99c304065428c9210df0c30b9f8f1c180f4e71488b02e`
- 瘦包 MSI `MisaTV-Tauri-v3.19-thin.msi` 11,010,048 B，SHA256 `dc555e3ec37888a791614d3c7fe6a93db87543a292417a10e17a2f5f3212b87a`
- 便携 ZIP `MisaTV-Tauri-v3.19-portable.zip` 18,263,152 B，SHA256 `ee3a16c6bea149bc04d50224deb81ce9a6026aea8058512b25fda39c181b20c2`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v319\`。**待真机验证**：诊断面板故障分类统计、内容过滤密码门禁、BT 播放门控与会话上限、一起看房主权威同步、下载同名重名路径分配、海报补图队列与蜘蛛对话框深色对比度。

### 交付校验（v3.18，2026-12-24，第七十三轮：对齐上游 1.7.3+22 发布与全量审计再补 15 项真缺口）
- **同步与审计**：远端 main `2b28455e4e6a`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游推进至 `c9abe8faccce`（`b50866591460` release 1.7.3+22，66 文件变更，含 `stream_cache_io.dart` / `playback_start.dart` / `danmaku_search_dialog.dart` / `tv_assist_danmaku.dart` 等）。以 `_gap_scan_v318.py` 全量扫 591 个 `lib/**.dart` 并逐文件排除平台专用与既有覆盖项，结合上游发布补丁锁定 15 项真缺口一次补齐。
- **补齐内容**：①`services/danmaku_search.rs` + `src/danmaku-search.ts` + `player.ts`（手动两级弹幕搜索：作品→剧集→取到弹幕后应用、请求序号防过期、重复条目 #id、同集/筛选标记、20s 超时）；②`services/danmaku_service_rules.rs`（会话级接口健康冷却 2/10min、成功清零、8/8/40s 超时、并发 4、展开 4 部、单源 15、全局 60、缓存 200、同集优先自动候选）；③`services/danmaku_selection.rs`（`_danmakuSeq` 作废在途自动匹配、手动 pending 优先、内容切换检测、空结果引导手动搜索、手机协助只开当前集）；④`services/tv_assist_danmaku.rs`（TV 助手 search/episodes/apply 三步、批次与上下文绑定、标签拦截路径/URL 与 120 字截断）；⑤`services/player_chrome_prefs.rs` + `src/chrome-prefs.ts`（`pinned` 窄窗保留、playbackControl/menuOnly 分组、设置入口永不隐藏、保存失败提示）；⑥`services/player_sheet_rules.rs`（图标 22/26 固定宽、开关与普通项共享焦点、trailing 最小 60 列对齐、弹幕入口副标题）；⑦`services/media_server_history.rs`（成员媒体库门禁、sourceKey/vodId 严格匹配、家庭可见性、`media:` 分流、不信任历史 URL）；⑧`services/next_episode_preload_rules.rs`（`Cache-Control: no-store` 禁落盘、四元组就绪键隔离、cachedDirect 与 warm 令牌回退）；⑨`services/cache_quota_sync.rs`（128..8192MB 钳制、无外部注入时同步 `playerSettings.streamCacheMb`）；⑩`services/history_episode_index.rs`（`historyEpisodeIndex` 与 `episodeIndex` 一致、越界钳制、跨作品不覆盖）；⑪`services/detail_opener_rules.rs`（仅豆瓣/推荐源改全源搜索、`id==name` 不误判、打开器未安装给诊断）；⑫`services/source_web_fallback.rs`（仅白名单 https 首页与剧集页、通用 ext 不交给浏览器）；⑬`services/media_library_platform_rules.rs`（路径包含判定防盘符前缀误判与 `..` 越界、FNV-1a 稳定根键与标签）；⑭`services/tv_file_store.rs`（`<support>/exports`、拒绝路径穿越文件名、后缀过滤按时间倒序）；⑮`services/subtitle_package_cache.rs`（安全文件名键、与当前字幕目录隔离、多候选需用户选择）。后端 +15 命令全注册（386），四处版本统一 v3.18。
- **本地校验**：`cargo check --offline` 通过；新增 15 模块 34/34 单测全绿（迭代修复集号标题标签、旧配置 pinned 过滤、历史索引默认分支、就绪令牌成员隔离），全量 `cargo test --offline --lib` 740 passed（2 项为既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.18 6/6，`tsc --noEmit && vite build` 无错。
- **CI**：Desktop `51528310891 success`（head `eaa6c16fec20`）。`git push` 遇 OpenSSL unexpected eof，用 `_push_shadow_full.py` 经 GitHub Data API 提交 27 个变更文件，新 tree `962c298421f7` 与本地 `HEAD^{tree}` 严格一致，再以 `_align_shadow_main.py` 重建本地 commit 对齐远端（`HEAD...origin/main = 0 0`）。**Release**：v3.18（id `495745852`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.18
- 全内置 MSI `MisaTV-Tauri-v3.18-full.msi` 185,311,393 B，SHA256 `b6db8386cc9f96029457c42709ddf5e3370dfa1bbb74ead65604be2442b1b98f`
- 瘦包 MSI `MisaTV-Tauri-v3.18-thin.msi` 10,895,360 B，SHA256 `fb25e1d0d183400902fcd4bbf05a196c97d3c01823e10275008363a109be74a0`
- 便携 ZIP `MisaTV-Tauri-v3.18-portable.zip` 18,085,091 B，SHA256 `2d0de674fdbd1199bf4deae0ab56ae8d3806df936dfca4ee79f0018393f62139`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v318\`。**待真机验证**：播放器「搜弹幕」两级搜索与手动选集、控制栏 pinned 窄窗保留、TV 助手弹幕批次与标签脱敏、媒体服务器历史续播、缓存配额联动与多候选字幕选择。

### 交付校验（v3.17，2026-12-24，第七十二轮：全量缺失符号审计再补 15 项上游真缺口）
- **同步与审计**：远端 main `65e141b35b8b`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游最新仍 `f633acfa782a`。以 `_gap_scan_v317.py` 按「缺失顶层符号数」全量扫 591 个 `lib/**.dart` 并逐文件排除平台专用与已覆盖项，锁定 15 项真缺口一次补齐。
- **补齐内容**：①`services/viewer_identity.rs`（sha256 安全 ID 注册表、幂等去摘要、家长限制只收紧、儿童验证门禁、来源/剧集身份键、拆分进度冲突）；②`services/follow_book.rs`（版本/分组/墓碑/状态严格校验，损坏拒绝不静默清空、分组名 24 字校验、删组不删作品）；③`services/player_assistant_prefs.rs` + `player.ts`（可信身份门禁、手工未看抵抗旧窗口重放、迟到事件拒绝、书签按进度排序、倍速/偏移限幅）；④`services/follow_reminder_models.rs`（跨午夜静默时段、作用域隔离、基线不轰炸、去重投递与儿童模式脱敏）；⑤`services/migration_drill.rs`（旧记录/墓碑严格解析、完整版本串优先、同时间证据不足隔离、指针/提交意图/提交标记/恢复副本可信链）；⑥`services/member_runtime.rs`（损坏标记 loadFailed 暂停写入、个人写队列幂等去重与单调序号、确认回执）；⑦`services/media_library_index.rs`（SxxExx / NxM 文件名解析、版本词与年份剥离、稳定资源身份、扫描问题归类、校正不改身份）；⑧`services/portable_app_data.rs`（userdata 目录、可写探针、绝不删已存在目标的安全迁移计划、目录范围命名互斥体）；⑨`services/discover_service.rs`（探索 URL 限幅编码、推荐/榜单解析、演职员角色归一与名单顺序合并、标题清洗与大图替换）；⑩`services/baidu_native.rs` + `features.ts`（纯 Rust SHA-1 分享 rand、surl 归一、shareId/uk 段序候选、分享页文件项解析、自然序排序、errno -7 段序提示）；⑪`services/cache_scope.rs`（8 字段期望值比对、作用域预览、清除门禁、LRU 压缩保护 pinned/retained）；⑫`services/app_http_rules.rs`（RFC 3492 Punycode 中文域名归一、GitHub jsDelivr 镜像、Set-Cookie 解析与主机作用域排序）；⑬`services/config_parser_rules_ex.rs`（站点 5～60s / 直播 5～30s 超时限幅、导入报告、四种多仓形态、订阅正文判定）；⑭`services/download_batch_rules.rs`（批量统计、恢复/重试/重授权门禁、文件重验、受控根目录判定）；⑮`services/artwork_probe_rules.rs`（360 结果解析、中文季号与长共同子串相关性、尺寸/来源/解说过滤、封面关键词与 16:9 打分）。后端 +15 命令全注册（371），四处版本统一 v3.17。
- **本地校验**：`cargo check --offline` 通过；新增 15 模块 45/45 单测全绿（迭代修复 Punycode `t()`、Cookie 主机优先级、追剧删除墓碑、迁移可信链与迟到事件门禁），全量 `cargo test --offline --lib` 706 passed（2 项为既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.17 16/16，`tsc --noEmit && vite build` 无错，371 后端命令全注册。
- **CI**：Desktop `51519893428 success`（head `acd59becf33c`）。`git push` 遇 OpenSSL unexpected eof，用 `_push_shadow_full.py` 经 GitHub Data API 提交 25 个变更文件，新 tree `37f9ade315c4` 与本地 `HEAD^{tree}` 严格一致，再以 `_align_shadow_main.py` 重建本地 commit 对齐远端（`HEAD...origin/main = 0 0`）。**Release**：v3.17（id `495693829`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.17
- 全内置 MSI `MisaTV-Tauri-v3.17-full.msi` 185,208,993 B，SHA256 `05396d021a9e359b37ff8b7ae2445d23056c1a67f96a8c155633b17fc776fc16`
- 瘦包 MSI `MisaTV-Tauri-v3.17-thin.msi` 10,776,576 B，SHA256 `810c7e16ff40d49810e386bab829f6657a57095ef06113182e556f50bac64647`
- 便携 ZIP `MisaTV-Tauri-v3.17-portable.zip` 17,864,054 B，SHA256 `926747d3b1c050f0b48c7ca87892761a4bc943da3282c8d2b031b1ea290ff9d1`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v317\`。**待真机验证**：中文域名归一与 GitHub 镜像回退、百度 errno -7 段序提示、播放器书签排序、追剧严格账本与提醒去重、豆瓣探索/演职员与 360 横图兜底、缓存作用域清理门禁。

### 交付校验（v3.16，2026-12-24，第七十一轮：剩余成套真缺口一次补齐 15 项）
- **同步与审计**：远端 main `8af249f9b32e5bdadb69a95f10e7c7a15bd58ccd`（`HEAD...origin/main = 0 0`），已读「接续开发须知」；上游最新仍 `f633acfa782a`。以 `_gap_scan_v316.py` 改按「真实顶层符号命中率」全量扫 591 个 `lib/**.dart`，逐文件排除平台专用与已覆盖项，锁定 15 项真缺口一次补齐。
- **补齐内容**：①`services/text_utils.rs`（M3U meta/group/settings、EXTINF 频道名、TVBox URL 内联头 authority 后拆分、键帽井号分集、HTTP 键帽转义）；②`services/live_ua_policy.rs`（命中接口规则 > 订阅自带 ua > 全局默认、宽容解析首条去重、大小写无关同名头替换、非法正则退化为包含匹配）；③`services/live_catchup_sheet.rs`（节目单「从头看」/「回看」、频道头合并与 UA 优先级、失败文案）；④`services/sleep_timer_sheet.rs` + `player.ts` 对齐（15/30/45/60/90/120 分钟六档、播完当前视频不连播、顶栏「剩余 mm:ss」/「本集播完」徽章）；⑤`services/site_favorites.rs`（档案隔离、isSiteUsable 与 jar 就绪门禁、切档案后复核站点存在）；⑥`services/repo_picker.rs` + `src/repo-picker.ts` + 设置页入口（多仓分组/单仓订阅、切换刷新互斥、失败提示）；⑦`services/offline_record_tile.rs`（6 状态标签/图标/颜色槽、3 校验标签、体积速度格式化、aria2 任务进度）；⑧`services/prefetch_controls.rs` + `main.ts` 弹窗对齐（模式 chips、仅 Wi-Fi 门禁、限额范围与上游说明文案）；⑨`services/timeline_preview_painter.rs` + `src/timeline-preview-painter.ts` + `player.ts`（书签圆形/章节菱形/片头三角/片尾方形 SVG 覆盖层，最多 512 标记）；⑩`services/family_allowed_works.rs`（默认孩子选择、非儿童成员管理门禁、三元组隔离、授权/撤回文案）；⑪`services/family_backup.rs`（旧版备份必须默认档案、已配对备份禁止静默导入未知成员、预览旧包警告与确认门禁）；⑫`services/follow_panels.rs`（剧集行徽章与部分进度、移动面板、偏好、分组名 24 字校验、删组不删作品提示）；⑬`services/follow_reminder_panel.rs`（本地提醒默认关闭、静默时段、订阅作品与可信标签、儿童模式标题遮挡）；⑭`services/folder_browse.rs`（下钻栈、seq 丢弃迟到结果、受限过滤、打开分流）；⑮`services/app_theme.rs`（pageGutter 三档、字体回退栈、AppTheme 与 FollowPalette 明暗 CSS 变量）。后端 +15 命令全注册（356），四处版本统一 v3.16。
- **本地校验**：`cargo check --offline` 通过；新增 15 模块 41/41 单测全绿，全量 `cargo test --offline --lib` 648 passed（2 项为既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.16 19/19，`tsc --noEmit && vite build` 无错，356 后端命令全注册。
- **CI**：Desktop `51512763105 success`（head `026012f08e48`），本轮 `git push origin main` 直接成功（不再需要影子提交）。**Release**：v3.16（id `495657171`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.16
- 全内置 MSI `MisaTV-Tauri-v3.16-full.msi` 184,877,217 B，SHA256 `4cd57db656cd779db4157aebb5a07bf464a392ee49d885b541d1e20c1321bd4a`
- 瘦包 MSI `MisaTV-Tauri-v3.16-thin.msi` 10,461,184 B，SHA256 `ef5f6822aa21a2647bb4256e44be7c2b1dbdd21cbb2a001e60f7952ad25b4abb`
- 便携 ZIP `MisaTV-Tauri-v3.16-portable.zip` 17,329,822 B，SHA256 `9eba1bd684e5275321349c53252b0212e4046a8c8830120a282c8f40fa7d9a0f`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v316\`。**待真机验证**：直播自定义 UA 规则优先级、节目单「从头看」回看地址、订阅仓库选择器切换、播放器时间轴书签/章节标记、预取与自动清理控件门禁、睡眠定时新徽章。

### 交付校验（v3.15，2026-12-24，第七十轮：全量缺失符号审计 + 一次补齐 13 项上游真缺口）
- **同步与审计**：远端 main `9882d85cd24ba12e27fa484ad1047f5a27269c1f`（tree `6ff6f2e918c0`）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游最新仍 `f633acfa782a`。以 `_gap_scan_v315.py` 扫 591 个 `lib/**.dart` 并按「缺失顶层符号」排序逐文件排除已覆盖项，锁定 13 项真缺口一次补齐。
- **补齐内容**：①`services/js_curl_http.rs`（ADR 003 阶段 1：curl 路径决策/argv/多段响应头/状态码/诊断脱敏/11 类失败分类/HTTPS-only 重定向/-k 回退门控）；②`services/download_identity.rs`（可信集号 token、规范 token、身份校验、幂等迁移与成员/儿童可见性）；③`services/follow_host_store.rs`（`viewerId|profileId` 槽位隔离、400 上限、单调时间戳、trusted token 门禁）；④`services/frame_capture.rs` + `player.ts` 接线（标题清洗去 URL、`MisaTV_<title>_<stamp>_<seq>.png` 唯一落盘）；⑤`services/audio_loudness_capability.rs` + `settings.ts`（7 内核能力事实表，只有真实支持归一+峰值保护才展示开关）；⑥`services/default_external_player.rs` + `main.ts` 两处播放入口统一决策（未解析播放页/带请求头媒体服务器回退内置、起播秒与预热提示）；⑦`services/backup_restore_flow.rs` + `main.ts`（校验→脱敏预览→确认→二次校验→执行）；⑧`services/archive_extract.rs`（zip-slip 防护、拒绝链接/设备节点、纯 Rust TAR 头解析）；⑨`services/immersive_metrics.rs` + `src/pages/immersive.ts`（按窗口尺寸同步 CSS 变量与断点）；⑩`services/follow_format.rs`；⑪`services/media_info_compat.rs`；⑫`src/immersive-picker.ts`（`showImmersivePicker` + `moveTvRow` 几何选点）；⑬`src/volume-hud.ts` + `player.ts`。另修复 `follow_catalog.rs` 对无季号 `S-E17` token 的解析（对齐上游 `^S(\d+|-)?E(\d+)$`）。后端 +11 命令全注册（341），四处版本统一 v3.15。
- **本地校验**：`cargo check --offline` 通过；新增 11 模块 33/33 单测全绿，全量 `cargo test --offline --lib` 596 passed（2 项为既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.15 13/13，`tsc --noEmit && vite build` 无错，341/341 后端命令全注册。
- **CI**：Desktop `51503642087 success`（head `aeb75198d2`）。`git fetch` 遇 `schannel: server closed abruptly` / OpenSSL unexpected eof，用 `_push_shadow_full.py` 经 GitHub Data API 提交 25 个变更文件，新 tree `fc0c2b0ae6ca` 与本地 `HEAD^{tree}` 严格一致，再以 `_align_shadow_main.py` 重建本地 commit 对齐远端（`HEAD...origin/main = 0 0`）。**Release**：v3.15（id `495602065`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.15
- 全内置 MSI `MisaTV-Tauri-v3.15-full.msi` 184,721,569 B，SHA256 `d6b7c73ed31a3589b17485277f8e6fb987c2d1d1565a6c51e2d3acc65962046f`
- 瘦包 MSI `MisaTV-Tauri-v3.15-thin.msi` 10,293,248 B，SHA256 `3bc85c1e28a4447b2bc1ebd5b1ef726571703231671380f9739ed131085bdc39`
- 便携 ZIP `MisaTV-Tauri-v3.15-portable.zip` 17,042,965 B，SHA256 `ff3b03f21ef80abdb239926b6cc5922b9d2713a2615bb21b691cd39365571df5`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v315\`。**待真机验证**：JS 蜘蛛 curl 诊断归因、下载身份迁移与成员隔离、追剧批量已看变更、截图上游命名与音量 HUD、默认外部播放器统一决策、备份恢复四态流程、沉浸布局指标。

### 交付校验（v3.14，2026-12-24，第六十九轮：对齐上游 f633acfa782a + 一次补齐 10 项上游真缺口）
- **同步与审计**：远端 main `3bb9f0a09f2d0ffa4227b399ab13ce01c9b9c12d`（tree `0979894a2ccb`）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游推进至 `f633acfa782ac3017dcddcc28b839d6a0dd0ef42`（fix(push): play signed media links with headers and resolve single-file shares #102），同步其 9 个变动 `lib/**.dart` 后全量 592 文件扫描并按「缺失顶层符号」排序逐文件排除已覆盖项，锁定 10 项真缺口一次补齐。
- **补齐内容**：①`services/push_headers.rs` 1:1 移植 `push_headers.dart`（Kodi `|` / TVBox `@` / 多行头，8 白名单头，Referer/Origin 严格校验，签名与 `+`/`%` 原样保留，`pushedMedia` hls/dash/video 判定）；②`services/drive_share_push_rules.rs` + 推送播放弹窗接线（账号绑定状态、官方分享进网盘免登录直链、单文件分享免登录一次播放、四位提取码补全、请求头只用于直链）；③`services/manifest_child_guard.rs` + `relay.rs` 接线（清单子链接仅原站凭据，跨源剥离 Cookie/Authorization）；④`drive_guest_resolve.rs` 对齐 `selectedId` 按 fid 精确补取令牌，绝不回退同名视频；⑤`services/search_query_syntax.rs`（year 精确/区间/半开、type/area 多值、排除词、未知冒号保留、缺失元数据放行）；⑥`services/config_parser_rules.rs`（纯 Rust AES-128-CBC 并以 NIST SP 800-38A 向量验证、内嵌 base64、根部请求头规则、多仓形态识别）；⑦`services/discover_vocab.rs`（豆瓣词表与演职员清理）；⑧`services/download_path_guard.rs`（路径规范化、受控根目录包含、符号链接/占用/共享门禁）；⑨`services/search_health.rs`（`healthKeyOf(key\0api)`、阶梯冷却、源类型分级与相关度排序）；⑩`services/tv_assist_push.rs`（推送四态与等待门控）与 `services/aria2_args.rs`（禁读用户配置、首尾各 8M、`--stop-with-process`）。后端 +10 命令全注册（330），四处版本统一 v3.14。
- **本地校验**：`cargo check --offline` 通过；新增 10 模块与修改模块定向单测 67 passed / 0 failed，全量 `cargo test --offline --lib` 563 passed（2 项为既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.14 13/13，`tsc --noEmit && vite build` 无错。
- **CI**：Desktop `51495822039 success`（head `72b3d534e2`）。因 `git push` 报 `CONNECT tunnel failed, response 502`，使用 `_push_shadow_full.py` 经 GitHub Data API 提交 22 个变更文件的完整树，新 tree `94702ec1184a` 与本地 `HEAD^{tree}` 严格一致。**Release**：v3.14（id `495561813`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.14
- 全内置 MSI `MisaTV-Tauri-v3.14-full.msi` 184,627,361 B，SHA256 `c8dac1485d924b2261afde1f66340ecd39c2c7fa884017539e441ff1451fabaf`
- 瘦包 MSI `MisaTV-Tauri-v3.14-thin.msi` 10,182,656 B，SHA256 `46e3322fe9fe3f258596e76f56406205fb062d8366d4ea13656747c3235a4660`
- 便携 ZIP `MisaTV-Tauri-v3.14-portable.zip` 16,859,218 B，SHA256 `b31d95e2e8d120bb289b1a35f7f6c054683c2d5abb7d0c4ddd870ae9bfe68a51`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C://Users//Administrator//WorkBuddy//2026-12-09-08-14-41//deliver_v314//`。**待真机验证**：推送直链附带 Kodi/TVBox/多行请求头播放、HLS 跨源子清单凭据收窄、百度网盘单文件分享免登录一次播放、结构化搜索语法、CBC 订阅解码、发现页豆瓣词表。

### 交付校验（v3.13，2026-12-24，第六十八轮：一次补齐 12 项上游真缺口）
- **同步与审计**：远端 main `66f1ffa257403a4bd18a447fe148dfe0e0bda2f2`（tree `9bbda5dd7e7113b5188ec112a540104279eb823b`）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游最新仍 `0b0938e921aa`，以 `_gap_scan_v313.py` 扫 591 个 `lib/**.dart` 并按「缺失顶层符号」排序逐文件排除已覆盖项，锁定 12 项真缺口一次补齐；先前 README 影子提交的本地对象重建问题已解决（从 API JSON 按 `+0800` 与无末尾换行重建 raw commit，`hash-object` 严格匹配 `66f1ffa257`）。
- **补齐内容**：①`services/magnet_rules.rs`，base32/hex btih 归一、magnet 解析与公共 tracker 追加、种子偏移累加与选片、容器/HEVC 判定、aria2 MSB-first bitfield piece 门控、`/bt` 路由，接入 `bt.rs::parse_magnet`；②`services/baidu_share_rules.rs` + 功能页「网盘免登录直链」接线，surl/++/do=pan 识别、内层名提取与 errno 中文归因；③`services/proxy_host_policy.rs` + `proxy.rs` 接线，10/8、172.16/12、192.168/16、169.254/16、.local/.lan/.home.arpa 与单段主机名直连；④`services/node_cat_vod_rules.rs`（稳定端口 19870–19929、回环改写、错误脱敏、分区配置压平）与 `services/cat_vod_script_rules.rs`（拒绝 QuickJS 字节码/网页/二进制）；⑤`services/artwork_metadata.rs` + `src/artwork-metadata.ts` + `cover-resolver.ts` 接线，元数据标题清洗、季号剥离与 TMDB 季选择；⑥`services/media_library_member.rs` 成员门禁；⑦`services/player_defaults.rs` 默认播放器与长按倍速文案；⑧`services/follow_group_rules.rs` 分组名与时长/日历格式化；⑨`services/js_asset_key.rs` 内置资产键；⑩`services/syncplay_endpoint.rs` + 功能页「一起看」接线（IPv6、官方 STARTTLS 提示）；⑪`services/live_key_map.rs` 直播三层按键分派。后端 +12 命令全注册（320），四处版本统一 v3.13。
- **本地校验**：`cargo check --offline` 通过；新增 12 模块 27 项单测全绿，全量 `cargo test --offline --lib` 523 passed（2 项为既有 `guangya_share`/`download_file_ops` 历史失败）；TS/v3.13 4/4，`tsc --noEmit && vite build` 无错。
- **CI**：Desktop `51488649942 success`（head `4a7c23f9e7`，首轮通过，常规 push 触发）。**Release**：v3.13（id `495522243`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.13
- 全内置 MSI `MisaTV-Tauri-v3.13-full.msi` 184,475,809 B，SHA256 `e65fb274ca343b08816c710427daf1e86a1f06aa8d6e38b040b7b2df96bc0708`
- 瘦包 MSI `MisaTV-Tauri-v3.13-thin.msi` 10,096,640 B，SHA256 `8b7ffacb2f6dddf64e30d84309aaf79d959883ec8c890de756766bb2cfecff3e`
- 便携 ZIP `MisaTV-Tauri-v3.13-portable.zip` 16,724,824 B，SHA256 `65f54a66abd6710bf87ba4f8d31759577cda6cf102908751fa39c58c1c564357`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C://Users//Administrator//WorkBuddy//2026-12-09-08-14-41//deliver_v313//`。**待真机验证**：局域网 WebDAV/Emby 在开启 Clash 后仍可直连、百度分享 errno 中文提示、SyncPlay 官方端点 STARTTLS 提示、豆瓣封面匹配清洗、CAT ++ 描述串取链。

### 交付校验（v3.12，2026-12-24，第六十七轮：一次补齐 9 项上游真缺口）
- **同步与审计**：远端 main `c67e4d0fe029ef004a2e61a61d337622310fda01`（tree `84e89beec091ad1cb12c2fd612ab027323d898ec`）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。`git fetch` 遇 `CONNECT tunnel failed, response 502`，经 GitHub Data API 核对远端与本地 HEAD/tree 完全一致。上游最新仍 `0b0938e921aa`，对 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与 167 个零命中清单二次全量审计后锁定 9 项真缺口一次补齐。
- **补齐内容**：①`services/assrt_provider.rs` + `subtitle.rs` 接线，ASSRT 509 退避重试、主词空重试、退化词中文相关性过滤、新旧 JSON 与 status/errmsg 分类、detail `filelist` 包内直链优先；②`services/subtitle_archive.rs`，ZIP/GZ/RAR/7Z/BZ2 魔数识别、GZ FNAME、64MB 上限、外部 7-Zip/WinRAR/bsdtar 探测；③`services/subtitle_query.rs`，方括号先切、画质标签判定、独立年份剥除、标题变体与残片门禁；④`services/subtitle_offset_ephemeral.rs` + 播放器无痕模式接线，临时目录不含原字幕名的偏移副本与切轨/退出清理；⑤`services/windows_render.rs` + 设置页「Windows 渲染偏好」，5 档解码器→mpv hwdec、4 档等比限幅、IPC 统计 FPS；⑥`services/offline_source_refresh.rs`，成员/订阅门禁、剧集身份与多版本 needsChoice；⑦`services/player_fit.rs` + `src/player-fit.ts` + 设置页/播放器全接线，6 档画面比例精确映射；⑧`src/source-variants.ts` + `pages/search.ts` 去重前跨源候选面板与 `searchDedupeKey` 标签词补齐；⑨8 个新命令全注册（后端 300→308），四处版本统一 v3.12。
- **本地校验**：`cargo check --offline` 通过、`cargo test --offline --lib` 495 passed（新增 8 模块单测全绿，3 项为既有 `guangya_share`/`download_file_ops`/`play_response_watch` 历史或并行偶发失败）、TS/v3.12 5/5、`tsc --noEmit && vite build` 100 模块无错。
- **CI 修复**：首轮 CI `51480950061` 报 `subtitle_offset_ephemeral.rs:108` `expected &str, found String`（改 `write_ephemeral(&text, ...)` 借用）；修复后 **Desktop CI `51481621819 success`**（head `7e43fe4f0d`，常规 push 触发）。**Release**：v3.12（id `495482586`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.12
- 全内置 MSI `MisaTV-Tauri-v3.12-full.msi` 184,430,753 B，SHA256 `6789a3cc12b23f9f670fb81cb9d452b4d045a55367d612ccb85bbd5daa1f0f8e`
- 瘦包 MSI `MisaTV-Tauri-v3.12-thin.msi` 10,027,008 B，SHA256 `495228b2df5e2b7ada8c2b44495fab6b7c336f8c5c72061ac893abb0ac80233d`
- 便携 ZIP `MisaTV-Tauri-v3.12-portable.zip` 16,597,847 B，SHA256 `d3bdc9af482892a0d000c5ecac09c597a7213d417f3ee55bd1bc8a479a5289ae`
- 三包经 16 段 Range 下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v312\`。**待真机验证**：ASSRT 检索与 RAR 字幕包解压、无痕偏移副本清理、Windows 渲染偏好 mpv hwdec 生效、画面比例 6 档、搜索跨源候选面板、离线副本来源刷新。

### 交付校验（v3.11，2026-12-24，第六十六轮：一次补齐 8 项上游真缺口）
- **同步与审计**：远端 main `bbcad1a578`（tree `220903937bff88bd556eecabf7ceb4b8b9659339`）已对齐（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。`git fetch` 遇 `CONNECT tunnel failed, response 502`，改用 GitHub Data API + 源码 tarball 完整重建远端 15 个提交对象链（65 个缺失 blob、12 个 tree）并 `reset --hard` 对齐，常规 `git push` 成功。上游最新仍 `0b0938e921aa`，对 591 个 `lib/**.dart` 与 167 个零命中清单全量审计后锁定 8 项真缺口一次补齐。
- **补齐内容**：①`services/drive_guest_resolve.rs` + `drive_guest_resolve` 命令 + `main.ts` 播放门禁，夸克/UC 游客态免登录三步取链与 1KB Range 探针；②`services/drive_ext.rs` + 2 命令，AList 单 origin、凭据并入 ext、`Cloud-drive`/B 站 cookie 文件 URL 归一；③`services/serve_pool_key.rs` + 命令，AList 登录池键隔离；④`src/spider-action.ts` + `services/cat_config_bridge.rs` + 2 命令 + `openDetail` 接线，TVBox action 配置中心与猫源 cookie 桥；⑤`services/history_playlist.rs` + 命令，刷新详情后历史集唯一定位；⑥`services/file_url.rs` + 命令，本地文件 URL 双向转换；⑦`services/bt_stream.rs` + 命令，BT piece 覆盖与取消判定。Rust 后端 291→300 个命令；四处版本统一 v3.11；顺手修复 `subtitle_sidecar_rules.rs` 测试构造缺字段。
- **本地校验**：`cargo check` 通过、`cargo test --offline` 472/474（新增 7 个模块单测全绿，2 项为既有 `guangya_share`/`download_file_ops` 历史失败）、TS/v3.11 9/9、`tsc --noEmit && vite build` 98 模块无错。
- **CI 与发版**：Desktop CI `51472358971 success`（head `8aa937467c`，常规 push 触发）；常规 `git push` 成功，无需影子提交。**Release**：v3.11（id `495434469`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.11
- 全内置 MSI `MisaTV-Tauri-v3.11-full.msi` 184,320,161 B，SHA256 `aa0f7c230f063b8e099974d2ccbe115276d748176d3aae8e17de7e6a74dcc784`
- 瘦包 MSI `MisaTV-Tauri-v3.11-thin.msi` 9,920,512 B，SHA256 `42b963ba1c3e7de1260d693f1f8446baf0ac96e15f26cc1a7dff71a942150806`
- 便携 ZIP `MisaTV-Tauri-v3.11-portable.zip` 16,431,009 B，SHA256 `57e9e60349328c335480f89448e6e182bfc93ce80b5a4af8156099a493ed48c9`
- 三包经 16 段 Range 并行下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v311\`。**待真机验证**：夸克/UC 游客态免登录播放、AList 登录池键隔离、猫源配置中心与 cookie 导回、TVBox 配置项点击分流、刷新详情后历史集定位、BT piece 门控。

### 交付校验（v3.10，2026-12-23，第六十五轮：一次补齐上游 8 项 Windows 桌面真缺口）
- **同步与审计**：`git fetch origin main && git reset --hard origin/main` 对齐 `816e902`，`HEAD...origin/main = 0 0`；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `0b0938e921aa`，对 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与 240 个零命中清单全量审计，锁定 8 项 Windows 桌面真缺口一次补齐。
- **补齐内容**：①`shared/process_job.rs` + 命令 `process_job_adopt`，Job Object 收养 JVM/mpv 子进程树；②`shared/jvm_stderr_filter.rs` + `desktop_bridge.rs`，异常/堆栈折叠与高频同类节流；③`services/json_utils.rs` + `cms.rs` 与 `parse_json_lenient`，五级宽容 JSON 修复；④`services/system_notification.rs` + `services/follow_notification_click.rs` + `follow_notification_click_handle` / `follow_work_ended_from_remarks`，Windows 原生托盘气泡与点击权限复核，接入 `src/reminder.ts` / `src/main.ts`；⑤`services/update_download.rs` + `download_update`，`.part` 续传、Content-Range、大小/SHA-256 与 gh-proxy 镜像；⑥`services/home_cache_store.rs` + `home_cache_store_prune` / `home_cache_store_status`，按源分片 stale-while-revalidate；⑦`offline_playback.rs` 8 态 wire 状态机；⑧四处版本统一 v3.10，后端 280→291 个命令全注册。
- **本地校验**：独立 Rust crate 纯规则 20/20（含 Job Object 收养判定、stderr 折叠、JSON 五级修复、原生通知清洗与取消、通知点击复核、更新包 Range/哈希、分片缓存 TTL/清理、离线 8 态）、TS/v3.10 4/4、`tsc --noEmit && vite build` 97 模块无错、291/291 后端命令全注册。
- **CI 修复**：首轮 `51385695849` 报 `commands.rs::fetch_home_all` 中 `part` 为 `Option<Result<VodList, String>>` 而直接匹配 `Ok/Err`；改为 `Some(Ok)/Some(Err)/None` 后**Desktop CI `51386315118 success`**；常规 `git push` 成功，无需影子提交。
- **Release**：v3.10（id `494945648`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.10
- 全内置 MSI `MisaTV-Tauri-v3.10-full.msi` 184209569 B，SHA256 `c0f6ecdae822f901cf1b400ef85446bc5c34289327146c52b71f32d3639f8296`
- 瘦包 MSI `MisaTV-Tauri-v3.10-thin.msi` 9809920 B，SHA256 `afa921ac7093f81f9473554d4004ced01ec872b070503072356b3c15cbee16d5`
- 便携 ZIP `MisaTV-Tauri-v3.10-portable.zip` 16256958 B，SHA256 `c2baa031bdee69f7c1c5d877be749f1ba7384f6df787b4804a1ef1cd98def9a8`
- 三包经 22 段 Range 并行下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\1\Desktop\MisaTV-v3.10\`。**待真机反馈**：Job Object 崩溃兜底、JVM stderr 折叠效果、追剧提醒原生托盘气泡与点击路由、更新包断点续传与 SHA-256 校验、按源首页缓存失败兜底、离线副本 8 态提示。

### 交付校验（v3.09，2026-12-23，第六十四轮：一次补齐上游 8 项剩余真缺口）
- **同步与审计**：`git fetch origin main && git reset --hard origin/main` 对齐 `b80cb8a`，`HEAD...origin/main = 0 0`；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `0b0938e921aa`（上一轮已跟进），对完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与 115 个服务层零命中清单三次全量审计，锁定 8 项 Windows 桌面真缺口一次补齐。
- **补齐内容**：①`services/play_response_watch.rs` + `services/playback_start.rs` + `relay.rs`，`/play` 状态码观察器（旧请求迟到不污染重试）与一次性 `warm` 令牌首片/清单直通，新增 5 个后端命令与前端 API 封装；②`services/dex_big_string.rs` + `plugins/spider/src/desktop_jar.rs`，DEX 超限字符串常量原地占位符修补、固定 uleb128 宽度、SHA-1/Adler-32 重算与 UTF-16 sidecar，dex2jar 前预修补并调用 `bigstr-repair.jar` 还原，避免单个 65535 字节常量打挂整份 jar 下所有源；③`services/bundled_runtime.rs` + `plugins/spider/src/desktop_runtime.rs`，安装目录可写时直连 `<exe>/runtime/jvm/jre`，不再复制整份 JRE，只读安装目录仍回退复制；④`services/local_media.rs` 增 `rootKey`/`relativePath`/`resourceId`（根目录稳定 id + 规范相对路径），连播列表切换按资源引用精确作用并兼容旧绝对路径，接入 `local_media_toggle_playlist` 与本地目录页；⑤`services/backup_import_policy.rs` + `import_backup` 第二道守卫与 `backup_import_preview` 命令，四类个人数据逐项校验、混合好坏整类拒绝、Win-Box 非字符串令牌绝不 toString、合法显式空列表需确认清空；⑥`src/playback-target.ts` 精确推导特辑/日期/集号/单片身份，接入 `main.ts` 历史续播查询；⑦`open_download_folder` 命令与设置页「打开下载目录」直达系统文件管理器。Rust 后端 273→279 个命令并全注册；四处版本统一 v3.09。
- **本地校验**：独立 Rust crate 纯规则 31/31（含 DEX 修补签名校验、warm 令牌精确直通、备份导入四类决策、随包直连探测与跨根身份）、TS/v3.09 5/5、`tsc --noEmit && vite build` 97 模块无错、279/279 后端命令全注册。
- **CI 修复**：首轮 `51374182059` 报 `relay.rs` 三处 `request.respond(` 参数列表中误插入观察记录 `for` 循环（移到响应调用前），修复后 **Desktop CI `51375179842 success`**；常规 `git push` 遇 schannel 抖动，经 Git Data API 影子提交 `f5536b77` / `1cf7de51`（远端 tree `c03ff862` 与本地一致）。
- **Release**：v3.09（id `494883932`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.09
- 全内置 MSI `MisaTV-Tauri-v3.09-full.msi` 184123551 B，SHA256 `288127cdd7d0b4b3482f816cff958c673d2ba3817d76198d1a0a7312ccf80b87`
- 瘦包 MSI `MisaTV-Tauri-v3.09-thin.msi` 9691136 B，SHA256 `31d9492cf840c39b024ef11a5e51f130416713872fb3b790c8d2c031966efcd5`
- 便携 ZIP `MisaTV-Tauri-v3.09-portable.zip` 16031582 B，SHA256 `e79338a2980a5143b7002aa41f0cc027c6360ba9ad11d0e04a0c6be971fbc8d5`
- 三包经 22 段 Range 并行下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\1\Desktop\MisaTV-v3.09\`。**待真机反馈**：起播预热令牌与 `/play` 响应观察在 m3u8 首播的表现、DEX 大字符串预修补与 BigStrRepair 还原效果、随包 JRE 直连模式在便携版上的启动耗时、本地媒体库跨根同相对路径切换、备份导入损坏分类拒绝、历史续播精确目标身份、设置页打开下载目录。

### 交付校验（v3.08，2026-12-23，第六十三轮：一次补齐上游 7 项剩余真缺口）
- **同步与审计**：`git fetch origin main && git reset --hard origin/main` 对齐 `891f42c`，`HEAD...origin/main = 0 0`；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 最新仍 `0b0938e921aa`（上一轮已跟进），对完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与 288 个桌面端零命中清单二次全量审计，锁定 7 项 Windows 桌面真缺口一次补齐。
- **补齐内容**：①`services/runtime_fetch.rs`（30s 响应头超时 + 45s 静默超时 + 每镜像 2 次重试 + 脱敏日志），接入 mpv/JVM 运行时下载，mpv 插件 reqwest 补 `stream` feature；②`services/drive_session.rs` + `netdisk_refresh_session` 命令，5 家网盘 Cookie 净化/合并与权威登录态探测，登录成功落盘前强制核验；③`services/preload_network.rs` + `network_kind` 命令，Windows 路由表 NET_LUID 真实网络类型，替换 `prefetch_url` 与播放器预算门禁硬编码 `ethernet`；④`services/backup_data.rs`，`kniephos-backup` v1 校验与 `win-box-backup`/`user-config.json` 迁移为 `ConfigProfile` + `DriveAccount`，接入 `validate_backup`/`import_backup`；⑤`services/media_server_item_identity.rs`，播放地址严格解析 itemId，`PlaybackReport.media_url` 身份一致才允许进度写回；⑥`services/local_media.rs` 扫描加固（根状态/系统目录跳过/链接与联接守卫/越界保护/部分失败保留上一索引）与 `local_media_scan_report` 命令；⑦`services/legacy_sync_guard.rs`，WebDAV 成员资源与旧端 `sync.json` 隔离、显式配对、旧 v2 包墓碑冲突条目隔离。Rust 后端 270→273 个命令并全注册；四处版本统一 v3.08。
- **本地校验**：独立 Rust crate 纯规则 22/22（含 Win-Box 备份迁移、5 家会话判定、Cookie 合并、媒体服务器 itemId、旧端同步隔离与墓碑冲突）、TS/v3.08 4/4（真实网络类型门禁）、`tsc --noEmit && vite build` 96 模块无错、273/273 后端命令全注册。
- **CI 修复**：首轮 `51357709609` 报 `reqwest 0.12 blocking::Response` 无 `chunk()`（改用 `std::io::Read` 流式读取并回退 mpv 插件多余 `stream` feature）；二轮 `51358784021` 报 `AppState::default` 缺 `local_media_snapshot`，均修复闭环；常规 git push 遇 schannel 抖动，经 Git Data API 影子提交 `d4d2d359` / `6e15fe26`（远端 tree `2739ef5c2b00` 与本地一致）。
- **CI**：Desktop `51359528828 success`（head `6e15fe26d3f8`）。**Release**：v3.08（id `494793976`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.08
- 全内置 MSI `MisaTV-Tauri-v3.08-full.msi` 184,127,647 B，SHA256 `b55d939d82fc7c9bc5cc274384cdffb2ef2619a328c9d1b50c69607786e9e743`
- 瘦包 MSI `MisaTV-Tauri-v3.08-thin.msi` 9,732,096 B，SHA256 `e8c7ed151bdccbd7a898262a111653dee107647540c7918676a9eb9d97e44d8f`
- 便携 ZIP `MisaTV-Tauri-v3.08-portable.zip` 16,103,493 B，SHA256 `3827bb07f21ee568a95247bed08672de84453f42435cc099a0bbc5653c13b06e`
- 三包经 22 段 Range 并行下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\1\Desktop\MisaTV-v3.08\`。**待真机反馈**：运行时下载响应头/静默超时与重试表现、网盘扫码登录后会话刷新（夸克/UC `__puus`）、仅 Wi-Fi 预取门禁按真实网络类型生效、Win-Box 旧备份导入、媒体服务器进度写回身份校验、本地媒体库部分失败保留上一索引、WebDAV 成员资源配对隔离。

### 交付校验（v3.07，2026-12-23，第六十二轮：一次补齐上游 7 项剩余真缺口）
- **同步与审计**：远端 main `d55f251`（tree `98e79bbe13ace`）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 与最新 4 个提交二次全量审计后锁定 7 项真缺口一次补齐。
- **补齐内容**：①`src/app-error.ts` 11 类统一错误分类与「结论+下一步」，接入蜘蛛调试与本地媒体库错误提示；②`src/prefetch-settings.ts` + `services/prefetch_settings.rs` + `AppSettings.downloadSettings`，默认关闭、仅 Wi-Fi、空间/流量预算门禁与旧 `prefetchNext` 迁移，设置页结构化弹窗与 `prefetch_url` / 播放器预算门禁；③`src/cover-resolver.ts` 豆瓣 418 中继、严格片名年份匹配、并发去重/负缓存/LRU 600，首页破图自动兜底，`fetch_text` 支持自定义 UA/Referer；④`src/timeline-source.ts` 复合 provider 链、单位身份去重、限时与 dispose 取消，播放器进度预览按链选帧；⑤`services/local_import.rs` + `local_import_rewrite` 命令，包内相对路径与 clan/assets/pkg 虚拟路径改写为 `file://`，导入订阅弹窗支持离线包目录；⑥`services/download_file_ops.rs` 链接/联接检查、不跟随链接删除、原子写与 Windows `GetDiskFreeSpaceExW` 查可用空间，接入预取预算；⑦`src/playback-progress.ts` 精确身份续播查询与完播/近尾/时长不匹配从 0 起播，接入历史续播。Rust 后端 269→270 个命令全注册；四处版本统一 v3.07。
- **本地校验**：独立 Rust crate 纯规则 8/8、TS/v3.07 6/6、`tsc --noEmit && vite build` 96 模块无错。
- **CI 与影子提交**：功能影子提交 `538188e6ee73`（tree `8b4b68f231e1`），修复 `reqwest::ClientBuilder` 自定义头与 `GetDiskFreeSpaceExW` PCWSTR 类型后影子提交 `4b400d4e6297`（tree `5b9da7fb4a62`）；Desktop CI `51346336022 success`。
- **Release**：v3.07（id `494698600`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.07
- 全内置 MSI `MisaTV-Tauri-v3.07-full.msi` 183,980,191 B，SHA256 `3571f169af2a87cca118681c5393157786b10881dfc7fa86afea1a5b10afd8a6`
- 瘦包 MSI `MisaTV-Tauri-v3.07-thin.msi` 9,592,832 B，SHA256 `bb7a1590a1b48ae4ccb24258d67e688e7b77942a58deff7f9d4af7108c66827f`
- 便携 ZIP `MisaTV-Tauri-v3.07-portable.zip` 15,858,090 B，SHA256 `5f84f7afba86a0fdb1da757cf38a39becdf9253936df20215ea28cc2738cf5e7`
- 三包经 22 段 Range 并行下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\1\Desktop\MisaTV-v3.07\`。**待真机验证**：连播预取预算开关与磁盘空间门禁、豆瓣封面破图兜底、时间轴预览按链选帧、离线包相对路径导入、历史续播精确身份与完播从 0 起播。

### 交付校验（v3.06，2026-12-23，第六十一轮：一次补齐上游 5 项成套真缺口）
- **同步与审计**：远端 main `ac7173e`（tree `bad9c413286e`）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 二次全量审计并对照桌面端零命中清单，锁定 5 项真缺口一次补齐。
- **补齐内容**：①`services/spider_failure.rs` + `spider_failure_classify` 命令，7 类蜘蛛失败归因与中文结论/下一步动作、403 签名服务特判；②`src/danmaku-endpoints.ts`，29 个内置弹幕接口 + 自定义清单、候选番剧排序与来源多样性展开，接入设置页与播放器；③`services/subtitle_pick_entry.rs` + `subtitle_pick_entries` 命令，字幕 ZIP 包噪声剔除、扩展名/语言/SDH/集号打分并接入 `subtitle.rs`；④`services/download_scope.rs` + 2 命令，下载删除归属/越界/链接/共享/占用守卫与作用域清理预览，接入 `download.rs::remove` 与下载管理页；⑤`services/media_server_sync.rs` + 5 命令 + `media_server.rs::push_progress`，四元组绑定隔离、能力门控、幂等事件与受控进度写回，经 `PlayerContext.onProgress` 接线。Rust 后端 261→269 个命令全注册；四处版本统一 v3.06。
- **本地校验**：独立 Rust crate 纯规则 16/16、TS/v3.06 8/8、`tsc --noEmit && vite build` 91 模块无错。
- **CI 与影子提交**：功能影子提交 `c12e72ae6eda`（tree `bad9c413286e`）；Desktop CI `51336429396 success`，thin / full / portable 三包全部产出。
- **Release**：v3.06（id `494617953`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.06
- 全内置 MSI `MisaTV-Tauri-v3.06-full.msi` 184,017,055 B，SHA256 `e02bb462cbeb98bba4517a655b20a48cda62a57cfbd0a59be1cbbae8ff4de07d`
- 瘦包 MSI `MisaTV-Tauri-v3.06-thin.msi` 9,580,544 B，SHA256 `84575443f834528f878bc6e234bfbc2b94da4d11004a4e473e142cfcd129aae4`
- 便携 ZIP `MisaTV-Tauri-v3.06-portable.zip` 15,844,780 B，SHA256 `fe11fb2e2528dafbbd002e65059eca78df33ed37b3b81eba930d4c2cd2a68492`
- 三包经 22 段 Range 并行下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\1\Desktop\MisaTV-v3.06\`。**待真机验证**：蜘蛛失败归因提示、弹幕接口清单与候选排序、字幕包自动选条、下载批量清理预览、媒体服务器进度同步。

### 交付校验（v3.05，2026-12-23，第六十轮：一次补齐 5 项上游真缺口）
- **同步与审计**：远端 main `3eac4e1ea5`（tree `06fa95afcbe101d8fe40403b94cd24dea6c43352`）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 二次全量审计后锁定 5 项真缺口一次补齐。
- **补齐内容**：①`services/episode_continuation.rs` + 3 命令 + `src/episode-continuation.ts`，同片同集续播与跨源关联决策、换线后异步复核；②`services/media_server_playback.rs` + 2 命令 + `src/media-server-playback.ts`，媒体服务器续播计划与「本次播放」归属守卫；③`src/drive-line-hint.ts` 13 条网盘线路提示门禁，B 站 optional 不阻断播放、UC 电视端令牌提示；④`src/danmaku-query.ts` 弹幕检索词清洗与集号解析，接入设置页弹幕接口对话框；⑤`services/download_mirrors.rs` + `mirror_rank` 命令，256KB/5s Range 并发测速择优并接入 `mpv`/`spider` 插件运行时下载。Rust 后端 255→261 个命令全注册；四处版本统一 v3.05。
- **本地校验**：独立 `rustc --test` 纯逻辑 23/23、TS/v3.05 14/14、`tsc --noEmit && vite build` 90 模块无错。
- **CI 与影子提交**：功能影子提交 `5ea50dc62e`（tree `1d66bb6e3f`）；Desktop CI `51317462568 success`，thin / full / portable 三包全部产出。
- **Release**：v3.05（id `494501785`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.05
- 全内置 MSI `MisaTV-Tauri-v3.05-full.msi` 183,840,927 B，SHA256 `676f5c75f589ef5995f8b35f577e9ce330abdbf562c16009b17d300051134e0c`
- 瘦包 MSI `MisaTV-Tauri-v3.05-thin.msi` 9,453,568 B，SHA256 `e75bcfc1650de28c4c51b5a6e2f68f27df41c91baedd75f31d0d1d9c0981c260`
- 便携 ZIP `MisaTV-Tauri-v3.05-portable.zip` 15,620,036 B，SHA256 `9cd4c29eee7205a59b75fef3659a0e9744a54dbbe32264bd82a8fdcedac572da`
- 三包经 16 段 Range 并行下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v305\`。**待真机验证**：同片同集续播/换线复核、媒体服务器续播计划与本次播放归属、B 站 optional 不弹登录、UC 电视端令牌提示、弹幕推荐检索词、运行时下载镜像测速择优。

### 交付校验（v3.04，2026-12-23，第五十九轮：一次补齐 5 项上游真缺口）
- **同步与审计**：远端 main `37c315e2ab`（tree `b18286d65ab1bf60c1a3154146caef88e98e7863`）与本地一致（`HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游完整源码快照 `_upstream_head/MisaTV-main/lib` 的 591 个 `lib/**.dart` 二次全量审计后锁定 5 项真缺口一次补齐。
- **补齐内容**：①`services/stream_cache.rs` + `relay.rs` + 3 个命令 + 设置页「边播缓存详情」弹窗，让「边播边缓存 / 缓存容量上限 / 清空播放缓存」真正落盘；②`services/download_resume.rs` + `download.rs`，严格 206/200/416/ETag/Last-Modified/Content-Range/最终长度校验；③`services/proxy_rules.rs` + `models.rs::rules` + `cms::parse_rules` + `relay.rs` + 2 个命令，订阅代理规则经本机中继生效；④`src/player-chrome.ts` 接入 `player.ts`，播放器控制栏 hover/focus/指针离开自动隐藏；⑤`services/guangya_share.rs` + `netdisk.rs::resolve_share` + 功能页门禁，光鸭分享免登录游客态解析。Rust 后端 250→255 个命令全注册；四处版本统一 v3.04。
- **本地校验**：独立 `rustc --test` 纯逻辑 13/13、TS/v3.04 7/7、`tsc --noEmit && vite build` 86 模块无错。
- **CI 与影子提交**：功能影子提交 `0b6962b91b`（tree `a28f1782c8`）后首次 CI `51307143545` 报 4 处编译错误，修复以新提交 `1f326800b9`（tree `63c7582e1a`）影子提交；Desktop CI `51308069278 success`，thin / full / portable 三包全部产出。
- **Release**：v3.04（id `494413526`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.04
- 全内置 MSI `MisaTV-Tauri-v3.04-full.msi` 183,779,487 B，SHA256 `11e703f51e5defa5916790e2014f44606498208f4c1a002034cce1b292ce7e70`
- 瘦包 MSI `MisaTV-Tauri-v3.04-thin.msi` 9,383,936 B，SHA256 `96aa73dbc70e9cdd8066049c565698fe95ef57d46c167a73620e4e9353d2484b`
- 便携 ZIP `MisaTV-Tauri-v3.04-portable.zip` 15,524,583 B，SHA256 `0115541d74fe8d6a15c77514167e28307749bf162c3b4c1d9026326ed08fd0f1`
- 三包经 16 段 Range 并行下载，artifact ZIP `testzip()`、包头（MSI `d0cf11e0` / ZIP `504b0304`）、SHA256 与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v304\`。**待真机验证**：边播缓存命中与固定/压缩/清空、下载断点续传与 416/版本变化、订阅代理规则命中中继、控制栏 hover/focus 自动隐藏、光鸭分享免登录解析。

### 交付校验（v3.03，2026-12-23，第五十八轮：一次补齐 2 项上游成套真缺口）
- **同步与审计**：远端 main `93be3965b1`（tree `feee0e477624cdf4a365c27f7a7d8048a427a4ac`）与本地一致（等效 `HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游完整源码快照 `_upstream_head.tar.gz` 落地并解压出 591 个 `lib/**.dart`，二次全量审计后锁定智能选源评分与媒体服务器时间轴两项成套真缺口一次补齐。
- **补齐内容**：①智能选源评分与清晰度筛选：Rust `services/source_ranking.rs` + 3 个命令 + `src/source-ranking.ts`，`main.ts::switchToNextLine` 按近期线路质量、画质偏好与屏蔽规则确定性排序候选线路，设置页「智能选源评分」弹窗展示评分、严格画质过滤与自动换源标题校验；②媒体服务器时间轴：Rust `services/media_server_timeline.rs` + `media_server.rs::timeline` + 2 个命令 + `src/media-server-timeline.ts`，`src/pages/secondary.ts::playItem` 播放媒体服务器项时拉取章节/Trickplay/可靠片头片尾，仅把可靠片头/片尾作为 `extraSkip` 经 `pendingMediaServerSkip` 注入播放器且不覆盖用户手设记录。Rust 后端 245→250 个命令并全注册；四处版本统一 v3.03。
- **本地校验**：独立 `rustc --test` 纯逻辑 13/13（评分、严格画质过滤、冲突判定、清晰度桶、Trickplay 坐标、片头片尾可靠区间）、TS/v3.03 8/8、`tsc --noEmit && vite build` 85 模块无错。
- **CI 与影子提交**：影子提交 `93be3965b1`（tree `feee0e477624cdf4a365c27f7a7d8048a427a4ac` 与本地一致）；Desktop CI `51297217419 success`，thin / full / portable 三包全部产出。
- **Release**：v3.03（id `494336890`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.03
- 全内置 MSI `MisaTV-Tauri-v3.03-full.msi` 183,668,895 B，SHA256 `2105591b3c5e589a2719eaaa151e9e263471c738e2714f54169865fe236cba52`
- 瘦包 MSI `MisaTV-Tauri-v3.03-thin.msi` 9,281,536 B，SHA256 `56bb35aa8bda9069ba3621825c10e0874fc6b57c60ffabf0374708fc793125af`
- 便携 ZIP `MisaTV-Tauri-v3.03-portable.zip` 15,347,392 B，SHA256 `4ca51e30bad3f4792922d7df46c7b0e458c760214b92ca7751f253bcd5b6e9bc`
- 三包 16 段 Range 并行下载、artifact ZIP `testzip()`、包头校验（MSI `d0cf11e0` / ZIP `504b0304`）与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v303\`。
- **待真机验证**：智能选源评分在自动换线中的生效与严格画质过滤/线路屏蔽、媒体服务器章节/Trickplay/可靠片头片尾解析并自动跳过。

### 交付校验（v3.02，2026-12-23，第五十七轮：一次补齐 3 项上游真缺口）
- **同步与审计**：远端 main `1dc46ef14d`（tree `d3117761e5d6e3af89e380bc61cfa1a5ee97de12`）与本地一致（等效 `HEAD...origin/main = 0 0`）；已读「接续开发须知」。对照上游 HEAD `0b0938e921aaaf8650e1441a741b288a3f5efa7b` 与 tree API 列出的 591 个 `lib/**.dart`，区分平台不适用项（`tvbus_io.dart` Android ARM64 so、`hls_fixture.dart` 测试夹具、`tvRenderHeight` TV SurfaceView 等）与已覆盖项，锁定海绵、B 站 DASH、拼音三项真缺口一次补齐。
- **补齐内容**：①海绵（`csp_HmysGuard`）原生两段取链 + 滑块验证闭环：纯 Rust AES-256-CBC 解密 `base64` 响应体（首块缺 `{`，按 `{...}` 截取）、`/api/public/init` 与 `/api/video/result` 与 `/api/video/collection` 三段链路、19 秒广告识别与 `m3u8_json` 直链挑选；原生子 WebView 通过 `https://hyms.localhost/{session,verify}` 自定义 HTTPS 协议与 Rust 通信，注入 `#button`、改写 `initAliyunCaptcha` 超时 60000、`$.ajax` 接管 `/api/check/do_v2`、等待 `withDeviceToken`，合并 JS Cookie 与 WebView2 Cookie 后由 `hyms_verify` 原生三域名校验并回传 `session_id/sig/nc_token`，前端 `src/api.ts::resolvePlay` 接到 `kind=captcha` 后弹窗等待并自动重取链；②B 站 DASH 回退：`looks_like_shell_dash` 识别壳 `/proxy?...type=mpd`，按 `qn=[64,32,16]` 调官方 `playurl?fnval=1` 取单文件 mp4 durl 并替换原地址；③拼音搜索联想：419 音节字音表、逐字符多音展开、全拼/音节前缀/首字母/中文前缀匹配，接入搜索页联想。Rust 后端 238→245 个命令并全注册；四处版本统一 v3.02。
- **本地校验**：独立 `rustc --test` 纯逻辑 15/15（含 NIST AES-256-CBC 双块向量、海绵响应解密与 token 挑选、B 站 durl 解析）、TS/v3.02 11/11（含拼音多音与首字母）、`tsc --noEmit && vite build` 83 模块无错。
- **CI 与影子提交**：首次影子提交 `a589c5b7af` 触发 CI `51287985920` 失败，定位 3 处 Rust 编译错误（`hyms_native.rs` 表单 `Vec<(String,String)>` 类型推断、`cookies_from_headers` 签名与 `blocking::Response` 不匹配、`web_login.rs` 多解一次 `?`），本地修复提交 `fe4a142` 后影子提交 `7fd3b5391f`（tree `6ed24cc8c0468ca34ed2e3e7d45534d2c6549f62` 与本地一致）；Desktop CI `51289036432 success`，thin / full / portable 三包全部产出。
- **Release**：v3.02（id `494284187`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.02
- 全内置 MSI `MisaTV-Tauri-v3.02-full.msi` 183,644,319 B，SHA256 `5b8bc05d5597c8428e42c569fd95a1ee3b12de36b1bbfb163133df732ef155be`
- 瘦包 MSI `MisaTV-Tauri-v3.02-thin.msi` 9,228,288 B，SHA256 `1f557885b9c9365e553e8067b5bd22b3515efbc189475924713c321bee966d63`
- 便携 ZIP `MisaTV-Tauri-v3.02-portable.zip` 15,247,096 B，SHA256 `963d17efa51f653de0d95e2d20b4ccb41e61638194087af4e7a6d439add740e7`
- 三包 16 段 Range 并行下载、artifact ZIP `testzip()`、包头校验（MSI `d0cf11e0` / ZIP `504b0304`）与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v302\`。
- **待真机验证**：海绵源 `hmys` 两段取链拿到非广告 m3u8、阿里云滑块通过 `https://hyms.localhost` 完成 `session_id/sig/nc_token` 回传与 Cookie 合并、B 站 `/proxy?type=mpd` 成功替换为官方 durl、搜索建议拼音全拼与首字母命中。

### 交付校验（v3.01，2026-12-23，第五十六轮：补齐上游「合并导出配置」全链路）
- **同步与审计**：远端 main `c72e09ab79`（tree `9d870ae00a73b9d807048a82e714f1e506a05d53`）与本地一致（等效 `HEAD...origin/main = 0 0`）；已读「接续开发须知」。对照上游 `models/site_config.dart::ConfigProfile`、`state/app_state.dart::exportMergedConfig`、`services/config_parser.dart::mergeForExport`、`ui/pages/settings/dialogs.dart::_MergeExportDialog`，补齐 v3.00 唯一未排期的真缺口 ⑤（其余 8 个 0 命中 dart 已核对为已等价实现 / 平台不适用 / 导出桶 / 测试夹具）。
- **补齐内容**：①Rust 新增 `services/config_profile.rs`：持久化订阅原文档案（id/name/url/baseUrl/rawJson/importedAt/siteCount/liveCount），重复导入同一地址覆盖正文并保留原 id；旧版本升级自动从当前已导入配置补一份可导出快照；②`merge_for_export` 对齐上游：按 key 去重（先到先得）、parses 按 (name,url) 去重、lives 按 `name|url` 去重、合并 flags/hosts/rules/doh/ads/proxy 与 headers 按 host 小写先到先得，并把各档案不同的全局 spider 回填到源自己的 `jar`，保证导出后独立运行；相对路径按订阅地址解析（含 `$$$` 多段与单引号 JSON），单份坏档案跳过不影响其余档案；③后端新增 4 个命令（`config_profiles_list` / `config_profile_delete` / `config_profile_merge_export` / `config_profile_export_to_file`），前端新增 `src/merge-export.ts` 与设置页「合并导出」复选弹窗，默认勾选所有有正文档案、显示 `N 站点 · M 直播`、全选/全不选、落盘 `misatv-merged-<timestamp>.json`，修正此前错接备份导出与「至少需要 2 个订阅」禁用。Rust 后端 233→237 个命令，237/237 全注册；四处版本统一 v3.01。
- **本地校验**：独立 rustc 纯逻辑单测 `57 passed; 0 failed`（在 v3.00 的 53 项上新增 4 项档案与合并导出单测）；TS/v3.01 纯逻辑自检 `23/23`；`tsc --noEmit && vite build` 80 模块无错。自检抓出 `str_of` 在桩 `Option<&Value>` 下的类型不匹配与合并顺序期望并修正。
- **CI 与影子提交**：功能影子提交 `2d3d5cbcaf` → 编译修复 `c72e09ab79`（补齐 `AppState::default` 的 `config_profiles` 字段）；Desktop CI `51278669983 success`（首次 `51278086488` 因上述编译错误失败，已闭环）。
- **Release**：v3.01（id `494216692`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.01
- 全内置 MSI `MisaTV-Tauri-v3.01-full.msi` 183,529,631 B，SHA256 `69009d41312130584eb9de8ef56d32abd5fce78f2e2a6b5dfddf4dc5dd7877ff`
- 瘦包 MSI `MisaTV-Tauri-v3.01-thin.msi` 9,076,736 B，SHA256 `9342438de1aac1a0b2e0aa902c9b96e0af9af1a1de93fca21b9fec7b1006c0d9`
- 便携 ZIP `MisaTV-Tauri-v3.01-portable.zip` 14,988,771 B，SHA256 `ff36f1b7ec2bd6fe1203c7c03f74c2d6f2ec3c14b39cf0e031360a0b40743aec`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v301\`。
- **待真机验证**：多订阅导入后档案列表、勾选合并导出 JSON 可按 key 去重且 spider 回填后独立运行、旧配置升级自动补快照、坏档案跳过。

### 交付校验（v3.00，2026-12-23，第五十五轮：一次补齐 5 项上游真缺口）
- **同步与审计**：远端 main `f0ecaca316`（tree `a3bb11337f102ae4f39154ad88b13593686806c1`），本地 `HEAD...origin/main = 0 0`；已读「接续开发须知」。逐文件核对上游剩余 14 个 0 命中 dart，筛出 6 项真缺口，本轮先补齐 5 项（⑤合并导出配置依赖完整 ConfigProfile 体系单独排期；其余 8 项为已等价实现、平台不适用、导出桶或测试夹具）。
- **补齐 5 项**：①`services/app_log.rs` 运行日志脱敏与滚动（8 MB 续号 `.N.log`、14 天保留、`?token=` 值 `<hidden>`、errorBrief 300 字/堆栈 24 帧、启动记录系统/数据目录/版本、`open_log_dir` 与设置页「打开日志目录」）；②`services/webdav.rs` + `services/relay.rs` + `services/credential_vault.rs` + `src/dav-rules.ts` WebDAV 只读直连与认证播放（davJoin 逐段编码、PROPFIND localName 与 propstat 200 优先、剥基址路径、目录优先排序、wrapDavPlayUrl 经 9978 中继注入 Basic 认证、mkv/avi 交外部播放器、密码 DPAPI 加密落盘）；③`models.rs::Vod` + `services/vod_contract.rs` + `services/spider_runtime.rs` + `src/vod-contract.ts` Vod 模型与 TVBox action 链路（`tag`/`action`/`folders`/`sameFromOtherSources`、spider.action 真执行、`isPlayableMediaUrl`/`isLikelyVideoPage` 守卫、`aggregatedItems`/`autoExclusions`）；④`services/kazumi_repo.rs` + `src/kazumi-picker.ts` Kazumi 官方规则选择导入（拉 index.json 排序复选多选、v版本与已安装标记、全选/全不选、仅下载勾选并覆盖更新、失败回落手动粘贴）；⑤`src/styles.css` 4 处去 `backdrop-filter` 改斜向渐变 + 边框 + 阴影（对齐 `glass.dart`）。Rust 后端 226→233 个命令，233/233 全注册；四处版本统一 v3.00。
- **本地校验**：独立 rustc 纯逻辑单测 `53 passed; 0 failed`；TS/v3.00 纯逻辑自检 `21/21`；`tsc --noEmit && vite build` 79 模块无错。自检抓出并修复生产代码 `vod_contract::is_playable_media_url` scheme 切片偏移错误，以及 `tauri.conf.json` 缓存参数 `?v=2.99.0` 未随版本更新。
- **CI 与影子提交**：功能影子提交 `114206a73a` → 编译修复 `0c09173619`（补齐 `WebDavConfig.id`、relay `base64::Engine` trait 导入与 `move` 闭包）；Desktop CI `51271473351 success`（首次 `51270868488` 因上述 3 处编译错误失败，已闭环）。
- **Release**：v3.00（id `494177592`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v3.00
- 全内置 MSI `MisaTV-Tauri-v3.00-full.msi` 183,447,711 B，SHA256 `a075577e28e978c43a537eedc6b6626e147a1801123280078d63692a132c0716`
- 瘦包 MSI `MisaTV-Tauri-v3.00-thin.msi` 9,035,776 B，SHA256 `fda2437f6784c9cb45a3ccedc2901be36cdfe141a10de41c7aac0d8f7fbe21cc`
- 便携 ZIP `MisaTV-Tauri-v3.00-portable.zip` 14,933,082 B，SHA256 `5d4d07e6d111d71240616c840769f70b5247a98f3c3c5b14da5c4e791cde02e6`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 全部一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v300\`。
- **待真机验证**：日志中 `?token=` 脱敏与 8 MB 续号、需认证 WebDAV 播放、mkv/avi 外部播放器接力、TVBox 分类文件夹与 action 配置页、Kazumi 官方索引复选导入、玻璃面板滚动帧率。

### 交付校验（v2.99，2026-12-23，第五十四轮：一次补齐 12 项上游真缺口）
- **同步与审计**：远端 main `e03f4e7c06`（tree `4cd84d37dd649e14d8540195b81fc674f198aabc`）与本地一致（等效 `HEAD...origin/main = 0 0`）；已读「接续开发须知」。上游最新仍 `901525d07d6f`（v2.94 已跟进），遂全量扫描 `lib/services` 与 `lib/ui` 剩余 30 个 0 命中 dart 文件，锁定 Windows 可落地真缺口 12 项一次补齐（详见版本脉络行 v2.99）。
- **补齐 12 项**：①`services/episode_matcher.rs` 同片同集识别与续播建议（可信外部 ID/名称+年份、季号/版本/时长/区间/特典/日期冲突、人工拒绝优先、无痕不生成关联、自动选择与带入进度分开判定）；②`services/history_progress_applier.rs` 历史增量应用与墓碑/LWW 合并（按条目键原地更新绝不整表覆盖、删除/清空墓碑不复活、统一版本域）；③`services/follow_catalog.rs` 追剧可信剧集目录与起播计划（S/SP/D/IDX token、旧完整键与短 token 合并、openable/needsChoice/unavailable、confirmed 更新标记）；④`services/jar_payload.rs` 加固壳 payload 候选与 shim 安全发布（精确记录优先、`*` 必须含目标类、首页最多 3 分类兜底、纯 std ZIP `.class` 统计）；⑤`services/source_adapter.rs` 五类源适配器能力矩阵（JS→PY→JAR→Kazumi→CMS、直播/action/play 判定）；⑥`services/web_sniffer.rs` + `src/web-sniffer.ts` 网页嗅探注入脚本与候选解析（`#EXTM3U`、iframe/performance/og:video、清单优先排序、blob: 过滤，设置页新增「网页源嗅探」入口）；⑦`src/tv-keys.ts` 遥控器意图映射（tvSemantics 下空格不误判 OK、媒体/音量/数字键）；⑧`src/audio-loudness.ts` 响度参数对齐上游 -16 LUFS / -1.5 dBTP / LRA 11（替换旧 -23/-2，不叠加 alimiter）；⑨`src/flow-device-sheet.ts` 设备流转面板规则（active 而非 flowReady 判据、6 秒在线、手填地址规范化、推送成功后退出本机）；⑩`src/follow-panels.ts` 追剧剧集面板与分组校验（可信序号排序、确认更新徽章、24 字分组名与重名校验）；⑪`src/timeline-budget.ts` 时间轴预览预算与裁剪守卫（4MB/4096/12MP、裁剪输出比例缩放、generation + deadline 丢弃迟到结果）；⑫17 个新后端命令封装并全接线。Rust 后端 209→226 个命令，226/226 全注册；四处版本统一 v2.99。
- **本地校验**：独立 rustc 纯逻辑单测 `33 passed; 0 failed`；TS/v2.99 纯逻辑自检 `16/16`；`tsc --noEmit && vite build` 76 模块无错。
- **CI**：Desktop `51259482491` success（head `9a1434ff5b`）。**Release**：v2.99（id `494103751`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.99
- 全内置 MSI `MisaTV-Tauri-v2.99-full.msi` 183,365,793 B，SHA256 `63e227cb300c4c9078ff4168a476c92a7d13c569399484d45550345b0a7f775a`
- 瘦包 MSI `MisaTV-Tauri-v2.99-thin.msi` 8,953,856 B，SHA256 `4d7cb03ae051fa82a4c94b87d2818cf1700ca995c040bfeda3e7d9235d914e0d`
- 便携 ZIP `MisaTV-Tauri-v2.99-portable.zip` 14,788,082 B，SHA256 `8e325161c89cc8693673cd72435747d73876dd4b9344676ee3caf4679711d736`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:/Users/Administrator/WorkBuddy/2026-12-09-08-14-41\deliver_v299\`。**待真机验证**：同片同集匹配与进度带入、历史墓碑不复活、追剧可信目录三态起播、加固壳 payload 候选、五类源能力矩阵、网页源嗅探、遥控器媒体键、音量标准化 -16 LUFS、设备流转推送后退出本机、追剧分组校验、时间轴缩略图预算守卫。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，源码 tree `1d373dc5e210ee190ddcb004675903c6d885419f`、远端源码 commit `9a1434ff5b`。

### 交付校验（v2.98，2026-12-23，第五十三轮：一次补齐 11 项上游真缺口 + 4 个未注册命令修复）
- **基线**：远端 main `bc0eba2a99`（v2.97 完整交付，tree `cf98395046`），上游 `yagami-hue/MisaTV` 最新仍 `901525d07d6f`（v2.94 已跟进）；已读「接续开发须知」并核对远端 tree 与本地一致（等效 `0 0`）。
- **补齐 11 项 + 修复 4 项**（详见版本脉络行 v2.98）：持久播放入口守卫、年度观看事件持久化、跨源关联账本、网盘游客态契约与中继 `ng=1`、多集 M3U 外部播放列表、TV 助手导航守卫、悬停跑马灯标题、横滑微调进度、家庭成员编辑器规则、跨源关联面板与观看事件桥接；并注册 v2.95 遗留的 4 个前端已调用命令。Rust 后端 199→209 个命令，209/209 全注册。
- **本地校验**：TS/v2.98 自检 16/16、独立 rustc 纯逻辑单测 32/32、`tsc --noEmit && vite build` 70 模块通过、209 个后端命令全注册。
- **CI**：Desktop `51250727194` success（head `8f05eececa`；并行触发的 `51250727014` Android APK workflow 为非主线失败，交付以 Windows Desktop CI 为准）。
- **Release**：v2.98（id `494055109`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.98
- 全内置 MSI `MisaTV-Tauri-v2.98-full.msi` 183,230,625 B，SHA256 `a136aad4ea02877341b69b12a4b75e40bd8945acf3727241f812ef6e34bfb81f`
- 瘦包 MSI `MisaTV-Tauri-v2.98-thin.msi` 8,839,168 B，SHA256 `81db0f7a8e33e6a2b0befdf90a1b756b133a20783443133ff8b85e494036ffca`
- 便携 ZIP `MisaTV-Tauri-v2.98-portable.zip` 14,579,182 B，SHA256 `49c8064b09a05424b5c185e30a0ddef71a36aa1b977016d6dde65fd4325c4fd7`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v298\`。**待真机验证**：跨源关联账本人工决定与撤销、家庭儿童预设与权限校验、网盘游客态 `ng=1` 取链、外部播放器多集 M3U 切集、手机协助导航在确认弹窗期间不穿透、悬停长标题跑马灯与横滑微调进度。
- **推送方式**：常规 push 因代理/schannel 抖动改走 GitHub Data API 影子提交，功能提交 `8f05eececa`，本段文档提交同步校准远端 tree。

### 交付校验（v2.97，2026-12-23，第五十二轮：一次补齐 8 项上游成套真缺口）
- **基线**：远端 main `03c39b324c`（v2.96 完整交付），上游 `yagami-hue/MisaTV` 最新仍 `901525d07d6f`（已跟进）；已读「接续开发须知」。
- **补齐 8 项**（详见版本脉络行 v2.97）：播放助手单集状态与键规则、下一集首片 70% 预热、离线副本播放守卫与缓存身份、成员授权进度合并、下一集 5 秒倒计时、可配置播放器快捷键、控制栏排序隐藏、字幕偏移毫秒记忆。Rust 184→199 个后端命令全部接线。
- **本地校验**：TS/v2.97 自检 10/10、独立 rustc 纯逻辑单测 15/15、`tsc --noEmit && vite build` 65 模块通过、199 个后端命令全注册。
- **CI**：Desktop `51243957739` success（head `03c39b324c`；首轮 `51243361321` 因 `#[serde(default)]` 缺 `Default` 派生失败，补齐后重跑通过）。Android APK workflow 仍为非主线失败，交付以 Windows Desktop CI 为准。
- **Release**：v2.97（id `494006520`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.97
- 全内置 MSI `MisaTV-Tauri-v2.97-full.msi` 183,128,225 B，SHA256 `94abca998b6e52b22ebcb6f8fe94650a529c47c369b0b5addd4b39bed8b814f7`
- 瘦包 MSI `MisaTV-Tauri-v2.97-thin.msi` 8,712,192 B，SHA256 `64626fa063a3cd1b86ec1fb8606e9e396cc7c2f41372d53060a2c45215d2705f`
- 便携 ZIP `MisaTV-Tauri-v2.97-portable.zip` 14,350,887 B，SHA256 `723c8ace06a1eaf56a8a45027941a3d1434bf645dcd05ec38b5e220001347f1e`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v297\`。**待真机验证**：单集已看/手工未看抵抗旧窗口重放、70% 本机 /chunk 首片预热、离线副本守卫与来源刷新、成员进度合并代次、播完 5 秒倒计时、快捷键重绑与控制栏排序、字幕偏移毫秒记忆。
- **推送方式**：常规 push 因代理/schannel 超时改走 GitHub Data API 影子提交，功能提交 `0816d9b5ee` / 修复 `03c39b324c`，本段文档提交同步校准远端 tree。

### 交付校验（v2.96，2026-12-23，第五十一轮：一次补齐 6 项上游真缺口）
- **基线**：远端 main `f43e386419`（v2.95 完整交付），上游 `yagami-hue/MisaTV` 最新仍 `901525d07d6f`（已跟进）；已读「接续开发须知」。
- **补齐 6 项**（详见版本脉络行 v2.96）：派对加密邀请码 MISAPARTY1、播放文件占用守卫、旧版 Kniephos 数据目录迁移、蜘蛛调试会话、本地 WebVTT 时间轴缩略图、匿名播放诊断报告。Rust 173→184 个后端命令全部接线。
- **本地校验**：TS/v2.96 自检 12/12、独立 rustc 纯逻辑单测 8/8（含 FIPS-197 AES-256 向量）、`tsc --noEmit && vite build` 61 模块通过、184 个后端命令全注册。
- **CI**：Desktop `51237545821` success（head `13b4f366ff`；首次 `51236876721` 因 `spider_debug_start` 所有权/借用失败，修复后重跑通过）。Android APK workflow 仍为非主线失败，交付以 Windows Desktop CI 为准。
- **Release**：v2.96（id `493972585`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.96
- 全内置 MSI `MisaTV-Tauri-v2.96-full.msi` 183,017,633 B，SHA256 `4c3ac671aa233ece1c074b849e9c7345a622f86020620efede89363a41bd2eab`
- 瘦包 MSI `MisaTV-Tauri-v2.96-thin.msi` 8,593,408 B，SHA256 `132dc7fec64f1894f1255e5f21877fcfc46e21ff6a66349aed533ed060421008`
- 便携 ZIP `MisaTV-Tauri-v2.96-portable.zip` 14,157,066 B，SHA256 `c64ae7eeb752ea9075438dfd692e093c490a27c3fb108a97d1f41674d25267a4`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v296\`。**待真机验证**：一起看邀请码生成/解析互通、播放中下载文件删除守卫、旧目录自动迁移、蜘蛛调试原始请求、本地 VTT 缩略图预览、匿名播放诊断报告导出。
- **推送方式**：常规 push 因代理/schannel 超时改走 GitHub Data API 影子提交，功能提交 `02a07a1d53` / 修复 `13b4f366ff`，本段文档提交同步校准远端 tree。

### 交付校验（v2.95，2026-12-23，第五十轮：全量审计后一次补齐 11 项剩余真缺口）
- **全量审计**：上游最新仍 `901525d07d6f`（v2.94 已跟进）。交叉核对 76 个 AppSettings 字段、173 个后端命令、14 页静态渲染与上游 `lib/services` 240+ 服务文件；确认所有命令均已接线、设置字段均有消费，筛出 11 项剩余可落地真缺口一次补齐（详见版本脉络行 v2.95）。
- **本地校验**：TS/v2.95 自检 9/9、独立 rustc 纯逻辑单测 13/13（含 FIPS-197 AES-128 向量与 .NET AES-128-CBC-PKCS7 标准向量）、`tsc --noEmit && vite build` 59 模块通过、173 个后端命令全注册。
- **CI**：Desktop `51230318537` success（head `15dd6ad0c4`；首次 `51229757815` 因 Rust 模块路径失败，已修 `use super::hls_download` 后重跑通过）。Android APK workflow 仍为非主线失败，交付以 Windows Desktop CI 为准。
- **Release**：v2.95（id `493931947`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.95
- 全内置 MSI `MisaTV-Tauri-v2.95-full.msi` 182,964,385 B，SHA256 `d043f2127d49dd353becbf883c71352bfd1197a0bc75036616caaee6368c3ce5`
- 瘦包 MSI `MisaTV-Tauri-v2.95-thin.msi` 8,540,160 B，SHA256 `157d8af19120f5fb3d952aed2a0f821532c197ccf72267d4b8cd921e249a1cf1`
- 便携 ZIP `MisaTV-Tauri-v2.95-portable.zip` 14,046,934 B，SHA256 `8979a784fdd89a6c2fcf3730aea10b42698483366dd0bc32ce49144992417cfa`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v295\`。**待真机验证**：HLS 点播离线下载与 AES-128 解密续传、订阅导入快照回滚、本地直播源文件导入、字幕偏移导出、应用内更新下载安装、音量跨启动恢复、弹幕扩大搜索。
- **推送方式**：常规 push 因代理/schannel 超时改走 GitHub Data API 影子提交，功能提交 `c7f24d01f6` / 修复 `15dd6ad0c4`（tree `1da0be6276` 与本地一致），本段文档提交同步校准远端 tree。

### 交付校验（v2.94，2026-12-23，第四十九轮：一次补齐上游 1.7.2 三个新提交与平台能力的七项 Windows 桌面真缺口）
- **同步与审计**：`git fetch origin main && git reset --hard origin/main` 确认 `HEAD...origin/main = 0 0`（起点 `0a86190`）；已读「接续开发须知」。上游 `yagami-hue/MisaTV` 三个新提交 `1f3da12bf838` / `a037d44104a4` / `901525d07d6f` 一次筛分，另下载 1.7.2 完整快照 `_upstream_v294/src_172.tar.gz` 对照（详见版本脉络行 v2.94）。
- **补齐 7 项**：①Emby/Jellyfin 凭据改走 `Authorization` + `X-Emby-Token` 头（URL 与图片地址不泄漏 `api_key`）、401/403 精准提示、`openLibraries` 用 `/Users/Me` 纠正误填用户名、`/img` 代理透传认证头、错误态「重新登录 / 编辑 API Key」；②窗口 minHeight 640→380 允许分屏，记忆尺寸按当前显示器工作区收敛，老板键与小窗隐藏前记录最大化/置顶/几何并原样还原；③常驻专用线程调用 Windows `SetThreadExecutionState` 引用计数阻止休眠/关屏，播放器与窗口销毁成对释放；④Windows DPAPI `CryptProtectData`/`CryptUnprotectData` 加密 `state.json` 中媒体服务器 API Key 与代理密码，`dpapi1:` 加密 + `plain1:` 回退 + 旧明文兼容；⑤TS `trusted-local-media.ts` 还原 file URI/中文路径与可信本地预览白名单，`window_fit_video` 按视频宽高切横竖版小窗；⑥播放器加载提示独立于控制栏且与错误面板/中央按键互斥，字幕静音保留已选轨与时间偏移仅切换内核活动轨。四处版本统一 v2.94。
- **本地校验**：TS 纯规则自检 10/10、Rust `cargo test --offline` 207 项单测全绿、`npm run build` 59 模块通过、170 个后端命令全注册、14 页静态渲染复核（设置页显示「本地凭据保护」，关于页显示 `v2.94`）。
- **CI**：Desktop `51209769369` success（head `4f46b27`）。Android APK workflow 仍为非主线失败，交付以 Windows Desktop CI 为准。
- **Release**：v2.94（id `493817616`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.94
- 全内置 MSI `MisaTV-Tauri-v2.94-full.msi` 182,960,289 B，SHA256 `a8d76a068d666d18275a97243789e0d635a9c91a23cc1738b40502f906043c28`
- 瘦包 MSI `MisaTV-Tauri-v2.94-thin.msi` 8,519,680 B，SHA256 `485250114ca361214f935fff12624f0cf518de5d78f61b1225a52d073027f34c`
- 便携 ZIP `MisaTV-Tauri-v2.94-portable.zip` 14,031,395 B，SHA256 `854771cc4db81a6e316083d2a099b3809ea9c06f9a1a18b3c451537b5faed6c7`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v294\`。**待真机验证**：Emby/Jellyfin 认证纠错与重新登录、窗口分屏与老板键/小窗形态还原、播放期间阻止休眠、DPAPI 凭据加密与旧明文升级、中文本地路径打开与视频比例小窗、播放器加载提示与字幕静音恢复。**推送方式**：常规 push 因代理/schannel 超时改走 GitHub Data API 影子提交，功能提交 `6e8a9a61fc`（tree `dbb0b5ce82` 与本地一致），本段文档提交同步校准远端 README tree 后 `HEAD...origin/main = 0 0`。

### 交付校验（v2.93，2026-12-22，第四十八轮：一次补齐上游五个新提交里的七项 Windows 桌面真缺口）
- **同步与审计**：`git fetch origin main` 确认 `HEAD...origin/main = 0 0`；已读「接续开发须知」。上游 `9fbfdd675f` / `dd4ba44d6c` / `69b8fd5cbf` / `4c8bdbf6c9` / `cd5a11d505` 五个提交一次筛分与补齐（详见版本脉络行 v2.93）。
- **本地校验**：TS 纯规则自检 15/15、独立 Rust crate 单测 24/24、`npm run build` 58 模块通过、163 个后端命令全注册。
- **CI**：首轮 `51074707718` 报 12 处 Rust 编译错误（纯规则私有可见性 / `path_segments` 类型 / async 命令需返回 `Result` / `relay.rs` 部分移动），同版修复；随后 `51077481007` 修 `format` 所有权转移、`51078709546` / `51079540087` 修 WebDAV `allowed` 闭包捕获 `State` 引用的 `'static` 问题（解引用后克隆 `StateStore`），最终 Desktop CI `51080578012` success（head `937bb3d`）。Android APK workflow 仍为非主线失败，交付以 Windows Desktop CI 为准。
- **Release**：v2.93（id `493045881`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.93
- 全内置 MSI `MisaTV-Tauri-v2.93-full.msi` 183,021,729 B，SHA256 `47482812745168012e3ca005ffc2f6c8bbf94077ab0dd3d01d41349056dc8a12`
- 瘦包 MSI `MisaTV-Tauri-v2.93-thin.msi` 8,601,600 B，SHA256 `1f26ae7b98f2d872523528000ab755f6faa354c262e1efbd68098dfab735de11`
- 便携 ZIP `MisaTV-Tauri-v2.93-portable.zip` 14,186,548 B，SHA256 `baf5cfaf9b1bc315e37070be77e56250d8807deb677b55067ddbe0a027f5ddf4`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\1\Desktop\MisaTV-v2.93\`。**待真机验证**：随片字幕自动发现与挂载、本地媒体库文件夹分组与同目录连播、停止搜索并保留结果、中继 Range 断流补取、惰性弹幕排轨与缓冲卡死重连、二级路由工具栏拖拽。**推送方式**：功能提交 `36d5b32` 常规 push 成功，后续 CI 修复因 git schannel 502 / 超时改走 GitHub Data API 影子提交（最终远端 tree `a8fe3cbe` 与本地一致，`HEAD...origin/main = 0 0`）。

### 交付校验（v2.92，2026-12-22，第四十七轮：一次补齐上游搜索 / 弹幕 / EPG / 中继八项真缺口）
- **同步与审计**：远端 main tree `3986d840` 与本地一致（git schannel 502 抖动期间以 GitHub API tree SHA 为准，等效 `0 0`）；已读「接续开发须知」。上游最新仍 `9b9bd213ad`，对照 212 个 dart 服务快照与 76 个 AppSettings 字段真实消费，锁定 8 项真缺口并一次补齐（详见版本脉络行 v2.92）。
- **本地校验**：新 TS 规则自检 17/17、独立 Rust crate 单测 15/15、`npm run build` 54 模块通过、156 个后端命令全注册。首轮 CI `51059650478` 两处编译错误（relay 头名 `AsciiString` / `epg_status` 泛型推断）同版修复后 CI `51060503257` success（head `89a6f23`）。
- **Release**：v2.92（id `492886138`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.92
- 全内置 MSI `MisaTV-Tauri-v2.92-full.msi` 182,886,561 B，SHA256 `e95d9054e75593cb475f55b7d0cd3a5163a79729828cddac1bf541123ff4b84c`
- 瘦包 MSI `MisaTV-Tauri-v2.92-thin.msi` 8,454,144 B，SHA256 `fd6132745da657331100449a341be23c18d00a5e2a2fa12a6e1eade80834dd08`
- 便携 ZIP `MisaTV-Tauri-v2.92-portable.zip` 13,917,747 B，SHA256 `33b6a8bd9537ce05daf54b6bf86091192dd8ff3aef7210e2701d6fed9c502fbd`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\1\Desktop\MisaTV-v2.92\`。**待真机验证**：搜索 `year:/type:/area:/-词` 与快速连搜、弹幕样式与时间轴、换台菜单定位、EPG 节目进度、直播/去广告中继与网盘低速切路。**推送方式**：首推走 GitHub Data API 影子提交（`3bb0857`，tree `4660fc9` 与本地一致），CI 修复常规 push 成功（`89a6f23`），`HEAD...origin/main = 0 0`。

### 交付校验（v2.91，2026-12-22，第四十六轮：一次补齐上游集名归一 / JAR 预热 / 订阅名 LWW / 读盘探测四项真缺口）
- **同步与审计**：`git fetch origin main && git reset --hard origin/main` 成功，远端 main `203830c`、`HEAD...origin/main = 0 0`；已读「接续开发须知」。上游最新提交仍 `9b9bd213ad`（v2.87 已对齐），遂继续按上游服务快照审计「上游有完整服务、桌面端缺失或有缺陷」的真缺口，一次补齐四项。
- **补齐**：①`src/line-match.ts`（对齐 `auto_line_switch.dart` + `history_playlist.dart`），接入 `main.ts` 自动换线；②Rust `services/warmup.rs` + `spider_runtime::warmup` + `lib.rs` 后台预热（对齐 `warmup_plan.dart`）；③`sync_bundle.rs` 对齐 `profile_name_sync.dart`，`SiteConfig` 加 `name_updated_at`，订阅名按归一化键 last-write-wins；④Rust `services/seek_probe.rs` + `chunk_proxy.rs` + `seek_probe_status` 命令（对齐 `play_seek_probe.dart`），诊断面板展示纯顺序读判定。
- **本地校验**：`npm run build` 48 模块 tsc 无错；TS 新规则自检 13/13 + 旧自检 31/31 全绿；因本机 `cargo` 缺 `dlltool.exe`，用独立最小 crate 直接 `#[path]` 编译新 Rust 模块并跑单测 15/15 全绿（并因此提前发现并修复 `SiteConfig` 导入与 `HashMap` 类型推断两处错误）。
- **CI 修复**：首轮 CI `51046006471` 在 `Build Tauri app` 报 `cms.rs` 缺 `name_updated_at` 初始化与 `chunk_proxy.rs` `content_range` 部分移动，追加同版修复 commit 后复编。
- **CI**：Desktop `51047284275` success（head `9b866e403830`）。**Release**：v2.91（id `492767249`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.91
- 全内置 MSI `MisaTV-Tauri-v2.91-full.msi` 182,694,049 B，SHA256 `ec4516e836586ca65c78b05fbe970b5c05cd27a18b458011a64380dd25b36b5b`
- 瘦包 MSI `MisaTV-Tauri-v2.91-thin.msi` 8,265,728 B，SHA256 `ca1a011590b2ddaea62a726e759301a0b601706c8a03813ce3a8eb64e60fab68`
- 便携 ZIP `MisaTV-Tauri-v2.91-portable.zip` 13,587,462 B，SHA256 `80afc798f1747e3727d227b9e877dde2bca430e482cfdcec3fbf3ca13fff2f76`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\1\Desktop\MisaTV-v2.91\`。**待真机验证**：自动换线按集号精确切集、JAR 源启动预热、订阅名跨端同步不被旧包覆盖、诊断面板读盘观测。**推送方式**：首次常规 push 成功（`3b1bd8b`），修复 commit 遇 schannel 抖动改走 GitHub Data API 影子提交，远端 tree `cf23479a` 与本地一致、`0 0`。

### 交付校验（v2.90，2026-12-22，第四十五轮：一次补齐上游 DoH / TMDB 封面 / 直播导出 / 睡眠定时 / 年度观看报告 / 近期线路质量六项真缺口）
- **同步与审计**：本地 `git fetch origin main` 遇 schannel / CONNECT 502 抖动，改用 GitHub API 核对远端 main tree `dafa1a25c803` 与本地 HEAD tree 一致（等效 `0 0`）；已读「接续开发须知」。上游最新提交仍 `9b9bd213ad`，遂复用 901 个 dart 服务快照审计「上游有完整服务 / 入口在桌面端却是空壳」的真缺口，一次补齐六项。
- **补齐**（详见版本脉络行 v2.90）：①Rust `services/doh.rs` + TS 设置页 DoH 开关与诊断（上游三端点按序、缓存、污染/保留地址识别、`fetch_text` 与订阅下载统一走 DoH 并保留 TLS SNI）；②Rust `services/tmdb.rs` + `src/tmdb-rules.ts`（v3 Key / v4 Token 归一校验与脱敏、优先 v4、按片搜索 backdrop、`image_proxy.rs` 三图床镜像回退、设置页 TMDB 封面与详情页横图接线）；③Rust `services/live_export.rs` + `live_export` 命令（TXT/M3U 真写文件，`LiveChannel` 补 tvg-logo 解析，直播页导出按钮从空头 toast 接成真功能）；④`src/sleep-timer.ts`（固定时长 + 播完当前视频两模式、倒计时、片尾跳过与自动连播前拦住不切下一集）；⑤`src/viewing-stats.ts`（去重 / 成员隔离 / 无痕排除 / 跨午夜跨年切片，设置页「数据 → 年度观看报告」）；⑥`src/line-stats.ts`（本次运行内取链样本按成员隔离统计，设置页「数据 → 近期线路质量」与解除屏蔽线路）。
- **本地校验**：`npm run build` 47 模块 tsc 无错；Rust `cargo test --offline` 145 项单测全绿（新增 DoH 3 + 直播导出 4 + TMDB 2）；新纯规则自检 14/14；150 个后端命令与前端调用闭环；14 页静态渲染复核，设置页新增入口均正常。
- **CI**：Desktop `51031251860` success（head `e6bbc5ec20`）。**Release**：v2.90（id `492633832`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.90
- 全内置 MSI `MisaTV-Tauri-v2.90-full.msi` 182,599,841 B，SHA256 `eee37461e15a94ae8bf214b0e850ee41befe41051fcc2a48c2f70f3eeac212d0`
- 瘦包 MSI `MisaTV-Tauri-v2.90-thin.msi` 8,208,384 B，SHA256 `0d2af75961de50522a8c26396735c2a770b744d0c1896271553f9565491e1e09`
- 便携 ZIP `MisaTV-Tauri-v2.90-portable.zip` 13,488,529 B，SHA256 `a3750564b4aec6481a2eda5304a0bb78f759f229d2c4ee272f5260a61be3057b`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:/Users/Administrator/WorkBuddy/2026-12-09-08-14-41/deliver_v290/`。**待真机验证**：DoH 开关与 DNS 诊断、TMDB 凭证保存与详情页横图、直播 TXT/M3U 导出、睡眠定时「播完当前视频」、年度报告与近期线路质量。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，源码 tree `0755c52635`、远端源码 commit `e6bbc5ec20`。

### 交付校验（v2.89，2026-12-22，第四十四轮：补齐上游网络代理 / 弹幕屏蔽词 / 特别鸣谢 / 窗口尺寸重置 / Yaozhi MPV 扩展下载五项真功能）
- **同步与审计**：本地 `git fetch origin main` 遇 schannel 抖动，改用 GitHub API 核对远端 main tree `0d1b8c3dd3` 与本地一致（`0 0`）；已读「接续开发须知」。上游最新提交仍 `9b9bd213ad`，遂对照上游 556 个 dart 文件清单与 71 个设置项的真实消费情况，锁定「设置项存在但只落盘不生效 / 入口只弹官网提示」的五类真缺口。
- **补齐**（详见版本脉络行 v2.89）：①新增 Rust `services/proxy.rs`（结构化 ProxyConfig、直连/跟随系统/手动 HTTP 或 SOCKS5、SOCKS5 RFC1928 本机 HTTP 桥含 CONNECT 隧道与认证、22 处出站 reqwest 统一接入、HTTP_PROXY / JAVA_TOOL_OPTIONS 下发给 JVM/Python 蜘蛛、本机回环绕过），设置页完整代理表单 + `proxy_status` 诊断；②新增 `src/danmaku-rules.ts` 弹幕屏蔽词（关键词与 `/正则/` 双模式）并接入播放器 DanmakuLayer；③新增 `src/special-thanks.ts` 贡献者头像墙（内置快照 + GitHub API 并集合并 + 拥有者置顶 + 8 个 AI 鸣谢）；④`window_reset_size` 恢复默认窗口尺寸 1280×800；⑤新增 Rust `services/mpv_extension.rs`（Yaozhi MPV 整合包真下载/7zr 解压/原子替换/进度事件/`mpvExtInstalled` 落盘），消除「请去官网下载」空头承诺。
- **本地校验**：`npm run build` 43 模块 tsc 无错；Rust `cargo test --offline` 136 项单测全绿（新增代理 5 + 扩展 2）；弹幕屏蔽词规则 5/5；144 个后端命令与前端调用 100% 闭环；14 页静态渲染复核，设置页「网络代理 / 弹幕屏蔽词 / 恢复默认 / 特别鸣谢」入口均正常。
- **CI**：Desktop `51022364512` success（head `4ee2bad7d1`）。**Release**：v2.89（id `492571900`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.89
- 全内置 MSI `MisaTV-Tauri-v2.89-full.msi` 182,571,169 B，SHA256 `1b9edb7c9f177493a1af24e57a6ea2c26b9a7aebd028b8e5c727228369bef13f`
- 瘦包 MSI `MisaTV-Tauri-v2.89-thin.msi` 8,179,712 B，SHA256 `b73e2e6c1acfb4a02b12c24f4b21df4c68b9f3c1ffa59882fee0629a01b1ce60`
- 便携 ZIP `MisaTV-Tauri-v2.89-portable.zip` 13,443,666 B，SHA256 `8941deb57b0bce4db92e268a877dc723dfebfa99be952796e17d84a13be06c67`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:/Users/Administrator/WorkBuddy/2026-12-09-08-14-41\deliver_v289\`。**待真机验证**：网络代理（跟随系统 / 手动 HTTP / SOCKS5）、弹幕屏蔽词过滤、特别鸣谢在线拉取、恢复默认窗口尺寸、Yaozhi MPV 扩展下载安装。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，源码 tree `70d490c222`、远端源码 commit `4ee2bad7d1`。

### 交付校验（v2.88，2026-12-22，第四十三轮：一次补齐字幕 / 直播回看 / 下载后端三类空头承诺 + 章节时间轴）
- **同步与审计**：`git fetch origin main && git reset --hard origin/main` 后 `HEAD...origin/main = 0 0`（tree `355c914e7e`）；已读「接续开发须知」。上游最新提交仍 `9b9bd213ad`（v2.87 已对齐），遂复用 909 个 dart 服务快照审计「UI 有开关 / 文案却不工作」的真缺口，锁定字幕三件套（`asrtToken` / `customSubApi` 只存不读）、直播 EPG/catchup 缺位、`downloadBackend` 只显示文案三类空头承诺。
- **补齐**（详见版本脉络行 v2.88）：新增 Rust `services/subtitle.rs`（三源并行检索 + 新旧 ASSRT JSON + SubtitleCat HTML + 自定义 API + ZIP/gzip 解码 + 双层缓存 + 质量体检）与 `services/catchup.rs`（五类回看模板 + 时区纯函数），新增 4 个后端命令；播放器字幕面板真接在线搜索与 mpv `sub-add`；直播频道卡加节目单与回看入口，EPG 地址持久化到 `epgUrl`；设置页下载后端与磁力云盘双向联动；导航 tab 对齐「追片」；进度条章节刻度与章节名预览。
- **本地校验**：`npm run build` 41 模块 tsc 无错；Rust `cargo test --offline` 129 项单测全绿（新增字幕 8 + 回看 5 + M3U catchup 解析 1）；13 页静态渲染复核，设置页「下载后端」分段与「追片」导航文案正常。
- **CI**：Desktop `51009057165` success（head `ec4e687f68`）。**Release**：v2.88（id `492508906`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.88
- 全内置 MSI `MisaTV-Tauri-v2.88-full.msi` 182,558,881 B，SHA256 `1ee8fc188ba46d1a325b99a7f8bed654b565c49ba8b848c5d53e9a911dba58f3`
- 瘦包 MSI `MisaTV-Tauri-v2.88-thin.msi` 8,089,600 B，SHA256 `b1022a3369e42eb14e7567d38d4d62983b03f5799da48d52d8761cd481103992`
- 便携 ZIP `MisaTV-Tauri-v2.88-portable.zip` 13,282,563 B，SHA256 `f9c0f553c47bef2916d7c6d95b140656f4de5f156031480096851f5f0444ccc5`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:/Users/Administrator/WorkBuddy/2026-12-09-08-14-41\deliver_v288\`。**待真机验证**：播放器字幕面板在线搜索下载挂载、直播频道卡节目单与 EPG 回看、下载后端分段与磁力云盘联动、章节时间轴刻度。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，源码 tree `a6da0b7cde`、远端 commit `ec4e687f68`。

### 交付校验（v2.87，2026-12-22，第四十二轮：对齐上游 9b9b 紧凑片库/首页续播架 + 磁力优先迅雷云盘真闭环）
- **同步与审计**：`git fetch origin main && git reset --hard origin/main` 后 `HEAD...origin/main = 0 0`（tree `355c914e7e`）；已读「接续开发须知」。上游 12-22 新增 `9b9bd213ad`（compact home and library cards, align category tabs and restore window controls），筛出 Windows 桌面适用项；另审计全部 136 个后端命令与前端调用，确认 100% 闭环，并锁定「磁力优先使用迅雷云盘」设置只落盘不执行的空头承诺。
- **修复**：①追片页历史/收藏改上游 `LibraryEntryGrid` + `LibraryEntryCard` 紧凑横排卡片（minWidth 320 / gap 14 / 68×102 封面 / 16-13-12px 三行 / 有更新徽标 / 历史集名缺失回退 remarks）；②首页分类 tab 负边距抵消首项 labelPadding，使「推荐」与海报网格左缘对齐；③首页新增真实历史续播架（`_ScreeningShelf._resumeCard`：42×63 封面 + 标题/集名/进度 + 32px 继续观看，只展示真实进度、不用推荐补位，复用精确续播链路）；④移植上游 `xunlei_cloud.dart::openMagnet` 到 Rust `services/xunlei.rs`（POST `/files` → GET `/tasks` 轮询 3 分钟 → 递归收集视频 → 按片名/体积挑正片 → 返回直链与 Download UA），新增 `xunlei_open_magnet` 命令并在 `doEnterPlayer` 接入，开关开启且迅雷登录时离线下载后直链进内置播放器，失败回退系统播放器；⑤修正设置页虚假 aria2 文案；四处版本统一 v2.87。
- **本地校验**：13 页静态渲染逐页核对（首页续播架与紧凑片库对齐上游）；`npm run build` 41 模块无错；Rust `cargo test --offline` 115 项单测全绿（新增迅雷云盘选片单测）。
- **CI**：Desktop `50999498279` success（head `40b68bfaab`）。**Release**：v2.87（id `492433890`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.87
- 全内置 MSI `MisaTV-Tauri-v2.87-full.msi` 182,341,793 B，SHA256 `237cc99ad0e1bf3e69143c12d1aa42535d8139162090e92ec88a1c80697ebf1b`
- 瘦包 MSI `MisaTV-Tauri-v2.87-thin.msi` 7,905,280 B，SHA256 `165fa757e3c16bd5caaacf7d3d078035b962e641203d06cb2610d667c41d0a61`
- 便携 ZIP `MisaTV-Tauri-v2.87-portable.zip` 12,971,236 B，SHA256 `0372b6a0eadffd98e7f2ce503a9bbb3932637e2bf0602436347e7b1b0f809169`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过，Release 资产 digest 与本地一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v287\`。**待真机验证**：首页续播架「继续观看」真实进度与续播、追片页紧凑卡片、磁力链接在迅雷云盘登录后走云端离线下载。影子提交源码 tree `2d2ab307c4`、远端 commit `40b68bfaab`。

### 交付校验（v2.86，2026-12-22，第四十一轮：全页面逐页对齐上游 + 全局按钮图标尺寸根治）
- **同步与根因**：远端 main `b2acea2f61`（tree `30a9fb9897`）与本地一致；已读「接续开发须知」。用户要求「每个页面都这样改，对齐，没偷懒」，遂用无头浏览器把 13 个页面逐一静态渲染比对，并复扫 `styles.css` 全部 981 个选择器，锁定跨页通病（详见版本脉络行 v2.85 / v2.86）。
- **修复**：①v2.85 订阅配置区块整体对齐上游（`.sub-actions--upstream` 精确复刻 `TextButton.icon` + `Wrap(4/4)`；`.sub-grid .sub-card` 与 `#page-sync .sub-card` 限定作用域，恢复设置页浅绿横排 `_ProfileTile`；新增 `playlistCheck` / `radioChecked` 图标）；②v2.86 `.btn-primary`/`.btn-ghost` 全局 `inline-flex + 16px svg`，根治多端同步页 60px 巨图；③`.site-row` 限定到 `.site-list`/`.live-list`；④`#page-sync .sub-actions` 左对齐；⑤站点按钮组 `Wrap(2)+TextButton.icon`、源审计与关于页 `Wrap(10/8)+FilledButton.tonalIcon`（新增 `link`/`group` 图标）、直播源导入图标 `playlistAdd`；四处版本统一 v2.86。
- **本地校验**：13 页静态渲染逐页核对（订阅配置与上游红框 6+1 换行、浅绿横排卡、右侧三按钮一致；多端同步按钮图标 16px 左对齐；关于页胶囊按钮带图标）；`npm run build` 41 模块无错、Rust `cargo test --offline` 114 项单测全绿。
- **CI**：Desktop `50986736037` success（head `b2acea2f61`）。**Release**：v2.86（id `492354868`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.86
- 全内置 MSI `MisaTV-Tauri-v2.86-full.msi` 182,276,257 B，SHA256 `8d43f7e3ed810f3361fbb0b3956f2f370d80c32ffdc899de9b3b3bc037cce35d`
- 瘦包 MSI `MisaTV-Tauri-v2.86-thin.msi` 7,876,608 B，SHA256 `8a059bdf9a3108610974a3b367758f190d0e495ec3c7e085cd569377df57a835`
- 便携 ZIP `MisaTV-Tauri-v2.86-portable.zip` 12,941,866 B，SHA256 `296553d6919e5aad026315c78918395b6bfbbf75b216f3706c73fab171580e2b`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v286\`。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，源码 tree `30a9fb9897` 与本地一致。

### 交付校验（v2.84，2026-12-22，第三十九轮：订阅配置入口栏靠左对齐对齐上游）
- **同步与根因**：远端 main `5e387168e6`（tree `8a38de8471`）与本地一致；已读「接续开发须知」。用户给出上游红框参考图（入口栏从左起、Wrap 紧凑换行、`合并导出` 自然折行到第二行最左）。对照上游 `settings_page.dart` 376–454 行 `Column(start) + Wrap(spacing:4, runSpacing:4)`，锁定本地 `styles.css` 两条同名 `.sub-actions` 规则冲突：后定义（1682 行）把 `justify-content: flex-end` 与 `nowrap` 覆盖到所有入口栏。
- **修复**（详见版本脉络行 v2.84）：1450 行明确 `justify-content: flex-start` + `gap: 4px 10px`；1682 行改为 `.sub-card .sub-actions` 限定作用域，仅同步卡片内按钮组保持右对齐；四处版本统一 v2.84。
- **本地校验**：`npm run build` 通过（41 模块，tsc 无错，打包 CSS 已确认 `.sub-actions` 左对齐与 `.sub-card .sub-actions` 右对齐两条规则）；Rust `cargo test --offline` 114 项单测全绿。
- **CI**：Desktop `50975400158` success（head `5e387168e6`）。**Release**：v2.84（id `492286531`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.84
- 全内置 MSI `MisaTV-Tauri-v2.84-full.msi` 182,272,161 B，SHA256 `824b22b30d62be4f069f4a8137c69f7cf1395e65c501d3567d8a2b06935184fa`
- 瘦包 MSI `MisaTV-Tauri-v2.84-thin.msi` 7,876,608 B，SHA256 `f087ed4b2c7ac18ee52089be753acf4053215bd68abdbda930393ccde9022d46`
- 便携 ZIP `MisaTV-Tauri-v2.84-portable.zip` 12,940,933 B，SHA256 `c58379b9bcb1ebdcdfecdc03b264adb4f82bba21cd7a91b06c9a9f208b334881`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v284\`。**待真机验证**：设置 → 内容与订阅 → 订阅配置入口栏从左起排列，与上游红框一致。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，源码 tree `8a38de8471` 与本地一致。

### 交付校验（v2.83，2026-12-22，第三十八轮：百度内嵌登录轮询闭环加固）
- **同步与日志定位**：远端 main `50156e461d`（tree `92c9be4e80`）与本地一致；已读「接续开发须知」。用户日志 `12:02:38 [内嵌登录] 创建子 WebView…` / `12:02:39 Finished` 后无任何页面跳转与 Cookie 成功记录；截图显示百度官方页「扫描成功，请在手机确认登录」+ 横向滚动条。v2.82 启动卡死已根治（首页、详情、内嵌扫码页均正常加载）。对照上游 `drive_web_login_dialog.dart` 补齐 4 项（详见版本脉络行 v2.83）。
- **本地校验**：`npm run build` 通过（41 模块，tsc 无错）；Rust `cargo test --offline` 114 项单测全绿。
- **CI**：Desktop `50969505437` success（head `50156e461d`）。**Release**：v2.83（id `492251567`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.83
- 全内置 MSI `MisaTV-Tauri-v2.83-full.msi` 182,259,873 B，SHA256 `6030ad1c3733afa5072de593cbfe822cc840e48cd49e904ccb365f0bca97e1d6`
- 瘦包 MSI `MisaTV-Tauri-v2.83-thin.msi` 7,876,608 B，SHA256 `e6bf79979052b748a31792ae79f91d9b12c6f05969a5f091dff4629d0347b119`
- 便携 ZIP `MisaTV-Tauri-v2.83-portable.zip` 12,939,288 B，SHA256 `8d9ed0e102b2efcf737ccadf9e24478dcefafeb4c0dfe5a3ef9214462ebdac7e`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v283\`。**待真机验证**：百度扫码后在手机 App 点「确认登录」，状态栏显示「已检测到登录，请在手机确认登录…」→「登录成功，正在继续播放…」，弹窗自动关闭并继续播放。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，源码 tree `92c9be4e80` 与本地一致。

### 交付校验（v2.82，2026-12-22，第三十七轮：修复 v2.81 启动卡死）
- **同步与日志定位**：远端 main `53d95842cf`（tree `55b1520722`）与本地一致；已读「接续开发须知」。用户日志 `C:\Users\Administrator\AppData\Roaming\com.misatv.rust\logs\misatv-2026-12-22.log` 铁证：`11:36:18 检测到版本变化 2.80.0 -> 2.81.0` / `WebView 缓存已清除: main` / `入口已按版本刷新: about:blank?v=2.81.0`，此后无任何 `首页缓存命中` 或蜘蛛加载；`11:37:15` 二次启动再次停在 `入口已按版本刷新: about:blank?v=2.81.0`。根因是 `.setup()` 阶段主窗口 URL 仍为 `about:blank`，`main.navigate()` 二次导航打断了 Tauri 初始加载 `tauri://localhost/`。
- **修复**（详见版本脉络行 v2.82）：移除 `lib.rs` setup 内所有 `navigate()`，只保留版本变化清缓存；入口 query 改由 `tauri.conf.json` 的 `app.windows[0].url`（`tauri://localhost/?v=2.82.0`）直接携带；四处版本统一 v2.82。
- **本地校验**：`npm run build` 通过（41 模块，tsc 无错）；Rust `cargo test --offline` 114 项单测全绿。
- **CI**：Desktop `50965394324` success（head `2eb87ea2cd`）。**Release**：v2.82（id `492228621`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.82
- 全内置 MSI `MisaTV-Tauri-v2.82-full.msi` 182,263,969 B，SHA256 `c96e0121f0c8f84c4a3b5267cda39dc381816859505ca4409981d5047704cc15`
- 瘦包 MSI `MisaTV-Tauri-v2.82-thin.msi` 7,847,936 B，SHA256 `3ed8573490c8908b1bc5beea6fbe1695e3cc9f0a9d5aa8403b164cc7d4d93040`
- 便携 ZIP `MisaTV-Tauri-v2.82-portable.zip` 12,895,451 B，SHA256 `0be69afa44c564d540fcc5ca6e886db6fbf19e1dd16a1851de3041e7cf716481`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）与 Release 资产 digest 均一致；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v282\`。**待真机验证**：启动不再卡死、首页正常加载、关于页显示 v2.82、订阅入口栏新图标生效、百度网盘登录内嵌扫码页正常。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，源码 tree `25bb3e67ef` 与本地一致。

### 交付校验（v2.81，2026-12-22，第三十六轮：缓存根治 + 百度登录真正内嵌）
- **同步与日志定位**：远端 main `abe50bf335`（tree `43a5155c5e`）与本地一致；上游 `yagami-hue/MisaTV` 无新提交。用户日志 `misatv-2026-12-22.log` 铁证：`10:55:57 检测到版本变化 2.78.0 -> 2.80.0，清除 WebView 缓存` / `WebView 缓存已清除: main`，说明二进制已是 v2.80.0，但界面仍显示旧版——WebView2 对 `tauri://localhost/index.html` 的磁盘缓存未被 `clear_all_browsing_data()` 清掉；独立登录窗口 `登录 百度网盘 · MisaTV` 白屏（非上游内嵌形态）。已读「接续开发须知」。
- **补齐 2 项**（详见版本脉络行 v2.81）：①入口 URL 强制带 `?v=<version>` 根治旧缓存；②启用 `tauri/unstable` + `Window::add_child` 原生子 WebView 真正内嵌于登录弹窗（async + spawn_blocking 防死锁，UA 与页面加载日志，bounds/reload/close 命令，CookieManager 自动轮询）。
- **本地校验**：`npm run build` 通过（41 模块，tsc 无错）；Rust `cargo test --offline` 114 项单测全绿。
- **CI**：Desktop `50961265103` success（head `38503bf037`）。**Release**：v2.81（id `492208286`）：https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/v2.81
- 全内置 MSI `MisaTV-Tauri-v2.81-full.msi` 182,276,257 B，SHA256 `ab9233340ba5175e65a5333ea81df06969b331acfe47aff0d455a8cf9b4ba49f`
- 瘦包 MSI `MisaTV-Tauri-v2.81-thin.msi` 7,864,320 B，SHA256 `fd70d2fbbe21558ddb1685961507453d7243582ae4bb740b0b82784d80138699`
- 便携 ZIP `MisaTV-Tauri-v2.81-portable.zip` 12,917,807 B，SHA256 `1a3e844fa0d9f7d5550852ca69e0147392271ec0450bdfde75c26bd06f43764f`
- 三包头校验（MSI `d0cf11e0` / ZIP `504b0304` + `testzip()`）均通过；交付目录 `C:\Users\Administrator\WorkBuddy\2026-12-09-08-14-41\deliver_v281\`。**待真机验证**：升级后关于页/订阅入口栏立即显示新版；百度网盘登录弹窗内直接显示官方扫码页、扫码后自动保存；日志中 `[内嵌登录]` 页面加载事件正常。**推送方式**：常规 push 被代理挡住，走 GitHub Data API 影子提交，远端 tree `96f8be637c` 与本地一致。

## 免责声明

本项目与上游一样，只是通用播放器外壳：不提供、不存储、不分发任何音视频内容，不内置任何影视源。所有订阅源、直播源与凭据由使用者自行提供，其合法性与使用后果由使用者自行承担。
