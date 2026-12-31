import { icons } from '../components/icons';
import { liveCatchupUrl, V361UpstreamAssertionUpgradeOpsHandle, type AppState, type LiveChannel, type Programme } from '../api';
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
  /** 拉取 XMLTV EPG 节目单（对齐上游 epg_service.dart / live_page.dart）。 */
  onEpg?: (channel: LiveChannel) => Promise<Programme[]>;
  /** 是否已配置 EPG 地址（决定频道卡是否显示节目单按钮）。 */
  epgConfigured?: boolean;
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
  showEpg = false,
): string {
  const first = Array.from(c.name.trim())[0] ?? '?';
  // 同一频道名可能有多条线路（本地订阅里以同名重复出现），统计条数。
  const lineCount = all.filter((x) => x.name === c.name).length;
  return `
    <div class="live-tile" data-live-url="${escapeHtml(c.url)}" data-title="${escapeHtml(c.name)}" data-source-name="${escapeHtml(sourceName)}">
      <button class="live-tile__main" data-live-play title="${escapeHtml(c.name)}">
        <span class="live-tile__logo">${escapeHtml(first)}</span>
        <span class="live-tile__body">
          <span class="live-tile__name" title="${escapeHtml(c.name)}">${escapeHtml(c.name)}</span>
          <span class="live-tile__sub" title="${lineCount} 条线路${c.catchupType || c.catchupSource ? ' · 可回看' : ''}">${lineCount} 条线路${c.catchupType || c.catchupSource ? ' · 可回看' : ''}</span>
        </span>
        <span class="live-tile__play">${icons.play}</span>
      </button>
      ${showEpg ? `<button class="live-tile__fav live-tile__epg" data-live-epg="${escapeHtml(c.name)}" title="节目单 / 回看">${icons.history}</button>` : ''}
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

/** XMLTV 时间（20261222080000 +0800 / ISO）→ epoch 毫秒；失败返回 NaN。 */
function parseEpgMs(raw: string): number {
  const s = (raw || '').trim();
  if (!s) return NaN;
  const iso = s.match(/^(\d{4})-(\d{2})-(\d{2})[T ](\d{2}):(\d{2})(?::(\d{2}))?(.*)$/);
  if (iso) {
    const tz = (iso[7] || '').trim().replace(/^([+-]\d{2})(\d{2})$/, '$1:$2');
    return Date.parse(`${iso[1]}-${iso[2]}-${iso[3]}T${iso[4]}:${iso[5]}:${iso[6] || '00'}${tz}`);
  }
  const compact = s.match(/^(\d{4})(\d{2})(\d{2})(\d{2})(\d{2})(\d{2})?(?:\s*([+-]\d{4}))?$/);
  if (compact) {
    const tz = compact[7] ? `${compact[7].slice(0, 3)}:${compact[7].slice(3)}` : '';
    return Date.parse(`${compact[1]}-${compact[2]}-${compact[3]}T${compact[4]}:${compact[5]}:${compact[6] || '00'}${tz}`);
  }
  return Date.parse(s);
}

function fmtEpgTime(ms: number): string {
  if (!Number.isFinite(ms)) return '--:--';
  const d = new Date(ms);
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
}

/** 节目单 / 回看弹窗（对齐上游 live_page.dart 的 EPG 面板与 catchup）。 */
function openEpgDialog(
  channel: LiveChannel,
  channels: LiveChannel[],
  handlers: LiveHandlers,
  sourceName: string,
): void {
  const overlay = document.createElement('div');
  overlay.className = 'overlay';
  overlay.innerHTML = `<div class="dialog dialog--wide">
    <h2>${escapeHtml(channel.name)} · 节目单<small>${channel.catchupType || channel.catchupSource ? '支持回看' : '仅查看 EPG'}</small></h2>
    <div id="epg-body" class="set-hint">正在加载节目单…</div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>
  </div>`;
  document.body.appendChild(overlay);
  overlay.addEventListener('click', (e) => { if (e.target === overlay) overlay.remove(); });
  overlay.querySelector('[data-close]')?.addEventListener('click', () => overlay.remove());
  const resultEl = overlay.querySelector<HTMLElement>('#epg-body')!;

  const paint = (items: Array<{ title: string; startMs: number; endMs: number; desc: string }>, msg = '') => {
    if (!items.length) {
      resultEl.innerHTML = `<div class="empty">${escapeHtml(msg || '暂无今日节目')}</div>`;
      return;
    }
    const now = Date.now();
    resultEl.innerHTML = items.map((p) => `
      <div class="setting-item" data-epg-play="${p.startMs}" data-epg-end="${p.endMs}">
        <span class="setting-item__label">${fmtEpgTime(p.startMs)} – ${fmtEpgTime(p.endMs)}　${escapeHtml(p.title)}<small>${escapeHtml(p.desc || '')}</small></span>
        <span class="setting-item__value">${p.startMs < now && (channel.catchupType || channel.catchupSource) ? '回看 ›' : ''}</span>
      </div>`).join('');
    resultEl.querySelectorAll<HTMLElement>('[data-epg-play]').forEach((el) =>
      el.addEventListener('click', async () => {
        const startMs = Number(el.dataset.epgPlay);
        const endMs = Number(el.dataset.epgEnd);
        if (startMs >= Date.now() || !(channel.catchupType || channel.catchupSource)) return;
        try {
          const res = await liveCatchupUrl(
            channel.url,
            channel.catchupSource || '',
            channel.catchupType || '',
            startMs,
            endMs,
          );
          if (!res) { resultEl.innerHTML = '<div class="empty">该频道未提供可识别的回看地址</div>'; return; }
          overlay.remove();
          handlers.onPlay(`${channel.name} · 回看`, res.url, channels, sourceName);
        } catch (e) {
          resultEl.innerHTML = `<div class="empty">回看地址生成失败：${escapeHtml(String(e))}</div>`;
        }
      }));
  };

  void (async () => {
    if (!handlers.onEpg) {
      paint([], 'EPG 未配置');
      return;
    }
    try {
      const list = await handlers.onEpg(channel);
      const now = Date.now();
      const items = list
        .map((p) => {
          const startMs = parseEpgMs(p.start);
          const endMs = parseEpgMs(p.stop);
          return { title: p.title, desc: p.desc, startMs, endMs };
        })
        .filter((p) => Number.isFinite(p.startMs) && Number.isFinite(p.endMs) && p.endMs > p.startMs)
        // 展示以当前时刻为中心前后各 12 小时的节目，按时间升序
        .filter((p) => p.endMs > now - 12 * 3600_000 && p.startMs < now + 12 * 3600_000)
        .sort((a, b) => a.startMs - b.startMs)
        .slice(0, 40);
      paint(items, '没有匹配到该频道的节目；可在功能页检查 EPG 地址');
    } catch (e) {
      paint([], `EPG 加载失败：${String(e)}`);
    }
  })();
}

/**
 * 真实消费点：按上游 `channelGridColumns` 的 `ceil(width/(170+8))` 实时计算换台网格列数。
 * 由 Rust 后端 1:1 计算，替换原先固定 2/3 列的 CSS 媒体查询，窗口变化时重算。
 */
function applyLiveChannelGrid(body: HTMLElement): void {
  const wrap = body.querySelector<HTMLElement>('.live-grid-wrap');
  if (!wrap) return;
  const apply = async () => {
    const width = wrap.clientWidth || 960;
    try {
      const r = await V361UpstreamAssertionUpgradeOpsHandle({
        op: 'gridGeometry', gridWidth: width, maxCrossAxisExtent: 256, crossAxisSpacing: 10,
      });
      const cols = Number(r.columns ?? 2);
      body.querySelectorAll<HTMLElement>('.live-grid').forEach((g) => {
        g.style.gridTemplateColumns = `repeat(${cols}, minmax(0, 1fr))`;
      });
    } catch {
      // 后端不可用时保留 CSS 默认列数
    }
  };
  void apply();
  if (typeof ResizeObserver !== 'undefined') {
    new ResizeObserver(() => void apply()).observe(wrap);
  }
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
          return tileHtml(
            c, allSources, sourceName, favKey,
            handlers.isFavorite?.(favKey) ?? false,
            !!handlers.onEpg && handlers.epgConfigured !== false,
          );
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
  // 节目单 / 回看（对齐上游 EPG + catchup）
  body.querySelectorAll<HTMLButtonElement>('[data-live-epg]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      const name = btn.dataset.liveEpg ?? '';
      const channel = channels.find((c) => c.name === name);
      if (channel) openEpgDialog(channel, channels, handlers, sourceName);
    });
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
  applyLiveChannelGrid(body);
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
