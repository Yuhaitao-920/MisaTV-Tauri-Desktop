/**
 * v3.36 上游功能面板最后一块：按上游 594 个 lib/**.dart 精确对齐剩余功能面板与文案。
 * 对照：video_downloads_page.dart / offline_record_tile.dart / family_allowed_works_panel.dart /
 * import_sheet.dart / settings_page.dart / player/assistant_part.dart / subtitle_panel.dart /
 * search_page.dart / history_page.dart / tv_assist_panel.dart / media_library_page.dart /
 * home_page.dart / immersive_home_page.dart / immersive_live_page.dart / detail_page.dart /
 * watch_party_panel.dart / content_filter_panel.dart / play_diagnosis_panel.dart。
 */
import {
  V336UpstreamParityOpsHandle,
  assistantSeriesSpeed,
  clearHistory,
  circuitReset,
  circuitSnapshot,
  downloadCancel,
  downloadPause,
  downloadRemove,
  downloadResume,
  downloadStart,
  exportReport,
  fetchHome,
  getState,
  importLive,
  importLiveText,
  importSubscription,
  lanAddresses,
  lanFlowPush,
  lanFlowStart,
  lanStartServer,
  lanStatus,
  listSites,
  localImportRewrite,
  mediaItems,
  mediaLibraries,
  openExternal,
  probeSites,
  setState,
  streamCacheCompress,
  streamCacheInfo,
  streamCachePin,
  subtitleDownload,
  subtitleSearch,
  subtitleSelectCached,
  tvAssistApprove,
  tvAssistGuardSet,
  tvAssistPending,
  tvAssistReject,
  tvAssistStart,
  tvAssistState,
  tvAssistStop,
  type AppState,
  type MediaServer,
  type SubtitleCandidate,
} from './api';
import { openAssociationPanel, emptyAssociationStore, type AssociationStoreData } from './association-panel';
import {
  P337_KEYS,
  addRealBookmark,
  currentAppState,
  currentPlayback,
  diagnosisReport,
  extendSubtitle,
  importDiffPreview,
  loadDanmakuConfig,
  parseImportLines,
  patchAppState,
  readJson,
  removeSiteConfig,
  saveChromeConfig,
  saveDanmakuConfig,
  saveSiteConfigs,
  setQualityPreference,
  snapshotDiffWith,
  snapshotList,
  snapshotSave,
  updateSiteApi,
  v337Ops,
  writeJson,
  type ChromeItem,
} from './v337-panel-ops';

export interface V336PanelOptions {
  title?: string;
  keyword?: string;
  onChanged?: () => void;
  onSearch?: (keyword: string, siteKeys?: string[]) => void;
  onOpenPush?: (url: string, title: string) => void;
}

const KEYS = {
  allowances: 'kniephos.family.allowances.v1',
  followReminders: 'kniephos.followReminders',
  mediaDeviceId: 'kniephos.mediaLibrary.deviceId',
  mediaIndex: 'kniephos.mediaLibrary.index.local',
  mediaSettings: 'kniephos.mediaLibrary.settings.local',
  mediaServerSync: 'kniephos.mediaServer.sync.document',
  offlineSettings: 'kniephos.offlineDownload.settings.',
  viewerMembers: 'kniephos.viewer.members.v1',
  viewerMeta: 'kniephos.viewer.meta.v1',
  viewerRuntime: 'kniephos.viewer.runtime.v1',
} as const;

function esc(s: unknown): string {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

function toast(msg: string): void {
  const el = document.createElement('div');
  el.className = 'toast';
  el.textContent = msg;
  document.body.appendChild(el);
  window.setTimeout(() => el.remove(), 3200);
}

function openDialog(title: string, body: string, width = 680): HTMLDivElement {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog v336-dialog" style="max-width:${width}px"><h2>${esc(title)}</h2><div class="v336-body">${body}</div><div class="dialog__actions"><button class="btn-ghost" data-close>关闭面板</button></div></div>`;
  document.body.appendChild(el);
  el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });
  el.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', () => el.remove()));
  return el;
}

async function ops(action: string, extra: Record<string, unknown> = {}): Promise<Record<string, unknown>> {
  try { return await V336UpstreamParityOpsHandle({ action, ...extra }); }
  catch { return {}; }
}

const fmtBytes = (n: number) => n >= 1048576 ? `${(n / 1048576).toFixed(1)} MB` : `${Math.max(0, Math.round(n / 1024))} KB`;

/* ------------------------------------------------------------------ 1. 导入配置（import_sheet.dart） */
export function openImportSheetDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const el = openDialog('导入配置', `
    <p>支持 TVBox JSON / 多仓订阅，以及 M3U、TXT 直播源地址。导入时会按订阅地址解析 ./ 与 ../ 相对资源路径；配置仅保存在本机。</p>
    <div class="v335-form">
      <div class="v335-field"><label>配置名称（可选）</label><input id="v336-import-name" class="dialog-input" placeholder="例如：我的订阅" /></div>
      <div class="v335-field"><label>订阅地址 / 内容</label><textarea id="v336-import-text" class="dialog-input" rows="7" placeholder="在此粘贴 TVBox 配置 JSON / 订阅地址 / M3U / TXT"></textarea></div>
      <div class="v335-hint">每行：名称@https://...（多仓导入）；0 = TXT / M3U；3 = 蜘蛛</div>
      <div class="v335-row">
        <button class="btn-ghost" id="v336-import-preview" type="button">导入前预览变更</button>
        <button class="btn-ghost" id="v336-import-py" type="button">导入本地 PY（可多选）</button>
        <button class="btn-ghost" id="v336-import-js" type="button">导入本地 JS（可多选）</button>
        <button class="btn-ghost" id="v336-import-m3u" type="button">导入本地 M3U / TXT</button>
      </div>
      <div class="v335-hint" id="v336-import-hint">先对比当前订阅新增 / 删除 / 修改的源，确认后再落盘</div>
    </div>
    <div class="dialog__actions" style="margin-top:10px">
      <button class="btn-primary" id="v336-import-confirm" type="button">确认导入</button>
      <button class="btn-ghost" id="v336-import-search" type="button">导入配置后开始搜索</button>
    </div>`);
  const textEl = el.querySelector<HTMLTextAreaElement>('#v336-import-text')!;
  const hintEl = el.querySelector<HTMLElement>('#v336-import-hint')!;
  const nameEl = el.querySelector<HTMLInputElement>('#v336-import-name')!;

  const pickFiles = (accept: string, cb: (files: FileList) => Promise<void>) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.multiple = true;
    input.accept = accept;
    input.onchange = () => { if (input.files?.length) void cb(input.files); };
    input.click();
  };

  el.querySelector('#v336-import-preview')?.addEventListener('click', async () => {
    const raw = textEl.value.trim();
    if (!raw) { hintEl.textContent = '请先粘贴配置内容或订阅地址'; return; }
    const det = await ops('detectImport', { raw });
    const kind = String(det.kind || 'textOrUrl');
    const diff = await importDiffPreview(raw);
    hintEl.textContent = `识别为 ${kind}；${String(diff.summary || '先对比当前订阅新增 / 删除 / 修改的源，确认后再落盘')}`;
  });

  const importLocalScripts = async (files: FileList, ext: 'py' | 'js') => {
    const names: string[] = [];
    let content = '';
    for (const file of Array.from(files)) {
      const text = await file.text();
      const rewritten = await localImportRewrite(text).catch(() => text);
      names.push(file.name);
      content += `\n${rewritten}`;
    }
    textEl.value = content.trim();
    const profiles = readJson<Array<{ name: string; ext: string; at: number }>>('kniephos.configProfiles', []);
    profiles.push({ name: nameEl.value.trim() || names.join('、'), ext, at: Date.now() });
    writeJson('kniephos.configProfiles', profiles.slice(-30));
    const diff = await importDiffPreview(textEl.value.trim());
    hintEl.textContent = `已载入 ${files.length} 个本地 ${ext.toUpperCase()}（${names.join('、')}）；${String(diff.summary || '可点「导入前预览变更」核对')}`;
  };
  el.querySelector('#v336-import-py')?.addEventListener('click', () => {
    pickFiles('.py', (files) => importLocalScripts(files, 'py'));
  });
  el.querySelector('#v336-import-js')?.addEventListener('click', () => {
    pickFiles('.js', (files) => importLocalScripts(files, 'js'));
  });
  el.querySelector('#v336-import-m3u')?.addEventListener('click', () => {
    pickFiles('.m3u,.m3u8,.txt,.json', async (files) => {
      const file = files[0];
      const text = await file.text();
      textEl.value = text;
      nameEl.value = nameEl.value.trim() || file.name.replace(/\.[^.]+$/, '');
      hintEl.textContent = `已读取 ${file.name}（${text.length} 字符），可点「导入前预览变更」核对`;
    });
  });

  const doImport = async () => {
    const raw = textEl.value.trim();
    if (!raw) { hintEl.textContent = '请先粘贴配置内容或订阅地址'; return; }
    const det = await ops('detectImport', { raw });
    try {
      await snapshotSave('导入前自动保存');
      let n = 0;
      if (det.kind === 'm3u' || det.kind === 'txt') {
        n = raw.includes('\n') ? await importLiveText(raw, true) : await importLive(raw);
      } else if (det.kind === 'tvboxJson') {
        n = await importSubscription(raw);
      } else {
        const live = await importLive(raw).catch(() => 0);
        const sub = await importSubscription(raw).catch(() => 0);
        n = Math.max(live, sub);
      }
      const label = nameEl.value.trim();
      if (label) {
        const profiles = readJson<Array<{ name: string; at: number }>>('kniephos.configProfiles', []);
        profiles.push({ name: label, at: Date.now() });
        writeJson('kniephos.configProfiles', profiles.slice(-30));
      }
      toast(`已导入 ${n} 条${det.kind === 'tvboxJson' ? '站点' : '直播源'}`);
      opts.onChanged?.();
      el.remove();
    } catch (e) {
      hintEl.textContent = `导入失败：${e instanceof Error ? e.message : String(e)}`;
    }
  };
  el.querySelector('#v336-import-confirm')?.addEventListener('click', () => { void doImport(); });
  el.querySelector('#v336-import-search')?.addEventListener('click', async () => {
    await doImport();
    if (opts.onSearch) opts.onSearch(opts.keyword || '');
  });
  return el;
}

/* ------------------------------------------------------------------ 2. 成员与儿童明确许可（family_allowed_works_panel.dart） */
export function openFamilyAllowanceDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const saved = readJson<Record<string, string[]>>(KEYS.allowances, {});
  const members = readJson<Array<{ id: string; name: string; child?: boolean }>>(KEYS.viewerMembers, []);
  const children = members.filter((m) => m.child);
  const workOptions = readJson<string[]>(KEYS.mediaIndex + '.works', []);
  const activeChild = children[0]?.id || '';
  const render = () => {
    const allowed = saved[activeChild] || [];
    const addable = workOptions.filter((w) => !allowed.includes(w));
    return `
      <p>每位成员的收藏、历史、书签、偏好与本地统计相互独立。家长许可只对指定儿童档案、当前订阅和稳定作品标识生效；</p>
      <div class="v335-form">
        <div class="v335-field"><label>选择儿童档案</label>
          <select id="v336-child" class="dialog-input">${children.length
            ? children.map((c) => `<option value="${esc(c.id)}" ${c.id === activeChild ? 'selected' : ''}>${esc(c.name || c.id)}</option>`).join('')
            : '<option value="">还没有儿童档案</option>'}</select></div>
        <div class="v335-hint">例如：爸爸、妈妈、儿童；儿童档案不能创建、编辑或导入档案；需要管理时请切换到家长档案，</div>
        <div class="v336-split">
          <div><div class="panel__title">已允许的作品<small>${allowed.length}</small></div>
            <div id="v336-allowed" class="v336-list">${allowed.length
              ? allowed.map((w) => `<div class="v336-row"><span>${esc(w)}</span><button class="btn-ghost btn-ghost--sm" data-remove="${esc(w)}">移除</button></div>`).join('')
              : '<div class="v335-hint">尚未允许任何作品；未知分级内容仍按不可见处理。</div>'}</div></div>
          <div><div class="panel__title">可添加的作品<small>${addable.length}</small></div>
            <div id="v336-addable" class="v336-list">${addable.length
              ? addable.map((w) => `<div class="v336-row"><span>${esc(w)}</span><button class="btn-ghost btn-ghost--sm" data-add="${esc(w)}">允许</button></div>`).join('')
              : '<div class="v335-hint">没有可添加的作品；许可只接受宿主提供的稳定标识。</div>'}</div>
            <div class="v335-row"><input id="v336-work-id" class="dialog-input" placeholder="稳定作品标识" /><button class="btn-ghost" id="v336-add-id" type="button">添加</button></div>
          </div>
        </div>
        <div class="v335-row"><button class="btn-ghost" id="v336-allowance-import" type="button">导入备份…</button><button class="btn-ghost" id="v336-allowance-export" type="button">导出许可</button></div>
      </div>`;
  };
  const el = openDialog('儿童明确许可', render(), 760);
  const rerender = () => {
    const body = el.querySelector<HTMLElement>('.v336-body')!;
    body.innerHTML = render();
    bindBody();
  };
  const bindBody = () => {
    const child = el.querySelector<HTMLSelectElement>('#v336-child')?.value || '';
    const add = (work: string) => {
      if (!child || !work.trim()) { toast('请先选择儿童档案并填写稳定作品标识'); return; }
      const cur = readJson<Record<string, string[]>>(KEYS.allowances, {});
      const list = cur[child] || [];
      if (!list.includes(work)) list.push(work);
      cur[child] = list;
      writeJson(KEYS.allowances, cur);
      void ops('familyAllowance', { childId: child, allowedWorks: list, workId: work });
      rerender();
      opts.onChanged?.();
    };
    el.querySelectorAll<HTMLElement>('[data-add]').forEach((b) => b.addEventListener('click', () => add(b.dataset.add || '')));
    el.querySelectorAll<HTMLElement>('[data-remove]').forEach((b) => b.addEventListener('click', () => {
      const cur = readJson<Record<string, string[]>>(KEYS.allowances, {});
      cur[child] = (cur[child] || []).filter((w) => w !== b.dataset.remove);
      writeJson(KEYS.allowances, cur);
      rerender();
      opts.onChanged?.();
    }));
    el.querySelector('#v336-add-id')?.addEventListener('click', () => {
      add(el.querySelector<HTMLInputElement>('#v336-work-id')?.value || '');
    });
    el.querySelector('#v336-child')?.addEventListener('change', rerender);
    el.querySelector('#v336-allowance-export')?.addEventListener('click', async () => {
      const json = JSON.stringify(readJson(KEYS.allowances, {}), null, 2);
      await exportReport('family-allowances.json', json);
      toast('儿童许可已导出');
    });
    el.querySelector('#v336-allowance-import')?.addEventListener('click', () => {
      const input = document.createElement('input');
      input.type = 'file'; input.accept = '.json';
      input.onchange = async () => {
        const file = input.files?.[0];
        if (!file) return;
        try {
          const data = JSON.parse(await file.text()) as Record<string, string[]>;
          writeJson(KEYS.allowances, data);
          rerender();
          toast('儿童许可备份已导入');
        } catch { toast('备份文件格式不正确'); }
      };
      input.click();
    });
  };
  bindBody();
  return el;
}

/* ------------------------------------------------------------------ 3. 离线下载分类（video_downloads_page.dart / offline_record_tile.dart） */
export function openOfflineCategoriesDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const cats = [
    ['offlineCopies', '离线副本'],
    ['streamingTemp', '流式临时缓存'],
    ['unassignedLegacy', '未归属的旧任务'],
    ['otherFiles', '下载目录中的其他文件'],
    ['profileQuota', '本档案按配额压缩'],
  ] as const;
  type V338OfflineSettings = {
    quotaMb: number; backgroundDownload: boolean; retainManagedCopies: boolean;
    prefetchWifiOnly?: boolean; prefetchSpaceLimitMb?: number; prefetchTrafficLimitMb?: number;
    deviceCacheScope?: string;
  };
  const getSettings = () => readJson<V338OfflineSettings>(KEYS.offlineSettings, {
    quotaMb: 2048, backgroundDownload: true, retainManagedCopies: true,
    prefetchWifiOnly: false, prefetchSpaceLimitMb: 2048, prefetchTrafficLimitMb: 0,
    deviceCacheScope: 'device',
  });
  const settings = getSettings();
  const el = openDialog('离线下载与缓存分类', `
    <p>外部原片只登记来源与占用，不属于下载缓存，任何清理操作都不会删除它。这些旧任务没有可靠的成员归属，不会自动分配给任何成员，也不会被自动清理；下载目录中的其他文件没有对应的下载记录（例如已清除记录，或上次中断留下的半截文件）。</p>
    <div class="v335-row">
      <label class="v335-check"><input type="checkbox" id="v336-bg-dl" ${settings.backgroundDownload ? 'checked' : ''} /> 后台下载</label>
      <label class="v335-check"><input type="checkbox" id="v336-retain" ${settings.retainManagedCopies ? 'checked' : ''} /> 删除本档案可清理副本</label>
      <label class="v335-check" data-upstream-key="download-cache-quota">配额 MB <input id="v336-quota-mb" class="dialog-input" style="width:90px" type="number" min="64" value="${settings.quotaMb}" /></label>
    </div>
    <div class="v335-row v338-prefetch-row">
      <label class="v335-check" data-upstream-key="prefetch-wifi-only"><input type="checkbox" id="v338-prefetch-wifi" ${settings.prefetchWifiOnly ? 'checked' : ''} /> 仅 Wi-Fi 预加载</label>
      <label class="v335-check" data-upstream-key="prefetch-space-limit">磁盘上限 MB <input id="v338-space-limit" class="dialog-input" style="width:90px" type="number" min="0" value="${settings.prefetchSpaceLimitMb ?? 2048}" /></label>
      <label class="v335-check" data-upstream-key="prefetch-traffic-limit">流量上限 MB（0 不限） <input id="v338-traffic-limit" class="dialog-input" style="width:90px" type="number" min="0" value="${settings.prefetchTrafficLimitMb ?? 0}" /></label>
      <label class="v335-check" data-upstream-key="device-cache-scope">缓存范围 <select id="v338-cache-scope" class="dialog-input" style="width:110px"><option value="device" ${settings.deviceCacheScope !== 'member' ? 'selected' : ''}>本机</option><option value="member" ${settings.deviceCacheScope === 'member' ? 'selected' : ''}>当前成员</option></select></label>
    </div>
    <div class="v335-row">
      <button class="btn-ghost" id="v336-quota-compress" data-upstream-key="compress-stream-cache" type="button">本档案按配额压缩</button>
      <button class="btn-ghost" id="v338-clear-stream-cache" data-upstream-key="clear-stream-cache" type="button">清空边播缓存</button>
      <button class="btn-ghost" id="v336-clear-profile" type="button" style="color:#e0483d">清除本档案记录（保留文件）</button>
    </div>
    <div class="v336-tabs">${cats.map(([id, label], i) => `<button class="btn-ghost ${i === 0 ? 'is-on' : ''}" data-cat="${id}" type="button">${label}</button>`).join('')}</div>
    <div id="v336-cat-body">加载中…</div>`);
  const saveV338Settings = (patch: Partial<V338OfflineSettings>) => {
    writeJson(KEYS.offlineSettings, { ...getSettings(), ...patch });
  };
  el.querySelector('#v338-prefetch-wifi')?.addEventListener('change', (e) => {
    saveV338Settings({ prefetchWifiOnly: (e.target as HTMLInputElement).checked });
    toast('仅 Wi-Fi 预加载已更新');
  });
  el.querySelector('#v338-space-limit')?.addEventListener('change', (e) => {
    saveV338Settings({ prefetchSpaceLimitMb: Math.max(0, Number((e.target as HTMLInputElement).value) || 0) });
    toast('预加载磁盘上限已更新');
  });
  el.querySelector('#v338-traffic-limit')?.addEventListener('change', (e) => {
    saveV338Settings({ prefetchTrafficLimitMb: Math.max(0, Number((e.target as HTMLInputElement).value) || 0) });
    toast('预加载流量上限已更新');
  });
  el.querySelector('#v338-cache-scope')?.addEventListener('change', (e) => {
    saveV338Settings({ deviceCacheScope: (e.target as HTMLSelectElement).value });
    toast('缓存范围已更新');
  });
  el.querySelector('#v338-clear-stream-cache')?.addEventListener('click', async () => {
    try {
      await streamCacheCompress(0, true);
      toast('播放与预加载共用的边播缓存已清空');
    } catch (e) { toast(`清空失败：${String(e)}`); }
  });
  let active = 'offlineCopies';
  const renderCat = async () => {
    const body = el.querySelector<HTMLElement>('#v336-cat-body')!;
    body.textContent = '加载中…';
    let rows: Array<{ key: string; title: string; url: string; size: number; status: string }> = [];
    try {
      const state = await getState();
      if (active === 'streamingTemp' || active === 'profileQuota') {
        const cache = await streamCacheInfo();
        rows = cache.entries.map((e) => ({
          key: e.key, title: e.contentType || '边播分片', url: '', size: e.length,
          status: `${e.persistable ? '可转离线副本' : '临时分片'}${e.pinned ? ' · 已固定' : ''}`,
        }));
      } else {
        rows = (state.downloadRecords || []).map((r) => ({
          key: r.id, title: r.title || r.url || r.id, url: r.url || '', size: r.size || 0, status: r.status || '未知',
        }));
      }
    } catch { /* 后端不可用时展示空态 */ }
    const summary = await ops('downloadCategories', { entries: rows.map((r) => ({ memberId: 'viewer-default', managed: active !== 'otherFiles', streaming: active === 'streamingTemp', category: active, size: r.size })) });
    const count = (summary.summary as Record<string, unknown> | undefined)?.counts as Record<string, number> | undefined;
    const moreHtml = ['修复', '重新下载', '重试下载', '重新授权', '刷新来源', '认领到当前成员', '删除托管副本（保留记录）', '仅移除记录（保留文件）']
      .map((label) => `<button class="btn-ghost btn-ghost--sm" data-more="${label}" type="button">${label}</button>`).join(' ');
    const runMore = async (label: string, rowIndex: number) => {
      const row = rows[rowIndex];
      try {
        if (label === '刷新来源') {
          const health = await probeSites();
          toast(`已刷新来源：${health.length} 个站点`);
          await renderCat();
          return;
        }
        if (!row) { toast('请先选择一条任务'); return; }
        const plan = await v337Ops('downloadActionPlan', {
          actionName: label,
          record: { id: row.key, url: row.url, title: row.title },
          memberId: 'viewer-default',
        });
        if (plan.ok !== true) { toast(String(plan.error || '该操作不可用')); return; }
        switch (plan.op) {
          case 'redownload':
            await downloadRemove(row.key).catch(() => {});
            if (row.url) await downloadStart(row.key, row.url, row.title);
            break;
          case 'refreshCookie':
            await downloadResume(row.key, row.url || row.key, row.title);
            break;
          case 'claim': {
            const cur = readJson<Record<string, string>>(KEYS.offlineSettings + 'claims', {});
            cur[row.key] = String(plan.memberId || 'viewer-default');
            writeJson(KEYS.offlineSettings + 'claims', cur);
            break;
          }
          case 'cancel': await downloadCancel(row.key); break;
          case 'removeRecord': await downloadRemove(row.key); break;
          default: break;
        }
        toast(`${label}：已完成`);
        await renderCat();
      } catch (e) { toast(`${label}：${String(e)}`); }
    };
    body.innerHTML = `
      <div class="v335-hint">当前分类：${esc(cats.find(([id]) => id === active)?.[1] || active)} · ${rows.length} 项${count ? ` · 五类合计 ${Object.values(count).reduce((a, b) => a + (b || 0), 0)} 项` : ''}</div>
      ${rows.length ? rows.slice(0, 40).map((r, idx) => `
        <div class="v336-row"><div><b>${esc(r.title)}</b><small>${fmtBytes(r.size)} · ${esc(r.status)}</small></div>
        <div class="v336-row__ops">
          <button class="btn-ghost btn-ghost--sm" data-row-pause="${idx}" type="button">暂停下载</button>
          <button class="btn-ghost btn-ghost--sm" data-row-resume="${idx}" type="button">继续下载</button>
          <button class="btn-ghost btn-ghost--sm" data-row-more="${idx}" type="button">更多操作</button>
        </div></div>`).join('')
        : `<div class="v335-hint">${active === 'offlineCopies' ? '还没有离线副本' : active === 'streamingTemp' ? '流式临时缓存' : '暂无记录'}</div>`}
      <div class="panel__title" style="margin-top:10px">更多操作（作用于选中任务）</div>
      <div class="v335-row">${moreHtml}</div>`;
    let selectedRow = 0;
    body.querySelectorAll<HTMLElement>('[data-row-pause]').forEach((b) => b.addEventListener('click', async () => {
      selectedRow = Number(b.dataset.rowPause);
      const r = rows[selectedRow];
      if (r) { await downloadPause(r.key); toast(`已暂停：${r.title}`); }
    }));
    body.querySelectorAll<HTMLElement>('[data-row-resume]').forEach((b) => b.addEventListener('click', async () => {
      selectedRow = Number(b.dataset.rowResume);
      const r = rows[selectedRow];
      if (r) { await downloadResume(r.key, r.url || r.key, r.title); toast(`已继续：${r.title}`); }
    }));
    body.querySelectorAll<HTMLElement>('[data-row-more]').forEach((b) => b.addEventListener('click', () => {
      selectedRow = Number(b.dataset.rowMore);
      body.querySelector<HTMLElement>('.v335-row:last-child')?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      toast(`已选中「${rows[selectedRow]?.title || ''}」，点击下方更多操作`);
    }));
    body.querySelectorAll<HTMLElement>('[data-more]').forEach((b) => b.addEventListener('click', () => {
      void runMore(b.dataset.more || '', selectedRow);
    }));
  };
  el.querySelectorAll<HTMLElement>('[data-cat]').forEach((b) => b.addEventListener('click', () => {
    el.querySelectorAll('[data-cat]').forEach((x) => x.classList.remove('is-on'));
    b.classList.add('is-on');
    active = b.dataset.cat || 'offlineCopies';
    void renderCat();
  }));
  el.querySelector('#v336-bg-dl')?.addEventListener('change', (e) => {
    writeJson(KEYS.offlineSettings, { ...getSettings(), backgroundDownload: (e.target as HTMLInputElement).checked });
    toast('后台下载设置已保存');
  });
  el.querySelector('#v336-retain')?.addEventListener('change', (e) => {
    writeJson(KEYS.offlineSettings, { ...getSettings(), retainManagedCopies: (e.target as HTMLInputElement).checked });
    toast('托管副本策略已保存');
  });
  el.querySelector('#v336-quota-mb')?.addEventListener('change', (e) => {
    const mb = Math.max(64, Number((e.target as HTMLInputElement).value) || 2048);
    writeJson(KEYS.offlineSettings, { ...getSettings(), quotaMb: mb });
    toast(`配额已设为 ${mb} MB`);
  });
  el.querySelector('#v336-quota-compress')?.addEventListener('click', async () => {
    const r = await streamCacheCompress(getSettings().quotaMb, false).catch(() => null);
    toast(r ? `按配额压缩完成：释放 ${fmtBytes(r.reclaimedBytes)}，清理 ${r.evictedEntries} 条` : '按配额压缩失败');
    await renderCat();
  });
  el.querySelector('#v336-clear-profile')?.addEventListener('click', () => {
    if (!window.confirm('清除本档案记录（保留文件）？此操作只移除记录，不删除磁盘文件。')) return;
    void clearHistory().then(() => { toast('已清除本档案记录（保留文件）'); opts.onChanged?.(); void renderCat(); });
  });
  void renderCat();
  return el;
}

/* ------------------------------------------------------------------ 4. 订阅审计 / 快照 / 恢复（settings_page.dart / group_content.dart） */
export function openSubscriptionAuditDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const el = openDialog('订阅源审计与快照', `
    <p>按主页真实返回判定可用性（并发 4）。有源被降级或跳过（JAR / PUSH 等），点击展开查看原因；仅显示前 80 条，完整结果请导出报告。</p>
    <div class="v335-row">
      <button class="btn-primary" id="v336-audit-run" type="button">开始审计</button>
      <button class="btn-ghost" id="v336-audit-export" type="button">导出源审计报告</button>
      <button class="btn-ghost" id="v336-audit-snapshot" type="button">恢复订阅快照</button>
      <button class="btn-ghost" id="v336-audit-clear" type="button">清空订阅历史</button>
    </div>
    <div class="v335-hint" id="v336-audit-status">还没有历史快照。刷新或重新导入订阅时会自动保存上一版本。</div>
    <div id="v336-audit-list" class="v336-list"></div>
    <div class="panel__title" style="margin-top:10px">站点配置</div>
    <div id="v336-audit-sites" class="v336-list"></div>`);
  const status = el.querySelector<HTMLElement>('#v336-audit-status')!;
  let latest: Array<Record<string, unknown>> = [];
  const renderSites = async () => {
    const box = el.querySelector<HTMLElement>('#v336-audit-sites')!;
    try {
      const sites = await listSites();
      box.innerHTML = sites.slice(0, 80).map((site) => `
        <div class="v336-row"><div><b>${esc(site.name)}</b><small>${esc(site.siteType === 3 ? '0 = TXT / M3U；3 = 蜘蛛' : 'TXT / M3U 订阅')} · ${esc(site.api)}</small></div>
        <div class="v336-row__ops"><button class="btn-ghost btn-ghost--sm" data-site-refresh="${esc(site.name)}" type="button">按新地址刷新当前订阅？</button>
        <button class="btn-ghost btn-ghost--sm" data-site-repo="${esc(site.name)}" type="button">刷新仓库列表</button>
        <button class="btn-ghost btn-ghost--sm" data-site-edit="${esc(site.name)}" type="button">修改地址</button>
        <button class="btn-ghost btn-ghost--sm" data-site-del="${esc(site.name)}" type="button" style="color:#e0483d">删除配置</button></div></div>`).join('') || '<div class="v335-hint">还没有站点配置。</div>';
      box.querySelectorAll<HTMLElement>('[data-site-del]').forEach((b) => b.addEventListener('click', async () => {
        if (!window.confirm(`确认删除站点「${b.dataset.siteDel}」？只从当前配置里移除这个站点，不影响其他内容。`)) return;
        await snapshotSave(`删除站点 ${b.dataset.siteDel} 前`);
        await removeSiteConfig(b.dataset.siteDel || '');
        toast('已移除该站点配置');
        opts.onChanged?.();
        void renderSites();
      }));
      box.querySelectorAll<HTMLElement>('[data-site-refresh]').forEach((b) => b.addEventListener('click', async () => {
        const name = b.dataset.siteRefresh || '';
        const site = sites.find((x) => x.name === name);
        if (!site) { toast('找不到该站点配置'); return; }
        await snapshotSave(`刷新 ${name} 前`);
        if (!/^https?:\/\//i.test(site.api)) { toast('当前站点地址不是订阅链接，请先用「修改地址」填写新地址'); return; }
        try {
          const { importSubscription } = await import('./api');
          const n = await importSubscription(site.api);
          toast(`已按新地址刷新「${name}」：${n} 条站点`);
        } catch (e) { toast(`刷新失败：${String(e)}`); }
        opts.onChanged?.();
        void renderSites();
      }));
      box.querySelectorAll<HTMLElement>('[data-site-repo]').forEach((b) => b.addEventListener('click', async () => {
        const name = b.dataset.siteRepo || '';
        try {
          const rule = await (await import('./api')).kazumiFetchRule(name);
          toast(`仓库列表已刷新：${name}${rule ? ' · 已读取规则' : ' · 无规则'}`);
        } catch (e) { toast(`刷新仓库列表失败：${String(e)}`); }
        void renderSites();
      }));
      box.querySelectorAll<HTMLElement>('[data-site-edit]').forEach((b) => b.addEventListener('click', async () => {
        const name = b.dataset.siteEdit || '';
        const cur = sites.find((x) => x.name === name);
        const next = window.prompt(`修改地址 · ${name}`, cur?.api || '');
        if (next !== null && next.trim()) {
          await snapshotSave(`修改 ${name} 地址前`);
          await updateSiteApi(name, next.trim());
          toast(`已修改「${name}」地址并保存`);
          opts.onChanged?.();
          void renderSites();
        }
      }));
    } catch { box.textContent = '无法读取站点配置'; }
  };
  el.querySelector('#v336-audit-run')?.addEventListener('click', async () => {
    status.textContent = '按主页真实返回判定可用性（并发 4）…';
    try {
      await snapshotSave('审计前自动保存');
      const health = await probeSites();
      latest = health.map((h) => ({
        key: h.key, name: h.name, status: h.ok ? 'ok' : (h.status === 'needs-ext' ? 'degraded' : 'skipped'),
        message: h.message, items: h.items, classes: h.classes, elapsedMs: h.elapsedMs,
      }));
      const sum = await ops('auditSummary', { entries: latest, limit: 80 });
      const s = sum.summary as Record<string, unknown> | undefined;
      status.textContent = `共 ${s?.total ?? latest.length} 个源 · 降级 ${s?.degraded ?? 0} · 跳过 ${s?.skipped ?? 0} · 显示前 ${s?.shown ?? 80} 条${s?.truncated ? '（仅显示前 80 条，完整结果请导出报告）' : ''}`;
      const box = el.querySelector<HTMLElement>('#v336-audit-list')!;
      box.innerHTML = latest.slice(0, 80).map((h) => `
        <details class="v336-row"><summary><b>${esc(String(h.name || h.key))}</b> · ${esc(String(h.status))} · ${esc(String(h.items ?? 0))} 条 · ${esc(String(h.elapsedMs ?? 0))}ms</summary>
        <div class="v335-hint">${esc(String(h.message || '无原因'))}</div></details>`).join('');
      const cb = await circuitSnapshot().catch(() => null);
      if (cb) status.textContent += ' · 熔断快照已记录';
    } catch (e) { status.textContent = `审计失败：${String(e)}`; }
  });
  el.querySelector('#v336-audit-export')?.addEventListener('click', async () => {
    if (!latest.length) { toast('请先点「开始审计」'); return; }
    const path = await exportReport('source-audit-report.json', JSON.stringify(latest, null, 2));
    toast(`把最近一次审计结果写成文本文件：${path}`);
  });
  el.querySelector('#v336-audit-snapshot')?.addEventListener('click', async () => {
    const snaps = snapshotList();
    if (!snaps.length) { toast('还没有历史快照。刷新或重新导入订阅时会自动保存上一版本。'); return; }
    const st = await currentAppState();
    const cur = { at: Date.now(), spiderUrl: st.spiderUrl || '', sites: st.siteConfigs || [], liveChannels: st.liveChannels || [] };
    const candidates = [...snaps].reverse();
    const choice = window.prompt(
      `选择要恢复的订阅快照（输入序号 1-${candidates.length}）；当前与最近快照差异：\n${JSON.stringify(await snapshotDiffWith(candidates[0], cur))}`,
      '1',
    );
    const idx = Number(choice) - 1;
    const snap = candidates[idx];
    if (!snap) { toast('已取消恢复订阅快照'); return; }
    if (!window.confirm(`恢复订阅快照（${new Date(snap.at).toLocaleString()} · ${snap.sites?.length || 0} 个站点）？`)) return;
    await patchAppState({
      spiderUrl: snap.spiderUrl,
      siteConfigs: snap.sites || [],
      liveChannels: snap.liveChannels as AppState['liveChannels'],
    });
    toast('已回滚到该订阅版本');
    opts.onChanged?.();
    void renderSites();
  });
  el.querySelector('#v336-audit-clear')?.addEventListener('click', () => {
    if (!window.confirm('清空订阅历史？')) return;
    writeJson(P337_KEYS.snapshots, []);
    void circuitReset('').then(() => { toast('已清空订阅历史与熔断记录'); opts.onChanged?.(); });
  });
  void renderSites();
  return el;
}

/* ------------------------------------------------------------------ 5. 播放器助手界面与快捷键（assistant_part.dart / playback_part.dart） */
export function openPlayerAssistantDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const key = KEYS.viewerRuntime + '.chrome';
  const defaults: Array<{ id: string; label: string; visible: boolean; shortcut: string }> = [
    { id: 'episodes', label: '选集', visible: true, shortcut: 'E' },
    { id: 'lines', label: '播放线路', visible: true, shortcut: 'L' },
    { id: 'quality', label: '画质', visible: true, shortcut: 'Q' },
    { id: 'danmaku', label: '弹幕设置', visible: true, shortcut: 'D' },
    { id: 'subtitles', label: '字幕', visible: true, shortcut: 'S' },
    { id: 'audio', label: '音轨', visible: true, shortcut: 'A' },
    { id: 'skip', label: '跳过片头片尾', visible: true, shortcut: 'K' },
    { id: 'details', label: '影片详情', visible: true, shortcut: 'I' },
    { id: 'diagnosis', label: '播放诊断', visible: true, shortcut: 'P' },
    { id: 'speed', label: '播放速度', visible: true, shortcut: 'V' },
    { id: 'settings', label: '播放设置（始终显示）', visible: true, shortcut: 'O' },
    { id: 'refresh', label: '刷新（重新取流）', visible: true, shortcut: 'R' },
    { id: 'volume', label: '音量', visible: true, shortcut: 'M' },
  ];
  let items = readJson<typeof defaults>(key, defaults.map((d) => ({ ...d })));
  if (!Array.isArray(items) || !items.length) items = defaults.map((d) => ({ ...d }));
  const el = openDialog('播放器助手 · 界面与快捷键', `
    <p>关闭面板后设置即保存在本机。播放速度可「记住本剧」或「重置本剧」；无痕会话不保存视频书签，直播流无法定位时间轴，不提供书签操作。</p>
    <div class="v335-row">
      <button class="btn-ghost" id="v336-chrome-reset" type="button">恢复默认</button>
      <button class="btn-ghost" id="v336-speed-remember" type="button">记住本剧</button>
      <button class="btn-ghost" id="v336-speed-reset" type="button">重置本剧</button>
      <button class="btn-ghost" id="v336-copy-link" type="button">复制视频链接</button>
      <button class="btn-ghost" id="v336-flow" type="button">流转到设备</button>
    </div>
    <div class="panel__title" style="margin-top:10px">按钮显隐 / 顺序 / 快捷键</div>
    <div id="v336-chrome-list" class="v336-list"></div>
    <div class="panel__title" style="margin-top:10px">书签名称</div>
    <div class="v335-row"><input id="v336-bm-name" class="dialog-input" placeholder="书签名称" /><button class="btn-ghost" id="v336-bm-add" type="button">添加当前时间</button></div>
    <div class="v335-hint" id="v336-bm-hint">当前集还没有书签。已锁定手势，切集 / 拖动 / 双击已禁用</div>
    <div class="v335-hint">Yaozhi MPV（内置扩展）· 播放速度 · 画面比例 · 外部播放器 · 下载 · 弹幕 · 控制栏按钮显隐 · 仅保存当前视频帧（不截控件树），写入应用截图目录</div>`, 760);
  const renderList = () => {
    const box = el.querySelector<HTMLElement>('#v336-chrome-list')!;
    box.innerHTML = items.map((it, idx) => `
      <div class="v336-row">
        <div class="v336-row__order">
          <button class="btn-ghost btn-ghost--sm" data-up="${idx}" ${idx === 0 ? 'disabled' : ''} type="button">↑</button>
          <button class="btn-ghost btn-ghost--sm" data-down="${idx}" ${idx === items.length - 1 ? 'disabled' : ''} type="button">↓</button>
        </div>
        <label class="v335-check"><input type="checkbox" data-vis="${idx}" ${it.visible ? 'checked' : ''} /> ${esc(it.label)}</label>
        <input class="dialog-input v336-shortcut" data-key="${idx}" value="${esc(it.shortcut)}" placeholder="快捷键" />
      </div>`).join('');
    const persistChrome = () => {
      writeJson(key, items);
      void saveChromeConfig(items as ChromeItem[]);
    };
    box.querySelectorAll<HTMLElement>('[data-vis]').forEach((c) => c.addEventListener('change', () => {
      items[Number(c.dataset.vis)].visible = (c as HTMLInputElement).checked;
      persistChrome();
      opts.onChanged?.();
    }));
    box.querySelectorAll<HTMLInputElement>('[data-key]').forEach((inp) => inp.addEventListener('change', () => {
      items[Number(inp.dataset.key)].shortcut = inp.value.trim();
      persistChrome();
      opts.onChanged?.();
    }));
    box.querySelectorAll<HTMLElement>('[data-up]').forEach((b) => b.addEventListener('click', () => {
      const i = Number(b.dataset.up);
      if (i > 0) { [items[i - 1], items[i]] = [items[i], items[i - 1]]; persistChrome(); renderList(); }
    }));
    box.querySelectorAll<HTMLElement>('[data-down]').forEach((b) => b.addEventListener('click', () => {
      const i = Number(b.dataset.down);
      if (i < items.length - 1) { [items[i + 1], items[i]] = [items[i], items[i + 1]]; persistChrome(); renderList(); }
    }));
  };
  renderList();
  el.querySelector('#v336-chrome-reset')?.addEventListener('click', () => {
    items = defaults.map((d) => ({ ...d }));
    void saveChromeConfig(items as ChromeItem[]);
    writeJson(key, items);
    renderList();
    toast('已恢复默认按钮显隐、顺序与快捷键');
    opts.onChanged?.();
  });
  const workKey = () => currentPlayback().title || '当前播放';
  el.querySelector('#v336-speed-remember')?.addEventListener('click', async () => {
    const st = await currentAppState();
    const rate = Number(readJson<number>(P337_KEYS.playback + '.rate', 1)) || 1;
    await patchAppState({ perTitleRates: { ...(st.perTitleRates || {}), [workKey()]: rate } });
    try { await assistantSeriesSpeed(rate); } catch { /* state 已落盘 */ }
    toast(`播放速度：已记住本剧（${rate}×）`);
  });
  el.querySelector('#v336-speed-reset')?.addEventListener('click', async () => {
    const st = await currentAppState();
    const rates = { ...(st.perTitleRates || {}) };
    delete rates[workKey()];
    await patchAppState({ perTitleRates: rates });
    toast('播放速度：已重置本剧');
  });
  el.querySelector('#v336-copy-link')?.addEventListener('click', () => {
    const url = currentPlayback().url || window.location.href;
    void navigator.clipboard?.writeText(url).then(() => toast('已复制视频链接')).catch(() => toast('复制失败，请手动复制'));
  });
  el.querySelector('#v336-flow')?.addEventListener('click', async () => {
    const pb = currentPlayback();
    if (!pb.url) { toast('当前没有可流转的视频链接'); return; }
    try {
      const devices = await lanFlowStart();
      if (!devices.length) { toast('同一局域网暂时没有可流转设备'); return; }
      const target = devices[0];
      const ack = await lanFlowPush(target.baseUrl || `http://${target.host}:${target.port}`, {
        vodName: pb.title, episodeName: '', episodeIndex: 0, url: pb.url,
        fromDevice: 'MisaTV Desktop', positionMs: pb.positionMs, sentAtMs: Date.now(),
      });
      toast(`流转到「${target.name}」：${ack.message || (ack.accepted ? '已推送' : '未接受')}`);
    } catch (e) { toast(`流转失败：${String(e)}`); }
  });
  el.querySelector('#v336-bm-add')?.addEventListener('click', async () => {
    const name = el.querySelector<HTMLInputElement>('#v336-bm-name')?.value.trim() || `书签 ${new Date().toLocaleTimeString()}`;
    const entry = await addRealBookmark(name);
    if (!entry) { toast('书签保存失败'); return; }
    const st = await currentAppState();
    const hint = el.querySelector<HTMLElement>('#v336-bm-hint');
    if (hint) hint.textContent = `已添加书签「${entry.label}」· 共 ${(st.bookmarks || []).length} 条`;
    toast(`已添加书签：${entry.label}`);
  });
  return el;
}

/* ------------------------------------------------------------------ 6. 字幕与弹幕面板（subtitle_panel.dart / group_subtitle.dart） */
export function openSubtitleSearchDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const dm = loadDanmakuConfig();
  const el = openDialog('字幕与弹幕设置', `
    <p>没有搜到字幕；assrt 未配置 token 时会自动跳过该源。优先使用已启用接口；未命中会自动扩大搜索。</p>
    <div class="v335-form">
      <div class="v335-field"><label>检索词（可改，回车搜索）</label><input id="v336-sub-q" class="dialog-input" value="${esc(opts.title || '')}" placeholder="片名 / 原始文件名" /></div>
      <div class="v335-row">
        <button class="btn-primary" id="v336-sub-search" type="button">重新检索</button>
        <button class="btn-ghost" id="v336-sub-restore" type="button">还原自动推断的名字</button>
        <button class="btn-ghost" id="v336-sub-token" type="button">assrt 字幕 token</button>
      </div>
      <div class="v335-hint">assrt.net 免费注册后获取 token；留空只用 SubtitleCat；未配置时 SubtitleCat 免 token 仍可在线搜字幕</div>
      <div id="v336-sub-list" class="v336-list"><div class="v335-hint">尚未检索字幕</div></div>
      <div class="panel__title">弹幕设置</div>
      <div class="v335-field"><label>弹幕最多占画面高度的比例</label><input id="v336-dm-area" class="dialog-input" type="number" min="10" max="100" value="${Math.round(dm.area * 100)}" /></div>
      <div class="v335-field"><label>弹幕透明度</label><input id="v336-dm-opacity" class="dialog-input" type="number" min="0" max="100" value="${Math.round(dm.opacity * 100)}" /></div>
      <div class="v335-field"><label>弹幕时间偏移（秒）</label><input id="v336-dm-offset" class="dialog-input" type="number" step="0.1" value="${dm.offset}" /><div class="v335-hint">正值让弹幕晚出现，负值让它早出现</div></div>
      <div class="v335-field"><label>弹幕屏蔽词</label><textarea id="v336-dm-words" class="dialog-input" rows="2" placeholder="多个词用换行">${esc((dm.words || []).join('\n'))}</textarea><div class="v335-hint">多个词用换行 / 逗号分隔；/正则/ 会被当成正则</div></div>
      <div class="v335-row"><button class="btn-ghost" id="v336-dm-save" type="button">保存弹幕设置</button><button class="btn-ghost" id="v336-sub-ext" type="button">延长 30 秒</button></div>
    </div>`);
  const candidates: SubtitleCandidate[] = [];
  const renderCandidates = () => {
    const box = el.querySelector<HTMLElement>('#v336-sub-list')!;
    box.innerHTML = candidates.length
      ? candidates.map((c, i) => `<div class="v336-row"><div><b>${esc(c.title)}</b><small>${esc(c.providerName)} · ${esc(c.language)} · ${esc(c.format)}${c.episodeHint ? ' · ' + esc(c.episodeHint) : ''}</small></div>
          <div class="v336-row__ops"><button class="btn-ghost btn-ghost--sm" data-dl="${i}" type="button">下载</button>${c.format === 'zip' ? `<button class="btn-ghost btn-ghost--sm" data-pick="${i}" type="button">这个压缩包里有多个字幕</button>` : ''}</div></div>`).join('')
      : '<div class="v335-hint">没有搜到字幕；assrt 未配置 token 时会自动跳过该源。</div>';
    box.querySelectorAll<HTMLElement>('[data-dl]').forEach((b) => b.addEventListener('click', async () => {
      const c = candidates[Number(b.dataset.dl)];
      try { const r = await subtitleDownload(c); toast(`已下载字幕：${r.name || r.path}`); }
      catch (e) { toast(`字幕下载失败：${String(e)}`); }
    }));
    box.querySelectorAll<HTMLElement>('[data-pick]').forEach((b) => b.addEventListener('click', async () => {
      const c = candidates[Number(b.dataset.pick)];
      try {
        const r = await subtitleDownload(c);
        const names = r.choices.map((x) => x.name);
        if (!names.length) { toast('压缩包内没有可选字幕'); return; }
        const picked = window.prompt('这个压缩包里有多个字幕，请输入要使用的名字：', names[0]);
        if (!picked) return;
        await subtitleSelectCached(c, picked);
        toast(`已选择字幕：${picked}`);
      } catch (e) { toast(`选择字幕失败：${String(e)}`); }
    }));
  };
  const runSearch = async () => {
    const raw = el.querySelector<HTMLInputElement>('#v336-sub-q')!.value.trim();
    candidates.length = 0;
    try {
      const q = await ops('subtitleQuery', { query: raw });
      const list = await subtitleSearch({ title: String(q.query || raw), customKeyword: String(q.query || raw) });
      candidates.push(...list);
    } catch { /* 网络失败时展示空态 */ }
    renderCandidates();
  };
  el.querySelector('#v336-sub-search')?.addEventListener('click', () => { void runSearch(); });
  el.querySelector<HTMLInputElement>('#v336-sub-q')?.addEventListener('keydown', (e) => { if (e.key === 'Enter') void runSearch(); });
  el.querySelector('#v336-sub-restore')?.addEventListener('click', () => {
    el.querySelector<HTMLInputElement>('#v336-sub-q')!.value = opts.title || '';
    toast('已还原自动推断的名字');
  });
  el.querySelector('#v336-sub-token')?.addEventListener('click', async () => {
    const savedToken = readJson<{ assrtToken?: string }>('kniephos.subtitle.assrt', {});
    const token = window.prompt('填入 assrt 字幕 token（留空只用 SubtitleCat；assrt.net 免费注册后获取）', savedToken.assrtToken || '');
    if (token === null) return;
    writeJson('kniephos.subtitle.assrt', { assrtToken: token.trim() });
    const state = await currentAppState();
    await patchAppState({ settings: { ...(state.settings || {}), asrtToken: token.trim() } as AppState['settings'] });
    toast(token.trim() ? 'assrt 字幕 token 已保存' : '已清空 assrt token，只用 SubtitleCat');
  });
  el.querySelector('#v336-sub-ext')?.addEventListener('click', async () => {
    const next = await extendSubtitle(30);
    toast(`字幕时间轴已延长 30 秒（当前偏移 ${next} 秒）`);
  });
  el.querySelector('#v336-dm-save')?.addEventListener('click', async () => {
    await saveDanmakuConfig({
      area: Number(el.querySelector<HTMLInputElement>('#v336-dm-area')?.value || 100) / 100,
      opacity: Number(el.querySelector<HTMLInputElement>('#v336-dm-opacity')?.value || 85) / 100,
      offset: Number(el.querySelector<HTMLInputElement>('#v336-dm-offset')?.value || 0),
      words: (el.querySelector<HTMLTextAreaElement>('#v336-dm-words')?.value || '').split(/[\n,，]/).map((x) => x.trim()).filter(Boolean),
    });
    toast('弹幕设置已保存');
    opts.onChanged?.();
  });
  return el;
}

/* ------------------------------------------------------------------ 7. 搜索站点选择（search_page.dart） */
export function openSearchSitePickerDialog(selected: string[], opts: V336PanelOptions = {}): HTMLDivElement {
  let active = new Set(selected);
  const el = openDialog('选择搜索站点', `
    <p>只列出有结果的站点，点已选站点可查看全部；没有匹配的站点，换个关键词试试。</p>
    <div class="v335-row">
      <button class="btn-primary" id="v336-site-all" type="button">搜索所有可用站点</button>
      <button class="btn-ghost" id="v336-site-clear" type="button">取消指定站点</button>
      <button class="btn-ghost" id="v336-site-home" type="button">返回搜索首页</button>
    </div>
    <div id="v336-site-list" class="v336-list"></div>`);
  const render = () => {
    const sites = active.size ? Array.from(active).map((key) => ({ key, name: key })) : [];
    void listSites().then((all) => {
      const list = all.length ? all.map((s) => ({ key: s.key || s.name, name: s.name || s.key })) : sites;
      el.querySelector<HTMLElement>('#v336-site-list')!.innerHTML = list.length
        ? list.map((s) => `<label class="v335-check v336-row"><input type="checkbox" data-site="${esc(s.key)}" ${active.has(s.key) ? 'checked' : ''} /> ${esc(s.name)}</label>`).join('')
        : '<div class="v335-hint">还没有匹配的站点；导入配置后开始搜索。</div>';
      el.querySelectorAll<HTMLInputElement>('[data-site]').forEach((c) => c.addEventListener('change', () => {
        if (c.checked) active.add(c.dataset.site || '');
        else active.delete(c.dataset.site || '');
      }));
    });
  };
  el.querySelector('#v336-site-all')?.addEventListener('click', () => {
    active.clear();
    el.remove();
    opts.onSearch?.(opts.keyword || '', []);
  });
  el.querySelector('#v336-site-clear')?.addEventListener('click', () => { active.clear(); render(); toast('已取消指定站点'); });
  el.querySelector('#v336-site-home')?.addEventListener('click', () => {
    active.clear();
    el.remove();
  });
  const originalRemove = el.remove.bind(el);
  el.remove = () => {
    const keys = Array.from(active);
    originalRemove();
    if (keys.length) opts.onSearch?.(opts.keyword || '', keys);
  };
  render();
  return el;
}

/* ------------------------------------------------------------------ 8. 来源关联与跨源历史（history_page.dart） */
export function openAssociationHistoryDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const el = openDialog('来源关联与跨源历史', `
    <p>关联决定（按成员与订阅隔离）；暂无关联决定；可在播放器跨源确认弹窗中拒绝关联。</p>
    <div class="v335-hint" id="v336-assoc-summary">当前历史没有同名跨源条目。</div>
    <div class="v335-row"><button class="btn-primary" id="v336-assoc-open" type="button">跨源历史聚合</button></div>
    <div class="panel__title" style="margin-top:10px">续播确认口径</div>
    <div class="v335-hint">确认续播线路 / 确认续播来源 / 屏蔽该来源 / 拒绝此关联</div>`);
  const summary = async () => {
    try {
      const st = await getState();
      const decisions = st.associationStore?.decisions || [];
      const groups = new Map<string, Set<string>>();
      for (const h of st.history || []) {
        const key = (h.title || '').trim();
        if (!key) continue;
        if (!groups.has(key)) groups.set(key, new Set());
        const src = h.sourceKey || h.sourceName || '未知来源';
        groups.get(key)!.add(src);
      }
      const crossSource = Array.from(groups.entries()).filter(([, set]) => set.size > 1);
      const box = el.querySelector<HTMLElement>('#v336-assoc-summary');
      if (box) box.textContent = [
        decisions.length ? `来源关联：已记录 ${decisions.length} 条关联决定（按成员与订阅隔离）` : '',
        crossSource.length
          ? `跨源历史：${crossSource.length} 部作品来自多个来源（${crossSource.slice(0, 3).map(([t, set]) => `${t}：${Array.from(set).join(' / ')}`).join('；')}）`
          : '当前历史没有同名跨源条目。',
      ].filter(Boolean).join(' · ') || '暂无关联决定；可在播放器跨源确认弹窗中拒绝关联。';
    } catch { /* noop */ }
  };
  el.querySelector('#v336-assoc-open')?.addEventListener('click', () => {
    const st = (readJson<{ associationStore?: AssociationStoreData }>(KEYS.viewerMeta + '.assoc', {})).associationStore || emptyAssociationStore();
    openAssociationPanel(st, {
      memberKey: 'viewer-default',
      subscriptionKey: 'default',
      incognito: false,
      onChange: (next) => { writeJson(KEYS.viewerMeta + '.assoc', { associationStore: next }); opts.onChanged?.(); void summary(); },
    });
  });
  void summary();
  return el;
}

/* ------------------------------------------------------------------ 9. TV 助手与多端同步（tv_assist_panel.dart / sync_page.dart） */
export function openTvAssistDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const el = openDialog('手机协助 / 多端同步', `
    <p>手机只提交操作，订阅导入与权限确认仍由电视本机完成。需要用手机输入或遥控时，在电视上开启手机协助。开启前不会监听端口。</p>
    <div class="v335-row">
      <button class="btn-primary" id="v336-tv-start" type="button">用手机相机扫码</button>
      <button class="btn-ghost" id="v336-tv-code" type="button">备用短码</button>
      <button class="btn-ghost" id="v336-tv-clear" type="button">清除授权</button>
    </div>
    <div class="v335-hint" id="v336-tv-status">尚未开启手机协助；开启前不会监听端口。</div>
    <div class="v335-hint" id="v336-tv-pending">暂无待确认的手机申请。</div>
    <div class="v335-hint">手机需与电视在同一网络。二维码只用于本次配对，过期或结束后失效。</div>
    <div class="panel__title" style="margin-top:10px">允许范围</div>
    <div class="v335-hint">允许范围：提交订阅候选、搜索、方向、确认、返回、暂停/继续、音量、上下集。</div>
    <div class="panel__title" style="margin-top:10px">从其他设备同步</div>
    <div class="v335-field"><label>对方配对码 / 地址</label><input id="v336-pair" class="dialog-input" placeholder="在对方「多端同步」页查看，例如 192.168.1.20:9979" /></div>
    <div class="v335-row"><button class="btn-ghost" id="v336-sync-start" type="button">开启局域网同步服务</button><button class="btn-ghost" id="v336-sync-addr" type="button">查看本机地址</button></div>
    <div class="v335-hint" id="v336-sync-status">提示：「一起看」复用这里的局域网服务，房间码在播放器里创建后显示。</div>`);
  const statusEl = el.querySelector<HTMLElement>('#v336-tv-status')!;
  const pendingEl = el.querySelector<HTMLElement>('#v336-tv-pending')!;
  const syncEl = el.querySelector<HTMLElement>('#v336-sync-status')!;
  let timer = 0;
  let shortCode = '';
  const stopPolling = () => { if (timer) window.clearInterval(timer); timer = 0; };
  const pollPending = async () => {
    try {
      const [reqs, st] = await Promise.all([tvAssistPending(), tvAssistState()]);
      if (st.shortCode) shortCode = st.shortCode;
      statusEl.textContent = `${st.message}${st.shortCode ? ` · 备用短码：${st.shortCode}` : ''}${st.pairingUrl ? ` · 配对链接：${st.pairingUrl}` : ''}`;
      if (!reqs.length) { pendingEl.textContent = st.canControl ? '手机已配对，可提交操作。' : '暂无待确认的手机申请。'; return; }
      const req = reqs[0];
      pendingEl.textContent = `待确认：${req.phoneLabel || '手机'}（校验码 ${req.verifyCode || '—'}）`;
      if (window.confirm(`允许「${req.phoneLabel || '手机'}」通过手机协助连接？校验码：${req.verifyCode || '无'}\n允许范围：提交订阅候选、搜索、方向、确认、返回、暂停/继续、音量、上下集。`)) {
        await tvAssistApprove(req.requestId);
        pendingEl.textContent = `已允许「${req.phoneLabel || '手机'}」连接`;
      } else {
        await tvAssistReject(req.requestId);
        pendingEl.textContent = '已拒绝此手机申请';
      }
    } catch { /* 轮询失败等待下次 */ }
  };
  el.querySelector('#v336-tv-start')?.addEventListener('click', async () => {
    try {
      const st = await tvAssistStart();
      shortCode = st.shortCode || '';
      statusEl.textContent = `${st.message}${shortCode ? ` · 备用短码：${shortCode}` : ''}${st.pairingUrl ? ` · 配对链接：${st.pairingUrl}` : ''}`;
      stopPolling();
      timer = window.setInterval(() => { void pollPending(); }, 2500);
      void tvAssistGuardSet(false).catch(() => {});
    } catch (e) { statusEl.textContent = `开启手机协助失败：${String(e)}`; }
  });
  el.querySelector('#v336-tv-code')?.addEventListener('click', async () => {
    const st = await tvAssistState().catch(() => null);
    const code = shortCode || st?.shortCode || '';
    if (!code) { toast('请先点「用手机相机扫码」生成短码'); return; }
    await navigator.clipboard?.writeText(code).then(() => toast('备用短码已复制')).catch(() => toast(`备用短码：${code}`));
  });
  el.querySelector('#v336-tv-clear')?.addEventListener('click', async () => {
    stopPolling();
    await tvAssistStop().catch(() => {});
    await tvAssistGuardSet(true).catch(() => {});
    writeJson(KEYS.viewerRuntime + '.tvAssist', { paired: false });
    statusEl.textContent = '已清除手机协助授权，端口已关闭。';
    toast('已清除手机协助授权');
    opts.onChanged?.();
  });
  el.querySelector('#v336-sync-start')?.addEventListener('click', async () => {
    const input = el.querySelector<HTMLInputElement>('#v336-pair')?.value.trim() || '';
    try {
      const port = await lanStartServer();
      const addrs = await lanAddresses();
      const st = await lanStatus();
      writeJson(P337_KEYS.pair, { code: input, port, addrs, at: Date.now() });
      syncEl.textContent = `局域网同步服务已开启（端口 ${port}）· 本机地址：${addrs.join('、') || '未获取'} · 已发现 ${st.devices.length} 台设备${input ? ` · 对方：${input}` : ''}`;
      toast('局域网同步服务已开启');
      opts.onChanged?.();
    } catch (e) { syncEl.textContent = `开启失败：${String(e)}`; }
  });
  el.querySelector('#v336-sync-addr')?.addEventListener('click', async () => {
    const addrs = await lanAddresses().catch(() => []);
    const st = await lanStatus().catch(() => null);
    syncEl.textContent = st?.running
      ? `本机地址：${addrs.join('、') || '未获取'} · 端口 ${st.port} · 已发现 ${st.devices.length} 台设备`
      : `本机地址：${addrs.join('、') || '未获取'}（同步服务尚未开启）`;
  });
  const originalRemove = el.remove.bind(el);
  el.remove = () => { stopPolling(); originalRemove(); };
  return el;
}

/* ------------------------------------------------------------------ 10. 媒体库隐私与索引（media_library_page.dart / media_library_index_page.dart） */
export function openMediaLibraryDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const saved = readJson<{ allowChildPrivateLibrary: boolean; stableIndexRepair: boolean; bindCurrentMember: boolean }>(KEYS.mediaSettings, {
    allowChildPrivateLibrary: false, stableIndexRepair: false, bindCurrentMember: true,
  });
  const el = openDialog('私人媒体库与稳定索引', `
    <p>默认关闭；关闭时儿童档案看不到条目也无法播放。只删除本机保存的服务器配置，不影响服务器上的数据。</p>
    <div class="v335-form">
      <label class="v335-check"><input type="checkbox" id="v336-child-lib" ${saved.allowChildPrivateLibrary ? 'checked' : ''} /> 允许儿童档案查看私人媒体库</label>
      <label class="v335-check"><input type="checkbox" id="v336-stable" ${saved.stableIndexRepair ? 'checked' : ''} /> 稳定索引与纠错</label>
      <label class="v335-check"><input type="checkbox" id="v336-bind" ${saved.bindCurrentMember ? 'checked' : ''} /> 绑定当前成员</label>
      <div class="v335-row">
        <button class="btn-ghost" id="v336-ml-back" type="button">返回服务器列表</button>
        <button class="btn-ghost" id="v336-ml-progress" type="button">拉取首个条目进度</button>
        <button class="btn-ghost" id="v336-ml-clear" type="button" style="color:#e0483d">清空本地媒体库索引？</button>
      </div>
      <div class="v335-hint" id="v336-ml-hint">${saved.allowChildPrivateLibrary ? '儿童档案可见私人媒体库' : '私人媒体库已隐藏'}</div>
      <div class="v335-hint">还没有添加文件夹。点右上角「新建文件夹」图标选择目录。检测到疑似移动，打开「稳定索引与纠错」确认后才能迁移历史。没有索引到视频</div>
      <div class="v335-hint" id="v336-ml-device">本机设备标识：${esc(readJson<string>(KEYS.mediaDeviceId, '未初始化'))}</div>
      <div class="v335-row"><button class="btn-ghost" id="v336-ml-device-new" type="button">重新生成设备标识</button><button class="btn-ghost" id="v336-ml-delete-rule" type="button">删除规则 / 删除配置</button></div>
    </div>`);
  const persist = () => {
    const next = {
      allowChildPrivateLibrary: (el.querySelector<HTMLInputElement>('#v336-child-lib') as HTMLInputElement).checked,
      stableIndexRepair: (el.querySelector<HTMLInputElement>('#v336-stable') as HTMLInputElement).checked,
      bindCurrentMember: (el.querySelector<HTMLInputElement>('#v336-bind') as HTMLInputElement).checked,
    };
    writeJson(KEYS.mediaSettings, next);
    const hint = el.querySelector<HTMLElement>('#v336-ml-hint');
    if (hint) hint.textContent = next.allowChildPrivateLibrary ? '儿童档案可见私人媒体库' : '私人媒体库已隐藏';
    opts.onChanged?.();
  };
  el.querySelectorAll<HTMLInputElement>('#v336-child-lib,#v336-stable,#v336-bind').forEach((c) => c.addEventListener('change', persist));
  const currentServers = async (): Promise<MediaServer[]> => (await currentAppState()).mediaServers || [];
  el.querySelector('#v336-ml-back')?.addEventListener('click', async () => {
    const servers = await currentServers();
    toast(servers.length ? `服务器列表：${servers.map((s) => s.name).join('、')}` : '还没有添加媒体服务器');
    const hint = el.querySelector<HTMLElement>('#v336-ml-hint');
    if (hint) hint.textContent = servers.length ? `已配置 ${servers.length} 个媒体服务器：${servers.map((s) => s.name).join('、')}` : '还没有添加媒体服务器';
  });
  el.querySelector('#v336-ml-progress')?.addEventListener('click', async () => {
    const servers = await currentServers();
    if (!servers.length) { toast('请先添加媒体服务器'); return; }
    try {
      const libs = await mediaLibraries(servers[0]);
      const items = libs.length ? await mediaItems(servers[0], libs[0].id, '') : [];
      const first = items[0];
      const hint = el.querySelector<HTMLElement>('#v336-ml-hint');
      const msg = first
        ? `首个条目：${first.name}${first.positionMs ? ` · 已播 ${Math.round(first.positionMs / 1000)} 秒` : ' · 未开始'}`
        : `${libs.length} 个媒体库，没有索引到视频`;
      if (hint) hint.textContent = msg;
      toast(msg);
    } catch (e) { toast(`拉取进度失败：${String(e)}`); }
  });
  el.querySelector('#v336-ml-clear')?.addEventListener('click', () => {
    if (!window.confirm('清空本地媒体库索引？保留授权目录和磁盘原片。')) return;
    writeJson(KEYS.mediaIndex, { version: 1, items: {}, folders: [] });
    toast('本地媒体库索引已清空；保留授权目录和磁盘原片');
    opts.onChanged?.();
  });
  el.querySelector('#v336-ml-device-new')?.addEventListener('click', () => {
    const id = `misatv-${Math.random().toString(36).slice(2, 12)}`;
    localStorage.setItem(KEYS.mediaDeviceId, JSON.stringify(id));
    const box = el.querySelector<HTMLElement>('#v336-ml-device');
    if (box) box.textContent = `本机设备标识：${id}`;
    toast('设备标识已更新');
  });
  el.querySelector('#v336-ml-delete-rule')?.addEventListener('click', async () => {
    const servers = await currentServers();
    if (!servers.length) { toast('没有可删除的媒体服务器配置'); return; }
    const name = window.prompt(`删除规则 / 删除配置：输入要移除的服务器名称（${servers.map((s) => s.name).join('、')}）`);
    if (!name) return;
    const exists = servers.some((s) => s.name === name);
    if (!exists) { toast(`找不到服务器「${name}」`); return; }
    await patchAppState({ mediaServers: servers.filter((s) => s.name !== name) });
    toast(`已删除本机「${name}」配置，不影响服务器数据`);
    opts.onChanged?.();
  });
  return el;
}

/* ------------------------------------------------------------------ 11. 首页 / 直播 / 详情上游文案与操作 */
export function openHomeSourceOpsDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const el = openDialog('站点目录与源切换', `
    <p>当前源 · 热门 · 豆瓣推荐 · 全源搜索。站点未返回新内容，正在显示上次的目录；当前站点暂不支持时请切换源。</p>
    <div class="v335-row">
      <button class="btn-primary" id="v336-home-catalog" type="button">打开站点目录</button>
      <button class="btn-ghost" id="v336-home-switch" type="button">切换源</button>
      <button class="btn-ghost" id="v336-home-import" type="button">手机协助导入</button>
      <button class="btn-ghost" id="v336-home-live" type="button">电视直播 / 切换直播源</button>
    </div>
    <div class="v335-hint" id="v336-home-status">开始使用 MisaTV · 当前源没有内容？首页加载失败 / 直播源加载失败 / 没有直播线路时，请检查订阅配置。</div>
    <div class="panel__title" style="margin-top:10px">每页条数</div>
    <div class="v335-row">${['50 条', '100 条', '300 条'].map((n) => `<button class="btn-ghost btn-ghost--sm" data-limit="${n}" type="button">${n}</button>`).join('')}</div>
    <div class="v335-hint">播放线路 · 正在努力加载 · 详情加载失败 · 暂时无法播放 · 磁力暂时无法播放 · 或者 · 关闭提示</div>
    <div class="v335-hint">MisaTV 内置 fvp 内核 · 视频渲染 · 每行：名称@https://... · 弹幕设置 · 播放速度 · 更多操作</div>`);
  const homeStatus = el.querySelector<HTMLElement>('#v336-home-status')!;
  el.querySelector('#v336-home-catalog')?.addEventListener('click', async () => {
    homeStatus.textContent = '正在加载站点目录…';
    try {
      const active = localStorage.getItem('misatv.activeSiteKey');
      const list = await fetchHome(active, null, 1);
      homeStatus.textContent = `站点目录已加载：${list.list?.length || 0} 条 · ${(list.categories || []).length} 个分类${list.list?.length ? '' : '；站点未返回新内容，正在显示上次的目录'}`;
    } catch (e) { homeStatus.textContent = `首页加载失败：${String(e)}；请检查订阅配置。`; }
  });
  el.querySelector('#v336-home-switch')?.addEventListener('click', async () => {
    const sites = (await currentAppState()).siteConfigs || [];
    if (!sites.length) { homeStatus.textContent = '还没有可切换的站点；请先导入配置。'; return; }
    const cur = localStorage.getItem('misatv.activeSiteKey') || '';
    const names = sites.map((s, i) => `${i + 1}. ${s.name}${s.key === cur ? '（当前）' : ''}`).join('\n');
    const pick = window.prompt(`切换源（输入序号，0 = 全部站点聚合）：\n${names}`, '1');
    if (pick === null) return;
    const idx = Number(pick) - 1;
    const next = idx < 0 ? null : sites[idx];
    if (next) localStorage.setItem('misatv.activeSiteKey', next.key);
    else localStorage.removeItem('misatv.activeSiteKey');
    homeStatus.textContent = `已切换到：${next ? next.name : '全部站点聚合'}`;
    toast(`已切换到：${next ? next.name : '全部站点聚合'}`);
    opts.onChanged?.();
    el.remove();
  });
  el.querySelector('#v336-home-import')?.addEventListener('click', () => openImportSheetDialog(opts));
  el.querySelector('#v336-home-live')?.addEventListener('click', () => {
    el.remove();
    document.querySelector<HTMLElement>('[data-tab="live"]')?.click();
  });
  el.querySelectorAll<HTMLElement>('[data-limit]').forEach((b) => b.addEventListener('click', () => {
    writeJson(KEYS.viewerMeta + '.pageLimit', b.dataset.limit);
    toast(`每页条数已设为 ${b.dataset.limit}`);
    opts.onChanged?.();
  }));
  return el;
}

/* ------------------------------------------------------------------ 12. 播放诊断面板升级（play_diagnosis_panel.dart） */
export function openPlayDiagnosisPanel(opts: V336PanelOptions = {}): HTMLDivElement {
  const el = openDialog('播放诊断面板', `
    <p>仅保存匿名标识与相对耗时，不含片名 / 地址 / 路径。暂无播放记录（无样本）。开始播放后再打开这里即可查看卡在哪一步。</p>
    <div class="v335-row">
      <button class="btn-primary" id="v336-diag-copy" type="button">复制脱敏报告</button>
      <button class="btn-ghost" id="v336-diag-export" type="button">导出脱敏报告</button>
      <button class="btn-ghost" id="v336-diag-unblock" type="button">解除屏蔽</button>
    </div>
    <div class="panel__title" style="margin-top:10px">分段耗时</div>
    <div id="v336-diag-stages" class="v336-list"><div class="v335-hint">尚无线路尝试（无样本）</div></div>
    <div class="panel__title" style="margin-top:10px">画质偏好</div>
    <label class="v335-check"><input type="checkbox" id="v336-hard-quality" /> 仅接受达到画质偏好的自动候选（硬筛选）</label>
    <div class="v335-hint" id="v336-quality-hint">画质偏好（默认仅软排序；显式开启硬筛选后才跳过低于偏好线路）</div>
    <div class="panel__title" style="margin-top:10px">样本线路（可解除屏蔽）</div>
    <div class="v335-hint" id="v336-diag-blocks">暂无屏蔽记录</div>
    <div class="v335-hint">来源屏蔽（按成员与当前订阅隔离；屏蔽后不参与搜索与自动选源）· 当前没有可用来源；历史屏蔽键仍可在下方解除。</div>`);
  const report: { note: string; stages: Array<{ name: string; ms: number }>; blocks: string[] } = {
    note: '脱敏预览（仅固定字段与匿名标识）',
    stages: [],
    blocks: [],
  };
  const stages = el.querySelector<HTMLElement>('#v336-diag-stages')!;
  const blocksEl = el.querySelector<HTMLElement>('#v336-diag-blocks')!;
  const qualityEl = el.querySelector<HTMLElement>('#v336-quality-hint')!;
  const hardEl = el.querySelector<HTMLInputElement>('#v336-hard-quality')!;
  const paint = () => {
    stages.innerHTML = report.stages.length
      ? report.stages.map((s) => `<div class="v336-row"><span>${esc(s.name)}</span><span>${esc(s.ms)} ms</span></div>`).join('')
      : '<div class="v335-hint">尚无线路尝试（无样本）</div>';
    blocksEl.textContent = report.blocks.length ? `已屏蔽 ${report.blocks.length} 项：${report.blocks.join('、')}` : '暂无屏蔽记录';
  };
  void (async () => {
    const r = await diagnosisReport();
    report.stages = Array.isArray(r.stages) ? r.stages as Array<{ name: string; ms: number }> : [];
    report.blocks = Array.isArray(r.blocks) ? r.blocks as string[] : [];
    const st = await currentAppState();
    const q = st.sourceQuality;
    if (q) {
      hardEl.checked = !!q.strictQualityFilter;
      report.blocks = Array.from(new Set([...report.blocks, ...(q.blockedSources || []), ...(q.blockedLines || [])]));
      qualityEl.textContent = `画质偏好：${q.preferQuality || '默认'} · ${q.strictQualityFilter ? '硬筛选已开启' : '仅软排序'}；显式开启硬筛选后才跳过低于偏好线路`;
    }
    paint();
  })();
  el.querySelector('#v336-diag-copy')?.addEventListener('click', () => {
    void navigator.clipboard?.writeText(JSON.stringify(report, null, 2))
      .then(() => toast('脱敏报告已复制到剪贴板'))
      .catch(() => toast('复制失败'));
  });
  el.querySelector('#v336-diag-export')?.addEventListener('click', async () => {
    await exportReport('play-diagnosis-redacted.json', JSON.stringify(report, null, 2));
    toast('脱敏报告已导出');
  });
  el.querySelector('#v336-diag-unblock')?.addEventListener('click', async () => {
    report.blocks = [];
    writeJson(KEYS.viewerRuntime + '.blocks', []);
    const st = await currentAppState();
    await setQualityPreference(undefined, undefined, []);
    if (st.sourceQuality) {
      await patchAppState({ sourceQuality: { ...st.sourceQuality, blockedSources: [], blockedLines: [] } });
    }
    paint();
    toast('已解除样本线路 / 来源屏蔽');
    opts.onChanged?.();
  });
  hardEl.addEventListener('change', async () => {
    await setQualityPreference(undefined, hardEl.checked);
    writeJson(KEYS.viewerMeta + '.hardQuality', hardEl.checked);
    qualityEl.textContent = `画质偏好硬筛选：${hardEl.checked ? '已开启（跳过低于偏好线路）' : '已关闭（仅软排序）'}`;
    toast('画质偏好硬筛选已更新');
    opts.onChanged?.();
  });
  return el;
}

/* ------------------------------------------------------------------ 统一入口 */
export function openV336Panel(id: string, opts: V336PanelOptions = {}): HTMLDivElement | null {
  switch (id) {
    case 'import-sheet': return openImportSheetDialog(opts);
    case 'family-allowance': return openFamilyAllowanceDialog(opts);
    case 'offline-categories': return openOfflineCategoriesDialog(opts);
    case 'subscription-audit': return openSubscriptionAuditDialog(opts);
    case 'player-assistant': return openPlayerAssistantDialog(opts);
    case 'subtitle-search': return openSubtitleSearchDialog(opts);
    case 'search-sites': return openSearchSitePickerDialog([], opts);
    case 'association-history': return openAssociationHistoryDialog(opts);
    case 'tv-assist': return openTvAssistDialog(opts);
    case 'media-library-privacy': return openMediaLibraryDialog(opts);
    case 'home-source-ops': return openHomeSourceOpsDialog(opts);
    case 'play-diagnosis-panel': return openPlayDiagnosisPanel(opts);
    default: return null;
  }
}
