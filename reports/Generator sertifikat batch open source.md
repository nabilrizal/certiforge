# Generator Sertifikat Batch Open Source — Laporan Riset

**Pertanyaan riset:** Software apa yang layak dibangun (fitur, keluhan pengguna software sejenis, stack, UI/UX, keamanan, rilis) untuk aplikasi desktop Windows open-source "Automated Certificate / Document Generator berbasis template visual": unggah 1 template (gambar/PDF), geser field teks/QR, impor CSV/Excel, generate ratusan PDF siap cetak dalam ZIP.

**Tanggal riset:** 30 Desember 2026 · **Status:** sintesis dari 5 catatan riset primer di `research_notes/Generator sertifikat batch open source/`.

> **Cara pakai:** dokumen ini adalah *laporan riset*. Keputusan desain ada di `docs/superpowers/specs/2026-12-30-certiforge-design.md`, rencana kerja di `docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md`, dan ringkasan satu pintu di `BRIEF.md`. Angka bintang repo, harga, dan versi adalah snapshot 30 Des 2026 dan mudah berubah.
>
> **Catatan keputusan pengguna (30 Des 2026):** meskipun riset merekomendasikan penggantian nama (CertiKarta), pengguna memutuskan nama final tetap **CertiForge** dan menerima risiko konflik nama (lihat §2.3 `BRIEF.md` dan spec §4.4). Temuan konflik nama dan rekomendasi di dokumen ini dipertahankan sebagai catatan riset; seluruh identifier teknis memakai `certiforge`.

---

## 1. Ringkasan eksekutif

1. **Masalahnya nyata dan spesifik: "baris terakhir" batch.** Pengguna sudah punya desain + spreadsheet, lalu tersiksa oleh nama panjang yang meluber, satu PDF raksasa tanpa file terpisah bernama rapi, dan data kotor yang baru ketahuan setelah semua sertifikat jadi. Ambang nyeri berulang: **±100–300 peserta per batch**.
2. **Pesaing mahal justru di volume kecil.** Certifier.io (SaaS) dikeluhkan "mahal di volume rendah" (20 penyebutan di G2) dan membatasi fitur per tier (QR, bulk ZIP, multi-halaman di paket atas). Canva Bulk Create dibatasi 300 baris/150 kolom; Autocrat kena kuota Google (insiden Feb 2026).
3. **Celah OSS di desktop masih kosong.** Pesaing OSS terdekat (MailMyCertificate, ★33) adalah web dan belum mendukung `.xlsx`. PlainMerge v2 (desktop, Electron) sudah closed-source berbayar sekali. Belum ada aplikasi desktop Windows Rust/Tauri yang matang di ruang ini.
4. **Nama "CertiForge" tidak aman dipakai.** Ada 20 repo GitHub dengan nama itu (termasuk PWA sertifikat dengan konsep hampir identik), username `certiforge`, domain `.com/.app/.dev/.nl`, produk Windows aktif **ApexPaths CERTIFORGE** dengan positioning nyaris sama, dan repo Rust `Not-Buddy/certiforge`. Kandidat pengganti terbersih: **CertiForge**.
5. **Stack yang direkomendasikan:** Tauri 2 + Svelte 5 (stage SVG/DOM + Moveable) + core Rust murni. PDF final via **krilla** 0.8.2 (cadangan: Typst 0.15 / printpdf 0.14 lewat *decision gate* Fase 0), preview dari PDF asli via **PDFium** (cadangan pure-Rust **hayro**), data via **calamine** + `csv` + `encoding_rs`, QR vektor via `qrcode` (decode test via `rxing`), ZIP via `zip` 9, updater bertanda tangan minisign, installer NSIS per-user.
6. **UI/UX yang tepat:** wizard 4 langkah (**Tata Letak → Data Peserta → Pratinjau → Ekspor**), koordinat mm (integer 1/100 mm), default kertas **F4/Folio 215×330 mm** (plus A4/Letter/Legal), latar terkunci, auto-fit nama + uji baris terburuk, pratinjau yang dirender dari PDF yang benar-benar dihasilkan, sanitasi nama file Windows, laporan hasil per baris, WCAG 2.2 AA, Bahasa Indonesia sebagai bahasa utama.
7. **Keamanan berpusat pada input tidak tepercaya dan batas resource** — bukan pada lapisan web. PDF/gambar/CSV/XLSX adalah parser berisiko; PDFium (C++) harus diperlakukan sebagai kode berisiko tinggi (isolasi + update rutin); `zip` tidak boleh dipakai untuk `extract()` arsip pengguna; nama file wajib disanitasi; batch butuh anggaran baris/byte/disk, worker pool terbatas, cancel, dan penulisan atomik.
8. **Lisensi:** dual `MIT OR Apache-2.0`, tanpa dependensi GPL/AGPL (tolak MuPDF/Poppler). Font SIL OFL 1.1 (Plus Jakarta Sans, Inter, Noto Sans). Kontribusi via DCO.
9. **Signing untuk pengembang Indonesia:** Azure Artifact Signing tidak tersedia untuk Indonesia (Public Trust per Des 2026). Opsi: **SignPath Foundation** (gratis untuk OSS, setelah ada rilis & reputasi, tanpa dual-licensing komersial) atau **Certum Open Source €49/tahun** sejak v0.x. EV tidak lagi memberi bypass SmartScreen instan.
10. **Estimasi MVP 1 pengembang:** ±**9–12 minggu** penuh waktu (Fase 0 spike 1 minggu → fondasi → ingest → layout+PDF → editor → batch+ZIP → packaging → hardening). MVP sengaja tidak memuat email, cloud, PAdES, PDF/A, field kondisional, atau multi-halaman — semuanya masuk roadmap setelah 1.0.

---

## 2. Metode, sumber, dan kualitas bukti

Lima peneliti paralel mengumpulkan catatan primer (semua diakses 30 Des 2026):

| # | Catatan (folder `research_notes/Generator sertifikat batch open source/`) | Isi | Kualitas bukti |
|---|---|---|---|
| 1 | `keluhan-kebutuhan-pengguna.md` | Segmen, 14 keluhan terperingkat, fitur wajib vs pembeda, churn, wawasan Indonesia | Thread Reddit, Google Issue Tracker, Google Group, G2/Trustpilot, halaman vendor. **Tidak ada survei kuantitatif**; frekuensi bersifat kualitatif. Bukti primer Indonesia tipis (triangulasi + inferensi bertanda). |
| 2 | `prior-art-dan-gap.md` | 15+ proyek OSS, 10+ produk komersial, matriks fitur, gap, standar, cek nama | GitHub API, situs vendor, registry npm/crates/PyPI, RDAP domain. Beberapa halaman 403/rate-limit → ditandai. |
| 3 | `stack-teknis-rust-windows.md` | Perbandingan GUI, mesin PDF, parser data, QR, font, ZIP, packaging, signing, CI, arsitektur, estimasi, risiko | Versi dari crates.io/npm/GitHub Releases; API diverifikasi dari docs.rs/source. Performa nyata **belum di-benchmark**. |
| 4 | `ui-ux-editor-dan-batch.md` | 12 keputusan UX, wireframe, spesifikasi kanvas, taksonomi field, data, ekspor, fidelitas, copy ID, komponen, WCAG 2.2 AA, 50 anti-pola, backlog | Dokumentasi resmi (NN/g, W3C, Microsoft, Tauri, pdf-lib, Figma, Canva SDK) + sumber sekunder bertanda. |
| 5 | `keamanan-lisensi-rilis-oss.md` | Threat model 17 entri, checklist Tauri, privasi & QR, rantai pasok, lisensi, signing, CI/CD, checklist go-live, 17 ketidakpastian | Advisory (RUSTSEC/CVE/GHSA), dokumen vendor, standar. **Bukan nasihat hukum**; belum ada audit kode karena belum ada kode. |

**Batasan yang diakui:** tidak ada uji pengguna langsung; harga vendor dinamis; beberapa fakta (harga Gumroad PlainMerge, harga Sertifier/ID Flow/Formstack, status `PP 33/2026`, SHA GitHub Actions) ditandai perlu verifikasi ulang; benchmark performa dan pengujian PDF/A-PAdES baru dilakukan di Fase 0/implementasi.

---

## 3. Kebutuhan dan keluhan pengguna

### 3.1 Siapa penggunanya

Persona inti: **"operator acara/pelatihan yang punya desain + spreadsheet dan tenggat"** — panitia kampus/HIMA/BEM, guru/dosen/staf sekolah, trainer/lembaga pelatihan kecil, HR/L&D kantor, panitia komunitas. Mereka **non-teknis**, memakai desain dari Canva/PDF dan data dari Excel, dan butuh hasil cetak/kirim yang benar — bukan halaman verifikasi publik, analitik LinkedIn, atau API (segmen itu adalah wilayah Certifier/Sertifier/Accredible dan bukan target utama).

### 3.2 Sepuluh keluhan teratas (terperingkat)

| # | Keluhan | Bukti kunci | Implikasi fitur |
|---|---|---|---|
| 1 | **Nama panjang meluber; auto-fit tidak ada/di-reset; pratinjau beda dengan hasil** | Issue Google #191389037: autofit Slides di-reset `replaceAllText`, "a huge timesuck"; "the worst is people with long names" (r/techsupport) | Auto-fit shrink + batas minimum + opsi wrap; tombol "uji nama terpanjang"; pratinjau dari PDF asli; peringatan overflow sebelum ekspor |
| 2 | **Harga per-kredensial / langganan / kuota tahunan** | G2 Certifier: "mahal di volume rendah" (20 penyebutan), batasan tier (14); "sick of everything being subscription-based" | OSS + opsi Pro sekali bayar; tanpa kuota, akun, watermark; fitur inti tidak dikunci tier |
| 3 | **Batas batch & kegagalan platform** | Canva 300 baris/150 kolom; Autocrat error "too many executions" (Feb 2026); "Autocrat fine up to ~100" | Batch lokal tanpa batas baris; error terisolasi per baris; progres, jeda, lanjut |
| 4 | **Mail merge menghasilkan satu file raksasa; tidak ada PDF terpisah bernama rapi** | r/MicrosoftWord: merge 50 surat → 150 halaman; r/excel: "one pdf per participant with unique file name" | 1 PDF per baris + ZIP; pola nama token; sanitasi; suffix duplikat; manifest CSV |
| 5 | **Data kotor: mapping, tanggal/angka berubah, pemisah/encoding, typo baru ketahuan setelah generate** | r/canva: "Fixing 200 certificates because of one column/name error can be painful… After generating only I knew of the errors" | Wizard impor: deteksi delimiter/encoding, tipe kolom, override format, validasi pra-generate, laporan error per baris, ekspor ulang hanya yang gagal |
| 6 | **Verifikasi keaslian & QR per peserta; QR tidak berguna tanpa hosting** | r/selfhosted minta "verifiable link", OSS & self-host; r/elearning: "verification capacity" | QR dari kolom/ID/token; **payload QR offline yang jujur** (lihat §6.3); halaman verifikasi statis opsional |
| 7 | **Privasi: daftar nama/NIK/siswa diunggah ke cloud; butuh lokal/offline** | "no files ever leave the computer"; "neither open source, nor self hostable" | Local-only default; tanpa akun/telemetri; fitur jaringan opt-in |
| 8 | **Alur ribet & kurva belajar; UI "clunky"; tutorial kurang** | G2: sulit dipelajari (13), "Canva has gotten so clunky" | Wizard 4 langkah; template presets; pesan error manusiawi berbahasa Indonesia |
| 9 | **Tidak ada distribusi & pelacakan setelah PDF jadi** | Kebutuhan email; scheduling di Certifier berbayar | Folder/ZIP siap-distribusi: nama file ramah WhatsApp, manifest CSV, template pesan; SMTP opt-in di tahap lanjut (bukan API WhatsApp) |
| 10 | **Duplikat & salah kirim** | Certifier blog: duplikat karena unggahan ganda; pasangan nama sama butuh `_2` | Deteksi duplikat per kolom kunci; opsi lewati/gabung/suffix; ringkasan "siap / duplikat / kosong" |

Keluhan tambahan: watermark/akun (bukti lemah), kebutuhan multi-halaman/multi-template/field kondisional/foto ID card (sinyal sedang), tipografi terbatas di alat gratis.

### 3.3 Fitur wajib (table stakes) vs pembeda

**Wajib agar tidak kembali ke mail merge/Canva:**
- Auto-fit teks + batas minimum + uji baris terpanjang; pratinjau WYSIWYG dari mesin PDF final.
- Impor CSV & XLSX multi-sheet dengan deteksi delimiter (`;` vs `,` vs tab) & encoding (UTF-8 BOM, UTF-16, Windows-1252), desimal koma, nol di depan (NIM/NIK) dipertahankan, tanggal ambigu ditanyakan.
- Mapping kolom → field tersimpan per template; validasi pra-generate (field kosong, duplikat, tanggal invalid) + laporan error per baris.
- 1 PDF per baris + ZIP + manifest; penamaan token + sanitasi Windows + suffix duplikat; opsi gabung PDF.
- Nomor sertifikat otomatis; tanggal/angka format Indonesia (`30 Desember 2026`, `1.234,56`); QR vektor; gambar tanda tangan/logo.
- Kertas A4, **F4/Folio 215×330 mm**, Letter, Legal, custom; margin aman cetak.
- 100% offline, tanpa akun, tanpa watermark, tanpa kuota; progres + jeda + batal + "coba lagi yang gagal".
- 5–10 template siap pakai; unggah template PNG/JPG/PDF sendiri.

**Pembeda (setelah MVP):**
- Verifikasi QR offline yang aman (kunci milik penerbit, bukan kunci tertanam di aplikasi) + halaman verifikasi statis.
- Field kondisional, multi-halaman, multi-template per proyek; impor PDF sebagai latar vektor.
- Paket distribusi: folder per grup, manifest kontak, template pesan WhatsApp/email.
- PAdES (B-B/B-T), PDF/A, SMTP opt-in, layout kartu N-up, galeri template JSON portabel.

### 3.4 Wawasan Indonesia

- **F4/Folio (215×330 mm; varian 210–216×330)** adalah ukuran default dokumen/fotokopi; pengguna mengeluh printer sering error khusus folio. Excel tidak punya preset F4.
- **Excel lokal** memakai `;` sebagai pemisah daftar saat desimal koma, dan Excel membuka CSV dengan format regional (MDY vs DMY, nol di depan hilang) — didukung dokumentasi Microsoft Indonesia.
- **WhatsApp** dipakai 91,7% pengguna internet 16+ (We Are Social 2025) → distribusi realistis berakhir di WhatsApp/Drive. Jangan integrasi WhatsApp Business API; cukup file yang ramah dibaca manusia + template pesan.
- **19,5% populasi (55,8 juta) masih offline** (DataReportal Digital 2026) → aplikasi lokal menghilangkan risiko timeout di tengah batch.
- Ada beberapa repo Indonesia "template PDF + CSV" (LombokDev, recred, dll.) — kebutuhan nyata, belum ada aplikasi desktop Windows matang.

**Kejujuran bukti:** wawasan Indonesia di atas adalah triangulasi fakta lingkungan + inferensi. Perlu 5–8 wawancara pengguna nyata (panitia, staf akademik, trainer) sebelum rilis.

---

## 4. Prior art, pesaing, dan celah

### 4.1 Open source

| Proyek | Stack / lisensi | Kekuatan | Batasan |
|---|---|---|---|
| **MailMyCertificate** (★33) | Next.js, MIT | Template JPG/PNG, CSV/Sheets, drag-drop, ZIP/combined PDF, QR verify, Gmail | Web, butuh backend/registry, **belum `.xlsx`** |
| **PlainMerge** v1 (★25) | Electron/TS, AGPL (v1); **v2 closed-source** | PDF multi-halaman, form field native, QR/barcode, Excel/XLS/ODS, conditional, SMTP, offline | Desktop tapi Electron; v2 tidak OSS; ~US$59 sekali bayar (perlu verifikasi) |
| **pdfme** (★5.219) | TS, MIT | Library generator PDF + designer WYSIWYG, template JSON | Bukan aplikasi batch; tanpa CSV/verifikasi |
| **CertArt**, **CertCascade**, **CertiNova**, **Vura** | TS/web, MIT | Drag-drop, CSV/Excel, QR | Web only; banyak yang butuh cloud/S3 |
| **recred** (★3), **cert-gen-rs** (★0) | Rust CLI / egui | Bukti minat Rust | Tanpa GUI matang/QR/ZIP |
| **Not-Buddy/certiforge** (★0) | Rust CLI + actix | CSV/XLSX → PNG | **Nama bentrok**; bukan GUI |
| **ApexPaths CERTIFORGE** | Closed, Windows | Template PPT/Word + Excel, PDF/PNG 600 DPI, email, QR verify | **Produk aktif dengan nama & positioning hampir identik**; gratis 30/bln; verifikasi butuh server mereka; belum code-signed |

### 4.2 Komersial

| Produk | Model & harga (snapshot) | Catatan |
|---|---|---|
| Certifier.io | Free 250 kredensial/tahun; US$49–58/bln (Starter) s.d. ±US$254–299/bln | Pemimpin verifikasi; QR, bulk ZIP, multi-halaman di paket atas; keluhan mahal di volume rendah |
| Sertifier / Accredible | ±US$750/tahun utk 500 penerima; Accredible mulai US$45/bln (kontrak 12 bln) | Fokus kredensial institusi, bukan cetak lokal |
| Canva Bulk Create | Canva Pro US$18/bln; batas 300 baris/150 kolom | Desain terbaik; cloud; bukan alur sertifikat |
| Autocrat | Gratis (Google Workspace) | 82 juta+ install; kuota Apps Script; insiden Feb 2026 |
| InDesign Data Merge | ±US$23/bln | Presisi cetak terbaik; mahal, tanpa batch ZIP/QR |
| PDFMonkey / Documint / Plumsail / Formstack | API €5–300/bln; US$19–149/bln; US$25–249/bln; US$32–440/bln | Untuk developer; bukan desktop |
| ID card tools (AlphaCard, CardExchange) | US$175–1.385 | Niche kartu + hardware |

### 4.3 Celah yang diambil

1. Desktop Windows **native, ringan, 100% offline** (bukan web, bukan Electron).
2. **Presisi cetak lokal**: satuan mm, preset A4/F4, margin aman, 300 DPI, PDF vektor.
3. **Alur lengkap & tahan salah**: Excel/CSV toleran locale → validasi → pratinjau dari PDF asli → batch PDF + ZIP + laporan.
4. **Verifikasi & arsip yang jujur**: QR bertanda tangan (kunci penerbit), PDF/A, PAdES — bertahap, tanpa klaim berlebihan.
5. **Template JSON berversi + JSON Schema** (portabel, bisa di-diff, jadi galeri komunitas).
6. **Model harga**: inti OSS lengkap; tanpa kuota/kredit.

### 4.4 Temuan nama

**"CertiForge" tidak aman**: 20 repo GitHub (termasuk `abusuraihsakhri/CertiForge` — PWA dengan 13 template, XLSX, drag field, QR registry, ZIP; `Not-Buddy/certiforge` — CLI Rust; `MBabar90/CERTIFORGE-releases`), username GitHub `certiforge`, domain `.com/.app/.dev/.nl` terdaftar, produk Windows **ApexPaths CERTIFORGE**, dan repo Rust lain (`Tommaso-R-Marena/certiforge`).

Kandidat pengganti (dicek 30 Des 2026, kanal terbatas):

| Kandidat | npm/crates/PyPI | GitHub user & repo search | Domain dicek | Status |
|---|---|---|---|---|
| **CertiForge** | 404 semua | 404 / 0 hasil | `.com/.id/.io/.app/.dev` → 404 | **Paling bersih — rekomendasi** |
| Sertiforge | 404 semua | 404 / 0 hasil | `.com/.id/.io/.app` 404; `.dev` belum | Alternatif dekat |
| CertiLokal | 404 semua | 404 / 0 hasil | `.com/.id` 404; lainnya belum | Alternatif |
| KarsaCert | 404 semua | 404 / 0 hasil | `.com/.id` 404; lainnya belum | Alternatif |
| CertForge / ForgeCert / CertiBulk | — | Ada / ada repo | Terdaftar / — | Hindari |

Sebelum rilis publik tetap perlu: clearance merek (DJKI kelas 9/42, USPTO/EUIPO bila global), handle media sosial, domain `.id/.co.id`, dan RDAP ulang. Biaya merek RI: UMK Rp500.000/kelas, umum Rp2.800.000/kelas (PP 30/2026, sumber riset).

---

## 5. Stack teknis

### 5.1 Rekomendasi

| Lapisan | Pilihan | Versi (30 Des 2026) | Lisensi |
|---|---|---|---|
| Shell desktop | **Tauri 2** (bukan Tauri 3 alpha) | tauri 2.13.1, CLI 2.13.1, @tauri-apps/api 2.13.0 | MIT OR Apache-2.0 |
| Frontend editor | **Svelte 5 + TypeScript + Vite**, stage **SVG/DOM + Moveable** | svelte 5.64.0, vite 8.4.6, TS 7.1.2, moveable 0.53.0 | MIT/Apache-2.0 |
| Bahasa inti | **Rust** (workspace `core`, `cli`, `app`), MSRV 1.96 | Rust 1.101.0 | MIT OR Apache-2.0 |
| Shaping teks | **cosmic-text** (alt: parley) | 0.19.0 | MIT OR Apache-2.0 |
| **PDF final (default)** | **krilla** + krilla-svg | 0.8.2 / 0.8.1 | MIT OR Apache-2.0 |
| Alternatif engine (decision gate) | Typst sebagai library (`typst` + `typst-pdf` + `typst-render`) | 0.15.1 | Apache-2.0 |
| Alternatif API sederhana | printpdf | 0.14.0 | MIT AND BSD-3-Clause |
| Render preview & latar PDF | **pdfium-render + PDFium**; fallback pure-Rust **hayro** | 0.9.8 + chromium/8244; 0.10.0 | MIT/Apache + BSD-3; MIT/Apache |
| Data | **calamine + csv + encoding_rs + chardetng** | 0.41.0 / 1.4.0 / 0.8.44 / 1.0.0 | MIT dll. |
| QR / decode | **qrcode** (+ **rxing** untuk uji) | 0.15.0 / 0.9.4 | MIT/Apache; Apache-2.0 |
| Gambar/SVG/font | image 0.25.10, resvg/usvg 0.51.0, fontdb 0.24.0 | — | MIT/Apache/BSD |
| ZIP | **zip** | 9.10.1 | MIT |
| Installer | NSIS per-user (default), MSI opsional, portable ZIP | tauri-cli 2.13.1 | — |
| Auto-update | tauri-plugin-updater + tauri-action | 2.14.1 / action-v1.0.1 | MIT/Apache |
| QA | cargo-nextest, insta, criterion, cargo-fuzz, cargo-audit, cargo-deny, Playwright, tauri-driver | — | — |

**Ditolak:** MuPDF (AGPL-3.0), Poppler (GPL), wkhtmltopdf (mati), Chromium print-to-PDF (presisi mm & PDF/A lemah), Electron (besar, siklus rilis cepat), egui/iced/GPUI/Slint untuk editor kaya (interaksi teks/IME/a11y manual; Slint lisensi bukan MIT/Apache). Alternatif non-Rust terbaik bila Rust ditinggalkan: Avalonia (.NET 10 + Skia).

### 5.2 Arsitektur inti

```
Template (mm) + baris data
        │
        ▼
Layout plan (Rust, mm×100): binding {{field|filter}}, format id-ID,
text: shape + wrap + auto-fit (cosmic-text), QR: matriks → rect vektor,
gambar: background cache, logo/foto/ttd
        │
   ┌────┴─────────────┐
   ▼                  ▼
PDF final (krilla)   Preview: PDF yang sama → PDFium/hayro → PNG (debounce)
per baris (paralel)  di webview: overlay handle/guide di atas PNG
```

- **Satu model kanonik dalam mm** (integer 1/100 mm); konversi ke point hanya di backend PDF (`1 mm = 72/25.4 pt`).
- **`certiforge-core` = library Rust murni tanpa Tauri**, dipakai `certiforge-cli` dan `certiforge-app`; Tauri hanya lapisan IPC tipis.
- **Preview = raster dari PDF asli**, bukan renderer HTML terpisah → menghapus kelas bug "di editor kelihatan pas, di PDF meleset".
- **Frontend tidak diberi izin `fs`**; semua baca/tulis via command Rust dengan path dari dialog; dataset besar disimpan di state Rust (handle), bukan dikirim bolak-balik lewat IPC.
- **Font bundled (OFL)** = default; font sistem opt-in dengan peringatan; font di-embed subset di PDF.

### 5.3 Risiko teknis utama (dari catatan stack)

| Risiko | Mitigasi |
|---|---|
| Preview ≠ PDF final | Preview dari PDF asli; golden raster test; satu layout engine |
| WebView2 tidak ada (Win10 LTSC/lab offline) | default bootstrapper; sediakan varian `offlineInstaller`; pesan jelas |
| Font mesin pengguna | Bundled OFL default; font sistem opt-in + disimpan/diperingatkan |
| Presisi mm meleset saat cetak | integer mm×100; MediaBox/TrimBox eksplisit; uji cetak fisik; dokumentasi "Actual size 100%" |
| Performa 1.000 PDF | Spike Fase 0; cache font/background; tanpa re-encode JPEG; rayon; streaming ZIP |
| QR berlogo gagal dipindai | ECC H; quiet zone 4 modul; logo ≤20–25% luas; decode otomatis `rxing` di CI |
| PDF latar kompleks | PDFium default; fallback hayro; tangani PDF terenkripsi; 300 DPI |
| Crate 0.x berubah | Pin versi; adapter `PdfBackend`/`TextLayout`; upgrade terjadwal |
| Excel ambigu (1900/1904, desimal koma, leading zero) | Inferensi + override per kolom; kolom kode default teks; pratinjau |
| CMYK/PDF-X diminta percetakan | Default sRGB; evaluasi printpdf (PDF/X-1a) bila jadi kebutuhan nyata |

### 5.4 Keputusan yang diselesaikan (konflik antar-riset)

| Topik | Usulan riset UI/UX | Usulan riset stack | Keputusan |
|---|---|---|---|
| Mesin generate | TS + pdf-lib di Web Worker | Rust (krilla/Typst/printpdf) | **Rust core** — satu mesin tata letak; frontend hanya overlay interaksi; preview dari PDF asli |
| Latar PDF | Sematkan vektor via `embedPage` | Raster 300 DPI via PDFium, overlay vektor | **MVP: raster 300 DPI** + overlay field vektor; **v1.1: overlay vektor** (gabung konten PDF via lopdf) sebagai opsi kualitas cetak |
| Format proyek | `.cfproj` | — | Container ZIP `.ckproj` (JSON + aset); data peserta **tidak** disimpan default |
| Kunci verifikasi QR | tidak dibahas | Jangan tanam kunci privat di aplikasi | QR = konten pengguna di MVP; verifikasi bertanda tangan memakai **kunci milik penerbit** di v1.2 |

---

## 6. UI/UX

### 6.1 Alur dan layar

```
(1) Tata Letak ──► (2) Data Peserta ──► (3) Pratinjau ──► (4) Ekspor ──► Proses ──► Hasil
```

- **Beranda:** "Buat Template Baru", "Mulai dari Template Siap Pakai", "Proyek Terakhir", daftar template, pernyataan privasi permanen.
- **Langkah 1 — Tata Letak:** unggah PNG/JPG/PDF (maks 50 MB), nama, kertas (default F4 215×330), orientasi. Kanvas: latar terkunci, bidang Teks/Teks Data/Nomor Otomatis/QR/Gambar/Tanda Tangan, penggaris mm, guide, snap (ambang 6 px, `Alt` mematikan), nudge panah 1 mm / Shift 10 mm / Alt 0,1 mm, multi-select, align/distribute, layer panel, undo ≥200, zoom 10–800%.
- **Langkah 2 — Data Peserta:** impor CSV/TSV/XLSX/XLS/ODS; encoding & delimiter terdeteksi + bisa diubah; sheet & header row; tipe kolom (Teks/Angka/Tanggal) + override; pemetaan otomatis + dropdown; tabel virtual dengan status Siap/Perhatian/Perbaiki/Dilewati; edit inline; ringkasan "117 dari 120 baris akan dibuatkan PDF"; data contoh 5 baris.
- **Langkah 3 — Pratinjau:** PNG dari PDF asli, pilih peserta, tombol "Nama terpanjang" / "Baris bermasalah", banner "memakai data contoh".
- **Langkah 4 — Ekspor:** folder tujuan (dialog), pola nama `{nama}_{nomor}.pdf` + pratinjau 3 nama, opsi ZIP / gabung PDF, deteksi bentrok file; dialog progres (ETA setelah 5 berkas, Jeda/Lanjutkan/Batalkan aman, tulis `.part` → rename); layar hasil (berhasil/gagal + alasan, "Buka Folder", "Coba Lagi yang Gagal", laporan CSV UTF-8 BOM).
- **Pintasan Windows/Figma:** Ctrl+Z/Y, Ctrl+D, Ctrl+A, Ctrl+S, Delete, Shift+1/0/2 zoom, Space+drag pan, F2 rename, Ctrl+; guides.

### 6.2 Spesifikasi kunci

- **Preset kertas:** A3, A4, A5, A6, Letter, Legal, **F4/Folio 215×330** (catatan varian 210–216×330), Kustom; margin default 10 mm; area aman; bleed opsional 3 mm (P1).
- **Bidang:** teks statis/data (token `{{kolom}}` + filter `upper/slug/trim/max:N/urlencode`), auto-fit wrap→shrink→min size, nomor otomatis (prefix/suffix/padding/awal), QR (konten tetap/templat; ECC L/M/Q/H; quiet zone 4 modul; vektor), gambar/foto (fallback + peringatan), tanda tangan PNG.
- **Format Indonesia:** "30 Desember 2026", "1.234,56", bulan Indonesia internal; format masukan/keluaran eksplisit; tanggal ambigu → pilih `dd/MM` vs `MM/dd`.
- **Sanitasi nama file Windows:** buang `<>:"/\|?*` dan karakter kontrol; buang titik/spasi akhir; prefix `_` untuk nama cadangan (`CON`, `PRN`, `AUX`, `NUL`, `COM1–9`, `LPT1–9`); batas 120 karakter; bentrok case-insensitive → `_2`, `_3`; fallback `tanpa-nama` / `sertifikat-{baris:04}`; tolak `..` & separator.
- **Fidelitas WYSIWYG:** satu mesin tata letak; font di-embed subset; cek glyph hilang; pembulatan hanya saat menulis PDF; 14 kasus uji (nama panjang, diakritik, gelar, em-dash, QR berlogo, latar PDF, dll.).
- **Aksesibilitas WCAG 2.2 AA:** setiap drag punya alternatif keyboard/input angka (SC 2.5.7); target ≥24 px (SC 2.5.8); kontras ≥4,5:1; `role="status"`/`aria-live` untuk status; error menyebut penyebab + saran; fokus terlihat; reflow pada zoom 200%.
- **Copy Bahasa Indonesia** dengan glosarium tetap: *Tata Letak, Bidang, Kolom Data, Data Peserta, Pratinjau, Ekspor, Folder Tujuan, Penamaan Berkas, Jeda, Batalkan, Urungkan, Coba Lagi*. Pesan error = apa yang terjadi + mengapa + apa yang bisa dilakukan + tombol aksi.
- **50 anti-pola** dari riset (mis. kanvas bebas tanpa wizard, drag-only, latar bergeser tanpa sengaja, CSV dianggap selalu koma/UTF-8, NIK jadi angka, error generik tanpa nomor baris, menimpa file tanpa izin, proses di UI thread, toast sebagai satu-satunya aksi).

---

## 7. Keamanan, privasi, lisensi, dan rilis

### 7.1 Threat model ringkas

| Aset | Ancaman utama | Kontrol wajib |
|---|---|---|
| Data pribadi penerima (nama, NIK, foto) | Kebocoran via log/temp/QR; tersimpan tanpa diminta | Tanpa telemetry; data tidak disimpan default di proyek; log tanpa PII; payload QR tanpa PII |
| Parser file (gambar, PDF, XLSX, CSV) | File jahat dari pihak ketiga → crash/RCE/OOM | Format allowlist v1 (**PNG/JPEG** untuk gambar pengguna); `image::Limits` + batas dimensi/piksel; re-encode; **calamine ≥ 0.41**; tolak `.xlsm`; PDFium diperlakukan berisiko tinggi (isolasi/limit, update rutin); fuzz |
| Nama file output | Path traversal, nama cadangan, bentrok case-insensitive, MAX_PATH | Sanitasi sebagai komponen path; `create_new`/rename atomik; tolak `..`; batas panjang |
| ZIP lama/buatan pengguna | Zip-slip, zip bomb, symlink | **Jangan pakai `extract()`**; batas entri/ukuran/rasio; hitung byte aktual (v1.0 hanya menulis ZIP) |
| Batch besar | Disk penuh, memori habis, UI beku | Anggaran baris/kolom/byte/halaman; preflight disk; worker pool bounded; cancel/pause; timeout per item; bersihkan temp |
| Laporan CSV | CSV/formula injection (`=`, `+`, `-`, `@`) | Netralkan sel (prefix `'`/tab) saat menulis laporan; XLSX tulis sebagai string eksplisit |
| Updater | Update berbahaya / downgrade | minisign wajib; public key di config; private key hanya di secret CI environment `release`; tolak downgrade; uji update E2E |
| Rantai pasok | Dependency/Action/Typo-squatting | Pin versi exact (`Cargo.lock`, lockfile); allowlist lisensi `cargo-deny` (MIT/Apache/BSD/ISC/Zlib/OFL; tolak GPL/AGPL); Actions di-pin ke commit SHA; permissions minimal; Dependabot; CodeQL; Scorecard; SBOM; attestations |

### 7.2 Keamanan Tauri 2 (checklist)

- CSP ketat tanpa konten remote; `withGlobalTauri: false`; devtools mati di rilis; asset protocol nonaktif atau ber-scope ketat; capability hanya untuk window `main` (dialog, opener, updater, log, store, single-instance) — **tanpa plugin `fs`**.
- Command kustom memvalidasi argumen; memakai **handle/ID** (dataset id, job id) dan path yang dipilih lewat dialog; canonicalize + pastikan output di dalam folder yang dipilih pengguna; JANGAN pernah mengirim bytes PDF/ribuan baris lewat IPC.
- PDFium, `image`, `calamine`, `zip` di-pin ke versi patch; `cargo audit` + `cargo deny check` di CI; fuzz target untuk template JSON, sanitizer nama file, sniffer CSV, builder QR.

### 7.3 QR & klaim keaslian (kebijakan)

1. **MVP:** QR berisi konten yang ditentukan pengguna (teks/URL/ID dari token). Jangan mengklaim "terverifikasi/otentik" di UI.
2. **v1.2 (opsional):** kunci **Ed25519 milik penerbit** dibuat/dipegang institusi (private key tidak pernah ditanam di aplikasi); QR memuat payload ringkas + signature + `kid`; verifikasi offline oleh aplikasi atau halaman verifikasi statis WASM. Payload tanpa PII (ID acak, hash).
3. Alternatif: token acak 128-bit + server verifikasi milik penerbit (self-hosted). Aplikasi tidak menyediakan server terkelola di 1.0.

### 7.4 Privasi

Tanpa telemetry, tanpa akun, tanpa unggah. Satu-satunya koneksi jaringan adalah pemeriksaan pembaruan (default **manual** via menu "Periksa pembaruan"; auto-check opt-in yang dijelaskan di `PRIVACY.md`). UU PDP 27/2022 relevan bagi pengguna institusi sebagai pengendali data; aplikasi lokal tidak memproses data di server pengembang. `PP 33/2026` (tanggal berlaku 16 Jan 2027) ditandai perlu verifikasi JDIH.

### 7.5 Lisensi & kekayaan intelektual

- **Dual `MIT OR Apache-2.0`** (file `LICENSE-MIT`, `LICENSE-APACHE`); `NOTICE`, `THIRD_PARTY_LICENSES.md` (wajib memuat lisensi PDFium + komponennya, disalin dari arsip `pdfium-binaries` yang dipakai), `ASSET_LICENSES.md`.
- Font: **Plus Jakarta Sans, Inter, Noto Sans** (SIL OFL 1.1) + `OFL.txt`. Jangan bundel Noto CJK default.
- Kontribusi: **DCO** (`Signed-off-by`), bukan CLA (kecuali berencana relicense). Catatan: SignPath Foundation mensyaratkan tidak ada commercial dual-licensing.
- Aset template bawaan harus buatan sendiri/OFL/CC0 — tanpa logo merek pihak ketiga.

### 7.6 Code signing (Des 2026, pengembang Indonesia)

| Opsi | Biaya | Kapan |
|---|---|---|
| Unsigned + SHA-256 + documented "Run anyway" | Rp0 | Pra-rilis internal/v0.x awal |
| **Certum Open Source Code Signing** (cloud) | **€49/tahun** | Mulai v0.x bila ingin "publisher" jelas; cek ketentuan komersial Certum |
| **SignPath Foundation** | **Gratis** (OSS, harus sudah rilis & bereputasi; approval manual per rilis; publisher "SignPath Foundation") | Ajukan menjelang v1.0 |
| Certum Standard / SSL.com OV + eSigner | €209/tahun / ±US$309/tahun | Jika tidak memakai SignPath/Certum OSS |
| Azure Artifact Signing | US$9,99/bln | **Tidak tersedia untuk Indonesia** (individu hanya AS/Kanada; organisasi hanya 12 wilayah) — jangan direncanakan |

SmartScreen tetap bisa muncul untuk sertifikat baru (EV tidak lagi bypass instan sejak 2024). Publisher & sertifikat harus konsisten lintas rilis; kirim file ke Microsoft Security Intelligence; jangan janjikan "tanpa peringatan sejak hari pertama".

### 7.7 Rilis & CI/CD

- GitHub Actions `windows-latest`: PR job (fmt, clippy `-D warnings`, nextest, cargo-deny, cargo-audit, CodeQL, frontend test/Playwright) vs rilis job (`v*` tag): build NSIS + updater artifacts → sign → `tauri-action` draft release → `latest.json` final sebelum publish (immutable release melarang ubah aset setelah publish).
- Environment `release` dengan required reviewers; `TAURI_SIGNING_PRIVATE_KEY` hanya di secret environment; Actions di-pin ke full commit SHA; `permissions` minimal per job; `actions/attest` + checksum SHA-256 + SBOM; release-please/git-cliff untuk changelog; SemVer; channel **stable** & **beta** dengan manifest terpisah.
- Dokumen repo wajib: `README`, `LICENSE-*`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, `ASSET_LICENSES.md`, `PRIVACY.md`, `SECURITY.md`, `.well-known/security.txt` (RFC 9116), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 3.0), `CHANGELOG.md`, `CODEOWNERS`, issue/PR template, `docs/adr/`.

---

## 8. Sintesis: posisi produk, MVP, dan roadmap

**Posisi (satu kalimat):** *Studio sertifikat batch lokal untuk Windows: desain visual dari gambar/PDF, impor Excel/CSV yang paham locale Indonesia, auto-fit nama panjang, hasil PDF siap cetak (A4/F4) + ZIP dengan nama file rapi — 100% offline, tanpa akun, tanpa kuota, open source.*

**MVP v1.0 (P0):**
1. Shell Tauri 2 + core Rust; installer NSIS per-user; updater bertanda tangan.
2. Wizard 4 langkah; beranda; simpan/buka proyek `.ckproj` (autosave).
3. Editor: unggah PNG/JPG/PDF (raster 300 DPI), 6 jenis bidang (Teks, Teks Data, Nomor Otomatis, QR, Gambar, Tanda Tangan), drag/resize/snap/guides/ruler mm, multi-select, align, layer, undo/redo, properti teks lengkap.
4. Impor CSV/TSV/XLSX/XLS/ODS: encoding, delimiter, sheet, header, tipe kolom + override, pemetaan otomatis, tabel validasi + edit inline, data contoh, template CSV.
5. Auto-fit wrap→shrink→min + peringatan overflow; format tanggal/angka Indonesia; nomor otomatis; token nama file + sanitasi + dedupe.
6. Pratinjau dari PDF asli; "nama terpanjang"/"baris bermasalah".
7. Ekspor: 1 PDF/baris, ZIP, gabung PDF, progres/ETA/jeda/batal, laporan hasil CSV, coba lagi yang gagal, buka folder, preflight disk, tulis atomik.
8. 6 template siap pakai; i18n ID (default) + EN; WCAG 2.2 AA untuk alur inti.
9. QA: unit, snapshot raster, fuzz sanitizer/parser, benchmark, E2E `tauri-driver`, audit/deny di CI; dokumen OSS lengkap.

**Di luar MVP (explicit non-goals 1.0):** email/SMTP, WhatsApp API, cloud sync/akun, PAdES, PDF/A, field kondisional, multi-halaman/multi-template, N-up ID card, impor SVG/WebP/HEIC, edge vektor PDF, plugin/API publik, mobile/macOS/Linux build resmi (kode tetap portabel).

**Roadmap setelah 1.0:**
- **v1.1 — Kualitas cetak & produktivitas:** overlay vektor PDF (latar tetap tajam), field kondisional, multi-halaman, template builder lanjutan, "Kualitas cetak" panel (PPI efektif, bleed/crop marks), impor ZIP template pack (dengan validasi aman), tema gelap, ekspor PNG.
- **v1.2 — Keaslian:** QR bertanda tangan Ed25519 (kunci penerbit), halaman verifikasi statis, PAdES B-B/B-T, PDF/A-2b/4 (validasi veraPDF), opsi SMTP opt-in.
- **v2.0 — Perluasan:** layout kartu N-up + sisi belakang + foto dari folder, multi-template per proyek, galeri template komunitas (JSON Schema), CLI headless + API lokal, isolasi proses PDFium (sidecar), paket bahasa tambahan.

---

## 9. Ketidakpastian & verifikasi lanjutan

1. **Benchmark nyata** krilla vs Typst vs printpdf untuk 1.000 halaman (waktu, ukuran PDF, RSS, ukuran binary) — Fase 0.
2. Mapping `cosmic-text::LayoutGlyph` → `krilla::text::KrillaGlyph` belum diuji end-to-end; fallback rustybuzz/parakeet/ Typst.
3. Dukungan PDF/A & PDF/UA krilla diklaim README; validasi dengan veraPDF sebelum diklaim. BleedBox belum terlihat di `PageSettings`.
4. Harga & ketentuan Certum OSS (komersial?), SignPath Foundation (diskresi), biaya merek; SHA Actions harus di-resolve (`gh api`) sebelum ditulis di workflow.
5. Perilaku SmartScreen bersifat anekdotal; jangan dijanjikan.
6. Validasi kebutuhan Indonesia lewat 5–8 wawancara; F4 215×330 vs 210×330 perlu konfirmasi percetakan.
7. Status `PP 33/2026` tanggal berlaku — cek JDIH; lisensi PDFium (BSD-3 vs BSD-3 AND Apache-2.0) — salin `LICENSE` dari arsip yang dipakai.
8. Klaim "preview ≠ hasil" di Canva belum diuji mandiri.

---

## 10. Daftar catatan sumber

- `research_notes/Generator sertifikat batch open source/keluhan-kebutuhan-pengguna.md`
- `research_notes/Generator sertifikat batch open source/prior-art-dan-gap.md`
- `research_notes/Generator sertifikat batch open source/stack-teknis-rust-windows.md`
- `research_notes/Generator sertifikat batch open source/ui-ux-editor-dan-batch.md`
- `research_notes/Generator sertifikat batch open source/keamanan-lisensi-rilis-oss.md`

Setiap catatan memuat daftar URL sumber lengkap dengan tanggal akses (30 Des 2026).
