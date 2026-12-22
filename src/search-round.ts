/**
 * 搜索轮次取消（对齐上游 `lib/services/search_round.dart`）。
 *
 * JAR 蜘蛛的 serve host 是单线程顺序执行的：一轮搜索把上百个源一起派发时，
 * 超时后 UI 虽然已经放弃，排在后面的调用仍会继续跑几分钟，把 JVM 和缓存目录
 * 占满。这里为每次搜索分配递增轮次号，新搜索 / 用户取消 / 时间预算到期都会
 * 作废旧轮次；调用方在真正起请求前与回写结果前比对轮次，过期的直接丢弃。
 */

export const DEFAULT_SEARCH_BUDGET_MS = 90_000;

export class SearchCancelledError extends Error {
  constructor(message = '搜索已取消') {
    super(message);
    this.name = 'SearchCancelledError';
  }
}

export function isSearchCancelled(err: unknown): boolean {
  return err instanceof SearchCancelledError
    || (err instanceof Error && err.name === 'SearchCancelledError');
}

export class SearchRound {
  private current = 0;
  private startedAt = 0;
  private cancelled = false;
  private stopped = false;

  /** 开启新一轮搜索并作废旧轮次，返回本次轮次号。 */
  begin(now = Date.now()): number {
    this.current += 1;
    this.startedAt = now;
    this.cancelled = false;
    this.stopped = false;
    return this.current;
  }

  /** 用户取消 / 离开搜索页：作废当前所有在途轮次。 */
  cancel(): void {
    this.current += 1;
    this.cancelled = true;
    this.stopped = false;
    this.startedAt = 0;
  }

  /** 对齐上游 search_page.dart「停止搜索并保留结果」：作废回写但不清空已上屏结果。 */
  stopAndKeepResults(): void {
    if (this.current <= 0) return;
    this.current += 1;
    this.stopped = true;
    this.cancelled = false;
    this.startedAt = 0;
  }

  /** 对齐上游 `cancelActiveRound(generation)`：仅当轮次仍是当前代际时取消。 */
  cancelIfCurrent(round: number): boolean {
    if (round !== this.current || round <= 0) return false;
    this.cancel();
    return true;
  }

  get active(): boolean {
    return !this.cancelled && !this.stopped && this.current > 0;
  }

  get wasStopped(): boolean {
    return this.stopped;
  }

  get token(): number {
    return this.current;
  }

  isCurrent(round: number, now = Date.now(), budgetMs = DEFAULT_SEARCH_BUDGET_MS): boolean {
    if (this.cancelled || this.stopped || round !== this.current || round <= 0) return false;
    if (budgetMs > 0 && this.current > 0 && now - this.startedAt > budgetMs) return false;
    return true;
  }

  /** 过期则抛 SearchCancelledException（对齐上游 SearchCancelledException）。 */
  assertCurrent(round: number, now = Date.now(), budgetMs = DEFAULT_SEARCH_BUDGET_MS): void {
    if (!this.isCurrent(round, now, budgetMs)) throw new SearchCancelledError();
  }
}
