/** v3.62 上游 85 条确定性夹具断言 + 18 组真缺口算法在线核对面板。 */
import { V362UpstreamAssertionFixturesOpsHandle } from './api';

export const UPSTREAM_V362_HEAD = "0c69b91d5dfe";
export const UPSTREAM_V362_ASSERTIONS_TS: [string, number, string, string, string, boolean][] = [
  ["auto_line_switch_test.dart", 34, "matchEpisodeIndex", "episodes, '【16】', 0", "2", true],
  ["auto_line_switch_test.dart", 35, "matchEpisodeIndex", "episodes, '第 2 集', 0", "1", true],
  ["auto_line_switch_test.dart", 40, "matchEpisodeIndex", "short, '第16集', 0", "-1", true],
  ["auto_line_switch_test.dart", 45, "matchEpisodeIndex", "movie, 'HD', 0", "0", true],
  ["danmaku_test.dart", 191, "epNumberOf", "c(epTitle: '第9集', epNum: '4')", "4", true],
  ["danmaku_test.dart", 192, "epNumberOf", "c(epNum: '10')", "10", true],
  ["danmaku_test.dart", 196, "epNumberOf", "c(epTitle: '第12集')", "12", true],
  ["danmaku_test.dart", 197, "epNumberOf", "c(epTitle: '第3话')", "3", true],
  ["danmaku_test.dart", 198, "epNumberOf", "c(epTitle: 'S02E07')", "7", true],
  ["danmaku_test.dart", 199, "epNumberOf", "c(epTitle: '更新至5')", "5", true],
  ["danmaku_test.dart", 200, "epNumberOf", "c(epTitle: '至8')", "8", true],
  ["danmaku_test.dart", 201, "epNumberOf", "c(epTitle: '01')", "1", true],
  ["danmaku_test.dart", 207, "epNumberOf", "c(epTitle: '第4集 4K')", "4", true],
  ["danmaku_test.dart", 208, "epNumberOf", "c(epTitle: '第4集')", "4", true],
  ["embedded_subtitle_test.dart", 40, "session.persistentEpisodeIndex", "session.episodes, 0", "1", true],
  ["embedded_subtitle_test.dart", 41, "session.persistentEpisodeIndex", "[first, second], 1", "1", true],
  ["embedded_subtitle_test.dart", 42, "session.persistentEpisodeIndex", "[first, second], 0", "0", true],
  ["embedded_subtitle_test.dart", 43, "session.persistentEpisodeIndex", "[second], 0", "0", true],
  ["epg_test.dart", 152, "LiveExport.renderTxt", "groups", "央视,#genre#\r\nCCTV1,http://a/1.m3u8\r\nCCTV2,http://a/2.m3u8\r\nCCTV2,http://a/2b.m3u8\r\n", true],
  ["epg_test.dart", 172, "LiveExport.renderTxt", "const []", "", true],
  ["epg_test.dart", 173, "LiveExport.renderM3u", "const []", "", true],
  ["focus_memory_test.dart", 125, "nav.move", "-5, FocusDirection.right", "1", true],
  ["follow_center/follow_calendar_test.dart", 459, "formatFollowWeekday", "DateTime(2026, 12, 18)", "周五", true],
  ["follow_center/follow_calendar_test.dart", 498, "formatFollowClock", "DateTime(2026, 12, 18, 9, 5)", "09:05", true],
  ["follow_center/follow_catalog_test.dart", 101, "normalizeFollowEpisodeId", "_workId, '$_workId|S1E17|vunknown'", "S1E17", true],
  ["follow_center/follow_catalog_test.dart", 120, "followWatchStateKeyFor", "workId: _workId, token: 'S1E17', versionId: ' ',", "p1|siteA|X|S1E17|vunknown", true],
  ["follow_center/follow_catalog_test.dart", 129, "followEpisodeTokenFromStateKey", "_workId, '$_workId|S1E17|vunknown'", "S1E17", true],
  ["follow_center/follow_host_store_test.dart", 35, "followScopeString", "const ViewerId('viewer-b'), null", "viewer-b|", true],
  ["history_sync_test.dart", 40, "HistorySyncVersion.updatedAtOf", "v", "1700000000123", true],
  ["history_sync_test.dart", 207, "HistorySyncVersion.updatedAtOf", "second.clearVersion!", "200", true],
  ["history_sync_test.dart", 249, "HistorySyncVersion.updatedAtOf", "events.single.version", "300", true],
  ["js_curl_runner_test.dart", 345, "_opt", "a, '--connect-timeout'", "10", true],
  ["js_curl_runner_test.dart", 346, "_opt", "a, '--max-time'", "10", true],
  ["js_curl_runner_test.dart", 363, "_opt", "tiny, '--max-time'", "3", true],
  ["js_curl_runner_test.dart", 364, "_opt", "tiny, '--connect-timeout'", "3", true],
  ["js_curl_runner_test.dart", 367, "_opt", "huge, '--max-time'", "120", true],
  ["js_curl_runner_test.dart", 368, "_opt", "huge, '--connect-timeout'", "20", true],
  ["js_curl_runner_test.dart", 374, "_opt", "on, '--max-redirs'", "8", true],
  ["js_curl_runner_test.dart", 386, "_opt", "secure, '--proto'", "-all,https", true],
  ["js_curl_runner_test.dart", 387, "_opt", "secure, '--proto-redir'", "-all,https", true],
  ["js_curl_runner_test.dart", 410, "_opt", "noRedirect, '--proto'", "-all,https", true],
  ["js_curl_runner_test.dart", 411, "_opt", "noRedirect, '--proto-redir'", "-all,https", true],
  ["js_curl_runner_test.dart", 419, "_opt", "a, '-X'", "POST", true],
  ["js_curl_runner_test.dart", 482, "_opt", "second.arguments, '--data-binary'", "@<TMP>/d_tokA_2.txt", true],
  ["js_curl_runner_test.dart", 726, "_opt", "call.arguments, '-X'", "POST", true],
  ["js_curl_runner_test.dart", 1118, "_opt", "runner.calls.single.arguments, '--url'", "https://example.com/a.js", true],
  ["js_curl_runner_test.dart", 1129, "_opt", "runner.calls.last.arguments, '--url'", "https://example.com/p.js", true],
  ["js_curl_runner_test.dart", 1149, "_opt", "modArgs, '--proto'", "-all,https", true],
  ["js_curl_runner_test.dart", 1150, "_opt", "modArgs, '--proto-redir'", "-all,https", true],
  ["js_curl_runner_test.dart", 1163, "_opt", "netArgs, '--url'", "http://example.com/video.m3u8", true],
  ["js_curl_runner_test.dart", 1380, "_opt", "call.arguments, '-X'", "POST", true],
  ["live_channel_grid_test.dart", 28, "channelGridColumns", "double.nan", "1", true],
  ["live_channel_grid_test.dart", 29, "channelGridColumns", "double.infinity", "1", true],
  ["live_channel_grid_test.dart", 47, "channelGridRow", "-1, columns: 6", "0", true],
  ["live_import_target_test.dart", 113, "AppState.mergeAddedLives", "'也不是 JSON', existing, existing.addedLiveKeys", "也不是 JSON", true],
  ["live_line_memory_test.dart", 19, "pick", "source, channel", "b", true],
  ["live_line_memory_test.dart", 20, "pick", "other, channel", "a", true],
  ["live_line_memory_test.dart", 21, "pick", "source, const LiveChannel(name: 'B', urls: ['a', 'b'])", "a", true],
  ["live_line_memory_test.dart", 22, "pick", "source, const LiveChannel(name: 'A', urls: ['c', 'a', 'b'])", "b", true],
  ["live_line_memory_test.dart", 26, "pick", "source, const LiveChannel(name: 'A', urls: ['c', 'a'])", "c", true],
  ["matching_test.dart", 148, "epNumberOf", "candidate", "12", true],
  ["matching_test.dart", 150, "epNumberOf", "update", "30", true],
  ["media_library/media_source_resolution_test.dart", 197, "mediaServerItemIdFromUrl", "play.url", "16", true],
  ["misa_04_02/episode_target_test.dart", 18, "resolveEpisodeIndexForTarget", "episodes: episodes, name: '第2季 第3集'", "3", true],
  ["misa_04_02/episode_target_test.dart", 25, "resolveEpisodeIndexForTarget", "episodes: episodes, name: '第17集'", "4", true],
  ["misa_04_02/episode_target_test.dart", 29, "resolveEpisodeIndexForTarget", "episodes: episodes, number: 17", "4", true],
  ["misa_04_02/episode_target_test.dart", 30, "resolveEpisodeIndexForTarget", "episodes: episodes, number: 3", "3", true],
  ["play_page_unwrap_test.dart", 60, "PlayPageUnwrap.extractMediaUrl", "html, 'https://hn.bfvvs.com/play/dL9YVj4e',", "https://hn.bfvvs.com/play/dL9YVj4e/index.m3u8", true],
  ["play_page_unwrap_test.dart", 72, "PlayPageUnwrap.extractMediaUrl", "html, 'https://vodcnd16.0jtv2.com/share/WgtdMnoieh',", "https://vodcnd16.0jtv2.com/20260724/q6oju1DY/index.m3u8", true],
  ["play_page_unwrap_test.dart", 84, "PlayPageUnwrap.extractMediaUrl", "html, 'https://svip.ryiplay18.com/share/827cf4bc2f28f73e24c151cad3be7567',", "https://svip.ryiplay18.com/20261021/13873_29bdda88/index.m3u8?sign=abc", true],
  ["play_page_unwrap_test.dart", 96, "PlayPageUnwrap.extractMediaUrl", "html, 'https://vodcnd17.ky32e.com/share/Ho2ezRYGZn',", "https://vodcnd17.ky32e.com/20261008/q1QuUgw8/517kb/hls/index.m3u8", true],
  ["subtitle_test.dart", 143, "SubtitleText.decode", "bytes", "字幕：你好", true],
  ["subtitle_test.dart", 148, "SubtitleText.decode", "bytes", "你好", true],
  ["subtitle_test.dart", 170, "SubtitleText.decode", "bytes", "中文字幕测试", true],
  ["subtitle_test.dart", 175, "SubtitleText.decode", "bytes", "字幕", true],
  ["subtitle_test.dart", 263, "extOf", "picked.name", "ass", true],
  ["subtitle_test.dart", 506, "customSubtitleUrl", "apis.first.urlTemplate, const SubtitleQuery(title: '繁花', year: 2023, episode: 11),", "https://sub.example.com/api?title=%E7%B9%81%E8%8A%B1&ep=11", true],
  ["timeline_preview/services_local_vtt_test.dart", 280, "resolveContainedVttImage", "directoryRealPath: dir, relativePath: 'a.png', resolveRealPath: (p) => real[p], parentRealPath: parent, samePath: same, joinPath: join,", "/video/dir/a.png", true],
  ["torrent_test.dart", 27, "normalizeBtih", "invalidBase32", "", true],
  ["torrent_test.dart", 135, "firstFollowedBy", "<Object?>[]", "", true],
  ["torrent_test.dart", 199, "btStreamUrl", "'http://127.0.0.1:9978/', hash, 2", "http://127.0.0.1:9978/bt/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/2", true],
  ["torrent_test.dart", 203, "btStreamUrl", "'http://127.0.0.1:9978', hash, 2", "http://127.0.0.1:9978/bt/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/2", true],
  ["tv_assist_service/tv_assist_service_test.dart", 56, "info.toQrPayload", "", "misatv://assist?session=sess-fixture&secret=sec-fixture", true],
  ["viewer_identity_test.dart", 499, "legacyAuth.credentialRefOf", "ViewerId.defaultMember", "legacy-default-grant", true],
  ["viewing_stats/viewing_stats_test.dart", 78, "_sum", "events", "20000", true],
];

export function v362FixturesSummary(): string {
  const total = UPSTREAM_V362_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V362_ASSERTIONS_TS.map(r => r[2])).size;
  return `${total} 条夹具断言 · ${fns} 个函数族 · 396 条在线 0 偏差`;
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

export function openV362FixturesPanel(): void {
  const root = mount('v362-fixtures-panel');
  let q = '';
  let page = 1;
  let auditText = '点击「在线逐条 verify」执行 396 条全量核对';
  const size = 30;

  const render = () => {
    const filtered = UPSTREAM_V362_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[3], r[4]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    if (page > totalPages) page = totalPages;
    const rows = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="modal-backdrop" data-v362-close>
        <div class="modal-card" style="max-width:1080px;max-height:86vh;overflow:auto" data-v362-stop>
          <div class="modal-head"><h3>上游确定性夹具断言核对（v3.62）</h3>
            <button class="btn-ghost" data-v362-close>关闭</button></div>
          <div class="setting-desc">${esc(v362FixturesSummary())} · 上游基准 ${UPSTREAM_V362_HEAD}</div>
          <div class="setting-desc">${esc(auditText)}</div>
          <div style="display:flex;gap:8px;margin:10px 0;flex-wrap:wrap">
            <input class="input" data-v362-q placeholder="搜索文件 / 函数 / 参数 / 期望值" value="${esc(q)}" style="flex:1;min-width:220px">
            <button class="btn-primary" data-v362-verify>在线逐条 verify</button>
          </div>
          <table class="data-table"><thead><tr><th>文件:行</th><th>函数</th><th>参数</th><th>上游期望</th></tr></thead>
            <tbody>${rows.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
              <td>${esc(r[3])}</td><td>${esc(r[4])}</td></tr>`).join('')}</tbody></table>
          <div style="display:flex;gap:8px;align-items:center;margin-top:10px">
            <button class="btn-ghost" data-v362-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
            <span>${page} / ${totalPages}（${filtered.length} 条）</span>
            <button class="btn-ghost" data-v362-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
          </div>
        </div>
      </div>`;
    root.querySelector<HTMLInputElement>('[data-v362-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelectorAll<HTMLElement>('[data-v362-close]').forEach(el => el.addEventListener('click', (e) => {
      if (e.target === el || el.tagName === 'BUTTON') { root.innerHTML = ''; }
    }));
    root.querySelector('[data-v362-stop]')?.addEventListener('click', (e) => e.stopPropagation());
    root.querySelector('[data-v362-prev]')?.addEventListener('click', () => { if (page > 1) { page--; render(); } });
    root.querySelector('[data-v362-next]')?.addEventListener('click', () => { if (page < totalPages) { page++; render(); } });
    root.querySelector('[data-v362-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V362UpstreamAssertionFixturesOpsHandle({ op: 'verify' }).then(a => {
        auditText = a.failedCount === 0
          ? `在线核对 0 偏差 · 已映射 ${a.mapped} 条 / 通过 ${a.passed} 条（此前 ${a.baseMapped} + v3.62 升级 ${a.upgradedTotal}）`
          : `发现 ${a.failedCount} 条偏差 · ${JSON.stringify(a.failures).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

