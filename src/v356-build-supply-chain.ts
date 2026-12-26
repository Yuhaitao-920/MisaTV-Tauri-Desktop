// v3.56 上游构建与运行时供应链全量契约 1:1 落地
// 对应 services/v356_build_supply_chain_ops.rs，命令 v356_build_supply_chain_ops_handle。
import { V356BuildSupplyChainOpsHandle } from './api';
export const V356_HEAD = "0c69b91d5dfe";
export const V356_LINES = 4771;
export const V356_GAP: Record<string, unknown> = {"scannedFiles": 27, "scannedLines": 4771, "digests": ["0296ea617f56333bde16bf152806ac624605dd18142fb92b94f7f196723cde76", "398046289ca1acef2d3800d74c55a31f08b2fee32a17ee7c1c4e4ad7489f8311", "bc54b818e87f49c0b3281dd85d24adaede0e63b4e822e3fbd49c005a38b9595b", "db4b275b83736df67533529a18cc55de2549a8329ace6c7bcc68f8d22d3c9000", "e356a5219f234da64b8589947e3a6f1ed9fc0906358c8d354d804bf3c0ff2f12", "e9840948169972436f80241773458cdb95923a639f652c01bdc3f1066e45f113", "ee7c45eb3c1d2474a6145d8d447e651a736a22d9664b6d3d3be5a5a817dda23a", "fc2186817a3966cc99567da5d7284bcd5ed0538d654a634f666ebeeeebe4b174"], "urls": ["http://127.0.0.1:", "https://curl.se/ca/cacert-2026-12-03.pem", "https://curl.se/download/{CURL_ARCHIVE}", "https://developer.android.com/reference/android/content/Intent#ACTION_PROCESS_TEXT", "https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)", "https://developer.android.com/training/package-visibility", "https://downloads.mbedtls.org/{MBEDTLS_ARCHIVE}", "https://drive.uc.cn/", "https://flutter.dev/to/review-gradle-config", "https://gh-proxy.com/", "https://gh-proxy.com/https://github.com/Mbed-TLS/mbedtls/releases/download/", "https://gh-proxy.com/https://github.com/curl/curl/releases/download/", "https://gh-proxy.com/https://github.com/jackwener/DSH-Android/releases/download/", "https://gh-proxy.com/https://github.com/pxb1988/dex2jar/releases/download/v2.4/dex-tools-v2.4.zip", "https://github.com/Mbed-TLS/mbedtls/releases/download/", "https://github.com/adoptium/temurin17-binaries/releases/download/jdk-${JRE_VERSION}%2B2/OpenJDK17U-jre_aarch64_mac_hotspot_${JRE_VERSION}_2.tar.gz", "https://github.com/astral-sh/python-build-standalone/releases/download/20261124/cpython-${PYTHON_VERSION}%2B20261124-aarch64-apple-darwin-install_only_stripped.tar.gz", "https://github.com/curl/curl/releases/download/curl-8_24_0/{CURL_ARCHIVE}", "https://github.com/flutter/flutter/issues/190357)", "https://github.com/flutter/flutter/issues/192180)", "https://github.com/jackwener/DSH-Android/releases/download/", "https://maven.aliyun.com/repository/public/", "https://mirrors.aliyun.com/pypi/simple/", "https://mirrors.huaweicloud.com/openjdk/17.0.2/openjdk-17.0.2_windows-x64_bin.zip", "https://mirrors.huaweicloud.com/python/3.11.6/python-3.11.6-embed-amd64.zip", "https://mirrors.huaweicloud.com/repository/maven/", "https://nodejs.org/dist/v$NodeVersion/node-v$NodeVersion-win-x64.zip", "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-darwin-arm64.tar.gz", "https://pypi.org/simple/", "https://repo1.maven.org/maven2/", "https://syncplay.pl/about/protocol/)", "https://www.bilibili.com/"], "missDigests": ["0296ea617f56333bde16bf152806ac624605dd18142fb92b94f7f196723cde76", "398046289ca1acef2d3800d74c55a31f08b2fee32a17ee7c1c4e4ad7489f8311", "bc54b818e87f49c0b3281dd85d24adaede0e63b4e822e3fbd49c005a38b9595b", "db4b275b83736df67533529a18cc55de2549a8329ace6c7bcc68f8d22d3c9000", "e356a5219f234da64b8589947e3a6f1ed9fc0906358c8d354d804bf3c0ff2f12", "e9840948169972436f80241773458cdb95923a639f652c01bdc3f1066e45f113", "ee7c45eb3c1d2474a6145d8d447e651a736a22d9664b6d3d3be5a5a817dda23a", "fc2186817a3966cc99567da5d7284bcd5ed0538d654a634f666ebeeeebe4b174"], "missUrls": ["https://curl.se/ca/cacert-2026-12-03.pem", "https://curl.se/download/{CURL_ARCHIVE}", "https://developer.android.com/reference/android/content/Intent#ACTION_PROCESS_TEXT", "https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)", "https://developer.android.com/training/package-visibility", "https://downloads.mbedtls.org/{MBEDTLS_ARCHIVE}", "https://flutter.dev/to/review-gradle-config", "https://gh-proxy.com/https://github.com/Mbed-TLS/mbedtls/releases/download/", "https://gh-proxy.com/https://github.com/curl/curl/releases/download/", "https://gh-proxy.com/https://github.com/jackwener/DSH-Android/releases/download/", "https://github.com/Mbed-TLS/mbedtls/releases/download/", "https://github.com/adoptium/temurin17-binaries/releases/download/jdk-${JRE_VERSION}%2B2/OpenJDK17U-jre_aarch64_mac_hotspot_${JRE_VERSION}_2.tar.gz", "https://github.com/astral-sh/python-build-standalone/releases/download/20261124/cpython-${PYTHON_VERSION}%2B20261124-aarch64-apple-darwin-install_only_stripped.tar.gz", "https://github.com/curl/curl/releases/download/curl-8_24_0/{CURL_ARCHIVE}", "https://github.com/flutter/flutter/issues/190357)", "https://github.com/flutter/flutter/issues/192180)", "https://github.com/jackwener/DSH-Android/releases/download/", "https://mirrors.huaweicloud.com/python/3.11.6/python-3.11.6-embed-amd64.zip", "https://nodejs.org/dist/v$NodeVersion/node-v$NodeVersion-win-x64.zip", "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-darwin-arm64.tar.gz", "https://pypi.org/simple/", "https://syncplay.pl/about/protocol/)"], "missContracts": {"curl_mbedtls": ["curl_version", "curl_sha256", "mbedtls_version", "mbedtls_sha256", "ca_bundle", "ca_sha256", "android_platform", "ndk_version", "cmake_version", "allowed_needed", "curl_use_mbedtls", "curl_disable_ftp", "curl_disable_websockets", "curl_builder_ua", "win_drive_abs_path_re"], "android_node_elf": ["release_tag", "archive_sha256", "elf_magic", "elf_machine_aarch64", "elf_phentsize", "elf_load_align", "linker64", "node_start_symbol", "dt_strtab", "runpath_origin", "nt_android_ident", "sha256sums", "extract_native_libs_attr", "build_id_section"], "windows_runtime": ["python_embed", "node_22_22_2", "shim_reproducible_ts", "shim_javac_17", "vc_msvcp140", "vc_vcruntime140", "vc_vcruntime140_1", "vc_md_link"], "prefs_migration": ["tmp_suffix", "only_empty_main", "no_delete_existing_target", "prefs_first_copy", "shutdown_timeout_3s"], "gradle_manifest": ["tv_application_id", "min_sdk_24", "jvm_target_17", "extract_native_libs_false", "gradle_wrapper", "tv_banner", "tv_wordmark"], "supply_docs": ["runtime_readonly_fallback", "mpv_yaozhi_new", "exit_terminate_process", "wm_quit", "webview2_fail_fast", "payloads_index", "search_round_budget", "relay_cross_site"]}};
export const V356_CONSUMERS: Array<[string, string]> = [["portable_app_data_state.rs", "flush() 写 shared_preferences.json.tmp + ReplaceFileW 原子替换；new() 仅空主文件恢复 .tmp 并立即落盘"], ["portable_app_data.rs", "单实例互斥体 Local\\MisaTV.PortablePrefs.<sha256(root)>；migration_plan 绝不删除已存在目标"], ["build-desktop.yml", "VC++ CRT 三 DLL（msvcp140 / vcruntime140 / vcruntime140_1）从 VS Redist/Hostx64 随全内置 MSI 发布并断言"], ["v356_build_supply_chain_ops.rs", "ELF64 AArch64 PIE 校验、GNU build-id、SHA-256 钉住、DT_NEEDED 白名单、可复现 JAR 排序"]];
export const V356_GROUPS: Array<[string, string]> = [["curl_mbedtls", "curl 8.24.0 / mbedtls 3.6.8 / CA 2026-12-03 / NDK 28.2.13676358 / CMake 3.22.1 / 15 关闭协议 / DT_NEEDED 白名单"], ["android_node_elf", "native-node24.22.1-c5b68634a6 / ELF64 PIE / 16KB LOAD / linker64 / node::Start / $ORIGIN / API29 / build-id / extractNativeLibs"], ["windows_runtime", "JDK 17.0.2 / Python 3.11.6 + 16 模块 + .kniephos-libs-v2 / Node 22.22.2 / 4 可复现 shim JAR / VC++ CRT 三 DLL"], ["prefs_migration", "shared_preferences.json.tmp 原子写与仅空主文件恢复 / ReplaceFileW / 迁移不删目标 / 偏好文件优先复制 / 3s 退出超时"], ["gradle_manifest", "com.kniephos.kniephos(.tv) / minSdk 24 / JVM_17 / Chaquopy 3.12|3.11 / nio flavor / gradle 9.3.1 / TV banner"], ["supply_docs", "ghProxyCandidates / 安装目录只读回落 / mpv-yaozhi.new / TerminateProcess / WM_QUIT / coremessaging.dll / 结构化搜索"]];
export function v356SupplySummary(): string {
  return `27 构建/工具文件 / 85 契约 / 8 固定 SHA-256 / 32 URL / 0 剩余缺口`;
}
export async function openV356SupplyChainPanel(): Promise<void> {
  const host = document.getElementById('panel-host') || document.body;
  let el = document.getElementById('v356-supply-panel') as HTMLElement | null;
  if (el) { el.remove(); }
  el = document.createElement('div');
  el.id = 'v356-supply-panel';
  el.className = 'modal-mask';
  const tabs = ['总览', '契约分组', '固定 SHA-256', '真实消费点', '后端核对'];
  let tab = 0;
  let query = '';
  const render = () => {
    const q = query.toLowerCase();
    let rows = '';
    if (tab === 0) {
      rows = `<div class="v352-grid">
        <div class="v352-stat"><b>27</b><span>上游构建/工具文件</span></div>
        <div class="v352-stat"><b>${V356_LINES}</b><span>审计源码行数</span></div>
        <div class="v352-stat"><b>85</b><span>供应链契约（57 补齐）</span></div>
        <div class="v352-stat"><b>8</b><span>固定 SHA-256（0 缺口）</span></div>
        <div class="v352-stat"><b>32</b><span>供应链 URL（0 缺口）</span></div>
        <div class="v352-stat"><b>19</b><span>Spider.java 方法签名</span></div>
        <div class="v352-stat"><b>4</b><span>真实消费点</span></div>
        <div class="v352-stat"><b>0</b><span>剩余缺口</span></div>
      </div><p class="hint">以 yagami-hue/MisaTV@0c69b91d 的 tool/ 16 文件、docs/DEVELOPMENT.md 与 Android Gradle / Manifest / ProGuard 10 文件为分母逐条核对；供应链校验算法、便携偏好原子写与恢复、VC++ CRT 随包已落到 Rust 服务、真实消费点与 CI。</p>`;
    } else if (tab === 1) {
      rows = `<div class="v352-list">${V356_GROUPS.filter(g => (g[0]+g[1]).toLowerCase().includes(q)).map(g =>
        `<div class="v352-row"><code>${g[0]}</code><span>${g[1]}</span></div>`).join('')}</div>`;
    } else if (tab === 2) {
      const d = V356_GAP.digests as string[];
      rows = `<div class="v352-list">${d.filter(x => x.toLowerCase().includes(q)).map(x =>
        `<div class="v352-row"><code>${x.slice(0, 16)}…</code><span>${x}</span></div>`).join('')}</div>`;
    } else if (tab === 3) {
      rows = `<div class="v352-list">${V356_CONSUMERS.filter(g => (g[0]+g[1]).toLowerCase().includes(q)).map(g =>
        `<div class="v352-row"><code>${g[0]}</code><span>${g[1]}</span></div>`).join('')}</div>`;
    } else {
      rows = `<div class="v352-list">
        <div class="v352-row"><code>audit</code><button class="btn-ghost" id="v356-audit">后端总账核对</button></div>
        <div class="v352-row"><code>prefsLoad</code><button class="btn-ghost" id="v356-prefs">空主文件 .tmp 恢复模拟</button></div>
        <div class="v352-row"><code>digest</code><button class="btn-ghost" id="v356-digest">curl 8.24.0 固定哈希校验</button></div>
        <div class="v352-row"><code>jarOrder</code><button class="btn-ghost" id="v356-jar">可复现 JAR 条目排序</button></div>
      </div><pre id="v356-out" class="v352-pre">点击按钮调用 Rust 服务实时核对</pre>`;
    }
    el!.innerHTML = `<div class="modal-card" style="width:min(980px,92vw);max-height:86vh;display:flex;flex-direction:column">
      <div class="modal-head"><h3>构建与运行时供应链全量补齐（v3.56）</h3><button class="btn-ghost" id="v356-close">✕</button></div>
      <div class="v352-tabs">${tabs.map((t, i) => `<button class="btn-ghost ${i === tab ? 'is-active' : ''}" data-v356-tab="${i}">${t}</button>`).join('')}</div>
      <input id="v356-q" class="input" placeholder="筛选…" value="${query.replace(/"/g, '&quot;')}" />
      <div class="v352-body">${rows}</div>
    </div>`;
    el!.querySelector('#v356-close')!.addEventListener('click', () => el!.remove());
    el!.querySelectorAll('[data-v356-tab]').forEach(b => b.addEventListener('click', () => {
      tab = Number((b as HTMLElement).dataset.v356Tab); render();
    }));
    const qi = el!.querySelector('#v356-q') as HTMLInputElement | null;
    qi?.addEventListener('input', () => { query = qi.value; render(); });
    const run = (id: string, args: Record<string, unknown>) => {
      el!.querySelector(id)?.addEventListener('click', async () => {
        try {
          const r = await V356BuildSupplyChainOpsHandle(args);
          const out = el!.querySelector('#v356-out');
          if (out) out.textContent = JSON.stringify(r, null, 2);
        } catch (e) { const out = el!.querySelector('#v356-out'); if (out) out.textContent = String(e); }
      });
    };
    run('#v356-audit', { action: 'audit' });
    run('#v356-prefs', { action: 'prefsLoad', mainRaw: '   ', tmpRaw: '{"kniephos.saved":42}' });
    run('#v356-digest', { action: 'digest', name: 'curl-8.24.0.tar.xz', actual: 'fc2186817a3966cc99567da5d7284bcd5ed0538d654a634f666ebeeeebe4b174' });
    run('#v356-jar', { action: 'jarOrder', entries: ['com/b/Z.class', 'META-INF/MANIFEST.MF', 'com/a/A.class'] });
  };
  render();
  host.appendChild(el);
}
