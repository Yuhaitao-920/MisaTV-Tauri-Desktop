/**
 * 拼音 / 首字母标题匹配（对齐上游 `lib/ui/immersive/tv_pinyin_keyboard.dart::TvTitleIndex`）。
 *
 * 上游 TV 版用离线拼音键盘输入中文，桌面版已有系统输入法，因此把同一套字音表用于
 * 搜索联想与本地标题过滤：输入 `dianying` / `dy` / `diany` 都能命中「电影…」。
 * 匹配口径与上游一致：逐字符展开每个汉字的多音读法，支持全拼、音节前缀与首字母，
 * 并可搭配已输入的中文前缀 `prefix`（上游 `TvTitleIndex.matches(query, prefix: _text)`）。
 */
import { PINYIN_SYLLABLES } from './pinyin-data';

const CHAR_SYLLABLES = new Map<string, string[]>();
for (const [syllable, chars] of Object.entries(PINYIN_SYLLABLES)) {
  for (const ch of chars) {
    const list = CHAR_SYLLABLES.get(ch);
    if (list) list.push(syllable);
    else CHAR_SYLLABLES.set(ch, [syllable]);
  }
}

const ASCII = /[a-z0-9]/;

export interface PinyinTitleIndex {
  matches(query: string, prefix?: string): string[];
}

/** 构建标题索引，query 为小写拼音串，返回命中的原题列表。 */
export function buildPinyinIndex(titles: Iterable<string>): PinyinTitleIndex {
  const entries: Array<{ title: string; parts: string[][] }> = [];
  const seen = new Set<string>();
  for (const title of titles) {
    if (seen.has(title)) continue;
    seen.add(title);
    const parts: string[][] = [];
    for (const ch of title.toLowerCase()) {
      if (ASCII.test(ch)) parts.push([ch]);
      else if (ch.codePointAt(0)! >= 0x4e00) {
        parts.push(CHAR_SYLLABLES.get(ch) ?? []);
      }
    }
    if (parts.length) entries.push({ title, parts });
  }
  return {
    matches(query: string, prefix = ''): string[] {
      const text = query.toLowerCase().trim();
      if (!text) return [];
      const skip = prefix.replace(/[^a-zA-Z0-9\u4e00-\uffff]/g, '').length;
      const out: string[] = [];
      for (const { title, parts } of entries) {
        if (!title.startsWith(prefix)) continue;
        let offsets = new Set<number>([0]);
        let matched = false;
        for (let idx = skip; idx < parts.length; idx++) {
          const next = new Set<number>();
          for (const offset of offsets) {
            const rest = text.slice(offset);
            if (!rest) continue;
            for (const py of parts[idx]) {
              if (!py) continue;
              if (py.startsWith(rest)) next.add(text.length);
              if (rest.startsWith(py)) next.add(offset + py.length);
              if (rest.startsWith(py[0])) next.add(offset + 1);
            }
          }
          if (next.has(text.length)) { matched = true; break; }
          if (!next.size) break;
          offsets = next;
        }
        if (matched) out.push(title);
      }
      return out;
    },
  };
}

/** 便捷函数：判断单个标题是否命中拼音 / 首字母查询。 */
export function matchesPinyin(title: string, query: string, prefix = ''): boolean {
  return buildPinyinIndex([title]).matches(query, prefix).length > 0;
}
