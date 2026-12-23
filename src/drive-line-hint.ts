/**
 * 网盘线路提示与登录门禁（移植上游 `services/drive/drive_line_hint.dart`）。
 *
 * 回答三个问题：这条线路要登录哪个网盘？本机能不能直接扫码登录？
 * 没登录时能不能照常播？
 *
 * 关键边界：B 站线路 optional=true（ credentials 只是画质增强），
 * 绝不能弹登录窗阻断播放；UC 电视端令牌 needsToken 单独提示；
 * 未支持的网盘也不弹内置登录窗，只提示手动粘贴 Cookie。
 */

export interface DriveLineHint {
  provider: string;
  name: string;
  supported: boolean;
  webLogin: boolean;
  optional: boolean;
  needsToken: boolean;
}

interface HintRule {
  provider: string;
  name: string;
  patterns: RegExp[];
  supported: boolean;
  webLogin: boolean;
  optional: boolean;
}

const PROVIDER_NAMES: Record<string, string> = {
  quark: '夸克网盘',
  baidu: '百度网盘',
  uc: 'UC网盘',
  bili: '哔哩哔哩',
  '115': '115网盘',
  guangya: '光鸭云盘',
  thunder: '迅雷云盘',
};

/** 顺序即优先级：先认能扫码的三家，再认只能贴 Cookie 的站点。 */
const RULES: HintRule[] = [
  { provider: 'quark', name: PROVIDER_NAMES.quark, patterns: [/夸克/, /quark/i], supported: true, webLogin: true, optional: false },
  { provider: 'baidu', name: PROVIDER_NAMES.baidu, patterns: [/百度/, /baidu/i], supported: true, webLogin: true, optional: false },
  // 避免把 quark / uhd 之类误判成 UC。
  { provider: 'uc', name: PROVIDER_NAMES.uc, patterns: [/(^|[^a-z])uc([^a-z]|$)/i, /优视/], supported: true, webLogin: true, optional: false },
  // 哔哩要排在「115」之类数字规则之前，避免 B站 线路被别的规则抢走。
  { provider: 'bili', name: PROVIDER_NAMES.bili, patterns: [/^b\s*站/i, /bilibili/i, /(^|[^a-z])bili([^a-z]|$)/i, /哔哩/], supported: true, webLogin: false, optional: true },
  { provider: '115', name: PROVIDER_NAMES['115'], patterns: [/(^|[^0-9])115([^0-9]|$)/], supported: true, webLogin: false, optional: false },
  { provider: 'aliyun', name: '阿里云盘', patterns: [/阿里/, /aliyun/i, /(^|[^a-z])ali([^a-z]|$)/i], supported: false, webLogin: false, optional: false },
  { provider: 'pan123', name: '123 云盘', patterns: [/(^|[^0-9])123([^0-9]|$)/, /123盘/], supported: false, webLogin: false, optional: false },
  { provider: 'pan139', name: '移动云盘', patterns: [/(^|[^0-9])139([^0-9]|$)/, /移动云/], supported: false, webLogin: false, optional: false },
  { provider: 'pan189', name: '天翼云盘', patterns: [/(^|[^0-9])189([^0-9]|$)/, /天翼/], supported: false, webLogin: false, optional: false },
  { provider: 'guangya', name: PROVIDER_NAMES.guangya, patterns: [/光雅/, /光鸭/, /guangya/i], supported: true, webLogin: true, optional: false },
  { provider: 'thunder', name: PROVIDER_NAMES.thunder, patterns: [/迅雷/, /thunder/i, /xunlei/i], supported: true, webLogin: true, optional: false },
  { provider: 'pikpak', name: 'PikPak', patterns: [/pikpak/i], supported: false, webLogin: false, optional: false },
  { provider: 'magnet', name: '磁力链接', patterns: [/磁力/, /magnet/i], supported: false, webLogin: false, optional: false },
];

const UC_TOKEN_PATTERN = /token|高会|电视端|TV\s*授权/i;

function matchRule(text: string): DriveLineHint | null {
  const value = (text ?? '').trim();
  if (!value) return null;
  for (const rule of RULES) {
    if (rule.patterns.some((p) => p.test(value))) {
      return {
        provider: rule.provider,
        name: rule.name,
        supported: rule.supported,
        webLogin: rule.webLogin,
        optional: rule.optional,
        needsToken: false,
      };
    }
  }
  return null;
}

/** 线路名（如「夸克原画」「百度」「UC」）→ 需要的网盘。 */
export function driveHintFromFlag(flag: string | null | undefined): DriveLineHint | null {
  return matchRule(flag ?? '');
}

/** 蜘蛛失败文案 → 需要补登录的网盘；UC 文案含令牌要求时标记 needsToken。 */
export function driveHintFromMessage(message: string | null | undefined): DriveLineHint | null {
  const text = message ?? '';
  const hint = matchRule(text);
  if (!hint) return null;
  if (!hint.supported || hint.provider !== 'uc') return hint;
  if (!UC_TOKEN_PATTERN.test(text)) return hint;
  return { ...hint, needsToken: true };
}

/** 综合线路与文案：优先消息（更可信），其次线路名。 */
export function resolveDriveLineHint(args: {
  message?: string | null;
  flag?: string | null;
}): DriveLineHint | null {
  return driveHintFromMessage(args.message) ?? driveHintFromFlag(args.flag);
}

/** 是否需要弹登录窗阻断播放：optional（B 站）与不支持的网盘都不阻断。 */
export function shouldPromptDriveLogin(hint: DriveLineHint | null | undefined): boolean {
  return Boolean(hint && hint.supported && !hint.optional);
}

/** 登录提示文案：区分内置扫码、UC 电视端令牌与手动 Cookie。 */
export function driveLoginPromptText(hint: DriveLineHint): string {
  if (hint.needsToken) return `${hint.name} 需要电视端授权令牌，请在网盘设置中粘贴`;
  if (hint.webLogin) return `请登录${hint.name}后继续播放`;
  if (hint.supported) return `请在设置中粘贴${hint.name} Cookie 后继续播放`;
  return `该线路依赖${hint.name}，请手动配置凭据或换用其它线路`;
}
