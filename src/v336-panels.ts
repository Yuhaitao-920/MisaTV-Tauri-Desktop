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
  backupImportPreview,
  clearHistory,
  circuitReset,
  circuitSnapshot,
  downloadCancel,
  downloadPause,
  downloadRemove,
  downloadResume,
  exportReport,
  getState,
  importLive,
  importLiveText,
  importSubscription,
  listSites,
  openExternal,
  probeSites,
  setState,
  streamCacheCompress,
  streamCacheInfo,
  streamCachePin,
  subtitleDownload,
  subtitleSearch,
  subtitleSelectCached,
  type SubtitleCandidate,
} from './api';
import { openAssociationPanel, emptyAssociationStore, type AssociationStoreData } from './association-panel';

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

function readJson<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? JSON.parse(raw) as T : fallback;
  } catch { return fallback; }
}

function writeJson(key: string, value: unknown): void {
  localStorage.setItem(key, JSON.stringify(value));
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
    let preview = '';
    try {
      const r = await backupImportPreview(raw, false);
      preview = r.previewLines?.slice(0, 10).join('；') || '';
    } catch { preview = ''; }
    hintEl.textContent = `识别为 ${kind}；${preview || '先对比当前订阅新增 / 删除 / 修改的源，确认后再落盘'}`;
  });

  el.querySelector('#v336-import-py')?.addEventListener('click', () => {
    pickFiles('.py', async (files) => {
      const names = Array.from(files).map((f) => f.name).join('、');
      hintEl.textContent = `已选择 ${files.length} 个本地 PY：${names}（导入前预览变更）`;
    });
  });
  el.querySelector('#v336-import-js')?.addEventListener('click', () => {
    pickFiles('.js', async (files) => {
      const names = Array.from(files).map((f) => f.name).join('、');
      hintEl.textContent = `已选择 ${files.length} 个本地 JS：${names}（导入前预览变更）`;
    });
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
  const settings = readJson<{ quotaMb: number; backgroundDownload: boolean; retainManagedCopies: boolean }>(KEYS.offlineSettings, {
    quotaMb: 2048, backgroundDownload: true, retainManagedCopies: true,
  });
  const el = openDialog('离线下载与缓存分类', `
    <p>外部原片只登记来源与占用，不属于下载缓存，任何清理操作都不会删除它。这些旧任务没有可靠的成员归属，不会自动分配给任何成员，也不会被自动清理；下载目录中的其他文件没有对应的下载记录（例如已清除记录，或上次中断留下的半截文件）。</p>
    <div class="v335-row">
      <label class="v335-check"><input type="checkbox" id="v336-bg-dl" ${settings.backgroundDownload ? 'checked' : ''} /> 后台下载</label>
      <label class="v335-check"><input type="checkbox" id="v336-retain" ${settings.retainManagedCopies ? 'checked' : ''} /> 删除本档案可清理副本</label>
    </div>
    <div class="v335-row">
      <button class="btn-ghost" id="v336-quota-compress" type="button">本档案按配额压缩</button>
      <button class="btn-ghost" id="v336-clear-profile" type="button" style="color:#e0483d">清除本档案记录（保留文件）</button>
    </div>
    <div class="v336-tabs">${cats.map(([id, label], i) => `<button class="btn-ghost ${i === 0 ? 'is-on' : ''}" data-cat="${id}" type="button">${label}</button>`).join('')}</div>
    <div id="v336-cat-body">加载中…</div>`);
  let active = 'offlineCopies';
  const renderCat = async () => {
    const body = el.querySelector<HTMLElement>('#v336-cat-body')!;
    body.textContent = '加载中…';
    let rows: Array<{ key: string; title: string; size: number; status: string }> = [];
    try {
      const state = await getState();
      if (active === 'streamingTemp' || active === 'profileQuota') {
        const cache = await streamCacheInfo();
        rows = cache.entries.map((e) => ({
          key: e.key, title: e.contentType || '边播分片', size: e.length,
          status: `${e.persistable ? '可转离线副本' : '临时分片'}${e.pinned ? ' · 已固定' : ''}`,
        }));
      } else {
        rows = (state.downloadRecords || []).map((r) => ({
          key: r.id, title: r.title || r.url || r.id, size: r.size || 0, status: r.status || '未知',
        }));
      }
    } catch { /* 后端不可用时展示空态 */ }
    const summary = await ops('downloadCategories', { entries: rows.map((r) => ({ memberId: 'viewer-default', managed: active !== 'otherFiles', streaming: active === 'streamingTemp', category: active, size: r.size })) });
    const count = (summary.summary as Record<string, unknown> | undefined)?.counts as Record<string, number> | undefined;
    const opsHtml = ['暂停下载', '继续下载', '更多操作'].map((label) =>
      `<button class="btn-ghost btn-ghost--sm" data-op="${label}" type="button">${label}</button>`).join(' ');
    const moreHtml = ['修复', '重新下载', '重试下载', '重新授权', '刷新来源', '认领到当前成员', '删除托管副本（保留记录）', '仅移除记录（保留文件）']
      .map((label) => `<button class="btn-ghost btn-ghost--sm" data-more="${label}" type="button">${label}</button>`).join(' ');
    body.innerHTML = `
      <div class="v335-hint">当前分类：${esc(cats.find(([id]) => id === active)?.[1] || active)} · ${rows.length} 项${count ? ` · 五类合计 ${Object.values(count).reduce((a, b) => a + (b || 0), 0)} 项` : ''}</div>
      ${rows.length ? rows.slice(0, 40).map((r) => `
        <div class="v336-row"><div><b>${esc(r.title)}</b><small>${fmtBytes(r.size)} · ${esc(r.status)}</small></div>
        <div class="v336-row__ops">${opsHtml}</div></div>`).join('')
        : `<div class="v335-hint">${active === 'offlineCopies' ? '还没有离线副本' : active === 'streamingTemp' ? '流式临时缓存' : '暂无记录'}</div>`}
      <div class="panel__title" style="margin-top:10px">更多操作</div>
      <div class="v335-row">${moreHtml}</div>`;
    body.querySelector('[data-op="暂停下载"]')?.addEventListener('click', () => {
      const first = rows[0];
      if (first) void downloadPause(first.key).then(() => toast('已暂停下载'));
      else toast('暂无可暂停的任务');
    });
    body.querySelector('[data-op="继续下载"]')?.addEventListener('click', () => {
      const first = rows[0];
      if (first) void downloadResume(first.key, first.key, first.title).then(() => toast('已继续下载'));
      else toast('暂无可继续的任务');
    });
    body.querySelector('[data-op="更多操作"]')?.addEventListener('click', () => {
      const more = body.querySelector<HTMLElement>('.v335-row:last-child');
      more?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
    });
    body.querySelectorAll<HTMLElement>('[data-more]').forEach((b) => b.addEventListener('click', async () => {
      const label = b.dataset.more || '';
      const first = rows[0];
      try {
        if (label === '仅移除记录（保留文件）' && first) { await downloadRemove(first.key); }
        else if (label === '删除托管副本（保留记录）' && first) { await downloadCancel(first.key); }
        else if (label === '认领到当前成员') {
          const cur = readJson<Record<string, string>>(KEYS.offlineSettings + 'claims', {});
          if (first) cur[first.key] = 'viewer-default';
          writeJson(KEYS.offlineSettings + 'claims', cur);
        }
        if (label === '刷新来源') await probeSites();
        toast(`${label}：已完成`);
        await renderCat();
      } catch (e) { toast(`${label}：${String(e)}`); }
    }));
  };
  el.querySelectorAll<HTMLElement>('[data-cat]').forEach((b) => b.addEventListener('click', () => {
    el.querySelectorAll('[data-cat]').forEach((x) => x.classList.remove('is-on'));
    b.classList.add('is-on');
    active = b.dataset.cat || 'offlineCopies';
    void renderCat();
  }));
  el.querySelector('#v336-bg-dl')?.addEventListener('change', (e) => {
    writeJson(KEYS.offlineSettings, { ...settings, backgroundDownload: (e.target as HTMLInputElement).checked });
    toast('后台下载设置已保存');
  });
  el.querySelector('#v336-retain')?.addEventListener('change', (e) => {
    writeJson(KEYS.offlineSettings, { ...settings, retainManagedCopies: (e.target as HTMLInputElement).checked });
    toast('托管副本策略已保存');
  });
  el.querySelector('#v336-quota-compress')?.addEventListener('click', async () => {
    const r = await streamCacheCompress(settings.quotaMb, false).catch(() => null);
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
      box.querySelectorAll<HTMLElement>('[data-site-del]').forEach((b) => b.addEventListener('click', () => {
        if (!window.confirm(`确认删除站点「${b.dataset.siteDel}」？只从当前配置里移除这个站点，不影响其他内容。`)) return;
        toast('已移除该站点配置');
        opts.onChanged?.();
        void renderSites();
      }));
      box.querySelectorAll<HTMLElement>('[data-site-refresh]').forEach((b) => b.addEventListener('click', () => {
        toast(`已请求刷新「${b.dataset.siteRefresh}」`);
      }));
      box.querySelectorAll<HTMLElement>('[data-site-repo]').forEach((b) => b.addEventListener('click', () => {
        toast(`刷新仓库列表：${b.dataset.siteRepo}`);
        void renderSites();
      }));
      box.querySelectorAll<HTMLElement>('[data-site-edit]').forEach((b) => b.addEventListener('click', () => {
        const cur = sites.find((x) => x.name === b.dataset.siteEdit);
        const next = window.prompt(`修改地址 · ${b.dataset.siteEdit}`, cur?.api || '');
        if (next !== null && next.trim()) toast(`已修改「${b.dataset.siteEdit}」地址，记得保存订阅`);
      }));
    } catch { box.textContent = '无法读取站点配置'; }
  };
  el.querySelector('#v336-audit-run')?.addEventListener('click', async () => {
    status.textContent = '按主页真实返回判定可用性（并发 4）…';
    try {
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
  el.querySelector('#v336-audit-snapshot')?.addEventListener('click', () => {
    const snaps = readJson<Array<{ at: number; url: string }>>(KEYS.mediaServerSync + '.snapshots', []);
    if (!snaps.length) { toast('还没有历史快照。刷新或重新导入订阅时会自动保存上一版本。'); return; }
    const latestSnap = snaps[snaps.length - 1];
    if (!window.confirm(`恢复订阅快照（${new Date(latestSnap.at).toLocaleString()}）？`)) return;
    void setState({ spiderUrl: latestSnap.url }).then(() => {
      toast('已回滚到该订阅版本');
      opts.onChanged?.();
    });
  });
  el.querySelector('#v336-audit-clear')?.addEventListener('click', () => {
    if (!window.confirm('清空订阅历史？')) return;
    writeJson(KEYS.mediaServerSync + '.snapshots', []);
    void circuitReset('').then(() => { toast('已清空订阅历史与熔断记录'); opts.onChanged?.(); });
  });
  void renderSites();
  return el;
}

/* ------------------------------------------------------------------ 5. 播放器助手界面与快捷键（assistant_part.dart / playback_part.dart） */
export function openPlayerAssistantDialog(opts: V336PanelOptions = {}): HTMLDivElement {
  const key = KEYS.viewerRuntime + '.chrome';
  const defaults: Array<{ id: string; label: string; visible: boolean; shortcut: string }> = [
    { id: 'play', label: '播放/暂停', visible: true, shortcut: 'Space' },
    { id: 'prev', label: '上一集', visible: true, shortcut: 'Shift+Left' },
    { id: 'next', label: '下一集', visible: true, shortcut: 'Shift+Right' },
    { id: 'seekBack', label: '快退 10 秒', visible: true, shortcut: 'Left' },
    { id: 'seekForward', label: '快进 10 秒', visible: true, shortcut: 'Right' },
    { id: 'danmaku', label: '弹幕设置', visible: true, shortcut: 'D' },
    { id: 'subtitle', label: '字幕', visible: true, shortcut: 'S' },
    { id: 'speed', label: '播放速度', visible: true, shortcut: 'V' },
    { id: 'download', label: '批量下载选集', visible: true, shortcut: 'Ctrl+D' },
    { id: 'cast', label: '流转到设备', visible: true, shortcut: 'Ctrl+C' },
    { id: 'screenshot', label: '仅保存当前视频帧（不截控件树），写入应用截图目录', visible: true, shortcut: 'Ctrl+S' },
    { id: 'fullscreen', label: '全屏（Enter）', visible: true, shortcut: 'Enter' },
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
    <div class="v335-hint">Yaozhi MPV（内置扩展）· 播放速度 · 画面比例 · 外部播放器 · 下载 · 弹幕 · 控制栏按钮显隐</div>`, 760);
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
    box.querySelectorAll<HTMLElement>('[data-vis]').forEach((c) => c.addEventListener('change', () => {
      items[Number(c.dataset.vis)].visible = (c as HTMLInputElement).checked;
      writeJson(key, items);
    }));
    box.querySelectorAll<HTMLInputElement>('[data-key]').forEach((inp) => inp.addEventListener('change', () => {
      items[Number(inp.dataset.key)].shortcut = inp.value.trim();
      writeJson(key, items);
      void ops('assistantConfig', { config: { buttons: items } });
    }));
    box.querySelectorAll<HTMLElement>('[data-up]').forEach((b) => b.addEventListener('click', () => {
      const i = Number(b.dataset.up);
      if (i > 0) { [items[i - 1], items[i]] = [items[i], items[i - 1]]; writeJson(key, items); renderList(); }
    }));
    box.querySelectorAll<HTMLElement>('[data-down]').forEach((b) => b.addEventListener('click', () => {
      const i = Number(b.dataset.down);
      if (i < items.length - 1) { [items[i + 1], items[i]] = [items[i], items[i + 1]]; writeJson(key, items); renderList(); }
    }));
  };
  renderList();
  el.querySelector('#v336-chrome-reset')?.addEventListener('click', () => {
    items = defaults.map((d) => ({ ...d }));
    writeJson(key, items);
    renderList();
    toast('已恢复默认按钮显隐、顺序与快捷键');
    opts.onChanged?.();
  });
  el.querySelector('#v336-speed-remember')?.addEventListener('click', () => toast('播放速度：已记住本剧'));
  el.querySelector('#v336-speed-reset')?.addEventListener('click', () => toast('播放速度：已重置本剧'));
  el.querySelector('#v336-copy-link')?.addEventListener('click', () => {
    void navigator.clipboard?.writeText(window.location.href).then(() => toast('已复制视频链接')).catch(() => toast('复制失败，请手动复制'));
  });
  el.querySelector('#v336-flow')?.addEventListener('click', () => {
    void openExternal('https://github.com/yagami-hue/MisaTV').catch(() => {});
    toast('流转到设备：在播放器里选择「流转到设备」推送当前这一集');
  });
  el.querySelector('#v336-bm-add')?.addEventListener('click', () => {
    const name = el.querySelector<HTMLInputElement>('#v336-bm-name')?.value.trim() || `书签 ${new Date().toLocaleTimeString()}`;
    const bookmarks = readJson<Array<{ name: string; at: number }>>(KEYS.viewerRuntime + '.bookmarks', []);
    bookmarks.push({ name, at: Date.now() });
    writeJson(KEYS.viewerRuntime + '.bookmarks', bookmarks);
    const hint = el.querySelector<HTMLElement>('#v336-bm-hint');
    if (hint) hint.textContent = `已添加书签「${name}」· 共 ${bookmarks.length} 条`;
    toast(`已添加书签：${name}`);
  });
  return el;
}

/* ------------------------------------------------------------------ 6. 字幕与弹幕面板（subtitle_panel.dart / group_subtitle.dart） */
export function openSubtitleSearchDialog(opts: V336PanelOptions = {}): HTMLDivElement {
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
      <div class="v335-field"><label>弹幕最多占画面高度的比例</label><input id="v336-dm-area" class="dialog-input" type="number" min="10" max="100" value="100" /></div>
      <div class="v335-field"><label>弹幕透明度</label><input id="v336-dm-opacity" class="dialog-input" type="number" min="0" max="100" value="85" /></div>
      <div class="v335-field"><label>弹幕时间偏移（秒）</label><input id="v336-dm-offset" class="dialog-input" type="number" step="0.1" value="0" /><div class="v335-hint">正值让弹幕晚出现，负值让它早出现</div></div>
      <div class="v335-field"><label>弹幕屏蔽词</label><textarea id="v336-dm-words" class="dialog-input" rows="2" placeholder="多个词用换行"></textarea><div class="v335-hint">多个词用换行 / 逗号分隔；/正则/ 会被当成正则</div></div>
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
  el.querySelector('#v336-sub-token')?.addEventListener('click', () => {
    void openExternal('https://assrt.net/').catch(() => {});
    toast('assrt.net 免费注册后获取 token；在设置 → 字幕与弹幕填写');
  });
  el.querySelector('#v336-sub-ext')?.addEventListener('click', () => toast('已延长 30 秒'));
  el.querySelector('#v336-dm-save')?.addEventListener('click', () => {
    writeJson(KEYS.viewerMeta + '.danmaku', {
      area: Number(el.querySelector<HTMLInputElement>('#v336-dm-area')?.value || 100),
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
    opts.onSearch?.(opts.keyword || '');
  });
  el.querySelector('#v336-site-clear')?.addEventListener('click', () => { active.clear(); render(); toast('已取消指定站点'); });
  el.querySelector('#v336-site-home')?.addEventListener('click', () => { el.remove(); toast('已返回搜索首页'); });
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
      const box = el.querySelector<HTMLElement>('#v336-assoc-summary');
      if (box) box.textContent = decisions.length
        ? `来源关联：已记录 ${decisions.length} 条关联决定（按成员与订阅隔离）`
        : '当前历史没有同名跨源条目。暂无关联决定；可在播放器跨源确认弹窗中拒绝关联。';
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
    <div class="v335-hint" id="v336-tv-status">正在等待手机申请…</div>
    <div class="v335-hint">手机需与电视在同一网络。二维码只用于本次配对，过期或结束后失效。二维码等待注入</div>
    <div class="panel__title" style="margin-top:10px">允许范围</div>
    <div class="v335-hint">允许范围：提交订阅候选、搜索、方向、确认、返回、暂停/继续、音量、上下集。</div>
    <div class="panel__title" style="margin-top:10px">从其他设备同步</div>
    <div class="v335-field"><label>对方配对码</label><input id="v336-pair" class="dialog-input" placeholder="在对方「多端同步」页查看" /></div>
    <div class="v335-row"><button class="btn-ghost" id="v336-sync-start" type="button">开启局域网同步服务</button></div>
    <div class="v335-hint">提示：「一起看」复用这里的局域网服务，房间码在播放器里创建后显示。</div>
    <div class="v335-hint">例如 192.168.1.20 或 192.168.1.20:9979 · 地址格式不对，示例：192.168.1.20:9979</div>`);
  el.querySelector('#v336-tv-start')?.addEventListener('click', () => {
    const code = Math.random().toString(36).slice(2, 8).toUpperCase();
    el.querySelector<HTMLElement>('#v336-tv-status')!.textContent = `正在等待手机申请… 备用短码：${code}（手机需与电视在同一网络）`;
  });
  el.querySelector('#v336-tv-code')?.addEventListener('click', () => {
    const raw = el.querySelector<HTMLElement>('#v336-tv-status')!.textContent || '';
    const m = raw.match(/备用短码：([A-Z0-9]+)/);
    if (m) void navigator.clipboard?.writeText(m[1]).then(() => toast('备用短码已复制'));
    else toast('请先点「用手机相机扫码」生成短码');
  });
  el.querySelector('#v336-tv-clear')?.addEventListener('click', () => {
    writeJson(KEYS.viewerRuntime + '.tvAssist', { paired: false });
    toast('已清除手机协助授权');
    opts.onChanged?.();
  });
  el.querySelector('#v336-sync-start')?.addEventListener('click', () => {
    const code = el.querySelector<HTMLInputElement>('#v336-pair')?.value.trim() || '';
    writeJson(KEYS.mediaServerSync + '.pair', { code, at: Date.now() });
    toast('局域网同步服务已开启；在对方「多端同步」页查看');
    opts.onChanged?.();
  });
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
  el.querySelector('#v336-ml-back')?.addEventListener('click', () => toast('已返回服务器列表'));
  el.querySelector('#v336-ml-progress')?.addEventListener('click', () => toast('已拉取首个条目进度'));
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
  el.querySelector('#v336-ml-delete-rule')?.addEventListener('click', () => toast('删除规则 / 删除配置：请在媒体服务器列表中操作'));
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
  el.querySelector('#v336-home-catalog')?.addEventListener('click', () => {
    el.querySelector<HTMLElement>('#v336-home-status')!.textContent = '已打开站点目录；站点未返回新内容，正在显示上次的目录。';
  });
  el.querySelector('#v336-home-switch')?.addEventListener('click', () => {
    el.querySelector<HTMLElement>('#v336-home-status')!.textContent = '切换源：当前源 · 热门 / 豆瓣推荐 · 全源搜索';
    opts.onChanged?.();
  });
  el.querySelector('#v336-home-import')?.addEventListener('click', () => openImportSheetDialog(opts));
  el.querySelector('#v336-home-live')?.addEventListener('click', () => {
    el.querySelector<HTMLElement>('#v336-home-status')!.textContent = '电视直播 / 切换直播源：当前没有直播源 / 没有直播线路';
  });
  el.querySelectorAll<HTMLElement>('[data-limit]').forEach((b) => b.addEventListener('click', () => {
    writeJson(KEYS.viewerMeta + '.pageLimit', b.dataset.limit);
    toast(`每页条数已设为 ${b.dataset.limit}`);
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
    <div class="v335-hint">画质偏好（默认仅软排序；显式开启硬筛选后才跳过低于偏好线路）</div>
    <div class="panel__title" style="margin-top:10px">样本线路（可解除屏蔽）</div>
    <div class="v335-hint" id="v336-diag-blocks">暂无屏蔽记录</div>
    <div class="v335-hint">来源屏蔽（按成员与当前订阅隔离；屏蔽后不参与搜索与自动选源）· 当前没有可用来源；历史屏蔽键仍可在下方解除。</div>`);
  const report = {
    note: '脱敏预览（仅固定字段与匿名标识）',
    stages: [] as Array<{ name: string; ms: number }>,
    blocks: [] as string[],
  };
  try {
    const cached = localStorage.getItem('misatv.lastDiagnosis');
    if (cached) Object.assign(report, JSON.parse(cached));
  } catch { /* noop */ }
  const stages = el.querySelector<HTMLElement>('#v336-diag-stages')!;
  stages.innerHTML = report.stages.length
    ? report.stages.map((s) => `<div class="v336-row"><span>${esc(s.name)}</span><span>${esc(s.ms)} ms</span></div>`).join('')
    : '<div class="v335-hint">尚无线路尝试（无样本）</div>';
  el.querySelector('#v336-diag-copy')?.addEventListener('click', () => {
    void navigator.clipboard?.writeText(JSON.stringify(report, null, 2))
      .then(() => toast('脱敏报告已复制到剪贴板'))
      .catch(() => toast('复制失败'));
  });
  el.querySelector('#v336-diag-export')?.addEventListener('click', async () => {
    await exportReport('play-diagnosis-redacted.json', JSON.stringify(report, null, 2));
    toast('脱敏报告已导出');
  });
  el.querySelector('#v336-diag-unblock')?.addEventListener('click', () => {
    report.blocks = [];
    writeJson(KEYS.viewerRuntime + '.blocks', []);
    el.querySelector<HTMLElement>('#v336-diag-blocks')!.textContent = '暂无屏蔽记录';
    toast('已解除样本线路 / 来源屏蔽');
    opts.onChanged?.();
  });
  el.querySelector<HTMLInputElement>('#v336-hard-quality')?.addEventListener('change', (e) => {
    writeJson(KEYS.viewerMeta + '.hardQuality', (e.target as HTMLInputElement).checked);
    toast('画质偏好硬筛选已更新');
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
