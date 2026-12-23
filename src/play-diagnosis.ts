/**
 * 播放诊断匿名采集与判定（对齐上游 `services/diagnostics/play_diagnosis.dart`）。
 *
 * 边界（与上游一致）：
 * - 只记录固定枚举、相对耗时与安全匿名引用；不接受片名、URL、路径、请求头、
 *   异常正文等自由文本进入报告；
 * - 一次用户请求可包含多次线路尝试；请求结果与线路结果分开；
 * - 一次尝试只结束一次，旧请求/旧尝试的回调不能修改新结果；
 * - 起播等待、暂停、拖动、用户退出不计为播放中卡顿；
 * - 没有真实首帧事件时只记录「初始化完成」，首帧保持无法测量；
 * - 不记录绝对时间，只保留相对请求开始的毫秒偏移。
 *
 * 纯规则 + 可注入单调时钟，不依赖 DOM/Tauri，便于独立自检。
 */

export type PlayKind = 'vod' | 'live';
export type PlayPlatform = 'windows' | 'android' | 'ios' | 'macos' | 'linux' | 'web' | 'unknown';
export type PlayKernel = 'fvpLibmdk' | 'exoPlayer' | 'mpvExternal' | 'unknown';
export type PlayStartKind = 'cold' | 'warm' | 'unknown';
export type PlayStage =
  | 'detail' | 'link' | 'resolve' | 'relay' | 'init' | 'firstFrame'
  | 'buffering' | 'switchLine' | 'retry' | 'exit';
export type StepState = 'notReached' | 'unknown' | 'completed' | 'failed';
export type RequestOutcome = 'inProgress' | 'success' | 'failed' | 'cancelled';
export type AttemptOutcome = 'inProgress' | 'success' | 'failed' | 'cancelled';
export type DiagnoseFailure =
  | 'none' | 'authExpired' | 'linkTimeout' | 'linkFailed' | 'upstreamForbidden'
  | 'parseFailed' | 'relayFailed' | 'initTimeout' | 'initFailed' | 'formatError'
  | 'playbackError' | 'cancelled' | 'unknown';
export type FirstFrameAvailability = 'observed' | 'noRealEvent' | 'unknown';
export type AdviceCode =
  | 'reloginAccount' | 'retry' | 'switchLine' | 'switchSource'
  | 'bypassRelay' | 'waitOrCancel' | 'checkFormatOrMpv'
  | 'lowerQualityOrSwitchLine' | 'nonActionable';

export interface StageTiming {
  state: StepState;
  startOffsetMs?: number;
  durationMs?: number;
}

export interface AttemptReport {
  index: number;
  isRetry: boolean;
  isSwitched: boolean;
  outcome: AttemptOutcome;
  failure: DiagnoseFailure;
  stages: Record<PlayStage, StageTiming>;
  bufferingCount: number;
  bufferingTotalMs: number;
  firstFrame: FirstFrameAvailability;
  firstFrameMs: number | null;
  startupMs: number | null;
  safeLineRef: string | null;
  lineKey: string | null;
  sourceKey: string | null;
  bufferingObserved: boolean;
}

export interface PlayDiagnosisReport {
  version: 1;
  platform: PlayPlatform;
  kernel: PlayKernel;
  kind: PlayKind;
  startKind: PlayStartKind;
  outcome: RequestOutcome;
  attempts: AttemptReport[];
  elapsedMs: number;
  adviceCodes: AdviceCode[];
}

export const ALL_STAGES: readonly PlayStage[] = [
  'detail', 'link', 'resolve', 'relay', 'init', 'firstFrame',
  'buffering', 'switchLine', 'retry', 'exit',
];

/** 匿名稳定引用：FNV-1a 32 位短哈希，不泄漏原始站点/线路/URL。 */
export function anonymousRef(raw: string | null | undefined): string | null {
  if (!raw || !raw.trim()) return null;
  let h = 0x811c9dc5;
  for (let i = 0; i < raw.length; i++) {
    h ^= raw.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return `h${h.toString(16).padStart(8, '0')}`;
}

/** 固定建议码映射（对齐 PlayDiagnosisRecorder.adviceFor）。 */
export function adviceFor(failure: DiagnoseFailure): AdviceCode[] {
  switch (failure) {
    case 'authExpired': return ['reloginAccount', 'switchLine'];
    case 'linkTimeout': return ['retry', 'switchLine'];
    case 'upstreamForbidden': return ['switchLine', 'switchSource'];
    case 'linkFailed': return ['switchLine', 'switchSource'];
    case 'parseFailed': return ['switchSource', 'retry'];
    case 'relayFailed': return ['bypassRelay', 'switchLine'];
    case 'initTimeout': return ['waitOrCancel', 'retry'];
    case 'initFailed': return ['retry', 'switchLine'];
    case 'formatError': return ['checkFormatOrMpv', 'lowerQualityOrSwitchLine'];
    case 'playbackError': return ['retry', 'lowerQualityOrSwitchLine'];
    case 'cancelled': return ['nonActionable'];
    case 'none': return ['nonActionable'];
    default: return ['retry'];
  }
}

function emptyStages(): Record<PlayStage, StageTiming> {
  const out = {} as Record<PlayStage, StageTiming>;
  for (const s of ALL_STAGES) out[s] = { state: 'notReached' };
  return out;
}

interface InternalAttempt {
  index: number;
  isRetry: boolean;
  isSwitched: boolean;
  createdOffsetMs: number;
  stages: Record<PlayStage, StageTiming>;
  stageStarts: Partial<Record<PlayStage, number>>;
  bufferingCount: number;
  bufferingTotalMs: number;
  bufferingStart: number | null;
  firstFrame: FirstFrameAvailability;
  firstFrameMs: number | null;
  startupMs: number | null;
  safeLineRef: string | null;
  lineKey: string | null;
  sourceKey: string | null;
  outcome: AttemptOutcome;
  failure: DiagnoseFailure;
  ended: boolean;
  bufferingObserved: boolean;
}

export class PlayDiagnosisRecorder {
  private readonly clock: () => number;
  private readonly baseAt: number;
  private requestId = 0;
  private kind: PlayKind = 'vod';
  private startKind: PlayStartKind = 'unknown';
  private outcome: RequestOutcome = 'inProgress';
  private attempts: InternalAttempt[] = [];
  private activeAttempt = -1;
  private playing = false;

  constructor(
    clock?: () => number,
    readonly platform: PlayPlatform = 'windows',
    readonly kernel: PlayKernel = 'mpvExternal',
  ) {
    this.clock = clock ?? (() => (typeof performance !== 'undefined' ? performance.now() : Date.now()));
    this.baseAt = this.clock();
  }

  private offset(): number {
    return Math.max(0, Math.round(this.clock() - this.baseAt));
  }

  /** 开始一次用户播放请求；旧请求的所有未完成尝试随之失效。 */
  beginRequest(
    kind: PlayKind,
    startKind: PlayStartKind = 'unknown',
    safeLineRef?: string | null,
    sourceKey?: string | null,
  ): number {
    this.requestId += 1;
    this.kind = kind;
    this.startKind = startKind;
    this.outcome = 'inProgress';
    this.attempts = [];
    this.activeAttempt = -1;
    this.playing = false;
    this.beginAttempt(false, false, safeLineRef, sourceKey);
    return this.requestId;
  }

  beginAttempt(
    isRetry = false,
    isSwitched = false,
    safeLineRef?: string | null,
    sourceKey?: string | null,
    lineKey?: string | null,
  ): number {
    const index = this.attempts.length;
    const now = this.offset();
    this.attempts.push({
      index,
      isRetry,
      isSwitched,
      createdOffsetMs: now,
      stages: emptyStages(),
      stageStarts: {},
      bufferingCount: 0,
      bufferingTotalMs: 0,
      bufferingStart: null,
      firstFrame: 'noRealEvent',
      firstFrameMs: null,
      startupMs: null,
      safeLineRef: anonymousRef(safeLineRef),
      lineKey: anonymousRef(lineKey),
      sourceKey: anonymousRef(sourceKey),
      outcome: 'inProgress',
      failure: 'none',
      ended: false,
      bufferingObserved: false,
    });
    this.activeAttempt = index;
    return index;
  }

  private current(requestId?: number, attemptIndex?: number): InternalAttempt | null {
    if (requestId !== undefined && requestId !== this.requestId) return null;
    const idx = attemptIndex ?? this.activeAttempt;
    if (idx < 0 || idx >= this.attempts.length) return null;
    const a = this.attempts[idx];
    return a.ended ? null : a;
  }

  stage(stage: PlayStage, state: StepState, requestId?: number, attemptIndex?: number): void {
    const a = this.current(requestId, attemptIndex);
    if (!a) return;
    const now = this.offset();
    if (state === 'completed' || state === 'failed') {
      const start = a.stageStarts[stage];
      const timing = a.stages[stage];
      timing.state = state;
      if (start !== undefined) timing.durationMs = Math.max(0, now - start);
      delete a.stageStarts[stage];
    } else {
      a.stages[stage] = { state, startOffsetMs: now };
      a.stageStarts[stage] = now;
    }
  }

  /** 只在收到真实首帧事件时调用；否则首帧保持 noRealEvent。 */
  markFirstFrame(requestId?: number, attemptIndex?: number): void {
    const a = this.current(requestId, attemptIndex);
    if (!a) return;
    const now = this.offset();
    a.firstFrame = 'observed';
    a.firstFrameMs = Math.max(0, now - a.createdOffsetMs);
    a.stages.firstFrame = { state: 'completed', durationMs: Math.max(0, now - (a.stageStarts.init ?? a.createdOffsetMs)) };
    delete a.stageStarts.firstFrame;
  }

  /** 起播完成，之后的缓冲才计入播放中卡顿。 */
  markPlaying(requestId?: number, attemptIndex?: number): void {
    const a = this.current(requestId, attemptIndex);
    if (!a) return;
    this.playing = true;
    if (a.startupMs === null) a.startupMs = Math.max(0, this.offset() - a.createdOffsetMs);
  }

  beginBuffering(requestId?: number, attemptIndex?: number): void {
    const a = this.current(requestId, attemptIndex);
    if (!a || !this.playing || a.bufferingStart !== null) return;
    a.bufferingStart = this.offset();
  }

  endBuffering(requestId?: number, attemptIndex?: number): void {
    const a = this.current(requestId, attemptIndex);
    if (!a || a.bufferingStart === null) return;
    const duration = Math.max(0, this.offset() - a.bufferingStart);
    a.bufferingStart = null;
    a.bufferingCount += 1;
    a.bufferingTotalMs += duration;
    a.bufferingObserved = true;
    a.stages.buffering = { state: 'completed', durationMs: duration };
  }

  /** 退出/暂停/拖动时调用：未结算的缓冲不计入统计。 */
  pauseObservation(): void {
    this.playing = false;
    const a = this.current();
    if (a) a.bufferingStart = null;
  }

  finishAttempt(
    outcome: AttemptOutcome,
    failure: DiagnoseFailure = 'none',
    requestId?: number,
    attemptIndex?: number,
  ): void {
    const a = this.current(requestId, attemptIndex);
    if (!a) return; // 旧回调或已结束的尝试：直接丢弃
    const now = this.offset();
    a.ended = true;
    a.outcome = outcome;
    a.failure = outcome === 'success' ? 'none' : failure;
    a.bufferingObserved = a.bufferingObserved || a.bufferingCount > 0;
    if (a.startupMs === null && (outcome === 'success' || a.firstFrame === 'observed')) {
      a.startupMs = Math.max(0, now - a.createdOffsetMs);
    }
    this.stage('exit', outcome === 'success' ? 'completed' : 'failed', requestId, a.index);
    this.playing = false;
    if (this.activeAttempt === a.index) this.activeAttempt = -1;
  }

  finishRequest(outcome: RequestOutcome, requestId?: number): void {
    if (requestId !== undefined && requestId !== this.requestId) return;
    this.outcome = outcome;
  }

  adviceCodes(): AdviceCode[] {
    const latest = this.attempts[this.attempts.length - 1];
    if (!latest) return ['nonActionable'];
    return adviceFor(latest.failure);
  }

  export(): PlayDiagnosisReport {
    const attempts: AttemptReport[] = this.attempts.map((a) => ({
      index: a.index,
      isRetry: a.isRetry,
      isSwitched: a.isSwitched,
      outcome: a.outcome,
      failure: a.failure,
      stages: a.stages,
      bufferingCount: a.bufferingCount,
      bufferingTotalMs: a.bufferingTotalMs,
      firstFrame: a.firstFrame,
      firstFrameMs: a.firstFrameMs,
      startupMs: a.startupMs,
      safeLineRef: a.safeLineRef,
      lineKey: a.lineKey,
      sourceKey: a.sourceKey,
      bufferingObserved: a.bufferingObserved,
    }));
    return {
      version: 1,
      platform: this.platform,
      kernel: this.kernel,
      kind: this.kind,
      startKind: this.startKind,
      outcome: this.outcome,
      attempts,
      elapsedMs: this.offset(),
      adviceCodes: this.adviceCodes(),
    };
  }
}
