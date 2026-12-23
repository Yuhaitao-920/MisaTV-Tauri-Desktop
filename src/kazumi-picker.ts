/**
 * Kazumi 规则选择导入纯逻辑（对齐上游 `_KazumiRulePickerDialog`）。
 * 按名称排序、显示 `v版本` 与「已安装」、全选/全不选、仅导入勾选并覆盖更新。
 */

export interface KazumiIndexItem {
  name: string;
  version?: string | number;
}

export function kazumiRuleName(rule: Record<string, unknown>): string {
  const name = typeof rule.name === 'string' ? rule.name.trim() : '';
  return name;
}

export function kazumiRuleVersion(rule: Record<string, unknown>): string {
  const v = rule.version;
  if (typeof v === 'string' && v.trim()) return v.trim();
  if (typeof v === 'number' && Number.isFinite(v)) return String(v);
  return '?';
}

export function sortKazumiIndex(items: KazumiIndexItem[]): KazumiIndexItem[] {
  return items
    .filter((i) => kazumiRuleName(i as unknown as Record<string, unknown>))
    .map((i) => ({
      name: kazumiRuleName(i as unknown as Record<string, unknown>),
      version: kazumiRuleVersion(i as unknown as Record<string, unknown>),
    }))
    .sort((a, b) => a.name.localeCompare(b.name));
}

export function toggleKazumiSelection(
  selected: Set<string>, name: string, checked: boolean,
): Set<string> {
  const next = new Set(selected);
  if (checked) next.add(name);
  else next.delete(name);
  return next;
}

export function kazumiToggleAllLabel(selectedCount: number, total: number): string {
  return selectedCount === total && total > 0 ? '全不选' : '全选';
}

/** 仅导入勾选的规则并覆盖更新；未勾选的已安装规则原样保留。 */
export function mergeKazumiSelection(
  installed: Record<string, unknown>[],
  fetched: Record<string, unknown>[],
  selected: Set<string>,
): Record<string, unknown>[] {
  const out = installed.slice();
  for (const rule of fetched) {
    const name = kazumiRuleName(rule);
    if (!name || !selected.has(name)) continue;
    const idx = out.findIndex((r) => kazumiRuleName(r) === name);
    if (idx >= 0) out[idx] = rule;
    else out.push(rule);
  }
  return out;
}
