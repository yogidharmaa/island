// Number / time formatting (language-independent parts).

/** `[value, unit]` — `"1.84", "MB/s"` or `"212.0", "KB/s"`. */
export function speedParts(bps: number): [string, string] {
  const v = Number.isFinite(bps) && bps > 0 ? bps : 0;
  const mb = v / 1048576;
  if (mb >= 100) return [mb.toFixed(0), 'MB/s'];
  if (mb >= 1) return [mb.toFixed(2), 'MB/s'];
  return [(v / 1024).toFixed(1), 'KB/s'];
}

export function fmtSpeed(bps: number): string {
  const [n, u] = speedParts(bps);
  return `${n} ${u}`;
}

export function fmtTotal(bytes: number): string {
  const v = Math.max(0, bytes || 0);
  const gb = v / 1024 ** 3;
  if (gb >= 1) return `${gb.toFixed(2)} GB`;
  return `${(v / 1024 ** 2).toFixed(1)} MB`;
}

/** Short axis label: `0`, `512K`, `4.2M`, `12M`, `1.3G`. */
export function fmtAxis(bytes: number): string {
  if (!(bytes > 0)) return '0';
  const gb = bytes / 1024 ** 3;
  if (gb >= 10) return `${gb.toFixed(0)}G`;
  if (gb >= 1) return `${gb.toFixed(1)}G`;
  const mb = bytes / 1024 ** 2;
  if (mb >= 10) return `${mb.toFixed(0)}M`;
  if (mb >= 1) return `${mb.toFixed(1)}M`;
  return `${Math.max(1, Math.floor(bytes / 1024))}K`;
}

export const pad2 = (n: number) => String(n).padStart(2, '0');

/** `HH:MM` in local time. */
export function fmtClock(ms: number): string {
  const d = new Date(ms);
  return `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
}

/** `m:ss` for media positions. */
export function fmtMinSec(ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000));
  return `${Math.floor(s / 60)}:${pad2(s % 60)}`;
}

export function startOfDay(ms: number): number {
  const d = new Date(ms);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
}

/** Whole calendar days from `now` to `ms` (0 = today, 1 = tomorrow, -1 = yesterday). */
export function dayDiff(ms: number, now: number): number {
  return Math.round((startOfDay(ms) - startOfDay(now)) / 86_400_000);
}

/** `YYYY-MM-DD` (local) → Date at local midnight. */
export function parseDayKey(key: string): Date {
  const [y, m, d] = key.split('-').map(Number);
  return new Date(y, (m || 1) - 1, d || 1);
}

export function clamp(v: number, lo: number, hi: number): number {
  return Math.max(lo, Math.min(hi, v));
}
