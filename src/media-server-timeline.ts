/**
 * 媒体服务器时间轴（对齐上游 `services/timeline_preview/media_server_timeline.dart`）。
 *
 * 解析 Emby / Jellyfin 条目里的章节、Trickplay 拼图索引与片头片尾区间；
 * 只有可靠的片头/片尾区间才允许自动跳过，乱序、重叠、过短、过长、越界一律降级。
 */
import { invoke } from '@tauri-apps/api/core';

export interface MediaServerChapter {
  name: string;
  startMs: number;
  endMs: number;
  imageTag: string;
}

export interface MediaServerTrickplay {
  tileWidth: number;
  tileHeight: number;
  columns: number;
  rows: number;
  intervalMs: number;
  tileCount: number;
}

export interface MediaServerSkipSegment {
  kind: 'intro' | 'outro';
  startMs: number;
  endMs: number;
  reliable: boolean;
  reason: string;
}

export interface MediaServerTimelineData {
  itemId: string;
  durationMs: number;
  chapters: MediaServerChapter[];
  trickplay: MediaServerTrickplay | null;
  intro: MediaServerSkipSegment | null;
  outro: MediaServerSkipSegment | null;
  issues: string[];
}

export async function fetchMediaServerTimeline(
  server: unknown,
  itemId: string,
): Promise<MediaServerTimelineData> {
  return invoke<MediaServerTimelineData>('media_server_timeline_fetch', { server, itemId });
}

export async function parseMediaServerTimeline(args: {
  itemId?: string;
  item?: unknown;
  trickplay?: unknown;
  intro?: unknown;
  segments?: unknown;
}): Promise<MediaServerTimelineData> {
  return invoke<MediaServerTimelineData>('media_server_timeline_parse', {
    argsJson: JSON.stringify(args),
  });
}

/** 可靠且当前位置落在区间内时才返回目标毫秒；不可靠区间只保留普通时间轴。 */
export function mediaServerAutoSkipTargetAt(
  data: MediaServerTimelineData | null | undefined,
  timeMs: number,
): number | null {
  if (!data) return null;
  for (const seg of [data.intro, data.outro]) {
    if (seg && seg.reliable && timeMs >= seg.startMs && timeMs < seg.endMs) {
      return seg.endMs;
    }
  }
  return null;
}

/** Trickplay 位置 → tile / sheet / sheet 内裁剪坐标。 */
export function mediaServerTrickplayTileAt(
  info: MediaServerTrickplay | null | undefined,
  timeMs: number,
): { index: number; sheet: number; x: number; y: number; width: number; height: number } | null {
  if (!info || timeMs < 0) return null;
  if (info.tileWidth <= 0 || info.tileHeight <= 0 || info.columns <= 0 || info.rows <= 0
    || info.intervalMs <= 0 || info.tileCount <= 0) return null;
  const index = Math.floor(timeMs / info.intervalMs);
  if (index >= info.tileCount) return null;
  const per = info.columns * info.rows;
  const sheet = Math.floor(index / per);
  const pos = index % per;
  return {
    index,
    sheet,
    x: (pos % info.columns) * info.tileWidth,
    y: Math.floor(pos / info.columns) * info.tileHeight,
    width: info.tileWidth,
    height: info.tileHeight,
  };
}
