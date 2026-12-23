/**
 * 外部弹幕接口的纯函数（对齐上游 `lib/services/danmaku/danmaku_endpoints.dart`）：
 * 地址归一、自定义接口解析、内置清单合并、候选番剧排序与来源多样性展开、
 * 候选集号提取与排序。无副作用，可独立自检。
 */
import { matchEpisodes, normalizeEpisodeInfo } from './matching-rules';

export interface DanmakuEndpoint {
  name: string;
  url: string;
  enabled: boolean;
}

export interface DanmakuAnime {
  source: string;
  animeId: string;
  title: string;
  episodeCount: number;
  [key: string]: unknown;
}

export interface DanmakuCandidate {
  episodeTitle: string;
  episodeNumber?: string | number | null;
  [key: string]: unknown;
}

const SCHEME_RE = /^[a-z][a-z0-9+.-]*:\/\//i;
const HOST_CHARS_RE = /^[A-Za-z0-9.\-:@[\]%]+$/;
const TRAILING_SLASH_RE = /\/+$/;
const WWW_RE = /^www\./i;
const NON_LETTER_NUMBER = /[^\p{L}\p{N}]+/gu;

/** 上游内置弹幕接口清单（默认仅启用「炊烟袅袅」，其余按需开启）。 */
export const BUILTIN_DANMAKU_ENDPOINTS: readonly DanmakuEndpoint[] = [
  { name: '炊烟袅袅', url: 'https://danmu.cynn.top/cynnsq', enabled: true },
  { name: 'LogVar', url: 'https://dm.abai.ccwu.cc/abai', enabled: false },
  { name: '御坂', url: 'https://dmk.abai.ccwu.cc/api/v1/abaibai', enabled: false },
  { name: 'Lily', url: 'https://danmu.lily.lat/lilyemby', enabled: false },
  { name: 'Lily', url: 'https://danmu.longemby.com/lilyemby', enabled: false },
  { name: '墨云阁', url: 'https://danmu.wangziyang.top/020116', enabled: false },
  { name: '麦当劳', url: 'https://logo.saodu.work:8888', enabled: false },
  { name: '麦当劳', url: 'https://ybdm.saodu.wang:9999/api/v1/IN5H9udKhmMMklvDYVPs', enabled: false },
  { name: 'W佬', url: 'https://dm.660505.xyz:8443/a123456', enabled: false },
  { name: '稳健', url: 'https://dandan.wenjian.de/wenjian', enabled: false },
  { name: '鸢尾 Iris', url: 'https://justdanmu.irisnb.com/iris-danmu', enabled: false },
  { name: '夏天', url: 'https://dm.wodenas.xin/xiatianemby', enabled: false },
  { name: 'Uncle Joel', url: 'https://dmfl.us.ci', enabled: false },
  { name: '小助理', url: 'https://danmu.qianting168.com/456765847636987622146901', enabled: false },
  { name: '睡觉', url: 'https://danmu.0000996.xyz', enabled: false },
  { name: '晨曦', url: 'https://dm.199333.xyz/dm', enabled: false },
  { name: '乔蒂深', url: 'https://logvarrn.278612356.xyz/steven', enabled: false },
  { name: '乔蒂深', url: 'https://logvardm.278612356.xyz/steven', enabled: false },
  { name: 'dx.sld.tw', url: 'https://dx.sld.tw', enabled: false },
  { name: 'dm.626258.xyz', url: 'https://dm.626258.xyz', enabled: false },
  { name: 'dmapi.6565n.xyz', url: 'https://dmapi.6565n.xyz', enabled: false },
  { name: '88920.dpdns.org', url: 'https://88920.dpdns.org', enabled: false },
  { name: 'logvar.hhht.cc.cd', url: 'https://logvar.hhht.cc.cd', enabled: false },
  { name: 'logvar-danmu.rinrin.top', url: 'https://logvar-danmu.rinrin.top', enabled: false },
  { name: 'Dm.lJiaoVm.com', url: 'https://Dm.lJiaoVm.com/luosen', enabled: false },
  { name: 'logvar-rinrin.netlify.app', url: 'https://logvar-rinrin.netlify.app/r1NYa9i', enabled: false },
  { name: 'danmu-api-five-pink', url: 'https://danmu-api-five-pink.vercel.app/999999', enabled: false },
  { name: 'logdanmu.kongcheng666', url: 'https://logdanmu.kongcheng666.dpdns.org/a123456', enabled: false },
];

export const defaultDanmakuEndpoints = (): DanmakuEndpoint[] =>
  BUILTIN_DANMAKU_ENDPOINTS.map((e) => ({ ...e }));

/**
 * 地址归一：去空白、去尾斜杠、无 scheme 补 https://；
 * 非法（无主机名 / 非 http(s) / 非 ASCII 主机）→ ''。
 * 先按原文校验主机段，避免把「不是地址的一行」误当合法接口。
 */
export function normalizeEndpointBase(raw: string): string {
  const s = raw.trim();
  if (!s) return '';
  const withScheme = SCHEME_RE.test(s) ? s : `https://${s}`;
  const hostPart = withScheme.replace(SCHEME_RE, '').split(/[/?#]/)[0] ?? '';
  if (!hostPart || !HOST_CHARS_RE.test(hostPart)) return '';
  let parsed: URL;
  try {
    parsed = new URL(withScheme);
  } catch {
    return '';
  }
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return '';
  if (!parsed.hostname) return '';
  return withScheme.replace(TRAILING_SLASH_RE, '');
}

/** 显示名兜底：host（去 www. 前缀）。 */
export function endpointLabel(url: string): string {
  const base = normalizeEndpointBase(url);
  if (!base) return '';
  try {
    return new URL(base).hostname.replace(WWW_RE, '');
  } catch {
    return '';
  }
}

/** 拼接口路径（base 先归一；path 以 / 开头）。 */
export function joinApi(base: string, path: string): string {
  return normalizeEndpointBase(base) + path;
}

export function isBuiltinEndpoint(url: string): boolean {
  const n = normalizeEndpointBase(url);
  if (!n) return false;
  return BUILTIN_DANMAKU_ENDPOINTS.some((e) => normalizeEndpointBase(e.url) === n);
}

/**
 * 解析自定义接口文本（一行一个）：
 * `名字@https://host/token` 或 `https://host/token`（名字缺省取 host）；
 * 空行 / `#` 注释 / 非法地址忽略；同地址去重（先出现者优先）。
 */
export function parseCustomEndpoints(text: string): DanmakuEndpoint[] {
  const out: DanmakuEndpoint[] = [];
  const seen = new Set<string>();
  for (const rawLine of text.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith('#')) continue;
    const at = line.lastIndexOf('@');
    let name = '';
    let url = line;
    if (at > 0) {
      const tail = line.slice(at + 1).trim();
      if (SCHEME_RE.test(tail)) {
        name = line.slice(0, at).trim();
        url = tail;
      }
    }
    const base = normalizeEndpointBase(url);
    if (!base || seen.has(base)) continue;
    seen.add(base);
    out.push({ name: name || endpointLabel(base), url: base, enabled: true });
  }
  return out;
}

/** 合成新接口清单 = 内置项（保留既有开关状态）+ 自定义文本解析结果。 */
export function mergeEndpoints(
  current: DanmakuEndpoint[],
  customText: string,
): DanmakuEndpoint[] {
  const enabledOf = new Map<string, boolean>();
  for (const e of current) {
    const n = normalizeEndpointBase(e.url);
    if (n) enabledOf.set(n, e.enabled);
  }
  const out: DanmakuEndpoint[] = [];
  for (const e of BUILTIN_DANMAKU_ENDPOINTS) {
    const n = normalizeEndpointBase(e.url);
    if (!n) continue;
    out.push({ name: e.name, url: n, enabled: enabledOf.get(n) ?? e.enabled });
  }
  const seen = new Set(out.map((e) => e.url));
  for (const c of parseCustomEndpoints(customText)) {
    if (seen.has(c.url)) continue;
    seen.add(c.url);
    out.push({ ...c, enabled: enabledOf.get(c.url) ?? true });
  }
  return out;
}

/** 自定义文本回显：从当前清单里挑出非内置项 → 每行 `名字@URL`。 */
export function customEndpointsText(current: DanmakuEndpoint[]): string {
  return current
    .filter((e) => !isBuiltinEndpoint(e.url))
    .map((e) => `${e.name.trim() || endpointLabel(e.url)}@${normalizeEndpointBase(e.url)}`)
    .join('\n');
}

function fullToHalf(s: string): string {
  return s.replace(/[\uFF01-\uFF5E]/g, (ch) =>
    String.fromCharCode(ch.charCodeAt(0) - 0xfee0),
  ).replace(/\u3000/g, ' ');
}

/** 标题净化：全角转半角 + 去所有非字母数字（用于匹配度打分）。 */
export function cleanTitle(s: string): string {
  return fullToHalf(s).toLowerCase().replace(NON_LETTER_NUMBER, '');
}

/** 从资源名 / 剧名里提取季号（第2季 / Season 2 / S01 → 2 / 1；取不到 → null）。 */
export function seasonOf(name: string): number | null {
  const season = normalizeEpisodeInfo(name).season;
  return season != null && season >= 1 && season <= 99 ? season : null;
}

/** 标题季号与期望季的契合度：0 = 同季 / 1 = 无季信息 / 2 = 不同季。 */
export function seasonRankOf(title: string, season?: number | null): number {
  const t = seasonOf(title);
  if (t == null || season == null) return 1;
  return t === season ? 0 : 2;
}

interface RankedAnime {
  anime: DanmakuAnime;
  rank: number;
  seasonRank: number;
  episodeCount: number;
  index: number;
}

/**
 * 候选番剧排序 + 去重（同来源同名的只留首个）：
 * 档 0 = 净化后完全同名；档 1 = 一方包含另一方；档 2 = 其它。
 * 给了期望季号时同季排前、不同季排后；同档同季内 `episodeCount` 多者优先。
 */
export function rankDanmakuAnimes(
  list: DanmakuAnime[],
  keyword: string,
  season?: number | null,
): DanmakuAnime[] {
  const k = cleanTitle(keyword);
  const seen = new Set<string>();
  const items: RankedAnime[] = [];
  list.forEach((a, idx) => {
    const key = `${a.source}::${a.title}`;
    if (seen.has(key)) return;
    seen.add(key);
    const t = cleanTitle(a.title);
    const rank = !k || !t ? 2 : t === k ? 0 : t.includes(k) || k.includes(t) ? 1 : 2;
    items.push({
      anime: a,
      rank,
      seasonRank: seasonRankOf(a.title, season),
      episodeCount: a.episodeCount,
      index: idx,
    });
  });
  items.sort((x, y) => {
    let c = x.rank - y.rank;
    if (c !== 0) return c;
    c = x.seasonRank - y.seasonRank;
    if (c !== 0) return c;
    if (season != null) {
      c = y.episodeCount - x.episodeCount;
      if (c !== 0) return c;
    }
    return x.index - y.index;
  });
  return items.map((x) => x.anime);
}

/** 展开剧集列表时挑前 N 部：来源多样性优先（每个来源先取第一部，再按序补足）。 */
export function pickAnimesForExpand(list: DanmakuAnime[], max: number): DanmakuAnime[] {
  const out: DanmakuAnime[] = [];
  const used = new Set<string>();
  const take = (a: DanmakuAnime) => {
    if (out.length >= max) return;
    const key = `${a.source}::${a.animeId}`;
    if (used.has(key)) return;
    used.add(key);
    out.push(a);
  };
  for (const a of list) {
    if (out.length >= max) break;
    if (!out.some((x) => x.source === a.source)) take(a);
  }
  for (const a of list) {
    if (out.length >= max) break;
    take(a);
  }
  return out;
}

function isAsciiAlnum(c: number): boolean {
  return (c >= 0x30 && c <= 0x39) || (c >= 0x41 && c <= 0x5a) || (c >= 0x61 && c <= 0x7a);
}

/** 找到文本里第一个「独立数字」（前后都不是 ASCII 字母数字），超长视为无。 */
function looseNumber(text: string, maxDigits: number): string | null {
  const re = /\d+/g;
  for (let m = re.exec(text); m; m = re.exec(text)) {
    const before = m.index > 0 ? text.charCodeAt(m.index - 1) : 0;
    const after = m.index + m[0].length < text.length ? text.charCodeAt(m.index + m[0].length) : 0;
    if (isAsciiAlnum(before) || isAsciiAlnum(after)) continue;
    if (m[0].length > maxDigits) continue;
    return m[0];
  }
  return null;
}

function positive(raw: string | number | null | undefined): number | null {
  if (raw == null) return null;
  const n = Number(String(raw).trim());
  return Number.isInteger(n) && n > 0 ? n : null;
}

/** 从候选里提集号（null = 没集号）：接口 `episodeNumber` 优先，其次标题显式写法。 */
export function epNumberOf(c: DanmakuCandidate): number | null {
  const num = positive(c.episodeNumber);
  if (num != null) return num;
  const t = (c.episodeTitle ?? '').trim();
  if (!t) return null;
  const normalized = normalizeEpisodeInfo(t).episode;
  if (normalized != null) return normalized;
  const tail = looseNumber(t, 4);
  if (tail == null || /^(?:19|20)\d{2}$/.test(tail)) return null;
  return positive(tail);
}

/** 候选是否为「第 targetEp 集」—— 接口集号字段优先，标题显式集号兜底。 */
export function candidateMatchesEp(c: DanmakuCandidate, targetEp: string): boolean {
  const t = targetEp.replace(/^0+/, '').trim();
  if (!t) return false;
  const n = epNumberOf(c);
  if (n != null) return `${n}` === t;
  return matchEpisodes(targetEp, c.episodeTitle ?? '');
}

/** 候选列表显示排序：有集数的按集号升序排前面，没集数的保持原顺序放后面。 */
export function sortCandidatesByEp<T extends DanmakuCandidate>(list: T[]): T[] {
  const withEp: { candidate: T; ep: number; index: number }[] = [];
  const noEp: { candidate: T; index: number }[] = [];
  list.forEach((candidate, index) => {
    const n = epNumberOf(candidate);
    if (n == null) noEp.push({ candidate, index });
    else withEp.push({ candidate, ep: n, index });
  });
  withEp.sort((a, b) => a.ep - b.ep || a.index - b.index);
  return [...withEp.map((x) => x.candidate), ...noEp.map((x) => x.candidate)];
}

const STORE_KEY = 'misatv.danmakuEndpoints';
const LEGACY_KEY = 'misatv.danmakuUrls';

/**
 * 读取结构化弹幕接口清单。
 * - 首次使用（既无新配置也无旧配置）：对齐上游默认启用「炊烟袅袅」；
 * - 存在旧 `misatv.danmakuUrls`：把旧接口迁移为自定义项，其余内置项保持关闭，
 *   不突然引入用户未配置过的接口；
 * - 已保存结构化清单：直接返回。
 */
export function readDanmakuEndpoints(): DanmakuEndpoint[] {
  try {
    const raw = localStorage.getItem(STORE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed) && parsed.length) {
        return parsed
          .filter((e) => e && typeof e.url === 'string' && normalizeEndpointBase(e.url))
          .map((e) => ({
            name: String(e.name || endpointLabel(e.url)),
            url: normalizeEndpointBase(e.url),
            enabled: Boolean(e.enabled),
          }));
      }
    }
  } catch {
    // 损坏的本地配置回退默认清单
  }
  let legacy = '';
  try {
    legacy = localStorage.getItem(LEGACY_KEY) ?? '';
  } catch {
    // 隐私模式忽略
  }
  if (!legacy.trim()) return defaultDanmakuEndpoints();
  const custom = legacy
    .split(/[\n,;]+/)
    .map((s) => s.trim())
    .filter(Boolean)
    .join('\n');
  return mergeEndpoints(
    defaultDanmakuEndpoints().map((e) => ({ ...e, enabled: false })),
    custom,
  );
}

/** 保存结构化弹幕接口清单并清理旧键。 */
export function saveDanmakuEndpoints(list: DanmakuEndpoint[]): void {
  try {
    localStorage.setItem(STORE_KEY, JSON.stringify(list));
    localStorage.removeItem(LEGACY_KEY);
  } catch {
    // 隐私模式忽略
  }
}
