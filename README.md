# MisaTV Tauri Desktop

用 **Rust + Tauri 2 + 内置 mpv** 对 [yagami-hue/MisaTV](https://github.com/yagami-hue/MisaTV) 做的 Windows 桌面端复刻。界面结构、页面清单与交互以上游为准；**不内置任何影视源、解析接口或直播源**。

> 本项目由 `Yuhaitao-920/MisaTV-Rust`（Tauri 2 全功能版）的跨平台前后端移植而来：13 个前端页面模块 + 25 个 Rust 服务原样复用，把 Android 专用的 libmpv AAR 插件替换为**桌面内置 mpv.exe + JSON IPC**，并新增 Windows 桌面构建。

## 页面（对齐上游）

六个主 Tab（底部玻璃导航栏）：

| Tab | 页面 |
| --- | --- |
| 首页 | 站点切换、今日精选、分类、海报网格、分页、筛选 |
| 搜索 | 关键词搜索、热词、跨站点/单站点聚合搜索 |
| 直播 | 频道分组、频道列表、直播播放、EPG |
| 追片 | 历史、收藏、搜索历史 |
| 功能 | 内容过滤、网盘登录、媒体库、同步、下载、蜘蛛调试、弹幕 |
| 设置 | 订阅导入、站点管理、播放器、外观、沉浸模式、日志、关于 |

二级及以下页面：详情（选集/演职员/相关推荐/收藏）、播放（悬浮控制条/倍速/画面比例/音轨/字幕/弹幕/投屏/下载/一起看/跳过片头）、直播播放、媒体库（Emby/Jellyfin 与本地扫描）、下载管理、视频下载、多端同步（含 Syncplay 房间）、DAV 浏览、订阅导入、内容过滤、运行日志、关于、网盘扫码登录、播放设置、外观设置、站点管理、文件夹浏览、分享推送、配置管理、网页嗅探、蜘蛛调试。

沉浸观影模式（TV 大屏布局）：左侧焦点导航栏 + 首页/搜索/直播/追片，方向键焦点切换、Hero 大图、横向货架、焦点放大。

## 功能

- **播放**：内置 mpv v0.42.0（随包释放），JSON IPC 控制——播放/暂停、±10 秒跳转、拖动进度、音量、倍速、画面比例、音轨/字幕切换、外挂字幕、在线弹幕、截图、进度记忆与自动连播、跳过片头片尾。
- **站点**：订阅导入（URL / 粘贴 TVBox JSON，兼容 `urls` 精简与 `sites` 完整配置，含直播源与 spider），CMS type 0/1/4，聚合并发搜索与去重，GBK 容错。
- **直播**：直播订阅导入、分组与频道、EPG（XMLTV）。
- **网盘**：多家服务商扫码/Cookie 登录，免转存取链；WebDAV；BT 磁力 Range 取流。
- **其它**：本机中继（UA/Referer/Cookie、m3u8 改写、去广告）、封面图床代理、Syncplay 一起看、本地/备份数据导入导出、按天运行日志。

> 加固壳 JAR / 外部 JS / Python / Node 蜘蛛引擎需使用者自备运行时，桌面端保留调度契约，详见 [迁移计划](docs/MIGRATION_PLAN.md)。

## 技术要点

| 层 | 方案 |
| --- | --- |
| 后端 | Rust 2021 / Tauri 2 |
| 前端 | TypeScript + Vite（无重型 UI 框架，贴近上游自绘组件） |
| 播放 | 内置 mpv.exe + JSON IPC（`\\.\pipe\` 命名管道） |
| 本地存储 | Rust 侧 `serde_json` 文件存储（对齐上游 `shared_preferences` 键名） |
| 构建 | GitHub Actions 云端出 Windows 桌面包（portable ZIP / MSI） |

视觉基准取自上游 `lib/core/theme/app_theme.dart`：深色背景 `#0F130D`、卡片 `#1A2118`、圆角 22/26/28、浅绿主题种子色、MiSans 字体。

## 构建

GitHub Actions：`Build MisaTV Desktop (Tauri 2 / Windows)`。改 `src/**`、`src-tauri/**`、`index.html`、`package*.json`、workflow 自动触发，也可手动 `workflow_dispatch`。

- runner：windows-2022（完整 MSVC 工具链）
- 步骤：Node 22 + Rust stable(msvc) → 下载内置 mpv（校验 123,703,808 字节）→ `npm ci` → `npx tauri build` → 打包上传
- 产物：`misatv-tauri-desktop-portable`（ZIP）、`misatv-tauri-desktop-msi`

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

## 免责声明

本项目与上游一样，只是通用播放器外壳：不提供、不存储、不分发任何音视频内容，不内置任何影视源。所有订阅源、直播源与凭据由使用者自行提供，其合法性与使用后果由使用者自行承担。
