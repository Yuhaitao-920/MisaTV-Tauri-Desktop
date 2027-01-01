import './styles.css';
import avatarUrl from './assets/avatar.png';
import { listen } from '@tauri-apps/api/event';
import {
  acceptEula,
  applySafeArea,
  clearSearchHistory,
  exportBackup,
  defaultSettings,
  exportSkipSegments,
  exportLogs,
  openLogDir,
  openDownloadDir,
  exportReport,
  readLogs,
  fetchDetail,
  fetchHome,
  fetchHomeCached,
  fetchLiveSubscription,
  homeCacheAge,
  importBackup,
  validateBackup,
  backupImportPreview,
  backupRestoreFlowHandle,
  defaultExternalPlayerHandle,
  importLive,
  importLiveText,
  downloadUpdate,
  installUpdate,
  subtitleExportShifted,
  spiderDebugStart,
  spiderDebugCancel,
  spiderDebugSnapshot,
  migrateLegacySupportDir,
  importSubscription,
  mpv,
  normalizeSpiderPlay,
  openExternal,
  recordHistory,
  recordSearch,
  launchExternalPlayer,
  externalPlayerDisplayName,
  externalPlayerKind,
  resolveParse,
  resolvePlay,
  resolveLiveUrl,
  probeLiveStream,
  livePrepareUrl,
  resolveLiveUa,
  saveSkipSegment,
  updateHistoryProgress,
  localMediaScan,
  lanFlowStart,
  lanFlowStop,
  lanFlowDevices,
  lanFlowPush,
  lanFlowProgress,
  lanFlowDecision,
  lanSetReceiveEnabled,
  lanStatus,
  xunleiLogin,
  xunleiSendSms,
  xunleiLoginSms,
  xunleiLoginRefresh,
  xunleiLogout,
  xunleiSetEnabled,
  xunleiOpenMagnet,
  playResult,
  type LanDevice,
  type LanFlowPayload,
  type LanFlowProgress,
  type XunleiAccount,
  hasDriveAccount,
  promptDriveLogin,
  windowMinimize,
  windowToggleMaximize,
  windowTogglePip,
  windowClose,
  windowStartDrag,
  windowSaveSize,
  windowGetSize,
  windowResetSize,
  clearPlayCache,
  streamCacheInfo,
  streamCacheCompress,
  streamCachePin,
  searchVods,
  epgFetch,
  epgStatus,
  relayAccessToken,
  chunkProxyUrl,
  type EpgEntry,
  tvAssistActionResult,
  type TvAssistAction,
  downloadStart,
  downloadPause,
  downloadResume,
  downloadCancel,
  downloadRemove,
  downloadLocalIp,
  downloadOpenDir,
  probeSites,
  circuitSnapshot,
  circuitReset,
  memberHistory,
  memberFavorites,
  toggleFavorite,
  updateFavorite,
  markFavoriteSeen,
  checkFavoriteUpdates,
  toggleLiveFavorite,
  removeHistory,
  HOLD_RATE_CHOICES,
  holdRateLabel,
  normalizeHoldRate,
  type AppSettings,
  type AppState,
  type DownloadProgressEvent,
  type ProxyConfig,
  proxyStatus,
  mpvExtensionInstall,
  mpvExtensionStatus,
  seekProbeStatus,
  type LiveChannel,
  type LiveUaPolicy,
  type LiveUaRule,
  type SourceHealth,
  type Vod,
  type VodCategory,
  type VodList,
  dohStatus,
  dohDiagnose,
  credentialVaultStatus,
  tmdbBackdrop,
  tmdbCredentialLabel,
  liveExport,
  assistantBookmarksDedupe, assistantSeriesSpeed,
  assistantWatchMark, assistantWatchStatus, assistantWatchApply,
  progressMergeAuthorize, progressMergeRevoke, progressMergeOpenSession,
  progressMergeApply, progressMergeMaintenance,
  offlinePlaybackCheck, cacheDownloadIdentity, offlineSourceRefresh,
  type EpisodeWatchStateStore, type ProgressMergeState,
} from './api';
import { fetchText, localImportRewrite, V335UiParityOpsHandle } from './api';
import { openV336Panel } from './v336-panels';
import { openV338UpstreamCopyPanel } from './v338-upstream-copy';
import { openV339UpstreamUiPanel, renderUpstreamCopy } from './v339-upstream-ui';
import { v348UpstreamCopy } from './v348-immersive-logic';
import { openV340ContractsPanel } from './v340-upstream-contracts';
import { openV341RuntimePanel } from './v341-upstream-runtime';
import { openV342FullPanel } from './v342-upstream-full';
import { openV343AtomsPanel } from './v343-upstream-atoms';
import { openV344StructPanel } from './v344-upstream-structure';
import { openV345CallsPanel } from './v345-upstream-calls';
import { openV346SettingsErrorPanel } from './v346-settings-error';
import { openV347PageInteractionPanel } from './v347-page-interaction';
import { openV348ImmersiveInteractionPanel } from './v348-immersive-interaction';
import { openV349UpstreamModelsPanel } from './v349-upstream-models';
import { openV350ModelFieldsPanel } from './v350-upstream-model-fields';
import { openV351JsonParityPanel } from './v351-upstream-json-parity';
import { openV352AlgorithmsPanel } from './v352-upstream-algorithms';
import { openV353UpstreamSyncPanel } from './v353-upstream-sync';
import { openV354UpstreamFinalPanel } from './v354-upstream-final';
import { openV355PlatformParityPanel } from './v355-platform-parity';
import { openV356SupplyChainPanel } from './v356-build-supply-chain';
import { openV357UpstreamTestsPanel } from './v357-upstream-tests';
import { openV358AssetsTestsPanel } from './v358-assets-tests';
import { openV362FixturesPanel } from './v362-upstream-fixtures';
import { openV363FixturesPanel } from './v363-upstream-fixtures';
import { openV368ProdPanel } from './v368-production-algorithms';
import { openV371ProdPanel } from './v371-upstream-sync';
import { openV373ProdPanel } from './v373-private-algorithms';
import { openV374ProdPanel } from './v374-private-algorithms';
import { openV375ProdPanel } from './v375-private-algorithms';
import { openV372ProdPanel } from './v372-upstream-sync';
import { openV370ProdPanel } from './v370-upstream-final';
import { openV369ProdPanel } from './v369-production-algorithms';
import { openV367ProdPanel } from './v367-production-algorithms';
import { openV366FullPanel } from './v366-full-assertions';
import { openV365UpstreamPanel } from './v365-upstream-parity';
import { openV364ReplayPanel } from './v364-stateful-replay';
import { openV361UpgradePanel } from './v361-upstream-upgrade';
import { openV360AssertionsPanel } from './v360-upstream-assertions';
import { openV359LiteralsPanel } from './v359-upstream-literals';
import { describeAppError } from './app-error';
import { PREFETCH_MODE_LABELS, parseDownloadSettings } from './prefetch-settings';
import { lookupPlaybackProgress, playbackProgressKey } from './playback-progress';
import { buildPlaybackTarget } from './playback-target';
import { EpisodeQualities } from './quality-rules';
import { effectiveNavPosition } from './nav-position';
import { classifyFailure, failureText } from './play-rules';
import { loadQuotes } from './quote-store';
import { normalizeDanmakuBlockWords } from './danmaku-rules';
import { showSpecialThanksSheet } from './special-thanks';
import { parseTmdbCredential, resolveTmdbCredential, tmdbCredentialLabel as tmdbLabel } from './tmdb-rules';
import { localMediaFilePath, localMediaFileUri } from './trusted-local-media';
import { viewingYears, summarizeViewingYear, formatViewingDuration, dayHeatLevel } from './viewing-stats';
import { lineStats } from './line-stats';
import { fallbackRankFlags, sourceRankingFlags, sourceAutoSwitchVerdict } from './source-ranking';
import { recentPlaybackPerformance, recentDiagnosisReports } from './pages/player';
import {
  CHROME_ACTION_IDS, loadChromePrefs, saveChromePrefs, visibleChromeOrder,
  reorderChromeAction, setChromeHidden,
} from './chrome-prefs';
import {
  PLAYER_SHORTCUT_IDS, CODE_TO_KEY_ID, loadPlayerShortcuts, savePlayerShortcuts,
  rebindPlayerShortcut, restoreDefaultShortcuts, playerShortcutLabel,
  logicalKeyDisplayName,
} from './player-shortcuts';
import { resolveHistoryResume } from './history-resume';
import { checkUpdate, checkUpdateOnStartup } from './update';
import {
  startReminderScheduler, runReminderCheck, requestNotificationPermission,
  loadReminderConfig, saveReminderConfig, type ReminderDeps,
} from './reminder';
import {
  heroFontPacks, installedHeroFonts, restoreInstalledFonts, downloadHeroFont,
  importHeroFont, removeHeroFont, resolveHeroFontFamily,
} from './hero-fonts';
import { bindNav, renderNav, tabs, updateNavActive, type TabKey } from './components/nav';
import { icons } from './components/icons';
import { store } from './store';
import { bindHome, renderHome, type ResumePick } from './pages/home';
import {
  resolveFilterConfig, filterActive, blocksVod, blocksCategory,
  type ContentFilterConfig,
} from './content-filter';
import {
  bindImmersive, renderImmersiveHome, applyImmersiveMetrics,
  wrapImmersive, renderImmersiveSearch, renderImmersiveLive, renderImmersiveLibrary,
} from './pages/immersive';
import {
  renderImmersiveRail, bindImmersiveRail, updateImmersiveRailActive,
} from './immersive-rail';
import { shouldRestoreFocus, pickRestoreTarget } from './immersive-focus';
import { isDragHeaderTarget } from './drag-header';
import { sortSidecars, type SubtitleSidecar } from './subtitle-sidecar';
import { ctrlDigitTabIndex, isFindShortcut, isPlainEscape } from './shortcuts';
import { episodeSignature, matchEpisodeIndex, nextLineCandidates } from './line-match';
import { resolveLoginProvider } from './drive-provider';
import { resolveDriveLineHint, shouldPromptDriveLogin, driveLoginPromptText } from './drive-line-hint';
import { buildSameSiteContinuationArgs, verifyLineSwitchContinuation } from './episode-continuation';
import { danmakuQueryCandidates, episodeFieldFromName, formatCandidateLabel } from './danmaku-query';
import { customEndpointsText, mergeEndpoints, readDanmakuEndpoints, saveDanmakuEndpoints } from './danmaku-endpoints';
import {
  spiderFailureClassify,
  mediaServerSyncEnqueue, mediaServerSyncFlush, mediaServerSyncPlan,
} from './api';
import { bindSearch, renderSearch, activeSearchRound } from './pages/search';
import { bindLive, renderLive } from './pages/live';
import { bindLibrary, renderLibrary, type LibraryTab } from './pages/library';
import { bindFollow, renderFollow, buildFollowWorks, type FollowView } from './pages/follow';
import { shouldAutoArchive } from './follow-rules';
import { resolveEpisodeIndexForTarget, canonicalEpisodeTokenForName } from './matching-rules';
import {
  FamilyAllowanceBook, familyContentVerdict, type FamilyAllowance,
} from './family-rules';
import { installHoverMarquee } from './hover-marquee';
import { openAssociationPanel, emptyAssociationStore, type AssociationStoreData } from './association-panel';
import { applyChildPreset, validateMemberDraft, FAMILY_NAME_MAX_LENGTH } from './family-member-editor';
import { tvAssistGuardSet, tvAssistIntentDispatch, externalPlaylistCreate, persistentPlaybackCheck, driveGuestPlan, driveGuestResolve, catConfigImportCookies, webSnifferScripts, webSnifferParseResult, spiderActionInvoke, kazumiFetchIndex, kazumiFetchRule, kazumiMergeRules, configProfilesList, configProfileExportToFile, followNotificationClickHandle, systemNotificationShow, windowsRenderDecide, playDiagnosisRulesHandle, playPageUnwrapHandle, V362UpstreamAssertionFixturesOpsHandle, type ConfigProfile } from './api';
import { decideSpiderAction } from './spider-action';
import { defaultMergeSelection, toggleMergeSelection, toggleAllMergeSelection, mergeToggleAllLabel, mergeProfileSubtitle, mergeExportIds, profileHasContent } from './merge-export';
import { showRepoPicker } from './repo-picker';
import { buildViewingEvent, appendViewingEvents } from './viewing-event-bridge';
import {
  flowActiveGate, isFlowDeviceOnline, normalizeFlowManualAddress,
  shouldExitLocalPlayerOnPush, shouldStopFlowOnSheetClose,
} from './flow-device-sheet';
import { validateFollowGroupName } from './follow-panels';
import { WEB_SNIFF_HOOK_SCRIPT, WEB_SNIFF_SCAN_SCRIPT, parseWebSniffResult } from './web-sniffer';
import { vodIsFolder, vodIsAction, actionResultKind } from './vod-contract';
import {
  sortKazumiIndex, toggleKazumiSelection, kazumiToggleAllLabel, mergeKazumiSelection, kazumiRuleName,
} from './kazumi-picker';
import { bindFeatures, renderFeatures, openFeatureDialog, pushPlayDialog } from './pages/features';
import { bindSettings, renderSettings, initLoudnessCapability, APP_VERSION, WINDOWS_DECODER_LABELS, TEXTURE_LIMIT_LABELS, type SettingsPageKey } from './pages/settings';
import { PLAYER_FIT_OPTIONS, playerFitLabel } from './player-fit';
import { bindDetail, lineBlockKey, parseLines, renderDetail, applyTmdbBackdrop } from './pages/detail';
import { bindPlayer, renderPlayer, setSyncplayActive, type LivePlayerInfo, type LiveLine } from './pages/player';
import {
  renderDavBrowse, bindDavBrowse,
  renderMediaLibrary, bindMediaLibrary, type MediaTab,
  renderDownloads, bindDownloads,
  renderSync, bindSync,
  renderLivePlayer, bindLivePlayer, type LiveCtx,
  type DavServer,
  type MediaServerSyncContext,
} from './pages/secondary';

const eulaTerms = [
  '本软件是本地播放器与信息聚合客户端，仅用于个人学习、研究与技术交流，不提供、不存储、不分发任何音视频内容。',
  '软件不内置任何影视源、解析接口或直播源。所有订阅源、直播源均由你自行提供，其内容与合法性由你自行负责。',
  '请遵守你所在地区的法律法规及内容服务条款，不得将本软件用于商业用途或任何违法用途。',
  '使用本软件产生的一切后果由你自行承担；开发者不对第三方内容的可用性、合法性或安全性负责。',
  '软件无账号、无遥测，数据只保存在本机。',
];

const app = document.querySelector<HTMLDivElement>('#app')!;
let currentTab: TabKey = 'home';
type Overlay = 'none' | 'detail' | 'player' | 'secondary';
let overlay: Overlay = 'none';
/** 二级独立页（对齐上游 DavBrowsePage / MediaLibraryPage / SyncPage / VideoDownloadsPage / LivePlayerPage）。 */
type SecondaryState =
  | { kind: 'dav'; server: DavServer }
  | { kind: 'media'; tab: MediaTab }
  | { kind: 'downloads' }
  | { kind: 'sync' }
  | { kind: 'follow'; view: FollowView }
  | { kind: 'live-player'; ctx: LiveCtx };
let secondary: SecondaryState | null = null;
/** 追剧日历当前周偏移（0=本周，负数=过去，正数=未来；对齐上游 weekOffset）。 */
let followCalWeek = 0;
/** 追剧中心「全选当前」选中的作品 ID（对齐上游 follow_center 多选分组）。 */
let followSelectedWorks: string[] = [];
/** 观看统计当前年份（0=自动取有数据的最新年份；对齐上游 ViewingStats.years 选择）。 */
let statsYear = 0;

/** 页面历史栈：支持详情页 → 播放器 → 二级页逐层返回上一级（对齐上游 Navigator.pop）。 */
interface NavSnapshot {
  overlay: Overlay;
  secondary: SecondaryState | null;
  tab: TabKey;
  title: string;
  vod: Vod | null;
  playUrl: string;
  playHeaders: Record<string, string>;
  episodes: Array<{ name: string; url: string }>;
}
const navStack: NavSnapshot[] = [];
function pushHistory() {
  navStack.push({
    overlay,
    secondary,
    tab: currentTab,
    title: currentTitle,
    vod: currentVod,
    playUrl: currentPlayUrl,
    playHeaders: currentPlayHeaders,
    episodes: currentEpisodes,
  });
}

let currentTitle = '';
let currentVod: Vod | null = null;
let currentPlayUrl = '';
let currentPlayHeaders: Record<string, string> = {};
/** 本次取链的同集多清晰度流（对齐上游 EpisodeQualities）：仅本次播放生命周期使用。 */
let currentQualities: EpisodeQualities | null = null;
/** 当前选中的清晰度标签（供播放器高亮）。 */
let currentQualityLabel = '';
/** 本次取链的随片字幕（蜘蛛 subs / 媒体服务器外挂流 / 同目录字幕），不写历史。 */
let currentSidecars: SubtitleSidecar[] = [];
/** 切换清晰度重进播放器时保留的清晰度组（skipResolve 时消费一次）。 */
let pendingQualities: EpisodeQualities | null = null;
/** 已知直播频道索引（含 #EXTINF 的 UA/Referer），按 url 取回放统计时补 header。
 *  直播频道经多条链路（live 页 / live-player 页 / 频道选择弹窗）进入播放，
 *  统一在这里登记，避免沿每层 hander 透传 channel 对象。 */
const liveChannelIndex = new Map<string, { ua?: string; referer?: string; origin?: string }>();
function rememberLiveChannels(channels: Array<{ url: string; ua?: string; referer?: string; origin?: string }>): void {
  for (const c of channels) if (c?.url) liveChannelIndex.set(c.url, c);
}
/** 直播订阅展开缓存（按订阅入口 URL）：直播页展开与起播失败跨订阅兜底共用，
 *  刷新直播页时清空重新拉取。 */
const liveSubscriptionCache = new Map<string, LiveChannel[]>();
async function fetchLiveSubscriptionCached(url: string): Promise<LiveChannel[]> {
  const hit = liveSubscriptionCache.get(url);
  if (hit) return hit;
  const list = await fetchLiveSubscription(url);
  liveSubscriptionCache.set(url, list);
  rememberLiveChannels(list);
  return list;
}
/** 进入播放器前的原始选集地址：看门狗换源重取时必须用它重新 resolve_play，
 *  currentPlayUrl 是已解析出的 /chunk 代理地址，不能当成源地址再解析。 */
let currentPlaySourceUrl = '';
/** 看门狗换源重取的续播起点（秒）：对齐上游 openEpisode(startMs: resume)。
 *  仅在下一次进入播放器时消费一次，随后清零，避免影响正常点播/换集。 */
let pendingResumeAt = 0;
/** 媒体服务器时间轴解析出的可靠片头/片尾（秒）：下一次进入播放器时消费一次，仅本次生效。 */
let pendingMediaServerSkip: { intro: number; outro: number } | undefined;
/** 媒体服务器受控进度同步上下文（四元组绑定，仅本次播放生效；对齐 media_server_sync.dart）。 */
let currentMediaServerSync: MediaServerSyncContext | null = null;
let lastMediaServerSyncAt = 0;
/** 追剧续播目标集（对齐上游 FollowContinueTarget.canOpen）：详情选集就绪后自动定位起播。 */
let pendingFollowEpisode: { key: string; index: number; name?: string; number?: number } | null = null;
/** 历史续播源元数据（对齐上游 resolveHistoryResume）：历史条目点击后带入，详情就绪后安全定位。 */
let pendingHistoryResume: {
  id: string; flag?: string; episodeName?: string; rawUrl?: string; resumeSec: number;
  durationMs?: number; progress?: number; updatedAt?: number;
} | null = null;
let currentEpisodes: Array<{ name: string; url: string }> = [];
/** 沉浸页当前焦点作品（自动匹配标题字体用；对齐上游 hero 卡片的地区/题材）。 */
let currentImmersiveFocus: { title: string; originalTitle?: string; genres?: string[]; countries?: string[] } | null = null;
/** 当前直播播放器上下文（对齐上游 LivePlayerPage）：仅直播时非空，切回点播时清空。 */
let currentLive: LivePlayerInfo | null = null;
/**
 * 蜘蛛直播站点（虎牙/斗鱼等站名含「直播」）强制应用内播放标记。
 * 这类站点没有 LivePlayerInfo（不走直播页入口），但内容是直播流，
 * 播放器内所有跳外部播放器/浏览器的口子都必须按直播口径屏蔽。
 */
let currentLiveSitePlay = false;
/** 直播订阅源名称（顶栏副标题「线路 · 订阅源」的订阅源部分）。 */
let currentLiveSourceName = '';
/** EPG 当前/下一档映射（对齐上游 EpgService.loadFor：tvg-id / tvg-name / 频道名任一命中）。 */
let epgEntries: Record<string, EpgEntry> = {};
let epgLoading = false;

/** 按 tvg-id → tvg-name → 频道名 顺序取当前/下一档，并填进直播播放器上下文与顶栏浮层。 */
function applyLiveEpg(): void {
  const live = currentLive;
  if (!live) return;
  const ch = live.groups.flatMap((g) => g.channels)
    .find((c) => c.name === live.channelName || c.url === live.lines[live.lineIndex]?.url);
  const keys = [ch?.tvgId, ch?.tvgName, live.channelName].filter(Boolean) as string[];
  let entry: EpgEntry | undefined;
  for (const key of keys) {
    if (epgEntries[key]) { entry = epgEntries[key]; break; }
  }
  if (!entry) return;
  live.epgNow = entry.current?.title;
  live.epgNext = entry.next?.title;
  live.epgProgress = entry.current && entry.current.endTime > entry.current.startTime
    ? Math.max(0, Math.min(100, ((Date.now() - entry.current.startTime) / (entry.current.endTime - entry.current.startTime)) * 100))
    : undefined;
  app.querySelectorAll<HTMLElement>('.player-top__epg:not(.player-top__epg--next)')
    .forEach((el) => { el.textContent = live.epgNow ? `正在播 ${live.epgNow}` : ''; });
  app.querySelectorAll<HTMLElement>('.player-top__epg--next')
    .forEach((el) => { el.textContent = live.epgNext ? `下一档 ${live.epgNext}` : ''; });
}

/** 对齐上游 EpgService：6h 缓存由 Rust 侧承担，前端进直播时异步拉当前/下一档，不阻塞起播。 */
async function refreshLiveEpg(force = false): Promise<void> {
  const url = store.state?.settings?.epgUrl ?? '';
  if (!url || (epgLoading && !force)) return;
  epgLoading = true;
  try {
    epgEntries = await epgStatus(force);
    applyLiveEpg();
  } catch (e) {
    console.warn('[EPG] 加载失败', e);
  } finally {
    epgLoading = false;
  }
}
/** 当前页面影片列表，供打开详情时取回完整 Vod（含 source）。 */
let listCache: Vod[] = [];
/** 首页完整数据（未分类过滤），切换分类时本地即时过滤，避免重复联网。 */
let homeAllList: VodList | null = null;
/**
 * 首页最后一次成功渲染的快照（已按分类/站点过滤、已应用内容过滤）。
 * 返回主页时直接用它重绘，零网络、零闪动，且完整复原离开前的分类/分页/站点视图。
 * 这是「返回不刷新主页站点」的确定性修复：单站点/分类视图的 fetchHome 带 site_key
 * 不写磁盘缓存，原来只靠 fetchHomeCached 的抑制路径在这些场景必然失效。
 */
let homeRenderSnapshot: { list: VodList; siteName?: string } | null = null;
/**
 * 站点分类缓存：上游 homeContent 返回分类，但 categoryContent/翻页响应经常不带 class。
 * 旧实现用响应里的空 categories 直接覆盖，导致分类条点几下就消失。
 */
const homeCategoryCache = new Map<string, VodCategory[]>();
function homeCacheKey(siteKey: string | null): string {
  return siteKey ?? '__all_sites__';
}
function rememberHomeCategories(siteKey: string | null, categories: VodCategory[] | undefined) {
  if (!categories?.length) return;
  homeCategoryCache.set(homeCacheKey(siteKey), categories);
}
function currentHomeCategories(list: VodList): VodCategory[] {
  if (list.categories.length) return list.categories;
  return homeCategoryCache.get(homeCacheKey(activeSiteKey)) ?? list.categories;
}
/** 当前首页选中的站点 key；null 表示全部站点聚合。对齐上游 activeSite。 */
let activeSiteKey: string | null = (() => {
  try {
    return localStorage.getItem('misatv.activeSiteKey') || null;
  } catch {
    return null;
  }
})();
/** 当前首页选中的分类 id；null 表示第一个分类。 */
let activeCategoryId: string | null = null;
/** 首页渲染代次：后台异步结果只覆盖最新一次渲染，避免旧请求覆盖分类切换。 */
let homeGeneration = 0;
/** 从播放器/详情页返回主页时，本次渲染只读缓存、不后台重新抓取站点数据
 *  （用户要求「返回不要刷新主页站点」）。在 home 分支读取一次后即清除。 */
let suppressHomeSiteRefresh = false;
/** 界面模式：phone=普通手机界面（pages），immersive=TV 沉浸界面。对齐上游两套 UI。 */
type ViewMode = 'phone' | 'immersive';
let viewMode: ViewMode = (() => {
  try {
    return localStorage.getItem('misatv.viewMode') === 'immersive' ? 'immersive' : 'phone';
  } catch {
    return 'phone';
  }
})();
let libraryTab: LibraryTab = 'history';
/** 设置页当前分页（对齐上游四分页），切换 Tab 后保持。 */
let settingsPage: SettingsPageKey = 'content';
/** 从首页台词点击发起的搜索：切到搜索页后自动填入并搜索。 */
let pendingSearchKeyword = '';
let requestSearchTimer: number | undefined;

/** 切换界面模式并持久化，随即重绘。 */
function setViewMode(mode: ViewMode) {
  viewMode = mode;
  try {
    localStorage.setItem('misatv.viewMode', mode);
  } catch {
    // 忽略
  }
  document.documentElement.dataset.view = mode;
  // 视图模式切换时重建导航 DOM（rail ⇄ 底部 Tab 栏）。
  const navSlot = app.querySelector<HTMLElement>('#nav-slot');
  if (navSlot) navSlot.innerHTML = '';
  void renderTab();
}

function shell(): string {
  return `
    <div class="app">
      <header class="titlebar">
        <div class="titlebar__brand">
          <img class="titlebar__logo" src="${avatarUrl}" alt="MisaTV" />
          <span>MisaTV</span>
        </div>
        <div class="titlebar__spacer"></div>
        <div class="titlebar__controls">
          <button class="titlebar__btn titlebar__btn--min" data-win="min" title="最小化" aria-label="最小化"></button>
          <button class="titlebar__btn titlebar__btn--max" data-win="max" title="最大化" aria-label="最大化"></button>
          <button class="titlebar__btn titlebar__btn--close" data-win="close" title="关闭" aria-label="关闭"></button>
        </div>
      </header>
      <main class="page-host" id="page-host"></main>
      <div id="nav-slot"></div>
      <div id="back-slot"></div>
    </div>`;
}

/** 自绘标题栏的窗口按钮（最小化 / 最大化 / 关闭）。每次 shell 重建后调用。 */
function bindTitleBar() {
  app.querySelectorAll<HTMLButtonElement>('[data-win]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      const action = btn.dataset.win;
      if (action === 'min') void windowMinimize();
      else if (action === 'max') void windowToggleMaximize();
      else if (action === 'close') void windowClose();
    });
  });
}

/**
 * 所有页面顶部都可拖拽窗口：详情页 / 播放器会隐藏全局 titlebar，
 * 二级、三级、四级页面虽然还留着 titlebar，但用户实际抓的是页面自己的标题区。
 * 用事件委托覆盖所有动态重绘的页面，并显式排除按钮/输入框，避免抢走点击。
 */
function bindDragHandles() {
  document.addEventListener('pointerdown', (e) => {
    if (e.button !== 0 || e.pointerType === 'touch') return;
    if (!isDragHeaderTarget(e.target as HTMLElement | null)) return;
    e.preventDefault();
    void windowStartDrag().catch(() => {});
  }, true);
}

function renderEula() {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.id = 'eula';
  el.innerHTML = `
    <div class="dialog">
      <h2>用户协议与免责声明</h2>
      <p>欢迎使用 MisaTV。开始使用前，请阅读并同意以下条款：</p>
      ${eulaTerms.map((t, i) => `<p>${i + 1}. ${t}</p>`).join('')}
      <p>点击「同意并继续」即表示你已阅读并同意以上条款。</p>
      <div class="dialog__actions">
        <button class="btn-primary" id="eula-accept">同意并继续</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('#eula-accept')?.addEventListener('click', async () => {
    await acceptEula();
    el.remove();
  });
}

function renderTextImportDialog(
  title: string,
  description: string,
  placeholder: string,
  submit: (text: string, packageRoot?: string) => Promise<number>,
  onDone: (count: number) => void,
  withLocalRoot = false,
) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>${title}</h2>
      <p>${description}</p>
      <div class="search-bar"><input id="sub-input" placeholder="${placeholder}" /></div>
      ${withLocalRoot ? '<div class="search-bar" style="margin-top:8px"><input id="pkg-root" placeholder="本地离线包目录（可选，用于改写 clan:// / assets:// / pkg:// 相对路径）" /></div>' : ''}
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-import>导入</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const close = () => el.remove();
  el.querySelector('[data-close]')?.addEventListener('click', close);
  el.querySelector('[data-import]')?.addEventListener('click', async () => {
    const input = el.querySelector<HTMLInputElement>('#sub-input');
    const text = input?.value.trim() ?? '';
    if (!text) return;
    const btn = el.querySelector<HTMLButtonElement>('[data-import]')!;
    btn.textContent = '导入中…';
    try {
      const count = await submit(text, el.querySelector<HTMLInputElement>('#pkg-root')?.value.trim());
      close();
      await store.init();
      onDone(count);
    } catch (e) {
      btn.textContent = '导入';
      showToast(`导入失败：${String(e)}`);
    }
  });
}

/** 通用单选弹窗：点击选项即保存并关闭。 */
function renderChoiceDialog(title: string, description: string, options: string[], current: string, onPick: (value: string) => void) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>${title}</h2>
      ${description ? `<p>${description}</p>` : ''}
      <div class="choice-list">
        ${options.map((o) => `<button class="choice-item ${o === current ? 'is-active' : ''}" data-value="${escapeHtml(o)}">${escapeHtml(o)}${o === current ? ' ✓' : ''}</button>`).join('')}
      </div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button></div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelectorAll<HTMLButtonElement>('[data-value]').forEach((b) => b.addEventListener('click', () => {
    onPick(b.dataset.value ?? ''); el.remove();
  }));
}

/** 通用文本输入弹窗：保存字符串（字幕 token / API 模板 / 播放器路径 / 磁力目录 / UA 等）。 */
function renderPromptDialog(title: string, description: string, value: string, placeholder: string, onSave: (v: string) => void) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>${title}</h2>
      <p>${description}</p>
      <div class="search-bar"><input id="prompt-input" value="${escapeHtml(value)}" placeholder="${escapeHtml(placeholder)}" /></div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-save>保存</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-save]')?.addEventListener('click', () => {
    onSave(el.querySelector<HTMLInputElement>('#prompt-input')?.value.trim() ?? ''); el.remove();
  });
}

/** 上游 source_widgets.dart::_SiteEditDialog：完整站点编辑（类型/超时/JAR/playUrl/click/style/ext 模板与实时校验）。 */
function renderSiteEditDialog(
  site: { key: string; name: string; api: string; searchable?: boolean; siteType?: number; ext?: string; click?: string; playUrl?: string; jar?: string; timeout?: number; style?: string },
  onSave: (next: Record<string, unknown>) => void,
) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog dialog--wide" style="max-height:90vh;overflow:auto">
      <h2>编辑站点 <small>key：${escapeHtml(site.key)}</small></h2>
      <div class="v335-form">
        <label class="v335-field"><span>名称</span><input id="se-name" class="dialog-input" value="${escapeHtml(site.name)}" /></label>
        <label class="v335-field"><span>地址</span><input id="se-api" class="dialog-input" value="${escapeHtml(site.api)}" placeholder="CMS 接口地址，或 csp_ 蜘蛛类名" /></label>
        <div class="v335-row">
          <label class="v335-field"><span>类型</span><input id="se-type" class="dialog-input" type="number" value="${site.siteType ?? 1}" placeholder="0 XML / 1 JSON / 3 蜘蛛 / -1 推送" /></label>
          <label class="v335-field v335-field--sm"><span>超时(秒)</span><input id="se-timeout" class="dialog-input" type="number" value="${site.timeout ?? 15}" /></label>
        </div>
        <div class="v335-hint">参与搜索：在站点列表点搜索图标切换，改完立即生效</div>
        <label class="v335-field"><span>JAR 地址（可选）</span><input id="se-jar" class="dialog-input" value="${escapeHtml(site.jar ?? '')}" placeholder="留空则用订阅顶层的 spider" /></label>
        <label class="v335-field"><span>playUrl（可选）</span><input id="se-playurl" class="dialog-input" value="${escapeHtml(site.playUrl ?? '')}" placeholder="站内解析地址，含 {playUrl} 时会替换剧集地址；一般留空" /></label>
        <div class="v335-row">
          <label class="v335-field"><span>click（可选）</span><input id="se-click" class="dialog-input" value="${escapeHtml(site.click ?? '')}" placeholder="host;selector" /></label>
          <label class="v335-field"><span>style（可选）</span><input id="se-style" class="dialog-input" value="${escapeHtml(site.style ?? '')}" placeholder="源展示风格" /></label>
        </div>
        <div class="v335-row v335-row--between">
          <span>ext（蜘蛛参数）</span>
          <span class="v335-tpl">
            <button class="btn-ghost" data-tpl="site" title="插入 ext 模板">插入模板 · 通用站点 {siteUrl}</button>
            <button class="btn-ghost" data-tpl="hiker">海阔规则 {list/name/pic}</button>
          </span>
        </div>
        <textarea id="se-ext" class="dialog-input" rows="4" placeholder="多数 csp_ / JS 蜘蛛需要 {&quot;siteUrl&quot;: &quot;https://资源站根地址&quot;}">${escapeHtml(site.ext ?? '')}</textarea>
        <div class="v335-hint" id="se-ext-hint"></div>
        <div class="dialog__actions">
          <button class="btn-ghost" data-close>取消</button>
          <button class="btn-primary" data-save>保存</button>
        </div>
      </div>
    </div>`;
  document.body.appendChild(el);
  const extEl = el.querySelector<HTMLTextAreaElement>('#se-ext')!;
  const hintEl = el.querySelector<HTMLElement>('#se-ext-hint')!;
  const validate = async () => {
    const r = await V335UiParityOpsHandle({ action: 'validateExt', ext: extEl.value });
    hintEl.textContent = String(r.error ?? r.hint ?? '');
    hintEl.classList.toggle('is-error', Boolean(r.error));
  };
  void validate();
  extEl.addEventListener('input', () => void validate());
  el.querySelectorAll<HTMLButtonElement>('[data-tpl]').forEach((btn) => btn.addEventListener('click', () => {
    void V335UiParityOpsHandle({ action: 'extTemplate', template: btn.dataset.tpl }).then((r) => {
      extEl.value = String(r.template ?? '');
      void validate();
    });
  }));
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-save]')?.addEventListener('click', () => {
    const q = {
      name: el.querySelector<HTMLInputElement>('#se-name')?.value ?? '',
      api: el.querySelector<HTMLInputElement>('#se-api')?.value ?? '',
      type: el.querySelector<HTMLInputElement>('#se-type')?.value ?? '',
      timeout: el.querySelector<HTMLInputElement>('#se-timeout')?.value ?? '',
      jar: el.querySelector<HTMLInputElement>('#se-jar')?.value ?? '',
      playUrl: el.querySelector<HTMLInputElement>('#se-playurl')?.value ?? '',
      click: el.querySelector<HTMLInputElement>('#se-click')?.value ?? '',
      style: el.querySelector<HTMLInputElement>('#se-style')?.value ?? '',
      ext: extEl.value,
    };
    void V335UiParityOpsHandle({ action: 'normalizeSiteEdit', ...q }).then((r) => {
      if (r.ok !== true) {
        hintEl.textContent = (r.errors as string[]).join('；');
        hintEl.classList.add('is-error');
        return;
      }
      onSave(r.site as Record<string, unknown>);
      el.remove();
    });
  });
}

/** 上游直播源编辑：EPG（可选）、EPG 时区（可选）、自定义 UA 与回看模板。 */
function renderLiveEditDialog(ch: { name: string; url: string; epg?: string; epgTimeZone?: string; ua?: string; catchupSource?: string }, onSave: (next: Record<string, unknown>) => void) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog dialog--wide" style="max-height:90vh;overflow:auto">
      <h2>编辑直播源</h2>
      <div class="v335-form">
        <label class="v335-field"><span>名称</span><input id="le-name" class="dialog-input" value="${escapeHtml(ch.name)}" /></label>
        <label class="v335-field"><span>地址</span><input id="le-url" class="dialog-input" value="${escapeHtml(ch.url)}" placeholder="http(s):// 或 m3u" /></label>
        <label class="v335-field"><span>EPG（可选）</span><input id="le-epg" class="dialog-input" value="${escapeHtml(ch.epg ?? '')}" placeholder="节目单地址" /></label>
        <label class="v335-field"><span>EPG 时区（可选）</span><input id="le-tz" class="dialog-input" value="${escapeHtml(ch.epgTimeZone ?? '')}" placeholder="Asia/Shanghai；留空 = 本机时区" /></label>
        <label class="v335-field"><span>自定义 UA（可选）</span><input id="le-ua" class="dialog-input" value="${escapeHtml(ch.ua ?? '')}" placeholder="留空 = 自动（已知服务用其指定 UA，其余用 okhttp/3.12.0）" /></label>
        <label class="v335-field"><span>回看模板（可选）</span><input id="le-catchup" class="dialog-input" value="${escapeHtml(ch.catchupSource ?? '')}" placeholder="https://…/timeshift?start={start}&end={end}" /></label>
        <div class="dialog__actions">
          <button class="btn-ghost" data-close>取消</button>
          <button class="btn-primary" data-save>保存</button>
        </div>
      </div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-save]')?.addEventListener('click', () => {
    onSave({
      name: el.querySelector<HTMLInputElement>('#le-name')?.value.trim() ?? '',
      url: el.querySelector<HTMLInputElement>('#le-url')?.value.trim() ?? '',
      epg: el.querySelector<HTMLInputElement>('#le-epg')?.value.trim() ?? '',
      epgTimeZone: el.querySelector<HTMLInputElement>('#le-tz')?.value.trim() ?? '',
      ua: el.querySelector<HTMLInputElement>('#le-ua')?.value.trim() ?? '',
      catchupSource: el.querySelector<HTMLInputElement>('#le-catchup')?.value.trim() ?? '',
    });
    el.remove();
  });
}

/** Yaozhi MPV 扩展下载进度弹窗（对齐上游 MpvExtension.install 进度回调）。 */
function showMpvExtInstallDialog(
  onDone: (installed: boolean, tag: string) => void,
  onError: (message: string) => void,
) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog" style="width:min(420px,92vw)">
      <h2>安装 Yaozhi MPV 扩展</h2>
      <p id="mpv-ext-phase">正在获取版本信息…</p>
      <div class="resume-card__progress" style="margin:10px 0"><span id="mpv-ext-bar" style="width:4%"></span></div>
      <div class="set-mini-hint" id="mpv-ext-bytes">整合包约 330 MB，支持 gh-proxy 镜像与直连兜底；中途失败不会破坏已装版本。</div>
    </div>`;
  document.body.appendChild(el);
  let unlisten: (() => void) | undefined;
  void listen<{ phase: string; received: number; total: number }>('mpv-ext-progress', (ev) => {
    const p = ev.payload;
    const phase = el.querySelector<HTMLElement>('#mpv-ext-phase');
    const bar = el.querySelector<HTMLElement>('#mpv-ext-bar');
    const bytes = el.querySelector<HTMLElement>('#mpv-ext-bytes');
    const label: Record<string, string> = {
      release: '正在获取版本信息…',
      download: '正在下载整合包…',
      extract: '正在解压安装…',
      done: '安装完成',
    };
    if (phase) phase.textContent = label[p.phase] ?? '处理中…';
    if (p.total > 0 && bar) {
      bar.style.width = `${Math.min(100, Math.max(2, Math.round((p.received / p.total) * 100)))}%`;
    } else if (bar && p.phase === 'extract') {
      bar.style.width = '96%';
    }
    if (bytes && p.total > 0) {
      bytes.textContent = `${(p.received / 1048576).toFixed(1)} MB / ${(p.total / 1048576).toFixed(1)} MB`;
    }
  }).then((fn) => { unlisten = fn; }).catch(() => {});
  void mpvExtensionInstall().then((st) => {
    unlisten?.();
    el.remove();
    onDone(st.installed, st.tag);
  }).catch((e) => {
    unlisten?.();
    el.remove();
    onError(String(e));
  });
}

/**
 * 网络代理对话框（1:1 对齐上游 group_picture.dart + proxy_config.dart）：
 * 直连 / 跟随系统 / 手动 HTTP 或 SOCKS5（含认证），保存后由 Rust ProxyRuntime
 * 统一应用到全部出站 HTTP 客户端与 JVM / Python 蜘蛛子进程。
 */
function renderProxyDialog(current: ProxyConfig, onSave: (next: ProxyConfig) => void) {
  const cfg: ProxyConfig = {
    enabled: !!current.enabled,
    followSystem: !!current.followSystem,
    type: current.type === 'socks5' ? 'socks5' : 'http',
    host: current.host ?? '',
    port: Number(current.port) || 0,
    username: current.username ?? '',
    password: current.password ?? '',
  };
  const mode = (): 'direct' | 'system' | 'manual' =>
    cfg.enabled ? 'manual' : (cfg.followSystem ? 'system' : 'direct');
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog" style="width:min(480px,92vw)">
      <h2>网络代理</h2>
      <p>跟随系统代理会自动读取环境变量与 Windows「局域网设置」；手动代理支持 HTTP / SOCKS5（含账号密码），对全部出站请求生效。</p>
      <div class="chip-row" id="proxy-mode">
        ${([['direct', '直连'], ['system', '跟随系统'], ['manual', '手动代理']] as const)
          .map(([k, label]) => `<button class="btn-ghost btn-ghost--sm ${mode() === k ? 'is-on' : ''}" data-mode="${k}">${label}</button>`).join('')}
      </div>
      <div id="proxy-fields" style="margin-top:12px" ${mode() === 'manual' ? '' : 'hidden'}>
        <div class="chip-row" id="proxy-type">
          <button class="btn-ghost btn-ghost--sm ${cfg.type === 'http' ? 'is-on' : ''}" data-type="http">HTTP</button>
          <button class="btn-ghost btn-ghost--sm ${cfg.type === 'socks5' ? 'is-on' : ''}" data-type="socks5">SOCKS5</button>
        </div>
        <div class="search-bar" style="margin-top:10px"><input id="proxy-host" value="${escapeHtml(cfg.host)}" placeholder="代理地址，如 127.0.0.1" /></div>
        <div class="search-bar" style="margin-top:8px"><input id="proxy-port" type="number" min="1" max="65535" value="${cfg.port || ''}" placeholder="端口，如 7897" /></div>
        <div class="search-bar" style="margin-top:8px"><input id="proxy-user" value="${escapeHtml(cfg.username)}" placeholder="代理账号（可选）" /></div>
        <div class="search-bar" style="margin-top:8px"><input id="proxy-pass" type="password" value="${escapeHtml(cfg.password)}" placeholder="代理密码（可选）" /></div>
      </div>
      <div id="proxy-state" class="set-mini-hint" style="margin-top:12px">正在读取当前生效状态…</div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-save>保存并应用</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const fields = el.querySelector<HTMLElement>('#proxy-fields')!;
  const stateEl = el.querySelector<HTMLElement>('#proxy-state')!;
  const sync = () => {
    fields.hidden = mode() !== 'manual';
    el.querySelectorAll<HTMLElement>('#proxy-mode [data-mode]').forEach((b) => {
      b.classList.toggle('is-on', b.dataset.mode === mode());
    });
    el.querySelectorAll<HTMLElement>('#proxy-type [data-type]').forEach((b) => {
      b.classList.toggle('is-on', b.dataset.type === cfg.type);
    });
  };
  void proxyStatus().then((s) => {
    stateEl.textContent = `当前实际生效：${s.summary}${s.bridgePort ? `（本机桥端口 ${s.bridgePort}）` : ''}；本机回环地址自动绕过代理。`;
  }).catch(() => { stateEl.textContent = '本机回环地址自动绕过代理。'; });
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelectorAll<HTMLElement>('#proxy-mode [data-mode]').forEach((b) => b.addEventListener('click', () => {
    const m = b.dataset.mode;
    cfg.enabled = m === 'manual';
    cfg.followSystem = m === 'system';
    sync();
  }));
  el.querySelectorAll<HTMLElement>('#proxy-type [data-type]').forEach((b) => b.addEventListener('click', () => {
    cfg.type = b.dataset.type === 'socks5' ? 'socks5' : 'http';
    sync();
  }));
  el.querySelector('[data-save]')?.addEventListener('click', () => {
    if (cfg.enabled) {
      cfg.host = el.querySelector<HTMLInputElement>('#proxy-host')?.value.trim() ?? '';
      cfg.port = Number(el.querySelector<HTMLInputElement>('#proxy-port')?.value ?? 0);
      cfg.username = el.querySelector<HTMLInputElement>('#proxy-user')?.value.trim() ?? '';
      cfg.password = el.querySelector<HTMLInputElement>('#proxy-pass')?.value ?? '';
      if (!cfg.host || cfg.port < 1 || cfg.port > 65535) {
        showToast('请填写有效的代理地址与端口（1-65535）');
        return;
      }
    }
    onSave(cfg);
    el.remove();
  });
  sync();
}

/**
 * 下载中心 / 连播预取预算设置对话框（对齐上游 `download_settings.dart`）。
 * 默认关闭高流量预取；仅 Wi-Fi 与空间/流量上限需要可判断才允许启动。
 */
function renderPrefetchSettingsDialog(): void {
  const cur = parseDownloadSettings(store.state?.settings?.downloadSettings);
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog" style="width:min(520px,92vw)">
      <h2>下载与连播预取</h2>
      <p>Windows 上预存单码率 HLS 清单和首片，或视频直链、同一网盘代理的开头（最多 4 MB），不代表整集可离线观看。不会为预取触发登录、付费、网页嗅探或外部应用。</p>
      <div class="chip-row" id="pf-mode">
        ${(['off', 'next', 'nextTwo'] as const).map((m) =>
          `<button class="btn-ghost btn-ghost--sm ${cur.prefetch.mode === m ? 'is-on' : ''}" data-mode="${m}">${PREFETCH_MODE_LABELS[m]}</button>`).join('')}
      </div>
      <label class="setting-item setting-item--toggle" style="margin-top:10px">
        <span class="setting-item__label">仅 Wi-Fi / 有线网络<small>移动网络或网络未知时不启动预取</small></span>
        <input id="pf-wifi" type="checkbox" ${cur.prefetch.wifiOnly ? 'checked' : ''} />
      </label>
      <label class="setting-item setting-item--toggle">
        <span class="setting-item__label">看完自动清理托管缓存<small>默认关闭；开启后仅清理符合条件、未被保留/共享/占用的托管可清理内容</small></span>
        <input id="pf-auto-clean" type="checkbox" ${cur.autoCleanWatched ? 'checked' : ''} />
      </label>
      <div class="set-hint" style="margin:4px 0 8px">保留项、外部原片、未完成任务和共享引用不受自动清理影响。</div>
      <div class="search-bar" style="margin-top:10px"><input id="pf-space" type="number" min="0" value="${cur.prefetch.spaceLimitMb}" placeholder="预取空间上限 MB（0=不限制但仍要求可判断）" /></div>
      <div class="search-bar" style="margin-top:8px"><input id="pf-traffic" type="number" min="0" value="${cur.prefetch.trafficLimitMb}" placeholder="预取流量上限 MB" /></div>
      <div class="search-bar" style="margin-top:8px"><input id="pf-quota" type="number" min="0" value="${cur.cacheQuotaMb}" placeholder="流式缓存配额 MB" /></div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-save>保存</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  let mode = cur.prefetch.mode;
  const sync = () => {
    el.querySelectorAll<HTMLElement>('#pf-mode [data-mode]').forEach((b) => {
      b.classList.toggle('is-on', b.dataset.mode === mode);
    });
    el.querySelectorAll<HTMLInputElement>('#pf-wifi, #pf-space, #pf-traffic').forEach((input) => {
      input.disabled = mode === 'off';
    });
  };
  sync();
  el.querySelectorAll<HTMLElement>('#pf-mode [data-mode]').forEach((b) => b.addEventListener('click', () => {
    mode = b.dataset.mode as typeof mode;
    sync();
  }));
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-save]')?.addEventListener('click', () => {
    const intOf = (id: string, fallback: number, min: number, max: number) => {
      const n = Number(el.querySelector<HTMLInputElement>(id)?.value);
      return Number.isFinite(n) ? Math.max(min, Math.min(max, Math.trunc(n))) : fallback;
    };
    const next: import('./prefetch-settings').DownloadSettings = {
      prefetch: {
        mode,
        wifiOnly: !!el.querySelector<HTMLInputElement>('#pf-wifi')?.checked,
        spaceLimitMb: intOf('#pf-space', 512, 0, 1 << 30),
        trafficLimitMb: intOf('#pf-traffic', 200, 0, 1 << 30),
        estimatedSegmentBytes: cur.prefetch.estimatedSegmentBytes,
      },
      autoCleanWatched: !!el.querySelector<HTMLInputElement>('#pf-auto-clean')?.checked,
      cacheQuotaMb: intOf('#pf-quota', 1024, 0, 1 << 30),
    };
    void store.patch({ settings: { ...(store.state!.settings ?? ({} as AppSettings)), downloadSettings: next, prefetchNext: next.prefetch.mode !== 'off' } });
    el.remove();
    showToast(`已保存：${PREFETCH_MODE_LABELS[mode]}`);
  });
}

/**
 * 自定义直播 UA 策略编辑对话框（对齐上游 _LiveUaPolicyDialog / _LiveUaRuleDialog）：
 * 一个全局默认 UA + 若干「按接口」的例外规则（靠前者优先，同一片段只保留一条）。
 */
function renderLiveUaPolicyDialog(
  initial: LiveUaPolicy,
  onSave: (policy: LiveUaPolicy) => void,
): void {
  const el = document.createElement('div');
  el.className = 'overlay';
  let rules: LiveUaRule[] = (initial.rules ?? []).map((r) => ({ ...r }));
  const paint = () => {
    el.innerHTML = `
      <div class="dialog dialog--wide">
        <h2>自定义直播 UA</h2>
        <p>默认 UA 只在订阅没写 ua、且下面没有规则命中时兜底；规则命中覆盖一切，靠前者优先。</p>
        <div class="ua-policy">
          <label class="ua-policy__label" for="ua-default">默认直播 UA（可选）</label>
          <input id="ua-default" class="ua-policy__input" placeholder="留空 = 自动探测" value="${escapeHtml(initial.defaultUa ?? '')}" />
          <small class="ua-policy__hint">不覆盖订阅自带的 ua，也不覆盖内置已知服务 UA。</small>
          <div class="ua-policy__rules-head">
            <span>按接口的例外规则</span><span>${rules.length} 条</span>
          </div>
          <small class="ua-policy__hint">命中才生效，靠前者优先。地址片段按包含匹配；带正则元字符（* ( ) [ ] ^ $ + ?）的按正则匹配。</small>
          <div class="ua-policy__rules">
            ${rules.map((r, i) => `
              <div class="ua-policy__rule" data-rule="${i}">
                <span class="ua-policy__rule-text"><b>${escapeHtml(r.pattern)}</b><small>${escapeHtml(r.ua)}</small></span>
                <button class="btn-ghost btn-ghost--sm" data-rule-edit="${i}">编辑</button>
                <button class="btn-ghost btn-ghost--sm" data-rule-del="${i}">删除</button>
              </div>`).join('') || '<div class="set-empty"><p>还没有接口规则。</p></div>'}
          </div>
          <button class="btn-ghost" data-rule-add>＋ 添加接口规则</button>
        </div>
        <div class="dialog__actions">
          <button class="btn-ghost" data-close>取消</button>
          <button class="btn-primary" data-save>保存</button>
        </div>
      </div>`;
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
    el.querySelector('[data-save]')?.addEventListener('click', () => {
      const defaultUa = (el.querySelector<HTMLInputElement>('#ua-default')?.value ?? '').trim();
      onSave({ defaultUa, rules: rules.map((r) => ({ pattern: r.pattern.trim(), ua: r.ua.trim() })) });
      el.remove();
    });
    el.querySelector('[data-rule-add]')?.addEventListener('click', () => editRule());
    el.querySelectorAll<HTMLButtonElement>('[data-rule-edit]').forEach((b) => b.addEventListener('click', () => {
      const i = Number(b.dataset.ruleEdit);
      const defaultUaNow = (el.querySelector<HTMLInputElement>('#ua-default')?.value ?? '').trim();
      editRule(i, (rule) => {
        rules[i] = rule;
        // 同片段去重：靠前者优先，编辑时删掉其它同片段条目。
        const dup = rules.findIndex((r, j) => j !== i && r.pattern.toLowerCase() === rule.pattern.toLowerCase());
        if (dup >= 0) rules.splice(dup, 1);
        initial.defaultUa = defaultUaNow;
        paint();
      });
    }));
    el.querySelectorAll<HTMLButtonElement>('[data-rule-del]').forEach((b) => b.addEventListener('click', () => {
      const i = Number(b.dataset.ruleDel);
      const defaultUaNow = (el.querySelector<HTMLInputElement>('#ua-default')?.value ?? '').trim();
      renderConfirmDialog('删除这条接口规则？', `「${rules[i].pattern}」将不再使用指定 UA。`, () => {
        rules.splice(i, 1);
        initial.defaultUa = defaultUaNow;
        paint();
      });
    }));
  };
  const editRule = (index?: number, done?: (rule: LiveUaRule) => void) => {
    const old = index == null ? undefined : rules[index];
    renderPromptDialog(
      old ? '编辑接口规则' : '添加接口规则',
      '直播接口：地址片段（如 live.example.com）或正则（如 .*ottiptv\\.cc.*）。接着在下一步填 UA。',
      old?.pattern ?? '', 'live.example.com，或地址片段 /playlist.m3u8', (pattern) => {
        const p = pattern.trim();
        if (!p) { showToast('直播接口不能为空'); return; }
        renderPromptDialog('User-Agent', `接口「${p}」命中时使用的 User-Agent。`, old?.ua ?? '', 'qqlive', (ua) => {
          const u = ua.trim();
          if (!u) { showToast('UA 不能为空'); return; }
          const rule: LiveUaRule = { pattern: p, ua: u };
          if (done) { done(rule); return; }
          // 新增：同一片段就地覆盖，避免第二条永远命不中。
          const dup = rules.findIndex((r) => r.pattern.toLowerCase() === p.toLowerCase());
          const defaultUaNow = (el.querySelector<HTMLInputElement>('#ua-default')?.value ?? '').trim();
          if (dup >= 0) rules[dup] = rule; else rules.push(rule);
          initial.defaultUa = defaultUaNow;
          paint();
        });
      });
  };
  paint();
  document.body.appendChild(el);
}

/** 通用确认弹窗（删除 / 清空缓存等破坏性操作）。 */
function renderConfirmDialog(title: string, description: string, onConfirm: () => void) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>${title}</h2>
      <p>${description}</p>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-confirm>确定</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  // 对齐上游 tv_assist_local_confirm_guard.dart：本机敏感确认打开时，手机导航不得穿透。
  void tvAssistGuardSet(true).catch(() => {});
  const close = () => { el.remove(); void tvAssistGuardSet(false).catch(() => {}); };
  el.querySelector('[data-close]')?.addEventListener('click', close);
  el.querySelector('[data-confirm]')?.addEventListener('click', () => { close(); onConfirm(); });
}

/** 最近一次源审计结果（仅本次会话，对齐上游 _health 只在当前会话有效）。 */
let lastSourceHealth: SourceHealth[] = [];
/** 已记住的窗口尺寸（逻辑像素）；null=未记住。设置页回显用。 */
let savedWindowSize: { width: number; height: number } | null = null;
/** 订阅最近刷新时间（HH:mm），仅本次会话；对齐截图「上次刷新 10:58」。 */
let settingsRefreshAt = new Date().toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit', hour12: false });

const healthLabel: Record<string, string> = {
  'ok-content': '有内容',
  'ok-classes': '有分类',
  'needs-ext': '需补 ext',
  empty: '不可用',
  error: '不可用',
};

function healthRows(results: SourceHealth[]): string {
  if (!results.length) return '<div class="empty">还没有体检结果，先点「开始体检」</div>';
  return results.map((h) => `
    <div class="list-row">
      <span class="list-row__index ${h.ok ? 'is-ok' : 'is-bad'}">${healthLabel[h.status] ?? '不可用'}</span>
      <span style="flex:1;min-width:0">
        <span class="list-row__title">${escapeHtml(h.name)}</span>
        <small class="list-row__sub">${escapeHtml(h.message)}${h.elapsedMs > 0 ? ` · ${h.elapsedMs}ms` : ''}</small>
      </span>
    </div>`).join('');
}

function openAuditDialog() {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog site-manager">
      <h2>站点体检 · 源审计</h2>
      <p>逐站探测首页，按上游口径标出有内容 / 有分类 / 需补 ext / 不可用。错误信息已脱敏。</p>
      <div id="audit-summary" class="feat-note">共 ${lastSourceHealth.length} 个站点</div>
      <label class="set-toggle-row" style="margin:0 0 10px"><input type="checkbox" id="audit-only-bad"> 只看异常</label>
      <div class="site-manager__list" id="audit-list">${healthRows(lastSourceHealth)}</div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>关闭</button>
        <button class="btn-ghost" data-export>导出报告</button>
        <button class="btn-primary" data-run>开始体检</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const onlyBad = el.querySelector<HTMLInputElement>('#audit-only-bad')!;
  const paint = () => {
    const list = el.querySelector<HTMLElement>('#audit-list')!;
    list.innerHTML = healthRows(onlyBad.checked ? lastSourceHealth.filter((h) => !h.ok) : lastSourceHealth);
  };
  onlyBad.addEventListener('change', paint);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-export]')?.addEventListener('click', () => exportAuditReport());
  el.querySelector('[data-run]')?.addEventListener('click', async (e) => {
    const btn = e.currentTarget as HTMLButtonElement;
    btn.disabled = true;
    btn.textContent = '体检中…';
    const list = el.querySelector<HTMLElement>('#audit-list')!;
    list.innerHTML = '<div class="empty">正在逐站探测，可能需要十几秒…</div>';
    try {
      lastSourceHealth = await probeSites();
      const ok = lastSourceHealth.filter((h) => h.ok).length;
      const summary = el.querySelector<HTMLElement>('#audit-summary')!;
      summary.textContent = `${lastSourceHealth.length} 个站点 · ${ok} 个可用 · ${lastSourceHealth.length - ok} 个异常`;
      paint();
      showToast(`体检完成：${ok}/${lastSourceHealth.length} 个站点可用`);
    } catch (err) {
      list.innerHTML = `<div class="empty">体检失败：${escapeHtml(String(err))}</div>`;
    } finally {
      btn.disabled = false;
      btn.textContent = '重新体检';
    }
  });
}

function exportAuditReport() {
  const report = {
    app: 'MisaTV Tauri Desktop',
    generatedAt: new Date().toISOString(),
    total: lastSourceHealth.length,
    ok: lastSourceHealth.filter((h) => h.ok).length,
    results: lastSourceHealth,
  };
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>审计报告导出</h2>
      <p>包含站点状态、条目/分类数量、耗时与脱敏后的错误说明，可复制粘贴给开发者定位问题。</p>
      <textarea readonly style="width:100%;height:260px;background:var(--card-2);color:var(--text);border:1px solid var(--divider);border-radius:14px;padding:12px;font-size:11px;font-family:monospace">${escapeHtml(JSON.stringify(report, null, 2))}</textarea>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-ghost" data-export-file>导出文件</button><button class="btn-primary" data-copy>复制</button></div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-copy]')?.addEventListener('click', async () => {
    try { await navigator.clipboard.writeText(JSON.stringify(report, null, 2)); showToast('审计报告已复制'); }
    catch { showToast('复制失败，请手动选择文本'); }
  });
  el.querySelector('[data-export-file]')?.addEventListener('click', async () => {
    try {
      const path = await exportReport(
        `misatv-audit-${new Date().toISOString().slice(0, 10)}.json`,
        JSON.stringify(report, null, 2),
      );
      showToast(`审计报告已导出：${path}`);
    } catch (e) {
      showToast(`导出失败：${String(e)}`);
    }
  });
}

async function exportAuditFile(): Promise<void> {
  if (!lastSourceHealth.length) { showToast('请先开始审计'); return; }
  const report = {
    app: 'MisaTV Tauri Desktop',
    generatedAt: new Date().toISOString(),
    total: lastSourceHealth.length,
    ok: lastSourceHealth.filter((h) => h.ok).length,
    results: lastSourceHealth,
  };
  try {
    const path = await exportReport(
      `misatv-audit-${new Date().toISOString().slice(0, 10)}.json`,
      JSON.stringify(report, null, 2),
    );
    showToast(`审计报告已导出：${path}`);
  } catch (e) {
    showToast(`导出失败：${String(e)}`);
  }
}

/**
 * 站点选择器：点击首页顶部站点名/站点数时打开。
 * 对齐上游 source_picker：带搜索、显示可用数量、当前站点高亮。
 * 单站点加载远快于聚合全部站点，这是首页不卡的关键。
 */
function renderSiteManager(
  activeKey: string | null,
  onSelect: (siteKey: string | null) => void,
  onImport: () => void,
) {
  const el = document.createElement('div');
  el.className = 'overlay';
  const allSites = store.state?.siteConfigs ?? [];
  const sites = allSites.filter((s) => s.enabled !== false);
  // 上游口径：可用 = 启用站点；这里简单按启用数展示。
  const rowHtml = (list: typeof sites, startIndex: number) =>
    list
      .map(
        (s, i) =>
          `<button class="list-row ${activeKey === s.key ? 'is-selected' : ''}" data-site="${escapeHtml(s.key)}" style="width:100%;text-align:left">
            <span class="list-row__index">${startIndex + i + 1}</span>
            <span style="flex:1;min-width:0">
              <span class="list-row__title">${escapeHtml(s.name)}</span>
              <small class="list-row__sub">${activeKey === s.key ? '● 当前站点' : escapeHtml(s.api)}</small>
            </span>
          </button>`,
      )
      .join('');
  const allRow = `<button class="list-row ${activeKey === null ? 'is-selected' : ''}" data-site="" style="width:100%;text-align:left">
          <span class="list-row__index">◎</span>
          <span style="flex:1;min-width:0">
            <span class="list-row__title">全部站点（聚合，较慢）</span>
            <small class="list-row__sub">${activeKey === null ? '● 当前视图' : '聚合全部站点的首页'}</small>
          </span>
        </button>`;
  el.innerHTML = `
    <div class="dialog site-manager">
      <h2>选择站点</h2>
      <p>${sites.length} 个可用 / ${allSites.length} 个已导入。点选单个站点加载更快。</p>
      <div class="search-bar"><input id="site-search" placeholder="搜索站点名称" autocomplete="off" /></div>
      <div class="site-manager__list" id="site-list">${allRow}${rowHtml(sites, 0) || ''}</div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>关闭</button>
        <button class="btn-ghost" data-audit>站点体检</button>
        <button class="btn-ghost" data-audit-export>导出报告</button>
        <button class="btn-primary" data-import-sub>导入订阅</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const close = () => el.remove();
  el.querySelector('[data-close]')?.addEventListener('click', close);
  el.querySelector('[data-import-sub]')?.addEventListener('click', () => {
    close();
    onImport();
  });
  el.querySelector('[data-audit]')?.addEventListener('click', () => {
    close();
    openAuditDialog();
  });
  el.querySelector('[data-audit-export]')?.addEventListener('click', () => {
    close();
    exportAuditReport();
  });
  const listEl = el.querySelector<HTMLElement>('#site-list')!;
  const bindRows = () => {
    listEl.querySelectorAll<HTMLButtonElement>('[data-site]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const key = btn.dataset.site ?? '';
        close();
        onSelect(key || null);
      });
    });
  };
  bindRows();
  // 搜索过滤（保留“全部站点”首行）。
  el.querySelector<HTMLInputElement>('#site-search')?.addEventListener('input', (e) => {
    const q = (e.target as HTMLInputElement).value.trim().toLowerCase();
    const filtered = q
      ? sites.filter((s) => s.name.toLowerCase().includes(q) || s.key.toLowerCase().includes(q))
      : sites;
    listEl.innerHTML = allRow + rowHtml(filtered, 0);
    bindRows();
  });
  // 打开时把当前选中站点滚动到可见区域。
  const selected = listEl.querySelector<HTMLElement>('.list-row.is-selected');
  if (selected) selected.scrollIntoView({ block: 'center' });
}

function renderImportDialog(onDone: () => void) {
  renderTextImportDialog(
    '导入订阅',
    '粘贴 TVBox JSON 的 URL，或直接粘贴 JSON 内容。本项目不内置任何站源；本地离线包可同时填写包目录自动把相对路径改写为托管 file://。',
    '订阅 URL 或 JSON',
    async (text, packageRoot) => {
      const rewritten = !/^https?:\/\//i.test(text) && packageRoot
        ? await localImportRewrite(text, packageRoot)
        : text;
      return importSubscription(rewritten);
    },
    (count) => {
      onDone();
      showToast(`已导入 ${count} 个站点`);
    },
    true,
  );
}

function showToast(message: string) {
  const el = document.createElement('div');
  el.className = 'toast';
  el.textContent = message;
  document.body.appendChild(el);
  setTimeout(() => el.remove(), 2600);
}

function renderBackupDialog(json: string, title = '导出设置备份') {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>${title}</h2>
      <p>复制下方 JSON 并妥善保存。它包含站点、收藏、历史与设置，不含任何影视内容；合并 JSON 记录；同键以导入文件为准。</p>
      <textarea id="backup-text" readonly style="width:100%;height:220px;background:var(--card-2);color:var(--text);border:1px solid var(--divider);border-radius:14px;padding:12px;font-size:11px;font-family:monospace">${escapeHtml(json)}</textarea>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>关闭</button>
        <button class="btn-primary" data-copy>复制</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-copy]')?.addEventListener('click', async () => {
    const text = el.querySelector<HTMLTextAreaElement>('#backup-text')!;
    try {
      await navigator.clipboard.writeText(text.value);
      showToast('已复制到剪贴板');
    } catch {
      text.select();
      showToast('请手动复制选中的文本');
    }
  });
}

/**
 * 备份导入（对齐上游 backup_restore_flow：校验 → 脱敏预览 → 确认 → 再次校验 → 执行）。
 * 四类个人数据逐项校验，损坏整类拒绝导入；确认后才覆盖本地。
 */
function renderBackupImportDialog() {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>导入备份</h2>
      <p>粘贴此前导出的完整 JSON 备份。导入前会校验数据，损坏的备份将被拒绝；确认后才覆盖本地数据。</p>
      <textarea id="restore-input" placeholder="粘贴备份 JSON" style="width:100%;height:160px;background:var(--card-2);color:var(--text);border:1px solid var(--divider);border-radius:14px;padding:12px;font-size:11px;font-family:monospace"></textarea>
      <div id="restore-preview" class="restore-preview" hidden></div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-check>校验并预览</button>
        <button class="btn-primary" data-apply hidden>确认覆盖导入</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const close = () => el.remove();
  el.querySelector('[data-close]')?.addEventListener('click', close);
  const input = el.querySelector<HTMLTextAreaElement>('#restore-input')!;
  const preview = el.querySelector<HTMLElement>('#restore-preview')!;
  const checkBtn = el.querySelector<HTMLButtonElement>('[data-check]')!;
  const applyBtn = el.querySelector<HTMLButtonElement>('[data-apply]')!;
  let validatedText = '';

  checkBtn.addEventListener('click', async () => {
    const text = input.value.trim();
    if (!text) { showToast('请先粘贴备份 JSON'); return; }
    checkBtn.textContent = '校验中…';
    try {
      const result = await validateBackup(text);
      preview.hidden = false;
      if (!result.formatKnown) {
        preview.innerHTML = `<strong>无法识别的备份格式</strong><div>未导入任何数据。</div>`;
        applyBtn.hidden = true;
        showToast('无法识别的备份格式');
      } else if (!result.canImport) {
        preview.innerHTML = `<strong>备份校验未通过，未导入</strong>${result.previewLines.map((l) => `<div>${escapeHtml(l)}</div>`).join('')}`;
        applyBtn.hidden = true;
        showToast('备份校验未通过，未导入');
      } else {
        // 对齐上游 `applyBackupImportDecision`：把四类决策预演到当前本地快照，只展示脱敏结果。
        let decisionLines: string[] = [];
        try {
          const localText = await exportBackup();
          const decision = await backupImportPreview(text, false, localText);
          decisionLines = decision.previewLines || [];
          if (decision.appliedLocal) {
            const counts = Object.entries(decision.appliedLocal)
              .filter(([, v]) => Array.isArray(v))
              .map(([k, v]) => `${k}: ${(v as unknown[]).length}`);
            if (counts.length) decisionLines = [...decisionLines, `本地预演 → ${counts.join('，')}`];
          }
        } catch { /* 决策预览不可用时仍保留基础校验预览 */ }
        preview.innerHTML = `<strong>校验通过，确认后将按下列方式恢复：</strong>${result.previewLines.map((l) => `<div>${escapeHtml(l)}</div>`).join('')}`
          + (decisionLines.length ? `<div class="restore-preview__decision">${decisionLines.map((l) => `<div>${escapeHtml(l)}</div>`).join('')}</div>` : '');
        validatedText = text;
        applyBtn.hidden = false;
      }
    } catch (e) {
      preview.hidden = true;
      showToast(`校验失败：${String(e)}`);
    } finally {
      checkBtn.textContent = '校验并预览';
    }
  });

  applyBtn.addEventListener('click', async () => {
    if (!validatedText) return;
    applyBtn.textContent = '导入中…';
    try {
      // 应用前再次校验，防止确认按钮绕过校验（对齐上游 backup_restore_flow）。
      const recheck = await validateBackup(validatedText);
      if (!recheck.canImport) {
        showToast('备份校验未通过，未导入');
        return;
      }
      // 对齐上游 applyBackupRestore：应用前通过四态流程再次校验，确认按钮不能绕过校验。
      const flow = await backupRestoreFlowHandle({
        action: 'confirm', rawText: validatedText, confirmed: true,
      });
      if (flow.outcome !== 'ready') {
        showToast(String(flow.message || '备份校验未通过，未导入'));
        return;
      }
      await importBackup(validatedText, true);
      await store.init();
      void renderTab();
      close();
      showToast('备份已恢复，建议重启应用');
    } catch (e) {
      showToast(`导入失败：${String(e)}`);
    } finally {
      applyBtn.textContent = '确认覆盖导入';
    }
  });
}

/** 设置页「运行日志查看」：应用内直接看最近一份日志，支持刷新 / 复制 / 导出。 */
function renderLogDialog() {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog dialog--wide log-viewer">
      <h2>运行日志 <small>最近一份 · 末尾 800 行</small></h2>
      <p>站点加载、网盘扫码与播放失败原因都会记录在这里。排错时可直接复制或导出全部日志。</p>
      <pre class="log-viewer__body" id="log-viewer-body">正在读取…</pre>
      <div class="dialog__actions">
        <button class="btn-ghost" data-close>关闭</button>
        <button class="btn-ghost" data-refresh>刷新</button>
        <button class="btn-ghost" data-copy>复制</button>
        <button class="btn-ghost" data-open-dir>打开目录</button>
        <button class="btn-primary" data-export>导出全部</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const body = el.querySelector<HTMLElement>('#log-viewer-body')!;
  const load = async () => {
    body.textContent = '正在读取…';
    try {
      const text = await readLogs(800);
      body.textContent = text || '（暂无日志内容）';
      body.scrollTop = body.scrollHeight;
    } catch (e) {
      body.textContent = `读取失败：${String(e)}`;
    }
  };
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-refresh]')?.addEventListener('click', () => void load());
  el.querySelector('[data-copy]')?.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(body.textContent ?? '');
      showToast('日志已复制到剪贴板');
    } catch {
      showToast('复制失败，请手动选中文本');
    }
  });
  el.querySelector('[data-open-dir]')?.addEventListener('click', async () => {
    try {
      await openLogDir();
    } catch (e) {
      showToast(`打开日志目录失败：${String(e)}`);
    }
  });
  el.querySelector('[data-export]')?.addEventListener('click', async () => {
    try {
      const path = await exportLogs();
      showToast(`日志已导出：${path}`);
    } catch (e) {
      showToast(`导出日志失败：${String(e)}`);
    }
  });
  void load();
}

function renderAboutDialog(version = APP_VERSION) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog dialog--wide">
      <h2>关于 MisaTV 桌面版</h2>
      <p>Rust + Tauri 2 + 内置 mpv 实现的 Windows 桌面端，GPL-3.0 开源，标注上游 yagami-hue/MisaTV。</p>
      <p>本项目不提供、不存储、不分发任何音视频内容，不内置任何影视源。所有订阅由使用者自行提供，其合法性与后果由使用者自行承担。</p>
      <div class="update-check" id="update-check">
        <div class="update-check__row"><span>当前版本</span><b>${escapeHtml(version)}</b></div>
        <div class="update-check__status" id="update-status">正在检查更新…</div>
        <div class="update-check__status" id="update-version-pair">${escapeHtml(v348UpstreamCopy('当前版本 v$kAppVersion  ·  最新 v${_release.version}', { kAppVersion: version.replace(/^v/, ''), _release: { version: '…' } }))}</div>
        <div class="update-check__notes" id="update-notes" hidden></div>
      </div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-open-releases hidden id="update-releases">前往发布页</button>
        <button class="btn-ghost" data-open-download hidden id="update-download">下载安装包</button>
        <button class="btn-primary" data-install-download hidden id="update-install">下载并安装</button>
        <button class="btn-primary" data-close>关闭</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());

  // 真检查更新（对齐上游 UpdateService）：latest → releases 列表 → tags 三级回退。
  const status = el.querySelector<HTMLElement>('#update-status')!;
  const notes = el.querySelector<HTMLElement>('#update-notes')!;
  const btnReleases = el.querySelector<HTMLElement>('#update-releases')!;
  const btnDownload = el.querySelector<HTMLElement>('#update-download')!;
  const btnInstall = el.querySelector<HTMLElement>('#update-install')!;
  let htmlUrl = '';
  let downloadUrl = '';
  btnReleases.addEventListener('click', () => { if (htmlUrl) void openExternal(htmlUrl).catch(() => showToast('无法打开浏览器')); });
  btnDownload.addEventListener('click', () => { if (downloadUrl) void openExternal(downloadUrl).catch(() => showToast('无法打开浏览器')); });
  // 应用内下载并安装 MSI（对齐上游 update_download.dart）。
  btnInstall.addEventListener('click', () => {
    if (!downloadUrl) return;
    btnInstall.setAttribute('disabled', 'true');
    btnInstall.textContent = '下载中…';
    status.textContent = '正在下载更新包，请稍候…';
    const fileName = `MisaTV-update-${Date.now().toString(36)}.msi`;
    void downloadUpdate(downloadUrl, fileName).then(async (path) => {
      status.textContent = `下载完成：${path}，正在启动安装…`;
      await installUpdate(path);
      showToast('已启动安装程序');
    }).catch((e) => {
      status.textContent = `下载或安装失败：${String(e)}`;
      btnInstall.removeAttribute('disabled');
      btnInstall.textContent = '下载并安装';
    });
  });

  void checkUpdate(version).then(({ release, hasUpdate }) => {
    if (!release) {
      status.textContent = '暂时无法获取版本信息（网络不可用或仓库暂无发布）。';
      return;
    }
    htmlUrl = release.htmlUrl;
    downloadUrl = release.downloadUrl;
    const pair = el.querySelector<HTMLElement>('#update-version-pair');
    if (pair) pair.textContent = v348UpstreamCopy('当前版本 v$kAppVersion  ·  最新 v${_release.version}', {
      kAppVersion: version.replace(/^v/, ''),
      _release: { version: release.tag.replace(/^v/, '') },
    });
    if (hasUpdate) {
      status.innerHTML = `<b>${escapeHtml(renderUpstreamCopy('发现新版本 v${_release.version}', { _release: { version: release.tag.replace(/^v/, '') } }))}</b>`;
      if (release.notes) {
        notes.textContent = release.notes.length > 1200 ? release.notes.slice(0, 1200) + '…' : release.notes;
        notes.hidden = false;
      }
      btnReleases.hidden = false;
      if (downloadUrl) { btnDownload.hidden = false; btnInstall.hidden = false; }
    } else {
      status.textContent = '已是最新版本。';
    }
  }).catch(() => {
    status.textContent = '检查更新失败，请稍后重试或前往发布页查看。';
    htmlUrl = `https://github.com/${'Yuhaitao-920/MisaTV-Tauri-Desktop'}/releases`;
    btnReleases.hidden = false;
  });
}

/**
 * 启动自动检查更新（对齐上游 UpdateGate）：非模态横幅提示，不打断首屏。
 * 点「查看详情」打开完整的关于/更新对话框，可关闭；本次启动只提示一次。
 */
function showUpdateBanner(release: import('./update').AppRelease) {
  if (document.getElementById('startup-update-banner')) return;
  const banner = document.createElement('div');
  banner.id = 'startup-update-banner';
  banner.className = 'startup-update-banner';
  banner.innerHTML = `
    <span class="startup-update-banner__icon">↑</span>
    <span class="startup-update-banner__text"><b>${escapeHtml(renderUpstreamCopy('发现新版本 v${_release.version}', { _release: { version: release.tag.replace(/^v/, '') } }))}</b>，点击查看详情</span>
    <button class="startup-update-banner__open">查看详情</button>
    <button class="startup-update-banner__close" aria-label="关闭">×</button>`;
  document.body.appendChild(banner);
  banner.querySelector('.startup-update-banner__open')?.addEventListener('click', () => {
    banner.remove();
    renderAboutDialog();
  });
  banner.querySelector('.startup-update-banner__close')?.addEventListener('click', () => banner.remove());
}

function escapeHtml(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

/** 源健康：异步填充真实熔断状态（对齐上游 SourceCircuitBreaker 的设置页展示）。 */
async function paintCircuit(host: HTMLElement) {
  const list = host.querySelector<HTMLElement>('#circuit-list');
  if (!list) return;
  try {
    const snap = await circuitSnapshot();
    // 更新分组标题的冷却计数（同步渲染时用的是旧值）。
    const section = list.closest('.set-section');
    const trail = section?.querySelector<HTMLElement>('.set-section__trail');
    const summary = section?.querySelector<HTMLElement>('.set-section__summary');
    const label = snap.coolingCount ? `${snap.coolingCount} 个冷却中` : '当前没有冷却中的源';
    if (trail) trail.textContent = label;
    if (summary) summary.textContent = label;
    if (!snap.records.length) {
      list.innerHTML = `<div class="set-mini-hint">当前没有冷却中的源。搜索失败会自动记账并按阶梯熔断，成功一次即恢复。</div>`;
      return;
    }
    list.innerHTML = snap.records.map((r) => {
      const mins = Math.max(1, Math.ceil(r.remainingSecs / 60));
      return `<div class="circuit-row">
        <div class="circuit-row__top"><b>${escapeHtml(r.key)}</b><span>失败 ${r.failureCount} 次 · 冷却剩余 ${mins} 分钟</span></div>
        <div class="circuit-row__err">${escapeHtml(r.lastError || '无错误信息')}</div>
        <button class="btn-ghost btn-ghost--sm" data-circuit-reset="${escapeHtml(r.key)}">重置该源</button>
      </div>`;
    }).join('');
    // 单源重置按钮
    list.querySelectorAll<HTMLElement>('[data-circuit-reset]').forEach((btn) => {
      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        const key = btn.dataset.circuitReset ?? '';
        void circuitReset(key).then(() => paintCircuit(host)).catch(() => showToast('重置失败'));
      });
    });
  } catch {
    list.innerHTML = `<div class="set-mini-hint">熔断状态读取失败，请稍后重试。</div>`;
  }
}

/** 主题色五档（对齐上游 accentPalette），覆盖 CSS 的 --accent 系列变量。 */
const ACCENT_PALETTE = [
  { main: '#8fbf8f', soft: 'rgba(143,191,143,0.16)', strong: 'rgba(143,191,143,0.26)' }, // 抹茶绿
  { main: '#79a8d6', soft: 'rgba(121,168,214,0.16)', strong: 'rgba(121,168,214,0.26)' }, // 雾蓝
  { main: '#df9a62', soft: 'rgba(223,154,98,0.16)', strong: 'rgba(223,154,98,0.26)' },   // 暖橙
  { main: '#b396d8', soft: 'rgba(179,150,216,0.16)', strong: 'rgba(179,150,216,0.26)' }, // 薰衣草
  { main: '#d97b8b', soft: 'rgba(217,123,139,0.16)', strong: 'rgba(217,123,139,0.26)' }, // 莓红
];
function applyAccent() {
  const idx = store.state?.settings?.accentIndex ?? 0;
  const p = ACCENT_PALETTE[Math.max(0, Math.min(ACCENT_PALETTE.length - 1, idx))];
  const root = document.documentElement;
  root.style.setProperty('--accent', p.main);
  root.style.setProperty('--accent-soft', p.soft);
  root.style.setProperty('--accent-strong', p.strong);
}

/** 统一解析当前应生效的主题（对齐上游 AppState.themeMode）。
 *  优先级：settings.themeMode（system/light/dark） > 旧 state.theme > system。
 *  "跟随系统"按 prefers-color-scheme 实时判定；CSS 默认（无 light 标记）即深色。 */
function resolveThemeMode(): 'light' | 'dark' {
  const mode = store.state?.settings?.themeMode ?? store.state?.theme ?? 'system';
  if (mode === 'light') return 'light';
  if (mode === 'dark') return 'dark';
  // system：跟随系统外观。
  try {
    return window.matchMedia?.('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
  } catch {
    return 'dark';
  }
}

function applyTheme(): void {
  document.documentElement.dataset.theme = resolveThemeMode();
}

function render() {
  applyTheme();
  applyUiSettings();
  document.documentElement.dataset.view = viewMode;
  applyAccent();
  app.innerHTML = shell();
  bindTitleBar();
  void renderTab();
  // ?preview=1 仅用于浏览器内静态预览界面，不影响 Tauri 正式包。
  if (store.state && !store.state.eulaAccepted && !location.search.includes('preview=1')) renderEula();
}

/**
 * 渲染首页并缓存影片列表，供打开详情时取回完整 Vod。
 * activeSiteName / activeCategoryId 让站点名与分类高亮跟随实际选中状态。
 */
/** 轻量「正在更新…」提示：缓存秒开后后台静默刷新期间显示，完成后移除。
 *  直接操作 DOM 而非整页重绘，避免刷新期间打断用户的分类/滚动操作。
 *  用户要求保留加载提示，但不要常驻装饰行——只在真正刷新时存在。 */
function showHomeUpdating(host: HTMLElement, siteName: string) {
  if (host.querySelector('#home-updating-row')) return;
  const page = host.querySelector('#page-home');
  const anchor = page?.querySelector('.category-bar');
  if (!anchor) return;
  const row = document.createElement('div');
  row.className = 'updating-row';
  row.id = 'home-updating-row';
  row.innerHTML = `<span class="updating-row__spin">${icons.refresh}</span><span>正在更新「${escapeHtml(siteName)}」的最新内容...</span>`;
  anchor.after(row);
}
function hideHomeUpdating(host: HTMLElement) {
  host.querySelector('#home-updating-row')?.remove();
}

/** 从当前持久化设置构造内容过滤配置（对齐上游 app.contentFilter）。 */
function currentContentFilter(): ContentFilterConfig {
  const s = store.state?.settings ?? ({} as AppSettings);
  return resolveFilterConfig(s.contentFilterEnabled, s.contentFilterKeywords, s.contentFilterPasswordHash);
}

function paintHome(host: HTMLElement, list: VodList, loading = false, activeSiteName?: string) {
  // 内容过滤：命中屏蔽词的条目与分类从首页剔除（对齐上游 home_page.dart _visibleItems/_visibleClasses）。
  const cfg = currentContentFilter();
  let hiddenCount = 0;
  let filtered = list;
  if (filterActive(cfg)) {
    const kept = list.list.filter((v) => !blocksVod(cfg, v));
    hiddenCount = list.list.length - kept.length;
    const keptCats = list.categories.filter((c) => !blocksCategory(cfg, c));
    filtered = { ...list, list: kept, categories: keptCats };
  }
  listCache = filtered.list;
  const siteNames = availableSiteNames();
  rememberHomeCategories(activeSiteKey, filtered.categories);
  const categories = currentHomeCategories(filtered);
  const displayList: VodList = { ...filtered, categories };
  // 记录成功渲染的快照，供返回主页时零网络复原（见 homeRenderSnapshot 注释）。
  // loading=true 是分页/分类切换的临时空态，不能覆盖真实快照。
  if (!loading) homeRenderSnapshot = { list: displayList, siteName: activeSiteName };

  if (viewMode === 'immersive') {
    host.innerHTML = renderImmersiveHome(
      displayList, activeSiteName ?? '全部站点', activeCategoryId, categories, loading,
    );
    // 自动匹配标题字体：按 hero 焦点作品的地区/题材选字体（对齐上游 buildHeroTitlePlan）。
    if (store.state?.settings?.immersiveFont === '__auto__') {
      const hero = (displayList.list ?? []).find((v) => v.cover);
      if (hero) {
        currentImmersiveFocus = {
          title: hero.name,
          genres: hero.typeName ? hero.typeName.split(/[,，/、]/).map((x) => x.trim()).filter(Boolean) : [],
          countries: hero.area ? [hero.area] : [],
        };
        applyUiSettings();
      }
    }
    bindImmersive(host, {
      openDetail: (id, title) => {
        const vod = listCache.find((v) => v.id === id) ?? { id, name: title };
        openDetail(id, title, vod);
      },
      onPickSource: () => homeHandlers(host).onSiteManager(),
      onPushPlay: () => pushPlayDialog({ onOpenUrl: (url, title) => openPlayer(title, url), onOpenPush: (url, title, headers) => void enterPlayer(title, url, true, headers) }),
      onCategory: (typeId) => {
        if (typeId === '__search__') {
          let q = '';
          try { q = localStorage.getItem('misatv.pendingSearch') ?? ''; localStorage.removeItem('misatv.pendingSearch'); } catch { /* ignore */ }
          requestSearch(q);
          return;
        }
        homeHandlers(host).onCategory(typeId);
      },
    });
    return;
  }

  host.innerHTML = renderHome(displayList.list, categories, siteNames, {
    activeSiteName,
    activeCategoryId: activeCategoryId,
    loading,
    showQuote: store.state?.settings?.immersiveSubtitleCycle !== false,
    page: list.page,
    pageCount: list.pageCount,
    hasMore: !!list.pageCount && list.page < list.pageCount,
    hiddenCount,
    resumePicks: collectHomeResumePicks(),
  });
  bindHome(host, homeHandlers(host, filtered));
}

/**
 * 首页真实续播条（对齐上游 9b9b `_compactHome`：只展示真实进度，不用推荐海报补位）。
 * 按最近观看降序取前 3 条，同一影片去重，进度优先按 durationMs / positionMs 计算。
 */
function collectHomeResumePicks(): ResumePick[] {
  const hist = [...memberHistory(store.state)]
    .filter((h) => h.progress > 0)
    .sort((a, b) => (b.updatedAt ?? 0) - (a.updatedAt ?? 0));
  const picks: ResumePick[] = [];
  const seen = new Set<string>();
  for (const h of hist) {
    const identity = h.vodId || h.title;
    if (seen.has(identity)) continue;
    seen.add(identity);
    const ratio = h.durationMs && h.durationMs > 0
      ? Math.min(1, (h.positionMs ?? h.progress * 1000) / h.durationMs)
      : Math.min(0.98, (h.progress % 2700) / 2700);
    picks.push({
      key: h.id,
      title: h.title,
      cover: h.cover,
      info: [h.episodeName, h.sourceName].filter(Boolean).join(' · '),
      progress: Math.max(0.02, ratio),
    });
    if (picks.length >= 3) break;
  }
  return picks;
}

/**
 * 按当前分类从完整列表本地过滤；命中缓存时零网络请求，秒级响应。
 * 聚合了多个站点时各站 typeId 不统一，因此按「分类 id / 分类名 / 影片类型名」多重匹配。
 */
function filteredHome(list: VodList, typeId: string | null, activeCategory?: VodCategory): VodList {
  if (!typeId) return list;
  const catName = activeCategory?.name ?? '';
  const items = list.list.filter((v) => {
    if (v.typeId === typeId || v.typeName === typeId) return true;
    // 跨站点：用选中分类的名字去匹配影片 typeName（如“动漫/电影/综艺”）。
    if (catName && v.typeName === catName) return true;
    return false;
  });
  // 过滤不出时返回空列表（而非回退全部），让分类切换所见即所得。
  return { ...list, list: items, page: 1, pageCount: 1 };
}

/** 可用站点名：上游口径为已启用站点。 */
function availableSiteNames(): string[] {
  const configs = (store.state?.siteConfigs ?? []).filter((s) => s.enabled !== false);
  if (configs.length) return configs.map((s) => s.name);
  return store.state?.sites ?? [];
}

/** 当前选中站点的展示名；聚合视图返回“全部站点”。 */
function currentSiteDisplayName(): string | undefined {
  if (!activeSiteKey) return '全部站点';
  return (store.state?.siteConfigs ?? []).find((s) => s.key === activeSiteKey)?.name
    ?? '全部站点';
}

/** 对齐上游 AppScope.requestSearch：从任意页面跳到搜索页并自动搜索。 */
function requestSearch(keyword: string) {
  if (!keyword) return;
  pendingSearchKeyword = keyword;
  overlay = 'none';
  currentTab = 'search';
  if (requestSearchTimer) window.clearTimeout(requestSearchTimer);
  requestSearchTimer = window.setTimeout(() => {
    requestSearchTimer = undefined;
    const host = app.querySelector<HTMLElement>('#page-host');
    const input = host?.querySelector<HTMLInputElement>('#search-input');
    if (!input) return;
    input.value = pendingSearchKeyword;
    pendingSearchKeyword = '';
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  }, 0);
  void renderTab();
}

/** 用户是否显式选过站点（含主动选“全部站点”）。用于区分“从未选过”与“主动聚合”。 */
function siteChoiceMade(): boolean {
  try {
    return localStorage.getItem('misatv.siteChoiceMade') === '1';
  } catch {
    return false;
  }
}

/** 持久化当前站点选择，重启后保持。 */
function selectSite(siteKey: string | null) {
  activeSiteKey = siteKey;
  try {
    if (siteKey) localStorage.setItem('misatv.activeSiteKey', siteKey);
    else localStorage.removeItem('misatv.activeSiteKey');
    localStorage.setItem('misatv.siteChoiceMade', '1');
  } catch {
    // 忽略隐私模式下的存储失败
  }
}

/* ===== 站点收藏夹（对齐上游 site_favorites.dart）===== */
const FAV_SITES_KEY = 'misatv.favoriteSites';

/** 读取收藏的站点 key 列表（本机持久化，隐私模式下退化为内存）。 */
function favoriteSiteKeys(): string[] {
  try {
    const raw = localStorage.getItem(FAV_SITES_KEY);
    const arr = raw ? JSON.parse(raw) : [];
    return Array.isArray(arr) ? arr.filter((x): x is string => typeof x === 'string') : [];
  } catch {
    return [];
  }
}

function isFavoriteSite(key: string): boolean {
  return favoriteSiteKeys().includes(key);
}

/** 切换站点收藏；返回切换后是否收藏。 */
function toggleFavoriteSite(key: string): boolean {
  const set = new Set(favoriteSiteKeys());
  const on = !set.has(key);
  if (on) set.add(key);
  else set.delete(key);
  try {
    localStorage.setItem(FAV_SITES_KEY, JSON.stringify([...set]));
  } catch {
    // 隐私模式下忽略写入失败
  }
  return on;
}

/** 打开站点收藏夹：列出已收藏站点，点选立即切换为当前站点。 */
function openSiteFavoritesDialog() {
  const all = store.state?.siteConfigs ?? [];
  const favs = favoriteSiteKeys()
    .map((k) => all.find((s) => s.key === k))
    .filter((s): s is NonNullable<typeof s> => Boolean(s));
  if (!favs.length) {
    showToast('还没有收藏站点：在「内容订阅 → 站点」里点 ♡ 收藏');
    return;
  }
  const el = document.createElement('div');
  el.className = 'overlay';
  const activeKey = activeSiteKey;
  el.innerHTML = `
    <div class="dialog">
      <h2>站点收藏夹</h2>
      <p>已收藏 ${favs.length} 个站点，点选即可切换为当前站点。</p>
      <div class="choice-list">
        ${favs.map((s) => `<button class="choice-item ${s.key === activeKey ? 'is-active' : ''}" data-key="${escapeHtml(s.key)}">${escapeHtml(s.name)} <small>${s.key === activeKey ? '当前 ✓' : '切换'}</small></button>`).join('')}
      </div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button></div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelectorAll<HTMLButtonElement>('[data-key]').forEach((b) => b.addEventListener('click', () => {
    const key = b.dataset.key ?? '';
    selectSite(key);
    el.remove();
    homeCategoryCache.clear();
    showToast(`已切换到：${favs.find((s) => s.key === key)?.name ?? key}`);
    void renderTab();
  }));
}

/* ===== v2.45：把此前只有 Toast 的入口接成真功能 ===== */

/** 把外观/布局类设置一次性落到根节点，CSS 按 data-* 渲染；无需重绘整页。 */
function applyUiSettings(): void {
  const s = store.state?.settings ?? ({} as AppSettings);
  const root = document.documentElement;
  root.dataset.bottomBar = s.bottomBarMode ?? 'fixed';
  root.dataset.navPosition = effectiveNavPosition(s.navBarPosition);
  root.dataset.barSize = s.barSize ?? 'standard';
  // 首页每行封面数：0 = 自动（按窗口宽度），4-8 = 固定列数；
  // 兼容旧版遗留的 homeColumns 字段，两个字段统一走同一口径（对齐上游 local_store.dart）。
  const rawCover = s.homeCoverCount ?? s.homeColumns ?? 0;
  const coverCount = typeof rawCover === 'number' ? rawCover : (rawCover === 'auto' ? 0 : Number(rawCover));
  root.dataset.coverCount = Number.isInteger(coverCount) && coverCount >= 4 && coverCount <= 8
    ? String(coverCount) : 'auto';
  root.dataset.liveLayout = s.liveLayout ?? 'grid';
  const wrap = String(s.immersiveLineWrap ?? '自动');
  root.dataset.immersiveWrap = ['4', '6', '8'].includes(wrap) ? wrap : 'auto';
  root.dataset.categoryBrowse = s.categoryBrowse ?? 'page';
  // 沉浸模式字号倍率（对齐上游 immersiveFontScale / TextScaler.linear）：作用于整个沉浸界面。
  const imScale = [1, 1.1, 1.2].includes(s.immersiveFontScale ?? 1) ? (s.immersiveFontScale ?? 1) : 1;
  root.style.setProperty('--im-font-scale', String(imScale));
  const imFont = (s.immersiveFont ?? '').trim();
  if (imFont.startsWith('hero:')) {
    // 指定某个已安装的字体包（对齐上游 HeroFontRole）。
    const role = imFont.slice(5);
    root.dataset.immersiveFont = '1';
    root.style.setProperty('--immersive-font', `"MisatvHero-${role}", sans-serif`);
  } else if (imFont === '__auto__') {
    // 自动匹配：按当前沉浸焦点作品的地区/题材选字体（进入沉浸页/切焦点时更新）。
    root.dataset.immersiveFont = '1';
    const auto = autoHeroFontForFocus();
    root.style.setProperty('--immersive-font', auto || 'inherit');
  } else if (imFont) {
    root.dataset.immersiveFont = '1';
    root.style.setProperty('--immersive-font', JSON.stringify(imFont));
  } else {
    delete root.dataset.immersiveFont;
    root.style.removeProperty('--immersive-font');
  }
}

/** 自动匹配模式：按沉浸页当前焦点作品（第一个 hero 卡）的地区/题材选字体。 */
function autoHeroFontForFocus(): string | null {
  return resolveHeroFontFamily({
    title: currentImmersiveFocus?.title || '',
    originalTitle: currentImmersiveFocus?.originalTitle,
    genres: currentImmersiveFocus?.genres,
    countries: currentImmersiveFocus?.countries,
  });
}

const SUB_HISTORY_KEY = 'misatv.subHistory';
const KAZUMI_KEY = 'misatv.kazumiRules';

interface SubHistoryItem { at: string; url: string; count: number; snapshot?: string }

function readSubHistory(): SubHistoryItem[] {
  try {
    const raw = localStorage.getItem(SUB_HISTORY_KEY);
    const arr = raw ? JSON.parse(raw) : [];
    return Array.isArray(arr) ? arr.filter((x): x is SubHistoryItem => Boolean(x && x.at && x.url)) : [];
  } catch {
    return [];
  }
}

/** 订阅导入前的配置快照（对齐上游 _showProfileHistory 的回滚能力）。 */
function captureSubscriptionSnapshot(): string | undefined {
  const s = store.state;
  if (!s) return undefined;
  try {
    return JSON.stringify({
      sites: s.sites,
      siteConfigs: s.siteConfigs,
      parses: s.parses,
      flags: s.flags,
      spiderUrl: s.spiderUrl,
      liveChannels: s.liveChannels,
    });
  } catch {
    return undefined;
  }
}

function recordSubHistory(url: string, count: number, snapshot?: string): void {
  const list = [{ at: new Date().toLocaleString('zh-CN', { hour12: false }), url, count, snapshot }, ...readSubHistory()].slice(0, 30);
  // 只保留最近 10 份快照，避免订阅很大时 localStorage 膨胀。
  for (let i = 10; i < list.length; i++) delete list[i].snapshot;
  try { localStorage.setItem(SUB_HISTORY_KEY, JSON.stringify(list)); } catch { /* 配额不足时退化为不存快照 */ }
}

function openSubHistoryDialog(): void {
  const list = readSubHistory();
  if (!list.length) { showToast('还没有订阅刷新记录：刷新一次订阅后即可查看'); return; }
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>订阅历史</h2>
      <p>本机最近 ${list.length} 次订阅刷新记录（不上传）。有快照的记录可一键回滚到导入前的站点与直播源。</p>
      <div class="choice-list">
        ${list.map((h, i) => `<div class="choice-item is-static"><b>${escapeHtml(h.at)}</b><small>${escapeHtml(h.url)} · ${h.count} 条</small>${h.snapshot ? `<button class="btn-ghost" data-restore="${i}" style="margin-left:auto">恢复此快照</button>` : ''}</div>`).join('')}
      </div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelectorAll<HTMLButtonElement>('[data-restore]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const item = list[Number(btn.dataset.restore)];
      if (!item?.snapshot) return;
      try {
        const snap = JSON.parse(item.snapshot) as Partial<AppState>;
        void store.patch(snap).then(() => {
          homeCategoryCache.clear();
          showToast('已恢复到该次导入前的订阅配置');
          el.remove();
          void renderTab();
        });
      } catch {
        showToast('快照解析失败');
      }
    });
  });
}

/** 读取本地文本（UTF-8 优先，失败回退 GBK，对齐上游 LocalLiveService._decode）。 */
async function readPickedText(file: File): Promise<string> {
  const buf = await file.arrayBuffer();
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(buf).replace(/^\uFEFF/, '');
  } catch {
    try { return new TextDecoder('gbk').decode(buf).replace(/^\uFEFF/, ''); }
    catch { return new TextDecoder('utf-8').decode(buf).replace(/^\uFEFF/, ''); }
  }
}

/** 播放性能统计弹窗（对齐上游 play_performance.dart）。 */
function openPlayPerfDialog(): void {
  const samples = recentPlaybackPerformance();
  const rows = samples.length
    ? samples.map((p) => `
        <div class="setting-item">
          <span class="setting-item__label">${new Date(p.at).toLocaleTimeString('zh-CN', { hour12: false })} ${p.success ? '✓' : '✕'}</span>
          <span class="setting-item__value">create ${p.createMs}ms · loadFile ${p.loadFileMs}ms · 首帧 ${p.firstFrameMs || '—'}ms</span>
        </div>`).join('')
    : '<div class="set-mini-hint">本次运行还没有播放性能样本。打开一次视频后即可查看。</div>';
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog"><h2>播放性能统计</h2><p>本次运行内最近 ${samples.length} 次起播的阶段耗时（对齐上游 play_performance）。</p>${rows}<div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div></div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
}

/** 匿名播放诊断报告（对齐上游 diagnostics/play_diagnosis.dart）。 */
/** 播放器控制栏与快捷键偏好（对齐上游 PlayerChromePrefs / PlayerShortcuts）。 */
function openPlayerChromeDialog(): void {
  const member = store.state?.activeViewerId || 'viewer-default';
  let chrome = loadChromePrefs(member);
  let shortcuts = loadPlayerShortcuts(member);
  let pendingBind: (typeof PLAYER_SHORTCUT_IDS)[number] | null = null;
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = '<div class="dialog" style="max-width:640px"><h2>控制栏与快捷键</h2><div data-body></div><div class="dialog__actions"><button class="btn-ghost" data-reset>恢复默认</button><button class="btn-ghost" data-close>关闭</button></div></div>';
  const body = el.querySelector<HTMLElement>('[data-body]')!;
  const render = () => {
    const order = visibleChromeOrder(chrome);
    const chromeRows = CHROME_ACTION_IDS.map((id) => {
      const idx = order.indexOf(id);
      const visible = idx >= 0;
      return `<div class="setting-item" style="gap:8px">
        <span class="setting-item__label">${escapeHtml(id)}<small>${visible ? `第 ${idx + 1} 位` : '已隐藏'}</small></span>
        <span style="display:flex;gap:4px">
          <button class="setting-chip" data-chrome-up="${id}" ${!visible ? 'disabled' : ''}>↑</button>
          <button class="setting-chip" data-chrome-down="${id}" ${!visible ? 'disabled' : ''}>↓</button>
          <button class="setting-chip" data-chrome-vis="${id}" ${id === 'settings' ? 'disabled' : ''}>${visible ? '隐藏' : '显示'}</button>
        </span>
      </div>`;
    }).join('');
    const shortcutRows = PLAYER_SHORTCUT_IDS.map((id) => `<div class="setting-item" style="gap:8px">
      <span class="setting-item__label">${escapeHtml(playerShortcutLabel(id))}<small>${escapeHtml(id)}</small></span>
      <span style="display:flex;gap:8px;align-items:center">
        <b>${escapeHtml(logicalKeyDisplayName(shortcuts[id]))}</b>
        <button class="setting-chip" data-rebind="${id}" ${id === 'back' ? 'disabled' : ''}>${pendingBind === id ? '请按键…' : '重绑'}</button>
      </span>
    </div>`).join('');
    body.innerHTML = `<p>按成员隔离；设置入口永不可隐藏。修改后重新进入播放器生效。</p>
      <div class="panel__title">控制栏动作顺序</div>${chromeRows}
      <div class="panel__title">播放器快捷键</div>${shortcutRows}`;
    body.querySelectorAll<HTMLElement>('[data-chrome-vis]').forEach((btn) =>
      btn.addEventListener('click', () => {
        const id = btn.dataset.chromeVis as (typeof CHROME_ACTION_IDS)[number];
        chrome = setChromeHidden(chrome, id, visibleChromeOrder(chrome).includes(id));
        saveChromePrefs(member, chrome);
        render();
      }));
    body.querySelectorAll<HTMLElement>('[data-chrome-up],[data-chrome-down]').forEach((btn) =>
      btn.addEventListener('click', () => {
        const id = (btn.dataset.chromeUp || btn.dataset.chromeDown) as (typeof CHROME_ACTION_IDS)[number];
        const cur = visibleChromeOrder(chrome).indexOf(id);
        if (cur < 0) return;
        const target = btn.dataset.chromeUp ? cur - 1 : cur + 1;
        if (target < 0 || target >= visibleChromeOrder(chrome).length) return;
        chrome = reorderChromeAction(chrome, id, target);
        saveChromePrefs(member, chrome);
        render();
      }));
    body.querySelectorAll<HTMLElement>('[data-rebind]').forEach((btn) =>
      btn.addEventListener('click', () => {
        pendingBind = btn.dataset.rebind as (typeof PLAYER_SHORTCUT_IDS)[number];
        render();
      }));
  };
  const onKey = (e: KeyboardEvent) => {
    if (!pendingBind) return;
    e.preventDefault();
    e.stopPropagation();
    const id = pendingBind;
    pendingBind = null;
    const keyId = CODE_TO_KEY_ID[e.code] ?? 0;
    if (!keyId) {
      showToast('该按键暂不支持绑定，请选择 Space / 方向键 / F / M / H / 字母键');
      render();
      return;
    }
    shortcuts = rebindPlayerShortcut(shortcuts, id, keyId);
    savePlayerShortcuts(member, shortcuts);
    render();
    showToast(`已重绑「${playerShortcutLabel(id)}」为 ${logicalKeyDisplayName(keyId)}`);
  };
  window.addEventListener('keydown', onKey, true);
  el.querySelector('[data-reset]')?.addEventListener('click', () => {
    chrome = { order: [...CHROME_ACTION_IDS], hidden: [] };
    restoreDefaultShortcuts(member);
    shortcuts = loadPlayerShortcuts(member);
    saveChromePrefs(member, chrome);
    render();
    showToast('已恢复默认控制栏与快捷键');
  });
  el.querySelector('[data-close]')?.addEventListener('click', () => {
    window.removeEventListener('keydown', onKey, true);
    el.remove();
  });
  render();
  document.body.appendChild(el);
}

/** 单集观看状态与成员进度合并内核（对齐上游 episode_watch_state / progress_merge）。 */
function openPlayerAssistantDialog(): void {
  const member = store.state?.activeViewerId || 'viewer-default';
  const watchKey = `misatv.episodeWatchStates.${member}`;
  const mergeKey = `misatv.progressMergeState.${member}`;
  const readWatch = (): EpisodeWatchStateStore => {
    try { return JSON.parse(localStorage.getItem(watchKey) || '') as EpisodeWatchStateStore; }
    catch { return { entries: {}, deleted: {}, generation: 0, clearGeneration: 0 }; }
  };
  const writeWatch = (v: EpisodeWatchStateStore) => {
    localStorage.setItem(watchKey, JSON.stringify(v));
  };
  const readMerge = (): ProgressMergeState => {
    try { return JSON.parse(localStorage.getItem(mergeKey) || '') as ProgressMergeState; }
    catch {
      return {
        grants: {}, entries: {}, deleted: {}, generation: 0, clearGeneration: 0,
        pending: [], maxPending: 200,
      };
    }
  };
  const writeMerge = (v: ProgressMergeState) => {
    localStorage.setItem(mergeKey, JSON.stringify(v));
  };
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = '<div class="dialog" style="max-width:640px"><h2>单集状态与进度合并</h2><div data-body></div><div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div></div>';
  const body = el.querySelector<HTMLElement>('[data-body]')!;
  const render = () => {
    const w = readWatch();
    const m = readMerge();
    const watchRows = Object.values(w.entries).slice(0, 12).map((r) =>
      `<div class="set-mini-hint">${escapeHtml(r.key)} · ${escapeHtml(r.status)} · ${Math.round(r.positionMs / 1000)}s / ${Math.round(r.durationMs / 1000)}s · 代次 ${r.generation}</div>`
    ).join('') || '<div class="set-mini-hint">暂无单集观看状态记录。</div>';
    const grantRows = Object.entries(m.grants).map(([id, g]) =>
      `<div class="set-mini-hint">${escapeHtml(id)} · ${g.authorized ? '已授权' : '已撤销'} · 代次 ${g.epoch} · 引用 ${escapeHtml(g.credentialRef)}</div>`
    ).join('') || '<div class="set-mini-hint">尚未授权任何成员。</div>';
    const progressRows = Object.values(m.entries).slice(0, 10).map((r) =>
      `<div class="set-mini-hint">${escapeHtml(r.key)} · ${Math.round(r.positionMs / 1000)}s · 序号 ${r.sequence} · 代次 ${r.generation}</div>`
    ).join('') || '<div class="set-mini-hint">暂无合并进度条目。</div>';
    body.innerHTML = `<p>按成员隔离。进度按序号推进、允许回拖，不按设备时钟取最大；删除/清空提升代次使旧会话写入失效。</p>
      <div class="panel__title">单集观看状态<small>代次 ${w.generation} · 清空代次 ${w.clearGeneration}</small></div>
      ${watchRows}
      <div class="dialog__actions" style="margin:8px 0">
        <button class="setting-chip" data-w-clear>清空单集状态</button>
        <button class="setting-chip" data-w-status>读取示例状态</button>
        <button class="setting-chip" data-w-apply>写入示例单集状态</button>
      </div>
      <div class="panel__title">成员授权与进度合并<small>代次 ${m.generation} · 待发 ${m.pending.length}</small></div>
      ${grantRows}${progressRows}
      <div class="dialog__actions" style="margin:8px 0">
        <button class="setting-chip" data-p-auth>授权当前成员</button>
        <button class="setting-chip" data-p-revoke>撤销授权</button>
        <button class="setting-chip" data-p-apply>写入示例进度</button>
        <button class="setting-chip" data-p-take>拉取待发事件</button>
        <button class="setting-chip" data-p-clear>清空进度</button>
      </div>
      <div class="panel__title">离线副本身份与守卫</div>
      <div class="set-mini-hint" data-offline-info>缓存 key 转稳定身份：cache|&lt;key&gt; · kMovieEpisodeToken</div>
      <div class="dialog__actions" style="margin:8px 0">
        <button class="setting-chip" data-offline-check>校验守卫与来源刷新</button>
      </div>`;
    body.querySelector('[data-w-clear]')?.addEventListener('click', () => {
      void assistantWatchMark(readWatch(), '', 'clear', Date.now()).then((next) => {
        writeWatch(next); render(); showToast('已清空单集观看状态并提升代次');
      });
    });
    body.querySelector('[data-w-status]')?.addEventListener('click', () => {
      const w2 = readWatch();
      const first = Object.keys(w2.entries)[0] || 'example';
      void assistantWatchStatus(w2, first, true, w2.generation).then((v) =>
        showToast(`状态 ${first} = ${v}`));
    });
    body.querySelector('[data-w-apply]')?.addEventListener('click', () => {
      const w2 = readWatch();
      void assistantWatchApply(w2, `sample|${member}|S-1E1|vunknown`, 30000, 60000,
        'manual', Date.now(), true, w2.generation, false).then((next) => {
        writeWatch(next); render(); showToast('已写入示例单集观看状态');
      });
    });
    body.querySelector('[data-p-auth]')?.addEventListener('click', () => {
      void progressMergeAuthorize(readMerge(), member, `local://${member}`).then((r) => {
        writeMerge(r.state); render(); showToast(`已授权 ${member} · 代次 ${r.epoch}`);
      });
    });
    body.querySelector('[data-p-revoke]')?.addEventListener('click', () => {
      void progressMergeRevoke(readMerge(), member).then((r) => {
        writeMerge(r.state); render(); showToast(`已撤销授权 · 代次 ${r.epoch}`);
      });
    });
    body.querySelector('[data-p-apply]')?.addEventListener('click', () => {
      const m2 = readMerge();
      void progressMergeOpenSession(m2, member, 'normal', Date.now(), false).then((session) =>
        void progressMergeApply(m2, session, `sample|${member}`, 12000, 60000, Date.now()).then((r) => {
          writeMerge(r.state); render();
          showToast(r.accepted ? '已按序号写入示例进度' : '会话未授权或代次过期，写入被拒绝');
        }));
    });
    body.querySelector('[data-p-take]')?.addEventListener('click', () => {
      void progressMergeMaintenance(readMerge(), 'takePending', '', 200).then((r) => {
        writeMerge(r.state); render(); showToast(`已取出 ${r.events.length} 条待发事件（仅含标识与进度）`);
      });
    });
    body.querySelector('[data-p-clear]')?.addEventListener('click', () => {
      void progressMergeMaintenance(readMerge(), 'clear', '', 0).then((r) => {
        writeMerge(r.state); render(); showToast('已清空进度并提升清空代次');
      });
    });
    body.querySelector('[data-offline-check]')?.addEventListener('click', () => {
      void cacheDownloadIdentity(member, 'default', 'a1b2c3d4e5f6').then((id) =>
        void offlinePlaybackCheck(null, {
          resourceRef: id.vodId, memberId: member, subscriptionId: 'default',
          familyRestricted: false, startPositionMs: 0,
        }).then((r) =>
          void offlineSourceRefresh(member, member, 'default', 'default', `${id.sourceKey}|${id.vodId}`)
            .then(([source, vod]) => {
              const node = body.querySelector<HTMLElement>('[data-offline-info]');
              if (node) node.textContent = `身份 ${id.workId} · 单集 ${id.episodeToken} · 打开守卫 ${r.status}（${r.message || '正常'}）· 来源刷新 ${source}|${vod}`;
            }).catch((e) => {
              const node = body.querySelector<HTMLElement>('[data-offline-info]');
              if (node) node.textContent = `缓存身份 ${id.workId} · 来源刷新拒绝：${String(e)}`;
            })));
    });
  };
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  render();
  document.body.appendChild(el);
}

function openPlayDiagnosisDialog(): void {
  const reports = recentDiagnosisReports();
  const rows = reports.length
    ? reports.map((r, idx) => {
        const attempts = r.attempts.map((a) => {
          const failedStages = Object.entries(a.stages)
            .filter(([, v]) => v.state === 'failed')
            .map(([k]) => k)
            .join(', ');
          return `<div class="set-mini-hint">尝试 #${a.index}${a.isRetry ? ' · 重试' : ''}${a.isSwitched ? ' · 换线' : ''} · ${a.outcome} · ${a.failure} · 首帧 ${a.firstFrame === 'observed' ? `${a.firstFrameMs}ms` : '未观测'} · 缓冲 ${a.bufferingCount} 次 / ${a.bufferingTotalMs}ms · 线路 ${a.safeLineRef ?? '—'}${failedStages ? ` · 失败阶段 ${escapeHtml(failedStages)}` : ''}</div>`;
        }).join('');
        return `<div class="setting-item" style="display:block;margin-bottom:10px">
          <span class="setting-item__label">#${idx + 1} · ${r.kind} · ${r.outcome} · ${r.elapsedMs}ms</span>
          <div class="set-mini-hint">建议码：${r.adviceCodes.join(' / ')} · 内核 ${r.kernel} · 启动 ${r.startKind}</div>
          ${attempts}
        </div>`;
      }).join('')
    : '<div class="set-mini-hint">本次运行还没有诊断报告。打开一次视频后即可查看。</div>';
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog"><h2>播放诊断报告</h2>
    <p>仅含固定枚举、相对耗时与匿名哈希引用，不含片名 / 地址 / 路径 / 异常正文。</p>
    ${rows}
    <div class="dialog__actions">
      <button class="btn-ghost" data-copy>复制 JSON</button>
      <button class="btn-ghost" data-export>导出 JSON</button>
      <button class="btn-ghost" data-close>关闭</button>
    </div></div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-copy]')?.addEventListener('click', async () => {
    await navigator.clipboard?.writeText(JSON.stringify(reports, null, 2)).catch(() => {});
    showToast('已复制诊断报告 JSON');
  });
  el.querySelector('[data-export]')?.addEventListener('click', async () => {
    try {
      const path = await exportReport('play-diagnosis.json', JSON.stringify(reports, null, 2));
      showToast(`已导出：${path}`);
    } catch (e) { showToast(`导出失败：${String(e)}`); }
  });
}

/** 蜘蛛调试会话（对齐上游 spider_debug_service.dart）。 */
/** 网页源嗅探（对齐上游 web_sniffer_scripts.dart）：展示注入脚本并解析页面扫描结果。 */
function openWebSnifferDialog(): void {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide"><h2>网页源嗅探</h2>
    <p>注入脚本只观察页面实际读取的请求与 DOM 元素，不复制视频、不额外下载，也不会把 blob: 交给外部播放器。把 scan 脚本的 JSON 输出粘贴到下方即可按清单优先排序候选。</p>
    <div class="dialog__actions" style="margin:10px 0">
      <button class="btn-ghost" data-copy-hook>复制 hook 脚本</button>
      <button class="btn-ghost" data-copy-scan>复制 scan 脚本</button>
    </div>
    <div class="dlg-field"><label>扫描结果 JSON</label><textarea id="ws-raw" class="dialog-input" rows="6" placeholder='{"media":[{"url":"https://.../index.m3u8","mime":"application/vnd.apple.mpegurl","loaded":false}],"frames":[],"failed":false}'></textarea></div>
    <div class="dialog__actions" style="margin-top:10px">
      <button class="btn-primary" data-run>解析候选</button>
      <button class="btn-ghost" data-close>关闭</button>
    </div>
    <div id="ws-result" class="set-mini-hint" style="margin-top:10px;max-height:260px;overflow:auto"></div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });
  const result = el.querySelector<HTMLElement>('#ws-result')!;
  const copy = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      showToast('脚本已复制到剪贴板');
    } catch {
      window.prompt('复制脚本：', text);
    }
  };
  el.querySelector('[data-copy-hook]')?.addEventListener('click', () => {
    void webSnifferScripts().then((s) => copy(s.hook)).catch(() => copy(WEB_SNIFF_HOOK_SCRIPT));
  });
  el.querySelector('[data-copy-scan]')?.addEventListener('click', () => {
    void webSnifferScripts().then((s) => copy(s.scan)).catch(() => copy(WEB_SNIFF_SCAN_SCRIPT));
  });
  el.querySelector('[data-run]')?.addEventListener('click', async () => {
    const raw = el.querySelector<HTMLTextAreaElement>('#ws-raw')?.value.trim() ?? '';
    if (!raw) { result.textContent = '请先粘贴扫描脚本输出的 JSON'; return; }
    let parsed: Awaited<ReturnType<typeof webSnifferParseResult>>;
    try {
      parsed = await webSnifferParseResult(raw);
    } catch {
      parsed = parseWebSniffResult(raw);
    }
    if (!parsed.ok || !parsed.candidates.length) {
      result.textContent = '没有识别到可用的 http(s) 媒体候选';
      return;
    }
    const rankLabel = ['HLS 清单', 'DASH 清单', '已加载媒体', '媒体地址'];
    result.innerHTML = parsed.candidates.map((c, i) => {
      const rank = parsed.media[i]?.rank ?? 3;
      const label = `${c.loaded ? '已加载 · ' : ''}${c.mime || rankLabel[rank] || '媒体'}`;
      return `<div class="sub-list-row" data-ws-url="${escapeHtml(c.url)}">
        <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(c.url)}</span><span class="sub-list-row__sub">${escapeHtml(label)}</span></span>
      </div>`;
    }).join('');
    result.querySelectorAll<HTMLElement>('[data-ws-url]').forEach((row) =>
      row.addEventListener('click', () => { void copy(row.dataset.wsUrl || ''); }));
  });
}

function openSpiderDebugDialog(): void {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog"><h2>蜘蛛调试</h2>
    <p>对接口跑一次原始请求，查看耗时、请求列表与返回内容（会话 15 分钟有效，不落盘）。</p>
    <div class="dlg-field"><label>调试类型</label><select id="sd-method" class="dialog-input">
      <option value="home">home</option><option value="search">search</option>
      <option value="detail">detail</option><option value="play">play</option>
    </select></div>
    <div class="dlg-field"><label>接口地址</label><input id="sd-url" class="dialog-input" placeholder="https://example.com/api/..." /></div>
    <div class="dialog__actions" style="margin-top:10px">
      <button class="btn-primary" data-run>开始调试</button>
      <button class="btn-ghost" data-cancel disabled>取消</button>
      <button class="btn-ghost" data-close>关闭</button>
    </div>
    <div id="sd-status" class="set-mini-hint" style="margin-top:10px">等待开始…</div>
    <pre id="sd-result" class="set-mini-hint" style="max-height:240px;overflow:auto;white-space:pre-wrap;word-break:break-all"></pre>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const status = el.querySelector<HTMLElement>('#sd-status')!;
  const result = el.querySelector<HTMLElement>('#sd-result')!;
  const runBtn = el.querySelector<HTMLButtonElement>('[data-run]')!;
  const cancelBtn = el.querySelector<HTMLButtonElement>('[data-cancel]')!;
  let sessionId = '';
  let pollTimer = 0;
  const stopPolling = () => {
    window.clearInterval(pollTimer);
    runBtn.disabled = false;
    cancelBtn.disabled = true;
  };
  cancelBtn.addEventListener('click', async () => {
    if (!sessionId) return;
    await spiderDebugCancel(sessionId).catch(() => false);
    stopPolling();
    status.textContent = '已取消';
  });
  runBtn.addEventListener('click', async () => {
    const url = el.querySelector<HTMLInputElement>('#sd-url')!.value.trim();
    const method = el.querySelector<HTMLSelectElement>('#sd-method')!.value;
    if (!url) { status.textContent = '请先填写接口地址'; return; }
    stopPolling();
    runBtn.disabled = true;
    cancelBtn.disabled = false;
    try {
      const start = await spiderDebugStart(method, url, 15000);
      sessionId = start.session;
      status.textContent = `会话 ${start.session} · ${start.state}`;
      result.textContent = '';
      pollTimer = window.setInterval(async () => {
        const snap = await spiderDebugSnapshot(sessionId).catch(() => null);
        if (!snap) { stopPolling(); status.textContent = '会话已失效'; return; }
        status.textContent = `状态 ${snap.state} · 耗时 ${snap.elapsedMs}ms · 请求 ${snap.requests.length} 条`;
        result.textContent = `${snap.requests.length ? `请求：\n${snap.requests.join('\n')}\n\n` : ''}${snap.result.slice(0, 4000)}`;
        if (!['loading', 'running'].includes(snap.state)) {
          stopPolling();
          // 对齐上游 spider_failure.dart：原始堆栈旁给出归因与下一步动作。
          if (/fail|error|timeout|异常|失败/i.test(snap.state)) {
            const failure = await spiderFailureClassify(snap.result || snap.state).catch(() => null);
            const described = describeAppError(snap.result || snap.state);
            if (failure && failure.kind !== 'unknown') {
              result.textContent = `归因：${failure.title}（${failure.hint}）\n\n${result.textContent}`;
            } else if (described.kind !== 'unknown') {
              result.textContent = `归因：${described.message}\n\n${result.textContent}`;
            }
          }
        }
      }, 300);
      window.setTimeout(() => {
        if (!cancelBtn.disabled) {
          void spiderDebugCancel(sessionId).catch(() => {});
          stopPolling();
          status.textContent = '调试超时（20s）';
        }
      }, 20000);
    } catch (e) {
      stopPolling();
      const failure = await spiderFailureClassify(String(e)).catch(() => null);
      const described = describeAppError(e);
      status.textContent = `启动失败：${failure && failure.kind !== 'unknown' ? failure.message : described.message}`;
    }
  });
}

/** 旧版 Kniephos 数据目录迁移（对齐上游 support_dir_migration_io.dart）。 */
function openLegacyMigrationDialog(): void {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog"><h2>旧数据目录迁移</h2>
    <p>检查旧版 <code>%APPDATA%\\com.kniephos\\Kniephos</code> 与 WebView2 会话，一次性搬迁订阅、登录态与缓存；新目录已有数据时不会覆盖。</p>
    <div id="lm-status" class="set-mini-hint">检查中…</div>
    <div class="dialog__actions" style="margin-top:10px"><button class="btn-ghost" data-close>关闭</button></div></div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const status = el.querySelector<HTMLElement>('#lm-status')!;
  void migrateLegacySupportDir().then((r) => {
    status.innerHTML = r.migrated || r.webviewMigrated
      ? `迁移完成 · 方式 ${escapeHtml(r.mode)} · WebView2 ${r.webviewMigrated ? '已搬迁' : '无需搬迁'}`
      : `无需迁移（${escapeHtml(r.reason)}）`;
  }).catch((e) => { status.textContent = `迁移失败：${String(e)}`; });
}

/** 当前成员备份导出（对齐上游 member_backup.dart，只含当前成员数据）。 */
function exportMemberBackup(): void {
  const s = store.state;
  if (!s) return;
  const member = s.activeViewerId || 'viewer-default';
  const doc = {
    format: 'misatv-member-backup',
    version: 1,
    exportedAt: new Date().toISOString(),
    memberId: member,
    history: (s.history ?? []).filter((h) => (h.memberId || 'viewer-default') === member),
    favorites: (s.favorites ?? []).filter((f) => (f.memberId || 'viewer-default') === member),
    followWatched: s.followWatched ?? {},
    followGroups: s.followGroups ?? {},
    followReminders: s.followReminders ?? {},
    followStatus: s.followStatus ?? {},
    skipSegments: s.skipSegments ?? {},
    bookmarks: s.bookmarks ?? [],
  };
  void exportReport('member-backup.json', JSON.stringify(doc, null, 2))
    .then((path) => showToast(`当前成员备份已导出：${path}`))
    .catch((e) => showToast(`导出失败：${String(e)}`));
}

/** 当前成员备份导入：合并历史/收藏/追剧标记，不覆盖其他成员。 */
function importMemberBackup(): void {
  const input = document.createElement('input');
  input.type = 'file'; input.accept = '.json,application/json';
  input.onchange = async () => {
    const file = input.files?.[0];
    if (!file) return;
    try {
      const json = JSON.parse(await readPickedText(file)) as Record<string, unknown>;
      if (json.format !== 'misatv-member-backup') { showToast('不是有效的成员备份文件'); return; }
      const s = store.state;
      if (!s) return;
      const member = s.activeViewerId || 'viewer-default';
      const history = (Array.isArray(json.history) ? json.history : []) as AppState['history'];
      const favorites = (Array.isArray(json.favorites) ? json.favorites : []) as AppState['favorites'];
      const bookmarks = (Array.isArray(json.bookmarks) ? json.bookmarks : []) as NonNullable<AppState['bookmarks']>;
      const mergeById = <T extends { id: string }>(base: T[], incoming: T[]) => {
        const map = new Map(base.map((x) => [x.id, x]));
        for (const x of incoming) if (x?.id) map.set(x.id, x);
        return [...map.values()];
      };
      const rec = (k: string) => (json[k] && typeof json[k] === 'object' ? json[k] : {});
      await store.patch({
        history: mergeById(s.history ?? [], history.map((h) => ({ ...h, memberId: member }))),
        favorites: mergeById(s.favorites ?? [], favorites.map((f) => ({ ...f, memberId: member }))),
        bookmarks: mergeById(s.bookmarks ?? [], bookmarks),
        followWatched: { ...(s.followWatched ?? {}), ...(rec('followWatched') as Record<string, boolean>) },
        followGroups: { ...(s.followGroups ?? {}), ...(rec('followGroups') as Record<string, string>) },
        followReminders: { ...(s.followReminders ?? {}), ...(rec('followReminders') as Record<string, boolean>) },
        followStatus: { ...(s.followStatus ?? {}), ...(rec('followStatus') as Record<string, string>) },
        skipSegments: { ...(s.skipSegments ?? {}), ...(rec('skipSegments') as AppState['skipSegments']) },
      });
      showToast(`成员备份已导入：历史 ${history.length} · 收藏 ${favorites.length}`);
      void renderTab();
    } catch (e) {
      showToast(`导入失败：${String(e)}`);
    }
  };
  input.click();
}

function kazumiRules(): unknown[] {
  try {
    const raw = localStorage.getItem(KAZUMI_KEY);
    const arr = raw ? JSON.parse(raw) : [];
    return Array.isArray(arr) ? arr : [];
  } catch {
    return [];
  }
}

function openKazumiManualImport(): void {
  renderTextImportDialog(
    '导入 Kazumi 规则',
    '粘贴 Kazumi 规则 JSON 数组（或含 rules 数组的对象），保存在本机供规则管理使用。',
    '[{"name":"规则名","url":"https://…"}]',
    async (text) => {
      const parsed = JSON.parse(text) as unknown;
      const rules = Array.isArray(parsed)
        ? parsed
        : (parsed && typeof parsed === 'object' && Array.isArray((parsed as { rules?: unknown }).rules))
          ? (parsed as { rules: unknown[] }).rules
          : [];
      if (!rules.length) throw new Error('没有解析到规则');
      localStorage.setItem(KAZUMI_KEY, JSON.stringify(rules));
      return rules.length;
    },
    (count) => { showToast(`已导入 ${count} 条 Kazumi 规则`); void renderTab(); },
  );
}

/** 对齐上游 `_KazumiRulePickerDialog`：拉官方索引 → 复选多选 → 仅下载勾选并覆盖更新。 */
/** 对齐上游 _MergeExportDialog + _exportMerged：勾选档案后按 key 去重合并导出 TVBox 订阅 JSON。 */
function openMergeExportDialog(): void {
  void (async () => {
    let profiles: ConfigProfile[];
    try {
      profiles = await configProfilesList();
    } catch (e) {
      showToast(`读取订阅档案失败：${String(e)}`);
      return;
    }
    if (!profiles.length) {
      showToast('还没有可导出的订阅档案，请先导入订阅配置');
      return;
    }
    const selectable = profiles.filter(profileHasContent).length;
    let selected = defaultMergeSelection(profiles);
    const el = document.createElement('div');
    el.className = 'overlay';
    document.body.appendChild(el);
    const close = () => el.remove();
    const draw = () => {
      const ids = mergeExportIds(profiles, selected);
      el.innerHTML = `
        <div class="dialog">
          <h2>合并导出配置</h2>
          <p>把勾选档案的源合并去重成一份 TVBox 订阅 JSON；不同档案的 jar / flags / 直播线路会一并带上。</p>
          <div class="choice-list">
            ${profiles.map((p) => `<label class="choice-item${profileHasContent(p) ? '' : ' is-static'}">
              <input type="checkbox" data-profile="${escapeHtml(p.id)}" ${selected.has(p.id) ? 'checked' : ''} ${profileHasContent(p) ? '' : 'disabled'} />
              <span>${escapeHtml(p.name)}</span>
              <small>${escapeHtml(mergeProfileSubtitle(p))}</small>
            </label>`).join('')}
          </div>
          <div class="dialog__actions">
            ${selectable ? `<button class="btn-ghost" data-toggle-all>${mergeToggleAllLabel(selected.size, selectable)}</button>` : ''}
            <button class="btn-ghost" data-close>取消</button>
            <button class="btn-primary" data-export ${ids.length ? '' : 'disabled'}>导出${ids.length ? `（${ids.length}）` : ''}</button>
          </div>
        </div>`;
      el.querySelector('.choice-list')?.setAttribute('style', 'max-height: 46vh; overflow-y: auto;');
      el.querySelector('[data-close]')?.addEventListener('click', close);
      el.querySelector('[data-toggle-all]')?.addEventListener('click', () => {
        selected = toggleAllMergeSelection(selected, profiles);
        draw();
      });
      el.querySelectorAll<HTMLInputElement>('input[data-profile]').forEach((input) => {
        input.addEventListener('change', () => {
          selected = toggleMergeSelection(selected, input.dataset.profile ?? '', input.checked);
          draw();
        });
      });
      el.querySelector<HTMLButtonElement>('[data-export]')?.addEventListener('click', () => {
        const picked = mergeExportIds(profiles, selected);
        if (!picked.length) return;
        close();
        void (async () => {
          try {
            const path = await configProfileExportToFile(picked);
            showToast(`合并配置已保存到 ${path}`);
          } catch (e) {
            showToast(`合并导出失败：${String(e)}`);
          }
        })();
      });
    };
    draw();
  })();
}

function openKazumiImportDialog(): void {
  showToast('正在获取 Kazumi 规则仓库…');
  void kazumiFetchIndex().then((raw) => {
    const items = sortKazumiIndex(raw);
    if (!items.length) {
      openKazumiManualImport();
      return;
    }
    const installed = new Set(kazumiRules().map((r) => kazumiRuleName(r as Record<string, unknown>)));
    let selected = new Set<string>();
    const el = document.createElement('div');
    el.className = 'overlay';
    document.body.appendChild(el);
    const close = () => el.remove();
    const draw = () => {
      el.innerHTML = `
        <div class="dialog dialog--wide">
          <h2>导入 Kazumi 规则</h2>
          <p>选择要导入的动漫源规则（共 ${items.length} 条，已安装的会覆盖更新）：</p>
          <div class="choice-list">
            ${items.map((r) => `<label class="choice-item is-static">
              <input type="checkbox" data-kazumi="${escapeHtml(r.name)}" ${selected.has(r.name) ? 'checked' : ''} />
              <span>${escapeHtml(r.name)}</span>
              <small>v${escapeHtml(String(r.version ?? '?'))}${installed.has(r.name) ? ' · 已安装' : ''}</small>
            </label>`).join('')}
          </div>
          <div class="dialog__actions">
            <button class="btn-ghost" data-toggle-all>${kazumiToggleAllLabel(selected.size, items.length)}</button>
            <button class="btn-ghost" data-manual>手动粘贴</button>
            <button class="btn-ghost" data-close>取消</button>
            <button class="btn-primary" data-import ${selected.size ? '' : 'disabled'}>导入${selected.size ? `（${selected.size}）` : ''}</button>
          </div>
        </div>`;
      el.querySelector('.choice-list')?.setAttribute('style', 'max-height: 46vh; overflow-y: auto;');
      el.querySelector('[data-close]')?.addEventListener('click', close);
      el.querySelector('[data-manual]')?.addEventListener('click', () => { close(); openKazumiManualImport(); });
      el.querySelector('[data-toggle-all]')?.addEventListener('click', () => {
        selected = selected.size === items.length
          ? new Set()
          : new Set(items.map((i) => i.name));
        draw();
      });
      el.querySelectorAll<HTMLInputElement>('input[data-kazumi]').forEach((input) => {
        input.addEventListener('change', () => {
          selected = toggleKazumiSelection(selected, input.dataset.kazumi ?? '', input.checked);
          draw();
        });
      });
      el.querySelector<HTMLButtonElement>('[data-import]')?.addEventListener('click', () => {
        if (!selected.size) return;
        close();
        void (async () => {
          showToast(`正在下载 ${selected.size} 条规则…`);
          const names = [...selected];
          const results = await Promise.allSettled(names.map((n) => kazumiFetchRule(n)));
          const fetched: Record<string, unknown>[] = [];
          let failed = 0;
          for (const r of results) {
            if (r.status === 'fulfilled') fetched.push(r.value);
            else failed++;
          }
          if (!fetched.length) {
            showToast('规则下载失败，请检查网络后重试');
            return;
          }
          const merged = await kazumiMergeRules(kazumiRules() as Record<string, unknown>[], fetched);
          localStorage.setItem(KAZUMI_KEY, JSON.stringify(merged));
          showToast(
            `已导入 ${fetched.length} 条 Kazumi 规则${failed > 0 ? `（${failed} 条下载失败）` : ''}；到搜索页即可检索`,
          );
          void renderTab();
        })();
      });
    };
    draw();
  }).catch(() => {
    showToast('获取 Kazumi 规则仓库失败，可手动粘贴 JSON 导入');
    openKazumiManualImport();
  });
}

function openSiteDetailDialog(key: string): void {
  const site = (store.state?.siteConfigs ?? []).find((s) => s.key === key);
  if (!site) { showToast('站点不存在'); return; }
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>${escapeHtml(site.name)}</h2>
      <div class="setting-item"><span class="setting-item__label">Key</span><span class="setting-item__value">${escapeHtml(site.key)}</span></div>
      <div class="setting-item"><span class="setting-item__label">接口</span><span class="setting-item__value">${escapeHtml(site.api)}</span></div>
      <div class="setting-item"><span class="setting-item__label">状态</span><span class="setting-item__value">${site.enabled === false ? '已停用' : '已启用'}</span></div>
      <div class="setting-item"><span class="setting-item__label">搜索</span><span class="setting-item__value">${site.searchable ? '支持' : '不支持'}</span></div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
}

function openSiteMultiDialog(): void {
  const sites = [...(store.state?.siteConfigs ?? [])];
  if (!sites.length) { showToast('还没有站点，请先导入订阅'); return; }
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `
    <div class="dialog">
      <h2>站点多选</h2>
      <p>批量启用 / 停用站点，保存后生效。</p>
      <div class="choice-list">
        ${sites.map((s) => `<label class="choice-item is-static"><input type="checkbox" data-key="${escapeHtml(s.key)}" ${s.enabled === false ? '' : 'checked'} /> ${escapeHtml(s.name)}</label>`).join('')}
      </div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-select-all>全选当前</button>
        <button class="btn-ghost" data-select-none>清空选择</button>
        <button class="btn-ghost" data-move-site>移动站点 / 目标订阅</button>
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-save>保存</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const checkedKeys = () => new Set(
    [...el.querySelectorAll<HTMLInputElement>('input[data-key]:checked')].map((i) => i.dataset.key ?? ''),
  );
  el.querySelector('[data-select-all]')?.addEventListener('click', () =>
    el.querySelectorAll<HTMLInputElement>('input[data-key]').forEach((i) => { i.checked = true; }));
  el.querySelector('[data-select-none]')?.addEventListener('click', () =>
    el.querySelectorAll<HTMLInputElement>('input[data-key]').forEach((i) => { i.checked = false; }));
  el.querySelector('[data-move-site]')?.addEventListener('click', () => {
    const picked = checkedKeys();
    const moving = sites.filter((s) => picked.has(s.key));
    if (!moving.length) { showToast('请先勾选要移动的站点'); return; }
    renderPromptDialog('移动站点 / 目标订阅', '输入目标订阅名称，把勾选的站点配置导出为 JSON 复制，再从当前配置移除；到目标订阅导入即可。', '', '目标订阅名称', (target) => {
      const payload = JSON.stringify({ target, sites: moving }, null, 2);
      void navigator.clipboard.writeText(payload).catch(() => {});
      void store.patch({ siteConfigs: sites.filter((s) => !picked.has(s.key)) }).then(() => {
        el.remove();
        void renderTab();
        showToast(`已导出 ${moving.length} 个站点配置到「${target || '目标订阅'}」，请到目标订阅粘贴导入`);
      });
    });
  });
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-save]')?.addEventListener('click', () => {
    const checked = checkedKeys();
    const next = sites.map((s) => ({ ...s, enabled: checked.has(s.key) }));
    void store.patch({ siteConfigs: next }).then(() => { el.remove(); void renderTab(); });
    showToast(`已保存：${checked.size} 个站点启用`);
  });
}

/**
 * 新用户默认选中第一个启用站点：对齐上游 activeSite 单站点模式。
 * 默认聚合全部站点会并发初始化上百个加固壳，把应用拖到 ANR / 反复重启，
 * 表现为“一直转圈、点不动”。只有用户主动在站点选择器选“全部站点”时才聚合。
 */
function ensureDefaultSite() {
  if (activeSiteKey || siteChoiceMade()) return;
  const first = (store.state?.siteConfigs ?? []).find((s) => s.enabled !== false);
  if (!first) return;
  activeSiteKey = first.key;
  try {
    localStorage.setItem('misatv.activeSiteKey', first.key);
    localStorage.setItem('misatv.siteChoiceMade', '1');
  } catch {
    // 忽略
  }
}

/** 首页统一的事件绑定，缓存渲染与实时渲染共用。 */
/** 打开历史/收藏条目（追片页与首页续播架共用，续播定位口径一致）。 */
function openLibraryEntry(id: string, title: string, fromHistory: boolean) {
  const all = [...memberHistory(store.state), ...memberFavorites(store.state)];
  const found = all.find((h) => h.id === id);
  // 历史续播（对齐上游 resolveHistoryResume）：仅历史条目带续播元数据，
  // 详情就绪后按精确集身份安全定位；冲突/缺集/歧义由纯规则拒绝，不猜集。
  pendingHistoryResume = null;
  if (fromHistory && found && 'progress' in found) {
    const h = found as typeof found & {
      flag?: string; episodeName?: string; rawUrl?: string; url?: string;
      positionMs?: number; progress?: number; durationMs?: number;
    };
    pendingHistoryResume = {
      id,
      flag: h.flag,
      episodeName: h.episodeName,
      rawUrl: h.rawUrl || h.url,
      resumeSec: h.positionMs ? h.positionMs / 1000 : (h.progress ?? 0),
      durationMs: h.durationMs,
      progress: h.progress,
      updatedAt: h.updatedAt,
    };
  }
  const hFound = found as (typeof found & {
    sourceName?: string; sourceKey?: string; vodId?: string;
  });
  openDetail(id, title, found ? {
    id: hFound.vodId || id,
    name: title,
    cover: found.cover,
    source: hFound.sourceName || hFound.sourceKey || undefined,
    sourceKeyFallback: hFound.sourceKey,
  } as Vod & { sourceKeyFallback?: string } : null);
}

function homeHandlers(host: HTMLElement, list?: VodList) {
  return {
    onResume: (key: string) => {
      const h = memberHistory(store.state).find((x) => x.id === key);
      openLibraryEntry(key, h?.title ?? '', true);
    },
    onHomeSearch: () => { currentTab = 'search'; void renderTab(); },
    onPage: (delta: number) => {
      const cur = list?.page ?? 1;
      const target = cur + delta;
      if (target < 1 || (list?.pageCount && target > list.pageCount)) return;
      const gen = ++homeGeneration;
      paintHome(host, { list: [], categories: list?.categories ?? [], page: target, pageCount: list?.pageCount ?? 1 }, true, currentSiteDisplayName());
      void fetchHome(activeSiteKey, activeCategoryId, target)
        .then((next) => {
          if (currentTab !== 'home' || gen !== homeGeneration) return;
          homeAllList = next;
          paintHome(host, next, false, currentSiteDisplayName());
        })
        .catch(() => { if (currentTab === 'home' && gen === homeGeneration) void renderTab(); });
    },
    onRetry: () => void renderTab(),
    onFolderBack: () => void renderTab(),
    openDetail: (id: string, title: string) => {
      const vod = listCache.find((v) => v.id === id) ?? { id, name: title };
      openDetail(id, title, vod);
    },
    openImport: () => renderImportDialog(() => { homeCategoryCache.clear(); void renderTab(); }),
    // 对齐上游 home_page.dart「推送播放」：粘贴 HTTP(S) 直链立即播放
    onPushPlay: () => pushPlayDialog({ onOpenUrl: (url, title) => openPlayer(title, url), onOpenPush: (url, title, headers) => void enterPlayer(title, url, true, headers) }),
    onSiteManager: () =>
      renderSiteManager(
        activeSiteKey,
        (siteKey) => {
          // 对齐上游 activeSite 切换：代次 +1 让旧请求失效，立即显示加载态。
          const gen = ++homeGeneration;
          selectSite(siteKey);
          activeCategoryId = null;
          homeAllList = null;
          paintHome(
            host,
            { list: [], categories: [], page: 1, pageCount: 1 },
            true,
            currentSiteDisplayName(),
          );
          void fetchHome(siteKey, null, 1)
            .then((next) => {
              if (currentTab !== 'home' || gen !== homeGeneration) return;
              homeAllList = next;
              activeCategoryId = null;
              paintHome(host, next, false, currentSiteDisplayName());
            })
            .catch(() => {
              if (currentTab !== 'home' || gen !== homeGeneration) return;
              paintHome(
                host,
                { list: [], categories: [], page: 1, pageCount: 1 },
                false,
                currentSiteDisplayName(),
              );
            });
        },
        () => renderImportDialog(() => { homeCategoryCache.clear(); void renderTab(); }),
      ),
    onCategory: (typeId: string) => {
      // 对齐上游 _loadCategory：切分类即对当前站点重新发 category 请求。
      // 代次 +1 让在途请求失效，避免旧结果覆盖新分类（这正是之前“点了没反应”的根因）。
      const gen = ++homeGeneration;
      activeCategoryId = typeId || null;

      // 先用本地数据即时显示对应分类，做到“点下去立刻有反馈”。
      const cat = homeAllList?.categories.find((c) => c.id === activeCategoryId);
      const local = homeAllList?.list.length ? filteredHome(homeAllList, activeCategoryId, cat) : null;
      paintHome(
        host,
        local ?? { list: [], categories: homeAllList?.categories ?? [], page: 1, pageCount: 1 },
        !local?.list.length,
        currentSiteDisplayName(),
      );

      // 只对当前站点发 category 请求（单站点，快）；聚合视图不做分类联网。
      if (!activeSiteKey) return;
      void fetchHome(activeSiteKey, typeId || null, 1)
        .then((next) => {
          if (currentTab !== 'home' || gen !== homeGeneration) return;
          homeAllList = next;
          paintHome(host, next, false, currentSiteDisplayName());
        })
        .catch(() => {
          // 联网失败时保留本地过滤结果
        });
    },
    onQuoteSearch: (keyword: string) => requestSearch(keyword),
    onFilter: () => showToast('当前分类暂无可用筛选项'),
  };
}

/** 沉浸式模式：把常规页内容套进上游 ImmersiveShell 的大屏外壳。 */
/** 打开一个二级独立页（记录来源 Tab，返回时回到原页）。 */
/** 追剧中心二级页：渲染 + 全部交互（对齐上游 1.7.0 follow center）。 */
/** 收藏更新检查进行中（追剧中心按钮显示进度，对齐上游 favoriteChecking）。 */
let favoriteChecking = false;

/** 自动归档（对齐上游 autoArchiveEnded）：已标记完结且全看完的作品，持久化 status=completed。 */
function autoArchiveFollows(): void {
  const cur = store.state?.followStatus ?? {};
  const patch: Record<string, string> = {};
  for (const w of buildFollowWorks(store.state)) {
    if (shouldAutoArchive(w.continue, w.ended, true) && cur[w.id] !== 'completed') {
      patch[w.id] = 'completed';
    }
  }
  if (Object.keys(patch).length) void store.patch({ followStatus: { ...cur, ...patch } });
}

function renderFollowPage(host: HTMLElement, state: Extract<SecondaryState, { kind: 'follow' }>) {
  host.innerHTML = renderFollow(store.state, state.view, favoriteChecking, followCalWeek, statsYear);
  bindFollow(host, {
    onView: (view) => { state.view = view; renderFollowPage(host, state); },
    onPlay: (id, title, extra) => {
      // 对齐上游：播放前清「有更新」标记（异步、不阻塞导航）。
      void markFavoriteSeen(id).catch(() => {});
      const fav = memberFavorites(store.state).find((f) => f.id === id);
      const vod: Vod | null = fav
        ? { id: (fav.vodId || fav.id), name: fav.title, cover: fav.cover, source: fav.sourceKey || undefined } as Vod
        : null;
      openDetail(fav?.vodId || id, fav?.title || title, vod);
      // 续播目标：待详情异步补齐选集后，定位到目标集并从保存位置起播（对齐上游 continueTarget.canOpen）。
      if (extra && extra.episodeIndex >= 0) {
        pendingResumeAt = Math.max(0, extra.startSec || 0);
        pendingFollowEpisode = {
          key: extra.episodeKey,
          index: extra.episodeIndex,
          name: extra.episodeName,
          number: extra.episodeNumber,
        };
      } else {
        pendingResumeAt = 0;
        pendingFollowEpisode = null;
      }
    },
    // 对齐上游：进详情前先清「有更新」标记（异步落盘，不阻塞导航）。
    onOpenFavorite: (id, title) => {
      // 异步落盘并刷新状态，不阻塞进详情（对齐上游 unawaited(markFavoriteSeen)）。
      void markFavoriteSeen(id).then(() => store.init()).catch(() => {});
      // 用收藏项的真实片名 + sourceKey 构造 Vod，进详情后能按站点补选集
      // （对齐上游 favorites_page 用 VodItem(sourceKey: item.sourceKey) 打开详情）。
      const fav = memberFavorites(store.state).find((f) => f.id === id);
      const vod: Vod | null = fav
        ? { id: (fav.vodId || fav.id), name: fav.title, cover: fav.cover, source: fav.sourceKey || undefined } as Vod
        : null;
      openDetail(fav?.vodId || id, fav?.title || title, vod);
    },
    onCheckUpdates: () => {
      if (favoriteChecking) return;
      favoriteChecking = true;
      renderFollowPage(host, state);
      void checkFavoriteUpdates(true).then((found) => {
        favoriteChecking = false;
        return store.init().then(() => {
          autoArchiveFollows();
          renderFollowPage(host, state);
          showToast(found > 0 ? `发现 ${found} 部收藏有更新` : '已是最新，没有发现更新');
        });
      }).catch(() => {
        favoriteChecking = false;
        renderFollowPage(host, state);
        showToast('检查更新失败，请稍后重试');
      });
    },
    onReminderSettings: () => openReminderSettingsDialog(() => renderFollowPage(host, state)),
    onFamilyAllowances: () => {
      openFamilyAllowancesDialog(host, state);
      showToast('家长许可已打开');
    },
    onSetStatus: (workId, status) => {
      const cur = store.state?.followStatus ?? {};
      void store.patch({ followStatus: { ...cur, [workId]: status } })
        .then(() => renderFollowPage(host, state));
    },
    onToggleEnded: (workId) => {
      const cur = store.state?.followStatus ?? {};
      const key = `${workId}:ended`;
      void store.patch({ followStatus: { ...cur, [key]: cur[key] === '1' ? '0' : '1' } })
        .then(() => renderFollowPage(host, state));
    },
    onCalWeek: (delta) => {
      // -1/1 相对当前周移动；0 回到本周。
      followCalWeek = delta === 0 ? 0 : followCalWeek + delta;
      renderFollowPage(host, state);
    },
    onStatsYear: (year) => { statsYear = year; renderFollowPage(host, state); },
    onEditFavorite: (id, title, note) => {
      void updateFavorite(id, title, note).then(() => store.init()).then(() => {
        renderFollowPage(host, state);
        showToast('收藏已更新');
      }).catch(() => showToast('保存失败'));
    },
    onToggleWatched: (workId, epId) => {
      const cur = store.state?.followWatched ?? {};
      void store.patch({ followWatched: { ...cur, [`${workId}|${epId}`]: !(cur[`${workId}|${epId}`] ?? false) } })
        .then(() => renderFollowPage(host, state));
    },
    onToggleReminder: (workId) => {
      const cur = store.state?.followReminders ?? {};
      const next = !(cur[workId] ?? false);
      if (next && store.state?.settings?.followReminderEnabled !== false) {
        void requestNotificationPermission(); // 打开提醒时申请系统通知权限（对齐上游 permission 提示）
      }
      void store.patch({ followReminders: { ...cur, [workId]: next } })
        .then(() => renderFollowPage(host, state));
    },
    onSetGroup: (workId, group) => {
      const check = validateFollowGroupName(group, []);
      if (!check.ok) { showToast(check.reason); return; }
      const cur = store.state?.followGroups ?? {};
      void store.patch({ followGroups: { ...cur, [workId]: check.name } })
        .then(() => renderFollowPage(host, state));
    },
    onSearchWorks: () => { currentTab = 'search'; void renderTab(); },
    onOpenWatchlist: () => { currentTab = 'library'; void renderTab(); },
    onSelectAll: () => {
      const ids = buildFollowWorks(store.state).map((w) => w.id);
      followSelectedWorks = ids;
      showToast(`已全选当前 ${ids.length} 部作品；点「新建分组」即可批量归类`);
    },
    onNewGroup: () => {
      renderPromptDialog('新建分组', '例如：周末追；创建后把所选作品移入该分组', '', '分组名称', (raw) => {
        const check = validateFollowGroupName(raw, []);
        if (!check.ok) { showToast(check.reason); return; }
        const targets = followSelectedWorks.length ? followSelectedWorks : buildFollowWorks(store.state).map((w) => w.id);
        if (!targets.length) { showToast('还没有可归类的作品'); return; }
        const cur = store.state?.followGroups ?? {};
        const next = { ...cur };
        for (const id of targets) next[id] = check.name;
        followSelectedWorks = [];
        void store.patch({ followGroups: next }).then(() => {
          showToast(`已新建分组「${check.name}」，移入 ${targets.length} 部`);
          renderFollowPage(host, state);
        });
      });
    },
    onRenameGroup: (group) => {
      renderPromptDialog('重命名', '修改分组名称，组内作品保持不变', group, '新分组名称', (raw) => {
        const check = validateFollowGroupName(raw, []);
        if (!check.ok) { showToast(check.reason); return; }
        const cur = store.state?.followGroups ?? {};
        const next: Record<string, string> = {};
        let n = 0;
        for (const [id, g] of Object.entries(cur)) {
          if (g === group) { next[id] = check.name; n++; } else next[id] = g;
        }
        void store.patch({ followGroups: next }).then(() => {
          showToast(`已重命名分组：${n} 部作品`);
          renderFollowPage(host, state);
        });
      });
    },
    onMoveGroup: (group) => {
      renderPromptDialog('移动到…', '把本组作品移入目标分组（只移出自定义分组，追剧状态不变）', '', '目标分组名称', (raw) => {
        const check = validateFollowGroupName(raw, []);
        if (!check.ok) { showToast(check.reason); return; }
        const cur = store.state?.followGroups ?? {};
        const next = { ...cur };
        let n = 0;
        for (const [id, g] of Object.entries(cur)) {
          if (g === group) { next[id] = check.name; n++; }
        }
        void store.patch({ followGroups: next }).then(() => {
          showToast(`已移动 ${n} 部作品到「${check.name}」`);
          renderFollowPage(host, state);
        });
      });
    },
    onMarkAllWatched: (workId, watched) => {
      const cur = store.state?.followWatched ?? {};
      const next = { ...cur };
      const works = buildFollowWorks(store.state).find((w) => w.id === workId);
      for (const ep of works?.episodes ?? []) {
        next[`${workId}|${ep.id}`] = watched;
        next[ep.id] = watched;
      }
      void store.patch({ followWatched: next }).then(() => {
        showToast(watched ? '标为已看' : '标为未看');
        renderFollowPage(host, state);
      });
    },
    onSwitchMember: (id) => {
      void store.patch({ activeViewerId: id }).then(() => {
        showToast('已切换成员，历史与收藏按成员隔离');
        renderFollowPage(host, state);
      });
    },
    onAddMember: () => openMemberDialog(host, state, null),
    onEditMember: (id) => {
      const m = (store.state?.viewerProfiles ?? []).find((p) => p.id === id);
      if (m) openMemberDialog(host, state, m);
    },
    onToggleBlockSource: (key) => {
      const q = store.state?.sourceQuality ?? { preferQuality: 'auto', strictQualityFilter: false, blockedSources: [], blockedLines: [] };
      const set = new Set(q.blockedSources ?? []);
      if (set.has(key)) set.delete(key); else set.add(key);
      void store.patch({ sourceQuality: { ...q, blockedSources: [...set] } }).then(() => renderFollowPage(host, state));
    },
    onToggleBlockLine: (key) => {
      const q = store.state?.sourceQuality ?? { preferQuality: 'auto', strictQualityFilter: false, blockedSources: [], blockedLines: [] };
      const set = new Set(q.blockedLines ?? []);
      if (set.has(key)) set.delete(key); else set.add(key);
      void store.patch({ sourceQuality: { ...q, blockedLines: [...set] } }).then(() => renderFollowPage(host, state));
    },
    onSetQuality: (v) => {
      const q = store.state?.sourceQuality ?? { preferQuality: 'auto', strictQualityFilter: false, blockedSources: [], blockedLines: [] };
      void store.patch({
        sourceQuality: { ...q, preferQuality: v },
        settings: { ...(store.state?.settings ?? {} as AppSettings), preferQuality: v },
      }).then(() => renderFollowPage(host, state));
    },
    onDeleteBookmark: (id) => {
      const list = (store.state?.bookmarks ?? []).filter((b) => b.id !== id);
      void store.patch({ bookmarks: list }).then(() => renderFollowPage(host, state));
    },
    onJumpBookmark: (b) => {
      // 书签跳转：用 workKey 里的 url 无法还原，提示从作品详情按分集名定位。
      showToast(`请到「${b.title}」详情播放 ${b.episodeName}（${Math.floor(b.positionMs / 1000)}s）`);
    },
    onRunDiagnosis: () => runDiagnosis(host),
  });
}

/** 家庭门禁：设备侧取最宽松，成员侧逐项取更严（对齐上游 FamilyLimits）。 */
const FAMILY_DEVICE_LIMITS = { maxRating: 18, allowSearch: true, allowDownloads: true };
function activeFamilyMember() {
  const profiles = store.state?.viewerProfiles ?? [];
  const id = store.state?.activeViewerId || 'viewer-default';
  return profiles.find((m) => m.id === id)
    ?? profiles.find((m) => m.isDefault)
    ?? { id, name: '默认成员', child: false, maxRating: 18, allowSearch: true, allowDownloads: true };
}
function familyVerdict(surface: string) {
  return familyContentVerdict({
    member: activeFamilyMember(),
    device: FAMILY_DEVICE_LIMITS,
    surface,
    blockedByFilter: false,
  });
}

const FAMILY_ALLOWANCES_KEY = 'misatv.familyAllowances.v1';
function loadFamilyAllowances(): FamilyAllowanceBook {
  try {
    const raw = localStorage.getItem(FAMILY_ALLOWANCES_KEY);
    if (!raw) return FamilyAllowanceBook.empty();
    return FamilyAllowanceBook.fromJson(JSON.parse(raw)) ?? FamilyAllowanceBook.empty();
  } catch { return FamilyAllowanceBook.empty(); }
}
function saveFamilyAllowances(book: FamilyAllowanceBook) {
  try { localStorage.setItem(FAMILY_ALLOWANCES_KEY, JSON.stringify(book.toJson())); } catch { /* 隐私模式忽略 */ }
}

/** 家长许可管理弹窗（对齐上游 FamilyAllowanceBook：三元组 + 时间，不含标题/地址）。 */
function openFamilyAllowancesDialog(host: HTMLElement, state: Extract<SecondaryState, { kind: 'follow' }>) {
  const box = document.createElement('div');
  box.className = 'dlg-mask';
  const members = store.state?.viewerProfiles ?? [];
  const render = () => {
    const book = loadFamilyAllowances();
    box.innerHTML = `<div class="dlg-card">
      <div class="dlg-title">家长许可</div>
      <div class="sub-hint" style="margin:4px 0 12px">许可只覆盖未知分级内容，按成员 + 订阅 + 作品三元组生效；不会越过搜索/下载禁用。</div>
      <div class="dlg-field"><label>成员</label><select id="fa-member">${members.map((m) => `<option value="${escapeHtml(m.id)}">${escapeHtml(m.name)}${m.child ? '（儿童）' : ''}</option>`).join('')}</select></div>
      <div class="dlg-field"><label>订阅 / 档案 ID</label><input id="fa-profile" type="text" value="${escapeHtml(activeFamilyMember().id)}" placeholder="默认填当前档案"></div>
      <div class="dlg-field"><label>作品 ID</label><input id="fa-work" type="text" placeholder="sourceKey|vodId 或稳定作品 id"></div>
      <div class="sub-list" style="max-height:180px;overflow:auto">${book.toJson().entries.length
        ? book.toJson().entries.map((e, i) => `<div class="sub-list-row"><span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(e.workId)}</span><span class="sub-list-row__sub">${escapeHtml(e.memberId)} · ${escapeHtml(e.profileId)}</span></span><button class="btn-ghost" data-fa-revoke="${i}">撤销</button></div>`).join('')
        : '<div class="empty">还没有家长许可</div>'}</div>
      <div class="dlg-actions"><button class="btn-ghost" data-fa-cancel>关闭</button><button class="btn-primary" data-fa-add>添加许可</button></div>
    </div>`;
    box.querySelector('[data-fa-cancel]')?.addEventListener('click', () => box.remove());
    box.querySelectorAll<HTMLElement>('[data-fa-revoke]').forEach((btn) =>
      btn.addEventListener('click', () => {
        const entries = loadFamilyAllowances().toJson().entries;
        const e = entries[Number(btn.dataset.faRevoke)];
        if (!e) return;
        saveFamilyAllowances(loadFamilyAllowances().revoke(e.memberId, e.profileId, e.workId));
        render();
      }));
    box.querySelector('[data-fa-add]')?.addEventListener('click', () => {
      const memberId = (box.querySelector('#fa-member') as HTMLSelectElement | null)?.value ?? '';
      const profileId = (box.querySelector('#fa-profile') as HTMLInputElement | null)?.value.trim() ?? '';
      const workId = (box.querySelector('#fa-work') as HTMLInputElement | null)?.value.trim() ?? '';
      if (!memberId || !profileId || !workId) { showToast('请填全成员、档案与作品 ID'); return; }
      saveFamilyAllowances(loadFamilyAllowances().grant({
        memberId, profileId, workId, grantedAtMs: Date.now(),
      } satisfies FamilyAllowance));
      render();
    });
  };
  render();
  document.body.appendChild(box);
  void state;
}

/** 成员档案新增/编辑弹窗（对齐上游 family_profiles）。 */
function openMemberDialog(host: HTMLElement, state: Extract<SecondaryState, { kind: 'follow' }>, edit: any) {
  const box = document.createElement('div');
  box.className = 'dlg-mask';
  const avatarKeys = ['avatar_builtin_default', 'avatar_builtin_star', 'avatar_builtin_cat', 'avatar_builtin_leaf', 'avatar_builtin_moon', 'avatar_builtin_bolt'];
  const glyph: Record<string, string> = { avatar_builtin_default: '🙂', avatar_builtin_star: '⭐', avatar_builtin_cat: '🐱', avatar_builtin_leaf: '🍃', avatar_builtin_moon: '🌙', avatar_builtin_bolt: '⚡' };
  box.innerHTML = `<div class="dlg-card">
    <div class="dlg-title">${edit ? '编辑成员' : '添加成员'}</div>
    <div class="dlg-field"><label>名称</label><input id="mf-name" type="text" maxlength="${FAMILY_NAME_MAX_LENGTH}" value="${edit ? escapeHtml(edit.name) : ''}" placeholder="成员名称（最多 ${FAMILY_NAME_MAX_LENGTH} 字）"></div>
    <div class="dlg-field"><label>头像</label><div class="mf-avatars">${avatarKeys.map((k) => `<button class="mf-avatar ${(edit?.avatarKey ?? avatarKeys[0]) === k ? 'is-active' : ''}" data-avatar="${k}">${glyph[k]}</button>`).join('')}</div></div>
    <div class="dlg-field"><label>类型</label><select id="mf-kind"><option value="standard" ${!edit?.child ? 'selected' : ''}>普通</option><option value="child" ${edit?.child ? 'selected' : ''}>儿童档案</option></select></div>
    <div class="dlg-field"><label>分级上限</label><select id="mf-rating">${[0, 6, 12, 16, 18].map((r) => `<option value="${r}" ${(edit?.maxRating ?? 18) === r ? 'selected' : ''}>${r === 18 ? '不限 (18)' : `${r}+`}</option>`).join('')}</select></div>
    <div class="dlg-field"><label>权限</label><div class="mf-perms">
      <label><input id="mf-search" type="checkbox" ${edit?.allowSearch !== false ? 'checked' : ''}> 允许搜索</label>
      <label><input id="mf-download" type="checkbox" ${edit?.allowDownloads !== false ? 'checked' : ''}> 允许下载</label>
    </div></div>
    <div class="dlg-field" id="mf-error" style="color:var(--danger,#e05353);font-size:12px;min-height:16px"></div>
    <div class="dlg-actions"><button class="btn-tonal" data-mf-cancel>取消</button><button class="btn-primary" data-mf-save>保存</button></div>
  </div>`;
  document.body.appendChild(box);
  let picked = edit?.avatarKey ?? avatarKeys[0];
  let saving = false;
  let closed = false;
  const setError = (msg: string) => { const el = box.querySelector<HTMLElement>('#mf-error'); if (el) el.textContent = msg; };
  const draftOf = () => ({
    id: edit?.id ?? '',
    name: (box.querySelector('#mf-name') as HTMLInputElement).value.trim(),
    avatarKey: picked,
    child: (box.querySelector('#mf-kind') as HTMLSelectElement).value === 'child',
    isDefault: Boolean(edit?.isDefault),
    maxRating: Number((box.querySelector('#mf-rating') as HTMLSelectElement).value),
    allowSearch: (box.querySelector('#mf-search') as HTMLInputElement).checked,
    allowDownloads: (box.querySelector('#mf-download') as HTMLInputElement).checked,
  });
  box.querySelectorAll<HTMLElement>('[data-avatar]').forEach((el) => el.addEventListener('click', () => {
    picked = el.dataset.avatar!;
    box.querySelectorAll('[data-avatar]').forEach((x) => x.classList.remove('is-active'));
    el.classList.add('is-active');
  }));
  // 对齐上游 family_member_editor.dart：切换儿童档案套用保守预设，切回成人恢复默认不限。
  box.querySelector('#mf-kind')?.addEventListener('change', () => {
    const cur = draftOf();
    const next = applyChildPreset(cur.child, cur);
    (box.querySelector('#mf-rating') as HTMLSelectElement).value = String(next.maxRating);
    (box.querySelector('#mf-search') as HTMLInputElement).checked = next.allowSearch;
    (box.querySelector('#mf-download') as HTMLInputElement).checked = next.allowDownloads;
    setError('');
  });
  box.querySelector('[data-mf-cancel]')?.addEventListener('click', () => { closed = true; box.remove(); });
  box.querySelector('[data-mf-save]')?.addEventListener('click', () => {
    if (saving || closed) return;
    const draft = draftOf();
    const active = (store.state?.viewerProfiles ?? []).find((m) => m.id === store.state?.activeViewerId)
      ?? (store.state?.viewerProfiles ?? [])[0];
    if (!active) { setError('当前档案状态不允许本次保存，请刷新后重试。'); return; }
    const err = validateMemberDraft({ active, target: draft, action: edit ? 'edit' : 'create', previous: edit });
    if (err) { setError(err); return; }
    const members = [...(store.state?.viewerProfiles ?? [])];
    if (edit) {
      const i = members.findIndex((m) => m.id === edit.id);
      if (i >= 0) members[i] = { ...members[i], ...draft };
    } else {
      members.push({
        id: `viewer-${Date.now().toString(16)}`, name: draft.name, avatarKey: picked, child: draft.child,
        isDefault: false, maxRating: draft.maxRating, allowSearch: draft.allowSearch, allowDownloads: draft.allowDownloads,
      });
    }
    saving = true;
    void store.patch({ viewerProfiles: members }).then(() => {
      if (closed) { box.remove(); return; }
      box.remove(); renderFollowPage(host, state);
    }).catch(() => { saving = false; setError('未保存：已取消或未通过家长验证，档案未改变。'); });
  });
}

/** 播放诊断报告（对齐上游 play_diagnosis：运行时状态 + 日志探测）。 */
async function runDiagnosis(host: HTMLElement) {
  const result = host.querySelector<HTMLElement>('#diag-result');
  if (!result) return;
  result.textContent = '正在采集诊断信息…';
  const lines: string[] = [];
  const st = store.state;
  const ok = (label: string, cond: boolean, detail = '') =>
    lines.push(`${cond ? '●' : '○'} ${label}${detail ? ` — ${detail}` : ''}`);
  ok('状态已加载', !!st);
  ok('站点已配置', (st?.sites?.length ?? 0) > 0, `${st?.sites?.length ?? 0} 个站点`);
  ok('网盘凭据', (st?.netdisks ?? []).some((n) => n.cookie || n.token || n.session), `${(st?.netdisks ?? []).length} 个账户`);
  ok('追剧收藏', memberFavorites(st).length > 0, `${memberFavorites(st).length} 部`);
  const s = st?.settings;
  ok('取流代理/边播缓存', !!s?.edgeCache, s?.edgeCache ? '已开启' : '未开启（可用直连）');
  ok('自动换线', !!s?.autoLineSwitch);
  ok('跨源续播', s?.crossSourceResume !== false);
  try {
    const logs = await readLogs();
    const errs = (logs ?? '').split('\n').filter((l) => /error|失败|timeout|超时|403|401|404|bind/i.test(l)).slice(-5);
    if (errs.length) {
      lines.push('');
      lines.push('最近日志异常：');
      errs.forEach((l) => {
        // 对齐上游 play_diagnosis.classifyFailure：HTTP 状态优先于错误文案，
        // 把 403/401 单独归类，避免一律显示「取链失败」误导用户换源。
        const m = /(?:HTTP|status|状态)\D*(\d{3})|\b(403|401|404)\b/i.exec(l);
        const code = m ? Number(m[1] ?? m[2]) : null;
        const kind = classifyFailure({ upstreamStatus: code, message: l });
        lines.push(`  · [${failureText(kind)}] ${l.slice(0, 160)}`);
      });
    } else {
      lines.push('');
      lines.push('最近日志无异常记录');
    }
  } catch { lines.push('（日志读取不可用）'); }
  // 读盘行为观测（对齐上游 play_seek_probe.dart）：识别「纯顺序读、不 seek 尾部」。
  try {
    const probe = await seekProbeStatus();
    if (probe.requests > 0) {
      lines.push('');
      lines.push('读盘观测：');
      lines.push(`  · 活跃文件 ${probe.total} B · ${probe.requests} 次 Range · 最大偏移 ${probe.maxStart} B · 跨度 ${(probe.spanMs / 1000).toFixed(1)}s`);
      lines.push(`  · ${probe.looksSequentialOnly
        ? '判定为纯顺序读（未摸文件尾，可能是 mkv 索引在尾部导致起播慢）'
        : probe.tailTouched ? '已触达文件尾索引区间' : '读盘模式正常'}`);
    }
  } catch { /* 诊断面板在无代理环境下不展示读盘观测 */ }
  // 网盘游客态契约自检（对齐上游 drive_guest.dart）：ng=1 不注入账号 Cookie / Referer。
  try {
    const gp = await driveGuestPlan('quark', 200, '{"code":0}', 'application/json');
    lines.push('');
    lines.push(`网盘游客态：${gp.provider} · ${gp.warmTag} · noCookie=${gp.noCookie} · 契约${gp.ok ? '正常' : '异常'}`);
  } catch { /* 忽略 */ }
  // 最近线路故障分类统计（对齐上游 play_diagnosis_panel.dart::RecentLineStatsBody）。
  try {
    const logs = await readLogs();
    const reasons = (logs ?? '').split('\n')
      .filter((l) => /error|失败|timeout|超时|403|401|404|bind/i.test(l))
      .slice(-40);
    if (reasons.length) {
      const counts = new Map<string, number>();
      for (const reason of reasons) {
        const r = await playDiagnosisRulesHandle({ action: 'classifyReason', reason });
        const kind = String(r.kind ?? 'other');
        counts.set(kind, (counts.get(kind) ?? 0) + 1);
      }
      const summary = [...counts.entries()]
        .sort((a, b) => b[1] - a[1])
        .map(([k, n]) => `${k}×${n}`)
        .join(' · ');
      lines.push('');
      lines.push(`最近线路故障分类（${reasons.length} 条）：${summary}`);
    }
  } catch { /* 诊断面板在无 Rust 分类环境下不展示统计 */ }
  result.innerHTML = lines.map((l) => l.startsWith('●')
    ? `<span class="diag-ok">${escapeHtml(l)}</span>`
    : l.startsWith('○') ? `<span class="diag-bad">${escapeHtml(l)}</span>` : escapeHtml(l)).join('<br>');
}

function openSecondary(state: SecondaryState) {
  // v2.72：家庭门禁 —— 下载入口按当前成员 allowDownloads 判定（对齐上游 FamilySurface.download）。
  if (state.kind === 'downloads' && familyVerdict('download') === 'downloadDisabled') {
    showToast('当前家庭成员禁用了下载');
    return;
  }
  if (overlay !== 'secondary') pushHistory();
  secondary = state;
  overlay = 'secondary';
  void renderTab();
}

/** 渲染二级独立页：DAV / 媒体库 / 下载 / 同步 / 直播播放器。 */
function renderSecondary(host: HTMLElement, state: SecondaryState) {
  const back = () => goBack();
  switch (state.kind) {
    case 'dav':
      host.innerHTML = renderDavBrowse(state.server);
      bindDavBrowse(host, state.server, {
        onBack: back,
        onPlay: (url, title, inline) => {
          const settings = store.state?.settings ?? ({} as AppSettings);
          const exe = (settings.thirdPartyPlayer ?? '').trim();
          // mkv/avi 等容器交外部播放器接力（对齐上游 dav_browse_page.dart）；无外部播放器时回落内置。
          if (!inline && exe && settings.player && settings.player !== 'libmpv') {
            void launchExternalPlayer(exe, url, 0).then((ok) => {
              if (!ok) void enterPlayer(title, url);
            });
            return;
          }
          void enterPlayer(title, url);
        },
      });
      break;
    case 'media':
      host.innerHTML = renderMediaLibrary(store.state, state.tab);
      bindMediaLibrary(host, {
        onBack: back,
        onTab: (tab) => { state.tab = tab; renderSecondary(host, state); },
        onPlay: (url, title, headers, sidecars, extraSkip, startAtSec, sync) => {
          // 媒体服务器续播计划给出的安全起播位置（冲突时不猜测，startAtSec=0）。
          pendingResumeAt = Math.max(0, startAtSec || 0);
          void enterPlayer(title, url, true, headers, sidecars, extraSkip, sync);
        },
        onPlayLocal: (path, title, siblings, sidecars) => { void enterLocalPlayer(path, title, siblings, sidecars); },
      });
      break;
    case 'downloads':
      host.innerHTML = renderDownloads(store.state);
      bindDownloads(host, back);
      break;
    case 'sync':
      host.innerHTML = renderSync(store.state);
      bindSync(host, back);
      break;
    case 'follow':
      renderFollowPage(host, state);
      break;
    case 'live-player':
      host.innerHTML = renderLivePlayer(state.ctx);
      bindLivePlayer(host, state.ctx, {
        onBack: back,
        onPlay: (title, url) => { void playLiveChannel(title, url); },
      });
      break;
  }
}

function imShell(html: string, kind: 'search' | 'live' | 'library' | 'feature' | 'setting'): string {
  if (viewMode !== 'immersive') return html;
  switch (kind) {
    case 'search': return renderImmersiveSearch(html);
    case 'live': return renderImmersiveLive(html);
    case 'library': return renderImmersiveLibrary(html);
    case 'feature': return wrapImmersive(html, '功能');
    case 'setting': return wrapImmersive(html, '设置');
  }
}

/** 设置页功能入口 → 打开对应功能弹窗（网盘 / WebDAV / BT / 蜘蛛 / 一起看等）。 */

/** 设备流转：构造当前播放载荷（只传地址与必要元数据，不传订阅/Cookie）。 */
async function buildFlowPayload(): Promise<LanFlowPayload | null> {
  const url = currentPlaySourceUrl || currentPlayUrl;
  if (!url.trim()) return null;
  let positionMs = 0;
  try { positionMs = Math.max(0, Number(await mpv.getProperty('time-pos')) || 0) * 1000; } catch { /* 播放器未就绪 */ }
  let replyPort = 0;
  try { replyPort = (await lanStatus()).port || 0; } catch { /* 未开启接收端 */ }
  const idx = currentEpisodes.findIndex((e) => e.url === url);
  const safeIdx = idx >= 0 ? idx : 0;
  return {
    vodName: currentTitle,
    episodeName: currentEpisodes[safeIdx]?.name || currentTitle,
    episodeIndex: safeIdx,
    url,
    fromDevice: store.state?.syncSettings?.deviceName || 'MisaTV 桌面版',
    flag: currentVod?.playFrom?.split('$$$')[0] || '',
    positionMs,
    headers: currentPlayHeaders || {},
    pic: currentVod?.cover || '',
    sourceName: currentVod?.source || '',
    sourceKey: siteKeyOf(currentVod?.source),
    vodId: currentVod?.id || '',
    sentAtMs: Date.now(),
    replyPort,
  };
}

/** 接收方退出播放后把进度回传给推送方（对齐上游 FlowProgress）。 */
async function sendFlowProgress() {
  const origin = flowOrigin;
  flowOrigin = null;
  if (!origin) return;
  try {
    let positionMs = origin.progress.positionMs;
    let durationMs = origin.progress.durationMs;
    try {
      positionMs = Math.max(0, Number(await mpv.getProperty('time-pos')) || 0) * 1000;
      durationMs = Math.max(0, Number(await mpv.getProperty('duration')) || 0) * 1000;
    } catch { /* 播放器已退出，沿用推送时进度 */ }
    await Promise.race([
      lanFlowProgress(origin.baseUrl, { ...origin.progress, positionMs, durationMs }),
      new Promise((_, reject) => window.setTimeout(() => reject(new Error('timeout')), 1500)),
    ]);
  } catch { /* 进度回传失败不影响返回 */ }
}

/** 设备流转推送面板：发现同网段设备或手填地址，把当前这一集推过去。 */
async function openFlowDialog() {
  const payload = await buildFlowPayload();
  if (!payload) { showToast('还没有正在播放的地址'); return; }
  // 对齐上游 flow_part.dart：判据是 active 而不是 flowReady，
  // 否则本机开过「接收设备流转」占住端口后会跳过 probe 广播，永远搜不到设备。
  const discovering = flowActiveGate(true, true);
  const known = discovering
    ? await lanFlowStart().catch(() => [] as LanDevice[])
    : (await lanFlowDevices().catch(() => [] as LanDevice[]));
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide">
    <h2>设备流转 · 推送到另一台设备</h2>
    <p class="sub-hint">只传当前播放地址与片名/集数，不传订阅或账号凭据。接收方会弹出确认，确认后直接开始播放。</p>
    <div id="flow-devices" class="sub-list" style="max-height:36vh;overflow:auto"></div>
    <div class="sub-field" style="margin-top:10px"><label>手动地址</label><input id="flow-manual" class="dialog-input" placeholder="http://192.168.1.8:9979" /></div>
    <div id="flow-result" class="set-hint" style="min-height:18px"></div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" data-push>推送当前进度</button></div>
  </div>`;
  document.body.appendChild(el);
  const result = el.querySelector<HTMLElement>('#flow-result')!;
  const paint = (devices: LanDevice[]) => {
    const box = el.querySelector<HTMLElement>('#flow-devices');
    if (!box) return;
    box.innerHTML = devices.length
      ? devices.map((d) => `<button class="sub-list-row" data-flow-target="${escapeHtml(`http://${d.host}:${d.port}`)}">
          <span class="sub-list-row__icon">${icons.devices}</span>
          <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(d.name)}</span><span class="sub-list-row__sub">${escapeHtml(d.platform || 'MisaTV')} · ${escapeHtml(d.host)}:${d.port} · ${isFlowDeviceOnline(d) ? '在线' : '刚离线'}</span></span>
        </button>`).join('')
      : '<div class="set-mini-hint">正在查找同网段的 MisaTV… 对方需在「功能 → 接收设备流转」开启接收；UDP 9981 被防火墙拦截时可手填 IP:端口。</div>';
    box.querySelectorAll<HTMLElement>('[data-flow-target]').forEach((row) =>
      row.addEventListener('click', () => {
        const input = el.querySelector<HTMLInputElement>('#flow-manual');
        if (input) input.value = row.dataset.flowTarget || '';
      }),
    );
  };
  paint(known);
  const timer = window.setInterval(() => {
    void lanFlowDevices().then(paint).catch(() => {});
  }, 2000);
  const close = () => {
    window.clearInterval(timer);
    if (shouldStopFlowOnSheetClose()) void lanFlowStop().catch(() => {});
    el.remove();
  };
  el.querySelector('[data-close]')?.addEventListener('click', close);
  el.addEventListener('click', (e) => { if (e.target === el) close(); });
  el.querySelector('[data-push]')?.addEventListener('click', async () => {
    const raw = el.querySelector<HTMLInputElement>('#flow-manual')?.value.trim() ?? '';
    const manual = normalizeFlowManualAddress(raw);
    if (!manual) { result.textContent = '请选择设备或填写对方地址（如 192.168.1.20:9979）'; return; }
    result.textContent = '正在推送，等待对方确认…';
    try {
      const ack = await lanFlowPush(manual.url, payload);
      result.textContent = ack.message || (ack.accepted ? '对方已接受' : '对方未接受');
      if (shouldExitLocalPlayerOnPush(ack.accepted)) {
        showToast(`已在 ${manual.name} 开始播放，本机已退出`);
        close();
        goBack();
      }
    } catch (e) { result.textContent = `推送失败：${String(e)}`; }
  });
}

/** 收到别的设备推来的流转：本机确认后直接进播放器。 */
function showFlowConfirm(id: string, payload: LanFlowPayload, remoteHost: string) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog">
    <h2>收到设备流转</h2>
    <p class="sub-hint">来自 ${escapeHtml(payload.fromDevice || remoteHost)}，请求在本机播放：</p>
    <p><b>${escapeHtml(payload.vodName)}</b> · ${escapeHtml(payload.episodeName || '第1集')}</p>
    <p class="sub-hint">接受后将直接开始播放，不写入本机历史；退出时进度会回传对方。</p>
    <div class="dialog__actions">
      <button class="btn-ghost" data-reject>拒绝</button>
      <button class="btn-primary" data-accept>接受并播放</button>
    </div>
  </div>`;
  document.body.appendChild(el);
  const decide = async (accepted: boolean) => {
    void lanFlowDecision(id, accepted).catch(() => {});
    el.remove();
    if (!accepted) return;
    const replyPort = payload.replyPort || 0;
    flowOrigin = replyPort
      ? { baseUrl: `http://${remoteHost}:${replyPort}`, progress: {
          vodName: payload.vodName, episodeName: payload.episodeName,
          episodeIndex: payload.episodeIndex, positionMs: payload.positionMs || 0,
          durationMs: 0, sourceKey: payload.sourceKey || '',
          vodId: payload.vodId || '', fromDevice: payload.fromDevice,
        } }
      : null;
    currentLive = null;
    currentLiveSitePlay = false;
    currentTitle = payload.vodName;
    currentVod = null;
    currentEpisodes = [];
    currentPlayUrl = payload.url;
    currentPlaySourceUrl = payload.url;
    currentPlayHeaders = payload.headers || {};
    pendingResumeAt = Math.max(0, (payload.positionMs || 0) / 1000);
    if (overlay !== 'player') pushHistory();
    overlay = 'player';
    await renderTab();
  };
  el.querySelector('[data-reject]')?.addEventListener('click', () => void decide(false));
  el.querySelector('[data-accept]')?.addEventListener('click', () => void decide(true));
}


/** 迅雷云盘登录（对齐上游 xunlei_login_dialog.dart）：账号密码 / 短信验证 / refresh_token。 */
function xunleiLoginDialog() {
  const acc = store.state?.xunleiAccount ?? {};
  const logged = !!acc.refreshToken;
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide">
    <h2>迅雷云盘登录</h2>
    <p class="sub-hint">${logged
      ? `已登录：${escapeHtml(acc.nickName || acc.userId || '迅雷用户')} · 只在本机保存令牌，不保存密码`
      : '支持账号密码（含安全验证）或 refresh_token；只保存令牌，不保存账号密码。'}</p>
    <div class="sub-seg" style="margin:4px 0 12px">
      <button class="sub-seg__btn is-active" data-tab="password">账号密码</button>
      <button class="sub-seg__btn" data-tab="refresh">刷新令牌</button>
    </div>
    <div data-panel="password">
      <input id="xl-user" class="dialog-input" placeholder="手机号 / 邮箱 / 用户名" />
      <input id="xl-pass" class="dialog-input" type="password" placeholder="密码" style="margin-top:8px" />
      <div id="xl-sms" class="set-hint" style="display:none;margin-top:10px;padding-top:10px;border-top:1px solid var(--divider,rgba(127,127,127,.2))">
        <div style="margin-bottom:6px">账号需要短信安全验证。先发送验证码，再填入验证码登录。</div>
        <input id="xl-mobile" class="dialog-input" placeholder="手机号" />
        <div style="display:flex;gap:8px;margin-top:8px">
          <input id="xl-code" class="dialog-input" placeholder="短信验证码" style="flex:1" />
          <button class="btn-ghost" data-send-sms>发送验证码</button>
          <button class="btn-ghost" data-sms-login>验证码登录</button>
        </div>
      </div>
      <div id="xl-status" class="set-hint" style="min-height:18px;margin-top:8px"></div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" data-login>登录</button></div>
    </div>
    <div data-panel="refresh" style="display:none">
      <input id="xl-refresh" class="dialog-input" placeholder="refresh_token" />
      <div id="xl-refresh-status" class="set-hint" style="min-height:18px;margin-top:8px"></div>
      <div class="dialog__actions"><button class="btn-ghost" data-refresh-login>用刷新令牌登录</button></div>
    </div>
    <div style="margin-top:12px;padding-top:10px;border-top:1px solid var(--divider,rgba(127,127,127,.2))">
      <label class="set-toggle"><span>磁力优先使用迅雷云盘</span><input type="checkbox" id="xl-enabled" ${acc.enabled !== false ? 'checked' : ''} /></label>
      ${logged ? '<button class="btn-ghost" data-logout style="margin-top:8px">退出登录（保留设备指纹）</button>' : ''}
    </div>
  </div>`;
  document.body.appendChild(el);
  const status = el.querySelector<HTMLElement>('#xl-status')!;
  const refreshStatus = el.querySelector<HTMLElement>('#xl-refresh-status')!;
  let smsCreditKey = '';
  let smsToken = '';
  const close = () => el.remove();
  const persist = async (next: XunleiAccount | undefined, message: string) => {
    await store.patch({ xunleiAccount: next });
    showToast(message);
    el.remove();
    await renderTab();
  };
  el.querySelectorAll<HTMLElement>('[data-tab]').forEach((btn) =>
    btn.addEventListener('click', () => {
      const tab = btn.dataset.tab;
      el.querySelectorAll<HTMLElement>('[data-tab]').forEach((b) => b.classList.toggle('is-active', b === btn));
      el.querySelectorAll<HTMLElement>('[data-panel]').forEach((p) => { p.style.display = p.dataset.panel === tab ? '' : 'none'; });
    }),
  );
  el.querySelector('[data-close]')?.addEventListener('click', close);
  el.addEventListener('click', (e) => { if (e.target === el) close(); });
  el.querySelector('[data-login]')?.addEventListener('click', async () => {
    const username = el.querySelector<HTMLInputElement>('#xl-user')?.value.trim() ?? '';
    const password = el.querySelector<HTMLInputElement>('#xl-pass')?.value ?? '';
    if (!username || !password) { status.textContent = '请填写账号和密码'; return; }
    status.textContent = '正在登录…';
    try {
      const step = await xunleiLogin(username, password);
      if (step.needSms) {
        smsCreditKey = step.creditKey || '';
        smsToken = step.smsToken || '';
        const sms = el.querySelector<HTMLElement>('#xl-sms');
        if (sms) {
          sms.style.display = '';
          const mobile = el.querySelector<HTMLInputElement>('#xl-mobile');
          if (mobile && !mobile.value && /^\d{11}$/.test(username)) mobile.value = username;
        }
        status.textContent = step.message || '需要短信安全验证';
      } else if (step.success) {
        await persist(store.state?.xunleiAccount, `登录成功：${step.nickName || step.userId || '迅雷用户'}`);
      } else {
        status.textContent = step.message || '登录失败';
      }
    } catch (e) { status.textContent = `登录失败：${String(e)}`; }
  });
  el.querySelector('[data-send-sms]')?.addEventListener('click', async () => {
    const mobile = el.querySelector<HTMLInputElement>('#xl-mobile')?.value.trim() ?? '';
    if (!mobile) { status.textContent = '请填写手机号'; return; }
    status.textContent = '正在发送验证码…';
    try {
      const step = await xunleiSendSms(mobile);
      smsCreditKey = step.creditKey;
      smsToken = step.smsToken;
      status.textContent = step.message || '验证码已发送';
    } catch (e) { status.textContent = `发送失败：${String(e)}`; }
  });
  el.querySelector('[data-sms-login]')?.addEventListener('click', async () => {
    const mobile = el.querySelector<HTMLInputElement>('#xl-mobile')?.value.trim() ?? '';
    const code = el.querySelector<HTMLInputElement>('#xl-code')?.value.trim() ?? '';
    if (!mobile || !code) { status.textContent = '请填写手机号和验证码'; return; }
    if (!smsCreditKey) { status.textContent = '请先发送验证码'; return; }
    status.textContent = '正在验证…';
    try {
      const account = await xunleiLoginSms(mobile, code, smsCreditKey, smsToken);
      await persist(account, `登录成功：${account.nickName || account.userId || '迅雷用户'}`);
    } catch (e) { status.textContent = `验证失败：${String(e)}`; }
  });
  el.querySelector('[data-refresh-login]')?.addEventListener('click', async () => {
    const token = el.querySelector<HTMLInputElement>('#xl-refresh')?.value.trim() ?? '';
    if (!token) { refreshStatus.textContent = '请填写 refresh_token'; return; }
    refreshStatus.textContent = '正在登录…';
    try {
      const account = await xunleiLoginRefresh(token);
      await persist(account, `登录成功：${account.nickName || account.userId || '迅雷用户'}`);
    } catch (e) { refreshStatus.textContent = `登录失败：${String(e)}`; }
  });
  el.querySelector('#xl-enabled')?.addEventListener('change', async (e) => {
    const on = (e.target as HTMLInputElement).checked;
    try { await persist(await xunleiSetEnabled(on), on ? '已启用迅雷云盘优先' : '已关闭迅雷云盘优先'); }
    catch (err) { showToast(`设置失败：${String(err)}`); }
  });
  el.querySelector('[data-logout]')?.addEventListener('click', async () => {
    await persist(await xunleiLogout(), '已退出迅雷云盘');
  });
}

/** 追剧提醒设置对话框（对齐上游 FollowReminderScopeSettings / FollowQuietHours）。 */
function openReminderSettingsDialog(onChanged?: () => void) {
  const hhmm = (m: number) => `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`;
  let perm = 'unsupported';
  try { perm = typeof Notification !== 'undefined' ? Notification.permission : 'unsupported'; } catch { /* 忽略 */ }
  const el = document.createElement('div');
  el.className = 'overlay';
  const render = () => {
    const c = loadReminderConfig();
    el.innerHTML = `<div class="dialog">
      <h2>追剧提醒设置 <small>对齐上游 FollowQuietHours</small></h2>
      <p class="sub-hint">只对追剧中心里点过「提醒」的作品生效。检查会回源比对更新指纹，命中后发系统通知；无权限时仅在应用内提示。</p>
      <div class="set-row"><span>系统通知权限</span><b>${perm === 'granted' ? '已开启' : perm === 'denied' ? '已拒绝（需在浏览器设置里恢复）' : '未开启'}</b></div>
      ${perm !== 'granted' ? '<button class="btn-ghost" data-perm style="margin:8px 0">申请通知权限</button>' : ''}
      <label class="set-toggle"><span>静默时段（不弹提醒）</span><input type="checkbox" id="rm-quiet" ${c.quietEnabled ? 'checked' : ''} /></label>
      <div class="set-row" style="gap:8px">
        <span>从</span><input type="time" id="rm-start" class="dialog-input" style="width:auto" value="${hhmm(c.quietStartMinute)}" />
        <span>到</span><input type="time" id="rm-end" class="dialog-input" style="width:auto" value="${hhmm(c.quietEndMinute)}" />
      </div>
      <label class="set-row" style="gap:10px"><span>检查间隔（分钟）</span><input type="number" id="rm-interval" class="dialog-input" style="width:90px" min="5" max="240" value="${c.intervalMinutes}" /></label>
      <p class="sub-hint" style="margin-top:8px">静默时段支持跨午夜（如 23:00–07:00）。检查间隔改动在下次重启应用后生效于定时器。</p>
      <div class="dialog__actions">
        <button class="btn-ghost" data-check>立即检查一次</button>
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-save>保存</button>
      </div>
    </div>`;
    const close = () => { el.remove(); onChanged?.(); };
    el.querySelector('[data-close]')?.addEventListener('click', close);
    el.addEventListener('click', (e) => { if (e.target === el) close(); });
    el.querySelector('[data-perm]')?.addEventListener('click', async () => {
      perm = await requestNotificationPermission();
      render();
    });
    el.querySelector('[data-save]')?.addEventListener('click', () => {
      const parse = (v: string, d: number) => {
        const [h, m] = v.split(':').map(Number);
        return Number.isFinite(h) && Number.isFinite(m) ? Math.max(0, Math.min(1439, h * 60 + m)) : d;
      };
      const next = {
        quietEnabled: !!el.querySelector<HTMLInputElement>('#rm-quiet')?.checked,
        quietStartMinute: parse(el.querySelector<HTMLInputElement>('#rm-start')?.value ?? '', c.quietStartMinute),
        quietEndMinute: parse(el.querySelector<HTMLInputElement>('#rm-end')?.value ?? '', c.quietEndMinute),
        intervalMinutes: Math.max(5, Math.min(240, Number(el.querySelector<HTMLInputElement>('#rm-interval')?.value) || c.intervalMinutes)),
      };
      saveReminderConfig(next);
      showToast('提醒设置已保存'); close();
    });
    el.querySelector('[data-check]')?.addEventListener('click', async () => {
      showToast('正在检查收藏更新…');
      const r = await runReminderCheck(reminderDeps);
      showToast(r.candidates.length ? `发现 ${r.candidates.length} 部有更新${r.delivered.length ? `，已提醒 ${r.delivered.length} 部` : ''}` : '没有发现新更新');
    });
  };
  document.body.appendChild(el);
  render();
}

/** 沉浸标题字体管理对话框（对齐上游 hero_fonts.dart / settings 字体下载面板）。 */
function openHeroFontDialog() {
  const groups: Array<{ key: string; label: string }> = [
    { key: '中文', label: '中文' }, { key: '日本語', label: '日本語' },
    { key: '한국어', label: '한국어' }, { key: 'Latin', label: 'Latin' },
  ];
  const el = document.createElement('div');
  el.className = 'overlay';
  const render = () => {
    const installed = installedHeroFonts();
    const custom = store.state?.settings?.immersiveFont ?? '';
    const auto = store.state?.settings?.immersiveFont === '__auto__';
    el.innerHTML = `<div class="dialog dialog--wide hero-font-dialog">
      <h2>沉浸标题字体 <small>已缓存 ${installed.length}/${heroFontPacks.length} 个体字体 · 按地区与类型自动匹配</small></h2>
      <p class="sub-hint">字体不随包内置，按需从 OFL 字体源下载或导入本地 TTF/OTF；点击「选用」设为沉浸标题字体，或开启自动匹配按作品地区/题材选字体。</p>
      <div class="hero-font-top">
        <button class="btn-ghost" data-auto ${auto ? 'data-on="1"' : ''}>${auto ? '✓ ' : ''}自动匹配（按地区/题材）</button>
        <input id="hero-font-custom" class="dialog-input" placeholder="或填 CSS 字体名，如 微软雅黑 / Noto Sans SC" value="${auto ? '' : escapeHtml(custom)}" />
        <button class="btn-ghost" data-save-custom>应用字体名</button>
      </div>
      <div class="hero-font-list">${groups.map((g) => `
        <div class="hero-font-group">
          <div class="hero-font-group__title">${g.label}</div>
          <div class="hero-font-grid">${heroFontPacks.filter((p) => p.group === g.key).map((p) => {
            const on = installed.includes(p.role);
            const active = auto ? false : custom === `hero:${p.role}`;
            return `<div class="hero-font-card ${active ? 'is-active' : ''}">
              <div class="hero-font-card__name" style="${on ? `font-family:'MisatvHero-${p.role}',sans-serif` : ''}">${escapeHtml(p.title)}</div>
              <div class="hero-font-card__tag">${escapeHtml(p.tagline)}</div>
              <div class="hero-font-card__ops">
                <button class="hero-font-op" data-dl="${p.role}">${on ? '重新下载' : '下载'}</button>
                <button class="hero-font-op" data-imp="${p.role}">导入</button>
                <button class="hero-font-op" data-use="${p.role}">${active ? '已选用' : '选用'}</button>
                ${on ? `<button class="hero-font-op" data-del="${p.role}">删除</button>` : ''}
              </div>
            </div>`;
          }).join('')}</div>
        </div>`).join('')}</div>
      <div class="dialog__actions"><button class="btn-primary" data-close>完成</button></div>
    </div>`;
    const close = () => { el.remove(); applyUiSettings(); void renderTab(); };
    el.querySelector('[data-close]')?.addEventListener('click', close);
    el.addEventListener('click', (e) => { if (e.target === el) close(); });
    el.querySelector('[data-auto]')?.addEventListener('click', () => {
      const next = auto ? '' : '__auto__';
      void store.patch({ settings: { ...(store.state?.settings ?? {} as AppSettings), immersiveFont: next } })
        .then(() => { applyUiSettings(); render(); });
    });
    el.querySelector('[data-save-custom]')?.addEventListener('click', () => {
      const v = (el.querySelector<HTMLInputElement>('#hero-font-custom')?.value ?? '').trim();
      void store.patch({ settings: { ...(store.state?.settings ?? {} as AppSettings), immersiveFont: v } })
        .then(() => { applyUiSettings(); render(); });
    });
    el.querySelectorAll<HTMLElement>('[data-dl]').forEach((b) => b.addEventListener('click', async () => {
      const role = b.dataset.dl ?? '';
      b.textContent = '下载中…';
      const ok = await downloadHeroFont(role);
      showToast(ok ? '字体已安装' : '下载失败，请检查网络或改用导入本地字体');
      render();
    }));
    el.querySelectorAll<HTMLElement>('[data-imp]').forEach((b) => b.addEventListener('click', () => {
      const role = b.dataset.imp ?? '';
      const input = document.createElement('input');
      input.type = 'file'; input.accept = '.ttf,.otf,.woff,.woff2';
      input.onchange = () => {
        const file = input.files?.[0];
        if (!file) return;
        void importHeroFont(role, file).then((ok) => {
          showToast(ok ? '字体已导入' : '导入失败，请选择 TTF/OTF 字体文件');
          render();
        });
      };
      input.click();
    }));
    el.querySelectorAll<HTMLElement>('[data-use]').forEach((b) => b.addEventListener('click', () => {
      const role = b.dataset.use ?? '';
      void store.patch({ settings: { ...(store.state?.settings ?? {} as AppSettings), immersiveFont: `hero:${role}` } })
        .then(() => { applyUiSettings(); render(); });
    }));
    el.querySelectorAll<HTMLElement>('[data-del]').forEach((b) => b.addEventListener('click', () => {
      removeHeroFont(b.dataset.del ?? '');
      showToast('字体已删除'); render();
    }));
  };
  document.body.appendChild(el);
  render();
}

/** DoH 防 DNS 污染诊断（对齐上游 `tmdb_network.dart::describeTmdbDns`）。 */
function renderDohDiagnoseDialog() {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide">
    <h2>DNS 污染诊断</h2>
    <p>正在检测 api.themoviedb.org 的系统解析与 DoH 解析…</p>
    <div class="dialog__actions"><button class="btn-primary" data-close>关闭</button></div>
  </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  void Promise.all([dohStatus(), dohDiagnose('api.themoviedb.org')]).then(([status, diag]) => {
    if (!el.isConnected) return;
    el.querySelector('.dialog')!.innerHTML = `
      <h2>DNS 污染诊断</h2>
      <div class="set-group">
        <div class="set-row"><span>DoH 防污染</span><b>${status.enabled ? '已开启' : '未开启'}</b></div>
        <div class="set-row"><span>网络代理</span><b>${status.proxyActive ? '已走代理（域名由代理远端解析）' : '直连'}</b></div>
        <div class="set-row"><span>DoH 端点</span><small>${status.servers.map((s) => escapeHtml(s)).join('<br>')}</small></div>
        <div class="set-row"><span>系统解析</span><b>${diag.systemAddresses.length ? diag.systemAddresses.map(escapeHtml).join('、') : '无结果'}</b></div>
        <div class="set-row"><span>DoH 解析</span><b>${diag.dohAddress ? escapeHtml(diag.dohAddress) : '未获取'}</b></div>
      </div>
      <p style="margin-top:12px;line-height:1.6">${escapeHtml(diag.message)}</p>
      <div class="dialog__actions"><button class="btn-primary" data-close>关闭</button></div>`;
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  }).catch((e) => {
    if (!el.isConnected) return;
    el.querySelector('p')!.textContent = `诊断失败：${String(e)}`;
  });
}

/** 本地凭据保险箱状态（对齐上游 `core/platform/credential_vault_io.dart`）。 */
function renderCredentialVaultDialog() {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog"><h2>本地凭据保护</h2><p>正在检测 Windows DPAPI…</p>
    <div class="dialog__actions"><button class="btn-primary" data-close>关闭</button></div></div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  void credentialVaultStatus().then((st) => {
    if (!el.isConnected) return;
    el.querySelector('.dialog')!.innerHTML = `<div class="dialog"><h2>本地凭据保护</h2>
      <div class="set-group">
        <div class="set-row"><span>加密方式</span><b>${st.dpapi ? 'Windows DPAPI（绑定当前用户）' : '可移植编码（非 Windows 或 DPAPI 不可用）'}</b></div>
        <div class="set-row"><span>自检结果</span><b>${st.usable ? '正常' : '不可用'}</b></div>
        <div class="set-row"><span>保护范围</span><small>媒体服务器 API Key、网络代理密码</small></div>
      </div>
      <p style="margin-top:12px;line-height:1.6">凭据仅以密文写入 state.json，读取时还原；旧版明文配置会自动升级为密文。换电脑或换 Windows 用户后无法解密，需要重新填写。</p>
      <div class="dialog__actions"><button class="btn-primary" data-close>关闭</button></div></div>`;
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  }).catch((e) => {
    if (!el.isConnected) return;
    el.querySelector('p')!.textContent = `检测失败：${String(e)}`;
  });
}

/** TMDB 封面凭证设置（对齐上游 `artwork/tmdb_auth.dart` + 设置页 `_openArtworkSettings`）。 */
function renderTmdbDialog() {
  const s = store.state?.settings ?? ({} as AppSettings);
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide">
    <h2>TMDB 封面</h2>
    <p>TMDB 凭据（填一个即可）：API 密钥（v3）32 位十六进制，请求时作为 api_key 参数；API 读访问令牌（v4）eyJ 开头的长串，请求时放在 Authorization 头。两个值在 TMDB 后台都能拿到，都填时优先用读访问令牌。测试片名：流浪地球（2019）</p>
    <div class="setting-item"><span class="setting-item__label">v3 API Key（32 位十六进制）</span>
      <input id="tmdb-key" type="text" value="${escapeHtml(s.tmdbApiKey ?? '')}" placeholder="0123456789abcdef0123456789abcdef" /></div>
    <div class="setting-item"><span class="setting-item__label">v4 Read Access Token（eyJ 开头）</span>
      <input id="tmdb-token" type="text" value="${escapeHtml(s.tmdbReadToken ?? '')}" placeholder="eyJhbGciOiJIUzI1NiJ9…" /></div>
    <div class="set-mini-hint" id="tmdb-status">${escapeHtml(tmdbLabel(s.tmdbApiKey, s.tmdbReadToken))}</div>
    <div class="dialog__actions">
      <button class="btn-ghost" id="tmdb-diag">DNS 诊断</button>
      <button class="btn-ghost" data-close>取消</button>
      <button class="btn-primary" data-save>保存</button>
    </div>
  </div>`;
  document.body.appendChild(el);
  const keyEl = el.querySelector<HTMLInputElement>('#tmdb-key')!;
  const tokenEl = el.querySelector<HTMLInputElement>('#tmdb-token')!;
  const statusEl = el.querySelector<HTMLElement>('#tmdb-status')!;
  const refresh = () => { statusEl.textContent = tmdbLabel(keyEl.value, tokenEl.value); };
  keyEl.addEventListener('input', refresh);
  tokenEl.addEventListener('input', refresh);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('#tmdb-diag')?.addEventListener('click', () => renderDohDiagnoseDialog());
  el.querySelector('[data-save]')?.addEventListener('click', () => {
    const apiKey = keyEl.value.trim();
    const readToken = tokenEl.value.trim();
    const keyCheck = parseTmdbCredential(apiKey);
    const tokenCheck = parseTmdbCredential(readToken);
    if ((apiKey && keyCheck.kind === 'none') || (readToken && tokenCheck.kind === 'none')) {
      showToast(keyCheck.problem || tokenCheck.problem || 'TMDB 凭证格式不正确');
      return;
    }
    const next = { ...s, tmdbApiKey: apiKey, tmdbReadToken: readToken };
    void tmdbCredentialLabel(apiKey, readToken).catch(() => '');
    void store.patch({ settings: next }).then(() => {
      showToast(resolveTmdbCredential(apiKey, readToken).kind === 'none' ? '已清除 TMDB 凭证' : 'TMDB 封面凭证已保存');
      el.remove();
      void renderTab();
    });
  });
}

/** 年度观看报告（对齐上游 `viewing_stats/viewing_stats.dart` + `viewing_stats_page.dart`）。 */
function renderAnnualReportDialog() {
  const st = store.state;
  const memberId = st?.activeViewerId || 'default';
  const events = st?.viewingEvents ?? [];
  const years = viewingYears(events, memberId);
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide" style="max-height:86vh;overflow:auto">
    <h2>年度观看报告</h2>
    <p>只统计实际播放经过的时长；无痕、重复与非法记录不计入，按成员隔离。</p>
    <div id="annual-body"></div>
    <div class="dialog__actions"><button class="btn-primary" data-close>关闭</button></div>
  </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const body = el.querySelector<HTMLElement>('#annual-body')!;
  if (!years.length) {
    body.innerHTML = '<div class="set-mini-hint">当前成员还没有可统计的观看记录。播放影片并开始计时后即可生成年度报告。</div>';
    return;
  }
  let selectedYear = years[0];
  const titleOf = (workId: string): string => {
    const fav = st?.favorites?.find((f) => `${f.sourceKey}|${f.vodId}` === workId);
    if (fav) return fav.displayTitle || fav.title;
    const hit = st?.history?.find((h) => `${h.sourceKey}|${h.vodId}` === workId);
    return hit?.title || '受限或已删除的作品';
  };
  const render = () => {
    const sum = summarizeViewingYear(events, memberId, selectedYear);
    const dayMap = new Map(sum.days.map((d) => [`${d.year}-${d.month}-${d.day}`, d.activeMs]));
    const top = sum.workTotals.slice(0, 10);
    body.innerHTML = `
      <div class="setting-chips" style="margin-bottom:10px">
        ${years.map((y) => `<button class="setting-chip${y === selectedYear ? ' is-active' : ''}" data-year="${y}">${y}</button>`).join('')}
      </div>
      <div class="set-group">
        <div class="set-row"><span>有效观看时长</span><b>${formatViewingDuration(sum.totalActiveMs)}</b></div>
        <div class="set-row"><span>观看天数</span><b>${sum.activeDays} 天</b></div>
        <div class="set-row"><span>观看作品数</span><b>${sum.workTotals.length} 部</b></div>
        <div class="set-row"><span>有效事件 / 无痕排除</span><b>${sum.countedEvents} / ${sum.excludedIncognito}</b></div>
      </div>
      ${sum.days.length ? `<div class="panel__title" style="margin:12px 0 6px">观看日历（${selectedYear}）</div>
        <div class="annual-heat" style="display:flex;flex-wrap:wrap;gap:3px">
          ${sum.days.map((d) => `<span class="annual-heat__cell heat-${dayHeatLevel(d.activeMs)}" title="${d.year}-${d.month}-${d.day} · ${formatViewingDuration(dayMap.get(`${d.year}-${d.month}-${d.day}`) ?? 0)}"></span>`).join('')}
        </div>` : ''}
      <div class="panel__title" style="margin:12px 0 6px">作品时长分布</div>
      ${top.length ? `<div class="set-group">${top.map((w, i) => `<div class="set-row"><span>${i + 1}. ${escapeHtml(titleOf(w.workId))}</span><b>${formatViewingDuration(w.activeMs)}</b></div>`).join('')}</div>`
        : '<div class="set-mini-hint">这一年暂无作品分布。</div>'}`;
    body.querySelectorAll<HTMLElement>('[data-year]').forEach((b) =>
      b.addEventListener('click', () => { selectedYear = Number(b.dataset.year); render(); }));
  };
  render();
}

/** 近期线路质量（对齐上游 `showRecentLineStatsDialog`）。 */
function renderLineStatsDialog() {
  const st = store.state;
  const memberId = st?.activeViewerId || 'default';
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide" style="max-height:86vh;overflow:auto">
    <h2>近期线路质量</h2>
    <p>本次运行内最近线路样本；按成员隔离，仅当前窗口，不落盘、不含播放地址。</p>
    <div id="line-stats-body"></div>
    <div class="dialog__actions"><button class="btn-primary" data-close>关闭</button></div>
  </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const body = el.querySelector<HTMLElement>('#line-stats-body')!;
  const render = () => {
    const summary = lineStats.stats(memberId);
    const q = st?.sourceQuality ?? { preferQuality: 'auto', strictQualityFilter: false, blockedSources: [], blockedLines: [] };
    const blocked = q.blockedLines ?? [];
    body.innerHTML = `
      <div class="set-group">
        <div class="set-row"><span>样本数</span><b>${summary.sampleCount} / ${summary.capacity}</b></div>
        <div class="set-row"><span>成功 / 失败 / 取消</span><b>${summary.successCount} / ${summary.failureCount} / ${summary.cancelledCount}</b></div>
        <div class="set-row"><span>平均取链耗时</span><b>${summary.avgElapsedMs === null ? '—' : `${summary.avgElapsedMs} ms`}</b></div>
      </div>
      ${summary.byLine.length ? `<div class="panel__title" style="margin:12px 0 6px">按线路统计</div>
        <div class="set-group">${summary.byLine.map((r) => `<div class="set-row"><span>${escapeHtml(r.lineKey)}</span><b>${r.success}/${r.total} 成功 · ${r.avgElapsedMs} ms</b></div>`).join('')}</div>`
        : '<div class="set-mini-hint">本次运行还没有取链样本；播放一次影片后即可看到线路成功率。</div>'}
      <div class="panel__title" style="margin:12px 0 6px">屏蔽的线路（${blocked.length}）</div>
      ${blocked.length ? `<div class="setting-chips">${blocked.map((line) => `<button class="setting-chip" data-unblock="${escapeHtml(line)}">${escapeHtml(line)} ✕</button>`).join('')}</div>`
        : '<div class="set-mini-hint">未屏蔽任何线路。</div>'}`;
    body.querySelectorAll<HTMLElement>('[data-unblock]').forEach((b) =>
      b.addEventListener('click', () => {
        const target = b.dataset.unblock ?? '';
        void store.patch({ sourceQuality: { ...q, blockedLines: blocked.filter((x) => x !== target) } }).then(() => {
          showToast(`已解除屏蔽 ${target}`);
          render();
        });
      }));
  };
  render();
}

/** 智能选源评分面板（对齐上游 `source_ranking.dart::SourceQualityScorer`）。 */
/** 边播磁盘缓存详情（对齐上游 stream_cache_io.dart::entries / compressToQuota / clearWithResult）。 */
async function renderStreamCacheDialog() {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide" style="max-height:86vh;overflow:auto">
    <h2>边播缓存详情</h2>
    <p>只缓存整段 GET 的小文件（分片/封面），带 Range、m3u8 清单、gzip 与超 64MB 的响应不落盘；固定/保留项不被淘汰。</p>
    <div id="stream-cache-body"></div>
    <div class="dialog__actions">
      <button class="btn-ghost" data-compress>压缩到配额</button>
      <button class="btn-ghost" data-clear>清空未保护缓存</button>
      <button class="btn-primary" data-close>关闭</button>
    </div>
  </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const body = el.querySelector<HTMLElement>('#stream-cache-body')!;
  const fmtSize = (n: number) => n >= 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(1)} MB` : `${Math.round(n / 1024)} KB`;
  const refresh = async () => {
    try {
      const { info, entries } = await streamCacheInfo();
      body.innerHTML = `
        <div class="set-mini-hint">状态：${info.enabled ? '已开启' : '未开启'} · ${entries.length} 个条目 · ${fmtSize(info.bytes)} / ${fmtSize(info.limitBytes)} · 固定 ${info.pinned} · 保留 ${info.retained}</div>
        <div style="max-height:44vh;overflow:auto;margin-top:10px">
          ${entries.length ? entries.slice(0, 100).map((e) => `
            <div class="list-row" style="padding:6px 8px">
              <div class="list-row__body">
                <div class="list-row__title" style="font-size:12px">${e.contentType} · ${fmtSize(e.length)} ${e.pinned ? '· 固定' : ''}${e.retained ? '· 保留' : ''}${e.persistable ? '· 可转离线' : ''}</div>
                <div class="list-row__sub" style="font-family:monospace;font-size:11px">${e.key.slice(0, 40)}</div>
              </div>
              <button class="btn-ghost" data-pin="${e.key}" data-pinned="${e.pinned ? '1' : ''}" style="font-size:12px">${e.pinned ? '取消固定' : '固定'}</button>
            </div>`).join('') : '<div class="empty">暂无已落盘缓存条目</div>'}
        </div>`;
      body.querySelectorAll<HTMLButtonElement>('[data-pin]').forEach((btn) => {
        btn.addEventListener('click', () => {
          const key = btn.dataset.pin!;
          const pinned = btn.dataset.pinned !== '1';
          void streamCachePin(key, pinned, false).then(() => refresh());
        });
      });
    } catch (e) {
      body.textContent = `读取缓存失败：${String(e)}`;
    }
  };
  el.querySelector('[data-compress]')?.addEventListener('click', () => {
    void streamCacheCompress().then((r) => {
      showToast(`已回收 ${fmtSize(r.reclaimedBytes)}（${r.evictedEntries} 个条目）`);
      return refresh();
    }).catch((e) => showToast(`压缩失败：${String(e)}`));
  });
  el.querySelector('[data-clear]')?.addEventListener('click', () => {
    void clearPlayCache().then(() => refresh()).catch((e) => showToast(`清空失败：${String(e)}`));
  });
  void refresh();
}

async function renderSourceRankingDialog() {
  const st = store.state;
  const memberId = st?.activeViewerId || 'default';
  const q = st?.sourceQuality ?? { preferQuality: 'auto', strictQualityFilter: false, blockedSources: [], blockedLines: [] };
  const site = st?.siteConfigs?.find((s) => s.enabled) ?? st?.siteConfigs?.[0];
  const flags = Array.from(new Set((st?.flags ?? []).filter(Boolean))).slice(0, 20);
  const sampleFlags = flags.length ? flags : ['默认线路'];
  const byLine = lineStats.stats(memberId).byLine;
  const lines: Record<string, import('./source-ranking').LineQualitySummary> = {};
  for (const row of byLine) {
    const flag = row.lineKey.includes('|') ? row.lineKey.slice(row.lineKey.indexOf('|') + 1) : row.lineKey;
    lines[flag] = {
      samples: row.total, success: row.success, failed: row.failed,
      recentFailureCount: 0, avgStartupMs: row.avgElapsedMs,
    };
  }
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide" style="max-height:86vh;overflow:auto">
    <h2>智能选源评分</h2>
    <p>按近期线路质量、屏蔽规则与画质偏好确定性排序（对齐上游 SourceQualityScorer）；同分按线路字典序。</p>
    <div id="source-ranking-body"></div>
    <div class="dialog__actions"><button class="btn-primary" data-close>关闭</button></div>
  </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const body = el.querySelector<HTMLElement>('#source-ranking-body')!;
  body.innerHTML = '<div class="set-mini-hint">正在计算线路评分…</div>';
  const res = await sourceRankingFlags({
    flags: sampleFlags,
    siteKey: site?.key ?? '',
    profileId: memberId,
    lines,
    prefs: q,
    sourceHealthy: true,
    itemQualityText: currentTitle,
  });
  const verdict = await sourceAutoSwitchVerdict({
    item: { name: currentTitle || '', year: '', type: '', tag: '' },
    sourceTitleKey: currentTitle || '',
    sourceYear: '',
    sourceType: '',
    sourceExternalIds: {},
  });
  body.innerHTML = `
    <div class="set-group">
      <div class="set-row"><span>当前站点</span><b>${escapeHtml(site?.name ?? site?.key ?? '未选择')}</b></div>
      <div class="set-row"><span>画质偏好</span><b>${escapeHtml(q.preferQuality ?? 'auto')}</b></div>
      <div class="set-row"><span>严格画质过滤</span><button class="btn-ghost" data-toggle-strict>${q.strictQualityFilter ? '已开启（点击关闭）' : '已关闭（点击开启）'}</button></div>
      <div class="set-row"><span>自动换源标题校验</span><b>${verdict.autoEligible ? '通过' : `拒绝：${escapeHtml(verdict.reason)}`}</b></div>
    </div>
    <div class="panel__title" style="margin:12px 0 6px">线路评分（${res.scores.length}）</div>
    ${res.scores.length ? `<div class="set-group">${res.scores.map((s) => `<div class="set-row"><span>${escapeHtml(s.flag)}</span><b>${escapeHtml(s.summary)}${s.eligible ? '' : ' · 不参与'}</b></div>`).join('')}</div>`
      : '<div class="set-mini-hint">暂无线路评分样本。</div>'}`;
  body.querySelector('[data-toggle-strict]')?.addEventListener('click', () => {
    const next = { ...q, strictQualityFilter: !q.strictQualityFilter };
    void store.patch({ sourceQuality: next }).then(() => renderSourceRankingDialog());
  });
}

/** 直播线路导出（对齐上游 `live/live_export.dart`：TXT / M3U）。 */
function renderLiveExportDialog() {
  const count = store.state?.liveChannels?.length ?? 0;
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog">
    <h2>导出直播线路</h2>
    <p>当前共 ${count} 个频道。纯本地格式化，不发起网络请求；导出文件保存到应用数据目录 exports 下。</p>
    <div class="dialog__actions">
      <button class="btn-ghost" data-close>取消</button>
      <button class="btn-tonal" data-format="txt">导出 TXT（分组格式）</button>
      <button class="btn-primary" data-format="m3u">导出 M3U</button>
    </div>
  </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelectorAll<HTMLElement>('[data-format]').forEach((btn) =>
    btn.addEventListener('click', () => {
      const format = btn.dataset.format === 'txt' ? 'txt' : 'm3u';
      const date = new Date();
      const today = `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
      void liveExport(format, '直播源', today, true).then((res) => {
        el.remove();
        if (!res.content) { showToast('没有可导出的直播频道'); return; }
        showToast(res.savedPath ? `已导出 ${res.channels} 个频道：${res.filename}` : `已导出 ${res.channels} 个频道（未能写入文件）`);
      }).catch((e) => { el.remove(); showToast(`导出失败：${String(e)}`); });
    }));
}

function openFeatureFromSettings(feature: string) {
  // 二级独立页入口（对齐上游设置页 Navigator.push）。
  if (feature.startsWith('page:')) {
    const page = feature.slice('page:'.length);
    switch (page) {
      case 'dav': {
        const list = store.state?.webdavs ?? [];
        if (!list.length) { showToast('请先在 WebDAV 里添加一个服务器'); return; }
        const w = list[0];
        openSecondary({ kind: 'dav', server: { name: w.name || 'WebDAV', url: w.url, username: w.username, password: w.password } });
        return;
      }
      case 'media': openSecondary({ kind: 'media', tab: 'server' }); return;
      case 'local-media': openSecondary({ kind: 'media', tab: 'local' }); return;
      case 'downloads': openSecondary({ kind: 'downloads' }); return;
      case 'sync': openSecondary({ kind: 'sync' }); return;
      case 'follow': openSecondary({ kind: 'follow', view: 'works' }); return;
    }
  }
  // 设置页专属二级项（对齐截图，均落到本机设置或提示）
  const patchSetting = (key: keyof AppSettings, value: boolean | string | number | string[]) => {
    const s = store.state?.settings ?? ({} as AppSettings);
    return store.patch({ settings: { ...s, [key]: value } });
  };
  switch (feature) {
    case 'prefetchNext':
      renderPrefetchSettingsDialog();
      return;
    case 'doh-diag':
      renderDohDiagnoseDialog();
      return;
    case 'cred-vault':
      renderCredentialVaultDialog();
      return;
    case 'tmdb':
      renderTmdbDialog();
      return;
    case 'annual-report':
      renderAnnualReportDialog();
      return;
    case 'line-stats':
      renderLineStatsDialog();
      return;
    case 'source-ranking':
      void renderSourceRankingDialog();
      return;
    case 'xunlei-login':
      xunleiLoginDialog();
      return;
    case 'proxy': {
      const s = store.state?.settings ?? ({} as AppSettings);
      const fallbackCfg: ProxyConfig = {
        enabled: false, followSystem: s.networkProxy === '系统代理', type: 'http',
        host: '', port: 0, username: '', password: '',
      };
      renderProxyDialog(s.proxy ?? fallbackCfg, (cfg) => {
        const next = {
          ...s,
          proxy: cfg,
          networkProxy: cfg.enabled ? '自定义' : (cfg.followSystem ? '系统代理' : '直连'),
        };
        void store.patch({ settings: next }).then(() => {
          showToast(`网络代理已应用：${cfg.enabled ? `${cfg.type.toUpperCase()} ${cfg.host}:${cfg.port}` : (cfg.followSystem ? '跟随系统代理' : '直连')}`);
          void renderTab();
        });
      });
      return;
    }
    case 'asrt':
      renderPromptDialog('assrt 字幕 token', '填入 assrt 字幕接口的 token；SubtitleCat 免 token，仍可在线搜字幕。',
        store.state?.settings?.asrtToken ?? '', '留空 = 未配置', (v) => { void patchSetting('asrtToken', v).then(() => void renderTab()); });
      return;
    case 'sub-api':
      renderPromptDialog('自定义字幕 API', '支持返回 JSON 列表或字幕文件的 URL 模板，留空则使用内置接口。',
        store.state?.settings?.customSubApi ?? '', 'https://…/{name}', (v) => { void patchSetting('customSubApi', v).then(() => void renderTab()); });
      return;
    case 'danmaku-style':
      renderPromptDialog('弹幕样式', '格式：字号,屏占比,透明度,速度,偏移。例如 24,100,85,110,0.0',
        `${store.state?.settings?.danmakuFontSize ?? 24},${store.state?.settings?.danmakuArea ?? 100},${Math.round((store.state?.settings?.danmakuOpacity ?? 0.85) * 100)},${store.state?.settings?.danmakuSpeed ?? 110},${store.state?.settings?.danmakuOffset ?? 0}`,
        '24,100,85,110,0.0', (v) => {
          const p = v.split(',').map((x) => Number(x.trim()));
          if (p.length < 5 || p.some((n) => Number.isNaN(n))) { showToast('格式不正确，请按 字号,屏占比,透明度,速度,偏移 填写'); return; }
          const s = store.state?.settings ?? ({} as AppSettings);
          void store.patch({ settings: { ...s, danmakuFontSize: p[0], danmakuArea: p[1], danmakuOpacity: p[2] / 100, danmakuSpeed: p[3], danmakuOffset: p[4] } }).then(() => void renderTab());
        });
      return;
    case 'danmaku-block':
      renderPromptDialog(
        '弹幕屏蔽词',
        '用逗号或换行分隔；/正则/ 按不区分大小写正则匹配，其余按关键词包含过滤。留空清空。',
        (store.state?.settings?.danmakuBlockWords ?? []).join(', '),
        '广告, /刷屏|666+/',
        (v) => {
          const words = normalizeDanmakuBlockWords(v);
          void patchSetting('danmakuBlockWords', words).then(() => {
            showToast(words.length ? `已保存 ${words.length} 条弹幕屏蔽词` : '已清空弹幕屏蔽词');
            void renderTab();
          });
        },
      );
      return;
    case 'danmaku-api': {
      // 对齐上游 danmaku_query.dart：按当前片名生成推荐检索词与集号初值。
      const dmTitle = currentTitle || store.state?.history?.[0]?.title || '';
      const dmLabel = dmTitle ? formatCandidateLabel({ title: dmTitle }) : '';
      const dmCandidates = danmakuQueryCandidates(dmLabel || dmTitle).slice(0, 3);
      const dmEp = episodeFieldFromName(dmTitle);
      const dmHint = dmCandidates.length
        ? `\n推荐弹幕检索词：${dmCandidates.join(' / ')}${dmEp ? `（集号初值 ${dmEp}）` : ''}`
        : '';
      // 对齐上游 danmaku_endpoints.dart：内置清单 + 自定义接口（名字@URL / 注释 / 去重），
      // 已启用接口并发拉取，未命中时自动扩大到清单内其余接口。
      const currentEndpoints = readDanmakuEndpoints();
      const enabledCount = currentEndpoints.filter((e) => e.enabled).length;
      renderPromptDialog(
        '弹幕接口',
        `每行一个自定义接口（名字@https://… 或直接 URL，# 开头为注释）。已启用 ${enabledCount} 个接口；播放器优先并发拉取已启用接口，未命中时自动扩大搜索。支持 XML <d>、JSON 字符串数组或纯文本。${dmHint}`,
        customEndpointsText(currentEndpoints),
        '我的弹幕@https://…/danmaku',
        (v) => {
          const next = mergeEndpoints(currentEndpoints, v);
          saveDanmakuEndpoints(next);
          const on = next.filter((e) => e.enabled).length;
          void patchSetting('danmakuApiCount', on || 1).then(() => void renderTab());
          showToast(`已保存 ${on} 路启用弹幕接口`);
        },
      );
      return;
    }
    case 'font':
      openHeroFontDialog();
      return;
    case 'netdisk-lib':
      void openExternal('https://www.123pan.com/').catch(() => showToast('无法打开浏览器'));
      return;
    case 'live-ua': {
      const cur = store.state?.settings?.liveUaPolicy ?? { defaultUa: store.state?.settings?.liveUserAgent ?? '', rules: [] };
      renderLiveUaPolicyDialog({ defaultUa: cur.defaultUa ?? '', rules: (cur.rules ?? []).map((r) => ({ ...r })) }, (policy) => {
        const s = store.state?.settings ?? ({} as AppSettings);
        void store.patch({ settings: { ...s, liveUaPolicy: policy } }).then(() => void renderTab());
        const empty = !policy.defaultUa && !policy.rules.length;
        showToast(empty ? '已清空自定义直播 UA，恢复自动探测' : '自定义直播 UA 已保存（下次加载直播单与切台生效）');
      });
      return;
    }
    case 'import-live-url':
      renderTextImportDialog('导入直播订阅', '粘贴 M3U / TXT 订阅地址。', 'https://…/iptv.m3u',
        async (text) => { const chans = await fetchLiveSubscription(text); return chans.length; },
        () => void renderTab());
      return;
    case 'import-live-file': {
      const input = document.createElement('input');
      input.type = 'file'; input.accept = '.m3u,.m3u8,.txt';
      input.onchange = async () => {
        const file = input.files?.[0];
        if (!file) return;
        try {
          const text = await readPickedText(file);
          const n = await importLiveText(text, true);
          showToast(`已导入本地直播源：共 ${n} 个频道`);
          void renderTab();
        } catch (e) { showToast(`导入失败：${String(e)}`); }
      };
      input.click();
      return;
    }
    case 'subtitle-shift-export': {
      const input = document.createElement('input');
      input.type = 'file'; input.accept = '.srt,.vtt,.ass,.ssa';
      input.onchange = async () => {
        const file = input.files?.[0];
        if (!file) return;
        try {
          const shift = Number(Object.values(store.state?.subtitleShifts ?? {})[0] ?? 0);
          const content = await readPickedText(file);
          const path = await subtitleExportShifted(content, file.name, Number.isFinite(shift) ? shift : 0);
          showToast(`已导出偏移字幕（${shift >= 0 ? '+' : ''}${shift.toFixed(2)}s）：${path}`);
        } catch (e) { showToast(`导出失败：${String(e)}`); }
      };
      input.click();
      return;
    }
    case 'play-perf':
      openPlayPerfDialog();
      return;
    case 'play-diagnosis':
      openPlayDiagnosisDialog();
      return;
    case 'v336-import-sheet':
    case 'v336-family-allowance':
    case 'v336-offline-categories':
    case 'v336-subscription-audit':
    case 'v336-player-assistant':
    case 'v336-subtitle-search':
    case 'v336-search-sites':
    case 'v336-association-history':
    case 'v336-tv-assist':
    case 'v336-media-library-privacy':
    case 'v336-home-source-ops':
    case 'v336-play-diagnosis-panel':
      openV336Panel(feature.replace(/^v336-/, ''), {
        onChanged: () => { void renderTab(); },
        onSearch: (keyword) => { void requestSearch(keyword); },
      });
      return;
    case 'v338-upstream-copy':
      openV338UpstreamCopyPanel();
      return;
    case 'v339-upstream-ui':
      openV339UpstreamUiPanel();
      return;
    case 'v340-upstream-contracts':
      openV340ContractsPanel();
      return;
    case 'v341-upstream-runtime':
      openV341RuntimePanel();
      return;
    case 'v342-upstream-full':
      openV342FullPanel();
      return;
    case 'v343-upstream-atoms':
      openV343AtomsPanel();
      return;
    case 'v344-upstream-structure':
      openV344StructPanel();
      return;
    case 'v345-upstream-calls':
      openV345CallsPanel();
      return;
    case 'v346-settings-error':
      openV346SettingsErrorPanel();
      return;
    case 'v347-page-interaction':
      openV347PageInteractionPanel();
      return;
    case 'v348-immersive-interaction':
      openV348ImmersiveInteractionPanel();
      return;
    case 'v349-upstream-models':
      openV349UpstreamModelsPanel();
      return;
    case 'v352-upstream-algorithms':
      openV352AlgorithmsPanel();
      break;
    case 'v353-upstream-sync':
      openV353UpstreamSyncPanel();
      return;
    case 'v354-upstream-final':
      openV354UpstreamFinalPanel();
      return;
    case 'v355-platform-parity':
      openV355PlatformParityPanel();
      return;
    case 'v356-supply-chain':
      openV356SupplyChainPanel();
      return;
    case 'v357-upstream-tests':
      openV357UpstreamTestsPanel();
      return;
    case 'v358-assets-tests':
      openV358AssetsTestsPanel();
      return;
    case 'v362-upstream-fixtures':
      openV362FixturesPanel();
      break;
    case 'v363-upstream-fixtures':
      openV363FixturesPanel();
      break;
    case 'v368-production-algorithms':
      openV368ProdPanel();
      break;
    case 'v371-upstream-sync':
      openV371ProdPanel();
      break;
    case 'v373-private-algorithms':
      openV373ProdPanel();
      break;
    case 'v374-private-algorithms':
      openV374ProdPanel();
      break;
    case 'v375-private-algorithms':
      openV375ProdPanel();
      break;
    case 'v372-upstream-sync':
      openV372ProdPanel();
      break;
    case 'v370-upstream-final':
      openV370ProdPanel();
      break;
    case 'v369-production-algorithms':
      openV369ProdPanel();
      break;
    case 'v367-production-algorithms':
      openV367ProdPanel();
      break;
    case 'v366-full-assertions':
      openV366FullPanel();
      break;
    case 'v365-upstream-parity':
      openV365UpstreamPanel();
      break;
    case 'v364-stateful-replay':
      openV364ReplayPanel();
      break;
    case 'v361-upstream-upgrade':
      openV361UpgradePanel();
      break;
    case 'v360-upstream-assertions':
      openV360AssertionsPanel();
      break;
    case 'v359-upstream-literals':
      openV359LiteralsPanel();
      return;
    case 'v351-upstream-json-parity':
      openV351JsonParityPanel();
      return;
    case 'v350-upstream-model-fields':
      openV350ModelFieldsPanel();
      return;
    case 'player-chrome':
      openPlayerChromeDialog();
      return;
    case 'player-assistant':
      openPlayerAssistantDialog();
      return;
    case 'spider-debug':
      openSpiderDebugDialog();
      return;
    case 'web-sniffer':
      openWebSnifferDialog();
      return;
    case 'association-ledger': {
      const initial = (store.state?.associationStore as unknown as AssociationStoreData) ?? emptyAssociationStore();
      openAssociationPanel(initial, {
        memberKey: store.state?.activeViewerId || 'viewer-default',
        subscriptionKey: 'default',
        incognito: store.state?.settings?.incognito === true,
        onChange: (next) => {
          void store.patch({ associationStore: next as unknown as { decisions: unknown[]; undoStack: unknown[][] } });
        },
      });
      return;
    }
    case 'ai-credits':
      showSpecialThanksSheet((url) => { void openExternal(url).catch(() => {}); });
      return;
    case 'jvm-jar-limit': {
      const n = Number(feature.slice('jvm-jar-limit:'.length));
      if (![1, 2, 3, 4].includes(n)) return;
      void patchSetting('jvmJarLimit', n).then(() => void renderTab());
      return;
    }
    case 'delete-depot':
      renderConfirmDialog('删除多仓', '将删除本机保存的订阅档案，不影响源站；已导入的站点与直播源会保留。确定吗？', () => {
        void store.patch({ spiderUrl: '' }).then(() => { void renderTab(); showToast('订阅档案已删除'); });
      });
      return;
    case 'export-skip-segments':
      void exportSkipSegments().then((json) => renderBackupDialog(json, '导出片头片尾')).catch((e) => showToast(`导出片头片尾失败：${String(e)}`));
      return;
    case 'restore-all':
      renderConfirmDialog('全部恢复', '将把设置恢复为默认值（订阅、收藏、历史与追剧数据保留），确定吗？', () => {
        void store.patch({ settings: { ...defaultSettings } }).then(() => {
          applyAccent();
          applyTheme();
          showToast('全部恢复已完成');
          void renderTab();
        });
      });
      return;
    case 'clear-history':
      renderConfirmDialog('清空观看历史', '清空后不可恢复，确定吗？', () => {
        void store.patch({ history: [], historyClearVersion: String(Date.now()) }).then(() => {
          showToast('观看历史已清空');
          void renderTab();
        });
      });
      return;
    case 'clear-favorites':
      renderConfirmDialog('清空收藏', '清空后不可恢复，确定吗？', () => {
        void store.patch({ favorites: [] }).then(() => {
          showToast('收藏已清空');
          void renderTab();
        });
      });
      return;
    case 'clear-search-history':
      renderConfirmDialog('清空搜索历史', '清空后不可恢复，确定吗？', () => {
        void clearSearchHistory().catch(() => {});
        void store.patch({ searchHistory: [] }).then(() => {
          showToast('搜索历史已清空');
          void renderTab();
        });
      });
      return;
    case 'migrate-legacy':
      openLegacyMigrationDialog();
      return;
    case 'member-backup-export':
      exportMemberBackup();
      return;
    case 'member-backup-import':
      importMemberBackup();
      return;
    case 'sub-history':
      openSubHistoryDialog();
      return;
    case 'kazumi-import':
      openKazumiImportDialog();
      return;
    case 'audit-copy':
      exportAuditReport();
      return;
    case 'audit-export':
      void exportAuditFile();
      return;
    case 'buffer':
      renderPromptDialog('播放缓冲', '格式：起播预缓冲秒数,最大缓冲秒数。例如 1.0,15',
        `${store.state?.settings?.bufferMinSec ?? 1},${store.state?.settings?.bufferMaxSec ?? 15}`, '1.0,15', (v) => {
          const p = v.split(',').map((x) => Number(x.trim()));
          if (p.length < 2 || p.some((n) => Number.isNaN(n))) { showToast('格式不正确'); return; }
          const s = store.state?.settings ?? ({} as AppSettings);
          void store.patch({ settings: { ...s, bufferMinSec: p[0], bufferMaxSec: p[1] } }).then(() => void renderTab());
        });
      return;
    case 'cache-limit':
      renderChoiceDialog('缓存容量上限', '超出后按最久未使用淘汰。', ['256', '512', '1024', '2048', '4096'],
        String(store.state?.settings?.cacheLimitMb ?? 1024), (v) => { void patchSetting('cacheLimitMb', Number(v)).then(() => void renderTab()); });
      return;
    case 'aspect':
      renderChoiceDialog('画面比例', '选择视频画面填充方式（对齐上游 PlayerFit 六档）。',
        PLAYER_FIT_OPTIONS.map((o) => o.label),
        playerFitLabel(store.state?.settings?.aspectRatio), (v) => {
          const fit = PLAYER_FIT_OPTIONS.find((o) => o.label === v)?.id ?? 'contain';
          void patchSetting('aspectRatio', fit).then(() => void renderTab());
        });
      return;
    case 'windows-render': {
      const s = store.state?.settings ?? ({} as AppSettings);
      const decoderLabels = Object.values(WINDOWS_DECODER_LABELS);
      const limitLabels = Object.values(TEXTURE_LIMIT_LABELS);
      renderChoiceDialog('Windows 解码器偏好', '映射到 mpv --hwdec；自动模式按硬件能力安全回退。',
        decoderLabels, WINDOWS_DECODER_LABELS[s.windowsDecoder ?? 'automatic'] ?? '自动', (dl) => {
          const decoder = Object.entries(WINDOWS_DECODER_LABELS).find(([, v]) => v === dl)?.[0] ?? 'automatic';
          void patchSetting('windowsDecoder', decoder).then(() => {
            renderChoiceDialog('纹理高度限幅', '保持原媒体比例，不放大小视频；匹配开播窗口随窗口等比缩放。',
              limitLabels, TEXTURE_LIMIT_LABELS[s.textureLimit ?? 'original'] ?? '原始尺寸', (ll) => {
                const limit = Object.entries(TEXTURE_LIMIT_LABELS).find(([, v]) => v === ll)?.[0] ?? 'original';
                void patchSetting('textureLimit', limit).then(async () => {
                  const info = await windowsRenderDecide({ render: { decoder, limit } }).catch(() => null);
                  showToast(info ? `渲染偏好已保存：${info.hwdec} · ${info.limitLabel}` : '渲染偏好已保存');
                  void renderTab();
                });
              });
          });
        });
      return;
    }
    case 'default-player':
      renderChoiceDialog('默认播放器', '内置播放器：应用内 mpv；外部播放器：用下方指定的 exe（未填则用系统默认程序）打开。', ['内置播放器', '外部播放器'],
        store.state?.settings?.player === 'libmpv' ? '内置播放器' : '外部播放器', (v) => {
          void patchSetting('player', v === '内置播放器' ? 'libmpv' : 'system').then(() => void renderTab());
        });
      return;
    case 'site-open': {
      const key = feature.slice('site-open:'.length);
      const site = (store.state?.siteConfigs ?? []).find((s) => s.key === key);
      if (!site) { showToast('站点不存在'); return; }
      selectSite(key);
      currentTab = 'home';
      homeCategoryCache.clear();
      showToast(`已切换到：${site.name}`);
      void renderTab();
      return;
    }
    case 'site-detail':
      openSiteDetailDialog(feature.slice('site-detail:'.length));
      return;
    case 'site-multi':
      openSiteMultiDialog();
      return;
    case 'site-favorites':
      openSiteFavoritesDialog();
      return;
    case 'repo-picker':
      void showRepoPicker({ onActivated: () => { homeCategoryCache.clear(); void renderTab(); } });
      return;
    case 'live-open': {
      const idx = Number(feature.slice('live-open:'.length));
      const ch = (store.state?.liveChannels ?? [])[idx];
      if (!ch) { showToast('直播源不存在'); return; }
      currentLiveSourceName = ch.name;
      currentTab = 'live';
      showToast(`已设为当前直播源：${ch.name}`);
      void renderTab();
      return;
    }
    default:
      if (feature.startsWith('site-favorite:')) {
        const key = decodeURIComponent(feature.slice('site-favorite:'.length));
        const on = toggleFavoriteSite(key);
        const name = (store.state?.siteConfigs ?? []).find((s) => s.key === key)?.name ?? key;
        showToast(on ? `已收藏站点：${name}` : `已取消收藏：${name}`);
        void renderTab();
        return;
      }
      break;
  }
  openFeatureDialog(feature, {
    settings: store.state?.settings,
    onSetting: async (key, value) => {
      if (key === 'flowReceiveEnabled') {
        await lanSetReceiveEnabled(Boolean(value));
        showToast(value ? '设备流转接收已开启，本机可在局域网被发现' : '设备流转接收已关闭');
        return;
      }
      const s = store.state?.settings ?? ({} as AppSettings);
      await store.patch({ settings: { ...s, [key]: value } });
      // 字号倍率改后立即作用于沉浸界面（对齐上游 TextScaler 实时生效）。
      if (key === 'immersiveFontScale') applyUiSettings();
    },
    onOpenUrl: (url, title, sidecars) => openPlayer(title, url, sidecars),
    getNowPlaying: nowPlayingForParty,
    onSyncplayRemote: applySyncplayRemote,
  });
}

/**
 * 底部导航常驻：只在第一次渲染时创建 DOM 并绑定事件，之后仅切 active / 指示器。
 * 旧实现每次 renderTab 都 innerHTML 重建，且要等首页网络数据返回才执行到
 * navSlot.innerHTML=...，所以切 Tab 时导航栏会短暂消失、看起来"加载慢"。
 */
let unbindRail: (() => void) | null = null;

function syncNav(visible: boolean) {
  const navSlot = app.querySelector<HTMLElement>('#nav-slot')!;
  if (viewMode === 'immersive') {
    // 上游 useRail 大屏布局：左侧 76/232 导航栏，鼠标悬停展开、静止收起。
    // 切 Tab 只更新选中态，不重建 DOM，保留展开/收起状态与时钟。
    if (!navSlot.querySelector('#im-rail')) {
      unbindRail?.();
      navSlot.innerHTML = renderImmersiveRail(currentTab);
      unbindRail = bindImmersiveRail(
        navSlot,
        (key) => { currentTab = key; void renderTab(); },
        () => setViewMode('phone'),
      );
    } else {
      updateImmersiveRailActive(navSlot, currentTab);
    }
    navSlot.style.display = visible ? '' : 'none';
    void applyImmersiveMetrics(app);
    return;
  }
  if (navSlot.querySelector('#im-rail')) {
    unbindRail?.();
    unbindRail = null;
    navSlot.innerHTML = '';
  }
  if (!navSlot.firstElementChild) {
    navSlot.innerHTML = renderNav(currentTab);
    bindNav(navSlot, (key) => { currentTab = key; void renderTab(); });
  }
  navSlot.style.display = visible ? '' : 'none';
  updateNavActive(navSlot, currentTab);
}

/**
 * 点播自动换线路（对齐上游 PlayerSettings.autoSwitchLine）：本线路播放失败时，
 * 切到同一影片的下一条未屏蔽线路、尽量定位到同一集，从 resumeAt 续播。
 * @returns 是否成功切换到另一条线路（false 表示没有其它可用线路）。
 */
function switchToNextLine(resumeAt: number): boolean {
  const vod = currentVod;
  if (!vod) return false;
  const lines = parseLines(vod);
  if (lines.length < 2) return false;
  const blocked = store.state?.sourceQuality?.blockedLines ?? [];
  const usable = lines.filter((l) => !blocked.includes(lineBlockKey(vod, l.name)));
  if (usable.length < 2) return false;

  // 智能选源：按近期线路质量评分、画质偏好与来源冷却确定性排序候选线路
  // （对齐上游 SourceQualityScorer.rankedFlags），同分按线路名字典序。
  const memberId = store.state?.activeViewerId || 'default';
  const siteKey = siteKeyOf(currentVod?.source) || '';
  const byLine = lineStats.stats(memberId).byLine;
  const linesSummary: Record<string, import('./source-ranking').LineQualitySummary> = {};
  const prefix = `${siteKey}|`;
  for (const row of byLine) {
    if (siteKey && row.lineKey.startsWith(prefix)) {
      const flag = row.lineKey.slice(prefix.length);
      linesSummary[flag] = {
        samples: row.total, success: row.success, failed: row.failed,
        recentFailureCount: 0, avgStartupMs: row.avgElapsedMs,
      };
    }
  }
  const ranked = fallbackRankFlags({
    flags: usable.map((l) => l.name), siteKey, profileId: memberId,
    lines: linesSummary, prefs: store.state?.sourceQuality,
    sourceHealthy: true, itemQualityText: currentTitle,
  });
  const scoreByName = new Map(ranked.scores.map((s) => [s.flag, s.score]));
  usable.sort((a, b) =>
    (scoreByName.get(b.name) ?? 0) - (scoreByName.get(a.name) ?? 0) || a.name.localeCompare(b.name));

  // 当前播放地址可能已解析成代理地址；用源地址或代理地址都尝试定位线路。
  const cur = currentPlaySourceUrl || currentPlayUrl;
  const epIdx = currentEpisodes.findIndex((e) => e.url === cur || e.url === currentPlayUrl);
  const epName = epIdx >= 0 ? currentEpisodes[epIdx].name : '';
  const epSig = episodeSignature(epName);
  let lineIdx = usable.findIndex((l) => l.episodes.some((e) => e.url === cur));
  if (lineIdx < 0 && epSig) {
    lineIdx = usable.findIndex((l) =>
      l.episodes.some((e) => episodeSignature(e.name) === epSig));
  }
  if (lineIdx < 0) lineIdx = 0;

  // 对齐上游 auto_line_switch.dart：只走当前之后的其它线路（环形，不回头），
  // 集名先归一再匹配；明确第 N 集而新线路没有该集时跳过，不误播第 1 集。
  const usableNames = usable.map((l) => l.name);
  const orderedNames = nextLineCandidates(usableNames, usableNames[lineIdx] ?? '');
  for (const name of orderedNames) {
    const next = usable.find((l) => l.name === name);
    if (!next || !next.episodes.length) continue;
    const targetIdx = matchEpisodeIndex(next.episodes, epName, epIdx);
    if (targetIdx < 0) continue;
    const target = next.episodes[targetIdx];
    // 停掉旧播放器会话，切线路后重进（对齐上游 autoSwitchLine 重建播放源）。
    const old = app.querySelector<HTMLElement>('#page-player') as (HTMLElement & { _cleanup?: () => void }) | null;
    old?._cleanup?.();
    void mpv.destroy().catch(() => {});
    currentEpisodes = next.episodes;
    pendingResumeAt = Math.max(0, resumeAt || 0);
    // 对齐上游 episode_continuation.dart：换线后异步复核目标集身份，
    // 版本/片长/季集冲突时提示人工确认，绝不静默把进度带到错误集。
    const srcKey = siteKeyOf(currentVod?.source) || '';
    void verifyLineSwitchContinuation(buildSameSiteContinuationArgs({
      sourceWork: {
        name: currentTitle,
        year: currentVod?.year || '',
        type: '',
        siteKey: srcKey,
        vodId: currentVod?.id || '',
      },
      sourceEpisodeName: epName || target.name || currentTitle,
      positionMs: pendingResumeAt * 1000,
      siteKey: srcKey,
      flag: next.name,
      episodes: next.episodes.map((e) => ({ name: e.name })),
      memberKey: store.state?.activeViewerId || 'default',
    })).then((v) => { if (!v.ok && v.message) showToast(v.message); });
    // 绕过 enterPlayer 去重锁，直接重新 resolve_play（线路地址变了）。
    void doEnterPlayer(currentTitle, target.url, false);
    return true;
  }
  return false;
}

async function renderTab() {
  const host = app.querySelector<HTMLElement>('#page-host')!;
  // 对齐上游 search_round.dart：切页/重渲染时作废在途搜索轮次，避免旧搜索回填与 JVM 积压。
  activeSearchRound.cancel();
  applyUiSettings();
  renderBackButton();
  // 先同步导航再加载页面数据，底部栏始终立即可见（对齐上游常驻 NavigationBar）。
  syncNav(overlay === 'none');

  if (overlay === 'secondary' && secondary) {
    renderSecondary(host, secondary);
    return;
  }

  if (overlay === 'player') {
    // 看门狗换源重取：重新解析一条全新的 chunk 会话再进播放器。
    // 必须先停掉当前播放器的轮询/mpv 会话，避免两个 chunk 会话互相 reset。
    const onReload = (resumeAt: number) => {
      const old = host.querySelector<HTMLElement>('#page-player') as
        | (HTMLElement & { _cleanup?: () => void }) | null;
      old?._cleanup?.();
      void mpv.destroy().catch(() => {});
      const src = currentPlaySourceUrl || currentPlayUrl;
      // 记住续播进度：doEnterPlayer 重新解析出新的 chunk 地址后，renderTab 会
      // 再把 pendingResumeAt 传给新播放器，从此处续播（对齐上游 startMs: resume）。
      pendingResumeAt = Math.max(0, resumeAt || 0);
      // 换源要绕过 enterPlayer 的 url 去重锁（源地址未变，锁可能仍在），
      // 直接走 doEnterPlayer 重新 resolve_play 拿新的 chunk id。
      void doEnterPlayer(currentTitle, src, false);
    };
    // 对齐上游 drive_slow_switch.dart：网盘直链持续低速时切到本机净化代理，保留进度。
    const onSlowSwitch = () => {
      const src = currentPlaySourceUrl || currentPlayUrl;
      if (!src) return;
      const old = host.querySelector<HTMLElement>('#page-player') as
        | (HTMLElement & { _cleanup?: () => void }) | null;
      old?._cleanup?.();
      void mpv.getProperty('time-pos').catch(() => '').then((v) => {
        pendingResumeAt = Math.max(0, Number(v) || 0);
        void mpv.destroy().catch(() => {});
        void chunkProxyUrl(src).then((proxy) => {
          void doEnterPlayer(currentTitle, proxy, false, currentPlayHeaders, true);
        }).catch(() => {
          void doEnterPlayer(currentTitle, src, false, currentPlayHeaders, true);
        });
      });
    };
    // 对齐上游 player_page.dart::_watchBuffer：连续缓冲进度不变时从当前进度重连，
    // 重连失败再交给自动换线；历史快开只有最终地址时沿用 currentPlayUrl。
    const onBufferRetry = (resumeMs: number, failed: boolean) => {
      const src = currentPlaySourceUrl || currentPlayUrl;
      if (!src) return;
      const old = host.querySelector<HTMLElement>('#page-player') as
        | (HTMLElement & { _cleanup?: () => void }) | null;
      old?._cleanup?.();
      void mpv.getProperty('time-pos').catch(() => '').then((v) => {
        pendingResumeAt = resumeMs > 0 ? resumeMs / 1000 : Math.max(0, Number(v) || 0);
        void mpv.destroy().catch(() => {});
        if (failed) {
          showToast('重新连接后仍未收到播放数据，请重试或切换线路');
          if (store.state?.settings?.autoLineSwitch) switchToNextLine(pendingResumeAt);
          return;
        }
        void doEnterPlayer(currentTitle, src, false, currentPlayHeaders, false, currentSidecars);
      });
    };
    const workKey = currentVod?.id || currentTitle;
    const playerCtx = {
      title: currentTitle,
      // 对齐上游 media_server_sync.dart：仅媒体服务器播放且四元组绑定匹配时，
      // 节流写回本机进度（30s 一次、完播立即写；pull 来源不入队、失败保留待重试）。
      onProgress: (positionMs: number, _durationMs: number, played: boolean) => {
        const sync = currentMediaServerSync;
        if (!sync) return;
        const now = Date.now();
        if (!played && now - lastMediaServerSyncAt < 30_000) return;
        lastMediaServerSyncAt = now;
        void (async () => {
          const caps = ['nativeProgress', 'nativeWatched'];
          const plan = await mediaServerSyncPlan(caps, true).catch(() => null);
          if (!plan || !(plan.serverProgress || plan.serverWatched)) return;
          const serverUserId = sync.serverUserId || sync.server.userId || 'default';
          const binding = {
            bindingId: sync.bindingId,
            memberId: 'local',
            serverId: sync.server.id,
            serverUserId,
          };
          const report = {
            eventId: `${sync.bindingId}|${sync.itemId}|${now}`,
            bindingId: sync.bindingId,
            memberId: 'local',
            serverId: sync.server.id,
            serverUserId,
            itemId: sync.itemId,
            positionMs,
            played,
            reportedAtMs: now,
            origin: 'local',
            // v3.08：后端按 media_server_item_identity 校验地址解析出的 itemId，
            // 代理/改写 URL 身份不明时直接拒绝，绝不把进度写到错误条目。
            mediaUrl: currentPlayUrl || '',
          };
          const queued = await mediaServerSyncEnqueue({
            report, binding, enabled: true, capabilities: caps,
          }).catch(() => false);
          if (queued) {
            await mediaServerSyncFlush({
              server: sync.server, serverUserId, binding,
            }).catch(() => null);
          }
        })();
      },
      url: currentPlayUrl,
      vod: currentVod,
      settings: store.state?.settings,
      episodes: currentEpisodes,
      headers: currentPlayHeaders,
      // 多清晰度切换（对齐上游 EpisodeQualities.options）：按标签去重，当前清晰度优先。
      qualities: (() => {
        if (!currentQualities) return undefined;
        const current = { url: currentPlayUrl, qualityLabel: currentQualityLabel } as import('./api').PlayResult;
        return currentQualities.options(current).map((q) => ({
          url: q.url,
          label: q.qualityLabel || '默认',
          headers: q.headers,
        }));
      })(),
      qualityLabel: currentQualityLabel,
      onQualityChange: (index: number) => {
        if (!currentQualities) return;
        const current = { url: currentPlayUrl, qualityLabel: currentQualityLabel } as import('./api').PlayResult;
        const options = currentQualities.options(current);
        const target = options[index];
        if (!target || target.url === currentPlayUrl) { showToast('已是当前清晰度'); return; }
        // 记住续播进度，用新地址重进播放器（对齐上游切换清晰度保留播放位置）。
        // 保留整组清晰度，切过去后仍可再切回；地址已是直链，skipResolve 避免二次解析。
        pendingQualities = currentQualities;
        const old = app.querySelector<HTMLElement>('#page-player') as (HTMLElement & { _cleanup?: () => void }) | null;
        old?._cleanup?.();
        void mpv.getProperty('time-pos').then((v) => {
          pendingResumeAt = Math.max(0, Number(v) || 0);
          void mpv.destroy().catch(() => {});
          void doEnterPlayer(currentTitle, target.url, false, target.headers, true);
        }).catch(() => {
          pendingResumeAt = 0;
          void mpv.destroy().catch(() => {});
          void doEnterPlayer(currentTitle, target.url, false, target.headers, true);
        });
      },
      resumeAt: pendingResumeAt,
      resumeRatio: pendingResumeAt > 0 ? 0 : crossSourceResumeRatio(currentTitle, currentVod?.id || currentTitle),
      live: currentLive ?? undefined,
      // 蜘蛛直播站点（虎牙/斗鱼等）：无 LivePlayerInfo 但必须屏蔽外部播放器跳转。
      liveSite: currentLiveSitePlay || undefined,
      workKey,
      savedRate: (store.state?.perTitleRates ?? {})[workKey],
      savedSubShift: (store.state?.subtitleShifts ?? {})[workKey],
      bookmarks: (store.state?.bookmarks ?? []).filter((b) => b.workKey === workKey),
      // 片头片尾跳过（对齐上游 skip_segments.dart）：资源级 key = 源 key|影片 id。
      // 媒体服务器时间轴只注入通过区间校验的可靠片头/片尾，且不覆盖用户手设记录。
      skipSegments: (() => {
        const map = { ...(store.state?.skipSegments ?? {}) };
        const msSkip = pendingMediaServerSkip;
        pendingMediaServerSkip = undefined;
        if (msSkip && (msSkip.intro > 0 || msSkip.outro > 0)) {
          map[`${siteKeyOf(currentVod?.source) || currentVod?.source || ''}|${workKey}|media-server`] = {
            intro: msSkip.intro, outro: msSkip.outro, at: Date.now(), from: '媒体服务器时间轴',
          };
        }
        return map;
      })(),
      skipResourceKey: `${siteKeyOf(currentVod?.source) || currentVod?.source || ''}|${workKey}`,
      onSaveSkip: (intro: number, outro: number, label: string) => {
        const resource = `${siteKeyOf(currentVod?.source) || currentVod?.source || ''}|${workKey}`;
        void saveSkipSegment(resource, label, intro, outro, label).then((next) => {
          store.state = next;
          store.emit();
        }).catch(() => showToast('片头片尾设置保存失败'));
      },
      // 播放器「详情」悬浮层（对齐上游 overlayMetrics / overlayVisible / overlayFontSize）。
      overlayMetrics: store.state?.settings?.overlayMetrics,
      liveOverlayMetrics: store.state?.settings?.liveOverlayMetrics,
      overlayVisible: store.state?.settings?.overlayVisible,
      overlayFontSize: store.state?.settings?.overlayFontSize,
      onSaveOverlay: (patch: {
        overlayMetrics?: string[];
        liveOverlayMetrics?: string[];
        overlayVisible: boolean;
        overlayFontSize: number;
      }) => {
        const s = store.state?.settings ?? {} as AppSettings;
        void store.patch({ settings: { ...s, ...patch } });
      },
      onBack: async () => { await sendFlowProgress(); goBack(); },
      onFlow: () => { void openFlowDialog(); },
      onPlayNext: (idx: number) => playEpisode(idx),
      onReload,
      onSlowSwitch,
      onBufferRetry,
      sidecars: currentSidecars,
      onAutoLineSwitch: (resumeAt: number) => switchToNextLine(resumeAt),
      memberId: store.state?.activeViewerId || 'viewer-default',
      episodeName: currentEpisodes[Math.max(0, currentEpisodes.findIndex((e) => e.url === currentPlayUrl))]?.name ?? currentTitle,
      episodeIndex: Math.max(0, currentEpisodes.findIndex((e) => e.url === currentPlayUrl)),
      versionId: '',
      subscriptionKey: 'default',
      sourceKey: siteKeyOf(currentVod?.source) || '',
      vodId: currentVod?.id || '',
      incognito: store.state?.settings?.incognito ?? false,
      onSaveBookmark: (positionMs: number, label: string, episodeName: string) => {
        const bm = {
          id: `bm-${Date.now().toString(16)}`, workKey, title: currentTitle,
          episodeName: episodeName || currentTitle, positionMs, label, createdAt: Date.now(),
        };
        // 对齐上游 VideoBookmarkStore：按作品/集/位置去重并排序。
        void assistantBookmarksDedupe([...(store.state?.bookmarks ?? []), bm], 200)
          .then((items) => void store.patch({ bookmarks: items }))
          .catch(() => void store.patch({ bookmarks: [...(store.state?.bookmarks ?? []), bm] }));
      },
      onRenameBookmark: (id: string, label: string) => {
        const next = (store.state?.bookmarks ?? []).map((b) => b.id === id ? { ...b, label } : b);
        void store.patch({ bookmarks: next });
      },
      onSaveRate: (rate: number) => {
        void assistantSeriesSpeed(rate).then((safe) => {
          void store.patch({ perTitleRates: { ...(store.state?.perTitleRates ?? {}), [workKey]: safe } });
        });
      },
      onSaveSubShift: (sec: number) => {
        void store.patch({ subtitleShifts: { ...(store.state?.subtitleShifts ?? {}), [workKey]: sec } });
      },
      onViewingEvent: (activeMs: number) => {
        if (activeMs <= 0) return;
        const now = Date.now();
        const memberId = store.state?.activeViewerId || 'viewer-default';
        const ev = buildViewingEvent({
          memberId,
          profileId: 'default',
          workId: workKey,
          workTitle: currentTitle,
          episodeId: currentEpisodes[Math.max(0, currentEpisodes.findIndex((e) => e.url === currentPlayUrl))]?.name ?? '',
          startedAtMs: now - activeMs,
          endedAtMs: now,
          activeMs,
          incognito: store.state?.settings?.incognito ?? false,
          source: 'player',
        });
        if (!ev) return;
        // 对齐上游 viewing_event_store.dart：按 id 去重追加、累计快照不回退、白名单不含地址/凭据。
        const current = {
          version: 1,
          events: (store.state?.viewingEvents ?? []).map((e) => ({
            ...e,
            endedAtMs: e.endedAtMs ?? e.startedAtMs + e.activeMs,
          })),
        };
        void appendViewingEvents(current, [ev], memberId).then((r) => {
          void store.patch({ viewingEvents: r.state.events });
        }).catch(() => {
          void store.patch({ viewingEvents: [...current.events, ev] });
        });
      },
      onScreenshot: () => { /* mpv 已落盘到应用数据目录，截图路径可在日志查看 */ },
      initialVolume: store.state?.settings?.volume ?? 100,
      onVolumeChange: (v: number) => {
        const cur = store.state?.settings ?? ({} as AppSettings);
        if (Math.abs((cur.volume ?? 100) - v) < 0.5) return;
        void store.patch({ settings: { ...cur, volume: v } });
      },
      onPerformance: () => { /* 性能样本已由 recentPlaybackPerformance() 汇总，设置页可查看 */ },
      onDownload: (url: string, title: string, headers: Record<string, string>) => {
        // 同一分集复用稳定 id 才能续传（对齐上游 download_identity）。
        // id 必须是纯 ASCII：Rust 侧会把非 ASCII 文件名压成 '_'，中文标题会互相冲突。
        // 用「同标题」查已有任务复用其 id；没有则生成随机 ASCII id。
        const records = store.state?.downloadRecords ?? [];
        const existing = records.find((r) => r.title === title);
        const dlId = existing?.id ?? `dl-${Date.now().toString(16)}-${Math.random().toString(36).slice(2, 8)}`;
        const rec = {
          id: dlId, title, url, headers,
          status: existing?.status === 'paused' || existing?.status === 'cancelled' ? 'paused' : 'queued',
          size: existing?.size ?? 0, totalBytes: existing?.totalBytes ?? 0,
          progress: existing?.progress ?? 0, createdAt: existing?.createdAt ?? Date.now(),
        };
        const next = existing
          ? records.map((r) => (r.id === dlId ? rec : r))
          : [rec, ...records];
        void store.patch({ downloadRecords: next }).then(() => {
          void downloadResume(dlId, url, title, headers).catch(() => {});
        });
      },
    };
    // 续播起点只消费一次。
    pendingResumeAt = 0;
    host.innerHTML = renderPlayer(playerCtx);
    await bindPlayer(host, playerCtx);
    return;
  }

  if (overlay === 'detail') {
    const blockedLines = store.state?.sourceQuality?.blockedLines ?? [];
    host.innerHTML = renderDetail(currentTitle, currentVod, blockedLines);
    const sTmdb = store.state?.settings;
    if (sTmdb && (sTmdb.tmdbApiKey || sTmdb.tmdbReadToken)) {
      void applyTmdbBackdrop(currentTitle, currentVod?.year ?? '');
    }
    bindDetail(
      host,
      (url) => openPlayer(currentTitle, url),
      () => goBack(),
      async () => {
        if (!currentVod) return;
        await toggleFavorite(currentVod);
        await store.init();
        showToast('收藏状态已更新');
      },
      currentVod,
      blockedLines,
      (key) => {
        const q = store.state?.sourceQuality ?? { preferQuality: 'auto', strictQualityFilter: false, blockedSources: [], blockedLines: [] };
        const set = new Set(q.blockedLines ?? []);
        const wasBlocked = set.has(key);
        if (wasBlocked) set.delete(key); else set.add(key);
        void store.patch({ sourceQuality: { ...q, blockedLines: [...set] } }).then(() => {
          showToast(wasBlocked ? '已恢复该线路' : '已屏蔽该线路，可在追剧中心 → 线路恢复');
          void renderTab();
        });
      },
      (text) => {
        if (!text.trim()) { showToast('暂无可分享的内容'); return; }
        void navigator.clipboard.writeText(text)
          .then(() => showToast('影片信息已复制到剪贴板'))
          .catch(() => showToast('复制失败，请检查剪贴板权限'));
      },
      (title) => requestSearch(title),
    );
    host.querySelectorAll<HTMLButtonElement>('[data-actor]').forEach((btn) => {
      btn.addEventListener('click', () => requestSearch(btn.dataset.actor ?? ''));
    });
    return;
  }

  switch (currentTab) {
    case 'home': {
      // 新用户默认选中第一个站点，避免聚合抓全部站点导致卡死（对齐上游 activeSite）。
      ensureDefaultSite();
      const siteNames = availableSiteNames();
      const generation = ++homeGeneration;
      // 返回主页：本次只读缓存，不后台重新抓站点（用户要求返回不刷新主页站点）。
      // 读取一次即清除，不影响之后主动切 Tab/下拉刷新触发的正常刷新。
      const skipSiteRefresh = suppressHomeSiteRefresh;
      suppressHomeSiteRefresh = false;
      // 返回主页：直接用离开前的渲染快照复原，零网络、零闪动、不丢分类/分页状态。
      // 这是「返回不刷新主页站点」的确定性修复：单站点/分类视图的 fetchHome 带 site_key
      // 不写磁盘缓存，原来只靠 fetchHomeCached 的抑制路径在这些场景必然失效；
      // 快照则无论缓存命中与否都能完整复原用户离开前的视图。
      if (skipSiteRefresh && homeRenderSnapshot) {
        paintHome(host, homeRenderSnapshot.list, false, homeRenderSnapshot.siteName);
        break;
      }
      // 冷启动秒开：先读上次缓存立即显示，再后台静默刷新，避免长时间停在加载态。
      let cached: VodList | null = null;
      try {
        cached = await fetchHomeCached();
      } catch {
        // 预览环境忽略
      }
      // 关键：await 期间用户可能已切到设置/其它 Tab。若 generation 变了或不再是
      // 首页，必须立即放弃，否则旧 renderTab 恢复后会 paintHome 把新页面覆盖成主页
      // （用户反馈「点设置却跳回主页」的根因）。
      if (currentTab !== 'home' || overlay !== 'none' || generation !== homeGeneration) return;
      // 命中缓存即秒开：缓存是全站聚合数据，本地按当前分类过滤即可，不再因为
      // activeSiteKey 有值就放弃缓存、每次冷启动都重新起 JVM 抓 7 秒（用户反馈「加载慢」）。
      if (cached?.list.length) {
        homeAllList = cached;
        activeCategoryId = null;
        paintHome(host, filteredHome(cached, activeCategoryId), false, currentSiteDisplayName());
        // 后台刷新：仅当缓存较旧（>5 分钟）才做。缓存很新时重复抓 98 站点
        // 会持续占用蜘蛛线程、把 WebView 拖卡，表现为点击无反应。
        let age: number | null = null;
        try {
          age = await homeCacheAge();
        } catch {
          // 预览环境忽略
        }
        if (currentTab !== 'home' || overlay !== 'none' || generation !== homeGeneration) return;
        if (skipSiteRefresh) {
          // 返回主页：仅展示缓存，不重新抓站点、不显示「正在更新」提示。
          break;
        }
        if (age === null || age > 300) {
          // 缓存已秒开，后台静默刷新期间显示轻量「正在更新…」提示，让用户知道
          // 内容在刷新；刷新完成/失败立即移除（用户要求保留加载提示但不要常驻）。
          showHomeUpdating(host, currentSiteDisplayName() ?? '当前站点');
          void fetchHome(activeSiteKey)
            .then((fresh) => {
              hideHomeUpdating(host);
              if (currentTab !== 'home' || overlay !== 'none' || generation !== homeGeneration) return;
              if (!fresh.list.length) return;
              homeAllList = fresh;
              paintHome(host, filteredHome(fresh, activeCategoryId), false, currentSiteDisplayName());
            })
            .catch(() => { hideHomeUpdating(host); });
        }
        break;
      }

      // 无缓存：显示加载态，等待首次加载完成。
      if (currentTab !== 'home' || overlay !== 'none' || generation !== homeGeneration) return;
      if (siteNames.length || activeSiteKey) {
        host.innerHTML = renderHome([], [], siteNames, {
          loading: true,
          activeSiteName: currentSiteDisplayName(),
          showQuote: store.state?.settings?.immersiveSubtitleCycle !== false,
        });
      }
      let list: VodList = { list: [], categories: [], page: 1, pageCount: 1 };
      try {
        // 已选中站点则只抓该站点，避免一次并发抓全部站点导致卡顿。
        list = await fetchHome(activeSiteKey, null, 1);
      } catch {
        // 预览环境忽略
      }
      // 同上：await fetchHome 可能耗时数秒，期间若已切走则不能再覆盖页面。
      if (currentTab !== 'home' || overlay !== 'none' || generation !== homeGeneration) return;
      homeAllList = list;
      activeCategoryId = null;
      paintHome(host, list, false, currentSiteDisplayName());
      break;
    }
    case 'search':
      // v2.72：家庭门禁 —— 当前成员禁用搜索时不展示搜索入口（对齐上游 FamilySurface.search）。
      if (familyVerdict('search') === 'searchDisabled') {
        host.innerHTML = imShell(`<div class="page" id="page-search"><div class="search-head">
          <div class="search-head__title">搜索</div><div class="search-head__hint">当前家庭成员未开启搜索</div></div>
          <div class="empty empty--guide"><div class="empty__icon">${icons.search}</div>
            <div class="empty__title">搜索已被家长限制</div>
            <div class="empty__msg">请切换到允许搜索的家庭成员，或在「追剧中心 → 成员」中开启搜索权限</div></div>
        </div>`, 'search');
        break;
      }
      // 本地联想源：观看历史 + 收藏（对齐上游 search_page.dart _localSuggestions）
      const localSources = [
        ...memberHistory(store.state).map((h) => ({ title: h.title, kind: 'history' as const })),
        ...memberFavorites(store.state).map((f) => ({ title: f.title, kind: 'favorite' as const })),
      ].filter((x, i, arr) => arr.findIndex((y) => y.title === x.title) === i);
      host.innerHTML = imShell(renderSearch(
        store.state?.searchHistory ?? [],
        (store.state?.siteConfigs ?? []).filter((s) => s.enabled !== false).length,
        localSources,
      ), 'search');
      bindSearch(host, {
        openDetail: (vod) => openDetail(vod.id, vod.name, vod),
        filterVods: (list) => {
          const cfg = currentContentFilter();
          return filterActive(cfg) ? list.filter((v) => !blocksVod(cfg, v)) : list;
        },
        onSearch: async (keyword) => {
          await recordSearch(keyword);
          await store.init();
        },
        onClearHistory: async () => {
          await clearSearchHistory();
          await store.init();
          void renderTab();
        },
      });
      break;
    case 'live':
      host.innerHTML = imShell(renderLive(store.state), 'live');
      bindLive(host, {
        onImport: () =>
          renderTextImportDialog(
            '导入直播源',
            '粘贴 TXT（名称,URL）或 M3U 内容。本项目不内置任何直播源。',
            '直播订阅内容',
            importLive,
            (count) => {
              void renderTab();
              showToast(`已导入 ${count} 个频道`);
            },
          ),
        onPlay: (title, url, channels, sourceName) => {
          // 对齐上游 open_player.dart：点频道直接进直播播放器（LivePlayerPage），
          // 不再经过「开始播放」中间页。频道 UA/Referer 从索引取回，换台/线路菜单
          // 用当前展开的整份频道列表。
          const list = channels?.length ? channels : store.state?.liveChannels ?? [];
          rememberLiveChannels(list);
          const ch = liveChannelIndex.get(url) ?? list.find((c) => c.url === url);
          void enterLivePlayer(title, url, ch?.ua, ch?.referer, ch?.origin, sourceName, list);
        },
        onFetch: async (url) => fetchLiveSubscriptionCached(url),
        onRefresh: () => { liveSubscriptionCache.clear(); void renderTab(); },
        onExport: () => renderLiveExportDialog(),
        isFavorite: (key) => (store.state?.liveFavorites ?? []).includes(key),
        onToggleFavorite: async (key) => {
          const added = await toggleLiveFavorite(key);
          await store.init();
          showToast(added ? '已收藏频道' : '已取消收藏');
          return added;
        },
        // 直播节目单 + 回看（对齐上游 live/epg_service.dart + live/catchup.dart）
        epgConfigured: !!store.state?.settings?.epgUrl,
        onEpg: async (channel) => {
          const url = store.state?.settings?.epgUrl ?? '';
          if (!url) return [];
          void refreshLiveEpg(true);
          return epgFetch(url, channel.name);
        },
      }, store.state);
      break;
    case 'library':
      host.innerHTML = imShell(renderLibrary(store.state, libraryTab), 'library');
      bindLibrary(host, {
        onTab: (tab) => {
          libraryTab = tab;
          void renderTab();
        },
        onOpen: (id, title) => openLibraryEntry(id, title, libraryTab === 'history'),
        onCleared: () => void renderTab(),
        onOpenFollow: () => openSecondary({ kind: 'follow', view: 'works' }),
        onClearAll: () => {
          renderConfirmDialog('清空收藏', '清空后不可恢复，确定吗？', () => {
            void store.patch({ favorites: [] }).then(() => {
              showToast('收藏已清空');
              void renderTab();
            });
          });
        },
        // 单条删除修复：历史走 removeHistory（带墓碑防复活），收藏走取消收藏；
        // 此前「✕」错误地调用 clearHistory() 把整张历史表清空。
        onDelete: async (id) => {
          if (libraryTab === 'favorites') {
            const fav = memberFavorites(store.state).find((f) => f.id === id);
            if (fav) await toggleFavorite({ id: fav.id, name: fav.title, cover: fav.cover } as Vod);
          } else {
            await removeHistory(id);
          }
          showToast(libraryTab === 'favorites' ? '已取消收藏' : '已删除该条历史');
        },
      });
      break;
    case 'features':
      host.innerHTML = imShell(renderFeatures({ settings: store.state?.settings }), 'feature');
      bindFeatures(host, {
        settings: store.state?.settings,
        onOpenUrl: (url, title, sidecars) => openPlayer(title, url, sidecars),
        onSetting: async (key, value) => {
          if (key === 'flowReceiveEnabled') {
            await lanSetReceiveEnabled(Boolean(value));
            showToast(value ? '设备流转接收已开启，本机可在局域网被发现' : '设备流转接收已关闭');
            return;
          }
          const s = store.state?.settings ?? ({} as AppSettings);
          await store.patch({ settings: { ...s, [key]: value } });
        },
        onBossKey: async (value) => {
          const s = store.state?.settings ?? ({} as AppSettings);
          await store.patch({ settings: { ...s, bossKey: value } });
        },
        onFilterConfig: async (keywords, passwordHash) => {
          const s = store.state?.settings ?? ({} as AppSettings);
          await store.patch({ settings: { ...s, contentFilterKeywords: keywords, contentFilterPasswordHash: passwordHash } });
          void renderTab();
        },
        onFilterToggle: async (enabled) => {
          const s = store.state?.settings ?? ({} as AppSettings);
          await store.patch({ settings: { ...s, contentFilterEnabled: enabled } });
          void renderTab();
        },
        getNowPlaying: nowPlayingForParty,
        onSyncplayRemote: applySyncplayRemote,
      });
      break;
    case 'settings': {
      const siteConfigs = store.state?.siteConfigs ?? [];
      const st = store.state;
      const activeSite = siteConfigs.find((s) => s.enabled !== false);
      const netdisks = st?.netdisks ?? [];
      const loggedDisks = netdisks.filter((a) => a.cookie || a.token || a.session).map((a) => a.nickname || a.provider);
      const liveChannels = st?.liveChannels ?? [];
      const subName = st?.spiderUrl
        ? (() => { try { return new URL(st.spiderUrl!).hostname; } catch { return st.spiderUrl!; } })()
        : (siteConfigs[0]?.name ?? '');
      const subscriptions = (st?.spiderUrl || siteConfigs.length) ? [{
        name: subName || '我的订阅',
        url: st?.spiderUrl ?? '',
        siteCount: siteConfigs.length,
        liveCount: liveChannels.length,
        usableCount: siteConfigs.filter((s) => s.enabled !== false).length,
        refreshedAt: settingsRefreshAt,
      }] : [];
      host.innerHTML = imShell(renderSettings(store.state?.settings, resolveThemeMode(), viewMode, {
        page: settingsPage,
        siteCount: siteConfigs.length,
        usableSiteCount: siteConfigs.filter((s) => s.enabled !== false).length,
        profileName: subName,
        activeSiteName: activeSite?.name,
        activeSiteKind: activeSite?.api?.includes('spider') || activeSite?.api?.includes('jar') ? 'JAR' : 'CMS',
        liveCount: liveChannels.length,
        historyCount: memberHistory(st).length,
        favoriteCount: memberFavorites(st).length,
        searchCount: st?.searchHistory?.length ?? 0,
        netdiskSummary: loggedDisks.length ? `${loggedDisks.join(' / ')} 已登录` : '夸克网盘 / 百度网盘 未登录',
        liveUaSummary: (() => {
          const p = st?.settings?.liveUaPolicy;
          const legacy = st?.settings?.liveUserAgent?.trim();
          const hasDefault = !!p?.defaultUa?.trim() || (!p?.rules?.length && !!legacy);
          const count = p?.rules?.length ?? 0;
          if (!hasDefault && !count) return '未配置；留空即自动探测（已知服务用其指定 UA，其余 okhttp/3.12.0）';
          return [hasDefault ? '默认 UA 已设置' : '', count ? `接口例外 ${count} 条` : ''].filter(Boolean).join(' · ');
        })(),
        webdavCount: st?.webdavs?.length ?? 0,
        bossKeyLabel: st?.settings?.bossKey ? '已设置' : '未设置',
        windowSizeLabel: savedWindowSize ? `已记住 ${savedWindowSize.width}×${savedWindowSize.height}；下次启动按此尺寸打开` : '未记住；启动时按显示器比例自动计算',
        auditCount: lastSourceHealth.filter((h) => h.ok).length || siteConfigs.filter((s) => s.enabled !== false).length,
        coolingCount: lastSourceHealth.filter((h) => !h.ok).length,
        subscriptions,
        sites: siteConfigs,
        liveChannels,
        sourceHealth: lastSourceHealth,
        isFavoriteSite,
        kazumiCount: kazumiRules().length,
        tmdbLabel: tmdbLabel(st?.settings?.tmdbApiKey, st?.settings?.tmdbReadToken),
      }), 'setting');
      bindSettings(host, {
        page: settingsPage,
        onPage: (page) => { settingsPage = page; void renderTab(); },
        siteCount: siteConfigs.length,
        usableSiteCount: siteConfigs.filter((s) => s.enabled !== false).length,
        onFeature: (feature) => openFeatureFromSettings(feature),
        onImport: () => renderImportDialog(() => { homeCategoryCache.clear(); void renderTab(); }),
        onViewMode: () => setViewMode(viewMode === 'phone' ? 'immersive' : 'phone'),
        onTheme: async () => {
          // 关于页主题快捷开关：按当前生效主题取反，并同步 settings.themeMode，
          // 避免 render() 用旧 themeMode 覆盖回原主题。
          const next = resolveThemeMode() === 'dark' ? 'light' : 'dark';
          const prev = store.state?.settings ?? ({} as AppSettings);
          await store.patch({ theme: next, settings: { ...prev, themeMode: next } as AppSettings });
          applyTheme();
          void renderTab();
        },
        onBackupExport: async () => {
          try {
            const json = await exportBackup();
            renderBackupDialog(json);
          } catch (e) {
            showToast(`导出失败：${String(e)}`);
          }
        },
        onMergeExport: () => openMergeExportDialog(),
        onLogView: () => renderLogDialog(),
        onLogDir: async () => {
          try {
            await openLogDir();
          } catch (e) {
            showToast(`打开日志目录失败：${String(e)}`);
          }
        },
        onLogExport: async () => {
          try {
            const path = await exportLogs();
            showToast(`日志已导出：${path}`);
          } catch (e) {
            showToast(`导出日志失败：${String(e)}`);
          }
        },
        onBackupImport: () => renderBackupImportDialog(),
        onSiteCheck: () => openAuditDialog(),
        onTombstone: () => showToast('墓碑源管理：在订阅中维护'),
        onAbout: () => renderAboutDialog(),
        onSetting: async (key, value) => {
          if (key === 'flowReceiveEnabled') {
            await lanSetReceiveEnabled(Boolean(value));
            showToast(value ? '设备流转接收已开启，本机可在局域网被发现' : '设备流转接收已关闭');
            return;
          }
          if (value === '') {
            // 值类型项：弹窗选择（历史保留条数）或循环切换
            if (key === 'historyLimit') {
              renderChoiceDialog('历史保留条数', '超出后按更新时间淘汰最旧记录（30-500）',
                ['30', '50', '100', '200', '300', '500'], String(store.state?.settings?.historyLimit ?? 200),
                (v) => { void store.patch({ settings: { ...(store.state?.settings ?? {} as AppSettings), historyLimit: Number(v) } }).then(() => void renderTab()); });
              return;
            }
            if (key === 'holdToSpeedRate') {
              const labels = HOLD_RATE_CHOICES.map(holdRateLabel);
              renderChoiceDialog('长按快进倍率', '播放时长按画面临时加速，松开恢复原倍速（默认 1.5×）',
                labels, holdRateLabel(normalizeHoldRate(store.state?.settings?.holdToSpeedRate)),
                (v) => {
                  const rate = HOLD_RATE_CHOICES[labels.indexOf(v)];
                  void store.patch({ settings: { ...(store.state?.settings ?? {} as AppSettings), holdToSpeedRate: rate } }).then(() => void renderTab());
                });
              return;
            }
            if (key === 'preferQuality') {
              const labels = ['自动', '优先 1080P', '优先 4K'];
              const values = ['auto', 'high1080', 'uhd4k'];
              const cur = values.indexOf(store.state?.settings?.preferQuality ?? 'auto');
              renderChoiceDialog('画质偏好', '按画质偏好与近期线路表现选源；具体屏蔽在追剧中心 → 线路里管理',
                labels, labels[cur < 0 ? 0 : cur],
                (v) => {
                  const quality = values[labels.indexOf(v)];
                  const sq = store.state?.sourceQuality ?? { preferQuality: 'auto', strictQualityFilter: false, blockedSources: [], blockedLines: [] };
                  void store.patch({
                    settings: { ...(store.state?.settings ?? {} as AppSettings), preferQuality: quality },
                    sourceQuality: { ...sq, preferQuality: quality },
                  }).then(() => void renderTab());
                });
              return;
            }
            const s = store.state?.settings;
            if (!s) return;
            const next = { ...s } as unknown as Record<string, boolean | string | number>;
            const cur = next[key as string];
            if (key === 'homeColumns' || key === 'homeCoverCount') {
              // 0 = 自动，4-8 = 固定列数（对齐上游 homeColumns，修复旧版 1/2/3 无效值）。
              const opts = [0, 4, 5, 6, 7, 8];
              const picked = opts[(Math.max(0, opts.indexOf(Number(cur))) + 1) % opts.length];
              next.homeColumns = picked;
              next.homeCoverCount = picked === 0 ? 'auto' : String(picked);
            }
            else if (key === 'accentIndex') next[key] = ((Number(cur) % 5) + 1) as number;
            else if (key === 'immersiveLineWrap') {
              const opts = ['自动', '4', '6', '8'];
              next[key] = opts[(opts.indexOf(String(cur)) + 1) % opts.length];
            } else if (key === 'bufferMinSec') next[key] = Number(cur) >= 5 ? 0.5 : Number(cur) + 0.5;
            else if (key === 'bufferMaxSec') next[key] = Number(cur) >= 60 ? 5 : Number(cur) + 5;
            else if (key === 'defaultRate') next[key] = Number(cur) >= 2 ? 0.75 : Number(cur) + 0.25;
            else if (key === 'aspectRatio') {
              const opts = ['适应（保持比例）', '填充', '拉伸', '16:9', '4:3', '默认'];
              next[key] = opts[(opts.indexOf(String(cur)) + 1) % opts.length];
            } else if (key === 'danmakuSize') next[key] = Number(cur) >= 1.5 ? 0.5 : Number(cur) + 0.25;
            else if (key === 'danmakuOpacity') next[key] = Number(cur) >= 1 ? 0.3 : Number(cur) + 0.1;
            else if (key === 'player') next[key] = 'libmpv';
            await store.patch({ settings: next as unknown as AppSettings });
          } else {
            const s = store.state?.settings ?? ({} as AppSettings);
            const patch: Partial<AppSettings> = { ...s, [key]: value } as Partial<AppSettings>;
            // 下载后端与磁力优先云盘保持同一语义（对齐上游设置口径，避免空头文案）
            if (key === 'downloadBackend') {
              patch.downloadBackend = String(value) === 'thunder' ? 'thunder' : 'aria2';
              patch.magnetPreferThunder = patch.downloadBackend === 'thunder';
            } else if (key === 'magnetPreferThunder') {
              patch.magnetPreferThunder = Boolean(value);
              patch.downloadBackend = patch.magnetPreferThunder ? 'thunder' : 'aria2';
            }
            // 主题模式分段：跟随系统/浅色/深色 → 同步 AppState.theme
            if (key === 'themeMode') {
              const mode = String(value);
              if (mode === 'dark') patch.themeMode = 'dark';
              else if (mode === 'light') patch.themeMode = 'light';
              else patch.themeMode = 'system';
            }
            await store.patch({ settings: patch as AppSettings });
            // 主题模式 → 统一经 applyTheme 落地（system 跟随系统外观）。
            // 不能只写 dataset.theme：切页面时 render() 会重算并覆盖。
            if (key === 'themeMode') applyTheme();
            if (key === 'accentIndex') applyAccent();
            if (key === 'immersiveMode') setViewMode(value ? 'immersive' : 'phone');
          }
          void renderTab();
        },
        // ==== 内容与订阅：订阅 / 站点 / 直播源 明细操作 ====
        onRefreshSubscription: (url) => {
          const snapshot = captureSubscriptionSnapshot();
          settingsRefreshAt = new Date().toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit', hour12: false });
          renderTextImportDialog('刷新订阅', '粘贴订阅 URL 或 JSON 重新导入站点与直播源。', '订阅 URL / JSON',
            importSubscription, (count) => {
              recordSubHistory(url, count, snapshot);
              homeCategoryCache.clear();
              void renderTab();
              showToast(`订阅已刷新：${count} 条`);
            });
        },
        onEditSubscription: (url) => {
          renderPromptDialog('编辑订阅', '修改订阅地址，保存后请刷新订阅使其生效。', url, 'https://…/newwx.json',
            (v) => { void store.patch({ spiderUrl: v }).then(() => void renderTab()); showToast('订阅地址已保存'); });
        },
        onDeleteSubscription: () => {
          renderConfirmDialog('删除订阅', '将清空当前订阅地址（已导入的站点与直播源会保留），确定吗？', () => {
            void store.patch({ spiderUrl: '' }).then(() => void renderTab()); showToast('订阅地址已清除');
          });
        },
        onToggleSite: (key) => {
          const sites = [...(store.state?.siteConfigs ?? [])];
          const i = sites.findIndex((s) => s.key === key);
          if (i < 0) return;
          sites[i] = { ...sites[i], enabled: sites[i].enabled === false };
          void store.patch({ siteConfigs: sites }).then(() => void renderTab());
        },
        onDeleteSite: (key) => {
          renderConfirmDialog('删除站点', '从本地配置中移除该站点，确定吗？', () => {
            const sites = (store.state?.siteConfigs ?? []).filter((s) => s.key !== key);
            void store.patch({ siteConfigs: sites }).then(() => void renderTab());
          });
        },
        onEditSite: (key) => {
          const site = (store.state?.siteConfigs ?? []).find((s) => s.key === key);
          if (!site) return;
          renderSiteEditDialog(site, (next) => {
            const sites = (store.state?.siteConfigs ?? []).map((s) => s.key === key ? {
              ...s,
              name: String(next.name ?? s.name),
              api: String(next.api ?? s.api),
              siteType: typeof next.type === 'number' ? next.type : s.siteType,
              timeout: typeof next.timeout === 'number' ? next.timeout : s.timeout,
              jar: String(next.jar ?? ''),
              playUrl: String(next.playUrl ?? ''),
              click: String(next.click ?? ''),
              style: String(next.style ?? ''),
              ext: String(next.ext ?? ''),
            } : s);
            void store.patch({ siteConfigs: sites }).then(() => void renderTab());
          });
        },
        onDeleteLive: (idx) => {
          const i = Number(idx);
          renderConfirmDialog('删除直播源', '从本地配置中移除该直播源，确定吗？', () => {
            const lives = (store.state?.liveChannels ?? []).filter((_, n) => n !== i);
            void store.patch({ liveChannels: lives }).then(() => void renderTab());
          });
        },
        onEditLive: (idx) => {
          const i = Number(idx);
          const ch = (store.state?.liveChannels ?? [])[i];
          if (!ch) return;
          renderLiveEditDialog(ch, (next) => {
            const lives = (store.state?.liveChannels ?? []).map((c, n) => n === i ? {
              ...c,
              name: String(next.name ?? c.name),
              url: String(next.url ?? c.url),
              epg: String(next.epg ?? ''),
              epgTimeZone: String(next.epgTimeZone ?? ''),
              ua: String(next.ua ?? ''),
              catchupSource: String(next.catchupSource ?? ''),
            } : c);
            void store.patch({ liveChannels: lives }).then(() => void renderTab());
          });
        },
        onAudit: async () => {
          showToast('正在体检所有站点…');
          try {
            lastSourceHealth = await probeSites();
            void renderTab();
            showToast(`源审计完成：${lastSourceHealth.filter((h) => h.ok).length} 个可用源`);
          } catch (e) {
            showToast(`源审计失败：${String(e)}`);
          }
        },
        onRememberWindowSize: () => {
          void windowSaveSize().then(async () => {
            savedWindowSize = await windowGetSize().catch(() => null);
            showToast('当前窗口尺寸已记住，下次启动将以此尺寸打开');
            void renderTab();
          }).catch((e) => showToast(`记住窗口尺寸失败：${String(e)}`));
        },
        onResetWindowSize: () => {
          void windowResetSize().then(async () => {
            savedWindowSize = await windowGetSize().catch(() => null);
            showToast('已恢复默认窗口尺寸 1280×800');
            void renderTab();
          }).catch((e) => showToast(`恢复窗口尺寸失败：${String(e)}`));
        },
        onClearCache: () => renderConfirmDialog('清空播放缓存', '删除本机封面图缓存与边播磁盘缓存中的已知未保护条目，不影响收藏 / 历史 / 订阅、下载目录与固定/保留项，确定吗？', () => {
          void clearPlayCache().then((n) => showToast(`播放缓存已清空，删除 ${n} 个文件`))
            .catch((e) => showToast(`清空缓存失败：${String(e)}`));
        }),
        onStreamCacheInfo: () => void renderStreamCacheDialog(),
        onPickPlayer: () => {
          const cur = (store.state?.settings?.thirdPartyPlayer ?? '').trim();
          const kind = cur ? externalPlayerKind(cur) : 'custom';
          const kindLabel: Record<string, string> = { potplayer: 'PotPlayer', vlc: 'VLC', mpv: 'mpv', 'mpc-hc': 'MPC-HC', custom: '通用' };
          renderPromptDialog('自定义第三方播放器',
            `填写播放器 exe 的完整路径（留空则外部播放时用系统默认程序）。自动识别起播参数：当前${cur ? `识别为 ${kindLabel[kind]}` : '未设置'}。需先把「默认播放器」设为外部播放器才生效。`,
            cur, 'C:\\Path\\To\\Player.exe', (v) => {
              void store.patch({ settings: { ...(store.state?.settings ?? {} as AppSettings), thirdPartyPlayer: v.trim() } }).then(() => void renderTab());
            });
        },
        onOpenDownloadDir: () => {
          void openDownloadDir().catch((e) => showToast(`打开下载目录失败：${describeAppError(e).message}`));
        },
        onPickMagnetDir: () => {
          renderPromptDialog('磁力下载位置', '自定义磁力下载目录，留空则使用默认（应用数据目录/bt）。',
            store.state?.settings?.magnetDir ?? '', '留空 = 默认：应用数据目录/bt', (v) => {
              void store.patch({ settings: { ...(store.state?.settings ?? {} as AppSettings), magnetDir: v } }).then(() => void renderTab());
            });
        },
        onDownloadMpvExt: () => showMpvExtInstallDialog(
          (installed, tag) => {
            const s = store.state?.settings ?? ({} as AppSettings);
            void store.patch({ settings: { ...s, mpvExtInstalled: installed } }).then(() => void renderTab());
            showToast(installed ? `Yaozhi MPV 扩展已安装${tag ? `（${tag}）` : ''}` : '安装完成但未找到主程序');
          },
          (e) => showToast(`Yaozhi MPV 扩展安装失败：${e}`),
        ),
        onSpecialThanks: () => showSpecialThanksSheet((url) => { void openExternal(url).catch(() => {}); }),
        onCircuitReset: () => {
          void circuitReset().then(() => {
            showToast('熔断记录已全部重置');
            void renderTab();
          }).catch(() => showToast('重置失败'));
        },
      });
      // 源健康：异步填充真实熔断状态（设置页同步渲染后局部更新）。
      void paintCircuit(host);
      break;
    }
  }

}

/** 站点展示名 → 配置 key。Vod.source 是站点名，用它定位蜘蛛实例。 */
function siteKeyOf(source: string | null | undefined): string {
  if (!source) return '';
  const sites = store.state?.siteConfigs ?? [];
  return sites.find((s) => s.name === source)?.key ?? '';
}

/** 跨源续播：同标题、不同作品 ID 的历史进度比例（上游缺版本/片长元数据，按近似比例续播）。 */
function crossSourceResumeRatio(title: string, currentId: string): number {
  const s = store.state?.settings;
  if (!s?.crossSourceResume || s.incognito) return 0;
  const hit = memberHistory(store.state).find(
    (h) => h.title === title && h.id !== currentId && h.progress > .05 && h.progress < .95,
  );
  return hit?.progress ?? 0;
}

/** 取首条未屏蔽线路的选集；全部被屏蔽时退回第一条，保证仍能播。 */
function playableEpisodes(vod: Vod | null) {
  const blocked = store.state?.sourceQuality?.blockedLines ?? [];
  const lines = parseLines(vod);
  const usable = lines.find((l) => !blocked.includes(lineBlockKey(vod, l.name)));
  return usable?.episodes ?? lines[0]?.episodes ?? [];
}

function openDetail(id: string, title: string, vod: Vod | null = null) {
  // v3.00 / v3.11：TVBox 原生配置中心 action 与分类文件夹在进详情前分流
  // （对齐 models/vod.dart 与 ui/spider_action_opener.dart）。
  if (vodIsAction(vod?.action) || /配置|网页|登录|网盘|云盘|扫码|管理|排序|线路/.test(title)) {
    const key = siteKeyOf(vod?.source ?? '') || activeSiteKey || '';
    const site = (store.state?.siteConfigs ?? []).find((s) => s.key === key);
    const decision = decideSpiderAction({
      item: { id, name: title, pic: vod?.cover, remarks: vod?.remarks, action: vod?.action },
      site: { key, name: site?.name, api: site?.api },
    });
    if (decision.handled) {
      if (decision.kind === 'catWebsite' && decision.url) {
        // 猫源配置中心：直连 bundle 自己的 /website 页面，并把 default.db.json 的
        // 纯 cookie 型网盘凭据导回 App + 同步给蜘蛛壳。
        void catConfigImportCookies(decision.catId ?? '').then((r) => {
          const n = Object.keys(r.imported ?? {}).length;
          if (n) showToast(`已导回 ${n} 个猫源网盘凭据`);
        }).catch(() => {});
        void openExternal(decision.url).catch(() => showToast('无法打开猫源配置中心'));
        return;
      }
      if (decision.kind === 'web' && decision.url) {
        void openExternal(decision.url).catch(() => showToast('无法打开配置页面'));
        return;
      }
      if (decision.kind === 'action' && decision.action) {
        void spiderActionInvoke(key, decision.action).then((res) => {
          const kind = actionResultKind(res);
          if (kind === 'web') {
            void openExternal(res.web).catch(() => showToast('无法打开配置页面'));
          } else if (kind === 'url' && res.url) {
            void openExternal(res.url).catch(() => showToast(`操作已执行：${res.url}`));
          } else {
            showToast(res.text || '操作已执行');
          }
        }).catch((e) => showToast(`操作失败：${String(e)}`));
        return;
      }
    }
  }
  if (vodIsFolder(vod?.tag)) {
    const applyCategory = () => {
      const host = app.querySelector<HTMLElement>('#page-host');
      if (host) homeHandlers(host).onCategory(id);
      else { activeCategoryId = id || null; void renderTab(); }
    };
    if (overlay !== 'none' || currentTab !== 'home') {
      currentTab = 'home';
      overlay = 'none';
      activeCategoryId = id || null;
      void renderTab().then(applyCategory);
    } else {
      applyCategory();
    }
    return;
  }
  currentTitle = title;
  currentVod = vod ?? { id, name: title };
  currentEpisodes = playableEpisodes(currentVod);
  // 无痕模式：不记录观看历史（对齐上游 playerSettings.incognito）
  // 历史续播时不写 0 进度，避免覆盖正在续播的断点。
  if (!store.state?.settings?.incognito && !pendingHistoryResume) {
    void recordHistory(currentVod, 0).then(() => store.init());
  }
  if (overlay !== 'detail') pushHistory();
  overlay = 'detail';
  void renderTab();

  // 蜘蛛站点的首页/搜索结果通常不带选集，异步补一次 detailContent。
  // 历史条目可能只带 sourceKey（无站点名），用 fallback 兜底。
  const key = siteKeyOf(currentVod.source)
    || ((currentVod as Vod & { sourceKeyFallback?: string }).sourceKeyFallback ?? '');
  const hasEps = playableEpisodes(currentVod).length > 0;
  const consumeFollowResume = async () => {
    const target = pendingFollowEpisode;
    if (!target) return;
    pendingFollowEpisode = null;
    // v3.62：上游 episode_target.dart 的 Rust 1:1 实现作为权威定位，
    // 失败回退本地同口径解析；再按稳定集 token / url 精确匹配，数组下标仅作旧存档兜底。
    let idx = -1;
    try {
      const r = await V362UpstreamAssertionFixturesOpsHandle({
        op: 'resolveEpisodeTarget',
        episodes: currentEpisodes.map((e) => e.name),
        name: target.name ?? '',
        number: target.number ?? -1,
      });
      if (typeof r.index === 'number' && r.index >= 0) idx = r.index;
    } catch { /* 后端不可用时回退前端同口径解析 */ }
    if (idx < 0) idx = resolveEpisodeIndexForTarget({
      episodes: currentEpisodes,
      name: target.name,
      number: target.number,
    }) ?? -1;
    if (idx < 0 && target.key) {
      const wantedToken = canonicalEpisodeTokenForName(target.name ?? target.key);
      idx = currentEpisodes.findIndex((e) =>
        e.url === target.key
        || (!!wantedToken && canonicalEpisodeTokenForName(e.name) === wantedToken));
    }
    if (idx < 0 && !target.key && !target.name && target.index >= 0 && target.index < currentEpisodes.length) {
      idx = target.index;
    }
    if (idx >= 0) {
      const ep = currentEpisodes[idx];
      pendingResumeAt = Math.max(0, pendingResumeAt);
      void enterPlayer(ep.name || title, ep.url);
    } else {
      // 目标集暂未就绪（详情异步未带该集），停在详情页让用户手动选。
      showToast('未定位到续播集，请手动选择');
    }
  };
  // 历史续播安全判断（对齐上游 resolveHistoryResume）：刷新详情后按精确集身份定位，
  // 命中则复用 pendingFollowEpisode 续播；冲突/缺集/歧义/失效一律不猜集，停详情页提示。
  const consumeHistoryResume = (): boolean => {
    const hr = pendingHistoryResume;
    if (!hr) return false;
    pendingHistoryResume = null;
    const lines = parseLines(currentVod);
    const fresh = {
      type: (currentVod?.remarks ?? '') || '',
      flags: lines.map((l) => l.name),
      episodes: Object.fromEntries(lines.map((l) => [l.name, l.episodes.map((e) => ({ name: e.name, url: e.url }))])),
    };
    const decision = resolveHistoryResume({
      fresh,
      oldFlag: hr.flag,
      episodeName: hr.episodeName,
      rawUrl: hr.rawUrl,
    });
    if (!decision.playable) {
      showToast(decision.message || '未自动续播，请手动选择剧集');
      return true; // 已消费，不再走追剧续播。
    }
    const chosenLine = fresh.episodes[decision.flag] ?? [];
    const ep = chosenLine[decision.index];
    if (!ep) {
      showToast('未定位到续播集，请手动选择');
      return true;
    }
    // 精确身份续播查询（对齐上游 playback_progress.dart）：完播/近尾/时长不匹配必须从 0 起播，
    // 无痕模式不读取进度；不使用数组下标猜集。
    // 播放目标身份按上游 buildPlaybackTarget 推导：特辑 / 日期 / 明确集号 / 单片各自独立，
    // 不再把所有无集号条目一律猜成 S-E1。
    const targetIdentity = buildPlaybackTarget({
      episodeName: ep.name || '',
      episodeIndex: decision.index,
      totalEpisodes: chosenLine.length,
      sourceKey: currentVod?.source ?? hr.flag ?? '',
      vodId: currentVod?.id ?? '',
    });
    const query = {
      memberId: store.state?.activeViewerId || 'viewer-default',
      scopeKind: 'subscription',
      workId: `${currentVod?.source ?? hr.flag ?? ''}|${currentVod?.id ?? ''}`,
      episodeToken: targetIdentity.token,
      expectedDurationMs: hr.durationMs,
      allowRecord: !store.state?.settings?.incognito,
    };
    const identity = playbackProgressKey(query);
    const verdict = lookupPlaybackProgress(query, identity.key ? {
      [identity.key]: {
        key: identity.key,
        status: (hr.progress ?? 0) >= 0.99 ? 'watched' : 'watching',
        positionMs: Math.max(0, hr.resumeSec) * 1000,
        durationMs: hr.durationMs ?? 0,
        updatedAtMs: hr.updatedAt ?? 0,
      },
    } : {});
    pendingResumeAt = Math.max(0, verdict.positionMs / 1000);
    pendingFollowEpisode = { key: ep.url, index: -1, name: ep.name };
    void consumeFollowResume();
    return true;
  };
  if (key && !hasEps) {
    void fetchDetail(key, currentVod.id, currentVod)
      .then((full) => {
        if (overlay !== 'detail' || currentVod?.id !== full.id) return;
        currentVod = full;
        currentEpisodes = playableEpisodes(full);
        void renderTab();
        if (!consumeHistoryResume()) void consumeFollowResume();
      })
      .catch(() => { pendingFollowEpisode = null; pendingHistoryResume = null; });
  } else if (hasEps) {
    // 首页已带选集：直接消费续播目标。
    if (!consumeHistoryResume()) void consumeFollowResume();
  } else {
    // 无选集且无蜘蛛源：目标无法定位，留详情提示。
    pendingFollowEpisode = null;
    pendingHistoryResume = null;
  }
}

/** 判断是否为可直接播放的地址（http(s)/magnet/本地文件）。 */
function isDirectUrl(url: string): boolean {
  return /^(https?:\/\/|magnet:|\/|file:)/i.test(url);
}

/**
 * 进入播放器前的完整解析链（对齐上游）：
 *   playerContent → normalizeSpiderPlay → parses[] JSON 接口 / 网页嗅探。
 * VIP flags 与 parse=1 的线路都会进入解析引擎；解析失败保留原地址，
 * 避免点播完全无反应。
 */
/** 同一 url 的 enterPlayer 正在执行时不重复进入，避免两个 chunk 会话互相关闭。 */
const enteringPlayer = new Set<string>();

/** 设备流转：接收方退出播放后要回传进度的来源地址（对齐上游 FlowProgress）。 */
let flowOrigin: { baseUrl: string; progress: LanFlowProgress } | null = null;

/** 本地视频直接进播放器：不走蜘蛛解析（对齐上游 LocalMediaService 播放本地文件）。 */
async function enterLocalPlayer(
  path: string,
  title: string,
  siblings?: Array<{ name: string; url: string }>,
  sidecars?: string[],
) {
  if (!path.trim()) return;
  const settings = store.state?.settings ?? ({} as AppSettings);
  const localExternalStart = await externalPlayerStartSeconds(settings.player, path, (settings.thirdPartyPlayer ?? '').trim(), !!settings.incognito);
  if (localExternalStart !== null) {
    const exe = (settings.thirdPartyPlayer ?? '').trim();
    try {
      if (exe) {
        if (await launchExternalPlayer(exe, path, localExternalStart)) { showToast(`已在 ${externalPlayerDisplayName(exe)} 中打开`); return; }
      } else {
        await openExternal(path);
        showToast('已在系统默认播放器中打开');
        return;
      }
    } catch (e) {
      showToast(`外部播放器启动失败，已回退内置播放器：${String(e)}`);
    }
  }
  // 对齐上游 local_media_open_path.dart：还原 file URI / 中文百分号编码，
  // 避免 libmpv 把编码串当文件路径导致 `invalid or unsupported media`。
  const localPath = localMediaFilePath(path) ?? path;
  currentLive = null;
  currentLiveSitePlay = false;
  currentTitle = title || localPath.split(/[\\/]/).pop() || '本地视频';
  currentVod = null;
  currentEpisodes = (siblings?.length ? siblings : []).map((ep) => ({
    ...ep,
    url: localMediaFilePath(ep.url) ?? ep.url,
  }));
  currentPlayUrl = localPath;
  currentPlaySourceUrl = localPath;
  currentPlayHeaders = {};
  // 同目录随片字幕（对齐 upstream localSidecars）：只本次播放使用，不写历史。
  currentSidecars = (sidecars ?? []).map((name) => {
    const folder = localPath.split(/[\\/]/).slice(0, -1).join('/');
    return { name, url: localMediaFileUri(`${folder}/${name}`) };
  });
  pendingResumeAt = 0;
  if (overlay !== 'player') pushHistory();
  overlay = 'player';
  await renderTab();
}

async function enterPlayer(
  title: string,
  url: string,
  allowLogin = true,
  extraHeaders?: Record<string, string>,
  extraSidecars?: SubtitleSidecar[],
  extraSkip?: { intro: number; outro: number },
  sync?: MediaServerSyncContext | null,
) {
  // 任何非媒体服务器入口都会自动清空受控同步上下文，避免把进度写回上一次的服务器。
  currentMediaServerSync = sync ?? null;
  lastMediaServerSyncAt = 0;
  if (enteringPlayer.has(url)) return;
  enteringPlayer.add(url);
  try {
    await doEnterPlayer(title, url, allowLogin, extraHeaders, false, extraSidecars, extraSkip);
  } finally {
    enteringPlayer.delete(url);
  }
}

/** 磁力优先提交迅雷云盘离线下载（对齐上游 torrent_play.dart / xunlei_cloud.dart::openMagnet）。 */
async function tryMagnetCloudPlay(
  magnet: string,
  title: string,
): Promise<import('./api').PlayResult | null> {
  const s = store.state?.settings;
  const acc = store.state?.xunleiAccount;
  if (!(s?.downloadBackend === 'thunder' || s?.magnetPreferThunder) || !acc?.enabled || !acc.accessToken) return null;
  if (!/^magnet:/i.test(magnet)) return null;
  showToast('磁力已提交迅雷云盘离线下载，云端完成后将自动播放…');
  try {
    const cloud = await xunleiOpenMagnet(magnet, title);
    showToast(`迅雷云盘已完成：${cloud.fileName || cloud.title}`);
    return playResult({
      url: cloud.url,
      flag: 'xunlei-cloud',
      headers: cloud.headers ?? {},
      playable: true,
    });
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    showToast(`迅雷云盘离线下载失败：${msg}，已回退系统播放器`);
    return null;
  }
}

async function doEnterPlayer(
  title: string,
  url: string,
  allowLogin = true,
  extraHeaders?: Record<string, string>,
  /** 已是蜘蛛解析出的直链（如切换清晰度）：跳过再次 resolve_play，直接用该地址。 */
  skipResolve = false,
  /** 外部解析结果附带的随片字幕（媒体服务器 / WebDAV / 本地同目录）。 */
  extraSidecars?: SubtitleSidecar[],
  /** 媒体服务器时间轴解析出的可靠片头/片尾（秒）。 */
  extraSkip?: { intro: number; outro: number },
) {
  currentLive = null; // 点播入口：清掉直播上下文，避免误显示直播控制栏
  // 蜘蛛直播站点（虎牙/斗鱼等站名含「直播」）标记：播放器内屏蔽一切外部跳转。
  // 提前到解析链之前，磁力 externalLink 分支也要遵守这个口径。
  currentLiveSitePlay = !!(currentVod?.source ?? '').includes('直播');
  pendingMediaServerSkip = extraSkip;
  currentSidecars = sortSidecars(extraSidecars ?? []);
  currentTitle = title;
  currentPlaySourceUrl = url;
  // 不要把选集里的原始 ID（例如夸克分享 token）当成播放地址。
  // 只有经过蜘蛛/解析确认的可播放 URL 才允许进入播放器。
  currentPlayUrl = '';
  currentPlayHeaders = { ...(extraHeaders ?? {}) };
  if (!currentEpisodes.length) currentEpisodes = [];

  const key = siteKeyOf(currentVod?.source);
  const flag = currentVod?.playFrom?.split('$$$')[0] ?? '';
  let play = normalizeSpiderPlay(url, flag);
  let resolveError = '';

  if (key && url && !skipResolve) {
    const startedAt = Date.now();
    const memberId = store.state?.activeViewerId || 'default';
    const lineKey = `${key}|${flag}`;
    try {
      const resolved = await resolvePlay(key, flag, url);
      play = normalizeSpiderPlay(resolved, flag);
      lineStats.record({ memberId, lineKey, sourceKey: key, flag, elapsedMs: Date.now() - startedAt, outcome: play.url ? 'success' : 'failed', atMs: startedAt });
    } catch (e) {
      resolveError = e instanceof Error ? e.message : String(e);
      lineStats.record({ memberId, lineKey, sourceKey: key, flag, elapsedMs: Date.now() - startedAt, outcome: 'failed', atMs: startedAt });
    }
  }

  // 磁力/电驴：开关开启且迅雷云盘已登录时先提交云端离线下载，拿直链进内置播放器；
  // 未登录 / 关闭 / 失败一律回退系统播放器（对齐上游 torrent_play.dart）。
  // 蜘蛛直播站点例外：绝不跳系统播放器，磁力/电驴直接按无直链处理留在应用内。
  if (play.externalLink && !currentLiveSitePlay) {
    const cloud = await tryMagnetCloudPlay(play.externalLink, title);
    if (cloud) {
      play = cloud;
    } else {
      void openExternal(play.externalLink);
      return;
    }
  }

  if (!play.url) {
    // 对齐上游 detail_page.dart：只有本机确实没登录该网盘时才弹登录框。
    // 但"还没有配置 Cookie / 请先登录"这类是蜘蛛明确报凭据不可用——即使前端
    // 存过旧 Cookie 也必须弹框（存过≠能用），否则用户只看到 toast、登录框永远不出。
    // 只有分享失效（HTTP 404 / 链接取消）才尊重 hasDriveAccount，避免反复要求扫码。
    // 网盘识别（修复点百度线路却弹夸克）：聚合站所有线路 flag 常统一叫「夸克原画」，
    // 不能按 flag 优先。按可信度：蜘蛛错误前缀 [baidu](auth) > 播放 id 描述符 a 字段
    // > flag 线路名；最后才退回文案模糊匹配。日志佐证：id=base64({"a":"baidu"})、
    // message=[baidu](auth)，旧逻辑 flagHint=quark 直接误判。
    const combined = `${resolveError} ${play.message ?? ''}`;
    const provider = resolveLoginProvider({ message: combined, descriptor: url, flag });
    // 对齐上游 drive_line_hint.dart：B 站线路 optional（无凭据只降画质）绝不弹登录窗；
    // UC 电视端令牌与不支持扫码的网盘走对应提示，不误弹其它网盘二维码。
    const lineHint = resolveDriveLineHint({ message: combined, flag });
    const hint = lineHint ?? (provider
      ? { provider, name: provider, supported: true, webLogin: false, optional: false, needsToken: false }
      : null);
    const credentialsMissing = /没有配置|未配置|请先(去)?(配置中心)?登录|需要登录|cookie.*(失效|过期|无效)|未登录/i.test(combined);
    const shareDead = /(404|失效|已取消|不存在|removed)/i.test(combined) && !credentialsMissing;
    const needLogin = hint && (credentialsMissing || !(await hasDriveAccount(hint.provider))) && !shareDead;
    // v3.11：夸克/UC 游客态免登录直链（对齐 quark_guest.dart / uc_guest.dart）。
    // 账号未登录或蜘蛛报凭据缺失时，先尝试游客三步取链；成功则不弹登录窗。
    if (allowLogin && hint && (hint.provider === 'quark' || hint.provider === 'uc')) {
      try {
        const guest = await driveGuestResolve({
          provider: hint.provider,
          text: url,
          episodeName: title,
        });
        if (guest.ok && guest.url) {
          play.url = guest.url;
          play.headers = { ...play.headers, ...guest.headers };
          currentPlayHeaders = { ...currentPlayHeaders, ...guest.headers };
          showToast(`${hint.name}免登录直链已就绪`);
        }
      } catch { /* 游客态失败继续原登录流程 */ }
    }
    if (!play.url) {
      if (allowLogin && needLogin && shouldPromptDriveLogin(hint)) {
        const ready = await promptDriveLogin(hint.provider, driveLoginPromptText(hint), true);
        if (ready) {
          // 登录成功后重试必须绕过 enterPlayer 的并发锁（外层调用仍持有该 url 的锁），
          // 直接走 doEnterPlayer 才能复用同一次登录态、只发起一次 resolve_play。
          await doEnterPlayer(title, url, false);
          return;
        }
      }
      showToast(resolveError || play.message || '没有可用的播放地址，请检查网盘登录或换一条线路');
      return;
    }
  }

  // v3.20：对齐上游 play_page_unwrap.dart —— 海报/截图地址在进播放器前拦下，
  // 云播 /play/、/share/ 页抓取一次 HTML 解出内嵌 m3u8（网盘 CDN 直链一律放行）。
  try {
    const img = await playPageUnwrapHandle({ action: 'looksLikeImageMediaUrl', url: play.url });
    if (img.image === true) {
      showToast('该线路返回的是图片地址，请换一条线路');
      return;
    }
    const need = await playPageUnwrapHandle({ action: 'needsUnwrap', url: play.url });
    if (need.needsUnwrap === true) {
      const ctl = new AbortController();
      const timer = setTimeout(() => ctl.abort(), 8000);
      try {
        const resp = await fetch(play.url, { signal: ctl.signal, redirect: 'follow' });
        if (resp.ok) {
          const html = await resp.text();
          const unwrapped = await playPageUnwrapHandle({ action: 'extractMediaFromHtml', html });
          let first = unwrapped.first;
          // v3.62：上游 PlayPageUnwrap.extractMediaUrl 1:1 回退（带 pageUrl 补全相对清单）
          if (typeof first !== 'string' || !first) {
            const up = await V362UpstreamAssertionFixturesOpsHandle({
              op: 'extractMediaUrl', html, pageUrl: play.url,
            });
            if (typeof up.url === 'string' && up.url) first = up.url;
          }
          if (typeof first === 'string' && first) {
            play = { ...play, url: first };
          }
        }
      } finally {
        clearTimeout(timer);
      }
    }
  } catch { /* 解包失败保持原地址，由播放器给出诊断 */ }

  // 对齐上游 EpisodeQualities：按画质偏好在同一次取链的多清晰度里选流，
  // 并把整组流带到播放器供用户手动切换。仅在有 alternatives 时生效，不改变单清晰度链路。
  const qualPref = store.state?.settings?.preferQuality ?? 'auto';
  if (pendingQualities) {
    // 切换清晰度重进：沿用原清晰度组，把当前地址对齐到组里对应项（保留再切换能力）。
    currentQualities = pendingQualities;
    pendingQualities = null;
    const matched = currentQualities.streams.find((s) => s.url === play.url) ?? { ...play, qualityLabel: currentQualityLabel };
    play = { ...matched, alternatives: currentQualities.streams.slice(1), headers: matched.headers ?? play.headers };
    currentQualityLabel = matched.qualityLabel ?? '';
  } else if (play.alternatives?.length) {
    currentQualities = new EpisodeQualities(play);
    const chosen = currentQualities.preferred(qualPref);
    play = { ...chosen, alternatives: play.alternatives, headers: chosen.headers ?? play.headers };
    currentQualityLabel = chosen.qualityLabel ?? '';
  } else {
    currentQualities = null;
    currentQualityLabel = play.qualityLabel ?? '';
  }

  currentPlayUrl = play.url;
  // 外部传入的请求头（如媒体服务器 resolveEpisode 的 Authorization）优先保留。
  currentPlayHeaders = { ...play.headers, ...(extraHeaders ?? {}) };
  if (play.sidecars?.length) {
    currentSidecars = sortSidecars([...currentSidecars, ...play.sidecars]);
  }

  const vip = !!store.state?.flags?.some((f) => f === flag);
  if (!skipResolve && play.url && (play.parse !== 0 || vip)) {
    const click = store.state?.siteConfigs?.find((s) => s.key === key)?.click ?? '';
    showToast('正在 VIP / 网页解析…');
    try {
      const parsed = await resolveParse(play.url, play.headers, click);
      if (parsed?.url) {
        currentPlayUrl = parsed.url;
        currentPlayHeaders = { ...play.headers, ...parsed.headers };
        showToast(`解析成功（${parsed.via || '解析接口'}）`);
      } else {
        currentPlayUrl = '';
        showToast(play.message || '解析接口与网页嗅探都没有找到可播放地址');
        return;
      }
    } catch (e) {
      currentPlayUrl = '';
      showToast(`解析失败：${e instanceof Error ? e.message : String(e)}`);
      return;
    }
  } else if (play.message && !play.playable) {
    showToast(play.message);
  }

  // 默认播放器选择：非内置时交给第三方 exe（对齐上游 defaultPlayer=custom/mpv + launchExternalPlayer）。
  // 未指定 exe 则回退系统默认打开；启动失败时回退内置 mpv，不让用户「点了没反应」。
  // 蜘蛛直播站点（虎牙/斗鱼等站名含「直播」）除外：直播内容一律应用内播放，
  // 不跳外部播放器（对齐上游 LivePlayerPage 直播只在应用内播放的口径）。
  const settings = store.state?.settings ?? ({} as AppSettings);
  const liveSitePlay = currentLiveSitePlay; // 已在 doEnterPlayer 入口按站点名判定
  const vodExternalStart = liveSitePlay
    ? null
    : await externalPlayerStartSeconds(settings.player, currentPlayUrl, (settings.thirdPartyPlayer ?? '').trim(), !!settings.incognito);
  if (vodExternalStart !== null) {
    const exe = (settings.thirdPartyPlayer ?? '').trim();
    try {
      // 对齐上游 cast_part.dart::_externalPlaylistPath：多集时生成选集 M3U（当前集排首位），
      // 让外部播放器能直接切集，而不是只拿到当前一集地址。
      let externalTarget = currentPlayUrl;
      if (currentEpisodes.length >= 2 && !currentPlayUrl.includes('://127.0.0.1')) {
        const curIdx = Math.max(0, currentEpisodes.findIndex((e) => e.url === currentPlayUrl));
        const pl = await externalPlaylistCreate(currentEpisodes, curIdx, currentPlayUrl, '');
        if (pl.path) externalTarget = pl.path;
      }
      if (exe) {
        const ok = await launchExternalPlayer(exe, externalTarget, vodExternalStart);
        if (ok) {
          showToast(`已在 ${externalPlayerDisplayName(exe)} 中打开`);
          return; // 外部播放器接手：不进内置播放器页、不写观看历史。
        }
      } else {
        await openExternal(externalTarget);
        showToast('已在系统默认播放器中打开');
        return;
      }
    } catch (e) {
      showToast(`外部播放器启动失败，已回退内置播放器：${e instanceof Error ? e.message : String(e)}`);
    }
  }

  // 对齐上游 persistent_playback.dart：统一持久化播放入口守卫（成员/范围/稳定身份）。
  try {
    const memberId = store.state?.activeViewerId || 'viewer-default';
    const epToken = currentEpisodes[Math.max(0, currentEpisodes.findIndex((e) => e.url === currentPlayUrl))]?.name ?? currentTitle;
    const verdict = await persistentPlaybackCheck(
      {
        requestId: `pp-${Date.now().toString(36)}`,
        memberId,
        scopeKind: 'subscription',
        subscriptionId: 'default',
        workId: currentVod?.id || currentTitle,
        episodeToken: epToken,
        resourceRef: currentVod?.id || currentTitle,
        startPositionMs: Math.round((pendingResumeAt || 0) * 1000),
        resumeMode: 'resume',
      },
      memberId,
      'default',
      currentTitle,
      true, // 内容分级由详情页/家庭门禁处理；此处只校验成员/范围/稳定身份
      null,
      0,
    );
    if (!verdict.allowed) {
      showToast('当前成员或范围不允许播放该内容');
      return;
    }
  } catch { /* 守卫不可用时保持原播放链路，不阻断用户 */ }

  if (overlay !== 'player') pushHistory();
  // 桌面端「播放时自动横屏」= 进入播放页时把窗口铺满（对齐上游 autoLandscape）。
  if (store.state?.settings?.autoLandscape !== false) {
    void windowToggleMaximize().catch(() => {});
  }
  overlay = 'player';
  void renderTab();
  // 「内置播放器独立窗口」：进入播放页时切到画中画小窗，主界面保持可见。
  if (store.state?.settings?.playerStandalone) {
    void windowTogglePip().catch(() => {});
  }
}

/** 本进程随机中继令牌（对齐上游 RelayAccessPolicy，浏览器跨站请求必须携带）。 */
let relayToken = '';

/** 直播专用：把远程 m3u8 经本机 127.0.0.1:9978 中继交给 mpv。
 *  本机中继用 reqwest 带频道 UA / Referer 取清单并递归改写分片，且容忍证书问题；
 *  直连时 mpv 的 curl 可能报 HTTP 660（SSL 证书）或防盗链失败，界面只剩
 *  「使用系统播放器打开」——直播必须留在应用内，所以这里统一走内置中继。 */
function liveRelayUrl(raw: string, ua: string, referer: string, kind?: 'video' | 'hls' | 'dash', liveEntry?: string): string {
  try {
    const u = new URL(raw);
    if (u.protocol !== 'http:' && u.protocol !== 'https:') return raw;
    if (u.hostname === '127.0.0.1' || u.hostname === 'localhost' || u.hostname === '::1') return raw;
    const isHls = kind === 'hls' || u.pathname.toLowerCase().endsWith('.m3u8');
    // 对齐上游 73f58a9aa6：嗅探确认的无后缀 HLS 也走本机中继并带 hls=1 提示。
    if (!isHls) return raw;
    // 对齐上游 drive_guest.dart：夸克/UC 游客直链不能带账号 Cookie（夸克连 Referer 都不能带）。
    const guest = /(^|\.)(quark\.cn|uc\.cn)$/i.test(u.hostname);
    const q = new URLSearchParams();
    q.set('url', raw);
    q.set('m3u8', '1');
    if (kind === 'hls') q.set('hls', '1');
    if (ua.trim()) q.set('ua', ua.trim());
    if (guest) {
      q.set('ng', '1');
    } else if (referer.trim()) {
      q.set('referer', referer.trim());
    }
    // v3.78 直播清单自愈：携带聚合入口地址，中继在清单被源站拒绝（如 migu GSLB
    // 坏节点 661）时重新解析换节点并以 302 无感重定向播放器到健康落点。
    if (liveEntry?.trim()) q.set('live', liveEntry.trim());
    if (relayToken) q.set('tk', relayToken);
    return `http://127.0.0.1:9978/?${q.toString()}`;
  } catch {
    return raw;
  }
}

/** 直播频道专用播放入口（对齐上游 live_player_page._open）。
 *  关键点：聚合源（live.php 等）必须用频道 UA 跟随 302 取真实 m3u8，
 *  并把 UA 传给 mpv。绝不能走 enterPlayer 的蜘蛛 resolve（直播没有站点 key）。
 *  也绝不按「默认播放器」设置跳第三方 exe：直播只能用内置播放器。 */
async function enterLivePlayer(
  title: string,
  url: string,
  ua = '',
  referer = '',
  origin = '',
  sourceName?: string,
  channels?: LiveLine[],
) {
  if (enteringPlayer.has(url)) return;
  enteringPlayer.add(url);
  // 按上游 LiveUaPolicy 解析 UA：接口规则 > 订阅 #EXTINF 的 http-user-agent > 全局默认 UA。
  // 兼容旧版单一 liveUserAgent 字段：仅当新策略完全为空时兜底。
  const settings = store.state?.settings;
  const policy = settings?.liveUaPolicy;
  const policyEmpty = !policy || (!policy.defaultUa?.trim() && !(policy.rules?.length ?? 0));
  const effectivePolicy = policyEmpty && settings?.liveUserAgent?.trim()
    ? { defaultUa: settings.liveUserAgent.trim(), rules: [] }
    : policy;
  const effectiveUa = resolveLiveUa(effectivePolicy, url, ua);
  try {
    // 构建直播播放器上下文（对齐上游 LivePlayerPage：频道 / 源 / 线路 / 换台分组）。
    const srcName = sourceName ?? currentLiveSourceName ?? '直播';
    // let：跨订阅兜底时会把其它订阅里同名频道的线路并入，供换线路/换台复用。
    let all: LiveLine[] = channels?.length ? channels : (currentLive?.groups.flatMap((g) => g.channels) ?? []);
    // 同一频道名的多条线路；当前线路按下标定位。
    const lines = all.filter((c) => c.name === title);
    let lineList: LiveLine[] = lines.length ? lines : [{ name: '源1', url, ua: effectiveUa, referer, origin }];
    let lineIndex = lineList.findIndex((c) => c.url === url);
    if (lineIndex < 0) lineIndex = 0;

    // 跟随 302 取最终流地址（在用户本机解析，签名 IP 才有效）；
    // 直播 m3u8 经本机中继：mpv 直连容易被证书/防盗链挡住（日志 HTTP 660），
    // 中继用请求头取清单并改写分片，保证直播始终在应用内播放器里播放。
    const prepareCandidate = async (line: LiveLine, lineUa: string) => {
      const lineRef = line.referer ?? referer;
      const lineOrig = line.origin ?? origin;
      // 起播准备整体在后端执行：解析最终地址 → 预检 → 被拒重新解析换节点
      // （migu 等 GSLB 轮询源部分节点 661，重新解析入口会分到可用节点）。
      // 每一步都在 Rust 侧留日志，前端一次调用拿到「已验证可播」的源站地址。
      type Probe = { ok: boolean; stage: string; status: number; message: string };
      let raw = line.url;
      let probe: Probe | null = null;
      try {
        const prepared = await livePrepareUrl(line.url, lineUa, lineRef, lineOrig, 4);
        if (prepared.url) raw = prepared.url;
        probe = prepared.probe ?? null;
        if (!prepared.ok && probe) {
          console.warn('[Live] 线路准备失败', { stage: probe.stage, status: probe.status, message: probe.message, attempts: prepared.attempts });
        }
      } catch (e) {
        // 后端准备失败（理论上不应发生）：回退为仅解析 + 预检一次。
        console.warn('[Live] 起播准备命令失败，回退单次解析', e);
        try {
          const resolved = await resolveLiveUrl(line.url, lineUa, lineRef, lineOrig);
          if (resolved) raw = resolved;
        } catch { /* 保留原地址 */ }
        try {
          probe = await probeLiveStream(raw, lineUa, lineRef, lineOrig);
        } catch {
          probe = null;
        }
      }
      const relayed = liveRelayUrl(raw, lineUa, lineRef, undefined, line.url);
      if (relayed !== raw) {
        console.info('[Live] 内置中继播放 m3u8', { original: raw.slice(0, 120), relay: relayed.slice(0, 120) });
      }
      return { playUrl: relayed, probe };
    };

    // 起播前秒级预检主清单 / 子清单 / 首片：migu 等源主清单 200 但子清单 661，
    // mpv 只会静默失败直到 20s 超时。migu 为 GSLB 轮询：同一签名部分节点（如
    // gslbmgsplive:80）拒绝 661，重新解析 live.php 会分到可用节点（如
    // hlsztemgsplive:8080）。因此预检被拒时先重新解析换节点重试（最多 4 次），
    // 再轮换线路；全部被拒时立即给出 HTTP 状态，不再黑屏等待或误判为「播放器卡死」。
    const order = Array.from({ length: lineList.length }, (_, k) => (lineIndex + k) % lineList.length);
    let chosen = lineIndex;
    let playUrl = '';
    let effectiveLineUa = effectiveUa;
    let lastReject = '';
    const triedUrls = new Set<string>();
    const tryCandidate = async (idx: number, line: LiveLine): Promise<boolean> => {
      triedUrls.add(line.url);
      const lineUa = idx === lineIndex ? effectiveUa : resolveLiveUa(effectivePolicy, line.url, line.ua);
      const cand = await prepareCandidate(line, lineUa);
      // 任何 !ok（含 status=0 的连接失败/超时）都必须换线路，不能放给 mpv 黑屏。
      if (cand.probe && !cand.probe.ok) {
        lastReject = `${title} 源${idx + 1} ${cand.probe.message || `HTTP ${cand.probe.status}`}`;
        console.warn('[Live] 起播预检拒绝，换线路', { line: idx + 1, stage: cand.probe.stage, status: cand.probe.status });
        return false;
      }
      chosen = idx;
      playUrl = cand.playUrl;
      effectiveLineUa = lineUa;
      return true;
    };
    for (const idx of order) {
      if (await tryCandidate(idx, lineList[idx])) break;
    }
    // 跨订阅同名频道兜底（v3.83）：当前订阅本频道全部线路被拒 / 不可达时，
    // 从其它已配置直播订阅里找同名频道（如 Kimentanm 与「综合直播」都有 CCTV1），
    // 自动作为候选线路重试，命中后并入 lineList 供播放器里手动换线路。
    let fallbackSource = '';
    let switchNotice = '';
    if (playUrl && chosen !== lineIndex) switchNotice = `${lastReject}，已自动切换到源${chosen + 1}`;
    if (playUrl) lastReject = '';
    if (!playUrl) {
      const otherSubs = (store.state?.liveChannels ?? []).filter((s) => s.name !== srcName);
      for (const sb of otherSubs) {
        let list: LiveChannel[] = [];
        try {
          list = await fetchLiveSubscriptionCached(sb.url);
        } catch {
          continue;
        }
        const same = list.filter((c) => c.name === title && !!c.url && !triedUrls.has(c.url));
        if (!same.length) continue;
        console.info('[Live] 当前订阅线路均失败，尝试其它订阅同名频道', { subscription: sb.name, count: same.length });
        const base = lineList.length;
        lineList = [...lineList, ...same];
        all = [...all, ...same];
        for (let k = 0; k < same.length; k++) {
          if (await tryCandidate(base + k, same[k])) {
            fallbackSource = sb.name;
            break;
          }
        }
        if (playUrl) break;
      }
      if (playUrl) {
        switchNotice = `当前订阅线路不可用，已自动改用「${fallbackSource}」的线路`;
        lastReject = '';
      }
    }
    if (!playUrl) {
      showToast(`${lastReject || '该频道所有线路均不可用'}，请切换订阅源或线路`);
      return;
    }
    if (switchNotice) showToast(switchNotice);
    const headers: Record<string, string> = {};
    if (effectiveLineUa.trim()) headers['User-Agent'] = effectiveLineUa.trim();
    if (referer.trim()) headers['Referer'] = referer.trim();
    if (origin.trim()) headers['Origin'] = origin.trim();

    // 分组：按 group 归类（直播页 tile 的 group 字段）。
    const groupMap = new Map<string, LiveLine[]>();
    for (const c of all) {
      const g = (c as unknown as { group?: string | null }).group || '默认';
      if (!groupMap.has(g)) groupMap.set(g, []);
      groupMap.get(g)!.push(c);
    }
    const groups = Array.from(groupMap, ([name, chs]) => ({ name, channels: chs }));
    // 顶栏线路名：上游「源1」按线路序号命名；同名多条时显示「源N」。
    const lineName = lineList.length > 1 ? `源${chosen + 1}` : (lineList[0]?.name?.startsWith('源') ? lineList[0].name : '源1');
    currentLiveSourceName = srcName;
    currentLiveSitePlay = false; // 直播页入口有完整 LivePlayerInfo，走 ctx.live 口径
    currentLive = {
      channelName: title,
      sourceName: srcName,
      lineName,
      lines: lineList,
      lineIndex: chosen,
      groups,
      onSwitchLine: (line) => {
        // 记住该频道上次选择的线路（对齐上游 live channel line memory）。
        void store.patch({ liveChannelLines: { ...(store.state?.liveChannelLines ?? {}), [title]: line.url } });
        void enterLivePlayer(title, line.url, line.ua, line.referer, line.origin, srcName, all);
      },
      onSwitchChannel: (ch) => {
        void enterLivePlayer(ch.name, ch.url, ch.ua, ch.referer, ch.origin, srcName, all);
      },
      onRefresh: () => {
        // 刷新：清掉解析锁，重新走一次（CDN 签名可能已过期）。
        enteringPlayer.delete(url);
        void enterLivePlayer(title, url, ua, referer, origin, srcName, all);
      },
    };

    // 对齐上游 EpgService.loadFor：异步加载当前/下一档并填进直播浮层与节目进度。
    void refreshLiveEpg();

    currentTitle = title;
    currentPlaySourceUrl = lineList[chosen].url;
    currentPlayUrl = playUrl;
    currentPlayHeaders = headers;
    currentVod = null;
    currentEpisodes = [];
    pendingResumeAt = 0;
    if (overlay !== 'player') pushHistory();
    if (store.state?.settings?.autoLandscape !== false) {
      void windowToggleMaximize().catch(() => {});
    }
    overlay = 'player';
    void renderTab();
    if (store.state?.settings?.playerStandalone) {
      void windowTogglePip().catch(() => {});
    }
  } finally {
    enteringPlayer.delete(url);
  }
}

/** 按 url 在已知频道里找带 UA 的频道对象（liveChannels / 当前订阅）。 */
function findLiveChannel(url: string): { ua?: string; referer?: string; origin?: string } | undefined {
  const persisted = store.state?.liveChannels ?? [];
  if (persisted.length) rememberLiveChannels(persisted);
  return liveChannelIndex.get(url)
    ?? persisted.find((c) => c.url === url);
}

/** 远程 .m3u/.txt 是聚合频道列表，不能整份丢给 mpv（会逐条 loadFile 全失败）。
 *  对齐上游 live_service：先抓取解析成频道，弹窗让用户选具体流。 */
async function playLiveChannel(title: string, url: string) {
  const lower = url.trim().toLowerCase().split('?')[0];
  const isList = (lower.endsWith('.m3u') || lower.endsWith('.txt')) && !lower.endsWith('.m3u8');
  if (!isList) {
    const ch = findLiveChannel(url);
    await enterLivePlayer(title, url, ch?.ua, ch?.referer, ch?.origin);
    return;
  }
  try {
    const channels = await fetchLiveSubscriptionCached(url);
    if (channels.length) {
      showLiveChannelPicker(title, channels);
      return;
    }
    showToast('这份直播列表没有可用频道');
  } catch (e) {
    showToast(`读取直播列表失败：${e instanceof Error ? e.message : String(e)}`);
  }
}

/** 展开后的频道选择弹窗：对齐上游 live_player_page 的频道列表。 */
function showLiveChannelPicker(title: string, channels: Array<{ name: string; url: string; group?: string | null; ua?: string; referer?: string; origin?: string }>) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog dialog--wide">
    <h2>${escapeHtml(title)} <small>${channels.length} 个频道</small></h2>
    <div class="sub-list" style="max-height:56vh;overflow:auto">${channels.map((c) => `
      <button class="sub-list-row" data-live-ch="${escapeHtml(c.url)}" data-live-name="${escapeHtml(c.name)}">
        <span class="sub-list-row__icon">${icons.live}</span>
        <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(c.name)}</span>
        <span class="sub-list-row__sub">${escapeHtml(c.group ?? '直播')}</span></span>
      </button>`).join('')}</div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>
  </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });
  el.querySelectorAll<HTMLElement>('[data-live-ch]').forEach((b) =>
    b.addEventListener('click', () => {
      const u = b.dataset.liveCh ?? '';
      const name = b.dataset.liveName ?? '';
      const ch = channels.find((c) => c.url === u);
      el.remove();
      void enterLivePlayer(name, u, ch?.ua, ch?.referer, ch?.origin);
    }),
  );
}

function openPlayer(title: string, url = '', sidecars?: SubtitleSidecar[]) {
  void enterPlayer(title, url, true, undefined, sidecars);
}

function playEpisode(index: number) {
  const ep = currentEpisodes[index];
  if (!ep) return;
  void enterPlayer(ep.name || currentTitle, ep.url);
}

function goBack() {
  const host = app.querySelector<HTMLElement>('#page-host');
  const playerPage = host?.querySelector<HTMLElement>('#page-player') as
    | (HTMLElement & { _cleanup?: () => void })
    | null;
  playerPage?._cleanup?.();
  const prev = navStack.pop();
  if (prev) {
    overlay = prev.overlay;
    secondary = prev.secondary;
    currentTab = prev.tab;
    currentTitle = prev.title;
    currentVod = prev.vod;
    currentPlayUrl = prev.playUrl;
    currentPlayHeaders = prev.playHeaders;
    currentEpisodes = prev.episodes;
  } else {
    overlay = 'none';
    secondary = null;
  }
  document.body.style.background = '';
  // 恢复进播放器时被置透明的容器背景（内联样式优先级高于 CSS 的 :has 兜底）。
  const appEl = app.querySelector<HTMLElement>('.app');
  if (appEl) appEl.style.background = '';
  if (host) host.style.background = '';
  // 返回到主页时只读缓存、不后台重新抓站点数据（用户要求「返回不要刷新主页站点」）。
  // 仅当返回后落在主页且无二级页时抑制，避免打断用户主动刷新。
  if (currentTab === 'home' && overlay === 'none') suppressHomeSiteRefresh = true;
  void renderTab();
}

/** 全局底部返回键：有历史时显示，逐层回到上一级页面。 */
function renderBackButton() {
  app.dataset.overlay = overlay;
  const slot = app.querySelector<HTMLElement>('#back-slot');
  if (!slot) return;
  // 播放器页顶栏已有返回键（对齐上游 player_page.dart），底部悬浮键会与控制条
  // 重叠、加重底部拥挤，这里不渲染。
  slot.innerHTML = overlay === 'player' ? '' : (navStack.length > 0 || overlay !== 'none'
    ? `<button class="back-fab" id="back-fab" title="返回上一级">${icons.back}<span>返回</span></button>`
    : '');
  slot.querySelector('#back-fab')?.addEventListener('click', () => goBack());
}

/** 对齐上游 DiscoveryNavigation：Ctrl+F 从任意页面跳到搜索页并聚焦输入框（不自动搜索）。 */
function focusSearchInput() {
  overlay = 'none';
  currentTab = 'search';
  void renderTab().then(() => {
    const input = app.querySelector<HTMLElement>('#page-host')?.querySelector<HTMLInputElement>('#search-input');
    input?.focus();
  });
}

window.addEventListener('keydown', (e) => {
  // 输入框内的按键交给输入框本身，不触发全局导航/搜索快捷键。
  const active = document.activeElement;
  const inInput = active instanceof HTMLInputElement || active instanceof HTMLTextAreaElement || (active instanceof HTMLElement && active.isContentEditable);

  // 对齐上游 app_shell.dart：Ctrl+1..6 按导航顺序切页（仅桌面无覆盖层、非输入态）。
  // 覆盖层（详情/播放器/弹窗）打开时不响应，避免误退出播放器或详情。
  if (!inInput && overlay === 'none') {
    const tabIdx = ctrlDigitTabIndex(e as KeyboardEvent, tabs.length);
    if (tabIdx !== null) {
      e.preventDefault();
      overlay = 'none';
      currentTab = tabs[tabIdx].key as TabKey;
      void renderTab();
      return;
    }
    // 对齐上游 DiscoveryNavigation：Ctrl+F 站内搜索。
    if (isFindShortcut(e as KeyboardEvent)) {
      e.preventDefault();
      focusSearchInput();
      return;
    }
  }

  if (isPlainEscape(e as KeyboardEvent)) {
    // Esc 先收起搜索输入/焦点态，再处理覆盖层返回（对齐上游 Esc 收起 + 返回）。
    if (inInput && currentTab === 'search' && overlay === 'none') {
      (active as HTMLElement).blur();
      return;
    }
    if (overlay !== 'none') goBack();
  } else if (e.key === 'Backspace' && overlay !== 'none') {
    goBack();
  }
  // 沉浸模式（对齐上游 eebce46198）：焦点丢失到 body/容器时，方向键先把焦点
  // 恢复到活动卡片，避免浏览器几何遍历把方向键送到别的区域。
  if (shouldRestoreFocus(e.key, document.activeElement, overlay !== 'none', viewMode === 'immersive')) {
    const host = document.getElementById('view-root') ?? document.getElementById('app');
    const target = host && pickRestoreTarget(host);
    if (target) {
      target.focus();
      e.preventDefault();
    }
  }
});

window.history.pushState({ misatv: true }, '');
window.addEventListener('popstate', () => {
  if (overlay !== 'none') {
    window.history.pushState({ misatv: true }, '');
    goBack();
  } else {
    window.history.pushState({ misatv: true }, '');
  }
});

/** 监听 Rust 首次下载播放器/加固壳运行时的进度，显示浮动进度条。 */
async function bindRuntimeDownloadProgress() {
  const label: Record<string, string> = { mpv: '播放器组件', jvm: '加固壳运行时' };
  let box: HTMLElement | null = null;
  let fill: HTMLElement | null = null;
  let pctEl: HTMLElement | null = null;
  let hideTimer = 0;

  const ensureBox = () => {
    if (box) return;
    box = document.createElement('div');
    box.className = 'rtdl';
    box.innerHTML =
      '<div class="rtdl__row"><span class="rtdl__label">正在准备组件…</span><span class="rtdl__pct">0%</span></div>' +
      '<div class="rtdl__track"><div class="rtdl__fill"></div></div>';
    document.body.appendChild(box);
    fill = box.querySelector<HTMLElement>('.rtdl__fill');
    pctEl = box.querySelector<HTMLElement>('.rtdl__pct');
  };
  const hide = (delay = 1200) => {
    window.clearTimeout(hideTimer);
    hideTimer = window.setTimeout(() => {
      box?.remove();
      box = null; fill = null; pctEl = null;
    }, delay);
  };

  try {
    await listen<{ component: string; phase: string; percent: number; message: string }>(
      'runtime://download',
      (e) => {
        const p = e.payload;
        if (p.phase === 'error') {
          ensureBox();
          if (box) (box.querySelector('.rtdl__label') as HTMLElement).textContent =
            `${label[p.component] ?? '组件'}下载失败`;
          if (pctEl) pctEl.textContent = '!';
          if (fill) fill.style.width = '100%';
          hide(4000);
          showToast(p.message || '下载失败，请检查网络后重试');
          return;
        }
        ensureBox();
        window.clearTimeout(hideTimer);
        const title = p.phase === 'done' ? '组件已就绪' : `正在下载${label[p.component] ?? '组件'}`;
        if (box) (box.querySelector('.rtdl__label') as HTMLElement).textContent = title;
        if (fill) fill.style.width = `${Math.max(0, Math.min(100, p.percent ?? 0))}%`;
        if (pctEl) pctEl.textContent = p.phase === 'done' ? '完成' : `${p.percent ?? 0}%`;
        if (p.phase === 'done') hide(1500);
      },
    );
  } catch { /* 非 Tauri 环境忽略 */ }
}

/**
 * 视频下载进度监听（对齐上游 video_download_manager → 下载记录）：
 * 进度事件很频繁，直接改内存对象 + 局部刷新下载页 DOM，只有终态才写盘持久化，
 * 避免每收一个分片就 setState 写一次 state.json 拖慢下载。
 */
async function bindVideoDownloadProgress() {
  try {
    await listen<DownloadProgressEvent>('download-progress', (e) => {
      const p = e.payload;
      const state = store.state;
      if (!state) return;
      const list = state.downloadRecords ?? [];
      const idx = list.findIndex((r) => r.id === p.id);
      if (idx < 0) return;
      const rec = { ...list[idx] };
      rec.size = p.receivedBytes;
      rec.totalBytes = p.totalBytes;
      rec.progress = p.progress;
      rec.status = p.status;
      rec.failureCode = p.failureCode || undefined;
      rec.path = p.path || rec.path;
      rec.stage = p.stage || undefined;
      rec.sha256 = p.sha256 || undefined;
      if (p.title) rec.title = p.title;
      const next = [...list];
      next[idx] = rec;
      // 直接替换内存引用，让下载页 subscribe 拿到新数据，但不写盘。
      store.state = { ...state, downloadRecords: next };
      store.emit();

      // 若当前正在下载管理页，局部更新该行进度，避免整体重渲染打断操作。
      const row = document.querySelector<HTMLElement>(`[data-dl-row="${CSS.escape(p.id)}"]`);
      if (row) {
        const sub = row.querySelector<HTMLElement>('.sub-list-row__sub');
        if (sub) sub.textContent = `${statusLabel(p.status)} · ${formatBytesLocal(p.receivedBytes)} / ${formatBytesLocal(p.totalBytes)}`;
        const bar = row.querySelector<HTMLElement>('.dl-progress > span');
        if (bar) bar.style.width = `${Math.round((p.progress || 0) * 100)}%`;
      }

      // 终态落盘：completed / failed / paused / cancelled。
      if (['completed', 'failed', 'paused', 'cancelled'].includes(p.status)) {
        void store.patch({ downloadRecords: next });
        if (p.status === 'completed') showToast(`下载完成：${rec.title}`);
        else if (p.status === 'failed') showToast(`下载失败（${p.failureCode || '未知'}）：${rec.title}`);
      }
    });
  } catch { /* 非 Tauri 环境忽略 */ }
}

function statusLabel(status: string): string {
  const map: Record<string, string> = {
    queued: '排队中', downloading: '下载中', paused: '已暂停',
    completed: '已完成', failed: '失败', cancelled: '已取消',
  };
  return map[status] ?? status;
}

function formatBytesLocal(n: number): string {
  if (!n || n <= 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB'];
  let v = n; let i = 0;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  return `${v >= 100 || i === 0 ? Math.round(v) : v.toFixed(1)} ${units[i]}`;
}

await store.init();
// 对齐上游 AudioLoudnessCapability：启动即探测当前播放内核是否真实支持响度归一与峰值保护。
void initLoudnessCapability();

/** 对齐上游 DefaultExternalPlayer.tryOpen：所有播放入口统一走默认播放器决策。 */
async function externalPlayerStartSeconds(
  setting: string | undefined,
  url: string,
  exe: string,
  incognito: boolean,
): Promise<number | null> {
  if (!setting || setting === 'libmpv') return null;
  if (!exe) return 0; // 兼容桌面端「未指定 exe → 系统默认播放器」行为
  try {
    const d = await defaultExternalPlayerHandle({
      action: 'decide', setting, playable: true, parse: 0,
      url, customPath: exe, incognito,
    });
    return d.useExternal === true ? Number(d.startSeconds || 0) : null;
  } catch {
    return 0;
  }
}
// 同步 Yaozhi MPV 扩展的真实安装状态（对齐上游 MpvExtension.isInstalled）。
void mpvExtensionStatus().then((st) => {
  const s = store.state?.settings;
  if (s && !!s.mpvExtInstalled !== st.installed) {
    void store.patch({ settings: { ...s, mpvExtInstalled: st.installed } });
  }
}).catch(() => {});
// 读取已记住的窗口尺寸用于设置页回显（尺寸本身在 Rust setup 里已恢复）。
try { savedWindowSize = await windowGetSize(); } catch { savedWindowSize = null; }
await applySafeArea();
bindDragHandles();
installHoverMarquee();
render();
// "跟随系统"：系统外观变化时若当前是 system 模式则实时重算主题。
try {
  window.matchMedia?.('(prefers-color-scheme: light)')?.addEventListener?.('change', () => {
    if ((store.state?.settings?.themeMode ?? store.state?.theme ?? 'system') === 'system') {
      applyTheme();
    }
  });
} catch { /* 老 WebView 不支持 addEventListener 时忽略 */ }
void bindRuntimeDownloadProgress();
void bindVideoDownloadProgress();
void bindTvAssistActions();
void bindLanFlowEvents();
void bindSyncplayState();
void relayAccessToken().then((t) => { relayToken = t; }).catch(() => {});

// 在线影视台词（对齐上游 QuoteService）：延迟 2 秒、仅轮换开启时拉取一言语句包，
// 不抢首屏带宽；失败自动回落缓存/内置兜底（loadQuotes 内部处理）。
if (store.state?.settings?.immersiveSubtitleCycle !== false) {
  window.setTimeout(() => { void loadQuotes(fetchText).catch(() => {}); }, 2000);
}

// 追剧更新提醒引擎（对齐上游 follow_reminders/*）：启动恢复字体 + 定时检查。
restoreInstalledFonts();
const reminderDeps: ReminderDeps = {
  isEnabled: () => store.state?.settings?.followReminderEnabled !== false,
  subscribedIds: () => new Set(Object.entries(store.state?.followReminders ?? {})
    .filter(([, on]) => on).map(([id]) => id)),
  pendingItems: () => memberFavorites(store.state)
    .filter((f) => f.hasUpdate)
    .map((f) => ({
      id: f.id,
      title: f.displayTitle || f.title,
      note: f.updateNote || f.note || '',
      signature: f.updateSignature || '',
    })),
  checkUpdates: async () => checkFavoriteUpdates(false),
  refreshState: async () => { await store.init(); },
  notify: async (title, body, tag) => {
    try {
      if (await systemNotificationShow(tag, title, body)) return true;
    } catch { /* 回退 Web Notification */ }
    try {
      const n = new Notification(title, { body, tag });
      n.onclick = () => { openSecondary({ kind: 'follow', view: 'works' }); try { n.close(); } catch { /* 忽略 */ } };
      return true;
    } catch { return false; }
  },
  inAppHint: (text) => showToast(text),
  openFollow: () => openSecondary({ kind: 'follow', view: 'works' }),
};
startReminderScheduler(reminderDeps);

// 对齐上游 FollowNotificationClickRouter：Windows 托盘气泡点击后先复核作用域/权限/
// 提醒开关/订阅/剧集身份，再打开追剧中心；__multiple__ 只打开提醒列表不猜集数。
void listen<string>('notification-clicked', (ev) => {
  const activeScope = store.state?.activeViewerId ?? '';
  void followNotificationClickHandle(ev.payload, activeScope).then((check) => {
    if (!check.allowed) {
      if (check.message) showToast(check.message);
      return;
    }
    openSecondary({ kind: 'follow', view: 'works' });
  }).catch(() => {});
}).catch(() => {});

// 启动自动检查更新（对齐上游 UpdateGate）：默认开，延迟 3 秒不抢首屏带宽；
// 关闭后仅影响自动检查，「关于」里仍可手动检查。失败静默，不打扰用户。
void checkUpdateOnStartup(
  APP_VERSION,
  store.state?.settings?.checkUpdatesOnStartup ?? true,
).then(({ release, hasUpdate }) => {
  if (hasUpdate && release) showUpdateBanner(release);
}).catch(() => { /* 网络失败静默 */ });

/* ============================================================
 * 手机协助动作桥（对齐上游 tv_assist_action_router / phone 提交动作）
 * Rust HTTP 服务收到手机动作后 emit `tv-assist-action`，这里执行真实业务，
 * 再用 tvAssistActionResult 回传，唤醒等待中的 HTTP 请求。
 * ============================================================ */
function assistReply(requestId: string, ok: boolean, message: string, extra: Record<string, unknown> = {}, reason = 'internal') {
  const payload: Record<string, unknown> = {
    ok, result: ok ? 'executed' : 'rejected', message,
    ...(ok ? {} : { reason }),
    ...extra,
  };
  void tvAssistActionResult(requestId, payload).catch(() => {});
}

/** 地址类动作需本机确认后才生效（对齐上游 localConfirm 语义）。 */
function assistConfirm(title: string, desc: string, onYes: () => void) {
  renderConfirmDialog(title, desc, onYes);
}

async function handleTvAssistAction(cmd: TvAssistAction) {
  const { requestId, action } = cmd;
  const p = cmd.params || {};
  const str = (k: string) => (typeof p[k] === 'string' ? (p[k] as string).trim() : '');
  try {
    switch (action) {
      case 'search': {
        const q = str('query');
        if (!q) return assistReply(requestId, false, '搜索词为空', {}, 'invalidParams');
        const list = await searchVods(q);
        const results = list.slice(0, 30).map((v) => ({ name: v.name, url: v.id, source: v.source }));
        return assistReply(requestId, true, results.length ? `找到 ${results.length} 条` : '没有结果', { results });
      }
      case 'submitImport': {
        const url = str('url');
        if (!/^https?:\/\//i.test(url)) return assistReply(requestId, false, '订阅地址无效', {}, 'invalidParams');
        return assistConfirm('手机协助 · 导入订阅', `手机提交订阅地址：<br/><code>${escapeHtml(url).slice(0, 200)}</code><br/>确认导入到本机？`, () => {
          void importSubscription(url).then((n) => assistReply(requestId, true, `已导入 ${n} 个站点`))
            .catch((e) => assistReply(requestId, false, String(e), {}, 'internal'));
        });
      }
      case 'pushPlayback': {
        const url = str('url');
        if (!url) return assistReply(requestId, false, '播放地址为空', {}, 'invalidParams');
        const title = str('title') || '手机推送';
        return assistConfirm('手机协助 · 推送播放', `手机推送：<b>${escapeHtml(title)}</b><br/>确认在本机播放？`, () => {
          void doEnterPlayer(title, url).then(() => assistReply(requestId, true, '已开始播放'));
        });
      }
      case 'submitLive': {
        const url = str('url');
        if (!/^https?:\/\//i.test(url)) return assistReply(requestId, false, '直播源地址无效', {}, 'invalidParams');
        return assistConfirm('手机协助 · 提交直播源', `手机提交直播源：<code>${escapeHtml(url).slice(0, 200)}</code><br/>确认添加到本机？`, () => {
          void importLive(url).then((n) => assistReply(requestId, true, `已添加 ${n} 个频道`))
            .catch((e) => assistReply(requestId, false, String(e), {}, 'internal'));
        });
      }
      case 'submitEpg': {
        const url = str('url');
        if (!/^https?:\/\//i.test(url)) return assistReply(requestId, false, 'EPG 地址无效', {}, 'invalidParams');
        return assistConfirm('手机协助 · 提交 EPG', `手机提交节目单：<code>${escapeHtml(url).slice(0, 200)}</code><br/>确认获取预览？`, () => {
          void epgFetch(url).then((list) => assistReply(requestId, true, `已获取 ${list.length} 条节目`))
            .catch((e) => assistReply(requestId, false, String(e), {}, 'internal'));
        });
      }
      case 'submitSubtitle': {
        const url = str('url');
        const name = str('name') || '手机字幕';
        if (!url) return assistReply(requestId, false, '字幕地址为空', {}, 'invalidParams');
        if (overlay !== 'player') return assistReply(requestId, false, '电视当前没有正在播放的视频', {}, 'noPlayer');
        try { await mpv.addSubtitle(url, name); return assistReply(requestId, true, '字幕已加载'); }
        catch (e) { return assistReply(requestId, false, String(e), {}, 'targetUnavailable'); }
      }
      case 'pause':
      case 'resume': {
        if (overlay !== 'player') return assistReply(requestId, false, '电视当前没有正在播放的视频', {}, 'noPlayer');
        try {
          if (action === 'pause') await mpv.pause(); else await mpv.play();
          return assistReply(requestId, true, action === 'pause' ? '已暂停' : '已继续');
        } catch (e) { return assistReply(requestId, false, String(e), {}, 'internal'); }
      }
      case 'volumeUp':
      case 'volumeDown': {
        if (overlay !== 'player') return assistReply(requestId, false, '电视当前没有正在播放的视频', {}, 'noPlayer');
        try {
          const st = await mpv.getState();
          const cur = Math.round(Number((st as { volume?: number }).volume ?? 100));
          const next = Math.max(0, Math.min(100, cur + (action === 'volumeUp' ? 5 : -5)));
          await mpv.setVolume(next);
          return assistReply(requestId, true, `音量 ${next}`, { volume: next });
        } catch (e) { return assistReply(requestId, false, String(e), {}, 'internal'); }
      }
      case 'nextEpisode':
      case 'previousEpisode': {
        if (!currentEpisodes.length) return assistReply(requestId, false, '当前没有剧集列表', {}, 'noPlayer');
        const idx = currentEpisodes.findIndex((e) => e.url === currentPlayUrl);
        const target = idx < 0 ? 0 : Math.max(0, Math.min(currentEpisodes.length - 1, idx + (action === 'nextEpisode' ? 1 : -1)));
        playEpisode(target);
        return assistReply(requestId, true, `已切换到第 ${target + 1} 集`, { episode: target + 1 });
      }
      case 'direction':
      case 'confirm':
      case 'back': {
        // 对齐上游 tv_assist_navigation_intent.dart：只向当前焦点页面派发，
        // 不经过系统键盘或全局快捷键；返回是页面级操作，不模拟 Esc 以免退出应用。
        const intent = action === 'direction' ? str('direction') : action;
        const verdict = await tvAssistIntentDispatch(intent);
        if (!verdict.dispatched) {
          return assistReply(requestId, false, '本机正在确认或操作过快，手机导航未穿透', {}, verdict.reason);
        }
        if (action === 'back') { goBack(); return assistReply(requestId, true, '已返回'); }
        if (overlay !== 'player') {
          return assistReply(requestId, false, '电视当前页面不接受遥控操作', {}, 'targetUnavailable');
        }
        const keyMap: Record<string, string> = { up: 'ArrowUp', down: 'ArrowDown', left: 'ArrowLeft', right: 'ArrowRight' };
        const key = action === 'direction' ? (keyMap[intent] || '') : 'Enter';
        if (!key) return assistReply(requestId, false, '方向无效', {}, 'invalidParams');
        window.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));
        return assistReply(requestId, true, '已发送');
      }
      default:
        return assistReply(requestId, false, '电视不支持这个操作', {}, 'unknownAction');
    }
  } catch (e) {
    return assistReply(requestId, false, String(e), {}, 'internal');
  }
}

async function bindTvAssistActions() {
  await listen<TvAssistAction>('tv-assist-action', (e) => { void handleTvAssistAction(e.payload); });
}

/** 设备流转事件：接收推送请求 + 接收对方回传的播放进度。 */
async function bindLanFlowEvents() {
  await listen<{ id: string; payload: LanFlowPayload; remoteHost: string }>(
    'lan-flow-request',
    (e) => { showFlowConfirm(e.payload.id, e.payload.payload, e.payload.remoteHost); },
  );
  await listen<LanFlowProgress>('lan-flow-progress', (e) => {
    const p = e.payload;
    const key = p.sourceKey ? `${p.sourceKey}|${p.vodId || ''}` : p.vodName;
    const durationMs = p.durationMs || 0;
    void updateHistoryProgress({
      key,
      title: p.vodName,
      progress: durationMs > 0 ? p.positionMs / durationMs : 0,
      sourceKey: p.sourceKey || '',
      vodId: p.vodId || '',
      episodeName: p.episodeName,
      episodeIndex: p.episodeIndex,
      positionMs: p.positionMs,
      durationMs,
    }).then(() => showToast('流转播放进度已同步到本机历史')).catch(() => {});
  });
  // 用户上次开启了「允许被找到」：启动时恢复接收端，不主动广播。
  if (store.state?.settings?.flowReceiveEnabled) {
    void lanSetReceiveEnabled(true).catch(() => {});
  }
}

/* ============================================================
 * 一起看 Syncplay 联动：提供当前播放媒体 + 应用远端播放状态
 * ============================================================ */
/** 当前正在播放的媒体（一起看共享用）。优先源地址（可直接分享），无则内置代理地址。 */
function nowPlayingForParty(): { url: string; title: string; episode: string; duration: number } | null {
  if (overlay !== 'player' || !currentPlayUrl) return null;
  const url = currentPlaySourceUrl || currentPlayUrl;
  const idx = currentEpisodes.findIndex((e) => e.url === currentPlaySourceUrl || e.url === currentPlayUrl);
  const episode = idx >= 0 ? currentEpisodes[idx].name : '';
  return { url, title: currentTitle || '', episode, duration: 0 };
}

let lastSyncplayApplyAt = 0;
/** 应用远端播放状态到本机播放器：仅在显式 seek/pause 时联动，带冷却避免回声。 */
function applySyncplayRemote(position: number, paused: boolean, doSeek: boolean) {
  if (overlay !== 'player') return;
  const now = Date.now();
  // 日常心跳（不带 doSeek）也同步暂停态，但 seek 只在显式请求或冷却过时执行。
  void mpv.getState().then((st) => {
    if (paused !== st.paused) {
      if (paused) void mpv.pause().catch(() => {});
      else void mpv.play().catch(() => {});
    }
    if (doSeek || now - lastSyncplayApplyAt > 8000) {
      const delta = position - (st.timePos || 0);
      if (Number.isFinite(delta) && Math.abs(delta) > 1.5) {
        void mpv.seek(delta).catch(() => {});
        lastSyncplayApplyAt = now;
      }
    }
  }).catch(() => {});
}

/** 一起看：订阅 Rust 会话状态，驱动播放器进度上报开关。 */
async function bindSyncplayState() {
  await listen<{ connected: boolean }>('syncplay-state', (e) => {
    setSyncplayActive(!!e.payload?.connected);
  });
}
