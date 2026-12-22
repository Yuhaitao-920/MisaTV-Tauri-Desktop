/**
 * 随片字幕规则与后端调用（对齐上游 `lib/models/subtitle_sidecar.dart`
 * 与 `lib/services/subtitle/sidecar.dart`）。
 *
 * 只作用于本次取链：蜘蛛 subs 字段、小雅 / AList 同目录、WebDAV 同目录、
 * Emby / Jellyfin 外挂字幕流与本地文件夹同目录字幕；地址与鉴权头不写入历史。
 */
import { invoke } from '@tauri-apps/api/core';

export interface SubtitleSidecar {
  name: string;
  url: string;
  headers?: Record<string, string>;
}

export interface SidecarLoadResult {
  path: string;
  name: string;
  format: string;
  choices: Array<{ name: string; format: string; byteLength: number }>;
  health: { count: number; spanSec: number; avgGapSec: number };
}

const EXT_RE = /\.(srt|ass|ssa|vtt)$/i;
const SUFFIX_RE = /^[. _\-\[(【]+(?:zh|zho|chs|cht|chi|hans|hant|cn|t[wc]|en|eng|ja|jpn|ko|kor|fra?|de|es|ru|简|繁|簡|中|英|日|双语|雙語|forced|default|sdh|cc|字幕)(?:[^\d/]*)$/i;
const SIMPLIFIED_RE = /简|簡|chs|hans|zh[-_.]?cn/i;
const TRADITIONAL_RE = /繁|中文|中英|cht|hant|zh|chi/i;

export function sidecarExtension(name: string): string {
  return EXT_RE.exec(name.trim())?.[1]?.toLowerCase() ?? '';
}

/** 同目录精确匹配片名、语言后缀与格式；拒绝 E010 / 电影 2 / 下一集的字幕。 */
export function sidecarMatches(video: string, name: string): boolean {
  const ext = sidecarExtension(name);
  if (!ext) return false;
  const videoName = video.split('?')[0].split(/[\\/]/).pop() ?? '';
  const stem = videoName.replace(/\.[^.]+$/, '').toLowerCase();
  const sub = name.trim().toLowerCase();
  const subStem = sub.slice(0, sub.length - ext.length - 1);
  if (!stem || !subStem.startsWith(stem)) return false;
  const suffix = subStem.slice(stem.length);
  return suffix === '' || SUFFIX_RE.test(suffix);
}

/** 简体优先，其次繁体 / 中文 / 中英，最后其他语言。 */
export function sidecarRank(name: string): number {
  if (SIMPLIFIED_RE.test(name)) return 0;
  if (TRADITIONAL_RE.test(name)) return 1;
  return 2;
}

export function sortSidecars<T extends { name: string }>(list: T[]): T[] {
  return [...list].sort((a, b) => sidecarRank(a.name) - sidecarRank(b.name) || a.name.localeCompare(b.name));
}

function validHttpUrl(raw: string): URL | null {
  try {
    const u = new URL(raw.trim());
    if ((u.protocol !== 'http:' && u.protocol !== 'https:') || !u.hostname || u.username) return null;
    return u;
  } catch {
    return null;
  }
}

/** 蜘蛛 subs / subt / subtitles / subtitle 字段归一化（对齐 `SubtitleSidecar.fromSpider`）。 */
export function parseSidecars(map: unknown): SubtitleSidecar[] {
  if (!map || typeof map !== 'object' || Array.isArray(map)) return [];
  const obj = map as Record<string, unknown>;
  const raw = obj.subs ?? obj.subt ?? obj.subtitles ?? obj.subtitle;
  if (raw === null || raw === undefined) return [];
  const items: unknown[] = (Array.isArray(raw) ? raw : [raw]).slice(0, 48);
  const out: SubtitleSidecar[] = [];
  const seen = new Set<string>();
  for (const item of items) {
    const isObj = !!item && typeof item === 'object' && !Array.isArray(item);
    const rec = isObj ? (item as Record<string, unknown>) : null;
    const address = typeof item === 'string'
      ? item
      : (typeof rec?.url === 'string' ? rec.url : '');
    const u = validHttpUrl(address);
    if (!u) continue;
    const file = u.pathname.split('/').pop() ?? '';
    const label = (typeof rec?.name === 'string' ? rec.name
      : typeof rec?.lang === 'string' ? rec.lang : '').trim();
    const fmt = typeof rec?.format === 'string' ? rec.format : '';
    const ext = sidecarExtension(file) || sidecarExtension(`.${fmt}`) || 'srt';
    let name = label && !label.includes('://') ? label : file;
    if (!name) name = '字幕';
    if (!EXT_RE.test(name)) name = `${name}.${ext}`;
    const key = u.toString();
    if (!seen.has(key)) {
      seen.add(key);
      out.push({ name, url: key });
    }
  }
  return out;
}

export async function loadSidecar(track: SubtitleSidecar): Promise<SidecarLoadResult> {
  return invoke<SidecarLoadResult>('subtitle_sidecar_load', { track });
}

export async function sidecarsForLocal(path: string): Promise<SubtitleSidecar[]> {
  return invoke<SubtitleSidecar[]>('subtitle_sidecars_for_local', { path });
}

export async function sidecarsForAlist(url: string): Promise<SubtitleSidecar[]> {
  return invoke<SubtitleSidecar[]>('subtitle_sidecars_for_alist', { url });
}

export async function sidecarsForWebdav(serverUrl: string, videoPath: string): Promise<SubtitleSidecar[]> {
  return invoke<SubtitleSidecar[]>('subtitle_sidecars_for_webdav', { serverUrl, videoPath });
}
