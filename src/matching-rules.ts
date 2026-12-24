/**
 * 上游 matching / player 纯规则层的 TypeScript 移植（v2.72）。
 *
 * 来源（yagami-hue/MisaTV）：
 * - lib/services/matching/text_key.dart
 * - lib/services/matching/title_matching.dart
 * - lib/services/matching/episode_normalizer.dart
 * - lib/services/matching/source_ranking.dart（清晰度桶）
 * - lib/services/download/download_identity.dart（可信剧集 token）
 * - lib/services/player/episode_target.dart
 * - lib/services/player/track_language.dart
 * - lib/services/player/network_speed_smoother.dart
 *
 * 约束：本文件不读写 AppState、不碰 DOM、不发起网络请求，可独立自检。
 * 语义与上游保持一致：季/续作冲突优先，拒绝数组下标作为可信集身份。
 */

// ---------------------------------------------------------------------------
// text_key.dart
// ---------------------------------------------------------------------------

/** 全角转半角（覆盖标题中最常见的全角区间）+ 全角空格。 */
export function normalizeWidth(value: string): string {
  return value
    .replace(/[\uFF01-\uFF5E]/g, (ch) => String.fromCharCode(ch.charCodeAt(0) - 0xFEE0))
    .replace(/\u3000/g, ' ');
}

/** 紧凑键：小写并去掉所有非字母数字，用于比较与去重。 */
export function compactTitle(value: string): string {
  return normalizeWidth(value).toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');
}

const CHINESE_DIGITS: Record<string, number> = {
  零: 0, 〇: 0, 一: 1, 二: 2, 两: 2, 兩: 2, 三: 3, 四: 4, 五: 5,
  六: 6, 七: 7, 八: 8, 九: 9,
};

/** 中文数字（一~九十九 / 一百二十三）→ 整数；无法识别返回 null。 */
export function parseChineseNumber(value: string): number | null {
  const text = value.trim();
  if (!text) return null;
  if (/^\d+$/.test(text)) return Number.parseInt(text, 10);
  let total = 0;
  let current = 0;
  let matched = false;
  for (const char of text) {
    const digit = CHINESE_DIGITS[char];
    if (digit !== undefined) { current = digit; matched = true; continue; }
    if (char === '十') { total += (current === 0 ? 1 : current) * 10; current = 0; matched = true; continue; }
    if (char === '百') { total += (current === 0 ? 1 : current) * 100; current = 0; matched = true; continue; }
    return null;
  }
  const result = total + current;
  return matched && result > 0 ? result : null;
}

// ---------------------------------------------------------------------------
// title_matching.dart
// ---------------------------------------------------------------------------

const HTML_TAG = /<[^>]*>/g;
const QUOTED_TITLE = /《([^》]+)》/;
const METADATA_TAG = /[【\[（(]([^】\]）)]*)[】\]）)]/g;
const METADATA_VALUE = /^(?:\d{4}|\d*[kp]|hd|hd中字|1080p|2160p|4k|国语|國語|粤语|粵語|日语|日語|英语|英語|中字|中英双字|简体|繁体|超清|高清|蓝光|藍光|完整版|全集|完结|完結|无删减|無刪減|独播|獨播|抢先|搶先|杜比|hdr|内嵌字幕|內嵌字幕|3d|动漫|动画|国漫|日漫|电视剧|电影|综艺|纪录片|tv|ova|臻彩|真彩|原画|高码率|臻享|抢鲜|修复版|修復版|国配|台配|英字)(?:[\s+/·-].*)?$/i;
const EPISODE_NUMBER = '[0-9零〇一二三四五六七八九十百两兩]+';
const EPISODE_SUFFIX = new RegExp(
  `(?:第\\s*${EPISODE_NUMBER}\\s*[集话話回]|(?:剧集|劇集)?更新(?:至|到)?\\s*${EPISODE_NUMBER}|全\\s*${EPISODE_NUMBER}\\s*[集话話]|[0-9]+\\s*[-~～至]\\s*[0-9]+\\s*[集话話]?).*$`,
  'is',
);
const EPISODE_CODE_SUFFIX = /(?:\bS\d{1,2}\s*E(?:P)?\d{1,4}\b|\bE(?:P)?\d{1,4}\b|\b\d{1,2}x\d{1,4}\b)\s*$/i;
const RELEASE_NOISE = /\b(?:2160p|1440p|1080p|1080i|720p|576p|480p|4k|8k|uhd|hdr10\+?|hdr|hevc|x265|x264|av1|web-?dl|web-?rip|bluray|blu-?ray|remux|bdrip|hdtv)\b/gi;
const EPISODE_CODE = /\bS\d{1,2}\s*E(?:P)?\d{1,4}\b|\bE(?:P)?\d{1,4}\b|\b\d{1,2}x\d{1,4}\b/gi;
const STATUS_SUFFIX = /(?:\s*(?:全\s*\d+\s*[集话話]|更新(?:至|到)\s*(?:第)?\s*\d+\s*[集话話]?|已?完结|已?完結|全集))\s*$/i;

/** 搜索标题清洗：去掉发布标签/更新状态/剧集后缀；保留季数标记做隔离。 */
export function movieSearchTitle(value: string): string {
  let title = normalizeWidth(value).replace(HTML_TAG, '').trim();
  const quoted = QUOTED_TITLE.exec(title);
  if (quoted) {
    const rest = title.slice(quoted.index + quoted[0].length);
    if (EPISODE_SUFFIX.test(rest)) title = quoted[1];
  }
  title = title.replace(METADATA_TAG, (match, inner: string) => (METADATA_VALUE.test(inner.trim()) ? ' ' : match));
  title = title.replace(RELEASE_NOISE, ' ');
  title = title.replace(EPISODE_CODE, ' ');
  title = title.replace(new RegExp(EPISODE_SUFFIX.source, 'gis'), ' ');
  title = title.replace(new RegExp(EPISODE_CODE_SUFFIX.source, 'gi'), ' ');
  title = title
    .replace(/(?:全集|完整版|无删减|無刪減|在线观看|在線觀看|一口气看完|一口氣看完).*$/, ' ')
    .replace(/\s+/g, ' ')
    .replace(/\s*\.\s*/g, '.')
    .replace(/\.{2,}/g, '.')
    .trim();
  title = title.replace(/^[\s《》「」『』:：-]+|[\s《》「」『』:：,，。._—-]+$/, '').trim();
  return title || value.trim();
}

/** 跨源去重键：清洗发布标签与状态，保留具体集号（前导零归一）。 */
export function searchDedupeKey(name: string, year = ''): string {
  let title = normalizeWidth(name).replace(HTML_TAG, '').trim();
  title = title.replace(METADATA_TAG, (match, inner: string) => (METADATA_VALUE.test(inner.trim()) ? ' ' : match));
  title = title.replace(RELEASE_NOISE, ' ');
  title = title.replace(new RegExp(STATUS_SUFFIX.source, 'i'), ' ');
  title = title.replace(/第\s*0*(\d+)\s*([集话話期回])/g, (_m, n: string, u: string) => `第${n}${u}`);
  title = title.replace(/[Ss]\s*0*(\d{1,2})\s*[Ee]\s*0*(\d{1,4})/g, (_m, s: string, e: string) => `S${s}E${e}`);
  const key = compactTitle(title);
  return `${key || compactTitle(name)}|${year.trim()}`;
}

/** Sørensen–Dice 2-gram 相似度（适合中英混合短标题）。 */
export function diceCoefficient(a: string, b: string): number {
  if (a === b) return 1;
  if (a.length < 2 || b.length < 2) return 0;
  const grams = new Map<string, number>();
  for (let i = 0; i < a.length - 1; i++) {
    const g = a.slice(i, i + 2);
    grams.set(g, (grams.get(g) ?? 0) + 1);
  }
  let intersection = 0;
  for (let i = 0; i < b.length - 1; i++) {
    const g = b.slice(i, i + 2);
    const count = grams.get(g) ?? 0;
    if (count > 0) { grams.set(g, count - 1); intersection++; }
  }
  return (2 * intersection) / (a.length - 1 + b.length - 1);
}

function seasonOf(value: string): number | null {
  const cn = /第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*[季部]/.exec(value);
  if (cn) return parseChineseNumber(cn[1]);
  const en = /(?:^|[^a-z0-9])s(?:eason)?\s*0*(\d{1,2})(?![0-9])/i.exec(value);
  if (en) return Number.parseInt(en[1], 10);
  return null;
}

/** 标题相似度 0–100；0 只表示排序靠后，不代表结果必须丢弃。 */
export function searchTitleScore(query: string, candidate: string): number {
  const title = movieSearchTitle(query);
  const queryKey = compactTitle(title);
  const rawSource = normalizeWidth(candidate);
  const raw = compactTitle(candidate);
  const clean = compactTitle(movieSearchTitle(candidate));
  if (!queryKey || !raw) return 0;
  if (raw === queryKey) return 100;

  const qSeason = seasonOf(title);
  const cSeason = seasonOf(rawSource);
  if (qSeason !== null && cSeason !== null && qSeason !== cSeason) return 0;

  if (/^[a-z]{1,3}$/.test(title.toLowerCase())) {
    const escaped = title.toLowerCase().replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    if (!new RegExp(`(?:^|[^a-z])${escaped}(?:$|[^a-z])`).test(rawSource.toLowerCase())) return 0;
  }

  const clip = /解说|解說|速看|预告|預告|片段|首播|第\s*[0-9零一二三四五六七八九十百]+\s*[集话話]/.test(rawSource);
  const penalty = clip ? 15 : 0;

  if (!raw.includes(queryKey) && !clean.includes(queryKey)) {
    const digitEndA = /(?:^|\D)(\d+)$/.exec(queryKey)?.[1];
    const digitEndB = /(?:^|\D)(\d+)$/.exec(clean)?.[1];
    if (digitEndA !== digitEndB && (digitEndA !== undefined || digitEndB !== undefined)) return 0;
    const similarity = diceCoefficient(queryKey, clean);
    if (similarity >= 0.75) return Math.max(1, Math.round(similarity * 70) - penalty);
    return 0;
  }

  const base = clean === queryKey ? 90 : (raw.startsWith(queryKey) ? 75 : 60);
  return Math.max(1, base - penalty);
}

// ---------------------------------------------------------------------------
// episode_normalizer.dart
// ---------------------------------------------------------------------------

export interface EpisodeInfo {
  raw: string;
  season?: number;
  episode?: number;
  episodeEnd?: number;
  dateOrdinal?: string;
  isSpecial: boolean;
  cleanTitle: string;
}

const SPECIAL = /(?:^|[^\p{L}\p{N}])(?:SP|OVA|OAD|特别篇|番外篇?|彩蛋|花絮|前传)/iu;
const SPECIAL_NUMBER = /(?:SP|OVA|OAD|特别篇|番外篇?)\s*0*(\d{1,3})/i;
const SEASON_CODE = /\bS(?:EASON)?\s*0*(\d{1,2})(?=[Ee\D]|$)/i;
const SEASON_CN = /第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*[季部]/u;
const DATE_SEPARATED = /(?:^|\D)((?:19|20)\d{2})[-.年/](1[0-2]|0?[1-9])[-.月/]([12]\d|3[01]|0?[1-9])[日号期\s]?/u;
const DATE_COMPACT = /(?:^|\D)((?:19|20)\d{2})(0[1-9]|1[0-2])(0[1-9]|[12]\d|3[01])(?=\D|$)/u;
const NORM_EPISODE_CODE = /\b(?:S\s*\d{1,2}\s*)?E(?:P)?\s*0*(\d{1,4})(?:\s*[-~+到至]\s*(?:E(?:P)?)?\s*0*(\d{1,4}))?\b/i;
const EPISODE_CROSS = /(?:^|[^\p{L}\p{N}])0*(\d{1,2})\s*[xX]\s*0*(\d{1,4})/u;
const EPISODE_CN = /第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*(?:[-~+到至连播]\s*(?:第)?\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*)?[集话話期回](?:\s*[-~+到至连播]\s*(?:第)?\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*[集话話期回]?)?/u;
const EPISODE_UPDATE = /(?:更新至|更新到|已更新至|至)\s*0*(\d{1,4})\s*[集话話期]?/u;
const EPISODE_RANGE = /(?:^|[^\p{L}\p{N}])0*(\d{1,4})\s*[-~+到至连播]\s*0*(\d{1,4})\s*(?:集|话|期)?/u;
const EPISODE_STANDALONE = /(?:^|[^\p{L}\p{N}])0*(\d{1,4})\s*(?:集|话|期)?/u;
const NOISE_TAGS = [/\[[^\]]*\]/g, /\([^)]*\)/g, /【[^】]*】/g, /（[^）]*）/g];
const NOISE_WORDS = [
  /\b(?:2160p|1440p|1080p|1080i|720p|576p|480p|4k|8k|uhd|fhd|hd|sd)\b/gi,
  /\b(?:hdr10\+?|hdr|hlg|dolby[\s._-]*(?:vision)?|dovi|dv)\b/gi,
  /(?:4k|1080p|720p|超清|高清|标清|蓝光|原画|杜比视界|杜比音效)/gi,
  /\b(?:x264|h264|x265|h265|hevc|avc|av1|vc-1|vp9|10bit|8bit)\b/gi,
  /\b(?:dts(?:-hd)?|truehd|atmos|aac(?:\d\.\d)?|flac|ac3|ddp\+?|dd|mp3)\b/gi,
  /\b(?:web-?dl|web-?rip|bluray|blu-?ray|remux|bdrip|dvdrip|hdtv|tvrip|dvd)\b/gi,
  /(?:中英双字|中文字幕|国粤双语|双语字幕|官方双语|内嵌字幕|简繁中字|纯净版|抢先版|修复版|无删减版?|未删减版?|加长版|导演剪辑版|典藏版|重制版|正片|电影版|完结|全集|连播)/gi,
  /\.(?:mkv|mp4|ts|m2ts|avi|rmvb|flv|mov|wmv|webm)$/gi,
];

/** 把原始剧集标题解析为结构化信息。 */
export function normalizeEpisodeInfo(raw: string): EpisodeInfo {
  const text = normalizeWidth(raw).trim();
  if (!text) return { raw: '', isSpecial: false, cleanTitle: '' };
  let season: number | undefined;
  let episode: number | undefined;
  let episodeEnd: number | undefined;
  let dateOrdinal: string | undefined;
  let isSpecial = false;

  if (SPECIAL.test(text)) {
    isSpecial = true;
    const sp = SPECIAL_NUMBER.exec(text);
    if (sp) episode = Number.parseInt(sp[1], 10);
  }
  const seasonCode = SEASON_CODE.exec(text);
  if (seasonCode) season = Number.parseInt(seasonCode[1], 10);
  else {
    const seasonCn = SEASON_CN.exec(text);
    if (seasonCn) season = parseChineseNumber(seasonCn[1]) ?? undefined;
  }

  const separated = DATE_SEPARATED.exec(text);
  if (separated) dateOrdinal = `${separated[1]}${separated[2].padStart(2, '0')}${separated[3].padStart(2, '0')}`;
  else {
    const compact = DATE_COMPACT.exec(text);
    if (compact) dateOrdinal = `${compact[1]}${compact[2]}${compact[3]}`;
  }

  if (episode === undefined) {
    const code = NORM_EPISODE_CODE.exec(text);
    if (code) {
      episode = Number.parseInt(code[1], 10);
      if (code[2]) episodeEnd = Number.parseInt(code[2], 10);
    }
  }
  if (episode === undefined) {
    const cross = EPISODE_CROSS.exec(text);
    if (cross) { season = Number.parseInt(cross[1], 10); episode = Number.parseInt(cross[2], 10); }
  }
  if (episode === undefined) {
    const cn = EPISODE_CN.exec(text);
    if (cn) {
      episode = parseChineseNumber(cn[1]) ?? undefined;
      const end = cn[2] ?? cn[3];
      if (end) episodeEnd = parseChineseNumber(end) ?? undefined;
    }
  }
  if (episode === undefined) {
    const update = EPISODE_UPDATE.exec(text);
    if (update) episode = Number.parseInt(update[1], 10);
  }
  if (episode === undefined && !dateOrdinal) {
    const range = EPISODE_RANGE.exec(text);
    if (range) { episode = Number.parseInt(range[1], 10); episodeEnd = Number.parseInt(range[2], 10); }
  }
  if (episode === undefined && !dateOrdinal) {
    const standalone = EPISODE_STANDALONE.exec(text);
    if (standalone) {
      const value = Number.parseInt(standalone[1], 10);
      const marked = /[集话期]/.test(standalone[0]);
      if (Number.isFinite(value) && (marked || value < 1900 || value > 2099)) episode = value;
    }
  }

  let clean = text;
  for (const p of NOISE_TAGS) clean = clean.replace(p, ' ');
  for (const p of NOISE_WORDS) clean = clean.replace(p, ' ');
  clean = clean
    .replace(/\bS\d{1,2}\s*E(?:P)?\d{1,4}\b/gi, ' ')
    .replace(/\bS(?:EASON)?\s*\d{1,2}(?![0-9A-Za-z])/gi, ' ')
    .replace(/第\s*[0-9零〇一二三四五六七八九十百两兩]+\s*[季部]/g, ' ')
    .replace(/\bE(?:P)?\s*\d{1,4}(?:\s*[-~+到至]\s*(?:E(?:P)?)?\s*\d{1,4})?\b/gi, ' ')
    .replace(/\b\d{1,2}x\d{1,4}\b/gi, ' ')
    .replace(/第\s*[0-9零〇一二三四五六七八九十百两兩]+\s*(?:[-~+到至连播]\s*(?:第)?\s*[0-9零〇一二三四五六七八九十百两兩]+\s*)?[集话話期回](?:\s*[-~+到至连播]\s*(?:第)?\s*[0-9零〇一二三四五六七八九十百两兩]+\s*[集话話期回]?)?/g, ' ')
    .replace(/(?:更新至|更新到|全)\s*\d{1,4}\s*[集话話期]?/g, ' ')
    .replace(/\s+/g, ' ')
    .replace(/\s*\.\s*/g, '.')
    .replace(/\.{2,}/g, '.')
    .replace(/^[\s.]+|[\s.]+$/g, '')
    .trim();

  return { raw: text, season, episode, episodeEnd, dateOrdinal, isSpecial, cleanTitle: clean };
}

/** 两条剧集标题是否指向同一集（季冲突/特辑冲突/区间集）。 */
export function matchEpisodes(target: string, candidate: string): boolean {
  const a = normalizeEpisodeInfo(target);
  const b = normalizeEpisodeInfo(candidate);
  if (a.isSpecial !== b.isSpecial) return false;
  if (a.dateOrdinal && b.dateOrdinal) return a.dateOrdinal === b.dateOrdinal;
  if (a.season !== undefined && b.season !== undefined && a.season !== b.season) return false;
  if (a.episode !== undefined && b.episode !== undefined) {
    if (a.episode === b.episode) return true;
    if (a.episodeEnd !== undefined && b.episode >= a.episode && b.episode <= a.episodeEnd) return true;
    if (b.episodeEnd !== undefined && a.episode >= b.episode && a.episode <= b.episodeEnd) return true;
    return false;
  }
  if (a.episode === undefined && b.episode === undefined) {
    const left = compactTitle(a.cleanTitle);
    const right = compactTitle(b.cleanTitle);
    return !!left && left === right;
  }
  return false;
}

// ---------------------------------------------------------------------------
// download_identity.dart + player/episode_target.dart
// ---------------------------------------------------------------------------

export const MOVIE_EPISODE_TOKEN = 'S-E1';

const LEGACY_SEASON_TOKEN = /^S(\d+)-E(\d+)$/;
const REGULAR_TOKEN = /^S(\d+|-)?E(\d+)$/;
const SPECIAL_TOKEN = /^SP(\d+)(?::(\d+|-))?$/;
const DATE_TOKEN = /^D(\d{4,8})$/;
const INDEX_TOKEN = /^IDX(\d+)(?:@.*)?$/;

export interface EpisodeTokenIdentity {
  season?: number;
  episode: number;
  dateOrdinal?: string;
  isSpecial: boolean;
  trusted: boolean;
}

export function parseEpisodeToken(rawToken: string): EpisodeTokenIdentity {
  const token = rawToken.trim();
  const regular = REGULAR_TOKEN.exec(token);
  if (regular) {
    const season = regular[1] && regular[1] !== '-' ? Number.parseInt(regular[1], 10) : undefined;
    return { season, episode: Number.parseInt(regular[2], 10) || 0, isSpecial: false, trusted: true };
  }
  const special = SPECIAL_TOKEN.exec(token);
  if (special) {
    const season = special[2] && special[2] !== '-' ? Number.parseInt(special[2], 10) : undefined;
    return { season, episode: Number.parseInt(special[1], 10) || 0, isSpecial: true, trusted: true };
  }
  const date = DATE_TOKEN.exec(token);
  if (date) return { episode: 0, dateOrdinal: date[1], isSpecial: false, trusted: true };
  return { episode: 0, isSpecial: false, trusted: false };
}

/** 可信 token 才返回规范形式；数组下标/未知身份返回空串（绝不回退下标）。 */
export function canonicalEpisodeToken(rawToken: string): string {
  const value = rawToken.trim();
  if (!value || INDEX_TOKEN.test(value)) return '';
  const legacy = LEGACY_SEASON_TOKEN.exec(value);
  if (legacy) return `S${legacy[1]}E${legacy[2]}`;
  const parsed = parseEpisodeToken(value);
  if (!parsed.trusted) return '';
  if (parsed.isSpecial) return `SP${parsed.episode}:${parsed.season ?? '-'}`;
  if (parsed.dateOrdinal) return `D${parsed.dateOrdinal}`;
  return parsed.season === undefined ? `S-E${parsed.episode}` : `S${parsed.season}E${parsed.episode}`;
}

/** 从剧集显示名生成统一 token；单片/正片使用 S-E1。 */
export function canonicalEpisodeTokenForName(name: string, _index = 0, singleVideo = false): string {
  const info = normalizeEpisodeInfo(name);
  if (info.dateOrdinal) return `D${info.dateOrdinal}`;
  if (info.isSpecial) return `SP${info.episode ?? 0}:${info.season ?? '-'}`;
  if (info.episode !== undefined) return info.season === undefined ? `S-E${info.episode}` : `S${info.season}E${info.episode}`;
  const trimmed = name.trim();
  if (singleVideo || !trimmed || trimmed === '正片') return MOVIE_EPISODE_TOKEN;
  return '';
}

export interface EpisodeTargetCandidate {
  name: string;
  url?: string;
  token?: string;
}

/** 按「精确名称 → 可信季+集号 → 集号」定位；返回数组下标或 null。 */
export function resolveEpisodeIndexForTarget(args: {
  episodes: EpisodeTargetCandidate[];
  name?: string;
  number?: number;
}): number | null {
  const { episodes } = args;
  const wantedName = (args.name ?? '').trim();
  if (!wantedName && args.number === undefined) return null;
  if (wantedName) {
    const exact = episodes.findIndex((e) => e.name.trim() === wantedName);
    if (exact >= 0) return exact;
    const wanted = normalizeEpisodeInfo(wantedName);
    if (wanted.episode !== undefined) {
      const matched = episodes.findIndex((e) => {
        const info = normalizeEpisodeInfo(e.name);
        return info.episode === wanted.episode && info.season === wanted.season;
      });
      if (matched >= 0) return matched;
    }
  }
  if (args.number !== undefined) {
    const byNumber = episodes.findIndex((e) => normalizeEpisodeInfo(e.name).episode === args.number);
    if (byNumber >= 0) return byNumber;
  }
  return null;
}

// ---------------------------------------------------------------------------
// matching/source_ranking.dart（清晰度桶）
// ---------------------------------------------------------------------------

export type ClarityFilter = 'all' | 'uhd4k' | 'fhd1080' | 'hd720' | 'smooth' | 'unknown';

export function clarityOfText(text: string): ClarityFilter {
  const t = text.toLowerCase();
  if (/(^|[^0-9])(2160|4k|uhd|hdr|蓝光4k)/.test(t)) return 'uhd4k';
  if (/(^|[^0-9])(1080|蓝光|高清|hd)/.test(t)) return 'fhd1080';
  if (/(^|[^0-9])720/.test(t)) return 'hd720';
  if (/流畅|标清|(^|[^0-9])(480|360|sd)/.test(t)) return 'smooth';
  return 'unknown';
}

export const CLARITY_LABELS: Record<ClarityFilter, string> = {
  all: '全部', uhd4k: '4K', fhd1080: '1080P', hd720: '720P', smooth: '流畅', unknown: '未知',
};

export interface ClarityItem {
  name?: string | null;
  remarks?: string | null;
  tag?: string | null;
}

/** 搜索结果排序 + 跨源去重：按标题相似度降序，同 key 只留最高分。 */
export function rankSearchResults<T extends ClarityItem & { name: string; year?: string | number | null }>(
  keyword: string,
  items: T[],
): T[] {
  const best = new Map<string, { item: T; score: number; order: number }>();
  items.forEach((item, order) => {
    const score = searchTitleScore(keyword, item.name);
    const key = searchDedupeKey(item.name, item.year ? String(item.year) : '');
    const prev = best.get(key);
    if (!prev || score > prev.score || (score === prev.score && order < prev.order)) {
      best.set(key, { item, score, order });
    }
  });
  return [...best.values()]
    .sort((a, b) => b.score - a.score || a.order - b.order)
    .map((x) => x.item);
}

export function clarityOfItem(item: ClarityItem): ClarityFilter {
  return clarityOfText(`${item.name ?? ''} ${item.remarks ?? ''} ${item.tag ?? ''}`);
}

/** 按清晰度桶筛选；unknown 桶表示「没有可识别清晰度」。 */
export function applyClarityFilter<T extends ClarityItem>(items: T[], filter: ClarityFilter): T[] {
  if (filter === 'all') return items;
  return items.filter((item) => clarityOfItem(item) === filter);
}

// ---------------------------------------------------------------------------
// player/track_language.dart
// ---------------------------------------------------------------------------

/** mpv 轨道语言代码 → 中文展示；und/unknown 返回空串。 */
export function trackLanguageLabel(raw: string): string {
  const v = raw.trim().toLowerCase();
  if (!v || v === 'und' || v === 'unknown') return '';
  if (v === 'chi' || v === 'zho' || v === 'chs' || v === 'cht' || v.startsWith('zh')) return '中文';
  if (v === 'eng' || v.startsWith('en')) return '英语';
  if (v === 'jpn' || v.startsWith('ja')) return '日语';
  if (v === 'kor' || v.startsWith('ko')) return '韩语';
  if (v === 'fra' || v === 'fre' || v.startsWith('fr')) return '法语';
  if (v === 'deu' || v === 'ger' || v.startsWith('de')) return '德语';
  if (v === 'spa' || v.startsWith('es')) return '西班牙语';
  if (v === 'rus' || v.startsWith('ru')) return '俄语';
  if (v === 'ita' || v.startsWith('it')) return '意大利语';
  if (v === 'por' || v.startsWith('pt')) return '葡萄牙语';
  if (v === 'ara' || v.startsWith('ar')) return '阿拉伯语';
  return raw;
}

// ---------------------------------------------------------------------------
// player/network_speed_smoother.dart
// ---------------------------------------------------------------------------

/** 播放器实时网速平滑器：中位数滤尖峰 + 不对称指数平滑。 */
export class NetworkSpeedSmoother {
  private static readonly WINDOW = 7;
  private static readonly MIN_SAMPLES = 3;
  private static readonly MAX_BITS = 1_000_000_000;
  private static readonly OUTLIER_RATIO = 4;
  private static readonly OUTLIER_DELTA = 50_000_000;
  private samples: number[] = [];
  private current = 0;

  get value(): number { return this.current; }

  reset(): void { this.samples = []; this.current = 0; }

  /** 输入 bit/s，返回平滑后的 bit/s；0 表示暂不展示。 */
  add(bits: number): number {
    if (!Number.isFinite(bits) || bits <= 0) { this.reset(); return 0; }
    const sample = Math.min(bits, NetworkSpeedSmoother.MAX_BITS);
    this.samples.push(sample);
    if (this.samples.length > NetworkSpeedSmoother.WINDOW) this.samples.shift();
    if (this.samples.length < NetworkSpeedSmoother.MIN_SAMPLES) { this.current = 0; return 0; }
    const sorted = [...this.samples].sort((a, b) => a - b);
    const median = sorted[Math.floor(sorted.length / 2)];
    let target = sample;
    if (sample > median * NetworkSpeedSmoother.OUTLIER_RATIO
        && sample - median > NetworkSpeedSmoother.OUTLIER_DELTA) target = median;
    if (this.current <= 0) { this.current = sorted[0]; return this.current; }
    const alpha = target > this.current ? 0.22 : 0.45;
    this.current = Math.round(this.current + (target - this.current) * alpha);
    return this.current;
  }
}
