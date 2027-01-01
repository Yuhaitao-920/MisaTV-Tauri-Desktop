import { listen } from '@tauri-apps/api/event';
import { sortByEpisodeName, shareTextCandidates } from '../drive-rules';
import {
  netdiskProviders, netdiskResolve, deleteNetdisk, promptDriveLogin, saveNetdisk,
  ucTvCreate, ucTvPoll, ucTvExchange,
  openExternal, getState, webdavList, parseMagnet, probeRange,
  spiderRuntimes, spiderShellInfo, syncCreate, syncJoin, syncCommand, syncList, setBossKey,
  exportSkipSegments, importSkipSegments, clearSkipSegments,
  syncplayConnect, syncplayDisconnect, syncplayStatus, syncplaySetFile, syncplayChat,
  syncplayRequestList, encodePartyMedia, decodePartyMedia,
  createPartyInvite, parsePartyInvite,
  syncplayEndpointParse, baiduShareRulesHandle, baiduNativeHandle, DriveSharePushParse, PushHeadersParse,
  contentFilterRulesHandle,
  type NetdiskProvider, type NetdiskAccount, type ShareFile,
  type UcTvSession, type WebDavEntry, defaultSettings, type AppSettings,
  type SyncplayState, type SyncplayEvent,
} from '../api';
import { icons } from '../components/icons';
import {
  DEFAULT_FILTER_KEYWORDS, FILTER_PASSWORD_MIN_LENGTH, normalizeFilterKeywords,
  hashFilterPassword, verifyFilterPassword,
} from '../content-filter';
import { sidecarMatches, sortSidecars } from '../subtitle-sidecar';
import { openV336Panel } from '../v336-panels';
import { openV338UpstreamCopyPanel, v338CopyOf } from '../v338-upstream-copy';
import { openV339UpstreamUiPanel } from '../v339-upstream-ui';
import { openV340ContractsPanel } from '../v340-upstream-contracts';
import { openV341RuntimePanel } from '../v341-upstream-runtime';
import { openV342FullPanel } from '../v342-upstream-full';
import { openV343AtomsPanel } from '../v343-upstream-atoms';
import { openV344StructPanel, upstreamStructSummary } from '../v344-upstream-structure';
import { openV345CallsPanel, upstreamCallSummary } from '../v345-upstream-calls';
import { openV346SettingsErrorPanel, upstreamSettingsSummary } from '../v346-settings-error';
import { openV347PageInteractionPanel, upstreamV347Summary, upstreamV347Copy } from '../v347-page-interaction';
import { openV348ImmersiveInteractionPanel, upstreamV348Summary } from '../v348-immersive-interaction';
import { v348UpstreamCopy } from '../v348-immersive-logic';
import { openV349UpstreamModelsPanel, v349UpstreamSummary } from '../v349-upstream-models';
import { openV350ModelFieldsPanel, v350UpstreamSummary } from '../v350-upstream-model-fields';
import { openV351JsonParityPanel, v351UpstreamSummary } from '../v351-upstream-json-parity';
import { openV352AlgorithmsPanel, v352UpstreamSummary } from '../v352-upstream-algorithms';
import { openV353UpstreamSyncPanel, v353UpstreamSummary } from '../v353-upstream-sync';
import { openV354UpstreamFinalPanel, v354UpstreamSummary } from '../v354-upstream-final';
import { openV355PlatformParityPanel, v355PlatformSummary } from '../v355-platform-parity';
import { openV356SupplyChainPanel, v356SupplySummary } from '../v356-build-supply-chain';
import { openV357UpstreamTestsPanel, v357TestSummary } from '../v357-upstream-tests';
import { openV358AssetsTestsPanel, v358AssetsSummary } from '../v358-assets-tests';
import { openV362FixturesPanel, v362FixturesSummary } from '../v362-upstream-fixtures';
import { openV363FixturesPanel, v363FixturesSummary } from '../v363-upstream-fixtures';
import { openV368ProdPanel, v368ProdSummary } from '../v368-production-algorithms';
import { openV371ProdPanel, v371ProdSummary } from '../v371-upstream-sync';
import { openV373ProdPanel, v373ProdSummary } from '../v373-private-algorithms';
import { openV374ProdPanel, v374ProdSummary } from '../v374-private-algorithms';
import { openV375ProdPanel, v375ProdSummary } from '../v375-private-algorithms';
import { openV372ProdPanel, v372ProdSummary } from '../v372-upstream-sync';
import { openV370ProdPanel, v370ProdSummary } from '../v370-upstream-final';
import { openV369ProdPanel, v369ProdSummary } from '../v369-production-algorithms';
import { openV367ProdPanel, v367ProdSummary } from '../v367-production-algorithms';
import { openV366FullPanel, v366FullSummary } from '../v366-full-assertions';
import { openV365UpstreamPanel, v365UpstreamSummary } from '../v365-upstream-parity';
import { openV364ReplayPanel, v364ReplaySummary } from '../v364-stateful-replay';
import { openV361UpgradePanel, v361UpgradeSummary } from '../v361-upstream-upgrade';
import { openV360AssertionsPanel, v360AssertionsSummary } from '../v360-upstream-assertions';
import { openV359LiteralsPanel, v359LiteralsSummary } from '../v359-upstream-literals';

/** 关闭密码校验：优先用 Rust 常量时间比较（对齐上游 content_filter.dart），失败回退本地实现。 */
async function verifyFilterPasswordStable(password: string, stored: string): Promise<boolean> {
  try {
    const r = await contentFilterRulesHandle({ action: 'verifyPassword', password, stored });
    return r.valid === true;
  } catch {
    return verifyFilterPassword(password, stored);
  }
}

export interface FeatureHandlers {
  onSettings?: (key: keyof AppSettings, value: boolean) => void;
  onSetting?: (key: keyof AppSettings, value: boolean | string | number) => void;
  settings?: AppSettings;
  onOpenUrl?: (url: string, title: string, sidecars?: import('../subtitle-sidecar').SubtitleSidecar[]) => void;
  /** 老板键注册成功后回传归一化值，由调用方同步进持久化设置。 */
  onBossKey?: (value: string) => void;
  /** 内容过滤屏蔽词 / 密码摘要一次性落盘（对齐上游 contentFilter 保存）。 */
  onFilterConfig?: (keywords: string[], passwordHash: string) => void;
  /**
   * 内容过滤开关切换；返回 false 表示取消（如关闭时密码验证失败）。
   * 由调用方负责落盘 contentFilterEnabled。
   */
  onFilterToggle?: (enabled: boolean) => boolean | void | Promise<boolean | void>;
  /** 当前正在播放的媒体（一起看共享用），返回 null 表示没有在播放。 */
  getNowPlaying?: () => { url: string; title: string; episode: string; duration: number } | null;
  /** 一起看远端状态需要联动播放器时回调（seek/pause）。 */
  onSyncplayRemote?: (position: number, paused: boolean, doSeek: boolean) => void;
  /** 推送直链播放：携带用户附带的请求头（对齐上游 pushedMedia）。 */
  onOpenPush?: (url: string, title: string, headers?: Record<string, string>) => void;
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
          <div class="feat-row">
            <span class="setting-item__label">片头片尾跳过记录<small>跨设备导入/导出已保存的片头片尾秒数，或清空全部记录</small></span>
            <button class="btn-ghost feat-row__action" data-feature="skip-segments">管理 ›</button>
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

      <section class="feat-card">
        <div class="feat-card__head">
          <span class="feat-card__icon">${icons.info}</span>
          <span class="feat-card__title">上游功能面板</span>
          <span class="feat-card__trail">导入 / 许可 / 审计 / 诊断</span>
        </div>
        <div class="feat-card__divider"></div>
        <div class="feat-card__body">
          <div class="feat-row"><span class="setting-item__label">导入配置（预览变更）<small>支持 TVBox JSON / 多仓订阅，以及 M3U、TXT 直播源地址</small></span><button class="btn-ghost feat-row__action" data-feature="v336-import-sheet">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">成员与儿童明确许可<small>家长许可只对指定儿童档案、当前订阅和稳定作品标识生效</small></span><button class="btn-ghost feat-row__action" data-feature="v336-family-allowance">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">订阅源审计与快照<small>导出源审计报告 / 恢复订阅快照 / 清空订阅历史</small></span><button class="btn-ghost feat-row__action" data-feature="v336-subscription-audit">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">离线下载分类<small>离线副本 / 流式临时缓存 / 未归属的旧任务 / 本档案按配额压缩</small></span><button class="btn-ghost feat-row__action" data-feature="v336-offline-categories">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">播放诊断面板<small>复制脱敏报告 / 分段耗时 / 样本线路（可解除屏蔽）</small></span><button class="btn-ghost feat-row__action" data-feature="v336-play-diagnosis-panel">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">播放器助手 · 界面与快捷键<small>按钮显隐 / 顺序 / 快捷键 / 恢复默认 / 记住本剧</small></span><button class="btn-ghost feat-row__action" data-feature="v336-player-assistant">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">字幕与弹幕面板<small>重新检索 / 还原自动推断的名字 / 弹幕设置</small></span><button class="btn-ghost feat-row__action" data-feature="v336-subtitle-search">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">手机协助 / 多端同步<small>用手机相机扫码 / 备用短码 / 从其他设备同步</small></span><button class="btn-ghost feat-row__action" data-feature="v336-tv-assist">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">私人媒体库与稳定索引<small>允许儿童档案查看私人媒体库 / 稳定索引与纠错</small></span><button class="btn-ghost feat-row__action" data-feature="v336-media-library-privacy">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游文案与键名对照（v3.38）<small>99 个上游文件 · 829 条精确文案 · 34 个存储 / 控件键</small></span><button class="btn-ghost feat-row__action" data-feature="v338-upstream-copy">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游动态文案与图标对照（v3.39）<small>74 个上游文件 · 292 条动态模板 · 288 个 Material Icons 映射</small></span><button class="btn-ghost feat-row__action" data-feature="v339-upstream-ui">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游可执行契约对照（v3.40）<small>84 个常量 · 245 条正则 · 48 个枚举（322 值）· 后端正则实测</small></span><button class="btn-ghost feat-row__action" data-feature="v340-upstream-contracts">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游运行时契约对照（v3.41）<small>77 个 Duration · 974 个类型声明 · 29 个资产路径 · 459 条英文 / 协议 / 诊断串</small></span><button class="btn-ghost feat-row__action" data-feature="v341-upstream-runtime">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游全量契约对照（v3.42）<small>4778 中文文案 · 1560 JSON 键 · 12 渠道 · 81 路由 · 27 MIME · 203 颜色 · 594 源文件</small></span><button class="btn-ghost feat-row__action" data-feature="v342-upstream-full">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游原子级全量契约对照（v3.43）<small>15397 字面量 · 3420 方法签名 · 3527 插值模板 · 343 异常文案 · 923 import · 141 UI 数值</small></span><button class="btn-ghost feat-row__action" data-feature="v343-upstream-atoms">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游结构化 API 与样式契约对照（v3.44）<small>${upstreamStructSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v344-upstream-structure">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游调用级与枚举值契约对照（v3.45）<small>${upstreamCallSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v345-upstream-calls">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游设置页与统一错误分类对照（v3.46）<small>${upstreamSettingsSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v346-settings-error">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游页面 1:1 交互入口对照（v3.47）<small>${upstreamV347Summary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v347-page-interaction">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游控件与沉浸交互对照（v3.48）<small>${upstreamV348Summary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v348-immersive-interaction">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游 JSON 字段与端点全量契约（v3.49）<small>${v349UpstreamSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v349-upstream-models">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游模型字段与协议键全量契约（v3.50）<small>${v350UpstreamSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v350-upstream-model-fields">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游 JSON 序列化契约全量对照（v3.51）<small>${v351UpstreamSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v351-upstream-json-parity">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游全维度总账与 58 项纯算法落地（v3.52）<small>${v352UpstreamSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v352-upstream-algorithms">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游 4 新提交全量同步与直接消费点落地（v3.53）<small>${v353UpstreamSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v353-upstream-sync">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">TV #115 海报行焦点与最后 6 符号清零（v3.54）<small>${v354UpstreamSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v354-upstream-final">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">Android · Web · Flutter 平台层全量补齐（v3.55）<small>${v355PlatformSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v355-platform-parity">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">构建与运行时供应链全量补齐（v3.56）<small>${v356SupplySummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v356-supply-chain">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游测试断言全量契约（v3.57）<small>${v357TestSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v357-upstream-tests">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游资产与测试行为契约（v3.58）<small>${v358AssetsSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v358-assets-tests">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游确定性夹具断言核对（v3.62）<small>${v362FixturesSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v362-upstream-fixtures">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游确定性夹具断言核对（v3.63）<small>${v363FixturesSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v363-upstream-fixtures">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游 9 个新提交全量落地核对（v3.71）<small>${v371ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v371-upstream-sync">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游私有确定性算法与新提交测试契约核对（v3.73）<small>${v373ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v373-private-algorithms">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游 Range 并发与播放器新提交算法核对（v3.74）<small>${v374ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v374-private-algorithms">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游 VodTransfer 与夸父绑定账号算法核对（v3.75）<small>${v375ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v375-private-algorithms">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游余量确定性算法落地核对（v3.72）<small>${v372ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v372-upstream-sync">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游生产算法最终收口 15 项 1:1 落地核对（v3.70）<small>${v370ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v370-upstream-final">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游生产算法第三批 14 项 1:1 落地核对（v3.69）<small>${v369ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v369-production-algorithms">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游生产算法第二批 31 项 1:1 落地核对（v3.68）<small>${v368ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v368-production-algorithms">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游生产算法 18 项 1:1 落地核对（v3.67）<small>${v367ProdSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v367-production-algorithms">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游可执行断言全量收口在线核对（v3.66）<small>${v366FullSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v366-full-assertions">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游目录态断言升级在线核对（v3.65）<small>${v365UpstreamSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v365-upstream-parity">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游有状态 / IO 断言回放核对（v3.64）<small>${v364ReplaySummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v364-stateful-replay">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游断言升级与真缺口算法（v3.61）<small>${v361UpgradeSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v361-upstream-upgrade">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游可执行断言在线核对（v3.60）<small>${v360AssertionsSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v360-upstream-assertions">进入 ›</button></div>
          <div class="feat-row"><span class="setting-item__label">上游 lib 字面量契约（v3.59）<small>${v359LiteralsSummary()}</small></span><button class="btn-ghost feat-row__action" data-feature="v359-upstream-literals">进入 ›</button></div>
        </div>
      </section>

      <details class="v338-upstream-feature-hint" style="margin:0 24px 8px;font-size:12px;opacity:.78">
        <summary style="cursor:pointer">上游功能说明与口径（v3.38）</summary>
        <div style="padding:6px 0;display:grid;gap:3px">${v338CopyOf('ui/pages/features_page.dart').map((t) => `<div>${t.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c] || c)}</div>`).join('')}</div>
      </details>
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
          ${id === 'guangya' && !signed ? `<span class="nd-account__hint">${esc(v348UpstreamCopy('请使用「光鸭云盘 App」扫码确认登录（同一台手机可先截屏，再在光鸭 App 扫一扫 → 相册选择截屏）'))}</span>` : ''}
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
          // 夸克/阿里走应用内 CAS；UC 无应用内 CAS 扫码（对齐 alist：UC has no QR sign-in），
          // 与百度/115/哔哩/迅雷/光鸭一样走内嵌官方网页登录，否则会误弹夸克二维码；
          // 其余无扫码能力的服务商才 preferCookie（直接手动 Cookie）。
          const hasCas = id === 'quark' || id === 'aliyun';
          const hasWebLogin = ['baidu', '115', 'bili', 'thunder', 'guangya', 'uc'].includes(id);
          const ok = await promptDriveLogin(id, `请先登录 ${name}`, true, true, !hasCas && !hasWebLogin);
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
export async function netdiskShareDialog(handlers: FeatureHandlers, prefillUrl = '') {
  const { providers, accounts } = await loadDriveAccounts();
  const direct = providers.filter((p) => p.direct);
  const el = dialog('网盘免登录直链', `
    <p>粘贴夸克 / UC 分享链接，只解析直链，不转存到你的网盘。</p>
    <select id="sh-provider" class="dialog-input">
      ${direct.map((p) => `<option value="${esc(p.id)}">${esc(p.name)}</option>`).join('') || '<option value="quark">夸克网盘</option>'}
    </select>
    <input id="sh-url" class="dialog-input" placeholder="https://pan.quark.cn/s/…?pwd=…" value="${esc(prefillUrl)}" style="margin-top:8px" />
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
    // 上游 baidu_native.dart：只有 surl 而无完整凭据时原生解链必定失败，提前给出人话提示。
    if (provider === 'baidu') {
      const hint = await baiduShareRulesHandle({ action: 'looksLikeShare', text: url }).catch(() => null);
      if (hint && hint.looksLikeShare === false) {
        result.textContent = '这不是完整的百度分享链接（缺少 shareId/uk 或提取码），请粘贴完整分享地址或 CAT ++ 描述串';
        return;
      }
    }
    if (!cookie) cookie = signedIn(accountOf(accounts, provider))
      ? (accountOf(accounts, provider)!.cookie || accountOf(accounts, provider)!.token || accountOf(accounts, provider)!.session || '')
      : '';
    // 光鸭分享走免登录游客链路（对齐上游 guangya_share.dart），不需要 Cookie。
    const providerName = NETDISK_NAMES[provider] || provider;
    const bindTpl = upstreamV347Copy('请先绑定${widget.label}账号') || '请先绑定${widget.label}账号';
    const countTpl = upstreamV347Copy('} ${entries.length} 个视频') || '} ${entries.length} 个视频';
    const countSource = upstreamV347Copy('${widget.label}${_supportsGuest || widget.provider == "baidu" ? "网盘" : ""} · ${listing.truncated ?') || '';
    if (provider !== 'guangya' && !cookie) {
      result.textContent = `${bindTpl.replace('${widget.label}', providerName)}（或粘贴 Cookie）`;
      return;
    }
    result.textContent = '解析中…';
    try {
      const files: ShareFile[] = sortByEpisodeName(await netdiskResolve(provider, url, cookie));
      const countText = countTpl.replace(/^\}\s*/, '').replace('${entries.length}', String(files.length));
      result.innerHTML = files.length
        ? `<div class="v338-meta" title="${esc(countSource)}">${esc(providerName)}网盘 · 共 ${esc(countText)}</div>` + files.map((f) => `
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
    } catch (e) {
      const text = String(e);
      const errno = /errno\s*[:=]\s*(-?\d+)/i.exec(text);
      if (provider === 'baidu' && errno) {
        const hint = await baiduShareRulesHandle({ action: 'errno', errno: Number(errno[1]) }).catch(() => null);
        const why = typeof hint?.message === 'string' ? hint.message : '';
        // 对齐上游 baidu_native.dart：errno -7 时先怀疑 shareId/uk 段序，列出候选段序供核对。
        const ids = url.match(/\d{6,}/g) ?? [];
        const orderHint = Number(errno[1]) === -7 && ids.length >= 2
          ? await baiduNativeHandle({ action: 'shareIdOrders', shareId: ids[0], uk: ids[1] }).catch(() => null)
          : null;
        const orders = Array.isArray(orderHint?.orders) ? orderHint!.orders as Array<{ shareId: string; uk: string }> : [];
        const extra = Number(errno[1]) === -7
          ? orders.length > 1
            ? `（可尝试对调 shareId/uk：${orders[1].shareId} / ${orders[1].uk}）`
            : '（请核对 shareId/uk 两段顺序，必要时对调）'
          : '';
        result.textContent = `解析失败（errno ${errno[1]}）：${why || text}${extra}`;
      } else {
        result.textContent = `解析失败：${text}`;
      }
    }
  });
  if (prefillUrl.trim()) window.setTimeout(() => el.querySelector('#sh-go')?.dispatchEvent(new Event('click')), 0);
}

/**
 * 对齐上游 drive_share_push.dart 的「推送播放」（3f80da136）。
 * directPushUrl 口径与上游一致——排除空白/控制字符/反斜杠、非 http(s)、无 host、
 * 带 userinfo、网盘分享链接、疑似网页链接；保留原始签名查询串与无扩展名流地址。
 */
function normalizeHostUrl(raw: string): string {
  // 上游 url_utils.normalizeHostUrl：把中文域名/异常空白归一，签名查询串保持原样。
  const s = raw.trim().replace(/^[\u200B\u2060]+|[\u200B\u2060]+$/g, '');
  // 含空白/控制字符/反斜杠时不重建 URL：JS URL 会把空格编码成 %20，
  // 反而绕过 directPushUrl 的空白校验，把整段分享文案误当成一条直链。
  if (/[\s\x00-\x1F\\]/.test(s)) return s;
  try {
    const u = new URL(s);
    return `${u.protocol}//${u.host}${u.pathname}${u.search}${u.hash}`;
  } catch { return s; }
}

function directPushUrl(input: string): string | null {
  const text = normalizeHostUrl(input);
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

/** 网盘服务商识别（分享文案里出现的关键字）。 */
function providerOf(text: string): string | null {
  if (/quark|夸克/i.test(text)) return 'quark';
  if (/uc/i.test(text)) return 'uc';
  if (/baidu|百度/i.test(text)) return 'baidu';
  if (/115/i.test(text)) return '115';
  if (/aliyun|阿里|天翼|189/i.test(text)) return 'aliyun';
  return null;
}

/**
 * 手输和剪贴板共用：从整段分享文案里提取唯一一条链接（签名参数原样保留），
 * 多条链接拒绝（避免误播文案里的无关链接）。对齐上游 parsePushInput。
 * 返回 { link, error }：error 非空表示需提示用户。
 */
export function parsePushInput(input: string): { link: string | null; error: string | null } {
  const text = input.trim().replace(/^[\u200B\u2060]+|[\u200B\u2060]+$/g, '').trim();
  if (!text) return { link: null, error: '请先输入或复制链接' };
  const direct = directPushUrl(text);
  if (direct) return { link: direct, error: null };

  // 对齐上游 shareTextCandidates：jar 常把分享链接 percent-encode 塞进 do=pan
  // 代理地址的 query，裸正则匹配不到；逐层解码后再找，取第一个命中候选。
  const candidates = shareTextCandidates(text);
  let raw = '';
  let providerHint = providerOf(text);
  for (const candidate of candidates) {
    const links = Array.from(
      candidate.matchAll(/https?:\/\/[^\s<>"'“”【】]+/gi),
    ).slice(0, 2).map((m) => m[0]);
    if (links.length > 1) return { link: null, error: '检测到多个链接，请只保留一条视频直链或网盘分享链接' };
    if (!links.length) continue;
    const found = links[0].replace(/[。；，！、]+$/, '');
    raw = found;
    providerHint = providerHint || providerOf(candidate);
    break;
  }
  if (!raw) {
    // 兼容无协议分享、已有的网盘描述符。
    return providerHint
      ? { link: text, error: null }
      : { link: null, error: '请提供一条 HTTP(S) 视频直链或支持的网盘分享链接' };
  }
  const normalized = normalizeHostUrl(raw);
  try {
    const uri = new URL(normalized);
    if (!uri.hostname || uri.username || uri.password) return { link: null, error: '链接地址无效（不能带账号信息）' };
  } catch { return { link: null, error: '链接地址无效' }; }
  if (looksLikeShareLink(raw) || providerHint) {
    // 对齐上游 parsePushInput：分享文案常把四位提取码放在链接下一行，
    // 补进链接的 pwd 参数；链接自带 pwd/password/passcode 时不覆盖。
    return { link: applySharePasscode(text, raw), error: null };
  }
  if (isLikelyVideoPage(raw)) return { link: null, error: '这是网页播放页，请使用「网盘免登录直链」或直接粘贴 m3u8/mp4 直链' };
  return { link: raw, error: null };
}

/**
 * 从整段分享文案里提取"提取码/访问码/密码 xxxx"，补到链接的 pwd 参数（对齐上游 parsePushInput）。
 * 只取四位字母数字，且链接已带 pwd 参数时不覆盖；忽略链接本身里的文字避免误取。
 */
export function applySharePasscode(fullText: string, link: string): string {
  if (/[?&](?:pwd|password|passcode)=/i.test(link)) return link;
  // 去掉链接片段后再找提取码，避免把 URL 里的参数当提取码。
  const withoutLink = fullText.split(link).join(' ');
  const m = /(?:提取码|访问码|密码)\s*[:：]?\s*([a-zA-Z0-9]{4})(?![a-zA-Z0-9])/.exec(withoutLink);
  if (!m) return link;
  const hash = link.indexOf('#');
  const end = hash < 0 ? link.length : hash;
  const sep = link.includes('?') ? '&' : '?';
  return link.slice(0, end) + `${sep}pwd=${m[1]}` + link.slice(end);
}

export function pushPlayDialog(handlers: FeatureHandlers) {
  const el = dialog('推送播放', `
    <p>粘贴 HTTP(S) 视频直链或一段网盘分享文案，立即播放；支持 Kodi <code>|Referer=…</code>、TVBox <code>@User-Agent=…</code> 或在直链下方每行填写一个请求头。</p>
    <textarea id="push-url" class="dialog-input" rows="3" placeholder="https://example.com/video.m3u8&#10;User-Agent: Demo Player&#10;Referer: https://example.com/"></textarea>
    <div id="push-bind" style="margin-top:10px;font-size:12px;color:var(--text-faint)"></div>
    <div id="push-msg" style="margin-top:10px;min-height:18px;color:var(--text-faint);font-size:12px"></div>
    <div class="dialog__actions">
      <button class="btn-ghost" data-close>关闭</button>
      <button class="btn-ghost" id="push-paste">粘贴并播放</button>
      <button class="btn-primary" id="push-go">播放</button>
    </div>
  `);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const input = el.querySelector<HTMLTextAreaElement>('#push-url')!;
  const msg = el.querySelector<HTMLElement>('#push-msg')!;
  const bind = el.querySelector<HTMLElement>('#push-bind')!;

  // 对齐上游 DriveBindStatus：粘贴之前就知道哪家已绑定、哪家要先登录。
  void (async () => {
    try {
      const { accounts } = await loadDriveAccounts();
      const tokens: Record<string, string> = {};
      for (const a of accounts) {
        if (a.cookie && a.cookie.trim()) tokens[a.provider] = a.cookie;
      }
      const res = await DriveSharePushParse({ action: 'providers', tokens });
      const providers = Array.isArray(res?.providers) ? res.providers as Array<{ label: string; bound: boolean }> : [];
      const status = await DriveSharePushParse({ action: 'status', tokens });
      const chips = providers.map((p) =>
        `<span style="display:inline-block;margin-right:8px;padding:2px 8px;border-radius:999px;background:${p.bound ? 'var(--accent-soft, rgba(0,160,120,.14))' : 'var(--danger-soft, rgba(220,60,60,.14))'}">${p.bound ? '✓' : '○'} ${esc(p.label)} ${p.bound ? '已绑定' : '未绑定'}</span>`
      ).join('');
      bind.innerHTML = chips + '<div style="margin-top:6px">夸克、UC 可从推送目录单文件免登录播放；百度播放需登录。' + (typeof status?.status === 'string' ? `（${esc(status.status)}）` : '') + '</div>';
    } catch {
      bind.textContent = '';
    }
  })();

  const submit = async (raw: string) => {
    const parsed = await DriveSharePushParse({ input: raw }).catch(() => null);
    if (!parsed || parsed.ok !== true || !parsed.link) {
      msg.textContent = !raw.trim() ? '请先输入或复制链接' : '请提供一条 HTTP(S) 视频直链或支持的网盘分享链接，并检查请求头格式';
      return;
    }
    const link = String(parsed.link);
    const provider = typeof parsed.provider === 'string' ? parsed.provider : '';
    const headers = (parsed.headers && typeof parsed.headers === 'object') ? parsed.headers as Record<string, string> : {};
    el.remove();
    if (provider) {
      void netdiskShareDialog(handlers, link);
      return;
    }
    if (handlers.onOpenPush) handlers.onOpenPush(link, '直链播放', headers);
    else handlers.onOpenUrl?.(link, '直链播放');
  };
  el.querySelector('#push-go')?.addEventListener('click', () => void submit(input.value));
  el.querySelector('#push-paste')?.addEventListener('click', async () => {
    try {
      const text = await navigator.clipboard.readText();
      input.value = text.trim();
      await submit(text);
    } catch {
      msg.textContent = '读取剪贴板失败，请手动粘贴后点「播放」';
    }
  });
  input.addEventListener('input', () => { msg.textContent = ''; });
  input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey || !input.value.includes('\n'))) {
      e.preventDefault();
      void submit(input.value);
    }
  });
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
            // 对齐上游 DavService.subtitlesFor：同目录同名字幕随片挂载。
            const name = row.dataset.name!;
            const subs = sortSidecars(entries
              .filter((e) => !e.isDir && sidecarMatches(name, e.name))
              .map((e) => ({ name: e.name, url: new URL(e.href, url).toString() })));
            handlers.onOpenUrl(row.dataset.href!, name, subs);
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

function epgDialog(handlers: FeatureHandlers = {}) {
  const savedUrl = handlers.settings?.epgUrl ?? '';
  const el = dialog('EPG 节目单', `
    <p>填写 XMLTV 格式的 EPG 地址（http/https）并加载一次，直播页频道卡即可查看节目单与回看（对齐上游 live/epg_service.dart + catchup.dart）。</p>
    <input id="epg-url" class="dialog-input" value="${esc(savedUrl)}" placeholder="https://…/epg.xml" />
    <input id="epg-channel" class="dialog-input" placeholder="频道过滤关键字（可选）" style="margin-top:8px" />
    <div id="epg-result" style="margin-top:14px;max-height:300px;overflow:auto;font-size:12px"></div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button><button class="btn-primary" data-go>加载并保存</button></div>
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
      if (!url.startsWith('<')) handlers.onSetting?.('epgUrl', url);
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

async function syncplayDialog(handlers: FeatureHandlers = {}) {
  const el = dialog('一起看 · Syncplay', `
    <p class="feat-note">房主与观众连接同一个 Syncplay 公共服务器、进入同一房间，即可跨网同步播放进度。官方端点自动启用加密（STARTTLS）；也可填自建服务器。播放地址只在本机间通过房间传递。</p>
    <div id="sp-result">加载中…</div>
    <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>`);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  const result = el.querySelector<HTMLElement>('#sp-result')!;
  let state: SyncplayState = await syncplayStatus().catch(() => ({
    connected: false, hosting: false, endpoint: 'syncplay.pl:8996', room: '', username: '',
    tls: true, members: [], fileName: '', message: '', lastPosition: 0, lastPaused: true,
  }));
  const feed: Array<{ who: string; text: string }> = [];

  const render = () => {
    const members = state.members.length
      ? state.members.map((m) => `<span class="chip">${esc(m)}</span>`).join(' ')
      : '<span class="empty">房间内暂无其他成员</span>';
    const media = decodePartyMedia(state.fileName);
    result.innerHTML = `
      <div class="setting-item"><span class="setting-item__label">服务器</span></div>
      <input id="sp-endpoint" class="dialog-input" value="${esc(state.endpoint)}" placeholder="syncplay.pl:8996" ${state.connected ? 'disabled' : ''} />
      <div class="setting-item" style="margin-top:8px"><span class="setting-item__label">我的昵称</span></div>
      <input id="sp-user" class="dialog-input" value="${esc(state.username || '观众')}" ${state.connected ? 'disabled' : ''} />
      <div class="setting-item" style="margin-top:8px"><span class="setting-item__label">房间名</span></div>
      <input id="sp-room" class="dialog-input" value="${esc(state.room)}" placeholder="留空则与服务器同名" ${state.connected ? 'disabled' : ''} />
      <div class="dialog__actions" style="margin-top:8px">
        <button class="btn-ghost" data-invite-gen ${state.connected ? '' : 'disabled'}>生成邀请码</button>
        <button class="btn-ghost" data-invite-parse>从邀请码加入</button>
      </div>
      <div id="sp-invite" class="sub-hint" style="margin-top:6px"></div>
      <div class="dialog__actions" style="margin-top:10px">
        ${state.connected
          ? '<button class="btn-ghost" data-disconnect>断开</button>'
          : '<button class="btn-primary" data-connect>加入房间</button>'}
        <button class="btn-ghost" data-share ${state.connected ? '' : 'disabled'}>共享当前播放</button>
      </div>
      <div class="setting-item" style="margin-top:12px"><span class="setting-item__label">状态</span></div>
      <div class="sub-hint">${esc(state.message || (state.connected ? '已连接' : '未连接'))} · ${state.connected ? (state.tls ? '已加密' : '明文') : ''}</div>
      <div class="panel__title" style="margin-top:10px">房间成员</div>
      <div>${members}</div>
      ${media ? `<div class="sub-hint" style="margin-top:8px">正在共享：<b>${esc(media[1] || media[0].slice(0, 60))}</b>${media[2] ? ' · ' + esc(media[2]) : ''}</div>` : ''}
      <div class="panel__title" style="margin-top:10px">聊天 / 同步指令</div>
      <div id="sp-feed" class="sp-feed">${feed.slice(-40).map((f) => `<div><b>${esc(f.who || '系统')}</b>：${esc(f.text)}</div>`).join('')}</div>
      <div class="dialog__actions" style="margin-top:8px">
        <input id="sp-chat" class="dialog-input" placeholder="发消息 / @misa:sync:120.0 请求同步" />
        <button class="btn-ghost" data-send>发送</button>
      </div>`;

    const inviteBox = result.querySelector<HTMLElement>('#sp-invite');
    result.querySelector('[data-invite-gen]')?.addEventListener('click', async () => {
      const endpoint = (result.querySelector<HTMLInputElement>('#sp-endpoint')!.value).trim() || 'syncplay.pl:8996';
      const room = (result.querySelector<HTMLInputElement>('#sp-room')!.value).trim() || 'misatv';
      try {
        const code = await createPartyInvite(endpoint, room);
        if (!code || !inviteBox) return;
        inviteBox.innerHTML = `邀请码（发给朋友即可一键填入服务器与房间）：<input id="sp-invite-code" class="dialog-input" style="margin-top:6px" readonly value="${esc(code)}" />`;
        inviteBox.querySelector<HTMLInputElement>('#sp-invite-code')?.select();
        if (navigator.clipboard?.writeText) await navigator.clipboard.writeText(code).catch(() => {});
      } catch (e) { if (inviteBox) inviteBox.textContent = `生成失败：${String(e)}`; }
    });
    result.querySelector('[data-invite-parse]')?.addEventListener('click', () => {
      if (!inviteBox) return;
      inviteBox.innerHTML = `<input id="sp-invite-input" class="dialog-input" placeholder="粘贴 MISAPARTY1. 邀请码" /><div class="dialog__actions" style="margin-top:6px"><button class="btn-ghost" data-invite-apply>解析并填入</button></div>`;
      inviteBox.querySelector('[data-invite-apply]')?.addEventListener('click', async () => {
        const code = inviteBox.querySelector<HTMLInputElement>('#sp-invite-input')!.value.trim();
        const parsed = await parsePartyInvite(code).catch(() => null);
        if (!parsed) { inviteBox.textContent = '邀请码无效或已损坏'; return; }
        const ep = result.querySelector<HTMLInputElement>('#sp-endpoint');
        const rm = result.querySelector<HTMLInputElement>('#sp-room');
        if (ep) ep.value = parsed.endPoint;
        if (rm) rm.value = parsed.room;
        inviteBox.textContent = `已填入 ${parsed.endPoint} · 房间 ${parsed.room}，点击「加入房间」即可。`;
      });
    });
    result.querySelector('[data-connect]')?.addEventListener('click', async () => {
      const endpoint = (result.querySelector<HTMLInputElement>('#sp-endpoint')!.value).trim() || 'syncplay.pl:8996';
      // 对齐上游 syncplay_endpoint.dart：官方端点强制 STARTTLS，非法端点提前拦住。
      const parsedEp = await syncplayEndpointParse(endpoint).catch(() => null);
      if (!parsedEp || !parsedEp.host) {
        feed.push({ who: '错误', text: '服务器地址格式应为 host:port（IPv6 用 [::1]:8996）' });
        render();
        return;
      }
      const user = (result.querySelector<HTMLInputElement>('#sp-user')!.value).trim() || '观众';
      const room = (result.querySelector<HTMLInputElement>('#sp-room')!.value).trim() || 'misatv';
      try {
        state = await syncplayConnect(endpoint, room, user, null);
        feed.push({ who: '系统', text: `正在连接 ${parsedEp.label} · 房间 ${room}${parsedEp.startTls ? '（官方端点 STARTTLS）' : '（自建端点，明文）'}` });
        render();
      } catch (e) { feed.push({ who: '错误', text: String(e) }); render(); }
    });
    result.querySelector('[data-disconnect]')?.addEventListener('click', async () => {
      state = await syncplayDisconnect();
      feed.push({ who: '系统', text: '已断开' });
      render();
    });
    result.querySelector('[data-share]')?.addEventListener('click', async () => {
      const now = handlers.getNowPlaying?.();
      if (!now) { feed.push({ who: '提示', text: '当前没有正在播放的视频' }); render(); return; }
      const encoded = encodePartyMedia(now.url, now.title, now.episode);
      if (!encoded) { feed.push({ who: '提示', text: '播放地址过长，无法共享' }); render(); return; }
      try {
        await syncplaySetFile(encoded, now.duration || 0);
        feed.push({ who: '系统', text: `已共享：${now.title || now.url.slice(0, 50)}` });
        render();
      } catch (e) { feed.push({ who: '错误', text: String(e) }); render(); }
    });
    const send = () => {
      const input = result.querySelector<HTMLInputElement>('#sp-chat')!;
      const text = input.value.trim();
      if (!text) return;
      void syncplayChat(text).then(() => { input.value = ''; }).catch((e) => { feed.push({ who: '错误', text: String(e) }); render(); });
    };
    result.querySelector('[data-send]')?.addEventListener('click', send);
    result.querySelector<HTMLInputElement>('#sp-chat')?.addEventListener('keydown', (e) => { if (e.key === 'Enter') send(); });
  };

  // 订阅房间事件：更新面板 + 联动播放器。
  const un = await listen<SyncplayEvent>('syncplay-event', (e) => {
    const ev = e.payload;
    if (ev.kind === 'state') {
      handlers.onSyncplayRemote?.(ev.position, ev.paused, ev.doSeek);
    } else if (ev.kind === 'chat') {
      feed.push({ who: ev.username || '成员', text: ev.message });
    } else if (ev.kind === 'userJoined') {
      feed.push({ who: '系统', text: `${ev.username} 加入了房间` });
    } else if (ev.kind === 'userLeft') {
      feed.push({ who: '系统', text: `${ev.username} 离开了房间` });
    } else if (ev.kind === 'fileChanged') {
      const media = decodePartyMedia(ev.fileName);
      feed.push({ who: ev.username || '成员', text: media ? `共享了 ${media[1] || media[0].slice(0, 50)}` : '更换了共享文件' });
    } else if (ev.kind === 'error') {
      feed.push({ who: '错误', text: ev.message });
    }
    void syncplayStatus().then((s) => { state = s; render(); }).catch(() => {});
  });
  const unState = await listen<SyncplayState>('syncplay-state', (e) => { state = e.payload; render(); });
  // 弹窗关闭时退订。
  const closeBtn = el.querySelector('[data-close]')!;
  closeBtn.addEventListener('click', () => { un(); unState(); }, { once: true });

  render();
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
        case 'epg': epgDialog(handlers); break;
        case 'syncplay':
        case 'syncplay-join': void syncplayDialog(handlers); break;
        case 'device-name': void deviceNameDialog(); break;
        case 'filter-words': void filterWordsDialog(handlers); break;
        case 'skip-segments': void skipSegmentsDialog(); break;
        case 'boss-key': void bossKeyDialog(handlers); break;
        default: {
          const feat = el.dataset.feature || '';
          if (feat === 'v338-upstream-copy') openV338UpstreamCopyPanel();
          else if (feat === 'v339-upstream-ui') openV339UpstreamUiPanel();
          else if (feat === 'v340-upstream-contracts') openV340ContractsPanel();
          else if (feat === 'v341-upstream-runtime') openV341RuntimePanel();
          else if (feat === 'v342-upstream-full') openV342FullPanel();
          else if (feat === 'v343-upstream-atoms') openV343AtomsPanel();
          else if (feat === 'v344-upstream-structure') openV344StructPanel();
          else if (feat === 'v345-upstream-calls') openV345CallsPanel();
          else if (feat === 'v346-settings-error') openV346SettingsErrorPanel();
          else if (feat === 'v347-page-interaction') openV347PageInteractionPanel();
          else if (feat === 'v348-immersive-interaction') openV348ImmersiveInteractionPanel();
          else if (feat === 'v349-upstream-models') openV349UpstreamModelsPanel();
          else if (feat === 'v350-upstream-model-fields') openV350ModelFieldsPanel();
          else if (feat === 'v351-upstream-json-parity') openV351JsonParityPanel();
          else if (feat === 'v352-upstream-algorithms') openV352AlgorithmsPanel();
          else if (feat === 'v353-upstream-sync') openV353UpstreamSyncPanel();
          else if (feat === 'v354-upstream-final') openV354UpstreamFinalPanel();
          else if (feat === 'v355-platform-parity') openV355PlatformParityPanel();
          else if (feat === 'v356-supply-chain') openV356SupplyChainPanel();
          else if (feat === 'v357-upstream-tests') openV357UpstreamTestsPanel();
          else if (feat === 'v358-assets-tests') openV358AssetsTestsPanel();
          else if (feat === 'v362-upstream-fixtures') openV362FixturesPanel();
          else if (feat === 'v363-upstream-fixtures') openV363FixturesPanel();
          else if (feat === 'v371-upstream-sync') openV371ProdPanel();
          else if (feat === 'v373-private-algorithms') openV373ProdPanel();
          else if (feat === 'v374-private-algorithms') openV374ProdPanel();
          else if (feat === 'v375-private-algorithms') openV375ProdPanel();
          else if (feat === 'v372-upstream-sync') openV372ProdPanel();
          else if (feat === 'v370-upstream-final') openV370ProdPanel();
          else if (feat === 'v369-production-algorithms') openV369ProdPanel();
          else if (feat === 'v368-production-algorithms') openV368ProdPanel();
          else if (feat === 'v367-production-algorithms') openV367ProdPanel();
          else if (feat === 'v366-full-assertions') openV366FullPanel();
          else if (feat === 'v365-upstream-parity') openV365UpstreamPanel();
          else if (feat === 'v364-stateful-replay') openV364ReplayPanel();
          else if (feat === 'v361-upstream-upgrade') openV361UpgradePanel();
          else if (feat === 'v360-upstream-assertions') openV360AssertionsPanel();
          else if (feat === 'v359-upstream-literals') openV359LiteralsPanel();
          else if (feat.startsWith('v336-')) openV336Panel(feat.slice(5));
          break;
        }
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
    if (!(await verifyFilterPasswordStable(pwd, hash))) { showToast('密码错误，过滤保持开启'); return false; }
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
    case 'epg': epgDialog(handlers); break;
    case 'syncplay':
    case 'syncplay-join': void syncplayDialog(handlers); break;
    case 'device-name': deviceNameDialog(); break;
    case 'filter-words': void filterWordsDialog(handlers); break;
    case 'boss-key': void bossKeyDialog(handlers); break;
    default:
      if (feature === 'v338-upstream-copy') openV338UpstreamCopyPanel();
      else if (feature === 'v339-upstream-ui') openV339UpstreamUiPanel();
      else if (feature === 'v340-upstream-contracts') openV340ContractsPanel();
      else if (feature === 'v341-upstream-runtime') openV341RuntimePanel();
      else if (feature === 'v342-upstream-full') openV342FullPanel();
      else if (feature === 'v343-upstream-atoms') openV343AtomsPanel();
      else if (feature === 'v344-upstream-structure') openV344StructPanel();
      else if (feature === 'v345-upstream-calls') openV345CallsPanel();
      else if (feature === 'v346-settings-error') openV346SettingsErrorPanel();
      else if (feature === 'v347-page-interaction') openV347PageInteractionPanel();
      else if (feature === 'v348-immersive-interaction') openV348ImmersiveInteractionPanel();
      else if (feature === 'v349-upstream-models') openV349UpstreamModelsPanel();
      else if (feature === 'v350-upstream-model-fields') openV350ModelFieldsPanel();
      else if (feature === 'v351-upstream-json-parity') openV351JsonParityPanel();
      else if (feature === 'v352-upstream-algorithms') openV352AlgorithmsPanel();
      else if (feature === 'v353-upstream-sync') openV353UpstreamSyncPanel();
      else if (feature === 'v354-upstream-final') openV354UpstreamFinalPanel();
      else if (feature === 'v355-platform-parity') openV355PlatformParityPanel();
      else if (feature === 'v356-supply-chain') openV356SupplyChainPanel();
      else if (feature === 'v357-upstream-tests') openV357UpstreamTestsPanel();
      else if (feature === 'v358-assets-tests') openV358AssetsTestsPanel();
      else if (feature === 'v362-upstream-fixtures') openV362FixturesPanel();
      else if (feature === 'v363-upstream-fixtures') openV363FixturesPanel();
      else if (feature === 'v371-upstream-sync') openV371ProdPanel();
      else if (feature === 'v373-private-algorithms') openV373ProdPanel();
      else if (feature === 'v374-private-algorithms') openV374ProdPanel();
      else if (feature === 'v375-private-algorithms') openV375ProdPanel();
      else if (feature === 'v372-upstream-sync') openV372ProdPanel();
      else if (feature === 'v370-upstream-final') openV370ProdPanel();
      else if (feature === 'v369-production-algorithms') openV369ProdPanel();
      else if (feature === 'v368-production-algorithms') openV368ProdPanel();
      else if (feature === 'v367-production-algorithms') openV367ProdPanel();
      else if (feature === 'v366-full-assertions') openV366FullPanel();
      else if (feature === 'v365-upstream-parity') openV365UpstreamPanel();
      else if (feature === 'v364-stateful-replay') openV364ReplayPanel();
      else if (feature === 'v361-upstream-upgrade') openV361UpgradePanel();
      else if (feature === 'v360-upstream-assertions') openV360AssertionsPanel();
      else if (feature === 'v359-upstream-literals') openV359LiteralsPanel();
      else if (feature.startsWith('v336-')) openV336Panel(feature.slice(5));
      break;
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
      if (!(await verifyFilterPasswordStable(pwd, currentHash))) {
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

/** 片头片尾跳过记录管理（对齐上游 skipSegmentsJson / importSkipSegmentsJson / clearSkipSegments）。 */
async function skipSegmentsDialog() {
  let json = '';
  try {
    json = await exportSkipSegments();
  } catch {
    json = '{}';
  }
  const count = Object.keys(JSON.parse(json || '{}')).length;
  const el = dialog('片头片尾跳过记录', `
    <p>已保存 ${count} 条片头片尾跳过设置。可导出 JSON 备份到另一台设备，或粘贴其它设备的 JSON 导入（同键以导入为准）。</p>
    <textarea id="ss-json" class="dialog__textarea" rows="10" style="width:100%;resize:vertical;font-family:monospace;font-size:12px">${json.replace(/</g, '&lt;')}</textarea>
    <div class="dialog__actions" style="display:flex;gap:8px;margin-top:12px;flex-wrap:wrap">
      <button class="btn-ghost" id="ss-copy">复制 JSON</button>
      <button class="btn-primary" id="ss-import">导入</button>
      <button class="btn-ghost" id="ss-clear" style="color:#e0483d">清空全部</button>
      <button class="btn-ghost" data-close>关闭</button>
    </div>`);
  el.querySelectorAll('[data-close]').forEach((b) => b.addEventListener('click', () => el.remove()));
  const box = el.querySelector<HTMLTextAreaElement>('#ss-json')!;
  el.querySelector('#ss-copy')?.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(box.value);
      showToast('已复制到剪贴板');
    } catch {
      box.select();
      showToast('请手动复制选中的 JSON');
    }
  });
  el.querySelector('#ss-import')?.addEventListener('click', async () => {
    try {
      const n = await importSkipSegments(box.value);
      showToast(`已导入 ${n} 条片头片尾记录`);
      el.remove();
    } catch (e) {
      showToast(`导入失败：${e instanceof Error ? e.message : String(e)}`);
    }
  });
  el.querySelector('#ss-clear')?.addEventListener('click', async () => {
    if (!window.confirm('确定清空全部片头片尾跳过记录？此操作不可撤销。')) return;
    await clearSkipSegments();
    showToast('已清空片头片尾记录');
    el.remove();
  });
}
