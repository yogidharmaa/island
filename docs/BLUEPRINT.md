# Island V.4.0 — Blueprint

Penerus NetSpeed Monitor V.3.0 (Tkinter) → **Tauri 2.13 + Svelte 5 (TypeScript) + Rust**.
Disusun 3 Des 2026 mengikuti whiteboard arsitektur (Island Shell · Activity Manager ·
modul · backend Rust · integrasi). Dokumen ini = acuan untuk pengembangan berikutnya.

## 1. Lapisan

| Lapisan | Lokasi | Tugas |
| --- | --- | --- |
| Island Shell | `src/shell/Island.svelte` | Satu bentuk hitam; lebar/tinggi/radius pakai `Spring` (w 0.12/0.5, h 0.14/0.56, r 0.15/0.75); konten tiap view cross-fade di dalamnya; kirim hit-rect ke Rust; tap vs drag. |
| Activity Manager | `src/lib/activity.ts`, `src/lib/state.svelte.ts` | Pilih *primary* (slot `primary`, prioritas ≥ 50, tidak kedaluwarsa), *bubble* (slot `bubble`), antrean pop-up per `id#popupKey`. |
| Modul | `src/modules/{speed,reminders,calendar,media}` | Konten compact / expanded / full per modul. |
| Backend | `src-tauri/src/*.rs` | Sampling jaringan, scheduler, SQLite, Win32, tray, hotkey, notifikasi, integrasi. |
| Integrasi | `google.rs`, `media.rs` | Google Calendar + Tasks (OAuth PKCE, read-only), media lokal via GSMTC. |

## 2. Backend Rust (per file)

- `speed.rs` — thread 1 dtk: `sysinfo::Networks` (adaptor fisik saja, daftar kata kunci virtual dari V.3) → `speed:tick`; tiap 5 dtk sampling app (tabel TCP ESTABLISHED → PID → nama proses); flush tiap 10 dtk; prune 400 hari tiap jam; alert kecepatan (cooldown 45 dtk); `report(mode)`; impor V.3 (idempoten: nilai maksimum).
- `reminders.rs` — loop tokio 1 dtk (+ `Notify` saat data berubah); due → activity `reminder:{id}`; ≤ 15 mnt → `reminder-next`; ulang `daily/weekly/weekdays` menjaga jam lokal; basi > 12 jam digulir.
- `db.rs` — SQLite (`%APPDATA%\com.yogidharma.island\island.db`): `kv`, `usage_hourly(day,hour,recv,sent)`, `usage_apps(day,hour,app,seconds)`, `reminders(...)`.
- `activity.rs` — bus `upsert/remove/remove_prefix/purge_expired` → event ke UI; dedupe.
- `island.rs` — posisi (dock tengah-atas work area / home tersimpan, clamp, anchor top/bottom), snap magnet 60×48, poller kursor (16/60 ms) → `set_ignore_cursor_events`, mode hantu (ALT = interaktif), hotkey Ctrl+Alt+Space / Ctrl+Alt+N.
- `google.rs` — OAuth 2.0 PKCE S256 + loopback `127.0.0.1:<port>` (batas 240 dtk), scope `openid email calendar.events.readonly tasks.readonly`; refresh token di Windows Credential Manager `Island/google-refresh-token`; poll 180 dtk (backoff ≤ 300), retry sekali saat 401, `invalid_grant` → activity `google:reauth`; alert acara (soon/start) cek tiap 10 dtk.
- `media.rs` — GSMTC: judul, artis, app, posisi, durasi, thumbnail (data URL ≤ 1,5 MB); kontrol toggle/next/prev.
- `win.rs` — FFI mentah: `GetCursorPos`, `GetAsyncKeyState`, `GetExtendedTcpTable`, `QueryFullProcessImageNameW`, `CredWrite/Read/Delete`.
- `tray.rs`, `commands.rs`, `lib.rs` (plugin: single-instance, autostart `--autostart`, global-shortcut, notification, dialog, opener).

## 3. Kontrak IPC

**Perintah (29):** `island_set_hit_rects(rects)`, `island_start_drag`, `island_info`, `island_set_ghost(on)`, `island_focus`, `island_hide`, `app_quit`, `open_url(url)`, `settings_get`, `settings_save(settings)`, `speed_snapshot`, `speed_reset_session`, `usage_report(mode)`, `export_report_png(data_url, file_name)`, `import_v3_history`, `activities_get`, `activity_action(id, action)`, `reminders_list`, `reminder_add(title, due_at, repeat)`, `reminder_update(id, title, due_at, repeat)`, `reminder_delete(id)`, `reminder_complete(id)`, `reminder_snooze(id, minutes?)`, `google_status`, `google_data`, `google_connect`, `google_disconnect`, `google_sync_now`, `media_control(action)`.

**Event (13):** `speed:tick`, `activity:upsert`, `activity:remove`, `settings:changed`, `reminders:changed`, `google:status`, `google:data`, `island:pointer{inside}`, `island:anchor{anchor}`, `island:ghost{on}`, `island:visible{on}`, `island:command{cmd}`, `island:notice{key,count}`.

## 4. Aktivitas

| Sumber | id | Slot | Prioritas | Pop-up |
| --- | --- | --- | --- | --- |
| Pengingat jatuh tempo | `reminder:{id}` | primary | 100 | ya, kunci = waktu efektif (tunda → muncul lagi) |
| Acara kalender | `cal:{eventId}` | primary | 90 | ya, per tahap `soon` / `start` |
| Peringatan kecepatan | `speed-alert:{dir}` | none | 80 | ya, kedaluwarsa 6 dtk |
| Google perlu login ulang | `google:reauth` | none | 70 | ya |
| Pengingat ≤ 15 mnt | `reminder-next` | primary | 60 | tidak (hitung mundur di compact) |
| Media | `media` | bubble (main / jeda < 120 dtk) | 40 / 15 | tidak |

Durasi pop-up di island: kecepatan 4,5 dtk · kalender 9 dtk · pengingat 30 dtk · lainnya 8 dtk.
Pop-up ditahan saat splash / quick-add / confirm / keluar; prioritas lebih tinggi menyela.
Island tersembunyi atau mode hantu → notifikasi Windows dari Rust.

## 5. View & ukuran (px logis, jendela 520×480 transparan)

splash 308×68 · compact 280×38 (aktivitas 220–360 sesuai judul) · expanded 420×236 ·
full 460×396 · settings 460×446 · quickadd 440×142 · confirm 344×176 · alert 380×132
(kecepatan: lebar dinamis × 64) · toast dinamis × 64 · exit 14×14.

Aturan (port V.3): hover 280 ms = intip, keluar 450 ms = lipat; klik = sematkan (bounce) /
lipat; Esc & klik kanan = kembali; blur jendela = lipat (kecuali form kotor / dialog);
toast & alert kembali ke view dasar terakhir; Settings menyunting salinan `form` dengan
konfirmasi buang perubahan.

## 6. Keputusan penting

- Integrasi **opt-in**; speed monitor 100% lokal. Scope Google **read-only**.
- Token hanya di Credential Manager; tidak di SQLite/JSON.
- Tanpa crate keyring/process: FFI Win32 langsung (lebih ringan).
- Kalender dipoll dengan jendela waktu (now−6 j … akhir besok) — `syncToken` tidak bisa dipakai bersama `timeMin/timeMax`.
- Spotify cukup lewat GSMTC (lokal, tanpa API Spotify).
- Parser quick-add ID/EN di frontend (`quickadd.ts`), bisa diuji; edit pengingat = teks yang di-parse ulang (`reminderToText`).

## 7. Verifikasi (lingkungan tanpa Windows / tanpa unduh paket)

- Rust: `cargo check` dengan stub API (dicocokkan ke docs.rs Tauri 2.13 + plugin + crate), cfg Windows & non-Windows → 0 error; cek `Send` untuk perintah async.
- Frontend: konverter `.svelte → .ts` + `tsc` (skrip + ekspresi template) → 0 error; props komponen cocok; nama perintah/argumen/event cocok dengan Rust; 70 unit test lulus di 4 zona waktu.
- Belum: kompilasi Svelte & build Tauri nyata di Windows (dilakukan user: `npm install` → `npm run tauri dev`).

## 8. Berikutnya

Modul Timer/Pomodoro · centang Google Tasks dari island (scope tulis) · ringkasan pemakaian
mingguan · tema terang · per-monitor DPI test · auto-update (plugin updater).
