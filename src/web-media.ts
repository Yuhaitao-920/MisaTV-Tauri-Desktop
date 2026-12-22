/**
 * 网页嗅探确认的媒体类型判定（对齐上游 yagami-hue/MisaTV
 * `lib/services/parse/web_media_candidate.dart`）。
 *
 * 只根据路径、实际响应 Content-Type 或已加载的 <video> 判断，不把解析页参数里
 * 内嵌的目标地址、blob/data/file 临时地址或单个 HLS/DASH 分片交给本地播放器。
 * 纯函数、不读写状态、不碰 DOM，可独立自检。
 */

export type WebMediaKind = 'video' | 'hls' | 'dash';

// 单个分片/初始化段/字幕/密钥：不能作为独立播放目标。
const FRAGMENT_RE = /\.(?:ts|m4s|mp2t|m4a|aac|key|vtt|srt)$|(?:^|\/)(?:init|seg(?:ment)?|chunk|frag(?:ment)?)[-_.\d]*\.mp4$/i;
const VIDEO_FILE_RE = /\.(?:mp4|m4v|flv|mov|webm|mkv)$/i;
// 播放清单 MIME：application/vnd.apple.mpegurl / application/x-mpegURL / audio/mpegurl …
const PLAYLIST_MIME_RE = /^(?:application|audio|video)\/(?:vnd\.apple\.|x-)?mpegurl$/i;
const VIDEO_MIME_RE = /^video\/(?:mp4|webm|x-flv|quicktime|x-matroska)$/i;

const JUNK_TOKENS = [
  'adposter',
  'advert',
  'adserver',
  '/ads/',
  '/ad_',
  'banner',
  'poster',
  'placeholder',
  'loading',
  'logo',
  'sprite',
  'thumb',
  'hm.js',
  'google-analytics',
  'googletagmanager',
  'doubleclick',
];

/** 垃圾资源（广告/海报/统计脚本）判定：对齐上游 isJunkWebResource。 */
export function isJunkWebResource(url: string): boolean {
  const location = url.toLowerCase();
  return JUNK_TOKENS.some((j) => location.includes(j));
}

/** 与 api.ts 的错误视频口径一致：error.mp4 / /mizhicdn/video/error。 */
function isErrorVideoUrl(url: string): boolean {
  const lower = url.toLowerCase();
  return lower.includes('error.mp4') || lower.includes('/mizhicdn/video/error');
}

/**
 * 判定一个网页嗅探到的地址属于哪类媒体；无法确认（或应当拒绝）时返回 null。
 * @param url 候选地址（须为带 host 的 http(s)）
 * @param mime 实际响应 Content-Type（可含 charset 参数）
 * @param loadedVideo 是否是一个真正加载了视频的 <video> 元素（readyState>=1）
 */
export function classifyWebMedia(
  url: string,
  mime = '',
  loadedVideo = false,
): WebMediaKind | null {
  // 拒绝 https:///clip.mp4 这类畸形地址（JS URL 会容错成 host=clip.mp4，
  // 上游 Uri.tryParse 直接判空 host），须在解析前按原始字符串拦截。
  if (/^https?:\/\/[/?#]/i.test(url)) return null;
  let u: URL;
  try {
    u = new URL(url);
  } catch {
    return null;
  }
  if (u.protocol !== 'http:' && u.protocol !== 'https:') return null;
  if (!u.hostname) return null;
  if (u.username || u.password) return null;
  if (isJunkWebResource(`${u.host}${u.pathname}`)) return null;
  if (isErrorVideoUrl(url)) return null;

  const path = u.pathname.toLowerCase();
  const type = mime.split(';')[0].trim().toLowerCase();

  // 分片、视频分片 MIME、HTML/JSON/图片一律不是可播目标。
  if (
    FRAGMENT_RE.test(path) ||
    type === 'video/mp2t' ||
    type === 'video/iso.segment' ||
    type === 'text/html' ||
    type === 'application/json' ||
    type.startsWith('image/')
  ) {
    return null;
  }
  // 播放清单（HLS / DASH）：无后缀时靠 MIME 也能识别。
  if (PLAYLIST_MIME_RE.test(type) || path.endsWith('.m3u8')) return 'hls';
  if (type === 'application/dash+xml' || path.endsWith('.mpd')) return 'dash';
  // 直链视频：已加载的 <video>、视频 MIME 或视频后缀。
  if (loadedVideo || VIDEO_MIME_RE.test(type) || VIDEO_FILE_RE.test(path)) return 'video';
  return null;
}

/** 无后缀地址但需要走本机中继（如 HLS）：供中继层识别。 */
export function needsRelayForWebMedia(kind: WebMediaKind | null | undefined): boolean {
  return kind === 'hls' || kind === 'dash';
}
