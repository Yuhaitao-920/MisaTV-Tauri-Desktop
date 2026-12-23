/**
 * 字幕毫秒偏移记忆（对齐上游 player/player_assistant_prefs.dart::SubtitleOffsetStore）。
 * - 按成员 + 作品/集/可信版本键记忆；正值 = 字幕推迟（mpv sub-delay 秒数 = ms / 1000）。
 * - 只记录偏移量，绝不改写源字幕文件；无痕不写入；归零用新时间戳覆盖旧值。
 * - 未提供可信剪辑版本时保持 unknown，不默认合并到 standard。
 */

export interface SubtitleOffsetRecord {
  key: string;
  offsetMs: number;
  updatedAtMs: number;
}

export function normalizedVersionId(versionId?: string | null): string {
  const t = (versionId ?? '').trim();
  return t || 'unknown';
}

export function normalizeEpisodeInfoLite(name: string): {
  season: number | null;
  episode: number | null;
  special: boolean;
  dateOrdinal: number | null;
} {
  const lower = name.toLowerCase();
  const digits = (s: string): number | null =>
    s.trim() && /^\d+$/.test(s.trim()) ? Number(s.trim()) : null;
  if (lower.startsWith('sp') || lower.includes('特别篇')) {
    const tail = lower
      .replace(/^sp/, '')
      .replace(/^[^0-9]*/, '')
      .match(/^\d+/)?.[0] ?? '';
    return { season: null, episode: digits(tail), special: true, dateOrdinal: null };
  }
  const ymd = lower.split(/[^0-9]+/).filter(Boolean);
  if (ymd.length >= 3 && ymd[0].length === 4) {
    const y = digits(ymd[0]);
    const m = digits(ymd[1]);
    const d = digits(ymd[2]);
    if (y !== null && m !== null && d !== null && m >= 1 && m <= 12 && d >= 1 && d <= 31) {
      return { season: null, episode: null, special: false, dateOrdinal: y * 10000 + m * 100 + d };
    }
  }
  const se = lower.match(/s(\d+)\s*e(\d+)/);
  if (se) {
    return { season: digits(se[1]), episode: digits(se[2]), special: false, dateOrdinal: null };
  }
  const seasonEp = lower.match(/第(\d+)季[^0-9]*第?(\d+)集/);
  if (seasonEp) {
    return { season: digits(seasonEp[1]), episode: digits(seasonEp[2]), special: false, dateOrdinal: null };
  }
  const ep = lower.match(/第(\d+)集/);
  if (ep) {
    return { season: null, episode: digits(ep[1]), special: false, dateOrdinal: null };
  }
  const num = lower.match(/\d+/)?.[0] ?? '';
  return { season: null, episode: digits(num), special: false, dateOrdinal: null };
}

/** 对齐上游 playbackWorkKey 与 episodeStateKeyFor。 */
export function playbackWorkKey(subscriptionKey: string, sourceKey: string, vodId: string): string {
  return `${subscriptionKey.trim()}|${sourceKey.trim()}|${vodId.trim()}`;
}

export function episodeStateKeyFor(
  workKey: string,
  episodeName: string,
  episodeIndex: number,
  versionId?: string | null,
): string {
  const info = normalizeEpisodeInfoLite(episodeName);
  const id = info.special
    ? `SP${info.episode ?? 0}:${info.season ?? -1}`
    : info.dateOrdinal !== null
      ? `D${info.dateOrdinal}`
      : info.episode !== null
        ? `S${info.season ?? -1}E${info.episode}`
        : `IDX${Math.max(0, episodeIndex)}`;
  return `${workKey}|${id}|v${normalizedVersionId(versionId)}`;
}

export function subtitleOffsetKey(
  workKey: string,
  episodeName: string,
  episodeIndex: number,
  versionId?: string | null,
): string {
  return episodeStateKeyFor(workKey, episodeName, episodeIndex, versionId);
}

export function normalizeOffsetMs(ms: number): number {
  if (!Number.isFinite(ms)) return 0;
  const clamped = Math.max(-600_000, Math.min(600_000, ms));
  return Math.round(clamped / 10) * 10;
}

export function subtitleOffsetStorageKey(memberId: string): string {
  return `misatv.subtitleOffsets.${memberId || 'viewer-default'}`;
}

export class SubtitleOffsetStore {
  private records: Record<string, SubtitleOffsetRecord> = {};

  constructor(private readonly memberId: string, private readonly incognito = false) {
    this.load();
  }

  private load(): void {
    if (this.incognito) return;
    try {
      const raw = localStorage.getItem(subtitleOffsetStorageKey(this.memberId));
      if (!raw) return;
      const parsed = JSON.parse(raw) as Record<string, unknown>;
      for (const [key, val] of Object.entries(parsed)) {
        if (!val || typeof val !== 'object') continue;
        const rec = val as Record<string, unknown>;
        if (typeof rec.offsetMs === 'number' && typeof rec.updatedAtMs === 'number') {
          this.records[key] = {
            key,
            offsetMs: normalizeOffsetMs(rec.offsetMs),
            updatedAtMs: rec.updatedAtMs,
          };
        }
      }
    } catch {
      this.records = {};
    }
  }

  get(key: string): number {
    return this.records[key]?.offsetMs ?? 0;
  }

  recordOf(key: string): SubtitleOffsetRecord | undefined {
    return this.records[key];
  }

  set(key: string, offsetMs: number, nowMs = Date.now()): number {
    const value = normalizeOffsetMs(offsetMs);
    // 归零也用新时间戳覆盖旧值，避免旧窗口把旧偏移重放回来。
    this.records[key] = { key, offsetMs: value, updatedAtMs: nowMs };
    this.save();
    return value;
  }

  remove(key: string, nowMs = Date.now()): void {
    this.set(key, 0, nowMs);
  }

  private save(): void {
    if (this.incognito) return;
    try {
      localStorage.setItem(subtitleOffsetStorageKey(this.memberId), JSON.stringify(this.records));
    } catch {
      // 存储不可用只影响记忆，不阻断当前播放。
    }
  }

  exportState(): Record<string, SubtitleOffsetRecord> {
    return JSON.parse(JSON.stringify(this.records)) as Record<string, SubtitleOffsetRecord>;
  }

  importState(raw: unknown): void {
    this.records = {};
    if (!raw || typeof raw !== 'object') return;
    for (const [key, val] of Object.entries(raw as Record<string, unknown>)) {
      if (!val || typeof val !== 'object') continue;
      const rec = val as Record<string, unknown>;
      if (typeof rec.offsetMs === 'number' && typeof rec.updatedAtMs === 'number') {
        this.records[key] = {
          key,
          offsetMs: normalizeOffsetMs(rec.offsetMs),
          updatedAtMs: rec.updatedAtMs,
        };
      }
    }
    this.save();
  }

  /** 与 mpv sub-delay 互转：秒 → 毫秒。 */
  static fromSeconds(seconds: number): number {
    return normalizeOffsetMs(seconds * 1000);
  }

  static toSeconds(ms: number): number {
    return normalizeOffsetMs(ms) / 1000;
  }
}
