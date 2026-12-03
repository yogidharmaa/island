// Reports the island's on-screen rectangles to Rust, which makes everything
// else in the transparent window click-through.
import { api } from './ipc';
import type { HitRect } from './types';

type Source = () => (Element | null | undefined)[];

let source: Source = () => [];
let raf = 0;
let lastKey = '';
let lastSent = 0;
let trailing: ReturnType<typeof setTimeout> | undefined;
let observer: ResizeObserver | null = null;

export function setHitSource(fn: Source): void {
  source = fn;
  observer?.disconnect();
  if (typeof ResizeObserver !== 'undefined') {
    observer = new ResizeObserver(() => requestHitUpdate());
    for (const el of fn()) if (el) observer.observe(el);
  }
  requestHitUpdate();
}

export function requestHitUpdate(): void {
  if (raf) return;
  raf = requestAnimationFrame(() => {
    raf = 0;
    measureAndSend();
  });
}

function measureAndSend(): void {
  const rects: HitRect[] = [];
  for (const el of source()) {
    if (!el) continue;
    const r = el.getBoundingClientRect();
    if (r.width < 4 || r.height < 4) continue;
    rects.push({ x: r.left - 2, y: r.top - 2, w: r.width + 4, h: r.height + 4 });
  }
  const key = rects.map((r) => `${Math.round(r.x)},${Math.round(r.y)},${Math.round(r.w)},${Math.round(r.h)}`).join('|');
  if (key === lastKey) return;
  const now = performance.now();
  if (trailing) clearTimeout(trailing);
  if (now - lastSent < 32) {
    trailing = setTimeout(measureAndSend, 40);
    return;
  }
  lastKey = key;
  lastSent = now;
  api.islandSetHitRects(rects).catch(() => {});
}
