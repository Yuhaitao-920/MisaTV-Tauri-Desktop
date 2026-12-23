/**
 * Vod 契约纯逻辑（对齐上游 `models/vod.dart`）。
 * 用于首页 / 搜索卡片分流与播放前地址守卫。
 */

export function vodIsFolder(tag?: string | null): boolean {
  const value = (tag ?? '').trim().toLowerCase();
  return value === '1' || value === 'folder';
}

export function vodIsAction(action?: string | null): boolean {
  return (action ?? '').trim().length > 0;
}

/** 空地址、error.mp4、相对路径与 `parse_api=…&url=…` 都不能直交播放器。 */
export function isPlayableMediaUrl(raw: string): boolean {
  const url = raw.trim();
  if (!url || url.toLowerCase().includes('error.mp4')) return false;
  if (/^[A-Za-z]:[\\/]/.test(url)) return true;
  if (url.toLowerCase().startsWith('file://')) return true;
  return /^[a-zA-Z][a-zA-Z0-9+.\-]*:\/\//.test(url);
}

/** 视频网站网页播放页应交解析器 / 网页嗅探（parse=1）。 */
export function isLikelyVideoPage(raw: string): boolean {
  const url = raw.trim();
  const lower = url.toLowerCase();
  if (!/^https?:\/\//.test(lower)) return false;
  if (/\.(m3u8|mp4|flv|ts|mkv|webm|mov|avi|mp3|m4a|m4v|mpd)(\?|$)/.test(lower)) return false;
  const hosts = [
    'v.qq.com', 'iqiyi.com', 'qiyi.com', 'youku.com', 'mgtv.com', 'bilibili.com', 'sohu.com',
    'le.com', 'pptv.com', '1905.com', 'wasu.cn', 'ixigua.com', 'douyin.com', 'acfun.cn',
    'tudou.com', 'ruyi.tv', 'migu.cn',
  ];
  let host = '';
  try {
    host = new URL(url).hostname.toLowerCase();
  } catch {
    return false;
  }
  return hosts.some((h) => host === h || host.endsWith(`.${h}`));
}

/** 判断 spider.action 返回值的展示形态。 */
export function actionResultKind(result: { kind?: string; web?: string; url?: string }): 'web' | 'url' | 'message' {
  if (result.kind === 'web' || (result.web ?? '').trim()) return 'web';
  if (result.kind === 'url' || (result.url ?? '').trim()) return 'url';
  return 'message';
}
