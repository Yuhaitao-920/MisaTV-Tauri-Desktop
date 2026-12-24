/**
 * 豆瓣封面兜底与并发解析器（对齐上游 `services/discover/cover_images.dart`
 * + `services/discover/discover_service.dart` 的 `pickDoubanSubject`）。
 *
 * 背景：豆瓣图床对无 Referer 的请求返回 418；卡片成屏出现时，同片名（含年份）
 * 只查一次（含「查不到」也进缓存）、并发查询共享同一个 Promise、最多 3 个并发、
 * 请求间隔 120ms，避免把豆瓣打成 403。
 */
import { fetchText, relayImageUrl } from './api';
import { cleanMetadataTitle, stripSeasonSuffix } from './artwork-metadata';

export type CoverLookup = (name: string, year: string) => Promise<string | null>;

export interface DoubanSubject {
  id: string;
  mediaType: 'tv' | 'movie';
  title: string;
  year: string;
  img: string;
}

export function isDoubanImageUrl(raw: string): boolean {
  let host = '';
  try { host = new URL(raw.trim()).hostname.toLowerCase(); } catch { return false; }
  return host.endsWith('doubanio.com') || host.endsWith('douban.com') || host.endsWith('doubanio.com.cn');
}

export function doubanCoverUrl(raw: string | null | undefined): string | null {
  const url = (raw ?? '').trim();
  if (!/^https?:\/\//i.test(url)) return null;
  return relayImageUrl(`${url}@Referer=https://m.douban.com/`) || null;
}

/** 源里直接给的豆瓣封面：换成本机 /img 中继地址，由中继补 Referer。 */
export function doubanImageDisplayUrl(raw: string): string {
  const url = raw.trim();
  if (!url || !isDoubanImageUrl(url)) return url;
  return relayImageUrl(`${url}@Referer=https://movie.douban.com/`) || url;
}

export function cleanDoubanSearchTitle(raw: string): string {
  return raw.replace(/[\u200e\u200f\u200b]/g, '').trim()
    .replace(/\s*\(\s*(?:19|20)\d{2}\s*\)\s*$/, '').trim();
}

export function doubanMatchTitle(raw: string): string {
  const cleaned = cleanMetadataTitle(cleanDoubanSearchTitle(raw));
  return stripSeasonSuffix(cleaned)
    .replace(/\s*(?:season|series)\s*[0-9]{1,2}\s*$/i, '')
    .trim();
}

export function normalizeDoubanTitle(value: string): string {
  return value.toLowerCase().replace(/[\s\p{P}\p{S}]/gu, '');
}

export function doubanLeadCjkTitle(raw: string): string {
  const text = raw.trim();
  if (!text) return '';
  const parts = text.split(/\s+/);
  if (parts.length < 2) return '';
  const lead = parts[0].trim();
  if (lead.length < 2 || !/^[\u3400-\u9fff]/.test(lead)) return '';
  const rest = parts.slice(1).join(' ');
  if (!rest || !/[A-Za-z\u3040-\u30ff\uac00-\ud7af]/.test(rest)) return '';
  return lead;
}

export function largeDoubanPoster(raw: string): string {
  const url = raw.trim();
  if (!url) return '';
  const m = /\/view\/photo\/[^/]+\/public\/(p\d+\.jpg)/.exec(url);
  return m ? `https://img3.doubanio.com/view/photo/l/public/${m[1]}` : url;
}

function doubanRowIsTv(row: Record<string, unknown>): boolean {
  if (row.type === 'tv') return true;
  const episode = String(row.episode ?? '').trim();
  if (episode && episode !== '0') return true;
  const uri = String(row.uri ?? row.url ?? '');
  return uri.includes('/tv/');
}

function titleKeys(row: Record<string, unknown>): string[] {
  const raw = String(row.title ?? '');
  const keys = [normalizeDoubanTitle(doubanMatchTitle(raw))];
  const lead = doubanLeadCjkTitle(raw);
  if (lead) keys.push(normalizeDoubanTitle(doubanMatchTitle(lead)));
  return keys.filter(Boolean);
}

function similarity(a: string, b: string): number {
  if (!a || !b) return 0;
  const max = Math.max(a.length, b.length);
  let matches = 0;
  const ca = [...a];
  const cb = [...b];
  const used = new Array(cb.length).fill(false);
  for (let i = 0; i < ca.length; i++) {
    for (let j = 0; j < cb.length; j++) {
      if (!used[j] && ca[i] === cb[j]) {
        used[j] = true;
        matches++;
        break;
      }
    }
  }
  return (2 * matches) / (ca.length + cb.length);
}

/** 从豆瓣联想 / 搜索行里严格挑出与片名、年份相符的条目，避免配错海报。 */
export function pickDoubanSubject(rows: unknown, name: string, year = ''): DoubanSubject | null {
  if (!Array.isArray(rows)) return null;
  const want = normalizeDoubanTitle(name.trim());
  if (!want) return null;
  const wantYear = /^\d{4}$/.test(year.trim()) ? year.trim() : '';
  const usable = rows.filter((r): r is Record<string, unknown> => {
    if (!r || typeof r !== 'object') return false;
    const type = String(r.type ?? '');
    const id = String(r.id ?? '');
    return (type === 'movie' || type === 'tv') && /^\d{5,}$/.test(id);
  });
  if (!usable.length) return null;
  const asSubject = (row: Record<string, unknown>): DoubanSubject => ({
    id: String(row.id ?? ''),
    mediaType: doubanRowIsTv(row) ? 'tv' : 'movie',
    title: String(row.title ?? '').trim(),
    year: String(row.year ?? '').trim(),
    img: largeDoubanPoster(String(row.img ?? '')),
  });
  const sameTitle = (row: Record<string, unknown>) => titleKeys(row).includes(want);
  if (wantYear) {
    for (const row of usable) {
      if (String(row.year ?? '').trim() === wantYear && sameTitle(row)) return asSubject(row);
    }
  }
  const same = usable.filter(sameTitle);
  if (same.length) {
    if (wantYear) {
      const wantNum = Number(wantYear);
      const dated = same.filter((r) => /^\d{4}$/.test(String(r.year ?? '').trim()));
      if (dated.length === same.length && Number.isFinite(wantNum)) {
        // 同名多季 / 多版本：只接受同年或差 1 年的条目，差 5 年宁可回到竖版海报。
        const close = dated.filter((r) => Math.abs(Number(r.year) - wantNum) <= 1);
        if (!close.length) return null;
        close.sort((a, b) => Math.abs(Number(a.year) - wantNum) - Math.abs(Number(b.year) - wantNum));
        return asSubject(close[0]);
      }
    }
    return asSubject(same[0]);
  }
  let flexible: Record<string, unknown> | null = null;
  let flexibleScore = 0;
  for (const row of usable) {
    const rowYear = String(row.year ?? '').trim();
    if (wantYear && rowYear && rowYear !== wantYear) continue;
    for (const key of titleKeys(row)) {
      if (!key.includes(want) && !want.includes(key)) continue;
      const minRatio = rowYear === wantYear && wantYear ? 0.5 : 0.62;
      const ratio = similarity(want, key);
      if (ratio < minRatio) continue;
      const score = ratio * 100 + (rowYear === wantYear ? 20 : 0);
      if (score > flexibleScore) {
        flexibleScore = score;
        flexible = row;
      }
    }
  }
  return flexible ? asSubject(flexible) : null;
}

/** 同片名（含年份）并发去重、结果含负缓存、LRU 淘汰的封面解析器。 */
export class CoverResolver {
  private cache = new Map<string, string>();
  private inflight = new Map<string, Promise<string | null>>();
  private waiters: Array<() => void> = [];
  private active = 0;

  constructor(
    private readonly lookup: CoverLookup,
    private readonly maxConcurrent = 3,
    private readonly spacingMs = 120,
    private readonly maxEntries = 600,
  ) {}

  resolve(name: string, year = ''): Promise<string | null> {
    const title = name.trim();
    if (!title) return Promise.resolve(null);
    const key = `${title}|${year.trim()}`;
    const cached = this.cache.get(key);
    if (cached !== undefined) return Promise.resolve(cached || null);
    const pending = this.inflight.get(key);
    if (pending) return pending;
    const future = this.run(key, title, year.trim()).finally(() => this.inflight.delete(key));
    this.inflight.set(key, future);
    return future;
  }

  private async acquire(): Promise<void> {
    if (this.active < this.maxConcurrent) {
      this.active++;
      return;
    }
    await new Promise<void>((resolve) => this.waiters.push(resolve));
  }

  private release(): void {
    const next = this.waiters.shift();
    if (next) next();
    else this.active = Math.max(0, this.active - 1);
  }

  private async run(key: string, name: string, year: string): Promise<string | null> {
    await this.acquire();
    try {
      if (this.spacingMs > 0) {
        await new Promise((r) => setTimeout(r, this.spacingMs));
      }
      let url: string | null = null;
      try { url = await this.lookup(name, year); } catch { url = null; }
      const value = (url ?? '').trim();
      if (this.cache.size >= this.maxEntries) {
        const oldest = this.cache.keys().next().value;
        if (oldest !== undefined) this.cache.delete(oldest);
      }
      this.cache.set(key, value);
      return value || null;
    } finally {
      this.release();
    }
  }

  clear(): void {
    this.cache.clear();
  }
}

const MOBILE_UA = 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1';
const REXXAR_BASE = 'https://m.douban.com/rexxar/api/v2';

function parseJson(text: string): unknown {
  try { return JSON.parse(text); } catch { return null; }
}

/** `subject_suggest` 限流返回空时再走 Rexxar 搜索接口兜底；只认移动端 UA。 */
export const coverImages = new CoverResolver(async (name, year) => {
  const suggest = parseJson(await fetchText(
    `https://movie.douban.com/j/subject_suggest?q=${encodeURIComponent(name)}`,
    { userAgent: MOBILE_UA, referer: 'https://movie.douban.com/' },
  ));
  const subject = pickDoubanSubject(suggest, name, year);
  const img = subject?.img ?? '';
  if (img) return doubanCoverUrl(img);
  const search = parseJson(await fetchText(
    `${REXXAR_BASE}/search/subjects?q=${encodeURIComponent(name)}&for_mobile=1`,
    { userAgent: MOBILE_UA, referer: 'https://m.douban.com/' },
  ));
  const rows = Array.isArray(search)
    ? search
    : search && typeof search === 'object' && Array.isArray((search as Record<string, unknown>).items)
      ? (search as Record<string, unknown>).items
      : [];
  const viaSearch = pickDoubanSubject(rows, name, year);
  return doubanCoverUrl(viaSearch?.img ?? '');
});

/** 海报 <img onerror> 兜底：按片名查豆瓣封面并替换，失败则隐藏破图。 */
export function applyCoverFallback(img: HTMLImageElement, title: string, year = ''): void {
  img.onerror = null;
  void coverImages.resolve(title, year).then((url) => {
    if (!url) {
      img.style.display = 'none';
      return;
    }
    img.onerror = () => { img.style.display = 'none'; };
    img.src = url;
  }).catch(() => { img.style.display = 'none'; });
}
