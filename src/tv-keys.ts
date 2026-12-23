/**
 * 遥控器 / 键盘按键意图映射（对齐上游 `ui/immersive/tv_keys.dart`）。
 *
 * 遥控器、客厅键盘、桌面键盘的物理按键各不相同，但意图只有这几种；
 * 各页面只认意图，不直接比较物理键，集中在一处既便于单测也便于扩展。
 */

export type TvIntent =
  | 'up' | 'down' | 'left' | 'right'
  | 'ok' | 'back' | 'menu'
  | 'playPause' | 'stop' | 'next' | 'previous' | 'fastForward' | 'rewind'
  | 'volumeUp' | 'volumeDown' | 'mute'
  | 'digit' | 'none';

const DIGIT_KEYS: Record<string, number> = {
  Digit0: 0, Digit1: 1, Digit2: 2, Digit3: 3, Digit4: 4,
  Digit5: 5, Digit6: 6, Digit7: 7, Digit8: 8, Digit9: 9,
  Numpad0: 0, Numpad1: 1, Numpad2: 2, Numpad3: 3, Numpad4: 4,
  Numpad5: 5, Numpad6: 6, Numpad7: 7, Numpad8: 8, Numpad9: 9,
};

/** 数字键 → 0-9；不是数字键时返回 null。 */
export function tvDigitOf(code: string): number | null {
  return Object.prototype.hasOwnProperty.call(DIGIT_KEYS, code) ? DIGIT_KEYS[code] : null;
}

/**
 * 把物理按键翻译成遥控器意图。
 * `tvSemantics` 为真时按标准 TV 语义解释：空格不再算确定键（播放器里空格恒为播放/暂停）。
 */
export function tvIntentOf(code: string, tvSemantics: boolean): TvIntent {
  switch (code) {
    case 'ArrowUp': return 'up';
    case 'ArrowDown': return 'down';
    case 'ArrowLeft': return 'left';
    case 'ArrowRight': return 'right';
    case 'Enter':
    case 'NumpadEnter':
    case 'Select':
    case 'GameButtonA': return 'ok';
    case ' ':
    case 'Space': return tvSemantics ? 'none' : 'ok';
    case 'Escape':
    case 'BrowserBack':
    case 'GoBack':
    case 'GameButtonB': return 'back';
    case 'ContextMenu':
    case 'KeyC': return 'menu';
    case 'MediaPlayPause':
    case 'MediaPlay':
    case 'MediaPause': return 'playPause';
    case 'MediaStop': return 'stop';
    case 'MediaTrackNext': return 'next';
    case 'MediaTrackPrevious': return 'previous';
    case 'MediaFastForward': return 'fastForward';
    case 'MediaRewind': return 'rewind';
    case 'AudioVolumeUp': return 'volumeUp';
    case 'AudioVolumeDown': return 'volumeDown';
    case 'AudioVolumeMute': return 'mute';
    default: return tvDigitOf(code) !== null ? 'digit' : 'none';
  }
}

const MEDIA_INTENTS = new Set<TvIntent>([
  'playPause', 'stop', 'next', 'previous', 'fastForward', 'rewind',
]);

const VOLUME_INTENTS = new Set<TvIntent>(['volumeUp', 'volumeDown', 'mute']);

export function isMediaKey(code: string): boolean {
  return MEDIA_INTENTS.has(tvIntentOf(code, true));
}

export function isVolumeKey(code: string): boolean {
  return VOLUME_INTENTS.has(tvIntentOf(code, true));
}

/** 直播页数字键换台：返回两位频道序号（0-9 或 10-99 由调用方累积）。 */
export function tvDigitSequence(code: string, buffer: string): string | null {
  const d = tvDigitOf(code);
  if (d === null) return null;
  return (buffer + String(d)).slice(-2);
}
