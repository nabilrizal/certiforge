# UI/UX Editor Visual & Generator Dokumen Batch — Riset dan Rekomendasi Desain

**Produk acuan:** CertiForge — aplikasi desktop Windows open source (Tauri 2) untuk mengubah desain/template menjadi dokumen PDF massal dari data CSV/Excel.
**Pengguna utama:** panitia kampus, staf administrasi, guru/dosen, pengurus komunitas. Sebagian besar **non-teknis** dan **tidak akrab dengan istilah desain grafis**.
**Tanggal:** 30 Desember 2026
**Status:** Catatan riset + spesifikasi UX yang siap diturunkan menjadi backlog (epik, user story, kriteria penerimaan).
**Cara membaca:** Bagian 0–2 untuk keputusan produk dan alur; Bagian 3–7 untuk spesifikasi teknis-UI; Bagian 8 untuk copywriting; Bagian 9–11 untuk komponen, aksesibilitas, dan anti-pola; Bagian 12 untuk backlog; Bagian 13 untuk sumber. Angka di dalam wireframe bersifat ilustratif, bukan spesifikasi piksel.

---

## 0. Ringkasan Eksekutif

Rekomendasi inti yang perlu disepakati sebelum implementasi:

1. **Alur utama adalah wizard 4 langkah yang linear** — *Tata Letak → Data Peserta → Pratinjau → Ekspor* — dengan stepper yang selalu terlihat, tombol berlabel spesifik, dan kemampuan **Simpan & Keluar** di tengah jalan [2]. Wizard cocok karena ini proses yang jarang dilakukan dan penggunanya novis [2]. Jangan memaksa urutan: pengguna yang hanya ingin mengganti data harus bisa langsung melompat ke langkah yang sudah pernah tercapai.
2. **Model koordinat internal memakai milimeter (mm) untuk tata letak dan point (pt) untuk serialisasi PDF.** Jangan pernah menyimpan posisi dalam piksel layar. Konversi: 1 inci = 25,4 mm = 72 pt (PDF) = 96 px (CSS) [25], sehingga `pt = mm × 72 / 25,4` dan `px = mm × 96 / 25,4`. Pembulatan hanya dilakukan saat menulis PDF.
3. **Kertas default adalah F4/Folio 215 × 330 mm** (preset A3/A4/A5/A6, Letter, Legal, F4/Folio, Kustom). F4 di Indonesia tidak diatur ISO 216 dan sumber menyebut variasi 210–216 × 330 mm, jadi jadikan preset yang dapat disunting dan tampilkan catatan kecil di UI [12].
4. **Latar template dikunci secara default** dan tidak pernah dirasterisasi ulang saat ekspor. Jika pengguna mengunggah PDF, halaman PDF disematkan sebagai vektor (`embedPage`/`embedPdf` di pdf-lib) [16]; jika PNG/JPG, berkas asli yang disematkan.
5. **Bidang (field) di kanvas dirender sebagai overlay DOM/SVG di atas latar**, bukan digambar buta di `<canvas>`, agar setiap bidang dapat difokuskan keyboard, dibacakan pembaca layar, dan diuji. Ekspor memakai **mesin tata letak yang sama** yang dipakai kanvas, bukan render ulang terpisah.
6. **Ada dua lapis pratinjau:** (a) kanvas editor yang *live* untuk mengedit, dan (b) **Pratinjau PDF** yang merender halaman PDF hasil generate (mis. lewat PDF.js) untuk fidelity final. Ini menutup celah perbedaan rasterisasi font, pemenggalan baris, dan pembulatan koordinat.
7. **Data diimpor dengan pratinjau dan kendali eksplisit**: deteksi encoding (UTF-8/BOM/Windows-1252), deteksi pemisah (`;` vs `,`), opsi "baris pertama adalah judul kolom", pemilih sheet Excel, pemetaan kolom otomatis yang bisa ditimpa, dan validasi per baris yang membedakan **Kesalahan (menghalangi baris)** dan **Peringatan (tetap dibuat, ditandai)**.
8. **Penamaan berkas memakai token** `{nama}_{nomor}.pdf`, dengan sanitasi karakter terlarang Windows (`< > : " / \ | ? *`, karakter kontrol 1–31), penanganan nama perangkat tercadang (CON, PRN, AUX, NUL, COM1–9, LPT1–9), pemangkasan spasi/titik di akhir, batas panjang, dan deteksi bentrok **case-insensitive** dengan akhiran `_2`, `_3` [11].
9. **Generate berjalan di latar belakang dengan progres, ETA, Jeda/Lanjutkan, dan Batalkan yang aman** (berkas yang sudah selesai tetap tersimpan). Hasil akhir selalu berupa **laporan**: berhasil, gagal + alasan manusiawi, tombol "Buka Folder", "Coba Lagi yang Gagal", "Simpan Laporan".
10. **Aksesibilitas WCAG 2.2 AA adalah syarat rilis, bukan tambahan**: setiap aksi drag punya alternatif non-drag (input X/Y/W/H, panah keyboard, tombol naik/turun di panel lapisan) sesuai SC 2.5.7 [4]; target klik minimum 24 × 24 CSS px [3]; status diumumkan lewat `role="status"`/`aria-live` [6]; kesalahan diidentifikasi dan disarankan perbaikannya [7].
11. **Bahasa Indonesia adalah bahasa utama, dengan istilah kunci yang konsisten** (lihat Bagian 8): *Tata Letak, Bidang, Kolom Data, Data Peserta, Pratinjau, Ekspor, Folder Tujuan, Penamaan Berkas, Jeda, Batalkan, Urungkan, Coba Lagi*.
12. **Privasi adalah fitur**: semua pemrosesan lokal, tanpa unggah ke server, tanpa telemetri isi data. Ini pembeda utama dari Canva Bulk Create/Certifier yang berbasis cloud [19][20].

**Keputusan yang perlu dikunci lebih awal (jangan ditunda):** (a) satuan internal & cara pembulatan, (b) daftar tipe bidang MVP, (c) apakah data boleh diedit di dalam aplikasi atau hanya dipetakan, (d) apakah arsitektur generate di Rust atau Web Worker, (e) format berkas proyek (`.cfproj`). Kelima hal ini memengaruhi hampir semua user story lain.

---

## 1. Ruang Lingkup, Pengguna, dan Prinsip UX

### 1.1 Persona ringkas

| Persona | Konteks | Kebutuhan utama | Titik gagal yang harus dicegah |
|---|---|---|---|
| **Panitia pelatihan kampus** (Rina, 21) | 120 peserta, desain dari Canva, data di Excel | Impor cepat, petakan 4 bidang, pratinjau 3 nama terpanjang, buat PDF | Bingung memetakan kolom; nama panjang terpotong; file menumpuk di folder yang salah |
| **Staf administrasi** (Pak Darto, 45) | 500+ surat keterangan aktif, data dari sistem akademik (CSV) | Alur berulang, nama berkas konsisten, laporan untuk arsip | CSV berpemisah `;`; NIM kehilangan nol di depan; data ganda; aplikasi freeze |
| **Guru/dosen** (Bu Sari, 38) | Sertifikat lomba/seminar, 30–80 siswa | Template siap pakai, bahasa sederhana, hasil rapi untuk dicetak | Istilah "bleed", "DPI", "z-order"; salah pilih ukuran kertas |
| **Pengurus komunitas** (Andi, 27) | Sertifikat sukarelawan, desain sendiri (PDF/PNG) | Unggah desain sendiri, data sederhana | Latar bergeser tanpa sengaja; QR mengarah ke URL salah |

**Implikasi:** UI harus mengasumsikan pengguna **tidak tahu** apa itu DPI, PPI, bleed, atau "koordinat". Semua konsep teknis harus diterjemahkan ke bahasa hasil ("kualitas cetak", "area terpotong", "posisi di halaman") dengan nilai default yang aman.

### 1.2 Jobs to be done

1. "Saat saya punya desain sertifikat dan daftar nama, saya ingin menghasilkan semua PDF dalam beberapa menit tanpa mengedit satu per satu, supaya acara saya siap."
2. "Saat nama peserta panjang-pendek, saya ingin yakin tidak ada teks yang terpotong atau tumpang tindih, supaya sertifikat terlihat profesional."
3. "Saat data saya berantakan, saya ingin tahu baris mana yang bermasalah dan apa yang harus diperbaiki, supaya saya tidak perlu memeriksa 300 PDF satu per satu."
4. "Saat saya harus mengulang proses yang sama bulan depan, saya ingin membuka proyek lama, menukar data, dan mengekspor lagi."

### 1.3 Sepuluh prinsip UX untuk produk ini

| # | Prinsip | Implikasi konkret di CertiForge |
|---|---|---|
| 1 | **Tampilkan hasil, sembunyikan mekanisme** | Pengguna mengetik "30 mm" atau menyeret; tidak pernah melihat pt/px/DPI sebagai satuan utama. Satuan lain ada di menu sekunder. |
| 2 | **Wizard, bukan kanvas bebas tanpa arah** | Stepper 4 langkah selalu terlihat; tombol berlabel spesifik ("Lanjut ke Data Peserta →") bukan "Berikutnya" generik [2]. |
| 3 | **Cegah kesalahan lebih baik daripada memperbaiki** | Kunci latar secara default; konfirmasi saat membatalkan/ menimpa; validasi sebelum ekspor; pratinjau dengan data nyata dan data terpanjang. |
| 4 | **Direct manipulation + alternatif keyboard setara** | Drag-and-drop didukung dengan handle, snap, dan bayangan saat diangkat [1]; setiap aksi drag punya alternatif keyboard/non-drag [4]. |
| 5 | **Umpan balik yang terlihat dan terdengar** | Setiap aksi memberi respons < 100 ms (visual) dan diumumkan lewat `aria-live` bila mengubah status [6]. |
| 6 | **Bahasa manusia, bukan kode error** | Pesan = apa yang terjadi + mengapa + apa yang bisa dilakukan + tombol aksi (lihat §8.4). |
| 7 | **Data pengguna itu sakral** | Data tidak diunggah, tidak dikirim ke telemetri, tidak dieksekusi (formula tidak dievaluasi di luar nilai tersimpan). Berkas tidak ditimpa tanpa izin. |
| 8 | **Bisa dibatalkan dan dilanjutkan** | Simpan otomatis, "Simpan & Keluar", Jeda/Lanjutkan/Batalkan batch, hasil parsial tetap ada [2]. |
| 9 | **Konsisten, dapat diprediksi** | Satu istilah untuk satu konsep; posisi tombol utama konsisten (kanan bawah); pintasan mengikuti konvensi Windows dan Figma [17]. |
| 10 | **Aksesibel dan inklusif secara default** | Kontras AA, target 24 px+, fokus terlihat, tidak bergantung warna, reflow saat zoom 200% / jendela sempit [3][5][8][9]. |

---

## 2. Model Mental & Alur Layar

### 2.1 Stepper utama

```
 (1) Tata Letak  ─────►  (2) Data Peserta  ─────►  (3) Pratinjau  ─────►  (4) Ekspor
     selesai ✓              aktif ●                   belum ○                belum ○
   unggah latar,         impor CSV/Excel,          cek baris nyata,       nama berkas,
   taruh bidang          petakan kolom,            fidelity PDF,          folder, progres,
   atur kertas           perbaiki kesalahan        data terpanjang        laporan
```

Aturan stepper:
- Klik langkah yang **sudah tercapai** boleh; langkah yang belum tercapai tidak bisa diklik, tetapi tooltip menjelaskan syaratnya ("Impor data terlebih dahulu").
- Langkah 1 wajib punya minimal 1 bidang terpetakan? Tidak: pengguna boleh memiliki template tanpa bidang data (dokumen statis massal). Namun **Ekspor** diblokir bila belum ada data (kecuali mode "1 dokumen"). Jelaskan di tombol: tooltip "Impor data peserta dulu untuk membuat PDF massal."
- Status tersimpan di proyek: `currentStep`, `furthestStep`.

### 2.2 Peta navigasi

```
Beranda ──► [Template Siap Pakai] ──► Editor (Langkah 1)
   │
   ├──────► [Buat Template Baru / Unggah Desain] ──► Dialog unggah ──► Editor (Langkah 1)
   │
   ├──────► [Buka Proyek Terakhir] ──► Editor / langkah terakhir
   │
   └──────► [Data Contoh] ──► Editor (Langkah 1) dengan data contoh dimuat

Editor (1) ⇄ Data (2) ⇄ Pratinjau (3) ⇄ Ekspor (4) ──► Dialog Proses ──► Layar Hasil
```

### 2.3 Layar 0 — Beranda

**Tujuan:** pengguna baru langsung tahu harus mulai dari mana; pengguna lama bisa membuka proyek dalam satu klik.

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  CertiForge                                                Bantuan (?)  ⚙    │
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  Buat sertifikat massal dari satu desain.                                    │
│  Impor data dari Excel/CSV, periksa hasilnya, lalu buat ratusan PDF sekaligus.│
│                                                                              │
│  ┌────────────────────────┐  ┌────────────────────────┐  ┌────────────────┐  │
│  │  + Buat Template Baru  │  │  ★ Mulai dari Template │  │  ↻ Proyek      │  │
│  │    Unggah desain Anda  │  │    Siap Pakai          │  │    Terakhir    │  │
│  │    (PNG, JPG, atau PDF)│  │    6 desain siap pakai │  │  sertifikat-   │  │
│  │                        │  │                        │  │  pelatihan     │  │
│  └────────────────────────┘  └────────────────────────┘  └────────────────┘  │
│                                                                              │
│  Template Saya (3)                                              Lihat semua  │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐                              │
│  │  [gambar]  │  │  [gambar]  │  │  [gambar]  │   Kartu: nama, ukuran kertas │
│  │  Piagam    │  │  Sertifikat│  │  Kartu     │   & orientasi, jumlah bidang, │
│  │  F4        │  │  A4 Lanskap│  │  A6        │   "Dibuka 2 hari lalu"        │
│  └────────────┘  └────────────┘  └────────────┘                              │
│                                                                              │
│  Semua data diproses di komputer Anda. Tidak ada data yang diunggah.         │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Kartu template** menampilkan thumbnail, nama, ukuran kertas, jumlah bidang; klik membuka editor; menu `⋮` berisi *Ganti nama, Duplikat, Ekspor…, Hapus* (dengan konfirmasi).
- **Empty state** (belum ada template) mengganti baris "Template Saya" dengan: *"Belum ada template. Mulai dari desain siap pakai atau unggah desain Anda sendiri."* dan dua tombol aksi.
- **Baris privasi** ditampilkan permanen di beranda dan di layar Ekspor (kepercayaan untuk staf admin dan guru).

### 2.4 Dialog unggah / template baru (Langkah 0 → 1)

```
┌───────────────────────────────────────────────────────────────────┐
│  Buat template baru                                           [×] │
│                                                                   │
│  ┌─────────────────────────────────────────────────────────────┐  │
│  │         Tarik desain ke sini, atau [Pilih Berkas…]          │  │
│  │         PNG, JPG, atau PDF (maks. 50 MB)                    │  │
│  └─────────────────────────────────────────────────────────────┘  │
│                                                                   │
│  Nama template: [ Sertifikat Pelatihan                ]           │
│  Ukuran kertas: [ F4 / Folio (215 × 330 mm)        ▾ ]            │
│  Orientasi:     (•) Potret   ( ) Lanskap                          │
│  [x] Sesuaikan ukuran halaman dengan berkas yang diunggah          │
│                                                                   │
│  Info: jika berkas adalah PDF, halaman 1 dipakai sebagai latar     │
│  (pilih halaman lain setelahnya).                                  │
│                                              [Batal]  [Buat Template]│
└───────────────────────────────────────────────────────────────────┘
```

Perilaku penting:
- **Deteksi ukuran dari berkas**: jika PDF, baca MediaBox halaman 1 → tawarkan "Gunakan ukuran dari PDF (210 × 297 mm = A4)". Jika gambar raster, hitung ukuran fisik dari metadata DPI **hanya sebagai saran**, lalu default ke F4; jika metadata 72 DPI, jangan menyimpulkan gambar "kecil" — itu hanya memengaruhi ukuran bawaan (lihat §3.13).
- Jika rasio aspek berkas ≠ rasio kertas, kanvas menampilkan latar dengan opsi **Isi Penuh (potong tepi, default)**, **Muat (ada margin)**, **Regangkan (tidak disarankan)** — dan *peringatan* "Desain akan terpotong ± 4 mm di kiri/kanan. Pilih 'Muat' atau ubah ukuran kertas." Jangan pernah memotong diam-diam.
- Template siap pakai: pilih dari galeri (kartu besar dengan pratinjau), lalu langsung membuka editor dengan bidang contoh yang sudah dipetakan ke data contoh.

### 2.5 Layar 1 — Editor Tata Letak

```
┌──────────────────────────────────────────────────────────────────────────────────┐
│ CertiForge   Sertifikat Pelatihan ▾   ● Tersimpan         [Pratinjau]  [Data Peserta →] │
├────────────────────┬───────────────────────────────────────────────┬───────────────┤
│ TAMBAH BIDANG      │  penggaris (mm)  0   10   20   30   40   50   │ INSPEKTUR     │
│  [T] Teks          │  ┌─────────────────────────────────────────┐  │ Bidang: Nama  │
│  [Tx] Teks Data    │  │                                         │  │ ┌───────────┐ │
│  [#] Nomor Otomatis│  │       (latar template — terkunci)       │  │ │ Posisi    │ │
│  [▣] Kode QR       │  │                                         │  │ │ X  30 mm  │ │
│  [▢] Gambar        │  │            ┌───────────────────┐        │  │ │ Y  92 mm  │ │
│  [✎] Tanda Tangan  │  │            │   Nama Peserta    │◄       │  │ │ W 150 mm  │ │
│                    │  │            └───────────────────┘        │  │ │ H  20 mm  │ │
│ LAPISAN            │  │               ▲ garis panduan            │  │ │ Rotasi 0° │ │
│  ┌──────────────┐  │  └─────────────────────────────────────────┘  │ └───────────┘ │
│  │ [kunci] Latar│  │     [Pas Layar]  [100%]   Zoom 75% ▾          │ ┌───────────┐ │
│  │ T  Nama      │  │                                               │ │ Teks      │ │
│  │ #  Nomor     │  │                                               │ │ Font    ▾ │ │
│  │ ▣  QR        │  │                                               │ │ Ukuran 24 │ │
│  │ ▢  Foto      │  │                                               │ │ Warna  █  │ │
│  └──────────────┘  │                                               │ └───────────┘ │
├────────────────────┴───────────────────────────────────────────────┴───────────────┤
│ X 30,0  Y 92,0 mm  │  W 150,0  H 20,0 mm  │  Satuan: mm ▾  │  [×] [×]  │ Zoom 75% ▾ │
└──────────────────────────────────────────────────────────────────────────────────┘
```

**Tata letak tiga panel** (kiri: tambah bidang + lapisan; tengah: kanvas; kanan: inspektur) adalah pola yang dikenal dari Canva/Figma/Certifier [17][20]. Bedanya: panel kiri atas berisi **daftar tipe bidang dalam bahasa hasil**, bukan alat gambar.

Perilaku kunci:
- **Menambah bidang**: klik item di panel kiri → bidang muncul di tengah area terlihat kanvas (bukan di 0,0) dengan ukuran default; langsung masuk mode edit teks untuk bidang teks; atau seret item ke posisi yang diinginkan (dengan alternatif keyboard: fokus ke item, tekan Enter untuk menaruh di tengah kanvas).
- **Seleksi**: klik memilih; Shift+klik menambah; seret di area kosong membuat kotak seleksi (marquee); Ctrl+A memilih semua bidang yang tidak terkunci. Bidang terpilih menampilkan 8 handle + titik rotasi; **area klik handle minimal 24 × 24 px** walau visualnya 8 × 8 px [3].
- **Edit teks**: klik ganda atau Enter membuka mode edit inline (contenteditable/textarea di posisi bidang); Esc atau klik di luar menyelesaikan edit (satu langkah undo).
- **Toolbar kontekstual** muncul di atas bidang terpilih saat ≥ 1 bidang dipilih: *Ratakan ▾, Bagikan Jarak ▾, Urutan ▾ (Ke Depan/Ke Belakang), Duplikat, Hapus*. Ini mempercepat alur tanpa membuka inspektur.
- **Inspektur** berisi accordion: *Posisi & Ukuran*, *Teks* (atau properti sesuai tipe), *Gaya*, *Data* (pengikatan kolom), *Lanjutan* (opacity, rotasi, kunci). Setiap perubahan langsung terlihat di kanvas dan tercatat di riwayat undo.
- **Status simpan**: "● Tersimpan" / "Menyimpan…" / "Gagal menyimpan — [Coba Lagi]" (jangan pernah hanya ikon tanpa teks).
- **Tombol utama kanan atas**: `[Data Peserta →]`; `[Pratinjau]` adalah tombol sekunder.

### 2.6 Layar 2 — Data Peserta

Layar ini terdiri dari tiga keadaan dalam satu halaman: **pilih sumber → petakan kolom → periksa data**. Pengguna boleh melompat ke "Periksa" kapan pun setelah impor.

**2.6.1 Keadaan A — belum ada data (empty state)**

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Langkah 2 · Data Peserta                                                    │
│                                                                              │
│               ┌──────────────────────────────────────────────┐               │
│               │   Tarik berkas CSV atau Excel ke sini,       │               │
│               │   atau [Pilih Berkas…]                       │               │
│               │   Format: .csv, .tsv, .xlsx  (maks. 20 MB)   │               │
│               └──────────────────────────────────────────────┘               │
│                                                                              │
│   Belum punya data?  [Gunakan Data Contoh]   [Unduh Templat CSV]             │
│                                                                              │
│   Tips: baris pertama jadikan judul kolom; satu baris = satu sertifikat;     │
│   hindari sel gabungan dan baris kosong.                                     │
└──────────────────────────────────────────────────────────────────────────────┘
```

**2.6.2 Keadaan B — pratinjau impor & opsi berkas**

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Langkah 2 · Data Peserta                                    [Ganti Berkas]  │
│  ┌─ Sumber data ──────────────────────────────────────────────────────────┐  │
│  │ peserta.xlsx · Sheet [ Peserta ▾ ] · 120 baris data · 6 kolom           │  │
│  │ Encoding [ Otomatis (UTF-8) ▾ ]   Pemisah [ Otomatis (;) ▾ ]           │  │
│  │ [x] Baris pertama adalah judul kolom   [x] Lewati baris kosong          │  │
│  └────────────────────────────────────────────────────────────────────────┘  │
│  Pratinjau 5 baris pertama:                                                  │
│  ┌────┬──────────────┬────────────────┬───────────────┬────────────┐          │
│  │    │ Nama         │ No. Sertifikat │ Tanggal       │ Foto       │          │
│  │ 1  │ Siti Rahma   │ CERT-001       │ 30/12/2026    │ siti.jpg   │          │
│  │ 2  │ Budi Santoso │ CERT-002       │ 30/12/2026    │ budi.jpg   │          │
│  └────┴──────────────┴────────────────┴───────────────┴────────────┘          │
│  Huruf terlihat rusak? [Coba encoding lain]   Kolom tidak terpisah? [Ubah pemisah]│
│                                                       [← Kembali] [Lanjut: Petakan →]│
└──────────────────────────────────────────────────────────────────────────────┘
```

**2.6.3 Keadaan C — pemetaan kolom**

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Langkah 2 · Data Peserta · Petakan kolom                 [← Ganti data]     │
│                                                                              │
│  BIDANG DI TEMPLATE (4)              KOLOM DATA (6)                  PRATINJAU│
│  ┌────────────────────────────┐      ┌──────────────────────────┐    Baris [3▾]│
│  │ Nama       ← [ Nama      ▾ ]│ ✓    │ A  Nama                  │   ┌────────┐│
│  │ Nomor      ← [ No. Sertif ▾ ]│ ✓    │ B  No. Sertifikat        │   │ Siti   ││
│  │ Tanggal    ← [ Tanggal   ▾ ]│ ✓    │ C  Tanggal               │   │ Rahma  ││
│  │ Foto       ← [ Foto      ▾ ]│ !    │ D  Foto                  │   └────────┘│
│  │ (tidak dipakai)            │      │ E  Instansi              │  [ ] Pakai  │
│  └────────────────────────────┘      │ F  Keterangan            │  data contoh│
│  [+ Tambah bidang data]              └──────────────────────────┘              │
│  ✓ 3 terpetakan · ! 1 perlu diperiksa: "Foto" berisi 2 jalur yang tidak ditemukan│
│                                          [← Kembali]  [Lanjut: Periksa Data →]│
└──────────────────────────────────────────────────────────────────────────────┘
```

- Pemetaan otomatis berdasarkan nama: normalisasi huruf kecil, buang spasi/underscore/tanda baca; kamus sinonim (`nama`↔`name`, `nim`↔`nomor_induk`, `no_sertifikat`↔`nomor`); jika ambigu, tampilkan saran dengan keyakinan ("Saran: Nama — 92% cocok") tetapi selalu bisa ditimpa.
- Baris pemetaan menampilkan **contoh nilai nyata** dari baris pertama yang tidak kosong di bawah nama kolom (mis. `Siti Rahma`), sehingga pengguna awam bisa memastikan pilihan tanpa tahu nama kolom teknis.
- Kolom data yang tidak dipakai tetap terlihat (tidak dihapus dari data, karena bisa dipakai token nama berkas, mis. `{instansi}`).
- Bidang non-data (teks statis, tanda tangan) tidak muncul di daftar pemetaan.

**2.6.4 Keadaan D — periksa & perbaiki data**

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Langkah 2 · Periksa Data · 120 baris                                         │
│  [!] 3 perlu diperbaiki   [i] 2 peringatan   [✓] 115 siap                    │
│  Tampilkan: (•) Baris bermasalah (5)   ( ) Semua baris        [Cari…        ]│
│  ┌────┬──────────────┬───────────────┬────────────┬───────────┬────────────┐  │
│  │ #  │ Nama         │ No. Sertifikat│ Tanggal    │ Foto      │ Status     │  │
│  ├────┼──────────────┼───────────────┼────────────┼───────────┼────────────┤  │
│  │ 5  │ Budi Santoso │ CERT-001      │ 30/12/2026 │ budi.jpg  │ ✓ Siap     │  │
│  │ 8  │ (kosong)     │ CERT-002      │ 30/12/2026 │ siti.jpg  │ ✕ Nama     │  │
│  │    │              │               │            │           │   kosong   │  │
│  │ 14 │ Andi         │ CERT-001      │ 31/02/2026 │ andi.jpg  │ ✕ Tanggal  │  │
│  │    │              │               │            │           │   tidak    │  │
│  │    │              │               │            │           │   valid    │  │
│  └────┴──────────────┴───────────────┴────────────┴───────────┴────────────┘  │
│  Detail baris 8:  Kolom "Nama" wajib diisi.                                  │
│  [Isi di sini…              ]  [Lewati baris ini]  [Simpan perubahan]         │
│  Aksi cepat: [Hapus spasi berlebih] [Rapikan tanggal] [Rapikan huruf]         │
│                                          [← Kembali]  [Lanjut: Pratinjau →]  │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Kesalahan (error)** memblokir baris dari generate kecuali pengguna memilih "Lewati baris ini" atau memperbaikinya. **Peringatan (warning)** tidak memblokir tetapi dicatat di laporan.
- Tabel memakai **virtualisasi baris** dan **inline editing**; perbaiki langsung di sel, bukan di dialog terpisah.
- "Aksi cepat" hanya melakukan transformasi aman yang dapat di-undo (trim spasi, normalisasi spasi ganda, rapikan kapitalisasi, parsing tanggal). Jangan pernah mengubah NIK/NIM/No. HP secara otomatis (nol di depan bisa hilang).
- Tombol `Lanjut: Pratinjau →` tetap aktif saat masih ada error, tetapi membawa badge jumlah ("3 perlu diperbaiki") dan pratinjau menampilkan peringatan; tombol generate di langkah Ekspor menonaktifkan baris bermasalah secara eksplisit (lihat §6).

### 2.7 Layar 3 — Pratinjau

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Langkah 3 · Pratinjau                         [Data Nyata •] [Data Contoh]   │
│  ┌──────────────────────────────────────────────┐  ┌───────────────────────┐  │
│  │                                              │  │ Peserta               │  │
│  │            [ halaman sertifikat ]            │  │ [ Siti Rahma    ▾ ]   │  │
│  │            Nama: Siti Rahma                  │  │ Baris 1 dari 117 siap │  │
│  │            No: CERT-001                      │  │                       │  │
│  │            QR: [gambar QR]                   │  │ Tampilan:             │  │
│  │                                              │  │ (•) PDF asli          │  │
│  │                                              │  │ ( ) Cepat (kanvas)    │  │
│  └──────────────────────────────────────────────┘  │                       │  │
│  [−] 75% [+]  [Pas Layar]  [100%]  [◀ Sebelumnya]  [Berikutnya ▶]            │
│  Mode: (•) Satu halaman  ( ) Semua halaman (gulir)                           │
│  Peringatan untuk baris ini: -                                               │
│                                              [← Tata Letak]  [Ekspor →]       │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Pemilih peserta** (dropdown "Untuk siapa?") memungkinkan melompat ke baris mana pun; ada tombol **"Baris dengan nama terpanjang"**, **"Baris pertama"**, **"Baris terakhir"**, dan **"Baris dengan peringatan"**.
- **Mode tampilan**: *PDF asli* (default; merender halaman PDF yang benar-benar dihasilkan) dan *Cepat (kanvas)* untuk berpindah baris dengan instan saat data besar.
- **Peringatan per baris** ditampilkan di bawah kanvas (mis. "Teks 'Nama' mengecil ke 14 pt pada baris ini", "Karakter '🎓' tidak didukung font").
- Jika belum ada data nyata, tampilkan pita: *"Pratinjau memakai data contoh karena belum ada data yang diimpor."* dengan tombol `[Impor Data]`.

### 2.8 Layar 4 — Ekspor

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Langkah 4 · Ekspor                                                          │
│  ┌─ Berkas keluaran ──────────────────────────────────────────────────────┐  │
│  │  (•) PDF — satu berkas per peserta    ( ) Gabungkan semua jadi satu PDF │  │
│  │  [x] Buat arsip ZIP  ·  Nama arsip [ Sertifikat-Pelatihan.zip        ] │  │
│  │  [x] Buka folder setelah selesai                                       │  │
│  └────────────────────────────────────────────────────────────────────────┘  │
│  ┌─ Penamaan berkas ──────────────────────────────────────────────────────┐  │
│  │  [ {nama} ] [ _ ] [ {nomor} ] [ .pdf ]           [+ Sisipkan token ▾]  │  │
│  │  Contoh: Siti Rahma_CERT-001.pdf · Budi Santoso_CERT-002.pdf            │  │
│  │  [!] 1 nama bentrok setelah pembersihan → otomatis diberi akhiran _2   │  │
│  └────────────────────────────────────────────────────────────────────────┘  │
│  ┌─ Folder tujuan ────────────────────────────────────────────────────────┐  │
│  │  D:\Sertifikat\2026\Pelatihan          [Ubah Folder…]                  │  │
│  └────────────────────────────────────────────────────────────────────────┘  │
│  117 peserta siap · 3 baris bermasalah akan dilewati.    [← Pratinjau]      │
│                                                   [Buat 117 PDF] (utama)    │
└──────────────────────────────────────────────────────────────────────────────┘
```

- Tombol utama menyebut **jumlah dan jenis**: "Buat 117 PDF", bukan "Ekspor" atau "Generate".
- Jika ada baris bermasalah, tombol membuka ringkasan singkat sebelum mulai: *"3 baris akan dilewati karena bermasalah. Lanjutkan membuat 117 PDF?"* dengan pilihan `[Kembali & Perbaiki]` / `[Tetap Buat 117 PDF]`.
- Folder tujuan: default `${Dokumen}/CertiForge/Ekspor/<Nama Template>` atau folder terakhir yang dipakai (ingat per proyek). Dipilih lewat dialog folder native [13].
- Sebelum mulai, cek folder: dapat ditulis? ada berkas bernama sama? (lihat §6.4 dan §6.5).

### 2.9 Dialog Proses Batch

```
┌──────────────────────────────────────────────────────────────┐
│  Membuat PDF…                                                │
│                                                              │
│  ██████████████████████████████░░░░░░░░░░░░░░  62%           │
│  74 dari 120 berkas selesai · perkiraan 40 detik lagi        │
│  Sedang diproses: Siti Rahma_CERT-074.pdf                    │
│                                                              │
│  [Jeda]   [Batalkan]                                         │
└──────────────────────────────────────────────────────────────┘
```

- Progres **determinate** (n/total) karena jumlah baris diketahui; ETA berbasis rata-rata bergerak 20 berkas terakhir, dibulatkan kasar ("± 40 detik lagi"); jika < 5 detik tampilkan "Hampir selesai…".
- **Jeda** menghentikan pengambilan antrean setelah berkas yang sedang dikerjakan selesai (bukan di tengah berkas) → status berubah "Dijeda — 74 dari 120 selesai" dengan tombol `[Lanjutkan]` dan `[Batalkan]`.
- **Batalkan** membuka konfirmasi: *"Hentikan pembuatan PDF? 74 berkas yang sudah selesai tetap tersimpan di folder tujuan."* `[Lanjutkan Membuat]` / `[Hentikan]`.
- Dialog tidak bisa ditutup dengan tombol `×`/Esc tanpa konfirmasi yang sama. Bila jendela aplikasi ditutup saat proses berjalan, tanyakan konfirmasi; jangan pernah membiarkan berkas setengah jadi.

### 2.10 Layar Hasil

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  [✓] Selesai — 117 dari 120 PDF berhasil dibuat                              │
│  Folder: D:\Sertifikat\2026\Pelatihan          [Buka Folder]   [Buat ZIP]    │
│                                                                              │
│  [!] 3 berkas gagal                                                          │
│  ┌────┬────────────────┬────────────────────────────┬──────────────────────┐ │
│  │ #  │ Nama           │ Berkas                     │ Alasan               │ │
│  ├────┼────────────────┼────────────────────────────┼──────────────────────┤ │
│  │ 8  │ (kosong)       │ —                          │ Nama wajib diisi     │ │
│  │ 14 │ Andi           │ —                          │ Tanggal tidak valid  │ │
│  │ 45 │ Rina Wijaya    │ Rina Wijaya_CERT-045.pdf   │ Foto tidak ditemukan │ │
│  └────┴────────────────┴────────────────────────────┴──────────────────────┘ │
│  [Coba Lagi yang Gagal]   [Simpan Laporan (CSV)]   [Selesai]                 │
└──────────────────────────────────────────────────────────────────────────────┘
```

- Jika semua berhasil: ilustrasi sederhana + *"120 PDF berhasil dibuat di D…\Pelatihan."* + `[Buka Folder]` (tombol utama), `[Buat ZIP]` (jika belum), `[Buat Lagi]`, `[Kembali ke Beranda]`.
- Laporan disimpan otomatis sebagai `laporan-ekspor-YYYYMMDD-HHmm.csv` di folder tujuan (opsional, dapat dimatikan) dan bisa diunduh manual.

### 2.11 Pintasan keyboard (Windows)

| Aksi | Pintasan | Catatan |
|---|---|---|
| Urungkan / Ulangi | `Ctrl+Z` / `Ctrl+Y` (atau `Ctrl+Shift+Z`) | Satu seretan = satu langkah undo; mengetik digabung per jeda 500 ms |
| Salin / Tempel / Potong | `Ctrl+C` / `Ctrl+V` / `Ctrl+X` | Tempel di tengah viewport dengan offset 5 mm dari aslinya |
| Duplikat | `Ctrl+D` | Offset +5 mm kanan-bawah; `Alt`+seret juga menduplikat |
| Hapus | `Delete` / `Backspace` | Tidak berlaku untuk latar terkunci |
| Pilih semua | `Ctrl+A` | Hanya bidang yang tidak terkunci |
| Geser 1 mm / 10 mm / 0,1 mm | Panah / `Shift`+Panah / `Alt`+Panah | Alternatif non-drag untuk memindahkan [1][4] |
| Ubah ukuran via keyboard | `Alt`+Panah saat fokus handle ukuran | Lihat pola DnD aksesibel Salesforce [10] |
| Seret kanvas (pan) | `Space`+seret, atau seret tombol tengah mouse | Roda mouse = gulir vertikal; `Shift`+roda = horizontal |
| Zoom | `Ctrl`+roda (di sekitar kursor); `Shift+1` Pas Layar; `Shift+0` 100%; `Shift+2` Zoom ke pilihan | Mengikuti konvensi Figma [17] |
| Simpan | `Ctrl+S` | Juga tersimpan otomatis |
| Bantuan pintasan | `?` atau `F1` | Dialog daftar semua pintasan |
| Batal / selesai edit | `Esc` | Menu atau konfirmasi terbuka → Esc menutupnya |
| Ganti nama bidang | `F2` | Di panel lapisan atau bidang terpilih |

Prinsip: **setiap pintasan punya padanan tombol/menu yang terlihat**; tidak ada fungsi yang hanya bisa diakses lewat pintasan. Semua pintasan ditampilkan di tooltip tombol terkait (mis. "Duplikat (Ctrl+D)").

---

## 3. Spesifikasi Kanvas & Tata Letak

### 3.1 Sistem koordinat & satuan

- **Satuan internal:** milimeter (mm) dengan presisi 0,01 mm. Semua posisi/ukuran bidang disimpan relatif terhadap **pojok kiri-atas halaman** (origin 0,0 = kiri-atas), sumbu X ke kanan, sumbu Y ke bawah (konsisten dengan CSS dan koordinat PDF setelah konversi `y_pdf = tinggi_halaman − (y_mm × 72/25,4)`).
- **Rotasi:** derajat searah jarum jam, berpusat di tengah kotak bidang.
- **Satuan tampilan:** pengguna dapat memilih `mm` (default), `cm`, `inci`, `pt`, `px` (96 px/in) di menu satuan; nilai di inspektur dikonversi otomatis. Ini penting karena sebagian desainer memakai inci/pt [12][25].
- **Semua properti geometris** (x, y, w, h, rotasi, radius sudut, ketebalan garis, padding, offset bayangan) disimpan dalam mm.

### 3.2 Tabel konversi dan presisi

| Besaran | Rumus | Contoh |
|---|---|---|
| mm → pt (PDF) | `pt = mm × 72 / 25,4` | 210 mm = 595,276 pt; 297 mm = 841,890 pt; 215 mm = 609,449 pt; 330 mm = 935,433 pt |
| mm → px CSS (96 dpi) | `px = mm × 96 / 25,4` | 210 mm ≈ 793,7 px; 297 mm ≈ 1122,5 px |
| pt → px CSS | `px = pt × 96 / 72` | 12 pt = 16 px; 24 pt = 32 px |
| px CSS → mm | `mm = px × 25,4 / 96` | 96 px = 25,4 mm |

- **Pembulatan:** simpan penuh di internal; konversi ke pt dan bulatkan ke 3 angka desimal (0,001 pt ≈ 0,00035 mm) hanya saat menulis perintah PDF. Jangan membulatkan ke bilangan bulat pt (galat 0,18 mm per bidang dapat menumpuk dan membuat pratinjau tidak cocok dengan hasil).
- **Ukuran halaman PDF** dihitung dari mm halaman, lalu `addPage([w_pt, h_pt])` [16].
- **Font:** ukuran disimpan dalam pt (konvensi tipografi); tinggi baris disimpan sebagai pengali (mis. 1,2) atau pt; jarak antarhuruf dalam pt atau per-mil (em). Di inspektur, tampilkan pt dengan padanan px di tooltip (mis. "24 pt ≈ 32 px").

### 3.3 Ukuran kertas, orientasi, margin, safe area, bleed

| Preset | Ukuran (mm) | Ukuran (pt) | Catatan |
|---|---|---|---|
| A3 | 297 × 420 | 841,89 × 1190,55 | ISO 216 [12] |
| **A4** | 210 × 297 | 595,28 × 841,89 | ISO 216 [12] |
| A5 | 148 × 210 | 419,53 × 595,28 | ISO 216 [12] |
| A6 | 105 × 148 | 297,64 × 419,53 | ISO 216 [12] |
| Letter | 215,9 × 279,4 (8,5 × 11 in) | 612 × 792 | Umum di Amerika Serikat [12] |
| Legal | 215,9 × 355,6 (8,5 × 14 in) | 612 × 1008 | [12] |
| **F4 / Folio** | **215 × 330** (default Indonesia) | 609,45 × 935,43 | Bukan ISO; sumber menyebut 210–216 × 330 mm [12] |
| Kustom | bebas 50–1000 mm | — | Validasi rentang; ingatkan jika > ukuran printer umum |

- **Orientasi**: Potret/Lanskap menukar lebar dan tinggi. Saat mengganti orientasi, tawarkan "Putar isi bidang 90°?" — jangan memindahkan bidang secara diam-diam.
- **Mengubah ukuran kertas** setelah bidang ditempatkan: dialog *"Ubah ukuran kertas?"* dengan pilihan **Pertahankan posisi (relatif ke kiri-atas)**, **Paskan ke tengah**, **Skalakan semua bidang agar proporsional**. Default: paskan ke tengah dengan skala dipertahankan (bukan skala paksa).
- **Margin & Area Aman**: pengguna dapat mengisi margin cetak (default 10 mm) dan melihat **batas area aman** (inset tambahan 5 mm dari margin) sebagai garis putus-putus; bidang yang melewati area aman diberi peringatan kuning (tidak memblokir).
- **Bleed (area lebih)**: default **0 mm**; opsi 3 mm (umum untuk cetak) [12] atau kustom 0–10 mm. Saat bleed > 0: halaman PDF diperbesar bleed di keempat sisi, latar diperluas/ digambar melewati tepi potong, dan **tanda potong (crop marks)** digambar di luar area trim (offset 3 mm, panjang 5 mm, tebal 0,25 pt). **Pratinjau harus menampilkan garis trim (area potong) dan area bleed** dengan label "Area terpotong".
- **Bingkai visual** di kanvas: area di luar halaman digelapkan (scrim) 40%, area bleed ditandai garis luar, area trim garis solid tipis.

### 3.4 Zoom & pan

- **Zoom awal** saat membuka editor: **Pas Layar** (setara Figma "Zoom to fit" [17]), bukan 100%.
- Rentang zoom 10%–800% (di bawah 25% teks disembunyikan diganti blok abu-abu untuk performa; di atas 400% render garis bantu detail).
- Zoom **berpusat di kursor** untuk `Ctrl`+roda; tombol `+`/`−` di pojok kanan bawah; menu dropdown berisi: Pas Layar (`Shift+1`), 100% (`Shift+0`), Zoom ke Pilihan (`Shift+2`), 50%, 75%, 100%, 150%, 200%, Pas Lebar Halaman.
- Indikator zoom selalu menampilkan persentase; tidak ada zoom gestur pinch tanpa alternatif tombol (SC 2.5.1).
- **Pan**: `Space`+seret, tombol tengah mouse, atau scrollbar. Kursor berubah menjadi "tangan" saat `Space` ditekan (signifier [1]).
- Saat zoom diubah, **titik fokus tidak melompat**; saat bidang dipilih lalu `Shift+2`, pilihan ditengahkan.

### 3.5 Penggaris & garis panduan (guides)

- **Penggaris horizontal & vertikal** dalam satuan terpilih (default mm), dengan tick 1 mm, label tiap 10 mm, dan penanda posisi bidang terpilih (highlight rentang).
- **Garis panduan** ditarik dari penggaris ke kanvas (drag-and-drop dengan ghost line + nilai posisi muncul di dekat kursor); alt: klik kanan penggaris → "Tambah garis panduan…" dengan input angka (non-drag, memenuhi SC 2.5.7 [4]).
- Garis panduan dapat dipindah, dihapus (seret keluar kanvas atau `Delete`), dikunci, dan **disembunyikan** (`Ctrl+;` atau toggle "Tampilkan garis panduan").
- Garis panduan **tidak ikut tercetak**; garis panduan halaman otomatis: tepi halaman, batas margin, batas area aman, tengah horizontal & vertikal.
- **Sprite petunjuk**: saat menyeret bidang, tampilkan koordinat X/Y di dekat kursor dan **jarak ke bidang tetangga** (spacing measurement) dalam mm.

### 3.6 Snapping & panduan pintar

- **Target snap:** tepi & pusat bidang lain (yang terlihat), tepi halaman, margin, area aman, garis panduan, kisi (opsional, jarak default 5 mm).
- **Ambang snap:** 6 px layar (dikonversi ke mm sesuai zoom, jadi terasa sama di semua zoom), dengan **daya tarik magnet** dan garis merah muda/berwarna aksen saat menempel (snap preview) [1].
- **Menonaktifkan sementara:** tahan `Alt` saat menyeret (atau `Ctrl` untuk menonaktifkan snap ke bidang lain); toggle "Tempel ke…" di menu kanvas dengan centang: *Garis panduan, Tepi halaman, Margin & area aman, Bidang lain, Kisi*.
- Saat dua bidang sejajar, tampilkan **panduan pintar** (smart guide) tipis dan indikator jarak yang sama.
- **Snap juga berlaku saat mengubah ukuran** (handle) dan **saat memutar** (snap 15° dengan `Shift`).

### 3.7 Memilih, memindahkan, mengubah ukuran

- **Signifier** [1]: kursor panah di atas bidang; kursor `move` (4 panah) saat hover; handle persegi kecil di 8 titik + titik rotasi di atas; outline aksen 2 px pada bidang terpilih; **bayangan/ghost** semi-transparan saat bidang diangkat; kursor `nwse-resize` dll. di handle [1].
- **Seret untuk pindah** (ambang 3 px sebelum dianggap drag agar klik tidak menggeser). Saat menyeret, tampilkan **badge X/Y** dan garis bantu.
- **Seret handle untuk ubah ukuran**; `Shift` mengunci rasio aspek (default terkunci untuk gambar/QR); `Alt` mengubah ukuran dari pusat; `Ctrl` (opsional) mengubah ukuran secara proporsional.
- **Rotasi** lewat handle rotasi (`Shift` = kelipatan 15°) atau input "Rotasi" di inspektur (derajat desimal).
- **Bidang terkunci** tidak bisa dipilih dengan klik/ marquee, tetapi bisa dipilih lewat panel lapisan untuk dibuka kuncinya.
- **Klik kanan** bidang: *Duplikat, Salin, Tempel, Ke Depan, Ke Belakang, Kunci, Sembunyikan, Hapus* + pintasan.
- **Touchpad/pen**: dukungan pointer events; target handle tetap ≥ 24 px [3].

### 3.8 Nudge & keyboard

- Panah = 1 mm, `Shift`+Panah = 10 mm, `Alt`+Panah = 0,1 mm. Jika beberapa bidang dipilih, semuanya bergerak bersama.
- Nudge berulang cepat digabung menjadi satu langkah undo (jendela 500 ms).
- Fokus keyboard pada bidang (dari panel lapisan atau `Tab`) menampilkan outline fokus; `Enter` masuk edit teks; `Esc` keluar.
- Screen reader mengumumkan: "Nama, bidang teks, terpilih, posisi X 30 milimeter, Y 92 milimeter, ukuran 150 kali 20 milimeter" saat seleksi berubah, dan nilai baru setelah nudge (debounce 300 ms) [1][10].

### 3.9 Multi-select, perataan, distribusi

- **Multi-select:** Shift+klik, marquee seret di area kosong, Ctrl+A. Badge "3 bidang dipilih" muncul di toolbar kontekstual.
- **Ratakan:** kiri, tengah horizontal, kanan, atas, tengah vertikal, bawah. Acuan: **bidang terakhir dipilih** (primary selection dengan outline lebih tebal) atau halaman — ditampilkan di menu ("Ratakan ke: Bidang terpilih ▾ / Halaman").
- **Bagikan jarak:** horizontal/vertikal (butuh ≥ 3 bidang); "Bagikan jarak" menyamakan celah antar bidang; "Bagikan pusat" menyamakan jarak antar pusat (opsional).
- Semua aksi perataan/distribusi tersedia di inspektur saat multi-select dan di toolbar kontekstual, serta lewat menu `Ratakan ▾`.
- Panduan pintar + indikator jarak membantu pengguna non-desainer mencapai kerapian tanpa memahami istilah "distribute" (label: "Samakan Jarak").

### 3.10 Urutan tumpukan (z-order) & panel lapisan

- **Urutan default saat menambah bidang:** paling atas. Latar selalu di posisi paling bawah dan terpisah dari daftar bidang biasa (lihat §3.13).
- **Aksi urutan:** Ke Depan (`Ctrl+Shift+]`), Maju Satu (`Ctrl+]`), Mundur Satu (`Ctrl+[`), Ke Belakang (`Ctrl+Shift+[`). Label Indonesia: **"Ke Depan", "Maju", "Mundur", "Ke Belakang"**.
- **Panel lapisan** menampilkan daftar bidang dari atas (paling depan) ke bawah; setiap baris: ikon tipe, nama, ikon mata (tampil/sembunyi), ikon kunci. Baris latar `🔒 Latar` terkunci di dasar daftar dan tidak bisa diseret.
- **Ubah urutan** dengan seret baris atau — sebagai alternatif non-drag [4] — tombol `↑`/`↓` pada baris yang sedang fokus keyboard, atau menu konteks. Setelah dipindah via keyboard, umumkan posisi baru ("Nama, posisi 2 dari 5").
- **Ganti nama** lewat klik ganda atau `F2` (default: nama kolom untuk bidang data, "Teks 1" untuk teks statis, "QR 1", dst.).
- Baris lapisan adalah **tombol/opsi yang bisa difokus** dan menampilkan status `aria-selected`; struktur pohon (`role="tree"`/`listbox`) agar dapat dinavigasi pembaca layar, dan berfungsi sebagai "daftar bidang aksesibel" pengganti kanvas.

### 3.11 Duplikat, salin-tempel

- `Ctrl+D` menduplikat bidang terpilih dengan offset +5 mm (x dan y), menamai otomatis "Nama (salinan)" lalu "Nama (salinan 2)"; duplikat langsung terpilih.
- `Alt`+seret menduplikat sambil menyeret (pola umum editor grafis).
- **Salin/tempel antar-template** (dalam aplikasi yang sama) mempertahankan pengikatan kolom berdasarkan nama kolom (jika ada).
- "Duplikat halaman"? Tidak relevan (satu halaman per template); multi-halaman adalah road map.

### 3.12 Undo/redo & riwayat

- Riwayat minimal **200 langkah** per proyek (in-memory + dipersist saat simpan); transaksi: satu seret = satu langkah; mengetik dalam satu bidang digabung per 500 ms; perubahan di inspektur per field = satu langkah (dengan penggabungan saat spinner/ketikan beruntun).
- `Ctrl+Z` / `Ctrl+Y`; tombol di toolbar (opsional) dengan status nonaktif yang jelas; label tooltip menyebut aksi ("Urungkan: Pindahkan Nama").
- **Simpan otomatis** (debounce 800 ms setelah perubahan, atau tiap 30 detik) ke berkas proyek; indikator "Menyimpan…/ Tersimpan"; jangan pernah mengunci UI saat menyimpan.
- Pemulihan: jika aplikasi tertutup paksa, saat dibuka tawarkan "Pulihkan perubahan terakhir pada [nama proyek]?".

### 3.13 Latar template & penanganan DPI/PDF

- **Sumber latar**: PNG, JPG/JPEG, PDF (halaman dipilih). WebP didukung bila dekoder tersedia; SVG tidak untuk latar (terlalu bebas; arahkan ke konversi PDF/PNG).
- **Latar selalu terkunci secara default** (badge "Terkunci" di panel lapisan). Untuk menggeser latar, pengguna harus membuka kunci secara eksplisit lewat ikon kunci atau menu "Buka kunci latar". Menggeser latar tanpa sengaja adalah kesalahan paling umum di editor jenis ini; kunci mencegahnya.
- **PDF sebagai latar:** sematkan halaman PDF apa adanya (vektor, teks, gradien dipertahankan) memakai `embedPage`/`embedPdf` pdf-lib dengan matriks skala/translasi agar pas dengan ukuran halaman [16]. Jangan merasterisasi PDF. Jika PDF multi-halaman: pemilih halaman (thumbnail) saat unggah dan di inspektur latar.
- **Gambar sebagai latar:** sematkan berkas asli (JPEG tetap JPEG, PNG tetap PNG) tanpa rekompresi; jika gambar jauh lebih besar dari kebutuhan cetak (mis. > 6000 px sisi terpanjang), boleh di-downscale sekali saat impor ke batas aman (mis. 4500 px) untuk menjaga berkas proyek dan PDF wajar, dengan pemberitahuan.
- **Resolusi efektif (PPI):**

  `PPI efektif = lebar_piksel ÷ (lebar_mm ÷ 25,4)`

  Contoh: gambar 600 px ditempatkan selebar 50 mm → `50 ÷ 25,4 = 1,97 in` → `600 ÷ 1,97 ≈ 305 PPI` (cukup untuk 300 PPI). Jika ditempatkan selebar 100 mm → ≈ 152 PPI (di bawah 300 PPI untuk cetak).
  - Ambang saran: **≥ 300 PPI** baik; **150–299 PPI** peringatan kuning ("Kualitas cetak bisa berkurang jika gambar diperbesar"); **< 150 PPI** peringatan oranye. Jangan memblokir ekspor — pengguna tetap boleh lanjut (mis. untuk layar).
  - Tampilkan PPI efektif di inspektur gambar dan di panel "Kualitas cetak" (lihat §3.14).
  - **Metadata DPI (72 vs 300) tidak boleh memengaruhi penempatan**: gambar yang dikunci rasio dan dipaskan ke kotak bidang selalu memakai jumlah piksel sebenarnya; metadata DPI hanya memengaruhi ukuran fisik bawaan saat gambar dijatuhkan ke kanvas tanpa kotak tujuan (dan itu pun hanya sebagai saran awal).
- **Crop/posisi gambar:** mode **Isi Penuh** (cover; default, memotong bagian luar kotak), **Muat** (contain; ada ruang kosong), **Regangkan** (fill; tidak disarankan untuk foto), plus **posisi fokus** (geser gambar di dalam kotak tanpa mengubah kotak). Untuk bidang dinamis (foto peserta) berlaku aturan yang sama per baris.
- **Latihan aman:** gambar yang gagal didekode saat unggah → pesan "Berkas gambar tidak dapat dibaca. Pastikan formatnya PNG atau JPG dan berkas tidak rusak." Jangan menambahkan latar kosong.

### 3.14 Panel "Kualitas cetak" (pemeriksa pra-ekspor)

Panel ringkas (dapat dibuka dari tombol di kanan atas editor atau otomatis di langkah Pratinjau) berisi daftar periksa dengan status:

| Pemeriksaan | Status baik | Peringatan |
|---|---|---|
| Resolusi latar | ≥ 300 PPI pada ukuran cetak | < 300 PPI: "Latar hanya 180 PPI pada ukuran ini. Cetak akan sedikit kabur." |
| Resolusi gambar bidang | ≥ 300 PPI untuk semua baris | Ada baris < 150 PPI |
| Area aman | Semua bidang di dalam area aman | n bidang melewati area aman / margin |
| Font & glyph | Semua karakter didukung font | Karakter tertentu tidak didukung (sebutkan karakter & font) |
| Teks meluap | Tidak ada overflow pada semua baris | n baris terpotong / mengecil di bawah ukuran minimum |
| Latar | Ada latar | Belum ada latar (hanya bidang di atas kertas putih) — info |

Ini adalah fitur pembeda yang sangat dihargai pengguna non-teknis: mereka tidak perlu tahu PPI, cukup melihat "Kualitas cetak: Baik untuk dicetak (300 PPI)". Untuk pengguna lanjutan, tampilkan angka.

### 3.15 Teknologi rendering (rekomendasi)

- **Kanvas editor**: latar dirender sebagai `<img>`/sematkan PDF (canvas/bitmap) di dalam wadah ber-transform; **bidang dirender sebagai elemen DOM terposisi absolut** (atau SVG) di atas latar, dengan koordinat `left/top/width/height` dalam px layar hasil konversi mm × zoom. Alasan: aksesibilitas bawaan (fokus, screen reader, seleksi teks), hit-testing gratis dari browser, dan delegasi event sederhana. Jumlah bidang realistis < 100 sehingga DOM sangat memadai.
- **Alternatif**: Konva/Fabric.js di atas `<canvas>` untuk editor dengan ribuan objek atau kebutuhan manipulasi piksel; namun keduanya memerlukan lapisan aksesibilitas terpisah (daftar DOM cermin) dan lebih sulit dibuat setara. Untuk MVP CertiForge, DOM/SVG lebih disarankan [24].
- **Render latar PDF di kanvas**: gunakan PDF.js untuk menggambar halaman PDF ke canvas latar pada zoom saat ini (render ulang dengan skala sesuai zoom, debounce) [24]. Simpan berkas PDF asli untuk ekspor.
- **Ekspor PDF**: `pdf-lib` di **Web Worker** (atau di Rust) memakai mesin tata letak yang sama dengan kanvas [16]. Pembuatan 1.000 PDF dijalankan berurutan/paralel terbatas di worker; Rust menangani penulisan berkas, ZIP, dan event progres (lihat §6.6).
- **Kinerja**: saat menyeret, perbarui hanya bidang terpilih dan panduan (jangan render ulang seluruh kanvas); pakai `requestAnimationFrame`; latar tidak di-render ulang saat menggeser bidang.
- **`prefers-reduced-motion`**: matikan animasi panel/dialog; transisi seleksi dan zoom tanpa easing panjang.

---

## 4. Taksonomi Bidang & Properti

### 4.1 Ikhtisar tipe bidang (MVP dan lanjutan)

| Tipe bidang | Sumber isi | Contoh penggunaan | Properti kunci | Prioritas |
|---|---|---|---|---|
| **Teks Statis** | Diketik langsung | Judul "SERTIFIKAT", "Diberikan kepada", nama acara | Font, ukuran, warna, perataan, auto-fit | P0 |
| **Teks Data** | Kolom data (`{nama}`, `{instansi}`) | Nama peserta, nama kegiatan, jabatan | Semua properti teks + pengikatan kolom + auto-fit | P0 |
| **Nomor Otomatis** | Generator berurutan | "No. 001/CF/XII/2026" | Prefix, sufiks, mulai, langkah, padding, reset per batch | P0 |
| **Kode QR** | Teks statis atau templat token (`https://sertif.id/{nomor}`) | Tautan verifikasi sertifikat | Ukuran, koreksi galat, warna, quiet zone, uji konten | P0 |
| **Gambar Dinamis** | Kolom berisi jalur berkas gambar | Foto peserta, logo instansi per baris | Pas (cover/contain), bingkai, bentuk (persegi/bulat), fallback | P0 |
| **Tanda Tangan / Stempel** | Berkas gambar statis (PNG transparan) | Tanda tangan ketua panitia, stempel | Opacity, ukuran, rotasi, kunci | P0 |
| **Barcode 1D** | Teks statis atau kolom | Nomor sertifikat (Code 128) | Simbologi, lebar modul, tinggi | P2 |
| **Bentuk / Garis** | Digambar di editor | Kotak latar teks, garis pemisah | Isi, garis tepi, radius, opacity | P1 |
| **Tanggal** (varian Teks Data) | Kolom tanggal | "30 Desember 2026" | Format masukan & keluaran, locale `id-ID` | P0 |
| **Angka** (varian Teks Data) | Kolom angka | Nilai, IPK, nominal | Pemisah ribuan/desimal, desimal, prefix/sufiks | P0 |

Catatan istilah: di UI, kedua tipe teks data (teks, angka, tanggal) dapat digabung sebagai **"Teks Data"** dengan panel *Format Data* yang muncul otomatis jika kolom terdeteksi bertipe Angka/Tanggal. Di spesifikasi internal tetap dibedakan agar validasi tepat.

### 4.2 Properti umum semua bidang

| Properti | Tipe nilai | Default | Keterangan |
|---|---|---|---|
| `id` | uuid | baru | Stabil sepanjang umur proyek (untuk undo & referensi) |
| `name` | teks | "Teks 1" / nama kolom | Ditampilkan di panel lapisan; unik (beri akhiran otomatis) |
| `type` | enum | — | Lihat §4.1 |
| `x`, `y` | mm (0,01) | tengah viewport | Pojok kiri-atas kotak bidang |
| `width`, `height` | mm | sesuai tipe | Kotak bidang (sebelum rotasi) |
| `rotation` | derajat | 0 | Searah jarum jam, pusat kotak |
| `opacity` | 0–100% | 100 | Berlaku untuk seluruh bidang |
| `locked` | bool | false (latar: true) | Terkunci = tidak bisa dipilih di kanvas |
| `visible` | bool | true | Sembunyi = tidak dirender/diekspor |
| `zIndex` | integer | berurutan | Urutan tumpukan; latar di bawah semua |
| `bindColumn` | string \| null | null | Nama kolom data (untuk bidang data) |
| `printable` | bool | true | Bisa dimatikan untuk bidang bantu (mis. catatan internal) |

### 4.3 Bidang teks (statis & data)

**Properti teks:**

| Properti | Nilai | Default | Catatan |
|---|---|---|---|
| Isi / `template` | string, dengan token `{nama_kolom}` opsional untuk teks statis campuran | "Nama Peserta" | Mendukung teks campuran: `"Diberikan kepada {nama} dari {instansi}"` |
| Font | keluarga + berkas font | ikut tema (mis. Liberation Serif / Inter) | Hanya font yang tersedia/di-embed; lihat §7.3 |
| Berat & gaya | Regular/Bold, Italic | Regular | Bold semu (faux bold) dihindari saat ekspor; gunakan berkas bold asli bila ada |
| Ukuran | pt, 4–400 | 24 pt | |
| Warna | hex + alpha | #000000 | Picker + input hex + eyedropper (opsional) |
| Perataan horizontal | kiri/tengah/kanan/justify | tengah | |
| Perataan vertikal | atas/tengah/bawah | tengah | |
| Tinggi baris (`lineHeight`) | pengali 1,0–2,5 | 1,2 | |
| Jarak antarhuruf (`letterSpacing`) | pt, −2…20 | 0 | |
| Transformasi huruf | tidak ada / KAPITAL / kapital kecil / Judul Setiap Kata / huruf kecil | tidak ada | "UPPERCASE" untuk nama di sertifikat lazim dipakai |
| Padding | mm (4 sisi) | 0 | Area teks di dalam kotak |
| Prefix / sufiks | string | kosong | Ditempel setelah format angka/tanggal atau setelah nilai kolom |
| **Auto-fit** | `none` / `shrink` / `wrap-shrink` / `truncate` | `wrap-shrink` untuk bidang data; `none` untuk judul | Lihat di bawah |
| Ukuran minimum auto-fit | pt | 10 pt | Batas bawah pengecilan |
| Overflow | `clip` / `allow-overflow-visual` | `clip` | Saat teks tidak muat, beri peringatan (jangan hilang diam-diam) |
| Nilai kosong / fallback | string | "" | Jika kolom kosong: tampilkan fallback (mis. "—") atau blok yang sama sekali dilewati untuk baris itu |

**Algoritma auto-fit (harus sama di kanvas dan ekspor):**

1. Bungkus teks menjadi baris-baris pada lebar kotak (dikurangi padding) dengan algoritma pemenggalan yang sama: pecah pada spasi, tanda hubung, dan titik; token yang lebih panjang dari baris dipecah paksa per karakter (fallback agar nama panjang tanpa spasi tidak meluap). Catatan: pemenggal bawaan pdf-lib hanya pada spasi (`defaultWordBreaks = [' ']`) sehingga butuh penanganan tambahan untuk tanda hubung dan kata panjang [16].
2. Hitung total tinggi = jumlah baris × tinggi baris × ukuran font. Jika melebihi tinggi kotak, kecilkan ukuran font (mis. langkah 0,5 pt atau penskalaan proporsional) hingga muat atau mencapai ukuran minimum.
3. Jika masih tidak muat pada ukuran minimum → tandai **overflow**; di kanvas tampilkan potongan dengan ikon peringatan kuning di pojok bidang; di validasi muncul peringatan *"Teks 'nama' tidak muat pada baris N. Perbesar kotak, aktifkan sesuaikan ukuran, atau persingkat teks."* Jangan pernah memotong tanpa pemberitahuan [18].
4. Mode `truncate`: potong dengan elipsis "…" setelah baris terakhir yang muat (hanya untuk pengguna yang sengaja memilih).

**Pengikatan kolom & teks campuran:**
- Bidang data mengikat **satu kolom utama** (`bindColumn`). Teks statis di sekitarnya memakai token `{nama_kolom}` lain; token yang tidak dikenal ditandai di inspektur sebelum ekspor ("Kolom 'intansi' tidak ditemukan — maksud Anda 'instansi'?").
- Template `{{` / `}}` untuk escape kurung kurawal literal.

**Panduan panjang teks:** default `wrap-shrink` + ukuran minimum 10 pt cocok untuk nama Indonesia (termasuk gelar seperti "Siti Rahma, S.Kom., M.T.") dan instansi panjang. Untuk bidang judul statis pakai `shrink` atau `none`.

### 4.4 Format angka & tanggal

**Angka:**
- Sumber: kolom bertipe Angka atau teks yang dapat diurai (mis. "1.250,50" atau "1,250.50").
- Deteksi pemisah: pengguna memilih *Gaya Indonesia (1.250,50)* atau *Gaya Internasional (1,250.50)*; default mengikuti locale aplikasi `id-ID`.
- Pengaturan: jumlah desimal (0–6), pemisah ribuan (`.` / `,` / spasi / tanpa), pemisah desimal (`,` / `.`), prefix (mis. `Rp `), sufiks (mis. ` poin`), nilai kosong → tampilkan "—" atau kosong.
- Jika sel tidak bisa diurai → **Kesalahan** baris: *"Nilai '12a' di kolom 'Nilai' tidak dapat dibaca sebagai angka."*

**Tanggal:**
- Sumber: tanggal Excel (serial number dengan sistem tanggal 1900 atau 1904 sesuai berkas), tanggal ISO `YYYY-MM-DD`, `DD/MM/YYYY`, `DD-MM-YYYY`, atau teks Indonesia umum (mis. "30 Desember 2026" — parsing terbatas & konservatif).
- **Aturan penting:** karena pengguna Indonesia menulis `30/12/2026` (dd/MM/yyyy), format masukan default yang ditawarkan adalah **dd/MM/yyyy**. Jangan pernah menebak secara diam-diam jika ambigu (mis. `03/04/2026`): jika kolom tidak terbaca sebagai tipe tanggal dari berkas Excel, minta pengguna memilih format masukan di UI.
- Format keluaran (preset): `30 Desember 2026` (default, locale `id-ID`), `30 Des 2026`, `30/12/2026`, `2026-12-30`, `Sabtu, 30 Desember 2026`, `Desember 2026`. Nama hari/bulan Indonesia dari tabel internal (tidak bergantung locale OS agar konsisten di semua mesin).
- Tanggal tidak valid (mis. `31/02/2026`) → **Kesalahan** dengan saran: *"Tanggal '31/02/2026' tidak valid. Bulan 2 hanya sampai tanggal 28/29."* [26]
- Prefix/sufiks juga berlaku, mis. `"Ditetapkan di Bandung, "` + tanggal.

### 4.5 Nomor otomatis / penomoran berurutan

Dipakai untuk nomor sertifikat berurutan tanpa harus ada kolomnya di data.

| Properti | Default | Keterangan |
|---|---|---|
| Prefix | `""` | Mis. `CERT-` |
| Sufiks | `""` | Mis. `/2026` |
| Nilai awal (`start`) | 1 | |
| Langkah (`step`) | 1 | |
| Padding | 3 | `001`, `0001`, dst. |
| Basis penomoran | urutan baris yang dibuat (hanya baris valid) | Opsi: "ikuti nomor baris di data" (baris yang dilewati ikut terhitung) |
| Reset | per batch (selalu) | Tidak disimpan antar-ekspor kecuali pengguna mengaktifkan "Lanjutkan dari ekspor terakhir" (simpan nilai terakhir di proyek) |
| Format angka | Indonesia (tanpa pemisah) | Mis. 1.240 → `1.240` opsional |

- Pratinjau langsung di inspektur: `CERT-001/2026`, `CERT-002/2026`, `…`.
- **Interaksi dengan penamaan berkas:** token `{nomor_otomatis}` dapat dipakai di nama berkas (menghasilkan nomor yang sama dengan bidang).
- Peringatan: jika `start`/nilai menghasilkan duplikat dengan kolom unik lain, tampilkan di validasi.

### 4.6 Kode QR & barcode

**Kode QR** (wajib untuk sertifikat modern; murah diimplementasikan mis. dengan pustaka `qrcode` → SVG/PNG):
- **Isi QR**: (a) *Teks/URL tetap* (sama untuk semua baris), atau (b) **templat dinamis** dengan token: `https://sertifikat.kampus.ac.id/verifikasi/{nomor}`. Token yang didukung: semua kolom data + `{nomor_urut}` + `{nomor_otomatis}`.
- **Uji konten**: di inspektur/validasi, tampilkan hasil resolusi untuk baris contoh: "Baris 3 → `https://…/verifikasi/CERT-003`" dan tombol "Tampilkan QR" untuk memindai dengan ponsel. Peringatan jika URL tidak memakai `https://`, kosong, atau mengandung spasi → *"Tautan QR berisi spasi. Periksa kembali."*
- Level koreksi galat: L/M/Q/H, default **M** (seimbang untuk QR yang dicetak dan mungkin tercetak di latar berwarna).
- Ukuran: sisi kotak (mm) minimal 15 × 15 mm; **quiet zone** (margin putih) 4 modul di sekeliling; modul minimum yang disarankan untuk cetak ± 0,4 mm (berikan peringatan bila QR < 20 mm dan isi panjang).
- Warna: gelap di terang (default hitam di putih); jika warna diubah, periksa kontras (peringatan bila kontras < 3:1 agar mudah dipindai).
- Saat ekspor, QR dibuat sebagai vektor (SVG → path PDF) bila memungkinkan agar tajam di semua ukuran.

**Barcode 1D (P2):** Code 128 untuk nomor sertifikat; properti tinggi batang, lebar modul, tampilkan teks di bawah. Jangan prioritaskan sebelum QR stabil.

### 4.7 Gambar dinamis & tanda tangan

**Gambar dinamis (foto):**
- Sumber: kolom yang berisi **jalur berkas** (absolut `C:\foto\budi.jpg` atau relatif terhadap folder data, mis. `foto/budi.jpg`) atau — opsional P2 — URL `https://` (diunduh saat ekspor dengan cache; offline-first berarti beri peringatan bila tidak ada internet).
- Normalisasi jalur: konversi `/` → `\` di Windows, selesaikan relatif terhadap folder berkas data, abaikan spasi awal/akhir. JANGAN mencoba menebak ekstensi jika berkas tidak ada (kecuali opsi "coba .jpg/.jpeg/.png" — dapat membingungkan; lebih baik laporkan).
- Ekstensi didukung: `.jpg`, `.jpeg`, `.png` (`.webp` jika dekoder tersedia). Berkas rusak/terlalu besar (> 25 MB) dilaporkan per baris.
- **Mode pas**: `cover` (default; isi kotak, potong kelebihan, jaga rasio), `contain` (seluruh gambar masuk, ada ruang kosong), `fill` (regangkan, tidak disarankan). Posisi fokus (tengah/atas/bawah/kiri/kanan; default tengah-atas untuk foto wajah).
- **Bentuk & bingkai**: persegi, persegi membulat (radius mm), elips/lingkaran; garis tepi (warna, tebal mm); latar belakang kotak (warna) untuk ruang kosong mode contain.
- **Fallback**: jika berkas tidak ditemukan → (default) **peringatan + baris dianggap bermasalah** (diblokir sampai diperbaiki/dilewati) ATAU opsi "lanjutkan tanpa gambar" (peringatan, baris tetap dibuat). Pilihan ada di pengaturan bidang: "Jika gambar tidak ditemukan: Blokir baris ini (disarankan) / Buat tanpa gambar".
- Validasi jalur di langkah Data: daftar baris yang berkasnya hilang, dengan tombol "Buka folder gambar" (jika semua hilang dari folder yang sama, indikasikan kemungkinan folder data salah tempat: *"Sebanyak 48 dari 120 foto tidak ditemukan. Apakah folder gambar berada di lokasi lain? [Pilih Folder Gambar…]"* — fitur penyelamat untuk pengguna yang memindahkan folder).

**Tanda tangan / stempel:**
- Berkas PNG transparan (disarankan) atau JPG; "hilangkan latar putih" opsional (threshold sederhana) dengan pratinjau sebelum terapkan.
- Properti: opacity (default 100%), ukuran tetap dalam mm, rotasi, mode pas (contain).
- Bisa dikunci (`locked`) agar tidak tergeser; tetap muncul di panel lapisan dengan ikon pena.
- PPI efektif dihitung seperti gambar lain (tanda tangan hasil pindai 300–600 PPI aman untuk ukuran 40–60 mm).

### 4.8 Bentuk & garis dekoratif (P1)

- Persegi panjang (dengan radius), elips, garis lurus. Properti: isi (warna + alpha), garis tepi (warna, tebal, gaya solid/putus-putus), radius, opacity, rotasi, z-order.
- Berguna untuk membuat "pita" nama atau kotak latar teks pada template siap pakai. Tetap dapat dikunci seperti latar.
- Tidak mendukung gradien atau bayangan di MVP (kompleksitas tidak sebanding untuk kebutuhan sertifikat).

### 4.9 Validasi bidang (ringkasan aturan)

| Kondisi | Tingkat | Pesan (contoh) | Efek |
|---|---|---|---|
| Kolom terikat tidak ada di data | Kesalahan tingkat proyek | "Bidang 'Nama' terikat ke kolom 'Nama Lengkap' yang tidak ada di data." | Blokir ekspor sampai dipetakan ulang |
| Nilai kosong di kolom yang dipakai | Kesalahan per baris | "Nama wajib diisi (baris 8)." | Baris dilewati |
| Nilai ganda pada kolom kunci | Peringatan (default) / Kesalahan jika pengguna menandai unik | "Nomor sertifikat 'CERT-001' muncul 2 kali (baris 5 dan 14)." | Pengguna memilih |
| Teks overflow (setelah auto-fit) | Peringatan | "Teks 'Nama' tidak muat pada 2 baris. Perbesar kotak atau aktifkan sesuaikan ukuran." | Tetap dibuat, tercatat di laporan |
| Karakter tidak didukung font | Peringatan (+ saran ganti font) | "Font 'Times New Roman' tidak memiliki karakter '🎓'." | Tetap dibuat (glyph diganti kotak) atau blokir jika pengguna memilih ketat |
| Gambar tidak ditemukan | Kesalahan (default) | "Foto untuk baris 45 tidak ditemukan: …\foto\rina.jpg" | Baris dilempar/ dilewati |
| QR berisi URL tidak valid | Peringatan | "Tautan QR tidak diawali https://" | Tetap dibuat |
| Tanggal/angka tidak dapat diurai | Kesalahan | lihat §4.4 | Baris dilewati |

### 4.10 Template siap pakai (paket bawaan yang disarankan)

Template bawaan mempercepat pengguna baru dan sekaligus mendemonstrasikan fitur. Masing-masing berisi latar (vektor/PDF atau PNG 300 DPI), contoh bidang terpetakan, dan data contoh 5 baris.

| Nama template | Kertas | Bidang yang sudah ada | Data contoh |
|---|---|---|---|
| **Sertifikat Pelatihan** | A4 lanskap | Judul, "Diberikan kepada", Nama (auto-fit), Instansi, Nama Kegiatan, Tanggal, Nomor Otomatis, Tanda Tangan 1–2, QR verifikasi | nama, instansi, nomor, tanggal |
| **Piagam Penghargaan** | F4 potret | Judul "PIAGAM", Nama, Kategori/Juara, Nama Lomba, Tanggal, Tanda Tangan + Cap | nama, juara, lomba, tanggal |
| **Sertifikat Kompetensi** | A4 potret | Nama, Nomor Registrasi, Kompetensi, Masa Berlaku, Foto, QR | nama, nomor, kompetensi, tanggal, foto |
| **Kartu Peserta / ID Card** | A6 potret atau Kustom 85,6 × 54 mm | Nama, Peran, Instansi, Foto (bulat), QR | nama, peran, instansi, foto |
| **Surat Keterangan Aktif** | A4 potret | Nama, NIM, Program Studi, Semester, Tahun Akademik, Nomor Surat, Tanggal, Tanda Tangan | nama, nim, prodi, semester |
| **Sertifikat Lomba** | A4 lanskap | Nama, Juara, Nama Lomba, Penyelenggara, Tanggal, Tanda Tangan | nama, juara, lomba, penyelenggara |

Kartu template siap pakai di beranda menampilkan label "Siap pakai · Data contoh tersedia". Pengguna dapat memilih "Gunakan dengan data saya" (langsung ke langkah Data) atau "Lihat & ubah desain" (buka editor).

---

## 5. Data Peserta

### 5.1 Format berkas, encoding, dan separuh masalah yang harus dicegah

| Aspek | Keputusan yang disarankan | Alasan / sumber |
|---|---|---|
| Format | `.csv`, `.tsv`, `.xlsx` (wajib); `.xls` lama → tolak dengan pesan "Simpan ulang sebagai .xlsx atau .csv" | `.xlsx` adalah format Excel modern; `.xls` biner membutuhkan parser terpisah |
| Ukuran berkas | Hingga 20 MB / 50.000 baris (peringatan di atas 10.000) | Cukup untuk kebutuhan kampus; menjaga memori |
| Encoding CSV | Deteksi otomatis: cek BOM UTF-8/UTF-16; coba UTF-8 ketat; jika gagal → Windows-1252 (umum dari Excel Indonesia). Pengguna dapat memilih manual dari daftar dan melihat pratinjau langsung | Excel di Windows sering menyimpan CSV sebagai ANSI/Windows-1252; "CSV UTF-8" menambahkan BOM [22][21] |
| Pemisah | Deteksi otomatis dari baris pertama yang memiliki > 1 kolom: `,`, `;`, `\t`, dan pipa. Tampilkan pilihan; jika hanya 1 kolom terdeteksi tampilkan peringatan + tombol saran "Titik koma (;)" | Excel dengan regional Indonesia memakai `;` sedangkan CSV RFC 4180 memakai koma [21][22] |
| Kutip | Sesuai RFC 4180: field berisi pemisah/baris baru/tanda kutip dibungkus `"` dan `"` di dalamnya di-escape `""`; dukung baris baru di dalam sel (multibaris) [21] | Nama dengan gelar dan alamat sering mengandung koma |
| BOM | Abaikan BOM UTF-8 pada nama kolom pertama (jangan sampai header pertama menjadi `\uFEFFNama`) | Jebakan klasik berkas Excel "CSV UTF-8" |
| Baris kosong | Dilewati otomatis (opsional dimatikan) dan dilaporkan: "3 baris kosong dilewati." | Data dari ekspor sistem sering punya baris kosong di akhir [20] |
| Baris judul | Opsi "Baris pertama adalah judul kolom" (default aktif). Heuristik: jika baris pertama seluruhnya teks dan tidak mengandung angka/tanggal, aktif; pengguna dapat mematikan dan memberi nama kolom otomatis "Kolom 1" | Data tanpa header tetap harus bisa diimpor |
| Header ganda/kosong | Kolom tanpa judul → "Kolom N"; header duplikat → otomatis "Nama (2)" dan beri tanda info | Menghindari pemetaan ambigu |
| Excel: sheet | Default sheet pertama yang berisi data; dropdown semua sheet; ingat pilihan terakhir | Banyak buku kerja punya sheet "Petunjuk" di depan |
| Excel: rumus | Baca **nilai tersimpan (cached value)** hasil hitungan Excel; jangan mengevaluasi rumus. Sel rumus tanpa nilai tersimpan → kosong + peringatan "Sel berisi rumus tanpa nilai tersimpan. Buka & simpan ulang di Excel." | Aman dan sesuai harapan |
| Excel: sel gabungan | Nilai diambil dari sel kiri-atas; beri peringatan "3 rentang sel gabungan terdeteksi. Nilai hanya dibaca dari sel pertama." | Sel gabungan adalah penyebab umum kolom bergeser [20] |
| Excel: tanggal | Konversi serial number memakai sistem tanggal buku kerja (1900 atau 1904) — jangan asumsikan 1900 | Jika salah, tanggal bergeser 4 tahun lebih maju |
| Nol di depan | Untuk CSV/TSV semua nilai dibaca sebagai teks; untuk Excel, sel bernomor disimpan dengan **format angka asli**; tampilkan NIM/NIK/no. HP sebagai teks (mis. `0012026`) dan jangan pernah memformat ulang dengan pemisah ribuan | Nol di depan hilang jika diubah ke angka |
| Angka besar | Nomor 16+ digit (NIK, rekening) wajib diperlakukan sebagai teks (Excel hanya presisi 15 digit → peringatan bila ada angka > 15 digit di sel numerik) | Presisi floating-point Excel terbatas |
| Keamanan | Jangan pernah mengeksekusi formula, makro, atau tautan dari berkas; `.xlsx` dibaca sebagai data murni; tidak ada evaluasi formula, tidak ada `DDE`, tidak ada unggah ke jaringan | Ini berkas dari pihak eksternal |
| Batas kolom | Hingga 200 kolom; kolom di luar batas diabaikan dengan peringatan | Seragam dengan Canva (150 kolom) dan lebih longgar [19] |

### 5.2 Alur impor langkah demi langkah (perilaku)

1. Pengguna menjatuhkan berkas atau memilih lewat dialog (`open` dengan filter `.csv,.tsv,.xlsx`).
2. Tampilkan indikator "Membaca berkas…" (dibatalkan jika > 5 detik dengan opsi Batalkan).
3. Tampilkan **ringkasan sumber**: nama berkas, sheet, jumlah baris data, jumlah kolom, encoding & pemisah terdeteksi.
4. Tampilkan **pratinjau 5 baris pertama** dalam tabel yang sama dengan tabel validasi (kolom sempit dipotong dengan elipsis + tooltip).
5. Pengguna dapat mengubah opsi (encoding, pemisah, header, sheet) dan pratinjau diperbarui langsung.
6. Tombol `Lanjut: Petakan Kolom →`. Jika belum ada bidang data di template, tawarkan: "Template ini belum punya bidang data. Tambahkan sekarang?" dengan saran bidang otomatis dari kolom (mis. kolom "Nama" → bidang Teks Data "Nama" ditempatkan di tengah kanvas).
7. Semua pengaturan impor disimpan di proyek, sehingga "Muat ulang data" berikutnya memakai opsi yang sama.

### 5.3 Pemetaan kolom (column mapping)

- **Antarmuka:** dua daftar berdampingan — kiri: bidang template (dengan ikon tipe), kanan: kolom data (dengan huruf kolom dan contoh 1–2 nilai). Setiap baris bidang memiliki dropdown/combobox "Pilih kolom data…" (dengan pencarian dan opsi "— Tidak dipakai —"), atau seret kolom ke bidang (dengan alternatif: klik kolom → klik bidang, pola "pilih lalu pilih"). 
- **Saran otomatis:** setelah data diimpor, jalankan pencocokan berbasis nama (skor 0–100) dan tampilkan hasil terbaik; bidang dengan keyakinan tinggi langsung terpetakan (ditandai `✓`), yang rendah dibiarkan kosong dengan saran ("Mungkin: No. Sertifikat"). Pengguna tetap harus bisa mengubah semuanya.
- **Status per bidang:** `✓ Terpetakan` / `! Perlu diperiksa` (tipe tidak cocok, kolom banyak kosong, jalur gambar tidak ditemukan) / `– Belum dipetakan`.
- **Tidak ada pemetaan wajib untuk semua bidang:** bidang data yang dibiarkan kosong akan memakai nilai fallback/teks default; tapi jika bidang itu punya isi kosong dan tidak ada fallback → peringatan.
- **Kolom yang tidak dipakai bidang** tetap tersedia untuk token nama berkas, QR, dan teks campuran. Tampilkan bagian "[x] Gunakan kolom lain untuk nama berkas & QR" atau cukup jelaskan di teks bantuan.
- **Kembali ke langkah sebelumnya** tidak menghapus pemetaan selama nama kolom masih sama (pencocokan ulang otomatis); jika nama kolom berubah, tampilkan "1 pemetaan perlu diperiksa ulang".
- **Memuat ulang data** (tombol "Muat ulang data" dengan berkas baru yang kolomnya sama): pemetaan & pengaturan dipertahankan, validasi dijalankan ulang. Ini alur utama pengguna berulang.

### 5.4 Tipe data dan deteksi

| Tipe | Deteksi | Penggunaan | Jebakan yang ditangani |
|---|---|---|---|
| Teks | default | Nama, instansi, nomor berkas | Leading zero dipertahankan; spasi ganda dirapikan? Jangan otomatis kecuali pengguna memilih "Rapikan spasi" |
| Angka | seluruh nilai tak kosong lolos parse angka | Nilai, IPK, nominal | Pemisah ribuan Indonesia vs internasional; angka 16+ digit → paksa Teks |
| Tanggal | seluruh nilai tak kosong lolos parse tanggal dengan format yang dipilih/dideteksi dari sel tanggal Excel | Tanggal terbit, masa berlaku | Tanggal ambigu (03/04) → jangan menebak, minta format |
| Jalur gambar | > 80% nilai berakhiran gambar yang dikenal (`.jpg/.jpeg/.png`) ATAU kolom terpetakan ke bidang Gambar | Foto | Jalur relatif vs absolut; garis miring terbalik |
| URL | dimulai `http://` atau `https://` | QR/tautan | Spasi di dalam URL |
| Kosong | semua nilai kosong | — | Peringatan "Kolom 'Foto' kosong untuk semua baris" |

- Pengguna dapat **menimpa tipe** per kolom di panel kanan ("Tipe data: Teks ▾") untuk kasus seperti kode pos `40123` atau nomor `0012`.
- Tipe memengaruhi validasi, kontrol input inline (tanggal → pemilih tanggal + teks; angka → keyboard angka), dan perataan default di tabel (angka kanan, teks kiri).

### 5.5 Validasi: kesalahan vs peringatan

| Tingkat | Arti | Contoh | Tindakan pengguna | Dampak ekspor |
|---|---|---|---|---|
| **Kesalahan** (merah) | Baris tidak dapat dibuat dengan benar | Nama kosong (wajib); tanggal tidak valid; gambar hilang (mode blokir); angka tidak terbaca | Perbaiki inline / ubah pemetaan / lewati baris | Baris dilewati (dengan konfirmasi) |
| **Peringatan** (kuning) | Baris bisa dibuat tetapi berisiko | Teks overflow setelah auto-fit; PPI gambar rendah; duplikat pada kolom non-unik; karakter tidak didukung font; QR < 20 mm; URL QR tidak HTTPS | Perbaiki atau abaikan | Baris tetap dibuat; dicatat di laporan |
| **Info** (biru/abu) | Catatan kualitas data | "5 baris kosong dilewati", "2 kolom tidak dipakai" | — | — |

**Aturan "wajib diisi":**
- Bidang teks data yang menjadi tulang punggung sertifikat (nama, nomor) sebaiknya ditandai **wajib** secara default bila kolomnya terpetakan, dapat dimatikan di inspektur ("Wajib diisi: saat nilai kosong, blokir baris").
- Default: semua bidang Teks Data wajib; pengguna dapat mematikan untuk bidang opsional (mis. "Keterangan").

**Pesan kesalahan** (lihat §8.4 untuk daftar lengkap):
- Selalu menyebut **nomor baris data** (bukan indeks 0) dan **nama kolom** yang ditampilkan, plus nilai bermasalah bila pendek.
- Sertakan saran perbaikan spesifik (SC 3.3.3) [26].
- Jangan menampilkan seluruh tumpukan error; maksimal 3 pesan ringkas per baris + "Lihat detail".

### 5.6 Tabel data & edit inline

- **Kolom tabel:** `#` (nomor baris data), kolom-kolom data sesuai urutan di berkas, `Status` (di kanan, sticky). Kolom `Status` menampilkan ikon + teks pendek (`✓ Siap`, `✕ Nama kosong`, `! Overflow`), bukan hanya warna [27].
- **Navigasi keyboard:** panah untuk berpindah sel, `Enter`/`F2` untuk edit, `Esc` batal, `Tab` sel berikutnya, `Ctrl+Home`/`Ctrl+End` awal/akhir. Grid diumumkan dengan peran tabel (`role="grid"`, `aria-rowcount`, `aria-colcount`, `aria-sort`).
- **Edit inline:** sel yang diedit menjadi input; setelah `Enter`/blur, nilai disimpan ke data sesi (bukan menimpa berkas sumber asli — tampilkan label "Perubahan hanya tersimpan di proyek ini") dan validasi baris dijalankan ulang.
- **Panel detail baris** (muncul di bawah tabel saat baris dipilih): semua masalah baris tersebut dalam bahasa manusia + tombol aksi: `[Perbaiki]`, `[Lewati Baris]` / `[Aktifkan Kembali]`, `[Lihat di Pratinjau]` (membuka langkah 3 pada baris itu).
- **Aksi massal** (dari bilah atas): `Rapikan spasi`, `Rapikan tanggal…`, `Hapus baris yang dilewati`, `Tandai semua peringatan sebagai diterima`. Semua aksi mengubah data sesi dan bisa di-undo (minimal sekali; idealnya riwayat 20 langkah terakhir untuk edit data).
- **Pencarian/filter:** kotak cari (menyaring di semua kolom), chip filter `Semua (120) · Bermasalah (5) · Peringatan (2) · Siap (115) · Dilewati (0)`, serta filter per kolom (opsional P2).
- **Baris dilewati:** tetap tampil redup (bukan hilang) dengan status "Dilewati — tidak akan dibuatkan PDF" dan tombol "Aktifkan kembali". Jumlah baris yang akan dibuat selalu terlihat: "117 dari 120 baris akan dibuatkan PDF".

### 5.7 Kinerja untuk 1.000+ baris

- **Virtualisasi tabel**: hanya merender ± 30–40 baris yang terlihat; gulir tetap 60 fps untuk 50.000 baris.
- **Validasi di Web Worker** (atau Rust): jalankan per batch 500 baris dengan progres halus; jangan memblokir UI. Hasil dikirim bertahap dan tabel diperbarui inkremental.
- **Pencarian/filter di worker** dengan debounce 200 ms; untuk 50.000 baris tetap di bawah 100 ms.
- **Pratinjau** tidak pernah merender semua baris sekaligus; hanya baris terpilih (mode PDF asli) atau baris terpilih + tetangga (mode kanvas). Tombol "Semua halaman" di pratinjau (gulir) memuat bertahap (lazy, per 20 halaman).
- **Ekspor**: antrean baris valid (maks. mis. 50.000); setiap berkas dibuat lalu ditulis dan objek gambar/font di-cache (font di-embed sekali per dokumen PDF, gambar didaftarkan ulang hanya jika berubah). Di Worker, `pdf-lib` membuat dokumen baru per baris; hindari menyimpan semua `Uint8Array` hasil di memori — kirim ke backend Rust untuk ditulis lalu lepaskan.
- **Anggaran waktu yang disarankan** (target, bukan janji): 1.000 sertifikat A4 dengan latar gambar 300 DPI + 4 bidang teks + QR selesai < 60 detik di laptop kelas menengah (SSD). Ukur dengan benchmark sintetis di CI dan tampilkan ETA yang realistis.
- **Indikator beban**: saat impor > 5.000 baris, tampilkan "Memproses 5.000 baris… 40%" dan izinkan pengguna tetap melihat langkah lain setelah selesai.

### 5.8 Data contoh, templat CSV, dan privasi

- **Data Contoh** bawaan: 5 peserta fiktif dengan variasi nama panjang/gelar, instansi panjang, tanggal, nomor, dan (opsional) tautan foto contoh. Tersedia tombol "Gunakan Data Contoh" di empty state dan "Ganti ke Data Contoh" di layar Data.
- **Unduh Templat CSV**: berkas `templat-data-certiforge.csv` (UTF-8 dengan BOM, pemisah koma; kolom `nama,nomor,tanggal,instansi,foto`) plus petunjuk singkat 3 baris di dalam komentar? — CSV tidak mendukung komentar; sediakan `panduan-data.md` atau tampilkan petunjuk di dialog. Sebutkan di dialog: "Buka di Excel, isi mulai baris kedua, simpan sebagai CSV UTF-8."
- **Privasi**: data peserta tidak pernah meninggalkan komputer. Jangan mencatat nilai data ke log aplikasi (hanya jumlah baris dan kode kesalahan). Jika fitur laporan crash dikirim, kecualikan data. Tampilkan pernyataan ini di Beranda, layar Data, dan Ekspor.
- **Penyimpanan**: data yang diimpor disimpan di dalam proyek (`.cfproj`) agar pengguna bisa melanjutkan; beri opsi "Jangan simpan data di proyek (minta impor ulang)" untuk data sensitif, dan jelaskan di dialog simpan. Hapus data proyek = data ikut terhapus.

---

## 6. Ekspor & Proses Batch

### 6.1 Pengaturan ekspor

| Pengaturan | Pilihan | Default |
|---|---|---|
| Format keluaran | PDF (P0); PNG (P2); JSON data? tidak | PDF |
| Susunan berkas | Satu PDF per baris (P0); Satu PDF gabungan (P0/P1); keduanya (P1) | Satu per baris |
| Arsip ZIP | Ya/Tidak; nama arsip (default `<NamaTemplate>-<YYYYMMDD-HHmm>.zip`) | Tidak (tombol Buat ZIP tersedia setelah selesai) |
| Metode kompresi ZIP | deflate level 6 (default); "Simpan tanpa kompresi" untuk PDF yang sudah terkompresi (lebih cepat) | deflate |
| Penamaan berkas | Templat token (§6.2) | `{nama}_{nomor}.pdf` (jika ada kolom nomor) atau `{nama}.pdf` |
| Folder tujuan | Dialog folder; default `Dokumen\CertiForge\Ekspor\<NamaTemplate>` | — |
| Jika berkas sudah ada | Tanya (default) / Timpa / Ganti nama otomatis / Lewati | Tanya sekali untuk semua |
| Buka folder setelah selesai | Ya/Tidak | Ya (hanya jika semua/ sebagian berhasil) |
| Simpan laporan otomatis (CSV) | Ya/Tidak | Ya |
| Metadata PDF | Judul (token), Penulis, Subjek, Kata kunci, Bahasa (`id-ID`) | Judul = Nama Template, Bahasa `id-ID` [16] |
| *(P1) Kualitas PDF* | Standar (default) — gambar dipertahankan; Kompresi kecil — downscale gambar ke 200 PPI | Standar |

### 6.2 Token penamaan berkas

- **Format:** teks bebas dengan token dalam kurung kurawal, ekstensi `.pdf` ditambahkan otomatis bila tidak diketik. Contoh: `Sertifikat_{nomor}_{nama}.pdf`, `{nomor_urut}_{nama}.pdf`, `{instansi}/{nama}.pdf` (subfolder diperbolehkan, P1).
- **Token yang didukung:**

| Token | Nilai | Contoh |
|---|---|---|
| `{nama_kolom}` | Nilai kolom data pada baris itu (nama kolom dinormalisasi: huruf kecil, spasi → `_`, hanya `a–z0–9_`) | `{nama}` → `Siti Rahma` |
| `{nomor_urut}` | Urutan berkas yang dibuat (1…N), dapat dipad dengan `:03` → `007` | `{nomor_urut:03}` → `007` |
| `{nomor_otomatis}` | Nilai bidang Nomor Otomatis untuk baris itu (termasuk awalan/akhiran) | `CERT-001` |
| `{tanggal}` | Tanggal hari ini (saat ekspor), `YYYY-MM-DD` atau `{tanggal:DD-MM-YYYY}` | `30-12-2026` |
| `{jam}` | Jam saat ekspor `HHmm` | `1432` |
| `{template}` | Nama template | `Sertifikat-Pelatihan` |
| `{kolom\|cadangan}` | Nilai kolom; jika kosong pakai teks cadangan (P1) | `{nama\|tanpa-nama}` |

- **UI penyunting token:** kotak teks dengan chip token yang bisa disisipkan (tombol `+ Sisipkan token ▾` menampilkan daftar kolom data + token bawaan); token yang dikenali dirender sebagai chip berwarna di dalam kotak (contenteditable dengan atomic chips) agar pengguna tidak salah ketik kurung kurawal. Alternatif sederhana MVP: input teks + tombol sisip + validasi langsung.
- **Validasi langsung:** token tak dikenal → garis bawah merah + pesan "Token `{nma}` tidak dikenal. Mungkin maksud Anda `{nama}`?"; kolom yang semua nilainya kosong → peringatan.
- **Pratinjau 3 nama berkas pertama** (atau 3 baris yang berubah) diperbarui saat mengetik, menggunakan **hasil sanitasi final** sehingga pengguna melihat persis nama yang akan muncul.
- **Ekstensi**: hanya `.pdf` (atau `.png` untuk format PNG); ekstensi lain ditolak dengan pesan jelas.
- **Nama berkas gabungan** (jika mode satu PDF): default `<NamaTemplate>.pdf`; token `{tanggal}` dsb. tetap boleh.

### 6.3 Sanitasi nama berkas (aturan Windows)

Fungsi `sanitizeFileName(input, {maxBaseLength: 120})` diterapkan setelah token disubstitusi, per segmen jalur (jika subfolder diizinkan):

1. **Ganti** karakter terlarang `< > : " / \ | ? *` dan karakter kontrol (kode 1–31, termasuk NUL) dengan `_` — atau hapus? Rekomendasi: ganti dengan `_` agar pemisah kata tidak hilang, lalu **rapikan** `_` berurutan menjadi satu dan buang `_` di awal/akhir [11]. Karakter `:` dari nama seperti "Sertifikat: Pelatihan" akan menjadi `Sertifikat_ Pelatihan`.
2. **Karakter non-cetak/spesial**: buang karakter format tak terlihat (zero-width, bidi override U+202A–U+202E) yang bisa membingungkan; pertahankan huruf Unicode (Latin beraksen, Arab, Mandarin, dll.) karena sistem berkas Windows mendukung Unicode [11].
3. **Rapikan spasi**: spasi berurutan → satu spasi; spasi di awal/akhir dihapus.
4. **Titik & spasi di akhir**: hapus semua titik dan spasi di ujung nama — Windows tidak mengizinkan nama berakhir dengan titik/spasi, dan `Nama..` membingungkan [11]. Titik di tengah dipertahankan (mis. `S.Kom`).
5. **Nama perangkat tercadang**: jika nama dasar (sebelum ekstensi) sama dengan `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9` (tidak peka huruf besar/kecil; juga berlaku untuk nama dengan ekstensi seperti `CON.pdf`), beri awalan `_` → `_CON.pdf` [11].
6. **Batas panjang**: nama dasar maksimal 120 karakter (atau 100 bila arsip ZIP juga dibuat, untuk menghindari batas jalur); ingat total jalur Windows warisan 260 karakter — total jalur = folder tujuan + nama berkas + ekstensi harus ≤ 240 karakter; jika melebihi, potong nama dasar (dengan mempertahankan ekstensi dan nomor urut di akhir) dan catat peringatan [11]. Jika subfolder dari token, panjang dihitung per segmen (maks. 80 karakter per segmen).
7. **Nama kosong**: jika hasil sanitasi kosong (mis. nama hanya berisi `***`), gunakan `tanpa-nama`.
8. **Karakter cadangan opsional:** ganti `\t`/baris baru (dari sel CSV multibaris) dengan spasi sebelum langkah 1 (baris baru bukan karakter terlarang di Windows, tetapi nama berkas multibaris tidak dapat digunakan).
9. **Jangan** menghapus huruf non-ASCII; jangan mengubah kapitalisasi nama (penamaan berkas peka tampilan; pengguna mungkin menginginkan `Siti Rahma`).
10. **Pengujian**: unit test untuk tabel karakter di atas + properti (idempoten: sanitasi dua kali = sanitasi sekali; tidak pernah menghasilkan nama terlarang; selalu ≤ batas).

Contoh:
| Input token | Hasil |
|---|---|
| `Siti Rahma` + `CERT-001` | `Siti Rahma_CERT-001.pdf` |
| `Budi: "Si Hebat"` | `Budi_ Si Hebat.pdf` (lihat catatan implementasi: `_ ` dirapikan menjadi `_`) |
| `A/B?C` | `A_B_C.pdf` |
| `CON` | `_CON.pdf` |
| `Nama. ` (spasi & titik di akhir) | `Nama.pdf` |
| `***` | `tanpa-nama.pdf` |
| `Rina\u202E` | `Rina.pdf` |

Catatan implementasi: setelah langkah 1–3, lakukan pembersihan `_ ` → `_` dan ` _` → `_` di batas bekas karakter terlarang agar hasil tidak janggal, lalu buang `_` di awal/akhir. Uji dengan kasus nyata ("Nama: Siti" → `Nama_Siti.pdf`).

### 6.4 Bentrok nama & duplikat

- **Bentrok nama berkas** dihitung **case-insensitive** (Windows case-insensitive [11]) setelah sanitasi, termasuk ekstensi: `siti.pdf` dan `Siti.pdf` bentrok. Setelah semua nama dihitung:
  - Default: beri akhiran `_2`, `_3`, … sebelum ekstensi (mis. `Siti Rahma.pdf`, `Siti Rahma_2.pdf`). Jika akhiran membuat panjang melebihi batas, potong nama dasar lebih lanjut.
  - Alternatif yang bisa dipilih pengguna (radio di panel Penamaan Berkas): "Tambahkan nomor urut" (default), "Gunakan `{nomor_urut}`" (jika token belum dipakai — tambahkan otomatis), "Lewati duplikat" (hanya baris pertama dibuat), "Batalkan ekspor" (jika ada bentrok).
  - Pratinjau harus menunjukkan **daftar bentrok** sejak awal: "2 nama berkas sama setelah pembersihan: 'Siti Rahma' (baris 3, 27). Akhiran _2 akan ditambahkan."
- **Duplikat data** (nilai kolom kunci sama) adalah masalah validasi data (§5.5) dan terpisah dari bentrok nama berkas; jangan dicampur.
- **Berkas yang sudah ada di folder tujuan:** sebelum mulai, pindai folder tujuan untuk nama yang akan dihasilkan (case-insensitive). Jika ada N bentrok, tampilkan dialog: *"12 berkas dengan nama yang sama sudah ada di folder tujuan."* Pilihan: **Ganti nama berkas baru (tambahkan `_2`)** (default, aman) · **Timpa berkas lama** · **Lewati baris tersebut** · **Batalkan**. Ingat pilihan selama ekspor itu. Jangan pernah menimpa berkas tanpa persetujuan eksplisit.
- **Nama folder/subfolder** dari token disanitasi dengan aturan yang sama (tanpa ekstensi, batas 80 karakter per segmen).

### 6.5 Folder tujuan & izin (Tauri 2)

- **Memilih folder:** gunakan `@tauri-apps/plugin-dialog` `open({ directory: true, multiple: false, title: 'Pilih folder tujuan' })` — API mengembalikan jalur folder yang dipilih [13]. Jangan meminta pengguna mengetik jalur manual (kecuali sebagai opsi lanjutan); jangan menebak izin dari dialog.
- **Lokasi default:** `Dokumen\CertiForge\Ekspor\<NamaTemplate>` (gunakan API `documentDir` dari `@tauri-apps/api/path` atau `known-folders` di Rust), fallback ke folder proyek atau `Unduhan`. Buat folder otomatis.
- **Uji tulis sebelum batch:** backend Rust menulis berkas uji kecil (mis. `.certiforge-tulis-uji.tmp`) lalu menghapusnya. Jika gagal → pesan manusiawi: *"Folder tujuan tidak dapat ditulis. Pilih folder lain (misalnya di Dokumen), atau minta izin dari administrator."* dengan tombol `[Pilih Folder Lain…]`. Jangan memulai batch lalu gagal di tengah.
- **Di mana penulisan dilakukan:** rekomendasi kuat — **lakukan semua penulisan berkas di backend Rust** (perintah `tauri::command` yang menerima daftar baris + folder, atau stream berkas dari frontend ke Rust untuk ditulis). Frontend hanya memanggil perintah. Dengan begitu kebijakan scope FS plugin tidak menjadi hambatan; jika frontend menulis langsung lewat `@tauri-apps/plugin-fs`, scope eksplisit (mis. `fs:allow-write-file` dengan `allow: [{ "path": "$DOCUMENT/**" }]`) wajib dikonfigurasi, dan jalur di luar scope akan gagal dengan `forbidden path` [14]. Mendukung pemilihan folder bebas dari dialog akan membuat scope statis tidak praktis; jadi backend Rust adalah pilihan yang tepat.
- **Buka folder setelah selesai:** `revealItemInDir(berkasPertama)` atau `openPath(folderPath)` dari `@tauri-apps/plugin-opener` (tersedia sejak 2.0.0) [15]. `revealItemInDir` memilih berkas di Explorer — lebih baik daripada hanya membuka folder. Untuk "Buka Folder" di layar hasil, gunakan `openPath(folder)`.
- **Path panjang:** jika total jalur > 240 karakter, tawarkan folder yang lebih pendek (mis. `D:\Sertifikat`) atau otomatis pangkas nama berkas sesuai §6.3.
- **Ruang disk:** sebelum mulai, perkirakan kebutuhan (mis. rata-rata 0,4–2 MB per PDF × jumlah baris; bisa diukur dari beberapa berkas pertama) dan bandingkan dengan ruang tersisa (`fs2::available_space`). Jika kurang → peringatan dengan angka: *"Ruang penyimpanan mungkin tidak cukup. Diperkirakan perlu 180 MB, tersedia 60 MB."*

### 6.6 Antrean, progres, ETA, jeda, batal, lanjut

**Model proses:**
1. Sebelum mulai: bangun **daftar pekerjaan** (baris valid + nama berkas final + status dilewati/error). Simpan sebagai rencana ekspor di memori.
2. Mulai: buat subfolder (jika perlu), lalu proses paralel terbatas: `workers = max(1, min(4, jumlah_cpu_logis - 1))` di backend Rust, atau Worker tunggal yang memanggil perintah tulis Rust per berkas. Paralelisme mempercepat I/O dan encoding.
3. Setiap pekerjaan: render PDF (mesin tata letak) → validasi ukuran → tulis ke `nama.pdf.part` (berkas sementara di folder tujuan) → `rename` atomik ke `nama.pdf` → kirim event `export://progress { selesai, gagal, total, saatIni, elapsedMs }`.
4. Event dikirim **dibatasi** (mis. setiap 100 ms atau setiap berkas, mana yang lebih jarang) agar UI tidak banjir. Progres dihaluskan di UI (animasi 200 ms).
5. **Jeda**: backend berhenti mengambil pekerjaan baru; pekerjaan yang sedang berjalan diselesaikan (atomik). Status `paused`.
6. **Lanjutkan**: lanjut dari indeks berikutnya.
7. **Batalkan**: konfirmasi → backend berhenti mengambil pekerjaan baru, menunggu yang berjalan selesai, menghapus berkas `.part` yang tertinggal, transisi ke layar hasil parsial (berhasil/gagal/dibatalkan). Berkas yang sudah selesai tidak dihapus.
8. **Selesai**: tutup rencana ekspor, tulis laporan CSV, tampilkan layar hasil.

**ETA:**
- Hitung dari waktu proses 20 berkas terakhir (setelah minimal 5 berkas): `sisa = (total - selesai) × rata_rata_ms_per_berkas`; bulatkan ke atas ke 5 detik terdekat; format: "± 40 detik lagi", "± 3 menit lagi".
- Tampilkan **persentase + n dari total** (jangan hanya persen); nama berkas yang sedang diproses; ringkasan kecepatan opsional ("± 12 berkas/detik") hanya di mode lanjutan.
- Jika 0 berkas selesai setelah 10 detik pertama (mis. latar PDF besar yang lambat di-parse), tampilkan "Menyiapkan…" alih-alih "± 99 menit lagi" dan **jangan** tampilkan ETA sebelum 5 berkas selesai.

**Ketahanan:**
- **Memori**: jangan menahan semua PDF di memori. Render → tulis → lepas. Untuk mode gabungan, gabungkan bertahap (append halaman) atau simpan sementara.
- **Berkas `.part`**: jika aplikasi crash, `.part` yatim dibersihkan saat ekspor berikutnya di folder yang sama (hanya pola `.certiforge-*.part`).
- **Penguncian berkas**: jika berkas tujuan sedang dibuka di aplikasi lain (mis. dibuka di Adobe Reader sehingga gagal ditimpa/di-rename), laporkan per baris: *"Berkas sedang digunakan aplikasi lain"* dan lanjutkan baris berikutnya; jangan gagalkan seluruh batch.
- **Kegagalan sistematis**: jika 3 kegagalan berturut-turut dengan alasan yang sama (mis. folder tidak dapat ditulis, disk penuh), hentikan antrean dan tampilkan dialog dengan alasan + saran, bukan 120 baris error yang sama.
- **Lanjutkan setelah aplikasi ditutup (P2)**: simpan rencana ekspor + status di folder `.certiforge-state.json` di folder tujuan agar bisa dilanjutkan setelah restart. Minimal P1: "Coba Lagi yang Gagal" bekerja dalam sesi yang sama.

**Pengumuman aksesibilitas:** dialog progres memakai `role="dialog"` dengan `aria-labelledby`; ringkasan progres diumumkan lewat live region `polite` hanya pada tonggak tertentu (0%, 25%, 50%, 75%, 100%) atau perubahan status (dijeda, dilanjutkan, dibatalkan, selesai) — bukan setiap berkas [6].

### 6.7 Laporan hasil

- **Layar hasil** (§2.10) memuat: ringkasan angka besar (berhasil, gagal, dilewati, dibatalkan), jalur folder + `[Buka Folder]`, `[Buat ZIP]` (jika belum), tabel kegagalan (baris, nama bila ada, nama berkas, alasan), dan aksi: `[Coba Lagi yang Gagal]`, `[Simpan Laporan (CSV)]`, `[Selesai]`.
- **Berkas laporan CSV** (UTF-8 dengan BOM, pemisah koma agar bisa dibuka di Excel Indonesia tanpa salah kolom): kolom `baris,status,berkas,alasan,nama` (`status` ∈ `berhasil | gagal | dilewati | dibatalkan`). Alasan memakai kalimat yang sama dengan UI.
- **Nama berkas laporan**: `laporan-ekspor-<NamaTemplate>-<YYYYMMDD-HHmm>.csv` di folder tujuan (jika pengguna tidak mengubah pengaturan), plus opsi "Unduh/Simpan ke…".
- **Coba Lagi yang Gagal**: hanya memproses baris berstatus `gagal` (mis. setelah pengguna memindahkan folder foto atau menutup berkas yang terkunci), memakai nama berkas final yang sama; jika berhasil semua, layar diperbarui menjadi "Semua 120 PDF berhasil dibuat." — perilaku ini memenuhi prinsip pemulihan kesalahan.
- **ZIP**: dibuat dari berkas yang berhasil; jika ada yang gagal, tanyakan "Buat ZIP dari 117 berkas yang berhasil?" Jangan pernah memasukkan berkas gagal/dilewati.

### 6.8 Mode gabungan (satu PDF) — catatan khusus

- Jika pengguna memilih "Gabungkan semua jadi satu PDF": satu dokumen dengan N halaman (urutan baris), nama berkas dari kotak "Nama berkas PDF gabungan", tanpa token per baris (token yang memakai kolom data ditolak dengan pesan jelas).
- Halaman diambil dari render tiap baris. Jika salah satu baris gagal, halaman itu dilewati dan dicatat di laporan (nomor halaman tidak bergeser).
- P1: opsi "Beberapa berkas, N halaman per berkas" (mis. 10 sertifikat per PDF) untuk kebutuhan cetak per kelas.
- Untuk arsip besar (mis. 1000 halaman), peringatkan waktu proses dan ukuran berkas.

---

## 7. Pratinjau & Fidelitas WYSIWYG

### 7.1 Dua lapis pratinjau

| Lapis | Kapan | Cara kerja | Kelebihan | Keterbatasan |
|---|---|---|---|---|
| **Kanvas editor** (live) | Saat mengedit (Langkah 1) | Bidang DOM + latar (gambar/PDF.js) di atas wadah ber-transform | Instan (< 16 ms), dapat diedit, aksesibel | Rasterisasi font & antialiasing browser sedikit berbeda dari penampil PDF |
| **Pratinjau PDF asli** | Langkah 3 (default) | Generate PDF untuk 1 baris dengan mesin ekspor yang sama, lalu render halamannya dengan PDF.js di `<canvas>` | Identik dengan berkas yang akan dikirim ke pengguna (pemenggalan baris, pembulatan, QR, font) | Butuh ± 50–300 ms per baris; navigasi cepat memakai debounce/cache |
| **Mode Cepat** | Langkah 3 (opsional) | Render ulang bidang di kanvas dengan mesin tata letak yang sama, tanpa serialisasi PDF | Berpindah baris instan untuk data besar | Tidak menangkap perbedaan rasterisasi PDF |

Rekomendasi: default Langkah 3 ke **PDF asli**; mode Cepat ditawarkan sebagai toggle ("Tampilan: PDF asli / Cepat") dan otomatis dipakai saat pengguna menekan & menahan tombol panah untuk berpindah baris cepat. Cache hasil render PDF per (baris, hash template) agar kembali ke baris sebelumnya instan.

### 7.2 Satu mesin tata letak untuk kanvas dan PDF

- Buat modul `layout(template, row) → LayoutPage` (fungsi murni, tanpa DOM) yang mengembalikan daftar primitif terposisi: `{ kind: 'text', lines: [...], font, size, x, y, ... }`, `{ kind: 'image', ... }`, `{ kind: 'qr', matrix }`. Modul ini **tidak tahu** apakah hasilnya dirender ke DOM atau PDF.
- **Renderer DOM** (kanvas & mode cepat) mengubah `LayoutPage` menjadi elemen (teks memakai elemen berposisi absolut per baris atau CSS `white-space: pre`; gambar memakai `<img>`; QR memakai SVG).
- **Renderer PDF** (`pdf-lib`) mengubah `LayoutPage` yang sama menjadi `drawText`, `drawImage`, `drawSvgPath` dengan koordinat terkonversi.
- Dengan arsitektur ini, perbedaan yang tersisa hanyalah rasterisasi font (browser vs penampil PDF) dan pembulatan koordinat — keduanya diselesaikan oleh Pratinjau PDF asli dan aturan pembulatan (§7.4).
- **Pemenggalan baris** dihitung di mesin tata letak memakai **metrik font yang sama** (lebar advance glyph dari berkas font, bukan `measureText` browser), sehingga keputusan wrap/auto-fit identik di kanvas dan PDF.
- **Uji emas (golden tests):** render 20 kasus uji (nama sangat panjang, tanpa spasi, dengan gelar, karakter khusus, emoji, teks multibaris) di dua jalur dan bandingkan posisi tiap baris (toleransi 0,1 mm) serta hasil render PDF (visual diff) terhadap berkas referensi di CI.

### 7.3 Font: embedding, fallback, dan glyph yang hilang

- **Font yang tersedia** harus berupa berkas font yang **disertakan aplikasi** (open source, mis. Liberation Serif/Sans, Inter, Noto Sans, atau font sistem Windows yang boleh disematkan) atau font yang diunggah pengguna (TTF/OTF). Jangan pernah menulis "Times New Roman" sebagai nama font di PDF lalu berharap penampil menggantinya: penampil bisa berbeda dan mojibake [16][18].
- **Embedding**: daftarkan `fontkit` (`PDFDocument.registerFontkit`) lalu `embedFont(bytes, { subset: true })` untuk TTF/OTF [16]. Untuk font standar PDF (Helvetica, Times-Roman, Courier) gunakan `StandardFonts` hanya untuk font bawaan tanpa berkas — tetapi font standar hanya mendukung encoding WinAnsi (tidak semua karakter Indonesia/Unicode) → **jangan andalkan untuk teks data pengguna**; selalu sematkan berkas font sungguhan.
- **Subset** menyematkan hanya glyph yang dipakai, sehingga ukuran PDF tetap kecil; lakukan subset per dokumen (karena tiap baris bisa memakai karakter berbeda) atau pre-subset superset (semua glyph dari semua baris yang akan diekspor) untuk kecepatan.
- **Huruf Indonesia** seperti `é`, `ü` untuk nama asing, atau tanda baca `–`, `—`, `“ ”`, `’` umumnya didukung font Latin modern. **Emoji** (🎓) dan simbol tertentu biasanya tidak ada di font teks; tangani sebagai berikut:
  1. Saat font dipilih/teks diketik di kanvas: periksa ketersediaan glyph (`font.hasGlyphForCodePoint`). Untuk glyph hilang, tampilkan **peringatan inline** di inspektur/validasi: *"Font 'Liberation Serif' tidak memiliki karakter '🎓' (baris 12). Ganti font atau hapus karakter tersebut."* — bukan sekadar kotak kosong.
  2. Di kanvas: tampilkan glyph dengan `.notdef` bergaris bawah/merah muda agar terlihat jelas (bukan kotak identik dengan teks biasa).
  3. Kebijakan ekspor: default **tetap buat** dengan glyph pengganti dan catat di laporan; opsi ketat "Blokir baris dengan karakter tak didukung".
  4. **Fallback otomatis**: hanya untuk font yang secara eksplisit merupakan "font dengan fallback" (mis. daftar font: Liberation Serif → DejaVu Serif untuk glyph yang hilang). Fallback otomatis antarfont untuk sebagian glyph harus disertai tahu bahwa metriknya berbeda; untuk MVP, lebih aman memberi peringatan daripada fallback diam-diam yang mengubah tampilan. Jika diterapkan, fallback harus dilakukan oleh mesin tata letak (bukan oleh penampil) agar WYSIWYG.
- **Font pengguna**: unggah TTF/OTF → validasi dengan fontkit (bisa dibaca, lisensi penyematan `fsType` mengizinkan) → simpan di proyek (atau referensikan jalur berkas). Jika lisensi tidak mengizinkan penyematan (restricted), tolak dengan pesan yang menjelaskan.
- **Ketebalan & miring**: gunakan berkas Bold/Italic yang sebenarnya bila ada; hindari bold semu (stroke) di PDF karena hasilnya buruk saat dicetak. Jika keluarga font tidak punya Bold, tawarkan font lain atau bold semu dengan peringatan.

### 7.4 Koordinat & pembulatan

- Simpan `x, y, w, h` dalam mm sebagai bilangan pecahan dengan presisi 0,01 mm (atau 0,001 mm untuk perhitungan turunan). Jangan menyimpan hasil konversi px layar ke mm yang sudah dibulatkan (mis. hasil drag 14,33 mm dibulatkan 14 mm → bidang "melompat" saat zoom diubah).
- Konversi final ke PDF: `pt = round(mm * 72 / 25.4, 3)`. Untuk teks, posisi baseline di PDF = `y_atas_kotak + padding_atas + ascent_font × ukuran`; pastikan ascent/descent diambil dari metrik font yang sama (fontkit) dengan yang dipakai merender baris di kanvas.
- **PDF Y-axis terbalik**: `y_pdf = pageHeightPt - y_mm * 72 / 25.4 - tinggi_pt` untuk kotak; untuk baseline: `y_pdf = pageHeightPt - (y_mm * 72/25.4 + baselineOffsetMm * 72/25.4)`.
- **Rotasi**: gunakan matriks transformasi PDF `rotate(deg)` di sekitar titik pusat kotak; di DOM `transform: rotate(deg)` dengan `transform-origin: center`. Pastikan arah putaran sama (searah jarum jam untuk nilai positif).
- **Lebar halaman**: gunakan nilai pt yang dihitung dari mm (bukan konstanta bulat 595/842) agar bidang yang menempel di tepi kanan benar-benar menempel [16].
- **Toleransi**: selisih posisi yang dapat diterima antara pratinjau kanvas dan PDF asli: ≤ 0,2 mm untuk teks satu baris, ≤ 0,5 mm untuk multi-baris (karena pembulatan antar-baris).
- **Konten di luar halaman**: bidang yang melewati tepi halaman dipotong oleh batas halaman PDF (tidak error). Beri peringatan di validasi: "Bidang 'Judul' keluar dari area halaman (4 mm di kanan)." Kecuali bleed diaktifkan dan bidang berada di area bleed (latar).

### 7.5 Gambar & resolusi efektif di ekspor

- Sematkan gambar dengan resolusi asli (tanpa downscale default); `embedJpg` untuk JPEG, `embedPng` untuk PNG [16]. Untuk PNG ber-alpha (tanda tangan, bentuk), pertahankan transparansi.
- Hindari mengonversi JPEG → PNG atau sebaliknya; hindari menggambar ulang latar dari kanvas (screenshot) — selalu sematkan berkas asli.
- **PNG besar** (mis. latar 6000 × 4000 px) memperlambat embedding per baris. Cache objek gambar yang sama di satu dokumen; untuk PDF per baris, setiap dokumen tetap perlu menyematkan gambar (ukuran berkas membesar). P1: opsi "kompresi kecil" yang men-downscale gambar ke batas PPI target (mis. 300 PPI pada ukuran penempatan) sebelum embedding.
- **QR** digambar sebagai vektor (path) sehingga tetap tajam saat dicetak; jika implementasi memakai raster, ekspor QR minimal 600 px per sisi (setara 300 DPI untuk 50 mm) dan hindari smoothing.
- **Pratinjau PDF asli** merender PDF pada zoom yang diminta dengan `devicePixelRatio` dari PDF.js sehingga tajam di layar HiDPI.

### 7.6 Daftar uji fidelitas (wajib sebelum rilis)

1. Nama dengan gelar panjang: `Prof. Dr. Siti Rahma Wulandari, S.Kom., M.T., Ph.D.` pada kotak 150 × 20 mm → 2 baris, ukuran mengecil, tidak terpotong.
2. Nama tanpa spasi 60 karakter → dipecah paksa, tidak melewati kotak.
3. Nama dengan diakritik: `José Álvarez`, `Núñez`, `Dvořák` → glyph benar, tidak ada mojibake.
4. Emoji `🎓` di kolom nama → peringatan glyph muncul di validasi & pratinjau; PDF menampilkan glyph pengganti yang terlihat.
5. Apostrof dan tanda kutip tipografis: `O’Connor`, `“Si Hebat”` → tidak error.
6. Sel CSV multibaris (alamat dua baris) → baris baru dihormati di dalam kotak teks.
7. Teks kosong pada bidang wajib → baris diblokir; fallback `—` pada bidang opsional tampil.
8. Tanggal `01/01/2026` di Excel (serial 45658) → tampil `1 Januari 2026`, bukan `1 Januari 1900`.
9. NIM `0012026` → tetap `0012026` di PDF dan di nama berkas.
10. Nama berkas `A/B:C*D?E"F<G>H|I` → tersanitasi; `CON` → `_CON.pdf`.
11. Latar PDF dengan garis vektor → tetap tajam (vektor) di PDF hasil, bukan bitmap.
12. Latar PNG 96 DPI berukuran 2480 × 3508 px pada A4 → PPI efektif 300; tidak ada peringatan; penempatan tidak terpengaruh metadata 96 DPI.
13. Bidang tepat di tepi kanan halaman (x + w = lebar halaman) → tidak terpotong oleh pembulatan koordinat.
14. Rotasi 90° pada bidang teks → posisi sama di kanvas dan PDF.

---

## 8. Bahasa, Istilah, dan Copywriting (Bahasa Indonesia)

### 8.1 Gaya bahasa

- **Sapaan:** "Anda" (bukan "kamu", bukan "kalian"); hindari "kami" kecuali benar-benar mewakili aplikasi ("Kami tidak dapat membuka berkas ini" → lebih baik "Berkas ini tidak dapat dibuka").
- **Nada:** tenang, jelas, membantu, tanpa menyalahkan. Tidak memakai "Maaf" berlebihan; "Maaf" hanya untuk kesalahan aplikasi, bukan kesalahan pengguna.
- **Kalimat:** aktif, pendek (≤ 20 kata untuk pesan, ≤ 8 kata untuk tombol). Sebut objek konkret ("nama kolom", "baris 8"), bukan kata ganti ("itu", "ini").
- **Kapitalisasi:** **Kalimat biasa** untuk tombol, label, judul bagian, dan pesan: "Buat PDF", "Impor data", "Folder tujuan", "Hapus bidang". Bukan Title Case ala Inggris ("Buat Pdf", "Folder Tujuan") dan bukan HURUF BESAR semua. Nama produk/fitur khusus boleh kapital ("Data Contoh"). Untuk nama bidang yang dibuat pengguna, pertahankan apa adanya.
- **Angka & tanggal:** locale Indonesia: koma desimal (`0,5 mm`), titik ribuan (`1.000`), tanggal ditulis panjang di teks (`30 Desember 2026`). Satuan dipisah spasi: `30 mm`, `24 pt`, `150%`.
- **Tanda baca:** hindari tanda seru; elipsis hanya untuk proses berjalan ("Menyimpan…"); tanda pisah `—` secukupnya; gunakan "…" untuk tombol yang membuka dialog ("Pilih Berkas…").
- **Kata asing:** pertahankan istilah yang sudah lazim di kalangan pengguna ("PDF", "Excel", "CSV", "QR", "ZIP", "template", "font") dan jelaskan istilah teknis yang tidak lazim di teks bantuan ("DPI (resolusi cetak)"). Jangan menerjemahkan paksa: "unduh" untuk download, "unggah" untuk upload, "folder" (bukan "direktori"), "berkas" (bukan "fail"), "pratinjau" (bukan "preview"), "simpan" (bukan "save").
- **Konsistensi:** satu konsep = satu istilah. Buat berkas `i18n/id.json` sebagai satu-satunya sumber string; istilah di dokumen ini menjadi glosarium rujukan untuk semua penulis UI dan dokumentasi bantuan.

### 8.2 Glosarium istilah UI (ID utama ↔ EN)

| ID (dipakai di UI) | EN (kunci i18n) | Catatan penggunaan |
|---|---|---|
| Beranda | Home | Layar awal |
| Template | Template | Kata serapan lazim; "templat" (KBBI) boleh disebut sekali di teks bantuan |
| Template Siap Pakai | Ready-made templates | Galeri bawaan |
| Tata Letak | Layout | Nama langkah 1 |
| Kanvas | Canvas | Area kerja |
| Bidang | Field | Satu elemen yang ditempatkan di kanvas (teks, QR, foto, dll.). *Bukan* "kolom" agar tidak tertukar dengan kolom data |
| Kolom Data | Data column | Kolom pada CSV/Excel |
| Data Peserta | Recipient data | Judul langkah 2; varian "Data Penerima" untuk template non-sertifikat (mis. surat) |
| Impor Data | Import data | |
| Petakan Kolom | Map columns | Aksi/ nama sub-langkah |
| Pratinjau | Preview | Langkah 3 |
| Pratinjau PDF | PDF preview | Mode pratinjau faithful |
| Ekspor | Export | Langkah 4 (nama langkah); tombol utama tetap "Buat PDF" |
| Buat PDF | Generate PDFs | Tombol aksi utama di layar Ekspor, dengan jumlah: "Buat 117 PDF" |
| Folder Tujuan | Destination folder | |
| Penamaan Berkas | File naming | |
| Token | Token | Placeholder `{nama}`; jelaskan sebagai "kode yang diganti otomatis" |
| Berkas | File | |
| Folder | Folder | |
| Ukuran Kertas | Paper size | |
| Orientasi | Orientation | Potret / Lanskap |
| Potret / Lanskap | Portrait / Landscape | |
| Margin | Margin | |
| Area Aman | Safe area | Area yang tidak terpotong saat dicetak |
| Bleed | Bleed | Tampilkan sebagai "Bleed (area lebih)" dengan tooltip "area di luar garis potong yang akan terpotong saat cetak" |
| Tanda Potong | Crop marks | |
| Satuan | Units | mm, cm, inci, pt, px |
| Garis Panduan | Guide | |
| Penggaris | Ruler | |
| Garis Bantu | Smart guide | Muncul saat menyeret |
| Tempel (Snap) | Snap | "Tempel ke garis panduan" |
| Latar | Background | Latar template |
| Terkunci / Buka Kunci | Locked / Unlock | |
| Lapisan | Layer | |
| Inspektur | Inspector | Panel properti di kanan; di teks bantuan boleh disebut "panel kanan" |
| Ke Depan / Maju / Mundur / Ke Belakang | Bring to front / Forward / Backward / Send to back | |
| Ratakan | Align | Kiri, Tengah, Kanan, Atas, Tengah Vertikal, Bawah |
| Samakan Jarak | Distribute | Bukan "distribusi" |
| Duplikat | Duplicate | |
| Urungkan / Ulangi | Undo / Redo | "Ulangi" di sini = redo; untuk mencoba lagi gunakan "Coba Lagi" agar tidak ambigu |
| Jeda / Lanjutkan | Pause / Resume | Proses batch |
| Batalkan | Cancel | Hentikan proses; bukan "Batal" untuk menutup dialog (gunakan "Tutup") |
| Coba Lagi | Retry | Termasuk "Coba Lagi yang Gagal" |
| Kesalahan / Peringatan / Info | Error / Warning / Info | |
| Baris | Row | Utamakan "baris data" atau "baris 8" (1-based) |
| Dipetakan | Mapped | |
| Judul Kolom | Column header | |
| Wajib Diisi | Required | |
| Lewati Baris | Skip row | |
| Kualitas Cetak | Print quality | |
| Resolusi / PPI | Resolution / PPI | Tampilkan PPI sebagai info sekunder; utama: "Baik untuk dicetak" |
| Tersimpan / Menyimpan… | Saved / Saving… | |
| Proyek | Project | Berkas `.cfproj` |
| Sudah ada / Timpa | Existing / Overwrite | "Timpa berkas" dengan konfirmasi |

**Istilah yang dihindari:** "Generate" (→ "Buat"), "Render" (→ tidak perlu ditampilkan), "Upload/Download" (→ "Unggah/Unduh"), "Z-order" (→ "urutan lapisan"), "Leading/Kerning" (→ "tinggi baris"/"jarak antarhuruf"), "Placeholder" (→ "teks contoh" untuk input; "token" untuk nama berkas), "Merge" (→ "Gabungkan"), "Path" (→ "jalur" atau "lokasi"), "Bug/Error" (→ "kesalahan" atau "masalah").

### 8.3 Copy per layar (tombol, label, teks bantuan)

**Beranda**
- Judul: "Buat sertifikat massal dari satu desain."
- Subjudul: "Impor data dari Excel/CSV, periksa hasilnya, lalu buat ratusan PDF sekaligus."
- Tombol: `Buat Template Baru` · `Mulai dari Template Siap Pakai` · `Buka Proyek`
- Pernyataan privasi: "Semua data diproses di komputer Anda. Tidak ada data yang diunggah."
- Kosong: "Belum ada template. Mulai dari desain siap pakai atau unggah desain Anda sendiri."

**Dialog template baru**
- Judul: "Buat template baru"
- Dropzone: "Tarik desain ke sini, atau Pilih Berkas…" / "PNG, JPG, atau PDF (maks. 50 MB)"
- Label: "Nama template" · "Ukuran kertas" · "Orientasi" (Potret / Lanskap)
- Centang: "Sesuaikan ukuran halaman dengan berkas yang diunggah"
- Info: "Jika berkas berupa PDF, halaman pertama dipakai sebagai latar. Anda bisa memilih halaman lain setelahnya."
- Tombol: `Batal` · `Buat Template`
- Galat rasio: "Desain akan terpotong ± 4 mm di kiri dan kanan. Pilih 'Muat' agar seluruh desain terlihat, atau ubah ukuran kertas."

**Editor (Langkah 1)**
- Panel kiri judul: "Tambah bidang" — item: `Teks` · `Teks Data` · `Nomor Otomatis` · `Kode QR` · `Gambar` · `Tanda Tangan`
- Subjudul panel: "Lapisan"
- Tombol atas: `Pratinjau` · `Data Peserta →`
- Tooltip ringkas: "Geser untuk memindahkan. Tahan Alt untuk menonaktifkan tempel." · "Klik ganda untuk mengedit teks." · "Kunci latar agar tidak bergeser."
- Panel kanan (accordion): "Posisi & Ukuran" · "Teks" · "Gaya" · "Data" · "Lanjutan"
- Label inspektur teks: "Isi teks" · "Font" · "Ukuran" · "Warna" · "Perataan" · "Tinggi baris" · "Jarak antarhuruf" · "Huruf" (Tidak ada / KAPITAL / huruf kecil / Judul Setiap Kata) · "Sesuaikan ukuran otomatis" (Mati / Perkecil agar muat / Bungkus & perkecil) · "Ukuran minimum" · "Jika teks kosong" · "Wajib diisi"
- Pengikatan data: "Kolom data" — placeholder dropdown "Pilih kolom data…"; teks bantuan "Isi bidang ini diambil dari kolom data untuk setiap peserta."
- Teks bantuan auto-fit: "Teks akan diperkecil otomatis hingga 10 pt agar muat di kotak. Teks yang lebih panjang akan diberi tanda peringatan."
- Kualitas cetak: "Kualitas cetak: Baik" / "Perlu perhatian (2)" / "Lihat detail"
- Status simpan: "Tersimpan" · "Menyimpan…" · "Gagal menyimpan — Coba Lagi"

**Langkah 2 — Data Peserta**
- Judul: "Data Peserta" · subjudul "Impor daftar peserta dari Excel atau CSV."
- Dropzone: "Tarik berkas CSV atau Excel ke sini, atau Pilih Berkas…" / "Format: .csv, .tsv, .xlsx (maks. 20 MB)"
- Kosong: "Belum ada data peserta. Impor berkas CSV atau Excel, atau coba dengan data contoh." Tombol: `Pilih Berkas…` · `Gunakan Data Contoh` · `Unduh Templat CSV`
- Ringkasan sumber: "peserta.xlsx · Sheet Peserta · 120 baris · 6 kolom"
- Label opsi: "Encoding" · "Pemisah kolom" (Otomatis / Koma / Titik koma / Tab) · "Baris pertama adalah judul kolom" · "Lewati baris kosong"
- Bantuan: "Huruf terlihat rusak? Coba encoding lain" · "Kolom tidak terpisah dengan benar? Ubah pemisah kolom"
- Pemetaan: judul "Petakan kolom data ke bidang template"; kolom kiri "Bidang di template", kanan "Kolom data"; tombol "Lanjut: Periksa Data →"
- Ringkasan pemetaan: "3 bidang terpetakan. 1 perlu diperiksa: kolom 'Foto' berisi 2 jalur yang tidak ditemukan."
- Periksa data: "Periksa Data" · ringkasan "3 perlu diperbaiki · 2 peringatan · 115 siap" · filter "Baris bermasalah" / "Semua baris"
- Aksi massal: `Rapikan Spasi` · `Rapikan Tanggal…` · `Lewati Baris` · `Aktifkan Kembali` · `Terima Semua Peringatan`
- Tombol bawah: `← Kembali` · `Lanjut: Pratinjau →`

**Langkah 3 — Pratinjau**
- Judul: "Pratinjau" · label dropdown: "Peserta" · info "Baris 3 dari 117 siap"
- Toggle data: "Data Nyata" / "Data Contoh"
- Toggle tampilan: "PDF asli" / "Cepat"
- Tombol: `Baris dengan nama terpanjang` · `Sebelumnya` · `Berikutnya` · `Pas Layar` · `100%`
- Pita data contoh: "Pratinjau memakai data contoh karena belum ada data yang diimpor." `Impor Data`
- Tombol bawah: `← Data Peserta` · `Ekspor →`

**Langkah 4 — Ekspor**
- Judul: "Ekspor" · subjudul "Atur nama berkas dan folder tujuan, lalu buat PDF."
- Grup: "Berkas keluaran" — radio "PDF — satu berkas per peserta" / "Gabungkan semua jadi satu PDF"; centang "Buat arsip ZIP"; label "Nama arsip"
- Grup: "Penamaan berkas" — label "Format nama berkas"; tombol `+ Sisipkan token`; bantuan "Klik token untuk menyisipkannya. Contoh: {nama}_{nomor}.pdf"
- Label "Contoh nama berkas:" · peringatan "1 nama bentrok setelah pembersihan. Akhiran _2 akan ditambahkan."
- Grup: "Folder tujuan" — tombol `Ubah Folder…`
- Ringkasan: "117 peserta siap. 3 baris bermasalah akan dilewati."
- Tombol utama: **"Buat 117 PDF"**

**Batch & hasil**
- "Membuat PDF…" · "62% — 74 dari 120 berkas selesai · perkiraan 40 detik lagi" · "Sedang diproses: Siti Rahma_CERT-074.pdf"
- Tombol: `Jeda` · `Batalkan` · (setelah dijeda) `Lanjutkan` · `Batalkan`
- Konfirmasi batal: "Hentikan pembuatan PDF? 74 berkas yang sudah selesai tetap tersimpan di folder tujuan." `Lanjutkan Membuat` / `Hentikan`
- Sukses: "Selesai — 117 dari 120 PDF berhasil dibuat" · "Semua 120 PDF berhasil dibuat di D:\Sertifikat\2026\Pelatihan."
- Sebagian: "118 dari 120 PDF berhasil dibuat. 2 berkas gagal." `Buka Folder` · `Buat ZIP` · `Coba Lagi yang Gagal` · `Simpan Laporan (CSV)` · `Selesai`

### 8.4 Pesan kesalahan: pola dan contoh sebelum → sesudah

**Formula:** `[Apa yang terjadi] + [Di mana / data mana] + [Mengapa, bila diketahui] + [Apa yang bisa dilakukan]` + tombol aksi. Hindari kode kesalahan mentah; jika perlu kode dukungan, sembunyikan di "Detail".

| Situasi | Buruk (hindari) | Baik (rekomendasi) |
|---|---|---|
| Kolom wajib kosong | "Error: field 'nama' is null (row 8)" | "Nama wajib diisi di baris 8. Isi nama peserta, atau lewati baris ini." `[Isi Nama]` `[Lewati Baris]` |
| Beberapa baris kosong | "Validasi gagal" | "Kolom 'Nama' kosong di 4 baris (8, 12, 15, 31). Lengkapi datanya atau lewati baris tersebut." `[Tampilkan Baris Bermasalah]` |
| Tanggal tidak valid | "Invalid date" | "Tanggal '31/02/2026' di baris 14 tidak valid. Bulan Februari hanya sampai tanggal 28 atau 29. Gunakan format dd/MM/yyyy, misalnya 28/02/2026." |
| Tanggal ambigu | "Format tanggal salah" | "Kami tidak bisa memastikan apakah '03/04/2026' berarti 3 April atau 4 Maret. Pilih format tanggal data Anda: [dd/MM/yyyy ▾]" |
| Angka tidak terbaca | "NaN" | "Nilai '12a' di kolom 'Nilai' (baris 9) tidak dapat dibaca sebagai angka. Perbaiki nilainya atau ubah tipe kolom menjadi Teks." |
| Duplikat nomor | "Duplicate key" | "Nomor sertifikat 'CERT-001' muncul 2 kali (baris 5 dan 14). Nomor sertifikat sebaiknya unik. [Biarkan saja] [Lewati salah satu]" |
| Foto tidak ditemukan | "File not found: C:\...\budi.jpg" | "Foto untuk baris 45 tidak ditemukan di C:\Data\foto\budi.jpg. Periksa nama berkas, atau pilih folder gambar yang benar. [Pilih Folder Gambar…] [Lewati Baris]" |
| Banyak foto hilang | (45 pesan sama) | "48 dari 120 foto tidak ditemukan. Apakah foto berada di folder lain? [Pilih Folder Gambar…]" |
| Encoding rusak | "Unicode decode error" | "Sebagian huruf terbaca rusak (contoh: 'Ã©'). Coba encoding Windows-1252 atau simpan ulang berkas sebagai 'CSV UTF-8'." `[Coba Windows-1252]` |
| Pemisah salah | "0 kolom terdeteksi" | "Hanya 1 kolom yang terbaca. Kemungkinan pemisah kolomnya titik koma (;). [Gunakan titik koma] [Ubah pemisah…]" |
| Berkas terkunci | "EBUSY" | "Berkas 'peserta.xlsx' sedang digunakan aplikasi lain (mungkin Excel). Tutup berkas tersebut, lalu coba lagi." `[Coba Lagi]` |
| Berkas rusak | "Parse error" | "Berkas tidak dapat dibaca. Pastikan berkas berformat .xlsx atau .csv dan tidak rusak. Jika berasal dari Excel lama (.xls), simpan ulang sebagai .xlsx." |
| Font tanpa glyph | (kotak kosong) | "Font 'Liberation Serif' tidak memiliki karakter '🎓' di baris 12. Ganti font atau hapus karakter tersebut." `[Pilih Font Lain]` |
| Teks meluap | "Overflow" | "Teks 'Nama' tidak muat di kotak pada 2 baris. Perbesar kotak, aktifkan 'Sesuaikan ukuran otomatis', atau persingkat teks. [Perbesar Kotak] [Aktifkan Auto-fit]" |
| Token tak dikenal | "Unknown token" | "Token {nma} tidak dikenal. Mungkin maksud Anda {nama}?" `[Gunakan {nama}]` |
| Folder tidak bisa ditulis | "Permission denied (os error 5)" | "Folder tujuan tidak dapat ditulis. Pilih folder lain, misalnya di Dokumen. [Pilih Folder Lain…]" |
| Berkas sudah ada | "File exists" | "12 berkas dengan nama yang sama sudah ada di folder tujuan. [Ganti Nama Berkas Baru] [Timpa Berkas Lama] [Lewati Baris Itu] [Batalkan]" |
| Ruang disk kurang | "ENOSPC" | "Ruang penyimpanan tidak cukup. Diperkirakan perlu 180 MB, tetapi tersisa 60 MB. Kosongkan ruang di drive D: lalu coba lagi." |
| Gagal di tengah batch | "Export failed at index 45" | "8 dari 120 berkas gagal dibuat. 112 berkas lain berhasil disimpan. [Lihat Daftar Gagal] [Coba Lagi yang Gagal]" |
| Crash/tertutup paksa | "Unexpected error" | "Aplikasi tertutup sebelum sempat menyimpan. Kami menemukan perubahan terakhir Anda dari 2 menit lalu. [Pulihkan] [Abaikan]" |

**Aturan tambahan:**
- Sebut **nama kolom seperti yang terlihat pengguna** (judul kolom di data), bukan nama internal.
- Nomor baris selalu 1-based dan sama dengan nomor baris di Excel (termasuk baris judul? — **tetapkan: nomor baris data = nomor baris di berkas Excel**, sehingga baris 8 di UI = baris 8 di Excel; jika CSV tanpa header, baris 1 = baris 1. Tampilkan penanda "Baris di berkas" agar tidak ada keraguan).
- Jangan menumpuk lebih dari 3 pesan per baris; sisanya di "Detail".
- Setiap pesan kesalahan punya **satu tindakan utama** yang jelas.

### 8.5 Empty state (keadaan kosong)

| Tempat | Judul | Penjelasan | Aksi |
|---|---|---|---|
| Beranda — belum ada template | "Belum ada template" | "Mulai dari desain siap pakai atau unggah desain Anda sendiri (PNG, JPG, atau PDF)." | `Mulai dari Template Siap Pakai` · `Unggah Desain` |
| Beranda — pencarian kosong | "Template tidak ditemukan" | "Tidak ada template yang cocok dengan '…'." | `Hapus Pencarian` |
| Editor — belum ada bidang | "Kanvas masih kosong" | "Tambahkan bidang pertama. Paling sering: Nama Peserta, Nomor, dan Tanggal." | `+ Nama Peserta` · `+ Nomor Otomatis` · `+ Tanggal` |
| Editor — template tanpa latar | "Belum ada latar" | "Unggah gambar atau PDF desain agar hasil PDF sesuai tampilan yang Anda inginkan." | `Unggah Latar` |
| Data — belum ada data | "Belum ada data peserta" | "Impor daftar peserta dari Excel atau CSV, atau coba dulu dengan data contoh." | `Pilih Berkas…` · `Gunakan Data Contoh` |
| Data — pencarian kosong | "Tidak ada baris yang cocok" | "Tidak ada peserta dengan nama atau nilai '…'." | `Hapus Pencarian` |
| Data — semua siap | "Semua data siap" | "115 peserta siap dibuatkan PDF. 2 peringatan akan dicatat di laporan." | `Lanjut: Pratinjau →` |
| Pratinjau — data contoh | "Pratinjau memakai data contoh" | "Impor data peserta untuk melihat hasil dengan nama dan nomor yang sebenarnya." | `Impor Data` |
| Pemetaan — tidak ada kolom | "Berkas ini tidak memiliki kolom data" | "Pastikan berkas berisi tabel dengan pemisah kolom yang benar, lalu impor ulang." | `Kembali & Pilih Berkas Lain` |
| Ekspor — belum ada bidang data | "Belum ada bidang data di template" | "Tambahkan bidang Teks Data atau Kode QR di langkah Tata Letak agar data peserta bisa dimasukkan." | `← Ke Tata Letak` |
| Ekspor — folder belum dipilih | "Belum ada folder tujuan" | "Pilih folder tempat semua PDF akan disimpan." | `Pilih Folder…` |
| Template siap pakai — pencarian kosong | "Tidak ada template yang cocok" | "Coba kata kunci lain, misalnya 'sertifikat' atau 'kartu'." | `Lihat Semua` |
| Riwayat ekspor kosong | "Belum ada ekspor" | "Setelah Anda membuat PDF, laporan ekspor akan muncul di sini." | — |

Setiap empty state: satu ikon/ilustrasi ringan (dekoratif, `alt=""`), satu kalimat penjelasan, dan **maksimal dua tombol aksi**; jangan menampilkan tabel kosong bergaris-garis tanpa penjelasan.

### 8.6 Dialog konfirmasi, toast, dan notifikasi

- **Konfirmasi destruktif** (hapus template, timpa berkas, batalkan batch, ubah ukuran kertas): judul = pertanyaan spesifik ("Hapus template 'Piagam F4'?"), isi = konsekuensi + data yang hilang, tombol bahaya di kanan dengan label kata kerja ("Hapus Template", "Timpa Berkas"), tombol aman di kiri ("Batal") dan menjadi fokus awal. Jangan memakai "OK / Cancel" generik.
- **Toast** (hilang otomatis 5 detik, dapat dijeda saat hover/fokus, ada tombol `Tutup`; aksi penting tidak boleh hanya ada di toast):
  - "Template disimpan." · "Bidang 'Nama' diduplikat." · "Pengaturan disimpan." · "Laporan disimpan di D:\…\laporan-ekspor-20261230-1432.csv" + `[Buka Folder]`
- **Banner** (persisten sampai diatasi): data contoh aktif; perubahan belum disimpan; berkas sumber berubah; 2 peringatan kualitas cetak.
- **Progress**: teks + bar; status jeda/dibatalkan/lanjut diumumkan dan terlihat.
- **Fokus**: dialog memindahkan fokus ke judul atau tombol aman, menjebak fokus (focus trap) saat terbuka, dan mengembalikan fokus ke pemicu saat ditutup; `Esc` menutup (kecuali dialog konfirmasi yang justru harus memilih).

### 8.7 Hal yang tidak boleh ditulis di UI

- "Terjadi kesalahan yang tidak diketahui." → selalu ada penjelasan dan langkah berikutnya.
- "Silakan hubungi administrator." sebagai satu-satunya solusi → beri tindakan yang bisa dilakukan pengguna lebih dulu.
- Istilah teknis tanpa penjelasan: "DPI", "PPI", "z-index", "bleed", "media box", "encoding", "delimiter", "overset", "glyph", "subset". Jika harus muncul (mode lanjutan), sertakan tooltip.
- Menyalahkan pengguna: "Anda salah memasukkan format tanggal." → "Tanggal '…' tidak valid. Gunakan format dd/MM/yyyy."
- Campuran bahasa Inggris-Indonesia dalam satu kalimat: "Silakan upload file CSV Anda, lalu klik Next." → "Pilih berkas CSV, lalu klik 'Lanjut'."
- Singkatan internal: "Gagal: ERR_VALIDATION_023". → kode hanya di "Detail".

---

## 9. Daftar Komponen UI

Komponen di bawah ini dapat dipetakan ke pustaka komponen (mis. React + Radix/React Aria, atau Svelte + Melt UI) dengan gaya sendiri. Kolom "A11y" menyebut hal yang wajib ada.

| # | Komponen | Fungsi | Perilaku kunci | A11y |
|---|---|---|---|---|
| 1 | **App shell / bingkai jendela** | Header, stepper, area konten, footer aksi | Tinggi minimum jendela 1024 × 640 px; header sticky; judul jendela memuat nama proyek & langkah | Landmark `banner`/`main`/`navigation`; judul halaman (SC 2.4.2) |
| 2 | **Stepper wizard** | Menunjukkan 4 langkah & status | Klik langkah tercapai; langkah belum tercapai nonaktif + tooltip syarat; status `selesai/aktif/belum` ikon+teks | `nav` + daftar terurut; `aria-current="step"`; ikon status punya teks tersembunyi |
| 3 | **Kartu template** | Item di beranda/galeri | Thumbnail 16:10, nama, meta (ukuran kertas, jumlah bidang), menu `⋮` | Seluruh kartu dapat difokus; tombol menu punya `aria-label` "Opsi untuk {nama}" |
| 4 | **Dropzone berkas** | Menerima PNG/JPG/PDF/CSV/XLSX | Drag-over highlight + pesan "Lepaskan untuk mengunggah"; klik juga membuka dialog; validasi tipe/ukuran langsung | `<button>` atau input file yang dapat difokus; `aria-describedby` untuk format & batas; status dibacakan |
| 5 | **Tombol** | Aksi | Varian: primer (satu per layar), sekunder, hantu/ghost, bahaya; ukuran ≥ 36 px tinggi (target ≥ 24 px minimum [3], 44 px untuk aksi utama); loading state | Fokus terlihat; `aria-busy` saat loading; jangan nonaktifkan tanpa penjelasan |
| 6 | **Bilah aksi bawah (footer)** | Navigasi antar langkah | `← Kembali` di kiri, tombol utama di kanan dengan label spesifik ("Lanjut: Data Peserta →", "Buat 117 PDF") | Urutan tab logis; tombol utama dapat diakses dengan Ctrl+Enter |
| 7 | **Bilah alat editor (toolbar)** | Aksi kanvas | Zoom (dropdown + tombol), Pas Layar, 100%, toggle penggaris/garis panduan, satuan, tombol Kualitas Cetak | Tiap tombol punya tooltip + `aria-label` + pintasan di tooltip |
| 8 | **Panel kiri: palet bidang** | Menambah bidang | Daftar item bertipe ikon+label; seret ke kanvas atau Enter/klik untuk menaruh di tengah | Daftar tombol; instruksi "Tekan Enter untuk menaruh di tengah kanvas" |
| 9 | **Panel kiri: panel lapisan** | Urutan, visibilitas, kunci, nama | Baris: ikon tipe, nama, mata, kunci; seret untuk urut ulang; tombol `↑`/`↓` saat fokus; klik ganda/F2 ganti nama; latar terkunci di bawah | `role="listbox"`/`tree` dengan `aria-selected`, `aria-sort` tidak relevan; pengumuman posisi baru |
| 10 | **Viewport kanvas** | Area kerja | Latar + bidang DOM; transform zoom/pan; penggaris menempel di tepi atas/kiri; scrollbar atau pan | `role="application"` dengan `aria-label` "Kanvas editor"; `aria-describedby` berisi ringkasan pintasan; jangan jadikan satu-satunya jalan mengakses bidang |
| 11 | **Penggaris** | Skala mm | Tick 1 mm/10 mm; highlight rentang bidang terpilih; klik kanan → Tambah garis panduan | Bukan kontrol fokus; fungsi setara di inspektur |
| 12 | **Garis panduan** | Penjajaran | Seret dari penggaris; posisi numerik ditampilkan; sembunyikan; kunci; seret keluar untuk hapus | Alternatif menu "Tambah garis panduan…" dengan input angka; daftar garis panduan di menu |
| 13 | **Seleksi & handle** | Manipulasi langsung | 8 handle + rotasi; hit area ≥ 24 px; outline 2 px; label koordinat saat menyeret | Handle dapat difokus keyboard (Tab saat bidang terpilih); panah untuk mengubah ukuran dengan `Alt`; status diumumkan [1][4][10] |
| 14 | **Toolbar kontekstual** | Aksi cepat multi-pilihan | Muncul di atas pilihan: Ratakan ▾, Samakan Jarak ▾, Urutan ▾, Duplikat, Hapus | `role="toolbar"` dengan navigasi panah; tidak menutupi pilihan |
| 15 | **Inspektur (panel properti)** | Mengedit properti bidang | Accordion: Posisi & Ukuran, Teks/Gambar/QR, Gaya, Data, Lanjutan; input angka dengan satuan & stepper; perubahan langsung diterapkan; multi-select menampilkan properti bersama | Label eksplisit untuk tiap input; `fieldset`/`legend` per grup; error inline `aria-describedby` |
| 16 | **Input angka + satuan** | X, Y, W, H, ukuran font, rotasi | Menerima angka desimal (koma/titik), panah atas/bawah menaikkan 1 (Shift 10, Alt 0,1), suffix satuan, validasi rentang | `role="spinbutton"` atau `<input type="number">` dengan `aria-valuetext` "30 milimeter" |
| 17 | **Editor warna** | Warna teks/isi | Input hex + alpha, swatch preset, eyedropper opsional; kontras ditampilkan terhadap warna sekitarnya | Label; nilai hex dapat diketik; jangan hanya mengandalkan pemilih visual |
| 18 | **Pemilih font** | Font, ketebalan | Daftar font dengan pratinjau nama font itu sendiri; pencarian; penanda "didukung untuk ekspor" | Combobox dengan `aria-activedescendant`; ketik untuk mencari |
| 19 | **Input token penamaan berkas** | Format nama berkas | Chip token atomik atau input teks + tombol sisip; validasi token langsung; pratinjau 3 nama hasil sanitasi | Input berlabel; token error diumumkan; pratinjau dalam `aria-live="polite"` |
| 20 | **Tabel pratinjau data** | 5 baris pertama saat impor | Kolom sempit elipsis + tooltip; header sticky | `<table>` dengan `<th scope="col">`; `aria-label` "Pratinjau data" |
| 21 | **Tabel data virtual** | Data lengkap & edit inline | Virtualisasi baris; status sticky di kanan; sel dapat diedit; navigasi panah | `role="grid"`, `aria-rowcount`, `aria-colcount`, `aria-rowindex`, `aria-selected`; sel fokus terlihat |
| 22 | **Bilah ringkasan validasi** | Jumlah error/peringatan/siap | Chip filter yang dapat diklik: "3 perlu diperbaiki", "2 peringatan", "115 siap" | Grup tombol `aria-pressed`; perubahan jumlah diumumkan sopan |
| 23 | **Panel detail baris** | Masalah satu baris + aksi | Menampilkan pesan lengkap, tombol perbaiki/lewati/lihat pratinjau | `aria-live="polite"` saat berganti baris; fokus dikelola saat "Perbaiki" |
| 24 | **Pemetaan kolom: baris pemetaan** | Menghubungkan bidang ↔ kolom | Combobox dengan pencarian + contoh nilai; status ✓/!/–; seret-lepas opsional dengan alternatif pilih-lalu-pilih | Label "Kolom untuk bidang Nama"; status teks tidak hanya ikon/warna |
| 25 | **Pemilih baris pratinjau** | Berpindah peserta di pratinjau | Combobox dengan pencarian "Cari nama atau nomor…"; tombol Sebelumnya/Berikutnya; pintasan panah | Combobox + `aria-live` mengumumkan "Baris 3 dari 117: Siti Rahma" |
| 26 | **Penampil PDF (viewer)** | Menampilkan halaman PDF asli | Zoom, Pas Layar, 100%; satu halaman atau gulir semua halaman (lazy) | `<canvas>` dengan teks alternatif/daftar teks; tombol zoom berlabel |
| 27 | **Kartu kualitas cetak** | Ringkasan pemeriksaan pra-ekspor | Daftar status dengan ikon+teks; "Lihat detail" membuka daftar bidang/baris | Warna + ikon + teks; setiap item dapat difokus |
| 28 | **Dialog progres batch** | Memantau & mengendalikan proses | Bar deterministik, n/total, ETA, berkas saat ini, Jeda/Batalkan; konfirmasi saat ditutup | `role="dialog"` modal; `progressbar` dengan `aria-valuenow/min/max/text`; status diumumkan pada tonggak |
| 29 | **Tabel hasil & kegagalan** | Laporan akhir | Ringkasan angka, tabel kegagalan, tombol Coba Lagi/Buka Folder/Buat ZIP | Tabel semantik; fokus awal ke judul hasil; hasil diumumkan |
| 30 | **Toast / live region** | Umpan balik singkat | Pojok kanan bawah; antrean maks. 3; hilang 5 dtk; dapat dijeda; tidak untuk aksi kritis saja | `role="status"` untuk info, `role="alert"` hanya untuk kesalahan penting; jangan spam [6] |
| 31 | **Dialog konfirmasi** | Aksi berisiko | Judul spesifik, konsekuensi, tombol kata kerja, fokus awal di tombol aman | `role="alertdialog"`; focus trap; Esc = batal; fokus kembali ke pemicu |
| 32 | **Banner persisten** | Peringatan/keadaan | Contoh: mode data contoh, perubahan belum disimpan, 2 peringatan kualitas | `role="region"` atau `status`; tombol tutup berlabel |
| 33 | **Menu & dropdown** | Opsi lanjutan | Menu kanvas klik kanan (konteks), menu `⋮`, dropdown satuan/zoom | `role="menu"`/`menuitem`; navigasi panah; Esc menutup |
| 34 | **Tooltip** | Bantuan singkat | Muncul setelah 400 ms hover/fokus; dapat ditutup Esc; teks ≤ 80 karakter | Jangan sembunyikan info penting hanya di tooltip; `aria-describedby` |
| 35 | **Dialog pintasan keyboard** | Daftar semua pintasan | Dibuka dengan `?`/F1; dapat dicari; dikelompokkan per kategori | Tabel semantik; `role="dialog"` |
| 36 | **Stepper vertikal / tab dalam layar Data** | Sub-langkah Sumber → Petakan → Periksa | Tab atau bagian yang dapat dilipat; status selesai per sub-langkah | Tablist dengan `aria-controls` atau heading berurutan |

Catatan implementasi: gunakan komponen headless yang sudah menguji perilaku ARIA (Radix UI, React Aria, atau Zag.js) alih-alih membangun combobox/dialog/grid dari nol; kanvas dan tabel virtual adalah dua komponen kustom utama yang membutuhkan pengujian aksesibilitas paling ketat.

---

## 10. Checklist Aksesibilitas (WCAG 2.2 Level AA)

Target: **WCAG 2.2 AA** untuk seluruh alur (Tata Letak → Data → Pratinjau → Ekspor). Checklist ini dapat dijadikan definisi selesai untuk setiap user story UI.

### 10.1 Kriteria yang paling relevan dan cara memenuhinya

| SC | Level | Kewajiban konkret di CertiForge |
|---|---|---|
| **1.1.1** Konten non-teks | A | Setiap tombol ikon punya `aria-label`; thumbnail template punya teks alternatif (nama template); ikon dekoratif `alt=""` |
| **1.3.1** Informasi & hubungan | A | Struktur heading benar (h1 per layar, h2 per bagian); tabel data semantik; grup radio dalam `fieldset`/`legend` ("Berkas keluaran"); daftar lapisan memakai peran listbox/tree |
| **1.4.3** Kontras teks | AA | Teks normal ≥ 4,5:1; teks besar (≥ 18 pt reguler atau ≥ 14 pt tebal; 1 pt = 1,333 px) ≥ 3:1 [5]. Berlakunya juga untuk teks placeholder, label input, dan teks status. Jangan membulatkan 4,499 menjadi 4,5 |
| **1.4.4** Ubah ukuran teks | AA | UI aplikasi (bukan kanvas) dapat diperbesar 200% tanpa kehilangan fungsi; pengaturan "Ukuran antarmuka" (Kecil/Sedang/Besar) atau zoom UI yang tidak mengubah ukuran halaman cetak |
| **1.4.10** Reflow | AA | Pada jendela sempit (≥ 320 CSS px, mis. 200% zoom), panel kiri/kanan berubah menjadi tab atau drawer yang dapat dibuka; tidak ada gulir dua dimensi untuk konten UI; kanvas tetap boleh bergulir 2D karena sifatnya [9] |
| **1.4.11** Kontras non-teks | AA | Batas input, ikon status, outline seleksi/fokus, garis panduan aktif, handle ≥ 3:1 terhadap sekitarnya |
| **1.4.12** Jarak teks | AA | Tidak memotong teks saat pengguna menaikkan tinggi baris/jarak huruf (relevan untuk UI; kanvas mengikuti properti pengguna) |
| **1.4.13** Konten saat hover/fokus | AA | Tooltip dapat ditutup (Esc), tidak hilang saat kursor bergerak ke atasnya, dan bertahan sampai fokus/hover lepas |
| **2.1.1** Keyboard | A | Semua fungsi dapat dioperasikan keyboard: navigasi wizard, memilih & mengubah ukuran bidang (panah/`Alt`+panah), pindah lapisan (tombol ↑/↓), memilih baris, memilih berkas (tombol membuka dialog native), dll. |
| **2.1.2** Tanpa jebakan fokus | A | Dialog modal memakai focus trap yang benar dan dapat ditutup Esc |
| **2.1.4** Pintasan karakter tunggal | A | Pintasan tanpa modifier (mis. `Delete`, `F2`) hanya aktif saat fokus di kanvas/daftar dan dapat dinonaktifkan; pintasan dengan Ctrl/Alt/Shift bebas |
| **2.2.1** Waktu dapat disesuaikan | A | Tidak ada batas waktu pada langkah apa pun; toast aksi penting tidak hilang sebelum dibaca (aksi juga tersedia di tempat lain) |
| **2.2.2** Jeda, hentikan, sembunyikan | A | Progres batch dapat dijeda/dihentikan; ETA tidak berkedip; animasi mengikuti `prefers-reduced-motion` |
| **2.4.2** Berjudul halaman | A | Judul jendela: "Data Peserta — Sertifikat Pelatihan — CertiForge" (diperbarui per langkah) |
| **2.4.3** Urutan fokus | A | Urutan DOM mengikuti urutan visual (header → panel kiri → kanvas → inspektur → footer) |
| **2.4.6** Judul & label | AA | Setiap input berlabel; ikon status tidak menggantikan teks |
| **2.4.7** Fokus terlihat | AA | Semua kontrol memiliki indikator fokus yang jelas (outline 2 px dengan offset 2 px, kontras ≥ 3:1) [8] |
| **2.4.11** Fokus tidak terhalang (minimum) | AA | Panel mengambang/dropdown/toolbar kontekstual tidak menutupi kontrol yang sedang fokus; jika perlu, gulir otomatis |
| **2.5.1** Gerakan penunjuk | A | Tidak ada fungsi yang hanya bisa dilakukan dengan multi-jari atau gestur jalur |
| **2.5.2** Pembatalan penunjuk | A | Aksi klik terjadi pada `pointerup`; membatalkan seret (Esc saat menyeret) mengembalikan bidang ke posisi semula |
| **2.5.7** Gerakan menyeret | AA | Setiap aksi seret punya alternatif satu-pointer non-seret: memindahkan bidang (input X/Y + panah keyboard), mengubah ukuran (input W/H), memutar (input rotasi), mengurutkan lapisan (tombol naik/turun), memindahkan garis panduan (menu "Tambah garis panduan…" + input posisi), menyeret berkas (tombol Pilih Berkas), menyeret kolom data (pilih-lalu-pilih) [4] |
| **2.5.8** Ukuran target (minimum) | AA | Semua target ≥ 24 × 24 CSS px atau memiliki jarak keliling yang memadai; target utama dan handle kanvas disarankan ≥ 32–44 px; area klik handle boleh lebih besar dari visualnya [3] |
| **3.1.1** Bahasa halaman | A | `<html lang="id">`; jika ada teks Inggris (nama formula, nama berkas), bungkus dengan `lang="en"` bila perlu |
| **3.2.3/3.2.4** Navigasi & identifikasi konsisten | A/AA | Label "Kembali"/"Lanjut" konsisten di seluruh wizard; ikon dan istilah sama di semua layar |
| **3.2.6** Bantuan konsisten | A | Tautan `Bantuan (?)` di posisi yang sama di semua layar (kanan atas) |
| **3.3.1** Identifikasi kesalahan | A | Kesalahan disebut dalam teks, menunjuk item yang salah (sel/kolom/bidang) dan diumumkan [7] |
| **3.3.2** Label & instruksi | A | Label permanen (bukan hanya placeholder); contoh format di teks bantuan ("Contoh: {nama}_{nomor}.pdf"); hapus spasi berlebih dari nilai yang bermakna? jangan untuk kata sandi (tidak relevan) |
| **3.3.3** Saran kesalahan | AA | Setiap pesan kesalahan memberi saran perbaikan spesifik (tabel §8.4) |
| **3.3.4** Pencegahan kesalahan | AA | Konfirmasi sebelum menghapus template, menimpa berkas, membatalkan batch, atau melewati baris; pratinjau sebelum aksi besar; hasil dapat diperiksa |
| **3.3.7** Entri redundan | A | Folder tujuan, pengaturan ekspor, dan pemetaan kolom diingat dan diisi otomatis pada ekspor berikutnya; jangan meminta data yang sama dua kali dalam satu alur |
| **4.1.2** Nama, peran, nilai | A | Kontrol kustom (combobox, tab, tree lapisan, grid, spinbutton) memakai peran & status ARIA yang benar; handle kanvas dilaporkan sebagai kontrol dengan nilai posisi/ukuran |
| **4.1.3** Pesan status | AA | "Tersimpan", "Laporan disimpan", jumlah baris bermasalah, "Selesai — 117 dari 120", "Dijeda" diumumkan lewat live region tanpa memindahkan fokus; jangan mengumumkan setiap persen progres [6] |

### 10.2 Kebutuhan khusus kanvas editor (di luar checklist umum)

1. **Daftar bidang aksesibel** (panel lapisan) adalah jalur utama bagi pengguna pembaca layar untuk memilih, mengganti nama, mengunci, menyembunyikan, dan mengubah urutan bidang. Pastikan semua operasi ini ada di panel lapisan dan dapat dijangkau dengan keyboard.
2. **Pengumuman seleksi & perubahan**: saat bidang dipilih: "Nama, bidang teks data, terpilih, X 30 milimeter, Y 92 milimeter, lebar 150 milimeter, tinggi 20 milimeter." Saat digeser dengan panah: "X 31 milimeter." Gunakan `aria-live="polite"` dengan debounce 300 ms agar tidak membanjiri [1][10].
3. **Mode "Pindah dengan keyboard"**: saat bidang terpilih, panah memindahkan; `Alt`+panah mengubah ukuran (dari kanan-bawah); `[` dan `]` memutar 1° (dengan Shift 15°); semua tercantum di dialog pintasan.
4. **Fokus terlihat di kanvas dan panel**: outline fokus 2 px + offset; bidang terpilih tetap terlihat saat panel samping menutupi sebagian kanvas → geser viewport otomatis agar bidang terpilih terlihat (SC 2.4.11).
5. **Jangan mengandalkan warna**: status validasi sel = ikon + teks + `aria-label`; outline seleksi juga mengubah ketebalan; garis panduan dan area aman memiliki pola garis berbeda (solid/putus-putus) dan label.
6. **Kontras konten kanvas**: warna teks yang dipilih pengguna adalah keputusan desain pengguna (tidak dibatasi WCAG untuk konten yang dihasilkan), tetapi aplikasi wajib menampilkan peringatan kontras saat teks yang dibuat kurang kontras terhadap latar ("Teks nama memiliki kontras rendah terhadap latar. Sulit dibaca saat dicetak."), dan semua kontrol UI di sekitar kanvas memenuhi kontras.
7. **Zoom & reflow UI**: pada 200% zoom browser/webview, panel kanan menjadi drawer, panel kiri menjadi tab "Bidang / Lapisan"; toolbar kanvas dapat digulir horizontal.

### 10.3 Rencana pengujian aksesibilitas (definition of done)

- **Keyboard-only**: menuntaskan seluruh alur (buat template → tambah 4 bidang → impor CSV → perbaiki 1 error → petakan → pratinjau 3 baris → ekspor 5 PDF) tanpa mouse. Catat temuan.
- **Pembaca layar**: uji dengan **NVDA** (gratis, Windows) pada Chrome/Edge/WebView2; verifikasi nama/peran/nilai panel lapisan, tabel data, stepper, dialog, live region. Uji juga dengan Narrator bila memungkinkan.
- **Zoom 200% & jendela 1024 × 640**: tidak ada kontrol terpotong/tertutup; tidak ada gulir horizontal pada UI (kecuali kanvas).
- **Kontras**: audit otomatis (mis. axe-core di CI + pengujian manual) untuk semua kombinasi warna tema terang/gelap; target 4,5:1 teks, 3:1 non-teks.
- **Target sentuh**: skrip/inspeksi visual untuk memastikan setiap tombol ≥ 24 × 24 px dan area klik handle ≥ 24 px.
- **`prefers-reduced-motion`**: tidak ada animasi non-esensial.
- **Uji dengan pengguna sasaran**: 3–5 staf admin/guru, termasuk 1 pengguna low-vision (zoom 200% atau kontras tinggi), jalankan skenario "buat 10 sertifikat dari data Excel".
- **Bug bash aksesibilitas** sebelum rilis 1.0 dengan checklist ini sebagai lembar kerja.

---

## 11. Anti-Pola & Kesalahan Umum

Daftar ini adalah hal-hal yang **tidak boleh** terjadi; banyak di antaranya ditemukan di alat sejenis atau merupakan keluhan berulang pengguna non-teknis [18][19][20].

### 11.1 Anti-pola alur & arsitektur informasi

1. **Kanvas bebas tanpa langkah.** Membuka editor kosong tanpa panduan dan membiarkan pengguna menebak bahwa mereka harus mengimpor data setelah mendesain. → Gunakan wizard 4 langkah dengan stepper [2].
2. **Tombol "Berikutnya"/"Next" generik.** Pengguna tidak tahu apa yang akan terjadi. → Label spesifik: "Lanjut ke Data Peserta →" [2].
3. **Wizard yang memaksa urutan padahal tidak perlu.** Pengguna hanya ingin mengganti data untuk template yang sudah ada. → Izinkan lompat ke langkah yang sudah tercapai dan simpan status langkah.
4. **Kehilangan pekerjaan saat keluar.** Tidak ada "Simpan & Keluar" atau autosave. → Autosave + simpan state wizard [2].
5. **Menanyakan hal yang sama dua kali.** Folder tujuan diminta lagi di setiap ekspor. → Ingat per proyek (SC 3.3.7).
6. **Data contoh tanpa penanda.** Pengguna mengira pratinjau menampilkan data nyata lalu bingung saat PDF berisi "Siti Rahma". → Pita/banner "memakai data contoh" yang mencolok.
7. **Ekspor langsung tanpa pratinjau.** Tidak ada kesempatan melihat nama terpanjang sebelum 300 PDF dibuat. → Pratinjau wajib (boleh dilewati dengan sadar) dan pemeriksaan kualitas.

### 11.2 Anti-pola kanvas & manipulasi langsung

8. **Latar bisa bergeser tanpa sengaja.** Klik di mana saja lalu seret = seluruh desain bergeser 3 mm, dan pengguna tidak tahu cara mengembalikannya. → Latar terkunci secara default.
9. **Drag-only.** Memindahkan, mengubah ukuran, mengurutkan lapisan hanya bisa dengan seret. → Alternatif keyboard dan input angka [1][4].
10. **Snap yang terlalu kuat atau tidak terlihat.** Bidang "melompat" ke posisi tak terduga tanpa penjelasan. → Ambang 6 px, garis bantu terlihat, `Alt` menonaktifkan [1].
11. **Handle mungil.** Handle 6 × 6 px tanpa area klik yang lebih besar; sulit dipakai lansia atau pengguna touchpad. → Area klik ≥ 24 px [3].
12. **Menghapus tanpa undo.** Terutama saat latar atau bidang terpilih terhapus tidak sengaja. → Undo 200 langkah, tidak ada aksi destruktif tanpa undo atau konfirmasi.
13. **Satuan campur aduk.** Posisi dihitung dalam px layar lalu disimpan ke PDF; hasil berubah saat zoom. → Satuan internal mm/pt, konversi hanya di lapisan tampilan & serialisasi.
14. **Zoom mengubah tata letak.** Teks terlihat berbeda saat zoom 50% vs 100%. → Skalakan semuanya secara proporsional; metrik font tidak boleh bergantung zoom.
15. **Menyimpan hasil konversi px yang sudah dibulatkan.** Posisi bergeser saat dibuka kembali. → Simpan desimal.
16. **Pratinjau kanvas dianggap identik dengan PDF.** Perbedaan rasterisasi font dan pemenggalan baris lolos ke produksi. → Pratinjau PDF asli + uji emas.
17. **Mengandalkan font sistem tanpa embedding.** PDF tampil berbeda di komputer lain atau saat dicetak. → Embed subset font [16].
18. **Teks panjang dipotong diam-diam.** Terinspirasi dari InDesign yang "overset text just disappears" [18]. → Auto-fit + peringatan overflow di validasi dan laporan.
19. **Emoji/karakter hilang tanpa pemberitahuan.** → Deteksi glyph + peringatan.

### 11.3 Anti-pola data

20. **Menganggap CSV selalu koma dan UTF-8.** Pengguna Excel Indonesia menghasilkan CSV titik koma Windows-1252; huruf rusak dan kolom menyatu. → Deteksi encoding/pemisah + pratinjau + saran perbaikan [21][22].
21. **Mengubah NIK/NIM/nomor HP menjadi angka.** Nol di depan hilang (`0012026` → `12026`). → Baca sebagai teks; peringatan angka > 15 digit.
22. **Menebak format tanggal ambigu.** `03/04/2026` ditafsirkan salah untuk separuh pengguna. → Minta pilihan format atau gunakan tipe tanggal asli Excel.
23. **Sel gabungan & baris kosong.** Kolom bergeser dan nilai kosong memblokir tanpa penjelasan. → Peringatan sel gabungan, lewati baris kosong, pesan yang menjelaskan [20].
24. **Daftar error teknis tanpa konteks.** "Row 8: NAMA_REQUIRED" tidak membantu staf admin. → Pesan manusiawi dengan nomor baris & nama kolom (§8.4) [7][26].
25. **Tidak bisa memperbaiki data di dalam aplikasi.** Pengguna harus kembali ke Excel untuk satu salah ketik. → Edit inline + lewati baris + ulangi validasi.
26. **Kesalahan dan peringatan dicampur.** Semua diwarnai merah atau semua diabaikan. → Dua tingkat dengan konsekuensi ekspor yang jelas.
27. **Memblokir ekspor total karena 1 baris bermasalah.** 299 peserta lain tertahan. → Ekspor baris valid dengan konfirmasi, catat yang dilewati.

### 11.4 Anti-pola batch & berkas

28. **Nama berkas tidak disanitasi.** `Budi: "Si Hebat"?.pdf` gagal ditulis atau menghasilkan nama aneh. → Sanitasi §6.3 [11].
29. **Menimpa berkas tanpa izin.** Ekspor ulang menghapus berkas lama pengguna. → Dialog bentrok berkas, default "Ganti Nama Berkas Baru".
30. **Menganggap sistem berkas peka huruf besar/kecil.** `Siti.pdf` dan `siti.pdf` dianggap berbeda lalu saling menimpa di Windows. → Perbandingan case-insensitive [11].
31. **Nama berkas terpotong diam-diam pada 260 karakter.** → Anggaran panjang + peringatan + saran folder pendek [11].
32. **Progres tanpa ETA atau ETA bohong.** "99+ menit" sisa di detik pertama, atau progress bar yang berhenti tanpa penjelasan. → ETA setelah 5 berkas, "Menyiapkan…" sebelumnya.
33. **Tidak bisa menjeda/membatalkan tanpa kehilangan hasil.** → Jeda aman, batal dengan konfirmasi, hasil parsial disimpan [6].
34. **Proses di UI thread.** 1.000 PDF membekukan jendela dan memicu "Not Responding". → Worker/backend Rust, event progres.
35. **Kegagalan tanpa laporan.** Pengguna tidak tahu baris mana yang gagal dan mengapa. → Layar hasil + laporan CSV + coba lagi yang gagal.
36. **Tidak bisa menemukan folder hasil.** → Tombol "Buka Folder" (`revealItemInDir`/`openPath`) [15].
37. **Menulis berkas setengah jadi.** Crash di tengah menghasilkan PDF korup yang terlihat valid. → Tulis `.part` lalu rename atomik.

### 11.5 Anti-pola bahasa & aksesibilitas

38. **Istilah teknis tanpa penjelasan** ("DPI", "bleed", "z-order", "encoding", "delimiter") di layar utama. → Terjemahkan ke hasil; istilah teknis di bagian lanjutan + tooltip.
39. **Campur bahasa Inggris–Indonesia** dalam satu kalimat. → Konsisten Bahasa Indonesia; istilah asing hanya yang lazim.
40. **Pesan menyalahkan pengguna** ("Anda salah…", "Input tidak valid!"). → Netral + penyebab + solusi.
41. **Hanya warna sebagai penanda status.** Buta warna / layar buruk / cetak hitam-putih. → Ikon + teks + warna [27].
42. **Kontras rendah** pada teks sekunder, placeholder, atau teks di atas tombol berwarna. → ≥ 4,5:1 [5].
43. **Target kecil & ikon tanpa label.** Ikon mata dan kunci 16 px tanpa `aria-label`. → Target ≥ 24 px, label, tooltip [3].
44. **Status tidak diumumkan.** "Tersimpan" atau "Selesai" hanya berubah visual. → Live region [6].
45. **Live region yang terlalu cerewet.** Mengumumkan setiap 1% progres. → Umumkan tonggak & perubahan status.
46. **Toast sebagai satu-satunya tempat aksi penting.** Hilang sebelum dibaca. → Aksi juga hadir di halaman.
47. **Dialog dengan fokus awal di tombol berbahaya.** → Fokus awal di tombol aman ("Batal"/"Pertahankan").

### 11.6 Anti-pola umum aplikasi desktop open source

48. **Tidak ada versi/riwayat berkas proyek.** Format berubah antarversi dan proyek lama tidak bisa dibuka. → Cantumkan `schemaVersion` di `.cfproj` dan tulis migrasi.
49. **Tidak ada penanganan berkas proyek rusak.** → Pesan jelas + tawarkan pemulihan dari cadangan autosave.
50. **Menyimpan jalur absolut mesin pengembang.** → Simpan jalur relatif terhadap proyek + path berkas (untuk data yang diimpor) dengan opsi "salin data ke dalam proyek" atau "tautkan".

---

## 12. Backlog & User Story yang Dapat Ditindaklanjuti

Format: **ID — User story — Kriteria penerimaan (ringkas)**. Prioritas: **P0** = wajib untuk rilis 1.0; **P1** = rilis berikutnya / penting; **P2** = pengembangan lanjutan. Setiap story UI mewarisi checklist aksesibilitas §10 dan copy §8.

### Epik A — Fondasi proyek & beranda

| ID | User story | Kriteria penerimaan | Prioritas |
|---|---|---|---|
| A1 | Sebagai pengguna baru, saya ingin melihat beranda yang menjelaskan produk dan menawarkan mulai dari template siap pakai, unggah desain, atau membuka proyek, agar saya tahu langkah pertama. | 3 kartu aksi; template terakhir bisa dibuka 1 klik; pernyataan privasi tampil; empty state sesuai §8.5 | P0 |
| A2 | Sebagai pengguna, saya ingin membuat template dari PNG/JPG/PDF dengan menentukan nama, ukuran kertas (default F4), dan orientasi. | Dialog §2.4; deteksi ukuran PDF; peringatan rasio; PDF multi-halaman bisa pilih halaman | P0 |
| A3 | Sebagai pengguna, saya ingin proyek saya tersimpan otomatis dan bisa dibuka kembali dengan semua bidang, pemetaan, data, dan pengaturan ekspor utuh. | Format `.cfproj` berversi; autosave debounce 800 ms; indikator "Tersimpan/Menyimpan/Gagal"; pemulihan setelah crash | P0 |
| A4 | Sebagai pengguna, saya ingin melihat daftar template saya beserta thumbnail dan ukurannya. | Grid kartu; `⋮` untuk ganti nama/duplikat/hapus (dengan konfirmasi); urut terakhir dibuka | P0 |
| A5 | Sebagai pengguna, saya ingin menjaga data sensitif dengan tidak menyimpan data peserta di berkas proyek. | Opsi "Jangan simpan data di proyek"; diminta impor ulang saat membuka; dijelaskan di UI | P1 |
| A6 | Sebagai pengguna, saya ingin galeri 6 template siap pakai yang bisa langsung dipakai dengan data saya. | 6 template §4.10; "Gunakan dengan data saya" / "Lihat & ubah"; data contoh termuat | P1 |

### Epik B — Kanvas & tata letak

| ID | User story | Kriteria penerimaan | Prioritas |
|---|---|---|---|
| B1 | Sebagai pengguna, saya ingin mengunggah latar (gambar/PDF) dan latar itu terkunci agar tidak bergeser tanpa sengaja. | Latar default `locked`; PDF disematkan sebagai vektor; mode Isi Penuh/Muat/Regangkan; tombol "Buka kunci latar" | P0 |
| B2 | Sebagai pengguna, saya ingin menambah bidang Teks, Teks Data, Nomor Otomatis, Kode QR, Gambar, dan Tanda Tangan dari panel kiri. | Klik/Enter menaruh di tengah viewport; seret ke posisi; bidang baru terpilih; ukuran default wajar; mode edit untuk teks | P0 |
| B3 | Sebagai pengguna, saya ingin memindahkan dan mengubah ukuran bidang dengan mouse, dengan bantuan garis bantu dan tempel (snap). | Seret dengan ambang 3 px; handle ≥ 24 px hit area; snap ke tepi/pusat/garis panduan/margin; `Alt` nonaktifkan snap; badge X/Y; satu seret = satu undo [1][3] | P0 |
| B4 | Sebagai pengguna keyboard, saya ingin memindahkan, mengubah ukuran, dan memutar bidang tanpa mouse. | Panah 1 mm; Shift 10 mm; Alt 0,1 mm; Alt+panah ubah ukuran; input X/Y/W/H/rotasi; pengumuman pembaca layar [4][10] | P0 |
| B5 | Sebagai pengguna, saya ingin zoom (Ctrl+roda, Pas Layar, 100%) dan pan (Space+seret) agar nyaman bekerja di semua ukuran. | Zoom awal Pas Layar; Shift+1/0/2; zoom berpusat kursor; rentang 10–800%; tidak ada lompatan fokus [17] | P0 |
| B6 | Sebagai pengguna, saya ingin penggaris mm, garis panduan yang bisa ditarik, serta tombol sembunyikan. | Penggaris horizontal/vertikal; tarik garis panduan; menu "Tambah garis panduan…" dengan input angka; Ctrl+; sembunyikan; tidak tercetak | P0 |
| B7 | Sebagai pengguna, saya ingin memilih banyak bidang, meratakan, dan menyamakan jarak. | Shift+klik, marquee, Ctrl+A; Ratakan (6 arah) ke pilihan/halaman; Samakan Jarak (≥ 3 bidang); toolbar kontekstual; dapat di-undo | P0 |
| B8 | Sebagai pengguna, saya ingin mengatur urutan lapisan lewat panel lapisan atau tombol urutan. | Panel lapisan dengan ikon tipe, nama, mata, kunci; seret + tombol ↑/↓; Ke Depan/Maju/Mundur/Ke Belakang; latar tidak bisa diseret | P0 |
| B9 | Sebagai pengguna, saya ingin mengubah nama bidang, mengunci, dan menyembunyikannya. | F2/klik ganda ganti nama (unik); toggle kunci & visibilitas; bidang tersembunyi tidak diekspor | P0 |
| B10 | Sebagai pengguna, saya ingin duplikat (Ctrl+D) dan salin-tempel bidang. | Offset 5 mm; penamaan "(salinan)"; Alt+seret menduplikat; tempel dalam proyek yang sama | P0 |
| B11 | Sebagai pengguna, saya ingin Urungkan/Ulangi untuk semua perubahan bidang dan properti. | ≥ 200 langkah; tiap aksi = satu langkah; pintasan Ctrl+Z / Ctrl+Y; tooltip menyebut aksi; tidak ada aksi destruktif tanpa undo/konfirmasi | P0 |
| B12 | Sebagai pengguna, saya ingin memilih ukuran kertas A3/A4/A5/A6/Letter/Legal/F4/Kustom dan orientasi, dengan F4 sebagai default. | Preset §3.3; F4 215×330 + catatan varian; ubah kertas menawarkan pertahankan/pusat/skala; orientasi menukar W/H | P0 |
| B13 | Sebagai pengguna, saya ingin mengatur margin, area aman, dan (lanjutan) bleed serta tanda potong. | Margin default 10 mm; area aman visual; bleed 0–10 mm (default 0, preset 3 mm); pratinjau garis trim; peringatan bidang di luar area aman | P1 (bleed) / P0 (margin) |
| B14 | Sebagai pengguna, saya ingin panel "Kualitas cetak" yang memberi tahu apakah hasil siap dicetak. | Pemeriksaan §3.14; PPI efektif per gambar; status Baik/Perlu perhatian + detail | P1 |
| B15 | Sebagai pengguna, saya ingin menambah bentuk dasar (persegi, elips, garis) untuk aksen desain. | Properti isi/garis tepi/radius; dapat dikunci; z-order | P1 |

### Epik C — Bidang & tipografi

| ID | User story | Kriteria penerimaan | Prioritas |
|---|---|---|---|
| C1 | Sebagai pengguna, saya ingin mengatur font, ukuran, warna, perataan, tinggi baris, jarak huruf, dan transformasi huruf pada bidang teks. | Semua properti §4.3; perubahan langsung terlihat; inset teks memakai padding | P0 |
| C2 | Sebagai pengguna, saya ingin teks panjang otomatis mengecil atau terbungkus agar tidak terpotong. | Mode auto-fit §4.3 (wrap → shrink → min size); overflow memunculkan peringatan; hasil sama di kanvas dan PDF | P0 |
| C3 | Sebagai pengguna, saya ingin mengikat bidang teks ke kolom data dan menulis teks campuran dengan token `{kolom}`. | Dropdown kolom dengan contoh nilai; token tak dikenal ditandai; escape `{{`/`}}`; wajib-isi per bidang | P0 |
| C4 | Sebagai pengguna, saya ingin memformat tanggal Indonesia (mis. "30 Desember 2026") dan angka (1.250,50 / Rp). | Pilihan format masukan & keluaran; nama bulan Indonesia internal; nilai invalid jadi kesalahan dengan saran; pemisah ribuan/desimal | P0 |
| C5 | Sebagai pengguna, saya ingin nomor sertifikat berurutan otomatis dengan awalan, akhiran, padding, dan nilai awal. | Properti §4.5; pratinjau langsung; nilai mengikuti urutan berkas yang dibuat; token `{nomor_otomatis}` di nama berkas | P0 |
| C6 | Sebagai pengguna, saya ingin menambahkan Kode QR yang isinya bisa tetap atau dinamis dari token. | Konten tetap/templat; koreksi galat L/M/Q/H; ukuran mm; quiet zone 4 modul; uji konten per baris; QR vektor di PDF; peringatan kontras/URL | P0 |
| C7 | Sebagai pengguna, saya ingin menampilkan foto peserta dari kolom jalur berkas, dengan fallback dan peringatan yang jelas. | Mode cover/contain; bentuk persegi/bulat; resolusi relatif terhadap folder data; daftar berkas hilang; "Pilih Folder Gambar…"; kebijakan blokir/abaikan | P0 |
| C8 | Sebagai pengguna, saya ingin menambahkan gambar tanda tangan/stempel PNG transparan dan menguncinya. | Unggah PNG/JPG; opacity; rotasi; mode contain; dapat dikunci; PPI efektif diperiksa | P0 |
| C9 | Sebagai pengguna, saya ingin font yang saya pakai dijamin tersedia di PDF hasil. | Hanya font yang disertakan/diunggah; `registerFontkit` + `embedFont(subset)`; cek `fsType`; peringatan glyph hilang [16] | P0 |
| C10 | Sebagai pengguna, saya ingin menambahkan barcode 1D (Code 128). | Simbologi, tinggi batang, lebar modul; isi teks di bawah; vektor | P2 |

### Epik D — Data peserta

| ID | User story | Kriteria penerimaan | Prioritas |
|---|---|---|---|
| D1 | Sebagai pengguna, saya ingin mengimpor CSV/TSV/XLSX dengan encoding dan pemisah yang terdeteksi otomatis serta dapat diubah manual. | Deteksi BOM/UTF-8/Windows-1252; deteksi koma, titik koma, tab, atau pipa; pratinjau langsung saat opsi diubah; peringatan 1 kolom + saran titik koma [21][22] | P0 |
| D2 | Sebagai pengguna Excel, saya ingin memilih sheet, menentukan baris judul, dan melewati baris kosong. | Dropdown sheet; toggle header (default aktif); baris kosong dilewati + dilaporkan; header duplikat/kosong diberi nama otomatis | P0 |
| D3 | Sebagai pengguna, saya ingin data saya tidak rusak: nol di depan tetap, tanggal Excel benar, sel gabungan dan angka besar diberi peringatan. | Aturan §5.1; tipe Teks default; sistem tanggal 1900/1904 dihormati; peringatan sel gabungan; peringatan angka > 15 digit | P0 |
| D4 | Sebagai pengguna, saya ingin memetakan kolom data ke bidang template dengan saran otomatis dan pratinjau nilai. | Pencocokan nama + sinonim; dropdown dengan pencarian + contoh nilai; status ✓/!/–; pemetaan tersimpan saat kembali; "Muat ulang data" mempertahankan pemetaan | P0 |
| D5 | Sebagai pengguna, saya ingin melihat baris mana yang bermasalah, mengapa, dan memperbaikinya langsung di aplikasi. | Tabel virtual dengan status; filter Bermasalah/Peringatan/Siap/Dilewati; edit inline; panel detail; kesalahan vs peringatan §5.5; semua pesan mengikuti §8.4 | P0 |
| D6 | Sebagai pengguna, saya ingin melewati baris tertentu atau mengaktifkannya kembali, dan selalu tahu berapa PDF yang akan dibuat. | Tombol Lewati Baris/Aktifkan Kembali; ringkasan "117 dari 120 baris akan dibuatkan PDF" diperbarui di semua langkah | P0 |
| D7 | Sebagai pengguna, saya ingin mencoba aplikasi tanpa data sungguhan dan mendapatkan contoh format data yang benar. | Data Contoh 5 baris + toggle Data Nyata/Contoh; unduh `templat-data-certiforge.csv` (UTF-8 BOM) + petunjuk singkat | P0 |
| D8 | Sebagai pengguna dengan 1.000–50.000 baris, saya ingin aplikasi tetap responsif. | Tabel virtual; validasi & pencarian di Worker; indikator progres impor; target gulir 60 fps untuk 50.000 baris | P0 |
| D9 | Sebagai pengguna, saya ingin perbaikan massal yang aman (rapikan spasi, rapikan tanggal) dan dapat di-undo. | 3 aksi cepat; tidak pernah mengubah NIK/NIM/nomor secara otomatis; undo minimal 20 langkah edit data | P1 |
| D10 | Sebagai pengguna, saya ingin mendeteksi nilai ganda pada kolom kunci (mis. nomor sertifikat). | Pilihan kolom kunci; peringatan kelompok duplikat; opsi jadikan kesalahan; aksi lewati salah satu | P1 |

### Epik E — Ekspor & batch

| ID | User story | Kriteria penerimaan | Prioritas |
|---|---|---|---|
| E1 | Sebagai pengguna, saya ingin menentukan nama berkas dengan token yang disisipkan lewat tombol, dan melihat contoh hasilnya langsung. | Token §6.2; validasi token + saran; pratinjau 3 nama setelah sanitasi; ekstensi `.pdf` otomatis | P0 |
| E2 | Sebagai pengguna, saya ingin nama berkas yang aman di Windows meskipun nama peserta mengandung karakter aneh. | Sanitasi §6.3 (unit test + property test); nama perangkat tercadang; titik/spasi akhir; batas 120/240 karakter; fallback `tanpa-nama` [11] | P0 |
| E3 | Sebagai pengguna, saya ingin bentrok nama berkas ditangani otomatis dan bisa dipilih. | Deteksi case-insensitive; akhiran `_2`; opsi tambah nomor urut/lewati/batalkan; daftar bentrok di pratinjau | P0 |
| E4 | Sebagai pengguna, saya ingin memilih folder tujuan dengan dialog Windows dan tahu jika folder tidak bisa ditulis. | `open({ directory: true })` [13]; default `Dokumen\CertiForge\Ekspor\<Template>`; uji tulis; pesan §8.4; ingat per proyek | P0 |
| E5 | Sebagai pengguna, saya ingin peringatan sebelum menimpa berkas lama di folder tujuan. | Pindai nama bentrok (case-insensitive); dialog pilihan Ganti Nama/Timpa/Lewati/Batalkan; tidak pernah menimpa tanpa izin | P0 |
| E6 | Sebagai pengguna, saya ingin melihat progres, ETA, dan dapat menjeda atau membatalkan proses tanpa kehilangan hasil. | Dialog §2.9; backend Rust + event; ETA setelah 5 berkas; jeda aman; batal dengan konfirmasi; hasil parsial dilaporkan; tulis `.part` lalu rename | P0 |
| E7 | Sebagai pengguna, saya ingin laporan hasil yang jelas serta dapat mencoba lagi hanya baris yang gagal. | Layar hasil §2.10; laporan CSV UTF-8 BOM; Coba Lagi yang Gagal; ringkasan juga diumumkan ke pembaca layar | P0 |
| E8 | Sebagai pengguna, saya ingin membuat arsip ZIP dari hasil ekspor. | ZIP dari berkas berhasil; nama arsip default; opsi tanpa kompresi; tidak memasukkan berkas gagal | P1 |
| E9 | Sebagai pengguna, saya ingin membuka folder hasil langsung dari aplikasi. | `revealItemInDir` / `openPath` [15]; tombol "Buka Folder" di layar hasil dan toast laporan | P0 |
| E10 | Sebagai pengguna, saya ingin menggabungkan semua sertifikat menjadi satu PDF. | Satu PDF N halaman; nama berkas gabungan; baris gagal dilewati dan dicatat; token kolom ditolak dengan pesan | P1 |
| E11 | Sebagai pengguna, saya ingin peringatan dini jika ruang disk tidak cukup atau kegagalan sistematis terjadi. | Estimasi ukuran dari beberapa berkas pertama; pembandingan ruang tersisa; hentikan antrean setelah 3 kegagalan sejenis + dialog | P1 |
| E12 | Sebagai pengguna, saya ingin ekspor yang terputus (aplikasi tertutup) bisa dilanjutkan. | Berkas status ekspor; "Lanjutkan ekspor sebelumnya?" saat membuka; hanya baris belum selesai yang diproses | P2 |

### Epik F — Pratinjau, fidelitas, dan kualitas

| ID | User story | Kriteria penerimaan | Prioritas |
|---|---|---|---|
| F1 | Sebagai pengguna, saya ingin melihat pratinjau PDF asli untuk baris mana pun sebelum ekspor. | Langkah 3 dengan render PDF.js; cache; dropdown peserta dengan pencarian; tombol Sebelumnya/Berikutnya; mode Cepat | P0 |
| F2 | Sebagai pengguna, saya ingin pratinjau menandai baris dengan nama terpanjang/bermasalah agar saya bisa memeriksanya dulu. | Tombol "Baris dengan nama terpanjang", "Baris dengan peringatan"; info baris n dari N | P0 |
| F3 | Sebagai tim pengembang, kami ingin mesin tata letak tunggal sehingga kanvas dan PDF menghasilkan posisi yang sama. | Modul `layout()` murni; renderer DOM & PDF; uji emas 14 kasus §7.6 toleransi ≤ 0,2 mm satu baris / ≤ 0,5 mm multi-baris | P0 |
| F4 | Sebagai pengguna, saya ingin tahu jika ada karakter yang tidak didukung font sebelum PDF dibuat. | Pemeriksaan glyph saat mengetik & di validasi; pesan §8.4; kebijakan blokir/abaikan; uji emoji | P0 |
| F5 | Sebagai pengguna, saya ingin pratinjau menampilkan tulisan "memakai data contoh" bila belum ada data nyata. | Banner §2.7; tombol Impor Data | P0 |
| F6 | Sebagai pengguna, saya ingin menggulir semua halaman pratinjau (gulir atau per halaman) dengan cepat. | Mode "Semua halaman" lazy per 20 halaman; tetap responsif untuk 1.000 baris | P1 |

### Epik G — Aksesibilitas & kualitas lintas fitur

| ID | User story | Kriteria penerimaan | Prioritas |
|---|---|---|---|
| G1 | Sebagai pengguna keyboard, saya dapat menyelesaikan seluruh alur tanpa mouse. | Uji naskah keyboard-only §10.3 lulus; setiap aksi drag punya alternatif [4] | P0 |
| G2 | Sebagai pengguna pembaca layar, saya dapat mengelola bidang lewat panel lapisan dan mendengar status penting. | Peran ARIA benar; pengumuman seleksi & status; uji NVDA pada 6 layar utama [1][6][10] | P0 |
| G3 | Sebagai pengguna low-vision, saya dapat memperbesar UI hingga 200% dan memakai tema kontras tinggi. | Reflow panel; ukuran antarmuka; kontras AA terverifikasi; uji zoom 200% [5][8][9] | P0 |
| G4 | Sebagai pengguna, saya tidak pernah bergantung pada warna saja untuk memahami status. | Audit ikon+teks di semua komponen; uji cetak hitam-putih tangkapan layar [27] | P0 |
| G5 | Sebagai tim, kami ingin audit aksesibilitas otomatis berjalan di CI. | axe-core pada Storybook/e2e; gagal jika ada pelanggaran serius; laporan kontras | P1 |
| G6 | Sebagai pengguna, saya ingin aplikasi menghormati pengaturan "kurangi animasi" dan tema gelap/terang sistem. | `prefers-reduced-motion`; tema mengikuti sistem + pilihan manual | P1 |

### 12.1 Urutan rilis yang disarankan

1. **Milestone 0 — Kerangka & mesin (2–3 minggu):** model data proyek (`.cfproj`), mesin tata letak `layout()`, renderer DOM & PDF untuk teks + gambar, sanitasi nama berkas, unit test + golden tests, prototipe kanvas.
2. **Milestone 1 — Alur inti "happy path" (MVP internal):** A1–A3, B1–B4, B6, B7, B8, B9, B11, B12, C1–C3, C5, C7, C8, D1–D5, D7, E1–E7, E9, F1–F5, G1–G3. Dengan ini satu pengguna bisa membuat 100 sertifikat dari CSV di laptop sendiri.
3. **Milestone 2 — Kualitas & kepercayaan:** B5, B10, B13, B14, C4, C6 (jika belum), C9, D6, D8, D9, D10, F6, G4, G6, E8, E10.
4. **Milestone 3 — Skala & perluasan:** A5, A6, B15, C10, E11, E12, D9, G5, ekspor PNG, subfolder token.

### 12.2 Definisi selesai (Definition of Done) untuk setiap story UI

- Semua teks UI memakai kunci i18n Bahasa Indonesia dari glosarium §8.2; tidak ada string Inggris tertanam (kecuali nama produk/format).
- Diuji dengan keyboard-only dan lolos checklist §10 untuk komponen yang disentuh.
- Empty state, loading state, error state, dan keadaan sukses untuk fitur tersebut sudah dirancang dan diimplementasikan (§8.4–8.5).
- Perubahan dapat di-undo atau dikonfirmasi (tidak ada kehilangan data tanpa peringatan).
- Diuji pada jendela 1024 × 640 dan zoom UI 200%.
- Copy telah ditinjau terhadap prinsip §8.1 (tidak ada istilah teknis tanpa penjelasan).
- Tes otomatis: unit untuk logika murni (konversi, sanitasi, tata letak), e2e untuk alur utama.

### 12.3 Pertanyaan terbuka untuk diputuskan bersama

1. **Arsitektur generate:** sepenuhnya di Rust (pdf-lib tidak tersedia; pilih crate seperti `printpdf`/`lopdf` + `fontdue`/`rustybuzz`) atau mesin tata letak TS + pdf-lib di Web Worker + Rust untuk I/O? Rekomendasi riset ini: **TS + pdf-lib di Worker, Rust untuk tulis/ZIP/progres** karena mesin tata letak yang sama dipakai kanvas dan PDF, dan PDF.js mudah memverifikasi hasil. Alternatif Rust lebih cepat tetapi menduplikasi logika tata letak atau memerlukan jembatan WASM.
2. **Penyimpanan data di proyek:** salin data ke `.cfproj` (portabel, tetapi berisiko privasi) atau tautkan berkas sumber (data selalu segar, tetapi proyek rusak jika berkas dipindah)? Rekomendasi: **salin + opsi "jangan simpan data"**, dengan tombol "Muat ulang dari berkas".
3. **Dukungan gambar via URL** di kolom foto: apakah masuk 1.0 atau P2? (Offline-first → P2; tetapi kebutuhan foto dari Google Drive/URL sering muncul di komunitas.)
4. **Multi-halaman / multi-template per proyek:** satu template per proyek di 1.0 (sederhana) atau banyak halaman (mis. sertifikat + lampiran transkrip)? Rekomendasi: satu halaman per proyek di 1.0; desain format `.cfproj` agar siap untuk array halaman.
5. **Format PDF sebagai latar:** apakah semua PDF diterima atau hanya PDF standar? Perlu batas ukuran halaman, enkripsi (tolak PDF berpassword dengan pesan jelas), dan formulir (diratakan/tidak didukung).
6. **Urutan kolom di tabel data:** mengikuti urutan berkas atau urutan bidang? Rekomendasi: urutan berkas, dengan tombol "Urutkan berdasarkan bidang".
7. **Batas jumlah baris:** 50.000 cukup? Perlu batas keras untuk mencegah kehabisan memori?

---

## 13. Daftar Sumber

Semua tautan diakses **30 Desember 2026**. Sumber sekunder (panduan pihak ketiga) ditandai *(sekunder)* dan dipakai hanya untuk menggambarkan perilaku alat pembanding.

[1] Page Laubheimer, "Drag–and–Drop: How to Design for Ease of Use", Nielsen Norman Group, 23 Feb 2020 — https://www.nngroup.com/articles/drag-drop/
[2] Raluca Budiu, "Wizards: Definition and Design Recommendations", Nielsen Norman Group, 25 Jun 2017 — https://www.nngroup.com/articles/wizards/
[3] W3C, "Understanding SC 2.5.8: Target Size (Minimum) (Minimum) (Level AA)", WCAG 2.2 Understanding Docs — https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
[4] W3C, "Understanding SC 2.5.7: Dragging Movements (Level AA)", WCAG 2.2 Understanding Docs — https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements.html
[5] W3C, "Understanding SC 1.4.3: Contrast (Minimum) (Level AA)", WCAG 2.2 Understanding Docs — https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
[6] W3C, "Understanding SC 4.1.3: Status Messages (Level AA)", WCAG 2.2 Understanding Docs — https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html
[7] W3C, "Understanding SC 3.3.1: Error Identification (Level A)", WCAG 2.2 Understanding Docs — https://www.w3.org/WAI/WCAG22/Understanding/error-identification.html
[8] W3C, "Understanding SC 2.4.7: Focus Visible (Level AA)", WCAG 2.2 Understanding Docs — https://www.w3.org/WAI/WCAG22/Understanding/focus-visible.html
[9] W3C, "Understanding SC 1.4.10: Reflow (Level AA)", WCAG 2.2 Understanding Docs — https://www.w3.org/WAI/WCAG22/Understanding/reflow.html
[10] Salesforce UX, "Drag and Drop Accessibility Patterns" — https://salesforce-ux.github.io/dnd-a11y-patterns/
[11] Microsoft Learn, "Naming Files, Paths, and Namespaces" (Win32 File I/O) — https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file
[12] Wikipedia Bahasa Indonesia, "Ukuran kertas" (ISO 216, Letter, Legal, F4/Folio) — https://id.wikipedia.org/wiki/Ukuran_kertas
[13] Tauri, "Dialog" plugin (v2) — https://v2.tauri.app/plugin/dialog/
[14] Tauri, "File System" plugin (v2) — https://v2.tauri.app/plugin/file-system/
[15] Tauri, "@tauri-apps/plugin-opener" JavaScript reference (`openPath`, `openUrl`, `revealItemInDir`) — https://v2.tauri.app/reference/javascript/opener/
[16] pdf-lib, "PDFDocument" API reference (`addPage`, `embedFont`, `embedJpg`, `embedPng`, `registerFontkit`, `embedPage`, metadata, `defaultWordBreaks`) — https://pdf-lib.js.org/docs/api/classes/pdfdocument
[17] Figma Help Center, "Adjust your zoom and view options" (Zoom to fit, Shift+1, Shift+0, Shift+2, Ctrl+scroll) — https://help.figma.com/hc/en-us (artikel diakses melalui pusat bantuan Figma)
[18] Adobe, "Data merge" (InDesign) — https://helpx.adobe.com/indesign/desktop/automation-and-scripting/merge-data/merge-data.html ; lihat juga "Data source files" dan panduan Data Merge InDesign (field `<<…>>`, prefiks `@` untuk gambar, opsi Content Placement, Create Merged Document, masalah encoding/delimiter dan teks overset)
[19] Canva Bulk Create & Autofill: Canva Apps SDK "Autofill designs with data" — https://www.canva.dev/docs/apps/rest-apis/autofill-guide/ ; panduan pengguna *(sekunder)*: https://www.lilachbullock.com/how-to-use-canva-bulk-create/ , https://createstimulate.com/blogs/news/canva-bulk-create-tutorial , https://orshot.com/blog/canva-bulk-create-alternative
[20] Certifier: "Generate certificates from spreadsheet data" — https://certifier.io/features/generate-certificates-from-spreadsheet-data ; "Design builder" — https://certifier.io/features/design-builder ; "How to generate certificates from an Excel spreadsheet" — https://certifier.io/blog/how-to-generate-certificates-from-excel-spreadsheet
[21] Y. Shafranovich, "RFC 4180: Common Format and MIME Type for Comma-Separated Values (CSV) Files", IETF, Okt 2005 — https://www.rfc-editor.org/rfc/rfc4180.html
[22] Microsoft Support, "Import or export text (.txt or .csv) files" — https://support.microsoft.com/en-us/office/import-or-export-text-txt-or-csv-files-5250ac4c-663c-47ce-937b-339e391393ba
[23] CardPresso, halaman produk pembuat kartu (database Excel/CSV, desain kartu) — https://www.cardpresso.com/cardpresso-software/
[24] Dokumentasi pustaka rendering: PDF.js — https://mozilla.github.io/pdf.js/ ; Konva — https://konvajs.org/ ; Fabric.js — https://fabricjs.com/
[25] W3C, "CSS Values and Units Module Level 4 — Absolute lengths" (1 in = 2,54 cm = 96 px; 1 px = 1/96 in) — https://www.w3.org/TR/css-values-4/#absolute-lengths
[26] W3C, "Understanding SC 3.3.3: Error Suggestion (Level AA)" — https://www.w3.org/WAI/WCAG22/Understanding/error-suggestion.html ; "Understanding SC 3.3.4: Error Prevention (Legal, Financial, Data) (Level AA)" — https://www.w3.org/WAI/WCAG22/Understanding/error-prevention-legal-financial-data.html
[27] W3C, "Understanding SC 1.4.1: Use of Color (Level A)" — https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html
[28] W3C, "Understanding SC 1.4.11: Non-text Contrast (Level AA)" — https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html

**Catatan verifikasi sumber:** [1]–[11], [13]–[16], [19] (Canva Autofill), [21], [25]–[28] adalah dokumentasi resmi/standar; [12] adalah ensiklopedia yang dirujuk untuk ukuran F4 Indonesia dan sebaiknya dikonfirmasi dengan standar/SNI atau kebutuhan percetakan setempat sebelum dijadikan teks bantuan; [17], [18] adalah pusat bantuan resmi (sebagian halaman mungkin memblokir akses otomatis dari waktu ke waktu); [19] (panduan pengguna) dan [23] adalah sumber sekunder. Klaim perilaku pesaing (Canva, Certifier, InDesign) dipakai sebagai pembanding desain, bukan spesifikasi yang mengikat.

