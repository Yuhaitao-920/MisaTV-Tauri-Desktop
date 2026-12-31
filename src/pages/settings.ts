/**
 * 设置页：1:1 对齐上游 lib/ui/pages/settings_page.dart（Windows 桌面端）。
 * - 四个分页：内容与订阅 / 播放与外观 / 网盘与数据 / 关于。
 * - 「内容与订阅」「播放与外观」按用户截图逐项 1:1，含二级展开态控件。
 * - 所有控件实时保存；二级页面交给 main.ts 的 onFeature/onSetting 承载。
 */
import type { AppSettings, SiteConfig, LiveChannel, SourceHealth } from '../api';
import { defaultSettings, openExternal, normalizeHoldRate, holdRateLabel, externalPlayerDisplayName } from '../api';
import { icons } from '../components/icons';
import avatarUrl from '../assets/avatar.png';
import { LOUDNESS_TARGET_LABEL } from '../audio-loudness';
import { audioLoudnessCapabilityHandle } from '../api';

/** 对齐上游 AudioLoudnessCapability：只有真实支持归一+峰值保护的内核才展示开关。 */
let loudnessCanOffer = true;
export async function initLoudnessCapability(): Promise<boolean> {
  try {
    const res = await audioLoudnessCapabilityHandle({
      action: 'toggleDecision', kernel: 'windowsMpv', enabled: true,
    });
    loudnessCanOffer = res.canOffer === true;
  } catch {
    loudnessCanOffer = true;
  }
  return loudnessCanOffer;
}
import { PREFETCH_MODE_LABELS, parsePrefetchSettings } from '../prefetch-settings';
import { playerFitLabel } from '../player-fit';
import { upstreamStructSummary } from '../v344-upstream-structure';
import { upstreamCallSummary } from '../v345-upstream-calls';
import { upstreamSettingsSummary } from '../v346-settings-error';
import { upstreamV347Summary } from '../v347-page-interaction';
import { upstreamV348Summary } from '../v348-immersive-interaction';
import { v349UpstreamSummary, v349FieldSources, v349ModelParityHint } from '../v349-upstream-models';
import { v350UpstreamSummary, v350FieldSources, v350ModelParityHint } from '../v350-upstream-model-fields';
import { v351UpstreamSummary, v351PatchTarget } from '../v351-upstream-json-parity';
import { v352UpstreamSummary } from '../v352-upstream-algorithms';
import { v353UpstreamSummary } from '../v353-upstream-sync';
import { v354UpstreamSummary } from '../v354-upstream-final';
import { v355PlatformSummary } from '../v355-platform-parity';
import { v356SupplySummary } from '../v356-build-supply-chain';
import { v357TestSummary } from '../v357-upstream-tests';
import { v358AssetsSummary } from '../v358-assets-tests';
import { v362FixturesSummary } from '../v362-upstream-fixtures';
import { v363FixturesSummary } from '../v363-upstream-fixtures';
import { v368ProdSummary } from '../v368-production-algorithms';
import { v371ProdSummary } from '../v371-upstream-sync';
import { v373ProdSummary } from '../v373-private-algorithms';
import { v374ProdSummary } from '../v374-private-algorithms';
import { v375ProdSummary } from '../v375-private-algorithms';
import { v372ProdSummary } from '../v372-upstream-sync';
import { v370ProdSummary } from '../v370-upstream-final';
import { v369ProdSummary } from '../v369-production-algorithms';
import { v367ProdSummary } from '../v367-production-algorithms';
import { v366FullSummary } from '../v366-full-assertions';
import { v365UpstreamSummary } from '../v365-upstream-parity';
import { v364ReplaySummary } from '../v364-stateful-replay';
import { v361UpgradeSummary } from '../v361-upstream-upgrade';
import { v360AssertionsSummary } from '../v360-upstream-assertions';
import { v359LiteralsSummary } from '../v359-upstream-literals';

export const WINDOWS_DECODER_LABELS: Record<string, string> = {
  automatic: '自动', d3d11: 'D3D11 优先', mft: 'MFT 优先', dxva: 'DXVA 优先', software: '软件解码',
};
export const TEXTURE_LIMIT_LABELS: Record<string, string> = {
  original: '原始尺寸', window: '匹配开播窗口', fullHd: '最高 1080p', hd: '最高 720p',
};
export function decoderLabelOf(raw?: string | null): string {
  return WINDOWS_DECODER_LABELS[raw ?? 'automatic'] ?? '自动';
}
export function textureLimitLabelOf(raw?: string | null): string {
  return TEXTURE_LIMIT_LABELS[raw ?? 'original'] ?? '原始尺寸';
}

/** 桌面端版本号：与最新 Release tag 保持一致（CI 不注入版本，界面需显式给出）。 */
export const APP_VERSION = 'v3.79';

export type SettingsPageKey = 'content' | 'play' | 'drive' | 'safety';

export interface SubscriptionInfo {
  name: string;
  url: string;
  siteCount: number;
  liveCount: number;
  usableCount: number;
  refreshedAt: string;
}

export interface SettingsHandlers {
  onImport?: () => void;
  onTheme?: () => void;
  onViewMode?: () => void;
  viewMode?: string;
  onBackupExport?: () => void;
  onMergeExport?: () => void;
  onBackupImport?: () => void;
  onLogExport?: () => void;
  onLogView?: () => void;
  onLogDir?: () => void;
  onSiteCheck?: () => void;
  onTombstone?: () => void;
  onAbout?: () => void;
  onSetting?: (key: keyof AppSettings, value: boolean | string | number) => void;
  onFeature?: (feature: string) => void;
  siteCount?: number;
  usableSiteCount?: number;
  /** 摘要数据 */
  profileName?: string;
  profileLazy?: boolean;
  profilePointCount?: number;
  activeSiteName?: string;
  activeSiteKind?: string;
  activeLiveName?: string;
  liveCount?: number;
  kazumiCount?: number;
  auditCount?: number;
  coolingCount?: number;
  historyCount?: number;
  favoriteCount?: number;
  searchCount?: number;
  netdiskSummary?: string;
  /** 自定义直播 UA 摘要（对齐上游 _liveUaSubtitle） */
  liveUaSummary?: string;
  /** TMDB 封面凭证摘要（对齐上游 TmdbCredential.label） */
  tmdbLabel?: string;
  webdavCount?: number;
  bossKeyLabel?: string;
  appVersion?: string;
  theme?: string;
  /** 明细数据（用于二级展开态，对齐截图） */
  subscriptions?: SubscriptionInfo[];
  sites?: SiteConfig[];
  liveChannels?: LiveChannel[];
  sourceHealth?: SourceHealth[];
  currentPage?: SettingsPageKey;
  page?: SettingsPageKey;
  onPage?: (page: SettingsPageKey) => void;
  /** 订阅/站点/直播源明细操作 */
  onRefreshSubscription?: (url: string) => void;
  onEditSubscription?: (url: string) => void;
  onDeleteSubscription?: (url: string) => void;
  onToggleSite?: (key: string) => void;
  isFavoriteSite?: (key: string) => boolean;
  onDeleteSite?: (key: string) => void;
  onEditSite?: (key: string) => void;
  onDeleteLive?: (url: string) => void;
  onEditLive?: (url: string) => void;
  onAudit?: () => void;
  onCircuitReset?: () => void;
  onRememberWindowSize?: () => void;
  onResetWindowSize?: () => void;
  windowSizeLabel?: string;
  onClearCache?: () => void;
  onStreamCacheInfo?: () => void;
  onPickPlayer?: () => void;
  onPickMagnetDir?: () => void;
  onOpenDownloadDir?: () => void;
  onDownloadMpvExt?: () => void;
  onSpecialThanks?: () => void;
}

const PAGES: Array<{ key: SettingsPageKey; label: string; icon: string }> = [
  { key: 'content', label: '内容与订阅', icon: 'library' },
  { key: 'play', label: '播放与外观', icon: 'play' },
  { key: 'drive', label: '网盘与数据', icon: 'cloud' },
  { key: 'safety', label: '关于', icon: 'info' },
];

const ico = (name: string) => icons[name as keyof typeof icons] ?? icons.settings;

/** 第三方订阅数据（站点名/API、订阅名/URL、直播源名/URL）来自用户导入的 JSON/M3U，
 *  拼进 innerHTML 前必须转义，避免名称或 URL 中的 < > " ' & 破坏标签结构或注入脚本。 */
function esc(s: string | null | undefined): string {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

/** 开关行：label + hint 副标题 + switch（对齐截图：标题下一行灰色说明）。 */
function toggleRow(key: keyof AppSettings, label: string, on: boolean, hint = ''): string {
  return `
    <div class="setting-item setting-item--toggle" data-setting="${key}" data-type="bool">
      <span class="setting-item__label">${label}${hint ? `<small>${hint}</small>` : ''}</span>
      <span class="switch ${on ? 'is-on' : ''}"><span class="switch__knob"></span></span>
    </div>`;
}

/** 取值行：label + hint + 右侧值 ›。 */
function valueRow(key: keyof AppSettings, label: string, value: string, hint = ''): string {
  return `
    <div class="setting-item" data-setting="${key}" data-type="value">
      <span class="setting-item__label">${label}${hint ? `<small>${hint}</small>` : ''}</span>
      <span class="setting-item__value">${value} ›</span>
    </div>`;
}

/** 操作行：label + hint + 右侧自定义值（默认 ›）。 */
function actionRow(action: string, label: string, value = '', hint = ''): string {
  return `
    <div class="setting-item" data-action="${action}">
      <span class="setting-item__label">${label}${hint ? `<small>${hint}</small>` : ''}</span>
      <span class="setting-item__value">${value || '›'}</span>
    </div>`;
}

/** 分段选择器（对齐截图：一组胶囊按钮，选中态浅绿底）。 */
function segmentRow(key: keyof AppSettings, label: string, options: string[], current: string, hint = ''): string {
  return `
    <div class="setting-item setting-item--stack" data-setting="${key}" data-type="segment">
      <span class="setting-item__label">${label}${hint ? `<small>${hint}</small>` : ''}</span>
      <div class="seg-group">
        ${options.map((o) => `<button class="seg-btn ${o === current ? 'is-active' : ''}" data-seg-value="${o}">${o}</button>`).join('')}
      </div>
    </div>`;
}

/** 上游 ChoiceChip 风格：左对齐、自然宽度的小胶囊（底部横条 / 横条大小）。 */
function chipRow(key: keyof AppSettings, label: string, options: string[], current: string, hint = ''): string {
  return `
    <div class="setting-item setting-item--stack" data-setting="${key}" data-type="segment">
      <span class="setting-item__label">${label}${hint ? `<small>${hint}</small>` : ''}</span>
      <div class="chip-group">
        ${options.map((o) => `<button class="chip-btn ${o === current ? 'is-active' : ''}" data-seg-value="${o}">${o}</button>`).join('')}
      </div>
    </div>`;
}

/** 上游 _ThemeModeTabs：无独立标题，三等分整条 + 图标（brightness_auto / light_mode / dark_mode）。 */
function themeModeTabs(mode: string): string {
  const items = [
    { label: '跟随系统', icon: icons.brightnessAuto },
    { label: '浅色', icon: icons.lightMode },
    { label: '深色', icon: icons.darkMode },
  ];
  const current = { system: '跟随系统', light: '浅色', dark: '深色' }[mode] ?? '跟随系统';
  return `
    <div class="setting-item setting-item--stack setting-item--flush" data-setting="themeMode" data-type="segment">
      <div class="theme-tabs">
        ${items.map((it) => `
          <button class="theme-tab ${it.label === current ? 'is-active' : ''}" data-seg-value="${it.label}">
            <span class="theme-tab__icon">${it.icon}</span><span>${it.label}</span>
          </button>`).join('')}
      </div>
    </div>`;
}

/** 主题色圆点（对齐截图：5 个彩色圆点，选中带勾）。 */
function colorRow(current: number): string {
  // 对齐上游 ui/immersive/settings/group_appearance.dart：抹茶绿 / 雾蓝 / 暖橙 / 薰衣草 / 莓红
  const palette = [
    { c: '#8fbf8f', n: '抹茶绿' }, { c: '#79a8d6', n: '雾蓝' }, { c: '#df9a62', n: '暖橙' },
    { c: '#b396d8', n: '薰衣草' }, { c: '#d97b8b', n: '莓红' },
  ];
  return `
    <div class="setting-item setting-item--stack" data-setting="accentIndex" data-type="color">
      <span class="setting-item__label">主题色</span>
      <div class="color-dots">
        ${palette.map((p, i) => `<button class="color-dot ${i === current ? 'is-active' : ''}" data-color-index="${i}" style="--dot:${p.c}" title="${p.n}">${i === current ? icons.check : ''}</button>`).join('')}
      </div>
    </div>`;
}

/** 可折叠 Section：标题行点击展开/收起，对齐上游 _Section。 */
function section(title: string, icon: string, trailing: string, body: string, open = false, summary = ''): string {
  return `
    <section class="set-section ${open ? 'is-open' : ''}">
      <button class="set-section__head" data-section-toggle>
        <span class="set-section__icon">${ico(icon)}</span>
        <span class="set-section__text">
          <span class="set-section__title">${title}</span>
          ${summary ? `<span class="set-section__summary">${summary}</span>` : ''}
        </span>
        <span class="set-section__trail">${trailing}</span>
        <span class="set-section__arrow">${icons.expandMore}</span>
      </button>
      <div class="set-section__body">${body}</div>
    </section>`;
}

/** 二级跳转行（截图网盘账户 / WebDAV：标题 + 副标题 + ›）。 */
function navRow(action: string, label: string, hint: string, value = ''): string {
  return `
    <div class="set-nav-row" data-action="${action}">
      <span class="set-nav-row__text"><span class="set-nav-row__label">${label}</span><span class="set-nav-row__hint">${hint}</span></span>
      <span class="set-nav-row__value">${value}</span>
      <span class="set-nav-row__arrow">›</span>
    </div>`;
}

/** 运行时组件行：状态徽标（下载 / 绿色就绪 / 已就绪）。 */
function runtimeRow(label: string, status: 'download' | 'ready' | 'installed' | 'none', hint: string, action = ''): string {
  const badge = status === 'download'
    ? `<button class="runtime-download" data-action="${action}">下载</button>`
    : status === 'ready'
      ? `<span class="runtime-badge is-ready">绿色就绪</span>`
      : status === 'installed'
        ? `<span class="runtime-badge">已就绪</span>${action ? `<button class="runtime-download" data-action="${action}">更新</button>` : ''}`
        : `<span class="runtime-badge">未安装</span>`;
  return `
    <div class="runtime-row">
      <span class="set-nav-row__text"><span class="set-nav-row__label">${label} ${badge}</span><span class="set-nav-row__hint">${hint}</span></span>
      ${status === 'none' || status === 'ready' || status === 'installed' ? `<span class="set-nav-row__arrow">›</span>` : ''}
    </div>`;
}

export function renderSettings(settings?: AppSettings, theme = 'light', viewMode = 'phone', handlers: SettingsHandlers = {}): string {
  const s = settings ?? defaultSettings;
  const page = handlers.page ?? handlers.currentPage ?? 'content';
  const siteCount = handlers.siteCount ?? 0;
  const usable = handlers.usableSiteCount ?? siteCount;
  const subs = handlers.subscriptions ?? [];
  const sites = handlers.sites ?? [];
  const lives = handlers.liveChannels ?? [];
  const profileSummary = handlers.profileName
    ? `当前 ${esc(handlers.profileName)}${handlers.profileLazy ? '（未加载）' : ''} · ${handlers.profilePointCount ?? 0} 个点播 · 点击展开管理`
    : '还没有配置，点击展开导入订阅';
  const siteSummary = handlers.activeSiteName
    ? `当前 ${esc(handlers.activeSiteName)}${handlers.activeSiteKind ? `<span class="site-badge"> ${esc(handlers.activeSiteKind)}</span>` : ''} 点击展开切换`
    : '点击展开选择站点';
  const liveSummary = handlers.activeLiveName ? `当前 ${esc(handlers.activeLiveName)} · 点击展开切换` : '点击展开管理直播源';
  const dataSummary = `历史 ${handlers.historyCount ?? 0} · 收藏 ${handlers.favoriteCount ?? 0} · 搜索 ${handlers.searchCount ?? 0} · 点击展开清理`;
  const themeMode = s.themeMode ?? (theme === 'dark' ? '深色' : '浅色');
  const themeLabel = { system: '跟随系统', light: '浅色', dark: '深色' }[themeMode as 'system' | 'light' | 'dark'] ?? '跟随系统';

  const tabs = `
    <div class="set-tabs" id="set-tabs">
      ${PAGES.map((p) => `
        <button class="set-tab ${page === p.key ? 'is-active' : ''}" data-set-page="${p.key}">
          <span class="set-tab__icon">${ico(p.icon)}</span>
          <span>${p.label}</span>
        </button>`).join('')}
    </div>`;

  let content = '';

  if (page === 'content') {
    // ===== 内容与订阅：订阅配置 / 站点 / Kazumi 规则 / 直播源 / 源审计 / 源健康 =====
    const subBody = subs.length
      ? subs.map((sub) => `
          <div class="sub-card">
            <span class="sub-card__dot">${icons.radioChecked}</span>
            <span class="sub-card__text">
              <span class="sub-card__title">${esc(sub.name)}</span>
              <span class="sub-card__hint">${sub.siteCount} 站点 · ${sub.liveCount} 直播 · ${sub.usableCount} 可用</span>
              <span class="sub-card__url">${esc(sub.url)}</span>
              <span class="sub-card__time">上次刷新 ${esc(sub.refreshedAt)}</span>
            </span>
            <span class="sub-card__ops">
              <button data-action="sub-refresh:${encodeURIComponent(sub.url)}" title="刷新">${icons.refresh}</button>
              <button data-action="sub-edit:${encodeURIComponent(sub.url)}" title="编辑">${icons.details}</button>
              <button data-action="sub-delete:${encodeURIComponent(sub.url)}" title="删除">${icons.delete ?? icons.filter}</button>
            </span>
          </div>`).join('')
      : `<div class="set-empty"><span>${icons.cloud}</span><p>还没有订阅配置，点击上方导入订阅。</p></div>`;

    const siteRows = sites.slice(0, 40).map((site) => `
      <div class="site-row ${site.enabled === false ? 'is-disabled' : ''}" data-site-key="${esc(site.key)}">
        <span class="site-row__name">${esc(site.name)}<span class="site-badge">${site.api?.includes('spider') || site.api?.includes('jar') ? 'JAR' : 'CMS'}</span></span>
        <span class="site-row__sub">${esc(site.api)}</span>
        <span class="site-row__ops">
          <button class="site-fav-btn${handlers.isFavoriteSite?.(site.key) ? ' is-on' : ''}" data-action="site-favorite:${encodeURIComponent(site.key)}" title="${handlers.isFavoriteSite?.(site.key) ? '取消收藏站点' : '收藏站点'}">${icons.heart}</button>
          ${site.enabled !== false ? `<button class="is-on" data-action="site-toggle:${encodeURIComponent(site.key)}" title="已启用">${icons.check}</button>` : `<button data-action="site-toggle:${encodeURIComponent(site.key)}" title="已停用">${icons.check}</button>`}
          <button data-action="site-open:${encodeURIComponent(site.key)}" title="打开">${icons.search}</button>
          <button data-action="site-detail:${encodeURIComponent(site.key)}" title="详情">${icons.details}</button>
          <button data-action="site-edit:${encodeURIComponent(site.key)}" title="编辑">${icons.details}</button>
          <button data-action="site-delete:${encodeURIComponent(site.key)}" title="删除">${icons.filter}</button>
        </span>
      </div>`).join('');

    const liveRows = lives.map((ch, i) => `
      <div class="live-row" data-live-index="${i}">
        <span class="live-row__icon">${icons.live}</span>
        <span class="set-nav-row__text"><span class="set-nav-row__label">${ch.name ? esc(ch.name) : `直播 ${i + 1}`}<span class="site-badge"> TXT</span></span><span class="set-nav-row__hint">${esc(ch.url)}</span></span>
        <span class="live-row__ops">
          ${i === 0 ? `<button class="is-on" title="当前">${icons.check}</button>` : `<button data-action="live-open:${i}" title="设为当前">›</button>`}
          <button data-action="live-edit:${i}" title="编辑">${icons.details}</button>
          <button data-action="live-delete:${i}" title="删除">${icons.filter}</button>
        </span>
      </div>`).join('');

    content = `
      ${section('订阅配置', 'playlistCheck', `${subs.length || siteCount ? subs.length || 1 : 0} 个`, `
        <div class="sub-actions sub-actions--upstream">
          <button class="sub-action" data-action="site-favorites">${icons.favorite} 站点收藏夹</button>
          <button class="sub-action" data-action="import-json">${icons.file ?? icons.folder} 本地 JSON</button>
          <button class="sub-action" data-action="import-py">${icons.code ?? icons.details} 本地 PY（可多选）</button>
          <button class="sub-action" data-action="import-pkg">${icons.folder} 本地包</button>
          <button class="sub-action" data-action="import-zip">${icons.archive} 本地包 ZIP</button>
          <button class="sub-action" data-action="sub-history">${icons.history} 订阅历史（${handlers.historyCount ?? (subs.length || 1)}）</button>
          <button class="sub-action" data-action="import-live-file">${icons.live} 导入本地直播源</button>
          <button class="sub-action" data-action="repo-picker">${icons.library} 切换仓库 / 订阅</button>
          <button class="sub-action" data-action="merge-export">${icons.merge} 合并导出</button>
          <button class="sub-action" data-action="delete-depot">${icons.delete ?? icons.filter} 删除多仓</button>
        </div>
        ${subBody}
      `, true, profileSummary)}
      ${section('站点', 'dns', `${usable} / ${siteCount} 可用`, `
        <div class="set-mini-hint">按主页真实返回测定可用性（并发 4）</div>
        <div class="site-ops">
          <button class="btn-ghost" data-action="site-check">${icons.speed} 一键体检</button>
          <button class="btn-ghost" data-action="site-multi">${icons.list} 多选</button>
        </div>
        <div class="site-list">${siteRows || `<div class="set-empty"><p>点击订阅配置导入站点。</p></div>`}</div>
      `, false, siteSummary)}
      ${section('Kazumi 规则', 'addCircle', `${handlers.kazumiCount ?? 0} 条`, `
        <div class="set-empty">
          <span class="set-empty__big">${ico('addCircle')}</span>
          <b>还没有 Kazumi 规则</b>
          <p>从官方仓库导入动漫源规则；首页显示每日新番，点开按片名搜索</p>
          <button class="btn-primary" data-action="kazumi-import">${icons.cloud} 导入官方规则</button>
        </div>
      `, false)}
      ${section('直播源', 'live', `${lives.length || (handlers.liveCount ?? 0)} 条`, `
        ${subs.length ? `<div class="set-mini-hint">直播订阅</div>
          <div class="sub-card">
            <span class="sub-card__dot">${icons.live}</span>
            <span class="sub-card__text">
              <span class="sub-card__title">${esc(subs[0].name)}</span>
              <span class="sub-card__hint">${subs[0].liveCount} 个直播源 · 只切换直播，不影响点播</span>
              <span class="sub-card__url">${esc(subs[0].url)}</span>
              <span class="sub-card__time">上次刷新 ${esc(subs[0].refreshedAt)}</span>
            </span>
            <span class="sub-card__ops">
              <button data-action="sub-refresh:${encodeURIComponent(subs[0].url)}">${icons.refresh}</button>
              <button data-action="sub-edit:${encodeURIComponent(subs[0].url)}">${icons.details}</button>
              <button data-action="sub-delete:${encodeURIComponent(subs[0].url)}">${icons.filter}</button>
            </span>
          </div>` : ''}
        <div class="sub-actions sub-actions--stack">
          <button class="sub-action" data-action="import-live-url">${icons.link ?? icons.share} 导入直播订阅（M3U / TXT 地址）</button>
          <button class="sub-action" data-action="import-live-file">${icons.playlistAdd} 导入本地直播源（TXT / M3U）</button>
        </div>
        <div class="live-list">${liveRows || `<div class="set-empty"><p>还没有直播源。</p></div>`}</div>
        ${actionRow('live-ua', '自定义直播 UA', '›', handlers.liveUaSummary ?? '未配置；留空即自动探测（已知服务用其指定 UA，其余 okhttp/3.12.0）')}
      `, false, liveSummary)}
      ${(() => {
        const bad = (handlers.sourceHealth ?? []).filter(x => !x.ok);
        if (!bad.length) return '';
        return section('导入诊断', 'warning', `${bad.length} 条`, `
          <div class="set-mini-hint">有源被降级或跳过（JAR / PUSH 等），点击展开查看原因</div>
          ${bad.map(x => `<div class="diag-item"><strong>${esc(x.name)} · ${esc(x.status)}</strong><span>${esc(x.message)}</span></div>`).join('')}
        `, false, '有源被降级或跳过（JAR / PUSH 等），点击展开查看原因');
      })()}
      ${section('源审计', 'search', `${handlers.auditCount ?? usable} 个可用源`, `
        <div class="audit-actions">
          <button class="btn-primary" data-action="audit">${icons.play} 开始审计</button>
          <button class="btn-ghost" data-action="audit-copy">${icons.details} 复制报告</button>
          <button class="btn-ghost" data-action="audit-export">${icons.download} 导出</button>
        </div>
      `, false, '批量访问每个源的主页，检查条目 / 分类 / 耗时；结果可复制或导出')}
      ${section('源健康', 'shield', `${handlers.coolingCount ?? 0} 个冷却中`, `
        <div class="set-mini-hint">搜索按上游阶梯熔断：第 1 次失败记账、第 2 次冷却 15 分钟、第 3 次 2 小时、第 4 次起 24 小时；成功一次立即恢复。长期零结果的源会跳过、每 5 轮探测一次。</div>
        <div id="circuit-list" class="circuit-list"><div class="set-mini-hint">加载熔断状态…</div></div>
        <div class="set-actions"><button class="btn-ghost" data-action="circuit-reset">重置全部熔断记录</button></div>
      `, false, handlers.coolingCount ? `${handlers.coolingCount} 个冷却中` : '当前没有冷却中的源')}
    `;
  } else if (page === 'play') {
    // ===== 播放与外观：10 个分组，逐项对齐截图 =====
    const accent = s.accentIndex ?? 0;
    const coverCount = s.homeCoverCount ?? 'auto';
    const p = s.proxy;
    const proxySummary = p?.enabled && p.host ? `${p.type.toUpperCase()} ${p.host}:${p.port}` : (p?.followSystem || s.networkProxy === '系统代理' ? '跟随系统代理' : '直连');
    content = `
      ${section('外观', 'palette', themeLabel, `
        ${themeModeTabs(themeMode)}
        ${colorRow(accent)}
        ${chipRow('navBarPosition', '导航栏位置', ['底部', '左侧', '右侧'], ({ bottom: '底部', left: '左侧', right: '右侧' } as Record<string, string>)[s.navBarPosition ?? 'bottom'] ?? '底部', '桌面端可把导航栏放在底部/左侧/右侧；切换后立即生效')}
        ${chipRow('bottomBarMode', '导航栏显示', ['常驻', '自动隐藏'], s.bottomBarMode === 'auto' ? '自动隐藏' : '常驻', '常驻时为导航栏预留空间；自动隐藏时鼠标靠近窗口边缘即可唤出')}
        ${chipRow('barSize', '导航栏大小', ['紧凑', '标准', '较大', '超大'], ({ compact: '紧凑', standard: '标准', large: '较大', xlarge: '超大' } as Record<string, string>)[s.barSize ?? 'standard'] ?? '标准')}
        <div class="set-divider"></div>
        ${toggleRow('immersiveMode', '沉浸观影模式', s.immersiveMode ?? false, '大屏 TV 布局：首页海报轮播、横图卡片、沉浸式详情页（选集自动匹配 B 站/TMDB 剧照）；播放器保持不变')}
        ${segmentRow('immersiveFontScale', '沉浸模式字号', ['标准', '大', '特大'], (({ 1: '标准', 1.1: '大', 1.2: '特大' } as Record<string, string>)[String(s.immersiveFontScale ?? 1)] ?? '标准'), '沉浸观影模式的大屏字号倍率：标准 1.0 / 大 1.1 / 特大 1.2（对齐上游沉浸式字号）')}
        ${toggleRow('immersiveSubtitleCycle', '首页台词轮换', s.immersiveSubtitleCycle ?? true, '首页顶部每 30 秒轮换一句影视台词，点击可按片名搜索；关闭后连 LOGO 与档案名一起收起，导入按钮下移到「N 个可用站点」那一行')}
        ${toggleRow('playerStandalone', '内置播放器独立窗口', s.playerStandalone ?? false, '在软件主界面之外打开独立播放器窗口，主界面保持可见；关闭则像现在一样在软件主界面内播放')}
        ${actionRow('feature:tmdb', 'TMDB 封面', handlers.tmdbLabel ?? '未配置（可在 TMDB 后台申请免费 API 密钥）')}
      `, true, `主题色 ● · 横条${({ compact: '紧凑', standard: '标准', large: '较大', xlarge: '超大' } as Record<string, string>)[s.barSize ?? 'standard'] ?? '标准'} · ${s.bottomBarMode === 'auto' ? '自动隐藏' : '常驻'}`)}
      ${section('界面与首页', 'widgets', s.immersiveMode ? '沉浸观影' : '标准布局', `
        ${segmentRow('categoryBrowse', '分类浏览方式', ['换页', '瀑布'], s.categoryBrowse === 'waterfall' ? '瀑布' : '换页', '换页：底部上一页 / 下一页；瀑布：滚到底自动加载下一页')}
        ${segmentRow('homeCoverCount', '首页每行封面', ['自动', '4 个', '5 个', '6 个', '7 个', '8 个'], coverCount === 'auto' ? '自动' : coverCount, '默认窗口大小下一行显示几个封面；自动 = 随窗口宽度排列')}
        ${segmentRow('liveLayout', '直播页布局', ['网格', '平铺'], s.liveLayout === 'flat' ? '平铺' : '网格', '网格：一行显示多个频道；平铺：一行一个频道，长标题最多显示两行')}
        <div class="setting-item">
          <span class="setting-item__label">窗口尺寸<small>${handlers.windowSizeLabel ?? '未记住；启动时按显示器比例自动计算'}</small></span>
          <span class="setting-item__value set-actions" style="margin-top:0">
            <button class="btn-ghost btn-ghost--sm" data-action="remember-window">${icons.crop} 记住当前</button>
            <button class="btn-ghost btn-ghost--sm" data-action="reset-window">恢复默认</button>
          </span>
        </div>
      `, false, s.immersiveMode ? '沉浸观影' : '标准布局')}
      ${section('播放行为', 'play', `${s.autoPlay ? '连播 开' : '连播 关'} · ${s.autoLineSwitch ? '换线 开' : '换线 关'}`, `
        ${toggleRow('autoPlay', '自动连播下一集', s.autoPlay ?? true, '当前集播放结束后自动切换')}
        ${toggleRow('autoLandscape', '播放时自动横屏', s.autoLandscape ?? true, '移动端进入播放器自动横屏并隐藏系统栏')}
        ${toggleRow('autoLineSwitch', '自动换线路', s.autoLineSwitch ?? false, '当前线路播放失败时自动尝试下一条线路；本源线路都失败后再搜索其他源的相同片名')}
        ${toggleRow('progressMemory', '记住播放进度', s.progressMemory ?? true, '退出播放器时保存进度，下次继续')}
        ${toggleRow('miniWindowDrag', '允许拖动小窗', s.miniWindowDrag ?? false, '小窗模式下按住画面即可拖动窗口；关闭时只有顶栏能拖')}
        ${valueRow('historyLimit', '历史保留条数', `${s.historyLimit ?? 200} 条`, '超出后按更新时间淘汰最旧记录（30-500）')}
        ${toggleRow('hoverControls', '鼠标移动唤出控制栏', s.hoverControls ?? true, '移动鼠标就显示顶栏 / 底栏，静止几秒后自动收起；关闭后需要单击画面才唤出')}
        ${toggleRow('doubleTapPlayback', '双击画面暂停或继续', s.doubleTapPlayback ?? false, '适用于内置点播播放器，关闭时双击切换全屏（对齐上游双击暂停开关）')}
        ${valueRow('holdToSpeedRate', '长按快进倍率', holdRateLabel(normalizeHoldRate(s.holdToSpeedRate)), '播放时长按画面临时加速，松开恢复原倍速（对齐上游长按快进）')}
        ${toggleRow('rememberRatePerTitle', '按剧记住倍速', s.rememberRatePerTitle ?? true, '每部作品单独记住你选的倍速，下次播放自动恢复（对齐上游 per-title speed）')}
        ${toggleRow('crossSourceResume', '跨源续播', s.crossSourceResume ?? true, '换线路时核对作品/季集/版本，匹配后从上次进度接着看（对齐上游 episode_continuation）')}
        ${valueRow('preferQuality', '画质偏好', ({ auto: '自动', high1080: '优先 1080P', uhd4k: '优先 4K' } as Record<string, string>)[s.preferQuality ?? 'auto'] ?? '自动', '按画质偏好与近期线路表现选源；可在追剧中心 → 线路里手动屏蔽站点/线路')}
        ${valueRow('prefetchNext', '连播预取', (PREFETCH_MODE_LABELS[parsePrefetchSettings(s.downloadSettings).mode] ?? '关闭'), '默认关闭；高流量预取需主动开启，受仅 Wi-Fi / 空间 / 流量预算限制（对齐上游 PrefetchSettings）')}
        ${toggleRow('preloadNext', '预加载下一集首片', s.preloadNext ?? false, '需开启自动连播和边播缓存；播到 70% 后仅预热本机 /chunk 下一集首片 1024B（对齐上游 NextEpisodePreload.due）')}
        ${toggleRow('followReminderEnabled', '追剧更新提醒', s.followReminderEnabled ?? true, '追剧中心里开启提醒的作品，更新时通知你')}
        ${loudnessCanOffer ? toggleRow('loudnessNormalize', '音量标准化与峰值保护', s.loudnessNormalize ?? false, `不同片源响度一致，目标 ${LOUDNESS_TARGET_LABEL}（对齐上游 audio_loudness_capability，需 mpv 支持 loudnorm）`) : ''}
        ${toggleRow('timelinePreview', '时间轴预览', s.timelinePreview ?? false, '拖动进度条时显示时间轴缩略图/章节标记（对齐上游 timeline_preview）')}
        ${toggleRow('embeddedSubtitle', '内嵌字幕优先', s.embeddedSubtitle ?? false, '有内嵌字幕时优先选用，再考虑外挂字幕')}
        ${toggleRow('adSkip', 'm3u8 去广告', s.adSkip ?? false, '点播清单播放前清洗广告分段（启发式，默认关）')}
        ${actionRow('player-chrome', '控制栏与快捷键', '按成员配置 12 个控制栏动作排序/隐藏与播放器快捷键绑定（对齐上游 PlayerChromePrefs / PlayerShortcuts）')}
        ${actionRow('player-assistant', '单集状态与进度合并', '单集观看状态、授权代次与按序号进度合并内核（对齐上游 EpisodeWatchStateStore / progress_merge）')}
      `, true, `自动连播${s.autoPlay ? '开启' : '关闭'} 自动换线${s.autoLineSwitch ? '开启' : '关闭'} 进度记忆${s.progressMemory ? '开启' : '关闭'} 跨源续播${s.crossSourceResume !== false ? '开启' : '关闭'} 无痕${s.incognito ? '开启' : '关闭'} 去广告${s.adSkip ? '开启' : '关闭'} 点击展开`)}
      ${section('缓冲与缓存', 'speed', s.edgeCache ? `缓存 ${s.cacheLimitMb ?? 1024} MB` : '不缓存', `
        ${actionRow('buffer', '播放缓冲', '›', `超清预缓冲 ${s.bufferMinSec ?? 1}s · 最大缓冲 ${s.bufferMaxSec ?? 15}s`)}
        ${toggleRow('edgeCache', '边播边缓存', s.edgeCache ?? false, '把已下行的分片存到本地：重看、拖回看过的位置直接读盘，不再回源')}
        ${actionRow('cache-limit', '缓存容量上限', '›', `${s.cacheLimitMb ?? 1024} MB（超出后按最久未使用淘汰）`)}
        ${actionRow('stream-cache-info', '边播缓存详情', '›', '查看已落盘分片、配额占用，压缩或固定条目')}
        ${actionRow('clear-cache', '清空播放缓存', '›', '只清理封面图缓存与边播缓存已知条目，不影响收藏 / 历史 / 订阅与下载目录')}
        ${actionRow('play-diagnosis', '播放诊断报告', '匿名阶段耗时、卡顿统计与固定建议码（不含片名 / 地址）')}
        ${actionRow('v336-play-diagnosis-panel', '播放诊断面板', '复制脱敏报告 / 分段耗时 / 样本线路（可解除屏蔽）')}
      `, false, `预缓冲 ${s.bufferMinSec ?? 1}s · 最大 ${s.bufferMaxSec ?? 15}s · 缓存${s.edgeCache ? '开' : '关'}`)}
      ${section('画面与播放器', 'tune', playerFitLabel(s.aspectRatio), `
        ${actionRow('aspect', '画面比例', '›', playerFitLabel(s.aspectRatio))}
        ${actionRow('windows-render', 'FFmpeg 解码内核', '›', `${decoderLabelOf(s.windowsDecoder)} · ${textureLimitLabelOf(s.textureLimit)}（点播渲染分辨率上限；重启应用后生效）`)}
        ${actionRow('default-player', '默认播放器', '›', s.player && s.player !== 'libmpv' ? '外部播放器' : '内置播放器')}
        ${actionRow('third-party-player', '自定义第三方播放器', '›', s.thirdPartyPlayer ? externalPlayerDisplayName(s.thirdPartyPlayer) : '未添加；可直接选择播放器 exe，无需安装识别')}
        ${actionRow('v336-player-assistant', '播放器助手 · 界面与快捷键', '按钮显隐 / 顺序 / 快捷键 / 恢复默认 / 记住本剧 / 重置本剧')}
        ${actionRow('v336-subtitle-search', '字幕与弹幕面板', '重新检索 / 还原自动推断的名字 / 弹幕设置')}
      `, false, `${playerFitLabel(s.aspectRatio)} · ${s.player && s.player !== 'libmpv' ? '外部播放器' : '内置播放器'}`)}
      ${section('下载与网盘', 'cloud', s.downloadBackend === 'thunder' ? '优先迅雷云盘' : '本机下载', `
        ${navRow('page:downloads', '下载管理', '播放器下载的视频与边播缓存；支持暂停 / 继续 / 删除，也可只清记录、保留文件')}
        ${navRow('feature:xunlei-login', '迅雷云盘', '登录 / 管理令牌：账号密码（含短信验证）或 refresh_token，不保存密码')}
        ${chipRow('downloadBackend', '下载后端', ['本机下载', '优先迅雷云盘'], s.downloadBackend === 'thunder' ? '优先迅雷云盘' : '本机下载', '切换后磁力链接与下载入口按所选后端执行；未登录迅雷时自动回退')}
        ${toggleRow('magnetPreferThunder', '磁力优先使用迅雷云盘', s.magnetPreferThunder ?? false, '先提交到迅雷云盘离线下载，云端完成后播放；未登录、关闭或失败时回退系统播放器')}
        ${actionRow('magnet-dir', '磁力下载位置', '›', s.magnetDir ? s.magnetDir : '默认：应用数据目录/bt（点击自定义）')}
        ${actionRow('open-download-dir', '打开下载目录', '›', '在系统文件管理器中打开受控下载目录（对齐上游 openDownloadFolder）')}
        ${actionRow('v336-offline-categories', '离线下载分类', '离线副本 / 流式临时缓存 / 未归属的旧任务 / 本档案按配额压缩')}
      `, false, `下载后端：${s.downloadBackend === 'thunder' ? '优先迅雷云盘' : '本机下载'} · 磁力目录：${s.magnetDir ? s.magnetDir : '默认'}`)}
      ${section('协同与媒体', 'group', '', `
        ${navRow('page:follow', '追剧中心', '逐集标记 / 追剧日历 / 更新提醒 / 家庭成员 / 年度报告 / 线路管理')}
        ${navRow('page:sync', '多端同步', '未同步')}
        ${navRow('page:media', '媒体服务器', '0 个')}
        ${navRow('page:local-media', '本地目录', '0 个')}
        ${actionRow('v336-family-allowance', '成员与儿童明确许可', '选择儿童档案 / 已允许的作品 / 可添加的作品')}
        ${actionRow('v336-tv-assist', '手机协助 / 多端同步', '用手机相机扫码 / 备用短码 / 从其他设备同步')}
        ${actionRow('v336-media-library-privacy', '私人媒体库与稳定索引', '允许儿童档案查看私人媒体库 / 稳定索引与纠错')}
        ${actionRow('v336-home-source-ops', '站点目录与源切换', '当前源 · 热门 / 豆瓣推荐 · 全源搜索 / 50 条 / 100 条 / 300 条')}
      `, false, '追剧中心 · 多端同步 · 媒体服务器 · 本地目录')}
      ${section('网络', 'dns', proxySummary, `
        ${navRow('feature:proxy', '网络代理', proxySummary)}
        ${toggleRow('dohEnabled', 'DoH 防 DNS 污染', s.dohEnabled ?? false, '开启后取文本请求优先用 DoH 查真实 A 记录；已走代理时自动跳过')}
        ${actionRow('feature:doh-diag', 'DNS 污染诊断', '检测 api.themoviedb.org 的实际解析与 DoH 结果')}
        ${actionRow('feature:cred-vault', '本地凭据保护', '媒体服务器密钥 / 代理密码落盘加密（Windows DPAPI）')}
        ${actionRow('spider-debug', '蜘蛛调试', '对接口跑一次原始请求，查看耗时与返回内容')}
        ${actionRow('web-sniffer', '网页源嗅探', '解析页面扫描结果，识别无后缀 HLS 并按清单优先排序候选')}
        ${actionRow('association-ledger', '跨源关联账本', '按成员与订阅隔离；人工决定优先、20 步撤销（对齐上游 association_store.dart）')}
        ${actionRow('migrate-legacy', '旧数据目录迁移', '从旧版 Kniephos 目录搬迁订阅 / 登录态 / WebView2 会话')}
      `, false)}
      ${section('字幕与弹幕', 'subtitle', s.danmakuEnabled ? '弹幕默认开' : '弹幕默认关', `
        ${navRow('feature:asrt', 'assrt 字幕 token', '未配置（SubtitleCat 免 token，仍可在线搜字幕）')}
        ${navRow('feature:sub-api', '自定义字幕 API', '未配置；支持返回 JSON 列表或字幕文件的 URL 模板')}
        ${toggleRow('danmakuEnabled', '默认开启弹幕', s.danmakuEnabled ?? false, '优先使用已启用接口；未命中后自动扩大搜索')}
        ${navRow('feature:danmaku-style', '弹幕样式', `字号 ${s.danmakuFontSize ?? 24} · ${s.danmakuArea ?? 100}% 屏 · 透明度 ${Math.round((s.danmakuOpacity ?? 0.85) * 100)}% · 速度 ${s.danmakuSpeed ?? 110} · 偏移 ${(s.danmakuOffset ?? 0).toFixed(1)}s`)}
        ${navRow('feature:danmaku-api', '弹幕接口', `已启用 ${s.danmakuApiCount ?? 1} 个；匹配失败时会自动扩大搜索`)}
        ${navRow('feature:danmaku-block', '弹幕屏蔽词', (s.danmakuBlockWords?.length ?? 0) ? `已设置 ${s.danmakuBlockWords!.length} 条` : '未设置；支持 /正则/ 与关键词')}
        ${actionRow('subtitle-shift-export', '导出偏移字幕', '按当前作品字幕时间偏移重写 SRT / VTT / ASS 时间轴')}
      `, false, s.danmakuEnabled ? '弹幕默认开' : '弹幕默认关')}
      ${section('运行时组件', 'settings', 'MPV / 字体可选 · Python / JVM / 加固壳已内置', `
        ${runtimeRow('Yaozhi MPV 扩展', s.mpvExtInstalled ? 'installed' : 'download', s.mpvExtInstalled ? '已安装 Yaozhi 整合包（支持蓝光盘 / HEVC / HDR），可点击「更新」重装最新版' : '内置播放器已支持 HLS / MP4 / MKV；需要蓝光盘、HEVC 或 HDR 时可下载整合包（约 330 MB）', 'download-mpv-ext')}
        ${runtimeRow('Python 运行时', 'ready', '随包内置，首次使用自动准备，无需下载（直连安装目录 runtime，无 userdata 副本）')}
        ${runtimeRow('JVM 运行时', 'installed', 'JAR / DEX 破解调试可用（JRE 17 + dex2jar）（直连安装目录 runtime，无 userdata 副本）')}
        ${runtimeRow('加固壳支持', 'installed', '加固壳（Guard / DexNative）源可解包（unidbg 0.9.9 - dynamic）（直连安装目录 runtime，无 userdata 副本）')}
        ${navRow('feature:font', '沉浸标题字体', '按地区与类型下载/导入 OFL 字体 · 自动匹配沉浸标题')}
        ${navRow('feature:netdisk-lib', '网盘下载支持库', '在浏览器中打开 123 云盘分享页（提取码 Misa）')}
        <div class="set-divider"></div>
        ${toggleRow('jvmWarmKeepalive', '常驻 JVM 保温（实验）', s.jvmWarmKeepalive ?? false, '搜索 / 浏览结束后保留 JVM 取数进程 2 分钟，减少再次冷启动')}
        ${toggleRow('jsSpiderParallel', 'JS 蜘蛛并行（实验）', s.jsSpiderParallel ?? false, '多 JS 源同时搜索；浏览时最多使用 3 个 QuickJS 执行器')}
        <div class="setting-item">
          <span class="setting-item__label">每个 JAR 源的常驻 JVM 上限<small>控制同时保温的加固壳 JVM 进程数量</small></span>
          <span class="setting-item__value set-actions" style="margin-top:0">
            ${[1, 2, 3, 4].map((n) => `<button class="btn-ghost btn-ghost--sm ${(s.jvmJarLimit ?? 2) === n ? 'is-on' : ''}" data-action="jvm-jar-limit:${n}">${n} 个</button>`).join('')}
          </span>
        </div>
      `, true, 'MPV / 字体可选 · Python / JVM / 加固壳已内置')}
    `;
  } else if (page === 'drive') {
    // ===== 网盘与数据 =====
    content = `
      <div class="set-group">
        ${navRow('feature:netdisk', '网盘账户', handlers.netdiskSummary ?? '夸克网盘 / 百度网盘 未登录')}
        ${navRow('page:dav', 'WebDAV', `${handlers.webdavCount ?? 0} 个服务器`)}
      </div>
      ${section('数据', 'download', '', `
        ${actionRow('feature:annual-report', '年度观看报告', '实际播放时长、观看天数与作品分布（按成员隔离）')}
        ${actionRow('feature:line-stats', '近期线路质量', '本次运行内最近线路样本；按成员隔离，仅当前窗口')}
        ${actionRow('feature:source-ranking', '智能选源评分', '线路质量评分、屏蔽与严格画质过滤（对齐上游 SourceQualityScorer）')}
        ${actionRow('play-perf', '播放性能统计', 'create / loadFile / 首帧耗时（本次运行样本）')}
        ${actionRow('member-backup-export', '当前成员备份导出', '只导出当前成员的历史、收藏与追剧状态')}
        ${actionRow('member-backup-import', '当前成员备份导入', '按成员合并，保留其他成员数据')}
        ${actionRow('backup-export', '导出设置备份')}
        ${actionRow('backup-import', '导入设置备份', '合并 JSON 记录；同键以导入文件为准')}
        ${actionRow('v336-import-sheet', '导入配置（预览变更）', '支持 TVBox JSON / 多仓订阅，以及 M3U、TXT 直播源地址')}
        ${actionRow('v336-subscription-audit', '订阅源审计与快照', '导出源审计报告 / 恢复订阅快照 / 清空订阅历史')}
        ${actionRow('v336-search-sites', '选择搜索站点', '搜索所有可用站点 / 取消指定站点 / 返回搜索首页')}
        ${actionRow('v336-association-history', '来源关联与跨源历史', '关联决定（按成员与订阅隔离）')}
        ${actionRow('v338-upstream-copy', '上游文案与键名对照（v3.38）', '99 个上游文件 · 829 条精确文案 · 34 个存储 / 控件键')}
        ${actionRow('v339-upstream-ui', '上游动态文案与图标对照（v3.39）', '74 个上游文件 · 292 条动态模板 · 288 个 Material Icons 映射')}
        ${actionRow('v340-upstream-contracts', '上游可执行契约对照（v3.40）', '84 个常量 · 245 条正则 · 48 个枚举（322 值）· 后端正则实测')}
        ${actionRow('v341-upstream-runtime', '上游运行时契约对照（v3.41）', '77 个 Duration · 974 个类型声明 · 29 个资产路径 · 459 条英文 / 协议 / 诊断串')}
        ${actionRow('v342-upstream-full', '上游全量契约对照（v3.42）', '4778 中文文案 · 1560 JSON 键 · 12 渠道 · 81 路由 · 27 MIME · 203 颜色 · 594 源文件')}
        ${actionRow('v343-upstream-atoms', '上游原子级全量契约对照（v3.43）', '15397 字面量 · 3420 方法签名 · 3527 插值模板 · 343 异常文案 · 923 import · 141 UI 数值')}
        ${actionRow('v344-upstream-structure', '上游结构化 API 与样式契约对照（v3.44）', upstreamStructSummary())}
        ${actionRow('v345-upstream-calls', '上游调用级与枚举值契约对照（v3.45）', upstreamCallSummary())}
        ${actionRow('v346-settings-error', '上游设置页与统一错误分类对照（v3.46）', upstreamSettingsSummary())}
        ${actionRow('v347-page-interaction', '上游页面 1:1 交互入口对照（v3.47）', upstreamV347Summary())}
        ${actionRow('v348-immersive-interaction', '上游控件与沉浸交互对照（v3.48）', upstreamV348Summary())}
        ${actionRow('v349-upstream-models', '上游 JSON 字段与端点全量契约（v3.49）', `${v349UpstreamSummary()} · ${v349ModelParityHint('homePage')}（${v349FieldSources('homePage').sources.join(', ')}）`)}
        ${actionRow('v350-upstream-model-fields', '上游模型字段与协议键全量契约（v3.50）', `${v350UpstreamSummary()} · ${v350ModelParityHint('depotName')}（${v350FieldSources('depotName')[0] || ''}）`)}
        ${actionRow('v351-upstream-json-parity', '上游 JSON 序列化契约全量对照（v3.51）', `${v351UpstreamSummary()} · includeReminders → ${v351PatchTarget('includeReminders')}`)}
        ${actionRow('v352-upstream-algorithms', '上游全维度总账与 58 项纯算法落地（v3.52）', v352UpstreamSummary())}
        ${actionRow('v353-upstream-sync', '上游 4 新提交全量同步与直接消费点落地（v3.53）', v353UpstreamSummary())}
        ${actionRow('v354-upstream-final', 'TV #115 海报行焦点与最后 6 符号清零（v3.54）', v354UpstreamSummary())}
        ${actionRow('v355-platform-parity', 'Android · Web · Flutter 平台层全量补齐（v3.55）', v355PlatformSummary())}
        ${actionRow('v356-supply-chain', '构建与运行时供应链全量补齐（v3.56）', v356SupplySummary())}
        ${actionRow('v357-upstream-tests', '上游测试断言全量契约（v3.57）', v357TestSummary())}
        ${actionRow('v358-assets-tests', '上游资产与测试行为契约（v3.58）', v358AssetsSummary())}
        ${actionRow('v362-upstream-fixtures', '上游确定性夹具断言核对（v3.62）', v362FixturesSummary())}
        ${actionRow('v363-upstream-fixtures', '上游确定性夹具断言核对（v3.63）', v363FixturesSummary())}
        ${actionRow('v371-upstream-sync', '上游 9 个新提交全量落地核对（v3.71）', v371ProdSummary())}
        ${actionRow('v373-private-algorithms', '上游私有确定性算法与新提交测试契约核对（v3.73）', v373ProdSummary())}
        ${actionRow('v374-private-algorithms', '上游 Range 并发与播放器新提交算法核对（v3.74）', v374ProdSummary())}
        ${actionRow('v375-private-algorithms', '上游 VodTransfer 与夸父绑定账号算法核对（v3.77）', v375ProdSummary())}
        ${actionRow('v372-upstream-sync', '上游余量确定性算法落地核对（v3.72）', v372ProdSummary())}
        ${actionRow('v370-upstream-final', '上游生产算法最终收口 15 项 1:1 落地核对（v3.70）', v370ProdSummary())}
        ${actionRow('v369-production-algorithms', '上游生产算法第三批 14 项 1:1 落地核对（v3.69）', v369ProdSummary())}
        ${actionRow('v368-production-algorithms', '上游生产算法第二批 31 项 1:1 落地核对（v3.68）', v368ProdSummary())}
        ${actionRow('v367-production-algorithms', '上游生产算法 18 项 1:1 落地核对（v3.67）', v367ProdSummary())}
        ${actionRow('v366-full-assertions', '上游可执行断言全量收口在线核对（v3.66）', v366FullSummary())}
        ${actionRow('v365-upstream-parity', '上游目录态断言升级在线核对（v3.65）', v365UpstreamSummary())}
        ${actionRow('v364-stateful-replay', '上游有状态 / IO 断言回放核对（v3.64）', v364ReplaySummary())}
        ${actionRow('v361-upstream-upgrade', '上游断言升级与真缺口算法（v3.61）', v361UpgradeSummary())}
        ${actionRow('v360-upstream-assertions', '上游可执行断言在线核对（v3.60）', v360AssertionsSummary())}
        ${actionRow('v359-upstream-literals', '上游 lib 字面量契约（v3.59）', v359LiteralsSummary())}
        ${actionRow('export-skip-segments', '导出片头片尾', '合并 JSON 记录；同键以导入文件为准')}
        ${actionRow('restore-all', '全部恢复', '恢复默认设置与内置数据')}
        ${actionRow('clear-history', '清空观看历史', `当前 ${handlers.historyCount ?? 0} 条`)}
        ${actionRow('clear-favorites', '清空收藏', `当前 ${handlers.favoriteCount ?? 0} 条`)}
        ${actionRow('clear-search-history', '清空搜索历史', `当前 ${handlers.searchCount ?? 0} 条`)}
        ${actionRow('log-view', '运行日志查看', '自动脱敏 · 最近日志')}
        ${actionRow('log-export', '导出运行日志', '按天保存 · 保留 14 天 · 8 MB 续号')}
        ${actionRow('log-dir', '打开日志目录', '在系统文件管理器中查看')}
      `, false, dataSummary)}
    `;
  } else {
    // ===== 关于 =====
    content = `
      ${section('隐私与快捷键', 'shield', handlers.bossKeyLabel ?? '未设置', `
        ${actionRow('feature:privacy', '无痕模式 / 内容过滤')}
        ${actionRow('feature:bosskey', '老板键快捷键')}
        <div class="set-hint">老板键未设置 · 不占用全局热键</div>
      `, false, '老板键未设置 · 不占用全局热键')}
      ${section('关于', 'info', handlers.appVersion ?? APP_VERSION, `
        <div class="set-about">
          <img class="set-about__avatar" src="${avatarUrl}" alt="MisaTV" />
          <div class="set-about__meta"><b>MisaTV</b><small>${handlers.appVersion ?? APP_VERSION} · Tauri 2 桌面版</small></div>
        </div>
        <div class="set-about__desc">基于 TVBox / CatVod 生态的本地优先客户端，不提供、不分发任何影视内容，所有源由用户自行配置。请遵守所在地法律法规，仅用于个人学习与研究。</div>
        <div class="set-about__desc v338-about-note">MisaTV 支持 TVBox 和 CatVod 生态，不提供或分发影视内容。请自行配置有权使用的来源，仅用于个人学习与研究。</div>
        ${toggleRow('checkUpdatesOnStartup', '启动时自动检查更新', s.checkUpdatesOnStartup ?? true, '仅检查 MisaTV 新版本，关闭后仍可手动检查')}
        ${actionRow('about', '检查更新', `当前 ${handlers.appVersion ?? APP_VERSION} · 从 GitHub Releases 检查新版本`)}
        <div class="set-actions">
          <button class="btn-tonal" data-action="version-notes">${icons.info} 本版更新</button>
          <button class="btn-tonal" data-action="official-site">${icons.link} 官方网站</button>
          <button class="btn-tonal" data-action="open-repo">${icons.code} 开源仓库</button>
          <button class="btn-tonal" data-action="official-group">${icons.group} 官方群组</button>
          <button class="btn-tonal" data-action="special-thanks">${icons.heart} 特别鸣谢</button>
          <button class="btn-tonal" data-action="ai-credits">${icons.info} 鸣谢 AI</button>
        </div>
      `, true)}
    `;
  }

  return `
    <div class="page set-page" id="page-settings">
      <div class="set-head">
        <div class="set-head__text">
          <div class="set-title">设置</div>
          <div class="set-sub">所有数据都只保存在这台设备上</div>
        </div>
        ${page === 'content' ? `<button class="btn-tonal" data-action="import">${icons.plus} 导入源</button>` : ''}
      </div>
      ${tabs}
      <div class="set-body" id="set-body">${content}</div>
      <div class="set-foot">设置实时保存于本机，重启后保持。</div>
    </div>`;
}

export function bindSettings(root: HTMLElement, handlers: SettingsHandlers = {}) {
  root.querySelectorAll<HTMLButtonElement>('[data-set-page]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.onPage?.(btn.dataset.setPage as SettingsPageKey));
  });

  root.querySelectorAll<HTMLElement>('[data-section-toggle]').forEach((head) => {
    head.addEventListener('click', () => head.closest<HTMLElement>('.set-section')?.classList.toggle('is-open'));
  });

  const action = (name: string, fn?: () => void) =>
    root.querySelectorAll<HTMLElement>(`[data-action="${name}"]`).forEach((el) => el.addEventListener('click', (e) => {
      e.stopPropagation();
      fn?.();
    }));

  action('import', handlers.onImport);
  action('import-live', handlers.onImport);
  action('site-check', handlers.onSiteCheck);
  action('tombstone', handlers.onTombstone);
  action('theme', handlers.onTheme);
  action('view-mode', handlers.onViewMode);
  action('backup-export', handlers.onBackupExport);
  action('backup-import', handlers.onBackupImport);
  action('log-view', handlers.onLogView);
  action('log-export', handlers.onLogExport);
  action('log-dir', handlers.onLogDir);
  action('about', handlers.onAbout);
  action('circuit-reset', handlers.onCircuitReset);
  // 对齐上游 30c3b0c2「本版更新」：指向当前安装版本的 Release 说明。
  action('version-notes', () => void openExternal(`https://github.com/Yuhaitao-920/MisaTV-Tauri-Desktop/releases/tag/${handlers.appVersion ?? APP_VERSION}`).catch(() => {}));
  // 对齐上游 9c9a9d11：官网与开源仓库链接分离（kOfficialWebsiteUrl / kGithubRepoUrl）。
  action('official-site', () => void openExternal('https://yagami-hue.github.io/MisaTV/').catch(() => {}));
  action('open-repo', () => void openExternal('https://github.com/yagami-hue/MisaTV').catch(() => {}));
  action('official-group', () => void openExternal('https://t.me/misatv').catch(() => {}));
  action('special-thanks', handlers.onSpecialThanks);

  // 通用 data-action → onFeature（含 page: 前缀与带参数动作）
  root.querySelectorAll<HTMLElement>('[data-action]').forEach((el) => {
    const a = el.dataset.action ?? '';
    if (['import', 'import-live', 'site-check', 'tombstone', 'theme', 'view-mode', 'backup-export',
      'backup-import', 'log-view', 'log-export', 'log-dir', 'about', 'circuit-reset', 'version-notes', 'official-site', 'open-repo', 'official-group', 'special-thanks'].includes(a)) return;
    el.addEventListener('click', (e) => {
      e.stopPropagation();
      if (a.startsWith('feature:')) { handlers.onFeature?.(a.slice('feature:'.length)); return; }
      if (a.startsWith('page:')) { handlers.onFeature?.(a); return; }
      routeAction(a, handlers);
    });
  });

  // 分段选择器
  root.querySelectorAll<HTMLElement>('[data-type="segment"]').forEach((row) => {
    const key = row.dataset.setting as keyof AppSettings;
    row.querySelectorAll<HTMLButtonElement>('[data-seg-value]').forEach((btn) => {
      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        row.querySelectorAll('.seg-btn').forEach((b) => b.classList.remove('is-active'));
        btn.classList.add('is-active');
        handlers.onSetting?.(key, mapSegmentValue(key, btn.dataset.segValue ?? ''));
      });
    });
  });

  // 主题色圆点
  root.querySelectorAll<HTMLElement>('[data-type="color"]').forEach((row) => {
    row.querySelectorAll<HTMLButtonElement>('[data-color-index]').forEach((btn) => {
      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        const idx = Number(btn.dataset.colorIndex ?? 0);
        row.querySelectorAll('.color-dot').forEach((b) => { b.classList.remove('is-active'); b.innerHTML = ''; });
        btn.classList.add('is-active');
        btn.innerHTML = icons.check;
        handlers.onSetting?.('accentIndex', idx);
      });
    });
  });

  root.querySelectorAll<HTMLElement>('[data-setting]').forEach((row) => {
    // 分段/颜色已在上面单独绑定
    if (row.dataset.type === 'segment' || row.dataset.type === 'color') return;
    row.addEventListener('click', () => {
      const key = row.dataset.setting as keyof AppSettings;
      const type = row.dataset.type;
      if (type === 'bool') {
        const sw = row.querySelector<HTMLElement>('.switch');
        const on = !sw?.classList.contains('is-on');
        sw?.classList.toggle('is-on', on);
        handlers.onSetting?.(key, on);
      } else {
        // value 类型交给主流程弹窗选择具体值；这里传空串沿用旧逻辑
        handlers.onSetting?.(key, '');
      }
    });
  });
}

function mapSegmentValue(key: keyof AppSettings, label: string): boolean | string | number {
  const maps: Record<string, Record<string, string | number | boolean>> = {
    themeMode: { '跟随系统': 'system', '浅色': 'light', '深色': 'dark' },
    bottomBarMode: { '常驻': 'fixed', '自动隐藏': 'auto' },
    navBarPosition: { '底部': 'bottom', '左侧': 'left', '右侧': 'right' },
    barSize: { '紧凑': 'compact', '标准': 'standard', '较大': 'large', '超大': 'xlarge' },
    categoryBrowse: { '换页': 'page', '瀑布': 'waterfall' },
    homeCoverCount: { '自动': 'auto', '4 个': '4', '5 个': '5', '6 个': '6', '7 个': '7', '8 个': '8' },
    liveLayout: { '网格': 'grid', '平铺': 'flat' },
    immersiveFontScale: { '标准': 1.0, '大': 1.1, '特大': 1.2 },
  };
  return maps[key as string]?.[label] ?? label;
}

/** 带参数动作的明细路由（订阅 / 站点 / 直播源）。 */
function routeAction(a: string, h: SettingsHandlers) {
  const [name, raw] = a.split(':');
  const val = raw ? decodeURIComponent(raw) : '';
  switch (name) {
    case 'sub-refresh': h.onRefreshSubscription?.(val); break;
    case 'sub-edit': h.onEditSubscription?.(val); break;
    case 'sub-delete': h.onDeleteSubscription?.(val); break;
    case 'site-toggle': h.onToggleSite?.(val); break;
    case 'site-favorite': h.onFeature?.(`site-favorite:${val}`); break;
    case 'site-favorites': h.onFeature?.('site-favorites'); break;
    case 'site-delete': h.onDeleteSite?.(val); break;
    case 'site-edit': h.onEditSite?.(val); break;
    case 'site-open': h.onFeature?.(`site-open:${val}`); break;
    case 'site-detail': h.onFeature?.(`site-detail:${val}`); break;
    case 'site-multi': h.onFeature?.('site-multi'); break;
    case 'live-open': h.onFeature?.(`live-open:${val}`); break;
    case 'live-edit': h.onEditLive?.(val); break;
    case 'live-delete': h.onDeleteLive?.(val); break;
    case 'live-ua': h.onFeature?.('live-ua'); break;
    case 'import-json': h.onImport?.(); break;
    case 'import-py': h.onImport?.(); break;
    case 'import-pkg': h.onImport?.(); break;
    case 'import-zip': h.onImport?.(); break;
    case 'import-live-url': h.onFeature?.('import-live-url'); break;
    case 'import-live-file': h.onImport?.(); break;
    case 'sub-history': h.onFeature?.('sub-history'); break;
    case 'merge-export': h.onMergeExport?.(); break;
    case 'kazumi-import': h.onFeature?.('kazumi-import'); break;
    case 'audit': h.onAudit?.(); break;
    case 'audit-copy': h.onFeature?.('audit-copy'); break;
    case 'audit-export': h.onFeature?.('audit-export'); break;
    case 'remember-window': h.onRememberWindowSize?.(); break;
    case 'reset-window': h.onResetWindowSize?.(); break;
    case 'buffer': h.onFeature?.('buffer'); break;
    case 'cache-limit': h.onFeature?.('cache-limit'); break;
    case 'clear-cache': h.onClearCache?.(); break;
    case 'stream-cache-info': h.onStreamCacheInfo?.(); break;
    case 'aspect': h.onFeature?.('aspect'); break;
    case 'default-player': h.onFeature?.('default-player'); break;
    case 'third-party-player': h.onPickPlayer?.(); break;
    case 'magnet-dir': h.onPickMagnetDir?.(); break;
    case 'open-download-dir': h.onOpenDownloadDir?.(); break;
    case 'download-mpv-ext': h.onDownloadMpvExt?.(); break;
    case 'play-diagnosis': h.onFeature?.('play-diagnosis'); break;
    case 'spider-debug': h.onFeature?.('spider-debug'); break;
    case 'migrate-legacy': h.onFeature?.('migrate-legacy'); break;
    case 'v342-upstream-full':
    case 'v343-upstream-atoms':
    case 'v344-upstream-structure':
    case 'v345-upstream-calls': h.onFeature?.(name); break;
    case 'v346-settings-error': h.onFeature?.(name); break;
    default: break;
  }
}
