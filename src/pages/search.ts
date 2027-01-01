import { icons } from '../components/icons';
import { searchVods, type Vod } from '../api';
import { coverHtml, escapeHtml } from './home';
import { listen } from '@tauri-apps/api/event';
import {
  rankSearchResults, applyClarityFilter, clarityOfItem, CLARITY_LABELS,
  type ClarityFilter,
} from '../matching-rules';
import {
  parseSearchQuery, hasSearchFilters, searchFilterSummary, acceptsSearchResult,
} from '../search-query';
import { SearchRound, isSearchCancelled } from '../search-round';
import { buildPinyinIndex } from '../pinyin-match';
import { upstreamV347Copy } from '../v347-page-interaction';
import { renderUpstreamCopy } from '../v339-upstream-ui';
import { v338CopyOf } from '../v338-upstream-copy';
import { variantsFor, variantIdentity, variantSourceLabel, variantSubtitle } from '../source-variants';
import { openSearchSitePickerDialog } from '../v336-panels';

/** 全局搜索轮次：新搜索、离开搜索页都会作废旧轮次，避免旧请求回填污染与 JVM 积压。 */
export const activeSearchRound = new SearchRound();

/** 后端每完成一个站点广播一次增量结果与进度（对齐上游 search_page.dart 流式上屏）。 */
interface SearchSitePayload {
  keyword: string;
  key: string;
  name: string;
  ok: boolean;
  error: string;
  done: number;
  total: number;
  vods: Vod[];
}
let searchSiteSink: ((p: SearchSitePayload) => void) | null = null;
let searchSiteListenerBound = false;
function ensureSearchSiteListener(): void {
  if (searchSiteListenerBound) return;
  searchSiteListenerBound = true;
  void listen<SearchSitePayload>('search-site-result', (ev) => {
    const sink = searchSiteSink;
    if (sink) sink(ev.payload);
  }).catch(() => { /* 预览环境无 Tauri */ });
}

export interface SearchSuggestionSource {
  title: string;
  kind: 'history' | 'favorite';
}

/** 搜索页渲染：对齐上游 search_page.dart。
 *  26px 大标题、搜索框、本地联想（历史/收藏）、最近搜索 chip、空态引导。 */
export function renderSearch(
  history: string[] = [],
  siteCount = 0,
  localSources: SearchSuggestionSource[] = [],
): string {
  return `
    <div class="page" id="page-search">
      <div class="search-head">
        <div class="search-head__title">搜索</div>
        <div class="search-head__hint">${siteCount > 0 ? `同时搜索 ${siteCount} 个站点` : '导入订阅后开始搜索'}</div>
        <button class="link-btn" data-search-help title="查看搜索语法">查看搜索语法</button>
        <button class="link-btn" data-search-sites title="选择搜索站点">选择搜索站点</button>
      </div>
      <div class="search-field">
        ${icons.search}
        <input id="search-input" type="search" placeholder="搜索电影、剧集、动漫…；@ 指定站点，year:/type:/area: 过滤，-词 排除" autocomplete="off" />
        <button class="search-field__clear" id="search-clear" title="清空" aria-label="清空">✕</button>
      </div>
      <div class="search-suggest" id="search-suggest" style="display:none"></div>
      <details class="v338-upstream-search-hint" style="margin:0 24px 8px;font-size:12px;opacity:.75">
        <summary style="cursor:pointer">上游搜索提示与口径（v3.38）</summary>
        <div style="padding:6px 0;display:grid;gap:3px">${v338CopyOf('ui/pages/search_page.dart').map((t) => `<div>${escapeHtml(t)}</div>`).join('')}</div>
      </details>
      <script type="application/json" id="search-local-sources">${JSON.stringify(localSources).replace(/</g, '\\u003c')}</script>
      ${
        history.length
          ? `<div class="search-recent">
        <div class="section-title section-title--row"><span>最近搜索</span><button class="link-btn" data-clear-history>清空</button></div>
        <div class="search-recent__chips">
          ${history.slice(0, 12).map((h) => `<button class="chip chip--soft" data-history="${escapeHtml(h)}">${escapeHtml(h)}</button>`).join('')}
        </div>
      </div>`
          : ''
      }
      <div id="search-results">
        <div class="empty empty--guide">
          <div class="empty__icon">${icons.search}</div>
          <div class="empty__title">一次搜索所有站点</div>
          <div class="empty__msg">输入关键词，结果会随着各站点返回实时出现</div>
        </div>
      </div>
    </div>`;
}

export interface SearchHandlers {
  openDetail: (vod: Vod) => void;
  onSearch: (keyword: string) => void;
  onClearHistory: () => void;
  /** 内容过滤：搜索结果渲染前按屏蔽词剔除（对齐上游 search_page.dart _visibleItems）。 */
  filterVods?: (list: Vod[]) => Vod[];
}

/** 结果封面卡（对齐上游 PosterCard：封面 + 角标 + 来源 + 同名多源变体标记）。 */
function resultCard(v: Vod, variantsCount = 1, clarity: ClarityFilter = 'all'): string {
  const meta = [v.year, v.area].filter(Boolean).map((x) => escapeHtml(String(x))).join(' · ');
  const clarityBadge = clarity !== 'all' && clarity !== 'unknown'
    ? `<span class="poster__clarity">${CLARITY_LABELS[clarity]}</span>` : '';
  return `
    <button class="poster" data-id="${escapeHtml(v.id)}" data-title="${escapeHtml(v.name)}" data-name="${escapeHtml(v.name)}" style="text-align:left">
      <div class="poster__cover">
        ${coverHtml(v.cover, v.name)}
        <span class="poster__badge">${escapeHtml(v.source ?? (v.remarks || '源'))}</span>
        ${clarityBadge}
        ${variantsCount > 1 ? `<span class="poster__variants">${variantsCount} 源</span>` : ''}
      </div>
      <div class="poster__title">${escapeHtml(v.name)}</div>
      <div class="poster__sub">${meta || escapeHtml(v.remarks ?? '')}</div>
    </button>`;
}

export function bindSearch(root: HTMLElement, handlers: SearchHandlers) {
  const input = root.querySelector<HTMLInputElement>('#search-input');
  const results = root.querySelector<HTMLElement>('#search-results')!;
  root.querySelector<HTMLElement>('[data-search-help]')?.addEventListener('click', () => {
    const el = document.createElement('div');
    el.className = 'overlay';
    el.innerHTML = `<div class="dialog">
      <h2>查看搜索语法</h2>
      <p>支持按站点、年份、类型、地区过滤与排除词，多条件以空格分隔：</p>
      <div class="set-mini-hint">${escapeHtml(upstreamV347Copy('year:2024　限定年份') || 'year:2024　限定年份')}<br>${escapeHtml(upstreamV347Copy('type:电影　限定类型') || 'type:电影　限定类型')}<br>${escapeHtml(upstreamV347Copy('area:大陆　限定地区') || 'area:大陆　限定地区')}<br>${escapeHtml(upstreamV347Copy('-预告　排除关键词') || '-预告　排除关键词')}<br>@站点名　只在指定站点搜索</div>
      <div class="dialog__actions"><button class="btn-primary" data-close>知道了</button></div>
    </div>`;
    document.body.appendChild(el);
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  });
  root.querySelector<HTMLElement>('[data-search-sites]')?.addEventListener('click', () => {
    openSearchSitePickerDialog([], {
      keyword: input?.value.trim() || '',
      onSearch: (kw) => { if (kw) handlers.onSearch(kw); },
    });
  });
  const clearBtn = root.querySelector<HTMLElement>('#search-clear');
  const suggestBox = root.querySelector<HTMLElement>('#search-suggest');
  let localSources: SearchSuggestionSource[] = [];
  try {
    const raw = root.querySelector<HTMLElement>('#search-local-sources')?.textContent ?? '[]';
    localSources = JSON.parse(raw) as SearchSuggestionSource[];
  } catch { /* 预览环境忽略 */ }

  // 本地联想：历史 / 收藏即时过滤（对齐上游 _localSuggestions）。
  const renderSuggest = () => {
    if (!suggestBox || !input) return;
    const q = input.value.trim().toLowerCase();
    if (!q || q.startsWith('@')) { suggestBox.style.display = 'none'; return; }
    // 拼音 / 首字母联想（对齐上游 tv_pinyin_keyboard.dart）：中文直接包含优先，
    // 纯 ASCII 输入额外走字音表匹配，例：dianying / dy / diany → 电影…
    const pinyinHits = /^[a-z0-9]+$/.test(q)
      ? new Set(buildPinyinIndex(localSources.map((s) => s.title)).matches(q))
      : new Set<string>();
    const hits = localSources
      .filter((s) => s.title.toLowerCase().includes(q) || pinyinHits.has(s.title))
      .slice(0, 8);
    if (!hits.length) { suggestBox.style.display = 'none'; return; }
    suggestBox.innerHTML = hits.map((s) => `
      <button class="suggest-row" data-suggest="${escapeHtml(s.title)}">
        <span class="suggest-row__icon">${s.kind === 'favorite' ? icons.heart : icons.history ?? icons.details}</span>
        <span class="suggest-row__title">${escapeHtml(s.title)}</span>
        <span class="suggest-row__kind">${s.kind === 'favorite' ? '收藏' : '最近观看'}</span>
      </button>`).join('');
    suggestBox.style.display = 'block';
    suggestBox.querySelectorAll<HTMLButtonElement>('[data-suggest]').forEach((b) =>
      b.addEventListener('click', () => {
        const kw = b.dataset.suggest ?? '';
        if (input) input.value = kw;
        suggestBox.style.display = 'none';
        syncClear();
        handlers.onSearch(kw);
        void run(kw);
      }),
    );
  };

  const syncClear = () => {
    clearBtn?.classList.toggle('is-visible', !!input?.value);
    renderSuggest();
  };
  input?.addEventListener('input', syncClear);
  syncClear();
  clearBtn?.addEventListener('click', () => {
    if (input) input.value = '';
    syncClear();
    input?.focus();
  });

  const run = async (keyword: string) => {
    if (!keyword) return;
    // 对齐上游 search_query.dart：结构化条件只做结果就地过滤，关键词清洗后再发给源站。
    const q = parseSearchQuery(keyword);
    if (!q.keyword) {
      results.innerHTML = '<div class="empty empty--guide"><div class="empty__title">请输入关键词</div><div class="empty__msg">年份 / 类型 / 地区 / 排除词需要与关键词一起使用</div></div>';
      return;
    }
    const round = activeSearchRound.begin();
    const summary = hasSearchFilters(q) ? searchFilterSummary(q) : '';
    if (input) input.value = keyword;
    syncClear();
    results.innerHTML = `<div class="empty"><span class="home-loading__spinner"></span>搜索中…<span id="search-progress-label" style="margin-left:8px;opacity:.7"></span>${summary ? `<div class="sub-hint" style="margin-top:8px">条件：${escapeHtml(summary)}</div>` : ''}
      <div style="margin-top:12px"><button class="btn-ghost" data-stop-search title="停止搜索并保留结果">停止搜索并保留结果</button></div></div>`;
    results.querySelector('[data-stop-search]')?.addEventListener('click', () => {
      activeSearchRound.stopAndKeepResults();
      // 对齐上游 search_page.dart：已经上屏的结果原样保留，只停止等待剩余源。
      if (!results.querySelector('#search-grid')) {
        results.innerHTML = `<div class="empty empty--guide"><div class="empty__title">已停止搜索</div><div class="empty__msg">已保留当前已返回的结果；可重新搜索或点击重试</div>
          <div style="margin-top:12px"><button class="btn-primary" data-retry-search>重试</button></div></div>`;
        results.querySelector('[data-retry-search]')?.addEventListener('click', () => void run(keyword));
      }
    });
    // 流式上屏（对齐上游 search_page.dart）：后端每完成一个站点就广播一次，
    // 这里先就地渲染增量结果与进度，整轮结束后再由权威去重排序结果接管。
    ensureSearchSiteListener();
    const received: Vod[] = [];
    let interimShown = false;
    let interimTimer: number | undefined;
    const showToastStopped = () => {
      const label = results.querySelector<HTMLElement>('#search-progress-label');
      if (label) label.textContent = '已停止 · 已保留当前结果';
    };
    const paintInterim = () => {
      if (!activeSearchRound.isCurrent(round)) return;
      const label = results.querySelector<HTMLElement>('#search-progress-label');
      if (!received.length) {
        if (label) label.textContent = '';
        return;
      }
      const seen = new Set<string>();
      const dedup = received.filter((v) => {
        const k = `${v.source ?? ''}|${v.id}`;
        if (seen.has(k)) return false;
        seen.add(k);
        return true;
      });
      const progress = label?.textContent ?? '';
      results.innerHTML = `<div class="section-title" style="flex-wrap:wrap;gap:10px"><span>正在搜索 · 已收到 ${dedup.length} 条（完成后自动去重排序）</span><span id="search-progress-label" style="font-weight:400;opacity:.7">${progress}</span><button class="btn-ghost" data-stop-stream title="停止搜索并保留结果">停止搜索并保留结果</button></div>
        <div class="poster-grid" id="search-grid">${dedup.map((v) => resultCard(v, 1, 'unknown')).join('')}</div>`;
      interimShown = true;
      results.querySelector('[data-stop-stream]')?.addEventListener('click', () => {
        activeSearchRound.stopAndKeepResults();
        searchSiteSink = null;
        showToastStopped();
      });
      const progressEl = results.querySelector<HTMLElement>('#search-progress-label');
      if (progressEl) progressEl.textContent = progress;
    };
    searchSiteSink = (p) => {
      if (p.keyword !== q.keyword || !activeSearchRound.isCurrent(round)) return;
      const label = results.querySelector<HTMLElement>('#search-progress-label');
      if (label) label.textContent = `已搜 ${p.done}/${p.total} 站`;
      if (p.vods.length) received.push(...p.vods);
      if (interimTimer !== undefined) return;
      interimTimer = window.setTimeout(() => {
        interimTimer = undefined;
        paintInterim();
      }, 200);
    };
    try {
      let list = await searchVods(q.keyword);
      // 去重前原始结果，供点击卡片时摊开同名跨源候选（对齐 search_page.dart::_variantsFor）。
      const rawList = list;
      // 对齐上游 search_round.dart：过期搜索（新搜索 / 停止 / 预算到期）直接丢弃，不回填旧 DOM。
      if (!activeSearchRound.isCurrent(round)) return;
      if (hasSearchFilters(q)) {
        list = list.filter((v) => acceptsSearchResult(q, {
          name: v.name,
          year: v.year ?? undefined,
          type: v.typeName ?? undefined,
          area: v.area ?? undefined,
        }));
      }
      if (list.length) {
        // 内容过滤：命中屏蔽词的结果不展示（对齐上游 search_page.dart）。
        if (handlers.filterVods) list = handlers.filterVods(list);
        // v2.72：对齐上游 title_matching —— 标题相似度排序 + 跨源去重，
        // 季数/续作数字冲突的候选不会串到同一作品下。
        list = rankSearchResults(q.keyword, list);
      }
      if (!activeSearchRound.isCurrent(round)) return;
      if (!list.length) {
        results.innerHTML = `<div class="empty empty--guide"><div class="empty__title">没有找到相关内容</div><div class="empty__msg">${summary ? `条件：${escapeHtml(summary)}；` : ''}试试更短的关键词，或检查站点是否可用</div></div>`;
        return;
      }

      let clarity: ClarityFilter = 'all';
      const renderList = () => {
        const visible = applyClarityFilter(list, clarity);
        const grouped = new Map<string, Vod[]>();
        for (const v of visible) {
          const key = v.source || '未知来源';
          grouped.set(key, [...(grouped.get(key) ?? []), v]);
        }
        const nameCount = new Map<string, number>();
        for (const v of visible) nameCount.set(v.name, (nameCount.get(v.name) ?? 0) + 1);
        const clarityChips = (['uhd4k', 'fhd1080', 'hd720', 'smooth', 'unknown'] as ClarityFilter[])
          .map((f) => {
            const count = f === 'all' ? visible.length : visible.filter((v) => clarityOfItem(v) === f).length;
            return `<button class="chip ${clarity === f ? 'is-active' : ''}" data-search-clarity="${f}">${CLARITY_LABELS[f]} ${count}</button>`;
          }).join('');
        const sourceChips = Array.from(grouped.entries())
          .map(([name, items]) => `<button class="chip" data-search-source="${escapeHtml(name)}">${escapeHtml(name)} ${items.length}</button>`)
          .join('');
        const resultHead = renderUpstreamCopy('「$keyword」 · $visibleCount 条结果', { keyword, visibleCount: visible.length });
        results.innerHTML = `<div class="section-title">${escapeHtml(resultHead)}${visible.length !== list.length ? `（已按清晰度筛选，共 ${list.length}）` : ''}${summary ? `<span class="sub-hint" style="margin-left:10px;font-weight:400">条件：${escapeHtml(summary)}</span>` : ''}</div>
          <div class="search-source-filters" title="显示全部清晰度">
            <button class="chip ${clarity === 'all' ? 'is-active' : ''}" data-search-clarity="all">显示全部清晰度 · 全部 ${visible.length}</button>${clarityChips}
          </div>
          <div class="search-source-filters" title="选择搜索源">
            <button class="chip is-active" data-search-source="">全部源 ${visible.length}</button>${sourceChips}
          </div>
          <div class="poster-grid" id="search-grid">${visible.map((v) => resultCard(v, nameCount.get(v.name) ?? 1, clarityOfItem(v))).join('')}</div>`;

        results.querySelectorAll<HTMLButtonElement>('[data-search-clarity]').forEach((btn) => {
          btn.addEventListener('click', () => { clarity = btn.dataset.searchClarity as ClarityFilter; renderList(); });
        });
        results.querySelectorAll<HTMLButtonElement>('[data-search-source]').forEach((btn) => {
          btn.addEventListener('click', () => {
            const source = btn.dataset.searchSource ?? '';
            results.querySelectorAll('[data-search-source]').forEach((b) => b.classList.remove('is-active'));
            btn.classList.add('is-active');
            results.querySelectorAll<HTMLElement>('#search-grid > .poster').forEach((card) => {
              const v = visible.find((item) => item.id === card.dataset.id);
              card.style.display = !source || (v?.source || '未知来源') === source ? '' : 'none';
            });
          });
        });

        results.querySelectorAll<HTMLButtonElement>('[data-title]').forEach((btn) => {
          btn.addEventListener('click', () => {
            const vod = visible.find((v) => v.id === btn.dataset.id);
            if (!vod) return;
            // 对齐上游 search_page.dart::_showVariants + source_variants_sheet.dart：
            // 必须从去重前的 rawList 按「片名 + 年份」归组，且用 (source, id) 唯一定位，
            // 否则会把代表卡的 id 带到其它源。
            const variants = variantsFor(vod, rawList, vod.source ?? '');
            if (variants.length <= 1) { handlers.openDetail(vod); return; }
            const el = document.createElement('div');
            el.className = 'overlay';
            el.innerHTML = `<div class="dialog"><h2>${escapeHtml(vod.name)} <small>共 ${variants.length} 个来源，点击任一来源进入详情</small></h2>
              <div class="sub-list">${variants.map((v) => `
                <button class="sub-list-row" data-vid="${escapeHtml(variantIdentity(v))}">
                  <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(variantSourceLabel(v))}${v.source === vod.source ? ' · 当前' : ''}</span>
                  <span class="sub-list-row__sub">${escapeHtml(variantSubtitle(v))}</span></span>
                </button>`).join('')}</div>
              <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>
            </div>`;
            document.body.appendChild(el);
            el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
            el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });
            el.querySelectorAll<HTMLElement>('[data-vid]').forEach((row) =>
              row.addEventListener('click', () => {
                const picked = rawList.find((v) => variantIdentity(v) === row.dataset.vid);
                el.remove();
                if (picked) handlers.openDetail(picked);
              }),
            );
          });
        });
      };
      renderList();
    } catch (err) {
      if (isSearchCancelled(err) || !activeSearchRound.isCurrent(round)) return;
      results.innerHTML = `<div class="empty">搜索失败：${escapeHtml(String(err))}</div>`;
    } finally {
      // 只在轮次仍是当前轮时摘掉 sink；被新搜索顶掉的旧轮次不动新 sink。
      if (activeSearchRound.isCurrent(round)) {
        searchSiteSink = null;
        if (interimTimer !== undefined) { clearTimeout(interimTimer); interimTimer = undefined; }
      }
    }
  };

  input?.addEventListener('keydown', async (e) => {
    if (e.key !== 'Enter' || !input.value.trim()) return;
    const keyword = input.value.trim();
    handlers.onSearch(keyword);
    await run(keyword);
  });

  root.querySelectorAll<HTMLButtonElement>('[data-history]').forEach((btn) => {
    btn.addEventListener('click', () => void run(btn.dataset.history ?? ''));
  });
  root.querySelector('[data-clear-history]')?.addEventListener('click', () => handlers.onClearHistory());
}
