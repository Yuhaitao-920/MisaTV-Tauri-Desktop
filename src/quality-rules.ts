/**
 * 多清晰度解析与选择（对齐上游 yagami-hue/MisaTV a2a82a2）：
 * - lib/services/play_result_parser.dart：TVBox 多清晰度 `url` 数组（[名称,地址,名称,地址] 或
 *   [{resolutionName,url,header},...]）归一化为首发 + alternatives（同次取链的其它清晰度）。
 * - lib/services/player/episode_qualities.dart：同一集的一组播放地址，
 *   按标签去重、按画质偏好选流、同清晰度备份线路优先。
 * 全部为纯规则，不依赖 DOM/Tauri，便于独立自检。
 */

import type { PlayResult } from './api';
import { UPSTREAM_REGEX_RESOLUTION } from './v340-upstream-contracts';

/** 标签里的清晰度名（防注入：过长/含 URL 字符的一律不算标签）。 */
export function variantName(value: unknown): string {
  const name = (value === null || value === undefined ? '' : String(value)).trim();
  if (name.length > 30 || /[/?=&:\x00-\x1f]/.test(name)) return '';
  return name;
}

/** 从清晰度标签解析标称高度（4320/2160/1080/720…）。 */
export function qualityHeight(label: string): number {
  const s = (label || '').toUpperCase();
  const m = new RegExp(UPSTREAM_REGEX_RESOLUTION).exec(s);
  if (m) return Number(m[1]);
  if (s.includes('8K')) return 4320;
  if (s.includes('4K') || s.includes('UHD')) return 2160;
  if (s.includes('2K')) return 1440;
  if (s.includes('蓝光') || s.includes('全高清') || s.includes('FHD')) return 1080;
  if (s.includes('高清') || s === 'HD') return 720;
  if (s.includes('标清') || s === 'SD') return 480;
  return 0;
}

/** 清晰度去重键：标签归一（去空白、大写）。 */
export function qualityKey(item: Pick<PlayResult, 'qualityLabel'>): string {
  return (item.qualityLabel ?? '').trim().toUpperCase().replace(/\s+/g, '');
}

/** 一段清洗后的地址是否「可播放」（对齐 api.ts isPlayableMediaUrl 的口径）。 */
function playableUrl(raw: string): boolean {
  const url = raw.trim();
  if (!url || /error\.mp4/i.test(url)) return false;
  if (/^[A-Za-z]:[\\/]/.test(url) || /^file:\/\//i.test(url)) return true;
  return /^[a-zA-Z][a-zA-Z0-9+.\-]*:\/\//.test(url);
}

/** 图片占位地址不是清晰度（对齐上游 looksLikeImageMediaUrl）。 */
function looksLikeImageMediaUrl(url: string): boolean {
  return /\.(jpe?g|png|gif|webp|bmp|avif|svg)(\?|$)/i.test(url.trim());
}

function makeResult(
  url: string,
  flag: string,
  headers: Record<string, string>,
  message: string,
  label: string,
): PlayResult {
  return {
    url,
    flag,
    headers,
    message,
    qualityLabel: label,
    parse: 0,
    externalLink: '',
    playable: playableUrl(url),
  };
}

/**
 * 从 TVBox 多清晰度 `url` 数组解析出 { first, alternatives }。
 * 兼容两种形态：
 *  1) [ '4K', 'http://a.m3u8', '1080P', 'http://b.m3u8' ]（名称与地址交替）
 *  2) [ { name:'4K', url:'http://a.m3u8', header:{...} }, ... ]
 * 请求头在外层 map 与单项 header 合并。无法识别的地址回到文件自身的
 * normalizeSpiderPlay 处理，故此处只返回可播直链。
 */
export function parseQualityChoices(
  rawUrl: unknown[],
  flag: string,
  outer: { header?: unknown; headers?: unknown; msg?: unknown; message?: unknown },
  parseInline: (raw: string, headers: Record<string, string>) => { url: string; headers: Record<string, string> },
): { first: PlayResult; alternatives: PlayResult[] } | null {
  const outerHeaders = inlineHeaderMap(outer.header ?? outer.headers);
  const message = outer.msg != null ? String(outer.msg) : outer.message != null ? String(outer.message) : '';
  const choices = new Map<string, PlayResult>();
  let pendingLabel = '';
  for (const item of rawUrl) {
    const isMap = !!item && typeof item === 'object' && !Array.isArray(item);
    const record = isMap ? (item as Record<string, unknown>) : null;
    const candidate = String((record ? record.url : item) ?? '').trim();
    if (!playableUrl(candidate)) {
      pendingLabel = typeof item === 'string' ? variantName(candidate) : '';
      continue;
    }
    const label = record
      ? variantName(record.resolutionName ?? record.name ?? record.quality ?? record.label ?? pendingLabel)
      : pendingLabel;
    pendingLabel = '';
    const inline = parseInline(candidate, { ...outerHeaders, ...(record ? inlineHeaderMap(record.header ?? record.headers) : {}) });
    if (!playableUrl(inline.url) || looksLikeImageMediaUrl(inline.url)) continue;
    const result = makeResult(inline.url, flag, inline.headers, message, label);
    if (!choices.has(result.url)) choices.set(result.url, result);
  }
  const list = Array.from(choices.values());
  if (!list.length) return null;
  return { first: { ...list[0], alternatives: list.slice(1) }, alternatives: list.slice(1) };
}

/** 把 header / headers 字段（对象或 JSON 字符串）归一为字符串映射。 */
export function inlineHeaderMap(raw: unknown): Record<string, string> {
  const out: Record<string, string> = {};
  if (!raw) return out;
  let map: Record<string, unknown> | null = null;
  if (typeof raw === 'string') {
    try {
      const decoded = JSON.parse(raw);
      if (decoded && typeof decoded === 'object' && !Array.isArray(decoded)) map = decoded;
    } catch {
      return out;
    }
  } else if (typeof raw === 'object' && !Array.isArray(raw)) {
    map = raw as Record<string, unknown>;
  }
  if (map) for (const [k, v] of Object.entries(map)) if (v != null && String(v)) out[k] = String(v);
  return out;
}

/** 同一集的一组播放流（对齐上游 EpisodeQualities）。 */
export class EpisodeQualities {
  readonly streams: PlayResult[];

  constructor(first: PlayResult) {
    this.streams = [
      first,
      ...(first.alternatives ?? []).filter((p) => p.playable && p.parse === 0),
    ];
  }

  /** 按标签去重的可选清晰度；当前地址优先保留。 */
  options(current: PlayResult): PlayResult[] {
    const labels = new Map<string, PlayResult>();
    for (const item of this.streams) {
      const label = qualityKey(item);
      if (!label) continue;
      if (item.url === current.url || !labels.has(label)) labels.set(label, item);
    }
    return Array.from(labels.values());
  }

  /** 按画质偏好选流：auto 用首发；否则取高度最接近目标的非零标签流。 */
  preferred(preference: string): PlayResult {
    if (preference === 'auto' || !preference) return this.streams[0];
    const desired = preference === 'uhd4k' ? 2160 : 1080;
    let best: PlayResult | null = null;
    let distance = 1 << 30;
    for (const stream of this.streams) {
      const height = qualityHeight(stream.qualityLabel ?? '');
      if (!height) continue;
      const gap = Math.abs(desired - height);
      if (gap < distance) {
        best = stream;
        distance = gap;
      }
    }
    return best ?? this.streams[0];
  }

  /** 同清晰度备份优先，其次其它清晰度，最多 2 条。 */
  backups(chosen: PlayResult): PlayResult[] {
    const seen = new Set<string>([chosen.url]);
    const others = this.streams.filter((e) => !seen.has(e.url) && seen.add(e.url));
    return [
      ...others.filter((e) => qualityKey(e) === qualityKey(chosen)),
      ...others.filter((e) => qualityKey(e) !== qualityKey(chosen)),
    ].slice(0, 2);
  }
}
