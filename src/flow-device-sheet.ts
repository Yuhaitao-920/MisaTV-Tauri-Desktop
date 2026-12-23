/**
 * 设备流转面板规则（对齐上游 `ui/pages/player/flow_part.dart`）。
 *
 * 上游实测坑：判据必须是 `active` 而不是 `flowReady` —— 本机只要开过
 * 「接收设备流转」，listenOnly() 早就占住端口，flowReady 恒为真，若据此跳过
 * startFlow() 就永远不会广播 probe，面板一直「搜索中…」。
 */

export interface LanDeviceLike {
  id?: string;
  name: string;
  host: string;
  port: number;
  platform?: string;
  lastSeenAt?: number;
}

export interface FlowManualDevice {
  url: string;
  name: string;
  host: string;
  port: number;
}

export const FLOW_DEFAULT_PORT = 9979;
export const FLOW_ONLINE_WINDOW_MS = 6000;

/** 是否处于「主动寻找」：只有 active 为真才认为在广播 probe。 */
export function flowActiveGate(active: boolean, _flowReady: boolean): boolean {
  return active;
}

/** 设备在线判定：lastSeenAt 6 秒内为在线，否则「刚离线」。 */
export function isFlowDeviceOnline(device: LanDeviceLike, nowMs: number = Date.now()): boolean {
  if (!device.lastSeenAt || device.lastSeenAt <= 0) return true;
  return nowMs - device.lastSeenAt < FLOW_ONLINE_WINDOW_MS;
}

/** 规范化手填地址：只接受 IPv4 / 主机名，默认端口 9979。 */
export function normalizeFlowManualAddress(raw: string): FlowManualDevice | null {
  let text = raw.trim();
  if (!text) return null;
  if (!text.includes('://')) text = `http://${text}`;
  let url: URL;
  try {
    url = new URL(text);
  } catch {
    return null;
  }
  if (!/^https?:$/.test(url.protocol) || !url.hostname) return null;
  const host = url.hostname;
  if (/[\\/\s]/.test(host)) return null;
  const port = url.port ? Number(url.port) : FLOW_DEFAULT_PORT;
  if (!Number.isInteger(port) || port < 1 || port > 65535) return null;
  return { url: `http://${host}:${port}`, name: `${host}:${port}`, host, port };
}

/** 推送成功后退出本机播放，避免两台同时播造成网盘并发限制。 */
export function shouldExitLocalPlayerOnPush(accepted: boolean): boolean {
  return accepted;
}

/** 收起面板时停止一次性广播，不留后台 probe。 */
export function shouldStopFlowOnSheetClose(): boolean {
  return true;
}
