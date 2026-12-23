/**
 * 播放目标的稳定身份推导（对齐上游 `lib/services/viewer/playback_target.dart`）。
 *
 * 由播放器 / 历史实际参数生成成员进度目标，供主窗口、进度查询与存储共用同一套校验键：
 * - 特辑（SP/OVA/番外）→ `SP<n>:<season|->`；
 * - 日期型综艺（2024-01-01期）→ `D20240101`，绝不把年份当集号；
 * - 明确集号 → `S<season>E<episode>` 或无季 `S-E<episode>`；
 * - 单片（totalEpisodes <= 1）→ `kMovieEpisodeToken`，不再误用 `S-E1`；
 * - 其余按 1 基下标生成 `S-E<episodeIndex+1>`，身份不可信时不回退下标。
 */
import { MOVIE_EPISODE_TOKEN, normalizeEpisodeInfo } from './matching-rules';
import { playbackWorkKey } from './playback-progress';

export type PlaybackEpisodeKind = 'special' | 'date' | 'regular' | 'movie';

export interface BuildPlaybackTargetInput {
  episodeName: string;
  episodeIndex?: number;
  totalEpisodes?: number;
  sourceKey?: string;
  vodId?: string;
  siteKey?: string;
  profileId?: string;
  scopeKind?: string;
  subscriptionId?: string;
  versionId?: string;
}

export interface PlaybackTarget {
  kind: PlaybackEpisodeKind;
  token: string;
  season?: number;
  episode?: number;
  dateOrdinal?: string;
  sourceKey: string;
  vodId: string;
  profileId: string;
  workKey: string;
  key: string;
  versionId: string;
}

export function buildPlaybackTarget(input: BuildPlaybackTargetInput): PlaybackTarget {
  const info = normalizeEpisodeInfo(input.episodeName || '');
  let kind: PlaybackEpisodeKind;
  let token: string;
  let season: number | undefined;
  let episode: number | undefined;
  let dateOrdinal: string | undefined;

  if (info.isSpecial) {
    kind = 'special';
    season = info.season;
    episode = info.episode ?? 0;
    token = `SP${episode}:${season ?? '-'}`;
  } else if (info.dateOrdinal) {
    kind = 'date';
    season = info.season;
    dateOrdinal = info.dateOrdinal;
    token = `D${dateOrdinal}`;
  } else if (info.episode !== undefined) {
    kind = 'regular';
    season = info.season;
    episode = info.episode;
    token = season === undefined ? `S-E${episode}` : `S${season}E${episode}`;
  } else if ((input.totalEpisodes ?? 0) <= 1) {
    kind = 'movie';
    token = MOVIE_EPISODE_TOKEN;
  } else {
    kind = 'regular';
    episode = Math.max(0, input.episodeIndex ?? 0) + 1;
    token = `S-E${episode}`;
  }

  const sourceKey = (input.siteKey || input.sourceKey || '').trim();
  const vodId = (input.vodId || '').trim();
  const profileId = (input.profileId || '').trim();
  const scopeKind = input.scopeKind || 'subscription';
  const subscriptionId = (input.subscriptionId ?? profileId).trim();
  const workId = sourceKey && vodId ? `${sourceKey}|${vodId}` : vodId;
  const workKey = playbackWorkKey(scopeKind, subscriptionId, workId);
  const versionId = (input.versionId || '').trim() || 'unknown';
  return {
    kind,
    token,
    season,
    episode,
    dateOrdinal,
    sourceKey,
    vodId,
    profileId,
    workKey,
    key: workKey && token ? `${workKey}|${token}|v${versionId}` : '',
    versionId,
  };
}
