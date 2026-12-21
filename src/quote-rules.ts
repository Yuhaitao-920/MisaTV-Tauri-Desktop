/**
 * 在线影视台词（对齐上游 quotes/quote_service.dart + movie_quotes.dart）。
 *
 * 数据来自一言（Hitokoto）公开语句包：影视 h.json + 动画 a.json。
 * 解析只保留中文台词、过滤占位出处与重复项；缓存 TTL 7 天；
 * 网络不可用时依次回落到上次缓存、内置精选台词。
 *
 * 本模块只做纯计算（解析/过滤/去重/TTL/选句），不读写状态、不发网络请求，
 * 可独立自检。在线拉取由调用方注入（用已有 fetchText 命令）。
 */

/** 一条台词。keyword 用于点击后搜索片名。 */
export interface MovieQuote {
  line: string;
  title: string;
  keyword: string;
}

/** 占位出处：搜索不到具体作品，直接丢弃（对齐上游 _genericTitles）。 */
const GENERIC_TITLES = new Set([
  '某电影', '某电视剧', '某动画', '某动漫', '某综艺', '某节目',
  '未知', '网络', '网友', '原创', '佚名', '无',
]);

function containsChinese(s: string): boolean {
  return /[\u4e00-\u9fff]/.test(s);
}

function cleanLine(raw: string): string {
  let line = raw.replace(/\s+/g, ' ').trim();
  line = line.replace(/^[“"「『]+/, '');
  line = line.replace(/[”"」』]+$/, '');
  line = line.replace(/[。.]+$/, '');
  return line.trim();
}

function cleanTitle(raw: string): string {
  let title = raw.replace(/\s+/g, ' ').trim();
  while (title.length > 2 && title.startsWith('《') && title.endsWith('》')) {
    title = title.substring(1, title.length - 1).trim();
  }
  return title;
}

/**
 * 解析一言语句包（JSON 数组），过滤纯外文、占位出处、超长与重复项。
 * 对齐上游 parseQuoteBundle。keyword 取清洗后的 title。
 */
export function parseQuoteBundle(json: string): MovieQuote[] {
  let raw: unknown;
  try {
    raw = JSON.parse(json);
  } catch {
    return [];
  }
  if (!Array.isArray(raw)) return [];
  const quotes: MovieQuote[] = [];
  const seen = new Set<string>();
  for (const item of raw) {
    if (!item || typeof item !== 'object') continue;
    const rec = item as Record<string, unknown>;
    const line = cleanLine(String(rec.hitokoto ?? ''));
    const title = cleanTitle(String(rec.from ?? ''));
    if (!line || !title) continue;
    if (!containsChinese(line)) continue;
    if (line.length > 60 || title.length > 40) continue;
    if (GENERIC_TITLES.has(title)) continue;
    if (/http/i.test(title) || title.includes('www.')) continue;
    const key = `${line}|${title}`;
    if (seen.has(key)) continue;
    seen.add(key);
    quotes.push({ line, title, keyword: title });
  }
  return quotes;
}

/** 合并多个语句包并按 line|title 去重（对齐上游 _fetchOnline 合并）。 */
export function mergeQuoteBundles(bundles: string[]): MovieQuote[] {
  const merged: MovieQuote[] = [];
  const seen = new Set<string>();
  for (const bundle of bundles) {
    for (const q of parseQuoteBundle(bundle)) {
      const key = `${q.line}|${q.title}`;
      if (seen.has(key)) continue;
      seen.add(key);
      merged.push(q);
    }
  }
  return merged;
}

/** 缓存是否过期（对齐上游 _CachedQuotes.stale）。fetchedAt<=0 视为过期。 */
export function isQuoteCacheStale(fetchedAt: number, ttlMs: number, nowMs = Date.now()): boolean {
  if (fetchedAt <= 0) return true;
  return nowMs - fetchedAt >= ttlMs;
}

/** 缓存行：[line, title] 二元组 -> 台词。对齐上游 _readCache。 */
export function decodeQuoteCache(raw: string): { fetchedAt: number; quotes: MovieQuote[] } | null {
  if (!raw.trim()) return null;
  try {
    const decoded = JSON.parse(raw);
    if (!decoded || typeof decoded !== 'object') return null;
    const list = (decoded as Record<string, unknown>).quotes;
    if (!Array.isArray(list)) return null;
    const quotes: MovieQuote[] = [];
    for (const item of list) {
      if (!Array.isArray(item) || item.length < 2) continue;
      const line = String(item[0] ?? '').trim();
      const title = String(item[1] ?? '').trim();
      if (!line || !title) continue;
      quotes.push({ line, title, keyword: title });
    }
    if (!quotes.length) return null;
    const fetchedAt = Number((decoded as Record<string, unknown>).fetchedAt) || 0;
    return { fetchedAt, quotes };
  } catch {
    return null;
  }
}

/** 序列化缓存（对齐上游 _writeCache）。 */
export function encodeQuoteCache(quotes: MovieQuote[], nowMs = Date.now()): string {
  return JSON.stringify({
    fetchedAt: nowMs,
    quotes: quotes.map((q) => [q.line, q.title]),
  });
}

/** 内置精选台词（对齐上游 movie_quotes.dart，网络/缓存全失败时兜底）。 */
export const BUILTIN_QUOTES: MovieQuote[] = [
  { line: '人的梦想是不会结束的', title: '海贼王', keyword: '海贼王' },
  { line: '生活就像一盒巧克力，你永远不知道下一颗是什么味道', title: '阿甘正传', keyword: '阿甘正传' },
  { line: '希望是美好的，也许是人间至善，而美好的事物永不消逝', title: '肖申克的救赎', keyword: '肖申克的救赎' },
  { line: '有些鸟儿是关不住的，它们的每一片羽毛都闪耀着自由的光辉', title: '肖申克的救赎', keyword: '肖申克的救赎' },
  { line: '做人如果没有梦想，跟咸鱼有什么分别', title: '少林足球', keyword: '少林足球' },
  { line: '我命由我不由天', title: '哪吒之魔童降世', keyword: '哪吒之魔童降世' },
  { line: '这世上只有一种病，穷病', title: '我不是药神', keyword: '我不是药神' },
  { line: '我不知道将去何方，但我已在路上', title: '千与千寻', keyword: '千与千寻' },
  { line: '真正的死亡是世界上再没有一个人记得你', title: '寻梦环游记', keyword: '寻梦环游记' },
  { line: '不要让别人告诉你，你不能做什么', title: '当幸福来敲门', keyword: '当幸福来敲门' },
  { line: '我们笑着说再见，却深知再见遥遥无期', title: '海上钢琴师', keyword: '海上钢琴师' },
  { line: '不抛弃，不放弃', title: '士兵突击', keyword: '士兵突击' },
  { line: '出来混，迟早要还的', title: '无间道', keyword: '无间道' },
  { line: '不要温和地走进那个良夜', title: '星际穿越', keyword: '星际穿越' },
];

/** 一言语句包镜像（对齐上游 _bases，逐个回退）。 */
export const QUOTE_BASES = [
  'https://sentences-bundle.hitokoto.cn/sentences/',
  'https://cdn.jsdelivr.net/gh/hitokoto-osc/sentences-bundle@latest/sentences/',
  'https://raw.githubusercontent.com/hitokoto-osc/sentences-bundle/master/sentences/',
];
export const QUOTE_BUNDLES = ['h.json', 'a.json'];
export const QUOTE_TTL_MS = 7 * 24 * 60 * 60 * 1000;
