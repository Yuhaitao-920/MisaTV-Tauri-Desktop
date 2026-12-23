/**
 * 年度观看事件持久化桥接（对齐上游 `lib/services/viewing/viewing_event_store.dart`）。
 *
 * 按事件 id 去重追加，重启重放不增加时长；白名单序列化，绝不写播放地址 / 请求头 / 凭据。
 */

import { invoke } from '@tauri-apps/api/core';

export interface ViewingEventRecord {
  id: string;
  memberId: string;
  profileId?: string;
  workId: string;
  workTitle: string;
  episodeId: string;
  sessionId?: string;
  startedAtMs: number;
  endedAtMs: number;
  activeMs: number;
  utcOffsetMinutes: number;
  source?: string;
  incognito: boolean;
}

export interface ViewingEventStoreState {
  version: number;
  events: ViewingEventRecord[];
}

export function emptyViewingEventStore(): ViewingEventStoreState {
  return { version: 1, events: [] };
}

export function localUtcOffsetMinutes(): number {
  return -new Date().getTimezoneOffset();
}

/** 只构造白名单字段；调用方传入的 url/headers/token 一律不进入事件。 */
export function buildViewingEvent(args: {
  memberId: string;
  workId: string;
  workTitle?: string;
  episodeId?: string;
  sessionId?: string;
  profileId?: string;
  startedAtMs: number;
  endedAtMs: number;
  activeMs: number;
  incognito?: boolean;
  source?: string;
}): ViewingEventRecord | null {
  if (!args.memberId || !args.workId || args.activeMs <= 0 || args.startedAtMs <= 0 || args.endedAtMs < args.startedAtMs) {
    return null;
  }
  // 稳定 id：同一成员/作品/集/起始时间的事件重放不增加时长（对齐上游 append 去重）。
  const id = `viewing|${args.memberId}|${args.workId}|${args.episodeId || ''}|${args.startedAtMs}`;
  return {
    id,
    memberId: args.memberId,
    profileId: args.profileId || 'default',
    workId: args.workId,
    workTitle: args.workTitle || '',
    episodeId: args.episodeId || '',
    sessionId: args.sessionId || undefined,
    startedAtMs: args.startedAtMs,
    endedAtMs: Math.max(args.endedAtMs, args.startedAtMs),
    activeMs: args.activeMs,
    utcOffsetMinutes: localUtcOffsetMinutes(),
    source: args.source || 'player',
    incognito: Boolean(args.incognito),
  };
}

export async function appendViewingEvents(
  state: ViewingEventStoreState,
  events: ViewingEventRecord[],
  viewerId?: string,
): Promise<{ state: ViewingEventStoreState; changed: boolean; count: number }> {
  return invoke('viewing_events_append', {
    stateJson: JSON.stringify(state),
    eventsJson: JSON.stringify(events),
    viewerId,
  });
}

/**
 * 播放会话有效时长记录器：只在播放中累加，切集 / 退出时产出单条事件。
 * 无痕会话不累加也不落盘。
 */
export class ViewingSessionRecorder {
  readonly sessionId: string;
  readonly startedAtMs: number;
  private activeMs = 0;
  private lastTickMs: number;
  private finished = false;

  constructor(
    readonly args: {
      memberId: string;
      workId: string;
      workTitle?: string;
      episodeId?: string;
      profileId?: string;
      incognito?: boolean;
    },
    nowMs = Date.now(),
  ) {
    this.sessionId = `vs-${nowMs.toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
    this.startedAtMs = nowMs;
    this.lastTickMs = nowMs;
  }

  /** 在播放状态变化时调用，累计有效播放毫秒。 */
  tick(playing: boolean, nowMs = Date.now()): void {
    if (this.finished || this.args.incognito) {
      this.lastTickMs = nowMs;
      return;
    }
    const delta = Math.max(0, nowMs - this.lastTickMs);
    if (playing && delta > 0 && delta < 60_000) {
      this.activeMs += delta;
    }
    this.lastTickMs = nowMs;
  }

  finish(nowMs = Date.now()): ViewingEventRecord | null {
    this.tick(false, nowMs);
    if (this.finished) return null;
    this.finished = true;
    return buildViewingEvent({
      ...this.args,
      sessionId: this.sessionId,
      startedAtMs: this.startedAtMs,
      endedAtMs: Math.max(nowMs, this.startedAtMs + this.activeMs),
      activeMs: this.activeMs,
    });
  }
}
