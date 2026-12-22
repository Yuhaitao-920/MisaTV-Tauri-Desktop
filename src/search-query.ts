/**
 * 结构化搜索语法（对齐上游 `lib/services/search_query.dart`）。
 *
 * 本项目的搜索是把关键词广播给所有源站，CMS / 蜘蛛接口不接受年份、类型、
 * 地区等附加条件，因此结构化条件只做「取回之后就地过滤」，绝不下推给源站。
 *
 * 支持（中英文冒号都认，字段名大小写不敏感）：
 *   year:2024 / year:2020-2024（.. / ~ / 至 / 到 等价，支持半开区间）
 *   type:电影,电视剧（可重复，多值之间「或」）
 *   area:大陆,香港（可重复，多值之间「或」）
 *   -词（排除片名含该词的结果）
 *
 * 刻意不实现 `site:`：搜索页用 `@源名` 收窄范围，避免两套语义打架。
 * 未识别的 `xxx:yyy` 原样留在关键词里（`http://…` 不会被误吃）。
 * 缺失 year / type / area 元数据的结果一律放行，只淘汰「明确不匹配」。
 */

export interface SearchQuery {
  raw: string;
  keyword: string;
  year?: number;
  yearMin?: number;
  yearMax?: number;
  types: string[];
  areas: string[];
  excludes: string[];
}

export interface SearchResultMeta {
  name: string;
  year?: string | number;
  type?: string;
  area?: string;
}

const FIELD_ALIASES: Record<string, 'year' | 'type' | 'area'> = {
  year: 'year',
  '年份': 'year',
  type: 'type',
  '类型': 'type',
  area: 'area',
  '地区': 'area',
};

interface ParsedYear {
  exact?: number;
  min?: number;
  max?: number;
}

function parseYear(value: string): ParsedYear | null {
  const single = /^(\d{4})$/.exec(value);
  if (single) {
    const year = Number(single[1]);
    return Number.isFinite(year) ? { exact: year } : null;
  }
  const range = /^(\d{4})\s*(?:-|\.\.|~|～|至|到)\s*(\d{4})$/.exec(value);
  if (range) {
    let a = Number(range[1]);
    let b = Number(range[2]);
    if (!Number.isFinite(a) || !Number.isFinite(b)) return null;
    if (a > b) [a, b] = [b, a];
    return { min: a, max: b };
  }
  const openMin = /^(\d{4})\s*(?:\.\.|~|～|至|到)\s*$/.exec(value);
  if (openMin) return { min: Number(openMin[1]) };
  const openMax = /^(?:\.\.|~|～|至|到)\s*(\d{4})$/.exec(value);
  if (openMax) return { max: Number(openMax[1]) };
  return null;
}

function splitMulti(value: string): string[] {
  return value
    .split(/[,/、|]/)
    .map((s) => s.trim().toLowerCase())
    .filter(Boolean);
}

/** 字段分隔符位置：只认第一个冒号且前面是合法字段名，避免误吃 `http://`。 */
function fieldSeparatorIndex(token: string): number {
  const half = token.indexOf(':');
  const full = token.indexOf('：');
  let index = -1;
  if (half < 0) index = full;
  else if (full < 0) index = half;
  else index = Math.min(half, full);
  if (index <= 0) return -1;
  const name = token.slice(0, index).toLowerCase();
  return Object.prototype.hasOwnProperty.call(FIELD_ALIASES, name) ? index : -1;
}

export function parseSearchQuery(raw: string): SearchQuery {
  const input = raw.trim();
  if (!input) {
    return { raw: '', keyword: '', types: [], areas: [], excludes: [] };
  }
  const keywords: string[] = [];
  const types: string[] = [];
  const areas: string[] = [];
  const excludes: string[] = [];
  let year: number | undefined;
  let yearMin: number | undefined;
  let yearMax: number | undefined;

  for (const token of input.split(/\s+/)) {
    if (!token) continue;
    if (token.length > 1 && token.startsWith('-') && !token.startsWith('--')) {
      const word = token.slice(1).trim().toLowerCase();
      if (word) excludes.push(word);
      continue;
    }
    const sep = fieldSeparatorIndex(token);
    if (sep > 0) {
      const field = FIELD_ALIASES[token.slice(0, sep).toLowerCase()];
      const value = token.slice(sep + 1).trim();
      if (field && value) {
        if (field === 'year') {
          const parsed = parseYear(value);
          if (parsed) {
            year = parsed.exact;
            yearMin = parsed.min;
            yearMax = parsed.max;
            continue;
          }
        } else if (field === 'type') {
          types.push(...splitMulti(value));
          continue;
        } else if (field === 'area') {
          areas.push(...splitMulti(value));
          continue;
        }
      }
    }
    keywords.push(token);
  }

  return {
    raw: input,
    keyword: keywords.join(' ').trim(),
    year,
    yearMin,
    yearMax,
    types,
    areas,
    excludes,
  };
}

export function hasSearchFilters(q: SearchQuery): boolean {
  return q.year !== undefined
    || q.yearMin !== undefined
    || q.yearMax !== undefined
    || q.types.length > 0
    || q.areas.length > 0
    || q.excludes.length > 0;
}

/** 生效条件的一行摘要，给搜索页顶部提示条用；无条件返回空串。 */
export function searchFilterSummary(q: SearchQuery): string {
  const parts: string[] = [];
  if (q.year !== undefined) parts.push(String(q.year));
  else if (q.yearMin !== undefined || q.yearMax !== undefined) {
    parts.push(`${q.yearMin ?? ''}–${q.yearMax ?? ''}`);
  }
  if (q.types.length) parts.push(q.types.join('/'));
  if (q.areas.length) parts.push(q.areas.join('/'));
  if (q.excludes.length) parts.push(`排除 ${q.excludes.map((e) => `-${e}`).join(' ')}`);
  return parts.join(' · ');
}

/** 该结果是否通过过滤；缺失元数据一律放行（对齐上游 SearchQuery.accepts）。 */
export function acceptsSearchResult(q: SearchQuery, item: SearchResultMeta): boolean {
  const lowerName = String(item.name ?? '').toLowerCase();
  for (const word of q.excludes) {
    if (lowerName.includes(word)) return false;
  }
  const yearMatch = /\d{4}/.exec(String(item.year ?? ''));
  const itemYear = yearMatch ? Number(yearMatch[0]) : undefined;
  if (q.year !== undefined) {
    if (itemYear !== undefined && itemYear !== q.year) return false;
  } else if (q.yearMin !== undefined || q.yearMax !== undefined) {
    if (itemYear !== undefined) {
      if (q.yearMin !== undefined && itemYear < q.yearMin) return false;
      if (q.yearMax !== undefined && itemYear > q.yearMax) return false;
    }
  }
  const type = String(item.type ?? '').trim().toLowerCase();
  if (q.types.length && type && !q.types.some((t) => type.includes(t))) return false;
  const area = String(item.area ?? '').trim().toLowerCase();
  if (q.areas.length && area && !q.areas.some((a) => area.includes(a))) return false;
  return true;
}
