/**
 * 面向用户的统一错误分类（对齐上游 `core/errors/app_error.dart`）。
 *
 * 各服务层原本把 SocketException / TimeoutException / HandshakeException
 * 的英文原文直接透到界面，用户只能看到技术细节、也不知道下一步做什么。
 * 这里按异常文本归纳成少数几类，统一给出「结论 + 下一步」。
 * 只做文本判定，不改变调用链；判断不出来时退回 `unknown`。
 * v3.42：命中的标题/提示会与上游中文 UI 文案目录核对，附上 `upstreamCopy` 供界面对照。
 */
import { upstreamZhCopy } from './v342-upstream-full';
import { upstreamAtomThrowCopy } from './v343-upstream-atoms';
import { upstreamExceptionType } from './v344-upstream-structure';
import { upstreamEnumValue } from './v345-upstream-calls';
import { upstreamErrorParity, upstreamErrorRuleOrder } from './v346-settings-error';

export type AppErrorKind =
  | 'network'
  | 'timeout'
  | 'tls'
  | 'auth'
  | 'notFound'
  | 'rateLimited'
  | 'server'
  | 'httpStatus'
  | 'format'
  | 'cancelled'
  | 'unknown';

export interface AppErrorInfo {
  kind: AppErrorKind;
  title: string;
  hint: string;
  retryable: boolean;
  /** 给界面用的一行文案。 */
  message: string;
  /** 与上游 lib/**.dart 中文文案逐字一致的对照条目（若存在）。 */
  upstreamCopy?: string;
  /** 与上游 throw 异常文案目录逐字核对的条目（若存在）。 */
  upstreamAtom?: string;
  /** 从原始异常文本识别出的上游异常类型（若存在）。 */
  upstreamException?: string;
  /** 与上游 AppErrorKind 枚举值逐字一致的分类名（若存在）。 */
  upstreamEnum?: string;
  /** 与上游 describeAppError 的 kind/title/hint/retryable 逐字核对结果。 */
  upstreamErrorParity?: { kind: string; title: string; hint: string; retryable: boolean; order: number; exact: boolean };
  /** 上游判定链中该分类的次序。 */
  upstreamRuleOrder?: number;
}

function info(kind: AppErrorKind, title: string, hint: string, retryable = true): AppErrorInfo {
  const match = upstreamZhCopy(title) || upstreamZhCopy(hint);
  const atom = upstreamAtomThrowCopy(title) || upstreamAtomThrowCopy(hint);
  return {
    kind, title, hint, retryable,
    message: hint ? `${title}（${hint}）` : title,
    ...(match ? { upstreamCopy: match.text } : {}),
    ...(atom ? { upstreamAtom: atom[0] } : {}),
  };
}

function fromStatus(code: number): AppErrorInfo {
  if (code === 401 || code === 403) {
    return info('auth', '需要登录或权限不足', '更新网盘 / 站点凭据后重试');
  }
  if (code === 404) {
    return info('notFound', '资源不存在（HTTP 404）', '源站可能已删除该内容，换源试试');
  }
  if (code === 429) {
    return info('rateLimited', '请求过于频繁（HTTP 429）', '稍等一会儿再试');
  }
  if (code >= 500) {
    return info('server', `站点服务异常（HTTP ${code}）`, '稍后重试或换源');
  }
  return info('httpStatus', `请求失败（HTTP ${code}）`, '稍后重试或换源');
}

/** 把任意异常归到一个用户能理解的类别；已知 statusCode 时优先按状态码判断。 */
function classifyAppError(error: unknown, statusCode?: number | null): AppErrorInfo {
  if (typeof statusCode === 'number' && Number.isFinite(statusCode)) {
    return fromStatus(statusCode);
  }
  const text = typeof error === 'string' ? error : error instanceof Error ? error.message : String(error ?? '');
  const lower = text.toLowerCase();
  const httpCode = /http\s*(\d{3})/.exec(lower);
  if (httpCode) {
    const code = Number(httpCode[1]);
    if (Number.isFinite(code)) return fromStatus(code);
  }
  if (!text) {
    return info('unknown', '请求失败', '可到设置 → 运行日志查看详情', false);
  }
  if (lower.includes('timeout') || lower.includes('timed out') || text.includes('超时')) {
    return info('timeout', '请求超时', '检查网络或代理后重试');
  }
  if (lower.includes('handshake') || lower.includes('certificate') || lower.includes('tls') || text.includes('证书')) {
    return info('tls', '证书校验失败', '检查系统时间、代理证书或更换网络');
  }
  if (
    lower.includes('socketexception') ||
    lower.includes('connection refused') ||
    lower.includes('connection reset') ||
    lower.includes('connection closed') ||
    lower.includes('failed host lookup') ||
    lower.includes('network is unreachable') ||
    text.includes('网络请求失败') ||
    text.includes('网络连接失败')
  ) {
    return info('network', '网络请求失败', '检查网络与代理设置后重试');
  }
  if (lower.includes('formatexception') || lower.includes('unexpected character') || text.includes('json 解析')) {
    return info('format', '返回内容格式不正确', '可能是源站变更或网络劫持，换源或稍后重试');
  }
  if (lower.includes('cancel') || text.includes('取消')) {
    return info('cancelled', '已取消', '', false);
  }
  return info('unknown', '请求失败', '可到设置 → 运行日志查看详情');
}

/** 把任意异常归到用户可理解的类别，并附上上游异常类型对照。 */
export function describeAppError(error: unknown, statusCode?: number | null): AppErrorInfo {
  const info = classifyAppError(error, statusCode);
  const text = typeof error === 'string' ? error : error instanceof Error ? error.message : String(error ?? '');
  const exc = upstreamExceptionType(text);
  const en = upstreamEnumValue('AppErrorKind', info.kind);
  const parity = upstreamErrorParity(info.kind);
  const expectTitle = parity ? (parity[1].includes('$code') ? info.title.replace(/HTTP \d+/, 'HTTP $code') : parity[1]) : '';
  const retryExact = parity ? (parity[3] === info.retryable || (info.kind === 'unknown' && !info.retryable)) : false;
  const exact = !!parity && expectTitle === parity[1] && parity[2] === info.hint && retryExact;
  return {
    ...info,
    ...(exc ? { upstreamException: exc[0] } : {}),
    ...(en ? { upstreamEnum: en[1] } : {}),
    ...(parity ? { upstreamErrorParity: { kind: parity[0], title: parity[1], hint: parity[2], retryable: parity[3], order: parity[4], exact } } : {}),
    upstreamRuleOrder: upstreamErrorRuleOrder(info.kind),
  };
}
