/**
 * WebDAV 目录浏览与播放规则（对齐上游 `models/dav.dart`）。
 * 纯逻辑，无副作用，便于自检。
 */

export const DAV_RELAY_BASE = 'http://127.0.0.1:9978';

/** 把 WebDAV 直链包成「经本机 /play 中继并注入 Authorization」的形式。 */
export function wrapDavPlayUrl(baseUrl: string, url: string, serverId: string): string {
  const base = baseUrl.trim().replace(/\/+$/, '');
  const id = serverId.trim();
  if (!base || !id) return url;
  const q = new URLSearchParams();
  q.set('url', url);
  q.set('dav', id);
  return `${base}/?${q.toString()}`;
}

/** mp4/m4v/webm/ts/m3u8/flv 内联；mkv/avi/rmvb/mov 交外部播放器。 */
export function isDavInlinePlayable(name: string): boolean {
  return /\.(mp4|m4v|webm|ts|m3u8|flv)$/i.test(name.trim());
}

/** 该文件名是否像视频（列表图标 / 排序提示用）。 */
export function davLooksVideo(name: string): boolean {
  return /\.(mp4|m4v|mkv|avi|mov|webm|ts|m2ts|flv|rmvb|wmv|mpg|mpeg|m3u8)$/i.test(name.trim());
}

/** 上级目录（`/a/b` → `/a`；`/a` 与 `/` → `/`）。 */
export function davParentPath(path: string): string {
  const s = (path.trim() || '/').replace(/\/+$/, '');
  if (!s) return '/';
  const i = s.lastIndexOf('/');
  return i <= 0 ? '/' : s.slice(0, i);
}

/** 文件大小上屏（`1.2 GB` / `340 MB`）。 */
export function davSizeLabel(size: number): string {
  if (size <= 0) return '';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let value = size;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  const text = value >= 100 || unit === 0 ? String(Math.round(value)) : value.toFixed(1);
  return `${text} ${units[unit]}`;
}

/** 从 PROPFIND href 计算相对基址路径（后端已剥基址，这里做前端兜底）。 */
export function davRelativePath(path: string, basePath = ''): string {
  const norm = path.trim().replace(/\/+$/, '') || '/';
  if (!basePath) return norm;
  const bp = basePath.replace(/\/+$/, '');
  if (norm === bp) return '/';
  if (norm.startsWith(`${bp}/`)) return norm.slice(bp.length);
  return norm;
}
