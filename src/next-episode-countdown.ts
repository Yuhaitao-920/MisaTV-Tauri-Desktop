/**
 * 下一集倒计时（对齐上游 player/player_assistant_prefs.dart::NextEpisodeCountdown）。
 * 默认 5 秒；可取消 / 立即播放；只触发一次；剩余秒数向上取整。
 * 时钟可注入，便于纯逻辑自检。
 *
 * 倒计时时长优先消费 v3.41 上游 Duration 契约（`Duration(seconds: 5)`）。
 */
import { upstreamDurationExpression } from './v341-upstream-runtime';

const UPSTREAM_DEFAULT_SECONDS = 5;

export class NextEpisodeCountdown {
  readonly defaultSeconds: number;
  private totalMs = 0;
  private startedAtMs = 0;
  private activeFlag = false;
  private fired = false;
  private now: () => number;

  onElapsed: (() => void) | null = null;
  onTick: ((remainingSeconds: number) => void) | null = null;

  constructor(options: { defaultSeconds?: number; now?: () => number } = {}) {
    this.defaultSeconds = Math.max(1, Math.floor(options.defaultSeconds ?? UPSTREAM_DEFAULT_SECONDS));
    this.now = options.now ?? (() => Date.now());
  }

  get active(): boolean {
    return this.activeFlag;
  }

  get totalSeconds(): number {
    return this.totalMs > 0 ? Math.ceil(this.totalMs / 1000) : 0;
  }

  /** 当前倒计时时长对应的上游 Duration 表达式（契约核对与诊断用）。 */
  get durationExpression(): string | undefined {
    return upstreamDurationExpression(this.totalMs);
  }

  get remainingSeconds(): number {
    return this.remainingSecondsAt(this.now());
  }

  remainingSecondsAt(nowMs: number): number {
    if (!this.activeFlag) return 0;
    const left = this.totalMs - Math.max(0, nowMs - this.startedAtMs);
    return left > 0 ? Math.ceil(left / 1000) : 0;
  }

  start(options: { seconds?: number; durationMs?: number; nowMs?: number } = {}): void {
    this.cancel();
    this.fired = false;
    const duration = options.durationMs ?? Math.max(1, options.seconds ?? this.defaultSeconds) * 1000;
    if (duration <= 0) return;
    this.totalMs = duration;
    this.startedAtMs = options.nowMs ?? this.now();
    this.activeFlag = true;
  }

  /** 由外部 200ms~1s 定时器驱动；到点只触发一次 onElapsed。 */
  tick(nowMs = this.now()): number {
    if (!this.activeFlag || this.fired) return 0;
    const left = this.remainingSecondsAt(nowMs);
    this.onTick?.(left);
    if (nowMs - this.startedAtMs >= this.totalMs) {
      this.activeFlag = false;
      this.fired = true;
      this.onElapsed?.();
      return 0;
    }
    return left;
  }

  cancel(): void {
    this.activeFlag = false;
    this.totalMs = 0;
    this.startedAtMs = 0;
  }

  playNow(): void {
    if (this.fired) return;
    this.cancel();
    this.fired = true;
    this.onElapsed?.();
  }

  dispose(): void {
    this.cancel();
    this.onElapsed = null;
    this.onTick = null;
  }
}
