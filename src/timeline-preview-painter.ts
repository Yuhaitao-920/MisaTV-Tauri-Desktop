/**
 * 时间轴标记绘制（对齐上游 `ui/widgets/timeline_preview/timeline_preview_painter.dart`）。
 *
 * 只画调用方标记（书签 / 章节 / 片头结束 / 片尾开始）与悬停浮层背景，
 * 轨道本身归宿主进度条，绝不重绘。
 */
import { timelinePreviewPainterHandle } from './api';

export type TimelineMarkKind = 'bookmark' | 'chapter' | 'introEnd' | 'outroStart';

export interface TimelineMark {
  atUs: number;
  kind: TimelineMarkKind;
  key?: string;
}

interface MarkGeometry {
  x: number;
  y: number;
  kind: TimelineMarkKind;
  shape: 'circle' | 'diamond' | 'triangle' | 'square';
  color: string;
}

function shapePath(m: MarkGeometry, r: number): string {
  const { x, y, shape } = m;
  switch (shape) {
    case 'circle':
      return `<circle cx="${x}" cy="${y}" r="${r}" fill="${m.color}"/>`;
    case 'diamond':
      return `<path d="M${x} ${y - r * 1.15} L${x + r} ${y} L${x} ${y + r * 1.15} L${x - r} ${y} Z" fill="${m.color}"/>`;
    case 'triangle':
      return `<path d="M${x} ${y - r * 1.1} L${x + r * 1.1} ${y + r} L${x - r * 1.1} ${y + r} Z" fill="${m.color}"/>`;
    case 'square': {
      const side = r * 1.7;
      return `<rect x="${x - side / 2}" y="${y - side / 2}" width="${side}" height="${side}" fill="${m.color}"/>`;
    }
  }
}

/** 计算并绘制标记 SVG；返回实际绘制的标记数。 */
export async function paintTimelineMarks(
  host: HTMLElement,
  marks: readonly TimelineMark[],
  durationUs: number,
  trackInset = 8,
): Promise<number> {
  const rect = host.getBoundingClientRect();
  const width = Math.max(1, rect.width || host.clientWidth || 320);
  const height = Math.max(1, rect.height || host.clientHeight || 20);
  const res = await timelinePreviewPainterHandle({
    width, height, trackInset, durationUs, marks: [...marks],
  });
  let svg = host.querySelector<SVGSVGElement>('#player-progress-marks');
  if (!svg) {
    svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('id', 'player-progress-marks');
    svg.setAttribute('class', 'player-progress__marks');
    host.appendChild(svg);
  }
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
  svg.setAttribute('preserveAspectRatio', 'none');
  const geom = res as { visible?: boolean; radius?: number; marks?: MarkGeometry[] };
  const radius = geom.radius ?? 3.5;
  const drawn = geom.visible ? (geom.marks ?? []) : [];
  svg.innerHTML = drawn.map((m) => shapePath(m, radius)).join('');
  return drawn.length;
}

export function clearTimelineMarks(host: HTMLElement): void {
  host.querySelector('#player-progress-marks')?.remove();
}
