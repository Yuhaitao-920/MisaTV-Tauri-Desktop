/**
 * 沉浸模式方向键焦点恢复纯规则。
 *
 * 对齐上游 `eebce46198` immersive_shell：Windows 上焦点丢失（activeElement 为空
 * 或是容器本身）时，方向键应把焦点恢复到活动面板，而不是被浏览器几何遍历
 * 送到别的区域。这里用可独立测试的函数描述"是否需要恢复焦点"与"下一个焦点目标"。
 */

export const DIRECTION_KEYS = ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'] as const;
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

/** 选择恢复目标：优先当前 is-focused 卡片，其次可聚焦的第一张卡片。 */
export function pickRestoreTarget(root: ParentNode): HTMLElement | null {
  const focused = root.querySelector<HTMLElement>('.is-focused');
  if (focused && typeof focused.focus === 'function') return focused;
  const first = root.querySelector<HTMLElement>(
    '.im-card, .im-hero__card, [data-category], [data-id]',
  );
  return first ?? null;
}
