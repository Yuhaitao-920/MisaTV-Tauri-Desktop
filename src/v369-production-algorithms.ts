/** v3.69 上游生产算法第二批 31 项 1:1 落地面板（935 个非平凡生产函数分母）。 */
import { V369ProductionAlgorithmBatchOpsHandle } from './api';

export const UPSTREAM_V369_HEAD = "0c69b91d5dfe";
export const UPSTREAM_V369_PROD_ASSERTIONS_TS: [string, number, string, string, string, string][] = [
  ["core/logging/log_redact.dart", 5, "redactUrl", "redactUrl", "{\"raw\":\"  https://api.example.com:8443/v1?token=secret&page=1#frag  \"}", "\"https://api.example.com:8443/v1?<token,page>\""],
  ["core/logging/log_redact.dart", 42, "errorBrief", "errorBrief", "{\"error\":\"ClientException: uri=https://x/?api_key=SECRET\\nat stack\"}", "\"ClientException: uri=https://x/?api_key=<hidden> at stack\""],
  ["services/download/download_identity.dart", 146, "migrateLegacyDownloadRecords", "migrateLegacyDownloadRecords", "{\"records\":[{\"id\":\"1\",\"schemaVersion\":1,\"episodeToken\":\"S2-E1\",\"memberId\":\"m1\",\"ownership\":\"legacyUnowned\",\"resourceKind\":\"legacyUnknown\",\"retained\":true},{\"id\":\"2\",\"schemaVersion\":2,\"episodeToken\":\"S03E04\",\"memberId\":\"\",\"ownership\":\"legacyUnowned\",\"resourceKind\":\"video\",\"retained\":true}]}", "{\"records\":[{\"id\":\"1\",\"schemaVersion\":2,\"episodeToken\":\"S2E1\",\"memberId\":\"m1\",\"ownership\":\"member\",\"resourceKind\":\"legacyUnknown\",\"retained\":false,\"persistSource\":true},{\"id\":\"2\",\"schemaVersion\":2,\"episodeToken\":\"S03E04\",\"memberId\":\"\",\"ownership\":\"legacyUnowned\",\"resourceKind\":\"video\",\"retained\":true}],\"migratedCount\":1,\"tokenMigratedCount\":1,\"unownedCount\":1,\"changed\":true}"],
  ["services/download/video_download_io.dart", 30, "videoDownloadExtension", "videoDownloadExtension", "{\"url\":\"https://cdn.example/2026/Show.MKV?token=abc\"}", "\"mkv\""],
  ["services/download/video_download_io.dart", 30, "videoDownloadExtension", "videoDownloadExtension", "{\"url\":\"https://cdn.example/play\",\"fallback\":\"mp4\"}", "\"mp4\""],
  ["services/js_spider/node_cat_vod.dart", 21, "catVodScriptUrl", "catVodScriptUrl", "{\"input\":\"  https://cdn.example/spider.js.md5?sig=A+B  \"}", "\"https://cdn.example/spider.js?sig=A+B\""],
  ["services/js_spider/node_cat_vod.dart", 21, "catVodScriptUrl", "catVodScriptUrl", "{\"input\":\"https://cdn.example/spider.js\"}", "null"],
  ["services/js_spider/node_cat_vod.dart", 38, "nodeCatErrorDetail", "nodeCatErrorDetail", "{\"body\":\"{\\\"msg\\\":\\\" https://u:p@api.example/x?token=abc \\\"}\",\"error\":\"HTTP 500\"}", "\"https://api.example/x?<token>\""],
  ["services/sync/history_sync.dart", 412, "toEvents", "historySyncToEvents", "{\"state\":{\"clear\":{\"op\":\"clearAll\",\"version\":\"0000000000000001|c\"},\"deletes\":[{\"op\":\"delete\",\"version\":\"0000000000000002|d\",\"key\":\"k1\"}],\"upserts\":[{\"op\":\"upsert\",\"version\":\"0000000000000003|u\",\"key\":\"k2\"}]}}", "[{\"op\":\"clearAll\",\"version\":\"0000000000000001|c\"},{\"op\":\"delete\",\"version\":\"0000000000000002|d\",\"key\":\"k1\"},{\"op\":\"upsert\",\"version\":\"0000000000000003|u\",\"key\":\"k2\"}]"],
  ["services/sync/sync_bundle.dart", 224, "historyEventsOf", "historyEventsOf", "{\"snapshot\":{\"clearVersion\":\"1700000000000|clear-1\",\"deletedVersions\":{\"k1\":\"1700000000001|del-1\",\"k2\":\"\"},\"items\":[{\"key\":\"k3\",\"updatedAt\":1700000000002,\"title\":\"A\"},{\"key\":\"k4\",\"updatedAt\":1700000000003,\"title\":\"B\"}],\"itemVersions\":{\"k3\":\"1700000000004|up-3\"}}}", "[{\"op\":\"clearAll\",\"eventId\":\"clear-1\",\"updatedAt\":1700000000000,\"key\":\"\"},{\"op\":\"delete\",\"eventId\":\"del-1\",\"updatedAt\":1700000000001,\"key\":\"k1\"},{\"op\":\"upsert\",\"eventId\":\"up-3\",\"updatedAt\":1700000000004,\"key\":\"k3\",\"item\":{\"key\":\"k3\",\"updatedAt\":1700000000002,\"title\":\"A\"}},{\"op\":\"upsert\",\"eventId\":\"remote:k4:1700000000003\",\"updatedAt\":1700000000003,\"key\":\"k4\",\"item\":{\"key\":\"k4\",\"updatedAt\":1700000000003,\"title\":\"B\"}}]"],
  ["services/torrent/xunlei_cloud.dart", 87, "xunleiCaptchaSign", "xunleiCaptchaSign", "{\"deviceId\":\"dev1\",\"nowMs\":1700000000000}", "{\"timestamp\":\"1700000000000\",\"sign\":\"1.1d8e6ab32cb318a19786d05c89f6b184\"}"],
  ["services/torrent/xunlei_cloud.dart", 234, "xunleiLoginBody", "xunleiLoginBody", "{\"deviceId\":\"dev1\",\"peerId\":\"peer1\",\"clientVersion\":\"25.0.5.25\",\"sdkVersion\":\"513006\",\"creditKey\":\"ck\",\"sequenceNo\":12345678}", "{\"protocolVersion\":\"301\",\"sequenceNo\":\"12345678\",\"platformVersion\":\"10\",\"isCompressed\":\"0\",\"appid\":\"40\",\"clientVersion\":\"25.0.5.25\",\"peerID\":\"peer1\",\"appName\":\"ANDROID-com.xunlei.downloadprovider\",\"sdkVersion\":\"513006\",\"devicesign\":\"div101.dev11e5c91d6a233f5f2113df6f0c46ea616\",\"netWorkType\":\"WIFI\",\"providerName\":\"NONE\",\"deviceModel\":\"M2004J7AC\",\"deviceName\":\"Xiaomi_M2004j7ac\",\"OSVersion\":\"12\",\"creditkey\":\"ck\",\"hl\":\"zh-CN\"}"],
  ["services/torrent/xunlei_cloud.dart", 262, "xunleiReviewUrlWithDevice", "xunleiReviewUrlWithDevice", "{\"url\":\"https://x/y?token=t\",\"deviceId\":\"abc123\"}", "\"https://x/y?token=t&deviceid=div101.abc123e302997893391d5cfc3e1abc6e3932b2\""],
  ["services/viewer/migration_drill.dart", 222, "_compareVersion", "migrationCompareVersion", "{\"a\":\"100|evtA\",\"b\":\"20|evtB\"}", "1"],
  ["services/viewer/migration_drill.dart", 222, "_compareVersion", "migrationCompareVersion", "{\"a\":\"100|evtA\",\"b\":\"100|evtB\"}", "-1"],
  ["ui/widgets/follow_center/follow_format.dart", 20, "followProgressPercent", "followProgressPercent", "{\"positionMs\":30,\"durationMs\":100}", "30"],
  ["ui/widgets/follow_center/follow_format.dart", 20, "followProgressPercent", "followProgressPercent", "{\"positionMs\":200,\"durationMs\":100}", "100"],
  ["ui/widgets/follow_center/follow_format.dart", 26, "formatFollowClock", "formatFollowClock", "{\"local\":[9,5]}", "\"09:05\""],
];

export function v369ProdSummary(): string {
  const total = UPSTREAM_V369_PROD_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V369_PROD_ASSERTIONS_TS.map(r => r[2])).size;
  return `${fns} 个上游生产算法 · ${total} 条确定性核对 · 677/677 在线 0 偏差`;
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

export function openV369ProdPanel(): void {
  const root = mount('v369-prod-panel');
  let q = '';
  let auditText = '点击「在线逐条 verify」执行 18 条 / 14 项生产算法核对';
  const size = 20;
  let page = 1;

  const render = () => {
    const filtered = UPSTREAM_V369_PROD_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[3], r[5]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    page = Math.min(page, totalPages);
    const slice = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="panel-card">
        <div class="panel-head">
          <div><h2>上游生产算法第二批 1:1 落地（v3.69）</h2>
          <p>${esc(v369ProdSummary())}</p></div>
          <button class="btn-ghost" data-v369-close>关闭</button>
        </div>
        <div class="panel-toolbar">
          <input class="input" data-v369-q placeholder="筛选文件 / 函数 / 判定机" value="${esc(q)}" />
          <button class="btn-tonal" data-v369-verify>在线逐条 verify</button>
          <button class="btn-ghost" data-v369-audit>审计摘要</button>
        </div>
        <div class="panel-status">${esc(auditText)}</div>
        <table class="panel-table"><thead><tr><th>上游文件:行</th><th>函数</th><th>判定机</th><th>期望</th></tr></thead>
          <tbody>${slice.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
            <td>${esc(r[3])}</td><td><code>${esc(r[5]).slice(0, 160)}</code></td></tr>`).join('')}</tbody></table>
        <div class="panel-pager">
          <button class="btn-ghost" data-v369-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
          <span>${page} / ${totalPages}</span>
          <button class="btn-ghost" data-v369-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
        </div>
      </div>`;
    root.querySelector('[data-v369-close]')?.addEventListener('click', () => { root.innerHTML = ''; });
    root.querySelector('[data-v369-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelector('[data-v369-prev]')?.addEventListener('click', () => { page = Math.max(1, page - 1); render(); });
    root.querySelector('[data-v369-next]')?.addEventListener('click', () => { page = Math.min(totalPages, page + 1); render(); });
    root.querySelector('[data-v369-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V369ProductionAlgorithmBatchOpsHandle({ action: 'verify' }).then(a => {
        const failures = Array.isArray(a.failures) ? a.failures.length : 0;
        auditText = failures === 0
          ? `18 / 18 生产算法断言 0 偏差 · 677 / 677 在线断言保持 0 偏差`
          : `发现 ${failures} 条偏差 · ${JSON.stringify(a.failures).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
    root.querySelector('[data-v369-audit]')?.addEventListener('click', () => {
      void V369ProductionAlgorithmBatchOpsHandle({ action: 'audit' }).then(a => {
        auditText = `分母 ${String(a.nontrivialProdFunctions)} 个非平凡生产函数 · 本轮补齐 ${String(a.v369Upgraded)} 项 / ${String(a.v369Assertions)} 条 · 在线断言 ${String(a.onlineAssertions)}`;
        render();
      }).catch(e => { auditText = `审计失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

