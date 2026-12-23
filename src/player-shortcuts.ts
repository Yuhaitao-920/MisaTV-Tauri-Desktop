/**
 * 播放器可配置键盘快捷键（对齐上游 player/player_assistant_prefs.dart::PlayerShortcuts）。
 * - 11 个动作，默认键位与上游一致；下一集/上一集默认未绑定（0 = 未绑定）。
 * - 冲突明确处理：把冲突键让给新动作，原动作退回默认键或交换旧键。
 * - 返回键永不可被移除；持久化按成员作用域隔离；纯规则不依赖 DOM。
 */

export const PLAYER_SHORTCUT_IDS = [
  'togglePlay', 'seekBackward', 'seekForward', 'volumeUp', 'volumeDown',
  'toggleMute', 'toggleFullscreen', 'showHelp', 'back',
  'nextEpisode', 'previousEpisode',
] as const;
export type PlayerShortcutId = (typeof PLAYER_SHORTCUT_IDS)[number];

/** 与上游默认键位语义一致的自洽键位编号（桌面端独立持久化，不跨端同步）。 */
export const DEFAULT_PLAYER_SHORTCUT_KEY_IDS: Record<PlayerShortcutId, number> = {
  togglePlay: 32,       // space
  seekBackward: 30502,  // arrowLeft
  seekForward: 30503,   // arrowRight
  volumeUp: 30500,      // arrowUp
  volumeDown: 30501,    // arrowDown
  toggleMute: 77,       // keyM
  toggleFullscreen: 70, // keyF
  showHelp: 72,         // keyH
  back: 4189,           // escape
  nextEpisode: 0,
  previousEpisode: 0,
};

/** 键盘 event.code 与 LogicalKeyboardKey.keyId 的双向映射（桌面常用键）。 */
export const CODE_TO_KEY_ID: Record<string, number> = {
  Space: 32,
  ArrowUp: 30500, ArrowDown: 30501, ArrowLeft: 30502, ArrowRight: 30503,
  KeyM: 77, KeyF: 70, KeyH: 72, Escape: 4189, F1: 4254,
  KeyN: 78, KeyP: 80, KeyJ: 74, KeyK: 75, KeyL: 76,
};

const KEY_ID_TO_LABEL: Record<number, string> = {
  32: 'Space',
  30500: '↑', 30501: '↓', 30502: '←', 30503: '→',
  77: 'M', 70: 'F', 72: 'H', 78: 'N', 80: 'P', 74: 'J', 75: 'K', 76: 'L',
  4189: 'Esc', 4254: 'F1',
};

export const PLAYER_SHORTCUT_LABELS: Record<PlayerShortcutId, string> = {
  togglePlay: '播放/暂停',
  seekBackward: '快退 10 秒',
  seekForward: '快进 10 秒',
  volumeUp: '音量增大',
  volumeDown: '音量减小',
  toggleMute: '静音切换',
  toggleFullscreen: '全屏切换',
  showHelp: '快捷键帮助',
  back: '返回 / 退出全屏',
  nextEpisode: '下一集',
  previousEpisode: '上一集',
};

export function isShortcutBound(keyId: number): boolean {
  return Number.isFinite(keyId) && keyId > 0;
}

export function logicalKeyDisplayName(keyId: number): string {
  if (!isShortcutBound(keyId)) return '未绑定';
  return KEY_ID_TO_LABEL[keyId] ?? `Key#${keyId}`;
}

export function playerShortcutLabel(id: PlayerShortcutId): string {
  return PLAYER_SHORTCUT_LABELS[id] ?? id;
}

export function defaultPlayerShortcuts(): Record<PlayerShortcutId, number> {
  return { ...DEFAULT_PLAYER_SHORTCUT_KEY_IDS };
}

export function shortcutStorageKey(memberId: string): string {
  return `misatv.playerShortcuts.${memberId || 'viewer-default'}`;
}

export function loadPlayerShortcuts(memberId: string): Record<PlayerShortcutId, number> {
  const out = defaultPlayerShortcuts();
  try {
    const raw = localStorage.getItem(shortcutStorageKey(memberId));
    if (!raw) return out;
    const obj = JSON.parse(raw) as { bindings?: Record<string, unknown> };
    const bindings = obj?.bindings ?? {};
    for (const id of PLAYER_SHORTCUT_IDS) {
      const v = bindings[id];
      if (typeof v === 'number' && Number.isFinite(v) && v > 0) out[id] = v;
    }
    // 返回键永不可空缺/被移除。
    out.back = DEFAULT_PLAYER_SHORTCUT_KEY_IDS.back;
    return out;
  } catch {
    return out;
  }
}

export function savePlayerShortcuts(
  memberId: string,
  bindings: Record<PlayerShortcutId, number>,
): boolean {
  try {
    localStorage.setItem(shortcutStorageKey(memberId), JSON.stringify({
      version: 1,
      updatedAtMs: Date.now(),
      bindings,
    }));
    return true;
  } catch {
    return false;
  }
}

export function restoreDefaultShortcuts(memberId: string): boolean {
  return savePlayerShortcuts(memberId, defaultPlayerShortcuts());
}

export function shortcutConflictOf(
  bindings: Record<PlayerShortcutId, number>,
  id: PlayerShortcutId,
  keyId: number,
): PlayerShortcutId | null {
  if (!isShortcutBound(keyId) || id === 'back') return null;
  for (const other of PLAYER_SHORTCUT_IDS) {
    if (other !== id && bindings[other] === keyId) return other;
  }
  return null;
}

export function rebindPlayerShortcut(
  bindings: Record<PlayerShortcutId, number>,
  id: PlayerShortcutId,
  keyId: number,
  swap?: number,
): Record<PlayerShortcutId, number> {
  const out = { ...bindings };
  if (id === 'back') return out;
  const conflict = shortcutConflictOf(out, id, keyId);
  const previous = out[id];
  out[id] = keyId;
  if (conflict) {
    const fallback = swap ?? DEFAULT_PLAYER_SHORTCUT_KEY_IDS[conflict];
    out[conflict] = fallback === keyId ? previous : fallback;
    if (out[conflict] === keyId) out[conflict] = previous;
  }
  out.back = DEFAULT_PLAYER_SHORTCUT_KEY_IDS.back;
  return out;
}

export function shortcutActionForKeyId(
  bindings: Record<PlayerShortcutId, number>,
  keyId: number,
): PlayerShortcutId | null {
  if (!isShortcutBound(keyId)) return null;
  for (const id of PLAYER_SHORTCUT_IDS) {
    if (bindings[id] === keyId) return id;
  }
  return null;
}
