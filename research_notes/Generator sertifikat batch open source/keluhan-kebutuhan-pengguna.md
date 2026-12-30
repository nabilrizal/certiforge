# Keluhan, Kebutuhan, dan Fitur yang Diminta Pengguna — Software Automated Certificate / Document Generator Berbasis Template

**Topik:** bukti konkret dan bersumber tentang kebutuhan, keluhan, alasan pindah (churn), dan kesediaan membayar pengguna *bulk certificate / document generator* (template + data CSV/Excel → PDF massal), untuk konteks produk desktop Windows open-source (kandidat: Rust/Tauri) yang ditujukan bagi kampus, komunitas, dan kantor di Indonesia.

- **Tanggal riset / akses data:** 30 Desember 2026
- **Status:** catatan riset kebutuhan pengguna (end-user needs), bukan spesifikasi teknis
- **Fokus:** kebutuhan dan keluhan pengguna akhir; arsitektur teknis ada di catatan lain
- **Rentang sumber:** terutama 2024–2026; sumber lebih lama ditandai **[LAMA]** dan hanya dipakai sebagai konteks

> **Legenda kualitas bukti**
> - **[P]** = sumber primer/komunitas (thread Reddit, grup Google, issue tracker, ulasan pengguna)
> - **[P-V]** = ulasan pengguna di platform review (G2/Trustpilot); angka "mentions" adalah ringkasan AI G2 atas ulasan, bukan survei independen
> - **[V]** = halaman resmi vendor (harga, batas fitur, dokumentasi) — fakta produk, bukan keluhan pengguna
> - **[V-K]** = blog vendor pesaing/industri yang menjual alternatif — bukti lemah, hanya untuk triangulasi
> - **[LAMA]** = data/thread >3 tahun sebelum Des 2026
> - **Frekuensi** (Tinggi/Sedang/Rendah) adalah penilaian kualitatif atas jumlah & independensi sumber yang ditemukan, **bukan** persentase populasi.

---

## 1. Ringkasan eksekutif

1. **Nyeri terbesar pengguna bukan "membuat desain", melainkan "baris terakhir" batch.** Pengguna sudah punya desain (Canva/PDF/gambar) dan daftar nama (Excel/Sheets), lalu terjebak di: nama panjang meluber, satu file raksasa tanpa file terpisah bernama rapi, dan error baru ketahuan setelah semua sertifikat jadi — [r/Training](https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/), [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/), [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1cktsvx/mail_merge_helllll/).
2. **Ambang nyeri berulang ada di sekitar 100–300 peserta per batch.** Di bawah itu mail merge/Canva terasa "cukup"; di atas ~100 Autocrat mulai kena kuota Apps Script, di atas 200–300 orang mulai pindah ke alat khusus — [r/Training](https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/), [r/smallbusiness](https://www.reddit.com/r/smallbusiness/comments/1ps9awf/how_do_small_training_businesses_generate/), [Canva Help](https://www.canva.com/help/bulk-create/).
3. **Keluhan #1 di SaaS kredensial digital adalah harga untuk volume kecil dan pembatasan per tier.** Ringkasan G2 untuk Certifier (4,7/5, 610 ulasan): *"pricing expensive and difficult to justify, particularly for small organizations and low certificate volumes"* (**20 mentions**), *"tier-based restrictions on customization, automation, email options, and credential issuance volume on lower plans"* (**14 mentions**) — [G2 Certifier Pros & Cons](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons).
4. **Model kuota tahunan dan batas baris adalah pemicu churn struktural.** Certifier membatasi jumlah kredensial per tahun (paket gratis 250/tahun; Starter US$49/bln tagihan tahunan; Professional US$118/bln; Advanced US$254/bln) dan sisa kuota tidak hangus saat berhenti-lalu-berlangganan lagi — [Certifier Pricing](https://certifier.io/pricing), [Certifier Help Center](https://support.certifier.io/en/articles/10770213-understanding-the-annual-credential-limit). Canva Bulk Create dibatasi **300 baris & 150 kolom** dan hanya untuk paket berbayar — [Canva Help](https://www.canva.com/help/bulk-create/). Di sisi lain, Trustpilot Certifier (4,2/5, 119 ulasan) nyaris tanpa bintang 1–2, artinya **yang pindah adalah segmen volume kecil/cetak, bukan pengguna enterprise yang butuh verifikasi online** — [Trustpilot](https://www.trustpilot.com/review/certifier.io).
5. **Auto-fit nama panjang dan kesetiaan preview↔PDF adalah fitur wajib paling sering diminta.** Guru di Google Issue Tracker (Agu 2024) mengeluh autofit Google Slides di-reset oleh `replaceAllText` sehingga harus memperbaiki tiap kotak manual (*"a huge timesuck"*), issue ini mengumpulkan puluhan komentar sejak 2021 — [Issue 191389037](https://issuetracker.google.com/issues/191389037). Di milis Autocrat, pengguna menyebut *"the worst is people with long names"* — [r/techsupport](https://www.reddit.com/r/techsupport/comments/1974csa/have_to_make_certificates_for_200_people_and_dont/).
6. **Keandalan platform cloud menjadi keluhan nyata 2026.** Insiden Autocrat 2–5 Feb 2026: banyak pengguna serentak mendapat *"There are too many executions running simultaneously…"*; Cloudlab (pembuat Autocrat) mengonfirmasi *"because of the large number of Autocrat users that we are hitting a Google quota"* — [NV Autocrat Add-on Google Group](https://groups.google.com/g/nv-autocrat-add-on/c/I62n16ayGhI). Sekolah sampai "balik ke Excel" — [r/k12sysadmin](https://www.reddit.com/r/k12sysadmin/comments/1qv22ha/autocrat_alternatives/).
7. **Privasi/offline adalah daya tarik yang terbukti, bukan sekadar slogan.** Permintaan *self-hosted & open source* untuk sertifikat bervariasi QR muncul di [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/); pembuat alat gratis di [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/) disambut karena *"no files ever leave the computer"*, dan repo OSS 2026 ramai memakai kata kunci *offline / privacy-first / 100% in-browser / ZIP* — [DoN-sT/Certificate-Generator](https://github.com/DoN-sT/Certificate-Generator), [sagarithm/certart](https://github.com/sagarithm/certart).
8. **Kebutuhan Indonesia yang paling khas: ukuran kertas F4/Folio, perilaku Excel lokal (pemisah daftar & format tanggal), dan distribusi via WhatsApp.** F4 (8,5×13 inci) adalah ukuran default dokumen/fotokopi di Indonesia — [r/indonesia](https://www.reddit.com/r/indonesia/comments/5jxkt8/how_the_heck_did_we_end_up_with_folio_size/) **[LAMA]**; printer sering bermasalah khusus saat mencetak folio — [r/indotech](https://www.reddit.com/r/indotech/comments/1mkqk2d/printer_sering_error_ketika_ngeprint_di_kertas/); WhatsApp dipakai **91,7%** pengguna internet 16+ Indonesia — [Databoks/We Are Social, Mar 2025](https://databoks.katadata.co.id/en/technology-telecommunications/statistics/67ca734b43927/list-of-most-used-social-media-in-indonesia-early-2025). **Namun bukti langsung keluhan pengguna Indonesia tentang alat ini masih tipis** (lihat §7 dan §9).
9. **Peluang posisi CertiForge:** desktop Windows offline-first, tanpa akun, tanpa watermark, tanpa batas baris/kuota, auto-fit + pratinjau baris terburuk, impor Excel/CSV toleran locale Indonesia, output 1 PDF/baris + ZIP dengan penamaan file berbasis token, QR verifikasi offline, preset A4/F4/Letter/kartu, dan harga sekali bayar/open source. Semua ini memetakan langsung ke keluhan bersumber di atas.

---

## 2. Metode, kualitas bukti, dan batasan

**Sumber yang berhasil diakses langsung (30 Des 2026):** thread Reddit (lewat browser), Google Group NV Autocrat Add-on, Google Issue Tracker, halaman bantuan & harga vendor (Canva, Certifier), G2 (Certifier), Trustpilot (Certifier), Microsoft Support (Indonesia), DataReportal, Databoks, serta metadata repo GitHub lewat pencarian GitHub.

**Yang tidak berhasil / tidak dilakukan (jujur):**
- Reddit hanya bisa diakses lewat browser; pencarian `site:reddit.com` lewat mesin pencari tidak dapat diandalkan, jadi thread ditemukan lewat pencarian Reddit internal. Tidak ada analisis kuantitatif sistematis atas ratusan thread.
- **AppSumo, Product Hunt, Capterra (Certifier/Sertifier/Cardpresso), G2 untuk alat selain Certifier, dan komentar YouTube tidak berhasil diverifikasi isinya** dalam sesi ini. Klaim dari sumber-sumber itu **tidak** dimasukkan sebagai kutipan.
- Halaman bantuan Canva dan situs review memblokir fetch otomatis; datanya diambil lewat browser. Halaman Google Docs Community thread 459288220 termuat tetapi isinya tidak terbaca (hanya kerangka halaman), jadi tidak dikutip.
- Tidak ada survei kuantitatif/representatif tentang keluhan pengguna alat sertifikat (baik global maupun Indonesia). Semua angka frekuensi di dokumen ini adalah **sintesis kualitatif**.

**Bias yang harus diwaspadai saat membaca:**
- Reddit condong ke pengguna berbahasa Inggris, melek teknologi, dan segmen "cari gratisan/DIY"; keluhan pengguna kantor/kampus Indonesia yang tidak berbahasa Inggris kemungkinan **under-represented**.
- G2/Trustpilot condong ke SaaS dan vendor yang aktif meminta ulasan; Certifier di Trustpilot hanya punya 119 ulasan dan tidak ada ulasan bintang 1–2.
- Blog vendor pesaing (**[V-K]**) sering mendramatisasi kelemahan pesaing; dipakai hanya bila polanya independen dari sumber **[P]**.

---

## 3. Segmen pengguna utama dan workflow nyata

| Segmen | Bukti konkret | Workflow nyata yang teramati | Nyeri utama | Kesediaan bayar (indikatif) |
|---|---|---|---|---|
| **Panitia acara kampus / HIMA / BEM / kepanitiaan** | Thread r/techsupport: 200 sertifikat penghargaan, "only difference… one text box and the name of the file" [P]; r/excel: 20–40 sertifikat/pelatihan kuartalan, ingin "one pdf per participant" + nama file unik [P] **[LAMA]** | Desain di Canva/Word/InDesign → daftar nama di Excel/Sheets → mail merge / Canva Bulk Create / bagi tugas edit manual → cetak atau kirim | Nama panjang, file terpisah & penamaan, salah nama massal, waktu (acara mendesak), biaya | Rendah–Sedang (uang organisasi terbatas, musiman); sangat sensitif pada gratis/murah & cepat |
| **Guru / dosen / staf sekolah (K-12 & kampus)** | Guru di Google Issue Tracker: "auto-create slides from form data as a teacher… manually change every shape back to AutoFit is a huge timesuck" [P]; r/k12sysadmin: Autocrat jadi "load bearing" lalu error kuota [P]; ekosistem siswa 30–300/batch [P] | Google Sheets/Form → Autocrat/Apps Script/Slides → PDF/email; atau Excel → Word mail merge | Autofit, kuota Apps Script, email harian, data siswa di cloud, reliabilitas | Rendah (anggaran sekolah/pribadi); membeli lewat hibah/sekolah bila ada |
| **Trainer / konsultan / lembaga pelatihan kecil (small training business)** | r/smallbusiness: mail merge "worked pretty well around that size… Once you hit 200+ people regularly it gets annoying… switched to a simple online cert generator" [P]; r/Training: batch 50–300 [P]; r/elearning: course creators & trainers [P] | Excel/Sheets → mail merge/Autocrat/LMS → email/pengiriman; butuh bukti keaslian untuk klien | Skala 50–300, biaya per peserta, error CSV, distribusi & verifikasi | Sedang: mau bayar untuk hemat waktu, tapi menolak kapasitas tahunan & harga per kursi [P-V] |
| **HR / L&D / kantor (internal training, surat tugas, ID card)** | r/techsupport ID card: ~400 kartu dari Excel [P] **[LAMA]**; repo ID card 2026: "Excel/CSV bulk upload, photo drag & drop, A4 sheet auto-layout" [GitHub]; Certifier: entitas enterprise & institusi pendidikan di halaman harga [V] | Data karyawan/peserta → template surat/ID → batch PDF, cetak, arsip | Data pribadi/karyawan (privasi), multi-halaman, penamaan arsip, tanda tangan, konsistensi format | Sedang–Tinggi bila offline, sekali bayar, dan bisa diaudit |
| **Event organizer / komunitas (lari, seminar, webinar, lomba)** | r/canva: "creating certificates for workshops, courses, events, or training programs" 50–300/batch [P]; Certifier: "webinars, completed cohorts" [V] | Peserta dari Google Form/event platform → desain → batch → kirim WhatsApp/email/cetak | Kecepatan, QR verifikasi, variasi field (kategori/juara), distribusi | Sedang |
| **Program sertifikasi / kursus berulang (butuh verifikasi publik)** | r/selfhosted: ingin "automatically generated verifiable link", open source & self-host; bilang pricing Certifier tidak cocok dengan anggaran [P]; Certifier fokus ke verifikasi, LinkedIn, LMS, API [V] | LMS/CRM → API/otomatisasi → halaman verifikasi + email + LinkedIn | Verifikasi/anti-palsu, integrasi, analitik, kepatuhan; **bukan** kebutuhan cetak lokal | Tinggi untuk SaaS (Certifier US$49–254/bln) — segmen ini **bukan** target utama CertiForge |
| **Desainer grafis / percetakan** | r/canva: "I have to be honest I switch over to InDesign" [P]; InDesign Data Merge disebut berulang di [r/techsupport](https://www.reddit.com/r/techsupport/comments/1974csa/have_to_make_certificates_for_200_people_and_dont/) dan [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/) | InDesign/Illustrator → Data Merge → PDF | Kontrol tipografi & cetak presisi; tidak keberatan dengan alat ribet selama hasil presisi | Tinggi untuk alat desain (bukan untuk generator sederhana) |

**Implikasi segmen:** persona inti CertiForge adalah **"operator acara/pelatihan yang punya desain + spreadsheet dan deadline"** (panitia, trainer, staf sekolah/kantor), bukan tim kredensial enterprise. Mereka butuh hasil cetak/kirim yang benar, bukan halaman verifikasi publik atau analitik LinkedIn.

---

## 4. Keluhan utama — tabel terperingkat

> Peringkat disusun dari kombinasi frekuensi sumber, kedekatan sumber dengan CertiForge, dan dampak langsung ke kegagalan batch. Bukti lengkap tiap nomor ada di §4.1–4.14.

| # | Keluhan | Frekuensi bukti | Bukti kunci (ringkas, dengan tautan) | Implikasi fitur untuk CertiForge |
|---|---|---|---|---|
| 1 | **Nama/teks panjang meluber; auto-fit tidak ada atau di-reset; preview beda dengan hasil** | **Tinggi** | Guru: autofit Google Slides di-reset saat `replaceAllText`, "a huge timesuck" [Issue 191389037](https://issuetracker.google.com/issues/191389037); "The worst is people with long names" [r/techsupport](https://www.reddit.com/r/techsupport/comments/1974csa/have_to_make_certificates_for_200_people_and_dont/); vendor: "Long names are the quiet failure" [RowDocs](https://rowdocs.app/how-to/certificates-from-google-sheets/) [V-K] | Auto-fit per kotak (shrink-to-fit dengan batas minimum, opsi wrap 2 baris), tombol "baris terburuk", pratinjau WYSIWYG yang memakai mesin render PDF yang sama, peringatan overflow sebelum ekspor, override manual per baris |
| 2 | **Harga per-kredensial / langganan / batas kuota tahunan** | **Tinggi** | G2: "Expensive at Low Volumes" (20 mentions), kutipan "$50 a month, was a bit much" & "only issue a few badges per month" [G2](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons); "sick of everything out there being subscription-based for something that should be so basic" [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/); pricing Certifier [V] | Lisensi open source + opsi Pro sekali bayar; **tanpa kuota, tanpa akun, tanpa batas jumlah sertifikat**; seluruh fitur inti (QR, ZIP, auto-fit) tidak dikunci per tier |
| 3 | **Batas batch & kuota platform (Canva 300 baris; Autocrat/Apps Script gagal di tengah)** | **Tinggi** | Canva: "up to 300 rows and 150 columns only. Selections beyond this won't be accepted", hanya paket berbayar [Canva Help](https://www.canva.com/help/bulk-create/) [V]; Autocrat: error "too many executions running simultaneously", Cloudlab akui kena "Google quota" [Google Group, Feb 2026](https://groups.google.com/g/nv-autocrat-add-on/c/I62n16ayGhI) [P]; "Autocrat is fine up to ~100. Past that… hits execution time, file creation, or email-sending limits" [r/Training](https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/) [P] | Mesin batch lokal tanpa batas baris; progres per baris + bisa dilanjutkan; error terisolasi per baris; tidak bergantung server; batch 1.000+ terasa biasa |
| 4 | **Mail merge menghasilkan satu file raksasa; tidak ada PDF terpisah dengan nama file rapi** | **Tinggi** | "When I went to run the mail merge it created one large word file, which is 150 pages… I want to save 50 specific files"; jawaban: "Merging and then spitting out individual files isn't a built-in thing" [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1cktsvx/mail_merge_helllll/) [P]; "auto-save a pdf… with a unique file name with the participants name" [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/) [P][LAMA]; pengguna suka karena "file names are according to recipients names so its easy to check them afterwards" [r/Training](https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/) [P] | Ekspor **1 PDF per baris + ZIP**, pola nama file berbasis token (`{{Nama}}_{{ID}}.pdf`), sanitasi karakter ilegal Windows, suffix `_2` untuk duplikat, opsi "combined PDF" untuk cetak, daftar isi ZIP/CSV manifest |
| 5 | **Data Excel/CSV kotor: mapping kolom, tanggal/angka berubah, pemisah & encoding, typo baru ketahuan setelah generate** | **Tinggi** | "Fixing 200 certificates because of one column/name error can be painful. I had to format the CSV twice because of a last name error… After generating only I knew of the errors" [r/canva, ~Sep 2026](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/) [P]; tabel troubleshooting: nama salah, tanggal salah format, merge field kosong, duplikat [Certifier blog, Nov 2026](https://certifier.io/blog/how-to-generate-certificates-from-excel-spreadsheet) [V]; Excel membuka CSV memakai format data regional saat ini (MDY vs YMD, nol di depan) [Microsoft Support ID](https://support.microsoft.com/id-id/excel/get-started/import-or-export-text-txt-or-csv-files) [V] | Wizard impor dengan deteksi otomatis delimiter (`,` `;` tab) & encoding (UTF-8/ANSI), pratinjau tipe data, override format tanggal/angka per kolom (dd/mm/yyyy, titik-koma desimal), mapping kolom tersimpan per template, validasi sebelum generate, laporan error per baris, ekspor ulang **hanya baris gagal** |
| 6 | **Verifikasi keaslian & QR per peserta; QR tidak berguna tanpa hosting** | **Sedang–Tinggi** | Dicari "automatically generated verifiable link", open source & self-host [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/) [P]; "what I feel is really missing is workflow scaling as well as verification capacity" + usul URL berparameter `?certID=` [r/elearning, ~Sep 2026](https://www.reddit.com/r/elearning/comments/1wjm9yg/couldnt_find_a_good_free_certificate_maker_so_i/) [P]; QR verifikasi ada di paket berbayar Certifier [V] | QR per baris dari kolom CSV atau ID otomatis; **payload QR offline yang bisa diverifikasi** (ID + hash tanda tangan dokumen + URL opsional), halaman verifikasi statis opsional (file HTML/registry lokal), QR untuk URL apa pun (mis. formulir/LinkedIn) |
| 7 | **Privasi data: daftar nama/NIK/siswa diunggah ke cloud; butuh lokal/offline** | **Sedang** | "no registration, and no files ever leave the computer… runs locally"; "a massive win for privacy-conscious users" [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/) [P]; "neither open source, nor self hostable" [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/) [P]; "Every recipient's certificate passes through your Drive, which matters if the list is students or staff" [RowDocs](https://rowdocs.app/how-to/certificates-from-google-sheets/) [V-K] | **Local-only by default**: tanpa akun, tanpa telemetri, tanpa unggah; file proyek portabel (`.certiforge`); ekspor/impor pengaturan; pernyataan privasi jelas; fitur jaringan (kirim email/verifikasi publik) harus **opt-in** |
| 8 | **Alur ribet & kurva belajar; UI terasa "clunky"; tutorial kurang** | **Sedang** | G2 cons Certifier: "difficult to learn at first and miss clear tutorials" (13 mentions), "limited… customization" (14), "template selection limited" (10) [G2](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons); "Canva has gotten so clunky i am just avoiding it" [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/); "people who need to get things done now and don't know or don't want to figure out mail merge" [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/) | Alur 3 langkah: **Template → Data → Pratinjau & Ekspor**; drag-and-drop field dengan snapping; contoh data langsung di kanvas; undo/redo; template preset siap pakai (sertifikat, piagam, surat tugas, ID card); pesan error berbahasa Indonesia yang manusiawi |
| 9 | **Tidak ada distribusi (email/WhatsApp) & pelacakan setelah PDF jadi** | **Sedang** | "Stretch goal would then be able to easily email those certificates" [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/) [P][LAMA]; "Scheduling certificates to send later is a paid feature, so on the free plan I send them by hand" [G2](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons); pertanyaan "how do you distribute the finished certificates?" [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/) [P] | Ekspor folder/ ZIP siap distribusi: pengelompokan per kelas/divisi, nama file ramah WhatsApp/email, manifest CSV berisi path file + kontak; opsional: integrasi SMTP lokal (kredensial user sendiri), tombol "buka folder", template pesan pengantar |
| 10 | **Duplikat, nama ganda, dan salah kirim karena data ganda** | **Sedang** | "Duplicate certificates are created… records were uploaded twice, or automation retried after edits" [Certifier blog](https://certifier.io/blog/how-to-generate-certificates-from-excel-spreadsheet) [V]; pasangan nama sama diberi `_2`/`_3` [MailMergeKit](https://mailmergekit.com/bulk-certificate-generator) [V-K]; "if names were incorrect I would just do it again" (mengulang seluruh batch) [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/) [P] | Deteksi duplikat per kolom kunci (email/ID/nama+kelas), laporan sebelum generate, opsi lewati/gabung/tetap buat dengan suffix, ingest idempoten (hash baris), "generate ulang hanya yang berubah" |
| 11 | **Tergantung internet; error tak terduga & kuota email harian** | **Sedang** | Insiden Autocrat Feb 2026 & kuota Google [Google Group](https://groups.google.com/g/nv-autocrat-add-on/c/I62n16ayGhI) [P]; "the daily limit is 100 emails per day" (akun Gmail biasa, komentar pengguna) [ibid.] [P]; pengguna diminta menunggu/hubungi dukungan; 19,5% populasi Indonesia (55,8 juta) masih offline [DataReportal Digital 2026](https://datareportal.com/reports/digital-2026-indonesia) [V] | 100% fungsi inti offline; tidak ada dependensi layanan pihak ketiga; pengiriman email tidak digabung ke alur inti (dan jika ada, pakai SMTP pengguna dengan antrean yang bisa dijeda) |
| 12 | **Watermark, wajib daftar akun, template terkunci** | **Rendah** (bukti lemah) | Hanya satu sumber, berupa posting peluncuran alat sendiri: "I tried 10+ tools and most had signup requirements, watermarks, limited templates, or poor customization" [r/elearning, ~Sep 2026](https://www.reddit.com/r/elearning/comments/1wjm9yg/couldnt_find_a_good_free_certificate_maker_so_i/) [P/self-promo] | Tanpa watermark, tanpa signup, semua elemen template dapat diedit; jadikan poin pemasaran utama — tetapi validasi ulang dengan pengguna nyata |
| 13 | **Kebutuhan multi-halaman, multi-template, field kondisional, dan foto/ID card** | **Sedang** (kebutuhan fitur, bukan keluhan keras) | Mail merge 50 surat × 3 halaman per penerima [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1cktsvx/mail_merge_helllll/) [P]; "three different (but similar) certificates" untuk batch yang sama [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/) [P]; Certifier baru menambahkan "multi-page credentials (up to 10 pages)" di paket Professional [Certifier Pricing](https://certifier.io/pricing) [V]; repo ID card 2026 menonjolkan foto dari Excel + layout A4 [GitHub](https://github.com/ATAVA-DIGITAL/Automated-ID-Card-Generator) | Template multi-halaman; blok/filed kondisional (`if {{Juara}} == 1`); beberapa template dalam satu proyek (sertifikat + transkrip); field gambar dari folder/ZIP dengan pencocokan nama file; layout kartu N-up (beberapa kartu per A4) |
| 14 | **Desain/tipografi terbatas di alat gratis & SaaS** | **Rendah–Sedang** | G2 cons: desain terbatas (14 mentions) [G2](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons); pengguna pindah ke InDesign untuk kualitas [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/) [P] | Tetap sederhana, tapi hormati tipografi: font kustom (TTF/OTF) + embedding, spasi huruf/baris, bayangan/opasitas dasar, preset warna, tanpa mengorbankan kecepatan |

### 4.1 Elaborasi: nama panjang & "preview ≠ hasil"

- **Bukti primer terkuat** adalah issue tracker Google sendiri: `Shape.getText().replaceAllText()` mereset autofit shape ke `NONE`, sehingga template dengan "shrink text on overflow" rusak setelah merge. Pelapor awal (2021) dan guru (Agu 2024) meminta opsi `setAutofitType()`; komentar terakhir yang terbaca: *"attempting to auto-create slides from form data as a teacher and the fact that I have to go back and manually change every shape back to AutoFit is a huge timesuck"* — [Issue 191389037](https://issuetracker.google.com/issues/191389037). **(Sumber primer, 2021–2024; masih terbuka saat diakses.)**
- **Kutipan komunitas:** *"The worst is people with long names, so you want to inspect the documents before printing."* — [r/techsupport](https://www.reddit.com/r/techsupport/comments/1974csa/have_to_make_certificates_for_200_people_and_dont/). OP mengakui solusi sementaranya: *"I just made the text box really long and centered the text which worked out."*
- **Blog industri [V-K] (untuk triangulasi, bukan bukti utama):** *"Long names are the quiet failure. replaceAllText does not resize anything, so a name noticeably longer than the one you designed around either overflows its box or wraps onto a second line — and you find out by opening the PDFs one at a time."* — [RowDocs](https://rowdocs.app/how-to/certificates-from-google-sheets/). *"Long values break layouts… the single most common cause of a batch that has to be regenerated."* — [Zandovi](https://zandovi.com/blog/canva-bulk-create-limits/). *"A long name runs off the text box… Size the box for the longest value in the sheet, and test with that row."* — [SourceToDocs](https://sourcetodocs.com/blog/mail-merge-google-slides/).

**Implikasi desain:** auto-fit tidak cukup "mengecilkan font". Perlu (a) batas minimum ukuran huruf dan mode fallback (wrap 2 baris / elipsis), (b) tombol "uji nama terpanjang" yang menyorot baris bermasalah, (c) pratinjau yang dirender oleh mesin layout PDF final (bukan HTML perkiraan), (d) laporan "baris ini akan overflow" sebelum ekspor.

### 4.2 Elaborasi: harga, kuota, dan tier

- **Certifier (pesaing SaaS rujukan):** paket gratis 250 kredensial/tahun; Starter US$49/bln (tagihan tahunan; US$58 bulanan); Professional US$118/bln tahunan (US$138 bulanan); Advanced US$254/bln tahunan (US$299 bulanan), dengan batas terbitan tahunan yang dapat disesuaikan; **QR code verifikasi, bulk ZIP export, multi-page (hingga 10 halaman), renewal, dan email kustom berada di paket Professional ke atas** (tabel perbandingan) — [Certifier Pricing](https://certifier.io/pricing).
- **Mekanisme kuota:** *"If you decide to unsubscribe… with 500 certificates left… and then subscribe once again in May, you will see that your certificate limit is 500 certificates"*; sisa kuota mengikuti akun, bukan direset — [Certifier Help Center](https://support.certifier.io/en/articles/10770213-understanding-the-annual-credential-limit).
- **Kebijakan refund:** *"after the refund, your issued certificates will be deactivated and deleted"* — [Certifier Pricing FAQ](https://certifier.io/pricing).
- **Suara pengguna (G2):**
  - *"The cost, we think, $50 a month, was a bit much"* (Small-Business, 5/5).
  - *"I would love to try the paid features, but for now, the cost isn't justified since I only issue a few badges per month."*
  - *"Scheduling certificates to send later is a paid feature, so on the free plan I send them by hand."*
  - *"The part where badges are also counted toward certificates. There is a limit on how much you can issue…"*
  — semuanya di [G2 Certifier Pros & Cons](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons). G2 merangkum: mahal di volume rendah (20 mentions), batasan tier (14), kustomisasi terbatas (14), sulit dipelajari awalnya (13), pilihan template terbatas (10).
- **Sisi lain:** Trustpilot Certifier 4,2/5 dari 119 ulasan, 86% bintang 5, **tidak ada ulasan bintang 1–2**, dengan pujian khas *"I took 10 minutes to send out digital certificates from the moment I signed up"* (Jan 2025) — [Trustpilot](https://www.trustpilot.com/review/certifier.io). Artinya produk SaaS ini disukai oleh segmen yang memang butuh distribusi digital & verifikasi; **celahnya ada pada pengguna volume rendah, yang butuh cetak/lokal, dan yang tidak mau langganan**.

### 4.3 Elaborasi: batas batch, mail merge, dan file output

- Canva: *"You can select up to 300 rows and 150 columns only. Selections beyond this won't be accepted."*; Bulk Create tersedia di Pro/Teams/Business/Enterprise/Education/Nonprofit (desktop) — [Canva Help](https://www.canva.com/help/bulk-create/). Pengguna di [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/) menyebut "if you go over the limit like say a 1000, it will just make several new designs"; pengguna lain langsung menyerah dan pindah ke InDesign.
- Autocrat: error serentak 2–5 Feb 2026, termasuk untuk merge tanpa email (*"getting this error with a simple merge, no emails being sent"*); Cloudlab: *"because of the large number of Autocrat users that we are hitting a Google quota on the application"* — [Google Group](https://groups.google.com/g/nv-autocrat-add-on/c/I62n16ayGhI). Thread pendamping: [r/GoogleAppsScript "Autocrat… too many executions error since Feb 3, 2026"](https://www.reddit.com/r/GoogleAppsScript/comments/1qvm27s/autocrat_google_sheets_authorization_too_many/) (judul thread dari hasil pencarian).
- Sekolah: *"Most of our documents using it are currently throwing an error that 'There are too many executions running simultaneously…'"*; *"I sent people back to Excel and I think they're organizing a mob to burn my office down… it was load bearing."* — [r/k12sysadmin](https://www.reddit.com/r/k12sysadmin/comments/1qv22ha/autocrat_alternatives/).
- Mail merge Word: OP dengan 50 surat × 3 halaman mendapat satu file 150 halaman dan tidak bisa memecahnya; solusi komunitas = macro atau potong manual di PDF viewer — [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1cktsvx/mail_merge_helllll/). Masalah serupa (ingin nama file = nomor registrasi) dibahas di [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/5108590/how-to-save-all-pages-as-seperate-word-documents-w) **[LAMA, 2020]**.

### 4.4 Elaborasi: data kotor & validasi sebelum generate

- **Kesalahan ditemukan setelah generate** adalah pola yang berulang: *"Fixing 200 certificates because of one column/name error can be painful. I had to format the CSV twice because of a last name error… After generating only I knew of the errors"* — [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/). Pengguna lain mengaku mengulang seluruh batch bila ada nama salah.
- **Kegagalan khas yang didokumentasikan vendor:** nama salah (nama depan/belakang terpisah, mapping tertukar, formula belum jadi nilai), tanggal salah format, merge field kosong, duplikat, upload gagal (format salah, kolom tanpa header) — [Certifier blog, diperbarui Nov 2026](https://certifier.io/blog/how-to-generate-certificates-from-excel-spreadsheet) **[V]**. Untuk validasi per field: *"No per-field validation before generating. Bulk Create maps whatever is in the cell. If row 88 has a malformed date or a code in the wrong format, you find out by looking at page 88."* — [Zandovi](https://zandovi.com/blog/canva-bulk-create-limits/) **[V-K]**.
- **Tanggal/angka:** merge membaca nilai mentah → "1.32" alih-alih "132%"; format harus diseragamkan di sheet — [SourceToDocs](https://sourcetodocs.com/blog/mail-merge-google-slides/) **[V-K]**; [MailMergeKit](https://mailmergekit.com/bulk-certificate-generator) **[V-K]** mencatat tanggal yang diketik sebagai teks akan tercetak apa adanya sehingga `3/5/26` dan `5 March 2026` bisa bercampur dalam satu batch.

### 4.5 Elaborasi: keaslian, QR, dan privasi

- [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/) (sekitar Mar 2024) meminta: nama, nama kursus, nama & logo organisasi, skor, plus *"automatically generated verifiable link… see a digital version of the certificate, which will essentially verify it's authenticity"*; menyebut certifier.io *"neither open source, nor self hostable, and their pricing does not suit my current budget."*
- [r/elearning](https://www.reddit.com/r/elearning/comments/1wjm9yg/couldnt_find_a_good_free_certificate_maker_so_i/) (~Sep 2026): komentator meminta tanda tangan terenkripsi/diam-diam di gambar (anti-palsu), dan menyebut yang hilang adalah *"workflow scaling as well as verification capacity"*, plus usul link berparameter (`?certID=123`) yang mengisi sertifikat otomatis dan bisa dibagikan ke LinkedIn.
- Implikasi realistis untuk aplikasi **offline**: QR berisi payload yang dapat diverifikasi tanpa server (mis. `certiforge://verify?id=...&sig=...` atau URL dengan hash), ditambah ekspor "halaman/registry verifikasi statis" yang bisa di-host siapa pun bila mau. Ini memenuhi kebutuhan keaslian tanpa memaksa model langganan cloud.

### 4.6 Elaborasi: distribusi & pasca-generate

- Kebutuhan distribusi muncul konsisten: email per peserta [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/); pertanyaan cara mendistribusikan dan melacak [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/); Certifier menjual email delivery, penjadwalan, dan pengingat sebagai fitur berbayar [V].
- Namun untuk target CertiForge (offline, privasi), distribusi sebaiknya **tidak** menjadi ketergantungan cloud: cukup pastikan file mudah dibagikan manual. Pengguna [r/Training](https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/) secara eksplisit menghargai nama file yang sesuai nama penerima *"so its easy to check them afterwards"* — ini juga yang membuat pengiriman manual via WhatsApp/email menjadi layak.

### 4.7 Elaborasi: multi-halaman, multi-template, field kondisional, gambar

- **Multi-halaman:** mail merge 3 halaman per penerima [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1cktsvx/mail_merge_helllll/); Certifier menambahkan "multi-page credentials (up to 10 pages)" dan "transcripts and supporting pages" sebagai fitur baru di paket Professional — [Certifier Pricing](https://certifier.io/pricing) **[V]**. Sinyal pasar: program pelatihan butuh sertifikat + transkrip/rekap nilai.
- **Multi-template dalam satu batch:** [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/) **[LAMA]** menyebut "three different (but similar) certificates" untuk batch peserta yang sama → kebutuhan template bersaudara (varian warna/logo) yang berbagi mapping data.
- **Field kondisional:** tidak ditemukan thread keluhan eksplisit; sinyal tidak langsung dari [r/techsupport ID card](https://www.reddit.com/r/techsupport/comments/8ua1l2/help_me_create_id_cards_with_excel/) (kartu dengan kategori/golongan berbeda) dan dari praktik umum "juara 1/2/3". **Tandai sebagai inferensi.**
- **Gambar/foto per baris & layout kartu:** repo ID card 2026 (ATAVA: *"Excel/CSV Bulk Upload, Photo Drag & Drop, A4 Sheet Auto-Layout"* — [GitHub](https://github.com/ATAVA-DIGITAL/Automated-ID-Card-Generator); [Cardify PRO](https://github.com/ABHiiiCHOUHAN/cardify-pro): *"Excel import, layout switching, PDF & ZIP exports"*; [School-ID-Card-Generator](https://github.com/yadavnagji-web/School-ID-Card-Generator): *"Offline Software with Bulk Excel Import"*). Ini menunjukkan segmen ID card menuntut hal yang sama (Excel, foto, ZIP) **plus** layout N-up dan sisi belakang.

---

## 5. Fitur wajib (table stakes) vs fitur pembeda

### 5.1 Fitur wajib — tanpa ini pengguna kembali ke mail merge/Canva

| Fitur wajib | Bukti kebutuhan | Catatan implementasi untuk konteks CertiForge |
|---|---|---|
| **Auto-fit teks + batas minimum + uji baris terpanjang** | [Issue 191389037](https://issuetracker.google.com/issues/191389037); [r/techsupport](https://www.reddit.com/r/techsupport/comments/1974csa/have_to_make_certificates_for_200_people_and_dont/); [RowDocs](https://rowdocs.app/how-to/certificates-from-google-sheets/) | Fitur paling sering disebut; wajib ada di rilis pertama |
| **Impor CSV & XLSX (multi-sheet) dengan delimiter/encoding otomatis** | [Microsoft Support ID](https://support.microsoft.com/id-id/excel/get-started/import-or-export-text-txt-or-csv-files); [Canva Help](https://www.canva.com/help/bulk-create/) (CSV/XLSX) | Indonesia: dukung `;` dan `,`, desimal koma, encoding ANSI/UTF-8, sheet picker |
| **Mapping kolom → field (drag & drop) yang tersimpan per template** | Keluhan mapping/tanggal [Certifier blog](https://certifier.io/blog/how-to-generate-certificates-from-excel-spreadsheet); [Canva Help](https://www.canva.com/help/bulk-create/) | Simpan mapping di file proyek; tampilkan tipe data terdeteksi |
| **Pratinjau WYSIWYG dengan data nyata** | "you find out by looking at page 88" [Zandovi](https://zandovi.com/blog/canva-bulk-create-limits/); "you find out by opening the PDFs one at a time" [RowDocs](https://rowdocs.app/how-to/certificates-from-google-sheets/) | Render memakai mesin PDF final; navigasi antar baris; highlight overflow |
| **Ekspor 1 PDF per baris + ZIP** | [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1cktsvx/mail_merge_helllll/); [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/); Certifier professional tier [V] | ZIP harus bisa dibuka Excel/Windows Explorer; sertakan manifest.csv |
| **Penamaan file otomatis berbasis token + sanitasi + suffix duplikat** | [r/Training](https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/); [MailMergeKit](https://mailmergekit.com/bulk-certificate-generator) | Contoh: `Sertifikat_{{Nama}}_{{ID}}.pdf`; tangani `/ \ : * ? " < > |`, spasi ganda, nama kosong |
| **QR / barcode per baris** | [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/); QR Certifier di paket berbayar [V] | Sumber data QR: kolom URL/ID, template URL dengan token, atau ID otomatis; QR harus tajam untuk cetak (vektor) |
| **Nomor sertifikat otomatis (berurutan / dari kolom)** | Kebutuhan "unique file name"/ID di [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/) & [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/5108590/how-to-save-all-pages-as-seperate-word-documents-w) | Pola nomor dengan prefix/tahun/urutan; `{{NO}}`; jangan pernah menghasilkan nomor ganda |
| **Tanggal & angka berformat lokal (dd MMMM yyyy, 1.234,56)** | [SourceToDocs](https://sourcetodocs.com/blog/mail-merge-google-slides/) ("1.32" vs "132%"); [Certifier blog](https://certifier.io/blog/how-to-generate-certificates-from-excel-spreadsheet) | Format tanggal Indonesia + Inggris; parsing tanggal Excel (serial) vs teks; peringatan tanggal ambigu |
| **Ukuran kertas: A4, F4/Folio (215×330 mm), Letter, custom; orientasi** | [r/indonesia](https://www.reddit.com/r/indonesia/comments/5jxkt8/how_the_heck_did_we_end_up_with_folio_size/); [r/MicrosoftExcel F4](https://www.reddit.com/r/MicrosoftExcel/comments/7ne7nc/cara_mudah_menambahkan_ukuran_kertas_f4/) (judul; **[LAMA]**) | F4 = keunggulan lokal; simpan ukuran kustom per template; ingatkan margin aman printer |
| **Dukungan tanda tangan (gambar PNG transparan, blok tanda tangan, tanggal)** | Mail merge 3 halaman & "signatures and logos stay perfectly placed" [r/Training](https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/); [Issue 191389037](https://issuetracker.google.com/issues/191389037) | Paling tidak: gambar TTD + teks nama/jabatan; e-signature kriptografis sebagai pembeda |
| **Penanganan duplikat & validasi per baris + laporan error** | [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/); [Certifier blog](https://certifier.io/blog/how-to-generate-certificates-from-excel-spreadsheet) | Kunci duplikat dapat dipilih; ringkasan "12 siap, 2 duplikat, 1 kosong"; tombol "ekspor hanya yang siap" |
| **Operasi offline, tanpa akun, tanpa watermark** | [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/); [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/); [r/elearning](https://www.reddit.com/r/elearning/comments/1wjm9yg/couldnt_find_a_good_free_certificate_maker_so_i/) (lemah) | Ini *positioning* sekaligus fitur; harus benar-benar tanpa panggilan jaringan |
| **Template preset + unggah template sendiri (gambar & PDF)** | [Canva Help](https://www.canva.com/help/bulk-create/); repo OSS 2025–2026 (template PDF + CSV: [LombokDev/sertifikat-generator](https://github.com/LombokDev/sertifikat-generator), [aether-flux/recred](https://github.com/aether-flux/recred)) | Sediakan 5–10 preset (sertifikat, piagam, surat tugas, ID card, invoice/letter) + template kosong; unggah PNG/JPG/PDF |
| **Multi-baris / wrap dan perataan teks** | Keluhan nama panjang (lihat §4.1) | Mode "satu baris auto-shrink" vs "bungkus maksimal 2–3 baris lalu shrink"; pusatkan vertikal di kotak |

### 5.2 Fitur pembeda yang diminta (dan nilai strategisnya)

| Fitur pembeda | Bukti / sinyal permintaan | Nilai strategis bagi CertiForge | Prioritas |
|---|---|---|---|
| **Verifikasi QR offline (payload bertanda tangan + halaman verifikasi statis opsional)** | [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/); [r/elearning](https://www.reddit.com/r/elearning/comments/1wjm9yg/couldnt_find_a_good_free_certificate_maker_so_i/); QR di paket berbayar Certifier [V] | Membedakan dari Canva/mail merge (tidak punya verifikasi) tanpa memaksa cloud | **Tinggi** |
| **Field kondisional & blok bersyarat** (`if`, `show/hide`, teks alternatif) | Inferensi dari multi-template/ID card [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/), [r/techsupport ID card](https://www.reddit.com/r/techsupport/comments/8ua1l2/help_me_create_id_cards_with_excel/); dipakai PlainMerge (prior art) | Batch kompleks (juara/predikat/divisi) tanpa membuat template terpisah | Tinggi |
| **Multi-halaman & multi-template dalam satu proyek** | [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1cktsvx/mail_merge_helllll/); Certifier multi-page [V] | Sertifikat + transkrip + surat pengantar; varian sertifikat per kategori | Tinggi |
| **Impor PDF sebagai template (bukan hanya gambar)** | Repo OSS Indonesia [LombokDev](https://github.com/LombokDev/sertifikat-generator) & [recred](https://github.com/aether-flux/recred) memakai template PDF + CSV; mayoritas pesaing hanya gambar | Lebih presisi & vektor; desain dari InDesign/Figma/Canva diekspor PDF tetap tajam | Tinggi (diferensiasi teknis) |
| **Penamaan file cerdas + paket distribusi** (folder per grup, manifest, template pesan WhatsApp/email) | [r/Training](https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/); [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/) | "Last mile" yang tidak diselesaikan Canva/mail merge; sangat relevan untuk WhatsApp di Indonesia | Tinggi |
| **Kirim email via SMTP pengguna sendiri (opsional, opt-in)** | Kebutuhan email [r/excel](https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/); batas 100 email/hari di komentar [Google Group](https://groups.google.com/g/nv-autocrat-add-on/c/I62n16ayGhI) | Memenuhi kebutuhan distribusi tanpa menyimpan data di server CertiForge; tetap jujur soal batas SMTP | Sedang |
| **E-signature / PDF signing (PAdES, hash dokumen)** | [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/); komentar tanda tangan terenkripsi [r/elearning](https://www.reddit.com/r/elearning/comments/1wjm9yg/couldnt_find_a_good_free_certificate_maker_so_i/) | Nilai untuk surat tugas & sertifikat resmi; bisa bertahap: hash + QR dulu, PAdES kemudian | Sedang |
| **Template preset + galeri komunitas (format JSON portabel)** | G2 cons "template selection limited" [G2](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons); repo OSS berbagi template | Onboarding cepat; efek jaringan open source | Sedang |
| **ID card / layout N-up (beberapa kartu per A4, sisi depan-belakang, foto dari folder)** | Repo ID card 2026 ([ATAVA](https://github.com/ATAVA-DIGITAL/Automated-ID-Card-Generator), [Cardify](https://github.com/ABHiiiCHOUHAN/cardify-pro)); [r/techsupport](https://www.reddit.com/r/techsupport/comments/8ua1l2/help_me_create_id_cards_with_excel/) **[LAMA]** | Memperluas TAM ke panitia yang mencetak kartu peserta; komponen layout sama dengan sertifikat | Sedang |
| **Pemrosesan batch tahan gagal: progres, jeda/lanjut, "hanya baris gagal"** | Kegagalan di tengah batch Autocrat/Apps Script [Google Group](https://groups.google.com/g/nv-autocrat-add-on/c/I62n16ayGhI); [r/k12sysadmin](https://www.reddit.com/r/k12sysadmin/comments/1qv22ha/autocrat_alternatives/) | Kepercayaan untuk batch 500–5.000; pembeda vs alat web yang timeout | Tinggi |
| **Local-only / privasi sebagai fitur yang bisa dibuktikan** (tanpa akun, tanpa telemetri, kode terbuka, file proyek portabel) | [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/); [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/) | Keunggulan perdagangan utama vs Canva/Certifier/Autocrat; juga jawaban atas kepatuhan data siswa/karyawan | **Tinggi** |

**Catatan kejujuran:** fitur "kirim via WhatsApp" tidak muncul sebagai permintaan eksplisit di thread yang saya baca. Yang ditemukan adalah preferensi distribusi manual dengan nama file yang benar dan fakta dominasi WhatsApp di Indonesia (§7). Integrasi WhatsApp resmi (Business API) mahal dan tidak cocok untuk alat offline; karena itu rekomendasi saya adalah **"siap-kirim WhatsApp"** (nama file, folder, manifest, template pesan), bukan integrasi API.

---

## 6. Alasan pindah/meninggalkan tool (churn) dan apa yang rela dibayar

### 6.1 Pemicu churn, diurutkan dari bukti terkuat

1. **Harga tidak sebanding untuk volume kecil/rendah.** G2: 20 mentions "Expensive at Low Volumes"; *"only issue a few badges per month"*; *"$50 a month, was a bit much"* — [G2](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons). Pesaing yang menargetkan keluhan ini memakai judul seperti *"3 Certifier Alternatives for Teams Tired of Expensive Annual Certificate Caps"* ([Medium, Jun 2026](https://medium.com/@peter.fields/3-certifier-alternatives-for-teams-tired-of-expensive-annual-certificate-caps-9e379187b0ac) — artikel pemasaran, bukan bukti pengguna).
2. **Fitur penting dikunci di tier lebih tinggi.** Penjadwalan email, QR, bulk ZIP, email kustom, dan batas volume berada di paket atas — [G2](https://www.g2.com/products/certifier/reviews?qs=pros-and-cons), [Certifier Pricing](https://certifier.io/pricing). Kutipan: *"Scheduling certificates to send later is a paid feature, so on the free plan I send them by hand."*
3. **Batas batch & kegagalan di tengah jalan.** Canva: 300 baris/150 kolom [V]; Autocrat: kuota & error serentak [Google Group Feb 2026]; makin besar batch, makin kuat alasan pindah. r/smallbusiness: *"Once you hit 200+ people regularly though it gets annoying… We switched to a simple online cert generator"* — [r/smallbusiness](https://www.reddit.com/r/smallbusiness/comments/1ps9awf/how_do_small_training_businesses_generate/).
4. **Kualitas output & error yang baru terlihat setelah jadi.** Nama terpotong/overflow, salah map kolom, typo massal — [Issue 191389037](https://issuetracker.google.com/issues/191389037), [r/canva](https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/). Pengguna mengulang seluruh batch.
5. **Kompleksitas & friksi alat.** *"Canva has gotten so clunky i am just avoiding it"* [r/canva]; *"don't know or don't want to figure out mail merge"* [r/MicrosoftWord]; G2 "difficult to learn at first" (13 mentions).
6. **Kebutuhan privasi/self-host/kontrol data.** [r/selfhosted](https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/); *"no files ever leave the computer"* [r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/).
7. **Keandalan & ketergantungan pihak ketiga.** Insiden Autocrat Feb 2026; kuota email harian; perubahan kebijakan platform (Google/Canva) di luar kendali pengguna — [Google Group](https://groups.google.com/g/nv-autocrat-add-on/c/I62n16ayGhI).

### 6.2 Apa yang rela mereka bayar (dan yang tidak)

| Rela bayar | Tidak rela bayar / sangat sensitif |
|---|---|
| **Waktu yang hemat & bebas error** — "I took 10 minutes to send out digital certificates" [Trustpilot, Jan 2025]; G2 pros: hemat waktu (44 mentions), otomatisasi alur (33) [G2] | **Kuota tahunan & kredit per sertifikat**, terutama jika batch hanya 2–4× setahun [G2 20 mentions]; *"sick of everything out there being subscription-based"* [r/MicrosoftWord] |
| **Hasil yang terlihat profesional** (G2 pros: tampilan profesional 42 mentions; kustomisasi branding 47) [G2] | **Biaya per kursi/pengguna** untuk tim kecil (harga Certifier per blok + tier) [Certifier Pricing] |
| **Verifikasi & distribusi** (QR, halaman verifikasi, email, LinkedIn) bagi program yang menerbitkan kredensial rutin [Certifier Pricing; r/selfhosted] | **Watermark, fitur yang dikunci tier, dan wajib akun** (bukti lemah, tapi konsisten dengan sentimen "gratis, tanpa signup") [r/elearning] |
| **Lisensi sekali bayar / perpetual untuk alat lokal** (sinyal: PlainMerge v2 dijual sekali bayar; model "free + donasi" di [r/MicrosoftWord]) — *inferensi dari pola, bukan survei harga* | **Langganan wajib untuk fungsi offline** — tidak ada bukti pengguna mau membayar bulanan untuk generator PDF lokal |

**Kesimpulan churn:** Certifier/Canva/Autocrat tidak ditinggalkan karena "kurang fitur", melainkan karena **model harga dan batas platform berbenturan dengan pola pemakaian musiman/berbatch pengguna kecil dan kebutuhan cetak lokal**. CertiForge sebaiknya tidak meniru model langganan per sertifikat.

---

## 7. Wawasan khusus Indonesia

> Kejujuran bukti: bukti primer Indonesia **langka** di thread berbahasa Inggris. Bagian ini menggabungkan (a) fakta lingkungan yang terdokumentasi dan (b) inferensi yang ditandai jelas. Tidak ditemukan survei/thread Indonesia skala besar yang secara eksplisit mengeluhkan software sertifikat batch.

### 7.1 Format kertas F4/Folio

- F4/Folio (8,5×13 inci ≈ 215×330 mm) adalah ukuran default dokumen & fotokopi di Indonesia. Thread r/indonesia (10 tahun lalu, **[LAMA]**): *"How the heck did we end up with folio size (8.5x13in)/F4 as the default in Indonesia?"*; komentator: *"berbagai jenis SPT standarnya F4 (8X13)"*, dan *"memang mintanya A4, tapi coba ke tempat fotokopian… masukin map A4, kepanjangan"* — [r/indonesia](https://www.reddit.com/r/indonesia/comments/5jxkt8/how_the_heck_did_we_end_up_with_folio_size/).
- **Masalah nyata 2025:** pengguna [r/indotech](https://www.reddit.com/r/indotech/comments/1mkqk2d/printer_sering_error_ketika_ngeprint_di_kertas/) mengeluh *"printer sering error ketika ngeprint di kertas folio"* — printer hanya bermasalah untuk folio (terutama via Wi-Fi), normal di A4. Ini menunjukkan F4 menambah kerumitan ukuran kertas + driver printer.
- Excel tidak menyediakan F4 sebagai ukuran standar; pengguna mencari cara menambahkannya — [r/MicrosoftExcel "cara Mudah menambahkan ukuran kertas F4"](https://www.reddit.com/r/MicrosoftExcel/comments/7ne7nc/cara_mudah_menambahkan_ukuran_kertas_f4/) (judul thread, **[LAMA]**).
- **Implikasi CertiForge:** sediakan preset **A4, F4/Folio (215×330 mm), Letter, Legal**, dan ukuran kustom; tampilkan ukuran dalam mm; peringatkan margin aman cetak (printer kantor umumnya tidak bisa mencetak 4–6 mm terluar — klaim vendor [MailMergeKit](https://mailmergekit.com/bulk-certificate-generator) **[V-K]**, perlu diverifikasi); opsi "cetak 2 kartu per F4/A4".

### 7.2 Excel/CSV lokal: pemisah, desimal, tanggal, encoding

- Microsoft mendokumentasikan bahwa Excel membuka `.csv` memakai **pengaturan format data regional saat ini** untuk menafsirkan tiap kolom (contoh: format MDY vs YMD, angka nol di depan) dan bahwa pemisah daftar default dapat diubah lewat **Pengaturan Wilayah Windows** atau diubah ke titik koma dengan mengubah pemisah desimal menjadi koma — [Microsoft Support (ID)](https://support.microsoft.com/id-id/excel/get-started/import-or-export-text-txt-or-csv-files).
- Microsoft Q&A: *"In European countries, a comma is reserved for the decimal symbol, and the list separator is generally set to…"* (titik koma) — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/5164914/csv-file-are-using-wrong-separator) (snippet; tidak difetch penuh). Pola yang sama berlaku untuk locale Indonesia (desimal koma) — **inferensi**, belum ada sumber Indonesia spesifik yang saya verifikasi.
- **Implikasi CertiForge:** deteksi otomatis delimiter `,` / `;` / Tab (dan opsi paksa), dukung desimal koma dan ribuan titik, parsing tanggal `dd/mm/yyyy` sebagai default locale Indonesia dengan indikator eksplisit + pilihan format Inggris, simpan nilai sebagai teks bila perlu (jangan biarkan "007" menjadi "7"), dukung encoding UTF-8 & ANSI/Windows-1252, dan tampilkan pratinjau 10 baris pertama setelah impor.

### 7.3 Karakter non-ASCII

- Tidak ditemukan keluhan primer Indonesia tentang karakter non-ASCII (nama dengan diakritik, gelar, tanda baca tipografis) dalam sesi ini. Sinyal tidak langsung: nama dengan aksen dan CJK disebut sebagai kasus uji oleh alat pesaing ([MailMergeKit](https://mailmergekit.com/bulk-certificate-generator) **[V-K]**), dan penamaan file harus aman untuk Windows.
- **Implikasi (inferensi):** pakai font yang di-embed (TTF/OTF), uji nama seperti "Dr. María José González-Vázquez", gelar Indonesia ("S.Kom.", "M.Pd."), tanda hubung/em-dash, dan sanitasi nama file Unicode → ASCII/aman Windows.

### 7.4 WhatsApp sebagai kanal distribusi utama

- We Are Social (Feb 2025), dikutip Databoks: **91,7%** pengguna internet Indonesia usia 16+ memakai **WhatsApp**; disusul Instagram 84,6%, Facebook 83%, TikTok 77,4%, Telegram 61,6% — [Databoks](https://databoks.katadata.co.id/en/technology-telecommunications/statistics/67ca734b43927/list-of-most-used-social-media-in-indonesia-early-2025).
- **Inferensi:** distribusi sertifikat di kampus/komunitas/kantor Indonesia kemungkinan besar berakhir di WhatsApp (grup/chat pribadi) atau Google Drive, bukan email massal. Karena itu: nama file harus ramah dibaca manusia (Nama + Nomor), ukuran PDF wajar untuk ponsel, folder/ZIP dikelompokkan per kelas/divisi, dan sediakan **template pesan pengantar** (mis. "Sertifikat atas nama …") lengkap dengan daftar penerima yang bisa disalin. Integrasi WhatsApp Business API **tidak** direkomendasikan untuk rilis awal (biaya, verifikasi bisnis, dan melanggar semangat local-only).

### 7.5 Internet tidak stabil & offline

- DataReportal Digital 2026 Indonesia (data Okt 2025): 230 juta pengguna internet (80,5%), **55,8 juta orang (19,5%) masih offline**, median unduhan seluler 45,01 Mbps dan fixed 39,88 Mbps — [DataReportal](https://datareportal.com/reports/digital-2026-indonesia).
- **Inferensi:** di kantor kampus, sekolah, atau kecamatan, koneksi bisa lambat/terputus saat jam sibuk, dan acara sering di lokasi tanpa Wi-Fi baik. Aplikasi desktop offline menghilangkan risiko timeout di tengah batch 500 sertifikat — sejalan dengan keluhan outage Autocrat (§4.3) dan pujian "runs locally" (§4.6).

### 7.6 Sinyal OSS lokal

- Ada repo Indonesia untuk generator sertifikat berbasis **template PDF + CSV/TSV**: [LombokDev/sertifikat-generator](https://github.com/LombokDev/sertifikat-generator) ("Generator sertifikat dengan menggunakan file templat pdf dan data dalam bentuk csv/tsv"), [ibnux/Generator-Sertifikat-Tolol](https://github.com/ibnux/Generator-Sertifikat-Tolol) (issue lokal: *"Tidak Muncul Nama di local"*, 2020), [smkyappiwns/sertifikat-generator](https://github.com/smkyappiwns/sertifikat-generator) (2025: "aplikasi web untuk membuat sertifikat secara cepat dan otomatis"), [aliefadityanugraha/sertifikat-generator](https://github.com/aliefadityanugraha/sertifikat-generator) (2026, "Website Generate Sertifikat Pondok Ramadhan"). Ini menunjukkan (a) kebutuhan nyata di komunitas/sekolah Indonesia, (b) pola "template PDF + CSV" sudah lazim di kalangan pembuat lokal, dan (c) belum ada yang berupa aplikasi desktop Windows matang — peluang untuk CertiForge.

---

## 8. Rekomendasi untuk pembuat produk (CertiForge)

### 8.1 Prioritas fitur (MoSCoW ringkas)

**Must (MVP, tanpa ini tidak layak disebut pengganti mail merge/Canva):**
1. Impor CSV/XLSX toleran locale Indonesia (delimiter, encoding, tanggal, angka) + mapping kolom tersimpan.
2. Template dari gambar **dan PDF** + drag-drop field teks/QR/gambar dengan snapping.
3. **Auto-fit nama** (shrink dengan batas minimum, opsi wrap) + tombol "uji nama terpanjang" + pratinjau WYSIWYG.
4. Validasi pra-generate (field kosong, duplikat, tanggal tidak valid) + laporan error per baris.
5. Generate **1 PDF per baris + ZIP** dengan penamaan berbasis token, sanitasi, suffix duplikat, dan manifest.csv.
6. Preset kertas A4, F4/Folio (215×330 mm), Letter, custom; orientasi; margin aman.
7. QR per baris (dari kolom/ID otomatis) + nomor sertifikat berurutan; tanggal & angka berformat Indonesia.
8. 100% offline, tanpa akun, tanpa watermark, progres batch + lanjutkan.

**Should (pembeda tahap 2):**
9. Verifikasi QR offline (payload bertanda tangan/hash + halaman verifikasi statis opsional).
10. Field kondisional + blok bersyarat; multi-halaman; multi-template dalam satu proyek.
11. Ekspor paket distribusi: folder per grup, template pesan WhatsApp/email, daftar kontak.
12. Template preset siap pakai (sertifikat, piagam, surat tugas, ID card) + galeri template JSON portabel.
13. Tanda tangan gambar + blok TTD; opsi e-sign (hash dulu, PAdES kemudian).

**Could (tahap 3):**
14. Layout kartu N-up (beberapa kartu per halaman, sisi belakang), foto dari folder/ZIP dengan pencocokan nama file.
15. SMTP pengguna sendiri (opt-in) untuk kirim email; tidak ada server CertiForge.
16. Impor data dari Google Sheets/Excel dengan pemetaan formula umum (nama lengkap, tanggal Indonesia); "generate ulang hanya baris yang berubah".

### 8.2 Keputusan produk & positioning

- **Positioning yang paling didukung bukti:** *"Mail merge yang tidak menyiksa untuk nama panjang, Excel Indonesia, dan cetak F4 — 100% offline, tanpa langganan."* Setiap frasa dipetakan ke keluhan: mail merge menyiksa (§4.3), nama panjang (§4.1), Excel Indonesia (§7.2), F4 (§7.1), offline (§4.6), langganan (§4.2).
- **Model harga:** open source (inti lengkap, tanpa fitur yang digali) + lisensi Pro sekali bayar untuk kebutuhan profesional (mis. dukungan, preset tambahan, e-sign). Hindari kredit per sertifikat dan batas jumlah baris — keduanya adalah pemicu churn yang terdokumentasi.
- **Privasi sebagai bukti, bukan slogan:** tidak ada telemetri, tidak ada akun, file proyek tunggal berisi template+data+mapping, dokumentasi "apa yang tidak dikirim ke internet". Ini dikutip langsung sebagai alasan pengguna menyukai alat lokal ([r/MicrosoftWord](https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/)).
- **Onboarding 5 menit:** pengguna harus bisa mencapai PDF pertama tanpa membaca tutorial — tandingi kecepatan Certifier ("10 minutes from sign up", [Trustpilot](https://www.trustpilot.com/review/certifier.io)) dan keluhan "difficult to learn" di G2.
- **Bahasa Indonesia dulu, Inggris menyusul:** UI, pesan error, format tanggal, contoh data (nama Indonesia, gelar, kelas, NIM/NIP), dan preset teks ("Piagam Penghargaan", "Sertifikat", "Surat Tugas").
- **Uji dengan pengguna nyata sebelum rilis:** lakukan 5–8 wawancara dengan panitia HIMA/BEM, staf akademik, dan trainer untuk memvalidasi keluhan Indonesia yang belum terdokumentasi baik di web (§9), terutama: ukuran F4, pemisah CSV, WhatsApp, nama bergelar panjang, dan kebutuhan TTD basah/gambar.

### 8.3 Anti-pola yang harus dihindari (dari keluhan pesaing)

- Batas keras jumlah baris/kolom atau kuota tahunan (Canva 300 baris; Certifier *annual credential limit*).
- Fitur inti (QR, ZIP, auto-fit) yang dikunci ke tier mahal.
- Preview yang tidak sama dengan PDF final, atau autofit yang dihitung ulang saat ekspor.
- Mapping kolom yang hilang setiap impor file baru.
- Error generik tanpa nomor baris ("Gagal membuat sertifikat") — selalu tampilkan baris, kolom, nilai, dan saran perbaikan.
- Mengandalkan layanan cloud untuk fungsi inti.

---

## 9. Gap riset & hal yang belum terbukti

1. **Tidak ada data kuantitatif keluhan Indonesia.** Semua wawasan Indonesia di §7 adalah triangulasi dari fakta lingkungan (F4, locale Excel, WhatsApp, penetrasi internet) + satu thread lama; belum ada survei atau analisis ratusan komentar YouTube/forum Indonesia (Kaskus, grup Facebook guru/panitia, TikTok).
2. **AppSumo, Product Hunt, Capterra (Certifier, Sertifier, Cardpresso), G2 selain Certifier, dan YouTube tidak terverifikasi** pada sesi ini. Klaim tentang "watermark" dan "harga per sertifikat" perlu dicek ke ulasan AppSumo/Product Hunt.
3. **Tingkat kesediaan membayar (willingness to pay) untuk aplikasi lokal sekali bayar belum diukur** — hanya inferensi dari perilaku menghindari langganan dan model PlainMerge.
4. **Klaim "preview ≠ hasil" di Canva tidak diuji langsung**; bukti terkuat berasal dari Google Slides/Apps Script dan blog vendor pesaing. Perlu uji mandiri (bandingkan preview Canva vs PDF) jika ingin dikutip di materi pemasaran.
5. **Kebutuhan field kondisional, multi-bahasa sertifikat, dan e-signature** belum muncul sebagai keluhan keras di sumber primer; statusnya "diminta/diinginkan" berdasarkan sinyal tidak langsung.
6. **Data F4** (215×330 mm vs 8,5×13 inci) perlu sumber standar lokal (SNI/percetakan) bila akan dijadikan klaim presisi di UI.

---

## 10. Daftar sumber utama (semua diakses 30 Desember 2026)

### Sumber primer/komunitas
- r/Training — *How do you generate certificates in bulk from an existing design?* (≈2025) — https://www.reddit.com/r/Training/comments/1ps98hf/how_do_you_generate_certificates_in_bulk_from_an/
- r/smallbusiness — *How do small training businesses generate certificates in bulk?* (≈2025/awal 2026) — https://www.reddit.com/r/smallbusiness/comments/1ps9awf/how_do_small_training_businesses_generate/
- r/canva — *How do you handle creating 50–300 certificates at once?* (≈Sep 2026) — https://www.reddit.com/r/canva/comments/1wiycai/how_do_you_handle_creating_50300_certificates_at/
- r/elearning — *Couldn't find a good free certificate maker, so I built one.* (≈Sep 2026) — https://www.reddit.com/r/elearning/comments/1wjm9yg/couldnt_find_a_good_free_certificate_maker_so_i/
- r/MicrosoftWord — *I built a free alternative to Microsoft Mail Merge…* (≈Feb 2026; update Jun 2026) — https://www.reddit.com/r/MicrosoftWord/comments/1r9dvqv/i_built_a_free_alternative_to_microsoft_mail/
- r/k12sysadmin — *AutoCrat Alternatives* (≈akhir 2025/awal 2026) — https://www.reddit.com/r/k12sysadmin/comments/1qv22ha/autocrat_alternatives/
- r/GoogleAppsScript — *Autocrat… too many executions error since Feb 3, 2026* (judul thread) — https://www.reddit.com/r/GoogleAppsScript/comments/1qvm27s/autocrat_google_sheets_authorization_too_many/
- NV Autocrat Add-on Google Group — *Too many simultaneous executions error* (2–5 Feb 2026) — https://groups.google.com/g/nv-autocrat-add-on/c/I62n16ayGhI
- r/selfhosted — *Verifiable course completion certificate generator* (≈Mar 2024) — https://www.reddit.com/r/selfhosted/comments/1bdwheh/verifiable_course_completion_certificate_generator/
- r/techsupport — *Have to make certificates for 200 people and don't want to do it by hand* (≈Jan 2024) — https://www.reddit.com/r/techsupport/comments/1974csa/have_to_make_certificates_for_200_people_and_dont/
- r/MicrosoftWord — *Mail merge helllll!!!!* (≈2023) — https://www.reddit.com/r/MicrosoftWord/comments/1cktsvx/mail_merge_helllll/
- r/excel — *How to use excel to fill fields in a certificate… individual pdfs with unique file name* (≈2020) **[LAMA]** — https://www.reddit.com/r/excel/comments/ne61so/how_to_use_excel_to_fill_fields_in_a_certificate/
- Google Issue Tracker #191389037 — *Requesting setAutofitType() for shapes in Google Apps Script* (2021–2024) — https://issuetracker.google.com/issues/191389037
- r/indonesia — *How the heck did we end up with folio size (8.5x13in)/F4 as the default in Indonesia?* (≈2016) **[LAMA]** — https://www.reddit.com/r/indonesia/comments/5jxkt8/how_the_heck_did_we_end_up_with_folio_size/
- r/indotech — *printer sering error ketika ngeprint di kertas folio* (≈2025) — https://www.reddit.com/r/indotech/comments/1mkqk2d/printer_sering_error_ketika_ngeprint_di_kertas/
- r/MicrosoftExcel — *cara Mudah menambahkan ukuran kertas F4* (judul thread) **[LAMA]** — https://www.reddit.com/r/MicrosoftExcel/comments/7ne7nc/cara_mudah_menambahkan_ukuran_kertas_f4/
- r/techsupport — *Help me create ID Cards with Excel* (snippet) **[LAMA]** — https://www.reddit.com/r/techsupport/comments/8ua1l2/help_me_create_id_cards_with_excel/

### Ulasan pengguna & fakta vendor
- G2 — *Certifier Pros and Cons* (4,7/5; 610 ulasan) — https://www.g2.com/products/certifier/reviews?qs=pros-and-cons
- Trustpilot — *Certifier Reviews* (4,2/5; 119 ulasan) — https://www.trustpilot.com/review/certifier.io
- Certifier — *Pricing* — https://certifier.io/pricing
- Certifier Help Center — *Understanding the Annual Credential Limit* — https://support.certifier.io/en/articles/10770213-understanding-the-annual-credential-limit
- Certifier Blog — *How to Generate Certificates from Excel: 4 Methods* (diperbarui Nov 2026) — https://certifier.io/blog/how-to-generate-certificates-from-excel-spreadsheet
- Canva Help — *Create designs in bulk* — https://www.canva.com/help/bulk-create/
- Microsoft Support (ID) — *Mengimpor atau mengekspor file teks (.txt atau .csv)* — https://support.microsoft.com/id-id/excel/get-started/import-or-export-text-txt-or-csv-files
- Microsoft Q&A — *CSV File are using wrong separator* (snippet) — https://learn.microsoft.com/en-us/answers/questions/5164914/csv-file-are-using-wrong-separator
- Databoks (Katadata) — *List of Most Used Social Media in Indonesia, Early 2025* (We Are Social, Feb 2025) — https://databoks.katadata.co.id/en/technology-telecommunications/statistics/67ca734b43927/list-of-most-used-social-media-in-indonesia-early-2025
- DataReportal — *Digital 2026: Indonesia* (5 Nov 2025) — https://datareportal.com/reports/digital-2026-indonesia

### Repositori open source (metadata GitHub, 2024–2026)
- LombokDev/sertifikat-generator — https://github.com/LombokDev/sertifikat-generator
- aether-flux/recred (Rust CLI, template PDF + CSV) — https://github.com/aether-flux/recred
- DoN-sT/Certificate-Generator (offline, ZIP, 100–500 sertifikat) — https://github.com/DoN-sT/Certificate-Generator
- sagarithm/certart (privacy-first, in-browser) — https://github.com/sagarithm/certart
- yshmarov/certificateowl (CSV → PDF + QR + email) — https://github.com/yshmarov/certificateowl
- nandhakumar-murugan/bulk-certificate-generator (auto-scaling typography) — https://github.com/nandhakumar-murugan/bulk-certificate-generator
- nab331/CertiPy (Excel → sertifikat; issue #1: "no module named gtk" di Windows, 2019) — https://github.com/nab331/CertiPy/issues/1
- ATAVA-DIGITAL/Automated-ID-Card-Generator (Excel/CSV, foto, A4 auto-layout) — https://github.com/ATAVA-DIGITAL/Automated-ID-Card-Generator
- ABHiiiCHOUHAN/cardify-pro (ID card bulk, PDF & ZIP) — https://github.com/ABHiiiCHOUHAN/cardify-pro
- yadavnagji-web/School-ID-Card-Generator (offline, bulk Excel) — https://github.com/yadavnagji-web/School-ID-Card-Generator
- ibnux/Generator-Sertifikat-Tolol (Indonesia) — https://github.com/ibnux/Generator-Sertifikat-Tolol

### Blog vendor/industri — bukti lemah, hanya triangulasi [V-K]
- Zandovi — *Canva Bulk Create: The Limits, and What to Do When You Hit Them* (Agu 2026) — https://zandovi.com/blog/canva-bulk-create-limits/
- RowDocs — *Certificates from Google Sheets* — https://rowdocs.app/how-to/certificates-from-google-sheets/
- SourceToDocs — *Mail Merge in Google Slides: 3 Ways* (Des 2026) — https://sourcetodocs.com/blog/mail-merge-google-slides/
- MailMergeKit — *Bulk Certificate Generator from Excel* — https://mailmergekit.com/bulk-certificate-generator
- Medium (artikel pemasaran) — *3 Certifier Alternatives for Teams Tired of Expensive Annual Certificate Caps* (Jun 2026) — https://medium.com/@peter.fields/3-certifier-alternatives-for-teams-tired-of-expensive-annual-certificate-caps-9e379187b0ac
