# CertiForge — Design Doc (Spec)

**Tanggal:** 30 Desember 2026
**Status:** disetujui pengguna untuk tahap perencanaan (30 Desember 2026) — belum ada kode yang dibangun; inisialisasi repo git/GitHub dan metode eksekusi diurus pengguna sendiri
**Nama produk final:** **CertiForge** (keputusan pengguna; lihat §4.4 — konflik nama diketahui dan diterima). Direktori kerja saat ini tetap `D:\Workspace\Apps\certiforge`.
**Dokumen terkait:** `BRIEF.md` (ringkasan satu pintu) · `reports/Generator sertifikat batch open source.md` (laporan riset) · `docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md` (rencana implementasi) · catatan riset di `research_notes/Generator sertifikat batch open source/`.

---

## 1. Intent — mengapa produk ini ada

Panitia acara kampus, guru/dosen, staf administrasi, trainer, dan pengurus komunitas sudah punya desain (Canva/PDF/gambar) dan daftar peserta (Excel/CSV), tetapi langkah terakhirnya menyiksa: nama panjang meluber, hasil mail merge berupa satu PDF raksasa tanpa nama file rapi, data kotor baru ketahuan setelah semua sertifikat jadi, alat cloud membatasi jumlah baris/kuota atau mengenakan langganan per kredensial, dan mengunggah daftar nama/NIK ke server bukan pilihan yang nyaman.

**CertiForge** adalah aplikasi desktop Windows open-source tempat pengguna mengunggah satu template (PNG/JPG/PDF), menempatkan field teks/QR/gambar dengan drag-and-drop di kanvas bersatuan milimeter, mengimpor data dari CSV/Excel, melihat pratinjau yang dirender dari PDF asli, lalu menghasilkan ratusan PDF siap cetak (masing-masing satu file, nama rapi) plus arsip ZIP — **100% offline, tanpa akun, tanpa watermark, tanpa kuota**.

Bukti lengkap: `reports/Generator sertifikat batch open source.md` §3–§4.

---

## 2. Goals, non-goals, anti-goals

### 2.1 Goals (v1.0)

1. Pengguna non-teknis dapat membuat 100+ PDF dari template + CSV/Excel dalam **di bawah 10 menit** tanpa tutorial, dengan alur wizard 4 langkah yang jelas.
2. **Nama panjang & teks dinamis tidak pernah terpotong diam-diam**: auto-fit (wrap → shrink → batas minimum), peringatan overflow, pratinjau baris terpanjang.
3. **Pratinjau = hasil**: pratinjau dirender dari PDF yang benar-benar dihasilkan mesin final; satu mesin tata letak untuk edisi dan ekspor.
4. **Data lokal Indonesia aman diproses**: CSV `;`/`,`, encoding UTF-8/UTF-16/Windows-1252, desimal koma, tanggal `dd/MM/yyyy` vs `MM/dd/yyyy` eksplisit, NIM/NIK tidak kehilangan nol di depan.
5. **Ekspor tahan gagal**: 1 PDF per baris + ZIP + opsi gabung PDF, pola nama token + sanitasi Windows + suffix duplikat, progres/ETA, jeda, batal, laporan error per baris, "coba lagi yang gagal", penulisan atomik.
6. **Kertas Indonesia sebagai warga kelas satu**: F4/Folio 215×330 mm (default), A4, Letter, Legal, custom; satuan mm; margin aman cetak.
7. **Privasi terbukti**: tanpa telemetry, tanpa akun, tanpa panggilan jaringan selain cek pembaruan manual (opt-in untuk otomatis).
8. **Dapat dipercaya sebagai proyek OSS**: lisensi MIT OR Apache-2.0, dokumen komunitas, CI ketat, rilis bertanda tangan (bertahap), audit dependensi, fuzz, test snapshot raster.
9. **Bisa dirawat 1 pengembang**: core Rust murni yang bisa diuji tanpa GUI dan dipakai CLI headless.

### 2.2 Non-goals (v1.0)

- Bukan SaaS/akun/cloud sync; tidak ada backend milik proyek.
- Tidak ada pengiriman email/SMTP, integrasi WhatsApp Business API, atau LinkedIn.
- Tidak ada tanda tangan kriptografis PAdES, PDF/A, PDF/X, Open Badges, atau OpenType/SVG import untuk gambar pengguna.
- Tidak ada field kondisional, multi-halaman, multi-template dalam satu proyek, layout kartu N-up, atau foto dari URL.
- Tidak ada build resmi macOS/Linux di 1.0 (kode tetap portabel; Tauri mendukung).
- Tidak ada plugin/API publik atau marketplace template di 1.0.
- Tidak ada impor arsip ZIP dari pengguna di 1.0 (hanya menulis ZIP).

### 2.3 Anti-goals (kegagalan walau "secara teknis jalan")

- Batas keras jumlah baris/kolom, kuota tahunan, watermark, atau fitur inti (QR, ZIP, auto-fit) yang dikunci di balik lisensi/tier.
- Pratinjau HTML yang "mirip" tetapi PDF final meleset; auto-fit yang dihitung ulang diam-diam saat ekspor.
- Menganggap CSV selalu koma/UTF-8; mengubah NIK/NIM menjadi angka; menebak format tanggal ambigu tanpa memberi tahu.
- Menimpa file pengguna tanpa izin; nama file yang gagal ditulis Windows; error generik tanpa nomor baris dan saran.
- Mengklaim "terverifikasi/otentik" padahal kunci privat ditanam di aplikasi; mengirim data peserta ke internet.
- Mengandalkan layanan pihak ketiga untuk fungsi inti.

---

## 3. Constraints

| Jenis | Batasan |
|---|---|
| Platform | Windows 10 1803+ / 11 x64 (WebView2); Tauri 2 stable (bukan Tauri 3 alpha). Kode inti tidak bergantung Windows. |
| Bahasa & tooling | Rust (MSRV 1.96; toolchain dipin di `rust-toolchain.toml`), TypeScript + Svelte 5 + Vite; Node 24 LTS; pnpm. |
| Lisensi | Semua dependensi harus MIT/Apache-2.0/BSD/ISC/Zlib/OFL. **Dilarang** GPL/AGPL (MuPDF, Poppler). `cargo-deny` enforce allowlist. |
| Ukuran & performa | Installer NSIS target ±10–25 MB (tanpa WebView2 offline); batch 1.000 halaman target < 2 menit di laptop 4 core (angka target, divalidasi di Fase 0); tanpa freeze UI. |
| Presisi | Model internal integer mm×100; konversi pt hanya saat menulis PDF; toleransi fidelitas ≤ 0,2 mm satu baris / ≤ 0,5 mm multi-baris. |
| Keamanan | File pengguna = tidak tepercaya; frontend tanpa izin `fs`; input gambar v1 hanya PNG/JPEG; tanpa remote content di webview. |
| Legal | Nama produk harus bebas sebelum rilis publik; aset & font hanya OFL/CC0/buatan sendiri; `THIRD_PARTY_LICENSES` lengkap. |
| Tim | 1 pengembang penuh waktu (estimasi 9–12 minggu untuk 1.0); komunitas kontributor setelah rilis. |

---

## 4. Approaches yang dipertimbangkan

### 4.1 Shell desktop & frontend

| Opsi | Trade-off | Keputusan |
|---|---|---|
| **Tauri 2 + Svelte 5 (SVG/DOM + Moveable)** | WebView2 untuk editor kanvas kaya (drag/resize/rotate, IME, a11y) + backend Rust native; installer kecil; tanpa izin `fs` ke webview; risiko: WebView2 runtime & dua bahasa. | **Dipilih.** |
| Electron + React | Satu bahasa (JS), ekosistem matang; installer 80–150 MB, RAM besar, siklus rilis major tiap ~8 minggu, backend PDF di JS lebih lambat. | Ditolak. |
| egui / iced / GPUI / Slint | Rust-native, binary kecil; editor teks kaya, IME, snapping, a11y harus ditulis sendiri; GPUI pra-1.0; Slint bukan lisensi OSI. | Ditolak untuk v1.0. |
| Avalonia / WinUI 3 (.NET) | Alternatif non-Rust terbaik; WinUI Windows-only; Avalonia menambah tumpukan teknologi kedua. | Cadangan bila Rust ditinggalkan. |

**Frontend:** Svelte 5 (runes) + TypeScript + Vite. Stage kanvas = **SVG/DOM overlay transparan** di atas `<img>` pratinjau raster dari PDF asli; Moveable (`moveable` 0.53) untuk drag/resize/rotate/snap. Tidak memakai `<canvas>` opaque untuk teks (teks buram, tidak bisa diakses keyboard/pembaca layar).

### 4.2 Mesin PDF final

| Opsi | Trade-off | Keputusan |
|---|---|---|
| **krilla 0.8 + krilla-svg + cosmic-text 0.19** | Vektor asli, subset font TTF/CFF & variable font, PDF/A-1..4 & PDF/UA, gambar PNG/JPEG, sangat cepat, binary kecil; line-breaking/shaping/auto-fit harus ditulis sendiri (cosmic-text). | **Default.** |
| Typst 0.15 sebagai library | Layout engine penuh (shaping, wrap, auto-fit measure/layout) → PDF + PNG dari satu kompilasi; PDF/A siap; binary & build time naik (+20–40 MB, +1–3 menit, estimasi); API 0.x berubah; nilai dinamis harus di-escape. | **Jalur B** — *decision gate* Fase 0: dipilih jika menulis layout kernel > 3–4 minggu atau kebutuhan teks kompleks. |
| printpdf 0.14 | API `Mm` imperatif, auto-subset font, PDF/A, PDF/X-1a:2001; kualitas Unicode/shaping harus diuji. | Cadangan ke-3 / dievaluasi di Fase 0. |
| Chromium print-to-PDF / wkhtmltopdf / MuPDF / Poppler | Tidak deterministik/presisi lemah / tidak dirawat / AGPL / GPL. | Ditolak. |

**Keputusan Fase 0:** spike 1 minggu membandingkan krilla, Typst, printpdf pada 1 template nyata (nama panjang, QR berlogo, latar 300 DPI) × 1.000 baris; ukur ms/dokumen, ukuran PDF, RSS, ukuran binary, kualitas font; catat di `docs/adr/0001-pdf-engine.md`. Abstraksi `PdfBackend` + `TextLayout` di core memungkinkan penggantian.

### 4.3 Preview & latar PDF

| Opsi | Trade-off | Keputusan |
|---|---|---|
| **Render PDF asli → PNG** via `pdfium-render` 0.9.8 + PDFium (binary `chromium/8244`, BSD-3) | WYSIWYG sejati; PDFium = C++ dengan CVE berulang → perlakukan berisiko tinggi, pin & update rutin, batasi ukuran/halaman, rencanakan isolasi worker di v1.1. Fallback pure-Rust: `hayro` 0.10 (belum dukung isolated/knockout transparency groups). | **Dipilih** untuk preview & rasterisasi latar PDF. |
| Renderer/PDF terpisah di frontend (pdf.js / HTML) | Dua sumber kebenaran; risiko "preview ≠ hasil". | Ditolak untuk preview final (boleh hanya untuk menguji). |

**Latar PDF:** MVP merasterisasi halaman PDF pilihan pada **300 DPI** (A4 = 2480×3508 px) via PDFium → encode sekali → dipakai untuk seluruh batch; field CertiForge tetap vektor di atasnya. **v1.1:** opsi overlay vektor (gabung content stream overlay krilla ke halaman PDF asli via `lopdf`) agar latar tetap tajam. UI jujur: "PDF dirasterisasi 300 DPI; untuk ketajaman maksimal unggah PNG 300 DPI atau tunggu mode vektor."

### 4.4 Nama produk

Riset 30 Des 2026 menemukan nama "CertiForge" sudah terpakai padat: 20 repo GitHub (termasuk PWA sertifikat `abusuraihsakhri/CertiForge` dan CLI Rust `Not-Buddy/certiforge`), username GitHub `certiforge`, domain `.com/.app/.dev/.nl`, dan produk Windows aktif **ApexPaths CERTIFORGE** dengan positioning nyaris identik. Rekomendasi riset saat itu: pindah ke **CertiKarta** (npm/crates/PyPI 404, GitHub user & repo search 0, `.com/.id/.io/.app/.dev` 404); alternatif lain: Sertiforge, CertiLokal, KarsaCert.

**Keputusan pengguna (30 Des 2026): nama final tetap **CertiForge**.** Konflik nama diketahui dan diterima; seluruh identifier di dokumen ini, rencana, dan kode memakai `certiforge` (crate `certiforge-core`/`-cli`/`-app`, application id `id.certiforge.app`, env var `CERTIFORGE_*`). Konsekuensi yang harus ditangani sebelum rilis publik 1.0 (tercatat di checklist go-live Task 29): (a) nama repo GitHub memakai `certiforge` di bawah akun/organisasi pengguna sendiri (bukan klaim nama `certiforge` global); (b) clearance merek DJKI kelas 9/42 dan USPTO/EUIPO bila mendunia; (c) domain dengan TLD yang masih tersedia (`.id`, `.my.id`, `.io`, dll. - `.com/.app/.dev/.nl` sudah terdaftar); (d) pembedaan jelas di README/positioning dari produk ApexPaths CERTIFORGE dan repo bernama mirip, tanpa klaim afiliasi.

---

## 5. Keputusan produk

### 5.1 Pengguna & alur utama

Wizard linear 4 langkah, stepper selalu terlihat, boleh melompat ke langkah yang sudah tercapai:

```
Beranda ─► (1) Tata Letak ─► (2) Data Peserta ─► (3) Pratinjau ─► (4) Ekspor ─► Dialog Proses ─► Layar Hasil
```

- **Beranda:** "Buat Template Baru" (unggah PNG/JPG/PDF), "Mulai dari Template Siap Pakai" (6 preset), "Proyek Terakhir" + daftar template; pernyataan privasi permanen ("Semua data diproses di komputer Anda").
- **Langkah 1 — Tata Letak:** dialog template baru (nama, kertas default F4 215×330, orientasi, "sesuaikan dengan berkas"), kanvas, panel bidang kiri, panel properti kanan, panel lapisan. Latar terkunci default.
- **Langkah 2 — Data Peserta:** impor CSV/TSV/XLS/XLSX/ODS; deteksi encoding & delimiter + override; pemilih sheet; header row; inferensi & override tipe kolom; pemetaan otomatis kolom→bidang (nama + sinonim) yang bisa ditimpa; tabel virtual dengan status **Siap / Perhatian / Perbaiki / Dilewati**; edit inline; ringkasan "117 dari 120 baris akan dibuatkan PDF"; tombol Data Contoh + unduh `templat-data-certiforge.csv`.
- **Langkah 3 — Pratinjau:** PNG dari PDF asli untuk peserta terpilih (dropdown + cari), tombol "**Nama terpanjang**" dan "**Baris bermasalah**", banner "memakai data contoh" bila belum ada data nyata.
- **Langkah 4 — Ekspor:** folder tujuan (dialog), pola nama token + pratinjau 3 nama, opsi ZIP & gabung PDF, deteksi bentrok file (Ganti Nama default / Timpa / Lewati / Batal), mulai → dialog progres (ETA setelah 5 berkas, Jeda/Lanjutkan, Batalkan dengan konfirmasi, hasil parsial disimpan) → layar hasil (berhasil/gagal + alasan, "Buka Folder", "Coba Lagi yang Gagal", "Simpan Laporan").

### 5.2 Ruang lingkup rilis

**v1.0 (MVP, P0)** — semua yang ada di §2.1, dengan rincian:
- Bidang: **Teks** (statis), **Teks Data** (token `{{kolom}}`, teks campuran), **Nomor Otomatis**, **Kode QR** (konten tetap/templat token; ECC L/M/Q/H; quiet zone 4 modul; vektor; logo opsional opsional=tanpa logo di 1.0), **Gambar** (aset atau kolom jalur file), **Tanda Tangan** (PNG).
- Properti teks: font (bundled/system opt-in), ukuran, weight, italic, warna, align, valign, line-height, letter-spacing (opsional), fit mode `shrink` (1 baris) | `wrapShrink` (maks N baris) | `none`, min font size.
- Kertas: A3, A4, A5, A6, Letter, Legal, F4/Folio 215×330 (catatan varian 210–216×330), Kustom; orientasi; margin default 10 mm; bleed = P1 (tidak di 1.0).
- Format: tanggal Indonesia (`30 Desember 2026`, `30/12/2026`, `2026-12-30`), angka (`1.234,56`, `Rp1.234,56`), teks (upper/lower/title, trim).
- Template preset: 6 buah (Sertifikat Pelatihan A4 lanskap, Piagam Penghargaan F4 lanskap, Surat Tugas A4 potret, Sertifikat Kursus A4 potret, Kartu Peserta A6, Piagam Komunitas F4 potret) — aset buatan sendiri, font OFL.
- Proyek `.ckproj` (autosave debounce 800 ms, pemulihan crash, `schemaVersion`).
- Bahasa: Indonesia (default) + Inggris; semua string lewat katalog i18n.

**v1.1** — overlay vektor PDF, field kondisional, multi-halaman, bleed & crop marks + panel "Kualitas cetak", ekspor PNG, tema gelap, impor ZIP template pack (aman), isolasi worker PDFium.
**v1.2** — QR bertanda tangan Ed25519 (kunci penerbit), halaman verifikasi statis, PAdES B-B/B-T, PDF/A-2b/4 (validasi veraPDF), opsi SMTP opt-in.
**v2.0** — N-up kartu ID + foto folder, multi-template per proyek, galeri template komunitas (JSON Schema), CLI headless + API lokal, bahasa lain.

### 5.3 Positioning & lisensi produk

- Inti OSS lengkap (`MIT OR Apache-2.0`), **tanpa fitur inti yang dikunci**. Monetisasi (jika ada) lewat donasi/sponsor, dukungan, pelatihan, atau template pack — **bukan** versi Pro tertutup, agar tetap memenuhi syarat SignPath Foundation (tanpa commercial dual-licensing).
- Kontribusi via **DCO** (`Signed-off-by`).

---

## 6. Arsitektur

### 6.1 Komponen

```
┌──────────────────────────── Tauri 2 App (Windows) ────────────────────────────┐
│  WebView2 — Svelte 5 + TS (Vite)          │  Rust: certiforge-app (src-tauri)   │
│  ├─ Editor: <img> pratinjau PDF asli      │  ├─ commands (IPC tipis)            │
│  │         + overlay SVG/DOM + Moveable   │  ├─ AppState: dataset & job handle  │
│  ├─ Panel properti, lapisan, data, ekspor │  ├─ plugins: dialog, opener,        │
│  ├─ i18n ID/EN, toasts, status aria-live  │  │   updater, log, single-instance, │
│  └─ IPC wrapper (invoke, Channel/event)   │  │   store                           │
│                                           │  └─ capability minimal (TANPA fs)   │
└───────────────▲───────────────────────────┴──────────┬─────────────────────────┘
                │ invoke (JSON kecil / handle / path)  │
┌───────────────┴──────────────────────────────────────▼─────────────────────────┐
│ certiforge-core — library Rust murni (tanpa Tauri, dipakai juga CLI)           │
│  model/    Template, Project, PageSpec, Field, Mm100, validasi, JSON Schema     │
│  ingest/   CSV/TSV sniffer (encoding, delimiter), calamine (XLSX/XLS/ODS)       │
│  format/   token {{col|filter}}, tanggal & angka id-ID, tokenizer              │
│  naming/   pola nama file, sanitasi Windows, dedupe case-insensitive           │
│  layout/   binding → cosmic-text shaping/wrap/auto-fit → LayoutPlan             │
│  qr/       qrcode → matriks → rect vektor (logo opsional)                       │
│  pdf/      trait PdfBackend → KrillaBackend (default) [TypstBackend, alt]       │
│  raster/   trait PdfRasterizer → PdfiumRasterizer (+ HayroRasterizer opsional)  │
│  project/  baca/tulis .ckproj (ZIP: project.json + assets/ + fonts/)            │
│  batch/    preflight, rayon pool, pause/cancel, progress callback, laporan CSV  │
│  zip/      streaming ZIP writer + manifest                                      │
└─────────────────────────────────────────────────────────────────────────────────┘
        ▲
        │ certiforge-cli (headless): generate | validate | preview | bench
```

### 6.2 Struktur repositori

```
certiforge/                          ← root kerja saat ini (repo GitHub: "certiforge" di akun pengguna)
├─ BRIEF.md  README.md  LICENSE-MIT  LICENSE-APACHE  NOTICE  THIRD_PARTY_LICENSES.md
├─ SECURITY.md  PRIVACY.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md  CHANGELOG.md  ASSET_LICENSES.md
├─ Cargo.toml                        workspace: crates/*, resolver = "3"
├─ rust-toolchain.toml               pin toolchain (mis. 1.101.0)
├─ package.json  pnpm-lock.yaml  vite.config.ts  svelte.config.js  tsconfig.json
├─ crates/
│  ├─ certiforge-core/               lib.rs + modules §6.1; dev-deps: lopdf (baca MediaBox), rxing, rust_xlsxwriter
│  ├─ certiforge-cli/                main.rs (clap): generate, validate, preview, bench
│  └─ certiforge-app/                src-tauri: main.rs, lib.rs, commands.rs, state.rs, capabilities/
├─ src/                              frontend Svelte 5 + TS
│  ├─ lib/editor/                    stage, selection, handles, snapping, guides, rulers, shortcuts
│  ├─ lib/panels/                    properties, layers, data mapping, export
│  ├─ lib/stores/                    project store, undo/redo, toasts
│  ├─ lib/ipc/                       typed invoke wrappers + event listeners
│  ├─ lib/i18n/                      id.ts, en.ts, t()
│  └─ routes/                        Home, Editor, Data, Preview, Export, Result
├─ resources/
│  ├─ fonts/                         PlusJakartaSans (w400/600/700 .ttf), Inter (opsional), OFL.txt
│  ├─ pdfium/                        pdfium.dll + LICENSE + licenses/ (dari arsip pdfium-binaries)
│  └─ icons/
├─ templates/                        6 preset .ckproj (assets/ + project.json)
├─ tests/fixtures/                   template, CSV (koma/;/CP1252/desimal koma), XLSX (dibuat saat test), PDF latar
├─ benchmarks/                       criterion: layout, PDF 1.000 baris, ZIP
├─ docs/adr/                         ADR (0001-pdf-engine, 0002-project-format, ...)
├─ docs/superpowers/{specs,plans}/
└─ .github/workflows/                ci.yml, release.yml, fuzz.yml (nightly), codeql.yml
```

### 6.3 Unit & model data

- **Satuan internal:** `Mm100 = i32` (1/100 mm); `Pt100 = i32` (1/100 pt) untuk ukuran font; rotasi `i32` 1/100 derajat; warna `#RRGGBB`. Konversi: `pt = mm × 72 / 25.4`; `1 mm = 100` unit; A4 = 21000×29700; F4 = 21500×33000. Posisi `x,y` = sudut kiri-atas kotak bidang sebelum rotasi (origin halaman kiri-atas; konversi ke origin krilla kiri-atas juga).
- **Template JSON (`schemaVersion: 1`):**

```json
{
  "schemaVersion": 1,
  "id": "01J...",
  "name": "Sertifikat Pelatihan",
  "page": { "widthMm100": 33000, "heightMm100": 21500, "marginMm100": 1000 },
  "background": { "asset": "assets/background.jpg", "rasterDpi": 300 },
  "fonts": [ { "family": "Plus Jakarta Sans", "asset": "fonts/PlusJakartaSans-Bold.ttf", "weight": 700 } ],
  "fields": [
    { "id": "f_nama", "name": "Nama Penerima", "type": "data", "x": 9000, "y": 9500, "w": 15000, "h": 2200,
      "rotation": 0, "locked": false, "visible": true,
      "text": "{{nama|trim}}",
      "style": { "fontFamily": "Plus Jakarta Sans", "weight": 700, "italic": false, "fontSizePt100": 3600,
                 "color": "#1A1A1A", "align": "center", "valign": "middle", "lineHeightPct": 120, "letterSpacingPt100": 0 },
      "fit": { "mode": "wrapShrink", "minFontSizePt100": 1800, "maxLines": 2 } },
    { "id": "f_nomor", "name": "Nomor Sertifikat", "type": "autoNumber", "x": 14000, "y": 17800, "w": 5000, "h": 700,
      "rotation": 0, "locked": false, "visible": true,
      "number": { "key": "nomor", "prefix": "No. ", "suffix": "/2026", "start": 1, "padding": 4 },
      "style": { "fontFamily": "Plus Jakarta Sans", "weight": 400, "italic": false, "fontSizePt100": 1100,
                 "color": "#333333", "align": "center", "valign": "middle", "lineHeightPct": 100, "letterSpacingPt100": 0 },
      "fit": { "mode": "shrink", "minFontSizePt100": 600, "maxLines": 1 } },
    { "id": "f_qr", "name": "QR Verifikasi", "type": "qr", "x": 28000, "y": 17000, "w": 2800, "h": 2800,
      "rotation": 0, "locked": false, "visible": true,
      "content": "https://contoh.ac.id/verify/{{nomor|urlencode}}", "ecc": "M", "quietZoneModules": 4,
      "foreground": "#000000", "background": "#FFFFFF" },
    { "id": "f_foto", "name": "Foto", "type": "image", "x": 2000, "y": 2000, "w": 3000, "h": 4000,
      "rotation": 0, "locked": false, "visible": true,
      "source": { "kind": "column", "column": "foto" }, "fit": "cover" },
    { "id": "f_ttd", "name": "Tanda Tangan", "type": "signature", "x": 25500, "y": 13500, "w": 4500, "h": 1800,
      "rotation": 0, "locked": false, "visible": true,
      "source": { "kind": "asset", "asset": "assets/ttd.png" }, "fit": "contain" }
  ]
}
```

- **Aturan validasi template:** `schemaVersion` dikenal; `id` field unik & cocok `^f_[a-z0-9_]+$`; `name` unik; `w,h > 0`; `fontSizePt100 > 0`; `minFontSizePt100 ≤ fontSizePt100`; `fit.maxLines ≥ 1`; QR `ecc ∈ {L,M,Q,H}`, `quietZoneModules ≥ 0`; semua `asset` adalah path relatif di dalam paket (`assets/…`, `fonts/…`, tanpa `..`/absolut/backslash); font family terdaftar; referensi token tidak harus valid saat desain (kolom belum tentu ada) tetapi divalidasi di langkah Data. Posisi di luar halaman = warning, bukan error. Field di luar `assets/` atau path traversal = **error**.
- **Token:** `{{ nama_kolom }}` atau `{{nama_kolom|filter1|filter2:arg}}`; spasi di sekitar `|` diabaikan; nama kolom peka huruf? **Tidak** — pencocokan case-insensitive + trim, tetapi nama kanonik dari header. Filter: `upper`, `lower`, `title`, `trim`, `slug` (lowercase ASCII, non-alfanumerik → `-`, rapatkan), `max:N` (potong ke N karakter), `urlencode`, `pad:N` (nol di depan), `default:Teks` (bila kosong). Literal `{{` ditulis `{{{{`. Token tak dikenal = error validasi (bukan crash).
- **Resolusi token & mapping (pin):** `AutoNumber` punya `key` (pola `^[a-z][a-z0-9_]*$`, unik, default `nomor`). Token `{{key}}` boleh merujuk kolom data **atau** `AutoNumber.key`; bila keduanya ada, `AutoNumber` menang. `Mapping` adalah lapisan ganti-nama `placeholder → kolom data` (kunci = nama placeholder di template, mis. `{"nama": "nama_lengkap"}`); berlaku global untuk field teks, QR, dan pola nama berkas. Tanpa entri mapping, token dicocokkan langsung ke nama kolom. Kunci mapping yang sama dengan `AutoNumber.key` = error validasi. Mapping tidak mengubah teks template (`{{nama}}` tetap `{{nama}}`).
- **Penomoran otomatis (pin):** nomor = `start + export_sequence`, dengan `export_sequence` = urutan 0-based baris yang dapat diekspor (status Siap/Perhatian, bukan Dilewati/Error) dalam urutan dataset. Nilai ini deterministik dari dataset + mapping, tidak bergantung pada run batch; "Coba Lagi yang Gagal" / "Lanjutkan yang Belum" memakai `export_sequence` dan nama berkas yang sama dari laporan validasi sehingga nomor tidak bergeser/duplikat.

### 6.4 Format proyek `.ckproj`

Container ZIP (tanpa enkripsi) berisi:
```
project.json      { "schemaVersion": 1, "template": {…}, "data": { "sourcePath": "C:\\…\\peserta.xlsx", "importOptions": {…}, "mapping": { "nama": "nama_lengkap" }, "embedData": false, "sampleRows": [ …maks 5 baris… ] }, "export": { "namingPattern": "{nama}_{nomor}.pdf", "createZip": true, "combinePdf": false }, "ui": { "currentStep": 1, "furthestStep": 2 } }
assets/…          latar, logo, tanda tangan (PNG/JPEG)
fonts/…           font yang diunggah pengguna (jika ada)
```
- **Data peserta tidak disimpan default** (`embedData: false`; di v1.0 selalu `false`, field dicadangkan); proyek menyimpan path sumber + opsi impor + mapping + maks 5 baris contoh untuk pratinjau. Saat membuka proyek: jika `sourcePath` ada → tawarkan "Muat ulang data"; jika tidak → minta pengguna memilih ulang file; mapping dipertahankan. **Edit sel inline (pin):** hanya hidup di dataset sesi (state Rust), tidak menimpa file sumber dan tidak masuk `.ckproj`; pengguna dapat menyimpan hasil edit ke CSV baru via "Simpan Data Bersih" (`save_dataset_csv`, UTF-8 BOM). Menutup aplikasi dengan edit yang belum disimpan memberi peringatan.
- **Autosave:** `%APPDATA%/id.certiforge.app/autosave/<projectId>.ckproj` ditulis atomik (temp + rename) tiap 800 ms setelah perubahan; dipulihkan saat start bila lebih baru dari file tersimpan.
- **Migrasi:** `schemaVersion` lebih baru dari yang didukung → tolak dengan pesan jelas; lebih lama → fungsi `migrate_project` (v1 belum perlu migrasi nyata, tetapi kerangka + test-nya ada).
- **Path aman saat ekstrak:** hanya entri `project.json`, `assets/*`, `fonts/*`; tolak `..`, path absolut, symlink, batas jumlah entri & ukuran total (lihat §9).

### 6.5 Kontrak IPC (ringkas)

| Command | Input | Output | Catatan |
|---|---|---|---|
| `import_data` | `{ path, options? }` | `DatasetSummary { datasetId, sheetNames[], columns[{name,inferredType,sample[]}], previewRows[≤200], totalRows, warnings[] }` | Path dari dialog; Rust cek ekstensi & ukuran; hasil penuh disimpan di `AppState` (tidak dikirim via IPC) |
| `reparse_data` | `{ datasetId, options }` | `DatasetSummary` | Ganti delimiter/encoding/header/sheet/tipe kolom |
| `get_rows` | `{ datasetId, offset, limit, filter? }` | `{ rows: [{index, values[], status}], total }` | Untuk tabel virtual |
| `edit_cell` / `skip_row` | `{ datasetId, rowIndex, column?, value? / skipped }` | `{ summary }` | Edit inline; status dihitung ulang |
| `validate_dataset` | `{ datasetId, template, mapping }` | `{ counts {ready,warning,error,skipped}, issues[] }` | Aturan §6.7 |
| `get_preview` | `{ template, row }` | `{ pngBase64, width, height, warnings[] }` | Debounce 150 ms di frontend; render 1 halaman PDF asli → PNG lebar ≤1400 px |
| `generate_batch` | `{ template, datasetId, mapping, outputDir, namingPattern, createZip, combinePdf, conflictPolicy }` | `{ jobId }` + event `batch:progress`, `batch:done` | `outputDir` dari dialog folder; job di `spawn_blocking` + rayon |
| `set_job_paused` / `cancel_job` | `{ jobId, paused? }` | `{ ok }` | `AtomicBool` diperiksa per baris |
| `save_project` | `{ path, projectJson, assetPaths[] }` | `{ ok }` | Rust memvalidasi & menulis `.ckproj` atomik |
| `load_project` | `{ path }` | `{ projectJson, assets }` | Validasi skema + keamanan ZIP |
| `get_app_info` | `{}` | `{ name, version, licenses[] }` | Dialog About |
| `add_background_asset` | `{ sourcePath, page? }` | `{ asset, widthPx, heightPx, pageSize? }` | PNG/JPEG langsung (re-encode); PDF dirasterisasi 300 DPI; disimpan di registry state sebagai `assets/background.*` |
| `add_image_asset` | `{ sourcePath }` | `{ asset, widthPx, heightPx }` | Logo/tanda tangan; PNG/JPEG (magic bytes), nama `assets/img-<hash>.<ext>` |
| `add_font_asset` | `{ sourcePath, family, weight, italic }` | `{ family, weight, italic }` | Font unggahan pengguna (TTF/OTF), di-embed ke PDF |
| `save_dataset_csv` | `{ datasetId, path }` | `{ ok }` | "Simpan Data Bersih" (UTF-8 BOM) dari dataset sesi |
| `generate_batch` | `{ template, datasetId, namingPattern, outputDir, createZip, combinePdf, conflictPolicy, rowIndices? }` | `{ jobId }` + event `batch:progress`, `batch:done`, `batch:error` | Memakai snapshot validasi tersimpan (mapping + `export_sequence` + `planned_name`) dari `validate_dataset`; `rowIndices` (opsional) memilih subset baris untuk "Coba Lagi yang Gagal"/"Lanjutkan yang Belum"; event progress juga membawa fase `paused` |
| `import_sample_data` | `{ template }` | `DatasetSummary` | 5 baris data contoh in-memory (tanpa file) untuk "Data Contoh" |
| `save_template_csv` | `{ path, columns[] }` | `{ ok }` | Unduh templat data (UTF-8 BOM) |
| `check_conflicts` | `{ outputDir, fileNames[] }` | `string[]` | Nama yang sudah ada di folder tujuan (case-insensitive) untuk dialog konflik |
| `get_preview` | `{ template, row? }` | `{ pngBase64, width, height, issues[] }` | `row = { values, mapping, exportSequence }`; tanpa `row` → data contoh |

Aturan: frontend tidak punya izin `fs`; semua output path di-canonicalize dan harus berada di dalam folder yang dipilih pengguna; tidak mengirim bytes PDF/ribuan baris lewat IPC; error dikembalikan sebagai `{ code, message, hint? }` yang sudah manusiawi (ID/EN).

### 6.6 Layout, auto-fit, QR, gambar

- **Resolusi teks:** `resolve(template_text, row, ctx)` → string; `format` diterapkan per kolom sesuai format kolom (tanggal/angka) sebelum/sesudah filter.
- **Auto-fit (Rust, `layout/`):** shaping `cosmic-text` pada font terpilih; `pt = Mm100 → pt`; ukuran font dicari dengan binary search kelipatan 0,25 pt dalam `[minFontSizePt100, fontSizePt100]`; terima ukuran terbesar yang memenuhi `lebar_baris_maks ≤ w` dan `tinggi_total ≤ h` serta `jumlah_baris ≤ maxLines` (mode `shrink`: 1 baris tanpa wrap; `wrapShrink`: wrap pada `w` sampai `maxLines`; `none`: tidak menyesuaikan). Jika ukuran minimum tetap tidak muat → pakai ukuran minimum, potong dengan elipsis (atau wrap) dan hasilkan issue `text_overflow` (severity warning, baris tetap dibuat, ditandai "Perhatian"). Posisi vertikal: `valign` top/middle/bottom memakai metrik ascender/descender font; baseline dihitung di layout plan.
- **QR:** `qrcode::QrCode::with_error_correction_level(bytes, ecc)`; matriks → rect vektor (gabungkan modul hitam berurutan per baris); quiet zone `quietZoneModules` (default 4) modul; gambar di kotak `w×h` (persegi; jika tidak persegi → gunakan sisi minimum, tengah); validasi panjang muatan (error per baris bila melebihi kapasitas QR). Logo QR: tidak di 1.0.
- **Gambar:** sumber `asset` (PNG/JPEG di paket) atau `column` (path relatif terhadap folder data; ekstensi `.png/.jpg/.jpeg`; `..` ditolak; path absolut ditolak). `fit`: contain/cover; file hilang → kotak kosong + issue `image_missing` (warning) dan field tetap dirender tanpa gambar. Batas ukuran file & dimensi (lihat §9). Dekode via `image` (PNG/JPEG/WebP untuk aset internal? **v1: PNG/JPEG saja**), re-encode bila perlu.
- **Latar:** PNG/JPEG (dipakai langsung bila JPEG; PNG dipertahankan) atau PDF (raster 300 DPI → JPEG kualitas 92 bila foto/kompleks, PNG bila grafis datar; dipilih otomatis berdasarkan rasio entropi sederhana? **Keputusan:** simpan sebagai JPEG kualitas 92 kecuali PDF hanya 1 warna? Sederhanakan: raster PDF disimpan sebagai PNG lossless; jika > 8 MB simpan JPEG q92). Semua ukuran/posisi dibaca dari PDF (poin → mm) lewat PDFium; halaman PDF dipilih di dialog.

### 6.7 Validasi data & ekspor

- **Tipe kolom:** `Text` (default untuk kolom berkode: NIK/NIM/HP/kode), `Number`, `Date`, `Bool`. CSV: inferensi dari 200 baris sampel + override; XLSX: tipe sel dari calamine (`dates` feature → `chrono`), serial 1900/1904 ditangani calamine.
- **Tanggal CSV ambigu** (`01/02/2026`): jika semua nilai cocok dengan satu tafsir saja, pakai itu + info; jika ambigu, wajib pilih format (`dd/MM/yyyy` default Indonesia untuk locale `id`, `MM/dd/yyyy` untuk `en`) sebelum lanjut; format masukan per kolom disimpan di importOptions. Tanggal tidak valid = error baris.
- **Severity:** `Error` = baris tidak diekspor (dilewati otomatis, tercatat di laporan; pengguna bisa perbaiki/lewati); `Warning` = baris tetap dibuat, ditandai "Perhatian" (mis. `text_overflow`, `image_missing`, duplikat bila pengguna memilih bukan error, tanggal ambigu yang sudah dipilih).
- **Aturan field:** `data` kosong → `Error` bila tidak ada filter `default:`; token merujuk kolom tak dikenal → error validasi template (bukan per baris); QR melebihi kapasitas → Error; gambar hilang → Warning; overflow → Warning; nomor otomatis selalu terisi (berdasarkan urutan baris yang diekspor, mulai dari baris pertama yang valid).
- **Ekspor (pin):** setiap baris terpilih selalu menghasilkan 1 PDF per baris di folder output. `createZip` (default true) menulis ZIP berisi PDF per baris dari run ini + `laporan-ekspor.csv` + `gabungan.pdf` (bila dibuat); nama default `{nama-proyek}-{yyyyMMdd-HHmm}.zip` (disanitasi). `combinePdf` (default false) menghasilkan satu berkas tambahan `gabungan.pdf` di folder output berisi halaman semua baris terpilih yang lolos perencanaan, urut `export_sequence`; baris yang gagal direncanakan dilewati dan dicatat di laporan; bila `combinePdf` aktif, `gabungan.pdf` dibangun ulang penuh setiap run (termasuk saat retry subset) sehingga isinya deterministik. Penamaan pola token (§6.8); laporan `laporan-ekspor.csv` (UTF-8 BOM; kolom: `baris,nama_berkas,status,pesan`; status `berhasil|gagal|dilewati`; sel dinetralkan dari formula injection) ditulis di folder output dan disalin ke ZIP. `conflictPolicy` ∈ `rename` (default) | `overwrite` | `skip` berlaku untuk nama yang sudah ada di folder output; bentrokan antar-baris dalam satu batch selalu diberi sufiks `_2`, `_3`, …; `overwrite` hanya jika pengguna memilih eksplisit. Subset baris (`rowIndices`) memakai `export_sequence` dan nama berkas dari laporan validasi yang sama; baris yang sudah tertulis tidak ditulis ulang kecuali diminta eksplisit.
- **Penulisan atomik:** PDF ditulis ke `<nama>.part` di folder output lalu `rename`; jika gagal di tengah, `.part` dihapus; hasil parsial tetap dilaporkan. ZIP ditulis ke `<arsip>.zip.part` lalu rename setelah selesai; jika dibatalkan, ZIP parsial dihapus, PDF yang sudah jadi tetap ada.
- **Preflight & batas:** maks 50.000 baris, 200 kolom, 100 MB ukuran file data (dapat dikonfigurasi di `limits.rs`); estimasi ukuran output dari 3 PDF pertama × jumlah baris; jika ruang disk < estimasi × 1,2 → tolak dengan pesan jelas; 3 kegagalan sistematis berturut-turut (I/O yang sama) → hentikan antrean + dialog.

### 6.8 Penamaan file

- Pola default: `{nama}_{nomor}.pdf` (token memakai sintaks yang sama dengan field teks, tanpa kurung kurawal ganda? **Keputusan:** pola nama memakai **satu** kurung kurawal: `{nama}_{nomor}.pdf`, agar konsisten dengan UI riset; token data di dalam field teks memakai `{{kolom}}`). Filter didukung.
- Sanitasi per komponen nama: hapus `< > : " / \ | ? *` dan kontrol 0x00–0x1F; buang titik & spasi di ujung; prefix `_` untuk nama perangkat cadangan (`CON, PRN, AUX, NUL, COM1–9, LPT1–9`, case-insensitive, sebelum ekstensi); normalisasi NFC; batas 120 karakter per nama (ekstensi `.pdf` tidak dihitung); bila kosong → `tanpa-nama`; baris tanpa nama → `sertifikat-{baris:04}` (baris = indeks 1-based di sumber). Tidak boleh mengandung separator path.
- Bentrok: dibandingkan case-insensitive di antara seluruh nama batch dan file yang ada di folder tujuan; suffix `_2`, `_3`, … sebelum ekstensi.
- Pratinjau 3 nama pertama + jumlah bentrok di langkah Ekspor.

---

## 7. UI/UX (ringkasan spesifikasi yang mengikat)

Detail lengkap (wireframe, copy, 36 komponen, glosarium ID↔EN, 50 anti-pola, checklist WCAG) ada di `research_notes/…/ui-ux-editor-dan-batch.md`; berikut yang mengikat implementasi:

- **Kanvas editor:** area kerja menampilkan `<img>` pratinjau (PNG dari PDF asli) + overlay SVG transparan berisi kotak bidang, handle (≥24 px hit area), penggaris mm, guide. Saat drag/resize/rotate, overlay bergerak 60 fps; setelah pointer-up + debounce 150 ms, `get_preview` merender ulang PNG dan overlay disinkronkan. Edit teks = overlay `textarea` di posisi bidang.
- **Interaksi:** drag threshold 3 px; snap ke tepi/pusat bidang lain, margin, guide, tengah halaman (ambang 6 px; `Alt` mematikan); nudge panah 1 mm, `Shift` 10 mm, `Alt` 0,1 mm; `Alt`+panah ubah ukuran; zoom `Ctrl`+roda / `Shift+1` pas layar / `Shift+0` 100% / rentang 10–800%; pan `Space`+drag; setiap aksi satu langkah undo (≥200); multi-select (`Shift`+klik, marquee), align 6 arah, distribute, z-order via panel lapisan, duplikat `Ctrl+D` (offset 5 mm), `F2` rename.
- **Properti bidang:** panel kanan mengikuti tipe bidang; input X/Y/W/H/rotasi numerik (satuan mm/derajat) = alternatif non-drag wajib (SC 2.5.7); daftar font = bundled + font yang diunggah; font sistem di belakang opsi "Gunakan font sistem…" dengan peringatan.
- **Bahasa & copy:** Indonesia default; glosarium tetap: *Tata Letak, Bidang, Kolom Data, Data Peserta, Pratinjau, Ekspor, Folder Tujuan, Penamaan Berkas, Jeda, Batalkan, Urungkan, Coba Lagi*. Pesan error = apa yang terjadi + mengapa + apa yang bisa dilakukan. Tidak ada istilah "DPI/bleed/z-order/encoding" di layar utama tanpa terjemahan.
- **Status & aksesibilitas (WCAG 2.2 AA):** fokus terlihat; semua kontrol bisa keyboard; status penting diumumkan via `role="status"`/`aria-live` (jangan spam per persen); tidak bergantung warna (ikon + teks); kontras ≥ 4,5:1; target ≥ 24×24 px; `prefers-reduced-motion` dihormati; reflow hingga zoom 200% / jendela 1024×640.
- **Bahasa visual:** bersih, netral, ramah pengguna non-teknis; font UI Plus Jakarta Sans; tema terang default (tema gelap = v1.1); warna aksen tunggal yang tenang; tidak ada maskot/ilustrasi berlebihan di area kerja.

---

## 8. Keamanan & privasi

### 8.1 Model ancaman ringkas (detail: catatan riset keamanan)

| Area | Ancaman | Kontrol yang mengikat v1.0 |
|---|---|---|
| Input gambar | Decompression bomb, parser CVE, metadata bocor | Allowlist **PNG/JPEG** untuk gambar pengguna (magic bytes, bukan ekstensi); batas file 20 MB, ≤ 40 megapiksel, `image::Limits` + batas dimensi sendiri; decode → re-encode (buang metadata); tanpa SVG/WebP/AVIF/ICO/HDR/animasi di v1.0 |
| Input PDF (template) | CVE PDFium, PDF raksasa/terenkripsi | Maks 50 MB, 1 halaman dipilih, halaman ≤ 600×600 mm, tolak PDF terenkripsi/berpassword dengan pesan jelas; `pdfium-render` di-pin; update PDFium bulanan; batas waktu rasterisasi; isolasi worker process = v1.1 (dicatat sebagai risiko diterima di v1.0) |
| CSV/XLSX | Panic/OOM, ukuran raksasa, encoding jahat | `calamine ≥ 0.41`; CSV streaming + batas 50.000 baris × 200 kolom × 1 MB/baris; tolak `.xlsm` (makro) di v1.0; tidak mengevaluasi formula (baca nilai cache) |
| Nama file/ ZIP | Path traversal, reserved name, zip-slip/slip | Sanitasi §6.8; tolak `..`/separator; `create_new`/rename atomik; **tidak pernah** `ZipArchive::extract()`; saat membaca `.ckproj`: whitelist entri (`project.json`, `assets/*`, `fonts/*`), batas 500 entri, 200 MB total, 50 MB per entri, tolak path absolut/`..`/symlink |
| Laporan CSV | Formula injection | Sel yang diawali `= + - @` atau tab/CR dinetralkan (prefix `'`); XLSX tidak dibuat di v1.0 |
| Batch | Disk penuh, RAM habis, UI beku | Anggaran + preflight disk (§6.7); worker pool `num_cpus-1` (min 2, maks 8); job di `spawn_blocking`; progress via channel; pause/cancel; timeout per baris; bersihkan file sementara |
| Updater | Update palsu/downgrade | minisign wajib; pubkey di `tauri.conf.json`; private key hanya di secret environment `release`; tolak downgrade (default plugin); update check **manual default** |
| WebView | XSS via konten, akses file | CSP ketat tanpa remote; `withGlobalTauri: false`; devtools off di rilis; satu capability window `main` tanpa `fs`; semua argumen command divalidasi; konten tabel dirender sebagai teks (Svelte escaping), tidak ada `{@html}` untuk data pengguna |
| Rantai pasok | Dependency jahat, Action disusupi | `Cargo.lock` + lockfile pnpm; `cargo-deny` allowlist lisensi + ban GPL/AGPL; `cargo-audit`; Actions di-pin ke full commit SHA; `permissions` minimal; Dependabot; CodeQL; SBOM + attestations saat rilis |

### 8.2 Privasi & QR

- **Nol telemetry**; tidak ada akun; tidak ada panggilan jaringan saat impor, pratinjau, atau ekspor. Satu-satunya koneksi: cek pembaruan (default **manual**, otomatis hanya opt-in) — dijelaskan di `PRIVACY.md`.
- Log (`tauri-plugin-log`) tanpa PII: jangan mencatat nama/isi sel/nilai kolom; hanya kode error, jumlah baris, durasi.
- **QR di v1.0 hanya membawa konten yang ditentukan pengguna** (teks/URL/ID). UI tidak boleh menyebut "terverifikasi", "asli", atau "resmi". Verifikasi bertanda tangan (v1.2) memakai kunci **milik penerbit** (Ed25519; private key tidak pernah dibundel di aplikasi) dan payload tanpa PII.

---

## 9. Pengujian & quality gate

- **Unit (Rust, `cargo nextest`):** konversi mm/pt, model & validasi template, tokenizer & filter, format tanggal/angka id-ID, sanitasi nama file (termasuk properti acak: hasil selalu komponen path valid & tidak reserved), sniffer delimiter/encoding, aturan validasi baris, auto-fit (nama pendek tetap ukuran penuh, nama panjang mengecil, tetap min + overflow warning), builder QR (kapasitas), path `.ckproj` berbahaya ditolak.
- **Fixture:** CSV koma/`;`/tab, UTF-8 BOM, Windows-1252 ("José", "M. Pd."), desimal koma, nol di depan, tanggal ambigu, sel kosong, duplikat; XLSX dibuat di test (`rust_xlsxwriter`) dengan 2 sheet, tanggal serial, merged cell; gambar PNG/JPEG kecil; PDF 1 halaman.
- **Golden raster:** hasil PDF dirasterisasi (PDFium) → bandingkan dengan PNG di `tests/fixtures/golden/` (ambang toleransi piksel kecil untuk anti-aliasing); kasus: nama panjang, diakritik, gelar, multi-baris, QR (decode dengan `rxing`), latar PDF, ukuran F4 vs A4 (MediaBox dicek dengan `lopdf` di dev-deps).
- **Benchmark (criterion):** layout 1.000 baris, PDF 1.000 halaman, ZIP 1.000 entri; budget regresi didokumentasikan.
- **Fuzz (cargo-fuzz, nightly job):** deserialisasi template JSON, tokenizer, sanitizer nama file, sniffer CSV, parser `.ckproj` (ZIP aman).
- **Frontend:** Vitest untuk store (undo/redo, wizard, mapping); Playwright untuk alur dengan IPC di-mock; E2E Tauri (`tauri-driver`/WebdriverIO) smoke: buka template preset → impor CSV → pratinjau → ekspor 3 PDF → cek file.
- **CI wajib hijau sebelum merge:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo nextest`, `cargo deny check`, `cargo audit`, `pnpm check` (type), `pnpm test`, `pnpm build`, CodeQL.
- **Manual sebelum rilis:** Windows 11 bersih + Windows 10 22H2, DPI 125%/150%, VM tanpa internet, cetak fisik A4 & F4 ukur dengan penggaris, scan QR dengan 2 ponsel, uji update vX → vX+1.
- **Definisi selesai fitur UI:** semua teks lewat i18n ID/EN; keyboard-only lolos; empty/loading/error/success states ada; bisa di-undo/dikonfirmasi; diuji di jendela 1024×640 & zoom 200%; unit/e2e relevan ada.

---

## 10. Rilis, lisensi, dan CI/CD

- **Repo publik GitHub** (nama final `certiforge` di akun/organisasi pengguna; root kerja lokal tetap `certiforge`). File wajib: `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, `ASSET_LICENSES.md`, `PRIVACY.md`, `SECURITY.md`, `.well-known/security.txt`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 3.0), `CHANGELOG.md`, `CODEOWNERS`, `.github/ISSUE_TEMPLATE/*`, `.github/PULL_REQUEST_TEMPLATE.md`, `docs/adr/`.
- **Lisensi:** `MIT OR Apache-2.0`; font OFL 1.1; PDFium: salin `LICENSE` + folder `licenses/` dari arsip `pdfium-binaries` yang dipakai; DCO.
- **Versi:** SemVer; `0.x` selama beta (unsigned atau Certum OSS €49/th); `1.0.0` setelah hardening; channel **stable** & **beta** dengan manifest updater terpisah; changelog otomatis (release-please atau git-cliff).
- **Rilis bertahap pra-rilis → stabil:** tahapan berversi (`v0.1.0-alpha.1` → `v0.4.0-beta.2` → `v1.0.0-rc.1` → `v1.0.0`), gate kualitas per tahap, klasifikasi bug P0–P3, kanal updater, pilot pengguna, dan kebijakan yank diatur di `docs/superpowers/plans/2026-12-30-certiforge-release-roadmap.md`.
- **Rilis (GitHub Actions `windows-latest`):** tag `v*` → build NSIS per-user + updater artifacts → sign (Certum/SignPath; unsigned + SHA-256 bila belum) → buat **draft** release dengan installer, `.sig`, `latest.json`, checksum, SBOM → publish (immutable: semua aset final sebelum publish) → attestation (`actions/attest`) → `gh release verify`.
- **Signing:** SignPath Foundation (gratis, OSS, setelah ada rilis & reputasi; tanpa dual-licensing komersial) atau Certum Open Source €49/th sejak v0.x. Azure Artifact Signing tidak tersedia untuk Indonesia. Jangan menjanjikan SmartScreen langsung hilang.
- **Environment `release`** dengan required reviewers; `TAURI_SIGNING_PRIVATE_KEY` hanya di secret environment; backup offline kunci; Actions di-pin ke commit SHA.

---

## 11. Roadmap & estimasi (1 pengembang, ±30–35 jam/minggu)

| Milestone | Isi | Estimasi | Gate/output |
|---|---|---|---|
| **M0 — Spike & keputusan** | Bandingkan krilla/Typst/printpdf (1 template × 1.000 baris); uji pdfium vs hayro; ADR 0001 | 1 minggu | Backend PDF final dipilih berbasis data |
| **M1 — Fondasi** | Workspace, CI, model template + validasi, `.ckproj` baca/tulis, naming, format, CLI stub | 1 minggu | `cargo nextest` hijau di CI; 1 PDF statis dari template |
| **M2 — Ingest data** | CSV/TSV/XLSX/XLS/ODS, encoding/delimiter, tipe kolom, tanggal/angka id-ID, fixture | 1–1,5 minggu | Snapshot test parser; 20 fixture lulus |
| **M3 — Layout + PDF** | Text shaping/auto-fit, QR vektor, gambar, latar PDF raster, preview PDFium, snapshot raster, batch + ZIP + laporan | 2,5–3 minggu | 1.000 PDF dalam budget; QR ter-decode; laporan benar |
| **M4 — Editor visual** | Shell Tauri + IPC + capability; wizard; kanvas SVG/Moveable; panel properti/lapisan; undo/redo; langkah Data/Pratinjau/Ekspor; proyek & autosave | 2,5–3 minggu | Playwright/E2E alur penuh; keyboard-only |
| **M5 — Batch di UI + preset** | Progres/jeda/batal, konflik, hasil, 6 preset, i18n ID/EN | 0,5–1 minggu | E2E 3 PDF + ZIP dari UI |
| **M6 — Packaging + updater** | Ikon, NSIS per-user, updater artifacts, alur rilis, signing | 1 minggu | Instal di Windows bersih; update vX→vX+1 |
| **M7 — Hardening + rilis** | Fuzz, benchmark CI, audit/deny, E2E, dokumen OSS, uji cetak, v1.0-rc → v1.0 | 1,5–2 minggu | Checklist go-live lulus |

**Total ±9–12 minggu.** Jika jalur Typst dipilih: hemat ±1–2 minggu di layout, tambah ±0,5–1 minggu integrasi. Menambah 2–4 minggu untuk auto-fit kompleks, i18n penuh, aksesibilitas, dan proses signing/reputasi SmartScreen.

---

## 12. Risiko utama & mitigasi

| Risiko | Mitigasi |
|---|---|
| Preview ≠ PDF final | Satu layout engine Rust; preview dari PDF asli; golden raster test |
| Mapping glyph cosmic-text → krilla rapuh | Spike Fase 0; fallback rustybuzz/unicode-bidi; jalur B Typst |
| WebView2 tidak tersedia | Default bootstrapper; varian `offlineInstaller`; pesan jelas |
| Font pengguna / lisensi font | Bundled OFL default; font sistem opt-in + peringatan; cek `fsType`; dialog lisensi |
| Performa 1.000 PDF di bawah harapan | Benchmark Fase 0; cache font & latar; tanpa re-encode JPEG; rayon; streaming ZIP |
| Crate 0.x berubah | Pin versi; adapter `PdfBackend`/`PdfRasterizer`/`TextLayout`; upgrade terjadwal |
| PDFium CVE / file jahat | Allowlist & batas; update rutin; v1.1 isolasi worker; fuzz |
| Nama produk / merek | Ganti ke CertiForge (atau alternatif); clearance DJKI/USPTO + domain sebelum rilis |
| SmartScreen memblokir | Signing sejak v0.x (Certum OSS) atau SignPath; publisher konsisten; jangan janji instan |
| Scope creep (email, cloud, PAdES) | Non-goals §2.2; roadmap §5.2; tolak PR di luar milestone |
| Kebutuhan Indonesia belum tervalidasi | 5–8 wawancara pengguna sebelum/selama M2–M4; iterasi copy & preset |

---

## 13. Keputusan pengguna (diputuskan 30 Desember 2026)

1. **Nama produk:** **CertiForge** — keputusan final pengguna, meskipun riset merekomendasikan CertiKarta karena konflik nama (lihat §4.4). Semua identifier memakai `certiforge`. Risiko merek dicatat dan ditangani lewat checklist go-live.
2. **Ruang lingkup 1.0:** **disetujui** — MVP di §5.2 dan non-goals §2.2 (email, PAdES, PDF/A, field kondisional, multi-halaman, cloud ditunda).
3. **Model komersialisasi:** OSS penuh tanpa versi Pro tertutup, lisensi `MIT OR Apache-2.0` + DCO (bagian dari spec yang disetujui pada poin 2).
4. **Jalur PDF:** *decision gate* Fase 0 (krilla default; Typst 0.15 / printpdf 0.14 sebagai pembanding) — bagian dari rencana yang disetujui; ADR 0001 di Task 2 memilih backend final.
5. **Tahap proyek berhenti di perencanaan:** tidak ada eksekusi/kode pada tahap ini. Inisialisasi repositori git/GitHub dan pemilihan metode eksekusi (subagent per task vs inline per milestone) **diurus pengguna sendiri** dan menjadi prasyarat sebelum Task 1 dimulai.

> **Cara membaca dokumen ini:** spec ini dan rencana implementasi (`docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md`) adalah rencana final yang disetujui untuk tahap perencanaan. Kontrak implementasi memakai nama final `certiforge` (crate `certiforge-*`, identifier aplikasi `id.certiforge.app`).

---

## 14. Yang diserahkan ke builder (belum diputuskan di sini)

- Bentuk persis API crate (nama fungsi, tipe error) — ditentukan di implementation plan & saat coding.
- Pilihan library kecil: disk-space check, clipboard, dialog state, dsb.
- Detail visual (warna, spacing, ikon) — mengikuti prinsip §7; desain high-fidelity menyusul.
- Isi 6 preset (teks contoh, ornamen) — dibuat saat M5 dengan aset sendiri.
- Teks `PRIVACY.md`, `SECURITY.md`, `CONTRIBUTING.md` — ditulis di M7 (kerangka di rencana).
