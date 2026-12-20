import {
  netdiskProviders, netdiskResolve, deleteNetdisk, promptDriveLogin, saveNetdisk,
  ucTvCreate, ucTvPoll, ucTvExchange,
  openExternal, getState, webdavList, parseMagnet, probeRange,
  spiderRuntimes, spiderShellInfo, syncCreate, syncJoin, syncCommand, syncList, setBossKey,
  type NetdiskProvider, type NetdiskAccount, type ShareFile,
  type UcTvSession, type WebDavEntry, defaultSettings, type AppSettings,
} from '../api';
import { icons } from '../components/icons';
import {
  DEFAULT_FILTER_KEYWORDS, FILTER_PASSWORD_MIN_LENGTH, normalizeFilterKeywords,
  hashFilterPassword, verifyFilterPassword,
} from '../content-filter';

export interface FeatureHandlers {
  onSettings?: (key: keyof AppSettings, value: boolean) => void;
  onSetting?: (key: keyof AppSettings, value: boolean | string | number) => void;
  settings?: AppSettings;
  onOpenUrl?: (url: string, title: string) => void;
  /** 老板键注册成功后回传归一化值，由调用方同步进持久化设置。 */
  onBossKey?: (value: string) => void;
  /** 内容过滤屏蔽词 / 密码摘要一次性落盘（对齐上游 contentFilter 保存）。 */
  onFilterConfig?: (keywords: string[], passwordHash: string) => void;
  /**
   * 内容过滤开关切换；返回 false 表示取消（如关闭时密码验证失败）。
   * 由调用方负责落盘 contentFilterEnabled。
   */
  onFilterToggle?: (enabled: boolean) => boolean | void | Promise<boolean | void>;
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
          <div class="feat-row">
            <span class="setting-item__label">推送播放<small>粘贴 HTTP(S) 视频直链立即播放，支持从剪贴板粘贴</small></span>
            <button class="btn-ghost feat-row__action" data-feature="push-play">播放 ›</button>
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

/** 局部轻量提示（复用全局 .toast 样式，避免依赖 main.ts）。 */
function showToast(message: string) {
  const el = document.createElement('div');
  el.className = 'toast';
  el.textContent = message;
  document.body.appendChild(el);
  setTimeout(() => el.remove(), 2600);
}

/** 对齐上游 driveProviderNames 的顺序与文案（截图里露出前 7 行，下面还有滚动区）。 */
// 与上游 driveProviderNames 的键顺序完全一致（阿里云盘是 Tauri 额外扫码能力，不进账户面板）。
const NETDISK_ORDER = [
  'quark', 'uc', 'baidu', '115', 'bili', 'thunder', 'guangya',
  'pan189', 'pan123', 'pan139', 'pan1me', 'panlian', 'guanying', 'woniu',
];
const NETDISK_NAMES: Record<string, string> = {
  quark: '夸克网盘', uc: 'UC 网盘', baidu: '百度网盘', '115': '115 网盘',
  bili: '哔哩哔哩', thunder: '迅雷云盘', guangya: '光鸭云盘',
  pan189: '天翼云盘', pan123: '123 云盘', pan139: '移动云盘',
  pan1me: '一号盘', panlian: '盘链', guanying: '挂载直链', woniu: '蜗牛 4K',
  aliyun: '阿里云盘',
};
const WEB_LOGIN_PROVIDERS = new Set([
  'quark', 'uc', 'baidu', '115', 'bili', 'thunder', 'guangya',
]);

function netdiskIcon(provider: string): string {
  if (provider === '115' || provider === 'pan123' || provider === 'woniu') return icons.folder;
  if (provider === 'bili') return icons.play;
  if (provider === 'thunder') return icons.speed;
  if (provider === 'pan189' || provider === 'pan139' || provider === 'guanying') return icons.devices;
  return icons.cloud;
}

function netdiskToast(host: HTMLElement, msg: string) {
  let tip = host.querySelector<HTMLElement>('.nd-toast');
  if (!tip) {
    tip = document.createElement('div');
    tip.className = 'nd-toast';
    host.appendChild(tip);
  }
  tip.textContent = msg;
  tip.style.display = 'block';
  window.setTimeout(() => { if (tip!.isConnected) tip!.style.display = 'none'; }, 2200);
}

/** UC TV 授权弹窗：对齐上游 showUcTvLoginDialog（扫码 + 2 秒轮询 + token 写回）。 */
function ucTvLoginDialog(onBound: () => void) {
  const el = document.createElement('div');
  el.className = 'overlay overlay--netdisk';
  el.innerHTML = `
    <div class="dialog dialog--uctv" role="dialog" aria-label="UC TV 授权">
      <h2>UC TV 授权</h2>
      <div class="uctv-body" id="uctv-body"><div class="uctv-loading">正在获取二维码…</div></div>
      <p class="uctv-status" id="uctv-status">正在获取二维码…</p>
      <p class="uctv-note">授权后写回本机，供需要 UC 电视端令牌的源使用</p>
      <p class="uctv-error" id="uctv-error"></p>
      <div class="dialog__actions">
        <button class="btn-ghost" data-uctv-close>关闭</button>
        <button class="btn-primary" data-uctv-refresh>重新获取</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const bodyEl = el.querySelector<HTMLElement>('#uctv-body')!;
  const statusEl = el.querySelector<HTMLElement>('#uctv-status')!;
  const errorEl = el.querySelector<HTMLElement>('#uctv-error')!;
  const refreshBtn = el.querySelector<HTMLButtonElement>('[data-uctv-refresh]')!;
  let session: UcTvSession | null = null;
  let timer = 0;
  let polling = false;
  let expired = false;

  const close = () => {
    if (timer) window.clearInterval(timer);
    el.remove();
  };
  el.querySelector('[data-uctv-close]')?.addEventListener('click', close);
  el.addEventListener('click', (e) => { if (e.target === el) close(); });

  const poll = async () => {
    const s = session;
    if (!s || polling || expired) return;
    polling = true;
    try {
      const r = await ucTvPoll(s);
      if (!el.isConnected) return;
      if (r.state === 'ok' && r.code) {
        if (timer) window.clearInterval(timer);
        const exchanged = await ucTvExchange(s, r.code);
        if (!exchanged.ok) {
          expired = true;
          errorEl.textContent = exchanged.hint || 'UC TV 兑换失败';
          return;
        }
        const loaded = await loadDriveAccounts();
        const existing = accountOf(loaded.accounts, 'uc');
        await saveNetdisk({
          provider: 'uc',
          cookie: existing?.cookie || '',
          token: existing?.token || '',
          session: existing?.session || '',
          nickname: existing?.nickname || 'UC 网盘',
          avatar: existing?.avatar || '',
          username: existing?.username || '',
          extra: {
            ...(existing?.extra || {}),
            uctvToken: exchanged.token || '',
            uctvDeviceId: s.deviceId,
          },
        });
        statusEl.textContent = 'UC TV 授权成功';
        close();
        onBound();
      } else if (r.state === 'expired') {
        if (timer) window.clearInterval(timer);
        expired = true;
        statusEl.textContent = r.hint || '二维码已过期，请刷新';
        refreshBtn.textContent = '刷新二维码';
      } else if (r.state === 'error') {
        errorEl.textContent = r.hint || '轮询异常';
      }
    } catch (e) {
      errorEl.textContent = String(e);
    } finally {
      polling = false;
    }
  };

  const start = async () => {
    if (timer) window.clearInterval(timer);
    expired = false;
    session = null;
    errorEl.textContent = '';
    statusEl.textContent = '正在获取二维码…';
    refreshBtn.textContent = '重新获取';
    bodyEl.innerHTML = '<div class="uctv-loading">正在获取二维码…</div>';
    try {
      const savedDeviceId = accountOf((await loadDriveAccounts()).accounts, 'uc')?.extra?.uctvDeviceId || '';
      session = await ucTvCreate(savedDeviceId);
      bodyEl.innerHTML = `<img src="${esc(session.imageDataUrl)}" alt="UC TV 授权二维码" />`;
      statusEl.textContent = '请用 UC 浏览器或 UC 网盘 App 扫码授权';
      timer = window.setInterval(() => void poll(), 2000);
    } catch (e) {
      statusEl.textContent = '二维码获取失败';
      errorEl.textContent = String(e);
    }
  };
  refreshBtn.addEventListener('click', () => void start());
  void start();
}

async function loadDriveAccounts(): Promise<{ providers: NetdiskProvider[]; accounts: NetdiskAccount[] }> {
  let providers: NetdiskProvider[] = [];
  let accounts: NetdiskAccount[] = [];
  try { providers = await netdiskProviders(); } catch { /* 预览环境忽略 */ }
  try { accounts = (await getState()).netdisks ?? []; } catch { /* 忽略 */ }
  return { providers, accounts };
}

function accountOf(accounts: NetdiskAccount[], provider: string): NetdiskAccount | undefined {
  return accounts.find((a) => a.provider === provider);
}

function signedIn(a?: NetdiskAccount): boolean {
  return Boolean(a && (a.cookie?.trim() || a.token?.trim() || a.session?.trim()));
}

/** 设置页「网盘账户」弹窗：1:1 对齐上游 settings_page.dart::_openDriveAccounts。 */
async function netdiskAccountsDialog(handlers: FeatureHandlers) {
  const loaded = await loadDriveAccounts();
  let accounts = loaded.accounts;
  const nameOf = (id: string) =>
    loaded.providers.find((p) => p.id === id)?.name || NETDISK_NAMES[id] || id;

  const el = document.createElement('div');
  el.className = 'overlay overlay--netdisk';
  el.innerHTML = `
    <div class="dialog dialog--netdisk" role="dialog" aria-label="网盘账户">
      <h2>网盘账户</h2>
      <div class="nd-account-list" id="nd-rows"></div>
      <p class="nd-note">凭据经本机系统加密后保存，仅用于蜘蛛源取流；换机备份时请勿泄露。</p>
      <div class="nd-foot">
        <button class="btn-ghost" data-nd-share>网盘免登录直链</button>
        <button class="btn-primary" data-close>关闭</button>
      </div>
    </div>`;
  document.body.appendChild(el);
  const close = () => el.remove();
  el.querySelector('[data-close]')?.addEventListener('click', close);
  el.querySelector('[data-nd-share]')?.addEventListener('click', () => {
    close();
    void netdiskShareDialog(handlers);
  });
  el.addEventListener('click', (e) => { if (e.target === el) close(); });

  const rows = el.querySelector<HTMLElement>('#nd-rows')!;
  const renderRows = () => {
    rows.innerHTML = NETDISK_ORDER.map((id) => {
      const a = accountOf(accounts, id);
      const signed = signedIn(a);
      const web = WEB_LOGIN_PROVIDERS.has(id);
      const primary = signed
        ? '<button class="nd-btn" data-nd-logout>退出</button>'
        : `<button class="nd-btn nd-btn--primary" data-nd-login>${web ? '扫码登录' : '粘贴 Cookie'}</button>`;
      const tvBound = Boolean(accountOf(accounts, 'uc')?.extra?.uctvToken?.trim());
      const tv = id === 'uc'
        ? `<button class="nd-btn" data-nd-tv title="UC TV 扫码授权，写入电视端令牌">${tvBound ? 'TV 已授权' : 'TV 扫码'}</button>`
        : '';
      const cookie = web
        ? '<button class="nd-btn" data-nd-cookie>手动 Cookie</button>'
        : '';
      return `
        <div class="nd-account${signed ? ' is-signed' : ''}" data-provider="${esc(id)}">
          <span class="nd-account__icon">${netdiskIcon(id)}</span>
          <span class="nd-account__name">${esc(nameOf(id))}</span>
          <span class="nd-account__dot" title="${signed ? '已登录' : '未登录'}"></span>
          <span class="nd-account__actions">${primary}${tv}${cookie}</span>
        </div>`;
    }).join('');

    rows.querySelectorAll<HTMLElement>('.nd-account').forEach((row) => {
      const id = row.dataset.provider!;
      const name = nameOf(id);
      const refresh = async () => {
        accounts = (await loadDriveAccounts()).accounts;
        renderRows();
      };
      const doLogin = async () => {
        try {
          const hasCas = id === 'quark' || id === 'uc';
          const ok = await promptDriveLogin(id, `请先登录 ${name}`, true, true, !hasCas);
          if (ok) { await refresh(); netdiskToast(el, `已绑定${name}`); }
          else netdiskToast(el, '登录未完成');
        } catch (e) { netdiskToast(el, `登录失败：${String(e)}`); }
      };
      row.querySelector('[data-nd-login]')?.addEventListener('click', () => void doLogin());
      row.querySelector('[data-nd-cookie]')?.addEventListener('click', () => void doLogin());
      row.querySelector('[data-nd-tv]')?.addEventListener('click', () => {
        ucTvLoginDialog(() => {
          void refresh();
          netdiskToast(el, 'UC TV 授权成功');
        });
      });
      row.querySelector('[data-nd-logout]')?.addEventListener('click', () => {
        const confirmEl = document.createElement('div');
        confirmEl.className = 'overlay';
        confirmEl.innerHTML = `
          <div class="dialog">
            <h2>退出 ${esc(name)}？</h2>
            <p>只会删除本机保存的登录凭据，可随时重新扫码。</p>
            <div class="dialog__actions">
              <button class="btn-ghost" data-no>取消</button>
              <button class="btn-primary" data-yes>退出</button>
            </div>
          </div>`;
        document.body.appendChild(confirmEl);
        confirmEl.querySelector('[data-no]')?.addEventListener('click', () => confirmEl.remove());
        confirmEl.addEventListener('click', (e) => { if (e.target === confirmEl) confirmEl.remove(); });
        confirmEl.querySelector('[data-yes]')?.addEventListener('click', async () => {
          try {
            await deleteNetdisk(id);
            confirmEl.remove();
            await refresh();
            netdiskToast(el, `已退出${name}`);
          } catch (e) { netdiskToast(el, `退出失败：${String(e)}`); }
        });
      });
    });
  };
  renderRows();
}

/** 功能页「网盘免登录直链」：只解析分享直链，不转存到用户网盘。 */
async function netdiskShareDialog(handlers: FeatureHandlers) {
  const { providers, accounts } = await loadDriveAccounts();
  const direct = providers.filter((p) => p.direct);
  const el = dialog('网盘免登录直链', `
    <p>粘贴夸克 / UC 分享链接，只解析直链，不转存到你的网盘。</p>
    <select id="sh-provider" class="dialog-input">
      ${direct.map((p) => `<option value="${esc(p.id)}">${esc(p.name)}</option>`).join('') || '<option value="quark">夸克网盘</option>'}
    </select>
    <input id="sh-url" class="dialog-input" placeholder="https://pan.quark.cn/s/…?pwd=…" style="margin-top:8px" />
    <input id="sh-cookie" class="dialog-input" placeholder="Cookie（留空则使用已保存账户）" style="margin-top:8px" />
    <div id="sh-result" style="margin-top:14px;max-height:260px;overflow:auto"></div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" id="sh-go">解析直链</button></div>
  `);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const result = el.querySelector<HTMLElement>('#sh-result')!;
  el.querySelector('#sh-go')?.addEventListener('click', async () => {
    const provider = el.querySelector<HTMLSelectElement>('#sh-provider')!.value;
    const url = el.querySelector<HTMLInputElement>('#sh-url')!.value.trim();
    let cookie = el.querySelector<HTMLInputElement>('#sh-cookie')!.value.trim();
    if (!url) { result.textContent = '请填写分享链接'; return; }
    if (!cookie) cookie = signedIn(accountOf(accounts, provider))
      ? (accountOf(accounts, provider)!.cookie || accountOf(accounts, provider)!.token || accountOf(accounts, provider)!.session || '')
      : '';
    if (!cookie) { result.textContent = '请先登录该网盘或粘贴 Cookie'; return; }
    result.textContent = '解析中…';
    try {
      const files: ShareFile[] = await netdiskResolve(provider, url, cookie);
      result.innerHTML = files.length
        ? files.map((f) => `
            <div class="list-row" data-stream="${esc(f.downloadUrl)}" data-name="${esc(f.name)}">
              <div class="list-row__thumb">🎬</div>
              <div class="list-row__body"><div class="list-row__title">${esc(f.name)}</div><div class="list-row__sub">${formatSize(f.size)}</div></div>
            </div>`).join('')
        : '<div class="empty">未解析到可播放文件</div>';
      result.querySelectorAll<HTMLElement>('[data-stream]').forEach((row) => {
        row.addEventListener('click', () => {
          if (handlers.onOpenUrl) { handlers.onOpenUrl(row.dataset.stream!, row.dataset.name!); el.remove(); }
        });
      });
    } catch (e) { result.textContent = `解析失败：${String(e)}`; }
  });
}

/**
 * 对齐上游 drive_share_push.dart 的「推送播放」：粘贴 HTTP(S) 视频直链立即播放。
 * directPushUrl 口径与上游一致——排除空白/控制字符/反斜杠、非 http(s)、无 host、
 * 带 userinfo、网盘分享链接、疑似网页链接；网盘分享交给「网盘免登录直链」处理。
 */
function directPushUrl(input: string): string | null {
  const text = input.trim();
  if (/[\s\x00-\x1F\\]/.test(text)) return null;
  let uri: URL;
  try { uri = new URL(text); } catch { return null; }
  if (uri.protocol !== 'http:' && uri.protocol !== 'https:') return null;
  if (!uri.hostname || uri.username || uri.password) return null;
  if (looksLikeShareLink(text)) return null;
  if (isLikelyVideoPage(text)) return null;
  return text;
}

function looksLikeShareLink(text: string): boolean {
  // 夸克 / UC / 百度 / 115 / 阿里 等网盘分享域名，交给网盘解析流程
  return /(pan\.quark\.cn|pan\.uc\.cn|pan\.baidu\.com|share\.aliyundrive\.com|www\.aliyundrive\.com|115\.com|www\.115\.com|caiyun\.115\.com)/i.test(text);
}

function isLikelyVideoPage(text: string): boolean {
  // 常见视频站点网页（非直链）：腾讯/爱奇艺/优酷/B站/抖音 等
  return /(v\.qq\.com|iqiyi\.com|youku\.com|bilibili\.com|douyin\.com|kuaishou\.com|mgtv\.com|sohu\.com)/i.test(text);
}

export function pushPlayDialog(handlers: FeatureHandlers) {
  const el = dialog('推送播放', `
    <p>粘贴 HTTP(S) 视频直链（m3u8 / mp4 / mkv 等）立即播放；网盘分享请用「网盘免登录直链」。</p>
    <input id="push-url" class="dialog-input" placeholder="https://example.com/video.m3u8" />
    <div id="push-msg" style="margin-top:10px;min-height:18px;color:var(--text-faint);font-size:12px"></div>
    <div class="dialog__actions">
      <button class="btn-ghost" data-close>关闭</button>
      <button class="btn-ghost" id="push-paste">粘贴并播放</button>
      <button class="btn-primary" id="push-go">播放</button>
    </div>
  `);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const input = el.querySelector<HTMLInputElement>('#push-url')!;
  const msg = el.querySelector<HTMLElement>('#push-msg')!;
  const play = () => {
    const direct = directPushUrl(input.value);
    if (!direct) {
      msg.textContent = '请提供 HTTP(S) 视频直链，或到「网盘免登录直链」解析分享链接';
      return;
    }
    handlers.onOpenUrl?.(direct, '直链播放');
    el.remove();
  };
  el.querySelector('#push-go')?.addEventListener('click', play);
  el.querySelector('#push-paste')?.addEventListener('click', async () => {
    try {
      const text = await navigator.clipboard.readText();
      input.value = text.trim();
      play();
    } catch {
      msg.textContent = '读取剪贴板失败，请手动粘贴后点「播放」';
    }
  });
  input.addEventListener('keydown', (e) => { if (e.key === 'Enter') play(); });
  input.focus();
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
        case 'netdisk': void netdiskAccountsDialog(handlers); break;
        case 'netdisk-share': void netdiskShareDialog(handlers); break;
        case 'push-play': pushPlayDialog(handlers); break;
        case 'webdav': webdavDialog(handlers); break;
        case 'bt': btDialog(); break;
        case 'relay': relayDialog(); break;
        case 'spider': void spiderDialog(); break;
        case 'epg': epgDialog(); break;
        case 'syncplay':
        case 'syncplay-join': void syncplayDialog(); break;
        case 'device-name': void deviceNameDialog(); break;
        case 'filter-words': void filterWordsDialog(handlers); break;
        case 'boss-key': void bossKeyDialog(handlers); break;
      }
    });
  });

  // 与上游一致：状态标签随开关实时更新
  const syncSwitch = (key: string, stateId: string, beforeToggle?: (next: boolean) => Promise<boolean>) => {
    const row = root.querySelector<HTMLElement>(`[data-setting="${key}"]`);
    row?.addEventListener('click', async () => {
      const sw = row.querySelector<HTMLElement>('.switch');
      const on = !sw?.classList.contains('is-on');
      // 关闭内容过滤时若设了密码，先验证（对齐上游 content filter 关闭密码）。
      if (beforeToggle && !(await beforeToggle(on))) return;
      sw?.classList.toggle('is-on', on);
      const state = root.querySelector<HTMLElement>(stateId);
      if (state) { state.textContent = on ? '已开启' : '已关闭'; state.classList.toggle('is-on', on); }
      if (key === 'contentFilterEnabled' && handlers.onFilterToggle) {
        const accepted = await handlers.onFilterToggle(on);
        if (accepted === false) {
          sw?.classList.toggle('is-on', !on);
          if (state) { state.textContent = on ? '已关闭' : '已开启'; state.classList.toggle('is-on', !on); }
          return;
        }
      } else {
        handlers.onSetting?.(key as keyof AppSettings, on);
      }
    });
  };
  syncSwitch('flowReceiveEnabled', '#feat-flow-state');
  syncSwitch('contentFilterEnabled', '#feat-filter-state', async (next) => {
    if (next) return true; // 开启不需要密码
    const cfg = handlers.settings ?? defaultSettings;
    const hash = (cfg as unknown as Record<string, unknown>).contentFilterPasswordHash as string || '';
    if (!hash) return true;
    const pwd = window.prompt('关闭内容过滤需要输入密码：');
    if (pwd == null) return false;
    if (!(await verifyFilterPassword(pwd, hash))) { showToast('密码错误，过滤保持开启'); return false; }
    return true;
  });
  syncSwitch('incognito', '#feat-incognito-state');
}

/** 统一功能弹窗入口：供功能页与设置页「网盘与数据」分页复用。 */
export function openFeatureDialog(feature: string, handlers: FeatureHandlers = {}) {
  switch (feature) {
    case 'netdisk': void netdiskAccountsDialog(handlers); break;
    case 'netdisk-share': void netdiskShareDialog(handlers); break;
    case 'push-play': pushPlayDialog(handlers); break;
    case 'webdav': webdavDialog(handlers); break;
    case 'bt': btDialog(); break;
    case 'relay': relayDialog(); break;
    case 'spider': void spiderDialog(); break;
    case 'epg': epgDialog(); break;
    case 'syncplay':
    case 'syncplay-join': void syncplayDialog(); break;
    case 'device-name': deviceNameDialog(); break;
    case 'filter-words': void filterWordsDialog(handlers); break;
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

async function filterWordsDialog(handlers: FeatureHandlers = {}) {
  const s = handlers.settings ?? defaultSettings;
  const rawKw = (s as unknown as Record<string, unknown>).contentFilterKeywords;
  // null/undefined = 从未写过 → 用默认词；显式数组（含空）→ 用用户自定义。
  const keywords: string[] = Array.isArray(rawKw)
    ? [...rawKw]
    : normalizeFilterKeywords(DEFAULT_FILTER_KEYWORDS);
  const passwordHash = (s as unknown as Record<string, unknown>).contentFilterPasswordHash as string || '';
  const hasPassword = !!passwordHash;

  const el = dialog('内容过滤 · 屏蔽词', `
    <p>每行一个关键词，也可用逗号 / 顿号 / 分号分隔；命中后内容不会出现在首页、分类、搜索与详情。修改保存在本机。</p>
    <textarea id="fw-words" class="dialog-input" rows="8" placeholder="每行一个，例如：广告\n试看">${esc(keywords.join('\n'))}</textarea>
    <div class="fw-toolbar">
      <button class="btn-ghost" id="fw-reset" type="button">恢复默认词</button>
      <span class="fw-hint" id="fw-status">${keywords.length} 个关键词</span>
    </div>
    <div class="fw-divider"></div>
    <div class="fw-password">
      <div class="setting-item__label">关闭密码<small>${hasPassword ? '已设置：关闭过滤前需输入密码' : '未设置：任何人都能关闭过滤'}</small></div>
      <div class="fw-password__controls">
        <input id="fw-pwd" class="dialog-input" type="password" maxlength="64" placeholder="${hasPassword ? '输入当前密码以清除' : `至少 ${FILTER_PASSWORD_MIN_LENGTH} 位`}" />
        <button class="btn-ghost" id="fw-pwd-clear" type="button">${hasPassword ? '清除密码' : '设置密码'}</button>
      </div>
    </div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>取消</button><button class="btn-primary" id="fw-save" type="button">保存</button></div>
  `);

  const wordsBox = el.querySelector<HTMLTextAreaElement>('#fw-words')!;
  const statusEl = el.querySelector<HTMLElement>('#fw-status')!;
  const pwdInput = el.querySelector<HTMLInputElement>('#fw-pwd')!;
  let currentHash = passwordHash;

  const countWords = () => {
    const n = normalizeFilterKeywords(wordsBox.value.split('\n')).length;
    statusEl.textContent = `${n} 个关键词`;
  };
  wordsBox.addEventListener('input', countWords);

  el.querySelector('#fw-reset')?.addEventListener('click', () => {
    wordsBox.value = DEFAULT_FILTER_KEYWORDS.join('\n');
    countWords();
  });

  el.querySelector('#fw-pwd-clear')?.addEventListener('click', async () => {
    const pwd = pwdInput.value.trim();
    if (!pwd) { showToast('请先输入密码'); return; }
    if (currentHash) {
      // 已设密码：验证当前密码后才能清除。
      if (!(await verifyFilterPassword(pwd, currentHash))) {
        showToast('密码错误，无法清除');
        return;
      }
      currentHash = '';
      showToast('已清除关闭密码，记得点保存');
    } else {
      // 未设密码：校验长度后生成带盐摘要。
      if (pwd.length < FILTER_PASSWORD_MIN_LENGTH) {
        showToast(`密码至少 ${FILTER_PASSWORD_MIN_LENGTH} 位`);
        return;
      }
      currentHash = await hashFilterPassword(pwd);
      showToast('已设置关闭密码，记得点保存');
    }
    pwdInput.value = '';
    const label = el.querySelector<HTMLElement>('.fw-password .setting-item__label small');
    if (label) label.textContent = currentHash ? '已设置：关闭过滤前需输入密码' : '未设置：任何人都能关闭过滤';
  });

  el.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', () => el.remove()));
  el.querySelector('#fw-save')?.addEventListener('click', () => {
    const words = normalizeFilterKeywords(wordsBox.value.split('\n'));
    handlers.onFilterConfig?.(words, currentHash);
    showToast('内容过滤设置已保存');
    el.remove();
  });
}
