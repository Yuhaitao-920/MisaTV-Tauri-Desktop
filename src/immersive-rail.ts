/**
 * 沉浸观影左侧导航栏：1:1 对齐上游 lib/ui/immersive/immersive_rail.dart。
 * 收起 76 / 展开 232，220ms easeOutCubic；Brand 38×38 + 徽章；
 * 6 个 Tab（第 4 项后分隔线），底部时钟与「退出沉浸观影」按钮。
 * 展开时覆盖在内容之上，内容区始终按收起态预留宽度，避免整页跳动。
 */
import { icons } from './components/icons';
import { tabs, type TabKey } from './components/nav';

const railIcons: Record<TabKey, string> = {
  home: icons.home,
  search: icons.search,
  live: icons.live,
  library: icons.library,
  features: icons.widgets,
  settings: icons.settings,
};

export function renderImmersiveRail(active: TabKey): string {
  const idx = tabs.findIndex((t) => t.key === active);
  return `
    <aside class="im-rail" id="im-rail" data-expanded="0" aria-label="沉浸观影导航">
      <div class="im-rail__inner">
        <div class="im-rail__brand" title="MisaTV 沉浸观影">
          <span class="im-rail__logo">${icons.play}</span>
          <span class="im-rail__brand-text">MisaTV</span>
          <span class="im-rail__badge">沉浸观影</span>
        </div>
        <div class="im-rail__list">
          ${tabs
            .map(
              (t, i) => `
            ${i === 4 ? '<div class="im-rail__divider"></div>' : ''}
            <button class="im-rail__item ${i === idx ? 'is-active' : ''}" data-tab="${t.key}" title="${t.label}" aria-current="${i === idx ? 'page' : 'false'}">
              <span class="im-rail__icon">${railIcons[t.key]}</span>
              <span class="im-rail__label">${t.label}</span>
            </button>`,
            )
            .join('')}
        </div>
        <div class="im-rail__foot">
          <div class="im-rail__clock" id="im-clock"></div>
          <button class="im-rail__exit" data-action="exit-immersive" title="退出沉浸观影" aria-label="退出沉浸观影">
            ${icons.fullscreenExit}
          </button>
        </div>
      </div>
    </aside>`;
}

export function updateImmersiveRailActive(root: HTMLElement, active: TabKey): void {
  root.querySelectorAll<HTMLButtonElement>('.im-rail__item').forEach((btn) => {
    const sel = btn.dataset.tab === active;
    btn.classList.toggle('is-active', sel);
    btn.setAttribute('aria-current', sel ? 'page' : 'false');
  });
}

/**
 * 上游 `ImmersiveShell` 的 `_returnToRail`：海报网格首列按左键时把焦点交回侧栏当前 Tab。
 * 对齐 #115 `moveTvPosterColumn(..., onLeftEdge: _returnToRail)`。
 */
export function focusFirstRailItem(root?: ParentNode): boolean {
  const scope = root ?? document;
  const active = scope.querySelector<HTMLButtonElement>('#im-rail .im-rail__item.is-active')
    ?? scope.querySelector<HTMLButtonElement>('#im-rail .im-rail__item');
  if (!active) return false;
  active.focus();
  active.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  return true;
}

/** 绑定 rail 展开/收起与 Tab 切换；返回解绑函数（容器重建时调用）。 */
export function bindImmersiveRail(
  root: HTMLElement,
  onSelect: (key: TabKey) => void,
  onExit: () => void,
): () => void {
  const rail = root.querySelector<HTMLElement>('#im-rail');
  if (!rail) return () => {};

  let leaveTimer = 0;
  const expand = () => {
    window.clearTimeout(leaveTimer);
    rail.dataset.expanded = '1';
  };
  const collapse = () => {
    window.clearTimeout(leaveTimer);
    rail.dataset.expanded = '0';
  };
  const scheduleCollapse = () => {
    window.clearTimeout(leaveTimer);
    // 上游 _chromeLeave = 260ms：悬停是「看一眼就走」，离开后留一点余量防抖。
    leaveTimer = window.setTimeout(collapse, 260);
  };

  const onEnter = () => expand();
  const onLeave = () => scheduleCollapse();
  const onFocusIn = () => expand();
  const onFocusOut = (e: FocusEvent) => {
    if (!rail.contains(e.relatedTarget as Node | null)) scheduleCollapse();
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.key === 'ArrowLeft') {
      if (rail.dataset.expanded === '1') {
        collapse();
        e.preventDefault();
      }
    } else if (e.key === 'ArrowRight') {
      expand();
      e.preventDefault();
    }
  };
  const onClick = (e: MouseEvent) => {
    const target = (e.target as HTMLElement).closest<HTMLElement>('button');
    if (!target) return;
    if (target.dataset.action === 'exit-immersive') {
      onExit();
      return;
    }
    const key = target.dataset.tab as TabKey | undefined;
    if (key) onSelect(key);
  };

  rail.addEventListener('mouseenter', onEnter);
  rail.addEventListener('mouseleave', onLeave);
  rail.addEventListener('focusin', onFocusIn);
  rail.addEventListener('focusout', onFocusOut);
  rail.addEventListener('keydown', onKey);
  rail.addEventListener('click', onClick);

  const tick = () => {
    const clock = rail.querySelector<HTMLElement>('#im-clock');
    if (clock) {
      const d = new Date();
      clock.textContent = `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
    }
  };
  tick();
  const timer = window.setInterval(tick, 30_000);

  return () => {
    window.clearTimeout(leaveTimer);
    window.clearInterval(timer);
    rail.removeEventListener('mouseenter', onEnter);
    rail.removeEventListener('mouseleave', onLeave);
    rail.removeEventListener('focusin', onFocusIn);
    rail.removeEventListener('focusout', onFocusOut);
    rail.removeEventListener('keydown', onKey);
    rail.removeEventListener('click', onClick);
  };
}
