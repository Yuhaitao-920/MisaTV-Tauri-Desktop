/**
 * 快捷键 / 滚轮调音量时短暂出现的音量提示（对齐上游 `lib/ui/widgets/volume_hud.dart`）。
 * 放在播放器容器内，显隐由调用方计时器控制；不拦截点击。
 */
export class VolumeHud {
  private el: HTMLElement;
  private timer: number | null = null;
  private readonly durationMs = 1600;

  constructor(private readonly container: HTMLElement) {
    this.el = document.createElement('div');
    this.el.className = 'volume-hud';
    this.el.setAttribute('aria-live', 'polite');
    this.el.style.cssText = [
      'position:absolute',
      'left:50%',
      'top:50%',
      'transform:translate(-50%,-50%)',
      'display:flex',
      'align-items:center',
      'gap:10px',
      'padding:10px 16px',
      'border-radius:18px',
      'background:rgba(0,0,0,0.62)',
      'color:#fff',
      'font-size:12px',
      'font-weight:600',
      'pointer-events:none',
      'opacity:0',
      'transition:opacity 160ms ease',
      'z-index:40',
    ].join(';');
    this.el.innerHTML = `<span class="volume-hud__icon"></span><span class="volume-hud__track" style="display:block;width:132px;height:4px;border-radius:3px;background:rgba(255,255,255,0.25);overflow:hidden"><span class="volume-hud__fill" style="display:block;height:100%;background:#fff;width:0%"></span></span><span class="volume-hud__pct">0%</span>`;
    this.container.appendChild(this.el);
  }

  private iconFor(volume: number): string {
    const speaker = '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"></polygon>';
    if (volume <= 0.001) {
      return `${speaker}<line x1="23" y1="9" x2="17" y2="15"></line><line x1="17" y1="9" x2="23" y2="15"></line></svg>`;
    }
    if (volume < 0.5) {
      return `${speaker}<path d="M15.54 8.46a5 5 0 0 1 0 7.07"></path></svg>`;
    }
    return `${speaker}<path d="M15.54 8.46a5 5 0 0 1 0 7.07"></path><path d="M19.07 4.93a10 10 0 0 1 0 14.14"></path></svg>`;
  }

  show(volume: number, autoHide = true): void {
    const v = Number.isFinite(volume) ? Math.max(0, Math.min(1, volume)) : 0;
    (this.el.querySelector('.volume-hud__icon') as HTMLElement).innerHTML = this.iconFor(v);
    (this.el.querySelector('.volume-hud__fill') as HTMLElement).style.width = `${(v * 100).toFixed(1)}%`;
    (this.el.querySelector('.volume-hud__pct') as HTMLElement).textContent = `${Math.round(v * 100)}%`;
    this.el.style.opacity = '1';
    if (this.timer !== null) window.clearTimeout(this.timer);
    if (autoHide) {
      this.timer = window.setTimeout(() => this.hide(), this.durationMs);
    }
  }

  hide(): void {
    this.el.style.opacity = '0';
    if (this.timer !== null) {
      window.clearTimeout(this.timer);
      this.timer = null;
    }
  }

  dispose(): void {
    this.hide();
    this.el.remove();
  }
}
