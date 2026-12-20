import { icons } from '../components/icons';
import { relayImageUrl } from '../api';
import avatarUrl from '../assets/avatar.png';
import type { Vod, VodCategory } from '../api';

export function escapeHtml(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

/** 海报 HTML：走 /img 中继；加载失败时隐藏破图，露出底层首字占位（对齐上游 errorBuilder）。 */
export function coverHtml(cover: string | null | undefined, title: string, lazy = true): string {
  const ph = `<div class="poster__placeholder">${escapeHtml((title || '?').slice(0, 1))}</div>`;
  const src = relayImageUrl(cover);
  if (!src) return ph;
  const lazyAttr = lazy ? ' loading="lazy"' : '';
  return `${ph}<img class="poster__img"${lazyAttr} src="${escapeHtml(src)}" alt="" onerror="this.style.display='none'">`;
}

/** 上游 movie_quotes.dart 的离线兜底台词；点标题即可搜索片名。 */
const movieQuotes: Array<{ line: string; title: string; keyword: string }> = [
  { line: '你的心脏不会呐喊吗', title: '海贼王', keyword: '海贼王' },
  { line: '人的梦想是不会结束的', title: '海贼王', keyword: '海贼王' },
  { line: '生活就像一盒巧克力，你永远不知道下一颗是什么味道', title: '阿甘正传', keyword: '阿甘正传' },
  { line: '希望是美好的，也许是人间至善，而美好的事物永不消逝', title: '肖申克的救赎', keyword: '肖申克的救赎' },
  { line: '有些鸟儿是关不住的，它们的每一片羽毛都闪耀着自由的光辉', title: '肖申克的救赎', keyword: '肖申克的救赎' },
  { line: '做人如果没有梦想，跟咸鱼有什么分别', title: '少林足球', keyword: '少林足球' },
  { line: '我命由我不由天', title: '哪吒之魔童降世', keyword: '哪吒之魔童降世' },
  { line: '这世上只有一种病，穷病', title: '我不是药神', keyword: '我不是药神' },
  { line: '人生就是不断地放下，但最痛心的是，没来得及好好道别', title: '少年派的奇幻漂流', keyword: '少年派的奇幻漂流' },
  { line: '我不知道将去何方，但我已在路上', title: '千与千寻', keyword: '千与千寻' },
  { line: '真正的死亡是世界上再没有一个人记得你', title: '寻梦环游记', keyword: '寻梦环游记' },
  { line: '不要让别人告诉你，你不能做什么', title: '当幸福来敲门', keyword: '当幸福来敲门' },
  { line: '我们笑着说再见，却深知再见遥遥无期', title: '海上钢琴师', keyword: '海上钢琴师' },
  { line: '不抛弃，不放弃', title: '士兵突击', keyword: '士兵突击' },
  { line: '出来混，迟早要还的', title: '无间道', keyword: '无间道' },
  { line: '不要温和地走进那个良夜', title: '星际穿越', keyword: '星际穿越' },
];

const quoteTimers = new WeakMap<HTMLElement, number>();

export interface HomeRenderState {
  /** 当前选中的站点名；不传则回退到 siteNames[0]。 */
  activeSiteName?: string;
  /** 当前选中的分类 id；null / 空串 = 上游的「推荐」。 */
  activeCategoryId?: string | null;
  loading?: boolean;
  /** 缓存已秒开、正在后台静默刷新：显示轻量「正在更新…」条（用户要求保留加载提示）。 */
  updating?: boolean;
  /** 是否显示台词轮换头部，对齐上游 showMovieQuotes。 */
  showQuote?: boolean;
  /** 档案名（默认「本地优先 · 无账号 · 无遥测」）。 */
  profileName?: string;
  /** 当前分类是否有筛选项；无则筛选按钮置灰。 */
  hasFilters?: boolean;
  /** 上游 _PageBar：当前页 / 总页数 / 是否还有下一页。 */
  page?: number;
  pageCount?: number;
  hasMore?: boolean;
  /** 上游 _Header：命中过滤规则被隐藏的条数。 */
  hiddenCount?: number;
  /** 加载失败原因（对齐上游 EmptyState「加载失败」+ 重试 / 切换站点）。 */
  loadError?: string;
  /** 分类下钻路径（上游 _folders），非空时显示「返回」条。 */
  folderPath?: string[];
}

export function renderHome(
  vods: Vod[],
  categories: VodCategory[],
  siteNames: string[],
  state: HomeRenderState = {},
): string {
  const loading = state.loading ?? false;
  const showQuote = state.showQuote ?? true;
  const siteName = state.activeSiteName || siteNames[0] || '未选择站点';
  const siteCount = siteNames.length;
  const profileName = state.profileName || '本地优先 · 无账号 · 无遥测';

  // 上游 _CategoryBar 永远先给「推荐」，再列站点返回的 classes。
  const chips: VodCategory[] = [
    { id: '', name: '推荐' },
    ...categories.filter((c) => c.id !== '' && c.name !== '推荐'),
  ];
  const activeCat = state.activeCategoryId ?? '';
  const activeCatName = chips.find((c) => c.id === activeCat)?.name ?? '推荐';
  const page = state.page ?? 1;
  const pageCount = state.pageCount ?? 1;
  const hasMore = state.hasMore ?? false;
  const hidden = state.hiddenCount ?? 0;
  const folderPath = state.folderPath ?? [];
  const loadError = state.loadError ?? '';

  return `
    <div class="page page--home" id="page-home">
      ${
        showQuote
          ? `<div class="home-header" data-quote-index="0">
        <img class="home-header__avatar" src="${avatarUrl}" alt="MisaTV" />
        <div class="home-header__body">
          <button class="home-header__quote" data-quote-search title="点击搜索这部电影">
            ${escapeHtml(movieQuotes[0].line)}——《${escapeHtml(movieQuotes[0].title)}》
          </button>
          <div class="home-header__profile">${escapeHtml(profileName)}</div>
        </div>
        <button class="icon-btn home-header__import" data-action="push-play" title="推送播放：粘贴视频直链立即播放">${icons.share}</button>
        <button class="icon-btn home-header__import" data-action="add-source" title="导入配置">${icons.addCircle}</button>
      </div>`
          : ''
      }

      <div class="site-row">
        <button class="site-pill" data-action="site-manager" title="切换站点 / 管理订阅">
          ${icons.dns}<span>${escapeHtml(siteName)}</span>${icons.unfold}
        </button>
        ${hidden ? `<span class="site-filtered">${icons.shield}<span>已过滤 ${hidden} 条</span></span>` : ''}
        <span class="site-count">${siteCount} 个可用站点</span>
        <button class="home-search" data-action="home-search" title="搜索">
          ${icons.search}<span>搜索「${escapeHtml(siteName)}」</span>
        </button>
        ${
          showQuote
            ? ''
            : `<button class="icon-btn" data-action="add-source" title="导入配置">${icons.addCircle}</button>`
        }
      </div>

      <div class="category-bar">
        <div class="chips">
          ${chips
            .map(
              (c) =>
                `<button class="chip ${c.id === activeCat ? 'is-active' : ''}" data-category="${escapeHtml(c.id)}">${escapeHtml(c.name)}</button>`,
            )
            .join('')}
        </div>
        <button class="filter-chip ${state.hasFilters === false ? 'is-disabled' : ''}" data-action="filter">
          ${icons.filter}<span>筛选</span>
        </button>
      </div>

      ${
        state.updating
          ? `<div class="updating-row">
               <span class="updating-row__spin">${icons.refresh}</span>
               <span>正在更新「${escapeHtml(siteName)}」的最新内容...</span>
             </div>`
          : ''
      }

      ${
        folderPath.length
          ? `<div class="folder-bar">
               <button class="folder-bar__back" data-action="folder-back">${icons.back}<span>返回分类</span></button>
               <span class="folder-bar__path">${escapeHtml(folderPath.join(' / '))}</span>
             </div>`
          : ''
      }

      ${
        loadError
          ? `<div class="empty empty--guide">
               <div class="empty__icon">${icons.dns}</div>
               <div class="empty__title">加载失败</div>
               <div class="empty__msg">${escapeHtml(loadError)}</div>
               <div class="empty__actions">
                 <button class="btn-primary" data-action="retry">重试</button>
                 <button class="btn-ghost" data-action="site-manager">切换站点</button>
               </div>
             </div>`
          : ''
      }

      ${
        loading
          ? `<div class="loading-banner">正在加载「${escapeHtml(siteName)}」…</div>
             <div class="poster-grid poster-grid--skeleton">
               ${Array.from({ length: 12 }, () => '<div class="poster-skeleton"></div>').join('')}
             </div>`
          : vods.length
            ? `<div class="poster-grid">
               ${vods
                 .map(
                   (m) => `
                    <button class="poster" data-id="${escapeHtml(m.id)}" data-title="${escapeHtml(m.name)}">
                      <div class="poster__cover">
                        ${coverHtml(m.cover, m.name)}
                        <span class="poster__shade"></span>
                        ${m.year ? `<span class="poster__year">${escapeHtml(m.year)}</span>` : ''}
                        ${m.remarks ? `<span class="poster__badge">${escapeHtml(m.remarks)}</span>` : ''}
                      </div>
                      <div class="poster__title">${escapeHtml(m.name)}</div>
                    </button>`,
                 )
                 .join('')}
             </div>`
            : `<div class="empty empty--guide">
                 <div class="empty__icon">${icons.dns}</div>
                 <div class="empty__title">${escapeHtml(activeCatName)}</div>
                 <div class="empty__msg">这个站点暂时没有内容，换一个站点或分类看看</div>
               </div>`
      }

      ${
        !loading && vods.length && activeCat
          ? `<div class="page-bar">
               <button class="page-bar__btn" data-page="prev" ${page <= 1 ? 'disabled' : ''}>${icons.back}<span>上一页</span></button>
               <span class="page-bar__label">${page}${pageCount ? ` / ${pageCount}` : ''}</span>
               <button class="page-bar__btn" data-page="next" ${!hasMore ? 'disabled' : ''}><span>下一页</span>${icons.chevron}</button>
             </div>`
          : ''
      }
      <button class="back-to-top" data-action="back-to-top" title="回到顶部">↑</button>
    </div>`;
}

export interface HomeHandlers {
  openDetail: (id: string, title: string) => void;
  openImport: () => void;
  onPushPlay?: () => void;
  onCategory: (typeId: string) => void;
  onSiteManager?: () => void;
  onQuoteSearch?: (keyword: string) => void;
  onHomeSearch?: () => void;
  onFilter?: () => void;
  onPage?: (delta: number) => void;
  onRetry?: () => void;
  onFolderBack?: () => void;
}

export function bindHome(root: HTMLElement, handlers: HomeHandlers) {
  const oldTimer = quoteTimers.get(root);
  if (oldTimer) window.clearInterval(oldTimer);

  const quoteBtn = root.querySelector<HTMLButtonElement>('[data-quote-search]');
  if (quoteBtn) {
    let index = 0;
    const tick = () => {
      index = (index + 1) % movieQuotes.length;
      const q = movieQuotes[index];
      quoteBtn.innerHTML = `${escapeHtml(q.line)}——《${escapeHtml(q.title)}》`;
      quoteBtn.dataset.keyword = q.keyword;
    };
    quoteBtn.dataset.keyword = movieQuotes[0].keyword;
    quoteBtn.addEventListener('click', () => handlers.onQuoteSearch?.(quoteBtn.dataset.keyword ?? ''));
    quoteTimers.set(root, window.setInterval(tick, 12_000));
  }

  root.querySelectorAll<HTMLButtonElement>('[data-category]').forEach((btn) => {
    btn.addEventListener('click', () => {
      root.querySelectorAll('[data-category]').forEach((b) => b.classList.remove('is-active'));
      btn.classList.add('is-active');
      handlers.onCategory(btn.dataset.category ?? '');
    });
  });
  root.querySelectorAll<HTMLButtonElement>('[data-title]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.openDetail(btn.dataset.id ?? '', btn.dataset.title ?? ''));
  });
  root.querySelectorAll<HTMLButtonElement>('[data-action="push-play"]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.onPushPlay?.());
  });
  root.querySelectorAll<HTMLButtonElement>('[data-action="add-source"]').forEach((btn) => {
    btn.addEventListener('click', handlers.openImport);
  });
  root.querySelectorAll<HTMLButtonElement>('[data-action="site-manager"]').forEach((btn) => {
    btn.addEventListener('click', () => (handlers.onSiteManager ?? handlers.openImport)());
  });
  root.querySelector('[data-action="home-search"]')?.addEventListener('click', () => handlers.onHomeSearch?.());
  root.querySelector('[data-action="filter"]')?.addEventListener('click', () => handlers.onFilter?.());
  root.querySelector('[data-action="retry"]')?.addEventListener('click', () => handlers.onRetry?.());
  root.querySelector('[data-action="folder-back"]')?.addEventListener('click', () => handlers.onFolderBack?.());
  root.querySelectorAll<HTMLButtonElement>('[data-page]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.onPage?.(btn.dataset.page === 'next' ? 1 : -1));
  });
  // 回到顶部：滚动超过一屏才显示
  const backTop = root.querySelector<HTMLElement>('[data-action="back-to-top"]');
  if (backTop) {
    const sync = () => backTop.classList.toggle('is-visible', (root as HTMLElement).scrollTop > 400);
    root.addEventListener('scroll', sync, { passive: true });
    sync();
    backTop.addEventListener('click', () => (root as HTMLElement).scrollTo({ top: 0, behavior: 'smooth' }));
  }
}
