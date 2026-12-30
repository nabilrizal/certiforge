# ADR 0001 · Backend PDF untuk CLI alpha

**Status:** Krilla dipakai untuk alpha pertama. Evaluasi perbandingan backend belum ditutup.

CLI memisahkan `PagePlan` dari implementasi `PdfBackend`. Krilla 0.8.2 menghasilkan PDF dengan glyph tertanam, persegi QR vektor, gambar, dan halaman gabungan. Rustybuzz membentuk glyph teks yang sama untuk pengukuran dan rendering. PDFium merasterisasi byte PDF yang dihasilkan backend tersebut. Tes membaca kembali QR dari raster empat tingkat koreksi kesalahan.

Typst dan printpdf tetap kandidat pembanding. Suite alpha belum mengukur kedua alternatif dari input dan pengaturan render yang sama. Keputusan mempertahankan Krilla setelah alpha harus mempertimbangkan hasil perbandingan dan status pemeliharaan Rustybuzz. `cargo-deny` mencatat pengecualian sementara untuk pemberitahuan unmaintained Rustybuzz dan Chrono yang berasal dari dependensi yang dipatok. Pengecualian mencantumkan ID advisori agar pemeriksaan advisori lain tetap berjalan.

Gunakan `certiforge bench --project demo.ckproj --data examples/peserta.csv --rows 1000` untuk mengukur pipeline Krilla. Atur `RAYON_NUM_THREADS` ke `1` atau `4` untuk membandingkan jumlah worker dalam kondisi mesin yang sama.
