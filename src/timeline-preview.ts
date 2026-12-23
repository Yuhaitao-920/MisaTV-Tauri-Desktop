/**
 * 时间轴缩略图预览纯规则（对齐上游 `services/timeline_preview/*`）：
 * - `local_vtt_index.dart`：同目录 WebVTT 图像索引、单段相对路径安全校验、`#xywh` 裁剪；
 * - `trickplay_timeline.dart`：服务端 sprite sheet 的确定性 tile 映射与像素矩形；
 * - `timeline_preview_contract.dart`：按稳定图像单元 identity 合并与缓存。
 *
 * 纯规则，不依赖 DOM/Tauri，便于独立自检。
 */

export interface VttImageCue {
  index: number;
  start: number;
  end: number;
  imagePath: string;
  x?: number;
  y?: number;
  width?: number;
  height?: number;
  readonly identity: string;
  covers(targetMs: number): boolean;
}

export interface VttIndex {
  readonly cues: readonly VttImageCue[];
}

export interface TrickplayMetadata {
  tileWidth: number;
  tileHeight: number;
  columns: number;
  rows: number;
  /** 单个 tile 覆盖的毫秒数。 */
  intervalMs: number;
  tileCount: number;
  imageWidth: number;
  imageHeight: number;
}

export interface TrickplayTile {
  index: number;
  sheet: number;
  column: number;
  row: number;
  start: number;
  end: number;
  readonly identity: string;
}

export interface PixelRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** `movie.mp4` -> `movie.vtt`；无可用文件名时返回空串。 */
export function vttFileNameForVideo(videoPath: string): string {
  const sep = Math.max(videoPath.lastIndexOf('/'), videoPath.lastIndexOf('\\'));
  const fileName = videoPath.slice(sep + 1);
  if (!fileName) return '';
  const dot = fileName.lastIndexOf('.');
  const stem = dot > 0 ? fileName.slice(0, dot) : fileName;
  if (!stem || stem === '.' || stem === '..') return '';
  return `${stem}.vtt`;
}

/**
 * 仅接受同目录单段图片文件名（jpg/jpeg/png/webp，大小写不敏感）。
 * 拒绝绝对路径、URL scheme、盘符、`..`、嵌套路径、NUL 与非图片扩展名。
 */
export function sanitizeVttImagePath(raw: string): string | null {
  const trimmed = raw.trim().split('#xywh=')[0].trim();
  if (!trimmed || trimmed.includes('\0')) return null;
  if (trimmed.startsWith('/') || trimmed.startsWith('\\')) return null;
  const firstSep = trimmed.search(/[\\/]/);
  const colon = trimmed.indexOf(':');
  if (colon >= 0 && (firstSep < 0 || colon < firstSep)) return null;
  const segments = trimmed.replace(/\\/g, '/').split('/');
  const kept = segments.filter((s) => s !== '' && s !== '.');
  if (segments.includes('..') || kept.length !== 1) return null;
  const name = kept[0];
  if (!name || name === '.' || name === '..') return null;
  const dot = name.lastIndexOf('.');
  if (dot <= 0) return null;
  const ext = name.slice(dot + 1).toLowerCase();
  if (ext !== 'jpg' && ext !== 'jpeg' && ext !== 'png' && ext !== 'webp') return null;
  return name;
}

/** 解析 `HH:MM:SS.mmm` / `MM:SS.mmm` / `HH:MM:SS,mmm` 时间戳为毫秒。 */
export function parseVttClock(raw: string): number | null {
  const m = raw.trim().match(/^(?:(\d{1,3}):)?(\d{1,2}):(\d{1,2})[.,](\d{1,3})$/);
  if (!m) return null;
  const hours = m[1] ? Number(m[1]) : 0;
  const minutes = Number(m[2]);
  const seconds = Number(m[3]);
  if (minutes >= 60 || seconds >= 60) return null;
  const ms = Number(m[4].padEnd(3, '0'));
  return ((hours * 60 + minutes) * 60 + seconds) * 1000 + ms;
}

/** 解析 WebVTT 图像索引；无有效图片 cue 时返回 null。普通字幕 cue 被忽略。 */
export function parseVttIndex(text: string): VttIndex | null {
  const lines = text.replace(/\r\n/g, '\n').replace(/\r/g, '\n').split('\n');
  const cues: VttImageCue[] = [];
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim();
    const arrow = line.indexOf('-->');
    if (arrow < 0) continue;
    const start = parseVttClock(line.slice(0, arrow));
    const endPart = line.slice(arrow + 3).trim().split(/\s+/)[0] ?? '';
    const end = parseVttClock(endPart);
    if (start === null || end === null || end <= start) continue;
    // 取下一个非空行作为 payload；仅识别图片路径 cue。
    let payload = '';
    for (let j = i + 1; j < Math.min(lines.length, i + 4); j++) {
      const p = lines[j].trim();
      if (!p) {
        if (payload) break;
        continue;
      }
      payload = p;
      break;
    }
    if (!payload) continue;
    const hash = payload.indexOf('#xywh=');
    const rawPath = hash >= 0 ? payload.slice(0, hash) : payload;
    const imagePath = sanitizeVttImagePath(rawPath);
    if (!imagePath) continue;
    let x: number | undefined;
    let y: number | undefined;
    let width: number | undefined;
    let height: number | undefined;
    if (hash >= 0) {
      const parts = payload.slice(hash + 6).split(',').map((n) => Number(n.trim()));
      if (parts.length === 4 && parts.every((n) => Number.isInteger(n) && n >= 0) && parts[2] > 0 && parts[3] > 0) {
        [x, y, width, height] = parts;
      }
    }
    const index = cues.length;
    cues.push({
      index,
      start,
      end,
      imagePath,
      x,
      y,
      width,
      height,
      identity: `vtt:${index}:${start}-${end}`,
      covers(targetMs: number): boolean {
        return targetMs >= start && targetMs < end;
      },
    });
  }
  return cues.length ? { cues } : null;
}

export function findVttCue(cues: readonly VttImageCue[], targetMs: number): VttImageCue | null {
  let lo = 0;
  let hi = cues.length - 1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    const cue = cues[mid];
    if (targetMs < cue.start) hi = mid - 1;
    else if (targetMs >= cue.end) lo = mid + 1;
    else return cue;
  }
  return null;
}

export function validateTrickplayMetadata(m: TrickplayMetadata): boolean {
  return (
    Number.isInteger(m.tileWidth) && m.tileWidth > 0 &&
    Number.isInteger(m.tileHeight) && m.tileHeight > 0 &&
    Number.isInteger(m.columns) && m.columns > 0 &&
    Number.isInteger(m.rows) && m.rows > 0 &&
    Number.isFinite(m.intervalMs) && m.intervalMs > 0 &&
    Number.isInteger(m.tileCount) && m.tileCount > 0 &&
    Number.isInteger(m.imageWidth) && m.imageWidth >= m.tileWidth * m.columns &&
    Number.isInteger(m.imageHeight) && m.imageHeight >= m.tileHeight * m.rows
  );
}

/** 确定性 tile 映射：按时间顺序铺满每张 sheet，允许末尾半张 sheet。 */
export function buildTrickplayTiles(m: TrickplayMetadata): TrickplayTile[] {
  if (!validateTrickplayMetadata(m)) return [];
  const perSheet = m.columns * m.rows;
  const tiles: TrickplayTile[] = [];
  for (let index = 0; index < m.tileCount; index++) {
    const slot = index % perSheet;
    tiles.push({
      index,
      sheet: Math.floor(index / perSheet),
      column: slot % m.columns,
      row: Math.floor(slot / m.columns),
      start: index * m.intervalMs,
      end: (index + 1) * m.intervalMs,
      identity: `trickplay:${index}`,
    });
  }
  return tiles;
}

export function findTrickplayTile(tiles: readonly TrickplayTile[], targetMs: number): TrickplayTile | null {
  if (!tiles.length || targetMs < 0) return null;
  const interval = tiles[0].end - tiles[0].start;
  if (interval <= 0) return null;
  const index = Math.floor(targetMs / interval);
  if (index < 0 || index >= tiles.length) return null;
  return tiles[index];
}

export function tilePixelRect(tile: TrickplayTile, m: TrickplayMetadata): PixelRect {
  return {
    x: tile.column * m.tileWidth,
    y: tile.row * m.tileHeight,
    width: m.tileWidth,
    height: m.tileHeight,
  };
}

/** 按稳定 identity 缓存图像单元，避免 hover 抖动时重复请求。 */
export class PreviewImageCache {
  private map = new Map<string, string>();
  constructor(private readonly limit = 64) {}

  get(identity: string): string | undefined {
    const value = this.map.get(identity);
    if (value === undefined) return undefined;
    this.map.delete(identity);
    this.map.set(identity, value);
    return value;
  }

  put(identity: string, dataUrl: string): void {
    if (this.map.has(identity)) this.map.delete(identity);
    this.map.set(identity, dataUrl);
    while (this.map.size > this.limit) {
      const oldest = this.map.keys().next().value;
      if (oldest === undefined) break;
      this.map.delete(oldest);
    }
  }

  get size(): number { return this.map.size; }
  clear(): void { this.map.clear(); }
}
