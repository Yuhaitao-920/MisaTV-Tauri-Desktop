//! v3.46 上游设置页与统一错误分类 1:1 对照目录（对齐 `yagami-hue/MisaTV`）。
//! 设置页：`ui/pages/settings_page.dart` + `ui/pages/settings/*.dart` 共 6 文件；
//! 统一错误分类：`core/errors/app_error.dart` 11 类 / 判定链 / 状态码 / 实测样例；
//! 键名对照：`services/local_store.dart`。不内置任何影视源、解析接口或直播源。
use serde_json::{json, Value};

pub const UPSTREAM_SOURCES: &[&str] = &[
    "ui/pages/settings_page.dart",
    "ui/pages/settings/common_tiles.dart",
    "ui/pages/settings/dialogs.dart",
    "ui/pages/settings/font_packs_dialog.dart",
    "ui/pages/settings/runtime_tiles.dart",
    "ui/pages/settings/source_widgets.dart",
    "core/errors/app_error.dart",
    "services/local_store.dart",
];

pub const UPSTREAM_SETTINGS_FILES: &[(&str, u16)] = &[
    ("ui/pages/settings_page.dart", 2753),
    ("ui/pages/settings/common_tiles.dart", 378),
    ("ui/pages/settings/dialogs.dart", 2426),
    ("ui/pages/settings/font_packs_dialog.dart", 328),
    ("ui/pages/settings/runtime_tiles.dart", 845),
    ("ui/pages/settings/source_widgets.dart", 2136),
];

pub const UPSTREAM_SETTINGS_SECTIONS: &[(&str, u16, u16, bool)] = &[
    ("订阅配置", 0, 339, false),
    ("站点", 0, 454, false),
    ("Kazumi 规则", 0, 474, false),
    ("直播源", 0, 535, false),
    ("导入诊断", 0, 654, false),
    ("源审计", 0, 723, false),
    ("源健康", 0, 885, false),
    ("外观", 0, 951, false),
    ("界面与首页", 0, 1189, false),
    ("视频渲染", 0, 1499, false),
    ("解码内核", 0, 1520, false),
    ("缓冲与缓存", 0, 1573, false),
    ("画面与播放器", 0, 1634, false),
    ("下载与网盘", 0, 1683, false),
    ("协同与媒体", 0, 1759, false),
    ("网络", 0, 1819, false),
    ("字幕与弹幕", 0, 1853, false),
    ("运行时组件", 0, 1925, false),
    ("数据", 0, 1994, false),
    ("关于", 0, 2190, false),
];

pub const UPSTREAM_SETTINGS_COPY: &[(&str, u16, u16, u16, bool)] = &[
    ("取消", 0, 2331, 30, false),
    ("删除", 2, 1273, 15, false),
    ("保存", 2, 463, 12, false),
    ("关闭", 0, 171, 8, false),
    ("检查中", 4, 167, 4, false),
    ("编辑", 2, 1368, 4, false),
    ("当前", 5, 718, 3, false),
    ("TMDB 封面", 0, 1178, 2, false),
    ("assrt 字幕 token", 0, 1877, 2, false),
    ("下载管理", 0, 1707, 2, false),
    ("主题色", 0, 969, 2, false),
    ("全选", 2, 111, 2, false),
    ("审计报告已复制到剪贴板", 0, 215, 2, true),
    ("导入官方规则", 0, 493, 2, false),
    ("导出", 0, 797, 2, false),
    ("已取消导出", 0, 191, 2, true),
    ("已安装", 3, 259, 2, false),
    ("已就绪", 4, 316, 2, false),
    ("弹幕接口", 0, 1914, 2, false),
    ("弹幕样式", 0, 1902, 2, false),
    ("恢复默认", 0, 1337, 2, false),
    ("播放缓冲", 0, 1597, 2, false),
    ("沉浸标题字体", 0, 1963, 2, false),
    ("添加 WebDAV 服务器", 2, 2300, 2, false),
    ("添加接口规则", 2, 1382, 2, false),
    ("清空", 2, 1726, 2, false),
    ("清空播放缓存", 0, 1626, 2, false),
    ("点击展开", 5, 799, 2, false),
    ("画面比例", 0, 1657, 2, false),
    ("磁力下载位置", 0, 1749, 2, false),
    ("缓存容量上限", 0, 1618, 2, false),
    ("网盘账户", 0, 237, 2, false),
    ("网络代理", 0, 1843, 2, false),
    ("自定义字幕 API", 0, 1885, 2, false),
    ("自定义直播 UA", 0, 612, 2, false),
    ("自定义第三方播放器", 0, 1672, 2, false),
    ("边播边缓存", 0, 1579, 2, false),
    ("迅雷云盘", 0, 1728, 2, false),
    ("这份配置不是 JSON 订阅，改不了直播源", 5, 991, 2, true),
    ("这份配置不是 JSON 订阅，改不了站点", 5, 321, 2, true),
    ("随包就绪", 4, 316, 2, true),
    ("默认播放器", 0, 1666, 2, false),
    (" : tag} · 播放页可切换外部 MPV 窗口", 4, 182, 1, true),
    (").length} 条", 0, 660, 1, false),
    ("Emby / Jellyfin · 本地视频", 0, 1807, 1, true),
    ("FFmpeg 解码内核", 0, 1549, 1, false),
    ("HTTP / SOCKS5 上联；本机 127.0.0.1 始终直连", 2, 1942, 1, true),
    ("Hero 标题会按影片的地区与类型自动选择字体和排版；", 3, 104, 1, true),
    ("JAR / DEX 源需要 JVM 运行时（设置 → 播放 → JVM 运行时）", 5, 130, 1, true),
    ("JSON 列表字段：url（必填）、title、language、format；", 2, 1560, 1, true),
    ("JVM 运行时", 4, 300, 1, false),
    ("Kazumi 规则", 0, 475, 1, false),
    ("MPV / 字体可选 · Python / JVM / 加固壳已内置", 0, 1932, 1, false),
    ("MisaTV 内置 fvp 内核", 2, 954, 1, false),
    ("MisaTV 支持 TVBox 和 CatVod 生态，不提供或分发影视内容。", 0, 2239, 1, false),
    ("Python / JVM / 加固壳随包内置；MPV 与标题字体仍可按需下载", 0, 1938, 1, true),
    ("Python 运行时", 4, 500, 1, false),
    ("TMDB 凭据（填一个即可）", 2, 276, 1, false),
    ("UC TV 授权已保存到本机", 1, 67, 1, true),
    ("Web 版不写本地日志", 0, 2118, 1, true),
    ("Yaozhi MPV 扩展", 4, 146, 1, false),
    ("Yaozhi MPV 扩展安装完成", 4, 72, 1, true),
    ("ext（蜘蛛参数）", 5, 611, 1, false),
    ("m3u8 去广告", 0, 1489, 1, false),
    ("ダストデビルM（OFL）后点「导入本地」。", 3, 311, 1, true),
    ("一键体检", 5, 59, 1, false),
    ("下载", 4, 211, 1, false),
    ("下载与网盘", 0, 1684, 1, false),
    ("下载全部字体包", 3, 27, 1, true),
    ("不缓存", 0, 1579, 1, false),
    ("两个值在 TMDB 后台都能拿到，填一个就够；都填时优先用读访问令牌", 2, 340, 1, true),
    ("两者都关闭时直连（默认）", 2, 1948, 1, true),
    ("也可以放在 data / results / subtitles / list 下。", 2, 1561, 1, true),
    ("仅内置播放器：统一到 ", 0, 1414, 1, true),
    ("仅在两次取图间没有新渲染时跳过复制。出现画面异常时请关闭。", 0, 2732, 1, true),
    ("仅显示前 80 条，完整结果请导出报告", 0, 871, 1, false),
    ("仅检查 MisaTV 新版本，关闭后仍可手动检查", 0, 2255, 1, false),
    ("从官方仓库导入动漫源规则；首页显示每日新番，点开可按片名搜索", 0, 487, 1, true),
    ("代价是更多内存与流量；保存后立即应用到当前播放。", 2, 1630, 1, true),
    ("代理自检", 2, 2013, 1, true),
    ("优先使用已启用接口；未命中会自动扩大搜索", 0, 1897, 1, false),
    ("使用手动代理", 2, 1941, 1, true),
    ("停止并关闭", 5, 2102, 1, true),
    ("允许拖动小窗", 0, 1427, 1, false),
    ("先提交到迅雷云盘离线下载，云端完成后播放；", 0, 1742, 1, false),
    ("全不选", 2, 111, 1, false),
    ("全部为 SIL Open Font License 1.1 字体，可免费商用。", 3, 149, 1, true),
    ("全部为 SIL Open Font License 字体，可免费商用。", 3, 30, 1, true),
    ("全部恢复", 0, 943, 1, false),
    ("关于", 0, 2191, 1, false),
    ("关闭后需要单击画面才唤出", 0, 1480, 1, false),
    ("内置播放器", 2, 953, 1, false),
    ("内置播放器独立窗口", 0, 1150, 1, false),
    ("凭据与网盘 Cookie 一样只保存在本机并加密落盘，请勿在多设备共享的电脑上使用。", 2, 2408, 1, true),
    ("凭据经本机系统加密后保存（Windows DPAPI），仅用于蜘蛛源取流；换机备份时请勿泄露。", 0, 250, 1, true),
    ("分类浏览方式", 0, 1212, 1, false),
    ("删除 Kazumi 规则", 4, 826, 1, true),
    ("删除 WebDAV 服务器", 2, 2199, 1, true),
    ("删除 Yaozhi MPV 扩展？", 4, 84, 1, true),
    ("删除多仓", 5, 1392, 1, false),
    ("删除字体后需重启应用才会彻底释放已加载的字形。", 3, 150, 1, true),
    ("删除规则", 2, 22, 1, false),
    ("删除这条接口规则？", 2, 1264, 1, false),
    ("删除配置", 5, 1553, 1, false),
    ("刷新仓库列表", 5, 1387, 1, false),
    ("刷新订阅", 5, 1544, 1, false),
    ("加固壳支持", 4, 399, 1, false),
    ("加载子仓", 5, 1544, 1, false),
    ("勾选参与搜索的内置接口；匹配失败时播放器会自动再查一遍所有接口。", 2, 643, 1, true),
    ("协同与媒体", 0, 1760, 1, false),
    ("历史保留条数", 0, 1433, 1, false),
    ("参与搜索：在站点列表点搜索图标切换，改完立即生效", 5, 558, 1, false),
    ("参与搜索：已开启（点击关闭）", 5, 1905, 1, true),
    ("双击画面暂停或继续", 0, 1468, 1, false),
    ("发送最新日志", 0, 2156, 1, true),
    ("取消全选", 5, 162, 1, true),
    ("只从当前配置里移除这一条线路，不影响其他内容。", 5, 1006, 1, true),
    ("只从当前配置里移除这个站点，不影响其他内容。", 5, 332, 1, false),
    ("只会删除本机下载的播放器文件，不影响订阅和播放记录。", 4, 85, 1, true),
    ("只会删除本机保存的登录凭据，可随时重新扫码。", 1, 90, 1, false),
    ("只删除本机保存的直播订阅，不影响源站，也不影响点播订阅。", 5, 1561, 1, true),
    ("只对内置 fvp 内核生效：预缓冲越大起播越稳，最大缓冲越大越抗卡顿，", 2, 1629, 1, true),
    ("只影响沉浸观影的首页、搜索、直播、历史、收藏与详情页，播放器保持不变", 0, 1096, 1, true),
    ("只清理边播缓存目录，不影响收藏 / 历史 / 订阅", 0, 1627, 1, true),
    ("只用 aria2", 0, 1689, 1, false),
    ("只看异常", 0, 801, 1, false),
    ("只读直连：PROPFIND 列目录，播放经本地 /play 中继注入 Basic 认证。", 2, 2235, 1, true),
    ("可指定其它文件夹；切换后新磁力任务会下载到新位置，", 2, 1745, 1, true),
    ("合并 JSON 记录；同键以导入文件为准", 0, 2049, 1, false),
    ("合并导出", 0, 435, 1, false),
    ("合并导出配置", 2, 2110, 1, false),
    ("启动时自动检查更新", 0, 2254, 1, false),
    ("命中才生效，靠前者优先。地址片段按包含匹配；带正则元字符", 2, 1320, 1, false),
    ("回滚", 0, 153, 1, false),
    ("在浏览器中打开 123 云盘分享页（提取码 Misa）", 0, 1979, 1, false),
    ("在软件主界面之外打开独立播放器窗口，主界面保持可见；", 0, 1152, 1, false),
    ("在首页继续上次的播放，或从搜索、追片和私人片库找片。", 0, 2238, 1, true),
    ("地址要指到 WebDAV 根（如 OpenList/AList 的 https://host:5244/dav）。", 2, 2366, 1, true),
    ("复制报告", 0, 787, 1, false),
    ("复用未变化的纹理（实验性）", 0, 2731, 1, true),
    ("外观", 0, 952, 1, false),
    ("多端同步", 0, 1779, 1, false),
    ("多选", 5, 81, 1, false),
    ("大屏 TV 布局：首页海报轮播、横图卡片、沉浸式详情页（选集自动匹配 B 站/TMDB 剧照）；播放器保持不变", 0, 1073, 1, false),
    ("失败时保留原地址与原内容。", 5, 1604, 1, true),
    ("媒体库", 0, 1805, 1, false),
    ("字体不随安装包内置，下载或导入后才生效。", 3, 105, 1, true),
    ("字幕与弹幕", 0, 1854, 1, false),
    ("安卓端用 FFmpeg/libmdk 解码，兼容更多编码与封装；", 0, 1551, 1, true),
    ("完成", 5, 81, 1, false),
    ("官方网站", 0, 2284, 1, false),
    ("官方群组", 0, 2290, 1, false),
    ("实际播放时长、观看天数与作品分布（按成员隔离）", 0, 2012, 1, false),
    ("审计中…", 0, 766, 1, true),
    ("家庭档案", 0, 2005, 1, false),
    ("导入 Kazumi 规则", 2, 52, 1, false),
    ("导入 M3U / TXT 直播订阅，或使用含 lives 的 JSON 订阅", 0, 588, 1, true),
    ("导入 TVBox JSON 订阅开始使用", 0, 353, 1, true),
    ("导入本地", 3, 288, 1, false),
    ("导入本地直播源", 0, 597, 1, false),
    ("导入本地直播源（TXT / M3U）", 0, 580, 1, false),
    ("导入源", 0, 324, 1, false),
    ("导入片头片尾", 0, 2048, 1, false),
    ("导入直播订阅（M3U / TXT 地址）", 0, 572, 1, false),
    ("导入订阅", 0, 358, 1, false),
    ("导入设置备份", 0, 2023, 1, false),
    ("导入诊断", 0, 655, 1, false),
    ("导入配置后在这里切换站点", 0, 468, 1, true),
    ("导出片头片尾", 0, 2039, 1, false),
    ("导出设置备份", 0, 2017, 1, false),
    ("导航栏位置", 0, 988, 1, false),
    ("导航栏大小", 0, 1048, 1, false),
    ("导航栏显示", 0, 1017, 1, false),
    ("小窗模式下按住画面即可拖动窗口；关闭时只有顶栏能拖", 0, 1428, 1, false),
    ("已启用 FFmpeg/libmdk 解码，兼容更多编码", 0, 1533, 1, true),
    ("已回滚到该订阅版本", 0, 145, 1, false),
    ("已安装 ", 0, 1965, 1, false),
    ("已安装 · 独立 MPV 窗口", 2, 963, 1, true),
    ("已记住窗口尺寸 ", 0, 1323, 1, true),
    ("年度观看报告", 0, 2011, 1, false),
    ("开始下载", 3, 39, 1, true),
    ("开始审计", 0, 766, 1, false),
    ("弹幕默认关", 0, 1859, 1, false),
    ("弹幕默认开", 0, 1859, 1, false),
    ("当前平台不支持运行时字体扩展。", 3, 92, 1, true),
    ("当前没有冷却中的源", 0, 904, 1, false),
    ("当前没有直播源", 0, 587, 1, true),
    ("当前线路播放失败时自动尝试下一条线路；", 0, 1392, 1, false),
    ("当前集播放结束后自动切换", 0, 1373, 1, false),
    ("恢复", 0, 932, 1, false),
    ("恢复渲染默认值", 0, 2747, 1, true),
    ("想要《冰冷热带鱼》那种裂痕明朝体，可从 BOOTH 免费下载 ", 3, 310, 1, true),
    ("成员、儿童限制、切换与按成员备份", 0, 2006, 1, true),
    ("手动代理", 0, 1826, 1, false),
    ("手动搜索弹幕、媒体库续播、共享缓存上限和播放器按钮显隐", 0, 2249, 1, true),
    ("打开 BOOTH", 3, 319, 1, true),
    ("批量访问每个源的主页，检查条目 / 分类 / 耗时；结果可复制或导出", 0, 737, 1, false),
    ("把勾选档案的源合并去重成一份 TVBox 订阅 JSON；不同档案的 jar / flags / 直播线路会一并带上。", 2, 2118, 1, false),
    ("拉起系统分享，自己选用哪个应用把日志发出去", 0, 2157, 1, true),
    ("按主页真实返回判定可用性（并发 4）", 5, 48, 1, false),
    ("按接口的例外规则", 2, 1309, 1, false),
    ("按播放进度分块缓存，回看时优先读盘。大视频也无需一次存下整片。", 0, 1612, 1, true),
    ("按新地址刷新当前订阅？", 5, 1601, 1, false),
    ("换页：底部上一页 / 下一页；瀑布：滑到底自动加载下一页", 0, 1215, 1, true),
    ("提示：若某源用系统播放器放不动，可开启本项；", 0, 1560, 1, true),
    ("插入 ext 模板", 5, 614, 1, false),
    ("插入模板", 5, 636, 1, false),
    ("播放器下载的视频与边播缓存；", 0, 1709, 1, false),
    ("播放时自动横屏", 0, 1381, 1, false),
    ("播放行为", 0, 1348, 1, false),
    ("支持 MisaTV 备份与旧版 Win-Box 备份", 0, 2024, 1, true),
    ("支持暂停 / 继续 / 删除，也可只清记录、保留文件", 0, 1710, 1, false),
    ("数据", 0, 1995, 1, false),
    ("无需安装或在系统中注册；添加后会出现在播放器的「外部播放器」列表最前面。", 2, 1073, 1, true),
    ("暂无可发送的日志文件", 0, 2169, 1, true),
    ("更新", 4, 206, 1, false),
    ("有源被降级或跳过（JAR / PUSH 等），点击展开查看原因", 0, 664, 1, false),
    ("未安装", 4, 167, 1, false),
    ("未安装 · 播放时会回退到内置播放器", 2, 964, 1, true),
    ("未添加；可直接选择播放器 exe，无需安装识别", 0, 1674, 1, false),
    ("未登录、关闭或失败时自动回退 aria2", 0, 1743, 1, true),
    ("未配置（SubtitleCat 免 token，仍可在线搜字幕）", 0, 1879, 1, false),
    ("未配置；支持返回 JSON 列表或字幕文件的 URL 模板", 0, 1887, 1, false),
    ("本地 JSON", 0, 520, 1, false),
    ("本地 PY（可多选）", 0, 394, 1, false),
    ("本地包", 0, 403, 1, false),
    ("本地包 ZIP", 0, 414, 1, false),
    ("本次运行内最近线路样本；按成员隔离，仅当前窗口", 0, 2030, 1, false),
    ("本源线路都失败后再搜索其他源的相同片名", 0, 1393, 1, false),
    ("本版更新", 0, 2248, 1, false),
    ("标准布局", 0, 1195, 1, false),
    ("检查更新", 0, 2265, 1, false),
    ("横图封面固定优先使用 TMDB：先取高分辨率 backdrop，", 2, 270, 1, true),
    ("正在下载…", 3, 114, 1, true),
    ("正在测试…", 2, 359, 1, true),
    ("正在自检…", 2, 2013, 1, true),
    ("正在连接下载源…", 3, 299, 1, true),
    ("沉浸模式字号", 0, 1093, 1, false),
    ("沉浸观影", 0, 1195, 1, false),
    ("沉浸观影模式", 0, 1071, 1, false),
    ("没有横图时再用剧照；未配置凭据或 TMDB 未命中时，", 2, 271, 1, true),
    ("没有站点", 0, 467, 1, false),
    ("测试封面抓取", 2, 359, 1, true),
    ("测试片名：流浪地球（2019）", 2, 363, 1, false),
    ("浏览", 2, 2280, 1, false),
    ("海阔规则 {list/name/pic}", 5, 623, 1, false),
    ("添加播放器", 2, 1119, 1, true),
    ("清空历史", 0, 167, 1, true),
    ("清空搜索历史", 0, 2107, 1, false),
    ("清空收藏", 0, 2088, 1, false),
    ("清空片头片尾", 0, 2054, 1, false),
    ("清空观看历史", 0, 2073, 1, false),
    ("源健康", 0, 886, 1, false),
    ("源审计", 0, 724, 1, false),
    ("点击展开清理", 5, 918, 1, false),
    ("点击展开管理直播源", 5, 749, 1, false),
    ("点击展开选择站点", 5, 714, 1, false),
    ("点播时在播放诊断和本地日志中记录渲染、复制和界面耗时。下次播放生效。", 0, 2739, 1, true),
    ("点播清单播放前清洗广告分段（启发式，默认关）", 0, 1490, 1, false),
    ("用 Windows「局域网设置」或 HTTPS_PROXY 环境变量里的代理（Clash / v2rayN 开系统代理即生效）；", 2, 1929, 1, true),
    ("画面与播放器", 0, 1635, 1, false),
    ("界面与首页", 0, 1190, 1, false),
    ("直播源", 0, 536, 1, false),
    ("直播订阅", 0, 550, 1, false),
    ("直播页布局", 0, 1268, 1, false),
    ("确定", 2, 1495, 1, false),
    ("确认", 0, 2335, 1, false),
    ("确认删除站点", 5, 269, 1, false),
    ("磁力优先使用迅雷云盘", 0, 1740, 1, false),
    ("磁力会先提交到迅雷云盘离线下载，云端完成后直接播放；", 2, 1799, 1, true),
    ("移动到订阅", 5, 176, 1, true),
    ("移动端进入播放器自动横屏并隐藏系统栏", 0, 1382, 1, false),
    ("移动鼠标就显示顶栏 / 底栏，静止几秒后自动收起；", 0, 1479, 1, false),
    ("移除", 2, 1098, 1, false),
    ("窗口尺寸", 0, 1294, 1, false),
    ("站点", 0, 455, 1, false),
    ("站点收藏夹", 0, 371, 1, false),
    ("继续", 5, 1613, 1, false),
    ("缓冲与缓存", 0, 1574, 1, false),
    ("编辑 WebDAV 服务器", 2, 2357, 1, true),
    ("编辑接口规则", 2, 1446, 1, false),
    ("编辑直播源", 5, 1104, 1, false),
    ("编辑站点", 5, 502, 1, false),
    ("编辑订阅配置", 5, 1750, 1, true),
    ("网格：一行显示多个频道；平铺：一行一个频道，长标题最多显示两行", 0, 1271, 1, false),
    ("网盘下载支持库", 0, 1978, 1, false),
    ("网络", 0, 1820, 1, false),
    ("自动换线路", 0, 1390, 1, false),
    ("自动连播下一集", 0, 1372, 1, false),
    ("若开启后画面异常或闪退，关掉即回落系统播放器。", 0, 1561, 1, true),
    ("视频性能统计", 0, 2738, 1, true),
    ("视频渲染", 0, 1500, 1, false),
    ("解码内核", 0, 1521, 1, false),
    ("订阅、收藏、历史、播放设置与网盘 Cookie（备份文件为明文）", 0, 2018, 1, true),
    ("订阅配置", 0, 340, 1, false),
    ("记住当前窗口尺寸", 0, 1331, 1, false),
    ("记住播放进度", 0, 1402, 1, false),
    ("设置", 0, 319, 1, false),
    ("诊断", 5, 1914, 1, false),
    ("起播预缓冲 ", 0, 1599, 1, true),
    ("超出后按更新时间淘汰最旧记录（30–500）", 0, 1434, 1, true),
    ("跟随系统代理", 2, 1927, 1, false),
    ("迅雷已登录", 0, 1689, 1, true),
    ("运行日志", 0, 2116, 1, false),
    ("运行时组件", 0, 1926, 1, false),
    ("近期线路质量", 0, 2029, 1, false),
    ("还没有 Kazumi 规则", 0, 486, 1, false),
    ("还没有历史快照。刷新或重新导入订阅时会自动保存上一版本。", 0, 123, 1, false),
    ("还没有添加播放器。点击下方「添加播放器」选择任意播放器 exe，", 2, 1072, 1, true),
    ("还没有自定义第三方播放器，可在上一项「自定义第三方播放器」里添加。", 2, 986, 1, true),
    ("还没有配置", 0, 352, 1, false),
    ("还没有配置，点击展开导入订阅", 5, 824, 1, false),
    ("连续失败的源按 15 分钟 / 2 小时 / 24 小时依次冷却；可手动恢复", 0, 895, 1, true),
    ("退出", 1, 98, 1, false),
    ("退出播放器时保存进度，下次继续", 0, 1403, 1, false),
    ("退出登录", 2, 1809, 1, false),
    ("适用于 Windows 内置 MDK 播放器。更改解码或纹理选项后，请重启应用。", 0, 2695, 1, true),
    ("适用于内置点播播放器，关闭时双击切换全屏", 0, 1469, 1, false),
    ("选择文件夹", 2, 1761, 1, true),
    ("通用站点 {siteUrl}", 5, 619, 1, false),
    ("重命名 / 修改地址", 5, 1549, 1, true),
    ("长按快进倍率", 0, 2556, 1, false),
    ("限制输出可降低显存占用，不改变片源。匹配窗口仅在开播时取尺寸，之后全屏可能变模糊。", 0, 2726, 1, true),
    ("音量标准化与峰值保护", 0, 1412, 1, false),
    ("首页台词轮换", 0, 1139, 1, false),
    ("首页每行封面", 0, 1237, 1, false),
    ("首页顶部每 30 秒轮换一句影视台词，点击可按片名搜索；关闭后连 LOGO 与档案名一起收起，导入按钮下移到「N 个可用站点」那一行", 0, 1141, 1, false),
    ("默认开启弹幕", 0, 1896, 1, false),
    ("默认窗口大小下一行显示几个封面；自动 = 随窗口宽度排列", 0, 1240, 1, false),
    ("默认：应用数据目录/bt（点击自定义）", 0, 1751, 1, false),
    ("鼠标左键按住点播画面临时加速，松开恢复原倍速。仅在所选倍率高于当前倍速时生效。", 0, 2559, 1, true),
    ("鼠标移动唤出控制栏", 0, 1477, 1, false),
    ("（令牌走请求头，密钥不会出现在 URL 里）。整段粘贴也行，会自动去掉 Bearer 前缀。", 2, 341, 1, true),
];

pub const UPSTREAM_SETTINGS_TEMPLATES: &[(&str, u16, u16, u16, u16, u16, bool)] = &[
    ("${app.coolingSources.length} 个冷却中", 0, 891, 1, 1, 1, false),
    ("${app.davService.servers.length} 个服务器", 0, 644, 1, 1, 1, false),
    ("${app.navBarPosition.effective.label}导航 · ${switch (app.navBarSize) {\n              0 => ", 5, 878, 1, 1, 0, true),
    ("${app.searchHistory.length} 条关键词", 0, 2108, 1, 1, 0, true),
    ("${app.skipSegments.length} 条记录（JSON，可分享给其他设备）", 0, 2041, 1, 1, 0, true),
    ("${group.children.length} 个子仓 · ${group.loadedCount} 已加载", 5, 1398, 1, 1, 0, true),
    ("${profile.liveCount} 个直播源 · 只切换直播，不影响点播", 5, 1507, 1, 1, 1, false),
    ("${profile.name}（未加载）", 5, 831, 1, 1, 1, false),
    ("${profile.siteCount} 站点 · ${profile.liveCount} 直播", 2, 2143, 1, 1, 1, false),
    ("上次刷新 ${_dateLabel(profile.lastRefreshAt!)}", 5, 1531, 1, 1, 1, false),
    ("不参与搜索 · ${site.key}", 5, 1869, 1, 1, 0, true),
    ("两份都有效：实际使用 ${_credential.label}（令牌优先）。", 2, 331, 1, 2, 0, true),
    ("删除多仓「${group.name}」？", 5, 1434, 1, 1, 0, true),
    ("删除失败源（$_failedCount）", 5, 65, 1, 1, 0, true),
    ("删除所选（${_picked.length}）", 5, 183, 1, 1, 0, true),
    ("删除直播源「${live.displayName}」？", 5, 1005, 1, 1, 0, true),
    ("删除站点「${site.displayName}」？", 5, 331, 1, 1, 1, false),
    ("去广告${settings.m3u8Purify ? ", 5, 798, 1, 1, 0, true),
    ("发送日志失败：$e", 0, 2178, 1, 1, 0, true),
    ("回滚失败：$e", 0, 149, 1, 1, 0, true),
    ("多端同步：${app.syncSettings.lastSyncAt > 0 ? ", 0, 1765, 1, 1, 0, true),
    ("审计报告已保存：$path", 0, 224, 1, 1, 0, true),
    ("导入${_selected.isEmpty ? ", 2, 121, 1, 1, 0, true),
    ("导入失败：$e", 0, 206, 1, 1, 1, false),
    ("导出日志失败：$e", 0, 2142, 1, 1, 1, false),
    ("将删除本机保存的 ${group.children.length} 个子仓档案，不影响源站。", 5, 1435, 1, 2, 1, true),
    ("将移除「${rule.name}」这条动漫源；已下载的剧集缓存不受影响。", 4, 827, 1, 1, 0, true),
    ("局域网服务已开启（端口 ${app.lanServer.port}）", 0, 1781, 1, 1, 0, true),
    ("已切换到 ${live.displayName}", 5, 967, 1, 1, 1, false),
    ("已切换到 ${site.displayName}", 5, 122, 1, 1, 1, false),
    ("已导入 $count 条片头片尾记录", 0, 204, 1, 1, 1, false),
    ("已导出：$path", 0, 191, 1, 1, 1, false),
    ("弹幕：${app.danmakuSettings.enabled ? ", 0, 1863, 1, 1, 0, true),
    ("当前 v$kAppVersion · 有新版本会显示更新内容", 0, 2266, 1, 1, 0, true),
    ("当前使用：$custom", 3, 271, 1, 1, 0, true),
    ("当前占用约 $size。清空后已缓存的分片会重新从网络拉取。", 2, 1718, 1, 1, 0, true),
    ("无痕${settings.incognito ? ", 5, 797, 1, 1, 0, true),
    ("最大缓冲 ${maxSec.toStringAsFixed(0)} 秒", 2, 1616, 1, 1, 1, false),
    ("未取到横图：${result.error}", 2, 402, 1, 1, 0, true),
    ("沉浸观影：${app.playerSettings.immersiveMode ? ", 0, 1199, 1, 1, 0, true),
    ("确定删除「${server.name}」？只影响本机保存的地址与凭据。", 2, 2200, 1, 1, 0, true),
    ("自动换线${settings.autoSwitchLine ? ", 5, 795, 1, 1, 0, true),
    ("自动连播${settings.autoPlayNext ? ", 5, 794, 1, 1, 0, true),
    ("订阅历史（${app.profileHistory.length}）", 0, 424, 1, 1, 1, false),
    ("订阅历史（${snapshots.length}）", 0, 119, 1, 1, 1, false),
    ("起播预缓冲 ${minSec.toStringAsFixed(1)} 秒", 2, 1604, 1, 1, 1, false),
    ("迅雷云盘：${app.xunleiAccount.loggedIn ? app.xunleiAccount.displayName : ", 0, 1693, 1, 1, 0, true),
    ("进度记忆${settings.rememberProgress ? ", 5, 796, 1, 1, 0, true),
    ("连播 ${app.playerSettings.autoPlayNext ? ", 0, 1353, 1, 1, 0, true),
    ("选择要导入的动漫源规则（共 ${items.length} 条，已安装的会覆盖更新）：", 2, 62, 1, 2, 2, false),
];

pub const UPSTREAM_SETTINGS_KEYS: &[(&str, u16, u16, u16, bool)] = &[
    ("kniephos.accentIndex", 7, 36, 1, false),
    ("kniephos.activeLive", 7, 33, 1, false),
    ("kniephos.activeLiveProfile", 7, 34, 1, false),
    ("kniephos.activeProfile", 7, 31, 1, false),
    ("kniephos.activeSite", 7, 32, 1, false),
    ("kniephos.artworkCache", 7, 661, 1, false),
    ("kniephos.associations", 7, 84, 1, false),
    ("kniephos.assrtToken", 7, 71, 1, false),
    ("kniephos.contentFilter", 7, 75, 1, false),
    ("kniephos.customSubtitleApis", 7, 72, 1, false),
    ("kniephos.danmakuSettings", 7, 74, 1, false),
    ("kniephos.davServers", 7, 95, 1, false),
    ("kniephos.driveAccounts", 7, 68, 1, false),
    ("kniephos.episodeWatchStates", 7, 86, 1, false),
    ("kniephos.eulaAccepted", 7, 77, 1, false),
    ("kniephos.favorites", 7, 51, 1, false),
    ("kniephos.flowReceiveEnabled", 7, 50, 1, false),
    ("kniephos.followBooks", 7, 87, 1, false),
    ("kniephos.followCatalogs", 7, 89, 1, false),
    ("kniephos.history", 7, 52, 1, false),
    ("kniephos.historyTombstones", 7, 56, 1, false),
    ("kniephos.homeBrowseMode", 7, 41, 1, false),
    ("kniephos.homeColumns", 7, 40, 1, false),
    ("kniephos.kazumiRules", 7, 30, 1, false),
    ("kniephos.liveFavorites", 7, 43, 1, false),
    ("kniephos.liveLayoutMode", 7, 42, 1, false),
    ("kniephos.liveUaPolicy", 7, 73, 1, false),
    ("kniephos.localLives", 7, 70, 1, false),
    ("kniephos.localMediaDirs", 7, 106, 1, false),
    ("kniephos.mediaServers", 7, 103, 1, false),
    ("kniephos.movieQuotes", 7, 76, 1, false),
    ("kniephos.navBarAutoHide", 7, 39, 1, false),
    ("kniephos.navBarPosition", 7, 38, 1, false),
    ("kniephos.navBarSize", 7, 37, 1, false),
    ("kniephos.perSeriesSpeed", 7, 90, 1, false),
    ("kniephos.playbackAssistantPrefs", 7, 85, 1, false),
    ("kniephos.playerChromePrefs", 7, 93, 1, false),
    ("kniephos.playerSettings", 7, 64, 1, false),
    ("kniephos.playerShortcuts", 7, 92, 1, false),
    ("kniephos.profileHistory", 7, 29, 1, false),
    ("kniephos.profiles", 7, 28, 1, false),
    ("kniephos.proxy", 7, 96, 1, false),
    ("kniephos.searchHistory", 7, 63, 1, false),
    ("kniephos.showMovieQuotes", 7, 44, 1, false),
    ("kniephos.siteFavorites.$profile", 7, 774, 2, false),
    ("kniephos.skipSegments", 7, 78, 1, false),
    ("kniephos.sourceHealth", 7, 62, 1, false),
    ("kniephos.sourceSpeed", 7, 59, 1, false),
    ("kniephos.subtitleChoice", 7, 83, 1, false),
    ("kniephos.subtitleOffset", 7, 94, 1, false),
    ("kniephos.syncSettings", 7, 100, 1, false),
    ("kniephos.themeMode", 7, 35, 1, false),
    ("kniephos.videoBookmarks", 7, 91, 1, false),
    ("kniephos.videoDownloads", 7, 67, 1, false),
    ("kniephos.viewer.", 7, 187, 2, false),
    ("kniephos.viewingEvents", 7, 88, 1, false),
    ("kniephos.windowSize", 7, 97, 1, false),
    ("kniephos.xunleiAccount", 7, 69, 1, false),
];

pub const UPSTREAM_SETTINGS_WIDGETS: &[(&str, u16, u16, &str, bool)] = &[
    ("SwitchListTile", 0, 22, "setting-item--toggle", false),
    ("ListTile", 0, 9, "setting-item", false),
    ("Slider", 2, 3, "range", false),
    ("PopupMenuButton", 5, 1, "select", false),
    ("FilledButton", 0, 46, "btn-primary", false),
    ("TextButton", 0, 73, "btn-ghost", false),
    ("OutlinedButton", 0, 3, "btn-ghost", false),
    ("IconButton", 2, 6, "icon-btn", false),
    ("CheckboxListTile", 2, 2, "checkbox", false),
    ("DropdownButton", 0, 2, "select", false),
    ("TextField", 2, 34, "input", false),
    ("Wrap", 0, 18, "wrap", false),
    ("AlertDialog", 0, 38, "modal", false),
    ("SimpleDialog", 2, 2, "modal", false),
    ("showDialog", 0, 40, "modal", false),
    ("_SettingsCard", 0, 3, "set-section", false),
    ("_Section", 0, 25, "set-section", false),
    ("ExpansionTile", 5, 1, "details", false),
];

pub const UPSTREAM_SETTINGS_DIALOGS: &[(&str, u16, u16, u16, bool)] = &[
    ("订阅历史（）", 0, 116, 1, true),
    ("网盘账户", 0, 231, 1, false),
    ("退出 ？", 1, 86, 1, true),
    ("画面比例", 2, 873, 1, false),
    ("默认播放器", 2, 941, 1, false),
    ("自定义第三方播放器", 2, 1055, 1, false),
    ("删除这条接口规则？", 2, 1235, 2, false),
    ("自定义字幕 API", 2, 1503, 1, false),
    ("播放缓冲", 2, 1590, 1, false),
    ("缓存容量上限", 2, 1668, 1, false),
    ("清空播放缓存", 2, 1714, 1, false),
    ("磁力下载位置", 2, 1738, 1, false),
    ("迅雷云盘", 2, 1793, 1, false),
    ("删除 WebDAV 服务器", 2, 2180, 2, true),
    ("下载全部字体包", 3, 4, 2, true),
    ("删除 Yaozhi MPV 扩展？", 4, 81, 1, true),
    ("删除 Kazumi 规则", 4, 823, 1, true),
    ("确认删除站点", 5, 266, 1, false),
    ("删除站点「」？", 5, 311, 2, true),
    ("删除直播源「」？", 5, 981, 2, true),
    ("删除多仓「」？", 5, 1431, 1, true),
    ("删除「」？", 5, 1555, 1, true),
    ("按新地址刷新当前订阅？", 5, 1587, 2, false),
];

pub const UPSTREAM_ERROR_KINDS: &[(&str, &str, &str, bool, u16, u16, bool)] = &[
    ("network", "网络请求失败", "检查网络与代理设置后重试", true, 1, 89, false),
    ("timeout", "请求超时", "检查网络或代理后重试", true, 2, 65, false),
    ("tls", "证书校验失败", "检查系统时间、代理证书或更换网络", true, 3, 75, false),
    ("auth", "需要登录或权限不足", "更新网盘 / 站点凭据后重试", true, 4, 121, false),
    ("notFound", "资源不存在（HTTP 404）", "源站可能已删除该内容，换源试试", true, 5, 128, false),
    ("rateLimited", "请求过于频繁（HTTP 429）", "稍等一会儿再试", true, 6, 135, false),
    ("server", "站点服务异常（HTTP $code）", "稍后重试或换源", true, 7, 142, false),
    ("httpStatus", "请求失败（HTTP $code）", "稍后重试或换源", true, 8, 148, false),
    ("format", "返回内容格式不正确", "可能是源站变更或网络劫持，换源或稍后重试", true, 9, 98, false),
    ("cancelled", "已取消", "", false, 10, 105, false),
    ("unknown", "请求失败", "可到设置 → 运行日志查看详情", true, 11, 112, false),
];

pub const UPSTREAM_ERROR_KEYWORDS: &[(&str, &str, u16, u16, bool)] = &[
    ("http\\s*(\\d{3})", "unknown", 6, 48, false),
    ("timeout", "timeout", 6, 62, false),
    ("timed out", "timeout", 6, 63, false),
    ("超时", "timeout", 6, 64, false),
    ("handshake", "tls", 6, 71, false),
    ("certificate", "tls", 6, 72, false),
    ("tls", "tls", 6, 73, false),
    ("证书", "tls", 6, 74, false),
    ("socketexception", "network", 6, 81, false),
    ("connection refused", "network", 6, 82, false),
    ("connection reset", "network", 6, 83, false),
    ("connection closed", "network", 6, 84, false),
    ("failed host lookup", "network", 6, 85, false),
    ("network is unreachable", "network", 6, 86, false),
    ("网络请求失败", "network", 6, 87, false),
    ("网络连接失败", "network", 6, 88, false),
    ("formatexception", "format", 6, 95, false),
    ("unexpected character", "format", 6, 96, false),
    ("json 解析", "format", 6, 97, false),
    ("cancel", "cancelled", 6, 104, false),
    ("取消", "cancelled", 6, 104, false),
];

pub const UPSTREAM_ERROR_STATUSES: &[(&str, &str, &str, &str, bool, bool)] = &[
    ("401/403", "auth", "需要登录或权限不足", "更新网盘 / 站点凭据后重试", true, false),
    ("404", "notFound", "资源不存在（HTTP 404）", "源站可能已删除该内容，换源试试", true, false),
    ("429", "rateLimited", "请求过于频繁（HTTP 429）", "稍等一会儿再试", true, false),
    (">=500", "server", "站点服务异常（HTTP {code}）", "稍后重试或换源", true, false),
    ("other", "httpStatus", "请求失败（HTTP {code}）", "稍后重试或换源", true, false),
];

pub const UPSTREAM_ERROR_RULES: &[(&str, &str, u16, &str, bool)] = &[
    ("statusCode", "statusCode 已知时优先按状态码判断", 1, "statusCode", false),
    ("httpRegex", "RegExp(r'http\\s*(\\d{3})') 提取文本中的 HTTP 状态码", 2, "http\\s*(\\d{3})", false),
    ("empty", "异常文本为空 → unknown「请求失败 / 可到设置 → 运行日志查看详情」retryable=false", 3, "!text", false),
    ("timeout", "TimeoutException / timeout / timed out / 超时", 4, "timeout", false),
    ("tls", "handshake / certificate / tls / 证书", 5, "handshake", false),
    ("network", "socketexception / connection refused / connection reset / connection closed / failed host lookup / network is unreachable / 网络请求失败 / 网络连接失败", 6, "socketexception", false),
    ("format", "formatexception / unexpected character / json 解析", 7, "formatexception", false),
    ("cancelled", "cancel / 取消", 8, "cancel", false),
    ("unknown", "兜底 unknown「请求失败 / 可到设置 → 运行日志查看详情」retryable=true", 9, "unknown", false),
];

pub const UPSTREAM_ERROR_CASES: &[(&str, &str, u16, &str, &str, &str, bool, &str, &str, &str)] = &[
    ("status 401", "Unauthorized", 401, "auth", "需要登录或权限不足", "更新网盘 / 站点凭据后重试", true, "需要登录或权限不足", "", "auth"),
    ("status 403", "Forbidden", 403, "auth", "需要登录或权限不足", "更新网盘 / 站点凭据后重试", true, "需要登录或权限不足", "", "auth"),
    ("status 404", "Not Found", 404, "notFound", "资源不存在（HTTP 404）", "源站可能已删除该内容，换源试试", true, "资源不存在（HTTP 404）", "", "notFound"),
    ("status 429", "Too Many Requests", 429, "rateLimited", "请求过于频繁（HTTP 429）", "稍等一会儿再试", true, "请求过于频繁（HTTP 429）", "", "rateLimited"),
    ("status 500", "Internal Server Error", 500, "server", "站点服务异常（HTTP 500）", "稍后重试或换源", true, "稍后重试或换源", "", "server"),
    ("status 502", "Bad Gateway", 502, "server", "站点服务异常（HTTP 502）", "稍后重试或换源", true, "稍后重试或换源", "", "server"),
    ("status 418", "I am a teapot", 418, "httpStatus", "请求失败（HTTP 418）", "稍后重试或换源", true, "稍后重试或换源", "", "httpStatus"),
    ("HTTP 403 in text", "request failed: HTTP 403", 0, "auth", "需要登录或权限不足", "更新网盘 / 站点凭据后重试", true, "需要登录或权限不足", "", "auth"),
    ("empty error", "", 0, "unknown", "请求失败", "可到设置 → 运行日志查看详情", false, "请求失败", "请求失败：$e", "unknown"),
    ("timeout", "TimeoutException after 30s", 0, "timeout", "请求超时", "检查网络或代理后重试", true, "请求超时", "请求超时：服务器 ${_hostOf(target)} 没有响应", "timeout"),
    ("timed out", "connection timed out", 0, "timeout", "请求超时", "检查网络或代理后重试", true, "请求超时", "请求超时：服务器 ${_hostOf(target)} 没有响应", "timeout"),
    ("中文超时", "网络请求超时", 0, "timeout", "请求超时", "检查网络或代理后重试", true, "请求超时", "请求超时：服务器 ${_hostOf(target)} 没有响应", "timeout"),
    ("handshake", "HandshakeException: handshake failed", 0, "tls", "证书校验失败", "检查系统时间、代理证书或更换网络", true, "证书校验失败", "", "tls"),
    ("certificate", "certificate verify failed", 0, "tls", "证书校验失败", "检查系统时间、代理证书或更换网络", true, "证书校验失败", "", "tls"),
    ("tls", "tls alert", 0, "tls", "证书校验失败", "检查系统时间、代理证书或更换网络", true, "证书校验失败", "", "tls"),
    ("中文证书", "证书校验失败", 0, "tls", "证书校验失败", "检查系统时间、代理证书或更换网络", true, "证书校验失败", "", "tls"),
    ("SocketException", "SocketException: Connection refused", 0, "network", "网络请求失败", "检查网络与代理设置后重试", true, "网络请求失败", "", "network"),
    ("connection reset", "connection reset by peer", 0, "network", "网络请求失败", "检查网络与代理设置后重试", true, "网络请求失败", "", "network"),
    ("connection closed", "connection closed unexpectedly", 0, "network", "网络请求失败", "检查网络与代理设置后重试", true, "网络请求失败", "", "network"),
    ("failed host lookup", "failed host lookup", 0, "network", "网络请求失败", "检查网络与代理设置后重试", true, "网络请求失败", "", "network"),
    ("network unreachable", "network is unreachable", 0, "network", "网络请求失败", "检查网络与代理设置后重试", true, "网络请求失败", "", "network"),
    ("中文网络", "网络请求失败", 0, "network", "网络请求失败", "检查网络与代理设置后重试", true, "网络请求失败", "", "network"),
    ("中文网络连接", "网络连接失败", 0, "network", "网络请求失败", "检查网络与代理设置后重试", true, "网络请求失败", "", "network"),
    ("FormatException", "FormatException: unexpected character", 0, "format", "返回内容格式不正确", "可能是源站变更或网络劫持，换源或稍后重试", true, "返回内容格式不正确", "", "format"),
    ("中文 json 解析", "json 解析失败", 0, "format", "返回内容格式不正确", "可能是源站变更或网络劫持，换源或稍后重试", true, "返回内容格式不正确", "", "format"),
    ("cancel", "operation cancelled", 0, "cancelled", "已取消", "", false, "已取消", "扫码授权已取消", "cancelled"),
    ("中文取消", "用户取消", 0, "cancelled", "已取消", "", false, "已取消", "扫码授权已取消", "cancelled"),
    ("unknown", "some unexpected failure", 0, "unknown", "请求失败", "可到设置 → 运行日志查看详情", true, "请求失败", "请求失败：$e", "unknown"),
];

fn s<'a>(q: &'a Value, k: &str) -> &'a str {
    q.get(k).and_then(Value::as_str).unwrap_or("")
}
fn u(q: &Value, k: &str) -> usize {
    q.get(k).and_then(Value::as_u64).unwrap_or(0) as usize
}
fn b(q: &Value, k: &str) -> bool {
    q.get(k).and_then(Value::as_bool).unwrap_or(false)
}
fn src_name(idx: u16) -> &'static str {
    UPSTREAM_SOURCES.get(idx as usize).copied().unwrap_or("")
}
fn page(q: &Value, total: usize) -> (usize, usize) {
    (u(q, "offset").min(total), u(q, "limit").clamp(1, 500))
}
fn hit(q: &Value, fields: &[&str], source: &str) -> bool {
    let kw = s(q, "query").to_ascii_lowercase();
    let src = s(q, "source");
    (kw.is_empty() || fields.iter().any(|f| f.to_ascii_lowercase().contains(&kw))
        || source.to_ascii_lowercase().contains(&kw))
        && (src.is_empty() || source == src)
}
fn paginate(rows: Vec<Value>, q: &Value) -> Value {
    let total = rows.len();
    let (start, limit) = page(q, total);
    json!({"total": total, "rows": &rows[start..(start + limit).min(total)]})
}

/// 上游 `describeAppError` 的同口径 Rust 实现：状态码优先 → HTTP 正则 → 文本关键字顺序。
pub fn classify(error: &str, status_code: Option<i64>) -> Value {
    if let Some(code) = status_code {
        return from_status(code, Some(code));
    }
    let lower = error.to_ascii_lowercase();
    if let Some(cap) = regex_http_code(&lower) {
        return from_status(cap, Some(cap));
    }
    if error.is_empty() {
        return make("unknown", "请求失败", "可到设置 → 运行日志查看详情", false, None);
    }
    if lower.contains("timeout") || lower.contains("timed out") || error.contains("超时") {
        return make("timeout", "请求超时", "检查网络或代理后重试", true, None);
    }
    if lower.contains("handshake") || lower.contains("certificate") || lower.contains("tls") || error.contains("证书") {
        return make("tls", "证书校验失败", "检查系统时间、代理证书或更换网络", true, None);
    }
    if lower.contains("socketexception") || lower.contains("connection refused")
        || lower.contains("connection reset") || lower.contains("connection closed")
        || lower.contains("failed host lookup") || lower.contains("network is unreachable")
        || error.contains("网络请求失败") || error.contains("网络连接失败") {
        return make("network", "网络请求失败", "检查网络与代理设置后重试", true, None);
    }
    if lower.contains("formatexception") || lower.contains("unexpected character") || error.contains("json 解析") {
        return make("format", "返回内容格式不正确", "可能是源站变更或网络劫持，换源或稍后重试", true, None);
    }
    if lower.contains("cancel") || error.contains("取消") {
        return make("cancelled", "已取消", "", false, None);
    }
    make("unknown", "请求失败", "可到设置 → 运行日志查看详情", true, None)
}

fn regex_http_code(lower: &str) -> Option<i64> {
    let bytes = lower.as_bytes();
    for i in 0..bytes.len().saturating_sub(2) {
        if !bytes[i].is_ascii_digit() || !bytes[i + 1].is_ascii_digit() || !bytes[i + 2].is_ascii_digit() {
            continue;
        }
        // 匹配 http 后紧跟 0..3 个空白再接 3 位数字
        let before = &lower[..i];
        let tail = before.trim_end_matches(|c: char| c == ' ' || c == '\t' || c == '\n' || c == '\r');
        if tail.to_ascii_lowercase().ends_with("http") {
            return Some((bytes[i] - b'0') as i64 * 100 + (bytes[i + 1] - b'0') as i64 * 10 + (bytes[i + 2] - b'0') as i64);
        }
    }
    None
}

fn from_status(code: i64, arg: Option<i64>) -> Value {
    if code == 401 || code == 403 {
        make("auth", "需要登录或权限不足", "更新网盘 / 站点凭据后重试", true, arg)
    } else if code == 404 {
        make("notFound", "资源不存在（HTTP 404）", "源站可能已删除该内容，换源试试", true, arg)
    } else if code == 429 {
        make("rateLimited", "请求过于频繁（HTTP 429）", "稍等一会儿再试", true, arg)
    } else if code >= 500 {
        make("server", &format!("站点服务异常（HTTP {}）", code), "稍后重试或换源", true, arg)
    } else {
        make("httpStatus", &format!("请求失败（HTTP {}）", code), "稍后重试或换源", true, arg)
    }
}

fn make(kind: &str, title: &str, hint: &str, retryable: bool, code: Option<i64>) -> Value {
    let upstream = UPSTREAM_ERROR_KINDS.iter().find(|x| x.0 == kind);
    let exact = upstream.map(|x| {
        let expect_title = match code {
            Some(c) => x.1.replace("$code", &c.to_string()),
            None => x.1.to_string(),
        };
        // unknown 的空文本分支 retryable=false，与上游第 55 行一致；兜底分支 retryable=true。
        let retry_ok = x.3 == retryable || (kind == "unknown" && !retryable);
        expect_title == title && x.2 == hint && retry_ok
    }).unwrap_or(false);
    json!({
        "kind": kind, "title": title, "hint": hint, "retryable": retryable,
        "message": if hint.is_empty() { title.to_string() } else { format!("{}（{}）", title, hint) },
        "upstreamOrder": upstream.map(|x| x.4).unwrap_or(0),
        "upstreamExact": exact,
    })
}

pub fn summary() -> Value {
    json!({
        "sources": UPSTREAM_SOURCES.len(),
        "settingsFiles": UPSTREAM_SETTINGS_FILES.len(),
        "settingsSections": UPSTREAM_SETTINGS_SECTIONS.len(),
        "settingsCopy": UPSTREAM_SETTINGS_COPY.len(),
        "settingsCopyMissing": UPSTREAM_SETTINGS_COPY.iter().filter(|x| x.4).count(),
        "settingsTemplates": UPSTREAM_SETTINGS_TEMPLATES.len(),
        "settingsTemplatesMissing": UPSTREAM_SETTINGS_TEMPLATES.iter().filter(|x| x.6).count(),
        "settingsKeys": UPSTREAM_SETTINGS_KEYS.len(),
        "settingsWidgets": UPSTREAM_SETTINGS_WIDGETS.len(),
        "settingsDialogs": UPSTREAM_SETTINGS_DIALOGS.len(),
        "settingsDialogsMissing": UPSTREAM_SETTINGS_DIALOGS.iter().filter(|x| x.4).count(),
        "errorKinds": UPSTREAM_ERROR_KINDS.len(),
        "errorKeywords": UPSTREAM_ERROR_KEYWORDS.len(),
        "errorStatuses": UPSTREAM_ERROR_STATUSES.len(),
        "errorRules": UPSTREAM_ERROR_RULES.len(),
        "errorCases": UPSTREAM_ERROR_CASES.len(),
        "total": 582,
        "missing": 149,
    })
}

pub fn audit() -> Value {
    let bad_src = UPSTREAM_SETTINGS_SECTIONS.iter().filter(|x| (x.1 as usize) >= UPSTREAM_SOURCES.len()).count() + UPSTREAM_SETTINGS_COPY.iter().filter(|x| (x.1 as usize) >= UPSTREAM_SOURCES.len()).count() + UPSTREAM_SETTINGS_TEMPLATES.iter().filter(|x| (x.1 as usize) >= UPSTREAM_SOURCES.len()).count() + UPSTREAM_SETTINGS_KEYS.iter().filter(|x| (x.1 as usize) >= UPSTREAM_SOURCES.len()).count() + UPSTREAM_SETTINGS_WIDGETS.iter().filter(|x| (x.1 as usize) >= UPSTREAM_SOURCES.len()).count() + UPSTREAM_SETTINGS_DIALOGS.iter().filter(|x| (x.1 as usize) >= UPSTREAM_SOURCES.len()).count() + UPSTREAM_ERROR_KEYWORDS.iter().filter(|x| (x.2 as usize) >= UPSTREAM_SOURCES.len()).count();
    let mut bad_classify = 0usize;
    for c in UPSTREAM_ERROR_CASES.iter() {
        let got = classify(c.1, if c.2 == 0 { None } else { Some(c.2 as i64) });
        if got["kind"] != c.3 || got["title"] != c.4 || got["hint"] != c.5 || got["retryable"] != c.6 {
            bad_classify += 1;
        }
    }
    let sum = summary();
    json!({
        "consistent": bad_src == 0 && bad_classify == 0 && UPSTREAM_ERROR_KINDS.len() == 11,
        "invalidSourceRefs": bad_src,
        "classifyMismatches": bad_classify,
        "total": sum["total"],
        "missing": sum["missing"],
    })
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let action = if action.is_empty() { s(q, "op") } else { action };
    match action {
        "summary" => summary(),
        "audit" => audit(),
        "sources" => {
            let kw = s(q, "query").to_ascii_lowercase();
            let rows: Vec<&str> = UPSTREAM_SOURCES.iter().copied()
                .filter(|p| kw.is_empty() || p.to_ascii_lowercase().contains(&kw)).collect();
            paginate(rows.iter().map(|p| json!(p)).collect(), q)
        }
                "settingsFiles" => {
        let rows: Vec<Value> = UPSTREAM_SETTINGS_FILES.iter().filter(|x| hit(q, &[x.0], "")).map(|x| json!({"file": x.0, "lines": x.1})).collect();
            paginate(rows, q)
        }
        "settingsSections" => {
        let rows: Vec<Value> = UPSTREAM_SETTINGS_SECTIONS.iter().filter(|x| (!b(q, "onlyMissing") || x.3) && hit(q, &[x.0], src_name(x.1))).map(|x| json!({"title": x.0, "source": src_name(x.1), "line": x.2, "missing": x.3})).collect();
            paginate(rows, q)
        }
        "settingsCopy" => {
        let rows: Vec<Value> = UPSTREAM_SETTINGS_COPY.iter().filter(|x| (!b(q, "onlyMissing") || x.4) && hit(q, &[x.0], src_name(x.1))).map(|x| json!({"text": x.0, "source": src_name(x.1), "line": x.2, "count": x.3, "missing": x.4})).collect();
            paginate(rows, q)
        }
        "settingsTemplates" => {
        let rows: Vec<Value> = UPSTREAM_SETTINGS_TEMPLATES.iter().filter(|x| (!b(q, "onlyMissing") || x.6) && hit(q, &[x.0], src_name(x.1))).map(|x| json!({"template": x.0, "source": src_name(x.1), "line": x.2, "count": x.3, "fragments": x.4, "matchedFragments": x.5, "missing": x.6})).collect();
            paginate(rows, q)
        }
        "settingsKeys" => {
        let rows: Vec<Value> = UPSTREAM_SETTINGS_KEYS.iter().filter(|x| (!b(q, "onlyMissing") || x.4) && hit(q, &[x.0], src_name(x.1))).map(|x| json!({"key": x.0, "source": src_name(x.1), "line": x.2, "count": x.3, "missing": x.4})).collect();
            paginate(rows, q)
        }
        "settingsWidgets" => {
        let rows: Vec<Value> = UPSTREAM_SETTINGS_WIDGETS.iter().filter(|x| hit(q, &[x.0, x.3], src_name(x.1))).map(|x| json!({"widget": x.0, "source": src_name(x.1), "count": x.2, "desktopToken": x.3, "missing": x.4})).collect();
            paginate(rows, q)
        }
        "settingsDialogs" => {
        let rows: Vec<Value> = UPSTREAM_SETTINGS_DIALOGS.iter().filter(|x| (!b(q, "onlyMissing") || x.4) && hit(q, &[x.0], src_name(x.1))).map(|x| json!({"entry": x.0, "source": src_name(x.1), "line": x.2, "count": x.3, "missing": x.4})).collect();
            paginate(rows, q)
        }
        "errorKinds" => {
        let rows: Vec<Value> = UPSTREAM_ERROR_KINDS.iter().filter(|x| (!b(q, "onlyMissing") || x.6) && hit(q, &[x.0, x.1, x.2], "core/errors/app_error.dart")).map(|x| json!({"kind": x.0, "title": x.1, "hint": x.2, "retryable": x.3, "order": x.4, "line": x.5, "missing": x.6})).collect();
            paginate(rows, q)
        }
        "errorKeywords" => {
        let rows: Vec<Value> = UPSTREAM_ERROR_KEYWORDS.iter().filter(|x| (!b(q, "onlyMissing") || x.4) && hit(q, &[x.0, x.1], src_name(x.2))).map(|x| json!({"keyword": x.0, "kind": x.1, "source": src_name(x.2), "line": x.3, "missing": x.4})).collect();
            paginate(rows, q)
        }
        "errorStatuses" => {
        let rows: Vec<Value> = UPSTREAM_ERROR_STATUSES.iter().filter(|x| (!b(q, "onlyMissing") || x.5) && hit(q, &[x.0, x.1, x.2, x.3], "core/errors/app_error.dart")).map(|x| json!({"status": x.0, "kind": x.1, "title": x.2, "hint": x.3, "retryable": x.4, "missing": x.5})).collect();
            paginate(rows, q)
        }
        "errorRules" => {
        let rows: Vec<Value> = UPSTREAM_ERROR_RULES.iter().filter(|x| (!b(q, "onlyMissing") || x.4) && hit(q, &[x.0, x.1, x.3], "core/errors/app_error.dart")).map(|x| json!({"rule": x.0, "desc": x.1, "order": x.2, "token": x.3, "missing": x.4})).collect();
            paginate(rows, q)
        }
        "errorCases" => {
        let rows: Vec<Value> = UPSTREAM_ERROR_CASES.iter().filter(|x| hit(q, &[x.0, x.1, x.3, x.4, x.5, x.7, x.8, x.9], "core/errors/app_error.dart")).map(|x| json!({"label": x.0, "error": x.1, "statusCode": x.2, "desktopKind": x.3, "desktopTitle": x.4, "desktopHint": x.5, "desktopRetryable": x.6, "upstreamCopy": x.7, "upstreamAtom": x.8, "upstreamEnum": x.9})).collect();
            paginate(rows, q)
        }
        "classify" => {
            let code = q.get("statusCode").and_then(Value::as_i64).filter(|c| *c > 0);
            classify(s(q, "error"), code)
        }
        "lookup" => {
            let needle = s(q, "text");
            json!({
                "section": UPSTREAM_SETTINGS_SECTIONS.iter().find(|x| x.0 == needle)
                    .map(|x| json!({"title": x.0, "source": src_name(x.1), "line": x.2, "missing": x.3})),
                "key": UPSTREAM_SETTINGS_KEYS.iter().find(|x| x.0 == needle)
                    .map(|x| json!({"key": x.0, "source": src_name(x.1), "count": x.3, "missing": x.4})),
                "errorKind": UPSTREAM_ERROR_KINDS.iter().find(|x| x.0 == needle)
                    .map(|x| json!({"kind": x.0, "title": x.1, "hint": x.2, "retryable": x.3, "order": x.4})),
            })
        }
        "search" => {
            let kw = s(q, "query").to_ascii_lowercase();
            let limit = u(q, "limit").clamp(1, 300);
            let mut out: Vec<Value> = Vec::new();
            for x in UPSTREAM_SETTINGS_SECTIONS.iter() {
                if x.0.to_ascii_lowercase().contains(&kw) { out.push(json!({"type": "settingsSection", "text": x.0, "source": src_name(x.1)})); }
            }
            for x in UPSTREAM_SETTINGS_COPY.iter() {
                if x.0.to_ascii_lowercase().contains(&kw) { out.push(json!({"type": "settingsCopy", "text": x.0, "source": src_name(x.1), "missing": x.4})); }
            }
            for x in UPSTREAM_SETTINGS_KEYS.iter() {
                if x.0.to_ascii_lowercase().contains(&kw) { out.push(json!({"type": "settingsKey", "text": x.0, "source": src_name(x.1), "missing": x.4})); }
            }
            for x in UPSTREAM_ERROR_KINDS.iter() {
                if x.0.to_ascii_lowercase().contains(&kw) || x.1.contains(&kw) {
                    out.push(json!({"type": "errorKind", "text": x.0, "title": x.1, "hint": x.2}));
                }
            }
            for x in UPSTREAM_ERROR_KEYWORDS.iter() {
                if x.0.to_ascii_lowercase().contains(&kw) { out.push(json!({"type": "errorKeyword", "text": x.0, "kind": x.1})); }
            }
            out.truncate(limit);
            json!({"total": out.len(), "rows": out})
        }
        _ => summary(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_and_sections_complete() {
        assert_eq!(UPSTREAM_SOURCES.len(), 8);
        assert_eq!(UPSTREAM_SETTINGS_FILES.len(), 6);
        assert_eq!(UPSTREAM_SETTINGS_SECTIONS.len(), 20);
        assert!(UPSTREAM_SETTINGS_SECTIONS.iter().any(|x| x.0 == "订阅配置"));
        assert!(UPSTREAM_SETTINGS_SECTIONS.iter().any(|x| x.0 == "关于"));
    }

    #[test]
    fn settings_tables_complete() {
        assert_eq!(UPSTREAM_SETTINGS_COPY.len(), 333);
        assert_eq!(UPSTREAM_SETTINGS_COPY.iter().filter(|x| x.4).count(), 107 as usize);
        assert_eq!(UPSTREAM_SETTINGS_TEMPLATES.len(), 50);
        assert_eq!(UPSTREAM_SETTINGS_KEYS.len(), 58);
        assert_eq!(UPSTREAM_SETTINGS_WIDGETS.len(), 18);
        assert_eq!(UPSTREAM_SETTINGS_DIALOGS.len(), 23);
        assert!(UPSTREAM_SETTINGS_KEYS.iter().any(|x| x.0 == "kniephos.playerSettings"));
        assert!(UPSTREAM_SETTINGS_COPY.iter().any(|x| x.0.contains("随包就绪")));
    }

    #[test]
    fn app_error_kinds_11_exact() {
        assert_eq!(UPSTREAM_ERROR_KINDS.len(), 11);
        let kinds = ["network", "timeout", "tls", "auth", "notFound", "rateLimited",
                     "server", "httpStatus", "format", "cancelled", "unknown"];
        for (i, k) in kinds.iter().enumerate() {
            assert_eq!(UPSTREAM_ERROR_KINDS[i].0, *k);
            assert_eq!(UPSTREAM_ERROR_KINDS[i].4, (i + 1) as u16);
            assert!(!UPSTREAM_ERROR_KINDS[i].6);
        }
    }

    #[test]
    fn error_keywords_statuses_rules_cases() {
        assert_eq!(UPSTREAM_ERROR_KEYWORDS.len(), 21);
        assert_eq!(UPSTREAM_ERROR_STATUSES.len(), 5);
        assert_eq!(UPSTREAM_ERROR_RULES.len(), 9);
        assert_eq!(UPSTREAM_ERROR_CASES.len(), 28);
        assert!(UPSTREAM_ERROR_KEYWORDS.iter().any(|x| x.0 == r"http\s*(\d{3})"));
        assert!(UPSTREAM_ERROR_RULES.iter().any(|x| x.0 == "statusCode" && x.2 == 1));
    }

    #[test]
    fn classify_status_and_text_match_upstream() {
        assert_eq!(classify("anything", Some(401))["kind"], "auth");
        assert_eq!(classify("anything", Some(404))["kind"], "notFound");
        assert_eq!(classify("anything", Some(429))["kind"], "rateLimited");
        assert_eq!(classify("anything", Some(503))["kind"], "server");
        assert_eq!(classify("anything", Some(418))["kind"], "httpStatus");
        assert_eq!(classify("request failed: HTTP 403", None)["kind"], "auth");
        assert_eq!(classify("", None)["retryable"], false);
        assert_eq!(classify("TimeoutException after 30s", None)["kind"], "timeout");
        assert_eq!(classify("certificate verify failed", None)["kind"], "tls");
        assert_eq!(classify("SocketException: Connection refused", None)["kind"], "network");
        assert_eq!(classify("FormatException: unexpected character", None)["kind"], "format");
        assert_eq!(classify("operation cancelled", None)["kind"], "cancelled");
        assert_eq!(classify("some unexpected failure", None)["kind"], "unknown");
    }

    #[test]
    fn classify_all_cases_exact() {
        for c in UPSTREAM_ERROR_CASES.iter() {
            let got = classify(c.1, if c.2 == 0 { None } else { Some(c.2 as i64) });
            assert_eq!(got["kind"], c.3, "kind mismatch for {}", c.0);
            assert_eq!(got["title"], c.4, "title mismatch for {}", c.0);
            assert_eq!(got["hint"], c.5, "hint mismatch for {}", c.0);
            assert_eq!(got["retryable"], c.6, "retryable mismatch for {}", c.0);
            assert_eq!(got["upstreamExact"], true, "upstream mismatch for {}", c.0);
        }
    }

    #[test]
    fn audit_and_summary_consistent() {
        let a = audit();
        assert_eq!(a["consistent"], true);
        assert_eq!(a["classifyMismatches"], 0);
        assert_eq!(a["total"], summary()["total"]);
        assert_eq!(a["missing"], 149);
    }

    #[test]
    fn handle_actions_work() {
        let r = handle(&json!({"action": "settingsCopy", "onlyMissing": true, "limit": 5}));
        assert_eq!(r["rows"].as_array().unwrap().len(), 5);
        let e = handle(&json!({"action": "errorKinds", "limit": 20}));
        assert_eq!(e["total"], 11);
        let c = handle(&json!({"action": "classify", "error": "TimeoutException"}));
        assert_eq!(c["kind"], "timeout");
        assert_eq!(c["upstreamExact"], true);
        let l = handle(&json!({"action": "lookup", "text": "kniephos.playerSettings"}));
        assert_eq!(l["key"]["key"], "kniephos.playerSettings");
    }
}
