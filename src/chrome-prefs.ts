/**
 * 播放器控制栏动作排序与隐藏偏好（对齐上游 player/player_assistant_prefs.dart::PlayerChromePrefs）。
 * - 设置入口永不被移除；未列出的动作补在末尾，保证有效顺序稳定。
 * - pinned：用户主动开启的工具在窄窗也保留（1.7.3+22 新增）；旧配置未指定时沿用自动折叠。
 * - playbackControl = refresh / volume；menuOnly = diagnosis / settings。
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
  pinned?: ChromeActionId[];
}

export function isPlaybackControl(id: ChromeActionId): boolean {
  return id === 'refresh' || id === 'volume';
}

export function isMenuOnly(id: ChromeActionId): boolean {
  return id === 'diagnosis' || id === 'settings';
}

export function chromeActionGroup(id: ChromeActionId): '内容工具' | '播放控制' | '仅在「更多」显示' {
  if (isPlaybackControl(id)) return '播放控制';
  if (isMenuOnly(id)) return '仅在「更多」显示';
  return '内容工具';
}

export function defaultChromePrefs(): PlayerChromePrefs {
  return { order: [...DEFAULT_CHROME_ORDER], hidden: [], pinned: [] };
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

/** 窄窗是否保留该工具：pinned 优先，playbackControl / menuOnly 始终可进入对应分组。 */
export function chromeRowShown(
  prefs: PlayerChromePrefs,
  id: ChromeActionId,
  available: boolean,
  bar: readonly ChromeActionId[],
  mobile = false,
): boolean {
  const pinned = prefs.pinned ?? [];
  return isChromeVisible(prefs, id)
    && available
    && (isPlaybackControl(id) || isMenuOnly(id) || bar.includes(id)
      || (mobile && id === 'skip') || pinned.includes(id));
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
  const pinned = (prefs.pinned ?? []).filter((x) => x !== id);
  if (hidden) {
    return { ...prefs, hidden: [...rest, id], pinned };
  }
  if (!isPlaybackControl(id) && !isMenuOnly(id)) pinned.push(id);
  return { ...prefs, hidden: rest, pinned };
}

export function chromeGroups(prefs: PlayerChromePrefs): Record<'内容工具' | '播放控制' | '仅在「更多」显示', ChromeActionId[]> {
  const order = effectiveChromeOrder(prefs.order);
  return {
    内容工具: order.filter((id) => !isPlaybackControl(id) && !isMenuOnly(id)),
    播放控制: order.filter(isPlaybackControl),
    '仅在「更多」显示': order.filter(isMenuOnly),
  };
}

export function loadChromePrefs(memberId: string): PlayerChromePrefs {
  const fallback = defaultChromePrefs();
  try {
    const raw = localStorage.getItem(chromeStorageKey(memberId));
    if (!raw) return fallback;
    const obj = JSON.parse(raw) as { order?: unknown; hidden?: unknown; pinned?: unknown };
    const order = Array.isArray(obj.order)
      ? obj.order.filter((x): x is ChromeActionId => CHROME_ACTION_IDS.includes(x as ChromeActionId))
      : fallback.order;
    const hidden = Array.isArray(obj.hidden)
      ? obj.hidden.filter((x): x is ChromeActionId =>
          CHROME_ACTION_IDS.includes(x as ChromeActionId) && x !== 'settings')
      : [];
    const pinned = Array.isArray(obj.pinned)
      ? obj.pinned.filter((x): x is ChromeActionId =>
          CHROME_ACTION_IDS.includes(x as ChromeActionId)
          && !hidden.includes(x)
          && !isPlaybackControl(x)
          && !isMenuOnly(x))
      : [];
    return { order: effectiveChromeOrder(order), hidden, pinned };
  } catch {
    return fallback;
  }
}

export function saveChromePrefs(memberId: string, prefs: PlayerChromePrefs): boolean {
  try {
    localStorage.setItem(chromeStorageKey(memberId), JSON.stringify({
      version: 2,
      updatedAtMs: Date.now(),
      order: effectiveChromeOrder(prefs.order),
      hidden: prefs.hidden.filter((x) => x !== 'settings'),
      pinned: (prefs.pinned ?? []).filter((x) =>
        !prefs.hidden.includes(x) && !isPlaybackControl(x) && !isMenuOnly(x)),
    }));
    return true;
  } catch {
    return false;
  }
}
