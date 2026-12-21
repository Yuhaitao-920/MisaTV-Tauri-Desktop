/**
 * 沉浸标题字体（对齐上游 services/fonts/hero_fonts.dart + hero_title_style.dart）。
 *
 * 上游按「地区 × 类型」把字体分成 47 个槽位，字体不随包内置，用户在设置页下载
 * 或导入本地字体后才生效；沉浸标题按片名稳定散列从已安装候选里选一个，一个都没
 * 装则按地区回退。本模块用 Web Font 实现同样的语义：
 * - 字体包元数据（role/group/title/tagline/url）与上游一一对应；
 * - 「下载」走 FontFace API 从 jsDelivr/raw 加载 TTF（OFL 字体，不内置二进制）；
 * - 「导入本地字体」读用户选的 TTF/OTF 为 data URL 注册 FontFace；
 * - 已安装槽位 + 自定义 CSS 字体名存 localStorage，跨启动保持；
 * - 标题按地区（国家/原名/片名文字）+ 类型（题材标签）候选 + 稳定散列选择。
 *
 * 不修改任何影视源/解析逻辑，只作用于沉浸页标题的 CSS font-family。
 */

export type FontGroup = '中文' | '日本語' | '한국어' | 'Latin';

export interface HeroFontPack {
  role: string;
  group: FontGroup;
  title: string;
  tagline: string;
  url: string;
  fallbackUrl?: string;
}

const G = 'https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/';
const R = 'https://raw.githubusercontent.com/google/fonts/main/ofl/';

/** 47 个体字体包（对齐上游 heroFontPacks 全集）。 */
export const heroFontPacks: HeroFontPack[] = [
  { role: 'zhRomance', group: '中文', title: '宋楷 · 爱情文艺', tagline: '爱情 / 剧情 / 都市', url: G + 'zcoolxiaowei/ZCOOLXiaoWei-Regular.ttf', fallbackUrl: R + 'zcoolxiaowei/ZCOOLXiaoWei-Regular.ttf' },
  { role: 'zhBrush', group: '中文', title: '书法 · 古装武侠', tagline: '古装 / 武侠 / 仙侠', url: G + 'mashanzheng/MaShanZheng-Regular.ttf', fallbackUrl: R + 'mashanzheng/MaShanZheng-Regular.ttf' },
  { role: 'zhCrime', group: '中文', title: '龙藏行书 · 武侠江湖', tagline: '武侠 / 仙侠 / 江湖', url: G + 'longcang/LongCang-Regular.ttf', fallbackUrl: R + 'longcang/LongCang-Regular.ttf' },
  { role: 'zhHorror', group: '中文', title: '行草 · 恐怖志怪', tagline: '恐怖 / 志怪', url: G + 'zhimangxing/ZhiMangXing-Regular.ttf', fallbackUrl: R + 'zhimangxing/ZhiMangXing-Regular.ttf' },
  { role: 'zhWar', group: '中文', title: '窄黑 · 战争历史', tagline: '战争 / 历史', url: G + 'zcoolqingkehuangyou/ZCOOLQingKeHuangYou-Regular.ttf', fallbackUrl: R + 'zcoolqingkehuangyou/ZCOOLQingKeHuangYou-Regular.ttf' },
  { role: 'zhAnimation', group: '中文', title: '快乐体 · 动画喜剧', tagline: '动画 / 喜剧', url: G + 'zcoolkuaile/ZCOOLKuaiLe-Regular.ttf', fallbackUrl: R + 'zcoolkuaile/ZCOOLKuaiLe-Regular.ttf' },
  { role: 'zhKai', group: '中文', title: '霞鹜文楷 · 都市情感', tagline: '都市 / 情感', url: 'https://github.com/lxgw/LxgwWenKai/releases/download/v1.530/LXGWWenKai-Regular.ttf' },
  { role: 'zhPen', group: '中文', title: '毛草 · 恐怖手写', tagline: '恐怖 / 手写', url: G + 'liujianmaocao/LiuJianMaoCao-Regular.ttf', fallbackUrl: R + 'liujianmaocao/LiuJianMaoCao-Regular.ttf' },
  { role: 'zhModern', group: '中文', title: '霞鹜新晰黑 · 都市犯罪', tagline: '都市 / 犯罪', url: 'https://github.com/lxgw/LxgwNeoXiHei/releases/download/v1.309/LXGWNeoXiHei.ttf' },
  { role: 'zhJianghu', group: '中文', title: '漓雨手书 · 江湖毛笔', tagline: '江湖 / 毛笔', url: 'https://github.com/InkPantherType/LiyuShoushu/releases/download/v0.107/LiyuShoushu.ttf' },
  { role: 'zhSong', group: '中文', title: '霞鹜新致宋 · 年代正剧', tagline: '年代 / 正剧', url: 'https://github.com/lxgw/LxgwNeoZhiSong/releases/download/v1.071/LXGWNeoZhiSong.ttf' },
  { role: 'jaCrime', group: '日本語', title: '毛笔 · 犯罪惊悚', tagline: '犯罪 / 惊悚', url: G + 'yujisyuku/YujiSyuku-Regular.ttf', fallbackUrl: R + 'yujisyuku/YujiSyuku-Regular.ttf' },
  { role: 'jaDrama', group: '日本語', title: '明朝 · 剧情文艺', tagline: '剧情 / 文艺', url: G + 'shipporiminchob1/ShipporiMinchoB1-ExtraBold.ttf', fallbackUrl: R + 'shipporiminchob1/ShipporiMinchoB1-ExtraBold.ttf' },
  { role: 'jaAnimation', group: '日本語', title: '装饰黑 · 动画', tagline: '动画', url: G + 'delagothicone/DelaGothicOne-Regular.ttf', fallbackUrl: R + 'delagothicone/DelaGothicOne-Regular.ttf' },
  { role: 'jaComedy', group: '日本語', title: '手写黑 · 喜剧', tagline: '喜剧', url: G + 'rocknrollone/RocknRollOne-Regular.ttf', fallbackUrl: R + 'rocknrollone/RocknRollOne-Regular.ttf' },
  { role: 'jaWar', group: '日本語', title: '古籍明朝 · 战争历史', tagline: '战争 / 历史', url: G + 'zenantique/ZenAntique-Regular.ttf', fallbackUrl: R + 'zenantique/ZenAntique-Regular.ttf' },
  { role: 'jaScifi', group: '日本語', title: '点阵体 · 科幻', tagline: '科幻', url: G + 'dotgothic16/DotGothic16-Regular.ttf', fallbackUrl: R + 'dotgothic16/DotGothic16-Regular.ttf' },
  { role: 'jaBrushBold', group: '日本語', title: '太笔 · 时代剧', tagline: '时代剧', url: G + 'yujiboku/YujiBoku-Regular.ttf', fallbackUrl: R + 'yujiboku/YujiBoku-Regular.ttf' },
  { role: 'jaBrushLight', group: '日本語', title: '细毛笔 · 文艺', tagline: '文艺', url: G + 'yujimai/YujiMai-Regular.ttf', fallbackUrl: R + 'yujimai/YujiMai-Regular.ttf' },
  { role: 'jaOld', group: '日本語', title: '古籍明朝 · 悬疑', tagline: '悬疑', url: G + 'zenoldmincho/ZenOldMincho-Bold.ttf', fallbackUrl: R + 'zenoldmincho/ZenOldMincho-Bold.ttf' },
  { role: 'jaCute', group: '日本語', title: '圆手写 · 治愈', tagline: '治愈', url: G + 'hachimarupop/HachiMaruPop-Regular.ttf', fallbackUrl: R + 'hachimarupop/HachiMaruPop-Regular.ttf' },
  { role: 'jaPop', group: '日本語', title: '街头 POP · 喜剧', tagline: '喜剧', url: G + 'mochiypopone/MochiyPopOne-Regular.ttf', fallbackUrl: R + 'mochiypopone/MochiyPopOne-Regular.ttf' },
  { role: 'jaHand', group: '日本語', title: '手写 · 日记感', tagline: '日记感', url: G + 'yomogi/Yomogi-Regular.ttf', fallbackUrl: R + 'yomogi/Yomogi-Regular.ttf' },
  { role: 'jaDeco', group: '日本語', title: '装饰 · 奇幻', tagline: '奇幻', url: G + 'rampartone/RampartOne-Regular.ttf', fallbackUrl: R + 'rampartone/RampartOne-Regular.ttf' },
  { role: 'jaModern', group: '日本語', title: '现代明朝 · 剧情', tagline: '剧情', url: G + 'kaiseidecol/KaiseiDecol-Bold.ttf', fallbackUrl: R + 'kaiseidecol/KaiseiDecol-Bold.ttf' },
  { role: 'koDrama', group: '한국어', title: '明朝 · 剧情爱情', tagline: '剧情 / 爱情', url: G + 'nanummyeongjo/NanumMyeongjo-ExtraBold.ttf', fallbackUrl: R + 'nanummyeongjo/NanumMyeongjo-ExtraBold.ttf' },
  { role: 'koCrime', group: '한국어', title: '粗黑 · 犯罪悬疑', tagline: '犯罪 / 悬疑', url: G + 'blackhansans/BlackHanSans-Regular.ttf', fallbackUrl: R + 'blackhansans/BlackHanSans-Regular.ttf' },
  { role: 'koComedy', group: '한국어', title: '手写体 · 喜剧', tagline: '喜剧', url: G + 'dohyeon/DoHyeon-Regular.ttf', fallbackUrl: R + 'dohyeon/DoHyeon-Regular.ttf' },
  { role: 'koBrush', group: '한국어', title: '毛笔 · 古装', tagline: '古装', url: G + 'nanumbrushscript/NanumBrushScript-Regular.ttf', fallbackUrl: R + 'nanumbrushscript/NanumBrushScript-Regular.ttf' },
  { role: 'koPen', group: '한국어', title: '手写 · 文艺', tagline: '文艺', url: G + 'nanumpenscript/NanumPenScript-Regular.ttf', fallbackUrl: R + 'nanumpenscript/NanumPenScript-Regular.ttf' },
  { role: 'koCute', group: '한국어', title: '卡通 · 喜剧', tagline: '喜剧', url: G + 'jua/Jua-Regular.ttf', fallbackUrl: R + 'jua/Jua-Regular.ttf' },
  { role: 'koHand', group: '한국어', title: '手写 · 青春', tagline: '青春', url: G + 'gaegu/Gaegu-Bold.ttf', fallbackUrl: R + 'gaegu/Gaegu-Bold.ttf' },
  { role: 'koSerif', group: '한국어', title: '明朝 · 正剧', tagline: '正剧', url: G + 'gowunbatang/GowunBatang-Bold.ttf', fallbackUrl: R + 'gowunbatang/GowunBatang-Bold.ttf' },
  { role: 'latinAction', group: 'Latin', title: 'Anton · 动作犯罪', tagline: '动作 / 犯罪', url: G + 'anton/Anton-Regular.ttf', fallbackUrl: R + 'anton/Anton-Regular.ttf' },
  { role: 'latinRomance', group: 'Latin', title: 'Playfair · 爱情文艺', tagline: '爱情 / 文艺', url: G + 'playfairdisplay/PlayfairDisplay%5Bwght%5D.ttf', fallbackUrl: R + 'playfairdisplay/PlayfairDisplay%5Bwght%5D.ttf' },
  { role: 'latinScifi', group: 'Latin', title: 'Orbitron · 科幻', tagline: '科幻', url: G + 'orbitron/Orbitron%5Bwght%5D.ttf', fallbackUrl: R + 'orbitron/Orbitron%5Bwght%5D.ttf' },
  { role: 'latinHorror', group: 'Latin', title: 'Creepster · 恐怖', tagline: '恐怖', url: G + 'creepster/Creepster-Regular.ttf', fallbackUrl: R + 'creepster/Creepster-Regular.ttf' },
  { role: 'latinComedy', group: 'Latin', title: 'Bangers · 喜剧动画', tagline: '喜剧 / 动画', url: G + 'bangers/Bangers-Regular.ttf', fallbackUrl: R + 'bangers/Bangers-Regular.ttf' },
  { role: 'latinPoster', group: 'Latin', title: 'Archivo Black · 海报', tagline: '海报', url: G + 'archivoblack/ArchivoBlack-Regular.ttf', fallbackUrl: R + 'archivoblack/ArchivoBlack-Regular.ttf' },
  { role: 'latinEpic', group: 'Latin', title: 'Cinzel · 史诗', tagline: '史诗', url: G + 'cinzel/Cinzel%5Bwght%5D.ttf', fallbackUrl: R + 'cinzel/Cinzel%5Bwght%5D.ttf' },
  { role: 'latinSlab', group: 'Latin', title: 'Alfa Slab · 粗衬线', tagline: '粗衬线', url: G + 'alfaslabone/AlfaSlabOne-Regular.ttf', fallbackUrl: R + 'alfaslabone/AlfaSlabOne-Regular.ttf' },
  { role: 'latinGothic', group: 'Latin', title: '哥特 · 恐怖', tagline: '恐怖', url: G + 'unifrakturcook/UnifrakturCook-Bold.ttf', fallbackUrl: R + 'unifrakturcook/UnifrakturCook-Bold.ttf' },
  { role: 'latinType', group: 'Latin', title: '打字机 · 悬疑', tagline: '悬疑', url: G + 'courierprime/CourierPrime-Bold.ttf', fallbackUrl: R + 'courierprime/CourierPrime-Bold.ttf' },
  { role: 'latinRetro', group: 'Latin', title: '霓虹 · 科幻', tagline: '科幻', url: G + 'monoton/Monoton-Regular.ttf', fallbackUrl: R + 'monoton/Monoton-Regular.ttf' },
  { role: 'latinWestern', group: 'Latin', title: '西部 · 冒险', tagline: '西部 / 冒险', url: G + 'rye/Rye-Regular.ttf', fallbackUrl: R + 'rye/Rye-Regular.ttf' },
  { role: 'latinFat', group: 'Latin', title: 'Abril Fatface · 爱情', tagline: '爱情', url: G + 'abrilfatface/AbrilFatface-Regular.ttf', fallbackUrl: R + 'abrilfatface/AbrilFatface-Regular.ttf' },
  { role: 'latinDeco', group: 'Latin', title: '装饰艺术 · 剧情', tagline: '剧情', url: G + 'limelight/Limelight-Regular.ttf', fallbackUrl: R + 'limelight/Limelight-Regular.ttf' },
];

const INSTALLED_KEY = 'misatv.heroFonts.installed';
const FAMILY_PREFIX = 'MisatvHero-';

export function heroFontFamily(role: string): string {
  return FAMILY_PREFIX + role;
}

/** 已安装槽位（role 列表）。 */
export function installedHeroFonts(): string[] {
  try {
    const raw = localStorage.getItem(INSTALLED_KEY);
    if (!raw) return [];
    const v = JSON.parse(raw);
    return Array.isArray(v) ? v.filter((x) => typeof x === 'string') : [];
  } catch {
    return [];
  }
}

function saveInstalled(roles: string[]) {
  try { localStorage.setItem(INSTALLED_KEY, JSON.stringify(roles)); } catch { /* 忽略 */ }
}

/** 启动时把已安装槽位重新注册为 FontFace（data URL 存 localStorage，离线可用）。 */
export function restoreInstalledFonts() {
  const roles = installedHeroFonts();
  for (const role of roles) {
    const data = fontData(role);
    if (!data) continue;
    try {
      const face = new FontFace(heroFontFamily(role), `url(${data})`);
      void face.load().then((loaded) => { document.fonts.add(loaded); }).catch(() => {});
    } catch { /* 老 WebView 忽略 */ }
  }
}

function dataKey(role: string) { return `misatv.heroFonts.data.${role}`; }
function fontData(role: string): string | null {
  try { return localStorage.getItem(dataKey(role)); } catch { return null; }
}

/** 下载并注册一个字体包（主地址失败回退 fallback）。返回是否成功。 */
export async function downloadHeroFont(role: string): Promise<boolean> {
  const pack = heroFontPacks.find((p) => p.role === role);
  if (!pack) return false;
  const urls = [pack.url, pack.fallbackUrl].filter(Boolean) as string[];
  for (const url of urls) {
    try {
      const res = await fetch(url, { mode: 'cors' });
      if (!res.ok) continue;
      const blob = await res.blob();
      if (blob.size < 1024) continue;
      const dataUrl = await blobToDataUrl(blob);
      if (registerFontData(role, dataUrl)) return true;
    } catch { /* 试下一个地址 */ }
  }
  return false;
}

/** 导入本地字体文件（File → data URL 注册）。 */
export async function importHeroFont(role: string, file: File): Promise<boolean> {
  if (!/\.(ttf|otf|woff2?)$/i.test(file.name)) return false;
  try {
    const dataUrl = await blobToDataUrl(file);
    return registerFontData(role, dataUrl);
  } catch {
    return false;
  }
}

function registerFontData(role: string, dataUrl: string): boolean {
  try {
    const face = new FontFace(heroFontFamily(role), `url(${dataUrl})`);
    void face.load().then((loaded) => { document.fonts.add(loaded); }).catch(() => {});
    localStorage.setItem(dataKey(role), dataUrl);
    const installed = installedHeroFonts();
    if (!installed.includes(role)) saveInstalled([...installed, role]);
    return true;
  } catch {
    return false;
  }
}

function blobToDataUrl(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const fr = new FileReader();
    fr.onload = () => resolve(String(fr.result));
    fr.onerror = () => reject(new Error('read font failed'));
    fr.readAsDataURL(blob);
  });
}

/** 删除一个已安装字体（移除 FontFace + 本地数据）。 */
export function removeHeroFont(role: string) {
  try {
    for (const f of Array.from(document.fonts)) {
      if ((f as FontFace).family === heroFontFamily(role)) document.fonts.delete(f as FontFace);
    }
  } catch { /* 忽略 */ }
  try { localStorage.removeItem(dataKey(role)); } catch { /* 忽略 */ }
  saveInstalled(installedHeroFonts().filter((r) => r !== role));
}

type Region = 'china' | 'japan' | 'korea' | 'latin';
type Genre = 'horror' | 'war' | 'wuxia' | 'period' | 'crime' | 'scifi' | 'animation' | 'fantasy' | 'western' | 'action' | 'comedy' | 'romance' | 'modern' | 'drama';

function hasKana(s: string) { return /[\u3040-\u30ff]/.test(s); }
function hasHangul(s: string) { return /[\uac00-\ud7af]/.test(s); }
function hasCjk(s: string) { return /[\u4e00-\u9fff]/.test(s); }
function isLatin(s: string) { return /[A-Za-z]/.test(s) && !hasCjk(s) && !hasKana(s) && !hasHangul(s); }

/** 地区判定（对齐上游 _regionOf）。 */
export function heroRegion(countries: string[], original: string, title: string): Region {
  const has = (...keys: string[]) => countries.some((c) => keys.some((k) => c.includes(k)));
  if (has('日本', 'Japan')) return 'japan';
  if (has('韩国', '韓國', 'Korea')) return 'korea';
  if (has('中国', '中國', '大陆', '大陸', '内地', '內地', '香港', '台湾', '台灣', '澳门', '澳門', 'China')) return 'china';
  if (countries.length) return 'latin';
  if (hasKana(original) || hasKana(title)) return 'japan';
  if (hasHangul(original) || hasHangul(title)) return 'korea';
  if (isLatin(original) && !hasCjk(title)) return 'latin';
  return 'china';
}

/** 题材判定（对齐上游 _genreOf）。 */
export function heroGenre(genres: string[]): Genre {
  const has = (keys: string[]) => genres.some((g) => keys.some((k) => g.includes(k)));
  if (has(['恐怖', '志怪'])) return 'horror';
  if (has(['战争', '戰爭', '灾难', '災難'])) return 'war';
  if (has(['武侠', '武俠', '仙侠', '仙俠', '江湖', '功夫', '修真'])) return 'wuxia';
  if (has(['古装', '古裝', '历史', '歷史', '传记', '傳記', '年代', '民国', '民國', '宫廷', '宮廷'])) return 'period';
  if (has(['犯罪', '悬疑', '懸疑', '惊悚', '驚悚', '警匪'])) return 'crime';
  if (has(['科幻'])) return 'scifi';
  if (has(['动画', '動畫', '动漫', '動漫', '儿童', '兒童'])) return 'animation';
  if (has(['奇幻', '魔幻', '玄幻'])) return 'fantasy';
  if (has(['西部'])) return 'western';
  if (has(['动作', '動作', '冒险', '冒險'])) return 'action';
  if (has(['喜剧', '喜劇'])) return 'comedy';
  if (has(['爱情', '愛情'])) return 'romance';
  if (has(['都市', '职场', '職場', '商战', '商戰', '现代', '現代', '校园', '校園', '青春'])) return 'modern';
  return 'drama';
}

/** 地区 × 题材 → 候选字体 role（对齐上游 _candidatesOf，取最贴合的若干个）。 */
export function heroFontCandidates(region: Region, genre: Genre): string[] {
  const zh: Record<Genre, string[]> = {
    horror: ['zhHorror', 'zhPen'], war: ['zhWar', 'zhSong'], wuxia: ['zhJianghu', 'zhBrush', 'zhCrime'],
    period: ['zhJianghu', 'zhBrush', 'zhSong', 'zhKai'], crime: ['zhCrime', 'zhModern', 'zhSong'],
    scifi: ['zhModern', 'zhWar'], animation: ['zhAnimation', 'zhKai'], fantasy: ['zhJianghu', 'zhBrush', 'zhModern'],
    western: ['zhWar', 'zhModern'], action: ['zhModern', 'zhWar', 'zhKai'], comedy: ['zhAnimation', 'zhKai'],
    romance: ['zhRomance', 'zhKai'], modern: ['zhModern', 'zhSong', 'zhKai'], drama: ['zhModern', 'zhSong', 'zhKai'],
  };
  const ja: Record<Genre, string[]> = {
    horror: ['jaOld', 'jaCrime'], war: ['jaWar', 'jaBrushBold'], wuxia: ['jaBrushBold', 'jaOld'],
    period: ['jaBrushBold', 'jaDrama', 'jaOld'], crime: ['jaCrime', 'jaOld'], scifi: ['jaScifi', 'jaDeco'],
    animation: ['jaAnimation', 'jaPop'], fantasy: ['jaDeco', 'jaAnimation'], western: ['jaWar', 'jaModern'],
    action: ['jaAnimation', 'jaBrushBold'], comedy: ['jaComedy', 'jaPop', 'jaHand'], romance: ['jaBrushLight', 'jaDrama'],
    modern: ['jaModern', 'jaHand'], drama: ['jaDrama', 'jaModern'],
  };
  const ko: Record<Genre, string[]> = {
    horror: ['koCrime', 'koSerif'], war: ['koSerif', 'koCrime'], wuxia: ['koBrush', 'koSerif'],
    period: ['koSerif', 'koBrush'], crime: ['koCrime', 'koSerif'], scifi: ['koCrime', 'koSerif'],
    animation: ['koCute', 'koComedy'], fantasy: ['koBrush', 'koCute'], western: ['koSerif', 'koCrime'],
    action: ['koCrime', 'koComedy'], comedy: ['koComedy', 'koCute', 'koHand'], romance: ['koDrama', 'koPen'],
    modern: ['koDrama', 'koHand'], drama: ['koDrama', 'koSerif'],
  };
  const la: Record<Genre, string[]> = {
    horror: ['latinHorror', 'latinGothic'], war: ['latinEpic', 'latinSlab'], wuxia: ['latinEpic', 'latinDeco'],
    period: ['latinEpic', 'latinDeco'], crime: ['latinType', 'latinSlab'], scifi: ['latinScifi', 'latinRetro'],
    animation: ['latinComedy', 'latinPoster'], fantasy: ['latinDeco', 'latinGothic'], western: ['latinWestern', 'latinSlab'],
    action: ['latinAction', 'latinPoster'], comedy: ['latinComedy', 'latinFat'], romance: ['latinRomance', 'latinFat'],
    modern: ['latinPoster', 'latinSlab'], drama: ['latinDeco', 'latinPoster'],
  };
  const table = region === 'china' ? zh : region === 'japan' ? ja : region === 'korea' ? ko : la;
  return table[genre] ?? table.drama;
}

function stableHash(s: string): number {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619); }
  return h >>> 0;
}

/** 为标题选择字体：已安装候选中按片名稳定散列选一个，否则回退地区通用字体。
 *  返回 CSS font-family 字符串（含自定义字体名兜底），无则返回 null（用系统默认）。
 */
export function resolveHeroFontFamily(opts: {
  title: string;
  originalTitle?: string;
  genres?: string[];
  countries?: string[];
  customFamily?: string;
}): string | null {
  const custom = (opts.customFamily || '').trim();
  const installed = installedHeroFonts();
  const region = heroRegion(opts.countries ?? [], opts.originalTitle ?? '', opts.title);
  const genres = opts.genres ?? [];
  const candidates = genres.length
    ? heroFontCandidates(region, heroGenre(genres))
    : { china: ['zhSong', 'zhKai'], japan: ['jaDrama', 'jaModern'], korea: ['koDrama', 'koSerif'], latin: ['latinPoster', 'latinDeco'] }[region];
  const available = candidates.filter((r) => installed.includes(r));
  const chosen = available.length ? available[stableHash(opts.title) % available.length] : null;
  if (!chosen) return custom || null;
  const family = `"${heroFontFamily(chosen)}"`;
  return custom ? `${family}, ${custom}` : family;
}
