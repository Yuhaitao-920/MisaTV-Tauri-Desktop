/**
 * 弹幕显示偏好归一与几何规则（对齐上游 `lib/services/danmaku/danmaku_settings.dart`）。
 *
 * 上游口径：显示区域占屏高 0.1–1.0（旧版 threeQuarter/half/quarter 迁移到
 * 0.75/0.5/0.25）、字号默认 24px、透明度默认 0.85、速度默认 110px/s、
 * 时间偏移默认 0s。桌面设置页的 danmakuArea 用百分数（10–100）存储，
 * danmakuSize 为额外缩放倍率，danmakuOffset 为秒。
 */

export interface DanmakuStyleLike {
  danmakuFontSize?: number;
  danmakuArea?: number;
  danmakuOpacity?: number;
  danmakuSpeed?: number;
  danmakuOffset?: number;
  danmakuSize?: number;
  danmakuRegion?: string;
}

export interface DanmakuStyle {
  fontSize: number;
  regionRatio: number;
  opacity: number;
  speed: number;
  offsetSec: number;
  scale: number;
}

export const DANMAKU_REGION_MIN = 0.1;
export const DANMAKU_REGION_MAX = 1.0;
export const DANMAKU_FONT_MIN = 12;
export const DANMAKU_FONT_MAX = 72;
export const DANMAKU_SPEED_MIN = 30;
export const DANMAKU_SPEED_MAX = 400;
export const DANMAKU_OFFSET_MAX = 60;
export const DANMAKU_SCALE_MIN = 0.5;
export const DANMAKU_SCALE_MAX = 2;

export function clampNum(value: unknown, min: number, max: number, fallback: number): number {
  const n = typeof value === 'number' ? value : Number(value);
  if (!Number.isFinite(n)) return fallback;
  return n < min ? min : (n > max ? max : n);
}

/** 旧版字符串区域 → 比例（读取旧配置时一次性迁移，对齐 danmakuLegacyRegionRatio）。 */
export function legacyRegionRatio(region: string | undefined): number {
  switch (region) {
    case 'threeQuarter': return 0.75;
    case 'half': return 0.5;
    case 'quarter': return 0.25;
    default: return 1.0;
  }
}

export function resolveDanmakuStyle(settings?: DanmakuStyleLike | null): DanmakuStyle {
  const s = settings ?? {};
  const rawArea = typeof s.danmakuArea === 'number' && Number.isFinite(s.danmakuArea)
    ? s.danmakuArea / 100
    : legacyRegionRatio(s.danmakuRegion);
  return {
    fontSize: clampNum(s.danmakuFontSize, DANMAKU_FONT_MIN, DANMAKU_FONT_MAX, 24),
    regionRatio: clampNum(rawArea, DANMAKU_REGION_MIN, DANMAKU_REGION_MAX, 1),
    opacity: clampNum(s.danmakuOpacity, 0.1, 1, 0.85),
    speed: clampNum(s.danmakuSpeed, DANMAKU_SPEED_MIN, DANMAKU_SPEED_MAX, 110),
    offsetSec: clampNum(s.danmakuOffset, -DANMAKU_OFFSET_MAX, DANMAKU_OFFSET_MAX, 0),
    scale: clampNum(s.danmakuSize, DANMAKU_SCALE_MIN, DANMAKU_SCALE_MAX, 1),
  };
}

/** 实际渲染字号（设置字号 × 缩放倍率）。 */
export function effectiveDanmakuFontSize(style: DanmakuStyle): number {
  return Math.max(12, style.fontSize * style.scale);
}

/** 显示区域内可容纳的轨道数（轨道高 = 字号 × 1.35）。 */
export function danmakuLaneCount(style: DanmakuStyle, canvasHeight: number): number {
  if (!Number.isFinite(canvasHeight) || canvasHeight <= 0) return 1;
  const laneHeight = effectiveDanmakuFontSize(style) * 1.35;
  return Math.max(1, Math.floor((canvasHeight * style.regionRatio) / laneHeight));
}

/** 第 lane 条轨道的基线 y 坐标（从顶部 8px 起，均分显示区域）。 */
export function danmakuLaneY(style: DanmakuStyle, canvasHeight: number, lane: number): number {
  const lanes = danmakuLaneCount(style, canvasHeight);
  const laneHeight = effectiveDanmakuFontSize(style) * 1.35;
  const safeLane = ((lane % lanes) + lanes) % lanes;
  return 8 + safeLane * laneHeight + laneHeight * 0.8;
}

/** 滚动速度（px/s，带 ±10% 抖动避免同轨道弹幕完全重叠对齐）。 */
export function danmakuSpeedFor(style: DanmakuStyle, jitter = 0): number {
  const factor = clampNum(jitter, -0.1, 0.1, 0);
  return style.speed * (1 + factor);
}

/** 是否该按时间轴推送这条弹幕（对齐上游 offset 偏移口径）。 */
export function danmakuDueAt(itemTimeSec: number, style: DanmakuStyle, positionSec: number): boolean {
  return positionSec >= itemTimeSec + style.offsetSec;
}
