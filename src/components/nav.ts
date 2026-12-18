import { icons } from './icons';

export const tabs = [
  { key: 'home', label: '首页', icon: 'home' },
  { key: 'search', label: '搜索', icon: 'search' },
  { key: 'live', label: '直播', icon: 'live' },
  { key: 'library', label: '追剧', icon: 'library' },
  { key: 'features', label: '功能', icon: 'widgets' },
  { key: 'settings', label: '设置', icon: 'settings' },
] as const;

export type TabKey = (typeof tabs)[number]['key'];

export function renderNav(active: TabKey, onSelect: (key: TabKey) => void): string {
  const index = tabs.findIndex((t) => t.key === active);
  return `
    <div class="navbar-wrap">
      <nav class="navbar">
        <div class="navbar__indicator" style="transform: translateX(calc(${index} * 100% + ${index * 4}px))"></div>
        ${tabs
          .map(
            (t, i) => `
            <button class="nav-item ${i === index ? 'is-active' : ''}" data-tab="${t.key}">
              ${icons[t.icon]}<span>${t.label}</span>
            </button>`,
          )
          .join('')}
      </nav>
    </div>`;
}

export function bindNav(root: HTMLElement, onSelect: (key: TabKey) => void) {
  root.querySelectorAll<HTMLButtonElement>('[data-tab]').forEach((btn) => {
    btn.addEventListener('click', () => onSelect(btn.dataset.tab as TabKey));
  });
}
