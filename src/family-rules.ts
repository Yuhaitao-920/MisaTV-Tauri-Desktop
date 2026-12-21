/**
 * 上游 family_profiles 纯规则层 TypeScript 移植（v2.72）。
 *
 * 来源：
 * - lib/services/family_profiles/family_profile_models.dart
 * - lib/services/family_profiles/family_profile_rules.dart
 * - lib/services/family_profiles/family_allowances.dart
 *
 * 约束：不读写 AppState / DOM / 存储，只做判定与许可集合运算。
 * 许可只覆盖「未知分级」，不能越过设备/成员分级上限、关键词过滤、
 * 禁止搜索或禁止下载；按 memberId + profileId + workId 三元组生效。
 */

export const FAMILY_RATING_MIN = 0;
export const FAMILY_RATING_MAX = 18;
export const FAMILY_RATING_CHOICES = [0, 6, 12, 16, 18] as const;

export const FamilySurface = {
  search: 'search',
  recommend: 'recommend',
  history: 'history',
  favorite: 'favorite',
  follow: 'follow',
  download: 'download',
  reminder: 'reminder',
  push: 'push',
} as const;
export type FamilySurfaceKey = (typeof FamilySurface)[keyof typeof FamilySurface];
const SURFACES: readonly string[] = Object.values(FamilySurface);

export interface FamilyMember {
  id: string;
  name: string;
  child: boolean;
  maxRating: number;
  allowSearch: boolean;
  allowDownloads: boolean;
}

export interface FamilyLimits {
  maxRating: number;
  allowSearch: boolean;
  allowDownloads: boolean;
}

export type FamilyContentVerdict =
  | 'allowed'
  | 'guardianApproved'
  | 'unknownRating'
  | 'invalidRating'
  | 'blockedByFilter'
  | 'deviceLimit'
  | 'memberLimit'
  | 'searchDisabled'
  | 'downloadDisabled'
  | 'unknownSurface';

const clampRating = (v: number): number => Math.max(FAMILY_RATING_MIN, Math.min(FAMILY_RATING_MAX, v));

/** 设备与成员限制逐项取更严的一方（上游 effectiveFamilyLimits）。 */
export function effectiveFamilyLimits(member: FamilyMember, device: FamilyLimits): FamilyLimits {
  return {
    maxRating: Math.min(clampRating(member.maxRating), clampRating(device.maxRating)),
    allowSearch: member.allowSearch && device.allowSearch,
    allowDownloads: member.allowDownloads && device.allowDownloads,
  };
}

/** 带家长许可的内容判定（上游 familyContentVerdict）。 */
export function familyContentVerdict(args: {
  member: FamilyMember;
  device: FamilyLimits;
  surface: string;
  blockedByFilter: boolean;
  rating?: number | null;
  guardianApproved?: boolean;
}): FamilyContentVerdict {
  const { member, device, surface } = args;
  if (!SURFACES.includes(surface)) return 'unknownSurface';
  if (args.blockedByFilter) return 'blockedByFilter';
  const limits = effectiveFamilyLimits(member, device);
  if (surface === FamilySurface.search && !limits.allowSearch) return 'searchDisabled';
  if (surface === FamilySurface.download && !limits.allowDownloads) return 'downloadDisabled';
  if (args.rating !== undefined && args.rating !== null) {
    if (args.rating < FAMILY_RATING_MIN || args.rating > FAMILY_RATING_MAX) return 'invalidRating';
    if (args.rating > limits.maxRating) {
      return clampRating(device.maxRating) <= clampRating(member.maxRating) ? 'deviceLimit' : 'memberLimit';
    }
    return 'allowed';
  }
  return args.guardianApproved ? 'guardianApproved' : 'unknownRating';
}

/** 只有明确允许（含家长许可）才为 true。 */
export function familyContentAllowedByProfile(args: Parameters<typeof familyContentVerdict>[0]): boolean {
  const v = familyContentVerdict(args);
  return v === 'allowed' || v === 'guardianApproved';
}

export interface FamilyAllowance {
  memberId: string;
  profileId: string;
  workId: string;
  grantedAtMs: number;
}

/** 家长许可集合：只保留三元组 + 时间，不保存标题/播放地址/凭据。 */
export class FamilyAllowanceBook {
  private constructor(private readonly entries: FamilyAllowance[]) {}

  static empty(): FamilyAllowanceBook { return new FamilyAllowanceBook([]); }

  /** 宽容解析：结构损坏/未知字段/版本不符返回 null，绝不静默当成空集合。 */
  static fromJson(raw: unknown): FamilyAllowanceBook | null {
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
    const obj = raw as Record<string, unknown>;
    if (obj.version !== 1 || !Array.isArray(obj.entries)) return null;
    const entries: FamilyAllowance[] = [];
    for (const item of obj.entries) {
      if (!item || typeof item !== 'object' || Array.isArray(item)) return null;
      const e = item as Record<string, unknown>;
      if (typeof e.memberId !== 'string' || !e.memberId) return null;
      if (typeof e.profileId !== 'string' || !e.profileId) return null;
      if (typeof e.workId !== 'string' || !e.workId) return null;
      if (typeof e.grantedAtMs !== 'number' || !Number.isFinite(e.grantedAtMs)) return null;
      entries.push({ memberId: e.memberId, profileId: e.profileId, workId: e.workId, grantedAtMs: e.grantedAtMs });
    }
    return new FamilyAllowanceBook(dedupe(entries));
  }

  toJson(): { version: number; entries: FamilyAllowance[] } {
    return { version: 1, entries: this.entries.map((e) => ({ ...e })) };
  }

  get size(): number { return this.entries.length; }

  allows(memberId: string, profileId: string, workId: string): boolean {
    return this.entries.some((e) => e.memberId === memberId && e.profileId === profileId && e.workId === workId);
  }

  grant(entry: FamilyAllowance): FamilyAllowanceBook {
    return new FamilyAllowanceBook(dedupe([...this.entries, entry]));
  }

  revoke(memberId: string, profileId: string, workId: string): FamilyAllowanceBook {
    return new FamilyAllowanceBook(this.entries.filter((e) =>
      !(e.memberId === memberId && e.profileId === profileId && e.workId === workId)));
  }

  revokeMember(memberId: string): FamilyAllowanceBook {
    return new FamilyAllowanceBook(this.entries.filter((e) => e.memberId !== memberId));
  }
}

function dedupe(raw: FamilyAllowance[]): FamilyAllowance[] {
  const seen = new Set<string>();
  const out: FamilyAllowance[] = [];
  for (const e of raw) {
    const key = `${e.memberId}\u0000${e.profileId}\u0000${e.workId}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(e);
  }
  return out;
}
