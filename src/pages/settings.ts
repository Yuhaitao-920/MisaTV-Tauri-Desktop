/**
 * 设置页：1:1 对齐上游 lib/ui/pages/settings_page.dart
 * - 安卓端使用 Material 顶部 Tab（下划线指示器，可横向滚动），不是玻璃胶囊。
 * - 四个分页：内容与订阅 / 播放与外观 / 网盘与数据 / 安全与关于。
 * - 每个分页用可折叠 Section（订阅配置 / 站点 / 播放 / 外观 / 网盘 / 数据 / 安全）。
 */
import type { AppSettings } from '../api';
import { defaultSettings, openExternal } from '../api';
import { icons } from '../components/icons';
import avatarUrl from '../assets/avatar.png';

/** 桌面端版本号：与最新 Release tag 保持一致（CI 不注入版本，界面需显式给出）。 */
const APP_VERSION = 'v2.25';

export type SettingsPageKey = 'content' | 'play' | 'drive' | 'safety';

export interface SettingsHandlers {
  onImport?: () => void;
  onTheme?: () => void;
  onViewMode?: () => void;
  viewMode?: string;
  onBackupExport?: () => void;
  onBackupImport?: () => void;
  onLogExport?: () => void;
  onLogView?: () => void;
  onSiteCheck?: () => void;
  onTombstone?: () => void;
  onAbout?: () => void;
  onSetting?: (key: keyof AppSettings, value: boolean | string | number) => void;
  onFeature?: (feature: string) => void;
  siteCount?: number;
  usableSiteCount?: number;
  /** 摘要数据：与上游各 _Summary 组件一一对应（截图 1:1） */
  profileName?: string;          // 当前订阅配置名
  profileLazy?: boolean;
  profilePointCount?: number;    // 点播条数
  activeSiteName?: string;       // 当前站点显示名
  activeSiteKind?: string;       // 站点类型徽标（JAR / CMS）
  activeLiveName?: string;       // 当前直播源
  liveCount?: number;
  kazumiCount?: number;
  auditCount?: number;           // 可用源数（源审计 trailing）
  coolingCount?: number;         // 冷却中源数
  historyCount?: number;
  favoriteCount?: number;
  searchCount?: number;
  netdiskSummary?: string;       // 已登录网盘摘要
  webdavCount?: number;
  bossKeyLabel?: string;         // 老板键状态
  appVersion?: string;
  /** 当前分页，由 main.ts 保存/恢复 */
  page?: SettingsPageKey;
  onPage?: (page: SettingsPageKey) => void;
}

const PAGES: Array<{ key: SettingsPageKey; label: string; icon: string }> = [
  { key: 'content', label: '内容订阅', icon: 'library' },
  { key: 'play', label: '播放与外观', icon: 'play' },
  { key: 'drive', label: '网盘与数据', icon: 'cloud' },
  { key: 'safety', label: '安全与关于', icon: 'shield' },
];

function toggleRow(key: keyof AppSettings, label: string, on: boolean, hint = ''): string {
  return `
    <div class="setting-item setting-item--toggle" data-setting="${key}" data-type="bool">
      <span class="setting-item__label">${label}${hint ? `<small>${hint}</small>` : ''}</span>
      <span class="switch ${on ? 'is-on' : ''}"><span class="switch__knob"></span></span>
    </div>`;
}

function valueRow(key: keyof AppSettings, label: string, value: string, hint = ''): string {
  return `
    <div class="setting-item" data-setting="${key}" data-type="value">
      <span class="setting-item__label">${label}${hint ? `<small>${hint}</small>` : ''}</span>
      <span class="setting-item__value">${value} ›</span>
    </div>`;
}

function actionRow(action: string, label: string, value = '', hint = ''): string {
  return `
    <div class="setting-item" data-action="${action}">
      <span class="setting-item__label">${label}${hint ? `<small>${hint}</small>` : ''}</span>
      <span class="setting-item__value">${value || '›'}</span>
    </div>`;
}

/** 可折叠 Section：标题行点击展开/收起，对齐上游 _Section。
 *  截图 1:1：图标 + 标题 + 右侧(trailing + ⌄)，标题下一行灰色 summary。 */
function section(title: string, icon: string, trailing: string, body: string, open = false, summary = ''): string {
  return `
    <section class="set-section ${open ? 'is-open' : ''}">
      <button class="set-section__head" data-section-toggle>
        <span class="set-section__icon">${icons[icon as keyof typeof icons] ?? icons.settings}</span>
        <span class="set-section__text">
          <span class="set-section__title">${title}</span>
          ${summary ? `<span class="set-section__summary">${summary}</span>` : ''}
        </span>
        <span class="set-section__trail">${trailing}</span>
        <span class="set-section__arrow">${icons.chevron}</span>
      </button>
      <div class="set-section__body">${body}</div>
    </section>`;
}

/** 二级跳转行（截图网盘账户 / WebDAV：标题 + 副标题 + ›）。 */
function navRow(action: string, label: string, hint: string): string {
  return `
    <div class="set-nav-row" data-action="${action}">
      <span class="set-nav-row__text"><span class="set-nav-row__label">${label}</span><span class="set-nav-row__hint">${hint}</span></span>
      <span class="set-nav-row__arrow">›</span>
    </div>`;
}

export function renderSettings(settings?: AppSettings, theme = 'light', viewMode = 'phone', handlers: SettingsHandlers = {}): string {
  const s = settings ?? defaultSettings;
  const page = handlers.page ?? 'content';
  const siteCount = handlers.siteCount ?? 0;
  const usable = handlers.usableSiteCount ?? siteCount;
  const profileSummary = handlers.profileName
    ? `当前 ${handlers.profileName}${handlers.profileLazy ? '（未加载）' : ''} · ${handlers.profilePointCount ?? 0} 个点播 · 点击展开管理`
    : '还没有配置，点击展开导入订阅';
  const siteSummary = handlers.activeSiteName
    ? `当前 ${handlers.activeSiteName}${handlers.activeSiteKind ? ` · ${handlers.activeSiteKind}` : ''} · 点击展开切换`
    : '点击展开选择站点';
  const liveSummary = handlers.activeLiveName ? `当前 ${handlers.activeLiveName} · 点击展开切换` : '点击展开管理直播源';
  const dataSummary = `历史 ${handlers.historyCount ?? 0} · 收藏 ${handlers.favoriteCount ?? 0} · 搜索 ${handlers.searchCount ?? 0} · 点击展开清理`;

  const tabs = `
    <div class="set-tabs" id="set-tabs">
      ${PAGES.map((p) => `
        <button class="set-tab ${page === p.key ? 'is-active' : ''}" data-set-page="${p.key}">
          <span class="set-tab__icon">${icons[p.icon as keyof typeof icons] ?? icons.settings}</span>
          <span>${p.label}</span>
        </button>`).join('')}
    </div>`;

  let content = '';

  if (page === 'content') {
    // 截图①：订阅配置 / 站点 / Kazumi 规则 / 直播源 / 源审计 / 源健康
    content = `
      ${section('订阅配置', 'library', `${siteCount} 个`, `
        <div class="set-actions">
          <button class="btn-ghost" data-action="import">${icons.plus} 导入订阅</button>
          <button class="btn-ghost" data-action="tombstone">订阅历史 / 墓碑</button>
        </div>
      `, false, profileSummary)}
      ${section('站点', 'dns', `${usable} / ${siteCount} 可用`, `
        <div class="setting-item"><span class="setting-item__label">可用站点<small>首页顶部可切换</small></span><span class="setting-item__value">${usable} / ${siteCount}</span></div>
        ${actionRow('site-check', '切换 / 管理站点')}
      `, false, siteSummary)}
      ${section('Kazumi 规则', 'addCircle', `${handlers.kazumiCount ?? 0} 条`, `
        ${actionRow('feature:kazumi', '导入 Kazumi 规则', '从仓库 / 本地文件')}
        <div class="set-hint">还没有 Kazumi 规则时，可从仓库导入或选择本地文件。</div>
      `, false)}
      ${section('直播源', 'live', `${handlers.liveCount ?? 0} 条`, `
        ${actionRow('import-live', '导入直播 TXT / M3U')}
        ${actionRow('page:live', '管理直播源')}
      `, false, liveSummary)}
      ${section('源审计', 'search', `${handlers.auditCount ?? usable} 个可用源`, `
        ${actionRow('site-check', '开始源审计')}
        <div class="set-hint">批量访问每个源的主页，检查条目 / 分类 / 耗时；结果可复制或导出。</div>
      `, false, '批量访问每个源的主页，检查条目 / 分类 / 耗时；结果可复制或导出')}
      ${section('源健康', 'heart', `${handlers.coolingCount ?? 0} 个冷却中`, `
        ${actionRow('site-check', '查看冷却源 / 手动恢复')}
        <div class="set-hint">连接失败的源按 15 分钟 / 2 小时 / 24 小时依次冷却；可手动恢复。</div>
      `, false, '连接失败的源按 15 分钟 / 2 小时 / 24 小时依次冷却；可手动恢复')}
    `;
  } else if (page === 'play') {
    // 截图②：外观 / 界面与首页 / 播放行为 / 缓冲与缓存 / 画面与播放器 / 下载与网盘 / 协同与媒体
    const themeLabel = { light: '跟随系统', dark: '深色' }[theme] ?? '跟随系统';
    content = `
      ${section('外观', 'tune', themeLabel, `
        ${actionRow('theme', '主题模式', themeLabel)}
        ${valueRow('accentIndex', '主题色', `第 ${s.accentIndex ?? 1} / 5 种`)}
        ${valueRow('homeColumns', '首页列数', `${s.homeColumns} 列`)}
        ${actionRow('view-mode', '浏览方式', viewMode === 'immersive' ? '沉浸观影' : '标准布局')}
      `, false, `主题色 ● 第 ${s.accentIndex ?? 1} / 5 种 · 横条标准 · 常驻 · 点击展开`)}
      ${section('界面与首页', 'widgets', s.immersiveMode ? '沉浸观影' : '标准布局', `
        ${toggleRow('immersiveMode', '沉浸观影模式', s.immersiveMode)}
        ${toggleRow('immersiveSubtitleCycle', '台词轮换', s.immersiveSubtitleCycle ?? true)}
        ${valueRow('immersiveLineWrap', '每行', '自动')}
      `, false, `沉浸观影：${s.immersiveMode ? '开' : '关'} · 台词轮换：开 · 每行 自动`)}
      ${section('播放行为', 'play', `连播 ${s.autoPlay ? '开' : '关'} · 换线 关`, `
        ${toggleRow('autoPlay', '自动连播', s.autoPlay)}
        ${toggleRow('autoLineSwitch', '自动换线', s.autoLineSwitch ?? false)}
        ${toggleRow('progressMemory', '进度记忆', s.progressMemory)}
        ${toggleRow('incognito', '无痕模式', s.incognito ?? false)}
        ${toggleRow('adSkip', '去广告', s.adSkip ?? false)}
      `, false, `自动连播${s.autoPlay ? '开启' : '关闭'} · 自动换线关闭 · 进度记忆${s.progressMemory ? '开启' : '关闭'} · 无痕${s.incognito ? '开启' : '关闭'} · 去广告关闭 · 点击展开`)}
      ${section('缓冲与缓存', 'speed', '不缓存', `
        ${valueRow('bufferMinSec', '起播预缓冲', '1.0s')}
        ${valueRow('bufferMaxSec', '最大预缓冲', '15s')}
        ${toggleRow('edgeCache', '边播缓存', s.edgeCache ?? false)}
      `, false, '预缓冲 1.0s · 最大 15s · 缓存 关')}
      ${section('画面与播放器', 'tune', '适应（保持比例）', `
        ${valueRow('aspectRatio', '画面比例', s.aspectRatio)}
        ${valueRow('player', '播放器内核', 'Yaoplayer-Atmos')}
      `, false, '适应（保持比例） · Yaoplayer-Atmos')}
      ${section('下载与网盘', 'cloud', '只用 aria2', `
        ${actionRow('feature:download', '下载器设置')}
        <div class="set-hint">迅雷云盘：未登录 · 下载 0 个 · 磁力目录：默认</div>
      `, false, '迅雷云盘：未登录 · 下载 0 个 · 磁力目录：默认')}
      ${section('协同与媒体', 'group', '', `
        ${actionRow('page:media', '媒体库', 'Emby / Jellyfin · 本地视频')}
        ${actionRow('page:downloads', '下载管理', '下载记录 / 边播缓存')}
        ${actionRow('page:sync', '多端同步', 'WebDAV / 局域网 / 一起看')}
      `, false)}
    `;
  } else if (page === 'drive') {
    // 截图③：网盘账户(›) / WebDAV(›) / 数据(折叠)
    content = `
      <div class="set-group">
        ${navRow('feature:netdisk', '网盘账户', handlers.netdiskSummary ?? '夸克网盘 / 百度网盘 未登录')}
        ${navRow('page:dav', 'WebDAV', `${handlers.webdavCount ?? 0} 个服务器`)}
      </div>
      ${section('数据', 'download', '', `
        ${actionRow('backup-export', '备份导出')}
        ${actionRow('backup-import', '备份导入')}
        ${actionRow('log-view', '运行日志查看', '最近日志')}
        ${actionRow('log-export', '导出运行日志', '按天保存 · 保留 7 天')}
      `, false, dataSummary)}
    `;
  } else {
    // 截图④：隐私与快捷键 / 关于（头像 + 版本 + 免责声明 + 检查更新 + 官网/群组）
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
        ${actionRow('about', '检查更新', `当前 ${handlers.appVersion ?? APP_VERSION} · 有新版本会显示更新内容`)}
        <div class="set-actions">
          <button class="btn-ghost" data-action="official-site">官方网站</button>
          <button class="btn-ghost" data-action="official-group">官方群组</button>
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
        ${page === 'content' ? `<button class="btn-primary" data-action="import">${icons.plus} 导入源</button>` : ''}
      </div>
      ${tabs}
      <div class="set-body" id="set-body">${content}</div>
      <div class="set-foot">设置实时保存于本机，重启后保持。</div>
    </div>`;
}

export function bindSettings(root: HTMLElement, handlers: SettingsHandlers = {}) {
  // 分页切换
  root.querySelectorAll<HTMLButtonElement>('[data-set-page]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.onPage?.(btn.dataset.setPage as SettingsPageKey));
  });

  // Section 折叠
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
  action('about', handlers.onAbout);
  action('official-site', () => void openExternal('https://www.misatv.app').catch(() => {}));
  action('official-group', () => void openExternal('https://t.me/misatv').catch(() => {}));

  // 功能入口：交给 main.ts 打开对应弹窗
  root.querySelectorAll<HTMLElement>('[data-action^="feature:"]').forEach((el) => {
    el.addEventListener('click', () => handlers.onFeature?.((el.dataset.action ?? '').slice('feature:'.length)));
  });
  // 二级独立页入口：dav / media / downloads / sync（对齐上游设置页的 Navigator.push）
  root.querySelectorAll<HTMLElement>('[data-action^="page:"]').forEach((el) => {
    el.addEventListener('click', () => handlers.onFeature?.(`page:${(el.dataset.action ?? '').slice('page:'.length)}`));
  });

  root.querySelectorAll<HTMLElement>('[data-setting]').forEach((row) => {
    row.addEventListener('click', () => {
      const key = row.dataset.setting as keyof AppSettings;
      const type = row.dataset.type;
      if (type === 'bool') {
        const sw = row.querySelector<HTMLElement>('.switch');
        const on = !sw?.classList.contains('is-on');
        sw?.classList.toggle('is-on', on);
        handlers.onSetting?.(key, on);
      } else {
        handlers.onSetting?.(key, '');
      }
    });
  });
}
