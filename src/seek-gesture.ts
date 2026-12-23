/**
 * 画面横滑微调进度（对齐上游 `lib/ui/pages/player/seek_gesture.dart`）。
 *
 * 横滑用于微调进度，整屏最多两分钟；进度条仍可定位到全片。
 * 直播无进度轴，不启用横滑微调。
 */

export const SWIPE_SEEK_MAX_MS = 2 * 60 * 1000;
export const SWIPE_SEEK_MIN_DX = 30;

export function clamp(value: number, lo: number, hi: number): number {
  return Math.min(hi, Math.max(lo, value));
}

export function swipeSeekTarget(
  startMs: number,
  durationMs: number,
  screens: number,
): number {
  if (!Number.isFinite(durationMs) || durationMs <= 0) return 0;
  const total = Math.max(0, durationMs);
  const span = Math.min(total, SWIPE_SEEK_MAX_MS);
  const offset = Math.round(clamp(screens, -1, 1) * span);
  return Math.round(clamp(Math.max(0, startMs) + offset, 0, total));
}

export function isHorizontalSeekGesture(
  dx: number,
  dy: number,
  live: boolean,
): boolean {
  return !live && Math.abs(dx) > SWIPE_SEEK_MIN_DX && Math.abs(dx) > Math.abs(dy);
}

/** 横滑方向给出可见提示文案（对齐播放器进度微调 HUD）。 */
export function swipeSeekHint(startMs: number, targetMs: number): string {
  const diff = Math.round((targetMs - startMs) / 1000);
  if (diff === 0) return '已到边界';
  return `${diff > 0 ? '快进' : '快退'} ${Math.abs(diff)} 秒`;
}
