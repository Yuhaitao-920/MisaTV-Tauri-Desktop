//! v3.38 上游全量 UI 文案与存储/控件键契约（594 个 lib/**.dart 精确对照）。
//! 承接 v3.35/336 之后的 829 条剩余中文 UI 真缺口与 34 个剩余键名，
//! 提供分组统计、检索、精确匹配、模板插值、覆盖审计等纯决策规则。
use serde_json::{json, Value};

pub const UPSTREAM_VERSION: &str = "c9abe8faccce";

/// 按上游文件分组的精确 UI 文案目录（group, phrases）。
pub const UPSTREAM_COPY: &[(&str, &[&str])] = &[
    ("main.dart", &[
        "完播延迟清理恢复失败（不影响启动）：$error",
        "局域网接收端点启动失败（不影响启动）：$e",
        "平台层异常",
        "开始退出清理",
        "未捕获异常",
        "未捕获的 Flutter 异常",
        "构建特性: 网盘免登录直链 + 安卓SurfaceView + Windows全屏瞬切",
        "退出清理完成",
    ]),
    ("ui/default_external_player.dart", &[
        "媒体服务器取流失败，改用内置播放器",
        "已在 $playerName 中打开",
        "已在 $playerName 中打开（无痕模式，未记录历史）",
        "未生成（单集或中继未就绪）",
        "正在准备取流地址…",
        "自定义播放器文件不存在：$customPath，回退内置播放器",
        "自定义播放器路径为空，回退内置播放器",
    ]),
    ("ui/flow_receiver.dart", &[
        "对方已取消",
        "本机正在播放，继续会中断当前播放。",
        "本机界面已关闭",
        "流转播放结束后的收尾失败",
        "设备流转接收器已安装",
    ]),
    ("ui/immersive/hero_title_style.dart", &[
        "黑色电影",
    ]),
    ("ui/immersive/immersive_category_page.dart", &[
        "分类加载失败",
        "返回首页",
        "这个分类暂时没有内容",
    ]),
    ("ui/immersive/immersive_favorites_page.dart", &[
        "在影片详情页选择「收藏」即可加入这里",
        "我的收藏",
    ]),
    ("ui/immersive/immersive_history_page.dart", &[
        "从首页或搜索打开一部影片，播放进度会自动记录",
        "已清空观看历史",
    ]),
    ("ui/immersive/immersive_live_page.dart", &[
        "点击播放",
    ]),
    ("ui/immersive/immersive_search_page.dart", &[
        "开始输入",
        "换一个片名，或确认当前源可用",
        "搜索电影、剧集或综艺",
        "正在搜索「$_keyword」…",
        "没有找到「$_keyword」",
        "输入片名，搜索所有可用源",
    ]),
    ("ui/immersive/immersive_shell.dart", &[
        "再按一次返回键退出应用",
        "再按一次返回键退出沉浸观影",
    ]),
    ("ui/immersive/settings/group_about.dart", &[
        "MisaTV · 基于 TVBox / CatVod 生态的本地优先客户端",
        "已经是最新版本（v$kAppVersion）",
        "拼音首字母搜索、遥控器焦点改进、手机协助匹配弹幕和媒体库续播",
        "有新版本会显示更新内容",
    ]),
    ("ui/immersive/settings/group_appearance.dart", &[
        "只影响沉浸观影的首页、搜索、直播、历史、收藏与详情页，播放器不变",
        "在主界面之外打开独立播放器窗口，主界面保持可见",
        "大屏 TV 布局：首页海报轮播、横图卡片、沉浸式详情页；播放器保持不变",
        "常规模式下自动隐藏时，鼠标靠近所选边缘即可唤出",
        "退出沉浸观影模式后生效",
    ]),
    ("ui/immersive/settings/group_content.dart", &[
        "从官方仓库挑选动漫源规则；首页会显示每日新番",
        "多仓 / 单仓订阅的可聚焦选择面板",
        "已导入 $added 条新规则",
        "手机扫码后由电视确认连接；手机提交订阅候选，电视本机预览并确认",
        "无接口地址",
        "未审计",
        "获取 Kazumi 规则仓库失败：$e",
        "规则 $name 下载失败",
        "选一份订阅删除；删除后需要重新导入",
    ]),
    ("ui/immersive/settings/group_data.dart", &[
        "JAR 蜘蛛源用；随包内置",
        "WebDAV / 局域网同步历史、收藏与片头片尾",
        "不写本地日志",
        "从下载目录或应用内旧备份中选择，确认后会覆盖当前数据",
        "从导出目录里选一份备份；会覆盖当前数据",
        "先提交到云端离线下载；未登录、关闭或失败时自动回退 aria2",
        "公共目录 Download/MisaTV · 含明文订阅和网盘 Cookie，请妥善保管",
        "只删除当前档案可见的收藏，受限条目保留",
        "只删除当前档案可见的记录，受限记录保留",
        "增删改服务器请在桌面端完成",
        "导入失败：$e",
        "导出目录里还没有备份文件",
        "已导入 $count 条片头片尾记录",
        "已导出：$path",
        "扫码登录 UC 云盘；其它网盘的 Cookie 登录请在桌面端完成",
        "按地区与类型自动匹配；安装请在桌面端完成",
        "日志目录；导出与查看请在桌面端完成",
        "未登录；支持账号密码（含短信验证）或刷新令牌",
        "此操作不可恢复",
        "清空全部收藏？",
        "清空全部片头片尾记录？",
        "清空全部观看历史？",
        "清空可见的收藏？",
        "清空可见的观看历史？",
        "留空则使用默认目录（应用数据目录/bt）",
        "磁力 / 直链任务队列",
        "网盘与下载",
        "订阅、收藏、历史、播放设置与网盘 Cookie（备份文件为明文）",
        "设置备份已保存到 $path",
        "读取文件失败",
    ]),
    ("ui/immersive/settings/group_features.dart", &[
        "创建、改名、切换成员；儿童档案按分级/搜索/下载限制内容",
        "多 JS 源同时搜索时最多用 3 个 QuickJS 执行器；更占内存，默认关闭",
        "屏蔽 R18 / 成人内容",
        "屏蔽关键词",
        "开启后本机在局域网里可见，对方在播放器里点「流转」即可把当前这一集推过来",
        "开启时必须设置关闭密码；命中关键词的条目与分类会从首页、分类与搜索结果里隐藏",
        "开启自动连播后，播放到 70% 时预存下一集开头（媒体最多 4 MB）。与边播边缓存共用上限，关闭磁盘缓存时仅在内存中预加载。首次开启不限网络。",
        "开启过滤时修改关键词需要验证关闭密码",
        "成员与儿童限制",
        "所有播放都不写入观看历史、不保存断点进度；播放器内仍可对单次播放临时关闭",
        "打开一起看",
        "提前缓存下一集首个分片",
        "搜索结束后保留取数进程 2 分钟，减少再次冷启动；更占内存，默认关闭",
        "未设置 · 默认不占用任何全局热键",
        "调大能减少排队，每只进程约占 16–128 MB 内存",
        "通过 Syncplay 服务器跨网同步播放进度，同一房间的人一起播放 / 暂停 / 拖动",
        "隐私与性能",
    ]),
    ("ui/immersive/settings/group_picture.dart", &[
        "Dart、JVM、Python 的网络都走同一个本机桥",
        "实际生效的上游；跟随系统代理时能看到解析到的地址",
        "画面与网络",
        "留空表示不需要认证",
        "详情页点播放时优先使用的播放器",
    ]),
    ("ui/immersive/settings/group_playback.dart", &[
        "与下一集预加载共用，满后自动清理最久未用的缓存",
        "关闭后立即恢复原始输出，不影响手调音量与静音",
        "兼容更多格式。播放卡顿时可关闭并重启应用，改用系统 ExoPlayer",
        "只对内置 fvp 内核生效：越大起播越稳，代价是更多内存与流量",
        "只清理边播缓存目录，不影响收藏 / 历史 / 订阅",
        "启动时使用的窗口大小",
        "安卓端用 FFmpeg/libmdk 解码，兼容更多编码与封装；关闭回落系统 ExoPlayer",
        "当前占用约 $size。清空后已缓存的分片会重新从网络拉取。",
        "当前线路播放失败时自动尝试下一条；本源都失败后再搜其他源的相同片名",
        "按住画面临时加速，松开恢复原倍速；关闭后长按不变速，遥控器方向键长按连续跳转不受影响",
        "按播放进度分块缓存，回看时优先读盘。大视频也无需一次存下整片。",
        "换页：底部上一页 / 下一页；瀑布：滑到底自动加载下一页",
        "未记忆（自动）",
        "网格：一行多个频道；平铺：一行一个频道，长标题最多两行",
        "越大越抗卡顿，代价是更多内存与流量",
        "重启应用后生效。老电视卡顿可试 720p，降低画面合成负担，片源和解码分辨率不变",
    ]),
    ("ui/immersive/tv_assist_page.dart", &[
        "手机协助中",
        "手机协助中 · $phone",
        "手机协助未启动",
        "返回遥控器导入",
    ]),
    ("ui/immersive/tv_pinyin_keyboard.dart", &[
        "可直接搜索「$query」",
        "拼音 / 首字母搜索",
        "输入拼音后在此选字",
        "输入首字母或全拼选片名，也可逐字选汉字。用 V 代替 Ü",
    ]),
    ("ui/pages/dav_browse_page.dart", &[
        "这个目录里没有可播放的视频",
    ]),
    ("ui/pages/detail_page.dart", &[
        "仍未完成，请换线路或稍后重试。",
        "冷门资源或云端离线可能需要等待一段时间。",
        "加载超时",
        "名称已复制",
        "已加入收藏",
        "已取消加载",
        "已等待 $_elapsed 秒，冷门资源可能需要更久",
        "当前平台没有内置 BT 引擎",
        "未知原因",
        "正在准备磁力播放…",
        "没有详情数据",
        "目标剧集不在当前线路，请手动选择",
        "磁力链接已复制，可交给下载工具",
        "这一集没有可播放地址",
        "链接已复制到剪贴板",
    ]),
    ("ui/pages/downloads_page.dart", &[
        "默认磁力目录",
    ]),
    ("ui/pages/drive_share_page.dart", &[
        "仅本次免登录播放",
        "分享目录较大，仅展示已读取的视频",
        "官网预览",
        "打开官方分享页",
        "播放所选视频",
        "无法打开分享页",
        "无法播放所选视频",
        "未绑定账号，可尝试免登录播放此视频，不会更改设置。",
    ]),
    ("ui/pages/family_profiles_page.dart", &[
        "为避免覆盖原数据，请先由管理员修复或清除该记录。",
        "以确保之后可以验证退出；取消不会改变当前档案。",
        "儿童许可数据损坏，已停用许可管理；",
        "先设置家长密码",
        "启用或切换到儿童档案前，请先在「设置 → 内容过滤」设置关闭密码，",
        "已应用整库清空版本",
        "已恢复所选成员的完整个人备份",
        "已恢复进度包（不含收藏/追剧等完整数据）",
        "无法识别备份中的成员标识，已阻止静默导入",
        "追剧分组缺少原订阅归属，已跳过",
    ]),
    ("ui/pages/favorites_page.dart", &[
        "发现 $found 部收藏有更新",
        "编辑标题与备注",
    ]),
    ("ui/pages/features_page.dart", &[
        "· 暂停视频并收进托盘；沉浸观影模式下不生效",
        "先浏览再选集，迅雷使用官网预览。不会自动转存。",
        "免登录解析夸克 / UC 分享",
        "切换接收流转失败：$e",
        "只读分享，不转存、不写入网盘",
        "多 JS 源同时搜索 / 浏览时最多使用 3 个 QuickJS 执行器，",
        "多个 JAR 源同时搜索时，每个源最多起这么多取数进程。",
        "大文件容易缓冲；接口无保障，随时可能失效。",
        "如果某个 JS 源依赖 local 里的长期状态，切换开关后可能需要重新初始化一次。",
        "已绑定账号时仍优先走账号链路与蜘蛛多线程取流，游客只做兜底。",
        "并行更好：JAR 源多时更快，内存占用上升",
        "开启后本机会在局域网里可见，对方在播放器里点「流转」即可把当前这一集推过来；",
        "开启后每个执行器使用独立的脚本本地存储文件。",
        "开启自动连播后，播放到 70% 时预存下一集开头（媒体最多 4 MB）。与边播边缓存共用上限，关闭磁盘缓存时仅在内存中预加载。首次开启不限网络，可在下载页设置限制。",
        "所有播放都不写入观看历史、不保存断点进度；",
        "接收已关闭，其他设备找不到本机",
        "推送过来会直接开始播放，正在播放时会先询问",
        "搜索 / 浏览结束后保留 JVM 取数进程 2 分钟，减少再次冷启动；",
        "更占内存，默认关闭",
        "最大并行：适合 JAR 源多、内存充裕的机器",
        "最省内存：所有 JAR 请求排队串行，慢但稳",
        "未设置 · 默认不占用任何全局热键，点此选择组合",
        "正在获取…",
        "没绑定网盘账号时，用游客身份直接解析分享并播放；",
        "游客直链按连接限速更狠（单连接可能只有 100KB/s 级），",
        "若对方找不到本机，检查两台设备是否在同一网段，以及防火墙是否放行。",
        "调大能减少排队，但每只进程约占 16–128 MB 内存。",
        "避免所有请求排在一个 isolate 里；更占内存，默认关闭",
        "默认：兼顾内存与并行度",
    ]),
    ("ui/pages/folder_page.dart", &[
        "换一个目录，或稍后再试",
        "目录加载失败",
        "这个目录暂时没有内容",
    ]),
    ("ui/pages/follow_center_page.dart", &[
        "作品已不在收藏中",
        "已切换档案，已取消打开",
        "找不到对应站点，请重新选择站点",
        "追剧数据损坏，已保留原文并停止写回",
        "追剧数据损坏，已保留原文并停止写回；请先恢复备份，避免覆盖。",
    ]),
    ("ui/pages/history_page.dart", &[
        "取流地址已失效，正在重新获取播放地址…",
        "找不到这条记录对应的站点",
        "清空全部历史？",
        "重新获取失败，请回到详情页重新播放",
    ]),
    ("ui/pages/home_page.dart", &[
        "MisaTV 不内置影视源。导入自己的 TVBox 订阅后即可浏览和搜索，也可以直接推送播放链接。",
        "仅搜索当前站点",
        "搜索当前站点",
        "正在加载「$siteName」…",
        "网络较慢或站点无响应，请稍候或切换站点。",
        "这份配置里没有轻量内核可用的 CMS 源",
        "首次使用该 JAR / 加固壳源会自动转换和解包，可能需要几分钟；也可以先切换其他站点。",
    ]),
    ("ui/pages/live_page.dart", &[
        "· EPG 已匹配",
    ]),
    ("ui/pages/live_player_page.dart", &[
        "小窗播放（始终置顶）",
        "窗口置顶（仅本次播放）",
    ]),
    ("ui/pages/media_library_page.dart", &[
        "先填写服务器用户 ID，才能把服务器账号绑定到当前成员",
        "同步已关闭",
        "已绑定当前成员；进度同步保持关闭，需手动开启",
        "已解绑，待发送队列已丢弃",
        "当前列表没有可拉取进度的条目",
        "本地与远端进度不一致，请选择。",
        "登录并保存",
        "请等待扫描结束",
        "需 HTTPS 或本机地址。仅保存令牌，不保存密码。",
    ]),
    ("ui/pages/player/android_video_release.dart", &[
        "Android 开始释放播放控制器",
        "Android 恢复系统界面失败",
        "Android 播放控制器释放完成",
        "Android 播放控制器释放未正常完成",
        "Android 等待原生视图释放",
    ]),
    ("ui/pages/player/assistant_part.dart", &[
        "$_qualitySummary · 暂无其他清晰度",
        "$label设置",
        "$status · 搜索弹幕与显示设置",
        "下一集将在 $remaining 秒后播放",
        "临时 / 无痕会话不保存视频书签",
        "临时 / 无痕会话不保存视频书签。",
        "倒计时到期权限/设置复核未通过",
        "倒计时触发切到下一集 index=$next",
        "刷新取流",
        "固定入口",
        "复制当前线路和清晰度的播放直链",
        "已关闭时间轴预览（保留时间提示与定位）",
        "已关闭暂停简介，恢复原暂停行为",
        "已关闭（保持原暂停行为）",
        "已关闭（保留时间提示与定位）",
        "已切换播放，本次截图已取消",
        "已删除书签",
        "已开启时间轴缩略图预览",
        "已开启暂停时显示简介",
        "已开启（悬停/拖动显示预览图）",
        "已恢复默认按钮与快捷键",
        "已收进「更多」",
        "已改名为「$label」",
        "当前播放内核无法切换字幕",
        "当前时长未知，暂不能添加书签",
        "当前没有可切换的音轨",
        "当前视频或内核不支持",
        "当前视频暂无可复制的播放直链",
        "当前集书签与改名 / 跳转",
        "手势已锁定，轻触显示解锁与退出",
        "把这一集推给局域网内另一台 MisaTV",
        "控制栏按钮（顺序 / 显隐）",
        "播放器还没准备好，暂时无法截图",
        "无法确定当前视频帧尺寸，未写出截图",
        "清晰度 · $label",
        "清晰度 · $label（暂无其他清晰度）",
        "画面比例 / 长按快进倍率 / 音轨 / 下载与无痕",
        "直播不可用",
        "等待按键…",
        "箭头调整组内顺序。手动开启的工具在窄窗也会显示。隐藏清晰度后仍可在「更多」中切换。",
        "请直接按下新的按键（单键）",
    ]),
    ("ui/pages/player/cast_part.dart", &[
        "临时 / 无痕会话不修改倍速记忆",
        "临时 / 无痕会话不写入本剧倍速记忆",
        "取流地址准备失败，请重试一次",
        "外部播放器选集列表生成失败，回退为单集地址",
        "已重置本剧倍速记忆",
        "当前地址无法交给外部播放器",
        "未检测到外部播放器；可在 设置 → 播放 → 自定义第三方播放器 选择任意播放器 exe",
        "用本机播放器打开当前集；多集时会把整份选集列表带过去，可在播放器片单里切集。",
        "自定义播放器可在 设置 → 播放 中添加。",
        "默认音轨",
    ]),
    ("ui/pages/player/danmaku_part.dart", &[
        "主弹幕源未命中，正在扩大搜索…",
        "也可在电视设置的「订阅配置 → 手机协助」配对后，在手机上打开「弹幕匹配」。",
        "关键词不区分大小写；屏蔽只影响当前弹幕层，不会改动拉取到的原始数据。",
        "已找到条目但没有可用弹幕，正在换源重试…",
        "弹幕加载失败，请检查弹幕接口或手动搜索",
        "弹幕密度",
        "每行一个关键词；/正则/ 写法也可",
        "没有找到「$keyword」的弹幕，可在更多 → 弹幕 → 搜索弹幕中手动选择",
        "第 $ep 集未匹配到可用弹幕，可在更多 → 弹幕 → 搜索弹幕中手动选择",
    ]),
    ("ui/pages/player/download_part.dart", &[
        "当前档案限制了下载",
        "还没有可下载的播放地址",
    ]),
    ("ui/pages/player/flow_part.dart", &[
        "Windows 首次收到回包时防火墙会弹窗，需要放行",
        "对方需在「功能 → 接收设备流转」中开启接收",
        "手动添加设备",
        "把当前这一集推到同一局域网的 MisaTV 上继续播。",
        "推送成功后本机会退出播放。",
        "正在查找局域网里的 MisaTV…",
        "流转到其他设备",
        "流转失败：$error",
        "目标设备只要在「功能 → 接收设备流转」里开启接收即可，",
        "若一直找不到：确认两台设备在同一网段；安卓需保持应用在前台；",
        "设备流转启动失败：$e",
        "还没有可流转的播放地址",
    ]),
    ("ui/pages/player/party_part.dart", &[
        "已分享网盘地址；这类地址通常几十分钟后失效，观众打不开时重新播放一次即可",
        "已发起同步，房间成员正在对齐…",
        "已同步到房间进度",
        "房主分享的地址播不了：多半是地址已过期（网盘直链有时效）。",
        "播放地址太长，没能随房间自动分享；请在本页手动发给朋友",
        "正在播放房主分享的地址…",
        "让房主重新播放一次，或自备可播的同一部片。",
    ]),
    ("ui/pages/player/playback_part.dart", &[
        "$base（本资源共用）",
        "仅保存当前视频帧（fvp 桌面），不截控件树",
        "保存到边播缓存目录下的 downloads 文件夹",
        "保存后对本资源所有剧集生效；片头 = 起播直接跳到该秒数，",
        "切换音轨失败：$e",
        "功能中的无痕模式已开启；这里的开关只对本次播放生效",
        "右键双击进度条可清除记录。",
        "右键取片头 / 片尾：请在开头 5 分钟或结尾 5 分钟内点击",
        "已关闭无痕播放",
        "已开启无痕播放：本次不写观看历史",
        "已清除本资源的片头 / 片尾记录",
        "已清除该资源所有剧集的跳过设置",
        "当前时间添加 / 改名 / 跳转 / 删除",
        "当前没有片头 / 片尾记录",
        "当前视频只有一条音轨",
        "悬停/拖动进度条显示时间点预览；关闭后保留时间提示与原定位",
        "按住画面临时加速，松开恢复原倍速。只升不降：普通倍速更高时保持普通倍速。",
        "按封装内顺序列出，语言来自媒体元数据。",
        "控制栏按钮显隐 / 顺序 / 快捷键 / 恢复默认",
        "本次播放不写入观看历史，也不更新断点进度",
        "本资源所有剧集共用该设置（当前值来自「$_skipInheritedFrom」）。",
        "片头设为当前进度",
        "片尾设为当前剩余",
        "离结尾太近，请点在更靠前的位置",
        "自动检测 + 设置中添加的播放器",
        "这个位置等于 0 秒，片头无需跳过",
        "进度条上右键可直接取点：开头 5 分钟算片头，结尾 5 分钟算片尾；",
        "选择多集加入下载队列，重启后可继续",
        "长按加速已关闭；可在“播放设置 → 长按快进倍率”重新开启。",
        "默认关闭，不覆盖原有暂停行为；开启后暂停时展示已有简介/演员",
    ]),
    ("ui/pages/player/subtitle_menu.dart", &[
        "优先简体中文、繁体中文",
        "偏移按成员 + 作品/集/可信版本记忆；仅作用于外挂字幕副本，不改写源字幕；无痕不保存。",
        "加载本地字幕",
        "字幕延迟（毫秒）",
        "当前偏移：$signed ms（正值=字幕推迟）",
        "当前未加载外挂字幕：内嵌/未加载字幕暂不支持偏移",
        "未检测到内嵌字幕",
        "请输入整数毫秒，例如 500 或 -250",
    ]),
    ("ui/pages/player/subtitle_part.dart", &[
        "字幕偏移已在本次生效，但保存失败",
        "字幕偏移已归零",
        "字幕偏移预览失败，请检查字幕文件与存储权限",
        "字幕切换失败，请检查文件或选择其他轨道",
        "字幕已切换，但未能保存选择",
        "无痕会话不保存字幕偏移（本次播放仍生效）",
    ]),
    ("ui/pages/player_page.dart", &[
        "上游 HTTP $upstreamStatus，尝试同集备用清晰度",
        "候选身份校验不一致，请人工确认来源。",
        "历史续播补全选集失败（保持单集）",
        "历史记录未能确认同一集，保留原定位并提示确认",
        "历史记录未能确认同一集，已保留原定位，请确认选集",
        "同时到达多个无法区分的候选，请选择确认或从头播放。",
        "壳内取流也未取到，改走直连（本集不再重试壳内）index=$index",
        "大文件直链读取超时，正在改用壳内取流",
        "所选清晰度无法播放，正在恢复原清晰度",
        "睡眠定时器已到点，播放已暂停",
        "该线路暂无选集",
        "（↑/↓ 调节）",
        "（内核未接受）",
    ]),
    ("ui/pages/search_page.dart", &[
        "$errors 个站点出错",
        "MisaTV 不内置内容源，请先导入你自己的订阅",
        "优先按实际分辨率筛选，无法判断的归入「未知」",
        "命中内容过滤的 $hiddenCount 条已隐藏，可在 设置 → 内容过滤 里调整",
        "已屏蔽 $hidden 条",
        "搜索失败：$e",
        "此清晰度下没有结果",
        "没有匹配的源「$sourceText」，请从列表中选择",
        "试试更短的关键词，或切换搜索站点。",
        "该源没有返回具体原因",
        "输入 @ 可选择站点。",
        "输入片名即可搜索，也可以用 @ 指定站点。",
        "输入片名，或用 @ 切换站点。",
        "这个源搜索失败",
        "这个源没有返回结果",
        "选择其他清晰度，或查看全部结果。",
        "部分站点未返回",
    ]),
    ("ui/pages/settings/common_tiles.dart", &[
        "UC TV 已授权",
        "UC TV 扫码登录",
        "UC TV 授权已保存到本机",
        "手动填写 Cookie",
        "粘贴浏览器 Cookie",
        "网页扫码登录",
    ]),
    ("ui/pages/settings/dialogs.dart", &[
        "127.0.0.1 或代理域名",
        "API 搜索",
        "API 选集",
        "TMDB 封面凭据已保存",
        "XPath 搜索",
        "XPath 选集",
        "· TMDB 凭据无法识别",
        "· TMDB 未配置",
        "两者都关闭时直连（默认）",
        "代价是更多内存与流量；保存后立即应用到当前播放。",
        "代理开启认证时填写",
        "代理自检",
        "使用手动代理",
        "凭据与网盘 Cookie 一样只保存在本机并加密落盘，请勿在多设备共享的电脑上使用。",
        "切换后新磁力任务会下载到新位置，正在播放的任务会停止并需要重新打开。",
        "删除 WebDAV 服务器",
        "勾选参与搜索的内置接口；匹配失败时播放器会自动再查一遍所有接口。",
        "只对内置 fvp 内核生效：预缓冲越大起播越稳，最大缓冲越大越抗卡顿，",
        "只读直连：PROPFIND 列目录，播放经本地 /play 中继注入 Basic 认证。",
        "可指定其它文件夹；切换后新磁力任务会下载到新位置，",
        "已启用 $enabled 个",
        "播放缓冲已更新，当前播放已应用",
        "正在播放的任务会停止并需要重新打开。",
        "正在自检…",
        "用户名（可选）",
        "用户名（无认证可空）",
        "编辑 WebDAV 服务器",
        "请填写有效的代理地址和端口（1-65535）",
        "选择文件夹",
    ]),
    ("ui/pages/settings/font_packs_dialog.dart", &[
        "Hero 标题会按影片的地区与类型自动选择字体和排版；",
        "ダストデビルM（OFL）后点「导入本地」。",
        "下载全部字体包",
        "下载失败：$e",
        "全部为 SIL Open Font License 字体，可免费商用。",
        "删除字体后需重启应用才会彻底释放已加载的字形。",
        "字体不随安装包内置，下载或导入后才生效。",
        "字体包下载完成",
        "已全部安装",
        "当前使用：$custom",
        "当前平台不支持运行时字体扩展。",
        "想要《冰冷热带鱼》那种裂痕明朝体，可从 BOOTH 免费下载",
        "正在下载…",
        "正在连接下载源…",
    ]),
    ("ui/pages/settings/runtime_tiles.dart", &[
        "$base（直连安装目录 runtime，无 userdata 副本）",
        "Yaozhi MPV 扩展安装完成",
        "准备下载",
        "只会删除本机下载的播放器文件，不影响订阅和播放记录。",
    ]),
    ("ui/pages/settings/source_widgets.dart", &[
        "JAR / DEX 源需要 JVM 运行时（设置 → 播放 → JVM 运行时）",
        "TXT / M3U 订阅地址，或直播接口地址",
        "保存后会立即按新地址刷新订阅；失败时保留原地址与原内容",
        "保存失败：$e",
        "停止并关闭",
        "刷新多仓失败：$e",
        "刷新失败：$e",
        "参与搜索：已关闭（点击开启）",
        "参与搜索：已开启（点击关闭）",
        "取消全选",
        "只从当前配置里移除这一条线路，不影响其他内容。",
        "只删除本机保存的直播订阅，不影响源站，也不影响点播订阅。",
        "只删除本机保存的订阅，不影响源站。",
        "多仓子仓的地址由仓库列表决定，不能单独修改",
        "失败时保留原地址与原内容。",
        "已删除 $removed 个失败源",
        "已删除 $removed 个站点；订阅刷新后不会自动恢复",
        "未加载 · 切换时拉取，不会合并其它子仓",
        "本地导入的配置没有订阅地址，只能修改名称",
        "没有其他可移动的点播订阅，请先导入或创建订阅",
        "移动到订阅",
        "编辑订阅配置",
        "订阅地址不能为空",
        "重命名 / 修改地址",
    ]),
    ("ui/pages/settings_page.dart", &[
        "MisaTV 支持 TVBox 和 CatVod 生态，不提供或分发影视内容。",
        "Web 版不写本地日志",
        "v$kAppVersion · 多平台影音播放器",
        "下次启动使用",
        "仅内置播放器：统一到",
        "仅在两次取图间没有新渲染时跳过复制。出现画面异常时请关闭。",
        "从官方仓库导入动漫源规则；首页显示每日新番，点开可按片名搜索",
        "使用系统 ExoPlayer；如部分源放不动可开启",
        "关闭后恢复原始输出，不改变用户音量/静音",
        "关闭回落系统 ExoPlayer。开启后重开播放器即生效，",
        "内置播放器将以独立窗口打开",
        "内置播放器已改为嵌入主界面",
        "凭据经本机系统加密后保存（Windows DPAPI），仅用于蜘蛛源取流；换机备份时请勿泄露。",
        "发送日志失败：$e",
        "只影响沉浸观影的首页、搜索、直播、历史、收藏与详情页，播放器保持不变",
        "回滚失败：$e",
        "在首页继续上次的播放，或从搜索、追片和私人片库找片。",
        "复用未变化的纹理（实验性）",
        "安卓端用 FFmpeg/libmdk 解码，兼容更多编码与封装；",
        "审计中…",
        "审计报告已保存：$path",
        "审计报告已复制到剪贴板",
        "导入配置后在这里切换站点",
        "导出日志失败：$e",
        "已取消导出",
        "已启用 FFmpeg/libmdk 解码，兼容更多编码",
        "已导出运行日志到：$exported",
        "已开启沉浸观影模式",
        "已开启：沉浸观影模式下暂停生效，退出后自动恢复",
        "已记住窗口尺寸",
        "已退出沉浸观影模式",
        "当前 v$kAppVersion · 有新版本会显示更新内容",
        "彻底关闭建议重启 App",
        "恢复渲染默认值",
        "成员、儿童限制、切换与按成员备份",
        "手动搜索弹幕、媒体库续播、共享缓存上限和播放器按钮显隐",
        "拉起系统分享，自己选用哪个应用把日志发出去",
        "按住点播画面临时加速，松开恢复原倍速。仅在所选倍率高于当前倍速时生效。",
        "提示：若某源用系统播放器放不动，可开启本项；",
        "支持 MisaTV 备份与旧版 Win-Box 备份",
        "暂无可发送的日志文件",
        "暂无可导出的日志文件",
        "未记忆：启动时按显示器比例自动计算",
        "本地配置目录",
        "点播时在播放诊断和本地日志中记录渲染、复制和界面耗时。下次播放生效。",
        "自动隐藏后，轻点或上滑底部短条即可展开导航。",
        "若开启后画面异常或闪退，关掉即回落系统播放器。",
        "视频性能统计",
        "视频解码器",
        "请自行配置有权使用的来源，仅用于个人学习与研究。",
        "超出后按更新时间淘汰最旧记录（30–500）",
        "输出纹理尺寸",
        "迅雷已登录",
        "连续失败的源按 15 分钟 / 2 小时 / 24 小时依次冷却；可手动恢复",
        "适用于 Windows 内置 MDK 播放器。更改解码或纹理选项后，请重启应用。",
        "限制输出可降低显存占用，不改变片源。匹配窗口仅在开播时取尺寸，之后全屏可能变模糊。",
        "鼠标左键按住点播画面临时加速，松开恢复原倍速。仅在所选倍率高于当前倍速时生效。",
        "（与下一集预加载共用，满后自动清理最久未用的缓存）",
    ]),
    ("ui/pages/sync_page.dart", &[
        "已导入 $imported 条订阅",
    ]),
    ("ui/pages/video_downloads_page.dart", &[
        "当前有 $_uncertainCacheEntries 项归属待确认条目。",
    ]),
    ("ui/parse_play.dart", &[
        "解析失败：解析接口与网页嗅探都没有找到可播放地址",
    ]),
    ("ui/persistent_playback.dart", &[
        "当前档案无权播放该内容",
        "成员或权限已变化，已取消播放",
        "播放器打开失败",
        "本地副本不可用",
        "本地文件缺失或已移动",
        "来源暂不可用",
    ]),
    ("ui/raw_play.dart", &[
        "原媒体服务器已移除，请到媒体库重新选择",
        "媒体条目标识无效，请到媒体库重新选择",
        "已进入播放器",
    ]),
    ("ui/tv_assist/tv_assist_panel.dart", &[
        "仅接收 XMLTV 节目单；拒绝保留旧节目单。",
        "只会应用到接收时确认的当前视频或剧集。",
        "可能打断当前播放，必须本机确认。",
        "手机协助已结束，旧手机页面不能继续操作。",
        "手机操作",
        "本次配对已过期，旧二维码和手机页面都不能继续操作。",
        "需电视本机确认后才会生效。",
        "预览后新增订阅；拒绝不会覆盖旧配置。",
        "预览新增或替换直播源；拒绝保留旧配置。",
    ]),
    ("ui/tv_detail_page.dart", &[
        "当前只有一个播放线路",
        "找不到该条目所属的站点",
        "拿不到详情（源站可能已失效）",
        "暂无可播放集数",
        "正在准备影片…",
        "正在解析…",
        "还没有导入订阅",
        "这个线路没有返回可播放的集数",
    ]),
    ("ui/widgets/backup_restore_flow.dart", &[
        "备份校验未通过，未导入：$reason",
        "导入备份失败：$e",
        "导入设置备份？",
        "设置备份已导入",
    ]),
    ("ui/widgets/boss_key_dialog.dart", &[
        "回到之前的播放状态与窗口形态（全屏回全屏、小窗回小窗）。",
        "沉浸观影模式下老板键不生效。",
        "老板键已关闭（不再占用任何全局热键）",
        "若提示不可用，说明该组合已被其它软件占用，换一个即可。",
        "默认不占用任何全局热键。选择一个组合后才会生效；",
    ]),
    ("ui/widgets/content_filter_panel.dart", &[
        "· 已设置关闭密码",
        "关键词不区分大小写，会匹配片名、备注、类型、地区、标签与来源名称；",
        "关闭过滤需要输入开启时设置的密码。",
        "分类名（如「伦理片」）命中时会从分类栏隐藏，其内容也不会出现在搜索结果里。",
        "命中关键词的条目与分类会从首页、分类与搜索结果里隐藏",
        "开启时设置关闭密码，关闭过滤必须输入该密码，防止儿童误关；",
        "未设置关键词（当前不会过滤任何内容）",
        "过滤只影响浏览与搜索，收藏和历史记录不会被删除；",
        "；开启「屏蔽 R18 / 成人内容」后生效",
    ]),
    ("ui/widgets/drive_config_sheet.dart", &[
        "Cookie 已失效",
        "更新登录",
        "清除 $name 登录",
    ]),
    ("ui/widgets/drive_cookie_dialog.dart", &[
        "Cookie 未通过登录校验（可能是访客态或已过期），请重新复制",
        "Cookies，复制该域名下的全部 Cookie；也可以从「网络」请求头里",
        "保存前会联网校验登录态；校验失败仍会保存（画质增强不阻断播放）。",
        "保存前会联网校验登录态；校验通过后 Cookie 会同步给订阅里的蜘蛛源。",
        "保存失败: $e",
        "哔哩 Cookie 未通过登录校验，按用户输入原样保存",
        "在浏览器登录 $_domain 后，打开开发者工具（F12）→ 应用 / 存储 →",
        "复制 Cookie 一段。粘贴时支持 a=b; c=d、每行一个 a=b 或带 Cookie: 前缀。",
        "建议包含登录态字段：$_authFields（没有也能播 360P / 480P，",
        "必须包含登录态字段：$_authFields；",
        "手动 Cookie 无法联网校验 provider=$_provider，按原样保存",
        "配上后才能拿高清与大会员画质）；",
    ]),
    ("ui/widgets/drive_login_prompt.dart", &[
        "本机已内置夸克 / UC / 百度 / 115 / 哔哩 / 迅雷 / 光鸭的登录与凭据配置；这条线路暂不支持，请换其他可用线路再试。",
        "请在浏览器登录后复制 Cookie，粘贴到这里保存。",
    ]),
    ("ui/widgets/drive_share_push.dart", &[
        "·免登录",
        "夸克、UC、百度和光鸭可先查看分享目录，迅雷使用官方页面。夸克 / UC 播放可开启「网盘免登录直链」，百度播放需登录。",
        "夸克、UC、百度和光鸭可先查看分享目录，迅雷使用官方页面。未绑定的夸克 / UC 播放时尝试免登录直链，百度播放需登录。",
        "无法读取剪贴板，请手动粘贴",
    ]),
    ("ui/widgets/drive_web_login_dialog.dart", &[
        "光鸭授权响应缺少必要字段（device_code 或 verification_uri）",
        "复制授权链接",
        "尚未检测到真实登录（当前为访客会话），请继续扫码…",
        "已复制光鸭授权链接",
        "已检测到登录，正在等待会话 Cookie 齐全…",
        "暂不支持该网盘的网页登录：$provider",
        "正在刷新网页…",
        "正在打开网页…",
        "正在确认登录状态…",
        "正在获取光鸭登录二维码...",
        "登录超时，请关闭后重试",
        "等待扫码…",
        "网页加载失败",
        "获取光鸭授权码失败：$e",
        "获取光鸭授权码失败：响应格式异常",
        "请完成光鸭官方授权（授权码：$userCode）",
        "读取登录状态失败，重试中…",
    ]),
    ("ui/widgets/family_profiles/family_allowed_works_panel.dart", &[
        "不能越过设备限制、可信分级上限、关键词屏蔽或搜索/下载禁用。",
        "儿童档案不能管理许可；请切换到家长档案后再操作。",
        "同名的其他站点或版本不会继承。",
        "当前档案无效，无法管理许可。",
        "还没有儿童档案；先创建儿童档案后才能配置许可。",
    ]),
    ("ui/widgets/family_profiles/family_backup_picker.dart", &[
        "不会自动套用到其他成员。",
        "也不把确认视为备份完成。",
        "只导出所选档案的个人数据；设备订阅与网盘账号不在其中。",
        "备份只覆盖明确选中的档案，其他档案不受影响。",
        "备份来源为其他档案，不能作为恢复目标",
        "实际文件读写、校验与写入由主程序执行；本界面不读取目录，",
        "导出所选档案",
        "导出档案备份",
        "恢复到哪个档案",
        "恢复到此档案",
        "恢复档案备份",
        "旧版备份只能选择默认档案",
        "旧版备份没有档案标识，只能由你明确选择默认档案，",
        "选择要导出的档案",
    ]),
    ("ui/widgets/family_profiles/family_member_backup_preview.dart", &[
        "已提交给主程序；实际结果以校验与事务写入为准。",
        "未执行：已取消或校验未通过。",
    ]),
    ("ui/widgets/family_profiles/family_member_editor.dart", &[
        "18（不限）",
        "仅对已获可信分级的条目生效；缺失分级不当作通过。",
        "保存修改",
        "保存后由主程序写入并刷新档案列表。",
        "保存时会要求家长验证；尚未设置家长保护密码，主程序会先引导设置密码。",
        "保存时会要求家长验证；验证取消或失败不会改变任何档案。",
        "儿童只能看到分级与权限允许的内容；离开儿童档案、放宽限制或修改受保护项目需要家长验证。",
        "允许的最高分级",
        "全年龄",
        "关闭后下载入口不展示受限内容。",
        "关闭后搜索入口不展示任何受限内容。",
        "创建档案",
        "当前身份或档案状态不允许该操作，保存已停用。",
        "新建家庭档案",
        "新档案有独立的收藏、历史、书签与偏好，不会复制当前档案的数据。",
        "编辑会保留档案标识；重名档案靠头像与附加标识区分。",
        "设备已关闭下载，成员设置不会放宽。",
        "设备已关闭搜索，成员设置不会放宽。",
        "设备限制是下限，成员设置只能更严；无可信分级的内容一律视为不可见。",
        "默认档案可以改名或更换头像，但不能取消默认，也不能删除。",
    ]),
    ("ui/widgets/family_profiles/family_profiles_panel.dart", &[
        "切换会要求家长验证。",
        "导入未进行：已取消或未通过家长验证。",
        "导出未进行：已取消或未通过家长验证。",
        "导出本档案",
        "导出档案备份…",
        "尚未设置家长保护密码。创建成人档案、放宽限制与导入备份会要求验证，",
        "尚未设置家长保护密码。离开儿童档案或放宽限制会要求验证；",
        "已保存「$name」的修改。",
        "已保存新档案「$name」。",
        "当前档案无效：找不到活动档案，已停用切换与编辑。",
        "收藏、历史、书签、偏好与本地统计属于个人；",
        "未切换：已取消或未通过家长验证。",
        "设备订阅、网盘账号和下载文件的访问须另外授权。",
        "设备限制更严，个人设置不会放宽。",
        "请先在内容过滤中设置关闭密码。",
        "请先设置密码，避免无法离开儿童档案。",
    ]),
    ("ui/widgets/follow_center/follow_calendar_view.dart", &[
        "当天暂无更新",
        "暂无排期 · 暂无剧集信息",
    ]),
    ("ui/widgets/follow_center/follow_center.dart", &[
        "刷新中…",
        "刷新失败，请稍后重试",
        "剧集已变化，无法撤销",
        "可以切换到其他分类，或把作品移动到这个分组。",
        "在详情页收藏想看的作品后，就会出现在追剧中心。",
        "完成多选",
        "已保存 · 已创建分组「$name」",
        "已保存 · 已标记「$label」为已看",
        "已保存 · 已标记「$label」为未看",
        "已保存 · 已重命名分组为「$name」",
        "打开播放失败，请重试",
        "换个关键词试试，或清空搜索查看全部作品。",
        "操作失败：$error",
        "没有可撤销的操作",
        "没有找到匹配的作品",
        "还没有收藏作品",
        "这个分类下还没有作品",
    ]),
    ("ui/widgets/follow_center/follow_panels.dart", &[
        "批量选择",
        "新建分组…",
        "暂无可信剧集信息，可在详情页查看",
        "最多 $kFollowGroupNameMaxLength 个字；名称不能为空或与已有分组重复。",
        "未命名剧集",
        "特别篇不计入正片进度与更新；身份待确认的剧集不会自动续看。",
        "确定删除分组「$groupName」吗？",
        "退出批量",
    ]),
    ("ui/widgets/follow_center/follow_work_card.dart", &[
        "上次看到",
        "多条进度",
        "尚未观看",
        "打开中…",
    ]),
    ("ui/widgets/import_sheet.dart", &[
        "TVBox 订阅、CMS 采集接口或直播源 .m3u/.txt",
        "变更数量以当前点播订阅为基准；确认后才写入本地，取消不会改动现有配置。",
        "导入后仅加载第一个子仓；其余子仓切换时才拉取，不会合并全部站点。",
        "导入本地配置目录",
        "开始导入",
        "本地 $script 源",
        "本地包导入失败：$e",
        "本地导入失败：$e",
        "直播订阅与点播订阅分开保存、分开切换。",
        "确认后才写入本地，取消不会改动现有配置。",
    ]),
    ("ui/widgets/live_catchup_sheet.dart", &[
        "没有节目单数据",
    ]),
    ("ui/widgets/media_library/local_media_playback.dart", &[
        "无法播放该条目",
        "无法确认季集编号，请先修正条目信息",
        "档案已切换，请重新选择",
    ]),
    ("ui/widgets/media_library/media_library_panel.dart", &[
        "按库内稳定身份播放；路径与标题不作为身份。",
        "权限失效或目录离线不会清空已有索引。",
        "还没有索引到视频。选择目录后开始扫描，",
        "重命名或校正",
    ]),
    ("ui/widgets/name_input_dialog.dart", &[
        "创建并导入",
        "源会从当前订阅移除，并记录删除墓碑，订阅刷新后不会复活。",
    ]),
    ("ui/widgets/offline_download/cache_entry_tile.dart", &[
        "不可保留",
        "仅分片/部分",
        "删除此缓存条目",
    ]),
    ("ui/widgets/offline_download/offline_record_tile.dart", &[
        "保留此下载",
        "修复 / 重新下载",
        "重新授权 / 刷新来源",
    ]),
    ("ui/widgets/offline_download/prefetch_controls.dart", &[
        "播放与预加载共用上限",
    ]),
    ("ui/widgets/play_diagnosis_panel.dart", &[
        "展开详情",
        "已取消：用户取消了本次播放请求（$elapsed）",
        "已复制脱敏报告",
        "已清空本次诊断",
        "按原速播放时，屏幕刷新率与片源帧率不成整数倍，移动镜头可能不均匀。",
        "播放中缓冲：未发生",
        "播放中缓冲：观测中（仍在播放，未能观测完整）",
        "播放中缓冲：观测中（未能观测完整）",
        "收起脱敏预览",
        "收起详情",
        "无有效样本",
        "无痕 / 临时会话只提供即时提示：不记录本次播放诊断，不进入近期统计，也不生成可复制报告。",
        "无痕会话不生成可复制报告",
        "未卡住：本次播放成功起播（$elapsed）",
        "未知环节",
        "渲染次数不等于屏幕实际显示帧数。",
        "耗时未知",
        "首帧：已观测到真实首帧",
        "首帧：未知（无法测量）",
        "首帧：未观测到真实首帧（仅初始化完成）",
    ]),
    ("ui/widgets/player_key_help.dart", &[
        "上一台 / 下一台",
        "上下进入进度条，向下选弹幕等工具，左右快进快退或切换按钮",
        "呼出频道面板（选台）",
        "控制栏内移动焦点；进度条上左右 = ±10 秒",
        "播放 / 暂停 / 上一集 / 下一集 / 快进 / 快退",
        "播放 / 暂停 / 停止",
        "播放 / 暂停并唤出控制栏",
        "播放器按键",
        "直播播放器按键",
        "聚合面板（选集 / 线路 / 比例 / 音轨 / 字幕 / 弹幕 / 倍速 / 跳过 / 设置）",
        "聚合面板（频道 / 线路 / 音量 / 静音 / 按键提示）",
        "菜单键",
        "输入频道号换台",
        "逐层关闭面板，再退出",
        "音量 / 静音",
    ]),
    ("ui/widgets/player_overlay_settings.dart", &[
        "勾选要显示的指标；播放器里的「详情」可随时开关，长按再次打开这里。",
    ]),
    ("ui/widgets/poster_card.dart", &[
        "另有 $count 个源",
    ]),
    ("ui/widgets/repo_picker.dart", &[
        "切换失败：$e",
        "未加载 · 切换时拉取",
    ]),
    ("ui/widgets/source_picker.dart", &[
        "先导入一份 TVBox 订阅配置",
    ]),
    ("ui/widgets/special_thanks.dart", &[
        "开发过程中提供了大量帮助的 AI · 排名不分先后",
        "打不开链接：$e",
        "打开 AI 官网失败：$e",
        "打开贡献者主页失败：$e",
        "系统没有可用的浏览器",
    ]),
    ("ui/widgets/subtitle_panel.dart", &[
        "· 整片",
        "疑似摘要",
    ]),
    ("ui/widgets/update_dialog.dart", &[
        "下载完成，请选择「安装更新」，并在系统安装器中确认。",
        "下载更新包失败：$e",
        "可重试，或用「网盘下载」手动获取。",
        "已下载到 $savedPath",
        "打开下载地址失败：$e",
        "打开发布页",
        "打开更新包失败：$e",
        "本次发布没有填写更新说明。",
        "正在打开…",
    ]),
    ("ui/widgets/video_download_dialog.dart", &[
        "下载复用播放时的同一条中继链路；关掉弹窗会转入后台继续下载。",
        "完整性校验通过（SHA-256 已记录）",
        "文件保存在边播缓存目录下的 downloads 文件夹，可在 设置 → 下载管理 中暂停 / 继续 / 删除。",
    ]),
    ("ui/widgets/viewing_stats/viewing_stats_page.dart", &[
        "只统计实际播放经过的时间（单调时钟）；暂停、缓冲、拖动本身、",
        "开始播放后，实际观看时间会按本地日期计入这里。",
        "换一个年份，或继续观看后刷新。",
        "无痕会话的观看时间不会被统计，也不会出现在报告中。",
        "无痕播放不留记录",
        "最后位置反推全年。",
        "统计起点：该年份没有可计入的事件",
        "记录不足 1 分钟，分布仅供参考。",
        "该年份没有可统计的记录",
        "闲置与无痕不计入，倍速按真实时间计。旧历史不足时不按片长或",
    ]),
    ("ui/widgets/watch_party_panel.dart", &[
        "共享播放",
        "创建一起看房间",
        "创建房间失败：$e",
    ]),
    ("ui/widgets/web_sniffer.dart", &[
        "WebView2 响应监听不可用，继续页面扫描",
        "播放器提示资源不可用",
        "显示网页（暂停自动关闭）",
        "正在加载播放器页面…",
        "正在网页嗅探",
        "继续嗅探中…",
        "网页已打开，可手动完成页面上的确认",
        "解析页打开失败",
        "隐藏网页（延长 30 秒）",
    ]),
    ("ui/widgets/xunlei_login_dialog.dart", &[
        "也可以从 OpenList 等工具导出。",
        "会直接进入短信验证码流程。",
        "刷新令牌登录不需要密码与短信验证。可在已登录迅雷的机器上抓包",
        "已验证，重试",
        "接收短信验证码的手机号（不带 +86）",
        "收不到短信时，可在应用内完成安全验证后自动重新登录。",
        "登录中…",
        "登录后磁力会先提交到迅雷云盘离线下载；账号密码登录若触发安全验证，",
        "登录失败：$e",
        "登录迅雷云盘",
        "请填写接收验证码的手机号",
        "请输入短信验证码完成登录。",
        "账号密码登录触发了迅雷安全验证",
        "重新发送",
        "验证中…",
        "验证并登录",
        "验证码校验失败：$e",
    ]),
    ("ui/widgets/xunlei_share_view.dart", &[
        "由迅雷官网验证和预览",
        "目录已变化，请重新读取选集",
        "请使用右上角按钮在迅雷官方分享页查看",
        "请先在迅雷页面打开包含视频的文件夹",
        "读取当前目录选集",
        "迅雷云盘 · 当前目录",
        "返回迅雷网页",
    ]),
    ("ui/widgets/xunlei_verify_dialog.dart", &[
        "在迅雷验证页完成短信/安全验证后，会自动回到登录流程。",
    ]),
];

/// 上游存储键 / 控件键 / 导出文件名目录（key, source, kind）。
pub const UPSTREAM_KEYS: &[(&str, &str, &str)] = &[
    (".kniephos-libs-v2", "services/py_spider/py_runtime.dart", "runtime-marker"),
    ("MisaTV-updater", "services/update/update_download_io.dart", "user-agent"),
    ("NewWexFnw_preferences", "services/jar_spider/spider_env.dart", "spider-prefs"),
    ("Wex_GuangYa_Cache", "services/jar_spider/spider_env.dart", "cache-dir"),
    ("__kniephos_login_style", "ui/widgets/drive_web_login_dialog.dart", "web-login-style"),
    ("clear-stream-cache", "ui/pages/video_downloads_page.dart", "widget-key"),
    ("compress-stream-cache", "ui/pages/video_downloads_page.dart", "widget-key"),
    ("device-cache-scope", "ui/pages/video_downloads_page.dart", "widget-key"),
    ("device-clear-stream-cache", "ui/pages/video_downloads_page.dart", "widget-key"),
    ("device-compress-stream-cache", "ui/pages/video_downloads_page.dart", "widget-key"),
    ("download-cache-quota", "ui/widgets/offline_download/prefetch_controls.dart", "widget-key"),
    ("follow-pref-autoarchive", "ui/widgets/follow_center/follow_panels.dart", "widget-key"),
    ("follow-pref-automark", "ui/widgets/follow_center/follow_panels.dart", "widget-key"),
    ("follow-prefs", "ui/widgets/follow_center/follow_center.dart", "widget-key"),
    ("follow-prefs-close", "ui/widgets/follow_center/follow_panels.dart", "widget-key"),
    ("js_cache", "services/js_spider/js_spider.dart", "cache-dir"),
    ("jvm_cache", "services/jar_spider/jar_spider.dart", "cache-dir"),
    ("misa-boss-key", "services/boss_key/boss_key_service.dart", "hotkey-id"),
    ("misatv-export.txt", "services/file_dialog_service_io.dart", "export-file"),
    ("misatv-merged.json", "ui/pages/settings/dialogs.dart", "export-file"),
    ("misatv-skip-segments.json", "ui/immersive/settings/group_data.dart", "export-file"),
    ("misatv-source-audit.txt", "ui/immersive/settings/group_data.dart", "export-file"),
    ("misatv.member.backup", "services/family_profiles/member_backup.dart", "backup-format"),
    ("misatv_playback_in_use", "services/playback/playback_in_use_storage_io.dart", "storage-key"),
    ("preferences.autoArchiveEnded", "services/follow_center/follow_book.dart", "preference"),
    ("preferences.autoMarkWatched", "services/follow_center/follow_book.dart", "preference"),
    ("preferences.updatedAt", "services/follow_center/follow_book.dart", "preference"),
    ("prefetch-space-limit", "ui/widgets/offline_download/prefetch_controls.dart", "widget-key"),
    ("prefetch-traffic-limit", "ui/widgets/offline_download/prefetch_controls.dart", "widget-key"),
    ("prefetch-wifi-only", "ui/widgets/offline_download/prefetch_controls.dart", "widget-key"),
    ("python_cache", "services/py_spider/py_spider.dart", "cache-dir"),
    ("shortcut-restore-defaults", "ui/pages/player/assistant_part.dart", "widget-key"),
    ("source_quality_prefs_v1", "services/matching/source_ranking.dart", "storage-key"),
    ("tvbox-ext", "services/jar_spider/spider_env.dart", "spider-env"),
];


pub fn total_copy() -> usize {
    UPSTREAM_COPY.iter().map(|(_, v)| v.len()).sum()
}

pub fn group_stats() -> Value {
    let groups: Vec<Value> = UPSTREAM_COPY
        .iter()
        .map(|(file, phrases)| json!({"file": file, "count": phrases.len()}))
        .collect();
    json!({
        "upstream": UPSTREAM_VERSION,
        "groups": UPSTREAM_COPY.len(),
        "phrases": total_copy(),
        "keys": UPSTREAM_KEYS.len(),
        "byGroup": groups,
    })
}

pub fn copy_of(file: &str) -> Value {
    let found = UPSTREAM_COPY.iter().find(|(f, _)| *f == file);
    match found {
        Some((f, phrases)) => json!({"file": f, "count": phrases.len(), "items": phrases}),
        None => json!({"file": file, "count": 0, "items": []}),
    }
}

pub fn search_copy(query: &str, limit: usize) -> Value {
    let q = query.trim().to_lowercase();
    let mut items: Vec<Value> = Vec::new();
    for (file, phrases) in UPSTREAM_COPY {
        for text in *phrases {
            if q.is_empty() || text.to_lowercase().contains(&q) || file.to_lowercase().contains(&q) {
                items.push(json!({"file": file, "text": text}));
            }
        }
    }
    let total = items.len();
    let cap = if limit == 0 { 200 } else { limit.min(1000) };
    items.truncate(cap);
    json!({"query": query, "total": total, "limit": cap, "items": items})
}

pub fn exact_copy(text: &str) -> bool {
    UPSTREAM_COPY.iter().any(|(_, phrases)| phrases.contains(&text))
}

pub fn keys_of(query: &str) -> Value {
    let q = query.trim().to_lowercase();
    let items: Vec<Value> = UPSTREAM_KEYS
        .iter()
        .filter(|(k, f, kind)| {
            q.is_empty()
                || k.to_lowercase().contains(&q)
                || f.to_lowercase().contains(&q)
                || kind.to_lowercase().contains(&q)
        })
        .map(|(k, f, kind)| json!({"key": k, "source": f, "kind": kind}))
        .collect();
    json!({"query": query, "total": items.len(), "items": items})
}

/// 上游 Dart `$var` / `${var}` 模板变量名提取，按出现顺序去重。
pub fn template_vars(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' && i + 1 < bytes.len() {
            let rest = &text[i + 1..];
            let name: String = if rest.starts_with('{') {
                rest[1..].split('}').next().unwrap_or("").to_string()
            } else {
                rest.chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect()
            };
            if !name.is_empty()
                && name.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
                && !out.contains(&name)
            {
                out.push(name);
            }
        }
        i += 1;
    }
    out
}

/// 按上游插值口径渲染文案；缺失变量保持原占位符不变。
pub fn interpolate(template: &str, vars: &Value) -> String {
    let mut out = template.to_string();
    for name in template_vars(template) {
        if let Some(v) = vars.get(&name) {
            let replacement = match v {
                Value::String(s) => s.clone(),
                Value::Null => String::new(),
                other => other.to_string(),
            };
            out = out.replace(&format!("${{{}}}", name), &replacement);
            out = out.replace(&format!("${}", name), &replacement);
        }
    }
    out
}

/// 对照任意语料，统计仍缺失的上游文案与键名。
pub fn audit_corpus(corpus: &str) -> Value {
    let miss_copy: Vec<&str> = UPSTREAM_COPY
        .iter()
        .flat_map(|(_, v)| v.iter().copied())
        .filter(|s| !corpus.contains(s))
        .collect();
    let miss_keys: Vec<&str> = UPSTREAM_KEYS
        .iter()
        .filter(|(k, _, _)| !corpus.contains(*k))
        .map(|(k, _, _)| *k)
        .collect();
    json!({
        "totalCopy": total_copy(),
        "missingCopy": miss_copy.len(),
        "missingCopyItems": miss_copy,
        "totalKeys": UPSTREAM_KEYS.len(),
        "missingKeys": miss_keys.len(),
        "missingKeyItems": miss_keys,
    })
}

pub fn handle(q: &Value) -> Value {
    let op = q.get("op").and_then(Value::as_str).unwrap_or("stats");
    let query = q.get("query").and_then(Value::as_str).unwrap_or("");
    let limit = q.get("limit").and_then(Value::as_u64).unwrap_or(200) as usize;
    match op {
        "stats" => group_stats(),
        "group" => copy_of(q.get("file").and_then(Value::as_str).unwrap_or("")),
        "search" => search_copy(query, limit),
        "exact" => json!({"text": query, "matched": exact_copy(query)}),
        "keys" => keys_of(query),
        "interpolate" => {
            let vars = q.get("vars").cloned().unwrap_or_else(|| json!({}));
            json!({
                "template": query,
                "vars": vars,
                "rendered": interpolate(query, &vars),
            })
        }
        "audit" => audit_corpus(q.get("corpus").and_then(Value::as_str).unwrap_or("")),
        _ => json!({"error": format!("unknown op: {op}")}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_full_and_unique() {
        assert_eq!(UPSTREAM_COPY.len(), 99);
        assert_eq!(total_copy(), 829);
        let mut seen = std::collections::HashSet::new();
        for (_, phrases) in UPSTREAM_COPY {
            for p in *phrases {
                assert!(seen.insert(*p), "duplicate phrase: {p}");
            }
        }
    }

    #[test]
    fn keys_are_unique_and_nonempty() {
        assert_eq!(UPSTREAM_KEYS.len(), 34);
        let mut seen = std::collections::HashSet::new();
        for (k, f, kind) in UPSTREAM_KEYS {
            assert!(!k.is_empty() && !f.is_empty() && !kind.is_empty());
            assert!(seen.insert(*k), "duplicate key: {k}");
        }
    }

    #[test]
    fn group_stats_matches_catalog() {
        let s = group_stats();
        assert_eq!(s["groups"], 99);
        assert_eq!(s["phrases"], 829);
        assert_eq!(s["keys"], 34);
        assert_eq!(s["upstream"], "c9abe8faccce");
    }

    #[test]
    fn copy_of_known_and_unknown_file() {
        let r = copy_of("ui/pages/settings_page.dart");
        assert_eq!(r["count"], 58);
        assert_eq!(copy_of("missing.dart")["count"], 0);
    }

    #[test]
    fn search_copy_filters_and_caps() {
        let r = search_copy("清空全部观看历史", 10);
        assert!(r["total"].as_u64().unwrap() >= 1);
        assert!(r["items"].as_array().unwrap().len() <= 10);
        assert_eq!(search_copy("", 5)["items"].as_array().unwrap().len(), 5);
    }

    #[test]
    fn exact_copy_checks_precision() {
        assert!(exact_copy("已清空观看历史"));
        assert!(exact_copy("再按一次返回键退出应用"));
        assert!(!exact_copy("完全不存在的上游文案"));
    }

    #[test]
    fn keys_of_filters_by_kind() {
        let all = keys_of("");
        assert_eq!(all["total"], 34);
        let w = keys_of("widget-key");
        assert!(w["total"].as_u64().unwrap() >= 10);
        assert!(keys_of("misa-boss-key")["total"].as_u64().unwrap() >= 1);
    }

    #[test]
    fn template_vars_and_interpolate() {
        assert_eq!(template_vars("已在 $playerName 中打开（${mode}）"), vec!["playerName", "mode"]);
        let out = interpolate(
            "下一集将在 $remaining 秒后播放",
            &json!({"remaining": 5}),
        );
        assert_eq!(out, "下一集将在 5 秒后播放");
        assert_eq!(interpolate("未设置 $unknown", &json!({})), "未设置 $unknown");
    }

    #[test]
    fn audit_corpus_reports_missing() {
        let r = audit_corpus("已清空观看历史 misa-boss-key");
        assert_eq!(r["totalCopy"], 829);
        assert_eq!(r["missingCopy"], 828);
        assert_eq!(r["missingKeys"], 33);
        let all = audit_corpus("");
        assert_eq!(all["missingCopy"], 829);
        assert_eq!(all["missingKeys"], 34);
    }

    #[test]
    fn handle_dispatches_all_ops() {
        assert_eq!(handle(&json!({"op": "stats"}))["phrases"], 829);
        assert_eq!(handle(&json!({"op": "group", "file": "ui/pages/detail_page.dart"}))["count"], 15);
        assert!(handle(&json!({"op": "exact", "query": "已清空观看历史"}))["matched"].as_bool().unwrap());
        assert_eq!(handle(&json!({"op": "keys"}))["total"], 34);
        assert_eq!(handle(&json!({"op": "interpolate", "query": "已导入 $count 条", "vars": {"count": 7}}))["rendered"], "已导入 7 条");
        assert_eq!(handle(&json!({"op": "audit", "corpus": ""}))["missingCopy"], 829);
        assert!(handle(&json!({"op": "unknown"})).get("error").is_some());
    }
}

