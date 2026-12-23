/** 播放器控制栏自动隐藏策略（对齐上游 `ui/pages/player/chrome_auto_hide.dart`）。
 *
 * 规则：
 * 1. 控制栏显示后开始 hideDelay 倒计时，到点自动收起（仅在播放中）。
 * 2. 鼠标停在顶栏 / 底栏上时不收起——用户多半正在里面找按钮。
 * 3. 鼠标离开后重新开始倒计时，与「唤出后不作任何操作」行为一致。
 * 4. 收起后移动鼠标只负责显示光标，不重新唤出控制栏。
 * 5. 焦点落在控制栏里时同样不收起：焦点跟着按钮走，栏一消失方向键随即失灵。
 */
export interface ChromeAutoHideOptions {
  hideDelay: number;
  pointerExitDelay?: number;
  onHide: () => void;
  isPlaying: () => boolean;
}

export class PlayerChromeAutoHide {
  readonly hideDelay: number;
  readonly pointerExitDelay: number;
  private readonly onHide: () => void;
  private readonly isPlaying: () => boolean;
  private timer: ReturnType<typeof setTimeout> | null = null;
  private pointerOutside = false;

  hovering = false;
  focusHolding = false;

  constructor(opts: ChromeAutoHideOptions) {
    this.hideDelay = Math.max(0, opts.hideDelay);
    this.pointerExitDelay = Math.max(0, opts.pointerExitDelay ?? 500);
    this.onHide = opts.onHide;
    this.isPlaying = opts.isPlaying;
  }

  get isPending(): boolean {
    return this.timer !== null;
  }

  schedule(): void {
    this.cancel();
    if (this.hovering || this.focusHolding) return;
    this.timer = setTimeout(() => {
      this.timer = null;
      if (this.hovering || this.focusHolding || !this.isPlaying()) return;
      this.onHide();
    }, this.pointerOutside ? this.pointerExitDelay : this.hideDelay);
  }

  setPointerOutside(value: boolean): void {
    if (this.pointerOutside === value) return;
    this.pointerOutside = value;
    if (value) this.hovering = false;
    this.schedule();
  }

  setHovering(value: boolean): void {
    if (this.hovering === value) return;
    this.hovering = value;
    if (value) {
      this.cancel();
      return;
    }
    this.schedule();
  }

  setFocusHolding(value: boolean): void {
    if (this.focusHolding === value) return;
    this.focusHolding = value;
    if (value) {
      this.cancel();
      return;
    }
    this.schedule();
  }

  cancel(): void {
    if (this.timer !== null) {
      clearTimeout(this.timer);
      this.timer = null;
    }
  }

  dispose(): void {
    this.cancel();
  }
}
