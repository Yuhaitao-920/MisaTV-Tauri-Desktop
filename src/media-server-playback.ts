/**
 * 媒体服务器续播计划与本次播放归属（对齐上游 `services/media/media_server_playback.dart`）。
 *
 * 纯规则与后端命令封装：
 * - 本地历史键固定 `media:<serverId>|<itemId>`，只读不写 A 的历史；
 * - 冲突、远端已看或进度未知时返回 `choose`，交给用户选择；
 * - 本次播放结束归属只认 `startedAtMs` 之后写入、且条目名一致的记录。
 */
import type { MediaServerPlaybackOutcome, MediaServerResumePlan } from './api';
import { mediaServerPlaybackOutcome, mediaServerResumePlan } from './api';

export function mediaServerHistoryKey(serverId: string, itemId: string): string {
  return `media:${serverId}|${itemId}`;
}

/** 由本机与远端进度推导同步决策（供 `mediaServerResumePlan` 消费）。 */
export function buildSyncDecision(args: {
  local: { positionMs: number; durationMs: number; updatedAtMs: number } | null;
  remote: { positionMs: number; played: boolean; updatedAtMs?: number } | null;
  localDurationMs?: number;
}): { action: 'none' | 'push' | 'pull' | 'choose'; reason: string; remote: typeof args.remote } {
  const local = args.local;
  const remote = args.remote;
  if (!local && !remote) return { action: 'none', reason: '本地与远端都没有进度', remote };
  if (!remote) return { action: 'push', reason: '远端没有进度，使用本地进度', remote };
  if (!local || local.positionMs <= 0) {
    return { action: 'pull', reason: '本地没有进度，采用远端进度', remote };
  }
  const localPlayed = local.positionMs >= (local.durationMs || args.localDurationMs || 1) * 0.95;
  if (remote.played && !localPlayed) {
    return { action: 'choose', reason: '远端已看完而本地未看完，请确认起播位置', remote };
  }
  const rAt = remote.updatedAtMs ?? 0;
  if (rAt > local.updatedAtMs + 5000) return { action: 'pull', reason: '远端进度更新', remote };
  if (rAt + 5000 < local.updatedAtMs) return { action: 'push', reason: '本地进度更新', remote };
  if (Math.abs(remote.positionMs - local.positionMs) > 30_000) {
    return { action: 'choose', reason: '本地与远端进度冲突，请选择', remote };
  }
  return { action: 'none', reason: '两侧进度一致', remote };
}

/** 由续播计划求安全起播秒数；`choose` 时交给用户选择，不猜位置。 */
export function startSecFromPlan(plan: MediaServerResumePlan | null | undefined): number {
  if (!plan || plan.action === 'choose') return 0;
  return Math.max(0, (plan.positionMs || 0) / 1000);
}

/** 请求后端按「本次播放开始之后写入」的规则判定结束归属。 */
export async function resolveThisSessionOutcome(args: {
  history: Array<Record<string, unknown>>;
  serverId: string;
  itemIds: string[];
  startedAtMs: number;
  episodeLabels?: Record<string, string>;
  currentItemId?: string;
}): Promise<MediaServerPlaybackOutcome | null> {
  return mediaServerPlaybackOutcome(args as unknown as Record<string, unknown>);
}

/** 请求后端落实续播计划（可选传入 decision 与 local）。 */
export async function requestResumePlan(args: {
  decision: Record<string, unknown>;
  local?: Record<string, unknown> | null;
  serverId?: string;
  itemId?: string;
}): Promise<MediaServerResumePlan> {
  return mediaServerResumePlan(args as unknown as Record<string, unknown>);
}
