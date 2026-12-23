/**
 * 智能选源与搜索中途早校验（对齐上游 `services/matching/source_ranking.dart`）。
 *
 * 后端 Rust `services/source_ranking.rs` 提供确定性评分排序、屏蔽与严格画质过滤、
 * 清晰度实际分辨率优先筛选、标题/年份/类型/外部作品 ID 硬冲突判定；本模块提供
 * 前端调用封装与纯逻辑兜底，便于无后端环境下独立自检。
 */
import { invoke } from '@tauri-apps/api/core';

export interface LineQualitySummary {
  samples: number;
  success: number;
  failed: number;
  cancelled?: number;
  bufferingEvents?: number;
  recentFailureCount: number;
  avgStartupMs?: number | null;
  lastFailure?: string;
}

export interface SourceQualityRankArgs {
  flags: string[];
  siteKey: string;
  profileId: string;
  lines?: Record<string, LineQualitySummary>;
  sourceStats?: [number, number];
  prefs?: {
    blockedSources?: string[];
    blockedLines?: string[];
    blockedSourceKeys?: string[];
    preferQuality?: string;
    strictQualityFilter?: boolean;
  };
  sourceHealthy?: boolean;
  itemQualityText?: string;
}

export interface SourceRankItem {
  flag: string;
  score: number;
  lineKey: string;
  sourceKey: string;
  summary: string;
  notes: string[];
  blocked: boolean;
  blockedBy?: string | null;
  eligible: boolean;
}

export interface SourceRankResult {
  flags: string[];
  scores: SourceRankItem[];
  strictFiltered: boolean;
}

export interface AutoSwitchVerdict {
  autoEligible: boolean;
  reason: string;
}

export async function sourceRankingFlags(args: SourceQualityRankArgs): Promise<SourceRankResult> {
  try {
    return await invoke<SourceRankResult>('source_ranking_flags', { argsJson: JSON.stringify(args) });
  } catch {
    return fallbackRankFlags(args);
  }
}

export async function sourceAutoSwitchVerdict(args: {
  item: Record<string, unknown>;
  sourceTitleKey: string;
  sourceYear?: string;
  sourceType?: string;
  sourceExternalIds?: Record<string, string>;
}): Promise<AutoSwitchVerdict> {
  try {
    return await invoke<AutoSwitchVerdict>('source_auto_switch_verdict', {
      argsJson: JSON.stringify(args),
    });
  } catch {
    return { autoEligible: true, reason: '' };
  }
}

export async function sourceClarityResolutionFilter<T extends { sourceKey?: string; id?: string }>(
  items: T[],
  filter: string,
  resolutions: Record<string, { declared?: string; predicted?: string; actual?: string }>,
): Promise<T[]> {
  if (filter === 'all') return items;
  try {
    return await invoke<T[]>('source_clarity_resolution_filter', {
      argsJson: JSON.stringify({ items, filter, resolutions }),
    });
  } catch {
    return items;
  }
}

/** 无后端兜底：与 Rust 同口径的确定性评分（同分按 siteKey/flag 字典序）。 */
export function fallbackRankFlags(args: SourceQualityRankArgs): SourceRankResult {
  const prefs = args.prefs ?? {};
  const prefer = prefs.preferQuality ?? 'auto';
  const strict = !!prefs.strictQualityFilter;
  const qualityText = args.itemQualityText ?? '';
  const qRank = qualityRankOfText(qualityText);
  const passesStrict = !strict || prefer === 'auto'
    || (prefer === 'high1080' && qRank >= 2)
    || (prefer === 'uhd4k' && qRank >= 4);

  const scores: SourceRankItem[] = args.flags.map((flag) => {
    const line = args.lines?.[flag];
    const rate = line && (line.success + line.failed) > 0
      ? line.success / (line.success + line.failed) : null;
    let score = 60;
    const notes: string[] = [];
    const samples = line?.samples ?? 0;
    const success = line?.success ?? 0;
    const failed = line?.failed ?? 0;
    if (line && samples > 0 && rate !== null) {
      const weight = samples >= 5 ? 1 : samples / 5;
      score += (rate * 45 - 20) * weight + (success - failed) * 0.5;
      notes.push(`线路样本 ${samples} 成功率 ${(rate * 100).toFixed(1)}%`);
    } else if (args.sourceStats && args.sourceStats[0] + args.sourceStats[1] > 0) {
      const den = args.sourceStats[0] + args.sourceStats[1];
      const r2 = args.sourceStats[0] / den;
      score += (r2 * 30 - 14) * (den >= 5 ? 1 : den / 5);
      notes.push(`来源样本 ${den} 成功率 ${(r2 * 100).toFixed(0)}%`);
    } else {
      notes.push('暂无样本');
    }
    const recentFailures = line?.recentFailureCount ?? 0;
    if (recentFailures > 0) {
      score -= recentFailures * 6;
      notes.push(`近期失败 ${recentFailures} 次`);
    }
    if (line?.lastFailure && line.lastFailure !== 'none') score -= 3;
    if (line?.bufferingEvents && line.bufferingEvents > 0) {
      score -= Math.min(8, line.bufferingEvents * 2);
    }
    if (args.sourceHealthy === false) {
      score -= 15;
      notes.push('来源近期失败冷却');
    }
    if (prefer === 'uhd4k') {
      if (qRank >= 4) { score += 12; notes.push('4K 偏好匹配'); }
      else if (qRank >= 2) score += 2;
      else { score -= 6; notes.push('未标记 4K'); }
    } else if (prefer === 'high1080') {
      if (qRank >= 2) { score += 8; notes.push('1080P+ 偏好匹配'); }
      else score -= 4;
    }
    const blocked = (prefs.blockedSources ?? []).some((s) => s === args.siteKey);
    return {
      flag,
      score: blocked ? -1000 : score,
      lineKey: flag,
      sourceKey: args.siteKey,
      summary: blocked
        ? '已屏蔽来源，不参与自动选源'
        : `评分 ${Math.round(score)} · 样本 ${samples} · 近期失败 ${recentFailures}`,
      notes,
      blocked,
      blockedBy: blocked ? 'source' : null,
      eligible: !blocked && passesStrict,
    };
  });
  scores.sort((a, b) => b.score - a.score || a.flag.localeCompare(b.flag));
  return {
    flags: passesStrict ? scores.filter((s) => s.eligible).map((s) => s.flag) : [],
    scores,
    strictFiltered: !passesStrict,
  };
}

export function qualityRankOfText(text: string): number {
  const t = (text || '').toLowerCase();
  if (t.includes('4k') || t.includes('2160') || t.includes('uhd') || t.includes('hdr')) return 4;
  if (t.includes('1080') || t.includes('蓝光') || t.includes('高清') || t.includes('hd')) return 2;
  return 0;
}
