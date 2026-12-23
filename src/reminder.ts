/**
 * 追剧更新提醒引擎（对齐上游 services/follow_reminders/*）。
 *
 * 上游把「本地提醒」拆成三层：谁该被提醒（订阅）、什么时候允许送（静默时段/
 * 权限）、送达后如何去重与恢复补查。本模块在桌面端用纯前端实现同样的语义：
 * - 订阅来自 AppState.followReminders（追剧中心「提醒」按钮写入）；
 * - 检测复用 checkFavoriteUpdates（Rust 端回源比对签名，已标记 hasUpdate）；
 * - 送达优先走 Windows 原生托盘气泡（对齐上游 SystemNotificationBridge，点击回传
 *   notification-clicked 交 FollowNotificationClickRouter 复核），无权限时回退
 *   Web Notification 与应用内回调；
 * - 已投递按 `作品 id|签名` 去重并落 localStorage，重启后不重复打扰；
 * - 静默时段（默认 23:00–07:00，可关、可跨午夜）内不弹，留到下次检查再送；
 * - 启动延迟补查一次（对齐上游 onAppResumed：错过更新后重新打开会补提醒）。
 *
 * 不记录任何播放地址/凭据，localStorage 只存提醒配置与去重键。
 */

import {
  systemNotificationSupported,
  systemNotificationPermission,
  systemNotificationShow,
} from './api';

export interface ReminderConfig {
  /** 静默时段是否开启（默认开）。 */
  quietEnabled: boolean;
  /** 静默开始分钟（0-1439，默认 23*60）。 */
  quietStartMinute: number;
  /** 静默结束分钟（0-1439，默认 7*60）。 */
  quietEndMinute: number;
  /** 检查间隔分钟（默认 20，范围 5-240）。 */
  intervalMinutes: number;
}

export interface ReminderItem {
  id: string;
  title: string;
  note: string;
  signature: string;
}

export interface ReminderDeps {
  /** 总开关（对齐 followReminderEnabled）。 */
  isEnabled: () => boolean;
  /** 当前已开启提醒的作品 id 集合。 */
  subscribedIds: () => Set<string>;
  /** 读取当前收藏里「有更新」且已订阅的条目。 */
  pendingItems: () => ReminderItem[];
  /** 触发一次回源检查，返回本次发现更新的条数。 */
  checkUpdates: () => Promise<number>;
  /** 检查后刷新应用状态（让 hasUpdate 生效）。 */
  refreshState: () => Promise<void>;
  /** 送达系统通知；返回是否成功。 */
  notify: (title: string, body: string, tag: string) => Promise<boolean>;
  /** 应用内兜底提示（无系统通知权限时）。 */
  inAppHint: (text: string) => void;
  /** 点击通知后跳转追剧中心。 */
  openFollow: () => void;
}

const CFG_KEY = 'misatv.reminder.config';
const DELIVERED_KEY = 'misatv.reminder.delivered';
const LAST_CHECK_KEY = 'misatv.reminder.lastCheckMs';

export const defaultReminderConfig: ReminderConfig = {
  quietEnabled: true,
  quietStartMinute: 23 * 60,
  quietEndMinute: 7 * 60,
  intervalMinutes: 20,
};

export function loadReminderConfig(): ReminderConfig {
  try {
    const raw = localStorage.getItem(CFG_KEY);
    if (!raw) return { ...defaultReminderConfig };
    const v = JSON.parse(raw) as Partial<ReminderConfig>;
    const clamp = (n: unknown, d: number) => {
      const x = typeof n === 'number' && Number.isFinite(n) ? Math.floor(n) : d;
      return Math.max(0, Math.min(1439, x));
    };
    const interval = typeof v.intervalMinutes === 'number' && Number.isFinite(v.intervalMinutes)
      ? Math.max(5, Math.min(240, Math.floor(v.intervalMinutes)))
      : defaultReminderConfig.intervalMinutes;
    return {
      quietEnabled: typeof v.quietEnabled === 'boolean' ? v.quietEnabled : defaultReminderConfig.quietEnabled,
      quietStartMinute: clamp(v.quietStartMinute, defaultReminderConfig.quietStartMinute),
      quietEndMinute: clamp(v.quietEndMinute, defaultReminderConfig.quietEndMinute),
      intervalMinutes: interval,
    };
  } catch {
    return { ...defaultReminderConfig };
  }
}

export function saveReminderConfig(cfg: ReminderConfig) {
  try { localStorage.setItem(CFG_KEY, JSON.stringify(cfg)); } catch { /* 隐私模式忽略 */ }
}

/** 静默时段判断：支持跨午夜（start > end 时为 [start,24:00)∪[00:00,end)）。 */
export function inQuietHours(cfg: ReminderConfig, now = new Date()): boolean {
  if (!cfg.quietEnabled) return false;
  const minute = now.getHours() * 60 + now.getMinutes();
  const { quietStartMinute: s, quietEndMinute: e } = cfg;
  if (s === e) return false;
  if (s < e) return minute >= s && minute < e;
  return minute >= s || minute < e;
}

/** 已投递记录：key -> 时间戳（毫秒）。 */
function loadDelivered(): Record<string, number> {
  try {
    const raw = localStorage.getItem(DELIVERED_KEY);
    if (!raw) return {};
    const v = JSON.parse(raw);
    return v && typeof v === 'object' && !Array.isArray(v) ? (v as Record<string, number>) : {};
  } catch {
    return {};
  }
}

function saveDelivered(d: Record<string, number>) {
  // 只保留最近 500 条，避免无限增长。
  const entries = Object.entries(d).sort((a, b) => (b[1] || 0) - (a[1] || 0)).slice(0, 500);
  try { localStorage.setItem(DELIVERED_KEY, JSON.stringify(Object.fromEntries(entries))); } catch { /* 忽略 */ }
}

/** 去重键：作品 id + 更新签名（签名变化才重新提醒，对齐上游 episodeToken）。 */
export function reminderKey(item: ReminderItem): string {
  return `${item.id}|${item.signature || ''}`;
}

export interface ReminderRunResult {
  found: number;
  candidates: ReminderItem[];
  delivered: ReminderItem[];
  skippedQuiet: number;
  skippedDuplicate: number;
  hint: string;
}

/** 执行一次检查 + 送达（对齐上游 plan → deliver）。 */
export async function runReminderCheck(deps: ReminderDeps): Promise<ReminderRunResult> {
  const cfg = loadReminderConfig();
  const empty: ReminderRunResult = {
    found: 0, candidates: [], delivered: [], skippedQuiet: 0, skippedDuplicate: 0, hint: '',
  };
  if (!deps.isEnabled()) return { ...empty, hint: '提醒总开关已关闭' };

  const found = await deps.checkUpdates().catch(() => 0);
  await deps.refreshState().catch(() => {});

  const subscribed = deps.subscribedIds();
  const pending = deps.pendingItems().filter((it) => subscribed.has(it.id));
  const delivered = loadDelivered();
  const nowMs = Date.now();

  let skippedDuplicate = 0;
  const candidates: ReminderItem[] = [];
  for (const it of pending) {
    const key = reminderKey(it);
    if (delivered[key]) { skippedDuplicate++; continue; }
    candidates.push(it);
  }

  try { localStorage.setItem(LAST_CHECK_KEY, String(nowMs)); } catch { /* 忽略 */ }

  // 系统通知权限：优先 Windows 原生托盘气泡，其次 Web Notification（对齐上游 permission 分支）。
  let nativeGranted = false;
  try {
    nativeGranted = await systemNotificationSupported() && await systemNotificationPermission();
  } catch { /* 忽略 */ }
  let granted = false;
  try {
    granted = typeof Notification !== 'undefined' && Notification.permission === 'granted';
  } catch { /* 忽略 */ }

  if (candidates.length && inQuietHours(cfg)) {
    return {
      found, candidates, delivered: [], skippedQuiet: candidates.length, skippedDuplicate,
      hint: '静默时段内，提醒将延后到静默结束后送达',
    };
  }

  const sent: ReminderItem[] = [];
  for (const it of candidates) {
    const key = reminderKey(it);
    const title = `《${it.title}》有更新`;
    const body = it.note || '追剧中心查看更新内容';
    let ok = false;
    if (nativeGranted) {
      try { ok = await systemNotificationShow(key, title, body); } catch { ok = false; }
    }
    if (!ok && granted) {
      try {
        const n = new Notification(title, { body, tag: key, icon: '', data: { follow: true } });
        n.onclick = () => { deps.openFollow(); try { n.close(); } catch { /* 忽略 */ } };
        ok = true;
      } catch { ok = false; }
    }
    if (ok) {
      delivered[key] = nowMs;
      sent.push(it);
    }
  }
  // Windows 托盘同时存在多条通知时无法可靠判断点击的是哪一条：
  // 用 __multiple__ 哨兵打开追剧提醒列表，绝不按最后一条猜集数（对齐上游点击路由）。
  if (nativeGranted && sent.length > 1) {
    try {
      await systemNotificationShow(
        '__multiple__',
        `有 ${sent.length} 部追剧有更新`,
        '点击打开追剧提醒列表',
      );
    } catch { /* 忽略 */ }
  }
  if (sent.length) saveDelivered(delivered);

  // 无系统通知权限但有候选：应用内兜底（对齐上游 foregroundOnly 提示）。
  if (!granted && candidates.length) {
    deps.inAppHint(`${candidates.length} 部追剧有更新，去追剧中心查看（开启通知权限可后台提醒）`);
  }

  let hint = '';
  if (!granted && candidates.length) hint = '未授予通知权限，仅显示应用内提示';
  else if (cfg.quietEnabled && inQuietHours(cfg)) hint = '静默时段，无新提醒';
  return {
    found, candidates, delivered: sent, skippedQuiet: 0, skippedDuplicate,
    hint,
  };
}

/** 请求系统通知权限（由设置页「追剧更新提醒」开关打开时调用）。 */
export async function requestNotificationPermission(): Promise<'granted' | 'denied' | 'unsupported'> {
  try {
    if (await systemNotificationSupported()) {
      return await systemNotificationPermission() ? 'granted' : 'denied';
    }
  } catch { /* 回退 Web Notification */ }
  try {
    if (typeof Notification === 'undefined') return 'unsupported';
    if (Notification.permission === 'granted') return 'granted';
    if (Notification.permission === 'denied') return 'denied';
    const r = await Notification.requestPermission();
    return r === 'granted' ? 'granted' : 'denied';
  } catch {
    return 'unsupported';
  }
}

/** 启动定时调度：启动延迟补查一次 + 每 intervalMinutes 检查。返回停止函数。 */
export function startReminderScheduler(deps: ReminderDeps): () => void {
  let timer = 0;
  let bootTimer = 0;
  const tick = () => { void runReminderCheck(deps).catch(() => {}); };

  // 启动 8 秒后补查一次（对齐上游 onAppResumed：不抢首屏，错过更新会补提醒）。
  bootTimer = window.setTimeout(tick, 8000);

  const arm = () => {
    if (timer) window.clearInterval(timer);
    const cfg = loadReminderConfig();
    timer = window.setInterval(tick, Math.max(5, cfg.intervalMinutes) * 60_000);
  };
  arm();

  return () => {
    if (timer) window.clearInterval(timer);
    if (bootTimer) window.clearTimeout(bootTimer);
  };
}
