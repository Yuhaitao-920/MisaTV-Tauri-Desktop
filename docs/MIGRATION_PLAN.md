# 从 Dart/Flutter 到 Rust/Tauri 的迁移计划

上游 MisaTV 的 `lib/` 目录按职责分层。本文件把它逐块映射到本仓库的目标模块，并按依赖顺序给出阶段划分。

## 总原则

1. **先立骨架，再搬行为**：每个阶段都要能编译、能在 CI 出 APK。
2. **数据键兼容**：上游 `shared_preferences` 的键名原样保留在 Rust 存储层，便于导入旧备份。
3. **UI 以截图与 `app_theme.dart` 为准**：颜色、圆角、字号、间距先从主题文件抽取成 CSS 变量，再逐页对齐。
4. **播放器独立成插件**：libmpv 通过 Tauri Android 插件暴露，Rust 侧只发命令，不直接持有 JNI 对象。
5. **GPL-3.0 传染性**：迁移的代码保持 GPL-3.0，并标注上游来源。

## 模块映射

| 上游 Dart 模块 | 目标 Rust / 前端模块 | 说明 |
| --- | --- | --- |
| `lib/core/theme/app_theme.dart` | `src/styles.css` + `src/theme.ts` | 颜色、圆角、字体、组件主题变量 |
| `lib/core/net/*` | `src-tauri/src/net/` | reqwest + DoH + 本机中继桥 |
| `lib/core/logging/*` | `src-tauri/src/logging.rs` | 文件日志，对齐上游日志格式 |
| `lib/models/*` | `src-tauri/src/models.rs` | serde 结构体：影片、线路、直播、配置 |
| `lib/state/app_state.dart` | `src-tauri/src/state.rs` + `src/store.ts` | 单一 AppState + 前端增量同步 |
| `lib/services/config*` | `src-tauri/src/services/config.rs` | 订阅 JSON 解析、字段编辑、墓碑 |
| `lib/services/cms*` | `src-tauri/src/services/cms.rs` | XML/JSON CMS，type 0/1/4 |
| `lib/services/search*` | `src-tauri/src/services/search.rs` | 多源并发聚合、去重 |
| `lib/services/play*` | `src-tauri/src/services/play.rs` | 播放解析、线路选择、进度记忆 |
| `lib/services/js/py/jar/node*` | `src-tauri/src/services/spider/` | 各类蜘蛛运行时，最重的部分 |
| `lib/services/relay*` | `src-tauri/src/services/relay.rs` | `127.0.0.1:9978` 本机中继 |
| `lib/services/netdisk*` | `src-tauri/src/services/netdisk.rs` | 网盘扫码登录与取流 |
| `lib/services/danmaku*` | `src-tauri/src/services/danmaku.rs` | 弹幕接口与渲染数据 |
| `lib/services/live*` | `src-tauri/src/services/live.rs` | 直播订阅、分组、EPG |
| `lib/services/bt*` | `src-tauri/src/services/bt.rs` | BT Range 取流 |
| `lib/services/sync*` | `src-tauri/src/services/sync.rs` | Syncplay 一起看 |
| `lib/ui/shell/app_shell.dart` | `src/main.ts` + `src/components/nav.ts` | 六 Tab 壳层、EULA 对话框 |
| `lib/ui/pages/home_page.dart` | `src/pages/home.ts` | 站点选择、分类、海报流 |
| `lib/ui/pages/search_page.dart` | `src/pages/search.ts` | 聚合搜索 |
| `lib/ui/pages/detail_page.dart` | `src/pages/detail.ts` | 详情、选集、演职员 |
| `lib/ui/pages/player_page.dart` | `src/pages/player.ts` + mpv 插件 | 播放器与悬浮控制层 |
| `lib/ui/pages/live_page.dart` | `src/pages/live.ts` | 直播列表 |
| `lib/ui/pages/history_page.dart` / `favorites_page.dart` | `src/pages/library.ts` | 追片页两个分页 |
| `lib/ui/pages/features_page.dart` | `src/pages/features.ts` | 过滤 / 一起看 / 流转 |
| `lib/ui/pages/settings_page.dart` | `src/pages/settings.ts` | 分组折叠设置 |
| `lib/ui/pages/video_downloads_page.dart` | `src/pages/downloads.ts` | 下载管理 |

## 阶段划分

### 阶段 0：工程基座

- [x] Tauri 2 工程骨架
- [x] 主题变量与六 Tab 壳层
- [x] GitHub Actions APK 构建
- [x] Android libmpv 插件骨架（命令与 Surface 挂载已写，待真机验证）

### 阶段 1：播放闭环 ✅

- [x] libmpv SurfaceView 挂载、loadfile、play/pause/seek/rate 命令
- [x] 播放器悬浮控制层与可拖拽进度条
- [x] 线路与选集数据结构（从 `vod_play_url` 解析）
- [x] 全屏、手势（左右快进/上下音量）、音轨/字幕/画面比例
- [x] 进度上报、进度记忆 / 自动连播、截图、弹幕层

### 阶段 2：站点与浏览 ✅

- [x] 订阅导入（URL / 粘贴 TVBox JSON；兼容 `urls` 精简订阅与 `sites` 完整配置，
      一并导入 `lives` 直播源与 `spider` 加固壳地址，站点类型/ext/indexs 保留）
- [x] `csp_*Guard` 蜘蛛站点识别（导入成功但播放需使用者自备加固壳 JAR + JRE）
- [x] CMS type 1/4 JSON 与 type 0 XML 列表/搜索
- [x] 首页分类、分页
- [x] 详情页从站点数据渲染、选集解析
- [x] 多源并发搜索与去重
- [x] GBK 容错解码

### 阶段 3：本地数据 ✅

- [x] 收藏 / 观看历史（Rust 持久化）
- [x] 深浅色主题切换
- [x] 搜索历史（记录/清空）
- [x] 备份导出导入（完整 JSON）
- [x] 设置页全部项接入持久化

### 阶段 3.5：本机中继 ✅

- [x] `127.0.0.1:9978` UA / Referer / Cookie 注入
- [x] m3u8 分片与密钥递归改写
- [x] 去广告（AD 段/DISCONTINUITY 过滤）

### 阶段 4：播放增强 ✅

- [x] 弹幕层、外挂字幕（`sub-add`）
- [x] 音轨/字幕轨选择与切换、画面比例、截图

### 阶段 5：网盘 / WebDAV / BT ✅

- [x] 网盘扫码登录（对齐上游 8 家服务商：阿里云盘/夸克/UC/百度/115/B站/迅雷/光鸭）
- [x] 阿里云盘应用内真扫码（passport generate/query + token 交换，自动生成可用凭据）
- [x] 其余网盘浏览器登录后导入 Cookie，凭据本地持久化
- [x] 夸克/UC 分享免转存取链（token → detail → download，只取直链不转存）
- [x] 真二维码生成（qrcode crate 输出可扫描 SVG，替换占位图案）
- [x] WebDAV PROPFIND 浏览
- [x] BT magnet 解析与 Range 探测
- [x] 相关设置与凭据持久化

### 阶段 6：蜘蛛运行时 / Syncplay / EPG ✅

- [x] JS / Python / Node / JAR 运行时探测与调度框架
- [x] 加固壳 shell-real JAR 加载契约（路径/入口/命令行协议）
- [x] Syncplay 房间模型（创建/加入/播放同步/进度推算）
- [x] XMLTV EPG 解析与频道过滤

## 完成度说明

六个阶段的功能入口与数据流均已实现，每阶段均有 CI 产出的 APK。**需要真机验证或使用者自备资源**的部分：

- libmpv 真机播放（Surface 挂载、VO、硬解）需在设备实测。
- 蜘蛛脚本引擎（Python/Node/JRE）、加固壳 JAR、弹幕服务由使用者自行部署，本项目不内置。
- 阿里云盘扫码凭据由官方接口自动获取；夸克/UC/百度/115/B站/迅雷/光鸭需使用者在浏览器登录后导入 Cookie（本项目不内置任何账号）。网盘直链能否播放取决于分享有效性与 Cookie 状态。WebDAV 地址与凭据由使用者提供。
- GBK 完整转码在前端按需补做；当前为容错降级。

## 已知不可直接搬的部分

- Flutter 桌面窗口细节（标题栏、托盘、老板键）不属于 Android 目标。
- `assets/jvm/shell-real/*.jar` 与 `assets/aria2/aria2c.exe` 上游不入库，本项目同样不包含。
- 上游图标是同人作品且不随 GPL 授权，本项目不使用。
