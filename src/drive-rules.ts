/**
 * 网盘/蜘蛛纯规则层（对齐上游 yagami-hue/MisaTV drive_descriptor.dart）。
 * 不读写状态、不发网络，可独立自检。
 */

/** 自然排序：第 2 集排在第 10 集前（对齐上游 compareDriveNames）。 */
export function compareDriveNames(a: string, b: string): number {
  const chunks = (s: string): string[] => {
    const out: string[] = [];
    let cur = '';
    let curDigit: boolean | null = null;
    for (const ch of s) {
      const d = /[0-9]/.test(ch);
      if (curDigit !== null && curDigit !== d) {
        out.push(cur);
        cur = '';
      }
      curDigit = d;
      cur += ch;
    }
    if (cur) out.push(cur);
    return out;
  };
  const ca = chunks(a);
  const cb = chunks(b);
  const n = Math.min(ca.length, cb.length);
  for (let i = 0; i < n; i++) {
    const l = ca[i];
    const r = cb[i];
    const ln = /^\d+$/.test(l) ? BigInt(l) : null;
    const rn = /^\d+$/.test(r) ? BigInt(r) : null;
    if (ln !== null && rn !== null) {
      if (ln !== rn) return ln < rn ? -1 : 1;
    } else {
      const cmp = l.toLowerCase().localeCompare(r.toLowerCase());
      if (cmp !== 0) return cmp;
    }
  }
  return ca.length - cb.length;
}

/** 对名称数组做自然排序（原地），返回同一数组。 */
export function sortByDriveName<T extends { name: string }>(items: T[]): T[] {
  items.sort((a, b) => compareDriveNames(a.name, b.name));
  return items;
}

/**
 * 选集名排序：优先按 E 集号 / 第N集 / 纯数字集号，忽略体积前缀 `[2.4GB]`。
 *
 * 网盘文件名常带体积前缀（如 `[2.4GB]E20.mp4`），纯自然排序会先比体积数字
 * 导致集号全乱（截图里 E20/E06/E11 乱序）。上游界面把体积单独显示、文件名
 * 本身不带体积，所以上游 compareDriveNames 无需处理；桌面端把体积拼进了名字，
 * 这里补一个"集号优先"的排序键，保持上游自然序语义的同时修正体积累加干扰。
 */
export function episodeSortKey(name: string): { hasEp: boolean; ep: number; rest: string } {
  // 集号候选：E20 / EP20 / 第20集 / S01E20（取最后一个 E 段）/ 裸 20。
  let ep: number | null = null;
  const eMatch = /(?:^|[^A-Za-z])[Ee](\d{1,4})(?![0-9])/g;
  let m: RegExpExecArray | null;
  let last: number | null = null;
  while ((m = eMatch.exec(name)) !== null) last = Number(m[1]);
  if (last !== null) ep = last;
  if (ep === null) {
    const cn = /(?:第|EP\.?|episode\s*)(\d{1,4})\s*(?:集|话)?/i.exec(name);
    if (cn) ep = Number(cn[1]);
  }
  // 去掉体积标记、方括号备注和文件扩展名，避免把 2.4GB / .mp4 里的数字当集号。
  const withoutSize = name
    .replace(/\.[A-Za-z0-9]{1,5}$/, '') // 扩展名 .mp4/.mkv/.ts
    .replace(/\[?\d+(?:\.\d+)?\s*(?:GB|MB|TB|KB)\]?/gi, ' ')
    .replace(/\[[^\]]*\]/g, ' ');
  if (ep === null) {
    // 裸数字仅在"独立成段"（前后是非数字或边界）时取，且排除小数（体积残留）。
    const bare = /(?:^|[\s_\-.])(\d{1,4})(?=[\s_\-.]|$)/.exec(withoutSize);
    if (bare) ep = Number(bare[1]);
  }
  // 剩余文本用于同集号的稳定比较（去掉体积和集号）。
  const rest = withoutSize
    .replace(/(?:^|[^A-Za-z])[Ee]\d{1,4}(?![0-9])/g, '')
    .replace(/(?:第|EP\.?|episode\s*)\d{1,4}\s*(?:集|话)?/gi, '')
    .trim();
  return { hasEp: ep !== null, ep: ep ?? 0, rest };
}

/** 选集名排序比较函数：集号升序，同集号按剩余文本自然序，无集号回退自然排序。 */
export function compareEpisodeNames(a: string, b: string): number {
  const ka = episodeSortKey(a);
  const kb = episodeSortKey(b);
  if (ka.hasEp && kb.hasEp) {
    if (ka.ep !== kb.ep) return ka.ep - kb.ep;
    return compareDriveNames(ka.rest, kb.rest);
  }
  // 一边有集号一边没有：有集号的排前（网盘目录/正片优先）。
  if (ka.hasEp !== kb.hasEp) return ka.hasEp ? -1 : 1;
  return compareDriveNames(a, b);
}

/** 对选集数组按集号排序（原地）。 */
export function sortByEpisodeName<T extends { name: string }>(items: T[]): T[] {
  items.sort((a, b) => compareEpisodeNames(a.name, b.name));
  return items;
}

/**
 * 文本匹配候选 = 原文 + 逐层 percent-decode（≤3 轮，非法 % 序列停止）。
 * jar 常把分享链接塞进 `do=pan` 代理地址的 query 并 percent-encode，
 * 裸正则匹配不到；对齐上游 shareTextCandidates。
 */
export function shareTextCandidates(text: string): string[] {
  const out: string[] = [];
  let current = text;
  for (let i = 0; i < 3 && current; i++) {
    out.push(current);
    let next: string;
    try {
      next = decodeURIComponent(current);
    } catch {
      break;
    }
    if (next === current) break;
    current = next;
  }
  return out;
}

/** 网盘描述符：集地址 `provider@base64(JSON)`（对齐上游 DriveDescriptor）。 */
export interface DriveDescriptor {
  provider: string;
  data: Record<string, unknown>;
}

const DESCRIPTOR_PROVIDERS = ['quark', 'uc', 'baidu', '115', 'ali', 'alipan'];

/** 解析 `provider@base64(JSON)` 描述符；非该形态返回 null（绝不抛）。 */
export function parseDriveDescriptor(id: string): DriveDescriptor | null {
  const s = id.trim();
  const at = s.indexOf('@');
  if (at <= 0) return null;
  const provider = s.slice(0, at).trim().toLowerCase();
  if (!DESCRIPTOR_PROVIDERS.includes(provider)) return null;
  const payload = s.slice(at + 1);
  if (!payload || !/^[A-Za-z0-9_+/=-]+$/.test(payload)) return null;
  try {
    let b64 = payload.replace(/-/g, '+').replace(/_/g, '/');
    const mod = b64.length % 4;
    if (mod === 2) b64 += '==';
    else if (mod === 3) b64 += '=';
    const json = decodeURIComponent(
      Array.from(atob(b64), (c) => '%' + c.charCodeAt(0).toString(16).padStart(2, '0')).join(''),
    );
    const data = JSON.parse(json);
    if (!data || typeof data !== 'object' || Array.isArray(data)) return null;
    return {
      provider: provider === 'alipan' ? 'ali' : provider,
      data: data as Record<string, unknown>,
    };
  } catch {
    return null;
  }
}

/** 从描述对象里取第一个非空字段（多字段名兼容 fileId/fid/fs_id…）。 */
export function descriptorField(data: Record<string, unknown>, names: string[]): string {
  for (const name of names) {
    const v = data[name];
    if (typeof v === 'string' && v.trim()) return v.trim();
    if (typeof v === 'number') return String(v);
  }
  return '';
}
