# Keamanan, Privasi, Lisensi, dan Proses Rilis "CertiForge"

**Tanggal riset:** 30 Desember 2026  
**Lingkup:** aplikasi desktop Windows open-source untuk membuat sertifikat/dokumen batch secara lokal (Rust + Tauri 2, frontend web lokal, output PNG/PDF/ZIP, QR verification).  
**Status:** catatan riset dan rekomendasi teknis. **Bukan nasihat hukum.** Harga, versi, dan kebijakan vendor mudah berubah; verifikasi ulang sebelum dipakai.

**Legenda verifikasi:** ✅ terverifikasi di sumber primer (dokumen resmi/vendor/registry); ⚠️ sumber sekunder atau perlu verifikasi ulang; ❓ belum diverifikasi / sengaja tidak diklaim.

---

## Daftar isi

1. [Ringkasan eksekutif](#0-ringkasan-eksekutif)
2. [Asumsi, arsitektur, dan batas kepercayaan](#1-asumsi-arsitektur-dan-batas-kepercayaan)
3. [Threat model](#2-threat-model)
4. [Checklist keamanan Tauri 2](#3-checklist-keamanan-tauri-2)
5. [Privasi, QR verification, dan kepatuhan](#4-privasi-qr-verification-dan-kepatuhan)
6. [Pengujian dan keamanan rantai pasok](#5-pengujian-dan-keamanan-rantai-pasok)
7. [Lisensi dan kekayaan intelektual](#6-lisensi-dan-kekayaan-intelektual)
8. [Code signing Windows dan biaya](#7-code-signing-windows-dan-biaya)
9. [CI/CD, rilis, dan pemeliharaan](#8-cicd-rilis-dan-pemeliharaan)
10. [Checklist go-live](#9-checklist-go-live-ringkasan-eksekutif)
11. [Ketidakpastian dan hal yang belum diverifikasi](#10-ketidakpastian-dan-hal-yang-belum-diverifikasi)
12. [Referensi](#11-referensi)

---

## 0. Ringkasan eksekutif

1. **Risiko terbesar bukan lapisan web, melainkan parser file dan batas resource.** Template gambar/PDF, CSV/XLSX, dan ZIP adalah input tidak tepercaya yang diproses di dalam proses desktop. PDFium adalah kode C/C++ dengan CVE berulang (contoh: CVE-2025-1918); `image`, `calamine`, dan `zip` punya catatan penanganan input jahat yang harus diikuti versi patch-nya.
2. **Rekomendasi lisensi: dual `MIT OR Apache-2.0`.** Ini standar ekosistem Rust, ramah adopsi komersial (MIT mudah; Apache-2.0 memberi patent grant + patent retaliation), dan kompatibel dengan seluruh dependency utama yang dicek (MIT/Apache/BSD). Hindari GPL/AGPL bila ingin adopsi luas; **jangan memakai MuPDF (AGPL-3.0)** kecuali memang memilih AGPL untuk seluruh aplikasi atau membeli lisensi komersial Artifex.
3. **PDFium layak dipakai untuk membaca template PDF, tetapi perlakukan sebagai kode berisiko tinggi.** Lisensinya BSD-3-Clause + Apache-2.0 dengan komponen pihak ketiga campuran; wajib mengirim file lisensi/NOTICE lengkap. Jangan memuat PDF tak tepercaya di proses utama tanpa isolasi (worker process, tanpa jaringan, batas memori/CPU). Jika MVP hanya butuh *membuat* PDF, pakai generator Rust murni (`printpdf`/`krilla`) dan hindari parser PDF sama sekali.
4. **Input gambar:** untuk v1 batasi ke PNG/JPEG (magic bytes + ekstensi), batasi piksel/dimensi/`max_alloc`, re-encode hasil decode, buang metadata. Jangan mengandalkan `image::Limits` saja karena sebagian limit bersifat non-strict dan beberapa decoder (HDR/WebP) dilaporkan belum menerapkannya secara konsisten; jangan dukung SVG, WMF/EMF, AVIF, ICO, HDR, atau animasi di versi awal.
5. **CSV/Excel:** perlakukan sel sebagai data, bukan formula. Untuk output CSV, sel yang diawali `=`, `+`, `-`, `@`, tab, atau CR harus dinetralkan (OWASP merekomendasikan prefix tab di dalam field ber-kutip untuk Excel); untuk XLSX tulis sebagai string eksplisit. Untuk input, baca nilai saja, tolak makro/`.xlsm` di v1, dan batasi ukuran setelah dekompresi — `calamine < 0.39` punya RUSTSEC-2026-0628/0436 (panic/OOM), `zip` punya masalah kuadratik EOCD (9.5.1) dan CVE-2025-29787 (zip-slip via symlink, fixed 2.3.0).
6. **Nama file output wajib disanitasi sebagai komponen path, bukan path.** Tolak `..`, separator, `<>:"/\|?*`, karakter kontrol, titik/spasi di ujung, nama perangkat Windows (CON, PRN, AUX, NUL, COM1–9, LPT1–9), karakter bidi; batasi panjang komponen dan total path di bawah MAX_PATH (260) meski aplikasi memiliki opsi long-path. Tulis ke direktori output via `create_new`/rename atomik, hindari overwrite.
7. **ZIP:** jangan pernah memakai `ZipArchive::extract` untuk arsip pengguna tanpa validasi. Tolak symlink, path absolut/`..`, nested archive; batasi jumlah entri, ukuran per entri, total ukuran tak terkompresi, dan rasio kompresi; hitung byte aktual saat streaming (header bisa bohong). `zip` crate secara default tidak memasang batas ukuran.
8. **10.000 baris bukan angka yang aman dengan sendirinya.** Tetapkan anggaran (baris, kolom, byte sel, piksel, halaman PDF, byte output, disk free), streaming + worker pool + bounded queue, estimasi ukuran/disk sebelum mulai, progres dan cancel, timeout per item, bersihkan file sementara. Contoh: 10.000 × PDF 2 MB = 20 GB — harus dicek sebelum render.
9. **QR verification:** kunci privat yang ditanam di aplikasi desktop bisa diekstrak, jadi tanda tangan offline dengan kunci bawaan aplikasi **bukan bukti keaslian penerbit**. Pilihan aman: (a) kunci privat dipegang institusi penerbit, aplikasi hanya menyimpan public key; atau (b) token acak 128-bit + lookup di server verifikasi milik penerbit; atau (c) terima bahwa QR hanya "cek integritas" dan beri label jujur. Jangan taruh nama/NIM/email di QR; gunakan ID acak.
10. **Updater dan Authenticode adalah dua lapisan berbeda.** Updater Tauri wajib signature (minisign) dan menolak downgrade secara default; kunci privat `TAURI_SIGNING_PRIVATE_KEY` hanya di secret CI/environment dengan reviewer, backup offline, dan rencana rotasi. Authenticode (SignPath/Certum/SSL.com) menandatangani installer/exe. Pastikan urutan signing sebelum signature updater dibuat, dan uji update end-to-end.
11. **Signing untuk pengembang Indonesia:** Azure Artifact Signing (dulu Trusted Signing) **tidak tersedia untuk individu/organisasi Indonesia** pada Public Trust per Des 2026 (individu hanya AS/Kanada; organisasi hanya negara tertentu). Opsi realistis: **SignPath Foundation** (gratis, publisher "SignPath Foundation", harus sudah pernah rilis, ada review/approval manual, tanpa commercial dual-licensing) atau **Certum Open Source Code Signing cloud €49/tahun** (publisher "Open Source Developer [nama]", 5.000 signature/bulan, cek eligibilitas komersial), atau **Certum Standard €209/tahun**, atau **SSL.com OV $129 + eSigner $180/tahun ($309/tahun)**. **EV tidak lagi memberi bypass SmartScreen instan sejak 2024**; reputasi tetap dibangun bertahap.
12. **Nama "CertiForge" berisiko tinggi.** Ada 20 repo GitHub yang cocok (termasuk `Not-Buddy/certiforge`, generator sertifikat batch Rust + CSV + PNG, MIT, Juni 2025), beberapa produk aktif (`certiforge.vercel.app`, `certiforge.in`, `certiforge.carreiranerd.com.br`, `certiforged.com`), dan `certiforge.com` sudah mengarah ke IP. npm/crates/PyPI 404 **bukan** bukti nama bebas; pendaftaran merek belum dicek. Rekomendasi kuat: **ganti nama sebelum rilis publik pertama**, sekaligus sebelum memilih application identifier Tauri, publisher signing, dan domain.
13. **Privasi:** pertahankan arsitektur tanpa telemetry. Update check menghubungi GitHub dan mengirim IP/user-agent; jadikan manual-by-default atau jelaskan di privacy policy. UU PDP 27/2022 berlaku dengan masa transisi 2 tahun (Oktober 2024); PP 33/2026 sebagai aturan pelaksana berlaku 16 Januari 2027 (⚠️ tanggal pengundangan perlu dicek di lembaran resmi). Untuk aplikasi lokal tanpa server, pengguna/institusi biasanya berperan sebagai pengendali data; pengembang tidak memproses data pribadi pengguna selama tidak ada telemetry/server.
14. **Rilis:** pin semua GitHub Actions ke full commit SHA, `permissions` minimal per job, environment `release` dengan required reviewers, artifact attestations (`actions/attest@v4`, gratis untuk repo publik), immutable releases (GA 28 Okt 2025), SBOM + checksum, CodeQL untuk Rust (GA 14 Okt 2025), OpenSSF Scorecard action 2.6.0, Dependabot, `cargo audit` + `cargo deny`. Catat konflik operasional: **immutable release melarang update aset setelah publish**, jadi `latest.json` harus final di draft sebelum publish atau di-host terpisah.

### 0.1 Keputusan yang disarankan

| Keputusan | Rekomendasi | Alasan singkat |
|---|---|---|
| Nama produk | **Ganti nama** sebelum rilis publik; lakukan clearance merek + domain | Tabrakan tinggi di segmen yang sama; identifier Tauri, publisher signing, dan reputasi sulit diganti setelah rilis |
| Lisensi | `MIT OR Apache-2.0` | Standar Rust, patent grant, kompatibel dependency |
| Kontribusi | DCO (`Signed-off-by`) default; CLA hanya jika berencana relicense/dual-license komersial | CLA menambah friksi; SignPath Foundation melarang commercial dual-licensing |
| Parser PDF | PDFium saja (opsional, terisolasi); jangan MuPDF | BSD vs AGPL; PDFium tetap perlu isolasi + patch cepat |
| Gambar v1 | PNG/JPEG saja, re-encode, batas ketat | Permukaan serang kecil; format eksotis belum aman |
| QR | Mode B (kunci penerbit) atau C (token + server); jangan klaim "asli" untuk mode A | Kunci di aplikasi bisa diekstrak |
| Signing | Mulai dengan Certum OSS €49/th atau rilis unsigned lalu SignPath Foundation; pilih satu publisher jangka panjang | Publisher yang berganti mengaburkan reputasi SmartScreen |
| CI signing | Environment `release` + manual approval; signing key hanya di secret environment | Mencegah rilis tidak sah dari PR/merge biasa |
| Update channel | Dua manifest terpisah (`stable`, `beta`) di host/rilis terpisah; manual check default | Menghindari beta menimpa stable dan masalah immutable release |

---

## 1. Asumsi, arsitektur, dan batas kepercayaan

### 1.1 Asumsi yang dipakai

- Aplikasi Windows 10/11 x64, **Tauri 2 stable** (per 30 Des 2026: `tauri` 2.13.1; alpha Tauri 3 sudah ada di crates.io — jangan dipakai untuk produksi). Frontend lokal (React/Vite atau serupa), core Rust, tanpa backend default.
- Fitur: impor template (PNG/JPG/PDF), impor data (CSV/XLSX), atur posisi teks/QR, render batch ke folder lokal, ekspor PNG/PDF, kemungkinan paket ZIP, dan QR verification opsional.
- Semua proses berjalan lokal. Satu-satunya koneksi jaringan default: updater/update check (dan opsional server verifikasi QR bila fitur itu dipilih).
- Kode sumber publik di GitHub, rilis lewat GitHub Releases, target pembaca: sekolah/kampus/penyelenggara pelatihan/UMKM di Indonesia dan internasional.

### 1.2 Aliran data dan batas kepercayaan

```text
  [CSV/XLSX] ──(1)──► parser + batas ukuran ─┐
  [PNG/JPG/PDF template] ─(2)─► decode/validasi ─┼─► Core Rust (render batch) ─► folder output lokal
  [ZIP template pack] ──(3)──► validasi entri ──┘          │                        │
                                                           │                        └─► PNG / PDF / ZIP
  [WebView frontend] ◄──(4) IPC: command tervalidasi ──────┘
  [Updater HTTPS] ◄──(5) cek update (minisign) ─────────────┘
  [Opsional: verify server] ◄──(6) QR token / lookup ───────┘
```

Batas kepercayaan:

| Zona | Kepercayaan | Catatan |
|---|---|---|
| File input pengguna (template, CSV/XLSX, ZIP) | **Tidak tepercaya** | Bisa berasal dari pihak ketiga; selalu validasi |
| WebView/frontend lokal | **Semi-tepercaya** | Kode sendiri, tetapi bisa terkena XSS/dependency supply chain; semua pesan IPC tetap divalidasi di Rust |
| Core Rust | **Tepercaya** | Wajib memvalidasi semua input; jangan menganggap izin Tauri menggantikan validasi |
| Native library (PDFium, codec gambar) | **Tepercaya dengan risiko** | Kode C/C++; isolasi proses dan update cepat |
| Folder output | **Sensitif** | Berisi data pribadi; sanitasi nama file, jangan menimpa tanpa izin |
| CI/CD & signing key | **Kritis** | Kunci updater + akun GitHub + environment approval |
| Server verifikasi QR (jika ada) | **Kritis untuk keaslian** | Menyimpan token/record; menjadi pengendali data pribadi |

### 1.3 Aset

| Aset | Contoh | Mengapa penting |
|---|---|---|
| Data pribadi penerima | Nama, NIM/NIK, email, nilai, jabatan | Kewajiban UU PDP/GDPR; risiko kebocoran lewat log/QR/file sementara |
| Dokumen output | Sertifikat PNG/PDF, arsip ZIP | Integritas dan keaslian; bisa dipalsukan/diubah |
| Template dan aset desain | Latar, logo, font | Lisensi; jika bocor/diubah bisa merusak merek |
| Kunci updater | `TAURI_SIGNING_PRIVATE_KEY` + password | Kompromi = update berbahaya ke semua pengguna |
| Kunci/identitas code signing | Sertifikat cloud/hardware, akun SignPath | Kompromi = malware bertanda tangan nama proyek/foundation |
| Repositori & CI | Token GitHub, workflow, branch main | Supply chain: perubahan workflow = kode berbahaya di rilis |
| Reputasi & merek | Nama, domain, klasifikasi merek | Sengketa merek, phishing, kehilangan kepercayaan |
| Kunci verifikasi QR | Private key penerbit / token server | Pemalsuan sertifikat |

### 1.4 Aktor

- **Pengguna lokal yang lalai/ingin merusak:** mengimpor file aneh, mengisi nama dengan karakter aneh, menjalankan batch 10.000 baris di laptop RAM 8 GB.
- **Penyerang remote:** mengirim template PDF/gambar/ZIP berbahaya lewat email/WA untuk dibuka korban; menyalahgunakan QR verification; menyamar sebagai situs verifikasi.
- **Penyerang supply chain:** kompromi akun maintainer, dependency crate/npm, atau GitHub Action; PR berbahaya yang menyentuh `.github/workflows` atau build script.
- **Pesaing/pelaku pemalsuan:** menyalin kode (lisensi permissive mengizinkan) lalu memakai nama/logo mirip; memalsukan QR.
- **Regulator/pengguna yang menuntut transparansi:** meminta privacy policy, lisensi, asal data, dan mekanisme penghapusan.

---

## 2. Threat model

Skala rating: **Kritis** = RCE/kebocoran kunci/kerusakan luas; **Tinggi** = DoS lokal, pemalsuan, pelanggaran privasi/lisensi berat; **Sedang** = dampak terbatas dengan mitigasi; **Rendah** = dampak kecil.

### 2.1 Tabel aset–ancaman–kontrol

| ID | Ancaman / skenario | Aset terdampak | Rating | Kontrol utama & verifikasi |
|---|---|---|---|---|
| T-01 | **Decompression bomb gambar:** PNG/WebP/HDR kecil dengan dimensi/kompresi raksasa → alokasi GB, OOM/crash, atau bug codec | Ketersediaan, memori | Tinggi | Allowlist PNG/JPEG; cek magic bytes + dimensi header sebelum decode; `image::Limits` (lebar/tinggi/`max_alloc`); re-encode dan buang metadata; tolak format eksotis/animasi; uji decoder yang diizinkan dengan file bomb; fuzz |
| T-02 | **Template PDF berbahaya / CVE parser:** PDF dibuat untuk memicu bug PDFium/MuPDF (OOB read/write, RCE, infinite recursion) | Integritas sistem, data pengguna | **Kritis** | Hindari PDF input di v1 bila bisa; jika perlu: worker process terisolasi tanpa jaringan, batas CPU/memori, render 1 halaman ke bitmap, nonaktifkan JS/XFA, update PDFium segera, fuzz + corpus. Jangan MuPDF (AGPL) |
| T-03 | **CSV/Excel injection:** nama berisi `=HYPERLINK(...)`, `=cmd|...`, `+`, `-`, `@`, tab/CR; pengguna membuka output CSV di Excel lalu mengeksekusi formula/DDE | Integritas dokumen, reputasi, mesin pengguna | Tinggi | Import: perlakukan semua sel sebagai string, jangan evaluasi formula; tolak `.xlsm`/tautan eksternal. Export CSV: prefix tab di dalam field ber-kutip untuk sel berbahaya (OWASP) atau jangan ekspor CSV-untuk-Excel; XLSX: tulis string eksplisit. Uji dengan payload OWASP |
| T-04 | **CSV/XLSX ukuran raksasa / archive bomb:** file kecil → baris/sel/zombie OOM; ODS dengan miliaran sel berulang; ZIP di dalam XLSX | Ketersediaan, memori, disk | Tinggi | Batas ukuran file, baris, kolom, byte sel, ukuran dekompresi total; `calamine >= 0.41` (perbaikan 0.39/0.40); `zip >= 9.10.1`; tolak `.xlsb`/`.xls`/`.xlsm` di v1; streaming; hitung byte aktual |
| T-05 | **Nama file output berbahaya:** `../../AppData/...`, `C:\...`, `CON`, `NUL.txt`, `.. `, karakter ilegal, path >260, tabrakan case-insensitive, overwrite file penting | File sistem/pengguna, data | Tinggi | Sanitasi komponen nama (lihat §2.2.4); token/handle untuk path; tulis atomic `create_new`/rename; tolak nama reserved setelah trim; batas total path ≤240; uji properti dengan proptest + corpus |
| T-06 | **ZIP berbahaya (zip-slip, symlink, zip bomb):** entri `../../`, symlink → tulis di luar folder, entri 4 GB×ribuan, nested archive | File sistem, disk, memori | **Kritis** | Jangan `extract()`; validasi tiap entri; tolak symlink/absolut/`..`; batas entri/ukuran/rasio; hitung byte aktual; ekstrak ke temp unik; nonaktifkan nested; `zip` crate terbaru; uji dengan zip-slip corpus |
| T-07 | **Resource exhaustion 10.000 baris:** 10.000 render besar paralel, semua gambar ditahan di RAM, disk penuh, UI freeze, tidak bisa cancel | Ketersediaan, pengalaman pengguna | Tinggi | Anggaran baris + estimasi ukuran/disk sebelum mulai; worker pool + bounded queue; streaming per item; timeout; cancel; bersihkan temp; preflight free-space; uji beban 10k baris di mesin 8 GB |
| T-08 | **Pemalsuan QR / kebocoran kunci:** kunci privat tertanam di aplikasi diekstrak; QR dipalsukan; data pribadi terbaca dari QR; domain verifikasi palsu | Keaslian sertifikat, privasi | Tinggi | Jangan taruh kunci privat di aplikasi untuk klaim keaslian; mode B (kunci penerbit) / mode C (token server); payload minimal tanpa PII; Ed25519 + domain separation + `kid`; HTTPS + anti-XSS di halaman verifikasi |
| T-09 | **Kompromi update / kehilangan kunci updater:** kunci bocor dari CI; update berbahaya; downgrade ke versi rentan; kunci hilang | Semua pengguna, reputasi | **Kritis** | Minisign pubkey di app; private key hanya di secret environment + manual approval; HTTPS; tolak downgrade (default); rotasi via runtime pubkey; backup offline; immutable release + attestation; audit akses org |
| T-10 | **XSS/remote content di WebView:** remote script/CDN, `dangerouslySetInnerHTML` dari CSV, devtools di rilis, `dangerousDisableAssetCspModification` | IPC/core, data | Tinggi | CSP ketat (nonce/hash Tauri); tanpa remote content; devtools off di rilis; `withGlobalTauri: false`; `freezePrototype: true`; validasi navigasi; blokir window baru; render data sebagai teks |
| T-11 | **Penyalahgunaan IPC/capability:** semua window bisa memanggil semua command; command menerima path absolut bebas; scope longgar | File, data, sistem | Tinggi | Capability per window; hanya `main`; batasi command kustom via app manifest; command berbasis ID/token; validasi tipe/panjang/range; tolak path dari frontend kecuali dari dialog; test negatif |
| T-12 | **Supply chain:** crate/npm/Action berbahaya; typo-squatting; build script jahat; PR mengubah workflow | Rilis, pengguna | **Kritis** | Lockfile + `--locked`; `cargo audit`/`cargo deny`; npm lockfile + pembatasan lifecycle script; Dependabot/Renovate; Actions di-pin full SHA; least privilege; CodeQL/Scorecard; review wajib untuk `.github` dan build script; attestation + verifikasi |
| T-13 | **Kebocoran privasi:** telemetry tersembunyi, log berisi nama/NIK, recent files, file temp, QR berisi PII, URL verifikasi membocorkan token/nama | Data pribadi | Tinggi | Tanpa telemetry; update check manual/default off; redaksi log; cleanup temp saat start/exit; QR hanya ID acak; privacy policy; data-flow test di CI |
| T-14 | **Kontaminasi lisensi/aset:** memakai template ber-CC-NC, logo merek pihak ketiga, font tanpa lisensi, kode AGPL tanpa sadar | Hukum, distribusi | Sedang | `cargo deny` allowlist; `THIRD_PARTY_NOTICES`; `ASSET_LICENSES.md` per aset; font OFL disertai lisensi; review PR aset |
| T-15 | **Tabrakan merek/nama:** produk lain sudah memakai "CertiForge"; pengguna bingung; somasi/penolakan merek; phishing memanfaatkan nama | Merek, adopsi | Tinggi | Ganti nama sebelum rilis; clearance PDKI/USPTO/domain; application identifier Tauri ikut nama final |
| T-16 | **Argumen single-instance jahat:** proses lokal mengirim argv berisi path/URL ke instance pertama | File, pengguna | Sedang | Anggap argv instance kedua tidak tepercaya; fokuskan window; jangan buka file/URL tanpa allowlist dan konfirmasi |
| T-17 | **Log/crash dump berisi PII:** panic hook, file log, WER dump, atau pesan error menyimpan nama penerima/NIK | Data pribadi | Sedang | Redaksi terstruktur; log level; rotasi; tanpa dump otomatis; kebijakan retensi; tampilkan lokasi data ke pengguna |

### 2.2 Detail mitigasi ancaman wajib

#### 2.2.1 Template gambar/PDF berbahaya — gambar (decompression bomb, CVE decoder)

- **Permukaan serang:** decoder PNG/JPEG/WebP/GIF/TIFF/AVIF/HDR/ICO/EXR/SVG/WMF/EMF. SVG bukan gambar raster (bisa berisi script/XXE saat dirender di WebView) — **jangan dukung SVG sebagai template di WebView**; jika perlu, rasterisasi di proses terisolasi dengan sanitizer, atau tolak.
- **Kontrol wajib:**
  - Validasi berdasarkan *magic bytes*, bukan ekstensi; hanya izinkan PNG/JPEG di v1. Tolak file yang ekstensi dan isinya tidak cocok.
  - Baca header untuk mendapatkan dimensi/kanal/frame sebelum alokasi; tolak jika `width * height > MAX_PIXELS` (contoh awal 40 MP) atau salah satu sisi > 10.000 px; tolak animasi/multi-frame atau batasi `max_frames = 1`.
  - Gunakan `image::Limits` dengan `max_image_width`, `max_image_height`, `max_alloc` (default crate 512 MiB; turunkan ke 256 MiB atau lebih rendah). **Tetapi** dokumentasi `image` menyebut limit non-strict dan beberapa decoder tidak mendukungnya; issue 2026 menunjukkan WebP dan HDR belum meneruskan `max_alloc` dengan benar. Karena itu: jangan izinkan HDR/WebP di v1, atau tambah pemeriksaan dimensi manual + uji fuzz per decoder yang diizinkan.
  - Decode sekali di memori terbatas, lalu **re-encode** ke PNG internal (buang EXIF/XMP/ICC yang tidak perlu, buang chunk teks) dan gunakan salinan hasil re-encode untuk render. Ini juga menghilangkan metadata berbahaya dan menyeragamkan format.
  - Batas ukuran file input (mis. 25 MiB) dan batas waktu decode; jalankan decode di worker pool dengan `catch_unwind` (panik tidak mematikan seluruh aplikasi; OOM tetap tidak bisa ditangkap — karena itu batas ukuran lebih penting).
  - Fuzz decoder yang diizinkan dengan corpus PNG/JPEG bomb; simpan file regresi.
- **Kenapa bukan sekadar "kompresi besar":** decompression bomb gambar memanfaatkan dimensi yang dideklarasikan (mis. 100.000 × 100.000 piksel = 30–40 GB RGBA) walau file hanya beberapa KB. Memeriksa ukuran file atau `Content-Length` tidak cukup.

#### 2.2.2 Template PDF berbahaya (CVE parser, PDFium/MuPDF, PDF aktif)

- **Fakta yang relevan (30 Des 2026):**
  - **PDFium** adalah parser/renderer PDF milik Chromium, lisensi BSD-3-Clause (dengan bagian Apache-2.0). Tetap kode C/C++ yang menghadapi PDF tidak tepercaya. Contoh CVE: **CVE-2025-1918** (out-of-bounds read di PDFium sebelum Chrome 134.0.6998.35, CVSS 3.1 8.8 versi NVD/Advisory). Chrome merilis patch PDFium hampir setiap bulan; `pdfium-binaries` mengikuti revisi Chromium sehingga versi tertinggal = rentan.
  - **MuPDF** (Artifex) berlisensi **AGPL-3.0** atau komersial; daftar CVE resminya menunjukkan perbaikan rutin, termasuk masalah DoS/resolusi (mis. CVE-2025-15569, CVE-2025-71382, CVE-2025-55780, CVE-2025-46206). Artifex menyatakan penggunaan Community Edition harus memenuhi AGPL; bila tidak bisa, wajib lisensi komersial.
- **Keputusan arsitektur:**
  - Jika fitur hanya **membuat** PDF dari template gambar/teks: gunakan `printpdf`/`krilla` (Rust murni) dan **jangan sertakan parser PDF**. Ini menghilangkan seluruh kelas ancaman ini dan menyederhanakan lisensi.
  - Jika fitur **impor template PDF** wajib:
    1. Batasi masukan PDF (mis. ≤20 halaman, ≤25 MiB, dimensi halaman wajar).
    2. Proses di **worker process terpisah** (sidecar) yang: tidak punya akses jaringan, berjalan dengan token terbatas/AppContainer bila memungkinkan, dibatasi Job Object (memori, CPU, proses anak), menulis hasil berupa bitmap ke pipe/file sementara yang ukurannya dibatasi. Proses utama tidak boleh memanggil PDFium langsung.
    3. Hanya render halaman yang dipilih ke bitmap (rasterisasi); jangan mengeksekusi JavaScript/form action/XFA, jangan mengikuti tautan, jangan memakai fitur interaktif.
    4. Update `pdfium-binaries`/`pdfium-render` minimal bulanan atau saat ada advisory Chromium PDFium; pin versi di lockfile; uji ulang dengan corpus PDF berbahaya.
    5. Fuzz lapisan wrapper (batas halaman, ukuran bitmap, timeout, penanganan error) dan andalkan fuzzing upstream Chromium untuk PDFium; kirim PDF aneh ke isolasi.
    6. Cantumkan seluruh lisensi komponen: PDFium (BSD-3 + Apache-2.0), FreeType (FTL), Abseil, ICU, libjpeg-turbo, OpenJPEG, libpng, libtiff, lcms, zlib, AGG, dll. — ambil dari arsip `pdfium-binaries` yang dipakai.
  - **Jangan** memilih MuPDF hanya karena mudah; AGPL menginfeksi seluruh aplikasi yang didistribusikan. Jika tetap ingin MuPDF, keputusan harus sadar: rilis seluruh aplikasi di bawah AGPL-3.0 (dan penuhi kewajiban source) atau beli lisensi komersial Artifex.

#### 2.2.3 CSV/Excel berbahaya (formula/CSV injection, ukuran raksasa)

- **Formula/CSV injection:**
  - Vektor: data penerima berisi nama seperti `=HYPERLINK("https://phishing.example","Klik")`, `=cmd|' /C calc'!A0`, `+SUM(...)`, `-2+3`, `@SUM(...)`, atau diawali tab/CR. Saat diekspor ke CSV dan dibuka di Excel/LibreOffice, sel bisa dieksekusi atau memicu permintaan jaringan/DDE.
  - OWASP menegaskan: Excel dapat menghapus kutip/escape saat file CSV disimpan dan dibuka ulang, sehingga mitigasi naif gagal. Untuk Excel, mitigasi yang tahan adalah **prefix karakter tab (`0x09`) di dalam field ber-kutip** untuk sel yang diawali `=`, `+`, `-`, `@` (dan tetap tangani leading tab/CR). Konsekuensinya, tampilan di tool lain bisa berubah; dokumentasikan.
  - Untuk **input**: parser CSV hanya memecah teks; jangan pernah mengeksekusi formula. Untuk XLSX: `calamine` membaca nilai tersimpan (cached value), bukan mengeksekusi formula; tetap tolak `.xlsm` (makro), tautan eksternal, dan objek tertanam di v1. Jangan menampilkan data sel sebagai HTML; render sebagai teks (`textContent`) di React, bukan `dangerouslySetInnerHTML`.
  - Untuk **output XLSX**: tulis sebagai string eksplisit (mis. `rust_xlsxwriter` `write_string`), jangan `write_formula` untuk data pengguna.
  - Untuk **output CSV**: sediakan opsi "aman untuk Excel" (prefix tab di dalam kutip) dan opsi "CSV murni" dengan peringatan; default-kan aman. Selalu uji dengan payload OWASP di unit test dan E2E.
- **Ukuran raksasa / resource exhaustion:**
  - CSV: baris panjang tanpa newline bisa membuat alokasi besar; batasi ukuran file (mis. 25 MiB), panjang record (mis. 64 KiB), jumlah baris (10.000), kolom (64), dan byte per sel (4 KiB). Baca streaming; jangan `read_to_string` seluruh file tanpa batas; hentikan saat budget terlampaui.
  - XLSX/ODS: file adalah arsip ZIP; ukuran terkompresi kecil bisa mengembang besar. Batasi ukuran file, jumlah baris/kolom/sel, dan ukuran dekompresi total (mis. 200 MiB). Gunakan `calamine >= 0.41.0`: RUSTSEC-2026-0628 (panic/OOM pada parser `.xls/.xlsb/.ods`, diperbaiki di 0.39.0) dan RUSTSEC-2026-0436 (CFB/OLE2 unbounded allocation, diperbaiki 0.38.0); rilis 0.40.0 menambah `XlsOptions::max_cells` dan hardening ODS/XLSB.
  - `zip` crate: `ZipArchive::new` pernah lambat kuadratik pada EOCD ZIP64 (GHSA-w972-8m6f-772m, memengaruhi ≤9.5.1; 99 KB bisa 8 detik, 400 KB bisa 4 menit). Gunakan versi terbaru (9.10.1 per 30 Des 2026) dan tetap batasi ukuran/waktu.
  - Tolak `.xlsb`, `.xls`, `.xlsm` di v1; fokus `.xlsx` + `.csv` untuk mengurangi permukaan parser. Jika `.xls` didukung, pakai `XlsOptions::max_cells` dan uji khusus.

#### 2.2.4 Nama file output (path traversal, karakter ilegal Windows, reserved, >260)

Nama file output adalah **komponen nama**, bukan path. Algoritma yang disarankan:

1. Ambil nilai dari kolom data (string); jangan pernah menggabungkan path dari data pengguna tanpa sanitasi.
2. Normalisasi Unicode ke NFC; trim spasi; **buang karakter kontrol C0/C1 dan karakter bidi** (U+202A–U+202E, U+2066–U+2069) untuk mencegah spoofing ekstensi/tampilan.
3. Ganti `<>:"/\|?*` dan sisa karakter kontrol dengan `_`; ganti whitespace beruntun dengan satu spasi; **buang titik dan spasi di ujung** (Windows melarang/tidak konsisten).
4. Tolak `.`/`..`/string kosong. Jika nama dasar (sebelum titik pertama) adalah **CON, PRN, AUX, NUL, COM1–COM9, LPT1–LPT9** (case-insensitive; termasuk varian dengan ekstensi seperti `CON.txt`), beri prefix/suffix aman (mis. `_CON`).
5. Potong komponen ke batas aman (mis. 80 karakter grapheme) dan sisakan ruang untuk suffix urutan + ekstensi. Hindari memotong di tengah grapheme cluster.
6. Bentuk nama final mis. `{nama-aman}_{nomor-sertifikat}_{urut}.{ext}`; pastikan keunikan **case-insensitive** (track set lowercase) dan hindari tabrakan dengan nama yang sudah ada.
7. Gabungkan dengan direktori output yang dipilih pengguna lewat dialog; resolve path absolut dan pastikan `starts_with(base_canonical)` (turuti aturan OWASP: decode/normalisasi dulu, resolve, cek containment). Jangan izinkan frontend mengirim path absolut bebas.
8. Batas total path: targetkan ≤240 unit UTF-16 (di bawah MAX_PATH 260). Jika direktori output panjang spongebabkan overflow, minta pengguna memilih folder yang lebih pendek atau pendekkan nama; jangan mengandalkan long-path opt-in (`LongPathsEnabled`/manifest) untuk kompatibilitas. MSDN: batas MAX_PATH 260 di Windows API; long path hanya dengan opt-in dan prefix `\\?\`.
9. Tulis secara atomik: tulis ke file sementara di direktori yang sama lalu `rename` ke nama final; gunakan `create_new` agar tidak menimpa file lain. Untuk mode "overwrite", minta konfirmasi eksplisit dan tetap jangan menimpa di luar direktori output.
10. Normalisasi juga nama yang sudah ada di disk (case-insensitive, NFC) sebelum membandingkan; jangan mengandalkan `Path::exists` case-sensitive.

Contoh kasus uji: `../../evil`, `..\\..\\evil`, `CON`, `con.txt`, `NUL .pdf`, `A/B`, `A|B`, `A:B`, `.. `, `nama. `, 300 karakter, emoji/Zalgo, `RTL\u202Efdp.exe`, `%TEMP%`, `\\server\share`.

#### 2.2.5 ZIP (zip-slip, symlink, zip bomb)

- **Jangan** memanggil `zip::ZipArchive::extract`/`ZipStreamReader::extract` untuk arsip pengguna. CVE-2025-29787 (GHSA-94vh-gphv-8pm8, fixed 2.3.0) menunjukkan symlink lebih awal dalam arsip bisa dipakai untuk menulis di luar direktori tujuan.
- **Validasi sebelum ekstrak:**
  - Daftar semua entri; tolak path absolut, drive prefix (`C:`), UNC, backslash, komponen `..`, NUL, karakter kontrol; tolak symlink/hardlink (mode UNIX) dan entri direktori aneh.
  - Hanya izinkan tipe file yang dikenal (mis. `.png`, `.jpg`, `.json` manifest); tolak executable, `.lnk`, `.url`, font, nested archive (`.zip`, `.docx`, `.xlsx`), dan file tersembunyi.
  - Batas: jumlah entri (mis. 500), ukuran per entri (mis. 50 MiB), total tak terkompresi (mis. 200 MiB), rasio kompresi per entri dan total (mis. ≤100:1), kedalaman direktori (mis. 4).
  - **Hitung byte aktual saat mengekstrak** dengan reader ber-limit; ukuran di header ZIP bisa dipalsukan. Hentikan jika budget terlampaui dan hapus seluruh hasil.
  - Ekstrak ke direktori sementara unik di bawah folder temp aplikasi (bukan langsung ke folder output), lalu pindahkan hasil tervalidasi secara atomik. Jangan memberi atribut executable.
  - `zip` crate: dokumentasi keamanannya menyatakan `ExtractOptions` **tidak** punya batas ukuran secara default karena alasan kompatibilitas — batas wajib dibuat aplikasi. Gunakan versi terbaru (9.10.1 per 30 Des 2026).
- **Untuk ZIP output:** stream entri satu per satu, jangan menampung seluruh arsip di memori; batasi total ukuran output; sanitasi nama entri dengan aturan yang sama; jangan pernah menyertakan path absolut; uji dengan unzip standar.

#### 2.2.6 Resource exhaustion 10.000 baris

Angka 10.000 baris sendiri bukan jaminan aman: 10.000 sertifikat PNG 4000×3000 bisa >100 GB jika ditahan di RAM, dan 10.000 PDF multi-halaman masing-masing 2 MB = 20 GB di disk. Kontrol yang disarankan:

| Parameter | Contoh nilai awal (sesuaikan) | Alasan |
|---|---|---|
| Baris maksimum | 10.000 (hard cap); peringatan di 5.000 | Mencegah batch tak terbatas; dukung pemecahan file |
| Kolom / byte sel / record | 64 / 4 KiB / 64 KiB | Mencegah baris raksasa |
| Piksel gambar template | 40 MP; sisi ≤10.000 px; 1 frame | Mencegah image bomb |
| Halaman PDF input | 20 halaman; render hanya halaman terpilih | Mengurangi pekerjaan & risiko parser |
| Ukuran file input | CSV 25 MiB; XLSX 50 MiB (terkompresi); ZIP 100 MiB | Batas awal; ukur ulang setelah dekompresi |
| Output per file | PNG/PDF wajar (mis. ≤50 MiB); total batch ≤10 GB atau estimasi | Cegah disk penuh |
| Worker | `min(num_cpus - 1, 4)` atau 2–4; bounded queue | Hindari oversubscription dan memori meledak |
| Buffer | 1–2 item per worker; streaming ke disk | Jangan kumpulkan semua bitmap di RAM |

Alur batch yang disarankan:

1. **Preflight:** parse input dengan batas; validasi template; hitung jumlah baris valid; estimasi ukuran output (berdasarkan ukuran template/PDF per item × baris); cek ruang disk bebas di folder output **dan** folder temp (sisakan margin 20% atau minimal 1 GB); tampilkan estimasi dan minta konfirmasi bila besar.
2. **Rencana:** buat `BatchPlan { rows, estimated_files, estimated_bytes, warnings }`; pengguna bisa membatalkan sebelum render.
3. **Eksekusi:** worker pool membaca baris dari channel bounded; setiap worker: render ke buffer/file sementara → validasi ukuran → tulis atomik ke nama final → kirim event progres (throttle, mis. tiap 50 ms/1%). Jangan decode template berulang kali per baris; cache template yang sudah tervalidasi dan resource statis (font, layout).
4. **Kontrol:** `CancellationToken` dicek di antara baris dan di dalam render; timeout per item; batas total waktu opsional; error per baris dikumpulkan (kode + nomor baris, tanpa isi PII) dan ditulis ke `errors.csv` terpisah; kegagalan satu baris tidak menghentikan batch kecuali error sistemik (disk penuh/OOM).
5. **Fail-safe:** OOM tidak bisa ditangkap; karena itu batas memori proses/worker harus dihitung dari `workers × memory_per_item`. Jika worker berjalan di proses terpisah, kegagalan worker bisa di-restart dan batch dilanjutkan; untuk v1, worker pool dalam proses dengan item kecil + batas ketat biasanya cukup.
6. **Cleanup:** hapus file sementara di `Drop`/guard dan saat aplikasi start (sisa crash); jangan menyisakan data penerima di `%TEMP%`.
7. **Uji beban:** dataset sintetis 10.000 baris, template PNG 4000×3000 dan PDF 2 halaman, ukur peak RAM, waktu, disk, dan perilaku cancel di mesin 8 GB/4 core; masukkan ke nightly CI atau manual release checklist.

---

## 3. Checklist keamanan Tauri 2

Tauri 2 memakai WebView2 (Chromium/Edge) di Windows, core Rust, dan sistem izin berbasis capability/permission/scope. Keamanan bukan "otomatis": dokumentasi Tauri menegaskan capability tidak melindungi dari kode Rust yang tidak aman, scope yang longgar, 0-day WebView, atau supply chain.

### 3.1 Perbandingan Electron vs Tauri (dari sudut keamanan & rilis)

| Aspek | Tauri 2 | Electron |
|---|---|---|
| Runtime | WebView2 sistem (Evergreen, diperbarui OS/Edge); tidak membawa Chromium sendiri | Chromium + Node.js dibundel; versi ditentukan aplikasi |
| Ukuran/jejak | Umumnya lebih kecil (tidak mengukur di sini); butuh WebView2 Runtime | Lebih besar; konsisten lintas mesin |
| Permukaan serang | Tidak ada Node.js di renderer; tetapi Rust core + FFI native (PDFium) | Node.js di main/preload; renderer sandbox + contextIsolation + preload API |
| Model izin | Capability/permission/scope per window/webview; command kustom perlu dibatasi eksplisit | Tidak ada ACL bawaan setara; validasi sender IPC, `contextBridge`, allowlist manual |
| Isolasi frontend | `brownfield` default; `isolation` pattern (iframe tersandbox) opsional | Context isolation + sandbox proses renderer (default Electron ≥20) |
| Konsistensi rendering | Mengikuti versi WebView2 pengguna | Mengikuti Chromium yang dibundel |
| Update keamanan | Update aplikasi (Tauri updater) + update WebView2 oleh OS | Update Electron rutin wajib (Chromium/Node CVE) |
| Code signing/updater | Updater plugin dengan minisign; integrasi Authenticode via `signCommand`/cloud signing | `autoUpdater`/electron-updater; code signing Authenticode; banyak boilerplate |
| Ekosistem | Rust + web; lebih muda; bagus untuk utilitas lokal Windows | Lebih matang, dokumentasi keamanan panjang, ekosistem besar |
| Cocok untuk proyek ini | **Ya**, untuk aplikasi Windows lokal dengan tim nyaman Rust | Juga layak, terutama jika butuh rendering identik atau tim JS-only |

Kesimpulan: Tauri 2 adalah pilihan yang wajar untuk CertiForge (Windows-only, lokal, ingin installer kecil). Namun keputusan ini tidak menghapus kebutuhan kontrol di bawah; Electron pun akan menghadapi ancaman file input yang sama.

### 3.2 Checklist konfigurasi & build

**CSP dan konten**
- [ ] CSP di-set eksplisit di `tauri.conf.json` (`app.security.csp`), bukan kosong/null; Tauri menambahkan nonce/hash otomatis untuk script/style bundled.
- [ ] `script-src 'self'` tanpa `'unsafe-inline'`, `'unsafe-eval'`, `data:`, `blob:`, atau CDN. Jika butuh WASM, tambahkan `'wasm-unsafe-eval'` secara sadar (hindari bila tidak perlu).
- [ ] `connect-src` hanya `ipc: http://ipc.localhost` (untuk IPC Tauri) dan endpoint yang benar-benar perlu; tanpa `https:` bebas.
- [ ] `object-src 'none'`, `base-uri 'none'`, `frame-ancestors 'none'`, `form-action 'none'`, `default-src 'self'`.
- [ ] `dangerousDisableAssetCspModification` **false/absent**; jangan menonaktifkan modifikasi CSP Tauri.
- [ ] Tidak memuat konten remote (script, iframe, font, gambar, CDN) di window utama; semua aset dibundel.
- [ ] `app.withGlobalTauri: false`; akses API lewat import ES module.
- [ ] `freezePrototype: true` setelah diuji tidak merusak UI (mengurangi risiko prototype pollution).
- [ ] `devtools: false` untuk rilis; **tidak** mengaktifkan Cargo feature `devtools` pada build rilis.

**Capabilities & IPC**
- [ ] Satu capability untuk window `main` saja; tidak ada capability wildcard `windows: ["*"]` untuk command sensitif.
- [ ] Permission plugin diminimalkan: `core:default` + hanya `dialog:allow-open`, `dialog:allow-save`, `updater:default` bila perlu; **jangan** `shell:default`, `fs:default`, `http:default`, atau `process:default`.
- [ ] Command kustom aplikasi dibatasi (mis. via app manifest/ACL); hanya command yang diperlukan yang terekspos; command sensitif hanya untuk window utama.
- [ ] Setiap command memvalidasi argumen: tipe, panjang string/array, range angka, enum; tolak input berlebih; rate-limit operasi berat.
- [ ] Frontend tidak mengirim path absolut bebas; gunakan **token/handle** (`TemplateId`, `DatasetId`, `BatchId`) yang dipetakan di Rust ke path yang berasal dari dialog atau temp app.
- [ ] Path dari dialog tetap divalidasi: canonicalize, cek ekstensi/magic bytes, cek ukuran, tolak symlink di luar scope.
- [ ] Event/progres dari Rust tidak membocorkan data pribadi; gunakan ID dan hitungan, bukan isi baris.
- [ ] Tidak ada `eval`, `new Function`, atau `dangerouslySetInnerHTML` dengan data pengguna.

**Asset protocol, window, navigasi**
- [ ] `app.security.assetProtocol.enable: false` dan `scope: []` (default). Untuk preview gambar, lebih baik command Rust mengembalikan byte/base64 terbatas atau custom protocol dengan mapping path ketat.
- [ ] Jika asset protocol benar-benar diaktifkan: scope hanya folder temp/app tertentu (bukan `$HOME/**`, `$DOWNLOAD/**`), dan ingat dokumentasi Tauri menyatakan scope tidak membatasi `<audio>/<video>` di Linux.
- [ ] Blokir navigasi window utama ke origin eksternal via handler navigasi (`on_navigation`/config); buka tautan eksternal hanya lewat allowlist `opener` (jika dipakai) atau command `open_documentation()` dengan URL hard-coded.
- [ ] Blokir pembuatan window baru dari konten (`window.open`, target `_blank`) atau arahkan ke handler aman.
- [ ] Jangan gunakan `WebviewUrl::External`/remote URL untuk window aplikasi; jangan aktifkan remote domain IPC.

**Filesystem & dialog**
- [ ] Plugin dialog untuk memilih folder output/file input; plugin fs (jika dipakai) hanya diberi scope ke path yang dipilih pengguna, bukan seluruh disk.
- [ ] Tulis output lewat Rust (bukan plugin fs dari frontend) agar sanitasi nama, atomic write, dan batas ukuran diterapkan.
- [ ] Tidak ada command "baca/tulis file arbitrer" yang dapat dipanggil frontend dengan path bebas.

**Updater & single-instance**
- [ ] Updater hanya via HTTPS; `createUpdaterArtifacts: true`; `pubkey` terisi; **tidak** memakai `dangerousInsecureTransportProtocol`.
- [ ] `TAURI_SIGNING_PRIVATE_KEY` dan password hanya di secret environment CI dengan required reviewer; tidak ada di repo/frontend/log/artifact.
- [ ] Signature updater diverifikasi otomatis oleh plugin; jangan mematikan verifikasi.
- [ ] Default menolak downgrade; jangan mengisi `version_comparator` longgar; hanya izinkan rollback eksplisit bila punya prosedur.
- [ ] Satu instance: plugin `single-instance` didaftarkan paling awal; callback memperlakukan argv/cwd instance kedua sebagai **tidak tepercaya** (hanya fokus window, atau buka file lewat validasi ketat + konfirmasi).
- [ ] Update check manual-by-default atau bisa dimatikan; jelaskan di privacy policy.

**Build & supply chain**
- [ ] `Cargo.lock` dan `package-lock.json` di-commit; build rilis memakai `cargo --locked` dan `npm ci` (dengan `ignore-scripts` bila kompatibel).
- [ ] Toolchain Rust di-pin (`rust-toolchain.toml`); versi Tauri/plugin di-pin; hindari alpha/pre-release di rilis.
- [ ] Tidak ada secret yang di-inline ke frontend (`import.meta.env.VITE_*`), source map tidak memuat kode server; jangan publikasi PDB/symbol kecuali perlu.
- [ ] `cargo audit`, `cargo deny`, `npm audit`, CodeQL, dan review `.github/` + build script berjalan di CI.
- [ ] Build rilis dilakukan di runner bersih/terkurung; signing dan attestation terjadi setelah build final, dan artefak direproduksi/diverifikasi checksum-nya.

### 3.3 Contoh konfigurasi CSP & capability

`src-tauri/tauri.conf.json` (fragmen ilustratif; sesuaikan dependency UI):

```jsonc
{
  "app": {
    "withGlobalTauri": false,
    "security": {
      "csp": {
        "default-src": "'self'",
        "script-src": "'self'",
        "style-src": "'self'",
        "img-src": "'self' data:",
        "font-src": "'self'",
        "connect-src": "ipc: http://ipc.localhost",
        "object-src": "'none'",
        "base-uri": "'none'",
        "form-action": "'none'",
        "frame-ancestors": "'none'"
      },
      "devtools": false,
      "freezePrototype": true,
      "assetProtocol": { "enable": false, "scope": [] },
      "capabilities": ["main"]
    }
  }
}
```

Catatan: banyak UI library menyuntikkan `<style>` saat runtime; jika `style-src 'self'` memblokirnya, jangan langsung memakai `dangerousDisableAssetCspModification`. Lebih baik kompilasi CSS di build, atau (dengan risiko lebih besar) izinkan `'unsafe-inline'` khusus `style-src` — Tauri tetap menambahkan nonce/hash untuk script. Jangan pernah melonggarkan `script-src`.

`src-tauri/capabilities/main.json` (fragmen):

```jsonc
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "main",
  "description": "Izin minimum window utama",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "dialog:allow-open",
    "dialog:allow-save",
    "updater:default"
  ]
}
```

`updater:default` mencakup check/download/install. Jika update check tidak perlu di setiap window, jangan berikan ke window lain. Untuk `opener`, tambahkan scope URL yang diizinkan (mis. hanya dokumentasi proyek), jangan `opener:default` tanpa allowlist.

### 3.4 Pola command kustom yang aman

- **Pola handle:** `import_template()` mengembalikan `TemplateId(String)`; `import_dataset()` mengembalikan `DatasetId`; `plan_batch(template_id, dataset_id, mapping)` memvalidasi ID dan mapping lalu mengembalikan `BatchPlan`; `start_batch(plan_id)` memulai; `cancel_batch(job_id)`; `preview(template_id, row_index)` mengembalikan PNG kecil.
- **Validasi:** tetapkan batas panjang string (mis. 128 karakter untuk nama field), batas jumlah pasangan mapping, validasi enum alignment/font/format; jangan percaya `estimate` dari frontend — hitung ulang di Rust.
- **Error:** kembalikan kode error terstruktur (`LimitExceeded`, `InvalidFormat`, `UnsafePath`, `DiskFull`) tanpa membocorkan detail internal/stack; UI menerjemahkan ke pesan pengguna.
- **Status file:** frontend tidak memiliki akses fs; status file yang sudah ditulis dikembalikan sebagai daftar relatif terhadap folder output atau ID, bukan path absolut yang bisa dipakai untuk akses lain.
- **Isolation pattern:** `brownfield` cukup bila window hanya memuat konten lokal yang Anda kontrol dan CSP ketat. Isolation pattern berguna bila Anda terpaksa memuat konten pihak ketiga/rich text di iframe; ia menambah lapisan validasi IPC, tetapi tidak menggantikan validasi argumen di Rust.

### 3.5 Updater, kunci, dan rotasi

- Konfigurasi plugin (fragmen):

```jsonc
{
  "bundle": { "createUpdaterArtifacts": true },
  "plugins": {
    "updater": {
      "pubkey": "ISI_PUBLIC_KEY_DARI_TAURI_SIGNER_GENERATE",
      "endpoints": [
        "https://github.com/OWNER/REPO/releases/latest/download/latest.json"
      ]
    }
  }
}
```

- **Dua kunci berbeda:** (1) kunci minisign untuk updater Tauri (sig `.sig`), (2) sertifikat Authenticode untuk installer/exe. Keduanya harus diamankan, tetapi fungsi dan formatnya berbeda. Jangan berharap Authenticode menggantikan signature updater, atau sebaliknya.
- **Penyimpanan kunci updater:** generate dengan `tauri signer generate`; simpan private key + password di secret environment GitHub (`release`), bukan repository; backup offline terenkripsi di dua lokasi; rotasi bila ada indikasi bocor atau pergantian maintainer.
- **Rotasi:** rilis versi yang sudah memuat public key baru (dan masih menerima key lama) sebelum mulai menandatangani update dengan key baru; dokumentasi Tauri menyebut public key dapat diatur runtime lewat updater builder untuk rotasi. Rencanakan urutan ini sebelum dibutuhkan.
- **Kehilangan kunci:** pengguna versi lama tidak bisa memverifikasi update baru; satu-satunya jalur adalah rilis manual yang ditandatangani kunci lama atau instruksi instalasi ulang. Catat prosedur darurat ini.
- **Urutan signing vs signature updater:** jika installer/exe diubah setelah signature updater dihitung (mis. Authenticode signing di luar proses build), signature updater tidak lagi cocok. Pastikan Authenticode signing terjadi sebelum file final di-hash/ditandatangani updater (mis. integrasikan lewat `bundle.windows.signCommand` atau proses SignPath yang menghasilkan artefak final sebelum `createUpdaterArtifacts`/`tauri-action` menyelesaikan `.sig`), lalu uji update dari versi lama ke versi baru dengan installer yang sudah ditandatangani.

---

## 4. Privasi, QR verification, dan kepatuhan

### 4.1 Klaim "lokal, tanpa telemetry"

Agar klaim ini benar dan dapat diaudit:

| Data | Lokasi | Keluar dari perangkat? | Retensi | Kontrol |
|---|---|---|---|---|
| Data penerima (CSV/XLSX) | Memori + file input pengguna | Tidak | Selama aplikasi buka | Tidak disalin ke app data; tampilan hanya ringkasan |
| Template & aset | Folder pengguna / resource aplikasi | Tidak | Sampai pengguna hapus | Re-encode salinan di folder kerja |
| Output PNG/PDF/ZIP | Folder output pilihan pengguna | Tidak | Sampai pengguna hapus | Nama aman, atomic write |
| File temp | `%TEMP%` app | Tidak | Dihapus setelah job / saat startup | Cleanup guard; retensi singleton |
| Log aplikasi | `%LOCALAPPDATA%` app | Tidak | Mis. 7 hari / rotasi | Redaksi PII; dapat dimatikan/dihapus |
| Daftar file terakhir | App config | Tidak | Sampai dihapus | Bisa dimatikan dan dibersihkan |
| Update check | HTTPS ke GitHub/endpoint | **Ya:** IP, user-agent, versi aplikasi | Sesuai log GitHub | Manual-by-default; dijelaskan di privacy policy |
| Crash report | Tidak ada secara default | Tidak | — | Jika ditambahkan: opt-in, scrub data, DPA |
| QR verification (mode C) | Server milik penerbit | **Ya:** token + metadata verifikasi | Sesuai kebijakan penerbit | Tanpa PII di URL; retensi pendek; enkripsi |

- **Jangan menambahkan analytics/telemetry** (Google Analytics, Sentry, PostHog, updater usage ping) tanpa keputusan sadar, persetujuan, dan pembaruan privacy policy. Untuk aplikasi lokal, ketiadaan telemetry adalah fitur penjualan sekaligus pengurangan risiko kepatuhan.
- **Update check:** Tauri updater menghubungi endpoint HTTPS (default GitHub `latest.json`), yang secara teknis mengirim IP dan user-agent ke GitHub. Jadikan "Cek update" tombol manual secara default, atau sediakan toggle "Cek update otomatis saat mulai" dengan default off dan jelaskan konsekuensinya.
- **Crash handling:** panic hook sendiri yang tidak menulis isi data; nonaktifkan pengiriman WER dump bila memungkinkan; jangan menyertakan output penerima di lampiran log.

### 4.2 UU PDP, PP 33/2026, dan GDPR

**Indonesia**
- **UU No. 27 Tahun 2022 tentang Pelindungan Data Pribadi** disahkan/diundangkan 17 Oktober 2022; Pasal 74 memberi masa penyesuaian 2 tahun (berakhir Oktober 2024). ✅
- **PP No. 33 Tahun 2026** adalah peraturan pelaksana UU PDP. Sumber sekunder menyebut diundangkan sekitar pertengahan 2026 dan **mulai berlaku 16 Januari 2027** (enam bulan setelah diundangkan); sumber lain menyebut "disahkan Agustus 2026". ⚠️ Teks resmi dan tanggal pengundangan perlu diverifikasi di JDIH sebelum dikutip. ✅ untuk keberadaan PP 33/2026.
- Per September 2026, **Badan Perlindungan Data Pribadi belum terbentuk**; pengawasan masih dalam masa transisi. ⚠️ Kondisi ini bisa berubah; pantau.
- **Peran aplikasi lokal:** jika pengembang tidak menerima/mengumpulkan data pribadi (tanpa telemetry/server), pengembang umumnya bukan pengendali data untuk data yang diproses pengguna. Pengguna (sekolah/kampus/penyelenggara) adalah **Pengendali Data Pribadi**; aplikasi adalah alat lokal yang mereka kendalikan. Jika Anda mengoperasikan server verifikasi QR atau menerima data untuk dukungan, Anda bisa menjadi pengendali/prosesor dan wajib memenuhi kewajiban UU PDP (dasar pemrosesan, hak subjek, keamanan, notifikasi insiden, retensi, transfer lintas negara).
- **Implikasi praktis bagi pengguna:** privacy policy aplikasi harus menjelaskan bahwa data penerima diproses di perangkat pengguna, bukan dikirim ke pengembang; pengguna tetap wajib punya dasar hukum (mis. persetujuan/kewajiban kontrak) untuk memproses data penerima dan memberi tahu penerima bila perlu.

**GDPR (EU/EEA)**
- GDPR (Regulation (EU) 2016/679) berlaku ekstrateritorial bila aplikasi ditawarkan/memantau subjek di EU (Pasal 3). Untuk aplikasi lokal tanpa telemetry, eksposur utama ada pada (a) update check (IP = data pribadi; kepentingan sah keamanan/update atau persetujuan), dan (b) server verifikasi QR bila ada.
- Jika menambah telemetry/crash reporting, perlakukan sebagai pemrosesan data pribadi: dasar hukum, privacy notice, DPA dengan vendor, retensi, transfer internasional, dan dokumentasi kepatuhan.

**Prinsip desain privasi:** data minimization (QR tanpa PII; token acak), purpose limitation (data hanya untuk render), storage limitation (cleanup temp, retensi log pendek), integrity & confidentiality (enkripsi saat istirahat bila server, TLS in transit), accountability (privacy policy, changelog, kontak).

### 4.3 QR verification yang aman

**Ancaman:** pemalsuan (membuat sertifikat palsu + QR palsu), modifikasi (mengubah nama/tanggal tanpa merusak QR), substitusi (QR sertifikat asli ditempel ke dokumen palsu), phishing (QR ke domain mirip), kebocoran PII (NIK/NIM/email terbaca siapa pun), replay (token/ID berurutan mudah ditebak), key leakage (kunci privat ada di aplikasi).

**Tiga model:**

| Model | Cara kerja | Keaslian | Privasi | Kapan dipakai |
|---|---|---|---|---|
| A. Kunci di aplikasi | Aplikasi menandatangani QR dengan private key yang dibundel | **Rendah** — kunci bisa diekstrak dari binary; siapa pun bisa membuat QR "valid" | Baik jika tanpa PII | **Jangan** diklaim sebagai verifikasi keaslian; hanya "checksum internal" |
| B. Kunci penerbit (offline) | Institusi memegang private key (di luar aplikasi); aplikasi menerima/menyimpan public key; QR berisi payload + signature Ed25519 | **Tinggi** bila kunci penerbit aman | Tinggi jika payload tanpa PII | Institusi dengan tata kelola kunci memadai; verifikasi offline |
| C. Token server | QR berisi URL `https://verify.<domain>/v1/<token-acak-128-bit>`; server menampilkan status/record + revocation | **Tinggi** untuk keaslian record di server; bergantung keamanan server/domain | Sedang; server melihat IP/akses; jangan taruh PII di URL | Verifikasi publik untuk umum; butuh server, biaya, DPA, keamanan web |

**Rekomendasi:** rilis v1 dengan **mode B** (offline, kunci penerbit) atau **mode C** (token acak + server), bukan mode A untuk klaim keaslian. Jika pengguna tidak mampu mengelola kunci, mode C lebih realistis.

**Spesifikasi payload (mode B) yang disarankan:**
- Format ringkas: `cfv1.<kid>.<base64url(payload)>.<base64url(sig)>`; `payload` = CBOR deterministik atau JSON kanonik dengan urutan field tetap; `sig` = Ed25519 (RFC 8032, 64 byte) atas `b"cfv1\0" || kid || 0x00 || payload_canonical`.
- Field minimum: `v` (versi), `iss` (ID penerbit, bukan nama bebas), `cid` (ID sertifikat acak, bukan berurutan), `iat` (tanggal terbit), `tpl` (hash SHA-256 template/versi layout). Data penerima **tidak** dimasukkan; verifikasi keaslian nama dilakukan dengan mencocokkan dokumen fisik/digital dan record penerbit.
- `kid` (key ID) memungkinkan rotasi kunci: verifier menyimpan beberapa public key (lama + baru) dan menolak `kid` tak dikenal atau `v` tak dikenal. Jangan menerima `alg` dari payload; algoritma di-hard-code.
- Ukuran: jaga payload tetap kecil (<300–500 byte) agar QR tetap terbaca; mode B cocok untuk QR offline; mode C cukup berisi URL pendek.
- Tanda tangan bukan enkripsi: payload terbaca siapa pun; jangan masukkan PII.

**Mode C (server) — kontrol web:**
- Token acak kriptografis minimal 128-bit (26 karakter base64url) untuk menghindari enumerasi; jangan memakai ID berurutan atau hash dari NIK/email tanpa secret.
- HTTPS wajib, HSTS, cookie aman bila ada; halaman verifikasi read-only; escaping ketat (XSS), CSP ketat, tanpa script pihak ketiga/analytics; `noindex`; tanpa open redirect; rate limiting per IP/token; log minimal dan retensi pendek; penghapusan record saat pencabutan (revocation).
- URL menampilkan record status (valid/dicabut, penerbit, tanggal, nama yang ditampilkan) — nama di halaman adalah PII; pastikan ada dasar hukum dan pemberitahuan; alternatifnya hanya menampilkan status valid untuk ID sertifikat tanpa nama.
- Domain verifikasi harus milik penerbit dan dilindungi (registrar lock, 2FA, DNSSEC bila memungkinkan); aplikasi tidak boleh membuka host lain dari QR — atau tampilkan host secara jelas dan minta konfirmasi.
- Label yang jujur: mode B/C memverifikasi "record yang ditandatangani/dicatat penerbit X", bukan kebenaran isi sertifikat atau kompetensi penerima. Tampilkan penerbit dan status pencabutan.

**Operasional kunci (mode B):** private key di hardware/HSM atau minimal file terenkripsi di mesin penerbit, bukan di aplikasi; backup; prosedur rotasi (rilis public key baru lebih dulu, lalu mulai tanda tangan dengan `kid` baru); pencabutan kunci bila bocor (verifier menolak `kid` lama); dokumentasi untuk institusi.

### 4.4 Logging, error, dan retensi

- Gunakan `tracing`/log terstruktur dengan level; **jangan** log isi baris/nama/email/NIK, path lengkap yang memuat nama, atau payload QR. Log ID yang di-hash/rotasi.
- Default retensi log pendek (mis. 7 hari atau per sesi), rotasi ukuran; sediakan "Buka folder log" dan "Hapus log" di UI; jelaskan di privacy policy.
- Jangan mengirim crash report otomatis. Jika kelak menambahkan, default off (opt-in), scrub PII secara agresif, jelaskan vendor/negara tujuan, dan buat DPA.
- File temp dihapus saat job selesai, cancel, error, dan saat startup berikutnya (pemulihan crash). Uji dengan mematikan aplikasi paksa saat render.

---

## 5. Pengujian dan keamanan rantai pasok

### 5.1 Lapisan pengujian

| Lapisan | Alat | Fokus |
|---|---|---|
| Format & lint | `cargo fmt --check`, `cargo clippy -- -D warnings`, ESLint/tsc | Kualitas, pola berbahaya |
| Unit test | `cargo test`, Vitest | Sanitasi nama, escaping CSV, budget, signature verify, mapping data |
| Property test | `proptest` | Nama file selalu aman & unik; parser CSV/ZIP tidak panik; round-trip QR; batas ukuran |
| Fuzz | `cargo-fuzz` (libFuzzer, nightly) | Decoder gambar, wrapper PDF, parser XLSX/CSV, ZIP, filename, payload QR, IPC JSON |
| Integrasi | Rust integration test + fixture | Batch 10.000 baris, disk penuh simulasi, cancel, error per baris, update end-to-end |
| E2E/UI | WebDriver (`tauri-driver`) atau Playwright untuk frontend web; uji manual di VM Windows bersih | Alur pengguna, dialog, installer, uninstall, upgrade dari versi lama |
| Keamanan statik | CodeQL (Rust), `cargo audit`, `cargo deny`, `npm audit`, OSV-Scanner, secret scanning | CVE dependency, lisensi, kebocoran secret |
| Supply chain | OpenSSF Scorecard, Dependabot/Renovate, `zizmor`/`actionlint` | Workflow & repo posture |
| Dinamis (opsional) | ASAN/TSAN di CI Linux untuk Rust, sandbox/VM untuk PDF | Memory error FFI (pdfium tidak bisa di-ASAN-kan penuh tanpa build khusus) |

### 5.2 Fuzzing dan property testing

Target `cargo-fuzz` yang disarankan (buat di direktori `fuzz/`, nightly, tidak dijalankan di setiap PR):

1. `fuzz_image_decode`: masukan byte + format PNG/JPEG; panggil decode dengan `Limits` yang sama seperti produksi; assert tidak panik, tidak melebihi dimensi/`max_alloc`, error bersih.
2. `fuzz_pdf_worker`: masukan PDF; hanya jika fitur PDF aktif. Karena PDFium C/C++ tidak ikut sanitizer Rust dengan mudah, fuzz batas wrapper (jumlah halaman, ukuran bitmap, timeout, protokol IPC) dan jalankan file temuan terhadap worker terisolasi. Untuk parser-nya, andalkan fuzzing Chromium + corpus regression.
3. `fuzz_xlsx_csv`: masukan workbook/CSV dengan batas produksi; assert `calamine`/`csv` tidak panik (panic = bug yang harus ditangani), batas baris/sel dihormati, waktu/ memori wajar.
4. `fuzz_zip`: arsip dengan nama aneh, symlink, ukuran header bohong; assert validator menolak sebelum ekstraksi dan tidak menulis di luar temp.
5. `fuzz_filename`: string UTF-8 acak/terarah; assert `sanitize` menghasilkan komponen valid, tidak reserved, tidak kosong, panjang ≤ batas, dan `join(base).starts_with(base)`.
6. `fuzz_qr_payload`: parser payload `cfv1`; assert tidak panik, menolak versi/`kid`/base64 salah, verifikasi tanda tangan ketat (tidak menerima trailing bytes).
7. `fuzz_ipc_json`: deserialisasi argumen command; assert validasi panjang/range.

Properti `proptest` yang penting:
- Untuk semua string `s`: `sanitize_filename(s)` tidak mengandung `<>:"/\|?*`, karakter kontrol, tidak berakhir titik/spasi, bukan nama reserved (termasuk dengan ekstensi), dan `Path::new(base).join(hasil).starts_with(base)`.
- Untuk semua daftar field: `csv_escape` tidak pernah menghasilkan sel yang diawali `= + - @` tanpa prefix tab (mode aman) dan round-trip dengan parser CSV.
- Untuk semua pasangan kunci/pesan: `verify(sign(pesan, sk), pk)` benar; perubahan satu bit pada pesan/signature ditolak.
- Untuk semua ukuran melebihi budget: perencanaan batch menolak sebelum render (tidak ada alokasi besar).

Praktik fuzz: simpan corpus hasil temuan sebagai regression test; jalankan fuzz terjadwal (mis. nightly 30–60 menit per target) atau minimal sebelum rilis; triage crash dengan prioritas. Jika proyek memenuhi syarat, ajukan ke OSS-Fuzz agar fuzzing berkelanjutan dan gratis.

### 5.3 Alat CI dan kebijakan dependency

| Kebutuhan | Alat / versi per 30 Des 2026 | Catatan |
|---|---|---|
| Advisory Rust | `cargo audit` (RustSec), `cargo deny check advisories` | Jadwalkan harian (CVE baru muncul kapan saja) |
| Kebijakan lisensi/ban/source | `cargo deny` | Lihat contoh `deny.toml` di bawah |
| Review dependency (opsional) | `cargo vet` | Berguna untuk tim kecil yang ingin audit ringan |
| SBOM | `cargo cyclonedx`, `cyclonedx-npm`, `syft` | Lampirkan SBOM di rilis + attestation |
| Fuzz | `cargo fuzz` (nightly) | Corpus di repo/CI cache |
| Property test | `proptest` | Jalan di PR |
| Code scanning | CodeQL (Rust GA 14 Okt 2025) | Default setup atau advanced workflow; `security-extended` bila tersedia |
| Update dependency | Dependabot / Renovate | Group update; prioritaskan security patch |
| Analisis workflow | `actionlint`, `zizmor` | Deteksi permission longgar, interpolasi berbahaya |
| Secret scanning | GitHub secret scanning + push protection, `gitleaks` | Aktifkan di repo/org |
| SBOM/scorecard | OpenSSF Scorecard action 2.6.0 (19 Nov 2026) | `publish_results: true` butuh `id-token: write`; hasil ke code scanning |
| Attestation | `actions/attest@v4` (v4.2.x) | Menggantikan `attest-build-provenance` v4 (wrapper); generate provenance SLSA |
| Rilis Tauri | `tauri-apps/tauri-action` action v1.0.1 (17 Des 2026) | Draft release; perhatikan `latest.json` + immutable release |

Contoh `deny.toml` (sesuaikan setelah `cargo deny check`):

```toml
[advisories]
version = 2
yanked = "deny"
ignore = []

[licenses]
version = 2
confidence-threshold = 0.93
allow = [
  "MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception",
  "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "BSL-1.0",
  "Unicode-3.0", "Unlicense", "CC0-1.0", "MPL-2.0"
]

[bans]
multiple-versions = "warn"
wildcards = "deny"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]
```

Catatan: `MPL-2.0` dalam allowlist hanya boleh jika kebijakan lisensi proyek memang mengizinkan kewajiban file-level copyleft; untuk proyek dual MIT/Apache yang ingin sederhana, hapus dari allowlist sampai ada review. `printpdf` berlisensi `MIT AND BSD-3-Clause`, `csv` `Unlicense/MIT` — keduanya lolos.

**npm:** commit `package-lock.json`; gunakan `npm ci`; pertimbangkan `ignore-scripts=true` di `.npmrc` atau `npm ci --ignore-scripts` (uji apakah esbuild/Vite masih berfungsi; jika tidak, allowlist hanya paket yang perlu script); review penambahan dependency baru (banyak paket kecil = risiko typo-squatting); `npm audit --omit=dev`; jangan `npm install` tanpa lock di CI.

### 5.4 Pemantauan pasca-rilis

- Jalankan `cargo audit`/OSV-Scanner harian; review GitHub Dependabot alerts mingguan; berlangganan advisory Chromium/PDFium (karena `pdfium-binaries` mengikuti Chromium) dan RustSec.
- Review PR dari fork dengan hati-hati; workflow `pull_request` tidak diberi secret; jangan `pull_request_target` dengan checkout kode PR.
- Audit akses organisasi GitHub (MFA wajib, sedikit owner, deploy key terbatas); review log environment `release`.
- Setelah rilis: cek `gh attestation verify` dan `gh release verify` untuk artefak yang dipublikasikan; simpan checksum di tempat terpisah (website) sebagai pembanding.

---

## 6. Lisensi dan kekayaan intelektual

### 6.1 Perbandingan lisensi untuk inti aplikasi

| Aspek | MIT | Apache-2.0 | Dual `MIT OR Apache-2.0` | GPL-3.0 | AGPL-3.0 |
|---|---|---|---|---|---|
| Jenis | Permissive | Permissive + patent | Pilihan penerima | Copyleft kuat | Copyleft jaringan |
| Patent grant | Tidak eksplisit | Ya (dengan termination/retaliation) | Penerima bisa pilih Apache untuk patent grant | Melalui GPLv3 (dari kontributor) | Melalui AGPL |
| Kewajiban distribusi | Copyright + teks lisensi | Teks lisensi + `NOTICE` bila ada + perubahan ditandai | Tergantung lisensi yang dipilih | Sertakan source code seluruh karya berlisensi GPL + cara build | Sama + trigger saat pengguna memakai lewat jaringan |
| Pemakaian komersial/tertutup | Bebas | Bebas | Bebas | Harus GPL untuk karya turunan | Harus AGPL; bisnis yang tidak mau membuka source menghindar |
| Kompatibilitas dengan GPLv2-only | Ya | **Tidak** (GPLv2-only) | Bisa pilih MIT | — | — |
| Kompatibilitas GPLv3 | Ya | Ya | Ya | — | — |
| Adopsi di ekosistem Rust | Tinggi | Tinggi | **Standar de facto** (rustc, Cargo, banyak crate) | Rendah untuk aplikasi desktop | Sangat rendah; dihindari perusahaan |
| Risiko untuk proyek | Sangat rendah | Rendah (jelaskan `NOTICE`, patent termination) | Rendah | Tinggi untuk adopsi & kontribusi korporat | Sangat tinggi untuk adopsi tertutup |
| Kecocokan dengan SignPath Foundation | Ya | Ya | Ya (keduanya OSI) | Ya, tetapi adopsi turun | Ya, tetapi adopsi turun |

Catatan:
- **Dual bukan berarti dua kewajiban**: `MIT OR Apache-2.0` berarti penerima memilih salah satu. Umumnya proyek menulis di README: "Dilisensikan di bawah MIT atau Apache-2.0, pilih salah satu." Kontribusi masuk di bawah ketentuan yang sama (mis. "inbound = outbound" di CONTRIBUTING).
- **Mengapa bukan MIT saja:** MIT lebih pendek dan universal, tetapi tidak punya patent grant. Apache-2.0 memberi perlindungan patent retaliation dan kejelasan kontribusi. Kombinasi keduanya memberi fleksibilitas maksimum.
- **Mengapa bukan GPL/AGPL:** CertiForge adalah alat yang wajar dipakai sekolah/UMKM/komersial dan mungkin dibundel di paket organisasi. GPL/AGPL menambah friksi hukum dan administratif tanpa menambah keamanan teknis. (GPL tetap sah dan OSI-approved; pilihan ini soal strategi distribusi.)
- **MPL-2.0** (file-level copyleft): boleh dipakai sebagai dependency, tetapi jika Anda memodifikasi file ber-MPL wajib membagi file itu; biner yang disertakan harus mencantumkan source. Jaga agar tidak menjadi dependency default bila ingin sederhana; jika muncul transitive, cek dengan `cargo deny`.
- **LGPL-2.1/3.0**: copyleft pada library; menautkan secara dinamis umumnya boleh dari aplikasi non-LGPL dengan syarat relink dan sertakan notice. Hindari menautkan statis tanpa konsultasi.

Sumber: [GNU license list](https://www.gnu.org/licenses/license-list.en.html), [Apache GPL compatibility](https://www.apache.org/licenses/GPL-compatibility.html), [Choose a License](https://choosealicense.com/).

### 6.2 Rekomendasi lisensi untuk CertiForge

**Rekomendasi: `MIT OR Apache-2.0`** untuk seluruh kode aplikasi, frontend, dan skrip, dengan aset template berlisensi terpisah (lihat §6.6).

Implementasi:
1. `Cargo.toml` workspace: `license = "MIT OR Apache-2.0"`; `package.json`: `"license": "MIT OR Apache-2.0"` (field SPDX untuk npm memakai `(MIT OR Apache-2.0)` bila perlu; cek validitas dengan `validate-npm-package-license`).
2. File `LICENSE-MIT` (teks MIT + tahun + nama pemegang hak) dan `LICENSE-APACHE` (teks Apache-2.0 lengkap; jangan singkat).
3. `README.md` bagian License: "Licensed under either of Apache License, Version 2.0 or MIT license at your option", dengan tautan ke kedua file; cantumkan "Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions."
4. `NOTICE` (wajib bila mendistribusikan komponen Apache-2.0 yang memiliki NOTICE; `tauri` sendiri dilisensikan Apache-2.0 OR MIT, dan PDFium membawa Apache-2.0) — lihat isi di §6.3.
5. `THIRD_PARTY_LICENSES.md` atau `licenses/` berisi teks lengkap lisensi komponen biner (PDFium, komponen di dalamnya, font OFL, Rust crates yang dipakai, npm produksi). Hasilkan otomatis (`cargo about`, `cargo-deny`, `cargo-cyclonedx`/`syft` + template) dan periksa di CI agar tidak basi.
6. Header SPDX singkat di file sumber utama (opsional tetapi membantu audit): `// SPDX-License-Identifier: MIT OR Apache-2.0`.
7. Kontribusi: DCO (`Signed-off-by`, lihat [developercertificate.org](https://developercertificate.org/)) atau CLA ringan. **Ingat:** SignPath Foundation mensyaratkan lisensi OSI tanpa *commercial dual-licensing*; mempertahankan MIT/Apache dan hanya menerima kontribusi di bawah lisensi yang sama adalah jalur paling aman. Jika ingin bisnis dual-licensing komersial (open-core), Anda keluar dari syarat SignPath dan harus memakai CLA sejak kontribusi pertama.
8. Kontribusi aset: contributor harus menyatakan aset buatan sendiri dan setuju aset dilisensikan CC0-1.0 (atau CC-BY-4.0 dengan atribusi) — jangan menerima aset tanpa kejelasan lisensi.

### 6.3 Lisensi dependency (snapshot 30 Des 2026)

Versi dan lisensi dari metadata crates.io/npm per 30 Des 2026; verifikasi ulang sebelum rilis.

**Rust (runtime):**

| Crate | Versi dicek | Lisensi | Catatan |
|---|---|---|---|
| `tauri` | 2.13.1 | Apache-2.0 OR MIT | Standar proyek Tauri |
| `tauri-build` | 2.8.1 | Apache-2.0 OR MIT | Build script |
| `tauri-plugin-updater` | 2.14.1 | Apache-2.0 OR MIT | Signature minisign |
| `tauri-plugin-single-instance` | 2.5.5 | Apache-2.0 OR MIT | |
| `tauri-plugin-dialog` | 2.9.0 | Apache-2.0 OR MIT | |
| `tauri-plugin-fs` | 2.8.0 | Apache-2.0 OR MIT | Jangan beri scope luas |
| `tauri-plugin-shell` | 2.6.0 | Apache-2.0 OR MIT | Hindari bila tidak perlu |
| `tauri-plugin-opener` | 2.7.3 | Apache-2.0 OR MIT | Butuh allowlist URL |
| `tauri-plugin-window-state` | 2.5.1 | Apache-2.0 OR MIT | |
| `pdfium-render` | 0.9.8 | MIT OR Apache-2.0 | Wrapper; biner PDFium terpisah (BSD-3 + Apache-2.0 + third-party) |
| `image` | 0.25.10 | MIT OR Apache-2.0 | |
| `csv` | 1.4.0 | Unlicense OR MIT | |
| `calamine` | 0.41.0 | MIT | **Wajib ≥ 0.41.0** (lihat §2.2.3) |
| `zip` | 9.10.1 | MIT | Jangan `extract()` |
| `printpdf` | 0.14.0 | MIT AND BSD-3-Clause | Teks kedua lisensi disertakan |
| `lopdf` | 0.48.0 | MIT | |
| `krilla` | 0.8.2 | MIT OR Apache-2.0 | |
| `qrcode` | 0.15.0 | MIT OR Apache-2.0 | |
| `rust_xlsxwriter` | 0.107.0 | MIT OR Apache-2.0 | |
| `ed25519-dalek` | 3.0.0 | BSD-3-Clause | |
| `sha2` | 0.11.3 | MIT OR Apache-2.0 | |
| `base64` | 0.23.1 | MIT OR Apache-2.0 | |
| `serde`, `serde_json` | 1.0.230 / 1.0.157 | MIT OR Apache-2.0 | |
| `thiserror`, `anyhow` | 2.0.27 / 1.0.105 | MIT OR Apache-2.0 | |
| `keyring` | 4.2.0 | MIT OR Apache-2.0 | Simpan kunci di OS credential store |
| `zeroize`, `secrecy` | 1.9.2 / 0.10.3 | MIT OR Apache-2.0 | |
| `tokio` | 1.55.1 | MIT | |
| `rfd` | 0.18.0 | MIT | |
| `tracing` | 0.1.45 | MIT | |

**npm (frontend/build):**

| Paket | Versi dicek | Lisensi |
|---|---|---|
| `@tauri-apps/api` | 2.13.0 | Apache-2.0 OR MIT |
| `@tauri-apps/cli` | 2.13.1 | Apache-2.0 OR MIT |
| `@tauri-apps/plugin-updater` | 2.14.1 | MIT OR Apache-2.0 |
| `react` | 19.3.1 | MIT |
| `vite` | 8.4.6 | MIT |
| `typescript` | 7.1.2 | Apache-2.0 |
| `vitest` | 5.1.2 | MIT |
| `@playwright/test` | 1.66.1 | Apache-2.0 |

**Komponen biner (PDFium):** PDFium sendiri BSD-3-Clause; arsip `bblanchon/pdfium-binaries` diklaim membawa `LICENSE` yang memuat BSD-3-Clause **dan** Apache-2.0 (pihak ketiga; teks `LICENSE` mentah yang diambil 30 Des 2026 tampak sebagai teks BSD-3-Clause tanpa kata "Apache" di dalamnya — lihat §10). Terlepas dari itu, biner PDFium menautkan komponen pihak ketiga (Abseil Apache-2.0, AGG, ICU, FreeType, libjpeg-turbo, OpenJPEG, libpng, libtiff, lcms, zlib, dll.). **Ambil folder `licenses/` dari arsip pdfium-binaries yang dipakai dan sertakan di `THIRD_PARTY_LICENSES`**; `cargo deny` tidak melihat lisensi biner ini.

Contoh `NOTICE` minimal (sesuaikan dengan hasil generate):
```text
CertiForge (nama sementara)
Copyright 2026 <Nama Pemegang Hak>

Produk ini mencakup perangkat lunak yang dikembangkan oleh pihak ketiga,
termasuk PDFium (BSD-3-Clause; komponen pihak ketiga termasuk Apache-2.0,
Abseil, FreeType, libpng, libjpeg-turbo, OpenJPEG, zlib), Tauri
(Apache-2.0 OR MIT), dan komponen Rust/npm lain yang tercantum di
THIRD_PARTY_LICENSES.md. Teks lisensi lengkap tersedia di folder licenses/.
```

### 6.4 Kompatibilitas: AGPL (MuPDF), BSD (PDFium), MPL, LGPL

| Komponen | Lisensi | Kompatibel dengan `MIT OR Apache-2.0`? | Kewajiban / risiko |
|---|---|---|---|
| **MuPDF** | AGPL-3.0 atau komersial (Artifex) | **Tidak** (untuk distribusi tertutup); AGPL mewajibkan source seluruh karya gabungan | Jika tetap dipakai: seluruh aplikasi jadi AGPL-3.0 dan source wajib tersedia, atau beli lisensi komersial. AGPL juga memicu kewajiban bila pengguna berinteraksi lewat jaringan (relevan jika ada server verifikasi). MuPDF punya CVE rutin; lihat [mupdf.com/releases/cve](https://mupdf.com/releases/cve) |
| **PDFium** | BSD-3-Clause (+ Apache-2.0 & third-party) | **Ya** | Sertakan copyright + teks lisensi + lisensi third-party; jangan memakai nama proyek untuk promosi. Biner dipakai "as is" tanpa jaminan; patch CVE tetap tanggung jawab Anda |
| **Freetype** (di dalam PDFium) | FTL / GPLv2 (pilih FTL) | Ya (FTL) | Sertakan teks FTL |
| **Komponen MPL-2.0** | MPL-2.0 | Ya sebagai dependency | Copyleft file-level; modifikasi file MPL harus dibagikan; jaga source |
| **Komponen LGPL** | LGPL-2.1/3.0 | Ya jika dinamis | Wajib sumber library + mekanisme relink; hindari link statis |
| **Komponen GPL** | GPL-2.0/3.0 | **Tidak** (kecuali Anda merilis aplikasi di bawah GPL) | Tolak lewat `cargo deny` |
| **Font OFL-1.1** | SIL OFL 1.1 | Ya, terpisah dari lisensi kode | Sertakan copyright + teks OFL; jangan jual font sebagai font; Modified Version tidak boleh pakai Reserved Font Name; dokumen hasil tidak terkena OFL |
| **Template/aset** | CC0-1.0 / CC-BY-4.0 / milik sendiri | Ya | Jangan pakai CC-BY-NC/ND untuk aset yang dibundel; jangan pakai logo/merek pihak ketiga tanpa izin |

Kesimpulan kompatibilitas: **hindari MuPDF** dan cukup pakai PDFium (opsional, terisolasi) untuk membaca template PDF; gunakan generator Rust murni untuk membuat PDF (§2.2.2).

### 6.5 Font: Inter dan Plus Jakarta Sans (OFL-1.1)

- **Plus Jakarta Sans** — dirilis di bawah SIL Open Font License 1.1 oleh Tokotype (Gumpita Rahayu), sumber [github.com/tokotype/PlusJakartaSans](https://github.com/tokotype/PlusJakartaSans). Populer untuk identitas Indonesia. ✅
- **Inter** — dirilis di bawah SIL Open Font License 1.1 ([github.com/rsms/inter](https://github.com/rsms/inter)); teks lisensi mentah belum diambil ulang dalam riset ini, tetapi lisensi OFL-1.1 tercantum di repo resminya. ⚠️
- Kewajiban praktis OFL 1.1 ([teks resmi](https://openfontlicense.org/open-font-license-official-text), [FAQ](https://openfontlicense.org/ofl-faq)):
  1. Sertakan copyright notice dan teks OFL di distribusi (mis. `licenses/fonts/OFL-PlusJakartaSans.txt`, `OFL-Inter.txt`), plus `CREDITS.md` yang menyebut nama font dan pembuatnya.
  2. Font boleh dibundel, di-embed di dokumen, dan dijual bersama software; tidak boleh dijual sebagai font tersendiri.
  3. Jika Anda memodifikasi font (subset, rename, perbaikan), karya turunan tidak boleh memakai Reserved Font Name (jika ada) dan tetap OFL; lebih aman **jangan modifikasi file font** — subset saat render di memori tidak dihitung distribusi font baru, tetapi dokumentasikan bila memakai subsetting yang didistribusikan.
  4. Dokumen/sertifikat yang dihasilkan memakai font tidak terkena OFL (output pengguna adalah milik pengguna).
  5. Jangan melisensikan ulang font di bawah MIT/Apache; OFL tetap berlaku untuk file font.
- Alternatif: **bundel satu font default** (Plus Jakarta Sans untuk nuansa Indonesia, atau Inter untuk netral) untuk menghemat ukuran; biarkan pengguna memuat font sendiri dengan peringatan lisensi. Jangan pernah mengunduh font dari internet saat runtime.
- Font sistem (Arial, Segoe UI, Times New Roman, Calibri) tidak boleh dibundel; gunakan hanya saat runtime di mesin pengguna bila memang mau, dan jangan mendistribusikan file fontnya.

### 6.6 Aset template

- **Aset bawaan repo** (hanya contoh kosong/netral tanpa PII): buat sendiri; lisensi `CC0-1.0` (paling sederhana) atau `CC-BY-4.0` bila ingin atribusi. Cantumkan di `ASSET_LICENSES.md`: nama file, pembuat, sumber, lisensi, tanggal, dan bukti izin bila pihak ketiga.
- **Jangan** membundel: logo sekolah/universitas/perusahaan, maskot, foto wajah, template berlisensi NC/ND, artwork dari internet tanpa izin, screenshot produk lain. Logo dan merek adalah hak pihak lain walaupun file gambar "gratis diunduh".
- Template yang dibuat pengguna adalah milik pengguna; jangan mengklaim lisensi atasnya. Jangan menyertakan "template gallery" daring tanpa proses izin yang jelas.
- Font dan ikon: ikon (mis. Lucide, MIT/ISC) dan font wajib masuk `THIRD_PARTY_LICENSES`.

### 6.7 Nama "CertiForge": hasil pengecekan dan rekomendasi

**Pengecekan read-only per 30 Des 2026 (tidak ada pendaftaran yang dilakukan):**

| Sumber | Hasil |
|---|---|
| GitHub repo search `certiforge` | **20 repo** cocok. Contoh relevan: `Not-Buddy/certiforge` — generator sertifikat batch Rust dari CSV + PNG (dibuat 4 Jun 2025, update 19 Apr 2026); `samiyamalikkazi/certiforge`; `arjunak18/certiforge-app` (bulk certificate generator offline-first Android/web); `Xeffen07G/CertiForge` (FastAPI/React/Celery); `Tommaso-R-Marena/certiforge`; `sarvessh05/CertiForge` (React/pdf-lib, QR) |
| Produk/website aktif | `certiforge.vercel.app` (Rust + Actix-web); `certiforge.in` (bulk certificate generator online + QR verification); `certiforge.carreiranerd.com.br` (simulados AWS, Nov 2026); `certiforged.com`; posting LinkedIn "CertiForge" (Jun 2025) |
| npm registry | 404 (tidak ada paket bernama persis `certiforge` saat dicek) |
| crates.io | 404 |
| PyPI | 404 |
| DNS | `certiforge.com` punya A record (166.117.53.61, 99.83.224.181 → mengarah ke layanan web/hosting); `certiforge.id`, `.dev`, `.org`, `.io`, `.my.id`, `.co.id` NXDOMAIN; `.app` SERVFAIL (tidak konklusif) |
| RDAP | `certiforge.com` ada respons tetapi gagal diparse oleh alat; `certiforge.id` dan `certiforge.dev` 404. **Bukan bukti domain tersedia atau terdaftar** |

**Analisis:**
- Ada **pemakaian langsung di domain yang sama** (Generator sertifikat batch, Rust, CSV + PNG, QR verification) oleh pihak lain. Walaupun fungsi perangkat lunak tidak dilindungi hak cipta, **nama produk dan merek bisa dilindungi**, dan kebingungan pengguna nyata.
- "CertiForge" adalah merek **deskriptif/lemah** (certificate + forge) sehingga sulit didaftarkan; "forge" juga berkonotasi *memalsukan* ("forge a certificate") — buruk untuk kredibilitas dokumen.
- Hasil 404 di npm/crates/PyPI dan NXDOMAIN **bukan bukti nama bebas secara hukum**; ketiadaan pendaftaran merek belum disurvei (bisa dicari gratis di PDKI [pdki-indonesia.dgip.go.id](https://pdki-indonesia.dgip.go.id) dan [USPTO TESS](https://tmsearch.uspto.gov/)).

**Rekomendasi:** **ganti nama sebelum rilis publik pertama** (dan sebelum memilih application identifier Tauri, publisher code signing, nama repo, domain). Kriteria nama pengganti: (a) tidak deskriptif penuh, (b) mudah dieja/diucapkan, (c) hasil pencarian GitHub/npm/crates/PDKI/USPTO/domain relatif bersih, (d) mudah dicek lisensi/mereknya. Contoh arah (bukan rekomendasi final, wajib dicek ulang): gabungan nama yang tidak lazim, kata non-Inggris, atau nama pendek yang bisa dipatenkan sebagai merek. Lakukan pencarian merek resmi sebelum mengajukan pendaftaran.

**Biaya pendaftaran merek (referensi, per 2026):**
- **Indonesia (DJKI):** menurut halaman biaya DJKI ([dgip.go.id/menu-utama/merek/biaya](https://www.dgip.go.id/menu-utama/merek/biaya), mengacu PP 30/2026 yang berlaku 1 Agu 2026): permohonan **UMK Rp500.000/kelas**, umum **Rp2.800.000/kelas**; perpanjangan UMK Rp1.000.000 (telat Rp2.000.000), umum Rp3.500.000 (telat Rp7.000.000); keberatan Rp1.500.000; banding Rp4.500.000; pengalihan Rp1.100.000; perubahan nama/alamat Rp450.000. ⚠️ Cek ulang di PDKI karena tarif dapat berubah. (Belum termasuk biaya konsultan/kuasa hukum.)
- **AS (USPTO):** sejak 18 Jan 2025 base application elektronik **$350/kelas** (menggantikan TEAS Plus/Standard); surcharge $100 informasi kurang, $200 free-form text, $200 tiap 1.000 karakter tambahan; paper $850/kelas; Statement of Use $150/kelas; ekstensi SOU $125 ([ringkasan perubahan](https://www.uspto.gov/trademarks/fees-payment-information/summary-2025-trademark-fee-changes), [fee schedule](https://www.uspto.gov/learning-and-resources/fees-and-payment/uspto-fee-schedule)). ✅

**Bukan nasihat hukum:** untuk penggunaan komersial serius, konsultasikan dengan konsultan merek; pengecekan kelayakan sebelum pendaftaran lebih murah daripada sengketa.

### 6.8 Daftar file repositori yang wajib ada

| File / folder | Fungsi |
|---|---|
| `LICENSE-MIT`, `LICENSE-APACHE` | Teks lisensi lengkap; dirujuk README |
| `NOTICE` | Atribusi komponen Apache-2.0/third-party |
| `THIRD_PARTY_LICENSES.md` + `licenses/` | Teks lisensi dependency Rust/npm/PDFium/font (generated + diperiksa CI) |
| `ASSET_LICENSES.md` | Sumber & lisensi setiap aset gambar/template/ikon/font |
| `README.md` | Ringkasan, fitur, unduhan, build, lisensi, keamanan, privasi, kontribusi, cara verifikasi rilis |
| `CHANGELOG.md` | Riwayat rilis (SemVer; digenerate `git-cliff`/`release-please`) |
| `CONTRIBUTING.md` | Panduan build/test, DCO/CLA, konvensi commit, aturan review keamanan |
| `CODE_OF_CONDUCT.md` | Contributor Covenant **3.0** (rilis 28 Jun 2025, CC BY-SA 4.0) atau 2.1 |
| `SECURITY.md` | Kebijakan kerentanan, versi didukung, kontak, SLA, safe harbor |
| `.well-known/security.txt` (juga disajikan di `https://<domain>/.well-known/security.txt`) | RFC 9116: `Contact`, `Expires`, `Preferred-Languages`, `Canonical`, `Policy` |
| `PRIVACY.md` | Data apa yang diproses, kapan keluar dari perangkat, hak pengguna, kontak |
| `CODEOWNERS` | Review wajib untuk `.github/`, `src-tauri/`, `capabilities/`, `fuzz/` |
| `.github/PULL_REQUEST_TEMPLATE.md`, `.github/ISSUE_TEMPLATE/{bug,feature,security}.yml` | Template; link ke SECURITY.md untuk laporan keamanan |
| `.github/dependabot.yml` | Update cargo, npm, github-actions |
| `.github/workflows/ci.yml`, `audit.yml`, `release.yml`, `scorecard.yml`, `codeql.yml` | Lihat §8 |
| `deny.toml` | Kebijakan advisory/lisensi/source |
| `rust-toolchain.toml` | Pin toolchain stabil; nightly hanya untuk job fuzz |
| `cliff.toml` atau `release-please-config.json` + `.release-please-manifest.json` | Changelog otomatis |
| `src-tauri/tauri.conf.json`, `src-tauri/capabilities/main.json`, `src-tauri/icons/*` | Konfigurasi Tauri, capability, ikon |
| `fuzz/` + `fuzz/Cargo.toml` | Target cargo-fuzz |
| `.gitignore`, `.gitattributes` (line endings, `* text=auto`), `.editorconfig` | Kebersihan repo; cegah file biner/sampah ikut ter-commit |
| `.github/ISSUE_TEMPLATE/config.yml` | Arahkan laporan keamanan ke saluran privat |

---

## 7. Code signing Windows dan biaya

### 7.1 Mengapa perlu

- **SmartScreen** memblokir/peringatan pada aplikasi tanpa reputasi. Sejak 2024 **sertifikat EV tidak lagi memberi bypass instan**; reputasi dibangun dari waktu, volume unduhan, dan sinyal kepercayaan ([Microsoft Learn: SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)). ✅
- **Smart App Control** di Windows 11 memblokir aplikasi unsigned; Tauri menegaskan hal ini di panduan signing Windows-nya ([v2.tauri.app/distribute/sign/windows](https://v2.tauri.app/distribute/sign/windows/)). ✅
- Signature Authenticode juga melindungi integritas setelah distribusi dan mengurangi false-positive antivirus.

### 7.2 Opsi dan biaya (per 30 Des 2026)

| Opsi | Biaya | Cocok untuk Indonesia? | Publisher yang tampil | Syarat utama | Catatan |
|---|---|---|---|---|---|
| **SignPath Foundation** | **Gratis** untuk OSS | Ya (proyek OSS) | "SignPath Foundation" (bukan nama proyek) | Lisensi OSI-approved tanpa commercial dual-licensing; tanpa komponen proprietary; maintained; sudah pernah rilis; terdokumentasi; MFA semua anggota; peran Authors/Reviewers/Approvers; perubahan via PR review; rilis butuh approval manual; build otomatis dari source via GitHub Actions/AppVeyor; halaman "Code signing policy"; privasi diumumkan; reputasi diverifikasi dan bisa ditolak | SmartScreen tidak instan; anekdot 2025: warning beberapa hari–ratusan unduhan lalu hilang; masih bisa ditolak bila sinyal kepercayaan kurang ([terms](https://signpath.org/terms.html), [OSS](https://about.signpath.io/product/open-source), [solusi OSS](https://signpath.io/solutions/open-source-community)) |
| **Certum Open Source Code Signing (cloud SimplySign)** | **€49/tahun** (harga toko; cek ulang) | Ya (individu di mana saja) | "Open Source Developer [nama]" | Proyek open source; SimplySign mobile + desktop; 5.000 signature/bulan; cek syarat komersial di halaman resmi | Harga & syarat berubah; klaim non-komersial/revocation versi OSS baru dari pihak ketiga (My-SSL) belum terverifikasi di halaman resmi ([toko](https://shop.certum.eu/open-source-code-signing-on-simplysign.html)) |
| **Certum Standard Code Signing (cloud)** | **€209/tahun** | Ya | Nama individu/organisasi sesuai verifikasi | Verifikasi identitas | EV cloud €379/tahun ([toko](https://shop.certum.eu/standard-code-signing-in-the-cloud.html)) |
| **SSL.com IV/OV + eSigner** | OV **$129/tahun** + eSigner tier 1 **$20/bulan atau $180/tahun** ≈ **$309/tahun**; EV $349/tahun; YubiKey $379 | Ya | Nama terverifikasi | eSigner tier 1: 240 signings/tahun, 1 credential; 30 hari gratis eSigner | Untuk rilis sering, kredit signing tambahan bisa menambah biaya ([signing service](https://www.ssl.com/products/software-integrity/signing-service), [eSigner pricing](https://www.ssl.com/guide/esigner-pricing), [OV](https://www.ssl.com/products/software-integrity/code-signing/ov)) |
| **Azure Artifact Signing** (dulu Trusted Signing) | Basic **$9.99/bulan** (5.000 signature/bulan); Premium $99.99/bulan (100.000); kelebihan $0.005/signature; tidak pro-rata | **Tidak** untuk Public Trust (per Nov 2026: organisasi hanya di AS, Kanada, EU, Inggris, Australia, NZ, Jepang, Korea Selatan, Singapura, Swiss, Norwegia, Israel; individu hanya AS/Kanada; butuh Azure subscription berbayar; validasi 1–30 hari kerja). Private Trust tanpa batas geografis tetapi tidak publik | Nama organisasi | Akun Azure berbayar + verifikasi | GA 5 Jan 2026 ([pengumuman GA](https://techcommunity.microsoft.com/blog/microsoft-security-blog/simplifying-code-signing-for-windows-apps-artifact-signing-ga/4482789), [harga](https://azure.microsoft.com/en-us/pricing/details/artifact-signing/), [quickstart](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart)) |
| **Rilis unsigned** | $0 | Ya | — | — | Bisa diblokir Smart App Control; SmartScreen warning; jangan disembunyikan — dokumentasikan di README |

**Rekomendasi praktis untuk pengembang Indonesia:**
1. **Rilis awal (0.x):** boleh unsigned sambil membangun reputasi/repo + memasang mekanisme verifikasi (checksum, signature updater, attestation). Cantumkan langkah verifikasi di README.
2. **Begitu syarat terpenuhi** (proyek publik, maintained, release rutin, proses review/approval), ajukan **SignPath Foundation** — gratis dan paling berkelanjutan untuk OSS. Konsekuensi: publisher tampil "SignPath Foundation"; siapkan halaman Code signing policy.
3. **Alternatif berbayar murah:** **Certum OSS €49/tahun** (publisher "Open Source Developer [nama]") selama memenuhi kriteria open source; jika proyek komersial/dual-licensing, gunakan **Certum Standard €209** atau **SSL.com OV + eSigner**.
4. **Konsistensi publisher:** pilih satu jalur utama jangka panjang; berganti publisher (mis. OSS → Foundation → individu) memecah akumulasi reputasi SmartScreen.
5. Jangan berharap SmartScreen hilang dalam sehari; siapkan pesan "More info → Run anyway" yang jujur di README/rilis.

### 7.3 Langkah signing

**A. Kunci updater Tauri (minisign):**
1. `npm run tauri signer generate -- -w ~/.tauri/certiforge.key` (atau `cargo tauri signer generate`); isi password kuat.
2. Simpan **public key** di `tauri.conf.json → plugins.updater.pubkey`.
3. Simpan **private key + password** di GitHub Environment `release` sebagai secret (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`); environment diberi **required reviewers** dan dibatasi ke tag/branch rilis.
4. Build rilis dengan `createUpdaterArtifacts: true`; `tauri-action` menghasilkan `.sig` dan `latest.json` (di-host di GitHub Releases atau server sendiri via HTTPS).
5. Backup offline terenkripsi (dua lokasi); dokumentasikan prosedur rotasi: rilis versi yang memuat pubkey baru (runtime pubkey) sebelum menandatangani dengan key baru.

**B. Authenticode (contoh SignPath / Certum / SSL.com):**
1. Daftar akun & verifikasi identitas/organisasi di CA (atau SignPath Foundation untuk OSS).
2. **SignPath:** instal aplikasi GitHub, konfigurasikan project & signing policy (origin: GitHub Actions, build dari source, artefak yang di-sign adalah hasil build), hubungkan environment `release` dengan manual approval, gunakan action SignPath untuk submit dan ambil artefak bertanda tangan di job rilis. (Ikuti dokumentasi SignPath; nama action/versi berubah.)
3. **Certum SimplySign / SSL.com eSigner:** instal aplikasi cloud signing di runner Windows, login dengan credential (secret), dan gunakan `bundle.windows.signCommand` di `tauri.conf.json` atau langkah `signtool`/`jsign` untuk menandatangani exe/msi/nsis sebelum artefak final.
4. **Urutan penting:** tanda tangani Authenticode **sebelum** `latest.json`/`.sig` updater dihitung, atau gunakan alur SignPath yang menandatangani artefak final lalu hasilnya di-hash untuk updater. Uji update dari versi lama ke versi baru yang sudah ditandatangani.
5. Verifikasi lokal: `signtool verify /pa /v CertiForge_*.msi` (atau `.exe`); cek timestamp RFC 3161 ada.

### 7.4 Checksum, attestation, dan SLSA

- **Checksum:** publikasikan `SHA256SUMS.txt` di setiap rilis; pengguna memverifikasi dengan `Get-FileHash -Algorithm SHA256`. Checksum di halaman yang sama dengan file bukan jaminan kuat (bisa diubah bersama), tetapi berguna untuk deteksi korupsi dan dikombinasikan dengan attestation.
- **Artifact attestations GitHub** (GA 25 Jun 2024, didukung Sigstore): buat provenance build (`actions/attest@v4`, sebelumnya `actions/attest-build-provenance`) untuk installer, `.sig`, `latest.json`, SBOM. Gratis untuk repo publik (repo privat butuh GitHub Enterprise Cloud). Verifikasi: `gh attestation verify <file> -o <ORG/REPO>`. ([docs](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations))
- **Immutable releases** (GA 28 Okt 2025): aktifkan di repo/org; setelah publish, tag dan aset tidak bisa diubah/dihapus; GitHub otomatis membuat attestation rilis (Sigstore bundle). Verifikasi: `gh release verify <tag>` dan `gh attestation verify <file> -R <owner>/<repo>` ([docs](https://docs.github.com/en/code-security/how-tos/secure-your-supply-chain/secure-your-dependencies/verify-release-integrity)). **Konsekuensi:** aset tidak bisa ditambah setelah publish (HTTP 422) — unggah semua file (termasuk `latest.json` bila di-host di release) di draft sebelum publish; judul/catatan/prerelease masih bisa diedit; menonaktifkan mode ini tidak mengubah rilis yang sudah immutable.
- **SLSA:** targetkan **SLSA Build L2/L3** dengan GitHub Actions sebagai builder tepercaya (hosted runner), definisi workflow di repo, pin dependency, dan provenance attestation. SLSA v1.1 disetujui 21 Apr 2025 dan v1.2 dengan Source Track diumumkan 24 Nov 2025 ([v1.1](https://slsa.dev/blog/2025/04/slsa-v1.1), [v1.2](https://slsa.dev/blog/2025/11/announce-slsa-v1.2)). ✅
- **Sigstore:** GitHub attestations memakai Sigstore (keyless, OIDC); tidak perlu mengelola kunci untuk provenance build. Untuk signing rilis lain (mis. checksum), bisa memakai `sigstore/cosign` keyless, tetapi ini opsional.
- **SBOM:** hasilkan CycloneDX (`cargo cyclonedx`, `cyclonedx-npm`) dan lampirkan di release; `actions/attest@v4` mendukung mode SBOM.

---

## 8. CI/CD, rilis, dan pemeliharaan

### 8.1 Prinsip

1. **Least privilege:** `permissions: {}` di level workflow, lalu izin minimum per job (`contents: read` default; `contents: write` hanya job rilis; `id-token: write` hanya job attestation/Scorecard; `attestations: write` hanya job attestation).
2. **Pin Actions ke commit SHA penuh** (bukan tag yang bisa digeser). GitHub Actions policy per 15 Agu 2025 mendukung pemblokiran dan kewajiban SHA pinning di level repo/org ([changelog](https://github.blog/changelog/2025-08-15-github-actions-policy-now-supports-blocking-and-sha-pinning-actions/)). Rekomendasi resmi: pin full-length SHA dari repo resmi (bukan fork), update lewat Dependabot/Renovate.
3. **Jangan pernah** memakai `pull_request_target` + checkout kode PR tanpa isolasi ketat; PR dari fork tidak boleh mendapat secret. `pull_request` biasa tidak mendapat secret environment.
4. **Environment `release`** dengan required reviewers, deployment branches/tags terbatas (mis. hanya `v*`), dan secret signing hanya di environment ini.
5. **Build sekali, publikasikan artefak yang sama** (tanpa rebuild setelah approval); checksum, attestation, dan signature dihitung atas artefak final.
6. **Rilis immutable** + draft → unggah semua aset → publish; verifikasi ulang setelah publish.
7. **Dua saluran (stable/beta)** terpisah; jangan biarkan pre-release menimpa manifest stable.

### 8.2 Action yang dipakai dan status pin (snapshot 30 Des 2026)

| Action | Versi terbaru yang dicek | Commit SHA (bila terverifikasi) | Catatan |
|---|---|---|---|
| `tauri-apps/tauri-action` | action-v1.0.1 (17 Des 2026) | `2bdb93444bec41549fade7826d20ae1631b599eb` ✅ | v1.0.0 (29 Jun 2026) breaking: nama `.app.tar.gz`/`.sig` menyertakan versi aplikasi; perbaikan race `latest.json` antar matrix job & retry |
| `actions/attest` | v4 (v4.0.0 25 Feb 2026; wrapper `attest-build-provenance` v4.2.2, 6 Agu 2026) | ⚠️ resolve via `gh api` | Menggabungkan provenance + SBOM; mode provenance/SBOM/custom |
| `release-please-action` | v5.0.4 (18 Des 2026) | `27f1e904f8f8f51ba798e71484ab92895a74d0dc` ✅ | Node 24; changelog dari Conventional Commits |
| `ossf/scorecard-action` | v2.6.0 (19 Nov 2026; Scorecard v5.7.0) | `23f22cd43608bae7a1f1fa2603d7314dee9538a5` ✅ | `publish_results: true` butuh `id-token: write`; input baru `fail_on_publish_error` |
| `actions/checkout`, `actions/setup-node`, `actions/upload-artifact`, `actions/download-artifact`, `github/codeql-action`, `dtolnay/rust-toolchain`, `Swatinem/rust-cache`, `softprops/action-gh-release` | ⚠️ tidak dicek di riset ini | ⚠️ resolve sebelum dipakai | Ambil SHA dengan `gh api repos/<owner>/<repo>/git/ref/tags/<tag>`, lalu Dependabot yang memperbarui |

Cara resolve SHA (contoh):
```powershell
gh api repos/tauri-apps/tauri-action/git/ref/tags/action-v1.0.1 --jq '.object.sha'
# atau untuk annotated tag: .object.url -> gh api <url> --jq '.object.sha'
```

### 8.3 Contoh workflow rilis (kerangka; ganti `<SHA>`)

```yaml
name: release
on:
  push:
    tags: ["v*.*.*"]            # stable; beta bisa memakai pola v*-beta.*
  workflow_dispatch:

permissions: {}                  # default: tidak ada izin

concurrency:
  group: release-${{ github.ref_name }}
  cancel-in-progress: false

jobs:
  build-and-release:
    runs-on: windows-latest
    environment: release         # required reviewers + secret signing/updater
    permissions:
      contents: write            # membuat draft release & upload aset
      id-token: write            # attestation keyless (Sigstore/OIDC)
      attestations: write        # menulis attestation ke repo
    steps:
      - uses: actions/checkout@<SHA>          # vN
        with:
          persist-credentials: false
          fetch-depth: 0

      - uses: actions/setup-node@<SHA>        # vN
        with:
          node-version: 22
          cache: npm
      - run: npm ci --ignore-scripts
      - run: npm run build

      - uses: dtolnay/rust-toolchain@<SHA>    # pin ke commit; toolchain dari rust-toolchain.toml
      - uses: Swatinem/rust-cache@<SHA>       # vN

      - run: cargo audit
      - run: cargo deny check
      - run: cargo test --locked

      # Build + draf release. Signing Authenticode terjadi sebelum signature updater dihitung.
      - uses: tauri-apps/tauri-action@2bdb93444bec41549fade7826d20ae1631b599eb
        id: tauri
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
          TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }}
        with:
          tagName: ${{ github.ref_name }}
          releaseName: "CertiForge v__VERSION__"
          releaseDraft: true
          prerelease: false
          args: --locked

      - name: Checksum
        shell: pwsh
        run: |
          $files = Get-ChildItem -Recurse -File `
            -Include *.msi,*.exe,*.nsis.zip,*.sig,latest.json `
            | Where-Object { $_.FullName -match 'target\\release' }
          $files | ForEach-Object { Get-FileHash $_.FullName -Algorithm SHA256 } |
            ForEach-Object { "$($_.Hash.ToLower())  $(Split-Path $_.Path -Leaf)" } |
            Set-Content SHA256SUMS.txt -Encoding ascii

      # Attestation provenance untuk installer/exe (gratis untuk repo publik)
      - uses: actions/attest@<SHA>            # v4
        with:
          subject-path: |
            src-tauri/target/release/bundle/msi/*.msi
            src-tauri/target/release/bundle/nsis/*.exe

      - name: Upload aset tambahan ke draf (sebelum publish)
        env:
          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        run: gh release upload "${{ github.ref_name }}" SHA256SUMS.txt sbom.cdx.json --clobber
```

Catatan penting:
- `tauri-action` membuat release **draft**; aset tambahan (checksum, SBOM, attestation bundle bila mau) harus diunggah **sebelum** publish. Setelah publish pada repo dengan immutable releases, aset tidak bisa ditambah/diubah (HTTP 422) — lihat §8.6.
- Jika `latest.json` di-host di GitHub Releases, file ini dibuat `tauri-action` dan ikut terunggah; pastikan ia menunjuk URL yang benar untuk channel yang tepat. Untuk dua channel, gunakan tag/rilis terpisah atau host `latest.json` di server/Pages sendiri (mis. `https://example.org/updates/stable/latest.json`). Karena immutable release membekukan aset, update `latest.json` di release yang sama **tidak bisa** dilakukan — pilih hosting dinamis (GitHub Pages/server) atau rilis terpisah per versi dengan URL `releases/latest/download/latest.json` hanya untuk stable.
- Workflow terpisah: `ci.yml` (PR: fmt, clippy, test, vitest, build debug), `audit.yml` (cron harian: `cargo audit`, `cargo deny`, `npm audit`, OSV), `codeql.yml` (CodeQL Rust + JS/TS), `scorecard.yml` (mingguan, `id-token: write`, `publish_results: true`), `fuzz.yml` (nightly/manual, nightly toolchain, 30–60 menit per target).

### 8.4 SemVer, pre-release, dan channel

- **SemVer 2.0.0:** `MAJOR.MINOR.PATCH` (+ `-beta.1`, `-rc.1` untuk pre-release, `+build` untuk metadata). Sebelum 1.0.0, perlu kesepakatan: perubahan breaking di MINOR (0.x) harus dicatat jelas di CHANGELOG. Setelah 1.0.0, breaking hanya di MAJOR.
- **Kebijakan dukungan:** dukung versi minor terbaru + satu sebelumnya untuk patch keamanan; dokumentasikan di `SECURITY.md`.
- **Channel:**
  - `stable`: hanya rilis non-prerelease; manifest `stable/latest.json`.
  - `beta`: pre-release (`-beta.N`), manifest `beta/latest.json`, diaktifkan pengguna lewat pengaturan (tidak default).
  - `nightly` opsional untuk dev; jangan distribusikan luas.
- **Updater & pre-release:** endpoint stable tidak boleh melihat pre-release; pengujian update harus mencakup: stable→stable, beta→beta, stable→beta (opt-in), dan penolakan downgrade.
- **Tag:** `v1.2.3` anotasi/tanda tangan (signed tag) opsional; rilis dibuat dari tag yang sudah di-review. Lindungi tag (`v*`) di aturan proteksi repo.
- **Version sinkron:** `tauri.conf.json → version`, `Cargo.toml`, `package.json` harus sama (gunakan `tauri.conf.json` sebagai sumber atau skrip sinkronisasi); `tauri-action` membaca versi dari `tauri.conf.json` untuk nama aset & `latest.json`.

### 8.5 Changelog otomatis

| Alat | Versi per 30 Des 2026 | Lisensi | Cara kerja | Kapan dipilih |
|---|---|---|---|---|
| **release-please** (`googleapis/release-please-action`) | action v5.0.4; CLI v17.13.1 | Apache-2.0 | PR "release" otomatis dari Conventional Commits; memperbarui `CHANGELOG.md`, versi, membuat tag/rilis; mode manifest untuk monorepo | Ingin rilis otomatis penuh dari PR |
| **git-cliff** | v2.14.2 (18 Sep 2026) | MIT OR Apache-2.0 | Generate `CHANGELOG.md` dari Conventional Commits + `cliff.toml`; dijalankan di CI atau lokal | Ingin kontrol format penuh, tanpa bot PR |

Aturan yang wajib: **Conventional Commits** (`feat:`, `fix:`, `docs:`, `refactor:`, `perf:`, `chore:`, `ci:`, `security:`/`!` untuk breaking) di-enforce lewat PR title check atau commitlint; changelog menyoroti perubahan keamanan dan breaking; jangan pernah menaruh detail eksploit yang belum ditambal di changelog (koordinasi dengan reporter).

### 8.6 Immutable release dan konflik dengan `latest.json`

Immutable releases (GA 28 Okt 2025) mengunci tag dan aset setelah publish. Konsekuensi operasional:

| Kebutuhan | Dengan immutable release |
|---|---|
| Menambah aset setelah publish (mis. `latest.json` dibuat menyusul) | **Tidak bisa** (422). Semua aset harus ada di draft sebelum publish |
| Memperbaiki typo catatan rilis / menandai pre-release | Bisa (judul, catatan, prerelease masih dapat diubah) |
| Mengganti installer yang rusak | Tidak bisa di rilis yang sama; terbitkan patch rilis baru (`v1.2.4`) dan tarik rilis lama secara manual (unpublish) |
| `latest.json` untuk updater | Jangan andalkan aset release yang immutable untuk update pointer dinamis; host `latest.json` di GitHub Pages/CDN/server sendiri, atau pakai URL `releases/latest/download/latest.json` yang hanya menunjuk rilis terbaru non-prerelease dan dibuat sekali saat publish |
| Verifikasi | `gh release verify <tag>` dan `gh attestation verify <file> -R owner/repo` |

Rekomendasi: aktifkan immutable releases; buat draf, unggah semua aset (termasuk checksum, SBOM, `latest.json` bila di-host di release), minta approval environment, publish, lalu verifikasi. Siapkan runbook untuk "hotfix rilis yang sudah publish".

### 8.7 Praktik komunitas dan dokumen

- **SECURITY.md:** versi yang didukung, cara lapor privat (GitHub Security Advisories "Report a vulnerability" atau email), jangan buka issue publik untuk kerentanan, informasi yang diminta (versi, langkah reproduksi, file contoh yang di-sanitize), SLA awal (mis. konfirmasi 3 hari kerja, target perbaikan 90 hari; sesuaikan kapasitas), *safe harbor* bagi peneliti, dan pengakuan kontributor (dengan izin).
- **`.well-known/security.txt` (RFC 9116):** minimal `Contact:` (mailto/https) dan `Expires:` (RFC 3339, disarankan < 1 tahun, perbarui otomatis); opsional `Canonical`, `Policy`, `Preferred-Languages: id, en`, `Acknowledgments`, `CSAF`, `Bug-Bounty` (field baru terdaftar IANA 7 Mar 2026). Untuk aplikasi desktop tanpa domain, file tetap disimpan di repo dan disalin ke situs proyek.
- **CODE_OF_CONDUCT.md:** Contributor Covenant **3.0** (28 Jul 2025, CC BY-SA 4.0) — lebih baru dan lebih lengkap ("Encouraged Behaviors", "Restricted Behaviors", "Addressing and Repairing Harm"); 2.1 masih tersedia bila ingin teks yang sudah dikenal. Cantumkan kontak pelaporan dan proses penegakan.
- **CONTRIBUTING.md:** cara setup, menjalankan test/fuzz, standar commit (Conventional Commits), DCO sign-off, ekspektasi review, kebijakan kontribusi aset (hanya karya sendiri/CC0), larangan menambah telemetry atau remote content tanpa diskusi, dan catatan bahwa perubahan `.github/workflows`, `capabilities/`, dan kode parsing akan di-review khusus.
- **CODEOWNERS:** pemilik untuk `.github/`, `src-tauri/`, `src-tauri/capabilities/`, `fuzz/`, `deny.toml`; branch protection mewajibkan review CODEOWNERS dan status check CI; larang force-push ke `main`.
- **Issue/PR template:** bug (versi, OS, langkah, log yang sudah disanitasi), fitur, pertanyaan; untuk masalah keamanan arahkan ke SECURITY.md, bukan issue publik. Aktifkan private vulnerability reporting.
- **Label dan milestone:** `good first issue`, `security`, `needs-triage`, `release-blocker`; roadmap publik singkat di README/`ROADMAP.md`.
- **Maintainer:** `MAINTAINERS.md`/`GOVERNANCE.md` singkat (siapa yang bisa merge/rilis, bagaimana keputusan diambil, bagaimana menambah maintainer, kebijakan cuti/kehilangan akses) — penting juga untuk syarat SignPath (reputasi & proses review).
- **MFA & keamanan akun:** wajib 2FA untuk semua maintainer (syarat SignPath), sedikit owner, review akses berkala, `SECURITY.md` mencantumkan kanal privat.
- **Verifikasi rilis untuk pengguna:** bagian "Verifying releases" di README: `Get-FileHash`, `gh attestation verify`, `gh release verify`, dan cara memeriksa signature Authenticode.

### 8.8 Checklist rilis langkah demi langkah

**Sebelum rilis (T-1 minggu):**
- [ ] Semua test hijau (`cargo test --locked`, `npm test`, E2E), `cargo clippy -D warnings`, `cargo fmt --check`, `npm run build`.
- [ ] `cargo audit`, `cargo deny check`, `npm audit --omit=dev`, CodeQL, Scorecard tanpa temuan terbuka berstatus tinggi.
- [ ] Uji beban 10.000 baris (§2.2.6) di mesin 8 GB; ukur waktu, RAM puncak, disk.
- [ ] Uji update end-to-end dari versi publik sebelumnya (instal versi lama → update ke kandidat) termasuk penolakan downgrade.
- [ ] Uji di VM Windows 10/11 bersih: installer, SmartScreen, uninstall, upgrade, leftover file.
- [ ] Review diff `capabilities/`, `tauri.conf.json`, workflow, versi dependency baru.
- [ ] CHANGELOG dan catatan rilis ditulis; breaking changes dan langkah mitigasi keamanan dijelaskan.
- [ ] Versi sinkron di semua manifest; kandidat beta (jika ada) sudah diuji minimal 1–2 minggu.

**Rilis:**
- [ ] Tag `vX.Y.Z` (atau biarkan release-please membuatnya); jalankan workflow rilis; approval environment `release` oleh reviewer selain author commit.
- [ ] Build → tanda tangani Authenticode → buat `.sig` & `latest.json` → checksum → attestation → SBOM → semua masuk draf release.
- [ ] Periksa draf: daftar aset lengkap, `latest.json` menunjuk URL benar, catatan rilis, pre-release flag untuk beta.
- [ ] Publish; untuk immutable release, segera verifikasi `gh release verify vX.Y.Z` dan `gh attestation verify`.
- [ ] Perbarui `CHANGELOG.md` di `main` (jika rilis dari branch rilis) dan `security.txt` bila kontak berubah.
- [ ] Umumkan (GitHub Discussions/Releases, situs, media sosial) dengan tautan verifikasi dan checksum.

**Pasca-rilis (T+1 hari – T+1 minggu):**
- [ ] Pantau issue, advisory dependency (Chromium/PDFium, RustSec), dan unduhan.
- [ ] Uji instalasi manual dari aset yang dipublikasikan (unduh ulang dari GitHub, verifikasi checksum) — mendeteksi upload rusak.
- [ ] Evaluasi apakah `latest.json` menunjuk ke rilis baru dengan benar untuk semua channel.
- [ ] Jika ada regresi: terbitkan patch; jangan menimpa aset (immutable).
- [ ] Catat pelajaran di dokumen internal; perbarui checklist ini.

### 8.9 Rilis unsigned sebagai opsi sementara

Bila belum ada sertifikat:
- Dokumentasikan jelas di README dan halaman rilis: "Windows SmartScreen may warn because this build is unsigned; verify SHA-256 and attestation before running."
- Sertakan `SHA256SUMS.txt` + attestation (provenance) — ini bukti build berasal dari repo, bukan bukti identitas penerbit.
- Tetap buat signature updater; pengguna yang sudah menginstal bisa update terverifikasi.
- Tetapkan tanggal target pengajuan SignPath/Certum; jangan biarkan unsigned menjadi permanen tanpa alasan.

---

## 9. Checklist go-live (ringkasan eksekutif)

**Hukum, nama, lisensi**
- [ ] Nama produk final sudah melalui clearance (GitHub, npm, crates, PDKI, USPTO, domain) dan tidak memakai nama "CertiForge".
- [ ] `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `THIRD_PARTY_LICENSES.md` (termasuk lisensi PDFium/komponen & font OFL) lengkap.
- [ ] `ASSET_LICENSES.md` untuk semua aset bawaan; tidak ada logo/merek pihak ketiga, tidak ada aset NC/ND.
- [ ] `PRIVACY.md` sesuai perilaku aplikasi (tanpa telemetry; update check dijelaskan).
- [ ] Data pribadi pengguna tidak dikirim ke mana pun; jika ada server QR, privacy notice & dasar hukum disiapkan.

**Keamanan aplikasi**
- [ ] CSP ketat, tanpa remote content, devtools off di rilis, `withGlobalTauri: false`, capability minimal, asset protocol nonaktif atau ber-scope ketat.
- [ ] Semua command kustom memvalidasi argumen dan memakai handle/ID, bukan path bebas.
- [ ] Decoder dibatasi ke format allowlist, `image::Limits`, re-encode, batas dimensi/ukuran.
- [ ] Parser XLSX memakai `calamine >= 0.41.0`; CSV streaming dengan batas record/baris; tolak `.xlsm`.
- [ ] ZIP tidak memakai `extract()`; batas entri/ukuran/rasio; hitung byte aktual.
- [ ] Sanitasi nama file (path traversal, reserved name, karakter ilegal, panjang, case-insensitive, atomik create_new).
- [ ] Batching 10.000 baris: preflight, worker pool bounded, cancel, timeout, cleanup temp, preflight disk.
- [ ] QR verification: tidak mengklaim keaslian dengan kunci yang tertanam di aplikasi; payload tanpa PII; token acak; verifikasi host.
- [ ] Updater: pubkey di config, private key hanya di secret environment, tolak downgrade, uji update, rencana rotasi.
- [ ] Fuzz/proptest untuk parser & sanitizer; corpus regresi disimpan.
- [ ] `cargo audit`, `cargo deny`, `npm audit`, CodeQL, Dependabot, Scorecard aktif.

**Rilis & distribusi**
- [ ] Workflow di-pin ke full commit SHA; `permissions` minimal; environment `release` dengan reviewer; tidak ada `pull_request_target` berisiko.
- [ ] Attestation (`actions/attest@v4`), checksum, SBOM; immutable release aktif; draf → publish; `gh release verify` lolos.
- [ ] Rilis ditandatangani (SignPath/Certum/SSL.com) atau status unsigned didokumentasikan dengan rencana tanggal.
- [ ] Dua channel stable/beta; SemVer; `CHANGELOG.md` otomatis; release notes jelas.
- [ ] `SECURITY.md`, `.well-known/security.txt`, `CODE_OF_CONDUCT.md` (3.0), `CONTRIBUTING.md`, CODEOWNERS, issue/PR template ada dan ditautkan dari README.
- [ ] README memuat cara verifikasi rilis, cara build dari source, dan batasan keamanan yang jujur.

---

## 10. Ketidakpastian dan hal yang belum diverifikasi

Daftar ini penting agar pembaca tidak memperlakukan catatan riset sebagai kepastian hukum atau teknis. Semua pengecekan kecuali yang disebut lain dilakukan **30 Desember 2026**.

| # | Hal | Status | Tindakan yang disarankan |
|---|---|---|---|
| 1 | **Teks `LICENSE` PDFium**: file mentah di `PDFium/PDFium` (1.553 byte, diambil 30 Des 2026) tampak sebagai teks BSD-3-Clause dan **tidak memuat kata "Apache"**; metadata GitHub dan dokumen pihak ketiga menyebut `BSD-3-Clause AND Apache-2.0` (relisensi 2022) | ⚠️ kontradiksi belum diselesaikan | Jangan menyalin teks dari ingatan; unduh arsip `pdfium-binaries` yang dipakai, salin `LICENSE` + folder `licenses/` apa adanya ke distribusi |
| 2 | **Lisensi Inter**: disebut OFL-1.1 di repo `rsms/inter`; teks mentah `LICENSE.txt` belum diambil ulang dalam sesi ini | ⚠️ | Ambil `https://raw.githubusercontent.com/rsms/inter/master/LICENSE.txt` dan simpan bersama font |
| 3 | **Certum Open Source Code Signing €49**: harga dari halaman toko resmi; klaim "non-komersial" dan kebijakan revocation dari pihak ketiga (My-SSL) belum dikonfirmasi di halaman resmi | ⚠️ | Baca regulasi/FAQ Certum sebelum membeli; tanyakan ke Certum bila proyek punya rencana komersial |
| 4 | **PP 33/2026 (UU PDP)**: sumber sekunder menyebut "disahkan Agustus 2026" dan berlaku 16 Jan 2027 (berarti diundangkan ~16 Jul 2026); teks resmi JDIH belum dicek | ⚠️ | Verifikasi di JDIH sebelum mencantumkan tanggal di dokumen resmi |
| 5 | **Badan PDP belum terbentuk** (berita Sep 2026); target pembentukan 2026; RPerpres harmonisasi selesai Nov 2025 | ⚠️ | Pantau; jangan mengandalkan ketiadaan pengawasan sebagai izin |
| 6 | **SHA Action** untuk `actions/checkout`, `actions/setup-node`, `actions/upload-artifact`, `actions/download-artifact`, `github/codeql-action`, `dtolnay/rust-toolchain`, `Swatinem/rust-cache`, `softprops/action-gh-release`, dan `actions/attest` belum di-resolve | ❓ | Resolve dengan `gh api` sebelum menaruh di workflow; biarkan Dependabot memperbarui |
| 7 | **Status perbaikan issue `image`** (PR #3135 WebP `max_alloc`, issue #3082 HDR, image-png #696): nomor dan status per 30 Des 2026 | ⚠️ | Cek tracker `image-rs` saat mengunci versi; jangan mengandalkan `max_alloc` sebagai satu-satunya batas |
| 8 | **Rentang versi terdampak GHSA-w972-8m6f-772m** (ZIP64 EOCD quadratic) dan advisory `zip` lain | ⚠️ | Baca GHSA/RustSec saat memilih versi; 9.10.1 adalah versi terbaru yang dicek, bukan jaminan bebas CVE |
| 9 | **RUSTSEC-2026-0436 / RUSTSEC-2026-0628 (calamine)**: versi perbaikan 0.38.0 / 0.39.0, `XlsOptions::max_cells` di 0.40.0, terbaru 0.41.0 | ⚠️ | Pakai ≥ 0.41.0 dan tetap pasang batas sel/baris sendiri |
| 10 | **CVE PDFium lain** (laporan heap overflow Type3 font Sep 2025) belum tentu memiliki nomor CVE; CVE-2025-1918 terverifikasi | ⚠️ | Pantau Chromium releases/PDFium; update bulanan |
| 11 | **Pengecekan merek "CertiForge"**: hanya GitHub, npm, crates.io, PyPI, DNS, RDAP; **PDKI dan USPTO belum dicek**; RDAP `.com` gagal diparse; DNS `.app` SERVFAIL | ❓ | Pencarian merek resmi sebelum memakai nama apa pun; bukan nasihat hukum |
| 12 | **SignPath Foundation**: persetujuan tidak dijamin (reputasi bisa ditolak), waktu proses tidak terdokumentasi, halaman terms memiliki bagian "Code of conduct (draft)" | ⚠️ | Ajukan setelah persyaratan terpenuhi; siapkan halaman Code signing policy & privasi |
| 13 | **Perilaku SmartScreen** tidak terdokumentasi penuh; bukti "warning hilang setelah beberapa hari/ratusan unduhan" bersifat anekdotal; ada laporan penolakan Mei 2026 | ⚠️ | Jangan menjanjikan hilangnya warning; komunikasikan langkah "More info → Run anyway" dan verifikasi checksum |
| 14 | **Harga vendor** (Certum, SSL.com, Azure, DJKI, USPTO) dan kurs dapat berubah; tidak termasuk PPN/pajak, biaya konsultan, atau biaya eSigner tambahan untuk volume signing besar | ⚠️ | Cek ulang halaman resmi sebelum anggaran |
| 15 | **Tauri 3 alpha** sudah ada di crates.io saat riset; catatan ini hanya untuk Tauri 2 stable | ℹ️ | Pin `tauri` 2.x; jangan pakai alpha di rilis |
| 16 | **Tidak ada kode aplikasi yang diaudit**; dokumen ini adalah riset ancaman umum dan praktik, bukan hasil audit penetrasi/pengujian aplikasi CertiForge yang sebenarnya | ℹ️ | Lakukan review kode + uji beban + fuzz nyata sebelum rilis |
| 17 | **Sumber sekunder** (berita, blog, LinkedIn, My-SSL) dipakai untuk beberapa klaim (Badan PDP, revocation Certum, anekdot SmartScreen) | ⚠️ | Perlakukan sebagai petunjuk, bukan dasar hukum/final |

---

## 11. Referensi

Semua URL diakses 30 Desember 2026. Dikelompokkan menurut topik.

### 11.1 Tauri 2

- Security overview — https://v2.tauri.app/security/
- Capabilities — https://v2.tauri.app/security/capabilities/
- Content Security Policy — https://v2.tauri.app/security/csp/
- Application lifecycle threats — https://v2.tauri.app/security/lifecycle/
- Asset protocol scope — https://v2.tauri.app/security/asset-protocol/
- Command scopes — https://v2.tauri.app/security/scope/
- Single instance plugin — https://v2.tauri.app/plugin/single-instance/
- Updater plugin — https://v2.tauri.app/plugin/updater/
- Windows code signing — https://v2.tauri.app/distribute/sign/windows/
- Configuration reference (`tauri.conf.json`) — https://v2.tauri.app/reference/config
- `tauri-action` — https://github.com/tauri-apps/tauri-action

### 11.2 Electron (pembanding)

- Security checklist — https://www.electronjs.org/docs/latest/tutorial/security
- Advisory context isolation bypass (Jul 2026) — https://github.com/advisories/GHSA-h7rp-cf8h-j98x ⚠️

### 11.3 Keamanan input dan parser

- OWASP CSV Injection — https://owasp.org/www-community/attacks/CSV_Injection
- OWASP File Upload Cheat Sheet — https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html
- OWASP Path Traversal — https://owasp.org/www-community/attacks/Path_Traversal
- OWASP ASVS — https://owasp.org/www-project-application-security-verification-standard/
- `image::Limits` — https://docs.rs/image/latest/image/struct.Limits.html
- `image` PR #3135 (WebP `max_alloc`) — https://github.com/image-rs/image/pull/3135 ⚠️
- `image` issue #3082 (HDR `max_alloc`) — https://github.com/image-rs/image/issues/3082 ⚠️
- `image-png` issue #696 (iTXt/zTXt decompression) — https://github.com/image-rs/image-png/issues/696 ⚠️
- CVE-2025-1918 (PDFium) — https://www.cve.org/CVERecord?id=CVE-2025-1918
- MuPDF CVE list — https://mupdf.com/releases/cve
- Artifex licensing — https://artifex.com/licensing
- PyMuPDF licensing — https://pymupdf.io/licensing
- RUSTSEC-2026-0436 (calamine CFB/OLE2) — https://rustsec.org/advisories/RUSTSEC-2026-0436.html
- RUSTSEC-2026-0628 (calamine xls/xlsb/ods) — https://rustsec.org/advisories/RUSTSEC-2026-0628.html
- crates.io `calamine` — https://crates.io/crates/calamine
- CVE-2025-29787 / GHSA-94vh-gphv-8pm8 (`zip` symlink/zip-slip) — https://www.cve.org/CVERecord?id=CVE-2025-29787 , https://github.com/advisories/GHSA-94vh-gphv-8pm8
- GHSA-w972-8m6f-772m (`zip` ZIP64 EOCD quadratic) — https://github.com/advisories/GHSA-w972-8m6f-772m
- `zip` security notes — https://github.com/zip-rs/zip2/security
- rust-csv issue #129 (unbounded allocation) — https://github.com/BurntSushi/rust-csv/issues/129
- Windows maximum path length — https://learn.microsoft.com/en-us/windows/win32/fileio/maximum-file-path-limitation
- Windows file naming conventions — https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file

### 11.4 Lisensi, font, dan aset

- GNU license list — https://www.gnu.org/licenses/license-list.en.html
- Apache GPL compatibility — https://www.apache.org/licenses/GPL-compatibility.html
- Choose a License — https://choosealicense.com/
- SPDX License List — https://spdx.org/licenses/
- Developer Certificate of Origin — https://developercertificate.org/
- OFL 1.1 official text — https://openfontlicense.org/open-font-license-official-text
- OFL how-to — https://openfontlicense.org/how-to-use-ofl-fonts/
- OFL FAQ — https://openfontlicense.org/ofl-faq/
- Plus Jakarta Sans — https://github.com/tokotype/PlusJakartaSans
- Inter — https://github.com/rsms/inter
- PDFium `LICENSE` — https://github.com/PDFium/PDFium/blob/master/LICENSE
- `pdfium-binaries` — https://github.com/bblanchon/pdfium-binaries
- Lisensi crate (API) — https://crates.io/api/v1/crates/<nama-crate> (field `version.license`)
- Lisensi npm — https://registry.npmjs.org/<nama-paket>/latest

### 11.5 Merek dan biaya

- DJKI biaya merek — https://www.dgip.go.id/menu-utama/merek/biaya
- PDKI — https://pdki-indonesia.dgip.go.id
- USPTO trademark fee changes 2025 — https://www.uspto.gov/trademarks/fees-payment-information/summary-2025-trademark-fee-changes
- USPTO fee schedule — https://www.uspto.gov/learning-and-resources/fees-and-payment/uspto-fee-schedule
- Pencarian repo GitHub "certiforge" — https://github.com/search?q=certiforge&type=repositories
- Contoh tabrakan: https://github.com/Not-Buddy/certiforge , https://github.com/arjunak18/certiforge-app , https://github.com/sarvessh05/CertiForge , https://certiforge.vercel.app , https://certiforge.in

### 11.6 Privasi dan regulasi

- UU No. 27 Tahun 2022 (JDIH) — https://peraturan.bpk.go.id/Details/229798/uu-no-27-tahun-2022 (⚠️ cek ulang tautan resmi JDIH Kominfo/Komdigi)
- GDPR (EUR-Lex) — https://eur-lex.europa.eu/eli/reg/2016/679/oj
- IETF RFC 9116 (`security.txt`) — https://www.ietf.org/rfc/rfc9116.html
- Contributor Covenant 3.0 — https://www.contributor-covenant.org/version/3/0/code_of_conduct
- Contributor Covenant 3.0 announcement — https://ethicalsource.dev/blog/contributor-covenant-3

### 11.7 Signing, biaya, dan SmartScreen

- SignPath Foundation terms — https://signpath.org/terms.html
- SignPath Open Source product — https://about.signpath.io/product/open-source
- SignPath OSS community — https://signpath.io/solutions/open-source-community
- Certum OSS code signing — https://shop.certum.eu/open-source-code-signing-on-simplysign.html
- Certum Standard cloud signing — https://shop.certum.eu/standard-code-signing-in-the-cloud.html
- SSL.com signing service — https://www.ssl.com/products/software-integrity/signing-service
- SSL.com eSigner pricing — https://www.ssl.com/guide/esigner-pricing
- SSL.com OV code signing — https://www.ssl.com/products/software-integrity/code-signing/ov
- Azure Artifact Signing GA (Microsoft Tech Community) — https://techcommunity.microsoft.com/blog/microsoft-security-blog/simplifying-code-signing-for-windows-apps-artifact-signing-ga/4482789
- Azure Artifact Signing pricing — https://azure.microsoft.com/en-us/pricing/details/artifact-signing/
- Azure Artifact Signing quickstart — https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart
- SmartScreen reputation — https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation

### 11.8 GitHub, supply chain, dan rilis

- Artifact attestations (docs) — https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations
- Immutable releases changelog — https://github.blog/changelog/2025-10-28-immutable-releases-are-now-generally-available/
- Verify release integrity — https://docs.github.com/en/code-security/how-tos/secure-your-supply-chain/secure-your-dependencies/verify-release-integrity
- Actions policy SHA pinning changelog — https://github.blog/changelog/2025-08-15-github-actions-policy-now-supports-blocking-and-sha-pinning-actions/
- `actions/attest` — https://github.com/actions/attest
- `actions/attest-build-provenance` — https://github.com/actions/attest-build-provenance
- SLSA v1.1 — https://slsa.dev/blog/2025/04/slsa-v1.1
- SLSA v1.2 — https://slsa.dev/blog/2025/11/announce-slsa-v1.2
- OpenSSF Scorecard action — https://github.com/ossf/scorecard-action
- release-please-action — https://github.com/googleapis/release-please-action
- release-please — https://github.com/googleapis/release-please
- git-cliff — https://github.com/orhun/git-cliff
- Web link verifikasi rilis (contoh perintah) — https://cli.github.com/manual/gh_attestation_verify , https://cli.github.com/manual/gh_release_verify
- Dependabot — https://docs.github.com/en/code-security/dependabot
- CodeQL — https://codeql.github.com/docs/
- RustSec advisory database — https://rustsec.org/
- cargo-deny — https://github.com/EmbarkStudios/cargo-deny
- cargo-fuzz — https://github.com/rust-fuzz/cargo-fuzz
- proptest — https://github.com/proptest-rs/proptest
- OSS-Fuzz — https://github.com/google/oss-fuzz

---

*Akhir dokumen. Disusun sebagai catatan riset teknis; bukan nasihat hukum. Perbarui bagian §10 setiap kali ada verifikasi baru.*

