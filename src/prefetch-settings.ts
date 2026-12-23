/**
 * 下载中心 / 缓存保留 / 连播预取的本地设置（对齐上游 `services/download/download_settings.dart`）。
 *
 * 关键口径：连播预取默认关闭，高流量预取必须由用户主动开启；
 * 仅 Wi-Fi 默认开启，空间/流量上限需要可判断时才允许预取；
 * 旧版 `prefetchNext` 开关迁移到新模式时不覆盖用户本轮选择。
 */
export type PrefetchMode = 'off' | 'next' | 'nextTwo';

export interface PrefetchSettings {
  mode: PrefetchMode;
  /** 仅 Wi-Fi：网络未知或移动网络时不启动。 */
  wifiOnly: boolean;
  /** 预取可用的磁盘空间上限（MB）；0 = 不限制但仍要求空间可判断。 */
  spaceLimitMb: number;
  /** 预取可用流量上限（MB）；0 = 不限制但仍要求流量可判断。 */
  trafficLimitMb: number;
  /** 单集首片预估字节数（保守预算用）。 */
  estimatedSegmentBytes: number;
}

export interface DownloadSettings {
  prefetch: PrefetchSettings;
  /** 看完自动清理：默认关闭；开启后仅清理符合条件的托管可清理缓存。 */
  autoCleanWatched: boolean;
  /** 流式缓存配额（MB）。 */
  cacheQuotaMb: number;
}

export const PREFETCH_MODE_LABELS: Record<PrefetchMode, string> = {
  off: '关闭',
  next: '预取下一集',
  nextTwo: '预取后两集',
};

export const defaultPrefetchSettings: PrefetchSettings = {
  mode: 'off',
  wifiOnly: true,
  spaceLimitMb: 512,
  trafficLimitMb: 200,
  estimatedSegmentBytes: 4 * 1024 * 1024,
};

export const defaultDownloadSettings: DownloadSettings = {
  prefetch: defaultPrefetchSettings,
  autoCleanWatched: false,
  cacheQuotaMb: 1024,
};

function clampInt(value: unknown, fallback: number, min: number, max: number): number {
  const n = typeof value === 'number' ? value : Number(value);
  if (!Number.isFinite(n)) return fallback;
  return Math.max(min, Math.min(max, Math.trunc(n)));
}

export function prefetchModeFromWire(raw: unknown): PrefetchMode {
  if (raw === 'next' || raw === 'nextTwo') return raw;
  return 'off';
}

export function maxEpisodesForMode(mode: PrefetchMode): number {
  return mode === 'off' ? 0 : mode === 'next' ? 1 : 2;
}

export function prefetchEnabled(p: PrefetchSettings): boolean {
  return p.mode !== 'off';
}

export function parsePrefetchSettings(raw: unknown): PrefetchSettings {
  const obj = raw && typeof raw === 'object' ? raw as Record<string, unknown> : {};
  return {
    mode: prefetchModeFromWire(obj.mode),
    wifiOnly: typeof obj.wifiOnly === 'boolean' ? obj.wifiOnly : true,
    spaceLimitMb: clampInt(obj.spaceLimitMb, 512, 0, 1 << 30),
    trafficLimitMb: clampInt(obj.trafficLimitMb, 200, 0, 1 << 30),
    estimatedSegmentBytes: clampInt(obj.estimatedSegmentBytes, 4 * 1024 * 1024, 64 * 1024, 512 * 1024 * 1024),
  };
}

export function parseDownloadSettings(raw: unknown): DownloadSettings {
  const obj = raw && typeof raw === 'object' ? raw as Record<string, unknown> : {};
  return {
    prefetch: obj.prefetch != null ? parsePrefetchSettings(obj.prefetch) : { ...defaultPrefetchSettings },
    autoCleanWatched: obj.autoCleanWatched === true,
    cacheQuotaMb: clampInt(obj.cacheQuotaMb, 1024, 0, 1 << 30),
  };
}

/** 旧版 `preloadNext` 迁移：true → 预取下一集（仍保留仅 Wi-Fi 默认），false → 关闭。 */
export function migratedDownloadSettings(legacyPreloadNext: boolean): DownloadSettings {
  return {
    prefetch: { ...defaultPrefetchSettings, mode: legacyPreloadNext ? 'next' : 'off' },
    autoCleanWatched: false,
    cacheQuotaMb: 1024,
  };
}

export interface PrefetchBudgetInput {
  settings: PrefetchSettings;
  /** 'wifi' | 'mobile' | 'ethernet' | 'unknown' */
  networkKind?: string;
  freeDiskBytes?: number | null;
  /** 本次会话已用流量（字节）；未提供时按 0 处理。 */
  sessionBytes?: number;
}

export interface PrefetchBudgetDecision {
  allowed: boolean;
  episodes: number;
  reason: string;
}

/** 预取预算门禁：默认关闭、仅 Wi-Fi、空间/流量上限与保守字节预算。 */
export function prefetchBudget(input: PrefetchBudgetInput): PrefetchBudgetDecision {
  const p = input.settings;
  if (!prefetchEnabled(p)) return { allowed: false, episodes: 0, reason: '预取已关闭' };
  if (p.wifiOnly && input.networkKind !== 'wifi' && input.networkKind !== 'ethernet') {
    return { allowed: false, episodes: 0, reason: '仅 Wi-Fi / 有线网络允许预取' };
  }
  const needed = maxEpisodesForMode(p.mode) * p.estimatedSegmentBytes;
  if (p.spaceLimitMb > 0 && needed > p.spaceLimitMb * 1024 * 1024) {
    return { allowed: false, episodes: 0, reason: '预取空间预算不足' };
  }
  if (typeof input.freeDiskBytes !== 'number') {
    return { allowed: false, episodes: 0, reason: '无法判断磁盘可用空间' };
  }
  if (input.freeDiskBytes < needed) {
    return { allowed: false, episodes: 0, reason: '磁盘可用空间不足' };
  }
  if (p.trafficLimitMb > 0) {
    const remaining = p.trafficLimitMb * 1024 * 1024 - Math.max(0, input.sessionBytes ?? 0);
    if (needed > remaining) return { allowed: false, episodes: 0, reason: '预取流量预算不足' };
  } else if (typeof input.sessionBytes !== 'number') {
    return { allowed: false, episodes: 0, reason: '无法判断流量用量' };
  }
  return { allowed: true, episodes: maxEpisodesForMode(p.mode), reason: '' };
}
