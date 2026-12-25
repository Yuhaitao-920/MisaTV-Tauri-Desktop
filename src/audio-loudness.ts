/**
 * 音量标准化与真峰值保护（对齐上游 `services/player/audio_loudness_processor.dart`）。
 *
 * 上游 Windows fvp/libmdk 用 `audio.avfilter` 挂 FFmpeg loudnorm：
 * 目标 -16 LUFS、真峰值 -1.5 dBTP、LRA 11；实测该构建不含 alimiter，
 * 故只用 loudnorm 自带的真峰值限幅，不叠加 alimiter（否则会没有音频帧）。
 * 桌面内置 mpv 走 `--af` / IPC `af` 属性，使用同一组 loudnorm 参数。
 */

import { upstreamConst } from './v340-upstream-contracts';

/** 直接消费上游 `services/player/audio_loudness_processor.dart::filterGraph` 常量。 */
export const LOUDNESS_FILTER_GRAPH = upstreamConst('filterGraph') || '[ai0]loudnorm=I=-16:TP=-1.5:LRA=11[ao]';
export const LOUDNESS_TARGET_LABEL = '-16 LUFS · -1.5 dBTP';
export const LOUDNESS_PARAMS = 'loudnorm=I=-16:TP=-1.5:LRA=11';

/** mpv `af` 属性的滤镜串；关闭时写空串恢复原始输出。 */
export function loudnessFilterForMpv(enabled: boolean): string {
  return enabled ? LOUDNESS_PARAMS : '';
}

/** 与上游一致：返回 true 只表示属性下发成功，不代表已听到处理后的声音。 */
export function loudnessApplyResult(ok: boolean): { applied: boolean; message: string } {
  return ok
    ? { applied: true, message: `已启用音量标准化（${LOUDNESS_TARGET_LABEL}）` }
    : { applied: false, message: '滤镜未生效，保持原始输出' };
}

/** 播放中切换开关时，避免把用户自定义滤镜清空：仅在自管滤镜串上增删。 */
export function toggleLoudnessInFilter(current: string, enabled: boolean): string {
  const others = current
    .split(',')
    .map((x) => x.trim())
    .filter((x) => x && !x.startsWith('loudnorm='));
  if (!enabled) return others.join(',');
  return [LOUDNESS_PARAMS, ...others].join(',');
}
