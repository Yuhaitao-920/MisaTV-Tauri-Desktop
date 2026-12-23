/**
 * 跨源关联账本面板（对齐上游 `lib/services/matching/association_store.dart`）。
 *
 * 按成员 + 订阅隔离；人工决定优先于自动建议；撤销栈有界（20）；无痕不写盘。
 */

import { invoke } from '@tauri-apps/api/core';

export type AssociationStateName = 'candidate' | 'confirmed' | 'rejected' | 'split';
export type AssociationEvidenceName = 'weakEvidence' | 'trustedMetadata' | 'human';

export interface AssociationDecision {
  id: string;
  memberKey: string;
  subscriptionKey: string;
  canonicalKey: string;
  pairKey: string;
  siteKey: string;
  flag: string;
  episodeName: string;
  sourceTitle?: string;
  sourceSiteKey?: string;
  sourceFlag?: string;
  sourceEpisodeName?: string;
  state: AssociationStateName;
  decidedBy: AssociationEvidenceName;
  updatedAtMs: number;
  originalTargetKey?: string | null;
}

export interface AssociationStoreData {
  decisions: AssociationDecision[];
  undoStack: AssociationDecision[][];
}

export const STATE_LABEL: Record<AssociationStateName, string> = {
  candidate: '候选',
  confirmed: '已确认',
  rejected: '已拒绝',
  split: '已拆分',
};

export const EVIDENCE_LABEL: Record<AssociationEvidenceName, string> = {
  weakEvidence: '弱证据',
  trustedMetadata: '可信元数据',
  human: '人工决定',
};

export function emptyAssociationStore(): AssociationStoreData {
  return { decisions: [], undoStack: [] };
}

export async function associationDecide(
  state: AssociationStoreData,
  decision: AssociationDecision,
  incognito = false,
): Promise<AssociationStoreData> {
  return invoke('association_decide', {
    stateJson: JSON.stringify(state),
    decisionJson: JSON.stringify(decision),
    incognito,
  });
}

export async function associationSuggest(
  state: AssociationStoreData,
  suggestion: AssociationDecision,
  incognito = false,
): Promise<AssociationStoreData> {
  return invoke('association_suggest', {
    stateJson: JSON.stringify(state),
    suggestionJson: JSON.stringify(suggestion),
    incognito,
  });
}

export async function associationUndo(state: AssociationStoreData): Promise<AssociationStoreData> {
  return invoke('association_undo', { stateJson: JSON.stringify(state) });
}

export async function associationBook(
  state: AssociationStoreData,
  memberKey: string,
  subscriptionKey: string,
): Promise<{ book: AssociationDecision[]; undoDepth: number }> {
  return invoke('association_list', {
    stateJson: JSON.stringify(state),
    memberKey,
    subscriptionKey,
  });
}

export function associationSummary(data: AssociationStoreData): {
  total: number;
  confirmed: number;
  rejected: number;
  split: number;
  candidate: number;
  undoDepth: number;
} {
  const out = { total: data.decisions.length, confirmed: 0, rejected: 0, split: 0, candidate: 0, undoDepth: data.undoStack.length };
  for (const d of data.decisions) {
    if (d.state === 'confirmed') out.confirmed++;
    else if (d.state === 'rejected') out.rejected++;
    else if (d.state === 'split') out.split++;
    else out.candidate++;
  }
  return out;
}

const esc = (v: string) =>
  String(v ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);

/** 打开跨源关联账本弹窗，人工决定 / 撤销均走后端纯逻辑并回调新账本。 */
export function openAssociationPanel(
  initial: AssociationStoreData,
  opts: {
    memberKey: string;
    subscriptionKey: string;
    incognito?: boolean;
    onChange: (next: AssociationStoreData) => void;
  },
): void {
  const mask = document.createElement('div');
  mask.className = 'dlg-mask';
  let current = initial;

  const render = () => {
    const sum = associationSummary(current);
    const shown = current.decisions.filter(
      (d) => d.memberKey === opts.memberKey && d.subscriptionKey === opts.subscriptionKey,
    );
    mask.innerHTML = `<div class="dlg-card" style="max-width:720px">
      <div class="dlg-title">跨源关联账本</div>
      <div class="dlg-sub">按成员与订阅隔离；人工决定不会被自动建议覆盖（对齐上游 association_store.dart）</div>
      <div class="dlg-field" style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
        <span class="setting-chip">共 ${sum.total} 条</span>
        <span class="setting-chip">已确认 ${sum.confirmed}</span>
        <span class="setting-chip">已拒绝 ${sum.rejected}</span>
        <span class="setting-chip">已拆分 ${sum.split}</span>
        <span class="setting-chip">候选 ${sum.candidate}</span>
        <button class="btn-ghost" data-assoc-undo ${sum.undoDepth === 0 ? 'disabled' : ''}>撤销人工决定 (${sum.undoDepth})</button>
      </div>
      <div class="dlg-field" style="max-height:360px;overflow:auto;display:flex;flex-direction:column;gap:8px">
        ${shown.length === 0 ? '<div class="empty__msg" style="padding:18px">当前成员与订阅暂无关联决定</div>' : shown.map((d, i) => `
          <div style="border:1px solid var(--divider);border-radius:10px;padding:9px 11px;background:var(--card-2,transparent)">
            <div style="font-size:13px;font-weight:600">${esc(d.sourceTitle || d.canonicalKey || d.pairKey)}</div>
            <div style="font-size:11px;color:var(--text-dim);margin-top:3px">${esc(d.siteKey)} · ${esc(d.episodeName)} → ${esc(d.pairKey)}</div>
            <div style="font-size:11px;color:var(--text-faint);margin-top:3px">${STATE_LABEL[d.state] ?? d.state} · ${EVIDENCE_LABEL[d.decidedBy] ?? d.decidedBy}${d.originalTargetKey ? ` · 原目标 ${esc(d.originalTargetKey)}` : ''}</div>
            <div style="display:flex;gap:6px;margin-top:7px">
              <button class="btn-ghost" data-assoc-act="confirmed" data-idx="${i}">确认</button>
              <button class="btn-ghost" data-assoc-act="rejected" data-idx="${i}">拒绝</button>
              <button class="btn-ghost" data-assoc-act="split" data-idx="${i}">拆分</button>
            </div>
          </div>`).join('')}
      </div>
      <div class="dlg-actions"><button class="btn-primary" data-assoc-close>关闭</button></div>
    </div>`;

    mask.querySelector('[data-assoc-close]')?.addEventListener('click', () => mask.remove());
    mask.querySelector('[data-assoc-undo]')?.addEventListener('click', () => {
      void associationUndo(current).then((next) => {
        current = next;
        opts.onChange(next);
        render();
      });
    });
    mask.querySelectorAll<HTMLElement>('[data-assoc-act]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const idx = Number(btn.dataset.idx ?? -1);
        const item = shown[idx];
        if (!item) return;
        const act = btn.dataset.assocAct as AssociationStateName;
        const dec: AssociationDecision = { ...item, state: act };
        void associationDecide(current, dec, Boolean(opts.incognito)).then((next) => {
          current = next;
          opts.onChange(next);
          render();
        });
      });
    });
  };

  render();
  document.body.appendChild(mask);
}
