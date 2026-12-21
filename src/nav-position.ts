/**
 * 导航栏位置（对齐上游 yagami-hue/MisaTV a2a82a2）：
 * lib/models/nav_bar_position.dart —— 桌面端可把导航栏放底部/左侧/右侧。
 * Windows 桌面端 configurable 恒为 true；移动端固定 bottom。
 * 纯规则，便于独立自检。
 */

export type NavBarPosition = 'bottom' | 'left' | 'right';

export const NAV_POSITION_LABELS: Record<NavBarPosition, string> = {
  bottom: '底部',
  left: '左侧',
  right: '右侧',
};

/** 桌面 Tauri 端始终可配置。 */
export function navPositionConfigurable(): boolean {
  return true;
}

/** 解析持久化值，坏值回退 bottom。 */
export function parseNavPosition(value: unknown): NavBarPosition {
  return value === 'left' || value === 'right' ? value : 'bottom';
}

/** 不可配置的平台（此处仅桌面）返回 bottom；桌面返回自身。 */
export function effectiveNavPosition(value: unknown, configurable = navPositionConfigurable()): NavBarPosition {
  const parsed = parseNavPosition(value);
  return configurable ? parsed : 'bottom';
}

/** 供 CSS 使用的 data 属性值与边缘提示文案。 */
export function navPositionEdgeHint(position: NavBarPosition): string {
  return NAV_POSITION_LABELS[effectiveNavPosition(position)];
}
