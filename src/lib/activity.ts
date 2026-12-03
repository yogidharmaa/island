// Activity Manager: decides what owns the island (primary) and the split bubble.
//
// Priorities (from the providers): reminder due 100 · calendar 90 ·
// speed alert 80 (popup only) · upcoming reminder 60 · media 40.
// Live speed is the idle fallback when nothing claims the primary slot.

import type { Activity, ModuleId } from './types';

export function alive(a: Activity, now: number): boolean {
  return a.expiresAt == null || a.expiresAt > now;
}

export function byPriority(a: Activity, b: Activity): number {
  return (
    b.priority - a.priority ||
    (a.startsAt ?? Number.MAX_SAFE_INTEGER) - (b.startsAt ?? Number.MAX_SAFE_INTEGER) ||
    a.id.localeCompare(b.id)
  );
}

/** Below this priority an activity never takes the island away from live speed. */
export const PRIMARY_MIN = 50;

export function pickPrimary(list: Activity[], now: number): Activity | null {
  return (
    list
      .filter((a) => a.slot === 'primary' && a.priority >= PRIMARY_MIN && alive(a, now))
      .sort(byPriority)[0] ?? null
  );
}

export function pickBubble(list: Activity[], now: number, primary: Activity | null): Activity | null {
  return (
    list
      .filter((a) => a.slot === 'bubble' && alive(a, now) && a.id !== primary?.id)
      .sort(byPriority)[0] ?? null
  );
}

/** Key that makes an activity pop the island once per stage. */
export function popupKeyOf(a: Activity): string {
  return `${a.id}#${a.popupKey}`;
}

export function moduleOf(a: Activity | null | undefined): ModuleId {
  switch (a?.source) {
    case 'reminder':
    case 'tasks':
      return 'reminders';
    case 'calendar':
      return 'calendar';
    case 'media':
      return 'media';
    default:
      return 'speed';
  }
}

/** How long a popped-open alert stays before the island settles again. */
export function alertDurationMs(a: Activity): number {
  switch (a.source) {
    case 'speed':
      return 4500;
    case 'calendar':
      return 9000;
    case 'reminder':
      return 30000;
    default:
      return 8000;
  }
}
