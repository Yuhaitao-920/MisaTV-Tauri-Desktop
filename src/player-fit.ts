/**
 * 播放器画面比例 6 档枚举（对齐上游 `lib/models/player_fit.dart`）。
 * 替代原先把「填充/拉伸/裁剪」都映射成 `auto` 的粗粒度实现。
 */
export type PlayerFitId = 'contain' | 'fill' | 'cover' | 'ratio169' | 'ratio43' | 'original';

export interface PlayerFitOption {
  id: PlayerFitId;
  label: string;
}

export const PLAYER_FIT_OPTIONS: readonly PlayerFitOption[] = [
  { id: 'contain', label: '适应（保持比例）' },
  { id: 'fill', label: '拉伸填满' },
  { id: 'cover', label: '裁剪填满' },
  { id: 'ratio169', label: '强制 16:9' },
  { id: 'ratio43', label: '强制 4:3' },
  { id: 'original', label: '原始尺寸' },
];

export function normalizePlayerFit(raw?: string | null): PlayerFitId {
  const v = (raw ?? '').trim().toLowerCase();
  if (v === 'fill' || v === '拉伸' || v === '填充') return 'fill';
  if (v === 'cover' || v === '裁剪') return 'cover';
  if (v === 'ratio169' || v === '16:9') return 'ratio169';
  if (v === 'ratio43' || v === '4:3') return 'ratio43';
  if (v === 'original' || v === '原始尺寸') return 'original';
  return 'contain';
}

export function playerFitLabel(raw?: string | null): string {
  return PLAYER_FIT_OPTIONS.find((o) => o.id === normalizePlayerFit(raw))?.label ?? '适应（保持比例）';
}

/** 生成可逐条下发给 mpv 的属性；窗口未知时跳过 crop 避免裁为 0。 */
export function playerFitMpvProps(
  raw: string | null | undefined,
  windowWidth = 0,
  windowHeight = 0,
): Record<string, string | number | boolean> {
  const fit = normalizePlayerFit(raw);
  const base: Record<string, string | number | boolean> = {
    'video-aspect-override': 'no',
    'keepaspect-window': true,
    'video-unscaled': false,
    'video-zoom': 0,
  };
  switch (fit) {
    case 'fill':
      return { ...base, 'keepaspect-window': false, 'video-crop': '0x0+0+0' };
    case 'cover':
      if (windowWidth > 0 && windowHeight > 0) {
        const ox = (Math.floor(windowWidth / 2) & ~1);
        const oy = (Math.floor(windowHeight / 2) & ~1);
        return { ...base, 'video-crop': `${ox}x${oy}+0+0` };
      }
      return { ...base, 'video-crop': '0x0+0+0' };
    case 'ratio169':
      return { ...base, 'video-aspect-override': '16:9', 'video-crop': '0x0+0+0' };
    case 'ratio43':
      return { ...base, 'video-aspect-override': '4:3', 'video-crop': '0x0+0+0' };
    case 'original':
      return { ...base, 'video-unscaled': true, 'video-crop': '0x0+0+0' };
    default:
      return { ...base, 'video-crop': '0x0+0+0' };
  }
}
