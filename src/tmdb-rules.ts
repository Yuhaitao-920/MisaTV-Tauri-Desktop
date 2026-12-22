/**
 * TMDB 凭证与图床规则（对齐上游 `lib/services/artwork/tmdb_auth.dart` 与 `tmdb_network.dart`）。
 *
 * · v3 API Key：32 位十六进制，作为 `api_key` 查询参数；
 * · v4 Read Access Token：JWT，放 `Authorization: Bearer` 请求头；
 * 两种不能混用；同时填写时优先 v4 Token（密钥不进 URL / 日志 / 代理）。
 * 本模块为纯规则，不读写状态、不发请求，可独立自检。
 */

export type TmdbCredentialKind = 'none' | 'apiKey' | 'readToken';

export interface TmdbCredential {
  kind: TmdbCredentialKind;
  value: string;
  /** 填了但明显不是 Key / Token 时的提示；合法或为空时为空串。 */
  problem: string;
}

export const TMDB_NONE: TmdbCredential = { kind: 'none', value: '', problem: '' };

const V3_KEY = /^[0-9a-fA-F]{32}$/;
const JWT = /^eyJ[A-Za-z0-9_-]*\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$/;

/** 解析用户整段粘贴的凭证（去 `Authorization: Bearer `、引号、空白）。 */
export function parseTmdbCredential(raw: string): TmdbCredential {
  let text = (raw ?? '').trim();
  if (!text) return { ...TMDB_NONE };
  text = text.replace(/^authorization\s*:\s*/i, '');
  text = text.replace(/^bearer\s+/i, '');
  text = text.replace(/[“”]/g, '"');
  if (text.length >= 2 && ((text.startsWith('"') && text.endsWith('"')) || (text.startsWith("'") && text.endsWith("'")))) {
    text = text.slice(1, -1);
  }
  text = text.trim();
  if (!text) return { ...TMDB_NONE };
  if (JWT.test(text)) return { kind: 'readToken', value: text, problem: '' };
  if (V3_KEY.test(text)) return { kind: 'apiKey', value: text, problem: '' };
  // 兜底容错：带点的长串按 v4 Token，纯字母数字的 24 位以上按 v3 Key。
  if (text.length > 60 && !text.includes(' ')) {
    return { kind: 'readToken', value: text, problem: '' };
  }
  if (text.length >= 24 && /^[A-Za-z0-9]+$/.test(text)) {
    return { kind: 'apiKey', value: text, problem: '' };
  }
  return {
    ...TMDB_NONE,
    problem: '看起来不是 TMDB 的 API Key（32 位）或 v4 Read Access Token（eyJ 开头的长串）',
  };
}

/** 从设置里的两个框解析出**实际使用**的凭据。 */
export function resolveTmdbCredential(apiKey = '', readToken = ''): TmdbCredential {
  const token = parseTmdbCredential(readToken);
  if (token.kind === 'readToken') return token;
  const key = parseTmdbCredential(apiKey);
  if (key.kind !== 'none') return key;
  if (token.kind !== 'none') return token;
  return (readToken ?? '').trim() ? token : key;
}

export function tmdbCredentialLabel(apiKey = '', readToken = ''): string {
  const c = resolveTmdbCredential(apiKey, readToken);
  if (c.kind === 'readToken') return `v4 Read Access Token · ${maskTmdbCredential(c.value)}`;
  if (c.kind === 'apiKey') return `v3 API Key · ${maskTmdbCredential(c.value)}`;
  return c.problem || '未配置（可在 TMDB 后台申请免费 API 密钥）';
}

/** 只在内部日志/界面摘要里用，不泄露明文。 */
export function maskTmdbCredential(value: string): string {
  if (!value) return '';
  if (value.length <= 8) return '••••';
  return `${value.slice(0, 4)}…${value.slice(-4)}`;
}

/** TMDB 图床前缀，按顺序回退（对齐上游 `kTmdbImagePrefixes`）。 */
export const TMDB_IMAGE_PREFIXES = [
  'https://image.tmdb.org/t/p/',
  'https://tmdb-image.nocorp.space/t/p/',
  'https://tmdb.org/t/p/',
] as const;

export function tmdbImageUrl(path: string, size = 'original'): string {
  const clean = (path ?? '').trim();
  if (!clean) return '';
  if (/^https?:\/\//i.test(clean)) return clean;
  const normalized = clean.startsWith('/') ? clean : `/${clean}`;
  return `${TMDB_IMAGE_PREFIXES[0]}${size}${normalized}`;
}

/** 给定一张 TMDB 图地址，返回全部可用图床（官方在前）。 */
export function tmdbImageMirrors(raw: string): string[] {
  let uri: URL;
  try {
    uri = new URL((raw ?? '').trim());
  } catch {
    return [];
  }
  const host = uri.hostname.toLowerCase();
  const isTmdb = host === 'tmdb.org' || host === 'image.tmdb.org' || host === 'tmdb-image.nocorp.space' || host.endsWith('.tmdb.org');
  if (!isTmdb) return [];
  const marker = '/t/p/';
  const index = uri.pathname.indexOf(marker);
  if (index < 0) return [];
  const rest = uri.pathname.slice(index + marker.length);
  if (!rest) return [];
  const suffix = uri.search || '';
  return Array.from(new Set(TMDB_IMAGE_PREFIXES.map((p) => `${p}${rest}${suffix}`)));
}

/** 疑似被污染 / 明显不可用的地址（对齐上游 `looksLikePoisonedAddress`）。 */
export function looksLikePoisonedAddress(address: string): boolean {
  const ip = (address ?? '').trim().toLowerCase();
  if (!ip) return false;
  if (ip === '0.0.0.0' || ip === '::' || ip === '::1') return true;
  if (ip.startsWith('127.') || ip.startsWith('10.')) return true;
  if (ip.startsWith('192.168.') || ip.startsWith('169.254.')) return true;
  if (ip.startsWith('198.18.') || ip.startsWith('198.19.')) return true;
  if (ip.startsWith('157.240.') || ip.startsWith('31.13.')) return true;
  if (ip.startsWith('69.63.') || ip.startsWith('2a03:2880:')) return true;
  return false;
}

/** 给用户看的一句话诊断（对齐上游 `describeTmdbDns`）。 */
export function describeTmdbDns(addresses: string[], proxyActive: boolean): string {
  if (proxyActive) return '当前已走代理，域名由代理远端解析。';
  const usable = addresses.filter((a) => !looksLikePoisonedAddress(a));
  if (!addresses.length) return '解析不到 api.themoviedb.org 的任何地址：当前网络 DNS 有问题，改用代理即可绕过。';
  if (!usable.length) {
    return `当前网络把 api.themoviedb.org 解析到 ${addresses.slice(0, 2).join('、')}（Facebook/保留地址，典型 DNS 污染），直连必然超时。请在 Clash / v2rayN 打开「系统代理」后到 设置 → 网络 → 网络代理 开启「跟随系统代理」，或直接填写手动代理端口；也可开启「DoH 防 DNS 污染」。`;
  }
  return `解析到 ${usable.slice(0, 2).join('、')}，域名本身没被污染；若仍超时请检查代理是否在运行。`;
}
