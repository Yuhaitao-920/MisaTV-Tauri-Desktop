/**
 * 网盘直链持续低速时是否切换到壳内 `/chunk`（本机净化代理）取流。
 * 对齐上游 `lib/services/drive_slow_switch.dart`。
 *
 * 夸克 / UC / 百度直链即使能初始化，也可能长期只有 1~2 MB/s；大 mkv 会一直缓冲。
 * 壳内 `/chunk` 走另一条取流路径，同片实测能到 5~19 MB/s。这里只做判定，
 * 真正的换路在播放器完成。
 */

import { upstreamDurationMs } from './v340-upstream-contracts';

export const DRIVE_SLOW_SWITCH = {
  warmupMs: 8_000,
  sampleIntervalMs: upstreamDurationMs('sampleInterval') ?? 2_000,
  minSamples: 4,
  minStallSamples: 3,
  minLowSpeedSamples: 3,
  lowSpeedBytesPerSecond: 2.5 * 1024 * 1024,
} as const;

export interface DriveSlowSwitchState {
  startedAtMs: number;
  lastSampleAtMs: number;
  samples: number;
  stallSamples: number;
  lowSpeedSamples: number;
  isDriveCdn: boolean;
  isJarSpider: boolean;
  alreadyRetried: boolean;
  switched: boolean;
}

export interface DriveSlowSample {
  atMs: number;
  stalled: boolean;
  bytesPerSec: number;
}

export function createDriveSlowSwitch(
  opts: { isDriveCdn: boolean; isJarSpider: boolean; alreadyRetried?: boolean },
  nowMs = Date.now(),
): DriveSlowSwitchState {
  return {
    startedAtMs: nowMs,
    lastSampleAtMs: nowMs,
    samples: 0,
    stallSamples: 0,
    lowSpeedSamples: 0,
    isDriveCdn: opts.isDriveCdn,
    isJarSpider: opts.isJarSpider,
    alreadyRetried: opts.alreadyRetried ?? false,
    switched: false,
  };
}

/** 起播/尾部索引/首次 seek 的宽限期不采样；之后按 2s 间隔采样。 */
export function recordDriveSample(state: DriveSlowSwitchState, sample: DriveSlowSample): void {
  if (!state.isDriveCdn || !state.isJarSpider || state.alreadyRetried || state.switched) return;
  if (sample.atMs - state.startedAtMs < DRIVE_SLOW_SWITCH.warmupMs) return;
  if (sample.atMs - state.lastSampleAtMs < DRIVE_SLOW_SWITCH.sampleIntervalMs) return;
  state.lastSampleAtMs = sample.atMs;
  state.samples += 1;
  if (sample.stalled) state.stallSamples += 1;
  if (sample.bytesPerSec < DRIVE_SLOW_SWITCH.lowSpeedBytesPerSecond) state.lowSpeedSamples += 1;
}

export function shouldSwitchToChunk(state: DriveSlowSwitchState): boolean {
  if (!state.isDriveCdn || !state.isJarSpider || state.alreadyRetried || state.switched) return false;
  return state.samples >= DRIVE_SLOW_SWITCH.minSamples
    && state.stallSamples >= DRIVE_SLOW_SWITCH.minStallSamples
    && state.lowSpeedSamples >= DRIVE_SLOW_SWITCH.minLowSpeedSamples;
}

/** 网盘 CDN 域名识别（只用于判定，不决定是否带凭据）。 */
export function isDriveCdnUrl(url: string): boolean {
  const lower = url.toLowerCase();
  return /(^|\.)(quark\.cn|uc\.cn|baidu\.com|pan\.baidu\.com|115\.com|bilibili\.com|xunlei\.com|alipan\.com)/.test(lower)
    || /(^|\.)(drive|pan)\./.test(lower);
}
