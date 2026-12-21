/**
 * 历史续播安全判断（对齐上游 player/history_resume.dart + matching/episode_continuation.dart）。
 *
 * 背景：历史条目点击后会被「刷新详情」——新详情的选集线路/集号可能与历史记录不同。
 * 上游不允许按旧签名或数组下标猜集：错误季、缺集、歧义、旧线路失效一律不自动开播，
 * 只在「电影单集 / URL 唯一命中 / 精确集名唯一命中」时安全续播。
 *
 * 本模块是纯计算：不读写状态、不访问 DOM、不发起网络请求，可独立自检。
 * 数据集线：调用方传入 fresh 详情的选集（按 flag 分组）与历史条目元数据。
 */
import { normalizeEpisodeInfo } from './matching-rules';

/** 续播决策类型（对齐上游 HistoryResumeKind）。 */
export type HistoryResumeKind =
  | 'unique'   // 唯一命中，可自动续播
  | 'movie'    // 电影/单集，可自动续播
  | 'conflict' // 季/版本冲突，拒绝
  | 'missing'  // 缺集，拒绝
  | 'ambiguous'// 多个无法区分的候选，拒绝
  | 'offline'; // 旧线路失效且无法确认，拒绝

export interface HistoryResumeDecision {
  kind: HistoryResumeKind;
  playable: boolean;
  /** 命中的线路 flag（可自动续播时有效）。 */
  flag: string;
  /** 命中的选集下标（可自动续播时有效）。 */
  index: number;
  /** 拒绝原因（供 UI 提示；playable 时为空）。 */
  message: string;
}

/** 一条选集：名称 + 地址。 */
export interface ResumeEpisode {
  name: string;
  url: string;
}

/** 一组线路：flag -> 该线路选集列表。 */
export interface ResumeDetail {
  flags: string[];
  episodes: Record<string, ResumeEpisode[]>;
  /** 详情类型（用于判断电影/剧集）。 */
  type?: string;
}

export interface ResolveHistoryResumeArgs {
  fresh: ResumeDetail;
  /** 历史记录的线路 flag。 */
  oldFlag?: string;
  /** 历史记录的集名。 */
  episodeName?: string;
  /** 历史记录的集地址（rawUrl 优先）。 */
  rawUrl?: string;
  /** 数组下标兜底（仅当集合唯一且无显式集号时参考，不作为身份）。 */
  historyIndex?: number;
}

function refuse(kind: HistoryResumeKind, message: string): HistoryResumeDecision {
  return { kind, playable: false, flag: '', index: -1, message };
}

function isMovieType(type: string): boolean {
  const t = type.toLowerCase();
  return t.includes('电影') || t.includes('movie') || t.includes('片');
}

/**
 * 解析历史续播：刷新详情后，安全地定位到历史正在看的同一集。
 * 严格对齐上游：只认强阳性（URL 唯一 / 精确集名唯一 / 电影单集），
 * 季冲突、缺集、歧义、失效一律拒绝自动开播。
 */
export function resolveHistoryResume(args: ResolveHistoryResumeArgs): HistoryResumeDecision {
  const { fresh } = args;
  const trimmedUrl = (args.rawUrl ?? '').trim();
  // 只保留有选集的线路。
  const flags = fresh.flags.filter((f) => (fresh.episodes[f] ?? []).length > 0);
  if (flags.length === 0) {
    return refuse('missing', '刷新后的详情没有可播放选集，未自动续播');
  }

  let totalEpisodes = 0;
  for (const flag of flags) totalEpisodes += fresh.episodes[flag].length;

  const info = normalizeEpisodeInfo(args.episodeName ?? '');
  const oldIsExplicitSeries =
    info.episode !== undefined || info.isSpecial || info.dateOrdinal !== undefined;
  const typeIsMovie = isMovieType(fresh.type ?? '');

  // 电影 / 单集安全路径：历史集名不带集号、条目为电影，且对应线路只有一集。
  if (!oldIsExplicitSeries && typeIsMovie && totalEpisodes >= 1) {
    const oldEpisodes = args.oldFlag ? (fresh.episodes[args.oldFlag] ?? []) : [];
    if (oldEpisodes.length === 1) {
      return { kind: 'movie', playable: true, flag: args.oldFlag ?? '', index: 0, message: '' };
    }
    if (flags.length === 1 && fresh.episodes[flags[0]].length === 1) {
      return { kind: 'movie', playable: true, flag: flags[0], index: 0, message: '' };
    }
  }

  // URL 唯一命中：历史集名不带显式集号时，按精确地址在所有线路里找唯一命中。
  if (!oldIsExplicitSeries && trimmedUrl) {
    const hits: Array<{ flag: string; index: number }> = [];
    for (const flag of flags) {
      const list = fresh.episodes[flag];
      for (let i = 0; i < list.length; i++) {
        if (list[i].url.trim() === trimmedUrl) hits.push({ flag, index: i });
      }
    }
    if (hits.length === 1) {
      return { kind: 'unique', playable: true, flag: hits[0].flag, index: hits[0].index, message: '' };
    }
  }

  // 全片只有一集且历史集名不带集号：按电影处理。
  if (totalEpisodes === 1 && !oldIsExplicitSeries) {
    return { kind: 'movie', playable: true, flag: flags[0], index: 0, message: '' };
  }

  // 显式集号：按精确集名（季+集）在所有线路里找唯一命中。
  if (oldIsExplicitSeries) {
    const exact: Array<{ flag: string; index: number }> = [];
    for (const flag of flags) {
      const list = fresh.episodes[flag];
      for (let i = 0; i < list.length; i++) {
        const target = normalizeEpisodeInfo(list[i].name);
        if (
          target.episode === info.episode &&
          target.season === info.season &&
          target.dateOrdinal === info.dateOrdinal
        ) {
          // 特辑必须同名（cleanTitle）才算命中，避免多个 SP 混淆。
          if (info.isSpecial) {
            if (target.cleanTitle.trim() === info.cleanTitle.trim()) exact.push({ flag, index: i });
          } else {
            exact.push({ flag, index: i });
          }
        }
      }
    }
    // 同线路优先。
    const preferred = exact.filter((e) => e.flag === args.oldFlag);
    const pool = preferred.length ? preferred : exact;
    if (pool.length === 1) {
      return { kind: 'unique', playable: true, flag: pool[0].flag, index: pool[0].index, message: '' };
    }
    if (pool.length > 1) {
      // 检查是否存在季冲突（命中项里有与目标季不同的）——上游按 conflict 拒绝。
      const seasonConflict = pool.some((c) => {
        const target = normalizeEpisodeInfo(fresh.episodes[c.flag][c.index].name);
        return target.season !== undefined && info.season !== undefined && target.season !== info.season;
      });
      return seasonConflict
        ? refuse('conflict', '历史集数与当前线路存在季/版本冲突，未自动续播，请在详情页手动选择')
        : refuse('ambiguous', '历史集在当前线路存在多个无法区分的候选，未自动续播，请手动确认');
    }
    // 有显式集号但一条都没命中：缺集。
    return refuse('missing', '当前线路缺少历史记录的同一季/同一集，未自动续播');
  }

  // 无显式集号、无 URL 唯一命中：不按数组下标猜集（上游核心约束）。
  return refuse('offline', '旧线路已失效且无法唯一确认同一集，未自动续播');
}
