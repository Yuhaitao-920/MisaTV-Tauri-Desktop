import { icons } from './icons';

export const tabs = [
  { key: 'home', label: '首页', icon: 'home' },
  { key: 'search', label: '搜索', icon: 'search' },
  { key: 'live', label: '直播', icon: 'live' },
  { key: 'library', label: '追片', icon: 'library' },
  { key: 'features', label: '功能', icon: 'widgets' },
  { key: 'settings', label: '设置', icon: 'settings' },
] as const;

export type TabKey = (typeof tabs)[number]['key'];

/**
 * 普通模式导航：对齐上游 lib/ui/shell/app_shell.dart。
 * - 6 个 Tab 与上游 _items 顺序一致；桌面快捷键 Ctrl+1..6
 * - 侧栏（left/right）顶部 72px Brand（29px play_circle_filled_rounded + MisaTV titleLarge w800）
 * - 滑动指示条：底栏顶部 24×2 横条，侧栏整槽 primary@0.10 + 左侧 3×18 竖条
 * - 首次渲染创建 DOM，切 Tab 只更新 is-active / --nav-index，不重建导航
 */
export function renderNav(active: TabKey, _onSelect?: (key: TabKey) => void): string {
  const index = Math.max(0, tabs.findIndex((t) => t.key === active));
  return `
    <div class="navbar-wrap">
      <nav class="navbar">
        <div class="navbar__brand" aria-hidden="true">
          <svg class="navbar__brand-icon" viewBox="0 0 24 24" fill="currentColor"><path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2Zm-2 14.5v-9l7 4.5-7 4.5Z"/></svg>
          <span>MisaTV</span>
        </div>
        <div class="navbar__indicator" style="--nav-index: ${index}"></div>
        <div class="navbar__items">
          ${tabs
            .map(
              (t, i) => `
            <button class="nav-item ${i === index ? 'is-active' : ''}" data-tab="${t.key}" title="${t.label}  Ctrl+${i + 1}">
              <span class="nav-item__icon">${icons[t.icon]}</span>
              <span class="nav-item__label">${t.label}</span>
            </button>`,
            )
            .join('')}
        </div>
      </nav>
    </div>`;
}

export function bindNav(root: HTMLElement, onSelect: (key: TabKey) => void) {
  root.querySelectorAll<HTMLButtonElement>('[data-tab]').forEach((btn) => {
    btn.addEventListener('click', () => onSelect(btn.dataset.tab as TabKey));
  });
}

/** 切 Tab 只同步选中态与指示器位置，不重建 DOM（对齐上游 IndexedStack + _indicator.animateTo）。 */
export function updateNavActive(root: HTMLElement, active: TabKey): void {
  const idx = Math.max(0, tabs.findIndex((t) => t.key === active));
  root.querySelectorAll<HTMLElement>('[data-tab]').forEach((btn) => {
    btn.classList.toggle('is-active', btn.dataset.tab === active);
  });
  const indicator = root.querySelector<HTMLElement>('.navbar__indicator');
  if (indicator) indicator.style.setProperty('--nav-index', String(idx));
}
