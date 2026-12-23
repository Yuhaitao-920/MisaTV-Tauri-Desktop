/**
 * 合并导出配置（对齐上游 `ui/pages/settings/dialogs.dart::_MergeExportDialog`）。
 * 默认勾选所有有正文的档案；空正文档案（多仓懒加载子仓）不可勾选。
 */
export interface ConfigProfile {
  id: string;
  name: string;
  url?: string;
  baseUrl?: string;
  rawJson: string;
  importedAt?: string;
  siteCount: number;
  liveCount: number;
}

export function profileHasContent(p: ConfigProfile): boolean {
  return (p.rawJson ?? '').trim().length > 0;
}

export function defaultMergeSelection(profiles: ConfigProfile[]): Set<string> {
  return new Set(profiles.filter(profileHasContent).map((p) => p.id));
}

export function toggleMergeSelection(
  selected: Set<string>, id: string, checked: boolean,
): Set<string> {
  const next = new Set(selected);
  if (checked) next.add(id);
  else next.delete(id);
  return next;
}

export function toggleAllMergeSelection(
  selected: Set<string>, profiles: ConfigProfile[],
): Set<string> {
  const selectable = profiles.filter(profileHasContent).map((p) => p.id);
  return selected.size === selectable.length ? new Set() : new Set(selectable);
}

export function mergeToggleAllLabel(selected: number, selectable: number): string {
  return selected === selectable && selectable > 0 ? '全不选' : '全选';
}

export function mergeProfileSubtitle(p: ConfigProfile): string {
  return `${p.siteCount ?? 0} 站点 · ${p.liveCount ?? 0} 直播`;
}

/** 按档案原始顺序返回选中有正文的 id，交给后端 exportMergedConfig。 */
export function mergeExportIds(profiles: ConfigProfile[], selected: Set<string>): string[] {
  return profiles.filter((p) => selected.has(p.id) && profileHasContent(p)).map((p) => p.id);
}
