/**
 * 设置页：1:1 对齐上游 lib/ui/pages/settings_page.dart
 * - 安卓端使用 Material 顶部 Tab（下划线指示器，可横向滚动），不是玻璃胶囊。
 * - 四个分页：内容与订阅 / 播放与外观 / 网盘与数据 / 安全与关于。
 * - 每个分页用可折叠 Section（订阅配置 / 站点 / 播放 / 外观 / 网盘 / 数据 / 安全）。
 */
import type { AppSettings } from '../api';
import { defaultSettings } from '../api';
import { icons } from '../components/icons';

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
  /** 当前分页，由 main.ts 保存/恢复 */
  page?: SettingsPageKey;
  onPage?: (page: SettingsPageKey) => void;
}

const PAGES: Array<{ key: SettingsPageKey; label: string; icon: string }> = [
  { key: 'content', label: '内容与订阅', icon: 'library' },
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

/** 可折叠 Section：标题行点击展开/收起，对齐上游 _Section。 */
function section(title: string, icon: string, trailing: string, body: string, open = false): string {
  return `
    <section class="set-section ${open ? 'is-open' : ''}">
      <button class="set-section__head" data-section-toggle>
        <span class="set-section__icon">${icons[icon as keyof typeof icons] ?? icons.settings}</span>
        <span class="set-section__title">${title}</span>
        <span class="set-section__trail">${trailing}</span>
        <span class="set-section__arrow">${icons.chevron}</span>
      </button>
      <div class="set-section__body">${body}</div>
    </section>`;
}

export function renderSettings(settings?: AppSettings, theme = 'light', viewMode = 'phone', handlers: SettingsHandlers = {}): string {
  const s = settings ?? defaultSettings;
  const page = handlers.page ?? 'content';
  const siteCount = handlers.siteCount ?? 0;
  const usable = handlers.usableSiteCount ?? siteCount;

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
    content = `
      ${section('订阅配置', 'library', `${siteCount} 个`, `
        <div class="set-actions">
          <button class="btn-ghost" data-action="import">${icons.plus} 导入订阅</button>
          <button class="btn-ghost" data-action="site-check">站点体检</button>
          <button class="btn-ghost" data-action="tombstone">订阅历史 / 墓碑</button>
        </div>
        ${siteCount ? `<div class="setting-item"><span class="setting-item__label">已导入订阅</span><span class="setting-item__value">${siteCount} 份</span></div>` : `<div class="set-hint">还没有配置，导入 TVBox JSON 订阅开始使用。</div>`}
      `, true)}
      ${section('站点', 'dns', `${usable} / ${siteCount} 可用`, `
        <div class="setting-item"><span class="setting-item__label">可用站点<small>首页顶部可切换</small></span><span class="setting-item__value">${usable} / ${siteCount}</span></div>
        ${actionRow('site-check', '切换 / 管理站点')}
      `, false)}
      ${section('直播源', 'live', '', `
        <div class="setting-item"><span class="setting-item__label">直播订阅</span><span class="setting-item__value">›</span></div>
        ${actionRow('import-live', '导入直播 TXT / M3U')}
      `, false)}
      ${section('内容过滤', 'shield', '', `
        ${actionRow('feature:filter-words', '屏蔽词管理')}
        <div class="set-hint">命中屏蔽词的内容不会出现在首页与搜索结果。</div>
      `, false)}
    `;
  } else if (page === 'play') {
    content = `
      ${section('播放', 'play', '', `
        ${valueRow('player', '播放器', s.player)}
        ${toggleRow('progressMemory', '进度记忆', s.progressMemory)}
        ${toggleRow('autoPlay', '自动连播', s.autoPlay)}
        ${valueRow('defaultRate', '默认倍速', `${s.defaultRate.toFixed(2).replace(/0$/, '')}×`)}
        ${valueRow('aspectRatio', '画面比例', s.aspectRatio)}
        ${toggleRow('danmakuEnabled', '弹幕', s.danmakuEnabled)}
        ${valueRow('danmakuSize', '弹幕字号', `${Math.round(s.danmakuSize * 100)}%`)}
        ${valueRow('danmakuOpacity', '弹幕透明度', `${Math.round(s.danmakuOpacity * 100)}%`)}
      `, true)}
      ${section('外观', 'tune', '', `
        ${actionRow('theme', '主题', { light: '浅色', dark: '深色', system: '跟随系统' }[theme] ?? '深色')}
        ${actionRow('view-mode', '界面样式', viewMode === 'immersive' ? 'TV 沉浸' : '手机')}
        ${valueRow('homeColumns', '首页列数', `${s.homeColumns} 列`)}
        ${toggleRow('immersiveMode', '沉浸观影模式', s.immersiveMode, '播放时隐藏状态栏')}
      `, true)}
    `;
  } else if (page === 'drive') {
    content = `
      ${section('网盘', 'cloud', '', `
        ${actionRow('feature:netdisk', '扫码登录 / Cookie 导入')}
        <div class="set-hint">夸克 / 百度 / UC 等需在应用内扫码登录后才能取流。</div>
      `, true)}
      ${section('WebDAV', 'dns', '', `
        ${actionRow('page:dav', 'WebDAV 服务器浏览', '目录 / 播放')}
        ${actionRow('feature:webdav', '临时浏览（输入地址）')}
      `, false)}
      ${section('协同与媒体', 'group', '', `
        ${actionRow('page:media', '媒体库', 'Emby / Jellyfin · 本地视频')}
        ${actionRow('page:downloads', '下载管理', '下载记录 / 边播缓存')}
        ${actionRow('page:sync', '多端同步', 'WebDAV / 局域网 / 一起看')}
      `, false)}
      ${section('数据', 'download', '', `
        ${actionRow('backup-export', '备份导出')}
        ${actionRow('backup-import', '备份导入')}
        ${actionRow('log-view', '运行日志查看', '最近日志')}
        ${actionRow('log-export', '导出运行日志', '按天保存 · 保留 7 天')}
      `, true)}
      ${section('下载与取流', 'speed', '', `
        ${actionRow('feature:bt', 'BT 磁力解析 / Range 探测')}
        ${actionRow('feature:relay', '本机中继说明')}
        ${actionRow('feature:spider', '蜘蛛运行时与加固壳')}
      `, false)}
    `;
  } else {
    content = `
      ${section('安全', 'shield', '', `
        <div class="setting-item"><span class="setting-item__label">内容过滤（R18 屏蔽）</span><span class="switch is-on"><span class="switch__knob"></span></span></div>
        ${actionRow('feature:filter-words', '屏蔽词管理')}
      `, true)}
      ${section('关于', 'info', '', `
        ${actionRow('about', '关于与免责声明')}
        <div class="set-hint">MisaTV · 本地播放器与信息聚合客户端。无账号、无遥测，数据只保存在本机。</div>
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
