# Prior Art & Analisis Gap — Automated Certificate / Document Generator

**Topik:** aplikasi desktop Windows open-source untuk membuat sertifikat/dokumen massal dari template visual (drag-and-drop field), impor CSV/Excel, batch PDF → ZIP. Kandidat nama saat riset: **CertiForge**. Stack yang dituju: **Rust + Tauri 2 + frontend web**.

- **Tanggal riset / akses data:** 30 Desember 2026
- **Status dokumen:** catatan riset prior art, belum merupakan spesifikasi final
- **Cakupan:** OSS (fokus sertifikat, mail merge PDF, template visual), komersial (SaaS, API, desktop, add-on), matriks fitur, gap & diferensiasi, standar interoperabilitas (JSON template, PDF/A, PAdES, Open Badges), kualitas prior art Rust/Tauri/egui, dan pengecekan nama.

> **Cara membaca angka:** bintang (★), fork, tanggal repo, dan harga adalah snapshot pada **30 Des 2026**. Harga SaaS sering dinamis (berubah menurut kuota, siklus tagihan, dan promosi); rentang ditulis apa adanya. Hal yang diambil dari sumber sekunder atau belum terverifikasi langsung ditandai *(perlu verifikasi)*.
>
> **Catatan keputusan pengguna (30 Des 2026):** pengguna memutuskan nama final tetap **CertiForge** meskipun ada konflik nama yang diuraikan di bawah; rekomendasi ganti nama (CertiKarta) tidak diadopsi. Temuan dan rekomendasi riset di dokumen ini dipertahankan apa adanya sebagai catatan; risiko merek ditangani di checklist go-live.

---

## 1. Ringkasan eksekutif

1. **Ruang ini ramai di web, tetapi tipis di desktop native.** Pesaing OSS terdekat adalah **MailMyCertificate** (MIT, ★33, web Next.js/React, impor CSV/Google Sheets, template gambar, drag-drop field, ZIP/combined PDF, Gmail, QR verification; belum desktop, belum `.xlsx`). **PlainMerge** adalah pesaing desktop terdekat, tetapi bukan open source lagi: v1 AGPL (Electron/TypeScript), v2 closed-source berbayar sekali beli.
2. **Belum ditemukan OSS desktop Windows berbasis Rust + Tauri/egui yang matang** untuk certificate batch generator. Yang ada hanya eksperimen kecil: `aether-flux/recred` (CLI Rust, ★3), `oihv/cert-gen-rs` (GUI egui, ★0, output gambar), dan `Not-Buddy/certiforge` (CLI Rust + actix-web, ★0, output PNG). Pencarian GitHub untuk `certificate tauri` (33 hasil) tidak menunjukkan aplikasi pembuat sertifikat dokumen; didominasi tool TLS/VPN/keamanan.
3. **Komersial terbagi tiga kubu:** (a) SaaS credential/verification (Certifier.io, Sertifier, Accredible) dengan harga per penerima/bulan dan Open Badges; (b) alat desain/mail merge (Canva Bulk Create, Autocrat, InDesign Data Merge); (c) API document generation (PDFMonkey, Documint, Plumsail, Formstack). Tidak ada yang menggabungkan desktop offline + presisi cetak lokal + arsip PDF/A + tanda tangan PAdES + harga permanen/open source.
4. **Nama "CertiForge" tidak aman dipakai.** Pencarian GitHub `certiforge` mengembalikan **20 repo** (termasuk tool Rust batch certificate `Not-Buddy/certiforge`, PWA `abusuraihsakhri/CertiForge`, dan repo installer tanpa sumber `MBabar90/CERTIFORGE-releases`), username GitHub `certiforge` sudah ada, domain `.com` (sejak 2017, diparkir di Afternic), `.app`, `.dev`, `.nl` terdaftar, dan ada produk Windows bernama **CERTIFORGE dari ApexPaths** (`apexpaths.co/certiforge`) dengan positioning hampir identik: template Word/PowerPoint + daftar Excel → PDF/PNG 600 DPI + email + QR verifikasi. Rekomendasi: **ganti nama** (kandidat awal: CertiKarta, Sertiforge, CertiLokal, KarsaCert).
5. **Standar yang layak dijadikan pembeda:** PDF/A (ISO 19005; di Rust realistis lewat `typst-pdf`/`krilla`, Typst 0.14 mendukung PDF/A-1b s.d. 4e), PAdES (ETSI EN 319 142-1, level B-B s.d. B-LTA; crate Rust sudah ada tetapi masih muda), Open Badges 3.0 (1EdTech, selaras W3C Verifiable Credentials Data Model 2.0), serta skema template JSON berversi + JSON Schema (belum ada standar lintas alat; pdfme dan CertArt punya format JSON masing-masing yang de facto).
6. **Peluang diferensiasi paling kuat:** aplikasi desktop Windows offline-first dan ringan (Rust + Tauri 2), presisi mm dengan preset A4 & F4 Indonesia (215×330 mm), impor Excel/CSV yang rapi, antrean batch PDF → ZIP + master PDF, QR + verifikasi offline/kriptografis, ekspor PDF/A dan tanda tangan PAdES, template JSON portabel, serta lisensi open source dengan opsi Pro sekali bayar.

---

## 2. Metode dan batasan

- **Sumber:** GitHub API dan halaman repo/README, situs resmi vendor, halaman harga, registry npm/crates.io/PyPI, RDAP domain (Verisign untuk `.com`, rdap.org untuk TLD lain), serta hasil mesin pencari untuk halaman yang memblokir fetch otomatis.
- **Batasan yang ditemui:**
  - GitHub API search dibatasi laju (beberapa panggilan terkena 403/rate limit); angka repo diambil dari panggilan yang berhasil.
  - Halaman Canva, Adobe, pdfa.org, dan beberapa halaman harga mengembalikan 403 ke fetcher; datanya diambil dari cuplikan resmi di indeks pencarian atau sumber sekunder dan ditandai.
  - Pengecekan nama hanya berupa pencarian publik (GitHub, npm, crates.io, PyPI, DNS/RDAP). **Tidak ada pendaftaran merek, trademark search (DJKI/USPTO), atau pendaftaran domain yang dilakukan.**

---

## 3. Prior art open source (OSS)

### 3.1 Pembanding inti

| # | Proyek (repo) | Stack | Lisensi | ★ / fork | Dibuat / push terakhir | Fitur kunci | Batasan / catatan |
|---|---------------|-------|---------|----------|-----------------------|-------------|-------------------|
| 1 | `abusuraihsakhri/CertiForge` | JavaScript, PWA (browser) | MIT | ★0 / — | 2026-09-18 / 2026-10-23 | 13 template, XLSX/XLS/CSV/TSV, drag field, event-wide fields, QR + registry verification, ZIP PDF, print-shop master PDF, project file + IndexedDB, service worker offline; demo: `abusuraihsakhri.github.io/CertiForge/` | **Nama sudah dipakai.** Web/PWA, bukan desktop; verifikasi butuh registry; ekosistem kecil (★0). |
| 2 | `Akshatthakur22/MailMyCertificate` | TypeScript; Next.js 16, React 19, pdf-lib, JSZip, PapaParse, Flask | MIT | ★33 / 4 | 2026-02-14 / 2026-12-28 | Template JPG/PNG, CSV/Google Sheets, drag-drop field, font kustom, ZIP atau combined PDF, kirim via Gmail, QR verification page, IndexedDB; situs `mailmycertificate.tech` | **OSS terdekat saat ini.** Belum desktop, belum `.xlsx` (ada di roadmap), verifikasi QR butuh halaman publik, Docker belum ada (roadmap). |
| 3 | `plainlab/plainmerge` | v1: TypeScript + Electron (`electron-builder`); v2 closed-source | v1 AGPL-3.0; v2 proprietary | ★25 / — | v1 dipublikasikan; v2 installer di Releases | PDF multi-halaman/PNG/JPG, native PDF form fields, QR + barcode, gambar dari folder, conditional show/hide, Excel/XLS/ODS/CSV + sheet picker, PDF per baris atau combined, password per PDF, SMTP; Windows/macOS/Linux; offline | **Studi kasus utama** (lihat §4). Trial hanya 5 baris; lisensi US$59 sekali bayar *(sumber sekunder)*; bukan OSS untuk v2; stack Electron berat. |
| 4 | `pdfme/pdfme` | TypeScript (Node/browser) | MIT | ★5.219 / 589 | 2021-08-22 / 2026-12-16 | Library generator PDF + WYSIWYG React template designer, JSON template, plugin, font kustom, barcode/QR | **Library**, bukan aplikasi batch siap pakai; data via JSON/API, tidak ada impor CSV, verifikasi, atau email. Kandidat komponen, bukan pesaing langsung. |
| 5 | `12fahed/CertiNova` | TypeScript (Next.js/full-stack web) | MIT | ★11 / 35 | 2025-08-11 / 2026-12-28 | Drag-drop editor, upload template gambar, QR + URL verification, CSV/Excel; demo `certinova.vercel.app` | README menyatakan sedang migrasi ke Flask/Vue 3/Frappe UI/Supabase/Hasura dan aplikasi sekarang hanya bug-fix; web, butuh backend. |
| 6 | `omn7/Vura` | TypeScript (Next.js 16, pdf-lib, XLSX) | MIT | ★21 / 40 | 2026-02-21 / 2026-09-24 | Template PDF + XLSX, QR + public verification, AWS S3 + Neon PostgreSQL + Prisma, NextAuth, email Resend; `vurakit.in` | Arsitekturnya SaaS (butuh cloud S3/DB); bukan offline/desktop. |
| 7 | `sagarithm/certart` | TypeScript (Canvas 2D, browser) | MIT | ★2 / — | pushed 2026-12-11 | 12 template, upload PNG/JPG/WebP/SVG, drag layer, font kustom, QR, batch PDF/ZIP, kanvas 1400×988, ekspor PDF 1.4 (`/DCTDecode`), **Save/Load JSON portable**; `certart.sagarithm.me` | Web only, grid tetap (bukan mm), verifikasi publik tidak ada; kecil (★2). |
| 8 | `RishiBuilds/certcascade` | TypeScript (Next.js, Canvas, JSZip) | MIT | ★1 / — | pushed 2026-11-29 | Template PNG/JPG + CSV hingga 5 MB, drag field, tanpa backend; mengklaim juga report card & ID card | Sangat baru dan kecil; fitur verifikasi/PDF/A tidak terlihat. |
| 9 | `aether-flux/recred` | Rust (CLI) | MIT | ★3 / — | 2025-10-10 / 2026-05-27 | `cargo install recred`; template PDF + CSV + `config.json` posisi field (x/y), warna/ukuran font, pola nama file; remake AutoCred | Tanpa GUI, tanpa QR/verifikasi, tanpa ZIP/email; kecil. |
| 10 | `Not-Buddy/certiforge` | Rust (CLI menu + actix-web) | MIT | ★0 / — | 2025-06-04 / 2026-04-16 | Overlay teks ke template PNG/JPG, CSV + XLSX (`calamine`), batch paralel (`rayon`), font TTF/OTF/WOFF/WOFF2, output PNG (`imageproc`), analisis metadata PNG | **Nama bentrok.** Bukan GUI desktop; output gambar, belum ada PDF/QR/ZIP. |
| 11 | `oihv/cert-gen-rs` | Rust + egui 0.34 (`eframe`) | — (tidak ada lisensi terdeteksi) | ★0 / — | pushed 2026-05-13 | GUI native: pilih gambar template, placeholder `{variabel}`, sumber data txt/csv, font lokal, posisi teks, pola nama file, folder output; workspace TOML & CLI masih WIP | Satu-satunya GUI egui certificate generator yang ditemukan; output gambar, belum PDF/QR/ZIP/verifikasi. |
| 12 | `vigneshshettyin/Flask-Generate-Certificate` (Certify) | Python/Flask, CSS/HTML | MPL-2.0 | ★60 / 68 | 2021-01-20 / 2024-10-15 | Generator sertifikat massal + verifier + mailing + public/private API | Web app lama, aktivitas berhenti 2024; bukan desktop; tidak ada template drag-drop modern. |
| 13 | `berteh/ScribusGenerator` | Python (Scribus) | MIT | ★296 / — | pushed 2026-01-09 | Mail merge PDF via Scribus: spreadsheet + template `.sla` → PDF | Butuh Scribus terpasang; kurva belajar tinggi; bukan GUI mandiri. |
| 14 | `awdeorio/mailmerge` | Python (CLI) | MIT | ★176 / — | pushed 2026-06-09 | Mail merge dari spreadsheet (email/lampiran) | CLI, bukan pembuat sertifikat visual. |
| 15 | `google/certificate-maker` | JavaScript | Apache-2.0 | ★128 / — | 2020-03-03 / **archived** | Template HTML → PDF eksperimental | Diarsipkan; tidak relevan sebagai pesaing aktif. |

**Proyek lain yang terlihat saat pencarian (belum diuji dalam):** `ytmknd/AwardPrint` (★0, TypeScript, MIT, browser certificate mail merge, push 2026-12-24); `starrism39-art/printforge-studio-demo` (★0, HTML, demo offline 300 DPI badge/certificate/CR80/ticket + Excel/CSV + A4 imposition, push 2026-12-30); `bearlike/REMS-For-Organisations` (★164, MIT, all-in-one manajemen klub, bukan fokus sertifikat); `penndivinefavour-lab/certiforge` (muncul di indeks pencarian dengan deskripsi template Fabric.js + QR verify/revocation, tetapi halaman repo mengembalikan **404** saat diakses 30 Des 2026 → dihapus/diprivatkan).

### 3.2 Kualitas prior art Rust / Tauri / egui

Hasil pencarian GitHub (30 Des 2026):

- `certificate generator language:Rust` → 18 repo; mayoritas generator sertifikat TLS/X.509. Yang relevan hanya `Not-Buddy/certiforge` (★0, CLI + actix-web), `oihv/cert-gen-rs` (★0, egui GUI), dan `aether-flux/recred` (★3, CLI PDF).
- `certificate tauri` → 33 repo; tidak ada aplikasi pembuat sertifikat dokumen (didominasi TLS, VPN, keamanan).
- `certificate egui` → 7 repo; tidak ada certificate batch generator (yang muncul adalah manajer kunci, sertifikat IIS, doc signer, dll.).

**Kesimpulan kualitas:** belum ada pemain Rust/Tauri/egui yang matang di ruang ini. Semua kandidat ★0–3, tanpa komunitas/rilis besar, dan fiturnya terbatas (gambar atau PDF sederhana, tanpa verifikasi). Untuk Tauri, belum ditemukan prior art langsung; pembanding desktop satu-satunya (PlainMerge) justru memakai Electron, yang memberi celah "Rust-native, ringan, offline".

**Prior art Rust/egui yang beririsan secara teknis (penandatanganan PDF):**

- `Chetan-boi/pdf-signer` (Rust, MIT, ★0, push 2026-12-04): GUI egui + PDFium, tanda tangan PAdES dengan `.p12/.pfx`, verifikasi; README menyatakan dibuat sebagian besar dengan AI dan belum direview independen, tanpa trusted timestamp/revocation.
- `dimchev/doc-signer` (Rust, MIT/Apache-2.0, ★0, push 2026-12-07): aplikasi desktop Windows/Linux, PAdES B-T/B-LT/B-LTA dengan RFC 3161 dan OCSP/CRL, juga CAdES/XAdES.
- Crate crates.io yang relevan: `pades` 0.1.10 (unduhan 112), `structured-pades` 0.35.6 (690), `pressjet-pades` 0.2.4 (145), `underskrift` 0.1.4 (6.213), `pdf_signer` 0.3.3 (12.608). Ekosistemnya ada, tetapi masih muda; PAdES LTV perlu diuji serius sebelum diklaim.

---

## 4. Studi kasus: PlainMerge (AGPL v1 → closed-source v2)

**Fakta terverifikasi (30 Des 2026):**

- Repo `plainlab/plainmerge` (★25) berisi **source code versi 1 dengan lisensi AGPL-3.0**. README menyatakan eksplisit: *"The source code in this repo is version 1, under the AGPL. Version 2 is closed source; its installers are published in this repo's releases."*
- Bahasa repo v1: TypeScript (84.151 byte), JavaScript (23.918), HTML, CSS; `package.json` memakai `electron-builder`, `electron-rebuild`, dan konfigurasi Electron React Boilerplate → **v1 adalah aplikasi Electron**, bukan Tauri.
- **Fitur v2 (dari README):** PDF multi-halaman atau PNG/JPG sebagai template; drag kolom ke PDF dengan snapping/alignment/zoom; pencocokan otomatis native PDF form fields; font kustom, bold/italic, warna, alignment; QR + barcode (Code 128, EAN, UPC, Code 39, ITF, MSI, dll.); gambar dari folder berdasarkan kolom; conditional show/hide; preview per baris; satu PDF per baris atau combined; nama file dari kolom; password per PDF dari kolom; kirim email via SMTP sendiri; impor `.xlsx`, `.xls`, `.ods`, `.csv` dengan pemilih sheet; template tersimpan, rename, duplikat; offline; Windows/macOS/Linux.
- **Lisensi & harga:** tanpa lisensi hanya 5 baris pertama yang di-merge (semua fitur tersedia); lisensi **one-time purchase, tanpa langganan dan tanpa akun**; kunci Gumroad v1 berfungsi di v2. Harga yang beredar di sumber sekunder (Okt 2026): **US$59 sekali bayar** *(perlu verifikasi langsung di Gumroad)*. Untuk kebutuhan browser/Google Sheets/team workspace/API ada produk terpisah **Mergram** (`mergram.com`).
- Catatan rilis: build Windows belum ditandatangani (SmartScreen warning); upgrade otomatis v1→v2 di Windows tidak bekerja.

**Pelajaran untuk CertiForge (atau nama pengganti):**

1. **Kebutuhan nyata:** orang mau membayar sekali untuk mail merge PDF yang offline, mendukung Excel/ODS, QR/barcode, conditional, dan SMTP. Ini memvalidasi pasar desktop offline.
2. **Model lisensi:** open-source (AGPL) untuk v1 lalu closed-source one-time untuk v2 adalah strategi komersialisasi yang terbukti bisa dijalankan, tetapi berisiko kehilangan komunitas. Alternatif yang lebih ramah adopsi: inti open source (MIT/Apache-2.0) + fitur Pro berbayar (verifikasi terkelola, cloud sync, template pack, dukungan).
3. **Celah PlainMerge:** Electron (ukuran/beban lebih besar), tidak ada verifikasi publik/QR kriptografis, tidak ada PDF/A atau PAdES, tidak ada ZIP, template bukan JSON terbuka, dan output QR hanya gambar statis tanpa registry. Di sinilah aplikasi Rust/Tauri bisa unggul.

---

## 5. Produk komersial

| Produk | Model | Harga (snapshot 30 Des 2026) | Fitur relevan | Implikasi bagi kita |
|--------|-------|------------------------------|---------------|---------------------|
| **ApexPaths CERTIFORGE** (`apexpaths.co/certiforge`) | Desktop Windows freemium | **Gratis:** 30 sertifikat + 30 email/bulan, 10 sertifikat pertama tanpa watermark (sekali per akun), hingga 2 PC; kredit berbayar "coming soon" | Template PowerPoint/Word tanpa perlu Office, daftar Excel, export PDF vektor atau PNG/JPG hingga 600 DPI, nama file dari kolom, flag baris kosong/terlalu panjang (nama panjang menyusut), email via Outlook/Microsoft 365/Gmail, QR/link ke halaman publik "This certificate is genuine" (catatan 10 tahun, bisa ditarik) | **Pesaing paling dekat secara nama + positioning** (desktop Windows, offline, QR verify, email). Belum code-signed; verifikasi bergantung pada server ApexPaths; bukan open source. |
| **Certifier.io** | SaaS credential | Free 250 sertifikat/badge per tahun; Starter US$49–58/bln; Professional ±US$76–89/bln; Advanced ±US$254–299/bln (kartu harga dinamis menurut kuota/tagihan) | CSV/Excel, bulk ZIP PDF/PNG, QR verification, Open Badges 3.0, API, multi-page, LinkedIn | Pemimpin fitur verifikasi; mahal untuk sekolah/kursus kecil; berbasis cloud. |
| **Sertifier** | SaaS credential | Free hingga 25 penerima; berbayar mulai ±US$750/tahun untuk 500 penerima *(perlu verifikasi; halaman menampilkan harga dinamis)*; tahunan hemat 2 bulan; diskon edukasi 20% | ISO 27001, SOC 2, GDPR; add-on branding/analytics/seats; badge & sertifikat digital | Kekuatan di kepatuhan enterprise; bukan tool desain/batch lokal. |
| **Accredible** | SaaS credential | Launch mulai US$45/bln (kontrak 12 bulan, 50 penerima unik); harga per penerima unik per tahun, credential tak terbatas per penerima; Connect/Growth custom | Blockchain credential, pathway, wallet, verifikasi publik | Fokus institusi pendidikan/profesional; harga naik mengikuti penerima. |
| **Canva Bulk Create** | SaaS desain | Hanya untuk Pro/Teams/Business/Enterprise/Education/Nonprofit; Canva Pro US$18/bln untuk 1 orang (`canva.com/pricing`); desktop web + aplikasi desktop Canva | CSV/XLSX/Canva Sheets; hingga 300 baris per batch dan file 20 MB *(sumber pihak ketiga, perlu verifikasi)* | Desain terbaik di kelasnya, tetapi bukan alur sertifikat (tanpa verifikasi/QR resmi, tanpa batch ZIP khusus, cloud). |
| **Autocrat** (New Visions Cloudlab) | Add-on Google Workspace | **Gratis**; 82 juta+ install; listing diperbarui 18 Nov 2026 | Spreadsheet → Google Docs/Slides dengan `<<merge tags>>` → PDF/Dokumen; kirim email; trigger waktu/form; folder Drive | Gratis dan populer, tetapi terkunci di ekosistem Google; tanpa QR verifikasi, tanpa template visual drag-drop. |
| **Adobe InDesign Data Merge** | Desktop (bagian dari InDesign) | InDesign single app **US$22.99/bln** (annual plan, ditagih bulanan) *(sumber sekunder; halaman Adobe 403)* | Data merge dari CSV/TSV; satu atau banyak record per halaman; output PDF; kontrol tipografi & cetak kelas profesional | Presisi cetak terbaik, tetapi mahal, berat, dan tidak punya antrean batch/ZIP/QR/verifikasi. |
| **PDFMonkey** | API document generation | Free 20 dok/bln; Starter €5/bln (300); Pro €15/bln (3.000); Pro+ €60/bln (5.000); Premium €300/bln (60.000); diskon tahunan ±10%; harga excl. VAT | Template HTML/CSS/JS dirender via Chrome, REST API, retensi 1 hari–unlimited | Untuk developer; bukan aplikasi desktop. |
| **Documint** | SaaS/API | Lite US$19/bln (50 dok); Pro US$49/bln (300 dok); Business US$149/bln (1.500 dok); ada e-sign envelope | Custom branding, template tak terbatas, integrasi, API | Harga bulanan jelas; tidak ada desktop/offline. |
| **Plumsail Documents** | SaaS/API | Personal gratis; Folder US$25/bln (200 dok); Drawer US$84/bln (1.000 dok); Cabinet US$249/bln (3.500 dok) — kuota dari situs resmi, harga dari G2/Capterra/SoftwareAdvice | Generate dokumen dari template, workflow, e-sign, cloud | Enterprise workflow; bukan sertifikat batch lokal. |
| **Formstack Documents** | SaaS/API | Micro US$31.99/bln (US$26.66/bln tahunan; 30 merge, 3 template); Starter US$110/bln (US$91.66/bln tahunan); Pro US$220/bln; Business US$440/bln; Enterprise hubungi | Merge dokumen, routing, integrasi | Harga resmi dari cuplikan indeks pencarian (fetch langsung 404); perlu verifikasi ulang. |
| **ID card tools** | Desktop + hardware | AlphaCard ID Suite: Light US$175, Standard US$600, Professional US$900, Elite US$1.350 (PDF resmi; retail Light US$174,99, Standard US$899,99); CardExchange Business local US$775,99, Premium US$231,99, Enterprise US$1.383,99 (retail AlphaCard); ID Flow dilaporkan US$400/user/bulan *(Slashdot, perlu verifikasi)* | Desain kartu ID, database, encoding kartu (MIFARE, HID), foto, barcode | Niche terpisah, tetapi beririsan untuk kebutuhan ID card/badge batch; harga tinggi dan terkait hardware. |

---

## 6. Matriks fitur

Legenda: **✓** ya · **◐** sebagian/terbatas · **✗** tidak ada · **?** tidak jelas/belum terverifikasi dari sumber publik.

| Fitur | Target CertiForge | MailMyCertificate | PlainMerge | ApexPaths CERTIFORGE | pdfme | CertArt | Certifier.io | Canva Bulk Create | Autocrat | InDesign Data Merge |
|---|---|---|---|---|---|---|---|---|---|---|
| Desktop native, offline | ✓ | ✗ | ✓ (Electron) | ✓ (Windows) | ✗ (library) | ✗ | ✗ | ◐ (app desktop, butuh akun/cloud) | ✗ | ✓ |
| Editor visual drag-drop tanpa coding | ✓ | ✓ | ✓ (kolom ke PDF) | ◐ (link field di desain PPT/Word) | ✓ (React designer) | ✓ | ✓ | ✓ | ◐ (tag di Docs/Slides) | ◐ (field di template InDesign) |
| Impor CSV / Excel | ✓ | ◐ (CSV/Sheets; `.xlsx` roadmap) | ✓ (XLSX/XLS/ODS/CSV) | ✓ (Excel) | ✗ | ✓ (CSV) | ✓ (CSV/Excel) | ✓ (CSV/XLSX/Sheets) | ✓ (Sheets) | ✓ (CSV/TSV) |
| Template gambar/PDF/Office | ✓ | ✓ (JPG/PNG) | ✓ (PDF/PNG/JPG) | ✓ (PPT/Word) | ✓ (PDF/gambar) | ✓ (PNG/JPG/WebP/SVG) | ✓ | ✓ | ✓ (Docs/Slides) | ✓ (InDesign) |
| Batch PDF individual | ✓ | ✓ | ✓ | ✓ | ✓ (via API) | ✓ | ✓ | ✓ | ✓ | ✓ |
| ZIP / arsip hasil | ✓ | ✓ | ✗ (folder output) | ? | ✗ | ✓ | ✓ | ? | ✗ (Drive) | ✗ |
| Presisi mm + preset A4/F4 | ✓ | ? | ✓ (koordinat PDF) | ? (contoh A4 landscape) | ✓ | ✗ (grid 1400×988) | ? | ◐ | ✗ | ✓ |
| QR + halaman verifikasi | ✓ | ✓ (butuh halaman publik) | ◐ (QR/barcode statis) | ✓ (server ApexPaths) | ◐ (render QR) | ◐ (QR) | ✓ | ✗ | ✗ | ◐ |
| Verifikasi kriptografis / PAdES / Open Badges | ✓ (target) | ✗ | ✗ | ✗ | ✗ | ✗ | ◐ (Open Badges 3.0, tanpa PAdES) | ✗ | ✗ | ✗ |
| PDF/A untuk arsip | ✓ (target) | ✗ | ✗ | ✗ | ✗ | ✗ | ? | ✗ | ✗ | ◐ (tergantung ekspor) |
| Kirim email | ✓ (SMTP/opsional) | ✓ (Gmail) | ✓ (SMTP) | ✓ (Outlook/M365/Gmail) | ✗ | ✗ | ✓ | ✗ | ✓ (Gmail) | ✗ |
| Conditional & pola nama file | ✓ | ? | ✓ | ◐ (flag & nama dari kolom) | ✗ | ? | ◐ | ✗ | ◐ | ◐ |
| Template JSON portabel | ✓ | ? | ◐ (format internal) | ✗ (PPT/Word) | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ |
| Harga | OSS / Pro opsional | Gratis (MIT) | US$59 sekali bayar | Gratis 30/bln | Gratis (MIT) | Gratis (MIT) | Free 250/thn; US$49+/bln | Pro US$18/bln | Gratis | US$22,99/bln |

---

## 7. Analisis gap dan peluang diferensiasi

### 7.1 Gap yang belum terisi

1. **Desktop Windows native yang ringan dan benar-benar offline.** MailMyCertificate, CertiForge (repo), CertArt, CertCascade, CertiNova, Vura semuanya web. PlainMerge desktop tetapi Electron. Belum ada yang Rust/Tauri. Untuk sekolah, panitia pelatihan, dan instansi di Indonesia, mengunggah nama serta data peserta ke cloud sering bermasalah secara kebijakan privasi (UU PDP) dan koneksi internet.
2. **Presisi cetak lokal.** Kebanyakan tool web memakai kanvas piksel tetap (mis. CertArt 1400×988). Kebutuhan nyata: satuan mm, preset A4/F4 Indonesia (215×330 mm; sebagian sumber menulis F4 210×330 mm), bleed, batas aman cetak, 300–600 DPI, jumlah halaman, dan PDF siap cetak/arsip. Hanya InDesign dan PlainMerge yang mendekati.
3. **Verifikasi & arsip kriptografis yang praktis.** QR di sebagian besar OSS hanya gambar statis tanpa verifikasi; MailMyCertificate/ApexPaths butuh halaman publik milik vendor. Peluang: QR berisi URL + payload bertanda tangan (mis. JSON/VC atau JWS) yang bisa diverifikasi offline oleh aplikasi desktop, opsional PDF/A dan tanda tangan PAdES pada PDF. Certifier.io menawarkan Open Badges 3.0, tetapi sebagai SaaS.
4. **Impor data yang lengkap dan tahan salah.** Dukungan `.xlsx/.xls/.ods/.csv` dengan pemilih sheet, pemetaan kolom, validasi baris kosong/terlalu panjang, conditional field, dan pola nama file. MailMyCertificate belum `.xlsx`; Canva/kompetitor web terbatas jumlah baris.
5. **Format template terbuka.** pdfme dan CertArt sudah punya JSON, tetapi tidak ada standar lintas alat. Peluang: skema JSON berversi + JSON Schema + migrasi + checksum aset, sehingga template bisa dibagikan, di-diff, di-audit, dan dipakai ulang.
6. **Model harga.** SaaS credential US$45–299/bulan; API document generation €5–300/bulan; PlainMerge US$59 sekali bayar. Untuk pasar lokal, "gratis/open source + Pro sekali bayar" atau harga sekali bayar yang jauh di bawah SaaS adalah posisi yang kuat.
7. **Ekosistem Rust/Tauri masih kosong.** Tidak ada pemain matang; menjadi yang pertama dengan arsitektur Rust-native (ukuran installer kecil, konsumsi memori rendah, aman) adalah pembeda teknis sekaligus cerita pemasaran.

### 7.2 Kelemahan dan risiko

- **ApexPaths CERTIFORGE sudah menempati posisi "desktop Windows offline + QR verify + email"** dan memakai nama yang sama. Ini bukan hanya masalah nama, tetapi juga validasi bahwa celah desktop memang ada; kita harus lebih unggul di presisi cetak, format terbuka, arsip PDF/A-PAdES, open source, dan harga.
- **pdfme (★5.219, MIT)** adalah library kuat dengan editor WYSIWYG React dan generator berperforma tinggi. Bersaing di lapisan library tidak realistis; lebih baik mengintegrasikan/mengadopsi ide atau berkolaborasi (mis. impor template pdfme) dan menang di alur desktop/batch.
- **Canva dan Autocrat gratis/murah** untuk kebutuhan sekadar desain dan mail merge sederhana. Target pengguna harus yang butuh batch besar, offline, verifikasi, atau arsip.
- **PAdES/PDF/A menambah kompleksitas** (sertifikat, timestamp, OCSP/CRL, kepatuhan font/warna). Jangan mengklaim "eIDAS compliant" atau sertifikasi sebelum diuji dan diaudit.

### 7.3 Rekomendasi posisi produk

> **"Studio sertifikat batch lokal untuk Windows: desain visual, impor Excel/CSV, hasil PDF siap cetak (A4/F4) dan PDF/A, verifikasi QR yang bisa dicek offline, tanda tangan digital, tanpa unggah data ke cloud."**

Diferensiasi utama yang disarankan (urut prioritas):

1. Offline-first, data peserta tetap di komputer; Rust + Tauri 2 (installer kecil, tanpa Electron).
2. Presisi mm + preset kertas Indonesia (A4, F4 215×330, F4 210×330, Letter/Legal), preview batas cetak, 300/600 DPI.
3. Alur lengkap: impor Excel/CSV → petakan kolom → validasi baris → batch PDF per peserta → ZIP + master PDF → laporan hasil.
4. Verifikasi: QR + payload bertanda tangan untuk verifikasi offline; opsional registry lokal/self-hosted.
5. Ekspor PDF/A-2b/4 untuk arsip dan PAdES B-B/B-T untuk integritas & keaslian (bertahap).
6. Template JSON berversi + JSON Schema, dapat dibagikan dan diimpor (kompatibel dengan ide pdfme/CertArt bila memungkinkan).
7. Lisensi inti MIT/Apache-2.0 + fitur Pro sekali bayar (template pack, mode tim, verifikasi terkelola, dukungan).

---

## 8. Standar interoperabilitas yang perlu dicek

| Standar / topik | Status | Sumber & tanggal | Implikasi teknis |
|-----------------|--------|------------------|------------------|
| **Template JSON** | Tidak ada standar formal lintas alat. | pdfme: template JSON dengan `basePdf` + `schemas` dalam ekosistemnya (`pdfme.com/docs/getting-started`, diakses 30 Des 2026). CertArt: `.json` layout snapshot "Save JSON / Load JSON" (README, diakses 30 Des 2026). | Tetapkan skema sendiri yang berversi (`schema_version`, unit mm, id field, constraints, hash aset), publikasikan JSON Schema + skrip migrasi. Pertimbangkan ekspor/impor kompatibel pdfme. |
| **PDF/A (arsip)** | ISO 19005 adalah keluarga standar; **PDF/A-4 = ISO 19005-4:2020**, berbasis PDF 2.0 (ISO 32000-2). | `iso.org/standard/71832.html`; `pdfa.org/resource/iso-19005-4-pdf-a-4/`; catatan Library of Congress (diakses 30 Des 2026). | Target praktis: PDF/A-2b atau PDF/A-3b/4. Butuh font ter-embed (subset), metadata XMP, output intent warna, tanpa enkripsi/aksi terlarang. Di Rust, **Typst 0.14** (crate `typst-pdf`/`krilla`) dilaporkan mendukung PDF/A-1b s.d. 4e (changelog Typst 0.14); validasi dengan veraPDF. |
| **PAdES** | **ETSI EN 319 142-1 V1.3.1** (terbaru terlihat); level baseline: B-B, B-T, B-LT, B-LTA. | Dokumen ETSI EN 319 142-1 V1.3.1 (`etsi.org/deliver/etsi_en/319100_319199/31914201/01.03.01_60/en_31914201v010301p.pdf`, diakses via indeks 30 Des 2026). | PAdES = tanda tangan digital tertanam di PDF. Crate Rust: `pades`, `structured-pades`, `pressjet-pades`, `underskrift`, `pdf_signer` (crates.io, 30 Des 2026; unduhan masih kecil). Untuk MVP: B-B/B-T dengan PKCS#12/Windows cert store; B-LT/B-LTA butuh RFC 3161 + OCSP/CRL. Jangan mengklaim kepatuhan hukum tanpa audit. |
| **Open Badges 3.0 / VC** | 1EdTech: `OpenBadgeCredential` JSON/JSON-LD, ditandatangani sebagai Verifiable Credentials yang kompatibel dengan **W3C Verifiable Credentials Data Model 2.0**; CLR Standard 2.0 terkait. | `1edtech.org/standards/open-badges` (diakses 30 Des 2026). | Fitur fase lanjut: ekspor badge/sertifikat sebagai Open Badge 3.0 agar bisa diimpor wallet/verifier pihak ketiga. Butuh JSON-LD, proof/signature, dan hosting issuer. |
| **Ukuran kertas Indonesia** | A4 210×297 mm. F4/Folio umumnya **215×330 mm**; sebagian sumber menulis F4 210×330 mm; InDesign/Word di Indonesia sering menyebut folio 215×330 mm. | Tabel ukuran kertas Indonesia (toolspraktis.id, jagocetak.id, advernesia.com, diakses 30 Des 2026). | Sediakan preset A4, F4 215×330, F4 210×330, Letter, Legal, termasuk orientasi dan margin aman; template harus tersimpan dalam mm, bukan piksel. |
| **QR + verifikasi offline** | Tidak ada standar tunggal; praktik umum: QR berisi URL verifikasi atau payload JSON. | MailMyCertificate (QR verification page), ApexPaths CERTIFORGE (halaman publik "genuine"), Certifier.io (QR verification). | Desain: QR berisi URL pendek + signed token (JWS/VC) yang dapat diverifikasi aplikasi desktop tanpa internet; opsional hash SHA-256 isi PDF. Hindari ketergantungan wajib pada server pihak ketiga. |

**Catatan arsitektur Rust untuk PDF:** dua jalur yang mungkin: (a) render template ke PDF vektor lewat `typst-pdf`/`krilla` (mendukung PDF/A) lalu tempel QR/tanda tangan dengan crate pades; (b) library PDF murni Rust (`lopdf`, `pdf-writer`) untuk kontrol penuh tetapi harus menangani font, metadata, dan PDF/A sendiri. Jalur (a) lebih realistis untuk target PDF/A.

---

## 9. Pengecekan nama "CertiForge"

### 9.1 Hasil

| Kanal | Hasil (30 Des 2026) | Detail |
|-------|---------------------|--------|
| GitHub repo search `certiforge` | **20 repo** (total_count 20) | Termasuk: `Not-Buddy/certiforge` (Rust, MIT, ★0, 2025-06-04 → 2026-04-16), `abusuraihsakhri/CertiForge` (JS PWA, MIT, ★0, 2026-09-18 → 2026-10-23), `MBabar90/CERTIFORGE-releases` (installer & update tanpa source, 2026-11-20 → 2026-12-20), `franks1-byte/certiforge-studio` (JS, 2026-12-08), `psvim/CertiForge-Auto` (Python, MIT), `Nikhillshrma/CentiForge` (JS), `arjunak18/certiforge-app` (Android/web offline, HTML), `Xeffen07G/CertiForge` (TS/FastAPI/Celery), `AtheeqAhmedMJ/Cert-Sphere` (FastAPI; deskripsi "CertiForge"), `Rohitmehta190/CertiForge`, `Tommaso-R-Marena/certiforge` (Rust, Apache-2.0, proyek AI proof-carrying, tidak terkait), dan lainnya. |
| GitHub user/org | `github.com/certiforge` → **200 (ada)** | Profil ada ("GitHub is where certiforge builds software"); tidak ada bukti org/repo besar yang jelas. `github.com/certforge` → ada (Cert Prep). |
| GitHub repo lain | `penndivinefavour-lab/certiforge` → **404** saat diakses | Masih terindeks pencarian dengan deskripsi template Fabric.js + QR/revocation, tetapi repo sudah dihapus/diprivatkan. |
| npm | **404** (nama tidak terdaftar) | `registry.npmjs.org/certiforge` |
| crates.io | **404** | `crates.io/api/v1/crates/certiforge` |
| PyPI | **404** | `pypi.org/pypi/certiforge/json` |
| Domain | `.com` **terdaftar**, `.app` **terdaftar**, `.dev` **terdaftar**, `.nl` **terdaftar**; `.io`, `.id`, `.net`, `.org` **404 (belum terdaftar)** | `.com`: registrar GoDaddy, dibuat 2017-01-08, kedaluwarsa 2027-01-08, nameserver Afternic (diparkir/dijual). `.nl`: situs CertiForge (manajemen sertifikat TLS/SSL untuk jaringan); HTTPS-nya kedaluwarsa saat diakses. `.app`/`.dev` tidak melayani A record. |
| Produk | **ApexPaths CERTIFORGE** (`apexpaths.co/certiforge`) | Aplikasi Windows 10/11 64-bit untuk membuat sertifikat massal dari template PowerPoint/Word + daftar Excel, kirim email, dan QR verifikasi. Deskripsi resmi: *"CERTIFORGE | Forge it once. Send it to everyone."* Ilustrasi di situs memakai tanggal 4 Des 2026 → aktif. |

### 9.2 Kesimpulan

**Jangan gunakan "CertiForge".** Ada tiga lapis konflik: (1) alat OSS lain dengan nama sama dan fungsi sangat mirip (`abusuraihsakhri/CertiForge`, `Not-Buddy/certiforge`), (2) produk Windows aktif dari ApexPaths bernama **CERTIFORGE** dengan positioning hampir identik, dan (3) domain `.com/.app/.dev/.nl` sudah terdaftar serta username GitHub `certiforge` sudah dipakai. Selain risiko kebingungan pengguna dan buruknya SEO, potensi sengketa merek belum dicek dan sebaiknya dihindari.

### 9.3 Kandidat nama alternatif (pengecekan awal 30 Des 2026)

| Kandidat | npm / crates.io / PyPI | GitHub user | GitHub search repo | Domain dicek | Status awal |
|----------|------------------------|-------------|--------------------|--------------|-------------|
| **CertiKarta** | 404 / 404 / 404 | 404 | 0 hasil | `.com`, `.id`, `.io`, `.app`, `.dev` → **404 (bebas)** | **Paling bersih** dari yang dicek. "Karta" berkonotasi kartu/kertas; mudah diingat di Indonesia. |
| **Sertiforge** | 404 / 404 / 404 | 404 | 0 hasil | `.com`, `.id`, `.io`, `.app` → 404; `.dev` belum terverifikasi (rate limit) | Kuat, masih terdengar seperti "forge"; perlu cek `.dev` dan variasi ejaan. |
| **CertiLokal** | 404 / 404 / 404 | 404 | 0 hasil | `.com`, `.id` → 404 (bebas) | Menonjolkan "lokal/offline"; `.io/.app/.dev` belum terverifikasi (rate limit). |
| **KarsaCert** | 404 / 404 / 404 | 404 | 0 hasil | `.com`, `.id` → 404 (bebas) | "Karsa" = kreasi/daya cipta; `.io/.app/.dev` belum terverifikasi (rate limit). |
| CertForge | 404 / 404 / 404 | **ada** | — | `.com` terdaftar (Dynadot, 2019), `.dev` terdaftar (situs IT certifications) | Hindari. |
| ForgeCert | 404 / 404 / 404 | 404 | Ada repo (mis. `GhostPack/ForgeCert` ★719, tool keamanan) | `forgecert.com` terdaftar (2026-03-11, Amazon Registrar) | Hindari; bentrok dengan tool keamanan. |
| CertiBulk | 404 / 404 / 404 | 404 | Ada repo (`hrhv/bulk-certifier`, `chethucs7/certibulk`, dll.) | belum dicek | Hindari; sudah dipakai beberapa repo. |

**Catatan:** pengecekan alternatif terbatas pada kanal di atas; untuk kandidat terpilih tetap perlu (a) RDAP/DNS untuk TLD yang terlewat (`.dev`, `.co.id`, `.my.id`), (b) pencarian merek di DJKI (Indonesia) dan USPTO/EUIPO bila menargetkan global, (c) pencarian media sosial/handle. Nama "CertiKarta" saat ini adalah kandidat terkuat karena seluruh kanal yang dicek bebas.

---

## 10. Rekomendasi diferensiasi dan cakupan MVP

### 10.1 Nama

- Utamakan **CertiKarta** (atau Sertiforge/CertiLokal/KarsaCert setelah verifikasi lanjutan). Hindari CertiForge.
- Sebelum finalisasi: cek merek DJKI kelas 9/42, handle media sosial, dan domain `.id`/`.co.id`.

### 10.2 MVP yang disarankan (6–10 minggu)

1. **Shell desktop Tauri 2 + Rust core**, frontend web (React/Svelte) dengan kanvas milimeter; installer Windows kecil, berjalan offline.
2. **Editor template visual:** upload gambar/PDF latar, tambah field teks/gambar/QR, drag & resize dengan snapping dan ruler mm, preset A4/F4, font kustom.
3. **Impor data:** CSV, `.xlsx/.xls` (crate `calamine`), pemilih sheet, mapping kolom, validasi baris, pesan error yang jelas.
4. **Generate:** PDF vektor per peserta (mulai dari `typst-pdf`/`krilla` atau `printpdf`), ZIP streaming, master PDF gabungan, laporan hasil, pola nama file.
5. **Verifikasi:** QR + payload/token bertanda tangan, halaman verifikasi statis opsional, tanpa wajib cloud.
6. **Template JSON** berversi + JSON Schema + contoh template bawaan.
7. **Lisensi:** inti MIT/Apache-2.0; roadmap Pro (PDF/A, PAdES, email SMTP, template pack, mode tim).

### 10.3 Fase berikutnya

- **PDF/A-2b/4** untuk arsip (uji dengan veraPDF, font ter-embed, output intent).
- **PAdES B-B/B-T** (tanda tangan PDF dengan sertifikat pengguna, verifikasi tanda tangan di app), lalu B-LT/B-LTA (timestamp RFC 3161, OCSP/CRL) bila sudah teruji.
- **Email** via SMTP dengan template dan log; **conditional fields**; ekspor **Open Badges 3.0**.
- **CLI headless** dan API lokal untuk otomasi; registry verifikasi self-hosted (opsional).
- Kompatibilitas impor/ekspor template dengan pdfme/CertArt jika memungkinkan.

### 10.4 Hal yang perlu diverifikasi lanjutan

- Harga aktual Gumroad PlainMerge (US$59) dan apakah v2 benar-benar tanpa source.
- Harga dan fitur ApexPaths CERTIFORGE setelah kredit berbayar diluncurkan; apakah aplikasinya tersedia di luar Windows.
- Ketepatan harga Sertifier (US$750/tahun untuk 500 penerima), ID Flow (US$400/user/bulan), Canva Bulk Create (300 baris/batch), dan Formstack (halaman resmi 404 saat fetch).
- Status `sertiforge.dev`, `karsacert.io/.app/.dev`, `certilokal.io/.app/.dev` (RDAP rate-limited), serta merek terdaftar.
- Validasi kebutuhan pengguna (panitia pelatihan, sekolah, HR) sebelum membangun MVP penuh.

---

## 11. Daftar sumber (diakses 30 Des 2026)

**OSS**

- `https://github.com/abusuraihsakhri/CertiForge` (README, `package.json`, API repo)
- `https://github.com/akshatthakur22/MailMyCertificate` (README, API repo)
- `https://github.com/plainlab/plainmerge` (README, `package.json`, `LICENSE`, API repo) dan `https://github.com/plainlab/plainmerge/releases`
- `https://github.com/pdfme/pdfme` dan `https://pdfme.com/docs/getting-started`
- `https://github.com/12fahed/CertiNova`, `https://github.com/omn7/Vura`, `https://github.com/sagarithm/certart`
- `https://github.com/RishiBuilds/certcascade`, `https://github.com/aether-flux/recred`
- `https://github.com/Not-Buddy/certiforge` (README, `Cargo.toml`), `https://github.com/oihv/cert-gen-rs` (README, `Cargo.toml`)
- `https://github.com/vigneshshettyin/Flask-Generate-Certificate`, `https://github.com/berteh/ScribusGenerator`, `https://github.com/awdeorio/mailmerge`, `https://github.com/google/certificate-maker`
- `https://github.com/Chetan-boi/pdf-signer`, `https://github.com/dimchev/doc-signer`
- GitHub Search API: `q=certiforge`, `q=certificate+generator+language:Rust`, `q=certificate+tauri`, `q=certificate+egui`, `q=certikarta+OR+sertiforge+OR+...`

**Komersial**

- `https://apexpaths.co/certiforge` dan `https://apexpaths.co/security`
- `https://certifier.io/pricing`, `https://certifier.io/features/generator`
- `https://sertifier.com/pricing`
- `https://www.accredible.com/pricing`
- `https://www.canva.com/pricing/`, `https://www.canva.com/help/bulk-create/`, `https://canva.com/help/bulk-create-from-sheets` (via indeks pencarian)
- `https://workspace.google.com/marketplace/app/autocrat/539341275670`, `https://cloudlab.newvisions.org/autocrat`
- `https://www.adobe.com/products/indesign/pricing.html` (403; harga dari sumber sekunder: deckle.studio, leafbound.org, PCMag)
- `https://pdfmonkey.io/pricing`
- `https://documint.me/pricing`
- `https://plumsail.com/documents/store` (kuota), harga dari G2/Capterra/SoftwareAdvice
- `https://formstack.com/documents/pricing`, `https://formstack.com/compare/documents-plans` (via cuplikan indeks pencarian; fetch langsung 404)
- `https://www.alphacard.com/media/files/Software_Comparison_Sheet.pdf`, `https://alphacard.com/cp1060`, `https://alphacard.com/cp1030`, `https://alphacard.com/cp1070`, `https://slashdot.org/software/comparison/AlphaCard-vs-ID-Flow`

**Standar & ukuran kertas**

- `https://www.iso.org/standard/71832.html`, `https://pdfa.org/resource/iso-19005-4-pdf-a-4/`, `https://www.loc.gov/preservation/digital/formats/fdd/fdd000532.shtml`
- `https://etsi.org/deliver/etsi_en/319100_319199/31914201/01.03.01_60/en_31914201v010301p.pdf` (ETSI EN 319 142-1 V1.3.1)
- `https://www.1edtech.org/standards/open-badges`
- Typst: `https://typst.app/docs/changelog/0.14.0/`, `https://github.com/typst/typst/releases`
- Ukuran F4: `https://toolspraktis.id/tools/tabel-ukuran-kertas-a4-f4-folio`, `https://jagocetak.id/blog/ukuran-kertas-a3-a4-f4-folio-dalam-cm-dan-mm-tabel-lengkap`, `https://www.advernesia.com/blog/ukuran-kertas/ukuran-kertas-f4/`

**Registry & nama**

- `https://registry.npmjs.org/<nama>`, `https://crates.io/api/v1/crates/<nama>`, `https://pypi.org/pypi/<nama>/json`
- `https://rdap.verisign.com/com/v1/domain/<domain>`, `https://rdap.org/domain/<domain>`
- `https://github.com/certiforge`, `https://github.com/certforge`, `https://certiforge.nl`, `https://certforge.dev`
