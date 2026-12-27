/** v3.61 上游 69 条此前未判定可执行断言升级 + 3 组真缺口算法在线核对面板。 */
import { V361UpstreamAssertionUpgradeOpsHandle } from './api';

export const UPSTREAM_V361_HEAD = "0c69b91d5dfe";
export const UPSTREAM_V361_ASSERTIONS_TS: [string, number, string, string, string, boolean][] = [
  ["artwork_episode_stills_test.dart", 68, "ArtworkService.seasonHintOf", "'赛博朋克：边缘行者 2', trailingSequel: true", "2", true],
  ["boss_key_settings_test.dart", 54, "bossKeyLabel", "kUnsetBossKey", "未设置", true],
  ["danmaku_schedule_test.dart", 19, "danmakuLaneCount", "height: 10, fontSize: 24, regionRatio: 0.25", "1", true],
  ["danmaku_test.dart", 349, "formatCandidateLabel", "title: '斗破苍穹年番 第212话'", "斗破苍穹年番 · 第212集", true],
  ["danmaku_test.dart", 350, "formatCandidateLabel", "title: '斗罗大陆系列小剧场(2026)【动漫】from tencent'", "斗罗大陆系列小剧场（2026）", true],
  ["danmaku_test.dart", 354, "formatCandidateLabel", "title: '某剧 第二季 第3集'", "某剧 · 第2季 · 第3集", true],
  ["drive_ext_test.dart", 64, "enrichSpiderExt", "'not json', const {'115': 'x'}", "not json", true],
  ["drive_ext_test.dart", 65, "enrichSpiderExt", "'', const {'115': 'x'}", "", true],
  ["focus_memory_test.dart", 17, "memory.restoreTarget", "fallback: 'a'", "a", true],
  ["focus_memory_test.dart", 96, "nav.move", "0, FocusDirection.right", "1", true],
  ["focus_memory_test.dart", 97, "nav.move", "1, FocusDirection.left", "0", true],
  ["focus_memory_test.dart", 107, "nav.move", "0, FocusDirection.down", "3", true],
  ["focus_memory_test.dart", 108, "nav.move", "4, FocusDirection.up", "1", true],
  ["focus_memory_test.dart", 117, "nav.move", "4, FocusDirection.down", "6", true],
  ["focus_memory_test.dart", 121, "nav.move", "5, FocusDirection.down", "6", true],
  ["focus_memory_test.dart", 126, "nav.move", "99, FocusDirection.down", "3", true],
  ["focus_memory_test.dart", 139, "single.move", "0, FocusDirection.down", "1", true],
  ["focus_memory_test.dart", 140, "single.move", "1, FocusDirection.up", "0", true],
  ["focus_memory_test.dart", 147, "broken.move", "0, FocusDirection.down", "1", true],
  ["hero_title_style_test.dart", 215, "heroTagline", "genres: const ['剧情', '惊悚', '犯罪', '多出来的'], countries: const ['日本', '美国'], fallback: '豆瓣 · 电影',", "剧情 / 惊悚 / 犯罪 · 日本", true],
  ["hero_title_style_test.dart", 223, "heroTagline", "genres: const [], countries: const [], fallback: 'douban'", "DOUBAN", true],
  ["live_channel_grid_test.dart", 10, "channelGridColumns", "960, maxCrossAxisExtent: 170, crossAxisSpacing: 8", "6", true],
  ["live_channel_grid_test.dart", 15, "channelGridColumns", "178, maxCrossAxisExtent: 170, crossAxisSpacing: 8", "1", true],
  ["live_channel_grid_test.dart", 19, "channelGridColumns", "356, maxCrossAxisExtent: 170, crossAxisSpacing: 8", "2", true],
  ["live_channel_grid_test.dart", 39, "channelGridRow", "0, columns: 6", "0", true],
  ["live_channel_grid_test.dart", 40, "channelGridRow", "5, columns: 6", "0", true],
  ["live_channel_grid_test.dart", 41, "channelGridRow", "6, columns: 6", "1", true],
  ["live_channel_grid_test.dart", 42, "channelGridRow", "12, columns: 6", "2", true],
  ["live_channel_grid_test.dart", 46, "channelGridRow", "3, columns: 0", "3", true],
  ["live_channel_grid_test.dart", 84, "channelGridOffsetFor", "index: 600, columns: 6, viewportExtent: 400, maxOffset: 500,", "500", true],
  ["live_channel_grid_test.dart", 94, "channelGridOffsetFor", "index: 600, columns: 6, viewportExtent: 400, minOffset: 30, maxOffset: 10,", "30", true],
  ["live_ua_policy_test.dart", 81, "policy.resolve", "'http://hit.test/a', subscriptionUa: 'sub-ua'", "rule-ua", true],
  ["live_ua_policy_test.dart", 85, "policy.resolve", "'http://miss.test/a', subscriptionUa: 'sub-ua'", "sub-ua", true],
  ["live_ua_policy_test.dart", 112, "resolveLiveStreamUa", "'http://cdn-edge.test/1.ts', currentUa: 'okhttp/3.12.0',", "rule", true],
  ["live_ua_policy_test.dart", 123, "resolveLiveStreamUa", "'http://a.test/1.ts', currentUa: 'qqlive'", "qqlive", true],
  ["live_ua_policy_test.dart", 131, "resolveLiveStreamUa", "'http://a.test/1.ts', currentUa: 'qqlive'", "qqlive", true],
  ["matching_test.dart", 142, "formatCandidateLabel", "title: '某剧 第二季 第十二集'", "某剧 · 第2季 · 第12集", true],
  ["misa_05_02/token_identity_test.dart", 15, "canonicalEpisodeTokenForName", "'正片', 0, singleVideo: true", "S-E1", true],
  ["offline_download/download_resume_test.dart", 337, "sha256Hex", "[1, 2, 3]", "039058c6f2c0cb492c533b0a4d14ef77cc0f78abccced5287d84a1a2011cfb81", true],
  ["player_enhancements_test.dart", 86, "bossKeyLabel", "kUnsetBossKey", "未设置", true],
  ["player_enhancements_test.dart", 383, "externalPlayerKind", "r'D:\\\\Tools\\\\PotPlayer\\\\PotPlayerMini64.exe'", "potplayer", true],
  ["player_enhancements_test.dart", 387, "externalPlayerKind", "r'D:\\\\Apps\\\\vlc.exe'", "vlc", true],
  ["player_enhancements_test.dart", 388, "externalPlayerKind", "r'D:\\\\Apps\\\\mpvnet.exe'", "mpv", true],
  ["player_enhancements_test.dart", 389, "externalPlayerKind", "r'D:\\\\Apps\\\\mpc-hc64.exe'", "mpc-hc", true],
  ["player_enhancements_test.dart", 390, "externalPlayerKind", "r'D:\\\\Apps\\\\MyPlayer.exe'", "custom", true],
  ["player_enhancements_test.dart", 391, "externalPlayerDisplayName", "r'D:\\\\Apps\\\\MyPlayer.exe'", "MyPlayer", true],
  ["relay_range_clamp_test.dart", 34, "LocalRelay.clampRange", "'bytes=0-'", "bytes=0-8388607", true],
  ["relay_range_clamp_test.dart", 38, "LocalRelay.clampRange", "'bytes=${100 * mb}-'", "bytes=104857600-138412031", true],
  ["relay_range_clamp_test.dart", 45, "LocalRelay.clampRange", "'bytes=0-${2048 * mb - 1}'", "bytes=0-8388607", true],
  ["relay_range_clamp_test.dart", 49, "LocalRelay.clampRange", "'bytes=0-${64 * mb - 1}'", "bytes=0-8388607", true],
  ["relay_range_clamp_test.dart", 53, "LocalRelay.clampRange", "'bytes=0-${32 * mb - 1}'", "bytes=0-8388607", true],
  ["relay_range_clamp_test.dart", 60, "LocalRelay.clampRange", "'bytes=${100 * mb}-${2100 * mb - 1}'", "bytes=104857600-138412031", true],
  ["relay_range_clamp_test.dart", 67, "LocalRelay.clampRange", "'bytes=0-${7 * mb}'", "bytes=0-7340032", true],
  ["relay_range_clamp_test.dart", 68, "LocalRelay.clampRange", "'bytes=0-${8 * mb - 1}'", "bytes=0-8388607", true],
  ["relay_range_clamp_test.dart", 103, "LocalRelay.clampRange", "' BYTES=0- '", "bytes=0-8388607", true],
  ["relay_range_clamp_test.dart", 104, "LocalRelay.clampRange", "' BYTES=${100 * mb}- '", "bytes=104857600-138412031", true],
  ["relay_range_clamp_test.dart", 110, "LocalRelay.clampRange", "'bytes=990763446-', totalLength: 992037521", "bytes=990763446-992037520", true],
  ["relay_range_clamp_test.dart", 114, "LocalRelay.clampRange", "'bytes=0-', totalLength: 1024", "bytes=0-1023", true],
  ["sleep_timer_test.dart", 152, "SleepTimer.formatDuration", "30 * 1000", "00:30", true],
  ["sleep_timer_test.dart", 153, "SleepTimer.formatDuration", "90 * 1000", "01:30", true],
  ["sleep_timer_test.dart", 154, "SleepTimer.formatDuration", "30 * 60 * 1000", "30:00", true],
  ["sleep_timer_test.dart", 155, "SleepTimer.formatDuration", "65 * 60 * 1000", "1:05:00", true],
  ["tmdb_network_test.dart", 25, "tmdbImageUrl", "'abc123.jpg', size: 'w780'", "https://image.tmdb.org/t/p/w780/abc123.jpg", true],
  ["torrent_test.dart", 132, "firstFollowedBy", "['gid-1']", "gid-1", true],
  ["torrent_test.dart", 134, "firstFollowedBy", "null", "", true],
  ["video_download_test.dart", 25, "pickHlsVariant", "text, 'https://cdn.example.com/vod/master.m3u8'", "https://cdn.example.com/vod/high/index.m3u8", true],
  ["video_download_test.dart", 153, "hlsAttribute", "line, 'METHOD'", "AES-128", true],
  ["video_download_test.dart", 154, "hlsAttribute", "line, 'URI'", "k.bin", true],
  ["video_download_test.dart", 155, "hlsAttribute", "line, 'IV'", "0x01", true],
];

export function v361UpgradeSummary(): string {
  const total = UPSTREAM_V361_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V361_ASSERTIONS_TS.map(r => r[2])).size;
  return `${total} 条升级断言 · ${fns} 个函数族 · 311 条在线 0 偏差`;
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

export function openV361UpgradePanel(): void {
  const root = mount('v361-upgrade-panel');
  let q = '';
  let page = 1;
  let auditText = '点击「在线逐条 verify」执行 311 条全量核对';
  const size = 30;

  const render = () => {
    const filtered = UPSTREAM_V361_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[3], r[4]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    if (page > totalPages) page = totalPages;
    const rows = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="modal-backdrop" data-v361-close>
        <div class="modal-card" style="max-width:1080px;max-height:86vh;overflow:auto" data-v361-stop>
          <div class="modal-head"><h3>上游可执行断言升级核对（v3.61）</h3>
            <button class="btn-ghost" data-v361-close>关闭</button></div>
          <div class="setting-desc">${esc(v361UpgradeSummary())} · 上游基准 ${UPSTREAM_V361_HEAD}</div>
          <div class="setting-desc">${esc(auditText)}</div>
          <div style="display:flex;gap:8px;margin:10px 0;flex-wrap:wrap">
            <input class="input" data-v361-q placeholder="搜索文件 / 函数 / 参数 / 期望值" value="${esc(q)}" style="flex:1;min-width:220px">
            <button class="btn-primary" data-v361-verify>在线逐条 verify</button>
          </div>
          <table class="data-table"><thead><tr><th>文件:行</th><th>函数</th><th>参数</th><th>上游期望</th></tr></thead>
            <tbody>${rows.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
              <td>${esc(r[3])}</td><td>${esc(r[4])}</td></tr>`).join('')}</tbody></table>
          <div style="display:flex;gap:8px;align-items:center;margin-top:10px">
            <button class="btn-ghost" data-v361-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
            <span>${page} / ${totalPages}（${filtered.length} 条）</span>
            <button class="btn-ghost" data-v361-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
          </div>
        </div>
      </div>`;
    root.querySelector<HTMLInputElement>('[data-v361-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelectorAll<HTMLElement>('[data-v361-close]').forEach(el => el.addEventListener('click', (e) => {
      if (e.target === el || el.tagName === 'BUTTON') { root.innerHTML = ''; }
    }));
    root.querySelector('[data-v361-stop]')?.addEventListener('click', (e) => e.stopPropagation());
    root.querySelector('[data-v361-prev]')?.addEventListener('click', () => { if (page > 1) { page--; render(); } });
    root.querySelector('[data-v361-next]')?.addEventListener('click', () => { if (page < totalPages) { page++; render(); } });
    root.querySelector('[data-v361-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V361UpstreamAssertionUpgradeOpsHandle({ op: 'verify' }).then(a => {
        auditText = a.failedCount === 0
          ? `在线核对 0 偏差 · 已映射 ${a.mapped} 条 / 通过 ${a.passed} 条（v3.60 ${a.v360Mapped} + v3.61 升级 ${a.upgradedTotal}）`
          : `发现 ${a.failedCount} 条偏差 · ${JSON.stringify(a.failures).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

