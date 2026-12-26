/**
 * v3.54 上游 `0c69b91d5dfe`（TV #115：keep horizontal focus in the current poster row）1:1 落地。
 *
 * 对应上游：
 * - `lib/ui/immersive/tv_vertical_focus.dart`：`tvFocusBounds` 布局就绪过滤；
 *   `moveTvRow` 换行后 `FocusTraversalGroup.maybeOfNode(current)?.invalidateScopeData(scope)`。
 * - `lib/ui/immersive/immersive_remote_scope.dart`：`posterGrid` 归属判定 + `moveTvPosterColumn`
 *   同行最近列横移、行尾消费按键、首列 `onLeftEdge` 返回侧栏、`showOnScreen`。
 * - `lib/ui/immersive/immersive_shell.dart`：`kMisaTv` 下优先消费海报列方向键。
 *
 * 纯决策函数与 DOM 执行器分离，便于单测与后端同口径核对。
 */

export interface TvFocusRect {
  id: string;
  left: number;
  top: number;
  right: number;
  bottom: number;
  width: number;
  height: number;
  /** 可选：是否属于海报网格（DOM 版由 posterGrid 计算；纯决策版显式传入）。 */
  inPosterGrid?: boolean;
  /** 可选：是否布局就绪（DOM 版由 tvFocusBounds 计算；纯决策版默认 true）。 */
  laidOut?: boolean;
}

export interface PosterColumnResult {
  id: string;
  consumed: boolean;
  edge: 'none' | 'left' | 'right';
  returnToRail: boolean;
}

/** 上游 `tvFocusBounds`：只接受已挂载、有非零尺寸、坐标有限的节点。 */
export function tvFocusBounds(el: Element | null | undefined): DOMRect | null {
  if (!el || !(el instanceof HTMLElement) || !el.isConnected) return null;
  const rect = el.getBoundingClientRect();
  const finite = [rect.left, rect.top, rect.right, rect.bottom, rect.width, rect.height]
    .every((v) => Number.isFinite(v));
  if (!finite || rect.width <= 0 || rect.height <= 0) return null;
  return rect;
}

/** 上游 `posterGrid`：当前焦点必须位于 ImmersiveCard 所在海报网格之内。 */
export function posterGrid(el: Element | null | undefined, area?: ParentNode): Element | null {
  if (!el || !(el instanceof HTMLElement)) return null;
  const card = el.closest<HTMLElement>('.im-card, [data-poster-card]');
  if (!card) return null;
  const grid = card.closest<HTMLElement>('[data-poster-grid], .im-shelf__track, .im-poster-grid');
  if (!grid) return null;
  if (area && !area.contains(grid)) return null;
  return grid;
}

/**
 * 上游 `moveTvPosterColumn` 纯几何版：
 * 只在同一个海报网格的当前行内横移；列数随窗口变化，末行也可能不满。
 * 同行判定 `|rect.top - from.top| <= 1`；按 dx 最近挑选，行尾同样消费按键。
 */
export function movePosterColumnFromRects(
  items: TvFocusRect[],
  currentId: string,
  right: boolean,
  opts: { onLeftEdge?: boolean; gridOf?: (id: string) => string | null } = {},
): PosterColumnResult {
  const from = items.find((it) => it.id === currentId && it.laidOut !== false);
  if (!from) return { id: '', consumed: false, edge: 'none', returnToRail: false };
  const fromGrid = opts.gridOf?.(currentId) ?? 'poster-grid';
  let next: TvFocusRect | null = null;
  let nearest = Infinity;
  for (const it of items) {
    if (it.id === currentId || it.laidOut === false || it.inPosterGrid === false) continue;
    if ((opts.gridOf?.(it.id) ?? 'poster-grid') !== fromGrid) continue;
    if (Math.abs(it.top - from.top) > 1) continue;
    const fromCenter = (from.left + from.right) / 2;
    const itCenter = (it.left + it.right) / 2;
    const dx = (itCenter - fromCenter) * (right ? 1 : -1);
    if (dx > 0 && dx < nearest) {
      nearest = dx;
      next = it;
    }
  }
  if (next) return { id: next.id, consumed: true, edge: 'none', returnToRail: false };
  if (!right && opts.onLeftEdge) {
    return { id: currentId, consumed: true, edge: 'left', returnToRail: true };
  }
  // 行尾也要消费按键，否则默认遍历可能选中其他行或翻页按钮。
  return { id: currentId, consumed: true, edge: right ? 'right' : 'none', returnToRail: false };
}

/**
 * 上游 `moveTvPosterColumn` DOM 执行器：
 * 返回 true 表示按键已被消费（调用方应 preventDefault）。
 */
export function moveTvPosterColumn(
  area: HTMLElement,
  key: string,
  opts: { onLeftEdge?: () => void } = {},
): boolean {
  const right = key === 'ArrowRight';
  if (!right && key !== 'ArrowLeft') return false;
  const current = document.activeElement;
  if (!(current instanceof HTMLElement) || !area.contains(current)) return false;
  const grid = posterGrid(current, area);
  if (!grid) return false;
  const from = tvFocusBounds(current);
  if (!from) return true;

  const nodes = Array.from(area.querySelectorAll<HTMLElement>('.im-card, [data-poster-card]'));
  let next: HTMLElement | null = null;
  let nearest = Infinity;
  for (const node of nodes) {
    if (node === current || posterGrid(node, area) !== grid) continue;
    const rect = tvFocusBounds(node);
    if (!rect || Math.abs(rect.top - from.top) > 1) continue;
    const dx = (rect.left + rect.width / 2 - (from.left + from.width / 2)) * (right ? 1 : -1);
    if (dx > 0 && dx < nearest) {
      nearest = dx;
      next = node;
    }
  }
  if (!next && !right && opts.onLeftEdge) {
    opts.onLeftEdge();
    return true;
  }
  const target = next ?? current;
  target.focus();
  target.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  return true;
}

/** 上游 `moveTvRow` 换行后调用 `invalidateScopeData(scope)` 的 DOM 等价语义。 */
export function invalidateTraversalData(el: HTMLElement | null | undefined): boolean {
  if (!el || !el.isConnected) return false;
  const area = el.closest<HTMLElement>('[data-poster-grid], .im-shelf__track, .im-content') ?? el;
  delete area.dataset.traversalOrder;
  // 读取布局属性触发一次重排，使后续方向键使用新焦点位置而非换行前的陈旧几何。
  void area.offsetWidth;
  return true;
}

/** 上游 `tvFocusBounds` 过滤：仅保留已布局且尺寸非零的节点。 */
export function laidOutRects<T extends { id: string }>(
  items: T[],
  boundsOf: (item: T) => { top: number; height: number; width?: number } | null,
): T[] {
  return items.filter((it) => {
    const b = boundsOf(it);
    return !!b
      && Number.isFinite(b.top)
      && Number.isFinite(b.height)
      && b.height > 0
      && (b.width === undefined || b.width > 0);
  });
}
