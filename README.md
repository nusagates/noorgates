# NoorGates

Aplikasi desktop Windows ringan untuk menemani ibadah dan produktivitas harian Anda: jadwal shalat 8 waktu, pengingat alarm layar penuh, timer fokus Pomodoro, widget mengambang, dan Mushaf Al-Qur'an digital 604 halaman dengan mode Tajwid serta animasi 3D *page flip*.

## Download

- **Microsoft Store:** [Download NoorGates di Microsoft Store](https://apps.microsoft.com/detail/9PK1264SR326) *(segera tersedia setelah sertifikasi)*
- **GitHub Releases (Gratis / Portabel):** [Download versi terbaru di GitHub Releases](https://github.com/nusagates/noorgates/releases/latest)
  - Unduh **`NoorGates-windows-x64.exe`** (langsung klik 2x untuk menjalankan tanpa instalasi) atau **`NoorGates-windows-x64-portable.zip`**.

## Fitur Utama

- **Jadwal Shalat 8 Waktu:** Imsak, Subuh, Terbit, Dhuha, Zuhur, Ashar, Maghrib, dan Isya dengan hitung mundur otomatis & pilihan kota.
- **Mushaf Al-Qur'an 604 Halaman:** Rasm Utsmani standar Madinah dengan mode Tajwid berwarna, terjemahan Indonesia, dan animasi balik halaman 3D.
- **Timer Pomodoro & Alarm Kustom:** Durasi kerja/istirahat & jadwal aktif (24 jam atau jam tertentu) dapat disesuaikan, plus daftar alarm aktif dengan pengingat ulang.
- **Animasi Pengingat Layar Penuh:** Tampilan animasi khusus saat waktu shalat tiba maupun saat istirahat Pomodoro (dilengkapi mode kunci waktu / soal matematika, opsi *auto-close*, dan pintasan darurat **`Ctrl + Shift + X`** untuk menutup paksa kapan saja).
- **Widget Mengambang & System Tray:** Pantau hitung mundur langsung dari desktop.
- **Suara Alarm Pilihan & Kustom:** Gunakan nada bawaan atau file audio MP3/WAV sendiri.

## Build dari Source (Developer)

Membutuhkan Rust (`stable-x86_64-pc-windows-gnu`) dan MinGW (`windres`):

```powershell
cargo build --release
```

Hasil binary berada di `target/release/noorgates.exe`.
