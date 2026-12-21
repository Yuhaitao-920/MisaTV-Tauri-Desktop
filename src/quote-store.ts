/**
 * 在线台词池管理（对齐上游 QuoteService 的内存→缓存→在线→兜底链路）。
 *
 * 与 UI 解耦：home.ts 只读 getQuotes()/订阅；在线拉取由调用方注入 fetcher
 * （main.ts 传 api.fetchText），避免模块循环依赖。
 */
import {
  BUILTIN_QUOTES, QUOTE_BASES, QUOTE_BUNDLES, QUOTE_TTL_MS,
  decodeQuoteCache, encodeQuoteCache, isQuoteCacheStale,
  mergeQuoteBundles, parseQuoteBundle, type MovieQuote,
} from './quote-rules';

const CACHE_KEY = 'misatv.movieQuotesCacheJson';
type QuoteFetcher = (url: string) => Promise<string>;

let pool: MovieQuote[] = [...BUILTIN_QUOTES];
let fresh = false;
let loading: Promise<MovieQuote[]> | null = null;
const listeners = new Set<() => void>();

/** 当前台词池（首帧即用；未加载时为内置兜底）。 */
export function getQuotes(): MovieQuote[] {
  return pool;
}

/** 订阅台词池变化（在线加载完成后通知 UI 刷新）。 */
export function subscribeQuotes(cb: () => void): () => void {
  listeners.add(cb);
  return () => listeners.delete(cb);
}

function notify(): void {
  for (const cb of listeners) {
    try { cb(); } catch { /* 单个订阅者异常不影响其它 */ }
  }
}

function readCache(): { fetchedAt: number; quotes: MovieQuote[] } | null {
  try {
    return decodeQuoteCache(localStorage.getItem(CACHE_KEY) ?? '');
  } catch {
    return null;
  }
}

function writeCache(quotes: MovieQuote[]): void {
  try {
    localStorage.setItem(CACHE_KEY, encodeQuoteCache(quotes));
  } catch { /* 存储不可用不影响内存池 */ }
}

/**
 * 加载台词池：内存（新鲜）→ 有效缓存 → 在线拉取 → 过期缓存 → 内置兜底。
 * 对齐上游 QuoteService.load()。force=true 时跳过缓存直接在线拉。
 */
export function loadQuotes(fetcher: QuoteFetcher, force = false): Promise<MovieQuote[]> {
  if (!force && fresh && pool.length) return Promise.resolve(pool);
  if (loading) return loading;
  loading = performLoad(fetcher, force).finally(() => { loading = null; });
  return loading;
}

async function performLoad(fetcher: QuoteFetcher, force: boolean): Promise<MovieQuote[]> {
  const cached = readCache();
  if (cached && cached.quotes.length) {
    pool = cached.quotes;
    if (!force && !isQuoteCacheStale(cached.fetchedAt, QUOTE_TTL_MS)) {
      fresh = true;
      notify();
      return pool;
    }
  }
  const online = await fetchOnline(fetcher);
  if (online.length) {
    pool = online;
    fresh = true;
    writeCache(online);
    notify();
    return pool;
  }
  // 在线失败：保留缓存（若有）或内置兜底，标记为不新鲜。
  if (cached && cached.quotes.length) pool = cached.quotes;
  else pool = [...BUILTIN_QUOTES];
  fresh = false;
  notify();
  return pool;
}

/** 逐包、逐镜像回退拉取（对齐上游 _fetchBundle + _fetchOnline）。 */
async function fetchOnline(fetcher: QuoteFetcher): Promise<MovieQuote[]> {
  const bundles: string[] = [];
  for (const name of QUOTE_BUNDLES) {
    let text = '';
    for (const base of QUOTE_BASES) {
      try {
        const got = await fetcher(`${base}${name}`);
        if (got && parseQuoteBundle(got).length) { text = got; break; }
      } catch { /* 换下一个镜像 */ }
    }
    if (text) bundles.push(text);
  }
  return mergeQuoteBundles(bundles);
}
