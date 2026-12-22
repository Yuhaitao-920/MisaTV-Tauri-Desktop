/**
 * 自动换线 / 历史续播的集名与片名归一规则。
 * 对齐上游 `lib/services/auto_line_switch.dart` + `lib/services/history_playlist.dart`。
 */

export interface NamedEpisode {
  name: string;
  url: string;
}

export interface EpisodeLineMap {
  flags: string[];
  episodes: Record<string, NamedEpisode[]>;
}

/** `第16集` / `【16】` / `S01E16` 都归成 `n16`；日期型综艺保留完整文本。 */
export function episodeSignature(raw: string): string {
  const text = (raw ?? '').trim().toLowerCase();
  if (!text) return '';
  if (/\d{4}[-/.年]\d{1,2}[-/.月]\d{1,2}/.test(text)) {
    return text.replace(/[\s\-_:：·,，。!！?？【】\[\]()（）/.\u5e74\u6708\u65e5\u53f7]/g, '');
  }
  const se = /s\d+e(\d+)/.exec(text);
  if (se) {
    const n = Number(se[1]);
    if (Number.isFinite(n)) return `n${n}`;
  }
  const cn = /第\s*(\d{1,4})\s*[集期话]/.exec(text);
  if (cn) {
    const n = Number(cn[1]);
    if (Number.isFinite(n)) return `n${n}`;
  }
  const suffix = /(\d{1,4})\s*[集期话]/.exec(text);
  if (suffix) {
    const n = Number(suffix[1]);
    if (Number.isFinite(n)) return `n${n}`;
  }
  const bare = /^[\s【\[(（]*(\d{1,4})[\s】\])）]*$/.exec(text);
  if (bare) {
    const n = Number(bare[1]);
    if (Number.isFinite(n) && (n < 1900 || n > 2099)) return `n${n}`;
  }
  return text.replace(/[\s\-_:：·,，。!！?？【】\[\]()（）第集话期]/g, '');
}

/**
 * 目标集在下一条线路里的下标：先按集名 / 集号匹配，再退回同下标。
 * 目标是明确的第 N 集但对方没有这一集时返回 -1，避免把 16 集误播成第 1 集。
 */
export function matchEpisodeIndex(
  episodes: ReadonlyArray<{ name: string }>,
  targetName: string,
  fallback: number,
): number {
  if (!episodes.length) return -1;
  const target = episodeSignature(targetName);
  if (target) {
    for (let i = 0; i < episodes.length; i++) {
      if (episodeSignature(episodes[i].name) === target) return i;
    }
    if (target.startsWith('n')) return -1;
  }
  if (fallback >= 0 && fallback < episodes.length) return fallback;
  return 0;
}

/** 当前线路之后的其它线路（循环一圈，不回头）。 */
export function nextLineCandidates(flags: ReadonlyArray<string>, current: string): string[] {
  if (flags.length <= 1) return [];
  const start = flags.indexOf(current);
  if (start < 0) return [...flags];
  const out: string[] = [];
  for (let offset = 1; offset < flags.length; offset++) {
    out.push(flags[(start + offset) % flags.length]);
  }
  return out;
}

/** 片名归一：去掉空白、常见标点与尾部年份；不去季节 / 集数后缀。 */
export function titleSignature(raw: string): string {
  return (raw ?? '')
    .toLowerCase()
    .replace(/[（(\[【]\s*(?:19|20)\d{2}\s*[）)\]】]/g, '')
    .replace(/[\s\-_:：·,，。!！?？]/g, '');
}

/**
 * 刷新详情后定位正在播放的那一集。
 * 优先按 URL 唯一匹配，再按集名签名唯一匹配；歧义或改了集号时返回 null，
 * 避免刷新后把正在看的第 16 集跳回第 1 集。
 */
export function locateHistoryEpisode(
  detail: EpisodeLineMap,
  opts: {
    flag: string;
    name: string;
    rawUrl: string;
    historyIndex?: number | null;
  },
): { flag: string; index: number } | null {
  const original = detail.episodes[opts.flag];
  const url = (opts.rawUrl ?? '').trim();
  if (!original || !original.length) {
    if (!url) return null;
    let match: { flag: string; index: number } | null = null;
    for (const line of detail.flags) {
      const episodes = detail.episodes[line] ?? [];
      for (let i = 0; i < episodes.length; i++) {
        if (episodes[i].url.trim() !== url) continue;
        if (match) return null;
        match = { flag: line, index: i };
      }
    }
    return match;
  }

  if (url) {
    const matches = original.flatMap((e, i) => (e.url.trim() === url ? [i] : []));
    if (matches.length === 1) return { flag: opts.flag, index: matches[0] };
  }
  const signature = episodeSignature(opts.name);
  if (signature) {
    const matches = original.flatMap((e, i) =>
      episodeSignature(e.name) === signature ? [i] : [],
    );
    if (matches.length === 1) return { flag: opts.flag, index: matches[0] };
    if (matches.length > 1) return null;
  }
  // 只有「无法识别集号」或「正片」才允许退回历史下标。
  if (signature && signature !== '正片') return null;
  const idx = opts.historyIndex;
  if (idx != null && idx >= 0 && idx < original.length) {
    return { flag: opts.flag, index: idx };
  }
  return null;
}
