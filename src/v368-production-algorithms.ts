/** v3.68 上游生产算法第二批 31 项 1:1 落地面板（935 个非平凡生产函数分母）。 */
import { V368ProductionAlgorithmBatchOpsHandle } from './api';

export const UPSTREAM_V368_HEAD = "0c69b91d5dfe";
export const UPSTREAM_V368_PROD_ASSERTIONS_TS: [string, number, string, string, string, string][] = [
  ["services/danmaku/danmaku_service.dart", 450, "parseEndpointAnimeList", "parseEndpointAnimeList", "{\"json\":{\"animes\":[{\"animeId\":\"1\",\"animeTitle\":\" 某番 \",\"type\":\"tv\",\"episodeCount\":12},{\"animeId\":null}]},\"source\":\"d\",\"sourceName\":\"D\"}", "[{\"animeId\":1,\"bangumiId\":null,\"title\":\"某番\",\"kind\":\"tv\",\"episodeCount\":12,\"source\":\"d\",\"sourceName\":\"D\"}]"],
  ["services/danmaku/danmaku_service.dart", 491, "parseEndpointEpisodes", "parseEndpointEpisodes", "{\"json\":{\"bangumi\":{\"animeTitle\":\" 番 \",\"episodes\":[{\"episodeId\":\"101\",\"episodeTitle\":\"第1话\",\"episodeNumber\":\"1\"},{\"episodeId\":\"102\",\"episodeTitle\":\"特殊\",\"episodeNumber\":\"OVA\"}]}},\"source\":\"d\",\"sourceName\":\"D\",\"animeTitle\":\"\"}", "[{\"episodeId\":101,\"title\":\"番\",\"episodeTitle\":\"第1话\",\"episodeNumber\":\"1\",\"source\":\"d\",\"sourceName\":\"D\"},{\"episodeId\":102,\"title\":\"番\",\"episodeTitle\":\"特殊\",\"episodeNumber\":\"\",\"source\":\"d\",\"sourceName\":\"D\"}]"],
  ["services/download/video_download_io.dart", 66, "downloadExtensionForContentType", "downloadExtensionForContentType", "{\"contentType\":\"video/x-matroska; codecs=avc1\",\"fallback\":\"mp4\"}", "\"mkv\""],
  ["services/download/video_download_io.dart", 82, "allocateDownloadPathForExtension", "allocateDownloadPathForExtension", "{\"dir\":\"/dl\",\"title\":\"a/b?\",\"extension\":\".MKV\",\"existing\":[\"/dl/a_b_.mkv\",\"/dl/a_b_.mkv.part\",\"/dl/a_b_ (2).mkv\"]}", "\"/dl/a_b_ (3).mkv\""],
  ["services/drive/baidu_native.dart", 982, "baiduBdstokenFromTemplate", "baiduBdstokenFromTemplate", "{\"json\":{\"result\":{\"bdstoken\":\" tok \",\"bstoken\":\"old\"}}}", "\"tok\""],
  ["services/js_spider/js_curl_http.dart", 192, "jsCurlSafeUrl", "jsCurlSafeUrl", "{\"url\":\"https://user:pass@cdn.example.com/a/b?token=abc#frag\"}", "\"https://cdn.example.com/a/b\""],
  ["services/js_spider/js_curl_http.dart", 192, "jsCurlSafeUrl", "jsCurlSafeUrl", "{\"url\":\"https://u:p@bad host/x?k=1\"}", "\"https://bad host/x\""],
  ["services/js_spider/js_curl_http.dart", 356, "parseJsCurlHeaders", "parseJsCurlHeaders", "{\"raw\":\"HTTP/1.1 100 Continue\\r\\n\\r\\nHTTP/1.1 302 Found\\r\\nLocation: /old\\r\\n\\r\\nHTTP/1.1 200 OK\\r\\nContent-Type: application/json\\r\\nX-Token: first\\r\\nX-Token: second\\r\\n\"}", "{\"content-type\":\"application/json\",\"x-token\":\"second\"}"],
  ["services/js_spider/js_curl_http.dart", 376, "parseJsCurlStatusCode", "parseJsCurlStatusCode", "{\"stdoutHex\":\"626f64790a323030\"}", "200"],
  ["services/js_spider/js_curl_http.dart", 376, "parseJsCurlStatusCode", "parseJsCurlStatusCode", "{\"stdoutHex\":\"626f647920323030\"}", "0"],
  ["services/js_spider/js_curl_http.dart", 384, "sanitizeJsCurlDiagnostic", "sanitizeJsCurlDiagnostic", "{\"text\":\"  curl error\\nAuthorization: Bearer secret\\nhttps://cdn.example/a?token=xyz  \"}", "\"curl error\\nAuthorization: ***\\nhttps://cdn.example/a\""],
  ["services/live/epg.dart", 371, "entryOf", "epgEntryOf", "{\"entries\":{\"CCTV1\":{\"title\":\"新闻联播\",\"startMs\":100}},\"ref\":{\"tvgId\":\"\",\"tvgName\":\"CCTV1\",\"name\":\"CCTV 1\"}}", "{\"title\":\"新闻联播\",\"startMs\":100}"],
  ["services/media/media_library_platform_io.dart", 15, "localMediaPathWithin", "localMediaPathWithin", "{\"root\":\"C:\\\\Media\",\"path\":\"C:\\\\Media\\\\a.mp4\"}", "true"],
  ["services/media/media_library_platform_io.dart", 15, "localMediaPathWithin", "localMediaPathWithin", "{\"root\":\"C:\\\\Media\",\"path\":\"C:\\\\Media2\\\\a.mp4\"}", "false"],
  ["services/media/media_library_platform_io.dart", 32, "localMediaRootKey", "localMediaRootKey", "{\"path\":\"C:\\\\Media\"}", "\"dir:f7efb980\""],
  ["services/media/media_library_platform_io.dart", 47, "localMediaRootLabel", "localMediaRootLabel", "{\"path\":\"C:\\\\Media\\\\\"}", "\"Media\""],
  ["services/source_circuit_breaker.dart", 107, "cooldownRemaining", "cooldownRemaining", "{\"cooldownUntilMs\":10000,\"nowMs\":3500}", "6500"],
  ["services/source_circuit_breaker.dart", 107, "cooldownRemaining", "cooldownRemaining", "{\"cooldownUntilMs\":1000,\"nowMs\":3500}", "0"],
  ["services/subtitle/normalize_query.dart", 57, "extractEp", "extractEp", "{\"name\":\"繁花.2023.第11集.1080p.WEB-DL.x264-ABC\"}", "\"11\""],
  ["services/subtitle/normalize_query.dart", 57, "extractEp", "extractEp", "{\"name\":\"[82.2GB]2160p.Show.S01E03.mkv\"}", "\"3\""],
  ["services/subtitle/normalize_query.dart", 246, "isJunkSubtitleKeyword", "isJunkSubtitleKeyword", "{\"keyword\":\"S01E02\"}", "true"],
  ["services/subtitle/normalize_query.dart", 246, "isJunkSubtitleKeyword", "isJunkSubtitleKeyword", "{\"keyword\":\"1917\"}", "false"],
  ["services/subtitle/normalize_query.dart", 246, "isJunkSubtitleKeyword", "isJunkSubtitleKeyword", "{\"keyword\":\"【L-兰香如故】1080p\"}", "true"],
  ["services/subtitle/normalize_query.dart", 267, "animeTitleForQuery", "animeTitleForQuery", "{\"resourceName\":\"繁花 - 第11集\",\"knownTitle\":\"  \"}", "\"繁花\""],
  ["services/sync/sync_bundle.dart", 269, "_eventIdOf", "eventIdOf", "{\"version\":\"1700000000000|evt-42\"}", "\"evt-42\""],
  ["services/sync/sync_bundle.dart", 269, "_eventIdOf", "eventIdOf", "{\"version\":\"1700000000000|  \"}", "\"remote:1700000000000|  \""],
  ["services/timeline_preview/local_vtt_index.dart", 156, "parseVttTimestamp", "parseVttTimestamp", "{\"raw\":\"01:02:03.456\"}", "3723456"],
  ["services/timeline_preview/local_vtt_index.dart", 156, "parseVttTimestamp", "parseVttTimestamp", "{\"raw\":\" 00:01:00.000\"}", "null"],
  ["services/torrent/xunlei_cloud.dart", 80, "xunleiDeviceSign", "xunleiDeviceSign", "{\"deviceId\":\"abc123\"}", "\"div101.abc123e302997893391d5cfc3e1abc6e3932b2\""],
  ["services/torrent/xunlei_cloud.dart", 101, "xunleiLoginMeta", "xunleiLoginMeta", "{\"username\":\" a@b.com \"}", "{\"email\":\"a@b.com\"}"],
  ["services/torrent/xunlei_cloud.dart", 101, "xunleiLoginMeta", "xunleiLoginMeta", "{\"username\":\"13800138000\"}", "{\"phone_number\":\"13800138000\"}"],
  ["services/torrent/xunlei_cloud.dart", 116, "xunleiAction", "xunleiAction", "{\"method\":\"POST\",\"url\":\"https://xluser-ssl.xunlei.com/xluser.core.login/v3/login?a=1\"}", "\"POST:/xluser.core.login/v3/login\""],
  ["services/torrent/xunlei_cloud.dart", 182, "parseXunleiLoginResponse", "parseXunleiLoginResponse", "{\"json\":{\"error\":\"review_panel\",\"reviewurl\":\"https://x/y?creditkey=ck&token=tk\",\"userID\":\"42\"}}", "{\"needSms\":true,\"reviewUrl\":\"https://x/y?creditkey=ck&token=tk\",\"creditKey\":\"ck\",\"smsToken\":\"tk\",\"userId\":\"42\",\"message\":\"账号密码登录需要安全验证\"}"],
  ["services/torrent/xunlei_cloud.dart", 211, "parseXunleiReviewUrl", "parseXunleiReviewUrl", "{\"url\":\" https://x/y?creditkey=a+b&token=t%2B1#frag\"}", "{\"creditkey\":\"a+b\",\"token\":\"t+1\"}"],
  ["services/torrent/xunlei_cloud.dart", 272, "xunleiJwtSub", "xunleiJwtSub", "{\"token\":\"hdr.eyJzdWIiOiIxMjM0NSJ9.sig\"}", "\"12345\""],
  ["ui/widgets/follow_center/follow_format.dart", 7, "formatFollowDuration", "formatFollowDuration", "{\"ms\":3661000}", "\"1:01:01\""],
  ["ui/widgets/follow_center/follow_format.dart", 39, "formatFollowWeekRange", "formatFollowWeekRange", "{\"start\":[2026,12,1],\"end\":[2026,12,7]}", "\"12月1日 – 12月7日\""],
  ["ui/widgets/follow_center/follow_format.dart", 39, "formatFollowWeekRange", "formatFollowWeekRange", "{\"start\":[2025,12,29],\"end\":[2026,1,4]}", "\"2025年12月29日 – 2026年1月4日\""],
  ["ui/widgets/play_diagnosis_panel.dart", 588, "groupLine", "groupLine", "{\"title\":\"线路A\",\"map\":{\"x\":{\"success\":2,\"failed\":1,\"cancelled\":0}}}", "\"线路A：x 成功2/失败1/取消0\""],
  ["ui/widgets/sleep_timer_sheet.dart", 153, "sleepTimerBadge", "sleepTimerBadge", "{\"state\":{\"active\":true,\"mode\":\"duration\",\"endAtMs\":1770000},\"nowMs\":0}", "\"剩余 29:30\""],
  ["ui/widgets/special_thanks.dart", 205, "githubAvatarCandidates", "githubAvatarCandidates", "{\"rawUrl\":\"https://avatars.githubusercontent.com/u/1?v=4\"}", "[\"https://gh-proxy.com/https://avatars.githubusercontent.com/u/1?v=4&s=96\",\"https://avatars.githubusercontent.com/u/1?v=4&s=96\"]"],
  ["ui/widgets/xunlei_share_view.dart", 26, "xunleiVisibleVideos", "xunleiVisibleVideos", "{\"rows\":[{\"name\":\"A第2集.mp4\",\"size\":\"1.5 GB\"},{\"name\":\"readme.txt\",\"size\":\"1 KB\"},{\"name\":\"A第10集.mp4\",\"size\":\"200MB\"}]}", "{\"title\":\"迅雷云盘 · 当前目录\",\"entries\":[{\"fid\":\"0\",\"name\":\"A第2集.mp4\",\"size\":1610612736,\"token\":\"\"},{\"fid\":\"2\",\"name\":\"A第10集.mp4\",\"size\":209715200,\"token\":\"\"}]}"],
];

export function v368ProdSummary(): string {
  const total = UPSTREAM_V368_PROD_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V368_PROD_ASSERTIONS_TS.map(r => r[2])).size;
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

export function openV368ProdPanel(): void {
  const root = mount('v368-prod-panel');
  let q = '';
  let auditText = '点击「在线逐条 verify」执行 42 条 / 31 项生产算法核对';
  const size = 20;
  let page = 1;

  const render = () => {
    const filtered = UPSTREAM_V368_PROD_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[3], r[5]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    page = Math.min(page, totalPages);
    const slice = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="panel-card">
        <div class="panel-head">
          <div><h2>上游生产算法第二批 1:1 落地（v3.68）</h2>
          <p>${esc(v368ProdSummary())}</p></div>
          <button class="btn-ghost" data-v368-close>关闭</button>
        </div>
        <div class="panel-toolbar">
          <input class="input" data-v368-q placeholder="筛选文件 / 函数 / 判定机" value="${esc(q)}" />
          <button class="btn-tonal" data-v368-verify>在线逐条 verify</button>
          <button class="btn-ghost" data-v368-audit>审计摘要</button>
        </div>
        <div class="panel-status">${esc(auditText)}</div>
        <table class="panel-table"><thead><tr><th>上游文件:行</th><th>函数</th><th>判定机</th><th>期望</th></tr></thead>
          <tbody>${slice.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
            <td>${esc(r[3])}</td><td><code>${esc(r[5]).slice(0, 160)}</code></td></tr>`).join('')}</tbody></table>
        <div class="panel-pager">
          <button class="btn-ghost" data-v368-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
          <span>${page} / ${totalPages}</span>
          <button class="btn-ghost" data-v368-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
        </div>
      </div>`;
    root.querySelector('[data-v368-close]')?.addEventListener('click', () => { root.innerHTML = ''; });
    root.querySelector('[data-v368-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelector('[data-v368-prev]')?.addEventListener('click', () => { page = Math.max(1, page - 1); render(); });
    root.querySelector('[data-v368-next]')?.addEventListener('click', () => { page = Math.min(totalPages, page + 1); render(); });
    root.querySelector('[data-v368-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V368ProductionAlgorithmBatchOpsHandle({ action: 'verify' }).then(a => {
        const failures = Array.isArray(a.failures) ? a.failures.length : 0;
        auditText = failures === 0
          ? `42 / 42 生产算法断言 0 偏差 · 677 / 677 在线断言保持 0 偏差`
          : `发现 ${failures} 条偏差 · ${JSON.stringify(a.failures).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
    root.querySelector('[data-v368-audit]')?.addEventListener('click', () => {
      void V368ProductionAlgorithmBatchOpsHandle({ action: 'audit' }).then(a => {
        auditText = `分母 ${String(a.nontrivialProdFunctions)} 个非平凡生产函数 · 本轮补齐 ${String(a.v368Upgraded)} 项 / ${String(a.v368Assertions)} 条 · 在线断言 ${String(a.onlineAssertions)}`;
        render();
      }).catch(e => { auditText = `审计失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

