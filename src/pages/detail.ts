import { icons } from '../components/icons';
import { windowMinimize, windowClose } from '../api';
import { relayImageUrl, type Vod } from '../api';

export function escapeHtml(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

export interface Episode {
  name: string;
  url: string;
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
        episodes.push({ name: `第${episodes.length + 1}集`, url: text });
        continue;
      }
      const name = text.slice(0, dollar).trim();
      const url = text.slice(dollar + 1).trim();
      if (!url) continue;
      episodes.push({ name: name || `第${episodes.length + 1}集`, url });
    }
    return {
      name: (fromParts[i] || (urlParts.length > 1 ? `线路${i + 1}` : '默认')).trim(),
      episodes,
    };
  }).filter((l) => l.episodes.length);
}

/** 兼容旧调用：返回第一条线路的选集。 */
export function parseEpisodes(vod: Vod | null): Episode[] {
  return parseLines(vod)[0]?.episodes ?? [];
}

export function renderDetail(title: string, vod: Vod | null): string {
  const lines = parseLines(vod);
  const episodes = lines[0]?.episodes ?? [];
  const cover = relayImageUrl(vod?.cover);
  const tags = [vod?.year, vod?.area, vod?.typeName].filter(Boolean) as string[];
  return `
    <div class="page" id="page-detail">
      <div class="detail-hero">
        <div class="detail-hero__bg" style="${cover ? `background-image:url('${escapeHtml(cover)}')` : ''}"></div>
        <div class="detail-topbar">
          <button class="icon-btn detail-back" data-detail-back title="返回">${icons.back}</button>
          <span class="detail-topbar__title" data-tauri-drag-region>${escapeHtml(title)}</span>
          <span class="detail-topbar__actions">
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
            <div class="detail-meta">导演 ${escapeHtml(vod?.director || '未知')} · 主演 ${escapeHtml(vod?.actor || '未知')}</div>
            <div class="detail-desc detail-desc--clamp">${escapeHtml(vod?.content ?? '详情信息由站源与豆瓣元数据补全后显示。')}</div>
            <button class="detail-expand" data-detail-expand>展开</button>
            <div class="detail-actions">
              <button class="btn-primary btn-play" data-play>${icons.play} 播放</button>
            </div>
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
            ${lines.map((l, i) => `<button class="chip detail-line-chip ${i === 0 ? 'is-active' : ''}" data-line="${i}">${i === 0 ? '✓ ' : ''}${escapeHtml(l.name)}${i === 0 ? ' 🔓' : ''}</button>`).join('')}
          </div>`
            : ''
        }
        <div class="episode-grid episode-grid--names" id="episode-grid">
          ${episodes
            .map(
              (ep, i) =>
                `<button class="episode episode--name ${i === 0 ? 'is-active' : ''}" data-ep="${i}" data-url="${escapeHtml(ep.url)}" title="${escapeHtml(ep.name)}">${escapeHtml(ep.name || `第 ${i + 1} 集`)}</button>`,
            )
            .join('')}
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
               ${vod.director ? `<div class="detail-desc">导演：${escapeHtml(vod.director)}</div>` : ''}
             </div>`
          : ''
      }
    </div>`;
}

export function bindDetail(
  root: HTMLElement,
  onPlay: (url: string) => void,
  onBack: () => void,
  onFavorite: () => void,
  vod: Vod | null = null,
) {
  let lines = parseLines(vod);
  let lineIndex = 0;
  let episodes = lines[0]?.episodes ?? [];
  let selectedUrl = episodes[0]?.url ?? '';
  const epGrid = root.querySelector<HTMLElement>('#episode-grid');
  const epName = root.querySelector<HTMLElement>('#detail-epname');

  const renderEpisodes = () => {
    episodes = lines[lineIndex]?.episodes ?? [];
    selectedUrl = episodes[0]?.url ?? '';
    if (epGrid) {
      epGrid.innerHTML = episodes
        .map(
          (ep, i) =>
            `<button class="episode episode--name ${i === 0 ? 'is-active' : ''}" data-ep="${i}" data-url="${escapeHtml(ep.url)}" title="${escapeHtml(ep.name)}">${escapeHtml(ep.name || `第 ${i + 1} 集`)}</button>`,
        )
        .join('');
      bindEpisodes();
    }
    if (epName) epName.textContent = episodes[0]?.name ?? '';
  };

  const bindEpisodes = () => {
    epGrid?.querySelectorAll<HTMLButtonElement>('[data-ep]').forEach((btn) => {
      btn.addEventListener('click', () => {
        epGrid.querySelectorAll('[data-ep]').forEach((b) => b.classList.remove('is-active'));
        btn.classList.add('is-active');
        selectedUrl = btn.dataset.url ?? '';
        if (epName) epName.textContent = btn.title;
      });
    });
  };

  root.querySelector<HTMLButtonElement>('[data-play]')?.addEventListener('click', () => onPlay(selectedUrl));
  root.querySelector<HTMLButtonElement>('[data-detail-back]')?.addEventListener('click', onBack);
  root.querySelectorAll<HTMLButtonElement>('[data-fav]').forEach((b) => b.addEventListener('click', onFavorite));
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
        lineIndex = Number(b.dataset.dlgLine ?? 0);
        episodes = lines[lineIndex]?.episodes ?? [];
        selectedUrl = episodes[0]?.url ?? '';
        render(0);
      }));
      el.querySelectorAll<HTMLButtonElement>('[data-dlg-page]').forEach((b) => b.addEventListener('click', () => render(Number(b.dataset.dlgPage ?? 0))));
      el.querySelectorAll<HTMLButtonElement>('[data-dlg-ep]').forEach((b) => b.addEventListener('click', () => {
        const idx = Number(b.dataset.dlgEp ?? 0);
        const ep = lines[lineIndex]?.episodes[idx];
        if (!ep) return;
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
  root.querySelectorAll<HTMLButtonElement>('[data-line]').forEach((btn) => {
    btn.addEventListener('click', () => {
      root.querySelectorAll('[data-line]').forEach((b) => b.classList.remove('is-active'));
      btn.classList.add('is-active');
      lineIndex = Number(btn.dataset.line ?? 0);
      renderEpisodes();
    });
  });
  bindEpisodes();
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
