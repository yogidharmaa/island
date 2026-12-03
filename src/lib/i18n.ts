// UI strings (Indonesian default, English) + language-aware date helpers.
import type { Lang, ReportMode } from './types';
import { pad2, dayDiff, parseDayKey } from './format';

const id = {
  'app.name': 'Island',
  wm: 'V.4.0 by YogiDharma',

  'tab.speed': 'Kecepatan',
  'tab.reminders': 'Pengingat',
  'tab.calendar': 'Kalender',
  'tab.media': 'Media',

  'speed.download': 'UNDUH',
  'speed.upload': 'UNGGAH',
  'speed.peak': 'Puncak {v}',
  'speed.session': 'SESI',
  'speed.today': 'HARI INI',
  'speed.report': 'Laporan pemakaian',
  'speed.reset': 'Reset sesi',

  'report.title': 'Pemakaian Data Internet',
  'report.sub.daily': 'Hari ini ({date}) • Linimasa 24 jam',
  'report.sub.weekly': '7 hari terakhir',
  'report.sub.monthly': '6 bulan terakhir',
  'report.daily': 'Harian',
  'report.weekly': 'Mingguan',
  'report.monthly': 'Bulanan',
  'report.export': 'Ekspor',
  'report.download': 'Unduh',
  'report.upload': 'Unggah',
  'report.total': 'Total',
  'report.days7': '7 Hari',
  'report.month': 'Bulan ini',
  'report.apps': 'Aplikasi: {apps}',
  'report.today': 'Hari ini',
  'report.badge': 'Island  •  Laporan Pemakaian',
  'report.exportWm': 'Island V.4.0 by YogiDharma',

  'alert.downTitle': 'Unduhan tinggi',
  'alert.upTitle': 'Unggahan tinggi',
  'alert.above': 'Di atas batas {v}',

  'rem.due': 'Waktunya!',
  'rem.dueAt': 'Jatuh tempo {t}',
  'rem.snooze': 'Tunda {n} mnt',
  'rem.done': 'Selesai',
  'rem.empty': 'Belum ada pengingat',
  'rem.emptyHint': 'Tekan + atau Ctrl+Alt+Space untuk menambah',
  'rem.all': 'Semua pengingat',
  'rem.active': '{n} aktif',
  'rem.edit': 'Ubah',
  'rem.delete': 'Hapus',
  'rem.deleted': 'Pengingat dihapus',
  'rem.saved': 'Pengingat disimpan',
  'rem.completed': 'Pengingat selesai',
  'rem.snoozed': 'Ditunda {n} menit',
  'rem.overdue': 'Terlambat {d}',
  'rem.in': 'dalam {d}',
  'rem.now': 'Sekarang',
  'rep.none': 'Sekali',
  'rep.daily': 'Harian',
  'rep.weekly': 'Mingguan',
  'rep.weekdays': 'Hari kerja',

  'qa.title': 'Pengingat baru',
  'qa.editTitle': 'Ubah pengingat',
  'qa.placeholder': 'mis. besok jam 9 rapat tim',
  'qa.hint': 'Enter simpan · Esc batal',
  'qa.save': 'Simpan',
  'qa.cancel': 'Batal',
  'qa.fallback': 'Waktu tak terbaca · 1 jam lagi',
  'qa.untitled': 'Pengingat',

  'cal.title': 'Agenda',
  'cal.today': 'Hari ini',
  'cal.tomorrow': 'Besok',
  'cal.allDay': 'Sepanjang hari',
  'cal.now': 'Berlangsung',
  'cal.startsIn': 'Mulai {d} lagi',
  'cal.startsAt': 'Mulai {t}',
  'cal.open': 'Buka',
  'cal.dismiss': 'Tutup',
  'cal.noEvents': 'Tidak ada acara lagi',
  'cal.tasks': 'Tugas',
  'cal.noTasks': 'Tidak ada tugas jatuh tempo',
  'cal.overdue': 'Lewat',
  'cal.sync': 'Sinkronkan',
  'cal.synced': 'Sinkron {t}',
  'cal.never': 'Belum sinkron',
  'cal.notConnected': 'Google belum terhubung',
  'cal.connectHint': 'Hubungkan di Pengaturan untuk melihat agenda & tugas',
  'cal.openSettings': 'Buka Pengaturan',
  'cal.disabled': 'Kalender & Tasks dimatikan',

  'media.nothing': 'Tidak ada yang diputar',
  'media.hint': 'Putar musik di Spotify, browser, dll.',
  'media.disabled': 'Widget media dimatikan',
  'media.prev': 'Sebelumnya',
  'media.toggle': 'Putar / jeda',
  'media.next': 'Berikutnya',

  'reauth.title': 'Hubungkan ulang Google',
  'reauth.sub': 'Izin akses kedaluwarsa atau dicabut',
  'reauth.later': 'Nanti',
  'reauth.settings': 'Pengaturan',

  'btn.settings': 'Pengaturan',
  'btn.ghost': 'Mode hantu (Ctrl+Alt+N)',
  'btn.close': 'Tutup aplikasi',
  'btn.back': 'Kembali',
  'btn.add': 'Pengingat baru (Ctrl+Alt+Space)',
  'btn.full': 'Lihat semua',

  'toast.ghostOn': 'Mode hantu aktif',
  'toast.ghostOnSub': 'Tahan ALT untuk berinteraksi • Ctrl+Alt+N mati',
  'toast.ghostOff': 'Mode hantu mati',
  'toast.ghostOffSub': 'Island bisa diklik lagi',
  'toast.sessionReset': 'Sesi direset',
  'toast.sessionResetSub': 'Penghitung kembali ke 0.0 MB',
  'toast.exported': 'Laporan diekspor',
  'toast.exportFailed': 'Ekspor gagal',
  'toast.imported': 'Riwayat V.3 diimpor',
  'toast.importedSub': '{n} hari data pemakaian',
  'toast.importNone': 'Tidak ada file dipilih',
  'toast.welcome': 'Island siap',
  'toast.welcomeSub': 'Arahkan kursor untuk detail • Ctrl+Alt+Space pengingat',
  'toast.error': 'Terjadi kesalahan',
  'toast.googleConnected': 'Google terhubung',
  'toast.googleDisconnected': 'Google diputus',
  'toast.syncing': 'Menyinkronkan…',

  'confirm.resetTitle': 'Reset sesi?',
  'confirm.resetMsg': 'Penghitung sesi akan kembali ke 0.0 MB.',
  'confirm.reset': 'Reset',
  'confirm.cancel': 'Batal',
  'confirm.leaveTitle': 'Buang perubahan?',
  'confirm.leaveMsg': 'Ada perubahan yang belum disimpan. Keluar tanpa menyimpan?',
  'confirm.leave': 'Buang',
  'confirm.deleteTitle': 'Hapus pengingat?',
  'confirm.deleteMsg': '“{title}” akan dihapus permanen.',
  'confirm.delete': 'Hapus',
  'confirm.disconnectTitle': 'Putuskan Google?',
  'confirm.disconnectMsg': 'Token dicabut dan dihapus dari Windows Credential Manager.',
  'confirm.disconnect': 'Putuskan',

  'set.title': 'Pengaturan',
  'set.prefs': 'Preferensi',
  'set.discard': 'Buang',
  'set.save': 'Simpan',
  'set.saving': 'Menyimpan…',
  'set.saved': '✓ Tersimpan',
  'set.general': 'UMUM',
  'set.language': 'Bahasa',
  'set.hover': 'Perluas saat hover',
  'set.hoverHint': '(intip)',
  'set.dock': 'Kunci di tengah atas',
  'set.dockHint': '(posisi terkunci)',
  'set.splash': 'Animasi pembuka',
  'set.login': 'Jalankan saat Windows menyala',
  'set.speedAlerts': 'PERINGATAN KECEPATAN',
  'set.pulse': 'Denyut kuning',
  'set.popup': 'Pop-up di island',
  'set.down': '↓ Unduh',
  'set.up': '↑ Unggah',
  'set.reminders': 'PENGINGAT',
  'set.winNotify': 'Notifikasi Windows',
  'set.winNotifyHint': '(juga saat tersembunyi)',
  'set.snooze': 'Durasi tunda',
  'set.google': 'GOOGLE KALENDER & TASKS',
  'set.clientId': 'Client ID',
  'set.clientSecret': 'Client secret',
  'set.clientHint': 'OAuth client tipe Desktop app dari Google Cloud',
  'set.openConsole': 'Buka konsol',
  'set.connect': 'Hubungkan Google',
  'set.connecting': 'Menunggu login di browser…',
  'set.disconnect': 'Putuskan',
  'set.connectedAs': 'Terhubung: {email}',
  'set.notConnected': 'Belum terhubung',
  'set.saveFirst': 'Simpan Client ID dulu',
  'set.calendar': 'Acara kalender',
  'set.tasks': 'Google Tasks',
  'set.lead': 'Ingatkan sebelum acara',
  'set.min': '{n} mnt',
  'set.media': 'MEDIA',
  'set.mediaToggle': 'Tampilkan yang sedang diputar',
  'set.mediaHint': '(Spotify, browser, dll)',
  'set.data': 'DATA',
  'set.import': 'Impor riwayat V.3',
  'set.localNote': 'Semua data pemakaian tersimpan lokal di komputer ini.',

  'splash.s0': 'Membangunkan island…',
  'splash.s1': 'Mendeteksi adaptor jaringan fisik…',
  'splash.s2': 'Memuat database riwayat…',
  'splash.s3': 'Menyiapkan pengingat & kalender…',
  'splash.s4': 'Siap!',

  'gerr.missing_client': 'Isi & simpan Client ID dan secret dulu',
  'gerr.busy': 'Login sedang berjalan',
  'gerr.timeout': 'Login tidak selesai (batas 4 menit)',
  'gerr.denied': 'Akses ditolak',
  'gerr.state_mismatch': 'Respons login tidak valid',
  'gerr.no_code': 'Kode login tidak diterima',
  'gerr.token_http': 'Google menolak token ({n})',
  'gerr.no_refresh_token': 'Google tidak memberi refresh token, coba lagi',
  'gerr.network': 'Tidak bisa menjangkau Google',
  'gerr.reauth': 'Perlu login ulang',
  'gerr.api_http': 'API Google error ({n})',
  'gerr.not_connected': 'Belum terhubung',
  'gerr.unknown': 'Kesalahan: {e}',

  'dur.min': '{n} mnt',
  'dur.hour': '{n} jam',
  'dur.hourMin': '{h} jam {m} mnt',
  'dur.day': '{n} hari',
} as const;

export type I18nKey = keyof typeof id;

const en: Record<I18nKey, string> = {
  'app.name': 'Island',
  wm: 'V.4.0 by YogiDharma',

  'tab.speed': 'Speed',
  'tab.reminders': 'Reminders',
  'tab.calendar': 'Calendar',
  'tab.media': 'Media',

  'speed.download': 'DOWNLOAD',
  'speed.upload': 'UPLOAD',
  'speed.peak': 'Peak {v}',
  'speed.session': 'SESSION',
  'speed.today': 'TODAY',
  'speed.report': 'Usage report',
  'speed.reset': 'Reset session',

  'report.title': 'Internet Data Usage',
  'report.sub.daily': 'Today ({date}) • 24h Timeline',
  'report.sub.weekly': 'Last 7 Days',
  'report.sub.monthly': 'Last 6 Months',
  'report.daily': 'Daily',
  'report.weekly': 'Weekly',
  'report.monthly': 'Monthly',
  'report.export': 'Export',
  'report.download': 'Download',
  'report.upload': 'Upload',
  'report.total': 'Total',
  'report.days7': '7 Days',
  'report.month': 'This Month',
  'report.apps': 'Apps: {apps}',
  'report.today': 'Today',
  'report.badge': 'Island  •  Usage Report',
  'report.exportWm': 'Island V.4.0 by YogiDharma',

  'alert.downTitle': 'High download speed',
  'alert.upTitle': 'High upload speed',
  'alert.above': 'Above your {v} limit',

  'rem.due': "It's time!",
  'rem.dueAt': 'Due {t}',
  'rem.snooze': 'Snooze {n} min',
  'rem.done': 'Done',
  'rem.empty': 'No reminders yet',
  'rem.emptyHint': 'Press + or Ctrl+Alt+Space to add one',
  'rem.all': 'All reminders',
  'rem.active': '{n} active',
  'rem.edit': 'Edit',
  'rem.delete': 'Delete',
  'rem.deleted': 'Reminder deleted',
  'rem.saved': 'Reminder saved',
  'rem.completed': 'Reminder done',
  'rem.snoozed': 'Snoozed for {n} min',
  'rem.overdue': '{d} overdue',
  'rem.in': 'in {d}',
  'rem.now': 'Now',
  'rep.none': 'Once',
  'rep.daily': 'Daily',
  'rep.weekly': 'Weekly',
  'rep.weekdays': 'Weekdays',

  'qa.title': 'New reminder',
  'qa.editTitle': 'Edit reminder',
  'qa.placeholder': 'e.g. tomorrow 9am team meeting',
  'qa.hint': 'Enter to save · Esc to cancel',
  'qa.save': 'Save',
  'qa.cancel': 'Cancel',
  'qa.fallback': 'No time found · in 1 hour',
  'qa.untitled': 'Reminder',

  'cal.title': 'Agenda',
  'cal.today': 'Today',
  'cal.tomorrow': 'Tomorrow',
  'cal.allDay': 'All day',
  'cal.now': 'Now',
  'cal.startsIn': 'Starts in {d}',
  'cal.startsAt': 'Starts {t}',
  'cal.open': 'Open',
  'cal.dismiss': 'Dismiss',
  'cal.noEvents': 'No more events',
  'cal.tasks': 'Tasks',
  'cal.noTasks': 'No tasks due',
  'cal.overdue': 'Overdue',
  'cal.sync': 'Sync now',
  'cal.synced': 'Synced {t}',
  'cal.never': 'Not synced yet',
  'cal.notConnected': "Google isn't connected",
  'cal.connectHint': 'Connect it in Settings to see events & tasks',
  'cal.openSettings': 'Open Settings',
  'cal.disabled': 'Calendar & Tasks are off',

  'media.nothing': 'Nothing playing',
  'media.hint': 'Play something in Spotify, a browser, etc.',
  'media.disabled': 'Media widget is off',
  'media.prev': 'Previous',
  'media.toggle': 'Play / pause',
  'media.next': 'Next',

  'reauth.title': 'Reconnect Google',
  'reauth.sub': 'Access expired or was revoked',
  'reauth.later': 'Later',
  'reauth.settings': 'Settings',

  'btn.settings': 'Settings',
  'btn.ghost': 'Ghost mode (Ctrl+Alt+N)',
  'btn.close': 'Quit',
  'btn.back': 'Back',
  'btn.add': 'New reminder (Ctrl+Alt+Space)',
  'btn.full': 'See all',

  'toast.ghostOn': 'Ghost mode on',
  'toast.ghostOnSub': 'Hold ALT to interact • Ctrl+Alt+N off',
  'toast.ghostOff': 'Ghost mode off',
  'toast.ghostOffSub': 'Island is interactive again',
  'toast.sessionReset': 'Session reset',
  'toast.sessionResetSub': 'Counter is back to 0.0 MB',
  'toast.exported': 'Report exported',
  'toast.exportFailed': 'Export failed',
  'toast.imported': 'V.3 history imported',
  'toast.importedSub': '{n} days of usage data',
  'toast.importNone': 'No file chosen',
  'toast.welcome': 'Island is ready',
  'toast.welcomeSub': 'Hover for details • Ctrl+Alt+Space for reminders',
  'toast.error': 'Something went wrong',
  'toast.googleConnected': 'Google connected',
  'toast.googleDisconnected': 'Google disconnected',
  'toast.syncing': 'Syncing…',

  'confirm.resetTitle': 'Reset session?',
  'confirm.resetMsg': 'Your session counter will go back to 0.0 MB.',
  'confirm.reset': 'Reset',
  'confirm.cancel': 'Cancel',
  'confirm.leaveTitle': 'Discard changes?',
  'confirm.leaveMsg': 'You have unsaved changes. Leave without saving?',
  'confirm.leave': 'Discard',
  'confirm.deleteTitle': 'Delete reminder?',
  'confirm.deleteMsg': '“{title}” will be deleted for good.',
  'confirm.delete': 'Delete',
  'confirm.disconnectTitle': 'Disconnect Google?',
  'confirm.disconnectMsg': 'The token is revoked and removed from Windows Credential Manager.',
  'confirm.disconnect': 'Disconnect',

  'set.title': 'Settings',
  'set.prefs': 'Preferences',
  'set.discard': 'Discard',
  'set.save': 'Save Settings',
  'set.saving': 'Saving…',
  'set.saved': '✓ Saved!',
  'set.general': 'GENERAL',
  'set.language': 'Language',
  'set.hover': 'Expand on hover',
  'set.hoverHint': '(peek)',
  'set.dock': 'Dock at top center',
  'set.dockHint': '(locks position)',
  'set.splash': 'Startup splash animation',
  'set.login': 'Launch at login',
  'set.speedAlerts': 'SPEED ALERTS',
  'set.pulse': 'Yellow pulse warning',
  'set.popup': 'Pop-up alert in island',
  'set.down': '↓ Download',
  'set.up': '↑ Upload',
  'set.reminders': 'REMINDERS',
  'set.winNotify': 'Windows notifications',
  'set.winNotifyHint': '(also when hidden)',
  'set.snooze': 'Snooze length',
  'set.google': 'GOOGLE CALENDAR & TASKS',
  'set.clientId': 'Client ID',
  'set.clientSecret': 'Client secret',
  'set.clientHint': 'OAuth client of type Desktop app from Google Cloud',
  'set.openConsole': 'Open console',
  'set.connect': 'Connect Google',
  'set.connecting': 'Waiting for browser sign-in…',
  'set.disconnect': 'Disconnect',
  'set.connectedAs': 'Connected: {email}',
  'set.notConnected': 'Not connected',
  'set.saveFirst': 'Save the client ID first',
  'set.calendar': 'Calendar events',
  'set.tasks': 'Google Tasks',
  'set.lead': 'Alert before events',
  'set.min': '{n} min',
  'set.media': 'MEDIA',
  'set.mediaToggle': "Show what's playing",
  'set.mediaHint': '(Spotify, browsers, …)',
  'set.data': 'DATA',
  'set.import': 'Import V.3 history',
  'set.localNote': 'All usage data stays on this computer.',

  'splash.s0': 'Waking up the island...',
  'splash.s1': 'Detecting physical network adapters...',
  'splash.s2': 'Loading usage history database...',
  'splash.s3': 'Preparing reminders & calendar...',
  'splash.s4': 'Ready!',

  'gerr.missing_client': 'Fill in and save the client ID & secret first',
  'gerr.busy': 'A sign-in is already running',
  'gerr.timeout': 'Sign-in timed out (4 min)',
  'gerr.denied': 'Access was denied',
  'gerr.state_mismatch': 'Invalid sign-in response',
  'gerr.no_code': 'No sign-in code received',
  'gerr.token_http': 'Google rejected the token ({n})',
  'gerr.no_refresh_token': 'No refresh token returned, try again',
  'gerr.network': "Can't reach Google",
  'gerr.reauth': 'Sign-in needed again',
  'gerr.api_http': 'Google API error ({n})',
  'gerr.not_connected': 'Not connected',
  'gerr.unknown': 'Error: {e}',

  'dur.min': '{n} min',
  'dur.hour': '{n} h',
  'dur.hourMin': '{h} h {m} min',
  'dur.day': '{n} d',
};

export const DICT: Record<Lang, Record<I18nKey, string>> = { id, en };

export type Params = Record<string, string | number>;

export function translate(lang: Lang, key: I18nKey, params?: Params): string {
  const raw = (DICT[lang] ?? DICT.id)[key] ?? DICT.id[key] ?? key;
  if (!params) return raw;
  return raw.replace(/\{(\w+)\}/g, (m, k: string) => (k in params ? String(params[k]) : m));
}

// ----------------------------------------------------------------- dates

const MONTHS: Record<Lang, string[]> = {
  id: ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des'],
  en: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
};
const WEEKDAYS: Record<Lang, string[]> = {
  id: ['Min', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab'],
  en: ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'],
};

export const monthShort = (lang: Lang, m0: number) => MONTHS[lang][((m0 % 12) + 12) % 12];
export const weekdayShort = (lang: Lang, d: number) => WEEKDAYS[lang][((d % 7) + 7) % 7];

/** `Kam, 10 Des` / `Thu, 10 Dec` */
export function fmtDate(lang: Lang, ms: number): string {
  const d = new Date(ms);
  return `${weekdayShort(lang, d.getDay())}, ${pad2(d.getDate())} ${monthShort(lang, d.getMonth())}`;
}

/** `Hari ini` / `Besok` / `Kam, 10 Des` */
export function fmtDayLabel(lang: Lang, ms: number, now: number): string {
  const dd = dayDiff(ms, now);
  if (dd === 0) return translate(lang, 'cal.today');
  if (dd === 1) return translate(lang, 'cal.tomorrow');
  return fmtDate(lang, ms);
}

/** `12 mnt` · `2 jam 5 mnt` · `3 hari` (rounded up to the minute). */
export function fmtDuration(lang: Lang, ms: number): string {
  const mins = Math.max(1, Math.ceil(Math.abs(ms) / 60_000));
  if (mins < 60) return translate(lang, 'dur.min', { n: mins });
  if (mins < 24 * 60) {
    const h = Math.floor(mins / 60);
    const m = mins % 60;
    return m ? translate(lang, 'dur.hourMin', { h, m }) : translate(lang, 'dur.hour', { n: h });
  }
  return translate(lang, 'dur.day', { n: Math.round(mins / 1440) });
}

const clock = (ms: number) => {
  const d = new Date(ms);
  return `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
};

/** Reminder due label: `Sekarang`, `dalam 12 mnt`, `09:00`, `Besok 09:00`, `Terlambat 5 mnt`. */
export function fmtDue(lang: Lang, ms: number, now: number): string {
  const diff = ms - now;
  if (Math.abs(diff) < 60_000) return translate(lang, 'rem.now');
  if (diff < 0) return translate(lang, 'rem.overdue', { d: fmtDuration(lang, diff) });
  if (diff < 60 * 60_000) return translate(lang, 'rem.in', { d: fmtDuration(lang, diff) });
  const dd = dayDiff(ms, now);
  if (dd === 0) return clock(ms);
  if (dd === 1) return `${translate(lang, 'cal.tomorrow')} ${clock(ms)}`;
  return `${fmtDate(lang, ms)} ${clock(ms)}`;
}

/** Short countdown for the compact island: `12m`, `1j 5m` / `1h 5m`; `null` once it's (about) time. */
export function fmtCountdown(lang: Lang, ms: number, now: number): string | null {
  const diff = ms - now;
  if (diff <= 30_000) return null;
  const mins = Math.ceil(diff / 60_000);
  if (mins < 60) return `${mins}m`;
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  const hu = lang === 'id' ? 'j' : 'h';
  return m ? `${h}${hu} ${m}m` : `${h}${hu}`;
}

// ----------------------------------------------------------------- report

export function bucketLabel(lang: Lang, mode: ReportMode, key: string, current: boolean): string {
  if (mode === 'daily') return `${key}:00`;
  if (mode === 'weekly') {
    if (current) return translate(lang, 'report.today');
    const d = parseDayKey(key);
    return `${pad2(d.getDate())}/${pad2(d.getMonth() + 1)}`;
  }
  const m = Number(key.slice(5, 7));
  return monthShort(lang, m - 1);
}

export function bucketTip(lang: Lang, mode: ReportMode, key: string, current: boolean): string {
  if (mode === 'daily') {
    const h = Number(key);
    return `${key}:00–${pad2(h + 2)}:59`;
  }
  if (mode === 'weekly') {
    return current ? `${translate(lang, 'report.today')} (${key})` : fmtDate(lang, parseDayKey(key).getTime());
  }
  const m = Number(key.slice(5, 7));
  return `${monthShort(lang, m - 1)} ${key.slice(0, 4)}`;
}

export function reportSubtitle(lang: Lang, mode: ReportMode, today: string): string {
  if (mode === 'daily') return translate(lang, 'report.sub.daily', { date: today });
  return translate(lang, mode === 'weekly' ? 'report.sub.weekly' : 'report.sub.monthly');
}

// ----------------------------------------------------------------- google

/** Maps backend error codes (`token_http_400`, `denied:access_denied`, …) to text. */
export function googleErrorText(lang: Lang, code: string | null): string {
  if (!code) return '';
  const http = /^(token_http|api_http)_(\d+)$/.exec(code);
  if (http) return translate(lang, `gerr.${http[1]}` as I18nKey, { n: http[2] });
  const base = code.split(':')[0];
  const key = `gerr.${base}` as I18nKey;
  if (key in DICT.id) return translate(lang, key);
  return translate(lang, 'gerr.unknown', { e: code });
}
