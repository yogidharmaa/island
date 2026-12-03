// GPU-friendly (opacity / transform / filter) transitions for island content.
import { backOut, cubicOut } from 'svelte/easing';
import type { TransitionConfig } from 'svelte/transition';

/** New content fades in once the pill has (mostly) reached its new shape. */
export function contentIn(_node: Element, { delay = 120, duration = 240 } = {}): TransitionConfig {
  return {
    delay,
    duration,
    easing: cubicOut,
    css: (t) => `opacity:${t};transform:scale(${0.965 + 0.035 * t});filter:blur(${((1 - t) * 6).toFixed(2)}px)`,
  };
}

/** Old content gets out of the way quickly. */
export function contentOut(_node: Element, { duration = 90 } = {}): TransitionConfig {
  return {
    duration,
    css: (t) => `opacity:${t};transform:scale(${0.985 + 0.015 * t})`,
  };
}

/** The split-island bubble pops out of the pill. */
export function bubblePop(_node: Element, { duration = 420 } = {}): TransitionConfig {
  return {
    duration,
    easing: backOut,
    css: (t) =>
      `opacity:${Math.min(1, t * 1.8)};transform:translateX(${((1 - t) * -30).toFixed(2)}px) scale(${(0.35 + 0.65 * t).toFixed(3)})`,
  };
}
