import { icons } from '../components/icons';
import { renderUpstreamCopy } from '../v339-upstream-ui';
import {
  mpv, openExternal, launchExternalPlayer, setState, recordHistory, updateHistoryProgress, windowMinimize, windowClose, windowToggleFullscreen,
  windowSetAlwaysOnTop, windowTogglePip, windowFitVideo, windowStartDrag, logFrontend, prefetchUrl, networkKind, fetchText,
  syncplayPublish, subtitleSearch, subtitleDownload, subtitleSelectCached, relaySpeedStatus,
  sleepInhibitorAcquire, sleepInhibitorRelease, sleepInhibitorReleaseAll,
  timelinePreviewData, playbackInUseAdd, playbackInUseRemove,
  preloadNextEpisode, assistantWatchApply, assistantWatchMark, assistantWatchStatus,
  subtitleOffsetEphemeral, playerAssistantPrefsHandle,
  type EpisodeWatchStateStore,
  type TrackInfo, type Vod, type AppSettings, defaultSettings,
  type SubtitleCandidate, type SubtitleDownloadResult,
  normalizeHoldRate, holdRateLabel, type SkipSegment,
} from '../api';
import { trackLanguageLabel, NetworkSpeedSmoother } from '../matching-rules';
import { PLAYER_FIT_OPTIONS, normalizePlayerFit, playerFitLabel, playerFitMpvProps } from '../player-fit';
import { PlayerChromeAutoHide } from '../player-chrome';
import { isDanmakuBlocked } from '../danmaku-rules';
import {
  resolveDanmakuStyle, effectiveDanmakuFontSize, danmakuLaneCount, danmakuLaneY, danmakuSpeedFor,
  type DanmakuStyle,
} from '../danmaku-style';
import { parseDanmakuResponse, type DanmakuItem } from '../danmaku-parse';
import { readDanmakuEndpoints, seasonOf } from '../danmaku-endpoints';
import { DanmakuLaneSet, danmakuLookback, shouldResetSchedule } from '../danmaku-schedule';
import { showDanmakuSearchDialog } from '../danmaku-search';
import { BufferWatch } from '../buffer-watch';
import { loadSidecar, sortSidecars, type SubtitleSidecar } from '../subtitle-sidecar';
import { channelGridColumns, channelGridOffsetFor } from '../channel-grid';
import {
  createDriveSlowSwitch, recordDriveSample, shouldSwitchToChunk, isDriveCdnUrl,
  type DriveSlowSwitchState,
} from '../drive-slow-switch';
import { copyableText } from '../shortcuts';
import { NextEpisodeCountdown } from '../next-episode-countdown';
import {
  CODE_TO_KEY_ID, isShortcutBound, loadPlayerShortcuts, shortcutActionForKeyId,
} from '../player-shortcuts';
import { loadChromePrefs, visibleChromeOrder, type ChromeActionId } from '../chrome-prefs';
import {
  SubtitleOffsetStore, subtitleOffsetKey, playbackWorkKey, episodeStateKeyFor,
} from '../subtitle-offset-store';
import {
  SLEEP_TIMER_OFF, isSleepTimerActive, sleepRemainingMs, formatSleepDuration,
  startSleepForDuration, startSleepAtEndOfVideo, checkSleepExpired, handleSleepVideoEnded,
  type SleepTimerState,
} from '../sleep-timer';
import { swipeSeekTarget, isHorizontalSeekGesture, swipeSeekHint } from '../seek-gesture';
import { PlayDiagnosisRecorder, type PlayDiagnosisReport } from '../play-diagnosis';
import { parseVttIndex, findVttCue, PreviewImageCache, type VttIndex } from '../timeline-preview';
import { parsePrefetchSettings, prefetchBudget, migratedDownloadSettings } from '../prefetch-settings';
import { createTimelineSource, createCancel, type CompositeTimelineSource, type TimelineCancel, type TimelineUnitLoader } from '../timeline-source';
import { TIMELINE_BUDGET, runBoundedProvider, validateTimelineCrop } from '../timeline-budget';
import { paintTimelineMarks, clearTimelineMarks, type TimelineMark } from '../timeline-preview-painter';
import { tvIntentOf, isMediaKey, isVolumeKey } from '../tv-keys';
import { openV336Panel } from '../v336-panels';
import { v338CopyOf } from '../v338-upstream-copy';
import { loudnessFilterForMpv } from '../audio-loudness';
import { frameCaptureHandle } from '../api';
import { VolumeHud } from '../volume-hud';

/** 一起看是否已连接房间（由 main.ts 订阅 syncplay-state 更新）。 */
let syncplayActive = false;
let lastSyncplayPublishAt = 0;
export function setSyncplayActive(active: boolean) { syncplayActive = active; }

/** 播放器诊断日志：写进 Rust 运行日志（console 不落盘）。节流由调用点控制。 */
const pdiag = (msg: string) => { void logFrontend(`[Player] ${msg}`); };

/** 播放性能统计（对齐上游 `services/diagnostics/play_performance.dart`）。 */
export interface PlaybackPerformance {
  url: string;
  at: number;
  createMs: number;
  loadFileMs: number;
  firstFrameMs: number;
  success: boolean;
}

/** 最近播放性能样本（仅本次会话，最多 30 条，供诊断面板查看）。 */
const perfSamples: PlaybackPerformance[] = [];
export function recentPlaybackPerformance(): PlaybackPerformance[] {
  return [...perfSamples];
}

/** 匿名播放诊断报告（对齐上游 play_diagnosis.dart，仅本次会话，最多 10 条）。 */
const diagnosisReports: PlayDiagnosisReport[] = [];
export function recentDiagnosisReports(): PlayDiagnosisReport[] {
  return [...diagnosisReports];
}
function pushDiagnosisReport(report: PlayDiagnosisReport): void {
  diagnosisReports.unshift(report);
  if (diagnosisReports.length > 10) diagnosisReports.length = 10;
}

/** 轨道展示名：复用上游 track_language.dart 把 chi/eng/jpn 等转成中文。 */
const trackLabel = (t: TrackInfo, fallback: string): string => {
  const title = (t.title || '').trim();
  const lang = trackLanguageLabel(t.lang || '');
  if (title && lang && !title.toLowerCase().includes(lang)) return `${title} · ${lang}`;
  return title || lang || `${fallback} ${t.id}`;
};

export interface PlayerContext {
  title: string;
  url: string;
  vod?: Vod | null;
  settings?: AppSettings;
  /** 选集列表：名称 -> 播放直链 */
  episodes?: Array<{ name: string; url: string }>;
  /** 播放地址需要的请求头（部分站点鉴权必需） */
  headers?: Record<string, string>;
  /**
   * 同一次取链的多清晰度（对齐上游 EpisodeQualities）：当前集可选清晰度列表。
   * 只在本次播放生命周期使用，切换时用 onQualityChange 回传，不写历史/媒体库。
   */
  qualities?: Array<{ url: string; label: string; headers?: Record<string, string> }>;
  /** 当前清晰度标签（用于高亮）。 */
  qualityLabel?: string;
  /** 切换清晰度：调用方用新地址重新进播放器（保留进度）。 */
  onQualityChange?: (index: number) => void;
  onBack: () => void;
  /** 受控媒体服务器进度写回回调（对齐上游 media_server_sync.dart，仅已确认绑定时注入）。 */
  onProgress?: (positionMs: number, durationMs: number, played: boolean) => void;
  /** 设备流转：把当前播放地址推给同局域网的另一台 MisaTV（对齐上游 flow_client）。 */
  onFlow?: () => void;
  onPlayNext?: (index: number) => void;
  /**
   * 卡死换源重取：重新走 resolve_play 拿一条全新的 chunk 会话再进播放器。
   * 对齐上游「读不出索引→换源重取」——同一 chunk id 会话 reset 后 loadFile 同一
   * 地址无效（日志里 /raw 反复 206 + Connection reset by peer，进度一直 0）。
   * @param resumeAt 当前播放进度（秒），换源后必须从此处续播，对齐上游 startMs: resume。
   */
  onReload?: (resumeAt: number) => void;
  /**
   * 点播自动换线路（对齐上游 PlayerSettings.autoSwitchLine）：同一影片的
   * 多线路里切到下一条未屏蔽线路的同集续播。仅在 autoLineSwitch 开启、
   * 看门狗换源重取已达上限仍卡住时调用；返回是否成功切换。
   */
  onAutoLineSwitch?: (resumeAt: number) => boolean;
  /** 网盘直链持续低速时切换到本机净化代理取流（对齐上游 drive_slow_switch.dart）。 */
  onSlowSwitch?: () => void | Promise<void>;
  /** 随片字幕（对齐上游 PlayResult.sidecars）：仅本次取链使用，不写历史。 */
  sidecars?: SubtitleSidecar[];
  /** 对齐上游 _watchBuffer：Windows 网络点播连续缓冲进度不变时从当前进度重连一次。 */
  onBufferRetry?: (resumeMs: number, failed: boolean) => void | Promise<void>;
  /** 进入播放器时的续播起点（秒，换源重取用）；0 表示从头。对齐上游 startMs。 */
  resumeAt?: number;
  /** 跨源续播：同标题历史进度比例（0~1），在时长就绪后按近似时间点续播。 */
  resumeRatio?: number;
  /** 直播模式：对齐上游 live_player_page.dart 的专用控制栏与交互。 */
  live?: LivePlayerInfo;
  /**
   * 蜘蛛直播站点（虎牙/斗鱼等站名含「直播」）：没有 LivePlayerInfo，但内容是直播流。
   * 为 true 时屏蔽播放器内一切跳外部播放器/浏览器的入口（对齐上游 LivePlayerPage
   * 直播只在应用内播放的口径）。
   */
  liveSite?: boolean;
  // ==== 对齐上游 1.7.0 播放工具 ====
  /** 作品稳定 key（workKey），用于按剧记住倍速/字幕偏移/书签。 */
  workKey?: string;
  /** 成员作用域（对齐上游 LocalStore.readScopedStringForViewer）。 */
  memberId?: string;
  /** 当前集名称/序号/可信剪辑版本，用于单集状态键与字幕偏移记忆。 */
  episodeName?: string;
  episodeIndex?: number;
  versionId?: string;
  /** 订阅与来源标识，用于上游 playbackWorkKey。 */
  subscriptionKey?: string;
  sourceKey?: string;
  vodId?: string;
  /** 无痕会话不写入助手偏好与字幕偏移记忆。 */
  incognito?: boolean;
  /** 保存书签（对齐上游 playback bookmark）。 */
  onSaveBookmark?: (positionMs: number, label: string, episodeName: string) => void;
  /** 书签改名（对齐上游 assistant_part.dart「书签改名」）。 */
  onRenameBookmark?: (id: string, label: string) => void;
  /** 查询本作品已保存的书签（跳转用）。 */
  bookmarks?: Array<{ id: string; episodeName: string; positionMs: number; label: string; durationMs?: number }>;
  /** 观看事件上报（对齐上游 ViewingEvent，用于年度报告）。 */
  onViewingEvent?: (activeMs: number) => void;
  /** 读取按剧记住的倍速（对齐上游 per-title speed）。 */
  savedRate?: number;
  /** 保存按剧倍速。 */
  onSaveRate?: (rate: number) => void;
  /** 读取字幕偏移秒数（对齐上游 subtitle_shift）。 */
  savedSubShift?: number;
  /** 保存字幕偏移秒数。 */
  onSaveSubShift?: (sec: number) => void;
  /** 截图（对齐上游 frame_capture）。 */
  onScreenshot?: (path: string) => void;
  /** 离线下载当前视频（对齐上游 video_download_manager：断点续传 + 进度）。 */
  onDownload?: (url: string, title: string, headers: Record<string, string>) => void;
  /** 起播音量 0–100（对齐上游 PlayerSettings.volume）。 */
  initialVolume?: number;
  /** 音量变化回调（落盘到设置，下次启动恢复）。 */
  onVolumeChange?: (volume: number) => void;
  /** 播放性能统计回传（对齐上游 play_performance.dart）。 */
  onPerformance?: (metrics: PlaybackPerformance) => void;
  /** 片头片尾跳过记录全集（对齐上游 skip_segments.dart），key = `resource|episode`。 */
  skipSegments?: Record<string, SkipSegment>;
  /** 本作品资源 key（源 key|影片 id），用于解析资源级跳过设置。 */
  skipResourceKey?: string;
  /** 保存片头片尾设置（对齐上游 saveSkipSegment：资源级清理旧记录后写入当前一条）。 */
  onSaveSkip?: (intro: number, outro: number, label: string) => void;
  // ==== 播放器「详情」悬浮层（对齐上游 overlayMetrics / overlayVisible） ====
  /** 点播悬浮层要显示的指标 id；缺省取默认集。 */
  overlayMetrics?: string[];
  /** 直播悬浮层要显示的指标 id；缺省取默认集。 */
  liveOverlayMetrics?: string[];
  /** 悬浮层是否跨启动保持显示（对齐上游 overlayVisible）。 */
  overlayVisible?: boolean;
  /** 悬浮层字号（对齐上游 overlayFontSize，10~28）。 */
  overlayFontSize?: number;
  /** 保存悬浮层设置（指标 + 字号 + 显隐），由上层写回 AppSettings。 */
  onSaveOverlay?: (v: {
    overlayMetrics?: string[];
    liveOverlayMetrics?: string[];
    overlayVisible: boolean;
    overlayFontSize: number;
  }) => void;
}

/** 直播频道的一条线路（对齐上游 LiveLine）。 */
export interface LiveLine {
  name: string;
  url: string;
  ua?: string;
  referer?: string;
  origin?: string;
  tvgId?: string;
  tvgName?: string;
  epg?: string;
}

/** 直播播放器上下文（对齐上游 LivePlayerPage 的构造参数）。 */
export interface LivePlayerInfo {
  /** 频道名（顶栏主标题，如 CCTV1） */
  channelName: string;
  /** 订阅源显示名（顶栏副标题，如 Kimentanm） */
  sourceName: string;
  /** 当前线路名（如 源1） */
  lineName: string;
  /** 本频道全部线路 */
  lines: LiveLine[];
  /** 当前线路下标 */
  lineIndex: number;
  /** 全部分组（换台菜单用），每组含频道列表 */
  groups: Array<{ name: string; channels: LiveLine[] }>;
  /** EPG：正在播 / 下一档 / 当前节目进度百分比（可选） */
  epgNow?: string;
  epgNext?: string;
  epgProgress?: number;
  /** 切线路（顶栏「N 条线路」+ 菜单） */
  onSwitchLine?: (line: LiveLine) => void;
  /** 换台（底栏「换台」菜单） */
  onSwitchChannel?: (ch: LiveLine) => void;
  /** 刷新当前线路（底栏刷新按钮） */
  onRefresh?: () => void;
  /** 详情面板内容（底栏「详情」） */
  onDetail?: () => void;
}

/** 播放器「详情」悬浮层指标定义（对齐上游 kPlayerOverlayMetrics / kLivePlayerOverlayMetrics）。 */
export interface OverlayMetricDef {
  id: string;
  label: string;
  corner: 'tl' | 'tr' | 'bl' | 'br';
}

/** 点播播放器可显示指标全集（顺序即悬浮层内行序）。 */
export const PLAYER_OVERLAY_METRICS: OverlayMetricDef[] = [
  { id: 'title', label: '剧名', corner: 'tl' },
  { id: 'episode', label: '集数', corner: 'tl' },
  { id: 'resolution', label: '分辨率', corner: 'tl' },
  { id: 'fps', label: '帧率', corner: 'tl' },
  { id: 'codec', label: '视频编码', corner: 'tl' },
  { id: 'format', label: '容器格式', corner: 'tl' },
  { id: 'source', label: '来源站点', corner: 'tl' },
  { id: 'line', label: '线路', corner: 'tl' },
  { id: 'clock', label: '当前时间', corner: 'tr' },
  { id: 'progress', label: '播放进度', corner: 'bl' },
  { id: 'remaining', label: '剩余时间', corner: 'bl' },
  { id: 'net', label: '实时网速', corner: 'br' },
  { id: 'buffer', label: '缓冲时长', corner: 'br' },
  { id: 'audio', label: '音频编码', corner: 'br' },
  { id: 'volume', label: '音量', corner: 'br' },
  { id: 'rate', label: '播放倍速', corner: 'br' },
];

/** 直播播放器可显示指标全集（对齐上游 kLivePlayerOverlayMetrics）。 */
export const LIVE_OVERLAY_METRICS: OverlayMetricDef[] = [
  { id: 'title', label: '频道', corner: 'tl' },
  { id: 'group', label: '分组', corner: 'tl' },
  { id: 'resolution', label: '分辨率', corner: 'tl' },
  { id: 'fps', label: '帧率', corner: 'tl' },
  { id: 'codec', label: '视频编码', corner: 'tl' },
  { id: 'format', label: '容器格式', corner: 'tl' },
  { id: 'source', label: '直播源', corner: 'tl' },
  { id: 'line', label: '线路', corner: 'tl' },
  { id: 'clock', label: '当前时间', corner: 'tr' },
  { id: 'status', label: '直播状态', corner: 'tr' },
  { id: 'epg', label: '正在播', corner: 'bl' },
  { id: 'epg_next', label: '下一档', corner: 'bl' },
  { id: 'epg_progress', label: '节目进度', corner: 'bl' },
  { id: 'net', label: '实时码率', corner: 'br' },
  { id: 'buffer', label: '缓冲时长', corner: 'br' },
  { id: 'audio', label: '音频编码', corner: 'br' },
  { id: 'volume', label: '音量', corner: 'br' },
];

export const DEFAULT_PLAYER_OVERLAY_METRICS = ['title', 'episode', 'resolution', 'clock', 'progress', 'net'];
export const DEFAULT_LIVE_OVERLAY_METRICS = ['title', 'group', 'resolution', 'clock', 'epg', 'epg_next', 'net'];

function esc(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

/** 格式化时长（对齐上游 _fmt）：非法值/超大值一律归零，避免 mpv 属性偶发
 *  未初始化内存值（实测 4.05E29、89128.96）显示成「123288:44:48」。 */
function fmt(sec: number): string {
  if (!isFinite(sec) || sec < 0 || sec > 1.0e9) sec = 0;
  const h = Math.floor(sec / 3600);
  const m = Math.floor((sec % 3600) / 60);
  const s = Math.floor(sec % 60);
  const mm = h > 0 ? String(m).padStart(2, '0') : String(m);
  return `${h > 0 ? h + ':' : ''}${mm}:${String(s).padStart(2, '0')}`;
}

export function renderPlayer(ctx: PlayerContext): string {
  const settings = ctx.settings ?? defaultSettings;
  const episodes = ctx.episodes ?? [];
  const live = ctx.live;
  // 直播专用控制栏：1:1 对齐上游 live_player_page.dart（用户截图）。
  // 顶栏：返回 · 频道名 · 「线路 · 订阅源」（+EPG）+ 置顶/画中画/N条线路/电源；
  // 底栏：播放/暂停 · 音量 · 换台 + 右侧 详情/诊断/刷新/全屏；直播无进度条。
  const topBar = live ? `
      <div class="player-top player-top--live" id="player-top">
        <button class="icon-btn" data-player-back>${icons.back}</button>
        <div class="player-top__title" data-tauri-drag-region>
          <strong>${esc(live.channelName)}</strong>
          <small>${esc(live.lineName)} · ${esc(live.sourceName)}</small>
          ${live.epgNow ? `<small class="player-top__epg">正在播 ${esc(live.epgNow)}</small>` : ''}
          ${live.epgNext ? `<small class="player-top__epg player-top__epg--next">下一档 ${esc(live.epgNext)}</small>` : ''}
        </div>
        <span class="player-top__actions">
          <button class="icon-btn" id="btn-live-on-top" title="窗口置顶">${icons.pin}</button>
          <button class="icon-btn" id="btn-key-help" title="按键提示（H / F1）">${icons.details}</button>
          <button class="icon-btn" id="btn-live-pip" title="画中画/小窗">${icons.pip}</button>
          ${live.lines.length > 1 ? `<button class="icon-btn player-text-btn" id="btn-live-lines" title="切换线路">${icons.list}<span class="player-text-btn__label">${live.lines.length} 条线路</span></button>` : ''}
          <button class="icon-btn" id="btn-win-close" title="退出软件">${icons.power}</button>
        </span>
      </div>` : `
      <div class="player-top" id="player-top">
        <button class="icon-btn" data-player-back>${icons.back}</button>
        <div class="player-top__title" data-tauri-drag-region>
          <strong>${esc(ctx.title)}</strong>
          <small>${esc(ctx.episodes?.[0]?.name ?? '第01集')}${ctx.vod?.source ? ` · ${esc(ctx.vod.source)}` : ''}</small>
        </div>
        <span class="player-top__actions">
          <button class="icon-btn" id="btn-pin" title="窗口置顶（仅本次播放生效）">${icons.pin}</button>
          <button class="icon-btn" id="btn-flow" title="设备流转：推送到同局域网设备">${icons.devices}</button>
          <button class="icon-btn" id="btn-cast" title="画中画 / 小窗播放">${icons.cast}</button>
          <button class="icon-btn" id="btn-episodes" title="播放列表">${icons.list}</button>
          <button class="icon-btn" id="btn-win-min" title="最小化">${icons.minimize}</button>
          <button class="icon-btn" id="btn-win-close" title="关闭">${icons.power}</button>
        </span>
      </div>`;
  const bottomBar = live ? `
      <div class="player-controls player-controls--live" id="player-controls">
        <div class="player-row">
          <div class="player-row__left">
            <button class="icon-btn" id="btn-play">${icons.play}</button>
            <button class="icon-btn" id="btn-volume-toggle" title="音量：点按静音，上下拖动调节">${icons.volume}</button>
            <button class="icon-btn player-text-btn" id="btn-live-channels" title="切换频道">${icons.grid}<span class="player-text-btn__label">换台</span></button>
          </div>
          <div class="player-row__right">
            <button class="icon-btn player-text-btn" id="btn-live-detail" title="播放详情 / 选择线路">${icons.analytics}<span class="player-text-btn__label">详情</span></button>
            <button class="icon-btn player-text-btn" id="btn-live-diagnose" title="本次播放诊断">${icons.monitorHeart}<span class="player-text-btn__label">诊断</span></button>
            <button class="icon-btn" id="btn-live-refresh" title="刷新（重新取流）">${icons.refresh}</button>
            <button class="icon-btn" id="btn-fullscreen" title="全屏（Enter）">${icons.fullscreen}</button>
          </div>
        </div>
      </div>` : `
      <div class="player-controls" id="player-controls">
        <div class="player-progress-row" id="player-progress-row">
          <span class="player-time" id="player-time">0:00</span>
          <div class="player-progress" id="player-progress">
            <div class="player-progress__buffer" id="player-progress-buffer"></div>
            <div class="player-progress__fill" id="player-progress-fill"></div>
            <div class="player-progress__thumb" id="player-progress-thumb"></div>
            <div class="player-chapters" id="player-chapters"></div>
            <div class="player-progress__preview" id="player-progress-preview" hidden></div>
          </div>
          <span class="player-time" id="player-time-total">0:00</span>
        </div>
        <div class="player-row">
          <div class="player-row__left">
            <button class="icon-btn" id="btn-prev" title="上一集">${icons.prev}</button>
            <button class="icon-btn" id="btn-play">${icons.play}</button>
            <button class="icon-btn" id="btn-next" title="下一集">${icons.next}</button>
            <button class="icon-btn" id="btn-loop" title="循环播放（关）">${icons.loop}</button>
            <button class="icon-btn" id="btn-volume-toggle" title="音量：点按静音，上下拖动调节">${icons.volume}</button>
          </div>
          <div class="player-row__right">
            <button class="icon-btn player-text-btn" id="btn-bookmark" title="书签（对齐上游 playback bookmark）">${icons.pin}<span class="player-text-btn__label">书签</span></button>
            <button class="icon-btn player-text-btn" id="btn-offline-download" title="离线下载（对齐上游 video_download）">${icons.download}<span class="player-text-btn__label">下载</span></button>
            <button class="icon-btn player-text-btn" id="btn-screenshot" title="画面截图（对齐上游 frame_capture）">${icons.crop}<span class="player-text-btn__label">截图</span></button>
            <button class="icon-btn player-text-btn" id="btn-danmaku" title="字幕">${icons.subtitle}<span class="player-text-btn__label">字幕</span></button>
            <button class="icon-btn player-text-btn" id="btn-danmaku-search" title="搜索弹幕（对齐上游 DanmakuSearchDialog）">${icons.search ?? icons.subtitle}<span class="player-text-btn__label">搜弹幕</span></button>
            <button class="icon-btn player-text-btn" id="btn-skip" title="跳过片头/片尾">${icons.timer}<span class="player-text-btn__label">跳过</span></button>
            <button class="icon-btn player-text-btn" id="btn-rate" title="倍速">${icons.speed}<span class="player-text-btn__label">${settings.defaultRate.toFixed(2).replace(/0$/, '')}×</span></button>
            ${(ctx.qualities?.length ?? 0) > 1 ? `<button class="icon-btn player-text-btn" id="btn-quality" title="清晰度（本次取链可选）">${icons.filter}<span class="player-text-btn__label">${esc(ctx.qualityLabel || '清晰度')}</span></button>` : ''}
            <button class="icon-btn player-text-btn" id="btn-aspect" title="画面比例/裁剪">${icons.crop}<span class="player-text-btn__label">裁剪</span></button>
            <button class="icon-btn player-text-btn" id="btn-detail" title="播放详情/均衡器">${icons.tune}<span class="player-text-btn__label">均衡</span></button>
            <button class="icon-btn player-text-btn" id="btn-settings" title="播放设置">${icons.details}<span class="player-text-btn__label">设置</span></button>
            <button class="icon-btn player-text-btn" id="btn-cast2" title="画中画">${icons.cast}<span class="player-text-btn__label">画中画</span></button>
            <button class="icon-btn player-text-btn" id="btn-fullscreen" title="全屏（Enter）">${icons.fullscreen}<span class="player-text-btn__label">全屏</span></button>
          </div>
        </div>
      </div>`;
  return `
    <div class="player-page${live ? ' player-page--live' : ''}" id="page-player">
      <div class="player-surface" id="player-surface">
        <div class="player-surface__placeholder">正在初始化播放器…</div>
      </div>
      <canvas class="danmaku-canvas" id="danmaku-canvas" style="display:${settings.danmakuEnabled ? 'block' : 'none'}"></canvas>
      <div class="player-details-overlay" id="player-details-overlay" style="display:none">
        <div class="player-details-overlay__corner player-details-overlay__tl" data-corner="tl"></div>
        <div class="player-details-overlay__corner player-details-overlay__tr" data-corner="tr"></div>
        <div class="player-details-overlay__corner player-details-overlay__bl" data-corner="bl"></div>
        <div class="player-details-overlay__corner player-details-overlay__br" data-corner="br"></div>
      </div>

      ${topBar}

      <div class="player-center" id="player-center">
        <button class="player-round" id="btn-back10" title="上一集">${icons.prev}</button>
        <button class="player-round player-round--main" id="btn-big-play">${icons.play}</button>
        <button class="player-round" id="btn-forward10" title="下一集">${icons.next}</button>
      </div>

      <div class="player-loading" id="player-loading" hidden aria-label="正在加载视频">
        <span class="player-loading__spinner"></span>
      </div>

      ${bottomBar}

      <div class="player-sheet" id="player-sheet" style="display:none"></div>
      <div class="toast" id="player-toast" style="display:none"></div>
      <div class="player-volume" id="player-volume" style="display:none">
        <div class="player-volume__bar" id="player-volume-bar" title="上下拖动调节音量">
          <div class="player-volume__fill" id="player-volume-fill"></div>
        </div>
        <span id="player-volume-text">100%</span>
      </div>
    </div>`;
}

/**
 * 弹幕层：对齐上游 danmaku_settings.dart 的字号/区域/速度/透明度、
 * danmaku_xml.dart 的时间轴与 danmaku_overlay.dart 的惰性窗口排轨。
 */
class DanmakuLayer {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D | null;
  private items: Array<{
    text: string; x: number; y: number; speed: number; color: string;
    size: number; type: 'scroll' | 'top' | 'bottom'; life: number; bornAt: number;
    textWidth: number;
  }> = [];
  private raf = 0;
  private lastFrame = 0;
  private lanes: DanmakuLaneSet | null = null;
  private lastItemTime: number | null = null;
  style: DanmakuStyle;
  blockWords: readonly string[] = [];

  constructor(canvas: HTMLCanvasElement, style: DanmakuStyle, blockWords: readonly string[] = []) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.style = style;
    this.blockWords = blockWords;
    this.resize();
  }
  private resetLanes() {
    const rect = this.canvas.getBoundingClientRect();
    const count = danmakuLaneCount(this.style, rect.height);
    this.lanes = new DanmakuLaneSet(count, Math.min(3, count));
    this.lastItemTime = null;
  }
  resize() {
    const rect = this.canvas.getBoundingClientRect();
    const dpr = window.devicePixelRatio || 1;
    this.canvas.width = Math.max(1, rect.width * dpr);
    this.canvas.height = Math.max(1, rect.height * dpr);
    if (this.ctx) this.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    this.resetLanes();
  }
  /** 对齐上游 _DanmakuSchedule.advance：大跨度跳转或回退时重建轨道，避免永久拥堵。 */
  syncTimeline(nowSec: number, maxLength = 0) {
    if (shouldResetSchedule(this.lastItemTime, nowSec)) {
      this.resetLanes();
      this.items = [];
      this.lastItemTime = nowSec;
    } else {
      this.lastItemTime = nowSec;
    }
    if (maxLength > 0 && this.lanes) {
      const rect = this.canvas.getBoundingClientRect();
      const lookback = danmakuLookback(rect.width, effectiveDanmakuFontSize(this.style), maxLength, this.style.speed);
      if (nowSec - (this.lastItemTime ?? nowSec) > lookback + 30) this.resetLanes();
    }
  }
  push(text: string, item?: Partial<DanmakuItem>) {
    if (isDanmakuBlocked(text, this.blockWords) || !text.trim()) return;
    const ctx = this.ctx;
    if (!ctx || !this.lanes) return;
    const rect = this.canvas.getBoundingClientRect();
    const size = item?.size
      ? Math.max(12, item.size * this.style.scale)
      : effectiveDanmakuFontSize(this.style);
    const type = item?.type === 'top' ? 'top' : item?.type === 'bottom' ? 'bottom' : 'scroll';
    // 没有空轨时不创建文本排版对象（对齐上游 _DanmakuLanes.reserve）。
    const t = typeof item?.time === 'number' && Number.isFinite(item.time)
      ? item.time + this.style.offsetSec
      : performance.now() / 1000;
    if (shouldResetSchedule(this.lastItemTime, t)) this.resetLanes();
    this.lastItemTime = t;
    const slot = this.lanes.reserve(0, t, type, rect.width, () => {
      ctx.font = `600 ${size}px system-ui, sans-serif`;
      return ctx.measureText(text).width;
    }, danmakuSpeedFor(this.style, Math.random() * 0.2 - 0.1));
    if (!slot) return;
    const laneHeight = effectiveDanmakuFontSize(this.style) * 1.35;
    const regionHeight = rect.height * this.style.regionRatio;
    const y = slot.type === 'bottom'
      ? Math.min(rect.height - laneHeight * 0.8, regionHeight - laneHeight - slot.lane * laneHeight + laneHeight * 0.8)
      : danmakuLaneY(this.style, rect.height, slot.lane);
    const x = slot.type === 'scroll' ? rect.width : rect.width * 0.5;
    this.items.push({
      text,
      x,
      y,
      speed: slot.speed,
      color: item?.color || ['#ffffff', '#ffd76e', '#8be0ff', '#ff9ec7', '#a8d99b'][Math.floor(Math.random() * 5)],
      size,
      type: slot.type,
      life: slot.life,
      bornAt: performance.now() / 1000,
      textWidth: ctx.measureText(text).width,
    });
    if (this.items.length > 240) this.items.shift();
    if (!this.raf) { this.lastFrame = performance.now(); this.loop(); }
  }
  clear() { this.items = []; this.resetLanes(); }
  private loop = () => {
    const ctx = this.ctx;
    if (!ctx) { this.raf = 0; return; }
    const now = performance.now();
    const dt = Math.min(0.1, Math.max(0, (now - this.lastFrame) / 1000));
    this.lastFrame = now;
    const rect = this.canvas.getBoundingClientRect();
    ctx.clearRect(0, 0, rect.width, rect.height);
    ctx.globalAlpha = this.style.opacity;
    const nowSec = now / 1000;
    const alive: typeof this.items = [];
    for (const it of this.items) {
      if (it.type === 'scroll') it.x -= it.speed * dt;
      ctx.font = `600 ${it.size}px system-ui, sans-serif`;
      ctx.fillStyle = 'rgba(0,0,0,.45)';
      const drawX = it.type === 'scroll' ? it.x : it.x - it.textWidth / 2;
      if (nowSec - it.bornAt <= it.life + 0.5
        && (it.type !== 'scroll' || (it.x + it.textWidth > 0 && it.x < rect.width))) {
        ctx.fillText(it.text, drawX + 1, it.y + 1);
        ctx.fillStyle = it.color;
        ctx.fillText(it.text, drawX, it.y);
        alive.push(it);
      }
    }
    this.items = alive;
    if (this.items.length) this.raf = requestAnimationFrame(this.loop);
    else this.raf = 0;
  };
  stop() { if (this.raf) cancelAnimationFrame(this.raf); this.raf = 0; this.clear(); }
}

export async function bindPlayer(root: HTMLElement, ctx: PlayerContext) {
  const { onBack } = ctx;
  const s = ctx.settings ?? defaultSettings;
  const episodes = ctx.episodes ?? [];
  const page = root.querySelector<HTMLElement>('#page-player')!;
  const surface = root.querySelector<HTMLElement>('#player-surface')!;
  // v2.97 播放助手偏好（对齐上游 player_assistant_prefs.dart）：
  // 成员作用域快捷键 / 控制栏排序隐藏 / 字幕毫秒偏移记忆 / 下一集倒计时。
  const assistantMember = ctx.memberId || 'viewer-default';
  const playerShortcuts = loadPlayerShortcuts(assistantMember);
  const chromePrefs = loadChromePrefs(assistantMember);
  const subtitleOffsetStore = new SubtitleOffsetStore(assistantMember, Boolean(ctx.incognito));
  const assistantWorkKey = ctx.workKey || (ctx.subscriptionKey && ctx.sourceKey && ctx.vodId
    ? playbackWorkKey(ctx.subscriptionKey, ctx.sourceKey, ctx.vodId) : '');
  const subOffsetKey = assistantWorkKey
    ? subtitleOffsetKey(assistantWorkKey, ctx.episodeName ?? ctx.title, ctx.episodeIndex ?? 0, ctx.versionId)
    : '';
  const watchStateKey = assistantWorkKey
    ? episodeStateKeyFor(assistantWorkKey, ctx.episodeName ?? ctx.title, ctx.episodeIndex ?? 0, ctx.versionId)
    : '';
  const watchStateStorageKey = `misatv.episodeWatchStates.${assistantMember}`;
  let lastWatchStateAt = 0;
  const loadWatchState = (): EpisodeWatchStateStore => {
    try {
      const raw = localStorage.getItem(watchStateStorageKey);
      if (raw) return JSON.parse(raw) as EpisodeWatchStateStore;
    } catch { /* 忽略损坏状态 */ }
    return { entries: {}, deleted: {}, generation: 0, clearGeneration: 0 };
  };
  const saveWatchState = (st: EpisodeWatchStateStore) => {
    if (ctx.incognito) return;
    try { localStorage.setItem(watchStateStorageKey, JSON.stringify(st)); } catch { /* 忽略配额 */ }
  };
  // 控制栏动作排序与隐藏（settings 永不隐藏）。
  const CHROME_BUTTON_MAP: Partial<Record<ChromeActionId, string>> = {
    episodes: '#btn-episodes', lines: '#btn-quality', danmaku: '#btn-danmaku',
    skip: '#btn-skip', details: '#btn-detail', diagnosis: '#btn-live-diagnose',
    speed: '#btn-rate', refresh: '#btn-live-refresh', volume: '#btn-volume-toggle',
  };
  const chromeRight = root.querySelector<HTMLElement>('#player-controls .player-row__right');
  if (chromeRight) {
    const visible = visibleChromeOrder(chromePrefs);
    const mapped: HTMLElement[] = [];
    for (const id of visible) {
      const sel = CHROME_BUTTON_MAP[id];
      if (!sel || id === 'settings') continue;
      const el = chromeRight.querySelector<HTMLElement>(sel);
      if (el) mapped.push(el);
    }
    for (const [id, sel] of Object.entries(CHROME_BUTTON_MAP)) {
      if (id === 'settings') continue;
      const el = chromeRight.querySelector<HTMLElement>(sel!);
      if (el) el.hidden = !visible.includes(id as ChromeActionId);
    }
    // 只对已映射按钮重排，未映射按钮保持原顺序，避免打乱直播专用控件。
    let anchor: HTMLElement | null = null;
    for (const el of mapped) {
      if (anchor) chromeRight.insertBefore(el, anchor.nextSibling);
      else chromeRight.insertBefore(el, chromeRight.firstChild);
      anchor = el;
    }
  }
  // 播放诊断匿名采集（对齐上游 diagnostics/play_diagnosis.dart）：不收自由文本。
  const diagnosis = new PlayDiagnosisRecorder();
  const diagnosisReq = diagnosis.beginRequest(ctx.live ? 'live' : 'vod', 'warm', ctx.url, ctx.workKey);
  let diagnosisAttempt = 0;
  diagnosis.stage('init', 'unknown', diagnosisReq, diagnosisAttempt);
  // 本地文件占用守卫（对齐上游 playback/playback_in_use.dart）：
  // 播放中的下载/本地文件登记到 Rust owner 文件，下载删除守卫据此拒绝删除。
  let localPath = '';
  if (/^file:/i.test(ctx.url || '')) {
    localPath = decodeURIComponent(ctx.url.replace(/^file:\/\//i, ''))
      .replace(/^\/([a-zA-Z]:)/, '$1')
      .replace(/\//g, '\\');
    void playbackInUseAdd(localPath).catch(() => {});
  }
  // 小窗状态：Rust 侧 windowTogglePip 是切换语义，前端需记住当前是否处于小窗，
  // 离开播放器时只在真处于小窗时退出一次（否则 cleanup 会误把正常窗口切成小窗）。
  let pipActive = false;

  // 下一集倒计时（对齐上游 NextEpisodeCountdown）：默认 5 秒，可取消/立即播放，只触发一次。
  const countdown = new NextEpisodeCountdown();
  let countdownUrl = '';
  let countdownNextIdx = -1;
  const countdownEl = document.createElement('div');
  countdownEl.className = 'next-episode-countdown';
  countdownEl.style.cssText = 'position:absolute;right:20px;bottom:100px;z-index:30;display:none;align-items:center;gap:10px;padding:10px 14px;border-radius:10px;background:rgba(0,0,0,.86);color:#fff;font-size:13px;box-shadow:0 4px 18px rgba(0,0,0,.45);';
  const showCountdown = () => { countdownEl.style.display = 'flex'; };
  const hideCountdown = () => { countdownEl.style.display = 'none'; };
  countdownEl.innerHTML = '<span class="next-episode-countdown__text">即将播放下一集</span><button class="setting-chip" data-countdown-now>立即播放</button><button class="setting-chip" data-countdown-cancel>取消</button>';
  countdownEl.querySelector('[data-countdown-now]')?.addEventListener('click', () => countdown.playNow());
  countdownEl.querySelector('[data-countdown-cancel]')?.addEventListener('click', () => {
    countdown.cancel();
    hideCountdown();
  });
  surface.appendChild(countdownEl);
  countdown.onTick = (left) => {
    const label = countdownEl.querySelector<HTMLElement>('.next-episode-countdown__text');
    if (label) label.textContent = `${left} 秒后播放下一集`;
  };
  countdown.onElapsed = () => {
    hideCountdown();
    const idx = countdownNextIdx;
    if (idx >= 0) ctx.onPlayNext?.(idx);
  };

  // 「允许拖动小窗」：小窗尺寸下按住画面即可拖动窗口（对齐上游 miniWindowDrag）。
  if (s.miniWindowDrag) {
    surface.addEventListener('pointerdown', (e) => {
      if (e.button === 0 && window.innerWidth <= 720) {
        void windowStartDrag().catch(() => {});
      }
    });
  }
  const playBtn = root.querySelector<HTMLButtonElement>('#btn-play')!;
  const bigPlay = root.querySelector<HTMLButtonElement>('#btn-big-play')!;
  // 直播模式无进度条，这些节点不存在：用可空引用，所有写入点以 ?. 保护。
  const fill = root.querySelector<HTMLElement>('#player-progress-fill');
  const thumb = root.querySelector<HTMLElement>('#player-progress-thumb');
  const timeEl = root.querySelector<HTMLElement>('#player-time');
  const totalEl = root.querySelector<HTMLElement>('#player-time-total');
  const controls = root.querySelector<HTMLElement>('#player-controls')!;
  const top = root.querySelector<HTMLElement>('#player-top')!;
  const sheet = root.querySelector<HTMLElement>('#player-sheet')!;
  const toastEl = root.querySelector<HTMLElement>('#player-toast')!;
  const volumeBox = root.querySelector<HTMLElement>('#player-volume')!;
  const volumeFill = root.querySelector<HTMLElement>('#player-volume-fill')!;
  const volumeText = root.querySelector<HTMLElement>('#player-volume-text')!;
  const canvas = root.querySelector<HTMLCanvasElement>('#danmaku-canvas')!;

  let toastTimer = 0;
  const toast = (msg: string) => {
    toastEl.textContent = msg;
    toastEl.style.display = 'block';
    clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => (toastEl.style.display = 'none'), 1500);
  };
  // ---- 睡眠定时（对齐上游 player/sleep_timer.dart）：固定时长 / 播完当前视频 ----
  const sleepBtn = root.querySelector<HTMLButtonElement>('#btn-sleep');
  let sleepState: SleepTimerState = { ...SLEEP_TIMER_OFF };
  const syncSleepUi = () => {
    const active = isSleepTimerActive(sleepState);
    sleepBtn?.classList.toggle('is-active', active);
    const leftEl = sheet.querySelector<HTMLElement>('#sleep-left');
    if (leftEl) {
      const left = sleepRemainingMs(sleepState, Date.now());
      leftEl.textContent = left === null
        ? '当前设置：播完这一集后暂停，不会自动连播。'
        : `剩余 ${formatSleepDuration(left)}，到点自动暂停。`;
    }
    const label = sleepBtn?.querySelector<HTMLElement>('.player-text-btn__label');
    if (label) {
      const left = sleepRemainingMs(sleepState, Date.now());
      label.textContent = left === null
        ? (active ? '本集播完' : '睡眠')
        : (active ? `剩余 ${formatSleepDuration(left)}` : '睡眠');
    }
  };
  const armSleep = (mode: 'off' | 'endOfVideo' | number) => {
    if (mode === 'off') {
      sleepState = { ...SLEEP_TIMER_OFF };
      toast('已关闭睡眠定时');
    } else if (mode === 'endOfVideo') {
      sleepState = startSleepAtEndOfVideo();
      toast('播完当前视频后自动暂停，不连播下一集');
    } else {
      sleepState = startSleepForDuration(mode * 60_000, Date.now());
      toast(`${mode} 分钟后自动暂停`);
    }
    syncSleepUi();
  };
  const sleepExpiredPause = () => {
    const res = checkSleepExpired(sleepState, Date.now());
    sleepState = res.state;
    if (!res.expired) return;
    syncSleepUi();
    void mpv.pause().catch(() => {});
    toast('睡眠定时已到点，播放已暂停');
  };
  /** 视频播完时由片尾跳过 / 自动连播调用：返回 true 表示暂停且不切下一集。 */
  const sleepEndedPause = (): boolean => {
    const res = handleSleepVideoEnded(sleepState);
    sleepState = res.state;
    if (!res.shouldPause) return false;
    syncSleepUi();
    void mpv.pause().catch(() => {});
    toast('睡眠定时：已播完当前视频，暂停播放');
    return true;
  };
  const openSleepSheet = () => {
    const opts: Array<{ m: 'off' | 'endOfVideo' | number; label: string }> = [
      { m: 'off', label: '关闭' },
      { m: 15, label: '15 分钟' },
      { m: 30, label: '30 分钟' },
      { m: 45, label: '45 分钟' },
      { m: 60, label: '60 分钟' },
      { m: 90, label: '1 小时 30 分' },
      { m: 120, label: '2 小时' },
      { m: 'endOfVideo', label: '播完当前视频后暂停（不连播）' },
    ];
    const left = sleepRemainingMs(sleepState, Date.now());
    sheet.innerHTML = `<div class="player-sheet__head">睡眠定时 <button data-sheet-close>✕</button></div>
      <div class="set-hint" style="margin-bottom:8px">${isSleepTimerActive(sleepState)
        ? (left === null ? '当前设置：播完这一集后暂停，不会自动连播。' : `剩余 ${formatSleepDuration(left)}，到点自动暂停。`)
        : '到点自动暂停播放，适合躺着看片时使用。'}</div>
      <div class="panel__title">定时时长</div>
      <div class="setting-chips">
        ${opts.map((o) => {
          const selected = o.m === 'off'
            ? !isSleepTimerActive(sleepState)
            : o.m === 'endOfVideo'
              ? sleepState.mode === 'endOfVideo'
              : sleepState.mode === 'duration' && sleepState.totalMs === Number(o.m) * 60_000;
          return `<button class="setting-chip${selected ? ' is-active' : ''}" data-sleep-mode="${o.m}">${o.label}</button>`;
        }).join('')}
      </div>
      <div class="set-hint" style="margin-top:8px">「播完当前视频」会跳过自动连播，等你自己决定看下一集。</div>
      ${isSleepTimerActive(sleepState) ? `<div class="panel__title" id="sleep-left">${left === null ? '当前设置：播完这一集后暂停，不会自动连播。' : `剩余 ${formatSleepDuration(left)}，到点自动暂停。`}</div>` : ''}`;
    sheet.style.display = 'block';
    sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => (sheet.style.display = 'none'));
    sheet.querySelectorAll<HTMLElement>('[data-sleep-mode]').forEach((b) =>
      b.addEventListener('click', () => {
        const raw = b.dataset.sleepMode ?? 'off';
        armSleep(raw === 'off' || raw === 'endOfVideo' ? raw : Number(raw));
        sheet.style.display = 'none';
      }),
    );
  };
  sleepBtn?.addEventListener('click', (e) => { e.stopPropagation(); openSleepSheet(); });
  window.setInterval(sleepExpiredPause, 1000);
  window.addEventListener('focus', sleepExpiredPause);
  syncSleepUi();

  const setLabel = (btn: HTMLElement | null, text: string) => {
    const label = btn?.querySelector<HTMLElement>('.player-text-btn__label');
    if (label) label.textContent = text;
  };

  let playing = false;
  let duration = 0;
  let lastPos = 0;
  /** 下一集首片预加载是否已触发（对齐上游 NextEpisodePreload._attempted，每集只预热一次）。 */
  let nextPreloadFired = false;
  let controlsTimer = 0;
  let started = false;
  // 加载提示独立于控制栏淡入淡出，且与错误面板互斥（对齐上游 showLoading / showError）。
  let loadPending = true;
  const loadingEl = root.querySelector<HTMLElement>('#player-loading');
  const centerEl = root.querySelector<HTMLElement>('#player-center');
  const syncLoading = () => {
    const placeholder = surface.querySelector<HTMLElement>('.player-surface__placeholder');
    const showError = placeholder?.style.pointerEvents === 'auto';
    const showLoading = loadPending && !showError;
    if (loadingEl) loadingEl.hidden = !showLoading;
    if (centerEl) centerEl.style.visibility = showLoading || showError ? 'hidden' : '';
  };
  syncLoading();
  // 观看统计累计（对齐上游 ViewingSessionTracker，离开页面时上报）。
  let viewingActiveMs = 0;
  let viewingStartedAt = 0;
  let resumeRatioApplied = false;
  // 卡死看门狗：夸克 /chunk 流偶发 demuxer 读不出索引，time-pos 一直 0。
  // 对齐上游「读不出索引→换源重取」：真正有效的是重新 resolve_play 拿一条新 chunk
  // 会话（见 main.ts 的 onReload），而不是把同一个失效地址 loadFile 回同一会话。
  //
  // 2026-12-18 复盘改进：
  //  - 旧判据只看 `lastPos < 0.2`，若 mpv 读到一点索引把 time-pos 停在 0.3~几秒
  //    就再不动（界面仍 0:00/0:00），看门狗误判「在播放」永不换源。改为「进度
  //    停滞时长」判据：只要 time-pos 长时间没有任何推进就视为卡死。
  //  - `lastProgressAt` 只在 time-pos 明确前进时刷新；暂停态由 tick 单独跳过。
  //  - 允许有限次换源（最多 3 次），避免第一条新 chunk 又失效时彻底卡死。
  // 关键修复（2026-12-19）：看门狗不能再依赖 `started`。`started` 在
  // `await mpv.create()` 成功后才置位；若 create 卡在 mpv.exe 下载/命名管道
  // 连接阶段（此阶段不发 IPC 命令 → 无 IPC 超时日志），`started` 永远 false，
  // 看门狗第一行 `!started` 直接 return → 永不换源，界面停在 0:00/0:00 黑屏。
  // 改为：进入播放器就记 `watchdogStart`（绝对时间），看门狗按时长 + 进度判定，
  // 并给 create 加超时保护（见下方 createWithTimeout）。
  const bootAt = Date.now();
  let watchdogStart = bootAt;
  let lastProgressAt = bootAt;
  let watchdogRetries = 0;
  const WATCHDOG_MAX_RETRIES = 3;
  let watchdogFired = false;
  let createDone = false; // create() 是否成功返回（仅用于日志诊断，不作为看门狗门槛）
  // 用户主动 seek（拖进度条 / ←→ / 键盘跳集）后的缓冲宽限：对齐上游
  // _watchDriveThroughput「宽限期 8 秒后...避免起播/seek 被误判」。
  // seek 后 mpv 要重新加载分片，time-pos 短时间不动；若不刷新基准，看门狗
  // 会把这次正常缓冲误判成「取流停滞」→ 换源重取 → 从头播（日志铁证
  // 09:59:11 seek 到 1122s → 09:59:19 换源 → lastPos 回到 2.24）。
  let seekGuardUntil = 0;
  const onUserSeek = (note: string) => {
    seekGuardUntil = Date.now() + 9000;
    // 同步把 lastPos 归到当前真实进度，避免把「seek 前的旧值」当成停滞基准。
    void mpv.getState().then((st) => {
      if (Number.isFinite(st.timePos) && st.timePos > 0) lastPos = st.timePos;
    }).catch(() => {});
    pdiag(`用户 seek(${note})，看门狗宽限 9s`);
  };
  const danmakuStyle = resolveDanmakuStyle(s);
  const danmaku = new DanmakuLayer(canvas, danmakuStyle, s.danmakuBlockWords ?? []);
  // 对齐上游 _watchBuffer：独立于看门狗的连续缓冲重连（仅 Windows 网络点播）。
  const bufferWatch = new BufferWatch();

  // 播放期间阻止系统休眠 / 关屏（对齐上游 SleepInhibitor.acquire/release），
  // 只在状态翻转时调用一次，离开播放器时兜底 releaseAll。
  let sleepHeld = false;
  const syncSleepInhibit = (want: boolean) => {
    if (want === sleepHeld) return;
    sleepHeld = want;
    void (want ? sleepInhibitorAcquire() : sleepInhibitorRelease()).catch(() => {});
  };

  const setPlayingIcon = () => {
    const icon = playing ? icons.pause : icons.play;
    playBtn.innerHTML = icon;
    bigPlay.innerHTML = icon;
    syncSleepInhibit(playing);
  };

  // ==== 播放器「详情」悬浮层（对齐上游 player_page.dart::_detailsOverlay）====
  // 四角显示可配置指标，点「详情」按钮切换显隐，长按进设置面板（勾选指标 + 字号）。
  // 所有指标文本来自 mpv 属性（IPC），节流到每秒随 tick 刷新一次；时钟也每秒刷新。
  const live = ctx.live;
  const overlayRoot = root.querySelector<HTMLElement>('#player-details-overlay')!;
  const overlayCorners: Record<string, HTMLElement> = {};
  for (const c of ['tl', 'tr', 'bl', 'br']) {
    overlayCorners[c] = root.querySelector<HTMLElement>(`#player-details-overlay [data-corner="${c}"]`)!;
  }
  const metricDefs = live ? LIVE_OVERLAY_METRICS : PLAYER_OVERLAY_METRICS;
  const defaultMetrics = live ? DEFAULT_LIVE_OVERLAY_METRICS : DEFAULT_PLAYER_OVERLAY_METRICS;
  let overlayVisible = ctx.overlayVisible ?? s.overlayVisible ?? false;
  let overlayMetrics: string[] = [
    ...(live ? (ctx.liveOverlayMetrics ?? s.liveOverlayMetrics) : (ctx.overlayMetrics ?? s.overlayMetrics)) ?? defaultMetrics,
  ];
  let overlayFontSize = ctx.overlayFontSize ?? s.overlayFontSize ?? 14;
  // 媒体静态属性缓存（分辨率/帧率/编码/格式/音频），换集或起播时刷新，不必每秒读 IPC。
  type MediaStats = { width: number; height: number; fps: number; videoCodec: string; format: string; audioCodec: string; audioChannels: number };
  let mediaStats: MediaStats = { width: 0, height: 0, fps: 0, videoCodec: '', format: '', audioCodec: '', audioChannels: 0 };
  let statsReadAt = 0;
  // 动态属性缓存（音量/倍速/缓冲秒数/网速 kb/s），随 tick 刷新。
  let overlayVolume = 100;
  let overlayRate = s.defaultRate;
  let overlayBufferSec = 0;
  let overlayKbps = 0;
  // v2.72：对齐上游 NetworkSpeedSmoother —— 中位滤尖峰 + 不对称指数平滑。
  const netSmoother = new NetworkSpeedSmoother();
  // 对齐上游 DriveSlowSwitchPolicy：网盘 CDN 直链持续低速时切到本机净化代理取流。
  const slowSwitch: DriveSlowSwitchState = createDriveSlowSwitch({
    isDriveCdn: isDriveCdnUrl(ctx.url),
    isJarSpider: !ctx.live && (ctx.url.includes('127.0.0.1:19977') || ctx.url.includes('127.0.0.1:9978')
      || ctx.url.includes('127.0.0.1:17890')),
  });

  const applyOverlayStyle = () => {
    overlayRoot.style.display = overlayVisible ? 'block' : 'none';
    overlayRoot.style.setProperty('--overlay-font-size', `${Math.max(10, Math.min(28, overlayFontSize))}px`);
  };

  /** 异步读一次 mpv 媒体属性（约 8 条 IPC），节流：距上次 >3s 才重读。 */
  const refreshMediaStats = async (force = false) => {
    if (!overlayVisible) return;
    const now = Date.now();
    if (!force && now - statsReadAt < 3000) return;
    statsReadAt = now;
    const num = (v: string) => { const n = Number(v); return Number.isFinite(n) ? n : 0; };
    try {
      const [w, h, fps, vcodec, fmt, acodec, ach] = await Promise.all([
        mpv.getProperty('width').catch(() => ''),
        mpv.getProperty('height').catch(() => ''),
        mpv.getProperty('container-fps').catch(() => ''),
        mpv.getProperty('video-codec').catch(() => ''),
        mpv.getProperty('file-format').catch(() => ''),
        mpv.getProperty('audio-codec').catch(() => ''),
        mpv.getProperty('audio-params/channel-count').catch(() => ''),
      ]);
      mediaStats = {
        width: num(w), height: num(h), fps: num(fps),
        videoCodec: String(vcodec || '').trim(), format: String(fmt || '').trim(),
        audioCodec: String(acodec || '').trim(), audioChannels: num(ach),
      };
      // 供追剧中心播放诊断面板输出上游「· 最近 X.X 次/秒」后缀。
      (window as unknown as Record<string, unknown>).__misatvRenderFps = mediaStats.fps > 0 ? mediaStats.fps : null;
    } catch { /* 读不到就保留上次缓存 */ }
  };

  /** 生成单个指标文本（对齐上游 _metricText）。 */
  const overlayMetricText = (id: string): string | null => {
    switch (id) {
      case 'title': return live ? (ctx.live?.channelName ?? ctx.title) : ctx.title;
      case 'episode': return live ? '直播' : (episodes[currentEpisode]?.name || `第${currentEpisode + 1}集`);
      case 'group': return live ? (ctx.live?.sourceName || '') : '';
      case 'resolution': return mediaStats.width > 0 && mediaStats.height > 0
        ? `${mediaStats.width}×${mediaStats.height}` : null;
      case 'fps': return mediaStats.fps > 0
        ? `${mediaStats.fps.toFixed(mediaStats.fps % 1 === 0 ? 0 : 2)} fps` : null;
      case 'codec': return mediaStats.videoCodec || null;
      case 'format': return mediaStats.format || null;
      case 'audio': return mediaStats.audioCodec
        ? (mediaStats.audioChannels > 0 ? `${mediaStats.audioCodec} ${mediaStats.audioChannels}ch` : mediaStats.audioCodec)
        : null;
      case 'source': return live ? (ctx.live?.sourceName || '') : (ctx.vod?.source || '');
      case 'line': return live ? (ctx.live?.lineName || '') : '';
      case 'clock': {
        const d = new Date();
        return [d.getHours(), d.getMinutes(), d.getSeconds()].map((n) => String(n).padStart(2, '0')).join(':');
      }
      case 'progress': return live || duration <= 0 ? null : `${fmt(lastPos)}/${fmt(duration)}`;
      case 'remaining': {
        if (live || duration <= 0) return null;
        const left = duration - lastPos;
        return left < 0 ? null : `-${fmt(left)}`;
      }
      case 'net': return overlayKbps > 0
        ? (overlayKbps >= 1000 ? `${(overlayKbps / 1000).toFixed(1)} Mb/s` : `${Math.round(overlayKbps)} kb/s`)
        : null;
      case 'buffer': return live || overlayBufferSec <= 0 ? null : `缓冲 ${overlayBufferSec.toFixed(1)}s`;
      case 'status': return live ? '直播中' : null;
      case 'epg': return live ? (ctx.live?.epgNow || '') : null;
      case 'epg_next': return live ? (ctx.live?.epgNext || '') : null;
      case 'epg_progress': return live && ctx.live?.epgProgress !== undefined
        ? `节目进度 ${Math.round(ctx.live.epgProgress)}%` : null;
      case 'volume': return `音量 ${Math.round(overlayVolume)}%`;
      case 'rate': return `${overlayRate.toFixed(overlayRate % 1 === 0 ? 0 : 2)}x`;
      default: return null;
    }
  };

  /** 刷新四角文本（对齐上游 _cornerLines / _detailsOverlay）。 */
  const renderOverlay = () => {
    if (!overlayVisible) return;
    const enabled = new Set(overlayMetrics);
    for (const corner of ['tl', 'tr', 'bl', 'br']) {
      const box = overlayCorners[corner];
      if (!box) continue;
      const lines: string[] = [];
      for (const def of metricDefs) {
        if (def.corner !== corner || !enabled.has(def.id)) continue;
        const text = overlayMetricText(def.id);
        if (text) lines.push(`<div class="player-overlay-line${def.id === 'title' ? ' player-overlay-line--title' : ''}">${esc(text)}</div>`);
      }
      box.innerHTML = lines.join('');
    }
  };

  /** 保存悬浮层设置并落盘。 */
  const saveOverlay = () => {
    const patch = live
      ? { liveOverlayMetrics: overlayMetrics, overlayVisible, overlayFontSize }
      : { overlayMetrics: overlayMetrics, overlayVisible, overlayFontSize };
    ctx.onSaveOverlay?.(patch);
  };

  /** 设置面板：按四角分组勾选指标 + 字号滑块 + 恢复默认（对齐 showPlayerOverlaySettings）。 */
  const openOverlaySettings = () => {
    const groups: Array<[string, string]> = [['tl', '左上角'], ['tr', '右上角'], ['bl', '左下角'], ['br', '右下角']];
    const chips = groups.map(([corner, label]) => {
      const defs = metricDefs.filter((d) => d.corner === corner);
      return `<div class="overlay-settings-group">
        <div class="overlay-settings-group__title">${label}</div>
        <div class="overlay-settings-chips">${defs.map((d) =>
          `<button class="overlay-chip${overlayMetrics.includes(d.id) ? ' is-on' : ''}" data-metric="${d.id}">${d.label}</button>`
        ).join('')}</div>
      </div>`;
    }).join('');
    sheet.innerHTML = `
      <div class="player-sheet__head">详情悬浮层设置 <button data-sheet-close>✕</button></div>
      <div class="sub-hint" style="margin:4px 0 12px">勾选要显示的指标；点「详情」按钮可随时开关悬浮层。</div>
      ${chips}
      <div class="overlay-settings-size">
        <span class="setting-item__label">字号</span>
        <input type="range" id="overlay-size" min="10" max="28" step="1" value="${overlayFontSize}" />
        <span id="overlay-size-val">${overlayFontSize}px</span>
        <button class="overlay-reset" id="overlay-reset">恢复默认</button>
      </div>
      <div class="overlay-settings-actions"><button class="btn-tonal" id="overlay-done">完成</button></div>`;
    sheet.style.display = 'block';
    sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => { sheet.style.display = 'none'; });
    sheet.querySelectorAll<HTMLButtonElement>('.overlay-chip').forEach((chip) => {
      chip.addEventListener('click', (e) => {
        e.stopPropagation();
        const id = chip.dataset.metric!;
        if (overlayMetrics.includes(id)) overlayMetrics = overlayMetrics.filter((m) => m !== id);
        else overlayMetrics.push(id);
        chip.classList.toggle('is-on');
      });
    });
    const sizeInput = sheet.querySelector<HTMLInputElement>('#overlay-size')!;
    const sizeVal = sheet.querySelector<HTMLElement>('#overlay-size-val')!;
    sizeInput.addEventListener('input', () => {
      overlayFontSize = Number(sizeInput.value);
      sizeVal.textContent = `${overlayFontSize}px`;
      applyOverlayStyle();
    });
    sheet.querySelector('#overlay-reset')?.addEventListener('click', (e) => {
      e.stopPropagation();
      overlayMetrics = [...defaultMetrics];
      overlayFontSize = 14;
      sheet.querySelectorAll<HTMLButtonElement>('.overlay-chip').forEach((chip) => {
        chip.classList.toggle('is-on', overlayMetrics.includes(chip.dataset.metric!));
      });
      sizeInput.value = '14';
      sizeVal.textContent = '14px';
      applyOverlayStyle();
    });
    sheet.querySelector('#overlay-done')?.addEventListener('click', (e) => {
      e.stopPropagation();
      sheet.style.display = 'none';
      saveOverlay();
      renderOverlay();
    });
  };

  // 点「详情」切换显隐，长按进设置面板（对齐上游 _toggleDetails + 长按指标设置）。
  const detailBtn = root.querySelector<HTMLButtonElement>(live ? '#btn-live-detail' : '#btn-detail');
  if (detailBtn && !live) {
    let detailHoldTimer = 0;
    let detailHoldFired = false;
    detailBtn.addEventListener('pointerdown', () => {
      detailHoldFired = false;
      detailHoldTimer = window.setTimeout(() => { detailHoldFired = true; openOverlaySettings(); }, 550);
    });
    const cancelHold = () => { clearTimeout(detailHoldTimer); };
    detailBtn.addEventListener('pointerup', (e) => {
      clearTimeout(detailHoldTimer);
      if (detailHoldFired) { e.stopPropagation(); return; }
      e.stopPropagation();
      overlayVisible = !overlayVisible;
      applyOverlayStyle();
      if (overlayVisible) { void refreshMediaStats(true); renderOverlay(); }
      saveOverlay();
    });
    detailBtn.addEventListener('pointerleave', cancelHold);
    detailBtn.addEventListener('pointercancel', cancelHold);
  }
  applyOverlayStyle();

  // ==== 片头片尾跳过（对齐上游 skip_segments.dart）====
  // 资源级语义：同一资源的所有剧集共用「最近一次保存」的 intro/outro，
  // 不按集单独存——这点和上游 resolveSkip / latestSkipOfResource 完全一致。
  const skipResource = (ctx.skipResourceKey || ctx.workKey || ctx.title).trim();
  const SKIP_SEC_MAX = 6 * 3600;
  const clampSkip = (v: number): number => {
    if (!Number.isFinite(v) || v <= 0) return 0;
    return v > SKIP_SEC_MAX ? SKIP_SEC_MAX : Math.floor(v);
  };
  const resolveSkip = (): { intro: number; outro: number; from: string } => {
    const prefix = `${skipResource}|`;
    let best: { at: number; intro: number; outro: number; from: string } | null = null;
    for (const [key, rec] of Object.entries(ctx.skipSegments ?? {})) {
      if (!key.startsWith(prefix) || !rec) continue;
      const at = Number(rec.at ?? 0);
      if (!best || at > best.at) {
        best = { at, intro: Number(rec.intro ?? 0), outro: Number(rec.outro ?? 0), from: String(rec.from ?? '') };
      }
    }
    return best ? { intro: best.intro, outro: best.outro, from: best.from } : { intro: 0, outro: 0, from: '' };
  };
  let skipState = resolveSkip();
  let introApplied = false;   // 起播片头只跳一次
  let outroFired = false;     // 片尾跳集只触发一次
  const syncSkipBtn = () => {
    const btn = root.querySelector<HTMLElement>('#btn-skip');
    if (!btn) return;
    const active = skipState.intro > 0 || skipState.outro > 0;
    btn.classList.toggle('is-active', active);
    btn.title = active
      ? `跳过片头/片尾（片头 ${skipState.intro}s · 片尾 ${skipState.outro}s）`
      : '跳过片头/片尾';
    setLabel(btn, active ? '跳过✓' : '跳过');
  };
  syncSkipBtn();
  // 起播跳过片头：时长就绪且当前位置还在片头区间时跳到 intro，只做一次。
  const applyIntroSkip = () => {
    if (looksLive || introApplied || skipState.intro <= 0 || duration <= 0) return;
    if (lastPos >= skipState.intro) { introApplied = true; return; }
    introApplied = true;
    const target = Math.min(skipState.intro, Math.max(0, duration - 1));
    void mpv.setProperty('time-pos', String(target)).catch(() => {});
    lastPos = target;
    onUserSeek(`跳过片头 → ${target.toFixed(1)}s`);
    toast(`已跳过片头 ${fmt(target)}`);
  };
  // 片尾跳下一集：对齐上游 shouldSkipOutro（时长未知/片尾过小/出点落在片外都不跳）。
  const shouldSkipOutro = (posSec: number, durSec: number, outroSec: number, fired: boolean): boolean => {
    if (fired || outroSec <= 1 || durSec <= 0) return false;
    const point = durSec - outroSec;
    if (point <= 1 || point >= durSec) return false;
    return posSec >= point;
  };
  const fireOutroSkip = () => {
    if (sleepEndedPause()) return;
    if (looksLive || outroFired || !shouldSkipOutro(lastPos, duration, skipState.outro, outroFired)) return;
    outroFired = true;
    const idx = ctx.episodes?.findIndex((ep) => ep.url === ctx.url) ?? -1;
    if (ctx.onPlayNext && idx >= 0 && idx < (ctx.episodes?.length ?? 0) - 1) {
      toast('片尾跳过，播放下一集');
      ctx.onPlayNext(idx + 1);
    } else {
      toast('片尾已到，无下一集');
    }
  };
  // 保存设置：本地即时生效 + 交给上层落盘（资源级，由 Rust 命令清理旧记录）。
  const saveSkip = (intro: number, outro: number, from: string) => {
    skipState = { intro: clampSkip(intro), outro: clampSkip(outro), from };
    introApplied = false;
    outroFired = false;
    syncSkipBtn();
    ctx.onSaveSkip?.(skipState.intro, skipState.outro, from);
  };
  // 跳过设置面板（对齐上游 _showSkipSettings：片头/片尾秒数 + 设为当前 + 清除）。
  const openSkipSheet = () => {
    if (looksLive) { toast('直播无片头片尾'); return; }
    sheet.innerHTML = `
      <div class="player-sheet__head">跳过片头 / 片尾 <button data-sheet-close>✕</button></div>
      <div class="panel__title">跳过设置<small>本资源所有剧集共用</small></div>
      <div class="setting-item">
        <span class="setting-item__label">片头跳过秒数</span>
        <input class="dialog-input" id="skip-intro" type="number" min="0" max="${SKIP_SEC_MAX}" placeholder="0 = 不跳过" value="${skipState.intro || ''}" style="width:140px" />
      </div>
      <div class="setting-item">
        <span class="setting-item__label">片尾跳过秒数</span>
        <input class="dialog-input" id="skip-outro" type="number" min="0" max="${SKIP_SEC_MAX}" placeholder="0 = 不跳过" value="${skipState.outro || ''}" style="width:140px" />
      </div>
      <div class="setting-chips">
        <button class="setting-chip" data-skip-intro-now>片头设为当前（${fmt(lastPos)}）</button>
        <button class="setting-chip" data-skip-outro-now>片尾设为当前（剩 ${fmt(Math.max(0, duration - lastPos))}）</button>
      </div>
      <div class="sub-hint" style="margin:10px 0">片头 = 起播直接跳到该秒数；片尾 = 距结尾还剩这么多秒时自动跳下一集。进度条上右键取点：开头 5 分钟算片头，结尾 5 分钟算片尾；右键双击进度条清除本资源记录。</div>
      <div class="sub-actions">
        <button class="btn-ghost" data-skip-clear>清除本资源</button>
        <button class="btn-primary" data-skip-save>保存</button>
      </div>`;
    sheet.style.display = 'block';
    const introInput = sheet.querySelector<HTMLInputElement>('#skip-intro');
    const outroInput = sheet.querySelector<HTMLInputElement>('#skip-outro');
    sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => { sheet.style.display = 'none'; });
    sheet.querySelector('[data-skip-intro-now]')?.addEventListener('click', () => {
      if (introInput) introInput.value = String(Math.floor(lastPos));
    });
    sheet.querySelector('[data-skip-outro-now]')?.addEventListener('click', () => {
      if (outroInput) outroInput.value = String(Math.floor(Math.max(0, duration - lastPos)));
    });
    sheet.querySelector('[data-skip-clear]')?.addEventListener('click', () => {
      saveSkip(0, 0, '');
      sheet.style.display = 'none';
      toast('已清除本资源的片头/片尾设置');
    });
    sheet.querySelector('[data-skip-save]')?.addEventListener('click', () => {
      const intro = clampSkip(Number(introInput?.value ?? 0));
      const outro = clampSkip(Number(outroInput?.value ?? 0));
      const epName = episodes[currentEpisode]?.name || `第${currentEpisode + 1}集`;
      saveSkip(intro, outro, epName);
      sheet.style.display = 'none';
      toast(`已保存：片头 ${intro}s / 片尾 ${outro}s（本资源全部剧集）`);
      if (intro > 0 && lastPos < intro) {
        introApplied = false;
        applyIntroSkip();
      }
    });
  };

  // 对齐上游 PlayerChromeAutoHide：鼠标停在上下控制栏或焦点落在栏内时保持显示，
  // 离开后重新计时（4s），指针离开播放器画面时 500ms 快速收起；
  // 暂停时不收起，收起后移动鼠标只负责显示光标，不重新唤出控制栏。
  const chromeAutoHide = new PlayerChromeAutoHide({
    hideDelay: 4000,
    pointerExitDelay: 500,
    onHide: () => { controls.style.opacity = '0'; top.style.opacity = '0'; },
    isPlaying: () => playing,
  });
  const armHide = () => {
    clearTimeout(controlsTimer);
    if (s.hoverControls === false) return;
    chromeAutoHide.schedule();
  };
  const showControls = () => {
    controls.style.opacity = '1';
    top.style.opacity = '1';
    armHide();
  };
  const hideControls = () => {
    clearTimeout(controlsTimer);
    chromeAutoHide.cancel();
    controls.style.opacity = '0';
    top.style.opacity = '0';
  };
  const guardChrome = () => { if (s.hoverControls === false) chromeAutoHide.cancel(); };
  for (const bar of [controls, top]) {
    bar.addEventListener('pointerenter', () => chromeAutoHide.setHovering(true));
    bar.addEventListener('pointerleave', () => { chromeAutoHide.setHovering(false); guardChrome(); });
    bar.addEventListener('focusin', () => chromeAutoHide.setFocusHolding(true));
    bar.addEventListener('focusout', (e) => {
      const next = e.relatedTarget as Node | null;
      if (next && (controls.contains(next) || top.contains(next))) return;
      chromeAutoHide.setFocusHolding(false);
      guardChrome();
    });
  }
  root.addEventListener('pointerleave', () => { chromeAutoHide.setPointerOutside(true); guardChrome(); });
  root.addEventListener('pointerenter', () => chromeAutoHide.setPointerOutside(false));

  const togglePlay = async () => {
    const wasPlaying = playing;
    playing = !playing;
    setPlayingIcon();
    // 乐观更新失败要回滚，否则图标与真实状态脱节（截图里「在播却显示▶」的来源之一）。
    try {
      if (playing) await mpv.play(); else await mpv.pause();
    } catch {
      playing = wasPlaying;
      setPlayingIcon();
    }
    showControls();
  };

  playBtn.addEventListener('click', (e) => { e.stopPropagation(); void togglePlay(); });
  bigPlay.addEventListener('click', (e) => { e.stopPropagation(); void togglePlay(); });
  root.querySelectorAll<HTMLButtonElement>('[data-player-back]').forEach((btn) => {
    btn.addEventListener('click', (e) => { e.stopPropagation(); onBack(); });
  });
  // 置顶 / 画中画：对齐上游 _toggleAlwaysOnTop / _toggleMini，桌面端真切窗口状态
  // （此前只弹 Toast 是空头承诺；直播分支早已真接，VOD 分支补齐）。
  let vodOnTop = false;
  const pinBtn = root.querySelector<HTMLButtonElement>('#btn-pin');
  pinBtn?.addEventListener('click', (e) => {
    e.stopPropagation();
    vodOnTop = !vodOnTop;
    void windowSetAlwaysOnTop(vodOnTop)
      .then(() => {
        pinBtn.classList.toggle('is-active', vodOnTop);
        toast(vodOnTop ? '窗口已置顶（仅本次播放生效）' : '已取消窗口置顶');
      })
      .catch(() => { vodOnTop = !vodOnTop; toast('置顶切换失败'); });
  });
  // 顶栏画中画与底栏画中画共用同一窗口状态，切换后两处高亮同步。
  const syncPipActive = (mini: boolean) => {
    root.querySelector('#btn-cast')?.classList.toggle('is-active', mini);
    root.querySelector('#btn-cast2')?.classList.toggle('is-active', mini);
  };
  // 独立播放器窗口按视频比例切横 / 竖版（对齐上游 fitAppWindowToVideo）：
  // 只在分辨率真的变了才动手，同一段视频里用户自己拖过的尺寸不会被反复覆盖。
  let fittedVideoKey = '';
  const fitPipToVideo = () => {
    if (!pipActive || mediaStats.width <= 0 || mediaStats.height <= 0) return;
    const key = `${mediaStats.width}x${mediaStats.height}`;
    if (fittedVideoKey === key) return;
    fittedVideoKey = key;
    void windowFitVideo(mediaStats.width, mediaStats.height).catch(() => {});
  };
  const togglePip = (e: Event) => {
    e.stopPropagation();
    void windowTogglePip()
      .then((mini) => {
        pipActive = mini;
        if (!mini) fittedVideoKey = '';
        syncPipActive(mini);
        toast(mini ? '小窗播放' : '已退出小窗');
      })
      .catch(() => toast('小窗切换失败'));
  };
  root.querySelector('#btn-cast')?.addEventListener('click', togglePip);
  root.querySelector('#btn-flow')?.addEventListener('click', (e) => { e.stopPropagation(); ctx.onFlow?.(); });
  // 顶栏窗口控制（对齐上游桌面播放器）
  root.querySelector('#btn-win-min')?.addEventListener('click', (e) => { e.stopPropagation(); void windowMinimize(); });
  root.querySelector('#btn-win-close')?.addEventListener('click', (e) => { e.stopPropagation(); void windowClose(); });
  // 底部新增入口（裁剪 / 画中画）接入既有功能
  root.querySelector('#btn-aspect')?.addEventListener('click', (e) => { e.stopPropagation(); openPlaybackSettings(); });
  root.querySelector('#btn-cast2')?.addEventListener('click', togglePip);
  // 顶栏已移除字幕按钮（功能并入下方「设置」面板），保留兼容：若存在则打开设置面板。
  root.querySelector('#btn-subtitle')?.addEventListener('click', (e) => { e.stopPropagation(); openPlaybackSettings(); });
  // 对齐上游 _showEpisodes：网格选集底部面板（120px 上限、44px 高），当前集高亮。
  const showEpisodes = () => {
    if (!episodes.length) { toast('暂无选集'); return; }
    const grid = episodes
      .map((ep, i) => `<button class="episode-cell${i === currentEpisode ? ' is-active' : ''}" data-ep="${i}" title="${esc(ep.name)}">${esc(ep.name || `第${i + 1}集`)}</button>`)
      .join('');
    sheet.innerHTML = `
      <div class="player-sheet__head">选集 · 共 ${episodes.length} 集 <button data-sheet-close>✕</button></div>
      <div class="episode-grid">${grid}</div>`;
    sheet.style.display = 'block';
    sheet.querySelectorAll<HTMLButtonElement>('[data-ep]').forEach((btn) => {
      btn.addEventListener('click', (ev) => {
        ev.stopPropagation();
        currentEpisode = Number(btn.dataset.ep ?? 0);
        sheet.style.display = 'none';
        ctx.onPlayNext?.(currentEpisode);
      });
    });
    sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => { sheet.style.display = 'none'; });
  };
  root.querySelector('#btn-episodes')?.addEventListener('click', (e) => {
    e.stopPropagation();
    showEpisodes();
  });
  let currentEpisode = 0;
  const switchEpisode = (delta: number) => {
    const target = currentEpisode + delta;
    if (target < 0 || target >= episodes.length) { toast(delta < 0 ? '已经是第一集' : '已经是最后一集'); return; }
    currentEpisode = target;
    ctx.onPlayNext?.(target);
  };
  root.querySelector('#btn-back10')?.addEventListener('click', (e) => { e.stopPropagation(); switchEpisode(-1); });
  root.querySelector('#btn-forward10')?.addEventListener('click', (e) => { e.stopPropagation(); switchEpisode(1); });
  root.querySelector('#btn-prev')?.addEventListener('click', (e) => { e.stopPropagation(); switchEpisode(-1); });
  root.querySelector('#btn-next')?.addEventListener('click', (e) => { e.stopPropagation(); switchEpisode(1); });
  root.querySelectorAll<HTMLButtonElement>('[data-ep]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      currentEpisode = Number(btn.dataset.ep ?? 0);
      ctx.onPlayNext?.(currentEpisode);
    });
  });
  // 循环播放切换：对齐上游「循环」按钮语义，仅切 mpv 的 loop-file，绝不重新 loadFile
  // （旧实现误把循环图标绑成 loadFile 同一地址，点一次视频从头播，用户以为「重新播放」）。
  let loopFile = false;
  const loopBtn = root.querySelector<HTMLButtonElement>('#btn-loop');
  loopBtn?.addEventListener('click', (e) => {
    e.stopPropagation();
    loopFile = !loopFile;
    const on = loopFile;
    mpv.setProperty('loop-file', on ? 'inf' : 'no').catch(() => {});
    loopBtn.classList.toggle('is-active', on);
    loopBtn.title = on ? '循环播放（开）' : '循环播放（关）';
    toast(on ? '循环播放已开启' : '循环播放已关闭');
  });
  root.querySelector('#btn-volume-toggle')?.addEventListener('click', (e) => {
    e.stopPropagation();
    // 对齐上游：点音量图标切换静音，同时亮出音量条供拖动。
    toggleMute();
    volumeBox.style.display = 'flex';
    clearTimeout((volumeBox as unknown as { _t?: number })._t!);
    (volumeBox as unknown as { _t?: number })._t = window.setTimeout(() => (volumeBox.style.display = 'none'), 2000);
  });
  root.querySelector('#btn-detail')?.addEventListener('click', (e) => {
    e.stopPropagation();
    sheet.innerHTML = `
      <div class="player-sheet__head">播放详情 <button data-sheet-close>✕</button></div>
      <div class="setting-item"><span class="setting-item__label">片名</span><span class="setting-item__value">${esc(ctx.title)}</span></div>
      <div class="setting-item"><span class="setting-item__label">当前集</span><span class="setting-item__value">${esc(episodes[currentEpisode]?.name ?? '正片')}</span></div>
      <div class="setting-item"><span class="setting-item__label">时长</span><span class="setting-item__value">${fmt(duration)}</span></div>`;
    sheet.style.display = 'block';
    sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => { sheet.style.display = 'none'; });
  });
  root.querySelector('#btn-settings')?.addEventListener('click', (e) => {
    e.stopPropagation();
    void openPlaybackSettings();
  });
  root.querySelector('#btn-skip')?.addEventListener('click', (e) => {
    e.stopPropagation();
    openSkipSheet();
  });

  // 倍速（对齐上游：按剧记住倍速 per-title speed）
  const rates = [1, 1.25, 1.5, 2, 0.75];
  let rate = (s.rememberRatePerTitle !== false && ctx.savedRate) ? ctx.savedRate : s.defaultRate;
  const rateBtn = root.querySelector<HTMLButtonElement>('#btn-rate');
  rateBtn?.addEventListener('click', (e) => {
    e.stopPropagation();
    rate = rates[(rates.indexOf(rate) + 1) % rates.length];
    setLabel(rateBtn, `${rate.toFixed(2).replace(/0$/, '')}×`);
    mpv.setRate(rate).catch(() => {});
    ctx.onSaveRate?.(rate);
    toast(`倍速 ${rate}×${ctx.workKey ? '（已按剧记住）' : ''}`);
  });
  // 应用按剧记住的倍速到内核。
  if (rate !== s.defaultRate) mpv.setRate(rate).catch(() => {});

  // 清晰度切换（对齐上游 EpisodeQualities）：列出本次取链的同集清晰度，选中后回传重进播放器。
  root.querySelector<HTMLElement>('#btn-quality')?.addEventListener('click', (e) => {
    e.stopPropagation();
    const list = ctx.qualities ?? [];
    if (list.length <= 1) { toast('本次取链只有一个清晰度'); return; }
    sheet.innerHTML = `
      <div class="player-sheet__head">清晰度 · 本次取链 <button data-sheet-close>✕</button></div>
      <div class="sub-list">${list.map((q, i) => `
        <button class="sub-list-row ${q.label === ctx.qualityLabel ? 'is-selected' : ''}" data-quality="${i}">
          <span class="sub-list-row__icon">${icons.filter}</span>
          <span class="sub-list-row__body"><span class="sub-list-row__title">${esc(q.label)}</span>
          <span class="sub-list-row__sub">${q.label === ctx.qualityLabel ? '正在使用' : '点击切换'}</span></span>
        </button>`).join('')}</div>`;
    sheet.style.display = 'block';
    sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => (sheet.style.display = 'none'));
    sheet.querySelectorAll<HTMLElement>('[data-quality]').forEach((b) =>
      b.addEventListener('click', (ev) => {
        ev.stopPropagation();
        sheet.style.display = 'none';
        ctx.onQualityChange?.(Number(b.dataset.quality ?? 0));
      }));
  });

  // 字幕时间偏移（对齐上游 subtitle_shift / SubtitleOffsetStore）：
  // 优先从按成员 + 作品/集/可信版本记忆的毫秒偏移恢复，回退旧的按剧秒数。
  const rememberedSubMs = subOffsetKey ? subtitleOffsetStore.get(subOffsetKey) : 0;
  let subShift = rememberedSubMs !== 0
    ? SubtitleOffsetStore.toSeconds(rememberedSubMs)
    : (s.rememberRatePerTitle !== false ? (ctx.savedSubShift ?? 0) : 0);
  const applySubShift = () => { mpv.setProperty('sub-delay', String(subShift)).catch(() => {}); };
  let watchStatus = 'unknown';
  const watchStateLabelOf = (v: string) =>
    v === 'watched' ? '已看' : v === 'inProgress' ? '观看中' : v === 'unwatched' ? '未看' : '未知';
  if (watchStateKey) {
    const st = loadWatchState();
    void assistantWatchStatus(st, watchStateKey, true, st.generation)
      .then((v) => { watchStatus = v; }).catch(() => {});
  }
  if (subShift !== 0) applySubShift();

  // 书签（对齐上游 playback bookmark）：保存当前进度。
  root.querySelector<HTMLButtonElement>('#btn-bookmark')?.addEventListener('click', async (e) => {
    e.stopPropagation();
    try {
      const st = await mpv.getProperty('time-pos');
      const pos = Math.max(0, Number(st) || 0) * 1000;
      const epName = ctx.episodes?.[currentEpisode]?.name ?? ctx.title;
      ctx.onSaveBookmark?.(pos, '', epName);
      toast(renderUpstreamCopy('已添加书签「${bm.label}」', { bm: { label: `${epName} ${fmt(pos / 1000)}` } }));
    } catch { toast('书签保存失败：无法读取当前进度'); }
  });

  // 离线下载（对齐上游 video_download_manager）：把当前分集交给主流程落盘，
  // 分页/续传/进度由 downloadRecords 驱动，下载管理页可暂停/继续/删除。
  root.querySelector<HTMLButtonElement>('#btn-offline-download')?.addEventListener('click', (e) => {
    e.stopPropagation();
    if (!ctx.onDownload) { toast('当前环境不支持离线下载'); return; }
    const epName = ctx.episodes?.[currentEpisode]?.name ?? ctx.title;
    const title = ctx.episodes?.length ? `${ctx.title} · ${epName}` : ctx.title;
    ctx.onDownload(ctx.url, title, ctx.headers ?? {});
    toast('已加入下载队列，可在「下载管理」查看进度');
  });

  // 截图（对齐上游 frame_capture / frame_storage_io）：mpv 出帧后按上游命名唯一落盘。
  root.querySelector<HTMLButtonElement>('#btn-screenshot')?.addEventListener('click', async (e) => {
    e.stopPropagation();
    try {
      const p = await mpv.screenshot();
      const supportDir = p.replace(/[\\/][^\\/]+$/, '');
      const res = await frameCaptureHandle({
        action: 'store', supportDir, title: ctx.title, sourcePath: p, nowMs: Date.now(), seq: 1,
      });
      const saved = res.ok && typeof res.path === 'string' ? res.path : p;
      ctx.onScreenshot?.(saved);
      toast('画面已保存');
    } catch { toast('截图失败'); }
  });

  // 画面比例（对齐上游 models/player_fit.dart 的 6 档 TVBox 菜单）
  let aspect = normalizePlayerFit(s.aspectRatio);
  const applyAspect = () => {
    const props = playerFitMpvProps(aspect, root.clientWidth, root.clientHeight);
    for (const [key, value] of Object.entries(props)) {
      mpv.setProperty(key, value).catch(() => {});
    }
  };

  // 弹幕开关
  const dmBtn = root.querySelector<HTMLButtonElement>('#btn-danmaku');
  let dmOn = s.danmakuEnabled;
  const setDm = (on: boolean) => {
    dmOn = on;
    canvas.style.display = on ? 'block' : 'none';
    setLabel(dmBtn, on ? '弹幕开' : '弹幕关');
    if (!on) danmaku.clear();
    else danmaku.push('弹幕已开启');
  };
  dmBtn?.addEventListener('click', (e) => { e.stopPropagation(); setDm(!dmOn); });

  // 手动两级「搜索弹幕」（对齐上游 DanmakuSearchDialog：作品 → 剧集 → 取到弹幕后应用）。
  const dmSearchBtn = root.querySelector<HTMLButtonElement>('#btn-danmaku-search');
  dmSearchBtn?.addEventListener('click', (e) => {
    e.stopPropagation();
    const keyword = (ctx.vod?.name || ctx.title || '').trim();
    const episode = String(ctx.episodeIndex !== undefined ? ctx.episodeIndex + 1 : 1);
    void showDanmakuSearchDialog({
      keyword,
      episode,
      season: seasonOf(ctx.title) ?? seasonOf(keyword),
    }).then((selection) => {
      if (!selection) return;
      const items = selection.items as DanmakuItem[];
      if (!items.length) return;
      if (items.some((x) => x.timed)) items.sort((a, b) => a.time - b.time);
      remoteDanmaku.splice(0, remoteDanmaku.length, ...items);
      dmIndex = 0;
      setDm(true);
      toast(renderUpstreamCopy('弹幕已加载 ${all.length} 条（${hit.candidate.sourceName}）', {
        all: { length: items.length }, hit: { candidate: { sourceName: selection.candidate.sourceName } },
      }));
    }).catch(() => toast('弹幕搜索失败，请检查设置中的弹幕接口'));
  });

  // 字幕静音（对齐上游 a037d44 subtitle_part.dart `_subtitleMuted`）：
  // 关闭时保留已选字幕、临时文件与时间偏移，仅切换内核活动轨，重新开启可立即恢复。
  let subtitleMuted = false;
  let activeSubSid = -1;
  const setSubtitleMuted = (muted: boolean) => {
    subtitleMuted = muted;
    if (muted) {
      void mpv.setProperty('sid', 'no').catch(() => {});
    } else if (activeSubSid >= 0) {
      void mpv.selectTrack('sid', activeSubSid).catch(() => {});
    }
    toast(muted ? '已关闭字幕（保留已选字幕与偏移）' : '已恢复字幕');
  };

  // 播放设置面板：对齐上游 _showPlaybackSettings，把画面比例 / 音轨 / 字幕
  // 合并进同一个入口，避免底部出现「字幕」「轨道」「比例」重复按钮。
  const openPlaybackSettings = async () => {
    let tracks: TrackInfo[] = [];
    try { tracks = await mpv.tracks(); } catch { /* 预览态 */ }
    const audio = tracks.filter((t) => t.kind === 'audio');
    const sub = tracks.filter((t) => t.kind === 'sub');
    const sidecars = sortSidecars(ctx.sidecars ?? []);
    // 对齐上游 VideoBookmarkStore：按进度升序、同进度按创建时间升序展示。
    const sortedBookmarks = (ctx.bookmarks ?? []).length
      ? await playerAssistantPrefsHandle({ action: 'sortBookmarks', items: (ctx.bookmarks ?? []).map((b) => ({ ...b, workKey: ctx.workKey ?? ctx.vodId ?? ctx.title, createdAtMs: 0 })) })
        .then((r) => (r.items ?? []) as typeof ctx.bookmarks)
        .catch(() => [...(ctx.bookmarks ?? [])].sort((a, b) => a.positionMs - b.positionMs))
      : [];
    const aspectRow = PLAYER_FIT_OPTIONS
      .map((o) => `<button class="setting-chip${o.id === aspect ? ' is-active' : ''}" data-aspect="${o.id}">${o.label}</button>`)
      .join('');
    sheet.innerHTML = `
      <div class="player-sheet__head">播放设置 <button data-sheet-close>✕</button></div>
      <div class="panel__title">播放链接<small>对齐上游「更多 → 复制播放直链」</small></div>
      <div class="setting-item" data-copy-link title="复制当前播放直链"><span class="setting-item__label">复制播放直链</span><span class="setting-item__value">${icons.link} 复制</span></div>
      <div class="panel__title">画面比例</div>
      <div class="setting-chips">${aspectRow}</div>
      <div class="panel__title">音轨</div>
      ${audio.map((t) => `<div class="setting-item" data-aid="${t.id}"><span class="setting-item__label">${esc(trackLabel(t, '音轨'))}</span><span class="setting-item__value">${t.selected ? '✓' : ''}</span></div>`).join('') || '<div class="empty">无音轨</div>'}
      <div class="panel__title">字幕</div>
      <div class="setting-item" data-sub-mute><span class="setting-item__label">字幕开关<small>关闭字幕时保留已选字幕、临时文件与偏移，仅切换内核活动轨</small></span><span class="setting-item__value">${subtitleMuted ? '已关闭 · 点此恢复' : '已开启 · 点此关闭'}</span></div>
      ${sub.map((t) => `<div class="setting-item" data-sid="${t.id}"><span class="setting-item__label">${esc(trackLabel(t, '字幕'))}</span><span class="setting-item__value">${t.selected && !subtitleMuted ? '✓' : ''}</span></div>`).join('') || '<div class="empty">无内嵌字幕轨，可挂载随片字幕或搜索在线字幕</div>'}
      ${sidecars.length ? `<div class="panel__title">随片字幕<small>对齐上游 sidecar.dart · 仅本次取链使用</small></div>
      ${sidecars.map((t, idx) => `<div class="setting-item" data-sidecar="${idx}"><span class="setting-item__label">${esc(t.name)}<small>随片字幕</small></span><span class="setting-item__value">挂载 ›</span></div>`).join('')}` : ''}
      <div class="setting-item" data-online-sub><span class="setting-item__label">在线搜索字幕<small>SubtitleCat / ASSRT / 自定义 API（对齐上游 subtitle_service）</small></span><span class="setting-item__value">${icons.search} 搜索 ›</span></div>
      <div class="panel__title">字幕时间偏移<small>对齐上游 subtitle_shift</small></div>
      <div class="setting-chips">
        <button class="setting-chip" data-subshift="-5">-5s</button>
        <button class="setting-chip" data-subshift="-1">-1s</button>
        <button class="setting-chip is-active" data-subshift="0">${subShift.toFixed(1)}s</button>
        <button class="setting-chip" data-subshift="1">+1s</button>
        <button class="setting-chip" data-subshift="5">+5s</button>
      </div>
      ${watchStateKey ? `<div class="setting-item" data-watch-mark><span class="setting-item__label">单集观看状态<small>对齐上游 episode_watch_state · 按成员/版本隔离，抵抗旧窗口重放</small></span><span class="setting-item__value">${watchStateLabelOf(watchStatus)} · 标记未看 ›</span></div>` : ''}
      ${(sortedBookmarks ?? []).length ? `<div class="panel__title">${esc(renderUpstreamCopy('$episodeName · 书签 ${items.length} 个', { episodeName: ctx.title, items: { length: sortedBookmarks!.length } }))}</div>
      ${sortedBookmarks!.map((b) => `<div class="setting-item"><span class="setting-item__label" data-jump-bm="${b.positionMs}">${esc(b.episodeName)} · ${fmt(b.positionMs / 1000)}${b.label ? ` · ${esc(b.label)}` : ''}</span><span class="setting-item__value v335-tpl"><button class="btn-ghost btn-ghost--sm" data-jump-bm="${b.positionMs}" data-bm-duration="${b.durationMs ?? 0}">跳转 ›</button><button class="btn-ghost btn-ghost--sm" data-rename-bm="${esc(b.id)}" data-bm-label="${esc(b.label ?? '')}">书签改名</button></span></div>`).join('')}` : ''}
      <div class="panel__title">播放方向</div>
      <div class="setting-chips">
        <button class="setting-chip" data-orient="landscape">横屏</button>
        <button class="setting-chip" data-orient="portrait">竖屏看剧</button>
      </div>
      <div class="panel__title">上游快捷操作</div>
      <div class="setting-chips">
        <button class="setting-chip" data-upstream-act="seekBack10">减少 10 秒</button>
        <button class="setting-chip" data-upstream-act="seekForward10">增加 10 秒</button>
        <button class="setting-chip" data-upstream-act="refreshStream">刷新（重新取流）</button>
        <button class="setting-chip" data-upstream-act="lockGesture" id="btn-lock-gesture">锁定手势</button>
        <button class="setting-chip" data-upstream-act="incognito" id="btn-incognito">无痕播放</button>
        ${ctx.live || ctx.liveSite ? '' : `
        <button class="setting-chip" data-upstream-act="playWithMpv">用 MPV 播放</button>
        <button class="setting-chip" data-upstream-act="openEpisodeWeb">打开本集网页</button>`}
        <button class="setting-chip" data-v336-act="player-assistant">界面与快捷键</button>
        <button class="setting-chip" data-v336-act="subtitle-search">字幕与弹幕面板</button>
      </div>
    `;
    sheet.style.display = 'block';
    sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => { sheet.style.display = 'none'; });
    sheet.querySelectorAll<HTMLElement>('[data-v336-act]').forEach((el) =>
      el.addEventListener('click', () => openV336Panel(el.dataset.v336Act || '')));
    sheet.querySelectorAll<HTMLElement>('[data-orient]').forEach((el) =>
      el.addEventListener('click', () => {
        sheet.style.display = 'none';
        toggleOrientation(el.dataset.orient === 'portrait');
      }));
    sheet.querySelectorAll<HTMLElement>('[data-aspect]').forEach((el) =>
      el.addEventListener('click', () => {
        aspect = normalizePlayerFit(el.dataset.aspect);
        applyAspect();
        sheet.style.display = 'none';
        toast(`画面比例 ${playerFitLabel(aspect)}`);
      }));
    sheet.querySelectorAll<HTMLElement>('[data-aid]').forEach((el) =>
      el.addEventListener('click', () => {
        mpv.selectTrack('aid', Number(el.dataset.aid)).catch(() => {});
        sheet.style.display = 'none';
        toast(renderUpstreamCopy('已切换音轨：${_audioLabel(option)}', {
          _audioLabel: el.textContent?.trim() || '音轨',
        }));
      }));
    sheet.querySelector<HTMLElement>('[data-sub-mute]')?.addEventListener('click', () => {
      setSubtitleMuted(!subtitleMuted);
      void openPlaybackSettings();
    });
    sheet.querySelectorAll<HTMLElement>('[data-sid]').forEach((el) =>
      el.addEventListener('click', () => {
        activeSubSid = Number(el.dataset.sid);
        subtitleMuted = false;
        mpv.selectTrack('sid', activeSubSid).catch(() => {});
        sheet.style.display = 'none'; toast('已切换字幕');
      }));
    sheet.querySelectorAll<HTMLElement>('[data-sidecar]').forEach((el) =>
      el.addEventListener('click', () => {
        const track = sidecars[Number(el.dataset.sidecar)];
        if (!track) return;
        sheet.style.display = 'none';
        void loadSidecar(track).then(async (res) => {
          // 无痕模式：按上游 subtitle_offset_files.dart::writeEphemeral 生成
          // 不含原字幕名的临时偏移副本（不写应用支持目录），切轨/退出统一清理。
          let mountPath = res.path;
          if (ctx.incognito) {
            const shift = await subtitleOffsetEphemeral({
              action: 'write',
              sourcePath: res.path,
              offsetMs: Math.round(subShift * 1000),
              originalName: res.name,
            }).catch(() => null);
            if (shift?.ok && shift.path) mountPath = shift.path;
          }
          await mpv.addSubtitle(mountPath, res.name);
          subtitleMuted = false;
          activeSubSid = -1;
          toast(`已挂载随片字幕：${res.name}`);
        }).catch((e) => toast(`随片字幕不可用：${String(e || '未知错误')}`));
      }));
    sheet.querySelectorAll<HTMLElement>('[data-subshift]').forEach((el) =>
      el.addEventListener('click', () => {
        const delta = Number(el.dataset.subshift);
        subShift = delta === 0 ? 0 : Math.round((subShift + delta) * 10) / 10;
        applySubShift();
        if (subOffsetKey) subtitleOffsetStore.set(subOffsetKey, SubtitleOffsetStore.fromSeconds(subShift));
        ctx.onSaveSubShift?.(subShift);
        const mid = sheet.querySelector('[data-subshift="0"]');
        if (mid) mid.textContent = `${subShift.toFixed(1)}s`;
        toast(renderUpstreamCopy('$_subtitleStatus · 偏移 $sign${_subtitleOffsetMs}ms', {
          _subtitleStatus: '字幕偏移',
          sign: subShift > 0 ? '+' : '',
          _subtitleOffsetMs: Math.round(subShift * 1000),
        }));
      }));
    sheet.querySelectorAll<HTMLElement>('[data-rename-bm]').forEach((el) =>
      el.addEventListener('click', () => {
        const id = el.dataset.renameBm ?? '';
        const next = window.prompt('书签改名', el.dataset.bmLabel ?? '');
        if (next === null) return;
        ctx.onRenameBookmark?.(id, next.trim());
        void openPlaybackSettings();
      }));
    sheet.querySelectorAll<HTMLElement>('[data-upstream-act]').forEach((el) =>
      el.addEventListener('click', () => {
        const act = el.dataset.upstreamAct;
        if (act === 'seekBack10' || act === 'seekForward10') {
          const delta = act === 'seekForward10' ? 10 : -10;
          void mpv.seek(delta)
            .then(() => toast(act === 'seekForward10' ? '增加 10 秒' : '减少 10 秒'))
            .catch(() => toast('定位失败'));
          sheet.style.display = 'none';
        } else if (act === 'refreshStream') {
          sheet.style.display = 'none';
          ctx.onReload?.(lastPos);
          toast('刷新（重新取流）');
        } else if (act === 'lockGesture') {
          const locked = el.textContent !== '已锁定';
          el.textContent = locked ? '已锁定' : '锁定手势';
          el.classList.toggle('is-active', locked);
          toast(locked ? '已锁定' : '已解锁手势');
        } else if (act === 'incognito') {
          const next = el.classList.contains('is-active') ? false : true;
          el.classList.toggle('is-active', next);
          void setState({ settings: { ...s, incognito: next } } as never).catch(() => {});
          toast(next ? '无痕播放：不写入观看历史与断点' : '已退出无痕播放');
        } else if (act === 'playWithMpv') {
          // 直播（订阅直播/蜘蛛直播站）只在应用内播放，绝不交给外部播放器。
          if (ctx.live || ctx.liveSite) { toast('直播只在应用内播放'); sheet.style.display = 'none'; return; }
          void launchExternalPlayer('', ctx.url, lastPos).then(() => toast('已用 MPV 播放'))
            .catch(() => toast('外部播放器不可用'));
          sheet.style.display = 'none';
        } else if (act === 'openEpisodeWeb') {
          // 直播地址（中继 m3u8 / flv）不是网页，也不允许跳浏览器。
          if (ctx.live || ctx.liveSite) { toast('直播只在应用内播放'); sheet.style.display = 'none'; return; }
          if (/^https?:/i.test(ctx.url)) void openExternal(ctx.url).catch(() => {});
          else toast('当前地址不是网页链接');
          sheet.style.display = 'none';
        }
      }));
    sheet.querySelector<HTMLElement>('[data-watch-mark]')?.addEventListener('click', () => {
      if (!watchStateKey) return;
      const st = loadWatchState();
      void assistantWatchMark(st, watchStateKey, 'unwatched', Date.now())
        .then((next) => {
          saveWatchState(next);
          watchStatus = 'unwatched';
          sheet.style.display = 'none';
          toast('已标记本集未看，旧窗口「已看」重放将被拒绝');
        })
        .catch(() => toast('标记未看失败'));
    });
    sheet.querySelectorAll<HTMLElement>('[data-jump-bm]').forEach((el) =>
      el.addEventListener('click', () => {
        const pos = Number(el.dataset.jumpBm) / 1000;
        const bmDur = Number(el.dataset.bmDuration ?? 0) / 1000;
        const doJump = () => {
          mpv.setProperty('time-pos', String(pos)).catch(() => {});
          sheet.style.display = 'none'; toast(`已跳转到 ${fmt(pos)}`);
        };
        if (bmDur <= 0) { doJump(); return; }
        void mpv.getProperty('duration').then((d) => {
          const cur = Number(d) || 0;
          if (cur > 0 && Math.abs(cur - bmDur) / bmDur > 0.2) {
            const box = document.createElement('div');
            box.className = 'overlay';
            box.innerHTML = `<div class="dialog"><h2>时间轴可能不同</h2><p>书签记录的片长与当前版本差异明显，跳转位置可能不准确，是否仍要跳转？</p><div class="dialog__actions"><button class="btn-ghost" data-no>取消</button><button class="btn-primary" data-yes>仍要跳转</button></div></div>`;
            document.body.appendChild(box);
            box.querySelector('[data-no]')?.addEventListener('click', () => box.remove());
            box.querySelector('[data-yes]')?.addEventListener('click', () => { box.remove(); doJump(); });
          } else doJump();
        }).catch(doJump);
      }));
    // 对齐上游「更多 → 复制播放直链」：只复制当前播放 URL，不携带请求头/Cookie。
    sheet.querySelector<HTMLElement>('[data-copy-link]')?.addEventListener('click', () => {
      const link = copyableText(ctx.url);
      if (!link) { toast('暂无可复制的播放地址'); return; }
      void navigator.clipboard.writeText(link).then(
        () => toast('播放直链已复制'),
        () => toast('复制失败，请检查剪贴板权限'),
      );
    });
    sheet.querySelector<HTMLElement>('[data-online-sub]')?.addEventListener('click', () => {
      void openOnlineSubtitles();
    });
  };

  /** 在线字幕搜索 / 下载 / 挂载（对齐上游 subtitle_service + subtitle_panel）。 */
  const openOnlineSubtitles = async () => {
    const defaultKw = ctx.vod?.name || ctx.title || '';
    let candidates: SubtitleCandidate[] = [];
    let message = '';
    let loading = false;
    let choicesFor: { candidate: SubtitleCandidate; result: SubtitleDownloadResult } | null = null;

    const mount = async (c: SubtitleCandidate, choiceName?: string) => {
      try {
        const result = choiceName
          ? await subtitleSelectCached(c, choiceName)
          : await subtitleDownload(c);
        if (result.choices.length > 1 && !choiceName) {
          choicesFor = { candidate: c, result };
          message = `该字幕包内有 ${result.choices.length} 条字幕，请选择一条挂载`;
          paint();
          return;
        }
        await mpv.addSubtitle(result.path, result.name);
        subtitleMuted = false;
        activeSubSid = -1;
        toast(`已挂载字幕：${result.name}`);
        sheet.style.display = 'none';
      } catch (e) {
        message = `字幕下载失败：${String(e || '未知错误')}`;
        paint();
      }
    };

    const paint = () => {
      sheet.innerHTML = `
        <div class="player-sheet__head">在线搜索字幕 <button data-sheet-close>✕</button></div>
        <div class="sub-search" style="display:flex;gap:8px;margin:10px 0">
          <input id="sub-kw" class="dialog-input" style="flex:1" value="${esc(defaultKw)}" placeholder="输入片名关键词（可去掉年份/站点标签）" />
          <button class="btn-tonal" data-sub-search ${loading ? 'disabled' : ''}>${loading ? '搜索中…' : '搜索'}</button>
        </div>
        <div class="set-hint" style="margin-bottom:8px">来源：SubtitleCat（免 token）· ASSRT（设置页配 token）· 自定义字幕 API；中文优先排序</div>
        ${choicesFor ? `<div class="panel__title">选择包内字幕 · ${esc(choicesFor.candidate.title)}</div>
          ${choicesFor.result.choices.map((c) => `<div class="setting-item" data-sub-choice="${esc(c.name)}" data-sub-cid="${esc(choicesFor!.candidate.providerId)}|${esc(choicesFor!.candidate.id)}">
            <span class="setting-item__label">${esc(c.name)}<small>${esc(c.format.toUpperCase())} · ${(c.byteLength / 1024).toFixed(1)} KB</small></span>
            <span class="setting-item__value">挂载 ›</span>
          </div>`).join('')}` : ''}
        ${message ? `<div class="set-hint" style="margin-bottom:8px">${esc(message)}</div>` : ''}
        ${loading ? '<div class="empty">正在检索字幕源…</div>' : candidates.length ? candidates.map((c, i) => `
          <div class="setting-item" data-sub-get="${i}">
            <span class="setting-item__label">${esc(c.title)}<small>${esc(c.providerName)} · ${esc(c.language)} · ${esc(c.format)} · ${esc(c.detail || '')}</small></span>
            <span class="setting-item__value">下载挂载 ›</span>
          </div>`).join('') : '<div class="empty">未搜到匹配字幕；可修改关键词，或在设置页配置 asrt token / 自定义字幕 API</div>'}
        <div style="margin-top:10px"><button class="btn-ghost" data-sub-back>‹ 返回播放设置</button></div>
      `;
      sheet.style.display = 'block';
      sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => { sheet.style.display = 'none'; });
      sheet.querySelector('[data-sub-back]')?.addEventListener('click', () => void openPlaybackSettings());
      sheet.querySelector('[data-sub-search]')?.addEventListener('click', () => void doSearch());
      sheet.querySelector<HTMLInputElement>('#sub-kw')?.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') void doSearch();
      });
      sheet.querySelectorAll<HTMLElement>('[data-sub-get]').forEach((el) =>
        el.addEventListener('click', () => {
          const c = candidates[Number(el.dataset.subGet)];
          if (c) void mount(c);
        }));
      sheet.querySelectorAll<HTMLElement>('[data-sub-choice]').forEach((el) =>
        el.addEventListener('click', () => {
          if (!choicesFor) return;
          void mount(choicesFor.candidate, el.dataset.subChoice);
        }));
    };

    const doSearch = async () => {
      const kw = sheet.querySelector<HTMLInputElement>('#sub-kw')?.value.trim() || defaultKw;
      if (!kw) { message = '请输入片名关键词'; paint(); return; }
      candidates = [];
      choicesFor = null;
      message = '';
      loading = true;
      paint();
      try {
        candidates = await subtitleSearch({ title: kw, rawName: ctx.title });
        if (!candidates.length) message = '三个字幕源均未返回候选，试试更短的片名或配置 token';
      } catch (e) {
        message = `字幕搜索失败：${String(e || '未知错误')}`;
      }
      loading = false;
      paint();
    };

    paint();
    if (defaultKw) await doSearch();
  };

  // 截图（对齐上游 frame_storage_io 唯一命名）
  root.querySelector('#btn-screenshot')?.addEventListener('click', async (e) => {
    e.stopPropagation();
    try {
      const p = await mpv.screenshot();
      const supportDir = p.replace(/[\\/][^\\/]+$/, '');
      const res = await frameCaptureHandle({
        action: 'store', supportDir, title: ctx.title, sourcePath: p, nowMs: Date.now(), seq: 1,
      });
      const saved = res.ok && typeof res.path === 'string' ? res.path : p;
      toast(saved ? `已截图：${saved.split(/[\\/]/).pop()}` : '已截图');
    } catch { toast('截图失败'); }
  });

  // 全屏按钮：对齐上游桌面端的窗口级全屏。
  // 旧实现调用 mpv.setOrientation（桌面端是空实现），点了没有任何效果；
  // 改为 Tauri 主窗口 set_fullscreen。竖屏看剧入口仍保留在「播放设置」面板里
  // （对齐上游 Android 的横/竖屏切换），两者互不冲突。
  const fsBtn = root.querySelector<HTMLButtonElement>('#btn-fullscreen')!;
  let immersive = false;
  // 对齐上游：双击画面与全屏按钮共用同一入口，状态只在此处翻转，避免两者不一致。
  const toggleFullscreen = () => {
    immersive = !immersive;
    setLabel(fsBtn, immersive ? '退出全屏' : '全屏');
    fsBtn.title = immersive ? '退出全屏' : '全屏';
    void windowToggleFullscreen()
      .then(() => {
        // 窗口进入/退出全屏后尺寸变化，重新把 mpv 子窗口贴合客户区。
        window.setTimeout(() => void mpv.syncVideo().catch(() => {}), 250);
      })
      .catch(() => {
        // 切换失败要把状态翻回来，否则按钮文案与真实全屏状态不符。
        immersive = !immersive;
        setLabel(fsBtn, immersive ? '退出全屏' : '全屏');
        toast('全屏切换失败');
      });
  };
  fsBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    toggleFullscreen();
  });

  // ===== 直播专用控制栏（对齐上游 live_player_page.dart）=====
  if (ctx.live) {
    const li = ctx.live;
    // 置顶：对齐上游 _toggleAlwaysOnTop（仅本次播放生效）
    let onTop = false;
    const onTopBtn = root.querySelector<HTMLButtonElement>('#btn-live-on-top');
    onTopBtn?.addEventListener('click', (e) => {
      e.stopPropagation();
      onTop = !onTop;
      void windowSetAlwaysOnTop(onTop).catch(() => {});
      onTopBtn.classList.toggle('is-active', onTop);
      toast(onTop ? '窗口已置顶（仅本次播放生效）' : '已取消窗口置顶');
    });
    // 画中画/小窗：对齐上游 _toggleMini，桌面等效为缩小并置顶
    root.querySelector('#btn-live-pip')?.addEventListener('click', (e) => {
      e.stopPropagation();
      void windowTogglePip().then((mini) => { pipActive = mini; toast(mini ? '小窗播放' : '已退出小窗'); }).catch(() => toast('小窗切换失败'));
    });
    // 线路切换：顶栏「N 条线路」→ 底部 sheet 列出本频道全部线路（对齐上游 _showLines）
    const showLines = () => {
      if (li.lines.length <= 1) { toast('该频道只有一条线路'); return; }
      sheet.innerHTML = `
        <div class="player-sheet__head">线路 · ${esc(li.channelName)} <button data-sheet-close>✕</button></div>
        <div class="sub-list">${li.lines.map((ln, i) => `
          <button class="sub-list-row ${i === li.lineIndex ? 'is-selected' : ''}" data-line="${i}">
            <span class="sub-list-row__icon">${icons.list}</span>
            <span class="sub-list-row__body"><span class="sub-list-row__title">${esc(ln.name)}</span>
            <span class="sub-list-row__sub">${i === li.lineIndex ? '正在使用' : '点击切换'}</span></span>
          </button>`).join('')}</div>`;
      sheet.style.display = 'block';
      sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => (sheet.style.display = 'none'));
      sheet.querySelectorAll<HTMLElement>('[data-line]').forEach((b) =>
        b.addEventListener('click', (ev) => {
          ev.stopPropagation();
          const idx = Number(b.dataset.line ?? 0);
          sheet.style.display = 'none';
          if (idx !== li.lineIndex) li.onSwitchLine?.(li.lines[idx]);
        }));
    };
    root.querySelector('#btn-live-lines')?.addEventListener('click', (e) => { e.stopPropagation(); showLines(); });
    // 换台：对齐上游 _showChannelPicker 两级菜单（左分组 → 右频道网格）。
    // 复用直播页 .live-desktop/.live-sidebar/.live-grid/.live-tile 样式，保持视觉一致。
    const showChannelPicker = () => {
      const groups = li.groups;
      if (!groups.length) { toast('没有可换的频道'); return; }
      // 对齐上游 _showChannelPicker + channel_grid.dart：默认展开当前频道所在分组，
      // 打开时按网格几何粗定位到当前频道行，下一帧再精确居中。
      let activeGroup = groups.findIndex((g) => g.channels.some((c) => c.name === li.channelName));
      if (activeGroup < 0) activeGroup = 0;
      const activeIndex = Math.max(0, groups[activeGroup].channels.findIndex((c) => c.name === li.channelName));
      sheet.innerHTML = `
        <div class="player-sheet__head">换台 <button data-sheet-close>✕</button></div>
        <div class="live-desktop">
          <div class="live-sidebar" id="picker-sidebar">
            ${groups.map((g, i) => `<button class="live-group ${i === activeGroup ? 'is-active' : ''}" data-pgroup="${i}"><span class="live-group__name">${esc(g.name)}</span><span class="live-group__count">${g.channels.length}</span></button>`).join('')}
          </div>
          <div class="live-grid-wrap">
            ${groups.map((g, i) => `<div class="live-grid" data-pgrid="${i}" style="display:${i === activeGroup ? 'grid' : 'none'}">${g.channels.map((c, j) => `
              <button class="live-tile ${i === activeGroup && j === activeIndex ? 'is-active' : ''}" data-pch="${i}:${j}" title="${esc(c.name)}">
                <span class="live-tile__logo">${esc(Array.from(c.name.trim())[0] ?? '?')}</span>
                <span class="live-tile__body"><span class="live-tile__name">${esc(c.name)}</span>
                <span class="live-tile__sub">${esc(c.name === li.channelName ? '正在播放' : '点击换台')}</span></span>
                <span class="live-tile__play">${icons.play}</span>
              </button>`).join('')}</div>`).join('')}
          </div>
        </div>`;
      sheet.style.display = 'block';
      const pickerWrap = sheet.querySelector<HTMLElement>('.live-grid-wrap');
      const activeTile = sheet.querySelector<HTMLElement>(`[data-pch="${activeGroup}:${activeIndex}"]`);
      if (pickerWrap && activeTile) {
        requestAnimationFrame(() => {
          const cols = channelGridColumns(pickerWrap.clientWidth);
          const maxOffset = Math.max(0, pickerWrap.scrollHeight - pickerWrap.clientHeight);
          pickerWrap.scrollTop = channelGridOffsetFor(activeIndex, cols, pickerWrap.clientHeight, maxOffset);
          activeTile.scrollIntoView({ block: 'nearest', inline: 'nearest' });
        });
      }
      sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => (sheet.style.display = 'none'));
      sheet.querySelectorAll<HTMLElement>('[data-pgroup]').forEach((b) =>
        b.addEventListener('click', () => {
          const g = b.dataset.pgroup;
          sheet.querySelectorAll('[data-pgroup]').forEach((x) => x.classList.remove('is-active'));
          b.classList.add('is-active');
          sheet.querySelectorAll<HTMLElement>('[data-pgrid]').forEach((grid) => {
            grid.style.display = grid.dataset.pgrid === g ? 'grid' : 'none';
          });
        }));
      sheet.querySelectorAll<HTMLElement>('[data-pch]').forEach((b) =>
        b.addEventListener('click', (ev) => {
          ev.stopPropagation();
          const [gi, ci] = (b.dataset.pch ?? '').split(':').map(Number);
          const ch = groups[gi]?.channels[ci];
          if (!ch) return;
          sheet.style.display = 'none';
          if (ch.name !== li.channelName || ch.url !== li.lines[li.lineIndex]?.url) li.onSwitchChannel?.(ch);
          else toast('正在播放该频道');
        }));
    };
    root.querySelector('#btn-live-channels')?.addEventListener('click', (e) => { e.stopPropagation(); showChannelPicker(); });
    // 详情：对齐上游 _toggleDetails 的信息悬浮层（频道 / 线路 / 订阅源 / EPG / 播放状态）
    root.querySelector('#btn-live-detail')?.addEventListener('click', (e) => {
      e.stopPropagation();
      const cur = li.lines[li.lineIndex];
      sheet.innerHTML = `
        <div class="player-sheet__head">直播详情 <button data-sheet-close>✕</button></div>
        <div class="setting-item"><span class="setting-item__label">频道</span><span class="setting-item__value">${esc(li.channelName)}</span></div>
        <div class="setting-item"><span class="setting-item__label">线路</span><span class="setting-item__value">${esc(li.lineName)}（${li.lineIndex + 1}/${li.lines.length}）</span></div>
        <div class="setting-item"><span class="setting-item__label">订阅源</span><span class="setting-item__value">${esc(li.sourceName)}</span></div>
        ${li.epgNow ? `<div class="setting-item"><span class="setting-item__label">正在播</span><span class="setting-item__value">${esc(li.epgNow)}</span></div>` : ''}
        ${li.epgNext ? `<div class="setting-item"><span class="setting-item__label">下一档</span><span class="setting-item__value">${esc(li.epgNext)}</span></div>` : ''}
        <div class="setting-item"><span class="setting-item__label">播放地址</span><span class="setting-item__value" style="max-width:60%;overflow-wrap:anywhere">${esc((cur?.url ?? ctx.url).slice(0, 160))}</span></div>
        <div class="overlay-settings-actions" style="margin-top:12px">
          <button class="btn-tonal" id="live-overlay-toggle">${overlayVisible ? '隐藏悬浮层' : '显示悬浮层'}</button>
          <button class="btn-tonal" id="live-overlay-settings">悬浮层指标设置</button>
        </div>`;
      sheet.style.display = 'block';
      sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => (sheet.style.display = 'none'));
      sheet.querySelector('#live-overlay-toggle')?.addEventListener('click', (ev) => {
        ev.stopPropagation();
        overlayVisible = !overlayVisible;
        applyOverlayStyle();
        if (overlayVisible) { void refreshMediaStats(true); renderOverlay(); }
        saveOverlay();
        sheet.style.display = 'none';
        toast(overlayVisible ? '悬浮层已显示' : '悬浮层已隐藏');
      });
      sheet.querySelector('#live-overlay-settings')?.addEventListener('click', (ev) => {
        ev.stopPropagation();
        openOverlaySettings();
      });
      li.onDetail?.();
      showControls();
    });
    // 诊断：对齐上游 _showLiveDiagnosis「本次播放诊断」
    root.querySelector('#btn-live-diagnose')?.addEventListener('click', (e) => {
      e.stopPropagation();
      void mpv.getState().then((st) => {
        sheet.innerHTML = `
          <div class="player-sheet__head">本次播放诊断 <button data-sheet-close>✕</button></div>
          <div class="setting-item"><span class="setting-item__label">频道</span><span class="setting-item__value">${esc(li.channelName)} · ${esc(li.lineName)}</span></div>
          <div class="setting-item"><span class="setting-item__label">播放状态</span><span class="setting-item__value">${st.paused ? '已暂停' : '播放中'}</span></div>
          <div class="setting-item"><span class="setting-item__label">已播时长</span><span class="setting-item__value">${fmt(st.timePos)}</span></div>
          <div class="setting-item"><span class="setting-item__label">请求头</span><span class="setting-item__value">${Object.keys(ctx.headers ?? {}).length ? esc(Object.keys(ctx.headers ?? {}).join(', ')) : '无'}</span></div>
          <div class="setting-item"><span class="setting-item__label">最终地址</span><span class="setting-item__value" style="max-width:60%;overflow-wrap:anywhere">${esc((st.path || ctx.url).slice(0, 160))}</span></div>
          <div class="setting-item"><span class="setting-item__label">中继实时下行</span><span class="setting-item__value" id="diag-relay-speed">读取中…</span></div>`;
        void relaySpeedStatus().then((r) => {
          const el = sheet.querySelector('#diag-relay-speed');
          if (el) el.textContent = r.text || (r.totalBytes > 0 ? '静止（无新流量）' : '未经过本机中继');
        }).catch(() => {
          const el = sheet.querySelector('#diag-relay-speed');
          if (el) el.textContent = '读取失败';
        });
        sheet.style.display = 'block';
        sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => (sheet.style.display = 'none'));
        showControls();
      }).catch(() => toast('诊断信息读取失败'));
    });
    // 刷新：对齐上游 _open(_line) 重新打开当前线路
    root.querySelector('#btn-live-refresh')?.addEventListener('click', (e) => {
      e.stopPropagation();
      toast('正在刷新当前线路…');
      li.onRefresh?.();
    });
    // 键盘：直播模式 ↑/↓ = 换台（对齐上游），Enter = 全屏，其余沿用通用语义。
    const livePrevChannel = () => {
      const cur = li.lines[li.lineIndex];
      const all = li.groups.flatMap((g) => g.channels);
      const i = all.findIndex((c) => c.url === cur?.url && c.name === cur?.name);
      if (i > 0) li.onSwitchChannel?.(all[i - 1]);
      else toast('已经是第一个频道');
    };
    const liveNextChannel = () => {
      const cur = li.lines[li.lineIndex];
      const all = li.groups.flatMap((g) => g.channels);
      const i = all.findIndex((c) => c.url === cur?.url && c.name === cur?.name);
      if (i >= 0 && i < all.length - 1) li.onSwitchChannel?.(all[i + 1]);
      else toast('已经是最后一个频道');
    };
    (page as unknown as { _liveKeys?: (e: KeyboardEvent) => boolean })._liveKeys = (e: KeyboardEvent) => {
      switch (e.code) {
        case 'ArrowUp': e.preventDefault(); livePrevChannel(); return true;
        case 'ArrowDown': e.preventDefault(); liveNextChannel(); return true;
        case 'Enter': e.preventDefault(); toggleFullscreen(); return true;
        default: return false;
      }
    };
    // 直播顶栏无最小化按钮；窗口控制保留电源（退出软件）。
  }

  // 方向切换（竖屏看剧）：上游 _applyAndroidOrientation 的入口，收进设置面板，
  // 由用户明确选择，避免误触。切换后 Kotlin 层会重新加载并从原进度恢复。
  const toggleOrientation = (portrait: boolean) => {
    mpv.setOrientation(portrait)
      .then(() => {
        toast(portrait ? '已切竖屏播放' : '已切横屏播放');
        window.setTimeout(() => danmaku.resize(), 500);
      })
      .catch((err) => toast(`方向切换失败：${String(err ?? '').slice(0, 80)}`));
  };

  // 进度条拖拽
  const progress = root.querySelector<HTMLElement>('#player-progress')!;
  const preview = root.querySelector<HTMLElement>('#player-progress-preview');
  const chaptersEl = root.querySelector<HTMLElement>('#player-chapters');
  /** 章节刻度（对齐上游 timeline_preview/chapter_timeline.dart）。 */
  let chapters: Array<{ title: string; time: number }> = [];
  let chaptersForDuration = 0;
  let markSignature = '';
  const renderChapters = () => {
    if (!chaptersEl) return;
    if (!s.timelinePreview || !duration || duration <= 0) {
      chaptersEl.innerHTML = '';
      clearTimelineMarks(progress);
      chaptersForDuration = 0;
      markSignature = '';
      return;
    }
    const chapterRows = chapters.filter((c) => c.time >= 0 && c.time <= duration);
    const marks: TimelineMark[] = [
      ...chapterRows.map((c) => ({ atUs: Math.round(c.time * 1_000_000), kind: 'chapter' as const })),
      ...(ctx.bookmarks ?? [])
        .filter((b) => b.positionMs >= 0 && b.positionMs <= duration * 1000)
        .map((b) => ({ atUs: Math.round(b.positionMs * 1000), kind: 'bookmark' as const })),
    ];
    const signature = `${duration}|${marks.length}|${marks.map((m) => `${m.kind}:${m.atUs}`).join(',')}`;
    if (chaptersForDuration === duration && chaptersEl.childElementCount === chapterRows.length && markSignature === signature) return;
    chaptersForDuration = duration;
    markSignature = signature;
    chaptersEl.innerHTML = chapterRows
      .map((c) => `<span class="player-chapter" style="left:${((c.time / duration) * 100).toFixed(3)}%" title="${esc(c.title)}"></span>`)
      .join('');
    void paintTimelineMarks(progress, marks, Math.round(duration * 1_000_000)).catch(() => {});
  };
  // 本地 WebVTT 缩略图索引（对齐上游 timeline_preview/local_vtt_index.dart）：
  // 只读取视频同目录的 <stem>.vtt 与同目录图片 cue，由后端转 data URL 交付。
  let vttIndex: VttIndex | null = null;
  let vttImages: Record<string, string> = {};
  const previewCache = new PreviewImageCache();
  let previewGeneration = 0;
  /** 对齐上游 timeline_preview_source.dart 的复合 provider 链（trickplay → chapter → vtt → cached → onDemand）。 */
  let previewSource: CompositeTimelineSource | null = null;
  let previewCancel: TimelineCancel | null = null;
  if (localPath && s.timelinePreview) {
    const gen = ++previewGeneration;
    const vttProvider: TimelineUnitLoader = {
      tileIdentitiesFor: (ms) => {
        const cue = vttIndex ? findVttCue(vttIndex.cues, ms) : null;
        return cue ? [cue.identity] : [];
      },
      loadIdentified: async (ms, cancel) => {
        const cue = vttIndex ? findVttCue(vttIndex.cues, ms) : null;
        if (!cue || cancel.cancelled) return null;
        const url = previewCache.get(cue.identity) ?? vttImages[cue.imagePath];
        return url ? { bytes: new TextEncoder().encode(url), identity: cue.identity } : null;
      },
    };
    const cachedProvider: TimelineUnitLoader = {
      tileIdentitiesFor: () => [],
      loadIdentified: async (ms) => {
        const cue = vttIndex ? findVttCue(vttIndex.cues, ms) : null;
        const url = cue ? previewCache.get(cue.identity) : null;
        return url ? { bytes: new TextEncoder().encode(url), identity: cue!.identity } : null;
      },
    };
    previewSource = createTimelineSource({
      localVtt: vttProvider,
      cached: cachedProvider,
      providerTimeoutMs: TIMELINE_BUDGET.loadTimeoutMs,
    });
    // 对齐上游 timeline_preview_internals.dart::runBoundedProvider：
    // 超时或代次变化时先取消并丢弃迟到结果，不让过期缩略图覆盖当前会话。
    void runBoundedProvider(
      gen,
      () => previewGeneration,
      TIMELINE_BUDGET.loadTimeoutMs,
      () => timelinePreviewData(localPath),
    ).then((data) => {
      if (!data || gen !== previewGeneration || !previewSource) return;
      vttIndex = parseVttIndex(data.vtt);
      vttImages = data.images;
    }).catch(() => {});
  }
  void mpv.getProperty('chapter-list').then((raw) => {
    const arr = JSON.parse(raw) as unknown;
    if (!Array.isArray(arr)) return;
    chapters = arr
      .filter((x): x is Record<string, unknown> => !!x && typeof x === 'object')
      .map((x) => ({ title: String(x.title ?? ''), time: Number(x.time ?? 0) }))
      .filter((x) => Number.isFinite(x.time))
      .sort((a, b) => a.time - b.time);
    renderChapters();
  }).catch(() => { chapters = []; });

  let seeking = false;
  const seekToRatio = (clientX: number) => {
    if (!duration) return;
    const rect = progress.getBoundingClientRect();
    const ratio = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
    const target = ratio * duration;
    mpv.seek(target - lastPos).catch(() => {});
    lastPos = target;
    // 拖动进度条是用户主动 seek：刷新看门狗基准，避免正常缓冲被误判卡死重取流。
    onUserSeek(`进度条 → ${target.toFixed(1)}s`);
    lastProgressAt = Date.now();
    // 上游 Slider 轨道两端各内缩 12px（overlay 半径），fill/thumb 同口径。
    if (fill) fill.style.width = `calc(12px + (100% - 24px) * ${ratio})`;
    if (thumb) thumb.style.left = `calc(12px + (100% - 24px) * ${ratio})`;
    if (timeEl) timeEl.textContent = fmt(target);
    if (totalEl) totalEl.textContent = fmt(duration);
    // 时间轴预览（对齐上游 timeline_preview / chapter_timeline）：
    // 拖动时在拇指上方浮出缩略图（本地 VTT 索引）、目标时间点与所在章节名，
    // 进度条上标出章节刻度。
    renderChapters();
    if (preview && s.timelinePreview) {
      const chapter = chapters.filter((c) => c.time <= target).pop();
      const label = `${fmt(target)} / ${fmt(duration)}${chapter?.title ? ` · ${chapter.title}` : ''}`;
      const cue = vttIndex ? findVttCue(vttIndex.cues, target * 1000) : null;
      const showPreview = (img: string | null) => {
        if (img && cue) {
          previewCache.put(cue.identity, img);
          // 对齐上游 decodeAndEncodeTimelineImage：裁剪矩形与输出尺寸必须落在预算内。
          const cropBox = cue.width && cue.height
            ? validateTimelineCrop(
                1,
                TIMELINE_BUDGET.maxImageDimension,
                TIMELINE_BUDGET.maxImageDimension,
                TIMELINE_BUDGET.maxDecodeWidth,
                TIMELINE_BUDGET.maxDecodeHeight,
                { x: cue.x ?? 0, y: cue.y ?? 0, width: cue.width, height: cue.height },
              )
            : null;
          const cropStyle = cropBox
            ? `width:${cropBox.outW}px;height:${cropBox.outH}px;transform:translate(${-(cue.x ?? 0)}px,${-(cue.y ?? 0)}px)`
            : '';
          preview.innerHTML = `<div class="player-progress__thumb-box"><img class="player-progress__thumb-img" src="${img}" style="${cropStyle}" alt="" /></div><span>${esc(label)}</span>`;
        } else {
          preview.textContent = label;
        }
        preview.hidden = false;
        preview.style.left = `${ratio * 100}%`;
      };
      // 复合 provider 链按单位身份去重；命中缓存立即显示，未命中时经 provider 异步回退。
      const identities = previewSource?.tileIdentitiesFor(target * 1000) ?? [];
      const identity = identities[0] ?? cue?.identity ?? '';
      const img = (identity ? previewCache.get(identity) : null)
        ?? (cue ? vttImages[cue.imagePath] : null);
      showPreview(img ?? null);
      if (!img && previewSource && identity) {
        if (previewCancel) previewCancel.cancel();
        previewCancel = createCancel();
        const token = previewCancel;
        void previewSource.loadIdentified(target * 1000, token).then((res) => {
          if (!res || token.cancelled || !seeking) return;
          const url = new TextDecoder().decode(res.bytes);
          if (url) showPreview(url);
        }).catch(() => {});
      }
    }
  };
  progress?.addEventListener('pointerdown', (e) => { seeking = true; seekToRatio(e.clientX); });
  window.addEventListener('pointermove', (e) => { if (seeking) seekToRatio(e.clientX); });
  window.addEventListener('pointerup', () => {
    seeking = false;
    if (preview) preview.hidden = true;
  });

  // 进度条右键取点（对齐上游 _onProgressSecondaryDown / _pickSkipFromProgress）：
  // 单击按位置取片头/片尾——开头 5 分钟内 = 片头，结尾 5 分钟内 = 片尾；
  // 短片按前后各一半切分；300ms 内同一位置二次右键 = 清除本资源记录。
  let skipTapLast = 0;
  let skipTapX = -1000;
  let skipTapTimer = 0;
  progress?.addEventListener('contextmenu', (e) => {
    e.preventDefault();
    if (looksLive || !duration) return;
    const now = Date.now();
    const rect = progress.getBoundingClientRect();
    const x = e.clientX;
    const isDouble = now - skipTapLast <= 300 && Math.abs(x - skipTapX) <= 24;
    clearTimeout(skipTapTimer);
    if (isDouble) {
      skipTapLast = 0;
      saveSkip(0, 0, '');
      toast('已清除本资源的片头/片尾记录');
      return;
    }
    skipTapLast = now;
    skipTapX = x;
    skipTapTimer = window.setTimeout(() => {
      const usable = Math.max(1, rect.width - 24);
      const ratio = Math.min(1, Math.max(0, (x - rect.left - 12) / usable));
      const picked = ratio * duration;
      const remaining = duration - picked;
      const win = 300; // 5 分钟
      let asIntro: boolean;
      if (duration <= win * 2) asIntro = picked <= duration / 2;
      else if (picked <= win) asIntro = true;
      else if (remaining <= win) asIntro = false;
      else { toast('右键取点：请在开头或结尾 5 分钟内点击'); return; }
      if (asIntro) {
        const intro = clampSkip(picked);
        if (intro <= 0) { toast('该位置为 0 秒，片头无需跳过'); return; }
        saveSkip(intro, skipState.outro, `第${currentEpisode + 1}集`);
        if (lastPos < intro) { introApplied = false; applyIntroSkip(); }
        toast(`片头已设为 ${fmt(intro)}（本资源所有剧集）`);
      } else {
        const outro = clampSkip(remaining);
        if (outro <= 1) { toast('离结尾太近，请点得更靠前'); return; }
        saveSkip(skipState.intro, outro, `第${currentEpisode + 1}集`);
        toast(`片尾已设为剩 ${fmt(outro)}（本资源所有剧集）`);
      }
    }, 310);
  });

  // 手势对齐上游 player_page.dart：
  //   - 右半屏上下滑动调音量，左半屏上下滑动调亮度（本包无系统亮度插件，仅提示）；
  //   - 单击只切换播放/暂停，取消「点左右半屏快退/快进」（用户要求，改由进度条拖拽）；
  //   - 避开上下系统栏手势区，滑动量按可用高度的 65% 换算（上游 _onVerticalDragUpdate）。
  let touchStart: { x: number; y: number; t: number } | null = null;
  let clickTimer = 0; // 单击延迟执行，给双击判定留出窗口（对齐上游手势仲裁）

  // 长按快进倍率（对齐上游 PlayerSettings.holdToSpeedRate / _holdToSpeed）：
  // 长按画面超过阈值 → 临时把 mpv rate 设为档位倍率，松手恢复普通倍速；
  // 右上角小提示（不占画面中间），与单击/双击/滑动音量手势互斥。
  const holdRate = normalizeHoldRate(s.holdToSpeedRate);
  let holdTimer = 0;
  let holdActive = false;
  let holdChip = root.querySelector<HTMLElement>('#player-hold-rate-chip');
  if (!holdChip) {
    holdChip = document.createElement('div');
    holdChip.id = 'player-hold-rate-chip';
    holdChip.className = 'player-hold-rate-chip';
    root.appendChild(holdChip);
  }
  const cancelHold = () => {
    clearTimeout(holdTimer);
    holdTimer = 0;
    if (holdActive) {
      holdActive = false;
      mpv.setRate(rate).catch(() => {}); // 恢复长按前的普通倍速
      if (holdChip) holdChip.style.display = 'none';
    }
  };
  const startHold = () => {
    if (holdRate <= 0) return; // 0=关闭
    clearTimeout(holdTimer);
    holdTimer = window.setTimeout(() => {
      holdTimer = 0;
      holdActive = true;
      mpv.setRate(holdRate).catch(() => {});
      if (holdChip) {
        holdChip.textContent = `${holdRateLabel(holdRate)} 快进`;
        holdChip.style.display = 'block';
      }
    }, 350); // 对齐移动端长按判定窗口
  };
  const initialVolume = Math.min(100, Math.max(0, Math.round(ctx.initialVolume ?? 100)));
  let volume = initialVolume;
  let lastVolume = initialVolume > 0 ? initialVolume : 100; // 静音前的音量，M 键/静音按钮取消静音时恢复（对齐上游 _lastVolume）
  let persistVolumeTimer = 0;
  const volumeIcon = () => (volume <= 0 ? icons.volumeOff : volume < 50 ? icons.volumeDown : icons.volume);
  const volumeToggleBtn = root.querySelector<HTMLButtonElement>('#btn-volume-toggle');
  const volumeHud = new VolumeHud(root);
  const setVolume = (v: number, flash = true) => {
    volume = Math.min(100, Math.max(0, Math.round(v)));
    if (volume > 0) lastVolume = volume;
    mpv.setVolume(volume).catch(() => {});
    // 防抖落盘：拖动音量条时每帧不写 state.json，停手 400ms 后写一次。
    if (ctx.onVolumeChange) {
      window.clearTimeout(persistVolumeTimer);
      persistVolumeTimer = window.setTimeout(() => ctx.onVolumeChange?.(volume), 400);
    }
    // 音量条是竖直的（CSS height），填充必须改 height；旧代码改 width 导致拖动无视觉反馈。
    volumeFill.style.height = `${volume}%`;
    volumeText.textContent = `${volume}%`;
    if (volumeToggleBtn) volumeToggleBtn.innerHTML = volumeIcon();
    if (!flash) return;
    volumeHud.show(volume / 100);
    volumeBox.style.display = 'flex';
    clearTimeout((volumeBox as unknown as { _t?: number })._t!);
    (volumeBox as unknown as { _t?: number })._t = window.setTimeout(() => (volumeBox.style.display = 'none'), 1200);
  };
  const toggleMute = () => {
    setVolume(volume > 0 ? 0 : (lastVolume > 0 ? lastVolume : 100));
  };

  // 音量条拖动：竖直条，顶部=100%、底部=0%。点击/拖动立即生效（对齐上游 showVolumeSheet 的 onChanged/onCommit）。
  const volumeBar = root.querySelector<HTMLElement>('#player-volume-bar')!;
  let volumeDragging = false;
  const setVolumeFromBar = (clientY: number) => {
    const rect = volumeBar.getBoundingClientRect();
    const ratio = Math.min(1, Math.max(0, (rect.bottom - clientY) / rect.height));
    setVolume(ratio * 100);
  };
  volumeBar.addEventListener('pointerdown', (e) => {
    e.stopPropagation();
    volumeDragging = true;
    try { volumeBar.setPointerCapture(e.pointerId); } catch { /* 忽略 */ }
    setVolumeFromBar(e.clientY);
  });
  volumeBar.addEventListener('pointermove', (e) => { if (volumeDragging) setVolumeFromBar(e.clientY); });
  const endVolumeDrag = () => { volumeDragging = false; };
  volumeBar.addEventListener('pointerup', endVolumeDrag);
  volumeBar.addEventListener('pointercancel', endVolumeDrag);

  // 鼠标滚轮调音量：对齐上游 _onWheelVolume（向上加、向下减，每次 5%）。
  surface.addEventListener('wheel', (e) => {
    e.preventDefault();
    setVolume(volume + (e.deltaY < 0 ? 5 : -5));
  }, { passive: false });
  const isVolumeZone = (clientX: number) => {
    const rect = surface.getBoundingClientRect();
    return clientX >= rect.left + rect.width / 2;
  };
  const inSafeDragZone = (clientY: number) => {
    const rect = surface.getBoundingClientRect();
    const guard = 48; // 上游 topGuard/bottomGuard：避开状态栏与系统导航栏手势区
    return clientY >= rect.top + guard && clientY <= rect.bottom - guard;
  };
  surface.addEventListener('pointerdown', (e) => {
    touchStart = { x: e.clientX, y: e.clientY, t: Date.now() };
    startHold(); // 长按快进：阈值内不移动即触发
  });
  surface.addEventListener('pointermove', (e) => {
    if (!touchStart) return;
    // 滑动（调音量/亮度）与长按互斥：移动超过阈值就取消长按判定。
    if (Math.abs(e.clientX - touchStart.x) > 12 || Math.abs(e.clientY - touchStart.y) > 12) {
      clearTimeout(holdTimer);
      holdTimer = 0;
    }
  });
  surface.addEventListener('pointerup', (e) => {
    if (!touchStart) return;
    const dx = e.clientX - touchStart.x;
    const dy = e.clientY - touchStart.y;
    const dt = Date.now() - touchStart.t;
    const volZone = isVolumeZone(e.clientX);
    touchStart = null;
    const wasHolding = holdActive;
    cancelHold(); // 松手恢复普通倍速（若已长按）
    if (wasHolding) {
      // 长按已触发：抑制单击（不切换播放/暂停），对齐上游松手只恢复倍速。
      clearTimeout(clickTimer);
      showControls();
      return;
    }
    if (Math.abs(dy) > 12 && Math.abs(dy) > Math.abs(dx) && inSafeDragZone(e.clientY)) {
      // 上游 delta = -dy / (usableHeight * 0.65)，再按 0..1 音量映射。
      const rect = surface.getBoundingClientRect();
      const usable = Math.max(1, rect.height - 96);
      const delta = -dy / (usable * 0.65);
      if (volZone) {
        setVolume(volume + delta * 100);
      } else {
        // 无系统亮度插件：左半屏滑动给出提示，不改变 mpv 音量。
        toast('左半屏为亮度区（本设备未启用）');
      }
    } else if (isHorizontalSeekGesture(dx, dy, looksLive) && inSafeDragZone(e.clientY)) {
      // 对齐上游 seek_gesture.dart：横滑微调进度，整屏最多两分钟；进度条仍可定位全片。
      const rect = surface.getBoundingClientRect();
      const startMs = lastPos * 1000;
      const targetMs = swipeSeekTarget(startMs, duration * 1000, dx / Math.max(1, rect.width));
      void mpv.setProperty('time-pos', String(Math.round(targetMs / 1000))).catch(() => {});
      toast(swipeSeekHint(startMs, targetMs));
    } else if (Math.abs(dx) < 30 && Math.abs(dy) < 30 && dt < 400) {
      // 对齐上游：单击要等过双击判定窗口再执行，否则双击会顺带触发两次播放/暂停。
      clearTimeout(clickTimer);
      clickTimer = window.setTimeout(() => void togglePlay(), 260);
    }
    showControls();
  });
  // 指针取消 / 离开画面：必须恢复倍速，避免长按后卡在加速态。
  surface.addEventListener('pointercancel', () => { touchStart = null; cancelHold(); });
  surface.addEventListener('pointerleave', () => { cancelHold(); });
  // 对齐上游 player_page.dart onDoubleTap：!_live && doubleTapPlayback
  // ? _togglePlay : _toggleFullscreen。默认关=双击全屏（旧行为）；
  // 内置点播播放器开启「双击画面暂停或继续」后双击改为播放/暂停，直播始终全屏。
  surface.addEventListener('dblclick', (e) => {
    e.preventDefault();
    clearTimeout(clickTimer); // 取消单击延迟，避免双击时误触发播放/暂停
    if (!ctx.live && s.doubleTapPlayback) {
      void togglePlay();
    } else {
      toggleFullscreen();
    }
  });

  // 直播识别：显式 live 模式 / HLS 地址 / 超长 duration（上游 _detectLive 用 24h 哨兵），
  // 直播无进度轴，隐藏进度条并显示「直播中」，避免拖动 seek 报错。
  // 直播模式根本没有进度条节点，所有写入用可选链保护。
  const progressRow = root.querySelector<HTMLElement>('#player-progress-row');
  const looksLive = !!ctx.live || /\.m3u8(\?|$)/i.test(ctx.url) || /\/(live|live_|iptv)\//i.test(ctx.url);
  const setLiveUI = (isLive: boolean) => {
    if (isLive) {
      if (progressRow) progressRow.style.display = 'none';
      if (timeEl) timeEl.textContent = '直播中';
      if (totalEl) totalEl.textContent = '';
    }
  };
  if (looksLive) setLiveUI(true);

  // 进度轮询 + 进度记忆 + 自动连播 + 弹幕演示
  const tick = async () => {
    try {
      const st = await mpv.getState();
      duration = st.duration || 0;
      // 首帧/元数据就绪：记录起播到首帧耗时（对齐上游 play_performance.dart）。
      if (!perfFirstFrameMs && perfCreateMs > 0 && (duration > 0 || !!st.path)) onPerfEvent();
      // 播放/暂停图标无条件以 mpv 真实状态为准（对齐上游：controller.value.isPlaying 驱动 UI）。
      // 旧代码 `if (playing) { ... }` 门控会让本地态一旦为 false 就再也不同步——
      // 视频实际在播但图标卡在「▶」，正是用户截图的现象。必须在直播 return 之前同步。
      const realPlaying = !st.paused;
      if (playing !== realPlaying) { playing = realPlaying; setPlayingIcon(); }
      if (loadPending && st.path) { loadPending = false; }
      syncLoading();
      fitPipToVideo();
      // 一起看：被动上报本地进度（不带 doSeek，不影响房主）；约每 2 秒一次。
      if (syncplayActive && Date.now() - lastSyncplayPublishAt > 2000) {
        lastSyncplayPublishAt = Date.now();
        void syncplayPublish(st.timePos || 0, st.paused, false).catch(() => {});
      }
      if (duration > 86400) setLiveUI(true); // 上游：未知时长直播接近 Duration 上限
      // 「详情」悬浮层：每秒刷新一次动态指标（时钟/进度/缓冲/网速/音量/倍速），
      // 媒体静态属性（分辨率/编码等）由 refreshMediaStats 节流到 3s。
      // 放在直播 return 之前，直播/点播都能刷新悬浮层。
      if (overlayVisible) {
        void refreshMediaStats();
        void Promise.all([
          mpv.getProperty('volume').catch(() => ''),
          mpv.getProperty('speed').catch(() => ''),
          mpv.getProperty('demuxer-cache-duration').catch(() => ''),
          mpv.getProperty('cache-speed').catch(() => ''), // bytes/s
        ]).then(([vol, spd, buf, cs]) => {
          const n = (v: string) => { const x = Number(v); return Number.isFinite(x) ? x : 0; };
          overlayVolume = n(vol) || 100;
          overlayRate = n(spd) || s.defaultRate;
          overlayBufferSec = n(buf);
          // cache-speed 是 bytes/s；上游播放器按 bit/s 平滑，展示时再换回 kb/s。
          overlayKbps = netSmoother.add(n(cs) * 8) / 1000;
          renderOverlay();
        }).catch(() => { renderOverlay(); });
      }
      // 对齐上游 drive_slow_switch.dart：8s 宽限后每 2s 采样一次，连续低速 + 缓冲则切取流路径。
      if (playing && ctx.onSlowSwitch && !slowSwitch.switched && slowSwitch.isDriveCdn && slowSwitch.isJarSpider) {
        void mpv.getProperty('cache-speed').then((v) => {
          const bps = Number(v);
          const bytesPerSec = Number.isFinite(bps) && bps > 0 ? bps : 0;
          recordDriveSample(slowSwitch, { atMs: Date.now(), stalled: bytesPerSec < 1024, bytesPerSec });
          if (shouldSwitchToChunk(slowSwitch)) {
            slowSwitch.switched = true;
            toast('网盘直链持续低速，切换本机取流路径');
            pdiag('drive slow switch: 4/3/3 样本触发，切到净化代理');
            void ctx.onSlowSwitch?.();
          }
        }).catch(() => {});
      }
      if (!progressRow || progressRow.style.display === 'none') return; // 直播不更新进度轴
      // 对齐上游 player_page.dart::_watchBuffer：Windows 网络点播续播 seek 后可能
      // 只报一次 buffering，随后连进度回调也停止；连续缓冲超时从当前进度重连一次。
      if (ctx.onBufferRetry && /^https?:\/\//i.test(ctx.url)) {
        void mpv.getProperty('cache-buffering-state').then((raw) => {
          const pct = Number(raw);
          const buffering = Number.isFinite(pct) && pct >= 0 && pct < 100;
          const verdict = bufferWatch.observe({
            nowMs: Date.now(),
            timePosSec: lastPos,
            paused: st.paused,
            buffering,
            visible: !document.hidden,
            seeking: Date.now() < seekGuardUntil,
            live: !!ctx.live || looksLive,
            ephemeral: false,
            hasError: false,
            resolving: false,
            completed: !!st.eofReached,
            isVod: true,
            httpUrl: true,
          }, {
            bufferMinSec: s.bufferMinSec,
            driveSlowActive: slowSwitch.switched,
            autoSwitching: false,
            driveSwitchDone: false,
            refreshing: false,
          });
          if (verdict.action === 'retry') {
            bufferWatch.markRetried();
            pdiag(`连续缓冲 ${verdict.timeoutSec}s 进度未变，重连 positionMs=${verdict.resumeMs}`);
            toast('缓冲时间过长，正在从当前进度重新连接');
            void ctx.onBufferRetry?.(verdict.resumeMs, false);
          } else if (verdict.action === 'fail') {
            pdiag(`重连后仍连续缓冲 ${verdict.timeoutSec}s，上报失败 positionMs=${verdict.resumeMs}`);
            void ctx.onBufferRetry?.(verdict.resumeMs, true);
          }
        }).catch(() => {});
      }
      // time-pos 明确前进才刷新停滞计时：卡在 0.x 不动时不会重置，看门狗可据此换源。
      if (st.timePos > lastPos + 0.05) {
        lastPos = st.timePos;
        lastProgressAt = Date.now();
      } else if (st.timePos > 0 && lastPos <= 0) {
        // 首帧从 0 跳到某个小值也算前进（避免 0→0.3 被 +0.05 判定漏掉时误报）。
        lastPos = st.timePos;
        lastProgressAt = Date.now();
      }
      const ratio = duration ? Math.min(1, lastPos / duration) : 0;
      // 预加载下一集首片（对齐上游 NextEpisodePreload.due 70% + canWarmChunk 严格校验）：
      // Rust 只预热本机 /chunk 首片 1024B，不跟随重定向、2s 超时，失败静默不影响当前播放。
      if (s.preloadNext && s.autoPlay && s.edgeCache && !looksLive && !nextPreloadFired
          && duration > 0 && lastPos > 0 && lastPos * 10 >= duration * 7 && ratio < 1) {
        const idx = ctx.episodes?.findIndex((ep) => ep.url === ctx.url) ?? -1;
        const nextEp = ctx.episodes?.[idx + 1];
        if (nextEp?.url) {
          nextPreloadFired = true;
          void preloadNextEpisode(ctx.url, nextEp.url).then((r) => {
            pdiag(`预热下一集首片 started=${r.started} bytes=${r.bytesFetched} failure=${r.failure || '-'}`);
          }).catch(() => { nextPreloadFired = false; });
        }
      }
      if (fill) fill.style.width = `calc(12px + (100% - 24px) * ${ratio})`;
      if (thumb) thumb.style.left = `calc(12px + (100% - 24px) * ${ratio})`;
      if (timeEl) timeEl.textContent = fmt(lastPos);
      if (totalEl) totalEl.textContent = fmt(duration);

      // 卡死检测已移到独立看门狗定时器（见 watchdogTimer）：
      // 这里只更新 lastPos/playing 缓存，不再依赖 getState 成功后才能判断卡死。

      // 跨源续播（对齐上游 cross-source episode continuation）：本机已有同标题
      // 其它源的历史进度时，按历史比例在时长就绪后近似续播；上游要求版本/片长
      // 强阳性才自动，这里缺元数据，故只在比例合理且尚未播放时生效一次。
      if (!resumeRatioApplied && ctx.resumeRatio && !looksLive && started && duration > 30 && lastPos < 3) {
        const ratio = Math.min(.95, Math.max(.05, ctx.resumeRatio));
        const target = Math.min(duration * ratio, Math.max(0, duration - 5));
        if (target > 5) {
          resumeRatioApplied = true;
          onUserSeek(`跨源续播 ${Math.round(ratio * 100)}%`);
          void mpv.setProperty('time-pos', String(target)).catch(() => {});
          toast(`已从其它源续播至 ${fmt(target)}`);
        }
      }
      // 片头跳过（对齐上游 skip_segments）：起播时若还在片头区间，跳到 intro；只做一次。
      // 放在跨源续播之后——若已按历史比例续播到片头之后，applyIntroSkip 会因 lastPos 已够而跳过。
      if (started && !looksLive) applyIntroSkip();
      // 片尾跳过（对齐上游 shouldSkipOutro）：到点自动跳下一集，只触发一次。
      if (started && !looksLive && !st.eofReached) fireOutroSkip();
      // 观看统计（对齐上游 ViewingSessionTracker）：仅在真实播放时累计有效观看秒数。
      if (realPlaying && started && !looksLive) {
        viewingActiveMs += 1000;
        viewingStartedAt ||= Date.now() - 1000;
      }
      // 进度记忆（无痕模式不写观看历史/断点，对齐上游 incognito）
      if (s.progressMemory && !s.incognito && ctx.vod && started && lastPos > 3) {
        // 对齐上游 updateHistoryProgress：写入集信息 + 请求头 + 时长/位置，供跨源精确回源。
        const epIdx = ctx.episodes?.findIndex((e) => e.url === ctx.url) ?? -1;
        const epName = epIdx >= 0 ? ctx.episodes![epIdx].name : '';
        try {
          await updateHistoryProgress({
            key: ctx.vod.id || ctx.title,
            title: ctx.vod.name || ctx.title,
            progress: ratio,
            sourceKey: (ctx.vod as Vod & { source?: string }).source ?? '',
            vodId: ctx.vod.id || '',
            flag: ctx.skipResourceKey?.split('|')[0] ?? '',
            episodeName: epName,
            episodeIndex: epIdx >= 0 ? epIdx : 0,
            url: ctx.url,
            headers: ctx.headers ? JSON.stringify(ctx.headers) : '',
            durationMs: Math.round(duration * 1000),
            positionMs: Math.round(lastPos * 1000),
            cover: ctx.vod.cover,
          });
        } catch {
          // 精确回写失败（旧档/异常）回退简单比例记录，保证断点不丢。
          await recordHistory(ctx.vod, ratio).catch(() => {});
        }
        ctx.onProgress?.(
          Math.round(lastPos * 1000),
          Math.round(duration * 1000),
          duration > 0 && lastPos >= duration - 5,
        );
      }
      // 单集观看状态（对齐上游 EpisodeWatchStateStore）：按序号推进、允许回拖、
      // 95% 视为已看；用户手工改回未看后旧窗口重放由 Rust 内核拒绝。
      if (!looksLive && started && watchStateKey && lastPos > 1
          && duration > 0 && Date.now() - lastWatchStateAt > 5000) {
        lastWatchStateAt = Date.now();
        const st = loadWatchState();
        void assistantWatchApply(
          st, watchStateKey, Math.round(lastPos * 1000), Math.round(duration * 1000),
          'play', Date.now(), !s.incognito && !ctx.incognito, st.generation, false,
        ).then(saveWatchState).catch(() => {});
      }
      // 自动连播（对齐上游 NextEpisodeCountdown：5 秒倒计时，可取消/立即播放，只触发一次；
      // 睡眠定时「播完当前视频」优先：暂停且不切下一集）
      if (s.autoPlay && duration > 0 && st.eofReached) {
        if (sleepEndedPause()) return;
        const idx = ctx.episodes?.findIndex((ep) => ep.url === ctx.url) ?? -1;
        if (ctx.onPlayNext && idx >= 0 && idx < (ctx.episodes?.length ?? 0) - 1
            && countdownUrl !== ctx.url && !countdown.active) {
          countdownUrl = ctx.url;
          countdownNextIdx = idx + 1;
          showCountdown();
          countdown.start();
        }
      }
    } catch { /* 预览态忽略 */ }
  };
  const poll = window.setInterval(() => void tick(), 1000);
  const countdownTimer = window.setInterval(() => { if (countdown.active) countdown.tick(); }, 250);

  // 独立卡死看门狗：不调用任何 IPC，只看 tick 回填的进度缓存。
  // 关键：mpv 卡死时 getState 内多条串行 IPC 命令旧版会阻塞 6 秒且持锁不释放，
  // 若把看门狗写在 tick() 里就永远执行不到——这正是日志里只能靠手动重启的原因。
  // Rust IPC 已改为读线程 + recv_timeout 真超时，不会再持锁死锁；这里再以
  // 「进度停滞时长」为判据：起播宽限 8 秒后，只要 time-pos 连续 8 秒没有前进
  // （无论停在 0 还是 0.x），就换源重取。
  let diagTick = 0;
  let autoLineTried = false;
  const watchdogTimer = window.setInterval(() => {
    if (watchdogFired) return;
    // 达到重取上限后，若自动换线可用且尚未尝试，再放行一次以触发换线；
    // 否则直接退出（对齐上游 autoSwitchLine 在换源失败后接管）。
    if (watchdogRetries >= WATCHDOG_MAX_RETRIES) {
      const canAutoLine = !looksLive && s.autoLineSwitch && !ctx.live && !autoLineTried && ctx.onAutoLineSwitch;
      if (!canAutoLine) return;
    }
    const elapsed = Date.now() - watchdogStart;
    const staleMs = Date.now() - lastProgressAt;
    // 诊断日志：每 5 秒一条，落盘到运行日志，用于下次一眼定位卡在哪个阶段。
    // 正常播放不会有这些日志（elapsed<10000 直接返回）。
    const seeking = Date.now() < seekGuardUntil;
    if (++diagTick % 5 === 0) {
      pdiag(`watchdog elapsed=${Math.round(elapsed / 1000)}s stale=${Math.round(staleMs / 1000)}s ` +
        `started=${started} createDone=${createDone} seekGuard=${seeking} lastPos=${lastPos.toFixed(2)} duration=${duration.toFixed(2)} retry=${watchdogRetries}`);
    }
    // 起播宽限期：给 create（管道连接最多 8s）+ demuxer 读索引留足时间。
    if (elapsed < 10000) return;
    // 用户主动 seek 后的缓冲宽限：seek 要重新加载分片，这段停顿是正常的，
    // 绝不能判卡死（对齐上游 _watchDriveThroughput 的 8s 宽限 + seek 免误判）。
    if (seeking) return;
    // 进度仍在推进 → 正常播放。
    if (staleMs < 12000) return;

    watchdogRetries += 1;
    // 自动换线路（对齐上游 autoSwitchLine）：本源重取已达上限仍卡住时，
    // 切到同一影片的下一条未屏蔽线路同集续播。只点播、只尝试一次。
    const autoLineOn = !looksLive && s.autoLineSwitch && !ctx.live;
    if (autoLineOn && !autoLineTried && watchdogRetries >= WATCHDOG_MAX_RETRIES && ctx.onAutoLineSwitch) {
      autoLineTried = true;
      const switched = ctx.onAutoLineSwitch(Math.max(0, lastPos));
      if (switched) {
        watchdogFired = true;
        toast('本线路播放失败，正在自动切换下一条线路…');
        pdiag('自动换线路：上层已切换到下一条线路');
        return;
      }
      pdiag('自动换线路：没有其它可用线路，回退换源重取');
    }
    pdiag(`取流停滞 ${watchdogRetries}/${WATCHDOG_MAX_RETRIES} → 换源重取 lastPos=${lastPos.toFixed(2)} duration=${duration.toFixed(2)}`);
    console.warn(`[Player] 取流停滞 ${watchdogRetries}/${WATCHDOG_MAX_RETRIES}，换源重取`, {
      lastPos, duration,
    });
    if (ctx.onReload) {
      // 换源会让上层重新渲染播放器，本实例即将销毁；置 fired 防止旧定时器再触发。
      watchdogFired = true;
      toast('取流卡住，正在换源重取…');
      // 传当前进度给上层，新播放器从此处续播（对齐上游 startMs: resume），
      // 不再从头播——这是「点个别按钮又重新播放」的直接修复。
      ctx.onReload(Math.max(0, lastPos));
    } else {
      // 无上层回调时的兜底：重建 mpv 会话再载入，重置基准允许再试。
      toast('取流卡住，正在重建播放器…');
      void mpv.destroy()
        .then(() => mpv.create())
        .then(() => mpv.loadFile(ctx.url, ctx.headers))
        .then(() => {
          watchdogStart = Date.now();
          lastProgressAt = Date.now();
        })
        .catch(() => {});
    }
  }, 1000);

  // Windows：窗口尺寸变化后把 mpv 视频子窗口重新贴合主窗口客户区，
  // 否则视频会停留在打开播放器时的旧尺寸，看起来像「分离」。
  const onResize = () => { void mpv.syncVideo().catch(() => {}); };
  window.addEventListener('resize', onResize);

  // 按键帮助面板：对齐上游 showPlayerKeyHelp（H / F1 唤出）。
  const showKeyHelp = () => {
    const rows = [
      ['空格 / Enter', '播放 / 暂停'],
      ['↑ / ↓', '音量 +5% / -5%'],
      ['音量键（硬件 / TV）', '系统音量 / 静音'],
      ['← / →', '快退 / 快进 10 秒'],
      ['F', '全屏 / 退出全屏'],
      ['M', '静音 / 恢复'],
      ['Esc', '退出全屏 / 返回'],
      ['H / F1', '按键帮助'],
      ['鼠标滚轮', '音量调节'],
      ['画面双击', !ctx.live && s.doubleTapPlayback
        ? '播放 / 暂停（设置已开启）' : '全屏 / 退出全屏'],
    ];
    const upstreamNotes = v338CopyOf('ui/widgets/player_key_help.dart');
    sheet.innerHTML = `<div class="player-sheet__head">按键帮助 <button data-sheet-close>✕</button></div>
      <div class="key-help-list">${rows.map(([k, v]) =>
        `<div class="key-help-row"><span class="key-help-key">${esc(k)}</span><span>${esc(v)}</span></div>`).join('')}</div>
      <div class="v338-upstream-keyhelp" style="margin-top:10px;padding-top:10px;border-top:1px solid rgba(255,255,255,.14)">
        ${upstreamNotes.map((n) => `<div class="key-help-note" style="padding:3px 0;font-size:12px;opacity:.86">${esc(n)}</div>`).join('')}
      </div>`;
    sheet.style.display = 'block';
    sheet.querySelector('[data-sheet-close]')?.addEventListener('click', () => (sheet.style.display = 'none'));
    showControls();
  };
  page.querySelector<HTMLElement>('#btn-key-help')?.addEventListener('click', showKeyHelp);

  // 桌面键盘快捷键：对齐上游 playerKeyActionOf（普通版语义）。
  // 空格=播放/暂停，↑/↓=音量±5%，←/→=快退/快进10s，F=全屏，M=静音，Esc=返回，H/F1=按键帮助。
  const onKeyDown = (e: KeyboardEvent) => {
    // 弹窗/面板打开时只认 Esc（关面板），其余交给面板自身。
    if (sheet.style.display === 'block') {
      if (e.key === 'Escape') { e.preventDefault(); sheet.style.display = 'none'; }
      return;
    }
    // 焦点在可编辑控件里时不抢按键。
    const tag = (e.target as HTMLElement | null)?.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA' || (e.target as HTMLElement)?.isContentEditable) return;
    // 直播模式优先处理 ↑/↓ 换台、Enter 全屏（对齐上游 live_player_page.dart）。
    const liveKeys = (page as unknown as { _liveKeys?: (e: KeyboardEvent) => boolean })._liveKeys;
    if (liveKeys?.(e)) return;
    // 可配置快捷键（对齐上游 PlayerShortcuts）：按成员作用域绑定，冲突已在保存时处理。
    const keyId = e.code === 'F1' ? CODE_TO_KEY_ID.F1 : CODE_TO_KEY_ID[e.code] ?? 0;
    const action = isShortcutBound(keyId) ? shortcutActionForKeyId(playerShortcuts, keyId) : null;
    if (action) {
      e.preventDefault();
      switch (action) {
        case 'togglePlay': void togglePlay(); break;
        case 'volumeUp': setVolume(volume + 5); break;
        case 'volumeDown': setVolume(volume - 5); break;
        case 'seekBackward': mpv.seek(-10).catch(() => {}); onUserSeek('← -10s'); showControls(); break;
        case 'seekForward': mpv.seek(10).catch(() => {}); onUserSeek('→ +10s'); showControls(); break;
        case 'toggleFullscreen': toggleFullscreen(); break;
        case 'toggleMute': toggleMute(); break;
        case 'showHelp': showKeyHelp(); break;
        case 'back': if (immersive) toggleFullscreen(); else onBack(); break;
        case 'nextEpisode': ctx.onPlayNext?.(currentEpisode + 1); break;
        case 'previousEpisode': ctx.onPlayNext?.(Math.max(0, currentEpisode - 1)); break;
      }
      return;
    }
    // 遥控器/媒体键意图（对齐上游 ui/immersive/tv_keys.dart）：
    // 物理键先归一到意图，空格在 TV 语义下不视作确定键，避免与播放/暂停混淆。
    const tvIntent = tvIntentOf(e.code, true);
    if (isMediaKey(e.code) || isVolumeKey(e.code)) {
      e.preventDefault();
      switch (tvIntent) {
        case 'playPause': void togglePlay(); break;
        case 'stop': onBack(); break;
        case 'next': ctx.onPlayNext?.(currentEpisode + 1); break;
        case 'previous': ctx.onPlayNext?.(Math.max(0, currentEpisode - 1)); break;
        case 'volumeUp': setVolume(volume + 5); break;
        case 'volumeDown': setVolume(volume - 5); break;
        case 'mute': toggleMute(); break;
      }
      return;
    }
    if (e.code === 'F1') { e.preventDefault(); showKeyHelp(); }
  };
  window.addEventListener('keydown', onKeyDown);

  // 弹幕：从用户在「设置 → 弹幕接口」配置的 URL 拉取（B 站 XML <d p> / JSON {comments} / 纯文本）。
  // 对齐上游 danmaku_xml.dart + danmaku_settings.dart：保留时间轴、字号、颜色，
  // 让 danmakuOffset（秒）、danmakuFontSize、danmakuArea、danmakuSpeed、danmakuOpacity 真正生效。
  const remoteDanmaku: DanmakuItem[] = [];
  let dmIndex = 0;
  let dmLastPollAt = 0;
  let dmHinted = false;
  try {
    // 对齐上游 danmaku_endpoints.dart：已启用接口并发拉取，未命中时扩大到清单内其余接口。
    const endpoints = readDanmakuEndpoints();
    const urls = endpoints.filter((e) => e.enabled).map((e) => e.url);
    const fallbackUrls = endpoints.filter((e) => !e.enabled).map((e) => e.url);
    const fetchOne = async (u: string) => {
      try {
        return parseDanmakuResponse(await fetchText(u));
      } catch (e) {
        pdiag(`弹幕接口拉取失败 ${u.slice(0, 80)}: ${String(e)}`);
        return [];
      }
    };
    // 不阻塞起播：弹幕接口慢/不可达时播放器照常初始化，拉到后再按时间轴滚动。
    // 对齐上游 danmaku_service.dart：优先使用已启用接口，未命中时自动扩大到其余接口。
    void (async () => {
      const first = await Promise.all(urls.map(fetchOne));
      for (const items of first) remoteDanmaku.push(...items);
      if (!remoteDanmaku.length && fallbackUrls.length) {
        pdiag(`已启用接口未命中弹幕，扩大搜索 ${fallbackUrls.length} 个接口`);
        const more = await Promise.all(fallbackUrls.map(fetchOne));
        for (const items of more) remoteDanmaku.push(...items);
      }
      if (remoteDanmaku.length && remoteDanmaku[0].timed) {
        remoteDanmaku.sort((a, b) => a.time - b.time);
        dmIndex = 0;
      }
    })().catch(() => {});
  } catch (e) {
    pdiag(`弹幕配置读取失败: ${String(e)}`);
  }
  const dmTimer = window.setInterval(() => {
    if (!dmOn || !playing) return;
    if (remoteDanmaku.length) {
      if (remoteDanmaku[0].timed) {
        // 用户 seek 回退时重置游标，避免跳回开头后不再出弹幕。
        if (dmIndex > 0 && remoteDanmaku[dmIndex - 1].time + danmakuStyle.offsetSec > lastPos + 3) {
          dmIndex = 0;
        }
        let guard = 0;
        while (dmIndex < remoteDanmaku.length && guard++ < 60
          && danmakuStyle.offsetSec + remoteDanmaku[dmIndex].time <= lastPos) {
          const item = remoteDanmaku[dmIndex++];
          danmaku.push(item.text, item);
        }
      } else if (Date.now() - dmLastPollAt >= 3000) {
        dmLastPollAt = Date.now();
        danmaku.push(remoteDanmaku[dmIndex++ % remoteDanmaku.length].text);
      }
    } else if (!dmHinted && Date.now() - dmLastPollAt >= 3000) {
      dmHinted = true;
      dmLastPollAt = Date.now();
      danmaku.push('未配置弹幕接口：请到 设置 → 弹幕接口 添加');
    }
  }, 250);

  // 初始化 mpv
  const perfStart = Date.now();
  let perfCreateMs = 0;
  let perfLoadMs = 0;
  let perfFirstFrameMs = 0;
  const finishPerf = (success: boolean) => {
    const metrics: PlaybackPerformance = {
      url: String(ctx.url || '').slice(0, 180),
      at: perfStart,
      createMs: perfCreateMs,
      loadFileMs: perfLoadMs,
      firstFrameMs: perfFirstFrameMs,
      success,
    };
    perfSamples.unshift(metrics);
    if (perfSamples.length > 30) perfSamples.length = 30;
    ctx.onPerformance?.(metrics);
    if (!success) {
      diagnosis.stage('init', 'failed', diagnosisReq, diagnosisAttempt);
      diagnosis.finishAttempt('failed', 'initFailed', diagnosisReq, diagnosisAttempt);
    }
    pdiag(`性能统计 create=${perfCreateMs}ms loadFile=${perfLoadMs}ms firstFrame=${perfFirstFrameMs}ms ok=${success}`);
  };
  let perfReported = false;
  const reportFirstFrameOnce = () => {
    if (perfReported || !perfFirstFrameMs) return;
    perfReported = true;
    finishPerf(true);
  };
  const onPerfEvent = () => {
    if (!perfFirstFrameMs && perfCreateMs > 0) {
      perfFirstFrameMs = Date.now() - perfStart;
      diagnosis.markFirstFrame(diagnosisReq, diagnosisAttempt);
      diagnosis.stage('init', 'completed', diagnosisReq, diagnosisAttempt);
      diagnosis.markPlaying(diagnosisReq, diagnosisAttempt);
      reportFirstFrameOnce();
    }
  };
  try {
    pdiag(`create 开始 url=${String(ctx.url).slice(0, 90)}`);
    // create 超时保护：create 卡在 mpv.exe 下载/命名管道连接时不会发 IPC 命令，
    // 因此既无 IPC 超时日志、started 也永远 false → 看门狗被挡回 → 黑屏只能强杀。
    // 20 秒（全内置版 mpv 随包，正常 create < 2s）仍未返回即判定卡住，直接换源重建。
    const createOk = await Promise.race([
      mpv.create().then(() => true).catch((e) => {
        pdiag(`create 抛错 ${String(e)}`);
        return false;
      }),
      new Promise<boolean>((resolve) => {
        window.setTimeout(() => { pdiag('create 超时 20s'); resolve(false); }, 20000);
      }),
    ]);
    perfCreateMs = Date.now() - perfStart;
    createDone = createOk;
    pdiag(`create 结束 ok=${createOk}`);
    if (!createOk) {
      if (ctx.onReload) {
        toast('播放器启动超时，正在重建…');
        watchdogFired = true;
        void mpv.destroy().catch(() => {});
        ctx.onReload(Math.max(0, lastPos));
      } else {
        pdiag('create 失败且无 onReload，展示降级');
        throw new Error('播放器初始化超时（mpv 无响应）');
      }
      return;
    }
    // 立即把 mpv 视频窗口压到 WebView2 之下并铺满主窗口，避免弹出独立窗口。
    await mpv.syncVideo().catch(() => {});
    pdiag('syncVideo#1 完成');
    surface.dataset.mpvReady = 'true';
    page.dataset.ready = 'true';
    // 播放器就绪后立即移除「正在初始化」占位层：mpv 的 SurfaceView 在 WebView 下层，
    // 占位层若不隐藏会一直盖住画面，表现为「正在初始化播放器…」卡住。
    const readyPlaceholder = surface.querySelector<HTMLElement>('.player-surface__placeholder');
    if (readyPlaceholder) readyPlaceholder.style.display = 'none';
    // mpv 的 SurfaceView 垫在 WebView 之下：body/.app/.page-host 三层必须全透明，
    // 否则任意一层的不透明背景都会把视频整块盖住（只看到控制条、没有画面）。
    // 直接写 inline style，不依赖 CSS :has()（旧版 Android WebView 不支持）。
    document.body.style.background = 'transparent';
    const appEl = document.querySelector<HTMLElement>('.app');
    const hostEl = document.querySelector<HTMLElement>('#page-host');
    if (appEl) appEl.style.background = 'transparent';
    if (hostEl) hostEl.style.background = 'transparent';
    const loadable = !!ctx.url && /^(https?:|file:)/i.test(ctx.url);
    if (loadable) {
      // 关键：看门狗必须在 loadFile 之前武装。旧代码等 loadFile 成功才置
      // started/watchdogStart；chunk 流卡住时 loadFile 的 IPC 会超时被 catch
      // 吞掉，started 永远 false → 看门狗不触发 → 只能手动重启（日志里
      // resolve_play 成功后就再无任何记录，正是这个现象）。
      started = true;
      watchdogStart = Date.now();
      lastProgressAt = watchdogStart;
      const resumeAt = Math.max(0, ctx.resumeAt ?? 0);
      pdiag(`loadFile 开始 resumeAt=${resumeAt.toFixed(2)}s`);
      const loadStart = Date.now();
      await mpv.loadFile(ctx.url, ctx.headers, resumeAt).then(() => {
        perfLoadMs = Date.now() - loadStart;
        pdiag('loadFile 返回成功');
        loadPending = false;
        syncLoading();
      }).catch((e) => {
        perfLoadMs = Date.now() - loadStart;
        pdiag(`loadFile 抛错 ${String(e)}`);
        console.warn('[Player] loadFile 失败，交给看门狗换源重取', e);
      });
      // 视频输出创建后 window-id 才可用，这里再同步一次窗口层级与尺寸。
      await mpv.syncVideo().catch(() => {});
      pdiag('syncVideo#2 完成');
      // 首次探测 mpv 实际状态：duration/paused/time-pos 一锤定音区分
      // 「loadFile 没生效」与「生效但流无数据」，落盘供下次日志定位。
      void mpv.getState().then((st) => {
        pdiag(`首帧状态 duration=${st.duration?.toFixed?.(2) ?? st.duration} timePos=${st.timePos?.toFixed?.(2) ?? st.timePos} paused=${st.paused}`);
      }).catch(() => {});
    } else {
      pdiag(`url 不可加载，跳过 loadFile url=${String(ctx.url).slice(0, 90)}`);
    }
    // 默认即 mpv 原生比例，无需主动设置 video-aspect-override；
    // 该属性在部分 libmpv 构建上对 "no" 会报 ErrorPropertyFormat 并触发 VideoReconfig。
    // 仅在用户从设置面板明确选择非默认比例时才调用（见 openPlaybackSettings）。
    await mpv.setRate(rate).catch(() => {});
    setVolume(initialVolume, false); // 同步音量条填充与图标，不弹 HUD，并恢复上次音量
    await mpv.setVolume(initialVolume).catch(() => {});

    // 音量标准化（对齐上游 audio_loudness_processor.dart）：目标 -16 LUFS /
    // -1.5 dBTP / LRA 11，loudnorm 自带真峰值限幅，不叠加 alimiter。
    // 滤镜失败不影响播放，静默忽略（不伪装成功）。
    void mpv.setProperty('af', loudnessFilterForMpv(!!s.loudnessNormalize)).catch(() => {});

    // 内嵌字幕优先（对齐上游 embedded_subtitle.select）：加载后若存在内嵌
    // 字幕轨（非外挂）则选中第一条；关闭时交由 mpv 默认策略（外挂优先）。
    if (s.embeddedSubtitle) {
      void mpv.tracks().then((list) => {
        const embedded = list.find((t) => t.kind === 'sub' && !t.external);
        if (embedded) void mpv.selectTrack('sid', embedded.id).catch(() => {});
      }).catch(() => {});
    }

    // 连播预取下一集连接（对齐上游 prefetch_controls）：开启后预热下一集连接首字节，
    // 减少切集首帧等待；只建立连接、不缓存整段、不落盘，失败静默不影响当前播放。
    const pfSettings = s.downloadSettings
      ? parsePrefetchSettings(s.downloadSettings.prefetch)
      : migratedDownloadSettings(!!s.prefetchNext).prefetch;
    void networkKind().then((kind) => {
      const pfVerdict = prefetchBudget({ settings: pfSettings, networkKind: kind, sessionBytes: 0 });
      if (!pfVerdict.allowed || episodes.length <= 1) return;
      const nextEp = episodes[(currentEpisode + 1) % episodes.length];
      if (!nextEp?.url) return;
      void prefetchUrl(nextEp.url, ctx.headers).then((ok) => {
        pdiag(`预取下一集连接 ${ok ? '成功' : '失败'} idx=${currentEpisode + 1} (${kind})`);
      }).catch(() => {});
    }).catch(() => {});

    setPlayingIcon();
    showControls();
    void tick();
  } catch (e) {
    // 展示真实错误，避免用“预览环境”掩盖原生播放器故障。
    // 直播专属：失败只允许在应用内重试 / 换线路，绝不提供「使用系统播放器打开」。
    // 蜘蛛直播站点（ctx.liveSite）没有 LivePlayerInfo，但同样只允许应用内重试。
    const detail = e instanceof Error ? e.message : String(e);
    const placeholder = surface.querySelector<HTMLElement>('.player-surface__placeholder')!;
    const liveInfo = ctx.live;
    const liveSiteOnly = !ctx.live && !!ctx.liveSite;
    const nextLine = liveInfo && liveInfo.lines.length > 1
      ? liveInfo.lines[(liveInfo.lineIndex + 1) % liveInfo.lines.length]
      : null;
    const fallbackActions = liveInfo
      ? `${liveInfo.onRefresh ? '<button class="btn-primary" id="btn-fallback-live-retry" style="pointer-events:auto">重试内置播放</button>' : ''}
         ${nextLine ? '<button class="btn-ghost" id="btn-fallback-next-line" style="pointer-events:auto">切换下一条线路</button>' : ''}
         <div style="font-size:12px;opacity:.6">直播只在应用内播放，不会打开第三方播放器</div>`
      : (liveSiteOnly
        ? `<button class="btn-primary" id="btn-fallback-live-site-retry" style="pointer-events:auto">重试内置播放</button>
           <div style="font-size:12px;opacity:.6">直播只在应用内播放，不会打开第三方播放器</div>`
        : (ctx.url
          ? '<button class="btn-primary" id="btn-fallback-external" style="pointer-events:auto">使用系统播放器打开</button>'
          : '<div style="font-size:12px;opacity:.6">暂无可用播放地址</div>'));
    placeholder.innerHTML = `
      <div style="display:flex;flex-direction:column;align-items:center;gap:14px;padding:24px;max-width:420px;text-align:center">
        <div style="font-size:15px;font-weight:700">${liveInfo || liveSiteOnly ? '直播线路无法在应用内打开' : '播放器初始化失败'}</div>
        <div style="font-size:12px;opacity:.72;line-height:1.6;word-break:break-all">${esc(detail || '未知错误')}</div>
        ${fallbackActions}
      </div>`;
    placeholder.style.pointerEvents = 'auto';
    root.querySelector('#btn-fallback-live-retry')?.addEventListener('click', (ev) => {
      ev.stopPropagation();
      liveInfo?.onRefresh?.();
    });
    root.querySelector('#btn-fallback-live-site-retry')?.addEventListener('click', (ev) => {
      ev.stopPropagation();
      ctx.onReload?.(lastPos);
    });
    root.querySelector('#btn-fallback-next-line')?.addEventListener('click', (ev) => {
      ev.stopPropagation();
      if (nextLine) liveInfo?.onSwitchLine?.(nextLine);
    });
    root.querySelector('#btn-fallback-external')?.addEventListener('click', (ev) => {
      ev.stopPropagation();
      void openExternal(ctx.url);
    });
  }

  // 清理函数挂到 page，供 goBack 调用
  (page as unknown as { _cleanup?: () => void })._cleanup = () => {
    clearInterval(poll);
    clearInterval(countdownTimer);
    countdown.dispose();
    clearInterval(watchdogTimer);
    clearInterval(dmTimer);
    clearTimeout(clickTimer);
    clearTimeout(skipTapTimer);
    if (previewCancel) previewCancel.cancel();
    previewSource?.dispose();
    cancelHold(); // 离开页面时恢复倍速并清掉长按定时器
    // 上报本次有效观看时长（对齐上游 ViewingEvent，用于年度报告）。
    if (viewingActiveMs > 0) ctx.onViewingEvent?.(viewingActiveMs);
    window.removeEventListener('resize', onResize);
    window.removeEventListener('keydown', onKeyDown);
    window.clearTimeout(persistVolumeTimer);
    if (!perfReported && perfCreateMs > 0) {
      perfReported = true;
      finishPerf(false);
    }
    diagnosis.finishRequest('cancelled', diagnosisReq);
    pushDiagnosisReport(diagnosis.export());
    if (localPath) void playbackInUseRemove(localPath).catch(() => {});
    previewCache.clear();
    sleepState = { ...SLEEP_TIMER_OFF };
    syncSleepUi();
    sleepHeld = false;
    void sleepInhibitorReleaseAll().catch(() => {});
    danmaku.stop();
    // 对齐上游 dispose：置顶/小窗只在本次播放会话内有效，离开播放器一律复位，
    // 否则回到首页/详情后窗口仍置顶、尺寸仍是 480×300 小窗（上游 5002-5004）。
    void windowSetAlwaysOnTop(false).catch(() => {});
    if (pipActive) void windowTogglePip().catch(() => {});
    if (ctx.incognito) void subtitleOffsetEphemeral({ action: 'cleanup' }).catch(() => {});
    mpv.destroy().catch(() => {});
  };
}
