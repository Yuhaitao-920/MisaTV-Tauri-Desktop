/**
 * 桌面全局快捷键与剪贴板纯规则（对齐上游 yagami-hue/MisaTV 94b532f4 / 30c3b0c2）：
 * - lib/ui/shell/app_shell.dart：Ctrl+1..6 按导航顺序切换页面（仅桌面端）。
 * - lib/ui/pages/discovery_navigation.dart：Ctrl+F 站内搜索、Esc 返回；
 *   Alt/Meta/Shift 组合键不拦截，只监听当前可见且位于栈顶的页面。
 * - lib/models/windows_render.dart 同批 UI 约定：复制直链 / 复制名称这类动作
 *   只复制用户可见的纯文本，不携带请求头、Cookie 或凭据。
 *
 * 全部为纯规则，不依赖 DOM/Tauri，便于独立自检。
 */

/** 与 src/components/nav.ts 的 tabs 顺序一致：home/search/live/library/features/settings。 */
export const NAV_TAB_KEYS = ['home', 'search', 'live', 'library', 'features', 'settings'] as const;
export type NavTabKey = (typeof NAV_TAB_KEYS)[number];

export interface KeyLike {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  shiftKey?: boolean;
}

/**
 * 解析 Ctrl+数字导航快捷键，返回目标 tab 索引（0..5），非快捷键返回 null。
 * 对齐上游 SingleActivator(digitN, control: true)：只接受 Ctrl（不接受 Meta/Alt/Shift），
 * 且数字必须在导航项数量范围内。
 */
export function ctrlDigitTabIndex(e: KeyLike, tabCount = NAV_TAB_KEYS.length): number | null {
  if (!e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return null;
  if (!/^Digit[1-9]$/.test(e.key) && !/^[1-9]$/.test(e.key)) return null;
  const n = Number(e.key.replace(/^Digit/, ''));
  const idx = n - 1;
  return idx >= 0 && idx < tabCount ? idx : null;
}

/**
 * 是否为 Ctrl+F 站内搜索快捷键。对齐上游 DiscoveryNavigation：
 * 只接受 Ctrl+F、排除 Alt/Meta/Shift；大写 F（Shift+F）不算。
 */
export function isFindShortcut(e: KeyLike): boolean {
  if (!e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return false;
  return e.key === 'f' || e.key === 'F' || e.key === 'Find';
}

/**
 * 是否应由页面级返回处理 Esc。对齐上游：Escape 且无 Ctrl/Alt/Meta/Shift。
 * 注意 Shift+Escape 不拦截（上游 keys.isShiftPressed 直接 ignored）。
 */
export function isPlainEscape(e: KeyLike): boolean {
  return e.key === 'Escape' && !e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey;
}

/**
 * 复制直链/名称前的安全清洗：只保留单行纯文本，去掉首尾空白与换行，
 * 防止把多行诊断或带换行的 Cookie 误贴进剪贴板。URL 保留原样（含查询串）。
 */
export function copyableText(value: string | null | undefined): string {
  if (!value) return '';
  return value.replace(/[\r\n\t]+/g, ' ').trim();
}
