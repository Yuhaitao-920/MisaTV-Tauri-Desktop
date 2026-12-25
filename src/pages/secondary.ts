/**
 * 独立二级页面：按上游 yagami-hue/MisaTV 源码还原
 * - dav_browse_page.dart      WebDAV 目录浏览
 * - media_library_page.dart   媒体库（Emby / Jellyfin + 本地视频）
 * - video_downloads_page.dart 下载管理
 * - sync_page.dart            多端同步
 * - live_player_page.dart     直播播放器（频道选择 + EPG）
 *
 * 每个页面导出 renderXxx(state) -> html 与 bindXxx(root, handlers)。
 * 二级页面由 main.ts 以 overlay='secondary' 承载，返回时回到原 Tab。
 */
import { listen } from '@tauri-apps/api/event';
import { icons } from '../components/icons';
import {
  webdavList, webdavSync, webdavUploadSubscriptions, webdavReadSubscriptions, importSubscription, openExternal,
  type WebDavEntry,
  mediaTest, mediaLibraries, mediaOpenLibraries, mediaItems, mediaEpisodes, mediaImageUrl, mediaStreamUrl,
  mediaSignIn, mediaResolveEpisode,
  type MediaServer, type MediaLibrary, type MediaItem,
  type AppState, type Programme,
  syncList, syncCreate, syncJoin, syncCommand, epgFetch,
  downloadStart, downloadPause, downloadResume, downloadCancel, downloadRemove, downloadLocalIp, downloadOpenDir,
  downloadScopePreview, V335UiParityOpsHandle,
  type SyncRoom,
  tvAssistStart, tvAssistStop, tvAssistRefresh, tvAssistState, tvAssistPending,
  tvAssistApprove, tvAssistReject, type TvAssistState, type TvAssistPairRequest,
  localMediaScan, localMediaTogglePlaylist, localMediaResetIndex, lanAddresses, lanSync, lanStartServer, lanStopServer, lanStatus,
  type LocalMediaFile, type LanDevice,
} from '../api';
import { escapeHtml } from './home';
import { openOfflineCategoriesDialog, openMediaLibraryDialog } from '../v336-panels';
import { describeAppError } from '../app-error';
import { fetchMediaServerTimeline } from '../media-server-timeline';
import { buildSyncDecision, startSecFromPlan, requestResumePlan } from '../media-server-playback';
import { store } from '../store';
import {
  davLooksVideo, davParentPath, davSizeLabel, isDavInlinePlayable, wrapDavPlayUrl, DAV_RELAY_BASE,
} from '../dav-rules';

/** 顶层二级页标题栏（对齐上游 AppBar：返回 + 标题 + 副标题 + 右侧动作）。 */
export function subHeader(title: string, subtitle = '', actions = ''): string {
  return `
    <div class="sub-head">
      <button class="sub-head__back" data-sub-back aria-label="返回">${icons.back}</button>
      <div class="sub-head__text">
        <div class="sub-head__title">${escapeHtml(title)}</div>
        ${subtitle ? `<div class="sub-head__sub">${escapeHtml(subtitle)}</div>` : ''}
      </div>
      <div class="sub-head__actions">${actions}</div>
    </div>`;
}

export function subEmpty(icon: string, title: string, message: string, action = ''): string {
  return `<div class="sub-empty">
    <div class="sub-empty__icon">${icon}</div>
    <div class="sub-empty__title">${escapeHtml(title)}</div>
    <div class="sub-empty__msg">${escapeHtml(message)}</div>
    ${action}
  </div>`;
}

export function bindSubBack(root: HTMLElement, onBack: () => void) {
  root.querySelectorAll<HTMLElement>('[data-sub-back]').forEach((el) =>
    el.addEventListener('click', onBack),
  );
}

/* ============================================================
 * 1. WebDAV 目录浏览（dav_browse_page.dart）
 * ============================================================ */
export interface DavServer { id?: string; name: string; url: string; username?: string; password?: string; }

export function renderDavBrowse(server: DavServer, path = '/'): string {
  return `
    <div class="page sub-page" id="page-dav">
      ${subHeader(server.name, path, `
        <button class="icon-btn" data-dav-up title="上一级">${icons.unfold}</button>
        <button class="icon-btn" data-dav-refresh title="刷新">${icons.refresh}</button>
      `)}
      <div class="sub-body" id="dav-body">
        <div class="sub-loading">正在读取目录…</div>
      </div>
      <div class="toast" id="dav-toast" style="display:none"></div>
    </div>`;
}

export function bindDavBrowse(
  root: HTMLElement,
  server: DavServer,
  handlers: { onPlay: (url: string, name: string, inline: boolean) => void; onBack: () => void },
) {
  bindSubBack(root, handlers.onBack);
  const body = root.querySelector<HTMLElement>('#dav-body')!;
  const titleEl = root.querySelector<HTMLElement>('.sub-head__sub')!;
  const toast = root.querySelector<HTMLElement>('#dav-toast')!;
  let path = '/';
  let current: WebDavEntry[] = [];
  let seq = 0;
  const notify = (msg: string) => {
    toast.textContent = msg; toast.style.display = 'block';
    window.setTimeout(() => (toast.style.display = 'none'), 2200);
  };

  async function load(next: string) {
    const my = ++seq;
    path = next;
    titleEl.textContent = path;
    body.innerHTML = '<div class="sub-loading">正在读取目录…</div>';
    try {
      const cfg = { url: server.url, username: server.username, password: server.password };
      const entries = await webdavList(cfg, path === '/' ? undefined : path);
      if (my !== seq) return;
      current = entries;
      render();
    } catch (e) {
      if (my !== seq) return;
      body.innerHTML = subEmpty(
        icons.cloud,
        '目录读取失败',
        String(e),
        `<button class="btn-primary" data-dav-retry>${icons.refresh} 重试</button>`,
      );
      body.querySelector('[data-dav-retry]')?.addEventListener('click', () => load(path));
    }
  }

  function render() {
    if (!current.length) {
      body.innerHTML = subEmpty(icons.folder, '空目录', '这里没有文件');
      return;
    }
    const withUp = path !== '/';
    const rows: string[] = [];
    if (withUp) {
      rows.push(`<button class="sub-list-row" data-dav-open="__up__">
        <span class="sub-list-row__icon">${icons.unfold}</span>
        <span class="sub-list-row__body"><span class="sub-list-row__title">上一级</span></span>
      </button>`);
    }
    for (const e of current) {
      const icon = e.isDir ? icons.folder : davLooksVideo(e.name) ? icons.play : icons.info;
      const sub = [e.isDir ? '' : davSizeLabel(e.size), e.modified].filter(Boolean).join(' · ');
      rows.push(`<button class="sub-list-row" data-dav-open="${escapeHtml(e.path ?? e.href)}" data-url="${escapeHtml(e.url ?? e.href)}" data-name="${escapeHtml(e.name)}" data-dir="${e.isDir}">
        <span class="sub-list-row__icon ${e.isDir ? 'is-dir' : ''}">${icon}</span>
        <span class="sub-list-row__body">
          <span class="sub-list-row__title">${escapeHtml(e.name)}</span>
          ${sub ? `<span class="sub-list-row__sub">${escapeHtml(sub)}</span>` : ''}
        </span>
      </button>`);
    }
    body.innerHTML = `<div class="sub-list">${rows.join('')}</div>`;
    body.querySelectorAll<HTMLElement>('[data-dav-open]').forEach((row) => {
      row.addEventListener('click', () => {
        if (row.dataset.davOpen === '__up__') { load(davParentPath(path)); return; }
        const entryPath = row.dataset.davOpen ?? '';
        const url = row.dataset.url ?? '';
        const name = row.dataset.name ?? '';
        if (row.dataset.dir === 'true') {
          load(entryPath.startsWith('/') ? entryPath : `${path === '/' ? '' : path}/${entryPath}`);
        } else if (davLooksVideo(name)) {
          const serverId = server.id || server.url;
          handlers.onPlay(wrapDavPlayUrl(DAV_RELAY_BASE, url, serverId), name, isDavInlinePlayable(name));
        } else {
          notify('该文件不是视频');
        }
      });
    });
  }

  root.querySelector('[data-dav-up]')?.addEventListener('click', () => {
    if (path !== '/') load(davParentPath(path));
  });
  root.querySelector('[data-dav-refresh]')?.addEventListener('click', () => load(path));
  void load('/');
}

/* ============================================================
 * 2. 媒体库（media_library_page.dart）
 * ============================================================ */
export type MediaTab = 'server' | 'local';

export function renderMediaLibrary(state: AppState | null, tab: MediaTab = 'server'): string {
  const servers = state?.mediaServers ?? [];
  return `
    <div class="page sub-page" id="page-media">
      ${subHeader('媒体库', '', `<button class="icon-btn" data-media-add title="添加服务器">${icons.plus}</button><button class="icon-btn" data-media-privacy title="允许儿童档案查看私人媒体库 / 稳定索引与纠错">${icons.shield}</button>`)}
      <div class="sub-seg">
        <button class="sub-seg__btn ${tab === 'server' ? 'is-active' : ''}" data-media-tab="server">${icons.dns} 媒体服务器</button>
        <button class="sub-seg__btn ${tab === 'local' ? 'is-active' : ''}" data-media-tab="local">${icons.folder} 本地视频</button>
      </div>
      <div class="sub-body" id="media-body">
        ${tab === 'server' ? renderMediaServers(servers) : renderLocalMedia(state)}
      </div>
    </div>`;
}

function renderMediaServers(servers: MediaServer[]): string {
  if (!servers.length) {
    return subEmpty(
      icons.dns,
      '还没有媒体服务器',
      '支持 Emby 与 Jellyfin。使用账号登录或填写 API Key，即可浏览、搜索和播放。',
      `<button class="btn-primary" data-media-add>${icons.plus} 添加服务器</button>`,
    );
  }
  return `<div class="sub-list">${servers.map((s) => `
    <button class="sub-list-row" data-media-server="${escapeHtml(s.id)}">
      <span class="sub-list-row__icon is-dir">${icons.dns}</span>
      <span class="sub-list-row__body">
        <span class="sub-list-row__title">${escapeHtml(s.name || s.kind)}</span>
        <span class="sub-list-row__sub">${escapeHtml(s.kind)} · ${escapeHtml(s.baseUrl)}</span>
      </span>
      <span class="sub-list-row__trail">${icons.chevron}</span>
    </button>`).join('')}</div>`;
}

function renderLocalMedia(state: AppState | null): string {
  const dirs = state?.localMediaDirs ?? [];
  return `
    <div class="sub-pad">
      <p class="sub-hint">同一文件夹内的视频按文件名顺序连播，可单独移出或重新加入播放列表；随片字幕自动随集匹配。文件不会被移动或转码。</p>
      ${dirs.length
        ? `<div class="sub-list">${dirs.map((d) => `
            <div class="sub-list-row">
              <span class="sub-list-row__icon is-dir">${icons.folder}</span>
              <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(d)}</span></span>
              <button class="sub-list-row__trail" data-local-remove="${escapeHtml(d)}">${icons.back}</button>
            </div>`).join('')}</div>`
        : `<p class="sub-hint">还没有添加文件夹。点右上角「添加文件夹」选择目录。</p>`}
      <div class="sub-actions" style="margin-top:12px">
        <button class="btn-primary" data-local-add>${icons.plus} 添加文件夹</button>
        <button class="btn-ghost" data-local-scan ${dirs.length ? '' : 'disabled'}>${icons.refresh} 扫描视频</button>
        <button class="btn-ghost" data-local-reset ${dirs.length ? '' : 'disabled'}>清空索引与播放列表</button>
      </div>
      <div id="local-files" class="sub-hint" style="margin-top:12px">添加文件夹后点「扫描视频」列出可播放文件。</div>
    </div>`;
}

export function bindMediaLibrary(
  root: HTMLElement,
  handlers: { onBack: () => void; onTab: (tab: MediaTab) => void; onPlay: (url: string, title: string, headers?: Record<string, string>, sidecars?: import('../api').SubtitleSidecar[], extraSkip?: { intro: number; outro: number }, startAtSec?: number, sync?: MediaServerSyncContext) => void; onPlayLocal?: (path: string, title: string, siblings?: Array<{ name: string; url: string }>, sidecars?: string[]) => void },
) {
  bindSubBack(root, handlers.onBack);
  const body = root.querySelector<HTMLElement>('#media-body')!;
  const state = store.state;
  const servers = state?.mediaServers ?? [];

  root.querySelectorAll<HTMLElement>('[data-media-tab]').forEach((btn) =>
    btn.addEventListener('click', () => handlers.onTab(btn.dataset.mediaTab as MediaTab)),
  );

  const addServer = (existing?: MediaServer, login = false) => {
    const el = document.createElement('div');
    el.className = 'overlay';
    el.innerHTML = `<div class="dialog">
      <h2>${existing ? '编辑媒体服务器' : '添加媒体服务器'}</h2>
      <div class="sub-seg" style="margin:4px 0 12px">
        <button class="sub-seg__btn ${(existing?.kind ?? 'jellyfin') === 'jellyfin' ? 'is-active' : ''}" data-kind="jellyfin">Jellyfin</button>
        <button class="sub-seg__btn ${existing?.kind === 'emby' ? 'is-active' : ''}" data-kind="emby">Emby</button>
      </div>
      <input id="ms-name" class="dialog-input" placeholder="名称（可留空）" value="${escapeHtml(existing?.name ?? '')}" />
      <input id="ms-url" class="dialog-input" placeholder="服务器地址，如 http://192.168.1.10:8096" style="margin-top:8px" value="${escapeHtml(existing?.baseUrl ?? '')}" />
      <input id="ms-key" class="dialog-input" placeholder="请填写服务器控制台创建的密钥，勿填密码" style="margin-top:8px" value="${escapeHtml(existing?.apiKey ?? '')}" />
      <input id="ms-user" class="dialog-input" placeholder="用户 ID（服务器分配的 ID，可选）" style="margin-top:8px" value="${escapeHtml(existing?.userId ?? '')}" />
      <div class="set-hint" style="margin-top:4px">请填写服务器分配的 ID。只有用户名和密码时请选择账号登录。</div>
      <div style="margin-top:12px;padding-top:10px;border-top:1px solid var(--divider,rgba(127,127,127,.2))">
        <div class="set-hint" style="margin-bottom:6px">账号密码登录（对齐上游 signIn，需 HTTPS 或本机地址）</div>
        <div style="display:flex;gap:8px">
          <input id="ms-username" class="dialog-input" placeholder="用户名" style="flex:1" value="${escapeHtml(existing?.userName ?? '')}" />
          <input id="ms-password" class="dialog-input" placeholder="密码" type="password" style="flex:1" />
        </div>
      </div>
      <div id="ms-test" class="set-hint" style="min-height:18px;margin-top:8px"></div>
      <div class="dialog__actions">
        <button class="btn-ghost" data-login>账号登录</button>
        <button class="btn-ghost" data-test>测试连接</button>
        <button class="btn-ghost" data-close>取消</button>
        <button class="btn-primary" data-save>保存</button>
      </div>
    </div>`;
    document.body.appendChild(el);
    let kind = existing?.kind === 'emby' ? 'emby' : 'jellyfin';
    el.querySelectorAll<HTMLElement>('[data-kind]').forEach((b) =>
      b.addEventListener('click', () => {
        kind = b.dataset.kind ?? 'jellyfin';
        el.querySelectorAll('[data-kind]').forEach((x) => x.classList.remove('is-active'));
        b.classList.add('is-active');
      }),
    );
    const draft = (): MediaServer => ({
      id: existing?.id ?? `${kind}-${(el.querySelector<HTMLInputElement>('#ms-url')?.value ?? '').trim()}`,
      kind,
      name: (el.querySelector<HTMLInputElement>('#ms-name')?.value ?? '').trim(),
      baseUrl: (el.querySelector<HTMLInputElement>('#ms-url')?.value ?? '').trim(),
      apiKey: (el.querySelector<HTMLInputElement>('#ms-key')?.value ?? '').trim(),
      userId: (el.querySelector<HTMLInputElement>('#ms-user')?.value ?? '').trim(),
      userName: (el.querySelector<HTMLInputElement>('#ms-username')?.value ?? '').trim(),
    });
    el.querySelector('[data-login]')?.addEventListener('click', async () => {
      const t = el.querySelector<HTMLElement>('#ms-test')!;
      const username = (el.querySelector<HTMLInputElement>('#ms-username')?.value ?? '').trim();
      const password = (el.querySelector<HTMLInputElement>('#ms-password')?.value ?? '').trim();
      if (!draft().baseUrl) { t.textContent = '请先填写服务器地址'; return; }
      if (!username || !password) { t.textContent = '请填写用户名和密码'; return; }
      t.textContent = '正在登录…';
      try {
        const logged = await mediaSignIn(draft(), username, password);
        (el.querySelector<HTMLInputElement>('#ms-key')!).value = logged.apiKey ?? '';
        (el.querySelector<HTMLInputElement>('#ms-user')!).value = logged.userId ?? '';
        (el.querySelector<HTMLInputElement>('#ms-username')!).value = logged.userName ?? username;
        t.textContent = `登录成功：${logged.userName || username}`;
      } catch (e) { t.textContent = `登录失败：${String(e)}`; }
    });
    el.querySelector('[data-test]')?.addEventListener('click', async () => {
      const t = el.querySelector<HTMLElement>('#ms-test')!;
      t.textContent = '正在连接…';
      try {
        // 系统信息可读不代表能访问所填用户的媒体库，直接按当前凭据打开媒体库（对齐上游）。
        const opened = await mediaOpenLibraries(draft());
        (el.querySelector<HTMLInputElement>('#ms-user')!).value = opened.server.userId ?? '';
        t.textContent = `连接成功，可访问 ${opened.libraries.length} 个媒体库`;
      } catch (e) { t.textContent = `连接失败：${String(e)}`; }
    });
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
    el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });
    el.querySelector('[data-save]')?.addEventListener('click', async () => {
      const s = draft();
      if (!s.baseUrl) return;
      const list = [...(store.state?.mediaServers ?? []).filter((x) => x.id !== s.id), s];
      await store.patch({ mediaServers: list });
      el.remove();
      root.innerHTML = renderMediaLibrary(store.state, 'server');
      bindMediaLibrary(root, handlers);
    });
  };

  root.querySelector<HTMLElement>('[data-media-privacy]')?.addEventListener('click', () => openMediaLibraryDialog());
  root.querySelectorAll<HTMLElement>('[data-media-add]').forEach((b) =>
    b.addEventListener('click', () => addServer()),
  );

  root.querySelectorAll<HTMLElement>('[data-media-server]').forEach((row) => {
    row.addEventListener('click', async () => {
      const s = servers.find((x) => x.id === row.dataset.mediaServer);
      if (!s) return;
      body.innerHTML = '<div class="sub-loading">正在读取媒体库…</div>';
      try {
        const opened = await mediaOpenLibraries(s);
        let active = opened.server;
        // 只保存已由当前凭据和媒体库读取共同确认的 ID（对齐上游 openLibraries）。
        if (active.userId !== s.userId || active.userName !== s.userName) {
          const list = (store.state?.mediaServers ?? []).map((x) => x.id === s.id ? active : x);
          await store.patch({ mediaServers: list });
        }
        openMediaBrowser(root, body, active, opened.libraries, handlers);
      } catch (e) {
        const msg = String(e);
        const auth = msg.includes('401') || msg.includes('403');
        body.innerHTML = subEmpty(icons.cloud, '读取失败', msg, `
          <div class="sub-actions" style="justify-content:center">
            ${auth ? `<button class="btn-primary" data-media-relogin>重新登录</button>
              <button class="btn-ghost" data-media-edit>编辑 API Key</button>` : ''}
            <button class="btn-ghost" data-media-retry>重试</button>
          </div>`);
        body.querySelector('[data-media-relogin]')?.addEventListener('click', () => addServer(s, true));
        body.querySelector('[data-media-edit]')?.addEventListener('click', () => addServer(s, false));
        body.querySelector('[data-media-retry]')?.addEventListener('click', () => {
          root.innerHTML = renderMediaLibrary(store.state, 'server');
          bindMediaLibrary(root, handlers);
        });
      }
    });
  });

  root.querySelector('[data-local-add]')?.addEventListener('click', async () => {
    // 安卓无目录选择器命令时用文本输入；有值时保存。
    const el = document.createElement('div');
    el.className = 'overlay';
    el.innerHTML = `<div class="dialog">
      <h2>添加文件夹</h2>
      <input id="lf-dir" class="dialog-input" placeholder="/sdcard/Movies" />
      <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" data-save>保存</button></div>
    </div>`;
    document.body.appendChild(el);
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
    el.querySelector('[data-save]')?.addEventListener('click', async () => {
      const dir = (el.querySelector<HTMLInputElement>('#lf-dir')?.value ?? '').trim();
      if (dir) await store.patch({ localMediaDirs: [...(store.state?.localMediaDirs ?? []), dir] });
      el.remove();
      root.innerHTML = renderMediaLibrary(store.state, 'local');
      bindMediaLibrary(root, handlers);
    });
  });
  root.querySelectorAll<HTMLElement>('[data-local-remove]').forEach((b) =>
    b.addEventListener('click', async () => {
      const dir = b.dataset.localRemove ?? '';
      await store.patch({ localMediaDirs: (store.state?.localMediaDirs ?? []).filter((d) => d !== dir) });
      root.innerHTML = renderMediaLibrary(store.state, 'local');
      bindMediaLibrary(root, handlers);
    }),
  );

  // 真扫描：对齐上游 LocalMediaService.scan + MediaLibraryController.folders/playlistFor。
  const paintLocalFiles = (files: LocalMediaFile[]) => {
    const box = root.querySelector<HTMLElement>('#local-files');
    if (!box) return;
    if (!files.length) {
      box.innerHTML = '<div class="sub-empty">没有扫描到视频。支持 mp4 / mkv / avi / ts / rmvb 等常见格式。</div>';
      return;
    }
    const folderOf = (p: string) => p.replace(/\\/g, '/').split('/').slice(0, -1).join('/');
    const groups = new Map<string, LocalMediaFile[]>();
    for (const f of files) {
      const key = folderOf(f.path);
      groups.set(key, [...(groups.get(key) ?? []), f]);
    }
    box.innerHTML = `<div class="sub-hint">扫描到 ${files.length} 个视频 · ${groups.size} 个文件夹（同目录按文件名自然排序连播）：</div>
      ${Array.from(groups.entries()).map(([dir, list], gi) => `
        <div class="panel__title" style="margin-top:10px">${escapeHtml(list[0]?.folder || dir)}<small>${list.length} 个文件</small></div>
        <div class="sub-list">${list.map((f) => `
          <div class="sub-list-row" data-local-row="${escapeHtml(f.path)}">
            <button class="sub-list-row__body" data-local-play="${escapeHtml(f.path)}" style="text-align:left;background:none;border:none;cursor:pointer;color:inherit;flex:1">
              <span class="sub-list-row__title">${escapeHtml(f.name)}${f.excluded ? ' · 单独播放' : ''}</span>
              <span class="sub-list-row__sub">${(f.size / 1024 / 1024).toFixed(1)} MB${(f.sidecars?.length ?? 0) ? ` · ${f.sidecars!.length} 条随片字幕` : ''}</span>
            </button>
            <button class="sub-list-row__trail" data-local-toggle="${escapeHtml(f.path)}" data-local-resource="${escapeHtml(f.resourceId ?? '')}" title="${f.excluded ? '加入播放列表' : '从播放列表移除'}">${f.excluded ? icons.plus : icons.back}</button>
          </div>`).join('')}</div>`).join('')}`;
    box.querySelectorAll<HTMLElement>('[data-local-play]').forEach((row) =>
      row.addEventListener('click', () => {
        const path = row.dataset.localPlay ?? '';
        const file = files.find((f) => f.path === path);
        if (!file) return;
        const siblings = (groups.get(folderOf(path)) ?? [])
          .filter((f) => !f.excluded)
          .map((f) => ({ name: f.name, url: f.path }));
        if (handlers.onPlayLocal) handlers.onPlayLocal(path, file.name, siblings, file.sidecars ?? []);
        else if (path) openExternal(path).catch(() => showToastDialog('无法打开该文件'));
      }),
    );
    box.querySelectorAll<HTMLElement>('[data-local-toggle]').forEach((btn) =>
      btn.addEventListener('click', async () => {
        try { paintLocalFiles(await localMediaTogglePlaylist(btn.dataset.localToggle ?? '', btn.dataset.localResource || undefined)); }
        catch (e) { showToastDialog(`更新播放列表失败：${describeAppError(e).message}`); }
      }),
    );
  };
  root.querySelector('[data-local-scan]')?.addEventListener('click', async () => {
    const btn = root.querySelector<HTMLButtonElement>('[data-local-scan]');
    const box = root.querySelector<HTMLElement>('#local-files');
    if (btn) btn.disabled = true;
    if (box) box.textContent = '正在扫描文件夹…';
    try {
      paintLocalFiles(await localMediaScan(800));
    } catch (e) {
      if (box) box.textContent = `扫描失败：${String(e)}`;
    } finally {
      if (btn) btn.disabled = false;
    }
  });
  root.querySelector('[data-local-reset]')?.addEventListener('click', async () => {
    try { paintLocalFiles(await localMediaResetIndex()); }
    catch (e) { showToastDialog(`清空索引失败：${describeAppError(e).message}`); }
  });
  // 进入本地页时自动扫描一次，避免用户还要多点一次。
  if (store.state?.localMediaDirs?.length) {
    void localMediaScan(800).then(paintLocalFiles).catch(() => {});
  }
}

/** 轻量提示（无 store 依赖，供本地文件打开失败时使用）。 */
function showToastDialog(message: string) {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog"><p>${escapeHtml(message)}</p><div class="dialog__actions"><button class="btn-primary" data-close>知道了</button></div></div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
}

/** 媒体服务器受控进度同步上下文（对齐上游 media_server_sync.dart 的四元组绑定）。 */
export interface MediaServerSyncContext {
  server: MediaServer;
  serverUserId: string;
  itemId: string;
  bindingId: string;
}

function openMediaBrowser(
  root: HTMLElement,
  body: HTMLElement,
  server: MediaServer,
  libs: MediaLibrary[],
  handlers: { onPlay: (url: string, title: string, headers?: Record<string, string>, sidecars?: import('../api').SubtitleSidecar[], extraSkip?: { intro: number; outro: number }, startAtSec?: number, sync?: MediaServerSyncContext) => void },
) {
  let libraryId = libs[0]?.id ?? '';
  let search = '';
  let currentItems: MediaItem[] = [];

  // 对齐上游 resolveEpisode：点播时先请求 PlaybackInfo 拿直链 + Authorization 头，
  // 外挂字幕流随片挂载；失败则回退旧的 streamUrl（原画直通）。
  // 同时拉取媒体服务器时间轴，只把通过区间校验的可靠片头/片尾交给播放器自动跳过。
  async function playItem(id: string, name: string, item?: MediaItem) {
    let url = await mediaStreamUrl(server, id);
    let headers: Record<string, string> | undefined;
    let sidecars: import('../api').SubtitleSidecar[] | undefined;
    try {
      const resolved = await mediaResolveEpisode(server, url);
      if (resolved?.url) {
        url = resolved.url;
        headers = resolved.headers;
        sidecars = resolved.sidecars;
      }
    } catch { /* 回退 streamUrl */ }
    let extraSkip: { intro: number; outro: number } | undefined;
    try {
      const tl = await fetchMediaServerTimeline(server, id);
      const introSec = tl.intro?.reliable ? Math.round(tl.intro.endMs / 1000) : 0;
      const outroSec = tl.outro?.reliable && tl.durationMs > 0
        ? Math.round((tl.durationMs - tl.outro.startMs) / 1000) : 0;
      if (introSec > 0 || outroSec > 0) extraSkip = { intro: introSec, outro: outroSec };
    } catch { /* 时间轴不可用时降级，不阻断播放 */ }
    // 对齐上游 media_server_playback.dart：本机历史与远端已看/进度冲突时返回 choose，
    // 不猜测起播位置；只有可信计划才带入续播位置。
    let startAtSec = 0;
    try {
      const remote = item
        ? { positionMs: item.positionMs ?? 0, played: Boolean(item.played) }
        : null;
      const decision = buildSyncDecision({ local: null, remote });
      const plan = await requestResumePlan({
        decision, serverId: server.id, itemId: id,
      });
      startAtSec = startSecFromPlan(plan);
    } catch { /* 续播计划不可用时从 0 起播 */ }
    const serverUserId = server.userId || '';
    handlers.onPlay(url, name, headers, sidecars, extraSkip, startAtSec, {
      server,
      serverUserId,
      itemId: id,
      bindingId: `local|${server.id}|${serverUserId || 'default'}`,
    });
  }

  async function showItems(parentId: string, term = '') {
    body.innerHTML = '<div class="sub-loading">正在读取媒体项…</div>';
    try {
      const items = await mediaItems(server, parentId, term);
      currentItems = items;
      renderGrid(items);
    } catch (e) {
      body.innerHTML = subEmpty(icons.cloud, '读取失败', String(e));
    }
  }

  function renderGrid(items: MediaItem[]) {
    const chips = libs.length && !search
      ? `<div class="sub-chips">${libs.map((l) => `<button class="chip ${l.id === libraryId ? 'is-active' : ''}" data-lib-id="${escapeHtml(l.id)}">${escapeHtml(l.name)}</button>`).join('')}</div>`
      : '';
    if (!items.length) {
      body.innerHTML = `${chips}${subEmpty(icons.play, '这个媒体库是空的', '换个媒体库，或用上方搜索。')}`;
    } else {
      body.innerHTML = `${chips}<div class="sub-grid">${items.map((it) => {
        const img = mediaImageUrl(server, it.id).catch(() => '');
        void img.then((url) => {
          const node = body.querySelector<HTMLImageElement>(`[data-media-img="${CSS.escape(it.id)}"]`);
          if (node && url) node.src = url;
        });
        const sub = [it.subtitle, it.seriesName].filter(Boolean).join(' · ');
        return `<button class="sub-card" data-media-item="${escapeHtml(it.id)}" data-name="${escapeHtml(it.name)}" data-series="${it.isSeries ? '1' : '0'}">
          <span class="sub-card__poster"><span class="sub-card__ph">${icons.play}</span></span>
          <span class="sub-card__title">${escapeHtml(it.name)}</span>
          ${sub ? `<span class="sub-card__sub">${escapeHtml(sub)}</span>` : ''}
        </button>`;
      }).join('')}</div>`;
    }
    body.querySelectorAll<HTMLElement>('[data-lib-id]').forEach((b) =>
      b.addEventListener('click', () => { libraryId = b.dataset.libId ?? ''; void showItems(libraryId); }),
    );
    body.querySelectorAll<HTMLElement>('[data-media-item]').forEach((card) =>
      card.addEventListener('click', async () => {
        const id = card.dataset.mediaItem ?? '';
        const name = card.dataset.name ?? '';
        if (card.dataset.series === '1') {
          body.innerHTML = '<div class="sub-loading">正在读取剧集…</div>';
          try {
            const eps = await mediaEpisodes(server, id);
            if (!eps.length) { body.innerHTML = subEmpty(icons.play, '这部剧还没有可播放的集', ''); return; }
            body.innerHTML = `${subHeader(name, `${eps.length} 集`, '')}
              <div class="sub-list">${eps.map((ep, i) => `<button class="sub-list-row" data-ep-id="${escapeHtml(ep.id)}" data-ep-name="${escapeHtml(ep.name)}">
                <span class="sub-list-row__icon">${icons.play}</span>
                <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(`S${String(ep.seasonNumber ?? 0).padStart(2, '0')} E${String(ep.episodeNumber ?? 0).padStart(2, '0')} · ${ep.name}`)}</span>
                ${ep.played ? '<span class="sub-list-row__sub">已看完</span>' : ''}</span>
              </button>`).join('')}</div>`;
            bindSubBack(body, () => void showItems(libraryId, search));
            body.querySelectorAll<HTMLElement>('[data-ep-id]').forEach((b) =>
              b.addEventListener('click', async () => {
                await playItem(b.dataset.epId ?? '', b.dataset.epName ?? name,
                  eps.find((e) => e.id === b.dataset.epId));
              }),
            );
          } catch (e) { body.innerHTML = subEmpty(icons.cloud, '读取剧集失败', String(e)); }
        } else {
          await playItem(id, name, currentItems.find((i) => i.id === id));
        }
      }),
    );
  }

  body.innerHTML = `
    <div class="sub-search">${icons.search}<input id="media-q" placeholder="搜索媒体库" /></div>
    <div id="media-grid-host"></div>`;
  const q = body.querySelector<HTMLInputElement>('#media-q')!;
  q.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') { search = q.value.trim(); void showItems(search ? '' : libraryId, search); }
  });
  void showItems(libraryId);
}

/* ============================================================
 * 3. 下载管理（video_downloads_page.dart / downloads_page.dart）
 * ============================================================ */
const DL_STATUS_LABEL: Record<string, string> = {
  queued: '排队中', downloading: '下载中', paused: '已暂停',
  completed: '已完成', failed: '失败', cancelled: '已取消',
};
const DL_FAIL_HINT: Record<string, string> = {
  network: '网络连接中断，可点「继续」续传',
  http: '服务器返回错误，可稍后重试',
  diskFull: '磁盘空间不足，已保留可恢复部分',
  unsupportedLive: '直播 / HLS 流不支持离线下载',
  other: '下载失败，可稍后重试',
};

export function renderDownloads(state: AppState | null): string {
  const records = state?.downloadRecords ?? [];
  const done = records.filter((r) => r.status === 'completed').length;
  const active = records.filter((r) => r.status === 'downloading' || r.status === 'queued').length;
  return `
    <div class="page sub-page" id="page-downloads">
      ${subHeader('下载管理', '', `<button class="btn-primary" data-dl-add title="添加任务">${icons.plus} 添加任务</button><button class="icon-btn" data-dl-open-dir title="打开下载目录">${icons.folder ?? icons.download}</button><button class="icon-btn" data-dl-clear title="批量操作">${icons.list}</button>`)}
      <div class="sub-body" id="download-body">
        <div class="dl-bulk-bar">
          <button class="btn-ghost" data-dl-pause-all>全部暂停</button>
          <button class="btn-ghost" data-dl-resume-all>全部继续</button>
          <button class="btn-ghost" data-dl-clear-finished>清空已结束</button>
          <button class="btn-ghost" data-dl-categories>离线下载分类</button>
          <span class="dl-speed" id="dl-speed">下载速度 0 B/s · 上传速度 0 B/s</span>
        </div>
        <div class="dl-summary">
          <div class="dl-metric"><strong>${records.length}</strong><span>任务</span></div>
          <div class="dl-metric"><strong>${active}</strong><span>下载中</span></div>
          <div class="dl-metric"><strong>${done}</strong><span>已完成</span></div>
          <div class="dl-metric"><strong>↓ / ↑</strong><span>下载速度 / 上传速度</span></div>
        </div>
        <div class="sub-section-head">手动下载 ${records.length ? `<span class="dl-badge">${records.length} 个</span>` : ''}</div>
        ${
          records.length
            ? `<div class="sub-list">${records.map((r) => {
                const st = r.status ?? 'queued';
                const pct = Math.round((r.progress ?? 0) * 100);
                const canPause = st === 'downloading' || st === 'queued';
                const canResume = st === 'paused' || st === 'cancelled' || st === 'failed';
                const failHint = r.failureCode ? (DL_FAIL_HINT[r.failureCode] ?? '') : '';
                return `
                <div class="sub-list-row" data-dl-row="${escapeHtml(r.id)}">
                  <span class="sub-list-row__icon">${icons.download}</span>
                  <span class="sub-list-row__body">
                    <span class="sub-list-row__title">${escapeHtml(r.title)}</span>
                    <span class="sub-list-row__sub" data-dl-sub>${DL_STATUS_LABEL[st] ?? escapeHtml(st)}${r.stage ? ` · ${escapeHtml(r.stage)}` : ''} · ${formatBytes(r.size ?? 0)}${r.totalBytes ? ` / ${formatBytes(r.totalBytes)}` : ''}${failHint ? ` · ${escapeHtml(failHint)}` : ''}${r.sha256 ? ` · SHA256 ${escapeHtml(r.sha256.slice(0, 12))}…` : ''}</span>
                    <span class="dl-progress"><span style="width:${pct}%"></span></span>
                  </span>
                  <span class="dl-row__actions">
                    ${canPause ? `<button class="icon-btn" data-dl-pause="${escapeHtml(r.id)}" title="暂停">❚❚</button>` : ''}
                    ${canResume ? `<button class="icon-btn" data-dl-resume="${escapeHtml(r.id)}" title="继续/重试">▶</button>` : ''}
                    ${st === 'downloading' ? `<button class="icon-btn" data-dl-cancel="${escapeHtml(r.id)}" title="取消">✕</button>` : ''}
                    <button class="icon-btn" data-dl-remove="${escapeHtml(r.id)}" title="删除任务和文件">${icons.delete}</button>
                  </span>
                </div>`;
              }).join('')}</div>`
            : subEmpty(icons.download, '还没有下载记录', '在播放器底栏点「下载」按钮，即可把当前视频保存到本机下载目录；断点可续传。')
        }
        <div class="sub-hint" id="dl-dir-hint" style="padding:14px">下载目录：应用数据目录 / downloads</div>
      </div>
    </div>`;
}

function formatBytes(n: number): string {
  if (n <= 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB'];
  let v = n; let i = 0;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  return `${v >= 100 || i === 0 ? Math.round(v) : v.toFixed(1)} ${units[i]}`;
}

/** 重新渲染下载页（操作后刷新状态/按钮）。 */
function refreshDownloads(root: HTMLElement, onBack: () => void) {
  const host = root.closest<HTMLElement>('#page-host') ?? root.parentElement!;
  host.innerHTML = renderDownloads(store.state);
  bindDownloads(host, onBack);
}

/** 从 store 里取某条下载记录。 */
function findDownload(id: string) {
  return (store.state?.downloadRecords ?? []).find((r) => r.id === id);
}

/** 下载/上传速度显示（对齐上游 downloads_page：按 download-progress 字节差实时计算）。 */
let dlSpeedLastAt = 0;
let dlSpeedLastBytes = 0;
let dlSpeedBound = false;
function bindDownloadSpeedMeter() {
  if (dlSpeedBound) return;
  dlSpeedBound = true;
  void listen<{ id: string; receivedBytes: number; status: string }>('download-progress', () => {
    const now = Date.now();
    const bytes = (store.state?.downloadRecords ?? []).reduce((a, r) => a + (r.status === 'downloading' ? (r.size ?? 0) : 0), 0);
    const dt = (now - dlSpeedLastAt) / 1000;
    const bps = dt > 0.15 && bytes >= dlSpeedLastBytes ? Math.max(0, (bytes - dlSpeedLastBytes) / dt) : 0;
    dlSpeedLastAt = now;
    dlSpeedLastBytes = bytes;
    const el = document.querySelector<HTMLElement>('#dl-speed');
    if (el) el.textContent = `下载速度 ${formatBytes(bps)}/s · 上传速度 0 B/s`;
  }).catch(() => {});
}

export function bindDownloads(root: HTMLElement, onBack: () => void) {
  bindSubBack(root, onBack);
  bindDownloadSpeedMeter();

  root.querySelector('[data-dl-open-dir]')?.addEventListener('click', () => {
    void downloadOpenDir();
  });

  root.querySelector('[data-dl-add]')?.addEventListener('click', () => {
    const el = document.createElement('div');
    el.className = 'overlay';
    el.innerHTML = `<div class="dialog">
      <h2>添加任务</h2>
      <p>https://… 或 magnet:?xt=urn:btih:…</p>
      <div class="search-bar"><input id="dl-add-input" placeholder="https://… 或 magnet:?xt=urn:btih:…" /></div>
      <div class="set-mini-hint" id="dl-add-hint"></div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" data-save>添加</button></div>
    </div>`;
    document.body.appendChild(el);
    const input = el.querySelector<HTMLInputElement>('#dl-add-input')!;
    const hint = el.querySelector<HTMLElement>('#dl-add-hint')!;
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
    el.querySelector('[data-save]')?.addEventListener('click', async () => {
      const url = input.value.trim();
      const r = await V335UiParityOpsHandle({ action: 'parseDownloadInput', input: url }).catch(() => ({ ok: false, error: '校验失败' }));
      if (r.ok !== true) { hint.textContent = String(r.error ?? ''); hint.classList.add('is-error'); return; }
      const id = `manual-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
      const title = url.length > 72 ? `${url.slice(0, 72)}…` : url;
      await downloadStart(id, url, title);
      await store.patch({ downloadRecords: [...(store.state?.downloadRecords ?? []), { id, title, url, status: 'downloading', size: 0, progress: 0 }] });
      el.remove();
      refreshDownloads(root, onBack);
    });
  });

  root.querySelector('[data-dl-pause-all]')?.addEventListener('click', async () => {
    const list = (store.state?.downloadRecords ?? []).filter((r) => r.status === 'downloading' || r.status === 'queued');
    for (const r of list) await downloadPause(r.id).catch(() => {});
    if (list.length) await store.patch({ downloadRecords: (store.state?.downloadRecords ?? []).map((r) => list.some((x) => x.id === r.id) ? { ...r, status: 'paused' } : r) });
    refreshDownloads(root, onBack);
  });
  root.querySelector('[data-dl-resume-all]')?.addEventListener('click', async () => {
    const list = (store.state?.downloadRecords ?? []).filter((r) => r.status === 'paused' || r.status === 'cancelled' || r.status === 'failed');
    for (const r of list) await downloadResume(r.id, r.url, r.title, r.headers ?? {}).catch(() => {});
    if (list.length) await store.patch({ downloadRecords: (store.state?.downloadRecords ?? []).map((r) => list.some((x) => x.id === r.id) ? { ...r, status: 'downloading' } : r) });
    refreshDownloads(root, onBack);
  });
  root.querySelector('[data-dl-categories]')?.addEventListener('click', () => openOfflineCategoriesDialog({ onChanged: () => refreshDownloads(root, onBack) }));
  root.querySelector('[data-dl-clear-finished]')?.addEventListener('click', async () => {
    const list = (store.state?.downloadRecords ?? []).filter((r) => ['completed', 'cancelled', 'failed'].includes(r.status));
    if (!list.length) return;
    await store.patch({ downloadRecords: (store.state?.downloadRecords ?? []).filter((r) => !list.some((x) => x.id === r.id)) });
    refreshDownloads(root, onBack);
  });

  // 暂停：保留 .part，可继续。
  root.querySelectorAll<HTMLButtonElement>('[data-dl-pause]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const id = btn.dataset.dlPause!;
      void downloadPause(id).then(() => {
        const records = store.state?.downloadRecords ?? [];
        const next = records.map((r) => r.id === id ? { ...r, status: 'paused' } : r);
        return store.patch({ downloadRecords: next });
      }).then(() => refreshDownloads(root, onBack));
    });
  });

  // 继续/重试：同一 id + 原 url/headers 触发断点续传。
  root.querySelectorAll<HTMLButtonElement>('[data-dl-resume]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const id = btn.dataset.dlResume!;
      const rec = findDownload(id);
      if (!rec) return;
      void downloadResume(id, rec.url, rec.title, rec.headers ?? {}).then(() => {
        const records = store.state?.downloadRecords ?? [];
        const next = records.map((r) => r.id === id ? { ...r, status: 'downloading' } : r);
        return store.patch({ downloadRecords: next });
      }).then(() => refreshDownloads(root, onBack));
    });
  });

  // 取消：停止任务（保留 .part）。
  root.querySelectorAll<HTMLButtonElement>('[data-dl-cancel]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const id = btn.dataset.dlCancel!;
      void downloadCancel(id).then(() => {
        const records = store.state?.downloadRecords ?? [];
        const next = records.map((r) => r.id === id ? { ...r, status: 'cancelled' } : r);
        return store.patch({ downloadRecords: next });
      }).then(() => refreshDownloads(root, onBack));
    });
  });

  // 删除：删除任务记录 + 本机文件（Rust 侧只允许删受控下载目录内文件）。
  root.querySelectorAll<HTMLButtonElement>('[data-dl-remove]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const id = btn.dataset.dlRemove!;
      void downloadRemove(id).then(() => {
        const next = (store.state?.downloadRecords ?? []).filter((r) => r.id !== id);
        return store.patch({ downloadRecords: next });
      }).then(() => refreshDownloads(root, onBack));
    });
  });

  root.querySelector('[data-dl-clear]')?.addEventListener('click', () => {
    const el = document.createElement('div');
    el.className = 'overlay';
    el.innerHTML = `<div class="dialog">
      <h2>批量操作</h2>
      <p class="set-mini-hint" id="dl-scope-hint">对齐上游 download_scope.dart：清除前会预览作用域与跳过原因，并逐条校验受控目录、链接/联接与播放占用。</p>
      <div class="dialog__actions">
        <button class="btn-ghost" data-clear-files>清除全部任务与文件</button>
        <button class="btn-ghost" data-clear>清除全部记录（保留文件）</button>
        <button class="btn-ghost" data-close>取消</button>
      </div>
    </div>`;
    document.body.appendChild(el);
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
    el.querySelector('[data-clear]')?.addEventListener('click', async () => {
      await store.patch({ downloadRecords: [] });
      el.remove();
      refreshDownloads(root, onBack);
    });
    el.querySelector('[data-clear-files]')?.addEventListener('click', async () => {
      const records = (store.state?.downloadRecords ?? []).map((r) => ({
        id: r.id,
        title: r.title,
        filePath: r.path ?? '',
        estimatedBytes: r.size ?? 0,
        resourceKind: 'offlineCopy',
        ownership: 'member',
        memberId: 'local',
        retained: false,
        scopeKind: '',
        subscriptionId: '',
        mediaScopeId: '',
      }));
      const plan = await downloadScopePreview({
        scope: { memberId: 'local' }, records, deleteFiles: true,
      }).catch(() => null);
      const hint = el.querySelector<HTMLElement>('#dl-scope-hint');
      if (hint) {
        hint.textContent = plan
          ? `预览：可清理 ${plan.actionableCount} 个，预计回收 ${formatBytes(plan.estimatedBytes)}${plan.skipSummaryText ? `；跳过 ${plan.skipSummaryText}` : ''}`
          : '清理预览失败，未删除任何文件';
      }
      if (!plan || !plan.actionableCount) return;
      for (const item of plan.items.filter((i) => i.actionable)) {
        await downloadRemove(item.recordId).catch(() => {});
      }
      await store.patch({ downloadRecords: [] });
      el.remove();
      refreshDownloads(root, onBack);
    });
  });
}

/* ============================================================
 * 4. 多端同步（sync_page.dart）
 * ============================================================ */
export function renderSync(state: AppState | null): string {
  const s = state?.syncSettings ?? {};
  const webdavs = state?.webdavs ?? [];
  const last = s.lastSyncAt ? new Date(s.lastSyncAt).toLocaleString('zh-CN') : '还没有同步过';
  return `
    <div class="page sub-page" id="page-sync">
      ${subHeader('多端同步')}
      <div class="sub-body">
        <p class="sub-hint">同步观看历史、收藏与片头片尾设置。历史使用版本号 + 墓碑合并，删除与清空不会被另一台设备的旧数据复活；收藏与片头片尾按更新时间取新。</p>
        <div class="sub-card">
          <div class="sub-card__head">${icons.devices} 本机</div>
          <div class="sub-field"><label>设备名</label><input id="sync-device" class="dialog-input" placeholder="留空则使用系统主机名" value="${escapeHtml(s.deviceName ?? '')}" /><button class="btn-ghost" data-sync-device>保存</button></div>
          <div class="sub-field"><label>局域网配对码</label><code>${escapeHtml(s.lanToken || '未生成')}</code></div>
        </div>
        <div class="sub-card">
          <div class="sub-card__head">${icons.devices} 局域网同步</div>
          <p class="sub-hint">同一 WiFi 下的两台 MisaTV 直接互相同步历史 / 收藏 / 片头片尾 / 订阅名，不需要 WebDAV。同步包必须带配对码，服务只监听局域网、不做公网映射。</p>
          <div class="sub-field"><label>对方地址</label><input id="lan-peer" class="dialog-input" list="lan-peers" placeholder="http://192.168.1.8:9979" /><datalist id="lan-peers"></datalist></div>
          <div class="sub-field"><label>配对码</label><input id="lan-token" class="dialog-input" value="${escapeHtml(s.lanToken || '')}" placeholder="与对方设备一致" /></div>
          <div class="sub-hint" id="lan-status">正在读取本机服务状态…</div>
          <div class="sub-actions">
            <button class="btn-ghost" data-lan-start>${icons.play} 开启本机接收</button>
            <button class="btn-ghost" data-lan-stop>${icons.power} 停止</button>
            <button class="btn-primary" data-lan-sync>${icons.refresh} 立即同步</button>
          </div>
          <div class="sub-hint" id="lan-result" style="min-height:18px"></div>
        </div>
        <div class="sub-card">
          <div class="sub-card__head">${icons.cloud} WebDAV 同步</div>
          ${
            webdavs.length
              ? `<div class="sub-field"><label>服务器</label><select id="sync-server" class="dialog-input">${webdavs.map((w) => `<option value="${escapeHtml(w.url)}">${escapeHtml(w.name || w.url)}</option>`).join('')}</select></div>`
              : '<p class="sub-hint">还没有 WebDAV 服务器。请到「设置 → 网盘与数据 → WebDAV」添加。</p>'
          }
          <div class="sub-field"><label>远端文件路径</label><input id="sync-path" class="dialog-input" value="${escapeHtml(s.remotePath || '/MisaTV/sync.json')}" /></div>
          <div class="sub-hint">${escapeHtml(last)}${s.davServerUrl ? ` · 服务器 ${escapeHtml(s.davServerUrl)}` : ''}</div>
          <div class="sub-actions">
            <button class="btn-primary" data-sync-now ${webdavs.length ? '' : 'disabled'}>${icons.refresh} 立即同步</button>
            <button class="btn-ghost" data-sync-upload-subs ${webdavs.length ? '' : 'disabled'}>${icons.cloud} 上传订阅链接</button>
            <button class="btn-ghost" data-sync-import-subs ${webdavs.length ? '' : 'disabled'}>${icons.cloud} 导入远端订阅</button>
          </div>
          <div class="sub-hint" id="sync-result" style="min-height:18px"></div>
          <p class="sub-hint">同步只传观看历史 / 收藏 / 片头片尾 / 订阅名称，且历史用版本号 + 墓碑合并——删除与清空不会被另一台设备的旧数据复活。订阅链接需单独上传，可能含访问令牌，请只用可信的私人 WebDAV。</p>
        </div>
        <div class="sub-card">
          <div class="sub-card__head">${icons.cloud} 一起看房间</div>
          <div class="sub-field"><label>我的昵称</label><input id="sync-user" class="dialog-input" value="观众" /></div>
          <div class="sub-field"><label>房间名</label><input id="sync-room" class="dialog-input" placeholder="新建房间" /></div>
          <div class="sub-actions"><button class="btn-primary" data-sync-create>${icons.plus} 创建房间</button></div>
          <div id="sync-rooms"></div>
        </div>
        <div class="sub-card">
          <div class="sub-card__head">${icons.devices} 设备流转</div>
          <p class="sub-hint">在播放器里点「流转」，选择同一局域网的另一台 MisaTV，就能把正在看的这一集推过去接着播。</p>
          <p class="sub-hint">· 像投屏一样是一次性操作：点一次用一次，不常驻后台广播。<br/>
          · 只传「播放地址 + 片名/集数」，不传订阅与账号凭据。<br/>
          · 接收方播完退出后，若已配置 WebDAV 同步，会自动同步一次观看历史。</p>
        </div>
        <div class="sub-card" id="tv-assist-card">
          <div class="sub-card__head">${icons.devices} 手机协助（对齐上游 tv_assist）</div>
          <p class="sub-hint">让手机与本机连到同一可信局域网，用手机浏览器辅助搜索、选片与遥控，少用键鼠输入。服务需手动开启，用完可随时停止。</p>
          <div class="sub-actions">
            <button class="btn-primary" data-tv-assist-toggle id="tv-assist-toggle">${icons.play} 开启手机协助</button>
            <button class="btn-ghost" data-tv-assist-refresh id="tv-assist-refresh" style="display:none">${icons.refresh} 刷新配对码</button>
          </div>
          <div id="tv-assist-session" class="tv-assist-session" style="display:none">
            <div class="sub-field"><label>手机访问地址</label><code id="tv-assist-addr">${escapeHtml(tvAssistAddress())}</code></div>
            <div class="sub-field"><label>配对短码</label><code class="tv-assist-code" id="tv-assist-code">——</code></div>
            <div class="sub-field"><label>会话状态</label><span id="tv-assist-phase">未开启</span></div>
            <div class="sub-field"><label>已连接设备</label><span id="tv-assist-device">无</span></div>
            <p class="sub-hint" id="tv-assist-last">尚无动作记录。</p>
          </div>
          <p class="sub-hint" id="tv-assist-help">1. 点「开启手机协助」；2. 手机连同一局域网，浏览器打开上方地址（端口 19880）；3. 输入 6 位短码，在本机核对确认码后点「批准」；4. 之后可在手机上搜索、选片、遥控，提交地址类操作需本机确认；5. 用完点「结束会话」。<br/>注：仅在可信局域网使用，会话 30 分钟或空闲 10 分钟自动失效。</p>
        </div>
      </div>
    </div>`;
}

/** 获取本机局域网地址（供手机协助面板展示，对齐上游 19880 端口）。 */
function tvAssistAddress(): string {
  // 浏览器预览态无网络接口信息；桌面端给出提示，实际连接以本机 IP:端口为准。
  return 'http://<本机局域网IP>:19880/assist/';
}

/** 手机协助会话管理（对齐上游 tv_assist_page / tv_assist_panel）。 */
function bindTvAssist(root: HTMLElement) {
  const toggleBtn = root.querySelector<HTMLButtonElement>('#tv-assist-toggle');
  const refreshBtn = root.querySelector<HTMLButtonElement>('#tv-assist-refresh');
  const sessionBox = root.querySelector<HTMLElement>('#tv-assist-session');
  const phaseEl = root.querySelector<HTMLElement>('#tv-assist-phase');
  const deviceEl = root.querySelector<HTMLElement>('#tv-assist-device');
  const codeEl = root.querySelector<HTMLElement>('#tv-assist-code');
  const lastEl = root.querySelector<HTMLElement>('#tv-assist-last');
  if (!toggleBtn || !sessionBox || !phaseEl || !deviceEl || !codeEl) return;

  let running = false;
  let pollTimer = 0;
  let confirmShown = '';

  const phaseText = (s: TvAssistState): string => {
    switch (s.phase) {
      case 'waitingScan': return `等待手机扫码 · 剩余 ${Math.ceil((s.remainingMs ?? 0) / 1000)}s`;
      case 'waitingConfirm': return '等待本机确认配对';
      case 'connected': return `已连接 · 剩余 ${Math.ceil((s.remainingMs ?? 0) / 60000)} 分钟`;
      case 'ended': return '已结束';
      case 'expired': return '已过期';
      default: return '未开启';
    }
  };

  const paint = (s: TvAssistState) => {
    running = s.phase !== 'off';
    phaseEl.textContent = phaseText(s);
    deviceEl.textContent = s.phoneLabel || '无';
    codeEl.textContent = s.shortCode || '——';
    sessionBox.style.display = running ? '' : 'none';
    if (refreshBtn) refreshBtn.style.display = running ? '' : 'none';
    toggleBtn.innerHTML = running ? `${icons.power} 结束会话` : `${icons.play} 开启手机协助`;
    toggleBtn.className = running ? 'btn-ghost' : 'btn-primary';
  };

  const showPending = async () => {
    const list = await tvAssistPending().catch(() => [] as TvAssistPairRequest[]);
    const p = list[0];
    if (!p || confirmShown === p.requestId) return;
    confirmShown = p.requestId;
    const mask = document.createElement('div');
    mask.className = 'dlg-mask';
    mask.innerHTML = `<div class="dlg-card">
      <div class="dlg-title">手机协助配对请求</div>
      <p class="sub-hint">有设备请求连接本机（${escapeHtml(p.addressHint)}）。请核对手机端显示的确认码与下方一致后批准：</p>
      <div class="tv-assist-verify">${escapeHtml(p.verifyCode)}</div>
      <p class="sub-hint">设备：${escapeHtml(p.phoneLabel)}${p.switchRequest ? ' · 更换手机请求' : ''}</p>
      <div class="dlg-actions">
        <button class="btn-tonal" data-na-reject>拒绝</button>
        <button class="btn-primary" data-na-approve>批准连接</button>
      </div>
    </div>`;
    document.body.appendChild(mask);
    const close = () => { mask.remove(); };
    mask.querySelector('[data-na-approve]')?.addEventListener('click', async () => {
      const { state } = await tvAssistApprove(p.requestId);
      paint(state); close();
    });
    mask.querySelector('[data-na-reject]')?.addEventListener('click', async () => {
      const state = await tvAssistReject(p.requestId);
      paint(state); close();
    });
  };

  toggleBtn.addEventListener('click', async () => {
    if (running) {
      paint(await tvAssistStop());
      window.clearInterval(pollTimer);
    } else {
      paint(await tvAssistStart());
      window.clearInterval(pollTimer);
      pollTimer = window.setInterval(() => {
        void tvAssistState().then(paint).catch(() => {});
        void showPending().catch(() => {});
      }, 1500);
    }
  });

  refreshBtn?.addEventListener('click', async () => paint(await tvAssistRefresh()));

  // 立即拉取当前状态（例如从二级页返回时恢复面板）。
  void tvAssistState().then((s) => {
    paint(s);
    if (running) {
      window.clearInterval(pollTimer);
      pollTimer = window.setInterval(() => {
        void tvAssistState().then(paint).catch(() => {});
        void showPending().catch(() => {});
      }, 1500);
    }
  }).catch(() => {});
}

export function bindSync(root: HTMLElement, onBack: () => void) {
  bindSubBack(root, onBack);
  const patch = (p: Partial<NonNullable<AppState['syncSettings']>>) =>
    store.patch({ syncSettings: { ...(store.state?.syncSettings ?? {}), ...p } });

  // 手机协助：异步填充本机真实局域网地址（render 是同步的，无法直接 await）。
  void downloadLocalIp().then((ip) => {
    const addr = root.querySelector<HTMLElement>('#tv-assist-addr');
    if (addr) addr.textContent = `http://${ip}:19880/assist/`;
  }).catch(() => { /* 预览态无网络接口，保留占位提示 */ });

  bindTvAssist(root);

  root.querySelector('[data-sync-device]')?.addEventListener('click', async () => {
    await patch({ deviceName: root.querySelector<HTMLInputElement>('#sync-device')?.value.trim() ?? '' });
  });
  const resultEl = root.querySelector<HTMLElement>('#sync-result')!;
  const setResult = (msg: string) => { if (resultEl) resultEl.textContent = msg; };

  // 局域网同步（对齐上游 syncViaLan / LanServer）：本机服务状态 + 对端同步。
  const lanResultEl = root.querySelector<HTMLElement>('#lan-result');
  const setLanResult = (msg: string) => { if (lanResultEl) lanResultEl.textContent = msg; };
  const paintLan = async () => {
    const statusEl = root.querySelector<HTMLElement>('#lan-status');
    if (!statusEl) return;
    try {
      const [st, ips] = await Promise.all([lanStatus(), lanAddresses()]);
      const base = st.running ? `http://${ips[0] ?? '127.0.0.1'}:${st.port}` : '未启动';
      statusEl.textContent = `本机接收服务：${st.running ? '已开启' : '未开启'} · 地址 ${base} · 已发现 ${st.devices.length} 台设备`;
      const list = root.querySelector<HTMLDataListElement>('#lan-peers');
      if (list) {
        list.innerHTML = st.devices.map((d: LanDevice) =>
          `<option value="${escapeHtml(d.baseUrl ?? `http://${d.host}:${d.port}`)}">${escapeHtml(d.name)}</option>`).join('');
      }
    } catch (e) {
      statusEl.textContent = `读取局域网状态失败：${String(e)}`;
    }
  };
  void paintLan();
  root.querySelector('[data-lan-start]')?.addEventListener('click', async () => {
    try {
      const port = await lanStartServer();
      setLanResult(`本机接收已开启，端口 ${port}`);
      await paintLan();
    } catch (e) { setLanResult(`开启失败：${String(e)}`); }
  });
  root.querySelector('[data-lan-stop]')?.addEventListener('click', async () => {
    await lanStopServer().catch(() => {});
    setLanResult('本机接收已停止');
    await paintLan();
  });
  root.querySelector('[data-lan-sync]')?.addEventListener('click', async () => {
    const baseUrl = root.querySelector<HTMLInputElement>('#lan-peer')?.value.trim() ?? '';
    const token = root.querySelector<HTMLInputElement>('#lan-token')?.value.trim() ?? '';
    if (!baseUrl || !token) { setLanResult('请填写对方地址和配对码'); return; }
    await patch({ lanToken: token });
    setLanResult('正在同步…');
    try {
      const report = await lanSync(baseUrl, token);
      const detail = [
        report.historyAccepted ? `历史 ${report.historyAccepted}` : '',
        report.favoritesChanged ? `收藏 ${report.favoritesChanged}` : '',
        report.skipsChanged ? `片头片尾 ${report.skipsChanged}` : '',
        report.profileNamesChanged ? `订阅名 ${report.profileNamesChanged}` : '',
      ].filter(Boolean).join('、');
      setLanResult(detail ? `已合并 ${detail}，并写回对端` : '两端数据已一致，无需合并');
      await paintLan();
    } catch (e) { setLanResult(`同步失败：${String(e)}`); }
  });

  // 选中的 WebDAV 服务器（对应设置页 webdavs 列表）。
  const chosenServer = () => {
    const sel = root.querySelector<HTMLSelectElement>('#sync-server');
    const url = sel?.value;
    return (store.state?.webdavs ?? []).find((w) => w.url === url)
      ?? (store.state?.webdavs ?? [])[0];
  };
  const remotePath = () => root.querySelector<HTMLInputElement>('#sync-path')?.value.trim() || '/MisaTV/sync.json';
  const deviceName = () => root.querySelector<HTMLInputElement>('#sync-device')?.value.trim()
    || store.state?.syncSettings?.deviceName || '';

  // 立即同步：拉取远端 → LWW 墓碑合并 → 写回远端（对齐上游 syncViaWebDav）。
  root.querySelector('[data-sync-now]')?.addEventListener('click', async () => {
    const w = chosenServer();
    if (!w) { setResult('请先在「设置 → 网盘与数据 → WebDAV」添加服务器'); return; }
    setResult('正在同步…');
    try {
      const report = await webdavSync(
        { url: w.url, username: w.username, password: w.password },
        remotePath(), deviceName(),
      );
      const detail = [
        report.historyAccepted ? `历史 ${report.historyAccepted}` : '',
        report.favoritesChanged ? `收藏 ${report.favoritesChanged}` : '',
        report.skipsChanged ? `片头片尾 ${report.skipsChanged}` : '',
        report.profileNamesChanged ? `订阅名 ${report.profileNamesChanged}` : '',
      ].filter(Boolean).join('、');
      const summary = detail ? `已合并 ${detail}` : '本机数据已是最新，无需合并';
      const host = root.closest<HTMLElement>('#page-host') ?? root.parentElement!;
      host.innerHTML = renderSync(store.state);
      bindSync(host, onBack);
      const newResult = host.querySelector<HTMLElement>('#sync-result');
      if (newResult) newResult.textContent = `${summary}${report.pushed ? '，已写回远端' : ''}`;
    } catch (e) {
      setResult(`同步失败：${String(e)}`);
    }
  });

  // 上传订阅链接：勾选本机 http(s) 订阅 → 写远端 .subscriptions.json。
  root.querySelector('[data-sync-upload-subs]')?.addEventListener('click', async () => {
    const w = chosenServer();
    if (!w) { setResult('请先添加 WebDAV 服务器'); return; }
    const candidates = (store.state?.siteConfigs ?? [])
      .map((s) => s.api)
      .filter((u): u is string => !!u && /^https?:\/\//i.test(u) && !/\s|\\/.test(u));
    if (!candidates.length) { setResult('没有可上传的 HTTP(S) 订阅'); return; }
    const el = document.createElement('div');
    el.className = 'overlay';
    el.innerHTML = `<div class="dialog">
      <div class="dialog__title">上传订阅链接</div>
      <p class="sub-hint" style="margin:8px 0">仅上传所选名称和完整地址，保留远端其他条目。链接可能含访问令牌，请只使用可信的私人 WebDAV。</p>
      <div style="max-height:260px;overflow:auto">${candidates.map((u, i) =>
        `<label class="sub-field" style="align-items:flex-start"><input type="checkbox" data-sub="${i}" checked /><span style="word-break:break-all;font-size:12px">${escapeHtml(u)}</span></label>`
      ).join('')}</div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" data-go>上传</button></div>
    </div>`;
    document.body.appendChild(el);
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
    el.querySelector('[data-go]')?.addEventListener('click', async () => {
      const picked = Array.from(el.querySelectorAll<HTMLInputElement>('[data-sub]:checked'))
        .map((c) => candidates[Number(c.dataset.sub)]);
      el.remove();
      setResult('正在上传…');
      try {
        const n = await webdavUploadSubscriptions(
          { url: w.url, username: w.username, password: w.password }, remotePath(), picked,
        );
        setResult(`已上传 ${n} 条订阅链接`);
      } catch (e) { setResult(`上传失败：${String(e)}`); }
    });
  });

  // 导入远端订阅：列出本机缺少的链接，勾选后逐条导入。
  root.querySelector('[data-sync-import-subs]')?.addEventListener('click', async () => {
    const w = chosenServer();
    if (!w) { setResult('请先添加 WebDAV 服务器'); return; }
    setResult('正在读取远端订阅…');
    try {
      const links = await webdavReadSubscriptions(
        { url: w.url, username: w.username, password: w.password }, remotePath(),
      );
      const entries = Object.entries(links ?? {});
      if (!entries.length) { setResult('远端没有本机缺少的订阅'); return; }
      const el = document.createElement('div');
      el.className = 'overlay';
      el.innerHTML = `<div class="dialog">
        <div class="dialog__title">导入远端订阅</div>
        <p class="sub-hint" style="margin:8px 0">仅列出本机没有的链接。导入会访问所选地址，请只选择可信来源。</p>
        <div style="max-height:260px;overflow:auto">${entries.map(([u, name], i) =>
          `<label class="sub-field" style="align-items:flex-start"><input type="checkbox" data-sub="${i}" checked /><span style="word-break:break-all;font-size:12px">${escapeHtml(String(name))}<br/><small>${escapeHtml(u)}</small></span></label>`
        ).join('')}</div>
        <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" data-go>导入</button></div>
      </div>`;
      document.body.appendChild(el);
      el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
      el.querySelector('[data-go]')?.addEventListener('click', async () => {
        const picked = Array.from(el.querySelectorAll<HTMLInputElement>('[data-sub]:checked'))
          .map((c) => entries[Number(c.dataset.sub)]);
        el.remove();
        setResult('正在导入…');
        let ok = 0; const failed: string[] = [];
        for (const [u, name] of picked) {
          try { await importSubscription(u); ok++; } catch { failed.push(String(name)); }
        }
        setResult(`已导入 ${ok} 条订阅${failed.length ? `，失败：${failed.join('、')}` : ''}`);
        const host = root.closest<HTMLElement>('#page-host') ?? root.parentElement!;
        host.innerHTML = renderSync(store.state);
        bindSync(host, onBack);
      });
    } catch (e) { setResult(`读取失败：${String(e)}`); }
  });

  const rooms = root.querySelector<HTMLElement>('#sync-rooms')!;
  const renderRooms = async () => {
    try {
      const list = await syncList();
      rooms.innerHTML = list.length
        ? `<div class="sub-list">${list.map((r: SyncRoom) => `<button class="sub-list-row" data-room="${escapeHtml(r.id)}">
            <span class="sub-list-row__icon">${icons.group}</span>
            <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(r.name)}</span>
            <span class="sub-list-row__sub">${r.members.length} 人 · ${r.playing ? '播放中' : '暂停'}</span></span>
          </button>`).join('')}</div>`
        : '<div class="sub-hint">暂无房间</div>';
      rooms.querySelectorAll<HTMLElement>('[data-room]').forEach((b) =>
        b.addEventListener('click', async () => {
          const user = root.querySelector<HTMLInputElement>('#sync-user')?.value.trim() || '观众';
          await syncJoin(b.dataset.room ?? '', user);
          await syncCommand(b.dataset.room ?? '', 'play', 0, user);
        }),
      );
    } catch { rooms.innerHTML = '<div class="sub-hint">房间列表读取失败</div>'; }
  };
  root.querySelector('[data-sync-create]')?.addEventListener('click', async () => {
    const name = root.querySelector<HTMLInputElement>('#sync-room')?.value.trim();
    const user = root.querySelector<HTMLInputElement>('#sync-user')?.value.trim() || '观众';
    if (name) { await syncCreate(name, '', user); await renderRooms(); }
  });
  void renderRooms();
}

/* ============================================================
 * 5. 直播播放器（live_player_page.dart）
 * ============================================================ */
export interface LiveCtx {
  title: string;
  url: string;
  channels: Array<{ name: string; url: string; group?: string | null }>;
  epgUrl?: string;
}

export function renderLivePlayer(ctx: LiveCtx): string {
  return `
    <div class="page sub-page sub-page--live" id="page-live-player">
      ${subHeader(ctx.title, '直播', `
        <button class="icon-btn" data-live-picker title="频道列表">${icons.list}</button>
        <button class="icon-btn" data-live-epg title="节目单">${icons.details}</button>
      `)}
      <div class="sub-body" id="live-body">
        <div class="sub-loading">正在打开直播…</div>
      </div>
      <div class="toast" id="live-toast" style="display:none"></div>
    </div>`;
}

export function bindLivePlayer(
  root: HTMLElement,
  ctx: LiveCtx,
  handlers: { onBack: () => void; onPlay: (title: string, url: string) => void },
) {
  bindSubBack(root, handlers.onBack);
  const body = root.querySelector<HTMLElement>('#live-body')!;
  const toast = root.querySelector<HTMLElement>('#live-toast')!;
  const showToast = (m: string) => {
    toast.textContent = m; toast.style.display = 'block';
    window.setTimeout(() => (toast.style.display = 'none'), 2000);
  };
  body.innerHTML = `<div class="live-placeholder">
    <div class="live-placeholder__icon">${icons.live}</div>
    <div class="live-placeholder__title">${escapeHtml(ctx.title)}</div>
    <div class="live-placeholder__sub">正在使用内置播放器播放该直播线路</div>
    <button class="btn-primary" data-live-open>${icons.play} 开始播放</button>
  </div>`;
  body.querySelector('[data-live-open]')?.addEventListener('click', () => handlers.onPlay(ctx.title, ctx.url));
  root.querySelector('[data-live-picker]')?.addEventListener('click', () => {
    const el = document.createElement('div');
    el.className = 'overlay';
    el.innerHTML = `<div class="dialog dialog--wide">
      <h2>频道列表 <small>${ctx.channels.length} 个</small></h2>
      <div class="sub-list" style="max-height:56vh;overflow:auto">${ctx.channels.map((c) => `
        <button class="sub-list-row ${c.url === ctx.url ? 'is-selected' : ''}" data-ch="${escapeHtml(c.url)}" data-ch-name="${escapeHtml(c.name)}">
          <span class="sub-list-row__icon">${icons.live}</span>
          <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(c.name)}</span>
          <span class="sub-list-row__sub">${escapeHtml(c.group ?? '直播')}</span></span>
        </button>`).join('')}</div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>
    </div>`;
    document.body.appendChild(el);
    el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
    el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });
    el.querySelectorAll<HTMLElement>('[data-ch]').forEach((b) =>
      b.addEventListener('click', () => {
        const url = b.dataset.ch ?? '';
        const name = b.dataset.chName ?? '';
        el.remove();
        ctx.url = url; ctx.title = name;
        handlers.onPlay(name, url);
      }),
    );
  });
  root.querySelector('[data-live-epg]')?.addEventListener('click', async () => {
    if (!ctx.epgUrl) { showToast('这份直播订阅未配置 EPG 地址'); return; }
    body.innerHTML = '<div class="sub-loading">正在读取节目单…</div>';
    try {
      const list: Programme[] = await epgFetch(ctx.epgUrl, ctx.title);
      body.innerHTML = list.length
        ? `<div class="sub-list">${list.slice(0, 40).map((p) => `<div class="sub-list-row">
            <span class="sub-list-row__body"><span class="sub-list-row__title">${escapeHtml(p.title)}</span>
            <span class="sub-list-row__sub">${escapeHtml(p.start)} - ${escapeHtml(p.stop)}</span></span>
          </div>`).join('')}</div>`
        : subEmpty(icons.details, '暂无节目单', '该频道今天没有可显示的节目');
    } catch (e) {
      body.innerHTML = subEmpty(icons.cloud, '节目单读取失败', String(e));
    }
  });
}
