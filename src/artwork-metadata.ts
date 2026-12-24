/**
 * 封面匹配用元数据标题清洗（对齐上游 `services/artwork/artwork_service.dart`）。
 *
 * 资源站片名常带括号版本标签、清晰度/压制词、体积与扩展名，直接拿去豆瓣/ TMDB
 * 搜会全量落空；按上游标签表一次剥除，再交给 doubanMatchTitle。
 * 纯函数，不依赖 DOM / Tauri，便于独立自检。
 */

const METADATA_TAGS = [
  'imax', '杜比版', '点映版', '公映版', '修复版', '高清版', '超清版', '蓝光版',
  '未删减版', '无删减版', '抢先版', '尝鲜版', '会员版', '网络版', 'tv版',
  '普通话版', '原声版', '双语版', '中字版', '国粤双语', '国英双语', '中配版',
  '日语版', '国语版', '粤语版',
].sort((a, b) => b.length - a.length);

const TAG_RE = new RegExp(METADATA_TAGS.map((t) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|'), 'gi');

export function cleanMetadataTitle(raw: string): string {
  let text = raw.replace(/\[[^\]]*\]|\([^)]*\)|【[^】]*】|（[^）]*）/g, ' ');
  text = text.replace(TAG_RE, ' ');
  text = text.replace(/\d+(?:\.\d+)?\s*(?:gb|mb|gib|mib)\b/gi, ' ');
  text = text.replace(/\.(mkv|mp4|avi|ts|rmvb|flv|m2ts|mov|wmv)\b/gi, ' ');
  text = text.replace(/\b(19|20)\d{2}\b/g, ' ');
  text = text.replace(/[_.]+/g, ' ');
  return text.replace(/\s+/g, ' ').trim().replace(/^[-–—]+|[-–—]+$/g, '').trim();
}

export function stripSeasonSuffix(value: string, trailingSequel = false): string {
  let text = value.replace(/第\s*[0-9一二三四五六七八九十两]+\s*[季部]/g, ' ');
  text = text.replace(/season\s*[0-9]{1,2}/gi, ' ');
  text = text.replace(/([0-9]{1,2})(?:st|nd|rd|th)\s+season/gi, ' ');
  text = text.replace(/(?:^|[\s._-])S[0-9]{1,2}(?:[\s._-]|$)/gi, ' ');
  if (trailingSequel) {
    text = text.replace(
      /[\s：:\-–—_]\s*(?:第\s*)?(?:[2-9]|1[0-9]|II|III|IV|V|VI|VII|VIII|IX|X|2nd|3rd|4th|5th)\s*$/i,
      ' ',
    );
  }
  return text.replace(/\s+/g, ' ').trim();
}
