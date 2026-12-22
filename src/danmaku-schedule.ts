/**
 * 弹幕惰性排轨（对齐上游 `lib/ui/widgets/danmaku_overlay.dart` 的
 * `scheduleDanmaku` / `_DanmakuLanes` / `_DanmakuSchedule.advance`）。
 *
 * 排轨只依赖各轨道下一次可用的时间；没有空轨时不创建文本排版对象，
 * 播放时按时间递增入轨、跳转时二分定位回看窗口，避免大弹幕集全量排版卡顿。
 */

export interface TimedDanmaku {
  time: number;
  text: string;
  type?: string;
}

export interface DanmakuSlot {
  index: number;
  lane: number;
  start: number;
  life: number;
  speed: number;
  type: 'scroll' | 'top' | 'bottom';
}

export function clampSpeed(speed: number): number {
  return Math.max(20, Math.min(400, Number.isFinite(speed) ? speed : 110));
}

export class DanmakuLaneSet {
  private scroll: number[];
  private top: number[];
  private bottom: number[];

  constructor(laneCount: number, fixedLanes = 3) {
    const count = Math.max(1, Math.min(240, Math.floor(laneCount)));
    const fixed = Math.max(1, Math.min(count, Math.floor(fixedLanes)));
    this.scroll = Array(count).fill(-Infinity);
    this.top = Array(fixed).fill(-Infinity);
    this.bottom = Array(fixed).fill(-Infinity);
  }

  private pool(type?: string): number[] {
    if (type === 'top') return this.top;
    if (type === 'bottom') return this.bottom;
    return this.scroll;
  }

  /** 有空轨才调用 measure()；lane 选择按「最久空闲的可用轨道」对齐上游。 */
  reserve(
    index: number,
    time: number,
    type: string | undefined,
    width: number,
    measure: () => number,
    speed: number,
    gap = 24,
    fixedLife = 4,
  ): DanmakuSlot | null {
    const free = this.pool(type);
    let lane = -1;
    for (let i = 0; i < free.length; i++) {
      if (free[i] <= time && (lane < 0 || free[i] > free[lane])) lane = i;
    }
    if (lane < 0) return null;
    const textWidth = measure();
    if (!Number.isFinite(textWidth) || textWidth <= 0) return null;
    const isScroll = free === this.scroll;
    const velocity = clampSpeed(speed);
    free[lane] = time + (isScroll ? (textWidth + gap) / velocity : fixedLife);
    return {
      index,
      lane,
      start: time,
      life: isScroll ? (width + textWidth) / velocity : fixedLife,
      speed: isScroll ? velocity : 0,
      type: isScroll ? 'scroll' : (type === 'top' ? 'top' : 'bottom'),
    };
  }
}

/** 全量排轨（供纯规则自检与一次性排程使用）。 */
export function scheduleDanmaku(
  items: readonly TimedDanmaku[],
  widths: readonly number[],
  width: number,
  laneCount: number,
  speed: number,
  fixedLanes = 3,
): DanmakuSlot[] {
  const lanes = new DanmakuLaneSet(laneCount, fixedLanes);
  const order = Array.from({ length: Math.min(items.length, widths.length) }, (_, i) => i)
    .sort((a, b) => items[a].time - items[b].time);
  const out: DanmakuSlot[] = [];
  for (const i of order) {
    const item = items[i];
    if (!item.text.trim() || widths[i] <= 0) continue;
    const slot = lanes.reserve(i, item.time, item.type, width, () => widths[i], speed);
    if (slot) out.push(slot);
  }
  return out;
}

/** 回看窗口长度：覆盖慢速、长文本与固定弹幕。 */
export function danmakuLookback(width: number, fontSize: number, maxLength: number, speed: number): number {
  return Math.max(4, (width + 2 * fontSize * maxLength + 24) / clampSpeed(speed));
}

/** 二分定位第一个 time >= target 的条目（items 必须按时间升序）。 */
export function firstIndexAtOrAfter(items: readonly TimedDanmaku[], target: number): number {
  let low = 0;
  let high = items.length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if (items[mid].time < target) low = mid + 1;
    else high = mid;
  }
  return low;
}

/** 是否需要重建排轨（正常低频校时不重置，seek 或大幅校时才重建）。 */
export function shouldResetSchedule(last: number | null, now: number): boolean {
  return last === null || now < last - 0.5 || now > last + 5;
}
