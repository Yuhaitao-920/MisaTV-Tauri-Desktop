/**
 * 内容过滤：对齐上游 yagami-hue/MisaTV `lib/services/content_filter.dart`。
 * 用一组关键词判断「是否为成人内容」，命中就从浏览/搜索/详情列表里隐藏。
 * 纯前端判定（数据已在前端渲染），配置落在 AppSettings 里由 Rust 持久化。
 */

import { v348UpstreamCopy } from './v348-immersive-logic';

/** 上游 content_filter_panel.dart 精确成人标记串（R18 18禁 成人）。 */
const UPSTREAM_ADULT_MARKERS = v348UpstreamCopy('R18 18禁 成人').split(/\s+/).filter(Boolean);

/** 默认屏蔽词（对齐上游 defaultContentFilterKeywords）。 */
export const DEFAULT_FILTER_KEYWORDS: string[] = Array.from(new Set([
  ...UPSTREAM_ADULT_MARKERS, '18+', 'NSFW', 'adult', '情色', '色情', '伦理片', '🔞',
]));

/** 旧版默认词（无「伦理片」），用于把从未自定义过的老配置升级到新默认词。 */
const LEGACY_FILTER_KEYWORDS: string[] = [
  'R18', '18+', '18禁', 'NSFW', 'adult', '成人', '情色', '色情', '🔞',
];

/** 关闭过滤所需密码的最短长度（对齐上游 contentFilterPasswordMinLength）。 */
export const FILTER_PASSWORD_MIN_LENGTH = 4;

export interface ContentFilterConfig {
  enabled: boolean;
  keywords: string[];
  passwordHash: string;
}

/**
 * 关键词归一：按行 / 逗号 / 顿号 / 分号切分，去空白、忽略大小写去重，保持顺序。
 * 对齐上游 normalizeContentFilterKeywords。
 */
export function normalizeFilterKeywords(raw: Iterable<string>): string[] {
  const out: string[] = [];
  const seen = new Set<string>();
  for (const chunk of raw) {
    for (const part of String(chunk).split(/[\r\n,，、;；]+/)) {
      const word = part.trim();
      if (!word) continue;
      const key = word.toLowerCase();
      if (seen.has(key)) continue;
      seen.add(key);
      out.push(word);
    }
  }
  return out;
}

/**
 * 从 AppSettings 的三个字段构造配置：
 * - 未写过 keywords（null/undefined）沿用默认词；显式空数组保持空（不过滤任何内容）。
 * - 整份列表正好是旧默认词时升级到新默认词（补「伦理片」）。
 */
export function resolveFilterConfig(
  enabled: boolean | undefined,
  rawKeywords: string[] | null | undefined,
  passwordHash: string | undefined,
): ContentFilterConfig {
  const hash = typeof passwordHash === 'string' ? passwordHash.trim() : '';
  if (rawKeywords == null) {
    return { enabled: !!enabled, keywords: [...DEFAULT_FILTER_KEYWORDS], passwordHash: hash };
  }
  const keywords = normalizeFilterKeywords(rawKeywords);
  const legacy = normalizeFilterKeywords(LEGACY_FILTER_KEYWORDS);
  const isLegacyDefault =
    keywords.length === legacy.length &&
    keywords.every((w) => legacy.some((old) => old.toLowerCase() === w.toLowerCase()));
  return {
    enabled: !!enabled,
    keywords: isLegacyDefault ? [...DEFAULT_FILTER_KEYWORDS] : keywords,
    passwordHash: hash,
  };
}

/** 开关打开且至少有一个关键词时才真正参与过滤。 */
export function filterActive(cfg: ContentFilterConfig | null | undefined): boolean {
  return !!cfg && cfg.enabled && cfg.keywords.length > 0;
}

/** 单个文本是否命中屏蔽词（大小写不敏感的子串匹配）。 */
export function filterMatches(cfg: ContentFilterConfig, text: string | null | undefined): boolean {
  if (!filterActive(cfg) || !text) return false;
  const lower = String(text).toLowerCase();
  for (const keyword of cfg.keywords) {
    if (lower.includes(keyword.toLowerCase())) return true;
  }
  return false;
}

function matchesAny(cfg: ContentFilterConfig, fields: Array<string | null | undefined>): boolean {
  if (!filterActive(cfg)) return false;
  for (const field of fields) {
    if (filterMatches(cfg, field)) return true;
  }
  return false;
}

/**
 * 关键词末尾常带分类后缀（伦理片 / 三级片），而条目的类型字段可能只写
 * 「伦理」「三级」；去掉后缀后再按子串匹配一次。对齐上游 _matchesGenreStem。
 */
function matchesGenreStem(cfg: ContentFilterConfig, text: string | null | undefined): boolean {
  if (!filterActive(cfg) || !text) return false;
  const lower = String(text).toLowerCase();
  for (const keyword of cfg.keywords) {
    const k = keyword.toLowerCase().trim();
    for (const suffix of ['片', '剧', '区', '类']) {
      if (k.length < suffix.length + 2 || !k.endsWith(suffix)) continue;
      const stem = k.slice(0, k.length - suffix.length);
      if (lower.includes(stem)) return true;
    }
  }
  return false;
}

/** 点播条目：名称 / 备注 / 类型 / 地区 / 演员 / 简介 / 来源。 */
export function blocksVod(
  cfg: ContentFilterConfig,
  v: {
    name?: string | null;
    remarks?: string | null;
    typeName?: string | null;
    type?: string | null;
    area?: string | null;
    actor?: string | null;
    content?: string | null;
    des?: string | null;
    source?: string | null;
    sourceName?: string | null;
  },
): boolean {
  return (
    matchesAny(cfg, [
      v.name, v.remarks, v.typeName ?? v.type, v.area, v.actor, v.content ?? v.des,
      v.source ?? v.sourceName,
    ]) || matchesGenreStem(cfg, v.typeName ?? v.type)
  );
}

/** 分类：分类名 / id，含 genre 词干匹配。 */
export function blocksCategory(cfg: ContentFilterConfig, c: { id?: string; name?: string }): boolean {
  return matchesAny(cfg, [c.name, c.id]) || matchesGenreStem(cfg, c.name);
}

/** 站点：名称 / 地址 / key（对齐 QuantumTV 成人源判定）。 */
export function blocksSource(
  cfg: ContentFilterConfig,
  s: { name?: string; api?: string; key?: string; url?: string },
): boolean {
  return matchesAny(cfg, [s.name, s.api ?? s.url, s.key]);
}

/** 对一组条目应用过滤，返回 { list, hidden }。 */
export function applyFilter<T>(
  cfg: ContentFilterConfig | null | undefined,
  list: T[],
  block: (cfg: ContentFilterConfig, item: T) => boolean,
): { list: T[]; hidden: number } {
  if (!filterActive(cfg)) return { list, hidden: 0 };
  const out = list.filter((item) => !block(cfg!, item));
  return { list: out, hidden: list.length - out.length };
}

/** SHA-256 摘要（Web Crypto，Tauri WebView 支持）。 */
async function sha256Hex(text: string): Promise<string> {
  const data = new TextEncoder().encode(text);
  const digest = await crypto.subtle.digest('SHA-256', data);
  return Array.from(new Uint8Array(digest)).map((b) => b.toString(16).padStart(2, '0')).join('');
}

/** 生成带随机盐的密码摘要：`<saltHex>:<sha256Hex>`，不保存明文。对齐上游 hashContentFilterPassword。 */
export async function hashFilterPassword(password: string): Promise<string> {
  const saltBytes = crypto.getRandomValues(new Uint8Array(16));
  const salt = Array.from(saltBytes).map((b) => b.toString(16).padStart(2, '0')).join('');
  const digest = await sha256Hex(`${salt}:${password}`);
  return `${salt}:${digest}`;
}

/** 校验关闭密码；摘要格式非法或密码错误都返回 false。对齐上游 verifyContentFilterPassword。 */
export async function verifyFilterPassword(password: string, stored: string): Promise<boolean> {
  if (!stored) return false;
  const sep = stored.indexOf(':');
  if (sep <= 0 || sep >= stored.length - 1) return false;
  const salt = stored.slice(0, sep);
  const expected = stored.slice(sep + 1).toLowerCase();
  const actual = await sha256Hex(`${salt}:${password}`);
  if (actual.length !== expected.length) return false;
  return actual === expected;
}

export function hasFilterPassword(cfg: ContentFilterConfig | null | undefined): boolean {
  return !!cfg && !!cfg.passwordHash;
}
