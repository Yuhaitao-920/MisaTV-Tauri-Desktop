/**
 * Windows 网络点播缓冲卡死自动重连（对齐上游 `lib/ui/pages/player_page.dart`
 * 的 `_watchBuffer` / `_waitingForData`）。
 *
 * 上游 notes：Windows 网络点播在续播 seek 后可能只报一次 buffering，随后连
 * 进度回调也停止。计时独立于性能日志；短暂缺数据、暂停、直播或仍在走时的
 * 画面不能触发重开；已有网盘低速换路优先，避免两个流程同时发起取链。
 *
 * 时长口径直接消费 v3.41 上游 Duration 契约（10s / 20s / 35s / 5s 均在上游目录中）。
 */
import { upstreamDurationExpression } from './v341-upstream-runtime';

const UPSTREAM_BUFFER_MIN_MS = 10_000;
const UPSTREAM_BUFFER_DRIVE_MIN_MS = 20_000;
const UPSTREAM_BUFFER_MAX_MS = 35_000;
const UPSTREAM_BUFFER_MARGIN_MS = 5_000;

/** 返回该超时秒数对应的上游 Duration 表达式（用于诊断面板核对）。 */
export function upstreamBufferTimeoutExpression(seconds: number): string | undefined {
  return upstreamDurationExpression(Math.round(seconds * 1000));
}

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
  const minimumMs = opts.driveSlowActive ? UPSTREAM_BUFFER_DRIVE_MIN_MS : UPSTREAM_BUFFER_MIN_MS;
  const minSec = Number.isFinite(opts.bufferMinSec) ? Math.ceil(opts.bufferMinSec ?? 0) : 0;
  const timeoutMs = Math.max(minimumMs, Math.min(UPSTREAM_BUFFER_MAX_MS, minSec * 1000 + UPSTREAM_BUFFER_MARGIN_MS));
  return Math.round(timeoutMs / 1000);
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
