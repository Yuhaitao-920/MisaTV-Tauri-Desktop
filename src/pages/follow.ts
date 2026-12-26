/**
 * 追剧中心 + 家庭档案 + 观看统计 + 线路管理（对齐上游 1.7.0）。
 *
 * 参照上游：
 * - lib/services/follow_center/*（追剧列表/分组/日历/逐集标记）
 * - lib/services/follow_reminders/*（更新提醒）
 * - lib/services/family_profiles/family_profile_models.dart（成员档案）
 * - lib/services/viewing_stats/viewing_stats.dart（年度报告）
 * - lib/services/matching/source_ranking.dart（线路评分/屏蔽）
 * - lib/services/diagnostics/play_diagnosis.dart（播放诊断）
 *
 * 所有状态持久化在 AppState（Rust JSON），本模块只渲染与发出事件。
 */
import { icons } from '../components/icons';
import type {
  AppState, ViewerProfile, ViewingEvent, Bookmark,
} from '../api';
import { memberHistory, memberFavorites, favoriteDisplayName } from '../api';
import { v348UpstreamDiagnosisFpsSuffix } from '../v348-immersive-logic';
import {
  decideContinueTarget, buildViewingCalendar, viewingYears, summarizeViewingYear,
  type RuleEpisode, type ContinueTarget, type ContinueSummary,
} from '../follow-rules';
import { followEpisodeOrder, followEpisodeRowState } from '../follow-panels';

/** 追剧状态（对齐上游 FollowStatus）。 */
export type FollowStatus = 'wantToWatch' | 'watching' | 'completed';

export type FollowView = 'works' | 'calendar' | 'members' | 'stats' | 'lines' | 'diagnosis' | 'bookmarks';

export interface FollowHandlers {
  onView: (view: FollowView) => void;
  /** 播放/续播。extra 存在时直达指定集并从 startSec 续播（对齐上游 continueTarget）。 */
  onPlay: (id: string, title: string, extra?: {
    episodeKey: string; episodeIndex: number; startSec: number;
    episodeName?: string; episodeNumber?: number;
  }) => void;
  onToggleWatched: (workId: string, epId: string) => void;
  onToggleReminder: (workId: string) => void;
  onSetGroup: (workId: string, group: string) => void;
  onSwitchMember: (id: string) => void;
  onAddMember: () => void;
  onEditMember: (id: string) => void;
  onToggleBlockSource: (key: string) => void;
  onToggleBlockLine: (key: string) => void;
  onSetQuality: (v: string) => void;
  onDeleteBookmark: (id: string) => void;
  onJumpBookmark: (b: Bookmark) => void;
  onRunDiagnosis: () => void;
  /** 检查收藏更新（对齐上游 favorites_page 检查更新按钮）。 */
  onCheckUpdates?: () => void;
  /** 编辑收藏标题/备注（对齐上游 updateFavorite）。 */
  onEditFavorite?: (id: string, title: string, note: string) => void;
  /** 打开收藏：先清「有更新」标记再进详情（对齐上游 markFavoriteSeen）。 */
  onOpenFavorite?: (id: string, title: string) => void;
  /** 收藏检查中（显示进度）。 */
  favoriteChecking?: boolean;
  /** 追剧提醒设置（静默时段 / 检查间隔 / 通知权限，对齐上游 FollowReminderScopeSettings）。 */
  onReminderSettings?: () => void;
  /** 家长许可集合管理（对齐上游 FamilyAllowanceBook）。 */
  onFamilyAllowances?: () => void;
  /** 切换追剧状态（想看/在看/已看完，对齐上游 FollowStatus）。 */
  onSetStatus?: (workId: string, status: FollowStatus) => void;
  /** 标记作品已完结/未完结（对齐上游 FollowWork.ended）。 */
  onToggleEnded?: (workId: string) => void;
  /** 日历周切换（相对偏移：上一周 -1 / 本周 0 / 下一周 +1 的基准）。 */
  onCalWeek?: (delta: number) => void;
  /** 观看统计年份选择（对齐上游 ViewingStats.years）。 */
  onStatsYear?: (year: number) => void;
  /** 追片中心：搜索作品 / 片单 / 新建分组 / 重命名分组 / 全选当前 / 批量标为已看未看。 */
  onSearchWorks?: () => void;
  onOpenWatchlist?: () => void;
  onNewGroup?: () => void;
  onRenameGroup?: (group: string) => void;
  onMoveGroup?: (group: string) => void;
  onSelectAll?: () => void;
  onMarkAllWatched?: (workId: string, watched: boolean) => void;
}

function esc(s: string): string {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

const VIEWS: Array<{ key: FollowView; label: string; icon: keyof typeof icons }> = [
  { key: 'works', label: '追剧', icon: 'library' },
  { key: 'calendar', label: '日历', icon: 'timer' },
  { key: 'bookmarks', label: '书签', icon: 'pin' },
  { key: 'lines', label: '线路', icon: 'dns' },
  { key: 'diagnosis', label: '诊断', icon: 'monitorHeart' },
  { key: 'members', label: '成员', icon: 'group' },
  { key: 'stats', label: '统计', icon: 'analytics' },
];

/** 从收藏构建追剧作品快照（对齐上游 follow center host：从 favorites + history 合成）。 */
export interface FollowWorkView {
  id: string;
  title: string;
  cover?: string;
  hasUpdate: boolean;
  updateNote?: string;
  note?: string;
  sourceKey?: string;
  reminder: boolean;
  group: string;
  /** 追剧状态（对齐上游 FollowStatus；空=按观看证据推断）。 */
  status: FollowStatus | '';
  /** 是否判定完结（上游 FollowWork.ended）。 */
  ended: boolean;
  episodes: Array<{ id: string; label: string; watched: boolean; progress: number }>;
  /** 续播目标决策（对齐上游 summarizeFollowWork.target）。 */
  continue: ContinueSummary;
}

export function buildFollowWorks(state: AppState | null): FollowWorkView[] {
  const favorites = memberFavorites(state);
  const history = memberHistory(state);
  const watched = state?.followWatched ?? {};
  const statusMap = state?.followStatus ?? {};
  return favorites.map((f) => {
    // 同作品的历史记录（按 id 前缀匹配，上游用 trusted episode identity；桌面端用 id 关联）。
    const hist = history.filter((h) => h.id === f.id || h.id.startsWith(`${f.id}$`) || h.id.startsWith(`${f.id}#`));
    const eps = hist.map((h) => ({
      id: h.id,
      label: h.title.includes('第') ? (h.title.split('第').pop() ?? h.title) : (h.title || '正片'),
      // 追剧中心写入的是「作品ID|集ID」复合键；兼容旧存档里直接用集ID的格式。
      watched: watched[`${f.id}|${h.id}`] ?? watched[h.id] ?? (h.progress > 0.9),
      progress: h.progress,
    }));
    // 续播决策：把历史归一化成上游 FollowEpisode，按集号/进度/时间决策（对齐 follow_episode_rules）。
    const rules: RuleEpisode[] = hist.map((h) => ({
      key: h.id,
      label: h.title.includes('第') ? (h.title.split('第').pop() ?? h.title) : (h.title || '正片'),
      order: h.episodeIndex,
      watched: watched[`${f.id}|${h.id}`] ?? watched[h.id] ?? (h.progress > 0.9),
      positionMs: h.positionMs,
      durationMs: h.durationMs,
      available: true,
      lastPlayedAt: h.updatedAt,
    }));
    const ended = statusMap[`${f.id}:ended`] === '1';
    return {
      id: f.id,
      title: favoriteDisplayName(f),
      cover: f.cover,
      hasUpdate: f.hasUpdate ?? false,
      updateNote: f.updateNote,
      note: f.note,
      sourceKey: f.sourceKey,
      reminder: state?.followReminders?.[f.id] ?? false,
      group: state?.followGroups?.[f.id] ?? '',
      status: (statusMap[f.id] as FollowStatus | undefined) ?? '',
      ended,
      episodes: eps,
      continue: decideContinueTarget(rules, { ended }),
    };
  });
}

export function renderFollow(state: AppState | null, view: FollowView, checking = false, calendarWeek = 0, statYear = 0): string {
  return `
    <div class="page follow-page" id="page-follow">
      <div class="follow-head">
        <div class="follow-title">追剧中心</div>
        <div class="follow-tabs">
          ${VIEWS.map((v) => `<button class="follow-tab ${view === v.key ? 'is-active' : ''}" data-follow-view="${v.key}">${icons[v.icon]}<span>${v.label}</span></button>`).join('')}
        </div>
      </div>
      <div class="follow-body">${renderView(state, view, checking, calendarWeek, statYear)}</div>
    </div>`;
}

function renderView(state: AppState | null, view: FollowView, checking: boolean, calendarWeek: number, statYear: number): string {
  switch (view) {
    case 'works': return renderWorks(state, checking);
    case 'calendar': return renderCalendar(state, calendarWeek);
    case 'bookmarks': return renderBookmarks(state);
    case 'lines': return renderLines(state);
    case 'diagnosis': return renderDiagnosis(state);
    case 'members': return renderMembers(state);
    case 'stats': return renderStats(state, statYear);
  }
}

function renderWorks(state: AppState | null, checking: boolean): string {
  const works = buildFollowWorks(state);
  const updateCount = works.filter((w) => w.hasUpdate).length;
  const head = `<div class="follow-works-head">
    <div class="follow-works-summary">${works.length} 部${updateCount > 0 ? ` · <b>${updateCount} 部有更新</b>` : ''}</div>
    <span class="follow-head-actions">
      <button class="follow-btn" data-follow-search>${icons.search} 搜索作品</button>
      <button class="follow-btn" data-follow-watchlist>${icons.favorite} 片单</button>
      <button class="follow-btn" data-follow-new-group>${icons.addCircle} 新建分组</button>
      <button class="follow-btn" data-follow-select-all>${icons.list} 全选当前</button>
      <button class="follow-btn" data-fav-check ${checking ? 'disabled' : ''}>${icons.refresh} ${checking ? '检查中…' : '检查更新'}</button>
    </span>
  </div>
  <details class="follow-prefs" data-upstream-key="follow-prefs" style="margin:0 0 10px;font-size:12px;opacity:.85">
    <summary style="cursor:pointer">追剧偏好（自动标记 / 自动归档 / 关闭密码）</summary>
    <div style="display:flex;gap:14px;align-items:center;flex-wrap:wrap;padding:8px 2px">
      <label data-upstream-key="follow-pref-automark"><input type="checkbox" data-follow-pref="preferences.autoMarkWatched" ${localStorage.getItem('preferences.autoMarkWatched') === '1' ? 'checked' : ''} /> 自动标为已看</label>
      <label data-upstream-key="follow-pref-autoarchive"><input type="checkbox" data-follow-pref="preferences.autoArchiveEnded" ${localStorage.getItem('preferences.autoArchiveEnded') === '1' ? 'checked' : ''} /> 自动归档已完结</label>
      <label data-upstream-key="follow-prefs-close">关闭密码 <input type="password" data-follow-pref="follow-prefs-close" placeholder="可选" style="width:120px" /></label>
      <span class="muted" data-follow-pref-state></span>
    </div>
  </details>`;
  if (!works.length) {
    return head + `<div class="sub-empty"><div class="sub-empty__icon">${icons.library}</div>
      <div class="sub-empty__title">还没有追剧</div>
      <div class="sub-empty__msg">在详情页点收藏，作品会自动进入追剧中心</div></div>`;
  }
  // 按分组聚合（对齐上游 follow group）。
  const groups = new Map<string, FollowWorkView[]>();
  for (const w of works) {
    const g = w.group || '未分组';
    if (!groups.has(g)) groups.set(g, []);
    groups.get(g)!.push(w);
  }
  return head + `<div class="follow-works">${[...groups.entries()].map(([g, list]) => `
    <div class="follow-group">
      <div class="follow-group__title">${esc(g)}<small>${list.length} 部</small>
        <span class="follow-group__ops">
          <button class="follow-btn" data-rename-group="${esc(g)}" title="重命名分组">重命名</button>
          <button class="follow-btn" data-move-group="${esc(g)}" title="把本组作品移动到其他分组">移动到…</button>
        </span>
      </div>
      <div class="follow-grid">${list.map((w) => {
        const done = w.episodes.filter((e) => e.watched).length;
        const all = w.episodes.length;
        const badge = w.hasUpdate ? `<span class="follow-card__badge">有更新</span>` : '';
        // 对齐上游：有更新时备注显示更新提示，否则显示用户备注/原始备注。
        const note = w.hasUpdate && w.updateNote ? w.updateNote : (w.note ?? '');
        const t = w.continue.target;
        // 状态徽标（对齐上游 FollowStatus）。
        const st = w.status || (t.isFinished ? 'completed' : (done > 0 ? 'watching' : 'wantToWatch'));
        const stLabel = st === 'completed' ? '已看完' : st === 'watching' ? '在看' : '想看';
        // 续播目标：可打开时把目标集 key 与起点随按钮带上，供 main.ts 直达续播。
        const playData = t.canOpen
          ? `data-follow-play="${esc(w.id)}" data-play-ep="${esc(t.episodeKey ?? '')}" data-play-idx="${t.episodeIndex ?? -1}" data-play-start="${Math.round(t.startMs / 1000)}" data-play-name="${esc(t.episodeName ?? '')}" data-play-num="${t.episodeNumber ?? -1}"`
          : `data-follow-play="${esc(w.id)}"`;
        return `<div class="follow-card" data-follow-work="${esc(w.id)}">
          <div class="follow-card__cover">${w.cover ? `<img src="${esc(w.cover)}" alt="" loading="lazy">` : `<span>${icons.favorite}</span>`}${badge}<span class="follow-card__status follow-card__status--${st}">${stLabel}</span></div>
          <div class="follow-card__body">
            <div class="follow-card__title">${esc(w.title)}</div>
            <div class="follow-card__meta">${all ? `已看 ${done}/${all} 集` : '暂无观看记录'}${note ? ` · ${esc(note)}` : ''}${t.canOpen && t.episodeName ? ` · 可看至 ${esc(t.episodeName)}` : ''}</div>
            <div class="follow-card__continue">${icons.play} ${esc(t.message)}</div>
            <div class="follow-card__eps">${followEpisodeOrder(w.episodes.map((e) => ({
              id: e.id, label: e.label, watched: e.watched,
              order: /S?\d*E(\d+)/i.exec(e.label) ? Number(/S?\d*E(\d+)/i.exec(e.label)![1]) : null,
              scheduleTrust: 'none', playable: true,
            }))).slice(0, 12).map((e) => {
              const row = followEpisodeRowState(e, false);
              return `<button class="ep-chip ${e.watched ? 'is-watched' : ''} ${row.tone === 'new' ? 'is-new' : ''}" data-toggle-watched="${esc(w.id)}|${esc(e.id)}" title="${esc(e.label)} · ${row.label}">${esc(e.label)}</button>`;
            }).join('')}</div>
            <div class="follow-card__actions">
              <button class="follow-btn" data-set-status="${esc(w.id)}" title="切换追剧状态">${icons.tune} ${stLabel}</button>
              <button class="follow-btn" data-toggle-ended="${esc(w.id)}" title="标记作品已完结/未完结">${w.ended ? '✓已完结' : '完结?'}</button>
              <button class="follow-btn ${w.reminder ? 'is-on' : ''}" data-toggle-reminder="${esc(w.id)}">${icons.timer} ${w.reminder ? '已提醒' : '提醒'}</button>
              <button class="follow-btn" data-set-group="${esc(w.id)}">${icons.folder} 分组</button>
              <button class="follow-btn" data-mark-all-watched="${esc(w.id)}" data-watched="${done >= all && all > 0 ? '0' : '1'}" title="批量把本作品剧集标为已看/未看">${done >= all && all > 0 ? '标为未看' : '标为已看'}</button>
              ${g !== '未分组' ? `<button class="follow-btn" data-remove-group="${esc(w.id)}" title="只移出自定义分组，追剧状态不变">移出分组</button>` : ''}
              <button class="follow-btn" data-edit-fav="${esc(w.id)}" data-edit-title="${esc(w.title)}" data-edit-note="${esc(w.note ?? '')}" title="编辑标题/备注">${icons.tune} 编辑</button>
              <button class="follow-btn follow-btn--play" ${playData}>${icons.play} ${t.canOpen ? '续播' : '播放'}</button>
            </div>
          </div>
        </div>`;
      }).join('')}</div>
    </div>`).join('')}</div>`;
}

function renderCalendar(state: AppState | null, weekOffset: number): string {
  // 真实周历：由观看事件按本地日期分桶（对齐上游 follow_calendar，桌面端用真实事件替代排期）。
  const events = (state?.viewingEvents ?? [])
    .filter((e) => !e.incognito && e.activeMs > 0)
    .map((e) => ({ workId: e.workId, workTitle: e.workTitle, startedAtMs: e.startedAtMs, activeMs: e.activeMs }));
  const cal = buildViewingCalendar(events, weekOffset);
  const works = buildFollowWorks(state).filter((w) => w.reminder);
  const weekLabel = `${cal.weekStartKey} ~ ${cal.weekEndKey}`;
  return `<div class="follow-calendar">
    <div class="follow-section-title">观看日历<small>${weekLabel} · 真实观看记录</small>
      <span class="cal-nav">
        <button class="follow-btn" data-cal-week="-1" title="上周">‹</button>
        <button class="follow-btn" data-cal-week="0" title="今日更新">今天</button>
        <button class="follow-btn" data-cal-week="1" title="下周">›</button>
      </span>
      <button class="follow-btn" data-reminder-settings style="float:right">${icons.timer} 提醒设置</button>
    </div>
    <div class="cal-metrics">
      <span class="cal-metric"><b>${works.filter((w) => w.hasUpdate).length}</b> 今日更新</span>
      <span class="cal-metric"><b>${works.filter((w) => w.hasUpdate && !state?.followWatched?.[w.id]).length}</b> 更新未看</span>
      <span class="cal-metric"><b>${works.filter((w) => w.reminder).length}</b> 今日预计</span>
    </div>
    <div class="cal-grid">${cal.days.map((d) => `
      <div class="cal-day ${d.isToday ? 'is-today' : ''}">
        <div class="cal-day__date">${d.month}/${d.day}</div>
        <div class="cal-day__wd">${['日','一','二','三','四','五','六'][d.weekday]}</div>
        <div class="cal-day__ms">${d.activeMs > 0 ? fmtHours(d.activeMs) : ''}</div>
        <div class="cal-day__dots">${d.entries.slice(0, 5).map((e) => `<i class="${e.workId === works.find((w) => w.hasUpdate)?.id ? 'is-update' : ''}" title="${esc(e.workTitle || e.workId)}"></i>`).join('')}</div>
      </div>`).join('')}</div>
    <div class="cal-week-summary">本周观看 ${cal.days.filter((d) => d.activeMs > 0).length} 天 · ${fmtHours(cal.weekActiveMs)} · ${cal.weekEventCount} 次播放</div>
    <div class="follow-section-title">提醒列表<small>${works.length} 部已开启更新提醒 · ${works.filter((w) => w.hasUpdate).length} 部有更新</small></div>
    ${works.length ? `<div class="reminder-list">${works.map((w) => `
      <div class="reminder-row">
        <span class="reminder-row__title">${esc(w.title)}${w.hasUpdate ? ' <span class="follow-card__badge">更新</span>' : ''}</span>
        <button class="follow-btn is-on" data-toggle-reminder="${esc(w.id)}">${icons.timer} 提醒中</button>
      </div>`).join('')}</div>` : `<div class="sub-empty"><div class="sub-empty__icon">${icons.timer}</div>
      <div class="sub-empty__title">没有开启提醒的追剧</div>
      <div class="sub-empty__msg">在「追剧」里给作品点「提醒」即可加入日历</div></div>`}
  </div>`;
}

function renderBookmarks(state: AppState | null): string {
  const list = state?.bookmarks ?? [];
  if (!list.length) {
    return `<div class="sub-empty"><div class="sub-empty__icon">${icons.pin}</div>
      <div class="sub-empty__title">还没有书签</div>
      <div class="sub-empty__msg">播放时在控制栏点「书签」保存当前画面位置</div></div>`;
  }
  return `<div class="bookmark-list">${list.map((b) => `
    <div class="bookmark-row">
      <div class="bookmark-row__main">
        <div class="bookmark-row__title">${esc(b.title)}</div>
        <div class="bookmark-row__meta">${esc(b.episodeName)} · ${fmtTime(b.positionMs)} ${b.label ? `· ${esc(b.label)}` : ''}</div>
      </div>
      <button class="follow-btn follow-btn--play" data-jump-bookmark="${esc(JSON.stringify(b))}">${icons.play} 跳转</button>
      <button class="follow-btn" data-del-bookmark="${esc(b.id)}" title="删除">${icons.delete}</button>
    </div>`).join('')}</div>`;
}

function renderLines(state: AppState | null): string {
  const q = state?.sourceQuality;
  const sites = state?.siteConfigs ?? [];
  const siteNames = state?.sites ?? [];
  const quality = q?.preferQuality ?? 'auto';
  const blockedSources = q?.blockedSources ?? [];
  const blockedLines = q?.blockedLines ?? [];
  return `<div class="follow-lines">
    <div class="follow-section-title">画质偏好<small>按画质与近期表现选源（对齐上游 QualityPreference）</small></div>
    <div class="quality-choices">
      ${[['auto','自动'],['high1080','优先 1080P'],['uhd4k','优先 4K']].map(([v, l]) => `
        <button class="quality-chip ${quality === v ? 'is-active' : ''}" data-set-quality="${v}">${l}</button>`).join('')}
    </div>
    <div class="follow-section-title">屏蔽的站点<small>${blockedSources.length} 个</small></div>
    ${siteNames.length ? `<div class="block-list">${siteNames.map((k) => {
      const name = (siteNames.find((s) => s === k) ?? k);
      const blocked = blockedSources.includes(k);
      return `<div class="block-row"><span>${esc(name)}</span>
        <button class="follow-btn ${blocked ? 'is-on' : ''}" data-block-source="${esc(k)}">${blocked ? '已屏蔽' : '屏蔽'}</button></div>`;
    }).join('')}</div>` : `<div class="follow-hint">还没有站点，先在「设置 → 内容订阅」导入</div>`}
    <div class="follow-section-title">屏蔽的线路<small>${blockedLines.length} 条</small></div>
    ${blockedLines.length ? `<div class="block-list">${blockedLines.map((k) => `
      <div class="block-row"><span>${esc(k.split('|').pop() ?? k)}</span>
        <button class="follow-btn is-on" data-block-line="${esc(k)}">取消屏蔽</button></div>`).join('')}</div>`
      : `<div class="follow-hint">在详情页线路上点「屏蔽」即可加入</div>`}
  </div>`;
}

function renderDiagnosis(_state: AppState | null): string {
  return `<div class="follow-diagnosis">
    <div class="follow-section-title">本次播放诊断<small>定位黑屏/卡顿的失败环节（对齐上游 play_diagnosis）${v348UpstreamDiagnosisFpsSuffix(typeof (window as unknown as Record<string, unknown>).__misatvRenderFps === 'number' ? (window as unknown as Record<string, unknown>).__misatvRenderFps as number : null)}</small></div>
    <div class="diag-actions"><button class="btn-tonal" data-run-diagnosis>${icons.monitorHeart} 生成诊断报告</button></div>
    <div id="diag-result" class="diag-result">点上方按钮，检查播放器、取流、线路与运行时状态。</div>
  </div>`;
}

function renderMembers(state: AppState | null): string {
  const members = state?.viewerProfiles ?? [];
  const active = state?.activeViewerId || 'viewer-default';
  return `<div class="follow-members">
    <div class="follow-section-title">家庭成员<small>各自保存历史与收藏（对齐上游 ViewerProfile）</small></div>
    <div class="member-grid">${members.map((m) => `
      <div class="member-card ${m.id === active ? 'is-active' : ''}" data-switch-member="${esc(m.id)}">
        <div class="member-avatar">${avatarGlyph(m)}</div>
        <div class="member-name">${esc(m.name)} ${m.child ? '<span class="member-badge">儿童</span>' : ''}</div>
        <div class="member-meta">${m.isDefault ? '默认档案' : `分级 ${m.maxRating}+`} · ${m.allowSearch ? '可搜索' : '禁搜索'} · ${m.allowDownloads ? '可下载' : '禁下载'}</div>
        <button class="follow-btn" data-edit-member="${esc(m.id)}">${icons.tune} 编辑</button>
      </div>`).join('')}</div>
    <div class="follow-members__actions">
      <button class="btn-tonal" data-add-member>${icons.plus} 添加成员</button>
      <button class="btn-ghost" data-family-allowances>${icons.tune} 家长许可</button>
    </div>
  </div>`;
}

function avatarGlyph(m: ViewerProfile): string {
  const map: Record<string, string> = {
    avatar_builtin_default: '🙂', avatar_builtin_star: '⭐', avatar_builtin_cat: '🐱',
    avatar_builtin_leaf: '🍃', avatar_builtin_moon: '🌙', avatar_builtin_bolt: '⚡',
  };
  return map[m.avatarKey] ?? '🙂';
}

function renderStats(state: AppState | null, statYear: number): string {
  // 年度报告按当前家庭成员隔离（对齐上游 ViewingStats，按成员+年份汇总、去重、跨年切片）。
  const memberId = state?.activeViewerId || 'viewer-default';
  const yearEvents = (state?.viewingEvents ?? []).map((e) => ({
    id: e.id, memberId: e.memberId, workId: e.workId, workTitle: e.workTitle,
    startedAtMs: e.startedAtMs, activeMs: e.activeMs,
    utcOffsetMinutes: e.utcOffsetMinutes, incognito: e.incognito,
  }));
  const years = viewingYears(yearEvents, memberId);
  const year = statYear && years.includes(statYear) ? statYear : (years[0] ?? new Date().getFullYear());
  const sum = summarizeViewingYear(yearEvents, memberId, year);
  const yearSwitch = years.length > 1 ? `<span class="cal-nav">${years.map((y) => `
    <button class="follow-btn ${y === year ? 'is-on' : ''}" data-stats-year="${y}">${y}</button>`).join('')}</span>` : '';
  // 日期热力：最多展示全年有观看的日期（按上游 days 分布）。
  const maxDay = Math.max(1, ...sum.days.map((d) => d.activeMs));
  const heat = sum.days.length ? `<div class="stat-heat">${sum.days.map((d) => {
    const lvl = d.activeMs / maxDay;
    const cls = lvl > 0.66 ? 'l3' : lvl > 0.33 ? 'l2' : lvl > 0 ? 'l1' : 'l0';
    return `<span class="stat-heat__cell ${cls}" title="${d.dateKey} · ${fmtHours(d.activeMs)}"></span>`;
  }).join('')}</div>` : '';
  return `<div class="follow-stats">
    <div class="follow-section-title">${year} 年度报告<small>基于本机观看事件 · 按 id 去重 · 不含无痕记录</small>${yearSwitch}</div>
    <div class="stat-cards">
      <div class="stat-card"><div class="stat-card__num">${fmtHours(sum.totalMs)}</div><div class="stat-card__label">累计观看</div></div>
      <div class="stat-card"><div class="stat-card__num">${sum.activeDays}</div><div class="stat-card__label">观看天数</div></div>
      <div class="stat-card"><div class="stat-card__num">${sum.workCount}</div><div class="stat-card__label">观看作品</div></div>
      <div class="stat-card"><div class="stat-card__num">${yearEvents.filter((e) => !e.incognito && e.activeMs > 0 && e.memberId === memberId && new Date(e.startedAtMs + (e.utcOffsetMinutes ?? 480) * 60000).getUTCFullYear() === year).length}</div><div class="stat-card__label">观看次数</div></div>
    </div>
    <div class="follow-section-title">观看分布<small>${sum.activeDays} 天 · 颜色深浅表示当天时长</small></div>
    ${heat || '<div class="follow-hint">还没有观看数据，播放后会自动记录</div>'}
    <div class="follow-section-title">最常观看<small>Top 10</small></div>
    ${sum.works.length ? `<div class="rank-list">${sum.works.slice(0, 10).map((w, i) => `
      <div class="rank-row"><span class="rank-row__no">${i + 1}</span>
        <span class="rank-row__title">${esc(w.workTitle || w.workId)}</span>
        <span class="rank-row__ms">${fmtHours(w.activeMs)}</span></div>`).join('')}</div>`
      : `<div class="follow-hint">还没有观看数据，播放后会自动记录</div>`}
  </div>`;
}

function fmtTime(ms: number): string {
  const s = Math.floor(ms / 1000);
  const m = Math.floor(s / 60);
  return `${m}:${String(s % 60).padStart(2, '0')}`;
}
function fmtHours(ms: number): string {
  const h = ms / 3600000;
  return h >= 1 ? `${h.toFixed(1)}h` : `${Math.round(ms / 60000)}m`;
}

export function bindFollow(root: HTMLElement, h: FollowHandlers) {
  root.querySelectorAll<HTMLElement>('[data-follow-view]').forEach((el) =>
    el.addEventListener('click', () => h.onView(el.dataset.followView as FollowView)));
  root.querySelectorAll<HTMLElement>('[data-toggle-watched]').forEach((el) =>
    el.addEventListener('click', () => {
      const [workId, epId] = (el.dataset.toggleWatched ?? '').split('|');
      h.onToggleWatched(workId, epId);
    }));
  root.querySelectorAll<HTMLElement>('[data-toggle-reminder]').forEach((el) =>
    el.addEventListener('click', () => h.onToggleReminder(el.dataset.toggleReminder ?? '')));
  root.querySelector<HTMLElement>('[data-reminder-settings]')?.addEventListener('click', () => h.onReminderSettings?.());
  root.querySelectorAll<HTMLElement>('[data-set-group]').forEach((el) =>
    el.addEventListener('click', () => {
      const id = el.dataset.setGroup ?? '';
      const cur = el.closest('.follow-card')?.querySelector('.follow-card__title')?.textContent ?? '';
      const g = window.prompt('输入分组名称（留空=未分组）', '') ;
      if (g !== null) h.onSetGroup(id, g.trim());
    }));
  root.querySelectorAll<HTMLElement>('[data-follow-play]').forEach((el) =>
    el.addEventListener('click', () => {
      const id = el.dataset.followPlay ?? '';
      const title = el.closest('.follow-card')?.querySelector('.follow-card__title')?.textContent ?? id;
      const epKey = el.dataset.playEp ?? '';
      const extra = epKey
        ? {
          episodeKey: epKey,
          episodeIndex: Number(el.dataset.playIdx ?? -1),
          startSec: Number(el.dataset.playStart ?? 0),
          episodeName: el.dataset.playName || undefined,
          episodeNumber: Number(el.dataset.playNum ?? -1) >= 0 ? Number(el.dataset.playNum) : undefined,
        }
        : undefined;
      // 对齐上游：进详情前先清「有更新」标记（markFavoriteSeen），再打开。
      if (extra) h.onPlay(id, title, extra);
      else if (h.onOpenFavorite) h.onOpenFavorite(id, title);
      else h.onPlay(id, title);
    }));
  root.querySelectorAll<HTMLElement>('[data-set-status]').forEach((el) =>
    el.addEventListener('click', () => {
      const id = el.dataset.setStatus ?? '';
      const st = el.closest('.follow-card')?.querySelector('.follow-card__status')?.textContent ?? '';
      const cur: FollowStatus = st === '已看完' ? 'completed' : st === '在看' ? 'watching' : 'wantToWatch';
      const next: FollowStatus = cur === 'wantToWatch' ? 'watching' : cur === 'watching' ? 'completed' : 'wantToWatch';
      h.onSetStatus?.(id, next);
    }));
  root.querySelectorAll<HTMLElement>('[data-toggle-ended]').forEach((el) =>
    el.addEventListener('click', () => h.onToggleEnded?.(el.dataset.toggleEnded ?? '')));
  root.querySelectorAll<HTMLElement>('[data-cal-week]').forEach((el) =>
    el.addEventListener('click', () => h.onCalWeek?.(Number(el.dataset.calWeek ?? 0))));
  root.querySelectorAll<HTMLElement>('[data-stats-year]').forEach((el) =>
    el.addEventListener('click', () => h.onStatsYear?.(Number(el.dataset.statsYear ?? 0))));
  root.querySelector<HTMLElement>('[data-fav-check]')?.addEventListener('click', () => h.onCheckUpdates?.());
  root.querySelector<HTMLElement>('[data-follow-search]')?.addEventListener('click', () => h.onSearchWorks?.());
  root.querySelector<HTMLElement>('[data-follow-watchlist]')?.addEventListener('click', () => h.onOpenWatchlist?.());
  root.querySelector<HTMLElement>('[data-follow-new-group]')?.addEventListener('click', () => h.onNewGroup?.());
  root.querySelector<HTMLElement>('[data-follow-select-all]')?.addEventListener('click', () => h.onSelectAll?.());
  root.querySelectorAll<HTMLInputElement>('[data-follow-pref]').forEach((input) => {
    input.addEventListener('change', () => {
      const key = input.dataset.followPref || '';
      if (key === 'follow-prefs-close') {
        localStorage.setItem(key, input.value);
      } else {
        localStorage.setItem(key, input.checked ? '1' : '0');
        localStorage.setItem('preferences.updatedAt', String(Date.now()));
      }
      const note = root.querySelector<HTMLElement>('[data-follow-pref-state]');
      if (note) note.textContent = '已保存';
    });
  });
  root.querySelectorAll<HTMLElement>('[data-rename-group]').forEach((el) =>
    el.addEventListener('click', () => h.onRenameGroup?.(el.dataset.renameGroup ?? '')));
  root.querySelectorAll<HTMLElement>('[data-move-group]').forEach((el) =>
    el.addEventListener('click', () => h.onMoveGroup?.(el.dataset.moveGroup ?? '')));
  root.querySelectorAll<HTMLElement>('[data-mark-all-watched]').forEach((el) =>
    el.addEventListener('click', () => h.onMarkAllWatched?.(el.dataset.markAllWatched ?? '', el.dataset.watched === '1')));
  root.querySelectorAll<HTMLElement>('[data-remove-group]').forEach((el) =>
    el.addEventListener('click', () => h.onSetGroup?.(el.dataset.removeGroup ?? '', '')));
  root.querySelectorAll<HTMLElement>('[data-edit-fav]').forEach((el) =>
    el.addEventListener('click', () => {
      const id = el.dataset.editFav ?? '';
      const title = window.prompt('显示标题（留空使用片名）', el.dataset.editTitle ?? '');
      if (title === null) return;
      const note = window.prompt('备注 / 短评', el.dataset.editNote ?? '');
      if (note === null) return;
      h.onEditFavorite?.(id, title.trim(), note.trim());
    }));
  root.querySelectorAll<HTMLElement>('[data-switch-member]').forEach((el) =>
    el.addEventListener('click', (e) => {
      if ((e.target as HTMLElement).closest('[data-edit-member]')) return;
      h.onSwitchMember(el.dataset.switchMember ?? '');
    }));
  root.querySelectorAll<HTMLElement>('[data-edit-member]').forEach((el) =>
    el.addEventListener('click', () => h.onEditMember(el.dataset.editMember ?? '')));
  root.querySelector<HTMLElement>('[data-add-member]')?.addEventListener('click', () => h.onAddMember());
  root.querySelector<HTMLElement>('[data-family-allowances]')?.addEventListener('click', () => h.onFamilyAllowances?.());
  root.querySelectorAll<HTMLElement>('[data-block-source]').forEach((el) =>
    el.addEventListener('click', () => h.onToggleBlockSource(el.dataset.blockSource ?? '')));
  root.querySelectorAll<HTMLElement>('[data-block-line]').forEach((el) =>
    el.addEventListener('click', () => h.onToggleBlockLine(el.dataset.blockLine ?? '')));
  root.querySelectorAll<HTMLElement>('[data-set-quality]').forEach((el) =>
    el.addEventListener('click', () => h.onSetQuality(el.dataset.setQuality ?? 'auto')));
  root.querySelectorAll<HTMLElement>('[data-del-bookmark]').forEach((el) =>
    el.addEventListener('click', () => h.onDeleteBookmark(el.dataset.delBookmark ?? '')));
  root.querySelectorAll<HTMLElement>('[data-jump-bookmark]').forEach((el) =>
    el.addEventListener('click', () => {
      const b = JSON.parse(el.dataset.jumpBookmark ?? '{}') as Bookmark;
      h.onJumpBookmark(b);
    }));
  root.querySelector<HTMLElement>('[data-run-diagnosis]')?.addEventListener('click', () => h.onRunDiagnosis());
}
