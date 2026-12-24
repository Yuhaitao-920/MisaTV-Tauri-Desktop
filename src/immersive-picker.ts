/**
 * 沉浸 / TV 统一选择器与纵向焦点移动
 * （对齐上游 `lib/ui/immersive/immersive_picker.dart` + `tv_vertical_focus.dart`）。
 *
 * 替换原生弹出菜单：打开后焦点自动落在当前选中项，方向键上下移动，
 * Enter / 点击选中，Esc / 返回键关闭；纵向移动按相邻行 + 最近列对齐。
 */

export interface ImmersiveOption<T> {
  label: string;
  value: T;
}

const FOCUSABLE_SELECTOR = '[data-tv-focusable],button:not([disabled]),[tabindex="0"]';

function visibleRect(el: HTMLElement): DOMRect | null {
  if (!el.isConnected) return null;
  const style = window.getComputedStyle(el);
  if (style.display === 'none' || style.visibility === 'hidden') return null;
  const r = el.getBoundingClientRect();
  if (r.width <= 0 || r.height <= 0 || !Number.isFinite(r.top)) return null;
  return r;
}

/** 在当前区域内按上下方向寻找相邻行最近列的焦点节点；仅在区域内移动。 */
export function moveTvRow(area: HTMLElement, down: boolean): boolean {
  const active = document.activeElement as HTMLElement | null;
  if (!active || active === document.body || !area.contains(active)) return false;
  const from = visibleRect(active);
  if (!from) return false;
  const fromCenterY = from.top + from.height / 2;
  const fromCenterX = from.left + from.width / 2;

  let best: HTMLElement | null = null;
  let bestRow = Number.POSITIVE_INFINITY;
  let bestColumn = Number.POSITIVE_INFINITY;
  for (const node of area.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)) {
    if (node === active || node.hasAttribute('disabled')) continue;
    const r = visibleRect(node);
    if (!r) continue;
    const dy = (r.top + r.height / 2 - fromCenterY) * (down ? 1 : -1);
    if (dy < (from.height + r.height) * 0.35) continue;
    const dx = Math.abs(r.left + r.width / 2 - fromCenterX);
    if (dy < bestRow - 10 || (Math.abs(dy - bestRow) <= 10 && dx < bestColumn)) {
      best = node;
      bestRow = dy;
      bestColumn = dx;
    }
  }
  if (!best) return false;
  best.focus();
  best.scrollIntoView({ block: down ? 'end' : 'start', inline: 'nearest' });
  return true;
}

export function showImmersivePicker<T>(
  title: string,
  options: ImmersiveOption<T>[],
  selected?: T,
  host: HTMLElement = document.body,
): Promise<T | null> {
  return new Promise((resolve) => {
    if (!options.length) {
      resolve(null);
      return;
    }
    let initial = options.findIndex((o) => o.value === selected);
    if (initial < 0) initial = 0;

    const overlay = document.createElement('div');
    overlay.className = 'immersive-picker';
    overlay.style.cssText = [
      'position:fixed', 'inset:0', 'z-index:200',
      'display:flex', 'align-items:center', 'justify-content:center',
      'background:rgba(0,0,0,0.66)',
    ].join(';');
    const dialog = document.createElement('div');
    dialog.setAttribute('role', 'dialog');
    dialog.setAttribute('aria-label', title);
    dialog.tabIndex = -1;
    dialog.style.cssText = [
      'background:#191C22', 'border:1px solid rgba(255,255,255,0.22)',
      'border-radius:16px', 'width:min(520px,92vw)', 'max-height:560px',
      'display:flex', 'flex-direction:column', 'overflow:hidden',
      'box-shadow:0 12px 30px rgba(0,0,0,0.42)',
    ].join(';');
    const head = document.createElement('div');
    head.textContent = title;
    head.style.cssText = 'padding:22px 24px 12px;font-size:20px;font-weight:800;color:#fff;';
    const list = document.createElement('div');
    list.style.cssText = 'padding:0 12px 14px;overflow-y:auto;';
    dialog.append(head, list);
    overlay.appendChild(dialog);

    const buttons: HTMLButtonElement[] = [];
    let settled = false;
    const finish = (value: T | null) => {
      if (settled) return;
      settled = true;
      overlay.remove();
      resolve(value);
    };

    options.forEach((option, index) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.setAttribute('data-tv-focusable', '');
      btn.textContent = option.label;
      const isSelected = option.value === selected;
      btn.style.cssText = [
        'display:flex', 'align-items:center', 'justify-content:space-between',
        'width:100%', 'margin:3px 0', 'padding:14px 16px',
        'border-radius:8px', 'border:3px solid transparent',
        'background:' + (isSelected ? 'rgba(255,255,255,0.07)' : 'transparent'),
        'color:#fff', 'font-size:15px', 'font-weight:' + (isSelected ? '800' : '600'),
        'cursor:pointer', 'text-align:left',
      ].join(';');
      btn.addEventListener('focus', () => {
        btn.style.borderColor = 'var(--accent, #5b9dff)';
        btn.style.boxShadow = '0 12px 30px rgba(0,0,0,0.42)';
      });
      btn.addEventListener('blur', () => {
        btn.style.borderColor = 'transparent';
        btn.style.boxShadow = 'none';
      });
      btn.addEventListener('click', () => finish(option.value));
      list.appendChild(btn);
      buttons.push(btn);
    });

    overlay.addEventListener('click', (e) => {
      if (e.target === overlay) finish(null);
    });
    dialog.addEventListener('keydown', (e) => {
      const idx = buttons.indexOf(document.activeElement as HTMLButtonElement);
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault();
        const delta = e.key === 'ArrowDown' ? 1 : -1;
        const next = Math.max(0, Math.min(buttons.length - 1, (idx < 0 ? initial : idx) + delta));
        buttons[next].focus();
      } else if (e.key === 'Escape' || e.key === 'Backspace') {
        e.preventDefault();
        finish(null);
      } else if (e.key === 'Enter' && idx >= 0) {
        e.preventDefault();
        finish(options[idx].value);
      }
    });
    host.appendChild(overlay);
    buttons[initial].focus();
  });
}
