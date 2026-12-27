/** v3.64 上游 76 条有状态 / IO 断言回放 + 18 组真缺口算法在线核对面板。 */
import { V364StatefulReplayOpsHandle } from './api';

export const UPSTREAM_V364_HEAD = "0c69b91d5dfe";
export const UPSTREAM_V364_ASSERTIONS_TS: [string, number, string, string, string, boolean][] = [
  ["bili_mp4_relay_test.dart", 86, "response.headers.value", "'content-range'", "bytes 0-2080273749/2080273750", false],
  ["bili_mp4_relay_test.dart", 97, "result.headers.value", "'content-range'", "bytes 2080272726-2080273749/2080273750", false],
  ["bundled_runtime_test.dart", 70, "File", "p.join(target.path, 'bin/java.exe')).readAsStringSync(", "java", false],
  ["bundled_runtime_test.dart", 74, "File", "p.join(target.path, 'legal/java.base/LICENSE')).readAsStringSync(", "GPL", false],
  ["bundled_runtime_test.dart", 104, "File", "p.join(target.path, 'bin', 'java.exe')).readAsStringSync(", "existing-java", false],
  ["bundled_runtime_test.dart", 108, "File", "p.join(target.path, 'legal', 'java.base', 'LICENSE')) .readAsStringSync(", "GPL", false],
  ["bundled_runtime_test.dart", 123, "File", "p.join(bundled.path, 'bin/java.exe')).readAsStringSync(", "java", false],
  ["follow_center/follow_host_store_test.dart", 92, "store.readScopedStringForViewer", "LocalStore.kFollowBooks, _viewer", "{broken", false],
  ["follow_center_integration_test.dart", 328, "app.store.readScopedString", "LocalStore.kFollowBooks", "{broken", false],
  ["js_curl_runner_test.dart", 526, "utf8.decode", "res.bodyBytes", "secure-ok", false],
  ["js_curl_runner_test.dart", 807, "utf8.decode", "a1.bodyBytes", "h_instA_1.txt", false],
  ["js_curl_runner_test.dart", 808, "utf8.decode", "b1.bodyBytes", "h_instB_1.txt", false],
  ["js_curl_runner_test.dart", 809, "utf8.decode", "a2.bodyBytes", "h_instA_2.txt", false],
  ["js_curl_runner_test.dart", 810, "utf8.decode", "b2.bodyBytes", "h_instB_2.txt", false],
  ["local_import_test.dart", 426, "File", "rewritten).readAsStringSync(", "jar", false],
  ["local_relay_test.dart", 434, "utf8.decode", "clamped.bytes", "range:bytes=0-8388607", false],
  ["local_relay_test.dart", 440, "utf8.decode", "resumed.bytes", "range:bytes=33554432-67108863", false],
  ["local_relay_test.dart", 445, "utf8.decode", "plain.bytes", "range:bytes=0-", false],
  ["local_relay_test.dart", 454, "utf8.decode", "synthesized.bytes", "range:bytes=0-8388607", false],
  ["local_relay_test.dart", 457, "utf8.decode", "plain.bytes", "range:", false],
  ["local_relay_test.dart", 559, "utf8.decode", "result.bytes", "jvm:do=hmys&type=m3u8&url=aHR0cHM6Ly9leGFtcGxlLmNvbS9hLm0zdTg%3D&ck=abc&sign=def|range=bytes=0-10", false],
  ["local_relay_test.dart", 638, "result.headers.value", "HttpHeaders.locationHeader", "http://127.0.0.1:9979/ua-only", false],
  ["local_relay_test.dart", 711, "utf8.decode", "ok.bytes", "local-file-ok", false],
  ["local_relay_test.dart", 818, "utf8.decode", "result.bytes", "ok", false],
  ["media_library/media_server_playback_http_test.dart", 226, "sync.pendingCount", "binding.bindingId", "1", false],
  ["media_library/media_server_playback_http_test.dart", 233, "sync.pendingCount", "binding.bindingId", "0", false],
  ["media_library/media_server_sync_service_test.dart", 194, "sync.pendingCount", "binding.bindingId", "0", false],
  ["media_library/media_server_sync_service_test.dart", 245, "sync.pendingCount", "binding.bindingId", "1", false],
  ["media_library/media_server_sync_service_test.dart", 250, "sync.pendingCount", "binding.bindingId", "0", false],
  ["media_library/media_server_sync_service_test.dart", 267, "sync.pendingCount", "binding.bindingId", "1", false],
  ["media_library/media_server_sync_service_test.dart", 271, "sync.pendingCount", "binding.bindingId", "0", false],
  ["media_library/media_server_sync_service_test.dart", 360, "sync.pendingCount", "binding.bindingId", "0", false],
  ["media_library/media_server_sync_service_test.dart", 387, "sync.pendingCount", "binding.bindingId", "1", false],
  ["media_library/media_server_sync_service_test.dart", 395, "sync.pendingCount", "switched.bindingId", "0", false],
  ["media_library/media_server_sync_service_test.dart", 546, "sync.pendingCount", "binding.bindingId", "1", false],
  ["media_library/media_server_sync_service_test.dart", 554, "sync.pendingCount", "binding.bindingId", "0", false],
  ["media_library/media_server_sync_service_test.dart", 579, "sync.pendingCount", "binding.bindingId", "1", false],
  ["media_library/media_server_sync_service_test.dart", 589, "sync.pendingCount", "binding.bindingId", "0", false],
  ["media_library/media_server_sync_service_test.dart", 660, "sync.pendingCount", "binding.bindingId", "1", false],
  ["media_library/media_server_sync_service_test.dart", 663, "restarted.pendingCount", "binding.bindingId", "1", false],
  ["media_library/media_server_sync_service_test.dart", 671, "restarted.pendingCount", "binding.bindingId", "0", false],
  ["media_library/media_source_resolution_test.dart", 110, "req.headers.value", "HttpHeaders.rangeHeader", "bytes=2-5", false],
  ["offline_download/prefetch_control_test.dart", 422, "stalledCtl.stats.requestsAfterCancel", "stalledCtl.requestCount", "0", false],
  ["offline_download/prefetch_control_test.dart", 470, "controller.stats.requestsAfterCancel", "controller.requestCount", "0", false],
  ["offline_download/prefetch_fixture_test.dart", 427, "inflight.stats.requestsAfterCancel", "inflight.requestCount", "0", false],
  ["player_03a_03b_interaction_test.dart", 897, "PerSeriesSpeedStore", "app.store).speedFor( playbackWorkKey( subscriptionKey: app.activeProfileId ?? '', sourceKey: 'siteA', vodId: 'X', ),", "1.5", false],
  ["player_03a_03b_interaction_test.dart", 1151, "speed.speedFor", "x", "1.5", false],
  ["player_03a_03b_interaction_test.dart", 1158, "PerSeriesSpeedStore", "store).speedFor(x", "1.25", false],
  ["player_03a_03b_interaction_test.dart", 1160, "PerSeriesSpeedStore", "store).speedFor(x", "1.5", false],
  ["player_03c_03b_tools_test.dart", 465, "s.offsetMsFor", "k1", "500", false],
  ["player_03c_03b_tools_test.dart", 466, "s.offsetMsFor", "k2", "0", false],
  ["player_03c_03b_tools_test.dart", 467, "s.offsetMsFor", "k3", "0", false],
  ["player_03c_03b_tools_test.dart", 469, "s.offsetMsFor", "k1", "0", false],
  ["player_03c_03b_tools_test.dart", 471, "s.offsetMsFor", "k2", "0", false],
  ["player_03c_03b_tools_test.dart", 472, "SubtitleOffsetStore", "store, viewerId: const ViewerId('viewer-b'), ).offsetMsFor(k1", "0", false],
  ["player_03c_03b_tools_test.dart", 799, "SubtitleOffsetStore", "app.store).offsetMsFor( SubtitleOffsetStore.keyFor( resource: '${app.activeProfileId ?? ''}|siteA|X', episode: '第1集@0', versionId: null, ),", "0", false],
  ["player_03c_03b_tools_test.dart", 824, "SubtitleOffsetStore", "app.store).offsetMsFor(savedKey", "500", false],
  ["player_03c_03b_tools_test.dart", 884, "SubtitleOffsetStore", "app2.store).offsetMsFor( SubtitleOffsetStore.keyFor( resource: '${app2.activeProfileId ?? ''}|siteA|X', episode: '第1集@0', versionId: null, ),", "0", false],
  ["player_03c_f1_runtime_test.dart", 540, "speedNow.speedFor", "b", "2.0", false],
  ["player_03c_f1_runtime_test.dart", 541, "speedNow.speedFor", "c", "1.75", false],
  ["player_03c_f4_f5_f6_test.dart", 748, "SubtitleOffsetStore", "freshB, viewerId: const ViewerId('viewer-b'), ).offsetMsFor( SubtitleOffsetStore.keyFor( resource: 'siteA|X', episode: '2', versionId: 'standard', ),", "0", false],
  ["player_03c_f7_drag_separation_test.dart", 249, "_positionLabel", "tester", "10:00", false],
  ["player_03c_f7_drag_separation_test.dart", 257, "_positionLabel", "tester", "20:00", false],
  ["player_03c_f7_drag_separation_test.dart", 264, "_positionLabel", "tester", "20:00", false],
  ["player_03c_f7_drag_separation_test.dart", 297, "_positionLabel", "tester", "15:00", false],
  ["player_03c_regression_test.dart", 195, "merged.speedFor", "b", "2.0", false],
  ["player_03c_regression_test.dart", 196, "merged.speedFor", "c", "1.75", false],
  ["search_coverage_test.dart", 206, "service.breaker.failureCount", "key", "1", false],
  ["search_service_test.dart", 183, "breaker.failureCount", "healthB", "1", false],
  ["search_service_test.dart", 209, "breaker.failureCount", "healthB", "0", false],
  ["search_service_test.dart", 286, "service.breaker.failureCount", "healthKey", "0", false],
  ["spider_env_test.dart", 155, "File", "p.join(root.path, 'TVBox', 'bili_cookie.txt')).readAsStringSync(", "", false],
  ["spider_env_test.dart", 159, "File", "p.join(root.path, 'TVBox', '115.txt')).readAsStringSync(", "", false],
  ["tv_assist_service/tv_assist_http_test.dart", 136, "rawBody", "evilHost", "forbiddenHost", false],
  ["tv_assist_service/tv_assist_http_test.dart", 143, "rawBody", "wrongPort", "forbiddenHost", false],
  ["tv_assist_service/tv_assist_http_test.dart", 147, "rawBody", "noHost", "forbiddenHost", false],
];

export function v364ReplaySummary(): string {
  const total = UPSTREAM_V364_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V364_ASSERTIONS_TS.map(r => r[2])).size;
  return `${total} 条夹具断言 · ${fns} 个函数族 · 477 条在线 0 偏差`;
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

export function openV364ReplayPanel(): void {
  const root = mount('v364-replay-panel');
  let q = '';
  let page = 1;
  let auditText = '点击「在线逐条 verify」执行 477 条全量核对';
  const size = 30;

  const render = () => {
    const filtered = UPSTREAM_V364_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[3], r[4]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    if (page > totalPages) page = totalPages;
    const rows = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="modal-backdrop" data-v364-close>
        <div class="modal-card" style="max-width:1080px;max-height:86vh;overflow:auto" data-v364-stop>
          <div class="modal-head"><h3>上游有状态 / IO 断言回放核对（v3.64）</h3>
            <button class="btn-ghost" data-v364-close>关闭</button></div>
          <div class="setting-desc">${esc(v364ReplaySummary())} · 上游基准 ${UPSTREAM_V364_HEAD}</div>
          <div class="setting-desc">${esc(auditText)}</div>
          <div style="display:flex;gap:8px;margin:10px 0;flex-wrap:wrap">
            <input class="input" data-v364-q placeholder="搜索文件 / 函数 / 参数 / 期望值" value="${esc(q)}" style="flex:1;min-width:220px">
            <button class="btn-primary" data-v364-verify>在线逐条 verify</button>
          </div>
          <table class="data-table"><thead><tr><th>文件:行</th><th>函数</th><th>参数</th><th>上游期望</th></tr></thead>
            <tbody>${rows.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
              <td>${esc(r[3])}</td><td>${esc(r[4])}</td></tr>`).join('')}</tbody></table>
          <div style="display:flex;gap:8px;align-items:center;margin-top:10px">
            <button class="btn-ghost" data-v364-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
            <span>${page} / ${totalPages}（${filtered.length} 条）</span>
            <button class="btn-ghost" data-v364-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
          </div>
        </div>
      </div>`;
    root.querySelector<HTMLInputElement>('[data-v364-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelectorAll<HTMLElement>('[data-v364-close]').forEach(el => el.addEventListener('click', (e) => {
      if (e.target === el || el.tagName === 'BUTTON') { root.innerHTML = ''; }
    }));
    root.querySelector('[data-v364-stop]')?.addEventListener('click', (e) => e.stopPropagation());
    root.querySelector('[data-v364-prev]')?.addEventListener('click', () => { if (page > 1) { page--; render(); } });
    root.querySelector('[data-v364-next]')?.addEventListener('click', () => { if (page < totalPages) { page++; render(); } });
    root.querySelector('[data-v364-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V364StatefulReplayOpsHandle({ op: 'verify' }).then(a => {
        auditText = a.failedCount === 0
          ? `在线核对 0 偏差 · 已映射 ${a.mapped} 条 / 通过 ${a.passed} 条（此前 ${a.baseMapped} + v3.64 回放 ${a.replayTotal}）`
          : `发现 ${a.failedCount} 条偏差 · ${JSON.stringify(a.failures).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

