/**
 * 时间轴预览预算与裁剪边界守卫
 * （对齐上游 `services/timeline_preview/timeline_preview_contract.dart` +
 * `timeline_preview_internals.dart`）。
 *
 * 任何越界图像、非法裁剪矩形或超时/过期的异步结果都返回 null 丢弃，
 * 保证解码资源与缓存有确定上限。
 */

import { upstreamDurationMs } from './v340-upstream-contracts';

export const TIMELINE_BUDGET = {
  debounceMs: upstreamDurationMs('debounce') ?? 80,
  maxConcurrentLoads: 2,
  loadTimeoutMs: upstreamDurationMs('loadTimeout') ?? 5000,
  providerTimeoutMs: upstreamDurationMs('providerTimeout') ?? 1500,
  maxCacheEntries: 24,
  maxCacheBytes: 3 * 1024 * 1024,
  maxDecodeWidth: 320,
  maxDecodeHeight: 180,
  lowMemoryMaxCacheEntries: 6,
  lowMemoryMaxCacheBytes: 512 * 1024,
  lowMemoryMaxDecodeWidth: 160,
  lowMemoryMaxDecodeHeight: 90,
  maxIndexBytes: 512 * 1024,
  maxIndexCues: 2000,
  maxImageBytes: 4 * 1024 * 1024,
  maxImageDimension: 4096,
  maxImagePixels: 12 * 1024 * 1024,
  maxCropOutputDimension: 640,
  maxTileCount: 4096,
  maxTilesPerAxis: 64,
  maxMarks: 512,
} as const;

export interface TimelineCrop {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** 读取编码图像尺寸前的预算校验（与 probeTimelineImageSize 对齐）。 */
export function probeTimelineImageSize(
  encodedBytes: number,
  width: number,
  height: number,
): { width: number; height: number } | null {
  const b = TIMELINE_BUDGET;
  if (encodedBytes <= 0 || encodedBytes > b.maxImageBytes) return null;
  if (!Number.isInteger(width) || !Number.isInteger(height)) return null;
  if (width <= 0 || height <= 0) return null;
  if (width > b.maxImageDimension || height > b.maxImageDimension) return null;
  if (width * height > b.maxImagePixels) return null;
  return { width, height };
}

/** 校验并计算裁剪/缩放后的输出尺寸（与 decodeAndEncodeTimelineImage 对齐）。 */
export function validateTimelineCrop(
  encodedBytes: number,
  naturalWidth: number,
  naturalHeight: number,
  maxWidth: number,
  maxHeight: number,
  crop?: TimelineCrop | null,
): { sx: number; sy: number; sw: number; sh: number; outW: number; outH: number } | null {
  const b = TIMELINE_BUDGET;
  if (!Number.isInteger(maxWidth) || !Number.isInteger(maxHeight)) return null;
  if (maxWidth <= 0 || maxHeight <= 0
    || maxWidth > b.maxCropOutputDimension || maxHeight > b.maxCropOutputDimension) return null;
  if (encodedBytes <= 0 || encodedBytes > b.maxImageBytes) return null;
  if (!probeTimelineImageSize(encodedBytes, naturalWidth, naturalHeight)) return null;

  const sx = crop?.x ?? 0;
  const sy = crop?.y ?? 0;
  const sw = crop?.width ?? naturalWidth;
  const sh = crop?.height ?? naturalHeight;
  if (![sx, sy, sw, sh].every(Number.isInteger)) return null;
  if (sx < 0 || sy < 0 || sw <= 0 || sh <= 0) return null;
  if (sx + sw > naturalWidth || sy + sh > naturalHeight) return null;

  let outW = sw;
  let outH = sh;
  if (outW > maxWidth || outH > maxHeight) {
    const scale = Math.min(1, Math.min(maxWidth / sw, maxHeight / sh));
    outW = Math.max(1, Math.min(maxWidth, Math.floor(sw * scale)));
    outH = Math.max(1, Math.min(maxHeight, Math.floor(sh * scale)));
    if (outW > sw) outW = sw;
    if (outH > sh) outH = sh;
  }
  return { sx, sy, sw, sh, outW, outH };
}

/** 带 generation 与 deadline 的异步加载守卫：过期或取消的结果一律返回 null。 */
export async function runBoundedProvider<T>(
  generation: number,
  currentGeneration: () => number,
  timeoutMs: number,
  body: () => Promise<T | null>,
): Promise<T | null> {
  if (generation !== currentGeneration()) return null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const timeout = new Promise<null>((resolve) => {
    timer = setTimeout(() => resolve(null), timeoutMs);
  });
  try {
    return await Promise.race([body(), timeout]);
  } catch {
    return null;
  } finally {
    if (timer) clearTimeout(timer);
  }
}
