/**
 * 新建 / 编辑家庭成员档案的纯规则（对齐上游 `ui/widgets/family_profiles/family_member_editor.dart`
 * 与 `services/family_profiles/family_profile_rules.dart`）。
 *
 * 只产出草稿与权限判定，不写存储、不保存密码、不切换当前成员。
 * 保存中锁定重复提交；宿主快照代次变化时丢弃迟到保存结果。
 */

import type { ViewerProfile } from './api';

export const FAMILY_RATING_CHOICES = [0, 6, 12, 16, 18] as const;
export const FAMILY_NAME_MAX_LENGTH = 24;
export const CHILD_PRESET_RATING = 12;

export type FamilyAction = 'switchMember' | 'create' | 'edit' | 'exportData' | 'importData';
export type FamilyAccess = 'allow' | 'verify' | 'deny';

export interface MemberDraft {
  id: string;
  name: string;
  avatarKey: string;
  child: boolean;
  isDefault: boolean;
  maxRating: number;
  allowSearch: boolean;
  allowDownloads: boolean;
}

export function validateMemberName(raw: string): string {
  const name = raw.trim();
  if (!name) return '请输入档案名称。';
  if (name.length > FAMILY_NAME_MAX_LENGTH) return `档案名称最多 ${FAMILY_NAME_MAX_LENGTH} 个字符。`;
  return '';
}

/** 切换儿童档案时套用保守预设；切回成人时恢复默认不限。 */
export function applyChildPreset(child: boolean, current: MemberDraft): MemberDraft {
  return child
    ? { ...current, child: true, maxRating: CHILD_PRESET_RATING, allowSearch: false, allowDownloads: false }
    : { ...current, child: false, maxRating: 18, allowSearch: true, allowDownloads: true };
}

function validRating(v: number): boolean {
  return (FAMILY_RATING_CHOICES as readonly number[]).includes(v);
}

function isWider(target: MemberDraft, previous: MemberDraft): boolean {
  return (
    target.maxRating > previous.maxRating ||
    (!previous.allowSearch && target.allowSearch) ||
    (!previous.allowDownloads && target.allowDownloads)
  );
}

/** 对齐上游 familyAccess：创建成人 / 放宽限制需要家长验证；儿童不得编辑档案。 */
export function familyAccess(args: {
  active: ViewerProfile;
  target: MemberDraft;
  action: FamilyAction;
  previous?: ViewerProfile | null;
}): FamilyAccess {
  const { active, target, action, previous } = args;
  const cleanName = target.name.trim();
  switch (action) {
    case 'switchMember':
      if (!target.id) return 'deny';
      if (target.id === active.id) return 'allow';
      if (!validRating(target.maxRating)) return 'deny';
      if (!active.child) return 'allow';
      if (!target.child) return 'verify';
      return isWider(target, active as unknown as MemberDraft) ? 'verify' : 'allow';
    case 'create':
      if (active.child) return 'deny';
      if (target.id || target.isDefault || !cleanName || !validRating(target.maxRating)) return 'deny';
      return target.child ? 'allow' : 'verify';
    case 'edit':
      if (active.child) return 'deny';
      if (!target.id || !cleanName || !validRating(target.maxRating)) return 'deny';
      if (!previous || previous.id !== target.id) return 'deny';
      if (target.isDefault !== previous.isDefault) return 'deny';
      if (isWider(target, previous as unknown as MemberDraft)) return 'verify';
      if (!target.child && previous.child) return 'verify';
      if (target.child && !previous.child && target.id === active.id) return 'verify';
      return 'allow';
    case 'exportData':
      if (!target.id) return 'deny';
      if (active.child && target.id !== active.id) return 'deny';
      return 'allow';
    case 'importData':
      if (!target.id || active.child) return 'deny';
      return 'verify';
  }
}

export function validateMemberDraft(args: {
  active: ViewerProfile;
  target: MemberDraft;
  action: 'create' | 'edit';
  previous?: ViewerProfile | null;
}): string {
  const nameError = validateMemberName(args.target.name);
  if (nameError) return nameError;
  if (familyAccess(args) === 'deny') {
    return '当前档案状态不允许本次保存，请刷新后重试。';
  }
  return '';
}
