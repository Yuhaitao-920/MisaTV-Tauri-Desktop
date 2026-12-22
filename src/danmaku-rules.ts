/**
 * 弹幕屏蔽词规则（对齐上游 `services/danmaku/danmaku_settings.dart`）：
 * `/.../` 按不区分大小写的正则处理，其余按子串包含匹配；非法正则忽略。
 */

export function normalizeDanmakuBlockWords(raw: string | string[] | undefined | null): string[] {
  const text = Array.isArray(raw) ? raw.join('\n') : (raw ?? '');
  const seen = new Set<string>();
  const out: string[] = [];
  for (const part of String(text).split(/[\n,;，；]+/)) {
    const word = part.trim();
    if (word && !seen.has(word)) {
      seen.add(word);
      out.push(word);
    }
    if (out.length >= 200) break;
  }
  return out;
}

export function isDanmakuBlocked(text: string, blockWords: readonly string[]): boolean {
  if (!blockWords.length || !text) return false;
  const lower = text.toLowerCase();
  for (const raw of blockWords) {
    const word = raw.trim();
    if (!word) continue;
    if (word.length > 2 && word.startsWith('/') && word.endsWith('/')) {
      try {
        if (new RegExp(word.slice(1, -1), 'i').test(text)) return true;
      } catch {
        // 非法正则忽略，不影响其他屏蔽词
      }
      continue;
    }
    if (lower.includes(word.toLowerCase())) return true;
  }
  return false;
}
