/**
 * 检查更新（对齐上游 yagami-hue/MisaTV 的 services/update/update_service.dart）。
 *
 * 分层：版本归一/比较/release 解析/资产挑选都是纯函数；网络只有 checkLatest 一处，
 * 复用 Tauri fetch_text 命令（带 UA）拉 GitHub Releases API。
 *
 * 仓库指向桌面端自己的仓库（版本体系 v2.x），不是上游 Flutter 版（1.7.0）。
 */
import { fetchText } from './api';

const REPO = 'Yuhaitao-920/MisaTV-Tauri-Desktop';
const RELEASES_LATEST = `https://api.github.com/repos/${REPO}/releases/latest`;
const RELEASES_LIST = `https://api.github.com/repos/${REPO}/releases?per_page=10`;
const TAGS_LIST = `https://api.github.com/repos/${REPO}/tags?per_page=30`;

export interface ReleaseAsset {
  name: string;
  url: string;
  size: number;
}

export interface AppRelease {
  version: string;
  tag: string;
  notes: string;
  htmlUrl: string;
  downloadUrl: string;
  assetName: string;
}

/** `v2.62` / `2.62.0-beta+3` → `2.62.0`（对齐上游 normalizeVersion）。 */
export function normalizeVersion(raw: string): string {
  let text = (raw ?? '').trim();
  if (text.toLowerCase().startsWith('v')) text = text.slice(1);
  const plus = text.indexOf('+');
  if (plus >= 0) text = text.slice(0, plus);
  return text.trim();
}

/** tag 是否长得像版本号（对齐上游 looksLikeVersionTag）。 */
export function looksLikeVersionTag(raw: string): boolean {
  return /^[vV]?\d+(\.\d+){1,3}(-[-\w.]+)?$/.test((raw ?? '').trim());
}

/** 逐段数值比较：a 比 b 新返回正数，旧返回负数，相等 0（对齐上游 compareVersions）。 */
export function compareVersions(a: string, b: string): number {
  const split = (raw: string): [number[], string] => {
    const text = normalizeVersion(raw);
    const dash = text.indexOf('-');
    const core = dash >= 0 ? text.slice(0, dash) : text;
    const pre = dash >= 0 ? text.slice(dash + 1) : '';
    const parts = core.split('.').map((p) => Number.parseInt(p.replace(/[^0-9]/g, ''), 10) || 0);
    return [parts, pre];
  };
  const [left, leftPre] = split(a);
  const [right, rightPre] = split(b);
  const depth = Math.max(left.length, right.length);
  for (let i = 0; i < depth; i++) {
    const diff = (i < left.length ? left[i] : 0) - (i < right.length ? right[i] : 0);
    if (diff !== 0) return diff;
  }
  if (leftPre === rightPre) return 0;
  if (!leftPre) return 1;
  if (!rightPre) return -1;
  return leftPre < rightPre ? -1 : 1;
}

/** 远端是否比本地新（对齐上游 isNewer）。 */
export function isNewer(remote: string, local: string): boolean {
  return compareVersions(remote, local) > 0;
}

/** 从 GitHub release JSON 解析（对齐上游 parseGithubRelease）。 */
export function parseGithubRelease(json: any): AppRelease | null {
  if (!json || typeof json !== 'object' || Array.isArray(json)) return null;
  const tag = String(json.tag_name ?? json.name ?? '').trim();
  if (!tag) return null;
  const assets: ReleaseAsset[] = Array.isArray(json.assets)
    ? json.assets
        .filter((a: any) => a && typeof a.browser_download_url === 'string' && a.browser_download_url)
        .map((a: any) => ({
          name: String(a.name ?? ''),
          url: String(a.browser_download_url),
          size: Number(a.size ?? 0),
        }))
    : [];
  const picked = pickWindowsAsset(assets);
  return {
    version: normalizeVersion(tag),
    tag,
    notes: String(json.body ?? '').trim(),
    htmlUrl: String(json.html_url ?? `https://github.com/${REPO}/releases/tag/${tag}`),
    downloadUrl: picked?.url ?? '',
    assetName: picked?.name ?? '',
  };
}

/** Windows 资产挑选：优先全内置 MSI（full），其次任意 MSI，再 setup.exe（对齐上游 pickAsset 的平台口径）。 */
export function pickWindowsAsset(assets: ReleaseAsset[]): ReleaseAsset | null {
  const msi = assets.filter((a) => /\.msi$/i.test(a.name));
  const full = msi.find((a) => /full/i.test(a.name));
  if (full) return full;
  if (msi.length) return msi[0];
  const exe = assets.find((a) => /setup|\.exe$/i.test(a.name));
  return exe ?? null;
}

/** 从 tags 列表构造一个占位 release（对齐上游 latest() 的 tag 回退）。 */
export function parseTagFallback(tags: any[]): AppRelease | null {
  const versionTags = tags
    .map((t: any) => String(t?.name ?? '').trim())
    .filter(looksLikeVersionTag);
  if (!versionTags.length) return null;
  const best = versionTags.reduce((acc, cur) => (compareVersions(cur, acc) > 0 ? cur : acc), versionTags[0]);
  return {
    version: normalizeVersion(best),
    tag: best,
    notes: '该版本未发布更新说明，请打开 Release 页查看。',
    htmlUrl: `https://github.com/${REPO}/releases/tag/${best}`,
    downloadUrl: '',
    assetName: '',
  };
}

async function getJson(url: string): Promise<any | null> {
  try {
    const text = await fetchText(url);
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/**
 * 取最新版本：releases/latest → releases 列表 → tags（对齐上游 latest() 三级回退）。
 * 只打 tag 不发布 release 的仓库也能检查到。
 */
export async function checkLatest(): Promise<AppRelease | null> {
  const direct = await getJson(RELEASES_LATEST);
  const fromLatest = parseGithubRelease(direct);
  if (fromLatest) return fromLatest;

  const list = await getJson(RELEASES_LIST);
  if (Array.isArray(list)) {
    for (const item of list) {
      const rel = parseGithubRelease(item);
      if (rel) return rel;
    }
  }

  const tags = await getJson(TAGS_LIST);
  if (Array.isArray(tags)) return parseTagFallback(tags);
  return null;
}

/** 检查是否有新版本（对齐上游 check()）。 */
export async function checkUpdate(localVersion: string): Promise<{ current: string; release: AppRelease | null; hasUpdate: boolean }> {
  const release = await checkLatest();
  const current = normalizeVersion(localVersion);
  return {
    current,
    release,
    hasUpdate: !!release && isNewer(release.version, current),
  };
}

/**
 * 启动自动检查（对齐上游 UpdateGate）：延迟若干毫秒让首屏与封面请求先跑，
 * 不抢带宽、不盖住启动动画。仅当 enabled 时检查，返回是否有新版本。
 */
export async function checkUpdateOnStartup(
  localVersion: string,
  enabled: boolean,
  delayMs = 3000,
): Promise<{ release: AppRelease | null; hasUpdate: boolean }> {
  if (!enabled) return { release: null, hasUpdate: false };
  await new Promise<void>((r) => setTimeout(r, delayMs));
  const { release, hasUpdate } = await checkUpdate(localVersion);
  return { release, hasUpdate };
}
