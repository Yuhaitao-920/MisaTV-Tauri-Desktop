/**
 * 沉浸模式方向键焦点恢复纯规则。
 *
 * 对齐上游 `eebce46198` immersive_shell：Windows 上焦点丢失（activeElement 为空
 * 或是容器本身）时，方向键应把焦点恢复到活动面板，而不是被浏览器几何遍历
 * 送到别的区域。这里用可独立测试的函数描述"是否需要恢复焦点"与"下一个焦点目标"。
 */

import {
  v348FocusRestore, v348FocusSync, v348GridMove, v348MoveTvRow,
  type V348RectItem,
} from './v348-immersive-logic';

export { v348FocusSync as focusMemorySync, v348GridMove as gridMove, v348MoveTvRow as moveTvRow };
export type { V348RectItem };

export const DIRECTION_KEYS = ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'] as const;

/** 方向键 → 上游 FocusDirection 口径。 */
export function directionOf(key: string): 'up' | 'down' | 'left' | 'right' | null {
  if (key === 'ArrowUp') return 'up';
  if (key === 'ArrowDown') return 'down';
  if (key === 'ArrowLeft') return 'left';
  if (key === 'ArrowRight') return 'right';
  return null;
}
export type DirectionKey = (typeof DIRECTION_KEYS)[number];

export function isDirectionKey(key: string): key is DirectionKey {
  return (DIRECTION_KEYS as readonly string[]).includes(key);
}

/** 焦点是否在可交互卡片/按钮上（排除 body、容器、documentElement）。 */
export function isFocusOnCard(active: Element | null): boolean {
  if (!active) return false;
  const tag = active.tagName?.toUpperCase();
  if (tag === 'BODY' || tag === 'HTML') return false;
  // 卡片、导航按钮、链接、输入框都算有效焦点。
  return (
    tag === 'BUTTON' ||
    tag === 'A' ||
    tag === 'INPUT' ||
    tag === 'TEXTAREA' ||
    active instanceof HTMLElement && active.hasAttribute('data-id') ||
    active instanceof HTMLElement && active.hasAttribute('data-category')
  );
}

/** 覆盖层（详情/播放器/弹窗）打开时不打扰底层沉浸焦点。 */
export function shouldRestoreFocus(
  key: string,
  active: Element | null,
  overlayOpen: boolean,
  immersive: boolean,
): boolean {
  return immersive && !overlayOpen && isDirectionKey(key) && !isFocusOnCard(active);
}

/** 选择恢复目标：按上游 FocusMemory.restoreTarget 口径，优先上次聚焦，其次首项；无有效目标则不抢焦点。 */
export function pickRestoreTarget(root: ParentNode): HTMLElement | null {
  const cards = Array.from(root.querySelectorAll<HTMLElement>(
    '.im-card, .im-hero__card, [data-category], [data-id]',
  ));
  const keys = cards.map((c, i) => c.dataset.id || c.dataset.category || `card-${i}`);
  const focused = root.querySelector<HTMLElement>('.is-focused');
  const last = focused ? (focused.dataset.id || focused.dataset.category || null) : null;
  const target = v348FocusRestore(keys, last, keys[0] ?? null).restoreTarget;
  if (!target) return null;
  const idx = keys.indexOf(target);
  const el = cards[idx];
  return el && typeof el.focus === 'function' ? el : null;
}
