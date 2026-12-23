/**
 * 弹幕查询候选词、集号输入框与候选显示压缩（移植上游
 * `services/danmaku/danmaku_query.dart` + `matching/episode_normalizer.dart` 核心口径）。
 *
 * 纯规则，不依赖 DOM / Tauri，便于独立自检。
 */

const CN_DIGITS: Record<string, number> = {
  零: 0, 〇: 0, 一: 1, 二: 2, 两: 2, 兩: 2, 三: 3, 四: 4,
  五: 5, 六: 6, 七: 7, 八: 8, 九: 9,
};

export function chineseNumberToInt(raw: string): number | null {
  const s = (raw ?? '').trim();
  if (!s) return null;
  if (/^\d+$/.test(s)) return parseInt(s, 10);
  if (!/^[零〇一二两兩三四五六七八九十百]+$/.test(s)) return null;
  let total = 0;
  let section = 0;
  let digit = 0;
  let hasDigit = false;
  for (const ch of s) {
    if (ch in CN_DIGITS) {
      digit = CN_DIGITS[ch];
      hasDigit = true;
    } else if (ch === '十') {
      section += (digit || 1) * 10;
      digit = 0;
      hasDigit = true;
    } else if (ch === '百') {
      section += (digit || 1) * 100;
      digit = 0;
      hasDigit = true;
    }
  }
  if (!hasDigit) return null;
  total += section + digit;
  return total > 0 ? total : null;
}

function fullToHalf(s: string): string {
  return (s ?? '')
    .replace(/[\uFF01-\uFF5E]/g, (m) => String.fromCharCode(m.charCodeAt(0) - 0xfee0))
    .replace(/\u3000/g, ' ');
}

export function normalizeEpisodeInfo(raw: string): { season?: number; episode?: number } {
  const s = fullToHalf(raw ?? '').trim();
  if (!s) return {};
  let season: number | undefined;
  let episode: number | undefined;

  const sex = /(?:[Ss](?:eason)?\s*(\d{1,2})\s*[Ee]\s*(\d{1,4})|(\d{1,2})\s*[xX]\s*(\d{1,4}))/.exec(s);
  if (sex) {
    season = parseInt(sex[1] ?? sex[3], 10);
    episode = parseInt(sex[2] ?? sex[4], 10);
    return { season, episode };
  }
  const seasonMatch = /第\s*(\d{1,2}|[一二两兩三四五六七八九十]+)\s*季/.exec(s);
  if (seasonMatch) season = chineseNumberToInt(seasonMatch[1]) ?? undefined;

  const epMatch = /(?:第\s*(\d{1,4}|[零〇一二两兩三四五六七八九十百]+)\s*[集话話期章]|E\s*(\d{1,4})|更新至\s*(\d{1,4})|全\s*(\d{1,4})\s*[集话話期]?)/i.exec(s);
  if (epMatch) {
    const g = epMatch[1] ?? epMatch[2] ?? epMatch[3] ?? epMatch[4];
    episode = chineseNumberToInt(g) ?? undefined;
  } else if (/^\d{1,4}$/.test(s)) {
    const n = parseInt(s, 10);
    if (n < 1900 || n > 2099) episode = n;
  } else {
    // 尾部纯数字（如「斗破苍穹 212」），排除年份。
    const tail = /(?:^|[\s_\-.·])(?:第)?(\d{1,4})\s*$/.exec(s);
    if (tail) {
      const n = parseInt(tail[1], 10);
      if (n < 1900 || n > 2099) episode = n;
    }
  }
  return { season, episode };
}

function segment(s: string): string {
  for (const part of s.split(/[-/~·:：|_]/)) {
    const t = part.trim();
    if (t) return t;
  }
  return s;
}

/** 生成搜索候选词（去重、按原意优先，最长优先在前；最多 6 个）。 */
export function danmakuQueryCandidates(raw: string): string[] {
  if (!raw) return [];
  const base = fullToHalf(raw).trim();
  const seen = new Set<string>();
  const out: string[] = [];
  const push = (v0: string) => {
    const v = v0.trim();
    if (v.length >= 2 && !seen.has(v)) {
      seen.add(v);
      out.push(v);
    }
  };

  push(base);
  const noEp = base
    .replace(/\s*(?:第)?\d+[集话期章]\s*$/, '')
    .replace(/\s*全\d+[集话]\s*$/, '')
    .replace(/\s*更新至\s*\d+\s*$/, '')
    .trim();
  push(noEp);
  const pureBase = base.replace(/[^\p{L}\p{N}]+/gu, '');
  const pureNoEp = noEp.replace(/[^\p{L}\p{N}]+/gu, '');
  push(pureNoEp);
  push(pureBase);
  push(segment(noEp));
  push(segment(base));
  return out.slice(0, 6);
}

export interface EpisodeInput {
  season?: number;
  ep?: string;
}

/** 解析「集」输入框内容；认不出来返回空对象（调用方回退「从资源名提取」）。 */
export function parseEpisodeInput(raw: string): EpisodeInput {
  const info = normalizeEpisodeInfo(raw);
  return {
    season: info.season,
    ep: info.episode === undefined ? undefined : String(info.episode),
  };
}

/** 「集」输入框初值（由资源名生成）：`S01E10` → `S1E10`；`第10集`/末尾数字 → `10`。 */
export function episodeFieldFromName(name: string): string {
  const info = normalizeEpisodeInfo(name);
  if (info.season !== undefined && info.episode !== undefined) {
    return `S${info.season}E${String(info.episode).padStart(2, '0')}`;
  }
  return info.episode === undefined ? '' : String(info.episode);
}

/** 弹幕候选显示压缩：`斗破苍穹年番 第212话` → `斗破苍穹年番 · 第212集`。 */
export function formatCandidateLabel(args: {
  title?: string;
  episodeTitle?: string;
  episodeNumber?: string;
}): string {
  const raw = fullToHalf((args.title ?? '').trim());
  const ym = /[（(\[]?\s*((?:19|20)\d{2})\s*[）)\]]?/.exec(raw);
  const year = ym ? ym[1] : '';
  const num = (args.episodeNumber ?? '').trim();
  const epTitle = args.episodeTitle ?? '';
  const epNumFromTitle = normalizeEpisodeInfo(epTitle).episode;
  const ep = epNumFromTitle !== undefined
    ? String(epNumFromTitle)
    : (/^\d{1,4}$/.test(num)
      ? String(parseInt(num, 10))
      : (normalizeEpisodeInfo(raw).episode !== undefined
        ? String(normalizeEpisodeInfo(raw).episode)
        : ''));
  const season = normalizeEpisodeInfo(raw).season ?? normalizeEpisodeInfo(epTitle).season;
  let name = raw
    .replace(/[（(\[]\s*(?:19|20)\d{2}\s*[）)\]]/g, ' ')
    .replace(/\bfrom\s*[^\s（()\u4e00-\u9fa5]+/gi, ' ')
    .replace(/[（(\[【]\s*(?:3D)?(?:动漫|动画|国漫|日漫|电视剧|电影|综艺|纪录片|TV|OVA)\s*[）)\]】]/gi, ' ')
    .replace(/第\s*(?:[0-9零〇一二三四五六七八九十百两兩]+)\s*[季部]/g, ' ')
    .replace(/[Ss](?:eason)?\s*\d{1,2}\s*[Ee]\s*\d{1,4}/g, ' ')
    .replace(/[Ss]\s*\d{1,2}(?![0-9A-Za-z])/g, ' ')
    .replace(/第\s*(?:[0-9零〇一二三四五六七八九十百两兩]+)\s*[集话話期]/g, ' ')
    .replace(/(?:更新至|全)\s*\d{1,4}\s*[集话期]?/g, ' ')
    .replace(/\s{2,}/g, ' ')
    .replace(/[\s\-–—·:：|]+$/, '')
    .trim();
  if (!name) name = raw;
  const nameFromEp = !name;
  if (nameFromEp) name = epTitle.trim();
  if (!name) return '';
  const parts = [year ? `${name}（${year}）` : name];
  if (season !== undefined) parts.push(`第${season}季`);
  if (ep && !nameFromEp) parts.push(`第${ep}集`);
  return parts.join(' · ');
}
