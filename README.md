# CertiForge

CertiForge membuat sertifikat dan dokumen massal secara offline di Windows. Gunakan template berukuran A4 atau F4, hubungkan bidang ke data peserta, lalu buat PDF per baris, laporan CSV, dan arsip ZIP.

`v0.4.0-beta.2` menambahkan **Periksa Pembaruan** di beranda dan installer berbahasa Indonesia serta Inggris. Jika memakai beta.1, unduh installer beta.2 dari GitHub Releases. Pengecekan pembaruan hanya berjalan saat Anda memintanya. [Panduan rilis](docs/RELEASE.md)

## Mulai di editor desktop Windows x64

Jalankan installer NSIS dari halaman Releases. Editor diinstal untuk pengguna saat ini. Installer mengambil Microsoft Edge WebView2 Runtime hanya bila runtime belum tersedia. Unduhan runtime memerlukan internet. Untuk mencoba tanpa menyiapkan desain, buka **Sertifikat Pelatihan** dari bagian **Template Siap Pakai**.

1. Di **Tata Letak**, tambahkan bidang, geser di kanvas, atau ubah posisi dan ukuran melalui panel properti. Arahkan fokus ke kanvas lalu gunakan tombol panah untuk menggeser bidang. `Shift` menggeser 10 mm dan `Alt` menggeser 0,1 mm.
2. Pilih **Simpan** untuk menyimpan proyek `.ckproj`. Simpan otomatis membantu memulihkan perubahan desain terakhir dari beranda.
3. Buka **Data Peserta**, pilih CSV, Excel, atau ODS, lalu periksa pemetaan kolom dan status baris. Gunakan **Tipe dan Format Kolom** untuk memilih Teks, Angka, Tanggal, atau Boolean. Format angka dan tanggal tersimpan di proyek. Klik sel untuk mengedit nilai sumber, lalu gunakan **Simpan Data Bersih** untuk menyimpan hasil edit ke CSV terpisah. Pilih Teks untuk NIM dan kode dengan nol di depan.
4. Buka **Pratinjau** untuk melihat hasil render PDF. Cari peserta dengan nama atau nomor baris. Gunakan **Nama Terpanjang** untuk memeriksa tata letak dan **Baris dengan Masalah** untuk melihat peringatan atau kesalahan data.
5. Buka **Ekspor**. Pilih folder tujuan, periksa contoh nama PDF, lalu pilih apakah perlu PDF gabungan dan ZIP. Jika berkas tujuan sudah ada, pilih nama baru, lewati berkas yang ada, atau timpa setelah konfirmasi.
6. Setelah ekspor selesai, buka folder hasil atau tampilkan laporan CSV. Gunakan **Jeda** dan **Lanjutkan** saat ekspor berjalan. Jika dibatalkan, PDF yang sudah selesai tetap tersimpan. Selama hasil ekspor masih terbuka, Anda dapat melanjutkan baris yang tersisa atau mencoba ulang kegagalan penulisan dengan penomoran yang sama.

Template bawaan mencakup Sertifikat Pelatihan dan Piagam Penghargaan (F4 lanskap), Surat Tugas dan Sertifikat Kursus (A4 potret), Kartu Peserta (A6 potret), serta Piagam Komunitas (F4 potret). Untuk mengganti bahasa, gunakan tombol **ID** atau **EN** di beranda. Panduan pengujian keyboard dan aksesibilitas tersedia di [docs/ACCESSIBILITY.md](docs/ACCESSIBILITY.md).

Untuk membangun editor dari source, siapkan Node.js 24 dan pnpm 12.31.0 selain toolchain Rust dan C++ Windows.

```powershell
pnpm install --frozen-lockfile
pwsh -File scripts/fetch-pdfium.ps1
pnpm check
pnpm test
pnpm build
cargo test --locked --workspace
pnpm tauri build --bundles nsis
```

Untuk pengembangan desktop, jalankan `pnpm dev` dan `pnpm tauri dev` di dua terminal. Untuk tes browser, jalankan `pnpm exec playwright install chromium --only-shell` dan `pnpm e2e`. Mode Playwright menggunakan data fiktif.

## Mulai di CLI Windows x64

Ekstrak paket CLI ke satu folder dan buka PowerShell di folder itu. Gunakan `certiforge.exe` untuk menjalankan perintah dan biarkan `pdfium.dll` di sebelahnya untuk pratinjau. Contoh berikut dapat dijalankan dengan data fiktif dari repositori.

```powershell
.\certiforge.exe init --out demo.ckproj
.\certiforge.exe validate --project demo.ckproj --data examples/peserta.csv
.\certiforge.exe preview --project demo.ckproj --data examples/peserta.csv --row 2 --out preview.png
.\certiforge.exe generate --project demo.ckproj --data examples/peserta.csv --out keluaran --zip --combine
```

Template demo mengharapkan kolom `nama` dan `acara`. CSV contoh berpemisah titik koma dan baris pertama adalah header. Karena itu, `--row 2` mempratinjau peserta pertama. Ekspor menghasilkan PDF seperti `André Pratama_0001.pdf`, `laporan-ekspor.csv`, `sertifikat.zip`, dan `gabungan.pdf` bila diminta.

## Menyiapkan data dan template

- Data dapat berupa CSV, TSV, XLSX, XLS, atau ODS. CertiForge mendeteksi BOM, encoding, dan pemisah CSV. Gunakan `--encoding windows-1252` atau `--delimiter ';'` untuk menimpa deteksi. Gunakan `--sheet 'Daftar Peserta'` untuk memilih sheet, `--header-row 3` untuk memilih letak header, atau `--no-header` untuk memakai nama kolom `Kolom 1`, `Kolom 2`, dan seterusnya.
- Simpan NIM, nomor anggota, dan kode berawalan nol sebagai teks di spreadsheet. CSV mempertahankan nilainya secara langsung. Simpan tanggal ambigu dengan bentuk `YYYY-MM-DD` sebelum memakai filter tanggal.
- Untuk memakai desain sendiri, buat template demo JSON dengan `certiforge template --out template.json`, edit, lalu jalankan `certiforge init --template template.json --background desain.jpg --out acara.ckproj`. Latar menerima PNG, JPEG, atau halaman pertama PDF. Untuk latar PDF, PDFium merasterisasi halaman saat template dipakai. Isi ukuran halaman sesuai ukuran cetak yang diinginkan.
- Geometri template memakai satuan 0,01 mm. F4 lanskap berukuran `33000 × 21500`, sedangkan A4 potret berukuran `21000 × 29700`. Ukuran font memakai satuan 0,01 pt. Tipe bidang yang tersedia adalah `text`, `data`, `autoNumber`, `qr`, `image`, dan `signature`. Bidang `signature` menempatkan gambar tanda tangan.
- Bidang data dan QR memakai token seperti `{{nama|trim}}` dan `{{nomor}}`. Pola nama berkas memakai satu pasang kurung, misalnya `{nama}_{nomor}.pdf`. Filter tersedia untuk kapitalisasi, URL, tanggal Indonesia, angka, dan rupiah. QR menyimpan konten masukan, misalnya kode rujukan atau URL penerbit.
- Untuk mengatur mapping kolom atau pola nama, `init --template` juga menerima JSON proyek dengan `schemaVersion`, `template`, `data.mapping`, dan `export.namingPattern`. Contoh mapping `{"nama":"Nama Lengkap","acara":"Kegiatan"}` menghubungkan token demo ke judul kolom yang berbeda. Aset yang dirujuk dalam JSON dipaketkan dari folder `assets/` dan `fonts/` di sebelah JSON. Gambar yang dirujuk lewat kolom data dicari relatif terhadap folder spreadsheet atau CSV.
- `.ckproj` adalah paket ZIP berisi konfigurasi, template, dan aset. Simpan data peserta di berkas terpisah lalu berikan lewat `--data`.

## Referensi perintah

| Perintah | Kegunaan |
| --- | --- |
| `init` | Buat paket proyek demo atau dari JSON template/proyek. |
| `template` | Tulis template demo sebagai JSON yang bisa diedit. |
| `validate [--json]` | Periksa baris, token, nama keluaran, dan peringatan layout. |
| `generate --out <folder>` | Buat PDF dan laporan. Gunakan `--no-zip` untuk meniadakan ZIP, `--combine` untuk membuat PDF gabungan, atau `--limit N` untuk mencoba N baris valid pertama. |
| `generate --row N` | Ekspor ulang baris sumber tertentu dengan penomoran yang dihitung dari dataset yang sama. Opsi `--row` bisa diulang. |
| `preview --row N --out <file.png>` | Render PDF final dari baris sumber yang sama ke PNG. DPI default 144 dan dapat diganti dengan `--dpi`. |
| `bench --rows N` | Ulangi data sampai jumlah uji tercapai dan ukur validasi, rendering, dan penulisan berkas ke folder sementara. Keluaran berupa JSON. |

Gunakan `certiforge <perintah> --help` untuk melihat opsi. Exit code `0` berarti berhasil, `1` berarti ada baris gagal atau ekspor dibatalkan, dan `2` berarti ada masalah argumen, berkas, atau lingkungan.

Secara default, bentrok PDF diselesaikan dengan sufiks seperti `_2`. Gunakan `--conflict skip` untuk melewati PDF yang sudah ada atau `--conflict overwrite` untuk menimpanya. Ekspor memperbarui laporan dan artefak agregat yang diminta dengan nama tetap. `Ctrl+C` membatalkan antrean dan mempertahankan PDF yang sudah disimpan. Gunakan data dan template yang sama saat mengulang baris agar penomoran tetap cocok.

Saat `--combine` dipakai, PDF gabungan mencakup semua baris valid dalam dataset. `--row` dan `--limit` membatasi PDF per peserta yang ditulis pada eksekusi itu.

## Build dari source

Siapkan Git, Rustup, Visual Studio Build Tools dengan C++ x64/MSVC, serta Windows SDK. Workspace mematok Rust `1.101.0`. PowerShell dan akses unduhan dipakai saat menyiapkan dependensi pengembangan.

```powershell
git clone https://github.com/nabilrizal/certiforge.git
cd certiforge
powershell -NoProfile -File scripts/fetch-pdfium.ps1
cargo build --locked --release -p certiforge-cli
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

`cargo run -p certiforge-cli -- --help` menjalankan CLI dari source. Skrip PDFium mengambil rilis Windows x64 yang dipatok dan memeriksa SHA-256. Untuk lokasi DLL khusus, isi `PDFIUM_DLL_PATH` dengan path lengkap ke DLL tepercaya. Build CLI saat dijalankan memakai file lokal dan tidak memerlukan akun.

## Struktur dan lisensi

- [crates/certiforge-core](crates/certiforge-core) menangani proyek, impor, layout, PDF, pratinjau, dan batch.
- [crates/certiforge-cli](crates/certiforge-cli) menyediakan antarmuka baris perintah.
- [crates/certiforge-app](crates/certiforge-app) dan [src](src) berisi shell desktop dan editor Svelte. [DESIGN.md](DESIGN.md) mencatat sistem visualnya.
- [BRIEF.md](BRIEF.md) dan [roadmap](docs/superpowers/plans/2026-12-30-certiforge-release-roadmap.md) mencatat ruang lingkup produk dan tahapan rilis.
- [Pengukuran alpha](docs/PERF_BUDGET.md) mencatat hasil benchmark 1.000 PDF. [ADR backend PDF](docs/adr/0001-pdf-engine.md) mencatat keputusan dan evaluasi yang masih terbuka.

Kode dilisensikan di bawah [MIT](LICENSE-MIT) atau [Apache-2.0](LICENSE-APACHE), sesuai pilihan pengguna. Font Plus Jakarta Sans memakai [SIL Open Font License 1.1](resources/fonts/OFL-PlusJakartaSans.txt). PDFium memakai BSD-3-Clause dan menyertakan lisensi pihak ketiga di paket distribusi.
