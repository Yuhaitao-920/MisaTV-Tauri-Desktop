/**
 * 悬停跑马灯文本（对齐上游 `ui/widgets/hover_marquee_text.dart`）。
 *
 * 标题放不下、被省略号截断时，鼠标移到卡片上自动横向循环滚动显示完整标题。
 * - 未悬停 / 文本放得下：和普通 Text 一样（超出按省略号截断）。
 * - 悬停且被截断：保持原文本块高度，改为单行循环滚动。
 * - 触摸设备没有鼠标悬停，保持普通 Text 行为。
 */

export const DEFAULT_MARQUEE_SPEED = 36; // 逻辑像素/秒
export const DEFAULT_MARQUEE_GAP = 36; // 首尾循环空白间距（逻辑像素）
export const MIN_MARQUEE_DURATION_MS = 1200;

export function marqueeDurationMs(
  textWidth: number,
  speed = DEFAULT_MARQUEE_SPEED,
  gap = DEFAULT_MARQUEE_GAP,
): number {
  const safeSpeed = Math.max(1, speed);
  const distance = Math.max(0, textWidth) + Math.max(0, gap);
  return Math.max(MIN_MARQUEE_DURATION_MS, Math.round((distance / safeSpeed) * 1000));
}

export function shouldStartMarquee(
  el: HTMLElement,
  hovered: boolean,
  maxLines = 1,
  coarsePointer = false,
): boolean {
  if (!hovered || coarsePointer || maxLines !== 1) return false;
  if (el.dataset.marqueeDisabled === '1') return false;
  return el.scrollWidth > el.clientWidth + 1 && el.clientWidth > 0;
}

/** 文本节点替换成双份无缝滚动轨道，并记下原文以便还原。 */
function startTrack(el: HTMLElement, durationMs: number, shiftPx: number): void {
  if (el.dataset.marquee === 'on') return;
  const text = el.textContent ?? '';
  if (!text) return;
  el.dataset.marqueeOriginal = text;
  el.dataset.marquee = 'on';
  el.style.setProperty('--marquee-duration', `${durationMs}ms`);
  el.style.setProperty('--marquee-shift', `${shiftPx}px`);
  el.classList.add('marquee-active');
  const track = document.createElement('span');
  track.className = 'marquee-track';
  const a = document.createElement('span');
  a.className = 'marquee-copy';
  a.textContent = text;
  const b = document.createElement('span');
  b.className = 'marquee-copy';
  b.textContent = text;
  b.setAttribute('aria-hidden', 'true');
  track.append(a, b);
  el.replaceChildren(track);
}

function stopTrack(el: HTMLElement): void {
  if (el.dataset.marquee !== 'on') return;
  const original = el.dataset.marqueeOriginal ?? '';
  delete el.dataset.marquee;
  delete el.dataset.marqueeOriginal;
  el.style.removeProperty('--marquee-duration');
  el.style.removeProperty('--marquee-shift');
  el.classList.remove('marquee-active');
  el.textContent = original;
}

interface MarqueeState {
  active: HTMLElement | null;
}

/**
 * 事件委托安装：整张卡片（海报卡 / 频道卡 / 选集按钮）悬停即可触发内部标题滚动。
 * 返回清理函数，避免重复安装监听。
 */
export function installHoverMarquee(root: ParentNode = document): () => void {
  const state: MarqueeState = { active: null };
  const selector = '.poster__title, .live-tile__name, .resume-card__title, .list-row__title';
  const hostSelector = '.poster, .live-tile, .resume-card, .list-row';
  const coarse = () =>
    typeof window !== 'undefined' && window.matchMedia?.('(pointer: coarse)').matches === true;

  const titleOf = (target: EventTarget | null): HTMLElement | null => {
    if (!(target instanceof HTMLElement)) return null;
    const host = target.closest(hostSelector);
    if (host) return host.querySelector<HTMLElement>(selector);
    return target.closest<HTMLElement>(selector);
  };

  const onEnter = (ev: Event) => {
    const el = titleOf(ev.target);
    if (!el || el === state.active) return;
    if (state.active) stopTrack(state.active);
    state.active = null;
    if (!shouldStartMarquee(el, true, 1, coarse())) return;
    const duration = marqueeDurationMs(el.scrollWidth, DEFAULT_MARQUEE_SPEED, DEFAULT_MARQUEE_GAP);
    startTrack(el, duration, el.scrollWidth + DEFAULT_MARQUEE_GAP);
    state.active = el;
  };

  const onLeave = (ev: Event) => {
    const target = titleOf(ev.target);
    if (!target || target !== state.active) return;
    const related = (ev as MouseEvent).relatedTarget;
    if (related instanceof HTMLElement && related.closest(hostSelector)) return;
    stopTrack(state.active);
    state.active = null;
  };

  root.addEventListener('mouseover', onEnter);
  root.addEventListener('mouseout', onLeave);
  return () => {
    root.removeEventListener('mouseover', onEnter);
    root.removeEventListener('mouseout', onLeave);
    if (state.active) stopTrack(state.active);
  };
}
