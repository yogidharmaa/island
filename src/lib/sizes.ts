// Island geometry (logical px). The window itself is 520×480 and transparent.
import type { Size, ViewName } from './types';
import { clamp } from './format';

export const TOP_PAD = 10;
export const BUBBLE = 38;
export const BUBBLE_GAP = 8;

export const VIEW_SIZES: Record<ViewName, Size> = {
  splash: { w: 308, h: 68, r: 34 },
  compact: { w: 280, h: 38, r: 19 },
  expanded: { w: 420, h: 236, r: 32 },
  full: { w: 460, h: 396, r: 34 },
  settings: { w: 460, h: 446, r: 34 },
  quickadd: { w: 440, h: 142, r: 30 },
  toast: { w: 320, h: 64, r: 32 },
  confirm: { w: 344, h: 176, r: 30 },
  alert: { w: 380, h: 132, r: 32 },
  exit: { w: 14, h: 14, r: 7 },
};

export const COMPACT_MIN = 220;
export const COMPACT_MAX = 360;

/** Content-sized width, as in V.3 (`58 + text + padding`, clamped). */
export function fitWidth(content: number, lo: number, hi: number): number {
  return Math.round(clamp(content, lo, hi));
}

// Spring tuning: slightly under-damped so the island "breathes" like on iPhone.
export const SPRING_W = { stiffness: 0.12, damping: 0.5 };
export const SPRING_H = { stiffness: 0.14, damping: 0.56 };
export const SPRING_R = { stiffness: 0.15, damping: 0.75 };
