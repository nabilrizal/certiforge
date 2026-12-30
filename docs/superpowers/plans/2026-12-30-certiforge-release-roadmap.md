# CertiForge — Peta Jalan Rilis Bertahap (Pra-rilis → Stabil)

> **Status:** Dokumen perencanaan (30 Desember 2026) — **belum ada eksekusi**. Disusun menyertai spec `docs/superpowers/specs/2026-12-30-certiforge-design.md` dan rencana implementasi `docs/superpowers/plans/2026-12-30-certiforge-mvp-implementation.md`. Dokumen ini **tidak menambah task baru**; ia memetakan output 29 task ke tag rilis ber-versi, dengan gate kualitas dan kriteria keluar yang jelas.
>
> **Untuk pelaksana nanti:** jangan membuat tag atau mempublikasikan rilis sebelum pengguna meminta eksekusi. Nama produk final: **CertiForge**; tag & kanal memakai awalan `v`.

**Goal:** Mengubah 29 task implementasi menjadi rangkaian rilis pra-rilis yang dapat diuji pengguna nyata (alpha → beta → RC) sampai rilis stabil **v1.0.0**, tanpa rilis publik yang melanggar gate kualitas, privasi, atau keamanan.

**Prinsip rilis:**

1. **Setiap milestone berakhir pada artefak nyata**, bukan hanya "kode selesai" — kecuali R0 yang memang internal.
2. **Rilis kecil dan sering.** Umpan balik pengguna masuk sebelum fitur dibekukan (feature freeze di RC).
3. **Tidak ada rilis publik tanpa gate.** Gate otomatis (CI) + gate manual (uji di Windows bersih, cetak fisik, updater).
4. **Jujur soal status.** Unsigned = tulis terang-terangan + checksum + attestation; beta = label "pre-release"; tidak pernah mengklaim "terverifikasi" untuk QR.
5. **Kompatibilitas proyek dijamin mulai beta.1.** `.ckproj` dan semantik penomoran/nama berkas tidak boleh berubah tanpa migrasi sejak `v0.3.0-beta.1`; pra-beta boleh berubah tanpa pemberitahuan.
6. **Tanpa telemetry.** Umpan balik hanya lewat GitHub Issue/Discussion, sesi uji terpandu, dan wawancara — bukan pengumpulan data otomatis.
7. **Satu kanal stabil kosong sampai 1.0.0.** `latest.json` (stable) tidak pernah menunjuk ke pre-release; pre-release memakai `latest-beta.json` (beta/RC) atau manual unduh (alpha).

---

## 1. Ringkasan rilis

| Tahap | Versi / tag | Selesai di | Isi utama | Kanal | Audiens | Estimasi kumulatif* |
|---|---|---|---|---|---|---|
| **R0** | *(tanpa tag; `0.1.0-dev`)* | Task 8 (akhir M2) | ADR 0001, inti, format, `.ckproj`, ingest CSV/XLSX | artefak CI internal | tim | minggu 1–2,5 |
| **R1** | `v0.1.0-alpha.1` — "Inti & CLI" | Task 17 (akhir M3) | core lengkap + CLI `validate/generate/preview/bench`; layout, QR, PDF, pratinjau, batch | pre-release GitHub (manual, **tanpa updater**) | 2–3 penguji teknis | minggu 5,5–6,5 |
| **R2** | `v0.2.0-alpha.2` — "Editor" | Task 24 (akhir M4) | aplikasi Tauri: Beranda, Tata Letak, Data Peserta, pratinjau kanvas, simpan/muat proyek | pre-release GitHub (manual, tanpa updater) | 3–5 penguji internal | minggu 9–10 |
| **R3** | `v0.3.0-beta.1` — "Alur Lengkap" | Task 26 (akhir M5) | wizard 4 langkah penuh + batch UI + 6 preset + i18n ID/EN + axe a11y | pre-release GitHub publik (beta, tanpa updater) | 5–8 beta tester | minggu 10–11 |
| **R4** | `v0.4.0-beta.2` — "Rilis Resmi & Pembaruan" | Task 27 (akhir M6) | NSIS per-user, updater minisign, `release.yml` berpagar, checksum + attestation, `RELEASE.md` | **beta channel** (`latest-beta.json`) | beta tester | minggu 11–12 |
| **R5** | `v1.0.0-rc.1` (+ `rc.2` bila perlu) | Task 29 (akhir M7) | hardening (fuzz, path panjang, CodeQL), dokumen OSS/privasi/keamanan, smoke `tauri-driver`, feature freeze | beta channel + GitHub pre-release | pilot 5–8 pengguna, 2–3 institusi | minggu 12–13,5 |
| **R6** | `v1.0.0` — "Stabil" | setelah pilot | checklist go-live 100%, bukti uji, changelog ID/EN | **stable channel** (`latest.json`) | umum | minggu 13–15 |

\* Estimasi kumulatif untuk 1 pengembang ±30–35 jam/minggu, dihitung dari rentang total rencana implementasi 9–12 minggu + buffer pilot 1–2 minggu. Signing berbayar/eksternal (Certum, SignPath) **tidak** ada di jalur kritis: bila belum disetujui, rilis berjalan unsigned + checksum + attestation dan signing masuk di rilis patch berikutnya.

**Mengapa nomor versi melompat `0.4 → 1.0.0-rc`:** selama 0.x setiap minor (`0.1`, `0.2`, `0.3`, `0.4`) = satu gelombang kemampuan baru; `1.0.0-rc.N` adalah kandidat stabil tanpa fitur baru; `1.0.0` adalah rilis stabil pertama.

---

## 2. Detail tiap tahap rilis

### R0 — Dev builds internal (setelah Task 8, sebelum tag pertama)

- **Cakupan:** Task 1–8 (M0–M2). ADR 0001 (`docs/adr/0001-pdf-engine.md`) sudah diputuskan; workspace, model template, format token/tanggal/angka, penamaan, `.ckproj`, ingest CSV/XLSX lulus test.
- **Artefak:** tidak ada rilis GitHub. Hanya log CI hijau + artefak `workflow_dispatch` (opsional). Versi crate `0.1.0-dev` / belum dipublikasikan ke crates.io.
- **Yang belum ada (jelas):** layout teks, PDF final, QR, batch, GUI. Tidak ada pengguna luar.
- **Gate keluar R0 → R1:**
  - [ ] ADR 0001 berisi angka benchmark nyata (ms/dokumen, RSS, ukuran PDF, ukuran binary) untuk krilla/Typst/printpdf dan backend final dipilih.
  - [ ] `cargo nextest run --workspace`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `cargo deny check`, `cargo audit` hijau di CI `windows-latest`.
  - [ ] Test keamanan parser lulus: ZIP traversal/symlink/limit (Task 6), file `.xlsm` ditolak, CSV/XLSX kotor terbaca benar (Task 7–8).

---

### R1 — `v0.1.0-alpha.1` "Inti & CLI" (setelah Task 17)

- **Cakupan:** Task 9–17 (M3): FontBook + layout teks (shaping, wrap, auto-fit 0,25 pt), QR vektor + decode test, `plan_page`, validasi baris + penomoran deterministik, backend PDF final, rasterisasi PDFium, pratinjau dengan golden raster, mesin batch (paralel, jeda/batal, atomik, ZIP, `gabungan.pdf`, laporan CSV), CLI `validate | generate | preview | bench`, criterion bench.
- **Bisa dilakukan penguji:** membuat proyek `.ckproj` dari CLI/preset mentah, menjalankan `certiforge validate|generate|preview|bench` pada CSV/XLSX sendiri, memeriksa PDF, ZIP, `gabungan.pdf`, `laporan-ekspor.csv`, dan scan QR. **Belum ada GUI.**
- **Artefak rilis:**
  - `certiforge-cli-0.1.0-alpha.1-x64.zip` berisi `certiforge.exe`, `pdfium.dll` + lisensi PDFium, font Plus Jakarta Sans + OFL, `THIRD_PARTY_LICENSES` ringkas, `README-CLI.txt`.
  - `SHA256SUMS.txt`, `certiforge-sbom.cdx.json`, GitHub artifact attestation untuk zip.
  - Ditandai **pre-release**; tanpa `latest*.json`, tanpa updater artifacts; unsigned (instruksi: verifikasi checksum/attestation, SmartScreen tidak berlaku untuk zip CLI).
- **Gate keluar R1 → R2:**
  - [ ] Seluruh test R0 tetap hijau + semua test Task 9–17 hijau (termasuk golden raster yang sudah diperiksa visual dan decode QR semua level ECC).
  - [ ] Benchmark 1.000 baris (1 core/4 core) tercatat di `docs/PERF_BUDGET.md`; selisih dari target ADR 0001 dicatat dengan rencana perbaikan.
  - [ ] Uji manual CLI di Windows 11 bersih (VM) dengan 1 CSV kotor (pemisah `;`, desimal koma, Windows-1252, nama bergelar panjang) dan 1 CSV bersih: hasil PDF sesuai, laporan benar, QR ter-scan 2 ponsel.
  - [ ] Uji batch 300 baris: jeda/lanjutkan, batal (sebagian tersimpan, tanpa `.part`/`.zip` rusak), folder tujuan dengan nama bentrok (Rename/Overwrite/Skip).
  - [ ] 2–3 penguji teknis mencoba CLI dan mengisi formulir umpan balik; semua bug P0/P1 tertutup (P2 boleh terbuka dengan issue).
  - [ ] Zona waktu/format angka: `30/12/2026` → `30 Desember 2026` benar di mesin dengan locale sistem apa pun.

---

### R2 — `v0.2.0-alpha.2` "Editor" (setelah Task 24)

- **Cakupan:** Task 18–24: shell Tauri 2 dengan CSP ketat & capability tanpa `fs:`, command aset/proyek/pratinjau/font, command dataset/validasi/batch (Rust), tipe IPC + store + undo/redo, kanvas Moveable + snapping + guide + penggaris, panel properti & lapisan, pintasan keyboard, Beranda + langkah **Tata Letak** dan **Data Peserta** (impor, pengaturan kolom, mapping otomatis, tabel virtual, edit inline, validasi, data contoh, simpan data bersih, autosave).
- **Bisa dilakukan penguji:** wizard end-to-end untuk Beranda → Tata Letak → Data Peserta dengan pratinjau asli di kanvas, simpan/muat `.ckproj`, autosave; **ekspor dari UI belum ada** (masih lewat CLI R1).
- **Artefak:** `CertiForge_0.2.0-alpha.2_x64-setup.exe` (NSIS per-user, unsigned), `SHA256SUMS.txt`, SBOM, attestation; pre-release GitHub; tanpa updater.
- **Gate keluar R2 → R3:**
  - [ ] Semua test Rust + frontend (`pnpm test`, `pnpm check`, `pnpm build`) + E2E mock `editor.spec.ts`, `panels.spec.ts`, `wizard-data.spec.ts` hijau di CI.
  - [ ] Uji `config_security.rs` + audit manual: tidak ada izin `fs:`, CSP tanpa konten remote, path output hanya dari dialog.
  - [ ] Instal/uninstall bersih di Windows 11 bersih dan Windows 10 22H2; aplikasi start < 3 detik; DPI 100/125/150% kanvas & panel tidak terpotong.
  - [ ] Proyek `.ckproj` dibuat di R2 bisa dimuat ulang (roundtrip) + autosave memulihkan proyek setelah aplikasi ditutup paksa; tidak ada data pengguna ditulis ke lokasi lain selain path pilihan pengguna & `%APPDATA%/id.certiforge.app/autosave`.
  - [ ] 3–5 penguji internal menyelesaikan "buat template dari latar PDF + impor CSV 120 baris + perbaiki 1 sel" tanpa intervensi; bug P0/P1 tertutup.

---

### R3 — `v0.3.0-beta.1` "Alur Lengkap" (setelah Task 26)

- **Cakupan:** tambahan Task 25–26: langkah **Pratinjau** (nama terpanjang, baris bermasalah) + **Ekspor** (opsi ZIP/gabung, pola nama, konflik, progres, jeda/batal, layar hasil, coba lagi yang gagal) di UI, 6 preset + `make_presets`, i18n ID/EN lengkap (paritas kunci), audit axe-core WCAG 2.2 AA.
- **Rilis publik pertama.** Pengguna bisa menyelesaikan seluruh alur tanpa CLI.
- **Artefak:** `CertiForge_0.3.0-beta.1_x64-setup.exe` (unsigned), `SHA256SUMS.txt`, SBOM, attestation, `template-data-certiforge.csv` contoh di dalam rilis? **Tidak** — templat sudah dibuat dari UI; cukup dokumen. Pre-release GitHub; **tanpa updater** (pengguna mengunduh manual dari halaman rilis).
- **Gate keluar R3 → R4:**
  - [ ] Semua E2E mock (`editor`, `panels`, `wizard-data`, `export`, `a11y`) hijau + `cargo nextest -p certiforge-cli --test presets` (6 preset render tanpa error) + `i18n.test.ts` paritas ID↔EN.
  - [ ] axe-core: nol pelanggaran `serious`/`critical` di semua layar; uji keyboard-only penuh 4 langkah; `prefers-reduced-motion` dihormati.
  - [ ] Uji manual UI di Windows 11 bersih dengan 120 baris data nyata (dummy/punya sendiri): 117 siap + 3 perbaiki → hasil 3 PDF + ZIP + laporan; jeda/batal teruji.
  - [ ] `v0.1.0-alpha.1` CLI dan `.ckproj` R2 tetap bisa dibuka (kompatibilitas mundur dari titik ini dibekukan).
  - [ ] 5–8 beta tester mencoba dan mengisi formulir umpan balik (skenario: impor CSV dari Excel sendiri, buat template, pratinjau nama terpanjang, ekspor, cetak 1 lembar, scan QR); tidak ada bug P0/P1 terbuka sebelum rilis; setelah rilis dipantau 72 jam pertama.
  - [ ] Semua temuan P1 yang muncul selama beta.1 dijadwalkan ke `v0.4.0-beta.2` atau ditutup dengan alasan tertulis.

---

### R4 — `v0.4.0-beta.2` "Rilis Resmi & Pembaruan" (setelah Task 27)

- **Cakupan:** Task 27: ikon orisinal, NSIS per-user dengan bahasa ID/EN, `release.yml` berpagar environment `release` + reviewer, updater `tauri-plugin-updater` minisign (pemeriksaan manual "Periksa pembaruan…"), manifest `latest-beta.json` di release bergulir bertag `beta`, `SHA256SUMS.txt`, SBOM, attestation, `RELEASE.md`, uji pin SHA Action.
- **Kanal beta aktif:** build beta memakai konfigurasi beta yang meng-override endpoint updater ke `https://github.com/<owner>/certiforge/releases/download/beta/latest-beta.json`; build stable tetap memakai `https://github.com/<owner>/certiforge/releases/latest/download/latest.json` (belum dipakai sampai v1.0.0).
- **Artefak:** installer NSIS, `.sig`, `latest-beta.json` (diunggah ke release pre-release rilis ini **dan** ke release bergulir `beta`), checksum, SBOM, attestation.
- **Gate keluar R4 → R5:**
  - [ ] `release_config.rs` hijau: semua Action di-pin 40-hex SHA, `environment: release`, `draft: true`, `includeUpdaterJson: true`, tidak ada private key di repo.
  - [ ] Alur rilis dari tag sampai publish dijalankan sekali secara nyata oleh reviewer: draft → aset lengkap → verifikasi `latest-beta.json` memuat signature → publish sebagai pre-release.
  - [ ] Uji updater: `v0.3.0-beta.1` (unduhan manual) → `v0.4.0-beta.2` lewat "Periksa pembaruan…" berhasil (signature valid); manifest dengan signature palsu ditolak; downgrade ditolak; tanpa internet → pesan error ramah tanpa mengganggu pekerjaan.
  - [ ] Install/uninstall di Windows 11 dan Windows 10 22H2; DPI 125%/150%; VM tanpa internet (aplikasi tetap berfungsi penuh, hanya cek pembaruan yang gagal).
  - [ ] `gh attestation verify` dan verifikasi `SHA256SUMS.txt` dijalankan oleh orang selain pembuat build.
  - [ ] Pengajuan **SignPath Foundation** dan/atau **Certum Open Source** dimulai (bila belum); status signing ditulis jujur di catatan rilis. **Tidak** memblokir R5 bila belum disetujui.

---

### R5 — `v1.0.0-rc.1` (dan `v1.0.0-rc.2` bila perlu) "Hardening & Feature Freeze" (setelah Task 29)

- **Cakupan:** Task 28–29: fuzz target (template, token, sanitasi nama, sniff CSV, baca `.ckproj`), properti no-panic proptest, path panjang Windows (`fsutil::to_fs_path`), CodeQL, perluasan tes pin Action, `docs/PERF_BUDGET.md`, seluruh dokumen OSS (`README`, lisensi, `THIRD_PARTY_LICENSES`, `ASSET_LICENSES`, `PRIVACY`, `SECURITY`, `security.txt`, `CONTRIBUTING`, `CODE_OF_CONDUCT`, `CHANGELOG`, issue/PR template, ADR 0002–0003, `GO-LIVE-CHECKLIST`), hook dialog `CERTIFORGE_E2E_DIR` (debug-only), smoke `e2e-tauri`.
- **Feature freeze:** setelah `rc.1`, hanya perbaikan bug P0/P1/P2 dan dokumentasi. Tidak ada fitur baru, tidak ada perubahan skema `.ckproj` (selain migrasi yang sudah ada), tidak ada perubahan copy yang memengaruhi alur.
- **Publik:** pengguna umum boleh mengunduh sebagai pre-release; diumumkan sebagai "kandidat stabil — mohon uji".
- **Artefak:** installer NSIS, `.sig`, `latest-beta.json` (tag rilis + release bergulir `beta`), checksum, SBOM, attestation. Bila signing sudah tersedia → installer ditandatangani; bila tidak → catatan rilis jujur + checksum + attestation.
- **Pilot & bug bash (1–2 minggu setelah `rc.1`):**
  - 5–8 pengguna dari 2–3 jenis institusi (sekolah/kampus, lembaga kursus, panitia komunitas) — sesuai checklist go-live.
  - Skenario terpandu 30–45 menit memakai data mereka sendiri (dengan izin) atau data dummy: impor dari Excel, petakan kolom, pratinjau "Nama terpanjang", ekspor 50–300 sertifikat, cetak 3 lembar di printer nyata, scan QR di 2 ponsel.
  - Catat tanpa telemetry: waktu tiap langkah, jumlah intervensi, bug P0–P3, pertanyaan pemahaman ("apakah Anda mengira QR berarti sertifikat terverifikasi?").
  - Triage dua kali seminggu; perbaikan P0/P1 masuk `rc.2` (rilis pre-release di kanal beta), bukan diam-diam digabung ke `v1.0.0`.
- **Gate keluar R5 → R6 (GO/NO-GO 1.0):** semua harus ya.
  - [ ] `docs/GO-LIVE-CHECKLIST.md` 100% tercentang (termasuk clearance nama/merek, domain/TLD pilihan, 5–8 wawancara, logo/tangkapan layar).
  - [ ] Semua gate otomatis hijau di commit yang di-tag: `nextest --workspace`, `fmt`, `clippy -D warnings`, `deny`, `audit`, `pnpm check/test/build`, `pnpm e2e` (semua spec), `docs_links`, `release_config`, `presets`.
  - [ ] Fuzz nightly minimal 7 hari berturut-turut tanpa crash/oom untuk 5 target; `windows_long_path` & `fuzz_invariants` hijau.
  - [ ] Perf: `certiforge bench --rows 1000` dan `cargo bench` memenuhi/tercatat terhadap anggaran `PERF_BUDGET.md` (tidak ada regresi > 25% dari baseline ADR tanpa penjelasan tertulis).
  - [ ] Matriks manual lulus di build yang di-tag: Windows 11 bersih + Windows 10 22H2, DPI 100/125/150%, VM tanpa internet, cetak fisik F4 & A4 (ukur penggaris; skala 100%), scan QR dari cetakan, ekspor 1.000 baris tanpa freeze UI, jeda/batal.
  - [ ] Update `v0.4.0-beta.2` → `v1.0.0-rc.1` (dan `rc.1` → `rc.2`) lewat updater lulus; downgrade ditolak.
  - [ ] Smoke `e2e-tauri` (WebdriverIO + `tauri-driver`) lulus di Windows pengembang; bila driver tidak tersedia, dicatat sebagai item terbuka dengan bukti uji manual pengganti yang setara.
  - [ ] `.ckproj` yang dibuat di `v0.3.0-beta.1`, `v0.4.0-beta.2`, dan `v1.0.0-rc.1` semuanya terbuka di `rc.1`/`rc.2` tanpa kehilangan data.
  - [ ] Nol bug P0/P1 terbuka; setiap P2 yang tersisa punya issue publik dengan workaround atau dijadwalkan ke 1.0.x.
  - [ ] `README`, `PRIVACY`, `SECURITY`, `CHANGELOG` (bagian `1.0.0`) dicek ulang terhadap perilaku nyata aplikasi (bukan aspirasi).
  - [ ] Backup kunci minisign offline terverifikasi (restore test ke mesin terpisah).

---

### R6 — `v1.0.0` "Stabil"

- **Cakupan:** kode yang sama dengan `rc.2` (atau `rc.1` bila nol perubahan) + bump versi + `CHANGELOG.md` final + rilis GitHub **non-prerelease**.
- **Kanal:** build stable dengan endpoint `https://github.com/<owner>/certiforge/releases/latest/download/latest.json`; tag rilis ini menerbitkan `latest.json` (signature updater untuk installer stable).
- **Artefak:** installer NSIS final, `.sig`, `latest.json`, `SHA256SUMS.txt`, SBOM, attestation; source otomatis GitHub; halaman rilis dengan ringkasan fitur, batasan 1.0 (non-goals), status signing apa adanya, tautan `PRIVACY.md`/`SECURITY.md`/`CHANGELOG.md`.
- **Langkah rilis:**
  - [ ] Buat tag `v1.0.0` di commit yang sudah lolos GO/NO-GO; push tag.
  - [ ] Reviewer environment `release` menyetujui workflow; verifikasi `latest.json` & aset sebelum publish.
  - [ ] Publish release (bukan pre-release). Verifikasi halaman `releases/latest` menunjuk `v1.0.0`.
  - [ ] Uji pasca-rilis: unduh installer dari halaman publik, install di Windows bersih, cek "Periksa pembaruan…" dari `v1.0.0-rc.2` → `v1.0.0`.
  - [ ] Umumkan (GitHub Discussion/Release, kanal komunitas yang dipakai saat beta); buka issue "Masukan pengguna v1.0".
  - [ ] Pantau 72 jam pertama: hotfix `v1.0.1` hanya untuk P0/P1.

---

## 3. Gate kualitas otomatis per tahap

| Gate | R1 | R2 | R3 | R4 | R5 | R6 |
|---|---|---|---|---|---|---|
| `cargo nextest run --workspace` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `cargo fmt --check`, `clippy -D warnings` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `cargo deny check`, `cargo audit` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Golden raster + decode QR + preset render | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `pnpm check && pnpm test && pnpm build` | — | ✓ | ✓ | ✓ | ✓ | ✓ |
| Playwright mock E2E | — | subset (editor/panel/data) | semua spec | semua | semua | semua |
| axe-core WCAG 2.2 AA | — | — | ✓ | ✓ | ✓ | ✓ |
| `i18n.test.ts` paritas ID/EN + glosarium | — | sebagian | ✓ | ✓ | ✓ | ✓ |
| `docs_links` + `release_config` + pin SHA Action | — | ✓ (config) | ✓ | ✓ | ✓ | ✓ |
| Fuzz 10.000 run per target + `fuzz_invariants` | — | — | — | — | ✓ | ✓ (7 hari nightly) |
| `windows_long_path` | — | — | — | — | ✓ | ✓ |
| Smoke `e2e-tauri` | — | — | — | — | ✓ | ✓ |
| Update test `vX → vX+1` via updater | — | — | — | ✓ | ✓ | ✓ |
| Instal bersih Win10 22H2 + Win11, DPI 125/150% | Win11 | ✓ | ✓ | ✓ | ✓ | ✓ |
| Cetak fisik F4/A4 + scan QR 2 ponsel | — | — | internal | ✓ | ✓ | ✓ |
| Bench 1.000 baris vs ADR/PERF_BUDGET | ukur | — | — | ukur | ✓ | ✓ |

Catatan: gate otomatis dijalankan di CI pada PR dan pada tag; gate manual dicatat di issue rilis (centang + nama pemeriksa + tanggal).

---

## 4. SemVer, kompatibilitas, dan versi

- **Skema:** SemVer 2.0 (`MAJOR.MINOR.PATCH[-pre.N]`). Selama `0.x` API internal & format proyek boleh berubah antar-minor, **kecuali** sejak `v0.3.0-beta.1`:
  - `.ckproj` `schemaVersion: 1` dibekukan; perubahan apa pun wajib lewat `migrate_project` dan test roundtrip dari file beta.1.
  - Semantik penomoran (`start + export_sequence`), resolusi token (`autoNumber` menang atas kolom data), nama berkas default, dan format `laporan-ekspor.csv` dibekukan.
  - Opsi CLI `validate/generate/preview/bench` dan nama berkas output tetap; penambahan opsi harus kompatibel ke belakang.
- **Setelah 1.0.0:** perubahan besar hanya di `2.0.0`; `1.x` menjamin `.ckproj`, opsi CLI, dan perilaku penamaan.
- **Sumber versi tunggal:** `Cargo.toml` workspace (`[workspace.package] version`), `crates/certiforge-app/tauri.conf.json` (`version`), `package.json` (metadata) — di-bump bersamaan oleh skrip `scripts/bump-version.ps1` (dibuat saat Task 27) atau manual; `CHANGELOG.md` (Keep a Changelog) mencatat tiap rilis di bagian `[Unreleased]` sampai tag dibuat.
- **Pra-rilis yang lebih baru selalu menang:** `0.4.0-beta.2` < `1.0.0-rc.1` < `1.0.0` (aturan SemVer). `v0.1.0-alpha.1` tidak ditawarkan lewat updater (tanpa updater artifacts).

---

## 5. Mekanika rilis (kanal, tag, aset, publikasi)

### 5.1 Kanal

| Kanal | Manifest / endpoint | Build | Awal dipakai |
|---|---|---|---|
| alpha | — (unduh manual dari halaman pre-release) | tanpa updater artifacts | R1, R2 |
| beta | `https://github.com/<owner>/certiforge/releases/download/beta/latest-beta.json` (release bergulir bertag `beta`, aset diperbarui tiap rilis beta/RC) | `pnpm tauri build --config src-tauri/tauri.beta.conf.json` (override endpoint updater) | R3 (tanpa updater) → R4 aktif |
| stable | `https://github.com/<owner>/certiforge/releases/latest/download/latest.json` | konfigurasi default | R6 |

Catatan: GitHub `releases/latest` mengabaikan pre-release, sehingga `latest.json` stable tidak akan pernah menunjuk ke beta/RC — ini yang diinginkan. Release `beta` bergulir bersifat teknis (hanya berisi `latest-beta.json`), selalu diperbarui **setelah** release ber-tag dipublikasikan dan diverifikasi.

### 5.2 Tag & urutan publikasi (setiap rilis R1–R6)

1. Bump versi + `CHANGELOG.md` + catatan rilis (`docs/releases/vX.Y.Z.md` atau draf di PR).
2. CI penuh pada commit yang akan di-tag → hijau.
3. Tag `vX.Y.Z[-pre.N]` dibuat pengguna/pemelihara lalu di-push → `release.yml` berjalan di environment `release` (menunggu reviewer).
4. Workflow membuat **draft** release (pre-release bila ada sufiks `-alpha/-beta/-rc`), mengunggah installer/zip CLI, `.sig`, manifest kanal (`latest-beta.json`/`latest.json`), `SHA256SUMS.txt`, SBOM, dan attestation.
5. Reviewer memverifikasi: ukuran & checksum aset, signature updater ada di manifest, installer diuji asap di VM bersih, catatan rilis jujur.
6. Publish release (immutable: tidak ada aset yang diubah setelah publish; kesalahan → rilis bernomor berikutnya).
7. Untuk beta/RC: perbarui aset `latest-beta.json` di release bergulir `beta`.
8. Umumkan + buka issue umpan balik; pantau 72 jam pertama.

### 5.3 Aset standar per rilis

- `CertiForge_<versi>_x64-setup.exe` (NSIS per-user; R2 ke atas) — R1: `certiforge-cli-0.1.0-alpha.1-x64.zip`.
- `CertiForge_<versi>_x64-setup.exe.sig` (R4 ke atas).
- `latest-beta.json` (R4–R5) / `latest.json` (R6).
- `SHA256SUMS.txt` (semua aset biner).
- `certiforge-sbom.cdx.json`.
- Attestation provenance GitHub untuk installer/zip + manifest (diverifikasi dengan `gh attestation verify <file> --repo <owner>/certiforge`).
- Source code (otomatis dari GitHub tag).

### 5.4 Catatan rilis (wajib memuat)

- Ringkasan perubahan + tangkapan layar (mulai R3).
- **Status signing** apa adanya (unsigned / Certum / SignPath) + cara verifikasi checksum & attestation.
- **Batasan yang diketahui** (mis. R1 "tanpa GUI"; R2 "ekspor lewat CLI"; semua: latar PDF dirasterisasi 300 DPI, non-goals 1.0).
- **Perubahan yang merusak kompatibilitas** (hanya boleh ada sebelum beta.1) dan instruksi migrasi.
- Kanal & cara melaporkan bug (template issue; wajib data palsu, jangan data pribadi nyata).
- Checksum SHA-256 installer.

### 5.5 Menarik / mengganti rilis bermasalah (yank)

- **Pra-rilis cacat:** tandai di judul/catatan rilis "SUPERSEDED oleh vX"; perbarui `latest-beta.json` ke rilis baik terdekat atau rilis perbaikan; **jangan** menghapus tag/aset (immutable) kecuali kebocoran rahasia (ikuti `SECURITY.md`).
- **Stable `v1.0.0` cacat:** jika P0 (data loss, keamanan, updater), segera terbitkan `v1.0.1` dengan `latest.json` baru; bila cacat pada installer yang bisa memblokir instalasi massal, pertimbangkan menandai rilis lama sebagai pre-release agar `releases/latest` mundur ke versi baik terakhir, dan catat di `CHANGELOG`/issue.
- **Kunci minisign bocor:** rotasi kunci (pubkey baru dirilis lewat rilis manual bertanda tangan baru), cabut semua manifest lama, ikuti prosedur `SECURITY.md`.

---

## 6. Klasifikasi bug & aturan blocker

| Tingkat | Definisi | Contoh | Aturan rilis |
|---|---|---|---|
| **P0** | Kehilangan/kerusakan data pengguna, eksekusi kode/escape folder, bypass signature updater, kebocoran data, crash saat start | PDF tertulis ke luar folder tujuan; update menerima signature palsu; autosave menimpa proyek pengguna dengan data kosong; batch menghapus file lama tanpa mode Overwrite | **Blokir semua rilis**; hotfix segera; rilis keamanan mengikuti `SECURITY.md` |
| **P1** | Alur utama gagal pada data wajar tanpa workaround | CSV `;` standar gagal diimpor; nama panjang hilang tanpa peringatan; ekspor 300 baris berhenti di tengah; nomor otomatis tidak berurutan; aplikasi freeze saat ekspor | **Blokir rilis ber-tag** (termasuk alpha/beta publik); boleh ada di build dev internal |
| **P2** | Alur utama berhasil dengan workaround / fitur sekunder bermasalah | Pesan error kurang jelas; tombol pintasan tidak bekerja di satu panel; preset X margin terasa sempit; ETA meleset | Tidak memblokir beta/RC; **harus ditutup atau dijadwalkan ke 1.0.x sebelum `v1.0.0`** (dengan issue publik + workaround) |
| **P3** | Kosmetik, permintaan fitur, peningkatan | Warna kontras kurang nyaman; saran ikon; fitur di luar lingkup 1.0 | Backlog pasca-1.0 |

- Label GitHub: `severity:P0..P3`, `stage:alpha|beta|rc`, `area:core|cli|ui|data|pdf|batch|release`, `good first issue`.
- Triage: minimal 2×/minggu selama beta, 2×/minggu selama pilot RC; SLA perbaikan P0 ≤ 72 jam.

---

## 7. Umpan balik & pilot pengguna (tanpa telemetry)

- **Kelompok penguji:** R1 2–3 penguji teknis (CLI, data dummy); R2 3–5 internal; R3–R4 5–8 beta tester (guru/panitia/staf akademik/trainer); R5 pilot 5–8 pengguna dari 2–3 jenis institusi + 5–8 wawancara (checklist go-live).
- **Cara mengumpulkan umpan balik:** GitHub Issues (template bug/feature dengan versi, OS, langkah reproduksi, lampiran memakai data palsu), GitHub Discussions untuk pertanyaan, formulir umpan balik tertutup (opsional) untuk pilot, sesi terpandu langsung, dan wawancara singkat.
- **Aturan privasi:** alat uji hanya memakai data dummy atau data peserta milik penguji sendiri dengan izin; issue publik wajib memakai nama/instansi palsu; log yang dilampirkan tidak boleh memuat data peserta (pastikan log aplikasi memang tanpa PII).
- **Metrik keberhasilan beta → RC:** ≥ 80% penguji menyelesaikan alur penuh (impor → template → pratinjau → ekspor 50+ PDF → laporan) tanpa bantuan; ≥ 1 institusi mencetak fisik dan scan QR berhasil; tidak ada P0/P1; pemahaman "QR = konten yang saya tentukan, bukan verifikasi otomatis" tercapai (dari pertanyaan pemahaman).
- **Ritual penerimaan:** setiap rilis punya issue "Uji rilis vX" berisi daftar skenario dan kotak centang; rilis berikutnya tidak dimulai sebelum gate sebelumnya tercentang atau dikecualikan dengan alasan tertulis.

---

## 8. Risiko khusus pra-rilis & mitigasi

| Risiko | Tahap | Mitigasi |
|---|---|---|
| Pengguna bingung soal SmartScreen/unsigned dan mengira aplikasi berbahaya | R1–R5 | Catatan rilis jujur + cara verifikasi checksum/attestation; mulai proses SignPath/Certum di R3–R4; jangan menjanjikan SmartScreen langsung hilang |
| Update beta tidak sengaja masuk ke pengguna stable (atau sebaliknya) | R4–R6 | Dua manifest terpisah (release `beta` bergulir vs `releases/latest`); build beta meng-override endpoint lewat `tauri.beta.conf.json`; uji upgrade lintas kanal; `latest.json` baru terbit di v1.0.0 |
| `.ckproj` dari beta.1 rusak di beta.2/RC | R3–R5 | Bekukan skema + semantik sejak beta.1; test roundtrip file beta.1 di CI mulai R4; migrasi wajib lewat `migrate_project` |
| Perubahan Cargo lockfile rusak di rilis | Semua | `--locked` di CI rilis; versi pin; `cargo deny` & `audit` di gate rilis |
| Fuzz menemukan crash saat RC (setelah feature freeze) | R5 | Fuzz dijalankan lebih awal (nightly sejak R3/Task 28 selesai), minimal 7 hari sebelum GO; perbaikan boleh saat freeze karena bukan fitur |
| Signing (Certum/SignPath) lambat/tidak disetujui | R4–R6 | Signing bukan blocker; rilis unsigned + checksum + attestation; signing masuk di rilis patch setelah disetujui |
| Umpan balik minim / hanya teman sendiri | R3–R5 | Rekrut dari komunitas institusi, tidak hanya lingkaran dekat; wawancara langsung; `GO-LIVE-CHECKLIST` mewajibkan 5–8 wawancara |
| Data pribadi bocor ke issue publik | R3–R5 | Template issue mewajibkan data palsu; aturan kontribusi; issue berisi data nyata ditutup & dihapus |
| Release draft/aset tidak final lalu terlanjur publish | Semua | Environment `release` + reviewer; checklist verifikasi aset sebelum publish; release immutable → terbitkan nomor berikutnya |
| Perf batch di mesin pengguna rendah (< 4 core, disk lambat) | R1–R5 | Bench diukuran 4 core & 2 core; preflight ruang disk; worker clamp 2..8; pesan jelas bila disk penuh |
| Rusaknya kunci minisign (hilang/tertimpa) | R4–R6 | Kunci privat hanya di secret environment + backup offline; restore test wajib di GO/NO-GO |
| Waktu/fokus habis sebelum GO | R5 | Pilot dibatasi 1–2 minggu; perbaikan hanya P0–P2; P3 masuk backlog; `rc.2` hanya untuk blocker |

---

## 9. Pasca-1.0 (di luar lingkup pra-rilis, untuk konteks)

- **Patch `1.0.x`:** hanya perbaikan bug P0/P1 (dan keamanan) — tanpa fitur baru; `.ckproj`, CLI, dan perilaku penamaan kompatibel.
- **`1.1.0`:** opsi penggabungan latar PDF vektor (draf parsial) + perbaikan UX hasil pilot; migrasi skema bila perlu.
- **`1.2.0`:** verifikasi QR penerbit (kunci Ed25519 / token acak + server verifikasi — ADR 0003); payload tanpa PII.
- **Kebijakan dukungan:** minor terakhir yang didukung diperbarui di `SECURITY.md`.
- Semua fitur pasca-1.0 harus lewat revisi spec (`docs/superpowers/specs/`) + rencana implementasinya sendiri, bukan diselipkan ke rilis pra-rilis.

---

## 10. Ringkasan keputusan rilis yang dipin

1. Urutan: `v0.1.0-alpha.1` (CLI) → `v0.2.0-alpha.2` (editor+data) → `v0.3.0-beta.1` (alur lengkap) → `v0.4.0-beta.2` (updater+pipeline rilis) → `v1.0.0-rc.1`/`rc.2` (hardening + pilot) → `v1.0.0` (stabil).
2. Pre-release publik pertama = `v0.3.0-beta.1`; updater aktif sejak `v0.4.0-beta.2` di kanal beta; kanal stable (`latest.json`) baru terbit saat `v1.0.0`.
3. `.ckproj` + semantik penomoran/nama berkas dibekukan sejak `v0.3.0-beta.1`.
4. Feature freeze = `v1.0.0-rc.1`; setelahnya hanya perbaikan blocker.
5. Kriteria GO `v1.0.0` = seluruh checklist §2 R5 + `docs/GO-LIVE-CHECKLIST.md` 100%; tanpa P0/P1 terbuka; gate otomatis hijau di commit yang di-tag.
6. Rilis immutable; kesalahan diperbaiki dengan rilis bernomor berikutnya atau yank sesuai §5.5.
7. Tanpa telemetry di semua tahap; umpan balik hanya lewat kanal sukarela.
