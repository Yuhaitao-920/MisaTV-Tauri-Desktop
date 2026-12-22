/**
 * 弹幕响应解析（对齐上游 `lib/services/danmaku/danmaku_xml.dart`）。
 *
 * 同时支持 B 站 XML `<d p="时间,模式,字号,颜色,...">内容</d>` 与新版 JSON
 * `{ count, comments:[{ p, m }] }`，以及纯文本/字符串数组兜底。
 * 保留时间轴、模式、字号与颜色，让「弹幕偏移 / 字号 / 区域 / 速度」真正生效。
 */

export type DanmakuType = 'scroll' | 'bottom' | 'top';

export interface DanmakuItem {
  time: number;
  type: DanmakuType;
  text: string;
  size: number;
  color: string;
  /** 无时间信息的纯文本弹幕为 undefined，走定时轮询兜底。 */
  timed: boolean;
}

export function unescapeXml(s: string): string {
  return s
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&amp;/g, '&');
}

function clampInt(v: number, min: number, max: number): number {
  return v < min ? min : (v > max ? max : v);
}

/** JS parseFloat 口径：取前导数字部分（允许前导空白与尾随噪声）。 */
function parseFloatPrefix(s: string): number | undefined {
  const m = /^\s*[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/.exec(s);
  if (!m) return undefined;
  const n = Number(m[0].trim());
  return Number.isFinite(n) ? n : undefined;
}

function parseIntPrefix(s: string): number | undefined {
  const m = /^\s*([+-]?\d+)/.exec(s);
  if (!m) return undefined;
  const n = Number.parseInt(m[1], 10);
  return Number.isFinite(n) ? n : undefined;
}

/** B 站弹幕模式 → 类型；7/8/9（脚本/高级）不支持，丢弃。 */
function toType(mode: number): DanmakuType | undefined {
  switch (mode) {
    case 1:
    case 2:
    case 3:
    case 6:
      return 'scroll';
    case 4:
      return 'bottom';
    case 5:
      return 'top';
    default:
      return undefined;
  }
}

function toHexColor(n: number): string {
  const hex = (n >>> 0).toString(16).padStart(6, '0');
  return `#${hex.slice(-6)}`;
}

export function parseDanmakuXml(xml: string): DanmakuItem[] {
  const out: DanmakuItem[] = [];
  const normalized = xml.replace(/<d\b([^>]*?)\/>/g, '<d$1></d>');
  const re = /<d\b([^>]*)>([\s\S]*?)<\/d>/gi;
  for (const m of normalized.matchAll(re)) {
    const attrs = m[1] ?? '';
    const pm = /(?:^|\s)p\s*=\s*(?:"([^"]*)"|'([^']*)')/.exec(attrs);
    if (!pm) continue;
    const p = (pm[1] ?? pm[2] ?? '').split(',');
    const time = parseFloatPrefix(p[0] ?? '');
    if (time === undefined) continue;
    const mode = parseIntPrefix(p[1] ?? '') ?? 0;
    const type = toType(mode);
    if (!type) continue;
    const sizeRaw = parseIntPrefix(p[2] ?? '') ?? 25;
    const size = clampInt(sizeRaw === 0 ? 25 : sizeRaw, 12, 40);
    const color = toHexColor(parseIntPrefix(p[3] ?? '') ?? 0);
    let text = (m[2] ?? '').replace(/<!\[CDATA\[([\s\S]*?)\]\]>/g, '$1');
    text = unescapeXml(text).replace(/\r/g, '');
    if (!text.trim()) continue;
    out.push({ time, type, text, size, color, timed: true });
  }
  return out;
}

export function parseDanmakuJson(jsonText: string): DanmakuItem[] {
  let data: unknown;
  try {
    data = JSON.parse(jsonText);
  } catch {
    return [];
  }
  const arr: unknown[] = Array.isArray(data)
    ? data
    : (data && typeof data === 'object' && Array.isArray((data as { comments?: unknown }).comments)
      ? (data as { comments: unknown[] }).comments
      : []);
  const out: DanmakuItem[] = [];
  for (const c of arr) {
    if (!c || typeof c !== 'object') continue;
    const obj = c as { p?: unknown; m?: unknown; content?: unknown; text?: unknown };
    if (typeof obj.p !== 'string') continue;
    const attrs = obj.p.split(',');
    const time = parseFloatPrefix(attrs[0] ?? '');
    if (time === undefined) continue;
    const type = toType(parseIntPrefix(attrs[1] ?? '') ?? 0);
    if (!type) continue;
    const color = toHexColor(parseIntPrefix(attrs[2] ?? '') ?? 0xffffff);
    const text = String(obj.m ?? '').trim();
    if (!text) continue;
    out.push({ time, type, text, size: 25, color, timed: true });
  }
  return out;
}

/** 纯文本 / 字符串数组兜底（无时间信息，timed=false）。 */
function parsePlainDanmaku(text: string): DanmakuItem[] {
  const trimmed = text.trim();
  if (!trimmed) return [];
  try {
    const parsed: unknown = JSON.parse(trimmed);
    if (Array.isArray(parsed)) {
      return parsed
        .map((x) => String(typeof x === 'string' ? x : ((x as { content?: unknown; text?: unknown })?.content ?? (x as { text?: unknown })?.text ?? '')).trim())
        .filter(Boolean)
        .slice(0, 2000)
        .map((t, i) => ({ time: i * 3, type: 'scroll' as const, text: t, size: 25, color: '#ffffff', timed: false }));
    }
  } catch { /* 非 JSON，按纯文本行处理 */ }
  return trimmed.split(/\r?\n/).map((s) => s.trim()).filter(Boolean).slice(0, 2000)
    .map((t, i) => ({ time: i * 3, type: 'scroll' as const, text: t, size: 25, color: '#ffffff', timed: false }));
}

/** 按内容首字符探测解析弹幕响应，并按时间轴升序排列（对齐 parseDanmakuResponse）。 */
export function parseDanmakuResponse(text: string): DanmakuItem[] {
  const t = text.trim();
  if (!t) return [];
  let items: DanmakuItem[];
  if (t.startsWith('<')) items = parseDanmakuXml(t);
  else {
    items = parseDanmakuJson(t);
    if (!items.length) items = parsePlainDanmaku(t);
  }
  if (items.length && items[0].timed) {
    items.sort((a, b) => a.time - b.time);
  }
  return items;
}
