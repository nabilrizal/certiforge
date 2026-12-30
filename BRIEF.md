# Brief Proyek: CertiForge — Generator Sertifikat & Dokumen Massal Open Source untuk Windows

> **Status:** Final tahap perencanaan — spec & rencana **disetujui pengguna** (30 Desember 2026). **Tidak ada eksekusi/kode**; repositori git/GitHub dan metode eksekusi diurus pengguna sendiri.
> **Nama produk final:** **CertiForge** (keputusan pengguna; konflik nama diketahui dan diterima — lihat §2.3).
> **Dokumen ini adalah pintu masuk tunggal.** Detail riset, desain, dan rencana kerja ada di dokumen turunan yang ditautkan di §10.

---

## 1. Ringkasan eksekutif

**CertiForge** adalah aplikasi desktop Windows (juga bisa di-build untuk platform serupa) yang mengubah satu file latar (gambar PNG/JPG atau PDF) menjadi template sertifikat/dokumen: pengguna menempatkan bidang teks, teks data, nomor otomatis, kode QR, gambar, dan tanda tangan secara drag-and-drop; mengimpor data peserta dari CSV/TSV/Excel/ODS; lalu menghasilkan ratusan hingga ribuan PDF siap cetak dalam satu folder dan arsip ZIP — **sepenuhnya offline, tanpa akun, tanpa telemetri, tanpa mengunggah data**.

Aplikasi ini ditargetkan dipublikasikan di GitHub sebagai proyek **open source penuh** dengan lisensi `MIT OR Apache-2.0`, tanpa versi Pro tertutup.

| Aspek | Keputusan |
|---|---|
| Nama produk | **CertiForge** (final, keputusan pengguna; alternatif yang dicek bebas: CertiKarta, Sertiforge, CertiLokal, KarsaCert) |
| Platform | Windows 10 22H2 / Windows 11 x64 (WebView2), installer NSIS per-user |
| Stack | Rust 1.101 (workspace: core, CLI, app) + Tauri 2.13 + Svelte 5 + TypeScript + Vite 8 |
| PDF final | KRilla 0.8 (+ cosmic-text 0.19) sebagai default; *decision gate* Fase 0 membandingkan Typst 0.15 dan printpdf 0.14 |
| Pratinjau | Rasterisasi **PDF final** via PDFium (`pdfium-render`) → WYSIWYG |
| Ingest data | CSV/TSV/Excel (XLSX/XLS)/ODS via `calamine` + `csv` + `encoding_rs`, toleran locale Indonesia |
| Lisensi | Kode `MIT OR Apache-2.0`; font Plus Jakarta Sans (OFL 1.1); PDFium (BSD-3-Clause + lisensi pihak ketiga disalin) |
| Estimasi | **9–12 minggu** (1 pengembang, ±30–35 jam/minggu) untuk M0–M7 |

---

## 2. Ringkasan hasil riset

Riset lengkap dengan sumber ada di [`reports/Generator sertifikat batch open source.md`](reports/Generator%20sertifikat%20batch%20open%20source.md); catatan mentah per topik ada di [`research_notes/Generator sertifikat batch open source/`](research_notes/Generator%20sertifikat%20batch%20open%20source/).

### 2.1 Keluhan & kebutuhan pengguna yang berulang

Dari forum (Reddit, Komunitas Microsoft, forum desain), ulasan produk pesaing, dan diskusi pengguna di Indonesia, masalah yang paling sering muncul:

1. **Data tidak cocok / kolom bergeser** — CSV dengan pemisah titik koma atau desimal koma (format Excel Indonesia) terpecah salah; encoding Windows-1252/UTF-16 merusak nama beraksen; NIM berawalan nol hilang (`001234` → `1234`); tanggal `01/02/2026` ambigu; baris kosong menghasilkan PDF sampah.
2. **Nama panjang terpotong atau keluar kotak** — tanpa auto-fit/wrap yang terukur, nama dengan gelar panjang menabrak latar. Sebaliknya, auto-fit tanpa lantai ukuran membuat teks mustahil dibaca.
3. **Pratinjau tidak sama dengan hasil cetak** — editor WYSIWYG yang merender dengan mesin berbeda dari PDF akhir sering meleset (font fallback, spasi, posisi). Pengguna baru tahu setelah mencetak 200 lembar.
4. **Mencetak F4/Folio dan A4** — kebutuhan kertas F4 (215×330 mm) yang lazim di Indonesia tidak didukung rapi; margin dan skala meleset saat mencetak.
5. **Batch rapuh** — proses gagal di tengah tanpa tahu baris mana yang berhasil; menimpa berkas lama; tidak ada laporan; tidak bisa dilewati/diulang hanya untuk baris gagal; aplikasi membeku saat memproses ribuan berkas.
6. **Privasi** — tool online meminta unggah data peserta (nama, NIM, foto, tanggal lahir). Institusi tidak boleh/tidak nyaman mengunggahnya; UU PDP 27/2022 menambah tekanan kepatuhan.
7. **Biaya & lisensi** — Canva/Certifier/Substital berlangganan atau ber-watermark; tools lain berhenti di 20–30 baris atau hanya A4 portrait.
8. **QR tidak terbaca setelah dicetak** — QR raster kecil, tanpa quiet zone, terdistorsi saat di-resize; pengguna juga bingung membedakan "QR berisi tautan verifikasi" dengan "sertifikat terverifikasi" (klaim keaslian palsu).
9. **Instalasi & kepercayaan** — installer unsigned memicu SmartScreen; ketiadaan checksum, kebijakan privasi, dan update yang aman membuat pengguna institusi ragu.

### 2.2 Prior art & celah pasar

- **Pesaing global:** Canva (manual, berlangganan), Certifier & Bulk Certificate Generator (SaaS, unggah data), Adobe/Word mail-merge (tidak ada auto-fit/QR/panduan visual, F4 bermasalah), tools open source lama berbasis LaTeX/Python/Node (kloning raster, CLI, kurang ramah pengguna Windows).
- **Celah yang diambil CertiForge:** (a) desktop offline-native untuk Windows dengan installer mudah; (b) editor visual drag-and-drop dengan **pratinjau dari PDF asli**; (c) ingest data toleran format Indonesia (pemisah `;`, koma desimal, F4, nama bergelar panjang); (d) batch tahan banting (jeda/batal, atomik, laporan, ulangi yang gagal dengan penomoran tetap); (e) proyek terbuka penuh dengan lisensi permisif, tanpa telemetri, dan dokumentasi Bahasa Indonesia.

### 2.3 Nama produk: **CertiForge** — konflik nama diketahui dan diterima

Riset menemukan nama **CertiForge** sudah terpakai padat: ±20 repositori GitHub (termasuk `Not-Buddy/certiforge`, `abusuraihsakhri/CertiForge`), produk Windows komersial "CERTIFORGE" (ApexPaths) dengan positioning hampir identik, nama pengguna GitHub `certiforge`, serta domain `.com/.app/.dev/.nl` terdaftar. Rekomendasi riset saat itu: pindah ke **CertiKarta** (bebas di npm, crates.io, PyPI, GitHub, dan domain terkait), dengan alternatif Sertiforge, CertiLokal, KarsaCert.

**Keputusan pengguna (30 Des 2026): nama final tetap CertiForge**, dengan kesadaran penuh atas konflik tersebut. Konsekuensi yang ditangani sebelum rilis publik 1.0 (tercatat di checklist go-live Task 29):

- Repositori publik memakai nama `certiforge` di bawah akun/organisasi GitHub pengguna sendiri (nama repo per-akun tetap bisa dipakai; bukan klaim atas nama `certiforge` global).
- Pembersihan merek: pencarian DJKI kelas 9/42, USPTO/EUIPO bila menargetkan global, dan pemilihan domain dengan TLD yang masih tersedia (`.id`, `.my.id`, `.io`, dll.).
- Pembedaan jelas di README/positioning dari produk ApexPaths CERTIFORGE dan repo bernama mirip, tanpa klaim afiliasi.

Direktori kerja lokal tetap `D:\Workspace\Apps\certiforge`; seluruh identifier kode memakai `certiforge` (crate `certiforge-core`, `certiforge-cli`, `certiforge-app`; application id `id.certiforge.app`; env var `CERTIFORGE_*`).

### 2.4 Temuan teknis kunci

- **PDF engine** adalah keputusan arsitektur terbesar. Tiga kandidat berbasis Rust yang lolos lisensi permisif: **krilla** (ringan, kontrol penuh), **Typst** (layout engine lengkap, binary lebih besar), **printpdf** (imperatif, PDF/A). Keputusan ditunda ke *spike* Fase 0 berbasis data nyata → ADR 0001. Trait `PdfBackend` membuat penggantian murah.
- **Preview = PDF final.** Merender halaman PDF yang sama melalui PDFium menghilangkan seluruh kelas bug "pratinjau beda dengan cetak".
- **PDFium** (BSD-3-Clause) dipilih daripada pustaka render PDF lain karena kualitas dan kecepatan; CVE ditangani dengan pembaruan rutin dan isolasi worker di v1.1. Versi di-pin (`chromium/8244`), DLL diunduh skrip dengan verifikasi SHA-256 (tidak di-commit).
- **Ruang lingkup PDF v1.0:** latar PDF dirasterisasi 300 DPI saat impor (sederhana, andal). Penggabungan vektor latar PDF ditunda ke v1.1.

---

## 3. Keputusan produk

### 3.1 Pengguna sasaran

Panitia pelatihan/acara, staf akademik (sekolah/kampus), lembaga kursus, organisasi/komunitas, dan panitia lomba di Indonesia yang membuat 50–2.000 sertifikat per kegiatan dengan data di spreadsheet. Bahasa Indonesia adalah default; tersedia Inggris.

### 3.2 Alur utama (wizard 4 langkah)

```
Beranda → (1) Tata Letak → (2) Data Peserta → (3) Pratinjau → (4) Ekspor → Dialog Proses → Layar Hasil
```

- **Beranda:** "Buat Template Baru" (unggah PNG/JPG/PDF), "Mulai dari Template Siap Pakai" (6 preset), "Proyek Terakhir", pernyataan privasi permanen, ganti bahasa ID/EN.
- **Langkah 1 — Tata Letak:** dialog template baru (nama, kertas default **F4/Folio 215×330 mm**, orientasi, "sesuaikan dengan berkas"); kanvas dengan bidang drag/resize/rotate, snapping, penggaris mm, guide; panel bidang (Teks, Teks Data, Nomor Otomatis, Kode QR, Gambar, Tanda Tangan); panel properti; panel lapisan; undo/redo; nudge keyboard; simpan proyek `.ckproj` + autosave.
- **Langkah 2 — Data Peserta:** impor CSV/TSV/XLSX/XLS/ODS; deteksi & override encoding/pemisah; pemilih sheet; header row; inferensi & override tipe kolom; pemetaan kolom otomatis (nama + sinonim) yang bisa ditimpa; tabel virtual dengan status **Siap / Perhatian / Perbaiki / Dilewati**; edit inline; ringkasan "117 dari 120 baris akan dibuatkan PDF"; "Data Contoh"; unduh templat CSV; simpan data bersih.
- **Langkah 3 — Pratinjau:** PNG dari **PDF asli** untuk peserta terpilih (dropdown + cari), tombol **"Nama terpanjang"** dan **"Baris bermasalah"**, banner "memakai data contoh" bila belum ada data nyata.
- **Langkah 4 — Ekspor:** folder tujuan, pola nama berbasis token + pratinjau 3 nama, opsi ZIP & gabung PDF, deteksi bentrok berkas (default **Ganti Nama** / Timpa / Lewati); mulai → dialog progres (ETA setelah 5 berkas, Jeda/Lanjutkan, Batalkan dengan konfirmasi, hasil parsial tersimpan) → layar hasil (berhasil/gagal + alasan, "Buka Folder", "Coba Lagi yang Gagal", "Lanjutkan yang Belum", buka laporan).

### 3.3 Keputusan semantik yang sudah dipin

1. **Penomoran otomatis deterministik.** Nilai nomor = `start + export_sequence`, dengan `export_sequence` = urutan 0-based di antara baris yang benar-benar diekspor (status Siap/Perhatian; bukan Dilewati/Error) menurut urutan dataset. "Coba Lagi" atau "Lanjutkan" memakai `export_sequence` dan nama berkas dari snapshot validasi — nomor tidak bergeser.
2. **Gabung PDF (`combinePdf`, default mati).** Menulis `gabungan.pdf` di folder keluaran berisi halaman semua baris yang lolos perencanaan, urut `export_sequence`; selalu dibangun ulang tiap run (termasuk retry subset). PDF per-baris tetap ditulis.
3. **ZIP (`createZip`, default aktif)** berisi PDF per-baris dari run ini + `laporan-ekspor.csv` + `gabungan.pdf` bila ada.
4. **Token & mapping.** `{{kolom}}` / `{{kolom|filter}}`; `{{nomor}}` valid di teks, QR, dan pola nama berkas. Bidang Nomor Otomatis punya `key` (default `nomor`, `^[a-z][a-z0-9_]*$`, unik); token mencari autoNumber dulu, lalu kolom data. `Mapping` adalah lapisan ganti nama placeholder→kolom data per template (berlaku global untuk teks, QR, nama berkas).
5. **Edit inline** hanya tinggal di dataset sesi (state Rust); file sumber tidak pernah ditimpa; tidak ikut tersimpan di `.ckproj` (`embedData` selalu `false` di 1.0). Tersedia "Simpan Data Bersih" (UTF-8 BOM + peringatan saat menutup bila ada edit belum disimpan).
6. **Penamaan berkas aman Windows:** sanitasi karakter terlarang & nama cadangan (`CON`, `NUL`, …), batas 120 karakter, sufiks `_2`, `_3` untuk bentrok (case-insensitive, termasuk berkas yang sudah ada), nama kosong → `sertifikat-0007.pdf`.
7. **Batch:** tulis atomik (`.part` → rename), 3 kegagalan I/O berturut-turut menghentikan antrean, laporan `laporan-ekspor.csv` dengan netralisasi formula spreadsheet, preflight ruang disk.

### 3.4 Lingkup rilis 1.0 dan yang sengaja ditunda

**Termasuk 1.0:** semua di §2–§3; 6 template siap pakai (Sertifikat Pelatihan F4 lanskap, Piagam Penghargaan F4 lanskap, Surat Tugas A4, Sertifikat Kursus A4, Kartu Peserta A6, Piagam Komunitas F4 potret); installer NSIS per-user; updater bertanda tangan minisign (pemeriksaan manual); CLI headless (`validate`, `generate`, `preview`, `bench`).

**Bukan bagian 1.0:** email/pengiriman, tanda tangan digital PAdES/PDF/A, bidang kondisional/aturan logika, template multi-halaman, cloud/sinkronisasi/kolaborasi, verifikasi QR daring, logo di dalam QR, editor kode, plugin. Penggabungan latar PDF vektor → **v1.1**.

### 3.5 Model bisnis & komunitas

OSS penuh, tanpa fitur inti terkunci. Monetisasi masa depan (bila ada) lewat donasi/sponsor, dukungan, pelatihan, atau paket template — bukan versi Pro tertutup, agar tetap memenuhi syarat SignPath Foundation. Kontribusi dengan **DCO** (`git commit -s`), bukan CLA.

---

## 4. Arsitektur & stack

### 4.1 Stack

| Lapisan | Pilihan | Versi (pin) |
|---|---|---|
| Bahasa inti | Rust, edisi 2024, toolchain 1.101.0 | 1.101 |
| Shell desktop | Tauri 2 (NSIS, auto-updater, dialog, opener, log, single-instance) | 2.13.x |
| Frontend | Svelte 5 (runes) + TypeScript + Vite 8 + Moveable | Moveable 0.53 |
| PDF final | krilla (+ cosmic-text 0.19) — *fallback* Typst 0.15 / printpdf 0.14 via ADR 0001 | krilla 0.8.2 |
| Rasterisasi pratinjau | pdfium-render + PDFium `chromium/8244` | 0.9.8 |
| Ingest | calamine, csv, encoding_rs, chardetng | 0.41 / 1.4 |
| QR | qrcode (encode) + rxing 0.9.4 (decode test) | 0.15 |
| Lain-lain | zip 9.10.1, rayon, clap, image, sha2, chrono | — |

Seluruh dependensi harus berlisensi MIT/Apache-2.0/BSD/ISC/Zlib/OFL — **GPL/AGPL dilarang** (karena itu MuPDF/Poppler ditolak); ditegakkan `cargo-deny`.

### 4.2 Workspace & komponen

```
crates/
├─ certiforge-core   # pustaka murni tanpa UI/filesystem-UI: model, format, nama, .ckproj,
│                    # ingest, fonts+layout teks, QR, plan_page, validasi, backend PDF,
│                    # raster PDFium, preview, mesin batch
├─ certiforge-cli    # CLI headless: validate | generate | preview | bench (+ make_presets)
└─ certiforge-app    # Tauri commands, AppState (registry aset, font, dataset, validasi, job)
src/                 # frontend Svelte: lib/{ipc,stores,editor,panels,data,i18n}, routes/
resources/           # fonts (OFL), pdfium (unduhan, tidak di-commit), templates (preset)
design/presets/      # SVG sumber preset + definisi bidang
e2e/ e2e-tauri/      # Playwright (mock IPC) + smoke WebdriverIO/tauri-driver
```

- **Satu sumber kebenaran layout:** `plan_page()` di core menghasilkan `PagePlan` (elemen terposisi dalam pt, mm di permukaan) untuk koordinat, font, gambar, QR. Backend PDF (krilla) merendernya; pratinjau dan batch memakai jalur yang sama.
- **State Rust adalah sumber kebenaran data:** dataset lengkap, hasil validasi, dan registry aset/font hidup di `AppState`; frontend hanya menerima ringkasan/DTO (halaman tabel ≤200–500 baris) sehingga 10.000 baris tidak membebani IPC.
- **Keamanan IPC:** Tauri capabilities tanpa izin `fs:` — semua akses berkas lewat command Rust yang memvalidasi path; CSP ketat tanpa konten remote; dialog hanya lewat plugin dialog.
- **Format proyek `.ckproj`:** ZIP berisi `project.json` (skema berversi `schemaVersion: 1`) + `assets/*` + `fonts/*`; pembaca memakai allowlist entri, batas ukuran/entri, tolak path traversal/symlink/entri asing, mendukung migrasi skema.

### 4.3 Format data & aturan layout

- Satuan internal: `Mm100` (1/100 mm) dan `Pt100` (1/100 pt); konversi mm→pt hanya di backend.
- Auto-fit teks: kandidat ukuran font kelipatan 0,25 pt dalam `[minFontSize, fontSize]`, dicari biner dari terbesar; mode `shrink` (satu baris), `wrapShrink` (bungkus ≤ `maxLines`), `none`; overflow → peringatan `TextOverflow` + elipsis bila perlu.
- QR selalu vektor dari `qrcode` (bukan gambar), quiet zone default 4 modul, ECC default M.
- Gambar: `contain` (letterbox) atau `cover` (crop tengah) dihitung di `plan_page`; path gambar dari kolom data dibatasi ke folder file data (tolak path absolut/`..`).
- Tanggal: format masukan `dd/MM/yyyy`, `MM/dd/yyyy`, `yyyy-MM-dd`; ambigu → kolom tetap Teks + peringatan `AmbiguousDate` sampai pengguna memilih format. Keluaran: `30 Desember 2026` / `30/12/2026` / `2026-12-30`.
- Angka: terima `1.234,56` maupun `1234.56`; output ribuan titik, desimal koma; `Rp` tersedia.

---

## 5. Keamanan, privasi & lisensi

- **Privasi:** nol telemetri, nol akun, nol unggahan. Satu-satunya koneksi keluar adalah pemeriksaan pembaruan manual (opsional, ke GitHub Releases) yang hanya mengirim informasi versi/OS standar HTTP; tidak pernah data peserta. Dinyatakan di `PRIVACY.md` dan catatan permanen di Beranda.
- **Model ancaman:** file proyek `.ckproj`, CSV/XLSX/ODS, gambar, PDF latar, dan font pengguna semuanya diperlakukan tidak tepercaya — batas ukuran/baris/entri/piksel, validasi magic bytes, decode dengan batas, penolakan zip slip/symlink, tanpa `unwrap()` pada input (fuzz + proptest).
- **QR jujur:** QR v1.0 hanya membawa konten yang ditentukan pengguna (mis. tautan verifikasi milik sendiri); UI tidak pernah menyebut "terverifikasi". Verifikasi kriptografis penerbit direncanakan v1.2 (ADR 0003).
- **CSS injection & path:** nama berkas disanitasi; path aset dinormalisasi; pesan error tidak membocorkan path sistem di luar konteks yang dipilih pengguna.
- **Rantai pasok:** versi crate di-pin (terutama parser), `cargo-deny` allowlist lisensi, `cargo-audit`, CodeQL, semua GitHub Action di-pin ke SHA commit 40-hex, `permissions` minimal, rilis lewat GitHub Environment `release` dengan reviewer wajib.
- **Signing Windows (bertahap):** v0.x unsigned + SHA-256 + attestation build provenance (jujur soal peringatan SmartScreen); jalur gratis **SignPath Foundation** (OSS, syarat tanpa dual-licensing) atau **Certum OSS** €49/tahun. Azure Artifact Signing tidak tersedia untuk individu di Indonesia. Signing tidak menghapus reputasi SmartScreen secara instan.
- **Lisensi:** kode `MIT OR Apache-2.0` + `NOTICE`; aset orisinal CC0; Plus Jakarta Sans OFL 1.1; PDFium BSD-3-Clause + salinan lisensi pihak ketiga di `resources/pdfium/` dan `THIRD_PARTY_LICENSES.md`.

---

## 6. UI/UX

- **Prinsip:** wizard linear dengan stepper selalu terlihat; bahasa Indonesia sebagai default; satu tombol utama per layar; status tidak mengandalkan warna saja (label + ikon); drag-and-drop selalu punya alternatif keyboard/input angka (wajib untuk WCAG 2.5.7 dan pengguna presisi).
- **Kanvas:** latar terkunci (klik ganda pada latar mengubahnya secara eksplisit), bidang dalam koordinat mm, snapping ke tepi/tengah bidang lain, tepi halaman, margin, dan guide; Alt menonaktifkan snap; penggaris mm; zoom Ctrl+roda, fit `Shift+1`, 100% `Shift+0`; nudge panah 1 mm (Shift 10 mm, Alt 0,1 mm); nudge/resize via panel angka; teks diedit inline dengan klik ganda.
- **Umpan balik:** pratinjau selalu dari PDF asli (debounce 150 ms); status per baris **Siap / Perhatian / Perbaiki / Dilewati**; ringkasan sebelum ekspor ("117 dari 120 baris akan dibuatkan PDF"); masalah ditautkan ke bidang/baris yang bermasalah; error selalu menyebut penyebab dan langkah perbaikan.
- **Aksesibilitas (target WCAG 2.2 AA):** target klik ≥ 24×24 px, fokus terlihat, kontras ≥ 4,5:1, `aria-live` untuk seleksi/progres (bukan tiap persen), dialog `<dialog>` dengan fokus terkurung, `prefers-reduced-motion`, dapat dioperasikan penuh dengan keyboard. Diaudit otomatis dengan axe-core di CI + uji manual (NVDA) tercatat di `docs/ACCESSIBILITY.md`.
- **Copy jujur:** "Data diproses di komputer Anda", "Tautan QR berisi konten yang Anda tentukan (bukan tanda tangan digital)", "PDF yang sudah dibuat tetap tersimpan" saat batal.
- **i18n:** semua string lewat katalog `t()` (id/en), paritas kunci diuji otomatis.

---

## 7. Roadmap & milestone

| Milestone | Isi | Estimasi | Gate/output |
|---|---|---|---|
| **M0 — Spike & keputusan** | Bandingkan krilla/Typst/printpdf (1 template × 1.000 baris); uji PDFium vs hayro; ADR 0001 | 1 minggu | Backend PDF final berbasis data |
| **M1 — Fondasi** | Workspace, CI, model template + validasi, format/token, penamaan, `.ckproj`, CLI stub | 1 minggu | `nextest` hijau di CI |
| **M2 — Ingest data** | CSV/TSV/XLSX/XLS/ODS, encoding/delimiter, tipe kolom, tanggal/angka id-ID | 1–1,5 minggu | Test parser + fixture |
| **M3 — Layout + PDF** | Font+shaping/auto-fit, QR vektor, gambar, pratinjau PDFium, golden raster, batch + ZIP + laporan, CLI | 2,5–3 minggu | 1.000 PDF dalam anggaran; QR ter-decode; laporan benar |
| **M4 — Aplikasi & editor** | Shell Tauri aman, IPC, kanvas/Moveable/snapping, panel, undo/redo, Beranda + langkah Tata Letak & Data Peserta, command dataset & batch | 3–3,5 minggu | E2E Playwright (editor, panel, data); keyboard-only |
| **M5 — Ekspor, preset, i18n & a11y** | Langkah Pratinjau & Ekspor di UI (progres, jeda/batal, hasil), 6 preset, katalog ID/EN lengkap, audit axe-core | 1–1,5 minggu | E2E alur penuh 3 PDF + ZIP dari UI; 6 preset lulus; a11y tanpa pelanggaran serius |
| **M6 — Packaging & rilis** | Ikon, NSIS per-user, updater bertanda tangan, workflow rilis berpagar, `RELEASE.md` | 1 minggu | Instal di Windows bersih; update vX→vX+1 |
| **M7 — Hardening & go-live** | Fuzz + proptest, path panjang Windows, CodeQL, dokumen OSS/legal/privasi, smoke `tauri-driver`, checklist go-live | 1,5–2 minggu | Checklist go-live lulus; v1.0.0 |

**Total ±9–12 minggu** (jika jalur Typst dipilih: hemat ±1–2 minggu di layout, tambah ±0,5–1 minggu integrasi; tambahkan 2–4 minggu bila ingin signing aktif dan uji lapangan lebih luas). Rencana implementasi memecah ini menjadi **29 task** dengan test-first (TDD) di tiap task — lihat [`docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md`](docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md).

### 7.1 Rilis bertahap pra-rilis → stabil

Rencana pengembangan bertahap ber-versi ada di [`docs/superpowers/plans/2026-12-30-certiforge-release-roadmap.md`](docs/superpowers/plans/2026-12-30-certiforge-release-roadmap.md): setiap milestone berakhir pada tag rilis + gate kualitas + penguji nyata, dengan feature freeze di RC dan kanal updater terpisah.

| Tahap | Versi / tag | Selesai di | Isi utama | Kanal |
|---|---|---|---|---|
| R0 | *(dev internal)* | Task 8 (M2) | ADR 0001, inti, `.ckproj`, ingest | artefak CI internal |
| R1 | `v0.1.0-alpha.1` | Task 17 (M3) | core lengkap + CLI headless (tanpa GUI) | pre-release manual |
| R2 | `v0.2.0-alpha.2` | Task 24 (M4) | aplikasi: Beranda, Tata Letak, Data Peserta | pre-release manual |
| R3 | `v0.3.0-beta.1` | Task 26 (M5) | alur lengkap + ekspor UI + 6 preset + i18n + a11y | beta publik (manual) |
| R4 | `v0.4.0-beta.2` | Task 27 (M6) | NSIS final, updater minisign, rilis berpagar | `latest-beta.json` |
| R5 | `v1.0.0-rc.1` (+ `rc.2`) | Task 29 (M7) | hardening, fuzz, dokumen OSS, pilot 5–8 pengguna | beta + pre-release |
| R6 | `v1.0.0` | setelah pilot | checklist go-live 100% | `latest.json` (stable) |

Aturan kunci: pre-release publik pertama = `v0.3.0-beta.1`; skema `.ckproj` + semantik penomoran/nama berkas dibekukan sejak beta.1; feature freeze di `v1.0.0-rc.1`; kanal stable (`latest.json`) baru terbit saat `v1.0.0`; klasifikasi bug P0–P3 dan kriteria GO/NO-GO ada di dokumen roadmap §6 dan §2 (R5).

### 7.2 Target performa (diverifikasi di ADR 0001 & `docs/PERF_BUDGET.md`)

- 1.000 PDF contoh (F4, latar 300 DPI) ≤ 120 detik di laptop 4 core; RSS puncak ≤ 1 GB; UI tidak membeku (job di thread terpisah + event).
- Pratinjau (render PDF + raster 1400 px) terasa instan (< 300 ms target) untuk satu halaman.
- ZIP 1.000 entri ≤ 30 detik (streaming, tanpa buffer seluruh arsip).

---

## 8. Risiko utama & mitigasi

| Risiko | Mitigasi |
|---|---|
| Pratinjau ≠ PDF final | Satu layout engine Rust; pratinjau dari PDF final; golden raster test yang di-bless manual |
| Mapping glyph cosmic-text → krilla rapuh | Spike Fase 0; fallback `rustybuzz`/`unicode-bidi`; jalur B Typst |
| Performa 1.000 PDF di bawah target | Benchmark Fase 0; cache font & latar; tanpa re-encode berulang; rayon; streaming ZIP |
| Crate 0.x berubah API | Pin versi; adapter `PdfBackend`; upgrade terjadwal |
| CVE PDFium / file jahat | Allowlist + batas ketat; update rutin; fuzz; v1.1 isolasi worker proses |
| Nama/merek | Nama CertiForge sudah terpakai (ApexPaths CERTIFORGE, repo GitHub, domain `.com/.app/.dev/.nl`); dimitigasi lewat pembedaan positioning + clearance formal (DJKI/domain) di checklist go-live sebelum 1.0 |
| SmartScreen & kepercayaan | Transparansi signing bertahap, checksum + attestation, kebijakan privasi; ajukan SignPath/Certum sebelum rilis stabil |
| WebView2 tidak tersedia | Installer bootstrapper + dokumentasi `offlineInstaller`; pesan error jelas |
| Lingkup melebar | Non-goals §3.4 ditegakkan; fitur baru harus lewat revisi spec |

---

## 9. Keputusan pengguna & status (spec §13)

Diputuskan pengguna pada 30 Desember 2026:

| # | Keputusan | Status |
|---|---|---|
| 1 | Nama produk final | **CertiForge** — final (konflik nama diketahui, §2.3) |
| 2 | Spec desain + rencana implementasi | **Disetujui** (termasuk lingkup MVP §3.4, OSS penuh tanpa Pro tertutup, `MIT OR Apache-2.0` + DCO) |
| 3 | *Decision gate* mesin PDF Fase 0 (krilla default vs Typst/printpdf) | Bagian dari rencana yang disetujui; diputuskan lewat ADR 0001 di Task 2 saat eksekusi dimulai |
| 4 | Inisialisasi repo git/GitHub | **Diurus pengguna sendiri** |
| 5 | Metode eksekusi (subagent per task vs inline per milestone) | **Diurus pengguna sendiri**, dipilih saat akan mengeksekusi |

**Batas tahap saat ini:** proyek **berhenti di perencanaan**. Tidak ada kode, dependensi, atau repositori git yang dibuat. Task 1 baru dimulai atas permintaan eksplisit pengguna.

---

## 10. Daftar dokumen & cara membaca

| Dokumen | Isi |
|---|---|
| **`BRIEF.md`** (dokumen ini) | Ringkasan tunggal untuk pengambil keputusan |
| [`docs/superpowers/specs/2026-12-30-certiforge-design.md`](docs/superpowers/specs/2026-12-30-certiforge-design.md) | Spec desain lengkap: goals/non-goals, constraints, pendekatan, arsitektur, format data, IPC, UI/UX, keamanan, testing, rilis, roadmap, risiko, keputusan terbuka |
| [`docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md`](docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md) | Rencana implementasi 29 task / 7 milestone, test-first, lengkap dengan interfaces, kode test, dan perintah verifikasi |
| [`docs/superpowers/plans/2026-12-30-certiforge-release-roadmap.md`](docs/superpowers/plans/2026-12-30-certiforge-release-roadmap.md) | Peta jalan rilis bertahap pra-rilis → stabil: R0–R6 (`v0.1.0-alpha.1` → `v1.0.0`), gate kualitas, klasifikasi bug, kanal updater, pilot pengguna, kebijakan yank |
| [`reports/Generator sertifikat batch open source.md`](reports/Generator%20sertifikat%20batch%20open%20source.md) | Laporan riset tersintesis dengan sumber dan implikasi desain |
| [`research_notes/Generator sertifikat batch open source/`](research_notes/Generator%20sertifikat%20batch%20open%20source/) | Catatan riset per topik: keluhan pengguna, prior art & gap (+ cek nama), stack Rust/Windows, UI/UX editor & batch, keamanan/lisensi/rilis OSS |

**Urutan membaca yang disarankan:** `BRIEF.md` → spec (§13 mencatat keputusan pengguna) → laporan riset (bila ingin melihat bukti/sumber) → rencana implementasi (pegangan saat eksekusi dimulai) → peta jalan rilis (tahapan pra-rilis sampai stabil).

**Catatan administrasi:** direktori `D:\Workspace\Apps\certiforge` **belum** berupa repositori git dan belum ada kode yang dibuat — proyek berhenti di tahap perencanaan sesuai keputusan pengguna; inisialisasi repo git/GitHub dan eksekusi menjadi urusan pengguna sendiri.
