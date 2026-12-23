/**
 * 同片同集续播决策前端封装（对齐上游 `services/matching/episode_continuation.dart`）。
 *
 * 真正的证据匹配在 Rust `services/episode_continuation.rs` 复用 `episode_matcher.rs`
 * 完成；本模块负责构造同站/跨源请求、解释决策与换线后的置信度复核。
 */
import type { ContinuationArgs, ContinuationOption, ContinuationResult } from './api';
import { episodeContinuationResolve } from './api';

/** 把当前详情与线路集列表组装成同站续播决策请求。 */
export function buildSameSiteContinuationArgs(args: {
  sourceWork: Record<string, unknown>;
  sourceEpisodeName: string;
  sourceDurationMs?: number | null;
  positionMs: number;
  siteKey: string;
  siteName?: string;
  flag: string;
  episodes: Array<Record<string, unknown>>;
  memberKey?: string;
  incognito?: boolean;
  associations?: Record<string, unknown>;
  sameSiteDefaultIndex?: number;
}): ContinuationArgs {
  return {
    sourceWork: args.sourceWork,
    sourceEpisode: {
      name: args.sourceEpisodeName,
      ...(args.sourceDurationMs && args.sourceDurationMs > 0
        ? { durationMs: args.sourceDurationMs } : {}),
    },
    positionMs: Math.max(0, Math.round(args.positionMs)),
    memberKey: args.memberKey || 'default',
    incognito: Boolean(args.incognito),
    associations: args.associations ?? {},
    sameSiteDefaultIndex: args.sameSiteDefaultIndex ?? -1,
    candidates: [{
      siteKey: args.siteKey,
      siteName: args.siteName || args.siteKey,
      flag: args.flag,
      work: { ...args.sourceWork, sameWork: true },
      episodes: args.episodes,
      candidateIndex: 0,
    }],
  };
}

/** 选中项可安全带入的起播秒数；需要确认或只能从头播放时返回 0。 */
export function continuationStartSec(option: ContinuationOption | null | undefined): number {
  if (!option || option.requiresConfirmation || option.fromStartOnly) return 0;
  if (option.suggestedStartMs === null || option.suggestedStartMs === undefined) return 0;
  return Math.max(0, option.suggestedStartMs / 1000);
}

/** 自动换线后的置信度复核：只在明确版本/片长/季集冲突时提示人工确认。 */
export async function verifyLineSwitchContinuation(args: ContinuationArgs): Promise<{
  ok: boolean;
  message: string;
}> {
  try {
    const result: ContinuationResult = await episodeContinuationResolve(args);
    if (result.status === 'autoPlay') return { ok: true, message: result.message };
    return { ok: false, message: result.message || '目标线路集身份不确定，请在选集面板确认' };
  } catch {
    // 后端不可用时退回原有同步匹配，不阻断换线。
    return { ok: true, message: '' };
  }
}
