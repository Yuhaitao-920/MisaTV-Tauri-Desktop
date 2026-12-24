/**
 * 搜索结果同名跨源候选（对齐上游 `ui/pages/search_page.dart::_variantsFor`
 * + `ui/widgets/source_variants_sheet.dart`）。
 *
 * 搜索结果按「片名 + 年份」去重成一张卡；点击卡片时把未去重原始条目摊开，
 * 让用户自己比较线路 / 备注 / 来源后选一个进入详情。必须用候选自己的
 * `source` + `id`，绝不能把代表卡的 id 带到其它源。
 */
import { searchDedupeKey } from './matching-rules';

export interface VariantItem {
  id: string;
  name: string;
  source?: string | null;
  sourceName?: string | null;
  year?: string | number | null;
  remarks?: string | null;
  type?: string | null;
  typeName?: string | null;
}

export function variantIdentity(item: VariantItem): string {
  return `${item.source ?? ''}\u0000${item.id}`;
}

export function posterKey(item: VariantItem): string {
  return `${item.source ?? ''}\u0000${item.id}\u0000${item.name}\u0000${item.year ?? ''}`;
}

/** 按片名 + 年份归组，按来源名 / 备注稳定排序，当前源排在前面。 */
export function variantsFor<T extends VariantItem>(
  item: T,
  rawItems: readonly T[],
  currentSourceKey = item.source ?? '',
): T[] {
  const key = searchDedupeKey(item.name, item.year ? String(item.year) : '');
  const seen = new Set<string>();
  const out: T[] = [];
  for (const candidate of rawItems) {
    const cKey = searchDedupeKey(candidate.name, candidate.year ? String(candidate.year) : '');
    if (cKey !== key) continue;
    const id = variantIdentity(candidate);
    if (seen.has(id)) continue;
    seen.add(id);
    out.push(candidate);
  }
  if (out.length === 0) return [item];
  out.sort((a, b) => {
    const aCur = (a.source ?? '') === currentSourceKey ? 0 : 1;
    const bCur = (b.source ?? '') === currentSourceKey ? 0 : 1;
    if (aCur !== bCur) return aCur - bCur;
    const bySource = (a.sourceName ?? a.source ?? '').localeCompare(b.sourceName ?? b.source ?? '');
    if (bySource !== 0) return bySource;
    return (a.remarks ?? '').localeCompare(b.remarks ?? '');
  });
  return out;
}

export function variantSubtitle(item: VariantItem): string {
  return [
    item.year ? String(item.year) : '',
    item.remarks ?? '',
    item.typeName ?? item.type ?? '',
  ].filter(Boolean).join(' · ');
}

export function variantSourceLabel(item: VariantItem): string {
  return item.sourceName || item.source || '未知来源';
}
