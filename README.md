# Island V.4.0 — Dynamic Island untuk desktop Windows

Penerus **NetSpeed Monitor V.3.0**, dibangun ulang dengan **Tauri 2 + Svelte 5 + Rust**
sesuai rancangan whiteboard. Satu pil hitam di tengah atas layar yang:

- **Kecepatan internet** (port V.3): ↓/↑ live, kartu + sparkline yang bergulir halus,
  denyut kuning saat melewati batas, pop-up peringatan, laporan harian / mingguan / bulanan
  dengan tooltip + daftar aplikasi, ekspor PNG 1920×1080, sesi & total hari ini.
- **Pengingat**: ketik bahasa sehari-hari (`besok jam 9 rapat tim`, `tiap senin jam 9 standup`),
  hitung mundur di island 15 menit sebelum waktunya, pop-up dengan **Tunda / Selesai**,
  notifikasi Windows saat island tersembunyi atau mode hantu.
- **Google Calendar & Google Tasks** (opsional, *read-only*): acara berikutnya + tugas jatuh
  tempo, pop-up "mulai 10 menit lagi" dan "sedang berlangsung".
- **Media yang sedang diputar** (Spotify, browser, dll. lewat kontrol media Windows, tanpa
  login): gelembung *split island* + kontrol putar / jeda / lanjut.

Semua animasi bentuk island memakai *spring* di GPU (WebView2), jadi tepinya halus dan
gerakannya mulus, tidak lagi patah-patah seperti versi Tkinter.

<img src="docs/preview.png" width="560" alt="Pratinjau Island V.4.0">

> Pratinjau di atas dirender statis dari CSS asli komponen (font Inter, bukan Segoe UI).

---

## 1. Yang perlu dipasang (sekali saja)

| Kebutuhan | Catatan |
| --- | --- |
| **Node.js ≥ 22.12** | https://nodejs.org (Vite 8 butuh versi ini) |
| **Rust (MSVC)** | https://rustup.rs → pilih *default* (stable-x86_64-pc-windows-msvc) |
| **Visual Studio Build Tools** | centang *Desktop development with C++* (MSVC + Windows SDK) |
| **WebView2 Runtime** | sudah ada di Windows 10/11 |

## 2. Menjalankan

```powershell
cd island
npm install
npm run tauri dev      # mode pengembangan (hot reload untuk UI)
```

Build pertama Rust agak lama (±3–6 menit), berikutnya cepat.

Membuat installer:

```powershell
npm run tauri build
# hasil: src-tauri\target\release\bundle\nsis\Island_4.0.0_x64-setup.exe
```

Ikon sudah disediakan. Kalau mau ganti logo: `npx tauri icon logo.png` (PNG persegi ≥ 1024 px).

## 3. Pindahan dari V.3

Saat pertama jalan, Island otomatis mencari `netspeed_stats.json` (di samping `.exe`,
`D:\Apps\NetSpeedMonitor\`, `D:\vscode\`, `D:\vscode\dist\`) lalu mengimpor riwayat
pemakaian **dan** pengaturan (batas kecepatan, toggle). Bisa juga manual:
**Pengaturan → Data → Impor riwayat V.3**. Impor aman diulang (tidak menggandakan data).

## 4. Cara pakai

| Aksi | Hasil |
| --- | --- |
| Arahkan kursor ke island | *Intip* (expanded) — menjauh = kembali kecil |
| Klik island | Sematkan expanded · klik lagi = lipat |
| Klik di luar island / **Esc** / klik kanan | Kembali satu langkah |
| Tab di atas (⚡ 🔔 📅 ♪) | Ganti modul: Kecepatan, Pengingat, Kalender, Media |
| Seret island | Pindah posisi (matikan dulu *Kunci di tengah atas*); dekat tengah atas = nempel |
| **Ctrl+Alt+Space** | Tambah pengingat cepat dari mana saja |
| **Ctrl+Alt+N** | Mode hantu (island tembus klik; tahan **ALT** untuk berinteraksi) |
| Ikon tray | Klik = tampil/sembunyi · menu: pengingat baru, mode hantu, pengaturan, keluar |

### Contoh kalimat pengingat

| Ketik | Jadi |
| --- | --- |
| `besok jam 9 meeting tim` | Besok 09:00 — "Meeting tim" |
| `10 menit lagi angkat jemuran` | 10 menit dari sekarang |
| `jam 3 sore telpon ibu` | Hari ini 15:00 |
| `nanti malam jam 8 nonton bola` | Hari ini 20:00 |
| `lusa 14:30 dokter gigi` | Lusa 14:30 |
| `tgl 25 jam 10 bayar listrik` / `25/12 08:00 natal` | Tanggal tertentu |
| `tiap hari jam 7 minum obat` | Harian 07:00 |
| `tiap senin jam 9 standup` / `hari kerja jam 8 cek email` | Mingguan / Senin–Jumat |
| `tomorrow 9am standup`, `in 15 min stretch`, `every monday 9am gym` | Bahasa Inggris juga bisa |

Pratinjau hasil (tanggal, jam, pengulangan) tampil sebagai chip sebelum disimpan.
Kalau waktu tidak terbaca, default-nya 1 jam lagi.

## 5. Menghubungkan Google Calendar & Tasks (opsional)

Island memakai OAuth milikmu sendiri, jadi data tidak lewat server pihak ketiga.

1. Buka https://console.cloud.google.com → buat project baru (mis. "Island").
2. **APIs & Services → Library** → aktifkan **Google Calendar API** dan **Google Tasks API**.
3. **Google Auth Platform → Branding**: isi nama aplikasi + email. **Audience**: tipe
   *External*, lalu tambahkan akun Google-mu di **Test users**.
4. **Clients → Create client → Desktop app** → salin **Client ID** dan **Client secret**.
5. Di Island: **Pengaturan → Google** → tempel keduanya → **Simpan** → **Hubungkan Google**.
   Browser terbuka, pilih akun, izinkan. Selesai.

Catatan:
- Izin yang diminta hanya **baca**: `calendar.events.readonly`, `tasks.readonly` (+ email).
- *Refresh token* disimpan di **Windows Credential Manager** (`Island/google-refresh-token`),
  tidak pernah di file atau database. **Putuskan** = token dicabut + dihapus.
- Selama status aplikasi Google masih **Testing**, Google mengakhiri izin setelah 7 hari.
  Island akan memunculkan pop-up "Hubungkan ulang Google". Supaya permanen, ubah status ke
  **In production** di *Audience* (untuk pemakaian pribadi cukup lewati layar "aplikasi belum
  diverifikasi").

## 6. Arsitektur (sesuai whiteboard)

```
island/
├─ src/                         ← UI: Svelte 5 (TypeScript)
│  ├─ shell/Island.svelte       Island Shell: bentuk + spring + hit-test + drag
│  ├─ shell/Compact.svelte      tampilan kecil (kecepatan / aktivitas)
│  ├─ shell/Bubble.svelte       gelembung split-island (media)
│  ├─ views/                    Expanded, Full, Settings, QuickAdd, Alert, Toast, Confirm, Splash
│  ├─ modules/speed|reminders|calendar|media/
│  ├─ lib/state.svelte.ts       store + state machine tampilan (port logika V.3)
│  ├─ lib/activity.ts           Activity Manager: siapa yang "memiliki" island
│  ├─ lib/quickadd.ts           parser bahasa alami ID/EN
│  ├─ lib/i18n.ts               teks Indonesia (default) / English
│  └─ lib/report-png.ts         ekspor laporan 1920×1080
├─ src-tauri/src/               ← Backend: Rust
│  ├─ speed.rs                  sysinfo: adaptor fisik, sampling app per jam, alert
│  ├─ reminders.rs              scheduler pengingat (tick 1 dtk, ulang harian/mingguan/hari kerja)
│  ├─ db.rs                     SQLite: kv, usage_hourly, usage_apps, reminders
│  ├─ activity.rs               Activity bus (upsert/remove → event ke UI)
│  ├─ island.rs                 posisi/dock, click-through, mode hantu, hotkey
│  ├─ tray.rs                   ikon & menu tray
│  ├─ google.rs                 OAuth PKCE loopback, sinkron Calendar/Tasks, alert acara
│  ├─ media.rs                  Windows GSMTC (Spotify, browser, …)
│  └─ win.rs                    Win32 FFI: kursor, ALT, tabel TCP, Credential Manager
└─ tests/run.ts                 70 unit test (parser, Activity Manager, grafik, i18n)
```

**Prioritas aktivitas** (yang tertinggi menguasai island; kecepatan live = tampilan dasar):
pengingat jatuh tempo 100 · acara kalender 90 · peringatan kecepatan 80 (pop-up) ·
Google perlu login ulang 70 (pop-up) · pengingat ≤ 15 menit lagi 60 · media 40 (gelembung).

**Data** tersimpan di `%APPDATA%\com.yogidharma.island\island.db` (SQLite). Riwayat
pemakaian per jam disimpan lengkap; detail aplikasi per jam disimpan 400 hari.

## 7. Pengembangan

```powershell
npm test                 # 70 unit test logika UI
npm run check            # svelte-check (tipe di komponen)
cd src-tauri; cargo clippy
```

## 8. Status & catatan jujur

Proyek ini disusun di lingkungan tanpa Windows dan tanpa akses unduh paket, jadi
**belum pernah dikompilasi penuh**. Yang sudah diverifikasi:

- Kode Rust lolos *type-check* (`cargo check`, target Windows) terhadap tiruan API yang
  dicocokkan dengan dokumentasi resmi Tauri 2.13 / plugin / crate — 0 error.
- Semua skrip & ekspresi template Svelte lolos `tsc` lewat konverter, props komponen cocok,
  nama perintah/argumen/event IPC cocok dengan Rust, 70 unit test lulus di 4 zona waktu.

Jadi kemungkinan masih ada error kecil saat build pertama (biasanya versi crate atau tanda
tangan fungsi). Kalau muncul, salin pesan error-nya, nanti saya perbaiki.

Belum dibuat (langkah berikut di roadmap): modul **Timer/Pomodoro**, centang tugas Google
dari island (butuh izin tulis), dan sinkron dua arah.
