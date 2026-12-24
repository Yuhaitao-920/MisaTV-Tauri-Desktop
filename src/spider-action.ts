/** TVBox action 配置中心决策与猫源配置桥（对齐上游 ui/spider_action_opener.dart
 * 与 models/spider_action.dart）。
 *
 * 条目是「源自己的配置中心」时按原生方式处理，不进详情：
 *   · 条目带 action（TVBox 原生链路）：调 spider.action(action)，蜘蛛返回 web / msg；
 *   · 猫源（nodecat）配置中心：bundle 只给一张指向自己 /website 的二维码，
 *     桌面端扫码没意义，直接用内置浏览器打开那个页面，并在页面关闭后导回
 *     default.db.json 的纯 cookie 型网盘凭据。
 *   · 无 action 但名字像配置项：web 地址在 id/remarks 里，或 vod_id 本身就是 action 名。
 */

export interface SpiderActionItem {
  id?: string | null;
  name?: string | null;
  pic?: string | null;
  remarks?: string | null;
  action?: string | null;
  tag?: string | null;
}

export interface SpiderActionSite {
  key?: string | null;
  name?: string | null;
  api?: string | null;
  isJar?: boolean;
}

export interface CatConfigWebsite {
  url: string;
  path: string;
}

export interface SpiderActionDecision {
  handled: boolean;
  kind: 'catWebsite' | 'action' | 'web' | 'msg' | 'none';
  url?: string;
  path?: string;
  action?: string;
  title?: string;
  mode?: 'browser' | 'view';
  catId?: string;
  reason?: string;
}

/** 配置项名称特征（对齐上游 looksLikeConfig）。 */
const CONFIG_NAME_RE = /配置|网页|登录|网盘|云盘|扫码|管理|排序|线路/;

function cleanPic(pic?: string | null): string {
  const raw = (pic ?? '').trim();
  if (!raw) return '';
  // 上游 VodItem.cleanPic：去掉 `;ext` / `|ext` 尾缀。
  return raw.split(';')[0].split('|')[0].trim();
}

function httpUrl(raw?: string | null): string {
  const s = (raw ?? '').trim();
  if (!s) return '';
  try {
    const u = new URL(s);
    return u.protocol === 'http:' || u.protocol === 'https:' ? s : '';
  } catch {
    return '';
  }
}

/** 猫源 /website 配置中心地址（对齐上游 catConfigWebsiteOf）。 */
export function catConfigWebsiteOf(item: SpiderActionItem): CatConfigWebsite | null {
  const pic = cleanPic(item.pic);
  if (!pic) return null;
  let u: URL;
  try {
    u = new URL(pic);
  } catch {
    return null;
  }
  const qrSuffix = '/api/config/qr';
  if (!u.pathname.endsWith(qrSuffix)) return null;
  const websiteAt = u.pathname.indexOf('/website/');
  if (websiteAt < 0) return null;
  const path = u.pathname.slice(websiteAt, u.pathname.length - qrSuffix.length);
  const url = `${u.protocol}//${u.host}${path}`;
  return { url, path };
}

/** 是否网盘配置源（对齐上游 isDriveConfigSource）。 */
export function isDriveConfigSource(site: SpiderActionSite): boolean {
  const api = (site.api ?? '').toLowerCase();
  if (api.includes('config')) return true;
  const label = `${site.key ?? ''} ${site.name ?? ''}`.toLowerCase();
  if (label.includes('config') || label.includes('配置中心') || label.includes('云盘配置') || label.includes('网盘配置')) {
    return true;
  }
  const driveLabel = label.includes('云盘') || label.includes('网盘');
  return driveLabel && label.includes('配置');
}

/** 是否 JAR 源（对齐上游 SourceBean.isJarSpider）。 */
export function isJarApi(api?: string | null): boolean {
  const a = (api ?? '').trim().toLowerCase();
  return /\.(jar|dex)(\?|;|$)/.test(a) || a.includes('csp_') || a.includes('wex');
}

/** 从 nodecat://<32hex> 提取猫源 id。 */
export function catIdOfSite(api?: string | null): string {
  const a = (api ?? '').trim();
  if (!a.toLowerCase().startsWith('nodecat://')) return '';
  const host = a.slice('nodecat://'.length).split('/')[0].trim();
  return /^[0-9a-f]{32}$/i.test(host) ? host : '';
}

/** 决策一次条目点击是否应由配置中心链路处理。 */
export function decideSpiderAction(args: {
  item: SpiderActionItem;
  site?: SpiderActionSite | null;
  jar?: boolean;
}): SpiderActionDecision {
  const item = args.item;
  const site = args.site ?? null;
  const name = (item.name ?? '').trim();
  const id = (item.id ?? '').trim();
  const action = (item.action ?? '').trim();
  const title = name || '配置中心';

  if ((site?.api ?? '').toLowerCase().startsWith('nodecat://')) {
    const cfg = catConfigWebsiteOf(item);
    if (cfg) {
      return {
        handled: true,
        kind: 'catWebsite',
        url: cfg.url,
        path: cfg.path,
        title,
        mode: 'view',
        catId: catIdOfSite(site?.api),
      };
    }
  }

  const jar = args.jar ?? isJarApi(site?.api);
  // Windows 上 JAR 网盘配置源可交 JVM 桥；普通 JAR 配置中心由宿主处理。
  if (action) {
    return { handled: true, kind: 'action', action, title };
  }

  const looksLikeConfig = CONFIG_NAME_RE.test(name);
  if (!looksLikeConfig) {
    return { handled: false, kind: 'none', reason: '普通条目' };
  }

  const idUrl = httpUrl(id);
  if (idUrl) {
    return { handled: true, kind: 'web', url: idUrl, title };
  }

  const remarksUrl = httpUrl(item.remarks);
  if (remarksUrl) {
    return { handled: true, kind: 'web', url: remarksUrl, title };
  }

  const looksLikeActionName =
    id.length > 0 && id.length <= 24 && !id.includes('/') && !/^\d+$/.test(id);
  if (looksLikeActionName && jar) {
    return { handled: true, kind: 'action', action: id, title };
  }
  return { handled: false, kind: 'none', reason: '无可用配置入口' };
}

/** 解析 spider.action 返回值（对齐 models/spider_action.dart）。 */
export function parseSpiderWebResult(raw: string | { web?: string; msg?: string } | null | undefined): {
  web: string;
  msg: string;
} {
  if (!raw) return { web: '', msg: '' };
  if (typeof raw === 'object') {
    return { web: httpUrl(raw.web) || '', msg: (raw.msg ?? '').trim() };
  }
  const text = raw.trim();
  if (httpUrl(text)) return { web: text, msg: '' };
  return { web: '', msg: text };
}
