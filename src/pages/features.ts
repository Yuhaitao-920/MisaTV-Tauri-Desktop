import {
  netdiskQr, netdiskPoll, netdiskProviders, netdiskResolve, saveNetdisk,
  openExternal, getState, webdavList, parseMagnet, probeRange,
  spiderRuntimes, spiderShellInfo, syncCreate, syncJoin, syncCommand, syncList, setBossKey,
  type QrSession, type NetdiskProvider, type NetdiskAccount, type ShareFile,
  type WebDavEntry, defaultSettings, type AppSettings,
} from '../api';
import { icons } from '../components/icons';

export interface FeatureHandlers {
  onSettings?: (key: keyof AppSettings, value: boolean) => void;
  onSetting?: (key: keyof AppSettings, value: boolean | string | number) => void;
  settings?: AppSettings;
  onOpenUrl?: (url: string, title: string) => void;
  /** 老板键注册成功后回传归一化值，由调用方同步进持久化设置。 */
  onBossKey?: (value: string) => void;
}

/** 对齐上游 kBossKeyShortcuts：默认未设置，不替用户占用任何全局组合键。 */
const BOSS_KEY_OPTIONS: Array<{ value: string; label: string }> = [
  { value: '', label: '未设置（不占用全局热键）' },
  { value: 'ctrl+shift+b', label: 'Ctrl + Shift + B' },
  { value: 'ctrl+alt+b', label: 'Ctrl + Alt + B' },
  { value: 'ctrl+shift+f', label: 'Ctrl + Shift + F' },
  { value: 'alt+q', label: 'Alt + Q' },
  { value: 'alt+x', label: 'Alt + X' },
  { value: 'alt+z', label: 'Alt + Z' },
  { value: 'f12', label: 'F12' },
];

function bossKeyLabel(raw: string | undefined): string {
  const value = (raw ?? '').trim().toLowerCase().replace(/\s+/g, '');
  return BOSS_KEY_OPTIONS.find((o) => o.value === value)?.label ?? '未设置';
}

function esc(s: string) {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

export function renderFeatures(handlers: FeatureHandlers = {}): string {
  const s = handlers.settings ?? defaultSettings;
  // 1:1 对齐上游 features_page.dart：26px 标题 + 副标题 + 三张玻璃卡片
  // （一起看 / 接收设备流转 / 内容过滤），状态一眼可见。
  const flowOn = !!(s as unknown as Record<string, unknown>).flowReceiveEnabled;
  const filterOn = !!(s as unknown as Record<string, unknown>).contentFilterEnabled;
  const incognitoOn = !!s.incognito;
  return `
    <div class="page" id="page-features">
      <div class="feat-head">
        <div class="feat-title">功能</div>
        <div class="feat-sub">这里的功能一次设置、长期生效，状态一眼可见</div>
      </div>

      <section class="feat-card" data-feature="syncplay">
        <div class="feat-card__head">
          <span class="feat-card__icon">${icons.group}</span>
          <span class="feat-card__title">一起看</span>
          <span class="feat-card__trail" id="feat-party-state">未组队</span>
        </div>
        <div class="feat-card__divider"></div>
        <div class="feat-card__body">
          <div class="feat-row">
            <span class="setting-item__label">Syncplay 房间<small>和同网段设备同步播放进度</small></span>
            <button class="btn-ghost feat-row__action" data-feature="syncplay">进入 ›</button>
          </div>
          <div class="feat-row">
            <span class="setting-item__label">创建 / 加入房间</span>
            <button class="btn-ghost feat-row__action" data-feature="syncplay-join">操作 ›</button>
          </div>
        </div>
      </section>

      <section class="feat-card">
        <div class="feat-card__head">
          <span class="feat-card__icon">${icons.cast}</span>
          <span class="feat-card__title">接收设备流转</span>
          <span class="feat-card__trail ${flowOn ? 'is-on' : ''}" id="feat-flow-state">${flowOn ? '已开启' : '已关闭'}</span>
        </div>
        <div class="feat-card__divider"></div>
        <div class="feat-card__body">
          <div class="setting-item setting-item--toggle" data-setting="flowReceiveEnabled" data-type="bool">
            <span class="setting-item__label">允许其他设备推送到本机<small>开启后本机会在局域网里可见；推送会直接开始播放，正在播放时会先询问</small></span>
            <span class="switch ${flowOn ? 'is-on' : ''}"><span class="switch__knob"></span></span>
          </div>
          <div class="feat-row">
            <span class="setting-item__label">设备名</span>
            <button class="btn-ghost feat-row__action" data-feature="device-name">修改 ›</button>
          </div>
          <div class="feat-note">设备发现走 UDP 9981，流转请求走局域网 HTTP，只在本网段可达。接收不需要打开播放器；推送需要先在播放器里打开要流转的那一集。</div>
        </div>
      </section>

      <section class="feat-card">
        <div class="feat-card__head">
          <span class="feat-card__icon">${icons.filter}</span>
          <span class="feat-card__title">内容过滤</span>
          <span class="feat-card__trail ${filterOn ? 'is-on' : ''}" id="feat-filter-state">${filterOn ? '已开启' : '已关闭'}</span>
        </div>
        <div class="feat-card__divider"></div>
        <div class="feat-card__body">
          <div class="setting-item setting-item--toggle" data-setting="contentFilterEnabled" data-type="bool">
            <span class="setting-item__label">按屏蔽词隐藏内容<small>命中规则的内容将不出现在首页与搜索结果</small></span>
            <span class="switch ${filterOn ? 'is-on' : ''}"><span class="switch__knob"></span></span>
          </div>
          <div class="feat-row">
            <span class="setting-item__label">屏蔽词管理</span>
            <button class="btn-ghost feat-row__action" data-feature="filter-words">编辑 ›</button>
          </div>
        </div>
      </section>

      <section class="feat-card">
        <div class="feat-card__head">
          <span class="feat-card__icon">${icons.shield}</span>
          <span class="feat-card__title">观影隐私</span>
          <span class="feat-card__trail ${incognitoOn ? 'is-on' : ''}" id="feat-incognito-state">${incognitoOn ? '已开启' : '已关闭'}</span>
        </div>
        <div class="feat-card__divider"></div>
        <div class="feat-card__body">
          <div class="setting-item setting-item--toggle" data-setting="incognito" data-type="bool">
            <span class="setting-item__label">无痕模式<small>开启后所有播放都不写入观看历史与断点进度；播放器内仍可对单次播放临时关闭</small></span>
            <span class="switch ${incognitoOn ? 'is-on' : ''}"><span class="switch__knob"></span></span>
          </div>
        </div>
      </section>

      <section class="feat-card" data-feature="netdisk">
        <div class="feat-card__head">
          <span class="feat-card__icon">${icons.cloud}</span>
          <span class="feat-card__title">网盘</span>
          <span class="feat-card__trail">扫码登录 / 取流</span>
        </div>
        <div class="feat-card__divider"></div>
        <div class="feat-card__body">
          <div class="feat-row">
            <span class="setting-item__label">扫码登录 / Cookie 导入<small>夸克、UC 等应用内扫码，登录态自动同步给加固壳</small></span>
            <button class="btn-ghost feat-row__action" data-feature="netdisk">管理 ›</button>
          </div>
          <div class="feat-row">
            <span class="setting-item__label">网盘免登录直链<small>粘贴分享链接，只解析直链，不转存到你的网盘</small></span>
            <button class="btn-ghost feat-row__action" data-feature="netdisk-share">取流 ›</button>
          </div>
        </div>
      </section>

      <section class="feat-card">
        <div class="feat-card__head">
          <span class="feat-card__icon">${icons.power}</span>
          <span class="feat-card__title">老板键</span>
          <span class="feat-card__trail ${s.bossKey ? 'is-on' : ''}" id="feat-boss-state">${esc(bossKeyLabel(s.bossKey))}</span>
        </div>
        <div class="feat-card__divider"></div>
        <div class="feat-card__body">
          <div class="feat-row">
            <span class="setting-item__label">快捷键<small>按下后暂停视频并把窗口收进托盘；再按一次或点托盘图标恢复。沉浸观影模式下不生效。</small></span>
            <button class="btn-ghost feat-row__action" data-feature="boss-key">设置 ›</button>
          </div>
          <div class="feat-note">默认不注册任何全局热键。若所选组合被其它软件占用，会提示换一个。</div>
        </div>
      </section>

      <div class="feat-foot">网盘与服务需由使用者自行提供接口与凭据；本项目不内置任何服务或影视源。</div>
    </div>`;
}

function dialog(title: string, body: string): HTMLDivElement {
  const el = document.createElement('div');
  el.className = 'overlay';
  el.innerHTML = `<div class="dialog"><h2>${title}</h2>${body}</div>`;
  document.body.appendChild(el);
  el.addEventListener('click', (e) => { if (e.target === el) el.remove(); });
  return el;
}

async function netdiskDialog(handlers: FeatureHandlers, initialTab: 'login' | 'cookie' | 'share' = 'login') {
  let providers: NetdiskProvider[] = [];
  try { providers = await netdiskProviders(); } catch { /* 预览环境忽略 */ }
  let accounts: NetdiskAccount[] = [];
  try { accounts = (await getState()).netdisks ?? []; } catch { /* 忽略 */ }

  const el = dialog('网盘 · 扫码登录与取流', `
    <div class="nd-tabs">
      <button class="nd-tab is-active" data-tab="login">扫码登录</button>
      <button class="nd-tab" data-tab="cookie">Cookie 导入</button>
      <button class="nd-tab" data-tab="share">分享取流</button>
    </div>

    <div class="nd-pane" data-pane="login">
      <p>选择服务商，应用内获取二维码后用对应 App 扫码。阿里云盘支持自动获取凭据。</p>
      <div class="setting-item"><span class="setting-item__label">服务商</span></div>
      <select id="nd-provider" class="dialog-input">
        ${providers.filter((p) => p.loginKind === 'qr' || p.loginKind === 'both').map((p) =>
          `<option value="${esc(p.id)}">${esc(p.name)} · ${esc(p.note)}</option>`).join('') || '<option value="custom">自定义接口</option>'}
      </select>
      <div id="nd-custom" style="display:none;margin-top:8px">
        <input id="nd-qr" class="dialog-input" placeholder="二维码接口 https://…/qr" />
        <input id="nd-poll" class="dialog-input" placeholder="轮询接口 https://…/poll" style="margin-top:8px" />
      </div>
      <div id="nd-account-list" style="margin-top:12px"></div>
      <div id="nd-qr-result" style="margin-top:14px"></div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" data-go>获取二维码</button></div>
    </div>

    <div class="nd-pane" data-pane="cookie" style="display:none">
      <p>其余网盘需在浏览器登录后导入 Cookie。点「打开登录页」完成登录，再复制 Cookie 粘贴回来。</p>
      <div class="setting-item"><span class="setting-item__label">服务商</span></div>
      <select id="ck-provider" class="dialog-input">
        ${providers.filter((p) => p.loginKind === 'cookie' || p.loginKind === 'both').map((p) =>
          `<option value="${esc(p.id)}">${esc(p.name)}</option>`).join('')}
      </select>
      <button class="btn-ghost" id="ck-open" style="margin-top:8px;width:100%">打开登录页</button>
      <div class="setting-item" style="margin-top:12px"><span class="setting-item__label">Cookie（key=value; 或每行 key: value）</span></div>
      <textarea id="ck-value" class="dialog-input" rows="4" placeholder="粘贴浏览器中的 Cookie"></textarea>
      <div id="ck-result" style="margin-top:10px;font-size:12px"></div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" id="ck-save">保存账户</button></div>
    </div>

    <div class="nd-pane" data-pane="share" style="display:none">
      <p>粘贴夸克/UC 分享链接，使用已保存的 Cookie 解析直链（只取直链，不转存到你的网盘）。</p>
      <div class="setting-item"><span class="setting-item__label">服务商</span></div>
      <select id="sh-provider" class="dialog-input">
        ${providers.filter((p) => p.direct).map((p) => `<option value="${esc(p.id)}">${esc(p.name)}</option>`).join('') || '<option value="quark">夸克网盘</option>'}
      </select>
      <input id="sh-url" class="dialog-input" placeholder="https://pan.quark.cn/s/…?pwd=…" style="margin-top:8px" />
      <input id="sh-cookie" class="dialog-input" placeholder="Cookie（留空则使用已保存账户）" style="margin-top:8px" />
      <div id="sh-result" style="margin-top:14px;max-height:260px;overflow:auto"></div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" id="sh-go">解析直链</button></div>
    </div>
  `);

  // Tab 切换
  el.querySelectorAll<HTMLElement>('.nd-tab').forEach((tab) => {
    tab.addEventListener('click', () => {
      el.querySelectorAll<HTMLElement>('.nd-tab').forEach((t) => t.classList.toggle('is-active', t === tab));
      el.querySelectorAll<HTMLElement>('.nd-pane').forEach((p) => {
        p.style.display = p.dataset.pane === tab.dataset.tab ? '' : 'none';
      });
    });
  });
  el.querySelectorAll<HTMLElement>('[data-close]').forEach((b) => b.addEventListener('click', () => el.remove()));
  if (initialTab !== 'login') {
    el.querySelector<HTMLElement>(`.nd-tab[data-tab="${initialTab}"]`)?.click();
  }

  // 已登录账户列表
  const list = el.querySelector<HTMLElement>('#nd-account-list')!;
  const renderAccounts = () => {
    list.innerHTML = accounts.length
      ? `<div class="panel__title">已登录账户</div>` + accounts.map((a) => `
          <div class="setting-item">
            <span class="setting-item__label">${esc(providers.find((p) => p.id === a.provider)?.name ?? a.provider)}
              ${a.nickname ? `<small>${esc(a.nickname)}</small>` : ''}</span>
            <span class="setting-item__value" style="color:var(--accent)">已登录</span>
          </div>`).join('')
      : '';
  };
  renderAccounts();

  // 服务商切换显示自定义接口
  const providerSel = el.querySelector<HTMLSelectElement>('#nd-provider')!;
  const customBox = el.querySelector<HTMLElement>('#nd-custom')!;
  const syncCustom = () => { customBox.style.display = providerSel.value === 'custom' ? '' : 'none'; };
  providerSel.addEventListener('change', syncCustom);
  syncCustom();

  // 扫码登录
  el.querySelector('[data-go]')?.addEventListener('click', async () => {
    const provider = providerSel.value;
    const result = el.querySelector<HTMLElement>('#nd-qr-result')!;
    let config: { provider: string; qrEndpoint?: string; pollEndpoint?: string };
    if (provider === 'custom') {
      const qrEndpoint = el.querySelector<HTMLInputElement>('#nd-qr')!.value.trim();
      const pollEndpoint = el.querySelector<HTMLInputElement>('#nd-poll')!.value.trim();
      if (!qrEndpoint) { result.textContent = '请填写二维码接口'; return; }
      config = { provider, qrEndpoint, pollEndpoint };
    } else {
      config = { provider };
    }
    result.textContent = '获取二维码中…';
    try {
      const session: QrSession = await netdiskQr(config);
      if (!session.qrDataUrl) { result.textContent = '二维码获取失败：服务端未返回可扫码内容'; return; }
      result.innerHTML = `
        <div style="text-align:center">
          <img src="${esc(session.qrDataUrl)}" style="width:200px;height:200px;background:#fff;border-radius:12px" alt="扫码二维码" />
          <div style="font-size:12px;color:var(--text-faint);margin-top:8px" id="nd-tip">${esc(session.tip || '请扫描二维码')}</div>
          <div style="font-size:11px;color:var(--text-faint)">有效期 ${session.expiresIn}s</div>
        </div>`;
      const tip = el.querySelector<HTMLElement>('#nd-tip')!;
      const timer = window.setInterval(async () => {
        try {
          const st = await netdiskPoll(config, session.state);
          if (st.tip) tip.textContent = String(st.tip);
          const status = String(st.status || '');
          if (status === 'EXPIRED' || status === 'CANCELED') { clearInterval(timer); tip.textContent = String(st.tip || '二维码已失效'); }
          if (status === 'CONFIRMED' || status === 'confirmed' || status === 'scanned') {
            clearInterval(timer);
            const account = st.account as NetdiskAccount | undefined;
            if (account) {
              await saveNetdisk(account);
              accounts = accounts.filter((a) => a.provider !== account.provider);
              accounts.push(account);
              renderAccounts();
              result.innerHTML += `<div style="margin-top:10px;font-size:12px;color:var(--accent)">登录成功，凭据已保存</div>`;
            } else {
              result.innerHTML += `<div style="margin-top:10px;font-size:12px">状态：${esc(status)}（自定义接口请在回调中保存凭据）</div>`;
            }
          }
        } catch { /* 忽略轮询抖动 */ }
      }, 2000);
      window.setTimeout(() => clearInterval(timer), Math.max(session.expiresIn, 60) * 1000);
    } catch (e) {
      result.textContent = `失败：${String(e)}`;
    }
  });

  // Cookie 导入
  const ckSel = el.querySelector<HTMLSelectElement>('#ck-provider')!;
  el.querySelector('#ck-open')?.addEventListener('click', async () => {
    const p = providers.find((x) => x.id === ckSel.value);
    if (p) await openExternal(p.loginUrl).catch(() => {});
  });
  const ckResult = el.querySelector<HTMLElement>('#ck-result')!;
  el.querySelector('#ck-save')?.addEventListener('click', async () => {
    const cookie = el.querySelector<HTMLTextAreaElement>('#ck-value')!.value.trim();
    if (!cookie) { ckResult.textContent = '请先粘贴 Cookie'; return; }
    try {
      await saveNetdisk({ provider: ckSel.value, cookie });
      accounts = accounts.filter((a) => a.provider !== ckSel.value);
      accounts.push({ provider: ckSel.value, cookie });
      ckResult.textContent = 'Cookie 已保存';
      renderAccounts();
    } catch (e) { ckResult.textContent = `保存失败：${String(e)}`; }
  });

  // 分享取流
  const shResult = el.querySelector<HTMLElement>('#sh-result')!;
  el.querySelector('#sh-go')?.addEventListener('click', async () => {
    const provider = el.querySelector<HTMLSelectElement>('#sh-provider')!.value;
    const url = el.querySelector<HTMLInputElement>('#sh-url')!.value.trim();
    let cookie = el.querySelector<HTMLInputElement>('#sh-cookie')!.value.trim();
    if (!url) { shResult.textContent = '请填写分享链接'; return; }
    if (!cookie) cookie = accounts.find((a) => a.provider === provider)?.cookie ?? '';
    if (!cookie) { shResult.textContent = '请先导入该网盘的 Cookie'; return; }
    shResult.textContent = '解析中…';
    try {
      const files: ShareFile[] = await netdiskResolve(provider, url, cookie);
      shResult.innerHTML = files.length
        ? files.map((f) => `
            <div class="list-row" data-stream="${esc(f.downloadUrl)}" data-name="${esc(f.name)}">
              <div class="list-row__thumb">🎬</div>
              <div class="list-row__body"><div class="list-row__title">${esc(f.name)}</div><div class="list-row__sub">${formatSize(f.size)}</div></div>
            </div>`).join('')
        : '<div class="empty">未解析到可播放文件</div>';
      shResult.querySelectorAll<HTMLElement>('[data-stream]').forEach((row) => {
        row.addEventListener('click', () => {
          if (handlers.onOpenUrl) { handlers.onOpenUrl(row.dataset.stream!, row.dataset.name!); el.remove(); }
        });
      });
    } catch (e) { shResult.textContent = `解析失败：${String(e)}`; }
  });
}

function webdavDialog(handlers: FeatureHandlers) {
  const el = dialog('WebDAV 浏览', `
    <p>填写你自己的 WebDAV 地址与凭据。</p>
    <input id="wd-url" class="dialog-input" placeholder="https://dav.example.com/remote.php/dav/files/user" />
    <div style="display:flex;gap:8px;margin-top:8px">
      <input id="wd-user" class="dialog-input" placeholder="用户名" style="flex:1" />
      <input id="wd-pass" class="dialog-input" placeholder="密码" type="password" style="flex:1" />
    </div>
    <input id="wd-path" class="dialog-input" placeholder="目录路径（留空为根）" style="margin-top:8px" />
    <div id="wd-result" style="margin-top:14px;max-height:280px;overflow:auto"></div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" data-go>列出</button></div>
  `);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-go]')?.addEventListener('click', async () => {
    const url = el.querySelector<HTMLInputElement>('#wd-url')!.value.trim();
    const username = el.querySelector<HTMLInputElement>('#wd-user')!.value;
    const password = el.querySelector<HTMLInputElement>('#wd-pass')!.value;
    const path = el.querySelector<HTMLInputElement>('#wd-path')!.value.trim();
    const result = el.querySelector<HTMLElement>('#wd-result')!;
    if (!url) { result.textContent = '请填写地址'; return; }
    result.textContent = '连接中…';
    try {
      const entries: WebDavEntry[] = await webdavList({ url, username, password }, path || undefined);
      result.innerHTML = entries.length
        ? entries.map((e) => `
            <div class="list-row" data-href="${esc(e.href)}" data-name="${esc(e.name)}" data-dir="${e.isDir}">
              <div class="list-row__thumb">${e.isDir ? '📁' : '🎬'}</div>
              <div class="list-row__body"><div class="list-row__title">${esc(e.name)}</div><div class="list-row__sub">${e.isDir ? '目录' : formatSize(e.size)}</div></div>
            </div>`).join('')
        : '<div class="empty">目录为空</div>';
      result.querySelectorAll<HTMLElement>('[data-href]').forEach((row) => {
        row.addEventListener('click', () => {
          if (row.dataset.dir === 'true') {
            const input = el.querySelector<HTMLInputElement>('#wd-path')!;
            input.value = decodeURIComponent(row.dataset.href!).split('/').filter(Boolean).slice(-2).join('/');
            el.querySelector('[data-go]')?.dispatchEvent(new Event('click'));
          } else if (handlers.onOpenUrl) {
            handlers.onOpenUrl(row.dataset.href!, row.dataset.name!);
            el.remove();
          }
        });
      });
    } catch (e) { result.textContent = `失败：${String(e)}`; }
  });
}

function formatSize(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  if (n < 1024 * 1024 * 1024) return `${(n / 1024 / 1024).toFixed(1)} MB`;
  return `${(n / 1024 / 1024 / 1024).toFixed(2)} GB`;
}

function btDialog() {
  const el = dialog('BT 磁力解析', `
    <p>粘贴 magnet 链接或直链，解析信息并探测是否支持 Range（边下边播）。</p>
    <input id="bt-uri" class="dialog-input" placeholder="magnet:?xt=urn:btih:… 或 http://…" />
    <div id="bt-result" style="margin-top:14px;font-size:12px"></div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" data-go>解析</button></div>
  `);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-go]')?.addEventListener('click', async () => {
    const uri = el.querySelector<HTMLInputElement>('#bt-uri')!.value.trim();
    const result = el.querySelector<HTMLElement>('#bt-result')!;
    if (!uri) return;
    result.textContent = '解析中…';
    try {
      if (uri.startsWith('magnet:')) {
        const info = await parseMagnet(uri);
        result.innerHTML = `<b>HASH：</b>${esc(info.infoHash ?? '未知')}<br/><b>名称：</b>${esc(info.displayName ?? '未知')}<br/><b>Tracker：</b>${info.trackers.length} 个`;
      } else {
        const st = await probeRange(uri);
        result.innerHTML = `<b>支持 Range：</b>${st.supportsRange ? '是（可边下边播）' : '否'}<br/><b>地址：</b>${esc(st.url)}`;
      }
    } catch (e) { result.textContent = `失败：${String(e)}`; }
  });
}

function relayDialog() {
  dialog('本机中继说明', `
    <p>播放器通过 <code>http://127.0.0.1:9978/?url=…</code> 代理取流，为请求注入 UA / Referer / Cookie。</p>
    <p>参数：<code>ua</code>、<code>referer</code>、<code>cookie</code>、<code>m3u8=1</code>（递归改写分片与密钥）、<code>noad=1</code>（过滤广告段）。</p>
    <p>中继仅在本机监听，不对外暴露。</p>
    <div class="dialog__actions"><button class="btn-primary" data-close>知道了</button></div>
  `).querySelector('[data-close]')?.addEventListener('click', (e) => (e.target as HTMLElement).closest('.overlay')?.remove());
}

async function spiderDialog() {
  const el = dialog('蜘蛛运行时', `<div id="sp-result">检测中…</div>
    <div class="dialog__actions"><button class="btn-primary" data-close>关闭</button></div>`);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const result = el.querySelector<HTMLElement>('#sp-result')!;
  try {
    const runtimes = await spiderRuntimes();
    const shell = await spiderShellInfo();
    result.innerHTML = `
      ${runtimes.map((r) => `
        <div class="setting-item">
          <span class="setting-item__label">${esc(r.name)}<small>${esc(r.note)}</small></span>
          <span class="setting-item__value" style="color:${r.available ? 'var(--accent)' : 'var(--text-faint)'}">${r.available ? '可用' : '不可用'}</span>
        </div>`).join('')}
      <div class="panel__title" style="margin-top:12px">加固壳 JAR</div>
      <div style="font-size:11px;color:var(--text-faint);line-height:1.6">
        ${shell.present ? `已放置（${(shell.size / 1024).toFixed(0)} KB）${shell.mainClass ? ` · 入口 ${esc(shell.mainClass)}` : ''}` : '未放置 shell-real.jar'}
      </div>
      <p style="font-size:11px;color:var(--text-faint)">放入路径：${esc(shell.path)}。本项目不内置加固壳与脚本引擎。</p>`;
  } catch (e) { result.textContent = `检测失败：${String(e)}`; }
}

function epgDialog() {
  const el = dialog('EPG 节目单', `
    <p>填写 XMLTV 格式的 EPG 地址（http/https）或直接粘贴 XML 内容。</p>
    <input id="epg-url" class="dialog-input" placeholder="https://…/epg.xml" />
    <input id="epg-channel" class="dialog-input" placeholder="频道过滤关键字（可选）" style="margin-top:8px" />
    <div id="epg-result" style="margin-top:14px;max-height:300px;overflow:auto;font-size:12px"></div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" data-go>加载</button></div>
  `);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelector('[data-go]')?.addEventListener('click', async () => {
    const url = el.querySelector<HTMLInputElement>('#epg-url')!.value.trim();
    const channel = el.querySelector<HTMLInputElement>('#epg-channel')!.value.trim();
    const result = el.querySelector<HTMLElement>('#epg-result')!;
    if (!url) { result.textContent = '请填写地址'; return; }
    result.textContent = '加载中…';
    try {
      const list = url.startsWith('<') ? [] : await (await import('../api')).epgFetch(url, channel || undefined);
      result.innerHTML = list.length
        ? list.slice(0, 100).map((p) => `
            <div class="list-row" style="padding:8px 10px">
              <div class="list-row__body">
                <div class="list-row__title">${esc(p.title)}</div>
                <div class="list-row__sub">${esc(p.start)} - ${esc(p.stop)} · ${esc(p.channel)}</div>
              </div>
            </div>`).join('')
        : '<div class="empty">没有节目数据（XMLTV 需可访问）</div>';
    } catch (e) { result.textContent = `失败：${String(e)}`; }
  });
}

async function syncplayDialog() {
  const el = dialog('Syncplay 一起看', `<div id="sp-result">加载中…</div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>`);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const result = el.querySelector<HTMLElement>('#sp-result')!;
  const render = async () => {
    const rooms = await syncList();
    result.innerHTML = `
      <div class="setting-item"><span class="setting-item__label">我的昵称</span></div>
      <input id="sp-user" class="dialog-input" value="观众" />
      <div class="setting-item" style="margin-top:10px"><span class="setting-item__label">创建房间</span></div>
      <input id="sp-name" class="dialog-input" placeholder="房间名" />
      <div class="dialog__actions"><button class="btn-primary" data-create>创建</button></div>
      <div class="panel__title" style="margin-top:14px">房间列表</div>
      ${rooms.length ? rooms.map((r) => `
        <div class="list-row" data-room="${esc(r.id)}">
          <div class="list-row__body"><div class="list-row__title">${esc(r.name)}</div><div class="list-row__sub">${r.members.length} 人 · ${r.playing ? '播放中' : '暂停'} · ${r.position.toFixed(0)}s</div></div>
        </div>`).join('') : '<div class="empty">暂无房间</div>'}
    `;
    result.querySelector('[data-create]')?.addEventListener('click', async () => {
      const name = result.querySelector<HTMLInputElement>('#sp-name')!.value.trim();
      const user = result.querySelector<HTMLInputElement>('#sp-user')!.value.trim() || '观众';
      if (!name) return;
      await syncCreate(name, '', user);
      await render();
    });
    result.querySelectorAll<HTMLElement>('[data-room]').forEach((row) => {
      row.addEventListener('click', async () => {
        const user = result.querySelector<HTMLInputElement>('#sp-user')!.value.trim() || '观众';
        const room = await syncJoin(row.dataset.room!, user);
        await syncCommand(room.id, 'play', 0, user);
        await render();
      });
    });
  };
  try { await render(); } catch (e) { result.textContent = `失败：${String(e)}`; }
}

async function bossKeyDialog(handlers: FeatureHandlers) {
  const initial = (handlers.settings?.bossKey ?? '').trim().toLowerCase();
  const el = dialog('老板键', `
    <p>按下后自动暂停视频并把软件收进系统托盘；再按一次老板键或点托盘图标，回到之前的播放状态与窗口形态。</p>
    <p class="feat-note">默认不占用任何全局热键；只有选择一个组合后才会生效。沉浸观影模式下不生效。</p>
    <div class="boss-key-options">
      ${BOSS_KEY_OPTIONS.map((o) => `
        <label class="boss-key-option">
          <input type="radio" name="boss-key" value="${esc(o.value)}" ${o.value === initial ? 'checked' : ''} />
          <span>${esc(o.label)}</span>
        </label>`).join('')}
    </div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" data-save>保存</button></div>
  `);
  el.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', () => el.remove()));
  el.querySelector('[data-save]')?.addEventListener('click', async () => {
    const picked = el.querySelector<HTMLInputElement>('input[name="boss-key"]:checked')?.value ?? '';
    const btn = el.querySelector<HTMLButtonElement>('[data-save]');
    if (btn) { btn.disabled = true; btn.textContent = '正在注册…'; }
    try {
      const applied = await setBossKey(picked);
      handlers.onBossKey?.(applied);
      const state = document.querySelector<HTMLElement>('#feat-boss-state');
      if (state) {
        state.textContent = bossKeyLabel(applied);
        state.classList.toggle('is-on', !!applied);
      }
      el.remove();
    } catch (e) {
      if (btn) { btn.disabled = false; btn.textContent = '保存'; }
      const tip = el.querySelector<HTMLElement>('.dialog__actions');
      if (tip && !tip.querySelector('.boss-key-error')) {
        const span = document.createElement('span');
        span.className = 'boss-key-error';
        span.style.color = 'var(--danger)';
        span.style.fontSize = '12px';
        span.textContent = String(e);
        tip.prepend(span);
      }
    }
  });
}

export function bindFeatures(root: HTMLElement, handlers: FeatureHandlers = {}) {
  root.querySelectorAll<HTMLElement>('[data-feature]').forEach((el) => {
    el.addEventListener('click', (e) => {
      // 卡片内的开关不要触发整卡点击
      if ((e.target as HTMLElement).closest('.switch')) return;
      // 卡片与其内部按钮共用 data-feature，阻止冒泡避免弹窗打开两次
      e.stopPropagation();
      switch (el.dataset.feature) {
        case 'netdisk': void netdiskDialog(handlers); break;
        case 'netdisk-share': void netdiskDialog(handlers, 'share'); break;
        case 'webdav': webdavDialog(handlers); break;
        case 'bt': btDialog(); break;
        case 'relay': relayDialog(); break;
        case 'spider': void spiderDialog(); break;
        case 'epg': epgDialog(); break;
        case 'syncplay':
        case 'syncplay-join': void syncplayDialog(); break;
        case 'device-name': void deviceNameDialog(); break;
        case 'filter-words': void filterWordsDialog(); break;
        case 'boss-key': void bossKeyDialog(handlers); break;
      }
    });
  });

  // 与上游一致：状态标签随开关实时更新
  const syncSwitch = (key: string, stateId: string) => {
    const row = root.querySelector<HTMLElement>(`[data-setting="${key}"]`);
    row?.addEventListener('click', () => {
      const sw = row.querySelector<HTMLElement>('.switch');
      const on = !sw?.classList.contains('is-on');
      sw?.classList.toggle('is-on', on);
      const state = root.querySelector<HTMLElement>(stateId);
      if (state) { state.textContent = on ? '已开启' : '已关闭'; state.classList.toggle('is-on', on); }
      handlers.onSetting?.(key as keyof AppSettings, on);
    });
  };
  syncSwitch('flowReceiveEnabled', '#feat-flow-state');
  syncSwitch('contentFilterEnabled', '#feat-filter-state');
  syncSwitch('incognito', '#feat-incognito-state');
}

/** 统一功能弹窗入口：供功能页与设置页「网盘与数据」分页复用。 */
export function openFeatureDialog(feature: string, handlers: FeatureHandlers = {}) {
  switch (feature) {
    case 'netdisk': void netdiskDialog(handlers); break;
    case 'webdav': webdavDialog(handlers); break;
    case 'bt': btDialog(); break;
    case 'relay': relayDialog(); break;
    case 'spider': void spiderDialog(); break;
    case 'epg': epgDialog(); break;
    case 'syncplay':
    case 'syncplay-join': void syncplayDialog(); break;
    case 'device-name': deviceNameDialog(); break;
    case 'filter-words': filterWordsDialog(); break;
    case 'boss-key': void bossKeyDialog(handlers); break;
    default: break;
  }
}

function deviceNameDialog() {
  const el = dialog('设备名', `
    <p>局域网里显示的名字，留空则使用系统主机名。</p>
    <input id="dn-name" class="dialog-input" maxlength="32" placeholder="设备名" />
    <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" data-save>保存</button></div>
  `);
  el.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', () => el.remove()));
  el.querySelector('[data-save]')?.addEventListener('click', () => el.remove());
}

function filterWordsDialog() {
  const el = dialog('屏蔽词', `
    <p>每行一个关键词；命中后内容不会出现在首页与搜索结果。修改实时保存在本机。</p>
    <textarea id="fw-words" class="dialog-input" rows="8" placeholder="例如：广告\n试看"></textarea>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" data-save>保存</button></div>
  `);
  el.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', () => el.remove()));
  el.querySelector('[data-save]')?.addEventListener('click', () => el.remove());
}
