/**
 * TV 沉浸界面：对齐上游 lib/ui/immersive/immersive_home_page.dart
 * 的「大屏海报轮播 + 横图卡片横向货架」布局，带遥控器焦点高亮。
 * 本项目不内置任何影视源，数据全部来自使用者订阅。
 */
import { icons } from '../components/icons';
import { relayImageUrl, type Vod, type VodCategory, type VodList } from '../api';

export function escapeHtml(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

export interface ImmersiveHandlers {
  openDetail: (id: string, title: string) => void;
  onPickSource: () => void;
  onPushPlay?: () => void;
  onCategory: (typeId: string) => void;
}

/** 顶部大屏轮播（hero）：取前几部有封面的影片做横向焦点卡片。 */
function renderHero(items: Vod[]): string {
  const heroes = items.filter((v) => v.cover).slice(0, 5);
  if (!heroes.length) return '';
  return `
    <section class="im-hero">
      <div class="im-hero__track">
        ${heroes
          .map(
            (v, i) => `
            <button class="im-hero__card ${i === 0 ? 'is-focused' : ''}" data-id="${escapeHtml(v.id)}" data-title="${escapeHtml(v.name)}">
              <img src="${escapeHtml(relayImageUrl(v.cover))}" alt="" onerror="this.style.visibility='hidden'">
              <div class="im-hero__shade"></div>
              <div class="im-hero__meta">
                <div class="im-hero__title">${escapeHtml(v.name)}</div>
                <div class="im-hero__sub">${escapeHtml(v.year ?? '')} ${escapeHtml(v.source ?? '')}</div>
              </div>
            </button>`,
          )
          .join('')}
      </div>
    </section>`;
}

/** 横向货架：每个分类一行，卡片可横向滚动，遥控器方向键可达。 */
function renderShelf(title: string, items: Vod[], shelfIndex: number): string {
  if (!items.length) return '';
  return `
    <section class="im-shelf">
      <h2 class="im-shelf__title">${escapeHtml(title)}</h2>
      <div class="im-shelf__track">
        ${items
          .slice(0, 20)
          .map(
            (v, i) => `
            <button class="im-card ${shelfIndex === 0 && i === 0 ? 'is-focused' : ''}" data-id="${escapeHtml(v.id)}" data-title="${escapeHtml(v.name)}">
              <div class="im-card__cover">
                ${relayImageUrl(v.cover) ? `<img loading="lazy" src="${escapeHtml(relayImageUrl(v.cover))}" alt="" onerror="this.style.visibility='hidden'">` : ''}
                ${v.remarks ? `<span class="im-card__badge">${escapeHtml(v.remarks)}</span>` : ''}
              </div>
              <div class="im-card__title">${escapeHtml(v.name)}</div>
              <div class="im-card__sub">${escapeHtml(v.source ?? '')} ${escapeHtml(v.year ?? '')}</div>
            </button>`,
          )
          .join('')}
      </div>
    </section>`;
}

export function renderImmersiveHome(
  list: VodList,
  siteName: string,
  activeCategoryId: string | null,
  categories: VodCategory[],
  loading = false,
): string {
  const catName = categories.find((c) => c.id === activeCategoryId)?.name ?? '推荐';
  // 按分类名把列表拆成多个货架；无分类信息时全部归入「为你推荐」。
  const shelves: Array<{ title: string; items: Vod[] }> = [];
  if (list.list.length) {
    const grouped = new Map<string, Vod[]>();
    for (const v of list.list) {
      const key = v.typeName || v.source || '为你推荐';
      const arr = grouped.get(key) ?? [];
      arr.push(v);
      grouped.set(key, arr);
    }
    for (const [title, items] of grouped) {
      if (items.length >= 2) shelves.push({ title, items });
    }
    if (!shelves.length) shelves.push({ title: catName, items: list.list });
  }

  const chipsHtml = categories.length
    ? categories
        .map(
          (c) =>
            `<button class="im-chip ${c.id === activeCategoryId ? 'is-active' : ''}" data-category="${escapeHtml(c.id)}">${escapeHtml(c.name)}</button>`,
        )
        .join('')
    : '';

  return `
    <div class="page im-page" id="page-home">
      <div class="im-topbar">
        <button class="im-source" data-action="pick-source">
          <span class="im-source__dot"></span>${escapeHtml(siteName || '选择站点')}
        </button>
        <div class="im-topbar__spacer"></div>
        <button class="im-source" data-action="push-play" title="推送播放：粘贴视频直链">${icons.share}<span>推送</span></button>
        <div class="im-clock" id="im-clock"></div>
      </div>

      ${loading && !list.list.length ? renderImSkeleton() : ''}

      ${renderHero(list.list.slice(0, 8))}

      ${
        chipsHtml
          ? `<div class="im-chips">
              <button class="im-chip ${activeCategoryId === null ? 'is-active' : ''}" data-category="">全部</button>
              ${chipsHtml}
            </div>`
          : ''
      }

      ${shelves.map((s, i) => renderShelf(s.title, s.items, i)).join('')}

      ${
        !loading && !list.list.length
          ? '<div class="im-empty">尚无数据。请在「设置 → 订阅」导入你自己的 TVBox JSON，或在顶部选择站点。</div>'
          : ''
      }
    </div>`;
}

/**
 * 沉浸式外壳包裹：上游 ImmersiveShell 给功能/设置外的页面统一的大屏顶栏与聚光背景。
 * 内容页复用常规渲染函数（表单/列表在 TV 上仍是同一套），只换外壳与字号。
 */
export function wrapImmersive(content: string, label: string): string {
  return `
    <div class="im-page im-page--sub" id="page-${label}">
      <div class="im-topbar">
        <span class="im-source__dot"></span>
        <span class="im-topbar__label">${escapeHtml(label)}</span>
        <div class="im-topbar__spacer"></div>
        <div class="im-clock" id="im-clock"></div>
      </div>
      <div class="im-sub-body">${content}</div>
    </div>`;
}

/** 沉浸式追片页：上游 ImmersiveLibraryPage 用大标题 + 历史/收藏胶囊，窄屏改为两行避免溢出。 */
export function renderImmersiveLibrary(inner: string): string {
  return wrapImmersive(inner, '追片');
}

/** 沉浸式搜索页：上游 ImmersiveSearchPage 显示 32px 大标题与提示。 */
export function renderImmersiveSearch(inner: string): string {
  return wrapImmersive(inner, '搜索');
}

/** 沉浸式直播页：上游 ImmersiveLivePage 用大标题 + 频道网格。 */
export function renderImmersiveLive(inner: string): string {
  return wrapImmersive(inner, '直播');
}

function renderImSkeleton(): string {
  return `
    <div class="im-skeleton">
      <div class="im-skeleton__hero"></div>
      <div class="im-skeleton__row">
        ${Array.from({ length: 6 }, () => '<div class="im-skeleton__card"></div>').join('')}
      </div>
    </div>`;
}

/** 绑定沉浸首页交互：卡片/详情、分类、站点选择。焦点用事件委托，卡片可键盘/遥控器聚焦。 */
export function bindImmersive(root: HTMLElement, handlers: ImmersiveHandlers) {
  root.querySelectorAll<HTMLButtonElement>('[data-id]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.openDetail(btn.dataset.id ?? '', btn.dataset.title ?? ''));
  });
  root.querySelectorAll<HTMLButtonElement>('[data-category]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.onCategory(btn.dataset.category ?? ''));
  });
  root.querySelector('[data-action="pick-source"]')?.addEventListener('click', handlers.onPickSource);
  root.querySelector('[data-action="push-play"]')?.addEventListener('click', () => handlers.onPushPlay?.());

  // 焦点高亮：聚焦某卡片时移除兄弟卡片的 focused 类（遥控器/方向键体验）。
  root.querySelectorAll<HTMLButtonElement>('.im-card, .im-hero__card').forEach((card) => {
    card.addEventListener('focus', () => {
      root.querySelectorAll('.is-focused').forEach((el) => el.classList.remove('is-focused'));
      card.classList.add('is-focused');
    });
  });

  // 更新时间显示
  const clock = root.querySelector<HTMLElement>('#im-clock');
  if (clock) {
    const tick = () => {
      const d = new Date();
      clock.textContent = `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
    };
    tick();
    setInterval(tick, 30_000);
  }
}
