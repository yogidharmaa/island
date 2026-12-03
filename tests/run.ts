// Unit tests for the pure frontend logic. Run: npm test  (tsx tests/run.ts)
import { parseQuickAdd, reminderToText } from '../src/lib/quickadd';
import { pickBubble, pickPrimary, popupKeyOf, moduleOf } from '../src/lib/activity';
import { smoothPath, sparkPoints, reportMax, nearestIndex } from '../src/lib/chart';
import { translate, fmtDue, fmtCountdown, googleErrorText, bucketLabel, DICT } from '../src/lib/i18n';
import { speedParts, fmtTotal, fmtAxis } from '../src/lib/format';
import type { Activity, Repeat } from '../src/lib/types';

declare const process: { exitCode?: number };

let pass = 0;
let fail = 0;
function check(name: string, ok: boolean, detail = '') {
  if (ok) pass++;
  else {
    fail++;
    console.log(`  ✗ ${name}${detail ? ` — ${detail}` : ''}`);
  }
}

const NOW = new Date(2026, 11, 3, 10, 0, 0, 0); // Thu 3 Dec 2026, 10:00 local
const at = (mo: number, d: number, h: number, mi = 0) => new Date(2026, mo - 1, d, h, mi).getTime();
const fmt = (ms: number) => {
  const d = new Date(ms);
  const p = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
};

// ------------------------------------------------------------ quick add
type Case = [string, number, Repeat, string?];
const plus = (min: number) => NOW.getTime() + min * 60_000;
const cases: Case[] = [
  ['besok jam 9 meeting tim', at(12, 4, 9), 'none', 'Meeting tim'],
  ['jam 3 sore telpon ibu', at(12, 3, 15), 'none', 'Telpon ibu'],
  ['10 menit lagi angkat jemuran', plus(10), 'none', 'Angkat jemuran'],
  ['2 jam lagi jemput adik', plus(120), 'none', 'Jemput adik'],
  ['nanti malam jam 8 nonton bola', at(12, 3, 20), 'none', 'Nonton bola'],
  ['lusa 14:30 dokter gigi', at(12, 5, 14, 30), 'none', 'Dokter gigi'],
  ['senin jam 10 rapat', at(12, 7, 10), 'none', 'Rapat'],
  ['tiap hari jam 7 minum obat', at(12, 4, 7), 'daily', 'Minum obat'],
  ['tiap senin jam 9 standup', at(12, 7, 9), 'weekly', 'Standup'],
  ['hari kerja jam 8 cek email', at(12, 4, 8), 'weekdays', 'Cek email'],
  ['tgl 25 jam 10 bayar listrik', at(12, 25, 10), 'none', 'Bayar listrik'],
  ['25/12 08:00 natal', at(12, 25, 8), 'none', 'Natal'],
  ['tomorrow 9am standup', at(12, 4, 9), 'none', 'Standup'],
  ['in 15 min stretch', plus(15), 'none', 'Stretch'],
  ['at 3pm call mom', at(12, 3, 15), 'none', 'Call mom'],
  ['ingatkan aku untuk minum air 30 menit lagi', plus(30), 'none', 'Minum air'],
  ['rapat', at(12, 3, 11), 'none', 'Rapat'],
  ['jam 9.30 kelas', at(12, 4, 9, 30), 'none', 'Kelas'],
  ['Bayar listrik tgl 25', at(12, 25, 9), 'none', 'Bayar listrik'],
  ['meeting jam 14', at(12, 3, 14), 'none', 'Meeting'],
  ['jam 12 siang makan', at(12, 3, 12), 'none', 'Makan'],
  ['nanti sore beli galon', at(12, 3, 16), 'none', 'Beli galon'],
  ['minggu depan servis motor', at(12, 10, 9), 'none', 'Servis motor'],
  ['tiap minggu bersih-bersih', at(12, 10, 9), 'weekly', 'Bersih-bersih'],
  ['every monday 9am gym', at(12, 7, 9), 'weekly', 'Gym'],
  ['besok jam 5 lari pagi', at(12, 4, 5), 'none', 'Lari pagi'],
  ['remind me to stretch in 20 minutes', plus(20), 'none', 'Stretch'],
  ['tiap hari minggu jam 8 gereja', at(12, 6, 8), 'weekly', 'Gereja'],
];
for (const [input, due, rep, title] of cases) {
  const r = parseQuickAdd(input, NOW);
  check(
    `parse "${input}"`,
    r.dueAt === due && r.repeat === rep && (title === undefined || r.title === title),
    `got ${fmt(r.dueAt)} ${r.repeat} "${r.title}", want ${fmt(due)} ${rep} "${title}"`,
  );
}
check('fallback flag', parseQuickAdd('rapat', NOW).fallback === true);
check('no fallback with time', parseQuickAdd('jam 9 rapat', NOW).fallback === false);

// Edit round-trip: the prefilled text parses back to the same reminder.
const trips: { title: string; dueAt: number; repeat: Repeat }[] = [
  { title: 'Meeting tim', dueAt: at(12, 4, 9), repeat: 'none' },
  { title: 'Minum obat', dueAt: at(12, 4, 7), repeat: 'daily' },
  { title: 'Standup', dueAt: at(12, 7, 9, 15), repeat: 'weekly' },
  { title: 'Gereja', dueAt: at(12, 6, 8), repeat: 'weekly' },
  { title: 'Cek email', dueAt: at(12, 4, 8), repeat: 'weekdays' },
  { title: 'Bayar listrik', dueAt: at(12, 25, 10), repeat: 'none' },
];
for (const lang of ['id', 'en'] as const) {
  for (const r of trips) {
    const text = reminderToText(r, lang, NOW.getTime());
    const back = parseQuickAdd(text, NOW);
    check(
      `round-trip [${lang}] "${text}"`,
      back.dueAt === r.dueAt && back.repeat === r.repeat && back.title === r.title,
      `got ${fmt(back.dueAt)} ${back.repeat} "${back.title}"`,
    );
  }
}
check('past one-off edit keeps title only', reminderToText({ title: 'X', dueAt: at(12, 1, 9), repeat: 'none' }, 'id', NOW.getTime()) === 'X');

// ------------------------------------------------------------ activities
const act = (id: string, over: Partial<Activity>): Activity => ({
  id,
  source: 'reminder',
  kind: 'due',
  title: id,
  subtitle: null,
  startsAt: null,
  endsAt: null,
  priority: 0,
  slot: 'none',
  popup: false,
  popupKey: '',
  expiresAt: null,
  artwork: null,
  actions: [],
  data: null,
  updatedAt: 0,
  ...over,
});
const n = NOW.getTime();
const list = [
  act('reminder:1', { slot: 'primary', priority: 100 }),
  act('cal:x', { source: 'calendar', slot: 'primary', priority: 90 }),
  act('media', { source: 'media', slot: 'bubble', priority: 40 }),
  act('low', { slot: 'primary', priority: 20 }),
  act('old', { slot: 'primary', priority: 200, expiresAt: n - 1 }),
];
check('primary = highest live priority', pickPrimary(list, n)?.id === 'reminder:1');
check('primary ignores < 50', pickPrimary([list[3]], n) === null);
check('bubble = media', pickBubble(list, n, pickPrimary(list, n))?.id === 'media');
check('popup key', popupKeyOf(act('a', { popupKey: '5' })) === 'a#5');
check('module of calendar', moduleOf(list[1]) === 'calendar');
check('module of none', moduleOf(null) === 'speed');

// ------------------------------------------------------------ chart
const pts = sparkPoints([0, 5000, 20000, 20000, 0, 100000], 160, 34);
const path = smoothPath(pts);
check('smooth path has no NaN', !/NaN|Infinity/.test(path), path);
check('sparkline points inside box', pts.every((p) => p.y >= 0 && p.y <= 34 && p.x >= 0 && p.x <= 160));
check('smoothPath empty', smoothPath([]) === '');
check('report max floor', reportMax([]) === 1048576 && reportMax([{ recv: 10, sent: 3 }]) === 1024);
check('nearest index', nearestIndex(55, 0, 100, 3) === 1 && nearestIndex(-20, 0, 100, 3) === 0 && nearestIndex(999, 0, 100, 3) === 2);
// Monotone: a flat run stays flat (no overshoot above the plateau).
const flat = smoothPath([{ x: 0, y: 10 }, { x: 10, y: 0 }, { x: 20, y: 0 }, { x: 30, y: 10 }]);
const ys = [...flat.matchAll(/,(-?[\d.]+)/g)].map((m) => Number(m[1]));
check('monotone curve does not overshoot', Math.min(...ys) >= 0, flat);

// ------------------------------------------------------------ i18n + format
check('every EN key exists in ID', Object.keys(DICT.en).every((k) => k in DICT.id));
check('every ID key exists in EN', Object.keys(DICT.id).every((k) => k in DICT.en));
check('params', translate('id', 'rem.snooze', { n: 10 }) === 'Tunda 10 mnt');
check('fmtDue in 12 min', fmtDue('id', n + 12 * 60_000, n) === 'dalam 12 mnt', fmtDue('id', n + 12 * 60_000, n));
check('fmtDue tomorrow', fmtDue('en', at(12, 4, 9), n) === 'Tomorrow 09:00', fmtDue('en', at(12, 4, 9), n));
check('fmtDue overdue', fmtDue('id', n - 5 * 60_000, n) === 'Terlambat 5 mnt', fmtDue('id', n - 5 * 60_000, n));
check('countdown', fmtCountdown('id', n + 65 * 60_000, n) === '1j 5m' && fmtCountdown('en', n + 10_000, n) === null);
check('google http error', googleErrorText('id', 'token_http_400') === 'Google menolak token (400)');
check('google denied', googleErrorText('en', 'denied:access_denied') === 'Access was denied');
check('google unknown', googleErrorText('en', 'weird') === 'Error: weird');
check('bucket weekly label', bucketLabel('id', 'weekly', '2026-12-01', false) === '01/12');
check('bucket monthly label', bucketLabel('id', 'monthly', '2026-08', false) === 'Agu');
check('speed parts', speedParts(1.84 * 1048576).join(' ') === '1.84 MB/s' && speedParts(212 * 1024).join(' ') === '212.0 KB/s');
check('totals', fmtTotal(0) === '0.0 MB' && fmtTotal(3 * 1024 ** 3) === '3.00 GB');
check('axis', fmtAxis(0) === '0' && fmtAxis(512 * 1024) === '512K' && fmtAxis(4.2 * 1024 ** 2) === '4.2M');

console.log(`\n${pass} passed, ${fail} failed`);
if (fail) process.exitCode = 1;
