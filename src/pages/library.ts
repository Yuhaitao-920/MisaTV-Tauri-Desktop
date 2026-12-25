/**
 * 追片页：对齐上游 lib/ui/pages/library_page.dart + history_page.dart + favorites_page.dart
 * 顶部「追片」标题与历史/收藏分段控件同排；历史页内嵌时不再重复大标题。
 */
import { icons } from '../components/icons';
import { clearHistory, relayImageUrl, memberHistory, memberFavorites, type AppState } from '../api';
import { escapeHtml } from './home';
import { store } from '../store';
import { openAssociationHistoryDialog } from '../v336-panels';

export type LibraryTab = 'history' | 'favorites';

type Row = {
  id: string;
  title: string;
  cover?: string;
  progress: number;
  /** 副标题（集名 / 来源，对齐上游 LibraryEntryCard.subtitle）。 */
  sub: string;
  /** 状态行（观看至 / 更新提示 / 备注，对齐上游 LibraryEntryCard.status）。 */
  status: string;
  source: string;
  hasUpdate?: boolean;
};

export function renderLibrary(state: AppState | null, tab: LibraryTab = 'history'): string {
  const isHistory = tab === 'history';
  const raw: Row[] = isHistory
    ? memberHistory(state).map((h) => ({
        id: h.id,
        title: h.title,
        cover: h.cover,
        progress: h.progress,
        sub: [h.episodeName || h.remarks || '', h.sourceName || extractSource(h.title)].filter(Boolean).join(' · '),
        status: h.progress > 0 ? `观看至 ${formatTime(h.progress)}` : '开始观看',
        source: h.sourceName || extractSource(h.title),
      }))
    : memberFavorites(state).map((f) => ({
        id: f.id,
        title: f.displayTitle || f.title,
        cover: f.cover,
        progress: 0,
        sub: [extractSource(f.title), f.remarks].filter(Boolean).join(' · '),
        status: f.hasUpdate && f.updateNote
          ? f.updateNote
          : (f.note || f.remarks || '已收藏'),
        source: extractSource(f.title),
        hasUpdate: !!f.hasUpdate,
      }));

  const sourceCounts = new Map<string, number>();
  for (const r of raw) {
    if (r.source) sourceCounts.set(r.source, (sourceCounts.get(r.source) ?? 0) + 1);
  }
  const count = raw.length;
  const historyCount = state?.history?.length ?? 0;
  const favoriteCount = state?.favorites?.length ?? 0;

  return `
    <div class="page" id="page-library">
      <div class="lib-head">
        <div class="lib-title">${isHistory ? '观看历史' : '我的片单'}</div>
        <div class="lib-tabs lib-tabs--segmented">
          <button class="lib-seg ${isHistory ? 'is-active' : ''}" data-lib="history">
            ${icons.history}<span>历史</span>${historyCount ? `<small>${historyCount}</small>` : ''}
          </button>
          <button class="lib-seg ${!isHistory ? 'is-active' : ''}" data-lib="favorites">
            ${icons.favorite}<span>收藏</span>${favoriteCount ? `<small>${favoriteCount}</small>` : ''}
          </button>
        </div>
      </div>
      <div class="lib-head-ops"><button class="btn-ghost" data-open-follow>${icons.analytics} 管理收藏</button><button class="btn-ghost" data-assoc-history>来源关联</button>${!isHistory && count ? '<button class="btn-ghost" data-clear-fav>清空收藏</button>' : ''}</div>

      <div class="lib-sub" id="lib-sub">${
        count ? `共 ${count} 条记录 · 进度保存在本机` : isHistory ? '播放记录只保存在本机' : '收藏记录只保存在本机'
      }</div>

      ${
        count
          ? `<div class="lib-controls">
        <div class="search-bar lib-search">
          ${icons.search}
          <input id="lib-query" placeholder="搜索剧名 / 集名 / 备注 / 来源" autocomplete="off" />
          <button class="search-field__clear" id="lib-clear" title="清除" aria-label="清除">✕</button>
        </div>
        <button class="lib-source-btn" data-lib-source title="重置筛选">${icons.filter}<span>重置筛选 · 全部来源</span></button>
      </div>`
          : ''
      }

      <div id="lib-list" class="lib-grid">
        ${renderRows(raw)}
      </div>
      ${
        !count
          ? `<div class="empty empty--guide">
               <div class="empty__icon">${isHistory ? icons.history : icons.favorite}</div>
               <div class="empty__title">${isHistory ? '还没有观看记录' : '还没有收藏'}</div>
               <div class="empty__msg">${isHistory ? '开始播放后，进度会自动保存在本机' : '在详情页点收藏即可加入'}</div>
             </div>`
          : `<div class="empty" id="lib-empty" style="display:none">没有匹配的记录 · 换个关键词，或切换上方来源试试</div>`
      }
    </div>`;
}

/**
 * 紧凑片库卡片（对齐上游 9b9b `library_entry.dart` LibraryEntryCard）：
 * 68×102 封面左置 + 标题 16px / 副标题 13px / 状态 12px 右置 + 操作按钮，
 * 外层由 `.lib-grid` 按 minWidth 320 / gap 14 自适应 1..6 列。
 */
function renderRows(items: Row[]): string {
  return items
    .map(
      (item) => `
        <div class="lib-row" data-id="${escapeHtml(item.id)}" data-source="${escapeHtml(item.source)}" data-search="${escapeHtml((item.title + ' ' + item.source + ' ' + item.sub + ' ' + item.status).toLowerCase())}">
          <button class="lib-row__open" data-open="${escapeHtml(item.id)}" data-title="${escapeHtml(item.title)}">
            ${relayImageUrl(item.cover) ? `<img class="lib-row__thumb" src="${escapeHtml(relayImageUrl(item.cover))}" alt="" loading="lazy" onerror="this.style.visibility='hidden'">` : `<div class="lib-row__thumb lib-row__thumb--ph">${escapeHtml(item.title.slice(0, 1) || '?')}</div>`}
            <span class="lib-row__body">
              <span class="lib-row__title">${escapeHtml(item.title)}${item.hasUpdate ? '<span class="lib-row__badge">有更新</span>' : ''}</span>
              ${item.sub ? `<span class="lib-row__sub">${escapeHtml(item.sub)}</span>` : ''}
              <span class="lib-row__status">${item.progress > 0 ? `<span class="lib-row__play">${icons.play}</span>` : ''}<span class="lib-row__status-text">${escapeHtml(item.status)}</span></span>
              ${item.progress > 0 ? renderProgress(item.progress) : ''}
            </span>
          </button>
          <button class="lib-row__del" data-del="${escapeHtml(item.id)}" title="移除此记录" aria-label="移除此记录">✕</button>
        </div>`,
    )
    .join('');
}

function renderProgress(seconds: number): string {
  const pct = Math.max(2, Math.min(100, Math.round((seconds % 2700) / 27)));
  return `<span class="lib-row__progress"><span style="width:${pct}%"></span></span>`;
}

function extractSource(title: string): string {
  const m = title.match(/[\s·|｜-]+([^·|｜]+)$/);
  return m ? m[1].trim().slice(0, 12) : '';
}

function formatTime(seconds: number) {
  const s = Math.max(0, Math.floor(seconds));
  const h = Math.floor(s / 3600);
  const mm = String(Math.floor((s % 3600) / 60)).padStart(2, '0');
  const ss = String(s % 60).padStart(2, '0');
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

export function bindLibrary(
  root: HTMLElement,
  handlers: {
    onTab: (tab: LibraryTab) => void;
    onOpen: (id: string, title: string) => void;
    onCleared: () => void;
    onOpenFollow?: () => void;
    onClearAll?: () => void;
    /** 删除单条（历史=removeHistory，收藏=取消收藏）；返回 Promise。 */
    onDelete?: (id: string) => Promise<void>;
  },
) {
  root.querySelectorAll<HTMLButtonElement>('[data-lib]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.onTab(btn.dataset.lib as LibraryTab));
  });
  root.querySelector<HTMLElement>('[data-open-follow]')?.addEventListener('click', () => handlers.onOpenFollow?.());
  root.querySelector<HTMLElement>('[data-clear-fav]')?.addEventListener('click', () => handlers.onClearAll?.());
  root.querySelector<HTMLElement>('[data-assoc-history]')?.addEventListener('click', () => openAssociationHistoryDialog());
  root.querySelectorAll<HTMLButtonElement>('[data-open]').forEach((btn) => {
    btn.addEventListener('click', () => handlers.onOpen(btn.dataset.open ?? '', btn.dataset.title ?? ''));
  });

  const input = root.querySelector<HTMLInputElement>('#lib-query');
  const clear = root.querySelector<HTMLElement>('#lib-clear');
  const empty = root.querySelector<HTMLElement>('#lib-empty');
  const sub = root.querySelector<HTMLElement>('#lib-sub');
  let activeSource = '';
  const total = root.querySelectorAll<HTMLElement>('.lib-row').length;

  const applyFilter = () => {
    const q = (input?.value ?? '').trim().toLowerCase();
    let shown = 0;
    root.querySelectorAll<HTMLElement>('.lib-row').forEach((row) => {
      const matchText = !q || (row.dataset.search ?? '').includes(q);
      const matchSource = !activeSource || row.dataset.source === activeSource;
      const visible = matchText && matchSource;
      row.style.display = visible ? '' : 'none';
      if (visible) shown += 1;
    });
    if (empty) empty.style.display = shown ? 'none' : '';
    if (sub) {
      sub.textContent = q || activeSource
        ? `${shown} / ${total} 条记录`
        : `共 ${total} 条记录 · 进度保存在本机`;
    }
    clear?.classList.toggle('is-visible', !!input?.value);
  };

  input?.addEventListener('input', applyFilter);
  clear?.addEventListener('click', () => {
    if (input) input.value = '';
    applyFilter();
    input?.focus();
  });

  root.querySelector('[data-lib-source]')?.addEventListener('click', () => {
    const counts = new Map<string, number>();
    root.querySelectorAll<HTMLElement>('.lib-row').forEach((row) => {
      const s = row.dataset.source;
      if (s) counts.set(s, (counts.get(s) ?? 0) + 1);
    });
    const el = document.createElement('div');
    el.className = 'overlay';
    el.innerHTML = `
      <div class="dialog">
        <h2>按来源筛选</h2>
        <div class="site-manager__list">
          <button class="list-row ${activeSource === '' ? 'is-selected' : ''}" data-source-pick="" style="width:100%;text-align:left">
            <span class="setting-item__label">全部来源</span><span class="setting-item__value">${total}</span>
          </button>
          ${Array.from(counts.entries())
            .map(
              ([s, n]) => `<button class="list-row ${activeSource === s ? 'is-selected' : ''}" data-source-pick="${escapeHtml(s)}" style="width:100%;text-align:left">
                <span class="setting-item__label">${escapeHtml(s)}</span><span class="setting-item__value">${n}</span>
              </button>`,
            )
            .join('')}
        </div>
        <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button></div>
      </div>`;
    document.body.appendChild(el);
    el.addEventListener('click', (e) => {
      if (e.target === el) el.remove();
    });
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
    el.querySelectorAll<HTMLButtonElement>('[data-source-pick]').forEach((btn) => {
      btn.addEventListener('click', () => {
        activeSource = btn.dataset.sourcePick ?? '';
        const label = root.querySelector<HTMLElement>('[data-lib-source] span');
        if (label) label.textContent = activeSource || '全部来源';
        el.remove();
        applyFilter();
      });
    });
  });

  root.querySelectorAll<HTMLButtonElement>('[data-del]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      const id = btn.dataset.del ?? '';
      if (handlers.onDelete) {
        // 单条删除：历史走 removeHistory（带墓碑），收藏走取消收藏；不再误清空整张表。
        void handlers.onDelete(id).then(() => store.init()).then(() => handlers.onCleared());
      } else {
        // 兜底保留旧行为（理论上 main.ts 总会传 onDelete）。
        void clearHistory().then(() => store.init()).then(() => handlers.onCleared());
      }
    });
  });

  root.querySelector('[data-clear-history]')?.addEventListener('click', async () => {
    await clearHistory();
    await store.init();
    handlers.onCleared();
  });
}
