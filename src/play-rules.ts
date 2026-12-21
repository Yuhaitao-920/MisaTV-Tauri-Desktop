/**
 * 播放诊断与性能采样纯规则（对齐上游 yagami-hue/MisaTV a2a82a2）：
 * - lib/services/diagnostics/play_diagnosis.dart：classifyFailure 增加 HTTP 状态分类
 *   （403→upstreamForbidden，401→authExpired，其它 >=400→linkFailed）。
 * - lib/services/diagnostics/play_performance.dart：播放窗口观测（回调间隔/缓冲/停滞），
 *   只记峰值不记逐帧；notable 仅用于触发日志，不作为失败/降权依据。
 * 全部为纯规则，不依赖 DOM/Tauri，便于独立自检。
 */

export type DiagnoseFailure =
  | 'none'
  | 'linkFailed'
  | 'parseFailed'
  | 'relayFailed'
  | 'upstreamForbidden'
  | 'authExpired'
  | 'initTimeout'
  | 'initFailed'
  | 'formatError'
  | 'linkTimeout';

export interface ClassifyArgs {
  /** 本机中继观察到的上游 HTTP 状态（对齐 PlayResponseWatch 捕获的 status）。 */
  upstreamStatus?: number | null;
  kind?: string | null;
  message?: string | null;
  timedOut?: boolean;
}

/** 失败分类：HTTP 状态优先于错误文案（对齐上游 classifyFailure）。 */
export function classifyFailure(args: ClassifyArgs): DiagnoseFailure {
  const status = args.upstreamStatus;
  if (status === 403) return 'upstreamForbidden';
  if (status === 401) return 'authExpired';
  if (status != null && status >= 400) return 'linkFailed';
  const text = (args.message ?? '').toLowerCase();
  if (/登录|cookie|授权/.test(text) || /auth|login|cookie/.test(args.kind ?? '')) return 'authExpired';
  if (args.timedOut || /timeout|超时/.test(text)) return 'linkTimeout';
  if (/解析|parse/.test(text) || /parse/.test(args.kind ?? '')) return 'parseFailed';
  if (/格式|format|codec/.test(text)) return 'formatError';
  if (/中继|relay/.test(text) || /relay/.test(args.kind ?? '')) return 'relayFailed';
  return 'linkFailed';
}

/** 失败原因中文文案（对齐 PlayDiagnosisText.failure）。 */
export function failureText(f: DiagnoseFailure): string {
  switch (f) {
    case 'none': return '正常';
    case 'upstreamForbidden': return '上游服务器拒绝访问（HTTP 403）';
    case 'authExpired': return '账号登录失效（HTTP 401）';
    case 'linkFailed': return '取链失败';
    case 'linkTimeout': return '取链超时';
    case 'parseFailed': return '解析失败';
    case 'relayFailed': return '中继失败';
    case 'initTimeout': return '初始化超时';
    case 'initFailed': return '初始化失败';
    case 'formatError': return '格式错误或不受支持';
  }
}

/** 失败对应的建议动作（对齐 PlayDiagnosisRecorder.adviceFor）。 */
export function adviceFor(f: DiagnoseFailure): string[] {
  switch (f) {
    case 'authExpired': return ['reloginAccount', 'switchLine'];
    case 'linkTimeout': return ['retry', 'switchLine'];
    case 'upstreamForbidden':
    case 'linkFailed': return ['switchLine', 'switchSource'];
    case 'parseFailed': return ['switchSource', 'retry'];
    default: return ['retry'];
  }
}

/** 一段播放中的观测峰值（对齐 PlayPerformanceSample）。 */
export interface PerformanceSample {
  fromMs: number;
  toMs: number;
  playerCallbacks: number;
  maxCallbackGapMs: number;
  maxUnchangedPositionMs: number;
  maxBufferingMs: number;
  notable: boolean;
}

/** 单次打开独立计时，只维护当前窗口计数与峰值，不保存逐帧记录。 */
export class PlayPerformance {
  private startMs = 0;
  private endMs = 0;
  private callbacks = 0;
  private maxGapMs = 0;
  private maxUnchangedMs = 0;
  private maxBufferingMs = 0;
  private lastCallbackMs: number | null = null;
  private lastPositionMs: number | null = null;
  private lastChangeMs: number | null = null;
  private bufferingSinceMs: number | null = null;
  private lastAlertMs: number | null = null;
  private ignoreUntilMs = 0;

  constructor(nowMs = 0) { this.startMs = nowMs; }

  get trackingFrames(): boolean { return this.lastCallbackMs != null; }

  interrupt(ignoreUntilMs = 0): void {
    this.lastCallbackMs = null;
    this.lastPositionMs = null;
    this.lastChangeMs = null;
    this.bufferingSinceMs = null;
    this.ignoreUntilMs = Math.max(this.ignoreUntilMs, ignoreUntilMs);
  }

  private observeWait(nowMs: number): void {
    if (this.bufferingSinceMs != null) {
      this.maxBufferingMs = Math.max(this.maxBufferingMs, nowMs - this.bufferingSinceMs);
    } else if (this.lastCallbackMs != null) {
      this.maxGapMs = Math.max(this.maxGapMs, nowMs - this.lastCallbackMs);
    }
  }

  update(nowMs: number, positionMs: number, buffering: boolean): void {
    if (nowMs < this.ignoreUntilMs) return;
    this.callbacks++;
    if (this.bufferingSinceMs != null) {
      this.observeWait(nowMs);
      if (!buffering) this.bufferingSinceMs = null;
    }
    if (buffering) {
      this.lastCallbackMs = this.lastPositionMs = this.lastChangeMs = null;
      this.bufferingSinceMs ??= nowMs;
      return;
    }
    this.observeWait(nowMs);
    const gap = nowMs - (this.lastCallbackMs ?? nowMs);
    if (gap >= 500 || positionMs !== this.lastPositionMs) {
      this.lastChangeMs = nowMs;
    } else {
      this.maxUnchangedMs = Math.max(this.maxUnchangedMs, nowMs - (this.lastChangeMs ?? nowMs));
    }
    this.lastCallbackMs = nowMs;
    this.lastPositionMs = positionMs;
  }

  private get notable(): boolean {
    return this.maxGapMs >= 500 || this.maxUnchangedMs >= 800 || this.maxBufferingMs >= 500;
  }

  /** 正常每 30 秒汇总，异常提前输出且间隔至少 10 秒；force 强制结算。 */
  take(nowMs: number, force = false): PerformanceSample | null {
    this.observeWait(nowMs);
    if (this.callbacks === 0 && this.maxGapMs === 0 && this.maxBufferingMs === 0) return null;
    const notable = this.notable;
    const alert = notable && (this.lastAlertMs == null || nowMs - this.lastAlertMs >= 10000);
    if (!force && !alert && nowMs - this.startMs < 30000) return null;
    this.endMs = nowMs;
    if (notable) this.lastAlertMs = nowMs;
    const sample: PerformanceSample = {
      fromMs: this.startMs,
      toMs: this.endMs,
      playerCallbacks: this.callbacks,
      maxCallbackGapMs: this.maxGapMs,
      maxUnchangedPositionMs: this.maxUnchangedMs,
      maxBufferingMs: this.maxBufferingMs,
      notable,
    };
    this.startMs = nowMs;
    this.callbacks = 0;
    this.maxGapMs = 0;
    this.maxUnchangedMs = 0;
    this.maxBufferingMs = 0;
    this.lastCallbackMs = null;
    this.lastPositionMs = null;
    this.lastChangeMs = null;
    this.bufferingSinceMs = null;
    return sample;
  }
}

/** 本次 /play 请求状态观察：只有匹配 query 的回调能写入，迟到请求不污染重试。 */
export class PlayResponseWatch {
  private static active = new Set<PlayResponseWatch>();
  readonly query: string;
  status: number | null = null;

  private constructor(query: string) { this.query = query; }

  static start(relayUrl: string): PlayResponseWatch | null {
    try {
      const u = new URL(relayUrl);
      if (u.pathname !== '/play' || !u.search) return null;
      const watch = new PlayResponseWatch(u.search.replace(/^\?/, ''));
      PlayResponseWatch.active.add(watch);
      return watch;
    } catch {
      return null;
    }
  }

  static onRequest(url: string): ((status: number) => void) | null {
    try {
      const u = new URL(url);
      if (u.pathname !== '/play') return null;
      const query = u.search.replace(/^\?/, '');
      const matches = Array.from(PlayResponseWatch.active).filter((w) => w.query === query);
      if (!matches.length) return null;
      return (status: number) => { for (const w of matches) if (PlayResponseWatch.active.has(w)) w.status = status; };
    } catch {
      return null;
    }
  }

  close(): void { PlayResponseWatch.active.delete(this); }
}
