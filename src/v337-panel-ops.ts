/**
 * v3.37 面板真实执行器：把 v3.36 的 12 个面板从 toast 占位升级为真实读写后端状态。
 * 所有动作均调用现有 Tauri 命令或 v337_panel_action_ops_handle 纯决策层。
 */
import {
  V337PanelActionOpsHandle,
  danmakuSettingsRulesHandle,
  getState,
  playDiagnosisRecentHandle,
  setState,
  subtitleShiftHandle,
  type AppState,
  type Bookmark,
  type SiteConfig,
} from './api';

export const P337_KEYS = {
  chrome: 'kniephos.viewer.runtime.v1.chrome',
  danmaku: 'kniephos.viewer.meta.v1.danmaku',
  snapshots: 'kniephos.subscription.snapshots',
  playback: 'misatv.currentPlayback',
  diagnosis: 'misatv.lastDiagnosis',
  offlineSettings: 'kniephos.offlineDownload.settings.',
  mediaDeviceId: 'kniephos.mediaLibrary.deviceId',
  mediaSettings: 'kniephos.mediaLibrary.settings.local',
  pair: 'kniephos.mediaServer.sync.document.pair',
} as const;

export function readJson<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as T) : fallback;
  } catch { return fallback; }
}

export function writeJson(key: string, value: unknown): void {
  localStorage.setItem(key, JSON.stringify(value));
}

export async function v337Ops(action: string, extra: Record<string, unknown> = {}): Promise<Record<string, unknown>> {
  try { return await V337PanelActionOpsHandle({ action, ...extra }); }
  catch { return {}; }
}

export async function currentAppState(): Promise<AppState> {
  try { return await getState(); }
  catch { return {} as AppState; }
}

export async function patchAppState(patch: Partial<AppState>): Promise<boolean> {
  try { await setState(patch); return true; }
  catch { return false; }
}

/* ---------- 订阅快照：审计 / 导入前自动保存上一版本 ---------- */
export interface SubscriptionSnapshot {
  at: number;
  spiderUrl: string;
  sites: SiteConfig[];
  liveChannels: unknown[];
  note?: string;
}

export function snapshotList(): SubscriptionSnapshot[] {
  const raw = readJson<SubscriptionSnapshot[]>(P337_KEYS.snapshots, []);
  return Array.isArray(raw) ? raw : [];
}

export async function snapshotSave(note = '自动保存'): Promise<SubscriptionSnapshot> {
  const st = await currentAppState();
  const snap = (await v337Ops('buildSnapshot', {
    sites: st.siteConfigs || [],
    liveChannels: st.liveChannels || [],
    spiderUrl: st.spiderUrl || '',
  })) as Partial<SubscriptionSnapshot>;
  const full: SubscriptionSnapshot = {
    at: Number(snap.at || Date.now()),
    spiderUrl: String(snap.spiderUrl || st.spiderUrl || ''),
    sites: st.siteConfigs || [],
    liveChannels: st.liveChannels || [],
    note,
  };
  const list = [...snapshotList(), full].slice(-20);
  writeJson(P337_KEYS.snapshots, list);
  return full;
}

export async function snapshotDiffWith(old: SubscriptionSnapshot, cur: SubscriptionSnapshot): Promise<Record<string, unknown>> {
  return v337Ops('snapshotDiff', { old, new: cur });
}

/* ---------- 站点配置真实增删改 ---------- */
export async function saveSiteConfigs(next: SiteConfig[]): Promise<boolean> {
  return patchAppState({ siteConfigs: next });
}

export async function removeSiteConfig(name: string): Promise<boolean> {
  const st = await currentAppState();
  return saveSiteConfigs((st.siteConfigs || []).filter((x) => x.name !== name));
}

export async function updateSiteApi(name: string, api: string): Promise<boolean> {
  const st = await currentAppState();
  const next = (st.siteConfigs || []).map((x) => (x.name === name ? { ...x, api } : x));
  return saveSiteConfigs(next);
}

/* ---------- 导入前真实变更对比 ---------- */
export function parseImportLines(raw: string): { sites: Array<{ name: string; api: string }>; liveChannels: Array<{ name: string; url: string }> } {
  const sites: Array<{ name: string; api: string }> = [];
  const liveChannels: Array<{ name: string; url: string }> = [];
  for (const line of raw.split(/\r?\n/).map((x) => x.trim()).filter(Boolean)) {
    const at = line.indexOf('@');
    if (at <= 0) continue;
    const name = line.slice(0, at).trim();
    const url = line.slice(at + 1).trim();
    if (/^https?:\/\//i.test(url)) {
      if (/\.m3u8?(?:\?|$)|#EXTM3U/i.test(line)) liveChannels.push({ name, url });
      else sites.push({ name, api: url });
    }
  }
  return { sites, liveChannels };
}

export async function importDiffPreview(raw: string): Promise<Record<string, unknown>> {
  const st = await currentAppState();
  const incoming = parseImportLines(raw);
  if (!incoming.sites.length && !incoming.liveChannels.length) {
    return { added: [], removed: [], changed: [], unchanged: 0, summary: '未识别到「名称@https://...」格式的站点或直播源' };
  }
  return v337Ops('importDiff', {
    current: { sites: st.siteConfigs || [], liveChannels: st.liveChannels || [] },
    incoming,
  });
}

/* ---------- 当前播放会话与真实书签 ---------- */
export interface PlaybackSnapshot {
  url: string;
  title: string;
  positionMs: number;
  durationMs: number;
}

export function currentPlayback(): PlaybackSnapshot {
  const local = readJson<Partial<PlaybackSnapshot>>(P337_KEYS.playback, {});
  return {
    url: local.url || '',
    title: local.title || '',
    positionMs: Number(local.positionMs || 0),
    durationMs: Number(local.durationMs || 0),
  };
}

export async function addRealBookmark(name: string): Promise<Bookmark | null> {
  const pb = currentPlayback();
  const bm = await v337Ops('buildBookmark', {
    name,
    positionMs: pb.positionMs,
    durationMs: pb.durationMs,
  });
  const st = await currentAppState();
  const entry: Bookmark = {
    id: `bm-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
    workKey: pb.title || '当前播放',
    title: pb.title || '当前播放',
    episodeName: '',
    positionMs: Number(bm.positionMs || 0),
    label: String(bm.name || name || '书签'),
    createdAt: Number(bm.at || Date.now()),
  };
  const ok = await patchAppState({ bookmarks: [entry, ...(st.bookmarks || [])] });
  return ok ? entry : null;
}

/* ---------- 播放器助手按钮显隐 / 顺序 / 快捷键 ---------- */
export interface ChromeItem { id: string; label: string; visible: boolean; shortcut: string; pinned?: boolean }

export async function saveChromeConfig(items: ChromeItem[]): Promise<Record<string, unknown>> {
  writeJson(P337_KEYS.chrome, items);
  const out = await v337Ops('chromeConfig', {
    config: {
      order: items.map((x) => x.id),
      hidden: items.filter((x) => !x.visible && x.id !== 'settings').map((x) => x.id),
      pinned: items.filter((x) => x.pinned).map((x) => x.id),
    },
  });
  writeJson(P337_KEYS.chrome + '.effective', out);
  // 同步到播放器实际读取的控制栏偏好键（src/chrome-prefs.ts::chromeStorageKey），
  // 使面板里的显隐 / 顺序调整在下次进入播放页时立即生效。
  writeJson('misatv.playerChrome.viewer-default', {
    version: 2,
    updatedAtMs: Date.now(),
    order: Array.isArray(out.order) ? out.order : items.map((x) => x.id),
    hidden: Array.isArray(out.hidden) ? out.hidden : items.filter((x) => !x.visible && x.id !== 'settings').map((x) => x.id),
    pinned: Array.isArray(out.pinned) ? out.pinned : [],
  });
  return out;
}

/* ---------- 弹幕设置真实持久化 ---------- */
export interface DanmakuConfig {
  area: number; opacity: number; offset: number; fontSize?: number; words: string[];
}

export async function saveDanmakuConfig(raw: DanmakuConfig): Promise<Record<string, unknown>> {
  const out = await v337Ops('danmakuSettings', { settings: raw });
  writeJson(P337_KEYS.danmaku, out);
  try { await danmakuSettingsRulesHandle({ action: 'apply', settings: out }); } catch { /* 纯前端生效 */ }
  return out;
}

export function loadDanmakuConfig(): DanmakuConfig {
  return readJson<DanmakuConfig>(P337_KEYS.danmaku, { area: 1, opacity: 0.85, offset: 0, words: [] });
}

/* ---------- 字幕延长真实生效 ---------- */
export async function extendSubtitle(seconds: number): Promise<number> {
  const st = await currentAppState();
  const cur = Object.fromEntries(Object.entries(st.subtitleShifts || {}));
  const key = currentPlayback().title || 'current';
  const next = Number(cur[key] || 0) + seconds;
  cur[key] = next;
  await patchAppState({ subtitleShifts: cur });
  try { await subtitleShiftHandle({ action: 'shift', key, seconds: next }); } catch { /* state 已落盘 */ }
  return next;
}

/* ---------- 画质硬筛选与屏蔽记录 ---------- */
export async function setQualityPreference(preference?: string, hard?: boolean, blockedSources?: string[]): Promise<boolean> {
  const st = await currentAppState();
  const cur = st.sourceQuality || { preferQuality: '1080p', strictQualityFilter: false, blockedSources: [], blockedLines: [] };
  const next = {
    ...cur,
    preferQuality: preference || cur.preferQuality,
    strictQualityFilter: hard === undefined ? cur.strictQualityFilter : hard,
    blockedSources: blockedSources === undefined ? cur.blockedSources : blockedSources,
  };
  return patchAppState({ sourceQuality: next });
}

export async function diagnosisReport(): Promise<Record<string, unknown>> {
  let stages: unknown[] = [];
  try {
    const r = await playDiagnosisRecentHandle({ action: 'preview' });
    if (Array.isArray(r.records)) stages = r.records as unknown[];
  } catch { /* 回退本地样本 */ }
  const local = readJson<{ stages?: unknown[]; blocks?: string[] }>(P337_KEYS.diagnosis, {});
  if (!stages.length && local.stages) stages = local.stages;
  const sum = await v337Ops('diagnosisStages', { records: stages });
  return { ...local, ...sum, blocks: local.blocks || [] };
}
