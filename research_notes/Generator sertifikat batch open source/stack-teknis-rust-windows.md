# Stack Teknis Optimal CertiForge (2026) — Aplikasi Desktop Windows Open-Source

> **Ruang lingkup:** template visual editor (drag-and-drop teks/QR di atas gambar/PDF), impor CSV/Excel, generate ratusan PDF siap cetak (presisi mm), QR code, ZIP, auto-update, installer, code signing. Windows-first, idealnya cross-platform nanti; tim kecil/1 pengembang; mudah di-build komunitas; lisensi ramah (MIT/Apache-2.0).
>
> **Tanggal riset & verifikasi:** 30 Desember 2026. Versi diambil langsung dari crates.io API, registry.npmjs.org, GitHub Releases, dan halaman resmi vendor pada tanggal tersebut. Angka ukuran/RAM/waktu yang ditandai *(estimasi)* adalah perkiraan rekayasa, bukan hasil benchmark. Lihat §15 untuk hal yang perlu diverifikasi ulang sebelum dikunci.

---

## 0. Ringkasan Eksekutif — Rekomendasi Stack

| Lapisan | Pilihan utama | Versi terverifikasi (30 Des 2026) | Lisensi | Alasan singkat |
|---|---|---|---|---|
| Shell desktop | **Tauri 2** | `tauri` 2.13.1, `tauri-cli` 2.13.1, `@tauri-apps/api` 2.13.0 | Apache-2.0 OR MIT | WebView2 (Chromium) untuk kanvas editor + backend Rust native; installer kecil; updater & plugin resmi. **Jangan** pakai Tauri 3 alpha (`3.0.0-alpha.7`). |
| Frontend editor | **Svelte 5 + TypeScript + Vite**, stage **SVG/DOM** + **Moveable** | svelte 5.64.0, typescript 7.1.2, vite 8.4.6, moveable 0.53.0 | MIT (TS: Apache-2.0) | Kanvas vektor tajam di semua zoom, mudah di-bind ke model mm; Moveable menyediakan drag/resize/rotate/snap. Alternatif "batteries-included": Konva 10.14.0 / Fabric 7.4.0. |
| Bahasa inti | **Rust** (workspace: `core`, `cli`, `app`) | Rust 1.101.0 (rilis 24 Des 2026); MSRV efektif proyek **1.96** | MIT/Apache-2.0 | Satu bahasa untuk ingest, layout, PDF, QR, ZIP; `core` tanpa dependensi Tauri sehingga bisa dites & dipakai CLI. |
| Text shaping & layout (jalur krilla) | **cosmic-text** (alternatif: parley) | 0.19.0 (parley 0.14.0) | MIT OR Apache-2.0 | Shaping (harfrust/rustybuzz), line breaking, fallback, metrik untuk auto-fit. |
| **Mesin PDF final (default)** | **krilla** (+ `krilla-svg`) | 0.8.2 (`krilla-svg` 0.8.1) | MIT OR Apache-2.0 | Vektor asli, subsetting font TTF/CFF, variable font (`Font::new_variable`), PDF/A‑1..4 & PDF/UA‑1, tagged PDF, SVG, image, rayon. Ini juga mesin di bawah `typst-pdf` 0.15. |
| Alternatif engine (satu pintu layout + PDF + preview) | **Typst sebagai library** (`typst` + `typst-pdf` + `typst-render`) | 0.15.1 | Apache-2.0 | Layout, wrapping, auto-fit (`measure`/`layout`), variable font, PDF/A/UA siap pakai; preview = render dokumen yang sama. Trade-off: binary & build time lebih besar, API 0.x berubah antar minor. **Decision gate di Fase 0.** |
| Alternatif engine (API paling sederhana) | **printpdf** | 0.14.0 | MIT **AND** BSD-3-Clause | Model `Op` imperatif dengan satuan `Mm`, origin kiri-bawah, auto-subset font, PDF/A, PDF/UA‑1, PDF/X‑1a, preflight. HTML (`from_html`, azul) ada tapi eksperimental. |
| Preview PDF & impor latar PDF | **pdfium-render** + PDFium | 0.9.8 + `chromium/8244` (binaries 29 Des 2026) | MIT OR Apache-2.0 (wrapper) + BSD-3-Clause (PDFium) | Render PDF asli → bitmap (WYSIWYG). Alternatif pure-Rust tanpa DLL: **hayro 0.10.0** (Apache-2.0 OR MIT). |
| Parsing data | **calamine + csv + encoding_rs + chardetng** | 0.41.0 / 1.4.0 / 0.8.44 / 1.0.0 | MIT / Unlicense-MIT / (Apache-2.0 OR MIT) AND BSD-3-Clause / Apache-2.0 OR MIT | XLSX/XLS/XLSB/ODS + CSV; deteksi encoding & delimiter sendiri. **Polars tidak perlu.** |
| QR / barcode | **qrcode** (+ **rxing** untuk decode/verifikasi) | 0.15.0 / 0.9.4 | MIT OR Apache-2.0 / Apache-2.0 | Ambil matriks → gambar rect vektor di PDF. `fast_qr` 0.15.0 (MIT) alternatif lebih cepat. |
| Gambar / SVG | **image + resvg/usvg** | 0.25.10 / 0.51.0 | MIT OR Apache-2.0 / Apache-2.0 OR MIT | Decode PNG/JPG/WebP; rasterisasi SVG (logo) bila perlu; SVG vektor langsung ke PDF via `krilla-svg`. |
| Font | Bundle **Plus Jakarta Sans + Inter + Noto Sans**; font sistem opsional via **fontdb** | fontdb 0.24.0; font font: SIL OFL 1.1 | OFL-1.1 / MIT | Template default memakai font bundled (konsisten lintas mesin); font sistem opt-in + peringatan fallback. |
| ZIP | **zip** | 9.10.1 | MIT | ZIP64, `ZipFileBuilder` untuk kompresi paralel, deflate; nama file aman & unik. |
| Installer | **NSIS per-user** (default) via Tauri bundler; MSI opsional; portable = ZIP exe | `tauri-cli` 2.13.1 | Apache-2.0 OR MIT | NSIS tidak butuh admin; MSI butuh fitur VBSCRIPT; Tauri **tidak** membuat MSIX. |
| Auto-update | **tauri-plugin-updater** + **tauri-action** | 2.14.1 / action-v1.0.1 | Apache-2.0 OR MIT | Signature wajib (key pair `tauri signer generate`), `latest.json` statis di GitHub Releases. |
| Code signing | **SignPath Foundation** (OSS, gratis, setelah rilis publik) → atau **Certum Open Source Cloud** €49/th; **Azure Artifact Signing** $9.99/bln jika memenuhi syarat wilayah | lihat §9.3 | layanan | Anggarkan sejak awal; SmartScreen tetap bisa muncul sampai reputasi terbangun. |
| CI / QA | GitHub Actions `windows-latest`; `cargo-nextest`, `insta`, `cargo-fuzz`, `cargo-audit`, `cargo-deny`, `criterion`; Playwright + `tauri-driver` | 0.9.155 / 1.49.0 / 0.13.2 / 0.23.0 / 0.22.3 / 0.8.2; Playwright 1.66.1; tauri-driver 2.2.0 | MIT/Apache-2.0 dsb. | Lihat §10. |

**Keputusan inti dalam satu kalimat:** *Tauri 2 + Svelte 5/SVG + core Rust dengan **krilla 0.8.2** (layout `cosmic-text`) untuk PDF final dan **pdfium/hayro** untuk merender PDF asli sebagai preview; jika di Fase 0 terlihat bahwa menulis layout sendiri terlalu mahal, ganti backend final ke **Typst 0.15.1** yang memakai krilla di bawahnya dan sekaligus menjadi mesin preview.*

---

## 1. Prinsip & Batasan Desain

1. **Satu model dokumen kanonik dalam milimeter** (integer 1/100 mm atau 1/1000 mm), konversi ke point hanya di backend PDF (`1 mm = 72/25.4 pt = 2.834645669 pt`; A4 = 595.2756 × 841.8898 pt). Presisi `f32` cukup (error pembulatan < 0,001 mm).
2. **Preview harus berasal dari PDF yang benar-benar dihasilkan** (atau dari engine yang sama persis), bukan dari renderer HTML terpisah yang hanya "mirip".
3. **`certiforge-core` adalah library Rust murni** tanpa Tauri/webview; Tauri hanya lapisan IPC tipis; CLI headless memakai core yang sama untuk benchmark, CI, dan otomasi.
4. **Lisensi:** hanya dependensi MIT/Apache-2.0/BSD/ISC/Zlib/OFL. **Tolak** AGPL (MuPDF), GPL (Poppler), dan komponen yang tidak jelas. `printpdf` (MIT AND BSD-3-Clause) dan `zip` (MIT) tetap ramah; sertakan berkas lisensi pihak ketiga di dialog About.
5. **Font adalah bagian dari template, bukan asumsi mesin pengguna.** Default: font bundled (OFL). Font sistem hanya opsional dan selalu dicatat di template.
6. **Keamanan:** semua akses file dilakukan command Rust dengan path yang dipilih pengguna; capability Tauri seminimal mungkin; updater wajib bertanda tangan; tidak ada eksekusi template/kode dari pengguna.

---

## 2. GUI & Editor

### 2.1 Tabel perbandingan

Kualitas kanvas = kemudahan membuat stage drag/resize/rotate/snap dengan teks & vektor. Ukuran/RAM adalah **perkiraan indikatif** untuk aplikasi kosong–sederhana; ukuran installer mengasumsikan WebView2 tidak dibundel (Tauri) dan runtime dibundel (Electron/Flutter/.NET self-contained).

| Opsi | Versi (30 Des 2026) | Lisensi | Teknologi UI | Kualitas kanvas / DnD | Installer | RAM idle | Akses file lokal | Kematangan | Learning curve | Cocok untuk CertiForge? |
|---|---|---|---|---|---|---|---|---|---|---|
| **Tauri 2** | 2.13.1 | Apache-2.0 OR MIT | Rust + WebView2 (Chromium) + web frontend | **Sangat baik** — HTML/SVG/Canvas; Konva/Fabric/Moveable matang, zoom/transform presisi, ekosistem editor desain terbesar | Kecil (~8–20 MB dgn PDFium; *(estimasi)*) | Sedang (~80–200 MB, berbagi proses WebView2) | **Terbaik** — Rust native, path dari dialog; plugin `fs` tidak perlu diekspos | Tinggi (2.x stabil sejak Okt 2024; 3.0 masih alpha per Des 2026) | Sedang: Rust + web | **Ya — rekomendasi utama** |
| Electron | 45.8.3 | MIT | JS/TS + Chromium + Node dibundel | Sangat baik (sama-sama web) | Besar (~80–150 MB) | Tinggi (~150–400 MB) | Baik (Node `fs`; perlu hardening preload/IPC) | Sangat tinggi | Rendah–sedang (JS saja) | Hanya jika tim JS murni dan ukuran/RAM tidak penting |
| egui / eframe | 0.38.1 | MIT OR Apache-2.0 | Rust immediate-mode, GPU/glow/wgpu | Cukup — `Painter` bebas, tetapi text editing kaya, IME, dan aksesibilitas lebih terbatas; semua handle/snap/undo dibuat manual | Sangat kecil (~5–15 MB) | Rendah | Native (Rust) | Tinggi untuk tool internal | Rust sedang | Cocok untuk viewer/CLI-GUI internal, **bukan** editor dokumen kaya |
| iced | 0.14.0 | MIT | Rust, arsitektur Elm, wgpu/tiny-skia | Lumayan — widget `canvas` ada, tetapi widget teks/DnD/rich-text terbatas; integrasi font sistem manual | Kecil (~10–20 MB) | Rendah–sedang | Native | Sedang (rilis lebih lambat: 0.14 Des 2025) | Rust tinggi | Bukan untuk MVP cepat |
| Slint | 1.19.1 | GPL-3.0-only OR Slint Royalty-free 2.0 OR komersial | DSL `.slint` + Rust | Lumayan — kuat untuk widget/touch; editor vektor bebas tetap manual | Kecil (~10–20 MB) | Rendah | Native | Tinggi (produk komersial) | Sedang | **Lisensi bukan MIT/Apache**; Royalty-free 2.0 gratis untuk aplikasi desktop/mobile/web (bukan embedded), tetapi ketentuan versi 2.0 tetap memuat kewajiban atribusi — **baca teks `LicenseRef-Slint-Royalty-free-2.0.md` terbaru sebelum memakai**. Bukan pilihan utama. |
| GPUI | 0.3.0 | Apache-2.0 | Rust GPU (dari Zed) | Potensi tinggi, tetapi ekosistem widget/editor minim | Sedang (~15–30 MB) | Sedang | Native | **Pre-1.0**, dokumentasi tipis; dukungan Windows masih baru | Tinggi | Risiko tinggi untuk 1 pengembang |
| Dioxus | 0.7.10 | MIT OR Apache-2.0 | Rust; desktop via WebView (`wry`) atau renderer Blitz (eksperimental) | Baik selama via WebView (tetap butuh lib JS untuk kanvas) | Mirip Tauri | Mirip Tauri | Native | Sedang; plugin/ekosistem < Tauri | Rust sedang | Alternatif all-Rust; tidak memberi keunggulan atas Tauri untuk kasus ini |
| Flutter | 3.50.4 | BSD-3-Clause | Dart, Skia/Impeller | Baik — `CustomPainter`/`Stack`, tetapi handle transform/snap dibuat manual (lebih sedikit paket siap pakai) | Sedang (~20–40 MB *(estimasi)*) | Sedang | Baik (plugin/FFI) | Tinggi (desktop Windows tumbuh) | Dart sedang | Bukan Rust; wajar jika tim sudah Dart |
| .NET / WinUI 3 | Windows App SDK 2.7.2, .NET 10 LTS (10.0.16) | MIT (repo SDK) | C#/XAML, Win2D | Baik | Sedang–besar | Sedang | Terbaik (native Windows) | Tinggi | C#/XAML sedang | **Windows-only** → menggugurkan target cross-platform nanti |
| Avalonia | 12.2.2, .NET 10 LTS | MIT | C#/XAML, Skia | Baik — custom control + `DrawingContext`/SkiaSharp | Sedang (~50–90 MB self-contained *(estimasi)*) | Sedang | Terbaik | Tinggi, cross-platform | C#/XAML sedang | **Alternatif non-Rust terbaik** jika Rust ditinggalkan |

### 2.2 Trade-off utama

- **Tauri vs Electron:** keduanya memakai Chromium untuk editor, jadi kualitas kanvas setara. Tauri menang di ukuran installer, RAM, dan backend Rust native (PDF/ZIP/Excel diproses di Rust, bukan Node), serta updater & installer resmi. Electron menang di kesederhanaan satu bahasa (JS) dan ekosistem packaging yang sangat matang (`electron-builder`, `electron-updater`). Electron 45 merilis major baru setiap ~8 minggu dan mendukung 3 major terakhir (42 sudah EOL 20 Okt 2026) → beban upgrade berkelanjutan.
- **Tauri vs egui/iced/GPUI/Slint/Dioxus:** untuk **editor tata letak** (teks multi-baris, seleksi, rotasi, resize handle, snapping, input IME, undo/redo, copy/paste, aksesibilitas), webview memberi komponen HTML/SVG dan library kanvas yang sudah teruji. Semua toolkit Rust-native di atas memerlukan puluhan ribu baris untuk menyamai kualitas interaksi tersebut. egui/iced tetap berguna untuk tool internal atau viewer Cepat.
- **Tauri memakai WebView2** (runtime Chromium Edge yang dikelola Windows). Di Windows 11 dan Windows 10 1803+ runtime ini umumnya sudah ada; installer Tauri dapat mengunduh bootstrapper atau menyertakan offline installer (§9.1).
- **Frontend framework:** Svelte 5 (runes) paling ringan dan sedikit boilerplate; React 19.3.1 / Vue 3.5.48 sama-sama valid. Yang penting: **stage kanvas berbasis SVG/DOM**, bukan `<canvas>` opaque, agar teks tetap tajam saat zoom, mudah diinspeksi, dan gaya CSS tidak dipakai untuk keputusan cetak (gaya cetak final dihitung di Rust).

### 2.3 Rekomendasi editor kanvas

| Library | Versi | Lisensi | Kekuatan | Kelemahan untuk kasus ini |
|---|---|---|---|---|
| **SVG/DOM stage + Moveable** | moveable 0.53.0 | MIT | Elemen = node SVG/DOM nyata; zoom tajam; `Moveable` menyediakan drag/resize/rotate/snap/guides; Svelte mengikat posisi mm langsung | Perlu merender handle & multi-select sendiri; text editing pakai overlay `<textarea>`/contenteditable |
| Konva | 10.14.0 | MIT | Scene graph Canvas 2D lengkap, `Transformer`, layer, hit detection, filter; contoh editor desain berlimpah | Teks di canvas kurang nyaman untuk edit in-place; wrapping teks browser ≠ layout PDF; bundle lebih besar |
| Fabric.js | 7.4.0 | MIT | Object model + `IText` rich text, SVG import | Lebih berat; API historis berubah antar major; teks tetap diukur browser |
| Native PDF canvas (pdf.js) | pdfjs-dist 6.5.438 | Apache-2.0 | Render PDF di webview tanpa IPC | Dua sumber kebenaran (browser vs Rust); gunakan hanya bila preview dibuat di frontend; kita memilih render di Rust |

**Keputusan:** stage `<svg>` (atau div absolut) + **Moveable** untuk interaksi, dengan skala tampilan `px_per_mm` yang dapat di-zoom; garis bantu, grid, dan ruler digambar di lapisan overlay. Setiap selesai drag/edit, frontend memanggil `render_preview(template, sample_row)` (debounce ~120–200 ms) dan menampilkan **PNG hasil render PDF asli** dari core. Selama drag, cukup pindahkan elemen overlay (60 fps); setelah pointer-up, preview PDF menyusul. Ini menghilangkan kelas bug "di editor kelihatan pas, di PDF meleset".

---

## 3. Mesin PDF

### 3.1 Tabel perbandingan

Kriteria: akurasi mm/pt, embedding font (TTF/OTF, variable, subset, Unicode), gambar (PNG/JPG, DPI, transparansi), QR vektor, kecepatan batch, lisensi, maintenance.

| Engine | Versi | Lisensi | Level abstraksi | Font & subsetting | Variable font | Unicode / non-Latin | Gambar / transparansi | QR vektor | PDF/A, PDF/UA, PDF/X | Kecepatan (indikatif) | Maintenance |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **krilla** | 0.8.2 | MIT OR Apache-2.0 | Tinggi (primitif gambar/glyph; tanpa line-break) | TTF & CFF OpenType; subsetter sendiri (crate `subsetter`); color fonts (COLR/SVG/sbix/CBDT) | **Ya** — `Font::new_variable(data, index, &[(Tag, f32)])` | Ya untuk glyph yang di-shape; shaping/bidi = tanggung jawab kita (`draw_glyphs`) atau `draw_text` satu baris | PNG/JPG/GIF/WEBP (`raster-images`), `from_rgba8`, alpha mask/blend, SVG via `krilla-svg` | Ya (path/rect) | PDF/A‑1, ‑2, ‑3, ‑4; PDF/UA‑1; tagged PDF; PDF 1.4–2.0 | Sangat cepat (pdf-writer, rayon, bytes langsung) | Aktif; dipakai `typst-pdf` 0.15; test suite visual 6 viewer; MSRV 1.92 |
| **Typst (library)** | 0.15.1 | Apache-2.0 | Sangat tinggi (layout engine penuh → PDF) | Shaping HarfBuzz-like, fallback, subset via krilla | **Ya** (sejak 0.15) | Sangat baik (multi-script, bidi) | `image()` PNG/JPG/SVG; PDF sebagai gambar (sejak 0.14); transparansi via krilla | Ya (shape/rect/SVG) | PDF/A semua level & PDF/UA‑1; banyak standar sekaligus (0.15) | Per dokumen ada overhead kompilasi; paralel per baris | Sangat aktif (rilis 0.15.1 Jul 2026); API 0.x berubah antar minor |
| **printpdf** | 0.14.0 | MIT AND BSD-3-Clause | Tinggi (model `Op` imperatif) | TTF/OTF via `ParsedFont::from_bytes`, auto-subset (`subset_fonts`) | Instance via `add_variable_font` (fitur `text_layout`) | Ya (`ShowText`, ToUnicode CMap) | PNG/JPEG/BMP/… via fitur `images`; `RawImage` + `XObjectTransform::dpi` | Ya (ops garis/rect) | PDF/A‑1b/2b/3b, PDF/X‑1a:2001, PDF/UA‑1, preflight | Cepat (lopdf + flate2) | Sangat aktif (0.14.0 Des 2026); basis kode lebih muda; HTML/azul eksperimental |
| **lopdf** | 0.48.0 | MIT | Rendah (manipulasi objek PDF) | Tidak ada subsetting otomatis (fitur `font_embedding` dasar) | Tidak | Manual | Manual | Manual | Tidak | Sedang | Aktif; cocok untuk split/merge/edit, bukan generator utama |
| **pdf-writer** | 0.16.0 | MIT OR Apache-2.0 | Sangat rendah (penulis token PDF) | Manual | Manual | Manual | Manual | Manual | Tidak | Sangat cepat | Aktif (dipakai krilla); terlalu rendah untuk CertiForge |
| **oxidize-pdf** | 5.11.0 | MIT | Tinggi (toolkit generate/parse/extract/validate) | Ada API teks/font; kedalaman subsetting & variable font **perlu diverifikasi** | Tidak jelas | Ada (multibahasa) | Ada | Manual | Validasi PDF/A, signature | Cukup | Aktif (rilis 30 Des 2026); **tidak menyediakan rasterisasi** |
| **pdfium-render** | 0.9.8 | MIT OR Apache-2.0 | Binding ke PDFium (C++) | PDFium bisa membuat dokumen sederhana, tetapi bukan generator cetak | — | — | Render halaman → bitmap (RGBA) dgn `PdfRenderConfig` | — | — | Render ~50–200 ms/halaman A4 @150 DPI *(estimasi)* | PDFium rutin diperbarui (binary mingguan) |
| **MuPDF (`mupdf`)** | 0.8.0 | **AGPL-3.0** | Rendering/konversi lengkap | — | — | — | — | — | — | Cepat | **Ditolak** untuk aplikasi MIT/Apache: AGPL menular ke distribusi biner; lisensi komersial Artifex berbayar |
| Poppler (`poppler-rs`) | 0.26.0 | **GPL-2.0/3.0** | Rendering | — | — | — | — | — | — | Cepat | **Ditolak** (GPL) |
| Chromium/WebView2 print-to-PDF | WebView2 evergreen | BSD-3 (Chromium) | Tinggi (HTML/CSS → PDF) | Font sistem/web | Terbatas | Baik | Baik | Via CSS/SVG | Tidak ada PDF/A/UA | 100–500 ms/dokumen + butuh render tiap baris | Bergantung WebView2; `PrintToPdf` tidak diekspos Tauri secara default |
| wkhtmltopdf | 0.12.6 (2020) | GPL-3.0? (proyek Qt WebKit) | Tinggi | — | — | — | — | — | — | — | **Tidak dirawat/arsip**; CSS kuno; **jangan dipakai** |

### 3.2 Catatan penting per engine

- **krilla** — origin `Surface` di **kiri-atas, y ke bawah**, `PageSettings::from_wh(width, height)` dalam point (contoh resmi: `PageSettings::from_wh(200.0, 200.0)`), mendukung `with_media_box`, `with_crop_box`, `with_trim_box`. `Surface::draw_text` hanya satu baris; untuk multi-baris gunakan `draw_glyphs(Point, &[KrillaGlyph], Font, text, font_size, outlined)` dengan `KrillaGlyph { glyph_id, text_range, x_advance, x_offset, y_offset, y_advance, location }` yang nilainya dinormalisasi terhadap units-per-em. Tidak ada line breaking, bidi, atau auto-fit — itulah pekerjaan `cosmic-text`/parley di core kita. `Image::from_png/from_jpeg/from_gif/from_webp/from_rgba8` tersedia.
- **Typst** — API library terverifikasi dari sumber `typst-cli` 0.15 (`crates/typst-cli/src/compile.rs`): `typst::compile::<PagedDocument>(world)` → `Warned { output, warnings }`; `typst_pdf::pdf(document, &options)` dengan `PdfOptions { ident, creator, timestamp, format: PdfFormatOptions { pages, standard: PdfStandards, tagged, pretty } }`; `typst_render::render(page, &options)` untuk PNG; `typst_svg::svg(page, &options)`. `typst-pdf` 0.15.1 bergantung pada `krilla 0.8.2` + `krilla-svg 0.8.1`. Dunia `World` (font, source, file, today) harus diimplementasikan sendiri (contoh: `typst-cli/src/world.rs`, atau helper `typst-kit` 0.15.1).
- **printpdf** — contoh resmi: `PdfDocument::new("...")`, `PdfPage::new(Mm(210.0), Mm(297.0), ops)`, `Op::StartTextSection`, `Op::SetTextCursor { pos: Point::new(Mm(10.0), Mm(280.0)) }`, `Op::SetFont`, `Op::ShowText`, `ParsedFont::from_bytes(&bytes, 0, &mut vec![])`, `doc.add_font`, `doc.save(&PdfSaveOptions::default(), &mut warnings)`. Origin **kiri-bawah, y ke atas**. `from_html(html, &images, &fonts, &options, &mut warnings)` ada, tetapi README menyatakan dukungan subset HTML/CSS lebih kecil dari browser dan "for pixel-exact control, position PDF elements manually". Feature default `html` menarik `azul-*`; untuk CertiForge sebaiknya `default-features = false` lalu pilih `text_layout`, `images`, `png`, `jpeg`, `svg`, `rayon` (verifikasi nama fitur di docs.rs).
- **lopdf / pdf-writer** — berguna sebagai utilitas pendamping (mis. merge/split PDF hasil, membaca metadata), bukan generator tata letak.
- **oxidize-pdf** — toolkit menarik (generasi, parsing, ekstraksi, validasi PDF/A, signature) tetapi README-nya eksplisit: rasterisasi tidak disediakan. Untuk CertiForge, fitur font/subsetting-nya belum terbukti setara krilla; jadikan kandidat evaluasi, bukan default.
- **pdfium-render** — bind dinamis ke `pdfium.dll` (`Pdfium::bind_to_library` / `Pdfium::default`); render halaman ke bitmap dengan target width/height; mendukung `image` 0.25 lewat fitur `image_025`/`image_latest`. Binary Windows x64 dari `bblanchon/pdfium-binaries` berukuran ±4 MB terkompresi (±10 MB setelah ekstrak) — *estimasi*. Catatan: README 0.9.8 menyebut `ttf-parser` sebagai unmaintained dan bermigrasi ke `skrifa`; jangan tambahkan `ttf-parser` sebagai dependensi langsung baru.
- **hayro 0.10.0** — rasterizer PDF **pure Rust** (Apache-2.0 OR MIT, MSRV 1.92), CPU-only, tanpa DLL, 1.500+ PDF di test regresi; limitasi saat ini antara lain belum mendukung isolated/knockout transparency groups (menurut docs.rs). Dipakai ekosistem Typst untuk "PDF as image". Cocok sebagai default preview dokumen yang **kita hasilkan sendiri**; untuk impor PDF sembarang dari pengguna, PDFium tetap lebih aman.
- **MuPDF (AGPL) & Poppler (GPL)** — tidak kompatibel dengan target lisensi MIT/Apache tanpa lisensi komersial. Jangan dipakai, bahkan sebagai sidecar binary.
- **Chromium/WebView2 print-to-PDF** — hanya layak sebagai fitur eksperimental "print via browser" untuk template HTML; tidak memenuhi presisi mm + PDF/A + kecepatan batch. `wkhtmltopdf` sudah mati.

### 3.3 Rekomendasi arsitektur PDF: final vs preview

```
        Template (mm) + Row data
                  │
                  ▼
        Layout plan (Rust, satuan mm/100)
        ├─ resolve binding {{field}}, format angka/tanggal
        ├─ text: shape + wrap + auto-fit (cosmic-text 0.19)
        ├─ QR: matriks qrcode 0.15 → daftar rect (vektor)
        └─ gambar: background cache, logo (PNG/JPG/SVG)
                  │
        ┌─────────┴────────────┐
        ▼                      ▼
  BACKEND FINAL (1×/baris)   PREVIEW (1 halaman contoh, debounce)
  krilla 0.8.2 → PDF bytes   PDF yang sama → pdfium-render 0.9.8 / hayro 0.10.0 → PNG
  (atau Typst 0.15.1)        (di webview: overlay handle/guide di atas PNG)
```

- **Final output:** **krilla 0.8.2** sebagai default — kendali penuh atas setiap koordinat, binary kecil, kecepatan tinggi, lisensi bersih, dan jalan upgrade alami ke Typst karena `typst-pdf` memakai krilla.
- **Preview:** render **PDF yang dihasilkan backend final** menjadi bitmap (PDFium, fallback hayro). Drag/guide terjadi di overlay web; setelah selesai, preview PDF menggantikan overlay. Tidak ada layout ganda.
- **Kapan pindah ke Typst (Jalur B):** jika di Fase 0–3 ternyata (a) kebutuhan teks kompleks (multi-script, bidi, mathematical/hyphenation, auto-fit cerdas) lebih besar dari perkiraan, atau (b) menulis layout kernel + auto-fit di atas cosmic-text memakan > 3–4 minggu. Dengan Typst, layout & PDF & preview semuanya dari satu kompilasi (`typst::compile` → `typst_pdf::pdf` dan `typst_render::render`), dan PDFium hanya diperlukan untuk merasterisasi background PDF impor. Konsekuensi: ukuran binary & waktu build naik signifikan *(estimasi +20–40 MB dan +1–3 menit build bersih)*, API 0.x perlu di-pin dan di-upgrade berkala, serta nilai dinamis harus di-escape dengan benar saat membangkitkan sumber Typst (gunakan `sys.inputs` atau serializer yang aman, bukan interpolasi string mentah).
- **Kapan printpdf:** jika ingin satu crate dengan API `Mm` langsung, tanpa menulis shaping sendiri dan tanpa beban Typst; siapkan waktu untuk menguji kualitas font/Unicode dan memantau rilis 0.x yang masih bergerak.

### 3.4 Presisi cetak, QR vektor, PDF/A

- **Halaman & bleed:** simpan ukuran halaman dalam mm; set `MediaBox`/`TrimBox`/`CropBox` via `PageSettings` (krilla) atau `@page` + `bleed` (Typst). Pastikan desain full-bleed punya margin aman ≥ 3–5 mm dari tepi trim.
- **Font:** selalu embed (kecuali font standar PDF 14 — hindari untuk konsistensi); subset otomatis oleh krilla/printpdf/Typst. Uji font dengan glyph Indonesia/latin extended (é, ñ, ü), Arab (jika perlu), dan CJK (Noto Sans CJK, ukuran besar — jadikan font opsional yang diunduh/dipilih pengguna, bukan bundled).
- **Gambar:** JPEG pass-through bila memungkinkan (tanpa re-encode) untuk background; PNG untuk logo transparan; resolusi target ≥ 300 DPI pada ukuran cetak (A4 @300 DPI = 2480 × 3508 px). Krilla mempertahankan JPEG/PNG (via `zune-jpeg`, `png`).
- **QR:** lihat §5. Vektor = kotak-kotak modul digambar sebagai path (bukan bitmap), sehingga tetap tajam di 600–1200 DPI.
- **Warna:** default sRGB/RGB. Krilla tidak mengklaim PDF/X; jika percetakan menuntut CMYK/PDF/X‑1a, `printpdf` 0.14 mendukung PDF/X‑1a:2001 — jadikan kebutuhan pelanggan sebagai kriteria keputusan (verifikasi kebutuhan riil sebelum membangun).
- **PDF/A & PDF/UA:** krilla mendukung PDF/A‑1..4 & PDF/UA‑1; aktifkan sebagai opsi ekspor ("arsip/aksesibel"), bukan default (menambah biaya dan membatasi fitur).

---

## 4. Parsing Data (CSV / Excel)

| Kebutuhan | Rekomendasi | Versi / Lisensi | Catatan |
|---|---|---|---|
| XLSX, XLS, XLSB, XLA/XLL/XLSM, ODS | **calamine** | 0.41.0, MIT | `open_workbook`, `worksheet_range`; fitur `dates` (butuh `chrono`) untuk `Data::DateTime` → tanggal; membaca nilai cache, **tidak** mengevaluasi formula |
| CSV | **csv** | 1.4.0, Unlicense/MIT | Cepat, streaming, quoting RFC 4180; delimiter harus di-set manual (`ReaderBuilder::delimiter`) |
| Encoding legacy (ANSI Windows-1252, UTF-16, dll.) | **encoding_rs** + **chardetng** (+ `encoding_rs_io`) | 0.8.44 / 1.0.0 / 0.1.8 | Cek BOM dulu; jika tidak ada, deteksi dengan `chardetng::EncodingDetector` atas sampel ±64 KB, lalu decode dengan `encoding_rs::Encoding::decode` (laporkan `had_errors`) |
| Deteksi delimiter | **Custom sniff** (±50 baris) | — | Hitung `,` `;` `\t` `|` di luar tanda kutip per baris; pilih kandidat dengan jumlah kolom konsisten tertinggi. Excel berlocale Indonesia memakai `;` sebagai pemisah daftar |
| Tanggal & angka | **chrono** (atau `time`) + aturan per kolom | 0.4.46 (MIT OR Apache-2.0) | Untuk CSV: minta/deteksi format (`dd/MM/yyyy`, `yyyy-MM-dd`, `dd-MM-yyyy`); untuk XLSX: serial date Excel (termasuk bug tahun kabisat 1900 & sistem 1904) ditangani `calamine` `dates`; format output nama bulan Indonesia dipetakan manual |
| Leading zero (NIK, NIM, kode sertifikat) | **Kolom teks** + inferensi hati-hati | — | Di XLSX angka `00123` tersimpan sebagai `123` (zero hilang) kecuali tersimpan sebagai teks/format khusus; tampilkan peringatan di UI; di CSV string dipertahankan apa adanya. Defaultkan kolom mirip kode ke `Text` |
| Tabel besar (≥ 100 ribu baris) | calamine/csv | — | Polars/DataFrame **tidak diperlukan**: menambah ukuran binary, waktu kompilasi, dan kompleksitas tanpa manfaat untuk 10–100 ribu baris |

**Alur ingest yang disarankan:** baca file → deteksi encoding → deteksi delimiter (CSV) → ambil 200 baris sampel → inferensi tipe kolom (Text / Number / Date / Raw) → tampilkan tabel pratinjau + dropdown override per kolom → baris diubah menjadi `Record { HashMap<String, CellValue> }` dengan `CellValue::{Text(String), Number(f64), Date(NaiveDate|DateTime), Bool, Empty}` → format akhir dilakukan oleh *formatter* per kolom (bukan di parser), sehingga aturan seperti `#,##0` atau `d MMMM yyyy` dapat diuji terpisah.

**Perangkap yang harus ditangani eksplisit:**
- Desimal koma vs titik: saat delimiter `;`, angka bisa `1.234,56` (Indonesia) atau `1,234.56` (Inggris) → jangan menebak per nilai; tentukan locale angka per kolom/file di UI.
- Tanggal ambigu `01/02/2026` → minta pengguna memilih `dd/MM` vs `MM/dd` dan tampilkan contoh hasil.
- Sel kosong / merged cell / baris footer di Excel → izinkan pilih rentang baris (header row) dan lewati baris kosong.
- BOM UTF-8 dan UTF-16 (Excel "Unicode Text") → `encoding_rs` menanganinya, tetapi pastikan BOM dibuang dari nama kolom pertama.
- File terkunci/dibuka di Excel → salin ke temp atau tampilkan error yang jelas.

---

## 5. QR & Barcode

| Crate | Versi | Lisensi | Kekuatan | Catatan |
|---|---|---|---|---|
| **qrcode** | 0.15.0 | MIT OR Apache-2.0 | Paling mapan (35 jt+ unduhan), encoder QR & Micro QR, `QrCode::with_error_correction_level(data, EcLevel::H)`, `to_colors()`/`width()` untuk matriks, fitur render SVG/unicode | **Pilihan utama**; matriks diubah menjadi rect vektor PDF |
| fast_qr | 0.15.0 | MIT | Klaim README: ~15–34× lebih cepat dari `qrcode`; output SVG/image/unicode, raw matrix | Alternatif bila profiling menunjukkan QR jadi hotspot; API lebih muda |
| rxing | 0.9.4 | Apache-2.0 | Port ZXing: encode **dan decode** QR, DataMatrix, Code128, EAN, PDF417, Aztec, dll. | **Pilihan untuk decode/verifikasi** QR berlogo di test otomatis dan fitur "barcode lain" di masa depan |

**Cara menghasilkan QR vektor di PDF (backend krilla):**
1. `let code = QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::H)?;` (ECC H = 30% koreksi, wajib jika ada logo; Q untuk tanpa logo bila ingin modul lebih sedikit).
2. Ambil matriks `code.to_colors()` + `code.width()`; tambahkan **quiet zone 4 modul** di sekeliling; gambar setiap deret modul hitam yang berurutan sebagai satu rectangle/contour (`PathBuilder`), lalu isi hitam. Total path kecil (puluhan–ratusan rect), tetap ringan.
3. **Logo di tengah:** gambar QR dengan ECC **H**, lalu gambar logo (`krilla::image::Image`, PNG transparan) di pusat modul dengan ukuran **≤ 20–25% luas QR** *(panduan praktis, bukan angka standar)*; jangan menutupi finder pattern (3 kotak sudut). Beberapa pemindai tetap bisa gagal → jadikan opsi yang bisa dimatikan, dan **uji decode otomatis** dengan `rxing` pada rasterisasi PDF (multi-skala) di CI.
4. Data QR mendukung template: `https://domain/verify/{{cert_no}}?n={{nama|urlencode}}`; validasi panjang muatan vs versi QR (kapasitas Byte mode ECC H: ±1.200 karakter pada versi 40) dan laporkan error per baris bila terlalu panjang.

**Barcode 1D (Code128, dll.):** tidak ada di stack utama; gunakan `rxing` (encoder + decoder) bila fitur ini diminta. Tetap gambar sebagai vektor.

---

## 6. Font, Text Shaping & Auto-fit

| Kebutuhan | Rekomendasi | Versi / Lisensi | Catatan |
|---|---|---|---|
| Database font sistem (opsional) | **fontdb** | 0.24.0, MIT | `Database::load_system_fonts()`; hanya untuk fitur "pakai font terpasang di komputer ini" yang opt-in |
| Parsing & metrik font | **skrifa** (tidak langsung; sudah dipakai krilla & cosmic-text) | 0.50.0 (krilla 0.8.2 mem-pin 0.42; cosmic-text 0.19 memakai 0.40) | **Hindari `ttf-parser` 0.25.1 sebagai dependensi baru**: rilis terakhir Nov 2024 dan sudah disebut unmaintained oleh pdfium-render; ekosistem pindah ke `skrifa` |
| Shaping + line breaking + fallback | **cosmic-text** (`FontSystem`, `Buffer`, `Attrs`, `Metrics`; `layout_runs()` untuk posisi glyph) | 0.19.0, MIT OR Apache-2.0 | Harfrust 0.5 + skrifa 0.40 + unicode-bidi + unicode-linebreak; jalur utama untuk backend krilla |
| Alternatif layout | **parley** (+ `fontique`) | 0.14.0, Apache-2.0 OR MIT | API lebih kaya (alignment, line breaking), Linebender; MSRV 1.96 (Rust 1.101 aman) |
| Shaping manual (fallback) | **rustybuzz** + `unicode-bidi` + `unicode-linebreak` | 0.20.1 (MIT) / 0.3.18 / 0.1.5 | Jika mapping `LayoutGlyph` cosmic-text → `KrillaGlyph` terasa rapuh; kontrol penuh tapi lebih banyak kode |
| Shaping C (jika benar-benar perlu) | `harfbuzz_rs` | 3.0.1, MIT | Menambah dependensi C/C++ (build lebih sulit untuk komunitas) → **hindari** bila rustybuzz/harfrust cukup |
| Subsetting | sudah internal di krilla (`subsetter` 0.2.6) / printpdf (`allsorts-azul`) / Typst | MIT OR Apache-2.0 | Tidak perlu memanggil subsetter sendiri |
| Font variable | krilla `Font::new_variable(data, index, &[(Tag, f32)])`; Typst 0.15 mendukung variable font; printpdf `add_variable_font` | — | Uji dengan Plus Jakarta Sans/Inter variable; jangan asumsikan semua viewer menampilkan instance yang sama — instance di-embed sebagai font statis oleh subsetter |

**Rekomendasi bundling font (semua SIL OFL 1.1 — boleh dibundel & di-embed di PDF, sertakan `OFL.txt`):**
- **Plus Jakarta Sans** (Tokotype, Indonesia) — heading/body default; lisensi OFL-1.1.
- **Inter** (Rasmus Andersson) — alternatif sans modern dengan angka rapi.
- **Noto Sans** (Google) — cakupan Latin/Greek/Cyrillic yang luas; **Noto Sans Arabic** bila perlu; **Noto Sans CJK** jangan dibundel default (ukurannya puluhan MB) — sediakan sebagai paket font opsional.
- **Source Serif 4** atau **Playfair Display** — opsi serif untuk sertifikat formal (OFL-1.1).

**Aturan konsistensi font:**
- Core **hanya** memuat font bundled + font yang tersimpan di dalam file template (misalnya template menyimpan path relatif ke `fonts/` atau bytes font); jangan pernah diam-diam jatuh ke font sistem saat render batch.
- Jika pengguna memilih font sistem, simpan nama file + hash + data font (dengan konfirmasi lisensi) ke dalam template, atau minimal tampilkan peringatan "font tidak tersedia di mesin lain".
- **Auto-fit:** untuk kotak teks, lakukan binary search ukuran font (mis. 6–200 pt, presisi 0,25–0,5 pt) dengan shaping pada lebar kotak; terima jika `max_line_width ≤ box_width` dan `line_count × line_height ≤ box_height`; jika ukuran minimum tercapai, wrap lalu potong dengan elipsis dan catat peringatan per baris. Untuk teks satu baris (nama penerima) ini cepat karena shaping di-cache per (teks, font, ukuran).
- **Line height & baseline:** gunakan metrik font (ascender/descender/units_per_em) yang sama di layout dan penggambaran; simpan baseline dalam mm; uji dengan snapshot posisi glyph.

---

## 7. Gambar, SVG & Template Latar PDF

| Kebutuhan | Rekomendasi | Versi / Lisensi | Catatan |
|---|---|---|---|
| Decode & konversi gambar (PNG, JPEG, WebP, BMP, TIFF, GIF) | **image** | 0.25.10, MIT OR Apache-2.0 | Aktifkan hanya fitur format yang perlu untuk memperkecil binary |
| Rasterisasi SVG (logo, ikon) | **resvg** + **usvg** | 0.51.0, Apache-2.0 OR MIT (tiny-skia 0.12.0 BSD-3-Clause) | Untuk logo SVG → PNG/RGBA; atau masukkan SVG sebagai vektor via **krilla-svg 0.8.1** (tanpa rasterisasi) |
| Embed SVG vektor di PDF | **krilla-svg** (fitur/ crate terpisah, di atas usvg/resvg) | 0.8.1, MIT OR Apache-2.0 | Krilla-svg 0.8.1 memakai usvg/resvg 0.47 & fontdb 0.23 (bukan 0.51/0.24) — biarkan Cargo menyelesaikan versi, jangan paksa satu versi global |
| Rasterisasi halaman PDF (template latar) | **pdfium-render** + PDFium; fallback **hayro** | 0.9.8 / 0.10.0 | Render halaman terpilih ke bitmap target 200–300 DPI (A4 300 DPI = 2480×3508 px); cache hasil decode sekali untuk seluruh batch |
| Overlay vektor di atas PDF | Tidak langsung | — | PDF impor dijadikan bitmap latar; elemen CertiForge (teks, QR, logo) tetap vektor di atasnya. Konversi PDF→SVG tidak diandalkan |

**Detail praktis template latar PDF:**
- Ukuran halaman PDF dibaca dalam point (1/72 inci) dari PDFium, dikonversi ke mm; tawarkan "sesuaikan ukuran halaman template dengan PDF" atau "fit/crop".
- Render pada 300 DPI untuk cetak (200 DPI cukup untuk preview; simpan keputusan DPI di template). Bitmap A4 300 DPI RGBA ±35 MB; jangan menyimpan 1000 salinan — encode **sekali** (JPEG kualitas 90–95 untuk background foto/grafis, PNG untuk grafis datar/teks), lalu `Image::from_png/from_jpeg` di klon kanal paralel.
- Jika PDF terkunci/terenkripsi atau berisi halaman sangat besar, tangani error dengan pesan jelas (PDFium mengembalikan error; jangan panik).
- **Risiko kualitas:** background hasil raster kehilangan ketajaman teks vektor asli. Jika pengguna membutuhkan latar PDF vektor + overlay, solusi realistis: (a) gunakan Typst 0.15 "PDF as image" (verifikasi apakah dipertahankan vektor atau dirasterisasi), atau (b) minta latar dalam PNG 300 DPI. Dokumentasikan batasan ini.

---

## 8. ZIP & Penamaan File

| Aspek | Rekomendasi | Detail |
|---|---|---|
| Crate | **zip** 9.10.1 (MIT) | `ZipWriter`, `SimpleFileOptions`, `CompressionMethod::Deflated`, `large_file(true)` untuk ZIP64, `ZipFileBuilder` → `PreparedZipFile` → `ZipWriter::add_prepared_file` untuk mengompresi entri secara paralel di beberapa thread |
| Kompresi | Deflate level 1–6 (default 6) | PDF sudah berisi stream Flate; Deflate hanya menghemat sedikit (±5–15%) — benchmark `Stored` vs `Deflated(1)` vs `Deflated(6)`; prioritaskan kecepatan |
| ZIP64 | Aktifkan bila entri > 65.535 atau total > 4 GiB | `large_file(true)`; `ZipWriter` menulis ZIP64 secara otomatis saat diperlukan (verifikasi di docs v9) |
| Streaming | Tulis langsung ke file `.zip` di disk; jangan menampung semua PDF di RAM | Untuk batch 1000 × 200 KB = 200 MB; simpan juga opsi "folder biasa" tanpa ZIP |
| Nama entri | UTF-8, pemisah `/`, tanpa `..` | zip crate menandai nama non-ASCII sebagai UTF-8 (flag bit 11) |
| Sanitasi nama file Windows | Wajib | Hapus `<>:"/\|?*` dan karakter kontrol 0x00–0x1F; buang titik/spasi di akhir; hindari nama perangkat cadangan (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`) dengan prefiks `_`; normalisasi Unicode NFC; batasi panjang (mis. 120 karakter) — sisa ruang untuk path `<260`; jika kosong → `sertifikat-{baris:04}` |
| Kolisi | Tambahkan `-2`, `-3`, … | Bandingkan case-insensitive (Windows tidak membedakan `Nama.pdf` vs `nama.pdf`); gunakan `HashSet` huruf kecil |
| Pola nama | Token: `{cert_no}`, `{nama}`, `{kelas}`, `{row}` + filter `slug`, `upper`, `trim`, `max:40` | Contoh: `{{cert_no}}_{{nama|slug|max:40}}.pdf`; tampilkan pratinjau 5 nama pertama sebelum ekspor |
| Laporan error | `gagal.csv` di dalam folder/ZIP | Kolom: baris, nama file, field, alasan; batch tetap lanjut untuk baris lain |

---

## 9. Packaging, Auto-Update, Code Signing

### 9.1 Installer & distribusi (Tauri 2.13.1)

| Target | Status di Tauri 2 | Catatan |
|---|---|---|
| **NSIS `-setup.exe`** | Resmi, default | Per-user (`%LOCALAPPDATA%`), **tanpa admin**; multi-bahasa; mendukung hook `NSIS_HOOK_PREINSTALL/POSTINSTALL/...`; silent install `/S` |
| **MSI (WiX Toolset v3)** | Resmi | Hanya bisa dibuat di Windows; butuh fitur opsional **VBSCRIPT** (mulai di-deprecate Microsoft — risiko jangka panjang); cocok untuk deployment enterprise/GPO |
| MSIX / Microsoft Store | **Tidak dibuat Tauri** | Tauri hanya menghasilkan EXE & MSI; untuk Store, daftarkan sebagai "EXE or MSI app" dengan offline WebView2 installer; MSIX perlu tooling eksternal (MSIX Packaging Tool/makeappx) |
| **Portable** | Tidak ada target bundler khusus | Bangun exe + resource, lalu ZIP. Tauri menyediakan `"app": { "appDirectoriesOverride": "./app-data" }` agar data tersimpan di samping exe (field baru — verifikasi di skema config versi Anda; hanya untuk build portable, karena folder exe harus writable). WebView2: set `webviewInstallMode: { "type": "skip" }` atau sediakan runtime fixed. |
| Autostart / single instance / tray | Plugin resmi | `tauri-plugin-single-instance` 2.5.5, `tauri-plugin-window-state` 2.5.1, `tauri-plugin-store` 2.5.1, `tauri-plugin-opener` 2.7.3, `tauri-plugin-dialog` 2.9.0, `tauri-plugin-log` 2.10.2 |

**Opsi WebView2 (`bundle.windows.webviewInstallMode`):**

| Mode | Butuh internet? | Tambahan ukuran installer | Kapan dipakai |
|---|---|---|---|
| `downloadBootstrapper` (default) | Ya | 0 MB | Default; Win10 1803+/Win11 umumnya sudah punya WebView2 |
| `embedBootstrapper` | Ya | ±1,8 MB | Kompatibilitas lebih baik (termasuk MSI di sistem lama) |
| `offlineInstaller` | Tidak | ±127 MB | Lingkungan offline/lab sekolah; syarat Microsoft Store |
| `fixedVersion` | Tidak | ±180 MB | Ingin mengunci versi WebView2 (menambah beban patch keamanan sendiri) |
| `skip` | — | 0 MB | Hanya portable/lingkungan terkelola; aplikasi gagal jalan tanpa runtime |

**Ukuran installer (estimasi):** Tauri base + frontend + core + PDFium ±8–20 MB; tanpa PDFium (hayro) lebih kecil; font bundled (3–5 keluarga, subset atau penuh) menambah ±1–5 MB. Wajib diukur di CI (`Get-Item` ukuran artefak).

**Checklist build komunitas:** `rust-toolchain.toml` (pin 1.101.0), Node 24 LTS atau 26 LTS + lockfile, README prasyarat (VS Build Tools "Desktop development with C++", WebView2 Runtime), `pnpm install && pnpm tauri dev`, `cargo xtask` atau skrip npm untuk `test`, `lint`, `bench`, `dist`; `CONTRIBUTING.md` dan `LICENSE` (MIT/Apache-2.0) sejak commit pertama.

### 9.2 Auto-update

- **Plugin:** `tauri-plugin-updater` 2.14.1 (Apache-2.0 OR MIT). Konfigurasi: `bundle.createUpdaterArtifacts: true`, `plugins.updater.pubkey`, `plugins.updater.endpoints` (HTTPS diwajibkan di produksi).
- **Kunci:** `tauri signer generate` membuat pasangan kunci; **private key hanya di GitHub Secrets** (`TAURI_SIGNING_PRIVATE_KEY`, opsional `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`); public key di `tauri.conf.json`. Kehilangan private key = tidak bisa mengirim update ke pengguna lama.
- **Artefak Windows:** `*-setup.exe` + `*-setup.exe.sig` (NSIS) atau `.msi` + `.msi.sig`. `tauri-action` (action-v1.0.1) membuat `latest.json` statis yang bisa ditaruh di GitHub Releases.
- **Perilaku Windows:** `installMode` updater: `passive` (default, progress bar kecil), `basicUi`, `quiet`; aplikasi otomatis keluar sebelum installer dijalankan (`on_before_exit` tersedia). NSIS per-user paling mulus untuk auto-update; MSI per-machine bisa memicu UAC.
- **Urutan rilis:** build bertanda tangan updater (`.sig`) → buat GitHub Release (draft) → unggah installer + `latest.json` → publikasikan. Update dicek saat startup (opsional) atau manual dari menu "Check for updates", dengan catatan rilis dari `notes`.
- **MSIX** tidak memakai plugin ini (update lewat App Installer/Store).

### 9.3 Code signing Windows — kondisi 2025/2026

**Fakta regulasi & SmartScreen:**
- Sejak 1 Juni 2023, kunci private sertifikat code signing OV/EV harus disimpan di HSM/token FIPS 140-2 Level 2 (atau cloud HSM seperti eSigner/SimplySign/Azure).
- CA/Browser Forum membatasi masa berlaku sertifikat code signing menjadi **±458 hari** untuk sertifikat yang diterbitkan sejak 1 Maret 2026 (SSL.com menyebut 458 hari; sumber lain 460 hari). Pembelian multi-tahun berarti reissue berkala, bukan satu sertifikat berlaku 3 tahun.
- **EV tidak lagi memberi bypass SmartScreen instan** (Microsoft menghapus perlakuan khusus EV pada 2024). OV maupun EV membangun reputasi lewat unduhan; sertifikat & publisher yang sama lintas rilis membantu reputasi. Smart App Control (Windows 11) memblokir aplikasi unsigned.
- File yang ditandatangani sebaiknya juga di-*timestamp* agar tetap valid setelah sertifikat kedaluwarsa.

| Opsi | Harga (terverifikasi Des 2026) | Syarat kunci | Cocok untuk CertiForge? |
|---|---|---|---|
| **SignPath Foundation** (OSS) | **Gratis** untuk proyek OSS yang disetujui | Sertifikat diterbitkan atas nama SignPath Foundation; build harus otomatis & terverifikasi dari repo; setiap rilis butuh persetujuan manual; lisensi OSI tanpa dual-licensing komersial; tanpa komponen proprietary; proyek sudah dirilis & punya reputasi; MFA; peran author/reviewer/approver; kebijakan code signing di homepage | **Jalur utama setelah rilis publik pertama** (mis. v1.0). Tidak bisa dipakai di hari pertama karena syarat "sudah dirilis & bereputasi" serta seleksi bersifat diskresi. Publisher yang tampil = SignPath Foundation. |
| **Certum Open Source Code Signing** | **€49** (Cloud/SimplySign, 1 thn); **€69** set kartu; €25 kode saja (jika sudah punya kartu). Standard Cloud dari €209; EV Cloud dari €379 | Sertifikat berlabel "Developer Open Source"; validasi identitas; cloud signing SimplySign; berlaku 1 tahun | **Paling murah & langsung** untuk individu di mana pun; cocok mulai v0.x. Verifikasi dukungan signing otomatis di CI (SimplySign) sebelum membeli |
| **Azure Artifact Signing** (dulu Azure Trusted Signing / Azure Code Signing) | **Basic $9.99/bln** (5.000 tanda tangan/bln, $0,005/lebih); **Premium $99.99/bln** (100.000) | Azure subscription berbayar (bukan free/trial/sponsored); Public Trust: organisasi di AS, Kanada, UE, Inggris, Australia, NZ, Jepang, Korea Selatan, Singapura, Swiss, Norwegia, Israel; **individu hanya AS/Kanada**; validasi identitas 1–30 hari kerja; tidak ada sertifikat EV | Murah & terintegrasi CI **jika** memenuhi syarat wilayah/entitas. Tauri mendukung via `signCommand` + `artifact-signing-cli` |
| **SSL.com** (IV / OV / EV + eSigner) | IV $129/th; OV $129/th; EV $349/th (turun hingga $149/th untuk 5 thn); eSigner cloud: Tier 1 IV/OV **$180/th** (240 signing); EV Tier 1 $900/th (120 signing) | eSigner cloud HSM atau token YubiKey; IV = individu tanpa badan usaha; EV = organisasi | Alternatif jelas jika butuh OV/EV berbayar tanpa Azure; eSigner Tier 1 cukup untuk rilis bulanan |
| Sertifikat OV/EV biasa + token | Bervariasi per CA | Token fisik merepotkan di CI | Hindari jika ingin rilis otomatis |

**Rekomendasi signing bertahap:**
1. **Pra-rilis (v0.x):** terbitkan unsigned atau gunakan Certum Open Source Cloud (€49) bila ingin menghilangkan "Unknown publisher" sejak awal. Dokumentasikan hash SHA-256 rilis.
2. **Rilis publik (v1.0+):** ajukan **SignPath Foundation** (gratis) setelah syarat terpenuhi; jika tidak diterima dan Anda organisasi di wilayah Azure → **Azure Artifact Signing Basic** ($9.99/bln); jika individu di luar AS/Kanada → lanjutkan **Certum**.
3. **SmartScreen:** signed file dari sertifikat baru tetap bisa memunculkan peringatan; kirim file ke Microsoft Security Intelligence untuk review, pertahankan publisher & sertifikat yang sama, dan kumpulkan volume unduhan. Jangan menjanjikan "tanpa peringatan sejak hari pertama" kepada pengguna.

### 9.4 Alur rilis yang disarankan (GitHub Actions)

```
push tag v* → windows-latest:
  checkout → setup node → pnpm install --frozen-lockfile → pnpm test (vitest/playwright renderer)
  → setup Rust 1.101.0 + cache → cargo nextest (core) → cargo deny/audit
  → pnpm tauri build (NSIS; updater artifacts; env TAURI_SIGNING_PRIVATE_KEY)
  → (opsional) signCommand ke Azure Artifact Signing / SignPath / signtool+Certum
  → tauri-action: buat GitHub Release + unggah *-setup.exe, *.sig, latest.json
```

---

## 10. CI/CD & QA

| Kebutuhan | Tool | Versi (30 Des 2026) | Lisensi | Catatan |
|---|---|---|---|---|
| CI | GitHub Actions `windows-latest` + `tauri-action` | action-v1.0.1 | MIT | Cache Cargo (`Swatinem/rust-cache`) & pnpm; job terpisah untuk PR (cepat) vs rilis (bundling + signing) |
| Test runner | **cargo-nextest** | 0.9.155 | MIT/Apache-2.0 | Jauh lebih cepat dari `cargo test`; profil `ci` dengan retry |
| Snapshot test | **insta** | 1.49.0 | MIT | Snapshot: output parser CSV/Excel, serialisasi model template, rencana layout (posisi glyph), error message; untuk PDF: rasterisasi halaman → bandingkan gambar dengan ambang toleransi (tulis helper diff piksel sendiri) |
| Benchmark | **criterion** | 0.8.2 | Apache-2.0 OR MIT | Benchmark: 1.000 dokumen 1 halaman (layout only, PDF only, raster bg), shaping 10.000 nama, ZIP 1.000 entri; simpan hasil di artifact CI, pasang budget regresi |
| Fuzzing | **cargo-fuzz** (libFuzzer) | 0.13.2 | MIT/Apache-2.0 | Target: deserialisasi template JSON, parser CSV/XLSX (calamine) terpotong, sanitizer nama file, builder payload QR; butuh nightly |
| Keamanan dependensi | **cargo-audit** + **cargo-deny** | 0.23.0 / 0.22.3 | MIT/Apache-2.0 | `cargo deny check licenses bans advisories sources`; allowlist: MIT, Apache-2.0, BSD-2/3-Clause, ISC, Zlib, Unicode-3.0, OFL-1.1 (untuk aset); tolak AGPL/GPL |
| Test frontend/editor | **Playwright** (`@playwright/test`) | 1.66.1 | Apache-2.0 | Uji drag/resize/rotate/snap, property panel, bind field, error state; mode browser dengan `invoke` di-mock |
| E2E aplikasi Tauri | **tauri-driver** 2.2.0 + **WebdriverIO `@wdio/tauri-service`** | tauri-driver 2.2.0 | MIT/Apache-2.0 | Windows: driver Edge WebDriver dikelola otomatis; provider `embedded` (plugin `tauri-plugin-wdio-webdriver`) atau `tauri-driver`; smoke test: buka template → impor CSV → generate 3 PDF → cek file |
| Stabilisasi WebView2 | Edge WebDriver | evergreen | — | `tauri-driver` di Windows memakai msedgedriver; jangan hardcode versi |
| Rilis CLI (opsional) | **cargo-dist** | 0.34.0 | MIT/Apache-2.0 | Hanya untuk `certiforge-cli`; untuk aplikasi Tauri tetap gunakan `tauri-action` |

**Matriks uji minimum sebelum rilis:**
- Unit: konversi mm/pt, format angka/tanggal (locale id-ID), sanitizer nama file, deteksi delimiter/encoding, builder QR (panjang ekstrem).
- Snapshot PDF: template → PDF → raster PDFium/hayro → bandingkan dengan golden PNG (toleransi kecil untuk anti-aliasing); uji font Latin extended, nama panjang (auto-fit), QR tanpa/dengan logo (decode rxing), background PDF.
- Fuzz smoke 60 detik di nightly CI (bukan blocker PR).
- Uji manual di Windows 11 bersih (tanpa WebView2 manual install), Windows 10 22H2, layar 125%/150% DPI, dan (jika memungkinkan) VM tanpa koneksi internet.
- Uji cetak fisik: A4, ukur dengan penggaris/pengukur; verifikasi QR dengan 2 ponsel berbeda.

---

## 11. Arsitektur yang Disarankan

### 11.1 Diagram komponen

```
┌───────────────────────────── Tauri 2 App (Windows) ─────────────────────────────┐
│  WebView2 — Svelte 5 + TS (Vite)            │  Rust: src-tauri (certiforge-app)  │
│  ├─ Editor stage SVG/DOM + Moveable          │  ├─ commands: get_preview,         │
│  ├─ Panel: properti, binding field, format   │  │   import_data, generate_batch, │
│  ├─ Tabel data & mapping kolom               │  │   cancel_job, open_folder      │
│  ├─ Preview bitmap PNG (dari core)           │  ├─ plugins: dialog, opener,       │
│  └─ Progress/error (Channel/event)           │  │   updater, log, single-instance│
│                                              │  └─ capabilities minimal (no fs!)  │
└───────────────▲──────────────────────────────┴───────────────┬────────────────────┘
                │ invoke(JSON kecil / path file)               │
┌───────────────┴──────────────────────────────────────────────▼────────────────────┐
│ certiforge-core — Rust murni, tanpa Tauri                                          │
│                                                                                    │
│  model/template.rs   ← JSON schema (mm×100), versi, validasi                       │
│  ingest/             ← csv 1.4 · calamine 0.41 · encoding_rs 0.8.44 · chardetng    │
│  format/             ← angka, tanggal, nama bulan id-ID, sanitizer nama file       │
│  layout/             ← binding {{field|filter}} → text (cosmic-text 0.19) + auto-fit│
│  qr/                 ← qrcode 0.15 → rect vektor; logo; rxing untuk verifikasi     │
│  pdf/                ← trait PdfBackend                                           │
│     ├─ KrillaBackend (0.8.2)  ← default                                           │
│     └─ TypstBackend  (0.15.1) ← alternatif (decision gate)                        │
│  preview/            ← PDF 1 halaman → pdfium-render 0.9.8 / hayro 0.10 → PNG      │
│  batch/              ← rayon 1.12, progress callback, cancel (AtomicBool)          │
│  zip/                ← zip 9.10.1 (ZipFileBuilder, ZIP64, deflate)                 │
└────────────────────────────────────────────────────────────────────────────────────┘
        ▲ dipakai juga oleh certiforge-cli (headless: generate, benchmark, CI)
```

### 11.2 Struktur repositori yang disarankan

```
certiforge/
├─ Cargo.toml                 # workspace: crates/*, resolver = "3"
├─ rust-toolchain.toml        # channel = "1.101.0" (atau versi pin saat mulai)
├─ crates/
│  ├─ certiforge-core/        # model, ingest, layout, pdf, qr, preview, batch, zip
│  ├─ certiforge-cli/         # certiforge generate --template t.json --data d.csv --out out/
│  └─ certiforge-app/         # src-tauri: main.rs, commands.rs, capabilities/
├─ src/                       # frontend Svelte 5 + TS (Vite)
│  ├─ lib/editor/             # stage, selection, handles, snapping, guides
│  ├─ lib/panels/             # properti, data mapping, ekspor
│  └─ lib/ipc.ts              # wrapper invoke + tipe bersama
├─ resources/fonts/           # Plus Jakarta Sans, Inter, Noto Sans + OFL.txt
├─ tests/fixtures/            # template contoh, CSV/XLSX (locale id), PDF latar
├─ benchmarks/                # criterion
└─ .github/workflows/         # ci.yml, release.yml, fuzz.yml (nightly)
```

### 11.3 Kontrak IPC (ringkas, disarankan)

| Command | Input | Output | Catatan |
|---|---|---|---|
| `get_preview` | `{ template, row_sample }` | `{ png_base64 \| path_png, warnings[] }` | Debounce di frontend; core menghasilkan PDF 1 halaman lalu rasterisasi ±150 DPI |
| `import_data` | `{ path, options? }` | `{ columns[{name, inferred_type, sample[]}], rows_preview[200], total_rows, warnings[] }` | Encoding/delimiter/tipe; path berasal dari dialog plugin |
| `parse_data` | `{ path, column_options }` | `{ rows[], errors[] }` atau `datasetId` | Untuk file besar, simpan hasil parse di state Rust (`AppState`), bukan dikirim bolak-balik |
| `generate_batch` | `{ template, dataset_id, output_dir, naming_pattern, create_zip }` | stream progress via Channel/event: `{ done, total, current_file, errors[] }`; akhir: `{ zip_path?, report_path }` | Jalankan di `tauri::async_runtime::spawn_blocking` + rayon; dukung `cancel_job` |
| `cancel_job` | `{ job_id }` | `{ ok }` | `AtomicBool` diperiksa per baris |
| `verify_qr` | `{ png_base64 }` | `{ decoded_texts[] }` | Opsional; gunakan rxing di core (bukan di frontend) |
| `get_app_info` | `{}` | `{ version, licenses[] }` | Dialog About + lisensi pihak ketiga |

**Aturan IPC:** jangan pernah mengirim PDF bytes atau ribuan baris tabel lewat IPC; kirim path file atau ringkasan. Frontend tidak diberi permission `fs`; semua baca/tulis lewat command Rust dengan validasi path (canonicalize, tolak di luar folder yang dipilih pengguna untuk output).

### 11.4 API terverifikasi (agar tidak mengarang)

- **krilla 0.8.2:** `Document::new()`; `doc.start_page_with(PageSettings::from_wh(w_pt, h_pt)?)`; `let mut surface = page.surface();`; `surface.draw_text(Point::from_xy(x, y), font.clone(), size, "teks", false, TextDirection::Auto)`; `surface.draw_glyphs(start, &glyphs, font, text, size, outlined)`; `surface.draw_path(&path)`; `surface.finish(); page.finish(); doc.finish()?` → `Vec<u8>`. `Font::new(data, 0)` / `Font::new_variable(data, 0, &[(Tag::from(...), 700.0)])` (tag via `Tag` 4-byte OpenType). `Image::from_png(data, interpolate)` / `from_jpeg` / `from_rgba8(data, w, h)`.
- **printpdf 0.14.0:** lihat §3.2.
- **Typst 0.15.1:** lihat §3.2.
- **pdfium-render 0.9.8:** `let pdfium = Pdfium::default();` (bind ke `pdfium.dll` di samping executable), `let doc = pdfium.load_pdf_from_file(path, None)?;`, `page.render_with_config(&PdfRenderConfig::new().set_target_width(2000))?.as_image()?`.
- **qrcode 0.15.0:** `QrCode::with_error_correction_level(data, EcLevel::H)?`, `code.to_colors()`, `code.width()`.
- **zip 9.10.1:** `ZipWriter::new(file)`, `SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)`, `ZipFileBuilder` → `PreparedZipFile` → `ZipWriter::add_prepared_file`.

---

## 12. Fase Implementasi & Estimasi Effort

Asumsi: **1 pengembang penuh waktu** (±30–35 jam/minggu), sudah familiar Rust + TypeScript dasar. Estimasi kasar; kalikan 1,5–2× bila sambil belajar.

| Fase | Isi | Estimasi | Gate / Output |
|---|---|---|---|
| **0. Spike teknis** | Prototipe 3 backend PDF (krilla+cosmic-text, Typst, printpdf) untuk 1 template × 1.000 baris; benchmark waktu, ukuran PDF, ukuran binary, kualitas font; uji pdfium vs hayro untuk PDF latar | 1 minggu | **Keputusan backend final** berbasis data; catat hasil di `docs/adr/0001-pdf-engine.md` |
| **1. Fondasi** | Workspace, model template + JSON schema + validasi, fixture, CI build/test, lisensi, README build | 1 minggu | `cargo nextest` hijau di CI; `certiforge-cli` mencetak 1 PDF |
| **2. Ingest data** | CSV/XLSX/ODS, BOM/encoding/delimiter, tipe kolom, format tanggal/angka id-ID, leading zero, tabel pratinjau | 1–1,5 minggu | Snapshot test parser; 20 fixture (termasuk `;` + desimal koma) |
| **3. Layout + PDF** | Text shaping/wrap/align/auto-fit, QR vektor + logo, gambar/SVG, background PDF, binding & filter, nama file | 2–3 minggu | 1.000 PDF dalam budget waktu; snapshot raster; QR ter-decode |
| **4. Editor visual** | Stage SVG + Moveable, panel properti, ruler/guides/snap, zoom mm, undo/redo, binding field, preview PDF bitmap | 2–3 minggu | Playwright test drag/resize + preview berubah |
| **5. Batch + ZIP** | rayon, progress, cancel, error report, ZIP64 + `ZipFileBuilder`, opsi folder | 0,5–1 minggu | Uji 1.000 baris dengan 10 baris error buatan |
| **6. Packaging + updater** | NSIS per-user, ikon, updater artifacts, `latest.json`, `tauri-action`, signing | 1 minggu | Instal di Windows bersih; update dari vX ke vX+1 berhasil |
| **7. Hardening & QA** | Fuzz, benchmark CI, audit/deny, E2E smoke, About/licenses, dokumentasi pengguna & kontributor, uji cetak | 1,5–2 minggu | Rilis v1.0-rc |

**Total:** ±**9–12 minggu** untuk MVP yang layak rilis oleh 1 pengembang; tambahan 2–4 minggu untuk auto-fit kompleks, i18n, aksesibilitas, dan proses signing/reputasi SmartScreen. Jika memilih jalur Typst, hemat ±1–2 minggu di layout tetapi tambah ±0,5–1 minggu untuk integrasi dunia Typst & codegen. Jika memilih Tauri + Svelte tanpa pengalaman sebelumnya, tambahkan waktu belajar.

---

## 13. Risiko Teknis & Mitigasi

| # | Risiko | Dampak | Kemungkinan | Mitigasi |
|---|---|---|---|---|
| 1 | **Preview berbeda dari PDF final** (font, wrap, posisi) | Tinggi (kepercayaan pengguna hilang) | Tinggi jika preview HTML terpisah | Preview = raster dari PDF asli (PDFium/hayro); atau satu engine Typst; CI snapshot raster; overlay editor hanya untuk interaksi |
| 2 | **WebView2 tidak tersedia/terkunci** (Win10 LTSC, Server, kebijakan IT, tanpa internet) | Tinggi (aplikasi tidak jalan) | Sedang | Default `downloadBootstrapper`; sediakan varian `offlineInstaller` untuk lingkungan offline; pesan error jelas; dokumentasikan; `embedBootstrapper` untuk kompatibilitas |
| 3 | **Font mesin pengguna berbeda / lisensi font** | Tinggi (layout bergeser, masalah hukum) | Sedang | Default font bundled OFL; font sistem opt-in + disimpan/diperingatkan; jangan embed font proprietary tanpa izin; dialog About memuat lisensi |
| 4 | **Presisi mm meleset saat cetak** (pembulatan, scaling printer) | Tinggi | Sedang | Model integer mm×100; MediaBox/TrimBox eksplisit; uji cetak fisik; dokumentasikan "Actual size / 100%"; hindari fitur yang memaksa scaling |
| 5 | **Performa 1.000 PDF** tidak memenuhi harapan | Sedang | Sedang | Spike Fase 0 dengan dataset nyata; cache font/background; hindari re-encode JPEG; rayon; streaming ZIP; budget benchmark di CI |
| 6 | **QR berlogo gagal dipindai** | Sedang | Sedang | ECC H; quiet zone 4 modul; logo ≤ 20–25% area & tidak menutupi finder pattern; uji decode otomatis (rxing) di CI; opsi matikan logo |
| 7 | **PDF latar kompleks gagal/berubah saat dirasterisasi** | Sedang | Sedang | PDFium (mesin Chrome) sebagai default; fallback hayro; tangani PDF terenkripsi; tampilkan peringatan bila memori/waktu render besar; 300 DPI + pratinjau |
| 8 | **Crate 0.x berubah antar versi** (krilla 0.8, cosmic-text 0.19, parley 0.14, pdfium-render 0.9, typst 0.15, zip 9) | Sedang (waktu perbaikan) | Tinggi | Pin versi minor/exact di Cargo.lock; bungkus di balik adapter (`PdfBackend`, `TextLayout`); jadwalkan upgrade berkala; baca changelog sebelum update |
| 9 | **Lisensi dependensi tak terduga** (GPL/AGPL tertarik crate lain) | Tinggi (hukum) | Rendah–sedang | `cargo-deny` allowlist di CI sejak hari pertama; hindari MuPDF/Poppler/harfbuzz C; audit lisensi aset font |
| 10 | **SmartScreen/antivirus memblokir** | Sedang | Tinggi di awal | Signing sejak rilis publik (SignPath/Certum/Azure); publisher konsisten; submit ke Microsoft; dokumentasi hash SHA-256; jangan janjikan instan |
| 11 | **Kebocoran/kunci updater hilang atau disalahgunakan** | Tinggi | Rendah | Private key hanya di CI secrets/HSM; rotasi kunci lewat `pubkey` runtime (UpdaterBuilder) bila perlu; review workflow rilis |
| 12 | **Supply chain / akses file berbahaya** | Tinggi | Rendah | Tidak mengekspos `fs` ke webview; validasi path output; sanitasi nama file; fuzz parser; `cargo-audit`; minimalkan plugin |
| 13 | **Ukuran/build membengkak** (PDFium DLL, font, Typst) | Sedang | Sedang | Ukur di CI; font subset/beberapa keluarga; pertimbangkan hayro untuk drop DLL; jangan pakai Noto CJK default |
| 14 | **Kebutuhan CMYK/PDF-X dari percetakan** | Sedang | Sedang | Klarifikasi di awal; default RGB sRGB; jika wajib PDF/X, evaluasi `printpdf` (PDF/X‑1a:2001) sebelum memilih krilla |
| 15 | **Excel dates/angka ambigu (locale, 1900/1904, leading zero)** | Sedang | Tinggi | Inferensi + override per kolom; pratinjau hasil; dokumentasikan; kolom kode default teks |

---

## 14. Daftar Crate & Tool Utama (versi, lisensi, dokumentasi)

### 14.1 Rust — inti & PDF

| Crate | Versi | Lisensi | Docs / Repo |
|---|---|---|---|
| krilla | 0.8.2 | MIT OR Apache-2.0 | https://docs.rs/krilla/0.8.2/krilla/ · https://github.com/LaurenzV/krilla |
| krilla-svg | 0.8.1 | MIT OR Apache-2.0 | https://docs.rs/krilla-svg/0.8.1/krilla_svg/ |
| typst | 0.15.1 | Apache-2.0 | https://docs.rs/typst/0.15.1/typst/ · https://github.com/typst/typst |
| typst-pdf / typst-render / typst-svg / typst-kit | 0.15.1 | Apache-2.0 | https://docs.rs/typst-pdf/0.15.1/typst_pdf/ |
| printpdf | 0.14.0 | MIT AND BSD-3-Clause | https://docs.rs/printpdf/0.14.0/printpdf/ · https://github.com/fschutt/printpdf |
| lopdf | 0.48.0 | MIT | https://docs.rs/lopdf/0.48.0/lopdf/ |
| pdf-writer | 0.16.0 | MIT OR Apache-2.0 | https://docs.rs/pdf-writer/0.16.0/pdf_writer/ |
| oxidize-pdf | 5.11.0 | MIT | https://docs.rs/oxidize-pdf/5.11.0/oxidize_pdf/ |
| pdfium-render | 0.9.8 | MIT OR Apache-2.0 | https://docs.rs/pdfium-render/0.9.8/pdfium_render/ · https://github.com/ajrcarey/pdfium-render |
| PDFium binaries (bblanchon) | chromium/8244 (29 Des 2026) | BSD-3-Clause (PDFium) | https://github.com/bblanchon/pdfium-binaries |
| hayro | 0.10.0 | Apache-2.0 OR MIT | https://docs.rs/hayro/0.10.0/hayro/ · https://github.com/LaurenzV/hayro |
| mupdf (hindari) | 0.8.0 | AGPL-3.0 | https://docs.rs/mupdf/0.8.0/mupdf/ |
| svg2pdf | 0.13.0 | MIT OR Apache-2.0 | https://docs.rs/svg2pdf/0.13.0/svg2pdf/ |

### 14.2 Rust — teks, font, gambar, data, QR, ZIP

| Crate | Versi | Lisensi | Docs / Repo |
|---|---|---|---|
| cosmic-text | 0.19.0 | MIT OR Apache-2.0 | https://docs.rs/cosmic-text/0.19.0/cosmic_text/ · https://github.com/pop-os/cosmic-text |
| parley | 0.14.0 | Apache-2.0 OR MIT | https://docs.rs/parley/0.14.0/parley/ · https://github.com/linebender/parley |
| fontdb | 0.24.0 | MIT | https://docs.rs/fontdb/0.24.0/fontdb/ |
| skrifa | 0.50.0 | MIT OR Apache-2.0 | https://docs.rs/skrifa/0.50.0/skrifa/ |
| subsetter | 0.2.6 | MIT OR Apache-2.0 | https://docs.rs/subsetter/0.2.6/subsetter/ |
| rustybuzz | 0.20.1 | MIT | https://docs.rs/rustybuzz/0.20.1/rustybuzz/ |
| ttf-parser (hindari untuk kode baru) | 0.25.1 | MIT OR Apache-2.0 | https://docs.rs/ttf-parser/0.25.1/ttf_parser/ |
| image | 0.25.10 | MIT OR Apache-2.0 | https://docs.rs/image/0.25.10/image/ |
| resvg / usvg | 0.51.0 | Apache-2.0 OR MIT | https://docs.rs/resvg/0.51.0/resvg/ · https://docs.rs/usvg/0.51.0/usvg/ |
| tiny-skia | 0.12.0 | BSD-3-Clause | https://docs.rs/tiny-skia/0.12.0/tiny_skia/ |
| calamine | 0.41.0 | MIT | https://docs.rs/calamine/0.41.0/calamine/ · https://github.com/tafia/calamine |
| csv | 1.4.0 | Unlicense/MIT | https://docs.rs/csv/1.4.0/csv/ |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | https://docs.rs/encoding_rs/0.8.44/encoding_rs/ |
| encoding_rs_io | 0.1.8 | MIT OR Apache-2.0 | https://docs.rs/encoding_rs_io/0.1.8/encoding_rs_io/ |
| chardetng | 1.0.0 | Apache-2.0 OR MIT | https://docs.rs/chardetng/1.0.0/chardetng/ |
| qrcode | 0.15.0 | MIT OR Apache-2.0 | https://docs.rs/qrcode/0.15.0/qrcode/ · https://github.com/kennytm/qrcode-rust |
| fast_qr | 0.15.0 | MIT | https://docs.rs/fast_qr/0.15.0/fast_qr/ · https://github.com/erwanvivien/fast_qr |
| rxing | 0.9.4 | Apache-2.0 | https://docs.rs/rxing/0.9.4/rxing/ · https://github.com/rxing-core/rxing |
| zip | 9.10.1 | MIT | https://docs.rs/zip/9.10.1/zip/ · https://github.com/zip-rs/zip2 |
| chrono | 0.4.46 | MIT OR Apache-2.0 | https://docs.rs/chrono/0.4.46/chrono/ |
| rayon | 1.12.0 | MIT OR Apache-2.0 | https://docs.rs/rayon/1.12.0/rayon/ |
| serde / serde_json | 1.0.230 / 1.0.157 | MIT OR Apache-2.0 | https://docs.rs/serde/1.0.230/serde/ |
| thiserror / anyhow | 2.0.27 / 1.0.105 | MIT OR Apache-2.0 | https://docs.rs/thiserror/2.0.27/thiserror/ |
| tracing | 0.1.45 | MIT | https://docs.rs/tracing/0.1.45/tracing/ |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | https://docs.rs/tempfile/3.27.0/tempfile/ |
| tokio | 1.55.1 | MIT | https://docs.rs/tokio/1.55.1/tokio/ |

### 14.3 Tauri, frontend, dan tooling

| Tool | Versi | Lisensi | Docs / Repo |
|---|---|---|---|
| tauri / tauri-build / tauri-cli | 2.13.1 / 2.8.1 / 2.13.1 | Apache-2.0 OR MIT | https://v2.tauri.app/ · https://docs.rs/tauri/2.13.1/tauri/ |
| @tauri-apps/api | 2.13.0 | Apache-2.0 OR MIT | https://www.npmjs.com/package/@tauri-apps/api |
| tauri-plugin-updater | 2.14.1 | Apache-2.0 OR MIT | https://v2.tauri.app/plugin/updater/ |
| tauri-plugin-dialog / fs / opener | 2.9.0 / 2.8.0 / 2.7.3 | Apache-2.0 OR MIT | https://v2.tauri.app/plugin/ |
| tauri-plugin-single-instance / window-state / store / log | 2.5.5 / 2.5.1 / 2.5.1 / 2.10.2 | Apache-2.0 OR MIT | https://v2.tauri.app/plugin/ |
| tauri-action | action-v1.0.1 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri-action |
| tauri-driver | 2.2.0 | Apache-2.0 OR MIT | https://v2.tauri.app/develop/tests/webdriver/ |
| svelte / vite / typescript | 5.64.0 / 8.4.6 / 7.1.2 | MIT / MIT / Apache-2.0 | https://svelte.dev/docs · https://vite.dev/ |
| moveable | 0.53.0 | MIT | https://daybrush.com/moveable/ |
| konva / fabric | 10.14.0 / 7.4.0 | MIT / MIT | https://konvajs.org/docs/ · https://fabricjs.com/docs |
| playwright / @playwright/test | 1.66.1 | Apache-2.0 | https://playwright.dev/docs/intro |
| cargo-nextest | 0.9.155 | MIT OR Apache-2.0 | https://nexte.st/ |
| insta | 1.49.0 | MIT | https://insta.rs/ |
| criterion | 0.8.2 | Apache-2.0 OR MIT | https://docs.rs/criterion/0.8.2/criterion/ |
| cargo-fuzz | 0.13.2 | MIT OR Apache-2.0 | https://github.com/rust-fuzz/cargo-fuzz |
| cargo-audit / cargo-deny | 0.23.0 / 0.22.3 | MIT OR Apache-2.0 | https://github.com/rustsec/rustsec · https://embarkstudios.github.io/cargo-deny/ |
| cargo-dist | 0.34.0 | MIT OR Apache-2.0 | https://axodotdev.github.io/cargo-dist/ |
| Rust | 1.101.0 (24 Des 2026) | MIT OR Apache-2.0 | https://releases.rs/ |
| Node.js | 24 LTS (24.24.0) atau 26 LTS (26.15.1) | MIT | https://nodejs.org/en/about/previous-releases |

### 14.4 Alternatif non-Rust (referensi versi)

| Tool | Versi (30 Des 2026) | Lisensi | Docs |
|---|---|---|---|
| Electron | 45.8.3 | MIT | https://www.electronjs.org/docs/latest/ |
| Flutter | 3.50.4 (21 Des 2026) | BSD-3-Clause | https://docs.flutter.dev/ |
| .NET | 10.0.16 LTS (dukungan s.d. Nov 2028) / 11.0.1 STS | MIT | https://dotnet.microsoft.com/ |
| Avalonia | 12.2.2 | MIT | https://docs.avaloniaui.net/ |
| Windows App SDK (WinUI 3) | 2.7.2 | MIT (repo) | https://learn.microsoft.com/windows/apps/winui/winui3/ |
| QuestPDF (jika .NET) | 2026.9.2 | Community MIT (ambang pendapatan) / Professional | https://www.questpdf.com/license/ |
| PDFsharp (jika .NET) | 6.5.1 (stabil) | MIT | https://docs.pdfsharp.net/ |
| egui / eframe | 0.38.1 | MIT OR Apache-2.0 | https://docs.rs/egui/0.38.1/egui/ |
| iced | 0.14.0 | MIT | https://docs.rs/iced/0.14.0/iced/ |
| Slint | 1.19.1 | GPL-3.0-only OR Royalty-free 2.0 OR komersial | https://slint.dev/ |
| GPUI | 0.3.0 | Apache-2.0 | https://docs.rs/gpui/0.3.0/gpui/ |
| Dioxus | 0.7.10 | MIT OR Apache-2.0 | https://docs.rs/dioxus/0.7.10/dioxus/ |

### 14.5 Font OSS yang disarankan

| Font | Lisensi | Sumber |
|---|---|---|
| Plus Jakarta Sans | SIL OFL 1.1 | https://tokotype.github.io/plusjakartasans/ |
| Inter | SIL OFL 1.1 | https://rsms.me/inter/ |
| Noto Sans / Noto Sans Arabic | SIL OFL 1.1 | https://fonts.google.com/noto |
| Source Serif 4 / Playfair Display | SIL OFL 1.1 | https://fonts.google.com/ |

---

## 15. Ketidakpastian & Hal yang Harus Diverifikasi Ulang

1. **Kecepatan nyata 500–1.000 halaman** untuk ketiga kandidat engine pada mesin target (4–8 core, SSD) belum diukur di sini. Angka "cepat" bersifat kualitatif. Lakukan spike Fase 0 dengan template nyata (nama panjang, QR berlogo, background 300 DPI) dan catat: ms/dokumen, ukuran PDF, RSS puncak, ukuran binary.
2. **Mapping `cosmic-text::LayoutGlyph` → `krilla::text::KrillaGlyph`** (glyph id, offset/advance ternormalisasi, `text_range`, `location` untuk variable font) belum diuji end-to-end; jika bermasalah, fallback: `rustybuzz` + `unicode-bidi` + `unicode-linebreak`, atau pindah ke Typst. Sebagai alternatif, `typst-pdf` 0.15 memakai `krilla` dengan `rustybuzz` (fitur opsional) di dalamnya.
3. **Ukuran binary & waktu build Typst** (typst + typst-pdf + assets) hanya perkiraan; ukur `cargo build --release` dan ukuran installer sebelum memilih Jalur B.
4. **Dukungan penuh krilla untuk semua kasus**: PDF/A & PDF/UA sudah diklaim README, tetapi uji dengan veraPDF/validator untuk template Anda; `BleedBox` tidak terlihat di daftar method `PageSettings` yang diperiksa (ada `with_media_box`, `with_crop_box`, `with_trim_box`) — verifikasi bila bleed box diperlukan.
5. **hayro 0.10.0** belum mendukung isolated/knockout transparency groups; uji dengan PDF latar nyata pengguna sebelum menjadikannya satu-satunya renderer. PDFium tetap default untuk impor PDF.
6. **Harga & ketersediaan code signing** dapat berubah: Certum (€49/€69/€25) dari halaman toko Des 2026; Azure Artifact Signing ($9.99/$99.99) dan daftar 12 negara/wilayah dari halaman Microsoft & ringkasan pihak ketiga Nov 2026; SSL.com dari halaman produk (Mei 2026) & eSigner (Nov 2026). Persyaratan identitas Azure untuk individu/wilayah dan apakah ada kebijakan tambahan harus dikonfirmasi saat mendaftar.
7. **Slint Royalty-free 2.0** mewajibkan atribusi (widget `AboutSlint` atau badge publik) dan bukan lisensi OSI; jangan mendeskripsikannya sebagai MIT/Apache.
8. **Nama field Tauri** seperti `app.appDirectoriesOverride` dan `bundle.windows.nsis.installMode` diambil dari sumber `config.rs`/dokumentasi Des 2026; periksa ulang di skema `tauri.conf.json` untuk versi CLI yang dipakai.
9. **Flutter/Electron/.NET** hanya dibahas sebagai pembanding arsitektur; klaim ukuran/RAM untuk mereka adalah perkiraan indikatif, bukan benchmark.
10. **API crate 0.x** (krilla, cosmic-text, parley, pdfium-render, typst, zip 9) dapat berubah pada rilis minor berikutnya; selalu baca changelog dan pin versi.

---

## 16. Referensi Utama

- Tauri 2 — Windows Installer (WebView2 modes, NSIS, WiX): https://v2.tauri.app/distribute/windows-installer/
- Tauri 2 — Updater: https://v2.tauri.app/plugin/updater/
- Tauri 2 — Windows Code Signing (OV, Azure Key Vault, Azure Artifact Signing): https://v2.tauri.app/distribute/sign/windows/
- Tauri 2 — Microsoft Store (hanya EXE/MSI): https://v2.tauri.app/distribute/microsoft-store/
- Tauri 2 — Prerequisites: https://v2.tauri.app/start/prerequisites/
- Tauri 2 — WebDriver testing: https://v2.tauri.app/develop/tests/webdriver/
- Tauri config sumber (`appDirectoriesOverride`): https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-utils/src/config.rs
- krilla docs & README: https://docs.rs/krilla/0.8.2/krilla/ · https://github.com/LaurenzV/krilla
- krilla `Font` (`new_variable`), `KrillaGlyph`, `Surface`, `PageSettings`: https://docs.rs/krilla/0.8.2/krilla/text/struct.Font.html · https://docs.rs/krilla/0.8.2/krilla/text/struct.KrillaGlyph.html · https://docs.rs/krilla/0.8.2/krilla/surface/struct.Surface.html · https://docs.rs/krilla/0.8.2/krilla/page/struct.PageSettings.html
- Typst 0.15.0 release notes (variable fonts, multiple standards): https://github.com/typst/typst/releases/tag/v0.15.0 · changelog: https://typst.app/docs/changelog/0.15.0/
- Typst CLI compile source (API `typst::compile`, `typst_pdf::pdf`): https://github.com/typst/typst/blob/main/crates/typst-cli/src/compile.rs
- printpdf docs & README: https://docs.rs/printpdf/0.14.0/printpdf/ · https://github.com/fschutt/printpdf
- oxidize-pdf README (tanpa rasterisasi): https://github.com/bzsanti/oxidizePdf
- hayro docs: https://docs.rs/hayro/0.10.0/hayro/ · https://github.com/LaurenzV/hayro
- pdfium-render docs: https://docs.rs/pdfium-render/0.9.8/pdfium_render/ · binaries: https://github.com/bblanchon/pdfium-binaries
- calamine README: https://github.com/tafia/calamine
- qrcode-rust: https://github.com/kennytm/qrcode-rust · fast_qr: https://github.com/erwanvivien/fast_qr · rxing: https://github.com/rxing-core/rxing
- zip (zip2) README: https://github.com/zip-rs/zip2
- Microsoft — Code signing options for Windows app developers: https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options
- Microsoft — Artifact Signing quickstart: https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart · FAQ: https://learn.microsoft.com/en-us/azure/artifact-signing/faq · Harga: https://azure.microsoft.com/en-us/pricing/details/artifact-signing/
- Microsoft — SmartScreen reputation: https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation
- SignPath Foundation — syarat OSS: https://signpath.org/terms.html · https://signpath.org/
- Certum — Code Signing: https://www.certum.eu/en/code-signing-certificates/ · Toko: https://shop.certum.eu/code-signing.html
- SSL.com — Code Signing: https://www.ssl.com/products/software-integrity/code-signing/ · eSigner pricing: https://www.ssl.com/guide/esigner-pricing-for-code-signing/
- GitHub Releases dipakai untuk verifikasi versi: tauri-apps/tauri, typst/typst, LaurenzV/krilla, fschutt/printpdf, tafia/calamine, zip-rs/zip2, bblanchon/pdfium-binaries, rust-lang/rust, AvaloniaUI/Avalonia, microsoft/WindowsAppSDK.
- endoflife.date API (Electron, .NET, Node.js) & Flutter releases JSON: https://endoflife.date/electron · https://endoflife.date/dotnet · https://endoflife.date/nodejs · https://storage.googleapis.com/flutter_infra_release/releases/releases_windows.json
