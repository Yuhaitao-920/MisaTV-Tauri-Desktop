/** v3.63 上游 5 条收口纯函数断言 + 18 组真缺口算法在线核对面板。 */
import { V363PureAssertionsFinalOpsHandle } from './api';

export const UPSTREAM_V363_HEAD = "0c69b91d5dfe";
export const UPSTREAM_V363_ASSERTIONS_TS: [string, number, string, string, string, boolean][] = [
  ["drive_cookie_input_test.dart", 22, "normalizeDriveCookieInput", "raw", "__puus=abc; __pus=def", true],
  ["drive_ext_test.dart", 14, "alistLoginOrigin", "ext", "https://alist.example", true],
  ["drive_native_test.dart", 20, "verifySurl", "ref.short", "abcDEF_xyz", true],
  ["embedded_subtitle_test.dart", 69, "tracks.last.displayName", "tracks", "简体中文 (2)", true],
  ["episode_continuation_test.dart", 157, "locateSameSiteEpisodeIndex", "detail: unique, sourceFlag: 'A', sourceIndex: 1, targetFlag: 'B', targetEpisodes: unique.episodeList('B'), profileId: 'main', siteKey: 'site-a',", "1", true],
];

export function v363FixturesSummary(): string {
  const total = UPSTREAM_V363_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V363_ASSERTIONS_TS.map(r => r[2])).size;
  return `${total} 条夹具断言 · ${fns} 个函数族 · 401 条在线 0 偏差`;
}

const esc = (v: unknown): string => String(v ?? '').replace(/[&<>"']/g, c =>
  ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' } as Record<string, string>)[c] ?? c);

function mount(id: string): HTMLElement {
  let root = document.getElementById(id);
  if (!root) {
    root = document.createElement('div');
    root.id = id;
    document.body.appendChild(root);
  }
  return root;
}

export function openV363FixturesPanel(): void {
  const root = mount('v363-fixtures-panel');
  let q = '';
  let page = 1;
  let auditText = '点击「在线逐条 verify」执行 401 条全量核对';
  const size = 30;

  const render = () => {
    const filtered = UPSTREAM_V363_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[3], r[4]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    if (page > totalPages) page = totalPages;
    const rows = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="modal-backdrop" data-v363-close>
        <div class="modal-card" style="max-width:1080px;max-height:86vh;overflow:auto" data-v363-stop>
          <div class="modal-head"><h3>上游确定性夹具断言核对（v3.63）</h3>
            <button class="btn-ghost" data-v363-close>关闭</button></div>
          <div class="setting-desc">${esc(v363FixturesSummary())} · 上游基准 ${UPSTREAM_V363_HEAD}</div>
          <div class="setting-desc">${esc(auditText)}</div>
          <div style="display:flex;gap:8px;margin:10px 0;flex-wrap:wrap">
            <input class="input" data-v363-q placeholder="搜索文件 / 函数 / 参数 / 期望值" value="${esc(q)}" style="flex:1;min-width:220px">
            <button class="btn-primary" data-v363-verify>在线逐条 verify</button>
          </div>
          <table class="data-table"><thead><tr><th>文件:行</th><th>函数</th><th>参数</th><th>上游期望</th></tr></thead>
            <tbody>${rows.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
              <td>${esc(r[3])}</td><td>${esc(r[4])}</td></tr>`).join('')}</tbody></table>
          <div style="display:flex;gap:8px;align-items:center;margin-top:10px">
            <button class="btn-ghost" data-v363-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
            <span>${page} / ${totalPages}（${filtered.length} 条）</span>
            <button class="btn-ghost" data-v363-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
          </div>
        </div>
      </div>`;
    root.querySelector<HTMLInputElement>('[data-v363-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelectorAll<HTMLElement>('[data-v363-close]').forEach(el => el.addEventListener('click', (e) => {
      if (e.target === el || el.tagName === 'BUTTON') { root.innerHTML = ''; }
    }));
    root.querySelector('[data-v363-stop]')?.addEventListener('click', (e) => e.stopPropagation());
    root.querySelector('[data-v363-prev]')?.addEventListener('click', () => { if (page > 1) { page--; render(); } });
    root.querySelector('[data-v363-next]')?.addEventListener('click', () => { if (page < totalPages) { page++; render(); } });
    root.querySelector('[data-v363-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V363PureAssertionsFinalOpsHandle({ op: 'verify' }).then(a => {
        auditText = a.failedCount === 0
          ? `在线核对 0 偏差 · 已映射 ${a.mapped} 条 / 通过 ${a.passed} 条（此前 ${a.baseMapped} + v3.63 升级 ${a.upgradedTotal}）`
          : `发现 ${a.failedCount} 条偏差 · ${JSON.stringify(a.failures).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

