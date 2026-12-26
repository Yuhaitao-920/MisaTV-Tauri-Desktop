import { icons } from '../components/icons';
import { tmdbBackdrop } from '../api';
import { windowMinimize, windowClose } from '../api';
import { relayImageUrl, type Vod } from '../api';
import { canonicalEpisodeTokenForName } from '../matching-rules';
import { compareEpisodeNames } from '../drive-rules';
import { copyableText } from '../shortcuts';
import { openAssociationHistoryDialog } from '../v336-panels';
import { upstreamV347Copy } from '../v347-page-interaction';
import { v348UpstreamCopy } from '../v348-immersive-logic';

/** 对齐上游 detail_page.dart 的导演/主演 credits 口径（双空格 + 豆瓣前 4 位回退）。 */
export function upstreamDetailCredits(vod?: Vod | null): string {
  const directorTpl = upstreamV347Copy('导演 ${detail.director}') || '导演 ${detail.director}';
  const actorTpl = upstreamV347Copy('主演 ${detail.actor}') || '主演 ${detail.actor}';
  const douban = (vod as unknown as { douban?: { directors?: string[]; actors?: string[] } } | null)?.douban;
  const director = (vod?.director || '').trim() || (douban?.directors?.length ? douban.directors.join(' / ') : '');
  const actor = (vod?.actor || '').trim() || (douban?.actors?.length ? douban.actors.slice(0, 4).join(' / ') : '');
  return [
    director ? directorTpl.replace('${detail.director}', director) : '',
    actor ? actorTpl.replace('${detail.actor}', actor) : '',
  ].filter(Boolean).join('   ·   ');
}

const V348_CAST_PLACEHOLDER = '${widget.cast.map((c) => c.role.isEmpty ? c.name : "${c.name} · ${c.role}").join(" ")}';

/** 对齐上游 immersive_detail.dart 演职员模板；角色为空时仅显示姓名。 */
export function upstreamDetailCastLine(vod?: Vod | null): string {
  const tpl = v348UpstreamCopy('演职员 ' + V348_CAST_PLACEHOLDER) || '演职员 ' + V348_CAST_PLACEHOLDER;
  const cast = (vod?.actor || '').split(/[,，/]/).map((x) => x.trim()).filter(Boolean).slice(0, 16);
  return tpl.replace(V348_CAST_PLACEHOLDER, cast.join(' '));
}

export function escapeHtml(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

export interface Episode {
  name: string;
  url: string;
  /** 可信集身份（上游 canonicalEpisodeTokenForName）；不可信时为空串。 */
  token?: string;
}

/** 单页最多显示的集数（对齐上游 _EpisodeGrid._pageSize = 50）。 */
const EPISODE_PAGE_SIZE = 50;

/** 分段 chip 文案：1-50 / 51-100 / …（对齐上游 _RangeChip label）。 */
export function episodeRangeLabel(page: number, total: number): string {
  const start = page * EPISODE_PAGE_SIZE + 1;
  const end = Math.min((page + 1) * EPISODE_PAGE_SIZE, total);
  return `${start}-${end}`;
}

/** 集数分段总数（至少 1 段）。 */
export function episodePageCount(total: number): number {
  return total === 0 ? 1 : Math.ceil(total / EPISODE_PAGE_SIZE);
}

/** 渲染某一分页的集数按钮（对齐上游 _EpisodeTile，点击直接播放）。 */
function episodeButtons(episodes: Episode[], page: number, activeIndex = 0): string {
  const start = page * EPISODE_PAGE_SIZE;
  const end = Math.min(start + EPISODE_PAGE_SIZE, episodes.length);
  const slice: string[] = [];
  for (let i = start; i < end; i++) {
    const ep = episodes[i];
    slice.push(
      `<button class="episode episode--name ${i === activeIndex ? 'is-active' : ''}" data-ep="${i}" data-url="${escapeHtml(ep.url)}" title="${escapeHtml(ep.name)}">${escapeHtml(ep.name || `第 ${i + 1} 集`)}</button>`,
    );
  }
  return slice.join('');
}

/** 渲染分段 chips（对齐上游 _RangeChip；>1 段才显示）。 */
function rangeChips(total: number, activePage = 0): string {
  const pages = episodePageCount(total);
  if (pages <= 1) return '';
  return `<div class="chips episode-ranges">${Array.from({ length: pages }, (_, p) =>
    `<button class="chip episode-range-chip ${p === activePage ? 'is-active' : ''}" data-range="${p}">${episodeRangeLabel(p, total)}</button>`,
  ).join('')}</div>`;
}

/**
 * 解析 TVBox play_url：$$$ 分线路、# 分集、第一个 $ 分集名与地址。
 * 对齐上游 MovieParser.parseEpisodes——不能按所有 '$' 切开，否则多线路和带
 * $ 的地址会被截成空集；没有名字的裸地址也要按“第 N 集”显示。
 */
export function parseLines(vod: Vod | null): Array<{ name: string; episodes: Episode[] }> {
  const raw = vod?.playUrl?.trim();
  if (!raw) return [];
  const fromParts = vod?.playFrom ? vod.playFrom.split('$$$') : [];
  const urlParts = raw.split('$$$');
  return urlParts.map((block, i) => {
    const episodes: Episode[] = [];
    for (const entry of block.split('#')) {
      const text = entry.trim();
      if (!text) continue;
      const dollar = text.indexOf('$');
      if (dollar < 0) {
        const name = `第${episodes.length + 1}集`;
        episodes.push({ name, url: text, token: canonicalEpisodeTokenForName(name) });
        continue;
      }
      const name = text.slice(0, dollar).trim() || `第${episodes.length + 1}集`;
      const url = text.slice(dollar + 1).trim();
      if (!url) continue;
      episodes.push({ name, url, token: canonicalEpisodeTokenForName(name) });
    }
    return {
      name: (fromParts[i] || (urlParts.length > 1 ? `线路${i + 1}` : '默认')).trim(),
      episodes,
    };
  }).filter((l) => l.episodes.length).map((line) => {
    // 网盘长文件名选集按集号排序（E20/E06 乱序修复）：优先 E 集号/第N集，
    // 忽略体积前缀 [2.4GB]，对齐上游 compareDriveNames 的自然序语义。
    // 仅当该线路所有集名都非「第N集」兜底名时才排序，避免打乱上游已给定的顺序。
    const named = line.episodes.filter((e) => !/^第\d+集$/.test(e.name));
    if (named.length === line.episodes.length && line.episodes.length > 1) {
      line.episodes.sort((a, b) => compareEpisodeNames(a.name, b.name));
    }
    return line;
  });
}

/** 兼容旧调用：返回第一条线路的选集。 */
export function parseEpisodes(vod: Vod | null): Episode[] {
  return parseLines(vod)[0]?.episodes ?? [];
}

/** 线路屏蔽的稳定键：作品 ID + 线路名，供详情页与追剧中心共用。 */
export function lineBlockKey(vod: Vod | null, lineName: string): string {
  return `${vod?.id || vod?.name || ''}|${lineName}`;
}

function firstUsableLine(lines: Array<{ name: string; episodes: Episode[] }>, vod: Vod | null, blocked: string[]): number {
  const idx = lines.findIndex((l) => !blocked.includes(lineBlockKey(vod, l.name)));
  return idx >= 0 ? idx : 0;
}

export function renderDetail(title: string, vod: Vod | null, blockedLines: string[] = []): string {
  const lines = parseLines(vod);
  const initialLine = firstUsableLine(lines, vod, blockedLines);
  const episodes = lines[initialLine]?.episodes ?? [];
  // 网盘资源的集名是长文件名（对齐截图），用宽按钮布局；普通「第 N 集」用紧凑 3 列。
  const fileNames = (episodes[0]?.name ?? '').length > 16;
  const gridClass = fileNames ? 'episode-grid--files' : 'episode-grid--names';
  const cover = relayImageUrl(vod?.cover);
  const tags = [vod?.year, vod?.area, vod?.typeName].filter(Boolean) as string[];
  const magnetUrl = lines.flatMap((l) => l.episodes).find((e) => /^magnet:/i.test(e.url))?.url ?? '';
  return `
    <div class="page" id="page-detail">
      <div class="detail-hero">
        <div class="detail-hero__bg" style="${cover ? `background-image:url('${escapeHtml(cover)}')` : ''}"></div>
        <div class="detail-topbar">
          <button class="icon-btn detail-back" data-detail-back title="返回">${icons.back}</button>
          <span class="detail-topbar__title" data-tauri-drag-region>${escapeHtml(title)}</span>
          <span class="detail-topbar__actions">
            <button class="icon-btn" data-copy-title title="复制名称">${icons.link}</button>
            <button class="icon-btn" data-share title="分享">${icons.share}</button>
            <button class="icon-btn" data-fav title="收藏">${icons.heart}</button>
            <button class="icon-btn" data-win-min title="最小化">${icons.minimize}</button>
            <button class="icon-btn" data-win-close title="关闭">${icons.power}</button>
          </span>
        </div>
        <div class="detail-hero__inner">
          ${cover ? `<div class="detail-hero__poster detail-hero__poster--ph">${escapeHtml(title.slice(0, 1))}</div><img class="detail-hero__poster detail-hero__poster--img" data-open-cover src="${escapeHtml(cover)}" alt="查看海报大图" onerror="this.style.display='none'">` : '<div class="detail-hero__poster detail-hero__poster--ph"></div>'}
          <div style="flex:1;min-width:0">
            <div class="detail-hero__title">${escapeHtml(title)}</div>
            <div class="detail-tags">
              ${tags.map((t) => `<span class="detail-tag">${escapeHtml(t)}</span>`).join('')}
              <span class="detail-tag detail-tag--score">豆瓣 0.0</span>
              <span class="detail-tag">共 ${lines.length || 1} 个盘</span>
            </div>
            <div class="detail-meta">${escapeHtml(upstreamDetailCredits(vod) || '导演  未知 · 主演  未知')}</div>
            <div class="detail-desc detail-desc--clamp">${escapeHtml(vod?.content ?? '详情信息由站源与豆瓣元数据补全后显示。')}</div>
            <button class="detail-expand" data-detail-expand>展开</button>
            <div class="detail-actions">
              <button class="btn-primary btn-play" data-play title="确认续播线路 / 确认续播来源">${icons.play} 播放</button>
              ${magnetUrl ? `<button class="btn-ghost" data-bt-play title="BT 播放（磁力暂时无法播放时改用直链）">BT 播放</button><button class="btn-ghost" data-copy-magnet title="复制磁力">复制磁力</button>` : ''}
              <button class="btn-ghost" data-related title="进入聚合搜索 / 相关推荐">相关推荐</button>
              <button class="btn-ghost" data-assoc-decisions title="来源关联：屏蔽该来源 / 拒绝此关联">来源关联</button>
            </div>
            <div class="detail-load-note">正在努力加载 · 详情加载失败或暂时无法播放时，可切换播放线路或点击搜索相关作品</div>
          </div>
        </div>
      </div>

      ${
        lines.length
          ? `<div class="panel detail-panel">
        <div class="panel__title panel__title--row"><span>选集</span></div>
        ${
          lines.length > 1
            ? `<div class="chips detail-lines">
            ${lines.map((l, i) => {
              const key = lineBlockKey(vod, l.name);
              const blocked = blockedLines.includes(key);
              return `<div class="detail-line-row ${blocked ? 'is-blocked' : ''}">
                <button class="chip detail-line-chip ${i === initialLine ? 'is-active' : ''}" data-line="${i}" ${blocked ? 'disabled' : ''}>${i === initialLine ? '✓ ' : ''}${escapeHtml(l.name)}${blocked ? '（已屏蔽）' : ''}</button>
                <button class="detail-line-block" data-block-line="${escapeHtml(key)}" title="${blocked ? '取消屏蔽此线路' : '屏蔽此线路'}">${blocked ? '恢复' : '屏蔽'}</button>
              </div>`;
            }).join('')}
          </div>`
            : ''
        }
        <div id="episode-ranges">${rangeChips(episodes.length, 0)}</div>
        <div class="episode-grid ${gridClass}" id="episode-grid">
          ${episodeButtons(episodes, 0, 0)}
        </div>
        <div class="detail-epname" id="detail-epname">${escapeHtml(episodes[0]?.name ?? '')}</div>
      </div>`
          : '<div class="panel"><div class="panel__title">选集</div><div class="empty" style="padding:20px">该源暂无选集，试试换源或搜索同名资源</div></div>'
      }

      ${
        vod?.actor
          ? `<div class="panel">
               <div class="panel__title">演职员 <small class="panel__hint">点击头像或名字全源搜索</small></div>
               <div class="cast-row">
                 ${vod.actor
                   .split(/[,，/]/)
                   .map((name) => name.trim())
                   .filter(Boolean)
                   .slice(0, 16)
                   .map(
                     (name) => `<button class="cast" data-actor="${escapeHtml(name)}">
                       <span class="cast__avatar">${escapeHtml(Array.from(name)[0] ?? '?')}</span>
                       <span class="cast__name">${escapeHtml(name)}</span>
                     </button>`,
                   )
                   .join('')}
               </div>
               <div class="detail-desc" data-v348-cast>${escapeHtml(upstreamDetailCastLine(vod))}</div>
               ${vod.director ? `<div class="detail-desc">导演：${escapeHtml(vod.director)}</div>` : ''}
             </div>`
          : ''
      }
    </div>`;
}

/**
 * 详情页 TMDB 横图（对齐上游 `artwork_service.dart`：凭证归一 + DoH + 三图床镜像回退）。
 * 仅在用户已配置 TMDB 凭证时调用；取到横图后异步替换 hero 背景，不阻塞首屏。
 */
export async function applyTmdbBackdrop(title: string, year: string): Promise<void> {
  const url = await tmdbBackdrop(title, year).catch(() => null);
  if (!url) return;
  const bg = document.querySelector<HTMLElement>('#page-detail .detail-hero__bg');
  const headline = document.querySelector<HTMLElement>('#page-detail .detail-hero__title');
  if (!bg || !headline || headline.textContent?.trim() !== title.trim()) return;
  const proxied = relayImageUrl(url);
  if (proxied) bg.style.backgroundImage = `url('${proxied.replace(/'/g, '%27')}')`;
}

export function bindDetail(
  root: HTMLElement,
  onPlay: (url: string) => void,
  onBack: () => void,
  onFavorite: () => void,
  vod: Vod | null = null,
  blockedLines: string[] = [],
  onBlockLine: (key: string) => void = () => {},
  onShare?: (text: string) => void,
  onRelated?: (title: string) => void,
) {
  let lines = parseLines(vod);
  let lineIndex = firstUsableLine(lines, vod, blockedLines);
  let episodes = lines[lineIndex]?.episodes ?? [];
  let selectedIndex = 0;
  let page = 0;
  let selectedUrl = episodes[selectedIndex]?.url ?? '';
  const epGrid = root.querySelector<HTMLElement>('#episode-grid');
  const epRanges = root.querySelector<HTMLElement>('#episode-ranges');
  const epName = root.querySelector<HTMLElement>('#detail-epname');

  /**
   * 渲染分段 + 当前分页集数，并绑定点击。
   * 对齐上游 _EpisodeGrid：分段 chip 只切段；集数 tile 点击直接 _playEpisode。
   */
  const renderEpisodes = () => {
    episodes = lines[lineIndex]?.episodes ?? [];
    if (page >= episodePageCount(episodes.length)) page = 0;
    if (epRanges) {
      epRanges.innerHTML = rangeChips(episodes.length, page);
      epRanges.querySelectorAll<HTMLButtonElement>('[data-range]').forEach((btn) => {
        btn.addEventListener('click', () => {
          page = Number(btn.dataset.range ?? 0);
          renderEpisodes();
        });
      });
    }
    if (epGrid) {
      // 线路切换后集名风格可能变化（长文件名 vs 第 N 集），同步按钮布局。
      epGrid.classList.toggle('episode-grid--files', (episodes[0]?.name ?? '').length > 16);
      epGrid.classList.toggle('episode-grid--names', (episodes[0]?.name ?? '').length <= 16);
      epGrid.innerHTML = episodeButtons(episodes, page, selectedIndex);
      epGrid.querySelectorAll<HTMLButtonElement>('[data-ep]').forEach((btn) => {
        btn.addEventListener('click', () => {
          const idx = Number(btn.dataset.ep ?? 0);
          const ep = episodes[idx];
          if (!ep) return;
          selectedIndex = idx;
          selectedUrl = ep.url;
          epGrid.querySelectorAll('[data-ep]').forEach((b) => b.classList.remove('is-active'));
          btn.classList.add('is-active');
          if (epName) epName.textContent = ep.name;
          // 对齐上游：点集数立即播放（不是先选中再点播放键）。
          onPlay(ep.url);
        });
      });
    }
    if (epName) epName.textContent = episodes[selectedIndex]?.name ?? episodes[0]?.name ?? '';
  };

  // 顶部「继续播放」：播放当前选中集（默认第 1 集）。
  root.querySelector<HTMLButtonElement>('[data-play]')?.addEventListener('click', () => onPlay(selectedUrl));
  const magnet = lines.flatMap((l) => l.episodes).find((e) => /^magnet:/i.test(e.url))?.url ?? '';
  root.querySelector<HTMLButtonElement>('[data-bt-play]')?.addEventListener('click', () => { if (magnet) onPlay(magnet); });
  root.querySelector<HTMLButtonElement>('[data-copy-magnet]')?.addEventListener('click', (ev) => {
    if (!magnet) return;
    const btn = ev.currentTarget as HTMLButtonElement;
    void navigator.clipboard.writeText(magnet).then(() => {
      btn.textContent = '已复制磁力';
      window.setTimeout(() => { btn.textContent = '复制磁力'; }, 1500);
    }, () => { /* 剪贴板不可用时静默 */ });
  });
  root.querySelector<HTMLButtonElement>('[data-related]')?.addEventListener('click', () => onRelated?.(vod?.name || ''));
  root.querySelector<HTMLElement>('[data-assoc-decisions]')?.addEventListener('click', () => openAssociationHistoryDialog());
  root.querySelector<HTMLButtonElement>('[data-detail-back]')?.addEventListener('click', onBack);
  // 对齐上游详情页「复制名称」：复制纯片名，成功时按钮短暂反馈。
  root.querySelector<HTMLButtonElement>('[data-copy-title]')?.addEventListener('click', (ev) => {
    const name = copyableText(vod?.name);
    if (!name) return;
    const btn = ev.currentTarget as HTMLButtonElement;
    void navigator.clipboard.writeText(name).then(() => {
      const old = btn.title;
      btn.title = '已复制名称';
      window.setTimeout(() => { btn.title = old; }, 1500);
    }, () => { /* 剪贴板不可用时静默 */ });
  });
  root.querySelectorAll<HTMLButtonElement>('[data-fav]').forEach((b) => b.addEventListener('click', onFavorite));
  // 分享：把当前影片标题 + 当前选中集的播放地址交给上层复制到剪贴板。
  root.querySelectorAll<HTMLButtonElement>('[data-share]').forEach((b) => b.addEventListener('click', () => {
    const title = vod?.name ?? '';
    const link = selectedUrl || episodes[0]?.url || '';
    onShare?.([title, link].filter(Boolean).join('\n'));
  }));
  // 简介展开/收起
  root.querySelector<HTMLButtonElement>('[data-detail-expand]')?.addEventListener('click', (e) => {
    const desc = root.querySelector<HTMLElement>('.detail-desc--clamp');
    const btn = e.currentTarget as HTMLButtonElement;
    if (!desc) return;
    const expanded = desc.classList.toggle('is-expanded');
    btn.textContent = expanded ? '收起' : '展开';
  });
  // 详情页窗口控制（对齐上游右上角最小化/关闭）
  root.querySelector<HTMLButtonElement>('[data-win-min]')?.addEventListener('click', () => void windowMinimize());
  root.querySelector<HTMLButtonElement>('[data-win-close]')?.addEventListener('click', () => void windowClose());

  /** 定位当前集：对齐上游 detail_page.dart locateCurrent/--jumpToActive，把高亮集滚到视口并脉冲提示。 */
  root.querySelector<HTMLButtonElement>('[data-locate-current]')?.addEventListener('click', () => {
    const active = epGrid?.querySelector<HTMLElement>('.episode.is-active');
    if (!active) return;
    active.scrollIntoView({ behavior: 'smooth', block: 'center', inline: 'center' });
    active.classList.add('episode--pulse');
    window.setTimeout(() => active.classList.remove('episode--pulse'), 1200);
  });

  /** 点击海报看大图：对齐上游 detail_page.dart 的 _openCover（InteractiveViewer + 点击关闭）。 */
  root.querySelector<HTMLImageElement>('[data-open-cover]')?.addEventListener('click', () => {
    openCoverViewer(relayImageUrl(vod?.cover));
  });

  /** 全部选集弹层：对齐上游 _EpisodeGrid，按 30 集分段 + 线路切换。 */
  const openAllEpisodes = () => {
    const el = document.createElement('div');
    el.className = 'overlay';
    const render = (page: number) => {
      const eps = lines[lineIndex]?.episodes ?? [];
      const pageSize = 30;
      const pages = Math.max(1, Math.ceil(eps.length / pageSize));
      const curPage = Math.min(page, pages - 1);
      const slice = eps.slice(curPage * pageSize, (curPage + 1) * pageSize);
      el.innerHTML = `
        <div class="dialog dialog--wide">
          <h2>全部选集 <small>${eps.length} 集</small></h2>
          ${lines.length > 1 ? `<div class="chips detail-lines">${lines.map((l, i) => `<button class="chip ${i === lineIndex ? 'is-active' : ''}" data-dlg-line="${i}">${escapeHtml(l.name)}</button>`).join('')}</div>` : ''}
          ${pages > 1 ? `<div class="chips">${Array.from({ length: pages }, (_, i) => `<button class="chip ${i === curPage ? 'is-active' : ''}" data-dlg-page="${i}">${i * pageSize + 1}-${Math.min((i + 1) * pageSize, eps.length)}</button>`).join('')}</div>` : ''}
          <div class="episode-grid episode-grid--dialog">
            ${slice.map((ep, i) => {
              const realIdx = curPage * pageSize + i;
              return `<button class="episode ${lines[lineIndex]?.episodes[realIdx]?.url === selectedUrl ? 'is-active' : ''}" data-dlg-ep="${realIdx}" title="${escapeHtml(ep.name)}">${realIdx + 1}</button>`;
            }).join('')}
          </div>
          <div class="dialog__actions"><button class="btn-ghost" data-dlg-close>关闭</button></div>
        </div>`;
      el.querySelector('[data-dlg-close]')?.addEventListener('click', () => el.remove());
      el.querySelectorAll<HTMLButtonElement>('[data-dlg-line]').forEach((b) => b.addEventListener('click', () => {
        const idx = Number(b.dataset.dlgLine ?? 0);
        const line = lines[idx];
        if (!line || blockedLines.includes(lineBlockKey(vod, line.name))) return;
        lineIndex = idx;
        episodes = lines[lineIndex]?.episodes ?? [];
        selectedIndex = 0;
        page = 0;
        selectedUrl = episodes[0]?.url ?? '';
        render(0);
      }));
      el.querySelectorAll<HTMLButtonElement>('[data-dlg-page]').forEach((b) => b.addEventListener('click', () => render(Number(b.dataset.dlgPage ?? 0))));
      el.querySelectorAll<HTMLButtonElement>('[data-dlg-ep]').forEach((b) => b.addEventListener('click', () => {
        const idx = Number(b.dataset.dlgEp ?? 0);
        const ep = lines[lineIndex]?.episodes[idx];
        if (!ep) return;
        selectedIndex = idx;
        selectedUrl = ep.url;
        epGrid?.querySelectorAll('[data-ep]').forEach((x) => x.classList.remove('is-active'));
        if (epName) epName.textContent = ep.name;
        el.remove();
        onPlay(selectedUrl);
      }));
    };
    render(0);
    el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });
    document.body.appendChild(el);
  };
  root.querySelectorAll<HTMLButtonElement>('[data-all-episodes]').forEach((b) => b.addEventListener('click', (e) => { e.stopPropagation(); openAllEpisodes(); }));
  root.querySelectorAll<HTMLButtonElement>('[data-block-line]').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      onBlockLine(btn.dataset.blockLine ?? '');
    });
  });
  root.querySelectorAll<HTMLButtonElement>('[data-line]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const idx = Number(btn.dataset.line ?? 0);
      const line = lines[idx];
      if (!line || blockedLines.includes(lineBlockKey(vod, line.name))) return;
      root.querySelectorAll('[data-line]').forEach((b) => b.classList.remove('is-active'));
      btn.classList.add('is-active');
      lineIndex = idx;
      page = 0;
      selectedIndex = 0;
      renderEpisodes();
    });
  });
  // 初次绑定（renderDetail 已渲染第 0 段，这里补上事件）。
  renderEpisodes();
}

/**
 * 海报大图查看器：对齐上游 detail_page.dart 的 _openCover。
 * 透明遮罩 + contain 大图 + InteractiveViewer(maxScale:4) 缩放 + 点击关闭。
 * Web 端用 CSS transform 实现双指/滚轮缩放与拖动，双击在 1× / 2.5× 间切换。
 */
function openCoverViewer(url: string) {
  if (!url) return;
  const el = document.createElement('div');
  el.className = 'cover-viewer';
  el.innerHTML = `
    <button class="cover-viewer__close" title="关闭">✕</button>
    <img class="cover-viewer__img" src="${escapeHtml(url)}" alt="海报大图">
    <span class="cover-viewer__hint">双指或滚轮缩放 · 拖动查看 · 点击空白关闭</span>`;
  document.body.appendChild(el);

  const img = el.querySelector<HTMLImageElement>('.cover-viewer__img')!;
  const close = () => el.remove();
  el.querySelector('.cover-viewer__close')?.addEventListener('click', close);
  img.addEventListener('error', close);

  let scale = 1;
  let tx = 0;
  let ty = 0;
  const apply = () => { img.style.transform = `translate(${tx}px, ${ty}px) scale(${scale})`; };

  let dragging = false;
  let sx = 0;
  let sy = 0;
  img.addEventListener('pointerdown', (e) => {
    dragging = true; sx = e.clientX - tx; sy = e.clientY - ty;
    img.setPointerCapture(e.pointerId);
  });
  img.addEventListener('pointermove', (e) => {
    if (!dragging) return;
    tx = e.clientX - sx; ty = e.clientY - sy; apply();
  });
  img.addEventListener('pointerup', () => { dragging = false; });

  el.addEventListener('wheel', (e) => {
    e.preventDefault();
    scale = Math.min(4, Math.max(1, scale + (e.deltaY < 0 ? 0.25 : -0.25)));
    if (scale === 1) { tx = 0; ty = 0; }
    apply();
  }, { passive: false });

  img.addEventListener('dblclick', (e) => {
    e.stopPropagation();
    scale = scale > 1 ? 1 : 2.5;
    if (scale === 1) { tx = 0; ty = 0; }
    apply();
  });

  el.addEventListener('click', (e) => { if (e.target === el) close(); });
}
