/**
 * 按精确身份查询续播位置（对齐上游 `services/playback/playback_progress.dart`）。
 *
 * 只使用成员 + 范围 + 稳定作品/集/版本；歧义、完播、时长不匹配时给出明确
 * 结果，绝不把未知起点静默当成 0，也不跨订阅/跨成员借用进度。
 */
import { canonicalEpisodeToken } from './matching-rules';

export interface PlaybackProgressQuery {
  memberId: string;
  scopeKind: string;
  workId: string;
  episodeToken: string;
  subscriptionId?: string;
  mediaScopeId?: string;
  versionId?: string;
  expectedDurationMs?: number;
  allowRecord?: boolean;
}

export interface WatchStateRecord {
  key: string;
  status: 'watching' | 'watched';
  positionMs: number;
  durationMs: number;
  updatedAtMs: number;
}

export interface PlaybackProgressResult {
  allowed: boolean;
  positionMs: number;
  durationMs: number;
  updatedAtMs: number;
  needsChoice: boolean;
  restartFromStart: boolean;
  reason: string;
  workKey: string;
  token: string;
  hasSavedPosition: boolean;
}

export interface PlaybackIdentity {
  key: string;
  workKey: string;
  token: string;
  version: string;
}

export function playbackWorkKey(scopeKind: string, subscriptionId: string, workId: string): string {
  if (scopeKind === 'subscription') {
    const parts = workId.split('|');
    if (parts.length < 2) return '';
    const sourceKey = parts[parts.length - 2];
    const vodId = parts[parts.length - 1];
    const profile = subscriptionId.trim() || 'default';
    return `${profile}|${sourceKey}|${vodId}`;
  }
  return workId.trim();
}

export function playbackProgressKey(query: PlaybackProgressQuery): PlaybackIdentity {
  const workKey = playbackWorkKey(query.scopeKind, query.subscriptionId ?? '', query.workId);
  const token = canonicalEpisodeToken(query.episodeToken);
  const version = (query.versionId ?? '').trim() || 'unknown';
  return {
    key: !workKey || !token ? '' : `${workKey}|${token}|v${version}`,
    workKey,
    token,
    version,
  };
}

function result(patch: Partial<PlaybackProgressResult> & Pick<PlaybackProgressResult, 'reason'>): PlaybackProgressResult {
  const out: PlaybackProgressResult = {
    allowed: true,
    positionMs: 0,
    durationMs: 0,
    updatedAtMs: 0,
    needsChoice: false,
    restartFromStart: false,
    hasSavedPosition: false,
    workKey: '',
    token: '',
    ...patch,
  };
  out.hasSavedPosition = out.positionMs > 0;
  return out;
}

/** 从成员隔离的观看状态表中查询精确续播位置。 */
export function lookupPlaybackProgress(
  query: PlaybackProgressQuery,
  records: Record<string, WatchStateRecord>,
): PlaybackProgressResult {
  if (query.allowRecord === false) {
    return result({ reason: 'incognito' });
  }
  const member = query.memberId.trim();
  if (!member) {
    return result({ allowed: false, reason: 'missingMember' });
  }
  const identity = playbackProgressKey(query);
  if (!identity.key) {
    return result({ allowed: false, reason: 'invalidIdentity', workKey: identity.workKey, token: identity.token });
  }
  let record = records[identity.key];
  // 兼容上一版本的电影单集 token `S-E0`：本轮统一为 `S-E1`，旧进度仍可续播。
  if (!record && identity.token === 'S-E1') {
    record = records[`${identity.workKey}|S-E0|v${identity.version}`];
  }
  if (!record) {
    return result({ reason: 'noSavedProgress', workKey: identity.workKey, token: identity.token });
  }
  if (record.status === 'watched') {
    return result({
      durationMs: record.durationMs,
      updatedAtMs: record.updatedAtMs,
      restartFromStart: true,
      reason: 'watched',
      workKey: identity.workKey,
      token: identity.token,
    });
  }
  const expected = query.expectedDurationMs ?? 0;
  const saved = record.durationMs;
  if (expected > 0 && saved > 0) {
    const diff = Math.abs(expected - saved);
    const tolerance = Math.max(5000, Math.floor(expected / 20)); // 5%，最小 5s
    if (diff > tolerance) {
      return result({
        durationMs: saved,
        updatedAtMs: record.updatedAtMs,
        needsChoice: true,
        restartFromStart: true,
        reason: 'durationMismatch',
        workKey: identity.workKey,
        token: identity.token,
      });
    }
  }
  const position = record.positionMs;
  if (position <= 0 || (saved > 0 && position >= saved - 3000)) {
    return result({
      durationMs: saved,
      updatedAtMs: record.updatedAtMs,
      restartFromStart: true,
      reason: 'nearEnd',
      workKey: identity.workKey,
      token: identity.token,
    });
  }
  return result({
    positionMs: position,
    durationMs: saved,
    updatedAtMs: record.updatedAtMs,
    reason: 'resume',
    workKey: identity.workKey,
    token: identity.token,
  });
}
