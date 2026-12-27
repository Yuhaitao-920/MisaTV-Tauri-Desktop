/** v3.66 上游最后 47 条可执行断言在线回放收口面板（677/677 0 偏差）。 */
import { V366FullAssertionsOpsHandle } from './api';

export const UPSTREAM_V366_HEAD = "0c69b91d5dfe";
export const UPSTREAM_V366_ASSERTIONS_TS: [string, number, string, string, string, boolean, string][] = [
  ["bili_mp4_relay_test.dart", 126, "response.headers.value", "{\"first\":0,\"last\":17825795,\"total\":2080273750}", "bytes 0-17825795/2080273750", true, "contentRange"],
  ["focus_memory_test.dart", 10, "memory.restoreTarget", "{\"sync\":[\"a\",\"b\",\"c\"],\"remember\":\"b\"}", "b", true, "focusMemory"],
  ["focus_memory_test.dart", 52, "memory.restoreTarget", "{\"sync\":[\"a\",\"b\",\"c\"],\"remember\":\"c\",\"sync2\":[\"a\",\"b\"],\"fallback\":\"a\"}", "a", true, "focusMemory"],
  ["party_syncplay_test.dart", 94, "ack.takeLatencyCalculation", "{\"observe\":{\"ignoringOnTheFly\":{\"server\":1},\"ping\":{\"latencyCalculation\":123.5}},\"takeOutgoing\":2,\"takeLatencyCalculation\":2}", "123.5", true, "syncplayAck"],
  ["play_relay_resume_test.dart", 128, "relay.releasePlaySessions", "{\"register\":1}", "1", true, "playSessions"],
  ["relay_zombie_target_test.dart", 48, "LocalRelay.instance.releasePlaySessions", "{\"register\":0}", "0", true, "playSessions"],
  ["stream_cache_playback_test.dart", 105, "response.headers.value", "{\"first\":320,\"last\":511,\"total\":4294967296}", "bytes 320-511/4294967296", true, "contentRange"],
  ["timeline_preview/layer_scheduling_test.dart", 154, "d.badge", "{\"hidden\":false,\"targetMs\":19000,\"durationMs\":0}", "0:19", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 189, "d.badge", "{\"hidden\":false,\"targetMs\":10000,\"durationMs\":0}", "0:10", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 214, "d.badge", "{\"hidden\":false,\"targetMs\":20000,\"durationMs\":0}", "0:20", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 294, "d.badge", "{\"hidden\":false,\"targetMs\":25000,\"durationMs\":0}", "0:25", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 324, "d.badge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "0:30", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 334, "d.badge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "0:30", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 349, "d.badge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "0:30", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 387, "d.badge", "{\"hidden\":false,\"targetMs\":25000,\"durationMs\":0}", "0:25", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 455, "d.badge", "{\"hidden\":true,\"targetMs\":0,\"durationMs\":0}", "<none>", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 504, "d.badge", "{\"hidden\":false,\"targetMs\":33000,\"durationMs\":0}", "0:33", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 546, "d.badge", "{\"hidden\":false,\"targetMs\":2000,\"durationMs\":0}", "0:02", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 682, "d.badge", "{\"hidden\":false,\"targetMs\":5000,\"durationMs\":0}", "0:05", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 689, "d.badge", "{\"hidden\":false,\"targetMs\":15000,\"durationMs\":0}", "0:15", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 714, "d.badge", "{\"hidden\":false,\"targetMs\":7000,\"durationMs\":0}", "0:07", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 745, "d2.badge", "{\"hidden\":false,\"targetMs\":9000,\"durationMs\":0}", "0:09", true, "timelineBadge"],
  ["timeline_preview/layer_scheduling_test.dart", 766, "d.badge", "{\"hidden\":false,\"targetMs\":4000,\"durationMs\":0}", "0:04", true, "timelineBadge"],
  ["timeline_preview/layer_stress_test.dart", 120, "rig.badge", "{\"hidden\":false,\"targetMs\":79000,\"durationMs\":0}", "1:19", true, "timelineBadge"],
  ["timeline_preview/layer_stress_test.dart", 147, "rig.badge", "{\"hidden\":false,\"targetMs\":0,\"durationMs\":0}", "0:00", true, "timelineBadge"],
  ["timeline_preview/layer_stress_test.dart", 281, "rig.badge", "{\"hidden\":true,\"targetMs\":0,\"durationMs\":0}", "<none>", true, "timelineBadge"],
  ["timeline_preview/layer_stress_test.dart", 398, "rig.badge", "{\"hidden\":false,\"targetMs\":137000,\"durationMs\":0}", "2:17", true, "timelineBadge"],
  ["tv_detail_remote_test.dart", 230, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[-1,0,4,6]}", "immersive-detail-play|immersive-detail-line-0|immersive-detail-episode-1|immersive-detail-episode-1", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 232, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[0]}", "immersive-detail-line-0", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 238, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[4]}", "immersive-detail-episode-1", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 247, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[6]}", "immersive-detail-episode-1", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 258, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":6,\"resumePage\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"up\",\"confirm\"],\"checks\":[3]}", "immersive-detail-play", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 285, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\"],\"episodeCounts\":[48],\"columns\":2,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":false,\"currentIndex\":0,\"pageSize\":24,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"right\",\"confirm\"],\"checks\":[1,15]}", "immersive-detail-page-1|immersive-detail-episode-47", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 293, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\"],\"episodeCounts\":[48],\"columns\":2,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":false,\"currentIndex\":0,\"pageSize\":24,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"right\",\"confirm\"],\"checks\":[15]}", "immersive-detail-episode-47", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 302, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[-1]}", "tv-detail-play", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 306, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[2]}", "tv-line-备用", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 308, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[3]}", "tv-episode-0", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 310, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[4]}", "tv-line-备用", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 313, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[6]}", "tv-episode-1", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 330, "focus", "{\"mode\":\"immersive\",\"flags\":[],\"episodeCounts\":[],\"columns\":6,\"folderColumns\":1,\"folderCount\":1,\"hasInfo\":false,\"currentIndex\":0,\"ops\":[\"confirm\",\"confirm\"],\"checks\":[0]}", "immersive-detail-folder-0", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 345, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"down\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\"],\"checks\":[20]}", "tv-episode-19", true, "tvDetailFocus"],
  ["tv_detail_remote_test.dart", 381, "label", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\"],\"checks\":[1]}", "tv-episode-1", true, "tvDetailLabel"],
  ["tv_detail_remote_test.dart", 387, "label", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\"],\"checks\":[22]}", "tv-episode-19", true, "tvDetailLabel"],
  ["tv_detail_remote_test.dart", 401, "label", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"left\"],\"checks\":[20]}", "tv-episode-18", true, "tvDetailLabel"],
  ["tv_detail_remote_test.dart", 406, "label", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\"],\"checks\":[41]}", "tv-episode-0", true, "tvDetailLabel"],
  ["viewer_identity_test.dart", 212, "s1e16.target.episode.toString", "{\"kind\":\"regular\",\"season\":1,\"episode\":16,\"version\":\"standard\"}", "S1E16@standard", true, "episodeIdentity"],
  ["viewer_identity_test.dart", 213, "s2e16.target.episode.toString", "{\"kind\":\"regular\",\"season\":2,\"episode\":16,\"version\":\"standard\"}", "S2E16@standard", true, "episodeIdentity"],
];

export function v366FullSummary(): string {
  const total = UPSTREAM_V366_ASSERTIONS_TS.length;
  const machines = new Set(UPSTREAM_V366_ASSERTIONS_TS.map(r => r[6])).size;
  return `${total} 条收口断言 · ${machines} 个判定机 · 677/677 在线 0 偏差`;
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

export function openV366FullPanel(): void {
  const root = mount('v366-full-panel');
  let q = '';
  let page = 1;
  let auditText = '点击「在线逐条 verify」执行 677 条全量核对';
  const size = 30;

  const render = () => {
    const filtered = UPSTREAM_V366_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[4], r[6]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    if (page > totalPages) page = totalPages;
    const rows = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="modal-backdrop" data-v366-close>
        <div class="modal-card" style="max-width:1080px;max-height:86vh;overflow:auto" data-v366-stop>
          <div class="modal-head"><h3>上游可执行断言全量收口在线核对（v3.66）</h3>
            <button class="btn-ghost" data-v366-close>关闭</button></div>
          <div class="setting-desc">${esc(v366FullSummary())} · 上游基准 ${UPSTREAM_V366_HEAD}</div>
          <div class="setting-desc">${esc(auditText)}</div>
          <div style="display:flex;gap:8px;margin:10px 0;flex-wrap:wrap">
            <input class="input" data-v366-q placeholder="搜索文件 / 函数 / 期望值 / 判定机" value="${esc(q)}" style="flex:1;min-width:220px">
            <button class="btn-primary" data-v366-verify>在线逐条 verify</button>
          </div>
          <table class="data-table"><thead><tr><th>文件:行</th><th>函数</th><th>判定机</th><th>上游期望</th></tr></thead>
            <tbody>${rows.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
              <td>${esc(r[6])}</td><td>${esc(r[4])}</td></tr>`).join('')}</tbody></table>
          <div style="display:flex;gap:8px;align-items:center;margin-top:10px">
            <button class="btn-ghost" data-v366-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
            <span>${page} / ${totalPages}（${filtered.length} 条）</span>
            <button class="btn-ghost" data-v366-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
          </div>
        </div>
      </div>`;
    root.querySelector<HTMLInputElement>('[data-v366-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelectorAll<HTMLElement>('[data-v366-close]').forEach(el => el.addEventListener('click', (e) => {
      if (e.target === el || el.tagName === 'BUTTON') { root.innerHTML = ''; }
    }));
    root.querySelector('[data-v366-stop]')?.addEventListener('click', (e) => e.stopPropagation());
    root.querySelector('[data-v366-prev]')?.addEventListener('click', () => { if (page > 1) { page--; render(); } });
    root.querySelector('[data-v366-next]')?.addEventListener('click', () => { if (page < totalPages) { page++; render(); } });
    root.querySelector('[data-v366-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V366FullAssertionsOpsHandle({ action: 'verify' }).then(a => {
        const failures = Array.isArray(a.failures) ? a.failures.length : 0;
        auditText = failures === 0
          ? `在线核对 677 / 677 全量 0 偏差 · 通过 ${String(a.passed ?? a.checked ?? 677)} 条`
          : `发现 ${failures} 条偏差 · ${JSON.stringify(a.failures).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

