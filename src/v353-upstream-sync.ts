// v3.53 上游 4 个新提交（c9abe8faccce -> 8bce432fdea3）全量对照与 1:1 落地
// 对应 services/v353_upstream_sync_ops.rs，命令 v353_upstream_sync_ops_handle。
import { V353UpstreamSyncOpsHandle } from './api';
export const V353_BASE = "c9abe8faccce";
export const V353_HEAD = "8bce432fdea3";
export const V353_COMMITS: Array<[string, string, string]> = [["604849692612", "2026-12-25T16:11:17Z", "fix(player): 将专用音量键和静音键交给系统处理"], ["e5b47144aa00", "2026-12-26T01:29:02Z", "Merge pull request #114 from cola-prince/codex/system-volume-keys"], ["8cbbe63845cb", "2026-12-26T02:07:39Z", "fix: refresh JARs, improve TV updates and live playback, and restore external resume"], ["8bce432fdea3", "2026-12-26T04:52:46Z", "fix(catvod): import .js.md5 bundles that request dynamic ports (#110)"]];
export const V353_FILES: Array<[string, number, number]> = [["lib/ui/pages/player/live_player_key_map.dart", 2, 4], ["lib/ui/pages/player/player_key_map.dart", 2, 4], ["lib/ui/widgets/player_key_help.dart", 2, 2], ["test/live_player_key_map_test.dart", 15, 4], ["test/player_key_map_test.dart", 14, 12], ["android/app/src/main/kotlin/com/kniephos/kniephos/MainActivity.kt", 32, 7], ["android/app/src/main/kotlin/com/kniephos/kniephos/TvUpdateInstaller.kt", 81, 0], ["android/app/src/tv/AndroidManifest.xml", 3, 0], ["lib/core/net/proxy_runtime_web.dart", 7, 0], ["lib/core/utils/text_utils.dart", 2, 0], ["lib/player_window_io.dart", 2, 1], ["lib/services/jar_spider/jar_cache_spec.dart", 57, 0], ["lib/services/jar_spider/jar_spider.dart", 232, 194], ["lib/services/jar_spider/jar_spider_android.dart", 6, 76], ["lib/services/jar_spider/jar_spider_web.dart", 5, 0], ["lib/services/live/live_stream.dart", 300, 0], ["lib/services/live_parser.dart", 6, 3], ["lib/services/live_service.dart", 6, 1], ["lib/services/player/external_players.dart", 7, 4], ["lib/services/player/player_window_session.dart", 6, 0], ["lib/services/relay/local_relay_io.dart", 143, 22], ["lib/services/relay/local_relay_web.dart", 2, 0], ["lib/services/update/update_download_io.dart", 103, 33], ["lib/services/update/update_download_web.dart", 1, 0], ["lib/state/app_state.dart", 30, 1], ["lib/ui/default_external_player.dart", 29, 27], ["lib/ui/open_player.dart", 129, 22], ["lib/ui/pages/live_player_page.dart", 67, 112], ["lib/ui/pages/player_page.dart", 38, 21], ["lib/ui/parse_play.dart", 29, 0], ["lib/ui/widgets/update_dialog.dart", 17, 3], ["test/bili_mp4_relay_test.dart", 171, 0], ["test/default_player_resume_test.dart", 315, 0], ["test/live_stream_test.dart", 211, 0], ["test/player_window_session_test.dart", 4, 0], ["test/profile_update_test.dart", 205, 0], ["test/tv_update_flow_test.dart", 13, 0], ["test/update_download_io_test.dart", 91, 1], ["assets/node_runner/catvod_runner.mjs", 41, 10], ["docs/DEVELOPMENT.md", 1, 1], ["lib/services/js_spider/js_spider_script.dart", 2, 2], ["lib/services/js_spider/node_cat_vod.dart", 54, 23], ["test/catvod_node_service_test.dart", 115, 0], ["test/catvod_node_test.dart", 6, 2]];
export const V353_CONSUMERS: Array<[string, string]> = [["text_utils.rs::is_live_url", "webview://http(s) 直播地址识别"], ["live_rules.rs::parse_txt / split_webview_playlist_entries", "网页台 #/path 前端路由不被当作线路分隔"], ["live_key_map.rs::live_key_action_of", "专用音量/静音键交给系统（none）"], ["src/pages/player.ts::showKeyHelp", "按键帮助「音量键（硬件 / TV）→ 系统音量 / 静音」"], ["default_external_player.rs::decide / should_use_external", "外部播放器续播单集、无痕/临时会话与 legacyDirectUrl"], ["update_download.rs::download_to / valid_existing_file / transfer_range_decision", "多镜像、坏断点重试、大小+SHA-256 复用"], ["jar_spider_rules.rs::is_jar_key / jar_version_key / jar_stamp_read", "版本化 JAR 缓存与 ETag 指针"], ["local_relay_io_ext.rs::bili_range_of / joined_length_resume / live_only_allow_request", "B 站 MP4 有界分片与直播独立中继"]];
export const V353_ALGORITHMS: string[] = ["splitLiveProxy", "isLiveUrl", "webviewPage", "knownLiveExt", "credentialHeader", "addressOfText", "liveResolveHop", "splitLivePlaylistEntries", "liveOnlyAllowRequest", "biliRange", "relayResume", "jarVersionKey", "jarKeyMatches", "jarStampRead", "updateTransfer", "externalDecide", "externalShouldUse", "catVodMd5", "catVodVerify", "catVodConfigRewriteOrder", "catvodRunner", "volumeKey", "profileJarRefresh"];
export const V353_LIVE_PROXY_COPY: Array<[string, string]> = [["标题", "使用直播单提供的代理？"], ["正文", "此直播单的部分线路需要通过第三方 SOCKS5 代理播放。代理可看到访问目标及未加密的直播内容。仅在信任该直播单时允许。本次退出播放器后失效。"], ["按键帮助", "系统音量 / 静音"], ["接口限流错误", "直播接口没有返回播放地址，请检查线路是否可用或已限流"], ["失效错误", "直播地址已失效（HTTP 404），请更换线路"], ["猫源 TV 提示", "TV 版未内置 Node.js，无法运行 .js.md5 猫源。请改用普通订阅或直播列表。"], ["猫源摘要错误", "猫源 JS 与 .md5 校验不一致，已停止加载"], ["猫源 BOM 说明", "摘要对应下载文件的原始字节，先解码再编码会丢掉 UTF-8 BOM。"]];
export function v353UpstreamSummary(): string {
  return `4 新提交 / ${V353_FILES.length} 变更文件 / ${V353_CONSUMERS.length} 直接消费点 / ${V353_ALGORITHMS.length} 纯算法落地`;
}
export async function openV353UpstreamSyncPanel(): Promise<void> {
  const host = document.getElementById('panel-host') || document.body;
  let el = document.getElementById('v353-upstream-sync-panel') as HTMLElement | null;
  if (el) { el.remove(); }
  el = document.createElement('div');
  el.id = 'v353-upstream-sync-panel';
  el.className = 'modal-mask';
  const tabs = ['总览', '4 个新提交', '44 变更文件', '直接消费点', '纯算法与文案', '后端核对'];
  let tab = 0;
  let query = '';
  const render = () => {
    const q = query.toLowerCase();
    let rows = '';
    if (tab === 0) {
      rows = `<div class="v352-grid">
        <div class="v352-stat"><b>${V353_COMMITS.length}</b><span>上游新提交</span></div>
        <div class="v352-stat"><b>${V353_FILES.length}</b><span>变更文件</span></div>
        <div class="v352-stat"><b>${V353_FILES.reduce((a, f) => a + f[1], 0)}</b><span>新增行</span></div>
        <div class="v352-stat"><b>${V353_FILES.reduce((a, f) => a + f[2], 0)}</b><span>删除行</span></div>
        <div class="v352-stat"><b>${V353_CONSUMERS.length}</b><span>桌面直接消费点</span></div>
        <div class="v352-stat"><b>${V353_ALGORITHMS.length}</b><span>1:1 落地纯算法</span></div>
        <div class="v352-stat"><b>595</b><span>上游 lib Dart 文件</span></div>
        <div class="v352-stat"><b>0</b><span>v3.52 基线真实剩余缺口</span></div>
      </div><p class="hint">v3.52 基线剩余 10 存储键与 36 URL 已复核：全部在 v3.36 / v3.43 / v3.49 真实 Rust 源码中落地（v3.52 扫描排除目录型契约文件导致误报）。本轮聚焦上游 c9abe8f → 8bce432f 的 4 个新提交，Windows 桌面适用项一次补齐。</p>`;
    } else if (tab === 1) {
      rows = `<div class="v352-list">${V353_COMMITS.map(c =>
        `<div class="v352-row"><code>${c[0]} · ${c[1]}</code><span>${c[2]}</span></div>`).join('')}</div>`;
    } else if (tab === 2) {
      const list = V353_FILES.filter(f => f[0].toLowerCase().includes(q));
      rows = `<p class="hint">${list.length} / ${V353_FILES.length} 文件（+ / -）。</p><div class="v352-list">` +
        list.map(f => `<div class="v352-row"><code>${f[0]}</code><span>+${f[1]} / -${f[2]}</span></div>`).join('') + '</div>';
    } else if (tab === 3) {
      rows = `<div class="v352-list">${V353_CONSUMERS.map(c =>
        `<div class="v352-row"><code>${c[0]}</code><span>${c[1]}</span></div>`).join('')}</div>`;
    } else if (tab === 4) {
      rows = `<p class="hint">纯算法（${V353_ALGORITHMS.length} 项，均由 v353_upstream_sync_ops.rs 提供并附 Rust 单测）：</p>
        <div class="v352-list">${V353_ALGORITHMS.filter(a => a.toLowerCase().includes(q)).map(a =>
          `<div class="v352-row"><code>${a}</code><span>已 1:1 落地</span></div>`).join('')}</div>
        <p class="hint" style="margin-top:10px">上游新增精确文案：</p>
        <div class="v352-list">${V353_LIVE_PROXY_COPY.filter(c => (c[0]+c[1]).toLowerCase().includes(q)).map(c =>
          `<div class="v352-row"><code>${c[0]}</code><span>${c[1]}</span></div>`).join('')}</div>`;
    } else {
      rows = `<div class="v352-list"><div class="v352-row"><code>audit</code><button class="btn-ghost" id="v353-backend-check">调用后端 audit 核对</button></div></div>
        <pre id="v353-backend-out" class="v352-pre">点击按钮核对本轮目录与直接消费点</pre>`;
    }
    el!.innerHTML = `<div class="modal-card" style="width:min(960px,92vw);max-height:86vh;display:flex;flex-direction:column">
      <div class="modal-head"><h3>上游 4 新提交全量同步（v3.53）</h3><button class="btn-ghost" id="v353-close">✕</button></div>
      <div class="v352-tabs">${tabs.map((t, i) => `<button class="btn-ghost ${i === tab ? 'is-active' : ''}" data-v353-tab="${i}">${t}</button>`).join('')}</div>
      <input id="v353-q" class="input" placeholder="筛选…" value="${query.replace(/"/g, '&quot;')}" />
      <div class="v352-body">${rows}</div>
    </div>`;
    el!.querySelector('#v353-close')!.addEventListener('click', () => el!.remove());
    el!.querySelectorAll('[data-v353-tab]').forEach(b => b.addEventListener('click', () => {
      tab = Number((b as HTMLElement).dataset.v353Tab); render();
    }));
    const qi = el!.querySelector('#v353-q') as HTMLInputElement | null;
    qi?.addEventListener('input', () => { query = qi.value; render(); });
    el!.querySelector('#v353-backend-check')?.addEventListener('click', async () => {
      try {
        const r = await V353UpstreamSyncOpsHandle({ action: 'audit' });
        const out = el!.querySelector('#v353-backend-out');
        if (out) out.textContent = JSON.stringify(r, null, 2);
      } catch (e) { const out = el!.querySelector('#v353-backend-out'); if (out) out.textContent = String(e); }
    });
  };
  render();
  host.appendChild(el);
}
