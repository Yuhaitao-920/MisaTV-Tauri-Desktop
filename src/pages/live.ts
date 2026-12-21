import { icons } from '../components/icons';
import type { AppState, LiveChannel } from '../api';
import { escapeHtml } from './home';

/**
 * 直播页：1:1 对齐上游 lib/ui/pages/live_page.dart（_DesktopBody + _ChannelGrid）。
 * - 顶部「直播」标题 + 线路/分组数 + 导出/刷新。
 * - 「直播线路」标签 + 订阅源胶囊（Kimentanm / 综合直播），选中带勾。
 * - 左侧分组竖排（200px，选中淡绿底 + 加粗 + 数量），右侧频道网格。
 * - 频道卡片：48×48 方块首字母 + 频道名 + 「N 条线路」+ 播放箭头。
 */
export interface LiveHandlers {
  onImport: () => void;
  /** 点击频道即播（对齐上游 openLivePlayer）；sourceName 为订阅源显示名（顶栏副标题）。 */
  onPlay: (title: string, url: string, channels: LiveChannel[], sourceName?: string) => void;
  onRefresh?: () => void;
  onExport?: () => void;
  /** 展开订阅源（远程 m3u/txt → 频道列表），对齐上游 liveService.load。 */
  onFetch?: (url: string) => Promise<LiveChannel[]>;
  /** 直播频道收藏（对齐上游 toggleLiveFavorite/isLiveFavorite）。 */
  onToggleFavorite?: (key: string) => Promise<boolean>;
  isFavorite?: (key: string) => boolean;
}

/** 直播频道收藏键（对齐上游 liveChannelKey = `源名|分组|频道名`）。 */
export function liveFavoriteKey(sourceName: string, group: string, channelName: string): string {
  return `${sourceName}|${group}|${channelName}`;
}

/** 按分组归类频道，保持首次出现顺序。 */
function groupChannels(channels: LiveChannel[]): Array<{ name: string; items: LiveChannel[] }> {
  const groups: Array<{ name: string; items: LiveChannel[] }> = [];
  const index = new Map<string, number>();
  for (const c of channels) {
    const name = (c.group || '默认').trim() || '默认';
    let i = index.get(name);
    if (i === undefined) {
      i = groups.length;
      index.set(name, i);
      groups.push({ name, items: [] });
    }
    groups[i].items.push(c);
  }
  return groups;
}

function tileHtml(
  c: LiveChannel,
  all: LiveChannel[],
  sourceName = '',
  favKey = '',
  isFav = false,
): string {
  const first = Array.from(c.name.trim())[0] ?? '?';
  // 同一频道名可能有多条线路（本地订阅里以同名重复出现），统计条数。
  const lineCount = all.filter((x) => x.name === c.name).length;
  return `
    <div class="live-tile" data-live-url="${escapeHtml(c.url)}" data-title="${escapeHtml(c.name)}" data-source-name="${escapeHtml(sourceName)}">
      <button class="live-tile__main" data-live-play>
        <span class="live-tile__logo">${escapeHtml(first)}</span>
        <span class="live-tile__body">
          <span class="live-tile__name">${escapeHtml(c.name)}</span>
          <span class="live-tile__sub">${lineCount} 条线路</span>
        </span>
        <span class="live-tile__play">${icons.play}</span>
      </button>
      <button class="live-tile__fav ${isFav ? 'is-fav' : ''}" data-live-fav="${escapeHtml(favKey)}" title="${isFav ? '取消收藏' : '收藏频道'}">${icons.heart}</button>
    </div>`;
}

/** 渲染直播页骨架；展开后的频道由 bindLive 异步填充到 #live-body。 */
export function renderLive(state: AppState | null): string {
  const sources = state?.liveChannels ?? [];
  const hasConfig = !!state?.siteConfigs?.length || !!state?.sites?.length;

  if (!sources.length) {
    return `
      <div class="page" id="page-live">
        <div class="live-head">
          <div><div class="page-title">直播</div><div class="page-sub">还没有直播订阅</div></div>
          <button class="icon-btn" data-live-import title="导入直播源">${icons.addCircle}</button>
        </div>
        <div class="empty empty--guide">
          <div class="empty__icon">${icons.live}</div>
          <div class="empty__title">还没有直播订阅</div>
          <div class="empty__msg">导入一份包含 lives 的 TVBox 订阅，或直接导入 M3U / TXT 直播源。</div>
          <div class="empty__actions">
            <button class="btn-tonal" data-live-import>${icons.plus} 导入源</button>
          </div>
        </div>
      </div>`;
  }

  return `
    <div class="page page--live" id="page-live">
      <div class="live-head">
        <div>
          <div class="page-title">直播</div>
          <div class="page-sub" id="live-sub">${sources.length} 条线路 · 0 个分组</div>
        </div>
        <button class="icon-btn" data-live-export title="导出当前线路">${icons.download}</button>
        <button class="icon-btn" data-live-refresh title="刷新">${icons.refresh}</button>
      </div>
      ${sources.length > 1 ? `
      <div class="live-source-row">
        <span class="live-source-label">直播线路</span>
        <div class="live-source-chips" id="live-source-chips">
          ${sources.map((s, i) => `<button class="chip chip--source ${i === 0 ? 'is-active' : ''}" data-source="${i}">${i === 0 ? icons.check : ''}<span>${escapeHtml(s.name)}</span></button>`).join('')}
        </div>
      </div>` : ''}
      <div class="live-body" id="live-body">
        <div class="live-loading"><span class="home-loading__spinner"></span>正在解析直播线路…</div>
      </div>
    </div>`;
}

/** 渲染展开后的分组 + 频道网格（对齐上游 _DesktopBody）。 */
function renderBody(body: HTMLElement, channels: LiveChannel[], handlers: LiveHandlers, allSources: LiveChannel[], sourceName = ''): void {
  const groups = groupChannels(channels);
  if (!groups.length) {
    body.innerHTML = `<div class="empty empty--guide"><div class="empty__icon">${icons.live}</div><div class="empty__title">没有解析到频道</div><div class="empty__msg">订阅内容可能为空，或格式暂不支持。</div></div>`;
    return;
  }
  body.innerHTML = `
    <div class="live-desktop">
      <div class="live-sidebar" id="live-sidebar">
        ${groups.map((g, i) => `<button class="live-group ${i === 0 ? 'is-active' : ''}" data-group="${i}"><span class="live-group__name">${escapeHtml(g.name)}</span><span class="live-group__count">${g.items.length}</span></button>`).join('')}
      </div>
      <div class="live-grid-wrap">
        ${groups.map((g, i) => `<div class="live-grid" data-grid="${i}" style="display:${i === 0 ? 'grid' : 'none'}">${g.items.map((c) => {
          const favKey = liveFavoriteKey(sourceName, g.name, c.name);
          return tileHtml(c, allSources, sourceName, favKey, handlers.isFavorite?.(favKey) ?? false);
        }).join('')}</div>`).join('')}
      </div>
    </div>`;

  // 分组切换
  body.querySelectorAll<HTMLButtonElement>('[data-group]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const g = btn.dataset.group;
      body.querySelectorAll('[data-group]').forEach((b) => b.classList.remove('is-active'));
      btn.classList.add('is-active');
      body.querySelectorAll<HTMLElement>('[data-grid]').forEach((grid) => {
        grid.style.display = grid.dataset.grid === g ? 'grid' : 'none';
      });
    });
  });
  // 频道播放（点主体，不触发收藏按钮）
  body.querySelectorAll<HTMLElement>('[data-live-url]').forEach((tile) => {
    tile.querySelector<HTMLElement>('[data-live-play]')?.addEventListener('click', () =>
      handlers.onPlay(tile.dataset.title ?? '', tile.dataset.liveUrl ?? '', channels, tile.dataset.sourceName ?? ''),
    );
  });
  // 频道收藏切换（对齐上游 onFavorite）
  body.querySelectorAll<HTMLButtonElement>('[data-live-fav]').forEach((btn) => {
    btn.addEventListener('click', async (e) => {
      e.stopPropagation();
      if (!handlers.onToggleFavorite) return;
      const key = btn.dataset.liveFav ?? '';
      const added = await handlers.onToggleFavorite(key);
      btn.classList.toggle('is-fav', added);
      btn.title = added ? '取消收藏' : '收藏频道';
    });
  });
}

export function bindLive(
  root: HTMLElement,
  handlers: LiveHandlers,
  state: AppState | null,
) {
  root.querySelector('[data-live-import]')?.addEventListener('click', handlers.onImport);
  root.querySelector('[data-live-refresh]')?.addEventListener('click', () => handlers.onRefresh?.());
  root.querySelector('[data-live-export]')?.addEventListener('click', () => handlers.onExport?.());

  const sources = state?.liveChannels ?? [];
  if (!sources.length) return;

  const body = root.querySelector<HTMLElement>('#live-body');
  const sub = root.querySelector<HTMLElement>('#live-sub');
  if (!body) return;

  let currentChannels: LiveChannel[] = [];

  const load = async (index: number) => {
    const source = sources[index];
    if (!source) return;
    body.innerHTML = `<div class="live-loading"><span class="home-loading__spinner"></span>正在解析「${escapeHtml(source.name)}」…</div>`;
    let channels: LiveChannel[] = [];
    try {
      if (handlers.onFetch) {
        channels = await handlers.onFetch(source.url);
      }
    } catch {
      channels = [];
    }
    if (!channels.length) {
      // 展开失败：回退为「把订阅源本身当作单频道」展示，仍可点播。
      channels = [{ name: source.name, url: source.url, group: '' }];
    }
    currentChannels = channels;
    const groups = groupChannels(channels);
    if (sub) sub.textContent = `${sources.length} 条线路 · ${groups.length} 个分组`;
    renderBody(body, channels, handlers, channels, source.name);
  };

  // 订阅源切换
  root.querySelectorAll<HTMLButtonElement>('[data-source]').forEach((btn) => {
    btn.addEventListener('click', () => {
      root.querySelectorAll('[data-source]').forEach((b) => {
        b.classList.remove('is-active');
        b.innerHTML = `<span>${escapeHtml(sources[Number((b as HTMLButtonElement).dataset.source)]?.name ?? '')}</span>`;
      });
      btn.classList.add('is-active');
      btn.innerHTML = `${icons.check}<span>${escapeHtml(sources[Number(btn.dataset.source)]?.name ?? '')}</span>`;
      void load(Number(btn.dataset.source));
    });
  });

  // 首条订阅源默认展开
  void load(0);
}
