/**
 * 换台菜单频道网格几何（对齐上游 `lib/services/channel_grid.dart`）。
 *
 * 换台菜单打开时直接定位到「当前正在看的台」，而列表是懒加载的：目标项还没建出来
 * 时只能按行高估算偏移，先粗定位到附近，下一帧再精确居中。列数必须与上游
 * `SliverGridDelegateWithMaxCrossAxisExtent` 一致：ceil(宽度 / (最大格宽 + 列间距))。
 */

export interface ChannelGridMetrics {
  maxCrossAxisExtent?: number;
  crossAxisSpacing?: number;
  cellExtent?: number;
  cellSpacing?: number;
}

export function channelGridColumns(
  gridWidth: number,
  opts: ChannelGridMetrics = {},
): number {
  const maxExtent = opts.maxCrossAxisExtent ?? 170;
  const crossSpacing = opts.crossAxisSpacing ?? 8;
  if (!Number.isFinite(gridWidth) || gridWidth <= 0) return 1;
  const unit = maxExtent + crossSpacing;
  if (unit <= 0) return 1;
  return Math.max(1, Math.min(64, Math.ceil(gridWidth / unit)));
}

export function channelGridRow(index: number, columns: number): number {
  if (index <= 0) return 0;
  return Math.floor(index / (columns <= 0 ? 1 : columns));
}

/** 把第 index 个频道滚到可视区中间时，列表应有的偏移（已夹到 [minOffset, maxOffset]）。 */
export function channelGridOffsetFor(
  index: number,
  columns: number,
  viewportExtent: number,
  maxOffset: number,
  opts: ChannelGridMetrics & { minOffset?: number } = {},
): number {
  const cellExtent = opts.cellExtent ?? 54;
  const cellSpacing = opts.cellSpacing ?? 8;
  const minOffset = opts.minOffset ?? 0;
  const row = channelGridRow(index, columns);
  const rowExtent = cellExtent + cellSpacing;
  const target = row * rowExtent - (viewportExtent - cellExtent) / 2;
  const upper = maxOffset < minOffset ? minOffset : maxOffset;
  return Math.max(minOffset, Math.min(upper, target));
}
