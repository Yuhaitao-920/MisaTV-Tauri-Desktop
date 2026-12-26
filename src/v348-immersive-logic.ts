/**
 * v3.48 上游沉浸观影可执行逻辑（无目录依赖，供页面真实消费）。
 * 对齐 FocusMemory / GridNavigator / BackdropTintCache._dominantHue / moveTvRow。
 */
// ---- 1. FocusMemory ------------------------------------------------------
export function v348FocusSync(keys: string[], lastFocused: string | null, fallback: string | null = null) {
  const valid = new Set(keys.filter((k) => !!k));
  const removed = keys.filter((k) => !k);
  let next: string | null = lastFocused && valid.has(lastFocused) ? lastFocused : null;
  if (!next && fallback && valid.has(fallback)) next = fallback;
  return { removed, lastFocused: next, restoreTarget: next, changed: (next ?? '') !== (lastFocused ?? ''), length: valid.size };
}

export function v348FocusRemember(keys: string[], lastFocused: string | null, key: string) {
  const valid = new Set(keys.filter((k) => !!k));
  const next = key && valid.has(key) ? key : (lastFocused ?? '');
  return { lastFocused: next, changed: next !== (lastFocused ?? '') };
}

export function v348FocusRestore(keys: string[], lastFocused: string | null, fallback: string | null = null) {
  const valid = new Set(keys.filter((k) => !!k));
  if (lastFocused && valid.has(lastFocused)) return { restoreTarget: lastFocused };
  return { restoreTarget: fallback && valid.has(fallback) ? fallback : null };
}

// ---- 2. GridNavigator ----------------------------------------------------
export function v348GridMove(current: number, direction: 'left' | 'right' | 'up' | 'down', count: number, columns: number): number | null {
  if (count <= 0) return null;
  const idx = current < 0 || current >= count ? 0 : current;
  const cols = columns <= 0 ? 1 : columns;
  if (direction === 'left') return idx % cols === 0 ? null : idx - 1;
  if (direction === 'right') return idx % cols === cols - 1 || idx + 1 >= count ? null : idx + 1;
  if (direction === 'up') return idx - cols < 0 ? null : idx - cols;
  if (direction === 'down') {
    const next = idx + cols;
    return next >= count ? (idx === count - 1 ? null : count - 1) : next;
  }
  return null;
}

// ---- 3. BackdropTintCache._dominantHue -----------------------------------
export interface V348Tint { hue: number; saturation: number; lightness: number; rgb: [number, number, number]; css: string; }

function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
  const rf = r / 255, gf = g / 255, bf = b / 255;
  const max = Math.max(rf, gf, bf), min = Math.min(rf, gf, bf), l = (max + min) / 2, d = max - min;
  if (d === 0) return [0, 0, l];
  const s = d / (1 - Math.abs(2 * l - 1));
  let h = max === rf ? 60 * (((gf - bf) / d) % 6) : max === gf ? 60 * ((bf - rf) / d + 2) : 60 * ((rf - gf) / d + 4);
  if (h < 0) h += 360;
  return [h, s, l];
}

export function v348HslToRgb(hue: number, saturation: number, lightness: number): [number, number, number] {
  const h = ((hue % 360) + 360) % 360, s = Math.min(1, Math.max(0, saturation)), l = Math.min(1, Math.max(0, lightness));
  const c = (1 - Math.abs(2 * l - 1)) * s, x = c * (1 - Math.abs((h / 60) % 2 - 1)), m = l - c / 2;
  const [r, g, b] = h < 60 ? [c, x, 0] : h < 120 ? [x, c, 0] : h < 180 ? [0, c, x] : h < 240 ? [0, x, c] : h < 300 ? [x, 0, c] : [c, 0, x];
  return [Math.round((r + m) * 255), Math.round((g + m) * 255), Math.round((b + m) * 255)];
}

/** rgba 为 32×32（或更大）采样后的 RGBA 字节数组；与上游饱和/亮度阈值一致。 */
export function v348DominantHue(rgba: Uint8Array | Uint8ClampedArray | number[]): V348Tint | null {
  const side = 32;
  if (rgba.length < side * side * 4) return null;
  let x = 0, y = 0, weightSum = 0, satSum = 0;
  for (let i = 0; i < side * side; i++) {
    const o = i * 4;
    if (rgba[o + 3] < 128) continue;
    const [h, sat, l] = rgbToHsl(rgba[o], rgba[o + 1], rgba[o + 2]);
    if (sat < 0.18 || l < 0.10 || l > 0.90) continue;
    const weight = sat * (1 - Math.abs(l - 0.5) * 1.2);
    if (weight <= 0) continue;
    const angle = h * Math.PI / 180;
    x += Math.cos(angle) * weight; y += Math.sin(angle) * weight;
    weightSum += weight; satSum += sat * weight;
  }
  if (weightSum < 0.8) return null;
  let hue = Math.atan2(y, x) * 180 / Math.PI;
  if (hue < 0) hue += 360;
  const saturation = Math.min(0.90, Math.max(0.55, satSum / weightSum));
  const rgb = v348HslToRgb(hue, saturation, 0.62);
  return { hue: Math.round(hue * 10) / 10, saturation: Math.round(saturation * 1000) / 1000, lightness: 0.62, rgb: [rgb[0], rgb[1], rgb[2]], css: `rgb(${rgb[0]}, ${rgb[1]}, ${rgb[2]})` };
}

/** 从图片元素用 canvas 缩至 32×32 后取主色（对齐 BackdropTintCache）。 */
export async function v348TintFromImage(img: HTMLImageElement): Promise<V348Tint | null> {
  try {
    const c = document.createElement('canvas');
    c.width = 32; c.height = 32;
    const ctx = c.getContext('2d', { willReadFrequently: true });
    if (!ctx) return null;
    ctx.drawImage(img, 0, 0, 32, 32);
    return v348DominantHue(ctx.getImageData(0, 0, 32, 32).data);
  } catch { return null; }
}

// ---- 4. moveTvRow --------------------------------------------------------
export interface V348RectItem { id: string; x: number; y: number; h: number; }
export function v348MoveTvRow(items: V348RectItem[], currentId: string, down: boolean): string | null {
  const from = items.find((it) => it.id === currentId);
  if (!from) return null;
  let best: { id: string; row: number; col: number } | null = null;
  for (const it of items) {
    if (!it.id || it.id === currentId) continue;
    const dy = (it.y - from.y) * (down ? 1 : -1);
    if (dy < (from.h + it.h) * 0.35) continue;
    const dx = Math.abs(it.x - from.x);
    if (!best || dy < best.row - 10 || (Math.abs(dy - best.row) <= 10 && dx < best.col)) best = { id: it.id, row: dy, col: dx };
  }
  return best?.id ?? null;
}


/** 取上游精确文案模板并按变量插值（与 Rust 目录逐条同源）。 */
export function v348UpstreamCopy(template: string, vars: Record<string, unknown> = {}): string {
  let out = template;
  for (const [k, v] of Object.entries(vars)) {
    const val = v === null || v === undefined ? '' : typeof v === 'object' ? JSON.stringify(v) : String(v);
    const key = k.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    out = out.replace(new RegExp('\\$\\{' + key + '\\}', 'g'), val);
  }
  return out.replace(/\$kAppVersion/g, String(vars.kAppVersion ?? ''));
}

/** 上游 immersive_detail.dart「上次看到」模板。 */
export function v348UpstreamResumeText(episodeName: string, positionMs: number): string {
  const tpl = '上次看到 ${episodeName(widget.currentIndex)} · ${immersivePosition(widget.positionMs)}';
  const sec = Math.max(0, Math.floor(positionMs / 1000));
  const pos = `${String(Math.floor(sec / 60)).padStart(2, '0')}:${String(sec % 60).padStart(2, '0')}`;
  return v348UpstreamCopy(tpl, {
    'episodeName(widget.currentIndex)': episodeName,
    'immersivePosition(widget.positionMs)': pos,
  });
}

/** 上游 play_diagnosis_panel.dart「最近帧率」后缀模板。 */
export function v348UpstreamDiagnosisFpsSuffix(renderFps: number | null): string {
  const tpl = ' · 最近 ${stats.renderFps!.toStringAsFixed(1)} 次/秒';
  return renderFps === null || !Number.isFinite(renderFps)
    ? '' : v348UpstreamCopy(tpl, { 'stats.renderFps!.toStringAsFixed(1)': renderFps.toFixed(1) });
}

