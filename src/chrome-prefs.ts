/**
 * 播放器控制栏动作排序与隐藏偏好（对齐上游 player/player_assistant_prefs.dart::PlayerChromePrefs）。
 * - 设置入口永不被移除；未列出的动作补在末尾，保证有效顺序稳定。
 * - 按成员作用域持久化；纯规则不依赖 DOM。
 */

export const CHROME_ACTION_IDS = [
  'episodes', 'lines', 'danmaku', 'subtitles', 'audio', 'skip',
  'details', 'diagnosis', 'settings', 'speed', 'refresh', 'volume',
] as const;
export type ChromeActionId = (typeof CHROME_ACTION_IDS)[number];

export const DEFAULT_CHROME_ORDER: readonly ChromeActionId[] = [
  'episodes', 'lines', 'danmaku', 'subtitles', 'audio', 'skip',
  'details', 'diagnosis', 'settings', 'speed', 'refresh', 'volume',
];

export interface PlayerChromePrefs {
  order: ChromeActionId[];
  hidden: ChromeActionId[];
}

export function defaultChromePrefs(): PlayerChromePrefs {
  return { order: [...DEFAULT_CHROME_ORDER], hidden: [] };
}

export function chromeStorageKey(memberId: string): string {
  return `misatv.playerChrome.${memberId || 'viewer-default'}`;
}

export function effectiveChromeOrder(order: readonly ChromeActionId[]): ChromeActionId[] {
  const out: ChromeActionId[] = [];
  for (const id of order) {
    if (CHROME_ACTION_IDS.includes(id) && !out.includes(id)) out.push(id);
  }
  for (const id of DEFAULT_CHROME_ORDER) {
    if (!out.includes(id)) out.push(id);
  }
  return out;
}

export function isChromeVisible(prefs: PlayerChromePrefs, id: ChromeActionId): boolean {
  if (id === 'settings') return true;
  return !prefs.hidden.includes(id);
}

export function visibleChromeOrder(prefs: PlayerChromePrefs): ChromeActionId[] {
  return effectiveChromeOrder(prefs.order).filter((id) => isChromeVisible(prefs, id));
}

export function reorderChromeAction(
  prefs: PlayerChromePrefs,
  id: ChromeActionId,
  toIndex: number,
): PlayerChromePrefs {
  const order = effectiveChromeOrder(prefs.order).filter((x) => x !== id);
  const idx = Math.max(0, Math.min(order.length, Math.floor(toIndex)));
  order.splice(idx, 0, id);
  return { ...prefs, order };
}

export function setChromeHidden(
  prefs: PlayerChromePrefs,
  id: ChromeActionId,
  hidden: boolean,
): PlayerChromePrefs {
  if (id === 'settings') return prefs;
  const rest = prefs.hidden.filter((x) => x !== id);
  return { ...prefs, hidden: hidden ? [...rest, id] : rest };
}

export function loadChromePrefs(memberId: string): PlayerChromePrefs {
  const fallback = defaultChromePrefs();
  try {
    const raw = localStorage.getItem(chromeStorageKey(memberId));
    if (!raw) return fallback;
    const obj = JSON.parse(raw) as { order?: unknown; hidden?: unknown };
    const order = Array.isArray(obj.order)
      ? obj.order.filter((x): x is ChromeActionId => CHROME_ACTION_IDS.includes(x as ChromeActionId))
      : fallback.order;
    const hidden = Array.isArray(obj.hidden)
      ? obj.hidden.filter((x): x is ChromeActionId =>
          CHROME_ACTION_IDS.includes(x as ChromeActionId) && x !== 'settings')
      : [];
    return { order: effectiveChromeOrder(order), hidden };
  } catch {
    return fallback;
  }
}

export function saveChromePrefs(memberId: string, prefs: PlayerChromePrefs): boolean {
  try {
    localStorage.setItem(chromeStorageKey(memberId), JSON.stringify({
      version: 1,
      updatedAtMs: Date.now(),
      order: effectiveChromeOrder(prefs.order),
      hidden: prefs.hidden.filter((x) => x !== 'settings'),
    }));
    return true;
  } catch {
    return false;
  }
}
