/**
 * 追剧剧集面板与分组编辑规则（对齐上游 `ui/widgets/follow_center/follow_panels.dart`）。
 *
 * 纯规则层：剧集信任序、更新徽章、分组名校验与删除保护，不依赖 DOM。
 */

export interface FollowEpisodeLike {
  id: string;
  label: string;
  watched: boolean;
  /** 明确季/集号，未知为 null。 */
  order?: number | null;
  /** 来源是否给出确认播出日期（confirmed / estimated / none）。 */
  scheduleTrust?: 'confirmed' | 'estimated' | 'none';
  playable?: boolean;
}

export const FOLLOW_GROUP_NAME_MAX = 24;

/** 按可信序号排序；序号未知的集保留原始顺序并排在已知集之后。 */
export function followEpisodeOrder(episodes: readonly FollowEpisodeLike[]): FollowEpisodeLike[] {
  return episodes
    .map((ep, index) => ({ ep, index }))
    .sort((a, b) => {
      const ao = a.ep.order ?? null;
      const bo = b.ep.order ?? null;
      if (ao !== null && bo !== null) return ao - bo || a.index - b.index;
      if (ao !== null) return -1;
      if (bo !== null) return 1;
      return a.index - b.index;
    })
    .map((x) => x.ep);
}

/** 行状态：已看 / 有更新（仅 confirmed 日期）/ 可播 / 不可播。 */
export function followEpisodeRowState(
  ep: FollowEpisodeLike,
  hasNewerWatched: boolean,
): { label: string; badge: string; tone: 'watched' | 'new' | 'ready' | 'unavailable' } {
  if (ep.watched) return { label: '已看', badge: '✓', tone: 'watched' };
  const playable = ep.playable !== false;
  if (!playable) return { label: '暂不可播', badge: '', tone: 'unavailable' };
  if (hasNewerWatched && ep.scheduleTrust === 'confirmed') {
    return { label: '有更新', badge: 'NEW', tone: 'new' };
  }
  return { label: '可播', badge: '', tone: 'ready' };
}

/** 分组名校验：去首尾空白、长度上限、同层不可重名（忽略大小写）。 */
export function validateFollowGroupName(
  raw: string,
  existingNames: readonly string[],
  currentName = '',
): { ok: boolean; name: string; reason: string } {
  const name = raw.trim().replace(/\s+/g, ' ');
  if (!name) return { ok: false, name: '', reason: '请输入分组名称' };
  if ([...name].length > FOLLOW_GROUP_NAME_MAX) {
    return { ok: false, name, reason: `分组名称最多 ${FOLLOW_GROUP_NAME_MAX} 个字符` };
  }
  const lower = name.toLowerCase();
  const duplicate = existingNames.some(
    (x) => x !== currentName && x.trim().toLowerCase() === lower,
  );
  if (duplicate) return { ok: false, name, reason: '已有同名分组' };
  return { ok: true, name, reason: '' };
}

/** 删除分组保护：非空分组必须显式确认，避免误丢组内作品归属。 */
export function followDeleteGroupGuard(
  workCount: number,
  confirmed: boolean,
): { allowed: boolean; reason: string } {
  if (workCount <= 0) return { allowed: true, reason: '' };
  if (!confirmed) return { allowed: false, reason: `该分组下还有 ${workCount} 部作品，需确认后删除` };
  return { allowed: true, reason: '' };
}
