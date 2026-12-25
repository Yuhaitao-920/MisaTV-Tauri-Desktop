/**
 * 桌面窗口拖拽命中规则（对齐上游 `lib/ui/widgets/app_title_bar.dart`
 * 的 `windowPageToolbar`：Windows 二级路由的工具栏同样可拖拽并带窗口控件）。
 *
 * 透明窗口下原生 data-tauri-drag-region 拖拽不稳定，桌面端统一用 pointerdown
 * 委托 + windowStartDrag；显式排除按钮/输入框，避免抢走点击。
 */

export const DRAG_HEADER_SELECTORS = [
  '.titlebar', '.home-header', '.search-head', '.live-head', '.lib-head',
  '.feat-head', '.follow-head', '.set-head', '.detail-topbar', '.player-top',
  '.sub-head', '.sub-section-head', '.immersive-top', '.immersive-header',
  '.im-topbar', '.im-rail__brand', '.im-drag', '.panel__head', '.panel__title', '.dialog__head',
] as const;

export const NO_DRAG_SELECTORS = [
  'button', 'a', 'input', 'select', 'textarea', '[role="button"]',
  '[data-action]', '[data-feature]', '[data-set-page]', '[data-section-toggle]',
  '[data-win]', '[data-close]', '[data-player-back]', '[data-sub-back]',
  '.switch', '.search-bar', '.icon-btn', '.btn-primary', '.btn-ghost',
] as const;

export function isDragHeaderTarget(
  target: Element | null,
  headers: readonly string[] = DRAG_HEADER_SELECTORS,
  excludes: readonly string[] = NO_DRAG_SELECTORS,
): boolean {
  if (!target || !headers.length) return false;
  if (excludes.length && target.closest(excludes.join(','))) return false;
  return !!target.closest(headers.join(','));
}
