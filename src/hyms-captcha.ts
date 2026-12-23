/**
 * 海绵源滑块验证弹窗（对齐上游 `lib/ui/widgets/hyms_captcha_dialog.dart`）。
 *
 * 上游用 InAppWebView + Flutter JS 桥；Tauri 版用主窗口内原生子 WebView 加载阿里云
 * 验证页，页面注入脚本通过 https://hyms.localhost/{session,verify} 与 Rust 通信，
 * 完成后把 session_id / sig / nc_token / Cookie 交回 hyms_native 换真实 m3u8。
 */
import { invoke } from '@tauri-apps/api/core';

export interface HymsWebViewRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface HymsCaptchaStatus {
  state: 'idle' | 'running' | 'done';
  cookie: boolean;
}

export function hymsResolve(id: string): Promise<{ kind: string; url?: string; checkUrl?: string }> {
  return invoke('hyms_resolve', { id });
}

export function hymsCaptchaOpen(checkUrl: string, rect: HymsWebViewRect): Promise<void> {
  return invoke('hyms_captcha_open', { checkUrl, ...rect });
}

export function hymsCaptchaBounds(rect: HymsWebViewRect): Promise<void> {
  return invoke('hyms_captcha_bounds', { ...rect });
}

export function hymsCaptchaStatus(): Promise<HymsCaptchaStatus> {
  return invoke('hyms_captcha_status');
}

export function hymsCaptchaClose(): Promise<void> {
  return invoke('hyms_captcha_close');
}

export function hymsVerify(paramsJson: string, pageUrl: string, ua: string): Promise<boolean> {
  return invoke('hyms_verify', { paramsJson, pageUrl, ua });
}

let activeDialog: { close: () => void } | null = null;

/** 打开滑块验证弹窗，返回用户是否完成验证。 */
export function showHymsCaptcha(checkUrl: string, timeoutMs = 180_000): Promise<boolean> {
  if (activeDialog) activeDialog.close();
  return new Promise<boolean>((resolve) => {
    let settled = false;
    const overlay = document.createElement('div');
    overlay.className = 'modal-backdrop hyms-captcha-backdrop';
    overlay.innerHTML = `
      <div class="hyms-captcha-dialog" role="dialog" aria-modal="true" aria-label="海绵源需要验证">
        <div class="hyms-captcha-head">
          <span class="hyms-captcha-title">海绵源需要验证</span>
          <button type="button" class="icon-btn hyms-captcha-close" title="关闭">×</button>
        </div>
        <div class="hyms-captcha-tip">按住滑块拖动，直到图片完全拼合；失败时点右上角刷新图标换一张再试。</div>
        <div class="hyms-captcha-host" id="hyms-captcha-host"></div>
      </div>`;
    document.body.appendChild(overlay);
    const host = overlay.querySelector<HTMLElement>('#hyms-captcha-host')!;
    const slotRect = (): HymsWebViewRect => {
      const r = host.getBoundingClientRect();
      return { x: r.left, y: r.top, width: r.width, height: r.height };
    };
    const syncBounds = () => {
      if (settled) return;
      const r = slotRect();
      if (r.width >= 100 && r.height >= 100) void hymsCaptchaBounds(r).catch(() => {});
    };
    let timer = 0;
    const finish = async (ok: boolean) => {
      if (settled) return;
      settled = true;
      window.clearInterval(timer);
      window.removeEventListener('resize', syncBounds);
      window.removeEventListener('scroll', syncBounds, true);
      await hymsCaptchaClose().catch(() => {});
      overlay.remove();
      if (activeDialog?.close === close) activeDialog = null;
      resolve(ok);
    };
    const close = () => void finish(false);
    activeDialog = { close };
    overlay.querySelector<HTMLElement>('.hyms-captcha-close')?.addEventListener('click', close);
    overlay.addEventListener('click', (e) => {
      if (e.target === overlay) close();
    });
    window.addEventListener('resize', syncBounds);
    window.addEventListener('scroll', syncBounds, true);

    const rect = slotRect();
    if (rect.width < 100 || rect.height < 100) {
      void finish(false);
      return;
    }
    const deadline = Date.now() + timeoutMs;
    void hymsCaptchaOpen(checkUrl, rect)
      .then(() => {
        syncBounds();
        timer = window.setInterval(() => {
          void hymsCaptchaStatus()
            .then((s) => {
              if (s.state === 'done') void finish(true);
              else if (s.state === 'idle' && Date.now() > deadline) void finish(false);
            })
            .catch(() => {});
        }, 400);
      })
      .catch(() => void finish(false));
    window.setTimeout(() => {
      if (!settled) void finish(false);
    }, timeoutMs);
  });
}
