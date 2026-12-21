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
