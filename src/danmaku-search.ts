/**
 * 手动弹幕搜索两级弹窗（对齐上游 `lib/ui/pages/player/danmaku_search_dialog.dart` +
 * `lib/services/danmaku/danmaku_service.dart`）。
 *
 * - 手动选择不受自动匹配展开数量和集号限制，仅在真正取到弹幕后返回选择；
 * - 输入变化 / 返回 / 打开作品 / 选择剧集都递增请求序号，过期结果一律丢弃；
 * - 作品列表标出同名同来源重复条目 `#bangumiId`，剧集列表可按集数或标题筛选并标「同集」；
 * - 接口会话级冷却：首次失败 2 分钟、重复失败 10 分钟、成功清零。
 */
import { danmakuSearchHandle, fetchText } from './api';
import { parseDanmakuResponse, type DanmakuItem } from './danmaku-parse';
import { seasonOf, cleanTitle, readDanmakuEndpoints, type DanmakuEndpoint } from './danmaku-endpoints';
import { normalizeEpisodeInfo } from './danmaku-query';

export interface DanmakuAnime {
  bangumiId: number;
  title: string;
  sourceName: string;
  source: string;
  kind: string;
  episodeCount: number;
}

export interface DanmakuCandidate {
  episodeId: number;
  episodeTitle: string;
  episodeNumber: number | null;
  source: string;
  sourceName: string;
  title: string;
}

export interface DanmakuSelection {
  candidate: DanmakuCandidate;
  items: DanmakuItem[];
}

const FIRST_COOL_MS = 120_000;
const REPEAT_COOL_MS = 600_000;

/** 会话级弹幕接口健康表。 */
export class DanmakuEndpointHealth {
  private fails = new Map<string, { count: number; untilMs: number }>();

  isCooling(url: string, now = Date.now()): boolean {
    const f = this.fails.get(url);
    return !!f && f.untilMs > now;
  }

  markFail(url: string, now = Date.now()): void {
    if (!url) return;
    const count = (this.fails.get(url)?.count ?? 0) + 1;
    this.fails.set(url, { count, untilMs: now + (count <= 1 ? FIRST_COOL_MS : REPEAT_COOL_MS) });
  }

  markOk(url: string): void {
    this.fails.delete(url);
  }

  coolingCount(now = Date.now()): number {
    let n = 0;
    for (const v of this.fails.values()) if (v.untilMs > now) n++;
    return n;
  }
}

export const danmakuHealth = new DanmakuEndpointHealth();

function asArray(v: unknown): Record<string, unknown>[] {
  if (Array.isArray(v)) return v.filter((x): x is Record<string, unknown> => !!x && typeof x === 'object');
  if (v && typeof v === 'object') {
    const o = v as Record<string, unknown>;
    for (const key of ['animes', 'results', 'list', 'episodes', 'data', 'items']) {
      if (Array.isArray(o[key])) return asArray(o[key]);
    }
  }
  return [];
}

function num(v: unknown, fallback = 0): number {
  if (typeof v === 'number' && Number.isFinite(v)) return v;
  if (typeof v === 'string') {
    const n = Number(v.trim());
    if (Number.isFinite(n)) return n;
  }
  return fallback;
}

function str(v: unknown, fallback = ''): string {
  return typeof v === 'string' ? v.trim() : fallback;
}

/** Rust 侧 fetch_text 不带超时参数，这里按上游 8s / 20s 口径做会话超时。 */
function fetchTextTimeout(url: string, timeoutMs: number): Promise<string> {
  return new Promise((resolve, reject) => {
    let done = false;
    const timer = globalThis.setTimeout(() => {
      if (done) return;
      done = true;
      reject(new Error('danmaku request timeout'));
    }, timeoutMs);
    fetchText(url).then(
      (text) => { if (!done) { done = true; globalThis.clearTimeout(timer); resolve(text); } },
      (err) => { if (!done) { done = true; globalThis.clearTimeout(timer); reject(err); } },
    );
  });
}

function rankAnimes(list: DanmakuAnime[], keyword: string, season?: number | null): DanmakuAnime[] {
  const k = cleanTitle(keyword);
  const indexed = list.map((a, index) => {
    const t = cleanTitle(a.title);
    const rank = !k || !t ? 2 : t === k ? 0 : t.includes(k) || k.includes(t) ? 1 : 2;
    const s = seasonOf(a.title);
    const seasonRank = s == null || season == null ? 1 : s === season ? 0 : 2;
    return { a, rank, seasonRank, index };
  });
  indexed.sort((x, y) => x.rank - y.rank || x.seasonRank - y.seasonRank
    || (season != null ? y.a.episodeCount - x.a.episodeCount : 0) || x.index - y.index);
  return indexed.map((x) => x.a);
}

export async function searchDanmakuTitles(
  keyword: string,
  endpoints: readonly DanmakuEndpoint[] = readDanmakuEndpoints(),
  season?: number | null,
): Promise<DanmakuAnime[]> {
  const q = keyword.trim();
  if (!q) return [];
  const live = endpoints.filter((e) => e.enabled && e.url.trim() && !danmakuHealth.isCooling(e.url));
  const out: DanmakuAnime[] = [];
  const seen = new Set<string>();
  await Promise.all(live.slice(0, 4).map(async (ep) => {
    const base = ep.url.replace(/\/+$/, '');
    try {
      const text = await fetchTextTimeout(`${base}/api/v2/search/anime?keyword=${encodeURIComponent(q)}`, 8000);
      danmakuHealth.markOk(base);
      const rows = asArray(JSON.parse(text));
      const enriched = rows.map((r, i) => ({
        bangumiId: num(r.bangumi_id ?? r.bangumiId ?? r.animeId ?? r.id, i + 1),
        title: str(r.anime_title ?? r.title ?? r.name, q),
        sourceName: str(r.source_name ?? r.sourceName, ep.name),
        source: base,
        kind: str(r.kind ?? r.type),
        episodeCount: num(r.episode_count ?? r.episodeCount, 0),
      }));
      for (const a of enriched) {
        const key = `${a.source}::${a.bangumiId}::${a.title}`;
        if (!seen.has(key)) { seen.add(key); out.push(a); }
      }
    } catch {
      danmakuHealth.markFail(base);
    }
  }));
  return rankAnimes(out.slice(0, 60), q, season ?? seasonOf(q));
}

export async function danmakuEpisodesFor(anime: DanmakuAnime): Promise<DanmakuCandidate[]> {
  const base = anime.source.replace(/\/+$/, '');
  try {
    const text = await fetchTextTimeout(`${base}/api/v2/bangumi/${encodeURIComponent(String(anime.bangumiId))}`, 8000);
    danmakuHealth.markOk(base);
    const rows = asArray(JSON.parse(text));
    const out: DanmakuCandidate[] = rows.map((r, i) => {
      const epTitle = str(r.episode_title ?? r.episodeTitle ?? r.title, String(i + 1));
      const info = normalizeEpisodeInfo(epTitle);
      return {
        episodeId: num(r.episode_id ?? r.episodeId ?? r.id, i + 1),
        episodeTitle: epTitle,
        episodeNumber: info.episode != null ? info.episode : (num(r.episode_number ?? r.episodeNumber) || null),
        source: base,
        sourceName: anime.sourceName,
        title: anime.title,
      };
    });
    return out.sort((a, b) => (a.episodeNumber ?? 99999) - (b.episodeNumber ?? 99999));
  } catch {
    danmakuHealth.markFail(base);
    return [];
  }
}

export async function fetchDanmakuItems(candidate: DanmakuCandidate, timeoutMs = 20_000): Promise<DanmakuItem[]> {
  if (candidate.episodeId <= 0 || !candidate.source.trim()) return [];
  const base = candidate.source.replace(/\/+$/, '');
  try {
    const text = await fetchTextTimeout(`${base}/api/v2/comment/${candidate.episodeId}?format=xml`, timeoutMs);
    danmakuHealth.markOk(base);
    return parseDanmakuResponse(text) as DanmakuItem[];
  } catch {
    danmakuHealth.markFail(base);
    return [];
  }
}

async function episodeLabel(candidate: DanmakuCandidate): Promise<string> {
  const r = await danmakuSearchHandle({ action: 'episodeLabel', ...candidate });
  return String(r.label ?? candidate.episodeTitle);
}

async function titleSubtitle(anime: DanmakuAnime, titles: DanmakuAnime[]): Promise<string> {
  const r = await danmakuSearchHandle({ action: 'titleSubtitle', ...anime, titles });
  return String(r.subtitle ?? anime.sourceName);
}

async function filterEpisodes(episodes: DanmakuCandidate[], filter: string): Promise<DanmakuCandidate[]> {
  const r = await danmakuSearchHandle({ action: 'filterEpisodes', episodes, filter });
  return (r.items ?? []) as DanmakuCandidate[];
}

function esc(s: string): string {
  return (s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c] ?? c));
}

export interface DanmakuSearchOptions {
  keyword: string;
  episode: string;
  season?: number | null;
  current?: DanmakuCandidate | null;
  endpoints?: readonly DanmakuEndpoint[];
  searchTitlesFn?: typeof searchDanmakuTitles;
  episodesForFn?: typeof danmakuEpisodesFor;
  fetchItemsFn?: typeof fetchDanmakuItems;
}

/** 弹出两级「搜索弹幕」对话框；仅在取到弹幕后返回选择，取消返回 null。 */
export function showDanmakuSearchDialog(opts: DanmakuSearchOptions): Promise<DanmakuSelection | null> {
  const searchTitlesFn = opts.searchTitlesFn ?? searchDanmakuTitles;
  const episodesForFn = opts.episodesForFn ?? danmakuEpisodesFor;
  const fetchItemsFn = opts.fetchItemsFn ?? fetchDanmakuItems;
  return new Promise((resolve) => {
    let request = 0;
    let titles: DanmakuAnime[] = [];
    let title: DanmakuAnime | null = null;
    let episodes: DanmakuCandidate[] = [];
    let filter = '';
    let message = '';
    let loading = false;

    const overlay = document.createElement('div');
    overlay.className = 'modal-backdrop dm-search-overlay';
    overlay.innerHTML = `
      <div class="modal dm-search-dialog" role="dialog" aria-label="搜索弹幕">
        <div class="dm-search__header">
          <button class="icon-btn dm-search__back" title="返回作品列表" style="display:none">‹</button>
          <strong class="dm-search__title">搜索弹幕</strong>
          <button class="icon-btn dm-search__close" title="关闭">×</button>
        </div>
        <div class="dm-search__controls">
          <div class="dm-search__query"><input type="text" placeholder="输入片名或别名" value="${esc(opts.keyword)}" />
            <button class="btn dm-search__go">搜索</button></div>
          <div class="dm-search__filter" style="display:none"><input type="text" placeholder="按集数或标题筛选" /></div>
          <div class="dm-search__loading" style="display:none">检索中…</div>
          <div class="dm-search__message" style="display:none"></div>
        </div>
        <div class="dm-search__list"></div>
      </div>`;
    document.body.appendChild(overlay);

    const qInput = overlay.querySelector<HTMLInputElement>('.dm-search__query input')!;
    const fInput = overlay.querySelector<HTMLInputElement>('.dm-search__filter input')!;
    const qWrap = overlay.querySelector<HTMLElement>('.dm-search__query')!;
    const fWrap = overlay.querySelector<HTMLElement>('.dm-search__filter')!;
    const backBtn = overlay.querySelector<HTMLButtonElement>('.dm-search__back')!;
    const closeBtn = overlay.querySelector<HTMLButtonElement>('.dm-search__close')!;
    const goBtn = overlay.querySelector<HTMLButtonElement>('.dm-search__go')!;
    const titleEl = overlay.querySelector<HTMLElement>('.dm-search__title')!;
    const loadingEl = overlay.querySelector<HTMLElement>('.dm-search__loading')!;
    const messageEl = overlay.querySelector<HTMLElement>('.dm-search__message')!;
    const listEl = overlay.querySelector<HTMLElement>('.dm-search__list')!;

    const close = (selection: DanmakuSelection | null) => {
      request++;
      overlay.remove();
      resolve(selection);
    };

    const render = async () => {
      titleEl.textContent = title ? `${title.title} · ${title.sourceName}` : '搜索弹幕';
      backBtn.style.display = title ? '' : 'none';
      qWrap.style.display = title ? 'none' : '';
      fWrap.style.display = title && episodes.length ? '' : 'none';
      loadingEl.style.display = loading ? '' : 'none';
      messageEl.style.display = message ? '' : 'none';
      messageEl.textContent = message;
      listEl.innerHTML = '';
      if (!title) {
        for (const a of titles) {
          const row = document.createElement('button');
          row.className = 'dm-search__row';
          row.innerHTML = `<span>${esc(a.title)}</span><small>${esc(await titleSubtitle(a, titles))}</small>`;
          row.onclick = () => void openTitle(a);
          listEl.appendChild(row);
        }
      } else {
        const visible = await filterEpisodes(episodes, filter);
        if (!visible.length && !loading && !message) message = '没有符合条件的剧集';
        messageEl.textContent = message;
        messageEl.style.display = message ? '' : 'none';
        for (const e of visible) {
          const r = await danmakuSearchHandle({ action: 'episodeRow', ...e, current: opts.current ?? null, episode: opts.episode });
          const row = document.createElement('button');
          row.className = 'dm-search__row' + (r.selected ? ' is-selected' : '');
          row.disabled = loading;
          row.innerHTML = `<span>${esc(String(r.label ?? e.episodeTitle))}</span>${r.mark ? `<small>${esc(String(r.mark))}</small>` : ''}`;
          row.onclick = () => void selectEpisode(e);
          listEl.appendChild(row);
        }
      }
    };

    const search = async () => {
      const query = qInput.value.trim();
      const seq = ++request;
      titles = [];
      title = null;
      episodes = [];
      filter = '';
      loading = query.length > 0;
      message = loading ? '' : '请输入片名';
      await render();
      if (!loading) return;
      const found = await searchTitlesFn(query, opts.endpoints, seasonOf(query) ?? opts.season);
      if (seq !== request) return;
      loading = false;
      titles = found;
      if (!titles.length) message = '未找到作品，请换个片名或检查设置中的弹幕接口';
      await render();
    };

    const openTitle = async (a: DanmakuAnime) => {
      const seq = ++request;
      title = a;
      filter = '';
      episodes = [];
      loading = true;
      message = '';
      await render();
      const found = await episodesForFn(a);
      if (seq !== request) return;
      loading = false;
      episodes = found;
      if (!episodes.length) message = '没有可选剧集，请返回选择其他版本或来源';
      await render();
    };

    const selectEpisode = async (candidate: DanmakuCandidate) => {
      const seq = ++request;
      loading = true;
      message = '';
      await render();
      const items = await fetchItemsFn(candidate, 20_000);
      if (seq !== request) return;
      loading = false;
      if (!items.length) {
        message = '未获取到弹幕，请选择其他剧集或来源';
        await render();
        return;
      }
      close({ candidate, items });
    };

    qInput.oninput = () => { request++; titles = []; message = ''; loading = false; void render(); };
    qInput.onkeydown = (e) => { if (e.key === 'Enter') void search(); };
    fInput.oninput = () => { filter = fInput.value.trim(); message = ''; void render(); };
    goBtn.onclick = () => void search();
    backBtn.onclick = () => {
      request++;
      title = null;
      episodes = [];
      filter = '';
      message = '';
      loading = false;
      void render();
    };
    closeBtn.onclick = () => close(null);
    overlay.onclick = (e) => { if (e.target === overlay) close(null); };
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') { close(null); }
    }, { once: true });

    if (opts.keyword.trim()) void search();
    else void render();
  });
}
