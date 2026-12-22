/**
 * 睡眠定时器纯规则（对齐上游 `lib/services/player/sleep_timer.dart`）。
 *
 * 两种模式：
 *  · duration：固定时长后到点暂停；
 *  · endOfVideo：播完当前视频后暂停，且不触发自动连播。
 *
 * 本模块只做状态与到期判定，不持有播放器、不碰 DOM，可独立自检。
 */

export type SleepTimerMode = 'duration' | 'endOfVideo';

export interface SleepTimerState {
  mode: SleepTimerMode | null;
  /** 到期时刻（毫秒时间戳）；仅 duration 模式有值。 */
  deadlineMs: number | null;
  /** 设定的总时长（毫秒），用于算进度。 */
  totalMs: number;
}

export const SLEEP_TIMER_OFF: SleepTimerState = {
  mode: null,
  deadlineMs: null,
  totalMs: 0,
};

export function isSleepTimerActive(state: SleepTimerState): boolean {
  return state.mode !== null;
}

/** 剩余毫秒；已到期返回 0，非 duration 模式返回 null。 */
export function sleepRemainingMs(state: SleepTimerState, nowMs: number): number | null {
  const deadline = state.deadlineMs;
  if (deadline === null) return null;
  const left = deadline - nowMs;
  return left <= 0 ? 0 : left;
}

/** 进度 0~1（已过去的比例）；非 duration 模式返回 null。 */
export function sleepProgress(state: SleepTimerState, nowMs: number): number | null {
  if (state.deadlineMs === null || state.totalMs <= 0) return null;
  const left = sleepRemainingMs(state, nowMs) ?? 0;
  return Math.min(1, Math.max(0, (state.totalMs - left) / state.totalMs));
}

/** 设定固定时长（重复调用覆盖旧设置；<=0 视为关闭）。 */
export function startSleepForDuration(durationMs: number, nowMs: number): SleepTimerState {
  if (durationMs <= 0) return { ...SLEEP_TIMER_OFF };
  return {
    mode: 'duration',
    deadlineMs: nowMs + durationMs,
    totalMs: durationMs,
  };
}

/** 播完当前视频后暂停。 */
export function startSleepAtEndOfVideo(): SleepTimerState {
  return { mode: 'endOfVideo', deadlineMs: null, totalMs: 0 };
}

/** 把剩余时长格式化成 `29:30` / `1:05:00`（向上取整，对齐上游 formatDuration）。 */
export function formatSleepDuration(ms: number): string {
  const total = Math.ceil(Math.max(0, ms) / 1000);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  const two = (v: number) => String(v).padStart(2, '0');
  return hours > 0
    ? `${hours}:${two(minutes)}:${two(seconds)}`
    : `${two(minutes)}:${two(seconds)}`;
}

/**
 * 视频播放结束由播放器调用。
 * 返回 shouldPause = true 时表示「应暂停且不要连播」，到期后自动复位关闭。
 */
export function handleSleepVideoEnded(
  state: SleepTimerState,
): { state: SleepTimerState; shouldPause: boolean } {
  if (state.mode !== 'endOfVideo') return { state, shouldPause: false };
  return { state: { ...SLEEP_TIMER_OFF }, shouldPause: true };
}

/** 时钟推进后的到期检查（休眠唤醒 / 窗口重新获焦时补上暂停）。 */
export function checkSleepExpired(
  state: SleepTimerState,
  nowMs: number,
): { state: SleepTimerState; expired: boolean } {
  if (state.mode !== 'duration') return { state, expired: false };
  const left = sleepRemainingMs(state, nowMs);
  if (left !== null && left <= 0) {
    return { state: { ...SLEEP_TIMER_OFF }, expired: true };
  }
  return { state, expired: false };
}
