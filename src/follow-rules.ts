/**
 * 追剧中心纯规则层（对齐上游 yagami-hue/MisaTV lib/services/follow_center/*）。
 *
 * 移植上游三个纯函数模块的行为口径，桌面端不引入任何 Flutter 依赖：
 * - follow_episode_rules.dart::summarizeFollowWork / FollowContinueTarget —— 续播目标决策；
 * - follow_calendar.dart::buildFollowCalendar —— 按周的真实日历（桌面端无 scheduledAt，
 *   以「实际观看事件 + 更新检测」作为可信日期来源，不伪造排期）；
 * - 自动归档（autoArchiveEnded）：所有正片已看且判定完结时归档为「已看完」。
 *
 * 本模块只做纯计算，不读写状态、不访问 DOM，便于独立自检。
 */

import { normalizeEpisodeInfo } from './matching-rules';

/** 主「继续观看」动作类型（对齐上游 FollowContinueKind）。 */
export type ContinueKind =
  | 'resume'         // 续播未看完的剧集到 positionMs
  | 'nextUnwatched'  // 从头播下一部未看的正片
  | 'choice'         // 有歧义，需用户明确选择（打开详情、不指定集）
  | 'caughtUp'       // 全看完但未确认完结
  | 'completed';     // 全看完且已完结

/** 需要用户明确选择的原因（对齐上游 FollowChoiceReason，前端只保留展示用文案）。 */
export type ChoiceReason =
  | 'none'
  | 'noTrustedEpisodes'
  | 'untrustedEpisodes'
  | 'missingOrder'
  | 'duplicateOrder'
  | 'orderGap'
  | 'conflictingEpisode'
  | 'progressConflict'
  | 'progressUnavailable'
  | 'nextUnavailable';

/** 单集输入（桌面端由 HistoryEntry 归一化而来）。 */
export interface RuleEpisode {
  /** 稳定集标识（url / id）。 */
  key: string;
  /** 展示名，如「第12集」。 */
  label: string;
  /** 集序号（上游 order；桌面端 episodeIndex）。 */
  order?: number;
  /** 是否已标记为看过。 */
  watched: boolean;
  /** 上次播放位置毫秒。 */
  positionMs?: number;
  /** 时长毫秒。 */
  durationMs?: number;
  /** 当前是否可播（默认 true）。 */
  available?: boolean;
  /** 上次播放的墙钟时间毫秒（上游 lastPlayedAt）。 */
  lastPlayedAt?: number;
  /** 是否正片（非正片=特辑/预告，排除在计数外）。 */
  regular?: boolean;
  /** 身份是否可信（桌面端无 trust 概念，默认 true）。 */
  trusted?: boolean;
}

/** 续播目标决策结果（对齐上游 FollowContinueTarget）。 */
export interface ContinueTarget {
  kind: ContinueKind;
  reason: ChoiceReason;
  /** 目标集 key；resume / nextUnwatched 时有值。 */
  episodeKey?: string;
  /** 目标集序号。 */
  episodeIndex?: number;
  /** 目标集展示名（上游 episode_target：可按名精确定位）。 */
  episodeName?: string;
  /** 目标集可信集号（由剧集名归一化得出）。 */
  episodeNumber?: number;
  /** 续播起点毫秒（仅 resume 时 > 0）。 */
  startMs: number;
  /** 面向用户的短文案。 */
  message: string;
  /** 点击后应直接打开目标集播放。 */
  canOpen: boolean;
  /** 点击后应打开详情让用户选择。 */
  needsChoice: boolean;
  /** 作品已看完（caughtUp / completed）。 */
  isFinished: boolean;
}

export interface ContinueSummary {
  watchedCount: number;
  unwatchedCount: number;
  countsReliable: boolean;
  target: ContinueTarget;
  /** 全部正片已看且可信。 */
  allWatchedClean: boolean;
}

const CHOICE_MESSAGES: Record<ChoiceReason, string> = {
  none: '请选择剧集',
  noTrustedEpisodes: '暂无可识别的剧集，请选择',
  untrustedEpisodes: '部分剧集身份不确定，请选择',
  missingOrder: '剧集集号缺失，请选择',
  duplicateOrder: '剧集集号重复，请选择',
  orderGap: '剧集集号不连续，请选择',
  conflictingEpisode: '剧集版本信息冲突，请选择',
  progressConflict: '有多条观看进度，请选择要继续的剧集',
  progressUnavailable: '上次观看的剧集当前不可用，请选择剧集',
  nextUnavailable: '下一集当前不可用，请选择剧集',
};

function choice(reason: ChoiceReason): ContinueTarget {
  return {
    kind: 'choice',
    reason,
    startMs: 0,
    message: CHOICE_MESSAGES[reason],
    canOpen: false,
    needsChoice: true,
    isFinished: false,
  };
}

/** 是否有「未看完的部分进度」（对齐上游 _hasPartialProgress）。 */
function hasPartialProgress(e: RuleEpisode): boolean {
  if (e.watched) return false;
  const dur = e.durationMs ?? 0;
  const pos = e.positionMs ?? 0;
  if (dur <= 0 || pos <= 0) return false;
  return pos < dur;
}

/** 按集号排序（已知集号升序，未知集号排末尾，稳定）。 */
function sortByOrder(episodes: RuleEpisode[]): RuleEpisode[] {
  return episodes
    .map((e, i) => ({ e, i }))
    .sort((a, b) => {
      const oa = a.e.order;
      const ob = b.e.order;
      if (oa != null && ob != null) {
        return oa !== ob ? oa - ob : a.i - b.i;
      }
      if (oa != null) return -1;
      if (ob != null) return 1;
      return a.i - b.i;
    })
    .map((x) => x.e);
}

/**
 * 计算单部作品的续播目标与观看统计（对齐上游 summarizeFollowWork 核心决策）。
 *
 * 桌面端口径简化但保留上游关键防误判：
 * - 特辑（regular=false）与身份不可信集排除；
 * - 按 key 去重（同一集多线路）；
 * - 部分进度优先，取时间戳最新的一条；多条且时间不可区分 → choice；
 * - 全看完：ended=true → completed，否则 caughtUp；
 * - 否则取第一条未看正片，可播则 nextUnwatched，否则 choice。
 */
export function decideContinueTarget(
  episodes: RuleEpisode[],
  opts: { ended?: boolean } = {},
): ContinueSummary {
  // 仅正片 + 可信 + 非空 key。
  const regular = episodes.filter((e) => e.regular !== false && e.trusted !== false && e.key.trim() !== '');

  // 按 key 去重（保留第一条，桌面端同集多线路内容一致）。
  const seen = new Set<string>();
  const deduped = regular.filter((e) => {
    if (seen.has(e.key)) return false;
    seen.add(e.key);
    return true;
  });
  const trusted = sortByOrder(deduped);

  // 序列诊断（保留上游对「缺集号/重复集号/集号不连续」的保守处理）。
  let sequenceIssue: ChoiceReason | null = null;
  if (trusted.length === 0) {
    sequenceIssue = 'noTrustedEpisodes';
  } else {
    const orders = trusted.map((e) => e.order).filter((o): o is number => o != null);
    if (orders.length !== trusted.length) {
      sequenceIssue = 'missingOrder';
    } else {
      const uniq = new Set(orders);
      if (uniq.size !== orders.length) {
        sequenceIssue = 'duplicateOrder';
      } else {
        const sorted = [...uniq].sort((a, b) => a - b);
        for (let i = 1; i < sorted.length; i++) {
          if (sorted[i] !== sorted[i - 1] + 1) { sequenceIssue = 'orderGap'; break; }
        }
      }
    }
  }

  const watchedCount = trusted.filter((e) => e.watched).length;
  const countsReliable = trusted.length > 0;
  const unwatchedCount = countsReliable ? trusted.length - watchedCount : 0;
  const allWatchedClean = countsReliable && sequenceIssue === null && watchedCount === trusted.length;

  // 部分进度候选。
  const progress = trusted.filter(hasPartialProgress);
  let target: ContinueTarget;
  if (progress.length > 0) {
    const withTime = progress.filter((e) => e.lastPlayedAt != null);
    if (progress.length > 1 && withTime.length !== progress.length) {
      target = choice('progressConflict');
    } else {
      // 取时间戳最新的一条；时间相同且多条 → 歧义。
      let chosen = progress[0];
      let ambiguous = false;
      if (progress.length > 1) {
        const latest = Math.max(...progress.map((e) => e.lastPlayedAt ?? 0));
        const tops = progress.filter((e) => (e.lastPlayedAt ?? 0) === latest);
        if (tops.length > 1) ambiguous = true;
        else chosen = tops[0];
      }
      if (ambiguous) {
        target = choice('progressConflict');
      } else if (chosen.available === false) {
        target = choice('progressUnavailable');
      } else {
        const startMs = Math.max(0, Math.min(chosen.positionMs ?? 0, (chosen.durationMs ?? 0) - 1));
        target = {
          kind: 'resume',
          reason: 'none',
          episodeKey: chosen.key,
          episodeIndex: chosen.order,
          episodeName: chosen.label,
          episodeNumber: normalizeEpisodeInfo(chosen.label).episode ?? chosen.order,
          startMs,
          message: `继续观看 ${chosen.label}`,
          canOpen: true,
          needsChoice: false,
          isFinished: false,
        };
      }
    }
  } else if (sequenceIssue !== null) {
    target = choice(sequenceIssue);
  } else if (allWatchedClean) {
    target = opts.ended
      ? { kind: 'completed', reason: 'none', startMs: 0, message: `已完结，共 ${trusted.length} 集`, canOpen: false, needsChoice: false, isFinished: true }
      : { kind: 'caughtUp', reason: 'none', startMs: 0, message: '已追平，等待更新', canOpen: false, needsChoice: false, isFinished: true };
  } else {
    const next = trusted.find((e) => !e.watched)!;
    if (next.available === false) {
      target = choice('nextUnavailable');
    } else {
      target = {
        kind: 'nextUnwatched',
        reason: 'none',
        episodeKey: next.key,
        episodeIndex: next.order,
        episodeName: next.label,
        episodeNumber: normalizeEpisodeInfo(next.label).episode ?? next.order,
        startMs: 0,
        message: `继续观看 ${next.label}`,
        canOpen: true,
        needsChoice: false,
        isFinished: false,
      };
    }
  }

  return { watchedCount, unwatchedCount, countsReliable, target, allWatchedClean };
}

/** 是否应自动归档为「已看完」（对齐上游 autoArchiveEnded）。 */
export function shouldAutoArchive(summary: ContinueSummary, ended: boolean, enabled: boolean): boolean {
  return enabled && ended && summary.allWatchedClean && summary.countsReliable;
}

// ---------- 真实周历（对齐上游 follow_calendar.dart::buildFollowCalendar） ----------

/** 观看事件（桌面端由 ViewingEvent 归一化）。 */
export interface CalendarEvent {
  workId: string;
  workTitle: string;
  startedAtMs: number;
  activeMs: number;
}

/** 某日的日历条目。 */
export interface CalendarEntry {
  workId: string;
  workTitle: string;
  activeMs: number;
}

export interface CalendarDay {
  /** YYYY-MM-DD（本地日期）。 */
  key: string;
  month: number;
  day: number;
  weekday: number; // 0=周日
  isToday: boolean;
  entries: CalendarEntry[];
  activeMs: number;
}

export interface FollowCalendar {
  weekStartKey: string;
  weekEndKey: string;
  weekOffset: number;
  days: CalendarDay[];
  weekActiveMs: number;
  weekEventCount: number;
}

function dayKey(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

/**
 * 按周（周一至周日，本地时间）汇总真实观看事件。
 *
 * 桌面端没有上游的 scheduledAt 排期字段，因此不伪造「预计更新日」；
 * 日历只展示真实发生的观看事件（可信日期来源），避免假点阵。
 */
export function buildViewingCalendar(
  events: CalendarEvent[],
  weekOffset: number,
  now: Date = new Date(),
): FollowCalendar {
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  // 周一为一周起点：getDay() 0=周日 → 偏移 6；其余 → 偏移 day-1。
  const mondayDelta = (today.getDay() + 6) % 7;
  const weekStart = new Date(today);
  weekStart.setDate(today.getDate() - mondayDelta + weekOffset * 7);
  const dayMap = new Map<string, CalendarEntry[]>();
  for (let i = 0; i < 7; i++) {
    const d = new Date(weekStart);
    d.setDate(weekStart.getDate() + i);
    dayMap.set(dayKey(d), []);
  }
  for (const ev of events) {
    if (!(ev.activeMs > 0) || !(ev.startedAtMs > 0)) continue;
    const key = dayKey(new Date(ev.startedAtMs));
    const bucket = dayMap.get(key);
    if (!bucket) continue;
    bucket.push({ workId: ev.workId, workTitle: ev.workTitle, activeMs: ev.activeMs });
  }
  const days: CalendarDay[] = [];
  for (let i = 0; i < 7; i++) {
    const d = new Date(weekStart);
    d.setDate(weekStart.getDate() + i);
    const entries = dayMap.get(dayKey(d)) ?? [];
    days.push({
      key: dayKey(d),
      month: d.getMonth() + 1,
      day: d.getDate(),
      weekday: d.getDay(),
      isToday: dayKey(d) === dayKey(today),
      entries,
      activeMs: entries.reduce((s, e) => s + e.activeMs, 0),
    });
  }
  const weekEnd = new Date(weekStart);
  weekEnd.setDate(weekStart.getDate() + 6);
  return {
    weekStartKey: dayKey(weekStart),
    weekEndKey: dayKey(weekEnd),
    weekOffset,
    days,
    weekActiveMs: days.reduce((s, d) => s + d.activeMs, 0),
    weekEventCount: days.reduce((s, d) => s + d.entries.length, 0),
  };
}

// ---------- 年度观看汇总（对齐上游 viewing_stats.dart::ViewingStats.summarize/years） ----------

/** 年度统计输入（桌面端 ViewingEvent 已排除无痕，这里仍按 id 去重并复检合法性）。 */
export interface YearEvent {
  id: string;
  memberId: string;
  workId: string;
  workTitle?: string;
  startedAtMs: number;
  activeMs: number;
  utcOffsetMinutes?: number;
  incognito?: boolean;
}

export interface YearWorkTotal {
  workId: string;
  workTitle: string;
  activeMs: number;
}

export interface YearDayTotal {
  dateKey: string; // YYYY-MM-DD
  activeMs: number;
}

export interface YearSummary {
  year: number;
  totalMs: number;
  activeDays: number;
  workCount: number;
  eventCount: number;
  works: YearWorkTotal[];
  days: YearDayTotal[];
  excludedIncognito: number;
  excludedInvalid: number;
}

/** 事件中出现过的年份（降序），供年份选择（对齐上游 ViewingStats.years）。 */
export function viewingYears(events: YearEvent[], memberId: string): number[] {
  const seen = new Set<string>();
  const years = new Set<number>();
  for (const e of events) {
    if (seen.has(e.id) || e.memberId !== memberId || e.incognito || e.activeMs <= 0 || e.startedAtMs <= 0) continue;
    seen.add(e.id);
    const offset = (e.utcOffsetMinutes ?? -new Date().getTimezoneOffset()) * 60000;
    // 加 offset 后得到「本地墙上时间」的数值，用 UTC 解读才得到正确本地年份（与 summarizeViewingYear 一致）。
    years.add(new Date(e.startedAtMs + offset).getUTCFullYear());
    years.add(new Date(e.startedAtMs + e.activeMs + offset).getUTCFullYear());
  }
  return [...years].sort((a, b) => b - a);
}

/**
 * 按成员+年份汇总观看事件（对齐上游 ViewingStats.summarize）：
 * 重复 id 去重、无痕/非法剔除、连续时长按本地日期切片（跨年归到各自年份）。
 */
export function summarizeViewingYear(events: YearEvent[], memberId: string, year: number): YearSummary {
  const seen = new Set<string>();
  const dayTotals = new Map<string, number>();
  const workTotals = new Map<string, number>();
  const workTitles = new Map<string, string>();
  let total = 0, counted = 0, incognito = 0, invalid = 0;
  const DAY = 86400000;
  for (const e of events) {
    if (seen.has(e.id)) continue;
    seen.add(e.id);
    if (e.memberId !== memberId) continue;
    if (e.incognito) { incognito++; continue; }
    const offsetMin = e.utcOffsetMinutes ?? -new Date().getTimezoneOffset();
    if (e.activeMs <= 0 || e.startedAtMs <= 0 || Math.abs(offsetMin) > 14 * 60) { invalid++; continue; }
    counted++;
    const offset = offsetMin * 60000;
    let cursor = e.startedAtMs;
    let remaining = e.activeMs;
    while (remaining > 0) {
      const local = cursor + offset;
      const dayStart = local - (local % DAY);
      const slice = Math.min(remaining, dayStart + DAY - local);
      const d = new Date(dayStart);
      if (d.getUTCFullYear() === year) {
        total += slice;
        workTotals.set(e.workId, (workTotals.get(e.workId) ?? 0) + slice);
        workTitles.set(e.workId, e.workTitle || e.workId);
      }
      const key = `${d.getUTCFullYear()}-${String(d.getUTCMonth() + 1).padStart(2, '0')}-${String(d.getUTCDate()).padStart(2, '0')}`;
      dayTotals.set(key, (dayTotals.get(key) ?? 0) + slice);
      cursor += slice;
      remaining -= slice;
    }
  }
  const works = [...workTotals.entries()]
    .map(([workId, activeMs]) => ({ workId, workTitle: workTitles.get(workId) ?? workId, activeMs }))
    .sort((a, b) => b.activeMs - a.activeMs || a.workId.localeCompare(b.workId));
  const days = [...dayTotals.entries()]
    .filter(([k]) => k.startsWith(`${year}-`))
    .map(([dateKey, activeMs]) => ({ dateKey, activeMs }))
    .sort((a, b) => a.dateKey.localeCompare(b.dateKey));
  return {
    year, totalMs: total, activeDays: days.length, workCount: works.length,
    eventCount: counted, works, days, excludedIncognito: incognito, excludedInvalid: invalid,
  };
}
