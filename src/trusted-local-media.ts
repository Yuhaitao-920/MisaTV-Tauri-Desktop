/**
 * 本地媒体路径与可信时间轴预览，对齐上游：
 * - `lib/services/player/local_media_open_path.dart`
 * - `lib/services/player/trusted_local_media.dart`
 *
 * fvp / libmpv 的 Windows 实现只在 DataSourceType.file 时按本地路径解码；
 * 直接以 networkUrl 打开 `file:///...%E4%B8%AD...` 会把编码串交给内核，
 * 中文路径报 `invalid or unsupported media`。这里统一还原真实文件路径。
 */

export const LOCAL_PREVIEW_VIDEO_EXTENSIONS = new Set([
  'mp4', 'mkv', 'webm', 'mov', 'm4v', 'avi', 'ts', 'm2ts', 'flv', 'wmv', 'mpg', 'mpeg', 'ogv',
]);

const WINDOWS_DRIVE = /^[A-Za-z]:[\\/]/;

function decodePathComponent(segment: string): string {
  try {
    return decodeURIComponent(segment.replace(/\+/g, ' '));
  } catch {
    return segment;
  }
}

/** 还原 file URI / Windows 盘符路径为真实本地文件路径；网络地址返回 null。 */
export function localMediaFilePath(raw: string): string | null {
  const text = raw.trim();
  if (!text) return null;
  if (text.toLowerCase().startsWith('file://')) {
    let rest = text.slice('file://'.length);
    // 手工拼接的 file:///C:/... 去掉盘符前多余的斜杠。
    if (/^\/[A-Za-z]:/.test(rest)) rest = rest.slice(1);
    // file://localhost/C:/... 去掉 localhost 权威段。
    if (/^localhost\//i.test(rest)) {
      rest = rest.slice('localhost'.length);
      if (/^\/[A-Za-z]:/.test(rest)) rest = rest.slice(1);
    }
    let decoded: string;
    try {
      decoded = decodeURIComponent(rest);
    } catch {
      decoded = decodePathComponent(rest);
    }
    return decoded.replace(/\//g, '\\');
  }
  if (WINDOWS_DRIVE.test(text)) return text;
  if (!text.includes('://') && (text.startsWith('/') || text.startsWith('\\\\'))) return text;
  return null;
}

/** 把真实本地路径转成 libmpv / fvp 可打开的 file URI（中文与空格正确百分号编码）。 */
export function localMediaFileUri(filePath: string): string {
  const normalized = filePath.replace(/\\/g, '/');
  const encoded = normalized
    .split('/')
    .map((part, i) => {
      if (i === 0 && /^[A-Za-z]:$/.test(part)) return part;
      return encodeURIComponent(part);
    })
    .join('/');
  return `file:///${encoded}`;
}

export function isLocalPreviewVideoExtension(path: string): boolean {
  const dot = path.lastIndexOf('.');
  if (dot < 0) return false;
  return LOCAL_PREVIEW_VIDEO_EXTENSIONS.has(path.slice(dot + 1).toLowerCase());
}

function isLoopbackHost(host: string): boolean {
  const h = host.trim().toLowerCase();
  return h === '127.0.0.1' || h === 'localhost' || h === '::1' || h === '[::1]';
}

/**
 * 时间轴本地预览只接受可信本地媒体：
 * 1) 已存在的本地视频文件（file:// 或绝对路径，扩展名须在白名单）；
 * 2) 应用当前本地中继（回环地址 + 当前端口）的 /media?path=... 地址。
 * 普通网络地址、任意 http 地址、UNC 路径一律拒绝。
 * 文件是否真实存在由 Rust 侧 trusted_local_video_path 命令核验。
 */
export function trustedLocalVideoPath(raw: string, relayPort: number): string | null {
  const text = raw.trim();
  if (!text) return null;
  if (text.startsWith('\\\\')) return null; // UNC 路径不可信
  if (/^https?:\/\//i.test(text)) {
    if (!relayPort || relayPort <= 0) return null;
    let url: URL;
    try {
      url = new URL(text);
    } catch {
      return null;
    }
    if (!isLoopbackHost(url.hostname) || Number(url.port) !== relayPort) return null;
    if (url.pathname !== '/media') return null;
    const p = url.searchParams.get('path') ?? '';
    if (!isLocalPreviewVideoExtension(p)) return null;
    return localMediaFilePath(p);
  }
  const local = localMediaFilePath(text);
  if (!local || !isLocalPreviewVideoExtension(local)) return null;
  return local;
}
