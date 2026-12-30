# Pengukuran CLI alpha di Windows x64

Pengukuran menggunakan build `release`, template demo F4, dan tiga peserta fiktif dari `examples/peserta.csv` yang diulang hingga 1.000 baris. Command `bench` mencakup validasi, rendering, dan penulisan berkas, dengan ZIP serta PDF gabungan dimatikan. Jumlah worker diatur melalui `RAYON_NUM_THREADS`.

| Worker Rayon | Durasi 1.000 PDF | Rata-rata waktu per PDF | Rata-rata ukuran PDF |
| --- | ---: | ---: | ---: |
| 1 | 19,39 detik | 19,39 ms | 7.842 byte |
| 4 | 9,94 detik | 9,94 ms | 7.842 byte |

Ukuran executable pada pengukuran adalah 9.425.408 byte. Target desain 120 detik tercapai pada dataset ini. Pengukuran belum mencakup penggunaan memori puncak, template dengan latar beresolusi tinggi, atau perbandingan dengan Typst dan printpdf.
