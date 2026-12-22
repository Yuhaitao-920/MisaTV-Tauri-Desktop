/**
 * 近期线路质量采样（对齐上游 `PlayDiagnosisRecorder.recentStats`）。
 *
 * 只保存本次运行内的有限样本，按成员隔离，不落盘、不含播放 URL 与凭据；
 * 设置页「数据 → 近期线路质量」据此展示真实成功率与平均耗时。
 */

export interface LineSample {
  memberId: string;
  lineKey: string;
  sourceKey: string;
  flag: string;
  elapsedMs: number;
  outcome: 'success' | 'failed' | 'cancelled';
  atMs: number;
}

export interface LineStatRow {
  lineKey: string;
  total: number;
  success: number;
  failed: number;
  avgElapsedMs: number;
}

export interface LineStatsSummary {
  scopeLabel: string;
  capacity: number;
  sampleCount: number;
  successCount: number;
  failureCount: number;
  cancelledCount: number;
  avgElapsedMs: number | null;
  byLine: LineStatRow[];
}

const CAPACITY = 200;

export class LineStatsRecorder {
  private samples: LineSample[] = [];

  record(sample: LineSample): void {
    this.samples.push(sample);
    if (this.samples.length > CAPACITY) {
      this.samples.splice(0, this.samples.length - CAPACITY);
    }
  }

  /** 按成员统计（对齐上游 `recentStats(memberKey)`，只返回本次运行内样本）。 */
  stats(memberId: string): LineStatsSummary {
    const list = this.samples.filter((s) => s.memberId === memberId);
    const buckets = new Map<string, { total: number; success: number; failed: number; sumMs: number }>();
    let success = 0;
    let failed = 0;
    let cancelled = 0;
    let sumMs = 0;
    let timed = 0;
    for (const s of list) {
      const b = buckets.get(s.lineKey) ?? { total: 0, success: 0, failed: 0, sumMs: 0 };
      b.total++;
      b.sumMs += Math.max(0, s.elapsedMs);
      if (s.outcome === 'success') { success++; b.success++; }
      else if (s.outcome === 'failed') { failed++; b.failed++; }
      else cancelled++;
      buckets.set(s.lineKey, b);
      if (s.elapsedMs > 0) { sumMs += s.elapsedMs; timed++; }
    }
    const byLine: LineStatRow[] = Array.from(buckets.entries())
      .map(([lineKey, b]) => ({
        lineKey,
        total: b.total,
        success: b.success,
        failed: b.failed,
        avgElapsedMs: Math.round(b.sumMs / b.total),
      }))
      .sort((a, b) => b.total - a.total || a.lineKey.localeCompare(b.lineKey));
    return {
      scopeLabel: '本次运行内最近线路样本 · 按成员隔离',
      capacity: CAPACITY,
      sampleCount: list.length,
      successCount: success,
      failureCount: failed,
      cancelledCount: cancelled,
      avgElapsedMs: timed ? Math.round(sumMs / timed) : null,
      byLine,
    };
  }
}

export const lineStats = new LineStatsRecorder();
