/**
 * 网盘登录 provider 识别纯规则（修复：点百度线路却弹夸克二维码）。
 *
 * 背景：聚合站所有线路的 flag 常统一叫「夸克原画」（线路名），并非真实网盘。
 * 之前用 driveHint(flag) 优先识别，导致点百度线路也被判成 quark。
 * 真实网盘标识有两处，按可信度排序：
 *   1. 蜘蛛错误消息前缀  [baidu](auth) / [quark](shareToken) ...
 *   2. 播放 id 描述符 base64 JSON 的 a 字段  {"a":"baidu", ...}
 *   3. flag 线路名（兜底，最不可信）
 *
 * 全部为纯规则，不依赖 DOM/Tauri，便于独立自检。
 */

/** 把各种别名归一到 DRIVE_LOGINS 使用的标准 provider 键。 */
export function normalizeProvider(raw: string | null | undefined): string | null {
  const v = (raw ?? '').trim();
  if (!v) return null;
  if (/^baidu$|百度/i.test(v)) return 'baidu';
  if (/^quark$|夸克/i.test(v)) return 'quark';
  // 对齐上游 driveProviderOfClassName：'UC'、'UC网盘'、'UC云盘' 都归 uc（contains 兜底）；
  // 边界限定 (^|[^a-z])uc([^a-z]|$)，避免 quark / uhd 之类误判成 UC。
  if (/^uc$/i.test(v) || /(^|[^a-z])uc([^a-z]|$)/i.test(v) || /优视|优汐/.test(v)) return 'uc';
  if (/^aliyun$|^alipan$|阿里(云)?盘/i.test(v)) return 'aliyun';
  if (/^bili$|^bilibili$|哔哩|^b\s*站/i.test(v)) return 'bili';
  if (/^115$/.test(v)) return '115';
  if (/^thunder$|^xunlei$|迅雷/i.test(v)) return 'thunder';
  if (/^guangya$|光鸭|光雅/i.test(v)) return 'guangya';
  if (/^pan189$|天翼|189云/i.test(v)) return 'pan189';
  if (/^pan123$|^123$|^123云/i.test(v)) return 'pan123';
  if (/^pan139$|^139$|移动云|和彩云/i.test(v)) return 'pan139';
  if (/^pan1me$|一号盘/i.test(v)) return 'pan1me';
  if (/^panlian$|盘链/i.test(v)) return 'panlian';
  if (/^guanying$|挂载|直链/i.test(v)) return 'guanying';
  if (/^woniu$|蜗牛/i.test(v)) return 'woniu';
  return null;
}

/**
 * 从蜘蛛错误消息提取 provider。蜘蛛错误格式为 `[provider](kind) 文案`，
 * kind 如 auth / shareToken / parse。取第一个方括号前缀。
 */
export function providerFromMessage(message: string | null | undefined): string | null {
  const text = message ?? '';
  const m = /\[([^\]]+)\]\s*\([^)]*\)/.exec(text);
  if (!m) return null;
  return normalizeProvider(m[1]);
}

/** base64url/base64 解码为 UTF-8 字符串（浏览器与 esbuild Node 自检均有 atob）。 */
function decodeBase64Utf8(input: string): string {
  const std = input.replace(/-/g, '+').replace(/_/g, '/');
  const padded = std + '='.repeat((4 - (std.length % 4)) % 4);
  const bin = atob(padded); // binary string：每个 charCode 是一个字节
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i) & 0xff;
  if (typeof TextDecoder !== 'undefined') return new TextDecoder('utf-8').decode(bytes);
  return decodeURIComponent(escape(bin));
}

/**
 * 从播放 id 描述符解出 provider。描述符形如 base64(JSON)：
 *   {"a":"baidu","b":"{\"a\":\"...\",\"b\":\"E22.mp4\",...}"}
 * 顶层 a 即网盘标识；也兼容 provider / p / drive 键。
 */
export function providerFromDescriptor(id: string | null | undefined): string | null {
  const v = (id ?? '').trim();
  if (!v || !/^[A-Za-z0-9+/=_-]{16,}$/.test(v)) return null;
  let obj: unknown;
  try {
    obj = JSON.parse(decodeBase64Utf8(v));
  } catch {
    return null;
  }
  if (!obj || typeof obj !== 'object') return null;
  const rec = obj as Record<string, unknown>;
  for (const key of ['a', 'provider', 'p', 'drive']) {
    const val = rec[key];
    if (typeof val === 'string') {
      const p = normalizeProvider(val);
      if (p) return p;
    }
  }
  return null;
}

/**
 * 综合识别登录 provider：消息前缀 > id 描述符 > flag 线路名。
 */
export function resolveLoginProvider(args: {
  message?: string | null;
  descriptor?: string | null;
  flag?: string | null;
}): string | null {
  return providerFromMessage(args.message)
    ?? providerFromDescriptor(args.descriptor)
    ?? normalizeProvider(args.flag);
}
