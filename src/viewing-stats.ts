/**
 * 年度观看报告纯规则（对齐上游 `lib/services/viewing_stats/viewing_stats.dart`）。
 *
 * 边界：
 *  · 只统计实际播放经过的 activeMs；无痕、非法记录不计入；重复 id 去重；
 *  · 事件按本地日期分桶，跨午夜 / 跨年按事件携带的时区偏移切片；
 *  · 按成员隔离，不记录播放链接、请求头或凭据。
 * 本模块不读写状态、不碰 DOM，可独立自检。
 */

export interface ViewingEventLike {
  id: string;
  memberId: string;
  workId: string;
  workTitle?: string;
  episodeId?: string;
  activeMs: number;
  startedAtMs: number;
  utcOffsetMinutes?: number;
  incognito?: boolean;
}

export interface ViewingDay {
  year: number;
  month: number;
  day: number;
  activeMs: number;
}

export interface ViewingWorkTotal {
  workId: string;
  activeMs: number;
}

export interface ViewingYearSummary {
  memberId: string;
  year: number;
  totalActiveMs: number;
  activeDays: number;
  workTotals: ViewingWorkTotal[];
  firstEventAtMs: number | null;
  lastEventAtMs: number | null;
  countedEvents: number;
  excludedIncognito: number;
  excludedInvalid: number;
  days: ViewingDay[];
}

const DAY_MS = 86_400_000;

export function formatViewingDuration(ms: number): string {
  const seconds = Math.floor(Math.max(0, ms) / 1000);
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const rest = seconds % 60;
  if (hours > 0) return `${hours} 小时 ${minutes} 分`;
  if (minutes > 0) return `${minutes} 分 ${rest} 秒`;
  return `${rest} 秒`;
}

/** 事件中出现过的年份（降序），供年份选择。 */
export function viewingYears(
  events: ViewingEventLike[],
  memberId: string,
  allowsWork?: (workId: string) => boolean,
): number[] {
  const seen = new Set<string>();
  const years = new Set<number>();
  for (const ev of events) {
    if (!seen.has(ev.id)) seen.add(ev.id);
    else continue;
    if (ev.memberId !== memberId || ev.incognito) continue;
    if (allowsWork && !allowsWork(ev.workId)) continue;
    if (!(ev.activeMs > 0) || !(ev.startedAtMs > 0)) continue;
    const offsetMs = (ev.utcOffsetMinutes ?? 0) * 60_000;
    const local = ev.startedAtMs + offsetMs;
    const dayStartLocal = local - (((local % DAY_MS) + DAY_MS) % DAY_MS);
    const date = new Date(dayStartLocal);
    years.add(date.getUTCFullYear());
  }
  return Array.from(years).sort((a, b) => b - a);
}

/** 按成员、年份汇总（对齐上游 `ViewingStats.summarize`）。 */
export function summarizeViewingYear(
  events: ViewingEventLike[],
  memberId: string,
  year: number,
  allowsWork?: (workId: string) => boolean,
): ViewingYearSummary {
  const seen = new Set<string>();
  const dayTotals = new Map<string, number>();
  const workTotals = new Map<string, number>();
  let total = 0;
  let counted = 0;
  let incognito = 0;
  let invalid = 0;
  let firstAt: number | null = null;
  let lastAt: number | null = null;

  for (const ev of events) {
    if (seen.has(ev.id)) continue;
    seen.add(ev.id);
    if (ev.memberId !== memberId) continue;
    if (ev.incognito) {
      incognito++;
      continue;
    }
    if (allowsWork && !allowsWork(ev.workId)) continue;
    if (
      !(ev.activeMs > 0) ||
      !(ev.startedAtMs > 0) ||
      Math.abs(ev.utcOffsetMinutes ?? 0) > 14 * 60
    ) {
      invalid++;
      continue;
    }
    counted++;
    firstAt = firstAt === null || ev.startedAtMs < firstAt ? ev.startedAtMs : firstAt;
    lastAt = lastAt === null || ev.startedAtMs > lastAt ? ev.startedAtMs : lastAt;

    const offsetMs = (ev.utcOffsetMinutes ?? 0) * 60_000;
    let cursor = ev.startedAtMs;
    let remaining = ev.activeMs;
    let guard = 0;
    while (remaining > 0 && guard++ < 4000) {
      const local = cursor + offsetMs;
      const dayStartLocal = local - (((local % DAY_MS) + DAY_MS) % DAY_MS);
      const nextLocal = dayStartLocal + DAY_MS;
      const slice = Math.min(remaining, nextLocal - local);
      const date = new Date(dayStartLocal);
      const key = `${date.getUTCFullYear()}-${date.getUTCMonth()}-${date.getUTCDate()}`;
      if (date.getUTCFullYear() === year) {
        total += slice;
        workTotals.set(ev.workId, (workTotals.get(ev.workId) ?? 0) + slice);
      }
      dayTotals.set(key, (dayTotals.get(key) ?? 0) + slice);
      cursor += slice;
      remaining -= slice;
    }
  }

  const works = Array.from(workTotals.entries())
    .map(([workId, activeMs]) => ({ workId, activeMs }))
    .sort((a, b) => (b.activeMs !== a.activeMs ? b.activeMs - a.activeMs : a.workId.localeCompare(b.workId)));

  const days: ViewingDay[] = [];
  for (const [key, activeMs] of dayTotals.entries()) {
    const [y, m, d] = key.split('-').map(Number);
    if (y !== year) continue;
    days.push({ year: y, month: m, day: d, activeMs });
  }
  days.sort((a, b) => (a.month !== b.month ? a.month - b.month : a.day - b.day));

  return {
    memberId,
    year,
    totalActiveMs: total,
    activeDays: days.length,
    workTotals: works,
    firstEventAtMs: firstAt,
    lastEventAtMs: lastAt,
    countedEvents: counted,
    excludedIncognito: incognito,
    excludedInvalid: invalid,
    days,
  };
}

/** 按当天观看时长分 4 级着色（对齐上游 `ViewingStats.summarize.days` 热力图）。 */
export function dayHeatLevel(activeMs: number): 0 | 1 | 2 | 3 {
  if (activeMs <= 0) return 0;
  const minutes = activeMs / 60_000;
  if (minutes < 30) return 1;
  if (minutes < 120) return 2;
  return 3;
}
