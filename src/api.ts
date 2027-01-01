import { invoke } from '@tauri-apps/api/core';
import { parseQualityChoices, variantName } from './quality-rules';
import { classifyWebMedia, type WebMediaKind } from './web-media';
import { parseSidecars, sortSidecars, type SubtitleSidecar } from './subtitle-sidecar';
import { hymsResolve, showHymsCaptcha } from './hyms-captcha';
import { defaultDownloadSettings } from './prefetch-settings';

// 供外部（播放器清晰度切换）复用；types 层只导出类型，避免运行期循环依赖。
export type { EpisodeQualities } from './quality-rules';
export type { SubtitleSidecar } from './subtitle-sidecar';
export { variantName };

export interface SiteConfig {
  key: string;
  name: string;
  api: string;
  searchable: boolean;
  enabled: boolean;
  filterable: boolean;
  siteType?: number;
  ext?: string;
  indexs?: boolean;
  click?: string;
  playUrl?: string;
  jar?: string;
  timeout?: number;
  style?: string;
  homePage?: string;
}

export interface Vod {
  id: string;
  name: string;
  cover?: string | null;
  remarks?: string | null;
  year?: string | null;
  area?: string | null;
  actor?: string | null;
  director?: string | null;
  content?: string | null;
  playFrom?: string | null;
  playUrl?: string | null;
  typeId?: string | null;
  typeName?: string | null;
  source?: string | null;
  /** TVBox `vod_tag=1|folder`：分类文件夹 */
  tag?: string | null;
  /** TVBox 配置中心操作项 */
  action?: string | null;
  /** detailContent.folders 子目录 */
  folders?: Vod[] | null;
  /** 跨源同片计数 */
  sameFromOtherSources?: number;
}

export interface LiveChannel {
  name: string;
  url: string;
  group?: string | null;
  /** #EXTINF http-user-agent，聚合源 live.php 需此 UA 才 302 到真实流 */
  ua?: string;
  /** #EXTINF http-referer */
  referer?: string;
  /** #EXTINF http-origin */
  origin?: string;
  /** #EXTINF catchup-source（对齐上游 LiveChannel.catchupSource） */
  catchupSource?: string;
  /** #EXTINF catchup / catchup-type（对齐上游 LiveChannel.catchupType） */
  catchupType?: string;
  /** #EXTINF tvg-id（对齐上游 EpgChannelRef.tvgId） */
  tvgId?: string;
  /** #EXTINF tvg-name */
  tvgName?: string;
  /** #EXTINF 频道专属 EPG 地址 */
  epg?: string;
  epgTimeZone?: string;
}

export interface VodCategory {
  id: string;
  name: string;
}

export interface VodList {
  list: Vod[];
  categories: VodCategory[];
  page: number;
  pageCount: number;
}

/** 结构化网络代理配置（对齐上游 core/net/proxy_config.dart）。 */
export interface ProxyConfig {
  enabled: boolean;
  followSystem: boolean;
  type: 'http' | 'socks5';
  host: string;
  port: number;
  username: string;
  password: string;
}

export interface ProxyStatus {
  configured: ProxyConfig;
  effective: ProxyConfig | null;
  summary: string;
  bridgePort: number | null;
}

export interface AppSettings {
  progressMemory: boolean;
  autoPlay: boolean;
  immersiveMode: boolean;
  danmakuEnabled: boolean;
  danmakuSize: number;
  danmakuOpacity: number;
  player: string;
  aspectRatio: string;
  /** Windows 渲染偏好（对齐上游 models/windows_render.dart） */
  windowsDecoder?: string;
  textureLimit?: string;
  defaultRate: number;
  homeColumns: number;
  /** 功能页：接收其他设备流转（对齐上游 flowReceiveEnabled） */
  flowReceiveEnabled?: boolean;
  /** 功能页：内容过滤开关（对齐上游 contentFilter.enabled） */
  contentFilterEnabled?: boolean;
  /** 内容过滤屏蔽词（对齐上游 contentFilter.keywords）：null = 沿用默认词，[] = 不过滤任何内容 */
  contentFilterKeywords?: string[] | null;
  /** 内容过滤关闭密码摘要 `salt:sha256`（对齐上游 contentFilter.passwordHash）；空串 = 未设置 */
  contentFilterPasswordHash?: string;
  /** 无痕模式：播放不写观看历史/断点（对齐上游 playerSettings.incognito） */
  incognito?: boolean;
  /** 老板键：空串表示未设置，不占用全局热键 */
  bossKey?: string;
  /** 主题色索引（对齐上游 accentPalette） */
  accentIndex?: number;
  /** 台词轮换（沉浸观影） */
  immersiveSubtitleCycle?: boolean;
  /** 沉浸观影每行集数 */
  immersiveLineWrap?: string;
  /** 自动换线 */
  autoLineSwitch?: boolean;
  /** 去广告 */
  adSkip?: boolean;
  /** 起播预缓冲秒数 */
  bufferMinSec?: number;
  /** 最大预缓冲秒数 */
  bufferMaxSec?: number;
  /** 边播缓存 */
  edgeCache?: boolean;

  // ==== 设置页「播放与外观」按上游 1:1 补齐（v2.30）====
  /** 主题模式：跟随系统 / 浅色 / 深色（与 AppState.theme 同步） */
  themeMode?: 'system' | 'light' | 'dark';
  /** 底部条模式：常驻 / 自动隐藏 */
  bottomBarMode?: 'fixed' | 'auto';
  /** 导航栏位置（对齐上游 NavBarPosition）：bottom / left / right */
  navBarPosition?: 'bottom' | 'left' | 'right';
  /** 横条大小：紧凑 / 标准 / 较大 / 超大 */
  barSize?: 'compact' | 'standard' | 'large' | 'xlarge';
  /** 内置播放器独立窗口 */
  playerStandalone?: boolean;
  /** 分类浏览方式：换页 / 瀑布 */
  categoryBrowse?: 'page' | 'waterfall';
  /** 首页每行封面：auto / 4 / 5 / 6 / 7 / 8 */
  homeCoverCount?: string;
  /** 直播页布局：网格 / 平铺 */
  liveLayout?: 'grid' | 'flat';
  /** 播放时自动横屏 */
  autoLandscape?: boolean;
  /** 允许拖动小窗 */
  miniWindowDrag?: boolean;
  /** 历史保留条数（30-500） */
  historyLimit?: number;
  /** 鼠标移动唤出控制栏 */
  hoverControls?: boolean;
  /** 缓存容量上限 MB */
  cacheLimitMb?: number;
  /** 自定义第三方播放器路径（空串=未添加） */
  thirdPartyPlayer?: string;
  /** 下载后端：只用 aria2 / 优先迅雷云盘 */
  downloadBackend?: 'aria2' | 'thunder';
  /** 磁力优先使用迅雷云盘 */
  magnetPreferThunder?: boolean;
  /** 磁力下载位置（空串=默认应用数据目录/bt） */
  magnetDir?: string;
  /** 网络代理模式（旧字段，仅兼容迁移） */
  networkProxy?: string;
  /** 结构化网络代理配置（对齐上游 ProxyConfig） */
  proxy?: ProxyConfig;
  /** 弹幕屏蔽词（对齐上游 DanmakuSettings.blockWords） */
  danmakuBlockWords?: string[];
  /** asrt 字幕 token */
  asrtToken?: string;
  /** 自定义字幕 API 模板 */
  customSubApi?: string;
  /** XMLTV EPG 节目单地址（对齐上游 live/epg_service.dart） */
  epgUrl?: string;
  /** 弹幕字号（像素） */
  danmakuFontSize?: number;
  /** 弹幕屏占比 */
  danmakuArea?: number;
  /** 弹幕速度 */
  danmakuSpeed?: number;
  /** 弹幕偏移秒数 */
  danmakuOffset?: number;
  /** 弹幕接口启用数量 */
  danmakuApiCount?: number;
  /** Yaozhi MPV 扩展是否已下载 */
  mpvExtInstalled?: boolean;
  /** 长按画面快进倍率：0=关闭，档位见 HOLD_RATE_CHOICES，默认 1.5（对齐上游 holdToSpeedRate） */
  holdToSpeedRate?: number;
  // ==== 对齐上游 1.7.0 播放工具 ====
  /** 音量标准化（对齐上游 audioLoudness） */
  loudnessNormalize?: boolean;
  /** 时间轴预览（对齐上游 timelinePreview） */
  timelinePreview?: boolean;
  /** 内嵌字幕优先 */
  embeddedSubtitle?: boolean;
  /** 连播预取下一集连接（默认开） */
  prefetchNext?: boolean;
  /** v3.07：下载中心 / 缓存配额 / 连播预取预算（对齐 download_settings.dart，默认关闭） */
  downloadSettings?: import('./prefetch-settings').DownloadSettings;
  /** 预加载下一集首个分片（对齐上游 preloadNext，默认关）：需自动连播+边播缓存，播到 80% 后预热 */
  preloadNext?: boolean;
  /** 按剧记住倍速（默认开） */
  rememberRatePerTitle?: boolean;
  /** 追剧更新提醒总开关（默认开） */
  followReminderEnabled?: boolean;
  /** 画质偏好：auto/high1080/uhd4k */
  preferQuality?: string;
  /** 跨源续播（默认开） */
  crossSourceResume?: boolean;
  /** 自定义直播 UA（留空用订阅里的 http-user-agent） */
  liveUserAgent?: string;
  /** 沉浸标题字体（CSS font-family，留空用系统默认） */
  immersiveFont?: string;
  /** 播放器「详情」悬浮层要显示的指标 id（对齐上游 overlayMetrics）。 */
  overlayMetrics?: string[];
  /** 直播播放器「详情」悬浮层指标（对齐上游 liveOverlayMetrics）。 */
  liveOverlayMetrics?: string[];
  /** 「详情」悬浮层跨启动保持显示（对齐上游 overlayVisible，默认关）。 */
  overlayVisible?: boolean;
  /** 「详情」悬浮层字号（10~28，默认 14）。 */
  overlayFontSize?: number;
  /** 双击画面暂停/继续（对齐上游 doubleTapPlayback，默认关=双击全屏）。 */
  doubleTapPlayback?: boolean;
  /** 沉浸观影模式字号倍率（对齐上游 immersiveFontScale）：1 标准 / 1.1 大 / 1.2 特大。 */
  immersiveFontScale?: number;
  /** 自定义直播 UA 策略（对齐上游 LiveUaPolicy）：默认 UA + 按接口的例外规则。 */
  liveUaPolicy?: LiveUaPolicy;
  /** 启动时自动检查更新（对齐上游 checkUpdatesOnStartup，默认开；关闭后仍可手动检查）。 */
  checkUpdatesOnStartup?: boolean;
  /** DoH 防 DNS 污染解析（对齐上游 core/net/doh_client_io.dart）。 */
  dohEnabled?: boolean;
  /** TMDB v3 API Key（对齐上游 PlayerSettings.tmdbApiKey）。 */
  tmdbApiKey?: string;
  /** TMDB v4 Read Access Token（对齐上游 PlayerSettings.tmdbReadToken，优先于 v3 Key）。 */
  tmdbReadToken?: string;
  /** 常驻 JVM 保温（实验）：搜索/浏览结束后保留取数进程 2 分钟 */
  jvmWarmKeepalive?: boolean;
  /** JS 蜘蛛并行（实验）：多 JS 源同时搜索，最多 3 个 QuickJS 执行器 */
  jsSpiderParallel?: boolean;
  /** 每个 JAR 源的常驻 JVM 上限 */
  jvmJarLimit?: number;
  /** 播放器音量 0–100（对齐上游 PlayerSettings.volume，起播时恢复）。 */
  volume?: number;
  /** 自动连播下一集（对齐上游 PlayerSettings.autoPlayNext，默认开）。 */
  autoPlayNext?: boolean;
  /** 使用 FFmpeg 解码（对齐上游 PlayerSettings.useFfmpeg，默认开）。 */
  useFfmpeg?: boolean;
  /** TV 渲染高度档位：0 自动 / 720 / 1080（对齐上游 PlayerSettings.tvRenderHeight）。 */
  tvRenderHeight?: number;
  /** 记住播放进度（对齐上游 PlayerSettings.rememberProgress，默认开）。 */
  rememberProgress?: boolean;
  /** 弹出独立播放窗口（对齐上游 PlayerSettings.popOutPlayer；沉浸观影模式下不生效）。 */
  popOutPlayer?: boolean;
  /** 鼠标移动唤出控制栏（对齐上游 PlayerSettings.chromeOnMouseMove，默认开）。 */
  chromeOnMouseMove?: boolean;
  /** 小窗任意位置可拖动（对齐上游 PlayerSettings.miniWindowDragAnywhere）。 */
  miniWindowDragAnywhere?: boolean;
  /** 允许网盘访客分享链接（对齐上游 PlayerSettings.driveGuestLinks）。 */
  driveGuestLinks?: boolean;
  /** 音频响度标准化（对齐上游 PlayerSettings.audioNormalize）。 */
  audioNormalize?: boolean;
  /** 用户是否手动调过播放缓冲（对齐上游 PlayerSettings.bufferTuned）。 */
  bufferTuned?: boolean;
}

/** 一条「接口 → UA」规则（对齐上游 LiveUaRule）。 */
export interface LiveUaRule {
  pattern: string;
  ua: string;
}

/** 自定义直播 UA 策略（对齐上游 LiveUaPolicy）。留空 = 不参与，退回自动探测。 */
export interface LiveUaPolicy {
  defaultUa: string;
  rules: LiveUaRule[];
}

const REGEX_META = /[*()\[\]\\|^$+?]/;

/**
 * 解析某个直播接口该用的 UA（对齐上游 LiveUaPolicy.resolve / matchRule）：
 * 命中的接口规则 > 订阅自带 ua > 全局默认 UA > 空串（回落到内置表/自动探测）。
 * 规则带正则元字符按正则（大小写不敏感）匹配，非法正则退回普通包含匹配；靠前者优先。
 */
export function resolveLiveUa(policy: LiveUaPolicy | undefined, url: string, subscriptionUa = ''): string {
  const p = policy ?? { defaultUa: '', rules: [] };
  const lower = (url || '').toLowerCase();
  for (const rule of p.rules ?? []) {
    const pattern = (rule.pattern ?? '').trim();
    const ua = (rule.ua ?? '').trim();
    if (!pattern || !ua) continue;
    let matched: boolean;
    if (!REGEX_META.test(pattern)) {
      matched = lower.includes(pattern.toLowerCase());
    } else {
      try { matched = new RegExp(pattern, 'i').test(lower); }
      catch { matched = lower.includes(pattern.toLowerCase()); }
    }
    if (matched) return ua;
  }
  const sub = (subscriptionUa ?? '').trim();
  if (sub) return sub;
  return (p.defaultUa ?? '').trim();
}

export const emptyLiveUaPolicy = (): LiveUaPolicy => ({ defaultUa: '', rules: [] });

/** 家庭档案成员（对齐上游 ViewerProfile / FamilyMember）。 */
export interface ViewerProfile {
  id: string;
  name: string;
  avatarKey: string;
  child: boolean;
  isDefault: boolean;
  maxRating: number;
  allowSearch: boolean;
  allowDownloads: boolean;
}

/** 线路偏好（对齐上游 SourceQualityPrefs）。 */
export interface SourceQualityPrefs {
  preferQuality: string;
  strictQualityFilter: boolean;
  blockedSources: string[];
  blockedLines: string[];
}

/** 一条观看事件（对齐上游 ViewingEvent，用于年度报告）。 */
export interface ViewingEvent {
  id: string;
  memberId: string;
  profileId?: string;
  workId: string;
  workTitle: string;
  episodeId: string;
  sessionId?: string;
  activeMs: number;
  startedAtMs: number;
  endedAtMs?: number;
  utcOffsetMinutes: number;
  source?: string;
  incognito: boolean;
}

/** 视频书签（对齐上游 playback bookmark）。 */
export interface Bookmark {
  id: string;
  workKey: string;
  title: string;
  episodeName: string;
  positionMs: number;
  label: string;
  createdAt: number;
}

/** 长按快进倍率档位（对齐上游 kHoldToSpeedRateChoices）。 */
export const HOLD_RATE_CHOICES: number[] = [0, 1.25, 1.5, 1.75, 2, 2.5, 3];
/** 档位标签：0 显示「关闭」，其余显示「N×」。 */
export function holdRateLabel(v: number): string {
  return v === 0 ? '关闭' : `${v}×`;
}
/** 坏值归一到档位，默认 1.5×（对齐上游 normalizeHoldToSpeedRate）。 */
export function normalizeHoldRate(v: number | undefined): number {
  return typeof v === 'number' && HOLD_RATE_CHOICES.some((c) => Math.abs(c - v) < 1e-6)
    ? v
    : 1.5;
}

/** 收藏条目（对齐上游 FavoriteItem：含更新检测与编辑字段）。 */
export interface FavoriteEntry {
  id: string;
  title: string;
  cover?: string;
  memberId?: string;
  createdAt?: number;
  updatedAt?: number;
  sourceKey?: string;
  vodId?: string;
  remarks?: string;
  /** 用户自定义显示标题；空=用 title（片名）。 */
  displayTitle?: string;
  /** 用户自定义备注/短评。 */
  note?: string;
  /** 上次检查到的更新指纹；空=未建基线。 */
  updateSignature?: string;
  /** 指纹变化后置 true，收藏卡片显示「有更新」。 */
  hasUpdate?: boolean;
  /** 更新提示文案（如「更新至 28 集」）。 */
  updateNote?: string;
}

/** 收藏显示标题：用户自定义优先，否则片名（对齐上游 FavoriteItem.displayTitle）。 */
export function favoriteDisplayName(f: FavoriteEntry): string {
  const t = (f.displayTitle ?? '').trim();
  return t || (f.title ?? '').split(' - ')[0].trim();
}

export interface AppState {
  eulaAccepted: boolean;
  theme: 'light' | 'dark' | 'system';
  seed: string;
  sites: string[];
  siteConfigs?: SiteConfig[];
  liveChannels?: LiveChannel[];
  history: HistoryEntry[];
  favorites: FavoriteEntry[];
  /** 历史同步墓碑：key → 删除版本（对齐上游 historyTombstones） */
  historyDeletedVersions?: Record<string, string>;
  historyClearVersion?: string;
  searchHistory?: string[];
  settings?: AppSettings;
  netdisks?: NetdiskAccount[];
  /** WebDAV 服务器列表（后端 AppState.webdavs） */
  webdavs?: WebDavAccount[];
  spiderUrl?: string;
  /** 订阅 parses[]：VIP / 网页解析接口 */
  parses?: ParseConfig[];
  /** 订阅 flags[]：需要解析的 VIP 线路 */
  flags?: string[];
  mediaServers?: MediaServer[];
  localMediaDirs?: string[];
  downloadRecords?: DownloadRecord[];
  syncSettings?: SyncSettings;
  // ==== 对齐上游 1.7.0 ====
  viewerProfiles?: ViewerProfile[];
  activeViewerId?: string;
  followWatched?: Record<string, boolean>;
  followGroups?: Record<string, string>;
  followReminders?: Record<string, boolean>;
  /** 追剧状态 workId -> wantToWatch|watching|completed；workId:ended -> '1' 表示已完结（对齐上游 FollowStatus/FollowWork.ended）。 */
  followStatus?: Record<string, string>;
  sourceQuality?: SourceQualityPrefs;
  viewingEvents?: ViewingEvent[];
  bookmarks?: Bookmark[];
  perTitleRates?: Record<string, number>;
  subtitleShifts?: Record<string, number>;
  liveChannelLines?: Record<string, string>;
  /** 记住的窗口尺寸（逻辑像素） */
  windowSize?: { width: number; height: number };
  /** 片头片尾跳过设置（对齐上游 skip_segments.dart）：key = `resource|episode`，按资源级生效 */
  skipSegments?: Record<string, SkipSegment>;
  /** 直播频道收藏（对齐上游 liveFavorites）：key = `源名|分组|频道名` */
  liveFavorites?: string[];
  /** 迅雷云盘登录态（只含令牌与设备指纹，不含密码） */
  xunleiAccount?: XunleiAccount;
  /** 跨源关联账本（对齐上游 association_store.dart） */
  associationStore?: { decisions: unknown[]; undoStack: unknown[][] };
}

/** 观看历史条目（对齐上游 HistoryItem，含单集续播元数据）。 */
export interface HistoryEntry {
  id: string;
  title: string;
  cover?: string;
  progress: number;
  memberId?: string;
  updatedAt?: number;
  sourceKey?: string;
  sourceName?: string;
  vodId?: string;
  detailRequestId?: string;
  flag?: string;
  episodeName?: string;
  episodeIndex?: number;
  url?: string;
  rawUrl?: string;
  headers?: string;
  durationMs?: number;
  positionMs?: number;
  remarks?: string;
}

/** 片头片尾跳过记录（对齐上游 SkipRecord）。 */
export interface SkipSegment {
  intro: number;
  outro: number;
  at?: number;
  from?: string;
}

export interface ParseConfig {
  name: string;
  url: string;
  ext?: string;
  type?: number;
}

/** Rust 解析链返回的直链与请求头。 */
export interface ParseResolution {
  url: string;
  headers: Record<string, string>;
  via: string;
  /** 嗅探确认的媒体类型（无后缀 HLS/DASH 也能识别），对齐上游 webMediaKind。 */
  webMediaKind?: 'video' | 'hls' | 'dash';
}

/** 按订阅 parses[] 执行 VIP / 网页解析。 */
export async function resolveParse(
  target: string,
  headers: Record<string, string>,
  click: string,
): Promise<ParseResolution | null> {
  return invoke<ParseResolution | null>('resolve_parse', { target, headers, click });
}

export interface NetdiskAccount {
  provider: string;
  session?: string;
  cookie?: string;
  token?: string;
  nickname?: string;
  avatar?: string;
  username?: string;
  /** 上游 DriveAccount.extra：UC TV 的 uctvToken / uctvDeviceId 等。 */
  extra?: Record<string, string>;
}

export const defaultSettings: AppSettings = {
  progressMemory: true,
  autoPlay: true,
  immersiveMode: false,
  danmakuEnabled: false,
  danmakuSize: 1,
  danmakuOpacity: 0.85,
  player: 'libmpv',
  aspectRatio: '适应（保持比例）',
  defaultRate: 1,
  homeColumns: 0,
  flowReceiveEnabled: false,
  contentFilterEnabled: true,
  contentFilterKeywords: null,
  contentFilterPasswordHash: '',
  incognito: false,
  bossKey: '',
  accentIndex: 0,
  immersiveSubtitleCycle: true,
  immersiveLineWrap: '自动',
  autoLineSwitch: false,
  adSkip: false,
  bufferMinSec: 1,
  bufferMaxSec: 15,
  edgeCache: false,
  // 播放与外观（按截图默认值）
  themeMode: 'system',
  bottomBarMode: 'fixed',
  navBarPosition: 'bottom',
  barSize: 'standard',
  playerStandalone: false,
  categoryBrowse: 'page',
  homeCoverCount: 'auto',
  liveLayout: 'grid',
  autoLandscape: true,
  miniWindowDrag: false,
  historyLimit: 200,
  hoverControls: true,
  cacheLimitMb: 1024,
  thirdPartyPlayer: '',
  downloadBackend: 'aria2',
  magnetPreferThunder: false,
  magnetDir: '',
  networkProxy: '直连',
  proxy: { enabled: false, followSystem: false, type: 'http', host: '', port: 0, username: '', password: '' },
  danmakuBlockWords: [],
  asrtToken: '',
  customSubApi: '',
  epgUrl: '',
  danmakuFontSize: 24,
  danmakuArea: 100,
  danmakuSpeed: 110,
  danmakuOffset: 0,
  danmakuApiCount: 1,
  mpvExtInstalled: false,
  holdToSpeedRate: 1.5,
  loudnessNormalize: false,
  timelinePreview: false,
  embeddedSubtitle: false,
  prefetchNext: true,
  downloadSettings: defaultDownloadSettings,
  preloadNext: false,
  rememberRatePerTitle: true,
  followReminderEnabled: true,
  preferQuality: 'auto',
  crossSourceResume: true,
  overlayMetrics: ['title', 'episode', 'resolution', 'clock', 'progress', 'net'],
  liveOverlayMetrics: ['title', 'group', 'resolution', 'clock', 'epg', 'epg_next', 'net'],
  overlayVisible: false,
  overlayFontSize: 14,
  doubleTapPlayback: false,
  immersiveFontScale: 1,
  liveUaPolicy: { defaultUa: '', rules: [] },
  checkUpdatesOnStartup: true,
  dohEnabled: false,
  tmdbApiKey: '',
  tmdbReadToken: '',
  jvmWarmKeepalive: false,
  jsSpiderParallel: false,
  jvmJarLimit: 2,
  volume: 100,
};

const fallback: AppState = {
  eulaAccepted: false,
  // 上游默认浅色桌面主题（ColorScheme.fromSeed(surface #F8FAF6)）。
  theme: 'light',
  seed: '#8fbf8f',
  sites: [],
  history: [],
  favorites: [],
};

/** 浏览器预览时 Tauri IPC 不存在，这里做静默降级，方便先看界面。 */
export async function getState(): Promise<AppState> {
  try {
    return await invoke<AppState>('get_state');
  } catch {
    return { ...fallback, sites: [...fallback.sites], history: [], favorites: [] };
  }
}

export async function setState(patch: Partial<AppState>): Promise<void> {
  try {
    await invoke('set_state', { patch });
  } catch {
    // 预览环境忽略
  }
}

// ===== 家庭成员隔离（对齐上游 viewerId 命名空间：默认成员用 viewer-default）=====
/** 当前活动成员 ID；空视为默认成员。 */
export function currentMemberId(state: AppState | null | undefined): string {
  const id = (state?.activeViewerId ?? '').trim();
  return id || 'viewer-default';
}
/** 记录是否归属某成员；旧存档缺 memberId 视为默认成员。 */
function ownedByMember(rec: { memberId?: string }, member: string): boolean {
  return (rec.memberId?.trim() || 'viewer-default') === member;
}
/** 当前成员的历史（其余成员不可见）。 */
export function memberHistory(state: AppState | null | undefined): NonNullable<AppState['history']> {
  const m = currentMemberId(state);
  return (state?.history ?? []).filter((h) => ownedByMember(h, m));
}
/** 当前成员的收藏（其余成员不可见）。 */
export function memberFavorites(state: AppState | null | undefined): NonNullable<AppState['favorites']> {
  const m = currentMemberId(state);
  return (state?.favorites ?? []).filter((f) => ownedByMember(f, m));
}

/** 设置老板键（全局快捷键）：未设置时传空串，后端不会占用任何组合键。 */
export async function setBossKey(value: string): Promise<string> {
  return invoke<string>('set_boss_key', { value });
}

export async function acceptEula(): Promise<void> {
  await setState({ eulaAccepted: true });
}

export async function openExternal(url: string): Promise<void> {
  try {
    await invoke('open_external', { url });
  } catch {
    window.open(url, '_blank');
  }
}

/** 外部播放器类型（对齐上游 externalPlayerKind）：决定起播参数语法。 */
export function externalPlayerKind(path: string): 'potplayer' | 'vlc' | 'mpv' | 'mpc-hc' | 'custom' {
  const name = path.replace(/\\/g, '/').split('/').pop()?.toLowerCase() ?? '';
  const base = name.endsWith('.exe') ? name.slice(0, -4) : name;
  if (base.startsWith('potplayer')) return 'potplayer';
  if (base === 'vlc') return 'vlc';
  if (base.startsWith('mpv')) return 'mpv';
  if (base.startsWith('mpc-hc') || base.startsWith('mpc_hc')) return 'mpc-hc';
  return 'custom';
}

/** 播放器显示名：exe 文件名去扩展名（对齐上游 externalPlayerDisplayName）。 */
export function externalPlayerDisplayName(path: string): string {
  const name = path.replace(/\\/g, '/').split('/').pop()?.trim() ?? '';
  if (!name) return '播放器';
  return name.toLowerCase().endsWith('.exe') ? name.slice(0, -4) : name;
}

/**
 * 用指定 exe 启动外部播放器（对齐上游 launchExternalPlayer）。
 * 返回 true 表示进程已发起；失败会抛错，由调用方提示并回退内置播放器。
 */
export async function launchExternalPlayer(path: string, url: string, seekSec = 0): Promise<boolean> {
  return invoke<boolean>('launch_external_player', { path, url, seekSec });
}

/** v3.07：本地离线包相对路径改写（对齐 local_import_service_io.dart::rewriteLocalPaths）。 */
export async function localImportRewrite(text: string, packageRoot = ''): Promise<string> {
  return invoke<string>('local_import_rewrite', { text, packageRoot });
}

export async function importSubscription(text: string): Promise<number> {
  return invoke<number>('import_subscription', { text });
}

/** 站点体检结果，对齐上游 SourceHealth。message 已在后端脱敏。 */
export interface SourceHealth {
  key: string;
  name: string;
  /** ok-content | ok-classes | needs-ext | empty | error */
  status: string;
  message: string;
  items: number;
  classes: number;
  elapsedMs: number;
  ok: boolean;
}

export async function probeSites(): Promise<SourceHealth[]> {
  return invoke<SourceHealth[]>('probe_sites');
}

/** 熔断记录（对齐上游 SourceCircuitRecord）。 */
export interface CircuitRecord {
  key: string;
  failureCount: number;
  cooldownUntil: number;
  remainingSecs: number;
  lastError: string;
}

/** 熔断状态快照（设置页「源健康」展示真实数据）。 */
export interface CircuitSnapshot {
  coolingCount: number;
  records: CircuitRecord[];
  emptyStreaks: Record<string, number>;
}

/** 当前冷却中的源与失败计数。 */
export async function circuitSnapshot(): Promise<CircuitSnapshot> {
  return invoke<CircuitSnapshot>('circuit_snapshot');
}

/** 手动重置熔断记录：key 为空清空全部，否则只重置指定源。 */
export async function circuitReset(key = ''): Promise<CircuitSnapshot> {
  return invoke<CircuitSnapshot>('circuit_reset', { key });
}

export async function listSites(): Promise<SiteConfig[]> {
  return invoke<SiteConfig[]>('list_sites');
}

export async function fetchHome(
  siteKey?: string | null,
  typeId?: string | null,
  page?: number | null,
): Promise<VodList> {
  return invoke<VodList>('fetch_home', {
    siteKey: siteKey ?? null,
    typeId: typeId ?? null,
    page: page ?? null,
  });
}

/** 冷启动读首页缓存，命中则立即返回，供界面秒开。 */
export async function fetchHomeCached(): Promise<VodList | null> {
  return invoke<VodList | null>('fetch_home_cached');
}

/** 首页缓存年龄（秒）；缓存很新时跳过后台刷新，避免重复抓全部站点。 */
export async function homeCacheAge(): Promise<number | null> {
  return invoke<number | null>('home_cache_age');
}

/** 通过蜘蛛 detailContent 获取详情与选集；普通站点回退传入的 Vod。 */
export async function fetchDetail(siteKey: string, id: string, fallback: Vod): Promise<Vod> {
  return invoke<Vod>('fetch_detail', { siteKey, id, fallback });
}

/**
 * 通过蜘蛛 playerContent 解析真实播放地址。
 *
 * 同一集在极短时间内（扫码成功回调 + 用户点击重试）可能被并发触发两次。
 * 加固壳的取流服务在每次请求时都会新建会话并关掉前一个，两次请求拿到的
 * chunk id 不同，后一次会让前一次失效，mpv 最终拿到失效会话 →
 * EndFile ErrorUnknownFormat。这里对进行中的同参数请求做 in-flight 去重，
 * 让并发调用复用同一个 Promise。
 */
const resolvePlayInFlight = new Map<string, Promise<unknown>>();
export function resolvePlay(siteKey: string, flag: string, id: string): Promise<unknown> {
  const key = `${siteKey}\u0000${flag}\u0000${id}`;
  const running = resolvePlayInFlight.get(key);
  if (running) return running;
  const task = (async () => {
    const first = await invoke<unknown>('resolve_play', { siteKey, flag, id });
    // 对齐上游 jar_spider.dart / hyms_captcha_dialog.dart：海绵源需要先完成滑块验证，
    // 再由原生两段取链换真实 m3u8；验证弹窗由 Rust 子 WebView 承载。
    if (first && typeof first === 'object' && (first as any).kind === 'captcha') {
      const checkUrl = String((first as any).checkUrl ?? '');
      if (!checkUrl) return first;
      const ok = await showHymsCaptcha(checkUrl);
      if (!ok) return { url: '', flag, message: '海绵源滑块验证未完成' };
      const second = await hymsResolve(id);
      if (second.kind === 'url' && second.url) {
        return { url: second.url, flag, headers: { Accept: '*/*', 'User-Agent': 'Mozi' } };
      }
      return { url: '', flag, message: '海绵源验证后仍未取到直链' };
    }
    return first;
  })();
  resolvePlayInFlight.set(key, task);
  const done = () => { resolvePlayInFlight.delete(key); };
  task.then(done, done);
  return task;
}

/**
 * 播放结果归一化：对齐上游 yagami-hue/MisaTV 的 normalizeSpiderPlay。
 * 处理 JSON 对象/数组/裸地址、URL 内嵌请求头、parse 标记与网页播放页。
 */
export interface PlayResult {
  url: string;
  parse: number;
  flag: string;
  headers: Record<string, string>;
  message: string;
  externalLink: string;
  playable: boolean;
  /** 同次取链的其它清晰度，只在本次播放生命周期使用，不写入媒体库/历史。 */
  alternatives?: PlayResult[];
  /** 本条流的清晰度标签（如 4K / 1080P），用于清晰度切换与去重。 */
  qualityLabel?: string;
  /** 网页嗅探确认的媒体类型（无后缀 HLS/DASH/视频也可识别），对齐上游 webMediaKind。 */
  webMediaKind?: 'video' | 'hls' | 'dash';
  /** 随片字幕（蜘蛛 subs / 媒体服务器外挂流 / 同目录字幕），只在本次取链使用。 */
  sidecars?: SubtitleSidecar[];
}

function asRecord(value: unknown): Record<string, unknown> | null {
  return value && typeof value === 'object' && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : null;
}

function asString(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (typeof value === 'string') return value;
  if (typeof value === 'number' || typeof value === 'boolean') return String(value);
  return '';
}

function tryDecode(text: string): unknown {
  const t = text.trim();
  if (!t.startsWith('{') && !t.startsWith('[')) return null;
  try {
    return JSON.parse(t) as unknown;
  } catch {
    return null;
  }
}

/**
 * 兼容 TVBox 常见写法：`http://host/a.m3u8@User-Agent=xx@Referer=yy`。
 * 对齐上游 text_utils.dart：后缀只按受支持的请求头名称拆分，且只在 URL 的
 * authority 之后匹配——普通查询参数里的 `@token=`、`user:pass@host`、
 * 域名中间的 `@` 都必须原样保留，不能被误当请求头截断。
 */
const INLINE_HEADER_RE = /@(referer|referrer|user-agent|ua|cookie)=/gi;
function inlineHeaderMatches(s: string): RegExpExecArray[] {
  const authority = /^https?:\/\/[^/?#]+/i.exec(s);
  if (!authority) return [];
  const out: RegExpExecArray[] = [];
  INLINE_HEADER_RE.lastIndex = authority[0].length;
  let m: RegExpExecArray | null;
  while ((m = INLINE_HEADER_RE.exec(s)) !== null) out.push(m);
  return out;
}
function splitUrlHeaders(raw: string): { url: string; headers: Record<string, string> } {
  const s = raw.trim();
  const headers: Record<string, string> = {};
  const matches = inlineHeaderMatches(s);
  if (!matches.length) return { url: s, headers };
  const url = s.slice(0, matches[0].index);
  for (let i = 0; i < matches.length; i++) {
    const kv = matches[i];
    const key = kv[1].toLowerCase();
    const end = i + 1 === matches.length ? s.length : matches[i + 1].index;
    const value = s.slice(kv.index + kv[0].length, end).trim();
    if (!value) continue;
    if (key === 'referer' || key === 'referrer') headers['Referer'] ??= value;
    else if (key === 'user-agent' || key === 'ua') headers['User-Agent'] ??= value;
    else if (key === 'cookie') headers['Cookie'] ??= value;
  }
  return { url, headers };
}

function splitUrlHeadersClean(raw: string): string {
  return splitUrlHeaders(raw).url;
}

function isPlayableMediaUrl(raw: string): boolean {
  const url = raw.trim();
  if (!url) return false;
  if (/error\.mp4/i.test(url)) return false;
  if (/^[A-Za-z]:[\\/]/.test(url)) return true;
  if (/^file:\/\//i.test(url)) return true;
  return /^[a-zA-Z][a-zA-Z0-9+.\-]*:\/\//.test(url);
}

function isLikelyVideoPage(raw: string): boolean {
  const url = splitUrlHeadersClean(raw).trim();
  if (!url) return false;
  const lower = url.toLowerCase();
  if (!/^https?:\/\//.test(lower)) return false;
  if (/\.(m3u8|mp4|flv|ts|mkv|webm|mov|avi|mp3|m4a|m4v|mpd)($|\?)/.test(lower)) return false;
  const hosts = [
    'v.qq.com', 'iqiyi.com', 'qiyi.com', 'youku.com', 'mgtv.com', 'bilibili.com',
    'sohu.com', 'le.com', 'pptv.com', '1905.com', 'wasu.cn', 'ixigua.com',
    'douyin.com', 'acfun.cn', 'tudou.com', 'ruyi.tv', 'migu.cn',
  ];
  let host = '';
  try {
    host = new URL(url).hostname.toLowerCase();
  } catch {
    return false;
  }
  return hosts.some((h) => host === h || host.endsWith(`.${h}`));
}

function parseHeaders(raw: unknown): Record<string, string> {
  const out: Record<string, string> = {};
  if (!raw) return out;
  const map = asRecord(raw);
  if (map) {
    for (const [k, v] of Object.entries(map)) {
      const value = asString(v);
      if (value) out[k] = value;
    }
    return out;
  }
  const text = asString(raw).trim();
  if (!text) return out;
  const decoded = tryDecode(text);
  if (decoded) return parseHeaders(decoded);
  for (const pair of text.split(/[&,]/)) {
    const idx = pair.indexOf(':');
    if (idx > 0) {
      const key = pair.slice(0, idx).trim();
      const value = pair.slice(idx + 1).trim();
      if (key && value) out[key] = value;
    }
  }
  return out;
}

export function playResult(options: Partial<PlayResult> & Pick<PlayResult, 'url'>): PlayResult {
  return {
    parse: 0,
    flag: '',
    headers: {},
    message: '',
    externalLink: '',
    playable: isPlayableMediaUrl(options.url),
    sidecars: [],
    ...options,
  };
}

export function normalizeSpiderPlay(input: unknown, flag = ''): PlayResult {
  let decoded = input;
  if (typeof decoded === 'string') {
    const text = decoded.trim();
    if (!text) return playResult({ url: '', flag, message: '蜘蛛没有返回播放地址' });
    decoded = tryDecode(text) ?? text;
  }

  if (typeof decoded === 'string') {
    const value = decoded.trim();
    if (isLikelyVideoPage(value)) {
      const parts = splitUrlHeaders(value);
      return playResult({ url: parts.url, headers: parts.headers, parse: 1, flag, message: '该线路是网页播放页，正在尝试解析' });
    }
    if (isPlayableMediaUrl(value)) {
      const parts = splitUrlHeaders(value);
      return playResult({ url: parts.url, headers: parts.headers, flag });
    }
    return playResult({ url: '', flag, message: '蜘蛛返回了无法识别的播放信息' });
  }

  if (Array.isArray(decoded)) {
    // 对齐上游：顶层数组含 Map 或可播直链时，按多清晰度数组整体归一化
    // （[名称,地址,…] / [{...},…]），而不是逐条只取第一个可播地址。
    const hasMap = decoded.some((item) => !!item && typeof item === 'object' && !Array.isArray(item));
    const hasPlayable = decoded.some((item) => typeof item === 'string' && isPlayableMediaUrl(item));
    if (hasMap || hasPlayable) {
      return normalizeSpiderPlay({ url: decoded }, flag);
    }
    for (const item of decoded) {
      const result = normalizeSpiderPlay(item, flag);
      if (result.playable || result.parse) return result;
    }
    return playResult({ url: '', flag, message: '蜘蛛没有返回可播放地址' });
  }

  const map = asRecord(decoded);
  if (!map) return playResult({ url: '', flag, message: '蜘蛛返回了无法识别的播放信息' });
  if (map['__error']) {
    return playResult({ url: '', flag, message: `蜘蛛返回错误：${asString(map['__error'])}` });
  }

  const parseRaw = map['parse'];
  const parse = parseRaw === undefined || asString(parseRaw) === '' ? 0 : Number(parseRaw) || 0;
  const message = asString(map['msg'] ?? map['message']);
  const rawUrl = map['url'];

  // 对齐上游 play_result_parser：TVBox 多清晰度 `url` 数组（[名称,地址,…] 或
  // [{resolutionName,url,header},…]）归一化为首发 + alternatives，供播放器清晰度切换。
  // 只在能解析出至少一条可播直链时采用；否则回退到原来的「取第一个非空地址」口径。
  if (Array.isArray(rawUrl) && parse === 0) {
    const choices = parseQualityChoices(rawUrl, flag, map, (raw, headers) => {
      const parts = splitUrlHeaders(raw);
      return { url: parts.url, headers: { ...parts.headers, ...headers } };
    });
    if (choices) {
      return playResult({
        url: choices.first.url,
        parse: 0,
        flag,
        headers: choices.first.headers,
        message: choices.first.message || message,
        qualityLabel: choices.first.qualityLabel,
        alternatives: choices.alternatives,
        sidecars: sortSidecars(parseSidecars(map)),
      });
    }
  }

  const urlCandidates = Array.isArray(rawUrl) ? rawUrl.map(asString) : [asString(rawUrl)];
  const target = urlCandidates.find((u) => u.trim()) ?? '';
  if (!target) {
    return playResult({ url: '', parse, flag, message: message || '蜘蛛没有返回播放地址' });
  }

  const parts = splitUrlHeaders(target);
  const headers = { ...parts.headers, ...parseHeaders(map['header'] ?? map['headers']) };
  // 上游可透传嗅探确认的媒体类型（无后缀 HLS/DASH 识别）。
  const rawKind = map['webMediaKind'] ?? map['web_media_kind'];
  const webMediaKind: WebMediaKind | undefined =
    rawKind === 'video' || rawKind === 'hls' || rawKind === 'dash' ? rawKind : undefined;
  const common = { parse, flag, headers, message, webMediaKind, sidecars: sortSidecars(parseSidecars(map)) };

  if (/^magnet:/i.test(parts.url) || /^ed2k:\/\//i.test(parts.url)) {
    return playResult({ ...common, url: '', externalLink: parts.url, message: message || '磁力/电驴链接，请使用系统播放器或 BT 引擎' });
  }
  if (parts.url.startsWith('video://')) {
    return playResult({ ...common, url: parts.url, parse: 1, message: message || '该地址需要网页嗅探，内置播放器暂不支持' });
  }
  if (parts.url.startsWith('proxy://')) {
    return playResult({ ...common, url: parts.url, message: message || '该源需要蜘蛛本地代理路由' });
  }
  // 上游 play_page_unwrap：嗅探已确认媒体类型（尤其无后缀 HLS）时，不再当网页抓取。
  if (parse !== 0 || (!webMediaKind && isLikelyVideoPage(parts.url))) {
    return playResult({ ...common, url: parts.url, parse: 1, message: message || '该线路需要网页解析' });
  }
  if (!isPlayableMediaUrl(parts.url)) {
    return playResult({ ...common, url: '', message: message || '蜘蛛返回的地址不是可播放直链' });
  }
  return playResult({ ...common, url: parts.url });
}

export async function searchVods(keyword: string): Promise<Vod[]> {
  return invoke<Vod[]>('search_vods', { keyword });
}

export async function importLive(text: string): Promise<number> {
  return invoke<number>('import_live', { text });
}

/** 导入本地 TXT / M3U 直播源文本；append=true 时并入现有频道并去重。 */
export async function importLiveText(text: string, append = true): Promise<number> {
  return invoke<number>('import_live_text', { text, append });
}

/** 应用内下载 MSI 更新包到下载目录（支持断点续传与大小/SHA-256 校验）。 */
export async function downloadUpdate(
  url: string,
  fileName: string,
  expectedSize?: number,
  sha256?: string,
): Promise<string> {
  return invoke<string>('download_update', { url, fileName, expectedSize, sha256 });
}

/** 启动 MSI 安装流程。 */
export async function installUpdate(path: string): Promise<void> {
  return invoke<void>('install_update', { path });
}

/** 按时间偏移重写本地 SRT / VTT / ASS 字幕并导出。 */
export async function subtitleExportShifted(content: string, fileName: string, shiftSeconds: number): Promise<string> {
  return invoke<string>('subtitle_export_shifted', { content, fileName, shiftSeconds });
}

/** 抓取远程直播订阅（.m3u/.txt 聚合列表）并解析成频道，对齐上游 live_service.fetch。 */
export async function fetchLiveSubscription(url: string): Promise<LiveChannel[]> {
  return invoke<LiveChannel[]>('fetch_live_subscription', { url });
}

/** 播放前跟随 302 取直播频道最终地址（对齐上游 _resolveFinalUrl）。 */
export async function resolveLiveUrl(
  url: string,
  ua = '',
  referer = '',
  origin = '',
): Promise<string> {
  return invoke<string>('resolve_live_url', { url, ua, referer, origin });
}

/** 直播起播前预检主清单 / 子清单 / 首片，返回源站 HTTP 状态与失败层级。 */
export async function probeLiveStream(
  url: string,
  ua = '',
  referer = '',
  origin = '',
): Promise<{ ok: boolean; stage: string; status: number; message: string }> {
  return invoke('probe_live_stream', { url, ua, referer, origin });
}

/** 直播起播准备一体化：解析最终地址 + 预检 + 被拒重新解析换节点重试（后端带日志）。 */
export async function livePrepareUrl(
  url: string,
  ua = '',
  referer = '',
  origin = '',
  attempts = 4,
): Promise<{ ok: boolean; url: string; probe: { ok: boolean; stage: string; status: number; message: string }; attempts: number }> {
  return invoke('live_prepare_url', { url, ua, referer, origin, attempts });
}

export async function toggleFavorite(vod: Vod): Promise<boolean> {
  return invoke<boolean>('toggle_favorite', { vod });
}

/** 编辑收藏的显示标题与备注（对齐上游 updateFavorite）。 */
export async function updateFavorite(id: string, title: string, note: string): Promise<AppState> {
  return invoke<AppState>('update_favorite', { id, title, note });
}

/** 标记收藏已读、清除「有更新」徽标（对齐上游 markFavoriteSeen）。 */
export async function markFavoriteSeen(id: string): Promise<AppState> {
  return invoke<AppState>('mark_favorite_seen', { id });
}

/** 检查收藏更新：返回本次发现更新的条数（对齐上游 checkFavoriteUpdates）。 */
export async function checkFavoriteUpdates(force = false): Promise<number> {
  return invoke<number>('check_favorite_updates', { force });
}

/** 切换直播频道收藏（key = `源名|分组|频道名`），返回切换后是否收藏（对齐上游 toggleLiveFavorite）。 */
export async function toggleLiveFavorite(key: string): Promise<boolean> {
  return invoke<boolean>('toggle_live_favorite', { key });
}

/** 单集播放进度精确回写参数（对齐上游 HistoryItem 元数据）。 */
export interface HistoryProgress {
  key: string;
  title: string;
  progress: number;
  sourceKey?: string;
  sourceName?: string;
  vodId?: string;
  detailRequestId?: string;
  flag?: string;
  episodeName?: string;
  episodeIndex?: number;
  url?: string;
  rawUrl?: string;
  headers?: string;
  durationMs?: number;
  positionMs?: number;
  cover?: string | null;
}

/** 精确回写单集历史进度与集信息（对齐上游 updateHistoryProgress）。 */
export async function updateHistoryProgress(p: HistoryProgress): Promise<void> {
  await invoke('update_history_progress', {
    key: p.key,
    title: p.title,
    progress: p.progress,
    sourceKey: p.sourceKey ?? '',
    sourceName: p.sourceName ?? '',
    vodId: p.vodId ?? '',
    detailRequestId: p.detailRequestId ?? '',
    flag: p.flag ?? '',
    episodeName: p.episodeName ?? '',
    episodeIndex: p.episodeIndex ?? 0,
    url: p.url ?? '',
    rawUrl: p.rawUrl ?? '',
    headers: p.headers ?? '',
    durationMs: p.durationMs ?? 0,
    positionMs: p.positionMs ?? 0,
    cover: p.cover ?? null,
  });
}

export async function recordHistory(vod: Vod, progress = 0): Promise<void> {
  await invoke('record_history', { vod, progress });
}

export async function clearHistory(): Promise<void> {
  await invoke('clear_history');
}

/** 删除单条历史（对齐上游 history_page onDelete → removeHistory）。 */
export async function removeHistory(id: string): Promise<AppState> {
  return invoke<AppState>('remove_history', { id });
}

export async function recordSearch(keyword: string): Promise<void> {
  await invoke('record_search', { keyword }).catch(() => {});
}

export async function clearSearchHistory(): Promise<void> {
  await invoke('clear_search_history').catch(() => {});
}

export async function exportBackup(): Promise<string> {
  return invoke<string>('export_backup');
}

/** 备份导入决策（对齐上游 backup_import_policy）：逐类校验 + 脱敏预览，损坏拒绝导入。 */
export interface BackupCategoryDecision {
  category: string;
  presence: string;
  action: string;
  count: number;
  reason: string | null;
}
export interface BackupValidation {
  canImport: boolean;
  formatKnown: boolean;
  previewLines: string[];
  categories: BackupCategoryDecision[];
}

export async function validateBackup(json: string): Promise<BackupValidation> {
  return invoke<BackupValidation>('validate_backup', { json });
}

export async function importBackup(json: string, confirm?: boolean): Promise<number> {
  return invoke<number>('import_backup', { json, confirm });
}

/** 备份导入四类个人数据决策预览（对齐上游 backup_import_policy.dart）。 */
export async function backupImportPreview(json: string, confirm = false, localData?: string): Promise<{
  format: string;
  hasCorrupted: boolean;
  needsConfirmation: boolean;
  previewLines: string[];
  categories: Array<{ category: string; presence: string; action: string; count: number; reason: string }>;
  appliedLocal?: Record<string, unknown> | null;
}> {
  return invoke('backup_import_preview', { json, confirm, localData });
}

/** 保存片头片尾设置（对齐上游 putResourceSkipRecord：资源级清理旧记录后写入当前一条）。 */
export async function saveSkipSegment(
  resource: string,
  episode: string,
  intro: number,
  outro: number,
  label: string,
): Promise<AppState> {
  return invoke<AppState>('save_skip_segment', { resource, episode, intro, outro, label });
}

/** 导出全部片头片尾记录为 JSON（对齐上游 skipSegmentsJson）。 */
export async function exportSkipSegments(): Promise<string> {
  return invoke<string>('export_skip_segments');
}

/** 导入片头片尾记录 JSON，返回导入条数（对齐上游 importSkipSegmentsJson）。 */
export async function importSkipSegments(text: string): Promise<number> {
  return invoke<number>('import_skip_segments', { text });
}

/** 清空全部片头片尾记录（对齐上游 clearSkipSegments）。 */
export async function clearSkipSegments(): Promise<void> {
  await invoke('clear_skip_segments');
}

/** 导出最近 7 天的运行日志到可访问目录，返回目标路径。 */
export async function exportReport(fileName: string, content: string): Promise<string> {
  return invoke<string>('export_report', { fileName, content });
}

export async function fetchText(
  url: string,
  opts?: { userAgent?: string; referer?: string },
): Promise<string> {
  return invoke<string>('fetch_text', { url, userAgent: opts?.userAgent, referer: opts?.referer });
}

export async function exportLogs(): Promise<string> {
  return invoke<string>('export_logs');
}

/** 打开运行日志所在目录（对齐上游 AppLog.openDirectory）。 */
export async function openLogDir(): Promise<string> {
  return invoke<string>('open_log_dir');
}

/** 打开受控下载目录（对齐上游 torrent/download_folder_io.dart）。 */
export async function openDownloadDir(): Promise<string> {
  return invoke<string>('open_download_folder');
}

/** 观察本机 /play 响应状态（对齐上游 relay/play_response_watch.dart）。 */
export async function playResponseWatchStart(relayUrl: string): Promise<string | null> {
  return invoke<string | null>('play_response_watch_start', { relayUrl });
}

export async function playResponseWatchStatus(query: string): Promise<number | null> {
  return invoke<number | null>('play_response_watch_status', { query });
}

export async function playResponseWatchClose(query: string): Promise<void> {
  return invoke<void>('play_response_watch_close', { query });
}

/** 注册起播预热令牌并返回带 warm 的入口地址（对齐上游 relay/playback_start.dart）。 */
export async function playbackWarmStart(input: {
  url: string;
  playlist?: string;
  segment?: string;
  bytesBase64: string;
  contentType?: string;
  relayUrl: string;
}): Promise<{ token: string; entry: string }> {
  return invoke('playback_warm_start', input);
}

export async function playbackWarmDetach(token: string): Promise<boolean> {
  return invoke<boolean>('playback_warm_detach', { token });
}

/** 应用内直接查看最近一份运行日志（倒序取末尾 maxLines 行）。 */
export async function readLogs(maxLines = 800): Promise<string> {
  return invoke<string>('read_logs', { maxLines });
}

export interface PlaybackState {
  timePos: number;
  duration: number;
  paused: boolean;
  eofReached: boolean;
  path: string;
}

export interface TrackInfo {
  id: number;
  kind: string;
  title: string;
  lang: string;
  selected: boolean;
  external: boolean;
}

export interface MpvHandle {
  create(): Promise<void>;
  /** Windows：把 mpv 视频子窗口对齐到 Tauri 主窗口并压到 WebView2 之下。 */
  syncVideo(): Promise<void>;
  /** start：换源重取时的续播起点（秒），对齐上游 startMs: resume；0 表示从头。 */
  loadFile(url: string, headers?: Record<string, string>, start?: number): Promise<void>;
  play(): Promise<void>;
  pause(): Promise<void>;
  seek(seconds: number): Promise<void>;
  setRate(rate: number): Promise<void>;
  setVolume(volume: number): Promise<void>;
  /** 切换横竖屏：对齐上游 _applyAndroidOrientation。portrait=true 为竖屏。 */
  setOrientation(portrait: boolean): Promise<void>;
  destroy(): Promise<void>;
  getState(): Promise<PlaybackState>;
  getProperty(key: string): Promise<string>;
  setProperty(key: string, value: string | number | boolean): Promise<void>;
  tracks(): Promise<TrackInfo[]>;
  selectTrack(key: string, id: number): Promise<void>;
  addSubtitle(url: string, title?: string, lang?: string): Promise<void>;
  screenshot(): Promise<string>;
}

/**
 * Tauri 2 命令在 Rust 侧统一声明为 `payload: XxxRequest`，
 * 因此前端必须把参数放进 `payload` 对象。缺少该键会得到
 * `invalid args 'payload' for command 'create'`，表现为播放器初始化失败。
 */
const mpvEmpty = { payload: {} };

export const mpv: MpvHandle = {
  create: () => invoke('plugin:mpv|create', mpvEmpty),
  syncVideo: () => invoke('plugin:mpv|sync_video'),
  loadFile: (url, headers, start) =>
    invoke('plugin:mpv|load_file', { payload: { url, headers: headers ?? {}, start: start ?? 0 } }),
  play: () => invoke('plugin:mpv|play', mpvEmpty),
  pause: () => invoke('plugin:mpv|pause', mpvEmpty),
  seek: (seconds) => invoke('plugin:mpv|seek', { payload: { seconds } }),
  setRate: (rate) => invoke('plugin:mpv|set_rate', { payload: { rate } }),
  setVolume: (volume) => invoke('plugin:mpv|set_volume', { payload: { volume } }),
  setOrientation: (portrait) => invoke('plugin:mpv|set_orientation', { payload: { portrait } }),
  destroy: () => invoke('plugin:mpv|destroy', mpvEmpty),
  getState: () => invoke<PlaybackState>('plugin:mpv|get_state', mpvEmpty),
  getProperty: (key) =>
    invoke<{ value: string }>('plugin:mpv|get_property', { payload: { key } }).then((r) => r.value),
  setProperty: (key, value) =>
    invoke('plugin:mpv|set_property', { payload: { key, value } }),
  tracks: () =>
    invoke<{ tracks: TrackInfo[] }>('plugin:mpv|tracks', mpvEmpty).then((r) => r.tracks ?? []),
  selectTrack: (key, id) =>
    invoke('plugin:mpv|select_track', { payload: { key, value: String(id) } }),
  addSubtitle: (url, title = '', lang = '') =>
    invoke('plugin:mpv|add_subtitle', { payload: { url, title, lang } }),
  screenshot: () =>
    invoke<{ path: string }>('plugin:mpv|screenshot', mpvEmpty).then((r) => r.path),
};

// ---------- 阶段5：网盘 / WebDAV / BT ----------
export interface NetdiskConfig { provider: string; qrEndpoint?: string; pollEndpoint?: string; userAgent?: string; }
export interface QrSession { provider: string; qrUrl: string; qrDataUrl: string; state: string; expiresIn: number; loginKind?: string; tip?: string; }
export interface NetdiskProvider { id: string; name: string; loginUrl: string; loginKind: string; direct: boolean; note: string; }
export interface ShareFile { name: string; fid: string; size: number; isDir: boolean; downloadUrl: string; }
export interface WebDavConfig { url: string; username?: string; password?: string; }
export interface WebDavEntry { name: string; href: string; isDir: boolean; size: number; modified: string; path?: string; url?: string; }
export interface WebDavAccount { id?: string; name: string; url: string; username?: string; password?: string; }
export interface BtInfo { isMagnet: boolean; infoHash?: string; displayName?: string; trackers: string[]; }
export interface BtStream { url: string; proxy?: string; supportsRange: boolean; }

export async function netdiskQr(config: NetdiskConfig): Promise<QrSession> {
  return invoke<QrSession>('netdisk_qr', { config });
}
export async function netdiskPoll(config: NetdiskConfig, state: string): Promise<Record<string, unknown>> {
  return invoke<Record<string, unknown>>('netdisk_poll', { config, state });
}
export async function netdiskProviders(): Promise<NetdiskProvider[]> {
  return invoke<NetdiskProvider[]>('netdisk_providers');
}

/** 内嵌 WebView 网页登录（对齐上游 drive_web_login_dialog.dart）。 */
export interface WebLoginConfig {
  provider: string;
  name: string;
  loginUrl: string;
  cookieDomains: string[];
  authCookies: string[];
  readyCookies?: string[];
  hint: string;
}
export async function netdiskWebLoginConfig(provider: string): Promise<WebLoginConfig | null> {
  return invoke<WebLoginConfig | null>('netdisk_web_login_config', { provider });
}
/** 原生子 WebView 在主窗口内的占位矩形（逻辑像素，相对主窗口内容区）。 */
export interface WebViewSlotRect { x: number; y: number; width: number; height: number; }
/** 在主窗口登录弹窗内创建原生子 WebView，内嵌加载官方登录页（对齐上游 InAppWebView）。 */
export async function netdiskWebLoginOpen(provider: string, rect: WebViewSlotRect): Promise<WebLoginConfig> {
  return invoke<WebLoginConfig>('netdisk_web_login_open', { provider, ...rect });
}
/** 弹窗布局/窗口尺寸变化时同步内嵌 WebView 位置。 */
export async function netdiskWebLoginBounds(rect: WebViewSlotRect): Promise<void> {
  return invoke<void>('netdisk_web_login_bounds', { ...rect });
}
/** 重新导航内嵌登录页（刷新）。 */
export async function netdiskWebLoginReload(provider: string): Promise<void> {
  return invoke<void>('netdisk_web_login_reload', { provider });
}
/** 从内嵌登录 WebView2 读取该网盘全部 Cookie（含 HttpOnly），返回 `a=b; c=d` 串。 */
export async function netdiskWebLoginCookies(provider: string): Promise<string> {
  return invoke<string>('netdisk_web_login_cookies', { provider });
}
/** v3.08：探测并刷新网盘登录态（吸收 Set-Cookie，拒绝访客态误判）。 */
export interface DriveSessionResult {
  cookie: string;
  changed: boolean;
  valid: boolean | null;
  userId: string;
  message: string;
}
export async function netdiskRefreshSession(provider: string, cookie: string): Promise<DriveSessionResult> {
  return invoke<DriveSessionResult>('netdisk_refresh_session', { provider, cookie });
}
/** 关闭内嵌登录 WebView（只关登录页，不影响主窗；对齐上游 Navigator.pop 关闭弹窗）。 */
export async function netdiskWebLoginClose(): Promise<void> {
  return invoke<void>('netdisk_web_login_close');
}
export async function saveNetdisk(account: NetdiskAccount): Promise<void> {
  return invoke<void>('save_netdisk', { account });
}
/** 网盘账户「退出」：删除本机凭据并同步清空蜘蛛壳 Cookie 通道。 */
export async function deleteNetdisk(provider: string): Promise<void> {
  return invoke<void>('delete_netdisk', { provider });
}

// ---------- UC TV 授权（对齐上游 uc_tv_token.dart / uc_tv_login_dialog.dart） ----------
export interface UcTvSession {
  reqId: string;
  queryToken: string;
  deviceId: string;
  imageDataUrl: string;
}
export interface UcTvPoll {
  state: 'wait' | 'ok' | 'expired' | 'error';
  code?: string;
  hint?: string;
}
export interface UcTvExchange {
  ok: boolean;
  token?: string;
  hint?: string;
}
export async function ucTvCreate(deviceId?: string): Promise<UcTvSession> {
  return invoke<UcTvSession>('uc_tv_create', { deviceId: deviceId || undefined });
}
export async function ucTvPoll(session: UcTvSession): Promise<UcTvPoll> {
  return invoke<UcTvPoll>('uc_tv_poll', {
    reqId: session.reqId,
    queryToken: session.queryToken,
    deviceId: session.deviceId,
  });
}
export async function ucTvExchange(session: UcTvSession, code: string): Promise<UcTvExchange> {
  return invoke<UcTvExchange>('uc_tv_exchange', {
    reqId: session.reqId,
    deviceId: session.deviceId,
    code,
  });
}
export async function netdiskResolve(provider: string, shareUrl: string, cookie: string): Promise<ShareFile[]> {
  return invoke<ShareFile[]>('netdisk_resolve', { provider, shareUrl, cookie });
}

/** 对齐上游 drive_web_login_dialog::_WebLoginConfig，字段一一对应。 */
interface DriveLoginConfig {
  provider: string;
  name: string;
  loginUrl: string;
  scope: string;
  authCookies: string[];
  cookieScopes: string[];
  readyCookies: string[];
  checkUrl: string;
  checkReferer: string;
  hint: string;
  isolate: boolean;
  loginSelectors: string[];
  hideSelectors: string[];
  extraCss: string;
  useLocalStorageToken: boolean;
}

/** 1:1 复制上游 _webLoginConfigs（只补 checkUrl 用于读取会话后校验）。 */
/** 支持内嵌 WebView 网页登录（打开官方页扫码 → 自动读 Cookie）的网盘，
 *  对齐上游 drive_web_login_dialog.dart 的 7 家。应用内 CAS 已覆盖的夸克/UC/阿里
 *  走 canQr 分支，这里列的是其余需要网页登录的服务商。 */
const WEB_LOGIN_PROVIDERS: string[] = ['baidu', '115', 'bili', 'thunder', 'guangya', 'quark', 'uc', 'aliyun'];

const DRIVE_LOGINS: Record<string, DriveLoginConfig> = {
  aliyun: {
    provider: 'aliyun', name: '阿里云盘',
    loginUrl: 'https://www.aliyundrive.com/', scope: 'https://www.aliyundrive.com',
    authCookies: ['token'], cookieScopes: [], readyCookies: [],
    checkUrl: '', checkReferer: 'https://www.aliyundrive.com/',
    hint: '推荐「应用内扫码」：用阿里云盘 App 扫码即可自动获取 token；也可导入 Cookie',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
  '115': {
    provider: '115', name: '115 网盘',
    loginUrl: 'https://115.com/', scope: 'https://115.com',
    authCookies: ['UID', 'CID', 'SEID', 'KID'],
    cookieScopes: ['https://115.com', 'https://webapi.115.com', 'https://proapi.115.com'],
    readyCookies: ['UID', 'CID', 'SEID'],
    checkUrl: '', checkReferer: 'https://115.com/',
    hint: '在 115 网盘网页登录后复制 Cookie，粘贴到下方保存',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
  quark: {
    provider: 'quark', name: '夸克网盘',
    loginUrl: 'https://pan.quark.cn/login', scope: 'https://pan.quark.cn',
    authCookies: ['__puus', '__pus', '__puuk', '__pusd'],
    cookieScopes: ['https://drive-pc.quark.cn'], readyCookies: [],
    checkUrl: 'https://drive-pc.quark.cn/1/clouddrive/member?pr=ucpro&fr=pc&uc_param_str=&fetch_subscribe=true&_ch=home&fetch_identity=true',
    checkReferer: 'https://pan.quark.cn/',
    hint: '推荐「应用内扫码」：用夸克 App 扫码即可自动登录；也可打开网页导入 Cookie',
    isolate: true,
    loginSelectors: ['.first-screen .right', '.login-component', '#登录账号'],
    hideSelectors: ['.feature-screen'], extraCss: '', useLocalStorageToken: false,
  },
  uc: {
    provider: 'uc', name: 'UC 网盘',
    loginUrl: 'https://drive.uc.cn/', scope: 'https://drive.uc.cn',
    authCookies: ['PUVID', '__puus', '__pus', 'drive_uc'],
    cookieScopes: ['https://pc-api.uc.cn', 'https://fast.uc.cn'], readyCookies: [],
    checkUrl: 'https://pc-api.uc.cn/1/clouddrive/member?entry=ft&fr=pc&pr=UCBrowser&fetch_subscribe=true&_ch=home',
    checkReferer: 'https://drive.uc.cn/',
    hint: '内嵌官方登录页扫码：用 UC 浏览器 App 扫码（页面顶部可切微信/UC），登录后自动保存会话；也可导入 Cookie',
    isolate: true,
    loginSelectors: ['.login-component-modal'],
    hideSelectors: ['.rights-list', '.modal-left', '.header-wrap'],
    extraCss: 'html,body{overflow-x:hidden!important;background:#fff!important}' +
      '.flex-wrap{margin:0!important;padding:14px 0 20px!important;min-height:100vh!important}' +
      '.modal-wrap{width:100%!important;justify-content:center!important;align-items:flex-start!important}' +
      '.login-component-modal{box-shadow:0 8px 28px rgba(5,12,26,.12)!important}',
    useLocalStorageToken: false,
  },
  baidu: {
    provider: 'baidu', name: '百度网盘',
    loginUrl: 'https://passport.baidu.com/v2/?login&tpl=netdisk&u=https%3A%2F%2Fpan.baidu.com%2Fdisk%2Fhome',
    scope: 'https://pan.baidu.com',
    authCookies: ['BDUSS'], cookieScopes: [], readyCookies: ['STOKEN'],
    checkUrl: 'https://pan.baidu.com/api/gettemplatevariable?fields=%5B%22bdstoken%22%2C%22uk%22%5D&channel=chunlei&web=1&app_id=250528&clienttype=0',
    checkReferer: 'https://pan.baidu.com/',
    hint: '使用百度 APP 扫码登录；页面会跳转到网盘并自动保存会话',
    isolate: true,
    loginSelectors: ['#TANGRAM__PSP_3__contentWrapper', '.login-wrapper', '.login-form'],
    hideSelectors: ['#TANGRAM__PSP_3__footerWrapper', '.pass-footer', '.app-download'],
    extraCss: '', useLocalStorageToken: false,
  },
  thunder: {
    provider: 'thunder', name: '迅雷云盘',
    loginUrl: 'https://pan.xunlei.com/', scope: 'https://pan.xunlei.com',
    authCookies: ['sessionid', 'userid', 'loginday'],
    cookieScopes: ['https://xunlei.com', 'https://xluser-ssl.xunlei.com'], readyCookies: [],
    checkUrl: '', checkReferer: 'https://pan.xunlei.com/',
    hint: '在下方官方网页中扫码登录，成功后自动读取 Cookie',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: true,
  },
  guangya: {
    provider: 'guangya', name: '光鸭云盘',
    loginUrl: 'https://www.guangyapan.com/home/', scope: 'https://www.guangyapan.com',
    authCookies: ['token', 'access_token', 'refresh_token'],
    cookieScopes: ['https://app.guangyapan.com', 'https://api.guangyapan.com'], readyCookies: [],
    checkUrl: '', checkReferer: 'https://www.guangyapan.com/',
    hint: '在下方官方网页中扫码登录，成功后自动读取 Cookie',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: true,
  },
  // wex/PanConfig 配置中心支持的网盘：本机不内置扫码，统一走浏览器登录 + Cookie 导入。
  pan189: {
    provider: 'pan189', name: '天翼云盘',
    loginUrl: 'https://cloud.189.cn/', scope: 'https://cloud.189.cn',
    authCookies: [], cookieScopes: [], readyCookies: [],
    checkUrl: '', checkReferer: 'https://cloud.189.cn/',
    hint: '在天翼云盘网页登录后复制 Cookie，粘贴到下方保存',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
  pan123: {
    provider: 'pan123', name: '123 云盘',
    loginUrl: 'https://www.123pan.com/', scope: 'https://www.123pan.com',
    authCookies: [], cookieScopes: [], readyCookies: [],
    checkUrl: '', checkReferer: 'https://www.123pan.com/',
    hint: '在 123 云盘网页登录后复制 Cookie，粘贴到下方保存',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
  pan139: {
    provider: 'pan139', name: '移动云盘',
    loginUrl: 'https://yun.139.com/', scope: 'https://yun.139.com',
    authCookies: [], cookieScopes: [], readyCookies: [],
    checkUrl: '', checkReferer: 'https://yun.139.com/',
    hint: '在移动云盘网页登录后复制 Cookie，粘贴到下方保存',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
  pan1me: {
    provider: 'pan1me', name: '一号盘',
    loginUrl: 'https://www.1me.com/', scope: 'https://www.1me.com',
    authCookies: [], cookieScopes: [], readyCookies: [],
    checkUrl: '', checkReferer: 'https://www.1me.com/',
    hint: '在一号盘网页登录后复制 Cookie，粘贴到下方保存',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
  panlian: {
    provider: 'panlian', name: '盘链',
    loginUrl: 'https://www.panlink.cn/', scope: 'https://www.panlink.cn',
    authCookies: [], cookieScopes: [], readyCookies: [],
    checkUrl: '', checkReferer: 'https://www.panlink.cn/',
    hint: '在盘链网页登录后复制 Cookie，粘贴到下方保存',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
  guanying: {
    provider: 'guanying', name: '挂载直链',
    loginUrl: '', scope: '',
    authCookies: [], cookieScopes: [], readyCookies: [],
    checkUrl: '', checkReferer: '',
    hint: '直链挂载通常无需登录，可直接播放；如需鉴权请粘贴 Cookie',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
  woniu: {
    provider: 'woniu', name: '蜗牛 4K',
    loginUrl: 'https://www.woniu4k.com/', scope: 'https://www.woniu4k.com',
    authCookies: [], cookieScopes: [], readyCookies: [],
    checkUrl: '', checkReferer: 'https://www.woniu4k.com/',
    hint: '在蜗牛 4K 网页登录后复制 Cookie，粘贴到下方保存',
    isolate: false, loginSelectors: [], hideSelectors: [], extraCss: '', useLocalStorageToken: false,
  },
};

/**
 * 封面图走本机 /img 中继，对齐上游 relayImageUrl：
 * 图床校验 Referer/UA，WebView 直接 <img src> 会全是破图。
 * 支持 TVBox 常见的 `url@Referer=xxx@User-Agent=xxx` 写法。
 */
export function relayImageUrl(raw: string | null | undefined): string {
  let url = (raw ?? '').trim();
  if (!url) return '';
  let referer = '';
  const parts = url.split('@');
  if (parts.length > 1) {
    url = parts[0].trim();
    for (const p of parts.slice(1)) {
      if (/^Referer=/i.test(p)) referer = p.slice(p.indexOf('=') + 1).trim();
    }
  }
  if (!url.startsWith('http://') && !url.startsWith('https://')) {
    // 相对路径无法在 WebView 解析成有效地址，直接放弃（调用方会显示文字占位）。
    return '';
  }
  if (!referer) {
    if (/doubanio\.com|douban\.com/i.test(url)) referer = 'https://movie.douban.com/';
    else if (/themoviedb\.org|tmdb\.org/i.test(url)) referer = 'https://www.themoviedb.org/';
  }
  const enc = (s: string) => encodeURIComponent(s);
  let out = `http://127.0.0.1:19977/img?u=${enc(url)}`;
  if (referer) out += `&ref=${enc(referer)}`;
  return out;
}

/** 从线路名/错误消息识别需要登录的网盘，对齐上游 drive_line_hint.dart。 */
export function driveHint(text: string): string | null {
  const value = (text || '').trim();
  if (!value) return null;
  if (/quark|夸克/i.test(value)) return 'quark';
  if (/baidu|百度/i.test(value)) return 'baidu';
  if (/aliyun|alipan|阿里(云)?盘/i.test(value)) return 'aliyun';
  if (/(^|[^a-z])uc([^a-z]|$)|优视|优汐/i.test(value)) return 'uc';
  if (/^b\s*站|bilibili|(^|[^a-z])bili([^a-z]|$)|哔哩/i.test(value)) return 'bili';
  if (/(^|[^0-9])115([^0-9]|$)/.test(value)) return '115';
  if (/xunlei|thunder|迅雷/i.test(value)) return 'thunder';
  if (/guangya|光鸭|光雅/i.test(value)) return 'guangya';
  // wex/PanConfig 配置中心网盘（对齐上游 driveProviderOfClassName）。
  if (/天翼|pan189|189云/i.test(value)) return 'pan189';
  if (/(^|[^0-9])123([^0-9]|$)|123云|123盘/i.test(value)) return 'pan123';
  if (/移动云|和彩云|139|pan139/i.test(value)) return 'pan139';
  if (/一号盘|pan1me/i.test(value)) return 'pan1me';
  if (/盘链|panlian/i.test(value)) return 'panlian';
  if (/挂载|直链|guanying/i.test(value)) return 'guanying';
  if (/蜗牛|woniu/i.test(value)) return 'woniu';
  return null;
}

/** 对齐上游 SafeArea：读取 Android 系统栏高度并写入 CSS 变量，避免页面内容顶到状态栏。 */
export async function applySafeArea(): Promise<void> {
  try {
    const insets = await invoke<{ top: number; bottom: number }>('plugin:sniff|window_insets');
    const top = Math.max(0, Number(insets?.top) || 0);
    const bottom = Math.max(0, Number(insets?.bottom) || 0);
    document.documentElement.style.setProperty('--safe-top', `${top}px`);
    document.documentElement.style.setProperty('--safe-bottom-native', `${bottom}px`);
  } catch {
    // 桌面预览 / 插件不可用时保留 CSS env() 兜底。
  }
}

function escHtml(s: string): string {
  return (s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

// ---------- 手动 Cookie / Token 输入（1:1 移植上游 drive_cookie_input.dart） ----------
const DRIVE_AUTH_COOKIE_NAMES: Record<string, string[]> = {
  quark: ['__puus', '__pus', '__puuk', '__pusd'],
  uc: ['PUVID', '__puus', '__pus', 'drive_uc'],
  baidu: ['BDUSS'],
  '115': ['UID', 'CID', 'SEID'],
  bili: ['SESSDATA'],
};
const DRIVE_REQUIRED_COOKIE_NAMES: Record<string, string[]> = {
  '115': ['UID', 'CID', 'SEID'],
};
const DRIVE_COOKIE_DOMAINS: Record<string, string> = {
  quark: 'pan.quark.cn',
  uc: 'drive.uc.cn',
  baidu: 'pan.baidu.com',
  '115': '115.com',
  bili: 'bilibili.com',
  thunder: 'pan.xunlei.com',
  guangya: 'guangyapan.com',
};
const DRIVE_COOKIE_ATTRIBUTES = new Set([
  'path', 'domain', 'expires', 'max-age', 'secure', 'httponly',
  'samesite', 'priority', 'partitioned',
]);
function isTokenDriveProvider(provider: string): boolean {
  return provider === 'thunder' || provider === 'guangya';
}
function normalizeDriveTokenInput(raw: string): string {
  let value = (raw ?? '').trim();
  if ((value.startsWith('"') && value.endsWith('"')) || (value.startsWith("'") && value.endsWith("'"))) {
    value = value.slice(1, -1).trim();
  }
  if (value.toLowerCase().startsWith('bearer ')) value = value.slice(7).trim();
  if (value.startsWith('{') && value.endsWith('}')) {
    try {
      const decoded = JSON.parse(value);
      if (decoded && typeof decoded === 'object') {
        for (const key of ['refresh_token', 'refreshToken', 'access_token', 'accessToken', 'token']) {
          const candidate = (decoded as Record<string, unknown>)[key];
          if (typeof candidate === 'string' && candidate.trim()) return candidate.trim();
        }
      }
    } catch { /* 非 JSON 原样返回 */ }
  }
  return value;
}
function normalizeDriveCookieInput(raw: string): string {
  let text = (raw ?? '').trim();
  if (!text) return '';
  const prefix = text.toLowerCase().indexOf('cookie:');
  if (prefix >= 0) text = text.slice(prefix + 7);
  const quote = text.search(/['"]/);
  if (quote >= 0) text = text.slice(0, quote);
  text = text.replace(/\\\r?\n/g, ' ').replace(/\r/g, '\n');
  const jar = new Map<string, string>();
  for (const part of text.split(/[;\n]/)) {
    const segment = part.trim();
    const eq = segment.indexOf('=');
    if (eq <= 0) continue;
    const name = segment.slice(0, eq).trim();
    const value = segment.slice(eq + 1).trim();
    if (!name || !value || /[=;,\s]/.test(name) || DRIVE_COOKIE_ATTRIBUTES.has(name.toLowerCase())) continue;
    jar.set(name, value);
  }
  return [...jar.entries()].map(([k, v]) => `${k}=${v}`).join('; ');
}
function driveCookieNames(cookie: string): Set<string> {
  const names = new Set<string>();
  for (const part of (cookie || '').split(';')) {
    const segment = part.trim();
    const eq = segment.indexOf('=');
    if (eq <= 0) continue;
    names.add(segment.slice(0, eq).trim());
  }
  return names;
}
function driveCookieIsComplete(provider: string, cookie: string): boolean {
  if (isTokenDriveProvider(provider)) return Boolean((cookie || '').trim());
  const names = driveCookieNames(cookie);
  const auth = DRIVE_AUTH_COOKIE_NAMES[provider] ?? [];
  if (auth.length && !auth.some((n) => names.has(n))) return false;
  const required = DRIVE_REQUIRED_COOKIE_NAMES[provider] ?? [];
  return required.every((n) => names.has(n));
}
function driveCookieMissingHint(provider: string): string {
  if (isTokenDriveProvider(provider)) return 'Token 为空';
  const names = DRIVE_AUTH_COOKIE_NAMES[provider] ?? [];
  if (!names.length) return 'Cookie 为空';
  const required = DRIVE_REQUIRED_COOKIE_NAMES[provider] ?? [];
  if (required.length > 1) {
    return `Cookie 里没有找到完整的登录态字段（需要同时包含 ${required.join(' / ')}），请确认复制的是已登录状态下的完整 Cookie`;
  }
  return `Cookie 里没有找到登录态字段（${names.join(' / ')}），请确认复制的是已登录状态下的完整 Cookie`;
}

/** 该网盘是否已有可用凭据（对齐上游 app.hasDriveAccount），避免重复登录。 */
export async function hasDriveAccount(provider: string): Promise<boolean> {
  try {
    const state = await getState();
    return (state.netdisks ?? []).some(
      (a) => a.provider === provider && Boolean(a.cookie || a.token || a.session),
    );
  } catch {
    return false;
  }
}

/**
 * 详情页播放遇到需要登录的网盘时弹出登录框（对齐上游 promptDriveLogin）：
 * - optional（哔哩）直接放行，绝不拦播放；
 * - 已登录直接放行；
 * - 网页扫码网盘：打开官方登录页 → 粘贴 Cookie；
 * - 支持应用内二维码的（阿里云盘 / 自定义接口）：显示二维码 + 轮询。
 * 登录成功后凭据写入 AppState.netdisks，下一次取链 resolve_play 会自动同步给蜘蛛壳。
 */
export async function promptDriveLogin(
  provider: string,
  message = '',
  force = false,
  /** 设置页主动管理账号时传 true：哔哩也要能扫码/导入 Cookie，不能被"播放免登录"短路。 */
  allowOptional = false,
  /** 没有应用内 CAS 的服务商直接落到 Cookie 页，先打开官方网页登录。 */
  preferCookie = false,
): Promise<boolean> {
  // 哔哩的 Cookie 只是可选增强，没登录也能播低画质，不能弹窗拦住播放。
  if (provider === 'bili' && !allowOptional) return true;
  const config = DRIVE_LOGINS[provider];
  if (!config) return false;
  const tokenDrive = isTokenDriveProvider(provider);
  const authFields = DRIVE_AUTH_COOKIE_NAMES[provider] ?? [];
  const domain = DRIVE_COOKIE_DOMAINS[provider] ?? '网盘官网';
  const optionalCookie = provider === 'bili';
  const cookieTitle = tokenDrive ? `手动输入 Token · ${config.name}` : `手动输入 Cookie · ${config.name}`;
  const cookieHint = tokenDrive
    ? `在浏览器登录 ${domain} 后复制 refresh_token / access_token，支持 Bearer 前缀或 JSON。Token 等同于账号密码，只会保存在本机。`
    : `在浏览器登录 ${domain} 后，打开开发者工具（F12）→ 应用 / 存储 → Cookies，复制该域名下的全部 Cookie；支持 a=b; c=d、每行一个、Cookie: 前缀或 cURL 复制。${optionalCookie ? '没有登录态也能播 360P / 480P，配上后才能拿高清与大会员画质；' : ''}${authFields.length ? `必须包含登录态字段：${authFields.join(' / ')}；` : ''}Cookie 等同于账号密码，只会保存在本机。`;
  const cookiePlaceholder = tokenDrive
    ? 'refresh_token=xxxx 或 {"refresh_token":"xxxx"}'
    : provider === '115'
      ? '例如：UID=xxxx; CID=yyyy; SEID=zzzz; ...'
      : provider === 'bili'
        ? '例如：SESSDATA=xxxx; bili_jct=yyyy; ...'
        : '例如：__puus=xxxx; __pus=yyyy; ...';
  // 已经登录过就不再打扰；但播放失败（force）时必须重新弹框：
  // 凭据会过期，"存过"不等于"能用"，否则会静默放行→重试→再失败，看不到登录框。
  if (!force && await hasDriveAccount(provider)) return true;
  // 同一时刻只允许一个登录框，避免连点叠出多个。
  if (document.querySelector('[data-drive-login]')) return false;

  return await new Promise<boolean>((resolve) => {
    let settled = false;
    let pollTimer = 0;
    let expireTimer = 0;
    // 内嵌网页登录自动轮询（对齐上游 _poll）：打开即扫码，读到登录态自动保存，无需手动点「读取登录结果」。
    let webPollTimer = 0;
    let webPolling = false;
    // 原生内嵌登录 WebView 的布局同步句柄（弹窗关闭时一并释放）。
    let webSlotObserver: ResizeObserver | null = null;
    let onWebResize: (() => void) | null = null;
    let openLoginWinRef: (() => void) | null = null;
    const done = (ok: boolean) => {
      if (settled) return;
      settled = true;
      if (pollTimer) window.clearInterval(pollTimer);
      if (expireTimer) window.clearTimeout(expireTimer);
      if (webPollTimer) window.clearInterval(webPollTimer);
      if (webSlotObserver) { webSlotObserver.disconnect(); webSlotObserver = null; }
      if (onWebResize) { window.removeEventListener('resize', onWebResize); onWebResize = null; }
      // 内嵌 WebView 随弹窗一起关闭，避免残留原生层遮挡主界面。
      if (webLogin) { void netdiskWebLoginClose().catch(() => {}); }
      el.remove();
      resolve(ok);
    };

    // 应用内真扫码：夸克（CAS）、阿里云盘、自定义接口。
    // UC 网盘没有应用内 CAS 扫码（对齐 alist quark_uc login_flow：UC has no QR sign-in；
    // 对齐上游 drive_web_login_dialog.dart：UC 走内嵌 WebView 官方登录页 drive.uc.cn，
    // 页面顶部可切微信/UC 扫码）。之前把 uc 也算 canQr，导致 UC 登录复用夸克 CAS 域
    // （uop.quark.cn / su.quark.cn）弹出夸克二维码。
    const canQr = provider === 'aliyun' || provider === 'quark' || provider === 'custom';
    // 内嵌 WebView 网页登录：打开官方登录页扫码后从 WebView2 自动读 Cookie（含 HttpOnly）。
    // 与上游 drive_web_login_dialog.dart 的 7 家对齐；应用内 CAS 已覆盖的（夸克/UC/阿里）优先走 CAS。
    const webLogin = !canQr && !!WEB_LOGIN_PROVIDERS.includes(provider);
    const el = document.createElement('div');
    el.className = 'overlay overlay--drive';
    el.setAttribute('data-drive-login', '1');
    el.innerHTML = `
      <div class="dl-card${webLogin ? ' dl-card--web' : ''}">
        <div class="dl-card__head">
          <div class="dl-card__heading">
            <h2>登录 ${escHtml(config.name)}</h2>
            <p>${webLogin ? '在下方官方网页中扫码登录，成功后自动保存会话' : '在下方官方网页中扫码登录，成功后自动读取 Cookie'}</p>
          </div>
          <button class="dl-card__x" data-dl-close title="关闭">✕</button>
        </div>
        <div class="dl-card__body">
          <div class="dl-scan">
            ${
              webLogin
                ? `<div class="dl-webview-host" id="dl-webview-host"></div>`
                : `<div class="dl-scan__title">请使用<b>${escHtml(config.name)}APP</b>扫码登录</div>
                   <div class="dl-scan__subtitle">或${escHtml(config.name)}APP扫码登录</div>
                   <div class="dl-qr" id="dl-qr-result"></div>
                   ${
                     provider === 'custom'
                       ? `<input class="dialog-input" id="dl-qr" placeholder="二维码接口 https://…/qr" />
                          <input class="dialog-input" id="dl-poll" placeholder="轮询接口 https://…/poll" style="margin-top:8px" />`
                       : ''
                   }
                   <div class="dl-other">
                     <span>其他登录方式</span>
                   </div>
                   <div class="dl-alt">
                     <button class="dl-alt__btn" data-dl-open><span class="dl-alt__emoji">📱</span> 手机登录</button>
                     <button class="dl-alt__btn" data-dl-wechat><span class="dl-alt__emoji">💬</span> 微信登录</button>
                   </div>
                   <div class="dl-agree">登录表示您已阅读并同意 <a href="#">服务协议</a> 和 <a href="#">隐私政策</a></div>`
            }
          </div>
          <div class="dl-cookie" data-dl-pane="cookie" style="display:none">
            <h3 class="dl-cookie__title">${escHtml(cookieTitle)}</h3>
            <button class="btn-ghost" data-dl-open2 style="width:100%;margin:10px 0">打开 ${escHtml(config.name)} 官方登录页</button>
            <p class="dl-hint">${escHtml(cookieHint)}</p>
            <textarea class="dialog-input" rows="5" id="dl-cookie" placeholder="${escHtml(cookiePlaceholder)}"></textarea>
            <div id="dl-result" style="font-size:12px;margin-top:8px;min-height:18px"></div>
            <p class="dl-cookie__info">保存前会校验字段完整性；${optionalCookie ? '校验失败仍会保存（画质增强不阻断播放）' : '校验通过后凭据会同步给订阅里的蜘蛛源'}。</p>
            <div class="dialog__actions">
              <button class="btn-primary" data-dl-save>校验并保存</button>
            </div>
          </div>
        </div>
        <div class="dl-card__foot">
          <span class="dl-status" id="dl-status">等待扫码...</span>
          <span class="dl-foot-actions">
            <button data-dl-cookie-tab>手动 Cookie</button>
            <button data-dl-qrgo>刷新</button>
            <button data-dl-close>关闭</button>
          </span>
        </div>
      </div>`;

    const result = el.querySelector<HTMLElement>('#dl-result')!;
    const qrResult = el.querySelector<HTMLElement>('#dl-qr-result');
    const statusEl = el.querySelector<HTMLElement>('#dl-status')!;
    const showPane = (pane: 'qr' | 'cookie') => {
      el.querySelector<HTMLElement>('.dl-scan')!.style.display = pane === 'qr' ? '' : 'none';
      el.querySelector<HTMLElement>('.dl-cookie')!.style.display = pane === 'cookie' ? '' : 'none';
      statusEl.textContent = pane === 'qr' ? '等待扫码...' : '手动输入 Cookie';
      if (webLogin) {
        // 原生子 WebView 浮在 DOM 之上：切到手动 Cookie 页必须销毁它，切回扫码页再重建。
        if (pane === 'cookie') void netdiskWebLoginClose().catch(() => {});
        else openLoginWinRef?.();
      }
    };
    // 关闭
    el.querySelectorAll('[data-dl-close]').forEach((b) => b.addEventListener('click', () => done(false)));
    // 手动 Cookie tab
    el.querySelector('[data-dl-cookie-tab]')?.addEventListener('click', () => showPane('cookie'));
    // cookie 卡片里的「打开官方登录页」：回到内嵌扫码页 / 其余走系统浏览器。
    el.querySelectorAll('[data-dl-open], [data-dl-open2]').forEach((b) =>
      b.addEventListener('click', () => {
        if (webLogin) showPane('qr');
        else void openExternal(config.loginUrl).catch(() => {});
      }),
    );
    // 原生内嵌网页登录：在主窗口弹窗占位区创建子 WebView + 自动轮询 WebView2 Cookie（含 HttpOnly）。
    // 对齐上游 drive_web_login_dialog 的 InAppWebView：打开即扫码，登录成功后自动保存会话。
    if (webLogin) {
      const host = el.querySelector<HTMLElement>('#dl-webview-host')!;
      const slotRect = (): WebViewSlotRect => {
        const r = host.getBoundingClientRect();
        return { x: r.left, y: r.top, width: r.width, height: r.height };
      };
      const syncBounds = () => {
        if (settled || host.offsetParent === null) return;
        void netdiskWebLoginBounds(slotRect()).catch(() => {});
      };
      const openLoginWin = () => {
        if (settled) return;
        const rect = slotRect();
        if (rect.width < 100 || rect.height < 100) return;
        void netdiskWebLoginOpen(provider, rect).then(() => {
          statusEl.textContent = '等待扫码...';
          startWebPoll();
          syncBounds();
        }).catch((e) => { statusEl.textContent = `加载失败：${String(e)}`; });
      };
      openLoginWinRef = openLoginWin;
      onWebResize = syncBounds;
      window.addEventListener('resize', onWebResize);
      if (typeof ResizeObserver !== 'undefined') {
        webSlotObserver = new ResizeObserver(() => syncBounds());
        webSlotObserver.observe(host);
      }
      // 单次读取超时保护：任一轮 COM 读取卡住只放弃该轮，绝不让 webPolling 永久为 true。
      const withTimeout = async <T>(p: Promise<T>, ms: number): Promise<T> => {
        let timer = 0;
        try {
          return await Promise.race([
            p,
            new Promise<T>((_, reject) => {
              timer = window.setTimeout(() => reject(new Error('read timeout')), ms);
            }),
          ]);
        } finally {
          if (timer) window.clearTimeout(timer);
        }
      };
      // 读取登录态：静默轮询，登录成功后自动落盘（对齐上游 _poll）。
      const readWebLogin = async () => {
        if (webPolling) return;
        webPolling = true;
        try {
          const cookies = await withTimeout(netdiskWebLoginCookies(provider), 8000);
          if (!cookies) return;
          // 校验登录态 Cookie 是否齐全（对齐上游 authCookies / readyCookies）。
          // 百度等登录页一打开就下发访客 Cookie，只看 authCookies 会误判——
          // 必须同时具备 readyCookies（百度 STOKEN）才认作真实登录。
          const cfg = await withTimeout(netdiskWebLoginConfig(provider), 4000);
          const needed = cfg?.authCookies ?? [];
          const ready = cfg?.readyCookies ?? [];
          const has = (n: string) => cookies.includes(`${n}=`);
          if (needed.length && !needed.some(has)) return;
          if (ready.length && !ready.every(has)) {
            // 对齐上游 drive_web_login_dialog._poll：已扫到登录态但会话 Cookie 未齐。
            statusEl.textContent = '已检测到登录，请在手机确认登录…';
            return;
          }
          // v3.08：对齐上游五个 refresh_*_session，确认真实登录态并吸收新 Set-Cookie
          // （如夸克/UC 下发的 __puus）；明确访客态绝不误判成登录成功。
          const refreshed = await withTimeout(netdiskRefreshSession(provider, cookies), 8000).catch(() => null);
          if (refreshed && refreshed.valid === false) {
            statusEl.textContent = refreshed.message || '登录态已失效，请重新扫码登录…';
            return;
          }
          statusEl.textContent = '登录成功，正在继续播放…';
          await saveNetdisk({ provider, cookie: refreshed?.cookie || cookies, nickname: config.name });
          done(true);
        } catch {
          // 内嵌 WebView2 尚未就绪或读取超时，下一轮继续，静默重试。
        } finally {
          webPolling = false;
        }
      };
      const startWebPoll = () => {
        if (webPollTimer) return;
        // 5 分钟超时（对齐上游 _timeoutTimer）。
        if (expireTimer) window.clearTimeout(expireTimer);
        expireTimer = window.setTimeout(() => {
          if (settled) return;
          statusEl.textContent = '登录超时，请点「刷新」重试';
          if (webPollTimer) window.clearInterval(webPollTimer);
          webPollTimer = 0;
        }, 5 * 60 * 1000);
        webPollTimer = window.setInterval(() => void readWebLogin(), 1500);
      };
      // 底部「手动 Cookie」切到 Cookie 页时停掉自动轮询，避免干扰手动输入。
      el.querySelector('[data-dl-cookie-tab]')?.addEventListener('click', () => {
        if (webPollTimer) { window.clearInterval(webPollTimer); webPollTimer = 0; }
      });
    }
    // 微信登录入口：打开官方页（上游无独立微信 CAS，走官方网页）
    el.querySelector('[data-dl-wechat]')?.addEventListener('click', () => void openExternal(config.loginUrl).catch(() => {}));
    // Cookie 保存
    el.querySelector('[data-dl-save]')?.addEventListener('click', async () => {
      const raw = el.querySelector<HTMLTextAreaElement>('#dl-cookie')!.value;
      if (tokenDrive) {
        const token = normalizeDriveTokenInput(raw);
        if (!token) { result.textContent = '请输入 Token'; return; }
        result.textContent = '保存中…';
        try {
          await saveNetdisk({ provider, token, nickname: config.name });
          done(true);
        } catch (e) {
          result.textContent = `保存失败：${String(e)}`;
        }
        return;
      }
      const cookie = normalizeDriveCookieInput(raw);
      if (!cookie) { result.textContent = '请粘贴 Cookie，格式形如 a=b; c=d'; return; }
      if (!driveCookieIsComplete(provider, cookie)) {
        result.textContent = driveCookieMissingHint(provider);
        return;
      }
      result.textContent = '保存中…';
      try {
        await saveNetdisk({ provider, cookie, nickname: config.name });
        done(true);
      } catch (e) {
        result.textContent = `保存失败：${String(e)}`;
      }
    });
    // 扫码（首次自动触发 + 手动刷新）
    const startQr = async () => {
      if (!qrResult) return; // 内嵌网页登录模式没有二维码容器
      const cfg: NetdiskConfig = { provider };
      if (provider === 'custom') {
        cfg.qrEndpoint = el.querySelector<HTMLInputElement>('#dl-qr')!.value.trim();
        cfg.pollEndpoint = el.querySelector<HTMLInputElement>('#dl-poll')!.value.trim();
        if (!cfg.qrEndpoint) { statusEl.textContent = '请填写二维码接口'; return; }
      }
      showPane('qr');
      statusEl.textContent = '获取二维码中…';
      qrResult.innerHTML = '';
      try {
        const session: QrSession = await netdiskQr(cfg);
        if (!session.qrDataUrl) { statusEl.textContent = '二维码获取失败'; return; }
        const tip = document.createElement('div');
        tip.className = 'dl-qr__tip';
        tip.textContent = session.tip || '请扫描二维码';
        qrResult.innerHTML = `<img src="${escHtml(session.qrDataUrl)}" alt="扫码二维码" />`;
        qrResult.appendChild(tip);
        statusEl.textContent = '等待扫码...';
        if (pollTimer) window.clearInterval(pollTimer);
        if (expireTimer) window.clearTimeout(expireTimer);
        pollTimer = window.setInterval(async () => {
          try {
            const st = await netdiskPoll(cfg, session.state);
            if (st.tip) tip.textContent = String(st.tip);
            const status = String(st.status || '').toUpperCase();
            if (status === 'SCANED' || status === 'WAITING') {
              statusEl.textContent = '已扫描，请在手机上确认...';
            }
            if (status === 'EXPIRED' || status === 'CANCELED') {
              window.clearInterval(pollTimer); statusEl.textContent = String(st.tip || '二维码已失效，请点击刷新');
              return;
            }
            if (status === 'CONFIRMED') {
              window.clearInterval(pollTimer);
              const account = st.account as NetdiskAccount | undefined;
              if (account) {
                await saveNetdisk(account);
                statusEl.textContent = '登录成功，正在继续播放…';
                done(true);
              } else {
                statusEl.textContent = '登录成功';
                showPane('cookie');
              }
            }
          } catch { /* 忽略轮询抖动 */ }
        }, 2000);
        expireTimer = window.setTimeout(() => window.clearInterval(pollTimer), Math.max(session.expiresIn, 60) * 1000);
      } catch (e) {
        statusEl.textContent = `失败：${String(e)}`;
      }
    };
    el.querySelector('[data-dl-qrgo]')?.addEventListener('click', () => {
      // 内嵌网页登录：刷新=重新打开/导航官方登录窗口；其余（CAS 扫码）重新取二维码。
      if (webLogin) {
        if (webPollTimer) { window.clearInterval(webPollTimer); webPollTimer = 0; }
        statusEl.textContent = '正在重新打开登录页…';
        openLoginWinRef?.();
      } else {
        void startQr();
      }
    });
    el.addEventListener('click', (e) => { if (e.target === el) done(false); });
    document.body.appendChild(el);
    if (webLogin) {
      // 原生内嵌登录：DOM 已布局，showPane('qr') 会按占位区坐标创建子 WebView 并开始轮询。
      showPane('qr');
      statusEl.textContent = '等待扫码...';
    } else if (preferCookie) {
      showPane('cookie');
      void openExternal(config.loginUrl).catch(() => {});
    } else {
      // 默认自动获取二维码，用户打开即见码（对齐上游 CAS 扫码体验）
      void startQr();
    }
  });
}
export async function webdavList(config: WebDavConfig, path?: string): Promise<WebDavEntry[]> {
  return invoke<WebDavEntry[]>('webdav_list', { config, path: path ?? null });
}

/** WebDAV 双向同步：拉取远端 → LWW 墓碑合并 → 写回远端（对齐上游 syncViaWebDav）。 */
export async function webdavSync(
  config: WebDavConfig, remotePath: string, deviceName: string,
): Promise<SyncMergeReport> {
  return invoke<SyncMergeReport>('webdav_sync', { config, remotePath, deviceName });
}

/** 上传本机订阅链接到 WebDAV（对齐上游 SubscriptionLinks.upload）。 */
export async function webdavUploadSubscriptions(
  config: WebDavConfig, remotePath: string, selected: string[],
): Promise<number> {
  return invoke<number>('webdav_upload_subscriptions', { config, remotePath, selected });
}

/** 读取远端订阅链接中本机缺的部分（对齐上游 SubscriptionLinks.read）。 */
export async function webdavReadSubscriptions(
  config: WebDavConfig, remotePath: string,
): Promise<Record<string, string>> {
  return invoke<Record<string, string>>('webdav_read_subscriptions', { config, remotePath });
}
export async function parseMagnet(uri: string): Promise<BtInfo> {
  return invoke<BtInfo>('parse_magnet', { uri });
}
export async function probeRange(url: string): Promise<BtStream> {
  return invoke<BtStream>('probe_range', { url });
}

// ---------- 阶段6：蜘蛛运行时 / Syncplay / EPG ----------
export interface RuntimeInfo { kind: string; name: string; available: boolean; path: string; note: string; }
export interface ShellInfo { present: boolean; path: string; size: number; mainClass: string; }
export interface SpiderConfig { kind: string; script: string; engine?: string; action: string; params: unknown; }
export interface Programme { channel: string; title: string; start: string; stop: string; desc: string; category: string; }
export interface SyncRoom { id: string; name: string; media: string; members: string[]; playing: boolean; position: number; updatedAt: number; }

export async function spiderRuntimes(): Promise<RuntimeInfo[]> { return invoke<RuntimeInfo[]>('spider_runtimes'); }
export async function spiderShellInfo(): Promise<ShellInfo> { return invoke<ShellInfo>('spider_shell_info'); }
export async function spiderExecute(config: SpiderConfig): Promise<unknown> { return invoke<unknown>('spider_execute', { config }); }
export interface MpvExtStatus {
  installed: boolean;
  exe: string | null;
  tag: string;
  root: string;
}

export async function mpvExtensionStatus(): Promise<MpvExtStatus> { return invoke<MpvExtStatus>('mpv_extension_status'); }
export async function mpvExtensionInstall(): Promise<MpvExtStatus> { return invoke<MpvExtStatus>('mpv_extension_install'); }
export interface SeekProbeStatus {
  total: number;
  requests: number;
  maxStart: number;
  tailTouched: boolean;
  spanMs: number;
  buckets: number;
  looksSequentialOnly: boolean;
}
export async function seekProbeStatus(): Promise<SeekProbeStatus> { return invoke<SeekProbeStatus>('seek_probe_status'); }
export async function seekProbeReset(): Promise<void> { return invoke<void>('seek_probe_reset'); }
export interface RelaySpeedStatus { totalBytes: number; bytesPerSecond: number; text: string; flowing: boolean; }
export async function relayAccessToken(): Promise<string> { return invoke<string>('relay_access_token'); }
export async function relaySpeedStatus(): Promise<RelaySpeedStatus> { return invoke<RelaySpeedStatus>('relay_speed_status'); }
export async function relaySpeedReset(): Promise<void> { return invoke<void>('relay_speed_reset'); }
export async function chunkProxyUrl(url: string): Promise<string> { return invoke<string>('chunk_proxy_url', { url }); }

/** 播放期间阻止系统休眠 / 关屏（对齐上游 SleepInhibitor）。 */
export async function sleepInhibitorAcquire(): Promise<boolean> { return invoke<boolean>('sleep_inhibitor_acquire'); }
export async function sleepInhibitorRelease(): Promise<boolean> { return invoke<boolean>('sleep_inhibitor_release'); }
export async function sleepInhibitorReleaseAll(): Promise<boolean> { return invoke<boolean>('sleep_inhibitor_release_all'); }
export async function sleepInhibitorStatus(): Promise<{ active: boolean; depth: number }> { return invoke<{ active: boolean; depth: number }>('sleep_inhibitor_status'); }
export async function credentialVaultStatus(): Promise<{ dpapi: boolean; usable: boolean; scheme: string }> { return invoke<{ dpapi: boolean; usable: boolean; scheme: string }>('credential_vault_status'); }
export async function proxyStatus(): Promise<ProxyStatus> { return invoke<ProxyStatus>('proxy_status'); }
export async function epgFetch(url: string, channel?: string): Promise<Programme[]> { return invoke<Programme[]>('epg_fetch', { url, channel: channel ?? null }); }
export async function epgParse(xml: string, channel?: string): Promise<Programme[]> { return invoke<Programme[]>('epg_parse', { xml, channel: channel ?? null }); }
export interface EpgProgram {
  title: string;
  start: string;
  end: string;
  startTime: number;
  endTime: number;
}
export interface EpgEntry { current?: EpgProgram; next?: EpgProgram; }
export async function epgStatus(refresh = false, timeZone = ''): Promise<Record<string, EpgEntry>> {
  return invoke<Record<string, EpgEntry>>('epg_status', { refresh, timeZone: timeZone || null });
}
export interface CatchupResult { url: string; kind: string; }
export async function liveCatchupUrl(
  liveUrl: string,
  catchupSource: string,
  catchupType: string,
  startMs: number,
  endMs: number,
): Promise<CatchupResult | null> {
  return invoke<CatchupResult | null>('live_catchup_url', {
    liveUrl,
    catchupSource,
    catchupType,
    startMs,
    endMs,
    tzOffsetSec: -new Date().getTimezoneOffset() * 60,
  });
}

// ---------- 在线字幕（对齐上游 lib/services/subtitle/*）----------
export interface SubtitleQuery {
  title: string;
  year?: number | null;
  season?: number | null;
  episode?: number | null;
  rawName?: string;
  customKeyword?: string;
}

export interface SubtitleCandidate {
  providerId: string;
  providerName: string;
  id: string;
  title: string;
  language: string;
  format: string;
  downloadUrl: string;
  subname?: string;
  detail?: string;
  videoName?: string;
  episodeHint?: string;
}

export interface SubtitleChoiceInfo { name: string; format: string; byteLength: number; }
export interface SubtitleHealth { count: number; spanSec: number; avgGapSec: number; }
export interface SubtitleDownloadResult {
  path: string;
  name: string;
  format: string;
  choices: SubtitleChoiceInfo[];
  health: SubtitleHealth;
}

export async function subtitleSearch(query: SubtitleQuery): Promise<SubtitleCandidate[]> {
  return invoke<SubtitleCandidate[]>('subtitle_search', { query });
}

export async function subtitleDownload(candidate: SubtitleCandidate): Promise<SubtitleDownloadResult> {
  return invoke<SubtitleDownloadResult>('subtitle_download', { candidate });
}

export async function subtitleSelectCached(candidate: SubtitleCandidate, choiceName: string): Promise<SubtitleDownloadResult> {
  return invoke<SubtitleDownloadResult>('subtitle_select_cached', { candidate, choiceName });
}
export async function syncCreate(name: string, media: string, user: string): Promise<SyncRoom> { return invoke<SyncRoom>('sync_create', { name, media, user }); }
export async function syncJoin(id: string, user: string): Promise<SyncRoom> { return invoke<SyncRoom>('sync_join', { id, user }); }
export async function syncCommand(room: string, action: string, position = 0, user = ''): Promise<SyncRoom> {
  return invoke<SyncRoom>('sync_command', { cmd: { room, action, position, user } });
}
export async function syncList(): Promise<SyncRoom[]> { return invoke<SyncRoom[]>('sync_list'); }
export async function syncPosition(id: string): Promise<number | null> { return invoke<number | null>('sync_position', { id }); }

// ---------- 二级页面：媒体库 / 下载 / 同步 ----------
export interface MediaServer {
  id: string; kind: string; name: string; baseUrl: string; apiKey?: string; userId?: string;
  /** 账号密码登录后的用户名（对齐上游 MediaServer.userName）。 */
  userName?: string;
}
export interface MediaServerInfo { name: string; version: string; }
export interface MediaLibrary { id: string; name: string; }
export interface MediaItem {
  id: string; name: string; subtitle?: string; kind?: string; seriesName?: string;
  seasonNumber?: number; episodeNumber?: number; played?: boolean; positionMs?: number;
  isSeries?: boolean; isPlayable?: boolean;
}
export interface DownloadRecord {
  /** 稳定任务 id，断点续传/暂停/删除都靠它（对齐上游 VideoDownloadRecord 的身份）。 */
  id: string; title: string; url: string;
  /** queued | downloading | paused | cancelled | completed | failed（对齐上游 VideoDownloadStatus）。 */
  status: string;
  /** 已收字节数（对齐上游 receivedBytes）。 */
  size?: number;
  /** 文件总字节数（对齐上游 totalBytes）。 */
  totalBytes?: number;
  /** 0~1 进度（对齐上游 progress）。 */
  progress?: number;
  /** 失败码：network/http/diskFull/other（对齐上游 DownloadFailureCode.wire）。 */
  failureCode?: string;
  /** 落盘路径（.part 或最终文件）。 */
  path?: string;
  /** 下载所需请求头（暂停后续传要用）。 */
  headers?: Record<string, string>;
  /** 最近阶段提示（HLS 分片进度 / 校验阶段，对齐上游 stage）。 */
  stage?: string;
  /** 完成后的 SHA256 校验值。 */
  sha256?: string;
  createdAt?: number;
}
export interface SyncSettings {
  deviceName?: string; deviceId?: string; lanToken?: string;
  remotePath?: string; lastSyncAt?: number; davServerUrl?: string;
}

/** WebDAV 双向同步报告（对齐上游 SyncMergeReport） */
export interface SyncMergeReport {
  historyAccepted?: number; favoritesChanged?: number; skipsChanged?: number;
  profileNamesChanged?: number; remoteDevice?: string; pushed?: boolean;
}

export async function mediaTest(server: MediaServer): Promise<MediaServerInfo> {
  return invoke<MediaServerInfo>('media_server_test', { server });
}
export async function mediaLibraries(server: MediaServer): Promise<MediaLibrary[]> {
  return invoke<MediaLibrary[]>('media_server_libraries', { server });
}
/** 打开媒体库并在拒绝时纠正误填的用户名（对齐上游 openLibraries）。 */
export interface MediaOpenedLibraries {
  server: MediaServer;
  libraries: MediaLibrary[];
}
export async function mediaOpenLibraries(server: MediaServer): Promise<MediaOpenedLibraries> {
  return invoke<MediaOpenedLibraries>('media_server_open_libraries', { server });
}
export async function mediaItems(server: MediaServer, parentId: string, search: string): Promise<MediaItem[]> {
  return invoke<MediaItem[]>('media_server_items', { server, parentId, search });
}
export async function mediaEpisodes(server: MediaServer, seriesId: string): Promise<MediaItem[]> {
  return invoke<MediaItem[]>('media_server_episodes', { server, seriesId });
}
export async function mediaImageUrl(server: MediaServer, itemId: string): Promise<string> {
  return invoke<string>('media_server_image_url', { server, itemId });
}
export async function mediaStreamUrl(server: MediaServer, itemId: string): Promise<string> {
  return invoke<string>('media_server_stream_url', { server, itemId });
}
/** 媒体服务器账号密码登录（对齐上游 signIn）：返回带 token/userId 的配置。 */
export async function mediaSignIn(server: MediaServer, username: string, password: string): Promise<MediaServer> {
  return invoke<MediaServer>('media_server_sign_in', { server, username, password });
}
/** 播放解析结果：源地址 + 请求头（对齐上游 PlayResult）。 */
export interface ResolvedPlayback {
  url: string;
  headers: Record<string, string>;
  sidecars?: SubtitleSidecar[];
}
/** 按集解析真实播放源（对齐上游 resolveEpisode）：PlaybackInfo → 直链 + Authorization 头。 */
export async function mediaResolveEpisode(server: MediaServer, entryUrl: string): Promise<ResolvedPlayback> {
  return invoke<ResolvedPlayback>('media_server_resolve_episode', { server, entryUrl });
}
export async function saveWebdav(account: WebDavAccount): Promise<void> {
  return invoke<void>('save_webdav', { account });
}

// ---------- 自绘标题栏窗口控制 ----------
export async function windowMinimize(): Promise<void> { return invoke<void>('window_minimize'); }
export async function windowToggleMaximize(): Promise<void> { return invoke<void>('window_toggle_maximize'); }
/** 播放器全屏：主窗口级 set_fullscreen（对齐上游桌面端）。 */
export async function windowToggleFullscreen(): Promise<void> { return invoke<void>('window_toggle_fullscreen'); }
export async function windowClose(): Promise<void> { return invoke<void>('window_close'); }
export async function windowSetAlwaysOnTop(on: boolean): Promise<void> { return invoke<void>('window_set_always_on_top', { on }); }
export async function windowTogglePip(): Promise<boolean> { return invoke<boolean>('window_toggle_pip'); }
/** 独立播放器窗口按视频比例切横 / 竖版（对齐上游 video_window_fit.dart）。 */
export async function windowFitVideo(width: number, height: number): Promise<{ width: number; height: number; minWidth: number; minHeight: number } | null> {
  return invoke<{ width: number; height: number; minWidth: number; minHeight: number } | null>('window_fit_video', { width, height });
}
/** 页面顶部拖拽：详情 / 播放器 / 二级及以下页面隐藏全局标题栏时由前端调用。 */
export async function windowStartDrag(): Promise<void> { return invoke<void>('window_start_drag'); }
/** 记住当前窗口尺寸，下次启动恢复（设置页「窗口尺寸」）。 */
export async function windowSaveSize(): Promise<void> { return invoke<void>('window_save_size'); }
/** 读取已记住的窗口尺寸；未记住返回 null。 */
export async function windowGetSize(): Promise<{ width: number; height: number } | null> { return invoke('window_get_size'); }
export async function windowResetSize(): Promise<void> { return invoke<void>('window_reset_size'); }
/** 清空播放缓存（封面图缓存目录），返回清理文件数。 */
export async function clearPlayCache(): Promise<number> { return invoke<number>('clear_play_cache'); }

/** 边播磁盘缓存状态与条目（对齐上游 stream_cache_io.dart::entries / info）。 */
export interface StreamCacheInfo {
  enabled: boolean;
  limitMb: number;
  limitBytes: number;
  entries: number;
  bytes: number;
  pinned: number;
  retained: number;
}
export interface StreamCacheEntryInfo {
  key: string;
  length: number;
  contentType: string;
  sha256: string;
  persistable: boolean;
  touchedMs: number;
  pinned: boolean;
  retained: boolean;
}
export async function streamCacheInfo(): Promise<{ info: StreamCacheInfo; entries: StreamCacheEntryInfo[] }> {
  return invoke('stream_cache_info');
}
export async function streamCacheCompress(quotaMb?: number, includeRetained?: boolean): Promise<{
  reclaimedBytes: number; evictedEntries: number; remainingBytes: number; limitBytes: number;
}> {
  return invoke('stream_cache_compress', { quotaMb, includeRetained });
}
export async function streamCachePin(key: string, pinned?: boolean, retained?: boolean): Promise<boolean> {
  return invoke<boolean>('stream_cache_pin', { key, pinned, retained });
}
/** TVBox 订阅代理规则检查与改写（对齐上游 proxy_rules.dart）。 */
export async function proxyRulesMatch(url: string): Promise<boolean> {
  return invoke<boolean>('proxy_rules_match', { url });
}
export async function proxyRulesRewrite(
  url: string,
  relayBase: string,
  headers?: Record<string, string>,
): Promise<string> {
  return invoke<string>('proxy_rules_rewrite', { url, relayBase, headers });
}
/** 前端关键节点写入运行日志（播放器卡死诊断用，console 不落盘）。 */
export async function logFrontend(message: string): Promise<void> {
  return invoke<void>('log_frontend', { message }).catch(() => {});
}

// ---------- 视频下载（对齐上游 video_download_manager：断点续传 + 进度事件） ----------
/** 后端推送的下载进度事件（字段对齐 Rust DownloadProgress camelCase）。 */
export interface DownloadProgressEvent {
  id: string;
  status: string;       // downloading | paused | cancelled | completed | failed
  receivedBytes: number;
  totalBytes: number;
  progress: number;
  failureCode: string;  // network | http | diskFull | other
  path: string;
  title: string;
  stage?: string;
  sha256?: string;
}
/** 开始或断点续传一个下载任务（同一 id 复用 .part）。 */
export async function downloadStart(id: string, url: string, title: string, headers?: Record<string, string>): Promise<void> {
  return invoke<void>('download_start', { id, url, title, headers: headers ?? {} });
}
/** 暂停：保留 .part，可再次续传。 */
export async function downloadPause(id: string): Promise<boolean> {
  return invoke<boolean>('download_pause', { id });
}
/** 续传：与 downloadStart 等价，语义化别名。 */
export async function downloadResume(id: string, url: string, title: string, headers?: Record<string, string>): Promise<void> {
  return invoke<void>('download_resume', { id, url, title, headers: headers ?? {} });
}
/** 取消：停止任务，保留 .part 由调用方决定是否删除。 */
export async function downloadCancel(id: string): Promise<boolean> {
  return invoke<boolean>('download_cancel', { id });
}
/** 删除任务的 .part 与已完成文件。 */
export async function downloadRemove(id: string): Promise<void> {
  return invoke<void>('download_remove', { id });
}
/** 下载目录的绝对路径。 */
export async function downloadLocalIp(): Promise<string> {
  return invoke<string>('download_local_ip');
}
/** 在系统文件管理器中打开下载目录。 */
export async function downloadOpenDir(): Promise<void> {
  return invoke<void>('download_open_dir');
}

/** v3.08：当前默认路由网络类型（wifi / ethernet / unknown），只查路由表。 */
export async function networkKind(): Promise<string> {
  return invoke<string>('network_kind');
}

/** 预热下一集连接首字节（对齐上游 prefetch_controls 连播预取）。 */
export async function prefetchUrl(url: string, headers?: Record<string, string>): Promise<boolean> {
  return invoke<boolean>('prefetch_url', { url, headers: headers ?? {} });
}

/* ============================================================
 * 手机协助（对齐上游 tv_assist_service_io，协议版本 2）
 * ============================================================ */
export interface TvAssistState {
  phase: 'off' | 'waitingScan' | 'waitingConfirm' | 'connected' | 'ended' | 'expired';
  sessionId?: string;
  memberId?: string;
  tvName: string;
  shortCode?: string;
  pairingUrl?: string;
  phoneLabel?: string;
  createdAtMs?: number;
  expiresAtMs?: number;
  remainingMs?: number;
  canControl?: boolean;
  awaitingConfirm?: boolean;
  message: string;
  hasSubscription?: boolean;
  verifyCode?: string;
}
export interface TvAssistPairRequest {
  requestId: string;
  phoneLabel: string;
  verifyCode: string;
  addressHint: string;
  requestedAtMs: number;
  switchRequest: boolean;
}
export interface TvAssistAction {
  requestId: string;
  action: string;
  params: Record<string, unknown>;
  sessionId?: string;
}

/** 启动手机协助服务（生成配对短码并监听局域网 19880 端口）。 */
export async function tvAssistStart(): Promise<TvAssistState> {
  return invoke<TvAssistState>('tv_assist_start');
}
/** 停止服务、作废旧会话与配对码。 */
export async function tvAssistStop(): Promise<TvAssistState> {
  return invoke<TvAssistState>('tv_assist_stop');
}
/** 刷新配对码（连接中生成换机入口）。 */
export async function tvAssistRefresh(): Promise<TvAssistState> {
  return invoke<TvAssistState>('tv_assist_refresh');
}
/** 查询会话状态。 */
export async function tvAssistState(): Promise<TvAssistState> {
  return invoke<TvAssistState>('tv_assist_state');
}
/** 待电视确认的配对申请（最多一条）。 */
export async function tvAssistPending(): Promise<TvAssistPairRequest[]> {
  return invoke<TvAssistPairRequest[]>('tv_assist_pending');
}
/** 批准配对申请，返回会话状态和首条会话令牌。 */
export async function tvAssistApprove(requestId: string): Promise<{ state: TvAssistState; token: string | null }> {
  const [state, token] = await invoke<[TvAssistState, string | null]>('tv_assist_approve', { requestId });
  return { state, token };
}
/** 拒绝配对申请。 */
export async function tvAssistReject(requestId: string): Promise<TvAssistState> {
  return invoke<TvAssistState>('tv_assist_reject', { requestId });
}
/** 前端完成一个手机动作后回传结果，唤醒等待中的 HTTP 请求。 */
export async function tvAssistActionResult(requestId: string, result: Record<string, unknown>): Promise<void> {
  return invoke<void>('tv_assist_action_result', { requestId, result });
}

/* ============================================================
 * 一起看 Syncplay（对齐上游 party/watch_party + syncplay_client）
 * ============================================================ */
export interface SyncplayState {
  connected: boolean;
  hosting: boolean;
  endpoint: string;
  room: string;
  username: string;
  tls: boolean;
  members: string[];
  fileName: string;
  message: string;
  lastPosition: number;
  lastPaused: boolean;
}
export interface SyncplayEvent {
  kind: string; // connected/disconnected/joined/userJoined/userLeft/fileChanged/chat/state/roster/error
  username: string;
  message: string;
  fileName: string;
  position: number;
  paused: boolean;
  doSeek: boolean;
  setBy: string;
  members: string[];
}

/** 连接 Syncplay 服务器并加入房间（官方端点自动 STARTTLS）。 */
export async function syncplayConnect(endpoint: string, room: string, username: string, useTls?: boolean | null): Promise<SyncplayState> {
  return invoke<SyncplayState>('syncplay_connect', { endpoint, room, username, useTls: useTls ?? null });
}
export async function syncplayDisconnect(): Promise<SyncplayState> { return invoke<SyncplayState>('syncplay_disconnect'); }
export async function syncplayStatus(): Promise<SyncplayState> { return invoke<SyncplayState>('syncplay_status'); }
/** 声明当前播放文件（媒体地址编码进 file.name）。 */
export async function syncplaySetFile(name: string, duration: number): Promise<void> { return invoke<void>('syncplay_set_file', { name, duration }); }
/** 上报播放状态；doSeek=true 表示显式暂停/拖动，会影响房主。 */
export async function syncplayPublish(position: number, paused: boolean, doSeek: boolean): Promise<void> { return invoke<void>('syncplay_publish', { position, paused, doSeek }); }
export async function syncplayChat(message: string): Promise<void> { return invoke<void>('syncplay_chat', { message }); }
export async function syncplayRequestList(): Promise<void> { return invoke<void>('syncplay_request_list'); }

/** 把播放地址编码进 Set.file.name（对齐上游 PartyMedia，浏览器侧 base64url）。 */
export function encodePartyMedia(url: string, title = '', episode = ''): string | null {
  if (!url.trim()) return null;
  const obj: Record<string, string> = { u: url };
  if (title) obj.t = title;
  if (episode) obj.e = episode;
  const bytes = new TextEncoder().encode(JSON.stringify(obj));
  let bin = '';
  for (const b of bytes) bin += String.fromCharCode(b);
  const payload = btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  const encoded = `MISAURL1:${payload}`;
  return encoded.length > 900 ? null : encoded;
}
/** 从 Set.file.name 解出 [url, title, episode]。 */
export function decodePartyMedia(name: string): [string, string, string] | null {
  if (!name.startsWith('MISAURL1:')) return null;
  try {
    let payload = name.slice(9).replace(/-/g, '+').replace(/_/g, '/');
    while (payload.length % 4) payload += '=';
    const bin = atob(payload);
    const bytes = Uint8Array.from(bin, (c) => c.charCodeAt(0));
    const obj = JSON.parse(new TextDecoder().decode(bytes)) as Record<string, string>;
    if (!obj.u || !obj.u.trim()) return null;
    return [obj.u, obj.t || '', obj.e || ''];
  } catch { return null; }
}


// ---------- 本地媒体库 / 局域网同步 / 设备流转 / 迅雷云盘 ----------

export interface LocalMediaFile {
  path: string; name: string; size: number; modifiedMs: number; subtitle: string;
  folder?: string;
  sidecars?: string[];
  excluded?: boolean;
  /** 授权根稳定键 + 规范相对路径（跨根身份隔离，对齐上游 media_library_index）。 */
  rootKey?: string;
  relativePath?: string;
  resourceId?: string;
}

export interface LanDevice {
  id: string; name: string; host: string; port: number; platform: string; lastSeenAt: number;
  baseUrl?: string;
}

export interface LanPing {
  app: string; name: string; schemaVersion: number; flow: boolean; party: boolean; platform: string;
}

export interface LanStatus {
  running: boolean; port: number; devices: LanDevice[];
}

export interface LanFlowPayload {
  vodName: string; episodeName: string; episodeIndex: number; url: string;
  fromDevice: string; flag?: string; positionMs?: number; headers?: Record<string, string>;
  pic?: string; sourceName?: string; sourceKey?: string; vodId?: string;
  sentAtMs?: number; replyPort?: number;
}

export interface LanFlowProgress {
  vodName: string; episodeName: string; episodeIndex: number; positionMs: number;
  durationMs?: number; sourceKey?: string; vodId?: string; fromDevice?: string;
}

export interface LanFlowAck { accepted: boolean; message: string; }

export interface XunleiAccount {
  accessToken?: string; refreshToken?: string; tokenType?: string; expiresAt?: number;
  userId?: string; nickName?: string; deviceId?: string; peerId?: string; enabled?: boolean;
}

export interface XunleiLoginStep {
  needSms: boolean; creditKey: string; smsToken: string; reviewUrl: string;
  sessionId: string; nickName: string; userId: string; message: string; success: boolean;
}

export interface LocalMediaRootStatus {
  rootKey: string; path: string; state: string; message: string;
}
export interface LocalMediaScanReport {
  files: LocalMediaFile[];
  roots: LocalMediaRootStatus[];
  partialFailure: boolean;
}
export async function localMediaScan(limit = 800): Promise<LocalMediaFile[]> {
  return invoke<LocalMediaFile[]>('local_media_scan', { limit });
}
/** v3.08：带根状态与部分失败报告的本地媒体扫描。 */
export async function localMediaScanReport(limit = 800): Promise<LocalMediaScanReport> {
  return invoke<LocalMediaScanReport>('local_media_scan_report', { limit });
}

export async function localMediaTogglePlaylist(path: string, resourceId?: string): Promise<LocalMediaFile[]> {
  return invoke<LocalMediaFile[]>('local_media_toggle_playlist', { path, resourceId });
}

export async function localMediaResetIndex(): Promise<LocalMediaFile[]> {
  return invoke<LocalMediaFile[]>('local_media_reset_index');
}

export async function lanStartServer(): Promise<number> { return invoke<number>('lan_start_server'); }
export async function lanStopServer(): Promise<void> { return invoke<void>('lan_stop_server'); }
export async function lanStatus(): Promise<LanStatus> { return invoke<LanStatus>('lan_status'); }
export async function lanAddresses(): Promise<string[]> { return invoke<string[]>('lan_addresses'); }
export async function lanPing(baseUrl: string): Promise<LanPing> { return invoke<LanPing>('lan_ping', { baseUrl }); }
export async function lanSync(baseUrl: string, token: string): Promise<SyncMergeReport> {
  return invoke<SyncMergeReport>('lan_sync', { baseUrl, token });
}
export async function lanSetReceiveEnabled(enabled: boolean): Promise<void> {
  return invoke<void>('lan_set_receive_enabled', { enabled });
}
export async function lanFlowStart(): Promise<LanDevice[]> { return invoke<LanDevice[]>('lan_flow_start'); }
export async function lanFlowStop(): Promise<LanDevice[]> { return invoke<LanDevice[]>('lan_flow_stop'); }
export async function lanFlowDevices(): Promise<LanDevice[]> { return invoke<LanDevice[]>('lan_flow_devices'); }
export async function lanFlowPush(baseUrl: string, payload: LanFlowPayload): Promise<LanFlowAck> {
  return invoke<LanFlowAck>('lan_flow_push', { baseUrl, payload });
}
export async function lanFlowProgress(baseUrl: string, progress: LanFlowProgress): Promise<void> {
  return invoke<void>('lan_flow_progress', { baseUrl, progress });
}
export async function lanFlowDecision(id: string, accepted: boolean): Promise<boolean> {
  return invoke<boolean>('lan_flow_decision', { id, accepted });
}

export async function xunleiLogin(username: string, password: string): Promise<XunleiLoginStep> {
  return invoke<XunleiLoginStep>('xunlei_login', { username, password });
}
export async function xunleiSendSms(mobile: string): Promise<XunleiLoginStep> {
  return invoke<XunleiLoginStep>('xunlei_send_sms', { mobile });
}
export async function xunleiLoginSms(mobile: string, code: string, creditKey: string, smsToken: string): Promise<XunleiAccount> {
  return invoke<XunleiAccount>('xunlei_login_sms', { mobile, code, creditKey, smsToken });
}
export async function xunleiLoginRefresh(refreshToken: string): Promise<XunleiAccount> {
  return invoke<XunleiAccount>('xunlei_login_refresh', { refreshToken });
}
export async function xunleiLogout(): Promise<XunleiAccount> { return invoke<XunleiAccount>('xunlei_logout'); }
export async function xunleiSetEnabled(enabled: boolean): Promise<XunleiAccount> {
  return invoke<XunleiAccount>('xunlei_set_enabled', { enabled });
}

/** 迅雷云盘离线下载结果（对齐上游 XunleiCloudPlay）。 */
export interface XunleiCloudPlay {
  url: string;
  title: string;
  fileName: string;
  infoHash: string;
  headers: Record<string, string>;
}

export async function xunleiOpenMagnet(magnet: string, title = ''): Promise<XunleiCloudPlay> {
  return invoke<XunleiCloudPlay>('xunlei_open_magnet', { magnet, title });
}

/** DoH 防 DNS 污染状态（对齐上游 `doh_client_io.dart`）。 */
export interface DohStatus {
  enabled: boolean;
  servers: string[];
  cached: number;
  proxyActive: boolean;
}

export interface DohDiagnosis {
  host: string;
  enabled: boolean;
  systemAddresses: string[];
  dohAddress: string | null;
  poisonedSystem: boolean;
  message: string;
}

export async function dohStatus(): Promise<DohStatus> { return invoke<DohStatus>('doh_status'); }
export async function dohDiagnose(host = 'api.themoviedb.org'): Promise<DohDiagnosis> {
  return invoke<DohDiagnosis>('doh_diagnose', { host });
}

/** 直播导出结果（对齐上游 `live/live_export.dart`）。 */
export interface LiveExportResult {
  content: string;
  filename: string;
  format: string;
  channels: number;
  savedPath: string;
}

export async function liveExport(format: 'txt' | 'm3u', name?: string, date?: string, save = true): Promise<LiveExportResult> {
  return invoke<LiveExportResult>('live_export', { format, name, date, save });
}

/** 按片名搜索 TMDB 横图（对齐上游 `artwork_service.dart`）。 */
export async function tmdbBackdrop(title: string, year?: string): Promise<string | null> {
  return invoke<string | null>('tmdb_backdrop', { title, year });
}
export async function tmdbCredentialLabel(apiKey?: string, readToken?: string): Promise<string> {
  return invoke<string>('tmdb_credential_label', { apiKey, readToken });
}

/** 一起看加密邀请码（对齐上游 MISAPARTY1 / party_invite.dart）。 */
export interface PartyInvite {
  endPoint: string;
  room: string;
}

export async function createPartyInvite(endPoint: string, room: string): Promise<string> {
  return invoke<string>('create_party_invite', { endPoint, room });
}
export async function parsePartyInvite(code: string): Promise<PartyInvite | null> {
  return invoke<PartyInvite | null>('parse_party_invite', { code });
}

/** 播放中本地文件占用守卫（对齐上游 playback_in_use.dart）。 */
export async function playbackInUseAdd(path: string): Promise<void> { await invoke('playback_in_use_add', { path }); }
export async function playbackInUseRemove(path: string): Promise<void> { await invoke('playback_in_use_remove', { path }); }
export async function playbackInUsePaths(): Promise<string[]> { return invoke<string[]>('playback_in_use_paths'); }
export async function playbackInUseIsLocked(path: string): Promise<boolean> {
  return invoke<boolean>('playback_in_use_is_locked', { path });
}

/** 旧版应用数据目录迁移（对齐上游 support_dir_migration_io.dart）。 */
export interface MigrationReport {
  migrated: boolean;
  mode: string;
  webviewMigrated: boolean;
  reason: string;
}
export async function migrateLegacySupportDir(): Promise<MigrationReport> {
  return invoke<MigrationReport>('migrate_legacy_support_dir');
}

/** 蜘蛛调试会话（对齐上游 spider_debug_service.dart）。 */
export interface SpiderDebugSnapshot {
  session: string;
  state: string;
  result: string;
  elapsedMs: number;
  requests: string[];
  method: string;
}
export async function spiderDebugStart(method: string, url: string, timeoutMs?: number): Promise<SpiderDebugSnapshot> {
  return invoke<SpiderDebugSnapshot>('spider_debug_start', { method, url, timeoutMs });
}
export async function spiderDebugCancel(sessionId: string): Promise<boolean> {
  return invoke<boolean>('spider_debug_cancel', { sessionId });
}
export async function spiderDebugSnapshot(sessionId: string): Promise<SpiderDebugSnapshot | null> {
  return invoke<SpiderDebugSnapshot | null>('spider_debug_snapshot', { sessionId });
}

/** 本地视频同目录 WebVTT 缩略图数据（对齐上游 local_vtt_io.dart）。 */
export interface TimelinePreviewData {
  vtt: string;
  images: Record<string, string>;
}
export async function timelinePreviewData(videoPath: string): Promise<TimelinePreviewData | null> {
  return invoke<TimelinePreviewData | null>('timeline_preview_data', { videoPath });
}

/** 播放助手偏好与单集观看状态（对齐上游 player_assistant_prefs.dart）。 */
export interface EpisodeWatchStateStore {
  entries: Record<string, {
    key: string;
    status: string;
    positionMs: number;
    durationMs: number;
    updatedAtMs: number;
    evidence: string;
    manualUnwatchedAtMs: number;
    generation: number;
  }>;
  deleted: Record<string, number>;
  generation: number;
  clearGeneration: number;
}
export async function assistantEpisodeStateKey(
  subscriptionKey: string, sourceKey: string, vodId: string,
  episodeName: string, episodeIndex: number, versionId?: string,
): Promise<string> {
  return invoke<string>('assistant_episode_state_key', {
    subscriptionKey, sourceKey, vodId, episodeName, episodeIndex, versionId,
  });
}
export async function assistantWatchApply(
  state: EpisodeWatchStateStore, key: string, positionMs: number, durationMs: number,
  evidence: string, nowMs: number, trustedIdentity: boolean,
  sessionGeneration: number, replayedWatched: boolean,
): Promise<EpisodeWatchStateStore> {
  return invoke<EpisodeWatchStateStore>('assistant_watch_apply', {
    stateJson: JSON.stringify(state), key, positionMs, durationMs, evidence,
    nowMs, trustedIdentity, sessionGeneration, replayedWatched,
  });
}
export async function assistantWatchMark(
  state: EpisodeWatchStateStore, key: string, action: 'unwatched' | 'delete' | 'clear', nowMs: number,
): Promise<EpisodeWatchStateStore> {
  return invoke<EpisodeWatchStateStore>('assistant_watch_mark', {
    stateJson: JSON.stringify(state), key, action, nowMs,
  });
}
export async function assistantWatchStatus(
  state: EpisodeWatchStateStore, key: string, trustedIdentity: boolean, sessionGeneration: number,
): Promise<string> {
  return invoke<string>('assistant_watch_status', {
    stateJson: JSON.stringify(state), key, trustedIdentity, sessionGeneration,
  });
}
export async function assistantBookmarksDedupe(
  items: Array<{ id: string; workKey: string; title: string; episodeName: string; positionMs: number; label: string; createdAt: number }>,
  limit: number,
): Promise<Array<{ id: string; workKey: string; title: string; episodeName: string; positionMs: number; label: string; createdAt: number }>> {
  return invoke('assistant_bookmarks_dedupe', { itemsJson: JSON.stringify(items), limit });
}
export async function assistantSeriesSpeed(speed: number): Promise<number> {
  return invoke<number>('assistant_series_speed', { speed });
}

/** 下一集首片预热（对齐上游 next_episode_preload.dart）。 */
export interface NextEpisodeWarmupSnapshot {
  started: boolean;
  firstSegmentFetched: boolean;
  bytesFetched: number;
  requests: number;
  failure: string;
  canceled: boolean;
  attempted: boolean;
}
export async function preloadNextEpisode(current: string | null, next: string): Promise<NextEpisodeWarmupSnapshot> {
  return invoke<NextEpisodeWarmupSnapshot>('preload_next_episode', { current, next });
}

/** 离线副本播放守卫与缓存身份（对齐上游 offline_playback_hooks.dart）。 */
export interface OfflineRecordView {
  id: string;
  memberId: string;
  subscriptionId: string;
  filePath: string;
  exists: boolean;
  offlinePlayable: boolean;
  title: string;
  sourceKey: string;
  vodId: string;
  versionId: string;
}
export interface OfflineOpenRequest {
  resourceRef: string;
  memberId: string;
  subscriptionId: string;
  familyRestricted: boolean;
  startPositionMs: number;
}
export interface OfflineOpenResult {
  status: string;
  message: string;
  localPath: string;
}
export async function offlinePlaybackCheck(
  record: OfflineRecordView | null, request: OfflineOpenRequest,
): Promise<OfflineOpenResult> {
  return invoke<OfflineOpenResult>('offline_playback_check', { record, request });
}
export async function offlineSourceRefresh(
  requestMemberId: string, activeMemberId: string,
  requestSubscriptionId: string, activeSubscriptionId: string, workId: string,
): Promise<[string, string]> {
  return invoke<[string, string]>('offline_source_refresh', {
    requestMemberId, activeMemberId, requestSubscriptionId, activeSubscriptionId, workId,
  });
}
export async function cacheDownloadIdentity(
  memberId: string, subscriptionId: string, cacheKey: string,
): Promise<{
  memberId: string; scopeKind: string; subscriptionId: string; workId: string;
  episodeToken: string; sourceKey: string; vodId: string; provider: string;
}> {
  return invoke('cache_download_identity', { memberId, subscriptionId, cacheKey });
}

/** 独立成员授权与进度合并内核（对齐上游 progress_merge.dart）。 */
export interface ProgressMergeState {
  grants: Record<string, { authorized: boolean; epoch: number; credentialRef: string }>;
  entries: Record<string, {
    key: string; positionMs: number; durationMs: number;
    sequence: number; generation: number; updatedAtMs: number;
  }>;
  deleted: Record<string, number>;
  generation: number;
  clearGeneration: number;
  pending: Array<{
    viewerId: string; key: string; positionMs: number; durationMs: number; sequence: number;
  }>;
  maxPending: number;
}
export interface PlaybackSession {
  viewerId: string;
  grantEpoch: number;
  mode: 'normal' | 'temporary' | 'incognito';
  generation: number;
  sequence: number;
  replay: boolean;
}
export async function progressMergeAuthorize(
  state: ProgressMergeState, viewerId: string, credentialRef: string,
): Promise<{ state: ProgressMergeState; epoch: number }> {
  return invoke('progress_merge_authorize', {
    stateJson: JSON.stringify(state), viewerId, credentialRef,
  });
}
export async function progressMergeRevoke(
  state: ProgressMergeState, viewerId: string,
): Promise<{ state: ProgressMergeState; epoch: number }> {
  return invoke('progress_merge_revoke', { stateJson: JSON.stringify(state), viewerId });
}
export async function progressMergeOpenSession(
  state: ProgressMergeState, viewerId: string, mode: string, sequence: number, replay: boolean,
): Promise<PlaybackSession> {
  return invoke('progress_merge_open_session', {
    stateJson: JSON.stringify(state), viewerId, mode, sequence, replay,
  });
}
export async function progressMergeApply(
  state: ProgressMergeState, session: PlaybackSession, key: string,
  positionMs: number, durationMs: number, nowMs: number,
): Promise<{ state: ProgressMergeState; accepted: boolean }> {
  return invoke('progress_merge_apply', {
    stateJson: JSON.stringify(state), session, key, positionMs, durationMs, nowMs,
  });
}
export async function progressMergeMaintenance(
  state: ProgressMergeState, op: 'delete' | 'clear' | 'takePending',
  key: string, limit: number,
): Promise<{ state: ProgressMergeState; events: unknown[] }> {
  return invoke('progress_merge_maintenance', {
    stateJson: JSON.stringify(state), op, key, limit,
  });
}

/** v2.98：持久播放入口守卫（对齐上游 persistent_playback.dart）。 */
export interface PersistentPlaybackRequest {
  requestId: string;
  memberId: string;
  scopeKind: string;
  subscriptionId?: string;
  mediaScopeId?: string;
  workId: string;
  episodeToken: string;
  sourceKind?: string;
  resourceRef: string;
  startPositionMs?: number;
  resumeMode?: 'resume' | 'fromStart' | 'newSession';
  allowRecord?: boolean;
  allowReport?: boolean;
  launchedAtMs?: number;
}
export async function persistentPlaybackCheck(
  request: PersistentPlaybackRequest,
  activeMemberId: string,
  activeProfileId: string,
  workTitle: string | null,
  allowsVod: boolean,
  allowsScope: boolean | null,
  savedPositionMs: number,
): Promise<{ allowed: boolean; status: string; resolvedStartPositionMs: number; requestId: string }> {
  return invoke('persistent_playback_check', {
    requestJson: JSON.stringify(request), activeMemberId, activeProfileId,
    workTitle, allowsVod, allowsScope, savedPositionMs,
  });
}

/** v2.98：网盘游客态取链契约（对齐上游 drive_guest.dart）。 */
export async function driveGuestPlan(
  provider: string,
  responseStatus: number,
  responseText: string,
  responseContentType: string,
): Promise<{
  provider: string; apiHost: string; directHost: string; userAgent: string;
  noCookie: boolean; warmTag: string; headers: Record<string, string>;
  ok: boolean; code: number | null; errorText: string; looksLikeHtml: boolean;
}> {
  return invoke('drive_guest_plan', {
    provider, responseStatus, responseText, responseContentType,
  });
}

/** v2.98：多集 M3U 外部播放列表（对齐上游 external_playlist_io.dart）。 */
export async function externalPlaylistCreate(
  episodes: Array<{ name: string; url: string }>,
  currentIndex: number,
  currentUrl: string | null,
  relayBase: string,
): Promise<{ token: string; path: string; content: string; count: number }> {
  return invoke('external_playlist_create', {
    episodesJson: JSON.stringify(episodes), currentIndex, currentUrl, relayBase,
  });
}

/** v2.98：TV 助手导航意图与本地确认守卫（对齐上游 tv_assist_host/*）。 */
export async function tvAssistGuardSet(blocked: boolean): Promise<{ blocked: boolean }> {
  return invoke('tv_assist_guard_set', { blocked });
}
export async function tvAssistIntentDispatch(
  intent: string,
): Promise<{ dispatched: boolean; reason: string; intent: string; pageKeyHint: string | null }> {
  return invoke('tv_assist_intent_dispatch', { intent });
}

/** v2.99：同片同集识别与续播建议（对齐上游 episode_matcher.dart）。 */
export async function episodeMatchEvaluate(query: unknown): Promise<{
  decision: string; isAuto: boolean; reasons: string[]; matches: unknown[];
  candidates: unknown[]; allowCarryProgress: boolean;
  suggestedStartMs: number; restartRecommended: boolean; proposal: unknown; incognito: boolean;
}> {
  return invoke('episode_match_evaluate', { queryJson: JSON.stringify(query) });
}

/** v2.99：历史增量应用与墓碑/LWW 合并（对齐上游 history_progress_applier.dart）。 */
export async function historyProgressApply(input: unknown): Promise<{ items: unknown[]; changed: boolean; reason: string }> {
  return invoke('history_progress_apply', { inputJson: JSON.stringify(input) });
}
export async function historyProgressUpdateInStore(input: unknown): Promise<{ items: unknown[]; changed: boolean; reason: string }> {
  return invoke('history_progress_update_in_store', { inputJson: JSON.stringify(input) });
}
export async function historySnapshotMerge(input: unknown): Promise<{ items: unknown[] }> {
  return invoke('history_snapshot_merge', { inputJson: JSON.stringify(input) });
}
export async function historyPersonalSnapshotMerge(input: unknown): Promise<{ value: unknown; merged: boolean }> {
  return invoke('history_personal_snapshot_merge', { inputJson: JSON.stringify(input) });
}

/** v2.99：追剧可信剧集目录与起播计划（对齐上游 follow_catalog.dart）。 */
export interface FollowEpisodeIdentity {
  token: string; season: number | null; episode: number | null;
  dateOrdinal: string | null; isSpecial: boolean; trusted: boolean;
  untrustedIndex: number | null; isRegular: boolean; order: number | null;
}
export async function followCatalogParseToken(token: string): Promise<FollowEpisodeIdentity> {
  return invoke('follow_catalog_parse_token', { token });
}
export async function followCatalogBuild(input: unknown): Promise<{
  workId: string; episodes: unknown[]; total: number; watchedCount: number;
}> {
  return invoke('follow_catalog_build', { inputJson: JSON.stringify(input) });
}
export async function followCatalogPlanLaunch(input: unknown): Promise<{
  kind: string; reason: string; episode: unknown;
}> {
  return invoke('follow_catalog_plan_launch', { inputJson: JSON.stringify(input) });
}
export async function followCatalogAutoMark(input: unknown): Promise<{ mark: boolean; reason: string }> {
  return invoke('follow_catalog_auto_mark', { inputJson: JSON.stringify(input) });
}

/** v2.99：加固壳 payload 候选选择、首页分类兜底与 shim 安全发布。 */
export async function jarPayloadSelect(input: unknown): Promise<{ candidates: unknown[]; wantedKnown: boolean }> {
  return invoke('jar_payload_select', { inputJson: JSON.stringify(input) });
}
export async function jarPayloadFirstCategory(input: unknown): Promise<unknown> {
  return invoke('jar_payload_first_category', { inputJson: JSON.stringify(input) });
}
export async function jarPayloadClassCount(bytes: number[]): Promise<number> {
  return invoke('jar_payload_class_count', { bytes });
}

/** v2.99：五类源适配器能力矩阵（对齐上游 source_adapters.dart）。 */
export async function sourceAdapterResolve(site: unknown): Promise<{
  family: string; isSpider: boolean; displayName: string;
  supports: Record<string, boolean>; liveError: string | null;
}> {
  return invoke('source_adapter_resolve', { site });
}
export async function sourceAdapterMatrix(sites: unknown[]): Promise<{
  sites: unknown[]; counts: Record<string, number>; total: number;
}> {
  return invoke('source_adapter_matrix', { sites });
}
export async function sourceAdapterSupportsMethod(site: unknown, method: string): Promise<{
  ok: boolean; reason: string; method: string;
}> {
  return invoke('source_adapter_supports_method', { site, method });
}

/** v2.99：网页嗅探注入脚本与候选解析（对齐上游 web_sniffer_scripts.dart）。 */
export async function webSnifferScripts(): Promise<{ hook: string; scan: string }> {
  return invoke('web_sniffer_scripts');
}
export async function webSnifferParseResult(raw: string): Promise<{
  ok: boolean;
  media: Array<{ url: string; mime: string; loaded: boolean; page: string; rank: number }>;
  frames: unknown[];
  failed: boolean;
  candidates: Array<{ url: string; mime: string; loaded: boolean }>;
}> {
  return invoke('web_sniffer_parse_result', { raw });
}

/** v3.00：TVBox 原生配置中心 spider.action(action)。 */
export async function spiderActionInvoke(siteKey: string, action: string): Promise<{
  kind: string; web: string; url: string; parse?: number; text?: string; data?: unknown;
}> {
  return invoke('spider_action_invoke', { siteKey, action });
}
export async function vodPlayableCheck(url: string): Promise<{
  playable: boolean; likelyVideoPage: boolean;
}> {
  return invoke('vod_playable_check', { url });
}
export async function vodContractAggregate(input: {
  items: unknown[]; allItems?: unknown[]; autoExclusions?: Record<string, string>;
}): Promise<{ aggregatedItems: unknown[]; autoExclusions: Record<string, string> }> {
  return invoke('vod_contract_aggregate', { input });
}

/** Kazumi 官方规则仓库索引与单条规则（对齐 _KazumiRulePickerDialog）。 */
export async function kazumiFetchIndex(): Promise<Array<{ name: string; version?: string }>> {
  return invoke('kazumi_fetch_index');
}
export async function kazumiFetchRule(name: string): Promise<Record<string, unknown>> {
  return invoke('kazumi_fetch_rule', { name });
}
export async function kazumiMergeRules(
  installed: unknown[], fetched: unknown[],
): Promise<unknown[]> {
  return invoke('kazumi_merge_rules', { installed, fetched });
}

/** v3.01：多订阅档案与合并导出（对齐 AppState.exportMergedConfig）。 */
export interface ConfigProfile {
  id: string;
  name: string;
  url?: string;
  baseUrl?: string;
  rawJson: string;
  importedAt?: string;
  siteCount: number;
  liveCount: number;
  depotName?: string;
  depotOrder?: number;
  lastRefreshAt?: string;
}
export async function configProfilesList(): Promise<ConfigProfile[]> {
  return invoke('config_profiles_list');
}
export async function configProfileDelete(id: string): Promise<void> {
  return invoke('config_profile_delete', { id });
}
export async function configProfileMergeExport(selectedIds: string[]): Promise<string> {
  return invoke('config_profile_merge_export', { selectedIds });
}
export async function configProfileExportToFile(selectedIds: string[]): Promise<string> {
  return invoke('config_profile_export_to_file', { selectedIds });
}

/** v3.05：同片同集续播与跨源关联决策（对齐 episode_continuation.dart）。 */
export interface ContinuationCandidateArgs {
  siteKey: string;
  siteName?: string;
  flag: string;
  work: Record<string, unknown>;
  episodes: Array<Record<string, unknown>>;
  candidateIndex?: number;
}
export interface ContinuationArgs {
  sourceWork: Record<string, unknown>;
  sourceEpisode: Record<string, unknown>;
  positionMs: number;
  memberKey?: string;
  incognito?: boolean;
  associations?: Record<string, unknown>;
  candidates: ContinuationCandidateArgs[];
  sameSiteDefaultIndex?: number;
}
export interface ContinuationOption {
  candidateIndex: number;
  siteKey: string;
  siteName: string;
  flag: string;
  episodeIndex: number;
  episodeName: string;
  workName: string;
  year: string;
  type: string;
  suggestedStartMs: number | null;
  requiresConfirmation: boolean;
  requiresRuntimeTimelineCheck: boolean;
  fromStartOnly: boolean;
  reasonCodes: string[];
}
export interface ContinuationResult {
  status: 'autoPlay' | 'needsConfirmation' | 'noCandidate';
  message: string;
  options: ContinuationOption[];
  chosen: ContinuationOption | null;
  raw?: Record<string, unknown>;
}
export async function episodeContinuationResolve(args: ContinuationArgs): Promise<ContinuationResult> {
  return invoke('episode_continuation_resolve', { argsJson: JSON.stringify(args) });
}
export async function episodeContinuationLocate(args: ContinuationArgs): Promise<number | null> {
  return invoke('episode_continuation_locate', { argsJson: JSON.stringify(args) });
}
export async function episodeContinuationPairKey(
  source: Record<string, unknown>, candidate: Record<string, unknown>,
): Promise<string> {
  return invoke('episode_continuation_pair_key', {
    sourceJson: JSON.stringify(source), candidateJson: JSON.stringify(candidate),
  });
}

/** v3.05：媒体服务器续播计划与本次播放归属（对齐 media_server_playback.dart）。 */
export interface MediaServerResumePlan {
  action: 'useLocal' | 'useRemote' | 'fromStart' | 'choose';
  positionMs: number;
  needsChoice: boolean;
  local: Record<string, unknown> | null;
  remote: Record<string, unknown> | null;
  reason: string;
}
export interface MediaServerPlaybackOutcome {
  itemId: string;
  positionMs: number;
  durationMs: number;
  played: boolean;
  updatedAtMs: number;
}
export async function mediaServerResumePlan(args: Record<string, unknown>): Promise<MediaServerResumePlan> {
  return invoke('media_server_resume_plan', { argsJson: JSON.stringify(args) });
}
export async function mediaServerPlaybackOutcome(args: Record<string, unknown>): Promise<MediaServerPlaybackOutcome | null> {
  return invoke('media_server_playback_outcome', { argsJson: JSON.stringify(args) });
}

/** v3.05：运行时下载镜像并发测速择优（对齐 download_mirrors.dart）。 */
export async function mirrorRank(urls: string[]): Promise<string[]> {
  return invoke('mirror_rank', { urlsJson: JSON.stringify(urls) });
}

/** v3.06：蜘蛛调用失败归因（对齐 spider_failure.dart）。 */
export interface SpiderFailureInfo {
  kind: string;
  title: string;
  hint: string;
  detail: string;
  actionable: boolean;
  message: string;
}
export async function spiderFailureClassify(
  error: string, runtimeInstalled?: boolean,
): Promise<SpiderFailureInfo> {
  return invoke('spider_failure_classify', { error, runtimeInstalled });
}

/** v3.06：字幕压缩包内条目打分（对齐 subtitle/pick_entry.dart）。 */
export interface ScoredSubtitleEntry { name: string; score: number; bytes: number; }
export async function subtitlePickEntries(
  entries: { name: string; bytes: number }[],
  opts: { videoName?: string; ep?: string } = {},
  limit = 3,
): Promise<ScoredSubtitleEntry[]> {
  return invoke('subtitle_pick_entries', {
    entriesJson: JSON.stringify(entries), optsJson: JSON.stringify(opts), limit,
  });
}

/** v3.06：托管下载文件安全删除守卫与作用域清理（对齐 download_storage_guard.dart / download_scope.dart）。 */
export interface DownloadDeleteDecision {
  allowed: boolean;
  reason: string;
  message: string;
  normalizedPath: string;
}
export interface DownloadScopePlanItem {
  recordId: string;
  title: string;
  filePath: string;
  estimatedBytes: number;
  skipReason: string;
  skipMessage: string;
  willDeleteFile: boolean;
  actionable: boolean;
}
export interface DownloadScopePlan {
  scopeLabel: string;
  deleteFiles: boolean;
  items: DownloadScopePlanItem[];
  actionableCount: number;
  estimatedBytes: number;
  otherMemberCount: number;
  unownedCount: number;
  skipSummary: Record<string, number>;
  skipSummaryText: string;
}
export async function downloadDeleteDecision(args: {
  record: Record<string, unknown>;
  all?: Record<string, unknown>[];
  roots?: string[];
  inUse?: string[];
  shared?: string[];
  allowUnowned?: boolean;
  allowRetained?: boolean;
  snapshot?: Record<string, unknown> | null;
}): Promise<DownloadDeleteDecision> {
  return invoke('download_delete_decision', {
    recordJson: JSON.stringify(args.record),
    allJson: JSON.stringify(args.all ?? []),
    rootsJson: JSON.stringify(args.roots ?? []),
    inUseJson: JSON.stringify(args.inUse ?? []),
    sharedJson: JSON.stringify(args.shared ?? []),
    allowUnowned: args.allowUnowned ?? false,
    allowRetained: args.allowRetained ?? false,
    snapshotJson: args.snapshot ? JSON.stringify(args.snapshot) : null,
  });
}
export async function downloadScopePreview(args: {
  scope: Record<string, unknown>;
  records?: Record<string, unknown>[];
  roots?: string[];
  inUse?: string[];
  shared?: string[];
  snapshots?: Record<string, Record<string, unknown>>;
  deleteFiles?: boolean;
}): Promise<DownloadScopePlan> {
  return invoke('download_scope_preview', {
    scopeJson: JSON.stringify(args.scope),
    recordsJson: JSON.stringify(args.records ?? []),
    rootsJson: JSON.stringify(args.roots ?? []),
    inUseJson: JSON.stringify(args.inUse ?? []),
    sharedJson: JSON.stringify(args.shared ?? []),
    snapshotsJson: JSON.stringify(args.snapshots ?? {}),
    deleteFiles: args.deleteFiles ?? true,
  });
}

/** v3.06：媒体服务器受控进度同步（对齐 media_server_sync.dart）。 */
export interface MediaServerFeaturePlan {
  chapters: boolean;
  trickplay: boolean;
  introSegments: boolean;
  serverProgress: boolean;
  serverWatched: boolean;
}
export interface MediaServerSyncOutcome {
  sent: number;
  failed: number;
  remaining: number;
  skipped: number;
}
export async function mediaServerSyncPlan(
  capabilities: string[], enabled: boolean,
): Promise<MediaServerFeaturePlan> {
  return invoke('media_server_sync_plan', {
    capabilitiesJson: JSON.stringify(capabilities), enabled,
  });
}
export async function mediaServerSyncEnqueue(args: {
  report: Record<string, unknown>;
  binding: Record<string, unknown>;
  enabled: boolean;
  capabilities?: string[];
}): Promise<boolean> {
  return invoke('media_server_sync_enqueue', {
    reportJson: JSON.stringify(args.report),
    bindingJson: JSON.stringify(args.binding),
    enabled: args.enabled,
    capabilitiesJson: JSON.stringify(args.capabilities ?? []),
  });
}
export async function mediaServerSyncStatus(): Promise<MediaServerSyncOutcome> {
  return invoke('media_server_sync_status');
}
export async function mediaServerSyncFlush(args: {
  server: MediaServer;
  serverUserId?: string;
  binding: Record<string, unknown>;
  limit?: number;
}): Promise<MediaServerSyncOutcome> {
  return invoke('media_server_sync_flush', {
    server: args.server,
    serverUserId: args.serverUserId ?? '',
    bindingJson: JSON.stringify(args.binding),
    limit: args.limit ?? 20,
  });
}

// ==== v3.10：上游 Windows 桌面缺口补齐 ====

export async function processJobAdopt(pid: number): Promise<boolean> {
  return invoke<boolean>('process_job_adopt', { pid });
}

export async function parseJsonLenient(text: string): Promise<unknown> {
  return invoke('parse_json_lenient', { text });
}

export async function systemNotificationSupported(): Promise<boolean> {
  return invoke<boolean>('system_notification_supported');
}

export async function systemNotificationPermission(): Promise<boolean> {
  return invoke<boolean>('system_notification_permission');
}

export async function systemNotificationShow(id: string, title: string, body: string): Promise<boolean> {
  return invoke<boolean>('system_notification_show', { id, title, body });
}

export async function systemNotificationCancel(ids: string[]): Promise<void> {
  return invoke<void>('system_notification_cancel', { ids });
}

export async function systemNotificationCancelAll(): Promise<void> {
  return invoke<void>('system_notification_cancel_all');
}

export interface FollowNotificationPayload {
  scope: string;
  workId: string;
  episodeToken: string;
  reminderKey: string;
  versionId?: string | null;
}

export interface FollowClickCheck {
  allowed: boolean;
  reason: string;
  message: string;
  openFollowList: boolean;
  payload: FollowNotificationPayload | null;
}

export async function followNotificationClickHandle(
  raw: string,
  activeScope: string,
): Promise<FollowClickCheck> {
  return invoke<FollowClickCheck>('follow_notification_click_handle', { raw, activeScope });
}

export async function followWorkEndedFromRemarks(remarks: string): Promise<boolean | null> {
  return invoke<boolean | null>('follow_work_ended_from_remarks', { remarks });
}

export async function homeCacheStorePrune(): Promise<number> {
  return invoke<number>('home_cache_store_prune');
}

export async function homeCacheStoreStatus(): Promise<{
  entries: number;
  bytes: number;
  maxEntries: number;
  ttlDays: number;
}> {
  return invoke('home_cache_store_status');
}

/** v3.11：夸克/UC 游客态免登录直链解析（对齐 quark_guest.dart / uc_guest.dart）。 */
export interface DriveGuestResolveResult {
  ok: boolean;
  url: string;
  headers: Record<string, string>;
  message: string;
}

export async function driveGuestResolve(args: {
  provider: string;
  text: string;
  selectedFile?: Record<string, unknown> | null;
  episodeName?: string;
  validate?: boolean;
}): Promise<DriveGuestResolveResult> {
  return invoke('drive_guest_resolve', {
    provider: args.provider,
    text: args.text,
    selectedFileJson: args.selectedFile ? JSON.stringify(args.selectedFile) : null,
    episodeName: args.episodeName ?? '',
    validate: args.validate ?? true,
  });
}

export async function driveExtInspect(ext: string): Promise<{
  alistLoginOrigin: string | null;
  hasAlistLoginBridge: boolean;
}> {
  return invoke('drive_ext_inspect', { ext });
}

export async function driveExtEnrich(
  ext: string,
  tokens: Record<string, string>,
  relayBase: string,
): Promise<string> {
  return invoke('drive_ext_enrich', {
    ext,
    tokensJson: JSON.stringify(tokens),
    relayBase,
  });
}

export async function servePoolKey(
  jarKey: string,
  alistLoginProfile: boolean,
  suffix?: string | null,
): Promise<{ poolKey: string; matches: boolean; crossProfileMatches: boolean }> {
  return invoke('serve_pool_key', { jarKey, alistLoginProfile, suffix: suffix ?? null });
}

export async function historyPlaylistLocate(args: {
  lines: Array<{ name?: string; flag?: string; episodes: Array<{ name?: string; url?: string }> }>;
  flag: string;
  name: string;
  rawUrl: string;
  historyIndex?: number | null;
}): Promise<{ found: boolean; flag: string; index: number; error?: string }> {
  return invoke('history_playlist_locate', { argsJson: JSON.stringify(args) });
}

export async function fileUrlConvert(raw: string): Promise<{ url?: string; path?: string }> {
  return invoke('file_url_convert', { raw });
}

export async function btStreamDecide(args: Record<string, unknown>): Promise<{
  status: string;
  found: boolean;
  error?: string;
}> {
  return invoke('bt_stream_decide', { argsJson: JSON.stringify(args) });
}

export async function catConfigReadCookies(catId: string): Promise<{
  providers: string[];
  imported: Record<string, string>;
}> {
  return invoke('cat_config_read_cookies', { catId });
}

export async function catConfigImportCookies(catId: string): Promise<{
  providers: string[];
  imported: Record<string, string>;
}> {
  return invoke('cat_config_import_cookies', { catId });
}

// === v3.12：ASSRT / 字幕归档 / 检索词 / 无痕偏移 / Windows 渲染 / 离线刷新 / 画面比例 ===
export async function assrtSearchParse(body: string, statusCode = 200): Promise<Array<{
  id: string; title: string; language: string; format: string;
  subname: string; detail: string; episodeHint: string;
}>> {
  return invoke('assrt_search_parse', { body, statusCode });
}

export async function assrtDetailParse(body: string, statusCode = 200): Promise<{
  url: string; filename: string; direct: string; directName: string;
}> {
  return invoke('assrt_detail_parse', { body, statusCode });
}

export async function subtitleArchiveDetect(bytes: number[]): Promise<{
  kind: string | null; needsExternal: boolean; gzName: string | null;
}> {
  return invoke('subtitle_archive_detect', { inputJson: JSON.stringify({ bytes }) });
}

export async function subtitleQueryNormalize(name: string): Promise<{
  title: string; ep: string; variants: string[]; junk: boolean;
  keywords: string[]; buildQuery: string;
}> {
  return invoke('subtitle_query_normalize', { name });
}

export async function subtitleOffsetEphemeral(args: {
  action?: 'write' | 'cleanup';
  text?: string;
  sourcePath?: string;
  offsetMs?: number;
  originalName?: string;
  seq?: number;
}): Promise<{ ok: boolean; path?: string; displayName?: string; removed?: number; message?: string }> {
  return invoke('subtitle_offset_ephemeral', { inputJson: JSON.stringify(args) });
}

export async function windowsRenderDecide(args: Record<string, unknown>): Promise<{
  decoder: string; decoderLabel: string; hwdec: string;
  hwdecOrder: string[] | null; limit: string; limitLabel: string;
  reuse: boolean; statistics: boolean; textureWidth: number; textureHeight: number;
  stats?: Record<string, unknown>;
}> {
  return invoke('windows_render_decide', { inputJson: JSON.stringify(args) });
}

export async function offlineSourceRefreshPlan(args: Record<string, unknown>): Promise<{
  status: string; message: string; siteKey?: string; vodId?: string;
  candidates?: Array<{ flag: string; name: string; url: string; versionTag: string }>;
}> {
  return invoke('offline_source_refresh_plan', { inputJson: JSON.stringify(args) });
}

export async function playerFitDecide(args: Record<string, unknown>): Promise<{
  fit: string; label: string;
  options: Array<{ id: string; label: string }>;
  mpvProps: Record<string, string | number | boolean>;
}> {
  return invoke('player_fit_decide', { inputJson: JSON.stringify(args) });
}

// ---- v3.13：对齐上游 0b0938e921aa 的 12 项纯决策封装 ----

export async function magnetRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('magnet_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function baiduShareRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('baidu_share_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function proxyHostPolicyDecide(args: Record<string, unknown>): Promise<{
  local: boolean; private: boolean; proxyFor: string; noProxy: string;
}> {
  return invoke('proxy_host_policy_decide', { inputJson: JSON.stringify(args) });
}

export async function jsAssetKeyResolve(api: string): Promise<{ assetKey: string | null }> {
  return invoke('js_asset_key_resolve', { inputJson: JSON.stringify({ api }) });
}

export async function syncplayEndpointParse(input: string): Promise<{
  host: string; port: number; label: string; official: boolean; startTls: boolean;
}> {
  return invoke('syncplay_endpoint_parse', { inputJson: JSON.stringify({ input }) });
}

export async function nodeCatVodRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('node_cat_vod_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function artworkMetadataHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('artwork_metadata_handle', { inputJson: JSON.stringify(args) });
}

export async function playerDefaultsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_defaults_handle', { inputJson: JSON.stringify(args) });
}

export async function followGroupRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_group_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function mediaLibraryMemberDecide(args: Record<string, unknown>): Promise<{
  allowed: boolean; reason: string;
}> {
  return invoke('media_library_member_decide', { inputJson: JSON.stringify(args) });
}

export async function catVodScriptValidate(args: Record<string, unknown>): Promise<{
  ok: boolean; text: string; error: string;
}> {
  return invoke('cat_vod_script_validate', { inputJson: JSON.stringify(args) });
}

export async function liveKeyMapDecide(args: Record<string, unknown>): Promise<{
  action: string; digit: number | null;
}> {
  return invoke('live_key_map_decide', { inputJson: JSON.stringify(args) });
}
// ---- v3.14：对齐上游 f633acfa782a 与全量缺失符号审计的 10 项封装 ----
export async function PushHeadersParse(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('push_headers_parse', { inputJson: JSON.stringify(args) });
}
export async function DriveSharePushParse(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('drive_share_push_parse', { inputJson: JSON.stringify(args) });
}
export async function ManifestChildGuardDecide(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('manifest_child_guard_decide', { inputJson: JSON.stringify(args) });
}
export async function SearchQuerySyntaxParse(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('search_query_syntax_parse', { inputJson: JSON.stringify(args) });
}
export async function DownloadPathGuardDecide(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('download_path_guard_decide', { inputJson: JSON.stringify(args) });
}
export async function TvAssistPushDecide(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_push_decide', { inputJson: JSON.stringify(args) });
}
export async function Aria2ArgsDecide(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('aria2_args_decide', { inputJson: JSON.stringify(args) });
}
export async function SearchHealthDecide(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('search_health_decide', { inputJson: JSON.stringify(args) });
}
export async function ConfigParserRulesDecide(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('config_parser_rules_decide', { inputJson: JSON.stringify(args) });
}
export async function DiscoverVocabDecide(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('discover_vocab_decide', { inputJson: JSON.stringify(args) });
}
// ---- v3.15：对齐上游全量缺失符号审计的 11 项封装 ----
export async function jsCurlHttpHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('js_curl_http_handle', { inputJson: JSON.stringify(args) });
}
export async function downloadIdentityHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('download_identity_handle', { inputJson: JSON.stringify(args) });
}
export async function followHostStoreHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_host_store_handle', { inputJson: JSON.stringify(args) });
}
export async function frameCaptureHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('frame_capture_handle', { inputJson: JSON.stringify(args) });
}
export async function audioLoudnessCapabilityHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('audio_loudness_capability_handle', { inputJson: JSON.stringify(args) });
}
export async function backupRestoreFlowHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('backup_restore_flow_handle', { inputJson: JSON.stringify(args) });
}
export async function defaultExternalPlayerHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('default_external_player_handle', { inputJson: JSON.stringify(args) });
}
export async function archiveExtractHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('archive_extract_handle', { inputJson: JSON.stringify(args) });
}
export async function immersiveMetricsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('immersive_metrics_handle', { inputJson: JSON.stringify(args) });
}
export async function followFormatHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_format_handle', { inputJson: JSON.stringify(args) });
}
export async function mediaInfoCompatHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('media_info_compat_handle', { inputJson: JSON.stringify(args) });
}

// ---- v3.16：对齐上游剩余成套真缺口的 15 项封装 ----
export async function textUtilsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('text_utils_handle', { inputJson: JSON.stringify(args) });
}
export async function liveUaPolicyHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('live_ua_policy_handle', { inputJson: JSON.stringify(args) });
}
export async function liveCatchupSheetHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('live_catchup_sheet_handle', { inputJson: JSON.stringify(args) });
}
export async function sleepTimerSheetHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('sleep_timer_sheet_handle', { inputJson: JSON.stringify(args) });
}
export async function siteFavoritesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('site_favorites_handle', { inputJson: JSON.stringify(args) });
}
export async function repoPickerHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('repo_picker_handle', { inputJson: JSON.stringify(args) });
}
export async function offlineRecordTileHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('offline_record_tile_handle', { inputJson: JSON.stringify(args) });
}
export async function prefetchControlsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('prefetch_controls_handle', { inputJson: JSON.stringify(args) });
}
export async function timelinePreviewPainterHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('timeline_preview_painter_handle', { inputJson: JSON.stringify(args) });
}
export async function familyAllowedWorksHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('family_allowed_works_handle', { inputJson: JSON.stringify(args) });
}
export async function familyBackupHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('family_backup_handle', { inputJson: JSON.stringify(args) });
}
export async function followPanelsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_panels_handle', { inputJson: JSON.stringify(args) });
}
export async function followReminderPanelHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_reminder_panel_handle', { inputJson: JSON.stringify(args) });
}
export async function folderBrowseHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('folder_browse_handle', { inputJson: JSON.stringify(args) });
}
export async function appThemeHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('app_theme_handle', { inputJson: JSON.stringify(args) });
}

// ---- v3.17：对齐上游成员身份 / 追剧账本 / 提醒 / 迁移 / 便携数据等 15 项封装 ----
export async function appHttpRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('app_http_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function artworkProbeRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('artwork_probe_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function baiduNativeHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('baidu_native_handle', { inputJson: JSON.stringify(args) });
}
export async function cacheScopeHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('cache_scope_handle', { inputJson: JSON.stringify(args) });
}
export async function configParserRulesExHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('config_parser_rules_ex_handle', { inputJson: JSON.stringify(args) });
}
export async function discoverServiceHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('discover_service_handle', { inputJson: JSON.stringify(args) });
}
export async function downloadBatchRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('download_batch_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function followBookHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_book_handle', { inputJson: JSON.stringify(args) });
}
export async function followReminderModelsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_reminder_models_handle', { inputJson: JSON.stringify(args) });
}
export async function migrationDrillHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('migration_drill_handle', { inputJson: JSON.stringify(args) });
}
export async function mediaLibraryIndexHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('media_library_index_handle', { inputJson: JSON.stringify(args) });
}
export async function memberRuntimeHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('member_runtime_handle', { inputJson: JSON.stringify(args) });
}
export async function playerAssistantPrefsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_assistant_prefs_handle', { inputJson: JSON.stringify(args) });
}
export async function portableAppDataHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('portable_app_data_handle', { inputJson: JSON.stringify(args) });
}
export async function viewerIdentityHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('viewer_identity_handle', { inputJson: JSON.stringify(args) });
}
export async function cacheQuotaSyncHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('cache_quota_sync_handle', { inputJson: JSON.stringify(args) });
}
export async function danmakuSearchHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('danmaku_search_handle', { inputJson: JSON.stringify(args) });
}
export async function danmakuServiceRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('danmaku_service_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function danmakuSelectionHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('danmaku_selection_handle', { inputJson: JSON.stringify(args) });
}
export async function detailOpenerRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('detail_opener_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function historyEpisodeIndexHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('history_episode_index_handle', { inputJson: JSON.stringify(args) });
}
export async function mediaLibraryPlatformRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('media_library_platform_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function mediaServerHistoryHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('media_server_history_handle', { inputJson: JSON.stringify(args) });
}
export async function nextEpisodePreloadRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('next_episode_preload_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function playerChromePrefsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_chrome_prefs_handle', { inputJson: JSON.stringify(args) });
}
export async function playerSheetRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_sheet_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function sourceWebFallbackHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('source_web_fallback_handle', { inputJson: JSON.stringify(args) });
}
export async function subtitlePackageCacheHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('subtitle_package_cache_handle', { inputJson: JSON.stringify(args) });
}
export async function tvAssistDanmakuHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_danmaku_handle', { inputJson: JSON.stringify(args) });
}
export async function tvFileStoreHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_file_store_handle', { inputJson: JSON.stringify(args) });
}
export async function contentFilterRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('content_filter_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function downloadTaskModelHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('download_task_model_handle', { inputJson: JSON.stringify(args) });
}
export async function familyBackupPickerRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('family_backup_picker_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function immersiveGroupRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('immersive_group_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function nameInputRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('name_input_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function playDiagnosisRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('play_diagnosis_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function playerWindowRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_window_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function posterImageRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('poster_image_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function spiderDialogRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('spider_dialog_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function torrentPlayRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('torrent_play_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function updateDialogRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('update_dialog_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function videoDownloadIoRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('video_download_io_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function watchPartyRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('watch_party_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function windowServiceRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('window_service_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function xunleiVerifyRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('xunlei_verify_rules_handle', { inputJson: JSON.stringify(args) });
}
export async function autoLineSwitchHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('auto_line_switch_handle', { inputJson: JSON.stringify(args) });
}

export async function chapterTimelineHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('chapter_timeline_handle', { inputJson: JSON.stringify(args) });
}

export async function danmakuSettingsRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('danmaku_settings_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function danmakuXmlHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('danmaku_xml_handle', { inputJson: JSON.stringify(args) });
}

export async function episodeTargetHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('episode_target_handle', { inputJson: JSON.stringify(args) });
}

export async function followCalendarRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_calendar_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function followReminderSchedulerHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_reminder_scheduler_handle', { inputJson: JSON.stringify(args) });
}

export async function logRedactHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('log_redact_handle', { inputJson: JSON.stringify(args) });
}

export async function networkSpeedSmootherHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('network_speed_smoother_handle', { inputJson: JSON.stringify(args) });
}

export async function payloadSelectionHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('payload_selection_handle', { inputJson: JSON.stringify(args) });
}

export async function playPageUnwrapHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('play_page_unwrap_handle', { inputJson: JSON.stringify(args) });
}

export async function playPerformanceHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('play_performance_handle', { inputJson: JSON.stringify(args) });
}

export async function playbackProgressHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('playback_progress_handle', { inputJson: JSON.stringify(args) });
}

export async function playerWindowSessionHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_window_session_handle', { inputJson: JSON.stringify(args) });
}

export async function shareListingHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('share_listing_handle', { inputJson: JSON.stringify(args) });
}

export async function skipSegmentsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('skip_segments_handle', { inputJson: JSON.stringify(args) });
}

export async function trackLanguageHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('track_language_handle', { inputJson: JSON.stringify(args) });
}

export async function tvAssistTypesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_types_handle', { inputJson: JSON.stringify(args) });
}

export async function customSubtitleProviderHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('custom_subtitle_provider_handle', { inputJson: JSON.stringify(args) });
}

export async function davRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('dav_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function driveCookieInputHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('drive_cookie_input_handle', { inputJson: JSON.stringify(args) });
}

export async function driveCookieMergeHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('drive_cookie_merge_handle', { inputJson: JSON.stringify(args) });
}

export async function esmTransformHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('esm_transform_handle', { inputJson: JSON.stringify(args) });
}

export async function externalPlayersHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('external_players_handle', { inputJson: JSON.stringify(args) });
}

export async function flowPayloadHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('flow_payload_handle', { inputJson: JSON.stringify(args) });
}

export async function hlsPlaylistHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('hls_playlist_handle', { inputJson: JSON.stringify(args) });
}

export async function jsonRepairHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('json_repair_handle', { inputJson: JSON.stringify(args) });
}

export async function kazumiRuleHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('kazumi_rule_handle', { inputJson: JSON.stringify(args) });
}

export async function localVttIndexHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('local_vtt_index_handle', { inputJson: JSON.stringify(args) });
}

export async function movieParserHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('movie_parser_handle', { inputJson: JSON.stringify(args) });
}

export async function partyMediaHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('party_media_handle', { inputJson: JSON.stringify(args) });
}

export async function playResultParserHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('play_result_parser_handle', { inputJson: JSON.stringify(args) });
}

export async function subtitleArchiveKindHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('subtitle_archive_kind_handle', { inputJson: JSON.stringify(args) });
}

export async function subtitleOffsetFilesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('subtitle_offset_files_handle', { inputJson: JSON.stringify(args) });
}

export async function subtitlePackageStoreHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('subtitle_package_store_handle', { inputJson: JSON.stringify(args) });
}

export async function tvAssistPushWaitHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_push_wait_handle', { inputJson: JSON.stringify(args) });
}

export async function ucTvTokenHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('uc_tv_token_handle', { inputJson: JSON.stringify(args) });
}

export async function urlUtilsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('url_utils_handle', { inputJson: JSON.stringify(args) });
}

export async function followCalendarFormatHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_calendar_format_handle', { inputJson: JSON.stringify(args) });
}

export async function followModelsRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_models_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function heroFontsRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('hero_fonts_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function jarSpiderRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('jar_spider_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function liveRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('live_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function progressServiceRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('progress_service_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function runtimeExtensionHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('runtime_extension_handle', { inputJson: JSON.stringify(args) });
}

export async function sleepTimerHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('sleep_timer_handle', { inputJson: JSON.stringify(args) });
}

export async function subtitleShiftHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('subtitle_shift_handle', { inputJson: JSON.stringify(args) });
}

export async function subtitleTextHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('subtitle_text_handle', { inputJson: JSON.stringify(args) });
}

export async function updateAssetRulesHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('update_asset_rules_handle', { inputJson: JSON.stringify(args) });
}

export async function viewingStatsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('viewing_stats_handle', { inputJson: JSON.stringify(args) });
}

export async function followCatalogStateKeyToken(workId: string, stateKey: string): Promise<string | null> {
  return invoke('follow_catalog_state_key_token', { workId, stateKey });
}

export async function followCatalogAutoMarkFinished(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_catalog_auto_mark_finished', { inputJson: JSON.stringify(args) });
}

export async function baiduNativeResolveHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('baidu_native_resolve_handle', { inputJson: JSON.stringify(args) });
}

export async function aria2SidecarHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('aria2_sidecar_handle', { inputJson: JSON.stringify(args) });
}

export async function downloadManagerHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('download_manager_handle', { inputJson: JSON.stringify(args) });
}

export async function kazumiSourceHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('kazumi_source_handle', { inputJson: JSON.stringify(args) });
}

export async function streamCacheScopeHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('stream_cache_scope_handle', { inputJson: JSON.stringify(args) });
}

export async function downloadStorageGuardHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('download_storage_guard_handle', { inputJson: JSON.stringify(args) });
}

export async function updateRevealHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('update_reveal_handle', { inputJson: JSON.stringify(args) });
}

export async function playDiagnosisRecentHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('play_diagnosis_recent_handle', { inputJson: JSON.stringify(args) });
}

export async function NextEpisodePreloadStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('next_episode_preload_state_handle', { inputJson: JSON.stringify(args) });
}

export async function MigrationDrillIoHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('migration_drill_io_handle', { inputJson: JSON.stringify(args) });
}

export async function TvAssistOperationHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_operation_handle', { inputJson: JSON.stringify(args) });
}

export async function MediaServerSyncQueueHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('media_server_sync_queue_handle', { inputJson: JSON.stringify(args) });
}

export async function PlayerAssistantStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_assistant_state_handle', { inputJson: JSON.stringify(args) });
}

export async function FollowBookStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('follow_book_state_handle', { inputJson: JSON.stringify(args) });
}

export async function ViewerProgressServiceHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('viewer_progress_service_handle', { inputJson: JSON.stringify(args) });
}

export async function LocalRelayIoExtHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('local_relay_io_ext_handle', { inputJson: JSON.stringify(args) });
}

export async function LocalImportIoHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('local_import_io_handle', { inputJson: JSON.stringify(args) });
}

export async function DiscoverStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('discover_state_handle', { inputJson: JSON.stringify(args) });
}

export async function TvAssistSessionHostHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_session_host_handle', { inputJson: JSON.stringify(args) });
}

export async function TvAssistActionRouterHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_action_router_handle', { inputJson: JSON.stringify(args) });
}

export async function XunleiCloudAuthHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('xunlei_cloud_auth_handle', { inputJson: JSON.stringify(args) });
}

export async function FileDialogIoHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('file_dialog_io_handle', { inputJson: JSON.stringify(args) });
}

export async function WatchPartyStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('watch_party_state_handle', { inputJson: JSON.stringify(args) });
}

export async function RuntimeInstallStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('runtime_install_state_handle', { inputJson: JSON.stringify(args) });
}

export async function ViewerProgressMergeStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('viewer_progress_merge_state_handle', { inputJson: JSON.stringify(args) });
}

export async function HeroFontsStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('hero_fonts_state_handle', { inputJson: JSON.stringify(args) });
}

export async function LanDiscoveryStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('lan_discovery_state_handle', { inputJson: JSON.stringify(args) });
}

export async function PortableAppDataStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('portable_app_data_state_handle', { inputJson: JSON.stringify(args) });
}

export async function BossKeyStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('boss_key_state_handle', { inputJson: JSON.stringify(args) });
}

export async function ContentFilterStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('content_filter_state_handle', { inputJson: JSON.stringify(args) });
}

export async function JsSpiderStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('js_spider_state_handle', { inputJson: JSON.stringify(args) });
}

export async function MediaLibraryServiceStateHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('media_library_service_state_handle', { inputJson: JSON.stringify(args) });
}

export async function AppStateAggregationHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('app_state_aggregation_handle', { inputJson: JSON.stringify(args) });
}

export async function LocalStoreScopeHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('local_store_scope_handle', { inputJson: JSON.stringify(args) });
}

export async function MemberRuntimeHostHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('member_runtime_host_handle', { inputJson: JSON.stringify(args) });
}

export async function VideoDownloadLifecycleHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('video_download_lifecycle_handle', { inputJson: JSON.stringify(args) });
}

export async function JarSpiderHostHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('jar_spider_host_handle', { inputJson: JSON.stringify(args) });
}

export async function PlayDiagnosisRecorderHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('play_diagnosis_recorder_handle', { inputJson: JSON.stringify(args) });
}

export async function ProxyBridgeReaderHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('proxy_bridge_reader_handle', { inputJson: JSON.stringify(args) });
}

export async function JarServeHostRuntimeHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('jar_serve_host_runtime_handle', { inputJson: JSON.stringify(args) });
}

export async function TvAssistContractV2Handle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_contract_v2_handle', { inputJson: JSON.stringify(args) });
}

export async function LocalStoreCatalogHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('local_store_catalog_handle', { inputJson: JSON.stringify(args) });
}

export async function AppStateProfileOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('app_state_profile_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function AppStateViewerOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('app_state_viewer_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function AppStateRuntimeOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('app_state_runtime_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function PlayerSessionLifecycleHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_session_lifecycle_handle', { inputJson: JSON.stringify(args) });
}

export async function PlayerControllerOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('player_controller_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function VideoDownloadManagerOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('video_download_manager_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function HlsFixtureOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('hls_fixture_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function TvAssistCandidateParsersHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('tv_assist_candidate_parsers_handle', { inputJson: JSON.stringify(args) });
}

export async function DetailPageOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('detail_page_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function UpstreamCorePlatformOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_core_platform_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamModelHelpersHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_model_helpers_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamSourceRuntimeOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_source_runtime_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamDiscoverDownloadOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_discover_download_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamFollowReminderOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_follow_reminder_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamSpiderRuntimeOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_spider_runtime_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamMediaLibraryOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_media_library_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamPlayerPrefetchOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_player_prefetch_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamRelayCacheOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_relay_cache_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamSubtitleSyncOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_subtitle_sync_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamTvAssistViewerOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_tv_assist_viewer_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function UpstreamImmersiveUiOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('upstream_immersive_ui_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V331WindowShellOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v331_window_shell_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V331StandalonePlayerOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v331_standalone_player_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V331PlayRoutingOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v331_play_routing_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V331PlaybackDecisionOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v331_playback_decision_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V331SubtitleServiceOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v331_subtitle_service_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V331NetTransportOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v331_net_transport_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V331SpiderBridgeOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v331_spider_bridge_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332ViewerProgressOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_viewer_progress_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332MediaLibraryOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_media_library_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332DriveShareOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_drive_share_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332SpiderHostOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_spider_host_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332XunleiCloudOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_xunlei_cloud_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332DownloadRulesOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_download_rules_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332SubtitleDiscoverOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_subtitle_discover_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332FollowOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_follow_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V332PlaybackOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v332_playback_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V335UiParityOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v335_ui_parity_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V336UpstreamParityOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v336_upstream_parity_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V337PanelActionOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v337_panel_action_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V338UpstreamCopyOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v338_upstream_copy_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V339UpstreamUiOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v339_upstream_ui_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V340UpstreamContractOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v340_upstream_contract_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V341UpstreamRuntimeContractOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v341_upstream_runtime_contract_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V342UpstreamFullContractOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v342_upstream_full_contract_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V343UpstreamAtomContractOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v343_upstream_atom_contract_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V344UpstreamStructureContractOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v344_upstream_structure_contract_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V345UpstreamCallContractOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v345_upstream_call_contract_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V346SettingsErrorParityOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v346_settings_error_parity_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V347PageInteractionOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v347_page_interaction_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V348ImmersiveInteractionOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v348_immersive_interaction_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V349UpstreamModelContractOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v349_upstream_model_contract_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V350UpstreamModelFieldsOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v350_upstream_model_fields_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V351UpstreamJsonParityOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v351_upstream_json_parity_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V352UpstreamAlgorithmOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v352_upstream_algorithm_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V353UpstreamSyncOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v353_upstream_sync_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V354UpstreamFinalOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v354_upstream_final_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V355PlatformParityOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v355_platform_parity_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V356BuildSupplyChainOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v356_build_supply_chain_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V357UpstreamTestExpectationsOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v357_upstream_test_expectations_ops_handle', { inputJson: JSON.stringify(args) });
}
export async function V358AssetsTestsOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v358_assets_tests_parity_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V360UpstreamExecutableAssertionsOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v360_upstream_executable_assertions_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V361UpstreamAssertionUpgradeOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v361_upstream_assertion_upgrade_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V362UpstreamAssertionFixturesOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v362_upstream_assertion_fixtures_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V363PureAssertionsFinalOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v363_pure_assertions_final_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V364StatefulReplayOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v364_stateful_replay_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V365UpstreamAssertionOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v365_upstream_assertion_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V366FullAssertionsOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v366_full_assertions_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V375VodTransferOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v375_vod_transfer_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V374UpstreamRangeSyncOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v374_upstream_range_sync_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V373PrivateAlgorithmOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v373_private_algorithm_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V372UpstreamRemainingOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v372_upstream_remaining_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V371UpstreamSyncOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v371_upstream_sync_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V370UpstreamFinalOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v370_upstream_final_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V369ProductionAlgorithmBatchOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v369_production_algorithm_batch_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V368ProductionAlgorithmBatchOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v368_production_algorithm_batch_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V367ProductionAlgorithmOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v367_production_algorithm_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function V359UpstreamLiteralsOpsHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('v359_upstream_literals_ops_handle', { inputJson: JSON.stringify(args) });
}

export async function ArtworkJsonParityHandle(args: Record<string, unknown>): Promise<Record<string, unknown>> {
  return invoke('artwork_json_parity_handle', { inputJson: JSON.stringify(args) });
}
