/**
 * TV 沉浸界面：1:1 对齐上游 lib/ui/immersive/ 系列页面视觉契约。
 * - ImmersiveMetrics / ImmersiveTokens：由后端 immersive_metrics_handle 提供数值，
 *   这里同步为 CSS 变量，宽屏启用左侧 rail（76/232）、gutter 56、圆角 8/10/8/16。
 * - ImmersiveHero：单张全宽背景 + 左侧/上下遮罩 + 底部左对齐 DesignedTitle +
 *   简介（720 宽、3 行）+ 主操作按钮 + 左右箭头 + 8 秒自动轮播。
 * - ImmersiveCard / ImmersiveWideCard / ImmersiveShelf：168 竖卡、296 横卡、
 *   3px 焦点环、封面 1.06 内缩放、左上 badge、底部进度条、左右翻页箭头。
 * 本项目不内置任何影视源，数据全部来自使用者订阅。
 */
import { icons } from '../components/icons';
import { relayImageUrl, immersiveMetricsHandle, type Vod, type VodCategory, type VodList } from '../api';
import { directionOf, focusMemorySync, gridMove, moveTvRow } from '../immersive-focus';
import { v348TintFromImage, v348UpstreamResumeText } from '../v348-immersive-logic';
import { focusFirstRailItem } from '../immersive-rail';
import { invalidateTraversalData, moveTvPosterColumn, tvFocusBounds } from '../v354-tv-focus';

export function escapeHtml(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

export interface ImmersiveHandlers {
  openDetail: (id: string, title: string) => void;
  onPickSource: () => void;
  onPushPlay?: () => void;
  onCategory: (typeId: string) => void;
}

/** 简介：上游 ImmersiveHeroItem.description 取 vod.content，清洗 HTML 与换行。 */
function heroDescription(v: Vod): string {
  const raw = v.content ?? '';
  return raw.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim();
}

/** 元信息行：year · tagline（上游 heroTagline：题材 · 地区）。 */
function heroMetadata(v: Vod): string {
  const tagline = [v.typeName, v.area].filter(Boolean).join(' · ') || (v.remarks ?? '');
  return [v.year, tagline].filter(Boolean).join('  ·  ');
}

/** 单张全宽 Hero 轮播（对齐上游 ImmersiveHero + DesignedTitle + _HeroInfoColumn）。 */
function renderHero(items: Vod[]): string {
  const heroes = items.filter((v) => v.cover || v.name).slice(0, 5);
  if (!heroes.length) return '';
  return `
    <section class="im-hero" id="im-hero" data-index="0" aria-label="主推轮播">
      <div class="im-hero__viewport">
        <div class="im-hero__pages">
          ${heroes
            .map((v, i) => {
              const cover = relayImageUrl(v.cover);
              const desc = heroDescription(v);
              const meta = heroMetadata(v);
              // 对齐上游 immersive_detail.dart「上次看到 …」精确模板（仅在有续看进度时显示）。
              let resumeTitle = '查看详情';
              try {
                const raw = localStorage.getItem('misatv.resumeMs:' + v.id);
                if (raw !== null && Number.isFinite(Number(raw))) {
                  resumeTitle = v348UpstreamResumeText(v.name, Number(raw));
                }
              } catch { /* ignore */ }
              return `
            <div class="im-hero__page ${i === 0 ? 'is-active' : ''}" data-id="${escapeHtml(v.id)}" data-title="${escapeHtml(v.name)}">
              <div class="im-hero__backdrop">
                ${cover ? `<img src="${escapeHtml(cover)}" alt="" onerror="this.style.visibility='hidden'">` : ''}
              </div>
              <div class="im-hero__scrim-left"></div>
              <div class="im-hero__scrim-vertical"></div>
              <div class="im-hero__info" data-id="${escapeHtml(v.id)}" data-title="${escapeHtml(v.name)}">
                <div class="im-hero__overline">${escapeHtml(meta)}</div>
                <h1 class="im-hero__title">${escapeHtml(v.name)}</h1>
                ${desc ? `<p class="im-hero__desc">${escapeHtml(desc)}</p>` : ''}
                <div class="im-hero__actions">
                  <button class="im-action im-action--primary" data-hero-open="${escapeHtml(v.id)}" data-title="${escapeHtml(v.name)}" title="${escapeHtml(resumeTitle)}">
                    ${icons.play}<span>查看详情</span>
                  </button>
                  <button class="im-action" data-hero-search="${escapeHtml(v.name)}">
                    ${icons.search}<span>搜索片源</span>
                  </button>
                </div>
              </div>
            </div>`;
            })
            .join('')}
        </div>
      </div>
      <div class="im-hero__controls">
        <div class="im-hero__dots">
          ${heroes.map((_, i) => `<button class="im-hero__dot ${i === 0 ? 'is-active' : ''}" data-hero-go="${i}" aria-label="第 ${i + 1} 部"></button>`).join('')}
        </div>
        <button class="im-hero__arrow" data-hero-step="-1" title="上一部" aria-label="上一部">${icons.back}</button>
        <button class="im-hero__arrow" data-hero-step="1" title="下一部" aria-label="下一部">${icons.chevron}</button>
      </div>
    </section>`;
}

/** 横向货架：对齐上游 ImmersiveShelf（标题 22 w700 + 12 间距 + 16 卡片间距 + 左右翻页箭头）。 */
function renderShelf(title: string, items: Vod[], shelfIndex: number, wide = false): string {
  if (!items.length) return '';
  const cls = wide ? 'im-card im-card--wide' : 'im-card';
  return `
    <section class="im-shelf" data-shelf="${shelfIndex}">
      <div class="im-shelf__head">
        <h2 class="im-shelf__title">${escapeHtml(title)}</h2>
        <div class="im-shelf__arrows">
          <button class="im-shelf__arrow" data-shelf-step="-1" title="向左翻页" aria-label="向左翻页">${icons.back}</button>
          <button class="im-shelf__arrow" data-shelf-step="1" title="向右翻页" aria-label="向右翻页">${icons.chevron}</button>
        </div>
      </div>
      <div class="im-shelf__track">
        ${items
          .slice(0, 24)
          .map(
            (v, i) => `
            <button class="${cls} ${shelfIndex === 0 && i === 0 ? 'is-focused' : ''}" data-id="${escapeHtml(v.id)}" data-title="${escapeHtml(v.name)}">
              <div class="im-card__frame">
                <div class="im-card__cover">
                  ${relayImageUrl(v.cover) ? `<img loading="lazy" src="${escapeHtml(relayImageUrl(v.cover))}" alt="" onerror="this.style.visibility='hidden'">` : `<span class="im-card__ph">${escapeHtml((v.name || '?').slice(0, 1))}</span>`}
                  <span class="im-card__focus-mark">${icons.play}</span>
                </div>
                ${v.remarks ? `<span class="im-card__badge">${escapeHtml(v.remarks)}</span>` : ''}
                ${wide ? `<div class="im-card__wide-meta"><span class="im-card__wide-title">${escapeHtml(v.name)}</span><span class="im-card__wide-sub">${escapeHtml(v.source ?? '')} ${escapeHtml(v.year ?? '')}</span></div>` : ''}
              </div>
              ${wide ? '' : `<div class="im-card__title">${escapeHtml(v.name)}</div>
              <div class="im-card__sub">${escapeHtml(v.source ?? '')} ${escapeHtml(v.year ?? '')}</div>`}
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

  // 上游分类胶囊：radiusButton 8、padding 18×11、宽屏可单行滚动。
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
      ${
        loading && !list.list.length
          ? renderImSkeleton()
          : `${renderHero(list.list.slice(0, 8))}
      <div class="im-toolbar">
        <button class="im-chip im-chip--site" data-action="pick-source">
          <span class="im-source__dot"></span>${escapeHtml(siteName || '选择站点')}
        </button>
        <button class="im-chip im-chip--push" data-action="push-play" title="推送播放：粘贴视频直链">${icons.share}<span>推送</span></button>
      </div>
      ${
        chipsHtml
          ? `<div class="im-chips">
              <button class="im-chip ${activeCategoryId === null || activeCategoryId === '' ? 'is-active' : ''}" data-category="">全部</button>
              ${chipsHtml}
            </div>`
          : ''
      }
      ${shelves.map((s, i) => renderShelf(s.title, s.items, i)).join('')}`
      }

      ${
        !loading && !list.list.length
          ? '<div class="im-empty">尚无数据。请在「设置 → 订阅」导入你自己的 TVBox JSON，或在导航中选择站点。</div>'
          : ''
      }
    </div>`;
}

/**
 * 沉浸式子页外壳：上游 useRail 时没有顶栏，内容区顶部只留 contentTop（28）呼吸空间。
 * 保留拖拽条 im-drag 以沿用桌面窗口拖拽；窄屏（useRail=0）显示紧凑顶栏。
 */
export function wrapImmersive(content: string, label: string): string {
  return `
    <div class="im-page im-page--sub" id="page-${label}">
      <div class="im-drag" aria-hidden="true"></div>
      <div class="im-sub-body">${content}</div>
    </div>`;
}

/** 沉浸式追片页：上游 ImmersiveLibraryPage 用大标题 + 历史/收藏胶囊。 */
export function renderImmersiveLibrary(inner: string): string {
  return wrapImmersive(inner, '追片');
}

/** 沉浸式搜索页：上游 ImmersiveSearchPage 显示大标题与提示。 */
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

/** Hero 8 秒自动轮播（上游 _startTimer），悬停或交互时暂停；箭头/圆点切换。 */
function bindHero(root: HTMLElement): () => void {
  const hero = root.querySelector<HTMLElement>('#im-hero');
  if (!hero) return () => {};
  const pages = Array.from(hero.querySelectorAll<HTMLElement>('.im-hero__page'));
  const track = hero.querySelector<HTMLElement>('.im-hero__pages');
  const dots = Array.from(hero.querySelectorAll<HTMLElement>('.im-hero__dot'));
  if (!pages.length || !track) return () => {};

  let index = 0;
  let hover = false;
  let interacting = false;
  // 对齐上游 TitleTint / BackdropTintCache：从横图取色，交给标题区做配色。
  const applyTint = (page: HTMLElement) => {
    const img = page.querySelector<HTMLImageElement>('.im-hero__backdrop img');
    const title = page.querySelector<HTMLElement>('.im-hero__title');
    if (!title) return;
    const run = () => {
      if (!img || !img.complete || !img.naturalWidth) return;
      void v348TintFromImage(img).then((tint) => {
        if (!tint) {
          title.removeAttribute('data-tint');
          title.style.removeProperty('--im-title-tint');
          return;
        }
        title.style.setProperty('--im-title-tint', tint.css);
        title.setAttribute('data-tint', tint.css);
      });
    };
    if (img && !img.complete) img.addEventListener('load', run, { once: true });
    else run();
  };
  const show = (next: number, animateMs: number) => {
    index = Math.max(0, Math.min(pages.length - 1, next));
    track.style.transitionDuration = `${animateMs}ms`;
    track.style.transform = `translate3d(-${index * 100}%, 0, 0)`;
    pages.forEach((p, i) => p.classList.toggle('is-active', i === index));
    dots.forEach((d, i) => d.classList.toggle('is-active', i === index));
    applyTint(pages[index]);
  };
  applyTint(pages[0]);
  const step = (dir: number) => show(index + dir, 450);
  const timer = window.setInterval(() => {
    if (hover || interacting || pages.length < 2) return;
    show((index + 1) % pages.length, 650);
  }, 8000);

  const onEnter = () => { hover = true; };
  const onLeave = () => { hover = false; };
  const onFocusIn = () => { interacting = true; };
  const onFocusOut = (e: FocusEvent) => {
    if (!hero.contains(e.relatedTarget as Node | null)) interacting = false;
  };
  const onClick = (e: MouseEvent) => {
    const el = (e.target as HTMLElement).closest<HTMLElement>('[data-hero-step],[data-hero-go]');
    if (el) {
      if (el.dataset.heroStep) step(Number(el.dataset.heroStep));
      else if (el.dataset.heroGo !== undefined) show(Number(el.dataset.heroGo), 450);
      return;
    }
    // 点击主/次操作按钮由外层委托处理；这里只同步焦点状态。
  };

  hero.addEventListener('mouseenter', onEnter);
  hero.addEventListener('mouseleave', onLeave);
  hero.addEventListener('focusin', onFocusIn);
  hero.addEventListener('focusout', onFocusOut);
  hero.addEventListener('click', onClick);

  return () => {
    window.clearInterval(timer);
    hero.removeEventListener('mouseenter', onEnter);
    hero.removeEventListener('mouseleave', onLeave);
    hero.removeEventListener('focusin', onFocusIn);
    hero.removeEventListener('focusout', onFocusOut);
    hero.removeEventListener('click', onClick);
  };
}

/** 绑定沉浸首页交互：卡片/详情、Hero 操作、分类、货架翻页、焦点高亮。 */
export function bindImmersive(root: HTMLElement, handlers: ImmersiveHandlers) {
  const unbindHero = bindHero(root);

  root.querySelectorAll<HTMLButtonElement>('[data-id]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.openDetail(btn.dataset.id ?? '', btn.dataset.title ?? ''));
  });
  root.querySelectorAll<HTMLButtonElement>('[data-hero-open]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      handlers.openDetail(btn.dataset.heroOpen ?? '', btn.dataset.title ?? '');
    });
  });
  root.querySelectorAll<HTMLButtonElement>('[data-hero-search]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      const q = btn.dataset.heroSearch ?? '';
      if (q) {
        try { localStorage.setItem('misatv.pendingSearch', q); } catch { /* ignore */ }
        handlers.onCategory('__search__');
      }
    });
  });
  root.querySelectorAll<HTMLButtonElement>('[data-category]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.onCategory(btn.dataset.category ?? ''));
  });
  root.querySelector('[data-action="pick-source"]')?.addEventListener('click', handlers.onPickSource);
  root.querySelector('[data-action="push-play"]')?.addEventListener('click', () => handlers.onPushPlay?.());

  // 货架箭头：每次翻 82% 视口，420ms easeOutCubic（对齐上游 ImmersiveShelf._page）。
  root.querySelectorAll<HTMLElement>('.im-shelf').forEach((shelf) => {
    const track = shelf.querySelector<HTMLElement>('.im-shelf__track');
    if (!track) return;
    shelf.querySelectorAll<HTMLButtonElement>('[data-shelf-step]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const dir = Number(btn.dataset.shelfStep ?? '1');
        track.scrollBy({ left: dir * track.clientWidth * 0.82, behavior: 'smooth' });
      });
    });
  });

  // 焦点高亮：聚焦某卡片时移除兄弟卡片的 focused 类（遥控器/方向键体验）。
  root.querySelectorAll<HTMLButtonElement>('.im-card').forEach((card) => {
    card.addEventListener('focus', () => {
      root.querySelectorAll('.im-card.is-focused').forEach((el) => el.classList.remove('is-focused'));
      card.classList.add('is-focused');
    });
  });

  // 对齐上游 GridNavigator + FocusMemory + moveTvRow + #115 moveTvPosterColumn：
  // 左右键只在同一个海报网格的当前行内横移，行尾也消费按键；首列按左返回侧栏；
  // 上下越界时只用已布局节点按几何相邻行跨货架移动，并失效旧遍历数据。
  root.addEventListener('keydown', (e: KeyboardEvent) => {
    const dir = directionOf(e.key);
    if (!dir) return;
    const active = document.activeElement as HTMLElement | null;
    const card = active?.closest<HTMLElement>('.im-card');
    if (!card) return;
    const track = card.closest<HTMLElement>('.im-shelf__track');
    if (!track) return;
    if (dir === 'left' || dir === 'right') {
      if (moveTvPosterColumn(root, e.key, { onLeftEdge: () => focusFirstRailItem(root) })) {
        e.preventDefault();
        return;
      }
    }
    const cards = Array.from(track.querySelectorAll<HTMLElement>('.im-card'));
    const idx = cards.indexOf(card);
    if (idx < 0) return;
    const firstRect = cards[0].getBoundingClientRect();
    const gap = 16;
    const cols = Math.max(1, Math.round((track.clientWidth + gap) / ((firstRect.width || 168) + gap)));
    const next = gridMove(idx, dir, cards.length, cols);
    let target: HTMLElement | null = next === null ? null : cards[next];
    if (!target && (dir === 'up' || dir === 'down')) {
      // 上游 tvFocusBounds：过滤切页和滚动时未完成布局的卡片。
      const all = Array.from(root.querySelectorAll<HTMLElement>('.im-card'))
        .filter((el) => tvFocusBounds(el) !== null);
      const rects = all.map((el) => {
        const r = el.getBoundingClientRect();
        return { id: el.dataset.id || '', x: r.x, y: r.y, h: r.height };
      });
      const across = moveTvRow(rects, card.dataset.id || '', dir === 'down');
      if (across) target = all.find((el) => el.dataset.id === across) ?? null;
      if (target) invalidateTraversalData(target);
    }
    if (!target) {
      // 行尾/上下边界同样消费按键，避免默认遍历跳到其他行或翻页按钮。
      e.preventDefault();
      return;
    }
    e.preventDefault();
    target.focus();
    target.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    focusMemorySync(cards.map((c) => c.dataset.id || ''), target.dataset.id || null, cards[0]?.dataset.id || null);
  });

  // 对齐上游 ImmersiveMetrics：按窗口尺寸同步断点与焦点设计令牌。
  void applyImmersiveMetrics(root);
  if (root.dataset.imMetricsBound !== '1') {
    root.dataset.imMetricsBound = '1';
    let resizeTimer = 0;
    window.addEventListener('resize', () => {
      window.clearTimeout(resizeTimer);
      resizeTimer = window.setTimeout(() => void applyImmersiveMetrics(root), 160);
    });
  }
  // 重绘时释放旧 Hero 轮播定时器。
  const prev = (root as HTMLElement & { __imUnbindHero?: () => void }).__imUnbindHero;
  prev?.();
  (root as HTMLElement & { __imUnbindHero?: () => void }).__imUnbindHero = unbindHero;
}

/**
 * 按上游 ImmersiveMetrics / ImmersiveTokens 同步沉浸页的断点与焦点 CSS 变量。
 * 桌面窗口尺寸变化时防抖重算，避免硬编码宽度与上游大屏布局漂移。
 */
export async function applyImmersiveMetrics(root: HTMLElement): Promise<void> {
  const rect = root.getBoundingClientRect();
  const width = Math.max(320, rect.width || window.innerWidth);
  const height = Math.max(320, rect.height || window.innerHeight);
  const [m, t] = await Promise.all([
    immersiveMetricsHandle({ action: 'metrics', width, height, topPadding: 0, sidePadding: 0 }),
    immersiveMetricsHandle({ action: 'tokens' }),
  ]);
  const colors = (t.colors ?? {}) as Record<string, string>;
  const font = (t.font ?? {}) as Record<string, number>;
  const radius = (t.radius ?? {}) as Record<string, number>;
  const focus = (t.focus ?? {}) as Record<string, number>;
  const vars: Record<string, string> = {
    '--im-gutter': `${m.gutter ?? 56}px`,
    '--im-chrome-gutter': `${m.chromeGutter ?? 28}px`,
    '--im-wide-gutter': `${m.wideGutter ?? 64}px`,
    '--im-content-left': `${m.contentLeft ?? 76}px`,
    '--im-content-top': `${m.contentTop ?? 28}px`,
    '--im-hero-inset': `${m.heroInset ?? 56}px`,
    '--im-hero-bottom': `${m.heroBottom ?? 40}px`,
    '--im-hero-height': `${m.heroHeight ?? 420}px`,
    '--im-hero-title-size': `${Number(m.heroTitleSize ?? 58) * Number(m.heroTitleScale ?? 1)}px`,
    '--im-rail-width': `${m.railCollapsedWidth ?? 76}px`,
    '--im-rail-expanded-width': `${m.railExpandedWidth ?? 232}px`,
    '--im-shelf-card-width': `${m.shelfCardWidth ?? 168}px`,
    '--im-landscape-card-width': `${m.landscapeCardWidth ?? 296}px`,
    '--im-live-tile-width': `${m.liveTileWidth ?? 232}px`,
    '--im-poster-max-extent': `${m.posterMaxExtent ?? 210}px`,
    '--im-card-extent': `${m.cardExtent ?? 400}px`,
    '--im-canvas': colors.canvas ?? '#101216',
    '--im-surface1': colors.surface1 ?? '#191C22',
    '--im-surface2': colors.surface2 ?? '#252932',
    '--im-stroke': colors.stroke ?? 'rgba(255,255,255,0.10)',
    '--im-stroke-strong': colors.strokeStrong ?? 'rgba(255,255,255,0.22)',
    '--im-scrim-bottom': colors.scrimBottom ?? 'rgba(0,0,0,0.92)',
    '--im-hero-scrim-left': colors.heroScrimLeft ?? 'rgba(16,18,22,0.95)',
    '--im-font-h1': `${font.h1 ?? 40}px`,
    '--im-font-h2': `${font.h2 ?? 28}px`,
    '--im-font-h3': `${font.h3 ?? 22}px`,
    '--im-font-body': `${font.body ?? 16}px`,
    '--im-font-label': `${font.label ?? 15}px`,
    '--im-font-caption': `${font.caption ?? 13}px`,
    '--im-r-card': `${radius.card ?? 8}px`,
    '--im-r-wide-card': `${radius.wideCard ?? 10}px`,
    '--im-r-button': `${radius.button ?? 8}px`,
    '--im-r-sheet': `${radius.sheet ?? 16}px`,
    '--im-focus-ring-width': `${focus.ringWidth ?? 3}px`,
    '--im-focus-scale-card': String(focus.scaleCard ?? 1.08),
    '--im-focus-duration': `${focus.focusDurationMs ?? 145}ms`,
  };
  const target = document.documentElement;
  for (const [k, v] of Object.entries(vars)) target.style.setProperty(k, v);
  target.dataset.imCompact = m.compact ? '1' : '0';
  target.dataset.imUseRail = m.useRail ? '1' : '0';
}
