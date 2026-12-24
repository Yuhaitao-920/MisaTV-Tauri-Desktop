/**
 * 订阅仓库选择器（对齐上游 `ui/widgets/repo_picker.dart`）。
 *
 * 多仓按 URL 分组、单仓单独列出；只加载当前选中的子仓，不合并全部站点。
 * 切换与刷新互斥，lazy 子仓拉取失败只提示不抛异常（activateProfileWithFeedback）。
 */
import { configProfilesList, importSubscription, repoPickerHandle, type ConfigProfile } from './api';

export interface RepoPickerOptions {
  activeProfileId?: string;
  large?: boolean;
  onActivated?: (profile: ConfigProfile) => void;
}

function esc(s: unknown): string {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

function groupProfiles(profiles: ConfigProfile[]): {
  groups: Array<{ id: string; name: string; url: string; children: ConfigProfile[] }>;
  standalone: ConfigProfile[];
} {
  const byUrl = new Map<string, ConfigProfile[]>();
  const standalone: ConfigProfile[] = [];
  for (const p of profiles) {
    const url = (p.url ?? '').trim();
    if (!url) {
      standalone.push(p);
      continue;
    }
    const arr = byUrl.get(url) ?? [];
    arr.push(p);
    byUrl.set(url, arr);
  }
  const groups: Array<{ id: string; name: string; url: string; children: ConfigProfile[] }> = [];
  for (const [url, children] of byUrl) {
    if (children.length > 1) {
      const host = (() => { try { return new URL(url).host; } catch { return url; } })();
      groups.push({ id: url, name: host, url, children });
    } else {
      standalone.push(children[0]);
    }
  }
  groups.sort((a, b) => a.name.localeCompare(b.name));
  standalone.sort((a, b) => a.name.localeCompare(b.name));
  return { groups, standalone };
}

export async function showRepoPicker(opts: RepoPickerOptions = {}): Promise<void> {
  let profiles: ConfigProfile[] = [];
  try {
    profiles = await configProfilesList();
  } catch {
    profiles = [];
  }
  const { groups, standalone } = groupProfiles(profiles);
  const data = await repoPickerHandle({
    activeProfileId: opts.activeProfileId ?? '',
    large: opts.large ?? false,
    depotGroups: groups.map((g) => ({ id: g.id, name: g.name, url: g.url, children: g.children.map((p) => ({ id: p.id, name: p.name })) })),
    standaloneProfiles: standalone.map((p) => ({ id: p.id, name: p.name })),
  });
  const el = document.createElement('div');
  el.className = 'overlay';
  const large = opts.large ?? false;
  el.innerHTML = `
    <div class="dialog" style="width:min(${large ? 760 : 540}px,94vw);max-height:82vh;overflow:auto">
      <h2>${esc(data.title ?? (large ? '切换仓库 / 订阅' : '选择订阅'))}</h2>
      <p>${esc(data.description ?? '多仓只加载当前子仓；其余子仓切换时才拉取，不会合并全部站点。')}</p>
      <div id="repo-body">
        ${data.empty ? `<div class="empty">${esc(data.emptyHint ?? '还没有订阅，请先导入配置')}</div>` : ''}
        ${(data.groups as Array<Record<string, unknown>> ?? []).map((g) => `
          <div class="set-section is-open" style="border:1px solid var(--border);border-radius:10px;padding:10px;margin-bottom:10px">
            <div class="setting-item">
              <span class="setting-item__label">${esc(g.name)}<small>${esc(g.url)}</small></span>
              <button class="btn-ghost btn-ghost--sm" data-refresh="${esc(g.id)}" ${g.canRefresh ? '' : 'disabled'}>刷新多仓</button>
            </div>
            ${(g.children as Array<Record<string, unknown>> ?? []).map((c) => `
              <button class="choice-item ${c.active ? 'is-active' : ''}" data-profile="${esc(c.id)}" ${c.canSelect ? '' : 'disabled'}>
                ${esc(c.name)} ${c.active ? '当前 ✓' : c.busy ? '切换中…' : '切换 ›'}
              </button>`).join('')}
          </div>`).join('')}
        ${(data.standalone as Array<Record<string, unknown>> ?? []).length ? `<div class="panel__title">${esc(data.standaloneLabel ?? '单仓订阅')}</div>` : ''}
        ${(data.standalone as Array<Record<string, unknown>> ?? []).map((p) => `
          <button class="choice-item ${p.active ? 'is-active' : ''}" data-profile="${esc(p.id)}" ${p.canSelect ? '' : 'disabled'}>
            ${esc(p.name)} ${p.active ? '当前 ✓' : p.busy ? '切换中…' : '切换 ›'}
          </button>`).join('')}
      </div>
      <div id="repo-status" class="set-hint" style="margin-top:8px"></div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>
    </div>`;
  document.body.appendChild(el);
  const status = el.querySelector<HTMLElement>('#repo-status')!;
  const setStatus = (text: string) => { status.textContent = text; };
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });

  let busy = false;
  const run = async (text: string, label: string, profile?: ConfigProfile) => {
    if (busy) { setStatus('正在切换订阅，请稍候'); return; }
    busy = true;
    setStatus(`正在加载「${label}」…`);
    try {
      const count = await importSubscription(text);
      const fb = await repoPickerHandle({ action: 'activateFeedback', id: profile?.id ?? text, error: '' });
      setStatus(count > 0 ? `已切换：${label}（${count} 个站点）` : String(fb.message ?? ''));
      if (profile) opts.onActivated?.(profile);
    } catch (err) {
      const fb = await repoPickerHandle({ action: 'activateFeedback', id: profile?.id ?? text, error: String(err) });
      setStatus(String(fb.message ?? `切换失败：${String(err)}`));
    } finally {
      busy = false;
    }
  };

  el.querySelectorAll<HTMLButtonElement>('[data-profile]').forEach((b) => {
    b.addEventListener('click', () => {
      const id = b.dataset.profile ?? '';
      const profile = profiles.find((p) => p.id === id);
      if (!profile) return;
      void run(profile.rawJson, profile.name, profile);
    });
  });
  el.querySelectorAll<HTMLButtonElement>('[data-refresh]').forEach((b) => {
    b.addEventListener('click', () => {
      const url = b.dataset.refresh ?? '';
      const group = groups.find((g) => g.id === url);
      void run(url, group?.name ?? url);
    });
  });
}
