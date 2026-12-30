# CertiForge MVP (v1.0) Implementation Plan

> **Status (30 Des 2026): rencana final yang disetujui pengguna — tahap proyek berhenti di perencanaan; belum ada eksekusi/kode.** Nama produk final: **CertiForge** (konflik nama diketahui; lihat spec §4.4). Inisialisasi repo git/GitHub dan pemilihan metode eksekusi diurus pengguna sendiri (lihat *Execution Handoff* di akhir dokumen).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Jangan mulai Task 1 sebelum pengguna secara eksplisit meminta eksekusi.

**Goal:** Membangun CertiForge v1.0 — aplikasi desktop Windows open-source (Tauri 2 + Svelte 5 + core Rust) yang mengubah 1 template gambar/PDF + data CSV/Excel menjadi ratusan PDF siap cetak (1 PDF per baris + ZIP) secara offline.

**Architecture:** Semua logika dokumen (model template, ingest data, format Indonesia, penamaan file, layout teks/QR/gambar, tulis PDF, rasterisasi pratinjau, batch, paket proyek) berada di library Rust murni `certiforge-core` tanpa Tauri, sehingga bisa diuji lewat `cargo nextest` dan dipakai CLI headless. Aplikasi Tauri hanya lapisan IPC tipis + frontend Svelte 5; pratinjau editor selalu dirender dari PDF asli (satu mesin tata letak) dan aset berat disimpan di state Rust, bukan dikirim bolak-balik lewat IPC.

**Tech Stack:** Rust (toolchain dipin `1.101.0`, MSRV 1.96), `certiforge-core` / `certiforge-cli` / `certiforge-app`, krilla 0.8.2 + cosmic-text 0.19, pdfium-render 0.9.8 + PDFium `chromium/8244`, calamine 0.41 + csv 1.4 + encoding_rs 0.8 + chardetng 1.0, qrcode 0.15 (+ rxing 0.9.4 untuk uji), zip 9.10.1, rayon 1, Tauri 2.13.1, Svelte 5 + TypeScript + Vite 8 + Moveable 0.53, Vitest, Playwright, cargo-nextest/insta/criterion/cargo-fuzz/cargo-audit/cargo-deny, NSIS per-user, tauri-plugin-updater (minisign).

**Spec:** `docs/superpowers/specs/2026-12-30-certiforge-design.md` (dibaca bersama laporan `reports/Generator sertifikat batch open source.md`). `BRIEF.md` adalah ringkasan satu pintu tanpa batasan tambahan. Tahapan rilis berversi (pra-rilis → stabil) yang memetakan output task ke tag & gate ada di `docs/superpowers/plans/2026-12-30-certiforge-release-roadmap.md`.

## Global Constraints

- Platform: Windows 10 1803+ / 11 x64 (WebView2); Tauri 2 stable (bukan 3 alpha). Kode inti tidak boleh bergantung pada Windows.
- Lisensi dependensi: MIT / Apache-2.0 / BSD / ISC / Zlib / OFL saja; **GPL/AGPL dilarang** (MuPDF, Poppler). `cargo-deny` menegakkan allowlist ini di CI.
- Satuan internal integer: `Mm100` (1/100 mm) dan `Pt100` (1/100 pt); konversi pt hanya di backend PDF. Toleransi fidelitas: ≤ 0,2 mm satu baris, ≤ 0,5 mm multi-baris.
- Kertas default **F4/Folio 215×330 mm**; preset A3, A4, A5, A6, Letter, Legal, F4, Kustom.
- Frontend **tanpa izin `fs`**; semua path output berasal dari dialog dan di-canonicalize di Rust. Gambar pengguna v1 hanya PNG/JPEG (cek magic bytes). Tanpa konten remote di webview.
- Tanpa telemetry, tanpa akun, tanpa unggah data. Satu-satunya koneksi jaringan: cek pembaruan (default manual).
- Bahasa Indonesia default + Inggris; semua string UI lewat `t('key')` di `src/lib/i18n/`. Glosarium tetap: *Tata Letak, Bidang, Kolom Data, Data Peserta, Pratinjau, Ekspor, Folder Tujuan, Penamaan Berkas, Jeda, Batalkan, Urungkan, Coba Lagi*.
- Nama produk final `certiforge` (keputusan pengguna 30 Des 2026; konflik nama diketahui — lihat spec §4.4): crate `certiforge-core`, `certiforge-cli`, `certiforge-app`; identifier `id.certiforge.app`; env var `CERTIFORGE_*`. Jangan mengganti nama ini tanpa keputusan baru dari pengguna.
- Semua command Rust mengembalikan `Result<T, CoreError>` dengan `CoreError { code: Code, message: String }`; `message` diagnostik (Inggris), UI memetakan `code` ke copy ID/EN.
- Batas default di `crates/certiforge-core/src/limits.rs`: 50.000 baris, 200 kolom, 100 MB file data, 1 MB/baris, 20 MB gambar, 40 MP, 50 MB PDF, sisi halaman ≤ 600 mm, ZIP 500 entri / 200 MB total / 50 MB per entri, nama berkas 120 karakter.
- Commit Conventional Commits; tiap task berakhir dengan commit yang `fmt`/`clippy`/test-nya hijau. Repositori git di-`git init` oleh pengguna sebelum Task 1 (bukan oleh pelaksana rencana).

## Review Focus

Lima kelas input paling mungkin menyakiti pengguna nyata; masing-masing punya test di task pemiliknya:

1. **Nama sangat panjang / campuran skrip** (gelar, diakritik, emoji, tanpa spasi) → tidak boleh terpotong diam-diam: mengecil sampai `minFontSize`, lalu elipsis + issue `TextOverflow` (Task 9, 11, 15).
2. **CSV/Excel "kotor"** (delimiter `;`, desimal koma, Windows-1252/UTF-16, baris kosong, sel gabungan, angka 15+ digit, nol di depan) → terbaca benar atau gagal dengan issue jelas (Task 7, 8).
3. **Nama berkas output ekstrem** (nama cadangan Windows, `<>:"/\|?*`, titik/spasi akhir, 120 karakter di folder dalam/MAX_PATH, bentrok case-insensitive) → selalu tertulis atau error jelas; tidak pernah keluar folder (Task 5, 16, 28).
4. **Berkas tidak tepercaya** (gambar/PDF rusak, terenkripsi, raksasa, ekstensi palsu, `.xlsm`) → ditolak dengan `Code` yang benar tanpa panic/OOM (Task 7, 8, 11, 14).
5. **`.ckproj` dari orang lain** (entri `../`, path absolut, symlink, zip bomb, `schemaVersion` lebih baru) → ditolak sebelum ada data ditulis (Task 6).

## Peta Milestone

| Milestone | Task | Estimasi |
|---|---|---|
| M0 — Spike & keputusan backend PDF | 1–2 | 1 minggu |
| M1 — Fondasi inti | 3–6 | 1 minggu |
| M2 — Ingest data | 7–8 | 1–1,5 minggu |
| M3 — Layout, PDF, pratinjau, batch, CLI | 9–17 | 3–3,5 minggu |
| M4/M5 — Aplikasi Tauri, editor, wizard | 18–26 | 4–5 minggu |
| M6 — Packaging, updater, rilis | 27 | 1 minggu |
| M7 — Hardening & go-live | 28–29 | 1,5–2 minggu |

Total ± 9–12 minggu untuk 1 pengembang penuh waktu. Jalur B (Typst) di ADR 0001 mengganti isi Task 13 tanpa mengubah trait/test.

---

## M0 — Spike & Keputusan

### Task 1: Workspace Rust, toolchain, dan CI baseline

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `.editorconfig`, `rustfmt.toml`, `deny.toml`, `crates/certiforge-core/Cargo.toml`, `crates/certiforge-core/src/lib.rs`, `crates/certiforge-core/tests/smoke.rs`, `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: —
- Produces: workspace root (resolver 3, exclude `crates/pdf-spike`); `certiforge_core::VERSION: &str`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/smoke.rs`

```rust
#[test]
fn version_is_exposed() {
    assert_eq!(certiforge_core::VERSION, env!("CARGO_PKG_VERSION"));
    assert!(!certiforge_core::VERSION.is_empty());
}
```

- [ ] **Step 2: Jalankan, pastikan gagal**

Run: `cargo nextest run -p certiforge-core --test smoke`
Expected: FAIL — package `certiforge-core` belum ada.

- [ ] **Step 3: Implementasi** — `git init -b main`; root `Cargo.toml` (`[workspace] resolver = "3"`, `members = ["crates/certiforge-core"]`, `exclude = ["crates/pdf-spike"]`, `[workspace.package] version = "0.1.0"`, `edition = "2024"`, `license = "MIT OR Apache-2.0"`); `rust-toolchain.toml` channel `1.101.0` + rustfmt/clippy; core `Cargo.toml` mewarisi workspace + `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`; `src/lib.rs` hanya `pub const VERSION: &str = env!("CARGO_PKG_VERSION");`. `deny.toml`: allowlist lisensi (MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, OFL-1.1, Unicode-3.0, CDLA-Permissive-2.0), bans GPL/AGPL, `wildcards = "deny"`, `unknown-registry = "deny"`. `.github/workflows/ci.yml`: `permissions: contents: read`, trigger `pull_request` + `push: [main]`, job `check` di `windows-latest`: checkout, toolchain dari file, `taiki-e/install-action` untuk nextest + cargo-deny + cargo-audit, lalu `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace`, `cargo deny check`, `cargo audit`. **Semua Action di-pin ke full commit SHA** — resolve via `gh api repos/<owner>/<repo>/commits/<tag> --jq .sha` sebelum ditulis.

- [ ] **Step 4: Verifikasi**

Run: `cargo nextest run -p certiforge-core --test smoke` → PASS. `cargo fmt --check` dan `cargo clippy --workspace --all-targets -- -D warnings` → tanpa output error.

- [ ] **Step 5: Commit** — `git add -A && git commit -m "chore: scaffold cargo workspace and ci baseline"`

---

### Task 2: Spike backend PDF + ADR 0001 (decision gate)

**Files:**
- Create: `crates/pdf-spike/Cargo.toml`, `crates/pdf-spike/src/lib.rs`, `crates/pdf-spike/src/main.rs`, `crates/pdf-spike/tests/contract.rs`, `docs/adr/0001-pdf-engine.md`
- Deps (spike): `krilla = "=0.8.2"`, `typst = "=0.15.1"`, `typst-pdf = "=0.15.1"`, `typst-render = "=0.15.1"`, `printpdf = "=0.14.0"` di belakang feature `krilla` / `typst` / `printpdf` (default `["krilla"]`); `image = "0.25"`, `qrcode = "0.15"`, `serde_json`, `sysinfo`; dev `lopdf`.

**Interfaces:**
- Consumes: —
- Produces: keputusan engine di `docs/adr/0001-pdf-engine.md`; kontrak yang ditiru `PdfBackend` (Task 13): halaman berurutan dari iterator, koordinat mm→pt, output `%PDF-`; library spike `enabled_backends() -> Vec<&'static str>`, `render_sample(backend: &str, index: u32) -> Result<Vec<u8>, String>`, `run_bench(backend: &str, pages: u32) -> BenchRow` (`BenchRow { backend, pages, ms_per_doc, pdf_bytes, peak_rss_mb }`).

- [ ] **Step 1: Tulis test gagal** — `crates/pdf-spike/tests/contract.rs`

```rust
#[test]
fn each_enabled_backend_writes_f4_pdf() {
    for backend in pdf_spike::enabled_backends() {
        let pdf = pdf_spike::render_sample(backend, 0).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let doc = lopdf::Document::load_mem(&pdf).unwrap();
        let page_id = *doc.get_pages().values().next().unwrap();
        let media = doc.get_dictionary(page_id).unwrap().get(b"MediaBox").unwrap().as_array().unwrap();
        let x1: f32 = media[2].as_float().unwrap();
        let y1: f32 = media[3].as_float().unwrap();
        assert!((x1 - 609.4488).abs() < 0.05, "{backend} width {x1}");
        assert!((y1 - 935.4331).abs() < 0.05, "{backend} height {y1}");
    }
}
```

- [ ] **Step 2: Jalankan, pastikan gagal**

Run: `cargo test --manifest-path crates/pdf-spike/Cargo.toml --features krilla`
Expected: FAIL — crate spike belum ada.

- [ ] **Step 3: Implementasi** — Lib spike merender halaman F4 (215×330 mm) berisi: latar JPEG yang dibuat runtime dengan `image` (gradien 1200×800, disimpan ke `target/spike-bg.jpg`), nama panjang `"Raden Ajeng Kusumawardhani Puspitasari, S.H., M.H."` di kotak 150×22 mm yang mengecil otomatis, nomor `"No. 0001/2026"`, dan QR `https://contoh.ac.id/verify/0001` 28×28 mm sebagai vektor. `main.rs` (clap): `--pages N --out <csv>` menjalankan `run_bench` untuk semua backend yang feature-nya aktif, print progres, dan menulis CSV `backend,pages,ms_per_doc,pdf_bytes,peak_rss_mb` (`peak_rss_mb` = puncak memori proses dari `sysinfo`). Jalankan **ketiganya** di mesin target dengan `--pages 1000`. Tulis `docs/adr/0001-pdf-engine.md`: konteks, angka terukur ketiga backend (ms/dokumen, ukuran PDF, RSS puncak, waktu build, ukuran binary), keputusan (default: **krilla**; pilih **Typst** bila menulis kernel layout diperkirakan > 3–4 minggu atau kualitas teks krilla gagal; **printpdf** bila keduanya gagal), konsekuensi untuk Task 9 dan 13. Test contract dijalankan juga untuk feature `typst` dan `printpdf` bila berhasil di-build; catat kegagalan build sebagai temuan ADR.

- [ ] **Step 4: Verifikasi**

Run: `cargo test --manifest-path crates/pdf-spike/Cargo.toml --features krilla` → PASS; `cargo run --manifest-path crates/pdf-spike/Cargo.toml --features krilla -- --pages 1000 --out target/spike-krilla.csv` → CSV berisi 1 baris data; ADR memuat angka nyata (bukan placeholder).

- [ ] **Step 5: Commit** — `git add crates/pdf-spike docs/adr Cargo.toml && git commit -m "feat(spike): compare pdf backends and record adr 0001"`

---

## M1 — Fondasi Inti

### Task 3: Model template, satuan, validasi, dan JSON Schema

**Files:**
- Create: `crates/certiforge-core/src/{units.rs, error.rs, limits.rs, model.rs}`, `crates/certiforge-core/src/model/validate.rs`, `schemas/template.schema.json`, `crates/certiforge-core/tests/model.rs`
- Modify: `crates/certiforge-core/src/lib.rs`; deps dev: `jsonschema = "0.30"`; add `serde_json` already ada.

**Interfaces:**
- Consumes: `VERSION`.
- Produces (semua `pub` dari `certiforge_core`):
  - `Mm100(pub i32)` dengan `Mm100::mm(mm: i32) -> Mm100`, `to_pt(self) -> f64`, `from_pt(pt: f64) -> Mm100`; `Pt100(pub i32)` dengan `from_pt(f64) -> Pt100`, `to_pt(self) -> f64`.
  - `Code` (serde snake_case): `Io, InvalidTemplate, UnsupportedSchemaVersion, UnsupportedFormat, UnsupportedImage, PdfEncrypted, PdfPageOutOfRange, PdfTooLarge, LimitExceeded, NotFound, QrTooLong, UnsafePath, ZipLimitExceeded, ZipUnsafeEntry, DiskFull, Cancelled, Internal, MissingRequiredValue, UnknownToken, TextOverflow, ImageMissing, InvalidDate, InvalidNumber, AmbiguousDate, DuplicateKey, UnreadableRow, MergedCellsIgnored, EmptyRowsSkipped, DuplicateHeaderRenamed`.
  - `CoreError { pub code: Code, pub message: String }` + `CoreError::new(code, msg)`; `type CoreResult<T> = Result<T, CoreError>`.
  - `Severity { Error, Warning, Info }`; `Issue { pub severity: Severity, pub code: Code, pub field_id: Option<String>, pub row: Option<u32>, pub message: String }` (serde camelCase).
  - `HexColor([u8; 3])` dengan `parse(&str) -> CoreResult<HexColor>`, `rgb(self) -> [u8; 3]`.
  - `PaperPreset { A3, A4, A5, A6, Letter, Legal, F4 }` dengan `size_mm(self) -> (i32, i32)`: A3 297×420, A4 210×297, A5 148×210, A6 105×148, Letter 216×279, Legal 216×356, **F4 215×330**.
  - `PageSpec { width: Mm100, height: Mm100, margin: Mm100 }`; `Background { asset: String, raster_dpi: u32 }`; `FontAsset { family: String, asset: String, weight: u16 }`; `Template { schema_version: u32, id: String, name: String, page: PageSpec, background: Option<Background>, fonts: Vec<FontAsset>, fields: Vec<Field> }` (serde camelCase; `schema_version` = `schemaVersion`).
  - `Field { id, name, kind: FieldKind, x, y, w, h: Mm100, rotation: i32, locked: bool, visible: bool }` dengan `FieldKind` (`#[serde(tag = "type")]`): `StaticText { text, style: TextStyle, fit: Fit }` (`rename = "text"`), `DataText { .. }` (`"data"`), `AutoNumber { number: NumberSpec, style, fit }` (`"autoNumber"`), `Qr { content: String, ecc: QrEcc, quiet_zone_modules: u8, foreground: HexColor, background: HexColor }`, `Image { source: ImageSource, fit: ImageFit }`, `Signature { source: ImageSource, fit: ImageFit }`.
  - `NumberSpec { key: String, prefix: String, suffix: String, start: u32, padding: u8 }`; `QrEcc { L, M, Q, H }`; `ImageSource { Asset { asset: String } | Column { column: String } }`; `ImageFit { Contain, Cover }`.
  - `TextStyle { font_family: String, weight: u16, italic: bool, font_size: Pt100, color: HexColor, align: TextAlign, valign: VAlign, line_height_pct: u16, letter_spacing: Pt100 }`; `TextAlign { Left, Center, Right }`; `VAlign { Top, Middle, Bottom }`; `Fit { mode: FitMode, min_font_size: Pt100, max_lines: u8 }`; `FitMode { None, Shrink, WrapShrink }`.
  - `validate_template(&Template) -> Vec<Issue>`; `sample_template() -> Template` (dokumen contoh spec §6.3: F4 landscape 330×215 mm, **5 bidang**: `f_nama` data `{{nama|trim}}`, `f_nomor` autoNumber key `nomor` prefix `"No. "` suffix `"/2026"` start 1 padding 4, `f_qr` QR `https://contoh.ac.id/verify/{{nomor|urlencode}}` ECC M, `f_foto` image kolom `foto` fit contain, `f_ttd` signature aset `assets/ttd.png`; background `assets/background.jpg`).
  - `limits.rs`: konstanta di Global Constraints (`MAX_DATA_ROWS`, `MAX_DATA_COLUMNS`, `MAX_DATA_FILE_BYTES`, `MAX_LINE_BYTES`, `MAX_IMAGE_FILE_BYTES`, `MAX_IMAGE_PIXELS`, `MAX_PDF_BYTES`, `MAX_PAGE_MM: i32 = 600`, `MAX_ZIP_ENTRIES`, `MAX_ZIP_TOTAL_BYTES`, `MAX_ZIP_ENTRY_BYTES`, `MAX_FILENAME_CHARS = 120`).

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/model.rs`

```rust
use certiforge_core::*;

#[test]
fn units_and_paper_presets() {
    assert_eq!(Mm100::mm(25).0, 2500);
    assert!((Mm100::mm(25).to_pt() - 70.8661).abs() < 0.001);
    assert_eq!(Pt100::from_pt(36.0).0, 3600);
    assert_eq!(PaperPreset::F4.size_mm(), (215, 330));
    assert_eq!(PaperPreset::A4.size_mm(), (210, 297));
    assert_eq!(HexColor::parse("#1A2b3C").unwrap().rgb(), [0x1A, 0x2B, 0x3C]);
    assert!(HexColor::parse("red").is_err());
}

#[test]
fn sample_template_roundtrips_and_validates() {
    let t = sample_template();
    assert_eq!(t.fields.len(), 5);
    assert!(validate_template(&t).iter().all(|i| i.severity != Severity::Error));
    let json = serde_json::to_value(&t).unwrap();
    let back: Template = serde_json::from_value(json).unwrap();
    assert_eq!(back, t);
}

#[test]
fn template_schema_accepts_sample() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../../schemas/template.schema.json")).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(validator.is_valid(&serde_json::to_value(sample_template()).unwrap()));
}

#[test]
fn validation_rejects_bad_fields() {
    let mut t = sample_template();
    t.fields[1].id = t.fields[0].id.clone(); // id ganda
    assert!(has_error(&validate_template(&t), "duplicate field id"));
    let mut t = sample_template();
    t.fields[0].w = Mm100::mm(0);
    assert!(has_error(&validate_template(&t), "width must be positive"));
    let mut t = sample_template();
    t.fields[0].kind = FieldKind::DataText { text: "{{nama}}".into(), style: style(1800), fit: Fit { mode: FitMode::Shrink, min_font_size: Pt100(3600), max_lines: 1 } };
    assert!(has_error(&validate_template(&t), "min font size"));
    let mut t = sample_template();
    t.background.as_mut().unwrap().asset = "../evil.jpg".into();
    assert!(has_error(&validate_template(&t), "unsafe asset path"));
    let mut t = sample_template();
    if let FieldKind::DataText { style, .. } = &mut t.fields[0].kind { style.font_family = "Comic Sans".into(); }
    assert!(has_error(&validate_template(&t), "unknown font family"));
}
```

(`has_error(issues, needle)` = helper test yang mencocokkan `Code::*` + substring `message` huruf kecil; `style(size)` = helper test `TextStyle` Plus Jakarta Sans.)

- [ ] **Step 2: Jalankan, pastikan gagal**

Run: `cargo nextest run -p certiforge-core --test model`
Expected: FAIL — modul belum ada.

- [ ] **Step 3: Implementasi** — `units.rs`, `error.rs`, `limits.rs`, `model.rs`, `model/validate.rs`, `schemas/template.schema.json` (JSON Schema draft 2020-12 untuk `Template`, wajib `schemaVersion` = 1, `enum` tipe field, pola `id` `^f_[a-z0-9_]+$`, path aset relatif tanpa `..`). Aturan `validate_template`: `schemaVersion == 1`; id field unik & cocok pola; nama field unik; `w,h > 0`; `fontSize > 0`; `minFontSize <= fontSize`; `maxLines >= 1`; `AutoNumber.key` cocok `^[a-z][a-z0-9_]*$` dan unik; `qr.quiet_zone_modules` bebas; path aset wajib relatif, diawali `assets/` atau `fonts/`, tanpa `..`, `\`, atau prefix drive; font family harus ada di `template.fonts`, di font bundled (`Plus Jakarta Sans`, `Inter`, `Noto Sans`), atau font sistem (`#system`); posisi kotak di luar halaman → Warning `InvalidTemplate` dengan pesan "outside page". `sample_template()` memakai `TextStyle` Plus Jakarta Sans 36pt nama, 11pt nomor, dst. Ekspor semua tipe dari `lib.rs`.

- [ ] **Step 4: Verifikasi**

Run: `cargo nextest run -p certiforge-core --test model` → PASS.

- [ ] **Step 5: Commit** — `git add crates/certiforge-core schemas && git commit -m "feat(core): add template model, units, validation and json schema"`

### Task 4: Token `{{...}}`, filter, format tanggal & angka Indonesia

**Files:**
- Create: `crates/certiforge-core/src/format/mod.rs`, `format/token.rs`, `format/date.rs`, `format/number.rs`, `crates/certiforge-core/tests/format.rs`
- Modify: `Cargo.toml` core (tambah `chrono = "0.4"`, `percent-encoding = "2"`), `src/lib.rs`

**Interfaces:**
- Consumes: `CoreError`, `Code`.
- Produces:
  - `format::token::{Filter, Token, parse(input: &str) -> CoreResult<Vec<Token>>, render(input: &str, lookup: &dyn Fn(&str) -> Option<String>) -> CoreResult<String>, columns_used(input: &str) -> CoreResult<Vec<String>>, apply_filters(filters: &[Filter], value: &str) -> String}` — `Filter { Upper, Lower, Title, Trim, Slug, Max(usize), UrlEncode, Pad(usize), Default(String) }`; `Token { Literal(String), Expr { column: String, filters: Vec<Filter> } }`. `parse` menolak `{{` tanpa `}}`, filter tak dikenal, argumen non-angka → `InvalidTemplate`; `{{{{` → literal `{{`. `render` memanggil `lookup(column)`; `None` → `Err(UnknownToken)`. `apply_filters` dipakai ulang oleh penamaan berkas. `Pad(n)` = nol di depan sampai panjang n. `Slug` = lowercase ASCII, non-alfanumerik → `-`, rapatkan, trim `-`.
  - `format::date::{DateStyle, DateInference, parse_date(input: &str, fmt: &str) -> Option<NaiveDate>, format_date(date: NaiveDate, style: DateStyle) -> String, infer_date_format(values: &[&str]) -> DateInference}` — `DateStyle { Long, Short, Iso }` (serde camelCase: `long|short|iso`); `DateInference { Unambiguous(&'static str), Ambiguous, Unrecognized }` dengan pola hanya `"%d/%m/%Y"`, `"%m/%d/%Y"`, `"%Y-%m-%d"` (hari/bulan 1–2 digit, tahun 4 digit). `Long` = `30 Desember 2026` (bulan Indonesia: Januari…Desember), `Short` = `30/12/2026`, `Iso` = `2026-12-30`.
  - `format::number::{parse_number(input: &str) -> Option<f64>, format_number(value: f64, decimals: u8) -> String, format_rupiah(value: f64, decimals: u8) -> String}` — aturan `parse_number`: ada `,` → `.` ribuan & `,` desimal; tanpa `,` dan cocok `^\d{1,3}(\.\d{3})+$` → `.` ribuan; selain itu `.` desimal. `format_number` = ribuan `.`, desimal `,`; `format_rupiah` = `Rp` + `format_number`, nilai negatif → `-Rp…`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/format.rs`

```rust
use certiforge_core::format::{date::*, number::*, token::*};
use chrono::NaiveDate;

#[test]
fn token_parse_render_filters() {
    let toks = parse("Kepada {{ nama | trim | upper }} ({{kelas}})").unwrap();
    assert_eq!(toks.len(), 4);
    let out = render("Kepada {{ nama | trim | upper }} ({{kelas}})", &|k: &str| match k {
        "nama" => Some("  Budi  ".into()), "kelas" => Some("XII".into()), _ => None,
    }).unwrap();
    assert_eq!(out, "Kepada BUDI (XII)");
    assert_eq!(render("{{{{literal}}", &|_| None).unwrap(), "{{literal}}");
    assert_eq!(apply_filters(&[Filter::Slug], "Raden Ajeng, S.H.!"), "raden-ajeng-s-h");
    assert_eq!(apply_filters(&[Filter::Max(3)], "Budi Santoso"), "Bud");
    assert_eq!(apply_filters(&[Filter::Pad(4)], "7"), "0007");
    assert_eq!(apply_filters(&[Filter::Default("Tanpa Nama".into())], ""), "Tanpa Nama");
    assert_eq!(apply_filters(&[Filter::Title], "budi santoso"), "Budi Santoso");
    assert_eq!(render("{{tidak_ada}}", &|_| None).unwrap_err().code, certiforge_core::Code::UnknownToken);
    assert_eq!(parse("{{nama|bogus}}").unwrap_err().code, certiforge_core::Code::InvalidTemplate);
    assert_eq!(parse("{{nama").unwrap_err().code, certiforge_core::Code::InvalidTemplate);
    assert_eq!(parse("{{nama|urlencode}}").unwrap(), vec![Token::Expr { column: "nama".into(), filters: vec![Filter::UrlEncode] }]);
    assert_eq!(columns_used("{{a}} {{b|upper}} {{a}}").unwrap(), vec!["a", "b"]);
}

#[test]
fn indonesian_dates() {
    let d = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
    assert_eq!(format_date(d, DateStyle::Long), "30 Desember 2026");
    assert_eq!(format_date(d, DateStyle::Short), "30/12/2026");
    assert_eq!(format_date(d, DateStyle::Iso), "2026-12-30");
    assert!(parse_date("30/12/2026", "%d/%m/%Y").is_some());
    assert_eq!(infer_date_format(&["01/02/2026", "13/02/2026"]), DateInference::Unambiguous("%d/%m/%Y"));
    assert_eq!(infer_date_format(&["01/02/2026"]), DateInference::Ambiguous);
    assert_eq!(infer_date_format(&["2026-12-30"]), DateInference::Unambiguous("%Y-%m-%d"));
    assert_eq!(infer_date_format(&["bukan tanggal"]), DateInference::Unrecognized);
}

#[test]
fn indonesian_numbers() {
    assert_eq!(parse_number("1.234,56"), Some(1234.56));
    assert_eq!(parse_number("1234.56"), Some(1234.56));
    assert_eq!(parse_number("1.234"), Some(1234.0));
    assert_eq!(parse_number("0.5"), Some(0.5));
    assert_eq!(parse_number("abc"), None);
    assert_eq!(format_number(1234.56, 2), "1.234,56");
    assert_eq!(format_number(1234567.0, 0), "1.234.567");
    assert_eq!(format_rupiah(1234.56, 2), "Rp1.234,56");
    assert_eq!(format_rupiah(-5.0, 0), "-Rp5");
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test format` → FAIL modul tak ada.
- [ ] **Step 3: Implementasi** — modul `format/*` sesuai kontrak. Tokenizer manual (bukan regex) agar `{{{{` dan `{{nama|max:3|default:X}}` benar; `columns_used` mempertahankan urutan kemunculan tanpa duplikat; `Title` memakai batas spasi/tanda hubung. Tanggal Indonesia memakai array 12 nama bulan (bukan locale chrono).
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test format` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add token parser, filters and indonesian date/number formats"`

---

### Task 5: Penamaan berkas: sanitasi, pola token, dan dedupe case-insensitive

**Files:**
- Create: `crates/certiforge-core/src/naming.rs`, `crates/certiforge-core/tests/naming.rs`
- Modify: `Cargo.toml` core dev-deps (`proptest = "1"`), `src/lib.rs`

**Interfaces:**
- Consumes: `format::token` (parse/apply_filters), `CoreError`, `Code`, `limits::MAX_FILENAME_CHARS`.
- Produces:
  - `sanitize_component(raw: &str) -> String` — normalisasi NFC (`unicode-normalization`), buang `<>:"/\|?*` dan kontrol `0x00–0x1F`/`0x7F`, ganti jadi kosong (bukan `_`), buang titik & spasi di ujung, prefix `_` bila nama dasar (sebelum ekstensi) adalah nama cadangan Windows `CON, PRN, AUX, NUL, COM1–COM9, LPT1–LPT9` (case-insensitive), potong stem ke `MAX_FILENAME_CHARS` karakter, hasil kosong → `"tanpa-nama"`. Fungsi ini menerima **stem** (tanpa ekstensi) dan tidak pernah mengembalikan separator path.
  - `validate_pattern(pattern: &str) -> CoreResult<()>` — wajib berakhiran `.pdf` (case-insensitive), minimal satu token `{...}` valid, kurung seimbang; gagal → `InvalidTemplate`.
  - `render_filename(pattern: &str, source_row: u32, lookup: &dyn Fn(&str) -> Option<String>) -> CoreResult<String>` — token `{nama}`/`{nama|filter}` (satu kurung kurawal), kolom tak dikenal → `Err(UnknownToken)`. Render → buang sufiks `.pdf` → trim → bila kosong pakai `sertifikat-{source_row:04}` → `sanitize_component` → tambah `.pdf`.
  - `assign_unique_names(candidates: &[String], existing_lowercase: &HashSet<String>) -> Vec<String>` — bentrok intra-batch **dan** dengan `existing_lowercase` (semua lowercase) diselesaikan dengan sufiks `_2`, `_3`, … sebelum `.pdf` (dan tetap mematuhi batas 120 karakter stem).

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/naming.rs`

```rust
use std::collections::HashSet;
use certiforge_core::naming::*;

fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: std::collections::HashMap<String, String> =
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    move |k| map.get(k).cloned()
}

#[test]
fn sanitize_windows_rules() {
    assert_eq!(sanitize_component(r#"Budi: "Best" <A>|B?*"#), "Budi Best AB");
    assert_eq!(sanitize_component("laporan. . "), "laporan");
    assert_eq!(sanitize_component("CON"), "_CON");
    assert_eq!(sanitize_component("nul"), "_nul");
    assert_eq!(sanitize_component("com1"), "_com1");
    assert_eq!(sanitize_component("COM10"), "COM10");
    assert_eq!(sanitize_component("   "), "tanpa-nama");
    assert_eq!(sanitize_component(&"a".repeat(200)).chars().count(), 120);
    assert_eq!(sanitize_component("José"), "José");
    assert_eq!(sanitize_component("a\u{0000}b"), "ab");
}

#[test]
fn filename_patterns() {
    let l = lookup(&[("nama", "Budi Santoso"), ("nomor", "0001"), ("kosong", "")]);
    assert_eq!(render_filename("{nama}_{nomor}.pdf", 1, &l).unwrap(), "Budi Santoso_0001.pdf");
    assert_eq!(render_filename("{kosong}.pdf", 7, &l).unwrap(), "sertifikat-0007.pdf");
    assert_eq!(render_filename("{nama|slug}.pdf", 1, &l).unwrap(), "Budi-Santoso.pdf");
    assert_eq!(render_filename("{nama|unknown}.pdf", 1, &l).unwrap_err().code, certiforge_core::Code::InvalidTemplate);
    assert_eq!(render_filename("{hantu}.pdf", 1, &l).unwrap_err().code, certiforge_core::Code::UnknownToken);
    assert_eq!(render_filename("{nama}.docx", 1, &l).unwrap_err().code, certiforge_core::Code::InvalidTemplate);
    assert_eq!(render_filename("{nama}.PDF", 1, &l).unwrap(), "Budi Santoso.pdf");
}

#[test]
fn collisions_are_case_insensitive_and_respect_existing() {
    let existing: HashSet<String> = ["budi santoso_0001.pdf".to_string()].into_iter().collect();
    let cands = vec!["Budi Santoso_0001.pdf".to_string(), "BUDI SANTOSO_0001.pdf".to_string(), "budi santoso_0001.pdf".to_string()];
    let names = assign_unique_names(&cands, &existing);
    assert_eq!(names, vec!["Budi Santoso_0001_2.pdf", "BUDI SANTOSO_0001_3.pdf", "budi santoso_0001_4.pdf"]);
    let lower: HashSet<String> = names.iter().map(|n| n.to_lowercase()).collect();
    assert_eq!(lower.len(), 3);
}

proptest::proptest! {
    #[test]
    fn sanitized_is_always_safe(raw in ".*") {
        let s = sanitize_component(&raw);
        proptest::prop_assert!(!s.is_empty());
        proptest::prop_assert!(!s.contains(['/', '\\', '<', '>', ':', '"', '|', '?', '*']));
        proptest::prop_assert!(!s.ends_with(['.', ' ']));
        proptest::prop_assert!(s.chars().count() <= 120);
    }
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test naming` → FAIL.
- [ ] **Step 3: Implementasi** — `naming.rs`; tambah `unicode-normalization = "0.1"` ke deps core. `assign_unique_names` membandingkan lowercase; kandidat yang sudah unik dipakai apa adanya (mempertahankan casing asli).
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test naming` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add windows-safe filename rendering and collision-free naming"`

---

### Task 6: Paket proyek `.ckproj` (ZIP aman, migrasi, autosave)

**Files:**
- Create: `crates/certiforge-core/src/project.rs`, `crates/certiforge-core/src/project/migrate.rs`, `crates/certiforge-core/tests/project.rs`
- Modify: `Cargo.toml` core (`zip = "=9.10.1"` dengan fitur deflate), `src/lib.rs`; dev `tempfile = "3"`

**Interfaces:**
- Consumes: `Template`, `limits::*`, `CoreError`.
- Produces:
  - `pub const CURRENT_SCHEMA_VERSION: u32 = 1;`
  - `Mapping = BTreeMap<String, String>` (di `src/mapping.rs`, diekspor di root) — placeholder → nama kolom data.
  - `ImportOptions` (didefinisikan di Task 7; di sini cukup `#[derive(Default)]`-nya dipakai di `ProjectData` lewat forward-declaration module `ingest` — Task 6 boleh menulis `ProjectData` dengan `serde_json::Value`? **Tidak**: Task 6 membuat `ingest/mod.rs` berisi hanya tipe `ImportOptions` + `ColumnKind` lebih awal, Task 7–8 menambah fungsi di file terpisah).
  - `Project { pub schema_version: u32, pub template: Template, pub data: ProjectData, pub export: ExportSettings, pub ui: UiState }`; `ProjectData { pub source_path: Option<String>, pub import_options: ImportOptions, pub mapping: Mapping, pub embed_data: bool, pub sample_rows: Vec<BTreeMap<String, String>> }`; `ExportSettings { pub naming_pattern: String, pub create_zip: bool, pub combine_pdf: bool }`; `UiState { pub current_step: u8, pub furthest_step: u8 }` (semua serde camelCase, default).
  - `ProjectPackage { pub project: Project, pub assets: BTreeMap<String, Vec<u8>> }` (kunci relatif `assets/...` / `fonts/...`).
  - `write_ckproj(path: &Path, pkg: &ProjectPackage) -> CoreResult<()>` — tulis ke `<path>.tmp` di folder yang sama, `sync_all`, rename atomik.
  - `read_ckproj(path: &Path) -> CoreResult<ProjectPackage>` — whitelist entri: `project.json`, `assets/*`, `fonts/*`; tolak path absolut, `..`, backslash, symlink (unix mode `0o120000`), entri di luar whitelist → `ZipUnsafeEntry`; batas `MAX_ZIP_ENTRIES`/`MAX_ZIP_TOTAL_BYTES`/`MAX_ZIP_ENTRY_BYTES` dihitung dari byte aktual (bukan header) → `ZipLimitExceeded`; `project.json` tidak ada → `NotFound`; `schemaVersion > CURRENT_SCHEMA_VERSION` → `UnsupportedSchemaVersion`; lebih lama → `migrate_project(value, from)`.
  - `migrate_project(value: serde_json::Value, from: u32) -> CoreResult<Project>`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/project.rs`

```rust
use std::io::Write;
use certiforge_core::*;

fn sample_project() -> Project { /* template = sample_template(); export default naming "{nama}_{nomor}.pdf", create_zip true, combine_pdf false; data.mapping {"nama":"nama_lengkap"}; embed_data false */ }

#[test]
fn roundtrip_and_defaults() {
    let pkg = ProjectPackage { project: sample_project(), assets: [("assets/background.jpg".to_string(), vec![1, 2, 3])].into_iter().collect() };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("latihan.ckproj");
    write_ckproj(&path, &pkg).unwrap();
    let back = read_ckproj(&path).unwrap();
    assert_eq!(serde_json::to_value(&back.project).unwrap(), serde_json::to_value(&pkg.project).unwrap());
    assert_eq!(back.assets["assets/background.jpg"], vec![1, 2, 3]);
    let json = serde_json::to_value(&pkg.project).unwrap();
    assert_eq!(json["data"]["embedData"], false);
    assert_eq!(json["data"]["mapping"]["nama"], "nama_lengkap");
    assert!(!dir.path().join("latihan.ckproj.tmp").exists());
}

#[test]
fn rejects_hostile_archives() {
    let dir = tempfile::tempdir().unwrap();
    let good_json = serde_json::to_vec(&sample_project()).unwrap();
    for name in ["../evil.txt", "assets/../../evil.txt", "/abs.txt", "C:\\evil.txt", "data/x.csv"] {
        let path = dir.path().join("bad.ckproj");
        write_raw_zip(&path, &[("project.json", good_json.as_slice()), (name, b"x")]);
        assert_eq!(read_ckproj(&path).unwrap_err().code, Code::ZipUnsafeEntry, "{name}");
    }
    let path = dir.path().join("symlink.ckproj");
    write_raw_zip_with_mode(&path, &[("project.json", good_json.as_slice()), ("assets/link", b"C:\\Windows")], 0o120777);
    assert_eq!(read_ckproj(&path).unwrap_err().code, Code::ZipUnsafeEntry);
    let path = dir.path().join("many.ckproj");
    let mut entries: Vec<(String, Vec<u8>)> = vec![("project.json".into(), good_json.clone())];
    for i in 0..500 { entries.push((format!("assets/{i}.bin"), vec![])); }
    write_raw_zip_refs(&path, &entries);
    assert_eq!(read_ckproj(&path).unwrap_err().code, Code::ZipLimitExceeded);
    let mut newer = serde_json::to_value(sample_project()).unwrap();
    newer["schemaVersion"] = 2.into();
    let path = dir.path().join("newer.ckproj");
    write_raw_zip(&path, &[("project.json", &serde_json::to_vec(&newer).unwrap())]);
    assert_eq!(read_ckproj(&path).unwrap_err().code, Code::UnsupportedSchemaVersion);
    let path = dir.path().join("empty.ckproj");
    write_raw_zip(&path, &[("assets/a.bin", b"x")]);
    assert_eq!(read_ckproj(&path).unwrap_err().code, Code::NotFound);
}
```

(Helper `write_raw_zip`/`write_raw_zip_with_mode` memakai `zip::ZipWriter` langsung; `write_raw_zip_with_mode` memakai `SimpleFileOptions::default().unix_permissions(mode)`.)

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test project` → FAIL.
- [ ] **Step 3: Implementasi** — `ingest/mod.rs` awal (tipe `ColumnKind`, `ImportOptions` + `Default`), `mapping.rs`, `project.rs`, `project/migrate.rs`. Saat membaca ZIP: baca tiap entri lewat `ZipFile` ke buffer terbatas `MAX_ZIP_ENTRY_BYTES + 1` (streaming `Read::take`), tolak duplikat nama entri. `write_ckproj` menulis `project.json` (pretty) + semua aset; abaikan aset dengan kunci tidak valid (internal error). `migrate_project` saat ini hanya `from == 1` (no-op) dan mengembalikan `UnsupportedSchemaVersion` untuk versi lain.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test project` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add safe ckproj project package read/write with limits"`

---

## M2 — Ingest Data

### Task 7: CSV/TSV — deteksi encoding & delimiter, parsing streaming, batas

**Files:**
- Create: `crates/certiforge-core/src/ingest/csv.rs`, `ingest/infer.rs`, `crates/certiforge-core/tests/ingest_csv.rs`
- Modify: `Cargo.toml` core (`csv = "1.4"`, `encoding_rs = "0.8"`, `chardetng = "1.0"`), `ingest/mod.rs` (tipe bersama + `load_data`), `src/lib.rs`

**Interfaces:**
- Consumes: `ImportOptions`, `ColumnKind`, `limits::*`, `format::date::*`, `format::number::parse_number`.
- Produces (di `ingest/mod.rs`, diekspor `pub mod ingest`):
  - `ColumnKind { Text, Number, Date, Bool }` (serde lowercase).
  - `ColumnMeta { pub name: String, pub kind: ColumnKind, pub input_date_format: Option<String>, pub output_date_style: DateStyle, pub number_decimals: u8, pub sample_values: Vec<String> }`.
  - `Row { pub index: u32, pub cells: Vec<String>, pub skipped: bool }` — `index` = nomor baris fisik 1-based di sumber (termasuk header); `cells` sudah dinormalisasi: `Text` apa adanya (trim), `Number` kanonik (`f64::to_string`, titik desimal), `Date` ISO `YYYY-MM-DD`, `Bool` `"true"/"false"`.
  - `Dataset { pub columns: Vec<ColumnMeta>, pub rows: Vec<Row>, pub warnings: Vec<Issue> }` dengan `Dataset::lookup(&self, row: &Row, column: &str) -> Option<&str>` (case-insensitive + trim) dan `Dataset::column(&self, name: &str) -> Option<&ColumnMeta>`.
  - `ImportOptions` (sudah dibuat di Task 6) dengan field: `has_header: bool` (default true), `delimiter: Option<char>`, `encoding: Option<String>`, `sheet: Option<String>`, `column_kinds: BTreeMap<String, ColumnKind>`, `input_date_formats: BTreeMap<String, String>`, `output_date_styles: BTreeMap<String, DateStyle>`, `number_decimals: BTreeMap<String, u8>`, `skip_empty_rows: bool` (default true).
  - `ingest::csv::{CsvSniff { encoding: String, delimiter: char, had_bom: bool }, sniff_csv(&[u8]) -> CsvSniff, parse_csv(&[u8], &ImportOptions) -> CoreResult<Dataset>}`.
  - `ingest::load_data(path: &Path, opts: &ImportOptions) -> CoreResult<Dataset>` — dispatch ekstensi: `csv|tsv|txt` → `parse_csv`; `xlsx|xls|ods` → `parse_spreadsheet` (Task 8); `xlsm` dan lainnya → `UnsupportedFormat`.
  - `ingest::infer::{infer_kind(&[&str]) -> ColumnKind, infer_decimals(&[&str]) -> u8}`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/ingest_csv.rs`

```rust
use certiforge_core::ingest::{csv::*, *};

#[test]
fn detects_semicolon_and_utf8_bom() {
    let raw = "\u{FEFF}nama;nilai;tanggal\nBudi;1.234,56;30/12/2026\nSiti;99,5;01/01/2027\n".as_bytes();
    let s = sniff_csv(raw);
    assert_eq!((s.delimiter, s.had_bom), (';', true));
    assert!(s.encoding.to_uppercase().contains("UTF-8"));
    let ds = parse_csv(raw, &ImportOptions::default()).unwrap();
    assert_eq!(ds.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["nama", "nilai", "tanggal"]);
    assert_eq!(ds.columns[1].kind, ColumnKind::Number);
    assert_eq!(ds.columns[1].number_decimals, 2);
    assert_eq!(ds.columns[2].kind, ColumnKind::Date);
    assert_eq!(ds.columns[2].input_date_format.as_deref(), Some("%d/%m/%Y"));
    assert_eq!(ds.rows[0].cells, ["Budi", "1234.56", "2026-12-30"]);
    assert_eq!(ds.rows[0].index, 2);
}

#[test]
fn windows1252_and_tab_utf16() {
    let cp1252 = b"nama\tnilai\nJos\xe9\t10\nM\x2e Pd.\t20\n";
    let s = sniff_csv(cp1252);
    assert_eq!(s.delimiter, '\t');
    assert!(s.encoding.to_lowercase().contains("1252"));
    let ds = parse_csv(cp1252, &ImportOptions::default()).unwrap();
    assert_eq!(ds.rows[0].cells[0], "José");
    let mut utf16 = vec![0xFF, 0xFE];
    for u in "nama;kelas\nBudi;A\n".encode_utf16() { utf16.extend_from_slice(&u.to_le_bytes()); }
    let ds = parse_csv(&utf16, &ImportOptions::default()).unwrap();
    assert_eq!(ds.columns[1].name, "kelas");
    assert_eq!(ds.rows[0].cells, ["Budi", "A"]);
}

#[test]
fn leading_zeros_quotes_dupes_and_empty_rows() {
    let raw = "nim,nama,nama,,nilai\n001234,\"Budi, S.H.\",A,B,10\n,,,,\n005678,Siti,C,D,\n";
    let ds = parse_csv(raw.as_bytes(), &ImportOptions::default()).unwrap();
    assert_eq!(ds.columns[0].kind, ColumnKind::Text);
    assert_eq!(ds.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["nim", "nama", "nama_2", "Kolom 4", "nilai"]);
    assert_eq!(ds.rows.len(), 2);
    assert_eq!(ds.rows[0].cells[0], "001234");
    assert_eq!(ds.rows[0].cells[1], "Budi, S.H.");
    assert!(ds.warnings.iter().any(|i| i.code == certiforge_core::Code::EmptyRowsSkipped));
}

#[test]
fn ambiguous_date_stays_text_until_format_chosen() {
    let raw = b"nama,tanggal\nBudi,01/02/2026\nSiti,03/04/2026\n";
    let ds = parse_csv(raw, &ImportOptions::default()).unwrap();
    assert_eq!(ds.columns[1].kind, ColumnKind::Text);
    assert!(ds.warnings.iter().any(|i| i.code == certiforge_core::Code::AmbiguousDate));
    let mut opts = ImportOptions::default();
    opts.input_date_formats.insert("tanggal".into(), "%d/%m/%Y".into());
    let ds = parse_csv(raw, &opts).unwrap();
    assert_eq!(ds.columns[1].kind, ColumnKind::Date);
    assert_eq!(ds.rows[0].cells[1], "2026-02-01");
}

#[test]
fn limits_are_enforced() {
    let too_many = format!("a\n{}", "x\n".repeat(certiforge_core::limits::MAX_DATA_ROWS + 1));
    assert_eq!(parse_csv(too_many.as_bytes(), &ImportOptions::default()).unwrap_err().code, certiforge_core::Code::LimitExceeded);
    let big = vec![b'a'; (certiforge_core::limits::MAX_LINE_BYTES + 10) as usize];
    assert_eq!(parse_csv(&big, &ImportOptions::default()).unwrap_err().code, certiforge_core::Code::LimitExceeded);
    let mut opts = ImportOptions::default();
    opts.delimiter = Some('|');
    assert_eq!(parse_csv(b"a|b\n1|2\n", &opts).unwrap().columns.len(), 2);
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test ingest_csv` → FAIL.
- [ ] **Step 3: Implementasi** — `sniff_csv`: BOM UTF-8/UTF-16LE/BE dulu; tanpa BOM: validasi UTF-8 → UTF-8, jika gagal `chardetng` (petakan ke label encoding_rs seperti `windows-1252`); delimiter = dari `[',', ';', '\t', '|']` yang memberi jumlah kolom konsisten tertinggi pada ≤ 20 baris pertama di luar kutip (seri → `,`). `parse_csv`: decode via `encoding_rs`, `csv::ReaderBuilder` dengan delimiter & `flexible(true)`; baris melebihi `MAX_LINE_BYTES` / total baris/kolom → `LimitExceeded`; baris kosong semua sel → dilewati + satu warning `EmptyRowsSkipped`; header duplikat → sufiks `_2`…, kosong → `Kolom {n}` (+ warning `DuplicateHeaderRenamed`); tanpa `has_header` → nama `Kolom 1..n` dan mulai baris 1; header duplikat dari baris data bukan error. Tipe kolom: override `opts.column_kinds` menang; selain itu `Date` bila `infer_date_format` Unambiguous atau `input_date_formats` ada untuk kolom; `Number` bila semua sel non-kosong cocok `parse_number` dan tidak ada nol di depan (`^\d{0,1}0\d+` → Text); selain itu Text. `number_decimals` = override atau `infer_decimals` (maks 2). Tanggal gagal di-parse dengan format terpilih → nilai dipertahankan mentah, kind Date, warning per baris `InvalidDate`? (aturan final: validasi baris menandai Error `InvalidDate`; parser tidak menggagalkan file). `load_data` menolak file > `MAX_DATA_FILE_BYTES` → `LimitExceeded`.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test ingest_csv` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add locale-tolerant csv ingestion with limits"`

---

### Task 8: Spreadsheet XLSX/XLS/ODS + tipe kolom + tanggal ambigu

**Files:**
- Create: `crates/certiforge-core/src/ingest/sheet.rs`, `crates/certiforge-core/tests/ingest_sheet.rs`
- Modify: `Cargo.toml` core (`calamine = { version = "0.41", features = ["dates"] }`), dev `rust_xlsxwriter = "0.90"`, `src/lib.rs`

**Interfaces:**
- Consumes: `Dataset`, `ColumnMeta`, `Row`, `ImportOptions`, `format::date::*`, `infer_*`.
- Produces: `ingest::sheet::{list_sheets(path: &Path) -> CoreResult<Vec<String>>, parse_spreadsheet(path: &Path, opts: &ImportOptions) -> CoreResult<Dataset>}`. Sheet default = sheet pertama; `opts.sheet` memilih berdasarkan nama; sheet tidak ada → `NotFound`. `has_header: false` → kolom `Kolom 1..n`. Sel tanggal Excel (serial 1900/1904) → ISO `YYYY-MM-DD`; angka → string kanonik `f64::to_string`; teks → apa adanya; sel kosong → `""`; baris kosong penuh dilewati (`EmptyRowsSkipped`); sel gabungan → nilai sel kiri-atas dipakai untuk seluruh rentangnya + satu warning `MergedCellsIgnored` per rentang; `.xlsm` ditolak di `load_data` → `UnsupportedFormat`; jumlah baris/kolom melebihi batas → `LimitExceeded`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/ingest_sheet.rs`

```rust
use certiforge_core::ingest::{sheet::*, *};
use rust_xlsxwriter::Workbook;

fn write_fixture(path: &std::path::Path) {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Peserta").unwrap();
    ws.write_string(0, 0, "nama").unwrap();
    ws.write_string(0, 1, "nim").unwrap();
    ws.write_string(0, 2, "tanggal").unwrap();
    ws.write_string(0, 3, "nilai").unwrap();
    ws.write_string(1, 0, "Budi").unwrap();
    ws.write_string(1, 1, "001234").unwrap();
    ws.write_datetime(1, 2, &rust_xlsxwriter::ExcelDateTime::from_ymd(2026, 12, 30).unwrap()).unwrap();
    ws.write_number(1, 3, 1234.5).unwrap();
    ws.merge_range(2, 0, 2, 1, "Siti", &rust_xlsxwriter::Format::default()).unwrap();
    ws.write_datetime(2, 2, &rust_xlsxwriter::ExcelDateTime::from_ymd(2026, 1, 5).unwrap()).unwrap();
    ws.write_number(2, 3, 99.0).unwrap();
    ws.write_string(4, 0, "Andi").unwrap();
    ws.write_string(4, 1, "005678").unwrap();
    let ws2 = wb.add_worksheet();
    ws2.set_name("Cadangan").unwrap();
    ws2.write_string(0, 0, "kode").unwrap();
    ws2.write_string(1, 0, "X-1").unwrap();
    wb.save(path).unwrap();
}

#[test]
fn reads_sheets_types_and_merged_cells() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("peserta.xlsx");
    write_fixture(&path);
    assert_eq!(list_sheets(&path).unwrap(), vec!["Peserta", "Cadangan"]);
    let ds = parse_spreadsheet(&path, &ImportOptions::default()).unwrap();
    assert_eq!(ds.columns[1].kind, ColumnKind::Text);
    assert_eq!(ds.columns[2].kind, ColumnKind::Date);
    assert_eq!(ds.rows[0].cells, ["Budi", "001234", "2026-12-30", "1234.5"]);
    assert_eq!(ds.rows[1].cells[0], "Siti");
    assert_eq!(ds.rows[1].cells[1], "Siti");
    assert!(ds.warnings.iter().any(|i| i.code == certiforge_core::Code::MergedCellsIgnored));
    assert!(ds.warnings.iter().any(|i| i.code == certiforge_core::Code::EmptyRowsSkipped));
    assert_eq!(ds.rows.len(), 3);
    assert_eq!(ds.columns[3].number_decimals, 1);
    let mut o = ImportOptions::default();
    o.sheet = Some("Cadangan".into());
    assert_eq!(parse_spreadsheet(&path, &o).unwrap().rows[0].cells[0], "X-1");
    o.sheet = Some("Tidak Ada".into());
    assert_eq!(parse_spreadsheet(&path, &o).unwrap_err().code, certiforge_core::Code::NotFound);
}

#[test]
fn no_header_and_macros_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let xlsx = dir.path().join("a.xlsx");
    write_fixture(&xlsx);
    let mut o = ImportOptions::default();
    o.has_header = false;
    let ds = parse_spreadsheet(&xlsx, &o).unwrap();
    assert_eq!(ds.columns[0].name, "Kolom 1");
    assert_eq!(ds.rows[0].cells[0], "nama");
    let xlsm = dir.path().join("a.xlsm");
    std::fs::copy(&xlsx, &xlsm).unwrap();
    assert_eq!(load_data(&xlsm, &ImportOptions::default()).unwrap_err().code, certiforge_core::Code::UnsupportedFormat);
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test ingest_sheet` → FAIL.
- [ ] **Step 3: Implementasi** — `sheet.rs` memakai `calamine::open_workbook_auto` → `WorksheetRange` (atau API setara versi 0.41) untuk membaca nilai + mendeteksi rentang sel gabungan; konversi `Data::DateTime` menghormati sistem tanggal workbook (`is_1904`). `number_decimals` = desimal maksimum dari sampel (≤ 2). `output_date_style` default `Long`. Header kosong/duplikat sama seperti CSV. Warning `MergedCellsIgnored` menyebut rentang (mis. "A3:B3").
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test ingest_sheet` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add xlsx/xls/ods ingestion with merged-cell warnings"`

---

## M3 — Layout, PDF, Pratinjau, Batch, CLI

### Task 9: FontBook + kernel layout teks (shaping, wrap, auto-fit)

**Files:**
- Create: `resources/fonts/PlusJakartaSans-Regular.ttf`, `PlusJakartaSans-SemiBold.ttf`, `PlusJakartaSans-Bold.ttf`, `resources/fonts/OFL.txt`; `crates/certiforge-core/src/text/mod.rs`, `text/font_book.rs`, `text/layout.rs`; `crates/certiforge-core/tests/text_layout.rs`
- Modify: `Cargo.toml` core (`cosmic-text = "0.19"`), `src/lib.rs` (ekspor `pub mod text;`)

**Interfaces:**
- Consumes: `TextStyle`, `Fit`, `FitMode`, `Pt100`, `Mm100`, `CoreError`.
- Produces:
  - `FontBook` dengan `FontBook::bundled() -> FontBook` (memuat 3 TTF di atas via `include_bytes!`, family `"Plus Jakarta Sans"`, weight 400/600/700, italic false), `add_font(&mut self, family: &str, weight: u16, italic: bool, bytes: Vec<u8>) -> CoreResult<()>` (gagal parse → `UnsupportedFormat`), `families(&self) -> Vec<String>`, `has_family(&self, family: &str) -> bool`, `font_data(&self, family: &str, weight: u16, italic: bool) -> CoreResult<&[u8]>` (pilih weight terdekat).
  - `PlacedGlyph { pub glyph_id: u16, pub x_pt: f64, pub advance_pt: f64 }`; `LaidLine { pub baseline_y_pt: f64, pub width_pt: f64, pub glyphs: Vec<PlacedGlyph> }`; `TextLayout { pub font_size: Pt100, pub lines: Vec<LaidLine>, pub overflow: bool }`.
  - `layout_text(text: &str, style: &TextStyle, fit: &Fit, box_w: Mm100, box_h: Mm100, fonts: &FontBook) -> CoreResult<TextLayout>`.
  - **Algoritma (pin):** koordinat glyph relatif sudut kiri-atas kotak bidang (pt), sudah termasuk offset `align` (kiri/tengah/kanan dalam `box_w`) dan `valign` (total tinggi = `n_lines × line_height`, `line_height = font_size × line_height_pct / 100`). Kandidat ukuran font = kelipatan `Pt100(25)` dalam `[min_font_size, font_size]`, dicari biner dari yang terbesar. Mode `Shrink`: satu baris tanpa wrap; `WrapShrink`: wrap pada lebar `box_w` maksimum `max_lines` baris; `None`: hanya ukuran `style.font_size`. Ukuran diterima bila semua baris `width ≤ box_w` dan `n_lines × line_height ≤ box_h`. Jika ukuran minimum gagal: pakai `min_font_size`, `Shrink` memotong glyph dan menambahkan `…` sampai muat, `WrapShrink`/`None` mempertahankan apa adanya, `overflow = true`. `letter_spacing_pt` diteruskan ke cosmic-text; glyph yang hilang (tanpa glyph font) → `CoreError` `UnsupportedFormat`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/text_layout.rs`

```rust
use certiforge_core::text::*;
use certiforge_core::*;

fn style(size_pt: f64) -> TextStyle {
    TextStyle { font_family: "Plus Jakarta Sans".into(), weight: 700, italic: false, font_size: Pt100::from_pt(size_pt),
        color: HexColor::parse("#1A1A1A").unwrap(), align: TextAlign::Left, valign: VAlign::Top, line_height_pct: 120, letter_spacing: Pt100(0) }
}

#[test]
fn short_text_stays_full_size() {
    let fonts = FontBook::bundled();
    assert!(fonts.has_family("Plus Jakarta Sans"));
    assert!(fonts.font_data("Plus Jakarta Sans", 700, false).is_ok());
    let fit = Fit { mode: FitMode::Shrink, min_font_size: Pt100(1800), max_lines: 1 };
    let l = layout_text("Budi", &style(36.0), &fit, Mm100::mm(100), Mm100::mm(20), &fonts).unwrap();
    assert_eq!(l.font_size, Pt100(3600));
    assert_eq!(l.lines.len(), 1);
    assert!(!l.overflow);
    assert!(!l.lines[0].glyphs.is_empty());
    assert!(l.lines[0].width_pt <= Mm100::mm(100).to_pt());
}

#[test]
fn long_name_shrinks_in_quarter_point_steps() {
    let fonts = FontBook::bundled();
    let fit = Fit { mode: FitMode::Shrink, min_font_size: Pt100(1800), max_lines: 1 };
    let text = "Raden Ajeng Kusumawardhani Puspitasari, S.H., M.H.";
    let l = layout_text(text, &style(36.0), &fit, Mm100::mm(140), Mm100::mm(20), &fonts).unwrap();
    assert!(l.font_size.0 < 3600 && l.font_size.0 >= 1800);
    assert_eq!(l.font_size.0 % 25, 0);
    assert!(!l.overflow);
    assert!(l.lines[0].width_pt <= Mm100::mm(140).to_pt() + 0.01);
    assert!(l.lines[0].glyphs.last().unwrap().x_pt <= l.lines[0].width_pt);
}

#[test]
fn overflow_at_min_size_sets_flag_and_ellipsis() {
    let fonts = FontBook::bundled();
    let fit = Fit { mode: FitMode::Shrink, min_font_size: Pt100(1800), max_lines: 1 };
    let text = "Nama Yang Sangat Panjang Sekali ".repeat(8);
    let l = layout_text(&text, &style(36.0), &fit, Mm100::mm(60), Mm100::mm(10), &fonts).unwrap();
    assert_eq!(l.font_size, Pt100(1800));
    assert!(l.overflow);
    assert!(l.lines[0].width_pt <= Mm100::mm(60).to_pt() + 0.01);
}

#[test]
fn wrap_shrink_respects_max_lines_and_alignment() {
    let fonts = FontBook::bundled();
    let fit = Fit { mode: FitMode::WrapShrink, min_font_size: Pt100(1600), max_lines: 2 };
    let text = "Raden Ajeng Kusumawardhani Puspitasari, S.H., M.H.";
    let l = layout_text(text, &style(30.0), &fit, Mm100::mm(90), Mm100::mm(28), &fonts).unwrap();
    assert!((1..=2).contains(&l.lines.len()));
    assert!(!l.overflow);
    let mut centered = style(24.0);
    centered.align = TextAlign::Center;
    centered.valign = VAlign::Middle;
    let lc = layout_text("Budi", &centered, &Fit { mode: FitMode::None, min_font_size: Pt100(2400), max_lines: 1 }, Mm100::mm(100), Mm100::mm(30), &fonts).unwrap();
    assert!(lc.lines[0].glyphs[0].x_pt > 0.0);
    assert!(lc.lines[0].baseline_y_pt > 0.0);
    let none = layout_text(&text, &style(30.0), &Fit { mode: FitMode::None, min_font_size: Pt100(1600), max_lines: 1 }, Mm100::mm(60), Mm100::mm(12), &fonts).unwrap();
    assert_eq!(none.font_size, Pt100(3000));
    assert!(none.overflow);
}

#[test]
fn shapes_diacritics() {
    let fonts = FontBook::bundled();
    let fit = Fit { mode: FitMode::Shrink, min_font_size: Pt100(1200), max_lines: 1 };
    let l = layout_text("José Çağla", &style(24.0), &fit, Mm100::mm(100), Mm100::mm(15), &fonts).unwrap();
    let advances: f64 = l.lines[0].glyphs.iter().map(|g| g.advance_pt).sum();
    assert!(advances > 20.0);
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test text_layout` → FAIL.
- [ ] **Step 3: Implementasi** — Unduh 3 TTF dari repo upstream `tokotype/PlusJakartaSans` (`fonts/ttf/PlusJakartaSans-{Regular,SemiBold,Bold}.ttf`) dan `OFL.txt` dari `google/fonts/ofl/plusjakartasans/OFL.txt`; verifikasi tiap TTF diawali `00 01 00 00` dan memuat string "Plus Jakarta Sans". `FontBook` menyimpan `Vec<FontEntry { family, weight, italic, bytes: Arc<[u8]>, db_font: fontdb::FontId? }>`; cosmic-text `FontSystem`/`Buffer` di-`set_metrics` & `set_size` per kandidat, `shape_until_scroll`; ambil glyph via `Buffer::layout_runs()`. Tambahkan `fontdb = "0.24"` bila cosmic-text butuh font source sendiri; daftarkan font bundled lewat `FontSystem::db_mut().load_font_data(bytes.to_vec())` (family/weight berasal dari nama tabel font — pastikan nama family persis "Plus Jakarta Sans"). Untuk ellipsis gunakan glyph `…` dari font yang sama dengan memotong daftar glyph sampai `width + advance(…) <= box_w`.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test text_layout` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add bundled fonts and text shaping/auto-fit layout kernel"`

---

### Task 10: QR — matriks, tata letak vektor, dan uji decode

**Files:**
- Create: `crates/certiforge-core/src/qr.rs`, `crates/certiforge-core/tests/qr.rs`
- Modify: `Cargo.toml` core (`qrcode = { version = "0.15", default-features = false }`), dev `rxing = "0.9"`, `image = "0.25"`; `src/lib.rs`

**Interfaces:**
- Consumes: `QrEcc`, `Mm100`, `CoreError`, `Code`.
- Produces:
  - `QrMatrix { pub size: usize, pub modules: Vec<bool> }` (row-major, `true` = gelap); `encode_matrix(content: &str, ecc: QrEcc) -> CoreResult<QrMatrix>` — muatan melebihi kapasitas → `Code::QrTooLong`; string kosong → `InvalidTemplate`.
  - `QrRect { pub x_pt: f64, pub y_pt: f64, pub w_pt: f64, pub h_pt: f64 }`; `QrLayout { pub module_pt: f64, pub quiet_zone_pt: f64, pub rects: Vec<QrRect> }`.
  - `layout_qr(content: &str, ecc: QrEcc, quiet_zone_modules: u8, box_w: Mm100, box_h: Mm100) -> CoreResult<QrLayout>` — sisi persegi = `min(box_w, box_h)`, dipusatkan di kotak; modul = `sisi / (size + 2×quiet_zone)`; `quiet_zone_pt = quiet_zone × module_pt`; `rects` = gabungan modul gelap yang berurutan secara horizontal per baris, koordinat relatif sudut kiri-atas kotak bidang (termasuk offset pemusatan & quiet zone); tidak ada rect yang tumpang-tindih.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/qr.rs`

```rust
use certiforge_core::*;
use certiforge_core::qr::*;

fn decode(matrix: &QrMatrix, quiet: u8) -> String {
    let m = 8u32;
    let total = (matrix.size as u32 + 2 * quiet as u32) * m;
    let mut img = image::GrayImage::from_pixel(total, total, image::Luma([255]));
    for y in 0..matrix.size { for x in 0..matrix.size {
        if matrix.modules[y * matrix.size + x] {
            for dy in 0..m { for dx in 0..m {
                img.put_pixel((x as u32 + quiet as u32) * m + dx, (y as u32 + quiet as u32) * m + dy, image::Luma([0]));
            }}
        }
    }}
    let mut hints = rxing::helpers::detector::DecodeHints::default();
    hints.TryHarder = Some(true);
    rxing::helpers::detect::detect(&mut img, &hints).unwrap().getText().to_string()
}

#[test]
fn encodes_and_decodes_all_ecc_levels() {
    let content = "https://contoh.ac.id/verify/0001";
    for ecc in [QrEcc::L, QrEcc::M, QrEcc::Q, QrEcc::H] {
        let m = encode_matrix(content, ecc).unwrap();
        assert!(m.size >= 21 && (m.size - 17) % 4 == 0);
        assert_eq!(m.modules.len(), m.size * m.size);
        assert_eq!(decode(&m, 4), content, "ecc {ecc:?}");
    }
}

#[test]
fn layout_is_square_centered_and_respects_quiet_zone() {
    let l = layout_qr("https://contoh.ac.id/verify/0001", QrEcc::M, 4, Mm100::mm(28), Mm100::mm(28)).unwrap();
    let m = encode_matrix("https://contoh.ac.id/verify/0001", QrEcc::M).unwrap();
    let side = Mm100::mm(28).to_pt();
    assert!((l.module_pt - side / (m.size as f64 + 8.0)).abs() < 1e-6);
    assert!((l.quiet_zone_pt - 4.0 * l.module_pt).abs() < 1e-6);
    for r in &l.rects { assert!(r.x_pt >= l.quiet_zone_pt - 0.001 && r.y_pt >= l.quiet_zone_pt - 0.001 && r.x_pt + r.w_pt <= side - l.quiet_zone_pt + 0.001); }
    assert_eq!(l.rects.len(), count_runs(&m));
    let wide = layout_qr("X", QrEcc::L, 4, Mm100::mm(40), Mm100::mm(20)).unwrap();
    let small = Mm100::mm(20).to_pt();
    let min_x = wide.rects.iter().map(|r| r.x_pt).fold(f64::MAX, f64::min);
    let max_x = wide.rects.iter().map(|r| r.x_pt + r.w_pt).fold(0.0, f64::max);
    assert!((min_x - (Mm100::mm(40).to_pt() - small) / 2.0 - wide.quiet_zone_pt).abs() < 0.01);
    assert!(max_x <= Mm100::mm(40).to_pt() - (Mm100::mm(40).to_pt() - small) / 2.0 - wide.quiet_zone_pt + 0.01);
}

#[test]
fn too_long_is_an_error_not_a_panic() {
    assert_eq!(encode_matrix(&"a".repeat(4000), QrEcc::L).unwrap_err().code, Code::QrTooLong);
    assert_eq!(encode_matrix("", QrEcc::M).unwrap_err().code, Code::InvalidTemplate);
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test qr` → FAIL.
- [ ] **Step 3: Implementasi** — `qrcode::QrCode::with_error_correction_level(content.as_bytes(), ecc.into())`; `to_colors()` (bit `true` = gelap) → `QrMatrix`; error `DataTooLong` → `Code::QrTooLong`. `layout_qr` menghitung run horizontal modul gelap per baris → `QrRect` dalam pt. Tidak ada logo QR di v1.0.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test qr` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add vector qr encoding/layout with decode round-trip tests"`

---

### Task 11: Perencanaan halaman — `plan_page` (binding, format, QR, gambar, latar, issue)

**Files:**
- Create: `crates/certiforge-core/src/assets.rs`, `crates/certiforge-core/src/layout.rs`, `crates/certiforge-core/tests/plan.rs`
- Modify: `Cargo.toml` core (`image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }`, `sha2 = "0.10"` untuk nama aset), `src/lib.rs`

**Interfaces:**
- Consumes: `Template`, `Field`, `FieldKind`, `format::token`, `text::{FontBook, TextLayout, layout_text}`, `qr::{QrLayout, layout_qr}`, `Dataset`, `Row`, `Mapping`, `limits::*`.
- Produces:
  - `AssetProvider: Send + Sync { fn get(&self, rel_path: &str) -> Option<Vec<u8>> }`; `MemoryAssets(pub BTreeMap<String, Vec<u8>>)` dan `DirAssets { pub root: PathBuf }` (baca `root.join(rel)` setelah menolak path tidak aman) implementasinya.
  - `RasterFormat { Png, Jpeg }`; `RasterImage { pub bytes: Arc<[u8]>, pub format: RasterFormat, pub width_px: u32, pub height_px: u32 }`; `decode_user_image(bytes: &[u8]) -> CoreResult<RasterImage>` — cek magic bytes PNG (`89 50 4E 47`) / JPEG (`FF D8 FF`); selain itu `UnsupportedImage`; ukuran > `MAX_IMAGE_FILE_BYTES` atau piksel > `MAX_IMAGE_PIXELS` → `LimitExceeded`; decode dengan `image::Limits` ketat lalu re-encode (PNG→PNG, JPEG→JPEG kualitas 92) untuk membuang metadata.
  - `RowData { pub row_index: u32, pub export_sequence: u32, pub values: BTreeMap<String, String>, pub auto_numbers: BTreeMap<String, String> }` dengan `get(&self, key: &str) -> Option<&str>` (case-insensitive + trim; `auto_numbers` dicek lebih dulu); `row_data(template: &Template, dataset: &Dataset, row: &Row, export_sequence: u32) -> RowData` — format nilai kolom: `Date` ISO → `format_date(style)`, `Number` → `format_number(value, decimals)`, lainnya apa adanya; `auto_numbers[key] = prefix + (start + export_sequence) dipad `padding` digit + suffix`.
  - `lookup_for<'a>(row: &'a RowData, mapping: &'a Mapping) -> impl Fn(&str) -> Option<String> + 'a` — autoNumber menang; lalu `mapping.get(key).unwrap_or(key)` → `row.values` (case-insensitive).
  - `format_number_auto`? tidak perlu — `format_auto_number(spec: &NumberSpec, export_sequence: u32) -> String`.
  - `RasterBackground { pub image: RasterImage }`; `PageElement`:
    - `Text { field_id: String, x, y, w, h: Mm100, rotation: i32, font_family: String, weight: u16, italic: bool, color: HexColor, align: TextAlign, layout: TextLayout }`
    - `Qr { field_id: String, x, y, w, h: Mm100, rotation: i32, foreground: HexColor, background: HexColor, layout: QrLayout }`
    - `Image { field_id: String, x, y, w, h: Mm100, rotation: i32, image: RasterImage }` (gambar sudah di-fit: `contain` → letterbox dihitung di sini sehingga backend menggambar `image` memenuhi kotak `x,y,w,h`; `cover` → gambar di-crop ke rasio kotak lalu diskalakan memenuhi kotak; urutan elemen = urutan layer: indeks 0 paling belakang).
  - `PagePlan { pub page: PageSpec, pub background: Option<RasterBackground>, pub elements: Vec<PageElement>, pub issues: Vec<Issue> }` dengan `PagePlan::blank_with(page: PageSpec) -> PagePlan` (halaman kosong tanpa elemen/latar/issue; dipakai backend test, raster, bench).
  - `PlanContext<'a> { pub fonts: &'a FontBook, pub assets: &'a dyn AssetProvider, pub data_dir: Option<&'a Path>, pub mapping: &'a Mapping }`.
  - `plan_page(template: &Template, row: &RowData, ctx: &PlanContext) -> PagePlan` — **selalu** mengembalikan halaman; error per bidang jadi `Issue` (`row = Some(row.row_index)`), bidang dilewati. Aturan: `StaticText` tanpa token; `DataText` render token via `lookup_for` (filter diterapkan); `AutoNumber` pakai `format_auto_number`; `Text` kosong pada `DataText` tanpa `default:` → Error `MissingRequiredValue`; token tak dikenal → Error `UnknownToken`; hasil layout `overflow` → Warning `TextOverflow`; QR gagal → Error `QrTooLong` / `InvalidTemplate`; `Image`/`Signature` sumber `Asset` → ambil dari ctx.assets, sumber `Column` → nilai kolom sebagai path relatif terhadap `data_dir`; nilai kolom kosong → Warning `ImageMissing` (tanpa path, tidak menyentuh disk); path absolut, mengandung `..`, atau butuh `data_dir` yang tidak tersedia → Error `UnsafePath`; file tidak ada → Warning `ImageMissing` (elemen tanpa gambar, bukan error); gambar tidak didukung → Error `UnsupportedImage`; background diambil dari `ctx.assets` (raster PNG/JPEG hasil impor 300 DPI), tidak ada → Warning `ImageMissing`. Bidang `visible == false` dilewati.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/plan.rs` (inti)

```rust
fn ctx_fixture() -> (FontBook, MemoryAssets) {
    let fonts = FontBook::bundled();
    let mut assets = MemoryAssets::default();
    assets.0.insert("assets/background.jpg".into(), jpeg_fixture(600, 400));
    assets.0.insert("assets/ttd.png".into(), png_fixture(300, 120));
    (fonts, assets)
}
fn row(values: &[(&str, &str)]) -> RowData {
    RowData { row_index: 2, export_sequence: 0, values: values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), auto_numbers: std::collections::BTreeMap::new() }
}

#[test]
fn plans_all_element_types_and_mapping() {
    let (fonts, assets) = ctx_fixture();
    let t = sample_template();
    let r = row(&[("nama_lengkap", "Budi"), ("nomor", "No. 0001/2026"), ("foto", "")]);
    let mapping: Mapping = [("nama".to_string(), "nama_lengkap".to_string())].into_iter().collect();
    let plan = plan_page(&t, &r, &PlanContext { fonts: &fonts, assets: &assets, data_dir: None, mapping: &mapping });
    assert_eq!(plan.page, t.page);
    assert!(plan.background.is_some());
    let text_ids: Vec<&str> = plan.elements.iter().filter_map(|e| match e {
        PageElement::Text { field_id, .. } => Some(field_id.as_str()), _ => None }).collect();
    assert_eq!(text_ids, ["f_nama", "f_nomor"]);
    assert!(plan.elements.iter().any(|e| matches!(e, PageElement::Qr { field_id, .. } if field_id == "f_qr")));
    assert!(plan.elements.iter().any(|e| matches!(e, PageElement::Image { field_id, .. } if field_id == "f_ttd")));
    assert!(!plan.issues.iter().any(|i| i.code == Code::UnknownToken));
    assert!(plan.issues.iter().any(|i| i.code == Code::ImageMissing && i.severity == Severity::Warning));
}

#[test]
fn unknown_token_and_missing_required_are_errors() {
    let (fonts, assets) = ctx_fixture();
    let mut t = sample_template();
    if let FieldKind::DataText { text, .. } = &mut t.fields[0].kind { *text = "{{tanpa_kolom}}".into(); }
    let r = row(&[("foto", "")]);
    let plan = plan_page(&t, &r, &PlanContext { fonts: &fonts, assets: &assets, data_dir: None, mapping: &Mapping::new() });
    assert!(plan.issues.iter().any(|i| i.code == Code::UnknownToken && i.severity == Severity::Error));
    assert!(!plan.elements.iter().any(|e| matches!(e, PageElement::Text { field_id, .. } if field_id == "f_nama")));
    if let FieldKind::DataText { text, .. } = &mut t.fields[0].kind { *text = "{{nama|default:Budi}}".into(); }
    let plan = plan_page(&t, &r, &PlanContext { fonts: &fonts, assets: &assets, data_dir: None, mapping: &Mapping::new() });
    assert!(plan.issues.iter().all(|i| i.code != Code::UnknownToken && i.code != Code::MissingRequiredValue));
    assert!(plan.elements.iter().any(|e| matches!(e, PageElement::Text { field_id, layout, .. } if field_id == "f_nama" && !layout.lines.is_empty())));
}

#[test]
fn auto_number_wins_and_formats() {
    let (fonts, assets) = ctx_fixture();
    let t = sample_template();
    let mut r = row(&[("nomor", "9999"), ("foto", "")]);
    r.auto_numbers.insert("nomor".into(), format_auto_number(&NumberSpec { key: "nomor".into(), prefix: "No. ".into(), suffix: "/2026".into(), start: 1, padding: 4 }, 0));
    let plan = plan_page(&t, &r, &PlanContext { fonts: &fonts, assets: &assets, data_dir: None, mapping: &Mapping::new() });
    assert_eq!(r.get("nomor"), Some("No. 0001/2026"));
    let qr = plan.elements.iter().find_map(|e| match e { PageElement::Qr { layout, .. } => Some(layout), _ => None }).unwrap();
    assert!(!qr.rects.is_empty());
}

#[test]
fn image_paths_are_confined_and_converted() {
    let (fonts, assets) = ctx_fixture();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("ok.png"), png_fixture(200, 400)).unwrap();
    std::fs::write(dir.path().join("fake.png"), b"MZ\x90\x00 not an image").unwrap();
    let t = sample_template();
    let with_foto = |v: &str| row(&[("foto", v)]);
    let ctx = PlanContext { fonts: &fonts, assets: &assets, data_dir: Some(dir.path()), mapping: &Mapping::new() };
    let ok = plan_page(&t, &with_foto("ok.png"), &ctx);
    assert!(ok.elements.iter().any(|e| matches!(e, PageElement::Image { image, .. } if image.width_px == 200 && image.height_px == 400)));
    for bad in ["../ok.png", "C:\\Windows\\x.png", "sub/../ok.png"] {
        let p = plan_page(&t, &with_foto(bad), &ctx);
        assert!(p.issues.iter().any(|i| i.code == Code::UnsafePath && i.severity == Severity::Error), "{bad}");
    }
    let fake = plan_page(&t, &with_foto("fake.png"), &ctx);
    assert!(fake.issues.iter().any(|i| i.code == Code::UnsupportedImage));
}

#[test]
fn long_name_overflow_is_warning_and_cover_crops() {
    let (fonts, assets) = ctx_fixture();
    let mut t = sample_template();
    if let FieldKind::DataText { fit, text, .. } = &mut t.fields[0].kind {
        fit.min_font_size = Pt100(1800);
        fit.max_lines = 1;
        *text = "{{nama}}".into();
    }
    let r = row(&[("nama", &"Nama Panjang ".repeat(12)), ("foto", "")]);
    let plan = plan_page(&t, &r, &PlanContext { fonts: &fonts, assets: &assets, data_dir: None, mapping: &Mapping::new() });
    assert!(plan.issues.iter().any(|i| i.code == Code::TextOverflow && i.severity == Severity::Warning));
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test plan` → FAIL.
- [ ] **Step 3: Implementasi** — `assets.rs` (`decode_user_image`), `layout.rs` (`row_data`, `lookup_for`, `format_auto_number`, fit gambar: `contain` = hitung kotak dalam + offset tengah; `cover` = crop tengah via `image::imageops::crop_imm` lalu encode PNG), `plan_page`. `row_data` memformat nilai sesuai `ColumnMeta`; sel kosong tetap string kosong (ditangani `default:`/error). `DirAssets::get` menolak `..`, prefix absolut/drive, dan backslash sebelum join.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test plan` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add page planning with bindings, images, qr and issue reporting"`

---

### Task 12: Validasi baris & penomoran deterministik

**Files:**
- Create: `crates/certiforge-core/src/validate.rs`, `crates/certiforge-core/tests/validate.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Consumes: `plan_page`, `PlanContext`, `row_data`, `render_filename`, `validate_pattern`, `FontBook`, `AssetProvider`, `Dataset`, `Mapping`.
- Produces:
  - `DuplicatePolicy { Warn, Skip }` (default `Warn`); `ValidationOptions { pub duplicate_key_column: Option<String>, pub duplicate_policy: DuplicatePolicy }` (default: None/Warn).
  - `RowStatus { Ready, Warning, Error, Skipped }`; `RowValidation { pub row_index: u32, pub status: RowStatus, pub export_sequence: Option<u32>, pub planned_name: Option<String>, pub issues: Vec<Issue> }`; `ValidationReport { pub rows: Vec<RowValidation>, pub ready: u32, pub warning: u32, pub error: u32, pub skipped: u32 }`.
  - `validate_rows(template: &Template, dataset: &Dataset, mapping: &Mapping, naming_pattern: &str, fonts: &FontBook, assets: &dyn AssetProvider, data_dir: Option<&Path>, opts: &ValidationOptions) -> ValidationReport`.
  - **Aturan (pin):** pola nama divalidasi dulu (`validate_pattern` → `Err` diteruskan sebagai panic? tidak: pola tidak valid → semua baris Error `InvalidTemplate` dengan satu issue per baris). Urutan baris = urutan dataset. `export_sequence` (0-based) bertambah hanya untuk baris yang akhirnya `Ready`/`Warning`; baris `Skipped`/`Error` → `export_sequence = None`, `planned_name = None`. Duplikat: bila `duplicate_key_column` diisi, nilai kolom (setelah trim, case-insensitive, kosong tidak dihitung) yang sudah muncul → `Warning` `DuplicateKey` atau `Skipped` (policy `Skip`) pada kemunculan berikutnya. `planned_name` = `render_filename(naming_pattern, row.index, lookup_for(&rd, mapping))`; gagal (`UnknownToken`/`InvalidTemplate`) → issue Error & baris Error. Issue `plan_page` digabung; ada Error → `Error`, hanya Warning/Info → `Warning`, tidak ada → `Ready`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/validate.rs`

```rust
// dataset 4 baris: (1) "Budi"/"001" normal, (2) nama panjang 120 char, (3) nama kosong, (4) skipped=true
#[test]
fn counts_sequences_and_contiguous_numbering() {
    let (ds, t, fonts, assets) = fixture();
    let mut mapping = Mapping::new();
    mapping.insert("nama".into(), "nama".into());
    let report = validate_rows(&t, &ds, &mapping, "{nama}_{nomor}.pdf", &fonts, &assets, None, &ValidationOptions::default());
    assert_eq!((report.ready, report.warning, report.error, report.skipped), (1, 1, 1, 1));
    let seq: Vec<_> = report.rows.iter().map(|r| (r.status, r.export_sequence, r.planned_name.clone())).collect();
    assert_eq!(seq[0], (RowStatus::Ready, Some(0), Some("Budi_0001.pdf".into())));
    assert_eq!(seq[1].0, RowStatus::Warning); assert_eq!(seq[1].1, Some(1));
    assert_eq!(seq[2].0, RowStatus::Error); assert_eq!(seq[2].1, None);
    assert_eq!(seq[3].0, RowStatus::Skipped); assert_eq!(seq[3].1, None);
    assert!(report.rows[1].issues.iter().any(|i| i.code == Code::TextOverflow));
    assert!(report.rows[2].issues.iter().any(|i| i.code == Code::MissingRequiredValue));
    assert!(report.rows[0].planned_name.as_deref().unwrap().ends_with(".pdf"));
}

#[test]
fn duplicates_follow_policy_and_mapping_redirects() {
    let (ds, t, fonts, assets) = fixture();
    let mut mapping = Mapping::new();
    mapping.insert("nama".into(), "nama_lengkap".into()); // kolom nama_lengkap tidak ada → UnknownToken
    let r = validate_rows(&t, &ds, &mapping, "{nama}.pdf", &fonts, &assets, None, &ValidationOptions::default());
    assert!(r.rows[0].issues.iter().any(|i| i.code == Code::UnknownToken));
    let (ds2, t2, f2, a2) = fixture_dupes(); // dua baris ber-nim "001"
    let opts = ValidationOptions { duplicate_key_column: Some("nim".into()), duplicate_policy: DuplicatePolicy::Warn };
    let r2 = validate_rows(&t2, &ds2, &Mapping::new(), "{nim}.pdf", &f2, &a2, None, &opts);
    assert_eq!(r2.rows[1].status, RowStatus::Warning);
    assert!(r2.rows[1].issues.iter().any(|i| i.code == Code::DuplicateKey));
    let opts = ValidationOptions { duplicate_key_column: Some("nim".into()), duplicate_policy: DuplicatePolicy::Skip };
    let r3 = validate_rows(&t2, &ds2, &Mapping::new(), "{nim}.pdf", &f2, &a2, None, &opts);
    assert_eq!(r3.rows[1].status, RowStatus::Skipped);
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test validate` → FAIL.
- [ ] **Step 3: Implementasi** — `validate.rs`; kumpulkan dulu status dasar tiap baris (skipped → Error? urutan: skipped sumber dulu, lalu duplikat, lalu issue perencanaan & penamaan), baru beri `export_sequence` berurutan pada yang lolos. `planned_name` memakai `row_data` dengan `export_sequence` final.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test validate` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add deterministic row validation and export sequencing"`

---

### Task 13: `PdfBackend` + backend terpilih (default: krilla)

**Files:**
- Create: `crates/certiforge-core/src/pdf/mod.rs`, `src/pdf/krilla_backend.rs`, `crates/certiforge-core/tests/pdf.rs`
- Modify: `Cargo.toml` core (`krilla = "=0.8.2"` atau sesuai ADR 0001; dev `lopdf = "0.38"`), `src/lib.rs`

**Interfaces:**
- Consumes: `PagePlan`, `PageElement`, `FontBook`, `Mm100`, `CoreError`; hasil ADR 0001.
- Produces:
  - `PdfBackend: Send + Sync { fn render_pdf(&self, pages: &mut dyn Iterator<Item = CoreResult<PagePlan>>, out: &mut dyn Write) -> CoreResult<()> }` — halaman ditulis berurutan; error dari iterator atau dari backend menghentikan penulisan dan dikembalikan.
  - `KrillaBackend::new(fonts: Arc<FontBook>) -> KrillaBackend` (mengimplementasikan `PdfBackend`). **Jika ADR 0001 memilih Typst/printpdf:** implementasikan backend itu di file `src/pdf/<engine>_backend.rs` dengan trait yang sama, nama konstruktor `new(fonts: Arc<FontBook>)`, dan test yang sama; layout dari `PagePlan` diterjemahkan ke primitif backend (untuk Typst: bangun dokumen dari elemen `PagePlan` yang sudah terposisi, bukan markup pengguna).
  - Konversi mm→pt **hanya** di backend (`Mm100::to_pt`); `PagePlan` tetap mm. Aturan gambar: `Text` digambar per glyph pada `(x + glyph.x_pt, y + baseline_y_pt)`, warna `color`; `Qr` gambar rect latar `background` selebar kotak lalu `rects` dengan `foreground`; `Image` gambar `RasterImage` memenuhi kotak `x,y,w,h`; `rotation` (1/100 derajat) memutar elemen terhadap pusat kotak untuk teks/QR/gambar; latar halaman digambar penuh 0..page. Font di-embed subset oleh backend. Semua koordinat asal kiri-atas.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/pdf.rs`

```rust
use std::sync::Arc;
use certiforge_core::*;
use certiforge_core::pdf::*;

fn plan(t: &Template, row: &RowData, fonts: &Arc<FontBook>, assets: &MemoryAssets) -> PagePlan {
    plan_page(t, row, &PlanContext { fonts, assets, data_dir: None, mapping: &Mapping::new() })
}
fn media_box(pdf: &[u8]) -> (f32, f32) {
    let doc = lopdf::Document::load_mem(pdf).unwrap();
    let page_id = *doc.get_pages().values().next().unwrap();
    let m = doc.get_dictionary(page_id).unwrap().get(b"MediaBox").unwrap().as_array().unwrap();
    (m[2].as_float().unwrap(), m[3].as_float().unwrap())
}

#[test]
fn renders_f4_page_with_all_elements() {
    let fonts = Arc::new(FontBook::bundled());
    let assets = fixture_assets();
    let t = sample_template();
    let r = row_fixture(&[("nama", "Budi Santoso"), ("foto", "")]);
    let backend = KrillaBackend::new(fonts.clone());
    let mut out = Vec::new();
    backend.render_pdf(&mut [Ok(plan(&t, &r, &fonts, &assets))].into_iter(), &mut out).unwrap();
    assert!(out.starts_with(b"%PDF-"));
    let (w, h) = media_box(&out);
    assert!((w - 609.4488).abs() < 0.05 && (h - 935.4331).abs() < 0.05);
    assert_eq!(lopdf::Document::load_mem(&out).unwrap().get_pages().len(), 1);
}

#[test]
fn renders_multiple_pages_in_order_and_sizes_from_page_spec() {
    let fonts = Arc::new(FontBook::bundled());
    let assets = fixture_assets();
    let mut t = sample_template();
    t.page = PageSpec { width: Mm100::mm(210), height: Mm100::mm(297), margin: Mm100::mm(10) };
    let backend = KrillaBackend::new(fonts.clone());
    let mut out = Vec::new();
    let mut pages = (0..3).map(|i| Ok(plan(&t, &row_fixture(&[("nama", &format!("Tamu {i}")), ("foto", "")]), &fonts, &assets)));
    backend.render_pdf(&mut pages, &mut out).unwrap();
    let doc = lopdf::Document::load_mem(&out).unwrap();
    assert_eq!(doc.get_pages().len(), 3);
    let (w, h) = media_box(&out);
    assert!((w - 595.2756).abs() < 0.05 && (h - 841.8898).abs() < 0.05);
}

#[test]
fn propagates_page_errors() {
    let fonts = Arc::new(FontBook::bundled());
    let backend = KrillaBackend::new(fonts);
    let mut out = Vec::new();
    let page = PageSpec { width: Mm100::mm(215), height: Mm100::mm(330), margin: Mm100::mm(10) };
    let mut pages = [Ok(PagePlan::blank_with(page)), Err(CoreError::new(Code::Internal, "boom"))].into_iter();
    assert_eq!(backend.render_pdf(&mut pages, &mut out).unwrap_err().code, Code::Internal);
}
```

(Helper `fixture_assets`/`row_fixture` sama seperti Task 11.)

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test pdf` → FAIL.
- [ ] **Step 3: Implementasi** — `KrillaBackend` membuat `krilla::Document` + `PageSettings` dengan ukuran `page.width.to_pt()`, `page.height.to_pt()`; memuat font dari `FontBook::font_data` sesuai `font_family/weight/italic` per elemen, menulis glyph (`KrillaGlyph`) dengan `glyph_id` + posisi/advance dari `TextLayout`; menggambar latar & gambar (`Image` krilla dari JPEG/PNG), QR rect, transform rotasi. Konversi koordinat: origin kiri-atas di krilla (sesuai docs 0.8) — verifikasi dengan golden raster Task 15. Catat pemetaan `LayoutGlyph → KrillaGlyph` di komentar modul dan ADR 0001.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test pdf` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add pdf backend trait and krilla renderer"`

---

### Task 14: Rasterisasi PDF (PDFium) + informasi halaman

**Files:**
- Create: `resources/pdfium/README.md`, `scripts/fetch-pdfium.ps1`, `crates/certiforge-core/src/raster.rs`, `crates/certiforge-core/tests/raster.rs`, `crates/certiforge-core/tests/fixtures/pdf/encrypted.pdf` (dibuat sekali dengan `qpdf --encrypt owner user 256 --` dari PDF 1 halaman; commit)
- Modify: `Cargo.toml` core (`pdfium-render = "=0.9.8"`), `src/lib.rs`

**Interfaces:**
- Consumes: `Mm100`, `limits::*`, `CoreError`, `Code`.
- Produces:
  - `scripts/fetch-pdfium.ps1` — mengunduh arsip `pdfium-win-x64.tgz` dari `bblanchon/pdfium-binaries` rilis `chromium/8244`, verifikasi SHA-256 yang dipin di skrip, ekstrak `pdfium.dll` ke `resources/pdfium/`, salin `LICENSE` + folder `licenses/` ke `resources/pdfium/`. CI memanggil ini sebelum test raster.
  - `PageSizeMm { pub width: Mm100, pub height: Mm100 }`; `PdfInfo { pub page_count: u32, pub pages: Vec<PageSizeMm> }`; `RenderedPage { pub png: Vec<u8>, pub width_px: u32, pub height_px: u32 }`.
  - `pdf_info(bytes: &[u8]) -> CoreResult<PdfInfo>` — > `MAX_PDF_BYTES` → `PdfTooLarge`; terenkripsi/butuh password → `PdfEncrypted`; > 0 halaman; halaman mana pun > `MAX_PAGE_MM` (600 mm) → `LimitExceeded`; rusak → `UnsupportedFormat`.
  - `rasterize_pdf_page(bytes: &[u8], page_index: u32, dpi: u32) -> CoreResult<RenderedPage>` — indeks di luar rentang → `PdfPageOutOfRange`; `dpi` di-clamp 36..=600; batas piksel output ≤ `MAX_IMAGE_PIXELS`.
  - `rasterize_pdf_page_to_width(bytes: &[u8], page_index: u32, target_width_px: u32) -> CoreResult<RenderedPage>` — lebar hasil = `target_width_px` (dipakai pratinjau 1400 px).
  - Pemuatan PDFium: `pdfium-render` `bind_to_library` dari env `PDFIUM_DLL_PATH` atau `resources/pdfium/pdfium.dll` (relatif root workspace via `CARGO_MANIFEST_DIR/../../resources/pdfium`), sekali via `OnceLock`; gagal muat → `CoreError` `Internal` dengan pesan jelas. `resources/pdfium/` masuk `.gitignore` kecuali `README.md` (dll diambil skrip; CI cache).

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/raster.rs`

```rust
use certiforge_core::*;
use certiforge_core::raster::*;
use certiforge_core::pdf::*;
use std::sync::Arc;

fn generated_pdf(page: PageSpec) -> Vec<u8> {
    let fonts = Arc::new(FontBook::bundled());
    let backend = KrillaBackend::new(fonts);
    let plan = PagePlan::blank_with(page);
    let mut out = Vec::new();
    backend.render_pdf(&mut [Ok(plan)].into_iter(), &mut out).unwrap();
    out
}

#[test]
fn pdf_info_and_png_dimensions() {
    let pdf = generated_pdf(PageSpec { width: Mm100::mm(210), height: Mm100::mm(297), margin: Mm100::mm(10) });
    let info = pdf_info(&pdf).unwrap();
    assert_eq!(info.page_count, 1);
    assert!((info.pages[0].width.0 - 21000).abs() <= 50 && (info.pages[0].height.0 - 29700).abs() <= 50);
    let r96 = rasterize_pdf_page(&pdf, 0, 96).unwrap();
    assert!(r96.png.starts_with(&[0x89, b'P', b'N', b'G']));
    assert!((r96.width_px as i32 - 794).abs() <= 2 && (r96.height_px as i32 - 1123).abs() <= 2);
    let r300 = rasterize_pdf_page(&pdf, 0, 300).unwrap();
    assert!((r300.width_px as i32 - 2480).abs() <= 2 && (r300.height_px as i32 - 3508).abs() <= 2);
    let rw = rasterize_pdf_page_to_width(&pdf, 0, 1400).unwrap();
    assert_eq!(rw.width_px, 1400);
}

#[test]
fn rejects_bad_pdfs_with_specific_codes() {
    let pdf = generated_pdf(PageSpec { width: Mm100::mm(210), height: Mm100::mm(297), margin: Mm100::mm(10) });
    assert_eq!(rasterize_pdf_page(&pdf, 5, 72).unwrap_err().code, Code::PdfPageOutOfRange);
    let big = generated_pdf(PageSpec { width: Mm100::mm(700), height: Mm100::mm(297), margin: Mm100::mm(10) });
    assert_eq!(pdf_info(&big).unwrap_err().code, Code::LimitExceeded);
    let enc = include_bytes!("fixtures/pdf/encrypted.pdf");
    assert_eq!(pdf_info(enc).unwrap_err().code, Code::PdfEncrypted);
    assert_eq!(pdf_info(b"not a pdf").unwrap_err().code, Code::UnsupportedFormat);
    let huge = vec![0u8; certiforge_core::limits::MAX_PDF_BYTES as usize + 1];
    assert_eq!(pdf_info(&huge).unwrap_err().code, Code::PdfTooLarge);
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `pwsh scripts/fetch-pdfium.ps1`; `cargo nextest run -p certiforge-core --test raster` → FAIL.
- [ ] **Step 3: Implementasi** — `raster.rs` membungkus `pdfium-render`: `Pdfium::bind_to_library`, `load_pdf_from_byte_slice(bytes, None)` (password kosong; `PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError)`/`InvalidPassword` → `PdfEncrypted`), baca ukuran halaman (`page.width()`/`height()` dalam poin → `Mm100::from_pt`), render ke bitmap RGBA lalu encode PNG via `image` (`PngEncoder`). `fetch-pdfium.ps1`: `Invoke-WebRequest`, `Get-FileHash -Algorithm SHA256` bandingkan konstanta, `tar -xzf`, salin file.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test raster` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add pdfium rasterizer with page info and input limits"`

---

### Task 15: Pipeline pratinjau (PDF asli → PNG) + golden raster & decode QR

**Files:**
- Create: `crates/certiforge-core/src/preview.rs`, `crates/certiforge-core/tests/preview.rs`, `crates/certiforge-core/tests/fixtures/golden/` (diisi saat blessing)
- Modify: `src/lib.rs`; dev `rxing` sudah ada, `png` lewat `image`

**Interfaces:**
- Consumes: `plan_page`, `KrillaBackend`, `raster::{rasterize_pdf_page, rasterize_pdf_page_to_width}`, `FontBook`, `AssetProvider`, `Mapping`.
- Produces:
  - `PreviewOutput { pub png: Vec<u8>, pub width_px: u32, pub height_px: u32, pub issues: Vec<Issue> }`.
  - `render_preview(template: &Template, row: &RowData, fonts: &FontBook, assets: &dyn AssetProvider, data_dir: Option<&Path>, mapping: &Mapping) -> CoreResult<PreviewOutput>` — `plan_page` → `KrillaBackend::render_pdf` (1 halaman) → `rasterize_pdf_page_to_width(…, 1400)` → PNG; `issues` dari rencana.
  - `render_pdf_for_row(template, row, fonts, assets, data_dir, mapping) -> CoreResult<(Vec<u8>, Vec<Issue>)>` (helper yang juga dipakai batch/CLI).

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/preview.rs`

```rust
use certiforge_core::*;
use certiforge_core::preview::*;

fn render(case: &str) -> (Vec<u8>, Vec<Issue>) {
    let fonts = Arc::new(FontBook::bundled());
    let assets = fixture_assets();
    let (t, r) = golden_case(case); // membangun Template + RowData per kasus
    let out = render_preview(&t, &r, &fonts, &assets, None, &Mapping::new()).unwrap();
    assert!(out.png.starts_with(&[0x89, b'P', b'N', b'G']));
    (out.png, out.issues)
}

#[test]
fn preview_is_png_and_qr_decodes() {
    let (png, _) = render("qr");
    let img = image::load_from_memory(&png).unwrap().to_luma8();
    let mut hints = rxing::helpers::detector::DecodeHints::default();
    hints.TryHarder = Some(true);
    let text = rxing::helpers::detect::detect(&mut img, &hints).unwrap().getText().to_string();
    assert_eq!(text, "https://contoh.ac.id/verify/0001");
}

#[test]
fn golden_rasters_match_blessed_images() {
    for case in ["short_name", "long_shrink", "overflow_ellipsis", "wrap_two_lines", "diacritics_gelar", "qr", "image_cover", "rotated_text", "f4_vs_a4"] {
        let (png, _) = render(case);
        let rendered = image::load_from_memory(&png).unwrap().to_rgb8();
        let _ = &rendered;
        assert_golden(case, &rendered); // UPDATE_GOLDEN=1 menulis file; selain itu mean abs diff <= 1.0 & max <= 8 per kanal
    }
}

#[test]
fn missing_image_warns_but_still_renders() {
    let (_, issues) = render("missing_image");
    assert!(issues.iter().any(|i| i.code == Code::ImageMissing && i.severity == Severity::Warning));
}
```

(`golden_case` & `assert_golden` adalah helper test di file yang sama; `assert_golden` membandingkan dengan `tests/fixtures/golden/<case>.png` dan menulis file bila env `UPDATE_GOLDEN=1`.)

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test preview` → FAIL.
- [ ] **Step 3: Implementasi** — `preview.rs`. Untuk golden: jalankan sekali `UPDATE_GOLDEN=1 cargo nextest run -p certiforge-core --test preview`, **periksa visual tiap PNG** (posisi teks, QR tidak terpotong, latar penuh, teks terotasi benar), baru commit hasil blessing sebagai fixture. Jika posisi meleset, perbaiki backend Task 13, bukan golden-nya.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test preview` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add preview pipeline with golden raster and qr decode tests"`

---

### Task 16: Mesin batch — paralel, pause/cancel, nama unik, tulis atomik, ZIP, gabungan, laporan

**Files:**
- Create: `crates/certiforge-core/src/batch/mod.rs`, `src/batch/report.rs`, `crates/certiforge-core/tests/batch.rs`
- Modify: `Cargo.toml` core (`rayon = "1"`, `fs2 = "0.4"` untuk ruang disk), `src/lib.rs`

**Interfaces:**
- Consumes: `PdfBackend`/`KrillaBackend`, `plan_page`, `assign_unique_names`, `RowData`, `FontBook`, `AssetProvider`, `Mapping`, `limits::*`, `zip`.
- Produces:
  - `ConflictPolicy { Rename, Overwrite, Skip }`; `BatchSpec { pub output_dir: PathBuf, pub naming_pattern: String, pub create_zip: bool, pub combine_pdf: bool, pub zip_name: String, pub conflict_policy: ConflictPolicy }`.
  - `BatchRow { pub row_index: u32, pub export_sequence: u32, pub planned_name: String, pub data: RowData }`.
  - `BatchContext<'a> { pub template: &'a Template, pub fonts: &'a FontBook, pub assets: &'a dyn AssetProvider, pub data_dir: Option<&'a Path>, pub mapping: &'a Mapping, pub backend: &'a dyn PdfBackend }`.
  - `RowOutcome { pub row_index: u32, pub file_name: Option<String>, pub status: RowStatus, pub code: Option<Code>, pub message: Option<String> }`.
  - `BatchReport { pub written: u32, pub failed: u32, pub skipped: u32, pub cancelled: bool, pub aborted_early: bool, pub files: Vec<RowOutcome>, pub zip_path: Option<PathBuf>, pub combined_pdf_path: Option<PathBuf>, pub report_csv_path: PathBuf }`.
  - `BatchEvent { Started { total: u32 }, Progress { done: u32, failed: u32, current: String }, Paused, Finished(BatchReport) }` — `Progress.done` = jumlah baris selesai diproses (berhasil+gagal+dilewati) dalam run ini; event hanya dikirim dari thread pemanggil lewat `on_event` (dipanggil serial) atau thread koordinator.
  - `BatchControl` (`paused: AtomicBool`, `cancelled: AtomicBool`; `new()`, `pause()`, `resume()`, `cancel()`, `is_cancelled() -> bool`, `wait_if_paused(&self) -> bool` mengembalikan `false` bila dibatalkan saat menunggu).
  - `run_batch(ctx: &BatchContext, rows: &[BatchRow], spec: &BatchSpec, control: &BatchControl, on_event: &(dyn Fn(BatchEvent) + Sync)) -> CoreResult<BatchReport>`.
  - **Semantik (pin, sesuai spec §6.7):**
    1. Nama: kandidat = `rows[i].planned_name` (dari validasi) → `assign_unique_names(&candidates, &existing_lower)` untuk `Rename`; untuk `Overwrite`/`Skip` pakai `HashSet::new()` (hanya dedupe intra-batch) lalu per baris periksa keberadaan nama di disk (case-insensitive); `Skip` → `RowOutcome { status: Skipped }`; `Overwrite` → timpa; `Rename` → sufiks `_2…` (lewat `assign_unique_names` dengan `existing_lower`). Semua nama dihitung **sebelum** penulisan.
    2. Tiap baris: `plan_page` → jika ada issue `Severity::Error` → baris gagal (tidak ada PDF). Jika tidak → `backend.render_pdf` 1 halaman → tulis `<final>.part` di `output_dir` → `sync_all` → `fs::rename` ke `<final>`. Error → hapus `.part`, `RowOutcome` gagal dengan `code` + `message`.
    3. Worker pool: `rayon::ThreadPoolBuilder::new().num_threads((available_parallelism - 1).clamp(2, 8))`; tiap baris memeriksa `control.wait_if_paused()` (emit `Paused` sekali saat mulai menunggu) dan `is_cancelled()`. Batal → baris yang belum mulai tidak diproses; hasil parsial dikembalikan dengan `cancelled = true`.
    4. Kegagalan sistematis: 3 kegagalan berturut-turut dengan `Code::Io | DiskFull` → hentikan antrean, `aborted_early = true`.
    5. `combine_pdf`: tulis `gabungan.pdf` (nama tetap, konflik mengikuti `conflict_policy`; `.part` → rename) berisi halaman semua `rows` yang lolos perencanaan dalam urutan `export_sequence` — dirender streaming lewat iterator `backend.render_pdf`; baris gagal rencana dicatat gagal di laporan (walau file per-barisnya belum tentu gagal). `combined_pdf_path = Some(...)` hanya bila berhasil ditulis.
    6. `create_zip`: tulis `<zip_name>.part` berisi PDF per-baris yang berhasil di run ini (nama final) + `gabungan.pdf` bila ada + `laporan-ekspor.csv`; rename ke `<zip_name>.zip` (nama disanitasi dengan `sanitize_component`, suffix `.zip`). Bila dibatalkan/gagal, `.part` dihapus dan `zip_path = None`. Streaming lewat `zip::ZipWriter` (tanpa buffer seluruh arsip).
    7. Laporan `laporan-ekspor.csv` (UTF-8 BOM; header `baris,nama_berkas,status,pesan`; status `berhasil|gagal|dilewati`; urutan `row_index` menaik; sel diawali `= + - @ \t \r` diberi awalan `'`), ditulis atomik di `output_dir`; `report_csv_path = output_dir.join("laporan-ekspor.csv")`. Laporan ditulis juga saat `cancelled`/`aborted_early` (hanya baris yang diproses).
    8. Sebelum mulai: `output_dir` harus ada & bisa ditulis (uji buat+hapus file probe) → `NotFound`/`Io`; `rows` kosong → laporan kosong.
  - `estimate_output_bytes(sample_pdf: &[u8], row_count: u32, zip: bool) -> u64` = `sample_pdf.len() × row_count × (1.15 jika zip else 1.05)`; `preflight_disk(output_dir: &Path, estimated_bytes: u64) -> CoreResult<()>` — `fs2::available_space` < estimated → `DiskFull`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-core/tests/batch.rs`

```rust
fn rows_fixture(valid: usize, bad_qr: bool) -> Vec<BatchRow> { /* valid rows nama "Tamu 1.." + opsional 1 baris dengan QR sangat panjang (Error QrTooLong) */ }
fn run(dir: &Path, rows: &[BatchRow], spec_edit: impl FnOnce(&mut BatchSpec), control: &BatchControl, events: &(dyn Fn(BatchEvent) + Sync)) -> BatchReport { /* ctx + run_batch */ }

#[test]
fn writes_pdfs_zip_combined_and_report() {
    let dir = tempfile::tempdir().unwrap();
    let mut spec = base_spec(dir.path());
    spec.create_zip = true; spec.combine_pdf = true;
    let report = run(dir.path(), &rows_fixture(4, false), |_| {}, &BatchControl::new(), &|_| {});
    assert_eq!((report.written, report.failed, report.skipped), (4, 0, 0));
    for i in 1..=4 { assert!(dir.path().join(format!("Tamu {i}_000{i}.pdf")).exists()); }
    assert_eq!(lopdf::Document::load_mem(&std::fs::read(dir.path().join("gabungan.pdf")).unwrap()).unwrap().get_pages().len(), 4);
    let zip = std::fs::File::open(report.zip_path.as_ref().unwrap()).unwrap();
    let names: Vec<String> = zip::ZipArchive::new(zip).unwrap().file_names().cloned().collect();
    assert!(names.contains(&"gabungan.pdf".to_string()) && names.contains(&"laporan-ekspor.csv".to_string()));
    assert!(names.contains(&"Tamu 1_0001.pdf".to_string()));
    let csv = std::fs::read_to_string(&report.report_csv_path).unwrap();
    assert!(csv.starts_with('\u{FEFF}') && csv.contains("baris,nama_berkas,status,pesan") && csv.contains("berhasil"));
    assert!(std::fs::read_dir(dir.path()).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".part")));
}

#[test]
fn conflict_policies_and_case_insensitive_existing() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("tamu 1_0001.pdf"), b"lama").unwrap();
    let r = run(dir.path(), &rows_fixture(2, false), |s| { s.create_zip = false; s.conflict_policy = ConflictPolicy::Rename; }, &BatchControl::new(), &|_| {});
    assert_eq!(r.written, 2);
    assert_eq!(std::fs::read(dir.path().join("tamu 1_0001.pdf")).unwrap(), b"lama");
    assert!(dir.path().join("Tamu 1_0001_2.pdf").exists());
    let r = run(dir.path(), &rows_fixture(1, false), |s| { s.create_zip = false; s.conflict_policy = ConflictPolicy::Overwrite; }, &BatchControl::new(), &|_| {});
    assert!(std::fs::read(dir.path().join("Tamu 1_0001.pdf")).unwrap().starts_with(b"%PDF-"));
    let r = run(dir.path(), &rows_fixture(1, false), |s| s.conflict_policy = ConflictPolicy::Skip, &BatchControl::new(), &|_| {});
    assert_eq!((r.written, r.skipped), (0, 1));
}

#[test]
fn isolated_row_failure_does_not_abort_batch() {
    let dir = tempfile::tempdir().unwrap();
    let r = run(dir.path(), &rows_fixture(3, true), |_| {}, &BatchControl::new(), &|_| {});
    assert_eq!((r.written, r.failed), (3, 1));
    assert!(r.files.iter().any(|f| f.status == RowStatus::Error && f.code == Some(Code::QrTooLong)));
    assert!(std::fs::read_dir(dir.path()).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".part")));
}

#[test]
fn cancel_and_pause_resume() {
    let dir = tempfile::tempdir().unwrap();
    let control = BatchControl::new();
    let r = run(dir.path(), &rows_fixture(6, false), |s| { s.create_zip = true; }, &control, &|ev| {
        if let BatchEvent::Progress { done: 2, .. } = ev { control.cancel(); }
    });
    assert!(r.cancelled);
    assert!(r.written < 6);
    assert!(r.zip_path.is_none());
    assert!(r.written >= 2);
    assert!(std::fs::read_dir(dir.path()).unwrap().all(|e| {
        let name = e.unwrap().file_name().to_string_lossy().into_owned();
        !name.ends_with(".part") && !name.ends_with(".zip")
    }));

    let dir2 = tempfile::tempdir().unwrap();
    let c2 = BatchControl::new();
    std::thread::scope(|s| {
        let c2 = &c2;
        s.spawn(move || {
            while !c2.paused.load(std::sync::atomic::Ordering::SeqCst) { std::thread::yield_now(); }
            std::thread::sleep(std::time::Duration::from_millis(30));
            c2.resume();
        });
        let r = run(dir2.path(), &rows_fixture(4, false), |_| {}, c2, &|ev| if let BatchEvent::Progress { done: 1, .. } = ev { c2.pause(); });
        assert_eq!((r.written, r.failed, r.cancelled), (4, 0, false));
    });
}

#[test]
fn stops_after_three_consecutive_io_failures() {
    let dir = tempfile::tempdir().unwrap();
    for i in 1..=3 { std::fs::create_dir(dir.path().join(format!("Tamu {i}_000{i}.pdf"))).unwrap(); } // rename ke direktori gagal
    let r = run(dir.path(), &rows_fixture(5, false), |_| {}, &BatchControl::new(), &|_| {});
    assert!(r.aborted_early);
    assert_eq!(r.failed, 3);
    assert_eq!(r.files.len(), 3);
    assert!(!dir.path().join("Tamu 4_0004.pdf").exists());
}

#[test]
fn report_neutralizes_formula_injection_and_preflight_estimates() {
    // rows dengan nama "=HYPERLINK(\"http://x\")" → sel laporan diawali "'="
    // estimate_output_bytes(&[0u8; 1000], 100, true) == 115_000 (dibulatkan ke atas)
    // preflight_disk(output_dir, u64::MAX) → Err(DiskFull)
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test batch` → FAIL.
- [ ] **Step 3: Implementasi** — `batch/mod.rs` + `batch/report.rs` (tulis CSV BOM + netralisasi sel, `zip_writer` streaming dengan zip 9 `ZipWriter`; nama entri ZIP memakai `/`). Gunakan `rayon::scope`/`par_iter` untuk per-baris, lalu fase ZIP/gabungan/laporan berurutan. `on_event` diserialkan lewat `Mutex` atau hanya dipanggil dari thread koordinator (rekomendasi: worker mengirim hasil via channel ke koordinator yang memanggil `on_event`, sehingga `Fn` tak perlu `Sync` untuk state internal).
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test batch` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(core): add parallel batch engine with pause/cancel, atomic writes, zip and report"`

---

### Task 17: CLI headless (`validate`, `generate`, `preview`, `bench`) + bench criterion

**Files:**
- Create: `crates/certiforge-cli/Cargo.toml`, `crates/certiforge-cli/src/main.rs`, `crates/certiforge-cli/tests/cli.rs`, `crates/certiforge-core/benches/core_bench.rs`
- Modify: root `Cargo.toml` (member `crates/certiforge-cli`; core `[[bench]] name = "core_bench" harness = false`), core `Cargo.toml` dev `criterion = "0.8"`, cli dev `assert_cmd = "2"`, `predicates = "3"`, `tempfile`

**Interfaces:**
- Consumes: seluruh API publik `certiforge-core` (project, ingest, validate, preview, batch).
- Produces: binary `certiforge` (clap derive):
  - `certiforge validate --project <ckproj> --data <path> [--json]` — exit 0 bila tidak ada Error, exit 1 bila ada Error (cetak ringkasan `siap=… perhatian=… error=… dilewati=…`; `--json` mencetak `ValidationReport`).
  - `certiforge generate --project <ckproj> --data <path> --out <dir> [--zip] [--combine] [--conflict rename|overwrite|skip] [--limit N]` — memakai `export.namingPattern` dari proyek; exit 0 bila `failed == 0`, exit 1 bila ada baris gagal, exit 2 untuk error argumen/IO; cetak ringkasan.
  - `certiforge preview --project <ckproj> --data <path> --row <index> --out <png>` — `row` = `row_index` sumber; exit 0.
  - `certiforge bench --project <ckproj> --data <path> --rows <N>` — generate N baris (siklik data) ke direktori temp tanpa ZIP, cetak satu baris JSON `{"rows":N,"total_ms":…,"ms_per_doc":…,"pdf_bytes_avg":…}`.
  - CLI memuat paket proyek (`read_ckproj`), memakai `MemoryAssets` dari paket + `DirAssets` untuk gambar kolom? **Pin:** gambar kolom relatif terhadap folder file data (`data_dir = path.parent()`).

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-cli/tests/cli.rs`

```rust
use assert_cmd::Command;
fn fixture() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) { /* tulis project.ckproj via core API + peserta.csv 3 baris */ }

#[test]
fn generate_writes_pdfs_zip_and_report() {
    let (dir, proj, csv) = fixture();
    let out = dir.path().join("out"); std::fs::create_dir_all(&out).unwrap();
    Command::cargo_bin("certiforge").unwrap()
        .args(["generate", "--project", proj.to_str().unwrap(), "--data", csv.to_str().unwrap(), "--out", out.to_str().unwrap(), "--zip"])
        .assert().success().stdout(predicates::str::contains("berhasil=3"));
    assert_eq!(std::fs::read_dir(&out).unwrap().filter(|e| e.as_ref().unwrap().path().extension().map(|x| x == "pdf").unwrap_or(false)).count(), 3);
    assert!(std::fs::read_dir(&out).unwrap().any(|e| e.unwrap().path().extension().map(|x| x == "zip").unwrap_or(false)));
}

#[test]
fn validate_and_preview_and_bench() {
    let (dir, proj, csv) = fixture();
    Command::cargo_bin("certiforge").unwrap()
        .args(["validate", "--project", proj.to_str().unwrap(), "--data", csv.to_str().unwrap(), "--json"])
        .assert().success().stdout(predicates::str::contains("\"ready\""));
    let png = dir.path().join("p.png");
    Command::cargo_bin("certiforge").unwrap()
        .args(["preview", "--project", proj.to_str().unwrap(), "--data", csv.to_str().unwrap(), "--row", "2", "--out", png.to_str().unwrap()])
        .assert().success();
    assert!(std::fs::read(&png).unwrap().starts_with(&[0x89, b'P', b'N', b'G']));
    Command::cargo_bin("certiforge").unwrap()
        .args(["bench", "--project", proj.to_str().unwrap(), "--data", csv.to_str().unwrap(), "--rows", "12"])
        .assert().success().stdout(predicates::str::contains("\"rows\":12"));
}

#[test]
fn bad_project_exits_nonzero_with_readable_error() {
    let (dir, _, csv) = fixture();
    let bad = dir.path().join("bad.ckproj"); std::fs::write(&bad, b"not a zip").unwrap();
    Command::cargo_bin("certiforge").unwrap()
        .args(["validate", "--project", bad.to_str().unwrap(), "--data", csv.to_str().unwrap()])
        .assert().failure().stderr(predicates::str::contains("UnsupportedFormat").or(predicates::str::contains("gagal membaca")));
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-cli --test cli` → FAIL.
- [ ] **Step 3: Implementasi** — `main.rs` clap derive; fungsi `load_project_and_dataset(project, data) -> (ProjectPackage, Dataset)`; `generate` memvalidasi lalu memanggil `run_batch` dengan `BatchRow` dari `ValidationReport` (baris Ready/Warning) dan `KrillaBackend`; `bench` mengulang baris fixture secara siklikal lalu mencetak JSON. `benches/core_bench.rs` (criterion): grup `layout_text` (1 panggilan) dan `render_pdf` (1 halaman F4 lewat `KrillaBackend`), `criterion_group!`/`criterion_main!`.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-cli --test cli` → PASS; `cargo bench -p certiforge-core --no-run` → sukses kompilasi.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(cli): add headless validate/generate/preview/bench commands and criterion benches"`

---

## M4/M5 — Aplikasi Tauri, Editor, Wizard

### Task 18: Shell Tauri 2 + konfigurasi keamanan + error envelope + i18n skeleton

**Files:**
- Create: `crates/certiforge-app/{Cargo.toml, build.rs, tauri.conf.json, capabilities/main.json, src/main.rs, src/lib.rs, src/error.rs}`, `crates/certiforge-app/tests/config_security.rs`; frontend: `package.json`, `pnpm-lock.yaml`, `index.html`, `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `vitest.config.ts`, `src/main.ts`, `src/App.svelte`, `src/app.css`, `src/lib/ipc/errors.ts`, `src/lib/ipc/errors.test.ts`, `src/lib/i18n/{id.ts, en.ts, index.ts, i18n.test.ts}`
- Modify: root `Cargo.toml` (member `crates/certiforge-app`), `.github/workflows/ci.yml` (tambah job frontend: pnpm install --frozen-lockfile, `pnpm check`, `pnpm test`, `pnpm build`)

**Interfaces:**
- Consumes: `certiforge-core`.
- Produces: aplikasi Tauri 2 (`tauri = "2.13"`, `tauri-build = "2"`, plugins `tauri-plugin-dialog`, `tauri-plugin-opener`, `tauri-plugin-log`, `tauri-plugin-single-instance`; JS `@tauri-apps/api ^2.13`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-opener`, Svelte 5.64, Vite 8, TypeScript, Vitest, `@sveltejs/vite-plugin-svelte`). `AppState` awal di `src/lib.rs` (diisi Task 19–20). `src/lib/i18n/index.ts`: `export function t(key: string, vars?: Record<string, string>): string` + `setLocale('id' | 'en')`; katalog `id.ts`/`en.ts` sebagai objek `Record<string, string>` datar (kunci ber-namespace, mis. `wizard.step.layout`). `src/lib/ipc/errors.ts`: `normalizeIpcError(e: unknown): { code: string; message: string }` (menerima `CoreError` dari invoke; fallback `code: 'Internal'`).

- [ ] **Step 1: Tulis test gagal**
  - `crates/certiforge-app/tests/config_security.rs`:

```rust
use std::path::Path;
fn app_dir() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn tauri_config_is_locked_down() {
    let cfg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(app_dir().join("tauri.conf.json")).unwrap()).unwrap();
    assert_eq!(cfg["productName"], "CertiForge");
    assert_eq!(cfg["identifier"], "id.certiforge.app");
    assert_eq!(cfg["app"]["withGlobalTauri"], false);
    let csp = cfg["app"]["security"]["csp"].as_str().unwrap();
    assert!(csp.contains("default-src 'self'") && !csp.contains("unsafe-eval"));
    assert!(!csp.contains("http://") && !csp.contains("https://"), "no remote content in csp: {csp}");
    let win = &cfg["app"]["windows"][0];
    assert_eq!(win["label"], "main");
    assert_eq!((win["minWidth"].as_u64().unwrap(), win["minHeight"].as_u64().unwrap()), (1024, 640));
}

#[test]
fn capability_has_no_fs_permission() {
    let cap: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(app_dir().join("capabilities/main.json")).unwrap()).unwrap();
    let perms: Vec<String> = serde_json::from_value(cap["permissions"].clone()).unwrap();
    assert!(!perms.iter().any(|p| p.starts_with("fs:") || p.contains("fs:default")), "{perms:?}");
    assert!(perms.iter().any(|p| p == "core:default"));
}
```

  - `src/lib/ipc/errors.test.ts`: `normalizeIpcError({ code: 'DiskFull', message: 'x' })` → `{ code: 'DiskFull', message: 'x' }`; `normalizeIpcError(new Error('boom'))` → `{ code: 'Internal', message: 'boom' }`; `normalizeIpcError('str')` → `{ code: 'Internal', message: 'str' }`.
  - `src/lib/i18n/i18n.test.ts` (versi awal): `t('app.name') === 'CertiForge'`; `setLocale('en')` lalu `t('app.name')`; kunci tak dikenal mengembalikan kunci itu sendiri. (Tes paritas lengkap ID↔EN ada di Task 26.)

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-app --test config_security` → FAIL; `pnpm test` → FAIL.

- [ ] **Step 3: Implementasi** — inisialisasi `pnpm` (package.json scripts: `dev`, `dev:e2e` dengan `VITE_IPC_MOCK=1`, `build` = `vite build`, `check` = `svelte-check --tsconfig ./tsconfig.json`, `test` = `vitest run`, `e2e` = `playwright test`). `tauri.conf.json`: `build.frontendDist: "../../dist"`, `devUrl: "http://localhost:1420"`, `beforeDevCommand: "pnpm dev"`, `beforeBuildCommand: "pnpm build"`; window `main` 1280×800, min 1024×640, judul "CertiForge"; `app.security.csp` ketat (`default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; script-src 'self'`; `connect-src 'self' ipc: http://ipc.localhost` bila diperlukan Tauri 2); `withGlobalTauri: false`. `capabilities/main.json`: `windows: ["main"]`, permissions `core:default`, `dialog:default`, `opener:default`, `log:default` — **tanpa `fs`**. `build.rs` `tauri_build::build()`; `src/main.rs` memanggil `certiforge_app::run()`; `src/lib.rs` `tauri::Builder::default()` + plugin + `invoke_handler` kosong dulu. Frontend: `App.svelte` menampilkan judul + `Home` placeholder (Task 24 mengganti); `i18n` katalog ID/EN dengan kunci `app.name`, `app.tagline`, `common.*` yang dipakai sejauh ini. `vite.config.ts`: port 1420 strict, `clearScreen: false`, `envPrefix: ['VITE_', 'TAURI_']`.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-app --test config_security` → PASS; `pnpm install && pnpm test && pnpm check && pnpm build` → PASS; `cargo check -p certiforge-app` → sukses.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(app): scaffold tauri shell with locked-down config and i18n skeleton"`

---

### Task 19: Command aset, proyek, pratinjau (registry aset di state Rust)

**Files:**
- Create: `crates/certiforge-app/src/{state.rs, commands.rs, error.rs}` (isi), `crates/certiforge-app/tests/commands_assets.rs`
- Modify: `crates/certiforge-app/src/lib.rs`, `src/lib/ipc/types.ts` (tipe DTO), `src/lib/i18n/*` (kunci error)

**Interfaces:**
- Consumes: `certiforge-core` (`Template`, `Project`, `ProjectPackage`, `read_ckproj`, `write_ckproj`, `FontBook`, `MemoryAssets`, `decode_user_image`, `pdf_info`, `rasterize_pdf_page`, `render_preview`, `RowData`, `Mapping`, `sanitize_component`).
- Produces:
  - `AppState` (`Clone` via `Arc`): `assets: RwLock<BTreeMap<String, Vec<u8>>>`, `fonts: RwLock<FontBook>` (mulai `FontBook::bundled()`), `autosave_dir: PathBuf` (`%APPDATA%/id.certiforge.app/autosave` via `dirs`), `datasets: RwLock<HashMap<String, DatasetEntry>>`, `validations: RwLock<HashMap<String, ValidationReport>>`, `jobs: RwLock<HashMap<String, Arc<BatchControl>>>` (dua terakhir dipakai Task 20). `AppState::new(autosave_dir: PathBuf) -> Self`.
  - DTO (serde camelCase, `#[serde(rename_all = "camelCase")]`): `AssetInfo { asset: String, width_px: u32, height_px: u32, page_count: u32, page_size: Option<PageSizeDto> }` (`page_count` = jumlah halaman untuk PDF, `1` untuk gambar); `PageSizeDto { width: i32, height: i32 }`; `PreviewRow { values: BTreeMap<String, String>, mapping: Mapping, export_sequence: u32 }`; `PreviewDto { png_base64: String, width: u32, height: u32, issues: Vec<Issue> }`.
  - Fungsi inti (diuji langsung, command hanya pembungkus tipis `#[tauri::command]`):
    - `add_background_asset_impl(state: &AppState, source_path: &Path, page: Option<u32>) -> CoreResult<AssetInfo>` — baca file (≤ `MAX_IMAGE_FILE_BYTES` untuk gambar, ≤ `MAX_PDF_BYTES` untuk PDF); PNG/JPEG → `decode_user_image` → simpan sebagai `assets/background.png` (atau `.jpg`); PDF → `pdf_info` (page default 0; harus ada) → `rasterize_pdf_page(bytes, page, 300)` → PNG; jika PNG > 8 MB encode ulang JPEG kualitas 92 → `assets/background.jpg`; `page_size = Some(ukuran halaman MM)`; registry diganti (hapus `assets/background.*` lama).
    - `add_image_asset_impl(state: &AppState, source_path: &Path) -> CoreResult<AssetInfo>` — PNG/JPEG saja; simpan `assets/img-<12 hex pertama sha256(bytes)>.<png|jpg>` (idempoten).
    - `add_font_asset_impl(state: &AppState, source_path: &Path, family: &str, weight: u16, italic: bool) -> CoreResult<()>` — baca ≤ 20 MB, `FontBook::add_font` pada salinan lalu ganti state; simpan juga di registry sebagai `fonts/<n>`? **Pin:** cukup di `FontBook` state + tulis ke paket sebagai `fonts/<family>-<weight>.ttf` saat `save_project` (state menyimpan `font_files: RwLock<BTreeMap<String, Vec<u8>>>` dengan kunci `fonts/...`).
    - `preview_impl(state: &AppState, template: &Template, row: Option<PreviewRow>) -> CoreResult<PreviewDto>` — `row` None → data contoh: `values` = `{"nama": "Budi Santoso", "nomor": "No. 0001/2026", ...}` minimal `nama`,`foto` kosong; `RowData { row_index: 1, export_sequence, values }`; `render_preview(..., data_dir: None)`; base64 standar.
    - `save_project_impl(state: &AppState, path: &Path, project: &Project) -> CoreResult<()>` — `ProjectPackage { project, assets: semua kunci registry assets/* + font_files }` → `write_ckproj`.
    - `load_project_impl(state: &AppState, path: &Path) -> CoreResult<Project>` — `read_ckproj` → ganti registry assets/fonts (asset non-font masuk `assets`, font masuk FontBook + `font_files`); kembalikan `project`; nilai `data.embed_data == true` → reset ke `false` + warning? **Pin:** tolak dengan `InvalidTemplate` ("embedData not supported in v1"). 
    - `autosave_project_impl(state: &AppState, project: &Project) -> CoreResult<()>` — tulis ke `autosave_dir.join(format!("{}.ckproj", project.template.id))` via `write_ckproj` (tanpa font_file? sertakan aset sama seperti save).

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-app/tests/commands_assets.rs`

```rust
use certiforge_app::{state::AppState, commands::*};
use certiforge_core::*;

fn png_bytes(w: u32, h: u32) -> Vec<u8> { /* image::RgbaImage::from_pixel → PNG encode */ }
fn pdf_bytes() -> Vec<u8> { /* KrillaBackend render PagePlan::blank_with(A4) */ }

#[test]
fn background_from_png_pdf_and_rejects_fake() {
    let tmp = tempfile::tempdir().unwrap();
    let st = AppState::new(tmp.path().join("autosave"));
    let png = tmp.path().join("bg.png"); std::fs::write(&png, png_bytes(300, 200)).unwrap();
    let info = add_background_asset_impl(&st, &png, None).unwrap();
    assert_eq!(info.asset, "assets/background.png");
    assert_eq!((info.width_px, info.height_px), (300, 200));
    let pdf = tmp.path().join("bg.pdf"); std::fs::write(&pdf, pdf_bytes()).unwrap();
    let info = add_background_asset_impl(&st, &pdf, Some(0)).unwrap();
    assert_eq!(info.asset, "assets/background.png"); // atau .jpg bila > 8 MB
    assert!((info.width_px as i32 - 2480).abs() <= 2 && (info.page_size.unwrap().width - 21000).abs() <= 50);
    let fake = tmp.path().join("evil.png"); std::fs::write(&fake, b"MZ\x90\x00").unwrap();
    assert_eq!(add_background_asset_impl(&st, &fake, None).unwrap_err().code, Code::UnsupportedImage);
    assert_eq!(add_image_asset_impl(&st, &fake).unwrap_err().code, Code::UnsupportedImage);
}

#[test]
fn preview_uses_registry_and_returns_png_base64() {
    let tmp = tempfile::tempdir().unwrap();
    let st = AppState::new(tmp.path().join("autosave"));
    let png = tmp.path().join("bg.jpg"); std::fs::write(&png, jpeg_fixture(600, 400)).unwrap();
    add_background_asset_impl(&st, &png, None).unwrap();
    let mut t = sample_template();
    t.background.as_mut().unwrap().asset = "assets/background.jpg".into();
    let dto = preview_impl(&st, &t, Some(PreviewRow { values: [("nama".to_string(), "Budi".to_string())].into_iter().collect(), mapping: Mapping::new(), export_sequence: 0 })).unwrap();
    assert_eq!(dto.width, 1400);
    let bytes = base64::engine::general_purpose::STANDARD.decode(&dto.png_base64).unwrap();
    assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    let dto_sample = preview_impl(&st, &t, None).unwrap();
    assert!(dto_sample.width > 0);
}

#[test]
fn project_save_load_roundtrip_and_autosave() {
    let tmp = tempfile::tempdir().unwrap();
    let st = AppState::new(tmp.path().join("autosave"));
    let img = tmp.path().join("ttd.png"); std::fs::write(&img, png_bytes(100, 50)).unwrap();
    add_image_asset_impl(&st, &img).unwrap();
    let mut project = /* Project { template: sample_template(), data: default, export: default, ui: default } */;
    project.data.sample_rows = vec![[("nama".to_string(), "Budi".to_string())].into_iter().collect()];
    let path = tmp.path().join("p.ckproj");
    save_project_impl(&st, &path, &project).unwrap();
    let st2 = AppState::new(tmp.path().join("autosave2"));
    let loaded = load_project_impl(&st2, &path).unwrap();
    assert_eq!(serde_json::to_value(&loaded).unwrap(), serde_json::to_value(&project).unwrap());
    assert!(st2.assets.read().unwrap().contains_key("assets/ttd.png"));
    autosave_project_impl(&st, &project).unwrap();
    assert!(tmp.path().join("autosave").join(format!("{}.ckproj", project.template.id)).exists());
    let mut bad = project.clone(); bad.data.embed_data = true;
    assert_eq!(save_project_impl(&st, &tmp.path().join("bad.ckproj"), &bad).unwrap_err().code, Code::InvalidTemplate);
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-app --test commands_assets` → FAIL.
- [ ] **Step 3: Implementasi** — `state.rs`, `commands.rs` (fungsi `_impl` + pembungkus `#[tauri::command]` async yang memanggil `spawn_blocking` untuk operasi berat: add_background/raster, preview, save/load), daftarkan di `invoke_handler` (`generate_handler![add_background_asset, add_image_asset, add_font_asset, get_preview, save_project, load_project, autosave_project]`). DTO `PreviewRow`/`PreviewDto`/`AssetInfo` di `certiforge-app` (bukan core). Tambah dependensi app: `base64 = "0.22"`, `sha2 = "0.10"`, `dirs = "6"`, `image` (untuk fallback JPEG? tidak perlu encode di app—`rasterize_pdf_page` sudah PNG; jika >8 MB konversi via `image::load_from_memory` + `JpegEncoder`), `uuid = { version = "1", features = ["v4"] }`.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-app --test commands_assets` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(app): add asset registry, preview and project commands"`

---

### Task 20: Command data & batch (dataset state, validasi, job batch dengan event)

**Files:**
- Create: `crates/certiforge-app/src/datasets.rs`, `crates/certiforge-app/src/jobs.rs`, `crates/certiforge-core/src/ingest/csv_write.rs` (dataset → CSV untuk "Simpan Data Bersih"), `crates/certiforge-app/tests/commands_data.rs`
- Modify: `crates/certiforge-app/src/{state.rs, commands.rs, lib.rs}`, `crates/certiforge-core/src/lib.rs` (re-export), `src/lib/i18n/*`

**Interfaces:**
- Consumes: core `ingest::{load_data, list_sheets? via load_data, ImportOptions, Dataset}`, `validate_rows`, `batch::{run_batch, BatchControl, BatchRow, BatchSpec, BatchContext, ConflictPolicy, BatchEvent, BatchReport}`, `naming::validate_pattern`, `preflight_disk`, `estimate_output_bytes`, `render_pdf_for_row`.
- Produces (DTO camelCase di app):
  - `DatasetEntry { dataset_id: String, path: PathBuf, dataset: Dataset, source_options: ImportOptions }` (state `datasets`).
  - `DatasetSummary { dataset_id: String, sheet_names: Vec<String>, columns: Vec<ColumnDto>, preview_rows: Vec<RowDto>, total_rows: u32, warnings: Vec<Issue>, options: ImportOptions }` — `preview_rows` ≤ 200; `ColumnDto { name, kind, output_date_style, number_decimals, sample_values }`; `RowDto { index, cells, skipped, status: Option<RowStatus>, issues: Vec<Issue> }` (status terisi setelah validasi).
  - `// import_data(path, options?) -> DatasetSummary` — ekstensi dicek; file > `MAX_DATA_FILE_BYTES` → `LimitExceeded`; `dataset_id` = uuid v4; simpan `DatasetEntry`.
  - `// reparse_data(datasetId, options) -> DatasetSummary` — baca ulang `entry.path` dengan opsi baru; id tetap sama; hapus validasi lama untuk dataset itu.
  - `// get_rows(datasetId, offset, limit) -> RowsPage` — `RowsPage { rows: Vec<RowDto>, total: u32 }`; `limit` di-clamp ≤ 500; status diambil dari validasi tersimpan untuk dataset itu (kunci: `dataset_id`).
  - `// edit_cell(datasetId, rowIndex, column, value) -> DatasetSummary` — ubah `cells` baris (index = `row_index`), kosongkan validasi dataset (UI memanggil validate ulang); tidak menulis file sumber.
  - `// skip_row(datasetId, rowIndex, skipped) -> ()`.
  - `// save_dataset_csv(datasetId, path) -> ()` — tulis dataset saat ini (termasuk edit, header asli, UTF-8 BOM, escaping CSV standar) atomik.
  - `// import_sample_data(template) -> DatasetSummary` — dataset in-memory 5 baris contoh (kolom `nama`, `nim`, `nomor`, `tanggal`, `foto`, `instansi`, `acara`) tanpa file sumber; `path` kosong; dipakai tombol "Data Contoh" dan pratinjau saat belum ada data nyata. `import_sample_data_impl(state: &AppState) -> DatasetSummary`.
  - `// save_template_csv(path, columns: Vec<String>) -> ()` — tulis berkas templat data (header kolom + 2 baris contoh kosong) UTF-8 BOM untuk diisi pengguna ("Unduh Templat CSV").
  - `// check_conflicts(outputDir, fileNames: Vec<String>) -> Vec<String>` — kembalikan nama dari `fileNames` yang sudah ada di `outputDir` (perbandingan case-insensitive, hanya nama berkas komponen tunggal yang valid; path aneh diabaikan); dipakai `ConflictDialog`.
  - `// get_failed_indices` tidak diperlukan — UI menurunkan daftar "Coba Lagi yang Gagal"/"Lanjutkan yang Belum" dari `BatchReport.files` + `ValidationSummary.rows` (keduanya sudah dikirim).
  - `// validate_dataset(datasetId, template, mapping, namingPattern, duplicateKeyColumn?, duplicatePolicy?) -> ValidationSummary` — `ValidationSummary { ready: u32, warning: u32, error: u32, skipped: u32, rows: Vec<RowValidation> }` (rows hanya berisi `row_index,status,export_sequence,planned_name,issues`; ringkas); simpan `ValidationReport` penuh di `validations[dataset_id]`. Sebelum validasi: `naming::validate_pattern` → error dikembalikan sebagai `CoreError`.
  - `// generate_batch(request) -> JobStarted { job_id }` dengan `GenerateBatchRequest { template: Template, dataset_id: String, naming_pattern: String, output_dir: PathBuf, create_zip: bool, combine_pdf: bool, conflict_policy: ConflictPolicy, row_indices: Option<Vec<u32>> }` — `mapping` diambil dari validasi tersimpan (validasi dijalankan dengan mapping; lihat pin di bawah). **Pin:** `validation` menyimpan `mapping` + `naming_pattern` yang dipakai; `generate_batch` menolak (InvalidTemplate) bila belum ada validasi untuk dataset atau nama pola berbeda; `row_indices` = `None` → semua baris Ready/Warning; `Some` → subset baris (setiap index harus ada di validasi berstatus Ready/Warning; lainnya diabaikan). `BatchRow` diambil dari `RowValidation.planned_name` + `row_data(template, dataset, row, export_sequence)`.
  - Event: `batch:progress` payload `BatchProgressDto { job_id, phase: "running"|"paused"|"zipping"|"combining", done: u32, failed: u32, total: u32, current: Option<String> }`; `batch:done` payload `BatchDoneDto { job_id, report: BatchReportDto }` (`BatchReportDto` = mirror `BatchReport` dengan path string); `batch:error` payload `{ job_id, error: CoreError }`.
  - `// set_job_paused(jobId, paused) -> ()`; `// cancel_job(jobId) -> ()` → set flag di `BatchControl`; job id tak dikenal → `NotFound`.
  - Preflight: sebelum spawn, render 1 PDF contoh (baris pertama) → `estimate_output_bytes` → `preflight_disk(output_dir, estimate)`; output_dir harus folder yang ada.
  - Fungsi uji: `start_batch_blocking(state: Arc<AppState>, req: GenerateBatchRequest, emit: Arc<dyn Fn(&str, serde_json::Value) + Send + Sync>) -> CoreResult<BatchReportDto>`; command `generate_batch` memanggil versi async di `spawn_blocking` + `app.emit`.

- [ ] **Step 1: Tulis test gagal** — `crates/certiforge-app/tests/commands_data.rs`

```rust
#[test]
fn import_rows_edit_skip_and_reparse() {
    let st = fresh_state();
    let csv = write_csv("nama;nim\nBudi;001\nSiti;002\nAndi;003\n");
    let sum = import_data_impl(&st, &csv, None).unwrap();
    assert_eq!(sum.total_rows, 3);
    assert_eq!(sum.columns[1].kind, ColumnKind::Text);
    assert_eq!(get_rows_impl(&st, &sum.dataset_id, 1, 10).unwrap().rows[0].index, 3);
    let sum2 = edit_cell_impl(&st, &sum.dataset_id, 2, "nama", "Budi Santoso").unwrap();
    assert_eq!(get_rows_impl(&st, &sum.dataset_id, 0, 10).unwrap().rows[0].cells[0], "Budi Santoso");
    skip_row_impl(&st, &sum.dataset_id, 3, true).unwrap();
    let mut o = ImportOptions::default(); o.delimiter = Some(','); 
    let sum3 = reparse_data_impl(&st, &sum.dataset_id, o).unwrap();
    assert_eq!(sum3.columns[0].name, "nama;nim");
    let saved = write_csv_path("bersih.csv");
    save_dataset_csv_impl(&st, &sum.dataset_id, &saved).unwrap();
    assert!(std::fs::read(&saved).unwrap().starts_with(&[0xEF, 0xBB, 0xBF]));
    assert_eq!(import_data_impl(&st, &write_csv("a\n".repeat(10_000_000).as_bytes().to_vec()), None).unwrap_err().code, Code::LimitExceeded);
    assert_eq!(get_rows_impl(&st, "tidak-ada", 0, 10).unwrap_err().code, Code::NotFound);
}

#[test]
fn validate_and_generate_with_row_indices_keeps_numbering() {
    let st = fresh_state();
    let csv = write_csv("nama,nim\nBudi,001\n,Siti\nAndi,003\n");
    let sum = import_data_impl(&st, &csv, None).unwrap();
    let t = sample_template_without_bg();
    let mapping = Mapping::new();
    let pattern = "{nama}_{nomor}.pdf";
    let v = validate_dataset_impl(&st, &sum.dataset_id, &t, &mapping, pattern, None, DuplicatePolicy::Warn).unwrap();
    assert_eq!((v.ready, v.error), (2, 1));
    let out = tempdir();
    let req = GenerateBatchRequest { template: t.clone(), dataset_id: sum.dataset_id.clone(), naming_pattern: pattern.into(), output_dir: out.path().to_path_buf(), create_zip: false, combine_pdf: false, conflict_policy: ConflictPolicy::Rename, row_indices: None };
    let events = Arc::new(Mutex::new(Vec::new()));
    let report = start_batch_blocking(st.clone(), req.clone(), collect(events.clone())).unwrap();
    assert_eq!(report.written, 2);
    assert!(out.path().join("Budi_0001.pdf").exists() && out.path().join("Andi_0002.pdf").exists());
    // retry hanya baris 2 setelah data diperbaiki → nomor tetap 0002
    edit_cell_impl(&st, &sum.dataset_id, 2, "nama", "Siti").unwrap();
    validate_dataset_impl(&st, &sum.dataset_id, &t, &mapping, pattern, None, DuplicatePolicy::Warn).unwrap();
    let req2 = GenerateBatchRequest { row_indices: Some(vec![3]), create_zip: false, ..req };
    let r2 = start_batch_blocking(st.clone(), req2, collect(events.clone())).unwrap();
    assert_eq!(r2.written, 1);
    assert!(out.path().join("Siti_0002.pdf").exists());
    assert!(!out.path().join("Budi_0001_2.pdf").exists());
    let ev = events.lock().unwrap();
    assert!(ev.iter().any(|(n, _)| n == "batch:progress"));
    assert!(ev.iter().any(|(n, _)| n == "batch:done"));
}
```

- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-app --test commands_data` → FAIL.
- [ ] **Step 3: Implementasi** — `datasets.rs` (fungsi `_impl` sinkron + `import_sample_data_impl`, `save_template_csv_impl`, `check_conflicts_impl`, dipanggil command via `spawn_blocking` bila berat), `jobs.rs` (`start_batch_blocking` memakai `run_batch` + emit event; command `generate_batch` membuat `job_id`, memasukkan `BatchControl` ke `state.jobs`, spawn thread, emit `batch:done`/`batch:error`, hapus job dari map), `csv_write.rs` di core (`dataset_to_csv(dataset: &Dataset) -> String` dengan BOM, kolom `name`, baris termasuk yang dilewati? **Pin:** hanya baris `skipped == false`, sel sebagaimana adanya; test unit di core). Perbarui `invoke_handler` dan `types.ts`.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-app --test commands_data` → PASS; `cargo nextest run -p certiforge-core` tetap PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(app): add dataset, validation and batch job commands with events"`

---

### Task 21: Frontend — tipe IPC, wrapper command, store proyek/wizard, undo/redo, i18n terpusat

**Files:**
- Create: `src/lib/ipc/{types.ts, commands.ts, mock.ts}`, `src/lib/stores/{project.svelte.ts, history.svelte.ts, wizard.svelte.ts}`, `src/lib/i18n/*` (lengkapi), `src/lib/panels/mapping.ts` + `mapping.test.ts`, `src/lib/stores/history.test.ts`, `src/lib/stores/wizard.test.ts`
- Modify: `src/lib/ipc/errors.ts`, `tsconfig.json`

**Interfaces:**
- Consumes: DTO Rust (camelCase) dari Task 19–20.
- Produces:
  - `types.ts`: `Template`, `Field`, `FieldKind` (discriminated union `type`), `PageSpec`, `Project`, `DatasetSummary`, `RowsPage`, `ValidationSummary`, `BatchReport`, `BatchProgressEvent`, `PreviewDto`, `CoreErrorDto`, `IssueDto`, `ImportOptions`, `Mapping = Record<string, string>` — persis nama camelCase Rust.
  - `commands.ts`: `importData(path, options?)`, `reparseData(id, options)`, `getRows(id, offset, limit)`, `editCell(id, rowIndex, column, value)`, `skipRow(id, rowIndex, skipped)`, `saveDatasetCsv(id, path)`, `validateDataset(args)`, `generateBatch(req)`, `setJobPaused(id, paused)`, `cancelJob(id)`, `addBackgroundAsset(path, page?)`, `addImageAsset(path)`, `addFontAsset(args)`, `getPreview(template, row?)`, `saveProject(path, project)`, `loadProject(path)`, `autosaveProject(project)`, `onBatchProgress(cb)`, `onBatchDone(cb)`, `onBatchError(cb)` (ditambah `importSampleData(template)`, `saveTemplateCsv(path, columns)`, `checkConflicts(outputDir, fileNames)` di Task 24–25) — masing-masing `invoke<T>(name, args)` dan melempar `CoreErrorDto`; saat `import.meta.env.VITE_IPC_MOCK === '1'` memakai `mock.ts` (in-memory dataset/template, preview PNG 1×1 data-URI atau `<svg>`? gunakan PNG 8×8 base64 statis, event batch disimulasikan dengan `setTimeout`).
  - `history.svelte.ts`: `class History<T> { constructor(initial: T, limit = 200); get current(): T; get canUndo: boolean; get canRedo: boolean; push(next: T): void; replace(next: T): void; undo(): boolean; redo(): boolean }` — `push` membuang redo; melebihi `limit` membuang yang tertua; `replace` (mis. dari preview/autosave) tidak membuat entri baru.
  - `project.svelte.ts`: `class ProjectStore` — `project` (state rune), `history: History<Project>`, `selectedFieldIds`, method murni yang mengembalikan `Project` baru lalu `history.push` (`updateTemplate(fn)`, `addField(kind)`, `updateField(id, patch)`, `removeFields(ids)`, `duplicateSelection()`, `reorderLayer(id, toIndex)`, `updateMeta(...)`), `assetHandles` tidak perlu (aset ada di Rust), `dirty` flag, sinkronisasi `step`.
  - `wizard.svelte.ts`: `steps = ['layout','data','preview','export']`, `current`, `furthest`, `goTo(step)`, `next()`, `back()`, `canGoTo(step)`; status validasi per langkah (`StepGuard`: layout = template valid, minimal 1 bidang teks data; data = ada dataset + validasi tanpa error total? **Pin:** boleh lanjut ke Pratinjau bila ada dataset; boleh Ekspor bila `ready + warning > 0`).
  - `panels/mapping.ts`: `suggestMapping(template: Template, columns: ColumnMetaDto[]): { mapping: Mapping; unmapped: string[] }` — kumpulkan token kolom dari `DataText` (dan `QR`/`Image` sumber kolom) via parser token sederhana (ekspor `parseTokens(text): string[]`); cocokkan placeholder ke kolom: sama persis (case-insensitive, abaikan `_`/spasi) → sinonims: `nama`→`nama_lengkap|nama peserta|nama penerima|name`, `nim`→`nim|nrp|nomor induk`, `nomor` bukan data (autoNumber dilewati), `foto`→`foto|photo|gambar|pas foto`, `ttd`→`ttd|tanda tangan|signature`; placeholder yang sudah punya kolom bernama sama tidak masuk mapping (langsung cocok).

- [ ] **Step 1: Tulis test gagal**
  - `history.test.ts`: push 250 nilai → `undo()` 200 kali berhasil, ke-201 `false`; setelah undo lalu `push` → `canRedo === false`; `replace` tidak menambah undo.
  - `mapping.test.ts`: template dengan field `{{nama}}`, `{{foto}}`, QR `{{nomor|urlencode}}`, kolom `["Nama Lengkap","NIM","Foto"]` → `mapping = {"nama":"Nama Lengkap","foto":"Foto"}`, `unmapped = []`; `nim` tidak dipetakan bila tidak dipakai; kolom "Nama" persis → mapping tidak berisi `nama` (langsung cocok) — **pin:** `suggestMapping` hanya mengisi mapping untuk placeholder yang tidak punya kolom sama persis.
  - `wizard.test.ts`: urutan langkah, `canGoTo` hanya ke langkah yang sudah tercapai atau sebelumnya, guard `preview` butuh dataset, `export` butuh `ready + warning > 0`.
  - `commands.test.ts`: dengan `vi.mock('@tauri-apps/api/core')` pastikan `reparseData('id', opts)` memanggil `invoke('reparse_data', { datasetId: 'id', options: opts })` (tidak ada konversi nama field).

- [ ] **Step 2: Jalankan, pastikan gagal** — `pnpm test` → FAIL.
- [ ] **Step 3: Implementasi** — tulis modul di atas; `tsconfig` strict; `svelte-check` bersih. Mulai memindahkan seluruh string yang sudah ada ke katalog `id.ts`/`en.ts` (`t()`), kunci baru untuk error `Code::*` → `error.<Code>`.
- [ ] **Step 4: Verifikasi** — `pnpm test && pnpm check` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(ui): add typed ipc layer, project/wizard stores and undo/redo history"`

---

### Task 22: Kanvas editor — geometri mm, snapping, stage SVG/DOM, Moveable, penggaris, guide, zoom/pan

**Files:**
- Create: `src/lib/editor/{geometry.ts, snapping.ts, zoom.ts, Stage.svelte, FieldLayer.svelte, TextEditOverlay.svelte, Rulers.svelte, Guides.svelte}`, `src/lib/editor/{snapping.test.ts, geometry.test.ts}`, `e2e/editor.spec.ts`, `playwright.config.ts`
- Modify: `src/routes/LayoutStep.svelte` (dibuat di Task 24; di task ini cukup `src/App.svelte` menampilkan `Stage` dengan template contoh saat `?editorDemo=1`), `src/lib/stores/project.svelte.ts` (tambah state sesi `guides: { h: number[]; v: number[] }`, `zoom`, `pan`)

**Interfaces:**
- Consumes: `ProjectStore`, `History`, `getPreview`, `Template`, `Field`.
- Produces:
  - `geometry.ts`: `interface Box { x: number; y: number; w: number; h: number }` dalam **Mm100**; `const PX_PER_MM100_AT_100 = 96 / 25.4 / 100`; `mm100ToPx(v: number, zoom: number): number`, `pxToMm100(px: number, zoom: number): number`; `rotatePoint(p, center, deg100)`; `boundsOf(box, rotation)`; `nudge(box, dx: -1|0|1, dy: -1|0|1, stepMm100: number): Box` (step 100 = 1 mm, 1000 = 10 mm, 10 = 0,1 mm); `roundMm100(v: number): number`.
  - `snapping.ts`: `interface SnapTarget { kind: 'v'|'h'; pos: number; source: string }`; `function collectTargets(page, others: Box[], margin: number, guides: { h: number[]; v: number[] }): SnapTarget[]` (tepi kiri/tengah/kanan & atas/tengah/bawah bidang lain, tepi & tengah halaman, margin, guide); `function snapBox(moving: Box, targets: SnapTarget[], thresholdPx: number, zoom: number, disabled: boolean): { box: Box; lines: { kind: 'v'|'h'; pos: number }[] }` — bandingkan tepi kiri/tengah/kanan `moving` ke target `v` dan tepi atas/tengah/bawah ke target `h`, pilih selisih terkecil ≤ `thresholdPx` (dalam px layar = `pxToMm100(thresholdPx, zoom)`), geser `x`/`y` saja (tidak mengubah ukuran); `disabled` (Alt) → kembalikan `moving` tanpa garis. Ambang default 6 px.
  - `zoom.ts`: `applyZoom(current, delta, anchor)` (Ctrl+wheel, clamp 0.1–8.0), `fitZoom(viewport, pagePx)`, `ZOOM_STEPS` untuk Shift+0 (100%) / Shift+1 (fit).
  - `Stage.svelte` props: `{ store: ProjectStore; previewPng: string | null; previewWidth: number; previewHeight: number; previewIssues: IssueDto[] }` — merender `<img class="preview">` (pratinjau PDF asli dari `getPreview`, debounce 150 ms setelah perubahan template/selection-off) + overlay `<div class="fields">` berisi `FieldLayer` yang diposisikan absolut dengan `transform: translate(...) rotate(...)`; latar kanvas = halaman putih bersih (bukan gambar latar) agar latar terkunci; seret pada latar kosong = marquee select; roda Ctrl = zoom di sekitar kursor; Space+drag = pan; double-click bidang teks = `TextEditOverlay` (`<textarea>` di posisi bidang; `Enter`/blur commit, `Esc` batal; teks di-commit lewat `updateField`).
  - Moveable (`moveable` 0.53): `draggable: true, resizable: true, rotatable: true, keepRatio: false, snappable: false` (snapping milik kita lewat `onDrag`/`onResize`? jika memakai `onDrag` Moveable tetap menggerakkan elemen; **pin:** pakai Moveable untuk gesture + event `onDrag`/`onDragEnd`/`onResize`/`onResizeEnd`/`onRotate`/`onRotateEnd`/`onClickGroup`, hitung `Box` baru dari `left/top/width/height/rotation` yang diberikan Moveable, lalu teruskan lewat `snapBox` saat `onDrag`/`onResize` (geser offset target bila snap aktif) dan commit 1 entri undo saat `*End`). Multi-select: Moveable `target` = elemen grup, `individualGroupable: false`.
  - Renders elemen per tipe: `StaticText`/`DataText`/`AutoNumber` → kotak teks; `Qr` → ikon QR; `Image`/`Signature` → ikon gambar; kotak terpilih punya outline & 8 handle (≥ 24 px area klik), label nama bidang; bidang `locked` tidak bisa digeser tapi bisa dipilih; `visible: false` disembunyikan di kanvas (tetap di panel lapisan). Ruler horizontal/vertikal mm dengan tick tiap 10 mm (label tiap 50 mm), guide dibuat dengan menyeret dari ruler, dihapus dengan menyeret keluar kanvas atau `Delete`.

- [ ] **Step 1: Tulis test gagal**
  - `snapping.test.ts`: box (x=1000) dekat tepi kiri box lain (x=1020, selisih 20 Mm100 = 0,2 mm) dengan zoom 1, threshold 6 px → snap ke 1020? hitung: 20 Mm100 = 0,2 mm = 0,756 px ≤ 6 → `box.x === 1020`, `lines` berisi target; `disabled: true` → `box.x === 1000`, `lines` kosong; geser 50 px pada zoom 1 → tidak snap; tengah halaman (x+w/2 = page.width/2) → snap; guide vertikal di 5000 → snap; resize kanan dekat tepi kanan bidang lain → snap lebar (test terpisah `snapResize`).
  - `geometry.test.ts`: `pxToMm100(mm100ToPx(12345, 1.75), 1.75)` ≈ 12345 (±1); `nudge` dengan step 100/1000/10; `rotatePoint` 90° mengelilingi pusat.
  - `e2e/editor.spec.ts` (mode mock `pnpm dev:e2e`): buka editor demo → klik tombol "Teks Data" di panel bidang → bidang baru terpilih; drag 80 px ke kanan → input X bertambah (dibulatkan); lepas → `get_preview` dipanggil ulang; `ArrowRight` → X +100 Mm100; `Shift+ArrowRight` → +1000; `Alt+ArrowRight` → +10; `Ctrl+Z` → kembali; `Ctrl+D` → bidang duplikat offset +500 Mm100; resize handle kanan → W berubah; rotasi lewat handle → rotation ≠ 0; `Shift+0` → zoom 100%, `Shift+1` → fit; Space+drag menggeser pan; double-click bidang → textarea muncul, ketik `Kepada {{nama}}`, `Enter` → teks tersimpan dan preview diminta; seret guide dari penggaris → guide muncul; drag bidang dekat guide → snap (posisi X sama dengan guide); `Alt`+drag → tidak snap.

- [ ] **Step 2: Jalankan, pastikan gagal** — `pnpm test` → FAIL; `pnpm e2e -- editor.spec.ts` → FAIL.
- [ ] **Step 3: Implementasi** — modul `.ts` murni dulu (test Vitest hijau), lalu komponen Svelte + CSS. Gunakan `requestAnimationFrame`/transform untuk drag 60 fps; overlay bidang tidak bergantung pada gambar pratinjau untuk bergerak; gambar pratinjau diperbarui setelah debounce. `aria-live="polite"` untuk pengumuman seleksi ("Bidang Nama Penerima terpilih, X 90 mm, Y 95 mm"). Semua label lewat `t()`.
- [ ] **Step 4: Verifikasi** — `pnpm test && pnpm check` → PASS; `pnpm e2e -- editor.spec.ts` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(editor): add canvas stage with moveable fields, snapping, guides and preview sync"`

---

### Task 23: Panel properti, panel lapisan, pintasan keyboard, dan input numerik (alternatif non-drag)

**Files:**
- Create: `src/lib/panels/{PropertiesPanel.svelte, PositionSection.svelte, TextProperties.svelte, NumberProperties.svelte, QrProperties.svelte, ImageProperties.svelte, LayersPanel.svelte, fields.ts}`, `src/lib/editor/shortcuts.ts`, `src/lib/panels/{fields.test.ts, position.test.ts}`, `e2e/panels.spec.ts`
- Modify: `src/lib/stores/project.svelte.ts` (aksi `addField(kind)` dengan nilai default, `renameField`, `setFieldProperty`), `src/lib/editor/Stage.svelte` (shortcut global), `src/lib/i18n/*`

**Interfaces:**
- Consumes: `ProjectStore`, `History`, `Stage`.
- Produces:
  - `fields.ts`: `createDefaultField(kind: FieldKindType, index: number): Field` — id `f_<kind>_<n>` unik, nama Indonesia default ("Teks", "Nama Penerima", "Nomor Sertifikat", "Kode QR", "Gambar", "Tanda Tangan"), posisi tengah halaman 60×15 mm, style default Plus Jakarta Sans 24 pt, fit shrink min 12 pt; `FieldKindType = 'text'|'data'|'autoNumber'|'qr'|'image'|'signature'`.
  - `position.test.ts` menguji `parseMmInput(text: string, min: number, max: number): { ok: true; value: number } | { ok: false; errorKey: string }` — menerima `"90"`, `"90,5"`, `"90.5"` (koma/titik desimal) → Mm100; menolak kosong/teks/`NaN`/di luar rentang (0..600 mm untuk X/Y/W/H? W/H > 0); `parseRotationInput("90")` → 9000; `mm100ToInput(v)` → `"90"`/`"90,5"` (maks 2 desimal, tanpa nol ekor).
  - `PropertiesPanel.svelte`: tidak ada seleksi → panel template (nama proyek, ukuran kertas preset + Kustom, orientasi, margin); 1 bidang → `PositionSection` (X, Y, W, H mm, rotasi derajat, kunci posisi, visibilitas, nama bidang) + komponen per tipe; multi-select → align/distribute (6+2 tombol). Semua nilai numerik dapat diketik (wajib untuk WCAG 2.5.7); perubahan valid langsung `updateField` (coalesce undo: edit beruntun pada input yang sama = 1 entri setelah blur/Enter — gunakan `history.replace` saat mengetik dan `push` saat commit? **Pin:** `ProjectStore.editFieldLive(id, patch)` memakai `replace` untuk update sementara, `commitLive()` memanggil `history.push` sekali dengan nilai akhir). Input tidak valid → pesan inline `role="alert"` + nilai tidak di-commit.
  - `TextProperties.svelte`: font family (bundled + font terdaftar + tombol "Tambahkan font…" → dialog file → `addFontAsset`), weight (400/600/700; font sistem 100–900), italic, ukuran pt, warna, align kiri/tengah/kanan, valign atas/tengah/bawah, line-height %, letter-spacing, mode auto-fit (`none|shrink|wrapShrink`), `minFontSize`, `maxLines` (hanya wrapShrink), teks/ konten token dengan bantuan "Sisipkan kolom" (daftar placeholder dari mapping/data saat ini). Validasi: `minFontSize <= fontSize` dan `maxLines >= 1`; pelanggaran ditampilkan inline dan dicegah.
  - `NumberProperties.svelte`: key (validasi `^[a-z][a-z0-9_]*$`, unik), prefix, suffix, start, padding. `QrProperties.svelte`: konten (token), ECC L/M/Q/H, quiet zone (default 4), warna depan/belakang. `ImageProperties.svelte` (dipakai `Image` & `Signature`): sumber aset (pilih dari aset terdaftar / unggah → `addImageAsset`) atau kolom data (dropdown kolom saat dataset ada; teks bebas bila belum), fit contain/cover. Bidang template: `QR` mengingatkan (teks bantuan) bahwa QR hanya membawa konten yang ditentukan pengguna ("bukan tanda tangan digital") — tanpa kata "terverifikasi".
  - `LayersPanel.svelte`: daftar bidang urut dari atas (paling depan) ke bawah; setiap item: ikon tipe, nama (F2 / double-click → edit inline), tombol naik/turun (`aria-label`), tombol visibilitas & kunci; drag-reorder opsional (tombol wajib). Mengubah urutan = `reorderLayer` (indeks array `fields`, elemen terakhir paling depan).
  - `shortcuts.ts`: `handleShortcut(e: KeyboardEvent, ctx)` — Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z, Ctrl+D (duplikat offset +5 mm = 500 Mm100), Ctrl+A (pilih semua non-locked), Delete/Backspace (hapus bidang terpilih bila fokus bukan input teks), Shift+1 (fit), Shift+0 (100%), F2 (rename terpilih → fokus input nama di panel lapisan), `Ctrl+;` toggle guide, panah nudge (1 mm / Shift 10 mm / Alt 0,1 mm), Alt+panah resize (lebar/tinggi), Escape (batalkan seleksi/edit). Diabaikan saat fokus di `<input>/<textarea>/[contenteditable]` (kecuali Escape).
- [ ] **Step 1: Tulis test gagal** — `position.test.ts` & `fields.test.ts` (di atas) + `e2e/panels.spec.ts`: pilih bidang → panel properti menampilkan X/Y/W/H; ketik X `100,5` + Enter → posisi berubah (data-x="10050"); ketik `abc` → pesan error, posisi tidak berubah; ubah font weight 700 → 400 → preview diminta; set min font 50 pt saat font 30 pt → pesan error & tidak tersimpan; tambah bidang QR → panel QR punya ECC default M & quiet zone 4; ubah ECC ke H; ganti nama bidang via F2; tombol naik di panel lapisan menukar urutan (cek `data-layer-order`); sembunyikan bidang → tidak ada di kanvas; Delete menghapus; Ctrl+D menambah; ubah urutan via keyboard saja (Tab ke tombol naik, Enter) berhasil.
- [ ] **Step 2: Jalankan, pastikan gagal** — `pnpm test` / `pnpm e2e -- panels.spec.ts` → FAIL.
- [ ] **Step 3: Implementasi** — komponen + `fields.ts` + `shortcuts.ts`. Semua tombol ikon punya `aria-label` + tooltip; target klik ≥ 24×24 px; fokus terlihat; panel dapat dioperasikan keyboard; `Ctrl+S` memicu save (didaftarkan di Task 24). Test E2E memakai `data-testid` stabil.
- [ ] **Step 4: Verifikasi** — `pnpm test && pnpm check` PASS; `pnpm e2e -- panels.spec.ts` PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(editor): add properties panels, layers and keyboard shortcuts"`

---

### Task 24: Beranda + wizard langkah 1–2 (tata letak & data peserta)

**Files:**
- Create: `src/routes/{Home.svelte, LayoutStep.svelte, DataStep.svelte}`, `src/lib/panels/{WizardStepper.svelte, NewTemplateDialog.svelte, PrivacyNote.svelte, DataImportPanel.svelte, ColumnSettings.svelte, MappingPanel.svelte, DataTable.svelte}`, `src/lib/data/table.ts` + `table.test.ts`, `src/lib/panels/{mapping.test.ts (perluas), column-settings.test.ts}`, `e2e/wizard-data.spec.ts`
- Modify: `src/App.svelte` (router sederhana berbasis state: home/editor/wizard), `src/lib/i18n/*`, `src/lib/stores/project.svelte.ts` (load/create project, `dirty`, autosave), `src/lib/ipc/mock.ts`

**Interfaces:**
- Consumes: command IPC Task 19–20, `ProjectStore`, `wizard`, `Stage`, panel Task 23.
- Produces:
  - `Home.svelte`: tiga aksi utama — "Buat Template Baru" (dialog), "Mulai dari Template Siap Pakai" (grid 6 preset dari `templates/index.json` yang di-embed saat build; memuat `.ckproj` preset via dialog? **Pin:** preset disalin ke `resources/templates/*.ckproj` saat build (dibuat Task 26) dan dibuka lewat command `load_project` dengan path resource; bila belum ada di task ini, tombolnya menampilkan daftar kosong + state "Preset belum tersedia" — test Task 26 memastikan 6 item), "Proyek Terakhir" (daftar dari `localStorage` maks 8: path, nama, tanggal; klik → `load_project`; tidak ada → petunjuk), `PrivacyNote` permanen: "Semua data diproses di komputer Anda. Tidak ada data yang diunggah." Bahasa Indonesia default, tombol ganti bahasa ID/EN di header.
  - `NewTemplateDialog.svelte`: nama template (default "Sertifikat Baru"), tombol pilih berkas (dialog `open` filter `png,jpg,jpeg,pdf`; file dari dialog HRUS melewati Rust: `add_background_asset`), preset kertas (default **F4/Folio 215×330 mm**), orientasi (otomatis dari rasio berkas bila "Sesuaikan dengan berkas" dicentang), margin default 10 mm; PDF → pilih halaman (jika > 1 halaman: panggil `add_background_asset(path, page)`; daftar halaman didapat dengan memanggil `add_background_asset` halaman 0 lalu membaca `page_size`? **Pin:** command `add_background_asset` menerima `page`, dan untuk mengetahui jumlah halaman dialog menampilkan input nomor halaman 1..N dengan N diminta lewat command baru? — **Sederhanakan:** `add_background_asset` mengembalikan `pageCount` di `AssetInfo` (tambah field `page_count: u32`) dan bila PDF multi-halaman memakai halaman `page.unwrap_or(0)`; UI menampilkan pemilih halaman 1..`page_count` setelah impor pertama dan memanggil ulang bila berubah). Bila `page_size` ada dan "Sesuaikan dengan berkas" aktif → set `page.width/height` ke ukuran halaman PDF.
  - `WizardStepper.svelte`: 4 langkah berlabel **Tata Letak → Data Peserta → Pratinjau → Ekspor**, status selesai/aktif/terkunci, bisa diklik hanya untuk langkah yang sudah tercapai; selalu terlihat; menyimpan `currentStep/furthestStep` di `project.ui` (autosave).
  - `LayoutStep.svelte`: `Stage` + panel bidang (tombol tambah: Teks, Teks Data, Nomor Otomatis, Kode QR, Gambar, Tanda Tangan) + `PropertiesPanel` + `LayersPanel`; tombol "Simpan & Keluar" (simpan proyek ke path dialog `save`; autosave ke `autosaveProject` debounce 800 ms saat `dirty`, status "Tersimpan otomatis" `role="status"`); tombol "Lanjut ke Data Peserta →" (disabled bila template invalid / belum ada bidang teks data / belum ada latar; alasan ditampilkan di `title` + teks bantuan). `getPreview` dipanggil dengan template saat ini + `row` data contoh atau baris terpilih.
  - `DataStep.svelte`: tombol "Pilih File Data…" (dialog `open` filter `csv,tsv,txt,xlsx,xls,ods` → `importData`); `DataImportPanel`: info file, encoding & delimiter terdeteksi (CSV: dropdown encoding UTF-8/UTF-16LE/Windows-1252 + delimiter koma/titik koma/tab/pipa/otomatis), sheet (XLSX), toggle "Baris pertama adalah judul kolom", "Terapkan" (reparse) — perubahan memanggil `reparseData`; `ColumnSettings`: per kolom nama, tipe (Teks/Angka/Tanggal/Boolean) + jika Tanggal: format masukan (`dd/MM/yyyy`/`MM/dd/yyyy`/`yyyy-MM-dd`) & gaya keluaran (Panjang `30 Desember 2026`/Pendek `30/12/2026`/ISO), jika Angka: desimal; `MappingPanel`: daftar placeholder yang dipakai template (dari field teks/QR/gambar + pola nama) → dropdown kolom data (opsi "(langsung: nama kolom)" + kolom), saran otomatis dari `suggestMapping`, status ✓ / ! (kolom tidak ada) / – (opsional); `DataTable`: tabel virtual (hanya render baris terlihat; `table.ts`: `visibleRange(scrollTop, rowHeight, viewportHeight, total, overscan = 8)`), kolom: #, status (label teks + ikon, bukan warna saja: Siap / Perhatian / Perbaiki / Dilewati), sel; edit inline (double-click / Enter → input; Enter/blur commit → `editCell`; Esc batal), tombol "Lewati"/"Aktifkan" per baris (`skipRow`), panel detail issue baris terpilih. Tombol **"Data Contoh"** memanggil `importSampleData(template)` (command Task 20 `import_sample_data`, 5 baris in-memory) dan mengisi dataset sesi. Tombol **"Unduh Templat CSV"** membuka dialog `save` lalu memanggil `saveTemplateCsv(path, kolomDariMapping)` (command Task 20 `save_template_csv`). Ringkasan lengkap: **"117 dari 120 baris akan dibuatkan PDF"** + jumlah Perhatian/Perbaiki/Dilewati; validasi otomatis setelah edit/reparse (debounce 300 ms) → `validateDataset`; tombol "Simpan Data Bersih" → dialog save → `saveDatasetCsv`; tombol "Kembali ke Tata Letak" & "Lanjut ke Pratinjau →" (disabled bila `ready + warning == 0`; alasan ditampilkan); banner peringatan bila dataset kosong/header 1 kolom ("Hanya terdeteksi 1 kolom. Coba pilih pemisah titik koma (;).").
- [ ] **Step 1: Tulis test gagal**
  - `table.test.ts`: `visibleRange(0, 32, 320, 1000)` → start 0, end ~18 (termasuk overscan 8); `visibleRange(3200, 32, 320, 1000)` → start 92, end 117; clamp di ujung.
  - `column-settings.test.ts`: mengubah tipe Tanggal → muncul pilihan format masukan & gaya keluaran; format masukan default `dd/MM/yyyy` untuk locale `id`.
  - `e2e/wizard-data.spec.ts` (mock): Beranda tampil 3 aksi + teks privasi; buka "Buat Template Baru" → default kertas "F4/Folio (215 × 330 mm)", orientasi, pilih berkas (mock) → masuk editor dengan preview PNG; tombol "Lanjut ke Data Peserta →" disabled sebelum ada bidang teks data (tambah via panel) lalu aktif; di langkah Data, pilih file (mock CSV `;` 120 baris + 1 kolom kotor) → tabel & ringkasan "… dari … baris akan dibuatkan PDF"; ubah delimiter ke koma → `reparse_data` dipanggil dan pesan 1 kolom muncul; buka pengaturan kolom → ubah tipe `nim` ke Teks (nol di depan tetap); `MappingPanel` menampilkan saran mapping; ubah mapping "Nama Penerima" → kolom lain → `getPreview` dipanggil dengan mapping baru; edit sel Budi → "Budi Santoso" (memanggil `edit_cell`), status berubah setelah validasi; tombol "Lewati" memanggil `skip_row`; ringkasan terbarui; reload halaman → proyek dipulihkan dari autosave (mock) dengan `currentStep`.
- [ ] **Step 2: Jalankan, pastikan gagal** — `pnpm test` / `pnpm e2e -- wizard-data.spec.ts` → FAIL.
- [ ] **Step 3: Implementasi** — komponen, router state di `App.svelte`, `commands.ts`/`mock.ts` (termasuk `importSampleData`), tambahan `import_sample_data_impl` di Rust + test-nya; pastikan `getPreview` di-debounce 150 ms di store editor (bukan di setiap komponen). `WizardStepper` memakai `<ol>` + `aria-current="step"`. Semua teks dari `t()`.
- [ ] **Step 4: Verifikasi** — `pnpm test && pnpm check` PASS; `pnpm e2e -- wizard-data.spec.ts` PASS; `cargo nextest run -p certiforge-app` PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(ui): add home, wizard steps for layout and participant data"`

---

### Task 25: Wizard langkah 3–4, dialog progres, layar hasil, dan integrasi batch nyata

**Files:**
- Create: `src/routes/{PreviewStep.svelte, ExportStep.svelte, ResultView.svelte}`, `src/lib/panels/{ExportOptions.svelte, ConflictDialog.svelte, ProgressDialog.svelte, ResultSummary.svelte}`, `src/lib/stores/job.svelte.ts`, `src/lib/export/naming.ts` + `naming.test.ts`, `src/lib/preview/select.ts` + `select.test.ts`, `e2e/export.spec.ts`
- Modify: `src/lib/ipc/{commands.ts, mock.ts, types.ts}`, `src/App.svelte`, `src/lib/i18n/*`

**Interfaces:**
- Consumes: `validateDataset`, `generateBatch`, `setJobPaused`, `cancelJob`, event `batch:progress|done|error`, `getRows`, `getPreview`, `ProjectStore`, `wizard`.
- Produces:
  - `preview/select.ts`: `pickLongestNameRow(rows: RowDto[], template: Template, mapping: Mapping): RowDto | null` — baris non-skipped dengan nilai placeholder nama (token pertama dari field `DataText` yang id/nama mengandung `nama`) terpanjang; `pickProblemRow(rows: RowDto[]): RowDto | null` — baris pertama berstatus Warning/Error; `rowToPreviewRow(row, columns, mapping, exportSequence): PreviewRow` (nilai sel dipetakan ke nama kolom kanonik).
  - `PreviewStep.svelte`: pratinjau besar (`getPreview` untuk baris terpilih; PNG dari PDF asli), dropdown cari peserta (filter nama/baris), tombol **"Nama terpanjang"**, **"Baris bermasalah"**, navigasi baris sebelumnya/berikutnya; panel issue baris (peringatan/error dengan nama bidang); banner "Memakai data contoh — hasil PDF akan memakai data peserta asli" bila dataset belum ada / memakai data contoh; tombol "Kembali ke Data Peserta" & "Lanjut ke Ekspor →" (disabled bila tidak ada baris siap).
  - `ExportStep.svelte`: tombol "Pilih Folder Tujuan…" (dialog `open({ directory: true })`), menampilkan path; `ExportOptions`: input "Penamaan Berkas" default `{nama}_{nomor}.pdf`, pratinjau 3 nama pertama untuk data nyata (validasi token inline; token tak dikenal → pesan + tombol lanjut disabled), toggle "Buat arsip ZIP" (default aktif), toggle "Gabungkan semua jadi satu PDF (gabungan.pdf)" (default nonaktif), radio "Jika nama berkas sudah ada": **Ganti Nama (disarankan)** / Timpa / Lewati, info jika folder sudah berisi berkas bentrok (hitung dari 3 nama pertama? **Pin:** tampilkan `ConflictDialog` saat mulai bila folder tujuan berisi file dengan nama sama dengan salah satu `planned_name` — dicek Rust lewat command `check_conflicts(outputDir, fileNames) -> Vec<String>`; tambahkan command ini ke Task 20), ringkasan "Akan membuat N PDF", tombol utama "Mulai Ekspor" → `validateDataset` (bila belum/kedaluwarsa) lalu `generateBatch({ template, datasetId, namingPattern, outputDir, createZip, combinePdf, conflictPolicy, rowIndices: null })` → buka `ProgressDialog`.
  - `job.svelte.ts`: `class JobStore` — `status: 'idle'|'running'|'paused'|'zipping'|'combining'|'done'|'error'|'cancelled'`, `done`, `total`, `failed`, `current`, `etaSeconds: number | null` (dihitung setelah `done >= 5`: rata-rata durasi per berkas × sisa; menggunakan `performance.now()`), `report: BatchReport | null`, `error: CoreErrorDto | null`; langganan event (dibersihkan saat unmount); `pause()`, `resume()`, `cancel()` memanggil command.
  - `ProgressDialog.svelte`: `<dialog>` modal (`aria-modal="true"`, fokus terkurung), progress bar `role="progressbar"` + teks "12 dari 120 berkas", ETA ("Sekitar 18 detik lagi"), nama berkas saat ini, tombol "Jeda"/"Lanjutkan" (`setJobPaused`), tombol "Batalkan…" → konfirmasi ("PDF yang sudah dibuat tetap tersimpan") → `cancelJob`; event `batch:error` → tampilan error dengan tombol "Tutup" & "Coba Lagi"; `Escape` tidak menutup paksa saat berjalan (hanya lewat tombol).
  - `ResultView.svelte` + `ResultSummary.svelte`: setelah `batch:done` — ringkasan Berhasil / Gagal / Dilewati (angka + label, bukan warna saja), daftar baris gagal (baris, nama berkas, alasan dari `message`/`code`) maks 200 dengan scroll; tombol **"Buka Folder"** (`opener` plugin `revealItemInDir` pada laporan/hasil? **Pin:** `openPath(outputDir)`), **"Coba Lagi yang Gagal"** (bila `failed > 0`: `generateBatch` dengan `rowIndices` = baris gagal dari `report.files` yang status `Error` dan masih ada di validasi; memakai `namingPattern` & opsi sama), "Simpan Laporan CSV" = salin `laporan-ekspor.csv`? **Pin:** laporan sudah ada di folder output; tombol diganti "Buka Laporan" → `openPath(reportCsvPath)`; "Selesai / Kembali ke Beranda"; catatan bila `cancelled`: "Dibatalkan — X PDF berhasil dibuat" + tombol "Lanjutkan yang Belum" (bila ada baris exportable yang belum tertulis: `rowIndices` = sisa).
- [ ] **Step 1: Tulis test gagal**
  - `select.test.ts`: baris nama terpanjang dipilih (abaikan skipped); fallback `null` bila tidak ada token nama; `pickProblemRow` memilih Warning lebih dulu sesuai urutan baris.
  - `naming.test.ts` (frontend): `previewNames(pattern, sampleRows, 3)` mengganti `{nama}`/`{nomor}` (autoNumber field `start + exportSequence`) dan menampilkan `sertifikat-0003.pdf` bila kosong; `validateNamingPattern` menolak pola tanpa `.pdf` atau kurung tak seimbang.
  - `e2e/export.spec.ts` (mock): langkah Pratinjau menampilkan PNG, klik "Nama terpanjang" → dropdown berpindah ke baris terpanjang dan `getPreview` dipanggil untuk baris itu; `pickProblemRow` menampilkan issue; langkah Ekspor: default pola `{nama}_{nomor}.pdf`, pratinjau 3 nama tampil, ubah pola ke `sertifikat-{nama}.pdf` → pratinjau berubah; toggle ZIP; pilih folder (mock) → "Mulai Ekspor" memanggil `generate_batch`; dialog progres muncul: "0 dari 5", lalu event progress `done: 4` → tombol "Jeda" memanggil `set_job_paused(true)`, "Lanjutkan" `false`; klik "Batalkan…" → konfirmasi → `cancel_job`; event `batch:done` dengan 2 gagal → layar hasil menampilkan "3 Berhasil · 2 Gagal"; tombol "Coba Lagi yang Gagal" memanggil `generate_batch` dengan `rowIndices` = 2 baris gagal; setelah `batch:done` sukses semua → tombol "Buka Folder" ada; simulasi `batch:error` menampilkan pesan error.
- [ ] **Step 2: Jalankan, pastikan gagal** — `pnpm test` / `pnpm e2e -- export.spec.ts` → FAIL.
- [ ] **Step 3: Implementasi** — komponen + store; tambahkan `check_conflicts` + `openPath` wrapper (`@tauri-apps/plugin-opener`), `mock.ts` mensimulasikan event batch dengan interval 30 ms; semua copy lewat `t()`. Dialog memakai `<dialog>` + `showModal()`, fokus awal ke tombol aman, `aria-live="polite"` untuk perubahan status (bukan tiap persen: umumkan tiap 10% atau saat berubah status).
- [ ] **Step 4: Verifikasi** — `pnpm test && pnpm check` PASS; `pnpm e2e -- export.spec.ts` PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(export): add preview step, export options, progress dialog and result view"`

---

### Task 26: 6 template preset, i18n ID/EN lengkap, dan audit aksesibilitas WCAG 2.2 AA

**Files:**
- Create: `design/presets/{pelatihan-f4-lanskap,piagam-f4-lanskap,surat-tugas-a4, kursus-a4,kartu-peserta-a6,piagam-komunitas-f4}.svg` + pasangan `.json`, `crates/certiforge-cli/src/bin/make_presets.rs`, `templates/*.ckproj` (6 hasil generate, di-commit), `templates/index.json`, `src/lib/i18n/i18n.test.ts` (perluas), `e2e/a11y.spec.ts`, `docs/ACCESSIBILITY.md`
- Modify: `crates/certiforge-app/tauri.conf.json` (`bundle.resources: ["../../templates/*"]`), `Home.svelte` (daftar preset), `src/lib/i18n/{id.ts,en.ts}` (lengkapi semua kunci), `crates/certiforge-cli/src/main.rs` (tidak perlu—binary terpisah), `.github/workflows/ci.yml` (install browser Playwright + jalankan e2e mock)

**Interfaces:**
- Consumes: core (`read_ckproj`, `validate_template`, `render_preview`, `resvg` via `usvg`/`tiny-skia`? gunakan `resvg = "0.51"` di cli), `t()`.
- Produces:
  - Enam preset (nama file, halaman, judul):
    1. `pelatihan-f4-lanskap.ckproj` — F4 lanskap 330×215 mm — "Sertifikat Pelatihan"
    2. `piagam-f4-lanskap.ckproj` — F4 lanskap — "Piagam Penghargaan"
    3. `surat-tugas-a4.ckproj` — A4 potret 210×297 mm — "Surat Tugas"
    4. `kursus-a4.ckproj` — A4 potret — "Sertifikat Kursus"
    5. `kartu-peserta-a6.ckproj` — A6 potret 105×148 mm — "Kartu Peserta"
    6. `piagam-komunitas-f4.ckproj` — F4 potret 215×330 mm — "Piagam Komunitas"
  - `design/presets/<slug>.svg`: latar vektor orisinal (bentuk geometris, border, pita; warna netral/hangat; **tanpa** logo/merek pihak ketiga; teks hias boleh dikosongkan—teks isi berasal dari field). `design/presets/<slug>.json`: `{ "name": "...", "page": {"widthMm":…, "heightMm":…, "marginMm":10}, "fields": [ … Field JSON … ], "export": {…} }` dengan placeholder data `{{nama}}`, `{{nomor}}` (autoNumber key `nomor`), `{{instansi}}`/`{{acara}}`/`{{tanggal}}` (token data), QR contoh opsional `https://contoh.ac.id/verify/{{nomor|urlencode}}`, tanda tangan `assets/ttd.png` (SVG garis tanda tangan orisinal dirender ke PNG).
  - `make_presets.rs` (`cargo run -p certiforge-cli --bin make_presets -- design/presets templates`): render SVG latar ke PNG 300 DPI (`resvg::render` dengan `usvg::Tree` + `tiny_skia::Pixmap`, ukuran px = mm × 300 / 25.4) → tulis `assets/background.png`; tanda tangan → `assets/ttd.png`; tulis `ProjectPackage` lewat `write_ckproj`; tulis `templates/index.json` (`[{ "slug", "title", "file", "widthMm", "heightMm" }]`). Deterministik (byte sama untuk input sama → timestamp ZIP tetap? bila tidak, test hanya membandingkan isi).
  - `src/lib/i18n/i18n.test.ts`: paritas kunci `id` ↔ `en` (set sama), tidak ada nilai kosong, tidak ada kunci `t()` literal di `src/**/*.svelte|ts` yang hilang dari katalog (scan regex `t\('([a-z0-9_.]+)'` di test — abaikan kunci dinamis `t(\`error.${...}\`)`, yang diuji terpisah dengan daftar `Code`), glosarium ID wajib ada (`Tata Letak`, `Bidang`, `Data Peserta`, `Pratinjau`, `Ekspor`, `Folder Tujuan`, `Penamaan Berkas`, `Urungkan`, `Coba Lagi`, `Jeda`, `Batalkan`), semua varian `Code` punya `error.<Code>` di kedua bahasa.
  - `e2e/a11y.spec.ts`: untuk setiap layar (Beranda, Tata Letak, Data Peserta, Pratinjau, Ekspor, dialog Progres) jalankan `@axe-core/playwright` (`new AxeBuilder({ page }).analyze()`), gagalkan bila ada pelanggaran `impact` `serious`/`critical`; uji keyboard-only: Tab mencapai tombol utama tiap layar, fokus terlihat (outline tidak `none`), tidak ada focus trap; `prefers-reduced-motion` menonaktifkan animasi (cek computed `animation-duration`/`transition-duration` ≤ 0.01s pada elemen beranimasi); target klik tombol ikon ≥ 24×24 px.
  - `docs/ACCESSIBILITY.md`: ringkasan kepatuhan WCAG 2.2 AA (alternatif drag, target 24 px, kontras, fokus, status `aria-live`, reflow 200%), daftar yang belum diuji (pembaca layar NVDA manual), cara menjalankan axe.

- [ ] **Step 1: Tulis test gagal**
  - `crates/certiforge-cli/tests/presets.rs`:

```rust
#[test]
fn six_presets_load_validate_and_render() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates");
    let index: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(root.join("index.json")).unwrap()).unwrap();
    assert_eq!(index.len(), 6);
    let fonts = certiforge_core::text::FontBook::bundled();
    for item in &index {
        let pkg = certiforge_core::project::read_ckproj(&root.join(item["file"].as_str().unwrap())).unwrap();
        assert!(certiforge_core::validate_template(&pkg.project.template).iter().all(|i| i.severity != certiforge_core::Severity::Error));
        assert_eq!(pkg.project.template.page.width.0, item["widthMm"].as_i64().unwrap() as i32 * 100);
        let assets = certiforge_core::assets::MemoryAssets(pkg.assets.clone());
        let mut values = std::collections::BTreeMap::new();
        values.insert("nama".to_string(), "Budi Santoso".to_string());
        values.insert("instansi".to_string(), "Universitas Contoh".to_string());
        values.insert("acara".to_string(), "Pelatihan".to_string());
        values.insert("tanggal".to_string(), "2026-12-30".to_string());
        let row = certiforge_core::layout::RowData { row_index: 2, export_sequence: 0, values, auto_numbers: Default::default() };
        let out = certiforge_core::preview::render_preview(&pkg.project.template, &row, &fonts, &assets, None, &Default::default()).unwrap();
        assert!(out.png.starts_with(&[0x89, b'P', b'N', b'G']));
        let has_dummy_asset = pkg.assets.keys().any(|k| k.contains("ttd"));
        assert!(has_dummy_asset);
        assert!(!out.issues.iter().any(|i| i.severity == certiforge_core::Severity::Error), "{:?}", out.issues);
    }
}
```

  - `i18n.test.ts` & `e2e/a11y.spec.ts` seperti di atas.
- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-cli --test presets` → FAIL; `pnpm test` → FAIL (kunci belum lengkap); `pnpm e2e -- a11y.spec.ts` → FAIL.
- [ ] **Step 3: Implementasi** — gambar SVG latar orisinal (lakukan dengan teliti: margin aman 10 mm, area teks tengah, kontras teks terhadap latar ≥ 4,5:1), tulis JSON field, jalankan `make_presets` → blessing setelah memeriksa 6 PNG pratinjau secara visual; lengkapi katalog ID/EN & ganti semua string tersisa ke `t()`; perbaiki pelanggaran axe (label, kontras, landmark, heading order, `lang="id"`/`en` di `<html>` mengikuti locale). Perbarui `Home.svelte` agar menampilkan 6 preset dari `templates/index.json` (via `import.meta.glob` atau fetch resource di dev/build — **pin:** salin `templates/index.json` + `.ckproj` ke `public/templates/` saat build dengan skrip `scripts/copy-templates.mjs` di `prebuild`/`predev`, sehingga frontend dapat `fetch('/templates/index.json')` dan membuka preset lewat command `load_project` dengan path resource `resourceDir/templates/<file>`; di mode mock, `mock.ts` memuat preset JSON tertanam). Tambahkan `docs/ACCESSIBILITY.md`.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-cli --test presets` PASS; `pnpm test && pnpm check && pnpm build` PASS; `pnpm e2e -- a11y.spec.ts` PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(templates): add six presets, complete id/en localization and wcag 2.2 aa checks"`

---

## M6 — Packaging, Updater, Rilis

### Task 27: Bundle NSIS per-user, ikon, updater bertanda tangan, workflow rilis

**Files:**
- Create: `crates/certiforge-app/icons/*` (hasil `cargo tauri icon design/icon.svg`, orisinal), `design/icon.svg`, `.github/workflows/release.yml`, `docs/RELEASE.md`, `scripts/smoke-release-checklist.md` (bagian dari `docs/RELEASE.md`)
- Modify: `crates/certiforge-app/{Cargo.toml, tauri.conf.json, capabilities/main.json}`, `crates/certiforge-app/tests/release_config.rs`, `crates/certiforge-app/src/lib.rs` (plugin updater + menu "Periksa pembaruan…" memanggil `updater().check()`), `.github/workflows/ci.yml` (job `pins`), `src/lib/i18n/*` (copy updater)

**Interfaces:**
- Consumes: `tauri-plugin-updater = "2"` (JS `@tauri-apps/plugin-updater`), `tauri-action` pinned, `actions/attest-build-provenance` pinned, secret environment `release` (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`).
- Produces:
  - `tauri.conf.json`: `bundle.active = true`, `bundle.targets = ["nsis"]`, `bundle.icon` daftar ikon, `bundle.windows.nsis.installMode = "currentUser"`, `bundle.windows.nsis.languages = ["Indonesian", "English"]` (bila didukung; jika tidak, default), `bundle.createUpdaterArtifacts = true`, `plugins.updater = { pubkey: "<kunci publik minisign>", endpoints: ["https://github.com/certiforge/certiforge/releases/latest/download/latest.json"] }` (ganti owner/repo saat repo dibuat; tidak boleh berisi private key). Capability `main.json` menambah `updater:default`.
  - UI: tombol menu "Periksa pembaruan…" (manual default, tidak ada check otomatis di 1.0), dialog menampilkan versi baru + catatan rilis → "Unduh & Pasang" (plugin updater memverifikasi tanda tangan minisign), restart; error jaringan → pesan "Tidak dapat memeriksa pembaruan. Periksa koneksi internet Anda." tanpa mengganggu pekerjaan; **tidak ada check saat start** di v1.0 (auto-check opt-in ditunda; `PRIVACY.md` menyatakan manual).
  - `release.yml`: trigger `push: tags: ['v*']`; `permissions: contents: read` di level workflow; job `publish`: `environment: release` (reviewers wajib), `permissions: { contents: write, id-token: write, attestations: write }`, langkah: checkout, pnpm + rust, `cargo nextest run --workspace` (gerbang cepat sebelum build), `tauri-apps/tauri-action` pinned SHA dengan `tagName`, `releaseName`, `draft: true`, `prerelease` dari input workflow_dispatch, `args: --bundles nsis`, env `TAURI_SIGNING_PRIVATE_KEY` & password dari secret environment, `includeUpdaterJson: true`; langkah setelahnya: buat `SHA256SUMS.txt`, SBOM CycloneDX (`cargo cyclonedx --format json --override-filename sbom.cdx.json` atau `cargo sbom`), `actions/attest-build-provenance` untuk installer + `latest.json`, unggah aset tambahan ke draft release, **verifikasi `latest.json` memuat signature untuk installer**, lalu publish release (immutable: semua aset final sebelum publish). Semua `uses:` di-pin ke 40-hex commit SHA. Channel `stable` = `latest.json`; `beta` = `latest-beta.json` (workflow terpisah/pola sama; endpoint beta ditambahkan saat channel beta dipakai).
  - `release_config.rs`:

```rust
#[test]
fn bundle_and_updater_config() {
    let cfg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tauri.conf.json")).unwrap()).unwrap();
    assert_eq!(cfg["bundle"]["active"], true);
    assert_eq!(cfg["bundle"]["targets"], serde_json::json!(["nsis"]));
    assert_eq!(cfg["bundle"]["windows"]["nsis"]["installMode"], "currentUser");
    assert_eq!(cfg["bundle"]["createUpdaterArtifacts"], true);
    let up = &cfg["plugins"]["updater"];
    let pubkey = up["pubkey"].as_str().unwrap();
    assert!(pubkey.len() > 40 && !pubkey.contains("PRIVATE KEY"));
    assert!(up["endpoints"][0].as_str().unwrap().starts_with("https://github.com/"));
}

#[test]
fn every_action_is_sha_pinned_and_release_is_gated() {
    for wf in ["ci.yml", "release.yml"] {
        let text = std::fs::read_to_string(format!("{}/../../.github/workflows/{wf}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        for line in text.lines().filter(|l| l.trim_start().starts_with("- uses:") || l.trim_start().starts_with("uses:")) {
            let r = line.split('@').nth(1).unwrap().split_whitespace().next().unwrap();
            assert!(r.len() == 40 && r.chars().all(|c| c.is_ascii_hexdigit()), "{wf}: {line}");
        }
    }
    let rel = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.github/workflows/release.yml")).unwrap();
    assert!(rel.contains("environment: release"));
    assert!(rel.contains("draft: true") && rel.contains("includeUpdaterJson: true"));
    assert!(!rel.contains("pubkey:") && rel.contains("secrets.TAURI_SIGNING_PRIVATE_KEY"));
    let ci = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.github/workflows/ci.yml")).unwrap();
    assert!(ci.contains("cargo deny check") && ci.contains("cargo audit") && ci.contains("pnpm test"));
}
```

  - `docs/RELEASE.md` (wajib memuat): opsi signing (v0.x unsigned + SHA-256; **Certum Open Source €49/tahun** atau **SignPath Foundation** gratis untuk OSS setelah ada rilis & reputasi — syarat tanpa commercial dual-licensing; Azure Artifact Signing tidak tersedia untuk Indonesia; EV bukan bypass SmartScreen instan), cara membuat & menyimpan kunci minisign (private key hanya di secret environment `release`, backup offline), alur `release` environment + reviewers, langkah membuat tag `v0.1.0`, checklist uji manual sebelum publish (Windows 11 bersih + Windows 10 22H2, DPI 125%/150%, VM tanpa internet, cetak fisik A4 & F4 ukur penggaris, scan QR 2 ponsel, update vX → vX+1), catatan immutable release, channel stable/beta, SemVer.
- [ ] **Step 1: Tulis test gagal** — `release_config.rs` (di atas) + `cargo nextest run -p certiforge-app --test release_config` → FAIL.
- [ ] **Step 2: Implementasi** — `design/icon.svg` (monogram "CK"/kartu sertifikat geometris orisinal) → `cargo tauri icon design/icon.svg`; buat pasangan kunci minisign lokal untuk dev (`cargo tauri signer generate -w $env:USERPROFILE\.tauri\certiforge.key`) — **public key** masuk `tauri.conf.json`, private key TIDAK pernah di-commit (`.gitignore`: `*.key`, `*.key.pub`? pubkey boleh); daftarkan secret di GitHub environment `release`; tulis workflow + `RELEASE.md`. Resolve SHA setiap Action via `gh api repos/<owner>/<repo>/commits/<tag> --jq .sha` (catat versi tag di komentar). Jalankan build lokal bila NSIS tersedia: `pnpm tauri build` (Windows) → cek installer di `target/release/bundle/nsis/`; bila lingkungan tidak punya NSIS/network, biarkan workflow rilis yang membuktikan dan catat di PR.
- [ ] **Step 3: Jalankan, pastikan lulus** — `cargo nextest run -p certiforge-app --test release_config` → PASS; `cargo deny check` → PASS; `gh workflow view release.yml` tidak wajib. Verifikasi manual lokal: `pnpm tauri build` menghasilkan `*-setup.exe` (NSIS per-user).
- [ ] **Step 4: Commit** — `git add -A && git commit -m "build(release): add nsis bundle, signed updater and gated release workflow"`

---

## M7 — Hardening & Go-Live

### Task 28: Fuzz target, properti no-panic, path panjang Windows, CI keamanan & anggaran performa

**Files:**
- Create: `fuzz/{Cargo.toml, fuzz_targets/template_parse.rs, token_render.rs, sanitize_filename.rs, csv_sniff.rs, ckproj_read.rs}`, `.github/workflows/{fuzz.yml, codeql.yml}`, `crates/certiforge-core/src/fsutil.rs`, `crates/certiforge-core/tests/fuzz_invariants.rs`, `crates/certiforge-core/tests/windows_long_path.rs`, `docs/PERF_BUDGET.md`
- Modify: `crates/certiforge-core/src/{project.rs, batch/mod.rs}` (pakai `fsutil::to_fs_path` untuk semua path tulis/baca), `crates/certiforge-app/src/commands.rs` (save/load/autosave pakai helper), `.github/workflows/{ci.yml, release.yml}` (tambah workflow ke tes pin), `crates/certiforge-app/tests/release_config.rs` (loop semua file di `.github/workflows`), `.gitignore` (`fuzz/target`, `fuzz/corpus`, `fuzz/artifacts`)

**Interfaces:**
- Consumes: semua parser & penulis file core.
- Produces:
  - `fsutil::to_fs_path(path: &Path) -> PathBuf` — di Windows, untuk path absolut yang panjangnya ≥ 240 karakter, tambahkan prefix verbatim (`\\?\` untuk `C:\…`, `\\?\UNC\` untuk `\\server\…`); path relatif dikembalikan apa adanya; non-Windows mengembalikan `path.to_path_buf()`. Dipakai di `write_ckproj`, `read_ckproj`, `run_batch` (file `.part`, rename, ZIP, laporan), autosave. Nama yang ditampilkan ke pengguna tetap path asli.
  - Fuzz targets (libFuzzer, `arbitrary`): masing-masing memanggil `serde_json::from_slice::<Template>` + `validate_template`; `format::token::parse` + `render` (lookup selalu `Some`); `naming::sanitize_component` + `render_filename`; `ingest::csv::sniff_csv` + `parse_csv` (opsi default); `project::read_ckproj` dari file temp (≤ 1 MB input). `fuzz.yml`: nightly, matrix 5 target, `cargo-fuzz` dipin, 60 detik per target, unggah corpus/artefak.
  - `fuzz_invariants.rs` (proptest, 256 kasus): `parse`/`render` tidak pernah panic untuk string Unicode sembarang; `sniff_csv` tidak panic untuk byte sembarang; `parse_csv` tidak panic untuk byte ≤ 4 KB (selalu `Ok` atau `Err`); `read_ckproj` tidak panic untuk arsip acak ≤ 8 KB; `sanitize_component` memenuhi invariant nama aman (sudah di Task 5, ulangi di sini untuk regresi).
  - `windows_long_path.rs`: buat temp dir bersarang hingga total path > 280 karakter (segmen 30–40 karakter), lalu `run_batch` dengan nama berkas 120 karakter (`"a".repeat(120)` + `.pdf`) → file ada & bisa dibaca (pakai `fsutil::to_fs_path`), laporan tertulis, tidak ada `.part`; `write_ckproj`/`read_ckproj` di path panjang → roundtrip.
  - `docs/PERF_BUDGET.md`: target dari ADR 0001 — 1.000 PDF (template sampel, 4 core) ≤ 120 detik; layout 1.000 baris ≤ 10 detik; ZIP 1.000 entri ≤ 30 detik; RSS puncak batch ≤ 1 GB; cara mengukur (`certiforge bench --rows 1000`, `cargo bench`), kebijakan regresi (curiga > 25% dari baseline ADR; catat hasil rilis di tabel), catatan shared runner CI tidak dipakai sebagai gerbang keras.
  - Workflow `codeql.yml` (pinned Actions, bahasa `javascript-typescript` + `rust` bila didukung; permissions minimal `security-events: write` hanya di job analyze).
- [ ] **Step 1: Tulis test gagal** — `fuzz_invariants.rs` & `windows_long_path.rs` (seperti di atas); `cargo check --manifest-path fuzz/Cargo.toml` → FAIL (crate belum ada).
- [ ] **Step 2: Jalankan, pastikan gagal** — `cargo nextest run -p certiforge-core --test fuzz_invariants --test windows_long_path` → FAIL (modul fsutil belum ada / path panjang gagal).
- [ ] **Step 3: Implementasi** — `fsutil.rs`, integrasi path, fuzz crate (`cargo fuzz init` lalu ganti target; `[workspace]` sendiri, `exclude` di root), workflow fuzz & CodeQL (pin SHA), `PERF_BUDGET.md` (isi angka aktual dari `certiforge bench --rows 1000` di mesin pengembang + ADR 0001). Perluas tes pin Action untuk semua file workflow.
- [ ] **Step 4: Verifikasi** — `cargo nextest run -p certiforge-core --test fuzz_invariants --test windows_long_path` → PASS; `cargo +nightly fuzz build` (di root `fuzz/`) → 5 target ter-build; jalankan singkat `cargo +nightly fuzz run sanitize_filename -- -runs=10000` → tanpa crash; `cargo deny check` & `cargo audit` → PASS.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "test: add fuzz targets, property invariants and windows long-path coverage"`

---

### Task 29: Dokumen OSS, kebijakan keamanan/privasi, smoke E2E Tauri, dan checklist go-live

**Files:**
- Create: `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, `ASSET_LICENSES.md`, `PRIVACY.md`, `SECURITY.md`, `.well-known/security.txt`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `CHANGELOG.md`, `CODEOWNERS`, `.github/ISSUE_TEMPLATE/{bug_report.yml, feature_request.yml, config.yml}`, `.github/PULL_REQUEST_TEMPLATE.md`, `docs/adr/{0002-project-format.md, 0003-qr-verification-policy.md}`, `docs/GO-LIVE-CHECKLIST.md`, `e2e-tauri/{package.json, wdio.conf.mjs, test/smoke.spec.mjs, README.md}`
- Modify: `crates/certiforge-app/src/{commands.rs, lib.rs}` (test hook dialog: hanya `#[cfg(debug_assertions)]`, env `CERTIFORGE_E2E_DIR` → path dialog `open/save` dikembalikan dari env tanpa membuka dialog native), `crates/certiforge-app/tests/docs_links.rs`, `.github/workflows/ci.yml` (langkah build lalu jalankan `docs_links` + e2e mock; e2e-tauri opsional nightly/manual)

**Interfaces:**
- Consumes: semua artefak sebelumnya; `e2e-tauri` memakai build debug `pnpm tauri build --debug` (exe di `target/debug/`).
- Produces:
  - `README.md` (Bahasa Indonesia, ringkas + tautan English summary): apa itu CertiForge, fitur, tangkapan layar (dari preset setelah ada), instalasi dari GitHub Releases, peringatan SmartScreen yang jujur (unsigned v0.x / status signing saat itu), cara build dari source (prasyarat: Rust 1.101, Node 24, pnpm, WebView2; `pwsh scripts/fetch-pdfium.ps1`; `pnpm install`; `pnpm tauri dev`), cara pakai 4 langkah, privasi (tanpa telemetry), lisensi, cara kontribusi (DCO), tautan `BRIEF.md`/docs.
  - `LICENSE-MIT` & `LICENSE-APACHE` (teks standar SPDX), `NOTICE` ("Copyright 2026 CertiForge contributors; licensed under MIT OR Apache-2.0"), `THIRD_PARTY_LICENSES.md` (tabel crate + lisensi; blok lisensi **PDFium** disalin apa adanya dari arsip `pdfium-binaries` yang dipakai, termasuk `licenses/`; font OFL; catatan `cargo deny`/`cargo cyclonedx` untuk regenerasi), `ASSET_LICENSES.md` (Plus Jakarta Sans OFL 1.1 + sumber; 6 preset orisinal CC0; ikon orisinal CC0; tidak ada merek pihak ketiga).
  - `PRIVACY.md`: data tidak dikirim ke internet; tanpa telemetry/akun/analytics; satu-satunya koneksi = pemeriksaan pembaruan manual (endpoint GitHub Releases) — berisi apa yang dikirim (versi aplikasi, OS) dan tidak (data peserta, template); file lokal yang ditulis (proyek `.ckproj`, autosave `%APPDATA%/id.certiforge.app/autosave`); log tanpa PII (lokasi log); UU PDP 27/2022: pengguna institusi adalah pengendali data, aplikasi memproses lokal; catatan `PP 33/2026` perlu verifikasi JDIH (bukan nasihat hukum).
  - `SECURITY.md`: versi yang didukung (rilis minor terakhir), pelaporan via GitHub Security Advisories (bukan issue publik) + email cadangan, SLA best-effort, ruang lingkup (file pengguna tidak tepercaya, updater, IPC; bukan luar lingkup: template berbahaya yang dibuat sendiri? tetap in-scope), threat model ringkas merujuk spec §8, penanganan PDFium CVE, kebijakan QR jujur, `security.txt` (RFC 9116, `Contact`, `Expires` setahun ke depan, `Canonical`).
  - `CONTRIBUTING.md`: setup dev, `cargo nextest`, `pnpm test`, `pnpm e2e`, commit Conventional Commits + **DCO** (`git commit -s`), checklist PR (test wajib, i18n ID/EN, a11y, tanpa telemetry, tanpa fitur di luar non-goals 1.0), cara menambah template/preset, kebijakan upgrade dependensi (pin versi patch untuk parser), ADR untuk keputusan arsitektur.
  - `CODE_OF_CONDUCT.md`: Contributor Covenant **3.0** (teks resmi, atribusi), kontak pelapor.
  - `CHANGELOG.md` (format Keep a Changelog, `Unreleased` + `0.1.0`), `CODEOWNERS` (`* @<owner>`), template issue/PR (formulir versi, OS, langkah reproduksi, tanpa data pribadi nyata — wajib memakai nama palsu), ADR 0002 (format `.ckproj`: ZIP container, skema, migrasi, keamanan, keputusan tidak menyimpan data peserta default) & ADR 0003 (kebijakan QR: v1.0 konten pengguna tanpa klaim keaslian; rencana v1.2 kunci penerbit Ed25519 / token acak + server verifikasi; payload tanpa PII).
  - `docs/GO-LIVE-CHECKLIST.md`: kotak centang — nama final & clearance (DJKI kelas 9/42 UMK Rp500k/kelas atau umum Rp2,8jt/kelas, cek USPTO/EUIPO bila global; RDAP domain `.id/.co.id/.com`; handle media sosial), repo GitHub publik bernama final, 5–8 wawancara pengguna Indonesia (panitia, staf akademik, trainer), `LOGO`/tangkapan layar, uji cetak fisik A4 & F4 (ukur penggaris), scan QR 2 ponsel, install di Windows 11 bersih + Windows 10 22H2, DPI 125%/150%, VM tanpa internet, updater vX → vX+1 (signature valid, downgrade ditolak), verifikasi checksum + attestation (`gh attestation verify`), `SECURITY.md`/`security.txt` aktif, tag `v1.0.0-rc.1` → `v1.0.0`, changelog ID/EN, backup kunci signing offline, keputusan signing (Certum OSS / SignPath).
  - `e2e-tauri/`: WebdriverIO + `tauri-driver` (MS Edge Driver sesuai versi WebView2); `wdio.conf.mjs` menyalakan `tauri-driver` dan menjalankan `target/debug/certiforge.exe` dengan `CERTIFORGE_E2E_DIR=<fixture>`; `smoke.spec.mjs`: Beranda → pilih preset "Sertifikat Pelatihan" → langkah Data → "Pilih File Data…" (dialog di-bypass hook → `peserta.csv` 3 baris) → mapping otomatis → validasi "3 dari 3" → Pratinjau menampilkan PNG → Ekspor → pilih folder (hook → temp `out`) → "Mulai Ekspor" → layar hasil "3 Berhasil" → verifikasi di disk: 3 PDF, ZIP, `laporan-ekspor.csv`. README menjelaskan cara menjalankan di Windows + bahwa smoke ini manual/nightly (tidak blocking PR karena butuh WebDriver). Hook dialog: di `commands.rs` fungsi `pick_path_for_dialog(kind, e2e)` — bila `cfg!(debug_assertions)` dan env `CERTIFORGE_E2E_DIR` ada → kembalikan path fixture (file bernama `data.csv`, `bg.png`, `out/`), selain itu panggil plugin dialog. **Hook hanya aktif di build debug dan tidak membaca env di build rilis** (terjamin oleh `#[cfg(debug_assertions)]`; tambah unit test `#[cfg(debug_assertions)]` bahwa env dibaca dan `#[cfg(not(debug_assertions))]` tidak dikompilasi).
  - `docs_links.rs`:

```rust
const REQUIRED: &[&str] = &["README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "THIRD_PARTY_LICENSES.md", "ASSET_LICENSES.md", "PRIVACY.md", "SECURITY.md", ".well-known/security.txt", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md", "CHANGELOG.md", "CODEOWNERS", "docs/GO-LIVE-CHECKLIST.md", "docs/adr/0002-project-format.md", "docs/adr/0003-qr-verification-policy.md"];
#[test]
fn required_docs_exist_and_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    for f in REQUIRED { assert!(root.join(f).is_file(), "missing {f}"); }
    for md in ["README.md", "CONTRIBUTING.md", "SECURITY.md", "PRIVACY.md"] {
        let text = std::fs::read_to_string(root.join(md)).unwrap();
        for target in markdown_relative_links(&text) { assert!(root.join(&target).exists(), "{md} -> {target}"); }
    }
    let sec = std::fs::read_to_string(root.join("SECURITY.md")).unwrap().to_lowercase();
    assert!(sec.contains("security advisor"));
    let priv_doc = std::fs::read_to_string(root.join("PRIVACY.md")).unwrap().to_lowercase();
    assert!(priv_doc.contains("telemetry") || priv_doc.contains("telemetri"));
    let contrib = std::fs::read_to_string(root.join("CONTRIBUTING.md")).unwrap();
    assert!(contrib.contains("Signed-off-by"));
    let txt = std::fs::read_to_string(root.join(".well-known/security.txt")).unwrap();
    assert!(txt.contains("Contact:") && txt.contains("Expires:"));
    let third = std::fs::read_to_string(root.join("THIRD_PARTY_LICENSES.md")).unwrap();
    assert!(third.contains("PDFium") && third.to_lowercase().contains("bsd"));
}
```

(`markdown_relative_links` = helper yang mengambil `](path)` relatif, mengabaikan `http(s)://`, `#`, `mailto:`.)

- [ ] **Step 1: Tulis test gagal** — `docs_links.rs` + jalankan `cargo nextest run -p certiforge-app --test docs_links` → FAIL.
- [ ] **Step 2: Implementasi** — tulis semua dokumen (isi nyata, tanpa placeholder "TBD"), hook dialog E2E, proyek `e2e-tauri` + `README.md`-nya, ADR. Salin lisensi PDFium dari `resources/pdfium/LICENSE` + `licenses/` hasil `fetch-pdfium.ps1` ke `THIRD_PARTY_LICENSES.md` (atau rujuk file di repo bila disalin ke `resources/pdfium/`). **Verifikasi fakta** sebelum menulis: `SECURITY.md`/`PRIVACY.md` sesuai perilaku nyata di kode (cek `commands.rs`, `lib.rs`), bukan aspirasi.
- [ ] **Step 3: Jalankan, pastikan lulus** — `cargo nextest run -p certiforge-app --test docs_links` → PASS; jalankan `e2e-tauri` smoke di mesin Windows dengan WebView2 + Edge Driver → lulus dan file output terverifikasi; bila driver tidak tersedia di lingkungan ini, catat sebagai item terbuka di PR dan di checklist (tidak mengklaim lulus).
- [ ] **Step 4: Verifikasi akhir** — `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace`, `cargo deny check`, `cargo audit`, `pnpm check`, `pnpm test`, `pnpm build`, `pnpm e2e` → semua hijau.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "docs: add oss community, privacy, security and go-live documentation"`

---

## Catatan Penutup Rencana

- **Urutan eksekusi wajib 1 → 29** karena Task 9–26 saling memakai tipe/signature dari task sebelumnya. Satu-satunya titik keputusan terbuka adalah ADR 0001 di Task 2 (engine PDF) yang hanya mengganti isi Task 13 tanpa mengubah trait/test.
- **Definisi selesai tiap task:** test yang ditulis di Step 1 lulus, tidak ada test lama yang merah, `fmt`/`clippy` bersih, tidak ada string UI hardcoded baru (lewat `t()`), dan commit tunggal dengan pesan Conventional Commit.
- **Bila sebuah task ternyata butuh file/signature di luar yang tertulis di sini**, perbarui blok **Interfaces → Produces** task terkait di dokumen ini dalam commit yang sama, agar task berikutnya membaca kontrak yang benar.
- **Keputusan pengguna (30 Des 2026, lihat spec §13):** nama final **CertiForge**; spec + rencana **disetujui**; lingkup MVP §5.2, OSS penuh, `MIT OR Apache-2.0` + DCO; *decision gate* PDF di Fase 0 tetap berlaku (ADR 0001). Konflik nama CertiForge disadari pengguna dan ditangani di checklist go-live (Task 29).
- **Yang tidak boleh dilakukan tanpa permintaan eksplisit pengguna:** memulai Task 1 (tahap ini berhenti di perencanaan; pengguna mengurus inisialisasi repo git/GitHub dan metode eksekusi sendiri), menambah fitur di luar lingkup 1.0 (email, PAdES, PDF/A, field kondisional, multi-halaman, cloud), atau memasukkan dependensi GPL/AGPL.

---

## Execution Handoff

Rencana implementasi lengkap (29 task, 7 milestone) tersimpan di `docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md` dan **disetujui pengguna sebagai dokumen perencanaan akhir**. **Eksekusi tidak dimulai pada tahap ini**; pengguna akan mengurus sendiri inisialisasi repo git/GitHub dan memilih metode eksekusi saat siap.

Saat pengguna memutuskan untuk mulai, dua cara eksekusi yang direkomendasikan:

1. **Subagent-Driven (disarankan)** — satu subagent segar per task, review di antara task. Cocok karena tiap task punya blok Interfaces/Test/Commit yang mandiri.
2. **Inline Execution** — eksekusi batch per milestone (M1…M7) dengan checkpoint review di akhir tiap milestone.

Prasyarat sebelum Task 1 (diurus pengguna): (a) repositori git lokal (`git init`) dan repo GitHub publik; (b) toolchain pengembangan di mesin Windows (Rust 1.101, Node 24, pnpm, WebView2 Runtime, NSIS via tauri-cli, akses unduh `fetch-pdfium.ps1`); (c) permintaan eksplisit untuk mulai mengeksekusi rencana.

