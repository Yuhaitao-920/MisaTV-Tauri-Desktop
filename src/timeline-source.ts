/**
 * 时间轴预览复合源（对齐上游 `services/timeline_preview/timeline_preview_source.dart`）。
 *
 * 内置 provider 链顺序：trickplay → chapter → local movie.vtt → cached → onDemand。
 * 单位感知（unit-aware）provider 提供多个候选 tile 身份；普通 provider 精度未知，
 * 统一折叠成一个 `exact:<targetUs>` 身份放在所有单位候选之后；全部身份去重。
 * 加载按序回退，dispose 时取消所有在途子请求并释放自有 provider。
 */
export interface TimelineCancel {
  cancelled: boolean;
  cancel(): void;
}

export function createCancel(): TimelineCancel {
  return { cancelled: false, cancel() { this.cancelled = true; } };
}

export interface TimelineLoadResult {
  bytes: Uint8Array;
  identity: string;
}

export type TimelinePlainLoader = (
  targetMs: number,
  cancel: TimelineCancel,
) => Promise<Uint8Array | null>;

export interface TimelineUnitLoader {
  tileIdentitiesFor(targetMs: number): string[];
  loadIdentified(targetMs: number, cancel: TimelineCancel): Promise<TimelineLoadResult | null>;
  dispose?(): void;
}

export interface TimelineSourceOptions {
  trickplay?: TimelineUnitLoader | TimelinePlainLoader;
  chapter?: TimelineUnitLoader | TimelinePlainLoader;
  /** 本地视频同目录 `movie.vtt` 加载器（由播放器创建并交给复合源托管）。 */
  localVtt?: TimelineUnitLoader;
  cached?: TimelineUnitLoader | TimelinePlainLoader;
  /** 仅显式注入时启用（按需网络请求）。 */
  onDemand?: TimelineUnitLoader | TimelinePlainLoader;
  providerTimeoutMs?: number;
}

interface ProviderEntry {
  label: string;
  unit?: TimelineUnitLoader;
  plain?: TimelinePlainLoader;
  owned: boolean;
}

export function exactIdentity(targetMs: number): string {
  return `exact:${Math.round(targetMs * 1000)}`;
}

function isUnitLoader(x: unknown): x is TimelineUnitLoader {
  return !!x && typeof x === 'object' && typeof (x as TimelineUnitLoader).tileIdentitiesFor === 'function'
    && typeof (x as TimelineUnitLoader).loadIdentified === 'function';
}

function isPlainLoader(x: unknown): x is TimelinePlainLoader {
  return typeof x === 'function';
}

export class CompositeTimelineSource {
  private readonly providers: ProviderEntry[] = [];
  private readonly activeChildren = new Set<TimelineCancel>();
  private disposed = false;

  constructor(opts: TimelineSourceOptions) {
    const add = (loader: unknown, label: string, owned = false) => {
      if (isUnitLoader(loader)) this.providers.push({ label, unit: loader, owned });
      else if (isPlainLoader(loader)) this.providers.push({ label, plain: loader, owned });
    };
    const timeout = opts.providerTimeoutMs ?? 4000;
    add(opts.trickplay, 'trickplay');
    add(opts.chapter, 'chapter');
    add(opts.localVtt, 'vtt', true);
    add(opts.cached, 'cached');
    add(opts.onDemand, 'onDemand');
    this.timeoutMs = timeout;
  }

  private readonly timeoutMs: number;

  tileIdentitiesFor(targetMs: number): string[] {
    if (this.disposed) return [];
    const identities: string[] = [];
    const seen = new Set<string>();
    let hasPlain = false;
    for (const entry of this.providers) {
      if (entry.unit) {
        let candidates: string[] = [];
        try { candidates = entry.unit.tileIdentitiesFor(targetMs) || []; } catch { candidates = []; }
        for (const identity of candidates) {
          if (!seen.has(identity)) {
            seen.add(identity);
            identities.push(identity);
          }
        }
      } else if (entry.plain) {
        hasPlain = true;
      }
    }
    if (hasPlain) {
      const exact = exactIdentity(targetMs);
      if (!seen.has(exact)) {
        seen.add(exact);
        identities.push(exact);
      }
    }
    return identities;
  }

  async load(targetMs: number, cancel: TimelineCancel = createCancel()): Promise<Uint8Array | null> {
    const result = await this.loadIdentified(targetMs, cancel);
    return result?.bytes ?? null;
  }

  async loadIdentified(
    targetMs: number,
    cancel: TimelineCancel = createCancel(),
  ): Promise<TimelineLoadResult | null> {
    if (this.disposed || cancel.cancelled) return null;
    // 快照避免 await 期间 dispose 与迭代竞争。
    const providers = [...this.providers];
    for (const entry of providers) {
      if (this.disposed || cancel.cancelled) return null;
      const result = entry.unit
        ? await this.runBounded(entry.unit, targetMs, cancel)
        : await this.runBoundedPlain(entry.plain!, targetMs, cancel);
      if (this.disposed || cancel.cancelled) return null;
      if (result && result.bytes.byteLength > 0) return result;
    }
    return null;
  }

  private async runBounded(
    unit: TimelineUnitLoader,
    targetMs: number,
    parent: TimelineCancel,
  ): Promise<TimelineLoadResult | null> {
    const child = createCancel();
    this.activeChildren.add(child);
    let timer: number | undefined;
    try {
      const result = await Promise.race([
        unit.loadIdentified(targetMs, child),
        new Promise<null>((resolve) => {
          timer = setTimeout(() => { child.cancel(); resolve(null); }, this.timeoutMs);
        }),
      ]);
      if (parent.cancelled || this.disposed || child.cancelled) return null;
      return result && result.bytes.byteLength > 0 ? result : null;
    } catch {
      return null;
    } finally {
      if (timer !== undefined) clearTimeout(timer);
      this.activeChildren.delete(child);
    }
  }

  private async runBoundedPlain(
    plain: TimelinePlainLoader,
    targetMs: number,
    parent: TimelineCancel,
  ): Promise<TimelineLoadResult | null> {
    const child = createCancel();
    this.activeChildren.add(child);
    let timer: number | undefined;
    try {
      const bytes = await Promise.race([
        plain(targetMs, child),
        new Promise<null>((resolve) => {
          timer = setTimeout(() => { child.cancel(); resolve(null); }, this.timeoutMs);
        }),
      ]);
      if (parent.cancelled || this.disposed || child.cancelled || !bytes || bytes.byteLength === 0) return null;
      return { bytes, identity: exactIdentity(targetMs) };
    } catch {
      return null;
    } finally {
      if (timer !== undefined) clearTimeout(timer);
      this.activeChildren.delete(child);
    }
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    for (const child of [...this.activeChildren]) {
      try { child.cancel(); } catch { /* best effort, idempotent */ }
    }
    this.activeChildren.clear();
    for (const entry of this.providers) {
      if (entry.owned && entry.unit?.dispose) {
        try { entry.unit.dispose(); } catch { /* best effort, idempotent */ }
      }
    }
  }
}

export function createTimelineSource(opts: TimelineSourceOptions): CompositeTimelineSource {
  return new CompositeTimelineSource(opts);
}
