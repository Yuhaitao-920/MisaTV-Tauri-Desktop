/**
 * Windows 网络点播缓冲卡死自动重连（对齐上游 `lib/ui/pages/player_page.dart`
 * 的 `_watchBuffer` / `_waitingForData`）。
 *
 * 上游 notes：Windows 网络点播在续播 seek 后可能只报一次 buffering，随后连
 * 进度回调也停止。计时独立于性能日志；短暂缺数据、暂停、直播或仍在走时的
 * 画面不能触发重开；已有网盘低速换路优先，避免两个流程同时发起取链。
 */

export interface BufferWatchSample {
  nowMs: number;
  timePosSec: number;
  paused: boolean;
  buffering: boolean;
  visible: boolean;
  seeking: boolean;
  live: boolean;
  ephemeral: boolean;
  hasError: boolean;
  resolving: boolean;
  completed: boolean;
  isVod: boolean;
  httpUrl: boolean;
}

export interface BufferWatchOptions {
  bufferMinSec?: number;
  driveSlowActive?: boolean;
  autoSwitching?: boolean;
  driveSwitchDone?: boolean;
  refreshing?: boolean;
}

export type BufferWatchAction =
  | { action: 'none'; timeoutSec?: number }
  | { action: 'retry'; resumeMs: number; timeoutSec: number }
  | { action: 'fail'; resumeMs: number; timeoutSec: number };

export function bufferTimeoutSeconds(opts: BufferWatchOptions = {}): number {
  const minimum = opts.driveSlowActive ? 20 : 10;
  const minSec = Number.isFinite(opts.bufferMinSec) ? Math.ceil(opts.bufferMinSec ?? 0) : 0;
  return Math.max(minimum, Math.min(35, minSec + 5));
}

export function shouldWatchBuffer(s: BufferWatchSample): boolean {
  return s.visible && s.isVod && s.httpUrl && s.buffering && !s.paused
    && !s.completed && !s.hasError && !s.resolving && !s.live
    && !s.ephemeral && !s.seeking;
}

export class BufferWatch {
  private anchorPos: number | null = null;
  private deadlineMs = 0;
  private retried = false;
  private lastTimeoutSec = 10;

  reset(): void {
    this.anchorPos = null;
    this.deadlineMs = 0;
  }

  markRetried(): void {
    this.retried = true;
    this.reset();
  }

  observe(s: BufferWatchSample, opts: BufferWatchOptions = {}): BufferWatchAction {
    const timeoutSec = bufferTimeoutSeconds(opts);
    this.lastTimeoutSec = timeoutSec;
    const blocked = opts.autoSwitching || opts.driveSwitchDone || opts.refreshing;
    if (!shouldWatchBuffer(s) || blocked) {
      this.reset();
      return { action: 'none', timeoutSec };
    }
    if (this.anchorPos === null || Math.abs(s.timePosSec - this.anchorPos) > 0.001) {
      this.anchorPos = s.timePosSec;
      this.deadlineMs = s.nowMs + timeoutSec * 1000;
      return { action: 'none', timeoutSec };
    }
    if (s.nowMs < this.deadlineMs) return { action: 'none', timeoutSec };
    const resumeMs = Math.round(s.timePosSec * 1000);
    this.reset();
    if (this.retried) return { action: 'fail', resumeMs, timeoutSec };
    return { action: 'retry', resumeMs, timeoutSec };
  }

  get timeoutSec(): number {
    return this.lastTimeoutSec;
  }
}
